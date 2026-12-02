import re,sys,glob,collections
rows=[]; kills=collections.Counter(); bit=collections.Counter()
for f in sorted(glob.glob(sys.argv[1]+'/*.txt')):
    planet=re.search(r'planet-(\d)',f); planet=planet.group(1) if planet else 'E'
    live={}  # kind -> list of active
    for line in open(f,errors='replace'):
        if line.startswith('boss '):
            kv=dict(re.findall(r'(\w+)=(\S+)',line)); t=float(kv['t'])
            if ' formed ' in line:
                live.setdefault(kv['kind'],[]).append(dict(planet=planet,kind=kv['kind'],t0=t,grade=float(kv['grade']),near=[],phases=[],f=f[-40:]))
            elif 'ended' in kv:
                L=live.get(kv['kind']) or []
                if L:
                    b=L.pop(0); b.update(end=kv['ended'],first=int(kv['first']),left=int(kv['members']),life=t-b['t0']); rows.append(b)
            else:
                L=live.get(kv['kind']) or []
                if L:
                    b=L[0]; b['near'].append(float(kv['near'])) if kv['near']!='inf' else None; b['phases'].append(kv['phase'])
        elif line.startswith('fell '):
            kv=dict(re.findall(r'(\w+)=(\S+)',line)); m=re.search(r'near=(\w+):(\d+)',line)
            if m and int(m.group(2))<40:
                n=int(kv['bitten'])+int(kv['burned']); kills[m.group(1)]+=n; bit[m.group(1)]+=int(kv['bitten'])
print('kind      n  P   endBr/Sp/Fz  minNear(med)  reached<30  life(med)  phases')
by=collections.defaultdict(list)
for b in rows: by[b['kind']].append(b)
med=lambda x: sorted(x)[len(x)//2] if x else float('nan')
for k,L in by.items():
    ends=collections.Counter(b['end'] for b in L)
    mins=[min(b['near']) for b in L if b['near']]
    ph=collections.Counter(p for b in L for p in b['phases'])
    print(f"{k:9} {len(L):3} {''.join(sorted(set(b['planet'] for b in L)))} {ends['Broken']}/{ends['Spent']}/{ends['Fizzled']}  {med(mins):6.0f}  {sum(m<30 for m in mins)}/{len(mins)}  {med([b['life'] for b in L]):5.0f}  {dict(ph)}")
print('soldiers fell within 40 of a boss (bitten+burned / bitten):',dict(kills),dict(bit))
