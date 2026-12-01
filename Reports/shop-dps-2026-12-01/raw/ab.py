import re,sys,math,statistics as st,subprocess,os,json
logs=['gpu-arena-a.log','gpu-arena-b.log','gpu-arena-c.log','gpu-arena-d.log']
runs={}
for f in logs:
    if not os.path.exists(f): continue
    for line in open(f):
        if not line.startswith('gunlab') or 'how=timeout' in line or 'how=unfit' in line: continue
        kv=dict(re.findall(r'(\w+)=(\S+)',line))
        if kv['depth']!='1': continue
        runs.setdefault(kv['gun']+' '+kv['deck'],{})[int(kv['seed'])]=int(kv['killed'])
base=runs['rifle none']
def m(name):
    s=runs.get(name,{})
    r=[s[k]/base[k] for k in s if k in base]
    return (st.mean(r),min(r),max(r),len(r)) if r else None
# shop formula numbers (planet 1), rifle = 10
shop={'rifle rate':20,'rifle pierce':20,'rifle split':24.7,'rifle blast':57.6,'rifle bomb':10,'rifle wide':15.62,'rifle scatter':16.91,'rifle delay':16.40,'scatter none':24,'carbine none':22,
 'rifle wide+blast':147.46,'rifle pierce+blast':115.2,'rifle multicast+blast+blast':115.2,'rifle trigger+blast+blast':115.2,'rifle rate+wide+blast':294.91,'rifle split+blast':72.3,'rifle scatter+blast':72.21,'rifle rate+pierce':40,'rifle pierce+split':34.7,'rifle rate+blast':115.2,'carbine blast':126.72,'scatter blast':138.24}
singles=['rifle rate','rifle pierce','rifle split','rifle blast','rifle bomb','rifle wide','rifle scatter','rifle delay','scatter none']
M={k:m(k) for k in list(shop)}
for k in singles: print('single',k,M[k])
g=lambda k:M[k][0]
alpha=math.log(g('rifle rate'))/math.log(2)
pierce=g('rifle pierce')-1
split=25*(g('rifle split')-1)/36.75
ring=25*(g('rifle blast')-1)/119
ex={'rifle wide':(15.62-10)/10*25,'rifle scatter':(16.91-10)/10*25,'rifle delay':(16.40-10)/10*25}
pop=sum(e*(g(k)-1)*25 for k,e in ex.items())/sum(e*e for e in ex.values())
beta=math.log(g('scatter none')/0.6**alpha)/math.log(4)
bomb=g('rifle bomb')
cal=dict(alpha=alpha,ring=ring,pop=pop,pierce=pierce,split=split,beta=beta,bomb=bomb)
print('A factors',{k:round(v,3) for k,v in cal.items()})
json.dump(cal,open('cal.json','w'))

# ---- method A predictions (the formula with the fitted factors), from the game binary
env=dict(os.environ, VK_ICD_FILENAMES='/usr/share/vulkan/icd.d/lvp_icd.json', DPS_EST='1',
         DPS_CAL=','.join(str(cal[k]) for k in ['alpha','ring','pop','pierce','split','beta','bomb']))
def a_pred(name):
    gun,deck=name.split(' ')
    out=subprocess.run(['/home/claude/Slime-Mold/target/release/larder-world','gunlab=1:1:30','gun='+gun,'deck='+deck,'arena=6'],env=env,capture_output=True,text=True,timeout=120).stdout
    mm=re.search(r'dpscal .* cal=([\d.]+) cal_rifle=([\d.]+)',out)
    return float(mm.group(1))/float(mm.group(2))
mods={'rate','pierce','split','wide','scatter','delay','multicast','trigger'}
def b_pred(name):
    gun,deck=name.split(' ')
    p=1.0 if gun=='rifle' else g(gun+' none')
    bullets=[]
    for c in deck.split('+'):
        if c=='none': continue
        if c in ('multicast','trigger'): continue      # alone they do nothing: 1
        if c in mods: p*=g('rifle '+c)
        else: bullets.append(g('rifle '+c))
    if bullets: p*=sum(bullets)/len(bullets)
    return p
tests=['rifle wide+blast','rifle pierce+blast','rifle multicast+blast+blast','rifle trigger+blast+blast','rifle rate+wide+blast','rifle split+blast','rifle scatter+blast','rifle rate+pierce','rifle pierce+split','rifle rate+blast','carbine blast','scatter blast','carbine none']
rows=[]
for t in tests:
    if M.get(t) is None: print('missing',t); continue
    game=M[t]
    a=a_pred(t); b=b_pred(t); f=shop[t]/10
    rows.append(dict(build=t,game=round(game[0],2),lo=round(game[1],2),hi=round(game[2],2),n=game[3],today=round(f,2),A=round(a,2),B=round(b,2)))
def err(x,y): return abs(math.log(x/y))
for r in rows:
    print(f"{r['build']:>30} game {r['game']:5.2f} [{r['lo']:.2f}-{r['hi']:.2f}] n{r['n']}  today {r['today']:5.2f} ({r['today']/r['game']:4.1f}x)  A {r['A']:5.2f} ({r['A']/r['game']:4.2f}x)  B {r['B']:5.2f} ({r['B']/r['game']:4.2f}x)")
for k in ['today','A','B']:
    es=[err(r[k],r['game']) for r in rows if not (k=='B' and r['build']=='carbine none')]
    print(k,'median off by x%.2f'%math.exp(st.median(es)),'worst x%.2f'%math.exp(max(es)),'within 1.25x:',sum(e<math.log(1.25) for e in es),'of',len(es))
json.dump(rows,open('ab-rows.json','w'))
# ---- the same A and B against the up-close fight and planet 4 (fitted at range, planet 1)
close={'rifle rate':1.60,'rifle pierce':2.29,'rifle split':1.92,'rifle blast':1.04,'rifle bomb':0.18,'rifle wide':1.37,'rifle scatter':1.43,'rifle delay':1.13,'rifle wide+blast':1.27,'rifle pierce+blast':4.33,'rifle multicast+blast+blast':1.33,'rifle trigger+blast+blast':3.08,'carbine none':1.58,'scatter none':0.84,'scatter blast':0.90}
p4={'rifle blast':2.73,'rifle wide+blast':1.43,'rifle rate':1.80,'rifle pierce':2.25,'scatter none':1.04}
for label,dd in [('up close',close),('planet 4',p4)]:
    print('---',label)
    for t,v in dd.items():
        a=a_pred(t); b=b_pred(t) if t not in singles and t!='carbine none' else g(t)
        print(f"{t:>30} game {v:5.2f}  A {a:5.2f} ({a/v:4.2f}x)  B {b:5.2f} ({b/v:4.2f}x)")
