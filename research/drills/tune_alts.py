#!/usr/bin/env python3
"""Dial sets for a tuning drill (12-03, the RTS research's advice: the bots
that do best learn a few numbers inside a fixed structure, tuned with
paired branches from one save; research/drills/tune_read.py reads the
drill).

Prints `-;SET;SET;...` for moves.sh's MOVES: the plan as is and N sets of
the dials below, each dial's levels used about equally often and shuffled
independently (a balanced random design, so every level is seen with many
partners and tune_read.py can fit each one's main effect). Same N and SEED,
same sets.

    python3 -I research/drills/tune_alts.py [--arms] [N=26] [SEED=1] [DIAL=L1/L2/...]...

With --arms it prints the sets as curve arms instead, `tNN DIALS` a line,
for scripts/pc-curve.ps1 -ArmFile (a whole-game tuning round, read by
research/drills/curve_tune.py).

Default dials, round 1 (12-03): the squad's micro under the commander:
kiting distance (`kite`, 0 off), kiting while falling back (`fallkite`),
the share of range kept on walks (`edge`), the volley's distance
(`standoff`), the squad's spread by need (`spread`), the volley's stance
(`stance`).
"""
import random
import sys

DEFAULT = ["kite=0/0.5/0.7/0.9", "fallkite=0.5/0.7/0.9", "edge=0.5/0.7/0.9/1",
           "standoff=0/0.5", "spread=0/1", "stance=0/1"]


def design(dials, n, seed):
    rng = random.Random(seed)
    for _ in range(1000):
        cols = []
        for d in dials:
            k, v = d.split("=")
            lv = v.split("/")
            col = [lv[i % len(lv)] for i in range(n)]
            rng.shuffle(col)
            cols.append([(k, x) for x in col])
        rows = [",".join(f"{k}={x}" for k, x in r) for r in zip(*cols)]
        if len(set(rows)) == n:
            return rows
    sys.exit("tune_alts: no design without repeats; fewer sets or more levels")


if __name__ == "__main__":
    a = sys.argv[1:]
    arms = "--arms" in a
    a = [x for x in a if x != "--arms"]
    n = int(a[0]) if a else 26
    seed = int(a[1]) if len(a) > 1 else 1
    sets = design(a[2:] or DEFAULT, n, seed)
    if arms:
        print("\n".join(f"t{i + 1:02d} {d}" for i, d in enumerate(sets)))
    else:
        print(";".join(["-"] + sets))
