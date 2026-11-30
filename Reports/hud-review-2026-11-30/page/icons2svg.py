import re, json, sys
src = open(sys.argv[1]).read()
body = src[src.index('fn paths(self)'):src.index('fn parse(')]
icons = {}
for m in re.finditer(r'Icon::(\w+)\s*=>\s*&\[(.*?)\],\n', body):
    name, arr = m.group(1), m.group(2)
    icons[name] = re.findall(r'"([^"]*)"', arr)
def tosvg(paths):
    out=[]
    for d in paths:
        fill = d.startswith('F')
        if fill: d=d[1:]
        st = 'fill="currentColor" stroke="none"' if fill else 'fill="none" stroke="currentColor"'
        if d.startswith('O'):
            x,y,r = d[1:].split()
            out.append(f'<circle cx="{x}" cy="{y}" r="{r}" {st}/>')
        elif d.startswith('R'):
            x,y,w,h = d[1:].split(); out.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" {st}/>')
        else:
            out.append(f'<path d="{d}" {st}/>')
    return ''.join(out)
json.dump({k: tosvg(v) for k,v in icons.items()}, open(sys.argv[2],'w'))
print(len(icons))
