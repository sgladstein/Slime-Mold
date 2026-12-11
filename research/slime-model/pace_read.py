"""LAB (12-11, the slime's spread): an Arms batch's job logs, per arm and step.

    python3 research/slime-model/pace_read.py job-*.log

Crystals with any slime (c1) and with 20 cells (c20) at 0:10, 0:30 and 1:00
over all crystals on the step's maps (the play log's `cover` lines), soldiers
fell, maps lost and won, the slime at 5:00 (`at300`), the first front line.
"""
import re, sys, collections
STAMP = re.compile(r'^\S+Z ')
games = {}
cover = collections.defaultdict(dict)
front = {}
for p in sys.argv[1:]:
    for line in open(p, errors='replace'):
        line = STAMP.sub('', line.rstrip('\n'))
        m = re.match(r'ARMS arm=(\S+) wall=(\d+) league (.*)', line)
        if m:
            kv = dict(x.split('=', 1) for x in m.group(3).split() if '=' in x)
            games[(m.group(1), int(kv['depth']), kv['seed'])] = kv
            continue
        m = re.match(r'PLOG arm=(\S+) depth=(\d+) seed=(\S+) (\w+) t=([\d.]+)(.*)', line)
        if m:
            key = (m.group(1), int(m.group(2)), m.group(3)); k = m.group(4); t = float(m.group(5))
            if k == 'cover':
                kv = dict(x.split('=', 1) for x in m.group(6).split() if '=' in x)
                cover[key][int(t)] = kv
            elif k == 'front' and key not in front:
                front[key] = t
arms = sorted({k[0] for k in games}, key=lambda a: (a != 'now', a))
def at300(kv):
    a = kv.get('at300', '-')
    return int(a.split('/')[1]) if a not in ('-', '') else None
for d in sorted({k[1] for k in games}) + ['all']:
    for a in arms:
        ks = [k for k in games if k[0] == a and (d == 'all' or k[1] == d)]
        if not ks: continue
        def share(T, c):
            num = sum(int(cover[k][T][c]) for k in ks if T in cover[k]); den = sum(int(cover[k][T]['n']) for k in ks if T in cover[k])
            return f"{num}/{den}" if den else '-'
        fell = sum(int(games[k].get('fell_end', 0)) for k in ks)
        lost = sum(1 for k in ks if games[k].get('how') == 'lost'); won = sum(1 for k in ks if games[k].get('how') in ('won', 'decided'))
        m3 = [at300(games[k]) for k in ks]; m3 = [x for x in m3 if x is not None]
        fr = sorted(front[k] for k in ks if k in front)
        print(f"step {d} {a:5s} n={len(ks):2d} c1 10s {share(10,'c1'):7s} 30s {share(30,'c1'):7s} 60s {share(60,'c1'):7s} | c20 60s {share(60,'c20'):7s} | fell {fell:3d} lost {lost} won {won} | slime 5:00 {sum(m3)} on {len(m3)} | first front {fr[:4]}")
