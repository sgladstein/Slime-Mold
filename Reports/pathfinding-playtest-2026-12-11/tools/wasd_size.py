import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
B=collections.defaultdict(list); B1=collections.defaultdict(list); BD=collections.defaultdict(list)
for f in sorted(glob.glob(D+'2026-12-11*.txt')):
    h,near,c=load(f)
    for q,ts in near.items():
        run=0
        for t in sorted(ts):
            a=ts[t]; b=ts.get(t+1)
            if a['steer']!=(0,0): run+=1
            else: run=0
            if not b or b['n']!=a['n']: continue
            n=a['n']; k='1-5' if n<=5 else '6-12' if n<=12 else '13-25' if n<=25 else '26+'
            if a['steer']!=(0,0) and b['steer']==a['steer']:
                L=math.hypot(*a['steer']); along=((b['x']-a['x'])*a['steer'][0]+(b['y']-a['y'])*a['steer'][1])/L
                (B if run>=3 else B1)[k].append(along)
            if a['dest'] and a['dest']==b['dest'] and a['steer']==(0,0) and math.hypot(a['dest'][0]-a['x'],a['dest'][1]-a['y'])>40:
                BD[k].append(math.hypot(b['x']-a['x'],b['y']-a['y']))
def show(name,B):
    for k in ('1-5','6-12','13-25','26+'):
        v=sorted(B[k]); n=len(v)
        if n: print(name,k,n,'median',round(v[n//2],1),'p25',round(v[n//4],1),'share<8',round(sum(x<8 for x in v)/n,2))
show('WASD held 3s+',B); show('WASD first 2s',B1); show('sent, >40 away',BD)
