//! **The endless mode's map** (2026-12-01, the owner's tower defense
//! mode; brainstorm `Reports/tower-defense-2026-12-01/`). His rulings,
//! 01:11Z: "you start like a normal planet 1 game. There are crystals in
//! your home base that you can put pumps on and defend. I don't want
//! Crystal spread across the map", and "we will build a new generator
//! based on our other planet generators but it will have some specifics
//! for this mode like crystals just in your starting area and other
//! things that would make for more fun defense".
//!
//! So the map is a meadow planet from the level generator (its ground,
//! water, rock, plants and landing), with its crystals taken away and two
//! kinds put back:
//!
//! - **Home crystals** (`HOME`), in a ring round the landing, close
//!   enough that one wall line can hold them all: the player's pumps.
//! - **Nests** (`NESTS`), the slime's sources, at the far ends of the
//!   map by walking distance from the landing and apart from each other,
//!   each a start of the slime (`Items::moulds`). Bigger and richer than a
//!   home crystal. The game seals them (`EndlessRules`): no pump, no
//!   drain, since the owner does not want the mode won by striking out
//!   ("I don't want this to become something where you're going out to
//!   strike and win the game. If it's just a source though, either a nest
//!   or pods or both work").
//!
//! The crystals' order is the game's: nests first, home crystals after,
//! so `crystal < NESTS` is a nest. (The world puts the crystal nearest the
//! first slime start first, `BigDish::map_piles`, which is the first nest
//! either way.)

use super::levelgen::{self, Biome, Planet, Rng};
use super::map::{Crystal, Map};

/// Home crystals round the landing.
pub const HOME: usize = 4;
/// The slime's sources.
pub const NESTS: usize = 3;
/// The map's area as a share of the designed maps' (planet 3's, a little
/// more room than planet 1's 0.6 for a defence and the walk in).
pub const AREA: f32 = 1.0;
/// Home crystals sit this far from the landing, map cells (the landing
/// to a crystal's middle), between the two: inside a ring a few walls
/// long.
const HOME_NEAR: f32 = 56.0;
const HOME_FAR: f32 = 96.0;
/// A nest's size and charge against the planet's median crystal.
const NEST_R: f32 = 1.4;
const NEST_CHARGE: f32 = 2.0;
/// A nest is at least this share of the farthest walk from the landing.
const NEST_FAR: f32 = 0.6;

const STREAM_ENDLESS: u64 = 31;

/// The endless map of `seed`: the planet, the nests first, then the home
/// crystals, each nest a start of the slime.
pub fn map(seed: u64) -> Map {
    let p = planet(seed);
    let mut m = levelgen::generate(&p);
    let mut r = Rng::new(seed, 1, STREAM_ENDLESS);
    let landing = m.items.landing.unwrap_or((m.w as f32 / 2.0, m.h as f32 / 2.0));
    // The planet's own crystals give the size and charge.
    let mut rs: Vec<f32> = m.items.crystals.iter().map(|c| c.r).collect();
    let mut qs: Vec<f32> = m.items.crystals.iter().map(|c| c.charge).collect();
    let median = |v: &mut Vec<f32>, or: f32| {
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(or)
    };
    let (cr, cq) = (median(&mut rs, 14.0), median(&mut qs, 1.0));
    m.items.crystals.clear();
    m.items.moulds.clear();
    let (bw, bh, open) = levelgen::walkable(&m, (m.w, m.h), true);
    let bin = (m.w / bw) as f32;
    let centre = |i: usize| (((i % bw) as f32 + 0.5) * bin, ((i / bw) as f32 + 0.5) * bin);
    let dist = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    // Open all round a disc of `rad` (a crystal must stand on ground the
    // squad and the slime can reach).
    let clear = |c: (f32, f32), rad: f32| {
        let (x0, x1) = (((c.0 - rad) / bin).floor().max(0.0) as usize, (((c.0 + rad) / bin) as usize).min(bw - 1));
        let (y0, y1) = (((c.1 - rad) / bin).floor().max(0.0) as usize, (((c.1 + rad) / bin) as usize).min(bh - 1));
        (y0..=y1).all(|by| (x0..=x1).all(|bx| dist(centre(by * bw + bx), c) > rad || open[by * bw + bx]))
    };
    let from = levelgen::walk_from(bw, bh, &open, landing);
    // Home crystals: the ring round the landing, a quarter turn apart from
    // a rolled start, each at the open place nearest its spot.
    let turn = r.range(0.0, std::f32::consts::TAU);
    let mut home: Vec<(f32, f32)> = Vec::new();
    for k in 0..HOME {
        let a = turn + k as f32 * std::f32::consts::TAU / HOME as f32;
        let want = (HOME_NEAR + HOME_FAR) / 2.0;
        let spot = (landing.0 + a.cos() * want, landing.1 + a.sin() * want);
        let best = (0..bw * bh)
            .filter(|&i| open[i] && from[i] != u32::MAX)
            .map(|i| (i, centre(i)))
            .filter(|&(_, c)| (HOME_NEAR..=HOME_FAR).contains(&dist(c, landing)))
            .filter(|&(_, c)| home.iter().all(|&h| dist(h, c) > 2.0 * cr + 16.0))
            .filter(|&(_, c)| clear(c, cr + 2.0))
            .min_by(|a, b| dist(a.1, spot).total_cmp(&dist(b.1, spot)));
        if let Some((_, c)) = best {
            home.push(c);
        }
    }
    // Nests: far by walking, then apart. Each pick takes the reachable
    // place, at least `NEST_FAR` of the farthest walk out, whose nearest
    // chosen nest is farthest (the first: the farthest walk).
    let far = from.iter().copied().filter(|&d| d != u32::MAX).max().unwrap_or(0) as f32;
    let nr = cr * NEST_R;
    // Each pick takes the place whose nearest chosen nest is farthest. If
    // the far ground can't hold all `NESTS` apart, look nearer and closer
    // together: the game seals crystals by index (`Game::sealed`, `c <
    // NESTS`), so a missing nest would seal a home crystal (the review
    // 12-01).
    let mut nests: Vec<(f32, f32)> = Vec::new();
    for (near, apart) in [(NEST_FAR, 4.0), (NEST_FAR * 0.6, 2.5), (0.3, 1.5), (0.0, 0.0)] {
        nests.clear();
        let cands: Vec<(f32, (f32, f32))> = (0..bw * bh)
            .filter(|&i| open[i] && from[i] != u32::MAX && from[i] as f32 >= near * far)
            .map(|i| (from[i] as f32, centre(i)))
            .filter(|&(_, c)| clear(c, nr + 2.0) && dist(c, landing) > 2.0 * HOME_FAR)
            .collect();
        for _ in 0..NESTS {
            let best = cands
                .iter()
                .filter(|&&(_, c)| nests.iter().all(|&n| dist(n, c) > apart * nr))
                .max_by(|a, b| {
                    let score = |&(d, c): &(f32, (f32, f32))| nests.iter().map(|&n| dist(n, c)).fold(d, f32::min);
                    score(a).total_cmp(&score(b))
                });
            if let Some(&(_, c)) = best {
                nests.push(c);
            }
        }
        if nests.len() == NESTS {
            break;
        }
    }
    // Still short (a map with no far ground at all): the nest goes where
    // the last one is, so the count holds.
    while !nests.is_empty() && nests.len() < NESTS {
        nests.push(nests[nests.len() - 1]);
    }
    for &c in &nests {
        m.items.crystals.push(Crystal { x: c.0, y: c.1, r: nr, charge: cq * NEST_CHARGE });
        m.items.moulds.push(c);
    }
    for &c in &home {
        m.items.crystals.push(Crystal { x: c.0, y: c.1, r: cr, charge: cq });
    }
    m
}

/// The endless planet's card: a meadow at the mode's area.
pub fn planet(seed: u64) -> Planet {
    Planet { seed, depth: 1, name: "Holdfast".to_string(), biome: Biome::Meadow, size: levelgen::size_of(AREA), gen: levelgen::Gen::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_crystals_ring_the_landing_and_nests_sit_far_out() {
        for seed in 1..40u64 {
            let m = map(seed);
            let l = m.items.landing.expect("a landing");
            let c = &m.items.crystals;
            assert_eq!(c.len(), HOME + NESTS, "seed {seed}: every crystal placed");
            assert_eq!(m.items.moulds.len(), NESTS, "seed {seed}: a slime start on each nest");
            for h in &c[NESTS..] {
                let d = (h.x - l.0).hypot(h.y - l.1);
                assert!((HOME_NEAR - 4.0..=HOME_FAR + 4.0).contains(&d), "seed {seed}: home crystal {d:.0} from the landing");
            }
            for n in &c[..NESTS] {
                let d = (n.x - l.0).hypot(n.y - l.1);
                assert!(d > 2.0 * HOME_FAR, "seed {seed}: nest only {d:.0} from the landing");
            }
        }
    }
}
