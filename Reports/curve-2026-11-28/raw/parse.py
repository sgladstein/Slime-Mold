import re,json,sys,collections
t=open(sys.argv[1],'rb').read().decode('utf-16')
rows=[]
for line in t.splitlines():
    if not line.startswith('CURVE'): continue
    h=dict(re.findall(r'(\w+)=(\S+)',line.split(' league ')[0]))
    if 'skipped' in line:
        rows.append(dict(arm=h['arm'],step=int(h['step']),seed=int(h['seed']),pip=h['pip'],skip=True)); continue
    kv=dict(re.findall(r' (\w+)=(\S+)',line))
    r=dict(arm=h['arm'],step=int(h['step']),seed=int(h['seed']),pip=h['pip'],skip=False,
      tier=kv.get('tier'),how=kv.get('how'),won=int(kv.get('won',0)),secs=float(kv.get('secs',0)),
      alive=int(kv.get('alive',0)),bought=int(kv.get('bought',0)),income=int(kv.get('income',0)),
      fell=int(kv.get('fell_end',0)),bank=int(kv.get('bank',0)),stall=int(kv.get('stall',0)))
    rows.append(r)
# keep last row per key
d={}
for r in rows: d[(r['arm'],r['step'],r['seed'],r['pip'])]=r
rows=list(d.values())
json.dump(rows,open('rows.json','w'))
c=collections.Counter((r['arm'],r['skip']) for r in rows); print(c)
for arm in ['scott','main','kitecards']:
    print(arm, sum(r.get('won',0) for r in rows if r['arm']==arm and not r['skip']))
tiers={}
for r in rows:
    if not r['skip']: tiers.setdefault(r['step'],set()).add(r['tier'])
print(tiers)
