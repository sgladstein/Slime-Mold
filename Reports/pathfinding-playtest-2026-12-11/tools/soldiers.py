"""Per-soldier faults in a replay path log (dish cells, 15 tps).
stuck: has a goal >3 cells away, speed <0.6 c/s for >=2 s, while not fighting (squad.fight==0)
lag: >= 2.5x squad median distance-to-centroid and > 12 cells, for >=3 s
wasd: steer held; soldier velocity component along steer < 0 (walks against) for >=1 s
"""
import sys,math,collections
csv=sys.argv[1]
S=collections.defaultdict(dict); Q=collections.defaultdict(dict)
for l in open(csv):
    p=l.rstrip().split(",")
    if len(p)<12: continue
    t=int(p[1])
    if t%3: continue
    if p[0]=='s':
        S[t][int(p[2])]=dict(q=int(p[3]),x=float(p[4]),y=float(p[5]),vx=float(p[6]),vy=float(p[7]),gx=float(p[8]),gy=float(p[9]),o=p[11])
    else:
        Q[t][int(p[2])]=dict(ax=float(p[3]),ay=float(p[4]),dx=float(p[5]),dy=float(p[6]),sx=float(p[7]),sy=float(p[8]),col=int(p[10]),fight=int(p[11]))
T=sorted(S)
run=collections.defaultdict(int); ev=[]; tot=collections.Counter()
def flush(key,kind,t,extra):
    n=run[key]
    if n: ev.append((kind,round((t-n*3)/15,1),round(n*3/15,1))+extra)
    run[key]=0
for t in T:
    sq=collections.defaultdict(list)
    for k,s in S[t].items(): sq[s['q']].append((k,s))
    for q,mem in sq.items():
        qq=Q[t].get(q,{})
        cx=sum(s['x'] for _,s in mem)/len(mem); cy=sum(s['y'] for _,s in mem)/len(mem)
        ds=sorted(math.hypot(s['x']-cx,s['y']-cy) for _,s in mem); med=ds[len(ds)//2]
        steer=(qq.get('sx',0),qq.get('sy',0)); man=steer!=(0.0,0.0)
        moving_sq = man or not math.isnan(qq.get('dx',float('nan')))
        for k,s in mem:
            sp=math.hypot(s['vx'],s['vy'])
            gd=math.hypot(s['gx']-s['x'],s['gy']-s['y']) if not math.isnan(s['gx']) else 0
            key=('stuck',k)
            if moving_sq and gd>3 and sp<0.6 and not qq.get('fight',0):
                run[key]+=1; tot['stuck_ticks']+=1
            else: 
                if run[key]>=10: flush(key,'stuck',t,(k,q,len(mem),'man' if man else 'dest',round(s['x']),round(s['y'])))
                run[key]=0
            d=math.hypot(s['x']-cx,s['y']-cy); key=('lag',k)
            if len(mem)>=3 and d>max(12,2.5*med) and moving_sq:
                run[key]+=1
            else:
                if run[key]>=15: flush(key,'lag',t,(k,q,len(mem),'man' if man else 'dest',round(d),round(s['x']),round(s['y'])))
                run[key]=0
            if man:
                tot['man_ticks']+=1
                L=math.hypot(*steer); along=(s['vx']*steer[0]+s['vy']*steer[1])/L
                key=('wasd',k)
                if along< -0.5:
                    run[key]+=1; tot['against_ticks']+=1
                else:
                    if run[key]>=5: flush(key,'against',t,(k,q,len(mem),round(s['x']),round(s['y'])))
                    run[key]=0
                if along<0.5*10/2: tot['man_slow_ticks']+=1
print(dict(tot))
c=collections.Counter(e[0] for e in ev); print(dict(c))
for e in ev: print(e)
