import sys,math,collections
csv=sys.argv[1]
S=collections.defaultdict(list); Q={}
for l in open(csv):
    p=l.rstrip().split(',')
    if len(p)<12: continue
    t=int(p[1])
    if t%5: continue
    if p[0]=='s': S[t].append((int(p[3]),float(p[6]),float(p[7]),p[11]))
    else: Q[(t,int(p[2]))]=(float(p[5]),float(p[6]),float(p[7]),float(p[8]))
# episodes: dest set (not NaN) then dest cleared -> arrival; settle = first t after where <10% members moving >1 c/s for 1s
eps=[];state={}
for t in sorted(S):
    for q in set(s[0] for s in S[t]):
        qq=Q.get((t,q)); 
        if not qq: continue
        has=not math.isnan(qq[0])
        st=state.get(q)
        if has and not st: state[q]={'start':t}
        if not has and st and 'arr' not in st: st['arr']=t
        if st and 'arr' in st:
            mem=[s for s in S[t] if s[0]==q]
            mov=sum(math.hypot(s[1],s[2])>1 for s in mem)/max(1,len(mem))
            if mov<0.1:
                st.setdefault('calm',0); st['calm']+=1
                if st['calm']>=3:
                    eps.append((q,round(st['start']/15,1),round((st['arr']-st['start'])/15,1),round((t-st['arr'])/15,1),len(mem))); state[q]=None
            else: st['calm']=0
            if (t-st['arr'])>15*30: eps.append((q,round(st['start']/15,1),round((st['arr']-st['start'])/15,1),'>30',len(mem))); state[q]=None
for e in eps: print(e)
