# Join each before/after frame pair of film_clips.sh side by side (HUD
# cropped), in game-time order, into an mp4 at 4 frames a second (the frames
# are 0.25 s apart, so real time), into clips/.
import os, re, glob, subprocess, tempfile
from PIL import Image, ImageDraw
C = '/tmp/claude-0/pg/h/clips'
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'clips')
def t_of(n):
    m = re.search(r'-(\d+)ms-near', n)
    if m: return int(m.group(1))
    return int(re.search(r'-(\d+)s-near', n).group(1)) * 1000
for name in ('valley-z6', 'valley-z12', 'ridge-z12', 'meadow-z6'):
    fr = {v: sorted(glob.glob(f'{C}/{v}-{name}/*-near.png'), key=t_of) for v in ('before', 'after')}
    tmp = tempfile.mkdtemp()
    for i, (a, b) in enumerate(zip(fr['before'], fr['after'])):
        ims = []
        for f in (a, b):
            im = Image.open(f).convert('RGB'); W, H = im.size
            im = im.crop((0, int(H * 0.045), W, int(H * 0.855)))
            im = im.resize((640, int(im.size[1] * 640 / W)), Image.LANCZOS)
            ims.append(im)
        w, h = ims[0].size
        c = Image.new('RGB', (2 * w + 8, h + (h % 2)), (20, 20, 24))
        c.paste(ims[0], (0, 0)); c.paste(ims[1], (w + 8, 0))
        d = ImageDraw.Draw(c)
        for k, t in enumerate(('before', 'after')):
            d.rectangle([k * (w + 8) + 6, 6, k * (w + 8) + 62, 22], fill=(0, 0, 0)); d.text((k * (w + 8) + 10, 8), t, fill=(255, 255, 255))
        c.save(f'{tmp}/f{i:03d}.png')
    out = f'{OUT}/{name}.mp4'
    subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-framerate', '4', '-i', f'{tmp}/f%03d.png', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-crf', '26', '-movflags', '+faststart', out], check=True)
    print(out, os.path.getsize(out), len(fr['before']), len(fr['after']))
