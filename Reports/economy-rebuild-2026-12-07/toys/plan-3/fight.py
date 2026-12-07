"""One fight, closed form against a numeric check: the squad kills k walkers
a second while slime is in reach; the slime regrows at r_eff x N (its fed,
ripe walkers dividing once per cell cycle). N(t) = k/r + (N0 - k/r) e^{rt}."""
import math
def closed(N0, k, r):
    if k <= r*N0: return None
    t_end = math.log(k/(k - r*N0))/r
    kills = k*t_end
    t40 = math.log((k - 0.4*r*N0)/(k - r*N0))/r     # time to reach 0.4 N0
    return t_end, kills, 1 - N0/kills, t_end - t40
def numeric(N0, k, r, dt=0.01):
    N, t, kills, t40 = N0, 0.0, 0.0, None
    while N > 0 and t < 5000:
        d = min(k*dt, N); kills += d
        N += -d + r*N*dt; t += dt
        if t40 is None and N < 0.4*N0: t40 = t
    return t, kills, 1 - N0/kills, (t - t40) if t40 else None
N0 = 15500
print("N0 15,500 (planet 1 landing). k kills/s; r_eff per second")
for k in (60, 90, 120):
    for r, label in ((0.005, "0.5%/s: today's pace, kills stick"), (0.0035, "0.35%/s: cycle x fed share 0.7"), (0.0025, "0.25%/s")):
        c = closed(N0, k, r); n = numeric(N0, k, r) if c else None
        if c is None:
            print(f"k {k:3d} r {label:34s}: the slime outgrows the squad (k <= r N0 = {r*N0:.0f})")
        else:
            print(f"k {k:3d} r {label:34s}: win {c[0]:5.0f} s (num {n[0]:5.0f}), kills {c[1]/N0:4.2f} x landing, regrowth {c[2]:.2f} (num {n[2]:.2f}), tail from 40% {c[3]:4.0f} s")
# regrowth after a cut, cycle-limited then food-limited (logistic): time back to 90% of K
print()
for r in (0.005, 0.0035):
    for f in (0.25, 0.5, 0.9):
        # logistic N' = r N (1 - N/K): t = (1/r) ln( (0.9/(1-0.9)) / ((1-f)/f) )
        t = math.log((0.9/0.1)/((1-f)/f))/r
        print(f"logistic r {r}: cut {int(f*100)}% back to 90% in {t:4.0f} s")
