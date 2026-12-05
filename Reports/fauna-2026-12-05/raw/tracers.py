import numpy as np
from scipy import ndimage

def tracer_cores(a, hud):
    """Tracer cores on a frame (bool mask): long thin white-yellow streaks
    with an orange glow, not the specular glints on the slime's amber (the
    whitish 'top' mask catches flowers and slime highlights by the hundred)."""
    a = a.astype(np.int16)
    lum = 0.3 * a[..., 0] + 0.59 * a[..., 1] + 0.11 * a[..., 2]
    m = (lum > 190) & (a[..., 0] > 180) & (a[..., 2] > 140) & (a[..., 0] - a[..., 2] < 80)
    for (x0, y0, x1, y1) in hud:
        m[y0:y1, x0:x1] = False
    glow = (a[..., 0] > 200) & (a[..., 1] > 100) & (a[..., 1] < 235) & (a[..., 2] < 140)
    amber = (a[..., 0] > 170) & (a[..., 1] > 100) & (a[..., 2] < 110)
    slime = ndimage.binary_dilation(ndimage.binary_opening(amber, iterations=4), iterations=3)
    lab, n = ndimage.label(m)
    if n == 0:
        return m
    idx = np.arange(1, n + 1)
    gfrac = ndimage.mean(ndimage.binary_dilation(glow, iterations=3), lab, idx)
    sfrac = ndimage.mean(slime, lab, idx)
    area = ndimage.sum(m, lab, idx)
    keep = np.zeros(n + 1, bool)
    for i, o in enumerate(ndimage.find_objects(lab)):
        ext = max(o[0].stop - o[0].start, o[1].stop - o[1].start)
        if gfrac[i] > 0.5 and sfrac[i] < 0.3 and ext >= 10 and area[i] / ext < 7:
            keep[i + 1] = True
    return keep[lab]
