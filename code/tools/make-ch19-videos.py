"""The videos of chapter 19, as plain grey pictures: 80 x 45 dots, one byte a dot, 5 pictures a second, one after the other.
    python3.14 code/tools/make-ch19-videos.py       # from the book's folder, after make-ch18-videos.py; needs numpy, Pillow and ffmpeg
Nobody filmed them. box-3 is the show of video_scene.py, box-2 is another show, box-1 and box-4 are calculated here."""
import importlib.util, os, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFont
spec = importlib.util.spec_from_file_location("ch18", os.path.join(os.path.dirname(os.path.abspath(__file__)), "make-ch18-videos.py"))
ch18 = importlib.util.module_from_spec(spec); spec.loader.exec_module(ch18)
video_scene, W, H = ch18.video_scene, ch18.W, ch18.H
OUT = "code/ch19-seen-before-again/videos/"
NEW_YEAR = [(.8, .60, .55, 1.0, 8), (2.9, .30, .70, 1.2, 11), (5.0, .72, .62, .9, 7), (6.1, .45, .78, 1.3, 12), (8.8, .25, .50, .9, 9), (11.2, .64, .74, 1.1, 10), (13.0, .40, .58, 1.0, 8), (15.9, .52, .70, 1.2, 12)]


def shake(pictures, seed): return np.clip(pictures + np.random.default_rng(seed).normal(0, 2.5, pictures.shape), 0, 255).astype("uint8")   # the noise of a camera


def houses(base, ground, seed, colour):
    yy, xx = np.mgrid[0:H, 0:W] / W; s = np.random.default_rng(seed); x = -.05
    while x < 1.1:
        wide, high = s.uniform(.04, .1), s.uniform(.03, .13); base[(yy < ground) & (yy > ground - high) & (xx > x) & (xx < x + wide - .004)] = colour; x += wide


def traffic(seconds=18, fps=25):
    """Cars with their lamps on, seen from the side of a road, at night."""
    yy, xx = np.mgrid[0:H, 0:W] / W; base = np.where(yy < .34, 14 + 30 * yy, 34.0); houses(base, .34, 8, 24)
    for x in (.12, .42, .72): base += 170 * np.exp(-((xx - x) ** 2 + (yy - .14) ** 2) / .0004) + 26 * np.exp(-((xx - x) ** 2 / .012 + (yy - .36) ** 2 / .001)); base[(abs(xx - x) < .003) & (yy > .14) & (yy < .36)] = 8
    s = np.random.default_rng(3); cars = [(s.uniform(-2, 18), (.40, .49)[k % 2], (1, -1)[k % 2] * s.uniform(.22, .38)) for k in range(16)]; out = []
    for k in range(seconds * fps):
        f = base.copy()
        for at, y, speed in cars:
            x = (0 if speed > 0 else 1) + speed * (k / fps - at) - (.1 if speed > 0 else -.1)
            if -.3 < x < 1.3:
                f[(abs(xx - x) < .055) & (yy < y) & (yy > y - .05)] = 9
                front = x + (.06 if speed > 0 else -.06); ahead = (xx - front) * (1 if speed > 0 else -1)
                f += 230 * np.exp(-((xx - front) ** 2 + (yy - y + .016) ** 2) / .00016) + 60 * np.exp(-((yy - y - .002) / .014) ** 2) * (ahead > 0) * np.exp(-np.clip(ahead, 0, 9) / .07)
        out.append(f)
    return shake(np.array(out), 21)


def moon(seconds=18, fps=25):
    """The moon over dark water. The camera stands still, and nothing moves."""
    yy, xx = np.mgrid[0:H, 0:W] / W; base = np.where(yy < .39, 20 + 40 * yy, 14.0); houses(base, .39, 12, 7)
    d = np.hypot(xx - .68, yy - .12); base += 200 / (1 + np.exp((d - .032) / .002)) + 45 * np.exp(-d / .07) + 110 * (yy > .39) * np.exp(-((xx - .68) / (.015 + .12 * (yy - .39))) ** 2) * (.6 + .4 * np.sin(yy * 260))
    return shake(np.repeat(base[None], seconds * fps, 0), 22)


def saved(pictures):   # through an MP4 file and out again, like a video that somebody sent
    with tempfile.TemporaryDirectory() as t:
        ch18.pack(t + "/v.mp4", pictures, np.zeros(len(pictures) * 320), None); return ch18.unpack(t + "/v.mp4", 80, 45)


def strip(pictures):   # a black strip with white words, as some apps and channels put on a video
    font = next(ImageFont.truetype(p, 20) for p in ("/System/Library/Fonts/HelveticaNeue.ttc", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") if os.path.exists(p))
    im = Image.new("L", (W, 28), 10); ImageDraw.Draw(im).text((W // 2, 14), "LIVE: OUR LAKE, TONIGHT!", fill=235, font=font, anchor="mm")
    out = pictures.copy(); out[:, H - 28:] = np.array(im); return out


def big():
    """Everything in 320 x 180 dots and with 25 pictures a second."""
    with tempfile.TemporaryDirectory() as t: old, _ = ch18.old_video(t)
    new = ch18.unpack(ch18.OUT + "videos/message.mp4")
    moonlight = moon()
    return {"box-1": traffic(), "box-2": video_scene.frames(0, 18, width=W, seed=7, show=NEW_YEAR, skyline=9, zoom=1.1), "box-3": old, "box-4": moonlight,
            "message": new, "paler": (new * .6 + 70).astype("uint8"), "strip": strip(new), "mirrored": new[:, :, ::-1].copy(), "still": moonlight[125:375]}


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for name, pictures in big().items():
        small = saved(pictures) if name != "message" else np.fromfile(ch18.OUT + "videos/message.grey", "uint8").reshape(-1, 45, 80)
        small[::5].tofile(OUT + name + ".grey"); print(name, len(small[::5]), os.path.getsize(OUT + name + ".grey"))
