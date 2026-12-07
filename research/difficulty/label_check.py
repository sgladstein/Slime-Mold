"""Which fight numbers separate the sittings the owner called hard from those he called easy.

    python3 research/difficulty/label_check.py LOG_DIR [--csv OUT.csv]

One row per planet round of 30 s or more (research/fun's metrics plus fixed-window numbers
a bot can also compute: the slime at T over its landing size, soldiers lost by T over
soldiers fielded, kills by T over landing, the share of those kills grown back). Labels come
from his 1-5 rating on the end card where the round has one (1-2 easy, 3 right, 4-5 hard),
else from labels.py. For each number: the AUC of hard against easy (0.5 = no separation, 1 = every
hard round above every easy one), over all planets and over planets 1-2, where both labels
have rounds; and the per-sitting medians. Rounds under 60 s count only in `early`.
"""
import os, sys, csv, statistics as st
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'fun'))
sys.path.insert(0, HERE)
from parse import parse, num
from metrics import metrics, extra
from labels import label_of, WINDOWS


def rating(path):
    """The round's 1-5 rating from the end card (`rate t=T n=N` lines, 2026-12-07; the last
    pick counts), or None."""
    n = None
    for line in open(path, errors='replace'):
        if line.startswith('rate '):
            d = dict(w.split('=', 1) for w in line.split()[1:] if '=' in w)
            n = int(d['n']) if d.get('n', '').isdigit() else n
    return n


def window(R, landed, T):
    """Numbers over the first T seconds, or None when the round ended before T."""
    S = R['sec']
    ts = sorted(t for t in S if t <= T)
    if not ts or ts[-1] < T - 1:
        return None
    mould = num(S[ts[-1]]['mould'], 0)
    sold = [num(S[t]['soldiers'], 0) for t in ts]
    killed = num(S[ts[-1]]['killed'], 0)
    lost = sum(max(0, sold[i - 1] - sold[i]) for i in range(1, len(sold)))
    fielded = sold[0] + sum(max(0, sold[i] - sold[i - 1]) for i in range(1, len(sold)))
    size = mould / landed
    kills = killed / landed
    return dict(size=size, lost=lost / fielded if fielded else 0, kills=kills,
                regrow=(kills - (1 - size)) / kills if kills > 0.05 else None)


def rows(paths):
    out = []
    for p in paths:
        R = parse(p)
        m = metrics(R)
        if not m or m['dur'] < 30:
            continue
        extra(R, m)
        m['rate'] = rating(p)
        # His own 1-5 rating on the end card wins over the sittings' words.
        m['label'] = {1: 'easy', 2: 'easy', 3: 'right', 4: 'hard', 5: 'hard'}.get(m['rate']) or label_of(m['date'], m['step'])
        m['early'] = 1 if m['outcome'] != 'won' and m['dur'] < 120 else 0
        for T in (60, 120, 180):
            w = window(R, m['landed'], T)
            for k in ('size', 'lost', 'kills', 'regrow'):
                m[f'{k}{T}'] = w[k] if w else None
        out.append(m)
    return out


def auc(hi, lo):
    """P(a hard round's number > an easy round's), ties half."""
    if not hi or not lo:
        return None
    s = sum((a > b) + 0.5 * (a == b) for a in hi for b in lo)
    return s / (len(hi) * len(lo))


def boot_ci(hi, lo, n=2000, seed=7):
    import random
    rnd = random.Random(seed)
    v = sorted(auc([rnd.choice(hi) for _ in hi], [rnd.choice(lo) for _ in lo]) for _ in range(n))
    return v[int(0.05 * n)], v[int(0.95 * n)]


KEYS = ['size60', 'size120', 'size180', 'lost60', 'lost120', 'lost180', 'kills120', 'regrow120', 'regrow180',
        'mould60', 'regrow_share', 'treadmill', 'deaths_pm', 'kill_mult', 'peak_ratio', 'kills_pm_landed',
        'macro_pm', 'longest_lull', 'hot_share', 'tail40', 'first_fight', 'early', 'won']


def main(argv):
    out_csv = None
    if '--csv' in argv:
        i = argv.index('--csv'); out_csv = argv[i + 1]; argv = argv[:i] + argv[i + 2:]
    paths = []
    for a in argv:
        paths += [os.path.join(a, f) for f in sorted(os.listdir(a))] if os.path.isdir(a) else [a]
    R = rows(paths)
    for m in R:
        m['won'] = 1 if m['outcome'] == 'won' else 0
        if m.get('regrow_share') is not None:   # a few kills against a big swing reads -255; clip to -1..3
            m['regrow_share'] = max(-1.0, min(3.0, m['regrow_share']))
        if m.get('dur', 0) < 60:   # a quick loss or quit has no fight numbers worth reading
            for k in KEYS:
                if k not in ('early', 'won'):
                    m[k] = None
    lab = [m for m in R if m['label'] in ('hard', 'easy')]
    print(f"rounds {len(R)}; labelled hard {sum(m['label']=='hard' for m in R)}, easy {sum(m['label']=='easy' for m in R)}, "
          f"easy? {sum(m['label']=='easy?' for m in R)}, grind {sum(m['label']=='grind' for m in R)}")
    print(f"\n{'number':16s} {'AUC all':>8s} {'90% CI':>12s} {'n hard/easy':>12s} {'AUC P1-2':>9s} {'n':>7s}   (AUC>0.5: higher when hard)")
    for k in KEYS:
        for scope, sel in (('all', lambda m: True), ('p12', lambda m: m['step'] <= 2)):
            hi = [m[k] for m in lab if m['label'] == 'hard' and sel(m) and m.get(k) is not None]
            lo = [m[k] for m in lab if m['label'] == 'easy' and sel(m) and m.get(k) is not None]
            if scope == 'all':
                a_all, n_all = auc(hi, lo), f'{len(hi)}/{len(lo)}'
                ci = boot_ci(hi, lo) if hi and lo else None
            else:
                a12, n12 = auc(hi, lo), f'{len(hi)}/{len(lo)}'
        f = lambda x: f'{x:.2f}' if x is not None else '-'
        cis = f'[{ci[0]:.2f},{ci[1]:.2f}]' if ci else '-'
        print(f'{k:16s} {f(a_all):>8s} {cis:>12s} {n_all:>12s} {f(a12):>9s} {n12:>7s}')
    # Per sitting
    print('\nPer sitting (rounds of 60 s or more): medians; early and won counts')
    for labl, a, b, planets, words, _ in WINDOWS:
        rs = [m for m in R if m['label'] == labl and a <= m['date'] < b]
        if not rs:
            continue
        med = lambda k: (lambda v: f'{st.median(v):.2f}' if v else '-')([m[k] for m in rs if m.get(k) is not None])
        print(f"{labl:6s} {a[:13]} n={len(rs):2d} planets={''.join(str(p) for p in sorted(set(m['step'] for m in rs)))} regrow={med('regrow_share')} "
              f"peak={med('peak_ratio')} tread={med('treadmill')} size120={med('size120')} dpm={med('deaths_pm')} early={sum(m['early'] for m in rs)} won={sum(m['won'] for m in rs)}")
    if out_csv:
        keys = sorted({k for m in R for k in m})
        with open(out_csv, 'w', newline='') as fh:
            w = csv.DictWriter(fh, fieldnames=keys)
            w.writeheader()
            for m in R:
                w.writerow(m)
    return R


if __name__ == '__main__':
    main(sys.argv[1:])
