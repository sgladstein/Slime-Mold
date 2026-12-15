//! **The ecology** (2026-12-04, trees team B; the owner, 23:05Z: "make the
//! most realistic-looking trees and plants in the world ... a really good
//! looking ecosystem on the planets").
//!
//! Before this, where a tree stood came from a noise alone (`plant_trees`:
//! groves where a slow noise was high, a finer one biting their edges), on
//! a map whose land had no say in it, and the ground plants under and
//! round a wood were the same meadow as anywhere. A real wood is where it
//! is because of the land: trees crowd the rivers and the damp hollows,
//! thin out up the dry crests and the sunny slopes and stop on the steep
//! ones; a wood's edge is young (pioneers, shrubs) and its heart old; dead
//! trees stand where the ground is poor; brush grows where the light
//! reaches under the edge, and little grows in the deep shade.
//!
//! So the trees and the plants are grown here, once the land's height is
//! known (`relief`), in three steps:
//!
//! 1. **The site** (`Land`): for every 4-cell block of the map its
//!    moisture (near water, in a hollow, on the slope turned from the sun;
//!    dry on crests, sunny slopes, high ground), its height in the planet's
//!    range and its steepness.
//! 2. **Succession** (`succeed`): on the trees' sites (one tree at most a
//!    `TREE_SITE` block, as the GPU holds them), a few founders, then
//!    `GENERATIONS` rounds in which trees age, die (more on a poor site,
//!    the short-lived pioneers sooner), seed the empty sites round them
//!    (the pioneers farther and into the open, the late kinds slowly and
//!    into the shade of a closed wood), and now and then a storm opens a
//!    gap that the young fill again. Each kind has its niche (moisture,
//!    height), so the willows find the banks and the firs the high ground
//!    by themselves; a tree that dies on dry ground may stand on as a snag.
//!    Its size follows its age and how good its site is.
//! 3. **The understory** (`understory`): the map's plants (the game's
//!    living field, `mould::plants`) reworked round the wood: a belt of
//!    brush at its edge where the light gets in, the grass thin in the
//!    deep shade with ferns in the damp, the meadow lush in the hollows
//!    and thin on the crests, scrub on the driest ground, and in the
//!    barrens grass in the shade of each tree.
//!
//! All of it is world gen: the view draws what is here, at no frame cost.

use super::super::map::{tree_form::*, Map, Tree, G_BRIDGE, G_ROCK, G_WET, HEIGHT_FULL, TREE_SITE};
use super::{blur, dist, distance, mix, seg_dist, Biome, Grove, Noise, Planet, Rng, G_BARREN, TRUNK_GAP};
use crate::mould::plants::{pack, unpack, JUNGLE, KIND, MEADOW, SCRUB, SOIL_CAP};

/// The ecology's own draws, apart from the build's (`STREAM_TREES` is the
/// old placement's).
const STREAM_ECOLOGY: u64 = 9;
/// Map cells a block of the land's fields (`Land`).
const BLOCK: usize = 4;
/// Rounds of succession: enough for a pioneer to live and die twice and a
/// late kind to take a wood's heart.
const GENERATIONS: u32 = 14;

/// The land as a tree sees it, a `BLOCK`-cell block at a time.
struct Land {
    bw: usize,
    bh: usize,
    /// 0 bone dry to 1 sodden.
    wet: Vec<f32>,
    /// 0 the lowest land to 1 the highest.
    high: Vec<f32>,
    /// The land's rise a map cell (0 flat).
    steep: Vec<f32>,
    /// Map cells to open water.
    water: Vec<f32>,
    /// The share of the block that is dry open ground a trunk can stand on.
    open: Vec<f32>,
    /// Map cells the block stands above its nearest open water (`water`'s
    /// source; far from any water, its height over the planet's lowest).
    /// Where a flood reaches (`Past`).
    rise: Vec<f32>,
}

impl Land {
    fn read(p: &Planet, m: &Map) -> Land {
        let (w, h) = (m.w, m.h);
        let (bw, bh) = (w.div_ceil(BLOCK), h.div_ceil(BLOCK));
        let cells = |b: usize| {
            let (x0, y0) = ((b % bw) * BLOCK, (b / bw) * BLOCK);
            (y0..(y0 + BLOCK).min(h)).flat_map(move |y| (x0..(x0 + BLOCK).min(w)).map(move |x| y * w + x))
        };
        let is_wet = |g: u8| g & G_WET != 0;
        let water: Vec<f32> = distance(bw, bh, |b| cells(b).any(|i| is_wet(m.ground[i]))).into_iter().map(|d| if d == f32::MAX { 1e4 } else { d * BLOCK as f32 }).collect();
        let open: Vec<f32> = (0..bw * bh)
            .map(|b| {
                let (mut n, mut ok) = (0.0, 0.0);
                for i in cells(b) {
                    n += 1.0;
                    let g = m.ground[i];
                    if g & (G_ROCK | G_WET) == 0 && g != G_BRIDGE && g & 0xF0 != G_BARREN {
                        ok += 1.0;
                    }
                }
                ok / n
            })
            .collect();
        // The height in map cells, the block's middle (none: flat).
        let mut ht: Vec<f32> = (0..bw * bh)
            .map(|b| {
                if m.height.is_empty() {
                    return 0.0;
                }
                let (x, y) = (((b % bw) * BLOCK + BLOCK / 2).min(w - 1), ((b / bw) * BLOCK + BLOCK / 2).min(h - 1));
                m.height[y * w + x] as f32 / 65535.0 * HEIGHT_FULL
            })
            .collect();
        blur(&mut ht, bw, bh, 1);
        // A hollow or a crest: the land against its neighbourhood (about
        // 40 map cells round).
        let mut round = ht.clone();
        blur(&mut round, bw, bh, 6);
        // The planet's land from low to high (rock left out: it stands
        // tall and no tree grows on it).
        let land: Vec<f32> = ht.iter().zip(&open).filter(|(_, &o)| o > 0.5).map(|(&v, _)| v).collect();
        let (lo, hi) = if land.is_empty() { (0.0, 1.0) } else { (land.iter().cloned().fold(f32::MAX, f32::min), land.iter().cloned().fold(f32::MIN, f32::max)) };
        let span = (hi - lo).max(1.0);
        // The sun, as the view's (`LIGHT`'s x and y): a slope that rises
        // toward it is turned from it and shaded.
        let sun = (-0.42 / 0.716, -0.58 / 0.716);
        // The biome's own damp (the engine's moisture line, `Biome::moisture`)
        // and a little more for the rain-fed kinds: a jungle stands wet.
        let base = p.biome.moisture().0
            + match p.biome {
                Biome::Jungle => 0.25,
                Biome::Fen | Biome::Caves => 0.1,
                Biome::Meadow | Biome::Valley => 0.05,
                _ => 0.0,
            };
        let n = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC01_0000) };
        let mut wet = vec![0.0; bw * bh];
        let mut high = vec![0.0; bw * bh];
        let mut steep = vec![0.0; bw * bh];
        for by in 0..bh {
            for bx in 0..bw {
                let b = by * bw + bx;
                let at = |x: isize, y: isize| ht[(y.clamp(0, bh as isize - 1) as usize) * bw + x.clamp(0, bw as isize - 1) as usize];
                let (x, y) = (bx as isize, by as isize);
                let gx = (at(x + 1, y) - at(x - 1, y)) / (2.0 * BLOCK as f32);
                let gy = (at(x, y + 1) - at(x, y - 1)) / (2.0 * BLOCK as f32);
                let rise = (gx * gx + gy * gy).sqrt();
                steep[b] = rise;
                high[b] = ((ht[b] - lo) / span).clamp(0.0, 1.0);
                let shade = ((gx * sun.0 + gy * sun.1) * 4.0).clamp(-1.0, 1.0);
                let hollow = ((round[b] - ht[b]) / 3.0).clamp(-1.0, 1.0);
                let near = fall(water[b] / 28.0);
                let soil = n.fbm((bx * BLOCK) as f32, (by * BLOCK) as f32, 90.0) - 0.5;
                wet[b] = (0.1 + base + 0.6 * near + 0.22 * hollow + 0.1 * shade - 0.18 * high[b] - 0.6 * (rise - 0.15).max(0.0) + 0.5 * soil).clamp(0.0, 1.0);
            }
        }
        // Each block's height over its nearest water: two sweeps carrying
        // the nearest wet block's height with the distance (as `distance`).
        let mut near_d: Vec<f32> = (0..bw * bh).map(|b| if cells(b).any(|i| is_wet(m.ground[i])) { 0.0 } else { f32::MAX }).collect();
        let mut near_h: Vec<f32> = (0..bw * bh).map(|b| if near_d[b] == 0.0 { ht[b] } else { lo }).collect();
        let steps: [(isize, isize, f32); 4] = [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, 1.414), (1, -1, 1.414)];
        for pass in 0..2 {
            let order: Vec<usize> = if pass == 0 { (0..bw * bh).collect() } else { (0..bw * bh).rev().collect() };
            for b in order {
                let (x, y) = ((b % bw) as isize, (b / bw) as isize);
                for &(dx, dy, c) in &steps {
                    let (dx, dy) = if pass == 0 { (dx, dy) } else { (-dx, -dy) };
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= bw as isize || ny >= bh as isize {
                        continue;
                    }
                    let q = ny as usize * bw + nx as usize;
                    if near_d[q] != f32::MAX && near_d[q] + c < near_d[b] {
                        near_d[b] = near_d[q] + c;
                        near_h[b] = near_h[q];
                    }
                }
            }
        }
        let rise: Vec<f32> = (0..bw * bh).map(|b| (ht[b] - near_h[b]).max(0.0)).collect();
        Land { bw, bh, wet, high, steep, water, open, rise }
    }

    /// The land's damp a map cell (`Map::damp`, 0-255), blended between
    /// the blocks' middles, so the game's moisture follows the land read
    /// that grew the trees (`plants::moisture_from_map`).
    fn damp_cells(&self, w: usize, h: usize) -> Vec<u8> {
        let at = |bx: usize, by: usize| self.wet[by.min(self.bh - 1) * self.bw + bx.min(self.bw - 1)];
        (0..w * h)
            .map(|i| {
                let x = ((i % w) as f32 + 0.5) / BLOCK as f32 - 0.5;
                let y = ((i / w) as f32 + 0.5) / BLOCK as f32 - 0.5;
                let (x, y) = (x.max(0.0), y.max(0.0));
                let (bx, by) = (x as usize, y as usize);
                let (tx, ty) = (x - bx as f32, y - by as f32);
                let top = at(bx, by) * (1.0 - tx) + at(bx + 1, by) * tx;
                let bot = at(bx, by + 1) * (1.0 - tx) + at(bx + 1, by + 1) * tx;
                ((top * (1.0 - ty) + bot * ty).clamp(0.0, 1.0) * 255.0).round() as u8
            })
            .collect()
    }

    fn block(&self, x: f32, y: f32) -> usize {
        let bx = ((x.max(0.0) as usize) / BLOCK).min(self.bw - 1);
        let by = ((y.max(0.0) as usize) / BLOCK).min(self.bh - 1);
        by * self.bw + bx
    }
}

/// A kind of tree's place in the wood.
#[derive(Clone, Copy)]
struct Niche {
    form: u8,
    /// Its share of the biome's founders (`Grove::forms`' weight).
    weight: f32,
    /// The moisture it likes best and how far off it still grows.
    wet: f32,
    spread: f32,
    /// Its pull to high (+) or low (-) ground.
    high: f32,
    /// A pioneer: quick to seed into the open and far, short-lived, and
    /// poor in a closed wood's shade. The rest are late kinds.
    pioneer: bool,
}

fn niche(form: u8, weight: f32) -> Niche {
    let n = |wet, spread, high, pioneer| Niche { form, weight, wet, spread, high, pioneer };
    match form {
        BROADLEAF => n(0.55, 0.35, -0.3, false),
        CONIFER => n(0.3, 0.3, 0.9, false),
        WILLOW => n(1.0, 0.16, -0.5, false),
        GIANT => n(0.75, 0.3, -0.2, false),
        ACACIA => n(0.25, 0.25, 0.0, false),
        BIRCH => n(0.55, 0.38, 0.2, true),
        PALM => n(0.85, 0.22, -0.4, true),
        BUSH => n(0.45, 0.35, 0.0, true),
        CYPRESS => n(0.4, 0.2, 0.3, false),
        CAP => n(0.7, 0.35, -0.3, false),
        CAPS => n(0.6, 0.4, 0.0, true),
        CORE => n(0.5, 0.4, 0.0, false),
        // Snags are not sown; a tree that dies on dry ground leaves one.
        _ => n(0.3, 0.3, 0.0, true),
    }
}

/// How each biome's wood grows: its founders' odds a site, how readily a
/// tree seeds a neighbour, the odds a dead tree stands on as a snag, and
/// how many storm gaps open.
struct Vigour {
    /// The share of the planet's sites good enough for a tree at all (the
    /// best of them by fit, so the land picks where): the rest stays open,
    /// grass holding the drier ground. Set so a planet stands 1.0 to 1.4
    /// times the trees the noise placement stood (seed 1: 59, 51, 82, 186,
    /// 425, 309, 227, 463 then), the jungle's least (its view already costs
    /// most, `tree_px`).
    share: f32,
    found: f32,
    seed: f32,
    snag: f32,
    storms: u32,
}

fn vigour(b: Biome) -> Vigour {
    let v = |share, found, seed, snag, storms| Vigour { share, found, seed, snag, storms };
    match b {
        // Round two (owner 12-05 01:52Z: "I asked to build a whole
        // ecosystem"): the temperate biomes about twice the woods they
        // had (a planet-1 meadow of 60 trees read as dots). A view's cost
        // is per crown on screen, at most one a site, so a full wood costs
        // what a jungle stand already does.
        Biome::Meadow => v(0.21, 0.6, 1.00, 0.06, 3),
        Biome::Barrens => v(0.12, 0.6, 0.25, 0.5, 0),
        Biome::Fen => v(0.17, 0.6, 1.00, 0.12, 2),
        Biome::Valley => v(0.24, 0.6, 1.00, 0.06, 3),
        Biome::Jungle => v(0.183, 0.6, 1.25, 0.04, 5),
        Biome::Highlands => v(0.18, 0.6, 0.75, 0.15, 2),
        Biome::Caves => v(0.055, 0.6, 0.75, 0.0, 0),
        Biome::Core => v(0.07, 0.6, 1.00, 0.08, 2),
    }
}

/// A site's tree while the wood grows.
#[derive(Clone, Copy)]
struct Grown {
    /// Index into the niches; `SNAG_AT` a standing dead tree.
    kind: usize,
    age: f32,
}
const SNAG_AT: usize = usize::MAX;
/// Map cells kept clear of trees round a bridge.
const APRON: f32 = 30.0;
/// Rounds a tree lives, about.
const LIFE: f32 = 12.0;

/// About e^-x for x >= 0, from `+ * /` alone (`exp` is the platform's, and
/// a planet must come out the same on Windows and Linux).
fn fall(x: f32) -> f32 {
    1.0 / (1.0 + x + 0.5 * x * x)
}

/// How well kind `k` does on block `b` of the land (0-1).
fn suits(land: &Land, b: usize, k: &Niche) -> f32 {
    let d = (land.wet[b] - k.wet) / k.spread;
    let fit = fall(d * d);
    let alt = (1.0 + 0.6 * k.high * (land.high[b] - 0.5)).clamp(0.0, 1.0);
    // Steep ground holds no soil for roots.
    let steep = (1.0 - (land.steep[b] - 0.35).max(0.0) * 2.5).clamp(0.0, 1.0);
    (fit * alt * steep).max(0.0)
}

/// The planet's trees by succession (see the module's notes), then the
/// plants reworked round them. Replaces `m.items.trees` and `m.plants`.
pub fn grow(p: &Planet, m: &mut Map) {
    let land = Land::read(p, m);
    let (trees, past) = succeed(p, m, &land);
    m.items.trees = trees;
    understory(p, m, &land, &past);
    m.damp = land.damp_cells(m.w, m.h);
}

/// **The planet's history** (2026-12-11, the thread "Make flora a living
/// ecosystem"; the owner's card 23:48Z, "Planets with a history"): past
/// fires and floods in the succession's rounds, so a wood carries the
/// marks of what happened to it. A fire runs through the dry woods and
/// grass, site by site, by a catch rule like the game's (fuel and dryness:
/// it stops at the damp ground by the rivers, so a green strip is spared
/// along them) and kills what it reaches; the rounds after regrow it as a
/// stand of one age, pioneers first. An old fire is a lobed patch of
/// even, smaller crowns in a mixed wood; a recent one a glade of grass
/// with young trees. A flood kills all but the willows on the low banks,
/// which the willows and the pioneers take back as bands along the water.
struct Past {
    /// The round each site last burnt in, plus 1 (0: never).
    burnt: Vec<u8>,
    /// The last flood's reach, map cells over the water (0: none).
    flood: f32,
}

/// How many fires and floods each biome has had (the rounds they come in
/// are drawn: one recent, the rest older), and the most of the planet's
/// sites a fire takes.
fn history(b: Biome) -> (u32, u32, f32) {
    match b {
        Biome::Meadow => (3, 0, 0.05),
        Biome::Barrens => (2, 0, 0.06),
        Biome::Fen => (1, 2, 0.03),
        Biome::Valley => (2, 2, 0.04),
        Biome::Jungle => (1, 0, 0.02),
        Biome::Highlands => (3, 0, 0.05),
        Biome::Caves | Biome::Core => (0, 0, 0.0),
    }
}

/// The history's own draws (`STREAM_ECOLOGY` + 1).
const STREAM_HISTORY: u64 = 10;
/// Rounds before the end the most recent fire comes in: one round of
/// seedlings in the glade it leaves.
const RECENT: u32 = 2;

fn succeed(p: &Planet, m: &Map, land: &Land) -> (Vec<Tree>, Past) {
    let (w, h) = (m.w, m.h);
    let site = TREE_SITE as usize;
    let (sw, sh) = (w / site, h / site);
    let g = Grove::of(p.biome);
    let vg = vigour(p.biome);
    let total: f32 = g.forms.iter().map(|f| f.1 as f32).sum();
    let mut kinds: Vec<Niche> = g.forms.iter().filter(|f| f.0 != SNAG).map(|&(f, k)| niche(f, k as f32 / total)).collect();
    // Every temperate biome's banks have their willows (a river with bare
    // banks through a wood read as drawn: the land's wettest ground is a
    // tree's best).
    if matches!(p.biome, Biome::Meadow | Biome::Valley | Biome::Highlands) && !kinds.iter().any(|k| k.form == WILLOW) {
        kinds.push(niche(WILLOW, 0.08));
    }
    let mut r = Rng::new(p.seed, p.depth, STREAM_ECOLOGY);
    let landing = m.items.landing.unwrap_or((-1e4, -1e4));
    // Map cells to the nearest bridge (none: empty): a crossing keeps an
    // apron clear (team A's review, 12-05: a gallery wood the river's
    // whole length put trunks on every bank, the crossings too).
    let bridge: Vec<f32> = if m.ground.contains(&G_BRIDGE) {
        let (bw, bh) = (land.bw, land.bh);
        distance(bw, bh, |b| {
            let (x0, y0) = ((b % bw) * BLOCK, (b / bw) * BLOCK);
            (y0..(y0 + BLOCK).min(h)).any(|y| (x0..(x0 + BLOCK).min(w)).any(|x| m.ground[y * w + x] == G_BRIDGE))
        })
        .into_iter()
        .map(|d| d * BLOCK as f32)
        .collect()
    } else {
        Vec::new()
    };
    // Where no tree may stand at all: the landing, the crystals and their
    // clearings, the slime's starts, the soft-rock walls (as before).
    let barred = |at: (f32, f32), rad: f32| {
        dist(at, landing) < 58.0 + rad
            || m.items.crystals.iter().any(|c| dist((c.x, c.y), at) < c.r + 6.0 + rad)
            || m.items.moulds.iter().any(|&q| dist(q, at) < 24.0)
            || m.items.walls.iter().any(|wl| seg_dist(at, wl.a, wl.b) < 0.5 * wl.thick + 2.0)
            || bridge.get(land.block(at.0, at.1)).is_some_and(|&d| d < APRON + rad)
    };
    let mid = |sx: usize, sy: usize| ((sx * site) as f32 + 0.5 * TREE_SITE, (sy * site) as f32 + 0.5 * TREE_SITE);
    // How each kind does on each site: the mean over its blocks.
    let per = site / BLOCK;
    let fit: Vec<Vec<f32>> = (0..sw * sh)
        .map(|s| {
            let (sx, sy) = (s % sw, s / sw);
            if barred(mid(sx, sy), 0.0) {
                return vec![0.0; kinds.len()];
            }
            kinds
                .iter()
                .map(|k| {
                    // Over its open ground only (a bank's site is half
                    // water, and the bank is a willow's best ground).
                    let (mut a, mut n) = (0.0, 0.0);
                    for j in 0..per * per {
                        let (x, y) = ((sx * site + (j % per) * BLOCK) as f32, (sy * site + (j / per) * BLOCK) as f32);
                        let b = land.block(x, y);
                        if land.open[b] > 0.5 {
                            a += suits(land, b, k);
                            n += 1.0;
                        }
                    }
                    if n < 0.2 * (per * per) as f32 {
                        0.0
                    } else {
                        a / n
                    }
                })
                .collect()
        })
        .collect();
    // A site's worth to any tree: its best kind's fit. The `share` best
    // sites can hold a tree, from 0.4 (just good enough) to 1.
    let best: Vec<f32> = fit.iter().map(|f| f.iter().cloned().fold(0.0, f32::max)).collect();
    // Ranked by that and by how damp it is: a wood follows the water,
    // the grass holds the dry ground (every site is near some kind's best
    // somewhere, so the fit alone ranked the land flat).
    let damp: Vec<f32> = (0..sw * sh)
        .map(|s| {
            let (sx, sy) = (s % sw, s / sw);
            let (mut a, mut n) = (0.0, 0.0);
            for j in 0..per * per {
                let b = land.block((sx * site + (j % per) * BLOCK) as f32, (sy * site + (j / per) * BLOCK) as f32);
                if land.open[b] > 0.5 {
                    a += land.wet[b];
                    n += 1.0;
                }
            }
            if n > 0.0 { a / n } else { 0.0 }
        })
        .collect();
    // And by stands: a slow noise over the sites, so a wood's edge
    // breathes (wide here, pinched there, an outlier beyond it) instead of
    // running at one width along a contour of the damp (team C's review:
    // the river wood read as a planted hedge), and the highland firs
    // gather into stands with open ground between (an even scatter of
    // lone trees before).
    let stands = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC03_0000) };
    // The jungle is one forest, so its trees spread through it, with
    // stands only a little marked (at 1.0, whole views of its brush had
    // no tree, team A's review, 12-05).
    let pull = match p.biome {
        Biome::Highlands => 1.6,
        Biome::Jungle => 0.0,
        _ => 1.0,
    };
    let best: Vec<f32> = best
        .iter()
        .zip(&damp)
        .enumerate()
        .map(|(s, (&f, &d))| {
            let (x, y) = mid(s % sw, s / sw);
            let st = stands.fbm(x, y, 75.0);
            f * (1.0 + d) * (1.0 + pull * (st - 0.5)).max(0.1)
        })
        .collect();
    let mut order: Vec<f32> = best.iter().cloned().filter(|&f| f > 0.0).collect();
    order.sort_by(|a, b| b.total_cmp(a));
    let need = order.get(((vg.share * (sw * sh) as f32) as usize).min(order.len().max(1) - 1)).cloned().unwrap_or(1.0);
    let top = order.first().cloned().unwrap_or(1.0).max(need + 1e-3);
    let good: Vec<f32> = best.iter().map(|&a| if a < need || a <= 0.0 { 0.0 } else { 0.4 + 0.6 * ((a - need) / (top - need)).min(1.0) }).collect();

    // Succession: which sites hold a tree, and how old. Founders first,
    // where the land is good.
    let mut at: Vec<Option<Grown>> = (0..sw * sh).map(|s| if r.f() < vg.found * good[s] { Some(Grown { kind: 0, age: r.range(0.0, 0.6 * LIFE) * (0.3 + 0.7 * good[s]) }) } else { None }).collect();
    // Seed's reach: the sites round, by ring.
    const RING: [(i32, i32, f32); 12] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 0.7), (-1, 1, 0.7), (1, -1, 0.7), (-1, -1, 0.7), (2, 0, 0.3), (-2, 0, 0.3), (0, 2, 0.3), (0, -2, 0.3)];
    let near = |at: &[Option<Grown>], s: usize, ring: usize, ripe: f32| -> f32 {
        let (sx, sy) = ((s % sw) as i32, (s / sw) as i32);
        let mut v = 0.0;
        for &(dx, dy, kw) in &RING[..ring] {
            let (x, y) = (sx + dx, sy + dy);
            if x >= 0 && y >= 0 && (x as usize) < sw && (y as usize) < sh && at[y as usize * sw + x as usize].is_some_and(|t| t.kind != SNAG_AT && t.age >= ripe) {
                v += kw;
            }
        }
        v
    };
    let storm_at: Vec<u32> = (0..vg.storms).map(|_| GENERATIONS / 2 + r.below(GENERATIONS as usize / 2 - 1) as u32).collect();
    // The history's rounds: the last fire recent, the others spread over
    // the middle rounds (so their stands differ in age); floods likewise.
    let mut hr = Rng::new(p.seed, p.depth, STREAM_HISTORY);
    let (n_fires, n_floods, most) = history(p.biome);
    let fire_at: Vec<u32> = (0..n_fires).map(|k| if k == 0 { GENERATIONS - RECENT } else { 4 + hr.below(GENERATIONS as usize - 4 - RECENT as usize) as u32 }).collect();
    let flood_at: Vec<u32> = (0..n_floods).map(|k| if k == 0 { GENERATIONS - RECENT - 1 } else { 3 + hr.below(GENERATIONS as usize - 6) as u32 }).collect();
    let mut past = Past { burnt: vec![0; sw * sh], flood: 0.0 };
    // A site's dryness to fire (0 damp, 1 dry) and what it has to burn.
    let dry = |s: usize| ((0.72 - damp[s]) / 0.45).clamp(0.0, 1.0);
    let fuel = |at: &[Option<Grown>], s: usize| -> f32 {
        match at[s] {
            Some(t) if t.kind == SNAG_AT => 0.8,
            Some(t) => match kinds[t.kind].form {
                CONIFER | CYPRESS => 1.3,
                WILLOW | PALM | GIANT | CAP => 0.35,
                _ => 1.0,
            },
            // Grass between the groves carries it, more weakly.
            None if good[s] > 0.0 || best[s] > 0.0 => 0.5,
            None => 0.0,
        }
    };
    for gen in 0..GENERATIONS {
        let was = at.clone();
        for s in 0..sw * sh {
            let f = good[s];
            match was[s] {
                Some(t) if t.kind == SNAG_AT => {
                    // A snag stands a few rounds, then falls.
                    if r.f() < 0.3 {
                        at[s] = None;
                    }
                }
                Some(t) => {
                    let old = { let a = (t.age / LIFE).min(1.0); a * a * a };
                    let die = 0.02 + 0.25 * (1.0 - f) * (1.0 - f) + 0.45 * old;
                    let (roll, snag) = (r.f(), r.f());
                    at[s] = if roll < die {
                        // On dry or poor ground a dead tree stands on.
                        if snag < vg.snag * (1.0 + 2.0 * (1.0 - f)) && t.age > 2.0 {
                            Some(Grown { kind: SNAG_AT, age: t.age })
                        } else {
                            None
                        }
                    } else {
                        Some(Grown { kind: 0, age: t.age + 1.0 })
                    };
                }
                None => {
                    if f <= 0.0 {
                        continue;
                    }
                    // Seed from the grown trees round, and a little from
                    // anywhere (the wind, birds).
                    // Burnt ground takes seed from far (the pioneers' seed
                    // blows in), so a burn fills in a round or two and its
                    // trees are all of an age (`Past`).
                    let ash = if past.burnt[s] > 0 { 2.0 } else { 0.0 };
                    let pull = near(&was, s, RING.len(), 2.0) + 0.15 + ash;
                    if r.f() < 1.0 - fall(vg.seed * pull * f) {
                        at[s] = Some(Grown { kind: 0, age: 0.0 });
                    }
                }
            }
        }
        // A storm: a gap a few sites across blown down in the wood, which
        // the young fill (so a wood has its glades and its young stands).
        for &t in &storm_at {
            if t != gen {
                continue;
            }
            let (cx, cy, rad) = (r.below(sw) as i32, r.below(sh) as i32, r.range(1.0, 2.6));
            for y in (cy - 3).max(0)..(cy + 4).min(sh as i32) {
                for x in (cx - 3).max(0)..(cx + 4).min(sw as i32) {
                    let d = (((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32).sqrt();
                    if d <= rad {
                        at[y as usize * sw + x as usize] = None;
                    }
                }
            }
        }
        // A fire: lit at a dry wooded site, it spreads to the sites round
        // each burning one by the catch rule, from a frontier taken in a
        // random order (so its edge lobes), until it finds nothing to
        // catch or has taken its share of the planet.
        for _ in fire_at.iter().filter(|&&t| t == gen) {
          let cap = ((most * hr.range(0.6, 1.0)) * (sw * sh) as f32) as usize;
          // A fire that went out at once is lit again elsewhere (a burn
          // of a few sites reads as nothing).
          let mut all = 0;
          for _ in 0..4 {
            if all * 3 >= cap {
                break;
            }
            let Some(start) = (0..300).map(|_| hr.below(sw * sh)).find(|&s| matches!(at[s], Some(t) if t.kind != SNAG_AT) && dry(s) > 0.4 && past.burnt[s] != gen as u8 + 1) else { break };
            let mut front = vec![start];
            let mut took = 0;
            past.burnt[start] = gen as u8 + 1;
            while !front.is_empty() && all + took < cap {
                let s = front.swap_remove(hr.below(front.len()));
                took += 1;
                let (sx, sy) = ((s % sw) as i32, (s / sw) as i32);
                for &(dx, dy, kw) in &RING[..8] {
                    let (x, y) = (sx + dx, sy + dy);
                    if x < 0 || y < 0 || x as usize >= sw || y as usize >= sh {
                        continue;
                    }
                    let q = y as usize * sw + x as usize;
                    if past.burnt[q] != gen as u8 + 1 && hr.f() < 0.8 * kw * fuel(&at, q) * dry(q) {
                        past.burnt[q] = gen as u8 + 1;
                        front.push(q);
                    }
                }
                at[s] = None;
            }
            // The sites still on the frontier when it stopped burnt too.
            let edge = front.len();
            for s in front {
                at[s] = None;
            }
            all += took + edge;
            if std::env::var_os("LARDER_HISTORY_LOG").is_some() {
                let (x, y) = mid(start % sw, start / sw);
                eprintln!("history: fire in round {gen} lit at map {x:.0},{y:.0}, {} sites burnt (cap {cap})", took + edge);
            }
          }
        }
        // A flood: the low banks under water for a season; the willows
        // stand it, the rest drown.
        for _ in flood_at.iter().filter(|&&t| t == gen) {
            let reach = hr.range(1.5, 3.0);
            past.flood = reach;
            let mut drowned = 0;
            for (s, site) in at.iter_mut().enumerate() {
                let (sx, sy) = mid(s % sw, s / sw);
                let b = land.block(sx, sy);
                if land.water[b] < 48.0 && land.rise[b] < reach {
                    if let Some(t) = *site {
                        if t.kind == SNAG_AT || kinds[t.kind].form != WILLOW {
                            *site = None;
                            drowned += 1;
                        }
                    }
                }
            }
            if std::env::var_os("LARDER_HISTORY_LOG").is_some() {
                eprintln!("history: flood in round {gen} up to {reach:.1} map cells over the water, {drowned} trees drowned");
            }
        }
    }
    // Which kind each tree is: the kind the site suits best, by its
    // stage (pioneers young and in the open, a bush at a wood's rim, the
    // late kinds old and in a closed wood), and mostly the kind of the
    // trees beside it (a wood grows in stands of a kind).
    let mut score = vec![0.0f32; kinds.len()];
    let emerge = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC04_0000) };
    for s in 0..sw * sh {
        let Some(t) = at[s] else { continue };
        if t.kind == SNAG_AT {
            continue;
        }
        let crowd = near(&at, s, 8, 0.0) / 5.2;
        let young = t.age < 4.0;
        let (sx, sy) = ((s % sw) as i32, (s / sw) as i32);
        for (ki, k) in kinds.iter().enumerate() {
            let rel = fit[s][ki] / fit[s].iter().cloned().fold(1e-6, f32::max);
            let stage = if k.form == BUSH {
                0.3 + 2.4 * crowd * (1.0 - crowd) + if young { 0.4 } else { 0.0 }
            } else if k.pioneer {
                0.4 + 1.2 * (1.0 - crowd) + if young { 0.6 } else { 0.0 }
            } else {
                0.4 + crowd + if t.age > 6.0 { 0.6 } else { 0.0 }
            };
            score[ki] = k.weight * rel * rel * stage;
            // A stand that grew back on a burn is the pioneers' (a pale
            // birch wood in the dark broadleaf or fir, `Past`).
            if past.burnt[s] > 0 && k.form != BUSH {
                score[ki] *= if k.pioneer { 12.0 } else { 0.25 };
            }
            if k.form == GIANT {
                // Emergents in clusters, a few patches of them over the
                // jungle's lower canopy (one at every old site read as a
                // second carpet, team C's review).
                let (x, y) = mid(sx as usize, sy as usize);
                let e = emerge.fbm(x, y, 60.0);
                let c = ((e - 0.42) * 2.5).clamp(0.0, 1.0);
                score[ki] *= 4.0 * c * c + 0.2;
            }
        }
        // The neighbours already named (left and above).
        for (dx, dy) in [(-1, 0), (-1, -1), (0, -1), (1, -1), (-2, 0), (0, -2)] {
            let (x, y) = (sx + dx, sy + dy);
            if x < 0 || y < 0 || x as usize >= sw {
                continue;
            }
            if let Some(n) = at[y as usize * sw + x as usize] {
                if n.kind != SNAG_AT && n.kind < kinds.len() && fit[s][n.kind] > 0.0 {
                    score[n.kind] *= 1.7;
                }
            }
        }
        let sum: f32 = score.iter().sum();
        let pick = r.f() * sum;
        let mut acc = 0.0;
        let mut kind = 0;
        for (ki, &v) in score.iter().enumerate() {
            acc += v;
            if pick < acc {
                kind = ki;
                break;
            }
        }
        at[s] = Some(Grown { kind, age: t.age });
    }

    // The shrub layer: a mantle of bushes round each wood, in the empty
    // sites at its edge, and thickets on damp ground by the water, so the
    // land steps from grass to shrubs to canopy (one tree a site, so a
    // bush takes a site of its own). Not in the jungle (its palms and
    // brush are its edge), the caves or the core.
    if !matches!(p.biome, Biome::Jungle | Biome::Caves | Biome::Core) {
        let bush = match kinds.iter().position(|k| k.form == BUSH) {
            Some(b) => b,
            None => {
                kinds.push(niche(BUSH, 0.0));
                kinds.len() - 1
            }
        };
        let was = at.clone();
        let odds = if p.biome == Biome::Barrens { 0.3 } else { 0.6 };
        for s in 0..sw * sh {
            if was[s].is_some() || best[s] <= 0.0 || barred(mid(s % sw, s / sw), 0.0) {
                continue;
            }
            let edge = near(&was, s, 8, 0.0);
            let p_bush = if edge >= 1.4 {
                odds
            } else if damp[s] > 0.55 && edge >= 0.7 {
                0.5 * odds
            } else {
                0.0
            };
            if r.f() < p_bush {
                at[s] = Some(Grown { kind: bush, age: r.range(1.0, 6.0) });
            }
        }
    }

    // The wood as it stands: each tree a trunk in its site, on dry open
    // ground, `TRUNK_GAP` from the last (one walks between any two).
    let wet = |i: usize| m.ground[i] & G_WET != 0;
    let mut out: Vec<Tree> = Vec::new();
    for sy in 0..sh {
        for sx in 0..sw {
            let s = sy * sw + sx;
            let Some(t) = at[s] else { continue };
            let f = good[s];
            // A dead tree stands among the living: a lone snag out in the
            // open read as a grey spider (team C's review), so it falls.
            if t.kind == SNAG_AT && near(&at, s, 8, 0.0) < 3.0 {
                continue;
            }
            let (form, pioneer) = if t.kind == SNAG_AT { (SNAG, false) } else { (kinds[t.kind].form, kinds[t.kind].pioneer) };
            // Size by age and how good the site is: a late kind's old tree
            // on rich ground is the wood's giant, a pioneer stays small.
            let grown = 1.0 - fall((t.age + 1.0) / (0.35 * LIFE));
            // A wide spread inside a stand (0.85-1.15 read as a carpet of
            // even crowns in rows in the jungle, team A's review).
            // A stand that grew back on a burn is all of an age: even crowns.
            let jit = if past.burnt[s] > 0 { r.range(0.9, 1.1) } else { r.range(0.75, 1.25) };
            let mut rad = (g.r.0 * 0.5 + (g.r.1 - g.r.0 * 0.5) * grown * (0.55 + 0.45 * f)) * jit;
            if !pioneer && t.age > 0.7 * LIFE && f > 0.6 {
                rad *= 1.15;
            }
            // An emergent stands over the canopy round it.
            if form == GIANT && t.age > 0.5 * LIFE {
                rad *= 1.25;
            }
            // A jungle tree is never a sapling-sized crown in its brush: a
            // stand of small crowns read as more brush, and a view of the
            // jungle as one with no tree (team A's review, 12-05).
            if p.biome == Biome::Jungle && form != BUSH {
                rad = rad.max(0.8 * g.r.0 * jit);
            }
            let rad = rad
                * match form {
                    BUSH => 0.55,
                    CYPRESS => 0.6,
                    BIRCH => 0.75,
                    CAPS => 0.85,
                    PALM => 0.9,
                    SNAG => 0.75,
                    _ => 1.0,
                };
            let rad = rad.min(TREE_SITE);
            // The middle of the living trees round (for a bush's lean).
            let toward = if form == BUSH {
                let (mut cx, mut cy, mut n) = (0.0, 0.0, 0.0);
                for &(dx, dy) in &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let (x, y) = (sx as i32 + dx, sy as i32 + dy);
                    if x >= 0 && y >= 0 && (x as usize) < sw && (y as usize) < sh {
                        if let Some(o) = at[y as usize * sw + x as usize] {
                            if o.kind != SNAG_AT && kinds[o.kind].form != BUSH {
                                let c = mid(x as usize, y as usize);
                                cx += c.0;
                                cy += c.1;
                                n += 1.0;
                            }
                        }
                    }
                }
                (n > 0.0).then(|| (cx / n, cy / n))
            } else {
                None
            };
            // Up to eight tries for its trunk; a willow or a palm takes the
            // one nearest the water (they lean out over the bank).
            let mut pick: Option<((f32, f32), f32)> = None;
            for _ in 0..8 {
                let (ox, oy) = (r.below(39), r.below(39));
                let (tx, ty) = ((sx * site) as f32 + 0.5 + 0.5 * ox as f32, (sy * site) as f32 + 0.5 + 0.5 * oy as f32);
                let (cx, cy) = (tx as usize, ty as usize);
                if cx < 2 || cy < 2 || cx + 2 >= w || cy + 2 >= h {
                    continue;
                }
                let dry = (cy - 1..=cy + 1).all(|y| {
                    (cx - 1..=cx + 1).all(|x| {
                        let q = m.ground[y * w + x];
                        q & G_ROCK == 0 && !wet(y * w + x) && q != G_BRIDGE && q & 0xF0 != G_BARREN
                    })
                });
                if !dry || barred((tx, ty), rad) {
                    continue;
                }
                if out.iter().rev().take_while(|o| o.y > ty - 2.0 * TREE_SITE).any(|o| dist((o.x, o.y), (tx, ty)) < TRUNK_GAP) {
                    continue;
                }
                let score = match form {
                    WILLOW | PALM => land.water[land.block(tx, ty)],
                    // A bush leans in to the wood it rims (one anywhere in
                    // its site read as a sprinkle of dots on the open).
                    BUSH => toward.map_or(0.0, |c| dist(c, (tx, ty))),
                    _ => 0.0,
                };
                if pick.is_none_or(|b| score < b.1) {
                    pick = Some(((tx, ty), score));
                }
                if !matches!(form, WILLOW | PALM | BUSH) {
                    break;
                }
            }
            if let Some(((tx, ty), _)) = pick {
                out.push(Tree { x: tx, y: ty, r: (rad * 4.0).floor() / 4.0, form });
            }
        }
    }
    (out, past)
}

/// The plants round the wood (see the module's notes). Team A's
/// understory on team B's woods (the three teams' stack, 12-05):
///
/// - **under the crowns** the grass thins a little (to 0.4 the bare soil
///   showed between the clumps as cracked clay, a dry pan, not a wood's
///   floor);
/// - **a mantle at a wood's edge**: thickets of bushes (the scrub kind,
///   drawn leafy on the green worlds, `view.wgsl` shape 5) with tall grass
///   between them, about `MANTLE` map cells deep and ragged (a ring of
///   brush alone read as beads round every tree, and bushes alone left
///   bare soil between them);
/// - **past it a fringe of tall grass**;
/// - **grass by the damp**: thicker in the hollows and by water, thinner
///   on the crests; bare damp ground greens;
/// - **scrub out on the dunes** gathers into a few clumps (spread evenly
///   it read as pepper once drawn as bushes, team C's review);
/// - **a grass patch's edge frays** into tufts over `FRAY` map cells.
///
/// The barrens keep team B's grass in each tree's shade; the highlands,
/// caves and core keep their own plants (a mantle of the highlands' small
/// domes read as speckle on its cracked ground).
fn understory(p: &Planet, m: &mut Map, land: &Land, past: &Past) {
    let site = TREE_SITE as usize;
    let (sw, sh) = (m.w / site, m.h / site);
    // The recent fire's sites (`Past`): a glade of young grass.
    let recent = |x: usize, y: usize| {
        let s = (y / site).min(sh - 1) * sw + (x / site).min(sw - 1);
        past.burnt.get(s).is_some_and(|&g| g > 0 && g as u32 + RECENT > GENERATIONS)
    };
    if m.plants.is_empty() {
        return;
    }
    let (w, h) = (m.w, m.h);
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if p.biome == Biome::Barrens {
        banded(p, m, land);
    }
    if p.biome == Biome::Barrens {
        // Grass in each tree's shade, on the hardpan too (an island of the
        // savanna's): where nothing else grows (team B).
        let n = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC02_0000) };
        for t in &m.items.trees {
            if t.form == SNAG {
                continue;
            }
            let reach = 1.15 * t.r;
            let (x0, x1) = ((t.x - reach).max(0.0) as usize, ((t.x + reach) as usize + 1).min(w));
            let (y0, y1) = ((t.y - reach).max(0.0) as usize, ((t.y + reach) as usize + 1).min(h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = y * w + x;
                    let g = m.ground[i];
                    if g & (G_ROCK | G_WET) != 0 || g == G_BRIDGE || g & 0xF0 == G_BARREN {
                        continue;
                    }
                    let sh = ((1.15 - dist((x as f32 + 0.5, y as f32 + 0.5), (t.x, t.y)) / t.r) / 0.4).clamp(0.0, 1.0);
                    let (_, d) = unpack(m.plants[i]);
                    let dd = (0.25 + 0.55 * sh) * (0.6 + 0.6 * n.fbm(x as f32, y as f32, 14.0));
                    if sh > 0.2 && dd > d {
                        m.plants[i] = pack(MEADOW, dd.min(1.0));
                    }
                }
            }
        }
        return;
    }
    if matches!(p.biome, Biome::Caves | Biome::Core | Biome::Highlands) {
        return;
    }
    // Each crown's leaves (about 0.9 of its radius off its trunk).
    let mut crown = vec![0u8; w * h];
    for t in &m.items.trees {
        if t.form == SNAG {
            continue;
        }
        let rr = 0.9 * t.r;
        let (x0, y0) = ((t.x - rr).max(0.0) as usize, (t.y - rr).max(0.0) as usize);
        let (x1, y1) = (((t.x + rr) as usize + 1).min(w), ((t.y + rr) as usize + 1).min(h));
        for y in y0..y1 {
            for x in x0..x1 {
                if dist((x as f32 + 0.5, y as f32 + 0.5), (t.x, t.y)) < rr {
                    crown[y * w + x] = 1;
                }
            }
        }
    }
    // Map cells to the nearest crown, and how much of a wood a place is
    // (the crowns' share some 30 map cells round: a lone tree about 0.1, a
    // wood's edge 0.3 to 0.5, its heart near 1).
    let to_crown = distance(w, h, |i| crown[i] != 0);
    let (cw, ch) = (w / BLOCK, h / BLOCK);
    let mut wood: Vec<f32> = (0..cw * ch)
        .map(|c| {
            let (x, y) = ((c % cw) * BLOCK, (c / cw) * BLOCK);
            (0..BLOCK * BLOCK).filter(|&j| crown[(y + j / BLOCK) * w + x + j % BLOCK] != 0).count() as f32 / (BLOCK * BLOCK) as f32
        })
        .collect();
    blur(&mut wood, cw, ch, TREE_SITE as usize / BLOCK);
    let woodat = |x: usize, y: usize| wood[(y / BLOCK).min(ch - 1) * cw + (x / BLOCK).min(cw - 1)];
    // Map cells to the nearest grass, for the frayed edge.
    let to_grass = distance(w, h, |i| {
        let (k, d) = unpack(m.plants[i]);
        m.plants[i] != 0 && k == MEADOW && d > 0.3
    });
    let rag = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC0A_0000) };
    // Map cells to open water, for the reed beds (12-05).
    let to_water = distance(w, h, |i| m.ground[i] & G_WET != 0);
    // How far reed beds reach up from the water (map cells, at most), by
    // biome: the fen's margins wide, the jungle's none.
    let reach = match p.biome {
        Biome::Fen => 34.0,
        Biome::Valley | Biome::Meadow => 20.0,
        _ => 0.0,
    };
    let (belt, fringe, lush) = if p.biome == Biome::Jungle { (6.0, 6.0, 0.6) } else { (MANTLE, 8.0, 1.0) };
    let landing = m.items.landing.unwrap_or((w as f32 / 2.0, h as f32 / 2.0));
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let g = m.ground[i];
            let soil = g >> 4;
            if g & (G_ROCK | G_WET) != 0 || g == G_BRIDGE || g & 0xF0 == G_BARREN {
                continue;
            }
            let (kind, mut d) = unpack(m.plants[i]);
            if m.plants[i] != 0 && (kind == crate::mould::plants::REEDS || kind == JUNGLE) {
                continue;
            }
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            if dist((fx, fy), landing) < 30.0 || m.items.crystals.iter().any(|c| dist((c.x, c.y), (fx, fy)) < c.r + 8.0) {
                continue;
            }
            let damp = land.wet[land.block(fx, fy)];
            let wd = woodat(x, y);
            let dc = to_crown[i];
            // The ground's own share of growth: sand thin.
            let cap = if soil == 1 { 0.45 } else { 1.0 };
            let n = rag.fbm(fx, fy, 9.0);
            let mut k = if m.plants[i] == 0 { MEADOW } else { kind };
            // Reed beds (team A, 12-05; the owner 01:52Z found the first
            // round too subtle): wide beds and bays in the damp ground by
            // the water, reaching farther up a wet hollow and in ragged
            // tongues, thickest at the water, where the sow's fringe was
            // a few cells wide.
            let rr = reach * (0.25 + 0.95 * rag.at(fx - 211.0, fy, 18.0)) * (0.3 + damp);
            if crown[i] == 0 && to_water[i] < rr {
                let t = 1.0 - to_water[i] / rr.max(1.0);
                m.plants[i] = pack(crate::mould::plants::REEDS, (0.45 + 0.5 * t) * ease((rag.at(fx, fy, 3.0) - 0.2) / 0.2));
                continue;
            }
            // The flood plain (`Past`): the low ground the last flood
            // covered, by its height over the water, so the band follows
            // the valley floor: sedge and reeds at the water, lush silt
            // grass above, brighter than the dry bench beyond it.
            let b = land.block(fx, fy);
            if past.flood > 0.0 && crown[i] == 0 && land.water[b] < 64.0 && land.rise[b] < past.flood {
                let low = land.rise[b] / past.flood;
                if low < 0.35 + 0.2 * (n - 0.5) {
                    m.plants[i] = pack(crate::mould::plants::REEDS, (0.55 + 0.4 * (1.0 - low)) * ease((rag.at(fx, fy, 3.0) - 0.15) / 0.2));
                } else {
                    m.plants[i] = pack(MEADOW, (cap * (0.8 + 0.2 * n)).min(1.0));
                }
                continue;
            }
            // A recent burn (`Past`): a glade of young grass where the wood
            // stood, thick on the damp ground, before brush comes back.
            if crown[i] == 0 && recent(x, y) {
                let t = ease((n - 0.25) / 0.4) * (0.75 + 0.25 * damp);
                m.plants[i] = pack(MEADOW, (cap * (0.55 + 0.45 * t)).min(1.0));
                continue;
            }
            if crown[i] != 0 {
                d *= 0.8;
            } else if dc < belt * (0.5 + n) * (0.45 + wd).min(1.0) && wd > 0.05 {
                let t = 1.0 - dc / (belt * (0.5 + n)).max(1.0);
                if rag.at(fx + 517.0, fy, 4.0) < 0.35 + 0.3 * t {
                    k = SCRUB;
                    d = d.max(cap * lush * (0.55 + 0.4 * t));
                } else {
                    k = MEADOW;
                    d = d.max(cap * lush * 0.85);
                }
            } else {
                let edge = if wd > 0.08 { ease(1.0 - (dc - belt) / fringe) } else { 0.0 };
                if k == SCRUB {
                    d *= ease((n - 0.5) / 0.15);
                }
                // Scrub on the driest rises, in a few big clumps (12-05; clumps
                // on a 6-cell noise read as loose beads, team C's review).
                if k == MEADOW && m.plants[i] != 0 && damp < 0.2 && rag.at(fx + 77.0, fy, 11.0) > 0.66 {
                    k = SCRUB;
                    d = d.max(cap * 0.75);
                }
                let fray = 0.7 * ease(1.0 - to_grass[i] / FRAY) * ease((rag.at(fx, fy, 2.5) - 0.42) / 0.15);
                if k == SCRUB && fray > 0.5 * d {
                    k = MEADOW;
                    d = fray;
                } else if k == MEADOW {
                    // The jungle's open ground never bare mud (team C's review, 12-05:
                    // a wide bare clearing read as burnt): low herbs in patches.
                    let floor = if p.biome == Biome::Jungle { cap * 0.5 * ease((n - 0.3) / 0.25) } else { 0.0 };
                    let base = if m.plants[i] == 0 { (cap * lush * ease((damp - 0.55) / 0.3) * ease((n - 0.35) / 0.2)).max(fray).max(floor) } else { d * (0.8 + 0.5 * damp) };
                    d = base.max(cap * lush * 0.8 * edge * ease((n - 0.25) / 0.2)).min(1.0);
                }
            }
            m.plants[i] = if d < 0.02 { 0 } else { pack(k, d.min(1.0)) };
        }
    }
}

/// **Banded scrub** (2026-12-12, the owner's card "Planets with a history":
/// "banded scrub on dry planets"): on the Barrens the scrub stands in
/// bands along the land's contours with
/// bare crust between, as dryland brush does where rain runs off the bare
/// ground into the band below it (tiger bush), and in a maze of strips on
/// the flats (labyrinths). The bands come from the land's height over a
/// step that is the planet's middle slope times `BAND` cells, so on steep
/// ground they crowd and on gentle ground they spread, as real bands do,
/// broken into arcs by a slow noise, and thin out where the slope is twice
/// the middle (where they crowded into stripes). A water-and-plant model
/// (Klausmeier's) was tried first in a script and gave one band or blew
/// up in three tries; this follows what it would draw, at no cost. In
/// play nothing holds the crust bare, so the scrub creeps out from each
/// band's edge (its own slow pace) and the bands widen over a long game.
/// The Highlands were banded too and lost their lichen to a mottle of
/// scrub that read as noise, not bands (their slopes are steep and
/// broken): they keep their grass.
fn banded(p: &Planet, m: &mut Map, land: &Land) {
    if m.height.is_empty() || m.plants.is_empty() {
        return;
    }
    let (w, h) = (m.w, m.h);
    let (bw, bh) = (land.bw, land.bh);
    let mut ht: Vec<f32> = (0..bw * bh)
        .map(|b| {
            let (x, y) = (((b % bw) * BLOCK + BLOCK / 2).min(w - 1), ((b / bw) * BLOCK + BLOCK / 2).min(h - 1));
            m.height[y * w + x] as f32 / 65535.0 * HEIGHT_FULL
        })
        .collect();
    blur(&mut ht, bw, bh, 2);
    let mut wide = ht.clone();
    blur(&mut wide, bw, bh, 4);
    let at = |v: &[f32], x: isize, y: isize| v[(y.clamp(0, bh as isize - 1) as usize) * bw + x.clamp(0, bw as isize - 1) as usize];
    let slope: Vec<f32> = (0..bw * bh)
        .map(|b| {
            let (x, y) = ((b % bw) as isize, (b / bw) as isize);
            let gx = (at(&wide, x + 1, y) - at(&wide, x - 1, y)) / (2.0 * BLOCK as f32);
            let gy = (at(&wide, x, y + 1) - at(&wide, x, y - 1)) / (2.0 * BLOCK as f32);
            (gx * gx + gy * gy).sqrt()
        })
        .collect();
    let mut open: Vec<f32> = (0..bw * bh).filter(|&b| land.open[b] > 0.5).map(|b| slope[b]).collect();
    if open.is_empty() {
        return;
    }
    open.sort_by(f32::total_cmp);
    let med = open[open.len() / 2].max(0.005);
    let step = med * BAND;
    let n = Noise { key: mix(p.seed ^ (p.depth as u64) << 40 ^ 0xEC0B_0000) };
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let g = m.ground[i];
            if g & (G_ROCK | G_WET) != 0 || g == G_BRIDGE || g & 0xF0 == G_BARREN {
                continue;
            }
            let (kind, _) = unpack(m.plants[i]);
            if m.plants[i] != 0 && kind == crate::mould::plants::REEDS {
                continue;
            }
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let b = land.block(fx, fy);
            // The height between the blocks' middles.
            let (gx, gy) = ((fx / BLOCK as f32 - 0.5).max(0.0), (fy / BLOCK as f32 - 0.5).max(0.0));
            let (bx, by) = (gx as isize, gy as isize);
            let (tx, ty) = (gx - bx as f32, gy - by as f32);
            let hh = (at(&ht, bx, by) * (1.0 - tx) + at(&ht, bx + 1, by) * tx) * (1.0 - ty) + (at(&ht, bx, by + 1) * (1.0 - tx) + at(&ht, bx + 1, by + 1) * tx) * ty;
            let sl = slope[b];
            let phase = hh / step + 2.5 * (n.at(fx, fy, 40.0) - 0.5) + 0.6 * (n.at(fx + 91.0, fy, 13.0) - 0.5);
            let f = phase - phase.floor();
            let steep = ((sl - 2.0 * med) / med).clamp(0.0, 1.0);
            let flat = ease((0.45 * med - sl) / (0.3 * med));
            let band = f < BAND_ON && n.at(fx + 300.0, fy, 0.6 * BAND) > 0.3 && n.at(fx + 700.0, fy, 20.0) > 0.25 + 0.6 * steep;
            let maze = (n.at(fx - 500.0, fy, 14.0) + 0.25 * n.at(fx, fy - 333.0, 5.0) - 0.62).abs() < 0.07;
            let on = if flat > 0.5 { maze } else { band };
            m.plants[i] = if on {
                // Thickest at the band's upslope edge, where the water
                // first reaches it. The game holds scrub to its kind's
                // and the soil's capacity (`plants::KIND`, `SOIL_CAP`), so
                // the densities are a share of that.
                let t = if flat > 0.5 { 0.8 } else { 1.0 - f / BAND_ON };
                let cap = SOIL_CAP[(g >> 4) as usize] * KIND[SCRUB as usize].cap;
                pack(SCRUB, cap * (0.7 + 0.3 * t))
            } else {
                0
            };
        }
    }
}

/// Map cells between two scrub bands on ground at the planet's middle
/// slope (`banded`). 44 and 56 were tried with a wider band (0.42 of the
/// step): the bands spread into blobs that follow the noise more than
/// the land, and at zoom 6 they read as patches, not bands.
const BAND: f32 = 36.0;
/// The share of each step that is scrub (`banded`): the rest is crust.
const BAND_ON: f32 = 0.36;

/// Map cells deep a wood's mantle of bushes (`understory`).
const MANTLE: f32 = 7.0;
/// Map cells past a grass patch's edge its tufts fray out (`understory`).
const FRAY: f32 = 9.0;
