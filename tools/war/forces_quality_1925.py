#!/usr/bin/env python3
"""Writes data/local/forces_quality.ron (never committed: the COW's terms): the equipment of each army on 1925-01-01, as a
share of the full equipment of its units (switch `forces_1925_quality`; the owner's IA8).

- Equipment: military expenditure per soldier fielded, from the Correlates of War National
  Material Capabilities v6.0 (BF_COW_DIR/NMC-60-abridged.csv, the 1925 rows: `milex`, thousands of
  current dollars), over the men of the country's army in service in forces.ron. The reference
  is the median of France, Italy and Japan; the share is capped at 1 and floored at 0.2. The
  expenditure is the whole defence budget (navy, pay and colonies included) and a year's flow,
  not the stock of material: the doc says so.
- A country with no COW figure gets the median of all, as an estimate.
- The Soviet Union's figure is marked as an estimate (the rouble's 1925 exchange rate).
- The peace treaties' disarmed (Germany, Austria, Hungary, Bulgaria) start with the infantry fully
  equipped and no armour, aviation or heavy artillery: only the stock of 1925; the caps as
  treaty clauses (a breach when passed) are a later slice.

The training of 1925 is not here: the game reads it from the men's literacy at load.

Usage: python3 tools/war/forces_quality_1925.py  (from the repository root)
"""

import csv
import os
import sys
import re
import statistics
from pathlib import Path

COW = "Correlates of War, National Material Capabilities v6.0 (Singer, Bremer and Stuckey 1972; Greig and Enterline 2021)"
TAGS = {
    "USA": "USA", "GBR": "UKG", "CAN": "CAN", "AUS": "AUL", "NZL": "NEW", "FRA": "FRN",
    "GER": "GMY", "ITA": "ITA", "JAP": "JPN", "SOV": "RUS", "CHN": "CHN", "POL": "POL",
    "ESP": "SPN", "CZE": "CZE", "ROM": "ROM", "YUG": "YUG", "TUR": "TUR", "BEL": "BEL",
    "NLD": "NTH", "SWE": "SWD", "CHE": "SWZ", "AUT": "AUS", "HUN": "HUN", "BUL": "BUL",
    "GRE": "GRC", "POR": "POR", "DEN": "DEN", "NOR": "NOR", "FIN": "FIN", "EST": "EST",
    "LAT": "LAT", "LTU": "LIT", "ALB": "ALB", "LUX": "LUX", "ARG": "ARG", "BRA": "BRA",
    "CHL": "CHL", "URY": "URU", "MEX": "MEX", "PRS": "IRN", "IRL": "IRE", "SIA": "THI",
}
ESTIMATES = {"SOV": "the rouble's 1925 exchange rate makes the dollar figure unreliable; the median of France, Italy and Japan"}
TREATIES = {
    "GER": "Treaty of Versailles, Part V: art. 160 (100,000 men), art. 164 and Table II (light artillery only), art. 171 (no tanks or armoured cars), art. 198 (no air force)",
    "AUT": "Treaty of Saint-Germain, Part V (military, naval and air clauses): 30,000 men, no tanks, no military aviation",
    "HUN": "Treaty of Trianon, Part V (military, naval and air clauses): 35,000 men, no tanks, no military aviation",
    "BUL": "Treaty of Neuilly, Part IV (military, naval and air clauses): 20,000 men, no tanks, no military aviation",
}
LAND = {"infantry", "light_infantry", "cavalry", "artillery", "engineers", "irregular", "garrison"}


def main():
    root = Path(__file__).resolve().parents[2]
    cow = {}
    # The Correlates of War's terms forbid redistribution: the file stays on the machine, in
    # BF_COW_DIR (NMC v6.0, `NMC-60-abridged.csv`, from correlatesofwar.org), and what this writes
    # goes to data/local/, which git ignores.
    cow_dir = os.environ.get("BF_COW_DIR")
    if not cow_dir:
        sys.exit("BF_COW_DIR is unset: the Correlates of War's NMC v6.0 file stays outside the repository")
    with open(Path(cow_dir) / "NMC-60-abridged.csv") as f:
        for r in (r for r in csv.DictReader(f) if r["year"] == "1925"):
            cow[r["stateabb"]] = (int(r["milex"]), int(r["milper"]))
    text = (root / "data/scenario/1925/forces.ron").read_text()
    men = {}
    for block in re.finditer(r'\(tag: "([A-Z]{3})", rows: \[(.*?)\n        \]\),', text, flags=re.S):
        n = 0
        for row in block.group(2).split("\n"):
            m = re.search(r'\(type: "(\w+)", count: (\d+)', row)
            if m and m.group(1) in LAND and "reserve: true" not in row and "station: Colonies" not in row:
                n += int(m.group(2))
        men[block.group(1)] = n
    per = {}
    for tag, c in TAGS.items():
        mx = cow.get(c, (-9, 0))[0]
        if mx > 0 and men.get(tag, 0) > 0:
            per[tag] = mx * 1000 / men[tag]
    ref = statistics.median([per["FRA"], per["ITA"], per["JAP"]])
    every = statistics.median(per.values())
    out = []
    for block in re.finditer(r'\(tag: "([A-Z]{3})", rows:', text):
        tag = block.group(1)
        if tag in TREATIES:
            share, note, est = 1000, f"{TREATIES[tag]}: the stock of 1925 only", None
        elif tag in ESTIMATES:
            share, note, est = 1000, f"{COW}", ESTIMATES[tag]
        elif tag in per:
            share = round(1000 * min(1.0, max(0.2, per[tag] / ref)))
            mx = cow[TAGS[tag]][0]
            note = f"{COW}: milex {mx:,} thousand $ over {men[tag]:,} men = {per[tag]:,.0f} $ a man, against {ref:,.0f} $ (median of France, Italy and Japan)"
            est = None
        else:
            if men.get(tag, 0) == 0:
                continue
            share = round(1000 * min(1.0, max(0.2, every / ref)))
            note, est = COW, f"no COW figure; the median of every army, {every:,.0f} $ a man"
        e = f', estimate: Some("{est}")' if est else ""
        out.append(f'        (tag: "{tag}", equipment: {share}, source: "{note}"{e}),')
    # The armies of forces_minor.ron (switch `forces_1925_minor`): the same rule, against the same
    # reference and median (of forces.ron's armies), so the rows above do not move.
    minor_path = root / "data/local/forces_minor.ron"
    if minor_path.is_file():
        import importlib.util
        spec = importlib.util.spec_from_file_location("minor", root / "tools/war/forces_minor_1925.py")
        minor = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(minor)
        mtext = minor_path.read_text()
        for block in re.finditer(r'\(tag: "([A-Z]{3})", rows: \[\n\s+\(type: "infantry", count: (\d+)', mtext):
            tag, n = block.group(1), int(block.group(2))
            mx = cow.get(minor.TAGS[tag], (-9, 0))[0]
            if mx > 0:
                p = mx * 1000 / n
                share = round(1000 * min(1.0, max(0.2, p / ref)))
                note = f"{COW}: milex {mx:,} thousand $ over {n:,} men = {p:,.0f} $ a man, against {ref:,.0f} $ (median of France, Italy and Japan); forces_minor.ron"
                est = None
            else:
                share = round(1000 * min(1.0, max(0.2, every / ref)))
                note, est = f"{COW}; forces_minor.ron", f"no COW milex; the median of every army of forces.ron, {every:,.0f} $ a man"
            e = f', estimate: Some("{est}")' if est else ""
            out.append(f'        (tag: "{tag}", equipment: {share}, source: "{note}"{e}),')
    header = (
        "// Generated by tools/war/forces_quality_1925.py; do not edit by hand. Sources: tools/war/SOURCES.md.\n"
        "// Between Frontiers: the equipment of each army on 1925-01-01, per mille of the full equipment of\n"
        "// its land units (switch `forces_1925_quality`, the owner's IA8). The training of 1925 comes from\n"
        "// the men's literacy at load. Local only, never committed: the Correlates of War's terms forbid redistribution.\n"
    )
    body = "(\n    countries: [\n" + "\n".join(out) + "\n    ],\n)\n"
    (root / "data/local").mkdir(exist_ok=True)
    (root / "data/local/forces_quality.ron").write_text(header + body)
    print(f"{len(out)} armies, reference {ref:,.0f} $ a man, median of all {every:,.0f} $")


if __name__ == "__main__":
    main()
