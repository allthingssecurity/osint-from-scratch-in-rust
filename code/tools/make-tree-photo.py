"""Draw the story's picture and write into it the details a phone would write. The picture is a drawing, not a photo."""
import subprocess, sys, tempfile, os
from PIL import Image
from PIL.TiffImagePlugin import IFDRational as R
out = sys.argv[1]
svg = '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 800" width="1200" height="800">
<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7fb2d9"/><stop offset="1" stop-color="#dfeaf0"/></linearGradient></defs>
<rect width="1200" height="800" fill="url(#s)"/><rect y="430" width="1200" height="370" fill="#8fae6b"/>
<path d="M0,560 L1200,500 L1200,680 L0,760 z" fill="#8c8d92"/><path d="M0,655 L1200,585" stroke="#e9e6d8" stroke-width="7" stroke-dasharray="60 45"/>
<g fill="#5f8a4c"><circle cx="90" cy="380" r="95"/><circle cx="230" cy="400" r="75"/><circle cx="1090" cy="370" r="105"/><circle cx="960" cy="405" r="70"/></g>
<g fill="#6b4a33"><rect x="78" y="400" width="22" height="80"/><rect x="1080" y="400" width="24" height="85"/></g>
<path d="M330,712 L980,590 L990,620 L350,745 z" fill="#5c5f63" opacity="0.55"/>
<path d="M300,690 L900,560 L905,592 L310,735 z" fill="#6b4a33"/><path d="M300,680 q-45,8 -52,46 q30,24 70,14 z" fill="#523724"/>
<g fill="#47743c"><circle cx="880" cy="545" r="72"/><circle cx="960" cy="520" r="82"/><circle cx="1030" cy="570" r="66"/><circle cx="930" cy="600" r="64"/><circle cx="820" cy="560" r="48"/></g>
<path d="M596,500 L800,528 L800,538 L600,512 z" fill="#5c5f63" opacity="0.6"/><rect x="586" y="250" width="14" height="260" fill="#3c4247"/><circle cx="593" cy="240" r="24" fill="#f3eccb" stroke="#3c4247" stroke-width="6"/>
</svg>'''
d = tempfile.mkdtemp(); open(d + "/a.svg", "w").write(svg)
subprocess.run(["rsvg-convert", "-o", d + "/a.png", d + "/a.svg"], check=True)
im = Image.open(d + "/a.png").convert("RGB"); e = Image.Exif()
e[0x010F], e[0x0110] = "Example", "Example Phone 5"
e.get_ifd(0x8769)[0x9003] = "2024:08:14 16:05:00"
def dms(x):
    m = round(x * 3600 * 100); return (R(m // 360000, 1), R(m % 360000 // 6000, 1), R(m % 6000, 100))
g = e.get_ifd(0x8825); g[1], g[2], g[3], g[4] = "N", dms(12.9763), "E", dms(77.5929)
im.save(out, quality=88, exif=e)
