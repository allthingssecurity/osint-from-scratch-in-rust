"""Figures 21.1 and 21.6: pictures from the videos of chapter 21, bigger and sharper than the reader's files. The words are ours.
    python3.14 code/tools/make-ch21-figures.py       # from the book's folder; needs numpy and Pillow"""
import importlib.util, os, sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m


strip, video = load("make-ch20-figures").strip, load("make-ch21-video")
message, second = video.scene.frames(3, 10, width=640), video.second(640)
strip([(message[107], "The message"), (second[62], "The second video")], "fig-21-1-both.jpg")
strip([(second[n], words) for n, words in ((140, "5.6 seconds"), (158, "6.3 seconds"), (175, "7.0 seconds"))], "fig-21-6-light.jpg", 420, 3)
