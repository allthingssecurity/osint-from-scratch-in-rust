"""The two lists of chapter 22, cut out of two big public files that were downloaded on 23 December 2026.
    python3.14 code/tools/make-ch22-data.py PLANES.tar SHIPS.zip       # from the book's folder; about 20 seconds
  PLANES.tar  the first 300 MB of adsb.lol's file for 22 November 2026 (v2026.11.22-prod-0), under the ODbL 1.0
  SHIPS.zip   AIS_2023_12_24.zip from marinecadastre.gov (NOAA and partners), under CC0
planes.txt: flight,time,north,east,feet. Flights of airlines, in the air, within 60 km of the lake of the story, 19:30 to 21:00 Indian time.
ships.txt:  ship,time,north,east,knots. Cargo ships and tankers in a piece of sea off Florida, the whole day, world time."""
import csv, datetime, gzip, io, json, math, re, sys, tarfile, time, zipfile
OUT = "code/ch22-what-flew-over/data/"
LAKE = (13.145, 77.580)                                  # the lake is made up, so we chose the spot
SMALL = {"H25B", "GLEX", "E35L", "GLF6", "C25A", "BE20"}  # business planes: never in our list
clock = lambda seconds: time.strftime("%H:%M:%S", time.gmtime(seconds))


def planes(path):
    begin = datetime.datetime(2026, 11, 22, 14, 0, tzinfo=datetime.timezone.utc).timestamp(); flights = {}
    try:
        for member in (tar := tarfile.open(path, "r|")):
            if not member.isfile() or "trace" not in member.name: continue
            raw = tar.extractfile(member).read()
            try: d = json.loads(gzip.decompress(raw) if raw[:2] == b"\x1f\x8b" else raw)
            except (OSError, ValueError, EOFError): continue
            if d.get("t") in SMALL: continue
            name = ""
            for p in d.get("trace", []):
                if len(p) > 8 and p[8] and p[8].get("flight"): name = p[8]["flight"].strip()
                t = d["timestamp"] + p[0]
                if not begin <= t <= begin + 5400 or not isinstance(p[3], (int, float)): continue
                if not re.fullmatch(r"[A-Z]{3}\d\w*", name): continue      # three letters for an airline, then a number
                if math.hypot((p[1] - LAKE[0]) * 111, (p[2] - LAKE[1]) * 108) < 60:
                    flights.setdefault(name, []).append((t, p[1], p[2], p[3]))
    except tarfile.ReadError: pass                       # we have only the first part of the file, so it ends in the middle
    with open(OUT + "planes.txt", "w") as f:
        for name, rows in sorted(flights.items(), key=lambda x: x[1][0]):
            for t, north, east, feet in rows: f.write(f"{name},{clock(t + 19800)},{north:.4f},{east:.4f},{feet}\n")
            print(name, len(rows), clock(rows[0][0] + 19800), clock(rows[-1][0] + 19800))


def ships(path):
    z = zipfile.ZipFile(path); r = csv.reader(io.TextIOWrapper(z.open(z.namelist()[0]), "utf8", errors="replace")); next(r); found = {}
    for x in r:
        if 26.3 <= float(x[2]) < 27.7 and -80.0 < float(x[3]) < -79.0 and x[10] and 70 <= int(float(x[10])) <= 89:
            found.setdefault(x[0], []).append((x[1][11:19], float(x[2]), float(x[3]), float(x[4] or 0)))
    crossed = []
    for number, rows in found.items():
        rows.sort()
        for a, b in zip(rows, rows[1:]):                  # last heard north of the strip, next heard south of it, and never slow
            if a[1] > 27.2 and b[1] < 26.7 and min(a[3], b[3]) > 8.5: crossed.append((a[0], number))
    letters = {number: "ABCDE"[i] for i, (_, number) in enumerate(sorted(crossed, reverse=True))}
    print(len(found), "ships,", sum(map(len, found.values())), "lines;", len(letters), "with a letter")
    with open(OUT + "ships.txt", "w") as f:
        for number, rows in sorted(found.items(), key=lambda x: (letters.get(x[0], "Z"), x[1][0])):
            for t, north, east, knots in rows: f.write(f"{letters.get(number, 'other')},{t},{north:.4f},{east:.4f},{knots}\n")


planes(sys.argv[1]); ships(sys.argv[2])
