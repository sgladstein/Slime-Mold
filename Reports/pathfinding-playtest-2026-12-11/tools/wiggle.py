import sys,math,collections
csv=sys.argv[1]
pos=collections.defaultdict(dict); Q={}
for l in open(csv):
    p=l.rstrip().split(',')
    if len(p)<12: continue
    t=int(p[1])
    if p[0]=='s': pos[int(p[2])][t]=(int(p[3]),float(p[4]),float(p[5]))
    else: Q[(t,int(p[2]))]=(float(p[7]),float(p[8]),int(p[10]),float(p[3]))
res=collections.defaultdict(list); bad=collections.Counter()
for k,tr in pos.items():
    T=sorted(tr)
    for t0 in T:
        if t0%15: continue
        if t0+15 not in tr: continue
        q=tr[t0][0]; qq=Q.get((t0,q)); qe=Q.get((t0+15,q))
        if not qq or not qe or math.isnan(qq[3]): continue
        man=(qq[0],qq[1])!=(0,0) and (qq[0],qq[1])==(qe[0],qe[1])
        if not man: continue
        L=0
        for t in range(t0,t0+15):
            if t in tr and t+1 in tr: L+=math.hypot(tr[t+1][1]-tr[t][1],tr[t+1][2]-tr[t][2])
        D=math.hypot(tr[t0+15][1]-tr[t0][1],tr[t0+15][2]-tr[t0][2])
        if L<1: continue
        n=sum(1 for kk,v in pos.items() if t0 in v and v[t0][0]==q)
        key=('col' if qq[2] or qe[2] else 'form','big' if n>12 else 'small')
        res[key].append(D/L)
        if D/L<0.6: bad[(t0//15)]+=1
for k,v in sorted(res.items()):
    v.sort(); n=len(v); print(k,n,'straightness median',round(v[n//2],2),'p10',round(v[n//10],2),'share<0.6',round(sum(x<0.6 for x in v)/n,3))
print(sorted(bad.items(),key=lambda x:-x[1])[:15])
