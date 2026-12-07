import data, re
pred = {}
for line in open('blind_predictions.txt'):
    if line.startswith('#'): continue
    k, rest = line.split(':', 1); a, b = rest.split('|')
    pred[k] = ([float(x) for x in a.split()], [float(x) for x in b.split()])
rows = []
for k, (ps, pr) in pred.items():
    A = data.arms([k])
    if k not in A: continue
    T = A[k]['T']
    if 240 not in T or 'N' not in T.get(240, {}): print(k, 'not finished'); continue
    land = T[1]['N']
    sz = [T[t]['N'] / land for t in (60, 120, 180, 240)]
    reg = []
    for a, b in ((60, 120), (120, 180), (180, 240)):
        K = T[b]['killed'] - T[a]['killed']; reg.append((T[b]['N'] - T[a]['N'] + K) / K)
    print(f"{k:9} size  actual {' '.join(f'{x:.2f}' for x in sz)}  pred {' '.join(f'{x:.2f}' for x in ps)}")
    print(f"{'':9} regrow actual {' '.join(f'{x:.2f}' for x in reg)}  pred {' '.join(f'{x:.2f}' for x in pr)}")
    rows.append((k, sz, ps, reg, pr))
import numpy as np
if rows:
    e_sz = np.array([abs(a - b) for _, s, p, _, _ in rows for a, b in zip(s, p)])
    e_rg = np.array([abs(a - b) for _, _, _, r, q in rows for a, b in zip(r, q)])
    pf = np.mean([(a <= 0.6) == (b <= 0.6) for _, _, _, r, q in rows for a, b in zip(r, q)])
    print(f"size MAE {e_sz.mean():.2f}; regrowth MAE {e_rg.mean():.2f}, within 0.15 {np.mean(e_rg <= 0.15):.2f}, within 0.25 {np.mean(e_rg <= 0.25):.2f}; pass/fail on 60% {pf:.2f} ({len(rows)} arms)")
