import sys,re,os
def first(rows,th):
    for s,c in rows:
        if s>=0 and c>=th: return s
    return None
for f in sys.argv[1:]:
    rows=[];held=[];lost=[]
    for l in open(f,errors='replace'):
        if l.startswith('clear t='):
            m=dict(re.findall(r'(\w+)=([\-\d.]+)',l))
            s=float(m['since']); rows.append((s,int(m['cover'])))
            held.append((s,int(m['held']))); lost.append((s,float(m.get('lost','nan'))))
    if not rows: print(os.path.basename(f),'no rows'); continue
    def mean(a,b):
        v=[c for s,c in rows if a<=s<b]; return sum(v)/len(v) if v else float('nan')
    rh=next((s for s,h in held if s>=0 and h==1),None)
    lo=[(s,l) for s,l in lost if s in (-30,-1,0,10,20,40,60)]
    print(f"{os.path.basename(f):28s} first10={first(rows,10)} first30={first(rows,30)} first100={first(rows,100)} retaken={rh} mean0-20={mean(0,20):.0f} 20-40={mean(20,40):.0f} 40-60={mean(40,60):.0f} 60-90={mean(60,90):.0f} last={rows[-1][0]:.0f} lost@{lo}")
