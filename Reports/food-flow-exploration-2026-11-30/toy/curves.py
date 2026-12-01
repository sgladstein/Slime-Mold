import toy
from toy import Sim
SC=0.1; toy.MASK=int(131072*SC); SL=int(72217*SC); K=50118*SC
for name,kw in [('T1',dict(mode='today',pace=0.005)),('F2',dict(mode='food',eat=0.6)),('F6',dict(mode='food',eat=0.6,pace=0.005)),('F4',dict(mode='food',eat=0.6,u=0.003))]:
    e0 = 1.0 if kw['mode']=='today' else 0.5
    s=Sim(N0=int(K),slots=SL,K=K,e0=e0,seed=1,**kw); s.run(60 if kw['mode']=='today' else 400)
    pre=s.n(); import numpy as np
    a=s.alive; e=s.e[a]
    print(name,'mean energy at K %.2f, share at >=0.9 %.2f, share under 0.1 %.2f'%(e.mean(),(e>=0.9).mean(),(e<0.1).mean()))
    s.K=0.7*K; c=s.run(600)
    print('  loss curve /pre every 30 s:',[round(c[t]/pre,2) for t in range(29,600,30)])
