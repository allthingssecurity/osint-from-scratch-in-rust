"""Chapter 12's files: the heights, the drawing of the skyline, the same drawing with a ruler, and the map.
    python3 code/tools/make-ch12-heights.py FILE     # from the book's folder; needs numpy, pillow and rsvg-convert
FILE is N13E077.tif, one square degree of Copernicus WorldDEM-30: 3600 x 3600 heights, the first row at 14 degrees north.
heights.txt: 275 rows of 300 heights, one for every 100 metres, in whole metres. The first is at 13.5 N 77.55 E.
Every height takes 5 bytes: 4 digits, then a space or the end of the line.
The drawing doesn't use heights.txt. It uses all the heights of FILE (one every 30 metres) and the bend of the earth."""
import subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
Image.MAX_IMAGE_PIXELS = None
FOLDER = "code/ch12-the-hills-dont-move/"
all_heights = np.array(Image.open(sys.argv[1]), dtype=float)
ROWS, COLUMNS = 275, 300
NORTH, EAST = 13.5, 77.55                         # row 0, column 0
CAMERA = (13.3245, 77.7236)                       # the east shore of a lake, next to a main road
FIRST, DOTS = 300, 1000 * np.pi / 180             # the left edge of the ruler; 1000 dots a radian, so 1 metre up in 1 km is 1 dot


def height(lat, lon):
    """The height at a spot, worked out from the four heights around it."""
    r, c = (14 - np.asarray(lat)) * 3600 - .5, (np.asarray(lon) - 77) * 3600 - .5
    i, j = np.floor(r).astype(int), np.floor(c).astype(int)
    r, c, h = r - i, c - j, all_heights
    return (h[i, j] * (1 - r) + h[i + 1, j] * r) * (1 - c) + (h[i, j + 1] * (1 - r) + h[i + 1, j + 1] * r) * c


def climbs(degrees, near, far):
    """The steepest climb between two distances, in metres up for each kilometre."""
    way, t = np.arange(near, far + 1, 20.), np.radians(degrees)
    there = height(CAMERA[0] + way * np.cos(t) / 111000, CAMERA[1] + way * np.sin(t) / 108000)
    return ((there - way ** 2 / 12742000 - height(*CAMERA) - 2) / way * 1000).max()


lat = NORTH - np.arange(ROWS) * 100 / 111000
lon = EAST + np.arange(COLUMNS) * 100 / 108000
grid = np.rint(height(lat[:, None] + 0 * lon, 0 * lat[:, None] + lon)).astype(int)
with open(FOLDER + "heights.txt", "w") as out:
    for row in grid:
        out.write(" ".join(f"{h:04}" for h in row) + "\n")

# ---- the drawing: 1 dot is 1 metre up in 1 kilometre; the 13 marks are 5 degrees apart
W, H, EYE, LEFT = 1100, 420, 270, 26
x_of = lambda degrees: LEFT + (degrees - FIRST) * DOTS
P = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}">'
     '<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#dfe3e6"/><stop offset="1" stop-color="#f7f5f0"/></linearGradient>'
     '<linearGradient id="w" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#d5dcdf"/><stop offset="1" stop-color="#93a9b3"/></linearGradient></defs>'
     f'<rect width="{W}" height="{H}" fill="url(#s)"/>']
xs = np.arange(0, W + 1, 2)
for near, far, colour in ((9000, 15000, "#b9c4cb"), (6600, 15000, "#94a6ae"), (4500, 6600, "#6f8a8c"), (1500, 4500, "#5f7f6c"), (300, 1500, "#4c6b4d")):
    ys = [min(EYE + 2, EYE - climbs(FIRST + (x - LEFT) / DOTS, near, far)) for x in xs]
    P.append(f'<path fill="{colour}" d="M0,{EYE + 4} ' + " ".join(f"L{x},{y:.1f}" for x, y in zip(xs, ys)) + f' L{W},{EYE + 4} z"/>')
P.append(f'<rect y="{EYE + 2}" width="{W}" height="{H - EYE}" fill="url(#w)"/>')
P.append(f'<path d="M0,{EYE + 2} h{W} v7 Q800,{EYE + 14} 500,{EYE + 9} T0,{EYE + 11} z" fill="#56704f"/>')
P.append(f'<path d="M0,{H} V392 Q300,372 620,384 T{W},366 V{H} z" fill="#8a7f5c"/>')
for x, y in ((90, 384), (150, 380), (420, 378), (760, 382), (905, 376)):
    P.append("".join(f'<path d="M{x + d},{y + 6} q{d / 2},-14 {d},-24" stroke="#5e6b3c" stroke-width="2.4" fill="none"/>' for d in (-8, -3, 2, 7)))
px = x_of(360)
P.append(f'<rect x="{px - 5:.1f}" y="{EYE + 22}" width="10" height="92" fill="#6a4a32"/>'
         f'<rect x="{px - 22:.1f}" y="{EYE + 14}" width="44" height="44" rx="4" fill="#f4efe0" stroke="#6a4a32" stroke-width="4"/>'
         f'<text x="{px:.1f}" y="{EYE + 48}" font-family="Helvetica Neue, Helvetica, Arial" font-weight="bold" font-size="32" text-anchor="middle" fill="#2c2c2c">N</text>')


def save(parts, name):
    subprocess.run(["rsvg-convert", "-w", "1100", "-o", name], input="\n".join(parts + ["</svg>"]).encode(), check=True)


save(P, "figures/fig-12-1-hills.png")
true = [climbs(FIRST + 5 * i, 300, 15000) for i in range(13)]
marks = [round(t) for t in true]
R = list(P)
R.append(f'<line x1="0" x2="{W}" y1="{EYE}" y2="{EYE}" stroke="#c2185b" stroke-width="2" stroke-dasharray="9 6"/>')
R.append(f'<rect x="4" y="{EYE + 72}" width="404" height="30" rx="4" fill="#ffffff"/><text x="12" y="{EYE + 94}" font-family="Helvetica Neue, Helvetica, Arial" font-size="21" fill="#8d0f41">The dashed line is as high as the camera.</text>')
for i, m in enumerate(marks):
    x = x_of(FIRST + 5 * i)
    R.append(f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{EYE}" y2="{EYE - m}" stroke="#c2185b" stroke-width="3"/><circle cx="{x:.1f}" cy="{EYE - m}" r="4" fill="#c2185b"/>'
             f'<text x="{x:.1f}" y="{EYE - m - 12}" font-family="Helvetica Neue, Helvetica, Arial" font-weight="bold" font-size="25" text-anchor="middle" fill="#1c2522">{m}</text>')
save(R, "figures/fig-12-4-ruler.png")
print("camera: column %.1f, row %.1f" % ((CAMERA[1] - EAST) * 1080, (NORTH - CAMERA[0]) * 1110))
print("measured from the drawing:", marks)

# ---- the map, from heights.txt: light and shade, with the places of the chapter
SCALE = 3
g = grid.astype(float)
down, right = np.gradient(g)
shade = np.clip(1 - (down + right) / 28, .45, 1.3)
t = np.clip((g - 780) / 500, 0, 1)[..., None]
rgb = (np.array([214, 226, 200]) * (1 - t) + np.array([176, 142, 104]) * t) * shade[..., None]
picture = Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8)).resize((COLUMNS * SCALE, ROWS * SCALE), Image.BICUBIC)
draw = ImageDraw.Draw(picture)
font = ImageFont.truetype("/System/Library/Fonts/HelveticaNeue.ttc", 27, index=1)


def dot(column, row, label, colour, dx=16, dy=-16):
    x, y = column * SCALE, row * SCALE
    draw.ellipse((x - 9, y - 9, x + 9, y + 9), fill=colour, outline="white", width=3)
    draw.text((x + dx, y + dy), label, font=font, fill="#111111", stroke_width=4, stroke_fill="white")


cx, cy = 188 * SCALE, 195 * SCALE
for degrees in (300, 360):
    a = np.radians(degrees)
    draw.line((cx, cy, cx + 150 * SCALE * np.sin(a), cy - 150 * SCALE * np.cos(a)), fill="#125a96", width=3)
top = np.unravel_index(grid.argmax(), grid.shape)
dot(top[1], top[0], "Nandi Hills", "#444444", dx=-165, dy=-16)
dot(80, 70, "B", "#c2185b")
dot(188, 195, "A", "#125a96")
draw.line((30, 795, 30 + 50 * SCALE, 795), fill="#111111", width=5)
draw.text((40, 758), "5 km", font=font, fill="#111111", stroke_width=4, stroke_fill="white")
picture.save("figures/fig-12-5-map.jpg", quality=86)
print("highest: %d m at column %d, row %d" % (grid.max(), top[1], top[0]))
