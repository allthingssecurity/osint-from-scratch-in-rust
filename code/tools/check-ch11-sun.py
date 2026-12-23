"""Chapter 11: compare the book's simple sun with a much better one (the formulas of NOAA's solar calculator, after Jean Meeus).
    python3 code/tools/check-ch11-sun.py       # from the book's folder; plain Python, no packages
It prints the small table of the sun's spot, and how far the book's program is off at Cubbon Park. Air bends the light of a low sun a little; that isn't
in here (less than 0.05 degrees when the sun is 20 degrees high)."""
from datetime import date, datetime, timedelta
from math import acos, asin, atan2, cos, degrees, radians, sin, tan
NORTH, EAST = 12.9763, 77.5929
BOOK = {(2024, 8, 14): (14.2, 5), (2026, 12, 23): (-23.4, -1)}     # what the program is told: spot north, minutes the sun is late


def noaa(t):
    """t in Indian time -> (degrees north of the sun's spot, minutes the sun is late against the clock)."""
    u = t - timedelta(hours=5, minutes=30)
    jd = u.toordinal() + 1721424.5 + (u.hour + u.minute / 60 + u.second / 3600) / 24
    c = (jd - 2451545) / 36525
    l = radians((280.46646 + c * (36000.76983 + c * 0.0003032)) % 360)
    m = radians(357.52911 + c * (35999.05029 - 0.0001537 * c))
    e = 0.016708634 - c * (0.000042037 + 0.0000001267 * c)
    centre = sin(m) * (1.914602 - c * (0.004817 + 0.000014 * c)) + sin(2 * m) * (0.019993 - 0.000101 * c) + sin(3 * m) * 0.000289
    om = radians(125.04 - 1934.136 * c)
    lam = radians(degrees(l) + centre - 0.00569 - 0.00478 * sin(om))
    eps = radians(23 + (26 + (21.448 - c * (46.815 + c * (0.00059 - c * 0.001813))) / 60) / 60 + 0.00256 * cos(om))
    dec = degrees(asin(sin(eps) * sin(lam)))
    y = tan(eps / 2) ** 2
    eot = 4 * degrees(y * sin(2 * l) - 2 * e * sin(m) + 4 * e * y * sin(m) * cos(2 * l) - y * y / 2 * sin(4 * l) - 1.25 * e * e * sin(2 * m))
    return dec, -eot


def height(sun_north, late, t):
    """-> sun's height and its direction (degrees from north over east) at Cubbon Park."""
    minutes = t.hour * 60 + t.minute + t.second / 60
    sun_east = 82.5 - (minutes - 720 - late) / 4
    a, b, d = radians(NORTH), radians(sun_north), radians(EAST - sun_east)
    h = asin(sin(a) * sin(b) + cos(a) * cos(b) * cos(d))
    az = degrees(atan2(sin(radians(sun_east - EAST)) * cos(b), cos(a) * sin(b) - sin(a) * cos(b) * cos(d))) % 360
    return degrees(h), az


def true(t): return height(*noaa(t), t)
def shadow(h): return 4 / tan(radians(h))


def times(day, find, want=5.4):
    """The two times on a day when the shadow of a 4 m lamp is 5.4 m long (to a second)."""
    out, last = [], None
    for s in range(6 * 3600 + 1800, 18 * 3600, 5):
        t = datetime(*day) + timedelta(seconds=s)
        h = find(t)[0]
        now = h > 0 and shadow(h) < want
        if last is not None and now != last: out.append(t.strftime("%H:%M:%S"))
        last = now
    return out


if __name__ == "__main__":
    print("The sun's spot at noon, Indian time")
    for d in ((2026, 3, 21), (2026, 4, 28), (2026, 6, 21), (2024, 8, 14), (2026, 8, 14), (2026, 9, 23), (2026, 11, 3), (2027, 2, 11), (2026, 12, 23), (2026, 12, 24)):
        n, l = noaa(datetime(*d, 12)); print(d, f"north {n:.2f}, the sun is late by {l:.1f} minutes")
    for t in (datetime(2024, 8, 14, 16, 5), datetime(2026, 12, 23, 8, 10)):
        h, az = true(t); print(t, f"true: height {h:.2f}, direction {az:.0f}, shadow of the lamp {shadow(h):.2f} m")
        n, l = noaa(t); print("   sun's spot", round(n, 2), "north,", round(82.5 - (t.hour * 60 + t.minute - 720 - l) / 4, 2), "east")
    print("Largest error of the book's sun over the day, while the sun is up more than 5 degrees")
    for d, (n, l) in BOOK.items():
        book = lambda t: height(n, l, t)
        worst = max(abs(book(t)[0] - true(t)[0]) for t in (datetime(*d) + timedelta(minutes=k) for k in range(360, 1110, 5)) if true(t)[0] > 5)
        print(d, f"{worst:.2f} degrees; 5.4 m by the book", times(d, book), "by the better formula", times(d, true))
    print("Shadow measured a bit wrong, 14 August 2024, better formula, afternoon")
    for w in (5.0, 5.2, 5.4, 5.6, 5.8): print(w, times((2024, 8, 14), true, w)[1])
    n, l = noaa(datetime(2024, 8, 14, 16, 5))
    print("If we forget that the sun is late:", times((2024, 8, 14), lambda t: height(n, 0, t)))
    south = [k for k in range(366) if any(true(datetime(2026, 1, 1, h, 30) + timedelta(days=k))[1] > 270 for h in range(13, 18))]
    print("Days of 2026 on which some afternoon shadow (13:30 to 17:30) falls to the south of east:", date(2026, 1, 1) + timedelta(days=south[0]), "to", date(2026, 1, 1) + timedelta(days=south[-1]))
    print("On which days is the shadow 5.4 m (5.3 to 5.5) at 16:05?")
    for k in range(366):
        t = datetime(2024, 1, 1, 16, 5) + timedelta(days=k); h, az = true(t)
        if 5.3 < shadow(h) < 5.5: print(t.date(), f"{shadow(h):.2f} m, sun at {az:.0f}")
    k = [(true(datetime(2024, 1, 1, 16, 5) + timedelta(days=k))[0], k) for k in range(366)]; print("highest at 16:05", max(k), "lowest", min(k))
    print("5.4 m through the year, morning and afternoon")
    for mth in range(1, 13): print(mth, times((2024, mth, 14), true))
