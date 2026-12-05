import sys
from PIL import Image
# pair.py OUT box(x0,y0,x1,y1) img...  -> side by side crops
out=sys.argv[1]; box=tuple(int(v) for v in sys.argv[2].split(',')); fs=sys.argv[3:]
ims=[Image.open(f).convert('RGB').crop(box) for f in fs]
W=Image.new('RGB',(sum(i.width for i in ims)+6*(len(ims)-1), ims[0].height),(255,255,255))
x=0
for i in ims: W.paste(i,(x,0)); x+=i.width+6
W.save(out)
