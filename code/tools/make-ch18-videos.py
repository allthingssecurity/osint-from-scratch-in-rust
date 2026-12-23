"""The videos of chapter 18. Nobody filmed them: video_scene.py calculates the show, and ffmpeg squeezes it into MP4 files.
    python3.14 code/tools/make-ch18-videos.py       # from the book's folder; needs numpy and ffmpeg
Writes message.mp4 (seconds 3 to 13 of the old video, saved again), message-saved.mp4 (saved once more), message-sent.mp4 (without a date),
message.grey (its 250 pictures, unpacked, 80 x 45 dots, one byte a dot) and the empty paper on which picture.rs draws."""
import os, struct, subprocess, sys, tempfile
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import video_scene
W, H, RATE = 320, 180, 8000
OUT = "code/ch18-inside-a-video/"


def ffmpeg(*args, data=None):
    return subprocess.run(["ffmpeg", "-y", "-loglevel", "error", *args], input=data, stdout=subprocess.PIPE, check=True).stdout


def pack(name, pictures, sound, date):
    """Grey pictures and a sound become an MP4 file. +bitexact keeps the program's own name and version out of the file."""
    with tempfile.NamedTemporaryFile(suffix=".s16") as s:
        s.write((sound * 32767).astype("<i2").tobytes()); s.flush()
        ffmpeg("-f", "rawvideo", "-pix_fmt", "gray", "-s", f"{W}x{H}", "-r", "25", "-i", "-", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", s.name,
               "-map_metadata", "-1", *(["-metadata", "creation_time=" + date] if date else []), "-pix_fmt", "yuv420p", "-c:v", "libx264", "-crf", "23", "-threads", "1",
               "-c:a", "aac", "-b:a", "32k", "-t", f"{len(pictures) / 25}", "-fflags", "+bitexact", "-flags:v", "+bitexact", "-flags:a", "+bitexact", name, data=pictures.tobytes())


def unpack(name, w=W, h=H):
    raw = ffmpeg("-i", name, "-vf", f"scale={w}:{h}:flags=area", "-f", "rawvideo", "-pix_fmt", "gray", "-")
    return np.frombuffer(raw, "uint8").reshape(-1, h, w)


def old_video(folder):
    """The whole show, 18 seconds, seen from 850 metres. It has been saved as MP4 once."""
    name = os.path.join(folder, "old.mp4"); sound = video_scene.sound(0, 18, 850)
    pack(name, video_scene.frames(0, 18, width=W), sound, None)
    return unpack(name), sound


def paper(name, w, h):   # an empty white BMP picture, as in chapter 15
    head = b"BM" + struct.pack("<IIIIiiHHIIiiII", 54 + w * h * 3, 0, 54, 40, w, h, 1, 24, 0, w * h * 3, 2835, 2835, 0, 0)
    open(name, "wb").write(head + b"\xff" * (w * h * 3))


if __name__ == "__main__":
    v = OUT + "videos/"
    with tempfile.TemporaryDirectory() as t: old, sound = old_video(t)
    piece = sound[3 * RATE:13 * RATE]
    pack(v + "message.mp4", old[75:325], piece, "2026-12-24T16:10:00Z")                    # 21:40 in India
    again = unpack(v + "message.mp4")
    pack(v + "message-saved.mp4", again, piece, "2026-12-24T16:22:00Z")                    # 21:52: Anu saves it again
    pack(v + "message-sent.mp4", again, piece, None)                                       # an app leaves the date out
    unpack(v + "message.mp4", 80, 45).tofile(v + "message.grey")
    paper(OUT + "pictures/paper.bmp", 320, 180)
    for f in sorted(os.listdir(v)): print(f, os.path.getsize(v + f))
