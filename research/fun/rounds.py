"""Retakes, the clean-up tail and per-second contact from a play log (Reports/fun-metrics-2026-12-06)."""
import sys, os, json, statistics as st
sys.path.insert(0, os.path.dirname(__file__))
from parse import parse, num

def retakes(R):
    """Crystals the slime let go (h -> not h) and how soon it held them again."""
    rows = []
    for c in R['crystals']:
        parts = c.split()
        t = int(parts[1].split('=')[1])
        flags = ['h' in p.split('/')[-1] for p in parts[2:]]
        rows.append((t, flags))
    lost_at = {}
    gaps = []
    lets = 0
    for t, fl in rows:
        for i, h in enumerate(fl):
            if not h and i not in lost_at and any(r[1][i] for r in rows if r[0] < t):
                lost_at[i] = t
                lets += 1
            elif h and i in lost_at:
                gaps.append(t - lost_at.pop(i))
    return lets, gaps

def tail40(R, landed):
    S = R['sec']; ts = sorted(S)
    below = [t for t in ts if num(S[t]['mould'], 0) < 0.4 * landed]
    if not below:
        return 0
    first = below[0]
    return ts[-1] - first

def contact(R):
    """Per second: walkers within one gun range of each squad (sum)."""
    out = {}
    for t, ds in R['near'].items():
        tot = 0
        hp = []
        for d in ds:
            g = d.get('g')
            if g:
                v = [int(x) for x in g.split(',')]
                if len(v) == 49:
                    tot += sum(v[r * 7 + c] for r in range(7) for c in range(7) if (r - 3) ** 2 + (c - 3) ** 2 <= 4)
            hp.append((num(d.get('n'), 0), num(d.get('hp'), 0)))
        out[t] = (tot, hp)
    return out

