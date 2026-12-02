import re,sys
d=sys.argv[1]
def series(f):
  s={}
  for l in open(f):
    m=re.match(r'  heart t (\d+) s: .*slime (\d+)',l)
    if m: s[int(m[1])]=int(m[2])
  return s
c0=series(f'{d}-c0.txt')
print('control', {t:c0.get(t) for t in (295,300,330,360,420,480,600,900)})
for c in (10,25,50,75):
  s=series(f'{d}-c{c}.txt'); pre=s.get(299)
  low=min((v,t) for t,v in s.items() if 300<=t<=330)
  back=next((t for t in sorted(s) if t>302 and s[t]>=pre),None)
  match=next((t for t in sorted(s) if t>302 and s[t]>=c0.get(t,1e9)*0.95),None)
  print(f'cut {c}%: before {pre}, low {low[0]} at {low[1]}s, back to before at {back} (+{(back-300) if back else None}s), within 5% of uncut at {match} (+{(match-300) if match else None}s), at 900 {s.get(900)} vs uncut {c0.get(900)}')
