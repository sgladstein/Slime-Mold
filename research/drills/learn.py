#!/usr/bin/env python3
"""Drill rows to a learned chooser (12-01, the owner: "we are still mostly
focused on hand-written rules, which I thought we were moving away from").

A drill (`kite.sh`, `rewind.sh`) plays several alternatives from one saved
moment; with `LARDER_OBS` on the save-writing games, the commander's
observation row at that second says what the bot saw. Each (moment, choice)
then has an outcome, so the rows are labelled decisions: from this state,
which choice did best. That is training data whole games cannot give (one
win or loss says little about any one decision).

Score of one branch, higher better (the planet, not survival alone; the
owner's worry that rewinds teach running away). With `branch-obs` lines
(the branch run with `LARDER_OBS`, 12-01) the score is the change in the
chance of winning the planet, `pwin(end) - pwin(start)`, from a logistic
model fitted here on every obs row of OBS_DIR against its game's `won`
(the speed study: a value calibrated to winning allows 60 s horizons).
Without them:
    cut  = -d_mould / (mould at the save + 100)     the slime's share cut
    lost = soldiers_lost / max(army at the save, 1) the squad's share lost
    score = cut - LOST * lost

The chooser: a ridge regression per alternative on the obs row's features
(`posture-value/fit.py`'s `feats`), picking the alternative with the best
predicted score. Judged held out by save (leave one save out), against
always playing the plan as is (`-`, or the first alternative) and against the
single best fixed alternative. Build it into the bot only if it beats both
on held-out saves.

    python3 -I research/drills/learn.py DRILL_OUT.txt OBS_DIR [--lost 0.5]
"""
import csv, glob, math, os, re, sys
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "posture-value"))
from fit import feats, ridge  # noqa: E402

LOST = float(sys.argv[sys.argv.index("--lost") + 1]) if "--lost" in sys.argv else 0.5
NUM = re.compile(r"(\w+)=(-?[\d.]+)")
# `think::obs_header`'s columns, which a `branch-obs` row follows.
COLS = ["t", "mould", "grow", "net_out", "kill", "lost", "army", "kps", "sites", "pumps", "pressed", "home_mass", "income", "bank", "posture", "rule", "explored", "prob", "standing"] + [f"g{y}{x}" for y in range(7) for x in range(7)] + ["food_got", "slime_held", "slime_holds", "slime_feeds", "soldier_eq"]


def win_model(d):
    """A logistic model of `won` on an obs row's features, every row of
    every game in `d`; returns pwin(row dict)."""
    X, y = [], []
    for f in glob.glob(os.path.join(d, "obs-*.csv")):
        for r in csv.DictReader([l for l in open(f) if not l.startswith("#")]):
            if r.get("won") in ("0", "1"):
                X.append([1.0] + feats(r))
                y.append(float(r["won"]))
    if len(set(y)) < 2:
        return None
    X, y = np.array(X), np.array(y)
    w = np.zeros(X.shape[1])
    for _ in range(300):  # Newton steps with a little ridge
        p = 1 / (1 + np.exp(-X @ w))
        g = X.T @ (p - y) + 1.0 * w
        H = X.T @ (X * (p * (1 - p))[:, None]) + np.eye(len(w))
        w -= np.linalg.solve(H, g)
    return lambda r: float(1 / (1 + np.exp(-np.array([1.0] + feats(r)) @ w)))


def value_model(d, cap=599.0):
    """The outcome's value, won 1, open 0, lost -1 (the capped curve's
    order): two logistic models on the same features as `win_model`, one of
    `won` and one of losing (not won, ended before `cap` game seconds);
    returns value(row dict) = P(won) - P(lost). 12-02: the win model alone,
    on moves3's 42 games (4 won), taught the mover to cut slime at any cost
    to the squad, which then died twice as fast in whole games."""
    X, yw, yl = [], [], []
    for f in glob.glob(os.path.join(d, "obs-*.csv")):
        rows = list(csv.DictReader([l for l in open(f) if not l.startswith("#")]))
        if not rows or rows[-1].get("won") not in ("0", "1"):
            continue
        won = float(rows[-1]["won"])
        lost = float(won == 0 and float(rows[-1].get("end") or cap + 1) < cap)
        for r in rows:
            X.append([1.0] + feats(r))
            yw.append(won)
            yl.append(lost)
    if len(set(yw)) < 2 or len(set(yl)) < 2:
        return None
    X = np.array(X)

    def fit(y):
        w = np.zeros(X.shape[1])
        for _ in range(300):
            p = 1 / (1 + np.exp(-X @ w))
            g = X.T @ (p - y) + 1.0 * w
            H = X.T @ (X * (p * (1 - p))[:, None]) + np.eye(len(w))
            w -= np.linalg.solve(H, g)
        return w

    ww, wl = fit(np.array(yw)), fit(np.array(yl))
    sig = lambda z: 1 / (1 + np.exp(-z))
    return lambda r: float(sig(np.array([1.0] + feats(r)) @ ww) - sig(np.array([1.0] + feats(r)) @ wl))


def branch_obs(path):
    """(game, save, at, alt) -> {rep: {"start": row, "end": row}} from
    `branch-obs` lines. 12-02: each repeat is kept (the first version kept
    the last), since one branch's score is mostly noise (moves5 at
    86e50b6d, REPS=3: the moves' scores agree between repeats at r 0.37,
    and the best move's +0.27 a moment on its own repeat is +0.10 on fresh
    ones)."""
    out = {}
    for cur, l in lines(path):
        if "branch-obs alt=" not in l:
            continue
        game, save = key_of(l, "branch-obs alt=", cur)
        rest = l.split("branch-obs alt=")[1]
        alt = rest.split()[0]
        at = float(re.search(r" at=(-?[\d.]+)", rest)[1])
        rep = re.search(r" rep=(\d+)", rest)
        kind, row = rest.split()[-1].split("=", 1)
        d = dict(zip(COLS, row.split(",")))
        out.setdefault((game, save, at, alt), {}).setdefault(int(rep[1]) if rep else 0, {})[kind] = d
    return out


def rep_mean(e, f):
    """The mean over a branch's repeats of f(end) - f(start), or None when
    no repeat has both rows (`branch_obs`'s value)."""
    v = [f(x["end"]) - f(x["start"]) for x in (e or {}).values() if "start" in x and "end" in x]
    return float(np.mean(v)) if v else None


def obs_rows(d):
    """(depth, seed, pip) -> obs rows of that game."""
    out = {}
    for f in glob.glob(os.path.join(d, "obs-*.csv")):
        rows = list(csv.DictReader([l for l in open(f) if not l.startswith("#")]))
        if rows:
            r = rows[0]
            out[(int(r["depth"]), int(os.path.basename(f).split("-")[2]), r["pip"])] = rows
    return out


GAME = re.compile(r"league-(\d+-\d+-[a-z]+)-\d+s")


def lines(path):
    """Each line with its game (STEP-SEED-PIP): a script's prefix, else the
    last `league-save` path above it (the PC's drill runner writes no
    prefix; a game's saves are written before its branches)."""
    game = ""
    for l in open(path, encoding="utf-8-sig", errors="replace"):
        if l.startswith("league-save "):
            m = GAME.search(l)
            game = m[1] if m else game
        yield game, l


def key_of(l, tag, game):
    head = l.split(tag)[0].split()
    # The PC's drill runner (moves5 on) prefixes the save's name alone,
    # which names its game too.
    if len(head) == 1 and GAME.fullmatch(head[0]):
        return GAME.fullmatch(head[0])[1], head[0]
    g = head[0] if head else game
    save = head[1] if len(head) > 1 else g
    return g, save


def branches(path):
    """(save key, alt) -> mean outcome numbers over reps, and the save's second."""
    acc = defaultdict(list)
    for cur, l in lines(path):
        if "branch alt=" not in l:
            continue
        game, save = key_of(l, "branch alt=", cur)
        alt = l.split("branch alt=")[1].split()[0]
        n = {k: float(v) for k, v in NUM.findall(l)}
        acc[(game, save, n.get("at", 0.0), alt)].append(n)
    return {k: {f: np.mean([x.get(f, 0.0) for x in v]) for f in ("d_mould", "killed", "soldiers_lost")} for k, v in acc.items()}


def main(a):
    b = branches(a[0])
    obs = obs_rows(a[1])
    bo = branch_obs(a[0])
    pwin = win_model(a[1]) if bo else None
    if pwin:
        print(f"scoring by the change in win chance ({len(bo)} branches with obs rows)")
    alts = sorted({k[3] for k in b}, key=lambda s: (s != "-", s))
    moments = defaultdict(dict)
    for (game, save, at, alt), n in b.items():
        st, sd, pp = game.split("-")
        rows = obs.get((int(st), int(sd), pp))
        if not rows:
            continue
        # The commander's last row at or before the save.
        r = max((x for x in rows if float(x["t"]) <= at + 0.5), key=lambda x: float(x["t"]), default=None)
        if r is None:
            continue
        m0, army = float(r["mould"]), max(float(r["army"]), 1.0)
        d = rep_mean(bo.get((game, save, at, alt)), pwin) if pwin else None
        if d is not None:
            score = d
        else:
            score = -n["d_mould"] / (m0 + 100) - LOST * n["soldiers_lost"] / army
        moments[(game, save, at)][alt] = (feats(r), score)
    keys = [k for k, v in moments.items() if all(x in v for x in alts)]
    print(f"{len(keys)} moments with all {len(alts)} alternatives: {', '.join(alts)}; lost weight {LOST}")
    if len(keys) < 4:
        print("too few moments to fit")
        return
    best_count = defaultdict(int)
    for k in keys:
        best_count[max(alts, key=lambda x: moments[k][x][1])] += 1
    print("best alternative by moment: " + ", ".join(f"{x} {best_count[x]}" for x in alts))
    mean = {x: np.mean([moments[k][x][1] for k in keys]) for x in alts}
    print("mean score: " + ", ".join(f"{x} {mean[x]:+.3f}" for x in alts))
    # Leave one moment out.
    got, base, fixed, oracle = [], [], [], []
    for i, k in enumerate(keys):
        train = [kk for j, kk in enumerate(keys) if j != i]
        w = {}
        for x in alts:
            X = np.array([[1.0] + moments[kk][x][0] for kk in train])
            y = np.array([moments[kk][x][1] for kk in train])
            w[x] = ridge(X, y, 3.0)
        f = np.array([1.0] + moments[k][alts[0]][0])
        pick = max(alts, key=lambda x: f @ w[x])
        best_fixed = max(alts, key=lambda x: np.mean([moments[kk][x][1] for kk in train]))
        got.append(moments[k][pick][1])
        base.append(moments[k][alts[0]][1])
        fixed.append(moments[k][best_fixed][1])
        oracle.append(max(moments[k][x][1] for x in alts))
    beats = lambda u, v: (sum(p > q + 1e-9 for p, q in zip(u, v)), sum(q > p + 1e-9 for p, q in zip(u, v)))
    print(f"held out: chooser {np.mean(got):+.3f}, plan as is {np.mean(base):+.3f}, best fixed {np.mean(fixed):+.3f}, best possible {np.mean(oracle):+.3f}")
    print("chooser vs plan as is, moments better/worse: %d/%d" % beats(got, base))
    print("chooser vs best fixed, moments better/worse: %d/%d" % beats(got, fixed))


if __name__ == "__main__":
    main([x for x in sys.argv[1:] if not x.startswith("--") and not re.fullmatch(r"-?[\d.]+", x)])
