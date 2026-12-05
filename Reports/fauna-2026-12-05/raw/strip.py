import sys
from PIL import Image
def strip(d,box,fr,out,cols=6,sc=0.5):
    tiles=[Image.open(f'{d}/f{i:05d}.png').crop(box) for i in fr]
    w,h=int((box[2]-box[0])*sc),int((box[3]-box[1])*sc)
    tiles=[t.resize((w,h),Image.LANCZOS) for t in tiles]
    rows=(len(tiles)+cols-1)//cols
    W=Image.new('RGB',(w*cols,h*rows))
    for k,t in enumerate(tiles): W.paste(t,((k%cols)*w,(k//cols)*h))
    W.save(out)
d=sys.argv[1]; box=tuple(int(v) for v in sys.argv[2].split(',')); a,b,st=(int(v) for v in sys.argv[3].split(',')); sc=float(sys.argv[5]) if len(sys.argv)>5 else 0.5
strip(d,box,list(range(a,b,st)),sys.argv[4],sc=sc)
