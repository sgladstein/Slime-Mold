//! **The look's ground field**: what the ground is in each cell, for the
//! view's shading (`view.wgsl`, *The look*). One `u32` a fine cell: byte 0
//! the kind, byte 1 a value 0-255 where the kind is graded (a wall's share
//! of its health, a crystal's share of its charge). The view takes the
//! cell's height, colour and glow from these, so a wall sinks and dims as
//! the mould wears it and a crystal shrinks and dims as it drains: the
//! picture is the data (owner, 2026-11-09/10), not art laid on top.
//!
//! Byte 0's high nibble is the soil kind (`Fields::soil`, 2026-11-11, the
//! maps thread): sand, clay and barren ground each change the mould, so
//! each is its own ground in the picture. The kind is byte 0's low nibble.
//!
//! Byte 2 is depth: how far a crystal cell is inside its crystal, 0 at
//! the rim to 255 at the deepest cell (the shape, so a crystal stands as
//! a cone its charge tall; `ground` works it out).
//!
//! Byte 3 is the land's elevation's high byte, from the map
//! (`Fields::elev`, 16 bits for 0 to `ELEV_FULL` fine cells; 0 where a
//! map has none), and byte 2 its low byte on every cell but a crystal's,
//! a wall's or door's and water's, whose byte 2 is their own (`land_bits`;
//! water's is the river's current, which lies level anyway): the
//! view raises the ground, and everything on it, by it and colours bare
//! ground from damp low loam to dry high soil, so the land reads as
//! terrain lit like the mould. Added 2026-11-11 after the owner saw bare
//! ground as "just black background" (19:29Z): before, bare agar took the
//! engine's near-black frame colour, flat. Maps left it 0 until the
//! simulation used height (no drawn-only relief; the Larder thread,
//! 19:33Z). The level generator fills it since the planet review
//! (2026-12-04; the owner's card at 07:00Z chose height that changes play,
//! which the slime's and the squad's rules build on). 8 bits of a range
//! wide enough for highlands left a gentle slope in steps a tenth of a
//! cell tall, which the shading's normals show as bands.
//!
//! The game fills it from its own fields every frame something changes
//! (the Larder world's `BigDish::{agar, rock, wet, wall, wall_health,
//! charge, pile_of}`, PR #64); the sandbox fills it from the dish's agar
//! and piles.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ground {
    Agar = 0,
    Wet = 1,
    Rock = 2,
    Wall = 3,
    Rubble = 4,
    Crystal = 5,
    /// A door's wall cell (the Larder world's `Game::doors`): a wall to the
    /// slime and to shots, ground to soldiers. Its value is its health, as
    /// a wall's. Hard terrain, drawn as a gate (walls thread, 11-16).
    Door = 6,
}

/// One cell's code: `value` 0-1 (clamped).
pub fn code(kind: Ground, value: f32) -> u32 {
    kind as u32 | ((value.clamp(0.0, 1.0) * 255.0).round() as u32) << 8
}

/// The world's own fields, a value a fine cell (index y * w + x); an empty
/// slice is a feature that is off.
#[derive(Default)]
pub struct Fields<'a> {
    pub agar: &'a [bool],
    pub rock: &'a [bool],
    pub wet: &'a [bool],
    pub wall: &'a [bool],
    /// Each wall cell's share of its full health (empty: walls can't break).
    pub wall_share: &'a [f32],
    /// Which crystal a cell belongs to (index + 1, 0 none).
    pub crystal: &'a [u16],
    /// Each crystal cell's share of its full charge (empty: crystals full).
    pub charge_share: &'a [f32],
    /// The land's elevation a cell, 0-65535 for 0 to `ELEV_FULL` fine
    /// cells (`BigDish::elev`; empty: flat).
    pub elev: &'a [u16],
    /// Rock's own rise over the land a cell, in `elev`'s units
    /// (`BigDish::crag`; empty: every rock the old slab, `SLAB`). It goes
    /// in a rock cell's byte 1 (`rise_byte`), which rock used for nothing.
    pub crag: &'a [u16],
    /// Scree on open ground a cell (`BigDish::scree`, 0-255; empty: none),
    /// in open ground's byte 1, which it used for nothing: the view lays
    /// gravel and stones over the ground by it (`view.wgsl`'s `foot_scree`).
    pub scree: &'a [u8],
    /// The soil kind a cell (`BigDish::soil`: 1 sand, 2 clay, 3 barren; empty
    /// or 0 plain), in byte 0's high nibble: the view draws each kind as its
    /// own ground under the mould.
    pub soil: &'a [u8],
    /// Each crystal cell's depth (`crystal_depth` of `crystal`), worked
    /// out once by a caller whose crystals keep their cells; empty: worked
    /// out here every call. It is most of `ground`'s cost (the Larder
    /// world, 2026-11-12: 3.9-6.1 ms a rebuild on the cloud CPU).
    pub depth: &'a [u8],
}

/// The ground field for a `w`-wide world of `cells` cells. Off the agar
/// and not a wall is rock (the rim of a dish is rock too).
pub fn ground(w: usize, cells: usize, f: &Fields) -> Vec<u32> {
    let depth = if f.depth.len() == cells { f.depth.to_vec() } else { crystal_depth(w, cells, f.crystal) };
    (0..cells).map(|i| cell(f, i, depth[i])).collect()
}

/// One cell of `ground`, with its crystal depth `depth` (no `FAR` mark):
/// Larder World rebuilds the cells a new wall covers with it alone.
pub fn cell(f: &Fields, i: usize, depth: u8) -> u32 {
    let at = |v: &[bool], i: usize| v.get(i).copied().unwrap_or(false);
    let c = if at(f.wall, i) {
        code(Ground::Wall, f.wall_share.get(i).copied().unwrap_or(1.0))
    } else if f.crystal.get(i).copied().unwrap_or(0) > 0 {
        code(Ground::Crystal, f.charge_share.get(i).copied().unwrap_or(1.0))
    } else if at(f.rock, i) || (!f.agar.is_empty() && !at(f.agar, i)) {
        Ground::Rock as u32 | rise_byte(f, i) << 8
    } else if at(f.wet, i) {
        code(Ground::Wet, 1.0)
    } else {
        Ground::Agar as u32 | (f.scree.get(i).copied().unwrap_or(0) as u32) << 8
    };
    let land = land_bits(f.elev.get(i).copied().unwrap_or(0), matches!(c & 15, 1 | 3 | 5 | 6));
    c | (depth as u32) << 16 | land | ((f.soil.get(i).copied().unwrap_or(0) & 7) as u32) << 4
}

/// A rock cell's rise over the land (fine cells) as `view.wgsl` reads it
/// from its byte 1: `RISE_STEP` a fine cell, so 255 is a crag about 32
/// fine cells tall. With no crags (`Fields::crag` empty: the designed
/// maps, the range box) every rock is the 3-cell slab it always was.
pub const RISE_STEP: f32 = 8.0;
pub const SLAB: f32 = 3.0;
fn rise_byte(f: &Fields, i: usize) -> u32 {
    let rise = if f.crag.is_empty() { SLAB } else { f.crag.get(i).copied().unwrap_or(0) as f32 / 65535.0 * ELEV_FULL };
    (rise * RISE_STEP).round().clamp(0.0, 255.0) as u32
}

/// The fine cells of height `Fields::elev`'s 65535 stands for: the view's
/// `ELEV_FULL` (`view.wgsl`). A highland ridge stands about 24 of them.
pub const ELEV_FULL: f32 = 64.0;

/// A cell's elevation `elev` in its code's bytes 3 (high) and 2 (low),
/// the low byte left out where byte 2 is the cell's own (`own`: a
/// crystal's depth, a wall's or door's Harden level and direction, the
/// water's current).
pub fn land_bits(elev: u16, own: bool) -> u32 {
    ((elev >> 8) as u32) << 24 | if own { 0 } else { ((elev & 255) as u32) << 16 }
}

/// Byte 0's top bit: no hard terrain (rock, wall, rubble, or the world's
/// edge) within `FAR_REACH` cells (`mark_far`). The view draws rock, walls
/// and rubble at the screen pixel from a smooth field of the 4 x 4 cells
/// round each point (`view.wgsl`, *Hard terrain*), which doubled the look's
/// cost on llvmpipe (GPU tail 37 to 79 ms a frame at 1280 x 800,
/// 2026-11-14) when every pixel worked it out; with the bit, a pixel far
/// from terrain reads one cell and skips it. A caller that never marks
/// still draws right, only slower. The soil kind keeps bits 4-6.
pub const FAR: u32 = 1 << 7;
/// The terrain field's reach: its spline (2 cells), the edge's box (0.75)
/// and the shadow's offset (1.2), rounded up.
pub const FAR_REACH: usize = 4;

/// Sets `FAR` on each cell with no rock, wall or rubble within `FAR_REACH`
/// cells (a square), and clears it elsewhere; the world's edge counts as
/// rock. Call it last, after any kind is changed by hand (Larder World's
/// rubble). Two running-count passes, so it costs the cells, not the reach.
pub fn mark_far(w: usize, codes: &mut [u32]) {
    if w == 0 {
        return;
    }
    let h = codes.len() / w;
    let r = FAR_REACH;
    let hard = |c: u32| matches!(c & 15, 2..=4 | 6);
    // Rows: how many hard cells within r along x (off the row counts).
    let mut rows = vec![0u32; w * h];
    for y in 0..h {
        let row = &codes[y * w..(y + 1) * w];
        let at = |x: isize| -> u32 { if x < 0 || x >= w as isize { 1 } else { hard(row[x as usize]) as u32 } };
        let mut n: u32 = (-(r as isize)..=r as isize).map(at).sum();
        for x in 0..w {
            rows[y * w + x] = n;
            n = n + at(x as isize + r as isize + 1) - at(x as isize - r as isize);
        }
    }
    // Columns of the row counts.
    for x in 0..w {
        let at = |y: isize| -> u32 { if y < 0 || y >= h as isize { 1 } else { rows[y as usize * w + x] } };
        let mut n: u32 = (-(r as isize)..=r as isize).map(at).sum();
        for y in 0..h {
            let c = &mut codes[y * w + x];
            *c = if n == 0 { *c | FAR } else { *c & !FAR };
            n = n + at(y as isize + r as isize + 1) - at(y as isize - r as isize);
        }
    }
}

/// `mark_far` for the cells in columns `x0..x1` and rows `y0..y1` only,
/// as `mark_far` over the whole world would set them: a new wall changes
/// the mark within `FAR_REACH` of its cells, so Larder World re-marks a box
/// round it instead of the world (the technical lead, 2026-11-14: a whole
/// rebuild at 6x a planet's area is the 25-32 ms hitch the timed refresh
/// lost). Counts over the box grown by the reach, so it costs the box.
pub fn mark_far_box(w: usize, codes: &mut [u32], (x0, x1): (usize, usize), (y0, y1): (usize, usize)) {
    if w == 0 {
        return;
    }
    let h = codes.len() / w;
    let (x1, y1) = (x1.min(w), y1.min(h));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let r = FAR_REACH as isize;
    // Hard cells (the world's edge too) over the box grown by r, summed
    // from the top left: `sum` is (bw + 1) x (bh + 1).
    let (gx0, gy0) = (x0 as isize - r, y0 as isize - r);
    let (bw, bh) = ((x1 - x0) as isize + 2 * r, (y1 - y0) as isize + 2 * r);
    let hard = |x: isize, y: isize| -> u32 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            1
        } else {
            matches!(codes[y as usize * w + x as usize] & 15, 2..=4 | 6) as u32
        }
    };
    let stride = (bw + 1) as usize;
    let mut sum = vec![0u32; stride * (bh + 1) as usize];
    for y in 0..bh {
        let mut row = 0;
        for x in 0..bw {
            row += hard(gx0 + x, gy0 + y);
            sum[(y + 1) as usize * stride + (x + 1) as usize] = sum[y as usize * stride + (x + 1) as usize] + row;
        }
    }
    // The square of side 2r + 1 round each box cell, in grown-box terms.
    let side = (2 * r + 1) as usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let (ax, ay) = (x - x0, y - y0);
            let n = sum[(ay + side) * stride + ax + side] + sum[ay * stride + ax] - sum[ay * stride + ax + side] - sum[(ay + side) * stride + ax];
            let c = &mut codes[y * w + x];
            *c = if n == 0 { *c | FAR } else { *c & !FAR };
        }
    }
}

/// Where a shot along a line ends (`first_hit`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shot {
    /// It met mould first, at this point (fine cells): cut there.
    Mould(f32, f32),
    /// It met something that stops it (rock) first, at this point.
    Stopped(f32, f32),
    /// Nothing on the way: it flies to the line's end.
    Clear,
}

/// A shot from `from` to `to` (fine cells) on a `w` x `h` world, marched
/// in half-cell steps from the muzzle: the first cell where `mould(i)` is
/// true ends it (the owner, 2026-11-11 16:48Z: "Gun fire should hit the
/// first slime in its path"), and so does the first where `stops(i)` is
/// (rock; the Larder thread lets shots pass over player walls for now). A
/// game passes its own tests, such as the engine's look thickness over a
/// threshold; the cut itself is `Engine::set_hits` at the point.
pub fn first_hit(w: usize, h: usize, from: (f32, f32), to: (f32, f32), mould: impl Fn(usize) -> bool, stops: impl Fn(usize) -> bool) -> Shot {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let n = ((dx.hypot(dy)) * 2.0).ceil().max(1.0) as usize;
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let (x, y) = (from.0 + dx * t, from.1 + dy * t);
        if x < 0.0 || y < 0.0 || x >= w as f32 || y >= h as f32 {
            return Shot::Stopped(x.clamp(0.0, w as f32), y.clamp(0.0, h as f32));
        }
        let i = y as usize * w + x as usize;
        if stops(i) {
            return Shot::Stopped(x, y);
        }
        if mould(i) {
            return Shot::Mould(x, y);
        }
    }
    Shot::Clear
}

/// The dish's piles as crystals (pile index + 1 a fine cell, in a
/// pointy-top hexagon of circumradius `pile_r` round each pile, on the
/// agar): the sandbox's crystals until the Larder world's own `pile_of`
/// reaches the GPU. The owner, 2026-11-11 16:48Z: "The crystals should have
/// hexagonal outline, not circle"; the Larder thread makes the same hexagon
/// the crystal's footprint in the simulation (PR #64). In the sandbox the
/// food the engine lays is still the pile's disc round it.
pub fn dish_crystals(d: &crate::mould::big::BigDish) -> Vec<u16> {
    let (w, h) = (d.w, d.h);
    let sc = d.p.scale as f32;
    let r = d.p.pile_r * sc;
    let mut crystal = vec![0u16; w * h];
    for (k, &(px, py)) in d.piles.iter().enumerate() {
        let (px, py) = (px * sc, py * sc);
        for y in (py - r).max(0.0) as usize..((py + r).max(0.0) as usize).min(h) {
            for x in (px - r).max(0.0) as usize..((px + r).max(0.0) as usize).min(w) {
                let (dx, dy) = ((x as f32 + 0.5 - px).abs(), (y as f32 + 0.5 - py).abs());
                if dx <= r * 3f32.sqrt() / 2.0 && dy <= r - dx / 3f32.sqrt() && d.agar[y * w + x] {
                    crystal[y * w + x] = k as u16 + 1;
                }
            }
        }
    }
    crystal
}

/// A ground buffer on the GPU from codes (`ground`), for `View::set_look`.
pub fn ground_buffer(device: &pixels::wgpu::Device, queue: &pixels::wgpu::Queue, codes: &[u32]) -> pixels::wgpu::Buffer {
    use pixels::wgpu;
    crate::gpu::note_bytes((codes.len() * 4).max(16) as u64);
    let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ground"), size: (codes.len() * 4).max(16) as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&b, 0, &crate::gpu::u32_bytes(codes));
    b
}

/// Each crystal cell's depth inside its crystal (the distance to the
/// nearest cell that is not of the same crystal), scaled so each crystal's
/// deepest cell is 255; 0 outside crystals. Exact distances to each
/// crystal's rim cells, so a round crystal stands as a round cone.
pub fn crystal_depth(w: usize, cells: usize, crystal: &[u16]) -> Vec<u8> {
    let mut out = vec![0u8; cells];
    if crystal.is_empty() || w == 0 {
        return out;
    }
    let h = cells / w;
    let piles = crystal.iter().copied().max().unwrap_or(0) as usize;
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); piles + 1];
    let mut rims: Vec<Vec<(f32, f32)>> = vec![Vec::new(); piles + 1];
    for i in 0..cells.min(crystal.len()) {
        let k = crystal[i] as usize;
        if k == 0 {
            continue;
        }
        members[k].push(i);
        let (x, y) = (i % w, i / w);
        let same = |xx: usize, yy: usize| crystal.get(yy * w + xx).copied() == Some(k as u16);
        if x == 0 || y == 0 || x + 1 == w || y + 1 == h || !same(x - 1, y) || !same(x + 1, y) || !same(x, y - 1) || !same(x, y + 1) {
            rims[k].push((x as f32, y as f32));
        }
    }
    for k in 1..=piles {
        let d: Vec<f32> = members[k]
            .iter()
            .map(|&i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                rims[k].iter().map(|&(rx, ry)| (rx - x).hypot(ry - y)).fold(f32::MAX, f32::min) + 1.0
            })
            .collect();
        let top = d.iter().cloned().fold(1.0f32, f32::max);
        for (&i, v) in members[k].iter().zip(d) {
            out[i] = (v / top * 255.0).round() as u8;
        }
    }
    out
}

/// The box's half-side, in cells, `river_flow` reads a water cell's
/// shape over: wider than the widest river (levelgen's rivers are 44 to 56
/// cells across), so along a river the box holds a long band of water and
/// across a pond or a lake a round patch.
const FLOW_REACH: i64 = 56;

/// The way a river runs and how fast, a byte a water cell, for the view's
/// moving surface (`view.wgsl`, `flow_at`; Scott, 12-04: "could water be
/// moving? (in a river)"); 0 on still water and off it. The low 5 bits
/// are the way, in 32nds of a turn, the top 3 the speed, 1 to 7 sevenths
/// of the view's full current. It goes in the ground's byte 2, which only
/// a crystal and a wall use (`ground`'s `depth`), so the view reads it with
/// the cell's kind and needs no buffer of its own.
///
/// The current is drawn, not simulated (it bends the 11-09 "no drawn-only
/// effects" ruling at Scott's own ask): it is worked out once a map from
/// the water's shape. Over a box `FLOW_REACH` round each water cell, the
/// water cells' second moments give the long axis and how long and thin
/// the water there is: a river runs along it, a pond or a lake (round in
/// the box) is still, and a narrow run (a stream, a river's neck) runs
/// faster than a broad one. The axis has no way along it, so the ways are
/// chosen by growing out from each body's strongest current, each cell
/// taking the way nearer its neighbour's (a widest-first spanning tree,
/// so where two growths meet, which is where they disagree, the water is
/// slowest), and then every body turned to run the way most of the map's
/// water runs. When real height lands, the way can come from downhill.
pub fn river_flow(w: usize, wet: &[bool]) -> Vec<u8> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let cells = wet.len();
    if w == 0 || cells == 0 {
        return vec![0; cells];
    }
    let h = cells / w;
    // Summed-area tables of the water cells' 1, x, y, x², y², xy (exact in
    // i64: a 2048 x 2048 map sums to under 2^45).
    let (sw, sh) = (w + 1, h + 1);
    let mut sat = vec![[0i64; 6]; sw * sh];
    for y in 0..h {
        let mut row = [0i64; 6];
        for x in 0..w {
            if wet[y * w + x] {
                let (xi, yi) = (x as i64, y as i64);
                for (r, v) in row.iter_mut().zip([1, xi, yi, xi * xi, yi * yi, xi * yi]) {
                    *r += v;
                }
            }
            let up = sat[y * sw + x + 1];
            let s = &mut sat[(y + 1) * sw + x + 1];
            for k in 0..6 {
                s[k] = up[k] + row[k];
            }
        }
    }
    // Per water cell: its axis (a unit vector), its strength (0-1, how
    // long and thin the water round it is) and its speed (0-1).
    let mut axis = vec![(0.0f32, 0.0f32); cells];
    let mut strength = vec![0.0f32; cells];
    let mut speed = vec![0.0f32; cells];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !wet[i] {
                continue;
            }
            let x0 = (x as i64 - FLOW_REACH).max(0) as usize;
            let x1 = (x as i64 + FLOW_REACH + 1).min(w as i64) as usize;
            let y0 = (y as i64 - FLOW_REACH).max(0) as usize;
            let y1 = (y as i64 + FLOW_REACH + 1).min(h as i64) as usize;
            let mut m = [0f64; 6];
            for (k, v) in m.iter_mut().enumerate() {
                *v = (sat[y1 * sw + x1][k] - sat[y0 * sw + x1][k] - sat[y1 * sw + x0][k] + sat[y0 * sw + x0][k]) as f64;
            }
            let n = m[0].max(1.0);
            let (mx, my) = (m[1] / n, m[2] / n);
            let cxx = m[3] / n - mx * mx;
            let cyy = m[4] / n - my * my;
            let cxy = m[5] / n - mx * my;
            let tr = cxx + cyy;
            if tr <= 1e-6 {
                continue;
            }
            let root = ((cxx - cyy) * (cxx - cyy) + 4.0 * cxy * cxy).sqrt();
            let aniso = (root / tr) as f32;
            let across = ((tr - root) * 0.5).max(0.0);
            // The band's width across: a uniform band of width b has b²/12.
            let width = (12.0 * across).sqrt() as f32;
            let th = 0.5 * (2.0 * cxy).atan2(cxx - cyy);
            axis[i] = (th.cos() as f32, th.sin() as f32);
            let t = ((aniso - 0.35) / 0.35).clamp(0.0, 1.0);
            strength[i] = t * t * (3.0 - 2.0 * t);
            // Narrower runs faster: a 50-cell river at 0.8 of full, a
            // 20-cell stream at full.
            speed[i] = strength[i] * (40.0 / width.max(1.0)).clamp(0.5, 1.0);
        }
    }
    // The ways: widest-first growth from each body's strongest cell.
    let key = |s: f32| (s * 65535.0) as u32;
    let mut order: Vec<usize> = (0..cells).filter(|&i| wet[i]).collect();
    order.sort_by_key(|&i| Reverse(key(strength[i])));
    let mut dir = vec![(0.0f32, 0.0f32); cells];
    let mut done = vec![false; cells];
    let mut body = vec![u32::MAX; cells];
    let mut bodies: Vec<(f32, f32)> = Vec::new();
    let mut heap: BinaryHeap<(u32, usize, usize)> = BinaryHeap::new();
    for &seed in &order {
        if done[seed] {
            continue;
        }
        let b = bodies.len() as u32;
        bodies.push((0.0, 0.0));
        heap.push((key(strength[seed]), seed, seed));
        while let Some((_, i, from)) = heap.pop() {
            if done[i] {
                continue;
            }
            done[i] = true;
            body[i] = b;
            let (ax, ay) = axis[i];
            let (fx, fy) = if from == i { (ax, ay) } else { dir[from] };
            dir[i] = if ax * fx + ay * fy < 0.0 { (-ax, -ay) } else { (ax, ay) };
            let (x, y) = (i % w, i / w);
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if nx < w && ny < h {
                    let j = ny * w + nx;
                    if wet[j] && !done[j] {
                        heap.push((key(strength[j]), j, i));
                    }
                }
            }
        }
    }
    // Every body the way most of the map's water runs: the strength-weighted
    // mean axis (doubled angles, so the axis' two ways agree), pointed down
    // the screen, or right where it lies across.
    let (mut c2, mut s2) = (0.0f64, 0.0f64);
    for i in 0..cells {
        if wet[i] {
            let (ax, ay) = axis[i];
            let wgt = strength[i] as f64;
            c2 += wgt * (ax * ax - ay * ay) as f64;
            s2 += wgt * (2.0 * ax * ay) as f64;
        }
    }
    let th = 0.5 * s2.atan2(c2);
    let (mut rx, mut ry) = (th.cos() as f32, th.sin() as f32);
    if ry < -1e-3 || (ry.abs() <= 1e-3 && rx < 0.0) {
        (rx, ry) = (-rx, -ry);
    }
    for i in 0..cells {
        if body[i] != u32::MAX {
            let s = strength[i];
            let b = &mut bodies[body[i] as usize];
            b.0 += dir[i].0 * s;
            b.1 += dir[i].1 * s;
        }
    }
    let mut out = vec![0u8; cells];
    for i in 0..cells {
        if body[i] == u32::MAX {
            continue;
        }
        let b = bodies[body[i] as usize];
        let flip = b.0 * rx + b.1 * ry < 0.0;
        let (dx, dy) = if flip { (-dir[i].0, -dir[i].1) } else { dir[i] };
        let level = (speed[i] * 7.0).round() as u8;
        if level == 0 {
            continue;
        }
        let way = ((dy.atan2(dx) / std::f32::consts::TAU * 32.0).round() as i32).rem_euclid(32) as u8;
        out[i] = level.min(7) << 5 | way;
    }
    out
}

/// `river_flow` laid into the ground's byte 2 (`ground`'s `depth`) on the
/// water cells, which no crystal holds.
pub fn add_flow(w: usize, wet: &[bool], crystal: &[u16], depth: &mut [u8]) {
    let flow = river_flow(w, wet);
    for (i, d) in depth.iter_mut().enumerate() {
        if flow.get(i).copied().unwrap_or(0) != 0 && crystal.get(i).copied().unwrap_or(0) == 0 {
            *d = flow[i];
        }
    }
}

#[cfg(test)]
mod tests {

    /// The land's 16 bits go in bytes 3 and 2 (2026-12-04), byte 2 left to
    /// a crystal's depth, a wall's or door's level and water's current.
    #[test]
    fn elevation_keeps_byte_2_where_it_is_the_cells_own() {
        let elev = [0x1234u16; 4];
        let agar = [true; 4];
        let wet = [false, true, false, false];
        let crystal = [0u16, 0, 1, 0];
        let wall = [false, false, false, true];
        let depth = [0u8, 0x77, 0x55, 0];
        let f = Fields { agar: &agar, wet: &wet, crystal: &crystal, wall: &wall, elev: &elev, ..Default::default() };
        let c: Vec<u32> = (0..4).map(|i| cell(&f, i, depth[i])).collect();
        assert_eq!(c[0] >> 16, 0x1234, "plain ground: both bytes");
        assert_eq!(c[1] >> 16, 0x1277, "water: its own byte 2 (the current)");
        assert_eq!(c[2] >> 16, 0x1255, "a crystal: its depth");
        assert_eq!(c[3] >> 16, 0x1200, "a wall: byte 2 left for its level");
    }
    use super::*;

    #[test]
    fn soil_sits_in_the_high_nibble_of_the_kind_byte() {
        let soil = [0u8, 1, 2, 3];
        let wet = [false, false, false, true];
        let g = ground(4, 4, &Fields { soil: &soil, wet: &wet, ..Default::default() });
        assert_eq!(g, vec![0, 1 << 4, 2 << 4, 1 | 255 << 8 | 3 << 4]);
        assert!(g.iter().all(|c| c & 15 <= Ground::Crystal as u32), "the kind stays in the low nibble");
    }

    #[test]
    fn kinds_and_values_pack_into_the_low_bytes() {
        assert_eq!(code(Ground::Crystal, 1.0), 5 | 255 << 8);
        assert_eq!(code(Ground::Wall, 0.5), 3 | 128 << 8);
        let agar = [true, false, true, true, true];
        let wall = [false, true, false, false, false];
        let share = [1.0, 0.25, 1.0, 1.0, 1.0];
        let crystal = [0u16, 0, 1, 0, 0];
        let wet = [false, false, false, false, true];
        let g = ground(5, 5, &Fields { agar: &agar, wall: &wall, wall_share: &share, crystal: &crystal, wet: &wet, ..Default::default() });
        assert_eq!(g, vec![0, 3 | 64 << 8, 5 | 255 << 8 | 255 << 16, 0, 1 | 255 << 8], "a lone crystal cell is its own deepest");
    }

    #[test]
    fn a_shot_stops_at_the_first_mould_or_rock_on_its_line() {
        let (w, h) = (20, 3);
        // Mould at x 8 and 14, rock at x 11, on row 1.
        let mould = |i: usize| i == 20 + 8 || i == 20 + 14;
        let rock = |i: usize| i == 20 + 11;
        match first_hit(w, h, (1.5, 1.5), (18.5, 1.5), mould, rock) {
            Shot::Mould(x, _) => assert!((8.0..9.0).contains(&x), "first mould, not the thicker one behind: {x}"),
            s => panic!("{s:?}"),
        }
        match first_hit(w, h, (18.5, 1.5), (9.5, 1.5), |i| i == 20 + 8, rock) {
            Shot::Stopped(x, _) => assert!((11.0..12.0).contains(&x)),
            s => panic!("{s:?}"),
        }
        assert_eq!(first_hit(w, h, (1.5, 0.5), (18.5, 0.5), mould, rock), Shot::Clear);
    }

    #[test]
    fn far_marks_only_cells_with_no_terrain_in_reach() {
        let (w, h) = (24, 20);
        let mut codes = vec![0u32; w * h];
        codes[10 * w + 12] = code(Ground::Wall, 1.0);
        mark_far(w, &mut codes);
        let far = |c: &[u32], x: usize, y: usize| c[y * w + x] & FAR != 0;
        // The world's edge counts as rock; the wall at (12, 10) reaches 4.
        assert!(!far(&codes, 3, 10) && !far(&codes, 12, 3) && far(&codes, 4, 10) && far(&codes, 12, 4) && far(&codes, 7, 10));
        assert!(!far(&codes, 8, 10) && !far(&codes, 16, 14) && far(&codes, 17, 10) && far(&codes, 12, 15));
        assert_eq!(codes[10 * w + 12] & 15, Ground::Wall as u32, "the kind is kept");
        // Marking twice changes nothing; a wall gone clears its reach.
        let once = codes.clone();
        mark_far(w, &mut codes);
        assert_eq!(codes, once);
        codes[10 * w + 12] = code(Ground::Agar, 0.0);
        mark_far(w, &mut codes);
        assert!(far(&codes, 12, 10) && far(&codes, 8, 10));
    }

    /// A box re-marked round a changed cell (grown by the reach) gives
    /// what marking the whole world gives, at the world's edges too.
    #[test]
    fn far_in_a_box_matches_far_everywhere() {
        let (w, h) = (37, 29);
        // Scattered rock and walls, from a fixed little generator.
        let mut seed = 12345u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            seed >> 16
        };
        let mut codes: Vec<u32> = (0..w * h).map(|_| if next() % 23 == 0 { code(Ground::Rock, 1.0) } else { code(Ground::Agar, 0.0) }).collect();
        mark_far(w, &mut codes);
        for (x, y, kind) in [(18, 14, Ground::Wall), (1, 2, Ground::Rubble), (35, 27, Ground::Wall), (18, 14, Ground::Agar), (0, 0, Ground::Wet)] {
            let i = y * w + x;
            codes[i] = code(kind, 1.0) | (codes[i] & FAR);
            let r = FAR_REACH;
            mark_far_box(w, &mut codes, (x.saturating_sub(r), x + r + 1), (y.saturating_sub(r), y + r + 1));
            let mut whole = codes.clone();
            mark_far(w, &mut whole);
            assert_eq!(codes, whole, "after ({x}, {y}) became {kind:?}");
        }
    }

    #[test]
    fn a_crystal_is_deepest_in_its_middle() {
        let w = 9;
        let crystal: Vec<u16> = (0..81).map(|i| ((i % w) as i32 - 4).pow(2) + ((i / w) as i32 - 4).pow(2) <= 9).map(|c| c as u16).collect();
        let g = ground(w, 81, &Fields { crystal: &crystal, ..Default::default() });
        let depth = |x: usize, y: usize| (g[y * w + x] >> 16) & 255;
        assert_eq!(depth(4, 4), 255);
        assert!(depth(4, 2) < depth(4, 3) && depth(4, 3) < 255);
        assert_eq!(depth(0, 0), 0);
    }

    #[test]
    fn a_given_depth_draws_the_same_ground() {
        let w = 9;
        let crystal: Vec<u16> = (0..81usize).map(|i| if (i % 9).abs_diff(4) + (i / 9).abs_diff(4) < 4 { 1 } else { 0 }).collect();
        let depth = crystal_depth(w, 81, &crystal);
        let a = ground(w, 81, &Fields { crystal: &crystal, ..Default::default() });
        let b = ground(w, 81, &Fields { crystal: &crystal, depth: &depth, ..Default::default() });
        assert_eq!(a, b);
    }

    #[test]
    fn a_river_runs_along_its_band_and_a_pond_is_still() {
        // A band 30 cells across, top to bottom, and a round pond.
        let (w, h) = (300usize, 300usize);
        let mut wet = vec![false; w * h];
        for y in 0..h {
            for x in 40..70 {
                wet[y * w + x] = true;
            }
        }
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 - 200.0, y as f32 - 150.0);
                if dx * dx + dy * dy < 40.0 * 40.0 {
                    wet[y * w + x] = true;
                }
            }
        }
        let f = river_flow(w, &wet);
        let mid = f[150 * w + 55];
        assert!(mid >> 5 >= 5, "the river runs well: {mid:#x}");
        // Down the screen: a quarter turn, 8 of 32.
        assert_eq!(mid & 31, 8, "along the band, down the screen");
        assert!((20..280).all(|y| f[y * w + 55] & 31 == 8), "one way all along");
        assert_eq!(f[150 * w + 200], 0, "the pond's middle is still");
        assert_eq!(f[10 * w + 10], 0, "dry ground has none");
    }
}
