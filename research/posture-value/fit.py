#!/usr/bin/env python3
"""Which posture wins from where (11-30, bot road map: learn the judgments).

Reads the commander's observation rows from a curve run with the `explore`
arm (`explore=0.2`: on 1 in 5 settled thoughts the posture is drawn evenly
from five, logged with `explored=1`). Those rows are a randomized trial:
the posture taken does not follow the state, so the outcome difference
between postures from like states is the posture's effect, which the
rule-chosen rows cannot give ("won from here" cannot rank actions the logs
never vary, 11-30 review).

Outcome: the slime's change over the next 60 s, -log((m60+100)/(m0+100))
(higher is better), and 1 when the planet was won within 60 s.

A ridge regression per posture on the state's features; judged on a held-out
seed by off-policy value: among held-out explored rows, the mean outcome
where the drawn posture is the model's pick against where it is the rule's
pick (both unbiased, the draw being uniform).

    python3 -I research/posture-value/fit.py DIR... [--won | --value OBS_DIR] [--hold SEED] [--out FILE]
"""
import csv, glob, math, os, sys
import numpy as np

P = ["expand", "fortify", "harvest", "attack", "fallback"]
SC = ["mould", "grow", "kill", "army", "kps", "sites", "pumps", "pressed", "home_mass", "income", "bank", "standing"]
PIPS = {"safe": 0, "fair": 1, "hard": 2}
H = int(os.environ.get("FIT_H", 12))  # thoughts (12: 60 s); FIT_H to try others
# `--won`: the outcome is whether the planet was won (11-30 round two; the
# 60 s slime change of round one moved the bot's postures little and won
# nothing on curve 86b8401d, 58-58).
WON = "--won" in sys.argv
# `--value DIR` (12-02): the outcome is the change in P(won) - P(lost) over
# the H thoughts (research/drills/learn.py `value_model`, fitted on DIR's
# whole games), and at a game's end the outcome itself (won 1, lost -1,
# open 0) less the start's value. The slime's 60 s change (round one) paid
# the commander for attacking: on the food-sized slime (#1052), which
# regrows what the squad kills, it spent 69% of its time in Attack (75% in
# the games it lost) and won 3 or 4 of 34 capped games on steps 5-8.
VALUE = sys.argv[sys.argv.index("--value") + 1] if "--value" in sys.argv else None
_V = None


def value(r):
    global _V
    if _V is None:
        sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "drills"))
        from learn import value_model
        _V = value_model(VALUE)
        if _V is None:
            sys.exit(f"--value {VALUE}: no whole games with both outcomes there")
    return _V(r)


def slog(v):
    return math.copysign(math.log1p(abs(v)), v)


def feats(r):
    x = [float(r["t"]) / 600.0]
    for k in SC:
        x.append(slog(float(r[k] or 0)))
    x.append(float(r["lost"] or 0))
    # No step or pip: the game the bot plays does not tell it them (the
    # slime's size and the kit carry the planet's hardness).
    g = [float(r[f"g{y}{c}"]) for y in range(7) for c in range(7)]
    x.append(math.log1p(sum(g)))
    x.append(math.log1p(sum(g[i] for i in (16, 17, 18, 23, 24, 25, 30, 31, 32))))
    return x


def load(d):
    out = []
    for f in sorted(glob.glob(os.path.join(d, "obs-*.csv"))):
        seed = int(os.path.basename(f).split("-")[2])
        rows = list(csv.DictReader([l for l in open(f) if not l.startswith("#")]))
        if not rows or "explored" not in rows[0]:
            continue
        for i, r in enumerate(rows):
            if r["explored"] != "1" and r["rule"] == r["posture"] and float(r["prob"]) >= 0.999:
                continue  # unsettled: not a choice point
            m0 = float(r["mould"])
            if VALUE:
                last = rows[-1]
                end = 1.0 if last["won"] == "1" else (-1.0 if float(last.get("end") or 600) < 599 else 0.0)
                y = (value(rows[i + H]) if i + H < len(rows) else end) - value(r)
            elif WON:
                y = 1.0 if r["won"] == "1" else 0.0
            elif i + H < len(rows):
                y = -math.log((float(rows[i + H]["mould"]) + 100) / (m0 + 100))
            else:
                y = 3.0 if r["won"] == "1" else -1.0
            out.append((seed, int(r["rule"]), int(r["posture"]), r["explored"] == "1", feats(r), y))
    return out


def ridge(X, y, lam):
    A = X.T @ X + lam * np.eye(X.shape[1])
    return np.linalg.solve(A, X.T @ y)


def main(a):
    # The data folders: every argument but the options and their values
    # (the --value folder is data only when also given on its own).
    dirs = [d for i, d in enumerate(a) if not d.startswith("--") and (i == 0 or a[i - 1] not in ("--value", "--hold", "--out"))]
    rows = [r for d in dirs if os.path.isdir(d) for r in load(d)]
    seeds = sorted({r[0] for r in rows})
    holds = [int(a[a.index("--hold") + 1])] if "--hold" in a else seeds
    ex = [r for r in rows if r[3] and r[2] < 5 and r[1] < 5]
    print(f"{len(rows)} choice rows, {len(ex)} explored, seeds {seeds}")
    lam = float(os.environ.get("FIT_LAM", 3.0))  # ridge; FIT_LAM to try others
    pool = {"model": [], "rule": [], "any": []}
    for hold in holds:
        tr = [r for r in ex if r[0] != hold]
        te = [r for r in ex if r[0] == hold]
        X = np.array([r[4] for r in tr]); mu, sd = X.mean(0), X.std(0) + 1e-6
        W = []
        for k in range(5):
            s = [r for r in tr if r[2] == k]
            Xk = np.c_[(np.array([r[4] for r in s]) - mu) / sd, np.ones(len(s))]
            W.append(ridge(Xk, np.array([r[5] for r in s]), lam))
        def pick(x):
            z = np.r_[(np.array(x) - mu) / sd, 1.0]
            return int(np.argmax([z @ w for w in W]))
        mine = [r[5] for r in te if r[2] == pick(r[4])]
        rule = [r[5] for r in te if r[2] == r[1]]
        alls = [r[5] for r in te]
        picks = [pick(r[4]) for r in te]
        share = [picks.count(k) / max(len(picks), 1) for k in range(5)]
        pool["model"] += mine; pool["rule"] += rule; pool["any"] += alls
        print(f"hold {hold}: model's pick {np.mean(mine):+.3f} (n {len(mine)}), rule's pick {np.mean(rule):+.3f} (n {len(rule)}), any {np.mean(alls):+.3f}; model picks " + " ".join(f"{P[k]} {share[k]:.2f}" for k in range(5)))
    if len(holds) > 1:
        # Every hold's rows together (12-02: on explore3's 9 seeds a hold
        # has 10 to 25 rows a side, too few to read alone).
        rs = [r[1] for r in ex]
        print("pooled: " + ", ".join(f"{k} {np.mean(v):+.3f} (se {np.std(v) / np.sqrt(max(len(v), 1)):.3f}, n {len(v)})" for k, v in pool.items())
              + "; the rule picks " + " ".join(f"{P[k]} {rs.count(k) / max(len(rs), 1):.2f}" for k in range(5)))
    if "--out" in a:
        X = np.array([r[4] for r in ex]); mu, sd = X.mean(0), X.std(0) + 1e-6
        with open(a[a.index("--out") + 1], "w") as f:
            f.write(" ".join(f"{v:.6g}" for v in mu) + "\n" + " ".join(f"{v:.6g}" for v in sd) + "\n")
            for k in range(5):
                s = [r for r in ex if r[2] == k]
                Xk = np.c_[(np.array([r[4] for r in s]) - mu) / sd, np.ones(len(s))]
                f.write(" ".join(f"{v:.6g}" for v in ridge(Xk, np.array([r[5] for r in s]), lam)) + "\n")


if __name__ == "__main__":
    main(sys.argv[1:])
