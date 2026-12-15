//! **The biting front** (2026-12-09, the thread "Find what makes slime
//! fights fun"; `Rules::front`): the slime attacks when its own body says
//! so, in place of the raid timer.
//!
//! The owner ruled on 12-04 (19:02Z) that new slime behaviours come from
//! the simulation only, fields and local walker rules, with no hardcoded
//! clocks or switches, and on 12-07 that the slime should attack in waves
//! and lunges, by slime type or fight stage. The raid timer was a clock
//! that picked a target for the slime. Here the engine does it all
//! (engine.wgsl's Params, "The biting front"):
//!
//! 1. A walker fed but unable to bud (the birth ceiling holds it) marks
//!    its cell, and the marks spread and fade into the muster field.
//! 2. Where the muster passes nine tenths, its fed walkers fire, and a
//!    call runs through the ripe patch so it goes at once. They march to
//!    a ring just past the nearest soldier's gun range and hold there.
//! 3. Where enough hold (the mass field over one a cell), they lunge for
//!    the nearest soldier together for ten seconds, passing through their
//!    own body, and each bites by the food it carries.
//!
//! This file only reads what the engine counts (`World::front_now`: the
//! walkers lunging and their centre, once a frame) to give the game what a
//! raid gave it: a wave the guns beat drops a raid's core (`cores.rs`, as a
//! raid that met the squad), the sound's alarm, and the play log's line.
//!
//! The lab's four rounds (`Reports/attacks-waves-2026-12-09/`): a plain
//! muster made waves on a clock and did no harm; muster by the squad's
//! smell came in a trickle; the massed front arrived as one body and kept
//! the slime, but bit little; biting by fuel made it hurt (the lab's f4L,
//! 0-10 soldiers killed a planet 1 bot game on three of four maps where
//! the raid timer's waves killed none). Still open: its waves come about
//! every 150 s (the muster's time to fill), and long lunges cost the slime
//! about two fifths of its size by 10:00.

use super::{Game, MarchEnd, MarchHow, World};

/// The front's waves as the game saw them (`Game::front`).
#[derive(Clone, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Front {
    /// Every wave, oldest first.
    pub waves: Vec<FrontWave>,
    /// A wave is lunging now, its count at the last look, and whether it
    /// was handed to the cores yet (once past its most).
    live: bool,
    last: u32,
    told: bool,
}

/// One wave: the tick it was first seen lunging, its most walkers lunging
/// at once and their centre then (fine cells).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FrontWave {
    pub tick: u64,
    pub most: u32,
    pub at: (f32, f32),
}

/// The cornered front's time constant never under this share of its own
/// (`Rules::front_corner`): at 0.1 a 60 s muster still takes 6 s.
const CORNER_FLOOR: f32 = 0.1;
/// Nor its go line under this share of the tier's (`front_corner_mass`).
const CORNER_MASS_FLOOR: f32 = 0.2;

/// The slime's share left for the cornered front (`Rules::front_corner`):
/// max(mass / peak, 1 - killed / peak), so only the squad's cut counts,
/// and under `onset` (0 or 1: from the peak on) that over the onset, at
/// most 1.
pub(super) fn corner_share(mould: usize, peak: usize, killed: u32, onset: f32) -> f32 {
    if peak == 0 {
        return 1.0;
    }
    let p = peak as f32;
    let left = (mould as f32 / p).max(1.0 - killed as f32 / p).clamp(0.0, 1.0);
    if onset > 0.0 && onset < 1.0 { (left / onset).min(1.0) } else { left }
}

impl<W: World> Game<W> {
    /// Whether this game's slime attacks by its front (`Rules::front`), not
    /// the raid timer: only on a world that can play it.
    pub fn front_on(&self) -> bool {
        self.rules.front > 0.0 && self.world.can_front()
    }

    /// Once a game second, before `time_raids`: the front's dial to the
    /// engine, and its waves read.
    pub(super) fn time_front(&mut self) {
        let mut tau = if self.front_on() { self.rules.front } else { 0.0 };
        // The cornered slime gathers faster (`Rules::front_corner`).
        let r = &self.rules;
        if tau > 0.0 && (r.front_corner > 0.0 || r.front_corner_mass > 0.0) {
            let share = corner_share(self.mould, self.peak, self.killed, r.front_corner_onset);
            if r.front_corner > 0.0 {
                tau *= share.powf(r.front_corner).max(CORNER_FLOOR);
            }
            if r.front_corner_mass > 0.0 {
                self.world.set_front_mass(share.powf(r.front_corner_mass).max(CORNER_MASS_FLOOR));
            }
        }
        self.world.set_front(tau);
        let Some(f) = self.world.front_now() else {
            self.front.live = false;
            self.front.last = 0;
            return;
        };
        let now = self.world.ticks();
        if f.lunging > 0 {
            if !self.front.live {
                self.front.live = true;
                self.front.told = false;
                self.front.waves.push(FrontWave { tick: now, most: f.lunging, at: f.at });
            } else if let Some(w) = self.front.waves.last_mut() {
                if f.lunging > w.most {
                    (w.most, w.at) = (f.lunging, f.at);
                }
            }
            // Past its most: the guns' kills round it count from here.
            if !self.front.told && f.lunging < self.front.last {
                self.tell_front();
            }
        } else if self.front.live {
            if !self.front.told {
                self.tell_front();
            }
            self.front.live = false;
        }
        self.front.last = f.lunging;
    }

    /// The wave lunging now to the cores as a raid that met the squad
    /// (`MarchEnd`, `Game::raid_cores`): beaten once the guns have killed
    /// `raid_beat` of its most round it within `raid_window`, it drops a
    /// core, as the raid it replaces did. Its reach: from its centre past
    /// its nearest soldier by the guns' reach, as a raid's meeting.
    fn tell_front(&mut self) {
        self.front.told = true;
        let Some(w) = self.front.waves.last().copied() else { return };
        let sc = self.world.scale();
        let meet = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * sc;
        let near = self.soldiers.iter().filter(|s| s.alive).map(|s| (s.x - w.at.0).hypot(s.y - w.at.1)).fold(f32::INFINITY, f32::min);
        let edge = (w.most as f32 / std::f32::consts::PI).sqrt() * sc;
        let reach = if near.is_finite() { near + meet } else { edge + meet };
        let end = MarchEnd { how: MarchHow::Met, at: w.at, first: w.most, members: w.most, tick: self.world.ticks(), killed: self.killed, reach };
        self.raids.ends.push(end);
    }
}

#[cfg(test)]
mod tests {
    use super::super::front_centre;
    use super::corner_share;

    /// The cornered share counts only the squad's cut, and only under the
    /// onset: a slime at a fifth of its peak that the squad cut (kills 80%
    /// of the peak) is at 0.8 of a 0.25 onset; one that starved to a fifth
    /// with no kills is whole; above the onset nothing changes.
    #[test]
    fn the_cornered_share_counts_only_the_squads_cut() {
        assert!((corner_share(20_000, 100_000, 80_000, 0.25) - 0.8).abs() < 1e-6);
        assert_eq!(corner_share(20_000, 100_000, 0, 0.25), 1.0, "starved, not cut");
        assert_eq!(corner_share(30_000, 100_000, 70_000, 0.25), 1.0, "over the onset");
        assert!((corner_share(30_000, 100_000, 70_000, 0.0) - 0.3).abs() < 1e-6, "no onset: from the peak on");
        assert_eq!(corner_share(5, 0, 0, 0.25), 1.0);
    }

    /// The front's centre is the mean of its walkers' dish cells, in the
    /// cells the soldiers stand in: walkers on cells (10, 4) and (11, 5)
    /// centre on (11, 5), the middle of the mean cell. Until 12-09 it was
    /// scaled again, and on planet 1's 400 x 248 dish a wave at the
    /// slime's west edge read (579, 320), off the map.
    #[test]
    fn front_centre_is_in_dish_cells() {
        assert_eq!(front_centre(2, 21, 9), (11.0, 5.0));
        assert_eq!(front_centre(0, 0, 0), (0.0, 0.0));
        let (x, y) = front_centre(5830, 5830 * 289, 5830 * 159);
        assert!(x < 400.0 && y < 248.0, "a front on the dish stays on it: {x},{y}");
    }
}
