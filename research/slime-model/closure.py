"""Births closure: B = min(pace, eta_c x (I - u N), b_c x s_free x N), c = carry (1 or 2)."""
import numpy as np
from scipy.optimize import least_squares
U = 2e-4 * 30
def births(p, N, I, s, rule):
    eta = p[0] if rule['bank'] == 1 else p[1]
    bm = p[2] if rule['bank'] == 1 else p[3]
    B = min(eta * max(I - U * N, 0.0), bm * s * N)
    if rule['pace']:
        B = min(B, 0.005 * N + 1)
    return B
def fit(W, x0=(0.3, 0.4, 0.02, 0.02)):
    def res(p):
        return [(births(p, w['N'], w['I'], w['s'], w['rule']) - w['Bnet']) / max(w['N'] * 0.01, 1) for w in W]
    return least_squares(res, list(x0), bounds=([0, 0, 0, 0], [10, 10, 1, 1])).x
