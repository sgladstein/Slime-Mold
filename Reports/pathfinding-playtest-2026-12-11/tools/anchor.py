import sys,math,collections
for csv in sys.argv[1:]:
    A={}
    for l in open(csv):
        if l[0]!='q': continue
        p=l.rstrip().split(',')
        A[(int(p[1]),int(p[2]))]=(float(p[3]),float(p[4]),float(p[7]),float(p[8]),int(p[10]))
    sp=[];jumps=[]
    for (t,q),a in A.items():
        b=A.get((t+1,q))
        if not b or math.isnan(a[0]) or math.isnan(b[0]): continue
        v=math.hypot(b[0]-a[0],b[1]-a[1])*15
        sp.append(v)
        if v>20: jumps.append((round(t/15,1),q,round(v,1),a[4],b[4],(a[2],a[3]),(b[2],b[3])))
    sp.sort(); n=len(sp)
    print(csv,n,[round(sp[int(n*p)],1) for p in (.5,.9,.99,.999)],len(jumps))
    for j in jumps[:15]: print('  ',j)
