# The shop's test fight as the shop words it, per gun and planet, from a
# `testfight=` batch (gpu-test-fight.log): per box, all killed in A to B s
# or kills low to high, shots held of all, health lost (mean, soldiers).
import re,sys
f=sys.argv[1] if len(sys.argv)>1 else 'gpu-test-fight.log'
T={}
for l in open(f):
    if not l.startswith('testfight '): continue
    d=dict(re.findall(r'(\w+)=(\S+)',l)); k=(int(d['depth']),d['gun']+' '+d['deck']); b=d['box'].split(',')[0]
    T.setdefault(k,{}).setdefault(b,[]).append((int(d['kills']),float(d['secs']),int(d['cleared']),int(d['held']),int(d['fired']),float(d['hurt'])))
def say(t):
    cl=[x[1] for x in t if x[2]]; ks=[x[0] for x in t]
    if len(cl)==len(t): s=f"all in {min(cl):.0f}-{max(cl):.0f} s" if max(cl)-min(cl)>=1 else f"all in {min(cl):.0f} s"
    elif not cl: s=f"{min(ks)}-{max(ks)} killed" if max(ks)>min(ks)*1.05 else f"{round(sum(ks)/len(ks))} killed"
    else: s=f"all in {min(cl):.0f} s in {len(cl)} of {len(t)}, {min(ks)}"
    h=sum(x[3] for x in t); n=sum(x[4] for x in t); hu=sum(x[5] for x in t)/len(t)
    return s,f"{h}/{n}",f"{hu:.2f}"
print('| Planet | Gun | Standing | held | health lost | Charged | held | health lost |')
print('|---|---|---|---|---|---|---|---|')
for k in sorted(T):
    a=say(T[k].get('lump',[])); b=say(T[k].get('charge',[]))
    print(f"| {k[0]} | {k[1]} | {a[0]} | {a[1]} | {a[2]} | {b[0]} | {b[1]} | {b[2]} |")
