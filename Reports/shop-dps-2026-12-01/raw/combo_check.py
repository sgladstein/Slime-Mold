# Score the fitted planet-1 standing dials (fits.json) on the 12-01 combos
# (gpu-arena-*.log, planet 1, seeds 1-3, kills against the rifle's).
import re,math,statistics as st,subprocess,os,json,sys
BIN=os.path.join(subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip(),'target/release/larder-world')
runs={}
for f in ['gpu-arena.log','gpu-arena-ab.log']:
    if not os.path.exists(f): continue
    for line in open(f):
        if not line.startswith('gunlab') or 'how=timeout' in line or 'how=unfit' in line: continue
        kv=dict(re.findall(r'(\w+)=(\S+)',line))
        if kv['depth']!='1': continue
        runs.setdefault(kv['gun']+' '+kv['deck'],{})[int(kv['seed'])]=int(kv['killed'])
base=runs['rifle none']
def m(name):
    s=runs.get(name,{}); r=[s[k]/base[k] for k in s if k in base]
    return st.mean(r) if r else None
cal=json.load(open('fits.json'))['1 stand']
env=dict(os.environ,VK_ICD_FILENAMES='/usr/share/vulkan/icd.d/lvp_icd.json',DPS_EST='1',DPS_CAL=','.join(str(cal[k]) for k in ['alpha','ring','pop','pierce','split','beta','bomb']))
def est(gun,deck):
    out=subprocess.run([BIN,'gunlab=1:1:30','gun='+gun,'deck='+deck,'arena=6'],env=env,capture_output=True,text=True,timeout=120).stdout
    return float(re.search(r' cal=([\d.]+)',out).group(1)), float(re.search(r' est=([\d.]+)',out).group(1))
r0,b0=est('rifle','none')
tests=['rifle wide+blast','rifle pierce+blast','rifle multicast+blast+blast','rifle trigger+blast+blast','rifle rate+wide+blast','rifle split+blast','rifle scatter+blast','rifle rate+pierce','rifle pierce+split','rifle rate+blast','carbine blast','scatter blast','carbine none']
eA=[];eT=[]
for t in tests:
    g=m(t)
    if g is None: print('missing',t); continue
    a,b=est(*t.split(' ')); a/=r0; b/=b0
    eA.append(abs(math.log(a/g))); eT.append(abs(math.log(b/g)))
    print(f'{t:>28} game {g:5.2f}  fitted {a:5.2f} ({a/g:4.2f}x)  today {b:5.2f} ({b/g:4.2f}x)')
for k,e in [('fitted',eA),('today',eT)]:
    print(k,'median off x%.2f'%math.exp(st.median(e)),'worst x%.2f'%math.exp(max(e)),'within 1.25x %d of %d'%(sum(x<math.log(1.25) for x in e),len(e)))
