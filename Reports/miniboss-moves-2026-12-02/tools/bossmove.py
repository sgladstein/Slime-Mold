import re,sys,glob,collections,math
tr=collections.defaultdict(list)
for f in sorted(glob.glob(sys.argv[1]+'/*.txt')):
    live={}
    for line in open(f,errors='replace'):
        if not line.startswith('boss '): continue
        kv=dict(re.findall(r'(\w+)=(\S+)',line))
        if ' formed ' in line: live.setdefault(kv['kind'],[]).append([]); continue
        if 'ended' in kv:
            L=live.get(kv['kind']);
            if L: tr[kv['kind']].append(L.pop(0))
            continue
        L=live.get(kv['kind'])
        if L and kv['near']!='inf':
            x,y=map(float,kv['at'].split(',')); L[0].append((kv['phase'],x,y,float(kv['near'])))
med=lambda x: sorted(x)[len(x)//2] if x else float('nan')
for k,T in tr.items():
    sp=[];stuck=0;tot=0;start=[];closing=[]
    for t in T:
        if t: start.append(t[0][3])
        for a,b in zip(t,t[1:]):
            if a[0] in('hunt','go','back') and b[0]==a[0]:
                d=math.hypot(b[1]-a[1],b[2]-a[2])/5; sp.append(d); tot+=1; stuck+= d<0.5
                closing.append((a[3]-b[3])/5)
    print(f"{k:9} startNear med {med(start):4.0f}  pace med {med(sp):4.1f} u/s  stuck {stuck}/{tot}  closing med {med(closing):4.1f} u/s")
