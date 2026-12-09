import sys,re,collections
G=collections.defaultdict(lambda:{'M':{},'raids':[],'end':None})
for l in open(sys.argv[1]):
    m=re.match(r'MUSTER (\S+) (.*)',l.rstrip())
    if not m: continue
    tag,rest=m.groups(); g=G[tag]
    m=re.match(r'muster t=(\d+) n=(\d+) o5=(\d+) o6=(\d+) o7=(\d+) cells7=\d+ march=(\d+) most=([\d.]+) ready=(\d+) born=(\d+) killed=(\d+) soldiers=(\d+)(?: bit=(\d+) bithp=(\d+))?(?: lunge=(\d+) mass=([\d.]+))?',rest)
    if m:
        v=[float(x) if x is not None else 0.0 for x in m.groups()]; g['M'][int(v[0])]=v; continue
    m=re.match(r'\s*raid (\d+) at t ([\d.]+) s:.*holding (\d+) walkers.*size (\d+)%',rest)
    if m: g['raids'].append((float(m.group(2)),int(m.group(3)),int(m.group(4)))); continue
    m=re.match(r'\s*t (\d+) s: mould (\d+), soldiers (\d+).*?(ended: [a-z ]+)?(;|$)',rest)
    if m: g['end']=(int(m.group(1)),int(m.group(2)),int(m.group(3)),m.group(4) or 'time')
def waves(M,thr=300,lo=100,col=5):
    w=[];on=False
    for t in sorted(M):
        mr=M[t][col]
        if mr>=thr and not on: on=True;start=t;peak=mr
        elif on:
            peak=max(peak,mr)
            if mr<lo: on=False;w.append((start,t,int(peak)))
    if on: w.append((start,max(M),int(peak)))
    return w
def mmss(s): return f"{int(s)//60}:{int(s)%60:02d}"
for tag in sorted(G,key=lambda t:(t.split('-')[2],t.split('-')[1],t.split('-')[0])):
    g=G[tag]; M=g['M']; e=g['end']
    if 'p3' in tag or 'p4' in tag: continue
    if not M: continue
    lun=any(M[t][13]>0 for t in M)
    w=waves(M,col=13 if lun else 5)
    ev=[(t,s) for t,s,_ in g['raids']] if tag.startswith('ctl') else [(a,p) for a,b,p in w]
    first=mmss(ev[0][0]) if ev else 'none'
    gaps=[ev[i+1][0]-ev[i][0] for i in range(len(ev)-1)]
    peakm=max((M[t][5] for t in M),default=0)
    sold=[int(M[t][10]) for t in (60,120,180,240,300,360,420,480,540,599) if t in M]
    mould=[int(M[t][1]) for t in (60,120,180,240,300,360,420,480,540,599) if t in M]
    print(f"{tag:22s} end {e[3]:13s} at {mmss(e[0])} first {first:5s} n {len(ev)} gaps {[int(x) for x in gaps]} peak {int(peakm)}")
    print(f"   events {[ (mmss(t),s) for t,s in ev]}")
    print(f"   mould/min {mould}")
    print(f"   soldiers/min {sold}  killed {int(M[max(M)][9])} bitten-dead {int(M[max(M)][11])} bithp {int(M[max(M)][12])}")
