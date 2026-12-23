"""second.mp4 of chapter 22: the video of the newspaper's second camera (chapter 21) as a file from a phone, with its start time in the notes.
    python3.14 code/tools/make-ch22-video.py       # from the book's folder; needs numpy and ffmpeg"""
import importlib.util, os, sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("ch21_video", os.path.join(HERE, "make-ch21-video.py")); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
m.ch18.pack("code/ch22-what-flew-over/second.mp4", m.second(), m.scene.sound(4.8, 10, 300, seed=7), "2026-11-22T14:43:38Z")
