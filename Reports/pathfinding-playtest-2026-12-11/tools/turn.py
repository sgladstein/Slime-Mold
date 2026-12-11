import sys,math,collections
res=collections.defaultdict(list)
for csv in sys.argv[1:]:
    pos=collections.defaultdict(dict); Q={}
    for l in open(csv):
        p=l.rstrip().split(',')
        if len(p)<12: continue
        t=int(p[1])
        if p[0]=='s': pos[t][int(p[2])]=(int(p[3]),float(p[6]),float(p[7]))
        else: Q[(t,int(p[2]))]=(float(p[7]),float(p[8]))
    T=sorted(pos)
    last={}
    for t in T:
        for q in set(v[0] for v in pos[t].values()):
            st=Q.get((t,q),(0,0)); pr=last.get(q,((0,0),t))
            if st!=pr[0]:
                kind='start' if pr[0]==(0,0) else ('release' if st==(0,0) else ('reverse' if st[0]*pr[0][0]+st[1]*pr[0][1]<-0.5 else 'turn'))
                if kind!='release':
                    # following 1.5 s if steer holds
                    L=math.hypot(*st); ux,uy=st[0]/L,st[1]/L
                    vals=[]; ok=True
                    for dt in range(0,23):
                        tt=t+dt
                        if Q.get((tt,q))!=st: ok=False; break
                        for v in pos.get(tt,{}).values():
                            if v[0]!=q: continue
                            s=math.hypot(v[1],v[2])
                            if s>0.5: vals.append((v[1]*ux+v[2]*uy)/s)
                    if ok and vals:
                        n=sum(1 for v in pos[t].values() if v[0]==q)
                        res[(kind,'big' if n>12 else 'small')].append(sum(vals)/len(vals))
                last[q]=(st,t)
for k,v in sorted(res.items()):
    v.sort(); n=len(v); print(k,n,'mean cos to steer, median',round(v[n//2],2),'p25',round(v[n//4],2))
