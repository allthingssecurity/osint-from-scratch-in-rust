"""Chapter 10's picture: a drawing of a lake, a train, a metro station and a water tower, from the same walk as evening.bmp.
    python3 code/tools/make-ch10-picture.py       # from the book's folder; needs rsvg-convert
We drew it with the map beside us: from the east end of the lake, looking west, the metro is on the left (south), the railway on the right
(north), a small island is in the water, and the tower is far away in front. Sizes are not to scale. It writes figures/fig-10-2-walk.png."""
import subprocess, tempfile
P = []
a = P.append
a('''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 400" width="1200" height="800">
<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6d7fb0"/><stop offset="1" stop-color="#f3c69a"/></linearGradient>
<linearGradient id="w" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e0b793"/><stop offset="1" stop-color="#5f7fa6"/></linearGradient></defs>
<rect width="600" height="400" fill="url(#s)"/>''')
# far away: low trees and the water tower
for x, r in ((150, 14), (175, 18), (205, 13), (232, 16), (262, 14), (290, 12), (352, 13), (378, 17), (404, 14), (432, 16)):
    a(f'<circle cx="{x}" cy="206" r="{r}" fill="#5d7a5f"/>')
a('<g fill="#6b6f7c"><path d="M314,212 L317,166 L331,166 L334,212 z"/><path d="M304,142 h40 l-6,24 h-28 z"/><path d="M302,142 L324,130 L346,142 z"/></g>')
a('<rect y="206" width="600" height="194" fill="#5b7a4b"/>')
# the lake with its island
a('<path d="M150,216 L452,216 L560,330 Q300,372 34,330 z" fill="url(#w)"/><ellipse cx="292" cy="250" rx="34" ry="8" fill="#4d6b41"/><circle cx="280" cy="238" r="11" fill="#4f7446"/><circle cx="300" cy="235" r="14" fill="#5b8450"/>')
# right: the bank with the railway and a train
a('<path d="M600,250 L440,206 L452,216 L560,330 L600,336 z" fill="#6f6a55"/><path d="M600,250 L440,204 L440,208 L600,262 z" fill="#8c8776"/>')
def cars(f0, f1, col, n):
    """One carriage of the train between two fractions of the line from far (430, 205) to near (600, 252)."""
    p = lambda f: (430 + 170 * f, 205 + 47 * f, 6 + 48 * f)
    (x0, y0, h0), (x1, y1, h1) = p(f0), p(f1)
    a(f'<path d="M{x0:.1f},{y0:.1f} L{x1:.1f},{y1:.1f} L{x1:.1f},{y1 - h1:.1f} L{x0:.1f},{y0 - h0:.1f} z" fill="{col}"/>')
    for i in range(n):
        g0, g1 = f0 + (f1 - f0) * (i + .25) / n, f0 + (f1 - f0) * (i + .75) / n
        (a0, b0, c0), (a1, b1, c1) = p(g0), p(g1)
        a(f'<path d="M{a0:.1f},{b0 - c0 * .5:.1f} L{a1:.1f},{b1 - c1 * .5:.1f} L{a1:.1f},{b1 - c1 * .8:.1f} L{a0:.1f},{b0 - c0 * .8:.1f} z" fill="#f7e3a6"/>')
cars(.10, .24, "#2b5b8c", 2); cars(.26, .46, "#2b5b8c", 3); cars(.49, .73, "#2b5b8c", 3); cars(.77, 1.02, "#a5382f", 2)
# left: the metro on its pillars, and the station
for x, y0, y1, w in ((128, 178, 216, 4), (104, 168, 224, 6), (72, 154, 240, 8), (26, 134, 268, 12)):
    a(f'<rect x="{x}" y="{y0}" width="{w}" height="{y1 - y0}" fill="#8d8c90"/>')
a('<path d="M0,112 L150,176 L150,184 L0,140 z" fill="#b9b7ba"/>')
a('<path d="M0,40 L98,118 L98,158 L0,122 z" fill="#7a4f8f"/><path d="M0,20 L104,112 L104,120 L0,42 z" fill="#d9d5dc"/>')
for f in (.12, .37, .62, .85):
    x = 98 * f; y = 40 + 78 * f + 14; h = 34 * (1 - f) + 14
    a(f'<path d="M{x:.1f},{y:.1f} l14,8 v{h:.1f} l-14,-6 z" fill="#f7e3a6"/>')
a('<g transform="translate(30,196) skewY(12)"><rect x="8" width="68" height="26" rx="3" fill="#ffffff" stroke="#7a4f8f" stroke-width="3"/><text x="42" y="19" font-family="Helvetica Neue, Helvetica, Arial" font-weight="bold" font-size="17" text-anchor="middle" fill="#7a4f8f">METRO</text></g>')
# in front: the path round the lake
a('<path d="M0,352 Q300,396 600,350 L600,400 L0,400 z" fill="#b8a786"/><path d="M0,346 Q300,390 600,344 L600,352 Q300,398 0,354 z" fill="#4b6a3e"/></svg>')
t = tempfile.mkdtemp() + "/w.svg"
open(t, "w").write("\n".join(P))
subprocess.run(["rsvg-convert", "-w", "900", "-o", "figures/fig-10-2-walk.png", t], check=True)
print("figures/fig-10-2-walk.png")
