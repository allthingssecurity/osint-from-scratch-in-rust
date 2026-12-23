"""Chapter 6's pictures, all of them drawings: tree.bmp (the story's picture, smaller and with no notes),
small.bmp (4 by 3 dots) and evening.bmp (a lamp, a dark corner with a board in it, and a corner that is all 0).
    .venv/bin/python code/tools/make-ch06-pictures.py       # from the book's folder; needs rsvg-convert and magick
Every BMP: 24 bits, no packing, 54 bytes before the dots, bottom row first, width a multiple of 4."""
import os, subprocess, tempfile
from PIL import Image
OUT = "code/ch06-a-picture-is-dots/photos/"
tmp = tempfile.mkdtemp()


def bmp(src, out, *how):
    subprocess.run(["magick", src, *how, "-strip", "-type", "TrueColor", "BMP3:" + out], check=True)


bmp("code/ch01-the-photo-that-talks/photos/tree.jpg", OUT + "tree.bmp", "-resize", "600x400!")

B, Y, R, G = (100, 170, 230), (255, 220, 0), (200, 60, 40), (60, 150, 60)
im = Image.new("RGB", (4, 3)); im.putdata([B, B, B, Y, B, R, R, B, G, G, G, G]); im.save(tmp + "/small.png")
bmp(tmp + "/small.png", OUT + "small.bmp")

svg = '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 400" width="600" height="400">
<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#232c52"/><stop offset="1" stop-color="#b4694f"/></linearGradient>
<radialGradient id="g"><stop offset="0" stop-color="#ffe9a8" stop-opacity="0.9"/><stop offset="1" stop-color="#ffe9a8" stop-opacity="0"/></radialGradient></defs>
<rect width="600" height="230" fill="url(#s)"/><rect y="230" width="600" height="170" fill="#262b22"/>
<path d="M230,400 L292,230 L312,230 L400,400 z" fill="#6d6557"/>
<ellipse cx="300" cy="318" rx="86" ry="30" fill="#ffe9a8" opacity="0.35"/>
<rect x="262" y="130" width="7" height="180" fill="#15171c"/><circle cx="265" cy="122" r="46" fill="url(#g)"/><circle cx="265" cy="122" r="11" fill="#fff4cf"/>
<g fill="rgb(0,0,0)"><path d="M0,120 L70,96 L170,136 L170,400 L0,400 z"/></g>
<g fill="rgb(4,5,3)"><rect x="410" y="220" width="190" height="180"/><circle cx="440" cy="170" r="58"/><circle cx="520" cy="140" r="72"/><circle cx="590" cy="180" r="66"/><circle cx="420" cy="270" r="40"/><circle cx="410" cy="350" r="52"/></g>
<g fill="rgb(6,7,4)"><circle cx="480" cy="120" r="26"/><circle cx="560" cy="150" r="30"/><circle cx="440" cy="190" r="20"/><circle cx="400" cy="345" r="26"/></g>
<rect x="450" y="300" width="8" height="90" fill="rgb(6,5,4)"/><rect x="552" y="300" width="8" height="90" fill="rgb(6,5,4)"/>
<rect x="426" y="232" width="160" height="72" fill="rgb(9,8,6)"/>
<text x="506" y="262" font-family="Helvetica Neue, Helvetica, Arial" font-weight="bold" font-size="21" text-anchor="middle" fill="rgb(1,1,2)">TO THE LAKE</text>
<path d="M452,282 h88 v-9 l22,13 l-22,13 v-9 h-88 z" fill="rgb(1,1,2)"/>
</svg>'''
open(tmp + "/e.svg", "w").write(svg)
subprocess.run(["rsvg-convert", "-o", tmp + "/e.png", tmp + "/e.svg"], check=True)
bmp(tmp + "/e.png", OUT + "evening.bmp")

# the two pictures in the book: before, and what brighter.rs saved (run it first)
Image.open(OUT + "evening.bmp").convert("RGB").save("figures/fig-06-2-evening.png")
if os.path.exists(OUT + "evening-bright.bmp"):
    Image.open(OUT + "evening-bright.bmp").convert("RGB").save("figures/fig-06-3-brighter.png")

for n in ("tree", "small", "evening"):
    d = open(OUT + n + ".bmp", "rb").read(); le = lambda a, k: int.from_bytes(d[a:a + k], "little")
    print(n, len(d), "start", le(10, 4), "width", le(18, 4), "height", le(22, 4), "bits", le(28, 2), "packing", le(30, 4))
    assert le(10, 4) == 54 and le(28, 2) == 24 and le(30, 4) == 0 and len(d) == 54 + le(18, 4) * le(22, 4) * 3
