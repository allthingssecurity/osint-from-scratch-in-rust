"""Chapter 10's data, cut out of OpenStreetMap data as Overture Maps publishes it (release 2026-12-16, about 12 x 12 km of Bangalore).
    python3.14 code/tools/make-ch10-places.py FOLDER     # from the book's folder; FOLDER holds the parquet files; needs pyarrow and numpy
It writes code/ch10-read-the-place/places.txt (what the programs read) and code/tools/ch10-map.json (shapes for the two maps in the book).
Only features whose sources all say OpenStreetMap are used. (c) OpenStreetMap contributors, Overture Maps Foundation; both files are under the ODbL 1.0.

- lake: water with a name, 1 hectare or more, its middle at least 1 km inside the square, so that everything within 1 km of it is in the data.
- rail: tracks of the big railway (no metro, nothing that is only planned), a spot about every 100 metres, none closer than 60 metres to another one.
  Tracks that leave the square are followed for up to 3 km.
- tower: water towers. station: metro stations. For shapes we take the middle (halfway between the ends, north to south and west to east)."""
import json, struct, sys
import numpy as np, pyarrow.parquet as pq

SOUTH, NORTH, WEST, EAST = 12.9110, 13.0209, 77.5698, 77.6841      # the square for which the data was fetched
UP, ACROSS = 111000.0, 108000.0                                    # metres for one degree, as in the chapter


def shapes(b, o=0):
    """WKB -> a list of (kind, points as [east, north])."""
    e = "<" if b[o] == 1 else ">"
    kind, n = struct.unpack_from(e + "II", b, o + 1)
    if kind == 1:
        return [("point", np.frombuffer(b, e + "f8", 2, o + 5).reshape(1, 2))], o + 21
    o += 9
    if kind == 2:
        return [("line", np.frombuffer(b, e + "f8", 2 * n, o).reshape(-1, 2))], o + 16 * n
    out = []
    for i in range(n):
        if kind == 3:
            k = struct.unpack_from(e + "I", b, o)[0]
            out.append(("hole" if i else "outer", np.frombuffer(b, e + "f8", 2 * k, o + 4).reshape(-1, 2)))
            o += 4 + 16 * k
        else:
            more, o = shapes(b, o)
            out += more
    return out, o


def load(name):
    for x in pq.read_table(f"{sys.argv[1]}/{name}.parquet").to_pylist():
        if x["sources"] and all(s["dataset"] == "OpenStreetMap" for s in x["sources"]):
            x["shapes"] = shapes(x["geometry"])[0]
            x["name"] = (x["names"] or {}).get("primary")
            yield x


def hectares(x):
    total = 0
    for kind, p in x["shapes"]:
        if kind in ("outer", "hole"):
            a, b = (p[:, 0] - WEST) * ACROSS, (p[:, 1] - SOUTH) * UP
            total += (1 if kind == "outer" else -1) * abs(np.dot(a[:-1], b[1:]) - np.dot(a[1:], b[:-1])) / 2
    return total / 10000


def middle(x):
    p = np.vstack([p for kind, p in x["shapes"] if kind != "hole"])
    return (p.min(0) + p.max(0)) / 2


def inside(m, edge=0.0):
    return (m[1] - SOUTH) * UP >= edge and (NORTH - m[1]) * UP >= edge and (m[0] - WEST) * ACROSS >= edge and (EAST - m[0]) * ACROSS >= edge


def steps(p, size=100.0):
    q = p * [ACROSS, UP]
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(q, axis=0).T))]
    t = np.linspace(0, d[-1], max(1, int(np.ceil(d[-1] / size))) + 1)
    return np.c_[np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1])]


def short(p):
    return [[round(float(a), 5), round(float(b), 5)] for a, b in p]


water = [x for x in load("water") if x["class"] in ("lake", "water", "pond", "reservoir", "basin")]
lakes = sorted((x for x in water if x["name"] and hectares(x) >= 1 and inside(middle(x), 1000)), key=lambda x: x["name"])
infra = list(load("infrastructure"))
towers = [x for x in infra if x["class"] == "water_tower" and inside(middle(x))]
stations = [x for x in infra if x["class"] == "subway_station" and inside(middle(x))]
tracks = list(load("segment"))
rail = [p for x in tracks if x["subtype"] == "rail" and x["class"] == "standard_gauge" for _, p in x["shapes"]]
metro = [p for x in tracks if x["subtype"] == "rail" and x["class"] == "subway" for _, p in x["shapes"]]
spots = []
for p in rail:
    for s in steps(p):
        if inside(s, -3000) and all(np.hypot(*((s - q) * [ACROSS, UP])) >= 60 for q in spots):
            spots.append(s)

# Metro stations and lakes keep their names. Towers mostly have none.
out = ["credit,(c) OpenStreetMap contributors and Overture Maps Foundation (licence: ODbL 1.0)"]
for kind, things in (("lake", lakes), ("station", stations), ("tower", towers)):
    for x in things:
        m, name = middle(x), (x["name"] or "no name").replace(",", "")
        out.append(f"{kind},{m[1]:.4f},{m[0]:.4f},{name}")
out += [f"rail,{s[1]:.4f},{s[0]:.4f},railway line" for s in sorted(spots, key=lambda s: (round(s[0], 3), s[1]))]
open("code/ch10-read-the-place/places.txt", "w").write("\n".join(out) + "\n")
print(len(lakes), "lakes,", len(stations), "stations,", len(towers), "towers,", len(spots), "spots on the railway")
print("no name, 0.5 hectare or more, 1 km inside:", sum(1 for x in water if not x["name"] and hectares(x) >= 0.5 and inside(middle(x), 1000)))


def near(p):   # the second map: the answer and what is round it
    return p[:, 0].max() > 77.6555 and p[:, 0].min() < 77.6715 and p[:, 1].max() > 12.9925 and p[:, 1].min() < 13.0015


def clip(p):   # only the points inside a slightly bigger frame, so that the file stays small
    keep = (p[:, 0] > 77.650) & (p[:, 0] < 77.677) & (p[:, 1] > 12.989) & (p[:, 1] < 13.005)
    keep = keep | np.r_[keep[1:], False] | np.r_[False, keep[:-1]]
    return p[keep]


thin = lambda p, n: np.vstack([p[::n], p[-1:]])
json.dump({
    "credit": "(c) OpenStreetMap contributors, Overture Maps Foundation, ODbL 1.0",
    "square": [SOUTH, NORTH, WEST, EAST],
    "lakes": [{"name": x["name"], "middle": short([middle(x)])[0], "shapes": [[k, short(thin(p, 4) if len(p) > 80 else p)] for k, p in x["shapes"]]} for x in lakes],
    "rail": [short(p) for p in rail], "stations": [short([middle(x)])[0] for x in stations], "towers": [short([middle(x)])[0] for x in towers],
    "near_water": [[k, short(p)] for x in water if hectares(x) > 0.5 for k, p in x["shapes"] if near(p)],
    "near_rail": [short(clip(p)) for p in rail if near(p)], "near_metro": [short(clip(p)) for p in metro if near(p)],
}, open("code/tools/ch10-map.json", "w"), separators=(",", ":"))
