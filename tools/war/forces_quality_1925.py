#!/usr/bin/env python3
"""Writes data/scenario/1925/forces_quality.ron: the equipment of each army on 1925-01-01, as a
share of the full equipment of its land units (switch `forces_1925_quality`; the owner's IA8).

- Equipment: the budget expenditure on national defence of the League of Nations' *Armaments
  Year-Book* (1st year, 1924, A.37.1924.IX), in dollars at the year's average New York rate of
  the League's *International Statistical Year-Book 1926* (1927.II.42, table 90, pp. 165-168),
  over the men of the country's army in service in forces.ron. The reference is the median of
  France, Italy and Japan; the share is capped at 1 and floored at 0.2. The expenditure is the
  whole defence budget (navy, pay, often colonies) and a year's flow, not the stock of material;
  the budget year is the latest the Year-Book gives (1923-24 or 1924-25), and the rate is of
  the budget's calendar year. Each row says what its budget includes, as the Year-Book does.
- Every number is read on the image of the page (the scans' OCR has errors), with its page.
- Where the Year-Book has no budget, *The Statesman's Year-Book* gives the budget and the army's
  strength together (editions of 1928 and, for Brazil, Mexico and Portugal, 1923), by the same
  account over its own strength. Its budgets are two or three years off 1925; each row says the year.
- An army neither source covers gets no row: the game gives it `without_source`, a design value
  (WITHOUT_SOURCE below; None leaves it fully equipped).
- The peace treaties' disarmed (Germany, Austria, Hungary, Bulgaria) start with the infantry fully
  equipped and no armour, aviation or heavy artillery: only the stock of 1925.

The training of 1925 is not here: the game reads it from the men's literacy at load.

Usage: python3 tools/war/forces_quality_1925.py  (from the repository root)
"""

import re
import statistics
from pathlib import Path

AYB = "League of Nations, Armaments Year-Book, 1st year (Geneva 1924, A.37.1924.IX)"
FX = "League of Nations, International Statistical Year-Book 1926 (1927.II.42), table 90, New York exchange rates"
# tag: (budget year, total as printed, unit multiplier to currency units, currency, Year-Book printed
#       page, what the total includes, rate year)
BUDGETS = {
    "GBR": ("1924-25 estimates", 122_005, 1000, "£", 106, "net; army, navy, air force, the defence items of civil votes and the Colonial Office's Middle East services; ordinary pensions in, war pensions out", 1924),
    "RAJ": ("1924-25 budget", 630_016, 1000, "rupee", 273, "gross; army (with the RAF in India), marine and military works", 1924),
    "CAN": ("1923-24 estimates", 17_565, 1000, "Canadian dollar", 231, "gross; militia, navy and air, with 4,000 of demobilisation", 1923),
    "AUS": ("1923-24 estimates", 4_491, 1000, "£A", 209, "military, naval and air, excluding war expenditure", 1923),
    "NZL": ("1923-24 estimates", 677_043, 1, "£NZ", 290, "net; naval and Defence Department", 1923),
    "SAF": ("1924-25 estimates", 1_159, 1000, "£SA", 306, "gross; revenue and loan accounts", 1924),
    "FRA": ("1924, original and supplementary estimates voted to 31 March 1924", 5_345_274, 1000, "franc", 460, "gross; war, marine, colonies (with civil appropriations), occupation and Morocco; no debt service or pensions", 1924),
    "ITA": ("1924-25 estimates", 3_419_034, 1000, "lira", 547, "gross; war, marine, air and the colonies' subsidies; ordinary pensions in", 1924),
    "JAP": ("1923-24 estimates", 483_782, 1000, "yen", 571, "army and navy, general account only (the arsenals' special accounts out)", 1923),
    "ESP": ("1923-24", 956_189, 1000, "peseta", 701, "gross; war, marine and Morocco; no pensions", 1923),
    "CZE": ("1924 budget voted", 2_435.6, 1_000_000, "koruna", 351, "administration and investment; no pensions", 1924),
    "YUG": ("1923-24 estimates", 2_039_001, 1000, "dinar", 672, "war and marine together; no pensions", 1923),
    "BEL": ("1924 estimates", 679_011, 1000, "Belgian franc", 53, "net; ordinary, extraordinary and recoverable; pensions other than war pensions in; no gendarmerie", 1924),
    "NLD": ("1924 estimates voted", 101_996, 1000, "guilder", 601, "gross; war, marine and the colonies' share; pensions in", 1924),
    "USA": ("1924-25 estimates", 548_531, 1000, "US dollar", 811, "gross; no debt service or pensions", 1924),
    "SWE": ("1924-25 estimates voted", 147_512, 1000, "krona", 722, "net; army, navy and common services; no pensions or debt", 1924),
    "CHE": ("1923 closed accounts", 83_768, 1000, "Swiss franc", 755, "gross; pensions in", 1923),
    "DEN": ("1924-25 estimates voted", 49_369, 1000, "Danish krone", 378, "net; war, marine and recruitment; no pensions or debt", 1924),
    "NOR": ("1924-25 estimates submitted", 46_781, 1000, "Norwegian krone", 620, "gross; army and navy, civil purposes out", 1924),
    "FIN": ("1924 estimates submitted", 445_832, 1000, "markka", 394, "net; national defence and the Interior's part; no pensions or debt", 1924),
    "ARG": ("1924 (the 1923 estimates, voted)", 100_738, 1000, "paper peso", 18, "army and navy", 1924),
    "CHL": ("1923 estimates", 35_559, 1000, "gold peso (as paper at the rate)", 330, "army and navy, in gold pesos; no pensions", 1923),
}
SYB28 = "The Statesman's Year-Book 1928"
SYB23 = "The Statesman's Year-Book 1923"
PAR = "par"
# tag: (edition, page of the budget, budget year, total, unit multiplier, currency, what it includes,
#       cents a unit, where the rate is from, page of the strength, men in service, estimate or None)
STATESMAN = {
    "SOV": (SYB28, 1252, "1927-28 estimates", 822_800, 1000, "rouble", "Military and Naval Commissariat", 51.500, "1926, 515.00 a chervonetz of ten roubles, p. 168", 1253, 540_000, "the official rate; budget and strength (1927) two to three years after 1925"),
    "POL": (SYB28, 1211, "1928-29", 689_419, 1000, "zloty", "Ministry of War", 11.200, "1926, p. 168", 1212, 290_564, "budget and strength (1927) after 1925; p. 1212 also has 'the military budget for 1926 was 84.3 million zlotys', which would be under the floor"),
    "ROM": (SYB28, 1239, "1926", 4_278_529, 1000, "leu", "military budget", 0.4623, "1926, p. 168", 1238, 140_686, "strength of 1927"),
    "TUR": (SYB28, 1353, "1928-29 estimates", 68_604_947, 1, "£T", "National Defence, Marine and Military Factories", 54.95, "an eighth of the gold pound of 6.6147 grammes of fine gold, SYB28 p. 1358", 1354, 120_000, "the paper pound's rate is the source's 'about one-eighth' of gold; budget and strength (1927) after 1925"),
    "GRE": (SYB28, 985, "1926-27", 1_472_129, 1000, "drachma", "army and navy", 1.2596, "1926, p. 167", 986, 65_439, "strength of 1927"),
    "ALB": (SYB28, 648, "1927", 5_051_314, 1, "gold franc", "army", 19.295, PAR, 648, 7_557, "budget and strength after 1925"),
    "EST": (SYB28, 841, "1926-27", 1_539_900, 1000, "Estonian mark", "military budget", 0.269, "1925, p. 167", 841, 17_340, None),
    "IRL": (SYB28, 83, "1927-28 estimates", 2_401_000, 1, "£", "army", 485.82, "1926, p. 168", 84, 12_850, "budget and strength after 1925"),
    "PRS": (SYB28, 1189, "a year, no date", 2_000_000, 1, "£", "army and navy, 'some 2,000,000l.'", 485.82, "1926, p. 168", 1189, 40_000, "round numbers"),
    "BRA": (SYB23, 743, "1922 estimates", 212_250, 1000, "paper milreis", "Ministries of War and Marine; their 5,800,000 gold milreis are left out", 13.199, "1922, p. 165", 743, 54_000, "budget and strength before 1925"),
    "MEX": (SYB23, 1131, "1921", 134_161_545, 1, "peso", "war and marine", 48.521, "1921, p. 165", 1132, 84_000, "the nominal strength of 1922, 'the actual strength is believed to be much lower'; the war footing of 1921"),
    "POR": (SYB23, 1252, "1922-23", 88_770_320, 1, "escudo", "military budget", 6.912, "1922, p. 168", 1252, 42_800, "budget and strength (1922) before 1925"),
    "BOL": (SYB28, 698, "1926 budget", 8_492_950, 1, "boliviano", "war ministry", 34.096, "1926, p. 165", 698, 8_000, None),
    "COL": (SYB28, 762, "1927 estimates", 3_631_091, 1, "peso", "war", 98.471, "1926, p. 165", 762, 6_386, None),
    "CUB": (SYB28, 774, "1927-28 estimates", 12_324_768, 1, "US dollar", "war and marine", 100.0, PAR, 774, 12_559, None),
    "GUA": (SYB28, 994, "1927", 1_436_600, 1, "quetzal", "military budget", 100.0, "the quetzal at one dollar", 994, 5_200, "over the treaty's ceiling, not a strength"),
    "EGY": (SYB28, 829, "1926-27, thirteen months taken to twelve", 1_526_049, 1, "£E", "Egyptian Army", 498.28, "sterling of 1926 (485.82) at the par of 97.5 piastres, p. 168", 830, 13_640, "the Egyptian pound is not in table 90"),
}
# The value for an army without a source, per mille; None writes no value (fully equipped).
WITHOUT_SOURCE = None
# Cents of a US dollar per unit, average of the year, and the page of table 90.
RATES = {
    "£": {1923: (457.41, 168), 1924: (441.77, 168)},
    "rupee": {1924: (32.248, 166)},
    "Canadian dollar": {1923: (98.045, 165)},
    "franc": {1924: (5.230, 167)},
    "lira": {1924: (4.358, 167)},
    "yen": {1923: (48.578, 166)},
    "peseta": {1923: (14.454, 167)},
    "koruna": {1924: (2.9541, 168)},
    "dinar": {1923: (1.0717, 168)},
    "Belgian franc": {1924: (4.639, 166)},
    "guilder": {1924: (38.219, 168)},
    "US dollar": {1924: (100.0, None)},
    "krona": {1924: (26.534, 168)},
    "Swiss franc": {1923: (18.060, 168)},
    "Danish krone": {1924: (16.724, 167)},
    "Norwegian krone": {1924: (13.951, 168)},
    "markka": {1924: (2.5182, 167)},
    "paper peso": {1924: (34.518, 165)},
    "gold peso (as paper at the rate)": {1923: (12.492, 165)},
}
# The Dominions' pounds are not in table 90: sterling's rate, an estimate.
DOMINION = {"£A", "£NZ", "£SA"}
TREATIES = {
    "GER": "Treaty of Versailles, Part V: art. 160 (100,000 men), art. 164 and Table II (light artillery only), art. 171 (no tanks or armoured cars), art. 198 (no air force)",
    "AUT": "Treaty of Saint-Germain, Part V (military, naval and air clauses): 30,000 men, no tanks, no military aviation",
    "HUN": "Treaty of Trianon, Part V (military, naval and air clauses): 35,000 men, no tanks, no military aviation",
    "BUL": "Treaty of Neuilly, Part IV (military, naval and air clauses): 20,000 men, no tanks, no military aviation",
}
# China: the Year-Book's "most recently estimated figure is 207,000,000 Chinese dollars" (p. 332),
# no year; the Chinese dollar is not in table 90. At any rate from half a US dollar to one, over the
# 1.6 million men, it is under a fifth of the reference: the floor.
CHINA = "207,000,000 Chinese dollars, the Year-Book's most recent estimate (p. 332), no year; the Chinese dollar is not in table 90, and at any rate from 0.5 to 1 US dollar it is under the floor"
LAND = {"infantry", "light_infantry", "cavalry", "artillery", "engineers", "irregular", "garrison"}


def main():
    root = Path(__file__).resolve().parents[2]
    scenario = root / "data/scenario/1925"
    text = (scenario / "forces.ron").read_text() + (scenario / "forces_minor.ron").read_text()
    men = {}
    for block in re.finditer(r'\(tag: "([A-Z]{3})", rows: \[(.*?)\n        \]\),', text, flags=re.S):
        n = 0
        for row in block.group(2).split("\n"):
            m = re.search(r'\(type: "(\w+)", count: (\d+)', row)
            if m and m.group(1) in LAND and "reserve: true" not in row and "station: Colonies" not in row:
                n += int(m.group(2))
        men[block.group(1)] = n
    per, notes = {}, {}
    for tag, (year, total, mult, cur, page, incl, ry) in BUDGETS.items():
        if men.get(tag, 0) == 0:
            continue
        rate_cur = "£" if cur in DOMINION else cur
        cents, rpage = RATES[rate_cur][ry]
        dollars = total * mult * cents / 100
        per[tag] = dollars / men[tag]
        rate = "par" if rpage is None else f"{cents} cents a unit ({ry}), p. {rpage}"
        est = "the Dominion's pound is not in table 90: sterling's rate" if cur in DOMINION else None
        notes[tag] = (f"{AYB}, p. {page}: {year}, {total:,} x {mult:,} {cur} ({incl}); {FX}: {rate}; over {men[tag]:,} men", est)
    ref = statistics.median([per["FRA"], per["ITA"], per["JAP"]])
    for tag, (book, page, year, total, mult, cur, incl, cents, rate, mpage, n, est) in STATESMAN.items():
        per[tag] = total * mult * cents / 100 / n
        fx = "par" if rate == PAR else f"{cents} cents a unit ({rate})"
        table = "" if rate == PAR or tag in ("TUR", "GUA") else f"{FX}: "
        notes[tag] = (f"{book}, p. {page}: {year}, {total:,} x {mult:,} {cur} ({incl}); {table}{fx}; over {n:,} men in service (p. {mpage})", est)
    out = []
    for block in re.finditer(r'\(tag: "([A-Z]{3})", rows:', text):
        tag = block.group(1)
        if tag in TREATIES:
            share, note, est = 1000, f"{TREATIES[tag]}: the stock of 1925 only", None
        elif tag == "CHN":
            share, note, est = 200, f"{AYB}: {CHINA}", "no year and no rate: the floor"
        elif tag in per:
            share = round(1000 * min(1.0, max(0.2, per[tag] / ref)))
            note, est = notes[tag]
            note = f"{note} = {per[tag]:,.0f} $ a man, against {ref:,.0f} $ (median of France, Italy and Japan)"
        else:
            continue
        e = f', estimate: Some("{est}")' if est else ""
        out.append(f'        (tag: "{tag}", equipment: {share}, source: "{note}"{e}),')
    header = (
        "// Generated by tools/war/forces_quality_1925.py; do not edit by hand. Sources: tools/war/SOURCES.md.\n"
        "// Between Frontiers: the equipment of each army on 1925-01-01, per mille of the full equipment of\n"
        "// its land units (switch `forces_1925_quality`, the owner's IA8). The training of 1925 comes from\n"
        "// the men's literacy at load. Sources: League of Nations official documents, public domain:\n"
        "// Armaments Year-Book 1924 (https://deriv.nls.uk/dcn23/1939/6472/193964723.23.pdf) and\n"
        "// International Statistical Year-Book 1926 (https://istmat.org/files/uploads/49491/7_strany_mira_-_finansy_i_ceny.pdf);\n"
        "// The Statesman's Year-Book, 1928 (https://archive.org/details/in.ernet.dli.2015.101693) and 1923\n"
        "// (https://archive.org/details/in.ernet.dli.2015.97231).\n"
    )
    rule = "" if WITHOUT_SOURCE is None else f"    without_source: Some({WITHOUT_SOURCE}),\n"
    body = "(\n" + rule + "    countries: [\n" + "\n".join(out) + "\n    ],\n)\n"
    (root / "data/scenario/1925/forces_quality.ron").write_text(header + body)
    print(f"{len(out)} armies, reference {ref:,.0f} $ a man")
    for t in sorted(per, key=per.get):
        print(f"  {t} {per[t]:,.0f} $ a man -> {round(1000*min(1,max(0.2,per[t]/ref)))}")


if __name__ == "__main__":
    main()
