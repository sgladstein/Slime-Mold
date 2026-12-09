#!/usr/bin/env python3
"""The look-ahead's picks distilled into a model the commander plays
(12-05/09, the bot thread; Scott 12-01: learn the choices, not hand rules).

The look-ahead bot (`ahead=`, `league/saves.rs`) plays each posture 30 s
from a saved moment every 30 s and goes on with the best; on base1 (steps
5-6, seeds 1-6, 1800 s, exact pairs) it beat the plan in 15 pairs and lost
6. It costs about seven games of wall time a game, so the commander cannot
play it; this fits what it found instead. With `LARDER_OBS` each choice
logs what the commander saw (`league-ahead-obs`), so each (moment,
posture) has an outcome: the posture's branch change in `value` (the log
of the squad's strength over the slime's) less the plan's own (`-`).

The model: per posture, a ridge regression of that gain on the obs row's
features (`posture-value/fit.py`'s `feats`, which `think::values` reads in
the game), standardized, LAM. The commander (`distil=MARGIN`) asks it every
30 s from 10 s and holds the posture rated best for 30 s when it rates
over MARGIN above the plan, else lets the plan choose: the look-ahead's
own rhythm, so the model is played as it was fitted (the learned mover's
lesson, 12-02: a move fitted as one decision then the plan lost whole
games played every 10 s).

Held out by game against the plan as is, the best fixed posture and the
best posture by game time; then `--save FILE` writes the model fitted on
every game in `think::values`'s format: feature means, spreads, then one
line a posture (Expand, Fortify, Harvest, Attack, FallBack), weights and
bias.

    python3 -I research/drills/ahead_fit.py GAMES_DIR [--lam 300] [--margin 0.01] [--save FILE]
"""
import math, os, sys
from collections import defaultdict
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "posture-value"), HERE]  # run with -I: no script dir on the path
from fit import feats, ridge  # noqa: E402
import ahead_read  # noqa: E402

# `think::Posture::ALL`'s order without mop-up, as `think::values` reads
# the lines.
POST = ["expand", "fortify", "harvest", "attack", "fallback"]


def opt(name, default):
    a = sys.argv
    return type(default)(a[a.index(name) + 1]) if name in a else default


def gain(c, a):
    return c["alts"][a][0] - c["alts"]["-"][0]


def fit(train, lam):
    """Means, spreads (feature columns only) and per posture weights with
    the bias last."""
    X = np.array([feats(c["row"]) for c in train])
    mu, sd = X.mean(0), X.std(0) + 1e-9
    Z = np.hstack([np.ones((len(X), 1)), (X - mu) / sd])
    W = {a: ridge(Z, np.array([gain(c, a) for c in train]), lam) for a in POST}
    return mu, sd, {a: np.append(w[1:], w[0]) for a, w in W.items()}


def picker(model, margin):
    mu, sd, W = model

    def pick(c):
        z = (np.array(feats(c["row"])) - mu) / sd
        v = {a: float(z @ W[a][:-1] + W[a][-1]) for a in POST}
        b = max(v, key=v.get)
        return b if v[b] > margin else "-"

    return pick


def sign_p(b, w):
    n = b + w
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(min(b, w) + 1)) / 2**n) if n else 1.0


def main(gdir, lam, margin, save):
    games = {}
    for f in ahead_read.files([gdir]):
        ch, _ = ahead_read.read(f)
        ch = [c for c in ch if c["row"] and all(a in c["alts"] for a in ["-"] + POST)]
        if ch:
            games[os.path.basename(f)] = ch
    n = sum(len(v) for v in games.values())
    print(f"{len(games)} games, {n} choices with obs rows; ridge {lam}, margin {margin}")
    if len(games) < 3:
        print("too few games (run the ahead arm with LARDER_OBS set)")
        return
    tbin = lambda t: 0 if t < 120 else (1 if t < 480 else 2)
    rows = defaultdict(list)
    picks = defaultdict(int)
    for g, held in games.items():
        train = [c for gg, v in games.items() if gg != g for c in v]
        pick = picker(fit(train, lam), margin)
        alts = ["-"] + POST
        fixed = max(alts, key=lambda a: np.mean([c["alts"][a][0] for c in train]))
        by_t = {k: max(alts, key=lambda a: np.mean([c["alts"][a][0] for c in train if tbin(c["at"]) == k] or [0.0])) for k in range(3)}
        for c in held:
            p = pick(c)
            picks[p] += 1
            rows["model"].append((g, gain(c, p)))
            rows["best fixed"].append((g, gain(c, fixed)))
            rows["best by time"].append((g, gain(c, by_t[tbin(c["at"])])))
            rows["look-ahead"].append((g, max(gain(c, a) for a in alts)))
    print("held out by game: mean gain over the plan a choice; games better/worse than the plan (sign p)")
    for k, v in rows.items():
        per = defaultdict(list)
        for g, x in v:
            per[g].append(x)
        m = [np.mean(x) for x in per.values()]
        b, w = sum(x > 1e-9 for x in m), sum(x < -1e-9 for x in m)
        print(f"  {k:<13} {np.mean([x for _, x in v]):+.3f}  {b}/{w} (p {sign_p(b, w):.3f})")
    print("  model's picks: " + ", ".join(f"{a} {picks[a]}" for a in ["-"] + POST))
    if save:
        mu, sd, W = fit([c for v in games.values() for c in v], lam)
        with open(save, "w") as f:
            f.write(" ".join(f"{x:.6g}" for x in mu) + "\n")
            f.write(" ".join(f"{x:.6g}" for x in sd) + "\n")
            for a in POST:
                f.write(" ".join(f"{x:.6g}" for x in W[a]) + "\n")
        print(f"saved {save}")


if __name__ == "__main__":
    a = sys.argv[1:]
    takes = ("--lam", "--margin", "--save")
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in takes)]
    main(pos[0], opt("--lam", 300.0), opt("--margin", 0.01), opt("--save", ""))
