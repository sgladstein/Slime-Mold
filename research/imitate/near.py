#!/usr/bin/env python3
"""The owner's per-second `near` lines (playlog.rs, #1045) as level-3 rows
(12-01, the choice hierarchy, research/bot-choices-2026-12-01/choices.md).

Each second a squad's line carries its middle, order, where the order
points, whether he steered or aimed by hand, and its 7x7 slime grid
(think::grid's squares, `cell=` world units each). A row here is that view
(the grid now and two seconds before, health, order, the destination in
cells) and, as the label, where the squad's middle went over the next
LEAD seconds in cells, rounded to the 7x7 grid: the same 49-cell move the
bot's mover picks (strat/view.rs, the move drill). How he moved (keys or a
click) does not matter; where the squad went does.

    python3 -I research/imitate/near.py LOG_DIR [--lead 3] [--csv OUT.csv]

Prints how many rows each log gives, how often he stood, and how often his
move went toward or away from the slime's mass in the grid, split by
whether that mass grew over the last two seconds (a surge) or shrank.
"""
import glob, math, os, re, sys
from collections import Counter, defaultdict

G = 7
H = G // 2
LEAD = int(sys.argv[sys.argv.index("--lead") + 1]) if "--lead" in sys.argv else 3
KV = re.compile(r"(\w+)=(\S+)")
ORDERS = ["hold", "move", "clear", "fight", "build", "guard", "attack"]


def pair(s):
    try:
        x, y = s.split(",")
        return float(x), float(y)
    except ValueError:
        return None


def parse(path):
    """squad -> {second: line dict}."""
    out = defaultdict(dict)
    for l in open(path, encoding="utf-8", errors="replace"):
        if not l.startswith("near "):
            continue
        d = dict(KV.findall(l))
        try:
            t, q = int(float(d["t"])), int(d["q"])
            g = [int(x) for x in d["g"].split(",")]
        except (KeyError, ValueError):
            continue
        if len(g) != G * G:
            continue
        d["grid"] = g
        out[q][t] = d
    return out


def rows(squads):
    for q, by_t in squads.items():
        for t, d in sorted(by_t.items()):
            ahead, before = by_t.get(t + LEAD), by_t.get(t - 2)
            if not ahead or not before:
                continue
            at, at2, cell = pair(d["at"]), pair(ahead["at"]), float(d.get("cell", 0) or 0)
            if not at or not at2 or cell <= 0:
                continue
            mx = max(-H, min(H, round((at2[0] - at[0]) / cell)))
            my = max(-H, min(H, round((at2[1] - at[1]) / cell)))
            dest = pair(d.get("dest", "none")) if d.get("dest", "none") != "none" else None
            to = ((dest[0] - at[0]) / cell, (dest[1] - at[1]) / cell) if dest else (0.0, 0.0)
            yield {
                "t": t, "q": q, "s0": d["grid"], "s2": before["grid"],
                "hp": float(d.get("hp", 0)), "n": int(d.get("n", 0)),
                "order": d.get("order", "-"), "to": to,
                "moveby": d.get("moveby", "-"), "aimby": d.get("aimby", "-"),
                "move": (mx, my),
            }


def mass_dir(g):
    sx = sy = n = 0.0
    for i, c in enumerate(g):
        y, x = divmod(i, G)
        sx += (x - H) * c
        sy += (y - H) * c
        n += c
    return (sx / n, sy / n, n) if n else (0.0, 0.0, 0.0)


def main(a):
    d = a[0]
    allr = []
    for f in sorted(glob.glob(os.path.join(d, "*.txt"))):
        r = list(rows(parse(f)))
        if r:
            print(f"{os.path.basename(f)}: {len(r)} rows")
        allr += r
    print(f"{len(allr)} rows, lead {LEAD} s")
    if not allr:
        return
    stood = sum(r["move"] == (0, 0) for r in allr)
    print(f"stood (moved under half a cell): {stood / len(allr):.0%}")
    print("moved by keys: %.0f%%" % (100 * sum(r["moveby"] == "manual" for r in allr) / len(allr)))
    split = defaultdict(Counter)
    for r in allr:
        mx, my, n = mass_dir(r["s0"])
        if n < 50 or r["move"] == (0, 0) or math.hypot(mx, my) < 0.3:
            continue
        surge = "slime grew" if sum(r["s0"]) > 1.1 * sum(r["s2"]) else ("slime shrank" if sum(r["s0"]) < 0.9 * sum(r["s2"]) else "steady")
        dot = (r["move"][0] * mx + r["move"][1] * my) / (math.hypot(*r["move"]) * math.hypot(mx, my))
        split[surge]["toward" if dot > 0.38 else "away" if dot < -0.38 else "across"] += 1
    for k, c in split.items():
        tot = sum(c.values())
        print(f"{k:13s} {tot:5d} moves: toward {c['toward'] / tot:.0%}, across {c['across'] / tot:.0%}, away {c['away'] / tot:.0%}")
    if "--csv" in a or "--csv" in sys.argv:
        out = sys.argv[sys.argv.index("--csv") + 1]
        with open(out, "w") as f:
            f.write(",".join([f"s0_{i // G}{i % G}" for i in range(G * G)] + [f"s2_{i // G}{i % G}" for i in range(G * G)] + ["hp", "n", "order", "to_x", "to_y", "moveby", "move_x", "move_y"]) + "\n")
            for r in allr:
                f.write(",".join([str(x) for x in r["s0"] + r["s2"]] + [f"{r['hp']:.0f}", str(r["n"]), str(ORDERS.index(r["order"]) if r["order"] in ORDERS else 7), f"{r['to'][0]:.2f}", f"{r['to'][1]:.2f}", r["moveby"], str(r["move"][0]), str(r["move"][1])]) + "\n")
        print(f"wrote {out}")


if __name__ == "__main__":
    main([x for x in sys.argv[1:] if not x.startswith("--") and not re.fullmatch(r"-?[\d.]+", x) and not x.endswith(".csv")])
