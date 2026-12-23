"""The videos of chapter 21. Both show the same evening from video_scene.py. Nobody filmed it.
    python3.14 code/tools/make-ch21-video.py       # from the book's folder, after make-ch18-videos.py and make-ch20-video.py; needs numpy and ffmpeg
  message.*  the files of chapter 20 again: the show from second 3 on, 850 metres away
  second.*   the newspaper's second camera: it starts 1.8 seconds later, 300 metres away, and the view is another one
A small light crosses the sky in the second video. It moves like a plane that is 5 km away. It's drawn here, on top of the scene."""
import importlib.util, os, shutil, sys, tempfile
import numpy as np
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = "code/ch21-two-phones/videos/"


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m


ch18, ch20 = load("make-ch18-videos"), load("make-ch20-video"); scene = ch18.video_scene


def light(pictures):
    """The small light: from 5.0 seconds to the end, slowly from left to right. About 1 degree a second, if the picture is about 30 degrees wide."""
    n, h, w = pictures.shape; out = pictures.astype(float); yy, xx = np.mgrid[0:h, 0:w] / w
    for k in range(125, n):
        t = k / 25 - 5.6; cx, cy = .52 + .035 * t, .100 + .004 * t
        out[k] += 230 * np.exp(-((xx - cx) ** 2 + (yy - cy) ** 2) / .00006)
    return np.clip(out, 0, 255).astype("uint8")


def second(width=320):
    return light(scene.frames(4.8, 10, width=width, seed=7, zoom=1.15, move=.06, skyline=9))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as t:
        ch18.pack(t + "/v.mp4", second(), scene.sound(4.8, 10, 300, seed=7), None)
        ch18.unpack(t + "/v.mp4", 80, 45).tofile(OUT + "second.grey"); ch20.unpack_sound(t + "/v.mp4", OUT + "second.wav")
    for end in (".grey", ".wav"): shutil.copy("code/ch20-flash-and-bang/videos/message" + end, OUT + "message" + end)
