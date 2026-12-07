"""Patch toy: one planet's slime as crystals joined in a chain, against a
scripted squad. Compares 'today' (springs, carry 2, upkeep 0.006/s, births
capped at 0.5% of the living a second with kills stick) with 'organism'
(chemostat crystals, no carry, upkeep 0.02/s, a 140 s cell cycle, a
quorum to divide, self-digestion when starving, pumps that share the stock).
A stylized sketch: no space inside a crystal, no walker motion. It checks
the plan's formulas and the direction of each change, not game numbers."""
import math, random, sys

def make_planet(seed, n=10):
    rnd = random.Random(seed)
    cells = [rnd.randint(150, 600) for _ in range(n)]
    return cells

class Slime:
    def __init__(self, mode, cells, landing=15000, land_on=(0, 1, 2), roof=3.0, opts=None):
        o = dict(u_today=0.006, eat=0.15, carry=2.0, pace=0.005,
                 u=0.02, tau=140.0, rho=1/40, mh_frac=0.25, quorum=0.10, yield_=0.5,
                 mu=0.005, pump=0.0167, cost=0.2)
        o.update(opts or {})
        self.o, self.mode, self.cells = o, mode, cells
        n = len(cells)
        tot = sum(cells)
        # K per crystal in proportion to its cells; the whole planet feeds roof x landing
        self.K = [roof*landing*c/tot for c in cells]
        land_K = sum(self.K[i] for i in land_on)
        self.N = [0.0]*n
        for i in land_on: self.N[i] = landing*self.K[i]/land_K
        self.E = [0.6]*n          # mean energy a walker
        self.R = [1.0]*n          # crystal stock (organism)
        self.pump = [0.0]*n
        self.landing = landing
        if mode == 'today':
            self.u = o['u_today']
            self.F = [k*self.u for k in self.K]          # spring flow a second
        else:
            self.u = o['u']
            # at full cover (m = cells) the slime drinks mf of the most flow
            self.mh = [o['mh_frac']*c for c in cells]
            self.b = [o['rho']/mh for mh in self.mh]
            full = [c/(c+mh) for c, mh in zip(cells, self.mh)]
            self.F = [k*self.u/f for k, f in zip(self.K, full)]
        self.born = 0.0; self.allow = 0.0; self.tick = 0.0

    def total(self): return sum(self.N)

    def step(self, dt, kills, squad_at):
        o, n = self.o, len(self.N)
        # kills (walkers and the food they carry are gone)
        for i, k in kills.items():
            self.N[i] = max(self.N[i] - k*dt, 0.0)
        # migration down the fill gradient along the chain (walkers carry food)
        fill = [self.N[i]/self.K[i] for i in range(n)]
        dN = [0.0]*n; dP = [0.0]*n
        for i in range(n):
            for j in (i-1, i+1):
                if 0 <= j < n and fill[i] > fill[j] and self.N[i] > 1:
                    f = o['mu']*(fill[i]-fill[j])*min(self.K[i], self.K[j])*dt
                    f = min(f, 0.25*self.N[i])
                    dN[i] -= f; dN[j] += f
                    dP[i] -= f*self.E[i]; dP[j] += f*self.E[i]
        P = [self.N[i]*self.E[i] + dP[i] for i in range(n)]
        self.N = [max(self.N[i] + dN[i], 0.0) for i in range(n)]
        # second boundary: kills-stick allowance (today)
        self.tick += dt
        if self.mode == 'today' and self.tick >= 1.0 - 1e-9:
            self.tick = 0.0
            self.allow = o['pace']*self.total()
        total_births = 0.0
        ready = [0.0]*n; want = [0.0]*n
        for i in range(n):
            N = self.N[i]
            if N < 1e-6:
                P[i] = 0.0; continue
            m = min(N, 1.0*self.cells[i])          # drinkers: one a crystal cell
            if squad_at == i: m *= 0.3              # soldiers stand on it
            if self.mode == 'today':
                inc = min(self.F[i], o['eat']*m)
                cap = o['carry']
            else:
                b = self.b[i]
                self.R[i] += dt*(o['rho']*(1-self.R[i]) - self.R[i]*(b*m + max(self.pump[i], 0.0)))
                self.R[i] = min(max(self.R[i], 0.0), 1.0)
                inc = self.F[i]*b*m*self.R[i]/o['rho']
                cap = 1.0
            P[i] += (inc - self.u*N)*dt
            P[i] = min(P[i], cap*N)
            E = P[i]/N
            # who can bud: crude spread of energies round the mean
            rdy = N*min(max((E-0.5)/0.5, 0.0), 1.0)
            if self.mode == 'organism':
                d = N/self.cells[i]
                q = d*d/(d*d + o['quorum']**2)
                want[i] = rdy*q*math.log(2)/o['tau']*dt
            else:
                want[i] = rdy   # anyone ready may bud; the allowance shares it out
            ready[i] = rdy
        if self.mode == 'today':
            tw = sum(want)
            give = min(self.allow, tw*dt*0.2)   # ready walkers bud within ~5 s
            for i in range(n):
                if tw > 0:
                    b_ = give*want[i]/tw
                    # births also need food: each costs cost + a child's 0.4
                    b_ = min(b_, max(P[i], 0)/(o['cost']+0.4))
                    self.N[i] += b_; P[i] -= o['cost']*b_; total_births += b_
            self.allow -= give
        else:
            for i in range(n):
                b_ = min(want[i], max(P[i], 0)/(o['cost']+0.4))
                self.N[i] += b_; P[i] -= o['cost']*b_; total_births += b_
        # starving: today, walkers at zero die; organism, they digest themselves
        for i in range(n):
            N = self.N[i]
            if N < 1e-6: self.E[i] = 0.0; continue
            if P[i] < 0.05*N:
                if self.mode == 'today':
                    d = (0.05*N - P[i])/0.05 if P[i] < 0 else 0.0
                    d = min(d, N); self.N[i] -= d
                else:
                    d = (0.05*N - P[i])/(o['yield_'] + 0.05)
                    d = min(d, N); self.N[i] -= d; P[i] += o['yield_']*d
            self.E[i] = max(P[i], 0)/max(self.N[i], 1e-9)
            if self.N[i] < 0.5: self.N[i] = 0.0
        self.born += total_births
        return total_births

def play(mode, seed, squad=True, cut=None, T=1500, dt=0.1, opts=None, kmax=90.0, hop=12.0, pumps=True, per_pump=20.0):
    cells = make_planet(seed)
    s = Slime(mode, cells, opts=opts)
    land = s.total()
    at, travel = 5, 0.0
    t, killed = 0.0, 0.0
    hist = []
    first40 = None
    while t < T:
        kills = {}
        if squad and travel <= 0 and s.N[at] >= 1:
            k = (kmax + per_pump*sum(1 for x in s.pump if x > 0 or (mode=='today' and x < 0)))*s.N[at]/(s.N[at] + 200.0)
            kills[at] = min(k, s.N[at]/dt)
            killed += kills[at]*dt
        elif squad and travel <= 0:
            # cleared: build a pump, go to the most slime
            if pumps: s.pump[at] = s.o['pump'] if mode == 'organism' else -1.0
            tgt = max(range(len(cells)), key=lambda i: s.N[i])
            travel = hop*abs(tgt-at) if s.N[tgt] >= 1 else 0
            at = tgt
        else:
            travel -= dt
        if cut is not None and abs(t-cut[0]) < dt/2:
            s.N = [x*(1-cut[1]) for x in s.N]
        s.step(dt, kills, at if squad and travel <= 0 else -1)
        t += dt
        tot = s.total()
        hist.append((t, tot, killed))
        if squad and first40 is None and tot < 0.4*land: first40 = t
        if squad and tot < 1: break
    return s, land, hist, killed, first40, t

def metrics(land, hist, killed, first40, tend):
    # regrowth share: (kills - net shrink)/kills
    net = land - hist[-1][1]
    regrow = (killed - net)/killed if killed > 0 else float('nan')
    # treadmill: 30 s windows stepping 5 s, kills >= 10% landing, shrink < 2% landing
    byt = {round(h[0], 1): h for h in hist}
    wins, tread = 0, 0
    t = 30.0
    while t <= hist[-1][0]:
        a = byt.get(round(t-30, 1)); b = byt.get(round(t, 1))
        if a and b:
            wins += 1
            if b[2]-a[2] >= 0.1*land and (a[1]-b[1]) < 0.02*land: tread += 1
        t += 5.0
    tail = (tend - first40) if first40 is not None and hist[-1][1] < 1 else None
    return regrow, (tread/wins if wins else 0), tail

ARMS = [('today', {}, True), ('organism', {}, True), ('organism', {'quorum': 0.0001}, True),
        ('organism', {}, False), ('organism', {'tau': 280.0}, True), ('organism', {'quorum': 0.25}, True)]
if __name__ == '__main__':
    out = []
    for mode, opts, pumps in ARMS:
        print('ARM', mode, opts, 'pumps share stock' if pumps and mode=='organism' else '')
        # left alone
        rows = []
        for seed in range(1, 7):
            s, land, hist, *_ = play(mode, seed, squad=False, T=600, opts=opts)
            pick = {60: None, 120: None, 300: None, 600: None}
            for (t, tot, _) in hist:
                for mk in pick:
                    if pick[mk] is None and t >= mk - 0.05: pick[mk] = tot/land
            rows.append(pick)
        med = {k: sorted(r[k] for r in rows)[len(rows)//2] for k in (60, 120, 300, 600)}
        print(f"{mode:9s} alone, size / landing at 1,2,5,10 min (median of 6):", {k: round(v, 2) for k, v in med.items()})
        # cuts at 5:00, time to 90% of the size before
        for frac in (0.25, 0.5, 0.9):
            times = []
            for seed in range(1, 7):
                s, land, hist, *_ = play(mode, seed, squad=False, cut=(300.0, frac), T=1500, opts=opts)
                before = [h[1] for h in hist if abs(h[0]-299.9) < 0.06][0]
                back = next((h[0]-300 for h in hist if h[0] > 300.5 and h[1] >= 0.9*before), None)
                times.append(back)
            ok = sorted([x for x in times if x is not None])
            print(f"   cut {int(frac*100)}% at 5:00: back to 90% in", [None if x is None else round(x) for x in times], "s")
        # against the squad
        res = []
        for seed in range(1, 13):
            s, land, hist, killed, first40, tend = play(mode, seed, opts=opts, pumps=pumps)
            rg, tr, tail = metrics(land, hist, killed, first40, tend)
            won = hist[-1][1] < 1
            at4 = next(h[1] for h in hist if h[0] >= 240) / land if hist[-1][0] >= 240 else 0.0
            res.append((rg, tr, tail, tend if won else None, killed/land, at4))
        rgs = sorted(r[0] for r in res); trs = sorted(r[1] for r in res)
        tails = sorted(r[2] for r in res if r[2] is not None); ends = sorted(r[3] for r in res if r[3] is not None)
        kl = sorted(r[4] for r in res); a4 = sorted(r[5] for r in res)
        mid = lambda v: v[len(v)//2] if v else None
        print(f"   vs squad (12 maps): regrowth median {mid(rgs):.2f} [{rgs[0]:.2f}-{rgs[-1]:.2f}], treadmill {mid(trs):.2f}, "
              f"at 4:00 {mid(a4):.2f}, kills/landing {mid(kl):.2f}, won {len(ends)}/12, win time median {mid(ends)} s, tail median {mid(tails)} s")
