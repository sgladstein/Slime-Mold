"""Predict replay arms before they run (2026-12-07 ~21:05Z, Scott 20:54Z "test it out":
births that need food = less crystal food (spring_auto) with kills stick kept on).
Mode B as the blind test: kills and crystals held from the kills-stick run, kills
scaled by (N / N_ref)^0.7; parameters P_all.npy (fit on the 20 catchment arms)."""
import copy, sys, numpy as np, data, sim, fit
ARMS = {  # name: (spring_auto, carry); all kills stick on (main's pace cap 0.5%/s)
    'stick': (1.5, 2), 'fs075': (0.75, 2), 'fs05': (0.5, 2), 'fs03': (0.3, 2),
}
P = dict(zip(fit.KEYS, np.load('P_all.npy')))
ref = data.arms(['stick'])['stick']
for name, (K, bank) in ARMS.items():
    a = copy.deepcopy(ref)
    a['rule'] = dict(pace=True, bank=bank, k=0, scale=K / 1.5, dread=0, cycle=0)
    a['params']['spring'] = ref['params']['spring'] * K / 1.5
    out = sim.run(P, a, ref=ref, mode='B', alpha=0.7)
    T = ref['T']; land = T[1]['N']
    sz = [out[t] / land for t in (60, 120, 180, 240)]
    reg = []
    def kills(a, b):
        return sum((T[t + 1]['killed'] - T[t]['killed']) * (out[t] / T[t]['N']) ** 0.7 for t in range(a, b))
    for a0, b0 in ((60, 120), (120, 180), (180, 240)):
        k = kills(a0, b0); reg.append((out[b0] - out[a0] + k) / k)
    k4 = kills(1, 240); r4 = (out[240] - out[1] + k4) / k4
    print(f"{name}: {' '.join(f'{x:.2f}' for x in sz)} | {' '.join(f'{x:.2f}' for x in reg)} | 4min {r4:.2f}")
