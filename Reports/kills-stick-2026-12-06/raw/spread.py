import sys,re,math,os
def est(c):
    if c=='.': return 0
    if c.isdigit(): d=int(c); return 1 if d==1 else 1.5*2**(d-1)
    d=ord(c)-ord('a')+10; return 1.5*2**(d-1)
for F in sys.argv[1:]:
    crys=[];out=[]
    for L in open(F):
        if L.startswith('map crystal='):
            m=re.match(r'map crystal=(\d+) at=(\d+),(\d+) r=([\d.]+)',L); crys.append((int(m[2]),int(m[3]),float(m[4])))
        elif L.startswith('slime t='):
            p=L.split(); t=int(p[1][2:]); u=int(p[2][5:]); rows=p[6].split('/')
            tot=0;opn=0;nb=0;far=0
            for y,row in enumerate(rows):
                for x,c in enumerate(row):
                    n=est(c)
                    if not n: continue
                    nb+=1; tot+=n
                    cx,cy=(x+.5)*u,(y+.5)*u
                    d=min((math.hypot(cx-a,cy-b)-r) for a,b,r in crys)
                    if d>u: opn+=n
                    if d>3*u: far+=n
            out.append((t,tot,opn/max(tot,1),far/max(tot,1),nb))
    print('==',os.path.basename(F)[:20])
    for t,tot,o,f,nb in out:
        if t%60==0: print('  t=%4d slime~%6d open=%3.0f%% far=%3.0f%% bins=%3d'%(t,tot,100*o,100*f,nb))
