"""Take pictures of our own invented pages for chapters 24 and 25, as a web browser shows them.
It needs pillow and a browser without a window (Chromium's headless shell). Say where the browser is. Nothing but our own files and 127.0.0.1 is opened.
Run it from the book's folder. For chapter 25, first start the server there (cargo run -q --bin serve):
.venv/bin/python code/tools/make-ch24-ch25-figures.py BROWSER"""
import os, subprocess, sys, tempfile
from PIL import Image, ImageOps
work = tempfile.mkdtemp()


def shot(address, width, height, scale=1.6):
    out = f"{work}/shot.png"
    subprocess.run([sys.argv[1], f"--screenshot={out}", f"--window-size={width},{height}", f"--force-device-scale-factor={scale}",
                    f"--user-data-dir={work}/profile", address], check=True, stderr=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
    return Image.open(out).convert("RGB")


def frame(im):
    return ImageOps.expand(im, 2, "#8f8b99")


def beside(a, b, gap=30):
    both = Image.new("RGB", (a.width + b.width + gap, max(a.height, b.height)), "white")
    both.paste(a, (0, 0)); both.paste(b, (a.width + gap, 0))
    return both


def save(im, name):
    im.save(f"figures/{name}.png", optimize=True)
    print(name, im.size, os.path.getsize(f"figures/{name}.png") // 1024, "KB")


shops = "file://" + os.path.abspath("code/ch24-the-shop/data") + "/"
city = shot(shops + "city-wheel.html", 470, 580)
sunny = shot(shops + "sunny-lane-2019.html", 470, 580)
save(frame(city), "fig-24-1-shop")
save(beside(frame(city), frame(sunny)), "fig-24-4-both")
save(frame(shot("http://127.0.0.1:8025/", 780, 420)), "fig-25-1-site")
save(frame(shot("http://127.0.0.1:8025/photos/", 460, 225)), "fig-25-3-list")
