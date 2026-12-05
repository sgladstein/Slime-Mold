import sys,re,os
for f in sys.argv[1:]:
    rows=[]
    for l in open(f,errors='replace'):
        if l.startswith('clear t='):
            m=dict(re.findall(r'(\w+)=([\-\d.]+)',l)); rows.append({k:float(v) for k,v in m.items()})
    if not rows: print(os.path.basename(f),'no rows'); continue
    letgo=next((r for r in rows if r['held']==0),None)
    end=next((r for r in rows if r['since']>=0),None)
    def first(th):
        r=next((r for r in rows if r['since']>=0 and r['cover']>=th),None); return None if r is None else int(r['since'])
    g0=next((r for r in rows if r['held']==0 and r['gain']>0),None)
    g1=next((r for r in rows if r['held']==0 and r['gain']>=1 and r['since']>-30 and (letgo and r['t']>letgo['t'])),None)
    ret=next((r for r in rows if r['since']>=0 and r['held']==1),None)
    mean=lambda a,b:(lambda v: sum(v)/len(v) if v else float('nan'))([r['cover'] for r in rows if a<=r['since']<b])
    print(f"{os.path.basename(f):18s} letgo since={letgo['since'] if letgo else None:.0f} dread@letgo={letgo['dread'] if letgo else -1:.0f} dread@end={end['dread']:.0f} gain>0 at since={g0['since'] if g0 else None} gain=1 at since={g1['since'] if g1 else None} | cover>=10:{first(10)} >=30:{first(30)} >=100:{first(100)} retaken:{None if ret is None else int(ret['since'])} | mean cover 0-20 {mean(0,20):.0f} 20-40 {mean(20,40):.0f} 40-60 {mean(40,60):.0f} 60-90 {mean(60,90):.0f} 90-150 {mean(90,151):.0f}")
