"""LAB (12-15, the Sporer's front; from 12-11's swarm_read.py): an Arms batch's job logs, per arm and step.

    python3 research/slime-model/sporer_read.py job-*.log

Per arm: soldiers fell (`fell_end`, summed over the maps), maps lost and won,
waves (the play log's `front` lines: maps with one, a map's count, the first
second, the median size), raids and pumps lost, the slime at 2:00 against
now's on the same maps (the row's `marks`: summed, and the median map's ratio), the step time, and the soldiers
alive at the end. Paired counts against now by seed: fell more / fewer / tie.
"""
import re, sys, collections, statistics
STAMP = re.compile(r'^\S+Z ')
games = {}
plog = collections.defaultdict(list)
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
            key = (m.group(1), int(m.group(2)), m.group(3))
            kv = dict(x.split('=', 1) for x in m.group(6).split() if '=' in x)
            plog[key].append((m.group(4), float(m.group(5)), kv))


def mark(kv, t):
    for x in kv.get('marks', '').split(','):
        if x.startswith(f'{t}:'):
            return int(x.split(':')[1].split('/')[1])
    return None


arms = sorted({k[0] for k in games}, key=lambda a: (a != 'now', a))
for d in sorted({k[1] for k in games}):
    base = {k[2]: games[k] for k in games if k[0] == 'now' and k[1] == d}
    for a in arms:
        ks = sorted(k for k in games if k[0] == a and k[1] == d)
        if not ks:
            continue
        fell = sum(int(games[k].get('fell_end', 0)) for k in ks)
        lost = sum(1 for k in ks if games[k].get('how') == 'lost')
        won = sum(1 for k in ks if games[k].get('how') in ('won', 'decided'))
        alive = sum(int(games[k].get('alive', 0)) for k in ks)
        waves = {k: [(t, int(kv.get('most', 0))) for (w, t, kv) in plog[k] if w == 'front'] for k in ks}
        with_w = sum(1 for k in ks if waves[k])
        firsts = sorted(min(t for t, _ in waves[k]) for k in ks if waves[k])
        sizes = [s for k in ks for _, s in waves[k]]
        raids = sum(1 for k in ks for (w, _, _) in plog[k] if w == 'raid')
        pumps = sum(1 for k in ks for (w, _, kv) in plog[k] if w == 'lost' and kv.get('kind') == 'pump')
        s2 = [(mark(games[k], 120), mark(base[k[2]], 120)) for k in ks if k[2] in base]
        s2 = [(x, y) for x, y in s2 if x is not None and y]
        ratio = sum(x for x, _ in s2) / sum(y for _, y in s2) if s2 else float('nan')
        mratio = statistics.median(x / y for x, y in s2) if s2 else float('nan')
        more = fewer = tie = 0
        for k in ks:
            if k[2] not in base:
                continue
            f, g = int(games[k].get('fell_end', 0)), int(base[k[2]].get('fell_end', 0))
            more += f > g; fewer += f < g; tie += f == g
        step = statistics.mean(float(games[k].get('t_step', 0)) for k in ks)
        print(f"step {d} {a:8s} n={len(ks)} fell {fell:3d} (more {more} fewer {fewer} tie {tie}) lost {lost} won {won} alive {alive:3d} | "
              f"waves {sum(len(v) for v in waves.values()):2d} on {with_w} maps, first {[int(x) for x in firsts[:8]]}, "
              f"median size {int(statistics.median(sizes)) if sizes else 0} | raids {raids} pumps lost {pumps} | slime 2:00 {ratio:.2f}x (median map {mratio:.2f}x) | t_step {step:.0f}")
