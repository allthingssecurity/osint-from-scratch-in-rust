"""Chapter 8's pictures, all made from chapter 7's drawings: the picture pair, and five other covered copies for the limits.
    .venv/bin/python code/tools/make-ch08-pictures.py       # after make-ch07-pictures.py; needs Pillow and magick
The piece is always the two trees on the left: x 0..159, y 80..259."""
import os, shutil, subprocess, tempfile
from PIL import Image
SRC, OUT = "code/ch07-seen-before/photos/", "code/ch08-the-patch/photos/"
tmp = tempfile.mkdtemp()


def bmp(src, out): subprocess.run(["magick", src, "-strip", "-type", "TrueColor", "BMP3:" + out], check=True)
def keep(im, name): im.save(tmp + "/k.png"); bmp(tmp + "/k.png", OUT + name + ".bmp")


for n in ("tree", "tree-no-lamp"):
    shutil.copy(SRC + n + ".bmp", OUT)
tree = Image.open(OUT + "tree.bmp").convert("RGB")
piece = tree.crop((0, 80, 160, 260))


def cover(piece, x, y):
    im = tree.copy(); im.paste(piece, (x, y)); return im


keep(cover(piece, 227, 80), "off-the-grid")                                   # 227 is not a multiple of 20
keep(cover(piece.transpose(Image.FLIP_LEFT_RIGHT), 220, 80), "mirrored")
big = tree.crop((0, 80, 160, 260)).resize((192, 216), Image.LANCZOS)          # 1.2 times as big, same ground line
keep(cover(big.crop((0, 36, 192, 216)), 220, 80), "bigger")
other = Image.open(SRC + "box-6.bmp").convert("RGB").resize((600, 400), Image.LANCZOS)
keep(cover(other.crop((0, 80, 160, 260)), 220, 80), "from-elsewhere")
subprocess.run(["magick", OUT + "tree-no-lamp.bmp", "-quality", "90", tmp + "/j.jpg"], check=True)
bmp(tmp + "/j.jpg", OUT + "saved-as-jpeg.bmp")

if os.path.exists(OUT + "marked.bmp"):      # saved by the chapter's program mark.rs: run it first
    Image.open(OUT + "marked.bmp").convert("RGB").save("figures/fig-08-3-marked.png")
im = Image.open(OUT + "tree-no-lamp.bmp").convert("RGB")
im.crop((200, 120, 440, 300)).resize((960, 720), Image.NEAREST).save("figures/fig-08-4-eye.png")
shutil.copy("figures/fig-07-5-lamp.png", "figures/fig-08-1-pair.png")
