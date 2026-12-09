"""LAB (12-09, phase 1 of the slime-fight roadmap): the arms batch's play logs, a row a game and a sum an arm.

    python3 research/fun/arms_waves.py DIR    # DIR holds plogs/ARM-DEPTH-SEED/league-*.txt (the arms artifacts)

Per game: outcome and length, waves (front lines), first wave, the gaps, the second half's median gap over the
first half's (the phase 1 pass line: 0.6 or less), soldiers that fell to the front and in all, waves beaten,
the slime's peak, and the share of waves whose middle was within 40 cells of a pump standing then.
"""
import os, sys, glob, statistics as st
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse import parse, num
from fight_readout import blame, deaths


def game(path):
    R = parse(path)
    ts = sorted(R['sec'])
    if not ts:
        return None
    T = ts[-1]
    end = R['end'] or ''
    out = 'won' if 'Goal met' in end else ('lost' if 'last soldier fell' in end or 'wiped' in end.lower() else 'open')
    fr = [(num(f['t'], 0), num(f.get('most'), 0), f.get('at', '0,0')) for f in R['fronts']]
    w = [t for t, _, _ in fr]
    gaps = [b - a for a, b in zip(w, w[1:])]
    g1 = [b - a for a, b in zip(w, w[1:]) if b <= T / 2]
    g2 = [b - a for a, b in zip(w, w[1:]) if a >= T / 2]
    ratio = st.median(g2) / st.median(g1) if g1 and g2 else None
    fell = sum(deaths(d) for d in R['fell'])
    ffront = sum(deaths(d) for d in R['fell'] if blame(d.get('by')) == 'front')
    peak = max(num(R['sec'][t]['mould'], 0) for t in ts)
    return dict(out=out, T=T, n=len(w), first=w[0] if w else None, gaps=gaps, ratio=ratio, fell=fell, ffront=ffront,
                beaten=len(R['beaten']), peak=peak, most=[m for _, m, _ in fr])


def main(d):
    rows = {}
    for p in sorted(glob.glob(os.path.join(d, '**', 'plogs', '*', 'league-*.txt'), recursive=True)):
        tag = os.path.basename(os.path.dirname(p))
        arm, depth, seed = tag.rsplit('-', 2)
        g = game(p)
        if g:
            rows.setdefault(arm, []).append((int(seed), g))
    for arm, gs in rows.items():
        print(f'== {arm}')
        for seed, g in sorted(gs):
            r = '-' if g['ratio'] is None else f"{g['ratio']:.2f}"
            first = '-' if g['first'] is None else f"{g['first']:.0f}"
            print(f"  seed {seed}: {g['out']} {g['T']:.0f}s waves {g['n']} first {first} gaps {[round(x) for x in g['gaps']]} "
                  f"ratio {r} fell {g['fell']} (front {g['ffront']}) beaten {g['beaten']} peak {g['peak']:.0f} most {[int(m) for m in g['most']]}")
        ok = sum(1 for _, g in gs if g['ratio'] is not None and g['ratio'] <= 0.6)
        print(f"  sum: waves {sum(g['n'] for _, g in gs)}, speed-up games {ok}/{len(gs)}, fell {sum(g['fell'] for _, g in gs)} "
              f"(front {sum(g['ffront'] for _, g in gs)}), lost {sum(1 for _, g in gs if g['out'] == 'lost')}, "
              f"peak mean {st.mean(g['peak'] for _, g in gs):.0f}")


if __name__ == '__main__':
    main(sys.argv[1])
