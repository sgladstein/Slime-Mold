import sys,math,collections; sys.path.insert(0,'/home/claude/ana')
from parse import load
def loadcsv(csv):
    pos=collections.defaultdict(list)
    for l in open(csv):
        if l[0]!='s': continue
        p=l.split(','); t=int(p[1])
        if t%15: continue
        pos[(t,int(p[3]))].append((2*float(p[4]),2*float(p[5])))
    return pos
def align(near,pos):
    best=None
    for off in range(0,300):
        e=[];
        for q,ts in near.items():
            for t,a in list(ts.items())[:30]:
                P=pos.get((off+t*15,q))
                if P and len(P)==a['n']:
                    x=sum(p[0] for p in P)/len(P); y=sum(p[1] for p in P)/len(P); e.append(math.hypot(x-a['x'],y-a['y']))
        if len(e)>10:
            m=sum(e)/len(e)
            if best is None or m<best[0]: best=(m,off)
    return best
if __name__=='__main__':
    log,csv=sys.argv[1],sys.argv[2]
    h,near,c=load(log); pos=loadcsv(csv)
    m,off=align(near,pos); print('offset',off,'err',round(m,2))
    for q,ts in near.items():
        for t,a in sorted(ts.items()):
            if t%20: continue
            P=pos.get((off+t*15,q))
            if not P: continue
            x=sum(p[0] for p in P)/len(P); y=sum(p[1] for p in P)/len(P)
            print(q,t,round(math.hypot(x-a['x'],y-a['y']),1),len(P),a['n'])
