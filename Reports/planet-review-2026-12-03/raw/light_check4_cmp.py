import sys, glob, os
from PIL import Image
import numpy as np
A='/tmp/claude-0/pg/light/check3'; B='/tmp/claude-0/pg/light/check4'
for d in sorted(glob.glob(A+'/after-*/')):
    name=os.path.basename(d.rstrip('/'))
    for f in sorted(glob.glob(d+'*.png')):
        g=os.path.join(B,name,os.path.basename(f))
        if not os.path.exists(g): print(name, os.path.basename(f), 'MISSING'); continue
        a=np.asarray(Image.open(f).convert('RGB')).astype(int); b=np.asarray(Image.open(g).convert('RGB')).astype(int)
        if a.shape!=b.shape: print(name,'shape',a.shape,b.shape); continue
        d_=np.abs(a-b).max(axis=2)
        print(f"{name} {os.path.basename(f)[-12:]}: max {d_.max()} mean {d_.mean():.3f} >4: {(d_>4).mean()*100:.3f}% >12: {(d_>12).mean()*100:.3f}%")
