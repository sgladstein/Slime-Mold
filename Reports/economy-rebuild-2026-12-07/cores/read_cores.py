# read_cores.py LOG...: the Cores workflow's lines -> one row a game and arm summaries.
import re, sys, collections, math
games = collections.defaultdict(dict)
for path in sys.argv[1:]:
    for line in open(path, errors="replace"):
        m = re.search(r"CORES (\S+) secs t=(\d+) mould=(\d+) holds=(\d+) of=(\d+) landed=(\d+)", line)
        if m:
            tag, t, mould, holds, of, landed = m.group(1), *map(int, m.groups()[1:])
            g = games[tag]; g.setdefault("t", {})[t] = (mould, holds, of); g["landed"] = landed
            continue
        m = re.search(r"CORES (\S+)\s+cull t ([\d.]+) s: from (\d+) to (\d+) walkers", line)
        if m:
            g = games[m.group(1)]; g["cull_t"] = float(m.group(2)); g["from"] = int(m.group(3)); g["to"] = int(m.group(4))
            continue
        m = re.search(r"CORES (\S+) exit (\d+) secs (\d+)", line)
        if m:
            games[m.group(1)]["exit"] = int(m.group(2)); games[m.group(1)]["secs"] = int(m.group(3))
rows = {}
for tag, g in sorted(games.items()):
    if "t" not in g: continue
    arm, mp = tag.split("-", 1)
    T = g["t"]; L = g["landed"] or 1
    def at(s):
        ks = [k for k in T if k <= s]
        return T[max(ks)] if ks else (0, 0, 1)
    s300 = at(295); s600 = at(600)
    back = None
    if "from" in g:
        goal = 0.9 * g["from"]
        for t in sorted(T):
            if t > g["cull_t"] and T[t][0] >= goal:
                back = t - (g["cull_t"] - 2.0); break  # from the cull's start
    rows[(arm, mp)] = dict(x300=s300[0] / L, h300=s300[1] / max(s300[2], 1), x600=s600[0] / L, h600=s600[1] / max(s600[2], 1), back=back, cut=1 - g.get("to", 0) / max(g.get("from", 1), 1), tmax=max(T), exit=g.get("exit"), secs=g.get("secs"))
    r = rows[(arm, mp)]
    print(f"{arm:6} {mp:16} 5:00 x{r['x300']:.2f} held {r['h300']:.0%}  cut {r['cut']:.0%}  back to 90% {('%ds' % r['back']) if r['back'] is not None else 'never'}  10:00 x{r['x600']:.2f} held {r['h600']:.0%}  (t {r['tmax']}, exit {r['exit']}, {r['secs']} s)")
arms = sorted({a for a, _ in rows})
print()
def med(v): v = sorted(v); n = len(v); return float('nan') if n == 0 else (v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2)
for a in arms:
    rs = [r for (x, _), r in rows.items() if x == a]
    backs = [r["back"] if r["back"] is not None else 999 for r in rs]
    print(f"{a:6} n={len(rs)}  5:00 x{med([r['x300'] for r in rs]):.2f} (min {min(r['x300'] for r in rs):.2f})  held {med([r['h300'] for r in rs]):.0%} (min {min(r['h300'] for r in rs):.0%})  back median {med(backs):.0f}s (never {sum(1 for b in backs if b == 999)})  10:00 x{med([r['x600'] for r in rs]):.2f} held {med([r['h600'] for r in rs]):.0%}")
