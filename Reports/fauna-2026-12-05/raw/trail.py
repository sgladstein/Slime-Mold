"""trail.py ANIM TODAY a,b,step OUT [x0,y0,x1,y1] [thr]: the animals' paths over
frames a..b (diff against today), coloured early (blue) to late (red), on
frame a. To judge motion from stills."""
import sys
import numpy as np
from PIL import Image
an, td = sys.argv[1], sys.argv[2]
a, b, st = (int(v) for v in sys.argv[3].split(','))
out = sys.argv[4]
box = tuple(int(v) for v in sys.argv[5].split(',')) if len(sys.argv) > 5 else None
thr = int(sys.argv[6]) if len(sys.argv) > 6 else 30
base = np.asarray(Image.open(f'{td}/f{a:05d}.png').convert('RGB')).astype(float) * 0.55
ks = list(range(a, b, st))
for i, k in enumerate(ks):
    A = np.asarray(Image.open(f'{an}/f{k:05d}.png').convert('RGB')).astype(int)
    T = np.asarray(Image.open(f'{td}/f{k:05d}.png').convert('RGB')).astype(int)
    m = np.abs(A - T).sum(2) > thr
    u = i / max(1, len(ks) - 1)
    col = np.array([255 * u, 120 * (1 - abs(2 * u - 1)) + 60, 255 * (1 - u)])
    base[m] = col
im = Image.fromarray(base.clip(0, 255).astype(np.uint8))
if box:
    im = im.crop(box)
im.save(out)
