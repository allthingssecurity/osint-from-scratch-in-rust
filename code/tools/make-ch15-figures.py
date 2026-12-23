"""The pictures of chapters 15 and 16 for the book: what the programs saved, with our labels around them (never on them).
    .venv/bin/python code/tools/make-ch15-figures.py       # from the book's folder, after the programs; needs Pillow"""
import os
from PIL import Image, ImageDraw, ImageFont
A, B, OUT = "code/ch15-see-a-sound/pictures/", "code/ch16-heard-before/pictures/", "figures/"
INK, BLUE, EDGE = "#1c2522", "#0c4170", "#8f8b99"


def font(size, bold=False):
    for p, i in (("/System/Library/Fonts/HelveticaNeue.ttc", 1 if bold else 0),
                 ("/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else ""), 0)):
        if os.path.exists(p): return ImageFont.truetype(p, size, index=i)


class Sheet:
    def __init__(self, w, h, size):
        self.im = Image.new("RGB", (w, h), "white"); self.d = ImageDraw.Draw(self.im); self.size = size

    def text(self, x, y, s, anchor="mm", bold=False, color=INK): self.d.text((x, y), s, fill=color, font=font(self.size, bold), anchor=anchor)

    def picture(self, x, y, name, half=False, crop=None):
        im = Image.open(name).convert("RGB")
        if crop: im = im.crop(crop)
        if half: im = im.resize((im.width // 2, im.height // 2), Image.LANCZOS)
        self.im.paste(im, (x, y)); self.d.rectangle((x - 1, y - 1, x + im.width, y + im.height), outline=EDGE); return im.size

    def seconds(self, x, y, wide, last, step):
        for s in range(0, last + 1, step):
            at = x + s * wide / last; self.d.line((at, y, at, y + 8), fill=INK, width=2)
            self.text(at, y + 26, f"{s} s" if s else "0")

    def pitches(self, x, y, dots):   # `dots` for one step of 50; step 1 is at the bottom
        for p in (1000, 2000, 3000):
            at = y + 64 * dots - (p / 50 - .5) * dots; self.d.line((x - 9, at, x, at), fill=INK, width=2); self.text(x - 14, at, str(p), "rm")

    def save(self, name, grey=False): (self.im.convert("L") if grey else self.im).save(OUT + name, optimize=True); print(name, self.im.size)


s = Sheet(1010, 330, 26)
s.picture(80, 10, A + "loud.bmp"); s.seconds(80, 267, 900, 12, 2)
s.text(40, 30, "loud"); s.text(40, 250, "soft"); s.save("fig-15-2-loud.png")

s = Sheet(1010, 372, 26)
s.picture(80, 52, A + "message.bmp"); s.seconds(80, 309, 900, 12, 2); s.pitches(80, 52, 4)
for x, w in ((88, "whistle"), (182, "bang"), (355, "whistle"), (442, "bang"), (640, "whistle"), (734, "bang")): s.text(80 + x, 28, w, bold=w == "bang", color=BLUE)
s.save("fig-15-4-message.png")

s = Sheet(1020, 1010, 31)
for i, (name, title) in enumerate((("tone", "A steady tone"), ("bell", "A bell"), ("rain", "Rain"))):
    y = 44 + i * 316; s.text(90, y - 22, title, "lm", True, BLUE); s.picture(90, y, A + name + ".bmp"); s.pitches(90, y, 4)
s.size = 28; s.seconds(90, 933, 900, 12, 2); s.save("fig-15-5-others.png")

s = Sheet(1060, 560, 27)
LABELS = ["Rain on a tin roof", "Train horn", "Fireworks, Bangalore", "Frogs at night", "Bonfire Night, London, 5 November", "School bell"]
for i, title in enumerate(LABELS):
    x, y = 20 + i % 2 * 520, 44 + i // 2 * 172; s.text(x, y - 20, f"{i + 1}  {title}", "lm", True, BLUE); s.picture(x, y, B + f"box-{i + 1}.bmp", half=True)
s.save("fig-16-1-box.png", grey=True)

s = Sheet(1010, 660, 27)
s.text(80, 22, "The picture of the message", "lm", True, BLUE); s.picture(80, 44, A + "message.bmp"); s.pitches(80, 44, 4)
s.text(80, 324, "Only the loudest pitch of each moment", "lm", True, BLUE); s.picture(80, 346, B + "kept.bmp"); s.pitches(80, 346, 4)
s.seconds(80, 603, 900, 12, 2); s.save("fig-16-2-kept.png")

s = Sheet(1060, 372, 27)
s.picture(30, 44, B + "both.bmp"); s.text(30, 22, "Above: the old recording, box 5. Below: the message, at its best place.", "lm", True, BLUE)
s.seconds(30, 301, 1000, 20, 2); s.save("fig-16-4-both.png")
