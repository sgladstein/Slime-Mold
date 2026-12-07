import data, sim, numpy as np, sys
from scipy.optimize import least_squares
from rules import R as RULES
KEYS = ['e_start', 'w0_c1', 'w1_c1', 'w0_c2', 'w1_c2', 'beta_c1', 'beta_c2', 'e0']
X0 = [0.5, 0.6, 0.3, 0.5, 0.3, 0.3, 0.3, 0.6]
LO = [0.2, 0.0, -2, 0.0, -2, 0.0, 0.0, 0.0]
HI = [1.5, 0.95, 3, 0.95, 3, 5.0, 5.0, 0.99]
FAM = {'stick': 'pace', 'stick_b1': 'pace', 'p8s': 'pace', 'p12s': 'pace',
       'food': 'food', 'food_b1': 'food', 'dread100': 'food',
       'tight03': 'tight', 'tight05': 'tight',
       'p4': 'pay', 'p6': 'pay', 'p8': 'pay', 'p12': 'pay', 'c8b1': 'pay', 'c10b1': 'pay', 'c12b1': 'pay',
       'k3': 'digest', 'k4': 'digest', 'k4K': 'digest', 'k6': 'digest', 'both': 'cycle'}
def load_all(src='old'):
    A = {}
    if src == 'old':
        for rnd in (1, 2):
            for k, a in data.arms(rnd).items():
                a['rule'] = RULES[k]; A[k] = a
    else:
        for k, a in data.arms(3).items():
            a['rule'] = RULES[k]; A[k] = a
    return A
def err(P, A, names, mode='A', ref=None):
    p = dict(zip(KEYS, P)); r = []
    for k in names:
        a = A[k]; T = a['T']
        out = sim.run(p, a, ref=ref, mode=mode)
        for t in range(10, 241, 10):
            if t in out and t in T and 'N' in T[t]:
                r.append((out[t] - T[t]['N']) / T[1]['N'])
    return r
def fit(A, names):
    return least_squares(lambda P: err(P, A, names), X0, bounds=(LO, HI), diff_step=1e-3).x
def score(P, A, k, mode='A', ref=None):
    p = dict(zip(KEYS, P)); a = A[k]; T = a['T']; out = sim.run(p, a, ref=ref, mode=mode)
    land = T[1]['N']; res = {}
    for t in (60, 120, 180, 240):
        if t in out and t in T: res[t] = (T[t]['N'] / land, out[t] / land)
    # 4 min regrowth: births / kills, births = dN + kills (- other deaths ignored)
    tl = max(t for t in res) if res else None
    return res
