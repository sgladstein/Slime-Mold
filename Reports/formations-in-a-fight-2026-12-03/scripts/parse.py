import re,os,glob,sys
from math import comb
rows={}
for d in glob.glob('out/*'):
    parts=os.path.basename(d).split('-')
    R,scen,sh,sp,seed=parts
    L=open(d+'/log.txt').read().splitlines()
    last=None;hp=0;end=None
    for l in L:
        m=re.match(r'^  t (\d+) s: mould (\d+), soldiers (\d+),.*shots (\d+), killed (\d+)',l)
        if m:
            last=tuple(map(int,m.groups()))
            if 'ended' in l and end is None: end=int(m.group(1))
        m=re.match(r'^  squad: touching .*health (\d+) mean',l)
        if m: hp=int(m.group(1))
    if not last: continue
    t,mould,sold,shots,killed=last
    rows[(R,scen,sh+' '+sp,int(seed))]=dict(t=t,mould=mould,sold=sold,hp=sold*hp,shots=shots,killed=killed,end=end)
def sign_p(w,l):
    n=w+l
    if n==0: return 1.0
    k=min(w,l); return min(1.0,2*sum(comb(n,i) for i in range(k+1))/2**n)
scens=sorted(set(k[1] for k in rows)); rules=['none','block','arc','guard','splash','bg','bgs']
shapes=['blob tight','blob wide','ring tight','line tight','line wide']
for scen in scens:
    print('==',scen,' (mean alive / mean slime left / mean shots; n games)')
    print(f"{'':8}"+''.join(f"{s:>22}" for s in shapes))
    for R in rules:
        cells=[]
        for sh in shapes:
            r=[v for k,v in rows.items() if k[0]==R and k[1]==scen and k[2]==sh]
            if not r: cells.append(f"{'-':>22}"); continue
            m=lambda f: sum(x[f] for x in r)/len(r)
            cells.append(f"{m('sold'):5.1f} {m('mould'):5.0f} {m('shots'):4.0f} n{len(r):<2}".rjust(22))
        print(f"{R:8}"+''.join(cells))
    print()
# paired: within each rule, each shape vs blob tight on slime left
for scen in scens:
    print('==',scen,'paired vs blob tight, slime left (fewer better): better-worse p')
    for R in rules:
        out=[]
        for sh in shapes[1:]:
            seeds=[s for s in range(1,15) if (R,scen,sh,s) in rows and (R,scen,'blob tight',s) in rows]
            w=sum(rows[(R,scen,sh,s)]['mould']<rows[(R,scen,'blob tight',s)]['mould'] for s in seeds)
            l=sum(rows[(R,scen,sh,s)]['mould']>rows[(R,scen,'blob tight',s)]['mould'] for s in seeds)
            out.append(f"{sh}: {w}-{l} p{sign_p(w,l):.2f}")
        print(f"  {R:7} "+' | '.join(out))
print()
for scen in scens:
    print('==',scen,'paired vs blob tight, soldiers left (more better): better-worse p')
    for R in rules:
        out=[]
        for sh in shapes[1:]:
            seeds=[s for s in range(1,15) if (R,scen,sh,s) in rows and (R,scen,'blob tight',s) in rows]
            if not seeds: continue
            w=sum(rows[(R,scen,sh,s)]['sold']>rows[(R,scen,'blob tight',s)]['sold'] for s in seeds)
            l=sum(rows[(R,scen,sh,s)]['sold']<rows[(R,scen,'blob tight',s)]['sold'] for s in seeds)
            out.append(f"{sh}: {w}-{l} p{sign_p(w,l):.2f}")
        if out: print(f"  {R:7} "+' | '.join(out))
# each rule vs none, same shape
print()
for scen in scens:
    print('==',scen,'rule vs none, same shape: soldiers left better-worse, slime left better-worse')
    for R in rules[1:]:
        out=[]
        for sh in shapes:
            seeds=[s for s in range(1,15) if (R,scen,sh,s) in rows and ('none',scen,sh,s) in rows]
            if not seeds: continue
            a=sum(rows[(R,scen,sh,s)]['sold']>rows[('none',scen,sh,s)]['sold'] for s in seeds); b=sum(rows[(R,scen,sh,s)]['sold']<rows[('none',scen,sh,s)]['sold'] for s in seeds)
            c=sum(rows[(R,scen,sh,s)]['mould']<rows[('none',scen,sh,s)]['mould'] for s in seeds); d=sum(rows[(R,scen,sh,s)]['mould']>rows[('none',scen,sh,s)]['mould'] for s in seeds)
            out.append(f"{sh}: {a}-{b}, {c}-{d}")
        if out: print(f"  {R:7} "+' | '.join(out))
