#!/usr/bin/env python3
"""The look-ahead bot's choices, read from its games' logs (12-05, the bot
thread: base1 is the look-ahead against the plan at full length; where it
wins, its picks are to be taught to the commander).

An `ahead=` game (`league/saves.rs`, `Ahead::frame`) plays each posture
SECS from a saved moment and goes on with the best one; each choice prints

    league-ahead at=T pick=P value=V alts=NAME:DV:DSLIME:LOST/... wall=W

DV the change in `value` (the log of the squad's strength over the
slime's) over the branch, or `won` / `lost`. `-` is the plan's own choice,
so each line says what the plan would have got and what the best posture
got from the same moment. With `LARDER_OBS` set, a second line

    league-ahead-obs at=T pick=P row=<think::obs_header's columns>

gives what the commander saw then, and the chooser below is fitted on it.

What this prints:
- per game: choices, how often the pick was not the plan's, the summed gain
  of the pick over the plan (`-`) over its branches, and the game's end;
- per posture: how often it was best and its mean gain over the plan;
- by game time and by planet (step, pip): where the plan leaves the most;
- with obs rows: a ridge chooser per posture (`learn.py`'s, on the same
  features), held out by game, against the plan as is and the best fixed
  posture. Build a chooser into the commander only if it beats both on
  held-out games.

    python3 -I research/drills/ahead_read.py GAMES_DIR_OR_FILES... [--won 1.0]

GAMES_DIR: a pc-curve run's `obs/<sha8>-<name>/games/` (the `.out` files
of the `ahead` arm; the `main` arm's carry no `league-ahead` lines).
"""
import glob, math, os, re, sys
from collections import defaultdict
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", "posture-value"), HERE]  # run with -I: no script dir on the path
from fit import feats, ridge  # noqa: E402
from learn import COLS  # noqa: E402

# A branch that won or lost the planet, in `value` units (a won planet is
# worth more than any open branch's change; `rank` in saves.rs puts it over
# all of them).
WON = float(sys.argv[sys.argv.index("--won") + 1]) if "--won" in sys.argv else 1.0
AHEAD = re.compile(r"league-ahead at=(\d+) pick=(\S+) value=(-?[\d.]+) alts=(\S+)")
OBS = re.compile(r"league-ahead-obs at=(\d+) pick=(\S+) row=(\S+)")
GAME = re.compile(r"(\d+)-(\d+)-([a-z]+)")


def dv(s):
    return WON if s == "won" else (-WON if s == "lost" else float(s))


def read(path):
    """One game's choices: [{at, pick, value, alts: {name: (dv, dslime, lost)}, row}]
    and its league line's numbers."""
    ch, obs, end = [], {}, {}
    for l in open(path, encoding="utf-8-sig", errors="replace"):
        m = AHEAD.search(l)
        if m:
            alts = {}
            for a in m[4].split("/"):
                name, v, ds, lost = a.rsplit(":", 3)
                alts[name] = (dv(v), float(ds), float(lost))
            ch.append({"at": int(m[1]), "pick": m[2], "value": float(m[3]), "alts": alts})
            continue
        m = OBS.search(l)
        if m:
            obs[int(m[1])] = dict(zip(COLS, m[3].split(",")))
            continue
        if l.startswith("league plan="):
            end = dict(re.findall(r" (\w+)=(\S+)", l))
    for c in ch:
        c["row"] = obs.get(c["at"])
    return ch, end


def files(args):
    out = []
    for a in args:
        out += sorted(glob.glob(os.path.join(a, "*.out"))) if os.path.isdir(a) else [a]
    return out


def main(args):
    games = {}
    for f in files(args):
        ch, end = read(f)
        if ch:
            m = GAME.search(os.path.basename(f))
            games[m[0] if m else os.path.basename(f)] = (ch, end)
    if not games:
        print("no league-ahead lines")
        return
    alts = sorted({a for ch, _ in games.values() for c in ch for a in c["alts"]}, key=lambda s: (s != "-", s))
    print(f"{len(games)} games, {sum(len(ch) for ch, _ in games.values())} choices; alternatives {', '.join(alts)}; won/lost branch = {WON:+.1f}")
    print("\ngame        choices  not-plan  gain-over-plan  end")
    for k, (ch, end) in sorted(games.items()):
        gain = sum(c["alts"][c["pick"]][0] - c["alts"]["-"][0] for c in ch if "-" in c["alts"])
        off = sum(c["pick"] != "-" for c in ch)
        print(f"{k:<11} {len(ch):>7}  {off:>8}  {gain:>+14.2f}  {end.get('how', '?')} {end.get('secs', '?')} s, alive {end.get('alive', '?')}")
    every = [(k, c) for k, (ch, _) in games.items() for c in ch if "-" in c["alts"]]
    best = defaultdict(int)
    for _, c in every:
        best[c["pick"]] += 1
    print("\nposture   picked  mean gain over plan (all choices)  when picked")
    for a in alts:
        g = [c["alts"][a][0] - c["alts"]["-"][0] for _, c in every if a in c["alts"]]
        gp = [c["alts"][a][0] - c["alts"]["-"][0] for _, c in every if c["pick"] == a]
        print(f"{a:<9} {best[a]:>6}  {np.mean(g):>+33.3f}  {np.mean(gp) if gp else 0:+.3f}")
    print("\ngame time    choices  not-plan  mean gain  picks")
    for lo in range(0, 1800, 120):
        cs = [c for _, c in every if lo <= c["at"] < lo + 120]
        if not cs:
            continue
        pk = defaultdict(int)
        for c in cs:
            pk[c["pick"]] += 1
        gain = np.mean([c["alts"][c["pick"]][0] - c["alts"]["-"][0] for c in cs])
        print(f"{lo:>4}-{lo + 120:<5} {len(cs):>8}  {sum(c['pick'] != '-' for c in cs):>8}  {gain:>+9.3f}  " + " ".join(f"{a}:{pk[a]}" for a in alts if pk[a]))
    print("\nplanet      choices  not-plan  mean gain")
    by = defaultdict(list)
    for k, c in every:
        m = GAME.search(k)
        by[f"{m[1]} {m[3]}" if m else k].append(c)
    for p, cs in sorted(by.items()):
        gain = np.mean([c["alts"][c["pick"]][0] - c["alts"]["-"][0] for c in cs])
        print(f"{p:<11} {len(cs):>7}  {sum(c['pick'] != '-' for c in cs):>8}  {gain:>+9.3f}")
    chooser(games, alts)


def chooser(games, alts):
    """Leave one game out: a ridge per posture on the obs row's features to
    the posture's branch change; pick the best predicted. Scored by the
    held-out choices' actual branch changes."""
    rows = {k: [c for c in ch if c["row"] and all(a in c["alts"] for a in alts)] for k, (ch, _) in games.items()}
    rows = {k: v for k, v in rows.items() if v}
    n = sum(len(v) for v in rows.values())
    if len(rows) < 3:
        print(f"\nchooser: {n} choices with obs rows in {len(rows)} games (run the ahead arm with LARDER_OBS set; 3 games at least)")
        return
    got, base, fixed, oracle = [], [], [], []
    for k in rows:
        train = [c for kk, v in rows.items() if kk != k for c in v]
        w = {}
        for a in alts:
            X = np.array([[1.0] + feats(c["row"]) for c in train])
            y = np.array([c["alts"][a][0] for c in train])
            w[a] = ridge(X, y, 3.0)
        best_fixed = max(alts, key=lambda a: np.mean([c["alts"][a][0] for c in train]))
        for c in rows[k]:
            f = np.array([1.0] + feats(c["row"]))
            pick = max(alts, key=lambda a: f @ w[a])
            got.append(c["alts"][pick][0])
            base.append(c["alts"]["-"][0])
            fixed.append(c["alts"][best_fixed][0])
            oracle.append(max(c["alts"][a][0] for a in alts))
    beats = lambda u, v: (sum(p > q + 1e-9 for p, q in zip(u, v)), sum(q > p + 1e-9 for p, q in zip(u, v)))

    def sign_p(b, w):
        m = b + w
        if m == 0:
            return 1.0
        k = min(b, w)
        return min(1.0, 2 * sum(math.comb(m, i) for i in range(k + 1)) / 2 ** m)

    print(f"\nchooser, held out by game ({n} choices, {len(rows)} games): chooser {np.mean(got):+.3f}, plan as is {np.mean(base):+.3f}, best fixed {np.mean(fixed):+.3f}, best possible {np.mean(oracle):+.3f}")
    b, w = beats(got, base)
    print(f"chooser vs plan as is, choices better/worse: {b}/{w} (sign p {sign_p(b, w):.3f})")
    b, w = beats(got, fixed)
    print(f"chooser vs best fixed, choices better/worse: {b}/{w} (sign p {sign_p(b, w):.3f})")


if __name__ == "__main__":
    a = sys.argv[1:]
    main([x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] != "--won")])
