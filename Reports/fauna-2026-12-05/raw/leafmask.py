import numpy as np
from scipy import ndimage


def leaf_mask(a, region):
    """Screen mask (0..1 float) of the crowns' drawn leaves on a frame: leaf
    coloured pixels (olive to dark green: green above blue and not below
    red) inside the crowns' region, small specks (grass sprigs) opened away,
    gaps closed, a pixel's soft edge. The fourth check found a circle at
    0.92 r a cell outside lobed crowns on most sides (a fish beside one was
    erased over open water) and notches of bare ground inside it."""
    a = a.astype(np.int16)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    lum = 0.3 * r + 0.59 * g + 0.11 * b
    leaf = (g > b + 10) & (g >= r - 4) & (lum > 28) & region
    leaf = ndimage.binary_opening(leaf, iterations=2)
    leaf = ndimage.binary_closing(leaf, iterations=2) & region
    # out over the leaves' dark rim: grow into dark green-ish pixels
    rim = (g >= b - 2) & (g >= r - 10) & (lum > 10) & region
    for _ in range(3):
        leaf |= ndimage.binary_dilation(leaf) & rim
    leaf = ndimage.binary_fill_holes(leaf)
    return ndimage.gaussian_filter(leaf.astype(np.float32), 0.7)
