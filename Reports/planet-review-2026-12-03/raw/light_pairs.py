import sys, glob, os
from PIL import Image, ImageDraw
D='/tmp/claude-0/pg/light/stills'
out=sys.argv[1] if len(sys.argv)>1 else '/tmp/claude-0/pg/light/pairs'
os.makedirs(out, exist_ok=True)
names={1:'meadow',2:'barrens',3:'fen',5:'valley',7:'jungle',9:'highlands',10:'caves',12:'core'}
for s,n in names.items():
    for z in (6,12):
        ims=[]
        for v in ('before','after'):
            f=glob.glob(f'{D}/{v}-s{s}-z{z}/*-near.png')
            if not f: break
            im=Image.open(f[0]).convert("RGB"); W,H=im.size; ims.append(im.crop((0,int(H*0.045),W,int(H*0.855))))
        if len(ims)<2: continue
        w,h=ims[0].size
        scale=min(1.0, 760/w)
        ims=[i.resize((int(w*scale),int(h*scale))) for i in ims]
        w,h=ims[0].size
        c=Image.new('RGB',(2*w+8,h),(20,20,24))
        c.paste(ims[0],(0,0)); c.paste(ims[1],(w+8,0))
        d=ImageDraw.Draw(c)
        for i,t in enumerate(('before','after')):
            d.rectangle([i*(w+8)+6,6,i*(w+8)+80,24],fill=(0,0,0))
            d.text((i*(w+8)+10,9),t,fill=(255,255,255))
        c.save(f'{out}/s{s}-{n}-z{z}.jpg',quality=86)
        print(f'{out}/s{s}-{n}-z{z}.jpg')
