import math,subprocess,os,re,statistics as st
# up-close (CPU test) singles and combos, today's run (cpu-measure.log)
g={'rifle rate':1.60,'rifle pierce':2.29,'rifle split':1.92,'rifle blast':1.04,'rifle bomb':0.18,'rifle wide':1.37,'rifle scatter':1.43,'rifle delay':1.13,'scatter none':0.84,'carbine none':1.58}
combos={'rifle wide+blast':1.27,'rifle pierce+blast':4.33,'rifle multicast+blast+blast':1.33,'rifle trigger+blast+blast':3.08,'scatter blast':0.90,'carbine none':1.58}
shop={'rifle wide+blast':14.75,'rifle pierce+blast':11.52,'rifle multicast+blast+blast':11.52,'rifle trigger+blast+blast':11.52,'scatter blast':13.82,'carbine none':2.2}
G=lambda k:g[k]
alpha=math.log(G('rifle rate'))/math.log(2); pierce=G('rifle pierce')-1; split=25*(G('rifle split')-1)/36.75; ring=25*(G('rifle blast')-1)/119
ex={'rifle wide':14.05,'rifle scatter':17.28,'rifle delay':16.0}
pop=sum(e*(G(k)-1)*25 for k,e in ex.items())/sum(e*e for e in ex.values())
beta=math.log(G('scatter none')/0.6**alpha)/math.log(4); bomb=G('rifle bomb')
cal=[alpha,ring,pop,pierce,split,beta,bomb]; print('A up-close factors',[round(x,3) for x in cal])
env=dict(os.environ,VK_ICD_FILENAMES='/usr/share/vulkan/icd.d/lvp_icd.json',DPS_EST='1',DPS_CAL=','.join(map(str,cal)))
def a(name):
    gun,deck=name.split(' ')
    out=subprocess.run(['/home/claude/Slime-Mold/target/release/larder-world','gunlab=1:1:30','gun='+gun,'deck='+deck,'arena=6'],env=env,capture_output=True,text=True).stdout
    m=re.search(r'cal=([\d.]+) cal_rifle=([\d.]+)',out); return float(m.group(1))/float(m.group(2))
mods={'rate','pierce','split','wide','scatter','delay'}
def b(name):
    gun,deck=name.split(' '); p=1.0 if gun=='rifle' else G(gun+' none'); bl=[]
    for c in deck.split('+'):
        if c in ('none','multicast','trigger'): continue
        if c in mods: p*=G('rifle '+c)
        else: bl.append(G('rifle '+c))
    return p*(sum(bl)/len(bl) if bl else 1)
es={'today':[],'A':[],'B':[]}
for t,v in combos.items():
    A=a(t); B=b(t) if t!='carbine none' else None
    print(f"{t:>30} game {v:5.2f} today {shop[t]:5.2f} ({shop[t]/v:4.2f}x) A {A:5.2f} ({A/v:4.2f}x)", f"B {B:5.2f} ({B/v:4.2f}x)" if B else "")
    es['today'].append(abs(math.log(shop[t]/v))); es['A'].append(abs(math.log(A/v)))
    if B: es['B'].append(abs(math.log(B/v)))
for k,e in es.items(): print(k,'median x%.2f worst x%.2f'%(math.exp(st.median(e)),math.exp(max(e))))
