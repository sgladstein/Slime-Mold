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
owner's worry that rewinds teach running away):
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


def obs_rows(d):
    """(depth, seed, pip) -> obs rows of that game."""
    out = {}
    for f in glob.glob(os.path.join(d, "obs-*.csv")):
        rows = list(csv.DictReader([l for l in open(f) if not l.startswith("#")]))
        if rows:
            r = rows[0]
            out[(int(r["depth"]), int(os.path.basename(f).split("-")[2]), r["pip"])] = rows
    return out


def branches(path):
    """(save key, alt) -> mean outcome numbers over reps, and the save's second."""
    acc = defaultdict(list)
    for l in open(path, encoding="utf-8", errors="replace"):
        if " branch alt=" not in l and not l.startswith("branch alt="):
            continue
        head = l.split("branch alt=")[0].split()
        game = head[0] if head else ""
        save = head[1] if len(head) > 1 else game
        alt = l.split("branch alt=")[1].split()[0]
        n = {k: float(v) for k, v in NUM.findall(l)}
        acc[(game, save, n.get("at", 0.0), alt)].append(n)
    return {k: {f: np.mean([x.get(f, 0.0) for x in v]) for f in ("d_mould", "killed", "soldiers_lost")} for k, v in acc.items()}


def main(a):
    b = branches(a[0])
    obs = obs_rows(a[1])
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
