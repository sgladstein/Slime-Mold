#!/usr/bin/env python3
"""Reads a whole-game tuning round (12-03): a capped curve whose arms are
dial sets from an arm file (scripts/pc-curve.ps1 -ArmFile, written by
tune_alts.py --arms), each played on the same cells (step, seed, pip) as
the plan (`main`), so every comparison is paired.

Per cell and arm, against main:
  life   seconds the squad lasted, a won or decided game counting as the
         cap and 60 s more (a game still open at the cap counts the cap)
  slime  the slime left at the end over its landing size, main's less the
         arm's (+: the arm left less)
  won    won or decided

It prints each arm's means with better/worse cells and a sign test, each
dial level's main effect fitted over all arms (least squares on the arms'
paired means, the base level as zero, standard errors by resampling
cells), and the combinations those effects rank best on life with slime
no worse than main's. The arm file's `# base DIALS` line names each dial's
level in the plan as it is.

    python3 -I research/drills/curve_tune.py ROWS ARMFILE [STEPS=7-8] [BASE=main]
"""
import itertools
import math
import re
import sys

import numpy as np


def sign_p(a, b):
    a, b = int(a), int(b)
    n = a + b
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(min(a, b) + 1)) / 2 ** n) if n else 1.0


def norm(v):
    try:
        return f"{float(v):g}"
    except ValueError:
        return v


def rows(path):
    out = {}
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.replace("\x00", "").lstrip("﻿")
        if "CURVE" not in line:
            continue
        line = line[line.index("CURVE"):]
        m = re.match(r"CURVE arm=(\S+) step=(\d+) seed=(\d+) pip=(\S+)", line)
        kv = dict(re.findall(r"(\w+)=(\S+)", line))
        if not m or "how" not in kv:
            continue
        arm, st, sd, pp = m.groups()
        won = kv["how"] in ("won", "decided")
        cap = float(kv.get("secs", 600))
        life = cap + 60.0 if won else cap
        slime = int(kv.get("mould", 0)) / max(1, int(kv.get("start_mould", 1)))
        out[(arm, int(st), int(sd), pp)] = (life, slime, won, kv.get("how") == "lost" and kv.get("ended") == "squad")
    return out


def arms_of(path):
    arms, base = {}, {}
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if line.startswith("# base "):
            base = {k: norm(v) for k, v in re.findall(r"(\w+)=([^,\s]+)", line[7:])}
        if not line or line.startswith("#"):
            continue
        n, d = line.split(None, 1)
        arms[n] = {k: norm(v) for k, v in re.findall(r"(\w+)=([^,\s]+)", d)}
    return arms, base


def main(path, armfile, steps="7-8", base_arm="main"):
    lo, hi = (int(x) for x in steps.split("-"))
    R = rows(path)
    arms, base = arms_of(armfile)
    dials = sorted({k for d in arms.values() for k in d} | set(base))
    lv = {a: tuple(d.get(k, base.get(k, "0")) for k in dials) for a, d in arms.items()}
    baselv = tuple(base.get(k, "0") for k in dials)
    cells = sorted({k[1:] for k in R if k[0] == base_arm and lo <= k[1] <= hi})
    have = [a for a in arms if any((a,) + c in R for c in cells)]
    if not cells or not have:
        sys.exit(f"{path}: no cells of steps {steps} with {base_arm} and an arm of {armfile}")
    b = {c: R[(base_arm,) + c] for c in cells}
    print(f"{len(cells)} cells of steps {steps}; {base_arm}: won {sum(x[2] for x in b.values())}, "
          f"wiped {sum(x[3] for x in b.values())}, median life {np.median([x[0] for x in b.values()]):.0f} s, "
          f"slime left {np.mean([x[1] for x in b.values()]):.2f} of its landing")
    print("each arm against it: life (longer/shorter cells, sign p), slime cut more, won, wiped")
    diffs = {}
    for a in have:
        cs = [c for c in cells if (a,) + c in R]
        dl = np.array([R[(a,) + c][0] - b[c][0] for c in cs])
        ds = np.array([b[c][1] - R[(a,) + c][1] for c in cs])
        diffs[a] = (cs, dl, ds)
    for a in sorted(have, key=lambda a: -diffs[a][1].mean()):
        cs, dl, ds = diffs[a]
        lb, lw = int((dl > 1).sum()), int((dl < -1).sum())
        won = sum(R[(a,) + c][2] for c in cs)
        wiped = sum(R[(a,) + c][3] for c in cs)
        spec = ",".join(f"{k}={x}" for k, x in zip(dials, lv[a]) if x != baselv[dials.index(k)]) or "(as the plan)"
        print(f"  {a:4s} {spec:58s} life {dl.mean():+6.0f} s ({lb}/{lw}, p {sign_p(lb, lw):.3f})  slime {ds.mean():+.3f}  won {won} wiped {wiped}")

    cols = [(d, x) for j, d in enumerate(dials) for x in sorted({lv[a][j] for a in have} - {baselv[j]})]
    X = np.array([[1.0 if lv[a][dials.index(d)] == x else 0.0 for d, x in cols] for a in have])

    def fit(sample):
        yl, ys, wt = [], [], []
        for a in have:
            idx = [c for c in sample if (a,) + c in R]
            yl.append(np.mean([R[(a,) + c][0] - b[c][0] for c in idx]) if idx else 0.0)
            ys.append(np.mean([b[c][1] - R[(a,) + c][1] for c in idx]) if idx else 0.0)
            wt.append(len(idx))
        W = np.sqrt(np.array(wt, float))[:, None]
        A = (X * W).T @ (X * W) + 1e-3 * np.eye(X.shape[1])
        return (np.linalg.solve(A, (X * W).T @ (np.array(yl)[:, None] * W))[:, 0],
                np.linalg.solve(A, (X * W).T @ (np.array(ys)[:, None] * W))[:, 0])

    bl, bsl = fit(cells)
    rng = np.random.default_rng(1)
    boot = [fit([cells[i] for i in rng.integers(0, len(cells), len(cells))]) for _ in range(200)]
    sel, ses = np.std([x[0] for x in boot], 0), np.std([x[1] for x in boot], 0)
    print("each dial level against the plan's (main effect, se): life s, slime cut more")
    for j, (d, x) in enumerate(cols):
        print(f"  {d + '=' + x:14s} (plan {baselv[dials.index(d)]:5s}) {bl[j]:+6.0f} ({sel[j]:3.0f})  slime {bsl[j]:+.3f} ({ses[j]:.3f})")
    sure = {(d, x) for j, (d, x) in enumerate(cols) if bl[j] > 2 * sel[j] or bsl[j] > 2 * ses[j]}
    opts = [[baselv[j]] + sorted(x for d, x in sure if d == dials[j]) for j in range(len(dials))]
    best = []
    for combo in itertools.product(*opts):
        v = np.array([1.0 if combo[dials.index(d)] == x else 0.0 for d, x in cols])
        if float(v @ bsl) >= 0:
            best.append((float(v @ bl), float(v @ bsl), combo))
    best.sort(key=lambda r: -r[0])
    print("best combinations by the main effects (levels 2 se past the plan's), slime no worse:")
    for l, s, combo in best[:5]:
        spec = ",".join(f"{d}={x}" for d, x in zip(dials, combo) if x != baselv[dials.index(d)]) or "(the plan)"
        print(f"  {spec:58s} life {l:+.0f} s, slime {s:+.3f}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 2:
        sys.exit(__doc__)
    main(a[0], a[1], a[2] if len(a) > 2 else "7-8", a[3] if len(a) > 3 else "main")
