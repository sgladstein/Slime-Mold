import json,statistics as st
rows=json.load(open('rows.json'))
tiers={1:'Drifter',2:'Sprawler',3:'Trunk',4:'Trunk',5:'Swarmer',6:'Swarmer',7:'Sporer',8:'Sporer',9:'Sleeper',10:'Grudge',11:'Grudge',12:'Dozer'}
out=[]
for step in range(1,13):
  for pip in ['safe','fair','hard']:
    cell={'step':step,'tier':tiers[step],'pip':pip}
    for arm in ['scott','main','kitecards']:
      rs=[r for r in rows if r['arm']==arm and r['step']==step and r['pip']==pip and not r['skip']]
      if not rs: cell[arm]=None; continue
      w=[r for r in rs if r['won']]
      cell[arm]=dict(n=len(rs),won=len(w),seeds=[r['seed'] for r in rs if r['won']],
        win_secs=round(st.median([r['secs'] for r in w])) if w else None,
        secs=round(st.mean([r['secs'] for r in rs])),
        fell=round(st.mean([r['fell'] for r in rs]),1),
        income=round(st.mean([r['income'] for r in rs])),
        bought=round(st.mean([r['bought'] for r in rs]),1),
        alive=round(st.mean([r['alive'] for r in rs]),1))
    if cell['scott'] or cell['main']: out.append(cell)
json.dump(out,open('table.json','w'))
for c in out:
  s=c['scott'];m=c['main']
  print(c['step'],c['tier'],c['pip'],'scott',s and (s['won'],s['n'],s['win_secs'],s['fell'],s['income']),'main',m and (m['won'],m['n']))
