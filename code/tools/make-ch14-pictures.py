"""Chapter 14's pictures, from true data: two Sentinel-2 pictures and the outline of Bellandur Lake.
before.bmp, after.bmp: 408 x 200 dots, 10 metres a dot, cut from the same place in both pictures, colours not touched.
lake.bmp: white where OpenStreetMap (Overture Maps 2026-12-16) says "Bellandur Lake", black elsewhere.
    python3 code/tools/make-ch14-pictures.py FOLDER       # needs Pillow, numpy, pyarrow; FOLDER has tools/area.py and data/
                                                          # (photo-20260211.png, photo-20261123.png, water.parquet)
    python3 code/tools/make-ch14-pictures.py figures      # after the program mark: writes the book's pictures, 3 times as big
Credit: Contains modified Copernicus Sentinel data 2026. (c) OpenStreetMap contributors, Overture Maps Foundation (ODbL)."""
import os, struct, sys
from PIL import Image
OUT = "code/ch14-before-and-after/photos/"
if sys.argv[1] == "figures":
    for name, out in (("before", "1-february"), ("after", "2-november"), ("lake", "4-outline"), ("marked", "5-marked")):
        im = Image.open(OUT + name + ".bmp").convert("RGB")
        im.resize((im.width * 3, im.height * 3), Image.NEAREST).save(f"figures/fig-14-{out}.png", optimize=True)
    sys.exit()
import numpy as np
import pyarrow.parquet as pq
sys.path.insert(0, os.path.join(sys.argv[1], "tools"))
from area import utm, X0, Y0, SIDE
DATA = os.path.join(sys.argv[1], "data", "")
LEFT, TOP, WIDE, HIGH = 788, 840, 408, 200                  # the cut, in dots of the big pictures
WEST = 699960 + (X0 - 699960) // 10 * 10 + LEFT * 10              # the satellite's own 10 m grid (UTM zone 43 north)
NORTH = 1500000 - (1500000 - (Y0 + SIDE)) // 10 * 10 - TOP * 10


def outer_rings(wkb):
    """The outer edge of each part of a polygon or multipolygon, as longitude, latitude."""
    e, at = "<" if wkb[0] else ">", 5
    kind, = struct.unpack_from(e + "I", wkb, 1)
    parts = 1
    if kind == 6:
        parts, = struct.unpack_from(e + "I", wkb, 5); at = 9
    for _ in range(parts):
        if kind == 6:
            at += 5
        rings, = struct.unpack_from(e + "I", wkb, at); at += 4
        for r in range(rings):
            n, = struct.unpack_from(e + "I", wkb, at); at += 4
            if r == 0:
                yield np.frombuffer(wkb, e + "f8", 2 * n, at).reshape(-1, 2)
            at += 16 * n


for day, name in (("20260211", "before"), ("20261123", "after")):
    im = Image.open(DATA + f"photo-{day}.png").convert("RGB")
    im.crop((LEFT, TOP, LEFT + WIDE, TOP + HIGH)).save(OUT + name + ".bmp")
inside = np.zeros((HIGH, WIDE), bool)
yy, xx = np.mgrid[0:HIGH, 0:WIDE] + 0.5                     # the middle of each dot
for row in pq.read_table(DATA + "water.parquet").to_pylist():
    if (row["names"] or {}).get("primary") != "Bellandur Lake":
        continue
    assert all(s["dataset"] == "OpenStreetMap" for s in row["sources"])
    for ring in outer_rings(row["geometry"]):
        east, north = utm(ring[:, 1], ring[:, 0])
        px, py = (east - WEST) / 10, (NORTH - north) / 10
        part = np.zeros_like(inside)
        for x1, y1, x2, y2 in zip(px[:-1], py[:-1], px[1:], py[1:]):
            if y1 != y2:
                part ^= ((y1 > yy) != (y2 > yy)) & (xx < (x2 - x1) * (yy - y1) / (y2 - y1) + x1)
        inside |= part
Image.fromarray((inside * 255).astype("uint8")).convert("RGB").save(OUT + "lake.bmp")
print(WEST, NORTH, inside.sum(), "dots in the lake")
