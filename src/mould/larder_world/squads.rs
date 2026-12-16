//! **Squads** (owner, 2026-11-14 04:08Z: "the unit control should be squad
//! based from the ground up. All soldiers in a squad stick together at
//! least as well as they can ... when you are controlling a specific squad
//! your mouse is the aim for the guns and they all fire in unison at the
//! mouse. maybe whoever you are actively controlling is stronger"). The
//! owner's answers to the feel questions (04:18Z): steer with WASD *and*
//! send with a right click; hold the left button to fire one volley at the
//! cursor; squads you are not controlling keep their last order and fire on
//! their own; 1-9 or the wheel switch, X splits, a box pulls soldiers out, G
//! merges; the controlled squad fires faster and hits harder; a tight blob
//! facing the cursor by default, other formations to choose; bought
//! soldiers join the controlled squad. (After the owner's playtest, 08:01Z,
//! split and merge moved to Y and J and switching to Ctrl + wheel, so the
//! command card's G and X and the wheel's zoom work: `squadmode`, bug
//! sweep 2026-11-14.)
//!
//! **Game state, not window state.** Every soldier belongs to one squad
//! (`Soldier::squad`) and every squad command is a `Cmd`, so a replay gives
//! the same game and the player AI and missions, which order soldiers one
//! by one (`Cmd::Order`), still work: a squad only takes over its members'
//! orders while it is steered or sent somewhere as a squad.
//!
//! **How a squad sticks together.** A steered or sent squad has an
//! *anchor* (`Squad::anchor`) and each member walks to its place in the
//! formation round it (`Game::place`). The anchor goes at `PACE` of a
//! soldier's speed times the wade of its slowest member, so members have
//! speed in hand to catch up their places, and it waits whenever it gets
//! more than `LEAD` ahead of the squad's middle: the squad goes at the pace
//! of its slowest soldiers. One left far behind (`STRAY`) stops counting,
//! so a soldier trapped in the slime does not pin the rest; it keeps
//! walking after them. (First version: the anchor was always the lead
//! ahead of the middle; every member then ran at full speed, so the ones
//! that started behind never caught up and an 8-soldier blob moved 10-12
//! cells wide instead of 5.)
//!
//! **The volley.** A squad given a fire point (`Cmd::Fire`) fires every
//! live member at it on the same tick, each from where it stands, and fires
//! nothing else meanwhile. The point is where the player aims, so it does
//! not need slime under it (`Rules::aim_min`) or a clear line: the bullets
//! stop at the first wall or slime as every shot does.
//!
//! **The controlled squad** (`Game::active`) fires `LeadRules::rate` times
//! as often, with a strike `LeadRules::strike` times wider. Both show in
//! the simulation itself: more bullets and bigger holes. Not volleying, it
//! fires by the fire mode the player gave it like any squad
//! (`Game::stance_of`; until 2026-11-18 it was held to defend, as its guns
//! were the player's to aim, and the owner found it barely shooting when he
//! let go of the button among loose walkers).

use super::*;

/// Most squads at once (ids are reused once a squad is empty).
pub const SQUADS_MAX: usize = 16;
/// Dish cells ahead of its anchor a steered squad heads for
/// (`Game::steer_point`).
pub const STEER_AHEAD: f32 = 40.0;
/// Dish cells of open ground a steered squad pressed against rock needs
/// along a way to slide down it (`Game::steer_slide`).
pub const SLIDE_MIN: f32 = 3.0;
/// How far ahead of its middle a steered or sent squad's anchor goes, dish
/// cells.
pub const LEAD: f32 = 4.0;
/// A member further than this from its squad's middle, dish cells, stops
/// counting toward the middle.
pub const STRAY: f32 = 14.0;
/// Room between soldiers in a formation with elbow room off, dish cells;
/// with it on, the sunflower's ring (`Game::gap`).
pub const GAP: f32 = 1.6;
/// The least walkers in reach that stand a squad on attack-move to fight
/// (`Game::fight_turn`), whatever its size.
pub const FIGHT_LEAST: f32 = 3.0;

/// A moving squad's anchor goes at this share of a soldier's speed.
pub const PACE: f32 = 0.75;
/// Members walking slower than this share of full speed on average have
/// all but stopped (`steer`): the anchor no longer waits for them.
pub const STOOD: f32 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Formation {
    /// A sunflower round the anchor (the default).
    #[default]
    Blob,
    /// A circle round the anchor, its middle empty, for holding ground
    /// round a crystal, a pump or a turret with slime on every side.
    Ring,
    /// Ranks across the way it was sent (`Squad::form_face`), at most
    /// `LINE_MOST` abreast: every gun forward.
    Line,
    /// Two abreast along the way it was sent: narrow, for lanes and doors.
    Column,
    /// Ranks bent round a point, its focus (owner 2026-12-12 05:43Z: "we
    /// need to develop an arc formation"; his card "Draw it", 06:12Z): a
    /// cup when the focus is ahead, so every gun in a rank stands as far
    /// from it as the next and all of them reach it at once; a guard when
    /// it is behind, a slice of a ring facing out round what it holds. A
    /// move dragged along the front rank and bowed draws one
    /// (`Squad::arc_bend`); picked, it is a cup round a point
    /// `ARC_REACH` of its gun's reach ahead (`Game::lay`).
    Arc,
}

/// How a shape lays out beyond its count (`Formation::offset_facing_per`):
/// how many stand abreast in a line's or an arc's front rank, and how far
/// an arc's front rank stands from its focus, in gaps: more than 0 a cup
/// (the focus ahead), less a guard (the focus behind). Other shapes read
/// neither.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lay {
    pub per: usize,
    pub bend: f32,
}

impl From<usize> for Lay {
    /// `per` abreast; an arc a cup at `ARC_BEND`.
    fn from(per: usize) -> Lay {
        Lay { per, bend: ARC_BEND }
    }
}

/// A picked cup's focus stands this share of its squad's reach ahead of
/// its front rank (`Game::lay`), so every gun in a cup of up to about 50
/// reaches it (the design doc's geometry, 2026-12-12: 40 soldiers and a
/// point 19 cells out, a blob had 30% of its guns in reach, a line 50%,
/// the cup all).
pub const ARC_REACH: f32 = 0.8;
/// A cup's bend at `ARC_REACH` of the rifle's 24 cells at the tightest
/// gap (2.52 cells), in gaps: the bend of a shape with no squad to ask.
pub const ARC_BEND: f32 = 7.6;
/// How far past a straight front rank's dragged end, in gaps, rock or a
/// wall snaps the end to it (`Game::snap_front`): one and a half, so a
/// drag that ends a soldier or so short of the rock reaches it, and one
/// that ends in the open stays put.
pub const FRONT_SNAP: f32 = 1.5;

/// The furthest an arc's front rank wraps round its focus, radians (three
/// quarters of a circle); a picked arc with more stands in ranks.
pub const ARC_WRAP: f32 = 0.75 * std::f32::consts::TAU;
/// A picked arc stands in at most this many ranks; more soldiers bend it
/// wider instead (`arc_lay`): 200 round a focus 14 gaps (35 cells) out,
/// 400 round one 28 gaps (71 cells) out, a crescent about 150 cells
/// across.
pub const ARC_RANKS: usize = 3;
/// A guard's inmost rank stands at least this many gaps from its focus;
/// a guard too tight to hold its squad so bends wider (`arc_fit`).
const ARC_INNER: f32 = 1.0;
/// A bowed drag is an arc once its bow is this share of its length or
/// more, and at least `BOW_LEAST` gaps; flatter, it is a line (`bow_bend`):
/// a hand dragging straight wanders a little.
pub const BOW_SHARE: f32 = 0.08;
pub const BOW_LEAST: f32 = 1.0;
/// The widest bend a drag sets, gaps (a bow a hair off straight is a
/// circle thousands of cells round).
pub const ARC_BEND_MOST: f32 = 400.0;

/// How many stand in rank `k` of an arc whose front rank holds `per` on a
/// bend of `b` gaps, and that rank's radius round the focus: a cup's ranks
/// behind stand further out, a guard's further in. Every second rank holds
/// one fewer, so it stands in the gaps of the rank ahead (for line of
/// fire, the Squad lane's next formation rule). A guard's inner ranks hold
/// no more than fit the front rank's angle. None past a guard's inmost.
fn arc_rank(k: usize, per: usize, b: f32, guard: bool) -> Option<(usize, f32)> {
    let per = per.max(1);
    let rho = if guard { b - k as f32 } else { b + k as f32 };
    if guard && k > 0 && rho < ARC_INNER {
        return None;
    }
    let mut cap = if per > 1 && k % 2 == 1 { per - 1 } else { per };
    if guard {
        let span = (per - 1) as f32 / b;
        cap = cap.min((span * rho + 1e-3).floor() as usize + 1);
    }
    Some((cap.max(1), rho))
}

/// How many an arc `per` abreast on a bend of `b` gaps holds in its first
/// `ranks` ranks (a guard's, at most all it has).
fn arc_holds(per: usize, b: f32, guard: bool, ranks: usize) -> usize {
    (0..ranks).map_while(|k| arc_rank(k, per, b, guard)).map(|(c, _)| c).sum()
}

/// How many ranks an arc of `n` laid `lay` stands in.
pub fn arc_ranks(n: usize, lay: Lay) -> usize {
    let (n, per, guard, b) = (n.max(1), lay.per.clamp(1, n.max(1)), lay.bend < 0.0, lay.bend.abs().max(1.0));
    let (mut k, mut held) = (0, 0);
    while held < n {
        held += arc_rank(k, per, b, guard).map_or(per, |(c, _)| c);
        k += 1;
    }
    k.max(1)
}

/// An arc of `n` picked rather than drawn, round a focus `bend` gaps out
/// (`Game::lay`): the fewest ranks, up to `ARC_RANKS`, whose front rank
/// wraps no further than `ARC_WRAP`; past that the bend grows.
pub fn arc_lay(n: usize, bend: f32) -> Lay {
    let n = n.max(1);
    let guard = bend < 0.0;
    let mut b = bend.abs().max(1.0);
    loop {
        let most = ((ARC_WRAP * b).floor() as usize + 1).min(n);
        for ranks in 1..=ARC_RANKS {
            // A cup's ranks hold `per` and `per - 1` in turn; a guard's
            // inner ones may hold fewer, so it counts on from there.
            let mut per = (n + ranks / 2).div_ceil(ranks).max(1);
            while per <= most && arc_holds(per, b, guard, ranks) < n {
                per += 1;
            }
            if per <= most {
                return Lay { per, bend: b.copysign(bend) };
            }
        }
        b = (b * 1.05).max(b + 0.25);
    }
}

/// A drawn arc's bend for `n` soldiers `per` abreast (`Game::lay`): its
/// own, or, for a guard too tight to hold them in ranks no nearer its
/// focus than `ARC_INNER`, the least wider one that does.
pub fn arc_fit(n: usize, per: usize, bend: f32) -> f32 {
    if bend >= 0.0 {
        return bend.max(1.0);
    }
    let mut b = bend.abs().max(1.0);
    while arc_holds(per, b, true, n.max(1)) < n {
        b = (b * 1.05).max(b + 0.25);
    }
    -b
}

/// Place `r` of an arc of `n` laid `lay`, at a gap of 1 (local x along the
/// facing, y across it): its middle file centred on the anchor, as a
/// line's ranks are, and the focus `bend` gaps ahead of the front rank's
/// middle (a cup) or behind it (a guard). Each rank stands a gap apart
/// along its own curve, centred on the middle file.
fn arc_unit(r: usize, n: usize, lay: Lay) -> (f32, f32) {
    let n = n.max(1);
    let (per, guard, b) = (lay.per.clamp(1, n), lay.bend < 0.0, lay.bend.abs().max(1.0));
    let (mut k, mut start, mut mine) = (0, 0, (0, 0, per, b));
    while start < n {
        // Past a guard's inmost rank (`arc_fit` keeps a squad's clear of
        // it): the rest stand on its last radius.
        let (cap, rho) = arc_rank(k, per, b, guard).unwrap_or((per, ARC_INNER.min(b)));
        if r >= start && r < start + cap {
            mine = (k, start, cap, rho);
        }
        start += cap;
        k += 1;
    }
    let mid = (k.max(1) as f32 - 1.0) / 2.0;
    let (_, start, cap, rho) = mine;
    let in_row = cap.min(n - start.min(n)).max(1);
    let c = r.saturating_sub(start) as f32 - (in_row as f32 - 1.0) / 2.0;
    let a = (c / rho).clamp(-std::f32::consts::PI, std::f32::consts::PI);
    if guard {
        (rho * a.cos() - (b - mid), rho * a.sin())
    } else {
        (b + mid - rho * a.cos(), rho * a.sin())
    }
}

/// The bend of a front rank dragged from `a` to `b` through `bow` (fine
/// cells), facing `face` (to the right of the drag's way, as a line's
/// front-rank drag): the circle through the three, in gaps of `gap` fine
/// cells. More than 0 a cup (the rank bowed away from the way it faces,
/// its focus ahead), less a guard (bowed toward it); None a line, a bow
/// under `BOW_SHARE` of the drag's length or `BOW_LEAST` gaps. Also the
/// front rank's length along the curve, fine cells.
pub fn bow_bend(a: (f32, f32), b: (f32, f32), bow: (f32, f32), face: (f32, f32), gap: f32) -> Option<(f32, f32)> {
    let chord = (b.0 - a.0).hypot(b.1 - a.1);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    // The bow's height off the chord, toward the facing.
    let s = (bow.0 - mid.0) * face.0 + (bow.1 - mid.1) * face.1;
    if chord < 1e-3 || gap <= 0.0 || s.abs() < (BOW_SHARE * chord).max(BOW_LEAST * gap) {
        return None;
    }
    let h = s.abs();
    let rad = (chord * chord / 4.0 + h * h) / (2.0 * h);
    // Its angle: past a half circle once the bow is higher than the
    // radius.
    let half = (chord / 2.0 / rad).clamp(-1.0, 1.0).asin();
    let span = if h > rad { std::f32::consts::TAU - 2.0 * half } else { 2.0 * half };
    Some((-s.signum() * rad / gap, rad * span))
}

/// The most soldiers abreast in a line; more stand in ranks behind it.
pub const LINE_MOST: usize = 16;

/// `Squad::frontage`'s count when a drag along the front rank set it
/// (`Cmd::Frontage`): the dragged number abreast holds at any size and
/// through later sends, till the shape is picked again.
pub(super) const FRONT_DRAGGED: u16 = u16::MAX;

/// How many abreast a line of `n` forms (`Squad::frontage` holds it as
/// soldiers die): the fewest ranks of at most `LINE_MOST`, as even as
/// they go (17 stand 2 x 9, 16 stand 1 x 16).
pub fn line_per(n: usize) -> usize {
    n.div_ceil(n.div_ceil(LINE_MOST).max(1)).max(1)
}
/// The widest spread a drag can set (`Cmd::Spread`), against the tightest:
/// none (owner 2026-11-28 21:59Z: "The formation spread has a max that too
/// small. I would say no max at all"; 3.0 from 06:12Z till then). A drag
/// still ends at the edge of the screen, and the squeeze narrows it to the
/// ground on the way.
pub const SPREAD_MOST: f32 = f32::INFINITY;

/// How far apart a squad stands, against the blob's tightest: one step
/// a `Squad::spread`, 0 the tightest (the default), unless a drag set an
/// exact one (`Squad::spread_x`). The owner's review of
/// the formations (2026-11-23 03:33Z: "only blob and spread out blob and
/// maybe circle are useful ... I would like more control over the
/// spread/tightness") cut the six shapes of 2026-11-21 to two and made
/// the room a separate setting for either. The old `Spread` formation was
/// a blob at 1.9, step 3 here. Line, wedge and column went: a line and a
/// wedge turned with the cursor and reshuffled the squad, and the column's
/// one job, filing through doors, the funnel (`funnel`) already does for
/// any shape.
pub const SPREADS: [f32; 5] = [1.0, 1.3, 1.6, 1.9, 2.4];
/// A line or a column whose facing turned so its cosine against the
/// facing it was matched at falls under this (about 20 degrees) is matched
/// again (`rerank`).
const TURNED: f32 = 0.94;

/// `Rules::steer_face`: steering never turns the formation (owner
/// 2026-11-28 17:07Z, the rule till 2026-12-03).
pub const STEER_FACE_FIXED: u8 = 0;
/// `Rules::steer_face`, the default: a steered formation faces where its
/// guns face (`Squad::face`; the cursor, for the commanded squad).
pub const STEER_FACE_AIM: u8 = 1;
/// `Rules::steer_face`: a steered formation faces the way it is steered,
/// and is given back the facing it had once let go.
pub const STEER_FACE_WALK: u8 = 2;
/// How fast a steered formation wheels round to its new facing
/// (`Game::steer_face_turn`), degrees a game second.
const FACE_TURN: f32 = 240.0;
/// It starts to wheel only once its facing is further off than this
/// (the cosine, about 10 degrees), so a mouse moving a hair does not keep
/// it turning.
const FACE_DEAD: f32 = 0.985;
/// Turned further than this at once (the cosine, 120 degrees), it does not
/// wheel: it takes the new facing and its members are matched to it again
/// (`rerank`), so a line's back rank becomes its front instead of the
/// whole line swinging round.
const FACE_FLIP: f32 = -0.5;

/// Cells from its point within which a squad takes a drag's facing on the
/// way in (`squad_turn`): half its formation's width, so a line's ends
/// have about as far to swing as it has left to walk, but at least
/// `FORM_NEAR` and at most `FORM_FAR` (a line of 40 abreast is 100 cells
/// wide, and would have formed up most of a walk away).
const FORM_NEAR: f32 = 12.0;
const FORM_FAR: f32 = 30.0;
/// How fast a squeezed squad opens up again past narrow ground
/// (`Game::squeeze_turn`): its spread, against the tightest, a game
/// second (from the widest to the tightest in about 2.3 s).
pub const WIDEN: f32 = 0.6;
/// How fast a line or an arc cut to fewer abreast on narrow ground
/// (`Squad::pinch`) opens up again past it: soldiers abreast a game
/// second (a cup of 40 from 7 abreast back to 20 in about 3 s).
pub const PINCH_OPEN: f32 = 4.0;
/// The fewest abreast narrow ground cuts a line or an arc to
/// (`Game::pinch_turn`): about the square root of its count, a block as
/// wide as the blob it would be. Narrower ground than that files it, as
/// it does a blob (`funnel`).
pub fn pinch_least(n: usize) -> usize {
    ((n.max(1) as f32).sqrt().ceil() as usize).max(2)
}
/// A line's or an arc's lay cut to `per` abreast from its own (`own`,
/// `Game::lay`): an arc keeps its bend (a guard bends wider if its inner
/// ranks can't hold the rest, `arc_fit`). Other shapes keep their own.
fn pinch_lay(f: Formation, n: usize, own: Lay, per: usize) -> Lay {
    match f {
        Formation::Arc => Lay { per, bend: arc_fit(n, per, own.bend) },
        Formation::Line => Lay { per, bend: own.bend },
        _ => own,
    }
}
/// The spread step nearest exact spread `x` (`Cmd::Spread`).
pub fn nearest_step(x: f32) -> u8 {
    (0..SPREADS.len()).min_by(|&a, &b| (SPREADS[a] - x).abs().total_cmp(&(SPREADS[b] - x).abs())).unwrap_or(0) as u8
}
/// Each step's name, tightest first.
pub const SPREAD_NAMES: [&str; 5] = ["tight", "close", "open", "loose", "wide"];

/// The blob's places at a gap of 1 (owner 2026-11-29 05:02Z: "improve the
/// main blob formation, it should be more orderly", and 05:04Z: "the
/// tightest formations should be as tight as possible"): the points of a
/// hexagonal lattice, rows across the screen, nearest the middle first, so
/// the blob stands in even rows, every soldier a gap from each neighbour.
/// Before it the blob was M3's sunflower spiral (`slot`), a gap from its
/// nearest neighbour at the middle but each soldier holding about 3.6
/// times the ground a packed one does (pi x gap^2 against 0.87 x gap^2),
/// so a tight blob of 24 stood about 13 gaps across instead of 6, in no
/// rows. A squad larger than the table (about 4,000) keeps the spiral.
///
/// Lattice point (i, j) is i x (1, 0) + j x (1/2, sqrt 3 / 2); its squared
/// distance, i^2 + ij + j^2, is a whole number, so points sort into shells
/// exactly. Within a shell each next point is the one furthest round from
/// those before it (from straight up, clockwise on ties), so a shell part
/// filled is spread evenly round, and the places for n - 1 soldiers are
/// those for n bar the last: a soldier lost keeps everyone else where they
/// stand (`rank_squad` matches each to the place it stands on). Spread
/// evenly afresh for each count, as first built, every loss slid the whole
/// outer shell round (both reviewers, 11-29).
fn hex_table() -> &'static [(f32, f32)] {
    static TABLE: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        const R: i32 = 40;
        let tau = std::f32::consts::TAU;
        let mut v: Vec<(i32, f32, (f32, f32))> = Vec::new();
        for i in -R..=R {
            for j in -R..=R {
                let norm = i * i + i * j + j * j;
                // Every point within this norm lies inside the i, j box.
                if norm > 34 * 34 {
                    continue;
                }
                let (x, y) = (i as f32 + 0.5 * j as f32, j as f32 * 0.866_025_4);
                // Clockwise on the screen (y down) from straight up.
                let a = (x.atan2(-y)).rem_euclid(tau);
                v.push((norm, a, (x, y)));
            }
        }
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut out = Vec::with_capacity(v.len());
        let mut k = 0;
        while k < v.len() {
            let e = v[k..].iter().position(|p| p.0 != v[k].0).map_or(v.len(), |m| k + m);
            let shell = &v[k..e];
            let round = |a: f32, b: f32| {
                let d = (a - b).rem_euclid(tau);
                d.min(tau - d)
            };
            let mut taken = vec![false; shell.len()];
            let mut chosen: Vec<f32> = Vec::new();
            for _ in 0..shell.len() {
                let next = (0..shell.len())
                    .filter(|&i| !taken[i])
                    .map(|i| (i, chosen.iter().map(|&c| round(shell[i].1, c)).fold(f32::INFINITY, f32::min)))
                    .fold(None, |best: Option<(usize, f32)>, (i, d)| match best {
                        Some((_, bd)) if bd >= d - 1e-4 => best,
                        _ => Some((i, d)),
                    });
                let Some((i, _)) = next else { break };
                taken[i] = true;
                chosen.push(shell[i].1);
                out.push(shell[i].2);
            }
            k = e;
        }
        out
    })
}

pub fn hex_place(r: usize, n: usize) -> Option<(f32, f32)> {
    let pts = hex_table();
    (r < n && n <= pts.len()).then(|| pts[r])
}

/// `o` (local x along the facing, y across it) turned to face `face`.
fn turn(o: (f32, f32), face: (f32, f32)) -> (f32, f32) {
    (o.0 * face.0 - o.1 * face.1, o.0 * face.1 + o.1 * face.0)
}

/// Facing east, the default (`Squad::blob_face` in an old save).
fn east() -> (f32, f32) {
    (1.0, 0.0)
}

/// Point `i` of the blob's rows in order (`hex_place`), at a gap of 1.
pub fn hex_point(i: usize) -> Option<(f32, f32)> {
    hex_table().get(i).copied()
}

/// Each member at `at` matched to one of `places` (an index, or None for
/// a member left over), nearest pair first: every member and place by
/// their squared distance (`f32::total_cmp`), then member, then place,
/// each member and each place taken once (`rank_squad`).
///
/// Sorting all n x n pairs, as this did until 2026-12-02, was most of a
/// re-match past a few hundred (800 in one squad: 640,000 pairs, tens of
/// ms on the cloud's CPU, at every death). The same match from heaps: each
/// member's places by distance, and each member's nearest place not yet
/// seen taken, so the pair taken next is always the nearest pair left
/// (`nearest_first_is_the_sorted_match` holds it to the sort).
pub(super) fn nearest_first(at: &[(f32, f32)], places: &[(f32, f32)]) -> Vec<Option<usize>> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    // `f32::total_cmp`'s order as an integer's.
    let key = |d: f32| {
        let b = d.to_bits() as i32;
        b ^ ((((b >> 31) as u32) >> 1) as i32)
    };
    let mut rows: Vec<BinaryHeap<Reverse<(i32, usize)>>> = at
        .iter()
        .map(|s| BinaryHeap::from(places.iter().enumerate().map(|(r, p)| Reverse((key((s.0 - p.0).powi(2) + (s.1 - p.1).powi(2)), r))).collect::<Vec<_>>()))
        .collect();
    let mut best: BinaryHeap<Reverse<(i32, usize, usize)>> = BinaryHeap::with_capacity(at.len());
    for (i, row) in rows.iter_mut().enumerate() {
        if let Some(Reverse((d, r))) = row.pop() {
            best.push(Reverse((d, i, r)));
        }
    }
    let mut out = vec![None; at.len()];
    let mut taken = vec![false; places.len()];
    while let Some(Reverse((_, i, r))) = best.pop() {
        if taken[r] {
            // Its next place not yet taken.
            while let Some(Reverse((d, r))) = rows[i].pop() {
                if !taken[r] {
                    best.push(Reverse((d, i, r)));
                    break;
                }
            }
            continue;
        }
        taken[r] = true;
        out[i] = Some(r);
    }
    out
}

/// Passes of trading places that uncross members' walks (`rank_squad`),
/// at most: each pass is every pair once (200 soldiers, 19,900 pairs).
const UNCROSS: usize = 4;

impl Formation {
    /// The shapes (owner 2026-11-28 06:12Z: "go back to the old formation
    /// list that is just shapes", 07:09Z: "add column to the list"; line
    /// came back with it, as the thread recommended).
    pub const ALL: [Formation; 5] = [Formation::Blob, Formation::Ring, Formation::Line, Formation::Column, Formation::Arc];

    pub fn name(self) -> &'static str {
        match self {
            Formation::Blob => "blob",
            Formation::Ring => "ring",
            Formation::Line => "line",
            Formation::Column => "column",
            Formation::Arc => "arc",
        }
    }

    /// A formation by name, and the spread step a name of the 11-21 set
    /// stood for (old replays): spread is a loose blob, and the wedge,
    /// which is gone, plays as a blob.
    pub fn parse(s: &str) -> Option<(Formation, Option<u8>)> {
        if let Some(f) = Formation::ALL.into_iter().find(|f| f.name() == s) {
            return Some((f, None));
        }
        match s {
            "spread" => Some((Formation::Blob, Some(3))),
            "wedge" => Some((Formation::Blob, None)),
            _ => None,
        }
    }

    /// Whether the shape faces a way (`Squad::form_face`): a line and a
    /// column do, a blob and a ring look the same any way round.
    pub fn faces(self) -> bool {
        matches!(self, Formation::Line | Formation::Column | Formation::Arc)
    }

    /// Whether its places turn with a facing (`offset_facing_per`): a line
    /// and a column, and a blob, which a drag turns (owner 2026-11-30
    /// 17:03Z: "blob cannot rotate. You should be able to rotate"); its
    /// rows and its last, part-filled shell turn with it. A ring stays.
    pub fn turns(self) -> bool {
        self.faces() || self == Formation::Blob
    }

    /// Place `r` of `n` facing `face` (a unit vector, the way it was sent),
    /// dish cells, `gap` between neighbours. A blob and a ring are
    /// `offset`, whatever the facing. Before 2026-11-23 a line turned with
    /// the controlled squad's facing, which follows the cursor, and the
    /// squad reshuffled as the mouse moved; now it faces the way the squad
    /// was last sent, which only an order changes.
    pub fn offset_facing(self, r: usize, n: usize, gap: f32, face: (f32, f32)) -> (f32, f32) {
        self.offset_facing_per(r, n, self.own_lay(n), gap, face)
    }

    /// How `n` of this shape lay out with no squad to ask (`Game::lay`
    /// has a squad's): a line's count abreast, an arc a cup at
    /// `ARC_BEND`.
    pub fn own_lay(self, n: usize) -> Lay {
        if self == Formation::Arc { arc_lay(n, ARC_BEND) } else { line_per(n).into() }
    }

    /// `offset_facing` laid out `lay`: a line `per` abreast
    /// (`Game::frontage`), an arc on its bend too (`Game::lay`); the
    /// other shapes read neither.
    pub fn offset_facing_per(self, r: usize, n: usize, lay: impl Into<Lay>, gap: f32, face: (f32, f32)) -> (f32, f32) {
        let (x, y) = self.unit_offset_per(r, n, lay.into());
        let (x, y) = (x * gap, y * gap);
        if !self.turns() {
            return (x, y);
        }
        // Local x is along the facing, y across it.
        (x * face.0 - y * face.1, x * face.1 + y * face.0)
    }

    /// Half the shape's width across the way it faces at a gap of 1, for
    /// `n` soldiers: the furthest place from the anchor for a blob or a
    /// ring (any way round), the furthest to either side for a line or a
    /// column.
    pub fn half_width(self, n: usize) -> f32 {
        self.half_width_per(n, self.own_lay(n))
    }

    /// `half_width` laid out `lay` (`Game::lay`).
    pub fn half_width_per(self, n: usize, lay: impl Into<Lay>) -> f32 {
        let lay = lay.into();
        (0..n).map(|r| self.unit_offset_per(r, n, lay)).map(|o| if self.faces() { o.1.abs() } else { o.0.hypot(o.1) }).fold(0.0, f32::max)
    }

    /// Ranks `per` abreast, centred on the anchor, the front rank ahead
    /// (local x along the facing, y across it), at a gap of 1.
    fn ranks(r: usize, n: usize, per: usize) -> (f32, f32) {
        let per = per.max(1);
        let rows = n.div_ceil(per).max(1);
        let (row, col) = (r / per, r % per);
        // The last rank may be short: centred on its own.
        let in_row = if row + 1 == rows { n - row * per } else { per };
        let x = (rows as f32 - 1.0) / 2.0 - row as f32;
        let y = col as f32 - (in_row as f32 - 1.0) / 2.0;
        (x, y)
    }

    pub fn next(self) -> Formation {
        let i = Formation::ALL.iter().position(|&f| f == self).unwrap_or(0);
        Formation::ALL[(i + 1) % Formation::ALL.len()]
    }

    /// Place `r` of `n`, dish cells, `gap` between neighbours (a squad's
    /// spread already in it, `Game::form_gap`).
    pub fn offset(self, r: usize, n: usize, gap: f32) -> (f32, f32) {
        // Worked at a gap of 1, then scaled: the blob's places came out so
        // before 2026-11-23, and the same sum in another order rounds
        // differently, which sent planet 8's squad of 40 (`move_tests`)
        // on another walk.
        let (x, y) = self.unit_offset(r, n);
        (x * gap, y * gap)
    }

    fn unit_offset(self, r: usize, n: usize) -> (f32, f32) {
        self.unit_offset_per(r, n, self.own_lay(n))
    }

    /// How far ahead of the anchor its front rank's middle stands, at a
    /// gap of 1: half its ranks' depth for a line or an arc
    /// (`Game::front_anchor`), 0 for the others.
    pub fn front_ahead(self, n: usize, lay: Lay) -> f32 {
        let n = n.max(1);
        match self {
            Formation::Line => (n.div_ceil(lay.per.clamp(1, n)) as f32 - 1.0) / 2.0,
            Formation::Arc => (arc_ranks(n, lay) as f32 - 1.0) / 2.0,
            _ => 0.0,
        }
    }

    fn unit_offset_per(self, r: usize, n: usize, lay: Lay) -> (f32, f32) {
        let gap = 1.0;
        let per = lay.per;
        match self {
            Formation::Blob => hex_place(r, n).unwrap_or_else(|| slot(r, gap)),
            Formation::Line => Formation::ranks(r, n, per.min(n.max(1))),
            Formation::Column => Formation::ranks(r, n, 2),
            Formation::Arc => arc_unit(r, n, lay),
            Formation::Ring => {
                if n <= 1 {
                    return (0.0, 0.0);
                }
                // Round enough that neighbours stand a gap apart, and never
                // tighter than a ring of six (three or four soldiers in a
                // ring a gap across stood as a blob).
                let rad = (n.max(6) as f32 * gap / std::f32::consts::TAU).max(gap);
                // A quarter turn back so a ring of four is a diamond's
                // corners on the screen's axes, not a square tipped over.
                let a = r as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                (rad * a.cos(), rad * a.sin())
            }
        }
    }
}

/// The heat past which the bots let go of fire (`Game::cool`).
pub const BOT_HOT: f32 = 0.8;

/// The controlled squad's edge (`Rules::lead`), and the focus heat of
/// aimed fire.
///
/// **The edge rides the trigger** (owner 2026-12-03 22:09Z, his card
/// "Edge on trigger + focus heat"). Until then the controlled squad had
/// its whole edge on auto-fire too, so holding the button bought nothing
/// and only blinded the squad to its flanks: in his 12-03 logs he aimed
/// 16 s of about 1,100. Now the whole edge is for held fire and auto-fire
/// keeps `auto` of it (a quarter then: x1.25 the rate, x1.1 the strike).
///
/// **Focus heat.** Held (anywhere since 2026-12-04; before, on one spot
/// within `focus_r` dish cells of where it began), a volley heats up over
/// `focus_secs`: its shots bore through
/// up to `focus_pierce` more slime and strike up to `focus_strike` wider
/// (past `squad::R_MAX` that comes back as faster shots). At full heat the
/// guns jam for `focus_jam` s and the squad fires nothing, auto-fire
/// included: the danger that goes with the punch (his balance rule,
/// 11-18: a strong card must also be dangerous). Heat cools from full to
/// cold in `focus_cool` s whenever the squad is not focused.
///
/// **A bigger gain** (owner 2026-12-04 05:47Z, after a playtest: "there
/// needs to be a bigger increase in power, range"): held fire went from
/// x2 to x2.5 the rate, gained `range` (x1.5 the gun's reach, its volley
/// only: the squad's stand-off and auto-fire's reach stay the gun's) and
/// `pierce` (one slime bored through even cold, so the steps run +1 to +3
/// with the heat). The jam is unchanged: the price of the punch.
///
/// **Auto-fire gets most of its edge back** (owner 2026-12-04 06:43Z,
/// after "Find why the game got harder" traced his losses to auto-fire's
/// quarter edge: "A but maybe a little weaker than before because the
/// added aimed fire heat bonus"). `auto` 0.25 to 0.6, with held fire's
/// rate raised to x3 so aiming still pays: auto-fire is x2.2 the rate and
/// x1.24 the strike, about 86% of its old x2 and x1.4 by rate times area
/// struck; held fire is x3 and x1.4, about 1.7 times auto-fire's.
///
/// **A tad less heat** (owner 2026-12-05 06:14Z: "The aimed fire is too
/// strong. It should be brought down a tad"). The heat's strike was its
/// biggest lever, hidden by the cap: held fire already strikes at
/// `squad::R_MAX` (5 x 1.4 = 7 at the run's scale), so `focus_strike`
/// 0.5 came back whole as rate, (1.5)^2 = x2.25 at full heat: x6.75 the
/// gun's rate, about 3.9 times auto-fire by rate times area struck, and
/// 2.75 times on average over the 5 s climb. `focus_strike` 0.5 to 0.3:
/// x1.69 at full heat, held fire about 2.3 times auto-fire on average
/// (cold 1.74, full 2.9), the climb's firepower about 16% lower. Auto-fire,
/// held fire's rate, strike, range and pierce, the heat's pierce steps and
/// the jam are unchanged. Rejected: a lower `rate` (it moves auto-fire too,
/// through `auto`'s share), and the pierce steps (the visible, notched part
/// of the heat).
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LeadRules {
    /// Shots as often as the others, times this (2: twice the rate).
    pub rate: f32,
    /// Strike radius times this (capped at `squad::R_MAX`).
    pub strike: f32,
    /// The share of the edge the controlled squad keeps on auto-fire (0
    /// none, 1 all of it, as before 12-03).
    pub auto: f32,
    /// Seconds of held fire on one spot from cold to full heat (0: no heat).
    pub focus_secs: f32,
    /// How far, dish cells, the aim may wander from where its heat began;
    /// 0 (the default since 2026-12-04): anywhere, the heat is the
    /// trigger's alone.
    pub focus_r: f32,
    /// Seconds from full heat to cold, unfocused.
    pub focus_cool: f32,
    /// Seconds the guns jam at full heat.
    pub focus_jam: f32,
    /// Slime a hot shot bores through past the first, at full heat.
    pub focus_pierce: f32,
    /// Extra strike at full heat (0.3: 30% wider; past `squad::R_MAX`, as
    /// for the lead's own strike, it comes back as rate).
    pub focus_strike: f32,
    /// Held fire's reach, times the gun's (its volley only).
    pub range: f32,
    /// Slime held fire bores through past the first even cold, under the
    /// heat's (`focus_pierce`).
    pub pierce: f32,
}

impl Default for LeadRules {
    fn default() -> Self {
        LeadRules { rate: 3.0, strike: 1.4, auto: 0.6, focus_secs: 5.0, focus_r: 0.0, focus_cool: 3.0, focus_jam: 3.0, focus_pierce: 2.0, focus_strike: 0.3, range: 1.5, pierce: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Squad {
    /// Steering (WASD), a unit vector or zero.
    pub steer: (f32, f32),
    /// Where it was sent as a squad (`Cmd::SquadOrder` move or fight), and
    /// whether it fights on the way.
    pub dest: Option<(f32, f32)>,
    pub fight: bool,
    /// Which way its formation faces, a unit vector.
    pub face: (f32, f32),
    pub formation: Formation,
    /// How far apart it stands: a step of `SPREADS`, 0 the tightest.
    pub spread: u8,
    /// An exact spread set by a drag (`Cmd::Spread`), against the tightest,
    /// in place of the step's; 0 when the step holds.
    #[serde(default)]
    pub spread_x: f32,
    /// The way a line or a column faces: the way it was last sent
    /// (`Cmd::SquadOrder`), a unit vector.
    pub form_face: (f32, f32),
    /// The way a blob's rows are turned (`Squad::shape_face`): a drag's
    /// facing only (`Cmd::FormFace`), kept through later sends, so a blob
    /// does not turn and reshuffle with every move as a line does.
    #[serde(default = "east")]
    pub blob_face: (f32, f32),
    /// Forming up over its walk's last stretch (`FORM_NEAR`): it took its
    /// drag's facing on the way in, and walks the rest in its full shape,
    /// neither squeezed nor in a column. Cleared on arriving or a new order.
    #[serde(default)]
    pub deploy: bool,
    /// A drag's facing (`Cmd::FormFace`) waiting for the walk to end: a
    /// line or a column walks facing the way it was sent and turns to this
    /// once it arrives (`squad_turn`). Turned at once, as from 2026-11-28
    /// till the formation review of 11-29, a line sent 90 degrees off its
    /// facing walked as a wall across its route: the squeeze and the funnel
    /// measure the ground across the way it walks, its width was measured
    /// across the facing, so it walked into rock and knotted on its anchor.
    #[serde(default)]
    pub end_face: Option<(f32, f32)>,
    /// The way its places were turned when steering began, while
    /// `Rules::steer_face` is `STEER_FACE_WALK`: given back once it is let
    /// go (`Game::steer_face_turn`). None otherwise.
    #[serde(default)]
    pub steer_was: Option<(f32, f32)>,
    /// A line's frontage: how many abreast, and the most soldiers it was
    /// set for (0, 0: `line_per` of the count). Set when the line is picked
    /// or sent, kept as soldiers die so the rear ranks step up and the last
    /// rank runs short; a squad grown past the count takes `line_per` again
    /// (`Game::frontage`). By count alone, before the 11-29 review, a line
    /// of 17 stood 2 x 9 and at 16 became 1 x 16, twice as wide, and every
    /// soldier walked to a new place mid-fight.
    #[serde(default)]
    pub frontage: (u16, u16),
    /// An arc's bend from a bowed drag along its front rank (`Cmd::Bend`),
    /// gaps from its front rank's middle to its focus: more than 0 a cup,
    /// less a guard; 0 a picked arc's own, a cup at `ARC_REACH` of its
    /// reach (`Game::lay`). Kept through later sends, as a dragged
    /// frontage is, till the shape is picked again.
    #[serde(default)]
    pub arc_bend: f32,
    /// The spread it walks at now, against the blob's tightest (as a
    /// `SPREADS` entry), while the ground is narrower than its own spread
    /// (`Rules::squeeze`, `Game::squeeze_turn`); 0 when it stands at its
    /// own. Narrows at once where the ground narrows and opens up again
    /// at `WIDEN` a second past it.
    #[serde(default)]
    pub squeeze: f32,
    /// A line's or an arc's count abreast while the ground is narrower
    /// than its front (`Game::pinch_turn`), 0 when it stands at its own:
    /// its horns fold back into ranks behind, so an arc keeps its bend
    /// and its members their gap, before its spread is squeezed and
    /// before it files into a column. Cut at once, it opens up again at
    /// `PINCH_OPEN` a second past the narrow ground.
    #[serde(default)]
    pub pinch: f32,
    /// `pinch`'s count abreast when its members were last matched to their
    /// places (`rank_squad`): matched again as it changes, so the horns
    /// fold back to the nearest places behind rather than every member
    /// walking to the place of its old number.
    #[serde(default)]
    pub rank_pinch: u16,
    /// The volley's point, while the player holds fire (`Cmd::Fire`).
    /// Each member fires at it on its own clock (`Soldier::ready`): the
    /// squad's one volley clock (`next_volley`, gone 2026-11-28) fired
    /// every member on the same step.
    pub fire: Option<(f32, f32)>,
    /// The point its formation stands round while it moves as one, fine
    /// cells (None when it is not steered or sent).
    pub anchor: Option<(f32, f32)>,
    /// The middle of the crystal it was last sent onto (a right click on
    /// the crystal or the pump on it), fine cells: a ring stands round it
    /// once there (`Game::ring_round`). None after any other order.
    #[serde(default)]
    pub round: Option<(f32, f32)>,
    /// The crystal or building it works (`Order::Clear` or `Order::Build`),
    /// while some of it does (`Game::cover_turn` notices when it is done).
    pub work: Option<Order>,
    /// Orders it does next (Shift + an order, `Cmd::SquadQueue`).
    pub queue: [Order; SQUAD_QUEUE],
    pub queued: u8,
    /// Each queued order's spread and facing from a drag (`Cmd::QueueForm`;
    /// owner 2026-11-29 06:12Z, yes to "Shift-queued moves take a drag's
    /// spread and facing too"): exact spread (0 none) and facing ((0, 0)
    /// none), set as the order starts (`squad_next`).
    #[serde(default)]
    pub queue_form: [(f32, f32, f32); SQUAD_QUEUE],
    /// Each queued order's line frontage from a drag along its front rank
    /// (`Cmd::QueueFront`), 0 none, set as the order starts: without it a
    /// Shift-queued front drag stood at the default count abreast, its
    /// front rank rows off the dragged line (review 2026-11-30).
    #[serde(default)]
    pub queue_front: [u16; SQUAD_QUEUE],
    /// Each queued front-rank drag's bend (`Cmd::QueueBend`): 0 a line,
    /// else an arc's (`Squad::arc_bend`); read only where `queue_front`
    /// holds a drag.
    #[serde(default)]
    pub queue_bend: [f32; SQUAD_QUEUE],
    /// The squad it is linked through (`Cmd::Link`), the lowest id of its
    /// link; `NO_LINK` alone.
    pub link: u8,
    /// Picked with others by a drag (`Cmd::Band`; owner 2026-11-21 06:53Z:
    /// "add click and drag to select multiple squads"): the picked squads
    /// are commanded as one, as a link is (`Game::linked`), till the player
    /// commands a squad outside them or lets go. Unlike a link it is not
    /// kept: it is the selection, and a link is the squads' own.
    pub band: bool,
    /// **Its device slot** (`Cmd::Device`; owner 2026-11-21 06:55Z: "One
    /// device slot per squad, on a cooldown"): the world tick it is ready
    /// again (0, or past: ready), and the cooldown it was last set to,
    /// seconds, for the HUD's ring.
    pub device_at: u64,
    pub device_secs: f32,
    /// Its gun (owner 11-14 16:46Z: "The squad owns the gun"); None fires
    /// the standard rifle (`Gun::standard`), so a game that hands out no
    /// guns plays as before. Read it through `Game::gun`.
    pub gun: Option<Gun>,
    /// Its own cards (`Cmd::Load`); None fires the army's round (the H
    /// loadout, `Rounds::round`). Read it through `Game::mods` and
    /// `Rounds::cards_of`.
    pub deck: Option<Deck>,
    /// Told to heal (`Cmd::Heal`): it stands where it is and its members
    /// heal for food (`Game::heal`) till it gets another order or all are
    /// whole. Nothing heals otherwise (owner 2026-11-15 07:41Z: "Healing
    /// should be a specific action").
    pub heal: bool,
    /// Its energy shield (`shields.rs`, `Cmd::Shield`, 12-03).
    #[serde(default)]
    pub shield: super::Shield,
    /// Told to guard this point (`Order::Guard` as a squad order, owner
    /// 2026-11-15 19:51Z): it goes there and its members shoot slime in
    /// the zone (`Game::guard_zone`) on top of their own defence, till it
    /// is steered or given another order.
    pub guard: Option<(f32, f32)>,
    /// How its anchor moved this step, fine cells a game second: its
    /// members walk with it and close on their places from there
    /// (`steer`), so they keep pace instead of dashing and stopping.
    pub vel: (f32, f32),
    /// The walking map its anchor went by this step, if it needed one
    /// (`Paths::maps` key): members out of sight of their places follow the
    /// squad's way on it instead of asking a map each (`steer`).
    pub map: Option<usize>,
    /// Where and facing which way its members were last matched to their
    /// places (`rank_squad`): with `steer` they are matched again only when
    /// that changes, not every step, so nobody swaps places on the way
    /// (and 200 soldiers are not 40,000 pairs sorted a step).
    pub rank_at: (f32, f32),
    pub rank_face: (f32, f32),
    /// The formation and whether it funnelled (`funnel::Column::on`) when
    /// last matched: a change of either moves every place, so it is
    /// matched again (review, 2026-11-16: out of a door the blob formed up
    /// with its members still matched in column order, so the queue fanned
    /// out across the squad).
    pub rank_shape: (Formation, u8, bool),
    /// On an attack-move, it stands to fight (`Game::fight_turn`): enough
    /// slime is in reach that walking on would leave it behind. Members
    /// in contact stand and fire, the anchor stops and the rest close up.
    pub holding: bool,
    /// The run's loadout it fires (`run::Run::loadouts`, owner 2026-11-19):
    /// the window arms it from that loadout (`Cmd::Arm`, `Cmd::Load`); this
    /// is which one, so the panel can say and a split keeps it.
    pub loadout: u8,
    /// On a plain move whose way crosses fire, the point its anchor heads
    /// for on its way round (`Game::fire_via`), the tick it was planned and
    /// the destination it was planned to.
    pub via: Option<(f32, f32)>,
    pub via_at: Option<u64>,
    pub via_to: Option<(f32, f32)>,
    /// Focus heat of its aimed fire, 0 cold to 1 full (`LeadRules`).
    #[serde(default)]
    pub heat: f32,
    /// Where its heat began building (None when it is not focused).
    #[serde(default)]
    pub focus: Option<(f32, f32)>,
    /// Seconds its guns are still jammed from full heat.
    #[serde(default)]
    pub jam: f32,
}

/// Orders a squad holds queued.
pub const SQUAD_QUEUE: usize = 6;
/// `Squad::link` of a squad not linked.
pub const NO_LINK: u8 = u8::MAX;

/// Room between squads sent together (a link or a drag's pick), side by
/// side at the end (`Game::link_offsets`), in formation gaps (`Game::gap`)
/// from one's outer places to the next one's. Two gaps (one empty place)
/// was tried first: in a film the squads still read as one long blob, so
/// three empty places. Replaced `BAND_SPREAD` (2026-11-29).
pub const LAY_GAP: f32 = 4.0;
/// The least pace share a squad moving with others walks at while it waits
/// for the one with furthest to go (`Game::group_pace`).
pub const GROUP_LEAST: f32 = 0.4;
/// Steps a squad's place in a row sent together comes in toward the point
/// to find ground (`Game::squad_cmd`).
const ONTO_STEPS: usize = 20;

impl Default for Squad {
    fn default() -> Self {
        Squad {
            shield: Default::default(),
            steer: (0.0, 0.0),
            dest: None,
            fight: false,
            face: (1.0, 0.0),
            formation: Formation::Blob,
            spread: 0,
            spread_x: 0.0,
            form_face: (1.0, 0.0),
            blob_face: (1.0, 0.0),
            deploy: false,
            end_face: None,
            steer_was: None,
            frontage: (0, 0),
            arc_bend: 0.0,
            squeeze: 0.0,
            pinch: 0.0,
            rank_pinch: 0,
            fire: None,
            anchor: None,
            round: None,
            work: None,
            queue: [Order::Hold; SQUAD_QUEUE],
            queue_form: [(0.0, 0.0, 0.0); SQUAD_QUEUE],
            queue_front: [0; SQUAD_QUEUE],
            queue_bend: [0.0; SQUAD_QUEUE],
            queued: 0,
            link: NO_LINK,
            band: false,
            device_at: 0,
            device_secs: 0.0,
            gun: None,
            deck: None,
            heal: false,
            guard: None,
            vel: (0.0, 0.0),
            map: None,
            rank_at: (f32::NAN, f32::NAN),
            rank_face: (1.0, 0.0),
            holding: false,
            loadout: 0,
            rank_shape: (Formation::Blob, 0, false),
            via: None,
            via_at: None,
            via_to: None,
            heat: 0.0,
            focus: None,
            jam: 0.0,
        }
    }
}

impl Squad {
    /// The way its places are turned: a blob's drag facing
    /// (`Squad::blob_face`), else the way a line or a column faces.
    pub fn shape_face(&self) -> (f32, f32) {
        if self.formation == Formation::Blob {
            self.blob_face
        } else {
            self.form_face
        }
    }

    /// A new squad made from this one (a split, a soldier joining a free
    /// id): its formation and settings, its gun and its cards, nothing it
    /// was doing and no link. Owner 18:05Z: "Both halves get a copy of the
    /// gun." (From 17:40Z to then the new half took the standard rifle and
    /// the army's round, so a great gun was never copied.)
    fn offshoot(&self) -> Squad {
        // An arc's half keeps its bend and its drawn count abreast, so
        // both halves stand on the curve they stood on (`split_these`).
        let (arc_bend, frontage) = if self.formation == Formation::Arc { (self.arc_bend, self.frontage) } else { (0.0, (0, 0)) };
        Squad { formation: self.formation, spread: self.spread, spread_x: self.spread_x, form_face: self.form_face, blob_face: self.blob_face, face: self.face, fight: self.fight, gun: self.gun, deck: self.deck, loadout: self.loadout, arc_bend, frontage, ..Squad::default() }
    }
}

fn unit(v: (f32, f32)) -> Option<(f32, f32)> {
    let d = v.0.hypot(v.1);
    (d > 1e-4).then(|| (v.0 / d, v.1 / d))
}

impl<W: World> Game<W> {
    /// Room between neighbours in a formation, dish cells: the sunflower's
    /// ring (`Game::slot`: a little over elbow room's separation, so elbow
    /// room never pushes a squad at rest off its places), at least `GAP`.
    pub(super) fn gap(&self) -> f32 {
        (self.rules.elbow * self.rules.touch * 1.05).max(GAP)
    }

    /// The room between neighbours in squad `q`'s formation, dish cells:
    /// `gap` times its spread (`SPREADS`).
    pub(super) fn form_gap(&self, q: usize) -> f32 {
        self.gap() * self.spread_now(q)
    }

    /// Squad `q`'s own spread, against the tightest (`SPREADS`).
    pub fn spread_own(&self, q: usize) -> f32 {
        let x = self.squads[q].spread_x;
        if x > 0.0 { x.clamp(SPREADS[0], SPREAD_MOST) } else { SPREADS[(self.squads[q].spread as usize).min(SPREADS.len() - 1)] }
    }

    /// The spread squad `q` stands at now: its own, or less while it is
    /// squeezed through narrow ground (`Squad::squeeze`).
    pub(super) fn spread_now(&self, q: usize) -> f32 {
        let own = self.spread_own(q);
        let s = self.squads[q].squeeze;
        if s > 0.0 { s.clamp(SPREADS[0], own) } else { own }
    }

    /// The crystal squad `q`'s ring stands round, at rest round `p` (fine
    /// cells), and the crystal's radius: the one it was last sent onto
    /// (`Squad::round`), while it is solid and `p` is at its rim (owner
    /// 2026-11-29 05:02Z: "if you set the circle formation around a pump,
    /// they cannot pathfind their way there"). A squad sent onto a crystal
    /// stops just past its near rim (`squad_turn`), and before this its
    /// ring stood round that point: half the ring's places fell in the
    /// crystal and the rest had no straight walk from it, so every member
    /// stood at the point or on the rim beside it (`place_at`), a crescent
    /// on the near side (filmed on planet 1 at spreads 1, 2.4 and 4).
    pub(super) fn ring_round(&self, q: usize, p: (f32, f32)) -> Option<((f32, f32), f32)> {
        let sq = &self.squads[q];
        if !self.rules.squads || sq.formation != Formation::Ring || sq.dest.is_some() || sq.steer != (0.0, 0.0) {
            return None;
        }
        let (c, r) = self.round_disc(sq.round?)?;
        ((p.0 - c.0).hypot(p.1 - c.1) <= r + (RIM + 1.0) * self.s()).then_some((c, r))
    }

    /// What a ring sent onto point `c` stands round (`Squad::round`):
    /// the solid crystal centred there, or the standing building there
    /// (not a wall), as its middle and radius, fine cells. A building's is
    /// its footprint (`BuildRules::touch`) (owner 2026-11-29 06:12Z: rings
    /// "round a turret or building, not only round crystals ... does each
    /// need a separate fix?": one rule for all of them).
    fn round_disc(&self, c: (f32, f32)) -> Option<((f32, f32), f32)> {
        if let Some(&d) = self.solid.iter().find(|s| s.0 == c) {
            return Some(d);
        }
        self.buildings
            .iter()
            .find(|b| b.alive && b.at == c && !matches!(b.kind, Kind::Wall { .. }))
            .map(|_| (c, self.rules.build.touch * self.s()))
    }

    /// The point a ring sent to `d` stands round, if it is sent onto a
    /// crystal or a building (`round_disc`): the crystal's middle, or the
    /// building's.
    fn round_at(&self, d: (f32, f32)) -> Option<(f32, f32)> {
        if let Some((c, _)) = self.solid_at(d) {
            return Some(c);
        }
        let b = self.building_at(d)?;
        let bd = &self.buildings[b];
        (!matches!(bd.kind, Kind::Wall { .. })).then_some(bd.at)
    }

    /// Where a ring place `o` (dish cells from the ring's middle) stands
    /// when squad `q`'s ring is round a crystal (`ring_round`), fine
    /// cells: round the crystal's middle, the ring widened, if it must be,
    /// to clear its rim (`rim`'s distance, where a squad sent onto it
    /// stops), so it is the same ring at any spread wide enough.
    pub(super) fn ring_place(&self, q: usize, p: (f32, f32), o: (f32, f32)) -> Option<(f32, f32)> {
        let (c, r) = self.ring_round(q, p)?;
        self.ring_spot(c, r, o)
    }

    /// `ring_place` round a crystal or building at `c`, radius `r` (fine
    /// cells), for ring place `o`: None for a ring of one.
    fn ring_spot(&self, c: (f32, f32), r: f32, o: (f32, f32)) -> Option<(f32, f32)> {
        let sc = self.s();
        let rad = o.0.hypot(o.1);
        if rad < 1e-4 {
            return None;
        }
        let k = (self.ring_least(r) / (rad * sc)).max(1.0);
        let (u, out) = ((o.0 / rad, o.1 / rad), rad * k * sc);
        let at = |d: f32| (c.0 + u.0 * d, c.1 + u.1 * d);
        // In rock: the nearest ground in toward the crystal, no nearer than
        // its rim, so a wide ring hugs the ground it has. Left at the
        // point the squad stopped at, its member stood off its place on
        // the near side (planet 8 seed 1, a ring of 24 at spread 2.4: 10 of
        // 24 places in rock).
        let mut d = out;
        while d > r + RIM * sc && !self.standable(at(d).0, at(d).1) {
            d -= 0.5 * sc;
        }
        Some(if self.standable(at(d).0, at(d).1) { at(d) } else { at(out) })
    }

    /// The least radius of a ring round a crystal of radius `r` (fine
    /// cells): its rim's distance (`rim`, where a squad sent onto it
    /// stops) and a gap more, so a member walking round to its place has
    /// a lane inside the members already standing. Pressed onto the rim,
    /// the walkers met them shoulder to shoulder and stopped (planet 8,
    /// rings of 12 and 24 at the tightest: one each 7 cells short).
    fn ring_least(&self, r: f32) -> f32 {
        r + (RIM + self.gap()) * self.s()
    }

    /// How many abreast squad `q` stands as a line of `n` (`Squad::frontage`).
    pub fn frontage(&self, q: usize, n: usize) -> usize {
        let (per, of) = self.squads[q].frontage;
        // A dragged front rank (`FRONT_DRAGGED`) holds at any size: a
        // recruit adds a rank. Before (review 2026-11-30), one recruit past
        // the dragged count stood a 4 x 3 line of 12 as 13 abreast.
        if per > 0 && of == FRONT_DRAGGED {
            return (per as usize).clamp(1, n.max(1));
        }
        if per > 0 && n <= of as usize { per as usize } else { line_per(n) }
    }

    /// Sets squad `q`'s line frontage for its size now (`Squad::frontage`):
    /// a line picked or sent. Other shapes clear it. A send keeps a dragged
    /// front rank's count (`keep`): before (review 2026-11-30), any plain
    /// move after a drag stood the line at its count's frontage again while
    /// the ghost still drew the dragged one.
    fn set_frontage(&mut self, q: usize, keep: bool) {
        if keep && self.squads[q].frontage.1 == FRONT_DRAGGED && matches!(self.squads[q].formation, Formation::Line | Formation::Arc) {
            return;
        }
        let n = self.members(q).len();
        self.squads[q].frontage = if self.squads[q].formation == Formation::Line && n > 0 {
            (line_per(n).min(u16::MAX as usize) as u16, n.min(u16::MAX as usize) as u16)
        } else {
            (0, 0)
        };
    }

    /// How squad `q`'s shape lays out for `n` soldiers (`Lay`), at its own
    /// spread, cut to fewer abreast while narrow ground pinches it
    /// (`Squad::pinch`).
    pub fn lay(&self, q: usize, n: usize) -> Lay {
        let own = self.lay_x(q, n, self.spread_own(q));
        let p = self.squads[q].pinch;
        if p >= 1.0 && (p as usize) < own.per {
            pinch_lay(self.squads[q].formation, n, own, p as usize)
        } else {
            own
        }
    }

    /// `lay` at exact spread `x`: a line's count abreast (`frontage`); an
    /// arc's count abreast and bend, a drawn one's (`Squad::arc_bend`,
    /// `arc_fit`) or a picked cup's at `ARC_REACH` of its gun's reach at
    /// spread `x` (`arc_lay`), so its focus stays in reach however far
    /// apart it stands.
    pub fn lay_x(&self, q: usize, n: usize, x: f32) -> Lay {
        let sq = &self.squads[q];
        if sq.formation != Formation::Arc {
            return Lay { per: self.frontage(q, n), bend: 0.0 };
        }
        let bend = if sq.arc_bend != 0.0 { sq.arc_bend } else { ARC_REACH * self.gun_range(q) / (self.gap() * x.clamp(SPREADS[0], SPREAD_MOST)) };
        match sq.frontage {
            (per, FRONT_DRAGGED) if per > 0 => {
                let per = (per as usize).clamp(1, n.max(1));
                Lay { per, bend: arc_fit(n, per, bend) }
            }
            _ => arc_lay(n, bend),
        }
    }

    /// The point squad `q`'s arc bends round (its focus), standing round
    /// `centre` (fine cells): ahead of it for a cup, behind for a guard.
    /// None for another shape.
    pub fn arc_focus(&self, q: usize, centre: (f32, f32)) -> Option<(f32, f32)> {
        let sq = &self.squads[q];
        if sq.formation != Formation::Arc {
            return None;
        }
        let n = self.members(q).len();
        let lay = self.lay(q, n);
        let (b, mid) = (lay.bend.abs().max(1.0), Formation::Arc.front_ahead(n, lay));
        let k = if lay.bend >= 0.0 { b + mid } else { mid - b } * self.form_gap(q) * self.s();
        let f = sq.shape_face();
        Some((centre.0 + f.0 * k, centre.1 + f.1 * k))
    }

    /// Squad `q`, an arc a split left with nothing to do, stands round
    /// `focus` (the caller checks it is idle): it faces
    /// it (a cup) or away (a guard) from where it stands, and goes where
    /// its own arc bends round it. Both halves of a split arc so keep the
    /// point it cupped (the design doc, 2026-12-12: "two half-cups still
    /// cup one spot").
    fn arc_round(&mut self, q: usize, focus: (f32, f32)) {
        let Some(m) = self.middle(q) else { return };
        if self.squads[q].formation != Formation::Arc {
            return;
        }
        let n = self.members(q).len();
        let lay = self.lay(q, n);
        let s = if lay.bend >= 0.0 { 1.0 } else { -1.0 };
        let Some(f) = unit(((focus.0 - m.0) * s, (focus.1 - m.1) * s)) else { return };
        let (b, mid) = (lay.bend.abs().max(1.0), Formation::Arc.front_ahead(n, lay));
        let k = if lay.bend >= 0.0 { b + mid } else { mid - b } * self.form_gap(q) * self.s();
        let at = (focus.0 - f.0 * k, focus.1 - f.1 * k);
        let at = if self.ground(at.0, at.1) { at } else { self.nearest_standable(at, GOAL_SEARCH * self.s()).unwrap_or(m) };
        let sq = &mut self.squads[q];
        sq.form_face = f;
        sq.blob_face = f;
        sq.dest = Some(at);
    }

    /// Where squad `q`'s soldiers would stand round point `at` (fine cells)
    /// at exact spread `x` and facing `face`, fine cells: the window's ghost
    /// of the formation while the move button is held (owner 2026-11-28
    /// 06:12Z: "if you click and hold the ghost the of soliders in the new
    /// location in formation show up"). Places as the formation has them,
    /// before rock moves any (`ghost_stands` has where they stand).
    pub fn ghost_places(&self, q: usize, at: (f32, f32), x: f32, face: (f32, f32)) -> Vec<(f32, f32)> {
        let n = self.members(q).len();
        let (sc, gap, f) = (self.s(), self.gap() * x.clamp(SPREADS[0], SPREAD_MOST), self.squads[q].formation);
        let lay = self.lay_x(q, n, x);
        (0..n).map(|r| f.offset_facing_per(r, n, lay, gap, face)).map(|o| (at.0 + o.0 * sc, at.1 + o.1 * sc)).collect()
    }

    /// `ghost_places`, each with whether a soldier can hold it: where it
    /// will stand (`rest_pick`, so every place is held), or, if too little
    /// ground lies open for that, false for a place in rock or with no
    /// straight walk from the point, drawn faint (both reviewers, 11-29: the ghost drew
    /// places in rock and walls as if soldiers would stand there). It
    /// stands round the point as the squad will: a ring sent onto a
    /// crystal or a building round it (`ring_place`), another shape on a
    /// crystal round the near rim, where the squad stops (`squad_turn`),
    /// not round the crystal's middle.
    pub fn ghost_stands(&self, q: usize, at: (f32, f32), x: f32, face: (f32, f32)) -> Vec<((f32, f32), bool)> {
        let f = self.squads[q].formation;
        self.ghost_stands_per(q, at, x, face, f, self.lay_x(q, self.members(q).len(), x))
    }

    /// `ghost_stands` as shape `f` laid out `lay`: a drag along the front
    /// rank sets how many abreast and, bowed, the arc it bends to before
    /// the order goes (`Cmd::Frontage`, `Cmd::Bend`).
    pub fn ghost_stands_per(&self, q: usize, at: (f32, f32), x: f32, face: (f32, f32), f: Formation, lay: Lay) -> Vec<((f32, f32), bool)> {
        let n = self.members(q).len();
        let sc = self.s();
        let gap = self.gap() * x.clamp(SPREADS[0], SPREAD_MOST);
        let round = self.round_at(at).and_then(|c| self.round_disc(c)).filter(|_| f == Formation::Ring);
        let at = match (round, self.solid_at(at)) {
            (None, Some(_)) => self.rim(at, self.middle(q).unwrap_or(at)),
            _ => at,
        };
        // On rock or a wall: the nearest ground, as the squad's own dest
        // goes (`squad_turn`). Left there, every place failed its walk from
        // the point and the ghost drew all of them faint round the rock,
        // while the squad stood up to 25 cells away (review 2026-11-30).
        let at = if round.is_none() && !self.ground(at.0, at.1) { self.nearest_standable(at, GOAL_SEARCH * sc).unwrap_or(at) } else { at };
        // Where it will stand once there (`rest_pick`), past rock and walls.
        if round.is_none() && n > 0 {
            let pick = self.rest_pick(f, at, n, gap, lay, face);
            if pick.len() == n {
                return pick.into_iter().map(|o| ((at.0 + o.0 * sc, at.1 + o.1 * sc), true)).collect();
            }
        }
        (0..n)
            .map(|r| f.offset_facing_per(r, n, lay, gap, face))
            .map(|o| match round.and_then(|(c, rr)| self.ring_spot(c, rr, o)) {
                Some(p) => (p, self.standable(p.0, p.1)),
                None => {
                    let p = (at.0 + o.0 * sc, at.1 + o.1 * sc);
                    (p, self.standable(p.0, p.1) && self.walk_line(at, p))
                }
            })
            .collect()
    }

    /// Where squad `q` as a line or an arc (`f`) laid out `lay` at exact
    /// spread `x`, facing `face`, stands so its front rank's middle is
    /// `front` (fine cells): its anchor, half its depth behind
    /// (`Formation::front_ahead`). A drag along the front rank sends the
    /// squad there (owner 2026-11-29 21:12Z card, "Drag the front rank").
    pub fn front_anchor(&self, q: usize, front: (f32, f32), f: Formation, lay: Lay, x: f32, face: (f32, f32)) -> (f32, f32) {
        let n = self.members(q).len().max(1);
        let back = f.front_ahead(n, lay) * self.gap() * x.clamp(SPREADS[0], SPREAD_MOST) * self.s();
        (front.0 - face.0 * back, front.1 - face.1 * back)
    }

    /// A straight front rank dragged from `a` to `b` (fine cells), its
    /// ends snapped to rock (or a wall) near them, so a line set across a
    /// gap closes it wall to wall and the slime can't wrap its ends. The
    /// 12-03 formation review (`Reports/formations-in-a-fight-2026-12-03/`,
    /// *A line across a gap*): with rock at its ends a tight line kept 5.8
    /// of 12 against a charge, in the open 3.0; its recommendation 4, "a
    /// hint and front-rank snap, no rule". Each end looks out along the
    /// drag up to `FRONT_SNAP` gaps for ground no soldier can stand on and,
    /// finding it, moves to half a `gap` short of it; an end dropped on
    /// rock comes back in the same way. An end with open ground round it
    /// stays where it was dropped.
    pub fn snap_front(&self, a: (f32, f32), b: (f32, f32), gap: f32) -> ((f32, f32), (f32, f32)) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        if len < gap || gap <= 0.0 {
            return (a, b);
        }
        let u = (dx / len, dy / len);
        let step = 0.5 * self.s();
        // How far out from `p`, along `v`, the first ground no soldier can
        // stand on lies, within `most`; or how far in the first ground one
        // can, negative, when `p` itself is blocked (at most half the rank).
        let edge = |p: (f32, f32), v: (f32, f32)| -> Option<f32> {
            let at = |t: f32| (p.0 + v.0 * t, p.1 + v.1 * t);
            if self.standable(p.0, p.1) {
                let most = FRONT_SNAP * gap;
                let mut t = step;
                while t <= most {
                    let q = at(t);
                    if !self.standable(q.0, q.1) {
                        return Some(t);
                    }
                    t += step;
                }
                None
            } else {
                let mut t = step;
                while t < len / 2.0 {
                    let q = at(-t);
                    if self.standable(q.0, q.1) {
                        return Some(-t + step);
                    }
                    t += step;
                }
                None
            }
        };
        let snap = |p: (f32, f32), v: (f32, f32)| match edge(p, v) {
            Some(t) => (p.0 + v.0 * (t - gap / 2.0), p.1 + v.1 * (t - gap / 2.0)),
            None => p,
        };
        let (a2, b2) = (snap(a, (-u.0, -u.1)), snap(b, u));
        // Never folded past each other.
        if ((b2.0 - a2.0) * u.0 + (b2.1 - a2.1) * u.1) < gap {
            return (a, b);
        }
        (a2, b2)
    }

    /// The room between neighbours at exact spread `x`, fine cells: a
    /// front rank's spacing (`front_per`).
    pub fn front_gap(&self, x: f32) -> f32 {
        self.gap() * x.clamp(SPREADS[0], SPREAD_MOST) * self.s()
    }

    /// How many abreast a front rank `len` fine cells long holds for squad
    /// `q` at exact spread `x`: a soldier at each end and one a gap apart
    /// between, at least one and at most the squad.
    pub fn front_per(&self, q: usize, len: f32, x: f32) -> usize {
        let n = self.members(q).len().max(1);
        let gap = self.gap() * x.clamp(SPREADS[0], SPREAD_MOST) * self.s();
        ((len / gap).round() as usize + 1).clamp(1, n)
    }

    /// The exact spread at which squad `q`'s formation reaches `d` fine
    /// cells from its middle (its furthest place), clamped to the spreads
    /// a drag may set: what a drag of the move button `d` long asks.
    pub fn spread_for_reach(&self, q: usize, d: f32) -> f32 {
        let n = self.members(q).len();
        let f = self.squads[q].formation;
        let far = (0..n).map(|r| f.offset(r, n, 1.0)).map(|o| o.0.hypot(o.1)).fold(0.0, f32::max);
        if far < 1e-4 {
            return SPREADS[0];
        }
        (d / self.s() / (far * self.gap())).clamp(SPREADS[0], SPREAD_MOST)
    }

    /// Squeezes squad `q`'s spread to the ground's width along its way
    /// (`Rules::squeeze`), its anchor at `at` heading `dir` (a unit
    /// vector), with `far` a point further on: the widest spread, up to its
    /// own, whose blob or ring fits across the narrowest of the three
    /// points, at once if narrower, and opening up `WIDEN` a game second.
    /// Before it (owner 2026-11-28 06:12Z: "on some when i tell them to move
    /// they get all disorganized"), the funnel measured the ground against
    /// the full spread, so a wide squad found narrow ground nearly
    /// everywhere: a wide blob of 24 or 40 walked 99% of a walk on planets
    /// 1 and 8 (seed 1) as a column, its members 11 to 22 cells from their
    /// places, and the spread came back only at the goal.
    pub(super) fn squeeze_turn(&mut self, q: usize, pts: [(f32, f32); 3], dir: (f32, f32), dt: f32) {
        if !self.rules.squeeze {
            self.squads[q].squeeze = 0.0;
            self.squads[q].pinch = 0.0;
            return;
        }
        // A line or an arc first stands fewer abreast, then (`far` below
        // reads the cut lay) closes its spread.
        self.pinch_turn(q, pts, dir, dt);
        let own = self.spread_own(q);
        if own <= SPREADS[0] {
            self.squads[q].squeeze = 0.0;
            return;
        }
        let sc = self.s();
        let n = self.members(q).len();
        let sq = self.squads[q];
        // The formation's half width at a gap of 1: its width at spread f
        // is 2 * far * gap * f + gap (`formation_width`).
        let far = sq.formation.half_width_per(n, self.lay(q, n));
        let gap = self.gap();
        let cap = (2.0 * far * gap * own + gap) * sc;
        let free = pts.iter().map(|&p| {
            let (l, r) = self.across(p, dir, cap);
            l + r
        }).fold(f32::MAX, f32::min);
        // A gap short of the ground's width, so the funnel (which measures
        // the same ground against the squeezed width) doesn't find it a
        // hair too narrow.
        let fit = if far > 1e-4 { ((free / sc - 2.0 * gap) / (2.0 * far * gap)).clamp(SPREADS[0], own) } else { own };
        let now = self.spread_now(q);
        let next = if fit < now { fit } else { (now + WIDEN * dt).min(fit) };
        self.squads[q].squeeze = if next >= own - 1e-4 { 0.0 } else { next };
    }

    /// Cuts squad `q`'s line or arc to as many abreast as the ground along
    /// its way takes at its own spread (`Squad::pinch`; `squeeze_turn`'s
    /// three points, heading `dir`), down to `pinch_least`: its horns fold
    /// back into ranks behind. At once if narrower, opening up
    /// `PINCH_OPEN` a game second. Before it (the arc's design doc,
    /// 2026-12-12), a walking cup of 40 (about 38 cells across) or a line
    /// of 40 dragged 20 abreast (50) filed into a column wherever the way
    /// was narrower than that, though a block as wide as a blob of 40 (18)
    /// would have walked through in its shape: at the tightest spread the
    /// squeeze had nothing to close.
    fn pinch_turn(&mut self, q: usize, pts: [(f32, f32); 3], dir: (f32, f32), dt: f32) {
        let f = self.squads[q].formation;
        if !matches!(f, Formation::Line | Formation::Arc) {
            self.squads[q].pinch = 0.0;
            return;
        }
        let n = self.members(q).len();
        let x = self.spread_own(q);
        let own = self.lay_x(q, n, x);
        let least = pinch_least(n);
        if own.per <= least {
            self.squads[q].pinch = 0.0;
            return;
        }
        let (sc, gap) = (self.s(), self.gap());
        // Twice its furthest place across its facing, dish cells, `per`
        // abreast (`formation_width` less its gap).
        let width = |per: usize| 2.0 * f.half_width_per(n, pinch_lay(f, n, own, per)) * gap * x;
        let cap = (width(own.per) + gap) * sc;
        let free = pts.iter().map(|&p| {
            let (l, r) = self.across(p, dir, cap);
            l + r
        }).fold(f32::MAX, f32::min);
        // A gap short of the ground's width, as the squeeze leaves.
        let room = free / sc - 2.0 * gap;
        let fit = if width(own.per) <= room {
            own.per
        } else if width(least) > room {
            least
        } else {
            // The most abreast that fit (wider as more stand abreast, so
            // halving finds it in a few widths, not one a count).
            let (mut lo, mut hi) = (least, own.per - 1);
            while lo < hi {
                let mid = (lo + hi).div_ceil(2);
                if width(mid) <= room {
                    lo = mid;
                } else {
                    hi = mid - 1;
                }
            }
            lo
        };
        let p = self.squads[q].pinch;
        let now = if p >= 1.0 { p.min(own.per as f32) } else { own.per as f32 };
        let fit = fit as f32;
        let next = if fit < now.floor() { fit } else { (now + PINCH_OPEN * dt).min(fit.max(now)) };
        self.squads[q].pinch = if next >= own.per as f32 - 1e-4 { 0.0 } else { next };
    }

    /// Whether squad `q`'s column has the gap behind all of it: no point
    /// of its trail (`Column::trail`) between its last member along `dir`
    /// and the anchor is too narrow for its tightest formation. (Its tail
    /// alone on wide ground, tried 2026-11-28, also held at a door's mouth,
    /// before the tail had gone in.) A probe every 2 dish cells of trail,
    /// only while the squad is in a column.
    fn clear_of_gap(&self, q: usize, dir: (f32, f32)) -> bool {
        let m = self.members(q);
        let proj = |p: (f32, f32)| p.0 * dir.0 + p.1 * dir.1;
        let Some(tail) = m.iter().map(|&k| proj((self.soldiers[k].x, self.soldiers[k].y))).min_by(f32::total_cmp) else {
            return true;
        };
        let sc = self.s();
        let gap = self.gap();
        let need = (2.0 * self.squads[q].formation.half_width_per(m.len(), self.lay(q, m.len())) * gap * SPREADS[0] + gap) * sc;
        self.columns[q].trail.iter().rev().step_by(4).take_while(|&&p| proj(p) >= tail).all(|&p| {
            let (l, r) = self.across(p, dir, need);
            l + r >= need
        })
    }

    /// How far from squad `q`'s middle a member may stand and still count
    /// toward it, fine cells: `STRAY`, or more for a squad spread wider
    /// (a wide blob of 25 stands over 20 cells out).
    pub(super) fn stray(&self, q: usize) -> f32 {
        STRAY * self.spread_own(q) * self.s()
    }

    /// Live members of squad `q`, by soldier index.
    pub fn members(&self, q: usize) -> Vec<usize> {
        (0..self.soldiers.len()).filter(|&k| self.soldiers[k].alive && self.soldiers[k].squad as usize == q).collect()
    }

    /// The squads commanded as one with `q`, `q` among them, in id order:
    /// its link (`Cmd::Link`) and, when it is picked with others
    /// (`Squad::band`), all of them. Each move, order, volley, facing and
    /// heal goes to all (`squad_cmd`).
    pub fn linked(&self, q: usize) -> Vec<usize> {
        if self.squads[q].band {
            // `Cmd::Band` picks whole links, so the band holds its links.
            return self.live_squads().into_iter().filter(|&r| r == q || self.squads[r].band).collect();
        }
        self.link_of(q)
    }

    /// Whether a drag picked squads together (`Squad::band`).
    pub fn banded(&self) -> bool {
        self.live_squads().into_iter().any(|r| self.squads[r].band)
    }

    /// The squads linked with `q` by `Cmd::Link` only, `q` among them.
    fn link_of(&self, q: usize) -> Vec<usize> {
        let g = self.squads[q].link;
        if g == NO_LINK {
            return vec![q];
        }
        self.live_squads().into_iter().filter(|&r| r == q || self.squads[r].link == g).collect()
    }

    /// Whether squad `q` is the controlled one, linked with it or picked
    /// with it: its shots get the lead's edge (`LeadRules`).
    pub fn leads(&self, q: usize) -> bool {
        self.active.is_some_and(|a| {
            let (sa, sq) = (&self.squads[a], &self.squads[q]);
            a == q || (sq.link != NO_LINK && sa.link == sq.link) || (sa.band && sq.band)
        })
    }

    /// Whether squad `q` is doing nothing: not steered, sent or working.
    pub fn idle(&self, q: usize) -> bool {
        let sq = &self.squads[q];
        sq.steer == (0.0, 0.0) && sq.dest.is_none() && sq.work.is_none()
    }

    /// Squad `q` starts its next queued order, if it has one.
    /// A queued order's spread and facing (`Squad::queue_form`), as the
    /// commands a held move sends.
    fn queue_form_now(&mut self, q: usize, (x, fx, fy): (f32, f32, f32)) {
        if x > 0.0 {
            self.squad_one(Cmd::Spread(q as u8, x));
        }
        if (fx, fy) != (0.0, 0.0) {
            self.squad_one(Cmd::FormFace(q as u8, fx, fy));
        }
    }

    pub(super) fn squad_next(&mut self, q: usize) -> bool {
        let sq = &mut self.squads[q];
        if sq.queued == 0 {
            return false;
        }
        let o = sq.queue[0];
        let form = sq.queue_form[0];
        let front = sq.queue_front[0];
        let bend = sq.queue_bend[0];
        sq.queue.copy_within(1.., 0);
        sq.queue_form.copy_within(1.., 0);
        sq.queue_front.copy_within(1.., 0);
        sq.queue_bend.copy_within(1.., 0);
        sq.queue_form[SQUAD_QUEUE - 1] = (0.0, 0.0, 0.0);
        sq.queue_front[SQUAD_QUEUE - 1] = 0;
        sq.queue_bend[SQUAD_QUEUE - 1] = 0.0;
        sq.queued -= 1;
        self.send_squad(q, o);
        // After the order, as the window sends a held move's (`move_send`).
        self.queue_form_now(q, form);
        if front > 0 {
            // A drawn front: its line or arc first, then how many abreast.
            self.squad_one(Cmd::Bend(q as u8, bend));
            self.squad_one(Cmd::Frontage(q as u8, front));
        }
        true
    }

    /// Squads with a live member, in id order.
    pub fn live_squads(&self) -> Vec<usize> {
        let mut seen = [false; SQUADS_MAX];
        for s in self.soldiers.iter().filter(|s| s.alive) {
            seen[s.squad as usize] = true;
        }
        (0..SQUADS_MAX).filter(|&q| seen[q]).collect()
    }

    /// The id a new squad would take: the first with no live member, or
    /// None at `SQUADS_MAX`.
    pub fn free_squad(&self) -> Option<usize> {
        let live = self.live_squads();
        (0..SQUADS_MAX).find(|q| !live.contains(q))
    }

    /// The middle of squad `q` (its members within `STRAY` of their plain
    /// mean, else the plain mean), fine cells.
    pub fn middle(&self, q: usize) -> Option<(f32, f32)> {
        let m = self.members(q);
        if m.is_empty() {
            return None;
        }
        let mean = |ks: &[usize]| {
            let n = ks.len() as f32;
            let (x, y) = ks.iter().fold((0.0, 0.0), |a, &k| (a.0 + self.soldiers[k].x, a.1 + self.soldiers[k].y));
            (x / n, y / n)
        };
        let all = mean(&m);
        let stray = self.stray(q);
        let near: Vec<usize> = m.iter().copied().filter(|&k| (self.soldiers[k].x - all.0).hypot(self.soldiers[k].y - all.1) <= stray).collect();
        Some(if near.is_empty() { all } else { mean(&near) })
    }

    /// `place`'s two counts for every soldier at once (`Game::place_memo`):
    /// each squad's live members, and each soldier's index among its
    /// squad's live members before it. Counted once a pass instead of once
    /// a call: with 800 soldiers every call counted all 800, twice for
    /// each soldier of a walking squad (`steer_rest_short`).
    pub(super) fn place_counts(&self) -> Option<(Vec<u32>, Vec<u32>)> {
        let mut count = vec![0u32; self.squads.len().max(SQUADS_MAX)];
        let mut at = vec![0u32; self.soldiers.len()];
        for (k, s) in self.soldiers.iter().enumerate() {
            let q = s.squad as usize;
            if q >= count.len() {
                return None;
            }
            at[k] = count[q];
            if s.alive {
                count[q] += 1;
            }
        }
        Some((count, at))
    }

    /// Soldier `k`'s place in its squad's formation, as an offset from the
    /// anchor, dish cells, turned to the squad's facing (`turned`). Its
    /// rank is the one `rank_squad` matched it to, or its index among the
    /// members while the squad's size has changed since.
    ///
    /// (Before the bug sweep, 2026-11-14, the rank was always the index and
    /// every formation turned with the facing, which follows the cursor
    /// for the controlled squad: the owner's playtest found "the soldiers
    /// are constantly shuffling around in their formation". Moving the
    /// mouse turned a resting blob round its middle, and every soldier
    /// walked to its new place; a death renumbered everyone behind it.)
    pub(super) fn place(&self, k: usize) -> (f32, f32) {
        if !self.rules.squads {
            return self.slot(k);
        }
        let s = self.soldiers[k];
        let q = s.squad as usize;
        // Counted, not listed: every soldier asks this several times a
        // step, and a list each time was most of a 200-soldier step.
        let mine = |j: &Soldier| j.alive && j.squad as usize == q;
        let n = match &self.place_memo {
            Some((n, _)) => n[q] as usize,
            None => self.soldiers.iter().filter(|j| mine(j)).count(),
        };
        let r = match self.ranks.get(k) {
            Some(&r) if self.ranked[q] as usize == n && (r as usize) < n => r as usize,
            _ => match &self.place_memo {
                Some((_, at)) => at[k] as usize,
                None => self.soldiers[..k].iter().filter(|j| mine(j)).count(),
            },
        };
        if let Some(o) = self.column_place(k, r, n) {
            return o;
        }
        let sq = self.squads[q];
        if let Some(&o) = self.rest_at.get(q).filter(|b| b.len() == n && self.rests(q)).and_then(|b| b.get(r)) {
            return o;
        }
        sq.formation.offset_facing_per(r, n, self.lay(q, n), self.form_gap(q), sq.shape_face())
    }

    /// Whether squad `q` stands still, so its places go past rock and
    /// walls (`rest_pick`).
    /// Not while it opens up from a squeeze or a pinch: `rest_pick`'s places are
    /// measured at one spread, and picked while squeezed a squad kept
    /// them, half as far apart as its ghost showed, after it had opened up
    /// (first film, a line of 24 at spread 2.4 between two crystals on
    /// planet 1). It picks them once it stands at its own spread.
    fn rests(&self, q: usize) -> bool {
        let sq = &self.squads[q];
        sq.dest.is_none() && sq.steer == (0.0, 0.0) && !self.columns[q].on && sq.squeeze == 0.0 && sq.pinch == 0.0
    }

    /// Where a squad of `n` in formation `f` standing round `centre` (fine
    /// cells) at `gap`, `per` abreast, facing `face`, stands, dish cells
    /// from `centre`: a blob on the first of its rows it can hold
    /// (`blob_pick`); another shape on its own places where it can hold
    /// them, and each place it can't (in rock, a crystal or past a wall,
    /// or with no straight walk from the middle) on the open point of the
    /// blob's rows nearest it, clear of the others. The window's ghost
    /// shows these, so it shows where each soldier ends up (owner
    /// 2026-11-29 20:17Z: "the formation doesn't take into account walls,
    /// rock, etc ... so you actual see where each solider will end up").
    /// Before, a place a soldier couldn't hold sent it to the middle
    /// itself (`place_at`) and it stood wherever the crowd there let it,
    /// and the ghost drew the place faint. Empty if too few lie open.
    pub(super) fn rest_pick(&self, f: Formation, centre: (f32, f32), n: usize, gap: f32, lay: Lay, face: (f32, f32)) -> Vec<(f32, f32)> {
        let per = lay.per;
        if f == Formation::Blob {
            return self.blob_pick(centre, n, gap, face).iter().filter_map(|&i| hex_point(i as usize)).map(|o| turn((o.0 * gap, o.1 * gap), face)).collect();
        }
        let sc = self.s();
        let at = |o: (f32, f32)| (centre.0 + o.0 * sc, centre.1 + o.1 * sc);
        let holds = |o: (f32, f32)| {
            let p = at(o);
            self.standable(p.0, p.1) && self.walk_line(centre, p)
        };
        let want: Vec<(f32, f32)> = (0..n).map(|r| f.offset_facing_per(r, n, lay, gap, face)).collect();
        let out: Vec<Option<(f32, f32)>> = want.iter().map(|&o| holds(o).then_some(o)).collect();
        if out.iter().all(Option::is_some) {
            return out.into_iter().flatten().collect();
        }
        // Spare spots within a few gaps of a place it can't hold: for a
        // line or a column its own grid of ranks, run on past its ends and
        // a rank behind, so a blocked place slides along its rank or into
        // the next and the ranks stay straight; for a ring the blob's rows
        // (review 2026-11-30: a line's blocked places went to the nearest
        // blob point and stood as a clump off the rank). Only spots near a
        // blocked place are walked to: every point within the formation's
        // reach, each with its walk from the middle, was 57 ms for a column
        // of 200 and 2 ms for 40, every frame of a held ghost.
        let near = 4.0 * gap;
        let blocked: Vec<(f32, f32)> = (0..n).filter(|&r| out[r].is_none()).map(|r| want[r]).collect();
        let by = |o: &(f32, f32)| blocked.iter().any(|b| (b.0 - o.0).powi(2) + (b.1 - o.1).powi(2) <= near * near);
        let reach = want.iter().map(|o| o.0.hypot(o.1)).fold(0.0, f32::max) + near;
        // The blob's rows within `reach`, those `keep` takes.
        let hex = |keep: &dyn Fn(&(f32, f32)) -> bool| {
            let mut v = Vec::new();
            for i in 0.. {
                let Some(h) = hex_point(i) else { break };
                let o = (h.0 * gap, h.1 * gap);
                // The rows come out shell by shell, nearest first.
                if o.0.hypot(o.1) > reach + gap {
                    break;
                }
                if keep(&o) && holds(o) {
                    v.push(o);
                }
            }
            v
        };
        let mut spare: Vec<(f32, f32)> = Vec::new();
        if f == Formation::Arc {
            // An arc's own curves (the design doc's "curved spare spots",
            // 2026-12-12): each rank's run on past its horns, a rank ahead
            // and one behind, so a blocked place slides along its curve or
            // into the next and the arc stays an arc. Its ghost of 200
            // against a ridge on planet 1 put them on the blob's rows, a
            // clump by the rock.
            let (guard, b) = (lay.bend < 0.0, lay.bend.abs().max(1.0));
            let rows = arc_ranks(n, lay) as i32;
            let mid = (rows - 1) as f32 / 2.0;
            let half = (per.clamp(1, n) as f32 - 1.0) / 2.0;
            let reach = (n as i32).min(8);
            for k in -1..=rows {
                let rho = if guard { b - k as f32 } else { b + k as f32 };
                if rho < 0.5 {
                    continue;
                }
                for col in -reach..per as i32 + reach {
                    let a = (col as f32 - half) / rho;
                    if a.abs() > std::f32::consts::PI {
                        continue;
                    }
                    let (x, y) = if guard { (rho * a.cos() - (b - mid), rho * a.sin()) } else { (b + mid - rho * a.cos(), rho * a.sin()) };
                    let (x, y) = (x * gap, y * gap);
                    let o = (x * face.0 - y * face.1, x * face.1 + y * face.0);
                    if by(&o) && holds(o) {
                        spare.push(o);
                    }
                }
            }
        } else if f.faces() {
            let per = if f == Formation::Column { 2 } else { per.clamp(1, n) };
            let rows = n.div_ceil(per) as i32;
            let front = (rows - 1) as f32 / 2.0;
            let half = (per as f32 - 1.0) / 2.0;
            let reach = (n as i32).min(8);
            for row in -1..=rows {
                for col in -reach..per as i32 + reach {
                    let (x, y) = ((front - row as f32) * gap, (col as f32 - half) * gap);
                    let o = (x * face.0 - y * face.1, x * face.1 + y * face.0);
                    if by(&o) && holds(o) {
                        spare.push(o);
                    }
                }
            }
        } else {
            spare = hex(&by);
        }
        // Each spare spot clear of every place kept, then each blocked
        // place in turn takes the nearest still free, which frees nothing
        // within `clear` of it. Too few near: any of the blob's rows within
        // the formation's reach (a line by a wide crystal, its ranks' spots
        // all in it).
        let clear = 0.75 * gap;
        let assign = |spare: &[(f32, f32)]| {
            let mut out = out.clone();
            let mut free: Vec<bool> = spare.iter().map(|o| out.iter().flatten().all(|t| (t.0 - o.0).hypot(t.1 - o.1) >= clear)).collect();
            for r in 0..n {
                if out[r].is_some() {
                    continue;
                }
                let w = want[r];
                let d = |o: &(f32, f32)| (o.0 - w.0).powi(2) + (o.1 - w.1).powi(2);
                let b = (0..spare.len()).filter(|&i| free[i]).min_by(|&a, &b| d(&spare[a]).total_cmp(&d(&spare[b])).then(a.cmp(&b)))?;
                let o = spare[b];
                out[r] = Some(o);
                for (i, t) in spare.iter().enumerate() {
                    if (t.0 - o.0).hypot(t.1 - o.1) < clear {
                        free[i] = false;
                    }
                }
            }
            Some(out)
        };
        let Some(out) = assign(&spare).or_else(|| {
            spare.extend(hex(&|_| true));
            assign(&spare)
        }) else {
            return Vec::new();
        };
        out.into_iter().flatten().collect()
    }

    /// The points of the blob's rows (`hex_point`) a blob of `n` standing
    /// round `centre` (fine cells) at `gap` holds: the first n, in order,
    /// on ground with a straight walk from the middle, so it wraps round a
    /// crystal or rock in the same even rows. Before (with the first n
    /// whatever lay there), a place in rock or a crystal sent its soldier
    /// to the middle itself (`place_at`): 15 of 40 by a crystal on planet
    /// 8 shared that one spot and, packed in the rows, they jostled 20 to
    /// 30 s after arriving (planets 1 and 8, blobs of 24 and 40, seeds 1
    /// to 3), where the spiral's looser places settled in 1 to 4 s. Empty
    /// if too few lie open within sixteen times the squad's
    /// count (four times, before the 2026-11-30 review, left a blob of 24 at
    /// the map's top edge with no places: 15 of 24 crowded one point).
    fn blob_pick(&self, centre: (f32, f32), n: usize, gap: f32, face: (f32, f32)) -> Vec<u16> {
        let sc = self.s();
        let mut out = Vec::with_capacity(n);
        let most = (16 * n + 64).min(u16::MAX as usize);
        for i in 0..most {
            let Some(o) = hex_point(i) else { break };
            let o = turn(o, face);
            let p = (centre.0 + o.0 * gap * sc, centre.1 + o.1 * gap * sc);
            if i == 0 || (self.standable(p.0, p.1) && self.walk_line(centre, p)) {
                out.push(i as u16);
                if out.len() == n {
                    return out;
                }
            }
        }
        Vec::new()
    }

    /// Matches squad `q`'s members to its formation's places round
    /// `centre` (fine cells), nearest pair first, so each soldier takes the
    /// free place nearest it: a formation that turns, grows or loses a
    /// member moves each soldier as little as it can, instead of handing
    /// out places by index. Ties go to the lower soldier and place, so it
    /// is the same on every run. Then (`Rules::steer`) any two whose walks
    /// would be shorter swapped trade places, so no two walks cross:
    /// nearest pair first, the last few were left the places across the
    /// squad and walked through it (a line of 40 formed from a blob had
    /// members 5 cells off their places 7 s later, queued behind the rank
    /// standing in front of them).
    pub(super) fn rank_squad(&mut self, q: usize, centre: (f32, f32)) {
        let m = self.members(q);
        let n = m.len();
        if n == 0 || n > u16::MAX as usize {
            return;
        }
        if self.ranks.len() < self.soldiers.len() {
            self.ranks.resize(self.soldiers.len(), 0);
        }
        let sc = self.s();
        let gap = self.form_gap(q);
        let sq = self.squads[q];
        let per = self.lay(q, n);
        // A squad at rest: its places past rock and walls (`rest_pick`).
        // A ring round a crystal or building has its own (`ring_place`).
        let pick = if self.rests(q) && self.ring_round(q, centre).is_none() { self.rest_pick(sq.formation, centre, n, gap, per, sq.shape_face()) } else { Vec::new() };
        if let Some(b) = self.rest_at.get_mut(q) {
            *b = pick.clone();
        }
        let col = &self.columns[q];
        let places: Vec<(f32, f32)> = if !pick.is_empty() {
            pick.iter().map(|o| (centre.0 + o.0 * sc, centre.1 + o.1 * sc)).collect()
        } else if col.on && col.places.len() == n {
            col.places.iter().map(|o| (centre.0 + o.0 * sc, centre.1 + o.1 * sc)).collect()
        } else {
            (0..n)
            .map(|r| {
                let o = sq.formation.offset_facing_per(r, n, per, gap, sq.shape_face());
                self.ring_place(q, centre, o).unwrap_or((centre.0 + o.0 * sc, centre.1 + o.1 * sc))
            })
            .collect()
        };
        // A ring round a crystal (`ring_round`): matched by the way round
        // the crystal, members and places each in turn round it, at the
        // turn that moves them least. Nearest pair first measured straight
        // through the crystal, so members on the near side took places on
        // the far side past each other, and walking round the rim they met
        // squad mates already standing in it head on (planet 1 and 8,
        // rings of 24 at spread 2.4: 1 to 11 of them still off their
        // places 40 s on).
        if let Some((c, _)) = self.ring_round(q, centre).filter(|_| !(col.on && col.places.len() == n)) {
            let ang = |p: (f32, f32)| (p.1 - c.1).atan2(p.0 - c.0);
            let mut by_m: Vec<(f32, usize)> = m.iter().enumerate().map(|(i, &k)| (ang((self.soldiers[k].x, self.soldiers[k].y)), i)).collect();
            let mut by_p: Vec<(f32, usize)> = places.iter().enumerate().map(|(r, &p)| (ang(p), r)).collect();
            by_m.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            by_p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let tau = std::f32::consts::TAU;
            let off = |a: f32, b: f32| {
                let d = (a - b).rem_euclid(tau);
                d.min(tau - d)
            };
            let best = (0..n).min_by(|&x, &y| {
                let cost = |t: usize| (0..n).map(|i| off(by_m[i].0, by_p[(i + t) % n].0)).sum::<f32>();
                cost(x).total_cmp(&cost(y)).then(x.cmp(&y))
            });
            let t = best.unwrap_or(0);
            for i in 0..n {
                self.ranks[m[by_m[i].1]] = by_p[(i + t) % n].1 as u16;
            }
            self.ranked[q] = n as u16;
            self.squads[q].rank_at = centre;
            self.squads[q].rank_face = sq.shape_face();
            self.squads[q].rank_shape = (sq.formation, sq.spread, self.columns[q].on);
            self.squads[q].rank_pinch = sq.pinch as u16;
            return;
        }
        // Nearest pair first (`nearest_first`).
        let at: Vec<(f32, f32)> = m.iter().map(|&k| (self.soldiers[k].x, self.soldiers[k].y)).collect();
        for (i, r) in nearest_first(&at, &places).into_iter().enumerate() {
            if let Some(r) = r {
                self.ranks[m[i]] = r as u16;
            }
        }
        if self.rules.steer {
            // Member i's walk to place r is far[i * n + r].
            let mut far = Vec::with_capacity(n * n);
            for &k in &m {
                let s = self.soldiers[k];
                far.extend(places.iter().map(|p| (s.x - p.0).hypot(s.y - p.1)));
            }
            let mut at: Vec<usize> = m.iter().map(|&k| self.ranks[k] as usize).collect();
            for _ in 0..UNCROSS {
                let mut swapped = false;
                for i in 0..n {
                    for j in i + 1..n {
                        let (ri, rj) = (at[i], at[j]);
                        if far[i * n + rj] + far[j * n + ri] < far[i * n + ri] + far[j * n + rj] - 1e-3 * sc {
                            at.swap(i, j);
                            swapped = true;
                        }
                    }
                }
                if !swapped {
                    break;
                }
            }
            for (i, &k) in m.iter().enumerate() {
                self.ranks[k] = at[i] as u16;
            }
        }
        self.ranked[q] = n as u16;
        self.squads[q].rank_at = centre;
        self.squads[q].rank_face = sq.shape_face();
        self.squads[q].rank_shape = (sq.formation, sq.spread, self.columns[q].on);
        self.squads[q].rank_pinch = sq.pinch as u16;
    }

    /// Whether squad `q`'s members need matching to their places again
    /// (`steer`): it gained or lost a member, changed formation, started or
    /// stopped funnelling, stands a different count abreast on narrow
    /// ground (`Squad::pinch`), or its line or column turned about 20
    /// degrees (`TURNED`) since (a blob and a ring never turn).
    fn rerank(&self, q: usize) -> bool {
        let sq = self.squads[q];
        let n = match &self.place_memo {
            Some((n, _)) => n[q] as usize,
            None => self.soldiers.iter().filter(|j| j.alive && j.squad as usize == q).count(),
        };
        // A line or a column sent another way: its places turn round it.
        let f = sq.shape_face();
        let turned = sq.formation.turns() && f.0 * sq.rank_face.0 + f.1 * sq.rank_face.1 < TURNED;
        self.ranked[q] as usize != n || sq.rank_shape != (sq.formation, sq.spread, self.columns[q].on) || sq.rank_pinch != sq.pinch as u16 || turned
    }

    /// **Which way a steered formation faces** (`Rules::steer_face`; owner
    /// 2026-12-03 22:05Z: "I would like to test out all three of your
    /// options to compare"). Steered, a blob, a line or a column turns its
    /// places toward where its guns face (aim) or the way it is steered
    /// (walk), wheeling round at `FACE_TURN` once it is `FACE_DEAD` off,
    /// its members keeping their places in it (`rank_face` turns with it,
    /// so `rerank` does not match them again as it wheels); further round
    /// than `FACE_FLIP` it takes the facing at once and is matched again.
    /// Walk gives the facing it had back once it is let go. Fixed (the
    /// rule from 2026-11-28 17:07Z) does nothing: only a drag or a send
    /// turns it. A ring never turns.
    ///
    /// The cursor once turned a line at once (till 2026-11-23), and the
    /// squad reshuffled as the mouse moved: matched again every 20 degrees,
    /// members traded places across the line. Wheeling keeps each in its
    /// file.
    pub(super) fn steer_face_turn(&mut self, q: usize, dt: f32) {
        let mode = self.rules.steer_face;
        let sq = self.squads[q];
        let steering = sq.steer != (0.0, 0.0);
        if !steering {
            // Let go, walk mode: the facing it had before.
            if let Some(f) = sq.steer_was {
                self.squads[q].steer_was = None;
                if mode == STEER_FACE_WALK && sq.formation.turns() {
                    self.squads[q].form_face = f;
                    self.squads[q].blob_face = f;
                }
            }
            return;
        }
        if !sq.formation.turns() || mode == STEER_FACE_FIXED {
            return;
        }
        let want = if mode == STEER_FACE_WALK { unit(sq.steer) } else { unit(sq.face) };
        let Some(want) = want else { return };
        let now = sq.shape_face();
        if mode == STEER_FACE_WALK && sq.steer_was.is_none() {
            self.squads[q].steer_was = Some(now);
        }
        let dot = now.0 * want.0 + now.1 * want.1;
        // A blob's rows look alike every 60 degrees, so it takes the new
        // facing and is matched to it again (`rerank`, nearest first: each
        // member moves less than a gap) rather than wheeling, which walks
        // its outer members round its rim.
        let to = if dot < FACE_FLIP || (sq.formation == Formation::Blob && dot < FACE_DEAD) {
            want
        } else if dot < FACE_DEAD {
            let cross = now.0 * want.1 - now.1 * want.0;
            let off = cross.atan2(dot);
            let turn = off.signum() * off.abs().min(FACE_TURN.to_radians() * dt);
            let (c, s) = (turn.cos(), turn.sin());
            let rot = |v: (f32, f32)| (v.0 * c - v.1 * s, v.0 * s + v.1 * c);
            // Its members keep their places as it wheels.
            let r = self.squads[q].rank_face;
            self.squads[q].rank_face = rot(r);
            rot(now)
        } else {
            return;
        };
        self.squads[q].form_face = to;
        self.squads[q].blob_face = to;
    }

    /// Where squad `q` stops when it is let go (WASD released, or another
    /// squad taken): round its anchor, where its formation already stands
    /// (`steer`), so nobody turns round. Round its middle, as before, the
    /// anchor (up to `LEAD` ahead) went back to it and the front of the
    /// squad turned and walked back.
    fn stop_point(&self, q: usize) -> Option<(f32, f32)> {
        if !self.rules.steer {
            return self.middle(q);
        }
        let Some(a) = self.squads[q].anchor else { return self.middle(q) };
        // As far on as its members take to stop at their fastest slowing
        // (`steer::RISE`), so they stop in their places instead of running
        // past them and walking back (review, 2026-11-16).
        let v = self.squads[q].vel;
        let k = v.0.hypot(v.1) * super::steer::RISE / (2.0 * self.rules.speed * self.s()).max(1e-6);
        let p = (a.0 + v.0 * k, a.1 + v.1 * k);
        Some(if self.standable(p.0, p.1) && self.walk_line(a, p) { p } else { a })
    }

    /// Up to `lead` fine cells from `from` toward `to` along a walkable way:
    /// straight if the line is open, else down `to`'s distance map, and
    /// never off standable ground from standable ground (`slide`).
    ///
    /// `sent`: the squad was sent to `to`, so the line must be open all the
    /// way there. Before 2026-11-14 the straight step was taken whenever
    /// the step itself was open: in a dead end facing the goal, such as the
    /// inside of the Fork's V wall with a crystal beyond it, the map's step
    /// back out and the straight step back in alternated, and a sent squad
    /// stood at the wall for good (the squad thread's film: parked at
    /// (258, 190) from 8 s on, 65 shots by 24 s; now round the wall by 12 s,
    /// 244 shots by 24 s). A steered squad keeps the step's own check: its
    /// `to` is 40 cells ahead and moves every step, so the whole line would
    /// build a walking map (15 ms at scale 2) each step it is not clear,
    /// and a player steering at a wall expects to walk up to it.
    ///
    /// `whole`: the line must be open all the way to `to` before it walks
    /// straight; a sent squad always, a steered one while it is on a
    /// walking map (it took one last step). With the step's check alone, a
    /// squad steered along a slanting wall stepped straight where the step
    /// was open and back up the map where it was not, and stood at the
    /// wall shuffling for good (pathfinding thread, 2026-11-20: planet 3,
    /// run seed 1795038793, 15 steered south-east from 12 s to the end,
    /// the anchor's two steps cancelling).
    fn guide(&mut self, from: (f32, f32), to: (f32, f32), lead: f32, sent: bool, whole: bool) -> (f32, f32) {
        self.guided = None;
        let d = (to.0 - from.0).hypot(to.1 - from.1);
        if d <= lead {
            return self.slide(from, to);
        }
        let straight = (from.0 + (to.0 - from.0) / d * lead, from.1 + (to.1 - from.1) / d * lead);
        if self.walk_line(from, if sent || whole { to } else { straight }) {
            return straight;
        }
        let (w, h) = self.world.size();
        let gi = cell(w, h, to);
        // A steered squad's `to` moves with it: a map to a point within
        // `STEER_NEAR` serves it. Half a lead, at first, was less than the
        // `to` moves each time the anchor does, so every move asked for a
        // new map and the anchor waited for it: a squad steered into rock
        // took 26 s to get round a bar at 1x against 13 s with whole maps,
        // and stood still 798 of 900 steps at 6x (technical review,
        // 2026-11-15; 13.6 and 16.4 s at 10 dish cells).
        let near = if sent { MAP_NEAR * self.s() } else { STEER_NEAR * self.s() };
        let Some(key) = self.map_for(gi, to, near) else {
            // Its map is being built (`pump_maps`): the anchor waits.
            self.map_waits += 1;
            return from;
        };
        self.guided = Some(key);
        let map = &self.paths.maps[&key].0;
        let Some(mut at) = onto_map(w, h, map, cell(w, h, from)) else {
            // The middle is on no walkable way to the point (it sits on a
            // crystal the squad stands round, or the point is in rock):
            // straight on, and each soldier finds its own way. Not into
            // rock or past the map's edge, though (`slide`): steered at the
            // edge or into rock, the anchor went straight in, got more than
            // `LEAD` ahead of soldiers who could not follow, and waited for
            // them for good, so the squad never moved again, whichever way
            // it was steered (owner's playtest, 2026-11-14: "my unit got
            // stuck and cannot move anymore"; 15 of 32 squads steered into
            // the edge or rock for 25 s on seeds 1-4).
            return self.slide(from, straight);
        };
        // A step's walk (`steer`): straight at the furthest cell of the way
        // in a straight walk (`ahead_on_map`), so the anchor goes at any
        // angle; through the cells' centres, below, it went in 45-degree
        // legs and its squad zig-zagged after it. Longer looks (the
        // funnel's) still go cell by cell.
        if self.rules.steer && lead <= 3.0 * self.s() {
            if let Some(t) = self.ahead_on_map(key, from) {
                let e = (t.0 - from.0).hypot(t.1 - from.1);
                if e > 1e-4 {
                    let f = (lead / e).min(1.0);
                    return self.slide(from, (from.0 + (t.0 - from.0) * f, from.1 + (t.1 - from.1) * f));
                }
            }
        }
        let map = &self.paths.maps[&key].0;
        // `lead` along the way, through the cells' centres: whole cells
        // ran the anchor a cell a step (full pace) whatever its squad's
        // slowest member could do, which only showed once a sent squad took
        // the map whenever its line was shut (2026-11-14).
        let (mut p, mut left) = (from, lead);
        for _ in 0..lead.ceil() as usize + 2 {
            let n = downhill(w, h, map, at, self.rules.corners);
            if n == at {
                break;
            }
            let c = ((n % w) as f32 + 0.5, (n / w) as f32 + 0.5);
            let dd = (c.0 - p.0).hypot(c.1 - p.1);
            if dd >= left {
                return (p.0 + (c.0 - p.0) / dd * left, p.1 + (c.1 - p.1) / dd * left);
            }
            (p, left, at) = (c, left - dd, n);
        }
        p
    }

    /// Where a squad steered `dir` (a unit vector) from anchor `a` heads,
    /// fine cells: `STEER_AHEAD` dish cells on, or if a soldier can't stand
    /// there, the furthest point short of it on the same line that one can.
    ///
    /// Before (to 2026-11-20) it was the point 40 cells on, wherever it
    /// fell. In rock, its walking map reached no ground (a map grows from
    /// its goal over open cells only), so the anchor slid along the grid
    /// alone, and at a rock's corner, steered diagonally past it, it stood
    /// for good with the way round in sight (pathfinding thread: planet 2,
    /// run seed 1795038793, a squad of 15 steered south-east from the
    /// landing stood at a bar's tip from 5 s to the end, 175 s).
    ///
    /// Pressed against rock with none of the line open (`steer_slide`), the
    /// way along the rock nearest the key, so a squad steered slantwise
    /// into rock slides along it. Before (to 2026-12-11) the point was then
    /// 40 cells inside the rock: no straight walk reached it and no built
    /// walking map served a goal that moved each step (`map_for` takes a
    /// near map only with a straight line between the goals, never true
    /// in rock), so the anchor asked for a new map every few steps and
    /// stood while each was built. Steered north-west along a wall it went
    /// at 0.25 of its open pace (`probe_steer_review`), and in the owner's
    /// play a squad of 26 steered into rock on planet 3 went at about a
    /// third of its pace for 4 s (playtest pathfinding review, 2026-12-11).
    pub(super) fn steer_point(&self, a: (f32, f32), dir: (f32, f32)) -> (f32, f32) {
        let sc = self.s();
        let at = |d: f32| (a.0 + dir.0 * d * sc, a.1 + dir.1 * d * sc);
        let mut d = STEER_AHEAD;
        while d > 0.0 {
            let p = at(d);
            if self.standable(p.0, p.1) {
                return p;
            }
            d -= 1.0;
        }
        self.steer_slide(a, dir).unwrap_or(at(STEER_AHEAD))
    }

    /// Where a squad at `a`, steered `dir` straight into rock, heads along
    /// it: down the open ray turned least from `dir` (15 to 75 degrees
    /// either way) that runs at least `SLIDE_MIN` dish cells from `a`, as
    /// far as it stays open (at most `STEER_AHEAD`). None when nothing is
    /// open that way, or when both sides open at the same turn about as far
    /// (steered square into a flat wall: it stands, as it did, rather than
    /// pick a side for the player).
    fn steer_slide(&self, a: (f32, f32), dir: (f32, f32)) -> Option<(f32, f32)> {
        let sc = self.s();
        let reach = |d2: (f32, f32)| {
            let mut d = 0.0;
            while d < STEER_AHEAD {
                let p = (a.0 + d2.0 * (d + 1.0) * sc, a.1 + d2.1 * (d + 1.0) * sc);
                if !self.standable(p.0, p.1) {
                    break;
                }
                d += 1.0;
            }
            d
        };
        for deg in [15.0f32, 30.0, 45.0, 60.0, 75.0] {
            let (s, c) = deg.to_radians().sin_cos();
            let turn = |sgn: f32| (dir.0 * c - sgn * dir.1 * s, sgn * dir.0 * s + dir.1 * c);
            let (l, r) = (turn(1.0), turn(-1.0));
            let (dl, dr) = (reach(l), reach(r));
            if dl.max(dr) < SLIDE_MIN {
                continue;
            }
            if (dl - dr).abs() < SLIDE_MIN {
                return None;
            }
            let (d2, d) = if dl > dr { (l, dl) } else { (r, dr) };
            return Some((a.0 + d2.0 * d * sc, a.1 + d2.1 * d * sc));
        }
        None
    }

    /// `to` if a soldier can stand there, else as far as it can go along
    /// one axis from `from` (as `walk` does), else `from`. From ground a
    /// soldier can't stand on, `to` as it is (the way out).
    fn slide(&self, from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
        // An axis that doesn't move is no way along: steered due east
        // into a wall, the north-south "slide" was the anchor's own point.
        let moves = |d: f32| d.abs() > 1e-4;
        if self.standable(to.0, to.1) || !self.standable(from.0, from.1) {
            to
        } else if moves(to.0 - from.0) && self.standable(to.0, from.1) {
            (to.0, from.1)
        } else if moves(to.1 - from.1) && self.standable(from.0, to.1) {
            (from.0, to.1)
        } else {
            // Into rock both ways along the grid (steered east into a wall
            // that slants down-left): along it, the step turned 45 degrees
            // either way, so it slides down the wall's face.
            // (Pathfinding thread, 2026-11-20.)
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let r = std::f32::consts::FRAC_1_SQRT_2;
            for sgn in [1.0, -1.0] {
                let t = (from.0 + (dx - sgn * dy) * r, from.1 + (dy + sgn * dx) * r);
                if self.standable(t.0, t.1) {
                    return t;
                }
            }
            from
        }
    }

    /// Whether each squad on an attack-move stands to fight this step
    /// (`Squad::holding`), from what its members read last frame. It
    /// stands when the walkers in reach of its members in contact
    /// (`Game::in_contact`: each one's aimed block, counted once however
    /// many aim at it, plus walkers touching them) reach `Rules::fight_hold`
    /// per living member, at least `FIGHT_LEAST`; or a mini-boss is in
    /// reach. Once standing it stands till they fall under half that, so
    /// it does not stutter at the line. Fewer, and it walks on and shoots
    /// them as it goes.
    ///
    /// Before (to 2026-11-19), every soldier with one walker in reach stood
    /// still; a squad is a few cells across and the gun reaches 24, so one
    /// walker stopped the whole squad (the owner's play, 11-19 16:55Z).
    pub(super) fn fight_turn(&mut self) {
        let hold = self.rules.fight_hold;
        let sc = self.s();
        for q in 0..self.squads.len() {
            let m = self.members(q);
            let fighting = self.squads[q].fight || m.iter().any(|&k| matches!(self.soldiers[k].order, Order::Fight(..)));
            if hold <= 0.0 || m.is_empty() || !fighting {
                self.squads[q].holding = false;
                continue;
            }
            let mut blocks: Vec<(i32, i32)> = Vec::new();
            let (mut seen, mut boss) = (0u32, false);
            for &k in &m {
                let s = self.soldiers[k];
                if matches!(s.order, Order::Fight(..)) && self.boss_aim(k).is_some() {
                    boss = true;
                }
                if !self.in_contact(k) {
                    continue;
                }
                seen += s.touching;
                if let Some(a) = s.aim {
                    // The engine's blocks are 4 x 4 dish cells.
                    let b = ((a.0 / (4.0 * sc)).floor() as i32, (a.1 / (4.0 * sc)).floor() as i32);
                    if !blocks.contains(&b) {
                        blocks.push(b);
                        seen += s.dense;
                    }
                }
            }
            // Per member on the attack-move, not per member: three of a
            // 30-soldier squad sent alone (the RTS round's per-soldier
            // orders, a cover squad) stand for 3 walkers, not 30 (review,
            // 2026-11-20).
            let fighters = m.iter().filter(|&&k| matches!(self.soldiers[k].order, Order::Fight(..))).count();
            let need = (hold * fighters as f32).max(FIGHT_LEAST);
            let need = if self.squads[q].holding { 0.5 * need } else { need };
            self.squads[q].holding = boss || seen as f32 >= need;
        }
    }

    /// Each squad's turn, before its soldiers walk: a steered or sent squad
    /// moves its anchor and orders its members to their places round it.
    /// Every squad's members are matched to their places first
    /// (`rank_squad`): round the anchor while it moves, round the point
    /// they all stand round while it rests.
    pub(super) fn squad_turn(&mut self, dt: f32) {
        // `place`'s counts once for the turn (`place_counts`): nothing here
        // changes who lives or which squad they are in but the queued order
        // a squad starts on arriving, after which they are counted again.
        // Counted at every call (each soldier's goal asks its place), the
        // rim spots alone were 800 x 800 counts a step with 800 soldiers
        // (2026-12-02).
        self.place_memo = self.place_counts();
        self.stand_memo_start();
        self.rim_spots();
        let sc = self.s();
        for q in self.live_squads() {
            let sq = self.squads[q];
            let Some(mid) = self.middle(q) else { continue };
            let steering = sq.steer != (0.0, 0.0);
            if !steering && sq.dest.is_none() {
                self.steer_face_turn(q, dt);
                self.squads[q].anchor = None;
                self.squads[q].vel = (0.0, 0.0);
                self.squads[q].map = None;
                self.funnel_stop(q);
                // Squeezed on its way (`squeeze_turn`): opens up to its own
                // spread where it stands.
                if self.squads[q].squeeze > 0.0 {
                    let next = self.squads[q].squeeze + WIDEN * dt;
                    self.squads[q].squeeze = if next >= self.spread_own(q) - 1e-4 { 0.0 } else { next };
                    // Opened up: its places past rock at its own spread
                    // (`rest_pick`), as the ghost showed them.
                    if self.squads[q].squeeze == 0.0 {
                        self.squads[q].rank_at = (f32::NAN, f32::NAN);
                    }
                }
                // Cut to fewer abreast on its way (`pinch_turn`): its horns
                // come out again where it stands.
                if self.squads[q].pinch > 0.0 {
                    let n = self.members(q).len();
                    let own = self.lay_x(q, n, self.spread_own(q)).per as f32;
                    let next = self.squads[q].pinch + PINCH_OPEN * dt;
                    self.squads[q].pinch = if next >= own - 1e-4 { 0.0 } else { next };
                    if self.squads[q].pinch == 0.0 {
                        self.squads[q].rank_at = (f32::NAN, f32::NAN);
                    }
                }
                // At rest: round the point every member was last sent to.
                let m = self.members(q);
                if let Some(&k0) = m.first() {
                    if let o @ (Order::Move(x, y) | Order::Fight(x, y)) = self.soldiers[k0].order {
                        let moved = (sq.rank_at.0 - x).hypot(sq.rank_at.1 - y) > 0.5 * sc || sq.rank_at.0.is_nan();
                        // Jammed short of its places: matched again once a
                        // second, so a member held off its own place by
                        // others standing in the way takes a free one near
                        // it. The blob's even rows (`hex_place`) leave no
                        // slack between places, and a squad of 40 on planet
                        // 8 (seed 1) shuffled 32 s after arriving, members
                        // 2 to 7 cells off places they couldn't reach,
                        // against under 10 s with the spiral's loose places.
                        // Alone this did not fix it (the cause was places
                        // inside the crystal sharing one point); `blob_pick`
                        // did, and this stays for walls and other jams.
                        let beat = self.world.ticks() % (self.rules.tps.max(1) as u64) < (self.rules.frame_ticks.max(1) as u64);
                        let jammed = || m.iter().any(|&k| self.goal(k).is_some_and(|p| (p.0 - self.soldiers[k].x).hypot(p.1 - self.soldiers[k].y) > self.gap() * sc));
                        if m.iter().all(|&k| self.soldiers[k].order == o) && (!self.rules.steer || moved || self.rerank(q) || (beat && jammed())) {
                            self.rank_squad(q, (x, y));
                        }
                    }
                }
                continue;
            }
            // Never round a crystal's middle (`Rules::crystal_solid`): a
            // formation there stands round its rim, every soldier on its
            // own side, 10 cells wide. Just past the near rim instead; a
            // ring, once there, stands round the whole crystal
            // (`Game::ring_round`).
            if let Some(d) = sq.dest.filter(|_| sq.round.is_none()) {
                self.squads[q].round = self.round_at(d);
            }
            if let Some(d) = sq.dest.filter(|&d| self.solid_at(d).is_some()) {
                self.squads[q].dest = Some(self.rim(d, sq.anchor.unwrap_or(mid)));
            }
            // A dest in rock or a wall (a right click on one) is the nearest
            // ground, or the anchor would wait at the rock's edge for good.
            if let Some(d) = self.squads[q].dest.filter(|&d| !self.ground(d.0, d.1)) {
                self.squads[q].dest = Some(self.nearest_standable(d, GOAL_SEARCH * sc).unwrap_or(mid));
            }
            let sq = self.squads[q];
            let at = sq.anchor.unwrap_or(mid);
            let at = if self.solid_at(at).is_some() { self.rim(at, mid) } else { at };
            // An anchor off the ground (an old save, rock grown round it)
            // comes back to the nearest ground, or to the middle.
            let at = if self.ground(at.0, at.1) { at } else { self.nearest_standable(at, GOAL_SEARCH * sc).unwrap_or(mid) };
            // Steered back the way it came in a column: the column turns
            // about, its tail its head (`column_about`).
            let at = if steering { self.column_about(q, at, sq.steer).unwrap_or(at) } else { at };
            // Steered, its places turn where it aims or walks
            // (`Rules::steer_face`).
            self.steer_face_turn(q, dt);
            let sq = self.squads[q];
            // Waits for the squad once it is the lead ahead of its middle,
            // but never to come back toward it: a squad pressed against
            // rock and steered away goes (before the bug sweep, 2026-11-14,
            // an anchor that ahead never moved again).
            // Measured from where the anchor stands when every member is in
            // its place, not from the members' middle: a wedge or a line
            // stands behind its anchor, so its middle sits a few cells back
            // even at rest. Measured from the middle, a big wedge (8 or more)
            // was "ahead" while it stood in its places and never moved again,
            // and a sent wedge never arrived (bug sweep, 2026-11-14: seed 4's
            // wedge stood 4.1 cells from its middle, the lead 4, for good).
            // (`steer_short` below comes with it: the same anchor, and
            // nothing between moves a soldier or changes a place.)
            let (rest, short) = if self.rules.steer && !self.columns[q].on {
                let (r, s) = self.steer_rest_short(q, at);
                (r, Some(s))
            } else {
                (self.shape_off(q, at), None)
            };
            let mid = (mid.0 - rest.0, mid.1 - rest.1);
            let gap = |p: (f32, f32)| (p.0 - mid.0).hypot(p.1 - mid.1);
            // A funnelling squad's head (`funnel`) waits only for the
            // front of its queue: its places reach back along the way it
            // came, and the middle of a squad queuing at a door lags its
            // places' middle by more than the lead while it all goes well.
            // Measured from the middle, the head stood at the mouth of the
            // door until the squad had squeezed up behind it (door 6 cells
            // wide, 24 soldiers: 0.6 s still at the mouth).
            let ahead = if self.columns[q].on {
                self.members(q).iter().map(|&k| (self.soldiers[k].x - at.0).hypot(self.soldiers[k].y - at.1)).fold(f32::MAX, f32::min) > LEAD * sc
            } else {
                gap(at) > LEAD * sc
            };
            // In a column, `Rules::column_pace` (a soldier's full speed): a
            // file through a cave's one-wide passage went at the head's
            // `PACE` (owner 2026-12-12 06:12Z, `cave_tests`).
            let pace = if self.columns[q].on { self.rules.column_pace } else { PACE };
            let step = self.rules.speed * sc * dt * pace * self.group_pace(q);
            // Standing to fight (`fight_turn`): the anchor waits, and the
            // members not in reach close up round it.
            let step = if sq.holding && sq.fight && !steering { 0.0 } else { step };
            // Sent (`steer`): it slows into its goal over `EASE` seconds'
            // walk, down to 0.3 of a soldier's speed, so its members
            // slow with it; stopping dead, they ran on past their places
            // and walked back (review, 2026-11-16).
            let step = match sq.dest.filter(|_| self.rules.steer && !steering) {
                Some(d) => step.min(((d.0 - at.0).hypot(d.1 - at.1) / super::steer::EASE).max(0.3 * self.rules.speed * sc) * dt),
                None => step,
            };
            // On a plain move, round fire (`fireway.rs`).
            let via = match sq.dest {
                Some(d) if !steering && !sq.fight => self.fire_via(q, at, d),
                _ => {
                    self.drop_via(q);
                    None
                }
            };
            let target = if steering { self.steer_point(at, sq.steer) } else { via.or(sq.dest).unwrap_or(at) };
            // A steered squad that took its walking map last step keeps to
            // it until the whole line to where it heads is open (`guide`).
            let whole = !steering || sq.map.is_some();
            // Up a hill slower, as its members walk (`Game::climb`), so
            // the squad slows as one. Not quicker down it: an anchor past
            // `PACE` left its members too little speed in hand to keep
            // their places (each is quicker downhill on its own), and a
            // squad of 40 sent across planet 8's slopes was still shuffling
            // 31 s after it arrived, against under 10 s on level ground.
            let step = step * self.climb(at, (target.0 - at.0, target.1 - at.1)).min(1.0);
            let a = if step > 0.0 { self.guide(at, target, step, !steering, whole) } else { at };
            let map = self.guided;
            let a = if self.rules.steer {
                // Eases off as the squad falls behind instead of stopping
                // dead at `LEAD` (the squad walked, stood, walked: its
                // members' steps showed it as a beat), full pace up to half
                // the lead and still at one and a half; never held back
                // from coming toward its middle. Funnelling, behind is its
                // nearest member's distance, as `ahead` has it.
                // Members that have all but stopped (jammed, or held by
                // rock) are not waited for: it goes on at half pace and
                // they follow it. Funnelling too: a squad of 8 in a cup of
                // walls stood in a column for good, its head waiting on
                // members held up behind ones standing in their places
                // (`a_squad_sent_past_a_dead_end_goes_round_it`, seed 4).
                // Not funnelling, the middle's lag or the members' mean
                // distance from where they head, whichever is more
                // (`steer_short`): a squad's middle can keep up while its
                // members are strung out round another squad, and without
                // it two squads of 200 crossing never arrived (26 s, both
                // seeds; with it 22 and 24 s).
                let behind = if self.columns[q].on { self.members(q).iter().map(|&k| (self.soldiers[k].x - at.0).hypot(self.soldiers[k].y - at.1)).fold(f32::MAX, f32::min) } else { gap(at).max(short.unwrap_or_else(|| self.steer_short(q, at))) };
                let f = ((1.5 * LEAD * sc - behind) / (LEAD * sc)).clamp(0.0, 1.0);
                let f = if self.squad_speed(q) < STOOD { f.max(0.5) } else { f };
                if gap(a) >= gap(at) - 1e-3 { (at.0 + (a.0 - at.0) * f, at.1 + (a.1 - at.1) * f) } else { a }
            } else if ahead && gap(a) >= gap(at) - 1e-3 {
                at
            } else {
                a
            };
            // Narrow ground ahead: a column (`funnel`). Looks a formation's
            // half width and a gap along the way, and starts the column at
            // the squad's front (its furthest member along the way).
            let a = if self.rules.funnel && step > 0.0 && !(sq.deploy && sq.dest.is_some() && !steering) {
                let look = (self.formation_width(q) + self.gap()) * sc;
                let far = self.guide(at, target, look, !steering, whole);
                let dir = unit((far.0 - at.0, far.1 - at.1)).unwrap_or(sq.face);
                // Narrower ground first narrows the spread (`squeeze_turn`),
                // so the funnel below sees the squeezed formation's width
                // and makes a column only where the tightest won't fit. A
                // column keeps the width it went in with; in it or out of
                // it, the spread opens up again only once the gap is
                // behind the whole squad (`clear_of_gap`). Before
                // (2026-11-28), a squeezed column kept its tightest width
                // to the end and so ended only once every member stood that
                // close to the anchor: on planet 1 (seed 2) wide squads
                // walked most of the way past the door as a column. And a
                // squad whose column ended at a door's mouth opened up with
                // its tail still in the door, which could knot the tail
                // there for seconds (24 wide soldiers through the long
                // door: 11 s, or 19 s on a hair's difference). Opening up
                // in any column, tried first, ended columns with the tail
                // still in a long door (19 s each time).
                // A line's or an arc's count abreast (`pinch_turn`) the
                // same: no fewer in a column, no more till it is clear.
                let was = self.squads[q].squeeze;
                let (pinch_was, n) = (self.squads[q].pinch, self.members(q).len());
                let now = self.spread_now(q);
                let per_now = self.lay(q, n).per;
                self.squeeze_turn(q, [at, a, far], dir, dt);
                let next = self.spread_now(q);
                if (self.columns[q].on && next < now) || (next > now + 1e-6 && !self.clear_of_gap(q, dir)) {
                    self.squads[q].squeeze = was;
                }
                let per_next = self.lay(q, n).per;
                if (self.columns[q].on && per_next < per_now) || (per_next > per_now && !self.clear_of_gap(q, dir)) {
                    self.squads[q].pinch = pinch_was;
                }
                let lead = self.members(q).iter().map(|&k| (self.soldiers[k].x - at.0) * dir.0 + (self.soldiers[k].y - at.1) * dir.1).fold(0.0, f32::max);
                let front = if self.columns[q].on || lead <= 0.0 { a } else { self.guide(at, target, lead.min(look), !steering, whole) };
                self.funnel(q, at, a, far, front)
            } else {
                a
            };
            // Forms up over the last stretch (owner 2026-11-30 17:24Z: "get to
            // the location and then moving into position ... is a bit
            // awkward if they are moving into a front line position"): once
            // the point is within the formation's own width of its anchor
            // (at least `FORM_NEAR` cells), on open ground (not squeezed, no
            // column), a drag's facing held for the walk (`end_face`) takes
            // now, so the ranks turn and fill in as it closes in. Taken on
            // arrival only, a line walked up, stopped, then wheeled about.
            // Not earlier: a line turned across its way walks as a wall,
            // and the squeeze and the funnel measure it so (the review of
            // 2026-11-29, `end_face`). Only where nine in ten of its places
            // there stand on open ground: then it leaves a column or a
            // squeeze for its full shape and walks the rest unfunnelled
            // (`Squad::deploy`). A line walked up as a file (its width
            // across the way tripped the funnel) and spread out once it stood.
            if let (Some(d), Some(f)) = (sq.dest.filter(|_| !steering), self.squads[q].end_face) {
                let near = (0.5 * self.formation_width(q)).clamp(FORM_NEAR, FORM_FAR) * sc;
                if (d.0 - a.0).hypot(d.1 - a.1) < near {
                    let n = self.members(q).len();
                    // Its own count abreast, not one narrow ground cut
                    // (`pinch_turn`): it stands in that.
                    let (shape, per, gap) = (self.squads[q].formation, self.lay_x(q, n, self.spread_own(q)), self.form_gap(q));
                    let open = (0..n)
                        .map(|r| shape.offset_facing_per(r, n, per, gap, f))
                        .filter(|o| self.standable(d.0 + o.0 * sc, d.1 + o.1 * sc))
                        .count();
                    if open * 10 >= n * 9 {
                        let sq = &mut self.squads[q];
                        sq.end_face = None;
                        sq.form_face = f;
                        sq.blob_face = f;
                        sq.deploy = true;
                        sq.squeeze = 0.0;
                        sq.pinch = 0.0;
                        self.funnel_stop(q);
                    }
                }
            }
            if let Some(d) = sq.dest.filter(|_| !steering) {
                // Arrived once its members stand round it, or (`steer`) have
                // all but stopped: a squad round a crystal's rim, packed
                // against itself, never stood at its formation's middle
                // and waited for good (planet 8, 40 soldiers).
                let stood = self.rules.steer && self.squad_speed(q) < STOOD;
                if (d.0 - a.0).hypot(d.1 - a.1) < 1e-3 && (gap(d) <= 2.0 * sc || stood) {
                    // Arrived: the members keep their places round it, or
                    // it starts what it has queued. A ring at a crystal
                    // is matched again to its places round the crystal,
                    // and a blob to its rows round rock (`blob_pick`).
                    self.squads[q].dest = None;
                    self.squads[q].deploy = false;
                    self.funnel_stop(q);
                    if self.ring_round(q, d).is_some() || self.rests(q) {
                        self.squads[q].rank_at = (f32::NAN, f32::NAN);
                    }
                    // A drag's facing, held for the walk: it turns now, and
                    // standing, it is matched to the turned places
                    // (`rerank`, uncrossed by `rank_squad`).
                    if let Some(f) = self.squads[q].end_face.take() {
                        self.squads[q].form_face = f;
                        self.squads[q].blob_face = f;
                    }
                    self.squad_next(q);
                    self.place_memo = self.place_counts();
                    self.stand_memo_start();
                    continue;
                }
            }
            let started = sq.anchor.is_none();
            self.squads[q].anchor = Some(a);
            self.squads[q].vel = if started { (0.0, 0.0) } else { ((a.0 - at.0) / dt, (a.1 - at.1) / dt) };
            self.squads[q].map = map;
            // Facing: the controlled squad faces the cursor (`Cmd::Face`);
            // a steered or sent one faces where it goes unless it is
            // volleying.
            if sq.fire.is_none() && Some(q) != self.active {
                if let Some(f) = unit((a.0 - at.0, a.1 - at.1)) {
                    self.squads[q].face = f;
                }
            }
            // In a column (`funnel`) each keeps its place in the queue for
            // a second at a time: matched again every step, as before
            // 2026-11-28, members traded places 25 to 57 times each on one
            // walk across planet 1 or 8 (squads of 12 to 40), the shuffle
            // the owner saw. Never matched again till it left the column,
            // a squad of 40 that queued round rock on planet 8 (seed 1)
            // took 30 s to settle after arriving, against under 10.
            // Without `Rules::squeeze` it matches every step, as before.
            let beat = self.world.ticks() % (self.rules.tps.max(1) as u64) < (self.rules.frame_ticks.max(1) as u64);
            let col_rank = self.columns[q].on && (!self.rules.squeeze || beat);
            if !self.rules.steer || started || col_rank || self.rerank(q) {
                self.rank_squad(q, a);
            }
            // The match moves with the anchor: once there, the squad isn't
            // matched again round its goal as if it came from where it
            // set out (a line of 40 swapped places on arriving and walked
            // back 0.28 cells each, 3.7 s to stand).
            if self.rules.steer {
                self.squads[q].rank_at = a;
            }
            let o = if sq.fight && !steering { Order::Fight(a.0, a.1) } else { Order::Move(a.0, a.1) };
            // Moving as one, nobody works.
            self.squads[q].work = None;
            for k in self.members(q) {
                let s = &mut self.soldiers[k];
                s.order = o;
                // Steering drops what was queued; a squad sent somewhere
                // keeps it (Shift + a build while it walks: the build comes
                // once it is there; `Cmd::SquadOrder` drops the old queue).
                if steering {
                    s.queued = 0;
                }
                s.homing = false;
            }
        }
        self.place_memo = None;
        self.stand_memo_stop();
    }

    /// How far squad `q`'s middle stands from an anchor at `at` once every
    /// member is in its place (`Game::place_at`), fine cells. About zero
    /// for a blob or a ring; a wedge or a line stands behind its anchor. A
    /// place in rock or past a wall is the anchor itself, as its member's
    /// order is: the formation's own places alone (tried first) froze a
    /// wedge walking round rock with places in it (seed 3, 2 s).
    pub(super) fn shape_off(&self, q: usize, at: (f32, f32)) -> (f32, f32) {
        let m = self.members(q);
        if m.is_empty() {
            return (0.0, 0.0);
        }
        let (x, y) = m.iter().map(|&k| self.place_at(k, at)).fold((0.0, 0.0), |a, p| (a.0 + p.0 - at.0, a.1 + p.1 - at.1));
        (x / m.len() as f32, y / m.len() as f32)
    }

    /// The pace of squad `q` while it moves as one: its slowest member's
    /// wade (`Game::wade`), not counting those left past `STRAY`.
    pub(super) fn pace(&self, q: usize) -> f32 {
        let Some(mid) = self.middle(q) else { return 1.0 };
        let stray = self.stray(q);
        self.members(q).into_iter().filter(|&j| (self.soldiers[j].x - mid.0).hypot(self.soldiers[j].y - mid.1) <= stray).map(|j| self.wade(j)).fold(1.0, f32::min)
    }

    /// Whether soldier `k` fires a volley shot this step, and at what:
    /// its squad's point, once its own clock is up.
    pub(super) fn volley(&self, k: usize, t: u64) -> Option<(f32, f32)> {
        let s = &self.soldiers[k];
        self.squads[s.squad as usize].fire.filter(|_| s.ready <= t)
    }

    /// How many whole ticks either side of gap `gap` one soldier's waits
    /// spread (`Rules::shot_spread`): at least one while it is on, so a
    /// fast gun still falls out of step, and never the whole gap.
    fn spread_ticks(&self, gap: u64) -> u64 {
        let sp = self.rules.shot_spread.max(0.0);
        if sp <= 0.0 || gap < 2 {
            return 0;
        }
        ((gap as f32 * sp).round() as u64).max(1).min(gap - 1)
    }

    /// A roll for soldier `k` at tick `t`, steady for a replay: a hash,
    /// not `Game::rng`, so spreading the shots moves no other roll.
    fn shot_roll(k: usize, t: u64, salt: u64) -> u64 {
        let mut z = (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ t.wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ salt;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Whether soldier `k` (of squad `q`), about to fire at tick `t`, holds
    /// its first shot a little instead: one that stood idle a whole gap
    /// waits 0 to `spread_ticks` ticks, its own roll, so the members of a
    /// squad that see slime on one step, or are told to fire on one, open
    /// up one after another. At most a quarter gap once an engagement;
    /// every shot after keeps the gun's mean gap (`shot_done`).
    pub(super) fn shot_wait(&mut self, k: usize, q: usize, t: u64) -> bool {
        let gap = self.shot_gap(q);
        let s = &self.soldiers[k];
        // `ready` 0: it has never fired (a new soldier, a new game).
        if s.ready > 0 && t < s.ready + gap {
            return false;
        }
        let d = self.spread_ticks(gap);
        let wait = if d > 0 { Self::shot_roll(k, t, 0x5EED) % (d + 1) } else { 0 };
        if wait == 0 {
            return false;
        }
        self.soldiers[k].ready = t + wait;
        true
    }

    /// After soldier `k` of squad `q` fires at tick `t`: when it may fire
    /// next. Its gap give or take `spread_ticks`, each whole tick in that
    /// span as likely, so the mean is the gap and the damage a second is
    /// the gun's. A volley keeps its beat (a gap that is not whole frames
    /// would otherwise round every wait up) unless it fell behind; free
    /// fire waits from the shot, as it always has.
    ///
    /// The gap is the exact one (`shot_gap_f`) dithered to whole ticks
    /// (`dither_ticks`), not rounded: until 12-01 it was rounded, so on a
    /// gap of 2 to 4 ticks (a carbine, a Rate card, strike past the cap) a
    /// level of Faster trigger (x0.85) often rounded back to the same
    /// ticks and bought nothing (the owner, 12-01: "it says DPS same").
    pub(super) fn shot_done(&mut self, k: usize, q: usize, t: u64) {
        let gap = self.dither_ticks(self.shot_gap_f(q), k as u64, t);
        let d = self.spread_ticks(gap);
        let wait = gap - d + if d > 0 { Self::shot_roll(k, t, 0x5407) % (2 * d + 1) } else { 0 };
        let s = &self.soldiers[k];
        let beat = s.ready + wait;
        self.soldiers[k].ready = if self.squads[q].fire.is_some() && beat > t { beat } else { t + wait };
    }

    /// `ticks` (a gap, at least 1) as a whole number of ticks whose mean
    /// is `ticks`: its floor, plus one with the chance of its fraction, by
    /// a roll steady for a replay (`shot_roll` of `who` at `t`). So every
    /// cut to a gap counts on average, however short the gap (12-01).
    pub(super) fn dither_ticks(&self, ticks: f32, who: u64, t: u64) -> u64 {
        let ticks = ticks.max(1.0);
        let whole = ticks.floor();
        let frac = ticks - whole;
        let roll = (Self::shot_roll(who as usize, t, 0xD17E) >> 40) as f32 / (1u64 << 24) as f32;
        whole as u64 + u64::from(roll < frac)
    }

    /// Ticks between squad `q`'s shots: its gun's (`Gun::rate`; the
    /// standard rifle's is `Rules::shot_every`), the controlled squad's
    /// `LeadRules::rate` times as often.
    pub(super) fn shot_gap(&self, q: usize) -> u64 {
        (self.shot_gap_f(q).round() as u64).max(1)
    }

    /// `shot_gap` before it is made whole ticks: what `shot_done` dithers.
    pub(super) fn shot_gap_f(&self, q: usize) -> f32 {
        let every = self.gun(q).every() / self.edge(q, self.rules.lead.rate).max(0.01);
        // The rounds' `Rate` cards (11-14): x (1 + rate_card) a card.
        let every = every / (1.0 + self.rules.rate_card * self.mods(q).rate as f32).max(0.01);
        // Strike past the engines' cap fires faster instead (2026-11-20,
        // Direction): the controlled squad's strike is 2.5 x 2 x 1.4 = 7,
        // `squad::R_MAX` already, so the shop's Heavier shots (x1.2 a level)
        // bought it nothing (strategy bots, planet 2 map 3: identical games
        // with and without). The area it would have struck comes back as
        // shots: (wanted / cap) squared times as often. Raising the cap was
        // rejected: it is the GPU's 15 x 15 box a shot.
        let every = every / self.strike_over(q);
        (every * self.rules.tps as f32).max(1.0)
    }

    /// Strike radius squad `q`'s shots would have with no cap, fine cells.
    fn strike_want(&self, q: usize) -> f32 {
        let lead = self.edge(q, self.rules.lead.strike);
        let hot = if self.squads[q].fire.is_some() { 1.0 + self.rules.lead.focus_strike.max(0.0) * self.squads[q].heat } else { 1.0 };
        self.rules.strike * self.s() * lead * hot
    }

    /// The lead's edge `full` (a rate or strike factor) as squad `q` has
    /// it now: all of it while it leads and holds fire, `LeadRules::auto`
    /// of it otherwise (owner 2026-12-03, `LeadRules`).
    ///
    /// **Every squad on auto has the commanded squad's auto edge** (owner
    /// 2026-12-04 08:05Z: "Un-selected squads should have the same
    /// firepower as selected auto aim. That is just the baseline now").
    /// Until then a squad not led fired with no edge at all (x1, x1), so
    /// switching squads changed a squad's firepower; only aiming does now.
    pub fn edge(&self, q: usize, full: f32) -> f32 {
        if self.leads(q) && self.squads[q].fire.is_some() {
            full
        } else {
            1.0 + (full - 1.0) * self.rules.lead.auto.clamp(0.0, 1.0)
        }
    }

    /// Slime squad `q`'s volley shots bore through past the first: held
    /// fire's own (`LeadRules::pierce`, while it leads), and its focus
    /// heat's (`LeadRules::focus_pierce`): 0 cold, in whole steps as it
    /// heats, all of it at full.
    pub fn focus_pierce(&self, q: usize) -> u8 {
        let sq = &self.squads[q];
        if sq.fire.is_none() {
            return 0;
        }
        let base = if self.leads(q) { self.rules.lead.pierce.max(0.0).round() } else { 0.0 };
        let most = self.rules.lead.focus_pierce.max(0.0);
        let hot = if most > 0.0 { (sq.heat * (most + 1.0)).floor().min(most) } else { 0.0 };
        (base + hot) as u8
    }

    /// How far squad `q`'s volley flies, times its gun's reach: held
    /// fire's `LeadRules::range` while it leads, else 1.
    pub fn volley_range(&self, q: usize) -> f32 {
        if self.squads[q].fire.is_some() && self.leads(q) {
            self.rules.lead.range.max(0.1)
        } else {
            1.0
        }
    }

    /// Where a bot that holds fire at `at` should hold it for squad `q`:
    /// nowhere once its heat is past `BOT_HOT`, so it lets go and cools
    /// before the jam (12-03: the run bot and the hands volley at the
    /// heaviest slime every frame, and held on it they jammed every 8 s).
    pub fn cool(&self, q: usize, at: Option<(f32, f32)>) -> Option<(f32, f32)> {
        at.filter(|_| self.squads[q].heat < BOT_HOT)
    }

    /// Whether squad `q`'s guns are jammed from full heat: it fires
    /// nothing, held or auto.
    pub fn jammed(&self, q: usize) -> bool {
        self.squads[q].jam > 0.0
    }

    /// Focus heat for every squad, a step of `dt` game seconds
    /// (`LeadRules`): a volley held within `focus_r` of where its heat
    /// began builds it; at full the guns jam; otherwise it cools, and an
    /// aim moved off its spot starts a new one there.
    pub(super) fn focus_turn(&mut self, dt: f32) {
        let r = self.rules.lead;
        let reach = r.focus_r.max(0.0) * self.s();
        for sq in &mut self.squads {
            if sq.jam > 0.0 {
                sq.jam = (sq.jam - dt).max(0.0);
                sq.heat = (sq.heat - dt / r.focus_cool.max(0.01)).max(0.0);
                if sq.jam <= 0.0 {
                    sq.heat = 0.0;
                }
                sq.focus = None;
                continue;
            }
            // `focus_r` 0: the heat builds whenever fire is held, wherever
            // it is aimed (owner 2026-12-04: "The overheat bar, doesn't go
            // up consistently while shooting"). Until then it built only
            // with the aim within 8 cells of where it began; his 16:05Z
            // log (planet 1) swept the aim 10 to 40 cells a second while
            // tracking slime, so the bar climbed, sagged and restarted
            // with no rule he could see. A reach above 0 brings the spot
            // rule back (`set=focus_r=8`).
            let on_spot = match (sq.fire, sq.focus) {
                (Some(_), _) if r.focus_r <= 0.0 => true,
                (Some(p), Some(f)) => (p.0 - f.0).hypot(p.1 - f.1) <= reach,
                _ => false,
            };
            if r.focus_secs > 0.0 && on_spot {
                sq.heat = (sq.heat + dt / r.focus_secs).min(1.0);
                if sq.heat >= 1.0 && r.focus_jam > 0.0 {
                    sq.jam = r.focus_jam;
                    sq.focus = None;
                }
            } else {
                sq.heat = (sq.heat - dt / r.focus_cool.max(0.01)).max(0.0);
                sq.focus = sq.fire;
            }
        }
    }

    /// How many times the capped strike's area squad `q`'s strike wants
    /// (1 at or under `squad::R_MAX`): its shots come that much faster.
    pub(super) fn strike_over(&self, q: usize) -> f32 {
        (self.strike_want(q) / squad::R_MAX).max(1.0).powi(2)
    }

    /// Strike radius of squad `q`'s shots, fine cells.
    pub(super) fn strike_of(&self, q: usize) -> f32 {
        self.strike_want(q).min(squad::R_MAX)
    }

    /// Applies a squad command (`Game::apply`). True if it took effect.
    /// Moving, ordering, firing and facing a linked squad does the same to
    /// every squad linked with it: a move sends each to the point offset by
    /// where it stands in the link, so the link arrives as it walked.
    /// The squads commanded as one with `q` (`Game::linked`), each with how
    /// far from point `to` a move there sends it (`squad_cmd`), fine cells:
    /// **side by side** across facing `face` (a unit vector; None, the way
    /// the group is sent from its middle), each squad as wide as its own
    /// formation at spread `x` (None, each its own spread; a drag sets one
    /// for all) with `LAY_GAP` gaps between, in the order they stand across
    /// that facing now, so none crosses another on the way. None for a squad
    /// with no one left; one squad alone, (0, 0).
    ///
    /// Before 2026-11-29 each kept where it stood from the group's middle,
    /// capped at 6 dish cells a squad past the first (`BAND_SPREAD`), and
    /// neither a drag's spread nor its facing touched it: two tight blobs of
    /// 24 (13 cells across) landed 12 cells apart, on top of each other, and
    /// wider ones worse (the formation review, both reviewers).
    pub fn link_offsets(&self, q: usize, to: (f32, f32), x: Option<f32>, face: Option<(f32, f32)>) -> Vec<(usize, Option<(f32, f32)>)> {
        let group = self.linked(q);
        if group.len() < 2 {
            return group.into_iter().map(|r| (r, Some((0.0, 0.0)))).collect();
        }
        let sc = self.s();
        let mids: Vec<Option<(f32, f32)>> = group.iter().map(|&r| self.middle(r)).collect();
        let at = mids.iter().flatten().fold((0.0f32, 0.0f32, 0.0f32), |a, m| (a.0 + m.0, a.1 + m.1, a.2 + 1.0));
        let centre = (at.0 / at.2.max(1.0), at.1 / at.2.max(1.0));
        let face = face.and_then(unit).or_else(|| unit((to.0 - centre.0, to.1 - centre.1))).unwrap_or(self.squads[q].form_face);
        let across = (-face.1, face.0);
        // Each live squad's half width across the facing, fine cells
        // (`Formation::half_width`: a blob's or a ring's furthest place, a
        // line's or a column's to either side).
        let half = |r: usize| {
            let n = self.members(r).len();
            let spread = x.unwrap_or_else(|| self.spread_own(r)).clamp(SPREADS[0], SPREAD_MOST);
            let f = self.squads[r].formation;
            // An arc as it will stand (`Game::lay`), its bend its own.
            let w = if f == Formation::Arc { f.half_width_per(n, self.lay_x(r, n, spread)) } else { f.half_width(n) };
            w * self.gap() * spread * sc
        };
        let mut row: Vec<(usize, f32, f32)> = group
            .iter()
            .zip(&mids)
            .filter_map(|(&r, m)| m.map(|m| (r, (m.0 - centre.0) * across.0 + (m.1 - centre.1) * across.1, half(r))))
            .collect();
        // Left to right across the facing as they stand; a tie by id, so a
        // replay lays them out the same.
        row.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        let between = LAY_GAP * self.gap() * sc;
        let wide = row.iter().map(|r| 2.0 * r.2).sum::<f32>() + between * (row.len().max(1) - 1) as f32;
        let mut put = Vec::with_capacity(row.len());
        let mut edge = -wide / 2.0;
        for &(r, _, h) in &row {
            let c = edge + h;
            put.push((r, (across.0 * c, across.1 * c)));
            edge += 2.0 * h + between;
        }
        group.into_iter().map(|r| (r, put.iter().find(|p| p.0 == r).map(|p| p.1))).collect()
    }

    /// The pace share squad `q`'s anchor walks at, moving with others
    /// (`Game::linked`) to their places side by side (`link_offsets`): the
    /// slowest one's wade (`Game::pace`), and slower still for a squad with
    /// less of the way left than the one with most, so they arrive together
    /// (the formation review, 2026-11-29: each walked at its own pace and the
    /// group came in staggered). 1 for a squad on its own or steered.
    pub(super) fn group_pace(&self, q: usize) -> f32 {
        let own = self.pace(q);
        let group = self.linked(q);
        if group.len() < 2 || self.squads[q].steer != (0.0, 0.0) {
            return own;
        }
        let left = |r: usize| {
            let sq = &self.squads[r];
            let at = sq.anchor.or_else(|| self.middle(r))?;
            sq.dest.filter(|_| sq.steer == (0.0, 0.0)).map(|d| (d.0 - at.0).hypot(d.1 - at.1))
        };
        let Some(mine) = left(q) else { return own };
        let (mut slow, mut most) = (own, mine);
        for &r in &group {
            if r != q {
                if let Some(l) = left(r) {
                    slow = slow.min(self.pace(r));
                    most = most.max(l);
                }
            }
        }
        // Never under `GROUP_LEAST`: a squad nearly there still closes in,
        // and one whose way round rock is far longer than its line does not
        // hold the rest to a crawl.
        let share = if most > 1e-3 { (mine / most).clamp(GROUP_LEAST, 1.0) } else { 1.0 };
        slow * share
    }

    pub(super) fn squad_cmd(&mut self, c: Cmd) -> bool {
        let q = match c {
            Cmd::Steer(q, _) | Cmd::SquadOrder(q, _) | Cmd::SquadQueue(q, _) | Cmd::GroupOrder(q, ..) | Cmd::Fire(q, _) | Cmd::Face(q, _) | Cmd::Heal(q) | Cmd::Shield(q) if (q as usize) < SQUADS_MAX => q as usize,
            _ => return self.squad_one(c),
        };
        let group = self.linked(q);
        if group.len() < 2 {
            return self.squad_one(match c {
                Cmd::GroupOrder(q, o, ..) => Cmd::SquadOrder(q, o),
                c => c,
            });
        }
        // A move's point, and the drag's spread and facing it was laid out
        // at (`Cmd::GroupOrder`; 0 and (0, 0) are each squad's own and the
        // way the group is sent).
        let (o, x, face) = match c {
            Cmd::SquadOrder(_, o) | Cmd::SquadQueue(_, o) => (Some(o), None, None),
            Cmd::GroupOrder(_, o, x, f) => (Some(o), Some(x).filter(|&x| x > 0.0 && x.is_finite()), Some(f).filter(|f| f.0.is_finite() && f.1.is_finite() && f.0.hypot(f.1) > 1e-4)),
            _ => (None, None, None),
        };
        let offs = match o {
            Some(Order::Move(x0, y0) | Order::Fight(x0, y0)) => self.link_offsets(q, (x0, y0), x, face),
            _ => group.iter().map(|&r| (r, None)).collect(),
        };
        // A place in rock or off the ground comes in along the row toward
        // the point till it stands on ground: left to `squad_turn`'s
        // nearest ground, two squads whose places both lay past a planet's
        // edge were sent to the same spot and stood as one blob again.
        let onto = |p: (f32, f32), d: (f32, f32)| {
            (0..=ONTO_STEPS).map(|i| 1.0 - i as f32 / ONTO_STEPS as f32).map(|t| (d.0 * t, d.1 * t)).find(|o| self.ground(p.0 + o.0, p.1 + o.1)).unwrap_or(d)
        };
        let offs: Vec<(usize, Option<(f32, f32)>)> = match o {
            Some(Order::Move(x0, y0) | Order::Fight(x0, y0)) => offs.into_iter().map(|(r, d)| (r, d.map(|d| onto((x0, y0), d)))).collect(),
            _ => offs,
        };
        let shift = |o: Order, d: Option<(f32, f32)>| match (o, d) {
            (Order::Move(x, y), Some(d)) => Order::Move(x + d.0, y + d.1),
            (Order::Fight(x, y), Some(d)) => Order::Fight(x + d.0, y + d.1),
            _ => o,
        };
        let mut any = false;
        // A linked group's Space turns every battery shield the way the
        // commanded squad's goes (12-11), not each its own way.
        let lower = self.squads[q].shield.is_up();
        for &(r, m) in &offs {
            let r8 = r as u8;
            if matches!(c, Cmd::Shield(_)) && self.rules.shield.battery() && self.squads[r].shield.is_up() != lower {
                continue;
            }
            let one = match c {
                Cmd::Steer(_, d) => Cmd::Steer(r8, d),
                Cmd::SquadOrder(_, o) | Cmd::GroupOrder(_, o, ..) => Cmd::SquadOrder(r8, shift(o, m)),
                Cmd::SquadQueue(_, o) => Cmd::SquadQueue(r8, shift(o, m)),
                Cmd::Fire(_, p) => Cmd::Fire(r8, p),
                Cmd::Face(_, p) => Cmd::Face(r8, p),
                Cmd::Heal(_) => Cmd::Heal(r8),
                Cmd::Shield(_) => Cmd::Shield(r8),
                _ => unreachable!(),
            };
            any |= self.squad_one(one);
        }
        any
    }
    /// A squad standing still forms up where it stands, so a pick shows at
    /// once (the owner's review, 2026-11-23: until then a squad that had not
    /// been sent anywhere, its members on Hold, kept its places till it next
    /// moved, and a pick seemed to do nothing). Members on Hold are sent to
    /// their places round the squad's middle; members already sent round a
    /// point (a move, a guard) keep it and are matched to the new places
    /// round it. A squad healing, working or on the move takes the new shape
    /// as it goes (callers check).
    fn form_up(&mut self, q: usize) {
        let m = self.members(q);
        let point = |o: Order| match o {
            Order::Move(x, y) | Order::Fight(x, y) | Order::Guard(x, y) => Some((x, y)),
            _ => None,
        };
        let shared = m.first().and_then(|&k| point(self.soldiers[k].order)).filter(|_| m.iter().all(|&k| self.soldiers[k].order == self.soldiers[m[0]].order));
        if let Some(p) = shared.or_else(|| self.middle(q)) {
            for &k in &m {
                if self.soldiers[k].order == Order::Hold {
                    self.soldiers[k].order = Order::Move(p.0, p.1);
                }
            }
            self.rank_squad(q, p);
        }
    }

    /// Squad `q` takes order `o` (what `Cmd::SquadOrder` does, bar dropping
    /// its queue): a move or fight sends it there in formation; a harvest
    /// or a build sets it to work (`Game::cover_turn` notices it done).
    pub(super) fn send_squad(&mut self, q: usize, o: Order) {
        // A line or a column faces the way it is sent (`Squad::form_face`),
        // and keeps that facing till the next order or, after a drag, till
        // it arrives (`Squad::end_face`). A line takes its frontage for its
        // size now (`Squad::frontage`).
        self.squads[q].end_face = None;
        self.squads[q].deploy = false;
        // Sent, it faces the way it goes: no steered facing to give back.
        self.squads[q].steer_was = None;
        self.set_frontage(q, true);
        if let (Order::Move(x, y) | Order::Fight(x, y) | Order::Guard(x, y), Some(m)) = (o, self.middle(q)) {
            if (x - m.0).hypot(y - m.1) > 2.0 * self.s() {
                if let Some(f) = unit((x - m.0, y - m.1)) {
                    self.squads[q].form_face = f;
                }
            }
        }
        self.squads[q].steer = (0.0, 0.0);
        self.squads[q].work = None;
        self.squads[q].heal = false;
        self.squads[q].guard = None;
        self.squads[q].round = None;
        match o {
            // A guard walks there as a squad, as a move does, and keeps the
            // zone once there (`Squad::guard`).
            Order::Guard(x, y) => {
                self.squads[q].guard = Some((x, y));
                self.squads[q].dest = Some((x, y));
                self.squads[q].fight = false;
                for k in self.members(q) {
                    self.soldiers[k].queued = 0;
                }
            }
            Order::Move(x, y) | Order::Fight(x, y) => {
                self.squads[q].dest = Some((x, y));
                self.squads[q].fight = matches!(o, Order::Fight(..));
                for k in self.members(q) {
                    self.soldiers[k].queued = 0;
                }
            }
            _ => {
                self.squads[q].dest = None;
                for k in self.members(q) {
                    let s = &mut self.soldiers[k];
                    s.order = o;
                    s.queued = 0;
                    s.homing = false;
                    }
                if matches!(o, Order::Clear(..) | Order::Build(_)) {
                    self.squads[q].work = Some(o);
                }
            }
        }
    }

    fn squad_one(&mut self, c: Cmd) -> bool {
        let ok = |q: u8| (q as usize) < SQUADS_MAX;
        match c {
            Cmd::Steer(q, d) if ok(q) => {
                let q = q as usize;
                let was = self.squads[q].steer;
                let d = unit(d).unwrap_or((0.0, 0.0));
                self.squads[q].steer = d;
                if d != (0.0, 0.0) {
                    self.squads[q].dest = None;
                    self.squads[q].round = None;
                    // Steering never turns a line or a column (owner
                    // 2026-11-28 17:07Z): a drag's facing still waiting
                    // for the walk's end goes with the walk.
                    self.squads[q].end_face = None;
                    self.squads[q].fight = false;
                    self.squads[q].heal = false;
                    self.squads[q].guard = None;
                    // Steering is the squad mode's stop (its card has no
                    // Stop: a tap of WASD stops the squad), so it drops
                    // what was queued (Shift), as any order not queued
                    // does. Until 2026-11-21 only the members' own queues
                    // went: the squad's stayed, and once let go the squad
                    // walked off to its next queued order (controls review).
                    self.squads[q].queued = 0;
                } else if was != (0.0, 0.0) {
                    // Let go: settle round where it stands.
                    self.squads[q].dest = self.stop_point(q);
                }
                true
            }
            Cmd::SquadOrder(q, o) if ok(q) => {
                let q = q as usize;
                self.squads[q].queued = 0;
                self.send_squad(q, o);
                true
            }
            Cmd::SquadQueue(q, o) if ok(q) => {
                let q = q as usize;
                if self.members(q).is_empty() {
                    return false;
                }
                if self.idle(q) {
                    self.send_squad(q, o);
                    return true;
                }
                let sq = &mut self.squads[q];
                if sq.queued as usize >= SQUAD_QUEUE {
                    return false;
                }
                sq.queue[sq.queued as usize] = o;
                sq.queue_form[sq.queued as usize] = (0.0, 0.0, 0.0);
                sq.queue_front[sq.queued as usize] = 0;
                sq.queue_bend[sq.queued as usize] = 0.0;
                sq.queued += 1;
                true
            }
            // The spread and facing a drag gave the order just queued: kept
            // with it, or at once if the squad was idle and took it now.
            Cmd::QueueForm(q, x, fx, fy) if ok(q) => {
                let q = q as usize;
                let form = (if x.is_finite() && x > 0.0 { x } else { 0.0 }, if fx.is_finite() { fx } else { 0.0 }, if fy.is_finite() { fy } else { 0.0 });
                match self.squads[q].queued as usize {
                    0 => self.queue_form_now(q, form),
                    n => self.squads[q].queue_form[n - 1] = form,
                }
                true
            }
            // The frontage a drag along the front rank gave the order just
            // queued, as `QueueForm`.
            Cmd::PartOrder(q, o, queued) if ok(q) => self.squad_one(if queued { Cmd::SquadQueue(q, o) } else { Cmd::SquadOrder(q, o) }),
            Cmd::QueueFront(q, per) if ok(q) && per > 0 => {
                let q = q as usize;
                match self.squads[q].queued as usize {
                    0 => self.squad_one(Cmd::Frontage(q as u8, per)),
                    n => {
                        self.squads[q].queue_front[n - 1] = per;
                        true
                    }
                }
            }
            Cmd::QueueBend(q, b) if ok(q) && b.is_finite() => {
                let q = q as usize;
                match self.squads[q].queued as usize {
                    0 => self.squad_one(Cmd::Bend(q as u8, b)),
                    n => {
                        self.squads[q].queue_bend[n - 1] = b;
                        true
                    }
                }
            }
            Cmd::Link(a, b) if ok(a) && ok(b) && a != b => {
                let (a, b) = (a as usize, b as usize);
                if self.members(a).is_empty() || self.members(b).is_empty() {
                    return false;
                }
                let both: Vec<usize> = self.link_of(a).into_iter().chain(self.link_of(b)).collect();
                let g = *both.iter().min().unwrap() as u8;
                // A band holds whole links (`Cmd::Band`).
                let band = both.iter().any(|&r| self.squads[r].band);
                for r in both {
                    self.squads[r].link = g;
                    self.squads[r].band |= band;
                }
                true
            }
            Cmd::Unlink(q) if ok(q) => {
                let q = q as usize;
                // Out of a drag's pick too (the squad panel's link corner
                // and Ctrl + its number unlink whatever is commanded with
                // yours); one left alone is not picked.
                let picked = self.squads[q].band;
                if picked {
                    self.squads[q].band = false;
                    let rest: Vec<usize> = self.live_squads().into_iter().filter(|&r| self.squads[r].band).collect();
                    if rest.len() < 2 {
                        for r in rest {
                            self.squads[r].band = false;
                        }
                    }
                }
                let group = self.link_of(q);
                if group.len() < 2 {
                    return picked;
                }
                self.squads[q].link = NO_LINK;
                let rest: Vec<usize> = group.into_iter().filter(|&r| r != q).collect();
                // The rest stay linked through their lowest id; one left
                // alone is not linked.
                let g = if rest.len() < 2 { NO_LINK } else { rest[0] as u8 };
                for r in rest {
                    self.squads[r].link = g;
                }
                true
            }
            // Space: raise the bubble, or with Pulse break it by hand.
            Cmd::Shield(q) if ok(q) => self.raise_shield(q as usize) || self.break_shield(q as usize),
            Cmd::Heal(q) if ok(q) => {
                // Stop where it stands and heal: no work, nothing
                // queued.
                let q = q as usize;
                let m = self.members(q);
                if m.is_empty() {
                    return false;
                }
                let sq = &mut self.squads[q];
                (sq.steer, sq.dest, sq.work, sq.queued, sq.heal) = ((0.0, 0.0), None, None, 0, true);
                for k in m {
                    let s = &mut self.soldiers[k];
                    s.order = Order::Hold;
                    s.queued = 0;
                    s.homing = false;
                }
                // Packed round a crystal in reach, if one can heal fast
                // (`cover`, "Huddle and hold").
                let c = self.huddle_crystal(q);
                self.huddle_up(q, c);
                true
            }
            Cmd::Fire(q, at) if ok(q) => {
                let q = q as usize;
                // A press fires at once if the guns are ready: each member
                // only waits out its own last shot's gap
                // (`Game::shot_done`), and one that stood idle its share of
                // the ripple (`Game::shot_wait`).
                let sq = &mut self.squads[q];
                sq.fire = at;
                if let Some(p) = at {
                    self.face_to(q, p);
                }
                true
            }
            Cmd::Face(q, p) if ok(q) => {
                self.face_to(q as usize, p);
                true
            }
            Cmd::Split(q, p) if ok(q) => self.split(q as usize, p).is_some(),
            Cmd::SplitOff(q, n, p) if ok(q) => self.split_off(q as usize, p, n as usize).is_some(),
            Cmd::SplitHurt(q, n, p) if ok(q) => {
                let m = self.split_hurt_pick(q as usize, p, n as usize);
                self.split_these(q as usize, m).is_some()
            }
            Cmd::Join(k, q) if ok(q) && k < self.soldiers.len() && self.soldiers[k].alive => {
                let from = self.soldiers[k].squad as usize;
                let q = q as usize;
                let here = self.members(q).len();
                if here == 0 && from != q {
                    // A new squad starts as the one it leaves.
                    self.squads[q] = self.squads[from].offshoot();
                    self.shield_split(from, q);
                } else if from != q {
                    // Its shield's charge comes with it (a merge of one).
                    self.shield_merge(q, from, here, 1);
                }
                self.soldiers[k].squad = q as u8;
                true
            }
            Cmd::Merge(a, b) if ok(a) && ok(b) && a != b => {
                let ms = self.members(b as usize);
                let Some(&lead) = self.members(a as usize).first() else { return false };
                if ms.is_empty() {
                    return false;
                }
                // The joining soldiers fire as the squad they join (its
                // first member's stance), as they take its formation and
                // orders: kept, a defending squad merged into one told to
                // hold fire shot anyway (controls review, 2026-11-21).
                let stance = self.soldiers[lead].stance;
                // The batteries' size-weighted mean (12-11).
                self.shield_merge(a as usize, b as usize, self.members(a as usize).len(), ms.len());
                for k in ms {
                    self.soldiers[k].squad = a;
                    self.soldiers[k].stance = stance;
                }
                // A gun and cards are not lost to a merge: a squad with
                // none of its own takes the joining squad's.
                let (ga, gb) = (self.squads[a as usize], self.squads[b as usize]);
                self.squads[a as usize].gun = ga.gun.or(gb.gun);
                self.squads[a as usize].deck = ga.deck.or(gb.deck);
                if self.active == Some(b as usize) {
                    self.active = Some(a as usize);
                }
                // Its soldiers in training join with it (`Game::train`).
                for r in self.training.iter_mut().filter(|r| r.squad == Some(b)) {
                    r.squad = Some(a);
                }
                // Gather the joined squad into one formation.
                if self.squads[a as usize].steer == (0.0, 0.0) && self.squads[a as usize].dest.is_none() {
                    self.squads[a as usize].dest = self.middle(a as usize);
                }
                true
            }
            Cmd::Band(m) => {
                // Whole links: a squad picked brings its link.
                let mut all: Vec<usize> = self.live_squads().into_iter().filter(|&r| r < 16 && m & (1 << r) != 0).flat_map(|r| self.link_of(r)).collect();
                all.sort_unstable();
                all.dedup();
                for sq in self.squads.iter_mut() {
                    sq.band = false;
                }
                if all.len() < 2 {
                    return m == 0;
                }
                for r in all {
                    self.squads[r].band = true;
                }
                true
            }
            Cmd::Active(q) => {
                // u8::MAX lets go of every squad (owner 2026-11-15 02:58Z:
                // deselect, so every squad runs on its own). The one let go
                // stops steering and volleying, as on a switch, and keeps
                // its other orders; it no longer faces the cursor.
                if q == u8::MAX {
                    if let Some(old) = self.active.take() {
                        for r in self.linked(old) {
                            self.squads[r].fire = None;
                            if self.squads[r].steer != (0.0, 0.0) {
                                self.squads[r].steer = (0.0, 0.0);
                                self.squads[r].dest = self.stop_point(r);
                            }
                        }
                    }
                    // Let go, nothing is picked (`Squad::band`).
                    for sq in self.squads.iter_mut() {
                        sq.band = false;
                    }
                    return true;
                }
                if (q as usize) >= SQUADS_MAX || self.members(q as usize).is_empty() {
                    return false;
                }
                // A link is commanded as one (owner 15:49Z: "When they are
                // linked, I cannot choose who i am commanding between them.
                // I only command all of them").
                // A dead controlled squad holds nothing: its link still
                // names the live ones, and refusing them left nothing to
                // command when the controlled squad of a link was wiped out.
                if self.active.is_some_and(|a| !self.members(a).is_empty() && self.linked(a).contains(&(q as usize))) {
                    return false;
                }
                if let Some(old) = self.active.filter(|&o| o != q as usize) {
                    // The one let go stops where it is and stops volleying,
                    // and so does its link, unless the new one is in it.
                    let keep = self.linked(q as usize);
                    for old in self.linked(old).into_iter().filter(|r| !keep.contains(r)) {
                        self.squads[old].fire = None;
                        if self.squads[old].steer != (0.0, 0.0) {
                            self.squads[old].steer = (0.0, 0.0);
                            self.squads[old].dest = self.stop_point(old);
                        }
                    }
                }
                // A squad outside the pick ends it: a pick is the
                // selection, and this one replaces it.
                if !self.squads[q as usize].band {
                    for sq in self.squads.iter_mut() {
                        sq.band = false;
                    }
                }
                self.active = Some(q as usize);
                true
            }
            Cmd::Spread(q, x) if ok(q) => {
                // A drag's exact spread (owner 2026-11-28 06:12Z: "while
                // holding the click drag the mouse to spread out or close in
                // the formation"); the step it is nearest stays the step, for
                // the panel's name and the bracket keys.
                let q = q as usize;
                let x = if x.is_finite() { x.clamp(SPREADS[0], SPREAD_MOST) } else { return false };
                let was = self.spread_own(q);
                self.squads[q].spread_x = x;
                self.squads[q].spread = nearest_step(x);
                if (was - x).abs() > 1e-4 && self.idle(q) && !self.squads[q].heal {
                    self.form_up(q);
                }
                true
            }
            Cmd::Frontage(q, per) if ok(q) && per > 0 => {
                // A drag along the front rank: that many abreast, kept as
                // soldiers die (`Squad::frontage`) till the next send.
                let q = q as usize;
                let n = self.members(q).len();
                if !matches!(self.squads[q].formation, Formation::Line | Formation::Arc) || n == 0 {
                    return false;
                }
                let was = self.squads[q].frontage;
                self.squads[q].frontage = (per.min(FRONT_DRAGGED - 1), FRONT_DRAGGED);
                if was != self.squads[q].frontage && self.idle(q) && !self.squads[q].heal {
                    self.form_up(q);
                }
                true
            }
            Cmd::Bend(q, b) if ok(q) && b.is_finite() => {
                // A drag along the front rank, bowed or drawn straight: a
                // line and an arc are one gesture (his card "Draw it",
                // 2026-12-12), so either becomes what was drawn.
                let q = q as usize;
                if !matches!(self.squads[q].formation, Formation::Line | Formation::Arc) || self.members(q).is_empty() {
                    return false;
                }
                let was = (self.squads[q].formation, self.squads[q].arc_bend);
                let now = if b == 0.0 { (Formation::Line, 0.0) } else { (Formation::Arc, b.clamp(-ARC_BEND_MOST, ARC_BEND_MOST)) };
                (self.squads[q].formation, self.squads[q].arc_bend) = now;
                if was != now && self.idle(q) && !self.squads[q].heal {
                    self.form_up(q);
                }
                true
            }
            Cmd::FormFace(q, x, y) if ok(q) => {
                let q = q as usize;
                let Some(f) = unit((x, y)).filter(|_| x.is_finite() && y.is_finite()) else { return false };
                // On its way, it walks facing the way it goes and turns on
                // arriving (`Squad::end_face`).
                if self.squads[q].dest.is_some() {
                    self.squads[q].end_face = Some(f);
                    return true;
                }
                let was = self.squads[q].shape_face();
                self.squads[q].form_face = f;
                self.squads[q].blob_face = f;
                if was != f && self.idle(q) && !self.squads[q].heal {
                    self.form_up(q);
                }
                true
            }
            Cmd::Formation(q, f, spread) if ok(q) => {
                let q = q as usize;
                let spread = spread.min(SPREADS.len() as u8 - 1);
                let was = (self.squads[q].formation, self.squads[q].spread);
                self.squads[q].formation = f;
                // A new step replaces a drag's exact spread; a new shape
                // keeps it.
                if spread != self.squads[q].spread {
                    self.squads[q].spread_x = 0.0;
                }
                self.squads[q].spread = spread;
                // A shape picked stands as its own: an arc a cup at reach,
                // till a bowed drag bends it (`Squad::arc_bend`).
                if was.0 != f {
                    self.squads[q].arc_bend = 0.0;
                }
                self.set_frontage(q, false);
                // A squad standing still forms up where it stands (`form_up`).
                if was != (f, spread) && self.idle(q) && !self.squads[q].heal {
                    self.form_up(q);
                }
                true
            }
            _ => false,
        }
    }

    fn face_to(&mut self, q: usize, p: (f32, f32)) {
        if let Some(m) = self.middle(q) {
            if let Some(f) = unit((p.0 - m.0, p.1 - m.1)) {
                self.squads[q].face = f;
            }
        }
    }

    /// Splits squad `q` in two: the half of its members nearer `p` (at least
    /// one, and only if it has two) become a new squad, which is controlled
    /// next if `q` was. Both halves go on with its order and its queue.
    /// Returns the new squad.
    pub fn split(&mut self, q: usize, p: (f32, f32)) -> Option<usize> {
        let half = self.members(q).len() / 2;
        self.split_off(q, p, half)
    }

    /// **Who a split takes** (owner 2026-11-28 03:42Z: split off 1, 2 or
    /// a quarter, not only half): squad `q`'s `count` members nearest `p`,
    /// at least one and never all (so both squads keep someone); empty for
    /// a squad of one. The window shows these before a split.
    pub fn split_pick(&self, q: usize, p: (f32, f32), count: usize) -> Vec<usize> {
        let mut m = self.members(q);
        if m.len() < 2 {
            return Vec::new();
        }
        let d = |s: &Soldier| (s.x - p.0).hypot(s.y - p.1);
        m.sort_by(|&a, &b| d(&self.soldiers[a]).total_cmp(&d(&self.soldiers[b])).then(a.cmp(&b)));
        let n = count.clamp(1, m.len() - 1);
        m.truncate(n);
        m
    }

    /// **The wounded a split takes** (owner 2026-11-30 20:49Z: Shift on
    /// letting go of Split "splits off the most wounded"): squad `q`'s
    /// `count` members with the least health, ties (a squad all whole)
    /// going to the nearest `p`, at least one and never all.
    pub fn split_hurt_pick(&self, q: usize, p: (f32, f32), count: usize) -> Vec<usize> {
        let mut m = self.members(q);
        if m.len() < 2 {
            return Vec::new();
        }
        let d = |s: &Soldier| (s.x - p.0).hypot(s.y - p.1);
        m.sort_by(|&a, &b| {
            let (sa, sb) = (&self.soldiers[a], &self.soldiers[b]);
            sa.hp.total_cmp(&sb.hp).then(d(sa).total_cmp(&d(sb))).then(a.cmp(&b))
        });
        let n = count.clamp(1, m.len() - 1);
        m.truncate(n);
        m
    }

    /// Splits off squad `q`'s `count` members nearest `p` (`split_pick`)
    /// as a new squad, as `split` does with the half.
    pub fn split_off(&mut self, q: usize, p: (f32, f32), count: usize) -> Option<usize> {
        let m = self.split_pick(q, p, count);
        self.split_these(q, m)
    }

    /// Squad `q`'s members `m` leave as a new squad (`split_off`,
    /// `Cmd::SplitHurt`).
    fn split_these(&mut self, q: usize, m: Vec<usize>) -> Option<usize> {
        if m.is_empty() || m.len() >= self.members(q).len() {
            return None;
        }
        let n = self.free_squad()?;
        // Both halves keep the order they had and what was queued after
        // it (owner 2026-11-22 08:34Z: "if I give a squad a command then
        // split it [both] squads should follow the previous command until
        // a new command is given"). Until then the new half took nothing
        // it was doing, and both halves were sent to their own middles,
        // so a squad split on its way somewhere, guarding or draining
        // stopped where it stood and dropped its queue. The members' own
        // orders (a drain, a build) go with them.
        let was = self.squads[q];
        // An arc's focus, from where it stands, before it parts.
        let focus = was.dest.or(was.anchor).or_else(|| self.middle(q)).and_then(|c| self.arc_focus(q, c));
        self.squads[n] = Squad {
            dest: was.dest,
            fight: was.fight,
            work: was.work,
            queue: was.queue,
            queued: was.queued,
            guard: was.guard,
            heal: was.heal,
            holding: was.holding,
            ..was.offshoot()
        };
        self.squads[q].anchor = None;
        // Its energy shield's battery goes with both halves (12-11).
        self.shield_split(q, n);
        let whole = self.members(q).len().max(1);
        for &k in &m {
            self.soldiers[k].squad = n as u8;
        }
        // A drawn arc's count abreast shared by size, so the halves'
        // front ranks are the two ends of the one it had.
        if let (Formation::Arc, (per, FRONT_DRAGGED)) = (was.formation, was.frontage) {
            for r in [q, n] {
                let part = ((per as usize * self.members(r).len()) as f32 / whole as f32).round().max(1.0) as u16;
                self.squads[r].frontage = (part.min(FRONT_DRAGGED - 1), FRONT_DRAGGED);
            }
        }
        // A half with nothing to do gathers round its own middle; an
        // arc's stands on its curve round the point it bent round.
        for r in [q, n] {
            if self.idle(r) {
                self.squads[r].dest = self.middle(r);
                if let Some(f) = focus {
                    self.arc_round(r, f);
                }
            }
        }
        if self.active == Some(q) {
            // The half you take is commanded alone: a drag's pick ends.
            for sq in self.squads.iter_mut() {
                sq.band = false;
            }
            self.active = Some(n);
            // Your keys and the fire button go with the half you take; the
            // half left behind, if you were steering it, settles where it
            // stands, as letting go of the keys does.
            if self.squads[q].steer != (0.0, 0.0) {
                self.squads[q].steer = (0.0, 0.0);
                self.squads[q].dest = self.stop_point(q).or_else(|| self.middle(q));
            }
            self.squads[q].fire = None;
        }
        Some(n)
    }
}
