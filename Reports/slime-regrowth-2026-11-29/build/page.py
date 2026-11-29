"""Builds Reports/slime-regrowth-2026-11-29/index.html from the cull runs and the play logs."""
import json, re, sys

OUT = sys.argv[1]
NAMES = {1: "Drifter", 2: "Sprawler", 3: "Trunk", 4: "Swarmer"}


def sim(p):
    t, m, c = [], [], []
    culls = []
    land = None
    for l in open(f"/tmp/claude-0/rg/c{p}.log"):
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


sims = []
for p in (1, 2, 3, 4):
    try:
        sims.append(sim(p))
    except FileNotFoundError:
        pass

games = json.load(open("/tmp/claude-0/rg/an/games.json"))
order = ["drifter", "sprawler", "trunk", "swarmer", "sporer", "sleeper", "grudge", "dozer"]
rows = []
for tier in order:
    gs = [g for g in games if g["tier"] == tier]
    if not gs:
        continue
    near = sum(sum(v >= 0.9 * 2 * g["m"][0] for v in g["m"]) for g in gs)
    dur = sum(g["t"][-1] for g in gs)
    reached = [next(t for t, v in zip(g["t"], g["m"]) if v >= 0.9 * 2 * g["m"][0]) for g in gs if any(v >= 0.9 * 2 * g["m"][0] for v in g["m"])]
    peaks = sorted(max(g["m"]) / g["m"][0] for g in gs)
    rows.append(dict(tier=tier.title(), games=len(gs), minutes=round(dur / 60), near=round(near / 60, 1), share=round(100 * near / max(dur, 1)), reached=len(reached), when=sorted(reached), peak=round(peaks[len(peaks) // 2], 2)))
pick = {"2026-11-29T05-50-56": "Planet 1, Drifter, 29 Nov 05:50 (19 min, 2 stars)", "2026-11-29T04-54-12": "Planet 2, Sprawler, 29 Nov 04:54", "2026-11-29T06-45-26": "Planet 1, Drifter, 29 Nov 06:45 (your last game)"}
examples = [dict(title=pick[g["name"]], t=g["t"], m=g["m"], roof=2 * g["m"][0]) for g in games if g["name"] in pick]
examples.sort(key=lambda e: list(pick.values()).index(e["title"]))
tot_min = round(sum(g["t"][-1] for g in games) / 60)
tot_near = round(sum(sum(v >= 0.9 * 2 * g["m"][0] for v in g["m"]) for g in games) / 60)

data = json.dumps(dict(sims=sims, examples=examples))


def fmt_s(s):
    if s is None:
        return "never"
    s = int(round(s))
    return f"{s // 60}:{s % 60:02d}"


cull_rows = ""
for s in sims:
    cells = ""
    for share in (25, 50, 75, 90):
        cu = next((c for c in s["culls"] if c["asked"] == share), None)
        if cu is None:
            cells += "<td class='muted'>running</td>"
        else:
            rate = f" · {cu['rate30']:+,} a s" if cu["rate30"] and cu["rate30"] > 0 and cu["asked"] > 25 else ""
            cells += f"<td>{fmt_s(cu['back90'])}<span class='sub'>{cu['cut']}% down{rate}</span></td>"
    cull_rows += f"<tr><th scope='row'>{s['p']} · {s['name']}</th><td>{s['land']:,} → {max(s['c']):,}</td><td>{fmt_s(s['first90'])}</td>{cells}</tr>"

log_rows = "".join(
    f"<tr><th scope='row'>{r['tier']}</th><td>{r['games']}</td><td>{r['minutes']}</td><td>{r['reached']}</td><td>{', '.join(fmt_s(w) for w in r['when']) or '–'}</td><td>{r['near']:g} ({r['share']}%)</td><td>{r['peak']:.2f}×</td></tr>"
    for r in rows
)

html = open("/tmp/claude-0/rg/an/template.html").read()
html = html.replace("@@DATA@@", data).replace("@@CULLROWS@@", cull_rows).replace("@@LOGROWS@@", log_rows)
html = html.replace("@@LEDE@@", open("/tmp/claude-0/rg/an/lede.html").read()).replace("@@LOGNOTE@@", open("/tmp/claude-0/rg/an/lognote.html").read())
html = html.replace("@@TOTMIN@@", str(tot_min)).replace("@@TOTNEAR@@", str(tot_near)).replace("@@NGAMES@@", str(len(games)))
open(OUT, "w").write(html)
for s in sims:
    print(s["p"], s["land"], max(s["c"]), s["first90"], [(c["asked"], c["cut"], c["low"], c["back90"], c["back97"], c["rate30"]) for c in s["culls"]], s["t"][-1])
print(rows)
