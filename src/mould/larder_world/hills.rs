//! **Height changes play** (owner's card 2026-12-04 07:00Z, "Should real
//! height change play, or only how planets look for now?": "Change play
//! too"). The planet's land (`BigDish::elev`, `wiki/world/height.md`)
//! does two things to the squad:
//!
//! 1. **Uphill is slow, downhill a little quick.** A soldier's top speed
//!    is divided by `1 + climb x rise` (rise: height gained a cell along
//!    where it walks) and, going down, grows by `descend x fall`, at most
//!    `descend_max`. The slope is read across `base` dish cells either side,
//!    so a terraced hill (flat treads, steep banks, `levelgen::relief`)
//!    reads as the hill it is, not as walk, crawl, walk at every bank.
//!    The squad's anchor walks by the same rule uphill, so a squad slows
//!    as one going up and its members aren't left reaching for places
//!    ahead; downhill it keeps its pace (`squad_turn`: quicker, it strung
//!    its members out), and only its members' catching up is quicker.
//! 2. **High ground sees farther.** A soldier's reach (its read of the
//!    slime, where it fires, how far a shot flies, its defend reach) grows
//!    by `sight` a dish cell that its ground stands above the land round
//!    it, at most `sight_max`. "Round it" is two rings of points at half
//!    and the whole of `sight_r`: a hilltop or ridge stands above them, a
//!    steady slope doesn't (its rings average out to its own height), a
//!    hollow reads below and gets nothing taken off.
//!
//! On flat or designed maps and the range box the field is empty: level
//! ground everywhere, and both factors are exactly 1, so every test and
//! census on those maps plays as before.
//!
//! Path maps don't weigh slope (a walk goes the short way over a hill,
//! slower); the walking maps' costs are Squad lane work for later if
//! routes over hills read wrong in play.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HillRules {
    /// Uphill: top speed over `1 + climb x rise` (rise a cell along the
    /// heading). 0: slopes don't slow.
    pub climb: f32,
    /// Downhill: top speed times `1 + descend x fall`, at most
    /// `descend_max`.
    pub descend: f32,
    pub descend_max: f32,
    /// Dish cells either side the slope is read across.
    pub base: f32,
    /// Reach gained a dish cell of height over the ground round a soldier,
    /// as a share of its reach. 0: height doesn't stretch reach.
    pub sight: f32,
    pub sight_max: f32,
    /// Dish cells out to the outer ring of the ground a soldier's height
    /// is compared with.
    pub sight_r: f32,
}

impl Default for HillRules {
    fn default() -> Self {
        // Planets 1-8 (seed 1, 12-04): walkable slope p50 0.01-0.20, p90
        // 0.18-0.39 a cell; ground over its 24-cell rings p90 0.2-1.3, p99
        // 0.7-2.5, most 1.3-4.2 dish cells. So a common hill (0.3) walks
        // up at 0.63 and down at 1.15, and a hilltop in the top tenth
        // reaches about a quarter farther, the top hundredth near a half.
        HillRules { climb: 2.0, descend: 0.5, descend_max: 0.2, base: 2.0, sight: 0.2, sight_max: 0.5, sight_r: 24.0 }
    }
}

/// Points on each ring of `Game::high_ground`.
const RING: usize = 12;

impl<W: World> Game<W> {
    /// The land's height at fine point `p`, fine cells (bilinear between
    /// cell centres), or None on a flat map or off it.
    pub fn land_height(&self, p: (f32, f32)) -> Option<f32> {
        let e = self.world.elev();
        let (w, h) = self.world.size();
        if e.len() != w * h || w < 2 || h < 2 {
            return None;
        }
        let (x, y) = (p.0 - 0.5, p.1 - 0.5);
        if !(x > -1.0 && y > -1.0 && x < w as f32 && y < h as f32) {
            return None;
        }
        let (x, y) = (x.clamp(0.0, (w - 1) as f32), y.clamp(0.0, (h - 1) as f32));
        let (x0, y0) = ((x as usize).min(w - 2), (y as usize).min(h - 2));
        let (tx, ty) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| e[y * w + x] as f32;
        let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * tx;
        let bot = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * tx;
        Some((top + (bot - top) * ty) * crate::world::look::ELEV_FULL / 65535.0)
    }

    /// The land's slope at fine point `p` (height a cell, east and
    /// south), read across `HillRules::base` either side; level off the
    /// map's edge and on a flat map.
    pub fn land_slope(&self, p: (f32, f32)) -> (f32, f32) {
        let b = (self.rules.hill.base * self.s()).max(0.5);
        let h = |x: f32, y: f32| self.land_height((x, y));
        let Some(here) = h(p.0, p.1) else { return (0.0, 0.0) };
        // One side off the map: the other side and here.
        let along = |a: Option<f32>, z: Option<f32>| match (a, z) {
            (Some(a), Some(z)) => (z - a) / (2.0 * b),
            (Some(a), None) => (here - a) / b,
            (None, Some(z)) => (z - here) / b,
            (None, None) => 0.0,
        };
        (along(h(p.0 - b, p.1), h(p.0 + b, p.1)), along(h(p.0, p.1 - b), h(p.0, p.1 + b)))
    }

    /// A walker's top speed at fine point `p` heading `dir` (any length),
    /// as a share of its speed on level ground (`HillRules`): under 1
    /// uphill, a little over 1 downhill, 1 standing or on a flat map.
    pub fn climb(&self, p: (f32, f32), dir: (f32, f32)) -> f32 {
        let hr = self.rules.hill;
        let l = dir.0.hypot(dir.1);
        if l < 1e-6 || hr.climb <= 0.0 && hr.descend <= 0.0 {
            return 1.0;
        }
        let g = self.land_slope(p);
        let rise = (g.0 * dir.0 + g.1 * dir.1) / l;
        if rise > 0.0 {
            1.0 / (1.0 + hr.climb.max(0.0) * rise)
        } else {
            1.0 + (hr.descend.max(0.0) * -rise).min(hr.descend_max.max(0.0))
        }
    }

    /// How far fine point `p` stands above the land round it, dish cells:
    /// its height less the mean of two rings of `RING` points at half and
    /// the whole of `HillRules::sight_r` (points off the map left out).
    /// 0 on a flat map.
    pub fn high_ground(&self, p: (f32, f32)) -> f32 {
        let Some(here) = self.land_height(p) else { return 0.0 };
        let sc = self.s();
        let r = self.rules.hill.sight_r * sc;
        let (mut sum, mut n) = (0.0, 0.0);
        for (k, f) in [(0usize, 0.5f32), (1, 1.0)] {
            for i in 0..RING {
                // The outer ring turned half a step from the inner.
                let a = (i as f32 + 0.5 * k as f32) / RING as f32 * std::f32::consts::TAU;
                if let Some(v) = self.land_height((p.0 + a.cos() * r * f, p.1 + a.sin() * r * f)) {
                    sum += v;
                    n += 1.0;
                }
            }
        }
        if n == 0.0 {
            return 0.0;
        }
        (here - sum / n) / sc
    }

    /// What high ground stretches soldier `k`'s reach by (`HillRules`):
    /// 1 on level or low ground, up to `1 + sight_max` on a hilltop.
    pub fn high_reach(&self, k: usize) -> f32 {
        let hr = self.rules.hill;
        let Some(s) = self.soldiers.get(k) else { return 1.0 };
        if hr.sight <= 0.0 {
            return 1.0;
        }
        let key = [s.x, s.y, hr.sight, hr.sight_max, hr.sight_r];
        if let Some(&(at, v)) = self.high_memo.borrow().get(k) {
            if at == key {
                return v;
            }
        }
        let v = 1.0 + (hr.sight * self.high_ground((s.x, s.y))).clamp(0.0, hr.sight_max.max(0.0));
        let mut m = self.high_memo.borrow_mut();
        if m.len() <= k {
            m.resize(self.soldiers.len().max(k + 1), ([f32::NAN; 5], 1.0));
        }
        m[k] = (key, v);
        v
    }

    /// Soldier `k`'s reach, dish cells: its squad's gun's (`gun_range`)
    /// stretched by its high ground (`high_reach`).
    pub fn soldier_reach(&self, k: usize) -> f32 {
        let q = self.soldiers.get(k).map_or(0, |s| s.squad as usize);
        self.gun_range(q) * self.high_reach(k)
    }
}

#[cfg(test)]
mod tests {
    use super::super::move_tests::move_game;
    use super::super::narrow_tests::door_map;
    use super::*;
    use crate::mould::map;

    /// Plain ground (no rock), its height `f(x, y)` map cells at map cell
    /// (x, y); None: level.
    fn land(f: Option<&dyn Fn(f32, f32) -> f32>) -> map::Map {
        let mut m = door_map(100.0, 0.0, 0.0);
        if let Some(f) = f {
            m.height = (0..m.w * m.h).map(|i| (f((i % m.w) as f32, (i / m.w) as f32) / map::HEIGHT_FULL * 65535.0).clamp(0.0, 65535.0) as u16).collect();
        }
        m
    }

    /// Game seconds squad 0 (8 soldiers, from the landing) takes to bring
    /// its middle within 2 dish cells of the landing moved `dy` dish cells.
    fn walk_time(m: &map::Map, dy: f32) -> f32 {
        let mut g = move_game(m, 3, 8);
        let sc = g.s();
        let from = g.middle(0).expect("a squad");
        let to = (from.0, from.1 + dy * sc);
        g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
        let t0 = g.time();
        for _ in 0..60 * g.rules.tps / g.rules.frame_ticks {
            g.step();
            let at = g.middle(0).expect("a squad");
            if (at.0 - to.0).hypot(at.1 - to.1) <= 2.0 * sc {
                return g.time() - t0;
            }
        }
        f32::INFINITY
    }

    #[test]
    fn a_squad_walks_up_a_hill_slower_and_down_it_quicker() {
        // Rising 0.2 a cell to the south (+y).
        let ramp = |_x: f32, y: f32| 0.2 * y;
        let (flat, hill) = (land(None), land(Some(&ramp)));
        let level = walk_time(&flat, 25.0);
        let up = walk_time(&hill, 25.0);
        let down = walk_time(&hill, -25.0);
        println!("25 dish cells: level {level:.2} s, up {up:.2} s, down {down:.2} s");
        assert!(level.is_finite() && up.is_finite() && down.is_finite());
        // At 0.2 a cell uphill a soldier's top speed is 1 / 1.4 of level.
        assert!(up > 1.2 * level, "uphill is slower: {up} vs {level}");
        assert!(down < level, "downhill is a little quicker: {down} vs {level}");
    }

    #[test]
    fn a_soldier_on_a_hilltop_reaches_farther() {
        // A cone 10 dish cells high at the landing (map 300, 500), falling
        // 0.25 a cell.
        let cone = |x: f32, y: f32| (40.0 - 0.25 * (x - 300.0).hypot(y - 500.0)).max(0.0);
        let mut g = move_game(&land(Some(&cone)), 3, 4);
        let sc = g.s();
        let k = g.members(0)[0];
        // Stand it on the top.
        (g.soldiers[k].x, g.soldiers[k].y) = (300.0 / map::MAP_SCALE * sc, 500.0 / map::MAP_SCALE * sc);
        let top = g.high_ground((g.soldiers[k].x, g.soldiers[k].y));
        assert!(top > 3.0, "the top stands well over its rings: {top}");
        let high = g.high_reach(k);
        assert!((high - 1.0 - g.rules.hill.sight_max).abs() < 1e-4, "capped at the most: {high}");
        assert!(g.soldier_reach(k) > 1.4 * g.gun_range(0));
        // Off the cone, on the level ground beyond it: its plain reach.
        (g.soldiers[k].x, g.soldiers[k].y) = (900.0 / map::MAP_SCALE * sc, 200.0 / map::MAP_SCALE * sc);
        assert_eq!(g.high_reach(k), 1.0);
        // At the cone's foot, below the rings' mean: low ground takes nothing.
        (g.soldiers[k].x, g.soldiers[k].y) = (450.0 / map::MAP_SCALE * sc, 500.0 / map::MAP_SCALE * sc);
        assert!(g.high_ground((g.soldiers[k].x, g.soldiers[k].y)) < 0.0);
        assert_eq!(g.high_reach(k), 1.0);
    }

    /// A cliff right across the map at map y 540-544 (a scarp's face: rock
    /// with `SCARP_FACE`), the land 30 map cells high north of it, the
    /// landing's side, and 8 south.
    fn cliff() -> map::Map {
        let mut m = land(Some(&|_x: f32, y: f32| if y < 540.0 { 30.0 } else if y > 544.0 { 8.0 } else { 30.0 - 22.0 * (y - 540.0) / 4.0 }));
        m.scarp = vec![0; m.w * m.h];
        for y in 540..=544 {
            for x in 0..m.w {
                m.ground[y * m.w + x] = map::G_ROCK;
                m.scarp[y * m.w + x] = map::SCARP_FACE | 1;
            }
        }
        m
    }

    #[test]
    fn a_soldier_shoots_down_a_cliff_not_up_it() {
        // The owner, 12-05 06:14Z: "Also you cannot shot down a cliff that
        // doesn't play right".
        let mut g = move_game(&cliff(), 3, 4);
        let sc = g.s();
        let at = |x: f32, y: f32| (x / map::MAP_SCALE * sc, y / map::MAP_SCALE * sc);
        let (top, foot) = (at(300.0, 525.0), at(300.0, 590.0));
        assert!(!g.world.faces().is_empty(), "the face is marked");
        assert!(!g.world.clear(at(300.0, 542.0).0, at(300.0, 542.0).1), "the face is rock to a shot as to a walker");
        assert!(g.clear_line(top, foot), "from the top a line goes down the face");
        assert!(!g.clear_line(foot, top), "from the foot the face stops it");
        // Across the face at a slant too, and the bullets as the lines.
        assert!(g.clear_line(top, at(380.0, 600.0)));
        let shot = |from: (f32, f32), to: (f32, f32)| ShotIn { from, to, r: 1.0, over: false };
        let (legs, _) = g.fly(vec![shot(top, foot), shot(foot, top)], &[(None, 0, None), (None, 0, None)], &[], 50.0);
        assert!((legs[0].to.1 - foot.1).abs() < 1e-3, "down: flies to its end {:?}", legs[0]);
        assert!(legs[1].to.1 > at(0.0, 540.0).1 && legs[1].to.1 < at(0.0, 546.0).1, "up: ends on the face {:?}", legs[1]);
        // A squad's sight in the frame: down the face, not up it.
        let (w, _) = g.world.size();
        let d = &g.world;
        let cell = |p: (f32, f32)| (p.0 as i64, p.1 as i64);
        let agar: Vec<bool> = (0..g.world.size().0 * g.world.size().1).map(|i| d.clear((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect();
        assert!(crate::mould::squad::sees_from(w, &agar, &[], d.faces(), d.elev(), cell(top), cell(foot)));
        assert!(!crate::mould::squad::sees_from(w, &agar, &[], d.faces(), d.elev(), cell(foot), cell(top)));
    }

    #[test]
    fn level_ground_changes_nothing() {
        let g = move_game(&land(None), 3, 4);
        assert!(g.world.elev().is_empty(), "a map with no height is level");
        let k = g.members(0)[0];
        let p = (g.soldiers[k].x, g.soldiers[k].y);
        assert_eq!(g.climb(p, (1.0, 0.3)), 1.0);
        assert_eq!(g.high_reach(k), 1.0);
        assert_eq!(g.soldier_reach(k), g.gun_range(0));
    }
}
