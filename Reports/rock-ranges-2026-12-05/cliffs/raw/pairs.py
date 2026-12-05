import glob, sys
from PIL import Image, ImageDraw
o=sys.argv[1]; tags=sys.argv[2:]
for t in tags:
    ims=[]
    for side in ['before','after']:
        f=glob.glob(f'{o}/{side}-{t}/*near.png')
        if not f: ims.append(Image.new('RGB',(1280,648))); continue
        im=Image.open(f[0]).convert('RGB'); W,H=im.size
        ims.append(im.crop((0,int(H*0.045),W,int(H*0.855))))
    w,h=ims[0].size
    c=Image.new('RGB',(2*w+8,h),(20,20,24))
    for i,im in enumerate(ims):
        x=i*(w+8); c.paste(im,(x,0))
        lab=['today (main)','this branch'][i]
        d=ImageDraw.Draw(c); d.rectangle([x+6,6,x+14+7*len(lab),24],fill=(0,0,0)); d.text((x+10,8),lab,fill=(255,255,255))
    c=c.resize((1800,int(h*1800/c.size[0])),Image.LANCZOS); c.save(f'{o}/p-{t}.jpg',quality=84)
