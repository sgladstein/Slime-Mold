#!/usr/bin/env python3
"""Reads a whole-game paired curve (12-09, the bot thread): every arm of a
pc-curve -ArmFile run against main on the same cells (step, seed, pip),
uncapped or capped alike. The deciding measure the bot thread has used
since base1: in each pair the better game is the one that won (or was
decided for the squad) over one still open over one lost; between two
wins the sooner, two open games the one with more alive, two losses the
later. Ties (both lost at the same second, both open with the same
alive) count for neither. Sign test, two-sided.

Per arm it prints pairs better/worse with p, wins, open and lost by pip,
mean alive at the end and the seconds lost games lasted, and any
`key=` counters named on the command line (summed per arm), e.g.
`guards sidestepped` for hard1.

    python3 -I research/drills/arm_pairs.py ROWS [KEY ...]

ROWS: the curve file (UTF-8; iconv a UTF-16 one first), CURVE lines.
"""
import math
import re
import sys
from collections import defaultdict


def fields(line):
    return dict(re.findall(r"(\w+)=(\S+)", line))


def read(path):
    games = {}
    for line in open(path, encoding="utf-8", errors="replace"):
        if not line.startswith("CURVE ") or " league " not in line:
            continue
        head, rest = line.split(" league ", 1)
        h, f = fields(head), fields(rest)
        cell = (int(h["step"]), int(h["seed"]), h["pip"])
        games[(h["arm"], cell)] = f
    return games


def outcome(f):
    """(rank, tiebreak): won/decided 2 (sooner better), open 1 (more alive
    better), lost 0 (later better)."""
    how, secs, alive = f.get("how", "?"), float(f.get("secs", 0)), int(f.get("alive", 0))
    # A decided game counts by its won= (decided against the squad is lost).
    if f.get("won") == "1" or how == "won":
        return (2, -secs)
    if how == "open":
        return (1, alive)
    return (0, secs)


def sign_p(b, w):
    n = b + w
    if n == 0:
        return 1.0
    k = min(b, w)
    p = sum(math.comb(n, i) for i in range(k + 1)) / 2**n
    return min(1.0, 2 * p)


def kind(f):
    r = outcome(f)[0]
    return ["lost", "open", "won"][r]


def main():
    path, keys = sys.argv[1], sys.argv[2:]
    games = read(path)
    arms = sorted({a for a, _ in games}, key=lambda a: (a != "main", a))
    cells = sorted({c for _, c in games})
    print(f"{len(games)} games, {len(cells)} cells, arms {', '.join(arms)}")
    for a in arms:
        mine = {c: games[(a, c)] for c in cells if (a, c) in games}
        by = defaultdict(lambda: defaultdict(int))
        for c, f in mine.items():
            by[c[2]][kind(f)] += 1
        res = " | ".join(f"{pip} won {d['won']} open {d['open']} lost {d['lost']}" for pip, d in sorted(by.items()))
        alive = sum(int(f.get("alive", 0)) for f in mine.values()) / max(1, len(mine))
        lost = [float(f["secs"]) for f in mine.values() if kind(f) == "lost"]
        line = f"{a:10s} n {len(mine):3d} | {res} | alive {alive:.1f} | lost at {sum(lost) / max(1, len(lost)):.0f} s"
        if a != "main":
            b = w = 0
            per = defaultdict(lambda: [0, 0])
            for c, f in mine.items():
                m = games.get(("main", c))
                if m is None:
                    continue
                x, y = outcome(f), outcome(m)
                if x > y:
                    b += 1
                    per[c[2]][0] += 1
                elif x < y:
                    w += 1
                    per[c[2]][1] += 1
            pp = " ".join(f"{pip} {v[0]}:{v[1]}" for pip, v in sorted(per.items()))
            line += f" | pairs better {b} worse {w} p {sign_p(b, w):.3f} ({pp})"
        for k in keys:
            vals = [f[k] for f in mine.values() if k in f]
            if vals and all("/" in v for v in vals):
                tot = [sum(float(v.split("/")[i]) for v in vals) for i in range(len(vals[0].split("/")))]
                line += f" | {k} " + "/".join(f"{t:.0f}" for t in tot)
            elif vals:
                line += f" | {k} {sum(float(v) for v in vals):.0f}"
        print(line)
    # The pairs one by one, for reading the games.
    print()
    print("cell            " + "  ".join(f"{a:>16s}" for a in arms))
    for c in cells:
        row = []
        for a in arms:
            f = games.get((a, c))
            row.append("-" if f is None else f"{kind(f)} {float(f.get('secs', 0)):.0f}s a{f.get('alive', '?')}")
        print(f"{c[0]}:{c[1]} {c[2]:5s}      " + "  ".join(f"{r:>16s}" for r in row))


if __name__ == "__main__":
    main()
