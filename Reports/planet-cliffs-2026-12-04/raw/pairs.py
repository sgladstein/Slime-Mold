# Before and after stills from film_stills.sh side by side (HUD cropped),
# as JPEGs into the report folder. Run from the folder holding st-before/
# and st-after/ (/tmp/claude-0/pg/t/f/fin when filmed).
import glob, os, sys
from PIL import Image, ImageDraw
OUT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def pair(tag):
    ims = []
    for s in ('before', 'after'):
        f = glob.glob(f'st-{s}/{tag}/*near.png')[0]
        im = Image.open(f).convert('RGB'); W, H = im.size
        ims.append(im.crop((0, int(H * 0.045), W, int(H * 0.855))))
    w, h = ims[0].size
    c = Image.new('RGB', (2 * w + 8, h), (20, 20, 24)); c.paste(ims[0], (0, 0)); c.paste(ims[1], (w + 8, 0))
    d = ImageDraw.Draw(c)
    for k, t in enumerate(('before', 'after')):
        d.rectangle([k * (w + 8) + 6, 6, k * (w + 8) + 62, 22], fill=(0, 0, 0)); d.text((k * (w + 8) + 10, 8), t, fill=(255, 255, 255))
    c = c.resize((1800, int(c.size[1] * 1800 / c.size[0])), Image.LANCZOS)
    out = f'{OUT}/{tag}.jpg'
    c.save(out, quality=82)
    print(out, os.path.getsize(out))
for t in sys.argv[1:]: pair(t)
