//! **Walls cost the slime steps** (2026-12-01; the owner's card 18:10Z,
//! "Walls cost steps (cheapest way)", after his 18:05Z note on the endless
//! mode: "with an open path to my base, the slime follows it, but when I
//! built walls around everything, the slimes drive to attack my base was
//! way down").
//!
//! The slime's ways are walking distances built on `Game::slime_ground`,
//! where the player's walls are closed like rock: walled in, every block
//! outside read `u32::MAX`, so nothing outside was pulled and a march went
//! at its target in a straight line (`raids::down_way` with no way). Here
//! a wall is a long way round instead (`raids::round_walk_walls`): each
//! cell of it is worth `Rules::wall_walk` fine cells of walking at a plain
//! wall's health, more as hardened, so the slime takes a gap when its
//! detour is shorter and otherwise packs on the wall's cheapest stretch and
//! bites through. Raids and lures go by it (`Game::send_raid`,
//! `Game::time_lure_paths`); the charges' and the far smell's ways do not.
//! On in the endless mode (`run::ENDLESS_WALL_WALK`); on the planets an
//! Experiments row (`walls_cost`, his 19:20Z ask) until he has played it.

use super::raids::{round_walk_walls, Way};
use super::{Game, Kind, World};

impl<W: World> Game<W> {
    /// The walking each closed fine cell of the player's walls is worth to
    /// the slime's ways (`raids::round_walk_walls`), `Rules::wall_walk`
    /// fine cells at a plain wall's health and as much more as the wall is
    /// hardened (`Game::wall_full`), 0 off a wall. Doors are walls to the
    /// slime. Rubble is open ground already. Empty at a `wall_walk` of 0
    /// or with no wall standing.
    fn wall_walk(&self, ground: &[bool]) -> Vec<u32> {
        let k = self.rules.wall_walk;
        let (w, h) = self.world.size();
        if k <= 0.0 || ground.len() != w * h {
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

    /// The slime's walking distance to the nearest of `to` (fine cells,
    /// x | y << 16) with the player's walls crossed at their cost
    /// (`wall_walk`), out to `limit` fine cells of walking, built off the
    /// frame; None at a `wall_walk` of 0 or with no wall, where the plain
    /// ways stand (a raid's `big::raid_field_for`, a lure's `round_walk`).
    pub(super) fn walled_way(&self, to: Vec<u32>, limit: u32) -> Option<Way> {
        let (ground, w, h) = self.slime_ground()?;
        let walls = self.wall_walk(&ground);
        if walls.is_empty() {
            return None;
        }
        let from: Vec<(u32, u32)> = to.into_iter().map(|c| (c, 0)).collect();
        Some(Way::start_with(move || round_walk_walls(&ground, &walls, w, h, &from, limit)))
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
