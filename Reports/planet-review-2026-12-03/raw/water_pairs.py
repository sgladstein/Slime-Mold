# Before/after pairs of film_water_stills.sh (the near view, HUD cropped),
# side by side, into built-water/.
import glob, os
from PIL import Image, ImageDraw
S='/tmp/claude-0/pg/water'
OUT='/home/claude/Slime-Mold/Reports/planet-review-2026-12-03/built-water'
os.makedirs(OUT, exist_ok=True)
for line in open(S+'/points.txt'):
    tag=line.split()[0]
    ims=[]
    for v in ('before','after'):
        f=glob.glob(f'{S}/{v}-{tag}/*-near.png')[0]
        im=Image.open(f).convert('RGB'); W,H=im.size
        im=im.crop((int(W*0.1),int(H*0.1),int(W*0.9),int(H*0.85)))
        im=im.resize((720,int(im.size[1]*720/im.size[0])), Image.LANCZOS)
        ims.append(im)
    w,h=ims[0].size
    c=Image.new('RGB',(2*w+8,h),(20,20,24))
    c.paste(ims[0],(0,0)); c.paste(ims[1],(w+8,0))
    d=ImageDraw.Draw(c)
    for k,t in enumerate(('before','after')):
        d.rectangle([k*(w+8)+6,6,k*(w+8)+62,22],fill=(0,0,0)); d.text((k*(w+8)+10,8),t,fill=(255,255,255))
    c.save(f'{OUT}/{tag}.jpg', quality=84)
    print(tag, os.path.getsize(f'{OUT}/{tag}.jpg'))
