//! **Wildlife** (Scott 2026-12-05 01:58Z: "let's consider adding fauna in
//! addition to our Flora", warning that "a poor implementation will be
//! worse than no implementation"; 12-08 20:42Z, his card: all three at
//! once). Shell grazers on the grass, small birds roosting in the crowns
//! and foraging on open ground, and fish holding in the rivers' shallows,
//! each reading only what the game has: soldiers, gunfire, the slime's
//! walkers, water and its current, rock, walls, crystals, plants and trees.
//!
//! This is the offline mock-up's agent sim (`Reports/fauna-2026-12-05/`,
//! `raw/fauna.py`, five adversarial reviews) ported to the game. Its rules
//! and numbers are the mock-up's, in its units: an animal cell (`Ground::u`
//! fine cells, one fine cell at the default scale) and game seconds. What
//! the mock-up staged for its films (where the squad would walk, the page's
//! crop) is gone: animals are placed by the ground alone over the whole
//! map, away from the landing.
//!
//! **Tier A** (Scott 2026-12-11 21:42Z: "All tier A ideas", from the
//! exploration `Reports/wildlife-tier-a-2026-12-11/`): the animals also
//! read the slime's biting front (its launch, its holders at their ring,
//! its lunge), the fires burning on the planet and the plants as they
//! are now, the land's height and its water to drink, the squad's quiet
//! walls, and a roost put up by slime hidden under its own crown circles
//! it before it leaves. Still a picture: the game reads none of it.
//!
//! Nothing here touches the game: no rule reads an animal, and the
//! animals draw from their own random numbers, so a game plays the same
//! with them as without. The slime frightens them and never eats them (a
//! slime that feeds on grazers is a balance change for the Enemy lane and
//! the owner). The window steps them by game time and draws them as marks
//! (`Shape::Animal`, `view.wgsl`'s `animal_at`).

use std::f32::consts::{PI, TAU};

/// The kinds `Drawn` carries (`view.wgsl`'s `AN_*`).
pub const GRAZER: u8 = 0;
/// The valley's hopper: hops a gait cycle, as drawn and as it moves
/// (`step_grazers`' pace by kind).
const HOP_STRIDES: f32 = 1.5;

/// Each planet's grazer's size against the meadow's shell (Scott 06:33Z,
/// "actual different animals"): the strider 1.2, the bog newt 1.3 (long),
/// the hopper 1.15 (1.0 until the 12-12 review: a speck at zoom 6), the
/// rooter 1.2, the yak 1.3. Its body is about 3 times this its size long,
/// fine cells.
fn body_scale(kin: u8) -> f32 {
    match kin {
        1 => 1.2,
        2 => 1.3,
        3 => 1.15,
        4 => 1.2,
        5 => 1.3,
        _ => 1.0,
    }
}
pub const BIRD: u8 = 1;
pub const FORAGER: u8 = 2;
pub const FISH: u8 = 3;
/// Soaring raptors (2026-12-12, `raptor.rs`).
pub const RAPTOR: u8 = 4;
/// Waders in the shallows (2026-12-12, `wader.rs`).
pub const WADER: u8 = 5;
/// Rock lizards (2026-12-12, `lizard.rs`).
pub const LIZARD: u8 = 6;

mod lizard;
mod raptor;
mod wader;

/// Animal cells a bucket tile each way (soldiers and crowns).
const TILE: f32 = 16.0;
/// The fire field's cells, in animal cells each way.
const FIRE_CELL: f32 = 2.0;
/// Longest step the animals take at once, game seconds (the mock-up's).
const SUB: f32 = 1.0 / 30.0;
/// A bird's drawn length for its size (12-12: the mock-up's 1.45 read
/// as a moth at zoom 9; 1.4 times that).
const BIRD_DRAWN: f32 = 2.0;
/// Most game time stepped in one frame (fast forward, a hitch).
const MOST: f32 = 0.5;

/// The map as the animals need it, given once a map (world = fine cells).
pub struct Ground<'a> {
    pub w: usize,
    pub h: usize,
    /// Fine cells an animal cell, each way (`scale * touch / 3`: 1 at the
    /// default scale 2, where the mock-up's films were made).
    pub u: f32,
    pub wet: &'a [bool],
    pub rock: &'a [bool],
    pub wall: &'a [bool],
    /// Plant density a fine cell (empty: none).
    pub plant: &'a [f32],
    /// `look::river_flow`'s byte a fine cell (empty: no current).
    pub flow: &'a [u8],
    /// Crystals: centre and radius, fine cells.
    pub crystals: &'a [((f32, f32), f32)],
    /// Trees: crown centre and radius, fine cells (`BigDish::trunks`).
    pub trees: &'a [((f32, f32), f32)],
    pub landing: Option<(f32, f32)>,
    /// The land's height a fine cell (`BigDish::elev`: 0-65535 for 0 to
    /// `ELEV`), empty when flat.
    pub elev: &'a [u16],
    /// Deep water a fine cell (`BigDish::deep`; empty: none): no ford
    /// crosses it, as no soldier stands in it.
    pub deep: &'a [bool],
    /// Where the slime starts (its nests), fine cells: animals are not
    /// put where it will be in the first seconds.
    pub nests: &'a [(f32, f32)],
    /// The planet's biome (`levelgen::Biome as u8`): caves (6) and the
    /// core (7) have none.
    pub flora: Option<u8>,
    pub seed: u64,
}

/// The slime as the world's mould grid holds it: walkers in squares of
/// `bin` fine cells, `gw` squares a row.
pub struct SlimeGrid<'a> {
    pub counts: &'a [u32],
    pub gw: usize,
    pub bin: f32,
}

/// A shot leg as `Now` takes it: from, to, fired this step, and who fired.
pub type Shot = ((f32, f32), (f32, f32), bool, u32);
/// A shot in flight: where, heading, fine cells of range left.
pub type Bullet = ((f32, f32), (f32, f32), f32);

/// What the animals see this frame (world = fine cells).
pub struct Now<'a> {
    /// Game seconds.
    pub t: f32,
    /// Every soldier, living or not, in the game's order (its index is
    /// how a soldier is known from frame to frame).
    pub soldiers: &'a [(f32, f32, bool)],
    /// Whether the game stepped since the last frame: `shots` are that
    /// step's (the game keeps one step's shots for several frames).
    pub stepped: bool,
    /// This step's shot legs: from, to, fired this step, and who fired
    /// (a soldier's index, or 100,000 + a turret's).
    pub shots: &'a [Shot],
    /// Shots in flight: where, heading, fine cells of range left.
    pub bullets: &'a [Bullet],
    /// Each tree burnt to a snag, when the world read it again.
    pub bare: Option<&'a [bool]>,
    /// The slime, when it is time to look again.
    pub slime: Option<SlimeGrid<'a>>,
    /// Walls, when they changed.
    pub wall: Option<&'a [bool]>,
    /// The biting front this frame (`World::front_now`), on a planet that
    /// has one.
    pub front: Option<FrontSeen>,
    /// Built turrets standing (world = fine cells): birds keep off walls
    /// near them.
    pub turrets: &'a [(f32, f32)],
    /// Each crystal's charge now, in `Ground::crystals` order (empty when
    /// not read): one the squad drained draws the herds back (12-12).
    pub charge: &'a [f32],
}

/// The biting front as the game reads it each frame (`World::front_now`):
/// its walkers lunging and their centre (world = fine cells), and those
/// holding at their ring.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrontSeen {
    pub lunging: u32,
    pub at: (f32, f32),
    pub holding: u32,
}

/// The land's full height in fine cells (`look::ELEV_FULL`).
const ELEV: f32 = 64.0;

/// How far the front's stirring reaches an animal, animal cells (the
/// review, 12-11: the holders' ring sits about 58 cells from the nearest
/// soldier, so a reach of 70 drove the animals between it and the squad
/// into the squad). Full strength within half of it.
const STIR_R: f32 = 28.0;
/// A square of the front's fields, animal cells each way.
const STIR_SQ: f32 = 8.0;
/// The call's level that says the body fired (launch): it is 1 where a
/// walker fired and spreads through the ripe patch, losing `call_keep` a
/// hop (engine.wgsl, "The call").
const LAUNCH_CALL: f32 = 0.05;
/// Holders summed in a square that make it a hold (the mass settles at
/// about the holders a cell, so 25 is a real knot, not stragglers).
const HOLD_SUM: f32 = 25.0;
/// Walkers lunging that make the lunge's centre a stir.
const LUNGE_MIN: u32 = 30;
/// How long a launch seen stays a fright, game seconds (the call lasts
/// 0.5-3 s; the look comes once a second).
const LAUNCH_KEEP: f32 = 2.5;
/// A ripening muster that turns heads: the square's top at least this,
/// risen `RIPE_RISE` over the last `RIPE_SPAN` seconds (the review: the
/// Drifter's muster sits over its whole home for a minute, so a level
/// alone is true half the game).
const RIPE_AT: f32 = 0.8;
const RIPE_RISE: f32 = 0.03;
const RIPE_SPAN: f32 = 10.0;
/// Heads stay up this long after a ripening is seen.
const RIPE_HOLD: f32 = 5.0;
/// A ripening square this near turns a grazer's head, animal cells. 50
/// at first; the 12-12 films found herds keep 75-127 cells from the
/// muster's top square (they keep off the slime, and the muster sits in
/// its heart), so at 50 no head ever came up in play.
const RIPE_R: f32 = 120.0;
/// A launch is heard: the roosts nearest a fresh launch go up, at most
/// `HEARD_FLOCKS` of them within `LAUNCH_HEAR` cells (12-12). The stir
/// alone (`STIR_R`) never reached a bird in the films: roosts sat 100-280
/// cells from where the body launched.
const LAUNCH_HEAR: f32 = 150.0;
const HEARD_FLOCKS: usize = 2;
/// A cell burning (`plants::Fire` heat, 0-1) that frightens animals.
const HEAT_BURN: f32 = 0.25;
/// Burning ground this near puts a herd to flight, animal cells.
const HEAT_R: f32 = 12.0;
/// A square of the heat look, animal cells each way.
const HEAT_SQ: f32 = 3.0;
/// Banks a thirsty herd walks to, at most this far by passable ground.
const DRINK_R: f32 = 40.0;
/// The wing clatter: at most one this often, game seconds.
const CLATTER_EVERY: f32 = 3.0;
/// Life comes back (12-12, Scott's "brainstorm more behaviours", idea G1):
/// a square of `BACK_SQ` animal cells counts as slimed while the slime
/// covers `BACK_SLIMED` of its cells or more; `BACK_WAIT` to `BACK_SPAN`
/// seconds after the slime last held it, with none within `BACK_CLEAR`
/// now, a calm herd within `BACK_R` walks back onto it, and a flock
/// coming down to feed lands there. A crystal the squad drained (charge
/// at most `DRAINED` of the most seen) draws them the same way, first.
const BACK_SQ: f32 = 8.0;
const BACK_SLIMED: f64 = 3.0;
/// Loose walkers wander everywhere (about 9% of them, planet 1): up to
/// this many within `BACK_CLEAR` do not count as the slime there (the
/// first film, 12-12: a herd's walk back was called off by specks).
const BACK_SPECKS: f32 = 6.0;
/// A walk back is called off when this many walkers are within
/// `BACK_CLEAR` of where it goes: the slime has taken it again.
const BACK_TAKEN: f32 = 20.0;
const BACK_WAIT: f32 = 20.0;
const BACK_SPAN: f32 = 300.0;
/// (The first films, 12-12: from 150 cells off at 2 cells a second, 1 of
/// 25 walks back arrived, the rest called off as the slime's edge came back
/// within 20 of where they went; now 110 off, 3.5 a second, ground 30
/// clear.)
const BACK_CLEAR: f32 = 30.0;
const BACK_R: f32 = 110.0;
/// A herd's members within this of its mean are its core (`herd_core`):
/// they walk back together, strays do not.
const CORE_R: f32 = 40.0;
const DRAINED: f32 = 0.03;
/// A lone piece of slime that birds mob (12-12, idea B1): `PIECE_MIN` to
/// `PIECE_MAX` cells' worth in knots of `PIECE_SQ` squares, none besides
/// within `PIECE_ALONE`, seen at two looks a second apart. A flock of 4
/// or more calm in a crown within `MOB_R` circles it low, at most
/// `MOB_MOST` flocks at once, each once in `MOB_REST` seconds; a soldier
/// within 45 or a shot breaks it off, and 2 s without the piece ends it.
/// (The first film, 12-12: at 3 cells' worth a knot of loose walkers
/// passing a crystal drew a mob that ended within the second; 15 is a
/// piece that shows. In play on planets 1-3, knots of 15-120 with nothing
/// else within 30 cells came up in 2% of the slime looks and with nothing
/// within 15 in 40%: 15 it is.)
const PIECE_SQ: f32 = 4.0;
const PIECE_MIN: f32 = 15.0;
const PIECE_MAX: f32 = 120.0;
const PIECE_ALONE: f32 = 15.0;
const MOB_R: f32 = 90.0;
const MOB_MOST: usize = 2;
const MOB_REST: f32 = 90.0;
/// Into the shell (12-12, idea G5): a grazer the slime touches (within
/// `TUCK_TOUCH`), or one the slime has within `TUCK_NEAR` with no way out
/// (rock, water, the map's edge, slime or soldiers on every line), pulls
/// into its shell and stays still; it comes out a moment after the slime
/// is past `TUCK_CLEAR`, and stays in `TUCK_LEAST` at the least.
const TUCK_TOUCH: f32 = 1.5;
const TUCK_NEAR: f32 = 5.0;
const TUCK_CLEAR: f32 = 6.0;
const TUCK_LEAST: f32 = 3.0;
/// Slime counts as there for `TUCK_*` at this many walkers in the box:
/// a lone speck going by does not put a shell down (the first film, 12-12:
/// 54 tucks in 75 s on planet 1, most at loose walkers).
const TUCK_MASS: f32 = 3.0;
/// Sentinels (idea G2): a herd of `SENT_MIN` or more keeps one member
/// standing watch, head up, on a rise at its edge; it sees soldiers and
/// slime `SENT_REACH` times as far as the rest, and its bolt carries the
/// herd off a beat later. The watch passes on every 15-30 s.
const SENT_MIN: usize = 3;
const SENT_REACH: f32 = 1.35;
/// The alarm between kinds (idea X1): birds frightened up make a herd
/// within `HEADS_R` lift its heads to them; a herd running along the bank
/// puts the fish off; a sentinel's bolt puts up the birds feeding or
/// sitting near it.
const HEADS_R: f32 = 60.0;

/// A place the front stirs (animal cells): how strongly, and its nearest
/// soldier then (an animal nearer the squad than it is is not driven).
#[derive(Clone, Copy, Debug)]
struct Stir {
    x: f32,
    y: f32,
    w: f32,
    sd: f32,
}

/// What a look at the front's muster and call found (`Fauna::front_look`).
pub struct FrontLook {
    launch: Vec<(f32, f32)>,
    /// Each square's top muster, and the squares across and down.
    top: Vec<f32>,
    sq: (usize, usize),
}

/// The holders' knots (`Fauna::hold_look`): centre and holders.
#[derive(Default)]
pub struct HoldLook(Vec<(f32, f32, f32)>);

/// Burning squares' centres (`Fauna::heat_look`).
pub struct HeatLook(Vec<(f32, f32)>);

/// The plants now, smoothed, an animal cell (`Fauna::plant_look`).
pub struct PlantLook(Vec<f32>);

/// The square of `sq` animal cells each fine cell of a `w` x `h` field
/// falls in, for a map of `cells` (`Fauna::cells`); and the squares across
/// and down.
fn squares(w: usize, h: usize, cells: (usize, usize, f32), sq: f32) -> (Vec<u32>, usize, usize) {
    let u = cells.2.max(0.25);
    let (sw, sh) = (((cells.0 as f32 / sq).ceil() as usize).max(1), ((cells.1 as f32 / sq).ceil() as usize).max(1));
    let col: Vec<usize> = (0..w).map(|x| ((((x as f32 + 0.5) / u) / sq) as usize).min(sw - 1)).collect();
    let mut of = Vec::with_capacity(w * h);
    for y in 0..h {
        let r = ((((y as f32 + 0.5) / u) / sq) as usize).min(sh - 1) * sw;
        of.extend(col.iter().map(|&c| (r + c) as u32));
    }
    (of, sw, sh)
}

/// One animal as the window draws it (world = fine cells): see
/// `Marks::animal`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub kind: u8,
    pub at: (f32, f32),
    /// Its size, fine cells (a grazer's shell, a bird's length, a fish's).
    pub size: f32,
    /// How far down the light its shadow falls, fine cells.
    pub shadow: f32,
    pub heading: f32,
    /// Kind's shares, 0-1: see `view.wgsl`'s `animal_at`.
    pub p: [f32; 4],
    /// How much of it shows, 0-1 (a bird dropping into the leaves or
    /// rising out of them).
    pub fade: f32,
    /// A grazer (12-11) or a wader (12-12) in the water: how far down
    /// in it, 0-1, the grazer's eased in and out over a quarter second;
    /// and how wet a grazer's shell still is, 0-1 (it dries over some
    /// seconds out).
    pub wet: f32,
    pub damp: f32,
    /// Which kind of its sort it is (2026-12-12, "improve wildlife
    /// visuals, animation, and variety"): each planet's animals are its
    /// biome's own (`Ground::flora`, 0-5; `view.wgsl`'s `an_kin` for a
    /// grazer, `an_plume` for a bird).
    pub kin: u8,
    /// Its own markings, 0-255: the same animal keeps them all game.
    pub id: u8,
    /// A grazer drawn into its shell, 0-1 (the behaviour thread's tuck;
    /// 0 for every other kind).
    pub tuck: f32,
    /// How hard it is turning, -1 to 1 (toward a larger heading
    /// positive): a walking animal's spine bends into the turn, its head
    /// leading (Scott 12-12 22:02Z; grazers, herons, lizards).
    pub bend: f32,
}

/// An animal's own markings' seed from its place in its list (animals
/// are never removed or reordered, so it holds all game).
fn mark_id(k: usize, salt: u32) -> u8 {
    ((k as u32).wrapping_add(salt).wrapping_mul(2_654_435_761) >> 24) as u8
}

// ------------------------------------------------------------ numbers
#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    fn next(&mut self) -> u64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// A whole number in [lo, hi).
    fn int(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.next() % (hi.max(lo + 1) - lo) as u64) as usize
    }
    fn normal(&mut self) -> f32 {
        let a = self.f().max(1e-7);
        let b = self.f();
        (-2.0 * a.ln()).sqrt() * (TAU * b).cos()
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn hyp(x: f32, y: f32) -> f32 {
    x.hypot(y)
}

fn seg_dist(px: f32, py: f32, l: &Lane) -> f32 {
    let (vx, vy) = (l.b.0 - l.a.0, l.b.1 - l.a.1);
    let l2 = vx * vx + vy * vy;
    let u = if l2 < 1e-9 { 0.0 } else { (((px - l.a.0) * vx + (py - l.a.1) * vy) / l2).clamp(0.0, 1.0) };
    hyp(px - l.a.0 - u * vx, py - l.a.1 - u * vy)
}

/// Exact Euclidean distance from each cell to the nearest `feature` cell,
/// in cells, centre to centre (0 on one; 1,000 with none): scipy's
/// `distance_transform_edt` of the complement, as the mock-up used
/// (Felzenszwalb and Huttenlocher's two passes of lower envelopes).
fn edt(w: usize, h: usize, feature: impl Fn(usize) -> bool) -> Vec<f32> {
    const INF: f64 = 1e18;
    let mut f: Vec<f64> = (0..w * h).map(|i| if feature(i) { 0.0 } else { INF }).collect();
    let n = w.max(h);
    let (mut line, mut out) = (vec![0.0f64; n], vec![0.0f64; n]);
    let (mut v, mut z): (Vec<usize>, Vec<f64>) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let pass = |line: &[f64], out: &mut [f64], v: &mut Vec<usize>, z: &mut Vec<f64>| {
        v.clear();
        z.clear();
        for (q, &fq) in line.iter().enumerate() {
            if fq >= INF {
                continue;
            }
            let hq = fq + (q * q) as f64;
            loop {
                match v.last() {
                    None => {
                        v.push(q);
                        z.push(f64::NEG_INFINITY);
                        break;
                    }
                    Some(&p) => {
                        let s = (hq - (line[p] + (p * p) as f64)) / (2.0 * (q - p) as f64);
                        if s <= *z.last().unwrap() {
                            v.pop();
                            z.pop();
                        } else {
                            v.push(q);
                            z.push(s);
                            break;
                        }
                    }
                }
            }
        }
        if v.is_empty() {
            out.iter_mut().for_each(|o| *o = INF);
            return;
        }
        let mut k = 0;
        for (q, o) in out.iter_mut().enumerate() {
            while k + 1 < v.len() && z[k + 1] <= q as f64 {
                k += 1;
            }
            let p = v[k];
            let d = q as f64 - p as f64;
            *o = d * d + line[p];
        }
    };
    for x in 0..w {
        for y in 0..h {
            line[y] = f[y * w + x];
        }
        pass(&line[..h], &mut out[..h], &mut v, &mut z);
        for y in 0..h {
            f[y * w + x] = out[y];
        }
    }
    for y in 0..h {
        line[..w].copy_from_slice(&f[y * w..y * w + w]);
        pass(&line[..w], &mut out[..w], &mut v, &mut z);
        f[y * w..y * w + w].copy_from_slice(&out[..w]);
    }
    f.iter().map(|&s| if s >= INF * 0.5 { 1e3 } else { (s.sqrt() as f32).min(1e3) }).collect()
}

/// A box blur `r` cells each side, along rows then columns, `passes`
/// times (three of radius 2 come near the mock-up's Gaussian of 3).
/// How far each dry, open cell is from the water's edge walking round
/// rock (8 ways, a diagonal 1.41), out to `most`; infinite past it or with
/// no water. Dijkstra from every dry cell beside the water (the review,
/// 12-11: a straight-line distance pinned herds against cliffs with the
/// river behind them).
fn walk_to_water(w: usize, h: usize, wet: &[bool], rock: &[bool], most: f32) -> Vec<f32> {
    let open = |i: usize| !wet[i] && !rock[i];
    let mut from = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !open(i) {
                continue;
            }
            let by = (x > 0 && wet[i - 1]) || (x + 1 < w && wet[i + 1]) || (y > 0 && wet[i - w]) || (y + 1 < h && wet[i + w]);
            if by {
                from.push(i);
            }
        }
    }
    walk_from(w, h, wet, rock, &from, most)
}

/// How far each cell is from the nearest of `from` by dry, open ground
/// (8-way), out to `most` (beyond: infinite).
fn walk_from(w: usize, h: usize, wet: &[bool], rock: &[bool], from: &[usize], most: f32) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut d = vec![f32::INFINITY; w * h];
    let mut heap = BinaryHeap::new();
    let open = |i: usize| !wet[i] && !rock[i];
    for &i in from {
        if i < w * h && open(i) {
            d[i] = 0.0;
            heap.push(Reverse((0u32, i as u32)));
        }
    }
    const STEPS: [(i32, i32, f32); 8] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (1, -1, 1.414), (-1, 1, 1.414), (-1, -1, 1.414)];
    while let Some(Reverse((dq, i))) = heap.pop() {
        let i = i as usize;
        let di = dq as f32 / 64.0;
        if di > d[i] {
            continue;
        }
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        for &(ox, oy, c) in &STEPS {
            let (nx, ny) = (x + ox, y + oy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            let nd = di + c;
            if nd > most || !open(j) || nd >= d[j] {
                continue;
            }
            d[j] = nd;
            heap.push(Reverse(((nd * 64.0) as u32, j as u32)));
        }
    }
    d
}

fn blur(w: usize, h: usize, v: &[f32], r: usize, passes: usize) -> Vec<f32> {
    let mut a = v.to_vec();
    let mut b = vec![0.0f32; v.len()];
    for _ in 0..passes {
        for y in 0..h {
            for x in 0..w {
                let (x0, x1) = (x.saturating_sub(r), (x + r).min(w - 1));
                let s: f32 = a[y * w + x0..=y * w + x1].iter().sum();
                b[y * w + x] = s / (x1 - x0 + 1) as f32;
            }
        }
        for x in 0..w {
            for y in 0..h {
                let (y0, y1) = (y.saturating_sub(r), (y + r).min(h - 1));
                let mut s = 0.0;
                for yy in y0..=y1 {
                    s += b[yy * w + x];
                }
                a[y * w + x] = s / (y1 - y0 + 1) as f32;
            }
        }
    }
    a
}

// ------------------------------------------------------------- the land
/// The ground in animal cells: water, rock (and walls), plants, the
/// river's current and distances to each.
struct Land {
    w: usize,
    h: usize,
    wet: Vec<bool>,
    rock: Vec<bool>,
    /// Each crystal's centre, animal cells, in `Ground::crystals` order.
    crys_at: Vec<(f32, f32)>,
    /// In the water: distance to its shore. Out of it: to the water.
    d_in: Vec<f32>,
    d_out: Vec<f32>,
    d_rock: Vec<f32>,
    d_crys: Vec<f32>,
    plant_s: Vec<f32>,
    /// The game's current (`look::river_flow`), animal cells a second.
    cur: Vec<(f32, f32)>,
    /// Rock without the walls, so walls can be laid again.
    stone: Vec<bool>,
    /// The plants a cell, until the fish's water is worked out.
    plant: Vec<f32>,
    /// The land's height an animal cell, in fine cells (empty: flat).
    elev: Vec<f32>,
    /// How far to the water's edge by dry, open ground, animal cells, out
    /// to `DRINK_R` + 10 (beyond: infinite); empty without water.
    d_drink: Vec<f32>,
    /// Where a herd can wade across (12-11, restored at Scott's 22:45Z
    /// "why you couldn't make a good looking shell that crossed the
    /// river"), and the water cells of their lines, a cell and a half
    /// either side.
    fords: Vec<Ford>,
    ford: Vec<bool>,
}

/// A shallow crossing: dry, open bank at `a` and `b`, three cells back
/// from the water, the water between no wider than `FORD_W`, slow, not
/// deep and with no stone in it.
#[derive(Clone, Copy, Debug)]
struct Ford {
    a: (f32, f32),
    b: (f32, f32),
    mid: (f32, f32),
}

/// The widest water a herd wades, animal cells (a shell is 2-3.5 long),
/// and the fastest current (`look::river_flow`'s level 4 of 7).
const FORD_W: f32 = 7.0;
const FORD_CUR: f32 = 1.6;

/// The fords of a map: from water cells every three, the shortest way
/// across to dry ground, kept when it is narrow, slow and shallow, with
/// open bank five cells deep both sides, 16 cells and more from another.
fn fords_of(w: usize, h: usize, wet: &[bool], rock: &[bool], deep: &[bool], cur: &[(f32, f32)]) -> (Vec<Ford>, Vec<bool>) {
    let mut out: Vec<Ford> = Vec::new();
    let mut mask = vec![false; w * h];
    let at = |x: f32, y: f32| -> Option<usize> { (x >= 1.0 && y >= 1.0 && x < w as f32 - 1.0 && y < h as f32 - 1.0).then(|| y as usize * w + x as usize) };
    let bad = |i: usize| rock[i] || deep.get(i).copied().unwrap_or(false) || hyp(cur[i].0, cur[i].1) > FORD_CUR;
    for y in (2..h.saturating_sub(2)).step_by(3) {
        for x in (2..w.saturating_sub(2)).step_by(3) {
            let i = y * w + x;
            if !wet[i] || bad(i) {
                continue;
            }
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut best: Option<(f32, f32, f32, f32)> = None;
            for k in 0..8 {
                let a = k as f32 * PI / 8.0;
                let (ca, sa) = (a.cos(), a.sin());
                let mut span = [0.0f32; 2];
                let mut ok = true;
                for (side, sg) in [1.0f32, -1.0].into_iter().enumerate() {
                    let mut r = 0.5;
                    loop {
                        let Some(j) = at(cx + ca * r * sg, cy + sa * r * sg) else {
                            ok = false;
                            break;
                        };
                        if !wet[j] {
                            break;
                        }
                        if bad(j) || r > FORD_W {
                            ok = false;
                            break;
                        }
                        r += 0.5;
                    }
                    span[side] = r;
                    if !ok {
                        break;
                    }
                }
                if ok && span[0] + span[1] <= FORD_W && best.is_none_or(|b| span[0] + span[1] < b.0 + b.1) {
                    best = Some((span[0], span[1], ca, sa));
                }
            }
            let Some((s0, s1, ca, sa)) = best else { continue };
            // open, dry bank five cells deep on both sides: a crossing, not
            // a step onto a spit
            let dry = |r: f32, sg: f32| at(cx + ca * r * sg, cy + sa * r * sg).is_some_and(|j| !wet[j] && !rock[j]);
            if !(dry(s0 + 1.5, 1.0) && dry(s0 + 3.0, 1.0) && dry(s0 + 5.0, 1.0) && dry(s1 + 1.5, -1.0) && dry(s1 + 3.0, -1.0) && dry(s1 + 5.0, -1.0)) {
                continue;
            }
            let mid = (cx + ca * (s0 - s1) * 0.5, cy + sa * (s0 - s1) * 0.5);
            if out.iter().any(|f| hyp(f.mid.0 - mid.0, f.mid.1 - mid.1) < 16.0) {
                continue;
            }
            let a = (cx + ca * (s0 + 3.0), cy + sa * (s0 + 3.0));
            let b = (cx - ca * (s1 + 3.0), cy - sa * (s1 + 3.0));
            out.push(Ford { a, b, mid });
            // its line's water, a cell and a half either side
            let n = (hyp(b.0 - a.0, b.1 - a.1) * 2.0) as usize + 1;
            for k in 0..=n {
                let f = k as f32 / n as f32;
                let (px, py) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                for oy in -2..=2 {
                    for ox in -2..=2 {
                        let (qx, qy) = (px + ox as f32 * 0.75, py + oy as f32 * 0.75);
                        if let Some(j) = at(qx, qy) {
                            if wet[j] && !bad(j) {
                                mask[j] = true;
                            }
                        }
                    }
                }
            }
        }
    }
    (out, mask)
}

impl Land {
    fn idx(&self, x: f32, y: f32) -> usize {
        let xi = (x.max(0.0) as usize).min(self.w - 1);
        let yi = (y.max(0.0) as usize).min(self.h - 1);
        yi * self.w + xi
    }
    fn at(&self, a: &[f32], x: f32, y: f32) -> f32 {
        a[self.idx(x, y)]
    }
    fn wet(&self, x: f32, y: f32) -> bool {
        self.wet[self.idx(x, y)]
    }
    fn rock(&self, x: f32, y: f32) -> bool {
        self.rock[self.idx(x, y)]
    }
    fn cur(&self, x: f32, y: f32) -> (f32, f32) {
        self.cur[self.idx(x, y)]
    }
    fn inside(&self, x: f32, y: f32, pad: f32) -> bool {
        x >= pad && y >= pad && x < self.w as f32 - pad && y < self.h as f32 - pad
    }
    /// The gradient of `a` over two cells, as the mock-up took it.
    fn grad(&self, a: &[f32], x: f32, y: f32) -> (f32, f32) {
        (self.at(a, x + 1.0, y) - self.at(a, x - 1.0, y), self.at(a, x, y + 1.0) - self.at(a, x, y - 1.0))
    }

    fn new(g: &Ground) -> Self {
        let u = g.u.max(0.25);
        let w = ((g.w as f32 / u).ceil() as usize).max(1);
        let h = ((g.h as f32 / u).ceil() as usize).max(1);
        // Each animal cell reads the fine cell under its middle.
        let fine: Vec<usize> = (0..w * h)
            .map(|i| {
                let fx = (((i % w) as f32 + 0.5) * u) as usize;
                let fy = (((i / w) as f32 + 0.5) * u) as usize;
                fy.min(g.h.saturating_sub(1)) * g.w + fx.min(g.w.saturating_sub(1))
            })
            .collect();
        let get = |v: &[bool], i: usize| v.get(fine[i]).copied().unwrap_or(false);
        let wet: Vec<bool> = (0..w * h).map(|i| get(g.wet, i)).collect();
        let stone: Vec<bool> = (0..w * h).map(|i| get(g.rock, i)).collect();
        let rock: Vec<bool> = (0..w * h).map(|i| stone[i] || get(g.wall, i)).collect();
        let plant: Vec<f32> = (0..w * h).map(|i| g.plant.get(fine[i]).copied().unwrap_or(0.0)).collect();
        let plant_s = if g.plant.is_empty() { plant.clone() } else { blur(w, h, &plant, 2, 3) };
        let full = 2.6 / 7.0 / u;
        let cur: Vec<(f32, f32)> = (0..w * h)
            .map(|i| {
                let b = g.flow.get(fine[i]).copied().unwrap_or(0);
                if b == 0 || !wet[i] {
                    return (0.0, 0.0);
                }
                let a = (b & 31) as f32 * TAU / 32.0;
                let m = (b >> 5) as f32 * full;
                (a.cos() * m, a.sin() * m)
            })
            .collect();
        let mut crys = vec![false; w * h];
        let crys_at = g.crystals.iter().map(|&((cx, cy), _)| (cx / u, cy / u)).collect();
        for &((cx, cy), r) in g.crystals {
            let (cx, cy, r) = (cx / u, cy / u, r / u);
            let (x0, x1) = ((cx - r - 1.0).max(0.0) as usize, ((cx + r + 2.0) as usize).min(w));
            let (y0, y1) = ((cy - r - 1.0).max(0.0) as usize, ((cy + r + 2.0) as usize).min(h));
            for y in y0..y1 {
                for x in x0..x1 {
                    if hyp(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy) < r {
                        crys[y * w + x] = true;
                    }
                }
            }
        }
        let d_in = edt(w, h, |i| !wet[i]);
        let d_out = edt(w, h, |i| wet[i]);
        let d_rock = edt(w, h, |i| rock[i]);
        let d_crys = edt(w, h, |i| crys[i]);
        let elev: Vec<f32> = if g.elev.is_empty() { Vec::new() } else { (0..w * h).map(|i| g.elev.get(fine[i]).copied().unwrap_or(0) as f32 / 65535.0 * ELEV).collect() };
        let d_drink = walk_to_water(w, h, &wet, &rock, DRINK_R + 10.0);
        let deep: Vec<bool> = if g.deep.is_empty() { Vec::new() } else { (0..w * h).map(|i| get(g.deep, i)).collect() };
        let (fords, ford) = fords_of(w, h, &wet, &rock, &deep, &cur);
        Land { w, h, wet, rock, crys_at, d_in, d_out, d_rock, d_crys, plant_s, cur, stone, plant, elev, d_drink, fords, ford }
    }

    /// The land's height at (x, y), fine cells (0 when flat).
    fn elev(&self, x: f32, y: f32) -> f32 {
        if self.elev.is_empty() {
            0.0
        } else {
            self.elev[self.idx(x, y)]
        }
    }

    /// The rise a fine cell along the unit way (dx, dy) at (x, y): the
    /// height gained over two animal cells, per fine cell walked.
    fn rise(&self, x: f32, y: f32, dx: f32, dy: f32, u: f32) -> f32 {
        if self.elev.is_empty() {
            return 0.0;
        }
        (self.elev(x + dx, y + dy) - self.elev(x - dx, y - dy)) / (2.0 * u)
    }

    /// The fish's water: open water, out of the reed beds and the crowns
    /// over the banks, where a fish can be seen (the first film put a
    /// valley shoal under a riverside crown and in the reeds, 12-08); its
    /// distance to the shore of it.
    fn open_water(&mut self, crowns: &Crowns) {
        let (w, h) = (self.w, self.h);
        let open: Vec<bool> = (0..w * h)
            .map(|i| self.wet[i] && !self.rock[i] && self.plant[i] < 0.15 && !crowns.inside((i % w) as f32 + 0.5, (i / w) as f32 + 0.5))
            .collect();
        self.d_in = edt(w, h, |i| !open[i]);
        self.plant = Vec::new();
    }

    /// Walls laid or broken: rock again, and its distance.
    fn walls(&mut self, wall: &[bool], fine_w: usize, fine_h: usize, u: f32) {
        let (w, h) = (self.w, self.h);
        for i in 0..w * h {
            let fx = ((((i % w) as f32 + 0.5) * u) as usize).min(fine_w.saturating_sub(1));
            let fy = ((((i / w) as f32 + 0.5) * u) as usize).min(fine_h.saturating_sub(1));
            self.rock[i] = self.stone[i] || wall.get(fy * fine_w + fx).copied().unwrap_or(false);
        }
        let rock = &self.rock;
        self.d_rock = edt(w, h, |i| rock[i]);
    }
}

// --------------------------------------------------------------- crowns
#[derive(Clone, Copy)]
struct Tree {
    x: f32,
    y: f32,
    r: f32,
    bare: bool,
}

/// The trees' crowns, in tiles, for "under a crown", "how far out of
/// the crowns" and "how deep in the leaves".
struct Crowns {
    trees: Vec<Tree>,
    tw: usize,
    th: usize,
    tiles: Vec<Vec<u32>>,
}

/// How far past a crown a tile still lists its tree (the farthest any
/// rule asks: four cells out of the crowns, at r 1.05).
const CROWN_REACH: f32 = 8.0;

impl Crowns {
    fn new(trees: &[((f32, f32), f32)], u: f32, w: usize, h: usize) -> Self {
        let tw = (w as f32 / TILE).ceil() as usize + 1;
        let th = (h as f32 / TILE).ceil() as usize + 1;
        let mut c = Crowns { trees: trees.iter().map(|&((x, y), r)| Tree { x: x / u, y: y / u, r: r / u, bare: false }).collect(), tw, th, tiles: vec![Vec::new(); tw * th] };
        for (k, t) in c.trees.iter().enumerate() {
            let reach = t.r * 1.05 + CROWN_REACH;
            let (x0, x1) = (((t.x - reach) / TILE).floor().max(0.0) as usize, (((t.x + reach) / TILE).floor() as usize).min(tw - 1));
            let (y0, y1) = (((t.y - reach) / TILE).floor().max(0.0) as usize, (((t.y + reach) / TILE).floor() as usize).min(th - 1));
            for ty in y0..=y1 {
                for tx in x0..=x1 {
                    c.tiles[ty * tw + tx].push(k as u32);
                }
            }
        }
        c
    }
    fn near(&self, x: f32, y: f32) -> &[u32] {
        if x < 0.0 || y < 0.0 {
            return &[];
        }
        let (tx, ty) = ((x / TILE) as usize, (y / TILE) as usize);
        if tx >= self.tw || ty >= self.th {
            return &[];
        }
        &self.tiles[ty * self.tw + tx]
    }
    /// Under a standing crown (the mock-up's mask, r x 1.05).
    fn inside(&self, x: f32, y: f32) -> bool {
        self.near(x, y).iter().any(|&k| {
            let t = &self.trees[k as usize];
            !t.bare && hyp(x - t.x, y - t.y) < t.r * 1.05
        })
    }
    /// How far out of every standing crown (0 inside; `CROWN_REACH`
    /// and more past them).
    fn out(&self, x: f32, y: f32) -> f32 {
        let mut d = 99.0f32;
        for &k in self.near(x, y) {
            let t = &self.trees[k as usize];
            if !t.bare {
                d = d.min((hyp(x - t.x, y - t.y) - t.r * 1.05).max(0.0));
            }
        }
        d
    }
    /// How deep in the drawn leaves (0.92 r, where the lobes end),
    /// negative outside.
    fn depth(&self, x: f32, y: f32) -> f32 {
        let mut d = -50.0f32;
        for &k in self.near(x, y) {
            let t = &self.trees[k as usize];
            if !t.bare {
                d = d.max(t.r * 0.92 - hyp(x - t.x, y - t.y));
            }
        }
        d
    }
}

// ---------------------------------------------------------------- slime
/// The slime's walkers an animal cell (0-1: the share of the cell's
/// square the walkers there would cover), and running sums for boxes.
struct Slime {
    w: usize,
    h: usize,
    walk: Vec<f32>,
    sat: Vec<f64>,
    sx: Vec<f64>,
    sy: Vec<f64>,
    any: bool,
    /// Small pieces on their own (`Slime::lone`): centre and size, the
    /// cells' worth of slime in them.
    pieces: Vec<(f32, f32, f32)>,
}

impl Slime {
    fn empty(w: usize, h: usize) -> Self {
        Slime { w, h, walk: Vec::new(), sat: Vec::new(), sx: Vec::new(), sy: Vec::new(), any: false, pieces: Vec::new() }
    }

    fn read(&mut self, g: &SlimeGrid, u: f32) {
        let (w, h) = (self.w, self.h);
        self.walk.resize(w * h, 0.0);
        // Animal cells a square of the grid: a square with n walkers
        // covers about n of its cells (the mock-up's dump was 0 or 1 a
        // fine cell).
        let k = ((g.bin / u) * (g.bin / u)).max(1.0);
        let gh = g.counts.len().checked_div(g.gw).unwrap_or(0);
        let mut any = false;
        for y in 0..h {
            let gy = (((y as f32 + 0.5) * u / g.bin) as usize).min(gh.saturating_sub(1));
            for x in 0..w {
                let gx = (((x as f32 + 0.5) * u / g.bin) as usize).min(g.gw.saturating_sub(1));
                let n = g.counts.get(gy * g.gw + gx).copied().unwrap_or(0) as f32;
                let v = (n / k).min(1.0);
                any |= v > 0.0;
                self.walk[y * w + x] = v;
            }
        }
        self.any = any;
        let (sw, sh) = (w + 1, h + 1);
        self.sat.resize(sw * sh, 0.0);
        self.sx.resize(sw * sh, 0.0);
        self.sy.resize(sw * sh, 0.0);
        self.pieces.clear();
        if !any {
            return;
        }
        for y in 0..h {
            let (mut r, mut rx, mut ry) = (0.0f64, 0.0f64, 0.0f64);
            for x in 0..w {
                let v = self.walk[y * w + x] as f64;
                r += v;
                rx += v * x as f64;
                ry += v * y as f64;
                let i = (y + 1) * sw + x + 1;
                self.sat[i] = self.sat[i - sw] + r;
                self.sx[i] = self.sx[i - sw] + rx;
                self.sy[i] = self.sy[i - sw] + ry;
            }
        }
        self.pieces = self.lone();
    }

    /// Small pieces of slime on their own (birds mob them, 12-12): in
    /// squares of `PIECE_SQ` cells, each knot of touching squares with
    /// `PIECE_MIN` to `PIECE_MAX` cells' worth of slime and no more than
    /// 2 cells' worth besides within `PIECE_ALONE` of its middle.
    fn lone(&self) -> Vec<(f32, f32, f32)> {
        let (w, h) = (self.w, self.h);
        let (qw, qh) = ((w as f32 / PIECE_SQ).ceil() as usize, (h as f32 / PIECE_SQ).ceil() as usize);
        let sw = w + 1;
        let mut m = vec![0.0f32; qw * qh];
        for (q, v) in m.iter_mut().enumerate() {
            let (x0, y0) = (((q % qw) as f32 * PIECE_SQ) as usize, ((q / qw) as f32 * PIECE_SQ) as usize);
            let (x1, y1) = ((x0 + PIECE_SQ as usize).min(w), (y0 + PIECE_SQ as usize).min(h));
            *v = Self::sum(&self.sat, sw, x0, y0, x1, y1) as f32;
        }
        let mut seen = vec![false; qw * qh];
        let mut out = Vec::new();
        let mut stack = Vec::new();
        for q0 in 0..qw * qh {
            if seen[q0] || m[q0] < 0.3 {
                continue;
            }
            seen[q0] = true;
            stack.push(q0);
            let (mut sum, mut sx, mut sy, mut big) = (0.0f32, 0.0f32, 0.0f32, false);
            while let Some(q) = stack.pop() {
                let (qx, qy) = ((q % qw) as i64, (q / qw) as i64);
                sum += m[q];
                sx += m[q] * (qx as f32 + 0.5) * PIECE_SQ;
                sy += m[q] * (qy as f32 + 0.5) * PIECE_SQ;
                big |= sum > PIECE_MAX;
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (qx + dx, qy + dy);
                    if nx < 0 || ny < 0 || nx >= qw as i64 || ny >= qh as i64 {
                        continue;
                    }
                    let nq = ny as usize * qw + nx as usize;
                    if !seen[nq] && m[nq] >= 0.3 {
                        seen[nq] = true;
                        stack.push(nq);
                    }
                }
            }
            if big || sum < PIECE_MIN {
                continue;
            }
            let (cx, cy) = (sx / sum, sy / sum);
            if self.near(cx, cy, PIECE_ALONE).0 - sum < 2.0 {
                out.push((cx, cy, sum));
            }
        }
        out
    }

    fn sum(a: &[f64], sw: usize, x0: usize, y0: usize, x1: usize, y1: usize) -> f64 {
        a[y1 * sw + x1] - a[y0 * sw + x1] - a[y1 * sw + x0] + a[y0 * sw + x0]
    }

    /// The walkers within `r` cells (a box) and their middle, in cells
    /// (`Fields.slime_near`).
    fn near(&self, x: f32, y: f32, r: f32) -> (f32, (f32, f32)) {
        if !self.any {
            return (0.0, (0.0, 0.0));
        }
        let x0 = (x - r).max(0.0) as usize;
        let x1 = ((x + r + 1.0).max(0.0) as usize).min(self.w);
        let y0 = (y - r).max(0.0) as usize;
        let y1 = ((y + r + 1.0).max(0.0) as usize).min(self.h);
        if x0 >= x1 || y0 >= y1 {
            return (0.0, (0.0, 0.0));
        }
        let sw = self.w + 1;
        let n = Self::sum(&self.sat, sw, x0, y0, x1, y1);
        if n <= 1e-6 {
            return (0.0, (0.0, 0.0));
        }
        let cx = Self::sum(&self.sx, sw, x0, y0, x1, y1) / n;
        let cy = Self::sum(&self.sy, sw, x0, y0, x1, y1) / n;
        (n as f32, (cx as f32, cy as f32))
    }

    /// The walkers a cell over a 9 x 9 box round it (`Fields.walk_s`).
    fn thick(&self, x: f32, y: f32) -> f32 {
        if !self.any {
            return 0.0;
        }
        let xi = (x.max(0.0) as usize).min(self.w - 1) as f32;
        let yi = (y.max(0.0) as usize).min(self.h - 1) as f32;
        self.near(xi, yi, 4.0).0 / 81.0
    }

    /// Distance from the cell under (x, y) to the nearest cell with any
    /// walker, up to `most` (`Fields.slime_raw_d`), and its gradient.
    fn raw_d(&self, x: f32, y: f32, most: f32) -> f32 {
        if !self.any {
            return most + 1.0;
        }
        let xi = (x.max(0.0) as usize).min(self.w - 1);
        let yi = (y.max(0.0) as usize).min(self.h - 1);
        let r = most.ceil() as usize;
        let (x0, x1) = (xi.saturating_sub(r), (xi + r + 1).min(self.w));
        let (y0, y1) = (yi.saturating_sub(r), (yi + r + 1).min(self.h));
        if Self::sum(&self.sat, self.w + 1, x0, y0, x1, y1) <= 1e-6 {
            return most + 1.0;
        }
        let mut best = (most + 1.0) * (most + 1.0);
        for yy in y0..y1 {
            for xx in x0..x1 {
                if self.walk[yy * self.w + xx] > 0.0 {
                    let d = ((xx as f32 - xi as f32).powi(2) + (yy as f32 - yi as f32).powi(2)).min(best);
                    best = d;
                }
            }
        }
        best.sqrt()
    }

    /// Distance from the cell under (x, y) to the nearest cell where the
    /// slime is a piece, not a droplet (9 x 9 mean 0.3 and up;
    /// `Fields.slime_d`), up to `most`.
    fn piece_d(&self, x: f32, y: f32, most: f32) -> f32 {
        if !self.any {
            return most + 1.0;
        }
        let xi = (x.max(0.0) as usize).min(self.w - 1);
        let yi = (y.max(0.0) as usize).min(self.h - 1);
        let r = most.ceil() as usize;
        let (x0, x1) = (xi.saturating_sub(r), (xi + r + 1).min(self.w));
        let (y0, y1) = (yi.saturating_sub(r), (yi + r + 1).min(self.h));
        // A piece needs 24 walkers in a 9 x 9 box: none in the box grown
        // by 4, none here.
        let (a0, a1) = (x0.saturating_sub(4), (x1 + 4).min(self.w));
        let (b0, b1) = (y0.saturating_sub(4), (y1 + 4).min(self.h));
        if Self::sum(&self.sat, self.w + 1, a0, b0, a1, b1) < 24.0 {
            return most + 1.0;
        }
        let mut best = (most + 1.0) * (most + 1.0);
        for yy in y0..y1 {
            for xx in x0..x1 {
                let d = (xx as f32 - xi as f32).powi(2) + (yy as f32 - yi as f32).powi(2);
                if d < best && self.thick(xx as f32, yy as f32) >= 0.3 {
                    best = d;
                }
            }
        }
        best.sqrt()
    }
}

// ------------------------------------------------- soldiers and gunfire
/// Points in tiles (the soldiers), for "who is within r".
struct Pts {
    tw: usize,
    th: usize,
    tiles: Vec<Vec<u32>>,
    pts: Vec<(f32, f32)>,
}

impl Pts {
    fn new(w: usize, h: usize) -> Self {
        let tw = (w as f32 / TILE).ceil() as usize + 1;
        let th = (h as f32 / TILE).ceil() as usize + 1;
        Pts { tw, th, tiles: vec![Vec::new(); tw * th], pts: Vec::new() }
    }
    fn set(&mut self, pts: impl Iterator<Item = (f32, f32)>) {
        self.tiles.iter_mut().for_each(Vec::clear);
        self.pts.clear();
        for p in pts {
            let tx = ((p.0 / TILE).max(0.0) as usize).min(self.tw - 1);
            let ty = ((p.1 / TILE).max(0.0) as usize).min(self.th - 1);
            self.tiles[ty * self.tw + tx].push(self.pts.len() as u32);
            self.pts.push(p);
        }
    }
    /// Each point within `r` of (x, y), with its distance.
    fn within(&self, x: f32, y: f32, r: f32, mut f: impl FnMut((f32, f32), f32)) {
        if self.pts.is_empty() {
            return;
        }
        let (x0, x1) = (((x - r) / TILE).floor().max(0.0) as usize, (((x + r) / TILE).floor().max(0.0) as usize).min(self.tw - 1));
        let (y0, y1) = (((y - r) / TILE).floor().max(0.0) as usize, (((y + r) / TILE).floor().max(0.0) as usize).min(self.th - 1));
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                for &k in &self.tiles[ty * self.tw + tx] {
                    let p = self.pts[k as usize];
                    let d = hyp(p.0 - x, p.1 - y);
                    if d < r {
                        f(p, d);
                    }
                }
            }
        }
    }
    fn any_within(&self, x: f32, y: f32, r: f32) -> bool {
        let mut hit = false;
        self.within(x, y, r, |_, _| hit = true);
        hit
    }
    fn nearest(&self, x: f32, y: f32, r: f32) -> Option<((f32, f32), f32)> {
        let mut best: Option<((f32, f32), f32)> = None;
        self.within(x, y, r, |p, d| {
            if best.is_none_or(|b| d < b.1) {
                best = Some((p, d));
            }
        });
        best
    }
}

/// A line of fire: from a shooter on past what it shoots at.
#[derive(Clone, Copy)]
struct Lane {
    a: (f32, f32),
    b: (f32, f32),
    until: f32,
}

// ------------------------------------------------------------------ birds
#[derive(Clone, Copy, PartialEq, Debug)]
enum Wing {
    Perch,
    Hop,
    Fly,
    Land,
    Gone,
}

/// Where a bird sits: a tree's crown, or a flock's patch of ground.
#[derive(Clone, Copy)]
struct Roost {
    x: f32,
    y: f32,
    r: f32,
    tree: Option<usize>,
}

#[derive(Clone)]
struct Bird {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    alt: f32,
    state: Wing,
    roost: Option<Roost>,
    phase: f32,
    rate: f32,
    glide: f32,
    glide_to: f32,
    calm: f32,
    fear: f32,
    hop: f32,
    size: f32,
    flock: usize,
    ground: bool,
    go_at: Option<f32>,
    fdir: Option<(f32, f32)>,
    away: (f32, f32),
    gh: f32,
    ghd: f32,
    /// Seconds until its next hop round on the ground.
    hop_t: f32,
    turn_t: f32,
    tx: f32,
    ty: f32,
    up_t: f32,
    home: (f32, f32),
    cruise: f32,
    bound: f32,
    go_calm: Option<(f32, usize)>,
    /// Next look for a crown to drop into (a game second on).
    look_t: f32,
    /// What frightens it most is the slime, its front or a fire (not the
    /// squad): such a flush is heard (`CLATTER_EVERY`), and one from slime
    /// under its own crown circles it first (`Circle`).
    slimed: bool,
    /// Sat on one of the squad's walls (`calm_flights`): until when, and
    /// the crown it came from and goes back to.
    on_wall: Option<(f32, usize)>,
}

impl Bird {
    fn new(x: f32, y: f32, roost: Roost, flock: usize, ground: bool, rng: &mut Rng) -> Self {
        let gh = rng.f() * TAU;
        Bird {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            alt: 0.0,
            state: Wing::Perch,
            roost: Some(roost),
            phase: rng.f() * TAU,
            // 5-7 wingbeats a second
            rate: TAU * (5.0 + 2.0 * rng.f()),
            glide: 0.0,
            glide_to: 0.0,
            calm: 0.0,
            fear: 0.0,
            hop: rng.f() * 8.0,
            size: 0.9 + 0.2 * rng.f(),
            flock,
            ground,
            go_at: None,
            fdir: None,
            away: (0.0, 0.0),
            gh,
            ghd: gh,
            hop_t: 0.0,
            turn_t: rng.f() * 2.0,
            tx: x,
            ty: y,
            up_t: 0.0,
            home: (x, y),
            cruise: 40.0,
            bound: 0.0,
            go_calm: None,
            look_t: 0.0,
            slimed: false,
            on_wall: None,
        }
    }
    fn sitting(&self) -> bool {
        matches!(self.state, Wing::Perch | Wing::Hop)
    }
    fn flying(&self) -> bool {
        matches!(self.state, Wing::Fly | Wing::Land)
    }
}

/// A flock's own clocks: its next calm flight, and once every bird has
/// flown off the map, when it comes back.
struct Flock {
    calm_t: f32,
    back_t: Option<f32>,
    tree: bool,
    /// A flock that feeds on the ground: put up into a crown, it comes
    /// down to open grass again once calm (`drop_to_grass`).
    forage: bool,
    /// Put up by slime hidden under its crown, it circles the crown first.
    circle: Option<Circle>,
    /// Not to mob again before this (`MOB_REST`).
    mob_t: f32,
    /// Not to lift a herd's heads again before this (`HEADS_R`).
    call_t: f32,
}

/// A flushed roost's passes over the crown that hid the slime (idea 4;
/// the review, 12-11: round 1's flocks tethered to where they rose wheeled
/// over the fight, so loose passes, none near soldiers, broken off by one
/// or a shot): its middle, radius, way round (1 or -1) and until when.
#[derive(Clone, Copy, Debug)]
struct Circle {
    x: f32,
    y: f32,
    r: f32,
    way: f32,
    until: f32,
    /// Mobbing a lone piece of slime (`Fauna::mobbing`), not a crown, and
    /// when the piece was last seen.
    mob: bool,
    seen: f32,
}
/// A circling bird's pace, animal cells a second (a flushed one cruises
/// at 40-48 and banks at most 3.2 radians a second).
const CIRCLE_PACE: f32 = 27.0;

/// A herd's thirst (idea 2): when it next goes to drink, and the trip.
#[derive(Clone, Copy, Debug)]
struct Herd {
    thirst_at: f32,
    drink: Option<Drink>,
    /// A crossing under way (`Fauna::crossing`), and when to look for one.
    cross: Option<Cross>,
    cross_at: f32,
    /// Trailing the squad (`Fauna::trailing`) until when, and when it may
    /// next.
    follow: Option<f32>,
    follow_at: f32,
    /// Coming back onto ground the slime left (`Fauna::coming_back`), and
    /// when to look for some.
    back: Option<Back>,
    back_at: f32,
    /// The member standing watch (`SENT_*`), when the watch passes on, and
    /// its call: where the danger it saw is, from when and until when.
    sentinel: Option<usize>,
    sent_t: f32,
    call: Option<(f32, f32, f32, f32)>,
}

/// A herd coming back: where to, and since when.
#[derive(Clone, Copy, Debug)]
struct Back {
    to: (f32, f32),
    from: f32,
}

/// A herd's crossing: ford `k` (from its `b` side when `flip`), begun at
/// `from`.
#[derive(Clone, Copy, Debug)]
struct Cross {
    k: usize,
    flip: bool,
    from: f32,
}

/// A grazer's part in its herd's crossing: none; on its way to the near
/// bank; in the water (or on the last of the line); over.
const WADE_NONE: u8 = 0;
const WADE_TO: u8 = 1;
const WADE_IN: u8 = 2;
const WADE_OVER: u8 = 3;

#[derive(Clone, Copy, Debug)]
struct Drink {
    /// When it set off, and the nearest to the water it has got (and when).
    from: f32,
    best: f32,
    best_t: f32,
    /// Once the first is at the water: until when they drink.
    until: Option<f32>,
}

// ------------------------------------------------------------------- fish
#[derive(Clone)]
struct Fish {
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
    hx: f32,
    hy: f32,
    h: f32,
    vx: f32,
    vy: f32,
    len: f32,
    wag: f32,
    flash: f32,
    fear: f32,
    dart: f32,
    dx: f32,
    dy: f32,
    shoal: usize,
    surge: f32,
    every: f32,
    sw_f: f32,
    sw_ph: f32,
    rise: f32,
    after: f32,
    drop: f32,
    /// In still water (12-11): its own forward speed, cells a second; the
    /// stroke it is in (`STROKE_BEAT`, `_GLIDE`, `_HOVER`) and the seconds
    /// left of it; the heading it is turning to; and how hard its tail
    /// beats, 0-1 (1 always in a current, where it swims to hold).
    spd: f32,
    stroke: u8,
    stroke_t: f32,
    aim: f32,
    thrust: f32,
}

const STROKE_BEAT: u8 = 0;
const STROKE_GLIDE: u8 = 1;
const STROKE_HOVER: u8 = 2;

// ---------------------------------------------------------------- grazers
#[derive(Clone)]
struct Grazer {
    herd: usize,
    x: f32,
    y: f32,
    h: f32,
    vx: f32,
    vy: f32,
    fear: f32,
    head: f32,
    gait: f32,
    /// Whether it means to go, 0-1, eased: the hopper is drawn bounding
    /// by it (by its speed alone, nearly still between hops, each bound
    /// lifted late and low; the 12-12 review).
    bound: f32,
    /// How fast it turns, radians a second, eased (drawn as its spine
    /// bending into the turn); and how fast its feet go, cells a second
    /// (its walk, or its steps round in a turn on the spot).
    turn: f32,
    mv: f32,
    size: f32,
    wtx: f32,
    wty: f32,
    wt: f32,
    run: f32,
    veer: f32,
    go: Option<f32>,
    tx: f32,
    ty: f32,
    shy: Option<(f32, f32)>,
    ft: f32,
    fh: Option<f32>,
    alarm: f32,
    alarmed: bool,
    /// Its fright is the slime's, its front's or a fire's: it runs uphill
    /// (the slime runs down since 12-04).
    slimed: bool,
    /// Driven by the front: its line out keeps clear of the soldiers.
    stirred: bool,
    /// A ripening muster it has its head up to, and until when.
    watch: Option<(f32, f32, f32)>,
    /// At the water's edge, drinking.
    drinking: bool,
    /// Its part in a crossing (`WADE_*`), the ford it is wading (and
    /// from which side), its pause at the edge, s, and how far down in the
    /// water and how wet it is (`Drawn::wet`, `damp`).
    wade: u8,
    ford: Option<(usize, bool)>,
    pause: f32,
    wet: f32,
    damp: f32,
    /// Into its shell (`TUCK_*`): how far in, 0-1, as drawn; since when it
    /// has been in; when it may come out; its own wait after the slime
    /// has passed.
    tuck: f32,
    tucked: Option<f32>,
    out_at: f32,
    peek: f32,
}

// ------------------------------------------------------------- the whole
/// Every animal on a map and what they know.
/// The slime as the animals read it (`Fauna::look`).
pub struct SlimeLook(Slime);

// Both are made on the window's worker threads.
const _: fn() = || {
    fn send<T: Send>() {}
    send::<Fauna>();
    send::<SlimeLook>();
};

pub struct Fauna {
    u: f32,
    /// The planet's kind of each animal (`Drawn::kin`).
    kin: u8,
    fine: (usize, usize),
    land: Land,
    crowns: Crowns,
    slime: Slime,
    soldiers: Pts,
    /// Soldiers in water, and whether each splashes along.
    wading: Vec<(f32, f32, f32)>,
    prev: Vec<Option<(f32, f32)>>,
    moving: Vec<bool>,
    /// Where the squad's middle has been (animal cells, when), a sample
    /// each 2 s over the last 40, for a herd that trails it.
    trail: Vec<(f32, f32, f32)>,
    prev_t: f32,
    /// Who fired lately (shot origins and when).
    shooters: Vec<(f32, f32, f32)>,
    shooter_pts: Pts,
    /// Each shooter's last line of fire.
    lanes: Vec<(u32, Lane)>,
    /// Where bolts flew lately: when each fire cell goes cold.
    fire: Vec<f32>,
    fw: usize,
    fh: usize,
    birds: Vec<Bird>,
    flocks: Vec<Flock>,
    /// Trees a crown landing may pick (big enough, standing).
    roost_trees: Vec<usize>,
    /// Landings in each tree, so flocks spread over the crowns.
    used: Vec<u32>,
    fish: Vec<Fish>,
    grazers: Vec<Grazer>,
    /// The big birds circling high over the map (12-12).
    raptors: raptor::Raptors,
    /// Long-legged birds standing in the shallows (12-12).
    wading_birds: wader::Waders,
    /// Lizards on the rock's rim (12-12).
    lizards: lizard::Lizards,
    rng: Rng,
    nests: Vec<(f32, f32)>,
    pub t: f32,
    // ---- tier A (12-11)
    /// The front: its launch as last seen (and when), its holders' knots,
    /// this frame's lunge, and all of them as stirs.
    launch: Vec<(f32, f32)>,
    launch_t: f32,
    holds: Vec<(f32, f32, f32)>,
    lunge: Option<(f32, f32)>,
    stirs: Vec<Stir>,
    /// Each look's square tops (the ripening's past), and the ripening
    /// squares seen (centre, until).
    tops: Vec<(f32, Vec<f32>)>,
    ripe: Vec<(f32, f32, f32)>,
    /// Flocks that heard a launch: flock, where it was, until when.
    heard: Vec<(usize, f32, f32, f32)>,
    /// Ground burning now (squares' centres), and whether any.
    heat: Pts,
    /// Each herd's thirst.
    herds: Vec<Herd>,
    /// For a herd crossing: the walk to its ford's near bank (`walk_from`).
    cross_ways: Vec<Option<Vec<f32>>>,
    /// Turrets standing, animal cells.
    turrets: Vec<(f32, f32)>,
    /// Where shots were fired or landed lately (animal cells, when), for
    /// a quiet wall.
    shot_log: Vec<(f32, f32, f32)>,
    /// The squad's wall cells (animal cells) and walls birds left lately.
    wall_cells: Vec<(f32, f32)>,
    wall_ban: Vec<(f32, f32, f32)>,
    /// Flushes heard: where (world cells) and how many birds; and when the
    /// last was.
    flushes: Vec<((f32, f32), u32)>,
    clatter_t: f32,
    /// Counts for the log: clatters, circles begun, drinks taken, wall
    /// sittings, herds driven by the front, by fire, crossings made,
    /// trails followed, herds and flocks come back, mobs, grazers into
    /// their shells, sentinels' calls, herds' heads lifted by birds, fish
    /// put off by a herd on the bank, birds put up by a sentinel.
    tally: [u32; 17],
    /// The alarm between kinds (`HEADS_R`): herds to lift their heads
    /// (when, herd, toward), birds to put up (when, from), and grazers
    /// running on the bank now.
    head_calls: Vec<(f32, usize, f32, f32)>,
    bird_calls: Vec<(f32, f32, f32)>,
    hooves: Vec<(f32, f32)>,
    /// Life coming back: when the slime last held each `BACK_SQ` square
    /// (squares across), each crystal's most charge seen and when it was
    /// drained, and each herd's walk back.
    slimed_t: Vec<f32>,
    back_w: usize,
    /// When to look for lone slime to mob next, and the pieces seen then.
    mob_at: f32,
    piece_was: Vec<(f32, f32)>,
    charge_top: Vec<f32>,
    drained_t: Vec<f32>,
    back_ways: Vec<Option<Vec<f32>>>,
}

impl Fauna {
    /// The animals of a map, placed by its ground alone: roosts in the
    /// big crowns, flocks and herds on open grass, shoals in the shallows
    /// of moving water, all away from the landing and the soldiers.
    pub fn new(g: &Ground, now: &Now) -> Self {
        let u = g.u.max(0.25);
        let mut land = Land::new(g);
        let (w, h) = (land.w, land.h);
        let crowns = Crowns::new(g.trees, u, w, h);
        land.open_water(&crowns);
        let mut slime = Slime::empty(w, h);
        if let Some(s) = &now.slime {
            slime.read(s, u);
        }
        let (fw, fh) = ((w as f32 / FIRE_CELL).ceil() as usize, (h as f32 / FIRE_CELL).ceil() as usize);
        let mut f = Fauna {
            u,
            kin: g.flora.filter(|&b| b <= 5).unwrap_or(0),
            fine: (g.w, g.h),
            land,
            crowns,
            slime,
            soldiers: Pts::new(w, h),
            wading: Vec::new(),
            prev: Vec::new(),
            moving: Vec::new(),
            trail: Vec::new(),
            prev_t: now.t,
            shooters: Vec::new(),
            shooter_pts: Pts::new(w, h),
            lanes: Vec::new(),
            fire: vec![f32::NEG_INFINITY; fw * fh],
            fw,
            fh,
            birds: Vec::new(),
            flocks: Vec::new(),
            roost_trees: Vec::new(),
            used: Vec::new(),
            fish: Vec::new(),
            grazers: Vec::new(),
            raptors: raptor::Raptors::new(w, h, Some(6), g.seed, &[], now.t),
            wading_birds: wader::Waders::empty(),
            lizards: lizard::Lizards::empty(),
            rng: Rng::new(g.seed),
            nests: Vec::new(),
            t: now.t,
            launch: Vec::new(),
            launch_t: f32::NEG_INFINITY,
            holds: Vec::new(),
            lunge: None,
            stirs: Vec::new(),
            tops: Vec::new(),
            ripe: Vec::new(),
            heard: Vec::new(),
            heat: Pts::new(w, h),
            herds: Vec::new(),
            cross_ways: Vec::new(),
            turrets: Vec::new(),
            shot_log: Vec::new(),
            wall_cells: Vec::new(),
            wall_ban: Vec::new(),
            flushes: Vec::new(),
            clatter_t: f32::NEG_INFINITY,
            tally: [0; 17],
            head_calls: Vec::new(),
            bird_calls: Vec::new(),
            hooves: Vec::new(),
            mob_at: 0.0,
            piece_was: Vec::new(),
            slimed_t: Vec::new(),
            back_w: 0,
            charge_top: Vec::new(),
            drained_t: Vec::new(),
            back_ways: Vec::new(),
        };
        f.back_w = (w as f32 / BACK_SQ).ceil() as usize;
        f.slimed_t = vec![f32::NEG_INFINITY; f.back_w * (h as f32 / BACK_SQ).ceil() as usize];
        f.mark_slimed(now.t);
        f.wall_cells = f.walls_of();
        if let Some(bare) = now.bare {
            f.bare(bare);
        }
        f.soldiers.set(now.soldiers.iter().filter(|s| s.2).map(|s| (s.0 / u, s.1 / u)));
        f.used = vec![0; f.crowns.trees.len()];
        f.roost_trees = (0..f.crowns.trees.len()).filter(|&k| f.crowns.trees[k].r > 3.5).collect();
        if matches!(g.flora, Some(6) | Some(7)) {
            return f; // caves and the core: no wildlife
        }
        // Where the squad starts and stands now: animals keep away.
        let mut away: Vec<(f32, f32)> = g.landing.map(|(x, y)| (x / u, y / u)).into_iter().collect();
        away.extend(now.soldiers.iter().filter(|s| s.2).map(|s| (s.0 / u, s.1 / u)));
        // the slime's nests count double: they spread
        for &(x, y) in g.nests {
            away.push((x / u, y / u));
        }
        f.raptors = raptor::Raptors::new(w, h, g.flora, g.seed, &away, now.t);
        f.wading_birds = wader::Waders::new(&f.land, g.flora, g.seed, &away, now.t);
        f.lizards = lizard::Lizards::new(&f.land, g.flora, g.seed, &away, now.t);
        f.nests = g.nests.iter().map(|&(x, y)| (x / u, y / u)).collect();
        f.place_birds(&away);
        f.place_fish(&away);
        f.place_grazers(&away);
        let herds = f.grazers.iter().map(|g| g.herd + 1).max().unwrap_or(0);
        for _ in 0..herds {
            let at = now.t + 40.0 + 140.0 * f.rng.f();
            let cross_at = now.t + 30.0 + 120.0 * f.rng.f();
            let follow_at = now.t + 20.0 + 60.0 * f.rng.f();
            f.herds.push(Herd { thirst_at: at, drink: None, cross: None, cross_at, follow: None, follow_at, back: None, back_at: now.t + 10.0, sentinel: None, sent_t: now.t + 5.0, call: None });
        }
        f
    }

    /// Where each herd, flock and shoal is, animal cells (for a film's
    /// camera and the log).
    pub fn where_(&self) -> String {
        let mut s = String::new();
        let u = self.u;
        let mut seen = std::collections::BTreeSet::new();
        for g in &self.grazers {
            if seen.insert(("g", g.herd)) {
                s += &format!("herd {} at {:.0},{:.0}\n", g.herd, g.x * u, g.y * u);
            }
        }
        for b in &self.birds {
            if b.state != Wing::Gone && seen.insert(("b", b.flock)) {
                s += &format!("flock {} {} at {:.0},{:.0}\n", b.flock, if b.ground { "ground" } else { "tree" }, b.x * u, b.y * u);
            }
        }
        for f in &self.fish {
            if seen.insert(("f", f.shoal)) {
                s += &format!("shoal {} at {:.0},{:.0}\n", f.shoal, f.x * u, f.y * u);
            }
        }
        for (k, (x, y)) in self.raptors.places().enumerate() {
            s += &format!("raptor {k} at {:.0},{:.0}\n", x * u, y * u);
        }
        s += &format!("waders on {} shallow spots\n", self.wading_birds.spots());
        for (k, (x, y)) in self.wading_birds.places().enumerate() {
            s += &format!("wader {k} at {:.0},{:.0}\n", x * u, y * u);
        }
        for (k, (x, y)) in self.lizards.places().enumerate() {
            s += &format!("lizard {k} at {:.0},{:.0}\n", x * u, y * u);
        }
        s
    }

    /// Shares of the map passing each placement test (the log).
    pub fn survey(&self) -> String {
        let l = &self.land;
        let n = (l.w * l.h) as f32;
        let share = |f: &dyn Fn(usize) -> bool| (0..l.w * l.h).filter(|&i| f(i)).count() as f32 / n;
        let mut p: Vec<f32> = l.plant_s.clone();
        p.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |k: f32| p[((p.len() - 1) as f32 * k) as usize];
        format!(
            "plant_s p10 {:.2} p50 {:.2} p90 {:.2}; >0.35 {:.2}; dry {:.2}; d_out>2 {:.2}; d_rock>3 {:.2}; d_crys>10 {:.2}; wet {:.3}; moving {:.3}; shallow+moving {:.4}; slime cells {:.3}; fords {}; fish in still water {}{}",
            q(0.1), q(0.5), q(0.9),
            share(&|i| l.plant_s[i] > 0.35),
            share(&|i| !l.wet[i] && !l.rock[i]),
            share(&|i| l.d_out[i] > 2.0),
            share(&|i| l.d_rock[i] > 3.0),
            share(&|i| l.d_crys[i] > 10.0),
            share(&|i| l.wet[i]),
            share(&|i| hyp(l.cur[i].0, l.cur[i].1) > 0.3),
            share(&|i| l.d_in[i] > 1.5 && l.d_in[i] < 3.0 && hyp(l.cur[i].0, l.cur[i].1) > 0.3),
            share(&|i| self.slime.walk.get(i).is_some_and(|&v| v > 0.0)),
            l.fords.len(),
            self.fish.iter().filter(|f| hyp(l.cur(f.x, f.y).0, l.cur(f.x, f.y).1) <= 0.1).count(),
            self.fish
                .iter()
                .filter(|f| hyp(l.cur(f.x, f.y).0, l.cur(f.x, f.y).1) <= 0.1)
                .map(|f| format!(" @{:.0},{:.0}", f.x * self.u, f.y * self.u))
                .collect::<String>(),
        )
    }

    /// How many of each: grazers, birds, fish.
    /// Tier A's state for the log: the front's stirs (launch squares,
    /// holds, lunge), squares ripening, burning squares, herds drinking
    /// and grazers at the water, flocks circling, birds on walls, heads up.
    pub fn tier_a(&self) -> String {
        let launch = if self.t - self.launch_t < LAUNCH_KEEP { self.launch.len() } else { 0 };
        let drinking = self.herds.iter().filter(|h| h.drink.is_some()).count();
        let at_water = self.grazers.iter().filter(|g| g.drinking).count();
        let circling = self.flocks.iter().filter(|f| f.circle.is_some()).count();
        let walls = self.birds.iter().filter(|b| b.on_wall.is_some()).count();
        let watching = self.grazers.iter().filter(|g| g.watch.is_some()).count();
        let u = self.u;
        let mid = |p: &mut dyn Iterator<Item = (f32, f32)>| {
            let (mut x, mut y, mut n) = (0.0f32, 0.0f32, 0.0f32);
            for q in p {
                x += q.0;
                y += q.1;
                n += 1.0;
            }
            if n > 0.0 {
                format!(" @{:.0},{:.0}", x / n * u, y / n * u)
            } else {
                String::new()
            }
        };
        let l = if launch > 0 { mid(&mut self.launch.iter().copied()) } else { String::new() };
        let r = mid(&mut self.ripe.iter().map(|r| (r.0, r.1)));
        let wb = mid(&mut self.birds.iter().filter(|b| b.on_wall.is_some()).map(|b| (b.x, b.y)));
        let dr = mid(&mut self.grazers.iter().filter(|g| self.herds.get(g.herd).is_some_and(|h| h.drink.is_some())).map(|g| (g.x, g.y)));
        let ci = mid(&mut self.flocks.iter().filter_map(|f| f.circle).map(|c| (c.x, c.y)));
        let wading = self.grazers.iter().filter(|g| g.wade == WADE_IN).count();
        let wd = mid(&mut self.grazers.iter().filter(|g| g.wade == WADE_IN).map(|g| (g.x, g.y)));
        let crossing = self.herds.iter().filter(|h| h.cross.is_some()).count();
        let mut cross_seen = String::new();
        for (hk, h) in self.herds.iter().enumerate() {
            if let Some(c) = h.cross {
                let (s0, _) = self.ford_ends(c.k, c.flip);
                cross_seen += &format!(" [herd {hk} ford {} at {:.0},{:.0}:", c.k, s0.0 * u, s0.1 * u);
                for g in self.grazers.iter().filter(|g| g.herd == hk) {
                    cross_seen += &format!(" {}/{:.1}/{:.0}", g.wade, g.fear, hyp(g.x - s0.0, g.y - s0.1));
                }
                cross_seen += "]";
            }
        }
        format!(
            "tier A: launch {launch}{l}, holds {}, lunge {}, ripe {}{r}, heads up {watching}, burning {}, herds drinking {drinking}{dr} ({at_water} at the water), crossing {crossing}{cross_seen} ({wading} wading{wd}) of {} fords, circling {circling}{ci}, on walls {walls}{wb}, wall cells {}, coming back {}, pieces {}, mobbing {}, in shells {}, on watch {}; so far {:?} (clatters, circles, drinks, wall sittings, grazers bolting from the front, from fire, crossings, trails, herds come back, flocks come back, mobs, tucks, sentinel calls, heads up to birds, fish off a herd, birds off a sentinel, herds arrived back)",
            self.holds.len(),
            self.lunge.is_some() as u8,
            self.ripe.len(),
            self.heat.pts.len(),
            self.land.fords.len(),
            self.wall_cells.len(),
            {
                let b: Vec<String> = (0..self.herds.len())
                    .filter_map(|k| self.herds[k].back.map(|b| (k, b)))
                    .map(|(k, b)| {
                        let m = self.herd_at(k).unwrap_or(b.to);
                        format!("@{:.0},{:.0} (herd {k} at {:.0},{:.0}, {:.0} s)", b.to.0, b.to.1, m.0, m.1, self.t - b.from)
                    })
                    .collect();
                format!("{} {}", b.len(), b.join(" "))
            },
            {
                let p: Vec<String> = self.slime.pieces.iter().map(|p| format!("{:.0}@{:.0},{:.0}", p.2, p.0, p.1)).collect();
                format!("{} {}", p.len(), p.join(" "))
            },
            {
                let m: Vec<String> = self.flocks.iter().filter_map(|f| f.circle.filter(|c| c.mob && self.t < c.until)).map(|c| format!("@{:.0},{:.0}", c.x, c.y)).collect();
                format!("{} {}", m.len(), m.join(" "))
            },
            {
                let g: Vec<String> = self.grazers.iter().filter(|g| g.tucked.is_some()).map(|g| format!("@{:.0},{:.0}", g.x, g.y)).collect();
                format!("{} {}", g.len(), g.join(" "))
            },
            {
                let w: Vec<String> = self.herds.iter().filter_map(|h| h.sentinel).map(|i| format!("@{:.0},{:.0}", self.grazers[i].x, self.grazers[i].y)).collect();
                format!("{} {}", w.len(), w.join(" "))
            },
            self.tally
        )
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        (self.grazers.len(), self.birds.iter().filter(|b| b.state != Wing::Gone).count(), self.fish.len())
    }

    fn bare(&mut self, bare: &[bool]) {
        for (t, &b) in self.crowns.trees.iter_mut().zip(bare) {
            t.bare = b;
        }
    }

    fn far_from(away: &[(f32, f32)], x: f32, y: f32, r: f32) -> bool {
        away.iter().all(|&(ax, ay)| hyp(x - ax, y - ay) > r)
    }

    fn place_birds(&mut self, away: &[(f32, f32)]) {
        let (w, h) = (self.land.w, self.land.h);
        let area = (w * h) as f32;
        // The mock-up put up to 7 roosts in a view of 28,000 cells, staged
        // for its films; a game's whole map gets about half that, and a
        // roost for each five big trees at most (the highlands' few groves).
        let mut cand: Vec<usize> = (0..self.crowns.trees.len()).filter(|&k| self.crowns.trees[k].r > 4.0 && !self.crowns.trees[k].bare).collect();
        let roosts = ((area / 8000.0) as usize).min(cand.len() / 5).clamp(1, 32);
        for i in (1..cand.len()).rev() {
            let j = self.rng.int(0, i + 1);
            cand.swap(i, j);
        }
        let mut used: Vec<(f32, f32)> = Vec::new();
        for k in cand {
            if used.len() >= roosts {
                break;
            }
            let t = self.crowns.trees[k];
            if used.iter().any(|&(x, y)| hyp(t.x - x, t.y - y) < 30.0) {
                continue;
            }
            // Not a roost frightened from the start.
            if !Self::far_from(away, t.x, t.y, 30.0) || self.threat(t.x, t.y, 0.0, false).0 > 0.4 || self.slime.raw_d(t.x, t.y, 7.0) < 7.0 {
                continue;
            }
            used.push((t.x, t.y));
            let fl = self.flocks.len();
            self.flocks.push(Flock { calm_t: 5.0 + 22.0 * self.rng.f(), back_t: None, tree: true, forage: false, circle: None, mob_t: 0.0, call_t: 0.0 });
            let n = self.rng.int(6, 12);
            for _ in 0..n {
                let a = self.rng.f() * TAU;
                let r = self.rng.f() * t.r * 0.8;
                let roost = Roost { x: t.x, y: t.y, r: t.r, tree: Some(k) };
                let b = Bird::new(t.x + r * a.cos(), t.y + r * a.sin(), roost, fl, false, &mut self.rng);
                self.birds.push(b);
            }
        }
        // A flock or two foraging on open grass, away from slime, water,
        // rock, crystals and crowns.
        // by the open grass, not the map (the barrens' and highlands'
        // patches are small)
        let grass = self.grass_cells();
        let flocks = (grass / 9000).clamp(usize::from(grass > 1500), 12);
        let ok = |s: &Self, x: f32, y: f32| {
            s.land.at(&s.land.plant_s, x, y) > 0.25
                && s.land.at(&s.land.d_out, x, y) > 3.0
                && s.land.at(&s.land.d_rock, x, y) > 3.0
                && s.land.at(&s.land.d_crys, x, y) > 8.0
                && s.slime.near(x, y, 22.0).0 <= 0.0
                && Self::far_from(away, x, y, 40.0)
                && Self::far_from(&s.nests, x, y, 70.0)
                && s.land.inside(x, y, 12.0)
        };
        let mut gcent: Vec<(f32, f32)> = Vec::new();
        for _ in 0..flocks {
            let mut found = None;
            for _ in 0..300 {
                let (x, y) = (self.rng.f() * w as f32, self.rng.f() * h as f32);
                if !ok(self, x, y) || gcent.iter().any(|&(u0, v0)| hyp(x - u0, y - v0) < 40.0) {
                    continue;
                }
                if [(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)].iter().any(|&(dx, dy)| self.crowns.inside(x + dx, y + dy)) {
                    continue;
                }
                found = Some((x, y));
                break;
            }
            let Some((cx, cy)) = found else { continue };
            gcent.push((cx, cy));
            let fl = self.flocks.len();
            self.flocks.push(Flock { calm_t: f32::INFINITY, back_t: None, tree: false, forage: true, circle: None, mob_t: 0.0, call_t: 0.0 });
            let roost = Roost { x: cx, y: cy, r: 5.0, tree: None };
            let mut placed: Vec<(f32, f32)> = Vec::new();
            let n = self.rng.int(8, 14);
            for _ in 0..n {
                let mut p = (cx, cy);
                for _ in 0..20 {
                    let a = self.rng.f() * TAU;
                    let r = self.rng.f() * 5.0;
                    p = (cx + r * a.cos(), cy + r * a.sin());
                    if placed.iter().all(|&(u0, v0)| hyp(p.0 - u0, p.1 - v0) > 1.6) {
                        break;
                    }
                }
                placed.push(p);
                let b = Bird::new(p.0, p.1, roost, fl, true, &mut self.rng);
                self.birds.push(b);
            }
        }
    }

    fn place_fish(&mut self, away: &[(f32, f32)]) {
        let (w, h) = (self.land.w, self.land.h);
        // Fish lie in the shallows of moving water, out of the strongest
        // run; and (12-11, Scott 22:45Z: "I don't understand why a fish
        // couldn't swim in slack water") in the shallows of still water,
        // where they swim about in beat and glide (`step_fish`). Fewer
        // there: a pond is not a river's run of lies.
        let mut centres: Vec<(f32, f32)> = Vec::new();
        for still in [false, true] {
            let mut cells: Vec<(f32, f32)> = Vec::new();
            for y in (0..h).step_by(2) {
                for x in (0..w).step_by(2) {
                    let i = y * w + x;
                    let d = self.land.d_in[i];
                    let c = hyp(self.land.cur[i].0, self.land.cur[i].1);
                    if d > 1.5 && d < 3.0 && if still { c <= 0.1 } else { c > 0.3 } {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        if Self::far_from(away, px, py, 20.0) && self.land.inside(px, py, 4.0) {
                            cells.push((px, py));
                        }
                    }
                }
            }
            if cells.is_empty() {
                continue;
            }
            self.place_shoals(&cells, &mut centres, still);
        }
    }

    /// Shoals in `cells` (every fourth shallow cell), 18 cells apart.
    fn place_shoals(&mut self, cells: &[(f32, f32)], centres: &mut Vec<(f32, f32)>, still: bool) {
        // The mock-up put 2 to 5 shoals in a view's stretch of river; these
        // cells are every fourth, so one for each 200 shallow cells (each
        // 400 in still water, at most 12).
        let shoals = if still { (cells.len() / 100).clamp(1, 12) } else { (cells.len() / 50).clamp(1, 40) };
        for _ in 0..shoals {
            let k = self.fish.iter().map(|f| f.shoal + 1).max().unwrap_or(0);
            let mut c = None;
            for _ in 0..40 {
                let p = cells[self.rng.int(0, cells.len())];
                if centres.iter().all(|&(a, b)| hyp(p.0 - a, p.1 - b) > 18.0) {
                    c = Some(p);
                    break;
                }
            }
            let Some((cx, cy)) = c else { continue };
            centres.push((cx, cy));
            let n = self.rng.int(3, 7);
            for _ in 0..n {
                let mut p = (cx, cy);
                for _ in 0..10 {
                    let q = (cx + self.rng.normal() * 3.0, cy + self.rng.normal() * 3.0);
                    let d = self.land.at(&self.land.d_in, q.0, q.1);
                    if self.land.wet(q.0, q.1) && d > 1.4 && d < 3.2 {
                        p = q;
                        break;
                    }
                }
                let c = self.land.cur(p.0, p.1);
                let h = if hyp(c.0, c.1) > 0.1 { (-c.1).atan2(-c.0) } else { self.rng.f() * TAU };
                let fish = Fish {
                    x: p.0,
                    y: p.1,
                    sx: p.0,
                    sy: p.1,
                    hx: p.0,
                    hy: p.1,
                    h,
                    vx: 0.0,
                    vy: 0.0,
                    len: 1.9 + 0.9 * self.rng.f(),
                    wag: self.rng.f() * TAU,
                    flash: 0.0,
                    fear: 0.0,
                    dart: 0.0,
                    dx: 0.0,
                    dy: 0.0,
                    shoal: k,
                    surge: self.rng.f() * 3.0,
                    every: 2.0 + 3.0 * self.rng.f(),
                    sw_f: 0.3 + 0.3 * self.rng.f(),
                    sw_ph: self.rng.f() * TAU,
                    rise: 0.0,
                    after: 0.0,
                    drop: 0.0,
                    spd: 0.0,
                    stroke: STROKE_GLIDE,
                    stroke_t: self.rng.f() * 1.5,
                    aim: h,
                    thrust: 1.0,
                };
                self.fish.push(fish);
            }
        }
    }

    /// Cells of open grass: dry, plants over `lush` (0.35; the barrens 0.12).
    fn grass_cells(&self) -> usize {
        let l = &self.land;
        let lush = self.lush();
        (0..l.w * l.h).filter(|&i| !l.wet[i] && !l.rock[i] && l.plant_s[i] > lush).count()
    }

    /// The plants a cell a herd needs: the barrens' striders (12-12,
    /// Scott's "actual different animals") browse its sparse scrub, so a
    /// barrens gets herds at all (seed 1 had none).
    fn lush(&self) -> f32 {
        if self.kin == 1 {
            0.12
        } else {
            0.35
        }
    }

    fn place_grazers(&mut self, away: &[(f32, f32)]) {
        let (w, h) = (self.land.w, self.land.h);
        // The mock-up's 1 to 3 herds a view were staged for its films; a
        // game gets a herd for each 6,000 cells of open grass.
        let grass = self.grass_cells();
        let herds = (grass / 6000).clamp(usize::from(grass > 1500), 16);
        let lush = self.lush();
        let ok = |s: &Self, x: f32, y: f32| {
            s.land.at(&s.land.plant_s, x, y) > lush
                && s.land.at(&s.land.d_out, x, y) > 2.0
                && s.land.at(&s.land.d_rock, x, y) > 3.0
                && s.crowns.out(x, y) > 4.0
                && s.land.at(&s.land.d_crys, x, y) > 10.0
                && s.slime.near(x, y, 30.0).0 <= 0.0
                && Self::far_from(away, x, y, 50.0)
                && Self::far_from(&s.nests, x, y, 70.0)
                && s.land.inside(x, y, 12.0)
        };
        let mut centres: Vec<(f32, f32)> = Vec::new();
        for k in 0..herds {
            let mut c = None;
            for _ in 0..400 {
                let (x, y) = (self.rng.f() * w as f32, self.rng.f() * h as f32);
                if ok(self, x, y) && centres.iter().all(|&(a, b)| hyp(x - a, y - b) > 40.0) {
                    c = Some((x, y));
                    break;
                }
            }
            let Some(c) = c else { continue };
            centres.push(c);
            let n = self.rng.int(5, 9);
            for _ in 0..n {
                let mut at = None;
                for _ in 0..40 {
                    let (x, y) = (c.0 + self.rng.normal() * 4.0, c.1 + self.rng.normal() * 4.0);
                    if self.open(x, y, 1.0) && self.slime.near(x, y, 14.0).0 <= 6.0 && hyp(x - c.0, y - c.1) < 9.0 {
                        at = Some((x, y));
                        break;
                    }
                }
                let Some((x, y)) = at else { continue };
                let g = Grazer {
                    herd: k,
                    x,
                    y,
                    h: self.rng.f() * TAU,
                    vx: 0.0,
                    vy: 0.0,
                    fear: 0.0,
                    head: 0.0,
                    gait: self.rng.f() * TAU,
                    bound: 0.0,
                    turn: 0.0,
                    mv: 0.0,
                    // About one in four is young (12-12, variety): smaller,
                    // keeping to the herd; picked from its place in the
                    // list so the random numbers, and so the map's
                    // animals, are as before.
                    size: if mark_id(self.grazers.len(), 0x5ca1) < 60 { 0.42 + 0.14 * self.rng.f() } else { 0.65 + 0.5 * self.rng.f() },
                    wtx: x,
                    wty: y,
                    wt: 0.0,
                    // its own pace and line (the mock-up's fourth check:
                    // six ran as one rigid block)
                    run: 12.0 + 3.0 * self.rng.f(),
                    veer: (self.rng.f() - 0.5) * 0.5,
                    go: None,
                    tx: 0.0,
                    ty: 0.0,
                    shy: None,
                    ft: 0.0,
                    fh: None,
                    alarm: 0.0,
                    alarmed: false,
                    slimed: false,
                    stirred: false,
                    watch: None,
                    drinking: false,
                    wade: WADE_NONE,
                    ford: None,
                    pause: 0.0,
                    wet: 0.0,
                    damp: 0.0,
                    tuck: 0.0,
                    tucked: None,
                    out_at: 0.0,
                    peek: 0.0,
                };
                self.grazers.push(g);
            }
        }
    }

    // ----------------------------------------------------------- stepping
    /// The animals to game time `now.t`, reading what the game shows.
    /// Its grid (cells across and down) and a cell's size in fine cells,
    /// for `look`.
    pub fn cells(&self) -> (usize, usize, f32) {
        (self.land.w, self.land.h, self.u)
    }

    /// The slime as the animals read it, made apart from them, so a
    /// caller can make it on a thread of its own and hand it over with
    /// `see` (the 1070's timing, 12-09: read inside `step`, it cost the
    /// window 2-4 ms a frame twice a game second on the jungle planet).
    pub fn look(g: &SlimeGrid, cells: (usize, usize, f32)) -> SlimeLook {
        let mut s = Slime::empty(cells.0, cells.1);
        s.read(g, cells.2);
        SlimeLook(s)
    }

    /// A `look` taken in place of the slime the animals had.
    pub fn see(&mut self, s: SlimeLook) {
        if (s.0.w, s.0.h) == (self.land.w, self.land.h) {
            self.slime = s.0;
            self.mark_slimed(self.t);
        }
    }

    // ------------------------------------------- life comes back (12-12)
    /// The squares the slime holds now (`BACK_SLIMED` of their cells or
    /// more) get `t` as when it last held them.
    fn mark_slimed(&mut self, t: f32) {
        let sl = &self.slime;
        if !sl.any || self.back_w == 0 {
            return;
        }
        let (w, h, sw) = (sl.w, sl.h, sl.w + 1);
        for (q, v) in self.slimed_t.iter_mut().enumerate() {
            let (qx, qy) = (q % self.back_w, q / self.back_w);
            let (x0, y0) = ((qx as f32 * BACK_SQ) as usize, (qy as f32 * BACK_SQ) as usize);
            let (x1, y1) = ((((qx + 1) as f32) * BACK_SQ) as usize, (((qy + 1) as f32) * BACK_SQ) as usize);
            let (x1, y1) = (x1.min(w), y1.min(h));
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            if Slime::sum(&sl.sat, sw, x0, y0, x1, y1) >= BACK_SLIMED {
                *v = t;
            }
        }
    }

    /// Each crystal's charge now: the most seen, and when one was drained.
    fn see_charge(&mut self, charge: &[f32], t: f32) {
        let n = self.land.crys_at.len();
        if charge.len() != n {
            return;
        }
        self.charge_top.resize(n, 0.0);
        self.drained_t.resize(n, f32::INFINITY);
        for (k, &c) in charge.iter().enumerate() {
            self.charge_top[k] = self.charge_top[k].max(c);
            let drained = self.charge_top[k] > 0.0 && c <= DRAINED * self.charge_top[k];
            if !drained {
                self.drained_t[k] = f32::INFINITY;
            } else if self.drained_t[k].is_infinite() {
                self.drained_t[k] = t;
            }
        }
    }

    /// Where life may come back now: drained crystals clear of slime
    /// (true), then squares the slime left `BACK_WAIT` to `BACK_SPAN` s
    /// ago with none within `BACK_CLEAR` now; on dry open ground, no
    /// soldier within 40 cells, nothing stirring or burning near.
    fn back_spots(&self) -> Vec<(f32, f32, bool)> {
        let t = self.t;
        let ok = |x: f32, y: f32| {
            self.land.inside(x, y, 2.0)
                && !self.land.wet(x, y)
                && !self.land.rock(x, y)
                && self.slime.near(x, y, BACK_CLEAR).0 <= BACK_SPECKS
                && !self.soldiers.any_within(x, y, 40.0)
                && self.stirred(x, y).0 <= 0.0
                && self.heat_near(x, y, 30.0).is_none()
        };
        let mut out = Vec::new();
        for (k, &(cx, cy)) in self.land.crys_at.iter().enumerate() {
            if self.drained_t.get(k).is_some_and(|d| d.is_finite() && t - d >= BACK_WAIT) && self.slime.near(cx, cy, BACK_CLEAR + 5.0).0 <= BACK_SPECKS && !self.soldiers.any_within(cx, cy, 30.0) {
                out.push((cx, cy, true));
            }
        }
        for (q, &st) in self.slimed_t.iter().enumerate() {
            if !(t - st >= BACK_WAIT && t - st <= BACK_SPAN) {
                continue;
            }
            let (x, y) = (((q % self.back_w) as f32 + 0.5) * BACK_SQ, ((q / self.back_w) as f32 + 0.5) * BACK_SQ);
            if ok(x, y) {
                out.push((x, y, false));
            }
        }
        out
    }

    /// Herds coming back onto ground the slime has left (`back_spots`): a
    /// calm herd with nothing else to do picks the nearest within `BACK_R`
    /// (a drained crystal counts 40 cells nearer), 30 cells off or more,
    /// that it can walk to, and walks there; it ends on arrival, at a
    /// fright, when slime comes back to it, or after two minutes.
    fn coming_back(&mut self) {
        let t = self.t;
        self.back_ways.resize(self.herds.len(), None);
        let mut spots: Option<Vec<(f32, f32, bool)>> = None;
        for hk in 0..self.herds.len() {
            // the herd's core: strays grazing with another herd stay
            let Some((mx, my)) = self.herd_core(hk) else { continue };
            let mem: Vec<usize> = (0..self.grazers.len()).filter(|&i| self.grazers[i].herd == hk && hyp(self.grazers[i].x - mx, self.grazers[i].y - my) < CORE_R + 10.0).collect();
            if mem.is_empty() {
                continue;
            }
            let h = self.herds[hk];
            match h.back {
                None => {
                    if t < h.back_at || h.drink.is_some() || h.cross.is_some() || h.follow.is_some() {
                        continue;
                    }
                    self.herds[hk].back_at = t + 10.0;
                    if mem.iter().any(|&i| self.grazers[i].fear > 0.3) {
                        continue;
                    }
                    let sp = spots.get_or_insert_with(|| self.back_spots());
                    // not where another herd is already going (the first
                    // film: three herds on one spot)
                    let taken: Vec<(f32, f32)> = self.herds.iter().filter_map(|h| h.back).map(|b| b.to).collect();
                    let mut near: Vec<(f32, f32, f32)> = sp
                        .iter()
                        .map(|&(x, y, c)| (x, y, hyp(x - mx, y - my) - if c { 40.0 } else { 0.0 }))
                        .filter(|p| p.2 <= BACK_R && hyp(p.0 - mx, p.1 - my) >= 30.0 && taken.iter().all(|q| hyp(q.0 - p.0, q.1 - p.1) >= 30.0))
                        .collect();
                    near.sort_by(|a, b| a.2.total_cmp(&b.2));
                    for &(x, y, _) in near.iter().take(2) {
                        let l = &self.land;
                        let way = walk_from(l.w, l.h, &l.wet, &l.rock, &[l.idx(x, y)], BACK_R + 30.0);
                        if l.at(&way, mx, my).is_finite() {
                            self.herds[hk].back = Some(Back { to: (x, y), from: t });
                            self.back_ways[hk] = Some(way);
                            self.tally[8] += 1;
                            break;
                        }
                    }
                }
                Some(b) => {
                    let arrived = hyp(b.to.0 - mx, b.to.1 - my) < 10.0;
                    let scared = mem.iter().any(|&i| self.grazers[i].fear > 0.5);
                    let slimed = self.slime.near(b.to.0, b.to.1, BACK_CLEAR).0 > BACK_TAKEN;
                    self.tally[16] += u32::from(arrived);
                    if arrived || scared || slimed || t - b.from > 120.0 || h.drink.is_some() || h.cross.is_some() {
                        self.herds[hk].back = None;
                        self.back_ways[hk] = None;
                        self.herds[hk].back_at = t + if arrived { 90.0 + 90.0 * self.rng.f() } else { 30.0 };
                    }
                }
            }
        }
    }

    // --------------------------------------------- tier A's looks (12-11)
    /// The front's muster and call (`w` x `h` fine cells each, the germ
    /// fields' blocks 6 and 7) in squares of `STIR_SQ` animal cells: where
    /// the body launched (the call over `LAUNCH_CALL`), and each square's
    /// top muster. Made on a worker thread, as `look`.
    pub fn front_look(muster: &[f32], call: &[f32], w: usize, h: usize, cells: (usize, usize, f32)) -> FrontLook {
        let (of, sw, sh) = squares(w, h, cells, STIR_SQ);
        let mut top = vec![0.0f32; sw * sh];
        let mut fired = vec![false; sw * sh];
        for (i, &q) in of.iter().enumerate() {
            let q = q as usize;
            if let Some(&m) = muster.get(i) {
                if m > top[q] {
                    top[q] = m;
                }
            }
            if call.get(i).is_some_and(|&c| c > LAUNCH_CALL) {
                fired[q] = true;
            }
        }
        let centre = |q: usize| (((q % sw) as f32 + 0.5) * STIR_SQ, ((q / sw) as f32 + 0.5) * STIR_SQ);
        let launch = (0..sw * sh).filter(|&q| fired[q]).map(centre).collect();
        FrontLook { launch, top, sq: (sw, sh) }
    }

    /// The front's mass (holders a fine cell, the germ fields' ninth
    /// block) summed in squares: those holding `HOLD_SUM` or more.
    pub fn hold_look(mass: &[f32], w: usize, h: usize, cells: (usize, usize, f32)) -> HoldLook {
        let (of, sw, sh) = squares(w, h, cells, STIR_SQ);
        let mut sum = vec![0.0f32; sw * sh];
        for (i, &q) in of.iter().enumerate() {
            sum[q as usize] += mass.get(i).copied().unwrap_or(0.0).max(0.0);
        }
        HoldLook((0..sw * sh).filter(|&q| sum[q] >= HOLD_SUM).map(|q| (((q % sw) as f32 + 0.5) * STIR_SQ, ((q / sw) as f32 + 0.5) * STIR_SQ, sum[q])).collect())
    }

    /// Fire's heat a fine cell (the plants' fifth block): the squares of
    /// `HEAT_SQ` animal cells burning.
    pub fn heat_look(heat: &[f32], w: usize, h: usize, cells: (usize, usize, f32)) -> HeatLook {
        let (of, sw, sh) = squares(w, h, cells, HEAT_SQ);
        let mut hot = vec![false; sw * sh];
        for (i, &q) in of.iter().enumerate() {
            if heat.get(i).is_some_and(|&v| v > HEAT_BURN) {
                hot[q as usize] = true;
            }
        }
        HeatLook((0..sw * sh).filter(|&q| hot[q]).map(|q| (((q % sw) as f32 + 0.5) * HEAT_SQ, ((q / sw) as f32 + 0.5) * HEAT_SQ)).collect())
    }

    /// The plants now (density a fine cell, the plants' third block), as
    /// the grazers weigh them: the cell under each animal cell's middle,
    /// smoothed as when they were made.
    pub fn plant_look(plant: &[f32], w: usize, h: usize, cells: (usize, usize, f32)) -> PlantLook {
        let (aw, ah, u) = (cells.0, cells.1, cells.2.max(0.25));
        let v: Vec<f32> = (0..aw * ah)
            .map(|i| {
                let fx = ((((i % aw) as f32 + 0.5) * u) as usize).min(w.saturating_sub(1));
                let fy = ((((i / aw) as f32 + 0.5) * u) as usize).min(h.saturating_sub(1));
                plant.get(fy * w + fx).copied().unwrap_or(0.0)
            })
            .collect();
        PlantLook(blur(aw, ah, &v, 2, 3))
    }

    /// A front look taken: its launch, and the squares ripening (their top
    /// at `RIPE_AT` or more and risen `RIPE_RISE` over `RIPE_SPAN` s).
    pub fn see_front(&mut self, f: FrontLook) {
        let t = self.t;
        if !f.launch.is_empty() {
            if t - self.launch_t >= LAUNCH_KEEP {
                self.hear_launch(&f.launch);
            }
            self.launch = f.launch;
            self.launch_t = t;
        }
        // the look from about RIPE_SPAN ago
        self.tops.retain(|x| x.0 > t - RIPE_SPAN - 3.0);
        let sq = f.sq;
        if let Some((_, then)) = self.tops.iter().find(|x| x.0 <= t - RIPE_SPAN + 1.0 && x.1.len() == f.top.len()) {
            for (q, (&now, &was)) in f.top.iter().zip(then.iter()).enumerate() {
                if now >= RIPE_AT && now - was >= RIPE_RISE {
                    let (x, y) = (((q % sq.0) as f32 + 0.5) * STIR_SQ, ((q / sq.0) as f32 + 0.5) * STIR_SQ);
                    if let Some(r) = self.ripe.iter_mut().find(|r| hyp(r.0 - x, r.1 - y) < 1.0) {
                        r.2 = t + RIPE_HOLD;
                    } else if self.ripe.len() < 64 {
                        self.ripe.push((x, y, t + RIPE_HOLD));
                    }
                }
            }
        }
        self.tops.push((t, f.top));
    }

    /// A fresh launch heard: the `HEARD_FLOCKS` flocks with a bird sitting
    /// nearest a launch square, within `LAUNCH_HEAR`, go up away from it
    /// (`step_birds`), as the slime's: their clatter is heard.
    fn hear_launch(&mut self, at: &[(f32, f32)]) {
        let t = self.t;
        self.heard.retain(|h| h.3 > t);
        let sd = |x: f32, y: f32| self.soldiers.nearest(x, y, 400.0).map_or(1e9, |p| p.1);
        let mut near: Vec<(f32, usize, (f32, f32))> = Vec::new();
        for b in self.birds.iter().filter(|b| b.sitting()) {
            let Some((d, p)) = at.iter().map(|&p| (hyp(p.0 - b.x, p.1 - b.y), p)).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
            // as a stir: a roost nearer the squad than the launch is passed
            // by (put up, it would fly into the fight)
            if d >= LAUNCH_HEAR || sd(b.x, b.y) < sd(p.0, p.1) {
                continue;
            }
            match near.iter_mut().find(|n| n.1 == b.flock) {
                Some(n) if n.0 > d => *n = (d, b.flock, p),
                Some(_) => {}
                None => near.push((d, b.flock, p)),
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, fl, (x, y)) in near.iter().take(HEARD_FLOCKS) {
            self.heard.push((fl, x, y, t + LAUNCH_KEEP));
        }
    }

    pub fn see_holds(&mut self, h: HoldLook) {
        self.holds = h.0;
    }

    pub fn see_heat(&mut self, h: HeatLook) {
        self.heat.set(h.0.into_iter());
    }

    pub fn see_plants(&mut self, p: PlantLook) {
        if p.0.len() == self.land.w * self.land.h {
            self.land.plant_s = p.0;
        }
    }

    /// Birds put up by the slime, its front or a fire since the last call
    /// (world cells, birds): for the wing clatter.
    pub fn take_flushes(&mut self) -> Vec<((f32, f32), u32)> {
        std::mem::take(&mut self.flushes)
    }

    /// The front's stirs now: a launch seen lately (1), knots of holders
    /// (0.8), the lunge (1), the strongest 64, each with its nearest
    /// soldier.
    fn stirs_now(&mut self) {
        self.stirs.clear();
        if self.t - self.launch_t < LAUNCH_KEEP {
            self.stirs.extend(self.launch.iter().map(|&(x, y)| Stir { x, y, w: 1.0, sd: 0.0 }));
        }
        self.stirs.extend(self.holds.iter().map(|&(x, y, _)| Stir { x, y, w: 0.8, sd: 0.0 }));
        if let Some((x, y)) = self.lunge {
            self.stirs.push(Stir { x, y, w: 1.0, sd: 0.0 });
        }
        if self.stirs.len() > 64 {
            self.stirs.sort_by(|a, b| b.w.total_cmp(&a.w));
            self.stirs.truncate(64);
        }
        for s in &mut self.stirs {
            s.sd = self.soldiers.nearest(s.x, s.y, 400.0).map_or(1e9, |p| p.1);
        }
    }

    /// The front stirring near (x, y): its pull (0-1, the strongest stir
    /// within `STIR_R`, full within half of it) and the way away. A stir
    /// nearer the squad than the animal is passes it by (the review: the
    /// animals between the holders' ring and the squad, driven away from
    /// the ring, ran into the squad).
    fn stirred(&self, x: f32, y: f32) -> (f32, (f32, f32)) {
        let (mut f, mut ax, mut ay) = (0.0f32, 0.0f32, 0.0f32);
        let mut me: Option<f32> = None;
        for s in &self.stirs {
            let d = hyp(x - s.x, y - s.y);
            if d >= STIR_R {
                continue;
            }
            let sd = *me.get_or_insert_with(|| self.soldiers.nearest(x, y, 400.0).map_or(1e9, |p| p.1));
            if sd < s.sd {
                continue;
            }
            let k = s.w * ((STIR_R - d) / (STIR_R * 0.5)).min(1.0);
            f = f.max(k);
            ax += (x - s.x) / d.max(1.0) * k;
            ay += (y - s.y) / d.max(1.0) * k;
        }
        (f, (ax, ay))
    }

    /// Burning ground within `r`: the nearest's distance and the way away
    /// from the burning there.
    fn heat_near(&self, x: f32, y: f32, r: f32) -> Option<(f32, (f32, f32))> {
        let (mut dmin, mut ax, mut ay) = (f32::INFINITY, 0.0f32, 0.0f32);
        self.heat.within(x, y, r, |(qx, qy), d| {
            dmin = dmin.min(d);
            ax += (x - qx) / d.max(0.5);
            ay += (y - qy) / d.max(0.5);
        });
        dmin.is_finite().then(|| {
            let n = hyp(ax, ay).max(1e-6);
            (dmin, (ax / n, ay / n))
        })
    }

    /// The squad's wall cells, animal cells (rock that is not stone).
    fn walls_of(&self) -> Vec<(f32, f32)> {
        let w = self.land.w;
        (0..self.land.rock.len()).filter(|&i| self.land.rock[i] && !self.land.stone[i]).map(|i| ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect()
    }

    pub fn step(&mut self, now: &Now) {
        let u = self.u;
        if let Some(bare) = now.bare {
            self.bare(bare);
        }
        if let Some(s) = &now.slime {
            self.slime.read(s, u);
            self.mark_slimed(now.t);
        }
        self.see_charge(now.charge, now.t);
        if let Some(wall) = now.wall {
            let (fw, fh) = self.fine;
            self.land.walls(wall, fw, fh, u);
            self.wall_cells = self.walls_of();
            // a bird on a wall broken under it goes up
            for b in &mut self.birds {
                if b.on_wall.is_some() && b.sitting() && !self.land.rock(b.x, b.y) {
                    b.fear = b.fear.max(1.5);
                }
            }
        }
        self.soldiers.set(now.soldiers.iter().filter(|s| s.2).map(|s| (s.0 / u, s.1 / u)));
        if self.trail.last().is_none_or(|p| now.t - p.2 >= 2.0 || now.t < p.2) {
            let alive: Vec<(f32, f32)> = now.soldiers.iter().filter(|s| s.2).map(|s| (s.0 / u, s.1 / u)).collect();
            if alive.is_empty() {
                self.trail.clear();
            } else {
                let k = alive.len() as f32;
                self.trail.push((alive.iter().map(|p| p.0).sum::<f32>() / k, alive.iter().map(|p| p.1).sum::<f32>() / k, now.t));
                self.trail.retain(|p| now.t - p.2 <= 40.0 && p.2 <= now.t);
            }
        }
        // Who splashes along: soldiers that moved over 2 cells a second
        // since the last step (the window draws several frames a step).
        if self.prev.len() != now.soldiers.len() {
            self.prev = vec![None; now.soldiers.len()];
            self.moving = vec![false; now.soldiers.len()];
        }
        if now.stepped {
            let dt = (now.t - self.prev_t).max(1e-3);
            for (k, s) in now.soldiers.iter().enumerate() {
                let p = (s.0 / u, s.1 / u);
                self.moving[k] = s.2 && self.prev[k].is_some_and(|q| hyp(p.0 - q.0, p.1 - q.1) / dt > 2.0);
                self.prev[k] = s.2.then_some(p);
            }
            self.prev_t = now.t;
            self.hear(now);
        }
        self.lunge = now.front.filter(|f| f.lunging >= LUNGE_MIN).map(|f| (f.at.0 / u, f.at.1 / u));
        self.turrets.clear();
        self.turrets.extend(now.turrets.iter().map(|&(x, y)| (x / u, y / u)));
        self.ripe.retain(|r| r.2 > now.t);
        self.wall_ban.retain(|b| b.2 > now.t);
        self.stirs_now();
        self.wading.clear();
        for (k, s) in now.soldiers.iter().enumerate() {
            let p = (s.0 / u, s.1 / u);
            if s.2 && self.land.wet(p.0, p.1) {
                self.wading.push((p.0, p.1, if self.moving[k] { 1.0 } else { 0.45 }));
            }
        }
        // a herd wading a ford puts the fish off it too, and one running
        // along the bank (X1)
        self.hooves.clear();
        for g in &self.grazers {
            if g.wade == WADE_IN && self.land.wet(g.x, g.y) {
                self.wading.push((g.x, g.y, 0.6));
            } else if g.alarmed && hyp(g.vx, g.vy) > 2.0 && self.land.at(&self.land.d_out, g.x, g.y) < 5.0 {
                self.hooves.push((g.x, g.y));
            }
        }
        let t1 = now.t;
        if t1 <= self.t {
            self.t = self.t.min(t1);
            return;
        }
        if t1 - self.t > MOST {
            self.t = t1 - MOST;
        }
        self.shooters.retain(|s| s.2 > self.t - 0.3);
        self.lanes.retain(|l| l.1.until > self.t);
        let steps = ((t1 - self.t) / SUB).ceil().max(1.0) as usize;
        let dt = (t1 - self.t) / steps as f32;
        for _ in 0..steps {
            self.shooter_pts.set(self.shooters.iter().filter(|s| s.2 > self.t - 0.3).map(|s| (s.0, s.1)));
            self.step_birds(dt);
            self.step_fish(dt);
            self.step_grazers(dt);
            self.raptors.step(dt, self.t, &self.shot_log);
            self.wading_birds.step(dt, self.t, &self.land, &self.soldiers, &self.slime, &self.shot_log);
            self.lizards.step(dt, self.t, &self.soldiers, &self.slime, &self.shot_log);
            self.t += dt;
        }
        self.t = t1;
    }

    /// This step's gunfire: who fired, their lines of fire, and where the
    /// bolts flew and fly next (the mock-up's tracers on the frame and
    /// the 25 cells ahead of each).
    fn hear(&mut self, now: &Now) {
        let u = self.u;
        let t = now.t;
        self.shot_log.retain(|q| q.2 > t - 10.0);
        if self.shot_log.len() > 512 {
            let cut = self.shot_log.len() - 512;
            self.shot_log.drain(..cut);
        }
        for &(from, to, fired, by) in now.shots {
            let (a, b) = ((from.0 / u, from.1 / u), (to.0 / u, to.1 / u));
            self.burn(a, b, t + 0.8);
            if fired {
                for p in [a, b] {
                    if !self.shot_log.iter().any(|q| q.2 > t - 1.0 && hyp(q.0 - p.0, q.1 - p.1) < 6.0) {
                        self.shot_log.push((p.0, p.1, t));
                    }
                }
                self.shooters.push((a.0, a.1, t));
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let l = hyp(dx, dy);
                if l > 1.0 {
                    let reach = (l + 10.0).min(60.0);
                    let lane = Lane { a, b: (a.0 + dx / l * reach, a.1 + dy / l * reach), until: t + 1.0 };
                    match self.lanes.iter_mut().find(|x| x.0 == by) {
                        Some(x) => x.1 = lane,
                        None => self.lanes.push((by, lane)),
                    }
                }
            }
        }
        for &(at, dir, left) in now.bullets {
            let a = (at.0 / u, at.1 / u);
            let r = (left / u).min(25.0);
            self.burn(a, (a.0 + dir.0 * r, a.1 + dir.1 * r), t + 0.7);
        }
    }

    fn burn(&mut self, a: (f32, f32), b: (f32, f32), until: f32) {
        let l = hyp(b.0 - a.0, b.1 - a.1);
        let n = (l / (FIRE_CELL * 0.5)).ceil().max(1.0) as usize;
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let (x, y) = (lerp(a.0, b.0, k) / FIRE_CELL, lerp(a.1, b.1, k) / FIRE_CELL);
            if x < 0.0 || y < 0.0 || x as usize >= self.fw || y as usize >= self.fh {
                continue;
            }
            let c = &mut self.fire[y as usize * self.fw + x as usize];
            *c = c.max(until);
        }
    }

    /// How far to the nearest live fire cell, up to 9 (the mock-up's
    /// `fire_d`), and the way out of it.
    fn fire_d(&self, x: f32, y: f32) -> (f32, (f32, f32)) {
        let (cx, cy) = ((x / FIRE_CELL).floor() as i32, (y / FIRE_CELL).floor() as i32);
        let mut best = (9.5f32, (0.0, 0.0));
        let r = 5;
        for j in -r..=r {
            for i in -r..=r {
                let (gx, gy) = (cx + i, cy + j);
                if gx < 0 || gy < 0 || gx as usize >= self.fw || gy as usize >= self.fh {
                    continue;
                }
                if self.fire[gy as usize * self.fw + gx as usize] <= self.t {
                    continue;
                }
                let (px, py) = ((gx as f32 + 0.5) * FIRE_CELL, (gy as f32 + 0.5) * FIRE_CELL);
                let d = hyp(x - px, y - py);
                if d < best.0 {
                    best = (d, ((x - px) / d.max(0.1), (y - py) / d.max(0.1)));
                }
            }
        }
        best
    }

    // ---------------------------------------------------------------- birds
    /// What frightens a bird at (x, y): slime near it, soldiers within 18
    /// cells, a volley within 60; and the way away (`Birds.threat`).
    /// The third value: the share of it that is the slime's, its front's
    /// or a fire's (tier A, 12-11), for the clatter and the circling.
    fn threat(&self, x: f32, y: f32, alt: f32, ground: bool) -> (f32, (f32, f32), f32) {
        let low = (1.0 - alt) * (1.0 - alt);
        let (mut f, mut sx, mut sy) = (0.0f32, 0.0f32, 0.0f32);
        // The front stirring near: a launch or a knot of holders within
        // `STIR_R` flushes a roost (over 1.0 within about 19 cells).
        let (sf, (sax, say)) = self.stirred(x, y);
        if sf > 0.0 {
            let w = 1.6 * sf * low;
            let n = hyp(sax, say).max(1e-6);
            f += w;
            sx += sax / n * 10.0 * w;
            sy += say / n * 10.0 * w;
        }
        // Burning ground under it or near: up and away.
        if let Some((d, (hx, hy))) = self.heat_near(x, y, 10.0) {
            let w = (1.2 + 0.6 * (1.0 - d / 10.0)) * low;
            f += w;
            sx += hx * 10.0 * w;
            sy += hy * 10.0 * w;
        }
        let (n, (cx, cy)) = self.slime.near(x, y, 14.0);
        if n > 90.0 {
            let w = (n / 200.0).min(3.0) * low;
            f += w;
            sx += (x - cx) * w;
            sy += (y - cy) * w;
        }
        // Slime a few cells off, however little: a bird up in a crown
        // minds a thin scatter below less than one feeding on the ground.
        let k2 = if ground { 6.0 } else { 12.0 };
        let (n2, (c2x, c2y)) = self.slime.near(x, y, 4.0);
        if n2 > k2 {
            let w = (n2 / k2).min(3.0) * low;
            f += w;
            sx += (x - c2x) * w;
            sy += (y - c2y) * w;
        }
        let slimy = f;
        self.soldiers.within(x, y, 18.0, |(qx, qy), d| {
            let w = (1.6 * (1.0 - d / 18.0) + 0.4) * low;
            f += w;
            sx += (x - qx) / d.max(1.0) * 10.0 * w;
            sy += (y - qy) / d.max(1.0) * 10.0 * w;
        });
        // A rifle volley flushes a perched bird well beyond a soldier's
        // reach: within 45 cells, fading out by 60.
        if let Some(((qx, qy), d)) = self.shooter_pts.nearest(x, y, 60.0) {
            let w = if d < 45.0 { 1.0 + 0.6 * (1.0 - d / 45.0) } else { (60.0 - d) / 15.0 };
            f += w;
            sx += (x - qx) / d.max(1.0) * 10.0 * w;
            sy += (y - qy) / d.max(1.0) * 10.0 * w;
        }
        (f, (sx, sy), if f > 1e-6 { slimy / f } else { 0.0 })
    }

    fn step_birds(&mut self, dt: f32) {
        self.mobbing();
        let t = self.t;
        let n = self.birds.len();
        // A sentinel's bolt puts up the birds near it, away from it (X1):
        // a ground flock within 30, a crown within 20.
        if self.bird_calls.iter().any(|c| t >= c.0) {
            let due: Vec<(f32, f32, f32)> = self.bird_calls.iter().copied().filter(|c| t >= c.0).collect();
            self.bird_calls.retain(|c| t < c.0);
            for (_, x, y) in due {
                let mut up = false;
                for b in self.birds.iter_mut().filter(|b| b.sitting()) {
                    let d = hyp(b.x - x, b.y - y);
                    if d < if b.ground { 30.0 } else { 20.0 } {
                        let n = d.max(1e-3);
                        b.fear = b.fear.max(1.2);
                        b.fdir = Some(((b.x - x) / n, (b.y - y) / n));
                        up = true;
                    }
                }
                self.tally[15] += u32::from(up);
            }
        }
        for i in 0..n {
            let b = &self.birds[i];
            if b.state == Wing::Gone {
                continue;
            }
            let alt = if b.flying() { b.alt } else { 0.0 };
            let (mut f, mut away, mut slimy) = self.threat(b.x, b.y, alt, b.ground && b.sitting());
            // Its flock heard a launch: up, away from it.
            if b.sitting() {
                if let Some(h) = self.heard.iter().find(|h| h.0 == b.flock && h.3 > t) {
                    let (dx, dy) = (b.x - h.1, b.y - h.2);
                    let n = hyp(dx, dy).max(1e-3);
                    f = f.max(1.3);
                    away = (dx / n * 10.0, dy / n * 10.0);
                    slimy = slimy.max(1.0);
                }
            }
            // A roost that burns lifts its birds.
            let burnt = b.sitting() && b.roost.and_then(|r| r.tree).is_some_and(|k| self.crowns.trees[k].bare);
            let b = &mut self.birds[i];
            if f > 1.0 && f >= b.fear * (-dt / 2.5).exp() {
                b.slimed = slimy > 0.5;
            }
            b.fear = (b.fear * (-dt / 2.5).exp()).max(f);
            if burnt {
                b.fear = b.fear.max(1.5);
            }
            b.away = away;
        }
        // Take-off: its own fear, or the call of its flock's first up.
        for i in 0..n {
            if !self.birds[i].sitting() {
                continue;
            }
            if self.birds[i].fear > 1.0 && self.birds[i].go_at.is_none() {
                self.birds[i].go_at = Some(t);
                self.flushed(i);
            }
            if self.birds[i].go_at.is_some_and(|g| t >= g) {
                self.take_off(i);
                let (bx, by, fl, fdir) = (self.birds[i].x, self.birds[i].y, self.birds[i].flock, self.birds[i].fdir);
                for j in 0..n {
                    if j == i {
                        continue;
                    }
                    let o = &self.birds[j];
                    if o.flock == fl && o.sitting() && o.go_at.is_none() && hyp(o.x - bx, o.y - by) < 16.0 {
                        let d = 0.04 + self.rng.f() * 0.21; // a flock lifts within a quarter second
                        let o = &mut self.birds[j];
                        o.go_at = Some(t + d);
                        o.fdir = fdir;
                    }
                }
            }
        }
        self.circles_end();
        self.calm_flights(dt);
        for i in 0..n {
            if let Some((at, tree)) = self.birds[i].go_calm {
                if t >= at {
                    self.birds[i].go_calm = None;
                    if self.birds[i].sitting() && self.birds[i].fear < 0.6 && !self.crowns.trees[tree].bare {
                        self.calm_flight(i, tree);
                    }
                }
            }
        }
        for i in 0..n {
            match self.birds[i].state {
                Wing::Perch | Wing::Hop => self.sit(i, dt),
                Wing::Fly | Wing::Land => self.fly(i, dt),
                Wing::Gone => {}
            }
        }
        self.come_back();
    }

    /// A bird frightened up first of its flock: if the slime, its front
    /// or a fire did it, the clatter is heard (`CLATTER_EVERY`), and a
    /// roost put up by slime hidden under its own crown circles the crown
    /// first, unless soldiers, shots, the front or a fire are near it.
    fn flushed(&mut self, i: usize) {
        let t = self.t;
        let (bx, by, fl) = (self.birds[i].x, self.birds[i].y, self.birds[i].flock);
        // The herds near hear the birds go up and lift their heads to
        // them, a beat later (X1).
        if t >= self.flocks[fl].call_t {
            self.flocks[fl].call_t = t + 5.0;
            for hk in 0..self.herds.len() {
                if self.herd_at(hk).is_some_and(|m| hyp(m.0 - bx, m.1 - by) < HEADS_R) && !self.head_calls.iter().any(|c| c.1 == hk) {
                    let at = t + 0.4 + 0.5 * self.rng.f();
                    self.head_calls.push((at, hk, bx, by));
                    self.tally[13] += 1;
                }
            }
        }
        let b = &self.birds[i];
        if !b.slimed {
            return;
        }
        if t - self.clatter_t >= CLATTER_EVERY {
            let n = self.birds.iter().filter(|o| o.flock == fl && o.sitting() && hyp(o.x - bx, o.y - by) < 16.0).count() as u32;
            if n >= 3 {
                self.flushes.push(((bx * self.u, by * self.u), n));
                self.clatter_t = t;
                self.tally[0] += 1;
            }
        }
        let Some(k) = b.roost.and_then(|r| r.tree) else { return };
        if b.ground || self.flocks[fl].circle.is_some() {
            return;
        }
        let tr = self.crowns.trees[k];
        // slime under the crown, hidden by it
        if self.slime.near(tr.x, tr.y, tr.r * 0.8).0 < 12.0 {
            return;
        }
        let r = 18.0 + 7.0 * self.rng.f();
        if self.soldiers.any_within(tr.x, tr.y, 45.0 + r) || self.shooter_pts.any_within(tr.x, tr.y, 60.0) || self.stirred(tr.x, tr.y).0 > 0.0 || self.heat_near(tr.x, tr.y, r).is_some() {
            return;
        }
        let passes = 1.0 + 0.6 * self.rng.f();
        let way = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
        let until = t + 1.5 + passes * TAU * r / CIRCLE_PACE;
        self.flocks[fl].circle = Some(Circle { x: tr.x, y: tr.y, r, way, until, mob: false, seen: t });
        self.tally[1] += 1;
    }

    /// Birds mob a lone piece of slime (12-12, idea B1), as crows mob a
    /// hawk: a calm flock of 4 or more in a crown within `MOB_R` rises and
    /// circles it low, following it as it moves, until it is gone, grows
    /// or joins the body (`Slime::lone` no longer finds it), or a soldier
    /// or a shot breaks the circle (`circles_end`). Looked at once a second.
    fn mobbing(&mut self) {
        let t = self.t;
        if t < self.mob_at {
            return;
        }
        self.mob_at = t + 1.0;
        let mut mobs = Vec::new();
        for fl in 0..self.flocks.len() {
            let Some(c) = self.flocks[fl].circle.filter(|c| c.mob && t < c.until) else { continue };
            let p = self.slime.pieces.iter().map(|p| (hyp(p.0 - c.x, p.1 - c.y), p)).filter(|p| p.0 < 15.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| *p.1);
            if let (Some((x, y, _)), Some(cc)) = (p, self.flocks[fl].circle.as_mut()) {
                cc.x += (x - cc.x) * 0.5;
                cc.y += (y - cc.y) * 0.5;
                cc.seen = t;
                mobs.push((cc.x, cc.y));
            } else if let Some(cc) = self.flocks[fl].circle.as_mut() {
                if t - cc.seen > 2.0 {
                    cc.until = t;
                } else {
                    mobs.push((cc.x, cc.y));
                }
            }
        }
        let pieces = self.slime.pieces.clone();
        let was = std::mem::replace(&mut self.piece_was, pieces.iter().map(|p| (p.0, p.1)).collect());
        for (x, y, _) in pieces {
            if mobs.len() >= MOB_MOST {
                return;
            }
            // a piece that has held together a second, not loose walkers
            // passing in a knot
            if !was.iter().any(|w| hyp(w.0 - x, w.1 - y) < 6.0) {
                continue;
            }
            if mobs.iter().any(|m| hyp(m.0 - x, m.1 - y) < 20.0) || self.soldiers.any_within(x, y, 45.0) || self.shooter_pts.any_within(x, y, 60.0) {
                continue;
            }
            let mut best: Option<(f32, usize)> = None;
            for fl in 0..self.flocks.len() {
                let f = &self.flocks[fl];
                if !f.tree || f.circle.is_some() || t < f.mob_t {
                    continue;
                }
                let mem: Vec<&Bird> = self.birds.iter().filter(|b| b.flock == fl && b.sitting() && !b.ground && b.fear < 0.3 && b.go_calm.is_none() && b.go_at.is_none() && b.on_wall.is_none()).collect();
                if mem.len() < 4 {
                    continue;
                }
                let k = mem.len() as f32;
                let (hx, hy) = (mem.iter().map(|b| b.x).sum::<f32>() / k, mem.iter().map(|b| b.y).sum::<f32>() / k);
                let d = hyp(hx - x, hy - y);
                if d < MOB_R && best.is_none_or(|b| d < b.0) {
                    best = Some((d, fl));
                }
            }
            let Some((_, fl)) = best else { continue };
            let r = 10.0 + 4.0 * self.rng.f();
            let way = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
            let until = t + 15.0 + 10.0 * self.rng.f();
            self.flocks[fl].circle = Some(Circle { x, y, r, way, until, mob: true, seen: t });
            self.flocks[fl].mob_t = t + MOB_REST;
            for i in 0..self.birds.len() {
                let b = &self.birds[i];
                if b.flock != fl || !b.sitting() || b.ground {
                    continue;
                }
                let (dx, dy) = (x - b.x, y - b.y);
                let n = hyp(dx, dy).max(1e-3);
                let d = 0.05 + 0.5 * self.rng.f();
                let b = &mut self.birds[i];
                b.go_at = Some(t + d);
                b.fdir = Some((dx / n, dy / n));
            }
            self.tally[10] += 1;
            mobs.push((x, y));
        }
    }

    /// Circles end on time, or at once when a soldier comes within 45 of
    /// a circling bird or a shot is fired within 60 of it: the flock flies
    /// on out from the crown and drops into a quiet one as any other.
    fn circles_end(&mut self) {
        let t = self.t;
        for fl in 0..self.flocks.len() {
            let Some(c) = self.flocks[fl].circle else { continue };
            let mut done = t >= c.until;
            if !done {
                done = self.birds.iter().any(|b| b.flock == fl && b.state == Wing::Fly && (self.soldiers.any_within(b.x, b.y, 45.0) || self.shooter_pts.any_within(b.x, b.y, 60.0)));
            }
            if !done {
                continue;
            }
            self.flocks[fl].circle = None;
            for b in self.birds.iter_mut().filter(|b| b.flock == fl && b.state == Wing::Fly) {
                let (dx, dy) = (b.x - c.x, b.y - c.y);
                let n = hyp(dx, dy).max(1e-3);
                // out, on its way round
                let (ox, oy) = (dx / n * 0.6 - dy / n * c.way * 0.8, dy / n * 0.6 + dx / n * c.way * 0.8);
                let m = hyp(ox, oy).max(1e-6);
                b.fdir = Some((ox / m, oy / m));
                b.up_t = t - 1.0;
                b.home = (c.x, c.y);
            }
        }
    }

    /// A quiet stretch of the squad's wall 15-80 cells from (hx, hy) for
    /// a few birds of a calm roost (idea 3; the review, 12-11: specks on
    /// the defences burst over every assault, so only far from soldiers,
    /// turrets, shots and slime, and not one left in the last minute).
    fn quiet_wall(&mut self, hx: f32, hy: f32) -> Option<(f32, f32)> {
        if self.wall_cells.is_empty() {
            return None;
        }
        for _ in 0..16 {
            let p = self.wall_cells[self.rng.int(0, self.wall_cells.len())];
            let d = hyp(p.0 - hx, p.1 - hy);
            if !(15.0 < d && d < 80.0)
                || self.soldiers.any_within(p.0, p.1, 60.0)
                || self.turrets.iter().any(|q| hyp(q.0 - p.0, q.1 - p.1) < 45.0)
                || self.shot_log.iter().any(|q| hyp(q.0 - p.0, q.1 - p.1) < 60.0)
                || self.wall_ban.iter().any(|q| hyp(q.0 - p.0, q.1 - p.1) < 30.0)
                || self.slime.near(p.0, p.1, 15.0).0 > 0.0
                || self.stirred(p.0, p.1).0 > 0.0
                || self.heat_near(p.0, p.1, 20.0).is_some()
                || !self.line_clear((hx, hy), p, 30.0)
            {
                continue;
            }
            return Some(p);
        }
        None
    }

    /// Wall cells within `r` of (x, y), 1.6 apart from `taken`.
    fn wall_spot(&mut self, x: f32, y: f32, r: f32, taken: &[(f32, f32)]) -> Option<(f32, f32)> {
        let near: Vec<(f32, f32)> = self.wall_cells.iter().copied().filter(|q| hyp(q.0 - x, q.1 - y) < r && taken.iter().all(|t| hyp(q.0 - t.0, q.1 - t.1) > 1.6)).collect();
        (!near.is_empty()).then(|| near[self.rng.int(0, near.len())])
    }

    /// Calm flights: birds do not sit in one tree for long; now and then
    /// two to four of a quiet roost move to another crown 15-70 cells off,
    /// away from soldiers and slime, a few at a time.
    fn calm_flights(&mut self, dt: f32) {
        let t = self.t;
        // A ground flock put up into the crowns (the review, 12-08: the
        // mock-up ran 20 s, and in a game every clearing's flock ended up
        // in the trees for good): once it all sits there, its clock to
        // come down starts.
        if self.flocks.iter().any(|f| f.forage && f.calm_t.is_infinite()) {
            let mut up = vec![(0u32, 0u32); self.flocks.len()];
            for b in &self.birds {
                if b.state != Wing::Gone {
                    up[b.flock].1 += 1;
                    if b.sitting() && !b.ground {
                        up[b.flock].0 += 1;
                    }
                }
            }
            for (fl, f) in self.flocks.iter_mut().enumerate() {
                if f.forage && f.calm_t.is_infinite() && up[fl].0 > 0 && up[fl].0 == up[fl].1 {
                    f.calm_t = 15.0 + 20.0 * self.rng.f();
                }
            }
        }
        // Birds on a wall go back to their crown after a while.
        for i in 0..self.birds.len() {
            let b = &self.birds[i];
            if let Some((until, k)) = b.on_wall {
                if b.state == Wing::Perch && t >= until && b.fear < 0.3 && b.go_calm.is_none() {
                    self.birds[i].on_wall = None;
                    if self.crowns.trees[k].bare {
                        self.birds[i].fear = 1.1;
                    } else {
                        self.calm_flight(i, k);
                    }
                }
            }
        }
        for fl in 0..self.flocks.len() {
            if self.flocks[fl].forage {
                self.flocks[fl].calm_t -= dt;
                if self.flocks[fl].calm_t <= 0.0 {
                    self.drop_to_grass(fl);
                }
                continue;
            }
            if !self.flocks[fl].tree {
                continue;
            }
            self.flocks[fl].calm_t -= dt;
            if self.flocks[fl].calm_t > 0.0 {
                continue;
            }
            self.flocks[fl].calm_t = 20.0 + 15.0 * self.rng.f();
            let mem: Vec<usize> = (0..self.birds.len()).filter(|&i| {
                let b = &self.birds[i];
                b.flock == fl && b.sitting() && b.fear < 0.3 && b.go_calm.is_none() && !b.ground
            }).collect();
            if mem.len() < 3 {
                continue;
            }
            let k = mem.len() as f32;
            let hx = mem.iter().map(|&i| self.birds[i].x).sum::<f32>() / k;
            let hy = mem.iter().map(|&i| self.birds[i].y).sum::<f32>() / k;
            // Now and then a few go and sit on a quiet stretch of the
            // squad's wall instead, for half a minute or so.
            if self.rng.f() < 0.3 {
                if let Some(p) = self.quiet_wall(hx, hy) {
                    let go = self.rng.int(2, mem.len().min(4) + 1);
                    let mut pick = mem.clone();
                    let mut taken: Vec<(f32, f32)> = Vec::new();
                    let stay = 25.0 + 20.0 * self.rng.f();
                    self.tally[3] += 1;
                    for j in 0..go {
                        let r = self.rng.int(j, pick.len());
                        pick.swap(j, r);
                        let Some(spot) = self.wall_spot(p.0, p.1, 5.0, &taken) else { break };
                        taken.push(spot);
                        let i = pick[j];
                        let home = self.birds[i].roost.and_then(|r| r.tree);
                        let Some(home) = home else { continue };
                        let cruise = 24.0 + 6.0 * self.rng.f();
                        let b = &mut self.birds[i];
                        b.tx = spot.0;
                        b.ty = spot.1;
                        let h = (spot.1 - b.y).atan2(spot.0 - b.x);
                        b.vx = 8.0 * h.cos();
                        b.vy = 8.0 * h.sin();
                        b.state = Wing::Land;
                        b.roost = Some(Roost { x: p.0, y: p.1, r: 5.0, tree: None });
                        b.ground = true;
                        b.up_t = t;
                        b.home = (b.x, b.y);
                        b.calm = 0.0;
                        b.cruise = cruise;
                        b.go_at = None;
                        b.fdir = None;
                        b.on_wall = Some((t + stay + 0.2 * j as f32, home));
                    }
                    continue;
                }
            }
            let mut best: Option<(usize, f32)> = None;
            for &tk in &self.roost_trees {
                let tr = self.crowns.trees[tk];
                if tr.bare {
                    continue;
                }
                let d = hyp(tr.x - hx, tr.y - hy);
                if !(15.0 < d && d < 70.0) || self.soldiers.any_within(tr.x, tr.y, 45.0) || self.slime.near(tr.x, tr.y, 10.0).0 > 10.0 {
                    continue;
                }
                // nor over the squad on the way (the mock-up checked its
                // planned path; here, where the soldiers stand now)
                if !self.line_clear((hx, hy), (tr.x, tr.y), 30.0) {
                    continue;
                }
                // a crown not landed in yet before one that has, and a
                // higher one before a lower (12-11)
                let ridge = 0.6 * ((self.land.elev(tr.x, tr.y) - self.land.elev(hx, hy)) / 8.0).clamp(-1.0, 1.0);
                let sc = self.used[tk] as f32 + self.rng.f() - ridge;
                if best.is_none_or(|b| sc < b.1) {
                    best = Some((tk, sc));
                }
            }
            let Some((tk, _)) = best else { continue };
            self.used[tk] += 1;
            let go = self.rng.int(2, mem.len().min(4) + 1);
            let mut pick = mem.clone();
            for j in 0..go {
                let i = self.rng.int(j, pick.len());
                pick.swap(j, i);
                let at = t + 0.25 * j as f32 + 0.3 * self.rng.f();
                self.birds[pick[j]].go_calm = Some((at, tk));
            }
        }
    }

    /// No soldier within `r` of the line from `a` to `b`.
    fn line_clear(&self, a: (f32, f32), b: (f32, f32), r: f32) -> bool {
        let n = (hyp(b.0 - a.0, b.1 - a.1) / 10.0).ceil().max(1.0) as usize;
        (0..=n).all(|k| {
            let f = k as f32 / n as f32;
            !self.soldiers.any_within(lerp(a.0, b.0, f), lerp(a.1, b.1, f), r)
        })
    }

    /// Open grass a ground flock may feed on.
    fn open_grass(&self, x: f32, y: f32) -> bool {
        let l = &self.land;
        l.inside(x, y, 12.0)
            && l.at(&l.plant_s, x, y) > 0.25
            && l.at(&l.d_out, x, y) > 3.0
            && l.at(&l.d_rock, x, y) > 3.0
            && l.at(&l.d_crys, x, y) > 8.0
            && self.slime.near(x, y, 22.0).0 <= 0.0
            && Self::far_from(&self.nests, x, y, 70.0)
            && ![(0.0, 0.0), (4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)].iter().any(|&(dx, dy)| self.crowns.inside(x + dx, y + dy))
    }

    /// A ground flock sat calm in the crowns drops to open grass 15-80
    /// cells off, clear of the squad, and feeds there again.
    fn drop_to_grass(&mut self, fl: usize) {
        let t = self.t;
        let mem: Vec<usize> = (0..self.birds.len()).filter(|&i| self.birds[i].flock == fl && self.birds[i].state != Wing::Gone).collect();
        if mem.is_empty() {
            self.flocks[fl].calm_t = f32::INFINITY;
            return;
        }
        if mem.iter().any(|&i| {
            let b = &self.birds[i];
            !b.sitting() || b.ground || b.fear > 0.3 || b.go_calm.is_some()
        }) {
            self.flocks[fl].calm_t = 5.0;
            return;
        }
        let k = mem.len() as f32;
        let hx = mem.iter().map(|&i| self.birds[i].x).sum::<f32>() / k;
        let hy = mem.iter().map(|&i| self.birds[i].y).sum::<f32>() / k;
        let mut spot = None;
        // Life comes back (12-12): first, ground the slime has left or a
        // drained crystal's edge within 100 cells, the nearest first (a
        // crystal 40 nearer), as the herds weigh it.
        let mut back: Vec<(f32, f32, f32)> = self.back_spots().into_iter().map(|(x, y, c)| (x, y, hyp(x - hx, y - hy) - if c { 40.0 } else { 0.0 })).filter(|p| hyp(p.0 - hx, p.1 - hy) <= 100.0).collect();
        back.sort_by(|a, b| a.2.total_cmp(&b.2));
        'back: for &(bx, by, _) in back.iter().take(3) {
            for _ in 0..12 {
                let a = self.rng.f() * TAU;
                let r = self.rng.f() * 10.0;
                let (x, y) = (bx + r * a.cos(), by + r * a.sin());
                if self.open_grass(x, y) && !self.soldiers.any_within(x, y, 45.0) && self.line_clear((hx, hy), (x, y), 30.0) {
                    spot = Some((x, y));
                    self.tally[9] += 1;
                    break 'back;
                }
            }
        }
        for _ in 0..60 {
            if spot.is_some() {
                break;
            }
            let a = self.rng.f() * TAU;
            let r = 15.0 + 65.0 * self.rng.f();
            let (x, y) = (hx + r * a.cos(), hy + r * a.sin());
            if self.open_grass(x, y) && !self.soldiers.any_within(x, y, 45.0) && self.line_clear((hx, hy), (x, y), 30.0) {
                spot = Some((x, y));
                break;
            }
        }
        let Some((cx, cy)) = spot else {
            self.flocks[fl].calm_t = 20.0;
            return;
        };
        self.flocks[fl].calm_t = f32::INFINITY;
        let roost = Roost { x: cx, y: cy, r: 5.0, tree: None };
        let mut placed: Vec<(f32, f32)> = Vec::new();
        for &i in &mem {
            let mut p = (cx, cy);
            for _ in 0..20 {
                let a = self.rng.f() * TAU;
                let r = self.rng.f() * 5.0;
                p = (cx + r * a.cos(), cy + r * a.sin());
                if placed.iter().all(|&(u0, v0)| hyp(p.0 - u0, p.1 - v0) > 1.6) && !self.land.wet(p.0, p.1) && !self.land.rock(p.0, p.1) {
                    break;
                }
            }
            placed.push(p);
            let cruise = 24.0 + 6.0 * self.rng.f();
            let bound = self.rng.f() * 0.5;
            let b = &mut self.birds[i];
            b.tx = p.0;
            b.ty = p.1;
            let h = (p.1 - b.y).atan2(p.0 - b.x);
            b.vx = 8.0 * h.cos();
            b.vy = 8.0 * h.sin();
            b.state = Wing::Land;
            b.roost = Some(roost);
            b.ground = true;
            b.up_t = t;
            b.home = (b.x, b.y);
            b.calm = 0.0;
            b.cruise = cruise;
            b.bound = bound;
            b.go_at = None;
            b.fdir = None;
        }
    }

    /// Each to its own twig of tree `tk`, 1.6 cells from the others.
    fn twig(&mut self, tk: usize, taken: &[(f32, f32)]) -> (f32, f32) {
        let tr = self.crowns.trees[tk];
        let mut p = (tr.x, tr.y);
        for _ in 0..12 {
            let a = self.rng.f() * TAU;
            let r = self.rng.f() * tr.r * 0.75;
            p = (tr.x + r * a.cos(), tr.y + r * a.sin());
            if taken.iter().all(|&(u0, v0)| hyp(p.0 - u0, p.1 - v0) > 1.6) {
                break;
            }
        }
        p
    }

    fn calm_flight(&mut self, i: usize, tk: usize) {
        let others: Vec<(f32, f32)> = self
            .birds
            .iter()
            .enumerate()
            .filter(|(j, o)| *j != i && o.roost.and_then(|r| r.tree) == Some(tk) && matches!(o.state, Wing::Land | Wing::Perch | Wing::Hop))
            .map(|(_, o)| if o.state == Wing::Land { (o.tx, o.ty) } else { (o.x, o.y) })
            .collect();
        let (tx, ty) = self.twig(tk, &others);
        let tr = self.crowns.trees[tk];
        let cruise = 24.0 + 6.0 * self.rng.f();
        let bound = self.rng.f() * 0.5;
        let t = self.t;
        let b = &mut self.birds[i];
        b.tx = tx;
        b.ty = ty;
        let h = (ty - b.y).atan2(tx - b.x);
        b.vx = 8.0 * h.cos();
        b.vy = 8.0 * h.sin();
        b.state = Wing::Land;
        b.roost = Some(Roost { x: tr.x, y: tr.y, r: tr.r, tree: Some(tk) });
        b.ground = false;
        b.up_t = t;
        b.home = (b.x, b.y);
        b.calm = 0.0;
        b.cruise = cruise;
        b.bound = bound;
        b.go_at = None;
        b.fdir = None;
    }

    fn take_off(&mut self, i: usize) {
        let t = self.t;
        if self.birds[i].fdir.is_none() {
            let b = &self.birds[i];
            let (ax, ay) = b.away;
            let a0 = if hyp(ax, ay) > 1e-6 { ay.atan2(ax) } else { self.rng.f() * TAU };
            // The line out: the heading nearest "away" whose first 40
            // cells keep 15 cells from every soldier.
            let (bx, by) = (b.x, b.y);
            let mut near: Vec<(f32, f32)> = Vec::new();
            self.soldiers.within(bx, by, 56.0, |p, _| near.push(p));
            // Put up by the slime or its front (tier A), it keeps well
            // clear of the squad: the front's frights sit near the fight.
            let keeps: &[f32] = if b.slimed { &[30.0, 15.0] } else { &[15.0] };
            self.soldiers.within(bx, by, if b.slimed { 72.0 } else { 56.0 }, |p, _| {
                if !near.contains(&p) {
                    near.push(p);
                }
            });
            let mut best = None;
            'keep: for &keep in keeps {
                for k in 0..24 {
                    let da = if k == 0 { 0.0 } else { (k / 2 + 1) as f32 * 0.13 * if k % 2 == 1 { 1.0 } else { -1.0 } };
                    let a = a0 + da;
                    let clear = (1..=8).all(|s| {
                        let r = 5.0 * s as f32;
                        let (px, py) = (bx + a.cos() * r, by + a.sin() * r);
                        near.iter().all(|&(qx, qy)| hyp(px - qx, py - qy) > keep)
                    });
                    if clear {
                        best = Some(a);
                        break 'keep;
                    }
                }
            }
            let a = best.unwrap_or(a0);
            self.birds[i].fdir = Some((a.cos(), a.sin()));
        }
        if self.birds[i].on_wall.take().is_some() {
            let b = &self.birds[i];
            self.wall_ban.push((b.x, b.y, t + 60.0));
        }
        let (fx, fy) = self.birds[i].fdir.unwrap();
        let ang = fy.atan2(fx) + (self.rng.f() - 0.5) * 0.7;
        let sp = 18.0 + 5.0 * self.rng.f();
        let cruise = 40.0 + 8.0 * self.rng.f(); // soldiers walk about 20 cells a second
        let bound = self.rng.f() * 0.5;
        let b = &mut self.birds[i];
        b.vx = sp * ang.cos();
        b.vy = sp * ang.sin();
        b.state = Wing::Fly;
        b.up_t = t;
        b.home = (b.x, b.y);
        b.calm = 0.0;
        b.cruise = cruise;
        b.bound = bound;
        b.go_at = None;
        b.roost = None;
        b.look_t = 0.0;
    }

    fn sit(&mut self, i: usize, dt: f32) {
        let rng_turn = self.rng.f();
        let b = &mut self.birds[i];
        b.phase += dt * if b.ground { TAU * 2.5 } else { 2.0 };
        b.turn_t -= dt;
        if b.state == Wing::Perch {
            b.hop -= dt;
            if b.ground && b.turn_t <= 0.0 {
                b.gh += (rng_turn - 0.5) * 1.05; // up to 30 degrees
                b.turn_t = 1.0 + 2.0 * self.rng.f();
            }
            if self.birds[i].hop < 0.0 {
                let b = self.birds[i].clone();
                let r0 = b.roost.unwrap_or(Roost { x: b.x, y: b.y, r: 3.0, tree: None });
                let mut target = None;
                for _ in 0..8 {
                    let (tx, ty) = if b.ground {
                        // a short hop on, roughly the way it faces, back
                        // toward the flock when it strays
                        let mut a = b.gh + (self.rng.f() - 0.5) * 1.6;
                        let r = 0.8 + 1.7 * self.rng.f();
                        let (mut tx, mut ty) = (b.x + r * a.cos(), b.y + r * a.sin());
                        if hyp(tx - r0.x, ty - r0.y) > 6.0 {
                            a = (r0.y - b.y).atan2(r0.x - b.x) + (self.rng.f() - 0.5) * 0.8;
                            tx = b.x + r * a.cos();
                            ty = b.y + r * a.sin();
                        }
                        (tx, ty)
                    } else {
                        let a = self.rng.f() * TAU;
                        let r = self.rng.f() * r0.r * 0.8;
                        (r0.x + r * a.cos(), r0.y + r * a.sin())
                    };
                    let free = self.birds.iter().enumerate().all(|(j, o)| {
                        j == i || o.flock != b.flock || !o.sitting() || (hyp(o.x - tx, o.y - ty) > 1.6 && (o.state != Wing::Hop || hyp(o.tx - tx, o.ty - ty) > 1.6))
                    });
                    let dry = if b.on_wall.is_some() {
                        let i = self.land.idx(tx, ty);
                        self.land.rock[i] && !self.land.stone[i]
                    } else {
                        !b.ground || (!self.land.wet(tx, ty) && !self.land.rock(tx, ty))
                    };
                    if free && dry && self.land.at(&self.land.d_crys, tx, ty) > 3.0 {
                        target = Some((tx, ty));
                        break;
                    }
                }
                // no free spot: it stays (the mock-up's fourth check: birds stacked)
                let (tx, ty) = target.unwrap_or((b.x, b.y));
                let hop = if b.ground { 1.0 + self.rng.f() * 3.5 } else { 3.0 + self.rng.f() * 9.0 };
                let b = &mut self.birds[i];
                b.tx = tx;
                b.ty = ty;
                b.state = Wing::Hop;
                b.hop = hop;
                if b.ground && hyp(tx - b.x, ty - b.y) > 0.1 {
                    b.gh = (ty - b.y).atan2(tx - b.x);
                }
            }
        }
        let b = &mut self.birds[i];
        if b.state == Wing::Hop {
            let (dx, dy) = (b.tx - b.x, b.ty - b.y);
            let d = hyp(dx, dy);
            if d < 0.3 {
                b.state = Wing::Perch;
            } else {
                let sp = (d / dt).min(5.0);
                b.x += dx / d * sp * dt;
                b.y += dy / d * sp * dt;
            }
        }
        b.alt = lerp(b.alt, 0.0, 1.0 - (-dt * 6.0).exp());
        // The body turns to its new heading in little hops, up to a
        // fifth of a turn each, a tenth of a second apart, as a small bird
        // on the ground does (Scott 12-12 22:02Z: the animals spun on
        // their middles; this one turned smoothly at 10 radians a second).
        b.hop_t -= dt;
        let dh = wrap(b.gh - b.ghd);
        if dh.abs() > 0.05 && b.hop_t <= 0.0 {
            b.ghd = wrap(b.ghd + dh.clamp(-1.2, 1.2));
            b.hop_t = 0.1;
        }
    }

    fn fly(&mut self, i: usize, dt: f32) {
        let t = self.t;
        let (mut ax, mut ay) = (0.0f32, 0.0f32);
        // flock with its own flock only
        {
            let b = &self.birds[i];
            let (mut cx, mut cy, mut vx, mut vy, mut sepx, mut sepy, mut k) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0usize);
            for (j, o) in self.birds.iter().enumerate() {
                if j == i || o.flock != b.flock || !o.flying() {
                    continue;
                }
                let (dx, dy) = (o.x - b.x, o.y - b.y);
                let d = hyp(dx, dy);
                if d < 16.0 {
                    k += 1;
                    cx += o.x;
                    cy += o.y;
                    vx += o.vx;
                    vy += o.vy;
                    if d < 3.6 {
                        sepx -= dx / d.max(0.2) * (3.6 - d);
                        sepy -= dy / d.max(0.2) * (3.6 - d);
                    }
                }
            }
            if k > 0 {
                let kf = k as f32;
                ax += (cx / kf - b.x) * 0.6 + (vx / kf - b.vx) * 2.0;
                ay += (cy / kf - b.y) * 0.6 + (vy / kf - b.vy) * 2.0;
            }
            if b.state == Wing::Land && hyp(b.tx - b.x, b.ty - b.y) < 12.0 {
                ax = 0.0; // the last few cells in: each to its own twig
                ay = 0.0;
            } else {
                ax += sepx * 14.0;
                ay += sepy * 14.0;
            }
        }
        {
            let b = &mut self.birds[i];
            b.calm = if b.fear < 0.6 { b.calm + dt } else { 0.0 };
        }
        let circle = self.flocks[self.birds[i].flock].circle.filter(|c| t < c.until);
        if let (Some(c), Wing::Fly) = (circle, self.birds[i].state) {
            // round the crown that hid the slime: along the circle, eased
            // back onto it from inside or out, at a slower pace
            let b = &mut self.birds[i];
            let (dx, dy) = (b.x - c.x, b.y - c.y);
            let d = hyp(dx, dy).max(1.0);
            let k = ((c.r - d) / c.r).clamp(-1.0, 1.0) * 1.2;
            let (fx, fy) = (-dy / d * c.way + dx / d * k, dx / d * c.way + dy / d * k);
            let n = hyp(fx, fy).max(1e-6);
            b.fdir = Some((fx / n, fy / n));
            ax += (fx / n * CIRCLE_PACE - b.vx) * 1.6;
            ay += (fy / n * CIRCLE_PACE - b.vy) * 1.6;
            b.calm = 0.0;
        } else if self.birds[i].state == Wing::Fly {
            let b = &mut self.birds[i];
            // on along the flight's line, which drifts slowly
            let (mut fx, mut fy) = b.fdir.unwrap_or_else(|| {
                let n = hyp(b.vx, b.vy).max(1e-6);
                (b.vx / n, b.vy / n)
            });
            let drift = 0.25 * (t * 0.5 + b.flock as f32 * 1.7).sin() * dt;
            (fx, fy) = (fx * drift.cos() - fy * drift.sin(), fx * drift.sin() + fy * drift.cos());
            // a fresh fright bends the line away from it
            if b.fear > 1.0 {
                let (gx, gy) = b.away;
                if hyp(gx, gy) > 1e-6 {
                    let mut cur = fy.atan2(fx);
                    let dh = wrap(gy.atan2(gx) - cur);
                    if dh.abs() > 0.4 {
                        cur += dh.signum() * dh.abs().min(0.35 * dt);
                        fx = cur.cos();
                        fy = cur.sin();
                    }
                }
            }
            let n = hyp(fx, fy) + 1e-9;
            b.fdir = Some((fx / n, fy / n));
            let climb = ((t - b.up_t) / 1.2).min(1.0);
            let want = b.cruise * (0.6 + 0.4 * climb);
            ax += (fx / n * want - b.vx) * 1.6;
            ay += (fy / n * want - b.vy) * 1.6;
            // once calm and well away, the first to choose drops into a
            // quiet crown ahead and its flock follows
            if t - b.up_t > 2.0 && b.calm > 0.8 && t >= b.look_t {
                b.look_t = t + 0.25;
                self.choose_crown(i);
            }
        } else {
            let b = &mut self.birds[i];
            // landing: slow down along the way in and drop into the leaves
            let (dx, dy) = (b.tx - b.x, b.ty - b.y);
            let d = hyp(dx, dy);
            let want = b.cruise.min(2.0 + d * 1.1);
            ax += (dx / d.max(0.5) * want - b.vx) * 2.2;
            ay += (dy / d.max(0.5) * want - b.vy) * 2.2;
            // into the leaves anywhere near its spot; onto a wall's top,
            // on it (a wall is two cells across)
            if d < if b.on_wall.is_some() { 0.35 } else { 1.5 } {
                b.state = Wing::Perch;
                b.vx = 0.0;
                b.vy = 0.0;
                b.hop = 4.0 + self.rng.f() * 8.0;
                b.fdir = None;
            } else if b.fear > 1.2 || (d > 4.0 && self.soldiers.any_within(b.tx, b.ty, 35.0)) {
                // frightened again, or soldiers now by the crown it was
                // making for: it flies on
                let b = &mut self.birds[i];
                b.state = Wing::Fly;
                let n = hyp(b.vx, b.vy) + 1e-6;
                b.fdir = Some((b.vx / n, b.vy / n));
                b.up_t = t - 1.0;
            }
        }
        if !self.birds[i].flying() {
            return;
        }
        let (fw, fh) = (self.land.w as f32, self.land.h as f32);
        let glide_pick = self.rng.f();
        let beats = self.rng.int(0, 3);
        let b = &mut self.birds[i];
        // integrate, banking no faster than a bird turns
        let h0 = b.vy.atan2(b.vx);
        let sp0 = hyp(b.vx, b.vy);
        let (nvx, nvy) = (b.vx + ax * dt, b.vy + ay * dt);
        let mut sp = hyp(nvx, nvy);
        let mut h1 = nvy.atan2(nvx);
        let dh = wrap(h1 - h0);
        let lim = if b.state == Wing::Fly { 3.2 } else { 5.0 } * dt;
        let close = b.state == Wing::Land && hyp(b.tx - b.x, b.ty - b.y) < 8.0;
        if sp0 > 3.0 && dh.abs() > lim && !close {
            h1 = h0 + dh.signum() * lim;
        }
        let top = if b.state == Wing::Fly { 56.0 } else { b.cruise };
        sp = sp.min(top);
        if b.state == Wing::Fly {
            sp = sp.max(14.0);
        }
        b.vx = sp * h1.cos();
        b.vy = sp * h1.sin();
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        let want_alt = if b.state == Wing::Fly { 1.0 } else { (hyp(b.tx - b.x, b.ty - b.y) / 16.0).min(1.0) };
        b.alt = lerp(b.alt, want_alt, 1.0 - (-dt * 2.5).exp());
        // bounding flight: 3-5 wingbeats, then 0.3-0.6 s with the wings
        // folded; flapping all the way while climbing and dropping in
        b.bound -= dt;
        if b.bound <= 0.0 {
            if b.glide_to > 0.5 {
                b.glide_to = 0.0;
                b.bound = (3 + beats) as f32 * TAU / b.rate;
            } else {
                b.glide_to = 1.0;
                b.bound = 0.3 + 0.3 * glide_pick;
            }
        }
        let flapping = b.alt < 0.8 || b.state == Wing::Land;
        let target = if flapping { 0.0 } else { b.glide_to };
        b.glide = lerp(b.glide, target, 1.0 - (-dt * 25.0).exp());
        b.phase += dt * b.rate * (1.0 - b.glide);
        // far out of the map: gone
        if b.state == Wing::Fly && !(-80.0 < b.x && b.x < fw + 80.0 && -80.0 < b.y && b.y < fh + 80.0) {
            b.state = Wing::Gone;
        }
    }

    /// A quiet crown ahead, well away from where the flock rose: no
    /// soldiers within 45, little slime; a flock lands in it.
    fn choose_crown(&mut self, i: usize) {
        let b = &self.birds[i];
        let (hx, hy) = b.home;
        let (lo, hi) = if b.ground { (20.0, 110.0) } else { (50.0, 200.0) };
        let bs = hyp(b.vx, b.vy) + 1e-6;
        let mut best: Option<(usize, f32)> = None;
        for &tk in &self.roost_trees {
            let tr = self.crowns.trees[tk];
            if tr.bare {
                continue;
            }
            let dh = hyp(tr.x - hx, tr.y - hy);
            let (dx, dy) = (tr.x - b.x, tr.y - b.y);
            let d = hyp(dx, dy);
            if !(lo < dh && dh < hi && 12.0 < d && d < 90.0) {
                continue;
            }
            if (dx * b.vx + dy * b.vy) / (d * bs) < 0.5 {
                continue; // ahead of it, no U-turns
            }
            // a bird does not settle where it can see soldiers or slime
            if self.soldiers.any_within(tr.x, tr.y, 45.0) {
                continue;
            }
            let (n_s, _) = self.slime.near(tr.x, tr.y, 22.0);
            if n_s > 25.0 {
                continue;
            }
            // nor by the front stirring, nor a fire (tier A)
            if self.stirs.iter().any(|s| hyp(s.x - tr.x, s.y - tr.y) < STIR_R * 1.5) || self.heat_near(tr.x, tr.y, 20.0).is_some() {
                continue;
            }
            // and from high crowns, where they see far (12-11, restored
            // from the review's cut): a crown 8 cells up the slope is worth
            // flying 25 cells further for
            let ridge = 10.0 * ((self.land.elev(tr.x, tr.y) - self.land.elev(b.x, b.y)) / 8.0).clamp(-1.0, 1.0);
            let sc = n_s + d * 0.4 + self.rng.f() * 10.0 + 25.0 * self.used[tk] as f32 - ridge;
            if best.is_none_or(|x| sc < x.1) {
                best = Some((tk, sc));
            }
        }
        let Some((tk, _)) = best else {
            // No quiet crown ahead: a ground flock comes down on open
            // grass instead (the review, 12-08: over open country it
            // flew off the map and back for good).
            if self.flocks[b.flock].forage {
                self.choose_grass(i);
            }
            return;
        };
        self.used[tk] += 1;
        let (bx, by, fl) = (b.x, b.y, b.flock);
        let tr = self.crowns.trees[tk];
        let mut taken: Vec<(f32, f32)> = Vec::new();
        for j in 0..self.birds.len() {
            let o = &self.birds[j];
            if o.flock == fl && o.state == Wing::Fly && hyp(o.x - bx, o.y - by) < 20.0 {
                let p = self.twig(tk, &taken);
                taken.push(p);
                let o = &mut self.birds[j];
                o.state = Wing::Land;
                o.roost = Some(Roost { x: tr.x, y: tr.y, r: tr.r, tree: Some(tk) });
                o.ground = false;
                o.tx = p.0;
                o.ty = p.1;
            }
        }
    }

    /// Open grass ahead, 15-60 cells on, for a ground flock in flight:
    /// it lands there, each bird 1.6 cells from the next.
    fn choose_grass(&mut self, i: usize) {
        let b = &self.birds[i];
        let (bx, by, fl) = (b.x, b.y, b.flock);
        let h = b.vy.atan2(b.vx);
        let mut spot = None;
        for _ in 0..24 {
            let a = h + (self.rng.f() - 0.5) * 2.0;
            let r = 15.0 + 45.0 * self.rng.f();
            let (x, y) = (bx + r * a.cos(), by + r * a.sin());
            if self.open_grass(x, y) && !self.soldiers.any_within(x, y, 45.0) && self.line_clear((bx, by), (x, y), 30.0) {
                spot = Some((x, y));
                break;
            }
        }
        let Some((cx, cy)) = spot else { return };
        let roost = Roost { x: cx, y: cy, r: 5.0, tree: None };
        let mut placed: Vec<(f32, f32)> = Vec::new();
        for j in 0..self.birds.len() {
            let o = &self.birds[j];
            if o.flock != fl || o.state != Wing::Fly || hyp(o.x - bx, o.y - by) >= 20.0 {
                continue;
            }
            let mut p = (cx, cy);
            for _ in 0..20 {
                let a = self.rng.f() * TAU;
                let r = self.rng.f() * 5.0;
                p = (cx + r * a.cos(), cy + r * a.sin());
                if placed.iter().all(|&(u0, v0)| hyp(p.0 - u0, p.1 - v0) > 1.6) && !self.land.wet(p.0, p.1) && !self.land.rock(p.0, p.1) {
                    break;
                }
            }
            placed.push(p);
            let o = &mut self.birds[j];
            o.state = Wing::Land;
            o.roost = Some(roost);
            o.ground = true;
            o.tx = p.0;
            o.ty = p.1;
        }
    }

    /// A flock that flew off the map comes back after a minute or so,
    /// from an edge far from the soldiers, and drops into a quiet crown
    /// (not in the mock-up, which ran 20 s: a game is long, and a map its
    /// birds have all left would stay empty).
    fn come_back(&mut self) {
        let t = self.t;
        let (w, h) = (self.land.w as f32, self.land.h as f32);
        let mut left = vec![0u32; self.flocks.len()];
        for b in &self.birds {
            if b.state != Wing::Gone {
                left[b.flock] += 1;
            }
        }
        for (fl, &n) in left.iter().enumerate() {
            if n > 0 {
                self.flocks[fl].back_t = None;
                continue;
            }
            if self.roost_trees.is_empty() {
                continue;
            }
            let Some(at) = self.flocks[fl].back_t else {
                self.flocks[fl].back_t = Some(t + 45.0 + 45.0 * self.rng.f());
                continue;
            };
            if t < at {
                continue;
            }
            // an edge point far from every soldier
            let mut entry = None;
            for _ in 0..12 {
                let s = self.rng.f();
                let p = match self.rng.int(0, 4) {
                    0 => (s * w, -30.0),
                    1 => (s * w, h + 30.0),
                    2 => (-30.0, s * h),
                    _ => (w + 30.0, s * h),
                };
                if !self.soldiers.any_within(p.0.clamp(0.0, w), p.1.clamp(0.0, h), 90.0) {
                    entry = Some(p);
                    break;
                }
            }
            let Some((ex, ey)) = entry else {
                self.flocks[fl].back_t = Some(t + 20.0);
                continue;
            };
            self.flocks[fl].back_t = None;
            self.flocks[fl].tree = true;
            let inward = ((h * 0.5 - ey).atan2(w * 0.5 - ex)) + (self.rng.f() - 0.5) * 1.2;
            for i in 0..self.birds.len() {
                if self.birds[i].flock != fl {
                    continue;
                }
                let (jx, jy) = (self.rng.normal() * 3.0, self.rng.normal() * 3.0);
                let a = inward + (self.rng.f() - 0.5) * 0.3;
                let sp = 36.0 + 8.0 * self.rng.f();
                let b = &mut self.birds[i];
                b.x = ex + jx;
                b.y = ey + jy;
                b.vx = sp * a.cos();
                b.vy = sp * a.sin();
                b.state = Wing::Fly;
                b.fdir = Some((inward.cos(), inward.sin()));
                b.alt = 1.0;
                b.fear = 0.0;
                b.calm = 0.0;
                b.up_t = t - 2.0;
                b.home = (ex - 40.0 * inward.cos(), ey - 40.0 * inward.sin());
                b.cruise = sp;
                b.ground = false;
                b.go_at = None;
                b.go_calm = None;
            }
        }
    }

    // ----------------------------------------------------------------- fish
    /// Open water this far from the bank or any stone in it.
    fn swim(&self, x: f32, y: f32, deep: f32) -> bool {
        self.land.inside(x, y, 0.0) && self.land.wet(x, y) && !self.land.rock(x, y) && self.land.at(&self.land.d_in, x, y) >= deep
    }

    /// A fish in still water (12-11; Scott 22:49Z: "That doesn't sound
    /// realistic for how a fish should swim in still or moving water"):
    /// with no current to face, it swims where it points, in beat and
    /// glide as small fish do: a few quick tail beats up to 2.6-3.6 cells
    /// a second, then a coast that slows, its turns gentle curves, quicker
    /// the faster it goes; now and then it stops to hover, sculling, and
    /// turns slowly on the spot. Its shoal keeps loosely together and heads
    /// much the same way, in the shallows near the bank where the bed
    /// shows. Its way over the bed is along its heading: it never drifts
    /// sideways. The velocity it wants, and how fast it takes it.
    fn slack(&mut self, i: usize, f: &mut Fish, dt: f32) -> ((f32, f32), f32) {
        // no lie to hold: one taken where it is, should it swim into a
        // current
        f.sx = f.x;
        f.sy = f.y;
        f.surge = 0.0;
        f.drop = 0.0;
        f.rise = 0.0;
        f.stroke_t -= dt;
        if f.stroke_t <= 0.0 {
            if f.stroke == STROKE_BEAT {
                f.stroke = STROKE_GLIDE;
                f.stroke_t = 0.6 + 0.9 * self.rng.f();
            } else if f.stroke == STROKE_GLIDE && self.rng.f() < 0.12 {
                f.stroke = STROKE_HOVER;
                f.stroke_t = 1.5 + 2.0 * self.rng.f();
                f.aim = self.slack_aim(i, f);
            } else {
                f.stroke = STROKE_BEAT;
                f.stroke_t = 0.25 + 0.35 * self.rng.f();
                f.aim = self.slack_aim(i, f);
            }
        }
        // the bank, a stone or the deep ahead on its way: it curves off
        // now, not at its next beat
        if let Some(a) = self.slack_line(f.x, f.y, f.aim) {
            f.aim = a;
        }
        match f.stroke {
            STROKE_BEAT => {
                let top = 2.6 + ((f.len - 1.9) / 0.9).clamp(0.0, 1.0);
                f.spd += (top - f.spd) * (5.0 * dt).min(1.0);
                f.thrust = (f.thrust + 6.0 * dt).min(1.0);
            }
            STROKE_GLIDE => {
                f.spd *= (-dt / 0.9).exp();
                f.thrust = (f.thrust - 4.0 * dt).max(0.12);
            }
            _ => {
                f.spd *= (-dt / 0.35).exp();
                f.thrust = (f.thrust - 4.0 * dt).max(0.2);
            }
        }
        // a shoal mate close ahead: it eases off rather than pass through
        let (ca, sa) = (f.h.cos(), f.h.sin());
        for (j, o) in self.fish.iter().enumerate() {
            if j == i {
                continue;
            }
            let (dx, dy) = (o.x - f.x, o.y - f.y);
            let along = dx * ca + dy * sa;
            if along > 0.0 && along < 2.4 && (dx * -sa + dy * ca).abs() < 1.0 {
                f.spd = f.spd.min(hyp(o.vx, o.vy).max(0.4));
            }
        }
        let dh = wrap(f.aim - f.h);
        let rate = if f.stroke == STROKE_HOVER { 0.9 } else { 0.6 + 0.7 * f.spd };
        f.h = wrap(f.h + dh.clamp(-rate * dt, rate * dt));
        ((f.h.cos() * f.spd, f.h.sin() * f.spd), 20.0)
    }

    /// The way a fish in still water turns to at a beat: its own way a
    /// little off where it heads, its shoal's way and middle, and back
    /// toward its home water when far from it; then the nearest clear line.
    fn slack_aim(&mut self, i: usize, f: &Fish) -> f32 {
        let a = f.h + self.rng.normal() * 0.45;
        let (mut wx, mut wy) = (a.cos(), a.sin());
        let (mut hx, mut hy, mut cx, mut cy, mut k) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for (j, o) in self.fish.iter().enumerate() {
            if j == i || o.shoal != f.shoal {
                continue;
            }
            let (dx, dy) = (o.x - f.x, o.y - f.y);
            let d = hyp(dx, dy);
            if d < 12.0 {
                hx += o.h.cos();
                hy += o.h.sin();
                cx += o.x;
                cy += o.y;
                k += 1.0;
                if d < 2.6 {
                    wx -= dx / d.max(0.2) * (2.6 - d) * 0.6;
                    wy -= dy / d.max(0.2) * (2.6 - d) * 0.6;
                }
            }
        }
        if k > 0.0 {
            wx += hx / k * 0.8;
            wy += hy / k * 0.8;
            let (dx, dy) = (cx / k - f.x, cy / k - f.y);
            let d = hyp(dx, dy);
            if d > 4.0 {
                let pull = 0.6 * ((d - 4.0) / 6.0).min(1.0);
                wx += dx / d * pull;
                wy += dy / d * pull;
            }
        }
        let (dx, dy) = (f.hx - f.x, f.hy - f.y);
        let d = hyp(dx, dy);
        if d > 20.0 {
            let pull = ((d - 20.0) / 10.0).min(1.5);
            wx += dx / d * pull;
            wy += dy / d * pull;
        }
        let a0 = wy.atan2(wx);
        self.slack_line(f.x, f.y, a0).unwrap_or(wrap(f.h + PI))
    }

    /// The nearest way to `a0` with four cells of water ahead, a cell
    /// and more from the bank, ending in the shallows (4 cells out at
    /// most).
    fn slack_line(&self, x: f32, y: f32, a0: f32) -> Option<f32> {
        for off in [0.0f32, 0.4, -0.4, 0.8, -0.8, 1.3, -1.3, 1.9, -1.9, 2.6, -2.6, PI] {
            let a = a0 + off;
            let (ca, sa) = (a.cos(), a.sin());
            if (1..=4).all(|r| self.swim(x + ca * r as f32, y + sa * r as f32, 1.2)) && self.land.at(&self.land.d_in, x + ca * 4.0, y + sa * 4.0) <= 4.0 {
                return Some(wrap(a));
            }
        }
        None
    }

    fn step_fish(&mut self, dt: f32) {
        let t = self.t;
        let n = self.fish.len();
        for i in 0..n {
            let (fx, fy) = (self.fish[i].x, self.fish[i].y);
            let (mut fear, mut tx, mut ty) = (0.0f32, 0.0f32, 0.0f32);
            for &(qx, qy, k) in &self.wading {
                let d = hyp(qx - fx, qy - fy);
                if d < 18.0 {
                    let w = (18.0 - d) / 18.0 * 3.0 * k;
                    fear += w;
                    tx += (fx - qx) / d.max(0.5) * w;
                    ty += (fy - qy) / d.max(0.5) * w;
                }
            }
            // hooves on the bank: as a wader, a little less
            let mut hoof = 0.0f32;
            for &(qx, qy) in &self.hooves {
                let d = hyp(qx - fx, qy - fy);
                if d < 16.0 {
                    let w = (16.0 - d) / 16.0 * 2.0;
                    hoof += w;
                    tx += (fx - qx) / d.max(0.5) * w;
                    ty += (fy - qy) / d.max(0.5) * w;
                }
            }
            fear += hoof;
            let (ns, (sx, sy)) = self.slime.near(fx, fy, 6.0);
            if ns > 4.0 && self.land.wet(sx, sy) {
                let w = (ns / 30.0).min(2.0);
                fear += w;
                tx += (fx - sx) * w * 0.3;
                ty += (fy - sy) * w * 0.3;
            }
            // The front launching or holding at the bank (12-11, restored
            // from the review's cut): the shoal darts off along the water,
            // away from it, as from a wader.
            let (sf, (sax, say)) = self.stirred(fx, fy);
            if sf > 0.5 {
                let k = hyp(sax, say).max(1e-6);
                fear += sf;
                tx += sax / k * sf * 3.0;
                ty += say / k * sf * 3.0;
            }
            let f = &mut self.fish[i];
            f.fear = (f.fear * (-dt / 1.2).exp()).max(fear);
            if f.fear > 0.6 && f.dart <= 0.0 && hyp(tx, ty) > 1e-6 {
                // bolt: away from the fright, on a line with 8 cells of
                // open water ahead, ending deeper if it can
                let a0 = ty.atan2(tx);
                let mut best: Option<(f32, f32)> = None;
                for k in 0..13 {
                    let a = a0 + (k as f32 - 6.0) * (PI / 3.0) / 6.0;
                    let (ca, sa) = (a.cos(), a.sin());
                    if !(1..=8).all(|r| self.swim(fx + ca * r as f32, fy + sa * r as f32, 1.2)) {
                        continue;
                    }
                    let sc = (a - a0).cos() + 0.12 * self.land.at(&self.land.d_in, fx + ca * 8.0, fy + sa * 8.0).min(7.0);
                    if best.is_none_or(|b| sc > b.1) {
                        best = Some((a, sc));
                    }
                }
                let Some((a, _)) = best else { continue };
                if hoof > 0.6 {
                    self.tally[14] += 1;
                }
                let (dx, dy) = (a.cos(), a.sin());
                let dart = 0.5 + 0.5 * self.rng.f();
                let flash = self.rng.f() < 0.6; // the flank turns to the sky as it bolts
                let f = &mut self.fish[i];
                f.dx = dx;
                f.dy = dy;
                f.dart = dart;
                if flash {
                    f.flash = 1.0;
                }
                let shoal = f.shoal;
                // the shoal goes with it
                for j in 0..n {
                    let o = &self.fish[j];
                    if j == i || o.shoal != shoal || o.dart > 0.0 || hyp(o.x - fx, o.y - fy) >= 10.0 {
                        continue;
                    }
                    let (ox, oy) = (o.x, o.y);
                    let ja = (self.rng.f() - 0.5) * 0.9;
                    let (mut ddx, mut ddy) = (dx * ja.cos() - dy * ja.sin(), dx * ja.sin() + dy * ja.cos());
                    if ![2.0, 4.0, 6.0, 8.0].iter().all(|&r| self.swim(ox + ddx * r, oy + ddy * r, 1.2)) {
                        (ddx, ddy) = (dx, dy);
                    }
                    let od = 0.45 + 0.5 * self.rng.f();
                    let ofl = self.rng.f() < 0.4;
                    let o = &mut self.fish[j];
                    o.fear = o.fear.max(0.7);
                    o.dart = od;
                    o.dx = ddx;
                    o.dy = ddy;
                    if ofl {
                        o.flash = 1.0;
                    }
                }
            }
        }
        for i in 0..n {
            let f = self.fish[i].clone();
            let (cx, cy) = self.land.cur(f.x, f.y);
            let mut f = f;
            let (want, k);
            // Still water: no current to hold against (`slack`).
            let still = hyp(cx, cy) <= 0.1;
            if f.dart > 0.0 {
                f.drop = 0.0;
                f.dart -= dt;
                f.thrust = 1.0;
                want = (f.dx * 15.0, f.dy * 15.0);
                k = 9.0;
                if f.dart <= 0.0 {
                    f.sx = f.x; // hold where it stopped
                    f.sy = f.y;
                    f.after = 0.3; // and swing back into the current fast
                    f.surge = 0.0;
                    // in still water it coasts out of the dart
                    f.spd = hyp(f.vx, f.vy);
                    f.aim = f.vy.atan2(f.vx);
                    f.stroke = STROKE_GLIDE;
                    f.stroke_t = 0.8 + 0.6 * self.rng.f();
                }
            } else if still {
                (want, k) = self.slack(i, &mut f, dt);
            } else {
                f.thrust = 1.0;
                // Hold station, but never frozen: a slow sway across the
                // current, a new lie a couple of cells off every few
                // seconds, now and then a rise up into the current and a
                // drop back; spacing in the shoal.
                f.surge += dt;
                f.after = (f.after - dt).max(0.0);
                let (ex, ey) = (f.sx - f.x, f.sy - f.y);
                let (mut wx, mut wy) = (ex * 1.2, ey * 1.2);
                let cm = hyp(cx, cy);
                let mut top = 2.2;
                if cm > 0.1 {
                    let (ux, uy) = (-cx / cm, -cy / cm); // upstream
                    let sway = (t * TAU * f.sw_f + f.sw_ph).sin() * 0.8;
                    wx += -uy * sway;
                    wy += ux * sway;
                    if f.surge > f.every {
                        f.surge = 0.0;
                        f.every = 2.0 + 3.0 * self.rng.f();
                        let up = (f.sx - f.hx) * ux + (f.sy - f.hy) * uy; // how far upstream of home
                        let r = self.rng.f();
                        let (nx, ny);
                        if up > 6.0 || (up > -2.0 && r < 0.15) {
                            // drop back: it turns and swims down faster
                            // than the water (so it faces downstream), then
                            // turns into the current again
                            let d = 4.0 + 2.0 * self.rng.f();
                            f.rise = 1.6;
                            f.drop = 1.4; // turn round first, then swim down
                            nx = f.sx - ux * d;
                            ny = f.sy - uy * d;
                        } else if r < 0.35 {
                            // a rise up into the current (a take at drift)
                            let d = 3.0 + self.rng.f();
                            f.rise = 1.2;
                            nx = f.sx + ux * d;
                            ny = f.sy + uy * d;
                        } else {
                            let a = uy.atan2(ux) + (self.rng.f() - 0.5) * 2.4;
                            let d = 1.5 + 1.5 * self.rng.f();
                            nx = f.sx + a.cos() * d;
                            ny = f.sy + a.sin() * d;
                        }
                        if self.swim(nx, ny, 1.2) && self.land.at(&self.land.d_in, nx, ny) < 3.6 {
                            f.sx = nx;
                            f.sy = ny;
                        } else {
                            f.drop = 0.0; // no room downstream: it stays
                        }
                    }
                    f.sx -= ux * 0.25 * dt; // it slips back slowly
                    f.sy -= uy * 0.25 * dt;
                    if f.rise > 0.0 {
                        f.rise -= dt;
                        top = 5.0;
                    }
                    if f.drop > 0.0 {
                        // it holds over the bed while it turns downstream,
                        // then swims down faster than the water, head first
                        f.drop -= dt;
                        let off = wrap((-uy).atan2(-ux) - f.h).abs();
                        if off > 0.6 {
                            wx = 0.0;
                            wy = 0.0;
                        } else {
                            top = 5.0;
                            if hyp(ex, ey) < 1.0 {
                                f.drop = 0.0;
                            }
                        }
                        if f.drop <= 0.0 {
                            f.after = 0.4;
                        }
                    }
                }
                // its lie stays in the near shallows, where the bed shows
                let sd = self.land.at(&self.land.d_in, f.sx, f.sy);
                if !(1.3..=3.0).contains(&sd) {
                    let (gx, gy) = self.land.grad(&self.land.d_in, f.sx, f.sy);
                    let gn = hyp(gx, gy) + 1e-6;
                    let sg = if sd < 1.3 { 1.0 } else { -1.0 };
                    f.sx += gx / gn * sg * 1.5 * dt;
                    f.sy += gy / gn * sg * 1.5 * dt;
                }
                for (j, o) in self.fish.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    let (ddx, ddy) = (o.x - f.x, o.y - f.y);
                    let d = hyp(ddx, ddy);
                    if d < 2.6 {
                        wx -= ddx / d.max(0.2) * (2.6 - d) * 1.5;
                        wy -= ddy / d.max(0.2) * (2.6 - d) * 1.5;
                    }
                }
                let wm = hyp(wx, wy);
                if wm > top {
                    wx = wx / wm * top;
                    wy = wy / wm * top;
                }
                want = (wx, wy);
                k = if f.drop > 0.0 { 6.0 } else { 3.0 };
            }
            f.vx += (want.0 - f.vx) * (k * dt).min(1.0);
            f.vy += (want.1 - f.vy) * (k * dt).min(1.0);
            let (nx, ny) = (f.x + f.vx * dt, f.y + f.vy * dt);
            if self.swim(nx, ny, 0.9) {
                f.x = nx;
                f.y = ny;
            } else {
                // the bank or a stone ahead: slide along it rather than
                // bounce off it tail first
                let (gx, gy) = self.land.grad(&self.land.d_in, f.x, f.y);
                let gn = hyp(gx, gy);
                if gn > 1e-6 {
                    let (gx, gy) = (gx / gn, gy / gn);
                    let into = f.vx * gx + f.vy * gy;
                    if into < 0.0 {
                        f.vx -= into * gx;
                        f.vy -= into * gy;
                    }
                }
                let (nx, ny) = (f.x + f.vx * dt, f.y + f.vy * dt);
                if self.swim(nx, ny, 0.9) {
                    f.x = nx;
                    f.y = ny;
                } else {
                    f.vx *= 0.3;
                    f.vy *= 0.3;
                }
                if f.dart <= 0.0 {
                    f.sx = f.x;
                    f.sy = f.y;
                }
            }
            // It points the way it swims through the water: over-the-bed
            // velocity less the current. Holding still in a current, that
            // is upstream; darting downstream faster than the water,
            // downstream.
            let (ux, uy) = (f.vx - cx, f.vy - cy);
            let um = hyp(ux, uy);
            let turn;
            if still && f.dart <= 0.0 {
                // `slack` turned it: it swims where it points
                turn = wrap(f.h - self.fish[i].h);
            } else if f.drop > 0.0 && f.dart <= 0.0 && hyp(cx, cy) > 0.1 {
                // dropping back: head downstream (the turn comes first)
                let dh = wrap(cy.atan2(cx) - f.h);
                turn = dh.clamp(-12.0 * dt, 12.0 * dt);
                f.h += turn;
            } else if um > 0.4 {
                let dh = wrap(uy.atan2(ux) - f.h);
                // quick when far off, slow for the small corrections of
                // holding
                let rate = if f.dart > 0.0 {
                    14.0
                } else if f.after > 0.0 || dh.abs() > 0.8 {
                    10.0
                } else {
                    2.5
                };
                turn = dh.clamp(-rate * dt, rate * dt);
                f.h += turn;
            } else {
                turn = 0.0;
            }
            f.h = wrap(f.h);
            // a silver glint only on a hard turn at speed
            if turn.abs() / dt > 6.0 && hyp(f.vx, f.vy) > 6.0 && self.rng.f() < 0.5 {
                f.flash = 1.0;
            }
            f.flash *= (-dt / 0.09).exp();
            // the tail: steady holding in a current; in still water quick
            // on the beat, slow sculling in the glide and the hover
            f.wag += dt * TAU * if still && f.dart <= 0.0 { 0.6 + 2.6 * f.thrust + 0.3 * um } else { 1.6 + 0.45 * um };
            f.wag %= TAU * 64.0;
            self.fish[i] = f;
        }
    }

    // -------------------------------------------------------------- grazers
    /// Open grass: not water, rock or a crystal, out of the crowns.
    fn open(&self, x: f32, y: f32, pad: f32) -> bool {
        self.land.inside(x, y, 2.0)
            && !self.land.wet(x, y)
            && !self.land.rock(x, y)
            && self.land.at(&self.land.d_crys, x, y) > 2.5 + pad
            && self.crowns.out(x, y) > pad
    }

    /// Each herd's thirst (idea 2; the review's numbers, 12-11): when its
    /// clock is up and it is calm, with a bank within `DRINK_R` by open
    /// ground and no soldier, slime, front or fire near, it walks down to
    /// drink for 8-15 s, then grazes on for 3-5 minutes. A herd that is
    /// frightened, or gets no nearer for 30 s, gives up for a minute.
    fn thirst(&mut self) {
        let t = self.t;
        for hk in 0..self.herds.len() {
            let mem: Vec<usize> = (0..self.grazers.len()).filter(|&i| self.grazers[i].herd == hk).collect();
            if mem.is_empty() {
                continue;
            }
            let k = mem.len() as f32;
            let (mx, my) = (mem.iter().map(|&i| self.grazers[i].x).sum::<f32>() / k, mem.iter().map(|&i| self.grazers[i].y).sum::<f32>() / k);
            let scared = mem.iter().any(|&i| self.grazers[i].fear > 0.7);
            let calm = mem.iter().all(|&i| self.grazers[i].fear < 0.3);
            let dmean = mem.iter().map(|&i| self.land.at(&self.land.d_drink, self.grazers[i].x, self.grazers[i].y)).sum::<f32>() / k;
            let near_squad = self.soldiers.any_within(mx, my, 60.0);
            match self.herds[hk].drink {
                None => {
                    if t < self.herds[hk].thirst_at || self.herds[hk].cross.is_some() || self.herds[hk].follow.is_some() {
                        continue;
                    }
                    let ok = calm
                        && dmean.is_finite()
                        && dmean <= DRINK_R
                        && !near_squad
                        && self.slime.near(mx, my, 20.0).0 <= 0.0
                        && self.stirred(mx, my).0 <= 0.0
                        && self.heat_near(mx, my, 30.0).is_none();
                    if ok {
                        self.herds[hk].drink = Some(Drink { from: t, best: dmean, best_t: t, until: None });
                    } else {
                        self.herds[hk].thirst_at = t + 20.0;
                    }
                }
                Some(mut d) => {
                    if dmean < d.best - 1.0 {
                        d.best = dmean;
                        d.best_t = t;
                    }
                    if d.until.is_none() && mem.iter().any(|&i| self.grazers[i].drinking) {
                        d.until = Some(t + 8.0 + 7.0 * self.rng.f());
                    }
                    let done = d.until.is_some_and(|u| t >= u);
                    let quit = scared || near_squad || (d.until.is_none() && t - d.best_t > 30.0) || t - d.from > 120.0;
                    if done {
                        self.tally[2] += 1;
                    }
                    if done || quit {
                        self.herds[hk].drink = None;
                        self.herds[hk].thirst_at = t + if done { 180.0 + 120.0 * self.rng.f() } else { 60.0 };
                        for &i in &mem {
                            self.grazers[i].drinking = false;
                            self.grazers[i].wt = 0.0;
                        }
                    } else {
                        self.herds[hk].drink = Some(d);
                    }
                }
            }
        }
    }

    /// Each herd's crossings (12-11, restored at Scott's 22:45Z ask, "why
    /// you couldn't make a good looking shell that crossed the river"):
    /// now and then a calm herd with a ford's bank within 90 cells' walk,
    /// and no soldier, slime, front or fire near the ford, walks to the
    /// near bank (by open ground, round rock and water),
    /// pauses at the edge and wades across one at a time, then grazes on
    /// the far side; in 2-5 minutes it may cross again. A fright on the
    /// near bank before any is over calls it off for a minute; one already
    /// in the water goes on across, and the rest follow when calm again.
    fn crossing(&mut self) {
        if self.land.fords.is_empty() {
            return;
        }
        let t = self.t;
        self.cross_ways.resize(self.herds.len(), None);
        for hk in 0..self.herds.len() {
            let mem: Vec<usize> = (0..self.grazers.len()).filter(|&i| self.grazers[i].herd == hk).collect();
            if mem.is_empty() {
                continue;
            }
            let k = mem.len() as f32;
            let (mx, my) = (mem.iter().map(|&i| self.grazers[i].x).sum::<f32>() / k, mem.iter().map(|&i| self.grazers[i].y).sum::<f32>() / k);
            let calm = mem.iter().all(|&i| self.grazers[i].fear < 0.3);
            let scared = mem.iter().any(|&i| self.grazers[i].fear > 0.7);
            match self.herds[hk].cross {
                None => {
                    if t < self.herds[hk].cross_at || self.herds[hk].drink.is_some() || self.herds[hk].follow.is_some() {
                        continue;
                    }
                    // the nearest two quiet fords' banks within 90 cells,
                    // then the walk there from the nearer bank
                    let mut near: Vec<(usize, bool, f32)> = Vec::new();
                    if calm {
                        for (fk, f) in self.land.fords.iter().enumerate() {
                            let (da, db) = (hyp(f.a.0 - mx, f.a.1 - my), hyp(f.b.0 - mx, f.b.1 - my));
                            if da.min(db) <= 90.0 {
                                near.push((fk, db < da, da.min(db)));
                            }
                        }
                    }
                    near.sort_by(|a, b| a.2.total_cmp(&b.2));
                    let mut found = None;
                    for &(fk, flip, _) in near.iter().filter(|p| self.ford_clear(p.0)).take(2) {
                        let (s0, _) = self.ford_ends(fk, flip);
                        let l = &self.land;
                        let way = walk_from(l.w, l.h, &l.wet, &l.rock, &[l.idx(s0.0, s0.1)], 120.0);
                        if l.at(&way, mx, my) <= 110.0 {
                            found = Some((fk, flip, way));
                            break;
                        }
                    }
                    match found {
                        Some((fk, flip, way)) => {
                            self.herds[hk].cross = Some(Cross { k: fk, flip, from: t });
                            self.cross_ways[hk] = Some(way);
                            for &i in &mem {
                                self.grazers[i].wade = WADE_TO;
                                self.grazers[i].pause = 0.0;
                            }
                        }
                        None => self.herds[hk].cross_at = t + 20.0,
                    }
                }
                Some(c) => {
                    let wading = mem.iter().any(|&i| self.grazers[i].wade == WADE_IN);
                    let any_over = mem.iter().any(|&i| self.grazers[i].wade == WADE_OVER);
                    let all_over = mem.iter().all(|&i| self.grazers[i].wade == WADE_OVER);
                    let quit = (!wading && !any_over && (scared || !self.ford_clear(c.k) || t - c.from > 120.0)) || (!wading && t - c.from > 240.0);
                    if all_over {
                        self.tally[6] += 1;
                    }
                    if all_over || quit {
                        self.herds[hk].cross = None;
                        self.cross_ways[hk] = None;
                        self.herds[hk].cross_at = t + if all_over { 120.0 + 180.0 * self.rng.f() } else { 60.0 };
                        for &i in &mem {
                            self.grazers[i].wade = WADE_NONE;
                            self.grazers[i].pause = 0.0;
                        }
                    }
                }
            }
        }
    }

    /// Herds trailing the squad (12-11, restored at Scott's 22:45Z ask):
    /// now and then a calm herd 50-110 cells from a squad on the move,
    /// with no slime near it and no shot fired near it for 10 s, follows
    /// the squad's track for 20-40 s, walking where the squad was 8-20 s
    /// ago and never nearer a soldier than 55 cells; there it stops, heads
    /// up, and watches. Any fright, slime, front or fire ends it, and it is
    /// a minute or two before it may again.
    fn trailing(&mut self) {
        let t = self.t;
        let on_move = self.trail.len() >= 2 && {
            let (a, b) = (self.trail[self.trail.len() - 2], self.trail[self.trail.len() - 1]);
            hyp(b.0 - a.0, b.1 - a.1) > 3.0
        };
        for hk in 0..self.herds.len() {
            let mem: Vec<usize> = (0..self.grazers.len()).filter(|&i| self.grazers[i].herd == hk).collect();
            if mem.is_empty() {
                continue;
            }
            let k = mem.len() as f32;
            let (mx, my) = (mem.iter().map(|&i| self.grazers[i].x).sum::<f32>() / k, mem.iter().map(|&i| self.grazers[i].y).sum::<f32>() / k);
            let calm = mem.iter().all(|&i| self.grazers[i].fear < 0.3);
            let quiet = self.slime.near(mx, my, 30.0).0 <= 0.0
                && self.stirred(mx, my).0 <= 0.0
                && self.heat_near(mx, my, 30.0).is_none()
                && !self.shot_log.iter().any(|q| t - q.2 < 10.0 && hyp(q.0 - mx, q.1 - my) < 60.0);
            let h = &self.herds[hk];
            match h.follow {
                None => {
                    if t < h.follow_at || h.drink.is_some() || h.cross.is_some() || h.back.is_some() {
                        continue;
                    }
                    let near = self.soldiers.nearest(mx, my, 110.0).map(|p| p.1);
                    if calm && quiet && on_move && near.is_some_and(|d| d >= 50.0) {
                        self.herds[hk].follow = Some(t + 20.0 + 20.0 * self.rng.f());
                        self.tally[7] += 1;
                    } else {
                        self.herds[hk].follow_at = t + 6.0;
                    }
                }
                Some(until) => {
                    let scared = mem.iter().any(|&i| self.grazers[i].fear > 0.5);
                    if t >= until || scared || !quiet || h.drink.is_some() || h.cross.is_some() || self.trail.is_empty() {
                        self.herds[hk].follow = None;
                        self.herds[hk].follow_at = t + 60.0 + 60.0 * self.rng.f();
                    }
                }
            }
        }
    }

    /// Where a trailing grazer walks to: the newest point of the squad's
    /// track 8-20 s old that is 55 cells and more from every soldier.
    fn trail_point(&self) -> Option<(f32, f32)> {
        self.trail
            .iter()
            .rev()
            .filter(|p| (8.0..=20.0).contains(&(self.t - p.2)))
            .find(|p| !self.soldiers.any_within(p.0, p.1, 55.0))
            .map(|p| (p.0, p.1))
    }

    /// Ford `k` is quiet: no soldier within 60 cells, no slime within 20,
    /// no front stirring, no fire within 30; its banks open (no wall).
    fn ford_clear(&self, k: usize) -> bool {
        let f = self.land.fords[k];
        !self.soldiers.any_within(f.mid.0, f.mid.1, 60.0)
            && self.slime.near(f.mid.0, f.mid.1, 20.0).0 <= 0.0
            && self.stirred(f.mid.0, f.mid.1).0 <= 0.0
            && self.heat_near(f.mid.0, f.mid.1, 30.0).is_none()
            && !self.land.rock(f.a.0, f.a.1)
            && !self.land.rock(f.b.0, f.b.1)
    }

    /// Ford `k`'s near and far bank, from its `b` side when `flip`.
    fn ford_ends(&self, k: usize, flip: bool) -> ((f32, f32), (f32, f32)) {
        let f = self.land.fords[k];
        if flip {
            (f.b, f.a)
        } else {
            (f.a, f.b)
        }
    }

    /// The grazers wading and the wading birds standing in water, world
    /// cells, and their reach in the water's ripples (`View::set_waders`):
    /// they leave wakes as soldiers do.
    pub fn waders(&self, out: &mut Vec<(f32, f32, f32)>) {
        let u = self.u;
        out.extend(self.grazers.iter().filter(|g| g.wade == WADE_IN && self.land.wet(g.x, g.y)).map(|g| (g.x * u, g.y * u, 1.2 * g.size * u)));
        // and the wading birds' legs (12-12)
        self.wading_birds.in_water(u, &self.land, out);
    }

    /// Where a herd mostly is: the middle of its members within
    /// `CORE_R` of its mean (a member can stray to graze with another
    /// herd; the first films, 12-12, had one 116 cells off its own).
    fn herd_core(&self, hk: usize) -> Option<(f32, f32)> {
        let m = self.herd_at(hk)?;
        let (mut x, mut y, mut k) = (0.0f32, 0.0f32, 0.0f32);
        for g in self.grazers.iter().filter(|g| g.herd == hk && hyp(g.x - m.0, g.y - m.1) < CORE_R) {
            x += g.x;
            y += g.y;
            k += 1.0;
        }
        Some(if k > 0.0 { (x / k, y / k) } else { m })
    }

    /// A herd's middle, if it has members.
    fn herd_at(&self, hk: usize) -> Option<(f32, f32)> {
        let (mut x, mut y, mut k) = (0.0f32, 0.0f32, 0.0f32);
        for g in self.grazers.iter().filter(|g| g.herd == hk) {
            x += g.x;
            y += g.y;
            k += 1.0;
        }
        (k > 0.0).then(|| (x / k, y / k))
    }

    /// Sentinels (12-12, idea G2): each herd of `SENT_MIN` or more keeps
    /// one member on watch. The watch passes on every 15-30 s, or when the
    /// one on it is drinking, wading or in its shell, and only while the
    /// herd is calm: to one on the herd's outer half, not the last one,
    /// which walks to the highest open ground within 8 cells, a little
    /// out from the herd, and stands there. Its call ends here too.
    fn sentinels(&mut self) {
        let t = self.t;
        for hk in 0..self.herds.len() {
            let h = self.herds[hk];
            if h.call.is_some_and(|c| t >= c.3) {
                self.herds[hk].call = None;
            }
            let mem: Vec<usize> = (0..self.grazers.len()).filter(|&i| self.grazers[i].herd == hk).collect();
            if mem.len() < SENT_MIN {
                self.herds[hk].sentinel = None;
                continue;
            }
            let busy = |g: &Grazer| g.tucked.is_some() || g.wade != WADE_NONE || g.drinking;
            let due = h.sentinel.is_none_or(|s| t >= h.sent_t || busy(&self.grazers[s]));
            if !due || mem.iter().any(|&i| self.grazers[i].fear >= 0.3) {
                continue;
            }
            let k = mem.len() as f32;
            let (mx, my) = (mem.iter().map(|&i| self.grazers[i].x).sum::<f32>() / k, mem.iter().map(|&i| self.grazers[i].y).sum::<f32>() / k);
            let mut c: Vec<(usize, f32)> = mem.iter().filter(|&&i| Some(i) != h.sentinel && !busy(&self.grazers[i])).map(|&i| (i, hyp(self.grazers[i].x - mx, self.grazers[i].y - my))).collect();
            if c.is_empty() {
                continue;
            }
            c.sort_by(|a, b| b.1.total_cmp(&a.1));
            let pick = c[self.rng.int(0, c.len().div_ceil(2))].0;
            let (gx, gy) = (self.grazers[pick].x, self.grazers[pick].y);
            let out0 = hyp(gx - mx, gy - my);
            let mut best = ((gx, gy), self.land.elev(gx, gy) / self.u);
            for k2 in 0..12 {
                let a = k2 as f32 * TAU / 12.0;
                let r = 3.0 + 5.0 * self.rng.f();
                let (x, y) = (gx + r * a.cos(), gy + r * a.sin());
                if !self.open(x, y, 1.0) || self.slime.raw_d(x, y, 6.0) < 6.0 {
                    continue;
                }
                let sc = self.land.elev(x, y) / self.u + 0.15 * (hyp(x - mx, y - my) - out0);
                if sc > best.1 {
                    best = ((x, y), sc);
                }
            }
            if let Some(s) = h.sentinel {
                self.grazers[s].wt = 0.0; // back to grazing
            }
            let g = &mut self.grazers[pick];
            g.wtx = best.0 .0;
            g.wty = best.0 .1;
            self.herds[hk].sentinel = Some(pick);
            self.herds[hk].sent_t = t + 15.0 + 15.0 * self.rng.f();
        }
    }

    /// Birds frightened up near a herd (X1): its members lift their heads
    /// and face where the birds went up, for a few seconds, a little
    /// readier to bolt.
    fn heads_up(&mut self) {
        let t = self.t;
        if !self.head_calls.iter().any(|c| t >= c.0) {
            return;
        }
        let due: Vec<(f32, usize, f32, f32)> = self.head_calls.iter().copied().filter(|c| t >= c.0).collect();
        self.head_calls.retain(|c| t < c.0);
        for (_, hk, x, y) in due {
            for (i, g) in self.grazers.iter_mut().enumerate().filter(|(_, g)| g.herd == hk) {
                if g.fear < 0.5 && g.tucked.is_none() && g.wade != WADE_IN {
                    g.fear = g.fear.max(0.45);
                    g.watch = Some((x, y, t + 2.5 + (i as f32 * 0.618).fract() * 2.0));
                }
            }
        }
    }

    /// No line out for a grazer at (x, y) (G5): every one of 16 headings
    /// meets water, rock, the map's edge, slime or a soldier within 10
    /// cells.
    fn cornered(&self, x: f32, y: f32) -> bool {
        !(0..16).any(|k| {
            let a = k as f32 * PI / 8.0;
            let (ca, sa) = (a.cos(), a.sin());
            [2.5f32, 5.0, 10.0].iter().all(|&r| {
                let (qx, qy) = (x + ca * r, y + sa * r);
                self.land.inside(qx, qy, 2.0) && !self.land.wet(qx, qy) && !self.land.rock(qx, qy) && self.slime.raw_d(qx, qy, 2.0) >= 2.0 && !self.soldiers.any_within(qx, qy, 12.0)
            })
        })
    }

    /// Where a sentinel looks: the nearest soldier within 150, else the
    /// slime within 40, else out from the herd in a slow sweep.
    fn lookout_face(&self, i: usize, g: &Grazer, mid: (f32, f32)) -> f32 {
        if let Some(((qx, qy), _)) = self.soldiers.nearest(g.x, g.y, 150.0) {
            return (qy - g.y).atan2(qx - g.x);
        }
        let (n, (sx, sy)) = self.slime.near(g.x, g.y, 40.0);
        if n > 6.0 {
            return (sy - g.y).atan2(sx - g.x);
        }
        (g.y - mid.1).atan2(g.x - mid.0) + 0.9 * (self.t * 0.35 + i as f32 * 1.7).sin()
    }

    fn step_grazers(&mut self, dt: f32) {
        let t = self.t;
        let n = self.grazers.len();
        if n == 0 {
            return;
        }
        self.thirst();
        self.crossing();
        self.trailing();
        self.coming_back();
        self.sentinels();
        self.heads_up();
        let cores: Vec<Option<(f32, f32)>> = (0..self.herds.len()).map(|k| self.herd_core(k)).collect();
        let trail_to = self.trail_point();
        // The lines of fire near each herd, their mean way and where they
        // come from: a herd breaks to its own side of them, not half each
        // way.
        let herds = self.grazers.iter().map(|g| g.herd).max().unwrap_or(0) + 1;
        // per herd: the nearby fire's way, where it comes from, and which
        // side of it the herd stands (a cross product)
        type Side = ((f32, f32), (f32, f32), f32);
        let mut side: Vec<Option<Side>> = vec![None; herds];
        for (hk, s) in side.iter_mut().enumerate() {
            let mem: Vec<&Grazer> = self.grazers.iter().filter(|g| g.herd == hk).collect();
            if mem.is_empty() {
                continue;
            }
            let k = mem.len() as f32;
            let (mx, my) = (mem.iter().map(|g| g.x).sum::<f32>() / k, mem.iter().map(|g| g.y).sum::<f32>() / k);
            let (mut fx, mut fy, mut ox, mut oy, mut c) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for (_, l) in &self.lanes {
                if hyp(l.a.0 - mx, l.a.1 - my) < 90.0 {
                    fx += l.b.0 - l.a.0;
                    fy += l.b.1 - l.a.1;
                    ox += l.a.0;
                    oy += l.a.1;
                    c += 1.0;
                }
            }
            let fnorm = hyp(fx, fy);
            if c > 0.0 && fnorm > 1e-6 {
                let dir = (fx / fnorm, fy / fnorm);
                let from = (ox / c, oy / c);
                let cr = dir.0 * (my - from.1) - dir.1 * (mx - from.0);
                *s = Some((dir, from, cr));
            }
        }
        let sides: Vec<Option<((f32, f32), f32)>> = side.iter().map(|s| s.map(|(d, _, cr)| (d, if cr >= 0.0 { 1.0 } else { -1.0 }))).collect();
        for i in 0..n {
            let (gx, gy, herd) = (self.grazers[i].x, self.grazers[i].y, self.grazers[i].herd);
            let (mut fear, mut tx, mut ty) = (0.0f32, 0.0f32, 0.0f32);
            // the one on watch sees farther (`SENT_REACH`)
            let sentinel = self.herds.get(herd).and_then(|h| h.sentinel) == Some(i);
            let reach = if sentinel && self.grazers[i].tucked.is_none() { SENT_REACH } else { 1.0 };
            // soldiers: a grazer lifts its head at 45 cells and runs inside
            // about 30
            let sr = 45.0 * reach;
            self.soldiers.within(gx, gy, sr, |(qx, qy), d| {
                let w = (sr - d) / sr * 2.2;
                fear += w;
                tx += (gx - qx) / d.max(0.5) * w;
                ty += (gy - qy) / d.max(0.5) * w;
            });
            let squad_part = fear;
            // slime: a slow thing; within a dozen cells the herd grazes its
            // way off from it, only slime within six makes it run
            let (ns, (sx, sy)) = self.slime.near(gx, gy, 12.0);
            let shy = if ns > 6.0 {
                let w = (ns / 80.0).min(0.5);
                fear += w;
                tx += (gx - sx) * w * 0.2;
                ty += (gy - sy) * w * 0.2;
                Some((gx - sx, gy - sy))
            } else {
                None
            };
            let (n6, (s6x, s6y)) = self.slime.near(gx, gy, 6.0);
            if n6 > 4.0 {
                let w = (n6 / 10.0).min(2.5);
                fear += w;
                tx += (gx - s6x) * w * 0.3;
                ty += (gy - s6y) * w * 0.3;
            }
            // any piece of slime, a droplet too, within three cells
            let dr = self.slime.raw_d(gx, gy, 3.0);
            if dr < 3.0 {
                let gx_ = self.slime.raw_d(gx + 1.0, gy, 4.0) - self.slime.raw_d(gx - 1.0, gy, 4.0);
                let gy_ = self.slime.raw_d(gx, gy + 1.0, 4.0) - self.slime.raw_d(gx, gy - 1.0, 4.0);
                let w = (3.0 - dr) * 0.8;
                fear += w;
                tx += gx_ * w * 2.0;
                ty += gy_ * w * 2.0;
            }
            // The front stirring near (tier A): a launch or a knot of
            // holders within `STIR_R` puts the herd to flight (over 0.7
            // within about 20 cells), away from it.
            let (sf, (sax, say)) = self.stirred(gx, gy);
            if sf > 0.0 {
                let w = 1.2 * sf;
                let k = hyp(sax, say).max(1e-6);
                fear += w;
                tx += sax / k * w * 4.0;
                ty += say / k * w * 4.0;
            }
            // Burning ground within `HEAT_R`: run from it.
            if let Some((d, (hx, hy))) = self.heat_near(gx, gy, HEAT_R) {
                let w = 1.0 + 0.8 * (1.0 - d / HEAT_R);
                fear += w;
                tx += hx * w * 4.0;
                ty += hy * w * 4.0;
            }
            let slime_part = fear - squad_part;
            // A muster ripening fast within `RIPE_R`: heads up, facing it.
            let watch = self.ripe.iter().map(|r| (r, hyp(r.0 - gx, r.1 - gy))).filter(|x| x.1 < RIPE_R).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(r, _)| *r);
            // gunfire within 45: away from the shooters
            let (mut shx, mut shy_, mut shn) = (0.0f32, 0.0f32, 0.0f32);
            self.shooter_pts.within(gx, gy, sr, |(qx, qy), _| {
                shx += qx;
                shy_ += qy;
                shn += 1.0;
            });
            if shn > 0.0 {
                fear += 0.8;
                let (dx, dy) = (gx - shx / shn, gy - shy_ / shn);
                let dn = hyp(dx, dy) + 1e-6;
                tx += dx / dn * 1.2;
                ty += dy / dn * 1.2;
            }
            // its sentinel's call: off, away from what it saw, a beat
            // after it
            if let Some((cx_, cy_, _, _)) = self.herds.get(herd).and_then(|h| h.call).filter(|c| t >= c.2 && t < c.3 && !sentinel) {
                let (dx, dy) = (gx - cx_, gy - cy_);
                let dn = hyp(dx, dy).max(1e-3);
                fear += 1.0;
                tx += dx / dn * 2.0;
                ty += dy / dn * 2.0;
            }
            // in or by the line of fire: out sideways, to the herd's side
            let mut near_lane = 1e9f32;
            let mut nl: Option<Lane> = None;
            for (_, l) in &self.lanes {
                if (l.a.0 - gx).abs() > 80.0 || (l.a.1 - gy).abs() > 80.0 {
                    continue;
                }
                let dl = seg_dist(gx, gy, l);
                if dl < near_lane {
                    near_lane = dl;
                    nl = Some(*l);
                }
            }
            let (fd, fway) = self.fire_d(gx, gy);
            let g = &mut self.grazers[i];
            g.shy = shy;
            if fear > 0.7 && g.fear <= 0.7 {
                if sf > 0.0 {
                    self.tally[4] += 1;
                }
                if self.heat_near(gx, gy, HEAT_R).is_some() {
                    self.tally[5] += 1;
                }
            }
            let g = &mut self.grazers[i];
            if fear > 0.5 {
                g.slimed = slime_part > fear - slime_part;
                g.stirred = sf > 0.0;
            }
            if let Some(w) = watch {
                g.watch = Some(w);
            } else if g.watch.is_some_and(|w| t >= w.2) {
                g.watch = None;
            }
            if fd < 8.0 {
                // sidestep the bolt seen and its path ahead
                tx += fway.0 * (8.0 - fd);
                ty += fway.1 * (8.0 - fd);
                if g.fear < 2.0 {
                    g.ft = 0.0; // choose a line again now
                }
            }
            if near_lane < 14.0 || fd < 8.0 {
                fear += 1.4;
                let sd = sides[herd];
                if let (Some(l), true) = (nl, near_lane < 14.0) {
                    // out of the nearest lane, square to it; on the line
                    // itself, to the herd's side
                    let (vx, vy) = (l.b.0 - l.a.0, l.b.1 - l.a.1);
                    let l2 = vx * vx + vy * vy + 1e-9;
                    let u = (((gx - l.a.0) * vx + (gy - l.a.1) * vy) / l2).clamp(0.0, 1.0);
                    let (mut ox, mut oy) = (gx - (l.a.0 + u * vx), gy - (l.a.1 + u * vy));
                    let mut on = hyp(ox, oy);
                    if on < 1.5 {
                        if let Some((dir, s)) = sd {
                            (ox, oy, on) = (-dir.1 * s, dir.0 * s, 1.0);
                        }
                    }
                    if on > 1e-6 {
                        tx += ox / on * 4.0;
                        ty += oy / on * 4.0;
                    }
                } else if let Some((dir, s)) = sd {
                    tx += -dir.1 * s * 4.0;
                    ty += dir.0 * s * 4.0;
                }
            }
            g.fear = (g.fear * (-dt / 3.0).exp()).max(fear);
            g.tx = tx;
            g.ty = ty;
        }
        // alarm spreads through the herd
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let (o, g) = (&self.grazers[j], &self.grazers[i]);
                if o.fear > 1.0 && hyp(o.x - g.x, o.y - g.y) < 14.0 {
                    let (of, ovx, ovy) = (o.fear, o.vx, o.vy);
                    let g = &mut self.grazers[i];
                    g.fear = g.fear.max(0.9 * of);
                    if hyp(g.tx, g.ty) < 1e-3 {
                        g.tx = ovx;
                        g.ty = ovy;
                    }
                }
            }
        }
        for i in 0..n {
            let mut g = self.grazers[i].clone();
            let (mut ax, mut ay) = (0.0f32, 0.0f32);
            // each takes its own moment to bolt (a tenth to half a second)
            if g.fear > 0.7 {
                if g.go.is_none() {
                    g.go = Some(t + 0.08 + 0.4 * self.rng.f());
                }
            } else if g.fear < 0.5 {
                g.go = None;
            }
            let alarmed = g.fear > 0.7 && g.go.is_some_and(|go| t >= go);
            let was = g.alarmed;
            g.alarmed = alarmed;
            let watching = self.herds.get(g.herd).and_then(|h| h.sentinel) == Some(i);
            // Into the shell (G5): touched by the slime, or with it near
            // and no way out; out a moment after it has gone by.
            let there = |r: f32| self.slime.near(g.x, g.y, r).0 >= TUCK_MASS;
            if let Some(since) = g.tucked {
                if there(TUCK_CLEAR) {
                    g.out_at = t + g.peek;
                }
                if t >= g.out_at && t - since >= TUCK_LEAST {
                    g.tucked = None;
                }
            } else if g.wade != WADE_IN && !self.land.wet(g.x, g.y) && (there(TUCK_TOUCH) || (alarmed && g.slimed && there(TUCK_NEAR) && self.cornered(g.x, g.y))) {
                g.tucked = Some(t);
                g.peek = 1.5 + 2.5 * self.rng.f();
                g.out_at = t + g.peek;
                self.tally[11] += 1;
            }
            // The sentinel bolting calls the herd off, and puts up the
            // birds near it.
            if watching && alarmed && !was && g.tucked.is_none() {
                let n_ = hyp(g.tx, g.ty);
                let at = if n_ > 1e-6 { (g.x - g.tx / n_ * 20.0, g.y - g.ty / n_ * 20.0) } else { (g.x + g.h.cos() * 20.0, g.y + g.h.sin() * 20.0) };
                let from = t + 0.15 + 0.2 * self.rng.f();
                self.herds[g.herd].call = Some((at.0, at.1, from, t + 1.5));
                let bt = t + 0.2 + 0.3 * self.rng.f();
                self.bird_calls.push((bt, g.x, g.y));
                self.tally[12] += 1;
            }
            let on_watch = watching && g.fear < 0.5 && g.tucked.is_none();
            // herd spacing and pull; while a herd crosses, each side keeps
            // to its own (the ones over do not pull the rest into the
            // water, nor stand in the way of the one wading out)
            let (mut cx, mut cy, mut k, mut sepx, mut sepy, mut vx, mut vy) = (0.0f32, 0.0f32, 0usize, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let side = |w: u8| match w {
                WADE_OVER => 1,
                WADE_IN => 2,
                _ => 0,
            };
            for (j, o) in self.grazers.iter().enumerate() {
                if j == i {
                    continue;
                }
                let (dx, dy) = (o.x - g.x, o.y - g.y);
                let d = hyp(dx, dy);
                // spacing from every grazer (shells never overlap) ...
                if d < 5.5 {
                    sepx -= dx / d.max(0.2) * (5.5 - d);
                    sepy -= dy / d.max(0.2) * (5.5 - d);
                }
                // ... the pull only to its own side
                if d < 20.0 && !(o.herd == g.herd && side(o.wade) != side(g.wade)) {
                    k += 1;
                    cx += o.x;
                    cy += o.y;
                    vx += o.vx;
                    vy += o.vy;
                }
            }
            let mid = if k > 0 { (cx / k as f32, cy / k as f32) } else { (g.x, g.y) };
            if k > 0 {
                let kf = k as f32;
                let pull = if alarmed { 0.35 } else { 0.25 };
                ax += (cx / kf - g.x) * pull;
                ay += (cy / kf - g.y) * pull;
                if alarmed {
                    ax += (vx / kf - g.vx) * 0.6;
                    ay += (vy / kf - g.vy) * 0.6;
                }
            }
            ax += sepx * 10.0;
            ay += sepy * 10.0;
            let mut top;
            let mut face: Option<f32> = None;
            let cross = self.herds.get(g.herd).and_then(|h| h.cross);
            if g.tucked.is_some() {
                // In its shell: still, where it is, until it comes out.
                g.drinking = false;
                g.watch = None;
                g.go = None;
                top = 0.0;
            } else if let (WADE_IN, Some((fk, flip))) = (g.wade, g.ford) {
                // In the water: on across along the ford's line, slower than
                // on land (faster when frightened), keeping its spacing
                // from the one ahead and not pulled to the herd off the
                // line.
                g.drinking = false;
                g.watch = None;
                let (s0, e) = self.ford_ends(fk, flip);
                let len = hyp(e.0 - s0.0, e.1 - s0.1).max(1e-3);
                let (ux, uy) = ((e.0 - s0.0) / len, (e.1 - s0.1) / len);
                let along = (g.x - s0.0) * ux + (g.y - s0.1) * uy;
                let (px, py) = (s0.0 + ux * (along + 3.0), s0.1 + uy * (along + 3.0));
                let (dx, dy) = (px - g.x, py - g.y);
                let d = hyp(dx, dy).max(1e-3);
                ax = sepx * 3.0 + dx / d * 8.0;
                ay = sepy * 3.0 + dy / d * 8.0;
                top = if alarmed { 2.4 } else { 1.2 };
                g.pause += dt; // its time on the ford
                if along >= len - 1.0 {
                    g.wade = WADE_OVER;
                    g.ford = None;
                    g.pause = 0.0;
                    // on up the far bank to graze, clear of the landing
                    g.wtx = e.0 + ux * 6.0;
                    g.wty = e.1 + uy * 6.0;
                    g.wt = 3.0;
                }
            } else if alarmed {
                g.drinking = false;
                // a line out, chosen twice a second: away from the fright,
                // clear of the lines of fire, water, rock, crystals and
                // slime
                g.ft -= dt;
                if g.ft <= 0.0 || g.fh.is_none() {
                    g.ft = 0.5;
                    let (mut ax_, mut ay_) = (g.tx, g.ty);
                    if hyp(ax_, ay_) < 1e-6 {
                        if let Some(((qx, qy), _)) = self.soldiers.nearest(g.x, g.y, 80.0) {
                            ax_ = g.x - qx;
                            ay_ = g.y - qy;
                        }
                    }
                    let a0 = if hyp(ax_, ay_) > 1e-6 { ay_.atan2(ax_) } else { g.fh.unwrap_or(g.h) };
                    let mut best = (a0, -1e9f32);
                    for k2 in 0..16 {
                        let a = a0 + k2 as f32 * PI / 8.0;
                        let (ca, sa) = (a.cos(), a.sin());
                        let mut sc = (a - a0).cos() + 0.25 * self.rng.f(); // each weighs it a little its own way
                        for r in [2.5f32, 5.0, 10.0, 15.0] {
                            let (qx, qy) = (g.x + ca * r, g.y + sa * r);
                            if self.land.wet(qx, qy) || self.land.rock(qx, qy) || self.land.at(&self.land.d_crys, qx, qy) < 3.0 || !self.land.inside(qx, qy, 2.0) {
                                sc -= if r < 3.0 { 3.0 } else { 1.5 }; // not straight into the river
                            }
                            if self.slime.thick(qx, qy) > 0.5 {
                                sc -= 1.0;
                            } else if self.slime.piece_d(qx, qy, 8.0) < 8.0 || self.slime.raw_d(qx, qy, 3.0) < 3.0 {
                                // not toward the slime either: caught between
                                // it and the squad, a herd breaks sideways
                                sc -= 1.5;
                            }
                            if self.lanes.iter().any(|(_, l)| seg_dist(qx, qy, l) < 7.0) {
                                sc -= 3.0;
                            }
                            if self.fire_d(qx, qy).0 < 5.0 {
                                sc -= 3.0;
                            }
                            // not into a fire (tier A)
                            if self.heat.any_within(qx, qy, 4.0) {
                                sc -= 3.0;
                            }
                        }
                        // From the slime, its front or a fire, uphill
                        // (the slime runs down since 12-04); driven by
                        // the front, not toward the squad (the review).
                        if g.slimed {
                            let climb = self.land.elev(g.x + ca * 10.0, g.y + sa * 10.0) - self.land.elev(g.x, g.y);
                            sc += 0.5 * (climb / 3.0).clamp(-1.0, 1.0);
                        }
                        if g.stirred && self.soldiers.any_within(g.x + ca * 15.0, g.y + sa * 15.0, 45.0) {
                            sc -= 1.5;
                        }
                        if sc > best.1 {
                            best = (a, sc);
                        }
                    }
                    g.fh = Some(best.0);
                }
                // its own line: a slow veer about the chosen one
                g.veer += (self.rng.f() - 0.5) * 0.6 * dt - g.veer * 0.3 * dt;
                let h = g.fh.unwrap_or(g.h) + g.veer;
                ax += h.cos() * 40.0;
                ay += h.sin() * 40.0;
                // its own pace, surging with its stride
                top = g.run * (1.0 + 0.08 * (g.gait * 2.0).sin());
            } else if let (WADE_TO, Some(c), true) = (g.wade, cross, g.fear < 0.5) {
                // To the near bank of the ford; at it, a pause facing the
                // far side, then in, one at a time.
                g.drinking = false;
                g.watch = None;
                let (s0, e) = self.ford_ends(c.k, c.flip);
                let (dx, dy) = (s0.0 - g.x, s0.1 - g.y);
                let d = hyp(dx, dy);
                // near the bank, waiting its turn behind the others
                if d < 8.0 {
                    g.pause += dt;
                }
                if d > 2.5 && g.pause < 25.0 {
                    // down the walk to the bank, round rock and water
                    // (straight at it once near, or off the walk)
                    let way = self.cross_ways.get(g.herd).and_then(|w| w.as_ref());
                    let here = way.map_or(f32::INFINITY, |w| self.land.at(w, g.x, g.y));
                    let mut go = (dx / d, dy / d);
                    if let (Some(w), true) = (way, here.is_finite() && d > 4.0) {
                        let mut best = here;
                        for k2 in 0..8 {
                            let a = k2 as f32 * PI / 4.0;
                            let v = self.land.at(w, g.x + 2.0 * a.cos(), g.y + 2.0 * a.sin());
                            if v < best {
                                best = v;
                                go = (a.cos(), a.sin());
                            }
                        }
                    }
                    ax += go.0 * 6.0;
                    ay += go.1 * 6.0;
                    top = 2.0;
                } else {
                    ax -= g.vx * 4.0;
                    ay -= g.vy * 4.0;
                    face = Some((e.1 - s0.1).atan2(e.0 - s0.0));
                    top = 0.3;
                    let busy = self.grazers.iter().any(|o| o.wade == WADE_IN && hyp(o.x - s0.0, o.y - s0.1) < 4.5);
                    if g.pause > 0.8 + g.size && !busy {
                        g.wade = WADE_IN;
                        g.ford = Some((c.k, c.flip));
                        g.pause = 0.0;
                    }
                }
            } else if self.herds.get(g.herd).is_some_and(|h| h.drink.is_some()) && g.fear < 0.5 {
                // thirsty: down to the water by open ground, at a walk;
                // at its edge, stand and drink facing it
                g.watch = None;
                if self.land.at(&self.land.d_drink, g.x, g.y) <= 1.0 {
                    g.drinking = true;
                    ax -= g.vx * 4.0;
                    ay -= g.vy * 4.0;
                    let (wx, wy) = self.land.grad(&self.land.d_out, g.x, g.y);
                    if hyp(wx, wy) > 1e-6 {
                        face = Some((-wy).atan2(-wx));
                    }
                    top = 0.3;
                } else {
                    g.drinking = false;
                    let here = self.land.at(&self.land.d_drink, g.x, g.y);
                    let mut best = (0.0f32, 0.0f32, here);
                    for k2 in 0..8 {
                        let a = k2 as f32 * PI / 4.0;
                        let d = self.land.at(&self.land.d_drink, g.x + 2.0 * a.cos(), g.y + 2.0 * a.sin());
                        if d < best.2 {
                            best = (a.cos(), a.sin(), d);
                        }
                    }
                    ax += best.0 * 6.0;
                    ay += best.1 * 6.0;
                    top = 3.0;
                }
            } else if let (Some(_), true) = (self.herds.get(g.herd).and_then(|h| h.follow), g.fear < 0.5) {
                // Trailing the squad: to where it was a little while ago,
                // heads up; within 55 cells of a soldier it stops and
                // watches.
                g.drinking = false;
                g.watch = None;
                let near = self.soldiers.nearest(g.x, g.y, 55.0);
                match (near, trail_to) {
                    (None, Some((px, py))) if hyp(px - g.x, py - g.y) > 4.0 => {
                        let (dx, dy) = (px - g.x, py - g.y);
                        let d = hyp(dx, dy);
                        ax += dx / d * 6.0;
                        ay += dy / d * 6.0;
                        top = 2.6;
                    }
                    _ => {
                        ax -= g.vx * 3.0;
                        ay -= g.vy * 3.0;
                        if let Some(((qx, qy), _)) = near.or_else(|| self.soldiers.nearest(g.x, g.y, 150.0)) {
                            face = Some((qy - g.y).atan2(qx - g.x));
                        }
                        top = 0.3;
                    }
                }
            } else if let Some(to) = self
                .herds
                .get(g.herd)
                .and_then(|h| h.back)
                .map(|b| b.to)
                .filter(|to| g.fear < 0.5 && hyp(to.0 - g.x, to.1 - g.y) > 8.0 && cores.get(g.herd).copied().flatten().is_some_and(|c| hyp(c.0 - g.x, c.1 - g.y) < CORE_R + 10.0))
            {
                // Coming back onto ground the slime left: down the walk
                // to it at an amble, grazing again once there.
                g.drinking = false;
                g.watch = None;
                let (dx, dy) = (to.0 - g.x, to.1 - g.y);
                let d = hyp(dx, dy);
                let way = self.back_ways.get(g.herd).and_then(|w| w.as_ref());
                let here = way.map_or(f32::INFINITY, |w| self.land.at(w, g.x, g.y));
                let mut go = (dx / d, dy / d);
                if let (Some(w), true) = (way, here.is_finite() && d > 4.0) {
                    let mut best = here;
                    for k2 in 0..8 {
                        let a = k2 as f32 * PI / 4.0;
                        let v = self.land.at(w, g.x + 2.0 * a.cos(), g.y + 2.0 * a.sin());
                        if v < best {
                            best = v;
                            go = (a.cos(), a.sin());
                        }
                    }
                }
                ax += go.0 * 9.0;
                ay += go.1 * 9.0;
                top = 3.5;
            } else if let Some(w) = g.watch.filter(|_| g.fear < 0.5) {
                // a muster ripening: stop and face it, head up
                ax -= g.vx * 2.0;
                ay -= g.vy * 2.0;
                face = Some((w.1 - g.y).atan2(w.0 - g.x));
                top = 0.3;
            } else if on_watch {
                // On watch: to its lookout, then still, head up, facing
                // the nearest danger or looking out from the herd in a
                // slow sweep.
                g.drinking = false;
                let (dx, dy) = (g.wtx - g.x, g.wty - g.y);
                let d = hyp(dx, dy);
                if d > 0.8 {
                    ax += dx / d * 4.0;
                    ay += dy / d * 4.0;
                    top = 1.6;
                } else {
                    ax = sepx * 10.0 - g.vx * 4.0;
                    ay = sepy * 10.0 - g.vy * 4.0;
                    top = 0.3;
                    face = Some(self.lookout_face(i, &g, mid));
                }
            } else {
                g.drinking = false;
                // graze: amble to a better patch now and then
                g.wt -= dt;
                if g.wt <= 0.0 {
                    let mut best = ((g.x, g.y), -1.0f32);
                    for _ in 0..8 {
                        let a = self.rng.f() * TAU;
                        let r = 2.0 + self.rng.f() * 7.0;
                        let (x, y) = (g.x + r * a.cos(), g.y + r * a.sin());
                        let mut v = self.land.at(&self.land.plant_s, x, y) + self.rng.f() * 0.2;
                        if let Some(sh) = g.shy {
                            // grazing its way off the slime
                            v += 0.15 * ((x - g.x) * sh.0 + (y - g.y) * sh.1) / (r * (hyp(sh.0, sh.1) + 1e-6));
                        }
                        if v > best.1 && self.open(x, y, 1.0) {
                            best = ((x, y), v);
                        }
                    }
                    g.wtx = best.0 .0;
                    g.wty = best.0 .1;
                    g.wt = 2.0 + self.rng.f() * 5.0;
                }
                let (dx, dy) = (g.wtx - g.x, g.wty - g.y);
                let d = hyp(dx, dy);
                if d > 0.6 {
                    ax += dx / d * 4.0;
                    ay += dy / d * 4.0;
                }
                top = 1.6;
            }
            // keep out of water and rock, off crystals
            let wet_pad = if g.wade == WADE_IN {
                0.0
            } else if g.wade == WADE_TO {
                1.0
            } else if self.herds.get(g.herd).is_some_and(|h| h.drink.is_some()) {
                1.2
            } else {
                2.5
            };
            for (arr, pad) in [(&self.land.d_out, wet_pad), (&self.land.d_rock, 2.5), (&self.land.d_crys, 4.0)] {
                if self.land.at(arr, g.x, g.y) < pad {
                    let (gx, gy) = self.land.grad(arr, g.x, g.y);
                    ax += gx * 30.0;
                    ay += gy * 30.0;
                }
            }
            // Each planet's animal its own pace (Scott 12-12 06:33Z: "different
            // body shape, walking animation, maybe movement differences"):
            // the strider's long legs carry it faster, the yak and the newt
            // slower (the newt quicker swimming, as `an_newt` draws it
            // swimming), the rooter bolts. The hopper goes in bounds: held
            // nearly still for the part of a hop its feet are down
            // (`view.wgsl` `an_hopper`, ground 0.4 of the cycle) and quick
            // in the air, so it moves hop, pause, hop at a graze and in
            // long even bounds when it runs.
            let running = top > 4.0;
            let want = top;
            let pace = match self.kin {
                1 => if running { 1.3 } else { 1.2 },
                2 => {
                    let k = ((g.wet - 0.25) / 0.35).clamp(0.0, 1.0);
                    let swim = k * k * (3.0 - 2.0 * k);
                    lerp(if running { 0.6 } else { 0.7 }, 1.1, swim)
                }
                3 => {
                    let hop = (g.gait * HOP_STRIDES).rem_euclid(TAU) / TAU;
                    match (hop < 0.4, running) {
                        (true, true) => 0.8,
                        (true, false) => 0.08,
                        (false, true) => 1.25,
                        (false, false) => 1.5,
                    }
                }
                4 => if running { 1.15 } else { 1.0 },
                5 => if running { 0.85 } else { 0.8 },
                _ => 1.0,
            };
            // A quicker pace pushes harder too: the drag holds a walk at
            // its push over 2.5, which is its top (1.6 at a graze), so a
            // higher top alone was never reached (the 12-12 review: the
            // strider grazed no faster, the hopper's bounds were slow).
            let push = pace.max(1.0);
            g.vx += ax * push * dt;
            g.vy += ay * push * dt;
            g.vx *= (-dt * 2.5).exp();
            g.vy *= (-dt * 2.5).exp();
            let sp = hyp(g.vx, g.vy);
            // Uphill is slow, as for soldiers (`hills.rs`, climb 2): a herd
            // strings out up a slope.
            if sp > 0.3 {
                let rise = self.land.rise(g.x, g.y, g.vx / sp, g.vy / sp, self.u);
                if rise > 0.0 {
                    top /= 1.0 + 2.0 * rise;
                }
            }
            // (each planet's pace, above)
            top *= pace;
            top = top.max(0.0);
            if sp > top {
                g.vx = g.vx / sp * top;
                g.vy = g.vy / sp * top;
            }
            // Turning like an animal (Scott 12-12 22:02Z: "The animals just
            // rotating in place around an axis central to there body doesn't
            // look like realistic turning"). Before, its push moved it any
            // way at once and its heading followed (2.5 a second, 2 on the
            // spot), so a grazer off to a patch behind it spun on its middle
            // as it slid there. Now its push (`vx`, `vy`) is where it would
            // go, and it goes where it faces: the part along its heading
            // carries it, a little of a sideways part (more bolting), none
            // backwards. It turns toward where it would go no faster than
            // its pace allows (walking, round in about half a body length),
            // and a turn from standing (a patch behind it, the water, the
            // muster) pivots on its hind legs: they stay put while its front
            // swings round, its feet stepping (`turn`, drawn as its spine
            // bending into the turn).
            let len = 3.0 * body_scale(self.kin) * g.size;
            let (c0, s0) = (g.h.cos(), g.h.sin());
            let fwd0 = (g.vx * c0 + g.vy * s0).max(0.0);
            let h0 = g.h;
            let want_h = match face {
                Some(a) => Some(a),
                None if hyp(g.vx, g.vy) > 0.15 => Some(g.vy.atan2(g.vx)),
                None => None,
            };
            if let Some(a) = want_h {
                let dh = wrap(a - g.h);
                let most = (if alarmed { 4.0 } else { 1.3 } + fwd0 / (0.5 * len)) * dt;
                g.h = wrap(g.h + (dh * (dt * if alarmed { 10.0 } else { 4.0 }).min(1.0)).clamp(-most, most));
            }
            let spun = wrap(g.h - h0);
            g.turn = lerp(g.turn, spun / dt.max(1e-4), 1.0 - (-dt * 8.0).exp());
            let (c, s) = (g.h.cos(), g.h.sin());
            let fwd = (g.vx * c + g.vy * s).max(0.0);
            let across = (-g.vx * s + g.vy * c) * if alarmed { 0.3 } else { 0.15 };
            let (mx, my) = (c * fwd - s * across, s * fwd + c * across);
            // It turns about its hind legs, walking or standing, as a cart
            // turns about its back wheels: they go only where it faced,
            // and its front swings round (with the pivot faded out at a
            // walk, a fifth of its turning was still on its middle).
            let hip = 0.3 * len;
            let (nx, ny) = (g.x + mx * dt + hip * (c - c0), g.y + my * dt + hip * (s - s0));
            // Not onto slime as the walkers have it, unless already on it.
            // (Tried in the mock-up and dropped: keeping a shell off a
            // droplet as the frame draws it froze grazers or steered them
            // into bolts; `Reports/fauna-2026-12-05/README.md`.)
            let here_slime = self.slime.raw_d(g.x, g.y, 1.0) < 1.0;
            // wading: the ford's water too (any shallow water, should it
            // have been pushed off the line for 30 s, so none is stranded)
            let fording = g.wade == WADE_IN;
            let loose = fording && g.pause > 30.0;
            let free = |x: f32, y: f32| {
                self.land.inside(x, y, 1.0)
                    && (!self.land.wet(x, y) || (fording && self.land.ford[self.land.idx(x, y)]) || (loose && self.land.at(&self.land.d_in, x, y) < 4.0))
                    && !self.land.rock(x, y)
                    && self.land.at(&self.land.d_crys, x, y) > 1.5
                    && (here_slime || self.slime.raw_d(x, y, 1.0) >= 1.0)
            };
            if free(nx, ny) {
                g.x = nx;
                g.y = ny;
            } else if free(nx, g.y) {
                // slide along the bank
                g.x = nx;
                g.vy *= 0.3;
            } else if free(g.x, ny) {
                g.y = ny;
                g.vx *= 0.3;
            } else {
                g.vx *= 0.3;
                g.vy *= 0.3;
            }
            // how fast its feet go: walking, or stepping round in a turn
            let sp = hyp(mx, my).max(g.turn.abs() * 0.4 * len);
            g.mv = sp;
            // (the hopper's bounds come quicker at a graze and slower in a
            // run than strides would: with the strides' rate a hop at a
            // graze hung in the air 1.5 s)
            // (and, held still on the ground between hops, it keeps on
            // through the hop while it means to go: `want`)
            let rate = if self.kin == 3 { 0.6 * sp + if sp > 0.15 || want > 0.5 { 2.5 } else { 0.0 } } else { 1.2 * sp + if sp > 0.15 { 0.4 } else { 0.0 } };
            g.gait = (g.gait + dt * rate) % (TAU * 64.0);
            g.bound = lerp(g.bound, if want > 0.5 { 1.0 } else { 0.0 }, 1.0 - (-dt * 4.0).exp());
            let trailing = g.fear < 0.5 && self.herds.get(g.herd).is_some_and(|h| h.follow.is_some());
            let up = (g.fear > 0.35 || sp > 2.0 || (g.watch.is_some() && !g.drinking) || g.wade == WADE_IN || trailing || on_watch) && g.tucked.is_none();
            g.head = lerp(g.head, if up { 1.0 } else { 0.0 }, 1.0 - (-dt * 5.0).exp());
            // in fast (about 0.4 s), out slower
            let tk = if g.tucked.is_some() { 1.0 } else { 0.0 };
            g.tuck += (tk - g.tuck) * (1.0 - (-dt / if tk > g.tuck { 0.13 } else { 0.25 }).exp());
            // How far down it is in the water: by its distance in from
            // the nearer bank along the ford, half a shell at the edge to
            // most of it mid-stream; and its shell wet, drying over some
            // seconds out of it.
            let in_water = self.land.wet(g.x, g.y);
            let deep = match (in_water, g.ford) {
                (true, Some((fk, flip))) => {
                    let (s0, e) = self.ford_ends(fk, flip);
                    let len = hyp(e.0 - s0.0, e.1 - s0.1);
                    let along = hyp(g.x - s0.0, g.y - s0.1);
                    0.35 + 0.65 * ((along - 3.0).min(len - 3.0 - along).max(0.0) / 2.0).min(1.0)
                }
                (true, None) => 0.5,
                _ => 0.0,
            };
            g.wet += (deep - g.wet) * (1.0 - (-dt * 4.0).exp());
            g.damp = if in_water { 1.0 } else { g.damp * (-dt / 8.0).exp() };
            g.alarm = (g.fear - 0.5).clamp(0.0, 1.0);
            self.grazers[i] = g;
        }
    }

    // -------------------------------------------------------------- drawing
    /// The animals to draw now, in world cells: fish and the ones on the
    /// ground first (`ground`), birds in the air after (`air`).
    pub fn drawn(&self, ground: &mut Vec<Drawn>, air: &mut Vec<Drawn>) {
        let u = self.u;
        let w = |x: f32, y: f32| (x * u, y * u);
        let kin = self.kin;
        // the lizards first: anything else is over them
        self.lizards.drawn(u, kin, ground);
        for (k, f) in self.fish.iter().enumerate() {
            // the bed shows near the bank and is lost by 6 cells out
            let depth = ((self.land.at(&self.land.d_in, f.x, f.y) - 3.0) / 3.0).clamp(0.0, 1.0);
            let clear = 1.0 - depth;
            if clear < 0.03 {
                continue;
            }
            let um = hyp(f.vx, f.vy);
            // the tail's swing, smaller in a glide (`thrust`)
            let amp = (0.07 + 0.08 * (um / 8.0).min(1.0)) * (0.3 + 0.7 * f.thrust);
            // the tail's swing and where it is in its beat (12-12: the
            // view runs the wave down the whole body from it)
            ground.push(Drawn { kind: FISH, at: w(f.x, f.y), size: f.len * u, shadow: u, heading: f.h, p: [amp / 0.3, f.flash, clear, f.wag.rem_euclid(TAU) / TAU], fade: 1.0, wet: 0.0, damp: 0.0, kin, id: mark_id(k, 0x0f15), tuck: 0.0, bend: 0.0 });
        }
        for (k, g) in self.grazers.iter().enumerate() {
            // wholly under the leaves: not drawn (the leaves are laid back
            // over the rest, pixel by pixel)
            if self.crowns.depth(g.x, g.y) > 3.5 * g.size + 1.0 {
                continue;
            }
            let sp = g.mv;
            // Each planet's grazer is its own creature (Scott 06:33Z,
            // "actual different animals"; `view.wgsl`'s `an_strider` and
            // the rest): its size and how many strides it takes for its
            // pace (64 times each a whole number, so the phase holds when
            // `gait` wraps). The shell's are as before.
            let scale = body_scale(kin);
            let strides = match kin {
                1 => 1.0,          // the strider: long slow stilt strides
                2 => 2.0,          // the bog newt: long, wriggling
                3 => HOP_STRIDES,  // the hopper: a bound a cycle
                4 => 2.75,         // the rooter: a quick trot
                5 => 2.5,          // the yak: a short plod
                _ => 2.0,
            };
            let phase = (g.gait * strides).rem_euclid(TAU) / TAU;
            // the young carry it in their markings' top bit
            let id = (mark_id(k, 0x6a2e) & 127) | if g.size < 0.6 { 128 } else { 0 };
            ground.push(Drawn { kind: GRAZER, at: w(g.x, g.y), size: 3.0 * scale * g.size * u, shadow: 0.45 * u, heading: g.h, p: [(if kin == 3 { (sp / 1.2).max(g.bound) } else { sp / 1.2 }).min(1.0), g.head, g.alarm, phase], fade: 1.0, wet: g.wet, damp: g.damp, kin, id, tuck: g.tuck, bend: (g.turn / 2.5).clamp(-1.0, 1.0) });
        }
        for (k, b) in self.birds.iter().enumerate() {
            if b.state == Wing::Gone {
                continue;
            }
            let sitting = b.sitting();
            let under = self.crowns.inside(b.x, b.y);
            if sitting && under && !b.ground {
                continue; // in the leaves: unseen until it lifts
            }
            // Dropping into the leaves, or rising out of them: it fades
            // with its height over the crown (the review, 12-08: cut at
            // 0.2 it vanished whole, its shadow still cells away). A
            // forager under a crown's edge is drawn: the view lays the
            // leaves back over it pixel by pixel.
            let fade = if !sitting && under { (b.alt / 0.35).clamp(0.0, 1.0) } else { 1.0 };
            if fade < 0.02 {
                continue;
            }
            if sitting {
                if !b.ground {
                    continue;
                }
                // on open ground: a small body, the head dipping in bouts
                // of pecks, up and looking round between them
                // 12-12: 1.4 times the mock-up's (flying, they read as
                // moths at zoom 9)
                let size = BIRD_DRAWN * b.size;
                let bout = (b.turn_t.rem_euclid(1.3)) < 0.8 && b.state == Wing::Perch;
                let peck = if bout { 0.13 * b.phase.sin().max(0.0) } else { -0.04 };
                ground.push(Drawn { kind: FORAGER, at: w(b.x, b.y), size: size * u, shadow: 0.3 * u, heading: b.ghd, p: [(peck + 0.1) / 0.25, 0.0, 0.0, 0.0], fade: 1.0, wet: 0.0, damp: 0.0, kin, id: mark_id(k, 0xb17d), tuck: 0.0, bend: 0.0 });
                continue;
            }
            let heading = if b.vx != 0.0 || b.vy != 0.0 { b.vy.atan2(b.vx) } else { b.phase };
            let flap = b.phase.sin() * (1.0 - b.glide) + 0.55 * b.glide;
            let size = BIRD_DRAWN * b.size * (0.9 + 0.15 * b.alt);
            let shade = (120.0 - 60.0 * b.alt) / 255.0;
            air.push(Drawn { kind: BIRD, at: w(b.x, b.y), size: size * u, shadow: (2.5 + 7.0 * b.alt) * u, heading, p: [(flap + 1.0) * 0.5, b.glide, shade, 0.0], fade, wet: 0.0, damp: 0.0, kin, id: mark_id(k, 0xb17d), tuck: 0.0, bend: 0.0 });
        }
        self.wading_birds.drawn(u, kin, &self.land, ground, air);
        // the raptors last: high over the small birds
        self.raptors.drawn(u, kin, air);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A meadow `w` x `h` fine cells with a river along y in [ry0, ry1)
    /// running east, and a grove.
    pub(super) struct Map {
        pub(super) w: usize,
        h: usize,
        wet: Vec<bool>,
        pub(super) rock: Vec<bool>,
        wall: Vec<bool>,
        plant: Vec<f32>,
        flow: Vec<u8>,
        trees: Vec<((f32, f32), f32)>,
    }

    pub(super) fn map(w: usize, h: usize, river: Option<(usize, usize)>) -> Map {
        let mut wet = vec![false; w * h];
        let mut flow = vec![0u8; w * h];
        if let Some((a, b)) = river {
            for y in a..b {
                for x in 0..w {
                    wet[y * w + x] = true;
                    flow[y * w + x] = 5 << 5; // level 5, way 0: east
                }
            }
        }
        let trees = (0..12).map(|k| (((30 + (k % 4) * 40) as f32, (30 + (k / 4) * 30) as f32), 7.0)).collect();
        let plant = wet.iter().map(|&x| if x { 0.0 } else { 0.6 }).collect();
        Map { w, h, wet, rock: vec![false; w * h], wall: vec![false; w * h], plant, flow, trees }
    }

    pub(super) fn ground(m: &Map) -> Ground<'_> {
        Ground { w: m.w, h: m.h, u: 1.0, wet: &m.wet, rock: &m.rock, wall: &m.wall, plant: &m.plant, flow: &m.flow, crystals: &[], trees: &m.trees, landing: Some((5.0, 5.0)), elev: &[], deep: &[], nests: &[], flora: Some(0), seed: 7 }
    }

    fn now(t: f32, soldiers: &[(f32, f32, bool)]) -> Now<'_> {
        Now { t, soldiers, stepped: true, shots: &[], bullets: &[], bare: None, slime: None, wall: None, front: None, turrets: &[], charge: &[] }
    }

    fn run(f: &mut Fauna, from: f32, secs: f32, soldiers: &[(f32, f32, bool)]) {
        let mut t = from;
        while t < from + secs {
            t += 1.0 / 60.0;
            f.step(&now(t, soldiers));
        }
    }

    #[test]
    fn edt_matches_brute_force() {
        let (w, h) = (23, 17);
        let feat: Vec<bool> = (0..w * h).map(|i| (i * 7919) % 31 == 0).collect();
        let d = edt(w, h, |i| feat[i]);
        for (i, &got) in d.iter().enumerate() {
            let best = feat.iter().enumerate().filter(|&(_, &f)| f).map(|(j, _)| hyp((i % w) as f32 - (j % w) as f32, (i / w) as f32 - (j / w) as f32)).fold(1e3f32, f32::min);
            assert!((got - best).abs() < 1e-3, "cell {i}: {got} vs {best}");
        }
    }

    #[test]
    fn the_same_map_gives_the_same_animals() {
        let m = map(240, 160, Some((100, 112)));
        let g = ground(&m);
        let mut a = Fauna::new(&g, &now(0.0, &[]));
        let mut b = Fauna::new(&g, &now(0.0, &[]));
        run(&mut a, 0.0, 3.0, &[]);
        run(&mut b, 0.0, 3.0, &[]);
        let (mut da, mut db) = (Vec::new(), Vec::new());
        let (mut aa, mut ab) = (Vec::new(), Vec::new());
        a.drawn(&mut da, &mut aa);
        b.drawn(&mut db, &mut ab);
        assert!(!da.is_empty());
        assert_eq!(da, db);
        assert_eq!(aa, ab);
    }

    #[test]
    fn there_are_grazers_birds_and_fish_and_none_in_caves() {
        let m = map(240, 160, Some((100, 112)));
        let f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let (g, b, fi) = f.counts();
        assert!(g >= 5 && b >= 6 && fi >= 3, "grazers {g} birds {b} fish {fi}");
        let mut caves = ground(&m);
        caves.flora = Some(6);
        assert_eq!(Fauna::new(&caves, &now(0.0, &[])).counts(), (0, 0, 0));
    }

    /// A still pond (no current), clear of the test map's trees.
    fn pond_map() -> Map {
        let mut m = map(240, 160, None);
        for y in 110..150 {
            for x in 60..180 {
                m.wet[y * m.w + x] = true;
                m.plant[y * m.w + x] = 0.0;
            }
        }
        m
    }

    #[test]
    fn still_water_fish_swim_where_they_point_and_never_hang() {
        let m = pond_map();
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let n = f.fish.len();
        assert!(n >= 3, "{n} fish in the pond");
        let (mut moving, mut along, mut hovers) = (0usize, 0usize, 0usize);
        let (mut windows, mut hung) = (0usize, 0usize);
        let mut was: Vec<(f32, f32)> = f.fish.iter().map(|x| (x.x, x.y)).collect();
        let mut t = 0.0f32;
        for k in 1..=60 * 60 {
            t += 1.0 / 60.0;
            f.step(&now(t, &[]));
            for x in &f.fish {
                assert!(f.land.wet(x.x, x.y), "a fish left the water");
                let sp = hyp(x.vx, x.vy);
                if sp > 0.8 {
                    moving += 1;
                    if (x.vy.atan2(x.vx) - x.h).cos() > 0.9 {
                        along += 1;
                    }
                }
                hovers += usize::from(x.stroke == STROKE_HOVER);
            }
            if k % (60 * 4) == 0 {
                for (j, x) in f.fish.iter().enumerate() {
                    windows += 1;
                    hung += usize::from(hyp(x.x - was[j].0, x.y - was[j].1) < 0.5);
                    was[j] = (x.x, x.y);
                }
            }
        }
        assert!(along * 10 >= moving * 9, "{along} of {moving} moving frames swam along the heading");
        assert!(hung * 10 <= windows, "{hung} of {windows} four-second windows hung still");
        assert!(hovers > 0, "never a hover");
        // they keep to the shallows where the bed shows
        let deep = f.fish.iter().filter(|x| f.land.at(&f.land.d_in, x.x, x.y) > 6.0).count();
        assert!(deep == 0, "{deep} of {n} fish out past the shallows");
    }

    #[test]
    fn fish_dart_from_a_launch_at_the_bank() {
        let m = map(240, 160, Some((100, 112)));
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 4.0, &[]);
        let k = f.fish[0].shoal;
        let (cx, cy) = f.fish.iter().filter(|x| x.shoal == k).fold((0.0, 0.0), |a, x| (a.0 + x.x, a.1 + x.y));
        let c = f.fish.iter().filter(|x| x.shoal == k).count() as f32;
        let (cx, cy) = (cx / c, cy / c);
        assert!(f.fish.iter().all(|x| x.dart <= 0.0), "a fish darting before the launch");
        // the front launches on the bank beside the shoal
        let bank = if cy - 100.0 < 112.0 - cy { 97.0 } else { 115.0 };
        f.launch = vec![(cx, bank)];
        f.launch_t = 4.0;
        run(&mut f, 4.0, 0.5, &[]);
        let darted = f.fish.iter().filter(|x| x.shoal == k && x.fear > 0.6).count();
        assert!(darted as f32 >= c * 0.5, "{darted} of {c} took fright");
    }

    /// A square of slime `side` cells across at `at` on a `w` x `h` map
    /// (u 1), as the window's grid would carry it (bins of 2 fine cells).
    fn slime_patch(w: usize, h: usize, at: Option<(f32, f32)>, side: f32) -> Vec<u32> {
        let gw = w / 2;
        let mut c = vec![0u32; gw * (h / 2)];
        if let Some((ax, ay)) = at {
            for (i, v) in c.iter_mut().enumerate() {
                let (x, y) = (((i % gw) as f32 + 0.5) * 2.0, ((i / gw) as f32 + 0.5) * 2.0);
                if (x - ax).abs() < side / 2.0 && (y - ay).abs() < side / 2.0 {
                    *v = 4;
                }
            }
        }
        c
    }

    /// Life comes back: a herd walks back onto ground the slime has left,
    /// but not while the slime holds it, nor before `BACK_WAIT`.
    #[test]
    fn a_herd_comes_back_onto_ground_the_slime_left() {
        let m = map(240, 160, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &[]);
        for h in &mut f.herds {
            h.back_at = 0.0;
            h.thirst_at = 1e9;
            h.cross_at = 1e9;
            h.follow_at = 1e9;
        }
        let herd = f.grazers[0].herd;
        let mid = herd_mid(&f, herd);
        let at = (if mid.0 > 120.0 { mid.0 - 70.0 } else { mid.0 + 70.0 }, mid.1.clamp(30.0, 130.0));
        let on = slime_patch(240, 160, Some(at), 16.0);
        f.see(Fauna::look(&SlimeGrid { counts: &on, gw: 120, bin: 2.0 }, (240, 160, 1.0)));
        run(&mut f, 1.0, 9.0, &[]);
        let d0 = hyp(herd_mid(&f, herd).0 - at.0, herd_mid(&f, herd).1 - at.1);
        assert!(d0 > 55.0, "the herd went toward the slime ({d0:.0} off)");
        let off = slime_patch(240, 160, None, 0.0);
        f.see(Fauna::look(&SlimeGrid { counts: &off, gw: 120, bin: 2.0 }, (240, 160, 1.0)));
        run(&mut f, 10.0, 8.0, &[]);
        assert_eq!(f.tally[8], 0, "came back before BACK_WAIT");
        run(&mut f, 18.0, 70.0, &[]);
        assert!(f.tally[8] >= 1, "no herd came back");
        // onto the patch's near squares (16 across, squares of 8)
        let d1 = hyp(herd_mid(&f, herd).0 - at.0, herd_mid(&f, herd).1 - at.1);
        assert!(d1 < 26.0 && d0 - d1 > 35.0, "the herd went from {d0:.0} to {d1:.0} cells off the ground the slime left");
    }

    /// Birds mob a lone piece of slime: a calm crown flock near it rises
    /// and circles it low; a big body draws no mob; a soldier coming up
    /// breaks the circle and no new mob starts while he stands there.
    #[test]
    fn birds_mob_a_lone_piece_of_slime() {
        let m = map(400, 300, None);
        let s: [(f32, f32, bool); 0] = [];
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &s);
        let mid = |f: &Fauna, fl: usize| {
            let b: Vec<&Bird> = f.birds.iter().filter(|b| b.flock == fl).collect();
            let k = b.len().max(1) as f32;
            (b.iter().map(|b| b.x).sum::<f32>() / k, b.iter().map(|b| b.y).sum::<f32>() / k)
        };
        // the lowest crown flock of four or more, and a spot 45 below it,
        // clear of the test map's grove
        let fl = (0..f.flocks.len())
            .filter(|&fl| f.flocks[fl].tree && f.birds.iter().filter(|b| b.flock == fl && b.sitting() && !b.ground).count() >= 4)
            .max_by(|&a, &b| mid(&f, a).1.total_cmp(&mid(&f, b).1))
            .expect("a crown flock");
        let at = (mid(&f, fl).0, mid(&f, fl).1 + 45.0);
        let look = |side: f32, at: Option<(f32, f32)>| Fauna::look(&SlimeGrid { counts: &slime_patch(400, 300, at, side), gw: 200, bin: 2.0 }, (400, 300, 1.0));
        f.see(look(24.0, Some(at)));
        run(&mut f, 1.0, 3.0, &s);
        assert_eq!(f.tally[10], 0, "a mob on a big body");
        f.see(look(6.0, Some(at)));
        assert_eq!(f.slime.pieces.len(), 1, "the piece is found");
        run(&mut f, 4.0, 4.0, &s);
        assert_eq!(f.tally[10], 1, "one mob");
        let mob = (0..f.flocks.len()).find(|&k| f.flocks[k].circle.is_some_and(|c| c.mob)).expect("a mob circling");
        let all = f.birds.iter().filter(|b| b.flock == mob).count();
        let round: Vec<f32> = f.birds.iter().filter(|b| b.flock == mob && b.state == Wing::Fly).map(|b| hyp(b.x - at.0, b.y - at.1)).collect();
        assert!(round.len() * 4 >= all * 3, "{} of {all} birds up", round.len());
        let near = round.iter().filter(|&&d| d < 25.0).count();
        assert!(near * 4 >= round.len() * 3, "{near} of {} flying birds round the piece", round.len());
        // a soldier walks up: the circle breaks, and no new mob while he
        // stands by it
        let sol = [(at.0 + 25.0, at.1, true)];
        run(&mut f, 8.0, 1.0, &sol);
        assert!(f.flocks[mob].circle.is_none(), "the mob kept circling by a soldier");
        run(&mut f, 9.0, 4.0, &sol);
        assert_eq!(f.tally[10], 1, "a new mob by a soldier");
    }

    /// Into the shell: a grazer the slime touches pulls in and stays
    /// still until a moment after it has gone; one with slime near in the
    /// open runs instead; a pocket of rock with the slime at its mouth
    /// leaves no way out.
    #[test]
    fn a_grazer_pulls_into_its_shell_when_the_slime_reaches_it() {
        let m = map(240, 160, None);
        let s: [(f32, f32, bool); 0] = [];
        let look = |side: f32, at: Option<(f32, f32)>| Fauna::look(&SlimeGrid { counts: &slime_patch(240, 160, at, side), gw: 120, bin: 2.0 }, (240, 160, 1.0));
        // slime 6 cells off in the open, on the side away from its herd:
        // it runs, it does not tuck
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &s);
        let g0 = (f.grazers[0].x, f.grazers[0].y);
        let mid = herd_mid(&f, f.grazers[0].herd);
        let (ox, oy) = (g0.0 - mid.0, g0.1 - mid.1);
        let on = hyp(ox, oy).max(1e-3);
        let (ux, uy) = if on > 1.0 { (ox / on, oy / on) } else { (1.0, 0.0) };
        f.see(look(4.0, Some((g0.0 + ux * 7.0, g0.1 + uy * 7.0))));
        run(&mut f, 1.0, 2.0, &s);
        assert!(f.grazers[0].tucked.is_none() && f.tally[11] == 0, "tucked with a way out");
        assert!(hyp(f.grazers[0].x - g0.0, f.grazers[0].y - g0.1) > 3.0, "did not run from slime 7 cells off");
        // the slime reaches it: in, and still
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &s);
        let g0 = (f.grazers[0].x, f.grazers[0].y);
        f.see(look(6.0, Some(g0)));
        run(&mut f, 1.0, 1.0, &s);
        let g = &f.grazers[0];
        assert!(g.tucked.is_some() && g.tuck > 0.9 && g.head < 0.1, "not in its shell: tuck {:.2} head {:.2}", g.tuck, g.head);
        assert!(f.tally[11] >= 1);
        let at = (g.x, g.y);
        run(&mut f, 2.0, 6.0, &s);
        assert!(hyp(f.grazers[0].x - at.0, f.grazers[0].y - at.1) < 0.05, "moved in its shell");
        assert!(f.grazers[0].tucked.is_some(), "came out under the slime");
        // the slime goes: out a moment later
        f.see(look(0.0, None));
        run(&mut f, 8.0, 1.0, &s);
        assert!(f.grazers[0].tucked.is_some(), "out at once");
        run(&mut f, 9.0, 4.0, &s);
        assert!(f.grazers[0].tucked.is_none() && f.grazers[0].tuck < 0.2, "still in its shell 4 s after the slime went");
        // a narrow pocket of rock, open to the east, with slime coming in
        let mut m2 = map(240, 160, None);
        for y in 66..96 {
            for x in 100..141 {
                let inner = (106..141).contains(&x) && (76..85).contains(&y);
                m2.rock[y * 240 + x] = !inner;
            }
        }
        let mut f = Fauna::new(&ground(&m2), &now(0.0, &[]));
        assert!(!f.cornered(110.0, 80.0), "no way out with no slime");
        f.see(look(8.0, Some((118.0, 80.0))));
        assert!(f.cornered(110.0, 80.0), "a way out past the slime");
        assert!(!f.cornered(60.0, 130.0), "no way out in the open");
    }

    /// Sentinels: a herd keeps one member on watch, head up while the
    /// rest graze; it sees a soldier first and the herd bolts a beat
    /// after it.
    #[test]
    fn a_sentinel_keeps_watch_and_bolts_first() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        for h in &mut f.herds {
            h.thirst_at = 1e9;
            h.cross_at = 1e9;
            h.follow_at = 1e9;
            h.back_at = 1e9;
        }
        run(&mut f, 0.0, 15.0, &[]);
        let hk = (0..f.herds.len()).find(|&k| f.grazers.iter().filter(|g| g.herd == k).count() >= 4).expect("a herd of 4");
        let s = f.herds[hk].sentinel.expect("a sentinel");
        let others: Vec<usize> = (0..f.grazers.len()).filter(|&i| f.grazers[i].herd == hk && i != s).collect();
        let down = others.iter().filter(|&&i| f.grazers[i].head < 0.5).count();
        assert!(f.grazers[s].head > 0.8, "the sentinel's head is down ({:.2})", f.grazers[s].head);
        assert!(down * 2 >= others.len(), "{down} of {} heads down", others.len());
        // a soldier walks in on the sentinel's side at 20 cells a second
        let mid = herd_mid(&f, hk);
        let (dx, dy) = (f.grazers[s].x - mid.0, f.grazers[s].y - mid.1);
        let dn = hyp(dx, dy).max(1e-3);
        let (ux, uy) = if dn > 0.5 { (dx / dn, dy / dn) } else { (1.0, 0.0) };
        let start = (f.grazers[s].x + ux * 80.0, f.grazers[s].y + uy * 80.0);
        let mut first: Vec<Option<f32>> = vec![None; f.grazers.len()];
        let (mut called, mut calls_birds) = (false, false);
        let mut t = 15.0f32;
        for _ in 0..(60 * 4) {
            t += 1.0 / 60.0;
            let k = ((t - 15.0) * 20.0).min(60.0);
            let sol = [(start.0 - ux * k, start.1 - uy * k, true)];
            f.step(&now(t, &sol));
            called |= f.herds[hk].call.is_some();
            calls_birds |= !f.bird_calls.is_empty();
            for (i, g) in f.grazers.iter().enumerate() {
                if g.alarmed && first[i].is_none() {
                    first[i] = Some(t);
                }
            }
        }
        let ts = first[s].expect("the sentinel never bolted");
        assert!(called && f.tally[12] >= 1, "no call");
        let after: Vec<f32> = others.iter().filter_map(|&i| first[i]).collect();
        assert!(after.len() == others.len(), "{} of {} bolted", after.len(), others.len());
        let lead = after.iter().fold(f32::INFINITY, |a, &b| a.min(b)) - ts;
        assert!(lead >= 0.1, "the herd bolted {lead:.2} s after its sentinel");
        assert!(calls_birds, "the call did not reach the birds");
    }

    /// The alarm between kinds: birds put up near a herd lift its heads
    /// without a bolt; a herd running along the bank puts the fish off; a
    /// sentinel's call puts up the birds sitting near it.
    #[test]
    fn the_alarm_passes_between_kinds() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        for h in &mut f.herds {
            h.thirst_at = 1e9;
            h.cross_at = 1e9;
            h.follow_at = 1e9;
            h.back_at = 1e9;
        }
        run(&mut f, 0.0, 1.0, &[]);
        // a herd moved 50 cells below a crown flock
        let b = f.birds.iter().position(|b| b.sitting() && !b.ground).expect("a crown bird");
        let (bx, by) = (f.birds[b].x, f.birds[b].y);
        let hk = f.grazers[0].herd;
        let mid = herd_mid(&f, hk);
        let (sx, sy) = (bx - mid.0, by + 50.0 - mid.1);
        for g in f.grazers.iter_mut().filter(|g| g.herd == hk) {
            g.x += sx;
            g.y += sy;
            g.wtx = g.x;
            g.wty = g.y;
        }
        // other herds out of reach
        let others = (0..f.herds.len()).filter(|&k| k != hk && herd_mid(&f, k).1 > 0.0 && hyp(herd_mid(&f, k).0 - bx, herd_mid(&f, k).1 - by) < HEADS_R).count();
        // a soldier by the roost, on the far side from the herd
        let sol = [(bx, by - 12.0, true)];
        run(&mut f, 1.0, 2.0, &sol);
        assert!(f.birds[b].flying(), "the roost did not go up");
        assert!(f.tally[13] as usize > others, "the herd was not called ({} calls)", f.tally[13]);
        let mem: Vec<&Grazer> = f.grazers.iter().filter(|g| g.herd == hk).collect();
        let up = mem.iter().filter(|g| g.head > 0.7 && g.watch.is_some()).count();
        assert!(up * 4 >= mem.len() * 3, "{up} of {} heads up to the birds", mem.len());
        assert!(mem.iter().all(|g| !g.alarmed), "the herd bolted at birds alone");
        // a grazer running on the bank by a shoal: the shoal darts
        let m = map(240, 160, Some((100, 112)));
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 4.0, &[]);
        let k = f.fish[0].shoal;
        let c = f.fish.iter().filter(|x| x.shoal == k).count() as f32;
        let (cx, cy) = f.fish.iter().filter(|x| x.shoal == k).fold((0.0, 0.0), |a, x| (a.0 + x.x / c, a.1 + x.y / c));
        let bank = if cy - 100.0 < 112.0 - cy { 97.0 } else { 115.0 };
        let g = &mut f.grazers[0];
        (g.x, g.y, g.vx, g.vy, g.alarmed, g.fear, g.go) = (cx, bank, 12.0, 0.0, true, 2.0, Some(0.0));
        run(&mut f, 4.0, 0.2, &[]);
        let darted = f.fish.iter().filter(|x| x.shoal == k && x.dart > 0.0).count();
        assert!(f.tally[14] >= 1 && darted as f32 >= c * 0.5, "{darted} of {c} darted ({} fish off a herd)", f.tally[14]);
        // a sentinel's call by a sitting bird puts it up, away
        let b = f.birds.iter().position(|b| b.sitting()).expect("a sitting bird");
        let (bx, by) = (f.birds[b].x, f.birds[b].y);
        let t0 = f.t;
        f.bird_calls.push((t0 + 0.1, bx - 8.0, by));
        run(&mut f, t0, 1.0, &[]);
        assert!(f.birds[b].flying() && f.birds[b].x > bx, "the bird did not go up away from the call");
        assert_eq!(f.tally[15], 1);
    }

    /// A fresh launch is heard far off: the two nearest roosts within
    /// `LAUNCH_HEAR` go up, away from it, with one clatter; a third stays.
    #[test]
    fn a_launch_is_heard_by_the_nearest_roosts_only() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let s: [(f32, f32, bool); 0] = [];
        run(&mut f, 0.0, 1.0, &s);
        // a launch 60 cells each way off the first roost
        let fl = f.birds.iter().find(|b| !b.ground && b.sitting()).map(|b| b.flock).expect("a roost");
        let r = f.birds.iter().find(|b| b.flock == fl).unwrap().roost.unwrap();
        let off = |v: f32, most: f32| if v > 70.0 { v - 60.0 } else { (v + 60.0).min(most) };
        let at = (off(r.x, 396.0), off(r.y, 296.0));
        let near = |f: &Fauna, fl: usize| f.birds.iter().filter(|b| b.flock == fl).map(|b| hyp(b.x - at.0, b.y - at.1)).fold(f32::INFINITY, f32::min);
        let mut flocks: Vec<usize> = f.birds.iter().filter(|b| b.sitting()).map(|b| b.flock).collect();
        flocks.sort_unstable();
        flocks.dedup();
        flocks.sort_by(|&a, &b| near(&f, a).total_cmp(&near(&f, b)));
        assert!(near(&f, flocks[0]) > STIR_R, "a roost within the stir's reach");
        assert!(flocks.len() >= 3 && near(&f, flocks[1]) < LAUNCH_HEAR, "two roosts within hearing");
        let was: Vec<(f32, f32)> = f.birds.iter().map(|b| (b.x, b.y)).collect();
        f.see_front(FrontLook { launch: vec![at], top: Vec::new(), sq: (0, 0) });
        run(&mut f, 1.0, 1.5, &s);
        for &fl in &flocks[..2] {
            let all = f.birds.iter().filter(|b| b.flock == fl).count();
            let up = f.birds.iter().filter(|b| b.flock == fl && !b.sitting()).count();
            assert!(up * 10 >= all * 8, "flock {fl}: {up} of {all} went up");
            let off = f.birds.iter().enumerate().filter(|(_, b)| b.flock == fl && !b.sitting()).filter(|(i, b)| hyp(b.x - at.0, b.y - at.1) > hyp(was[*i].0 - at.0, was[*i].1 - at.1)).count();
            assert!(off * 10 >= up * 8, "flock {fl}: {off} of {up} flew away from the launch");
        }
        assert_eq!(f.birds.iter().filter(|b| b.flock == flocks[2] && !b.sitting()).count(), 0, "a third roost went up");
        assert_eq!(f.tally[0], 1, "one clatter heard");
        // a second launch while the first is fresh is not heard again
        let still: Vec<usize> = flocks[2..].to_vec();
        f.see_front(FrontLook { launch: vec![at], top: Vec::new(), sq: (0, 0) });
        run(&mut f, 2.5, 0.5, &s);
        assert!(still.iter().all(|&fl| f.birds.iter().filter(|b| b.flock == fl && !b.sitting()).count() == 0), "a fresh launch's echo flushed more");
    }

    #[test]
    fn a_herd_wades_a_narrow_ford_one_at_a_time_and_none_stand_in_other_water() {
        // a stream five cells wide, slow (level 2), across the map
        let mut m = map(240, 160, Some((100, 105)));
        for v in m.flow.iter_mut().filter(|v| **v != 0) {
            *v = 2 << 5;
        }
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        assert!(!f.land.fords.is_empty(), "no ford found on a narrow stream");
        // a wide river has none
        let wide = map(240, 160, Some((96, 112)));
        assert!(Fauna::new(&ground(&wide), &now(0.0, &[])).land.fords.is_empty(), "a ford on a wide river");
        for h in &mut f.herds {
            h.cross_at = 0.0;
            h.thirst_at = 1e9;
        }
        let mut t = 0.0f32;
        let (mut most_in, mut wet_seen) = (0usize, 0.0f32);
        for _ in 0..60 * 240 {
            t += 1.0 / 60.0;
            f.step(&now(t, &[]));
            for g in &f.grazers {
                if f.land.wet(g.x, g.y) {
                    assert!(g.wade == WADE_IN && f.land.ford[f.land.idx(g.x, g.y)], "a grazer in the water off a ford");
                    wet_seen = wet_seen.max(g.wet);
                }
            }
            // one at a time: the herd strung out, never bunched in the water
            let mut ins: Vec<&Grazer> = f.grazers.iter().filter(|g| g.wade == WADE_IN && f.land.wet(g.x, g.y)).collect();
            most_in = most_in.max(ins.len());
            ins.sort_by(|a, b| a.x.total_cmp(&b.x));
            for p in ins.windows(2) {
                assert!(hyp(p[0].x - p[1].x, p[0].y - p[1].y) > 2.0, "two wading grazers on top of each other");
            }
        }
        assert!(f.tally[6] >= 1, "no herd crossed in four minutes (fords {})", f.land.fords.len());
        assert!(wet_seen > 0.5, "a wading grazer was never down in the water ({wet_seen})");
        assert!(most_in >= 1);
    }

    #[test]
    fn a_herd_trails_a_moving_squad_and_keeps_its_distance() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        for h in &mut f.herds {
            h.follow_at = 3.0; // once the squad's track has two points
            h.thirst_at = 1e9;
            h.cross_at = 1e9;
        }
        let mem = |f: &Fauna| -> (f32, f32) {
            let g: Vec<&Grazer> = f.grazers.iter().filter(|g| g.herd == 0).collect();
            let k = g.len() as f32;
            (g.iter().map(|g| g.x).sum::<f32>() / k, g.iter().map(|g| g.y).sum::<f32>() / k)
        };
        let (mx, my) = mem(&f);
        // the squad walks away from herd 0 at 4 cells a second, from 80
        // cells off
        let way = if mx < 200.0 { 1.0 } else { -1.0 };
        let squad = |t: f32| -> Vec<(f32, f32, bool)> { (0..4).map(|k| (mx + way * (80.0 + 4.0 * t), my + k as f32 * 3.0 - 4.5, true)).collect() };
        let (mut t, mut followed, mut closest) = (0.0f32, false, 1e9f32);
        while t < 40.0 {
            t += 1.0 / 60.0;
            let s = squad(t);
            f.step(&now(t, &s));
            if f.herds[0].follow.is_some() {
                followed = true;
                for g in f.grazers.iter().filter(|g| g.herd == 0) {
                    for q in &s {
                        closest = closest.min(hyp(q.0 - g.x, q.1 - g.y));
                    }
                }
            }
        }
        assert!(followed && f.tally[7] >= 1, "herd 0 never trailed the squad");
        let (nx, _) = mem(&f);
        assert!((nx - mx) * way > 10.0, "herd 0 moved {:.1} cells after the squad", (nx - mx) * way);
        assert!(closest >= 45.0, "a trailing grazer came within {closest:.1} cells of a soldier");
    }

    #[test]
    fn holding_fish_face_upstream() {
        let m = map(240, 160, Some((100, 112)));
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 12.0, &[]);
        let (mut up, mut n) = (0, 0);
        for fish in f.fish.iter().filter(|x| x.dart <= 0.0 && x.drop <= 0.0) {
            n += 1;
            // the current runs east, so upstream is west
            if fish.h.cos() < -0.5 {
                up += 1;
            }
        }
        assert!(n >= 3 && up * 10 >= n * 8, "{up} of {n} face upstream");
        assert!(f.fish.iter().all(|x| f.land.wet(x.x, x.y)), "a fish left the water");
    }

    #[test]
    fn grazers_run_from_soldiers_and_stay_on_dry_ground() {
        let m = map(240, 160, Some((100, 112)));
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 2.0, &[]);
        let g0 = f.grazers[0].clone();
        let herd: Vec<(f32, f32)> = f.grazers.iter().filter(|g| g.herd == g0.herd).map(|g| (g.x, g.y)).collect();
        let k = herd.len() as f32;
        let mid = (herd.iter().map(|p| p.0).sum::<f32>() / k, herd.iter().map(|p| p.1).sum::<f32>() / k);
        let s = [(mid.0 + 20.0, mid.1, true)];
        let d0: f32 = herd.iter().map(|p| hyp(p.0 - s[0].0, p.1 - s[0].1)).sum::<f32>() / k;
        run(&mut f, 2.0, 2.0, &s);
        let now_herd: Vec<&Grazer> = f.grazers.iter().filter(|g| g.herd == g0.herd).collect();
        let d1: f32 = now_herd.iter().map(|g| hyp(g.x - s[0].0, g.y - s[0].1)).sum::<f32>() / k;
        assert!(d1 > d0 + 10.0, "the herd went from {d0:.1} to {d1:.1} cells off");
        assert!(now_herd.iter().any(|g| g.alarmed), "nobody ran");
        assert!(f.grazers.iter().all(|g| !f.land.wet(g.x, g.y)), "a grazer is in the river");
    }

    #[test]
    fn a_volley_flushes_a_roost_and_the_birds_fly_clear_of_the_soldiers() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &[]);
        let fl = f.birds.iter().find(|b| !b.ground).map(|b| b.flock).expect("a roost");
        let roost = f.birds.iter().find(|b| b.flock == fl).unwrap().roost.unwrap();
        // a squad 30 cells off firing away from the roost
        let q = (roost.x + 30.0, roost.y);
        let soldiers = [(q.0, q.1, true)];
        let shots = [((q.0, q.1), (q.0 + 40.0, q.1), true, 0u32)];
        let mut t = 1.0;
        f.step(&Now { t: t + 1.0 / 60.0, soldiers: &soldiers, stepped: true, shots: &shots, bullets: &[], bare: None, slime: None, wall: None, front: None, turrets: &[], charge: &[] });
        t += 1.0 / 60.0;
        let mut closest = 1e9f32;
        for _ in 0..120 {
            t += 1.0 / 60.0;
            f.step(&now(t, &soldiers));
            for b in f.birds.iter().filter(|b| b.flock == fl && b.flying()) {
                closest = closest.min(hyp(b.x - q.0, b.y - q.1));
            }
        }
        let up = f.birds.iter().filter(|b| b.flock == fl && b.state != Wing::Perch && b.state != Wing::Hop).count();
        let all = f.birds.iter().filter(|b| b.flock == fl).count();
        assert!(up * 10 >= all * 8, "{up} of {all} took off");
        assert!(closest > 12.0, "a bird flew within {closest:.1} cells of the soldier");
    }

    #[test]
    fn birds_come_back_after_leaving_the_map() {
        let m = map(240, 160, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        for b in f.birds.iter_mut() {
            b.state = Wing::Gone;
        }
        run(&mut f, 0.0, 100.0, &[]);
        assert!(f.birds.iter().any(|b| b.state != Wing::Gone), "no flock came back");
    }

    /// A ground flock put up by the squad comes down to feed on open
    /// grass again once the squad has gone, and one sat in a crown drops
    /// back to the grass once calm (the review, 12-08: it stayed in the
    /// crowns, or off the map, for good).
    #[test]
    fn a_flushed_ground_flock_comes_back_down_to_the_grass() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let fl = f.birds.iter().find(|b| b.ground).map(|b| b.flock).expect("a ground flock");
        let mem: Vec<usize> = (0..f.birds.len()).filter(|&i| f.birds[i].flock == fl).collect();
        let down = |f: &Fauna| mem.iter().filter(|&&i| f.birds[i].sitting() && f.birds[i].ground).count();
        let (x, y) = (f.birds[mem[0]].x, f.birds[mem[0]].y);
        run(&mut f, 0.0, 4.0, &[(x, y, true)]);
        assert_eq!(down(&f), 0, "the squad put it up");
        run(&mut f, 4.0, 120.0, &[]);
        assert!(down(&f) * 2 >= mem.len(), "{} of {} back on the ground", down(&f), mem.len());
        // sat in a crown (where a flush over a grove leaves it)
        let k = f.roost_trees[0];
        let tr = f.crowns.trees[k];
        for (j, &i) in mem.iter().enumerate() {
            let b = &mut f.birds[i];
            b.x = tr.x + 0.3 * j as f32;
            b.y = tr.y;
            b.state = Wing::Perch;
            b.ground = false;
            b.fear = 0.0;
            b.roost = Some(Roost { x: tr.x, y: tr.y, r: tr.r, tree: Some(k) });
        }
        f.flocks[fl].calm_t = f32::INFINITY;
        run(&mut f, 124.0, 80.0, &[]);
        assert!(down(&f) * 2 >= mem.len(), "{} of {} down from the crown", down(&f), mem.len());
    }

    // ------------------------------------------------ tier A (2026-12-11)
    fn herd_mid(f: &Fauna, herd: usize) -> (f32, f32) {
        let mem: Vec<&Grazer> = f.grazers.iter().filter(|g| g.herd == herd).collect();
        let k = mem.len() as f32;
        (mem.iter().map(|g| g.x).sum::<f32>() / k, mem.iter().map(|g| g.y).sum::<f32>() / k)
    }

    /// The front's launch flushes a roost within reach, not one far off,
    /// and passes by a roost nearer the squad than the launch is (the
    /// review: driven away from the front, those ran into the squad).
    #[test]
    fn a_launch_flushes_a_near_roost_and_not_one_nearer_the_squad() {
        let m = map(400, 300, None);
        let base = Fauna::new(&ground(&m), &now(0.0, &[]));
        let fl = base.birds.iter().find(|b| !b.ground).map(|b| b.flock).expect("a roost");
        let roost = base.birds.iter().find(|b| b.flock == fl).unwrap().roost.unwrap();
        let far = base.birds.iter().filter(|b| !b.ground && b.flock != fl).find(|b| b.roost.is_some_and(|r| hyp(r.x - roost.x, r.y - roost.y) > 100.0)).map(|b| b.flock);
        let up = |f: &Fauna, fl: usize| {
            let all = f.birds.iter().filter(|b| b.flock == fl).count();
            let up = f.birds.iter().filter(|b| b.flock == fl && !b.sitting()).count();
            (up, all)
        };
        // the squad well off beyond the launch
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let s = [(roost.x + 80.0, roost.y, true)];
        f.launch = vec![(roost.x + 12.0, roost.y)];
        f.launch_t = 0.0;
        run(&mut f, 0.0, 2.0, &s);
        let (n, all) = up(&f, fl);
        assert!(n * 10 >= all * 8, "{n} of {all} went up");
        assert!(f.flushes.len() == 1, "one clatter heard, not {}", f.flushes.len());
        if let Some(far) = far {
            assert_eq!(up(&f, far).0, 0, "a roost 100 cells off went up");
        }
        // the squad on this side of the roost: the launch passes it by
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let s = [(roost.x - 22.0, roost.y, true)];
        f.launch = vec![(roost.x + 12.0, roost.y)];
        f.launch_t = 0.0;
        run(&mut f, 0.0, 2.0, &s);
        assert_eq!(up(&f, fl).0, 0, "a roost nearer the squad than the launch went up");
    }

    /// A knot of holders puts a herd to flight, away from it.
    #[test]
    fn holders_put_a_herd_to_flight() {
        let m = map(240, 160, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &[]);
        let herd = f.grazers[0].herd;
        let mid = herd_mid(&f, herd);
        let knot = (mid.0 + 10.0, mid.1);
        f.holds = vec![(knot.0, knot.1, 60.0)];
        run(&mut f, 1.0, 3.0, &[]);
        let mid1 = herd_mid(&f, herd);
        assert!(hyp(mid1.0 - knot.0, mid1.1 - knot.1) > hyp(mid.0 - knot.0, mid.1 - knot.1) + 10.0, "the herd stayed by the holders");
    }

    /// A muster ripening fast turns heads toward it, and the herd stands:
    /// no bolt.
    #[test]
    fn a_ripening_muster_turns_heads_without_a_bolt() {
        let m = map(240, 160, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &[]);
        let herd = f.grazers[0].herd;
        let mid = herd_mid(&f, herd);
        let at = (mid.0 + 35.0, mid.1);
        f.ripe = vec![(at.0, at.1, 100.0)];
        run(&mut f, 1.0, 3.0, &[]);
        let mem: Vec<&Grazer> = f.grazers.iter().filter(|g| g.herd == herd).collect();
        assert!(mem.iter().all(|g| !g.alarmed), "a grazer bolted");
        let facing = mem.iter().filter(|g| g.head > 0.8 && wrap((at.1 - g.y).atan2(at.0 - g.x) - g.h).abs() < 0.6).count();
        assert!(facing * 10 >= mem.len() * 7, "{facing} of {} face it, heads up", mem.len());
        let mid1 = herd_mid(&f, herd);
        assert!(hyp(mid1.0 - mid.0, mid1.1 - mid.1) < 4.0, "the herd walked off");
    }

    /// Burning ground near a herd puts it to flight, away from the fire.
    #[test]
    fn a_fire_puts_a_herd_to_flight() {
        let m = map(240, 160, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 1.0, &[]);
        let herd = f.grazers[0].herd;
        let mid = herd_mid(&f, herd);
        let fire: Vec<(f32, f32)> = (0..8).map(|k| (mid.0 + 9.0, mid.1 - 10.5 + 3.0 * k as f32)).collect();
        f.heat.set(fire.into_iter());
        run(&mut f, 1.0, 2.0, &[]);
        let mid1 = herd_mid(&f, herd);
        assert!(mid1.0 < mid.0 - 8.0, "the herd went from x {:.1} to {:.1}", mid.0, mid1.0);
    }

    /// Up a slope a grazer runs slower than down it.
    #[test]
    fn grazers_run_slower_uphill() {
        let m = map(240, 160, None);
        let dist = |rising_east: bool| {
            let elev: Vec<u16> = (0..m.w * m.h).map(|i| {
                let x = (i % m.w) as f32 / m.w as f32;
                ((if rising_east { x } else { 1.0 - x }) * 40000.0) as u16
            }).collect();
            let mut g = ground(&m);
            g.elev = &elev;
            let mut f = Fauna::new(&g, &now(0.0, &[]));
            run(&mut f, 0.0, 1.0, &[]);
            let herd = f.grazers[0].herd;
            let mid = herd_mid(&f, herd);
            // a soldier to the west: the herd runs east (for 1.5 s: each
            // first wheels round to face away, 12-12, the same uphill or
            // down, which in 0.5 s left too little run to tell apart)
            run(&mut f, 1.0, 2.5, &[(mid.0 - 24.0, mid.1, true)]);
            let mid1 = herd_mid(&f, herd);
            mid1.0 - mid.0
        };
        let (up, down) = (dist(true), dist(false));
        assert!(up > 2.0 && up < down * 0.85, "uphill {up:.1} cells, downhill {down:.1}");
    }

    /// A thirsty herd walks down to the river, drinks at its edge, and
    /// goes back to grazing for minutes; none stands in the water.
    #[test]
    fn a_thirsty_herd_drinks_and_goes_back_to_grazing() {
        let m = map(240, 160, Some((100, 112)));
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        let herd = f.grazers[0].herd;
        // put the herd 25 cells above the bank
        let mid = herd_mid(&f, herd);
        for g in f.grazers.iter_mut().filter(|g| g.herd == herd) {
            g.y += 72.0 - mid.1;
            g.x += 120.0 - mid.0;
        }
        for h in f.herds.iter_mut() {
            h.thirst_at = f32::INFINITY;
        }
        f.herds[herd].thirst_at = 1.0;
        let mut drank = false;
        let mut t = 0.0;
        while t < 90.0 {
            run(&mut f, t, 1.0, &[]);
            t += 1.0;
            drank |= f.grazers.iter().any(|g| g.herd == herd && g.drinking);
            assert!(f.grazers.iter().all(|g| !f.land.wet(g.x, g.y)), "a grazer in the river at {t}");
        }
        assert!(drank, "nobody drank");
        assert!(f.herds[herd].drink.is_none() && f.herds[herd].thirst_at > t + 60.0, "still at the water");
    }

    /// Slime under a roost's crown puts it up, and the flock circles the
    /// crown before it leaves; a soldier coming near breaks the circle.
    #[test]
    fn a_roost_put_up_by_hidden_slime_circles_its_crown() {
        let m = map(400, 300, None);
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        run(&mut f, 0.0, 0.5, &[]);
        let fl = f.birds.iter().find(|b| !b.ground && b.roost.and_then(|r| r.tree).is_some()).map(|b| b.flock).expect("a roost");
        let k = f.birds.iter().find(|b| b.flock == fl).unwrap().roost.unwrap().tree.unwrap();
        let tr = f.crowns.trees[k];
        let mut counts = vec![0u32; m.w * m.h];
        for y in 0..m.h {
            for x in 0..m.w {
                if hyp(x as f32 + 0.5 - tr.x, y as f32 + 0.5 - tr.y) < tr.r * 0.9 {
                    counts[y * m.w + x] = 1;
                }
            }
        }
        let far = [(tr.x + 160.0, tr.y + 120.0, true)];
        let mut n = now(0.6, &far);
        n.slime = Some(SlimeGrid { counts: &counts, gw: m.w, bin: 1.0 });
        f.step(&n);
        run(&mut f, 0.6, 3.0, &far);
        let c = f.flocks[fl].circle.expect("the flock circles");
        let flying: Vec<&Bird> = f.birds.iter().filter(|b| b.flock == fl && b.state == Wing::Fly).collect();
        assert!(!flying.is_empty(), "nobody flying");
        assert!(flying.iter().all(|b| hyp(b.x - c.x, b.y - c.y) < c.r + 15.0), "a bird left the circle");
        // a soldier walks up: the circle breaks
        let b0 = flying[0];
        let near = [(b0.x + 20.0, b0.y, true)];
        run(&mut f, 3.6, 0.5, &near);
        assert!(f.flocks[fl].circle.is_none(), "still circling by a soldier");
    }

    /// Now and then a few birds of a calm roost sit on a quiet stretch of
    /// the squad's wall, on the wall itself; a shot sends them off it.
    #[test]
    fn birds_sit_on_a_quiet_wall_and_leave_it_at_a_shot() {
        let mut m = map(400, 300, None);
        for x in 40..170 {
            m.wall[125 * m.w + x] = true;
            m.wall[126 * m.w + x] = true;
        }
        let mut f = Fauna::new(&ground(&m), &now(0.0, &[]));
        assert!(!f.wall_cells.is_empty());
        let mut t = 0.0;
        let mut seen = false;
        while t < 400.0 && !seen {
            run(&mut f, t, 1.0, &[]);
            t += 1.0;
            seen = f.birds.iter().any(|b| b.on_wall.is_some() && b.state == Wing::Perch);
        }
        assert!(seen, "no bird sat on the wall in 400 s");
        for b in f.birds.iter().filter(|b| b.on_wall.is_some() && b.sitting()) {
            let i = f.land.idx(b.x, b.y);
            assert!(f.land.rock[i] && !f.land.stone[i], "a wall bird off the wall at {:.1},{:.1}", b.x, b.y);
        }
        let b = f.birds.iter().find(|b| b.on_wall.is_some() && b.sitting()).unwrap();
        let q = (b.x + 30.0, b.y);
        let s = [(q.0, q.1, true)];
        let shots = [((q.0, q.1), (q.0 + 40.0, q.1), true, 0u32)];
        f.step(&Now { t: t + 1.0 / 60.0, soldiers: &s, stepped: true, shots: &shots, bullets: &[], bare: None, slime: None, wall: None, front: None, turrets: &[], charge: &[] });
        run(&mut f, t + 1.0 / 60.0, 1.0, &s);
        assert!(!f.birds.iter().any(|b| b.on_wall.is_some() && b.sitting()), "a bird stayed on the wall at a shot");
    }
}
