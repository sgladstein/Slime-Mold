import sys,math,collections
csv=sys.argv[1]
S=collections.defaultdict(dict); Q=collections.defaultdict(dict)
for l in open(csv):
    p=l.rstrip().split(',')
    if len(p)<12: continue
    t=int(p[1])
    if p[0]=='s': S[t][int(p[2])]=(int(p[3]),float(p[4]),float(p[5]),float(p[6]),float(p[7]))
    else: Q[t][int(p[2])]=(float(p[7]),float(p[8]),int(p[10]))
# episodes: per squad, constant steer runs
eps=[]; cur={}
for t in sorted(Q):
    for q,(sx,sy,col) in Q[t].items():
        st=(sx,sy)
        c=cur.get(q)
        if c and c['st']==st and c['end']==t-1: c['end']=t; c['col']=max(c['col'],col)
        else:
            if c and c['st']!=(0.0,0.0): eps.append((q,c))
            cur[q]=dict(st=st,start=t,end=t,col=col)
alongs=[]
res=[]
for q,c in eps:
    dur=(c['end']-c['start'])/15
    if dur<1.0: continue
    L=math.hypot(*c['st']); ux,uy=c['st'][0]/L,c['st'][1]/L
    def cen(t):
        m=[v for v in S[t].values() if v[0]==q]
        return (sum(v[1] for v in m)/len(m),sum(v[2] for v in m)/len(m),len(m)) if m else None
    a=cen(c['start']); b=cen(c['end'])
    if not a or not b: continue
    prog=((b[0]-a[0])*ux+(b[1]-a[1])*uy)/dur
    # per soldier along speed in steady part (after 0.5s)
    al=[]; ag=0; tot=0
    for t in range(c['start']+8,c['end']+1):
        for v in S[t].values():
            if v[0]!=q: continue
            x=v[3]*ux+v[4]*uy; al.append(x); tot+=1
            if x< -0.5: ag+=1
    alongs+=al
    res.append((round(c['start']/15,1),q,a[2],round(dur,1),round(prog,2),round(ag/max(1,tot),2),c['col'],c['st']))
alongs.sort(); n=len(alongs)
print('soldier along-steer speed pct', [round(alongs[int(n*p)],2) for p in (0.05,0.1,0.25,0.5,0.75,0.9)] if n else None)
for r in res: print(r)
