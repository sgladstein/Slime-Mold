# The page's pictures and clips from film_stills.sh and film_clips.sh:
# each still a before/after pair side by side (HUD cropped), JPEG; each
# clip the pairs in game-time order as an mp4 (burn: a frame a second at
# 4 frames a second, so six times speed; jungle: real time).
import os, re, glob, subprocess, tempfile, sys
from PIL import Image, ImageDraw
S='/tmp/claude-0/trees/film'
OUT=sys.argv[1] if len(sys.argv) > 1 else '/home/claude/Slime-Mold/Reports/planet-trees-2026-12-04/page'
os.makedirs(OUT, exist_ok=True)
def crop(f, w=640):
    im=Image.open(f).convert('RGB'); W,H=im.size
    im=im.crop((0,int(H*0.075),W,int(H*0.855)))
    return im.resize((w,int(im.size[1]*w/W)), Image.LANCZOS)
def pair(a, b, w=640):
    ims=[crop(a,w),crop(b,w)]
    pw,ph=ims[0].size
    c=Image.new('RGB',(2*pw+8,ph+(ph%2)),(20,20,24))
    c.paste(ims[0],(0,0)); c.paste(ims[1],(pw+8,0))
    d=ImageDraw.Draw(c)
    for k,t in enumerate(('before','after')):
        d.rectangle([k*(pw+8)+6,6,k*(pw+8)+62,22],fill=(0,0,0)); d.text((k*(pw+8)+10,8),t,fill=(255,255,255))
    return c
for d in sorted(glob.glob(f'{S}/after/*/')):
    tag=os.path.basename(d.rstrip('/'))
    a=glob.glob(f'{S}/before/{tag}/*-near.png'); b=glob.glob(f'{S}/after/{tag}/*-near.png')
    if not a or not b: continue
    pair(a[0],b[0]).save(f'{OUT}/{tag}.jpg', quality=82)
    crop(b[0],1280).save(f'{OUT}/{tag}-after.jpg', quality=84)
def t_of(n):
    m=re.search(r'-(\d+)ms-near', n)
    if m: return int(m.group(1))
    return int(re.search(r'-(\d+)s-near', n).group(1))*1000
for name in ('burn-z12','jungle-z12'):
    fr={v: sorted(glob.glob(f'{S}/clips/{v}-{name}/*-near.png'), key=t_of) for v in ('before','after')}
    tmp=tempfile.mkdtemp()
    for i,(a,b) in enumerate(zip(fr['before'],fr['after'])):
        pair(a,b).save(f'{tmp}/f{i:03d}.png')
    out=f'{OUT}/{name}.mp4'
    subprocess.run(['ffmpeg','-y','-loglevel','error','-framerate','4','-i',f'{tmp}/f%03d.png','-c:v','libx264','-pix_fmt','yuv420p','-crf','27','-movflags','+faststart',out],check=True)
    print(out, os.path.getsize(out), len(fr['before']), len(fr['after']))
