"""The game's river current, ported from `look::river_flow` (src/world/look.rs,
flora stack a0ed565e) so the fish read the same current the view draws its
moving surface with. Returns (fx, fy) in cells a second (the view's
FLOW_FULL 2.6 at level 7), 0 off water and on still water.

The mock-up's first fish used their own estimate (along the water, signed
downhill), which ran against the view's current on the valley film: the
fish faced one way while the surface slid the other (Scott, 12-05 04:00Z:
"they look like they are swimming upstream but are facing downstream")."""
import heapq
import math
import numpy as np

FLOW_REACH = 56
FLOW_FULL = 2.6


def river_flow(wet):
    h, w = wet.shape
    W = wet.astype(np.int64)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.int64)
    sat = []
    for v in (W, W * xx, W * yy, W * xx * xx, W * yy * yy, W * xx * yy):
        s = np.zeros((h + 1, w + 1), np.int64)
        s[1:, 1:] = v.cumsum(0).cumsum(1)
        sat.append(s)
    x0 = np.clip(xx - FLOW_REACH, 0, w); x1 = np.clip(xx + FLOW_REACH + 1, 0, w)
    y0 = np.clip(yy - FLOW_REACH, 0, h); y1 = np.clip(yy + FLOW_REACH + 1, 0, h)
    m = [(s[y1, x1] - s[y0, x1] - s[y1, x0] + s[y0, x0]).astype(np.float64) for s in sat]
    n = np.maximum(m[0], 1.0)
    mx, my = m[1] / n, m[2] / n
    cxx = m[3] / n - mx * mx
    cyy = m[4] / n - my * my
    cxy = m[5] / n - mx * my
    tr = cxx + cyy
    root = np.sqrt((cxx - cyy) ** 2 + 4 * cxy * cxy)
    ok = wet & (tr > 1e-6)
    aniso = np.where(ok, root / np.maximum(tr, 1e-9), 0)
    across = np.maximum((tr - root) * 0.5, 0)
    width = np.sqrt(12 * across)
    th = 0.5 * np.arctan2(2 * cxy, cxx - cyy)
    ax, ay = np.where(ok, np.cos(th), 0), np.where(ok, np.sin(th), 0)
    t = np.clip((aniso - 0.35) / 0.35, 0, 1)
    strength = np.where(ok, t * t * (3 - 2 * t), 0).astype(np.float32)
    speed = strength * np.clip(40.0 / np.maximum(width, 1), 0.5, 1.0)
    key = (strength * 65535).astype(np.int64)
    # widest-first growth from each body's strongest cell
    idx = np.flatnonzero(wet.ravel())
    order = idx[np.argsort(-key.ravel()[idx], kind='stable')]
    axf, ayf, kf = ax.ravel(), ay.ravel(), key.ravel()
    dirx = np.zeros(h * w); diry = np.zeros(h * w)
    done = np.zeros(h * w, bool)
    body = np.full(h * w, -1, np.int64)
    wetf = wet.ravel()
    nb = 0
    for seed in order:
        if done[seed]:
            continue
        b = nb; nb += 1
        heap = [(-kf[seed], -seed, seed, seed)]
        while heap:
            _, _, i, frm = heapq.heappop(heap)
            if done[i]:
                continue
            done[i] = True
            body[i] = b
            a1, a2 = axf[i], ayf[i]
            f1, f2 = (a1, a2) if frm == i else (dirx[frm], diry[frm])
            if a1 * f1 + a2 * f2 < 0:
                dirx[i], diry[i] = -a1, -a2
            else:
                dirx[i], diry[i] = a1, a2
            x, y = i % w, i // w
            for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
                if 0 <= nx < w and 0 <= ny < h:
                    j = ny * w + nx
                    if wetf[j] and not done[j]:
                        heapq.heappush(heap, (-kf[j], -j, j, i))
    # every body the way most of the map's water runs (pointed down the
    # screen, or right where it lies across)
    sf = strength.ravel().astype(np.float64)
    c2 = (sf * (axf * axf - ayf * ayf))[wetf].sum()
    s2 = (sf * (2 * axf * ayf))[wetf].sum()
    th = 0.5 * math.atan2(s2, c2)
    rx, ry = math.cos(th), math.sin(th)
    if ry < -1e-3 or (abs(ry) <= 1e-3 and rx < 0):
        rx, ry = -rx, -ry
    bx = np.zeros(nb); by = np.zeros(nb)
    inb = body >= 0
    np.add.at(bx, body[inb], dirx[inb] * sf[inb])
    np.add.at(by, body[inb], diry[inb] * sf[inb])
    flip = np.zeros(h * w, bool)
    flip[inb] = (bx[body[inb]] * rx + by[body[inb]] * ry) < 0
    dx = np.where(flip, -dirx, dirx); dy = np.where(flip, -diry, diry)
    level = np.round(speed.ravel() * 7).clip(0, 7)
    way = np.mod(np.round(np.arctan2(dy, dx) / (2 * math.pi) * 32), 32)
    a = way * (2 * math.pi / 32)
    mag = level * (FLOW_FULL / 7.0)
    mag[~inb] = 0
    fx = (np.cos(a) * mag).reshape(h, w)
    fy = (np.sin(a) * mag).reshape(h, w)
    return fx, fy


if __name__ == '__main__':
    import sys, time
    sys.path.insert(0, __import__('os').path.dirname(__file__))
    from world import load_world
    for d in sys.argv[1:]:
        W = load_world(d)
        t0 = time.time()
        fx, fy = river_flow(W['wet'])
        sp = np.hypot(fx, fy)
        print(d, 'took %.1fs' % (time.time() - t0), 'moving cells', int((sp > 0).sum()), 'of', int(W['wet'].sum()), 'max', sp.max())
        np.save(d + '/flow.npy', np.stack([fx, fy]).astype(np.float32))
