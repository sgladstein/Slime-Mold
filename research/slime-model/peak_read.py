"""Planets end on a peak, lab batch reader (12-11).
usage: peak_read.py job-*.log
Per arm and step, against `now` (paired seeds): soldiers fell, maps lost,
maps reaching a quarter of the peak, waves and soldiers fallen after it,
the tail (quarter to the end, won maps), slime starved by the end (PEAK
lines, every 5 s)."""
import re, sys, collections, statistics
STAMP = re.compile(r'^\S+Z ')
games, plog, peak = {}, collections.defaultdict(list), collections.defaultdict(list)
for p in sys.argv[1:]:
    for l in open(p, errors='replace'):
        l = STAMP.sub('', l.rstrip())
        if l.startswith('ARMS arm='):
            kv = dict(x.split('=', 1) for x in l.split() if '=' in x)
            games[(kv['arm'], kv['depth'], kv['seed'])] = kv
        elif l.startswith('PLOG arm=') or l.startswith('PEAK arm='):
            parts = l.split()
            k = dict(x.split('=', 1) for x in parts[1:4])
            key = (k['arm'], k['depth'], k['seed'])
            if parts[0] == 'PLOG':
                plog[key].append((parts[4], dict(x.split('=', 1) for x in parts[5:] if '=' in x)))
            else:
                peak[key].append(dict(x.split('=', 1) for x in parts[5:] if '=' in x))
def one(key):
    kv = games.get(key)
    if not kv: return None
    pk = int(kv['peak_mould']); secs = float(kv['secs'])
    pl = peak[key]
    # the quarter from the 5 s PEAK lines (mould under a quarter of the peak so far)
    t25 = None
    for d in pl:
        if int(d['mould']) < 0.25 * int(d['peak']) and int(d['peak']) > 0:
            t25 = float(d['t']); break
    ev = plog[key]
    waves = [(float(d['t']), int(d['most'])) for k, d in ev if k == 'front']
    fells = [(float(d['t']), int(d['bitten']) + int(d.get('burned', 0)) + int(d.get('starfall', 0))) for k, d in ev if k == 'fell']
    r = dict(how=kv['how'], secs=secs, fell=int(kv.get('fell_end', 0) or 0), t25=t25, waves=len(waves),
             starved=int(pl[-1]['starved']) if pl else 0, withered=int(pl[-1]['withered']) if pl else 0)
    if t25 is not None:
        r['wa'] = [(t, n) for t, n in waves if t >= t25]
        r['fa'] = sum(n for t, n in fells if t >= t25)
        r['fb'] = sum(n for t, n in fells if t < t25)
    return r
arms = sorted({k[0] for k in games}, key=lambda a: (a != 'now', a))
steps = sorted({k[1] for k in games}, key=int)
seeds = sorted({k[2] for k in games}, key=int)
for step in steps:
    print(f"== step {step}")
    base = {s: one(('now', step, s)) for s in seeds}
    for arm in arms:
        rows = {s: one((arm, step, s)) for s in seeds}
        got = [s for s in seeds if rows[s]]
        fell = sum(rows[s]['fell'] for s in got)
        more = sum(1 for s in got if base[s] and rows[s]['fell'] > base[s]['fell'])
        fewer = sum(1 for s in got if base[s] and rows[s]['fell'] < base[s]['fell'])
        lost = sum(1 for s in got if rows[s]['how'] == 'lost')
        won = sum(1 for s in got if rows[s]['how'] == 'won')
        q = [s for s in got if rows[s]['t25'] is not None]
        wav = sum(1 for s in q if rows[s]['wa'])
        fam = sum(1 for s in q if rows[s]['fa'] > 0)
        fa = sum(rows[s]['fa'] for s in q)
        tails = [rows[s]['secs'] - rows[s]['t25'] for s in q if rows[s]['how'] == 'won']
        st = sum(rows[s]['starved'] for s in got)
        wi = sum(rows[s]['withered'] for s in got)
        print(f"  {arm:5s} games {len(got)} won {won} lost {lost} fell {fell} (+{more}/-{fewer}) | quarter on {len(q)} maps: waves after on {wav}, fell after {fa} on {fam} maps | tail median {statistics.median(tails) if tails else '-'} s ({len(tails)} won) | starved {st} withered {wi}")
    print()
    for s in seeds:
        line = []
        for arm in arms:
            r = one((arm, step, s))
            if not r: line.append(f"{arm}:-"); continue
            wa = ','.join(f"{t:.0f}:{n}" for t, n in r.get('wa', []))
            line.append(f"{arm}:{r['how'][0]}{r['secs']:.0f} f{r['fell']} q{'-' if r['t25'] is None else int(r['t25'])} after[{wa}] fa{r.get('fa','-')} st{r['starved']}")
        print(f"   seed {s:>10s} " + ' | '.join(line))
    print()
