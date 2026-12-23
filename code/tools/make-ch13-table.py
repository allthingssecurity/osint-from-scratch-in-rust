"""Chapter 13's table: rain and highest temperature in Bangalore for each day of August 2024.
    python3 code/tools/make-ch13-table.py FILE     # from the book's folder
FILE is IN009010100.csv of NOAA's GHCN-Daily (Global Historical Climatology Network daily), station IN009010100.
There, rain is in tenths of a millimetre and temperature in tenths of a degree. We divide by ten and change nothing else.
A day without a value gets a "-". It writes code/ch13-did-it-rain-that-day/august-2024.txt."""
import csv, sys
found = {}
for row in csv.reader(open(sys.argv[1])):
    if row[1].startswith("202408") and row[2] in ("PRCP", "TMAX"):
        assert row[5] == "", "NOAA marked this value as bad"
        found[int(row[1][6:]), row[2]] = f"{int(row[3]) / 10:.1f}"
with open("code/ch13-did-it-rain-that-day/august-2024.txt", "w") as out:
    for day in range(1, 32):
        out.write(f"{day},{found.get((day, 'PRCP'), '-')},{found.get((day, 'TMAX'), '-')}\n")
