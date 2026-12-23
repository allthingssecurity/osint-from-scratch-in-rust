"""The evidence of the last case. The pier, its fall and all pictures and sounds are invented: this script draws and calculates them.
    python3.14 code/tools/make-ch29-evidence.py       # from the book's folder; needs numpy, pillow, rsvg-convert and ffmpeg
evidence/photo.jpg   the photo with a phone's notes: 31 December 2026, 14:36, the middle of Benniganahalli Lake (so no path or house is meant)
evidence/photo.bmp   the same picture, unpacked, 600 x 400 dots
evidence/photo-2.*   the "second witness": the same photo, cut a little, brighter, saved again without notes
evidence/video.mp4   the fall, seen from 70 metres; video.grey and video.wav are its pictures and its sound, unpacked
evidence/sound.wav   another phone on the other side of the lake, 152 metres away; it started 1.2 seconds before the video
box/                 six older pictures; box-4 is the same pier in March 2019
The shadow in the photo is calculated for 14:36 on 31 December: the post is 2 metres high, and a slab is 50 centimetres."""
import importlib.util, io, math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageEnhance
from PIL.TiffImagePlugin import IFDRational as R
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = "code/ch29-the-last-case/"


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m


# ---------- the photo ----------
F, EYE, LINE = 900, 2.4, 300          # the lens, the height of the camera in metres, the height of the horizon in the picture


def at(x, y, up=0.0):                 # x metres to the right (east), y metres away (north), up metres above the ground
    return f"{600 + F * x / y:.1f},{LINE + F * (EYE - up) / y:.1f}"


def area(points, colour, more=""):
    return f'<polygon points="{" ".join(at(*p) for p in points)}" fill="{colour}" {more}/>'


def shadow_tip(minutes):              # where the tip of the shadow of a 2 metre post falls: metres east and north
    b = 2 * math.pi * (365 - 81) / 365; late = -(9.87 * math.sin(2 * b) - 7.53 * math.cos(b) - 1.5 * math.sin(b))
    turn = math.radians((minutes - 720 - late) / 4 + 77.6662 - 82.5); la, de = math.radians(12.9971), math.radians(-23.1)
    high = math.asin(math.sin(la) * math.sin(de) + math.cos(la) * math.cos(de) * math.cos(turn))
    east = math.cos(de) * math.sin(turn); north = math.sin(la) * math.cos(de) * math.cos(turn) - math.cos(la) * math.sin(de)
    return 2 / math.sin(high) * east, 2 / math.sin(high) * north, late, math.degrees(high)


def pier(broken, x0=-4.6, x1=-2.2):
    s = ""
    for i in range(8):                # eight pieces of 3 metres; in the photo the last four are in the water
        a, b = 9 + i * 3, 12 + i * 3
        for x in (x0, x1):
            lean = .5 if broken and i > 3 else 0
            s = f'<path d="M{at(x, b, -.6)} L{at(x + lean, b, 1.0 if not lean else .7)}" stroke="#4d3826" stroke-width="{max(3, 200 / b):.1f}"/>' + s
        if not (broken and i > 3):
            s = area([(x0, a, .8), (x1, a, .8), (x1, b, .8), (x0, b, .8)], "#8a6a48" if i % 2 else "#94734f") + area([(x1, a, .8), (x1, b, .8), (x1, b, .55), (x1, a, .55)], "#6b4f35") + s
    if broken:
        for x, y, long, turn in ((-1.2, 24, 3.6, .5), (-4.4, 25, 3.0, -.4), (.8, 28, 3.0, 1.1), (-2.4, 30, 3.8, .1), (3.2, 26, 2.6, -.8), (-1.0, 34, 3.4, .3)):
            c, d = math.cos(turn) * long / 2, math.sin(turn) * long / 2
            s += area([(x - c, y - d), (x + c, y + d), (x + c + .3, y + d + 1.2), (x - c + .3, y - d + 1.2)], "#8a6a48", 'stroke="#5b432c" stroke-width="1.5"')
    return s


def lake(broken, tip, far=(-4.6, -2.2), sky=("#7fb2d9", "#dfeaf0"), more=""):
    s = f'<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{sky[0]}"/><stop offset="1" stop-color="{sky[1]}"/></linearGradient></defs><rect width="1200" height="800" fill="url(#s)"/>'
    s += '<path d="M0,290 Q150,240 330,276 T690,262 T1000,272 T1200,250 V320 H0 z" fill="#66865a"/><rect y="312" width="1200" height="488" fill="#6d9dba"/>'
    s += '<g stroke="#8fb8cf" stroke-width="3"><path d="M520,340 H700 M820,365 H1010 M560,395 H690 M900,410 H1120 M420,350 H470"/></g>'
    s += pier(broken, *far) + area([(-9, 9), (9, 9), (9, 1.9), (-9, 1.9)], "#c9c2b2")
    s += '<g stroke="#a29a88" stroke-width="2">' + "".join(f'<path d="M{at(-9, y / 2)} L{at(9, y / 2)}"/>' for y in range(4, 19)) + "".join(f'<path d="M{at(x / 2, 1.9)} L{at(x / 2, 9)}"/>' for x in range(-18, 19)) + "</g>"
    px, py = (1.0 if far[0] < 0 else -2.0), 4.5                 # the post stands on a crossing of the lines
    if tip:
        a, b = tip; w = .035; n = math.hypot(a, b); ox, oy = -b / n * w, a / n * w
        s += area([(px - ox, py - oy), (px + ox, py + oy), (px + a + ox, py + b + oy), (px + a - ox, py + b - oy)], "#5f5b52", 'opacity="0.75"')
    x = 600 + F * px / py; top = LINE + F * (EYE - 2) / py; foot = LINE + F * EYE / py
    s += f'<rect x="{x - 8}" y="{top}" width="16" height="{foot - top}" fill="#3c4247"/><g transform="translate({x - 100} {top + 12})"><rect width="200" height="62" rx="6" fill="#1f6b4a"/><text x="100" y="43" font-family="Helvetica" font-weight="bold" font-size="36" fill="#fff" text-anchor="middle">THE PIER</text></g>'
    return draw(s + more)


def draw(s, size=(1200, 800)):
    text = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 800" width="{size[0]}" height="{size[1]}">{s}</svg>'
    return Image.open(io.BytesIO(subprocess.run(["rsvg-convert"], input=text.encode(), stdout=subprocess.PIPE, check=True).stdout)).convert("RGB")


def notes():
    e = Image.Exif(); e[0x010F], e[0x0110] = "Example", "Example Phone 7"; e.get_ifd(0x8769)[0x9003] = "2026:12:31 14:36:00"
    def dms(x):
        m = round(x * 3600 * 100); return R(m // 360000, 1), R(m % 360000 // 6000, 1), R(m % 6000, 100)
    g = e.get_ifd(0x8825); g[1], g[2], g[3], g[4] = "N", dms(12.9971), "E", dms(77.6662); return e


def small(im, name): im.resize((600, 400), Image.LANCZOS).save(OUT + name)


# ---------- the video and the sound ----------
HITS = (60, 83, 131, 170)             # the pictures in which the four pieces hit the water, 25 a second


def fall():
    rng = np.random.default_rng(29); w, h = 320, 180; yy, xx = np.mgrid[0:h, 0:w].astype(float); out = []
    base = np.where(yy < 62, 176 + yy * .45, 118.0); base[(yy >= 62) & (yy < 78 + 3 * np.sin(xx / 19))] = 84
    for k in range(250):
        f = base.copy(); water = yy >= 81; f[water] = (112 + 5 * np.sin(xx * .35 + yy * .9 + k * .22) + 4 * np.sin(xx * .11 - k * .13))[water]
        for i in range(8):
            x = 20 + i * 35; hit = HITS[7 - i] if i > 3 else 10 ** 6; t = (k - hit) / 25
            drop = 0 if t < -.4 else min(28, 28 * ((t + .4) / .4) ** 2)
            f[(xx >= x) & (xx < x + 4) & (yy >= 100) & (yy < 134)] = 52
            if t < 0: f[(xx >= x) & (xx < x + 35) & (yy >= 98 + drop) & (yy < 105 + drop)] = 66 + 8 * (i % 2)
            else:
                r = 13 + 16 * min(t, 1); high = 40 * math.exp(-t * 1.6)
                spray = np.exp(-((xx - x - 17) / r) ** 2 - np.where(yy < 130, (130 - yy) / (high + 3), (yy - 130) / 7) ** 2); f += 125 * math.exp(-t * 1.1) * spray
                f[(xx >= x + 3) & (xx < x + 30) & (yy >= 131) & (yy < 135)] = 76
        out.append(np.clip(f + rng.normal(0, 2, f.shape), 0, 255))
    return np.array(out).astype("uint8")


def crash(start, metres, seconds, seed, rate=8000):
    """start: how many seconds before the first picture of the video this phone began. The sound needs metres / 343 seconds."""
    n = int(seconds * rate); t = np.arange(n) / rate; rng = np.random.default_rng(seed); s = .012 * rng.normal(size=n)
    s += .012 * np.sin(2 * np.pi * 2300 * t) * (np.sin(2 * np.pi * .7 * t) > .8)          # a bird, far away
    for j, hit in enumerate(HITS):
        d = t - (hit / 25 + start + metres / 343); on = d >= 0; q = np.random.default_rng(100 + j).normal(size=n + 9); noise = np.convolve(q, np.ones(4) / 2, "same")[:n]
        knock = np.sin(2 * np.pi * (150 + 20 * j) * d) * np.exp(-d * 14); burst = np.roll(noise, int(np.argmax(on))) * np.exp(-d * 5)
        s += np.where(on, (.45 * knock + .17 * burst) * (70 / metres) ** .5, 0)
    return np.clip(s, -1, 1)


if __name__ == "__main__":
    print("late %.1f minutes" % shadow_tip(876)[2], "tip %.2f east %.2f north" % shadow_tip(876)[:2], "sun %.1f" % shadow_tip(876)[3])
    photo = lake(True, shadow_tip(876)[:2]); photo.save(OUT + "evidence/photo.jpg", quality=88, exif=notes()); small(photo, "evidence/photo.bmp")
    second = ImageEnhance.Brightness(photo.crop((12, 8, 1188, 792))).enhance(1.08).resize((900, 600), Image.LANCZOS)
    second.save(OUT + "evidence/photo-2.jpg", quality=60); small(Image.open(OUT + "evidence/photo-2.jpg"), "evidence/photo-2.bmp")
    small(lake(False, (-1.1, 1.0), (3.4, 5.8), ("#c9d3da", "#eef0ee")), "box/box-4.bmp")
    for n, old in ((1, "box-1"), (2, "box-5"), (3, "box-8"), (5, "tree"), (6, "box-11")):
        Image.open(f"code/ch07-seen-before/photos/{old}.bmp").save(OUT + f"box/box-{n}.bmp")
    ch18, ch20 = load("make-ch18-videos"), load("make-ch20-video"); v = OUT + "evidence/video"
    ch18.pack(v + ".mp4", fall(), crash(0, 70, 10, 1), "2026-12-31T09:02:00Z")
    ch18.unpack(v + ".mp4", 80, 45).tofile(v + ".grey"); ch20.unpack_sound(v + ".mp4", v + ".wav")
    ch18.pack(OUT + "evidence/tmp.mp4", np.zeros((250, 180, 320), "uint8"), crash(1.2, 152, 10, 2), None); ch20.unpack_sound(OUT + "evidence/tmp.mp4", OUT + "evidence/sound.wav"); os.remove(OUT + "evidence/tmp.mp4")
