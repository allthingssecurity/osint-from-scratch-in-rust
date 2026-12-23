"""Chapter 7's pictures, all of them drawings: Mr Thomas's box (box-1.bmp to box-12.bmp, 300 x 200), changed copies
of the story's picture (tree.bmp), and tree-no-lamp.bmp, in which a piece of the picture covers the lamp.
    .venv/bin/python code/tools/make-ch07-pictures.py       # after make-ch06-pictures.py; needs rsvg-convert, magick
The covered copy: every dot in the square x 220..379, y 80..259 is an exact copy of the dot 220 to its left."""
import subprocess, tempfile
from PIL import Image, ImageDraw, ImageFont
OUT = "code/ch07-seen-before/photos/"
TREE = "code/ch06-a-picture-is-dots/photos/tree.bmp"
tmp = tempfile.mkdtemp()


def magick(src, out, *how):
    subprocess.run(["magick", src, *how, "-strip", "-type", "TrueColor", ("BMP3:" if out.endswith("bmp") else "") + out], check=True)


def r(x, y, w, h, c): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}"/>'
def c(x, y, q, f): return f'<circle cx="{x}" cy="{y}" r="{q}" fill="{f}"/>'
def p(d, f): return f'<path d="{d}" fill="{f}"/>'
def line(d, s, w): return f'<path d="{d}" fill="none" stroke="{s}" stroke-width="{w}"/>'


BOX = {
 1: r(0, 0, 300, 110, "#a9cbe3") + r(0, 110, 300, 90, "#4f7f98") + r(0, 84, 300, 12, "#8a4b3a")              # a bridge
    + "".join(r(x, 96, 14, 60, "#6e3b2e") for x in (40, 140, 240)) + line("M0,84 Q47,20 94,84 Q147,20 194,84 Q247,20 300,84", "#8a4b3a", 6),
 2: r(0, 0, 300, 200, "#cfe0ea") + r(0, 170, 300, 30, "#8d8a80") + r(118, 40, 64, 134, "#b0735a")               # a clock tower
    + p("M110,42 L150,6 L190,42 z", "#5b3a30") + c(150, 72, 22, "#f6f2e2") + line("M150,72 V56 M150,72 H162", "#222", 3) + r(140, 140, 20, 34, "#3d2720"),
 3: r(0, 0, 300, 200, "#d8d2c4") + r(0, 150, 300, 50, "#77787d") + r(30, 60, 230, 92, "#b23a32")               # a bus
    + "".join(r(44 + i * 42, 74, 32, 28, "#263746") for i in range(5)) + c(82, 152, 17, "#1d1d20") + c(212, 152, 17, "#1d1d20") + r(30, 112, 230, 6, "#f0e2b8"),
 4: r(0, 0, 300, 70, "#e9c79a") + p("M0,70 L60,40 L130,70 L210,34 L300,70 z", "#7b6a7c") + r(0, 70, 300, 130, "#c79a78")   # boats at sunset
    + p("M60,130 h90 l-14,20 h-62 z", "#3a2b2b") + p("M104,128 V78 L142,124 z", "#f5efe0") + p("M200,104 h46 l-8,11 h-30 z", "#3a2b2b") + c(250, 40, 14, "#fff1c4"),
 5: r(0, 0, 300, 200, "#e6e0d2") + "".join(p(f"M{x},110 a42,40 0 0 1 84,0 z", f) + r(x + 40, 110, 4, 60, "#554a40") for x, f in ((8, "#c2453c"), (108, "#2f7a5b"), (208, "#d79a2b")))  # a market
    + r(0, 160, 300, 40, "#9a8f80") + "".join(c(24 + i * 18, 156, 8, f) for i, f in enumerate(["#e08a2e", "#c2453c", "#6fa04a"] * 5)),
 6: r(0, 0, 300, 108, "#9cc3de") + r(0, 108, 300, 92, "#7fa05c") + p("M0,140 L300,125 L300,170 L0,190 z", "#8c8d92")    # an empty road with trees
    + c(30, 92, 24, "#55803f") + c(66, 98, 18, "#55803f") + c(262, 94, 26, "#55803f") + r(27, 100, 6, 24, "#6b4a33") + r(259, 100, 6, 24, "#6b4a33"),
 8: r(0, 0, 300, 200, "#b9c4c9") + p("M0,40 L300,40 L300,60 L0,60 z", "#5d6a70") + r(0, 74, 200, 80, "#2b5c8a")         # a train at a platform
    + "".join(r(12 + i * 46, 88, 32, 26, "#e9eef0") for i in range(4)) + p("M200,74 q50,10 52,80 h-52 z", "#2b5c8a") + r(0, 154, 300, 10, "#3a3a3c") + r(0, 164, 300, 36, "#a79f92"),
 9: r(0, 0, 300, 200, "#f0dfc0") + p("M0,150 L90,50 L150,110 L210,40 L300,140 L300,200 L0,200 z", "#6f7f8f")            # hills
    + p("M0,170 Q80,130 160,165 T300,155 L300,200 L0,200 z", "#4d6147") + c(60, 40, 16, "#e58a3a"),
 10: r(0, 0, 300, 200, "#6fa8d6") + p("M190,30 L226,66 L196,112 L160,72 z", "#d3372f") + line("M196,112 Q170,150 190,200", "#f4f4f4", 2)   # a kite
    + c(60, 50, 22, "#f2f5f7") + c(86, 46, 28, "#f2f5f7") + c(114, 54, 20, "#f2f5f7") + p("M196,112 l-10,14 l16,2 z", "#f3c53c"),
 11: r(0, 0, 300, 200, "#151a30") + r(20, 70, 60, 130, "#2a3048") + r(90, 40, 70, 160, "#20263c") + r(170, 90, 50, 110, "#2f3550") + r(230, 56, 60, 144, "#262c44")  # a city at night
    + "".join(r(x, y, 8, 10, "#f2cf6b") for x, y in ((30, 84), (54, 84), (30, 110), (100, 56), (124, 56), (124, 86), (100, 116), (180, 104), (200, 134), (240, 70), (264, 70), (264, 100), (240, 130), (100, 150), (54, 140))) + c(250, 24, 11, "#f3efe0"),
 12: r(0, 0, 300, 200, "#8fa3ad") + r(0, 120, 300, 80, "#6b6f66") + p("M40,120 V62 L100,30 L160,62 V120 z", "#e8ddc6") + p("M30,64 L100,24 L170,64 L160,70 L100,36 L40,70 z", "#8b3f34")  # a house after rain
    + r(88, 86, 24, 34, "#5b4334") + r(54, 76, 20, 18, "#4a6074") + r(126, 76, 20, 18, "#4a6074") + '<ellipse cx="200" cy="164" rx="70" ry="14" fill="#b7cbd6"/>',
}
for n, body in BOX.items():
    open(tmp + "/a.svg", "w").write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 200" width="300" height="200">{body}</svg>')
    subprocess.run(["rsvg-convert", "-o", tmp + "/a.png", tmp + "/a.svg"], check=True)
    magick(tmp + "/a.png", OUT + f"box-{n}.bmp")
# number 7 is the story's picture as an old print: half the size, a little paler, once saved as a JPEG
magick(TREE, tmp + "/7.jpg", "-resize", "300x200!", "-modulate", "100,80", "+level", "6%,96%", "-quality", "70")
magick(tmp + "/7.jpg", OUT + "box-7.bmp")

tree = Image.open(TREE).convert("RGB"); W, H = tree.size
def keep(im, name):
    im.save(tmp + "/k.png"); magick(tmp + "/k.png", OUT + name + ".bmp")
keep(tree, "tree")
magick(TREE, OUT + "smaller.bmp", "-resize", "160x108!")
magick(TREE, OUT + "brighter.bmp", "-evaluate", "Multiply", "1.3")
magick(TREE, tmp + "/p.jpg", "-quality", "10"); magick(tmp + "/p.jpg", OUT + "poor.bmp")
keep(tree.crop((20, 12, 580, 388)), "cut-a-little")
keep(tree.crop((200, 60, 600, 360)), "cut-a-lot")
keep(tree.transpose(Image.FLIP_LEFT_RIGHT), "mirror")
keep(Image.open(OUT + "box-10.bmp").convert("RGB").transpose(Image.FLIP_LEFT_RIGHT), "kite-mirror")
# the covered copy: a piece of the same picture on top of the lamp, dot for dot
piece = tree.crop((0, 80, 160, 260)); covered = tree.copy(); covered.paste(piece, (220, 80)); keep(covered, "tree-no-lamp")
again = Image.open(OUT + "tree-no-lamp.bmp").convert("RGB")
assert again.crop((220, 80, 380, 260)).tobytes() == again.crop((0, 80, 160, 260)).tobytes() == piece.tobytes()

# the figure with the whole box
f = ImageFont.truetype("/System/Library/Fonts/HelveticaNeue.ttc", 30, index=1)
sheet = Image.new("RGB", (4 * 320 + 20, 3 * 260), "white"); d = ImageDraw.Draw(sheet)
for n in range(1, 13):
    x, y = 20 + (n - 1) % 4 * 320, (n - 1) // 4 * 260
    sheet.paste(Image.open(OUT + f"box-{n}.bmp").convert("RGB"), (x, y + 44)); d.text((x + 150, y + 38), str(n), "#1c2522", f, anchor="ms")
sheet.save("figures/fig-07-1-box.png")


def beside(names, out):
    """Pictures side by side, dot for dot, with a white gap; small ones are shown twice as big."""
    ims = [Image.open(OUT + n + ".bmp").convert("RGB") for n in names]
    ims = [im if im.width == 600 else im.resize((600, 400), Image.NEAREST) for im in ims]
    strip = Image.new("RGB", (len(ims) * 620 - 20, 400), "white")
    for i, im in enumerate(ims):
        strip.paste(im, (i * 620, 0))
    strip.save("figures/" + out)


import os
if os.path.exists(OUT + "tree-squares.bmp"):      # saved by the chapter's program squares.rs: run it first
    beside(["tree", "tree-squares"], "fig-07-3-squares.png")
beside(["tree", "box-7", "box-6"], "fig-07-4-matches.png")
beside(["tree", "tree-no-lamp"], "fig-07-5-lamp.png")
