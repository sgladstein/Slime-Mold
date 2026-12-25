import re,sys
# pick.py LOG: best 20 s window (30-180 s) by slime killed + soldier falls
rows={}
for l in open(sys.argv[1]):
    m=re.match(r'\s+t (\d+) s: mould (\d+), soldiers (\d+), bank (\d+),.*killed (\d+),',l)
    if m: t,mo,so,b,k=map(int,m.groups()); rows[t]=(mo,so,k)
ts=sorted(rows)
best=None
for a in ts:
    if a<30 or a+20 not in rows: continue
    b=a+20
    kill=rows[b][2]-rows[a][2]
    fall=sum(max(0,rows[t][1]-rows.get(t+1,rows[t])[1]) for t in range(a,b) if t in rows)
    sc=kill+300*fall
    if best is None or sc>best[0]: best=(sc,a,kill,fall)
print(best, 'end', ts[-1], rows[ts[-1]])
