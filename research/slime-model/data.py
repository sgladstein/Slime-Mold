"""Per-second tables from the replay prints (Reports/slime-model-2026-12-07/raw/*.out.gz)."""
import collections, glob, gzip, os
RAW = os.environ.get('SLIME_RAW', os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'Reports', 'slime-model-2026-12-07', 'raw'))
SPRING = 1.4086684e-5
def load(path):
    T = collections.defaultdict(dict); crys = {}; params = {}
    op = gzip.open if path.endswith('.gz') else open
    for line in op(path, 'rt'):
        p = line.split()
        if not p: continue
        if p[0] == 'catch-params':
            params = {k: float(v) for k, v in (w.split('=') for w in p[1:])}
        elif p[0] == 'crystal':
            crys[int(p[1])] = dict(r=float(p[3].split('=')[1]), charge=float(p[4].split('=')[1]))
        elif p[0] == 'sec':
            t = int(p[1][2:]); d = T[t]
            d['N'] = int(p[2].split('=')[1]); d['killed'] = int(p[4].split('=')[1])
            d['charge'] = {}
            for q in p[7:]:
                i, c, _ = q.split(':'); d['charge'][int(i)] = float(c)
        elif p[0] == 'life':
            t = int(p[1][2:]); d = T[t]
            for w in p[2:]:
                k, v = w.split('='); d[k] = int(v)
        elif p[0] == 'catch':
            t = int(p[1][2:]); d = T[t]; d['cat'] = {}
            for q in p[2:]:
                i, cov, cells, on, ring, dr = q.split(':'); d['cat'][int(i)] = (int(cov), int(cells), int(on), int(ring), float(dr))
        elif p[0] == 'comp':
            t = int(p[1][2:]); d = T[t]
            d['comp'] = {k: float(v) for k, v in (w.split('=') for w in p[2:])}
        elif p[0] == 'energy':
            t = int(p[1][2:]); d = T[t]
            s = line.split('|'); 
            def parse(seg):
                return {k: float(v) for k, v in (w.split('=') for w in seg.split() if '=' in w)}
            d['e_reach'] = parse(s[0].split('reach')[1]); d['e_off'] = parse(s[1].split('off')[1])
    return dict(T=dict(T), crys=crys, params=params)
# The 20 catchment arms (round 1: carry 2 catchment and digest; round 2: carry 1, tight food,
# dread) and the 6 blind arms, all re-run with the comp print: same runs walker for walker.
ROUND1 = ['food', 'k3', 'k4', 'k4K', 'k6', 'p4', 'p6', 'p8', 'p12', 'p8s', 'p12s']
ROUND2 = ['stick', 'stick_b1', 'food_b1', 'c8b1', 'c10b1', 'c12b1', 'both', 'dread100', 'tight03', 'tight05']
BLIND = ['stick1pct', 'c6b1', 'p16', 'tight05b1', 'dread20', 'food075']
FOOD = ['fs075', 'fs05', 'fs03']  # births that need food, kills stick on (12-07 evening)
def arms(names):
    out = {}
    for k in names:
        f = os.path.join(RAW, k + '.out.gz')
        if os.path.exists(f): out[k] = load(f)
    return out
