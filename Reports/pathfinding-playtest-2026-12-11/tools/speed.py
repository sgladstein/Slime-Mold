import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
allm=[];alla=[]
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    h,near,c=load(f)
    for q,ts in near.items():
        for t in ts:
            if t+1 in ts and ts[t]['n']==ts[t+1]['n']:
                a,b=ts[t],ts[t+1]
                v=math.hypot(b['x']-a['x'],b['y']-a['y'])
                if a['steer']!=(0,0) and b['steer']==a['steer']: allm.append(v)
                elif a['dest'] and a['dest']==b['dest'] and a['steer']==(0,0): alla.append(v)
import statistics as s
for name,v in (('manual',allm),('dest',alla)):
    v=sorted(v); n=len(v)
    print(name,n,[round(v[int(n*p)],2) for p in (0.1,0.25,0.5,0.75,0.9,0.99)])
