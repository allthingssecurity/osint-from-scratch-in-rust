"""Two pictures of chapter 18 for the book: a film strip of the message, drawn bigger and a bit lighter, and the picture that picture.rs saved.
    python3.14 code/tools/make-ch18-figures.py       # from the book's folder, after the programs; needs numpy and Pillow"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import video_scene
INK, EDGE = "#1c2522", "#8f8b99"
FONT = next(p for p in ("/System/Library/Fonts/HelveticaNeue.ttc", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf") if os.path.exists(p))


def drawn(second, width):
    """The scene of the message at this second, bigger than in the file, and a bit lighter for paper."""
    f = video_scene.frames(3 + second, 1 / 25, width=width)[0]
    return Image.fromarray((255 * (f / 255) ** .75).astype("uint8"))


def film(moments, name, across=3, w=400):
    """Pictures in rows, on black film with holes, each with its second below."""
    h, gap, font = w * 9 // 16, 14, ImageFont.truetype(FONT, 34); rows = -(-len(moments) // across); high = h + 112
    im = Image.new("RGB", (across * (w + gap) + gap, rows * high), "white"); d = ImageDraw.Draw(im)
    for r in range(rows):
        d.rectangle((0, r * high, im.width, r * high + h + 56), fill="#17322a")
        for x in range(12, im.width - 16, 40):
            for y in (r * high + 7, r * high + h + 35): d.rounded_rectangle((x, y, x + 20, y + 14), 4, fill="white")
    for i, t in enumerate(moments):
        x, y = gap + i % across * (w + gap), i // across * high + 28; im.paste(drawn(t, w), (x, y))
        d.text((x + w / 2, y + h + 52), f"{t} s", fill=INK, font=font, anchor="mm")
    im.save("figures/" + name, optimize=True); print(name, im.size, os.path.getsize("figures/" + name))


if __name__ == "__main__":
    film([1.0, 1.4, 1.8, 2.6, 4.5, 6.6], "fig-18-1-film.png")
    p = Image.open("code/ch18-inside-a-video/pictures/picture.bmp").convert("L"); p.save("figures/fig-18-4-picture.png", optimize=True); print("fig-18-4-picture.png", p.size)
