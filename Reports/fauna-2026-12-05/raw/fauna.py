"""Fauna mock-up: an offline agent sim laid on real Larder World frames.

Every animal reads only what the game has: the walkers a cell (the look
buffer), the soldiers, the water, rock, plants, trees and height. Nothing is
scripted on a clock: each animal's state comes from what is near it.

Usage: fauna.py CLIPDIR OUTDIR KINDS [seed]
  KINDS: any of birds,fish,grazers joined by commas.
Writes OUTDIR/fNNNNN.png at 30 fps (the game's frames are 15 fps, held two
frames each; the animals step at 30).
"""
import sys, glob, json, math, os, re
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage
sys.path.insert(0, os.path.dirname(__file__))
from world import load_world

BIRD_WING = (104, 96, 84, 255)
BIRD_TIP = (46, 42, 40, 255)
BIRD_EDGE = (150, 140, 120, 255)
BIRD_BACK = (74, 68, 62, 255)
BIRD_HEAD = (58, 54, 50, 255)
SS = 3  # supersampling for the animals' layer
SUN = np.array([-0.55, 0.83])  # where shadows fall on screen (down-left), unit-ish
SUN = SUN / np.linalg.norm(SUN)


def frames_of(clip):
    pngs = sorted(glob.glob(clip + '/*-near.png'), key=lambda p: int(re.search(r'-(\d+)(ms|s)-near', p).group(1)) * (1 if 'ms-near' in p else 1000))
    return [p for p in pngs if os.path.exists(p + '.json')]


class Fields:
    def __init__(self, W):
        self.W = W
        h, w = W['h'], W['w']
        self.wet = W['wet']
        self.rock = W['rock']
        # Distance to shore inside water, and to water outside it.
        self.d_in = ndimage.distance_transform_edt(self.wet)
        self.d_out = ndimage.distance_transform_edt(~self.wet)
        self.d_rock = ndimage.distance_transform_edt(~self.rock)
        # River flow: along the water's length (perpendicular to the
        # shore-distance gradient), pointing downhill.
        sm = ndimage.gaussian_filter(self.d_in, 3)
        gy, gx = np.gradient(sm)
        tx, ty = -gy, gx
        n = np.hypot(tx, ty) + 1e-6
        tx, ty = tx / n, ty / n
        el = ndimage.gaussian_filter(W['elev'].astype(np.float32), 6)
        ey, ex = np.gradient(el)
        s = np.sign(-(tx * ex + ty * ey) + 1e-9)
        # make the sign coherent along the river: smooth the signed field
        fx, fy = ndimage.gaussian_filter(tx * s, 6), ndimage.gaussian_filter(ty * s, 6)
        n = np.hypot(fx, fy) + 1e-6
        self.flow = (fx / n, fy / n)
        self.plant = W['plant']
        self.plant_s = ndimage.gaussian_filter(W['plant'], 3)
        self.trees = W['trees']
        self.walk = None
        self.walk_s = None

    def set_walk(self, walk):
        self.walk = walk.astype(np.float32)
        # Walker density felt over a few cells.
        self.walk_s = ndimage.uniform_filter(self.walk, 9)

    def at(self, a, x, y):
        h, w = a.shape
        xi = int(min(max(x, 0), w - 1)); yi = int(min(max(y, 0), h - 1))
        return a[yi, xi]

    def slime_near(self, x, y, r):
        # walkers within r cells (box)
        h, w = self.walk.shape
        x0, x1 = int(max(0, x - r)), int(min(w, x + r + 1))
        y0, y1 = int(max(0, y - r)), int(min(h, y + r + 1))
        if x0 >= x1 or y0 >= y1:
            return 0.0, (0.0, 0.0)
        sub = self.walk[y0:y1, x0:x1]
        tot = sub.sum()
        if tot <= 0:
            return 0.0, (0.0, 0.0)
        yy, xx = np.mgrid[y0:y1, x0:x1]
        cx = (xx * sub).sum() / tot; cy = (yy * sub).sum() / tot
        return float(tot), (float(cx), float(cy))


def focus_dist(F, x, y, kind='any'):
    pts = F.focus.get(kind, []) if kind != 'any' else F.focus.get('squad', []) + F.focus.get('slime', [])
    if not pts:
        return 1e9
    return min(math.hypot(x - a, y - b) for a, b in pts)


def lerp(a, b, t):
    return a + (b - a) * t


# ----------------------------------------------------------------- birds
class Bird:
    def __init__(s, x, y, roost, rng):
        s.x, s.y = x, y
        s.vx = s.vy = 0.0
        s.alt = 0.0  # 0 perched, 1 flying high
        s.state = 'perch'
        s.roost = roost
        s.phase = rng.random() * 6.28
        s.rate = 6.5 + rng.random() * 2.0
        s.glide = 0.0
        s.calm = 0.0
        s.fear = 0.0
        s.hop = rng.random() * 8
        s.size = 0.9 + 0.2 * rng.random()


class Birds:
    """Roosting flocks in tree crowns. Fear is local: walkers within reach,
    soldiers within reach and gunfire; it spreads bird to bird (an alarm),
    so a roost lifts as one. Flying, they flock (Reynolds' three rules),
    flee the fear's source, then pick the quietest crown nearby and land."""

    def __init__(s, F, view, rng, roosts=6, ground=2):
        s.F, s.rng = F, rng
        x0, y0, x1, y1 = view
        roosts = int(min(7, max(2, (x1 - x0) * (y1 - y0) / 4000)))
        cand = [t for t in F.trees if x0 - 20 < t['x'] < x1 + 20 and y0 - 20 < t['y'] < y1 + 20 and t['r'] > 4 and t['burn'] == 0]
        rng.shuffle(cand)
        if getattr(F, 'focus', None):
            cand.sort(key=lambda t: 0 if 5 < focus_dist(F, t['x'], t['y']) < 26 else 1)
        s.birds = []
        used = []
        for t in cand:
            if len(used) >= roosts:
                break
            if any(math.hypot(t['x'] - u['x'], t['y'] - u['y']) < 30 for u in used):
                continue
            used.append(t)
            n = rng.integers(7, 14)
            for _ in range(n):
                a = rng.random() * 6.28; r = rng.random() * t['r'] * 0.8
                s.birds.append(Bird(t['x'] + r * math.cos(a), t['y'] + r * math.sin(a), t, rng))
        s.roost_trees = [t for t in F.trees if t['r'] > 3.5]
        # a flock or two foraging on open ground (grass, away from slime)
        sub = F.plant_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok = (sub > 0.25) & (F.d_out[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 3) & (F.d_rock[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 3)
        sl = F.walk_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok &= ndimage.distance_transform_edt(sl < 0.05) > 22
        ok[int((y1 - y0) * 0.82):, :] = False  # not under the bar
        ys, xs = np.nonzero(ok)
        for k in range(ground if len(xs) else 0):
            i = rng.integers(len(xs))
            cx, cy = xs[i] + max(0, x0), ys[i] + max(0, y0)
            if any(occl_trees(F, cx + dx, cy + dy) for dx, dy in ((0, 0), (4, 0), (-4, 0), (0, 4), (0, -4))):
                continue
            fake = dict(x=cx, y=cy, r=5.0)
            for _ in range(rng.integers(9, 16)):
                a = rng.random() * 6.28; r = rng.random() * 5
                bd = Bird(cx + r * math.cos(a), cy + r * math.sin(a), fake, rng)
                s.birds.append(bd)

    def threat(s, x, y, soldiers, shots):
        f = 0.0; sx = sy = 0.0
        n, (cx, cy) = s.F.slime_near(x, y, 14)
        if n > 90:
            w = min(n / 200.0, 3.0)
            f += w; sx += (x - cx) * w; sy += (y - cy) * w
        for (qx, qy) in soldiers:
            d = math.hypot(qx - x, qy - y)
            if d < 18:
                w = 1.6 * (1 - d / 18) + 0.4
                f += w; sx += (x - qx) / max(d, 1) * 10 * w; sy += (y - qy) / max(d, 1) * 10 * w
        if shots and any(math.hypot(qx - x, qy - y) < 40 for (qx, qy) in soldiers):
            f += 1.2
        return f, (sx, sy)

    def step(s, dt, soldiers, shots, t):
        B = s.birds
        # alarm spreads
        for b in B:
            f, away = s.threat(b.x, b.y, soldiers, shots)
            b.fear = max(b.fear * math.exp(-dt / 2.5), f)
            b.away = away
        for b in B:
            if b.state != 'fly':
                near = [o for o in B if o is not b and o.state == 'fly' and math.hypot(o.x - b.x, o.y - b.y) < 12]
                if near:
                    b.fear = max(b.fear, 1.3)
        for b in B:
            # flap while climbing or turning hard, glide when cruising
            if b.state in ('fly', 'land'):
                climbing = b.alt < 0.85 or b.fear > 1.0
                b.glide = lerp(b.glide, 0.0 if climbing else 1.0, 1 - math.exp(-dt * 1.5))
            else:
                b.glide = 0.0
            b.phase += dt * b.rate * (1.0 if b.state != 'perch' else 0.0) * (1 - 0.85 * b.glide)
            if b.state == 'perch':
                b.hop -= dt
                if b.fear > 1.0:
                    b.state = 'fly'
                    ax, ay = b.away
                    n = math.hypot(ax, ay) + 1e-6
                    sp = 18 + 6 * s.rng.random()
                    ang = math.atan2(ay, ax) + (s.rng.random() - 0.5) * 1.6
                    b.vx, b.vy = sp * math.cos(ang), sp * math.sin(ang)
                    b.calm = 0.0
                    b.roost = None
                    b.home = (b.x, b.y); b.flown = 0.0
                elif b.hop < 0:
                    # a hop within the crown: the only motion at rest
                    t0 = b.roost
                    a = s.rng.random() * 6.28; r = s.rng.random() * t0['r'] * 0.8
                    b.tx, b.ty = t0['x'] + r * math.cos(a), t0['y'] + r * math.sin(a)
                    b.state = 'hop'; b.hop = 3 + s.rng.random() * 9
            if b.state == 'hop':
                dx, dy = b.tx - b.x, b.ty - b.y
                d = math.hypot(dx, dy)
                if d < 0.3 or b.fear > 1.0:
                    b.state = 'perch' if b.fear <= 1.0 else 'fly'
                    if b.state == 'fly':
                        b.vx, b.vy = (s.rng.random() - .5) * 20, (s.rng.random() - .5) * 20
                else:
                    sp = min(8.0 if b.alt > 0.1 else 2.0, d / dt)
                    b.x += dx / d * sp * dt; b.y += dy / d * sp * dt
                b.alt = lerp(b.alt, 0.25 if b.state == 'hop' else 0.0, 1 - math.exp(-dt * 8))
            if b.state in ('fly', 'land'):
                # boids
                cx = cy = vx = vy = 0.0; sepx = sepy = 0.0; k = 0
                for o in B:
                    if o is b or o.state not in ('fly', 'land'):
                        continue
                    dx, dy = o.x - b.x, o.y - b.y
                    d = math.hypot(dx, dy)
                    if d < 18:
                        k += 1; cx += o.x; cy += o.y; vx += o.vx; vy += o.vy
                        if d < 4.2:
                            sepx -= dx / max(d, .2) * (4.2 - d); sepy -= dy / max(d, .2) * (4.2 - d)
                ax = ay = 0.0
                if k:
                    ax += (cx / k - b.x) * 0.45 + (vx / k - b.vx) * 1.4
                    ay += (cy / k - b.y) * 0.45 + (vy / k - b.vy) * 1.4
                ax += sepx * 16; ay += sepy * 16
                b.calm += dt if b.fear < 0.6 else 0
                if b.state == 'fly':
                    fx, fy = b.away
                    n = math.hypot(fx, fy)
                    if b.fear > 0.6 and n > 0:
                        ax += fx / n * 14 * min(b.fear, 2); ay += fy / n * 14 * min(b.fear, 2)
                    # a wheel, held near where the flock rose (it circles
                    # before it settles, rather than leaving the map)
                    ax += -b.vy * 0.5; ay += b.vx * 0.5
                    b.flown = getattr(b, 'flown', 0.0) + dt
                    hm = getattr(b, 'home', None)
                    if hm is not None and b.flown > 0.8:
                        ax += (hm[0] - b.x) * 0.35; ay += (hm[1] - b.y) * 0.35
                    if b.calm > 1.8 + s.rng.random() * 1.5:
                        # quietest crown 25-80 cells off
                        best, bs = None, 1e9
                        for t0 in s.roost_trees:
                            d = math.hypot(t0['x'] - b.x, t0['y'] - b.y)
                            if 15 < d < 60:
                                f, _ = s.threat(t0['x'], t0['y'], soldiers, False)
                                sc = f * 100 + d * 0.3 + s.rng.random() * 8
                                if sc < bs:
                                    best, bs = t0, sc
                        if best is not None:
                            # the flock follows the first to choose
                            for o in B:
                                if o.state == 'fly' and math.hypot(o.x - b.x, o.y - b.y) < 16:
                                    o.state = 'land'; o.roost = best
                                    a = s.rng.random() * 6.28; r = s.rng.random() * best['r'] * 0.8
                                    o.tx, o.ty = best['x'] + r * math.cos(a), best['y'] + r * math.sin(a)
                else:
                    dx, dy = b.tx - b.x, b.ty - b.y
                    d = math.hypot(dx, dy)
                    ax += dx / max(d, 1) * 30 - b.vx * 1.5 * (1 if d < 15 else 0.3)
                    ay += dy / max(d, 1) * 30 - b.vy * 1.5 * (1 if d < 15 else 0.3)
                    if d < 0.8:
                        b.state = 'perch'; b.vx = b.vy = 0; b.hop = 4 + s.rng.random() * 8
                    if b.fear > 1.2:
                        b.state = 'fly'
                b.vx += ax * dt; b.vy += ay * dt
                sp = math.hypot(b.vx, b.vy)
                top = 15 if b.state == 'fly' else max(4, min(22, math.hypot(b.tx - b.x, b.ty - b.y) * 1.5))
                lo = 9 if b.state == 'fly' else 0
                if sp > top:
                    b.vx, b.vy = b.vx / sp * top, b.vy / sp * top
                elif sp < lo and sp > 0:
                    b.vx, b.vy = b.vx / sp * lo, b.vy / sp * lo
                b.x += b.vx * dt; b.y += b.vy * dt
                want = 1.0 if b.state == 'fly' else min(1.0, math.hypot(b.tx - b.x, b.ty - b.y) / 14)
                b.alt = lerp(b.alt, want, 1 - math.exp(-dt * 3))

    def draw(s, lay, shad, cam, occl):
        z = cam['zoom'] * SS
        for b in s.birds:
            px, py = (b.x - cam['x']) * z, (b.y - cam['y']) * z
            if not (-60 < px < cam['sw'] * SS + 60 and -60 < py < cam['sh'] * SS + 60):
                continue
            hidden = b.alt < 0.15 and occl(b.x, b.y)
            heading = math.atan2(b.vy, b.vx) if (b.vx or b.vy) else b.phase
            flap = math.sin(b.phase)
            perched = b.state == 'perch' or (b.state == 'hop' and b.alt < 0.1)
            size = 1.45 * b.size * z * (0.85 + 0.35 * b.alt)
            if hidden and b.alt < 0.3:
                continue  # in the leaves: unseen until it lifts
            if perched:
                # on open ground: a small body, head bobbing as it pecks
                peck = 0.15 * size * max(0.0, math.sin(b.phase * 0.0 + b.hop * 3.1))
                pts = ellipse_pts(px, py, math.cos(b.hop), math.sin(b.hop), 0.45 * size, 0.24 * size)
                shad.polygon([(x + SUN[0] * .3 * z, y + SUN[1] * .3 * z) for x, y in pts], fill=(0, 0, 0, 110))
                lay.polygon(pts, fill=BIRD_BACK)
                hx, hy = math.cos(b.hop), math.sin(b.hop)
                lay.ellipse([px + hx * (.42 * size + peck) - .14 * size, py + hy * (.42 * size + peck) - .14 * size, px + hx * (.42 * size + peck) + .14 * size, py + hy * (.42 * size + peck) + .14 * size], fill=BIRD_HEAD)
                continue
            flap = flap * (1 - b.glide) + 0.55 * b.glide
            # shadow on the ground, cast down the light: farther the higher
            off = 2.5 + 7.0 * b.alt
            sx, sy = px + SUN[0] * off * z, py + SUN[1] * off * z
            pts = bird_shape(sx, sy, heading, size, flap)
            shad.polygon(pts, fill=(0, 0, 0, int(120 - 60 * b.alt)))
            pts = bird_shape(px, py, heading, size, flap)
            lay.polygon(pts, fill=BIRD_WING)
            # the wing's leading edge catches the light; back and head
            hx, hy = math.cos(heading), math.sin(heading)
            # dark primaries at the tips, the leading edge lit
            n = len(pts) // 2
            for tip, a1, b1 in ((pts[4], pts[3], pts[5]), (pts[-4], pts[-3], pts[-5])):
                lay.polygon([((tip[0] * 3 + a1[0]) / 4, (tip[1] * 3 + a1[1]) / 4), tip, ((tip[0] * 2 + b1[0]) / 3, (tip[1] * 2 + b1[1]) / 3), ((tip[0] + a1[0] + b1[0]) / 3, (tip[1] + a1[1] + b1[1]) / 3)], fill=BIRD_TIP)
            lay.line([pts[2], pts[3], pts[4]], fill=BIRD_EDGE, width=max(1, int(.1 * size)))
            lay.line([pts[-3], pts[-4], pts[-5]][::-1] if False else [pts[-3], pts[-4]], fill=BIRD_EDGE, width=max(1, int(.1 * size)))
            lay.polygon(ellipse_pts(px, py, hx, hy, .5 * size, .17 * size), fill=BIRD_BACK)
            lay.ellipse([px + hx * .48 * size - .13 * size, py + hy * .48 * size - .13 * size, px + hx * .48 * size + .13 * size, py + hy * .48 * size + .13 * size], fill=BIRD_HEAD)


def occl_trees(F, x, y):
    for t in F.trees:
        if (x - t['x']) ** 2 + (y - t['y']) ** 2 < (t['r'] * 1.1) ** 2:
            return True
    return False


def bird_shape(px, py, heading, size, flap):
    # Top-down: a short body, two broad wings with a curved trailing edge
    # and a fanned tail; the span breathes with the wingbeat (seen from
    # above a downstroke narrows the span and sweeps the tips back).
    hx, hy = math.cos(heading), math.sin(heading)
    nx, ny = -hy, hx
    span = size * (1.0 + 0.3 * flap)
    sweep = size * (0.22 - 0.18 * flap)
    def P(f, sd):  # f along the heading, sd across (in sizes)
        return (px + hx * f * size + nx * sd, py + hy * f * size + ny * sd)
    out = []
    for side in (1, -1):
        pts = [P(0.5, 0), P(0.3, side * .1 * size), P(0.18, side * .16 * size),
               P(0.1 - 0.3 * sweep / size, side * .6 * span), P(-0.08 - sweep / size, side * span),
               P(-0.28 - 0.7 * sweep / size, side * .72 * span), P(-0.3 - 0.3 * sweep / size, side * .38 * span),
               P(-0.2, side * .14 * size), P(-0.55, side * .14 * size), P(-0.62, side * .06 * size)]
        out.append(pts)
    right = out[1][1:]
    right.reverse()
    return out[0] + right


# ------------------------------------------------------------------ fish
class Fish:
    pass


class Shoals:
    """Fish in the water. They hold against the river's current in loose
    shoals, keep off the bank, and dart from anything wading (soldiers) or
    slime entering the water; the dart is a real burst, so the flank's
    flash shows a turn that happened. Slime that closes round a fish eats
    it (a walker rule: fish under dense slime lose health)."""

    def __init__(s, F, view, rng, shoals=5):
        s.F, s.rng = F, rng
        x0, y0, x1, y1 = view
        di = F.d_in[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok = (di > 2.0) & (di < 8)
        ok[int((y1 - y0) * 0.85):, :] = False
        ys, xs = np.nonzero(ok)
        shoals = int(min(7, max(3, len(xs) / 900)))
        s.fish = []
        if len(xs) == 0:
            return
        near = [i for i in range(0, len(xs), 7) if 5 < focus_dist(F, xs[i] + max(0, x0), ys[i] + max(0, y0), 'wade') < 24] if getattr(F, 'focus', None) else []
        for k in range(shoals):
            i = near[rng.integers(len(near))] if (near and k < max(1, shoals // 2 + 1)) else rng.integers(len(xs))
            cx, cy = xs[i] + max(0, x0), ys[i] + max(0, y0)
            for _ in range(rng.integers(4, 9)):
                f = Fish()
                f.x = cx + rng.normal() * 4; f.y = cy + rng.normal() * 4
                if not F.at(F.wet, f.x, f.y):
                    f.x, f.y = cx, cy
                fx, fy = F.at(F.flow[0], f.x, f.y), F.at(F.flow[1], f.x, f.y)
                f.h = math.atan2(-fy, -fx)
                f.vx = f.vy = 0.0
                f.len = 2.2 + 1.0 * rng.random()
                f.wag = rng.random() * 6.28
                f.flash = 0.0
                f.fear = 0.0
                f.hp = 1.0
                f.home = k
                s.fish.append(f)

    def step(s, dt, soldiers, shots, t):
        F = s.F
        for f in s.fish:
            if f.hp <= 0:
                continue
            fx, fy = F.at(F.flow[0], f.x, f.y), F.at(F.flow[1], f.x, f.y)
            cur = 3.0
            ax = ay = 0.0
            # hold against the current
            ax += -fx * cur * 1.2; ay += -fy * cur * 1.2
            # shoal
            cx = cy = 0.0; k = 0; sepx = sepy = 0.0
            for o in s.fish:
                if o is f or o.hp <= 0:
                    continue
                dx, dy = o.x - f.x, o.y - f.y
                d = math.hypot(dx, dy)
                if d < 12:
                    k += 1; cx += o.x; cy += o.y
                    if d < 3.2:
                        sepx -= dx / max(d, .2) * (3.2 - d); sepy -= dy / max(d, .2) * (3.2 - d)
            if k:
                ax += (cx / k - f.x) * 0.6; ay += (cy / k - f.y) * 0.6
            ax += sepx * 6; ay += sepy * 6
            # wander
            ax += math.cos(t * 0.7 + f.wag) * 1.5; ay += math.sin(t * 0.9 + f.wag * 1.3) * 1.5
            # threats: waders and slime in the water
            fear = 0.0; tx = ty = 0.0
            for (qx, qy) in soldiers:
                d = math.hypot(qx - f.x, qy - f.y)
                if d < 15 and F.at(F.wet, qx, qy):
                    w = (15 - d) / 15
                    fear += w * 3; tx += (f.x - qx) / max(d, .5) * w; ty += (f.y - qy) / max(d, .5) * w
            n, (sx, sy) = F.slime_near(f.x, f.y, 7)
            if n > 4:
                w = min(n / 30, 2)
                fear += w; tx += (f.x - sx) * w * .3; ty += (f.y - sy) * w * .3
            f.fear = max(f.fear * math.exp(-dt / 0.8), fear)
            if f.fear > 0.3:
                nn = math.hypot(tx, ty) + 1e-6
                ax += tx / nn * 120 * min(f.fear, 1.5); ay += ty / nn * 120 * min(f.fear, 1.5)
            # keep off the bank: climb the shore-distance gradient
            d_in = F.at(F.d_in, f.x, f.y)
            if d_in > 7 and f.fear < 0.3:
                gx = F.at(F.d_in, f.x + 1, f.y) - F.at(F.d_in, f.x - 1, f.y)
                gy = F.at(F.d_in, f.x, f.y + 1) - F.at(F.d_in, f.x, f.y - 1)
                ax -= gx * 2; ay -= gy * 2
            if d_in < 3.5:
                gx = F.at(F.d_in, f.x + 1, f.y) - F.at(F.d_in, f.x - 1, f.y)
                gy = F.at(F.d_in, f.x, f.y + 1) - F.at(F.d_in, f.x, f.y - 1)
                ax += gx * 25 * (3.5 - d_in); ay += gy * 25 * (3.5 - d_in)
            f.vx += ax * dt; f.vy += ay * dt
            f.vx *= math.exp(-dt * 2.2); f.vy *= math.exp(-dt * 2.2)
            sp = math.hypot(f.vx, f.vy)
            top = 22 if f.fear > 0.3 else 5
            if sp > top:
                f.vx, f.vy = f.vx / sp * top, f.vy / sp * top
            # the water carries them
            nx_, ny_ = f.x + (f.vx + fx * cur) * dt, f.y + (f.vy + fy * cur) * dt
            if F.at(F.wet, nx_, ny_):
                f.x, f.y = nx_, ny_
            else:
                f.vx, f.vy = -f.vx * .5, -f.vy * .5
            # heading: toward motion through the water, else into the current
            mvx, mvy = f.vx, f.vy
            want = math.atan2(mvy, mvx) if math.hypot(mvx, mvy) > 1.2 else math.atan2(-fy, -fx)
            dh = (want - f.h + math.pi) % (2 * math.pi) - math.pi
            turn = max(-8 * dt, min(8 * dt, dh * min(1, dt * 6)))
            f.h += turn
            f.flash = max(f.flash * math.exp(-dt / 0.25), min(1.0, abs(turn) / dt / 6.0) if math.hypot(f.vx, f.vy) > 4 else 0)
            f.wag += dt * (8 + 3 * math.hypot(f.vx, f.vy))
            # eaten under dense slime
            if F.at(F.walk_s, f.x, f.y) > 1.2:
                f.hp -= dt * 0.8

    def draw(s, lay, shad, cam, occl):
        z = cam['zoom'] * SS
        F = s.F
        for f in s.fish:
            if f.hp <= 0:
                continue
            px, py = (f.x - cam['x']) * z, (f.y - cam['y']) * z
            if not (-40 < px < cam['sw'] * SS + 40 and -40 < py < cam['sh'] * SS + 40):
                continue
            depth = min(1.0, max(0.0, (F.at(F.d_in, f.x, f.y) - 2) / 10))
            vis = (0.95 - 0.6 * depth) * max(f.hp, 0)
            L = f.len * z
            hx, hy = math.cos(f.h), math.sin(f.h)
            nx, ny = -hy, hx
            wag = math.sin(f.wag) * 0.16 * L
            prof = [(0.5, 0.0), (0.4, 0.09), (0.2, 0.14), (-0.05, 0.12), (-0.3, 0.06), (-0.42, 0.025)]
            def body(ox, oy, k=1.0):
                left = [(px + ox + hx * u * L + nx * (wd * L * k + wag * max(0, -u) * 2), py + oy + hy * u * L + ny * (wd * L * k + wag * max(0, -u) * 2)) for u, wd in prof]
                right = [(px + ox + hx * u * L - nx * (wd * L * k - wag * max(0, -u) * 2), py + oy + hy * u * L - ny * (wd * L * k - wag * max(0, -u) * 2)) for u, wd in reversed(prof)]
                tl = (px + ox - hx * 0.58 * L + nx * (wag * 1.3 + 0.11 * L), py + oy - hy * 0.58 * L + ny * (wag * 1.3 + 0.11 * L))
                tr = (px + ox - hx * 0.58 * L + nx * (wag * 1.3 - 0.11 * L), py + oy - hy * 0.58 * L + ny * (wag * 1.3 - 0.11 * L))
                return left + [tl, tr] + right
            # its shadow on the bed, only where the bed shows (shallows)
            so = (0.9 + 1.5 * depth) * z * 0.5
            shad.polygon(body(SUN[0] * so, SUN[1] * so), fill=(0, 0, 0, int(140 * (1 - depth) * max(f.hp, 0))))
            fl = f.flash
            back = (int(lerp(52, 196, fl)), int(lerp(62, 206, fl)), int(lerp(58, 196, fl)), int(255 * vis))
            lay.polygon(body(0, 0), fill=back)
            # the lit flank (top-left light) as a thin pale edge
            lit = (int(lerp(104, 220, fl)), int(lerp(118, 226, fl)), int(lerp(110, 214, fl)), int(220 * vis))
            side = 1 if (nx * -0.7 + ny * -0.7) > 0 else -1
            lay.line([(px + hx * .38 * L + side * nx * .07 * L, py + hy * .38 * L + side * ny * .07 * L), (px - hx * .28 * L + side * nx * .07 * L + nx * wag * .5, py - hy * .28 * L + side * ny * .07 * L + ny * wag * .5)], fill=lit, width=max(1, int(0.06 * L)))


# --------------------------------------------------------------- grazers
class Grazer:
    pass


class Herds:
    """Small grazers on the plants. They drift up the plants' density and
    crop it, keep a herd's spacing, and flee soldiers and slime; alarm
    spreads through the herd and shows as the pale rump (a real state). A
    grazer the slime closes round is held and eaten (walker density)."""

    def __init__(s, F, view, rng, herds=2):
        s.F, s.rng = F, rng
        x0, y0, x1, y1 = view
        sub = F.plant_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok = (sub > 0.35) & (F.d_out[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 2) & (F.d_rock[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 3)
        sl = F.walk_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok &= ndimage.distance_transform_edt(sl < 0.05) > 30
        ok[int((y1 - y0) * 0.82):, :] = False
        ys, xs = np.nonzero(ok)
        herds = int(min(3, max(1, (x1 - x0) * (y1 - y0) / 12000)))
        s.g = []
        if len(xs) == 0:
            return
        centres = []
        near = [i for i in range(0, len(xs), 5) if 14 < focus_dist(F, xs[i] + max(0, x0), ys[i] + max(0, y0), 'mid') < 28 and focus_dist(F, xs[i] + max(0, x0), ys[i] + max(0, y0), 'start') > 45] if getattr(F, 'focus', None) else []
        for k in range(herds):
            for _ in range(50):
                i = near[rng.integers(len(near))] if near else rng.integers(len(xs))
                c = (xs[i] + max(0, x0), ys[i] + max(0, y0))
                if all(math.hypot(c[0] - a, c[1] - b) > 40 for a, b in centres):
                    break
            if os.environ.get('HERD_AT') and k == 0:
                c = tuple(float(v) for v in os.environ['HERD_AT'].split(','))
            centres.append(c)
            for _ in range(rng.integers(5, 9)):
                g = Grazer()
                g.x = c[0] + rng.normal() * 6; g.y = c[1] + rng.normal() * 6
                g.h = rng.random() * 6.28
                g.vx = g.vy = 0.0
                g.fear = 0.0
                g.head = 0.0  # 0 down grazing, 1 up
                g.gait = rng.random() * 6.28
                g.size = 0.65 + 0.5 * rng.random()
                g.hp = 1.0
                g.held = 0.0
                g.wtx, g.wty = 0.0, 0.0
                g.wt = 0.0
                s.g.append(g)

    def step(s, dt, soldiers, shots, t):
        F = s.F
        for g in s.g:
            if g.hp <= 0:
                continue
            fear = 0.0; tx = ty = 0.0
            for (qx, qy) in soldiers:
                d = math.hypot(qx - g.x, qy - g.y)
                if d < 34:
                    w = (34 - d) / 34 * 2.2
                    fear += w; tx += (g.x - qx) / max(d, .5) * w; ty += (g.y - qy) / max(d, .5) * w
            n, (sx, sy) = F.slime_near(g.x, g.y, 12)
            if n > 6:
                w = min(n / 40, 2.5)
                fear += w; tx += (g.x - sx) * w * .2; ty += (g.y - sy) * w * .2
            if shots and any(math.hypot(qx - g.x, qy - g.y) < 45 for (qx, qy) in soldiers):
                fear += 0.8
            g.fear = max(g.fear * math.exp(-dt / 3.0), fear)
            g.tx, g.ty = tx, ty
        for g in s.g:
            if g.hp <= 0:
                continue
            for o in s.g:
                if o is not g and o.hp > 0 and o.fear > 1.0 and math.hypot(o.x - g.x, o.y - g.y) < 14:
                    g.fear = max(g.fear, 0.9 * o.fear)
                    if math.hypot(g.tx, g.ty) < 1e-3:
                        g.tx, g.ty = o.vx, o.vy
        for g in s.g:
            if g.hp <= 0:
                continue
            ax = ay = 0.0
            alarmed = g.fear > 0.7
            # herd spacing and pull
            cx = cy = 0.0; k = 0; sepx = sepy = 0.0; vx = vy = 0.0
            for o in s.g:
                if o is g or o.hp <= 0:
                    continue
                dx, dy = o.x - g.x, o.y - g.y
                d = math.hypot(dx, dy)
                if d < 20:
                    k += 1; cx += o.x; cy += o.y; vx += o.vx; vy += o.vy
                    if d < 5.5:
                        sepx -= dx / max(d, .2) * (5.5 - d); sepy -= dy / max(d, .2) * (5.5 - d)
            if k:
                ax += (cx / k - g.x) * (0.25 if not alarmed else 0.6)
                ay += (cy / k - g.y) * (0.25 if not alarmed else 0.6)
                if alarmed:
                    ax += (vx / k - g.vx) * 1.5; ay += (vy / k - g.vy) * 1.5
            ax += sepx * 10; ay += sepy * 10
            if alarmed:
                nn = math.hypot(g.tx, g.ty) + 1e-6
                ax += g.tx / nn * 40; ay += g.ty / nn * 40
                top = 14
            else:
                # graze: amble to a better patch now and then
                g.wt -= dt
                if g.wt <= 0:
                    best = (g.x, g.y); bv = -1
                    for _ in range(8):
                        a = s.rng.random() * 6.28; r = 2 + s.rng.random() * 7
                        x, y = g.x + r * math.cos(a), g.y + r * math.sin(a)
                        v = F.at(F.plant_s, x, y) + s.rng.random() * 0.2
                        if v > bv and not F.at(F.wet, x, y) and not F.at(F.rock, x, y):
                            best, bv = (x, y), v
                    g.wtx, g.wty = best
                    g.wt = 2 + s.rng.random() * 5
                dx, dy = g.wtx - g.x, g.wty - g.y
                d = math.hypot(dx, dy)
                if d > 0.6:
                    ax += dx / d * 4; ay += dy / d * 4
                top = 1.6
            # keep out of water and rock
            for arr, pad in ((F.d_out, 2.5), (F.d_rock, 2.5)):
                dv = F.at(arr, g.x, g.y)
                if dv < pad:
                    gx = F.at(arr, g.x + 1, g.y) - F.at(arr, g.x - 1, g.y)
                    gy = F.at(arr, g.x, g.y + 1) - F.at(arr, g.x, g.y - 1)
                    ax += gx * 30; ay += gy * 30
            g.vx += ax * dt; g.vy += ay * dt
            g.vx *= math.exp(-dt * 2.5); g.vy *= math.exp(-dt * 2.5)
            # held by slime around it
            dens = F.at(F.walk_s, g.x, g.y)
            if dens > 1.0:
                g.held = min(1.0, g.held + dt * 0.8)
                g.hp -= dt * 0.25 * dens
            sp = math.hypot(g.vx, g.vy)
            top *= (1 - 0.9 * g.held)
            if sp > top:
                g.vx, g.vy = g.vx / sp * top, g.vy / sp * top
            nx_, ny_ = g.x + g.vx * dt, g.y + g.vy * dt
            if not F.at(F.wet, nx_, ny_) and not F.at(F.rock, nx_, ny_):
                g.x, g.y = nx_, ny_
            sp = math.hypot(g.vx, g.vy)
            if sp > 0.4:
                want = math.atan2(g.vy, g.vx)
                dh = (want - g.h + math.pi) % (2 * math.pi) - math.pi
                g.h += dh * min(1, dt * (8 if alarmed else 2.5))
            g.gait += dt * (1.2 * sp + (0.4 if sp > 0.15 else 0))
            g.head = lerp(g.head, 1.0 if (g.fear > 0.35 or sp > 2) else 0.0, 1 - math.exp(-dt * 5))
            g.alarm = min(1.0, max(0.0, (g.fear - 0.5)))

    def draw(s, lay, shad, cam, occl):
        # A shell grazer: a domed, plated back (lit from the top left like
        # every raised thing in the game), six legs splayed out from under
        # it in a tripod gait, a small head. From above, legs that splay
        # read where a mammal's tucked legs would not.
        z = cam['zoom'] * SS
        for g in s.g:
            if g.hp <= -0.5:
                continue
            px, py = (g.x - cam['x']) * z, (g.y - cam['y']) * z
            if not (-60 < px < cam['sw'] * SS + 60 and -60 < py < cam['sh'] * SS + 60):
                continue
            hide = 0.3 if occl(g.x, g.y) else 1.0
            life = max(0.0, min(1.0, g.hp))
            sz = 3.0 * g.size * z * (0.7 + 0.3 * life)
            sp = math.hypot(g.vx, g.vy)
            hx, hy = math.cos(g.h), math.sin(g.h)
            nx, ny = -hy, hx
            L, Wd = 1.0 * sz, 0.78 * sz
            cxp, cyp = px, py
            A = int(255 * hide)
            # shadow
            so = 0.45 * z
            shad.polygon(ellipse_pts(cxp + SUN[0] * so, cyp + SUN[1] * so, hx, hy, L * .62, Wd * .62), fill=(0, 0, 0, int(120 * hide)))
            # legs: three a side, tripod gait (1,3,5 / 2,4,6), swing with speed
            moving = min(1.0, sp / 1.2)
            for i, (fb, base) in enumerate(((0.32, 0.55), (0.0, 0.62), (-0.3, 0.55))):
                for side in (-1, 1):
                    ph = g.gait * 2 + (0 if (i + (side > 0)) % 2 else math.pi)
                    swing = math.sin(ph) * 0.22 * L * moving
                    lift = max(0, math.cos(ph)) * moving
                    rx = cxp + hx * fb * L + nx * side * Wd * 0.35
                    ry = cyp + hy * fb * L + ny * side * Wd * 0.35
                    reach = (base + 0.18 - 0.08 * lift) * Wd
                    knee = (rx + nx * side * reach * 0.75 + hx * (swing * 0.6 + fb * L * 0.25), ry + ny * side * reach * 0.75 + hy * (swing * 0.6 + fb * L * 0.25))
                    foot = (knee[0] + nx * side * reach * 0.35 + hx * (swing * 0.5 + fb * L * 0.35), knee[1] + ny * side * reach * 0.35 + hy * (swing * 0.5 + fb * L * 0.35))
                    lay.line([(rx, ry), knee, foot], fill=(44, 38, 32, A), width=max(1, int(0.075 * sz)), joint='curve')
            # head
            hd = 0.56 * L
            hpx, hpy = cxp + hx * hd, cyp + hy * hd
            head_r = 0.2 * sz
            lay.polygon(ellipse_pts(hpx, hpy, hx, hy, head_r * 1.1, head_r * 0.95), fill=(62, 54, 44, A))
            # feelers when alert
            if g.head > 0.4:
                for side in (-1, 1):
                    lay.line([(hpx + hx * head_r * .8, hpy + hy * head_r * .8), (hpx + hx * head_r * 2.0 + nx * side * head_r * 1.0, hpy + hy * head_r * 2.0 + ny * side * head_r * 1.0)], fill=(70, 60, 50, int(A * min(1, g.head))), width=max(1, int(0.05 * sz)))
            # shell: dark rim, lit dome toward the light, plates
            col = (int(lerp(100, 50, 1 - life)), int(lerp(90, 44, 1 - life)), int(lerp(66, 36, 1 - life)), A)
            rim = (int(col[0] * .55), int(col[1] * .55), int(col[2] * .55), A)
            lay.polygon(ellipse_pts(cxp, cyp, hx, hy, L * .5, Wd * .5), fill=rim)
            lay.polygon(ellipse_pts(cxp, cyp, hx, hy, L * .45, Wd * .45), fill=col)
            lx, ly = cxp - 0.12 * L, cyp - 0.12 * L
            hi = (int(lerp(col[0], 170, .35)), int(lerp(col[1], 160, .35)), int(lerp(col[2], 128, .35)), A)
            lay.polygon(ellipse_pts(lx, ly, hx, hy, L * .22, Wd * .2), fill=hi)
            for u in (-0.15, 0.12):
                p0 = (cxp + hx * u * L + nx * Wd * .42, cyp + hy * u * L + ny * Wd * .42)
                p1 = (cxp + hx * (u + .05) * L - nx * Wd * .42, cyp + hy * (u + .05) * L - ny * Wd * .42)
                lay.line([p0, p1], fill=rim, width=max(1, int(0.05 * sz)))
            # alarm: the shell's pale fringe flares (a real state)
            ra = getattr(g, 'alarm', 0.0)
            if ra > 0.05:
                rx, ry = cxp - hx * .4 * L, cyp - hy * .4 * L
                lay.polygon(ellipse_pts(rx, ry, hx, hy, .12 * L, Wd * .34), fill=(int(lerp(col[0], 226, ra)), int(lerp(col[1], 214, ra)), int(lerp(col[2], 190, ra)), A))


def ellipse_pts(cx, cy, hx, hy, a, b, n=14):
    nx, ny = -hy, hx
    return [(cx + hx * a * math.cos(t) + nx * b * math.sin(t), cy + hy * a * math.cos(t) + ny * b * math.sin(t)) for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]


HUD = [(0, 0, 240, 42), (470, 0, 810, 42), (1130, 0, 1280, 42), (0, 712, 1280, 800)]


def main():
    clip, out, kinds = sys.argv[1], sys.argv[2], sys.argv[3].split(',')
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 3
    os.makedirs(out, exist_ok=True)
    W = load_world(clip)
    F = Fields(W)
    pngs = frames_of(clip)
    if os.environ.get("LIMIT"): pngs = pngs[int(os.environ.get("SKIP", "0")):int(os.environ.get("SKIP", "0")) + int(os.environ["LIMIT"])]
    rng = np.random.default_rng(seed)
    cam0 = json.load(open(pngs[0] + '.json'))
    view = (cam0['x'], cam0['y'], cam0['x'] + cam0['sw'] / cam0['zoom'], cam0['y'] + cam0['sh'] / cam0['zoom'])
    F.set_walk(np.fromfile(pngs[0] + '.walk', np.uint8).reshape(W['h'], W['w']))
    # Where things happen in this clip (to place animals where the film
    # shows them reacting): the squad's path, where it wades, and where
    # dense slime arrives part way through.
    F.focus = {'squad': [], 'wade': [], 'slime': [], 'mid': [], 'start': []}
    first = None
    n = len(pngs)
    for k in range(0, n, 15):
        j = json.load(open(pngs[k] + '.json'))
        for (x, y) in j['soldiers']:
            F.focus['squad'].append((x, y))
            if 0.2 * n < k < 0.6 * n:
                F.focus['mid'].append((x, y))
            if k == 0:
                F.focus['start'].append((x, y))
            if F.at(F.wet, x, y) and F.at(F.d_in, x, y) > 1.5:
                F.focus['wade'].append((x, y))
        if 0.2 * n < k < 0.75 * n:
            wk = ndimage.uniform_filter(np.fromfile(pngs[k] + '.walk', np.uint8).reshape(W['h'], W['w']).astype(np.float32), 9)
            new = (wk > 1.0) & (F.walk_s < 0.3)
            ys_, xs_ = np.nonzero(new[::6, ::6])
            F.focus['slime'] += [(x * 6, y * 6) for x, y in zip(xs_, ys_)][:400]
    sims = []
    if 'birds' in kinds:
        sims.append(Birds(F, view, rng))
    if 'fish' in kinds:
        sims.append(Shoals(F, view, rng))
    if 'grazers' in kinds:
        sims.append(Herds(F, view, rng))
    # crown occlusion
    crowns = [(t['x'], t['y'], t['r'] * 1.05) for t in W['trees'] if t['burn'] < 200]

    def occl(x, y):
        for cx, cy, r in crowns:
            if (x - cx) ** 2 + (y - cy) ** 2 < r * r:
                return True
        return False

    log = open(clip + '/log').read() if os.path.exists(clip + '/log') else ''
    shots = [int(m) for m in re.findall(r"\n  t +[0-9]+ s: mould.*?shots ([0-9]+)", log)]
    if os.environ.get("LIMIT"):
        shots = shots[int(os.environ.get("SKIP", "0")):]
    prev_sold = None
    fi = 0
    warm = 3.0  # seconds of settling before the first frame
    t = 0.0
    dt = 1 / 30
    # warm-up on the first frame's data
    s0 = []  # settle undisturbed: every reaction to the squad is in the film
    for _ in range(int(warm / dt)):
        for sm in sims:
            sm.step(dt, s0, False, t)
        t += dt
    for k, png in enumerate(pngs):
        cam = json.load(open(png + '.json'))
        F.set_walk(np.fromfile(png + '.walk', np.uint8).reshape(W['h'], W['w']))
        sold = [tuple(p) for p in cam['soldiers']]
        nxt = json.load(open(pngs[k + 1] + '.json'))['soldiers'] if k + 1 < len(pngs) else cam['soldiers']
        # gunfire: the squad standing near slime fires (the log's shots count rises)
        firing = shots[k] > shots[max(0, k - 4)] if k < len(shots) else False
        if os.environ.get('DRY'):
            for sub in range(2):
                sl = sold
                for sm in sims:
                    sm.step(dt, sl, firing, t)
                t += dt
            if k % 15 == 0:
                msg = [f't={cam["t"]:.1f} fire={int(firing)}']
                for sm in sims:
                    if isinstance(sm, Birds):
                        st = {}
                        for b in sm.birds:
                            st[b.state] = st.get(b.state, 0) + 1
                        inview = sum(1 for b in sm.birds if b.state != 'perch' and cam['x'] < b.x < cam['x'] + cam['sw'] / cam['zoom'] and cam['y'] < b.y < cam['y'] + cam['sh'] / cam['zoom'])
                        msg.append(f'birds {st} flying-in-view {inview} maxfear {max(b.fear for b in sm.birds):.2f}')
                    if isinstance(sm, Herds):
                        msg.append(f'grazers alarmed {sum(1 for g in sm.g if g.fear > 0.7)}/{len(sm.g)} held {sum(1 for g in sm.g if g.held > 0.3)} dead {sum(1 for g in sm.g if g.hp <= 0)} herd0 ' + ' '.join(f'({g.x:.0f},{g.y:.0f})' for g in sm.g[:3]))
                    if isinstance(sm, Shoals):
                        msg.append(f'fish scared {sum(1 for f in sm.fish if f.fear > 0.3)}/{len(sm.fish)} eaten {sum(1 for f in sm.fish if f.hp <= 0)}')
                print(' | '.join(msg))
            continue
        base = Image.open(png).convert('RGB')
        for sub in range(2):
            a = sub / 2
            sl = [(lerp(p[0], q[0], a), lerp(p[1], q[1], a)) for p, q in zip(sold, nxt)] if len(nxt) == len(sold) else sold
            for sm in sims:
                sm.step(dt, sl, firing, t)
            t += dt
            lay = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
            shl = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
            dl, ds = ImageDraw.Draw(lay), ImageDraw.Draw(shl)
            for sm in sims:
                sm.draw(dl, ds, cam, occl)
            lay = lay.resize((cam['sw'], cam['sh']), Image.LANCZOS)
            shl = shl.resize((cam['sw'], cam['sh']), Image.LANCZOS).filter(ImageFilter.GaussianBlur(1.2))
            # fish sit under the water's surface: the frame's own surface
            # light goes back over them a little (done by alpha above)
            img = base.copy().convert('RGBA')
            img = Image.alpha_composite(img, shl)
            img = Image.alpha_composite(img, lay)
            for (x0, y0, x1, y1) in HUD:
                img.paste(base.crop((x0, y0, x1, y1)), (x0, y0))
            img.convert('RGB').save(f'{out}/f{fi:05d}.png')
            fi += 1
    print(out, fi, 'frames')


if __name__ == '__main__':
    main()
