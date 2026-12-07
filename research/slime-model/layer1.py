"""Births given the slime's state: B = min(pace, K x h + gamma x s_free x R),
h = 1 - (1 - R/N)^m (the share of holes a kill leaves beside a ready walker).
Per 5 s window; R, N, K, s_free measured."""
import data, numpy as np, statistics as st
from scipy.optimize import least_squares
from rules import R as RULES
def rows(A, w=5):
    out = []
    for k, a in A.items():
        T = a['T']; rule = RULES[k]
        for t0 in range(2, 240 - w, w):
            t1 = t0 + w
            if t1 not in T or 'born' not in T[t1] or 'born' not in T[t0]: continue
            B = (T[t1]['born'] - T[t0]['born']) / w; K = (T[t1]['killed'] - T[t0]['killed']) / w
            N = st.mean(T[t]['N'] for t in range(t0, t1)); R = st.mean(T[t]['ready'] for t in range(t0, t1))
            out.append(dict(arm=k, B=B, K=K, N=N, R=R, s=(46744 - N) / 65536, rule=rule))
    return out
def pred(p, r):
    m, gamma = p
    rho = min(r['R'] / max(r['N'], 1), 1.0)
    h = 1 - (1 - rho) ** m
    B = r['K'] * h + gamma * r['s'] * r['R']
    if r['rule'].get('cycle'): B = min(B, r['N'] / r['rule']['cycle'])
    if r['rule']['pace']: B = min(B, 0.005 * r['N'] + 1)
    return B
def fit(rs):
    return least_squares(lambda p: [(pred(p, r) - r['B']) / max(r['N'] * 0.005, 5) for r in rs], [8, 0.05], bounds=([0, 0], [500, 5])).x
