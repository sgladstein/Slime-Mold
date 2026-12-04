import os,re,sys
from PIL import Image, ImageDraw
def t(n):
    m=re.search(r'-(\d+)(ms|s)-',n); v=int(m.group(1)); return v/1000 if m.group(2)=='ms' else v
def frames(d,kind): return sorted((x for x in os.listdir(d) if x.endswith(kind+'.png')), key=t)
jobs=[('map','z6','all',(100,40,1180,710)),('z6','z6','near',(0,30,1280,690)),('z12','z12','near',(0,30,1280,690))]
for name,src,kind,box in jobs:
    out=f'/tmp/claude-0/dh/clips/{name}'; os.makedirs(out,exist_ok=True)
    fa=frames('off-'+src,kind); fb=frames('on-'+src,kind)
    for i,(a,b) in enumerate(zip(fa,fb)):
        A=Image.open('off-'+src+'/'+a).crop(box); B=Image.open('on-'+src+'/'+b).crop(box)
        w=640; h=int(A.size[1]*w/A.size[0])//2*2
        A=A.resize((w,h),Image.LANCZOS); B=B.resize((w,h),Image.LANCZOS)
        C=Image.new('RGB',(2*w+8,h),(20,20,20)); C.paste(A,(0,0)); C.paste(B,(w+8,0))
        d=ImageDraw.Draw(C)
        for x,lab in [(8,'before (flat rules)'),(w+16,'after (slime runs downhill)')]:
            d.rectangle([x-2,4,x+8*len(lab)+4,20],fill=(0,0,0)); d.text((x+2,6),lab,fill=(255,255,255))
        d.rectangle([2*w-70,4,2*w+80,20],fill=(0,0,0)); d.text((2*w-66,6),f'game {t(a):.1f} s',fill=(255,255,255))
        C.save(f'{out}/f{i:03d}.png')
    print(name,len(fa),len(fb))
