"""The fight readout for a play log (the slime-fight roadmap's phase 0, 2026-12-09).

    python3 research/fun/fight_readout.py LOG...            # one readout a log, as Markdown
    python3 research/fun/fight_readout.py --out DIR LOG...  # each to DIR/NAME.md as well

For each planet round: the fun report's numbers (Reports/fun-metrics-2026-12-06/README.md), a row
for each wave of the biting front (`front` lines: when it lunged, the most walkers lunging at once,
the soldiers that fell to it, the slime the guns killed in the 30 s after, whether it was beaten and
dropped a core), the raids the same way, the soldiers that fell by attack (the `by=` tags on `fell`
lines, each death given to the nearest attack live then), the roadmap's phase 1 numbers, and the
orders by kind. The play log does not record when a wave massed, only when it lunged.

A death is the front's when its `by=` names `front`; the nearest of the tags that carry a distance
wins, then `strikers`, `cornered`, `surge`, in that order. Logs before 12-09 have no `by=` (all
`untagged`) and no `front` lines.
"""
import os, sys, statistics as st
from collections import Counter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse import parse, num
from fun_report import round_metrics, logs

# The fun report's numbers, as its row names them, then the ones behind the five questions.
NUMBERS = [('outcome', 'outcome', '{}'), ('length (s)', 'dur', '{:.0f}'), ('slime at landing', 'landed', '{:.0f}'),
           ('peak / landing', 'peak_ratio', '{:.2f}'), ('kills / landing', 'kill_mult', '{:.2f}'),
           ('regrowth share', 'regrow_share', 'p'), ('treadmill', 'treadmill', 'p'), ('tail under 40% (s)', 'tail40', '{:.0f}'),
           ('retakes', 'retakes', '{}'), ('deaths a minute', 'deaths_pm', '{:.2f}'), ('longest lull (s)', 'longest_lull', '{:.0f}'),
           ('fighting share', 'hot_share', 'p'), ('burst share', 'burst_share', 'p'), ('contact share', 'contact_share', 'p'),
           ('approach median (s)', 'approach_med', '{}'), ('warning median (s)', 'warn_median', '{}'),
           ('orders a minute', 'macro_pm', '{:.1f}'), ('first fight (s)', 'first_fight', '{}'), ('slime at 1:00 / landing', 'mould60', '{:.2f}')]

ORDER = ['front', 'raid', 'wave', 'hunted', 'fruit', 'strikers', 'cornered', 'surge']


def fmt(v, f):
    if v is None:
        return '-'
    return f'{100 * v:.0f}%' if f == 'p' else f.format(v)


def clock(t):
    t = int(round(t))
    return f'{t // 60}:{t % 60:02d}'


def deaths(d):
    """Soldiers in one `fell` line."""
    return sum(int(num(d.get(k), 0)) for k in ('bitten', 'burned', 'starfall')) or len([a for a in d.get('at', '').split(';') if a])


def blame(by):
    """The one attack a death is given to, from its `by=` tag."""
    if by is None:
        return 'untagged'
    near, rest = None, []
    for tag in by.split(','):
        k, _, dist = tag.partition(':')
        if dist and k in ORDER:
            d = num(dist, 1e9)
            if near is None or d < near[1]:
                near = (k, d)
        elif k in ORDER:
            rest.append(k)
    if near:
        return near[0]
    for k in ('strikers', 'cornered', 'surge'):
        if k in rest:
            return k
    return 'none'


def killed_between(R, a, b):
    ts = sorted(R['sec'])
    at = lambda t: num(R['sec'][max([x for x in ts if x <= t] or ts[:1])]['killed'], 0)
    return at(b) - at(a)


def soldiers_at(R, t):
    ts = sorted(R['sec'])
    return int(num(R['sec'][max([x for x in ts if x <= t] or ts[:1])]['soldiers'], 0))


def mould_at(R, t):
    ts = sorted(R['sec'])
    return num(R['sec'][max([x for x in ts if x <= t] or ts[:1])]['mould'], 0)


def readout(path):
    R = parse(path)
    m = round_metrics(path)
    if not m:
        return None
    h = R.get('head', {})
    out = [f"## {os.path.basename(path)}", '',
           f"{h.get('map', '?')}, step {h.get('planet', '?')}, {h.get('tier', '?')}, build {h.get('build', '?')}"
           + (f", bot `{h['bot']}`" if 'bot' in h else '') + f": **{m['outcome']}** at {clock(m['dur'])}.", '']
    # Each death, given to one attack.
    falls = []
    for d in R['fell']:
        t = num(d.get('t'), 0)
        falls.append((t, deaths(d), blame(d.get('by')), d.get('by')))
    # The front's waves and the raids, in time order, each taking the beaten lines after it.
    events = [('front', num(f['t'], 0), f) for f in R['fronts']] + [('raid', num(r['t'], 0), r) for r in R['raids']]
    events.sort(key=lambda e: e[1])
    beaten_by = {}
    for b in R['beaten']:
        tb = num(b['t'], 0)
        before = [i for i, e in enumerate(events) if e[1] <= tb]
        if before:
            beaten_by.setdefault(before[-1], 0)
            beaten_by[before[-1]] += 1
    out += ['### The biting front', '']
    fronts = [(i, e) for i, e in enumerate(events) if e[0] == 'front']
    if fronts:
        out += ['| Wave | Lunged | Gap (s) | Most lunging | Soldiers fell to it | Soldiers then / 30 s on | Slime killed in 30 s | Beaten (core) |',
                '|---|---|---|---|---|---|---|---|']
        prev = None
        for n, (i, (_, t, f)) in enumerate(fronts):
            nxt = fronts[n + 1][1][1] if n + 1 < len(fronts) else 1e9
            fell = sum(k for (tf, k, who, _) in falls if who == 'front' and t - 1 <= tf < min(nxt, t + 45))
            gap = '-' if prev is None else f'{t - prev:.0f}'
            out.append(f"| {n + 1} | {clock(t)} | {gap} | {f.get('most', '?')} | {fell} | {soldiers_at(R, t)} / {soldiers_at(R, t + 30)} "
                       f"| {killed_between(R, t, t + 30):.0f} | {'yes' if beaten_by.get(i) else 'no'} |")
            prev = t
    else:
        out.append('No wave lunged (no `front` lines: the front is off, or the log is older than 12-09).')
    raids = [(i, e) for i, e in enumerate(events) if e[0] == 'raid']
    if raids:
        out += ['', '### Raids', '', '| Raid | Sent | Size | Soldiers fell to it | Beaten (core) |', '|---|---|---|---|---|']
        for n, (i, (_, t, r)) in enumerate(raids):
            nxt = raids[n + 1][1][1] if n + 1 < len(raids) else 1e9
            fell = sum(k for (tf, k, who, _) in falls if who == 'raid' and t - 1 <= tf < min(nxt, t + 90))
            out.append(f"| {n + 1} | {clock(t)} | {r.get('size', '?')} | {fell} | {'yes' if beaten_by.get(i) else 'no'} |")
    # Deaths by attack.
    by = Counter()
    for _, k, who, _ in falls:
        by[who] += k
    total = sum(by.values())
    out += ['', '### Soldiers that fell, by attack', '']
    if total:
        out.append(', '.join(f'{k} {by[k]}' for k in ORDER + ['none', 'untagged'] if by[k]) + f' (of {total})')
    elif any(line for line in R['sec']) and not R['fell'] and m.get('deaths'):
        out.append(f"No `fell` lines in this log, though the soldiers' count fell by {m['deaths']:.0f} (logs before 12-03 have none).")
    else:
        out.append('None fell.')
    # The roadmap's phase 1 numbers.
    ts = [e[1] for _, e in fronts]
    gaps = [b - a for a, b in zip(ts, ts[1:])]
    half = m['dur'] / 2
    g1 = [b - a for a, b in zip(ts, ts[1:]) if b <= half]
    g2 = [b - a for a, b in zip(ts, ts[1:]) if a >= half]
    land = m['landed'] or 1
    out += ['', '### Phase 1 numbers', '',
            f"- First wave: {clock(ts[0]) if ts else 'none'} (pass: 2:00 to 5:00 on planet 1).",
            f"- Gaps between waves: {', '.join(f'{g:.0f}' for g in gaps) or '-'} s; second half's median over the first's: "
            + (f"{st.median(g2) / st.median(g1):.2f} (pass: 0.6 or less)." if g1 and g2 else '- (needs gaps in both halves).'),
            f"- Soldiers that fell to the front: {by['front']}, to raids {by['raid']}.",
            f"- Slime at 10:00: " + (f"{mould_at(R, 600) / land:.2f} of its landing." if m['dur'] >= 600 else 'the round ended before 10:00.')]
    # Phase 2: when the slime first reached each crystal (`touch` lines, logs from 12-09 on).
    first = sorted(num(d.get('t'), 0) for d in R['touches'])
    fresh = [t for t in first if t > 1.5]
    out += ['', '### Phase 2 numbers', '',
            f"- Crystals reached: {len(first)} of {len([d for d in R['map'] if 'crystal' in d]) or '?'}; landed on at once: {len(first) - len(fresh)}.",
            f"- First touch of the others: " + (f"median {st.median(fresh):.0f} s ({', '.join(f'{t:.0f}' for t in fresh)}) (pass: median 8 s or more)."
                                                if fresh else '- (no touch lines: a log before 12-09, or nothing reached).')]
    # The fun report's numbers.
    out += ['', '### The fun report\'s numbers', '', '| Number | Value |', '|---|---|']
    out += [f'| {name} | {fmt(m.get(key), f)} |' for name, key, f in NUMBERS]
    # Orders by kind (for the Squad lane).
    kinds = Counter(k for _, k, _ in R['cmds'])
    mins = max(m['dur'], 1) / 60
    out += ['', '### Orders by kind', '']
    out.append(', '.join(f'{k} {n} ({n / mins:.1f}/min)' for k, n in kinds.most_common()) or 'No orders.')
    return '\n'.join(out) + '\n'


def main(argv):
    out_dir = None
    if '--out' in argv:
        i = argv.index('--out')
        out_dir = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    for p in logs(argv):
        text = readout(p)
        if text is None:
            print(f'{os.path.basename(p)}: not a planet round of 30 s or more, no readout\n')
            continue
        print(text)
        if out_dir:
            os.makedirs(out_dir, exist_ok=True)
            with open(os.path.join(out_dir, os.path.splitext(os.path.basename(p))[0] + '.md'), 'w') as fh:
                fh.write(text)


if __name__ == '__main__':
    main(sys.argv[1:])
