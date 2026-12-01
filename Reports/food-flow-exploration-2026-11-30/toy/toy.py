"""Toy population model for the food-flow exploration (2026-11-30).

Not the game: a walker list with energies, no space. Each walker has a
persistent 'access' weight w (exponential, mean 1, drawn at birth): how often
it stands on a crystal (the commuting walkers of the Sprawler's shuttle, the
specks). Every 0.1 s (3 fine steps) a walker eats with chance min(1, phi*w);
eaters take their share of the crystals' income; everyone pays upkeep; a walker
at zero energy dies with the engine's starve chance (0.01 a fine step); one at
birth energy (1.0) buds if it passes the room test (a free cell beside it ~5%
a step, times a free walker place (slots - alive)/131072, as the 11-30 review
measured) and, in 'today' mode, the birth cap.

Numbers from the code (cited in the report): 30 fine steps a second;
crystal_eat 0.005 a step (0.15 a second); upkeep 0.0002 a step (0.006 a
second); birth_at 1.0, birth_cost 0.2 (parent and child each (e-0.2)/2);
start energy 0.5; starve 0.01 a step; ceiling_pace 0.005; ceiling_upkeep 3 at
20% over (CEILING_OVER); CEILING_FALL 0.05.

Planet 2 (Scott's run 1796057728:2h): landing 24,210, slots 72,217, landed on
44% of the planet's 2.51M charge; ceiling 1.76x landing at 44%, 3x at 75%.
"""
import numpy as np, sys, json

DT = 0.1
STEPS = 3  # fine steps per DT
U0 = 0.006
EAT0 = 0.15
MASK = 131072


class Sim:
    def __init__(self, mode, N0=24210, slots=72217, K=None, phi=0.1, eat=EAT0, u=U0,
                 birth_cost=0.2, child_e=None, mature=0.0, pace=None, seed=1, e0=0.5,
                 cell_free=0.05, lottery=None, cycle=0.0, cap=None):
        self.r = np.random.default_rng(seed)
        self.mode, self.slots, self.phi, self.eat, self.u = mode, slots, phi, eat, u
        self.birth_cost, self.child_e, self.mature, self.pace = birth_cost, child_e, mature, pace
        self.cell_free = cell_free
        self.lottery = (pace is not None) if lottery is None else lottery
        self.alive = np.zeros(slots, bool); self.alive[:N0] = True
        self.e = np.zeros(slots, np.float32); self.e[:N0] = e0
        self.w = self.r.exponential(1.0, slots).astype(np.float32)
        self.age = np.full(slots, 1e9, np.float32)
        # Scott's speed limit (11-30 21:56Z): a walker buds at most once
        # every `cycle` seconds (parent and child both start a new cycle);
        # the landing's walkers start at random phases. `cap`: energy is
        # capped (a full walker stops eating, so nothing banks).
        self.cycle, self.cap = cycle, cap
        # (its own random stream, so runs without a cycle draw as before)
        self.last = -np.random.default_rng(seed + 7919).uniform(0, max(cycle, 1e-9), slots)
        self.N0 = N0
        self.K = K            # food: carrying capacity (spring = K*u); today: the ceiling
        self.t = 0.0
        self.ceil = K
        self.factor = 1.0
        self.budget = 1e18
        self.ate = 0.0

    def n(self):
        return int(self.alive.sum())

    def second(self):
        """Once a game second: today's ceiling bookkeeping (ceiling.rs)."""
        n = self.n()
        if self.mode == 'today':
            ceil = self.K
            if ceil < n * (1 - 0.05):
                ceil = min(n * (1 - 0.05), self.ceil)
            self.ceil = ceil
            cap = ceil if self.pace is None else min(ceil, n * (1 + self.pace) + 1)
            self.budget = max(0.0, cap - n)
            over = min(max((n / max(ceil, 1) - 1) / 0.2, 0), 1)
            self.factor = 1 + 2 * over
        else:
            self.factor = 1.0
            self.budget = 1e18 if self.pace is None else n * self.pace + 1

    def step(self):
        a = self.alive
        n = int(a.sum())
        if n == 0:
            self.t += DT; return
        # eating
        p = np.minimum(1.0, self.phi * self.w)
        eaters = a & (self.r.random(self.slots) < p)
        if self.cap is not None:
            eaters &= self.e < self.cap  # a full walker does not drink
        ne = int(eaters.sum())
        if ne:
            if self.mode == 'today':
                share = self.eat
            else:
                F = self.K * self.u  # the springs' flow a second
                share = min(self.eat, F / ne)
            # an eater stands on the crystal the whole DT in this toy only
            # with chance p; scale so the expected take is share*phi*w*DT
            self.e[eaters] += share * DT
            self.ate += share * ne * DT
        # upkeep
        self.e[a] -= self.u * self.factor * DT
        # The cap after the upkeep, as `life` would apply it (food in and
        # upkeep out in one update): a full walker sits at the cap, so it can
        # bud, and drinks only what it burns.
        if self.cap is not None:
            np.minimum(self.e, self.cap, out=self.e)
        # starving
        zero = a & (self.e <= 0)
        self.e[zero] = 0
        die = zero & (self.r.random(self.slots) < 1 - (1 - 0.01) ** STEPS)
        a[die] = False
        self.e[die] = 0
        # births
        self.age[a] += DT
        ready = a & (self.e >= 1.0) & (self.age >= self.mature)
        if self.cycle > 0:
            ready &= (self.t - self.last) >= self.cycle
        nr = int(ready.sum())
        if nr and self.budget > 0:
            n = int(a.sum())
            ps = self.cell_free * max(0, self.slots - n) / MASK  # one try's success, a step
            if self.lottery and nr > self.budget:
                # ceiling.rs / engine `breed` (11-29): with more parents ready
                # than room, each tries with chance room / ready a step.
                pr = 1 - (1 - ps * self.budget / nr) ** STEPS
            else:
                pr = 1 - (1 - ps) ** STEPS
            go = ready & (self.r.random(self.slots) < pr)
            idx = np.flatnonzero(go)
            free = np.flatnonzero(~a)
            m = min(len(idx), len(free), int(self.budget))
            if m > 0:
                idx = self.r.permutation(idx)[:m]
                kids = self.r.choice(free, m, replace=False)
                if self.child_e is None:
                    half = np.maximum((self.e[idx] - self.birth_cost) * 0.5, 0)
                    self.e[idx] = half; self.e[kids] = half
                else:
                    self.e[idx] = np.maximum(self.e[idx] - self.birth_cost - self.child_e, 0)
                    self.e[kids] = self.child_e
                a[kids] = True
                self.age[kids] = 0
                self.last[idx] = self.t
                self.last[kids] = self.t
                self.w[kids] = self.r.exponential(1.0, m)
                self.budget -= m
        self.t += DT

    def run(self, secs, log=None, events=None):
        events = dict(events or {})
        out = []
        sub = int(round(1 / DT))
        for s in range(int(secs)):
            if s in events:
                events[s](self)
            self.second()
            for _ in range(sub):
                self.step()
            out.append(self.n())
        return out

    def cull(self, frac):
        idx = np.flatnonzero(self.alive)
        k = self.r.choice(idx, int(round(frac * len(idx))), replace=False)
        self.alive[k] = False
        self.e[k] = 0


def t_back(curve, start, target):
    for i in range(start, len(curve)):
        if curve[i] >= target:
            return i - start
    return None


def fmt(s):
    if s is None:
        return 'not in time'
    return f"{s // 60}:{s % 60:02d}"
