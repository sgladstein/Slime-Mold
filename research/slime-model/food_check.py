"""Does food or room/pace set the births? Per replay arm (0:01-4:00): regrowth,
size, births / kills-stick allowance, and the energy budget's waste at the carry
cap (income at 1.0 and 1.2 walkers a covered cell). Usage: food_check.py FILE..."""
import math, sys, os, data, sim
U = 2e-4 * 30; COST = 0.2
def check(path):
    a = data.load(path); T = a['T']; crys = a['crys']; spring = a['params']['spring']
    ts = sorted(t for t in T if 'N' in T[t] and 'born' in T[t] and t <= 240)
    t0, t1 = ts[0], ts[-1]
    land = T[1]['N']
    K = T[t1]['killed'] - T[t0]['killed']; B = T[t1]['born'] - T[t0]['born']
    net = (T[t1]['N'] - T[t0]['N'] + K) / K
    allow = sum(math.ceil(T[t]['N'] * 1.005 + 1) - T[t]['N'] for t in ts[:-1])
    births = B
    # energy budget
    cats = [t for t in ts if 'cat' in T[t]]
    gap = (cats[-1] - cats[0]) / max(len(cats) - 1, 1)
    inc = {s: sum(sim.income(dict(k=0, dread=0), T[t]['cat'], T[t]['charge'], crys, spring, 1.0, s) for t in cats) * gap for s in (1.0, 1.2)}
    up = sum(U * T[t]['N'] for t in ts[:-1])
    E = lambda t: T[t]['comp']['er'] + T[t]['comp']['eo']
    dE = E(t1) - E(t0)
    ebar = sum(E(t) / T[t]['N'] for t in ts) / len(ts)
    W = T[t1].get('withered', 0) - T[t0].get('withered', 0)
    used = dE + up + COST * B + ebar * (K + W)
    waste = {s: 1 - used / inc[s] for s in inc}
    s3 = T[180]['N'] / land if 180 in T else float('nan')
    ready = sum(T[t].get('ready', 0) for t in ts) / sum(T[t]['N'] for t in ts)
    return dict(t1=t1, net=net, s3=s3, s4=T[t1]['N'] / land, pace=births / allow, waste=waste, ready=ready, ebar=ebar)
for p in sys.argv[1:]:
    r = check(p)
    print(f"{os.path.basename(p).split('.')[0]:8} to {r['t1']}s regrowth {r['net']:.0%} size@3:00 {r['s3']:.2f} @end {r['s4']:.2f} | births/allowance {r['pace']:.0%} | waste {r['waste'][1.2]:.0%}-{r['waste'][1.0]:.0%} | ready share {r['ready']:.0%} mean energy {r['ebar']:.2f}")
