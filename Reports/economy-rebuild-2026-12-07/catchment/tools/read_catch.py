#!/usr/bin/env python3
"""Per-crystal fights on a replay's catch lines (12-07 catchment check).
catch t=T i:cov:cells:on:ring:dread ...   (on = walkers within r, ring = within 2r)
A fight at crystal i: seconds with dread >= ONSET (kills round it), gaps <= 5 s merged.
For each: before (mean of 10 s before), the low during the fight and up to 20 s after,
and when cover / on / ring are back to 90% of before."""
import sys, collections
ONSET = float(sys.argv[2]) if len(sys.argv) > 2 else 57.0
rows = collections.defaultdict(dict)
secs = {}
for line in open(sys.argv[1]):
    if line.startswith('sec t='):
        f = dict(kv.split('=', 1) for kv in line.split()[1:6])
        secs[int(f['t'])] = int(f['mould'])
    if not line.startswith('catch t='):
        continue
    parts = line.split()
    t = int(parts[1][2:])
    for p in parts[2:]:
        i, cov, cells, on, ring, dr = p.split(':')
        rows[int(i)][t] = (int(cov), int(cells), int(on), int(ring), float(dr))
T = max(max(r) for r in rows.values())
print(f"onset {ONSET}; game to {T} s")
print(f"{'cr':>2} {'fight':>11} {'cov before':>10} {'low':>5} {'%':>4} {'back':>5} | {'on before':>9} {'low':>5} {'%':>4} {'back':>5} | {'ring before':>11} {'low':>5} {'%':>4} {'back':>5}")
allpairs = []
for i in sorted(rows):
    r = rows[i]
    hot = [t for t in sorted(r) if r[t][4] >= ONSET]
    eps = []
    for t in hot:
        if eps and t - eps[-1][1] <= 5:
            eps[-1][1] = t
        else:
            eps.append([t, t])
    for a, b in eps:
        if b - a < 3:
            continue
        pre = [r[t] for t in range(a - 10, a) if t in r]
        if not pre:
            continue
        out = []
        for k in (0, 2, 3):
            before = sum(x[k] for x in pre) / len(pre)
            span = [t for t in range(a, min(b + 20, T) + 1) if t in r]
            lo_t = min(span, key=lambda t: r[t][k])
            lo = r[lo_t][k]
            back = next((t - lo_t for t in range(lo_t, T + 1) if t in r and r[t][k] >= 0.9 * before), None)
            out.append((before, lo, lo / before if before else 0, back))
        allpairs.append((i, a, b, out))
        def f(o):
            return f"{o[0]:>10.0f} {o[1]:>5} {100*o[2]:>3.0f}% {('%ds' % o[3]) if o[3] is not None else 'never':>5}"
        print(f"{i:>2} {a:>4}-{b:<5}s {f(out[0])} | {f(out[1]).strip():>27} | {f(out[2]).strip():>29}")
# Summary over fights with a real body before (ring >= 200)
big = [p for p in allpairs if p[3][2][0] >= 200]
if big:
    import statistics as st
    for k, name in ((0, 'cover'), (1, 'on'), (2, 'ring')):
        lows = [p[3][k][2] for p in big]
        print(f"{name}: median low {100*st.median(lows):.0f}% of before over {len(big)} fights; below 50% in {sum(l < 0.5 for l in lows)}")
