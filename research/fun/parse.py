"""Parse a play log (src/mould/playlog.rs) into one record: header, per-second t= lines, near, cmd, fell, raids,
the biting front's waves and the beaten raids or waves (12-09), crystals, end."""
import os, re, sys, json, math
from collections import defaultdict

def kv(words):
    d = {}
    for w in words:
        if '=' in w:
            k, v = w.split('=', 1)
            d[k] = v
    return d

def num(x, default=None):
    try:
        return float(x)
    except Exception:
        return default

def parse(path):
    R = {'file': os.path.basename(path), 'sec': {}, 'near': defaultdict(list), 'cmds': [], 'fell': [], 'lost': [],
         'raids': [], 'fronts': [], 'beaten': [], 'touches': [], 'boss': [], 'crystals': [], 'squad': [], 'slime': [], 'notes': [], 'end': None, 'map': [], 'spend': []}
    with open(path, errors='replace') as fh:
        for line in fh:
            line = line.rstrip('\n')
            if not line:
                continue
            if line.startswith('log '):
                R['head'] = kv(line.split()[1:])
            elif line.startswith('t='):
                d = kv(line.split())
                t = int(float(d['t']))
                R['sec'][t] = d
            elif line.startswith('near '):
                d = kv(line.split()[1:])
                R['near'][int(float(d['t']))].append(d)
            elif line.startswith('cmd '):
                parts = line.split()
                t = num(parts[1].split('=')[1], 0)
                R['cmds'].append((t, parts[2] if len(parts) > 2 else '', ' '.join(parts[3:])))
            elif line.startswith('fell '):
                R['fell'].append(kv(line.split()[1:]))
            elif line.startswith('lost '):
                R['lost'].append(kv(line.split()[1:]))
            elif line.startswith('raid '):
                R['raids'].append(kv(line.split()[1:]))
            elif line.startswith('front '):
                R['fronts'].append(kv(line.split()[1:]))
            elif line.startswith('beaten '):
                R['beaten'].append(kv(line.split()[1:]))
            elif line.startswith('touch '):
                R['touches'].append(kv(line.split()[1:]))
            elif line.startswith('boss '):
                R['boss'].append(kv(line.split()[1:]))
            elif line.startswith('crystals '):
                R['crystals'].append(line)
            elif line.startswith('squad '):
                R['squad'].append(kv(line.split()[1:]))
            elif line.startswith('slime '):
                R['slime'].append(line)
            elif line.startswith('note '):
                R['notes'].append(kv(line.split()[1:]))
            elif line.startswith('end '):
                R['end'] = line
            elif line.startswith('map '):
                R['map'].append(kv(line.split()[1:]))
            elif line.startswith('spend '):
                R['spend'].append(kv(line.split()[1:]))
    return R
