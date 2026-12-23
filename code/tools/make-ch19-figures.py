"""The pictures of chapter 19 for the book, made from the same videos as the reader's files, but bigger (320 x 180) and a bit lighter.
    python3.14 code/tools/make-ch19-figures.py       # from the book's folder, after make-ch18-videos.py; needs numpy, Pillow and ffmpeg"""
import importlib.util, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont
spec = importlib.util.spec_from_file_location("ch19", os.path.join(os.path.dirname(os.path.abspath(__file__)), "make-ch19-videos.py"))
ch19 = importlib.util.module_from_spec(spec); spec.loader.exec_module(ch19)
INK, BLUE, EDGE = "#1c2522", "#0c4170", "#8f8b99"
FONTS = ("/System/Library/Fonts/HelveticaNeue.ttc", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
FONT = next(p for p in FONTS if os.path.exists(p))
light = lambda f: Image.fromarray((255 * (np.asarray(f) / 255.0) ** .75).astype("uint8"))


class Sheet:
    def __init__(self, w, h, size): self.im = Image.new("RGB", (w, h), "white"); self.d = ImageDraw.Draw(self.im); self.size = size
    def text(self, x, y, s, anchor="mm", bold=False, color=INK): self.d.text((x, y), s, fill=color, font=ImageFont.truetype(FONT, self.size, index=1 if bold and FONT.endswith("ttc") else 0), anchor=anchor)
    def paste(self, x, y, im): self.im.paste(im, (x, y)); self.d.rectangle((x - 1, y - 1, x + im.width, y + im.height), outline=EDGE)
    def save(self, name): self.im.convert("L").point(lambda v: 255 if v > 252 else v // 4 * 4).save("figures/" + name, optimize=True); print(name, self.im.size, os.path.getsize("figures/" + name))


big = ch19.big()
s = Sheet(1000, 956, 29)
for i, title in enumerate(("Evening traffic, October 2026", "Fireworks, 1 January 2026", "Lake festival, November 2026", "Full moon over the lake, September 2026")):
    y = 42 + i * 239; s.text(8, y - 21, f"{i + 1}  {title}", "lm", True, BLUE)
    for k, t in enumerate((3.4, 7.4, 9.6)): s.paste(8 + k * 332, y, light(big[f"box-{i + 1}"][round(t * 25)]))
s.save("fig-19-1-box.png")

small = np.fromfile("code/ch19-seen-before-again/videos/message.grey", "uint8").reshape(-1, 45, 80)[9]
yes = [l.split() for l in open("code/ch19-seen-before-again/results/draw.txt")]
s = Sheet(1000, 232, 28)
s.paste(8, 44, light(small).resize((320, 180), 0))
for r in range(8):
    for c in range(8):
        y0, y1 = r * 45 // 8, (r + 1) * 45 // 8; v = int(small[y0:y1, c * 10:c * 10 + 10].mean())
        for x, g in ((340, int(255 * (v / 255) ** .75)), (672, 255 if yes[r][c] == "#" else 60)):
            s.d.rectangle((x + c * 40, 44 + y0 * 4, x + c * 40 + 39, 44 + y1 * 4 - 1), fill=(g, g, g), outline=EDGE)
for x, t in ((8, "picture 9"), (340, "64 averages"), (672, "64 answers, white is yes")): s.text(x, 20, t, "lm", True, BLUE)
s.save("fig-19-2-squares.png")

s = Sheet(1000, 530, 29)
for k, t in enumerate((1.8, 4.6, 6.6)):
    x = 8 + k * 332; s.paste(x, 42, light(big["box-3"][round((t + 3) * 25)])); s.paste(x, 306, light(big["message"][round(t * 25)]))
    s.text(x + 160, 243, f"{t + 3:.1f} s"); s.text(x + 160, 507, f"{t:.1f} s")
s.text(8, 21, "Number 3 from the box", "lm", True, BLUE); s.text(8, 285, "The message", "lm", True, BLUE); s.save("fig-19-4-pairs.png")

s = Sheet(1000, 232, 29)
for k, name in enumerate(("paler", "strip", "mirrored")): s.text(8 + k * 332, 20, name, "lm", True, BLUE); s.paste(8 + k * 332, 44, light(big[name][45]))
s.save("fig-19-5-harder.png")
