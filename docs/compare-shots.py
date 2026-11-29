#!/usr/bin/env python3
"""Compare new platform screenshots with the committed ones.

    docs/compare-shots.py NEW_DIR [OLD_DIR]

For each platform-*.png in OLD_DIR (default: docs/), reports how many
pixels of the one in NEW_DIR differ noticeably, as a Markdown table
on stdout (the screenshots workflow adds it to the run's summary). Exits 0
either way: it's for a person to look at, since fonts and anti-aliasing
move a few pixels between runs.

Only the standard library: PNGs are decoded here (8-bit RGB or RGBA, not
interlaced, which is what the capture tools write).
"""

import struct
import sys
import zlib
from pathlib import Path

# A pixel counts as changed when any channel moves more than this.
THRESHOLD = 24


def read_png(path):
    data = Path(path).read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos, idat, width = 8, b"", None
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos : pos + 8])
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            if depth != 8 or color not in (2, 6) or interlace:
                raise ValueError(f"unsupported PNG (depth {depth}, colour {color})")
            channels = 3 if color == 2 else 4
        elif kind == b"IDAT":
            idat += chunk
        elif kind == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(idat)
    stride = width * channels
    rows, prev, i = [], bytearray(stride), 0
    for _ in range(height):
        kind, line = raw[i], bytearray(raw[i + 1 : i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - channels] if x >= channels else 0
            b = prev[x]
            c = prev[x - channels] if x >= channels else 0
            if kind == 1:
                line[x] = (line[x] + a) & 255
            elif kind == 2:
                line[x] = (line[x] + b) & 255
            elif kind == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line))
        prev = line
    return width, height, channels, rows


def changed_share(old, new):
    (w1, h1, c1, r1), (w2, h2, c2, r2) = old, new
    if (w1, h1) != (w2, h2):
        return None
    changed = 0
    for a, b in zip(r1, r2):
        for x in range(w1):
            p, q = a[x * c1 : x * c1 + 3], b[x * c2 : x * c2 + 3]
            if any(abs(p[k] - q[k]) > THRESHOLD for k in range(3)):
                changed += 1
    return changed / (w1 * h1)


def main():
    new_dir = Path(sys.argv[1])
    old_dir = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("docs")
    print("| Screenshot | Changed pixels |")
    print("| --- | --- |")
    # The committed ones (this system's, in the workflow) and their new takes.
    for old in sorted(old_dir.glob("platform-*.png")):
        new = new_dir / old.name
        if not new.exists():
            note = "not taken"
        else:
            try:
                share = changed_share(read_png(old), read_png(new))
                note = "different size" if share is None else f"{share:.2%}"
            except ValueError as e:
                note = f"can't compare: {e}"
        print(f"| {new.name} | {note} |")


if __name__ == "__main__":
    main()
