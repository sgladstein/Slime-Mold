import re, sys, collections
games = collections.defaultdict(dict)
for path in sys.argv[1:]:
    for line in open(path, errors="replace"):
        m = re.search(r"CORES (\S+) secs t=(\d+) mould=(\d+) holds=(\d+) of=(\d+) landed=(\d+)", line)
        if m:
            tag=m.group(1); t,mould,holds,of,landed = map(int, m.groups()[1:])
            games[tag].setdefault("t",{})[t]=(mould,holds,of); games[tag]["landed"]=landed; continue
        m = re.search(r"CORES (\S+)\s+cull t ([\d.]+) s: from (\d+) to (\d+) walkers", line)
        if m:
            g=games[m.group(1)]; g["cull_t"]=float(m.group(2)); g["from"]=int(m.group(3)); g["to"]=int(m.group(4))
res={}
for tag,g in sorted(games.items()):
    T=g["t"]; ts=sorted(T)
    if "from" not in g: continue
    f=g["from"]
    # first sample where the drop shows
    drop=next((t for t in ts if t>=295 and T[t][0] < 0.75*f), None)
    pre=[(t,T[t][0]) for t in ts if 290<=t<=(drop or 999) ]
    back=next((t for t in ts if drop and t>drop and T[t][0]>=0.9*f), None)
    arm,mp=tag.split("-",1)
    res[(arm,mp)]=(drop, (back-drop+5) if back else None, T[drop][0]/f if drop else None)
    print(f"{tag:22} cull_t {g['cull_t']} drop seen t={drop} lowfrac={T[drop][0]/f if drop else 0:.2f} back90 after drop: {('%ds'%(back-drop)) if back else 'never'}  samples {[(t,T[t][0]) for t in ts if 295<=t<=(drop or 0)]}")
