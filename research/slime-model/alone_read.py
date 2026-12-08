"""Left-alone growth from a plain build's ceiling lines (LARDER_CULL=300:0.5): size at 5:00 and the end, and
seconds back to 90% after the cull. Usage: alone_read.py FILE..."""
import sys,re
for p in sys.argv[1:]:
    T={}
    for l in open(p):
        m=re.match(r'  ceiling t (\d+) s: slime (\d+), holds (\d+) crystals.*\(landed (\d+)\)',l)
        if m:
            t,n,h,L=map(int,m.groups()); T[t]=(n,h,L)
    L=T[1][2]
    pre=T[299][0] if 299 in T else T[max(t for t in T if t<300)][0]
    back=next((t-300 for t in sorted(T) if t>305 and T[t][0]>=0.9*pre),None)
    g=lambda t: T[t][0]/L if t in T else float('nan')
    print(p.split('/')[-1], f"5:00 x{g(299):.2f} 10:00 x{g(max(T)):.2f} (t {max(T)}) back {back}")
