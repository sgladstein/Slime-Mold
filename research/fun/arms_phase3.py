"""LAB (12-09/10, phase 3 of the slime-fight roadmap): the Sprawler's front batches, read from job logs.

    python3 research/fun/arms_phase3.py ARMS LOG...   # ARMS: comma-separated arm names (now,strike,slow100);
                                                      # LOG: shard job logs (gh api .../actions/jobs/ID/logs) or
                                                      # Reports/phase3-sprawler-2026-12-10/batch*-games.txt

Per arm and seed: strikes (play log `front` lines with most >= 50), the first one's second, their sizes, the
places they came from (front centres at least 60 cells apart), soldiers bitten (`fell` lines; `front` = by the
front), soldiers fell (`fell_end`), how the game ended and the slime at 5:00 (`at300`).
"""
import re,sys,math,statistics as st
STAMP=re.compile(r'^\S+Z ')
G={}
def g(k): return G.setdefault(k,{'front':[],'fell':[],'lost':[]})
for p in sys.argv[2:]:
    for line in open(p,errors='replace'):
        line=STAMP.sub('',line.rstrip('\n'))
        m=re.match(r'ARMS arm=(\S+) wall=(\d+) league (.*)',line)
        if m:
            kv=dict(x.split('=',1) for x in m.group(3).split() if '=' in x)
            x=g((m.group(1),kv['seed'])); x.update(at300=kv.get('at300'),fell_end=int(kv.get('fell_end',0)),how=kv.get('how'),secs=kv.get('secs'),wall=m.group(2),mould=kv.get('mould')); continue
        m=re.match(r'PLOG arm=(\S+) depth=(\d+) seed=(\S+) (\w+) t=([\d.]+)(.*)',line)
        if m:
            x=g((m.group(1),m.group(3))); k=m.group(4); t=float(m.group(5)); r=m.group(6)
            if k=='front':
                mo=int(re.search(r'most=(\d+)',r).group(1)); a=re.search(r'at=(\d+),(\d+)',r)
                x['front'].append((t,mo,(int(a.group(1)),int(a.group(2))) if a else None))
            elif k=='fell':
                b=re.search(r'bitten=(\d+)',r); x['fell'].append((t,int(b.group(1)) if b else 0, re.search(r'by=(\S+)',r).group(1) if 'by=' in r else ''))
seeds=sorted({k[1] for k in G},key=lambda s:int(s))
arms=sys.argv[1].split(',')
def m300(x):
    a=x.get('at300')
    if not a or a=='-': return None
    return int(a.split('/')[1]) if '/' in a else int(a)
for arm in arms:
    print('==',arm)
    for s in seeds:
        x=G.get((arm,s))
        if not x: print(' ',s,'missing'); continue
        st_=[f for f in x['front'] if f[1]>=50]
        places=[]
        for f in st_:
            if f[2] and all(math.dist(f[2],q)>=60 for q in places): places.append(f[2])
        bit=sum(b for t,b,by in x['fell']); fb=sum(b for t,b,by in x['fell'] if 'front' in by)
        print(f"  {s:>10} strikes {len(st_):2d} first {int(st_[0][0]) if st_ else '-':>4} sizes {[f[1] for f in st_][:8]} places {len(places)} bitten {bit} (front {fb}) fell_end {x.get('fell_end')} how {x.get('how')} secs {x.get('secs')} at300 {x.get('at300')}")
