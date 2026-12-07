"""Checks of the plan's closed-form formulas against small numeric models.
No game code; all numbers are the plan's proposed defaults."""
import math, random

# ---------- (a) chemostat crystal: stock R in [0,1] ----------
def chemostat(rho, b, m, pump=0.0, T=600, dt=0.01):
    R = 1.0
    for _ in range(int(T/dt)):
        R += dt*(rho*(1-R) - R*(b*m + pump))
    return R
rho, b = 1/40, 0.0001   # refill time 40 s; each walker draws 0.01%/s of the stock
for m, pump in [(0,0),(50,0),(250,0),(1000,0),(4000,0),(0,0.0167),(1000,0.0167)]:
    R = chemostat(rho, b, m, pump)
    Rf = rho/(rho + b*m + pump)
    slime = b*m*R/rho      # slime intake as a share of the crystal's most flow F = rho*Rmax
    pumpshare = pump*R/rho
    print(f"chemostat m={m:5d} pump={pump:.4f}: R*={R:.3f} formula {Rf:.3f}; slime gets {slime:.2f} F, pump {pumpshare:.2f} F")

# ---------- (b) cut-off piece: reserves then self-digestion ----------
def cut_piece(N0=2000, u=0.02, y=0.5, cw=1.0, e0=None, T=180, dt=0.05, seed=1):
    rnd = random.Random(seed)
    # walkers start with energies spread as in a fed body with no bank
    es = [rnd.uniform(0.2, 1.0) if e0 is None else e0 for _ in range(N0)]
    out = {}
    t = 0.0
    spill = 0.0
    while t < T:
        # spill from digested walkers is shared equally by the living in the piece
        n = len(es)
        if n == 0: break
        share = spill/n; spill = 0.0
        new = []
        for e in es:
            e = min(e + share - u*dt, 1.0)
            if e <= 0 and rnd.random() < 0.3:   # starves within about 1 s at zero
                spill += y*cw
                continue
            new.append(max(e, 0.0))
        es = new
        t += dt
        for mark in (10, 20, 30, 45, 60, 90, 120):
            if abs(t-mark) < dt/2: out[mark] = len(es)/N0
    return out
for u in (0.006, 0.02, 0.03):
    print(f"cut piece u={u}: share left", {k: round(v,2) for k,v in cut_piece(u=u).items()},
          f"  self-digestion half-life ln2*y*cw/u = {math.log(2)*0.5*1.0/u:.0f} s after reserves ({0.6/u:.0f} s mean)")

# ---------- (c) Fisher front speed c = 2 sqrt(r D) ----------
import numpy as np
def fisher(r=math.log(2)/140, D=16.0, L=1500, T=1200, dx=1.0):
    dt = 0.2*dx*dx/D
    n = np.zeros(L); n[:40] = 1.0
    pos = []
    t = 0.0; step = 0
    while t < T:
        lap = np.empty(L)
        lap[1:-1] = n[:-2] - 2*n[1:-1] + n[2:]
        lap[0] = n[1]-n[0]; lap[-1] = n[-2]-n[-1]
        n = n + dt*(D*lap/dx/dx + r*n*(1-n))
        t += dt; step += 1
        if step % 200 == 0:
            idx = np.nonzero(n > 0.5)[0]
            pos.append((t, idx.max() if len(idx) else 0))
    (t1, f1) = pos[len(pos)//2]; (t2, f2) = pos[-1]
    return (f2-f1)/(t2-t1)
r = math.log(2)/140
for D in (4.0, 16.0, 64.0):
    print(f"Fisher front D={D}: numeric {fisher(D=D):.3f} cells/s, formula 2*sqrt(rD) = {2*math.sqrt(r*D):.3f} cells/s")
