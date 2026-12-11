import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
tot=0; re=[]
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    h,near,c=load(f); name=os.path.basename(f)[11:19]
    last={}
    for t,v,a in c:
        if v=='sorder' and a[1] in('move','clear') and len(a)>=4:
            q=a[0]; p=(float(a[2]),float(a[3])); tot+=1
            if q in last:
                t0,p0=last[q]
                if t-t0<4 and math.hypot(p[0]-p0[0],p[1]-p0[1])<40: re.append((name,round(t,1),q,a[1],round(t-t0,1),round(math.hypot(p[0]-p0[0],p[1]-p0[1]))))
            last[q]=(t,p)
print(tot,'move/clear orders,',len(re),'re-sent within 4 s and 40 units')
for r in re: print(r)
