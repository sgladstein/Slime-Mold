#!/usr/bin/env python3
"""Today's crystal income vs a catchment rule, on a replay's sec + catch lines.
In spring units (flow F_i = charge_i): today a walker on crystal i takes
min(eat, F_i / cov_i), eat = rich / 0.2 (rich = richest crystal's full charge a cell),
so income_i = on_i * min(eat, F_i / cov_i). Catchment: min(F_i, e * ring_i), with e
set so that at T0 the whole slime just drinks SAT of all the flow."""
import sys, collections
path = sys.argv[1]; T0 = int(sys.argv[2]) if len(sys.argv) > 2 else 50
SAT = float(sys.argv[3]) if len(sys.argv) > 3 else 0.95
full = {}; cells0 = {}; charge = collections.defaultdict(dict); cat = collections.defaultdict(dict); mould = {}
for line in open(path):
    p = line.split()
    if line.startswith('crystal '):
        i = int(p[1]); full[i] = float(p[4].split('=')[1])
    elif line.startswith('sec t='):
        t = int(p[1][2:]); mould[t] = int(p[2].split('=')[1])
        for q in p[7:]:
            i, c, _ = q.split(':'); charge[t][int(i)] = float(c)
    elif line.startswith('catch t='):
        t = int(p[1][2:])
        for q in p[2:]:
            i, cov, cells, on, ring, dr = q.split(':'); cat[t][int(i)] = (int(cov), int(cells), int(on), int(ring))
            cells0.setdefault(int(i), int(cells))
rich = max(full[i] / cells0[i] for i in full)
eat = rich / 0.2
def today(t):
    return sum(c[2] * min(eat, charge[t][i] / c[0]) if c[0] else 0.0 for i, c in cat[t].items())
def catch(t, e):
    return sum(min(charge[t][i], e * c[3]) for i, c in cat[t].items())
# e so that catch(T0) = SAT * sum of the flow held (crystals with ring > 0)
held0 = sum(charge[T0][i] for i, c in cat[T0].items() if c[3] > 0)
lo, hi = 1e-3, 1e6
for _ in range(100):
    m = (lo * hi) ** 0.5
    if catch(T0, m) < SAT * held0: lo = m
    else: hi = m
e = hi
print(f"rich {rich:.0f}/cell, eat {eat:.0f} a walker; catchment e {e:.1f} a walker in reach (eat/e = {eat/e:.1f}); T0 {T0} s, saturated {SAT}")
print(f"{'t':>4} {'slime':>6} {'held flow':>10} {'today':>9} {'catch':>9} {'catch/today':>11} {'ring sum':>8} {'ring/slime':>10}")
for t in sorted(cat):
    if t % 10: continue
    heldf = sum(charge[t][i] for i, c in cat[t].items() if c[0] > 0)
    a = today(t); b = catch(t, e); rs = sum(c[3] for c in cat[t].values())
    print(f"{t:>4} {mould[t]:>6} {heldf:>10.0f} {a:>9.0f} {b:>9.0f} {b/a if a else 0:>11.2f} {rs:>8} {rs/mould[t]:>10.2f}")
