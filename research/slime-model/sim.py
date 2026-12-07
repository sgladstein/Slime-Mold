"""Average model of the slime on a replay, one second a step.

State: N walkers, E stored energy. Per second (u = upkeep a walker a second):
  I    income: each held crystal pays its flow (x stack), capped by the rule
       (catchment: k u x walkers in reach; dread: D/(D+dread)); digest pays
       min(F, k u B) to walkers in reach.
  W    waste at the bank cap = I x w(ebar), w(e) = clip(w0 + w1 (e - 0.5), 0, 0.95) per carry
  B    births = min(pace, beta_c x s_free x N x g(ebar)), g(e) = clip((e - e0) / (bank - e0), 0, 1)
       pace (kills stick / ceiling_pace on) = 0.005 N + 1
  E'   = I - W - u N - 0.2 B - ebar K
  N'   = B - K - D
Mode A: kills K, other deaths D and income inputs (held crystals, reach) from the arm's own run.
Mode B: kills from the reference run, K = K_ref (N / N_ref)^alpha; held crystals and reach
from the reference run, reach scaled by N / N_ref.
"""
import math, numpy as np
U = 2e-4 * 30; UP = 2e-4; STEPS = 30
def income(rule, crys_t, charge, crys, spring, scale_reach=1.0, stack=1.2):
    I = 0.0
    for i, (cov, cells, on, ring, dr) in crys_t.items():
        F = spring * charge.get(i, 0.0)
        Bi = ring * min(1.0, (math.sqrt(max(cells, 1) / math.pi) / crys[i]['r']) ** 2) * scale_reach
        if rule.get('digest'):
            if Bi > 0: I += min(F, rule['k'] * UP * Bi)
            continue
        if cov <= 0: continue
        f = F
        if rule['k'] > 0: f = min(F, rule['k'] * UP * Bi)
        if rule['dread'] > 0: f *= rule['dread'] / (rule['dread'] + dr)
        I += stack * f
    return I * STEPS
def g(e, bank, e0):
    return min(max((e - e0) / (bank - e0), 0.0), 1.0)
def run(p, arm, ref=None, mode='A', t_end=240, alpha=0.5):
    """p: dict of parameters. arm/ref: loaded data dicts with 'rule'."""
    rule = arm['rule']; T = arm['T']; R = ref['T'] if ref else None
    bank = rule['bank']; c = 'c1' if bank == 1 else 'c2'
    spring = arm['params']['spring']
    t0 = 1; N = T[t0]['N']; E = p['e_start'] * N
    out = {t0: N}
    for t in range(t0, t_end):
        if t + 1 not in T and mode == 'A': break
        src = T if mode == 'A' else R
        if t not in src or 'cat' not in src[t]: continue
        scale = 1.0 if mode == 'A' else N / max(R[t]['N'], 1)
        I = income(rule, src[t]['cat'], src[t]['charge'], arm['crys'], spring, scale)
        if mode == 'A':
            K = T[t + 1]['killed'] - T[t]['killed']
            D = (T[t + 1].get('starved', 0) + T[t + 1].get('withered', 0)) - (T[t].get('starved', 0) + T[t].get('withered', 0))
        else:
            if t + 1 not in R: break
            K = (R[t + 1]['killed'] - R[t]['killed']) * (N / max(R[t]['N'], 1)) ** alpha
            D = 0.0
        eb = E / max(N, 1)
        w = min(max(p['w0_' + c] + p['w1_' + c] * (eb - 0.5), 0.0), 0.95)
        s = (46744 - N) / 65536
        B = p['beta_' + c] * s * N * g(eb, bank, p['e0'])
        if rule.get('cycle'): B = min(B, N / rule['cycle'])
        if rule['pace']: B = min(B, rule.get('pace_rate', 0.005) * N + 1)
        E += I * (1 - w) - U * N - 0.2 * B - eb * min(K, N)
        E = max(E, 0.0)
        N = max(N + B - K - D, 1.0)
        out[t + 1] = N
    return out
