import math, numpy as np
print("== Plan 1 ==")
u=0.006; d=4*u; w=1.2; cb=0.4
r=(d-u)/w; print("r per drinker", r)
A=3900
print("births/s", r*A, "share of 15600", r*A/15600)
N_claim=A*d/u; N_cost=(A*d - r*A*cb)/u
print("N* claimed 4A", N_claim, "with birth cost lost", N_cost, "ratio", N_cost/A)
print("A needed for 15600 with cost:", 15600/(N_cost/A), "per crystal", 15600/(N_cost/A)/11)
for T in (300,600):
    B=29*T; print("T",T,"regrowth",B/(15600+B))
for n0 in (20,60,5): print("nursery regrow from",n0, math.log(300/n0)/r)
print("collar", 1.5/(r*0.7))
for v in (15,5.25,3.75,3.6): print("approach at",v, 18/v)
print("wither half-life", [ -math.log(f)/t for f,t in ((0.74,20),(0.41,45),(0.15,90))], math.log(2)/0.0198)
print("remnant 30%->3%", math.log(10)/(math.log(2)/35))
print("sign 16/16 two-sided", 2*0.5**16)
# longest gap with 3 random-phase nurseries of period 143
rng=np.random.default_rng(1)
gaps=[]
for _ in range(20000):
    ph=np.sort(rng.uniform(0,143,3)); g=np.diff(np.r_[ph,ph[0]+143]); gaps.append(g.max())
print("3 nurseries: mean longest gap", np.mean(gaps), "p10", np.percentile(gaps,10))
print("== Plan 3 ==")
rho=1.0; b=rho/ (0.25*1.0)  # m_h = rho/b = 0.25 cover (cover units)
def share(m,p): return b*m/(rho+b*m+p), p/(rho+b*m+p), rho/(rho+b*m+p)
print("25% cover", share(0.25,0)); print("full", share(1,0)); print("full+pump p=rho", share(1,rho))
# what p gives 0.71/0.12
for p in (0.5,0.63,0.7):
    print("p",p, share(1,p))
# pump upgrades: clean crystal pay = (p/rho)*R
for lvl,p in enumerate([1,1.5,2.25]):
    R=rho/(rho+p); print("pump level",lvl+1,"clean pay (x F)",p*R, "under full slime", p*rho/(rho+4+p))
tau=140; rr=math.log(2)/tau; print("r",rr)
for f in (0.25,0.5,0.9): print("cut",f, math.log(0.9/(1-f))/rr)
def reg(x): return 1-x/math.log(1/(1-x))
for x in (0.5,0.6,0.7,0.8,0.86,0.9): print("x",x,"regrowth",round(reg(x),3))
N0=15500;k=90
for r_ in (rr, 0.0035, 1/tau):
    x=r_*N0/k; 
    if x<1: print("r",round(r_,5),"x",round(x,3),"regrowth",round(reg(x),3),"T",math.log(1/(1-x))/r_)
    else: print("r",round(r_,5),"x",round(x,3),"cannot win")
print("Fisher", 2*math.sqrt(rr*16), "lunge", 0.5/(0.12+0.02))
