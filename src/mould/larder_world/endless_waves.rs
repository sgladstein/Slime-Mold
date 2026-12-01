//! **Where the endless mode's waves start, and what comes with them**
//! (2026-12-01, the open items after the owner's first game): slime pods
//! at the map's edges, and mini-boss waves.
//!
//! - **Pods** (`Endless::pods`): his brainstorm answer, 01:11Z, "If it's
//!   just a source though, either a nest or pods or both work". Two
//!   spots on open ground at the map's edge, far from the beacon by
//!   walking and from the nests, chosen as the game starts. They are no
//!   crystal: nothing feeds the slime there and nothing marks them but
//!   the slime itself. The nests refill the slime between waves
//!   (`Game::endless_home`); every `POD_EVERY` waves the pods wake
//!   `POD_SHARE` of its size more in the last `POD_LATE` seconds of the
//!   build phase, so the wave comes from a new side, and with every nest under the
//!   squad's guns the pods take all of it: a squad parked on the nests
//!   killed the new slime as it woke.
//! - **Mini-boss waves**: every `BOSS_EVERY` waves one mini-boss (one more
//!   every `BOSS_EVERY` after, at most `BOSS_MOST`) forms in one of the
//!   slime's biggest parts out of the squad's reach a few seconds after
//!   the wave sets off, its
//!   kind in turn from `BOSS_KINDS`: the Sapper eats into the walls, the
//!   Hunter and the Pinwheel come for the squad (the brainstorm's roster
//!   put the Sapper first, "Sapper at the walls").

use super::raids::{round_walk_walls, Way};
use super::{BossCause, BossKind, Endless, Game, Kind, World};

/// Every this many waves the pods wake `POD_SHARE` of the slime's size, in the
/// build phase's last `POD_LATE` seconds (spawned earlier, with no crystal
/// under it, it starves before the wave), from wave `POD_EVERY`.
pub const POD_EVERY: u32 = 3;
const POD_SHARE: f32 = 0.4;
const POD_LATE: f32 = 15.0;
/// How many pods, and their reach, dish cells (at 12 the pods woke 2,000
/// of their 13,600 in 15 s, at 24 4,500 in the first 10: film, run seed
/// 7, wave 3).
const PODS: usize = 2;
const POD_R: f32 = 24.0;
/// A pod sits within this share of the map's shorter side of its edge,
/// and this share of its diagonal from a nest or another pod.
const POD_EDGE: f32 = 0.08;
const POD_APART: f32 = 0.25;
/// Mini-boss waves.
pub const BOSS_EVERY: u32 = 5;
/// At most two: the march takes one of the engine's four lumps, and three
/// mini-bosses with it left none for a fruit or a boss still alive from
/// the wave before (`LUMPS`).
pub const BOSS_MOST: u32 = 2;
const BOSS_AFTER: f32 = 4.0;
const BOSS_TRIES: f32 = 30.0;
pub const BOSS_KINDS: [BossKind; 3] = [BossKind::Sapper, BossKind::Hunter, BossKind::Pinwheel];
/// A spot the refill wakes slime on: its middle (fine cells) and reach
/// (dish cells).
type Spot = ((f32, f32), f32);
/// A nest this share covered is packed (`Game::refill_spots`).
const NEST_FULL: f32 = 0.7;
/// New slime wakes within this many of a nest's radii of its middle.
const NEST_SPREAD: f32 = 6.0;

impl<W: World> Game<W> {
    /// The pods' spots (fine cells): on the slime's ground at the map's
    /// edge, the farthest walk from `from` first, each `POD_APART` from the
    /// nests and the pods before it. Empty where the world has no ground.
    pub(super) fn endless_pods(&self, from: (f32, f32)) -> Vec<(f32, f32)> {
        let Some((ground, w, h)) = self.world.raid_ground() else { return Vec::new() };
        if ground.len() != w * h || w == 0 || h == 0 {
            return Vec::new();
        }
        // Walking distance from the beacon, four ways.
        let start = (from.1.max(0.0) as usize).min(h - 1) * w + (from.0.max(0.0) as usize).min(w - 1);
        let mut dist = vec![u32::MAX; w * h];
        let mut q = std::collections::VecDeque::new();
        dist[start] = 0;
        q.push_back(start);
        while let Some(i) = q.pop_front() {
            let (x, y) = (i % w, i / w);
            let d = dist[i] + 1;
            let mut go = |j: usize| {
                if ground[j] && dist[j] == u32::MAX {
                    dist[j] = d;
                    q.push_back(j);
                }
            };
            if x > 0 {
                go(i - 1);
            }
            if x + 1 < w {
                go(i + 1);
            }
            if y > 0 {
                go(i - w);
            }
            if y + 1 < h {
                go(i + w);
            }
        }
        let edge = (POD_EDGE * w.min(h) as f32) as usize;
        let apart = POD_APART * (w as f32).hypot(h as f32);
        let mut taken: Vec<(f32, f32)> = self.world.crystals().iter().map(|c| c.0).take(crate::mould::endless_map::NESTS).collect();
        let mut cells: Vec<(u32, usize)> = (0..w * h)
            .filter(|&i| dist[i] != u32::MAX && {
                let (x, y) = (i % w, i / w);
                x < edge || y < edge || x + edge >= w || y + edge >= h
            })
            .map(|i| (dist[i], i))
            .collect();
        cells.sort_unstable_by_key(|c| std::cmp::Reverse(c.0));
        let mut pods = Vec::new();
        for (_, i) in cells {
            if pods.len() >= PODS {
                break;
            }
            let p = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            if taken.iter().all(|t| (t.0 - p.0).hypot(t.1 - p.1) >= apart) {
                taken.push(p);
                pods.push(p);
            }
        }
        pods
    }

    /// Whether a live soldier's guns, or a standing turret's, reach within
    /// `r` (fine cells) of `at` (turrets ringing a nest left it "free",
    /// and the refill woke into their fire: the adversarial review, 12-01).
    fn under_guns(&self, at: (f32, f32), r: f32) -> bool {
        let sc = self.s();
        let b = self.rules.build;
        let reach = |k: Kind| match k {
            Kind::Turret => Some(b.turret_range),
            Kind::Mortar => Some(b.mortar_range),
            Kind::Sprayer => Some(b.sprayer_range),
            Kind::Hunter => Some(b.hunter_range),
            _ => None,
        };
        self.soldiers.iter().any(|s| s.alive && (s.x - at.0).hypot(s.y - at.1) <= r + self.gun_range(s.squad as usize) * sc)
            || self.buildings.iter().any(|t| t.alive && t.up() && reach(t.kind).is_some_and(|g| (t.at.0 - at.0).hypot(t.at.1 - at.1) <= r + g * sc))
    }

    /// Where the refill for wave `n` wakes now and the size it fills the
    /// slime to, with `left` seconds of its waking to go (a break's, or the
    /// wave's own first seconds, `Game::endless_home`): the barest nest no gun
    /// covers (the barest of all if every one is covered and no pod is
    /// free), or the free pods while every nest is covered or, late in the
    /// break, packed; each with its reach (dish cells). In a pod wave's last `POD_LATE` seconds the pods wake
    /// `POD_SHARE` of the size on top of the slime there is (`pod_base`,
    /// its mass as they began): only filling the nests' shortfall, they
    /// woke next to nothing once the slime had regrown on its own (film,
    /// run seed 7, wave 3: 32,000 of 34,000 already).
    pub(super) fn refill_spots(&self, e: &mut Endless, left: f32, n: u32) -> (Vec<Spot>, u32) {
        let want = self.endless_want();
        let sc = self.world.scale();
        let covered = self.world.crystal_covered_each();
        let cells = self.world.crystal_cells_each();
        // Each nest with its share covered, the barest first.
        let mut nests: Vec<(Spot, f32, bool)> = self
            .world
            .crystals()
            .iter()
            .take(crate::mould::endless_map::NESTS)
            .enumerate()
            .map(|(j, c)| {
                let cover = covered.get(j).copied().unwrap_or(0) as f32 / cells.get(j).copied().unwrap_or(1).max(1) as f32;
                let free = !self.ceiling.guarded.get(j).copied().unwrap_or(false) && !self.under_guns(c.0, self.world.crystal_r(j));
                ((c.0, (NEST_SPREAD * self.world.crystal_r(j) / sc).max(2.0)), cover, free)
            })
            .collect();
        nests.sort_by(|a, b| a.1.total_cmp(&b.1));
        let free_pods: Vec<Spot> = e.pods.iter().filter(|&&p| !self.under_guns(p, POD_R * sc)).map(|&p| (p, POD_R)).collect();
        let late = left <= POD_LATE && !free_pods.is_empty();
        if late && n.is_multiple_of(POD_EVERY) {
            let base = *e.pod_base.get_or_insert(self.world.mass() as u32);
            return (free_pods, want.max(base + (POD_SHARE * want as f32) as u32));
        }
        let free_nest = nests.iter().find(|n| n.2);
        if free_nest.is_none() && !free_pods.is_empty() {
            return (free_pods, want);
        }
        // The barest free nest; with every nest packed, the pods take the
        // rest late in the break: on packed nests nothing lands (film, run
        // seed 7: 26,600 walkers before wave 6 against 51,000 wanted, 200
        // more in 20 s).
        let nest = free_nest.or(nests.first());
        if late && nest.is_none_or(|n| n.1 >= NEST_FULL) {
            return (free_pods, want);
        }
        (nest.map(|n| vec![n.0]).unwrap_or_default(), want)
    }

    /// The mini-bosses wave `n` brings.
    pub fn endless_bosses(n: u32) -> u32 {
        // Only every `BOSS_EVERY`th wave (without the test, every wave
        // from 5 brought them: the adversarial review, 12-01).
        if n == 0 || !n.is_multiple_of(BOSS_EVERY) {
            return 0;
        }
        (n / BOSS_EVERY).min(BOSS_MOST)
    }

    /// Once a game second in a wave: its mini-bosses form, `BOSS_AFTER`
    /// seconds on (the march has formed by then and holds its lump), each
    /// in one of the slime's biggest parts no soldier reaches, tried for
    /// `BOSS_TRIES` seconds (a lump forming on a march, a ripening fruit or
    /// too few walkers is refused, `Game::form_boss`).
    pub(super) fn endless_boss(&mut self, e: &mut Endless, t: f32) {
        if e.bosses_due == 0 || t < e.began + BOSS_AFTER {
            return;
        }
        if t > e.began + BOSS_AFTER + BOSS_TRIES {
            e.bosses_due = 0;
            return;
        }
        // In the slime's biggest parts out of the squad's reach (at a nest
        // the slime has left for the wave, it formed of a few walkers and
        // broke at its first second).
        let mut parts = self.slime_parts();
        parts.sort_unstable_by_key(|p| std::cmp::Reverse(p.walkers));
        let spots: Vec<(f32, f32)> = parts.iter().filter(|p| !self.under_guns(p.centre, p.r)).take(3).map(|p| p.centre).collect();
        let kind = BOSS_KINDS[(e.bosses_formed as usize) % BOSS_KINDS.len()];
        let forced = self.rules.boss.kind;
        self.rules.boss.kind = kind as u8 as f32;
        let reach = self.rules.boss.reach;
        for p in spots {
            if self.form_boss(p, reach, BossCause::Staged) {
                e.bosses_due -= 1;
                e.bosses_formed += 1;
                break;
            }
        }
        self.rules.boss.kind = forced;
    }

    /// **Walls cost steps** (the owner's card, 2026-12-01 18:10Z): the
    /// walking each closed fine cell of the player's walls is worth to the
    /// slime's ways to the beacon (`raids::round_walk_walls`),
    /// `EndlessRules::wall_walk` fine cells at a plain wall's health and
    /// as much more as the wall is hardened (`Game::wall_full`), 0 off a
    /// wall. Doors are walls to the slime. Rubble is open ground already.
    /// Empty off the mode, at a `wall_walk` of 0, or with no wall standing.
    fn wall_walk(&self, ground: &[bool]) -> Vec<u32> {
        let k = self.rules.endless.wall_walk;
        let (w, h) = self.world.size();
        if !self.rules.endless.on || k <= 0.0 || ground.len() != w * h {
            return Vec::new();
        }
        let walls: Vec<usize> = (0..self.buildings.len()).filter(|&b| self.buildings[b].alive && matches!(self.buildings[b].kind, Kind::Wall { .. })).collect();
        if walls.is_empty() {
            return Vec::new();
        }
        let s = self.s();
        let plain = self.wall_full(1).max(1.0);
        let mut out = vec![0u32; w * h];
        for b in walls {
            let cost = (k * self.wall_full(self.buildings[b].level) / plain).round().max(1.0) as u32;
            let (a, z) = self.wall_band(b);
            for i in super::wall_footprint(s, (w, h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), self.rules.wall_width) {
                if !ground[i] {
                    out[i] = out[i].max(cost);
                }
            }
        }
        out
    }

    /// The slime's walking distance to `to` (fine cells) with the player's
    /// walls crossed at their cost (`wall_walk`), out to `limit` fine cells
    /// of walking, built off the frame; None off the mode or with no wall,
    /// where the plain ways stand. Walls had closed the ways: walled in,
    /// the beacon's field held nothing outside them, the calm slime felt no
    /// pull at all and the march went at the beacon in a straight line
    /// (`raids::down_way` with no way), so the owner's base drew little
    /// once he had walled it (his 12-01 18:05Z note).
    pub(super) fn walled_way(&self, to: (f32, f32), limit: u32) -> Option<Way> {
        let (ground, w, h) = self.slime_ground()?;
        let walls = self.wall_walk(&ground);
        if walls.is_empty() {
            return None;
        }
        let at = super::raid_cell(to, (w, h));
        Some(Way::start_with(move || round_walk_walls(&ground, &walls, w, h, &[(at, 0)], limit)))
    }

    /// The beacon's pull in a wave (`time_lure_paths`): its walking
    /// distance out to `reach` fine cells, walls crossed at their cost
    /// (`wall_walk`), steepened `EndlessRules::pull` times so the calm
    /// slime leans toward it that much harder than toward a lure (a
    /// walker leans by the field's fall across its sensors, x the lure's
    /// weight).
    pub(super) fn beacon_way(&self, to: (f32, f32), reach: u32) -> Option<Way> {
        let (ground, w, h) = self.slime_ground()?;
        let walls = self.wall_walk(&ground);
        let k = self.rules.endless.pull.max(0.0);
        let at = super::raid_cell(to, (w, h));
        Some(Way::start_with(move || {
            let mut d = round_walk_walls(&ground, &walls, w, h, &[(at, 0)], reach);
            if k != 1.0 {
                for v in d.iter_mut().filter(|v| **v != u32::MAX) {
                    *v = (*v as f32 * k).min(u32::MAX as f32 / 2.0) as u32;
                }
            }
            d
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::raids::{round_walk, round_walk_walls};

    /// **Walls cost steps** (`round_walk_walls`): a wall 4 fine cells thick
    /// down a field with a gap at its far end. Rock to the way (no cost),
    /// the far side is reached only round by the gap; at a low cost the
    /// way goes straight through the wall, cheaper than the gap; at a high
    /// one, round by the gap as through rock; and with no wall given the
    /// search is the lure's own.
    #[test]
    fn walls_cost_steps_and_a_short_gap_wins() {
        let (w, h) = (80usize, 40usize);
        let mut open = vec![true; w * h];
        let mut walls = vec![0u32; w * h];
        for y in 0..34 {
            for x in 40..44 {
                open[y * w + x] = false;
            }
        }
        let mut field = |cost: u32| {
            for y in 0..34 {
                for x in 40..44 {
                    walls[y * w + x] = cost;
                }
            }
            round_walk_walls(&open, &walls, w, h, &[(70, 0)], u32::MAX)
        };
        let rock = round_walk(&open, w, h, &[70], u32::MAX);
        let block = |x: usize, y: usize| (y / 2) * w.div_ceil(2) + x / 2;
        let far = block(10, 2);
        assert!(rock[far] != u32::MAX, "round by the gap");
        assert!(rock[block(41, 10)] == u32::MAX, "the wall itself is closed as rock");
        let cheap = field(2);
        assert!(cheap[far] + 15 < rock[far], "a cheap wall is crossed: {} against {} round", cheap[far], rock[far]);
        assert!(cheap[block(41, 10)] != u32::MAX, "the wall is on the way");
        let dear = field(100);
        assert_eq!(dear[far], rock[far], "a dear wall: round by the gap");
        assert!(dear[block(41, 10)] > rock[far], "its cells cost more than the way round");
        assert_eq!(round_walk_walls(&open, &[], w, h, &[(70, 0)], 60), round_walk(&open, w, h, &[70], 60), "no walls: the lure's search");
    }
}
