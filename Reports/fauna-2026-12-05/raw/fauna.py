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
from PIL import Image, ImageDraw, ImageFilter, ImageChops
from scipy import ndimage
sys.path.insert(0, os.path.dirname(__file__))
from world import load_world
from tracers import tracer_cores
from leafmask import leaf_mask

# Brown-grey small birds; no pale edge (pale wings read as moths, review 12-05)
BIRD_WING = (72, 61, 49, 255)
BIRD_TIP = (30, 26, 22, 255)
BIRD_EDGE = (88, 76, 62, 255)
BIRD_BACK = (48, 40, 32, 255)
BIRD_HEAD = (40, 34, 28, 255)
SS = 3  # supersampling for the animals' layer
# Where shadows fall on screen: away from the game's light, `LIGHT` in
# view.wgsl (-0.42, -0.58, 0.70), so down and to the right, as the trees'
# own shadows in the frames fall. Round 1 and 2a had them down-left, 69
# degrees off (the adversarial review, 12-05).
# where the page's crop of the film is, as fractions of the view, less a
# margin: calm flights land and ground flocks feed inside it (staging, like
# HERD_AT)
CALM_BOX = tuple(float(v) for v in os.environ.get('CALM_BOX', '0.33,0.30,0.88,0.84').split(','))
# first calm flight of each roost: CALM_FIRST[0] + CALM_FIRST[1] * random
# seconds (staging, like CALM_BOX: the Endless film's one roost in view is
# frightened at 12.8 s, so its calm flight is set earlier there)
CALM_FIRST = tuple(float(v) for v in os.environ.get('CALM_FIRST', '5,22').split(','))
SUN = np.array([0.42, 0.58])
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
        # The game's own current (look::river_flow, ported in flow.py), in
        # cells a second: what the view slides its surface along. Round 1's
        # fish used `flow` above, which ran against the game's current on
        # 92% of the valley film's moving water (Scott 12-05 04:00Z).
        from flow import river_flow
        self.cur = river_flow(self.wet)
        self.plant = W['plant']
        self.plant_s = ndimage.gaussian_filter(W['plant'], 3)
        self.trees = W['trees']
        # crowns as a cell mask, and the distance out of them (one lookup
        # instead of a scan of every tree per call)
        h, w = W['h'], W['w']
        yy, xx = np.mgrid[0:h, 0:w]
        crown = np.zeros((h, w), bool)
        for t in self.trees:
            if t['burn'] >= 200:
                continue
            r = t['r'] * 1.05
            x0, x1 = int(max(0, t['x'] - r - 1)), int(min(w, t['x'] + r + 2))
            y0, y1 = int(max(0, t['y'] - r - 1)), int(min(h, t['y'] + r + 2))
            crown[y0:y1, x0:x1] |= (xx[y0:y1, x0:x1] + .5 - t['x']) ** 2 + (yy[y0:y1, x0:x1] + .5 - t['y']) ** 2 < r * r
        self.crown = crown
        self.d_crown = ndimage.distance_transform_edt(~crown)
        self.d_incrown = ndimage.distance_transform_edt(crown)
        # How far inside the visible leaves, in cells (negative outside):
        # the third review laid the r*1.05 mask on a frame and found it about
        # a cell wider than the leaves the game draws, so a grazer faded out
        # while still in the open. 0.92 r is where the drawn lobes end.
        depth = np.full((h, w), -50.0, np.float32)
        for t in self.trees:
            if t['burn'] >= 200:
                continue
            rv = t['r'] * 0.92
            x0, x1 = int(max(0, t['x'] - rv - 3)), int(min(w, t['x'] + rv + 4))
            y0, y1 = int(max(0, t['y'] - rv - 3)), int(min(h, t['y'] + rv + 4))
            dd = rv - np.hypot(xx[y0:y1, x0:x1] + .5 - t['x'], yy[y0:y1, x0:x1] + .5 - t['y'])
            depth[y0:y1, x0:x1] = np.maximum(depth[y0:y1, x0:x1], dd)
        self.crown_depth = depth
        # gunfire seen on the frame (tracer cores), decaying: map cells, and
        # the distance to it (set_fire)
        self.fire = np.zeros((h, w), np.float32)
        self.fire_d = np.full((h, w), 1e3, np.float32)
        self.dense_idx = None
        self.crys = np.zeros((h, w), bool)
        self.d_crys = np.full((h, w), 1e3, np.float32)
        self.walk = None
        self.walk_s = None

    def set_crystals(self, png, cam):
        # crystals are not in the dump: the bright cyan of the first frame
        # (the HUD's bands left out), mapped back to map cells
        a = np.asarray(Image.open(png).convert('RGB')).astype(np.int16)
        m = (a[..., 0] < 100) & (a[..., 1] > 150) & (a[..., 2] > 185)
        for (x0, y0, x1, y1) in HUD:
            m[y0:y1, x0:x1] = False
        ys, xs = np.nonzero(m)
        cx = (cam['x'] + (xs + .5) / cam['zoom']).astype(int)
        cy = (cam['y'] + (ys + .5) / cam['zoom']).astype(int)
        ok = (cx >= 0) & (cx < self.W['w']) & (cy >= 0) & (cy < self.W['h'])
        self.crys[cy[ok], cx[ok]] = True
        self.d_crys = ndimage.distance_transform_edt(~self.crys) if self.crys.any() else self.d_crys

    def set_walk(self, walk):
        self.walk = walk.astype(np.float32)
        # Walker density felt over a few cells.
        self.walk_s = ndimage.uniform_filter(self.walk, 9)
        self.dense_idx = None  # nearest dense slime, made when asked
        self.clusters = None  # slime pieces, made when asked
        self.raw_idx = None  # nearest slime cell of any size, made when asked
        self.slime_d = ndimage.distance_transform_edt(self.walk_s < 0.3).astype(np.float32)
        # to the nearest slime cell however small the piece (the fourth
        # check: the herd ran over droplets shot off the slime, which the
        # 9x9 mean above does not see)
        self.slime_raw_d = ndimage.distance_transform_edt(self.walk <= 0).astype(np.float32)

    def nearest_dense(self, x, y):
        # the dense slime cell nearest (x, y) and how far: what a soldier
        # standing there shoots at
        if self.dense_idx is None:
            dense = self.walk_s > 0.6  # the dump's walk is 0/1 a cell: most of a 9x9 box
            if not dense.any():
                self.dense_idx = False
            else:
                d, ind = ndimage.distance_transform_edt(~dense, return_indices=True)
                self.dense_idx = (d, ind)
        if self.dense_idx is False:
            return None
        d, ind = self.dense_idx
        h, w = d.shape
        xi = int(min(max(x, 0), w - 1)); yi = int(min(max(y, 0), h - 1))
        return float(d[yi, xi]), (float(ind[1][yi, xi]) + .5, float(ind[0][yi, xi]) + .5)

    def nearest_raw(self, x, y):
        # the nearest slime cell however small the piece: auto-aim fires at
        # the nearest walker, a droplet too
        if self.raw_idx is None:
            if not (self.walk > 0).any():
                self.raw_idx = False
            else:
                self.raw_idx = ndimage.distance_transform_edt(self.walk <= 0, return_distances=False, return_indices=True)
        if self.raw_idx is False:
            return None
        h, w = self.walk.shape
        xi = int(min(max(x, 0), w - 1)); yi = int(min(max(y, 0), h - 1))
        tx, ty = float(self.raw_idx[1][yi, xi]) + .5, float(self.raw_idx[0][yi, xi]) + .5
        return math.hypot(tx - x, ty - y), (tx, ty)

    def slime_pieces(self):
        # the slime's pieces (a few cells and up), each as a sample of its
        # cells: a squad shoots at every piece in reach, not only the nearest
        if self.clusters is None:
            lab, n = ndimage.label(self.walk_s > 0.3)
            self.clusters = []
            if n:
                sizes = ndimage.sum(np.ones_like(lab), lab, np.arange(1, n + 1))
                ys, xs = np.nonzero(lab)
                ls = lab[ys, xs]
                for i in range(1, n + 1):
                    if sizes[i - 1] < 6:
                        continue
                    sel = np.nonzero(ls == i)[0]
                    if len(sel) > 300:
                        sel = sel[::len(sel) // 300 + 1]
                    self.clusters.append(np.stack([xs[sel] + .5, ys[sel] + .5], 1))
        return self.clusters

    def set_fire(self, core, cam, dt, soldiers=()):
        # The frame's tracer cores (bright pixels), as map cells, fading over
        # about half a second: grazers keep off where bolts are flying, not
        # off a guessed line (the third review: the squad-to-slime-centroid
        # lane ran 37 degrees off the bolts, and the herd stood in them)
        self.fire *= math.exp(-dt / 0.5)
        ys, xs = np.nonzero(core)
        h, w = self.fire.shape
        if len(xs):
            cx = (cam['x'] + (xs + .5) / cam['zoom']).astype(int)
            cy = (cam['y'] + (ys + .5) / cam['zoom']).astype(int)
            ok = (cx >= 0) & (cx < w) & (cy >= 0) & (cy < h)
            self.fire[cy[ok], cx[ok]] = 1.0
            # and the path ahead of each bolt, 25 cells on from its head
            # (the end away from the squad): the fourth check's film had a
            # bolt aimed at a droplet south of the herd fly through it
            lab, n = ndimage.label(core)
            for i, o in enumerate(ndimage.find_objects(lab)):
                yy, xx = np.nonzero(lab[o] == i + 1)
                if len(xx) < 4:
                    continue
                px_ = cam['x'] + (xx + o[1].start + .5) / cam['zoom']
                py_ = cam['y'] + (yy + o[0].start + .5) / cam['zoom']
                mx, my = px_.mean(), py_.mean()
                cov = np.cov(np.stack([px_ - mx, py_ - my]))
                ev, evec = np.linalg.eigh(cov)
                ax_, ay_ = evec[0, 1], evec[1, 1]
                u = (px_ - mx) * ax_ + (py_ - my) * ay_
                e1 = (mx + ax_ * u.min(), my + ay_ * u.min()); e2 = (mx + ax_ * u.max(), my + ay_ * u.max())
                if soldiers:
                    d1 = min(math.hypot(e1[0] - qx, e1[1] - qy) for qx, qy in soldiers)
                    d2 = min(math.hypot(e2[0] - qx, e2[1] - qy) for qx, qy in soldiers)
                    head, tail = (e2, e1) if d2 > d1 else (e1, e2)
                else:
                    continue
                dx_, dy_ = head[0] - tail[0], head[1] - tail[1]
                dn = math.hypot(dx_, dy_) + 1e-6
                for k in range(0, 26):
                    qx_, qy_ = int(head[0] + dx_ / dn * k), int(head[1] + dy_ / dn * k)
                    if 0 <= qx_ < w and 0 <= qy_ < h:
                        self.fire[qy_, qx_] = max(self.fire[qy_, qx_], 0.8)
        if (self.fire > 0.2).any():
            self.fire_d = ndimage.distance_transform_edt(self.fire <= 0.2).astype(np.float32)
        else:
            self.fire_d = np.full(self.fire.shape, 1e3, np.float32)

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
        s.flock = 0
        s.kind = 'tree'
        s.go_at = None
        s.fdir = None
        s.away = (0.0, 0.0)
        s.rate = 2 * math.pi * (5.0 + 2.0 * rng.random())  # 5-7 wingbeats a second
        s.gh = rng.random() * 6.28  # its heading on the ground
        s.turn_t = rng.random() * 2
        s.beats = 0.0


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
            # not a roost already frightened on the film's first frame (it
            # would lift before anything has happened)
            start = F.focus.get('start', []) if getattr(F, 'focus', None) else []
            if any(math.hypot(t['x'] - qx, t['y'] - qy) < 24 for (qx, qy) in start) or s.threat(t['x'], t['y'], [], False)[0] > 0.4:
                continue
            if F.at(getattr(F, 'slime_early_d', F.slime_raw_d), t['x'], t['y']) < 7 or (getattr(F, 'early_bad', None) is not None and F.at(F.early_bad, t['x'], t['y'])):
                continue  # slime there in the first 2 s (fourth check: it flushed a roost 0.6 s in)
            used.append(t)
            n = rng.integers(6, 12)
            for _ in range(n):
                a = rng.random() * 6.28; r = rng.random() * t['r'] * 0.8
                bd = Bird(t['x'] + r * math.cos(a), t['y'] + r * math.sin(a), t, rng)
                bd.flock = len(used); bd.kind = 'tree'
                s.birds.append(bd)
        s.roost_trees = [t for t in F.trees if t['r'] > 3.5 and t['burn'] == 0]
        # a flock or two foraging on open ground (grass, away from slime)
        sub = F.plant_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        grass = sub > 0.25
        ok = (F.d_out[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 3) & (F.d_rock[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 3)
        sl = F.walk_s[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)]
        ok &= ndimage.distance_transform_edt(sl < 0.05) > 22
        ok &= F.d_crys[int(max(0, y0)):int(y1), int(max(0, x0)):int(x1)] > 8  # not at a crystal's edge (review 2)
        # well away from where the squad starts (the fourth check: a flock
        # 16 cells from a soldier went up at the first frame)
        Y0_, X0_ = int(max(0, y0)), int(max(0, x0))
        yy_, xx_ = np.mgrid[Y0_:int(y1), X0_:int(x1)]
        for (qx, qy) in (F.focus.get('start', []) if getattr(F, 'focus', None) else []):
            ok &= (xx_ - qx) ** 2 + (yy_ - qy) ** 2 > 32 ** 2
        # and, where there is room, off the squad's path and on ground light
        # enough to see a dark bird against (one on dark soil had 4 luma of
        # contrast); relaxed in steps where there is not
        path = np.full(ok.shape, 1e9, np.float32)
        for (qx, qy) in (F.focus.get('squad', []) if getattr(F, 'focus', None) else []):
            path = np.minimum(path, (xx_ - qx) ** 2 + (yy_ - qy) ** 2)
        lum = F.ground_luma[Y0_:int(y1), X0_:int(x1)] if getattr(F, 'ground_luma', None) is not None else np.full(ok.shape, 99.0)
        bx0, by0, bx1, by1 = CALM_BOX
        box = np.zeros(ok.shape, bool)
        box[int((y1 - y0) * by0):int((y1 - y0) * by1), int((x1 - x0) * bx0):int((x1 - x0) * bx1)] = True
        for gr, pr, lm in ((1, 22, 58), (1, 22, 52), (0, 22, 55), (0, 16, 52), (1, 0, 0), (0, 0, 0)):
            cand_ = ok & box & (path > pr * pr) & (lum > lm) & (grass if gr else True)
            if cand_.sum() > 50:
                ok = cand_
                break
        else:
            ok &= grass
        ok[int((y1 - y0) * 0.82):, :] = False  # not under the bar
        # in the middle of the view where there is room (third check: A's
        # ground flocks sat above the page's crop)
        ys, xs = np.nonzero(ok)
        gcent = []
        for k in range(ground if len(xs) else 0):
            for _ in range(30):  # a flock's own patch, 18 cells from another's (fourth check: two flocks on one spot)
                i = rng.integers(len(xs))
                cx, cy = xs[i] + max(0, x0), ys[i] + max(0, y0)
                if all(math.hypot(cx - u, cy - v) > 18 for u, v in gcent):
                    break
            else:
                continue
            if any(occl_trees(F, cx + dx, cy + dy) for dx, dy in ((0, 0), (4, 0), (-4, 0), (0, 4), (0, -4))):
                continue
            gcent.append((cx, cy))
            fake = dict(x=cx, y=cy, r=5.0)
            placed = []
            for _ in range(rng.integers(8, 14)):
                for _ in range(20):  # spaced, never two on one spot
                    a = rng.random() * 6.28; r = rng.random() * 5
                    bx_, by_ = cx + r * math.cos(a), cy + r * math.sin(a)
                    if all(math.hypot(bx_ - u, by_ - v) > 1.6 for u, v in placed):
                        break
                placed.append((bx_, by_))
                bd = Bird(bx_, by_, fake, rng)
                bd.flock = 100 + k; bd.kind = 'ground'
                s.birds.append(bd)
        s.view = view
        # now and then, not all the time (fourth check: birds in the air on
        # the page in 82% of the frames before the fight)
        s.calm_t = {fl: CALM_FIRST[0] + CALM_FIRST[1] * rng.random() for fl in set(b.flock for b in s.birds) if fl < 100}
        s.used = {}  # crowns landed in, so flocks spread over them

    def threat(s, x, y, soldiers, shots, alt=0.0, ground=False):
        # what is on the ground matters less the higher a bird flies
        low = (1 - alt) ** 2
        f = 0.0; sx = sy = 0.0
        n, (cx, cy) = s.F.slime_near(x, y, 14)
        if n > 90:
            w = min(n / 200.0, 3.0) * low
            f += w; sx += (x - cx) * w; sy += (y - cy) * w
        # slime a few cells off, however little of it: the second review
        # watched a flock peck on for 2 s with blobs landing among it, as
        # the rule above counts only a mass in a 29-cell box
        # (third check: blobs within two cells still took 0.9 s to flush a
        # flock; now 9x9 cells and half the count)
        # A bird up in a crown minds a thin scatter of walkers below less
        # than one feeding on the ground (fourth check: a roost in thin slime
        # went up 0.6 s into the film)
        k2 = 6.0 if ground else 12.0
        n2, (c2x, c2y) = s.F.slime_near(x, y, 4)
        if n2 > k2:
            w = min(n2 / k2, 3.0) * low
            f += w; sx += (x - c2x) * w; sy += (y - c2y) * w
        for (qx, qy) in soldiers:
            d = math.hypot(qx - x, qy - y)
            if d < 18:
                w = (1.6 * (1 - d / 18) + 0.4) * low
                f += w; sx += (x - qx) / max(d, 1) * 10 * w; sy += (y - qy) / max(d, 1) * 10 * w
        if shots:
            # gunfire: away from the nearest shooter (round 2a gave it no
            # direction, so the first bird up often flew into the fight)
            # A rifle volley flushes a perched bird well beyond a soldier's
            # reach: within 45 cells (about nine soldiers' lengths), fading
            # out by 60 (2a's 40-cell fade flushed nothing past 25, so birds
            # sat through a firefight)
            near = [(math.hypot(qx - x, qy - y), qx, qy) for (qx, qy) in soldiers]
            near = [v for v in near if v[0] < 60]
            if near:
                d, qx, qy = min(near)
                w = 1.0 + 0.6 * (1 - d / 45) if d < 45 else (60 - d) / 15
                f += w; sx += (x - qx) / max(d, 1) * 10 * w; sy += (y - qy) / max(d, 1) * 10 * w
        return f, (sx, sy)

    def step(s, dt, soldiers, shots, t):
        # Round 2 (Scott 12-05 04:00Z, the birds should behave more
        # realistically). Round 1 tethered a flushed flock to where it rose
        # and wheeled it there, so flocks circled back over the fight; any
        # flock passing over a roost flushed it too, so something was always
        # in the air. Now: a roost flushes when its own fear crosses, its
        # birds follow the first up within a fraction of a second (the alarm
        # call reaches only its own flock), the flock bursts away from the
        # fright, climbs, and flies on fast and fairly straight, turning no
        # faster than a bird banks, then drops into a quiet crown well away
        # and ahead of it, or leaves the view. Small birds flap in bursts and
        # glide between them.
        B = s.birds
        rng = s.rng
        for b in B:
            if b.state == 'gone':
                continue
            f, away = s.threat(b.x, b.y, soldiers, shots, b.alt if b.state in ('fly', 'land') else 0.0, b.kind == 'ground' and b.state in ('perch', 'hop'))
            b.fear = max(b.fear * math.exp(-dt / 2.5), f)
            b.away = away
        # take-off: own fear, or the call of its flock's first bird up
        for b in B:
            if b.state in ('perch', 'hop'):
                if b.fear > 1.0 and getattr(b, 'go_at', None) is None:
                    b.go_at = t
                if getattr(b, 'go_at', None) is not None and t >= b.go_at:
                    s.take_off(b, t, soldiers)
                    for o in B:
                        if o is not b and o.flock == b.flock and o.state in ('perch', 'hop') and getattr(o, 'go_at', None) is None and math.hypot(o.x - b.x, o.y - b.y) < 16:
                            o.go_at = t + 0.04 + rng.random() * 0.21  # a flock lifts within a quarter second
                            o.fdir = b.fdir
        # Calm flights (review 2: nothing flew until a fright, and no landing
        # was ever on screen). Birds do not sit in one tree for long: now and
        # then two to five of a quiet roost move to another crown 20-60 cells
        # off, in view, away from soldiers and slime, a few at a time.
        x0, y0, x1, y1 = s.view
        for fl in list(s.calm_t):
            s.calm_t[fl] -= dt
            if s.calm_t[fl] > 0:
                continue
            s.calm_t[fl] = 20 + 15 * rng.random()
            mem = [b for b in B if b.flock == fl and b.state in ('perch', 'hop') and b.fear < 0.3 and getattr(b, 'go_calm', None) is None]
            if len(mem) < 3:
                continue
            hx = sum(b.x for b in mem) / len(mem); hy = sum(b.y for b in mem) / len(mem)
            cands = []
            for t0 in s.roost_trees:
                d = math.hypot(t0['x'] - hx, t0['y'] - hy)
                # in the middle of the view, so the film shows the landing
                # (staged like the rest of the placement)
                W_, H_ = x1 - x0, y1 - y0
                # (third check: R's landings were just off the page's crop,
                # A's all went to one crown at the bottom; the box is the
                # page's crop less a margin, CALM_BOX)
                bx0, by0, bx1, by1 = CALM_BOX
                if not (15 < d < 70 and x0 + bx0 * W_ < t0['x'] < x0 + bx1 * W_ and y0 + by0 * H_ < t0['y'] < y0 + by1 * H_):
                    continue
                # clear of the squad now and of where it will walk (the
                # fourth check: calm flights turned into fright flights when
                # the squad came within 35 cells of the crown)
                if any(math.hypot(qx - t0['x'], qy - t0['y']) < 45 for (qx, qy) in soldiers):
                    continue
                kn = (t - 3.0) * 15  # the film frame now (15 a game second)
                if any(kn <= kq <= kn + 75 and math.hypot(qx - t0['x'], qy - t0['y']) < 30 for (kq, qx, qy) in (s.F.focus.get('squad_k', []) if getattr(s.F, 'focus', None) else [])):
                    continue
                # no slime under the crown (the dump's walk is 0/1 a cell,
                # so 25 cells in a 45-cell box ruled out every crown in
                # these films)
                if s.F.slime_near(t0['x'], t0['y'], 10)[0] > 10:
                    continue
                cands.append(t0)
            if not cands:
                continue
            # a crown not landed in yet before one that has (fourth check:
            # 9 of 10 calm landings in A went to one crown)
            t0 = min(cands, key=lambda c: s.used.get(id(c), 0) + rng.random())
            s.used[id(t0)] = s.used.get(id(t0), 0) + 1
            k = int(rng.integers(2, min(4, len(mem)) + 1))
            for j, i in enumerate(rng.choice(len(mem), k, replace=False)):
                mem[i].go_calm = (t + 0.25 * j + 0.3 * rng.random(), t0)
        for b in B:
            gc = getattr(b, 'go_calm', None)
            if gc is not None and t >= gc[0]:
                b.go_calm = None
                if b.state in ('perch', 'hop') and b.fear < 0.6:
                    s.calm_flight(b, gc[1], t)
        for b in B:
            if b.state in ('perch', 'hop'):
                # Review 12-05: a bird that hopped kept its hop height and was
                # drawn on top of the crown; on the ground the head pointed
                # along a falling timer, so foragers spun. Now: down to the
                # twig or the ground, a ground bird faces where it hops and
                # turns a little now and then, pecking in bouts.
                b.phase += dt * (2 * math.pi * 2.5 if b.kind == 'ground' else 2.0)
                b.turn_t -= dt
                if b.state == 'perch':
                    b.hop -= dt
                    if b.kind == 'ground' and b.turn_t <= 0:
                        b.gh += (rng.random() - 0.5) * 1.05  # up to 30 degrees
                        b.turn_t = 1 + 2 * rng.random()
                    if b.hop < 0:
                        t0 = b.roost
                        for _ in range(8):
                            if b.kind == 'ground':
                                # a short hop on, roughly the way it faces,
                                # back toward the flock when it strays
                                a = b.gh + (rng.random() - 0.5) * 1.6; r = 0.8 + 1.7 * rng.random()
                                tx, ty = b.x + r * math.cos(a), b.y + r * math.sin(a)
                                if math.hypot(tx - t0['x'], ty - t0['y']) > 6:
                                    a = math.atan2(t0['y'] - b.y, t0['x'] - b.x) + (rng.random() - 0.5) * 0.8
                                    tx, ty = b.x + r * math.cos(a), b.y + r * math.sin(a)
                            else:
                                a = rng.random() * 6.28; r = rng.random() * t0['r'] * 0.8
                                tx, ty = t0['x'] + r * math.cos(a), t0['y'] + r * math.sin(a)
                            if all(math.hypot(o.x - tx, o.y - ty) > 1.6 and (o.state != 'hop' or math.hypot(o.tx - tx, o.ty - ty) > 1.6) for o in B if o is not b and o.flock == b.flock and o.state in ('perch', 'hop')) \
                                    and s.F.at(s.F.d_crys, tx, ty) > 3:
                                break
                        else:
                            tx, ty = b.x, b.y  # no free spot: it stays (fourth check: birds stacked)
                        b.tx, b.ty = tx, ty
                        b.state = 'hop'
                        b.hop = (1.0 + rng.random() * 3.5) if b.kind == 'ground' else (3 + rng.random() * 9)
                        if b.kind == 'ground' and math.hypot(tx - b.x, ty - b.y) > 0.1:
                            b.gh = math.atan2(ty - b.y, tx - b.x)
                if b.state == 'hop':
                    dx, dy = b.tx - b.x, b.ty - b.y
                    d = math.hypot(dx, dy)
                    if d < 0.3:
                        b.state = 'perch'
                    else:
                        sp = min(5.0, d / dt)
                        b.x += dx / d * sp * dt; b.y += dy / d * sp * dt
                b.alt = lerp(b.alt, 0.0, 1 - math.exp(-dt * 6))
                # the body turns to its new heading in a third of a second,
                # never in one frame (review 2: 11 instant about-faces)
                gd = getattr(b, 'ghd', b.gh)
                dh = (b.gh - gd + math.pi) % (2 * math.pi) - math.pi
                b.ghd = gd + max(-10 * dt, min(10 * dt, dh))
            if b.state in ('fly', 'land'):
                s.fly(b, B, dt, soldiers, t)

    def calm_flight(s, b, t0, t):
        rng = s.rng
        others = [(o.tx, o.ty) if o.state == 'land' else (o.x, o.y) for o in s.birds if o is not b and o.roost is t0 and o.state in ('land', 'perch', 'hop')]
        for _ in range(12):  # its own twig
            a = rng.random() * 6.28; r = rng.random() * t0['r'] * 0.75
            b.tx, b.ty = t0['x'] + r * math.cos(a), t0['y'] + r * math.sin(a)
            if all(math.hypot(b.tx - u, b.ty - v) > 1.6 for u, v in others):
                break
        h = math.atan2(b.ty - b.y, b.tx - b.x)
        b.vx, b.vy = 8 * math.cos(h), 8 * math.sin(h)
        b.state = 'land'; b.roost = t0; b.kind = 'tree'
        b.up_t = t; b.home = (b.x, b.y); b.calm = 0.0
        b.cruise = 24 + 6 * rng.random()
        b.bound = rng.random() * 0.5
        b.go_at = None; b.fdir = None

    def take_off(s, b, t, soldiers):
        rng = s.rng
        if getattr(b, 'fdir', None) is None:
            ax, ay = b.away
            n = math.hypot(ax, ay)
            a0 = math.atan2(ay, ax) if n > 1e-6 else rng.random() * 6.28
            # the line out: the heading nearest "away" whose first 40 cells
            # keep 15 cells from every soldier
            best = None
            for k in range(24):
                da = (k // 2 + 1) * 0.13 * (1 if k % 2 else -1) if k else 0.0
                a = a0 + da
                ok = all(math.hypot(b.x + math.cos(a) * r - qx, b.y + math.sin(a) * r - qy) > 15 for r in range(5, 41, 5) for (qx, qy) in soldiers)
                if ok:
                    best = a
                    break
            if best is None:
                best = a0
            b.fdir = (math.cos(best), math.sin(best))
        fx, fy = b.fdir
        ang = math.atan2(fy, fx) + (rng.random() - 0.5) * 0.7
        sp = 18 + 5 * rng.random()
        b.vx, b.vy = sp * math.cos(ang), sp * math.sin(ang)
        b.state = 'fly'
        b.up_t = t
        b.home = (b.x, b.y)
        b.calm = 0.0
        b.cruise = 40 + 8 * rng.random()  # soldiers walk about 20 cells a second
        b.bound = rng.random() * 0.5
        b.go_at = None
        b.roost = None

    def fly(s, b, B, dt, soldiers, t):
        rng = s.rng
        ax = ay = 0.0
        # flock with its own flock only
        cx = cy = vx = vy = 0.0; sepx = sepy = 0.0; k = 0
        for o in B:
            if o is b or o.flock != b.flock or o.state not in ('fly', 'land'):
                continue
            dx, dy = o.x - b.x, o.y - b.y
            d = math.hypot(dx, dy)
            if d < 16:
                k += 1; cx += o.x; cy += o.y; vx += o.vx; vy += o.vy
                if d < 3.6:
                    sepx -= dx / max(d, .2) * (3.6 - d); sepy -= dy / max(d, .2) * (3.6 - d)
        if k:
            ax += (cx / k - b.x) * 0.6 + (vx / k - b.vx) * 2.0
            ay += (cy / k - b.y) * 0.6 + (vy / k - b.vy) * 2.0
        if b.state == 'land' and math.hypot(b.tx - b.x, b.ty - b.y) < 12:
            ax = ay = 0.0  # the last few cells in: each to its own twig
        else:
            ax += sepx * 14; ay += sepy * 14
        b.calm = b.calm + dt if b.fear < 0.6 else 0.0
        if b.state == 'fly':
            # on along the flight's line, which drifts slowly
            fx, fy = b.fdir
            drift = 0.25 * math.sin(t * 0.5 + b.flock * 1.7) * dt
            fx, fy = fx * math.cos(drift) - fy * math.sin(drift), fx * math.sin(drift) + fy * math.cos(drift)
            # a fresh fright bends the line away from it
            if b.fear > 1.0:
                gx, gy = b.away
                gn = math.hypot(gx, gy)
                if gn > 1e-6:
                    cur = math.atan2(fy, fx)
                    dh = (math.atan2(gy, gx) - cur + math.pi) % (2 * math.pi) - math.pi
                    if abs(dh) > 0.4:  # only a fright off its line bends it
                        cur += math.copysign(min(abs(dh), 0.35 * dt), dh)
                        fx, fy = math.cos(cur), math.sin(cur)
            n = math.hypot(fx, fy) + 1e-9
            b.fdir = (fx / n, fy / n)
            climb = min(1.0, (t - b.up_t) / 1.2)
            want = b.cruise * (0.6 + 0.4 * climb)
            ax += (b.fdir[0] * want - b.vx) * 1.6; ay += (b.fdir[1] * want - b.vy) * 1.6
            # once calm and well away, the first to choose drops into a quiet
            # crown ahead and its flock follows
            if t - b.up_t > 2.0 and b.calm > 0.8:
                hx, hy = b.home
                best, bs = None, 1e9
                lo, hi = (50, 200) if b.kind == "tree" else (20, 110)
                for t0 in s.roost_trees:
                    dh = math.hypot(t0['x'] - hx, t0['y'] - hy)
                    dx, dy = t0['x'] - b.x, t0['y'] - b.y
                    d = math.hypot(dx, dy)
                    if not (lo < dh < hi and 12 < d < 90):
                        continue
                    if (dx * b.vx + dy * b.vy) / (d * (math.hypot(b.vx, b.vy) + 1e-6)) < 0.5:
                        continue  # ahead of it, no U-turns
                    # a bird does not settle where it can see soldiers or slime
                    if any(math.hypot(qx - t0['x'], qy - t0['y']) < 45 for (qx, qy) in soldiers):
                        continue
                    n_s, _ = s.F.slime_near(t0['x'], t0['y'], 22)
                    if n_s > 25:
                        continue
                    sc = n_s + d * 0.4 + rng.random() * 10 + 25 * s.used.get(id(t0), 0)
                    if sc < bs:
                        best, bs = t0, sc
                if best is not None:
                    s.used[id(best)] = s.used.get(id(best), 0) + 1
                    taken = []
                    for o in B:
                        if o.flock == b.flock and o.state == 'fly' and math.hypot(o.x - b.x, o.y - b.y) < 20:
                            o.state = 'land'; o.roost = best
                            for _ in range(12):  # each to its own twig
                                a = rng.random() * 6.28; r = rng.random() * best['r'] * 0.75
                                tx_, ty_ = best['x'] + r * math.cos(a), best['y'] + r * math.sin(a)
                                if all(math.hypot(tx_ - u, ty_ - v) > 1.6 for u, v in taken):
                                    break
                            taken.append((tx_, ty_))
                            o.tx, o.ty = tx_, ty_
        else:
            # landing: slow down along the way in and drop into the leaves
            dx, dy = b.tx - b.x, b.ty - b.y
            d = math.hypot(dx, dy)
            want = min(b.cruise, 2.0 + d * 1.1)
            ax += (dx / max(d, .5) * want - b.vx) * 2.2; ay += (dy / max(d, .5) * want - b.vy) * 2.2
            if d < 1.5:
                b.state = 'perch'; b.vx = b.vy = 0; b.hop = 4 + rng.random() * 8; b.fdir = None
            elif b.fear > 1.2 or (d > 4 and any(math.hypot(qx - b.tx, qy - b.ty) < 35 for (qx, qy) in soldiers)):
                # frightened again, or soldiers now by the crown it was
                # making for: it flies on
                b.state = 'fly'
                n = math.hypot(b.vx, b.vy) + 1e-6
                b.fdir = (b.vx / n, b.vy / n)
                b.up_t = t - 1.0
        # integrate, banking no faster than a bird turns
        h0 = math.atan2(b.vy, b.vx)
        sp0 = math.hypot(b.vx, b.vy)
        nvx, nvy = b.vx + ax * dt, b.vy + ay * dt
        sp = math.hypot(nvx, nvy)
        h1 = math.atan2(nvy, nvx)
        dh = (h1 - h0 + math.pi) % (2 * math.pi) - math.pi
        lim = (3.2 if b.state == 'fly' else 5.0) * dt
        close = b.state == 'land' and math.hypot(b.tx - b.x, b.ty - b.y) < 8
        if sp0 > 3 and abs(dh) > lim and not close:
            h1 = h0 + math.copysign(lim, dh)
        top = 56 if b.state == 'fly' else b.cruise
        sp = min(sp, top)
        if b.state == 'fly':
            sp = max(sp, 14.0)
        b.vx, b.vy = sp * math.cos(h1), sp * math.sin(h1)
        b.x += b.vx * dt; b.y += b.vy * dt
        want_alt = 1.0 if b.state == 'fly' else min(1.0, math.hypot(b.tx - b.x, b.ty - b.y) / 16)
        b.alt = lerp(b.alt, want_alt, 1 - math.exp(-dt * 2.5))
        # flap in bursts, glide between (always flapping while climbing or
        # dropping in)
        # bounding flight: 3-5 wingbeats, then 0.3-0.6 s with the wings
        # folded; flapping all the way while climbing and dropping in
        b.bound -= dt
        if b.bound <= 0:
            if getattr(b, 'glide_to', 0.0) > 0.5:
                b.glide_to = 0.0; b.bound = (3 + rng.integers(3)) * 2 * math.pi / b.rate
            else:
                b.glide_to = 1.0; b.bound = 0.3 + 0.3 * rng.random()
        flapping = b.alt < 0.8 or b.state == 'land'
        target = 0.0 if flapping else getattr(b, 'glide_to', 0.0)
        b.glide = lerp(b.glide, target, 1 - math.exp(-dt * 25))
        b.phase += dt * b.rate * (1 - b.glide)
        # far out of view: gone
        F = s.F
        if b.state == 'fly' and not (-80 < b.x < F.W['w'] + 80 and -80 < b.y < F.W['h'] + 80):
            b.state = 'gone'

    def draw(s, lay, shad, cam, occl):
        z = cam['zoom'] * SS
        for b in s.birds:
            if b.state == 'gone':
                continue
            px, py = (b.x - cam['x']) * z, (b.y - cam['y']) * z
            if not (-60 < px < cam['sw'] * SS + 60 and -60 < py < cam['sh'] * SS + 60):
                continue
            perched = b.state in ('perch', 'hop')
            if perched and occl(b.x, b.y):
                continue  # in the leaves: unseen until it lifts
            if not perched and b.alt < 0.2 and occl(b.x, b.y):
                continue  # dropping into the leaves
            heading = math.atan2(b.vy, b.vx) if (b.vx or b.vy) else b.phase
            flap = math.sin(b.phase)
            size = 1.45 * b.size * z * (0.9 + 0.15 * b.alt)
            if perched:
                # on open ground: a small body, the head dipping in bouts of
                # pecks (2.5 a second), up and looking round between them
                bout = (b.turn_t % 1.3) < 0.8 and b.state == 'perch'
                peck = 0.13 * size * max(0.0, math.sin(b.phase)) if bout else -0.04 * size
                gd = getattr(b, 'ghd', b.gh)
                hx, hy = math.cos(gd), math.sin(gd)
                pts = ellipse_pts(px, py, hx, hy, 0.45 * size, 0.24 * size)
                shad.polygon([(x + SUN[0] * .3 * z, y + SUN[1] * .3 * z) for x, y in pts], fill=(0, 0, 0, 110))
                lay.polygon(pts, fill=BIRD_BACK)
                lay.ellipse([px + hx * (.42 * size + peck) - .14 * size, py + hy * (.42 * size + peck) - .14 * size, px + hx * (.42 * size + peck) + .14 * size, py + hy * (.42 * size + peck) + .14 * size], fill=BIRD_HEAD)
                continue
            flap = flap * (1 - b.glide) + 0.55 * b.glide
            # shadow on the ground, cast down the light: farther the higher
            off = 2.5 + 7.0 * b.alt
            sx, sy = px + SUN[0] * off * z, py + SUN[1] * off * z
            pts = bird_shape(sx, sy, heading, size, flap, b.glide)
            shad.polygon(pts, fill=(0, 0, 0, int(120 - 60 * b.alt)))
            pts = bird_shape(px, py, heading, size, flap, b.glide)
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


def bird_shape(px, py, heading, size, flap, fold=0.0):
    # Top-down: a short body, two broad wings with a curved trailing edge
    # and a fanned tail; the span breathes with the wingbeat (seen from
    # above a downstroke narrows the span and sweeps the tips back).
    hx, hy = math.cos(heading), math.sin(heading)
    nx, ny = -hy, hx
    # between bursts a small bird folds its wings to its sides (bounding
    # flight): the span shrinks to under half
    # a small bird's span is about one and a half times its length
    span = 0.8 * size * (1.0 + 0.3 * flap) * lerp(1.0, 0.4, fold)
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
    """Fish in the river's shallows. Round 2 (Scott 12-05 04:00Z: "they look
    like they are swimming upstream but are facing downstream; they are too
    visible"): each fish holds a station facing into the game's own current
    (`Fields.cur`), its body pointing the way it swims through the water, so
    a fish holding still against the current faces upstream and one darting
    downstream faces downstream. Drawn barely darker and greener than the
    water, seen mostly by its shadow on the bed and by moving; gone past the
    shallows. Fear: soldiers in the water nearby, slime entering the water;
    a fright spreads through the shoal and they dart for deeper water, where
    they fade, then hold again where they stop. Slime that closes round a
    fish eats it (walker density)."""

    def __init__(s, F, view, rng, shoals=5):
        s.F, s.rng = F, rng
        x0, y0, x1, y1 = view
        X0, Y0 = int(max(0, x0)), int(max(0, y0))
        di = F.d_in[Y0:int(y1), X0:int(x1)]
        cur = np.hypot(F.cur[0], F.cur[1])[Y0:int(y1), X0:int(x1)]
        # fish lie in the shallows of moving water, out of the strongest run
        ok = (di > 1.5) & (di < 3.0) & (cur > 0.3)
        ok[:int((y1 - y0) * 0.08), :] = False  # not under the HUD's bands
        ok[int((y1 - y0) * 0.85):, :] = False
        # not where the film's first frame already has soldiers in the water
        # (they would flee in the first second, before anything happens)
        for (qx, qy) in (F.focus.get('start', []) if getattr(F, 'focus', None) else []):
            if not F.at(F.wet, qx, qy):
                continue  # one on the bank does not frighten them
            yy_, xx_ = np.ogrid[Y0:int(y1), X0:int(x1)]
            ok &= (xx_ - qx) ** 2 + (yy_ - qy) ** 2 > 16 ** 2
        ys, xs = np.nonzero(ok)
        shoals = int(min(5, max(2, len(xs) / 500)))
        s.fish = []
        if len(xs) == 0:
            return
        near = [i for i in range(0, len(xs), 7) if 6 < focus_dist(F, xs[i] + X0, ys[i] + Y0, 'wade') < 22] if getattr(F, 'focus', None) else []
        centres = []
        for k in range(shoals):
            for _ in range(40):
                i = near[rng.integers(len(near))] if (near and k < max(1, shoals // 2)) else rng.integers(len(xs))
                cx, cy = xs[i] + X0, ys[i] + Y0
                if all(math.hypot(cx - a, cy - b) > 18 for a, b in centres):
                    break
            centres.append((cx, cy))
            for _ in range(rng.integers(3, 7)):
                f = Fish()
                for _ in range(10):
                    f.x = cx + rng.normal() * 3; f.y = cy + rng.normal() * 3
                    if F.at(F.wet, f.x, f.y) and 1.4 < F.at(F.d_in, f.x, f.y) < 3.2:
                        break
                else:
                    f.x, f.y = cx, cy
                f.sx, f.sy = f.x, f.y  # the station it holds
                f.hx, f.hy = f.x, f.y  # and the stretch of bank it keeps to
                c = (F.at(F.cur[0], f.x, f.y), F.at(F.cur[1], f.x, f.y))
                f.h = math.atan2(-c[1], -c[0]) if math.hypot(*c) > 0.1 else rng.random() * 6.28
                f.vx = f.vy = 0.0  # over the bed
                f.len = 1.9 + 0.9 * rng.random()
                f.wag = rng.random() * 6.28
                f.flash = 0.0
                f.fear = 0.0
                f.dart = 0.0
                f.dx = f.dy = 0.0
                f.hp = 1.0
                f.shoal = k
                f.surge = rng.random() * 3
                f.every = 2 + 3 * rng.random()
                f.sw_f = 0.3 + 0.3 * rng.random()  # its own slow sway
                f.sw_ph = rng.random() * 6.28
                f.rise = 0.0
                f.after = 0.0
                s.fish.append(f)

    def swim(s, x, y, deep):
        # open water this far from the bank or any stone in it
        F = s.F
        return F.at(F.wet, x, y) and not F.at(F.rock, x, y) and F.at(F.d_in, x, y) >= deep

    def step(s, dt, soldiers, shots, t):
        F = s.F
        rng = s.rng
        # soldiers in the water; one splashing along scares more than one
        # standing still
        prev = getattr(s, 'prev', None)
        wading = []
        for i, (qx, qy) in enumerate(soldiers):
            if F.at(F.wet, qx, qy):
                mv = math.hypot(qx - prev[i][0], qy - prev[i][1]) / dt if prev and i < len(prev) else 0.0
                wading.append((qx, qy, 1.0 if mv > 2.0 else 0.45))
        s.prev = list(soldiers)
        for f in s.fish:
            if f.hp <= 0:
                continue
            fear = 0.0; tx = ty = 0.0
            for (qx, qy, k) in wading:
                d = math.hypot(qx - f.x, qy - f.y)
                if d < 18:
                    w = (18 - d) / 18 * 3.0 * k
                    fear += w; tx += (f.x - qx) / max(d, .5) * w; ty += (f.y - qy) / max(d, .5) * w
            n, (sx, sy) = F.slime_near(f.x, f.y, 6)
            if n > 4 and F.at(F.wet, sx, sy):
                w = min(n / 30, 2)
                fear += w; tx += (f.x - sx) * w * .3; ty += (f.y - sy) * w * .3
            f.fear = max(f.fear * math.exp(-dt / 1.2), fear)
            if f.fear > 0.6 and f.dart <= 0 and math.hypot(tx, ty) > 1e-6:
                # bolt: away from the fright, on a line with 8 cells of open
                # water ahead, ending deeper if it can (review 12-05: round
                # 2a's bolt ran into the mid-river boulder and slid back)
                a0 = math.atan2(ty, tx)
                best, bs = None, -1e9
                for k in range(13):
                    a = a0 + (k - 6) * (math.pi / 3) / 6
                    ca, sa = math.cos(a), math.sin(a)
                    if not all(s.swim(f.x + ca * r, f.y + sa * r, 1.2) for r in (1, 2, 3, 4, 5, 6, 7, 8)):
                        continue
                    sc = math.cos(a - a0) + 0.12 * min(F.at(F.d_in, f.x + ca * 8, f.y + sa * 8), 7)
                    if sc > bs:
                        best, bs = a, sc
                if best is None:
                    continue
                f.dx, f.dy = math.cos(best), math.sin(best)
                f.dart = 0.5 + 0.5 * rng.random()
                if rng.random() < 0.6:
                    f.flash = 1.0  # the flank turns to the sky as it bolts
                # the shoal goes with it
                for o in s.fish:
                    if o is not f and o.hp > 0 and o.shoal == f.shoal and o.dart <= 0 and math.hypot(o.x - f.x, o.y - f.y) < 10:
                        ja = (rng.random() - 0.5) * 0.9
                        dx_, dy_ = f.dx * math.cos(ja) - f.dy * math.sin(ja), f.dx * math.sin(ja) + f.dy * math.cos(ja)
                        if not all(s.swim(o.x + dx_ * r, o.y + dy_ * r, 1.2) for r in (2, 4, 6, 8)):
                            dx_, dy_ = f.dx, f.dy
                        o.fear = max(o.fear, 0.7); o.dart = 0.45 + 0.5 * rng.random()
                        o.dx, o.dy = dx_, dy_
                        if rng.random() < 0.4:
                            o.flash = 1.0
        for f in s.fish:
            if f.hp <= 0:
                continue
            cx_, cy_ = F.at(F.cur[0], f.x, f.y), F.at(F.cur[1], f.x, f.y)
            if f.dart > 0:
                f.drop = 0.0
                f.dart -= dt
                want = (f.dx * 15, f.dy * 15)
                k = 9.0
                if f.dart <= 0:
                    f.sx, f.sy = f.x, f.y  # hold where it stopped
                    f.after = 0.3  # and swings back into the current fast
                    f.surge = 0.0
            else:
                # Hold station, but never frozen (review 12-05: round 2a's
                # fish moved 1-5 px in 10 s and read as decals): a slow sway
                # across the current, a new lie a couple of cells off every
                # few seconds, now and then a rise of 3-4 cells up into the
                # current and a drop back; spacing in the shoal.
                f.surge += dt
                f.after = max(0.0, f.after - dt)
                ex, ey = f.sx - f.x, f.sy - f.y
                wx, wy = ex * 1.2, ey * 1.2
                cm = math.hypot(cx_, cy_)
                top = 2.2
                if cm > 0.1:
                    ux_, uy_ = -cx_ / cm, -cy_ / cm  # upstream
                    sway = math.sin(t * 2 * math.pi * f.sw_f + f.sw_ph) * 0.8
                    wx += -uy_ * sway; wy += ux_ * sway
                    if f.surge > f.every:
                        f.surge = 0.0
                        f.every = 2 + 3 * rng.random()
                        up = (f.sx - f.hx) * ux_ + (f.sy - f.hy) * uy_  # how far upstream of home
                        r_ = rng.random()
                        if up > 6 or (up > -2 and r_ < 0.15):
                            # drop back: it turns and swims down faster than
                            # the water (so it faces downstream), then turns
                            # into the current again (review 2: slipping
                            # back tail first is what read as backwards)
                            u = 4 + 2 * rng.random()
                            f.rise = 1.6
                            f.drop = 1.4  # turn round first, then swim down
                            nx_, ny_ = f.sx - ux_ * u, f.sy - uy_ * u
                        elif r_ < 0.35:
                            # a rise up into the current (a take at drift)
                            u = 3 + rng.random()
                            f.rise = 1.2
                            nx_, ny_ = f.sx + ux_ * u, f.sy + uy_ * u
                        else:
                            a = math.atan2(uy_, ux_) + (rng.random() - 0.5) * 2.4
                            u = 1.5 + 1.5 * rng.random()
                            nx_, ny_ = f.sx + math.cos(a) * u, f.sy + math.sin(a) * u
                        if s.swim(nx_, ny_, 1.2) and F.at(F.d_in, nx_, ny_) < 3.6:
                            f.sx, f.sy = nx_, ny_
                        else:
                            f.drop = 0.0  # no room downstream: it stays
                    f.sx -= ux_ * 0.25 * dt; f.sy -= uy_ * 0.25 * dt  # it slips back slowly
                    if f.rise > 0:
                        f.rise -= dt
                        top = 5.0
                    if getattr(f, 'drop', 0.0) > 0:
                        # third check: the drop back slid tail first for a
                        # quarter second before the body came round. Now it
                        # holds over the bed while it turns downstream, then
                        # swims down faster than the water, head first
                        f.drop -= dt
                        off = abs((math.atan2(-uy_, -ux_) - f.h + math.pi) % (2 * math.pi) - math.pi)
                        if off > 0.6:
                            wx, wy = 0.0, 0.0
                        else:
                            top = 5.0
                            if math.hypot(ex, ey) < 1.0:
                                f.drop = 0.0
                        if f.drop <= 0:
                            f.after = 0.4
                # its lie stays in the near shallows, where the bed shows
                sd = F.at(F.d_in, f.sx, f.sy)
                if sd < 1.3 or sd > 3.0:
                    gx = F.at(F.d_in, f.sx + 1, f.sy) - F.at(F.d_in, f.sx - 1, f.sy)
                    gy = F.at(F.d_in, f.sx, f.sy + 1) - F.at(F.d_in, f.sx, f.sy - 1)
                    gn = math.hypot(gx, gy) + 1e-6
                    sg = 1 if sd < 1.3 else -1
                    f.sx += gx / gn * sg * 1.5 * dt; f.sy += gy / gn * sg * 1.5 * dt
                for o in s.fish:
                    if o is f or o.hp <= 0:
                        continue
                    ddx, ddy = o.x - f.x, o.y - f.y
                    d = math.hypot(ddx, ddy)
                    if d < 2.6:
                        wx -= ddx / max(d, .2) * (2.6 - d) * 1.5; wy -= ddy / max(d, .2) * (2.6 - d) * 1.5
                wm = math.hypot(wx, wy)
                if wm > top:
                    wx, wy = wx / wm * top, wy / wm * top
                want = (wx, wy)
                k = 6.0 if getattr(f, 'drop', 0.0) > 0 else 3.0
            f.vx += (want[0] - f.vx) * min(1, k * dt); f.vy += (want[1] - f.vy) * min(1, k * dt)
            nx_, ny_ = f.x + f.vx * dt, f.y + f.vy * dt
            if s.swim(nx_, ny_, 0.9):
                f.x, f.y = nx_, ny_
            else:
                # the bank or a stone ahead: slide along it rather than
                # bounce off it tail first
                gx = F.at(F.d_in, f.x + 1, f.y) - F.at(F.d_in, f.x - 1, f.y)
                gy = F.at(F.d_in, f.x, f.y + 1) - F.at(F.d_in, f.x, f.y - 1)
                gn = math.hypot(gx, gy)
                if gn > 1e-6:
                    gx, gy = gx / gn, gy / gn
                    into = f.vx * gx + f.vy * gy
                    if into < 0:
                        f.vx -= into * gx; f.vy -= into * gy
                nx_, ny_ = f.x + f.vx * dt, f.y + f.vy * dt
                if s.swim(nx_, ny_, 0.9):
                    f.x, f.y = nx_, ny_
                else:
                    f.vx *= .3; f.vy *= .3
                if f.dart <= 0:
                    f.sx, f.sy = f.x, f.y
            # it points the way it swims through the water: over-the-bed
            # velocity less the current. Holding still in a current, that is
            # upstream; darting downstream faster than the water, downstream.
            ux, uy = f.vx - cx_, f.vy - cy_
            um = math.hypot(ux, uy)
            if getattr(f, 'drop', 0.0) > 0 and f.dart <= 0 and math.hypot(cx_, cy_) > 0.1:
                # dropping back: head downstream (the turn comes first)
                want_h = math.atan2(cy_, cx_)
                dh = (want_h - f.h + math.pi) % (2 * math.pi) - math.pi
                turn = max(-12.0 * dt, min(12.0 * dt, dh))
                f.h += turn
            elif um > 0.4:
                want_h = math.atan2(uy, ux)
                dh = (want_h - f.h + math.pi) % (2 * math.pi) - math.pi
                # quick when far off (a fish turns round in a fraction of a
                # second; review 2 timed 1.2-1.5 s after a downstream dart),
                # slow for the small corrections of holding
                rate = 14.0 if f.dart > 0 else (10.0 if (f.after > 0 or abs(dh) > 0.8) else 2.5)
                turn = max(-rate * dt, min(rate * dt, dh))
                f.h += turn
            else:
                turn = 0.0
            # a silver glint only on a hard turn at speed: the flank tilts to
            # the sky for a moment
            if abs(turn) / dt > 6 and math.hypot(f.vx, f.vy) > 6 and rng.random() < 0.5:
                f.flash = 1.0
            f.flash *= math.exp(-dt / 0.09)
            f.wag += dt * (2 * math.pi) * (1.6 + 0.45 * um)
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
            # depth: the bed shows near the bank and is lost by 6 cells out
            depth = min(1.0, max(0.0, (F.at(F.d_in, f.x, f.y) - 3.0) / 3.0))
            clear = (1 - depth) * max(f.hp, 0)
            if clear < 0.03:
                continue
            L = f.len * z
            hx, hy = math.cos(f.h), math.sin(f.h)
            nx, ny = -hy, hx
            amp = (0.07 + 0.08 * min(1, math.hypot(f.vx, f.vy) / 8)) * L
            wag = math.sin(f.wag) * amp
            # slim, widest a third back, a narrow wrist and a forked tail
            # (review 2: the round 2 body read as a leaf)
            prof = [(0.5, 0.0), (0.42, 0.055), (0.26, 0.09), (0.05, 0.085), (-0.18, 0.055), (-0.36, 0.022), (-0.42, 0.018)]

            def body(ox, oy, k=1.0):
                def P(u, wd):
                    sw = wag * max(0, -u) * 2.2
                    return (px + ox + hx * u * L + nx * (wd * L * k + sw), py + oy + hy * u * L + ny * (wd * L * k + sw))
                left = [P(u, wd) for u, wd in prof]
                right = [P(u, -wd) for u, wd in reversed(prof)]
                tail = [P(-0.62, 0.12), P(-0.53, 0.0), P(-0.62, -0.12)]
                return left + tail + right
            # the shadow on the bed, a cell down the light: from above the
            # clearest sign of a fish
            so = 1.0 * z
            shad.polygon(body(SUN[0] * so, SUN[1] * so), fill=(0, 0, 0, int(150 * clear)))
            # the back: the water's own colour, darker and a touch greener
            # (review 12-05: round 2a's fixed grey-green was paler than this
            # river and vanished at zoom 6)
            bx, by = int(min(max(px / SS, 0), cam['sw'] - 1)), int(min(max(py / SS, 0), cam['sh'] - 1))
            wr, wg, wb = (s.base[by, bx] if getattr(s, 'base', None) is not None else (60, 80, 74))
            fl = f.flash
            back = (int(lerp(wr * 0.42, 150, fl)), int(lerp(min(255, wg * 0.42 + 4), 160, fl)), int(lerp(wb * 0.42, 150, fl)), int(255 * 0.92 * clear))
            lay.polygon(body(0, 0), fill=back)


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
        # review 12-05: one herd started under crowns (drawn as ghosts) and
        # one on a crystal; keep to open grass off the HUD's bands
        Y0, X0 = int(max(0, y0)), int(max(0, x0))
        ok &= F.d_crown[Y0:int(y1), X0:int(x1)] > 4
        ok &= F.d_crys[Y0:int(y1), X0:int(x1)] > 10
        ok[:int((y1 - y0) * 0.08), :] = False
        ok[int((y1 - y0) * 0.82):, :] = False
        for (qx, qy) in (F.focus.get('start', []) if getattr(F, 'focus', None) else []):
            yy_, xx_ = np.ogrid[Y0:int(y1), X0:int(x1)]
            ok &= (xx_ - qx) ** 2 + (yy_ - qy) ** 2 > 40 ** 2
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
                g.herd = k
                ok_ = False
                for _ in range(40):
                    g.x = c[0] + rng.normal() * 4; g.y = c[1] + rng.normal() * 4
                    if s.open(g.x, g.y, 1.0) and F.slime_near(g.x, g.y, 14)[0] <= 6 and math.hypot(g.x - c[0], g.y - c[1]) < 9:
                        ok_ = True
                        break
                if not ok_:
                    continue  # no dry grass near: one fewer (a herd put by the river kept grazers standing in it)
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
                # its own pace and its own line: the fourth check saw six
                # grazers run at 13.92 cells a second, 0.02 apart, headings
                # within 6 degrees, as one rigid block
                g.run = 12.0 + 3.0 * rng.random()
                g.veer = (rng.random() - 0.5) * 0.5
                g.react = 0.0
                g.go = None
                s.g.append(g)

    def open(s, x, y, pad):
        F = s.F
        return (not F.at(F.wet, x, y) and not F.at(F.rock, x, y) and F.at(F.d_crys, x, y) > 2.5 + pad
                and F.at(F.d_crown, x, y) > pad)

    def step(s, dt, soldiers, shots, t):
        F = s.F
        # the line of fire: from the squad to the slime it shoots at
        s.squad_c = (sum(q[0] for q in soldiers) / len(soldiers), sum(q[1] for q in soldiers) / len(soldiers)) if soldiers else None
        # Third check: one lane from the squad's centre to the slime's ran
        # 37 degrees off the bolts and the herd stood in them. Now each
        # soldier's own line to the dense slime nearest it (what it shoots
        # at), run on 10 cells past, and the bolts seen on the frame
        # (Fields.fire).
        # Fourth check: soldiers shoot at every piece of slime in reach, not
        # just the nearest; a herd took the side away from the main line
        # and ran into bolts aimed at a blob beside it. Now a lane from
        # each soldier to the nearest cell of each piece within 50 cells.
        s.lanes = []
        if shots:
            pieces = F.slime_pieces()
            for (qx, qy) in soldiers:
                tg = []
                for P_ in pieces:
                    dd = np.hypot(P_[:, 0] - qx, P_[:, 1] - qy)
                    i_ = int(np.argmin(dd))
                    tg.append((float(dd[i_]), tuple(P_[i_])))
                nr = F.nearest_raw(qx, qy)
                if nr is not None:
                    tg.append(nr)
                for L_, (tx_, ty_) in tg:
                    if L_ > 50 or L_ < 1:
                        continue
                    k_ = (L_ + 10) / L_
                    s.lanes.append((qx, qy, qx + (tx_ - qx) * k_, qy + (ty_ - qy) * k_))
        s.lane = s.lanes[0] if s.lanes else None
        # the fire's mean line, and which side of it each herd is on: a
        # herd breaks to its own side, not half each way
        s.fire_dir = None
        if s.lanes:
            fx_ = sum(l[2] - l[0] for l in s.lanes); fy_ = sum(l[3] - l[1] for l in s.lanes)
            fn = math.hypot(fx_, fy_)
            if fn > 1e-6:
                s.fire_dir = (fx_ / fn, fy_ / fn)
        s.side = {}
        if s.fire_dir is not None and s.squad_c is not None:
            for hk in set(getattr(g, 'herd', 0) for g in s.g):
                mem = [g for g in s.g if getattr(g, 'herd', 0) == hk and g.hp > 0]
                if not mem:
                    continue
                mx = sum(g.x for g in mem) / len(mem) - s.squad_c[0]; my = sum(g.y for g in mem) / len(mem) - s.squad_c[1]
                cr = s.fire_dir[0] * my - s.fire_dir[1] * mx
                old = getattr(s, 'side_was', {}).get(hk)
                s.side[hk] = old if old is not None and abs(cr) < 6 else (1 if cr >= 0 else -1)
        s.side_was = dict(s.side)
        for g in s.g:
            if g.hp <= 0:
                continue
            fear = 0.0; tx = ty = 0.0
            # soldiers: a grazer lifts its head at 45 cells and runs inside
            # about 30 (34 let the squad reach the meadow before it moved)
            for (qx, qy) in soldiers:
                d = math.hypot(qx - g.x, qy - g.y)
                if d < 45:
                    w = (45 - d) / 45 * 2.2
                    fear += w; tx += (g.x - qx) / max(d, .5) * w; ty += (g.y - qy) / max(d, .5) * w
            # slime: a slow thing; within a dozen cells the herd grazes its
            # way off from it, only slime within six makes it run (a herd
            # bolting from a slime front ten cells off left the page before
            # the squad came)
            n, (sx, sy) = F.slime_near(g.x, g.y, 12)
            if n > 6:
                w = min(n / 80, 0.5)
                fear += w; tx += (g.x - sx) * w * .2; ty += (g.y - sy) * w * .2
                g.shy = (g.x - sx, g.y - sy)
            else:
                g.shy = None
            n6, (s6x, s6y) = F.slime_near(g.x, g.y, 6)
            if n6 > 4:
                w = min(n6 / 10, 2.5)
                fear += w; tx += (g.x - s6x) * w * .3; ty += (g.y - s6y) * w * .3
            # any piece of slime, a droplet too, within three cells
            dr = F.at(F.slime_raw_d, g.x, g.y)
            if dr < 3.0:
                gx_ = F.at(F.slime_raw_d, g.x + 1, g.y) - F.at(F.slime_raw_d, g.x - 1, g.y)
                gy_ = F.at(F.slime_raw_d, g.x, g.y + 1) - F.at(F.slime_raw_d, g.x, g.y - 1)
                w = (3.0 - dr) * 0.8
                fear += w; tx += gx_ * w * 2; ty += gy_ * w * 2
            if shots and s.squad_c is not None and any(math.hypot(qx - g.x, qy - g.y) < 45 for (qx, qy) in soldiers):
                # gunfire: away from the squad (third check: it had no
                # direction, so a herd with slime behind it went toward
                # the squad first)
                fear += 0.8
                dx_, dy_ = g.x - s.squad_c[0], g.y - s.squad_c[1]
                dn = math.hypot(dx_, dy_) + 1e-6
                tx += dx_ / dn * 1.2; ty += dy_ / dn * 1.2
            # in or by the line of fire: out sideways, to the herd's side
            near_lane, nl = 1e9, None
            for l in s.lanes:
                dl = seg_dist(g.x, g.y, *l)
                if dl < near_lane:
                    near_lane, nl = dl, l
            fd = F.at(F.fire_d, g.x, g.y)
            if fd < 8:
                # sidestep the bolt seen and its path ahead
                gx_ = F.at(F.fire_d, g.x + 1, g.y) - F.at(F.fire_d, g.x - 1, g.y)
                gy_ = F.at(F.fire_d, g.x, g.y + 1) - F.at(F.fire_d, g.x, g.y - 1)
                gn_ = math.hypot(gx_, gy_)
                if gn_ > 1e-6:
                    tx += gx_ / gn_ * (8 - fd); ty += gy_ / gn_ * (8 - fd)
                if g.fear < 2.0:
                    g.ft = 0.0  # choose a line again now
            if near_lane < 14 or fd < 8:
                fear += 1.4
                if nl is not None and near_lane < 14:
                    # out of the nearest lane, square to it; on the line
                    # itself, to the herd's side
                    ax_, ay_, bx_, by_ = nl
                    vx_, vy_ = bx_ - ax_, by_ - ay_
                    L2 = vx_ * vx_ + vy_ * vy_ + 1e-9
                    u = max(0.0, min(1.0, ((g.x - ax_) * vx_ + (g.y - ay_) * vy_) / L2))
                    ox, oy = g.x - (ax_ + u * vx_), g.y - (ay_ + u * vy_)
                    on = math.hypot(ox, oy)
                    if on < 1.5 and s.fire_dir is not None:
                        sd = s.side.get(getattr(g, 'herd', 0), 1)
                        ox, oy, on = -s.fire_dir[1] * sd, s.fire_dir[0] * sd, 1.0
                    tx += ox / on * 4.0; ty += oy / on * 4.0
                elif s.fire_dir is not None:
                    sd = s.side.get(getattr(g, 'herd', 0), 1)
                    tx += -s.fire_dir[1] * sd * 4.0; ty += s.fire_dir[0] * sd * 4.0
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
            # each takes its own moment to bolt (a tenth to half a second)
            if g.fear > 0.7:
                if getattr(g, 'go', None) is None:
                    g.go = t + 0.08 + 0.4 * s.rng.random()
            elif g.fear < 0.5:
                g.go = None
            alarmed = g.fear > 0.7 and g.go is not None and t >= g.go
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
                ax += (cx / k - g.x) * (0.25 if not alarmed else 0.35)
                ay += (cy / k - g.y) * (0.25 if not alarmed else 0.35)
                if alarmed:
                    ax += (vx / k - g.vx) * 0.6; ay += (vy / k - g.vy) * 0.6
            ax += sepx * 10; ay += sepy * 10
            if alarmed:
                # a line out, chosen twice a second: away from the fright,
                # clear of the line of fire, water, rock, crystals and slime
                # (review 2: the herd ran down the fire lane, a tracer 1 px
                # from a grazer)
                g.ft = getattr(g, 'ft', 0.0) - dt
                if g.ft <= 0 or getattr(g, 'fh', None) is None:
                    g.ft = 0.5
                    ax_, ay_ = g.tx, g.ty
                    if math.hypot(ax_, ay_) < 1e-6 and s.squad_c is not None:
                        ax_, ay_ = g.x - s.squad_c[0], g.y - s.squad_c[1]
                    a0 = math.atan2(ay_, ax_) if math.hypot(ax_, ay_) > 1e-6 else (getattr(g, 'fh', None) or g.h)
                    best, bs = a0, -1e9
                    for k2 in range(16):
                        a = a0 + k2 * math.pi / 8
                        ca, sa = math.cos(a), math.sin(a)
                        sc = math.cos(a - a0) + 0.25 * s.rng.random()  # each weighs it a little its own way
                        for r in (2.5, 5, 10, 15):
                            qx, qy = g.x + ca * r, g.y + sa * r
                            if F.at(F.wet, qx, qy) or F.at(F.rock, qx, qy) or F.at(F.d_crys, qx, qy) < 3:
                                sc -= 3.0 if r < 3 else 1.5  # not straight into the river
                            if F.at(F.walk_s, qx, qy) > 0.5:
                                sc -= 1.0
                            elif F.at(F.slime_d, qx, qy) < 8 or F.at(F.slime_raw_d, qx, qy) < 3:
                                # not toward the slime either: caught between
                                # it and the squad, a herd breaks sideways
                                # (it fled straight from the squad, toward
                                # the slime, into where the squad then fired)
                                sc -= 1.5
                            if any(seg_dist(qx, qy, *l) < 7 for l in s.lanes):
                                sc -= 3.0
                            if F.at(F.fire_d, qx, qy) < 5:
                                sc -= 3.0
                        if sc > bs:
                            best, bs = a, sc
                    g.fh = best
                # its own line: a slow veer about the chosen one
                g.veer += (s.rng.random() - 0.5) * 0.6 * dt - g.veer * 0.3 * dt
                h_ = g.fh + g.veer
                ax += math.cos(h_) * 40; ay += math.sin(h_) * 40
                # its own pace, surging with its stride
                top = g.run * (1 + 0.08 * math.sin(g.gait * 2.0))
            else:
                # graze: amble to a better patch now and then
                g.wt -= dt
                if g.wt <= 0:
                    best = (g.x, g.y); bv = -1
                    for _ in range(8):
                        a = s.rng.random() * 6.28; r = 2 + s.rng.random() * 7
                        x, y = g.x + r * math.cos(a), g.y + r * math.sin(a)
                        v = F.at(F.plant_s, x, y) + s.rng.random() * 0.2
                        sh = getattr(g, 'shy', None)
                        if sh is not None:  # grazing its way off the slime
                            v += 0.15 * ((x - g.x) * sh[0] + (y - g.y) * sh[1]) / (r * (math.hypot(*sh) + 1e-6))
                        if v > bv and s.open(x, y, 1.0):  # grass in the open, off crystals
                            best, bv = (x, y), v
                    g.wtx, g.wty = best
                    g.wt = 2 + s.rng.random() * 5
                dx, dy = g.wtx - g.x, g.wty - g.y
                d = math.hypot(dx, dy)
                if d > 0.6:
                    ax += dx / d * 4; ay += dy / d * 4
                top = 1.6
            # keep out of water and rock, off crystals
            for arr, pad in ((F.d_out, 2.5), (F.d_rock, 2.5), (F.d_crys, 4.0)):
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
            # Not onto slime as the walker dump has it. Tried 12-05 and
            # dropped, keeping a shell off a droplet as the frame draws it
            # (the dump is sparse and jitters, the drawn droplet is wider):
            # refusing such steps froze running grazers for up to half a
            # second (fifth check); turning round instead let a bolt within
            # 0.9 cells and shells over droplets rose 16 -> 20 grazer-frames;
            # a push away from drawn slime or the dump's within 2.2 cells
            # steered the herd into bolts. Without it a running shell brushes
            # a droplet for 0.1-0.2 s a few times in the valley films.
            here_slime = F.at(F.slime_raw_d, g.x, g.y) < 1.0
            free = lambda x, y: (not F.at(F.wet, x, y) and not F.at(F.rock, x, y) and F.at(F.d_crys, x, y) > 1.5
                                 and (here_slime or F.at(F.slime_raw_d, x, y) >= 1.0))  # not onto slime
            if free(nx_, ny_):
                g.x, g.y = nx_, ny_
            elif free(nx_, g.y):  # slide along the bank (a grazer stood
                g.x = nx_; g.vy *= 0.3  # pushing at the river for 2 s)
            elif free(g.x, ny_):
                g.y = ny_; g.vx *= 0.3
            else:
                g.vx *= 0.3; g.vy *= 0.3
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
            # under a crown: hidden, fading over the crown's edge (review 1:
            # round 2a drew a 0.3 ghost; review 2: whole-body pops)
            # Third check: the whole body faded as its centre crossed the
            # mask (35-73% in a frame, back to full on the way out). Now it
            # is drawn whole and main() lays the frame's own leaves back
            # over it pixel by pixel (crown_cover), so the crown's edge
            # covers it as it walks in.
            hide = 1.0
            if s.F.at(s.F.crown_depth, g.x, g.y) > 3.5 * g.size + 1.0:
                continue  # wholly under the leaves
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


def self_in(F, x, y):
    # how deep under a crown, in cells (bilinear, so a fade is smooth)
    return float(ndimage.map_coordinates(F.d_incrown, [[y - .5], [x - .5]], order=1, mode='nearest')[0])


def seg_dist(px, py, ax, ay, bx, by):
    vx, vy = bx - ax, by - ay
    L2 = vx * vx + vy * vy
    u = 0.0 if L2 < 1e-9 else max(0.0, min(1.0, ((px - ax) * vx + (py - ay) * vy) / L2))
    return math.hypot(px - ax - u * vx, py - ay - u * vy)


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
    F.set_crystals(pngs[0], cam0)
    # the ground's brightness under each map cell on the first frame (a dark
    # bird on dark soil cannot be seen: ground flocks go where it is lighter)
    a0 = np.asarray(Image.open(pngs[0]).convert('L').filter(ImageFilter.GaussianBlur(6))).astype(np.float32)
    gy0, gx0 = np.mgrid[0:W['h'], 0:W['w']]
    sx0 = ((gx0 + .5 - cam0['x']) * cam0['zoom']).astype(int); sy0 = ((gy0 + .5 - cam0['y']) * cam0['zoom']).astype(int)
    inv = (sx0 >= 0) & (sx0 < cam0['sw']) & (sy0 >= 0) & (sy0 < cam0['sh'])
    F.ground_luma = np.zeros((W['h'], W['w']), np.float32)
    F.ground_luma[inv] = a0[sy0[inv], sx0[inv]]
    # Where things happen in this clip (to place animals where the film
    # shows them reacting): the squad's path, where it wades, and where
    # dense slime arrives part way through.
    F.focus = {'squad': [], 'wade': [], 'slime': [], 'mid': [], 'start': [], 'squad_k': []}
    first = None
    se = None
    bad = None
    for k in (0, 15, 30, 45):
        if k < len(pngs):
            raw = np.fromfile(pngs[k] + '.walk', np.uint8).reshape(W['h'], W['w']).astype(np.float32)
            wk = ndimage.uniform_filter(raw, 9)
            d_ = ndimage.distance_transform_edt(wk <= 0.3).astype(np.float32)  # to slime pieces, not droplets
            se = d_ if se is None else np.minimum(se, d_)
            # what would flush a roost there (Birds.threat's slime terms)
            b_ = (ndimage.uniform_filter(raw, 29) * 29 * 29 > 90) | (wk * 81 > 6)
            b_ = ndimage.binary_dilation(b_, iterations=3)
            bad = b_ if bad is None else (bad | b_)
    F.slime_early_d = se
    F.early_bad = bad  # slime would flush a roost there in the first 3 s
    n = len(pngs)
    for k in range(0, n, 15):
        j = json.load(open(pngs[k] + '.json'))
        for (x, y) in j['soldiers']:
            F.focus['squad'].append((x, y))
            F.focus['squad_k'].append((k, x, y))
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
    # crown occlusion: the crown mask (round 2a scanned every tree per call)
    def occl(x, y):
        return bool(F.at(F.crown, x, y))

    mask_cache = {}

    def water_mask(cam):
        # open water shrunk by half a cell, in screen pixels: a fish's body
        # and shadow never lie over a bank or a stone (review 12-05)
        key = (round(cam['x'], 3), round(cam['y'], 3), cam['zoom'])
        if key not in mask_cache:
            ys, xs = np.mgrid[0:cam['sh'], 0:cam['sw']].astype(np.float32)
            wx = cam['x'] + (xs + .5) / cam['zoom'] - .5
            wy = cam['y'] + (ys + .5) / cam['zoom'] - .5
            open_ = (F.wet & ~F.rock).astype(np.float32)
            dd = ndimage.distance_transform_edt(open_ > 0).astype(np.float32)
            v = ndimage.map_coordinates(dd, [wy, wx], order=1, mode='nearest')
            mask_cache[key] = Image.fromarray((np.clip((v - 0.85) / 0.3, 0, 1) * 255).astype(np.uint8))
        return mask_cache[key]

    region_cache = {}

    def crown_cover(cam, a):
        # the frame's own leaves (leafmask.leaf_mask: leaf-coloured pixels
        # near a crown), as a screen mask: pasting the frame back through it
        # puts the crown over whatever walks or swims under. The fourth
        # check found round 2's circle at 0.92 r a cell outside lobed
        # crowns (a fish beside one erased over open water) and short of
        # them elsewhere.
        key = (round(cam['x'], 3), round(cam['y'], 3), cam['zoom'])
        if key not in region_cache:
            ys, xs = np.mgrid[0:cam['sh'], 0:cam['sw']].astype(np.float32)
            wx = cam['x'] + (xs + .5) / cam['zoom'] - .5
            wy = cam['y'] + (ys + .5) / cam['zoom'] - .5
            v = ndimage.map_coordinates(F.crown_depth, [wy, wx], order=1, mode='nearest')
            region_cache[key] = v > -2.0
        return (leaf_mask(a, region_cache[key]) * 255).astype(np.uint8)

    def soldier_cover(cam, sold):
        # soldiers stand over animals: a disc the size of a soldier round
        # each (the fourth check: a fish drawn over a wading soldier's rifle)
        m = Image.new('L', (cam['sw'], cam['sh']), 0)
        d = ImageDraw.Draw(m)
        r = 2.3 * cam['zoom']
        for (x, y) in sold:
            px, py = (x - cam['x']) * cam['zoom'], (y - cam['y']) * cam['zoom']
            d.ellipse([px - r, py - r, px + r, py + r], fill=255)
        return np.asarray(m)

    log = open(clip + '/log').read() if os.path.exists(clip + '/log') else ''
    shots = [int(m) for m in re.findall(r"\n  t +[0-9]+ s: mould.*?shots ([0-9]+)", log)]
    if os.environ.get("LIMIT"):
        shots = shots[int(os.environ.get("SKIP", "0")):]
    prev_sold = None
    fi = 0
    rec = [] if os.environ.get('REC') else None

    def snap(fi, firing, sl, cam):
        # per-step state for the reviewer's scripts (review4/py/gstat.py etc.)
        d = {'fi': fi, 't': t, 'fire': firing, 'sold': list(sl), 'cam': (cam['x'], cam['y'], cam['zoom'])}
        for sm in sims:
            if isinstance(sm, Birds):
                d['birds'] = [dict(x=b.x, y=b.y, vx=b.vx, vy=b.vy, alt=b.alt, st=b.state, fear=b.fear, flock=b.flock, kind=b.kind, glide=b.glide, phase=b.phase, gh=b.gh, ghd=getattr(b, 'ghd', b.gh), occ=occl(b.x, b.y), size=b.size, turn_t=b.turn_t, calm=getattr(b, 'go_calm', None) is not None) for b in sm.birds]
            if isinstance(sm, Shoals):
                d['fish'] = [dict(x=f.x, y=f.y, vx=f.vx, vy=f.vy, h=f.h, dart=f.dart, fear=f.fear, hp=f.hp, shoal=f.shoal, flash=f.flash, cx=float(F.at(F.cur[0], f.x, f.y)), cy=float(F.at(F.cur[1], f.x, f.y)), din=float(F.at(F.d_in, f.x, f.y)), len=f.len, rise=f.rise, after=f.after, sx=f.sx, sy=f.sy, drop=getattr(f, 'drop', 0.0)) for f in sm.fish]
            if isinstance(sm, Herds):
                d['graz'] = [dict(x=g.x, y=g.y, vx=g.vx, vy=g.vy, h=g.h, fear=g.fear, hp=g.hp, held=g.held, alarm=getattr(g, 'alarm', 0), occ=False, size=g.size, fh=getattr(g, 'fh', None), inc=0.0, depth=float(F.at(F.crown_depth, g.x, g.y)), herd=getattr(g, 'herd', 0)) for g in sm.g]
                d['lane'] = sm.lane
                d['lanes'] = list(sm.lanes)
        rec.append(d)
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
        base = Image.open(png).convert('RGB')
        bn = np.asarray(base).astype(np.int16)
        lum = 0.3 * bn[..., 0] + 0.59 * bn[..., 1] + 0.11 * bn[..., 2]
        top_m = (lum > 190) & (bn[..., 0] > 180) & (bn[..., 2] > 140) & (bn[..., 0] - bn[..., 2] < 80)
        for (x0, y0, x1, y1) in HUD:
            top_m[y0:y1, x0:x1] = False
        trc = tracer_cores(bn, HUD)
        F.set_fire(trc, cam, 2 * dt, [tuple(q) for q in cam['soldiers']])
        if os.environ.get('DRY'):
            for sub in range(2):
                a_ = sub / 2
                sl = [(lerp(p[0], q[0], a_), lerp(p[1], q[1], a_)) for p, q in zip(sold, nxt)] if len(nxt) == len(sold) else sold
                for sm in sims:
                    sm.step(dt, sl, firing, t)
                t += dt
                if rec is not None:
                    snap(fi, firing, sl, cam)
                fi += 1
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
                        up = n_up = 0; gsp = []
                        for f in sm.fish:
                            c = (F.at(F.cur[0], f.x, f.y), F.at(F.cur[1], f.x, f.y))
                            if f.hp > 0 and f.dart <= 0 and math.hypot(*c) > 0.3:
                                n_up += 1
                                up += (math.cos(f.h) * -c[0] + math.sin(f.h) * -c[1]) / math.hypot(*c) > 0.5
                                gsp.append(math.hypot(f.vx, f.vy))
                        msg.append(f'holding fish facing upstream {up}/{n_up}, over-bed speed {np.mean(gsp) if gsp else 0:.2f} c/s')
                print(' | '.join(msg))
            continue
        base_np = np.asarray(base.filter(ImageFilter.GaussianBlur(4)))  # the water round a fish, not one pixel (review 2: blinking)
        for sm in sims:
            sm.base = base_np
        # what lies over fish and grazers, put back from the frame: the
        # tracers with their orange glow (third check: only the white cores
        # came back, and fish darkened bolts over the river), soldiers'
        # tops, and the crowns' leaves
        glow = (bn[..., 0] > 170) & (bn[..., 0] - bn[..., 2] > 60) & (bn[..., 1] > 90) & ndimage.binary_dilation(trc, iterations=6)
        over = np.maximum(np.maximum((ndimage.binary_dilation(top_m | glow, iterations=1) * 255).astype(np.uint8), crown_cover(cam, bn)), soldier_cover(cam, sold))
        top_mask = Image.fromarray(over)
        for sub in range(2):
            a = sub / 2
            sl = [(lerp(p[0], q[0], a), lerp(p[1], q[1], a)) for p, q in zip(sold, nxt)] if len(nxt) == len(sold) else sold
            for sm in sims:
                sm.step(dt, sl, firing, t)
            t += dt
            if rec is not None:
                snap(fi, firing, sl, cam)
            img = base.copy().convert('RGBA')
            # fish first, under everything, masked to open water
            fsims = [sm for sm in sims if isinstance(sm, Shoals)]
            if fsims:
                fl = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
                fs = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
                dl, ds = ImageDraw.Draw(fl), ImageDraw.Draw(fs)
                for sm in fsims:
                    sm.draw(dl, ds, cam, occl)
                m = water_mask(cam)
                for L_, blur in ((fs, 1.0), (fl, 0)):
                    L_ = L_.resize((cam['sw'], cam['sh']), Image.LANCZOS)
                    if blur:
                        L_ = L_.filter(ImageFilter.GaussianBlur(blur))
                    a = ImageChops.multiply(L_.getchannel('A'), m)
                    L_.putalpha(a)
                    img = Image.alpha_composite(img, L_)
                img.paste(base.convert('RGBA'), (0, 0), top_mask)
            # grazers on the ground, then the frame's tracers and soldiers'
            # bright tops back over them (review 2: grazers drawn over
            # tracers), then the birds over everything
            for group in ([sm for sm in sims if isinstance(sm, Herds)], [sm for sm in sims if isinstance(sm, Birds)]):
                if not group:
                    continue
                lay = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
                shl = Image.new('RGBA', (cam['sw'] * SS, cam['sh'] * SS), (0, 0, 0, 0))
                dl, ds = ImageDraw.Draw(lay), ImageDraw.Draw(shl)
                for sm in group:
                    sm.draw(dl, ds, cam, occl)
                lay = lay.resize((cam['sw'], cam['sh']), Image.LANCZOS)
                shl = shl.resize((cam['sw'], cam['sh']), Image.LANCZOS).filter(ImageFilter.GaussianBlur(1.2))
                img = Image.alpha_composite(img, shl)
                img = Image.alpha_composite(img, lay)
                if isinstance(group[0], Herds):
                    img.paste(base.convert('RGBA'), (0, 0), top_mask)
            for (x0, y0, x1, y1) in HUD:
                img.paste(base.crop((x0, y0, x1, y1)), (x0, y0))
            img.convert('RGB').save(f'{out}/f{fi:05d}.png')
            fi += 1
    if rec is not None:
        import pickle
        pickle.dump({'rec': rec, 'meta': {'cam': cam0, 'clip': clip}}, open(os.environ['REC'], 'wb'))
    print(out, fi, 'frames')


if __name__ == '__main__':
    main()
