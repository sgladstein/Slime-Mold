"""LAB (12-09, phase 2 of the slime-fight roadmap): an arms batch of `now` against one other arm, read from its job logs.

    python3 research/fun/arms_phase2.py ARM LOG...   # ARM: the other arm's name (slow, slowfa); LOG: the shards'
                                                     # job logs (gh api .../actions/jobs/ID/logs) or the games
                                                     # files in Reports/phase2-fresh-ground-2026-12-09/

Per planet and arm: first touches of fresh crystals up to 40 s (the play log's `touch` lines echoed as `PLOG`;
fresh = first touched after t=1), the slime at 5:00 (`at300`), soldiers fell (`fell_end`), how each game ended;
then planet 1's waves (`front` lines) seed by seed.
"""
import re,sys,glob,statistics as st
STAMP=re.compile(r'^\S+Z ')
games={}
ARM=sys.argv[1]
for p in sys.argv[2:]:
    for line in open(p,errors='replace'):
        line=STAMP.sub('',line.rstrip('\n'))
        m=re.match(r'ARMS arm=(\S+) wall=(\d+) league (.*)',line)
        if m:
            arm=m.group(1); kv=dict(x.split('=',1) for x in m.group(3).split() if '=' in x)
            g=games.setdefault((arm,int(kv['depth']),kv['seed']),{'touch':[],'front':[],'raid':[]})
            g.update(at300=kv.get('at300'),fell=int(kv.get('fell_end',0)),how=kv.get('how'),wall=int(m.group(2)),mould=int(kv.get('mould',0)),killed=int(kv.get('killed',0)),secs=float(kv.get('secs',0)))
            continue
        m=re.match(r'PLOG arm=(\S+) depth=(\d+) seed=(\S+) (\w+) t=([\d.]+)(.*)',line)
        if m:
            g=games.setdefault((m.group(1),int(m.group(2)),m.group(3)),{'touch':[],'front':[],'raid':[]})
            k=m.group(4); t=float(m.group(5))
            if k=='touch' and 1<t<=40: g['touch'].append(t)
            elif k=='front':
                mm=re.search(r'most=(\d+)',m.group(6)); g['front'].append((t,int(mm.group(1)) if mm else 0))
            elif k=='raid': g['raid'].append(t)
def m300(g):
    a=g.get('at300')
    if not a or a=='-': return None
    return int(a.split('/')[1])
print('games',len(games))
for p in range(1,5):
    for arm in ['now',ARM]:
        gs={k[2]:v for k,v in games.items() if k[0]==arm and k[1]==p}
        tt=[t for v in gs.values() for t in v['touch']]
        ms=[m300(v) for v in gs.values()]
        print(p,arm,'n',len(gs),'touch med',st.median(tt) if tt else None,'n',len(tt),'u8',sum(t<8 for t in tt),
              'm300',sum(x for x in ms if x) if all(ms) else ms,'fell',sum(v.get('fell',0) for v in gs.values()),
              'how',[v.get('how') for v in gs.values()],'killed',sum(v.get('killed',0) for v in gs.values()))
print()
for s in ['1','2','3','1796057728','1796057729']:
    row=[]
    for arm in ['now',ARM]:
        g=games.get((arm,1,s))
        if g: row.append(f"{arm}: fronts {[(int(t),m) for t,m in g['front']]} fell {g.get('fell')} m300 {m300(g)} how {g.get('how')}")
    print('P1',s,' | '.join(row))
