"""Chapter 9's pictures: the story's tree saved as a JPEG at quality 75, a board (a new drawing) put in afterwards, and what
happens when that picture is saved again. JPEGs are made by magick with only -quality set, and turned back into BMP files.
    .venv/bin/python code/tools/make-ch09-pictures.py       # after make-ch06-pictures.py; needs Pillow, rsvg-convert, magick"""
import os, subprocess, tempfile
from PIL import Image
OUT = "code/ch09-saved-twice/photos/"
tmp = tempfile.mkdtemp()


def bmp(src, out): subprocess.run(["magick", src, "-strip", "-type", "TrueColor", "BMP3:" + out], check=True)
def again(src, quality, out):
    subprocess.run(["magick", src, "-quality", str(quality), tmp + "/j.jpg"], check=True); bmp(tmp + "/j.jpg", out)


again("code/ch06-a-picture-is-dots/photos/tree.bmp", 75, tmp + "/tree-75.bmp")          # the first saving
svg = '''<svg xmlns="http://www.w3.org/2000/svg" width="140" height="110"><g fill="#5b5148"><rect x="18" y="50" width="6" height="60"/><rect x="116" y="50" width="6" height="60"/></g>
<rect x="2" y="2" width="136" height="60" rx="4" fill="#f4f1e4" stroke="#2b4a7a" stroke-width="4"/>
<g font-family="Helvetica Neue, Helvetica, Arial" font-weight="bold" font-size="19" text-anchor="middle" fill="#2b4a7a"><text x="70" y="28">OUR</text><text x="70" y="51">SCHOOL</text></g></svg>'''
open(tmp + "/b.svg", "w").write(svg)
subprocess.run(["rsvg-convert", "-o", tmp + "/b.png", tmp + "/b.svg"], check=True)
im, board = Image.open(tmp + "/tree-75.bmp").convert("RGB"), Image.open(tmp + "/b.png")
im.paste(board, (130, 150), board); im.save(tmp + "/c.png"); bmp(tmp + "/c.png", OUT + "board.bmp")   # put in after the first saving
for q in (60, 75, 85, 90, 95):
    again(OUT + "board.bmp", q, OUT + f"board-again-{q}.bmp")
again(OUT + "board.bmp", 75, OUT + "sent.bmp")                 # the whole picture saved once more, as when it is sent on
again(OUT + "sent.bmp", 75, OUT + "sent-again-75.bmp")         # and compared with itself in the same way

# the honest twin: the same board, but there before the first saving
im = Image.open("code/ch06-a-picture-is-dots/photos/tree.bmp").convert("RGB")
im.paste(board, (130, 150), board); im.save(tmp + "/h.png")
again(tmp + "/h.png", 75, OUT + "twin.bmp")
for q in (75, 90):
    again(OUT + "twin.bmp", q, OUT + f"twin-again-{q}.bmp")


def png(names, out):
    """One or two pictures as they are, side by side with a white gap."""
    strip = Image.new("RGB", (len(names) * 620 - 20, 400), "white")
    for i, n in enumerate(names):
        strip.paste(Image.open(OUT + n + ".bmp").convert("RGB"), (i * 620, 0))
    strip.save("figures/" + out)


png(["board"], "fig-09-1-board.png")
if os.path.exists(OUT + "change-75.bmp"):     # saved by the chapter's program compare.rs: run it first
    png(["change-75"], "fig-09-3-same.png")
    png(["change-90", "change-twin"], "fig-09-4-twins.png")
    png(["change-sent"], "fig-09-5-sent.png")
