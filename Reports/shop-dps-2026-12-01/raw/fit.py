# Fit A's seven dials per planet and fight from the calibration games
# (gpu-fit-stand.log, gpu-fit-close.log: `python3 fit.py gpu-fit-stand.log gpu-fit-close.log`, run from this folder): the measure is kills a soldier-second
# alive, as a ratio to the plain rifle on the same seed, the median of the seeds.
# Writes fits.json; copy its numbers into `dps::FITS` (src/mould/dps.rs).
import re,math,statistics as st,subprocess,os,json,sys
BIN=os.path.join(subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip(),'target/release/larder-world')
def load(f):
    R={}
    for line in open(f):
        if not line.startswith('gunlab') or 'how=timeout' in line: continue
        kv=dict(re.findall(r'(\w+)=(\S+)',line))
        R.setdefault((int(kv['depth']),kv['mode']),{}).setdefault(kv['gun']+' '+kv['deck'],{})[int(kv['seed'])]=kv
    return R
R={}
for f in sys.argv[1:] or ['gpu-fit-stand.log','gpu-fit-close.log']:
    for k,v in load(f).items(): R.setdefault(k,{}).update(v)
def rate(kv): return float(kv['killed'])/max(1.0,float(kv['alive_secs']))
def g(T,name):
    b=T['rifle none']; s=T.get(name,{})
    r=[rate(s[k])/rate(b[k]) for k in s if k in b]
    return (st.median(r), r) if r else (None, [])  # the median of the seeds (one can run away)
def est(depth,gun,deck,cal=None):
    env=dict(os.environ,VK_ICD_FILENAMES='/usr/share/vulkan/icd.d/lvp_icd.json',DPS_EST='1')
    if cal: env['DPS_CAL']=','.join(str(cal[k]) for k in ['alpha','ring','pop','pierce','split','beta','bomb'])
    out=subprocess.run([BIN,f'gunlab={depth}:1:30','gun='+gun,'deck='+deck,'arena=6'],env=env,capture_output=True,text=True,timeout=120).stdout
    if cal: return float(re.search(r' cal=([\d.]+)',out).group(1))
    return float(re.search(r' est=([\d.]+)',out).group(1))
fits={}
for (depth,mode),T in sorted(R.items()):
    need=['rifle none','rifle rate','rifle pierce','rifle split','rifle blast','rifle wide','rifle scatter','rifle bomb','scatter none']
    if any(len(T.get(k,{}))<3 for k in need): print(depth,mode,'incomplete, skipped'); continue
    E0=est(depth,'rifle','none'); E=lambda gun,deck: est(depth,gun,deck)/E0
    m={k:g(T,k)[0] for k in T}
    for k in sorted(T): print(depth,mode,k,'n%d'%len(T[k]),'ratio %.2f'%m[k],[round(x,2) for x in g(T,k)[1]])
    alpha=math.log(m['rifle rate'])/math.log(E('rifle','rate'))
    pierce=(m['rifle pierce']-1)/(E('rifle','pierce')-1)
    split=(m['rifle split']-1)/(E('rifle','split')-1)
    ring=(m['rifle blast']-1)/(E('rifle','blast')-1)
    ew,es=E('rifle','wide')-1,E('rifle','scatter')-1
    pop=((m['rifle wide']-1)*ew+(m['rifle scatter']-1)*es)/(ew*ew+es*es)
    bomb=m['rifle bomb']/E('rifle','bomb')
    one=dict(alpha=1,ring=1,pop=1,pierce=1,split=1,beta=0,bomb=1)
    rs=est(depth,'scatter','none',one)/est(depth,'rifle','none',one)
    n=E('scatter','none')/rs
    beta=math.log(max(0.05,m['scatter none'])/rs**alpha)/math.log(n)
    cal=dict(alpha=alpha,ring=ring,pop=pop,pierce=pierce,split=split,beta=beta,bomb=bomb)
    fits[f'{depth} {mode}']=cal
    print(depth,mode,'E: rate %.2f pierce %.2f split %.2f blast %.2f wide %.2f scatter %.2f bomb %.2f; sg rate %.2f n %.2f'%(E('rifle','rate'),E('rifle','pierce'),E('rifle','split'),E('rifle','blast'),ew+1,es+1,E('rifle','bomb'),rs,n))
    print(depth,mode,'FIT',{k:round(v,3) for k,v in cal.items()})
json.dump(fits,open('fits.json','w'),indent=1)
