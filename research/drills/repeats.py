#!/usr/bin/env python3
"""How much of a move drill's score is the move and how much the repeat
(12-02). A drill run with REPS above 1 plays each branch again from the same
save; on the 1070 the repeats differ. This splits the variance of a branch's
score, the change in P(won) - P(lost) over the branch (`learn.value_model`
fitted on OBS's whole games), into the move's share and the repeat's, and
judges the best move picked on one repeat against the plan on the others.

moves5 (86e50b6d, REPS=3, 52 moments, value fitted on 224 food-slime curve
games): the moves' scores agree between repeats at r 0.37; the move is 37%
of a branch's variance; the best move gains +0.27 a moment judged on its own
repeat and +0.10 (se 0.02) on fresh ones; no fixed move beats the plan.

    python3 -I research/drills/repeats.py DRILL_ROWS OBS_DIR
"""
import os, sys
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from learn import branch_obs, value_model  # noqa: E402


def main(rows, obs):
    V = value_model(obs)
    if V is None:
        sys.exit(f"{obs}: no whole games with both outcomes")
    sc = defaultdict(dict)  # moment -> alt -> [score a repeat]
    for (game, save, at, alt), reps in branch_obs(rows).items():
        v = [V(e["end"]) - V(e["start"]) for _, e in sorted(reps.items()) if "start" in e and "end" in e]
        sc[(game, save, at)][alt] = v
    n = min((len(v) for m in sc.values() for v in m.values()), default=0)
    if n < 2:
        sys.exit("needs a drill with REPS of 2 or more")
    W, B, own, fresh, cors = [], [], [], [], []
    for m in sc.values():
        ok = {a: v[:n] for a, v in m.items() if len(v) >= n}
        if "-" not in ok or len(ok) < 3:
            continue
        M = np.array(list(ok.values()))
        W.append(M.var(axis=1, ddof=1).mean())
        B.append(M.mean(axis=1).var(ddof=1) - W[-1] / n)
        keys = list(ok)
        for r in range(n):
            o = [q for q in range(n) if q != r]
            best = max(keys, key=lambda a: ok[a][r])
            own.append(ok[best][r] - ok["-"][r])
            fresh.append(np.mean([ok[best][q] - ok["-"][q] for q in o]))
            for q in o:
                x, y = M[:, r], M[:, q]
                if q > r and x.std() > 0 and y.std() > 0:
                    cors.append(np.corrcoef(x, y)[0, 1])
    w, b = np.mean(W), max(np.mean(B), 0.0)
    print(f"{len(W)} moments, {n} repeats: repeat var {w:.4g}, move var {b:.4g}, the move's share {b / (b + w):.2f}; repeats agree at r {np.mean(cors):.2f}")
    print(f"best move vs the plan: {np.mean(own):+.4f} on its own repeat, {np.mean(fresh):+.4f} (se {np.std(fresh) / np.sqrt(len(fresh)):.4f}) on fresh ones")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
