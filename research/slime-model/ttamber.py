"""Trunk tell lab, amber cells only: python3 ttamber.py Q2 DIR
Dump lines: x y occ muster call mass go set. A spring = a cell's set walkers drop by
half or more between dumps while its muster >= Q2 or its call > 0.5 (now or the dump
before). Lead (per LO) = seconds the cell's muster had been >= LO with set walkers in it
before the spring (0 if never). Weighted by the set walkers that left."""
import sys,os,glob
q2=float(sys.argv[1]); d=sys.argv[2]; LOS=(0.15,0.3,0.5)
prev={}; since={lo:{} for lo in LOS}; ev=[]
for p in sorted(glob.glob(os.path.join(d,'germ-*.txt'))):
    f=open(p); hd=dict(x.split('=') for x in f.readline().split()[1:]); t=float(hd['t'])
    cur={}
    for l in f:
        x,y,o,m,k,ma,go,s=l.split(); cur[(x,y)]=(float(m),float(k),int(s))
    for c,(m,k,s) in cur.items():
        pm,pk,ps=prev.get(c,(0.0,0.0,0))
        if ps>0 and s*2<=ps and (m>=q2 or k>0.5 or pm>=q2 or pk>0.5):
            ev.append((t,ps-s,{lo:(t-since[lo][c] if c in since[lo] else 0.0) for lo in LOS}))
            for lo in LOS: since[lo].pop(c,None)
        for lo in LOS:
            if s>0 and m>=lo: since[lo].setdefault(c,t)
            elif m<lo or s==0: since[lo].pop(c,None)
    for c,(pm,pk,ps) in prev.items():
        if c not in cur:
            if ps>0 and (pm>=q2 or pk>0.5): ev.append((t,ps,{lo:(t-since[lo][c] if c in since[lo] else 0.0) for lo in LOS}))
            for lo in LOS: since[lo].pop(c,None)
    prev=cur
W=sum(w for _,w,_ in ev)
print(f"springs: {len(ev)} cells, {W} amber walkers; first at {min((t for t,_,_ in ev),default=0):.1f}s")
for lo in LOS:
    L=sorted((e[2][lo],e[1]) for e in ev); acc=0; med=0
    for v,w in L:
        acc+=w
        if acc>=W/2: med=v; break
    s2=sum(w for v,w in L if v>=2)/max(W,1); s4=sum(w for v,w in L if v>=4)/max(W,1)
    print(f"  lead from {lo}: walker-median {med:.2f}s  share>=2s {s2:.2f}  share>=4s {s4:.2f}")
