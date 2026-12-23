"""The two small files of chapter 23, cut out of two public files that were downloaded on 23 December 2026.
    python3 code/tools/make-ch23-data.py NEWS.csv QUAKE.geojson       # from the book's folder
  NEWS.csv       a list of 96 pages from the GDELT Project (https://www.gdeltproject.org/)
  QUAKE.geojson  the page us6000uee5 of the USGS, the earthquake office of the United States
news.txt:  time|site|headline. Only headlines in English, and only those about the big earthquake. Times are world time, 30 November 2026.
quake.txt: what the USGS says about the earthquake, one thing a line."""
import csv, json, re, sys, time
from urllib.parse import urlparse
OUT = "code/ch23-what-happened/data/"
rows = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig")))[1:]; kept = []; out = {"another language": 0, "a list of other pages": 0, "another earthquake": 0}
for url, _, when, title in rows:
    if not title.isascii() or title.startswith("Sismo"): out["another language"] += 1; continue
    if title.startswith("Tag :") or "Digest" in title: out["a list of other pages"] += 1; continue
    title = title.split(" | ")[0]                         # the name of the site, which some pages put behind the headline
    title = re.sub(r"(\d) \. (?=\d)", r"\1.", title).replace("B . C .", "B.C.")   # the list has spaces around every full stop: 7 . 4
    title = title.replace("7.4 - magnitude", "7.4 magnitude").replace("7.5 - magnitude", "7.5 magnitude")
    title = re.sub(r" [,;:] ", " ", title)                # commas and the like would count as words
    if re.search(r"3\.5|5\.4|5\.6|6\.0", title): out["another earthquake"] += 1; continue
    kept.append((when[11:16], urlparse(url).netloc.removeprefix("www."), title.strip()))
open(OUT + "news.txt", "w").write("".join("|".join(k) + "\n" for k in kept))
print(len(rows), "pages, kept", len(kept), "left out:", out)

q = json.load(open(sys.argv[2])); p = q["properties"]; first = next(o for o in p["products"]["origin"] if o["source"] == "at")["properties"]
words = p["products"]["general-text"][0]["contents"][""]["bytes"]; page = re.search(r"updated Nov 30, (\d\d:\d\d) UTC", words)[1], re.search(r"A magnitude [\d.]+ earthquake", words)[0]
moment = lambda ms: time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime(ms / 1000))
east, north, deep = q["geometry"]["coordinates"]
open(OUT + "quake.txt", "w").write(f"""when, world time: {moment(p['time'])}
where: {p['place']}
north: {north}
east: {east}
deep, in kilometres: {deep}
strength now: {p['mag']}, {p['status']}
strength at first: {first['magnitude']}, {first['review-status']}
the page of the office at {page[0]}: {page[1]}
""")
print(open(OUT + "quake.txt").read())
