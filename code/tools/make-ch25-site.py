"""Make the two folders of Anu's bird site for chapter 25: site-before (with a few doors open by mistake) and site-after.
The birds, the notes and the nest are invented. The spot in the photo is the middle of Benniganahalli Lake (chapter 10), so it's in the water, and no tree or house is there. The pictures are drawings.
Run it from the book's folder (it needs pillow and rsvg-convert): .venv/bin/python code/tools/make-ch25-site.py"""
import io, os, shutil, subprocess
from PIL import Image, ImageEnhance
from PIL.TiffImagePlugin import IFDRational as R
ROOT = "code/ch25-my-own-door/"
SKY = '<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8fc0e2"/><stop offset="1" stop-color="#f1efe2"/></linearGradient></defs><rect width="600" height="400" fill="url(#s)"/>'
HERON = '''<g stroke="#5a4a33" stroke-width="5" fill="none"><path d="M-10,60 L-14,132"/><path d="M12,60 L12,132"/></g>
<path d="M-78,58 Q-50,-4 14,2 Q52,8 44,38 Q22,72 -24,62 Q-52,60 -78,74 z" fill="#8d9bab"/><path d="M-72,60 Q-36,24 22,26 Q8,58 -30,56 z" fill="#5c6a7b"/>
<path d="M30,22 Q66,2 48,-34 Q34,-64 58,-84" fill="none" stroke="#dfe3e6" stroke-width="17" stroke-linecap="round"/>
<ellipse cx="64" cy="-90" rx="20" ry="12" fill="#eef0f1"/><path d="M80,-96 L134,-84 L80,-82 z" fill="#e0a13a"/>
<path d="M62,-100 Q36,-104 12,-86 Q38,-92 58,-90 z" fill="#26303a"/><circle cx="70" cy="-93" r="3.2" fill="#26303a"/>'''
REEDS = "".join(f'<path d="M{x},{400} Q{x + 4},{330} {x + b},{250 + h}" stroke="#5f7d3a" stroke-width="5" fill="none"/>' for x, b, h in
                ((12, 10, 20), (30, -8, 0), (48, 14, 34), (66, 4, 10), (540, -10, 24), (560, 8, 0), (580, -4, 40), (594, 6, 14)))


def draw(svg):
    text = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 400" width="600" height="400">{svg}</svg>'
    png = subprocess.run(["rsvg-convert"], input=text.encode(), stdout=subprocess.PIPE, check=True).stdout
    return Image.open(io.BytesIO(png)).convert("RGB")


heron = draw(SKY + '<path d="M0,190 Q90,160 190,184 T380,176 T600,186 V230 H0 z" fill="#7d9b62"/><rect y="215" width="600" height="185" fill="#6fa3c0"/>'
             '<g stroke="#a9cbdc" stroke-width="3"><path d="M90,260 H200 M330,250 H470 M120,330 H230 M370,352 H520"/></g>'
             f'<g transform="translate(280 205)">{HERON}</g><ellipse cx="280" cy="338" rx="62" ry="9" fill="none" stroke="#c6dfea" stroke-width="3"/>' + REEDS)
nest = draw(SKY + '<path d="M0,330 Q200,300 600,336 V400 H0 z" fill="#7d9b62"/>'
            '<path d="M250,400 L262,250 L150,150 L160,142 L272,226 L286,120 L300,122 L300,236 L430,140 L440,150 L312,268 L322,400 z" fill="#6b4a33"/>'
            '<g fill="#5f8a4c"><circle cx="110" cy="140" r="54"/><circle cx="500" cy="130" r="62"/><circle cx="470" cy="190" r="40"/><circle cx="70" cy="190" r="36"/></g>'
            f'<g transform="translate(276 80) scale(.55)">{HERON}</g>'
            '<path d="M196,120 Q290,146 384,120 Q372,180 290,182 Q210,180 196,120 z" fill="#8a6a43"/>'
            '<g stroke="#5a4024" stroke-width="4" fill="none"><path d="M184,122 L300,150 M208,146 L396,122 M214,164 L360,140 M236,176 L372,156 M190,134 L260,124 M320,126 L390,136"/></g>')

e = Image.Exif()
e[0x010F], e[0x0110] = "Example", "Example Phone 5"
e.get_ifd(0x8769)[0x9003] = "2026:12:20 07:15:00"


def dms(x):
    m = round(x * 3600 * 100)
    return R(m // 360000, 1), R(m % 360000 // 6000, 1), R(m % 6000, 100)


g = e.get_ifd(0x8825)
g[1], g[2], g[3], g[4] = "N", dms(12.9971), "E", dms(77.6662)

PAGE = """<html>
<head>
<title>The birds at our lake</title>
<style>body { font-family: Helvetica, Arial, sans-serif; margin: 24px; } img { width: 340px; }</style>
</head>
<body>
<h1>The birds at our lake</h1>
<p>A grey heron stands at the water every morning.</p>
<p><img src="photos/heron.jpg"> <img src="photos/nest.jpg"></p>
<p>%s</p>
</body>
</html>
"""
NOTES = """To do
- find out what herons eat
- take a better photo of the nest
- the nest is in the third tree behind the pump house. Tell nobody!
"""
for folder in ("site-before", "site-after"):
    shutil.rmtree(ROOT + folder, ignore_errors=True)
    os.makedirs(ROOT + folder + "/photos")
    open(ROOT + folder + "/index.html", "w").write(PAGE % "There's a nest too! I won't tell you where. Herons need their rest.")
    heron.save(ROOT + folder + "/photos/heron.jpg", quality=86)
nest.save(ROOT + "site-before/photos/nest.jpg", quality=86, exif=e)
nest.save(ROOT + "site-after/photos/nest.jpg", quality=86)
ImageEnhance.Brightness(nest).enhance(.3).save(ROOT + "site-before/photos/nest-too-dark.jpg", quality=86)
open(ROOT + "site-before/index.html.bak", "w").write(PAGE % "There's a nest too! It's in the third tree behind the pump house.")
open(ROOT + "site-before/notes.txt", "w").write(NOTES)
