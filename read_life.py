import re,sys,collections
rows=collections.defaultdict(dict)
for p in sys.argv[1:]:
    for l in open(p,errors='replace'):
        l=re.sub(r'^\S+Z ','',l.rstrip())
        if l.startswith('LIFE arm='):
            kv=dict(x.split('=',1) for x in l.split() if '=' in x)
            k=(int(kv['step'].rstrip('f')),kv['seed'])
            t=int(kv['t']); rows[k].setdefault('life',[]).append((t,int(kv['mould']),int(kv['killed']),int(kv['starved']),int(kv['born']),int(kv['withered'])))
        elif l.startswith('LAND arm='):
            kv=dict(x.split('=',1) for x in l.split() if '=' in x)
            k=(int(kv['step'].rstrip('f')),kv['seed'])
            m=re.search(r'landed (\d+)',l); c=re.search(r'ceiling (\d+)',l); h=re.search(r'holds (\d+) crystals',l)
            rows[k]['landed']=int(m.group(1)); rows[k]['ceil']=int(c.group(1)); rows[k]['holds']=int(h.group(1))
        elif l.startswith('LOOK arm=') and 'ended' in l:
            kv=dict(x.split('=',1) for x in l.split()[:4] if '=' in x)
            k=(int(kv['step'].rstrip('f')),kv['seed'])
            rows[k]['end']=l.split('ended:')[1].strip()
print("step seed landed ceil holds | t_last mould killed starved born withered | ended")
for k in sorted(rows):
    r=rows[k]; life=sorted(r.get('life',[]))
    last=life[-1] if life else (0,0,0,0,0,0)
    a90=[x for x in life if x[0]<=90]; a90=a90[-1] if a90 else last
    print(k[0],k[1],r.get('landed'),r.get('ceil'),r.get('holds'),'|',*a90,'|',r.get('end','-'))
