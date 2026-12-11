import sys,math,collections
for csv in sys.argv[1:]:
    C={}
    for l in open(csv):
        if l[0]!='q': continue
        p=l.rstrip().split(',')
        C[(int(p[1]),int(p[2]))]=(int(p[10]),(float(p[7]),float(p[8])))
    on=[];prev={};start={};runs=[]; mt=0
    for (t,q),(c,st) in sorted(C.items()):
        if st!=(0.0,0.0): mt+=1
        pc=prev.get(q,0)
        if c and not pc: start[q]=t
        if pc and not c: runs.append(((t-start[q])/15, round(start[q]/15,1)))
        prev[q]=c
    d=sorted(r[0] for r in runs)
    print(csv,'steered s',round(mt/15),'column spells',len(runs),'durations med',d[len(d)//2] if d else None,'short(<1.5s)',sum(x<1.5 for x in d))
