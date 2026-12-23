"""Make the invented shops of chapter 24: records, archive days, pages and texts, and the drawings of two bicycles.
All shops are invented. Their names end in .example, and nobody can own such a name.
Run it from the book's folder (it needs pillow and rsvg-convert): .venv/bin/python code/tools/make-ch24-shops.py"""
import io, os, shutil, subprocess
from PIL import Image
ROOT = "code/ch24-the-shop/data/"
shutil.rmtree(ROOT, ignore_errors=True)
os.makedirs(ROOT + "pictures")


def write(name, text):
    open(ROOT + name, "w").write(text)


def bike(color, name):
    wheel = lambda x: f'<circle cx="{x}" cy="180" r="62" fill="none" stroke="#2b2f33" stroke-width="9"/>' + "".join(
        f'<path d="M{x},180 l{dx},{dy}" stroke="#8b9096" stroke-width="2"/>' for dx, dy in ((58, 0), (-58, 0), (0, 58), (0, -58), (41, 41), (-41, 41), (41, -41), (-41, -41)))
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 270" width="400" height="270"><rect width="400" height="270" fill="#eef1ea"/>
<rect y="240" width="400" height="30" fill="#cfd3c6"/>{wheel(110)}{wheel(292)}
<g fill="none" stroke="{color}" stroke-width="10" stroke-linejoin="round" stroke-linecap="round"><path d="M110,180 L160,100 L262,100 L190,180 Z M160,100 L190,180 M292,180 L256,72"/></g>
<path d="M160,100 L152,76" stroke="#2b2f33" stroke-width="8"/><path d="M128,72 H176" stroke="#2b2f33" stroke-width="13" stroke-linecap="round"/>
<path d="M256,72 Q262,54 292,58" stroke="#2b2f33" stroke-width="8" fill="none" stroke-linecap="round"/><circle cx="190" cy="180" r="14" fill="#2b2f33"/><path d="M190,180 L206,210 M196,210 H218" stroke="#2b2f33" stroke-width="7"/></svg>'''
    png = subprocess.run(["rsvg-convert"], input=svg.encode(), stdout=subprocess.PIPE, check=True).stdout
    Image.open(io.BytesIO(png)).convert("RGB").save(ROOT + "pictures/" + name, quality=88)


bike("#1f62a8", "sunny-lane-blue-bike.jpg")
bike("#b3262e", "sunny-lane-red-bike.jpg")

SAME = ["Trusted since 1998, and still in love with bicycles.", "Our workshop is behind the old cinema.",
        "Every bicycle is checked by hand before it leaves the shop.", "We repair brakes, chains and lamps while you wait.",
        "Bring your old bicycle, and we will find it a new home."]
CITY = ["City Wheel Bikes is a small family shop."] + SAME + ["All bicycles cost 999 rupees, only today!", "Please pay first, and then we send your bicycle."]
SUNNY = ["Sunny Lane Cycles is a small family shop."] + SAME + ["Come in and try a bicycle before you buy it.", "We are open from Tuesday to Saturday."]
PEDAL = ["Pedal House sells bicycles for children.", "All our bicycles have small wheels and strong brakes.", "You can rent one for a week.",
         "Our shop is open every day.", "We also have lamps, bells and baskets.", "Ask us about lessons for beginners."]
PAGE = """<html>
<head>
<title>{title}</title>
<style>body {{ font-family: Helvetica, Arial, sans-serif; margin: 22px; }} h1, a {{ color: {color}; }} img {{ width: 200px; }}</style>
</head>
<body>
<h1>{title}</h1>
<p><img src="pictures/sunny-lane-blue-bike.jpg"> <img src="pictures/sunny-lane-red-bike.jpg"></p>
{text}
<p>
{links}
</p>
</body>
</html>
"""


def page(name, title, color, text, links):
    write(name + ".html", PAGE.format(title=title, color=color, text="\n".join(f"<p>{t}</p>" for t in text),
                                      links="\n".join(f'<a href="{a}">{b}</a>' for a, b in links)))
    write(name + ".txt", "\n".join(text) + "\n")


page("city-wheel", "City Wheel Bikes", "#a3165a", CITY, [("bikes.html", "Our bicycles"), ("#", "Contact"), ("#", "Send it back"),
     ("https://sunny-lane-cycles.example/repairs.html", "Repairs")])
page("sunny-lane-2019", "Sunny Lane Cycles", "#134a2e", SUNNY, [("bikes.html", "Our bicycles"), ("contact.html", "Contact"), ("back.html", "Send it back"), ("repairs.html", "Repairs")])
write("pedal-house.txt", "\n".join(PEDAL) + "\n")
for name, first, last in (("city-wheel-bikes", "2026-12-04", "2027-12-04"), ("sunny-lane-cycles", "2001-03-12", "2028-03-12")):
    write(name + "-record.txt", f"Domain Name: {name}.example\nCreation Date: {first}\nRegistry Expiry Date: {last}\n")
write("archive.txt", "".join(f"{n}.example,{d}\n" for n, d in (
    ("sunny-lane-cycles", "2001-05-20"), ("sunny-lane-cycles", "2008-02-11"), ("sunny-lane-cycles", "2019-08-14"), ("sunny-lane-cycles", "2026-11-30"),
    ("city-wheel-bikes", "2026-12-06"), ("city-wheel-bikes", "2026-12-20"))))
