#!/usr/bin/env python3
"""Replay arms: slime/landing at 1-4 min, regrowth per minute, births a second, ready walkers,
births per ready walker a second (low = room-limited)."""
import sys
LAND = 15581
for path in sys.argv[1:]:
    S = {}; L = {}
    for line in open(path):
        if line.startswith('sec t='):
            d = dict(w.split('=', 1) for w in line.split()[1:6] if '=' in w)
            S[int(d['t'])] = (int(d['mould']), int(d['killed']))
        elif line.startswith('life t='):
            d = dict(w.split('=', 1) for w in line.split()[1:])
            L[int(d['t'])] = {k: int(v) for k, v in d.items()}
    name = path.split('/')[-1].replace('.out', '')
    m = ' '.join(f"{S[t][0]/LAND:.2f}" if t in S else '-' for t in (60, 120, 180, 240))
    reg = []
    for a, b in ((1, 60), (60, 120), (120, 180), (180, 240)):
        if a in S and b in S:
            dk = S[b][1] - S[a][1]; dm = S[b][0] - S[a][0]
            reg.append(f"{(dm + dk) / dk:.2f}" if dk else '-')
        else:
            reg.append('-')
    r24 = '-'
    if 120 in S and 240 in S:
        dk = S[240][1] - S[120][1]; r24 = f"{(S[240][0] - S[120][0] + dk) / dk:.2f}"
    life = ''
    if L:
        parts = []
        for a, b in ((1, 60), (60, 120), (120, 180), (180, 240)):
            if a in L and b in L:
                born = (L[b]['born'] - L[a]['born']) / (b - a)
                rd = sum(L[t]['ready'] for t in range(a, b) if t in L) / max(1, sum(1 for t in range(a, b) if t in L))
                parts.append(f"{born:.0f}/s rdy {rd:.0f} ({born / rd if rd else 0:.3f})")
        life = ' | ' + '; '.join(parts)
    print(f"{name:10} m={m} regrow/min={' '.join(reg)} 2-4={r24}{life}")
