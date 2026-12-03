#!/usr/bin/env python3
"""The signal check of the squad-health label (12-02, the audit of the bot's
training labels: a label is trained on only when repeats of a branch agree
at r 0.6 or more and the choice explains at least half its variance).

Reads a drill's `branch-squad` lines (league/saves.rs, REPS of 2 or more).
A branch scores minus the health its squad lost by +W s, in soldiers (the
squad's health at the start over its size), less C soldiers a second its
time with slime in reach falls below 0.8 of the moment's best
alternative's (as `learn_moves.py --hurt`). It prints how well repeats
agree, the choice's share of the variance, the best alternative picked on
one repeat and judged on the others against the plan (`-`), and each fixed
alternative against the plan.

On the GTX 1070 about half of the branches repeat exactly (the GPU's sums
come out in the same order), which would flatter the agreement; the second
block counts only moments where most alternatives' first two repeats
differ, so the repeat there is a real perturbation of the game.

moves7 (8184b0e1, 149 moments of steps 5-8, REPS=3, cells one range out
held 10 s): at +20 s r 0.95 over all, 0.88 where repeats differ (70
moments); the best move picked on one repeat keeps +0.77 soldiers a moment
on the others. The win-chance label on moves5 agreed at r 0.37.

    python3 -I research/drills/hurt_repeats.py DRILL_ROWS [W=20] [C=0.2]
"""
import math
import re
import sys
from collections import defaultdict

import numpy as np


def sign_p(a, b):
    a, b = int(a), int(b)
    n = a + b
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(min(a, b) + 1)) / 2 ** n) if n else 1.0


def read(path, w):
    """(game and save, at) -> alt -> rep -> (lost in soldiers, s in reach)."""
    i = {10: 0, 20: 1, 30: 2}[w]
    raw = defaultdict(lambda: defaultdict(dict))
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.replace("\x00", "").lstrip("﻿")
        if "branch-squad" not in line:
            continue
        head, rest = line.split("branch-squad", 1)
        kv = dict(re.findall(r"(\w+)=(\S+)", rest))
        alt = re.search(r"alt=(\S+)", rest)[1]
        h, r = kv["hurt"].split("/")[i], kv["reach"].split("/")[i]
        if "-" in (h, r):
            continue
        per = float(kv["hp"]) / max(int(kv["n"]), 1)
        if per <= 0:
            continue  # no squad at the save (wiped): nothing to lose
        raw[(head.strip(), kv["at"])][alt][int(kv["rep"])] = (float(h) / per, float(r))
    return raw


def matrices(raw, c):
    """Per moment: (alts, scores alt x rep, whether the first two reps differ a alt)."""
    out = []
    for v in raw.values():
        if "-" not in v or len(v) < 3:
            continue
        reps = sorted(set.intersection(*[set(x) for x in v.values()]))
        if len(reps) < 2:
            continue
        alts = sorted(v)
        S = np.zeros((len(alts), len(reps)))
        for j, rp in enumerate(reps):
            best = max(v[a][rp][1] for a in alts)
            for k, a in enumerate(alts):
                h, r = v[a][rp]
                S[k, j] = -h - c * max(0.0, 0.8 * best - r)
        differ = [abs(v[a][reps[0]][0] - v[a][reps[1]][0]) > 1e-6 for a in alts]
        out.append((alts, S, differ))
    return out


def agree(ms):
    """r of rep 0 against the rest's mean (centred a moment), the choice's
    share of variance, and the best alt on one rep judged on the others."""
    xs, ys, own, fresh = [], [], [], []
    move = rep = 0.0
    for alts, S, _ in ms:
        c = S - S.mean()
        xs += list(c[:, 0])
        ys += list(c[:, 1:].mean(1))
        mv = S.mean(1)
        move += ((mv - mv.mean()) ** 2).sum() * S.shape[1]
        rep += ((S - mv[:, None]) ** 2).sum()
        p = alts.index("-")
        for j in range(S.shape[1]):
            o = [x for x in range(S.shape[1]) if x != j]
            b = int(np.argmax(S[:, j]))
            own.append(S[b, j] - S[p, j])
            fresh.append(S[b, o].mean() - S[p, o].mean())
    return np.corrcoef(xs, ys)[0, 1], move / (move + rep), np.mean(own), np.mean(fresh), np.std(fresh) / math.sqrt(len(fresh))


def main(path, w=20, c=0.2):
    ms = matrices(read(path, w), c)
    if not ms:
        sys.exit(f"{path}: no moments with the plan, 3 alternatives and 2 repeats")
    print(f"{len(ms)} moments; score: minus soldiers lost by +{w} s, reach cost {c}")
    for name, sub in (("all", ms), ("repeats differ", [m for m in ms if sum(m[2]) >= 0.8 * len(m[2])])):
        if len(sub) < 5:
            print(f"{name}: {len(sub)} moments, too few")
            continue
        r, share, own, fresh, se = agree(sub)
        print(f"{name}: {len(sub)} moments, repeats agree r {r:.2f}, choice share {share:.2f}; "
              f"best alt +{own:.3f} soldiers on its own repeat, {fresh:+.3f} (se {se:.3f}) on the others")
    d = defaultdict(list)
    for alts, S, _ in ms:
        p = alts.index("-")
        for k, a in enumerate(alts):
            if a != "-":
                d[a].append(S[k].mean() - S[p].mean())
    print("each alternative against the plan (+: fewer lost), better/worse moments:")
    for a, v in sorted(d.items(), key=lambda x: -np.mean(x[1])):
        b, wo = sum(x > 0.05 for x in v), sum(x < -0.05 for x in v)
        print(f"  {a:34s} {np.mean(v):+.3f}  {b}/{wo} (sign p {sign_p(b, wo):.3f})")


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        sys.exit(__doc__)
    main(a[0], int(a[1]) if len(a) > 1 else 20, float(a[2]) if len(a) > 2 else 0.2)
