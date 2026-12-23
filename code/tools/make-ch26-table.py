"""Make companies.txt for chapter 26 from the records of the GLEIF (asked on 23 December 2026, CC0).
It keeps only the seven records that the chapter needs, and only nine things of each. Addresses are left out.
Run it from the book's folder: python3 code/tools/make-ch26-table.py"""
import json
KEEP = ["213800WSGIIZCXF1P572", "529900L73GEWN1O5NH84", "335800BO2LHWJJ8TZI32", "335800B6ZFUT9HAFC181",
        "335800ZFUZ3FBKQASV25", "213800EQUW8VNXC86H19", "335800MMDKR44H523O36"]
found = json.load(open("../detective-book-data/companies/found.json"))
parents = {p[0]: p for p in found["parents"]}
out = ["number,name,name before,country,state,last changed,parent,reason,next"]
for number in KEEP:
    a = found["records"][number]["attributes"]
    e, r = a["entity"], a["registration"]
    before = [o["name"] for o in e["otherNames"] if o["type"] == "PREVIOUS_LEGAL_NAME"]
    line = [number, e["legalName"]["name"], before[0] if before else "-", e["legalAddress"]["country"], r["status"],
            r["lastUpdateDate"][:10], parents[number][1] or "-", parents[number][3] or "-", e["successorEntity"]["lei"] or "-"]
    assert not any("," in x for x in line) and len(before) < 2
    out.append(",".join(line))
open("code/ch26-who-owns-the-owner/companies.txt", "w").write("\n".join(out) + "\n")
