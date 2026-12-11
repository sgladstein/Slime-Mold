import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
rows=[]
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    h,near,c=load(f); name=os.path.basename(f)[:19]+' p'+h.get('planet','?')
    for q,ts in near.items():
        T=sorted(ts); i=0
        while i<len(T):
            t=T[i]; a=ts[t]
            if a['dest'] and a['steer']==(0,0):
                d=a['dest']; j=i; L=0; px,py=a['x'],a['y']
                while j+1<len(T) and T[j+1]==T[j]+1 and ts[T[j+1]]['dest']==d and ts[T[j+1]]['steer']==(0,0):
                    j+=1; b=ts[T[j]]; L+=math.hypot(b['x']-px,b['y']-py); px,py=b['x'],b['y']
                b=ts[T[j]]
                s0=math.hypot(d[0]-a['x'],d[1]-a['y']); s1=math.hypot(d[0]-b['x'],d[1]-b['y'])
                if s0>30: rows.append((name,q,t,T[j]-t,round(s0),round(s1),round(L),round(L/max(1,s0-s1),2) if s0-s1>5 else None,a['n'],a['order']))
                i=j+1
            else: i+=1
for r in rows: print(r)
