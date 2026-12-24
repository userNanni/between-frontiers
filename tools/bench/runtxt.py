#!/usr/bin/env python3
"""O run.txt de uma rodada guardada, comprimido (run.txt.zst) ou não.

    runtxt.py CAMINHO/run.txt | grep confidence      lê o que houver, sem mudar nada em disco

    from runtxt import open_run
    for line in open_run(os.path.join(folder, "run", "run.txt")): ...

O caminho é sempre o do run.txt; o .zst é procurado quando ele não existe. Fora daqui, `zstdcat`
lê o mesmo arquivo.
"""

import os
import shutil
import sys

LEVEL = 10


def _zstd():
    from compression import zstd  # Python 3.14
    return zstd


def open_run(path):
    if os.path.exists(path):
        return open(path, encoding="utf-8", errors="replace")
    packed = path + ".zst"
    if not os.path.exists(packed):
        raise FileNotFoundError(f"{path} (nem {os.path.basename(packed)})")
    return _zstd().open(packed, "rt", encoding="utf-8", errors="replace")


def same_bytes(a, b):
    while True:
        x, y = a.read(1 << 20), b.read(1 << 20)
        if x != y:
            return False
        if not x:
            return True


def pack(path):
    """Replaces `path` by `path`.zst once the copy reads back equal. Without zstd it stays as it is."""
    try:
        zstd = _zstd()
    except ImportError:
        return False
    tmp = path + ".zst.tmp"
    with open(path, "rb") as src, zstd.open(tmp, "wb", level=LEVEL) as dst:
        shutil.copyfileobj(src, dst, 1 << 20)
    with open(path, "rb") as src, zstd.open(tmp, "rb") as back:
        equal = same_bytes(src, back)
    if not equal:
        os.remove(tmp)
        return False
    os.replace(tmp, path + ".zst")
    os.remove(path)
    return True


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    try:
        with open_run(sys.argv[1]) as run:
            shutil.copyfileobj(run, sys.stdout)
    except BrokenPipeError:
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
