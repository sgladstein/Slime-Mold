"""LAB (12-09, phase 1 of the slime-fight roadmap): an arms batch read from its job logs.

    python3 research/fun/arms_joblog.py LOG...    # the shards' job logs (gh api .../actions/jobs/ID/logs)

The artifacts cannot be fetched from the cloud sessions, so the lab's arms.yml echoes each game's attack
lines as `PLOG arm=A depth=D seed=S <line>` beside its `ARMS arm=A ... league ...` row. Per game: outcome
and length, waves (front lines; big = 500 or more lunging), first wave, gaps, the second half's median gap
over the first half's (the pass line: 0.6 or less, over all waves and over big ones), soldiers fell (all,
fell_end; to the front by the `by=` tags), slime at 2:30 and 5:00 (`at150`, `at300`), the bot's dodges. A sum an arm.
"""
import os, re, sys, statistics as st
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse import kv, num
from fight_readout import blame

BIG = 500
STAMP = re.compile(r'^\S+Z ')


def ratio(w, T):
    g1 = [b - a for a, b in zip(w, w[1:]) if b <= T / 2]
    g2 = [b - a for a, b in zip(w, w[1:]) if a >= T / 2]
    return st.median(g2) / st.median(g1) if g1 and g2 else None


def read(paths):
    games = {}
    for p in paths:
        for line in open(p, errors='replace'):
            line = STAMP.sub('', line.rstrip('\n'))
            if line.startswith('PLOG '):
                w = line.split()
                h = kv(w[1:4])
                g = games.setdefault((h['arm'], int(h['seed'])), {'lines': [], 'row': None})
                g['lines'].append(w[4:])
            elif line.startswith('ARMS arm=') and ' league ' in line:
                h = kv(line.split())
                g = games.setdefault((h['arm'], int(h['seed'])), {'lines': [], 'row': None})
                g['row'] = h
    return games


def game(g):
    row = g['row'] or {}
    T = num(row.get('secs'), 0)
    fronts, fell, beaten = [], 0, 0
    ffront = 0
    for w in g['lines']:
        d = kv(w[1:])
        if w[0] == 'front':
            fronts.append((num(d['t'], 0), num(d.get('most'), 0)))
        elif w[0] == 'beaten':
            beaten += 1
        elif w[0] == 'fell':
            n = sum(int(num(d.get(k), 0)) for k in ('bitten', 'burned', 'starfall')) or len([a for a in d.get('at', '').split(';') if a])
            fell += n
            if blame(d.get('by')) == 'front':
                ffront += n
    fronts.sort()
    allw = [t for t, _ in fronts]
    big = [t for t, m in fronts if m >= BIG]
    return dict(out=row.get('how', '?'), won=row.get('won'), T=T, n=len(allw), nbig=len(big), first=allw[0] if allw else None,
                firstbig=big[0] if big else None, gaps=[round(b - a) for a, b in zip(allw, allw[1:])], r=ratio(allw, T),
                rbig=ratio(big, T), fell_end=int(num(row.get('fell_end'), 0)), fell=fell, ffront=ffront, beaten=beaten,
                m300=mark(row.get('at300')), m150=mark(row.get('at150')), peak=num(row.get('peak_mould'), 0), dodged=row.get('dodged', '-'),
                most=[int(m) for _, m in fronts])


def mark(v):
    """The slime at an `atNNN=killed/mould/alive` mark, or None."""
    try:
        return int(v.split('/')[1])
    except (AttributeError, IndexError, ValueError):
        return None


def fmt(x, f='{:.2f}'):
    return '-' if x is None else f.format(x)


def main(paths):
    games = read(paths)
    arms = {}
    for (arm, seed), g in games.items():
        arms.setdefault(arm, []).append((seed, game(g)))
    for arm in sorted(arms):
        gs = sorted(arms[arm])
        print(f'== {arm}')
        for seed, g in gs:
            print(f"  seed {seed}: {g['out']} won={g['won']} {g['T']:.0f}s waves {g['n']} (big {g['nbig']}) first {fmt(g['first'], '{:.0f}')} "
                  f"gaps {g['gaps']} ratio {fmt(g['r'])} big {fmt(g['rbig'])} fell_end {g['fell_end']} (front {g['ffront']}) "
                  f"beaten {g['beaten']} slime 2:30 {g['m150']} 5:00 {g['m300']} peak {g['peak']:.0f} dodged {g['dodged']} most {g['most']}")
        s = lambda k: sum(g[k] for _, g in gs)
        ok = sum(1 for _, g in gs if g['r'] is not None and g['r'] <= 0.6)
        okb = sum(1 for _, g in gs if g['rbig'] is not None and g['rbig'] <= 0.6)
        early = sum(1 for _, g in gs if g['first'] is not None and g['first'] < 120)
        print(f"  sum: waves {s('n')} (big {s('nbig')}), speed-up {ok}/{len(gs)} (big {okb}), first before 2:00 {early}, "
              f"fell_end {s('fell_end')} (front {s('ffront')}), slime 5:00 mean {st.mean([g['m300'] for _, g in gs if g['m300'] is not None] or [0]):.0f}, lost {sum(1 for _, g in gs if g['out'] == 'lost')}")


if __name__ == '__main__':
    main(sys.argv[1:])
