import re,sys,statistics as st
rows={}
for line in open(sys.argv[1]):
    m=re.match(r'\s*(.+?) est\s+([\d.]+) (.*)',line)
    if not m: continue
    name,est,rest=m.group(1),float(m.group(2)),m.group(3)
    kills=[float(x) for x in re.findall(r'kill/sold-s\s+([\d.]+)',rest)]
    shots=[float(x) for x in re.findall(r'shots/sold-s\s+([\d.]+)',rest)]
    rows[name]=(est,kills,shots)
base=rows['rifle']
print(f"{'deck':>22} {'shop':>6} {'game':>6} {'range':>12} {'shop/game':>9} shots/s")
for n,(est,k,s) in rows.items():
    r=[a/b for a,b in zip(k,base[1])]
    g=st.mean(r)
    print(f"{n:>22} {est/10:6.1f} {g:6.2f} {min(r):5.2f}-{max(r):5.2f} {est/10/g:9.1f} {st.mean(s):.2f}")
