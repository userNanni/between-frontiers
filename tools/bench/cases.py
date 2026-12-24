#!/usr/bin/env python3
"""Casos × repetições no bf-bench: roda o que falta, guarda e compara cada caso com a base.

    cases.py run    CASOS.toml [--jobs 3] [--threads N]   roda o que ainda não está guardado e relata
    cases.py report CASOS.toml                            só relata, com o que já está guardado
    cases.py list   CASOS.toml                            diz o que já existe e o que falta rodar

O arquivo de casos:

    bin = "target/release/bf-bench"    # relativo à raiz dos dados
    root = "."                         # raiz dos dados (padrão: o checkout deste script)
    commit = "2e62f1dd"                # de onde saiu o binário; só precisa quando ele é uma cópia
    years = 60
    reps = 4                           # triagem; 8 para confirmar, com years = 101
    profile = "rd1"
    base = "base"                      # o caso contra o qual os outros são comparados
    numbers = ["world.gdp@1980", "BRA.literacy@1980", "score:rank|World|1975|gdp_per_capita"]

    [groups]
    travados = ["BRA", "PRS", "EGY"]

    [[case]]
    name = "base"

    [[case]]
    name = "escola por conta"
    rules = ["schools_on_account"]
    acts_from = 1925                   # ano a partir do qual a regra age
    # bin, root, commit e profile também podem mudar por caso; env = { NOME = "valor" } liga uma sonda

`numbers` são os números escolhidos ANTES da rodada: a decisão sai deles. O resto do placar
(tools/history/scorecard.py) entra só como pista, com a conta de quantos passariam por acaso.
Um número é `TAG.série@ano` (território da metrópole ou, se lá não houver, país, do
history.json), `world.série@ano` (soma dos territórios), `grupo.série@ano` (soma das quantidades, mediana das
partes e taxas) ou `score:<célula do noise.py>`.

A repetição é um empurrão pequeno no mundo de 1925. Os tipos se alternam (fundos de investimento,
fundos com sinal sorteado por país, custo da pesquisa, datas das tecnologias), porque mexer só nos
fundos dá faixa estreita demais para o meio do século (tools/bench/band.sh). Todo caso recebe os
mesmos empurrões, na mesma ordem.

O resultado fica em BF_RUNS (padrão ~/Projects/bf-study-data/runs), numa pasta cuja chave é o hash
do binário, o hash dos dados que o próprio bf-bench imprime, perfil, chaves, anos, empurrão e `env`. A
mesma base não roda duas vezes. A cada dez usos, uma amostra guardada é refeita e o hash final tem
de bater. O número de threads não entra na chave: não muda o resultado.

O meta.json guarda também o commit do binário, que não entra na chave: o `commit` do arquivo de casos
ou, sem ele, o do checkout onde o binário está na hora da rodada (com `-dirty` se havia mudança sem
commit). Binário copiado para fora de um checkout e sem `commit` fica com o campo vazio, e o script
avisa. Rodada antiga não tem o campo e continua valendo. Ao fechar, o run.txt vira run.txt.zst;
`runtxt.py` lê os dois.

Cada rodada é um processo e passa pelo `bf-bench-slot`; nenhuma começa com menos de BF_MIN_FREE_MB
(3500) livres. Chame de dentro de uma unidade `systemd-run --user --slice=bf-builds.slice`.
"""

import argparse
import concurrent.futures
import fcntl
import functools
import gzip
import hashlib
import json
import math
import os
import re
import shutil
import statistics
import subprocess
import sys
import threading
import time
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
SCORECARD = os.path.join(REPO, "tools", "history", "scorecard.py")
sys.path.insert(0, os.path.join(REPO, "tools", "history"))
import noise  # noqa: E402
import runtxt  # noqa: E402

RUNS = os.path.expanduser(os.environ.get("BF_RUNS", "~/Projects/bf-study-data/runs"))
MIN_FREE_MB = int(os.environ.get("BF_MIN_FREE_MB", "3500"))
START = 1925
ALPHA = 0.05
RECHECK_AFTER = 10
# One of each kind first, so that even four repetitions touch the four of them.
NUDGES = [
    "BF_PERTURB_PERMILLE=4", "BF_PERTURB_SIGNED=1", "BF_PERTURB_RESEARCH=20", "BF_PERTURB_TECH=1",
    "BF_PERTURB_PERMILLE=-4", "BF_PERTURB_SIGNED=2", "BF_PERTURB_RESEARCH=-20", "BF_PERTURB_TECH=2",
    "BF_PERTURB_PERMILLE=2", "BF_PERTURB_SIGNED=3", "BF_PERTURB_RESEARCH=50", "BF_PERTURB_TECH=3",
    "BF_PERTURB_PERMILLE=-2", "BF_PERTURB_SIGNED=4", "BF_PERTURB_RESEARCH=-50", "BF_PERTURB_TECH=4",
]
# Series compared by relative change; every other one is a share or a rate, compared by difference.
RELATIVE = {"population", "gdp", "gdp_per_capita", "informal", "cleared_km2", "pupils", "soldiers",
            "levels", "levels_foreign", "research_points", "production", "production_ratio"}


# ---- the case file and the store -------------------------------------------------------------

def read_cases(path):
    with open(path, "rb") as f:
        spec = tomllib.load(f)
    spec.setdefault("years", 60)
    spec.setdefault("reps", 4)
    spec.setdefault("numbers", [])
    cases = spec.get("case", [])
    names = [c["name"] for c in cases]
    if len(set(names)) != len(names):
        sys.exit("cases: dois casos com o mesmo nome")
    base = spec.setdefault("base", names[0] if names else None)
    if base not in names:
        sys.exit(f"cases: a base {base!r} não está entre os casos")
    if not 1 <= spec["reps"] <= len(NUDGES):
        sys.exit(f"cases: reps vai de 1 a {len(NUDGES)}")
    for c in cases:
        c["root"] = os.path.abspath(os.path.join(REPO, os.path.expanduser(c.get("root", spec.get("root", ".")))))
        binary = os.path.expanduser(c.get("bin", spec.get("bin", "target/release/bf-bench")))
        c["bin"] = os.path.join(c["root"], binary)
        c["profile"] = c.get("profile", spec.get("profile", ""))
        c["commit"] = str(c.get("commit", spec.get("commit", "")))
        c["rules"] = sorted(c.get("rules", []))
        c["env"] = {k: str(v) for k, v in c.get("env", {}).items()}
        if c["name"] != base and "acts_from" not in c:
            sys.exit(f"cases: diga em {c['name']!r} a partir de que ano a regra age (acts_from)")
        c.setdefault("acts_from", START)
    return spec


@functools.cache
def file_hash(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


@functools.cache
def checkout_of(binary):
    """The commit of the checkout the binary sits in, or nothing if it sits in none."""
    r = subprocess.run(["git", "-C", os.path.dirname(binary), "describe", "--always", "--dirty", "--abbrev=40",
                        "--exclude=*"], capture_output=True, text=True, check=False)
    return r.stdout.strip() if r.returncode == 0 else ""


def commit_of(case):
    return case["commit"] or checkout_of(case["bin"])


@functools.cache
def data_hash(binary, root):
    """The hash the bench itself prints. A profile that does not exist makes it stop right after."""
    r = subprocess.run([binary, "--game", "--years", "1", "--profile", "_only_the_data_hash_"],
                       env={**os.environ, "BF_DATA_ROOT": root}, capture_output=True, text=True, check=False)
    m = re.search(r"data hash ([0-9a-f]{16})", r.stdout)
    if not m:
        sys.exit(f"cases: {binary} não imprimiu o hash dos dados\n{r.stderr[-500:]}")
    return m.group(1)


def sample(case, years, nudge):
    what = {"bin": file_hash(case["bin"]), "data": data_hash(case["bin"], case["root"]),
            "profile": case["profile"], "rules": case["rules"], "years": years, "nudge": nudge}
    if case["env"]:
        what["env"] = case["env"]
    key = hashlib.sha256(json.dumps(what, sort_keys=True).encode()).hexdigest()[:20]
    return what, os.path.join(RUNS, key)


def read_meta(folder):
    try:
        with open(os.path.join(folder, "meta.json"), encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        return None


def write_meta(folder, meta):
    tmp = os.path.join(folder, "meta.tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=1, ensure_ascii=False)
    os.replace(tmp, os.path.join(folder, "meta.json"))


# ---- running ---------------------------------------------------------------------------------

_launch = threading.Lock()


def wait_for_memory():
    while True:
        with open("/proc/meminfo", encoding="utf-8") as f:
            free = next(int(line.split()[1]) // 1024 for line in f if line.startswith("MemAvailable"))
        if free > MIN_FREE_MB:
            return
        time.sleep(10)


def bench(case, years, nudge, threads, out):
    """One process. Returns its final hash, or None if it failed."""
    args = ["--game", "--years", str(years), "--threads", str(threads)]
    # The bench reloads a save and plays it to the end to check the format. From the middle year
    # that is half a run more; from the last month it costs one month.
    args += ["--save-at", f"{START + years - 1}-12-01"]
    if case["profile"]:
        args += ["--profile", case["profile"]]
    for r in case["rules"]:
        args += ["--rule", r]
    name, value = nudge.split("=")
    env = {**os.environ, **case["env"], name: value, "BF_DATA_ROOT": case["root"], "BRANCH": f"cases:{case['name']}",
           "COMMIT": commit_of(case) or "unknown"}
    slot = os.path.expanduser("~/.local/bin/bf-bench-slot")
    cmd = [slot] if os.access(slot, os.X_OK) else []
    # One launch at a time: two that read the free memory together would both think it is theirs.
    with _launch:
        wait_for_memory()
        p = subprocess.Popen(cmd + [os.path.join(HERE, "run-long.sh"), out, case["bin"], *args],
                             cwd=case["root"], env=env, stdout=subprocess.DEVNULL)
        time.sleep(5)
    code = p.wait()
    with runtxt.open_run(os.path.join(out, "run.txt")) as f:
        m = re.findall(r"^final hash ([0-9a-f]+)", f.read(), re.M)
    return m[-1] if code == 0 and m else None


def ensure(case, years, nudge, threads):
    """The stored folder of a sample, run now if it is missing. Returns (folder, what happened)."""
    what, folder = sample(case, years, nudge)
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, "lock"), "w", encoding="utf-8") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        meta = read_meta(folder)
        if meta and meta["reused"] < RECHECK_AFTER:
            meta["reused"] += 1
            write_meta(folder, meta)
            return folder, "guardada"
        out = os.path.join(folder, "again" if meta else "run")
        shutil.rmtree(out, ignore_errors=True)
        t0 = time.time()
        final = bench(case, years, nudge, threads, out)
        if final is None:
            return None, f"falhou (veja {out}/run.txt)"
        if meta:
            if final != meta["final"]:
                return None, f"NÃO BATE: guardado {meta['final'][:8]}, refeito {final[:8]} ({folder})"
            shutil.rmtree(out)
            meta["reused"] = 0
            write_meta(folder, meta)
            return folder, "conferida"
        with open(os.path.join(out, "history.json"), "rb") as src, \
                gzip.open(os.path.join(folder, "history.json.gz"), "wb", 6) as dst:
            shutil.copyfileobj(src, dst)
        os.remove(os.path.join(out, "history.json"))
        runtxt.pack(os.path.join(out, "run.txt"))
        write_meta(folder, {**what, "commit": commit_of(case), "final": final, "reused": 0, "case": case["name"],
                            "seconds": round(time.time() - t0), "when": time.strftime("%Y-%m-%d %H:%M")})
        return folder, "rodada"


def run_all(spec, jobs, threads):
    # Repetition by repetition, so that an interrupted batch leaves complete pairs.
    todo = [(c, NUDGES[r]) for r in range(spec["reps"]) for c in spec["case"]]
    for c in spec["case"]:  # the hashes first, in one thread: they are cached
        sample(c, spec["years"], NUDGES[0])
        if not commit_of(c):
            print(f"cases: {c['name']}: não sei de que commit é {c['bin']}; escreva `commit` no arquivo de casos",
                  file=sys.stderr, flush=True)
    bad = good = 0
    with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
        futures = {pool.submit(ensure, c, spec["years"], n, threads): (c, n) for c, n in todo}
        for f in concurrent.futures.as_completed(futures):
            c, n = futures[f]
            folder, how = f.result()
            bad += folder is None
            good += folder is not None
            print(f"{time.strftime('%H:%M:%S')} {c['name']} {n}: {how}", file=sys.stderr, flush=True)
            if bad >= 3 and bad > good:
                print("cases: a maioria falhou; parei a leva", file=sys.stderr, flush=True)
                pool.shutdown(cancel_futures=True)
                break
    return bad


# ---- reading ---------------------------------------------------------------------------------

def history(folder):
    with gzip.open(os.path.join(folder, "history.json.gz"), "rt", encoding="utf-8") as f:
        return json.load(f)


def score_cells(folder):
    """The cells of the scorecard, kept beside the run under the hash of the script that made it."""
    path = os.path.join(folder, f"score-{file_hash(SCORECARD)[:12]}.json")
    if not os.path.exists(path):
        tmp = os.path.join(folder, f"score.{os.getpid()}")
        os.makedirs(tmp, exist_ok=True)
        sim = os.path.join(tmp, "history.json")
        with gzip.open(os.path.join(folder, "history.json.gz"), "rb") as src, open(sim, "wb") as dst:
            shutil.copyfileobj(src, dst)
        subprocess.run([sys.executable, SCORECARD, "--sim", sim, "--out", tmp], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        os.replace(os.path.join(tmp, "scorecard.json"), path)
        shutil.rmtree(tmp)
    with open(path, encoding="utf-8") as f:
        return noise.cells(json.load(f))


def pick(h, spec, groups):
    """`TAG.series@year`, `world.series@year` or `group.series@year` from a history."""
    m = re.fullmatch(r"(\w+)\.(\w+)@(\d{4})", spec)
    if not m:
        sys.exit(f"cases: não entendi o número {spec!r}")
    tag, series, i = m[1], m[2], int(m[3]) - h["first_year"]
    if not 0 <= i < len(h["years"]):
        sys.exit(f"cases: {spec}: o ano está fora da rodada")
    if tag == "world":
        if series not in RELATIVE - {"gdp_per_capita"}:
            sys.exit(f"cases: {spec}: só some no mundo o que é quantidade")
        found = [t[series][i] for t in h["territories"] if series in t]
        if not found:
            sys.exit(f"cases: {spec}: a série não existe por território")
        return sum(found)
    if tag in groups:
        values = [one(h, t, series, i, spec) for t in groups[tag]]
        return sum(values) if series in RELATIVE - {"gdp_per_capita"} else statistics.median(values)
    return one(h, tag, series, i, spec)


def one(h, tag, series, i, spec):
    rows = [t for t in h["territories"] if t["tag"] == tag and t["part"] == "metropole"]
    rows += [c for c in h["countries"] if c["tag"] == tag]
    for row in rows:
        v = row.get(series)
        if isinstance(v, list) and len(v) == len(h["years"]) and isinstance(v[i], (int, float)):
            return v[i]
    sys.exit(f"cases: {spec}: {tag} não tem essa série")


def year_of(name):
    return int(name.split("|")[2]) if "|" in name else int(name.rsplit("@", 1)[1])


def is_relative(name):
    if "|" in name:
        kind, _, _, metric = name.removeprefix("score:").split("|")
        return kind in ("unit", "world", "share_ratio", "production", "production_ratio") or metric == "population"
    return name.split("@")[0].split(".")[1] in RELATIVE


# ---- the test --------------------------------------------------------------------------------

@functools.cache
def rank_null(n, m):
    """How many of the orderings of n and m samples give each Mann-Whitney U."""
    if n == 0 or m == 0:
        return [1]
    out = [0] * (n * m + 1)
    for u, k in enumerate(rank_null(n - 1, m)):
        out[u + m] += k
    for u, k in enumerate(rank_null(n, m - 1)):
        out[u] += k
    return out


def p_value(a, b):
    """Two-sided exact Mann-Whitney test. A tie counts half, rounded against the difference."""
    n, m = len(a), len(b)
    u = sum((x > y) + 0.5 * (x == y) for x in b for y in a)
    low = math.ceil(min(u, n * m - u))
    null = rank_null(n, m)
    return min(1.0, 2 * sum(null[: low + 1]) / sum(null))


def false_rate(n, m):
    """The chance that a number with no effect at all is marked: the exact size of the test."""
    null, total, tail, size = rank_null(n, m), math.comb(n + m, n), 0, 0.0
    for k in null[: (n * m + 1) // 2]:
        tail += k
        if 2 * tail / total > ALPHA:
            break
        size = 2 * tail / total
    return size


def diff(a, b, relative):
    if relative:
        return 100 * (b / a - 1) if a else float("nan")
    return b - a


def compare(name, base, new):
    rel = is_relative(name)
    pairs = [diff(a, b, rel) for a, b in zip(base, new)]
    return {"name": name, "rel": rel, "base": base, "new": new, "pairs": pairs,
            "median": statistics.median(pairs), "p": p_value(base, new),
            "same": all(a == b for a, b in zip(base, new))}


def pairing_gain(rows):
    """Median over the numbers of var(new - base) / (var(new) + var(base)): below 1 pairing helps."""
    ratios = []
    for r in rows:
        if r["same"] or len(r["base"]) < 3:
            continue
        apart = statistics.variance(r["base"]) + statistics.variance(r["new"])
        if apart > 0:
            ratios.append(statistics.variance([b - a for a, b in zip(r["base"], r["new"])]) / apart)
    return statistics.median(ratios) if ratios else None


# ---- the report ------------------------------------------------------------------------------

def num(x):
    if x == 0:
        return "0"
    digits = max(0, 2 - math.floor(math.log10(abs(x))))
    return f"{x:.{min(digits, 6)}f}" if abs(x) < 1e6 else f"{x:.3g}"


def shown(r, x):
    return f"{x:+.1f} %" if r["rel"] else ("0" if x == 0 else f"{'+' if x > 0 else ''}{num(x)}")


def verdict(r, size):
    if r["same"]:
        return "igual"
    if size == 0:
        return "poucas repetições"
    return "**fora do ruído**" if r["p"] <= ALPHA else "não passa do ruído"


def report(spec):
    years, reps, base = spec["years"], spec["reps"], spec["base"]
    end = START + years
    got = {}
    for c in spec["case"]:
        rows = {}
        for n in NUDGES[:reps]:
            _, folder = sample(c, years, n)
            if read_meta(folder):
                h = history(folder) if any(not x.startswith("score:") for x in spec["numbers"]) else None
                cells = score_cells(folder)
                chosen = {}
                for x in spec["numbers"]:
                    v = cells.get(x.removeprefix("score:")) if x.startswith("score:") else pick(h, x, spec.get("groups", {}))
                    if v is None:
                        sys.exit(f"cases: {x}: o placar não tem essa célula")
                    chosen[x] = v
                rows[n] = (chosen, cells)
        got[c["name"]] = rows
    out = [f"# Casos contra `{base}`: {years} anos, {reps} repetições", ""]
    for c in spec["case"]:
        if c["name"] == base:
            continue
        both = [n for n in NUDGES[:reps] if n in got[base] and n in got[c["name"]]]
        out += [f"## {c['name']}", "",
                f"Chaves: {', '.join(c['rules']) or 'nenhuma'}; "
                + (f"ambiente {c['env']}; " if c["env"] else "") + f"perfil {c['profile'] or 'nenhum'}; "
                f"a regra age desde {c['acts_from']}; {len(both)} pares.", ""]
        if not both:
            out += ["Nenhum par guardado ainda.", ""]
            continue
        size = false_rate(len(both), len(both))
        if size == 0:
            out += [f"**Com {len(both)} pares nenhuma diferença pode passar do ruído** (o mínimo é 4).", ""]
        if c["acts_from"] > end - 10:
            out += [f"**Não serve para reprovar**: a regra age desde {c['acts_from']} e a rodada acaba em {end}.", ""]

        def column(where, i, key):
            return [got[where][n][i][key] for n in both]

        out += ["### Números escolhidos antes da rodada", ""]
        if spec["numbers"]:
            rows = [compare(x, column(base, 0, x), column(c["name"], 0, x)) for x in spec["numbers"]]
            out += ["| número | base (mediana) | caso (mediana) | diferença mediana | menor a maior | cada par | p | |",
                    "|---|---:|---:|---:|---|---|---:|---|"]
            for r in rows:
                early = " (antes de a regra agir)" if year_of(r["name"]) < c["acts_from"] else ""
                out.append(f"| {r['name'].replace('|', ' ')}{early} | {num(statistics.median(r['base']))} | "
                           f"{num(statistics.median(r['new']))} | {shown(r, r['median'])} | "
                           f"{shown(r, min(r['pairs']))} a {shown(r, max(r['pairs']))} | "
                           f"{'; '.join(shown(r, x) for x in r['pairs'])} | {r['p']:.3f} | {verdict(r, size)} |")
            tested = sum(not r["same"] for r in rows)
            out += ["", f"Passaram {sum(r['p'] <= ALPHA for r in rows)} de {tested}; sem efeito nenhum, "
                    f"{tested * size:.1f} passariam por acaso.", ""]
        else:
            out += ["Nenhum: sem eles, tudo abaixo é pista e nada decide.", ""]

        keys = set.intersection(*[set(got[w][n][1]) for w in (base, c["name"]) for n in both])
        rows = [compare(k, column(base, 1, k), column(c["name"], 1, k))
                for k in sorted(keys) if year_of(k) >= c["acts_from"]]
        moved = [r for r in rows if not r["same"]]
        out += ["### O resto do placar (só pista)", "",
                "| | números que mudaram | passaram do ruído | esperados por acaso |", "|---|---:|---:|---:|"]
        for label, part in (("mundo, regiões e produção", [r for r in moved if not r["name"].startswith("unit|")]),
                            ("países", [r for r in moved if r["name"].startswith("unit|")])):
            out.append(f"| {label} | {len(part)} | {sum(r['p'] <= ALPHA for r in part)} | {len(part) * size:.0f} |")
        out += ["", "Os números andam juntos (o mesmo país em décadas seguidas), então os que passam por acaso "
                "vêm em grupos: a contagem só diz algo quando fica muito acima do esperado.", ""]
        strong = [r for r in moved if r["p"] <= ALPHA]
        strong.sort(key=lambda r: (r["name"].startswith("unit|"),
                                   -abs(r["median"]) / ((max(r["pairs"]) - min(r["pairs"])) or 1e-9)))
        if strong:
            out += ["| pista | diferença mediana | menor a maior |", "|---|---:|---|"]
            out += [f"| {r['name'].replace('|', ' ')} | {shown(r, r['median'])} | {shown(r, min(r['pairs']))} a "
                    f"{shown(r, max(r['pairs']))} |" for r in strong[: spec.get("hints", 15)]]
            out.append("")
        gain = pairing_gain(moved)
        if gain is not None:
            out += [f"Parear pelo mesmo empurrão deixa a variância da diferença em {gain:.2f} da que teria sem "
                    "parear (1 = não ajuda). O teste acima não usa os pares.", ""]
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", choices=["run", "report", "list"])
    ap.add_argument("cases")
    ap.add_argument("--jobs", type=int, default=3, help="processos pedidos ao mesmo tempo")
    ap.add_argument("--threads", type=int, default=1, help="threads de cada processo (1 rende mais rodadas por hora)")
    ap.add_argument("--out", help="grava o relatório aqui, além de imprimir")
    args = ap.parse_args()
    spec = read_cases(args.cases)
    if args.what == "list":
        for c in spec["case"]:
            for n in NUDGES[: spec["reps"]]:
                _, folder = sample(c, spec["years"], n)
                meta = read_meta(folder)
                print(c["name"], n, f"{meta['final'][:8]} {meta.get('commit') or 'sem commit'} {folder}" if meta else "falta")
        return
    bad = run_all(spec, args.jobs, args.threads) if args.what == "run" else 0
    text = report(spec)
    print(text)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text + "\n")
    if bad:
        sys.exit(f"cases: {bad} rodada(s) falharam ou não bateram")


if __name__ == "__main__":
    main()
