// The UI canvas (src/world/canvas.rs): screen-space shapes drawn over the
// view's finished frame, in order, with real blending, so text lies on a
// panel and a panel on the world. The CPU bins each shape into the 16 x 16
// tiles it touches; a workgroup is a tile and walks only its own list, so
// a screen with no UI over a tile costs that tile one read.
//
// Why not marks: a mark claims a pixel outright (the highest index wins),
// which is right for units over the world but cannot put anti-aliased text
// over a translucent panel; the edge pixels would blend with the world.

struct P {
    sw: u32, sh: u32, stride: u32, tiles_x: u32,
    tiles_y: u32, n: u32, aw: u32, still_w: u32,
};

@group(0) @binding(0) var<uniform> U: P;
// 17 words a shape (see canvas.rs `Prim`).
@group(0) @binding(1) var<storage, read> prims: array<u32>;
// Tile t's shapes are items[offsets[t] .. offsets[t + 1]], in draw order.
@group(0) @binding(2) var<storage, read> offsets: array<u32>;
@group(0) @binding(3) var<storage, read> items: array<u32>;
// The atlas: coverage 0-255, four texels a word, `aw` texels a row.
@group(0) @binding(4) var<storage, read> atlas: array<u32>;
@group(0) @binding(5) var<storage, read_write> out: array<u32>;
// The stills' sheet (canvas.rs `STILLS`): RGBA a word, `still_w` a row.
@group(0) @binding(6) var<storage, read> stills: array<u32>;

const RRECT: u32 = 0u;
const SHADOW: u32 = 1u;
const MASK: u32 = 2u;
const BAR: u32 = 3u;
const RING: u32 = 4u;
const PICTURE: u32 = 5u;
const PLANET: u32 = 6u;
const GOO: u32 = 7u;
// canvas.rs `GOO_MARGIN`.
const GOO_MARGIN: f32 = 0.6;

fn unpack(c: u32) -> vec4<f32> {
    return vec4<f32>(f32(c & 255u), f32((c >> 8u) & 255u), f32((c >> 16u) & 255u), f32(c >> 24u)) / 255.0;
}

fn pack(c: vec3<f32>) -> u32 {
    let q = vec3<u32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0 + vec3<f32>(0.5));
    return q.x | (q.y << 8u) | (q.z << 16u) | (255u << 24u);
}

fn f(b: u32, k: u32) -> f32 {
    return bitcast<f32>(prims[b + k]);
}

// Signed distance to a rounded box centred at c, half-size h, radius r.
fn sd_rrect(p: vec2<f32>, c: vec2<f32>, h: vec2<f32>, r: f32) -> f32 {
    let q = abs(p - c) - h + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn texel(x: u32, y: u32) -> f32 {
    let i = y * U.aw + x;
    return f32((atlas[i >> 2u] >> ((i & 3u) * 8u)) & 255u) / 255.0;
}

fn still_texel(x: u32, y: u32) -> vec3<f32> {
    return unpack(stills[y * U.still_w + x]).rgb;
}

// ---- A planet (canvas.rs `Canvas::planet`; the star map, 11-28): a lit
// world worked out per pixel from its kind and its own seed, so no two
// planets on a map repeat (the owner, 15:16Z: "Develop multiple planets
// per look so none repeat or have them generated during the game"). A
// sheet of four turns per world type was made first and dropped for this.
// The look is the round-two mock-up's (Reports/star-route-round-two-
// 2026-11-28): value noise on a turned sphere for sea and land in the
// world's palette, polar caps, cloud, a night side, a rim of air.
fn phash(x: i32, y: i32, z: i32, s: u32) -> f32 {
    var h = u32(x) * 374761393u + u32(y) * 668265263u + u32(z) * 2147483647u + s * 144269u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return f32(h ^ (h >> 16u)) / 4294967295.0;
}

fn pnoise(q: vec3<f32>, s: u32) -> f32 {
    let i = floor(q);
    let t = q - i;
    let u = t * t * (vec3<f32>(3.0) - 2.0 * t);
    let ii = vec3<i32>(i);
    var r = 0.0;
    for (var c = 0u; c < 8u; c++) {
        let d = vec3<i32>(i32(c & 1u), i32((c >> 1u) & 1u), i32((c >> 2u) & 1u));
        let w = select(vec3<f32>(1.0) - u, u, d == vec3<i32>(1));
        r += phash(ii.x + d.x, ii.y + d.y, ii.z + d.z, s) * w.x * w.y * w.z;
    }
    return r;
}

fn pfbm(q: vec3<f32>, s: u32, octaves: u32) -> f32 {
    var a = 0.5;
    var f = 1.0;
    var t = 0.0;
    for (var k = 0u; k < octaves; k++) {
        t += a * pnoise(q * f, s + k * 31u);
        a *= 0.5;
        f *= 2.03;
    }
    return t;
}

// A world type's sea, low land, high land and air (0-255), and its cloud,
// sea level and polar caps: canvas.rs `PLANET_KINDS`' order.
fn planet_palette(k: u32, i: u32) -> vec3<f32> {
    var p = array<vec3<f32>, 36>(
        vec3<f32>(22.0, 52.0, 92.0), vec3<f32>(64.0, 108.0, 58.0), vec3<f32>(120.0, 128.0, 84.0), vec3<f32>(120.0, 170.0, 255.0),
        vec3<f32>(70.0, 58.0, 40.0), vec3<f32>(176.0, 138.0, 88.0), vec3<f32>(214.0, 184.0, 132.0), vec3<f32>(255.0, 200.0, 150.0),
        vec3<f32>(30.0, 46.0, 38.0), vec3<f32>(78.0, 92.0, 52.0), vec3<f32>(110.0, 112.0, 70.0), vec3<f32>(170.0, 210.0, 160.0),
        vec3<f32>(24.0, 58.0, 86.0), vec3<f32>(96.0, 112.0, 60.0), vec3<f32>(150.0, 128.0, 92.0), vec3<f32>(140.0, 190.0, 255.0),
        vec3<f32>(18.0, 50.0, 70.0), vec3<f32>(34.0, 84.0, 44.0), vec3<f32>(60.0, 110.0, 58.0), vec3<f32>(150.0, 230.0, 190.0),
        vec3<f32>(40.0, 56.0, 74.0), vec3<f32>(110.0, 104.0, 92.0), vec3<f32>(220.0, 224.0, 228.0), vec3<f32>(190.0, 210.0, 240.0),
        vec3<f32>(24.0, 28.0, 44.0), vec3<f32>(70.0, 74.0, 96.0), vec3<f32>(112.0, 116.0, 140.0), vec3<f32>(120.0, 130.0, 200.0),
        vec3<f32>(40.0, 16.0, 48.0), vec3<f32>(110.0, 48.0, 110.0), vec3<f32>(176.0, 96.0, 170.0), vec3<f32>(230.0, 130.0, 255.0),
        vec3<f32>(20.0, 48.0, 96.0), vec3<f32>(70.0, 112.0, 70.0), vec3<f32>(180.0, 170.0, 140.0), vec3<f32>(255.0, 190.0, 110.0),
    );
    return p[min(k, 8u) * 4u + i] / 255.0;
}

// Cloud, sea level, caps (1 or 0).
fn planet_traits(k: u32) -> vec3<f32> {
    var t = array<vec3<f32>, 9>(
        vec3<f32>(0.55, 0.50, 1.0), vec3<f32>(0.15, 0.38, 0.0), vec3<f32>(0.60, 0.50, 1.0),
        vec3<f32>(0.45, 0.50, 1.0), vec3<f32>(0.70, 0.50, 1.0), vec3<f32>(0.35, 0.50, 1.0),
        vec3<f32>(0.10, 0.38, 0.0), vec3<f32>(0.30, 0.45, 0.0), vec3<f32>(0.50, 0.50, 1.0),
    );
    return t[min(k, 8u)];
}

// The planet's colour at `q` (-1 to 1 across its disc, inside it).
fn planet_rgb(q: vec2<f32>, k: u32, seed: u32) -> vec3<f32> {
    let z = sqrt(max(0.0, 1.0 - dot(q, q)));
    // Its own turn and tilt, and a little of its own in the sea level and
    // the cloud, from its seed.
    let rot = phash(1, 2, 3, seed) * 6.2831853;
    let tilt = (phash(4, 5, 6, seed) - 0.5) * 0.7;
    let cr = cos(rot);
    let sr = sin(rot);
    let ct = cos(tilt);
    let st = sin(tilt);
    let qx = q.x * ct - q.y * st;
    let qy = q.x * st + q.y * ct;
    let X = qx * cr + z * sr;
    let Z = -qx * sr + z * cr;
    let Y = qy;
    let tr = planet_traits(k);
    let sea_level = tr.y + (phash(7, 8, 9, seed) - 0.5) * 0.1;
    let cloud = tr.x * (0.6 + 0.8 * phash(10, 11, 12, seed));
    let sea = planet_palette(k, 0u);
    let low = planet_palette(k, 1u);
    let high = planet_palette(k, 2u);
    let air = planet_palette(k, 3u);
    let o = vec3<f32>(5.0) + vec3<f32>(phash(13, 14, 15, seed), phash(16, 17, 18, seed), phash(19, 20, 21, seed)) * 40.0;
    let h = pfbm(vec3<f32>(X, Y, Z) * 1.6 + o, seed, 5u);
    var c: vec3<f32>;
    if (h < sea_level) {
        c = sea * (0.75 + 0.35 * h / sea_level);
    } else {
        let l = clamp((h - sea_level) / (1.0 - sea_level) * 1.8, 0.0, 1.0);
        c = mix(low, high, l * l);
    }
    if (tr.z > 0.5) {
        c = mix(c, vec3<f32>(0.91), clamp((abs(Y) - 0.86) * 9.0, 0.0, 1.0));
    }
    let cl = max(0.0, pfbm(vec3<f32>(X * 2.6, Y * 5.0, Z * 2.6) + o + vec3<f32>(35.0), seed + 7u, 4u) - 0.52) * 2.6 * cloud;
    c = mix(c, vec3<f32>(0.94), min(0.85, cl));
    let L = normalize(vec3<f32>(-0.55, -0.6, 0.58));
    let nd = dot(vec3<f32>(q, z), L);
    let day = clamp((nd + 0.12) / 0.5, 0.0, 1.0);
    let light = 0.08 + 0.92 * day * (0.55 + 0.45 * max(0.0, nd));
    let rim = pow(1.0 - z, 2.2) * 0.6 * day;
    return min(c * light + air * rim, vec3<f32>(1.0));
}

// ---- The slime's gauge as goo (canvas.rs `Canvas::goo`; the owner's
// pick, 11-30, from the mock-ups in Reports/slime-gauge-2026-11-30): a
// wet amber tube as long as the slime's most so far would draw it is
// long as it is now, specks streaming inside it (toward the tip while it
// grows, back while it shrinks), its tip swelling while it grows, and
// past it, up to its most, the empty skin of what was cut, glowing red at
// the torn end for a few seconds. The planet's most is the track's end
// but nothing is drawn there, so its cap is not shown (his worry).
fn gnz(x: f32) -> f32 {
    return sin(x) * 0.5 + sin(x * 2.3 + 1.7) * 0.3 + sin(x * 4.1 + 0.6) * 0.2;
}

// The tube's radius at x: a slow wobble, and a swollen tip while it grows.
fn goo_r(x: f32, rad: f32, xf: f32, tt: f32, grow: f32) -> f32 {
    let tip = clamp(1.0 - (xf - x) / (2.5 * rad), 0.0, 1.0);
    return rad * (0.9 + 0.1 * gnz(x / rad * 0.75 + tt * 0.6)) + rad * (0.08 + 0.17 * grow) * tip * tip;
}

fn goo_colour(v: f32) -> vec3<f32> {
    let c0 = vec3<f32>(1.0, 0.851, 0.529);
    let c1 = vec3<f32>(1.0, 0.71, 0.278);
    let c2 = vec3<f32>(0.878, 0.522, 0.114);
    let c3 = vec3<f32>(0.659, 0.329, 0.063);
    var c = c0;
    if (v < -0.3) {
        c = mix(c0, c1, (v + 1.0) / 0.7);
    } else if (v < 0.6) {
        c = mix(c1, c2, (v + 0.3) / 0.9);
    } else {
        c = mix(c2, c3, (v - 0.6) / 0.4);
    }
    // A darker core, as light through a thicker body.
    return c * (1.0 - 0.15 * exp(-pow((v - 0.2) / 0.4, 2.0)));
}

// The specks at a point of the body: two layers on a lattice that slides
// along the tube with `flow`, one in two cells of the second holding one.
fn goo_specks(px: f32, yv: f32, x0: f32, rad: f32, tt: f32, flow: f32) -> f32 {
    var a = 0.0;
    let cw = 0.6 * rad;
    for (var l = 0; l < 2; l++) {
        let speed = select(1.1, 1.6, l == 1);
        let xa = px - x0 - flow * tt * rad * speed;
        let i = i32(floor(xa / cw));
        for (var j = -1; j <= 1; j++) {
            let n = i + j;
            if (l == 1 && phash(n, l, 3, 5u) < 0.5) { continue; }
            let cx = (f32(n) + phash(n, l, 7, 1u)) * cw;
            let cy = (phash(n, l, 9, 1u) - 0.5) * 1.3 * rad;
            let e = pow((xa - cx) / (0.22 * rad), 2.0) + pow((yv - cy) / (0.12 * rad), 2.0);
            let k = (0.3 + 0.35 * phash(n, l, 11, 1u)) * clamp((1.0 - e) * 2.0, 0.0, 1.0);
            a = max(a, k);
        }
    }
    return a;
}

fn goo_px(cin: vec3<f32>, p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, rad: f32, now: f32, most: f32, heat: f32, tt: f32, flow: f32) -> vec3<f32> {
    var c = cin;
    let m = rad * GOO_MARGIN;
    let x0 = lo.x + m;
    let w = max(hi.x - m - x0, 1.0);
    let cy = (lo.y + hi.y) * 0.5;
    let yv = p.y - cy;
    let grow = clamp(flow, 0.0, 1.0);
    let xf = x0 + w * now;
    let xp = max(xf, x0 + w * most);
    let line = max(1.0, rad * 0.14);
    // The skin of what was cut, from the body's end to its most.
    if (xp > xf + 1.0 && p.x >= xf - rad) {
        let xs = min(p.x, xp);
        let rs = rad * (0.9 + 0.1 * gnz(xs / rad * 0.75 + tt * 0.6));
        var ds = abs(yv) - rs;
        if (p.x > xp) { ds = length(vec2<f32>(p.x - xp, yv)) - rs; }
        let inside = clamp(0.5 - ds, 0.0, 1.0);
        c = over(c, vec3<f32>(1.0, 0.698, 0.251), 0.1 * inside);
        // Dried flecks left in it.
        let cw = 0.5 * rad;
        let n = i32(floor((p.x - x0) / cw));
        let fx = x0 + (f32(n) + 0.5) * cw;
        let fy = (phash(n, 4, 2, 3u) - 0.5) * 1.2 * rad;
        let fd = length(vec2<f32>(p.x - fx, yv - fy)) - 0.1 * rad;
        c = over(c, vec3<f32>(1.0, 0.78, 0.51), 0.35 * inside * clamp(0.5 - fd, 0.0, 1.0) * step(0.4, phash(n, 4, 5, 3u)));
        let edge = clamp(0.5 - (abs(ds + line * 0.5) - line * 0.5), 0.0, 1.0);
        c = over(c, vec3<f32>(1.0, 0.769, 0.471), 0.6 * edge);
    }
    if (xf < x0 + 0.5) { return c; }
    // The body's distance: a wobbling tube with round ends.
    let rl = goo_r(x0 + rad, rad, xf, tt, grow);
    let rf = goo_r(xf, rad, xf, tt, grow);
    var d = abs(yv) - goo_r(clamp(p.x, x0, xf), rad, xf, tt, grow);
    if (p.x > xf) {
        d = length(vec2<f32>(p.x - xf, yv)) - rf;
    } else if (p.x < x0 + rl && xf > x0 + rl) {
        d = length(vec2<f32>(p.x - (x0 + rl), yv)) - rl;
    }
    // A soft glow round it, warmer while it grows, red at a fresh cut.
    if (d > 0.0) {
        let g = (0.16 + 0.2 * grow) * exp(-d / (0.35 * rad));
        c = over(c, vec3<f32>(1.0, 0.63, 0.2), g);
        if (heat > 0.0) {
            let near = exp(-pow((p.x - xf) / (0.8 * rad), 2.0));
            c = over(c, vec3<f32>(1.0, 0.3, 0.16), heat * 0.7 * near * exp(-d / (0.5 * rad)));
        }
    }
    let cover = clamp(0.5 - d, 0.0, 1.0);
    if (cover <= 0.0) { return c; }
    let rr = goo_r(clamp(p.x, x0, xf), rad, xf, tt, grow);
    let v = clamp(yv / max(rr, 1.0), -1.0, 1.0);
    var col = goo_colour(v);
    col = mix(col, vec3<f32>(1.0, 0.941, 0.784), goo_specks(p.x, yv, x0, rad, tt, flow));
    // The wet gloss along its top.
    let gy = -0.55 * rr + 0.1 * rad * gnz(p.x / rad * 0.6 + tt * 0.5);
    let ends = clamp((p.x - x0 - 0.5 * rad) / rad, 0.0, 1.0) * clamp((xf - 0.5 * rad - p.x) / rad, 0.0, 1.0);
    col = mix(col, vec3<f32>(1.0, 0.98, 0.9), 0.5 * ends * exp(-pow((yv - gy) / (0.1 * rad), 2.0)));
    // The torn end of a fresh cut.
    if (heat > 0.0) {
        col = mix(col, vec3<f32>(1.0, 0.35, 0.2), 0.85 * heat * exp(-pow((p.x - xf) / (0.45 * rad), 2.0)));
    }
    return over(c, col, cover);
}

fn over(dst: vec3<f32>, src: vec3<f32>, a: f32) -> vec3<f32> {
    return src * a + dst * (1.0 - a);
}

@compute @workgroup_size(16, 16)
fn draw(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(workgroup_id) wg: vec3<u32>) {
    let t = wg.y * U.tiles_x + wg.x;
    let a0 = offsets[t];
    let a1 = offsets[t + 1u];
    if (a0 == a1) { return; }
    let x = gid.x;
    let y = gid.y;
    if (x >= U.sw || y >= U.sh) { return; }
    let i = y * U.stride + x;
    var c = unpack(out[i]).rgb;
    let p = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5);
    for (var k = a0; k < a1; k++) {
        let b = items[k] * 17u;
        // Word 16: the rows the shape keeps to (a scrolled menu page), top
        // and bottom as 16-bit pixels; zero for none.
        let cl = prims[b + 16u];
        if (cl != 0u && (p.y < f32(cl & 65535u) || p.y >= f32(cl >> 16u))) { continue; }
        let kind = prims[b];
        let lo = vec2<f32>(f(b, 1u), f(b, 2u));
        let hi = vec2<f32>(f(b, 3u), f(b, 4u));
        let ctr = (lo + hi) * 0.5;
        let hs = (hi - lo) * 0.5;
        let r = f(b, 5u);
        let col = unpack(prims[b + 6u]);
        let col2 = unpack(prims[b + 7u]);
        if (kind == RRECT || kind == BAR) {
            let d = sd_rrect(p, ctr, hs, r);
            var cover = clamp(0.5 - d, 0.0, 1.0);
            // A hole (words 14-15: its left, top, right, bottom as 16-bit
            // pixels) the panel leaves open: the minimap's frame.
            let h0 = prims[b + 14u];
            let h1 = prims[b + 15u];
            if (h1 != 0u) {
                let hl = vec2<f32>(f32(h0 & 65535u), f32(h0 >> 16u));
                let hh = vec2<f32>(f32(h1 & 65535u), f32(h1 >> 16u));
                if (p.x > hl.x && p.y > hl.y && p.x < hh.x && p.y < hh.y) { cover = 0.0; }
            }
            if (cover <= 0.0) { continue; }
            var fill = col;
            if (kind == RRECT) {
                // A vertical gradient from colour (top) to colour2 (bottom);
                // colour2 alpha 0 means flat.
                if (col2.a > 0.0) {
                    let v = clamp((p.y - lo.y) / max(hi.y - lo.y, 1.0), 0.0, 1.0);
                    fill = mix(col, col2, v);
                }
            } else {
                // A bar: colour left of the fill, colour2 right of it.
                // The fill's end anti-aliased like the box's edges.
                let edge = lo.x + (hi.x - lo.x) * f(b, 13u);
                fill = mix(col2, col, clamp(edge - p.x + 0.5, 0.0, 1.0));
            }
            c = over(c, fill.rgb, fill.a * cover);
            // A border `bw` wide inside the edge, in word 12's colour.
            let bw = f(b, 8u);
            if (bw > 0.0) {
                let bc = unpack(prims[b + 12u]);
                let inner = clamp(0.5 - (-d - bw), 0.0, 1.0);
                c = over(c, bc.rgb, bc.a * cover * inner);
            }
        } else if (kind == SHADOW) {
            // A soft shadow: the rounded box blurred `soft` pixels.
            let soft = max(f(b, 9u), 0.5);
            let d = sd_rrect(p, ctr, hs, r);
            let a = col.a * (1.0 - smoothstep(-soft, soft, d));
            c = over(c, col.rgb, a);
        } else if (kind == RING) {
            // A ring `bw` wide at the box's edge (a progress or cooldown
            // sweep when fill < 1: the part past the fill's angle is skipped).
            let d = sd_rrect(p, ctr, hs, r);
            let bw = f(b, 8u);
            let cover = clamp(0.5 - abs(d + bw * 0.5) + bw * 0.5, 0.0, 1.0);
            let q = p - ctr;
            let ang = fract(atan2(q.x, -q.y) / 6.2831853 + 1.0);
            if (ang > f(b, 13u)) { continue; }
            c = over(c, col.rgb, col.a * cover);
        } else if (kind == PLANET) {
            // Word 10 the world type, word 11 the seed, word 13 greys it
            // as a still's.
            let rad = hs.x;
            let q = (p - ctr) / max(rad, 1.0);
            let cover = clamp(0.5 - (length(p - ctr) - rad), 0.0, 1.0);
            if (cover <= 0.0) { continue; }
            var fill = planet_rgb(q / max(length(q), 1.0), prims[b + 10u], prims[b + 11u]);
            let g = f(b, 13u);
            fill = mix(fill, vec3<f32>(dot(fill, vec3<f32>(0.299, 0.587, 0.114)) * 0.55), g);
            c = over(c, fill, col.a * cover);
        } else if (kind == GOO) {
            // Word 13 the body's share of the track, 8 its most's, 9 the
            // cut's heat, 10 the time, 11 the flow (canvas.rs `goo`).
            c = goo_px(c, p, lo, hi, r, f(b, 13u), f(b, 8u), f(b, 9u), f(b, 10u), f(b, 11u));
        } else if (kind == PICTURE) {
            // A still from the sheet, scaled to the box with a bilinear
            // read kept inside its cell, the box's corners rounded. Fill
            // (word 13) greys it: the colour drained toward its own
            // brightness and dimmed (a slime not yet met).
            let d = sd_rrect(p, ctr, hs, r);
            let cover = clamp(0.5 - d, 0.0, 1.0);
            if (cover <= 0.0) { continue; }
            var fill = vec3<f32>(0.08, 0.09, 0.1);
            if (U.still_w > 0u) {
                let o = vec2<u32>(prims[b + 10u] & 65535u, prims[b + 10u] >> 16u);
                let sz = vec2<u32>(prims[b + 11u] & 65535u, prims[b + 11u] >> 16u);
                let st = (p - lo) / max(hi - lo, vec2<f32>(1.0)) * vec2<f32>(sz) - vec2<f32>(0.5);
                let top = vec2<f32>(sz) - vec2<f32>(1.0);
                let s0 = clamp(st, vec2<f32>(0.0), top);
                let i0 = vec2<u32>(floor(s0));
                let i1 = min(i0 + vec2<u32>(1u), vec2<u32>(top));
                let fr = s0 - floor(s0);
                let a = mix(still_texel(o.x + i0.x, o.y + i0.y), still_texel(o.x + i1.x, o.y + i0.y), fr.x);
                let bb = mix(still_texel(o.x + i0.x, o.y + i1.y), still_texel(o.x + i1.x, o.y + i1.y), fr.x);
                fill = mix(a, bb, fr.y);
            }
            let g = f(b, 13u);
            let luma = dot(fill, vec3<f32>(0.299, 0.587, 0.114));
            fill = mix(fill, vec3<f32>(luma * 0.55), g);
            c = over(c, fill, col.a * cover);
        } else if (kind == MASK) {
            // Atlas coverage at whole pixels (glyphs and icons are placed on
            // the pixel grid), tinted.
            if (p.x < lo.x || p.y < lo.y || p.x >= hi.x || p.y >= hi.y) { continue; }
            let u = prims[b + 10u] + u32(p.x - lo.x);
            let v = prims[b + 11u] + u32(p.y - lo.y);
            let a = texel(u, v) * col.a;
            c = over(c, col.rgb, a);
        }
    }
    out[i] = pack(c);
}
