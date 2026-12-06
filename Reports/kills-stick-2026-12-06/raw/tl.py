import sys,re,math
F=sys.argv[1]
cr={};crys=[];near={};tl={}
for L in open(F):
    if L.startswith('map crystal='):
        m=re.match(r'map crystal=(\d+) at=(\d+),(\d+) r=([\d.]+) cells=(\d+)',L)
        if m: crys.append((int(m[1]),int(m[2]),int(m[3]),float(m[4]),int(m[5])))
    elif L.startswith('crystals t='):
        p=L.split(); t=int(p[1][2:]); cr[t]=[x.split('/') for x in p[2:]]
    elif L.startswith('near t='):
        m=re.match(r'near t=(\d+) q=(\d+) n=(\d+) at=([\d.-]+),([\d.-]+)',L)
        if m: near[int(m[1])]=(int(m[3]),float(m[4]),float(m[5]))
    elif L.startswith('t='):
        tl[int(L.split()[0][2:])]=L.strip()
print(crys)
# squad distance to each crystal every 10s
ts=sorted(cr)
hdr='t     sq_at      '+' '.join('%5d'%c[0] for c in crys)
print(hdr)
for t in ts:
    n=near.get(t)
    row=[]
    for i,c in enumerate(crys):
        ch,dr,cov,fl=cr[t][i]
        d=math.hypot(n[1]-c[1],n[2]-c[2]) if n else 999
        mark='*' if d<c[3]+25 else ' '
        row.append('%4s%s%s'%(cov,fl[0] if fl[0] in 'hg' else '.',mark))
    print('%4d %4s %-9s'%(t,n[0] if n else '-', '%d,%d'%(n[1],n[2]) if n else '-'),' '.join(row))
