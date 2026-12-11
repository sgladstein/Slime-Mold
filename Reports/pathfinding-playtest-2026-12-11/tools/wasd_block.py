import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
from PIL import Image
R=collections.defaultdict(list); ev=[]
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    n19=os.path.basename(f)[:19]; pg='/home/claude/rep/'+n19+'.csv.pgm'
    if n19.startswith('2026-12-11T07-02-18'): pg='/home/claude/rep/p1b.csv.pgm'
    if not os.path.exists(pg): continue
    im=Image.open(pg); W,H=im.size; px=im.load()
    ok=lambda x,y: 0<=x<W and 0<=y<H and px[int(x),int(y)]>128
    h,near,c=load(f)
    for q,ts in near.items():
        for t in sorted(ts):
            a=ts[t]; b=ts.get(t+1)
            if not b or b['n']!=a['n'] or a['steer']==(0,0) or b['steer']!=a['steer']: continue
            L=math.hypot(*a['steer']); ux,uy=a['steer'][0]/L,a['steer'][1]/L
            reach=12+1.2*math.sqrt(a['n'])*3
            blocked=any(not ok(a['x']+ux*d,a['y']+uy*d) for d in range(4,int(reach)))
            along=(b['x']-a['x'])*ux+(b['y']-a['y'])*uy
            sp=math.hypot(b['x']-a['x'],b['y']-a['y'])
            k='1-5' if a['n']<=5 else '6-12' if a['n']<=12 else '13+'
            R[(k,blocked)].append((along,sp))
            if blocked and sp<6: ev.append((n19[11:],t,a['n'],round(along,1),round(sp,1),(round(a['x']),round(a['y'])),a['steer']))
for k in sorted(R):
    v=R[k]; al=sorted(x[0] for x in v); sp=sorted(x[1] for x in v); n=len(v)
    print(k,n,'along med',round(al[n//2],1),'speed med',round(sp[n//2],1),'speed p25',round(sp[n//4],1),'share speed<6',round(sum(s<6 for s in sp)/n,2))
for e in ev: print(e)
