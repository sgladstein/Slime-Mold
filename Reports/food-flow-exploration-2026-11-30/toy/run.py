import sys, json
import numpy as np
import toy
from toy import Sim, t_back, fmt

SC = 0.1  # the toy is scale-free; a tenth of planet 2's walkers
toy.MASK = int(131072 * SC)
N0 = int(24210 * SC)
SLOTS = int(72217 * SC)
U = toy.U0

MODES = {
    'T0 today, no pace (11-29 morning)': dict(mode='today', pace=None),
    'T1 today (ceiling + pace 0.5%)': dict(mode='today', pace=0.005),
    'F1 springs, eat as today': dict(mode='food'),
    'F2 springs, eat x4': dict(mode='food', eat=0.6),
    'F3 F2 + births cost 0.8': dict(mode='food', eat=0.6, birth_cost=0.8, child_e=0.1),
    'F4 F2 + half metabolism': dict(mode='food', eat=0.6, u=0.003),
    'F5 F2 + 60 s to mature': dict(mode='food', eat=0.6, mature=60.0),
    'F6 F2 + pace 0.5% kept': dict(mode='food', eat=0.6, pace=0.005),
    'F7 springs, eaters bind (phi 0.05)': dict(mode='food', phi=0.05),
    'F8 springs, eaters bind (phi 0.035)': dict(mode='food', phi=0.035),
    'T1b today, phi 0.035': dict(mode='today', pace=0.005, phi=0.035),
    'F9 F2 + half metabolism + births cost 0.8': dict(mode='food', eat=0.6, u=0.003, birth_cost=0.8, child_e=0.1),
    'F10 F2 + third metabolism': dict(mode='food', eat=0.6, u=0.002),
}
# Scott's speed limit (11-30 21:56Z): a birth cycle T (139 s doubles the
# slime at most every 139 s: 0.5% a second, today's pace), with and without
# an energy cap at birth energy; and a newborn's maturation T with the cap.
for T in (70, 139, 280):
    MODES[f'A{T} springs + bud once every {T} s + energy cap 1.0'] = dict(mode='food', eat=0.6, cycle=float(T), cap=1.0)
    MODES[f'B{T} springs + bud once every {T} s, no cap'] = dict(mode='food', eat=0.6, cycle=float(T))
    MODES[f'C{T} springs + newborn matures {T} s + energy cap 1.0'] = dict(mode='food', eat=0.6, mature=float(T), cap=1.0)
only = sys.argv[2].split(',') if len(sys.argv) > 2 else None
if only:
    MODES = {k: v for k, v in MODES.items() if k.split()[0] in only}

which = sys.argv[1] if len(sys.argv) > 1 else 'all'
res = {}


def mk(kw, K, n0=N0, e0=0.5, seed=1):
    return Sim(N0=n0, slots=SLOTS, K=K, e0=e0, seed=seed, **kw)


for name, kw in MODES.items():
    r = {}
    if which in ('all', 'all2', 'land'):
        # 1. Landing: 44% of the charge (K 1.76x), then at 2:00 it takes
        # crystals to 75% (K 3x, the slots).
        K1, K2 = 1.76 * N0, 3.0 * N0
        s = mk(kw, K1)
        def grow(sim):
            sim.K = K2
        c = s.run(900, events={120: grow})
        r['land'] = {f'{t//60}:{t%60:02d}': round(c[t - 1] / N0, 2) for t in (60, 120, 300, 600, 900)}
        r['land_90_K1'] = t_back(c, 0, 0.9 * K1)
        r['land_90_K2'] = t_back(c, 0, 0.9 * min(K2, SLOTS))
    if which in ('all', 'cut'):
        # 2. Cuts at a mid-game size: K = 50,118 (planet 2's two crystals).
        K = 50118 * SC
        r['cut'] = {}
        for frac in (0.25, 0.5, 0.75, 0.9):
            if kw['mode'] == 'today':
                s = mk(kw, K, n0=int(K), e0=1.0)  # banked at its ceiling
                s.run(60)
            else:
                s = mk(kw, K, n0=int(K), e0=0.5)
                s.run(400)
            pre = s.n()
            s.cull(frac)
            c = s.run(600)
            r['cut'][frac] = (t_back(c, 0, 0.5 * pre + 0.5 * pre * (1 - frac)), t_back(c, 0, 0.9 * pre), round(c[59] / pre, 2))
    if which in ('all', 'loss'):
        # 3. It loses crystals worth 30% of its food at K.
        K = 50118 * SC
        if kw['mode'] == 'today':
            s = mk(kw, K, n0=int(K), e0=1.0); s.run(60)
        else:
            s = mk(kw, K, n0=int(K), e0=0.5); s.run(400)
        pre = s.n()
        ek = s.e[s.alive]
        r['at K'] = {'n/K': round(pre / K, 2), 'mean energy': round(float(ek.mean()), 2), 'share >= 0.9': round(float((ek >= 0.9).mean()), 2)}
        s.K = 0.7 * K
        c = s.run(600)
        r['loss'] = {'-10%': t_back([-x for x in c], 0, -0.9 * pre), '-20%': t_back([-x for x in c], 0, -0.8 * pre),
                     'at 1:00': round(c[59] / pre, 2), 'at 3:00': round(c[179] / pre, 2), 'at 10:00': round(c[599] / pre, 2)}

    if which in ('all2', 'cutloss'):
        # 2 and 3 again from one warm-up, long enough (WARM s) for a slow
        # birth cycle to settle; each cut and the loss start from a copy.
        import copy, os
        K = 50118 * SC
        warm = float(os.environ.get('WARM', '1500'))
        if kw['mode'] == 'today':
            base = mk(kw, K, n0=int(K), e0=1.0); base.run(60)
        else:
            base = mk(kw, K, n0=int(K), e0=0.5); base.run(warm)
        pre = base.n()
        ek = base.e[base.alive]
        r['at K'] = {'n/K': round(pre / K, 2), 'mean energy': round(float(ek.mean()), 2), 'share >= 0.9': round(float((ek >= 0.9).mean()), 2)}
        r['cut'] = {}
        for frac in (0.25, 0.5, 0.75, 0.9):
            s = copy.deepcopy(base)
            s.cull(frac)
            c = s.run(600)
            r['cut'][frac] = (t_back(c, 0, 0.5 * pre + 0.5 * pre * (1 - frac)), t_back(c, 0, 0.9 * pre), round(c[59] / pre, 2))
        s = copy.deepcopy(base)
        s.K = 0.7 * K
        c = s.run(600)
        r['loss'] = {'at 1:00': round(c[59] / pre, 2), 'at 3:00': round(c[179] / pre, 2), 'at 10:00': round(c[599] / pre, 2), 'n/new K at 10:00': round(c[599] / (0.7 * K), 2)}
    res[name] = r
    print(name, json.dumps(r, default=str), flush=True)
