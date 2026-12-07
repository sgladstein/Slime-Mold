# Plan 3's rule 6 (divide when e>=1 and age>=tau) with pooled food at K.
# Question: does a rested body regrow a cut at ln2/tau, or in one burst?
import numpy as np
def run(cut=0.5, age_mode="rested", K=15500, u=0.02, tau=140, e0=0.5, dt=0.25, T=400, kill=0.0, seed=0, share_mode="pooled"):
    rng=np.random.default_rng(seed)
    N=K; e=np.full(N,e0); 
    age = rng.uniform(tau,3*tau,N) if age_mode=="rested" else rng.uniform(0,tau,N)
    I=u*K
    if cut>0:
        keep=rng.random(N)>=cut; e=e[keep]; age=age[keep]
    t=0; hist=[]; born=0; killed=0
    while t<T:
        n=len(e)
        if n==0: break
        if share_mode=="pooled":
            e+= (I/n - u)*dt
        e=np.minimum(e,1.0)
        age+=dt
        ready=(e>=1.0)&(age>=tau)
        nb=ready.sum()
        if nb:
            half=(e[ready]-0.2)/2
            e[ready]=half; age[ready]=0
            e=np.r_[e,half]; age=np.r_[age,np.zeros(nb)]; born+=nb
        alive=e>0; e=e[alive]; age=age[alive]
        if kill>0 and len(e)>0:
            kk=min(len(e), rng.poisson(kill*dt))
            idx=rng.choice(len(e),len(e)-kk,replace=False); e=e[idx]; age=age[idx]; killed+=kk
        t+=dt; hist.append((t,len(e)))
    return hist,born,killed
for mode in ("rested","cycling"):
    for cut in (0.25,0.5,0.9):
        h,_,_=run(cut=cut,age_mode=mode)
        t90=next((t for t,n in h if n>=0.9*15500),None)
        print(f"{mode:8s} cut {cut}: back to 90% at {t90} s")
# the fight: k=90/s from landing, Plan 3 predicts win at ~387 s with 56% regrowth
for mode in ("rested","cycling"):
    h,born,killed=run(cut=0,age_mode=mode,kill=90,T=1500)
    end=next((t for t,n in h if n==0),None)
    print(f"fight {mode}: wiped at {end} s, born {born}, killed {killed}, regrowth {(killed-15500)/max(killed,1):.2f}")
