import re,math,statistics as st,subprocess,os,json,sys
def load(files,mode=None,secs=None):
    R={}
    for f in files:
        if not os.path.exists(f): continue
        for line in open(f):
            if not line.startswith('gunlab') or 'how=timeout' in line or 'how=unfit' in line: continue
            kv=dict(re.findall(r'(\w+)=(\S+)',line))
            if kv['depth']!='1': continue
            if mode and kv.get('mode','stand')!=mode: continue
            R.setdefault(kv['gun']+' '+kv['deck'],{})[int(kv['seed'])]=kv
    return R
ref_s=load(['gpu-arena-a.log','gpu-arena-b.log','gpu-arena-c.log','gpu-arena-d.log'])
c_s=load(['c1.log'],'stand')
ref_c=load(['c2.log'],'close')
c_c=load(['c1.log'],'close')
def ratios(R,name,key='killed'):
    b=R.get('rifle none',{}); s=R.get(name,{})
    return {k:float(s[k][key])/max(1e-9,float(b[k][key])) for k in s if k in b}
def mean(R,name): r=ratios(R,name); return st.mean(r.values()) if r else None
shop={'rifle rate':20,'rifle pierce':20,'rifle split':24.7,'rifle blast':57.6,'rifle bomb':10,'rifle wide':15.62,'rifle scatter':16.91,'scatter none':24,'carbine none':22,
 'rifle wide+blast':147.46,'rifle pierce+blast':115.2,'rifle multicast+blast+blast':115.2,'rifle trigger+blast+blast':115.2,'rifle rate+wide+blast':294.91,'rifle split+blast':72.3,'rifle scatter+blast':72.21,'rifle rate+pierce':40,'rifle pierce+split':34.7,'rifle rate+blast':115.2,'carbine blast':126.72,'scatter blast':138.24}
BIN='/home/claude/Slime-Mold/target/release/larder-world'
def a_pred(name,cal):
    gun,deck=name.split(' ')
    env=dict(os.environ,VK_ICD_FILENAMES='/usr/share/vulkan/icd.d/lvp_icd.json',DPS_EST='1',DPS_CAL=','.join(str(cal[k]) for k in ['alpha','ring','pop','pierce','split','beta','bomb']))
    out=subprocess.run([BIN,'gunlab=1:1:30','gun='+gun,'deck='+deck,'arena=6'],env=env,capture_output=True,text=True,timeout=120).stdout
    m=re.search(r'cal=([\d.]+) cal_rifle=([\d.]+)',out); return float(m.group(1))/float(m.group(2))
def fit(R):
    g=lambda k:mean(R,k)
    alpha=math.log(g('rifle rate'))/math.log(2); pierce=g('rifle pierce')-1
    split=25*(g('rifle split')-1)/36.75; ring=25*(g('rifle blast')-1)/119
    ex={'rifle wide':(15.62-10)/10*25,'rifle scatter':(16.91-10)/10*25}
    pop=sum(e*(g(k)-1)*25 for k,e in ex.items())/sum(e*e for e in ex.values())
    beta=math.log(max(0.05,g('scatter none'))/0.6**alpha)/math.log(4); bomb=g('rifle bomb')
    return dict(alpha=alpha,ring=ring,pop=pop,pierce=pierce,split=split,beta=beta,bomb=bomb)
out={}
for fight,REF,C,tests,cal in [
  ('stand',ref_s,c_s,['rifle wide+blast','rifle pierce+blast','rifle multicast+blast+blast','rifle trigger+blast+blast','rifle rate+wide+blast','rifle split+blast','rifle scatter+blast','rifle rate+pierce','rifle pierce+split','rifle rate+blast','carbine blast','scatter blast','carbine none'],json.load(open('cal.json'))),
  ('close',ref_c,c_c,['rifle wide+blast','rifle pierce+blast','rifle multicast+blast+blast','rifle trigger+blast+blast','scatter blast','carbine blast','carbine none'],None)]:
    if cal is None:
        try: cal=fit(REF); print('close A factors',{k:round(v,3) for k,v in cal.items()})
        except Exception as e: print('close fit failed',e); continue
    E={'today':[],'A':[],'C3':[],'C1':[]}; rows=[]
    for t in tests:
        ref=mean(REF,t); c3=mean(C,t)
        if ref is None or c3 is None: print(fight,'missing',t); continue
        a=a_pred(t,cal); td=shop[t]/10; c1=list(ratios(C,t).values())
        E['today'].append(abs(math.log(td/ref))); E['A'].append(abs(math.log(a/ref))); E['C3'].append(abs(math.log(c3/ref)))
        E['C1']+= [abs(math.log(max(x,1e-3)/ref)) for x in c1]
        rows.append(dict(build=t,fight=fight,game=ref,today=td,A=a,C3=c3,C1=c1))
        print(f"{fight} {t:>30} game {ref:5.2f}  today {td:5.2f} ({td/ref:4.2f}x)  A {a:5.2f} ({a/ref:4.2f}x)  C3 {c3:5.2f} ({c3/ref:4.2f}x)  C1 "+' '.join(f'{x/ref:4.2f}x' for x in c1))
    for k,e in E.items():
        if e: print(fight,k,'median off x%.2f, worst x%.2f, within 1.25x: %d of %d'%(math.exp(st.median(e)),math.exp(max(e)),sum(1 for x in e if x<=math.log(1.25)),len(e)))
    out[fight]=rows
json.dump(out,open('C-rows.json','w'))
# more than kills: what the hidden fight would show (C seeds, mean)
print('\n--- more than kills (C fights, 20 s, mean of seeds 4-6)')
for fight,C in [('stand',c_s),('close',c_c)]:
    for name in sorted(C):
        s=C[name]; n=len(s)
        f=lambda key: st.mean(float(v[key]) for v in s.values())
        kills=mean(C,name)
        cleared=st.mean((float(v['start_mould'])-float(v['mould_fire'])) for v in s.values())
        print(f"{fight} {name:>30} n{n} kills {kills:4.2f}x  cleared {cleared:6.0f}  hp_lost {f('hp_lost_fire'):4.2f}  alive {f('alive_fire'):3.1f}  held {f('held') if 'held' in next(iter(s.values())) else -1:5.1f}  near {f('near'):5.0f}  kill_range {f('kill_range'):4.1f}  first_kill {f('first_kill'):4.1f}")
