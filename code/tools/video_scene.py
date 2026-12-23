"""The fireworks show of Part V, drawn and calculated (nobody filmed it). Used by the scripts that make the videos of chapters 18 to 21.
frames(...) gives grey pictures, sound(...) gives numbers between -1 and 1. The same show can be seen from two places."""
import numpy as np

SPEED = 343.0                       # metres that sound goes in a second, in air of about 20 degrees
# the show: (seconds after the start, place from left 0..1, height 0..1 above the water line, size, petals)
SHOW = [(1.6, .38, .62, 1.0, 9), (4.3, .66, .72, 1.2, 12), (7.1, .50, .50, .8, 7), (9.2, .31, .66, 1.1, 10), (12.9, .58, .60, .9, 8), (15.0, .44, .75, 1.3, 11)]


def frames(start, seconds, width=160, fps=25, seed=1, show=SHOW, zoom=1.0, move=0.0, skyline=4):
    """Pictures from `start` to `start + seconds` of the show. zoom < 1: further away. move: the whole view shifts sideways."""
    w, h = width, width * 9 // 16; r = np.random.default_rng(seed); yy, xx = np.mgrid[0:h, 0:w] / w
    water = .39; base = np.where(yy < water, 16 + 60 * yy, 12.0); s = np.random.default_rng(skyline); x = -.1
    while x < 1.1:                  # houses at the far side of the water
        wide, high = s.uniform(.03, .08), s.uniform(.02, .10) * zoom
        base[(yy < water) & (yy > water - high) & (xx > x) & (xx < x + wide - .004)] = 7; x += wide
    out = np.zeros((round(seconds * fps), h, w), "uint8")
    for k in range(len(out)):
        t = start + k / fps; f = base.copy()
        for tb, px, up, size, petals in show:
            a = t - tb; cx, cy = .5 + (px - .5) * zoom + move, water - up * .36 * zoom
            if -.9 < a < 0:         # the rocket climbs
                y = water + (cy - water) * (a + .9) / .9; f += 220 * np.exp(-((xx - cx) ** 2 + (yy - y) ** 2) / .00005) * (yy < water)
            if 0 <= a < 1.8:        # and bursts
                for sign, power in ((1, 1.0), (-1, .25)):   # the burst, and its mirror image in the water
                    yc = cy if sign == 1 else 2 * water - cy
                    d = np.hypot(xx - cx, yy - yc); rad = (.015 + .13 * size * zoom * (1 - np.exp(-2.2 * a)))
                    ring = np.exp(-((d - rad) / .013) ** 2) * (.55 + .45 * np.cos(petals * np.arctan2(yy - yc, xx - cx)))
                    f += power * 380 * np.exp(-1.5 * a) * ring * ((yy < water) if sign == 1 else (yy >= water))
                if a < .1: f += 60 * (yy < water)            # the flash lights up the sky
        out[k] = np.clip(f + r.normal(0, 2.5, f.shape), 0, 255)
    return out


def sound(start, seconds, metres, rate=8000, seed=1, show=SHOW, noise=.012):
    """What a phone hears `metres` away: every bang comes metres / 343 seconds after its flash. No whistles in this show."""
    r = np.random.default_rng(seed); n = round(seconds * rate); s = r.normal(0, noise, n)
    for k, (tb, _, _, size, _) in enumerate(show):
        L = int(.7 * rate); q = np.random.default_rng(100 + k)               # the same bang for every phone
        b = np.convolve(q.normal(0, 1, L) * np.exp(-np.arange(L) / (.09 * rate)), np.ones(7) / 7, "same") * size
        i = round((tb + metres / SPEED - start) * rate); a, z = max(i, 0), min(i + L, n)
        if z > a: s[a:z] += b[a - i:z - i]
    e = round(.1 * rate); s[:e] *= np.linspace(0, 1, e); return s / abs(s).max() * .6
