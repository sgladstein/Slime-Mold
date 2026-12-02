import re,sys,statistics as st,glob
rows={}
for f in sys.argv[1:]:
    for line in open(f):
        if not line.startswith('gunlab') or 'how=timeout' in line: continue
        kv=dict(re.findall(r'(\w+)=(\S+)',line))
        key=(int(kv['depth']),kv['gun']+' '+kv['deck'])
        rows.setdefault(key,{})[int(kv['seed'])]=kv
for d in sorted({k[0] for k in rows}):
    base=rows.get((d,'rifle none'),{})
    print(f"planet {d}")
    for (dd,name),seeds in sorted(rows.items()):
        if dd!=d: continue
        rs=[]; info=[]
        for s,kv in sorted(seeds.items()):
            if s in base:
                rs.append(int(kv['killed'])/int(base[s]['killed']))
            info.append(f"s{s}:k{kv['killed']} sh{kv['shots']} hit{kv['hits']} fire{kv['fire_kills']} hp{kv['hp_lost_fire']} alive{kv['alive_fire']} {kv['how']}")
        r=f"{st.mean(rs):5.2f} [{min(rs):.2f}-{max(rs):.2f}]" if rs else "  -"
        print(f"  {name:>20} {r}  "+' | '.join(info))
