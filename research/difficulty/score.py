"""The per-planet difficulty score from fixed-hand bot games, checked against his calls.

    python3 research/difficulty/score.py OUT_DIR... [--hand greedy] [--upto 240]

Score (0-100) of one 240 s game of the `greedy` hand on a planet:
    D = 50 * bite + 50 * grow
    bite = soldiers lost over soldiers fielded (1 when the squad is wiped)
    grow = the share of the squad's kills the slime grew back, clipped to 0..1 (1 when wiped:
           nothing it killed stuck)
A planet's score is the mean over its games. Prints each game, the mean per build, and the
AUC of hard against easy builds' games (labels.py BUILDS).
"""
import os, sys, statistics as st
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from bot_read import games
from labels import BUILDS


def score(g):
    bite = g['lost']
    grow = 1.0 if g['wiped'] else min(1.0, max(0.0, g['regrow'] if g['regrow'] is not None else 0.0))
    return 50 * bite + 50 * grow, bite, grow


def auc(hi, lo):
    return sum((a > b) + 0.5 * (a == b) for a in hi for b in lo) / (len(hi) * len(lo)) if hi and lo else None


def main(argv):
    hand = 'greedy'
    if '--hand' in argv:
        i = argv.index('--hand'); hand = argv[i + 1]; argv = argv[:i] + argv[i + 2:]
    upto = 240
    if '--upto' in argv:
        i = argv.index('--upto'); upto = int(argv[i + 1]); argv = argv[:i] + argv[i + 2:]
    G = [g for g in games(argv, upto) if g['hand'] == hand]
    by = {}
    for g in G:
        g['D'], g['bite'], g['grow'] = score(g)
        by.setdefault(g['commit'], []).append(g)
    order = sorted(by, key=lambda c: (['hard', 'easy', 'easy?', 'grind', 'unplayed'].index(BUILDS.get(c, 'unplayed')), c))
    for c in order:
        gs = sorted(by[c], key=lambda g: (len(g['run']) < 4, g['run'], g['step']))
        cells = ' '.join(f"{g['run'][-4:]}:{g['step']}={g['D']:.0f}" + ('w' if g['wiped'] else '') for g in gs)
        print(f"{c} {BUILDS.get(c, '?'):8s} mean D={st.mean(g['D'] for g in gs):5.1f}  bite={st.mean(g['bite'] for g in gs):.2f} grow={st.mean(g['grow'] for g in gs):.2f}  n={len(gs):2d}  {cells}")
    for name, sel in (('his maps', lambda g: len(g['run']) > 4), ('shared maps', lambda g: len(g['run']) <= 4), ('all', lambda g: True)):
        hi = [g['D'] for g in G if BUILDS.get(g['commit']) == 'hard' and sel(g)]
        lo = [g['D'] for g in G if BUILDS.get(g['commit']) == 'easy' and sel(g)]
        bh = [st.mean(g['D'] for g in by[c] if sel(g)) for c in by if BUILDS.get(c) == 'hard' and any(sel(g) for g in by[c])]
        bl = [st.mean(g['D'] for g in by[c] if sel(g)) for c in by if BUILDS.get(c) == 'easy' and any(sel(g) for g in by[c])]
        a, b = auc(hi, lo), auc(bh, bl)
        fa = lambda x: '-' if x is None else f'{x:.2f}'
        print(f"{name:12s} games hard/easy {len(hi)}/{len(lo)} AUC {fa(a)}; builds {len(bh)}/{len(bl)} AUC {fa(b)}"
              f"  (bite alone {fa(auc([g['bite'] for g in G if BUILDS.get(g['commit'])=='hard' and sel(g)], [g['bite'] for g in G if BUILDS.get(g['commit'])=='easy' and sel(g)]))},"
              f" grow alone {fa(auc([g['grow'] for g in G if BUILDS.get(g['commit'])=='hard' and sel(g)], [g['grow'] for g in G if BUILDS.get(g['commit'])=='easy' and sel(g)]))})")


if __name__ == '__main__':
    main(sys.argv[1:])
