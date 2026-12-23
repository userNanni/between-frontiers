"""Builds assets/map/forest.png: how wooded each place is, for the map up close.

Run from the repository root:

    python3 -I tools/forest/cover.py read WORK [west south east north]
    python3 -I tools/forest/cover.py write WORK assets/map/forest.png

Reads the discrete classification of 2019 of the Copernicus Global Land Cover at 100 m (Zenodo
record 3939050, CC BY 4.0) over the network, block by block, on one connection: about 1.7 GB pass
by and the raw file is not kept, nor ever written to disk. The grid is written only if the MD5 of
the whole file is that of the record. With a window in degrees only its blocks are read, for a
trial, and there is no MD5 to check. WORK (6 MB) holds the share of each texel under trees between
the two steps and can go afterwards.

The year 2019 only says where in a state the woods are. How much there is comes from `forest_km2`
of 1925: the client takes the most wooded places of each state until it has that much.

The value of a texel of the grid: 64 to 255 is the share of the land under trees in
2019, open woods counting by half; 0 to 60 where there is none, greater the nearer to woods, for the
states that had more of them in 1925. The sea is 0.
"""

import concurrent.futures
import hashlib
import math
import struct
import sys
import time
import urllib.request

import numpy as np
from PIL import Image

URL = (
    "https://zenodo.org/api/records/3939050/files/"
    "PROBAV_LC100_global_v3.0.1_2019-nrt_Discrete-Classification-map_EPSG-4326.tif/content"
)
MD5 = "6898fbe3fb46a1110cd65e3a81ed7624"
SIZE, COLUMNS, ROWS, TILE = 1008, 362880, 141120, 256  # pixels a degree; the first is 180 W, 80 N
CHUNK = 1 << 20
W, H = 8192, 4103
TOP, BOTTOM = 84.0, -57.995697

# Closed woods are over 70 % under trees, open ones 15 to 70 %.
TREES = np.zeros(256, np.uint16)
TREES[111:117] = 100
TREES[121:127] = 50
LAND = np.ones(256, np.uint16)
LAND[[0, 80, 200, 255]] = 0


def miller(lat):
    return 1.25 * np.log(np.tan(np.pi / 4 + 0.4 * np.radians(lat)))


# The texel of the grid of each column and row of the source.
X = (np.arange(COLUMNS) + 0.5) / COLUMNS * W
Y = (miller(TOP) - miller(80 - (np.arange(ROWS) + 0.5) / SIZE)) / (miller(TOP) - miller(BOTTOM)) * H
X, Y = X.astype(np.int32), Y.astype(np.int32)


def fetch(start, end):
    """The bytes from `start` to `end`, piece by piece; goes on where the connection dropped."""
    failures = 0
    while start < end:
        try:
            head = {"User-Agent": "map-data-script/1.0", "Range": f"bytes={start}-{end - 1}"}
            with urllib.request.urlopen(urllib.request.Request(URL, headers=head), timeout=60) as r:
                assert r.status == 206, r.status
                while piece := r.read(min(CHUNK, end - start)):
                    start += len(piece)
                    failures = 0
                    yield piece
        except OSError as e:
            failures += 1
            if failures > 8:
                raise
            print(f"at byte {start}: {e}; again", file=sys.stderr)
            time.sleep(5 * failures)


def directory():
    """Size of the file, and offset and length of each of its blocks."""
    head = urllib.request.Request(URL, headers={"User-Agent": "map-data-script/1.0", "Range": "bytes=0-15"})
    with urllib.request.urlopen(head, timeout=60) as r:
        size, first = int(r.headers["Content-Range"].split("/")[1]), r.read()
    assert first[:4] == b"II+\0", "not a little-endian BigTIFF"
    at = struct.unpack("<Q", first[8:])[0]
    count = struct.unpack("<Q", b"".join(fetch(at, at + 8)))[0]
    raw, tags = b"".join(fetch(at + 8, at + 8 + 20 * count)), {}
    for i in range(count):
        tag, _, n, value = struct.unpack("<HHQQ", raw[20 * i : 20 * i + 20])
        tags[tag] = (n, value)
    assert (tags[256][1], tags[257][1], tags[322][1], tags[259][1]) == (COLUMNS, ROWS, TILE, 8)
    n = tags[324][0]
    table = lambda tag: np.frombuffer(b"".join(fetch(tags[tag][1], tags[tag][1] + 8 * n)), "<u8")
    return size, table(324), table(325)


def reduce(block, data):
    """Sums of trees and of land of a block over the texels it falls on."""
    import zlib

    across = math.ceil(COLUMNS / TILE)
    row, column = block // across * TILE, block % across * TILE
    tile = np.frombuffer(zlib.decompress(data), np.uint8).reshape(TILE, TILE)
    tile = tile[: ROWS - row, : COLUMNS - column]
    x, y = X[column : column + tile.shape[1]], Y[row : row + tile.shape[0]]
    at_x, at_y = np.flatnonzero(np.diff(x, prepend=-1)), np.flatnonzero(np.diff(y, prepend=-1))
    sums = [
        np.add.reduceat(np.add.reduceat(table[tile], at_y, 0, dtype=np.uint32), at_x, 1) for table in (TREES, LAND)
    ]
    return y[at_y[0]], x[at_x[0]], sums


def blur(a, reach):
    """Box blur, around the world to the sides."""
    for axis in (0, 1):
        a = np.pad(a, [(reach + 1, reach) if i == axis else (0, 0) for i in (0, 1)], mode="wrap" if axis else "edge")
        c = np.cumsum(a, axis, dtype=np.float64)
        n = 2 * reach + 1
        a = ((c[n:] - c[:-n]) if axis == 0 else (c[:, n:] - c[:, :-n])).astype(np.float32) / n
    return a


def read(work, window):
    size, offsets, lengths = directory()
    across = math.ceil(COLUMNS / TILE)
    blocks = np.flatnonzero(lengths)
    if window:
        west, south, east, north = window
        c, r = blocks % across * TILE / SIZE - 180, 80 - blocks // across * TILE / SIZE
        step = TILE / SIZE
        blocks = blocks[(c + step > west) & (c < east) & (r > south) & (r - step < north)]
    blocks = blocks[np.argsort(offsets[blocks], kind="stable")]
    print(len(blocks), "blocks,", round(float(lengths[blocks].sum()) / 1e6, 1), "MB", flush=True)

    trees, land = np.zeros((H, W), np.uint32), np.zeros((H, W), np.uint32)
    jobs = []

    def settle(most):
        while len(jobs) > most:
            y, x, (t, l) = jobs.pop(0).result()
            # The source goes a little further south than the map.
            rows = max(0, min(t.shape[0], H - y))
            trees[y : y + rows, x : x + t.shape[1]] += t[:rows]
            land[y : y + rows, x : x + l.shape[1]] += l[:rows]

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        if window:
            # Neighbours lie together in the file: a request for each run of them.
            runs = np.split(blocks, np.flatnonzero(np.diff(offsets[blocks].astype(np.int64)) > 1 << 17) + 1)
            for run in runs:
                start = int(offsets[run[0]])
                held = b"".join(fetch(start, int(offsets[run[-1]] + lengths[run[-1]])))
                print("read", len(held), "bytes", flush=True)
                for b in run.tolist():
                    o = int(offsets[b]) - start
                    jobs.append(pool.submit(reduce, b, held[o : o + int(lengths[b])]))
        else:
            digest, held, start, told = hashlib.md5(), bytearray(), 0, 0
            waiting = iter([(int(offsets[b]), int(lengths[b]), b) for b in blocks.tolist()])
            block = next(waiting, None)
            for piece in fetch(0, size):
                digest.update(piece)
                held += piece
                end = start + len(held)
                while block and block[0] + block[1] <= end:
                    o = block[0] - start
                    jobs.append(pool.submit(reduce, block[2], bytes(held[o : o + block[1]])))
                    block = next(waiting, None)
                keep = min(block[0], end) if block else end
                del held[: keep - start]
                start = keep
                settle(4000)
                if end - told > 100e6:
                    told = end
                    print(f"{end / 1e6:.0f} of {size / 1e6:.0f} MB", flush=True)
            assert block is None, "blocks were left"
            assert digest.hexdigest() == MD5, "the file is not the one of the record"
        settle(0)

    print("trees over the land read:", round(float(trees.sum() / 100 / max(int(land.sum()), 1)), 3))
    share = np.round(trees / np.maximum(land, 1) * 2.55).astype(np.uint8)
    np.savez_compressed(work, share=share, land=land > 0)


def write(work, out):
    with np.load(work) as grid:
        share = grid["share"]
    # Nearness to woods, on a grid four times as coarse.
    coarse = np.pad(share, ((0, -H % 4), (0, 0))).reshape(-1, 4, W // 4, 4).mean((1, 3), dtype=np.float32) / 255
    near = sum(blur(coarse, r) for r in (1, 4, 12, 40)) / 4
    near = np.asarray(Image.fromarray(near).resize((W, near.shape[0] * 4), Image.BILINEAR))[:H]
    # In steps the eye does not tell, and nothing at sea: a third off the file.
    woods = 64 + np.round(share.astype(np.float32) * 0.749 / 8) * 8
    value = np.where(share > 0, np.minimum(woods, 255), np.round(15 * np.sqrt(np.clip(near, 0, 1))) * 4)
    value[np.asarray(Image.open("assets/map/provinces.png")) == 0] = 0
    Image.fromarray(value.astype(np.uint8)).save(out, optimize=True)


if sys.argv[1] == "read":
    read(sys.argv[2], [float(v) for v in sys.argv[3:7]])
else:
    write(*sys.argv[2:4])
