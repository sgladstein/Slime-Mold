#!/usr/bin/env python3
"""Move-drill rows to a level-3 mover (12-01, the choice hierarchy,
research/bot-choices-2026-12-01/choices.md; the drill is moves.sh).

Each saved moment was played as is (`-`) and with the main squad forced to
cells of the 7x7 grid round it (`move=DX:DY:SECS`). Each branch is scored,
higher better, by the change in the chance of winning the planet over the
horizon (`branch-obs` rows and learn.py's win model fitted on OBS_DIR), or
without obs rows by learn.py's slime-cut-minus-losses score. OBS_DIR must
hold whole games with outcomes (a curve's obs): the drill's own games stop
at 200 s and all say not won, and a win model on them scores noise (12-01:
the first 40 moments read 17 better / 13 worse than the plan on those,
8 / 17 on the capped curve's 295 games).

The chooser sees the squad's view at the start (`branch-view`,
strat/view.rs): the slime grid now and two seconds before, walkable
squares, health, bites, its order and posture. One ridge regression per
alternative predicts its score; it picks the best. The grid has no
preferred direction, so every moment is also used turned and mirrored
(the 8 symmetries of the square), with the moves turned to match: 8x the
rows for the same PC time.

Judged leave one moment out (all 8 copies of it out) against the plan as
is and against the best fixed alternative. Build a mover into the bot
only if it beats both on held-out moments.

`--save=PATH` also fits on every moment and writes the weights the bot's
mover reads (strat/mover.rs, `include_str!` of
research/drills/mover-weights.txt): the alternatives, the columns'
means and spreads, a weight row per alternative, and one moment's view
with the scores it should get, which the bot's test checks.

    python3 -I research/drills/learn_moves.py DRILL_OUT.txt OBS_DIR [--save=PATH]
"""
import math, os, re, sys
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from learn import branches, branch_obs, lines, key_of, win_model, LOST  # noqa: E402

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


def main(a, out=None):
    b = branches(a[0])
    bo = branch_obs(a[0])
    vw = views(a[0])
    pwin = win_model(a[1]) if bo and len(a) > 1 else None
    print(f"{len(vw)} moments with a view; scoring by {'the change in win chance' if pwin else 'slime cut minus losses'}")
    moments = defaultdict(dict)
    for (game, save, at, alt), n in b.items():
        v = vw.get((game, save, at))
        if v is None:
            continue
        e = bo.get((game, save, at, alt), {})
        if pwin and "start" in e and "end" in e:
            score = pwin(e["end"]) - pwin(e["start"])
        else:
            score = -n["d_mould"] / 1e4 - LOST * n["soldiers_lost"] / max(v["n"], 1.0)
        moments[(game, save, at)][alt] = score
    alts = sorted({x for m in moments.values() for x in m}, key=lambda s: (s != "-", s))
    keys = [k for k, m in moments.items() if all(x in m for x in alts)]
    # Only alternatives that map onto each other under the symmetries.
    if any(turn_alt(x, s) not in alts for x in alts for s in SYMS):
        print("the alternatives are not closed under turns; using the moments unturned")
        syms = SYMS[:1]
    else:
        syms = SYMS
    print(f"{len(keys)} moments with all {len(alts)} alternatives; {len(syms)} copies each")
    if len(keys) < 4:
        print("too few moments to fit")
        return
    best = defaultdict(int)
    for k in keys:
        best[max(alts, key=lambda x: moments[k][x])] += 1
    print("best alternative by moment: " + ", ".join(f"{x} {best[x]}" for x in alts))
    print("mean score: " + ", ".join(f"{x} {np.mean([moments[k][x] for k in keys]):+.4f}" for x in alts))
    rows = {k: [(feats(vw[k], s), {turn_alt(x, s): moments[k][x] for x in alts}) for s in syms] for k in keys}
    got, base, fixed, oracle = [], [], [], []
    for k in keys:
        train = [(f, sc) for kk in keys if kk != k for f, sc in rows[kk]]
        X = np.array([[1.0] + f for f, _ in train])
        mu, sd = X.mean(0), X.std(0) + 1e-6
        mu[0], sd[0] = 0.0, 1.0
        Xn = (X - mu) / sd
        w = {x: ridge(Xn, np.array([sc[x] for _, sc in train]), 10.0) for x in alts}
        f = (np.array([1.0] + rows[k][0][0]) - mu) / sd
        pick = max(alts, key=lambda x: f @ w[x])
        bf = max(alts, key=lambda x: np.mean([moments[kk][x] for kk in keys if kk != k]))
        got.append(moments[k][pick])
        base.append(moments[k]["-"] if "-" in alts else moments[k][alts[0]])
        fixed.append(moments[k][bf])
        oracle.append(max(moments[k].values()))
    beats = lambda u, v: (sum(p > q + 1e-9 for p, q in zip(u, v)), sum(q > p + 1e-9 for p, q in zip(u, v)))
    print(f"held out: mover {np.mean(got):+.4f}, plan as is {np.mean(base):+.4f}, best fixed {np.mean(fixed):+.4f}, best possible {np.mean(oracle):+.4f}")
    print("mover vs plan as is, moments better/worse: %d/%d" % beats(got, base))
    print("mover vs best fixed, moments better/worse: %d/%d" % beats(got, fixed))
    if out:
        write(out, keys, rows, alts, vw)


def write(path, keys, rows, alts, vw):
    """Fit on every moment and write the bot's weights (strat/mover.rs)."""
    train = [(f, sc) for k in keys for f, sc in rows[k]]
    X = np.array([[1.0] + f for f, _ in train])
    mu, sd = X.mean(0), X.std(0) + 1e-6
    mu[0], sd[0] = 0.0, 1.0
    Xn = (X - mu) / sd
    w = {x: ridge(Xn, np.array([sc[x] for _, sc in train]), 10.0) for x in alts}
    v = vw[keys[0]]
    f = (np.array([1.0] + feats(v, SYMS[0])) - mu) / sd
    num = lambda a: " ".join(f"{x:.9g}" for x in a)
    with open(path, "w") as o:
        o.write(f"# The level-3 mover (research/drills/learn_moves.py --save): {len(keys)} moments x {len(rows[keys[0]])} turns.\n")
        o.write("alts " + " ".join(alts) + "\n")
        o.write("mu " + num(mu) + "\n")
        o.write("sd " + num(sd) + "\n")
        for x in alts:
            o.write(f"w {x} " + num(w[x]) + "\n")
        o.write("cols " + ",".join(v) + "\n")
        o.write("check " + ",".join(f"{v[c]:.9g}" for c in v) + "\n")
        o.write("expect " + num([f @ w[x] for x in alts]) + "\n")
    print(f"wrote {path}: {len(alts)} alternatives, {len(mu)} weights each")


if __name__ == "__main__":
    sv = [x.split("=", 1)[1] for x in sys.argv[1:] if x.startswith("--save=")]
    main([x for x in sys.argv[1:] if not x.startswith("--") and not re.fullmatch(r"-?[\d.]+", x)], sv[0] if sv else None)
