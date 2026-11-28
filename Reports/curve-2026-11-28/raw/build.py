import json,html
T=json.load(open('table.json'))
def fmt_t(s):
    if s is None: return '–'
    return f"{s//60}:{s%60:02d}"
cells={(c['step'],c['pip']):c for c in T}
tiers={1:'Drifter',2:'Sprawler',3:'Trunk',4:'Trunk',5:'Swarmer',6:'Swarmer',7:'Sporer',8:'Sporer',9:'Sleeper',10:'Grudge',11:'Grudge',12:'Dozer'}
# grid
grid=[]
grid.append('<div class="grid" role="table" aria-label="Planets won by the scott arm, by step and pip">')
grid.append('<div class="gh" role="columnheader"></div>'+''.join(f'<div class="gh" role="columnheader"><b>{s}</b><span>{tiers[s]}</span></div>' for s in range(1,13)))
for pip in ['safe','fair','hard']:
    grid.append(f'<div class="rh" role="rowheader">{pip.capitalize()}</div>')
    for s in range(1,13):
        c=cells.get((s,pip))
        if not c or not c['scott']:
            grid.append('<div class="c none" title="not offered on these seeds">·</div>'); continue
        a=c['scott']; k='all' if a['won']==a['n'] else ('some' if a['won'] else 'zero')
        grid.append(f'<div class="c {k}" title="step {s} {pip}: won {a["won"]} of {a["n"]}"><b>{a["won"]}/{a["n"]}</b></div>')
grid.append('</div>')
# table
tr=[]
for c in T:
    a=c['scott'];m=c['main']
    if not a: continue
    k='all' if a['won']==a['n'] else ('some' if a['won'] else 'zero')
    tr.append(f'<tr class="{k}"><td>{c["step"]}</td><td>{c["tier"]}</td><td>{c["pip"].capitalize()}</td>'
      f'<td class="n"><span class="pill {k}">{a["won"]} of {a["n"]}</span></td><td class="n">{fmt_t(a["win_secs"])}</td>'
      f'<td class="n">{a["fell"]:g}</td><td class="n">{a["bought"]:g}</td><td class="n">{a["income"]:,}</td>'
      f'<td class="n muted">{m["won"]} of {m["n"]}</td></tr>')
page=open('page.tpl').read().replace('{{GRID}}','\n'.join(grid)).replace('{{ROWS}}','\n'.join(tr))
open('/home/claude/Slime-Mold/Reports/curve-2026-11-28/index.html','w').write(page)
