"""Trunk tell lab, contrast: python3 ttlift.py Q2 DIR
Spring events as ttamber.py. For lag L s and level X: among springing amber cells, the
share whose muster was >= X L s before, over the share of ALL amber cells >= X then
(lift; 1 = no tell). Also the shares themselves."""
import sys,os,glob
q2=float(sys.argv[1]); d=sys.argv[2]
hist=[]; shares=[]; prev={}; ev=[]
XS=(0.3,0.5,0.7)
for idx,p in enumerate(sorted(glob.glob(os.path.join(d,'germ-*.txt')))):
    f=open(p); hd=dict(x.split('=') for x in f.readline().split()[1:]); t=float(hd['t'])
    cur={}
    for l in f:
        x,y,o,m,k,ma,go,s=l.split(); cur[(x,y)]=(float(m),float(k),int(s))
    amb={c:v[0] for c,v in cur.items() if v[2]>0}
    hist.append((t,amb)); n=max(len(amb),1)
    shares.append({X:sum(1 for m in amb.values() if m>=X)/n for X in XS})
    for c,(pm,pk,ps) in prev.items():
        m,k,s=cur.get(c,(0.0,0.0,0))
        if ps>0 and s*2<=ps and (m>=q2 or k>0.5 or pm>=q2 or pk>0.5): ev.append((idx,c))
    prev=cur
dt=(hist[1][0]-hist[0][0]) if len(hist)>1 else 1/3
print(f"springs {len(ev)}; amber cells median {sorted(len(a) for _,a in hist)[len(hist)//2]}")
for lag in (1,3,5):
    L=int(round(lag/dt))
    row=[]
    for X in XS:
        hit=base=cnt=0
        for i,c in ev:
            j=i-L
            if j<0: continue
            m=hist[j][1].get(c)
            if m is None: continue
            cnt+=1; hit+= m>=X; base+=shares[j][X]
        sh=hit/max(cnt,1); bs=base/max(cnt,1)
        row.append(f">={X}: {sh:.2f} vs all {bs:.2f} lift {sh/bs if bs>0 else float('inf'):.1f}")
    print(f"  {lag}s before: "+" | ".join(row))
