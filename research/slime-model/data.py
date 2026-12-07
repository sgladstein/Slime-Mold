"""Per-second tables from the catchment replay prints (round1/round2 txt in the report's raw/)."""
import collections, glob, os
RAW = '/home/claude/Slime-Mold/Reports/economy-rebuild-2026-12-07/catchment/raw'
SPRING = 1.4086684e-5
def load(path):
    T = collections.defaultdict(dict); crys = {}; params = {}
    for line in open(path):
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
FULL = {1: '/home/claude/work/catch/rep', 2: '/home/claude/work/catch/rep2', 3: '/home/claude/work/model/rep3'}
def arms(rnd, full=True):
    out = {}
    if full:
        for f in sorted(glob.glob(f'{FULL[rnd]}/*.out')):
            out[os.path.basename(f)[:-4]] = load(f)
    else:
        for f in sorted(glob.glob(f'{RAW}/round{rnd}-*.txt')):
            out[os.path.basename(f)[7:-4]] = load(f)
    return out
