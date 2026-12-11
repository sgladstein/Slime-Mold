import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
tot=collections.Counter()
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    h,near,c=load(f); name=os.path.basename(f)[:19]+' p'+h.get('planet','?')
    ev=[]
    for q,ts in near.items():
        T=sorted(ts)
        for t in T:
            a=ts[t]
            if t+1 not in ts: continue
            b=ts[t+1]
            st=a['steer']
            if st!=(0,0) and b['steer']==st:
                tot['man']+=1
                L=math.hypot(*st); ux,uy=st[0]/L,st[1]/L
                along=(b['x']-a['x'])*ux+(b['y']-a['y'])*uy
                if along<5: tot['man_slow']+=1; ev.append((t,q,'WASD slow',round(along,1),a['n'],a['order']))
            elif a['dest'] and st==(0,0) and b['dest']==a['dest']:
                d=math.hypot(a['dest'][0]-a['x'],a['dest'][1]-a['y'])
                if d>25:
                    tot['dest']+=1
                    d2=math.hypot(a['dest'][0]-b['x'],a['dest'][1]-b['y'])
                    if d-d2<4: tot['dest_slow']+=1; ev.append((t,q,'dest slow',round(d-d2,1),a['n'],a['order'],round(d)))
    print(name, len(ev))
    for e in ev[:400]: print('   ',e)
print(tot)
