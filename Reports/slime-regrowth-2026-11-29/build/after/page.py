"""Builds Reports/slime-regrowth-2026-11-29/after.html: the cull runs on the cuts-stick build, against the first ones."""
import json, re, sys

OUT = sys.argv[1]
NAMES = {1: "Drifter", 2: "Sprawler", 3: "Trunk", 4: "Swarmer"}


def sim(p, pre="c"):
    t, m, c = [], [], []
    culls = []
    land = None
    for l in open(f"/tmp/claude-0/rg/{pre}{p}.log"):
        mm = re.match(r"  ceiling t (\d+) s: slime (\d+), .*ceiling (\d+) \(landed (\d+)\)", l)
        if mm:
            tt = int(mm.group(1))
            if t and tt <= t[-1]:
                continue
            t.append(tt); m.append(int(mm.group(2))); c.append(int(mm.group(3))); land = int(mm.group(4))
        mm = re.match(r"  cull t ([\d.]+) s: from (\d+) to (\d+) walkers, ([\d.]+)% gone \(asked (\d+)%\), from t ([\d.]+) s; ceiling (\d+)", l)
        if mm:
            culls.append(dict(at=float(mm.group(6)), done=float(mm.group(1)), frm=int(mm.group(2)), to=int(mm.group(3)), gone=float(mm.group(4)), asked=int(mm.group(5)), ceil=int(mm.group(7))))
    # each cull: seconds from its start until the slime is back at 90% and 97% of the ceiling
    for k, cu in enumerate(culls):
        nxt = culls[k + 1]["at"] if k + 1 < len(culls) else 1e9
        # the low point the cull left (births run through it), as a share of what it was
        lows = [v for tt, v in zip(t, m) if cu["at"] <= tt <= cu["at"] + 4]
        cu["low"] = min(lows) if lows else cu["to"]
        cu["cut"] = round(100 * (1 - cu["low"] / max(cu["frm"], 1)))
        cu["back90"] = next((tt - cu["at"] for tt, v in zip(t, m) if cu["done"] <= tt < nxt and v >= 0.9 * cu["ceil"]), None)
        cu["back97"] = next((tt - cu["at"] for tt, v in zip(t, m) if cu["done"] <= tt < nxt and v >= 0.97 * cu["ceil"]), None)
        # walkers a second over the first 30 s after the cull
        i0 = next((i for i, tt in enumerate(t) if tt >= cu["at"] and m[i] == cu["low"]), None)
        i1 = next((i for i, tt in enumerate(t) if i0 is not None and tt >= t[i0] + 30), None)
        cu["rate30"] = round((m[i1] - m[i0]) / (t[i1] - t[i0])) if i0 is not None and i1 is not None else None
    first = next((tt for tt, v, ce in zip(t, m, c) if v >= 0.9 * ce), None)
    return dict(p=p, name=NAMES[p], t=t, m=m, c=c, land=land, culls=culls, first90=first)



before = {}
for p in (1, 2, 3, 4):
    before[p] = sim(p, "c")
sims = [sim(p, "n") for p in (1, 2, 3, 4)]
data = json.dumps(dict(sims=sims))


def fmt_s(s):
    if s is None:
        return "never"
    s = int(round(s))
    return f"{s // 60}:{s % 60:02d}"


cull_rows = ""
def cell(s, share):
    cu = next((c for c in s["culls"] if c["asked"] == share), None)
    if cu is None:
        return "not reached", ""
    if cu["back90"] is None:
        nxt = next((c["at"] for c in s["culls"] if c["at"] > cu["at"]), s["t"][-1])
        return f"not in {fmt_s(nxt - cu['at'])}", f"{cu['cut']}% down"
    return fmt_s(cu["back90"]), f"{cu['cut']}% down"
for s in sims:
    b = before[s["p"]]
    cells = ""
    for share in (25, 50, 75, 90):
        (t0, d0), (t1, d1) = cell(b, share), cell(s, share)
        cells += f"<td>{t1}<span class='sub'>{d1} · was {t0}</span></td>"
    cull_rows += f"<tr><th scope='row'>{s['p']} · {s['name']}</th><td>{s['land']:,} → {max(s['c']):,}<span class='sub'>was {max(b['c']):,}</span></td><td>{fmt_s(s['first90'])}<span class='sub'>was {fmt_s(b['first90'])}</span></td>{cells}</tr>"
html = open("Reports/slime-regrowth-2026-11-29/build/after/template.html").read()
html = html.replace("@@DATA@@", data).replace("@@CULLROWS@@", cull_rows)
html = html.replace("@@LEDE@@", open("Reports/slime-regrowth-2026-11-29/build/after/lede.html").read()).replace("@@NOTE@@", open("Reports/slime-regrowth-2026-11-29/build/after/note.html").read())
open(OUT, "w").write(html)
for s in sims:
    print(s["p"], s["land"], max(s["c"]), s["first90"], [(c["asked"], c["cut"], c["low"], c["back90"], c["back97"], c["rate30"]) for c in s["culls"]], s["t"][-1])
