# The box's test fight (C) against the fitted formula (A), scored on the
# gun lab arena's measurements (truth): singles on planets 1, 3, 5 (median
# of 3 seeds, kills a soldier-second alive) and combos on planet 1.
import re,math,statistics as st,sys,os
def kv(l): return dict(re.findall(r'(\w+)=(\S+)',l))
tf=sys.argv[1] if len(sys.argv)>1 else 'gpu-test-fight.log'
METRIC=sys.argv[2] if len(sys.argv)>2 else 'rate'
C={};A={}
for l in open(tf):
    if l.startswith('testfight '):
        d=kv(l); key=(int(d['depth']),d['gun']+' '+d['deck']); box=d['box'].split(',')[0]
        secs=max(0.5,float(d['secs'])); rate=float(d.get(METRIC,d.get('rate',int(d['kills'])/secs)))
        C.setdefault(key,{}).setdefault(box,[]).append(rate)
    elif l.startswith('testfight-gun') and 'est=' in l:
        d=kv(l); key=(int(d['depth']),d['gun']+' '+d['deck']); a,b=d['est'].split('/'); A[key]=(float(a),float(b))
def c(key,box):
    r=C.get(key,{}).get(box); b=C.get((key[0],'rifle none'),{}).get(box)
    return st.mean(r)/st.mean(b) if r and b else None
# truth: singles from the fit logs (median of seed ratios), combos from the planet-1 logs
def load(files,mode=None,alive=True):
    R={}
    for f in files:
        if not os.path.exists(f): continue
        for l in open(f):
            if not l.startswith('gunlab') or 'how=timeout' in l or 'how=unfit' in l: continue
            d=kv(l)
            if mode and d.get('mode')!=mode: continue
            v=float(d['killed'])/(max(1.0,float(d['alive_secs'])) if alive and 'alive_secs' in d else 1.0)
            R.setdefault(int(d['depth']),{}).setdefault(d['gun']+' '+d['deck'],{})[int(d['seed'])]=v
    return R
def truth(R,depth,name):
    T=R.get(depth,{}); b=T.get('rifle none',{}); s=T.get(name,{})
    r=[s[k]/b[k] for k in s if k in b]
    return st.median(r) if r else None
fs=load(['gpu-fit-stand.log']); fc=load(['gpu-fit-close.log'])
cs=load(['gpu-arena.log','gpu-arena-ab.log'],alive=False); cc=load(['gpu-walkin-reference.log'],alive=False)
for k in list(A):
    r=A.get((k[0],'rifle none'))
    if r and k[1]!='rifle none': A[k]=(A[k][0]/r[0],A[k][1]/r[1])
A={k:v for k,v in A.items() if k[1]!='rifle none'}
rows=[]
for (depth,name) in sorted(C):
    if name=='rifle none': continue
    ts=truth(fs,depth,name) or (truth(cs,depth,name) if depth==1 else None)
    tc=truth(fc,depth,name) or (truth(cc,depth,name) if depth==1 else None)
    a=A.get((depth,name)); cl=c((depth,name),'lump'); ch=c((depth,name),'charge')
    rows.append((depth,name,ts,tc,a,cl,ch))
    f=lambda x:'  -  ' if x is None else f'{x:5.2f}'
    print(f'P{depth} {name:>28}  stand: game {f(ts)} A {f(a[0] if a else None)} box {f(cl)}   walk-in: game {f(tc)} A {f(a[1] if a else None)} box-charge {f(ch)}')
def score(lbl,pairs):
    e=[abs(math.log(x/t)) for x,t in pairs if x and t and x>0 and t>0]
    if e: print(f'{lbl}: n={len(e)} median off x{math.exp(st.median(e)):.2f} worst x{math.exp(max(e)):.2f} within 1.25x {sum(x<math.log(1.25) for x in e)}')
score('stand A  ',[(r[4][0] if r[4] else None,r[2]) for r in rows])
score('stand box',[(r[5],r[2]) for r in rows])
score('walk  A  ',[(r[4][1] if r[4] else None,r[3]) for r in rows])
score('walk  box',[(r[6],r[3]) for r in rows])
# rank agreement (Spearman) per planet, stand
def spearman(x,y):
    import itertools
    n=len(x)
    if n<3: return None
    rk=lambda v:[sorted(v).index(a) for a in v]
    rx,ry=rk(x),rk(y)
    d=sum((a-b)**2 for a,b in zip(rx,ry))
    return 1-6*d/(n*(n*n-1))
for depth in (1,3,5):
    for lbl,ti,ai,bi in [('stand',2,0,5),('walk',3,1,6)]:
        R=[r for r in rows if r[0]==depth and r[ti] and r[4] and r[bi]]
        if len(R)>=3:
            print(f'P{depth} {lbl} rank vs game: A {spearman([r[4][ai] for r in R],[r[ti] for r in R]):.2f}  box {spearman([r[bi] for r in R],[r[ti] for r in R]):.2f}  (n={len(R)})')
singles={'rifle rate','rifle blast','rifle wide','rifle scatter','rifle pierce','rifle split','rifle bomb','scatter none'}
print('--- combos only (out of sample for A), planet 1')
score('stand A  ',[(r[4][0] if r[4] else None,r[2]) for r in rows if r[1] not in singles])
score('stand box',[(r[5],r[2]) for r in rows if r[1] not in singles])
score('walk  A  ',[(r[4][1] if r[4] else None,r[3]) for r in rows if r[1] not in singles])
score('walk  box',[(r[6],r[3]) for r in rows if r[1] not in singles])
print('--- singles only (A is fitted on these)')
score('stand box',[(r[5],r[2]) for r in rows if r[1] in singles])
score('walk  box',[(r[6],r[3]) for r in rows if r[1] in singles])
