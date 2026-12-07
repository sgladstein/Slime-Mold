# Toy compartment model: today's one-pot slime vs the network slime under one squad script.
# Regions: hub + 4 crystal pads. Units: thousands of walkers; food in births' worth.
import json
u = 0.006            # burn a walker a second (today's 0.0002 x 30 steps)
Y = 0.15             # a pad's yield a second -> steady 4*Y/u = 100k
dt = 0.5
T = 420
fights = [(40, 100, 1), (120, 180, 2), (200, 260, 3), (280, 340, 4)]  # squad clears pad i
K = 1.2              # thousands of walkers the squad kills a second while it fights
def squad_at(t):
    for a, b, i in fights:
        if a <= t < b: return i
    return 0
def cleared_at(i):
    return [b for a, b, j in fights if j == i][0]

def one_pot():
    n = [40.0, 15.0, 15.0, 15.0, 15.0]   # hub, pads
    E = 2.0 * sum(n)                      # carry of 2 births each, pooled
    out = []
    for s in range(int(T / dt)):
        t = s * dt
        at = squad_at(t)
        N = sum(n)
        inc = sum(Y for i in range(1, 5) if n[i] > 0.05)        # income per crystal, any drinkers
        E += (inc - u * N) * dt
        if at: n[at] = max(0.0, n[at] - K * dt)                 # kills (food destroyed with them)
        if at: E = max(0.0, E - 0.0)                            # kills take their own food (counted via N)
        spare = E - 1.0 * N
        births = max(0.0, min(0.02 * N, spare / 1.0)) * dt      # doubling at most every ~50 s, paid from the pot
        room = [i for i in range(5) if i != at]
        tot = sum(n[i] for i in room) or 1.0
        for i in room: n[i] += births * n[i] / tot if tot > 0 else 0
        E -= births * 0.2                                        # birth cost
        if E < 0:                                                # starve evenly
            loss = -E / max(N, 1e-6); E = 0
            n = [x * (1 - min(1, loss)) for x in n]
        out.append(round(sum(n), 2))
    return out

def network():
    n = [40.0, 15.0, 15.0, 15.0, 15.0]
    S = [x * 0.15 for x in n]             # sap: 25 s of burn each
    G0 = 0.02                             # tube conductance hub<->pad (per second)
    G = [0, G0, G0, G0, G0]
    back = {}                             # pad -> time a fed front reaches it again
    out = []
    for s in range(int(T / dt)):
        t = s * dt
        at = squad_at(t)
        for i in range(1, 5):
            if t == cleared_at(i): back[i] = t + 40.0   # dread 20 s + front walk 20 s
        # drink: income per drinker
        for i in range(1, 5):
            S[i] += min(Y, 0.02 * n[i]) * dt
        # flow along tubes, by sap per walker difference
        for i in range(1, 5):
            cH = S[0] / max(n[0], 1e-3); ci = S[i] / max(n[i], 1e-3)
            f = G[i] * (ci - cH) * min(n[0], n[i]) * dt
            S[i] -= f; S[0] += f
        # burn
        for r in range(5): S[r] -= u * n[r] * dt
        # squad: kills and the cut
        if at:
            n[at] = max(0.0, n[at] - K * dt); S[at] = min(S[at], 0.15 * n[at])
            G[at] = 0.0
        for i in range(1, 5):
            if not at == i and i in back and t >= back[i]:
                if n[i] < 0.5 and n[0] > 1: n[i] += 0.5; S[0] -= 0.5 * 0.15   # a front arrives
                G[i] = min(G0, G[i] + G0 / 60.0 * dt)                          # tube regrows over ~60 s
        # bud and starve
        for r in range(5):
            if r == at: continue
            c = S[r] / max(n[r], 1e-3)
            if c > 0.15:                                   # spare above the store: bud (cost 1)
                b = min(0.02 * n[r] * dt, (S[r] - 0.15 * n[r]) / 1.0)
                n[r] += b; S[r] -= b * 1.0
            if S[r] < 0:
                dead = min(n[r], -S[r] / 0.15); n[r] -= dead; S[r] = 0
        out.append(round(sum(n), 2))
    return out

a, b = one_pot(), network()
rows = []
for s in range(0, int(T / dt), 20):
    rows.append({"t": s * dt, "model": "Today: one pot", "k": a[s]})
    rows.append({"t": s * dt, "model": "Network", "k": b[s]})
print(json.dumps(rows))
for s in range(0, int(T/dt), 40): print(s*dt, a[s], b[s])
