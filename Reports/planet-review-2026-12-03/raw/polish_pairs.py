import sys, glob
from PIL import Image, ImageDraw
# usage: pairs.py OUT.jpg BEFORE_DIR AFTER_DIR tag [tag...]
out, bdir, adir, tags = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
rows=[]
for t in tags:
    a=Image.open(glob.glob(f'{bdir}/{t}/*-near.png')[0]).convert('RGB').crop((0,60,1280,700)).resize((640,320))
    b=Image.open(glob.glob(f'{adir}/{t}/*-near.png')[0]).convert('RGB').crop((0,60,1280,700)).resize((640,320))
    for im,lab in ((a,'now'),(b,'mock')):
        ImageDraw.Draw(im).text((6,4),f'{t} {lab}',fill=(255,255,255))
    rows.append((a,b))
W=Image.new('RGB',(1280,320*len(rows)))
for i,(a,b) in enumerate(rows): W.paste(a,(0,i*320)); W.paste(b,(640,i*320))
W.save(out,quality=88)
