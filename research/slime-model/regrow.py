"""Replay regrowth from a plain build's sec lines (no lab prints): sizes at 1:00-4:00 and 4-minute regrowth.
Usage: regrow.py FILE..."""
import sys,re
for p in sys.argv[1:]:
    T={}
    for l in open(p):
        if l.startswith('sec t='):
            m=re.match(r'sec t=(\d+) mould=(\d+) soldiers=\d+ killed=(\d+)',l)
            t,n,k=map(int,m.groups()); T[t]=(n,k)
    ts=sorted(t for t in T if t<=240)
    t0,t1=ts[0],ts[-1]; land=T[1][0]
    K=T[t1][1]-T[t0][1]; net=(T[t1][0]-T[t0][0]+K)/K
    sz=' '.join(f"{T[t][0]/land:.2f}" for t in (60,120,180,240) if t in T)
    print(f"{p.split('/')[-1]:14} to {t1}s sizes {sz} regrowth {net:.0%} killed {K}")
