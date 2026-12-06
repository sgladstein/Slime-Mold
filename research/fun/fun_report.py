"""The fight metrics for play logs: one row per planet round, or the build eras with tests.

    python3 research/fun/fun_report.py LOG_OR_DIR...            # one row per round
    python3 research/fun/fun_report.py --eras DIR               # eras E1-E5, E5 against E3
    python3 research/fun/fun_report.py --csv OUT.csv LOG_OR_DIR...

The five questions and what each number means: Reports/fun-metrics-2026-12-06/README.md.
Rounds under 30 s are left out (a misclick or a restart); the era medians use rounds of
60 s or more, and early losses count every round of 30 s or more. Endless and the gun
range are not planet rounds and are skipped.
"""
import os, sys, csv, statistics as st
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse import parse, num
from metrics import metrics, extra
from rounds import retakes, tail40
from stats import mwu_p, fisher

# Build eras, from the owner's own words about each stretch of builds (the report's table).
ERAS = [('E1', '2026-11-20T21:00', 'early builds'),
        ('E2', '2026-11-22T00:00', '"holy ... did it get harder"'),
        ('E3', '2026-11-28T12:00', '"still too easy"'),
        ('E4', '2026-12-02T00:00', 'after the raises'),
        ('E5', '9999', '"way harder and less fun"')]


def era_of(date):
    return next(e for e, end, _ in ERAS if date < end)


def ring(vals, r2):
    return sum(vals[r * 7 + c] for r in range(7) for c in range(7) if (r - 3) ** 2 + (c - 3) ** 2 <= r2)


def approaches(R, near_r2=12.25, on_r2=4, walkers=20):
    """Seconds from slime first near a squad to slime on it, per approach.

    The `near` line's 7x7 grid has cells half a gun range wide. Near: more than `walkers`
    within 1.75 gun ranges (3.5 cells) after a second with none there. On: more than
    `walkers` within one gun range (2 cells). Per squad; a gap in its lines resets it.
    """
    by = {}
    for t in sorted(R['near']):
        for d in R['near'][t]:
            g = d.get('g')
            if not g:
                continue
            v = [int(x) for x in g.split(',')]
            if len(v) == 49:
                by.setdefault(d.get('q'), []).append((t, ring(v, near_r2) > walkers, ring(v, on_r2) > walkers))
    out = []
    for rows in by.values():
        clear, start, prev = True, None, None
        for t, near, on in rows:
            if prev is not None and t != prev + 1:
                clear, start = False, None
            if on:
                if start is not None:
                    out.append(t - start)
                clear, start = False, None
            elif near:
                if clear:
                    start = t
                clear = False
            else:
                clear, start = True, None
            prev = t
    return out


def round_metrics(path):
    R = parse(path)
    m = metrics(R)
    if not m or m['dur'] < 30:
        return None
    extra(R, m)
    m['tail40'] = tail40(R, m['landed'])
    lets, gaps = retakes(R)
    m['retakes'] = len(gaps)
    m['retake_med'] = st.median(gaps) if gaps else None
    a = approaches(R) if R['near'] else []
    m['approaches'] = a
    m['approach_med'] = st.median(a) if a else None
    m['early'] = m['outcome'] != 'won' and m['dur'] < 120
    m['era'] = era_of(m['date'])
    return m


def logs(args):
    for a in args:
        if os.path.isdir(a):
            for f in sorted(os.listdir(a)):
                yield os.path.join(a, f)
        else:
            yield a


def pct(x):
    return None if x is None else 100 * x


# Name, field, scale, won rounds only.
ERA_KEYS = [('mould60', 'mould60', 1, False), ('regrow', 'regrow_share', 100, False), ('tread', 'treadmill', 100, False),
            ('lull', 'longest_lull', 1, False), ('fight', 'first_fight', 1, False), ('orders', 'macro_pm', 1, False),
            ('hot', 'hot_share', 100, False), ('burst', 'burst_share', 100, False), ('dpm', 'deaths_pm', 1, False),
            ('tail40', 'tail40', 1, True)]


def vals(rows, field, scale, won):
    return [r[field] * scale for r in rows
            if r['dur'] >= 60 and r.get(field) is not None and (r['outcome'] == 'won' or not won)]


def eras(M):
    by = {e: [m for m in M if m['era'] == e] for e, _, _ in ERAS}
    print('era  n  won  early  ' + '  '.join(f'{k:>16s}' for k, *_ in ERA_KEYS) + '   (median [q1, q3])')
    for e, rows in by.items():
        cells = []
        for k, f, s, w in ERA_KEYS:
            v = vals(rows, f, s, w)
            if len(v) >= 2:
                q = st.quantiles(v, n=4, method='inclusive')
                cells.append(f'{st.median(v):6.1f} [{q[0]:.0f},{q[2]:.0f}]')
            else:
                cells.append('-')
        early = sum(1 for r in rows if r['early'])
        print(f'{e:3s} {len(rows):3d} {sum(1 for r in rows if r["outcome"] == "won"):3d} {early:4d}   ' + '  '.join(f'{c:>16s}' for c in cells))
    # E5 (less fun) against E3 (too easy), Holm over the eleven tests.
    a, b = by['E3'], by['E5']
    tests = [('early', fisher(sum(r['early'] for r in a), len(a) - sum(r['early'] for r in a),
                              sum(r['early'] for r in b), len(b) - sum(r['early'] for r in b)))]
    for k, f, s, w in ERA_KEYS:
        va, vb = vals(a, f, s, w), vals(b, f, s, w)
        if len(va) >= 3 and len(vb) >= 3:
            tests.append((k, mwu_p(va, vb)))
    tests.sort(key=lambda kv: kv[1])
    n = len(tests)
    print(f'\nE5 against E3, {n} tests, Holm at 0.05:')
    alive = True
    for i, (k, p) in enumerate(tests):
        alive = alive and p <= 0.05 / (n - i)
        print(f'  {k:8s} p={p:.5f}  {"survives" if alive else "-"}')
    a = [x for r in by['E5'] for x in r['approaches']]
    if a:
        print(f'\nE5 approach window: {len(a)} approaches, median {st.median(a)} s, '
              f'{sum(1 for x in a if x <= 2) / len(a):.0%} in 2 s or less')


ROW = [('date', 'date', '{}'), ('map', 'map', '{}'), ('outcome', 'outcome', '{}'), ('dur', 'dur', '{:.0f}'),
       ('regrow%', 'regrow_share', 'p'), ('tread%', 'treadmill', 'p'), ('tail40', 'tail40', '{:.0f}'),
       ('retakes', 'retakes', '{}'), ('deaths/min', 'deaths_pm', '{:.2f}'), ('lull', 'longest_lull', '{:.0f}'),
       ('fight%', 'hot_share', 'p'), ('contact%', 'contact_share', 'p'), ('approach', 'approach_med', '{}'),
       ('orders/min', 'macro_pm', '{:.1f}'), ('first_fight', 'first_fight', '{}')]


def fmt(m, key, f):
    v = m.get(key)
    if v is None:
        return '-'
    return f'{100 * v:.0f}' if f == 'p' else f.format(v)


def main(argv):
    out_csv = None
    if '--csv' in argv:
        i = argv.index('--csv')
        out_csv = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    want_eras = '--eras' in argv
    argv = [a for a in argv if a != '--eras']
    M = [m for m in (round_metrics(p) for p in logs(argv)) if m]
    if out_csv:
        keys = sorted({k for m in M for k in m if k != 'approaches'})
        with open(out_csv, 'w', newline='') as fh:
            w = csv.DictWriter(fh, keys, extrasaction='ignore')
            w.writeheader()
            w.writerows(M)
    if want_eras:
        eras(M)
        return
    print('  '.join(h for h, _, _ in ROW))
    for m in M:
        print('  '.join(fmt(m, k, f) for _, k, f in ROW))


if __name__ == '__main__':
    main(sys.argv[1:])
