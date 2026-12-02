#!/usr/bin/env python3
"""Move-drill rows to a level-3 mover (12-01, the choice hierarchy,
research/bot-choices-2026-12-01/choices.md; the drill is moves.sh).

Each saved moment was played as is (`-`) and with the main squad forced to
cells of the 7x7 grid round it (`move=DX:DY:SECS`). Each branch is scored,
higher better, by the change in the chance of winning the planet over the
horizon (`branch-obs` rows and learn.py's win model fitted on OBS_DIR), or
without obs rows by learn.py's slime-cut-minus-losses score. OBS_DIR must
hold whole games with outcomes, of the same build where the game changed
(a curve's obs, or moves.sh `LEN=600`'s own): the drill's games cut at
200 s all say not won, and a win model on them scores noise (12-01: the
first 40 moments read 17 better / 13 worse than the plan on those, 8 / 17
on the capped curve's 295 games). Several drills, each with its own
OBS_DIR, are pooled.

The squad's view at the start (`branch-view`, strat/view.rs): the slime
grid now and two seconds before, walkable squares, health, bites, its
order and posture. Two movers are judged, leave one game out (no save of
a game trains its own pick), against the plan as is and against the best
fixed move (best on the other games):

- per move: one ridge regression per alternative on the whole view (168
  features), every moment also turned and mirrored (the 8 symmetries of
  the square) with its moves turned to match;
- pooled (`dest_feats`): one ridge for every move, on 19 features of the
  view and the move's cell (the slime at and round the cell and its
  change, the slime round the squad, the move's length and whether it goes
  toward the slime's middle, health and bites), predicting the move's
  score less the plan's. It needs no turning (nothing in it has a
  direction) and pools 9 moves' rows into one fit. 12-01, 354 moments:
  per move 181/127 better/worse than the plan; pooled 180/116 (p < 0.001)
  and 180/139 against the best fixed move (p 0.025).

`--save=PATH` fits the pooled mover on every moment and writes what the
bot's mover reads (strat/mover.rs, `include_str!` of
research/drills/mover-weights.txt): the moves, the features' means and
spreads, the weights, and one moment's view with the gains it should get,
which the bot's test checks.

    python3 -I research/drills/learn_moves.py ROWS OBS_DIR [ROWS OBS_DIR ...] [--save=PATH] [--value | --hurt[=10|20|30] [--reach-cost=C]]

(OBS_DIR is unused with `--hurt`; give any folder.)

`--value` scores each branch by the change in P(won) - P(lost) (learn.py
`value_model`) instead of win chance alone: 12-02, the refit on 496
moments passed the gate (286/175) and still lost the squad in whole games
(steps 5-8: wiped 28 of 34 against 18, at 140 s against 267), because a
win model fitted on moves3's 42 games (4 won) valued cutting slime over
keeping soldiers.
"""
import math, os, re, sys
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from learn import branches, branch_obs, rep_mean, lines, key_of, win_model, value_model, LOST  # noqa: E402

G = 7
H = G // 2


def views(path):
    """(game, save, at) -> view dict, and the column names."""
    cols, out = None, {}
    for cur, l in lines(path):
        if "branch-view-cols " in l:
            cols = l.split("branch-view-cols ")[1].split()[0].split(",")
        elif "branch-view alt=" in l and cols:
            game, save = key_of(l, "branch-view alt=", cur)
            rest = l.split("branch-view alt=")[1]
            at = float(re.search(r" at=(-?[\d.]+)", rest)[1])
            row = rest.split("start=", 1)[1].split()[0].split(",")
            out[(game, save, at)] = dict(zip(cols, (float(x) for x in row)))
    return out


# The 8 symmetries of the square as maps of a cell offset (dx, dy).
SYMS = [
    lambda x, y: (x, y), lambda x, y: (-y, x), lambda x, y: (-x, -y), lambda x, y: (y, -x),
    lambda x, y: (-x, y), lambda x, y: (x, -y), lambda x, y: (y, x), lambda x, y: (-y, -x),
]


def grid(v, name):
    return np.array([[v[f"{name}_{y}{x}"] for x in range(G)] for y in range(G)])


def turn_grid(a, s):
    out = np.zeros_like(a)
    for y in range(G):
        for x in range(G):
            nx, ny = s(x - H, y - H)
            out[ny + H, nx + H] = a[y, x]
    return out


def feats(v, s):
    """The view turned by symmetry s, as a feature list."""
    s0, s2, op = (turn_grid(grid(v, n), s) for n in ("s0", "s2", "open"))
    now = np.log1p(s0)
    change = np.sign(s0 - s2) * np.log1p(np.abs(s0 - s2))
    tx, ty = s(v["to_x"], v["to_y"])
    order = [1.0 if int(v["order"]) == k else 0.0 for k in range(8)]
    posture = [1.0 if int(v["posture"]) == k else 0.0 for k in range(6)]
    return list(now.ravel()) + list(change.ravel()) + list(op.ravel()) + [v["hp"], v["hp_min"], v["bitten"], v["aiming"], math.log1p(v["n"]), tx / 6, ty / 6] + order + posture


def turn_alt(a, s):
    m = re.fullmatch(r"move=(-?\d+):(-?\d+)(:[\d.]+)?", a)
    if not m:
        return a
    x, y = s(int(m[1]), int(m[2]))
    return f"move={x}:{y}{m[3] or ''}"


def ridge(X, y, lam):
    A = X.T @ X + lam * np.eye(X.shape[1])
    A[0, 0] -= lam
    return np.linalg.solve(A, X.T @ y)


def dest_feats(v, a):
    """The pooled mover's features of view `v` and move `a` (strat/mover.rs
    `dest_feats` is the same, checked by its test)."""
    s0, s2, op = (grid(v, n) for n in ("s0", "s2", "open"))
    m = re.fullmatch(r"move=(-?\d+):(-?\d+)(:[\d.]+)?", a)
    dx, dy = int(m[1]), int(m[2])
    ch = s0 - s2

    def box(g, x, y, r):
        return g[max(0, y + H - r):y + H + r + 1, max(0, x + H - r):x + H + r + 1].sum()

    def sl(z):
        return math.copysign(math.log1p(abs(z)), z) if z else 0.0

    tot = s0.sum()
    ys, xs = np.mgrid[-H:H + 1, -H:H + 1]
    cx, cy = ((s0 * xs).sum() / tot, (s0 * ys).sum() / tot) if tot > 0 else (0.0, 0.0)
    d = math.hypot(dx, dy)
    toward = (dx * cx + dy * cy) / (d * max(math.hypot(cx, cy), 1e-6)) if d > 0 else 0.0
    return [
        math.log1p(box(s0, dx, dy, 0)), math.log1p(box(s0, dx, dy, 1)), sl(box(ch, dx, dy, 1)),
        float(op[dy + H, dx + H]), math.log1p(box(s0, 0, 0, 1)), sl(box(ch, 0, 0, 1)), math.log1p(tot), sl(ch.sum()),
        d / 2.83, toward, toward * math.log1p(tot), toward * sl(ch.sum()),
        v["hp"], v["hp_min"], v["bitten"], v["aiming"], math.log1p(v["n"]),
        toward * v["bitten"], toward * (1 - v["hp_min"]),
    ]


LAM = 100.0
# `--value`: score branches by the change in P(won) - P(lost) (learn.py
# `value_model`), the capped curve's order of outcomes, not by win chance
# alone.
VALUE = "--value" in sys.argv
# `--hurt[=W]` (12-02, Scott: "For learning to move/kite, shouldn't the only
# metric that matters is minimizing damage to the soldiers (while staying
# within firing range?"): a branch scores minus the health its squad lost
# over W s (10, 20 or 30; `branch-squad`, league/saves.rs), in soldiers
# (the squad's health at the start over its size), less REACH_COST
# soldiers a second its squad's time with slime in reach falls below 0.8
# of the moment's best alternative's (so walking out of range to stay
# whole does not pay, and pushing in pays where the slime near the squad
# died). Repeats are averaged. Win chance over 120 s was mostly noise
# (moves5: r 0.37 between repeats) and taught the mover to cut slime at
# any cost to the squad.
HURT = next((int(a.split("=")[1]) if "=" in a else 20 for a in sys.argv if a.startswith("--hurt")), None)
REACH_COST = float(next((a.split("=")[1] for a in sys.argv if a.startswith("--reach-cost=")), 0.2))


def squad_rows(path):
    """(game, save, at, alt) -> mean over repeats of (soldiers, health,
    health lost, seconds in reach) at HURT s, from `branch-squad` lines."""
    i = {10: 0, 20: 1, 30: 2}[HURT]
    acc = defaultdict(list)
    for cur, l in lines(path):
        if "branch-squad alt=" not in l:
            continue
        game, save = key_of(l, "branch-squad alt=", cur)
        rest = l.split("branch-squad alt=")[1]
        alt = rest.split()[0]
        kv = dict(re.findall(r" (\w+)=(\S+)", rest))
        hurt, reach = kv["hurt"].split("/")[i], kv["reach"].split("/")[i]
        if "-" in (hurt, reach):
            continue
        acc[(game, save, float(kv["at"]), alt)].append((float(kv["n"]), float(kv["hp"]), float(hurt), float(reach)))
    return {k: tuple(np.mean(v, axis=0)) for k, v in acc.items()}


def hurt_scores(rows):
    """(game, save, at) -> {alt: score} by `--hurt`."""
    by = defaultdict(dict)
    for (game, save, at, alt), v in squad_rows(rows).items():
        by[(game, save, at)][alt] = v
    out = {}
    for k, m in by.items():
        best = max(v[3] for v in m.values())
        out[k] = {}
        for alt, (n, hp, hurt, reach) in m.items():
            if n < 1 or hp <= 0:
                continue
            out[k][alt] = -hurt / (hp / n) - REACH_COST * max(0.0, 0.8 * best - reach)
    return out


def norm_fit(A, y, lam=LAM):
    mu, sd = A.mean(0), A.std(0) + 1e-6
    mu[0], sd[0] = 0.0, 1.0
    return mu, sd, ridge((A - mu) / sd, y, lam)


def moments_of(rows, obs):
    """(game, save, at) -> {alt: score}, and -> view."""
    if HURT:
        vw = views(rows)
        hs = hurt_scores(rows)
        print(f"{rows}: {len(vw)} moments with a view; scoring by health lost over {HURT} s, reach cost {REACH_COST}")
        out = defaultdict(dict)
        for k, m in hs.items():
            if k in vw:
                out[k] = m
        return out, vw
    b, bo, vw = branches(rows), branch_obs(rows), views(rows)
    pwin = (value_model if VALUE else win_model)(obs) if bo and obs else None
    what = "the change in P(won) - P(lost)" if VALUE else "the change in win chance"
    print(f"{rows}: {len(vw)} moments with a view; scoring by {what if pwin else 'slime cut minus losses'}")
    out = defaultdict(dict)
    for (game, save, at, alt), n in b.items():
        v = vw.get((game, save, at))
        if v is None:
            continue
        d = rep_mean(bo.get((game, save, at, alt)), pwin) if pwin else None
        if d is not None:
            out[(game, save, at)][alt] = d
        elif not pwin:
            out[(game, save, at)][alt] = -n["d_mould"] / 1e4 - LOST * n["soldiers_lost"] / max(v["n"], 1.0)
    return out, vw


def sign_p(a, b):
    # Python ints: counts summed from numpy bools are numpy int64, whose
    # 2 ** n wraps to 0 past 63 moments and printed every p as 1.000
    # (moves7, 12-02: 42/74 read p 1.000, really 0.004).
    a, b = int(a), int(b)
    n = a + b
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(min(a, b) + 1)) / 2 ** n) if n else 1.0


def main(pairs, out=None):
    moments, vw = {}, {}
    for i, (rows, obs) in enumerate(pairs):
        m, v = moments_of(rows, obs)
        for k, x in m.items():
            moments[(i,) + k] = x
            vw[(i,) + k] = v[k]
    alts = sorted({x for m in moments.values() for x in m}, key=lambda s: (s != "-", s))
    if "-" not in alts:
        print("no `-` (the plan as is) among the alternatives")
        return
    moves = [x for x in alts if x != "-"]
    keys = [k for k, m in moments.items() if all(x in m for x in alts)]
    games = sorted({k[:2] for k in keys})
    print(f"{len(keys)} moments with all {len(alts)} alternatives, from {len(games)} games")
    if len(games) < 3:
        print("too few games to fit")
        return
    plan = {k: moments[k]["-"] for k in keys}
    for x in moves:
        print(f"  fixed {x:16s} mean {np.mean([moments[k][x] for k in keys]):+.4f}, against the plan %d/%d" % (
            sum(moments[k][x] > plan[k] + 1e-9 for k in keys), sum(moments[k][x] < plan[k] - 1e-9 for k in keys)))
    print(f"  plan as is mean {np.mean(list(plan.values())):+.4f}")
    turned = all(turn_alt(x, s) in alts for x in alts for s in SYMS)
    syms = SYMS if turned else SYMS[:1]
    rows = {k: [(feats(vw[k], s), {turn_alt(x, s): moments[k][x] for x in alts}) for s in syms] for k in keys}
    X = {k: np.array([[1.0] + dest_feats(vw[k], x) for x in moves]) for k in keys}
    Y = {k: np.array([moments[k][x] - plan[k] for x in moves]) for k in keys}
    per, pooled, fixed = {}, {}, {}
    for gm in games:
        tr = [k for k in keys if k[:2] != gm]
        A = np.array([[1.0] + f for k in tr for f, _ in rows[k]])
        mu, sd, _ = norm_fit(A, np.zeros(len(A)))
        w = {x: ridge((A - mu) / sd, np.array([sc[x] for k in tr for _, sc in rows[k]]), LAM) for x in alts}
        pm, ps, pw = norm_fit(np.vstack([X[k] for k in tr]), np.concatenate([Y[k] for k in tr]))
        bf = max(alts, key=lambda x: np.mean([moments[k][x] for k in tr]))
        for k in keys:
            if k[:2] != gm:
                continue
            f = (np.array([1.0] + rows[k][0][0]) - mu) / sd
            per[k] = moments[k][max(alts, key=lambda x: f @ w[x])]
            g = ((X[k] - pm) / ps) @ pw
            pooled[k] = moments[k][moves[int(np.argmax(g))] if g.max() > 0 else "-"]
            fixed[k] = moments[k][bf]
    best = np.mean([max(moments[k].values()) for k in keys])
    print(f"held out by game: plan {np.mean(list(plan.values())):+.4f}, best fixed {np.mean(list(fixed.values())):+.4f}, best possible {best:+.4f}")
    for name, got in (("per move", per), ("pooled", pooled)):
        for vs, other in (("the plan as is", plan), ("the best fixed move", fixed)):
            a = sum(got[k] > other[k] + 1e-9 for k in keys)
            b = sum(got[k] < other[k] - 1e-9 for k in keys)
            print(f"{name} mover {np.mean(list(got.values())):+.4f}, against {vs} moments better/worse {a}/{b} (sign test p {sign_p(a, b):.3f})")
    if out:
        write(out, keys, moves, X, Y, vw)


def write(path, keys, moves, X, Y, vw):
    """Fit the pooled mover on every moment and write the bot's weights."""
    mu, sd, w = norm_fit(np.vstack([X[k] for k in keys]), np.concatenate([Y[k] for k in keys]))
    k = keys[0]
    num = lambda a: " ".join(f"{x:.9g}" for x in a)
    v = vw[k]
    with open(path, "w") as o:
        o.write(f"# The level-3 mover (research/drills/learn_moves.py --save): pooled, {len(keys)} moments, {len(moves)} moves.\n")
        o.write("moves " + " ".join(moves) + "\n")
        o.write("mu " + num(mu) + "\n")
        o.write("sd " + num(sd) + "\n")
        o.write("w " + num(w) + "\n")
        o.write("cols " + ",".join(v) + "\n")
        o.write("check " + ",".join(f"{v[c]:.9g}" for c in v) + "\n")
        o.write("expect " + num(((X[k] - mu) / sd) @ w) + "\n")
    print(f"wrote {path}: {len(moves)} moves, {len(w)} weights")


if __name__ == "__main__":
    sv = [x.split("=", 1)[1] for x in sys.argv[1:] if x.startswith("--save=")]
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    pairs = [(a[i], a[i + 1] if i + 1 < len(a) else None) for i in range(0, len(a), 2)]
    main(pairs, sv[0] if sv else None)
