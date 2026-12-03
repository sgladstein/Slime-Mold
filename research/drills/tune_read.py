#!/usr/bin/env python3
"""Reads a dial-tuning drill (12-03; dial sets from tune_alts.py played as
moves.sh's MOVES, each from the same saves as the plan, so every
comparison is paired: the RTS research's "common random numbers").

Per moment and set, against the plan (`-`) at the same save:
  saved  soldiers the set kept that the plan lost by +W s (the squad's
         health lost over its size at the save, `branch-squad`; Scott's
         measure for micro, 12-02 15:53Z)
  kills  walkers the set killed over the horizon over the plan's
         (`branch` killed), as a share of the plan's mean, the guard
         against a set that saves soldiers by walking off (kite2: kiting
         at 0.9 kept 0.6 soldiers in 20 s and cost 12% of the kills)

It prints each set's means with better/worse moments and a sign test, the
sets no other set beats on both (the front), each dial level's main
effect fitted over all sets (least squares on the sets' paired means, the
plan's own level as zero, standard errors by resampling moments), and
the combinations those effects rank best with kills at or above FLOOR of
the plan's. The main effects carry the weight: each level is seen in
several sets over every moment, where one set's mean rests on one set.

    python3 -I research/drills/tune_read.py DRILL_ROWS [W=30] [FLOOR=0.95]
"""
import itertools
import math
import re
import sys
from collections import defaultdict

import numpy as np

PLAN_FILE = __file__.rsplit("/", 3)[0] + "/scripts/run-bot-plan.txt"


def sign_p(a, b):
    a, b = int(a), int(b)
    n = a + b
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(min(a, b) + 1)) / 2 ** n) if n else 1.0


def norm(v):
    try:
        return f"{float(v):g}"
    except ValueError:
        return v


def plan_dials():
    """The run plan's last stage's dials (what a set's missing dials are)."""
    try:
        line = [x for x in open(PLAN_FILE) if x.strip() and not x.startswith("#")][0]
    except (OSError, IndexError):
        return {}
    return {k: norm(v) for k, v in re.findall(r"(\w+)=([^,|\s]+)", line.strip().split("|")[-1])}


def read(path, w):
    """moment -> alt -> [(saved-able lost in soldiers, killed)] over reps."""
    i = {10: 0, 20: 1, 30: 2}[w]
    squad, kills = {}, {}
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.replace("\x00", "").lstrip("﻿")
        for tag in ("branch-squad", "branch "):
            if tag in line:
                break
        else:
            continue
        head, rest = line.split(tag, 1)
        kv = dict(re.findall(r"(\w+)=(\S+)", rest))
        if "alt" not in kv or "rep" not in kv:
            continue
        key = (head.strip(), kv["alt"], int(kv["rep"]))
        if tag == "branch-squad":
            h = kv["hurt"].split("/")[i]
            per = float(kv["hp"]) / max(int(kv["n"]), 1)
            if h != "-" and per > 0:
                squad[key] = float(h) / per
        elif "killed" in kv:
            kills[key] = float(kv["killed"])
    out = defaultdict(lambda: defaultdict(list))
    for key, lost in squad.items():
        if key in kills:
            out[key[0]][key[1]].append((lost, kills[key]))
    return out


def levels(alt, base, dials):
    got = {k: norm(v) for k, v in re.findall(r"(\w+)=([^,]+)", alt)} if alt != "-" else {}
    return tuple(got.get(d, base.get(d, "0")) for d in dials)


def main(path, w=30, floor=0.95):
    raw = read(path, w)
    moments = {m: {a: (np.mean([x[0] for x in r]), np.mean([x[1] for x in r])) for a, r in v.items()}
               for m, v in raw.items() if "-" in v and len(v) >= 2}
    if not moments:
        sys.exit(f"{path}: no moment with the plan and a set")
    alts = sorted({a for v in moments.values() for a in v if a != "-"})
    plan_k = np.mean([v["-"][1] for v in moments.values()])
    plan_l = np.mean([v["-"][0] for v in moments.values()])
    print(f"{len(moments)} moments, {len(alts)} sets; the plan lost {plan_l:.2f} soldiers by +{w} s "
          f"and killed {plan_k:.0f} walkers a moment")
    # Per set: paired differences over the moments it has.
    rows = {}
    for a in alts:
        ms = [m for m in moments if a in moments[m]]
        s = np.array([moments[m]["-"][0] - moments[m][a][0] for m in ms])
        k = np.array([moments[m][a][1] - moments[m]["-"][1] for m in ms]) / max(plan_k, 1)
        rows[a] = (ms, s, k)
    front = [a for a in alts if not any(
        rows[b][1].mean() >= rows[a][1].mean() and rows[b][2].mean() >= rows[a][2].mean()
        and (rows[b][1].mean(), rows[b][2].mean()) != (rows[a][1].mean(), rows[a][2].mean()) for b in alts)]
    print("each set against the plan: soldiers saved a moment (better/worse moments, sign p), kills")
    for a in sorted(alts, key=lambda a: -rows[a][1].mean()):
        ms, s, k = rows[a]
        b, wo = int((s > 0.05).sum()), int((s < -0.05).sum())
        mark = "*" if a in front else " "
        print(f" {mark} {a:62s} {s.mean():+.3f} ({b}/{wo}, p {sign_p(b, wo):.3f})  kills {1 + k.mean():.2f}")
    print("  * no other set saves more soldiers and kills more")

    # Main effects: one-hot levels, the plan's own level as zero.
    base = plan_dials()
    dials = sorted({k for a in alts for k, _ in re.findall(r"(\w+)=([^,]+)", a)})
    lv = {a: levels(a, base, dials) for a in alts}
    planlv = levels("-", base, dials)
    cols = [(d, x) for j, d in enumerate(dials) for x in sorted({lv[a][j] for a in alts} - {planlv[j]})]
    X = np.array([[1.0 if lv[a][dials.index(d)] == x else 0.0 for d, x in cols] for a in alts])
    names = list(moments)

    def fit(sample):
        ys, yk, wt = [], [], []
        for a in alts:
            idx = [m for m in sample if a in moments[m]]
            ys.append(np.mean([moments[m]["-"][0] - moments[m][a][0] for m in idx]) if idx else 0.0)
            yk.append(np.mean([moments[m][a][1] - moments[m]["-"][1] for m in idx]) / max(plan_k, 1) if idx else 0.0)
            wt.append(len(idx))
        W = np.sqrt(np.array(wt, float))[:, None]
        reg = 1e-3 * np.eye(X.shape[1])
        A = (X * W).T @ (X * W) + reg
        return (np.linalg.solve(A, (X * W).T @ (np.array(ys)[:, None] * W))[:, 0],
                np.linalg.solve(A, (X * W).T @ (np.array(yk)[:, None] * W))[:, 0])

    bs, bk = fit(names)
    rng = np.random.default_rng(1)
    boot = [fit([names[i] for i in rng.integers(0, len(names), len(names))]) for _ in range(200)]
    ses = np.std([b[0] for b in boot], 0)
    sek = np.std([b[1] for b in boot], 0)
    print("each dial level against the plan's own (main effect, se): soldiers saved, kills")
    for j, (d, x) in enumerate(cols):
        print(f"  {d + '=' + x:14s} (plan {planlv[dials.index(d)]:4s}) {bs[j]:+.3f} ({ses[j]:.3f})  kills {bk[j]:+.3f} ({sek[j]:.3f})")

    # Every combination of the plan's levels and the levels that beat it by
    # two standard errors on soldiers or kills, ranked by the main effects
    # (a level within its noise stays at the plan's).
    sure = {(d, x) for j, (d, x) in enumerate(cols) if bs[j] > 2 * ses[j] or bk[j] > 2 * sek[j]}
    opts = [[planlv[j]] + sorted(x for d, x in sure if d == dials[j]) for j in range(len(dials))]
    best = []
    for combo in itertools.product(*opts):
        v = np.array([1.0 if combo[dials.index(d)] == x else 0.0 for d, x in cols])
        s, k = float(v @ bs), float(v @ bk)
        if 1 + k >= floor:
            best.append((s, k, combo))
    best.sort(key=lambda r: -r[0])
    print(f"best combinations by the main effects (levels 2 se past the plan's) with kills at least {floor:.2f} of the plan's:")
    for s, k, combo in best[:5]:
        spec = ",".join(f"{d}={x}" for d, x in zip(dials, combo) if x != planlv[dials.index(d)]) or "(the plan)"
        print(f"  {spec:62s} saved {s:+.3f}, kills {1 + k:.2f}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        sys.exit(__doc__)
    main(a[0], int(a[1]) if len(a) > 1 else 30, float(a[2]) if len(a) > 2 else 0.95)
