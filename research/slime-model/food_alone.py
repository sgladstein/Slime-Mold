"""Left-alone batch (Cores workflow logs): per game and per arm, paired against
kills stick on the same map. Back to 90% waits for the cull's drop (back.py).
Usage: food_alone.py LOG..."""
import gzip, re, sys, collections, math
G = collections.defaultdict(dict)
for path in sys.argv[1:]:
    for line in (gzip.open(path, "rt", errors="replace") if path.endswith(".gz") else open(path, errors="replace")):
        m = re.search(r"CORES (\S+) secs t=(\d+) mould=(\d+) holds=(\d+) of=(\d+) landed=(\d+) killed=(\d+) born=(\d+) ready=(\d+)", line)
        if m:
            tag = m.group(1); t, mould, holds, of, landed, killed, born, ready = map(int, m.groups()[1:])
            G[tag].setdefault('t', {})[t] = (mould, holds, of, born, ready); G[tag]['landed'] = landed; continue
        m = re.search(r"CORES (\S+)\s+cull t ([\d.]+) s: from (\d+) to (\d+) walkers", line)
        if m:
            g = G[m.group(1)]; g['cull_t'] = float(m.group(2)); g['from'] = int(m.group(3)); g['to'] = int(m.group(4)); continue
        m = re.search(r"CORES (\S+) exit (\d+) secs (\d+)", line)
        if m: G[m.group(1)]['exit'] = int(m.group(2))
def med(v):
    v = sorted(v); n = len(v)
    return float('nan') if not n else (v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2)
def sign_p(k, n):  # two-sided sign test
    if n == 0: return 1.0
    k = min(k, n - k); return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n)
R = {}
for tag, g in sorted(G.items()):
    if 't' not in g: continue
    arm, mp = tag.split('-', 1); T = g['t']; L = g['landed'] or 1; ts = sorted(T)
    at = lambda s: T[max([k for k in ts if k <= s] or [ts[0]])]
    f = g.get('from')
    drop = next((t for t in ts if f and t >= 295 and T[t][0] < 0.75 * f), None)
    back = next((t for t in ts if drop and t > drop and T[t][0] >= 0.9 * f), None)
    pre = [t for t in ts if 60 <= t < 295]
    ready = sum(T[t][4] for t in pre) / max(sum(T[t][0] for t in pre), 1)
    R[(arm, mp)] = dict(x300=at(295)[0] / L, x600=at(600)[0] / L, h300=at(295)[1] / max(at(295)[2], 1),
                       back=(back - drop + 5) if back else None, ready=ready, tmax=ts[-1], exit=g.get('exit'))
if True:  # one row a game
    for (a, mp), r in sorted(R.items()):
        print(f"{a:6} {mp:14} 5:00 x{r['x300']:.2f} held {r['h300']:.0%} ready {r['ready']:.0%} back {('%ds' % r['back']) if r['back'] else 'never'} 10:00 x{r['x600']:.2f} (t {r['tmax']}, exit {r['exit']})")
print()
arms = sorted({a for a, _ in R}, key=lambda a: ['stick', 'fs075', 'fs05', 'fs03', 'al60', 'al120', 'al60p', 'pm5x2', 'pm5x4', 'pm20x2'].index(a) if a in ['stick', 'fs075', 'fs05', 'fs03', 'al60', 'al120', 'al60p', 'pm5x2', 'pm5x4', 'pm20x2'] else 9)
for a in arms:
    rs = {mp: r for (x, mp), r in R.items() if x == a}
    backs = [r['back'] or 9999 for r in rs.values()]
    line = f"{a:6} n={len(rs):2} 5:00 x{med([r['x300'] for r in rs.values()]):.2f} (min {min(r['x300'] for r in rs.values()):.2f}) 10:00 x{med([r['x600'] for r in rs.values()]):.2f} below landing@10 {sum(r['x600'] < 1 for r in rs.values())} back median {med(backs):.0f}s never {sum(b == 9999 for b in backs)} ready {med([r['ready'] for r in rs.values()]):.0%}"
    if a != 'stick':
        for key in ('x300', 'x600'):
            pairs = [(rs[mp][key], R[('stick', mp)][key]) for mp in rs if ('stick', mp) in R]
            lo = sum(x < y for x, y in pairs); n = sum(x != y for x, y in pairs)
            line += f" | below stick {key[1:]}: {lo}/{len(pairs)} p {sign_p(lo, n):.4f}"
    print(line)
