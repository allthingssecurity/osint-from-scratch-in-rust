"""The files of chapter 20: the message of chapter 18, as two plain files.
    python3.14 code/tools/make-ch20-video.py       # from the book's folder, after make-ch18-videos.py; needs numpy and ffmpeg
  message.grey  copied from chapter 18: 250 pictures, 25 a second, 80 x 45 dots, one byte a dot, no notes
  message.wav   the sound out of message.mp4: 44 bytes of notes, then 8000 numbers a second, two bytes each"""
import shutil, subprocess, wave
import numpy as np
FROM, OUT = "code/ch18-inside-a-video/videos/message", "code/ch20-flash-and-bang/videos/message"


def unpack_sound(mp4, wav, pieces=250):
    raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", mp4, "-ac", "1", "-ar", "8000", "-f", "s16le", "-"], capture_output=True, check=True).stdout
    s = np.frombuffer(raw, "<i2")[:pieces * 320]; s = np.pad(s, (0, pieces * 320 - len(s)))
    with wave.open(wav, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(8000); w.writeframes(s.astype("<i2").tobytes())


if __name__ == "__main__":
    shutil.copy(FROM + ".grey", OUT + ".grey"); unpack_sound(FROM + ".mp4", OUT + ".wav")
