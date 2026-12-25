"""Builds data/map/cities.ron: the city of each state of the 1925 map, drawn on the map up close.

Run from the repository root:

    python3 -I tools/cities/cities.py

Inputs (downloaded into data/raw/, which git ignores):
- data/raw/ne_10m_populated_places/ne_10m_populated_places.dbf (Natural Earth 1:10m populated
  places, public domain, https://www.naturalearthdata.com)
- assets/map/provinces.png, provinces.ron and data/scenario/1925/countries.ron (the game map and
  the capitals of 1925)
- tools/cities/names.csv: the labels of the chosen places in Wikidata (CC0), with the names in
  force in 1925 where they are known
- tools/cities/chosen.csv: the places chosen by hand, with the reason
- tools/cities/people.csv: people of the chosen places in the census years on either side of 1925,
  at most 25 years apart, from Wikidata (CC0)
- data/scenario/1925/population.ron: people and urban share of each state in the game

Rule: the capital of the country, when it lies in the state; otherwise the place of the state with
most people in 1950, or today when the source has no figure for 1950 in the state.

How great the city is: its people in 1925 over the people the game has in the towns of its state,
`share`. The client multiplies it by the towns of the moment, so the city grows with them; above 1,
the city is greater than its state. Its people in 1925 are, in this order:
1. the figure of Wikidata, between the two census years;
2. the figure for 1950 of Natural Earth times what the cities of the country with both figures had
   in 1925 for each person of 1950 (median, drawn to that of the world where they are few);
3. the figure of today in the same way, no more than 300 000 (the source has no figure for 1950
   because the city was small) nor than the towns of the state.

`sea`: the sea of assets/map/seas.png, which has no lakes, comes within `SHORE` texels of the city.
Ships lie off these cities.
`river`: `UP_RIVER`, ports far from the sea of the map to which ships of the sea come up a river
that the map draws; a small freighter lies in it. Amsterdam is not one: its canal is not on the map.
"""

import csv
import math
import re
import statistics
import struct
import sys

import numpy as np
from PIL import Image

Image.MAX_IMAGE_PIXELS = None
W, H = 8192, 4103
TOP, BOTTOM = 84.0, -57.995697
SHORE = 3.5
# Within `SHORE` all the same, but up a river, among lagoons and on canals.
NOT_BY_THE_SEA = {"GBR-CHESHIRE", "JPN-SANIN", "NLD-FR"}
# London, Hamburg, Bremen, Rotterdam, Antwerp, Rouen, Bordeaux, Shanghai and Bangkok.
UP_RIVER = {
    "GBR-LONDON", "DEU-HH", "DEU-HB", "NLD-ZH", "BEL-VAN", "FRA-NORMANDIE", "FRA-GUYENNE", "CHN-JS",
    "THA-CENTRAL-SIAM",
}


def miller(lat):
    return 1.25 * math.log(math.tan(math.pi / 4 + 0.4 * math.radians(lat)))


def to_pixel(lon, lat):
    y = (miller(TOP) - miller(lat)) / (miller(TOP) - miller(BOTTOM)) * H
    return (lon + 180) / 360 * W, y


def read_dbf(path, fields):
    data = open(path, "rb").read()
    count, header, size = struct.unpack("<IHH", data[4:12])
    at, offset, where = 32, 1, {}
    while data[at] != 13:
        name = data[at : at + 11].split(b"\0")[0].decode()
        where[name] = (offset, data[at + 16])
        offset += data[at + 16]
        at += 32
    out = []
    for i in range(count):
        row = data[header + i * size : header + (i + 1) * size]
        out.append({f: row[where[f][0] : sum(where[f])].decode("utf8", "replace").strip("\0 ") for f in fields})
    return out


def number(text):
    try:
        return float(text)
    except ValueError:
        return 0.0


def quoted(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def people_in_1925(places, items):
    """People in 1925 of each of `items`, and whether they are known better than from today's."""
    census = {}
    for r in csv.DictReader(open("tools/cities/people.csv", encoding="utf-8")):
        census.setdefault(r["wikidata"], []).append((int(r["year"]), int(r["people"])))
    figure = {}
    for item, rows in census.items():
        (y0, n0), (y1, n1) = min(rows), max(rows)
        figure[item] = n0 * (n1 / n0) ** ((1925 - y0) / (y1 - y0)) if y1 > y0 else n0
    place = {p["WIKIDATAID"]: p for p in places}

    def per_person(field, scale):
        by_country = {}
        for item, n in figure.items():
            if item in place and (then := number(place[item][field]) * scale):
                by_country.setdefault(place[item]["ADM0_A3"], []).append(n / then)
        world = statistics.median(r for rows in by_country.values() for r in rows)

        def ratio(country):
            rows = by_country.get(country, [])
            return (len(rows) * statistics.median(rows) + world) / (len(rows) + 1) if rows else world

        return ratio

    from_1950, from_today = per_person("POP1950", 1000), per_person("POP_MAX", 1)
    out = {}
    for item in items:
        p = place.get(item)
        if item in figure:
            out[item] = (figure[item], True)
        elif p and number(p["POP1950"]):
            out[item] = (number(p["POP1950"]) * 1000 * from_1950(p["ADM0_A3"]), True)
        else:
            today = number(p["POP_MAX"]) * from_today(p["ADM0_A3"]) if p else 0.0
            out[item] = (min(today, 300_000), False)
    return out


def main():
    province, states = {}, {}
    for line in open("assets/map/provinces.ron", encoding="utf-8"):
        if m := re.search(r'\(id: (\d+), key: "[^"]+", name: ".*?", owner: "\w+", .*?state: (\d+)\)', line):
            province[int(m[1])] = int(m[2])
        elif m := re.search(r'\(id: (\d+), key: "([^"]+)", name: ".*?", owner: "\w+", colony: \w+, .*?provinces', line):
            states[int(m[1])] = m[2]
    pixels = np.array(Image.open("assets/map/provinces.png"))
    assert pixels.shape == (H, W) and states, "not the map of the game"

    def state_at(lon, lat):
        x, y = to_pixel(lon, lat)
        x, y = int(x) % W, int(y)
        if not 0 <= y < H:
            return None
        # The coast of the map may leave a port in the water by a few pixels.
        for d in range(4):
            near = [province[p] for p in pixels[max(0, y - d) : y + d + 1, max(0, x - d) : x + d + 1].ravel().tolist() if p in province]
            if near:
                return states[max(sorted(set(near)), key=near.count)]
        return None

    seas = np.array(Image.open("assets/map/seas.png"))
    assert seas.shape == (H, W), "not the seas of the game"

    def to_sea(lon, lat):
        x, y = to_pixel(lon, lat)
        top, left = max(0, int(y) - 5), max(0, int(x) - 5)
        ys, xs = np.nonzero(seas[top : int(y) + 6, left : int(x) + 6])
        return np.hypot(xs + left + 0.5 - x, ys + top + 0.5 - y).min(initial=math.inf)

    raw = "data/raw/ne_10m_populated_places/ne_10m_populated_places.dbf"
    places = read_dbf(raw, ("NAME", "LONGITUDE", "LATITUDE", "POP1950", "POP_MAX", "ADM0_A3", "WIKIDATAID"))
    best = {}
    for p in places:
        p["at"] = (number(p["LONGITUDE"]), number(p["LATITUDE"]))
        p["state"] = state_at(*p["at"])
        rank = (number(p["POP1950"]), number(p["POP_MAX"]))
        if p["state"] and (p["state"] not in best or rank > best[p["state"]][0]):
            best[p["state"]] = (rank, p["WIKIDATAID"], p["at"])

    chosen = {s: (w, at, "greatest") for s, (_, w, at) in best.items()}
    capitals = {}
    countries = open("data/scenario/1925/countries.ron", encoding="utf-8").read()
    for tag, lon, lat in re.findall(r'\n\s+tag: "(\w+)",.*?capital_lon_lat: \(([-\d.]+), ([-\d.]+)\)', countries, re.S):
        lon, lat = float(lon), float(lat)
        near = min(places, key=lambda p: math.hypot((p["at"][0] - lon) * math.cos(math.radians(lat)), p["at"][1] - lat))
        if state := state_at(lon, lat):
            capitals[state] = tag
            if chosen.get(state, (None,))[0] != near["WIKIDATAID"]:
                print(f"{state}: capital of {tag}, {near['NAME']}, in place of {chosen.get(state)}", file=sys.stderr)
            chosen[state] = (near["WIKIDATAID"], near["at"], "capital")
    for row in csv.DictReader(open("tools/cities/chosen.csv", encoding="utf-8")):
        if not row["wikidata"]:
            chosen.pop(row["state"], None)
        else:
            chosen[row["state"]] = (row["wikidata"], (float(row["lon"]), float(row["lat"])), "by hand")

    names = {r["wikidata"]: r for r in csv.DictReader(open("tools/cities/names.csv", encoding="utf-8"))}
    people = people_in_1925(places, {w for w, _, _ in chosen.values()})
    towns = {
        s: int(n) * float(u)
        for s, n, u in re.findall(
            r'\(state: "([^"]+)", population: (\d+), urban: ([\d.]+)\)',
            open("data/scenario/1925/population.ron", encoding="utf-8").read(),
        )
    }
    lines, table = [], []
    for state, (item, (lon, lat), _) in sorted(chosen.items()):
        n = names[item]
        en, pt = n["en_1925"] or n["en"], n["pt_1925"] or n["pt"]
        here, known = people[item]
        if not known:
            here = min(here, towns[state])
        share = here / towns[state] if towns[state] else 0.0
        table.append((here, en, state, towns[state]))
        by_sea = to_sea(round(lon, 4), round(lat, 4)) <= SHORE and state not in NOT_BY_THE_SEA
        assert not (by_sea and state in UP_RIVER), state
        water = ", sea: true" if by_sea else ", river: true" if state in UP_RIVER else ""
        lines.append(
            f"    (state: {quoted(state)}, en: {quoted(en)}, pt: {quoted(pt)}, "
            f"at: ({lon:.4f}, {lat:.4f}), share: {share:.3f}{water}),\n"
        )
    with open("data/map/cities.ron", "w", encoding="utf-8") as out:
        out.write(
            "// Between Frontiers: the city of each state, drawn on the map up close. Written by\n"
            "// tools/cities/cities.py, do not edit; the rule and the places chosen by hand are in\n"
            "// docs/map-pipeline.pt-BR.md, \"Cidades\". `at` is longitude and latitude; `share` is\n"
            "// the people of the city over those in the towns of its state, in 1925; `sea`: ships lie off\n"
            "// it; `river`: a ship comes up its river. Sources: Natural Earth 1:10m populated places\n"
            "// (public domain); names and censuses from Wikidata (CC0).\n[\n"
        )
        out.writelines(lines)
        out.write("]\n")
    print(len(lines), "cities;", len(states) - len(lines), "states without one:", sorted(set(states.values()) - set(chosen)))
    if "--table" in sys.argv:
        for here, en, state, urban in sorted(table, reverse=True):
            print(f"{en};{state};{here:.0f};{urban:.0f}")


main()
