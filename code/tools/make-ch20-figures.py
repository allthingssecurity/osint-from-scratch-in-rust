"""Figure 20.1: four moments of the message, bigger and sharper than the reader's file. The words are ours.
    python3.14 code/tools/make-ch20-figures.py       # from the book's folder; needs numpy and Pillow"""
import os, sys
from PIL import Image, ImageDraw, ImageFont
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import video_scene as scene


def font(size):
    for p in ("/System/Library/Fonts/HelveticaNeue.ttc", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, size)


def strip(items, name, wide=640, columns=2):
    """items: (picture, words under it)."""
    tall = wide * 9 // 16; rows = (len(items) + columns - 1) // columns; gap, words = 16, 52
    sheet = Image.new("RGB", (columns * wide + (columns - 1) * gap, rows * (tall + words)), "white"); d = ImageDraw.Draw(sheet)
    for i, (picture, text) in enumerate(items):
        x, y = i % columns * (wide + gap), i // columns * (tall + words)
        sheet.paste(Image.fromarray(picture).resize((wide, tall)), (x, y))
        d.text((x + wide / 2, y + tall + 25), text, fill="#1c2522", font=font(32), anchor="mm")
    sheet.save("figures/" + name, optimize=True); print(name, sheet.size, os.path.getsize("figures/" + name))


if __name__ == "__main__":
    pictures = scene.frames(3, 3, width=640)
    strip([(pictures[n], words) for n, words in ((24, "1. The rocket goes up"), (33, "2. The flash"), (45, "3. Half a second later"), (70, "4. The ring fades"))], "fig-20-1-burst.jpg")
