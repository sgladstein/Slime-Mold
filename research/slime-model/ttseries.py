"""python3 ttseries.py Q2 DIR: per second, amber cells, share at >=0.5 and >=0.8, and springs (set walkers leaving charged cells)."""
import sys,os,glob,collections
q2=float(sys.argv[1]); d=sys.argv[2]; prev={}; rows=collections.OrderedDict()
for p in sorted(glob.glob(os.path.join(d,'germ-*.txt'))):
    f=open(p); hd=dict(x.split('=') for x in f.readline().split()[1:]); t=float(hd['t'])
    cur={}
    for l in f:
        x,y,o,m,k,ma,go,s=l.split(); cur[(x,y)]=(float(m),float(k),int(s))
    amb=[v[0] for v in cur.values() if v[2]>0]
    sp=sum(1 for c,(pm,pk,ps) in prev.items() if ps>0 and cur.get(c,(0,0,0))[2]*2<=ps and (cur.get(c,(0,0,0))[0]>=q2 or cur.get(c,(0,0,0))[1]>0.5 or pm>=q2 or pk>0.5))
    sec=int(t); r=rows.setdefault(sec,[0,0,0,0])
    r[0]=len(amb); r[1]=sum(m>=0.5 for m in amb)/max(len(amb),1); r[2]=sum(m>=0.8 for m in amb)/max(len(amb),1); r[3]+=sp
    prev=cur
for s,(n,h5,h8,sp) in rows.items():
    if s%2==0 or sp>50: print(f"{s:4d}s amber {n:5d}  >=0.5 {h5:.2f}  >=0.8 {h8:.2f}  springs {sp}")
