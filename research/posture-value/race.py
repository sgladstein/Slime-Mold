#!/usr/bin/env python3
"""The food race of a posture drill (12-02, the audit of the bot's training
labels; Scott: "Winning games is way too high level when we are trying to
train specific, micro/tactics level drills").

A posture drill plays saved moments as is (`-`) and with each posture
forced for a while (`force=POSTURE:SECS`), REPS times each, and prints the
commander's obs row at each branch's start and end (`branch-obs`, with the
food-race columns `think::FOOD_RACE`). This reads, for each branch, what
the posture did to the food on both sides over the horizon:

- food:  our food got (`food_got`'s change);
- slime: the walkers the slime's held food carries (`slime_feeds`'s
         change; lower is better: on the food-sized slime its held crystals
         set its size);
- squad: the squad's strength in soldiers (`soldier_eq`'s change);
- held:  the crystals the slime holds (`slime_holds`'s change).

For each part it prints the choice's share of a branch's variance and how
well repeats agree (the audit's signal test: a label is trained on only
when the choice explains at least half of it and repeats agree at r 0.6 or
more), and each posture's mean change against the plan's, so a label can
be built from the parts that carry signal.

    python3 -I research/posture-value/race.py DRILL_ROWS
    (moves.sh with MOVES="-;force=expand:30;force=fortify:30;force=harvest:30;force=attack:30;force=fallback:30")
"""
import os, sys
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "drills"))
from learn import branch_obs  # noqa: E402

PARTS = {
    "food": lambda a, b: float(b["food_got"]) - float(a["food_got"]),
    "slime": lambda a, b: float(b["slime_feeds"]) - float(a["slime_feeds"]),
    "squad": lambda a, b: float(b["soldier_eq"]) - float(a["soldier_eq"]),
    "held": lambda a, b: float(b["slime_holds"]) - float(a["slime_holds"]),
}


def main(rows):
    sc = defaultdict(lambda: defaultdict(dict))  # part -> moment -> alt -> [per repeat]
    for (game, save, at, alt), reps in branch_obs(rows).items():
        for part, f in PARTS.items():
            v = []
            for _, e in sorted(reps.items()):
                if "start" in e and "end" in e and "food_got" in e["start"] and "food_got" in e["end"]:
                    v.append(f(e["start"], e["end"]))
            if v:
                sc[part][(game, save, at)][alt] = v
    if not sc:
        sys.exit(f"{rows}: no branch-obs rows with the food-race columns (a build before them?)")
    for part, ms in sc.items():
        n = min(len(v) for m in ms.values() for v in m.values())
        W, B, cors, d = [], [], [], defaultdict(list)
        for m in ms.values():
            ok = {a: v[:n] for a, v in m.items() if len(v) >= n}
            if "-" not in ok or len(ok) < 3:
                continue
            M = np.array(list(ok.values()))
            if n > 1:
                W.append(M.var(axis=1, ddof=1).mean())
                B.append(M.mean(axis=1).var(ddof=1) - W[-1] / n)
                for r in range(n):
                    for q in range(r + 1, n):
                        if M[:, r].std() > 0 and M[:, q].std() > 0:
                            cors.append(np.corrcoef(M[:, r], M[:, q])[0, 1])
            for a, v in ok.items():
                if a != "-":
                    d[a].append(np.mean(v) - np.mean(ok["-"]))
        sig = ""
        if W:
            w, b = np.mean(W), max(np.mean(B), 0.0)
            sig = f"choice share {b / (b + w):.2f}, repeats agree r {np.mean(cors):.2f}" if b + w > 0 else "no variance"
        print(f"{part}: {len(ms)} moments, {n} repeats; {sig}")
        for a, v in sorted(d.items()):
            print(f"  {a:22s} vs the plan {np.mean(v):+9.2f} (better/worse {sum(x > 0 for x in v)}/{sum(x < 0 for x in v)})")


if __name__ == "__main__":
    main(sys.argv[1])
