# plot log centroids (at units = fine cells) over replay pgm (fine cells)
import sys; sys.path.insert(0,'/home/claude/ana')
from parse import *
from PIL import Image, ImageDraw
log,pgm,out,t0,t1=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4]),int(sys.argv[5])
box=[int(v) for v in sys.argv[6].split(',')]; z=int(sys.argv[7])
h,near,c=load(log)
g=Image.open(pgm).convert('RGB').crop(box); g=g.resize((g.width*z,g.height*z),Image.NEAREST); d=ImageDraw.Draw(g)
P=lambda x,y:((x-box[0])*z,(y-box[1])*z)
for q,ts in near.items():
    pts=[(t,ts[t]) for t in range(t0,t1+1) if t in ts]
    for (ta,a),(tb,b) in zip(pts,pts[1:]):
        col=(220,40,40) if a['steer']!=(0,0) else (40,90,230)
        d.line([P(a['x'],a['y']),P(b['x'],b['y'])],fill=col,width=2)
    for t,a in pts:
        d.ellipse([P(a['x'],a['y'])[0]-2,P(a['x'],a['y'])[1]-2,P(a['x'],a['y'])[0]+2,P(a['x'],a['y'])[1]+2],fill=(0,0,0))
        if t%2==0: d.text(P(a['x']+1,a['y']+1),str(t),fill=(0,0,0))
        if a['steer']!=(0,0):
            x,y=P(a['x'],a['y']); d.line([x,y,x+a['steer'][0]*15,y+a['steer'][1]*15],fill=(255,150,0),width=2)
g.save(out)
