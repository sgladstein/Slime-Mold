# Whole-planet maps, today left and this branch right: rock grey (today's
# flat red recoloured to grey so both sides read the same), water blue,
# cliff faces yellow, drawn a little thicker so a 2-cell face shows at
# page size. Usage: ov.py MAPDIR OUTDIR tag...
import sys
from PIL import Image, ImageDraw, ImageFilter
import numpy as np
md, od = sys.argv[1], sys.argv[2]
for t in sys.argv[3:]:
    ims = []
    for side in 'ba':
        a = np.array(Image.open(f'{md}/{side}_{t}.ppm').convert('RGB')).astype(np.int32)
        red = (a[..., 0] == 210) & (a[..., 1] == 50) & (a[..., 2] == 50)
        a[red] = [96, 96, 100]
        face = (a[..., 0] == 230) & (a[..., 1] == 200) & (a[..., 2] == 40)
        im = Image.fromarray(a.astype(np.uint8))
        # thicken faces: max-filter the face mask by 5 and paint it
        m = Image.fromarray((face * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(5))
        im.paste((214, 40, 40), mask=m)
        ims.append(im)
    w, h = ims[0].size
    c = Image.new('RGB', (2 * w + 24, h), (20, 20, 24))
    for i, im in enumerate(ims):
        c.paste(im, (i * (w + 24), 0))
    W = 1800
    c = c.resize((W, int(h * W / c.size[0])), Image.LANCZOS)
    d = ImageDraw.Draw(c)
    half = W // 2
    for i, lab in enumerate(['today (main)', 'this branch']):
        x = i * (half + 6)
        d.rectangle([x + 6, 6, x + 14 + 7 * len(lab), 24], fill=(0, 0, 0)); d.text((x + 10, 8), lab, fill=(255, 255, 255))
    c.save(f'{od}/map-{t}.jpg', quality=74)
    print(t, c.size)
