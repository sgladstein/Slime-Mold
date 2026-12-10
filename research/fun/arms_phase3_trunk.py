"""Trunk amber batch reader: python3 readt.py ARMS LOG...  (ARMS comma list)"""
import re,sys,statistics as st
STAMP=re.compile(r'^\S+Z ')
G={}
def g(k): return G.setdefault(k,{'fell':[],'burst':[],'hold':None,'lost':None})
for p in sys.argv[2:]:
    for line in open(p,errors='replace'):
        line=STAMP.sub('',line.rstrip('\n'))
        m=re.match(r'ARMS arm=(\S+) wall=(\d+) league (.*)',line)
        if m:
            kv=dict(x.split('=',1) for x in m.group(3).split() if '=' in x)
            x=g((m.group(1),kv['seed'])); x.update(at300=kv.get('at300'),fell_end=int(kv.get('fell_end',0)),how=kv.get('how'),secs=kv.get('secs'),wall=m.group(2)); continue
        m=re.match(r'PLOG arm=(\S+) depth=(\d+) seed=(\S+) (\w+) t=([\d.]+)(.*)',line)
        if m:
            x=g((m.group(1),m.group(3))); k=m.group(4); t=float(m.group(5)); r=m.group(6)
            if k=='fell':
                x['fell'].append((t, re.search(r'by=(\S+)',r).group(1) if 'by=' in r else ''))
            elif k=='lost' and x['lost'] is None: x['lost']=t
            continue
        m=re.match(r'PBURST arm=(\S+) seed=(\S+) t=(\d+) rise=(\d+) alive=(\d+) hold=(\d+)',line)
        if m:
            g((m.group(1),m.group(2)))['burst'].append((int(m.group(3)),int(m.group(4)))); continue
        m=re.match(r'PHOLD arm=(\S+) seed=(\S+) max=(\d*)',line)
        if m: g((m.group(1),m.group(2)))['hold']=m.group(3)
def episodes(b):
    eps=[]
    for t,r in b:
        if eps and t-eps[-1][1] < 30: eps[-1][1]=t; eps[-1][2]+=r
        else: eps.append([t,t,r])
    return eps
seeds=sorted({k[1] for k in G},key=int)
for arm in sys.argv[1].split(','):
    print('==',arm)
    tf=0;lost=0;fm=0;e2=0
    for s in seeds:
        x=G.get((arm,s))
        if not x or 'how' not in x: print(' ',s,'missing'); continue
        eps=episodes(x['burst'])
        by={}
        for t,b in x['fell']:
            src=[q.split(':')[0] for q in b.split(',') if ':' in q]
            top=max(((int(q.split(':')[1]),q.split(':')[0]) for q in b.split(',') if ':' in q), default=(0,b or 'none'))[1]
            by[top]=by.get(top,0)+1
            if 'front' in src: by['_anyfront']=by.get('_anyfront',0)+1
        nf=x.get('fell_end',len(x['fell'])); tf+=nf; fr=by.get('_anyfront',0); fm+= fr>0; e2+= len(eps)>=2
        if x['how'] and 'lost' in x['how']: lost+=1
        print(f"  {s:>10} fell {nf:2d} {by} eps {len(eps)} {[(a,c) for a,_,c in eps][:6]} hold {x['hold']} how {x['how']} secs {x['secs']} at300 {x['at300']}")
    print(f"  TOTAL fell {tf} lost {lost} front-death maps {fm} 2+episode maps {e2}")
