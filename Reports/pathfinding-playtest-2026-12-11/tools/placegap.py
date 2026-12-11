# distance of each soldier from its goal (place) while the squad moves; share far off
import sys,math,collections
csv=sys.argv[1]
S=collections.defaultdict(list); Q={}
for l in open(csv):
    p=l.rstrip().split(',')
    if len(p)<12: continue
    t=int(p[1])
    if t%15: continue
    if p[0]=='s': S[t].append((int(p[3]),float(p[4]),float(p[5]),float(p[6]),float(p[7]),float(p[8]),float(p[9])))
    else: Q[(t,int(p[2]))]=(float(p[3]),float(p[4]),float(p[7]),float(p[8]),int(p[10]))
gaps=collections.defaultdict(list); slow=collections.Counter(); far=[]
for t in sorted(S):
    for q in set(s[0] for s in S[t]):
        qq=Q.get((t,q))
        if not qq or math.isnan(qq[0]): continue
        mem=[s for s in S[t] if s[0]==q]
        man=(qq[2],qq[3])!=(0,0)
        k=('man' if man else 'sent', 'small' if len(mem)<=12 else 'big')
        for s in mem:
            if math.isnan(s[5]): continue
            g=math.hypot(s[5]-s[1],s[6]-s[2]); gaps[k].append(g)
            if g>15: far.append((round(t/15),q,len(mem),k[0],round(g),round(s[1]),round(s[2])))
for k,v in sorted(gaps.items()):
    v.sort(); n=len(v); print(k,n,'median',round(v[n//2],1),'p90',round(v[int(.9*n)],1),'p99',round(v[int(.99*n)],1),'>10',round(sum(x>10 for x in v)/n,3))
print(len(far),'soldier-seconds >15 cells from place'); 
c=collections.Counter((f[0]//5*5,f[1]) for f in far); print(sorted(c.items())[:40])
