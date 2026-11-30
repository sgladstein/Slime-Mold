#!/usr/bin/env python3
"""Train the danger net on the commander's observation rows (11-29).

The rows come from league games run with `LARDER_OBS=DIR` and a plan with
`think=1` (`src/bin/larder-world/strat/think.rs`): one row every 5 game
seconds with what the commander read (slime, squad, bank, pumps, a 7x7
slime grid round the squad) and, appended by the league, whether that
planet was won in the end.

The net answers "from here, is this planet won?". It is judged on games
from a held-out seed against two baselines:
- the base rate (every row gets the share of rows that were won), and
- the commander's own fight sum, kills a soldier x soldiers / growth, as
  a one-feature logistic fit.
It must beat both on log loss before the commander uses it.

    python3 -I research/danger-net/train.py DIR [--hold SEED] [--out weights.txt]

Weights go out as plain text the game reads: one line per layer, `rows
cols` then the numbers row by row, then the bias. numpy only.
"""
import csv
import glob
import math
import os
import sys

import numpy as np

SCALARS = ["t", "mould", "grow", "net_out", "kill", "lost", "army", "kps", "sites", "pumps", "pressed", "home_mass", "income", "bank"]
POSTURES = 6
GRID = 7


def load(d):
    rows = []
    for path in sorted(glob.glob(os.path.join(d, "obs-*.csv"))):
        seed = int(os.path.basename(path).split("-")[2])
        with open(path) as f:
            lines = [ln for ln in f if not ln.startswith("#")]
        for r in csv.DictReader(lines):
            rows.append((seed, path, r))
    return rows


def features(r):
    x = []
    for k in SCALARS:
        v = r[k]
        v = float(v) if v not in ("", None) else 0.0
        if k == "t":
            x.append(v / 600.0)
        elif k in ("lost", "kps"):
            x.append(v)
        else:
            # Signed log: counts and rates span four orders of magnitude.
            x.append(math.copysign(math.log1p(abs(v)), v))
    x.append(1.0 if r["net_out"] not in ("", None) else 0.0)
    # No posture input: in the first 174 games the net, asked "which
    # posture wins from here", always said mop up, which the commander
    # only takes once the slime is nearly gone. The posture follows the
    # state, so as an input it leaks the outcome; the net is a value of
    # the state only, and the commander uses its trend.
    for y in range(GRID):
        for c in range(GRID):
            x.append(math.log1p(float(r[f"g{y}{c}"])))
    return x


def fight_sum(r):
    grow = max(float(r["grow"]), 1.0)
    return math.log((float(r["kps"]) * float(r["army"]) + 1.0) / grow)


def logloss(p, y):
    p = np.clip(p, 1e-6, 1 - 1e-6)
    return float(-np.mean(y * np.log(p) + (1 - y) * np.log(1 - p)))


def sigmoid(z):
    return 1.0 / (1.0 + np.exp(-z))


def train_mlp(X, y, hidden=32, epochs=300, lr=3e-3, l2=1e-4, seed=0):
    rng = np.random.default_rng(seed)
    n, d = X.shape
    W1 = rng.normal(0, 1 / math.sqrt(d), (d, hidden))
    b1 = np.zeros(hidden)
    W2 = rng.normal(0, 1 / math.sqrt(hidden), (hidden, 1))
    b2 = np.zeros(1)
    params = [W1, b1, W2, b2]
    m = [np.zeros_like(p) for p in params]
    v = [np.zeros_like(p) for p in params]
    step = 0
    for _ in range(epochs):
        idx = rng.permutation(n)
        for s in range(0, n, 256):
            b = idx[s:s + 256]
            xb, yb = X[b], y[b][:, None]
            h = np.maximum(0, xb @ W1 + b1)
            p = sigmoid(h @ W2 + b2)
            g = (p - yb) / len(b)
            gW2 = h.T @ g + l2 * W2
            gb2 = g.sum(0)
            gh = (g @ W2.T) * (h > 0)
            gW1 = xb.T @ gh + l2 * W1
            gb1 = gh.sum(0)
            step += 1
            for i, gr in enumerate([gW1, gb1, gW2, gb2]):
                m[i] = 0.9 * m[i] + 0.1 * gr
                v[i] = 0.999 * v[i] + 0.001 * gr * gr
                mh = m[i] / (1 - 0.9 ** step)
                vh = v[i] / (1 - 0.999 ** step)
                params[i] -= lr * mh / (np.sqrt(vh) + 1e-8)
    return params


def predict(params, X):
    W1, b1, W2, b2 = params
    return sigmoid(np.maximum(0, X @ W1 + b1) @ W2 + b2)[:, 0]


def main(argv):
    d = argv[0]
    hold = int(argv[argv.index("--hold") + 1]) if "--hold" in argv else None
    out = argv[argv.index("--out") + 1] if "--out" in argv else None
    rows = load(d)
    if not rows:
        sys.exit(f"no obs-*.csv rows in {d}")
    seeds = sorted({s for s, _, _ in rows})
    hold = hold if hold is not None else seeds[-1]
    tr = [r for s, _, r in rows if s != hold]
    te = [r for s, _, r in rows if s == hold]
    games = len({p for _, p, _ in rows})
    print(f"{len(rows)} rows from {games} games; seeds {seeds}; held out seed {hold}: {len(te)} rows")
    Xtr = np.array([features(r) for r in tr])
    ytr = np.array([float(r["won"]) for r in tr])
    Xte = np.array([features(r) for r in te])
    yte = np.array([float(r["won"]) for r in te])
    mu, sd = Xtr.mean(0), Xtr.std(0) + 1e-6
    Xtr, Xte = (Xtr - mu) / sd, (Xte - mu) / sd
    base = logloss(np.full(len(yte), ytr.mean()), yte)
    # The fight sum alone, fitted on the training seeds.
    ftr = np.array([[fight_sum(r)] for r in tr])
    fte = np.array([[fight_sum(r)] for r in te])
    a, b = 0.0, 0.0
    for _ in range(2000):
        p = sigmoid(a * ftr[:, 0] + b)
        a -= 0.1 * float(np.mean((p - ytr) * ftr[:, 0]))
        b -= 0.1 * float(np.mean(p - ytr))
    fight = logloss(sigmoid(a * fte[:, 0] + b), yte)
    # Rows of one game are near copies, so the training seeds hold only
    # ~150 independent games: pick the size, weight decay and epochs on an
    # inner seed left out of training, then refit on all training seeds.
    # (First run, 174 games: 300 epochs and l2 1e-4 scored 1.0 against a
    # base rate of 0.55-0.69, accuracy 0.84 but overconfident.)
    # Picked by cross-validation over the training seeds (each left out in
    # turn), not one inner seed: on 350 games (11-30) one inner seed chose a
    # net that scored 0.94 on held-out seed 2 against the base rate's 0.77.
    tseeds = sorted({s for s, _, _ in rows if s != hold})
    tr_seed = np.array([s for s, _, _ in rows if s != hold])
    best = None
    for hidden in (8, 16):
        for l2 in (1e-2, 3e-2, 1e-1):
            for epochs in (5, 15):
                vs = []
                for inner in tseeds:
                    itr = tr_seed != inner
                    p = train_mlp(Xtr[itr], ytr[itr], hidden=hidden, epochs=epochs, l2=l2)
                    vs.append(logloss(predict(p, Xtr[~itr]), ytr[~itr]))
                v = float(np.mean(vs))
                if best is None or v < best[0]:
                    best = (v, hidden, l2, epochs)
    print(f"chosen by {len(tseeds)}-fold seed cross-validation: hidden {best[1]}, l2 {best[2]}, epochs {best[3]} (mean log loss {best[0]:.3f})")
    params = train_mlp(Xtr, ytr, hidden=best[1], l2=best[2], epochs=best[3])
    net = logloss(predict(params, Xte), yte)
    acc = float(np.mean((predict(params, Xte) > 0.5) == (yte > 0.5)))
    print(f"held-out log loss: base rate {base:.3f}, fight sum {fight:.3f}, net {net:.3f} (accuracy {acc:.2f})")
    print("gate:", "PASS" if net < min(base, fight) else "FAIL", "(the net must beat both)")
    if out:
        W1, b1, W2, b2 = params
        with open(out, "w") as f:
            f.write(" ".join(f"{x:.6g}" for x in mu) + "\n")
            f.write(" ".join(f"{x:.6g}" for x in sd) + "\n")
            for W, b in ((W1, b1), (W2, b2)):
                f.write(f"{W.shape[0]} {W.shape[1]}\n")
                f.write(" ".join(f"{x:.6g}" for x in W.ravel()) + "\n")
                f.write(" ".join(f"{x:.6g}" for x in b) + "\n")
        print("weights:", out)


if __name__ == "__main__":
    main(sys.argv[1:])
