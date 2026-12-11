import sys,math,collections
res=collections.defaultdict(list)
for csv in sys.argv[1:]:
    S=collections.defaultdict(list); Q={}
    for l in open(csv):
        p=l.rstrip().split(',')
        if len(p)<12: continue
        t=int(p[1])
        if p[0]=='s': S[t].append((int(p[3]),float(p[6]),float(p[7])))
        else: Q[(t,int(p[2]))]=(float(p[7]),float(p[8]),int(p[10]))
    T=sorted(S)
    for t0 in T:
        if t0%15: continue
        for q in set(s[0] for s in S[t0]):
            sts=[Q.get((t,q)) for t in range(t0,t0+15)]
            if any(s is None for s in sts): continue
            st=(sts[0][0],sts[0][1])
            if st==(0,0) or any((s[0],s[1])!=st for s in sts): continue
            cols=[s[2] for s in sts]; tog=sum(1 for a,b in zip(cols,cols[1:]) if a!=b)
            L=math.hypot(*st); ux,uy=st[0]/L,st[1]/L
            al=[]; 
            for t in range(t0,t0+15):
                for s in S.get(t,[]):
                    if s[0]==q: al.append(s[1]*ux+s[2]*uy)
            n=sum(1 for s in S[t0] if s[0]==q)
            key=('toggle' if tog else ('column' if cols[0] else 'formation'),'big' if n>12 else 'small')
            res[key].append(sum(al)/len(al))
for k,v in sorted(res.items()):
    v.sort(); n=len(v); print(k,n,'mean along-steer speed median',round(v[n//2],2),'p25',round(v[n//4],2), 'mean',round(sum(v)/n,2))
