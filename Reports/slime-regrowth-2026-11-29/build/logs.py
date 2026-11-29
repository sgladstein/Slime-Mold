import re,glob,os,json,sys
games=[]
for f in sorted(glob.glob('/tmp/claude-0/pl/logs/*.txt')):
    head=open(f).readline()
    m=re.search(r' planet=(\d+)',head)
    if not m: continue
    p=int(m.group(1)); tier=(re.search(r'tier=(\w+)',head) or [None,'?'])[1]
    mission=(re.search(r'mission=(\S+)',head) or [None,''])[1]
    ts=[];ms=[];end=''
    for l in open(f):
        if l.startswith('t='):
            mm=re.match(r't=(\d+) mould=(\d+)',l)
            if mm and (not ts or int(mm.group(1))>ts[-1]): ts.append(int(mm.group(1))); ms.append(int(mm.group(2)))
        elif l.startswith('end '): end=l[4:].strip()
    if len(ts)<60: continue
    games.append(dict(name=os.path.basename(f)[:19],planet=p,tier=tier,mission=mission,t=ts,m=ms,end=end))
json.dump(games,open('/tmp/claude-0/rg/an/games.json','w'))
print(len(games))
# per game
for g in games:
    ts,ms=g['t'],g['m']; land=ms[0]; roof=2*land; peak=max(ms)
    near=sum(v>=0.9*roof for v in ms)/len(ms)
    t90=next((t for t,v in zip(ts,ms) if v>=0.9*roof),None)
    # drop episodes: fall >=25% of the 30s-before max within 30 s, then what it regained in next 60 s
    eps=[]
    i=0
    while i<len(ms):
        lo=max(0,i-30); hi=max(ms[lo:i+1]); 
        if i>0 and ms[i]<=0.75*hi:
            # find min in next 15s
            j=min(range(i,min(len(ms),i+15)),key=lambda k:ms[k])
            if j+60<len(ms):
                eps.append((ts[j],hi,ms[j],ms[j+60],(ms[j+60]-ms[j])/60))
            i=j+60
        else: i+=1
    g['eps']=eps
    print(g['name'],g['planet'],g['tier'],len(ts),land,peak,round(peak/land,2),round(near,2),t90,[(e[0],e[1],e[2],e[3],round(e[4])) for e in eps][:4],g['end'][:30])
json.dump(games,open('/tmp/claude-0/rg/an/games.json','w'))
