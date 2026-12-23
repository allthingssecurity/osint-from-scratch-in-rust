"""The sound and the record of chapter 17. Nothing was recorded: the sound is calculated here, and there are no voices.
    python3 code/tools/make-ch17-hum.py fnew-2026-11.csv [--test]
from the book's folder; needs numpy. The CSV is NESO's file of the British grid frequency for November 2026 (GMT), one value a second.
"Supported by National Energy SO Open Data", https://www.neso.energy/data-portal/ngeso-open-licence
1. evening.txt: 19:00:00 to 21:59:59 on 5 November 2026, copied from the CSV without any change to the values.
2. sounds/long.wav: 400 numbers a second. A hum that follows the true record from START on, noise that is as strong as the hum,
   and a few low thuds. LENGTH seconds, but CUT seconds are missing after FIRST seconds.
With --test: the searches of the whole day and the whole month that the chapter reports as our own tests."""
import sys, wave
import numpy as np
START, FIRST, CUT, LENGTH = 20 * 3600 + 8 * 60 + 24, 176, 94, 350
R, OUT = 400, "code/ch17-the-hum/"
HMS = lambda s: "%02d:%02d:%02d" % (s // 3600, s // 60 % 60, s % 60)
month = {}
for line in open(sys.argv[1]):
    p = line.strip().split(",")
    if p[0] != "dtm":
        month.setdefault(p[0][:10], []).append(p[1])
day = month["2026-11-05"]
assert len(day) == 86400
with open(OUT + "evening.txt", "w") as f:
    for s in range(19 * 3600, 22 * 3600):
        f.write(f"{HMS(s)},{float(day[s]):.3f}\n")
true = np.array(day, float)


def recording(start, seconds, rng, noise=1.0):
    """A hum that follows the record, with noise. noise=1 means: as strong as the hum."""
    hum = np.sin(2 * np.pi * np.cumsum(np.repeat(true[start:start + seconds], R)) / R)
    return hum + rng.normal(0, noise, len(hum))


rng = np.random.default_rng(17)
sound = recording(START, LENGTH + CUT, rng)
for at in (31, 66, 102, 149, 290, 333, 361, 408):          # low thuds: what is left of the bangs
    k = np.arange(R) / R
    sound[at * R:at * R + R] += 5 * rng.normal(0, 1, R) * np.exp(-k / .12)
sound = np.r_[sound[:FIRST * R], sound[(FIRST + CUT) * R:]]
assert len(sound) == LENGTH * R
soft = np.linspace(0, 1, R // 2)
sound[:R // 2] *= soft; sound[-R // 2:] *= soft[::-1]
sound = np.rint(sound / abs(sound).max() * 24000).astype("<i2")
with wave.open(OUT + "sounds/long.wav", "wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(R); w.writeframes(sound.tobytes())
print("start", HMS(START), "cut from", HMS(START + FIRST), "to", HMS(START + FIRST + CUT), "end", HMS(START + LENGTH + CUT))
if "--test" not in sys.argv:
    sys.exit()

pitches = 49.7 + np.arange(61) * .01
E = np.exp(-2j * np.pi * np.outer(pitches, np.arange(10 * R) / R))


def hums(x):
    n = len(x) // (10 * R)
    return pitches[np.abs(E @ x[:n * 10 * R].reshape(n, 10 * R).T.astype(float)).argmax(0)]


def misses(ours, record, places=None):
    """The miss at every start; places are the seconds after the start at which our values lie."""
    places = np.arange(len(ours)) * 10 + 5 if places is None else places
    e = np.zeros(len(record) - places[-1] - 5)
    for p, v in zip(places, ours):
        e += abs(record[p:p + len(e)] - v)
    return e / len(ours)


m = hums(sound); print(m.round(2))
evening = true[19 * 3600:22 * 3600]
for name, part, at in (("whole", m, START), ("first", m[:17], START), ("second", m[18:], START + 180 + CUT), ("12", m[:12], START), ("6", m[:6], START), ("3", m[:3], START)):
    for where, record, zero in (("evening", evening, 19 * 3600), ("day", true, 0)):
        e = misses(part, record); b = int(e.argmin()); far = e.copy(); far[max(0, b - 60):b + 61] = 9
        print(f"{name:7}{where:8} best {HMS(b + zero)} ({b + zero - at:+d} s) miss {e[b]:.4f}, best other place {HMS(int(far.argmin()) + zero)} {far.min():.4f}")
gap = 92                                                    # what the two parts tell us; the cut is 94 seconds long
places = np.r_[np.arange(17) * 10 + 5, np.arange(18, 35) * 10 + 5 + gap]
both, found = np.r_[m[:17], m[18:]], []
for date, values in sorted(month.items()):
    e = misses(both, np.array(values, float), places); found.append((round(e.min(), 4), date, HMS(int(e.argmin())), len(values)))
print("both parts with the gap, best place of each day:", len(found), "days", sorted(found)[:4], "fewest values in a day", min(len(v) for v in month.values()))
for noise in (1, 2, 3):
    for seconds in (30, 60, 120, 180, 240, 360):
        wrong = 0
        for i in range(100):
            start = int(rng.integers(0, 86400 - 400)); e = misses(hums(recording(start, seconds, rng, noise)), true)
            wrong += abs(int(e.argmin()) - start) > 10
        print(f"noise {noise}, {seconds} s, whole day: {wrong} of 100 wrong by more than 10 s")
