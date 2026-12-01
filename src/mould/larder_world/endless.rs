//! **The endless mode: hold the beacon** (2026-12-01, the owner's tower
//! defense mode; brainstorm and his answers in
//! `Reports/tower-defense-2026-12-01/`). His ask, 00:43Z: "some sort of
//! special Crystal or some sort of structure the slime has to destroy. And
//! there are increasingly difficult waves of slime that come at you, and
//! the whole point is to build up defenses walls turrets to protect". He
//! put it in the main menu as its own mode (01:03Z: "Endless mode in the
//! menu for now. Maybe it becomes a planet later on"), and answered the
//! brainstorm's questions at 01:11Z:
//!
//! - **The beacon** (`Kind::Beacon`): "a random building that acts what
//!   you need to defend but soldiers shouldn't be spawned there". Placed
//!   whole at the landing at the first game second; slime on it bites it
//!   as any building (`BuildRules::drain` by mass), and the game is lost
//!   when it falls (`End::Overrun`). It smells of food
//!   (`beacon_smell`) and pulls the calm slime from the whole map along
//!   the lure's field (`pull_reach`, `Game::time_lure_paths`): his
//!   01:12Z note, "the slime will need some slight changes to motivate
//!   them to get to the building. Otherwise, in a normal game while there
//!   are raids the majority of the slime stay back."
//! - **The slime's sources** are the map's nests (`endless_map`), sealed:
//!   no pump, no drain (`Game::sealed`). "I don't want this to become
//!   something where you're going out to strike and win the game."
//! - **Waves on a clock.** `first` seconds to build, then wave 1; each
//!   wave is a raid at the beacon of `size_at` of the slime's mass (most
//!   of it, against a raid's 15%), as one marching body where a lump is
//!   free, its members taking `armour_at` blows; `wave_secs` later the
//!   wave is over and `gap` seconds of building follow. The planet's
//!   random raids are off (`RaidRules::every` 0).
//! - **No other end.** The slime is never wiped (its nests regrow it),
//!   the clock never runs out, and a squad wiped out is no loss: "If all
//!   your soldiers die, a new one is produced at the beacon at the end of
//!   the wave / between waves." Only the beacon's fall ends it.
//!
//! The shop between waves (a pick of one of three each wave, the full
//! store every five, his 00:47Z ask and 01:11Z "agreed") comes next; the
//! numbers here are first guesses, to tune in play.

use super::raids::RaidAim;
use super::{Building, End, Game, Kind, World};

/// A nest under this share of its cells covered is bare
/// (`Game::endless_home`), and buds this many walkers a second.
const HOME_BARE: f32 = 0.2;
const NEST_BUD: u32 = 100;

/// The whole store every this many waves held, a pick of one of three
/// after the others (the owner, 12-01 01:11Z, "agreed").
pub const STORE_EVERY: u32 = 5;
/// Shop points a wave held pays (a run planet's win pays about 200, so
/// five waves are about a planet).
pub const WAVE_PAY: u32 = 40;

/// The endless mode's numbers (`Rules::endless`). Times in game seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct EndlessRules {
    pub on: bool,
    /// The beacon's health, and its smell of food to the slime (the
    /// outpost's hoard smell is the bank's; this one is fixed).
    pub beacon_hp: f32,
    pub beacon_smell: f32,
    /// The beacon's pull on the calm slime reaches this far, dish cells
    /// of walking (the lure's is 60).
    pub pull_reach: f32,
    /// Building time before wave 1, and between waves.
    pub first: f32,
    pub gap: f32,
    /// A wave's length.
    pub wave_secs: f32,
    /// Wave `n`'s share of the slime's mass: `size` + `size_step` x (n -
    /// 1), at most `size_max`; the share of the walkers in its reach that
    /// go, as a raid's.
    pub size: f32,
    pub size_step: f32,
    pub size_max: f32,
    pub share: f32,
    /// Its marching members take one more blow every `armour_every`
    /// waves from wave 1 (`RaidRules::march_armour`), at most 15.
    ///
    /// Harder from the first wave (the owner, 12-01 03:03Z: "Yes make it
    /// harder", on wave 1 hurting nothing): a 60 s wave of half the slime
    /// at 90 s took 2 health off the beacon past the four soldiers a game
    /// starts with, since the body ran out of clock mid-map (films, run
    /// seed 7, idle). Now 60 s to build, 60% of the slime, 120 s waves,
    /// armoured from wave 1.
    pub armour_every: u32,
    /// The slime's ceiling grows by this share of itself a wave held
    /// (`ceiling.rs`), and it may regrow `pace` of its walkers a second
    /// between waves (`Rules::ceiling_pace` on a planet is a few tenths of
    /// a percent, too slow to refill a wave's losses in a build phase).
    pub grow: f32,
    pub pace: f32,
    /// The slime's upkeep while a wave is on, a share of its own: the
    /// march from the far nests is two minutes, and on its own upkeep half
    /// the wave starved on the way (films, run seed 7, idle: 29,500
    /// walkers to 16,400 in 20 s with 2,500 shot) and wave 1 took 5
    /// health off the beacon.
    pub march_upkeep: f32,
}

impl Default for EndlessRules {
    fn default() -> Self {
        EndlessRules {
            on: false,
            beacon_hp: 3000.0,
            beacon_smell: 4.0,
            pull_reach: 4000.0,
            first: 60.0,
            gap: 40.0,
            wave_secs: 120.0,
            size: 0.6,
            size_step: 0.04,
            size_max: 0.9,
            share: 0.9,
            armour_every: 2,
            grow: 0.15,
            pace: 0.03,
            march_upkeep: 0.25,
        }
    }
}

impl EndlessRules {
    /// Wave `n`'s (from 1) share of the slime's mass.
    pub fn size_at(&self, n: u32) -> f32 {
        (self.size + self.size_step * n.saturating_sub(1) as f32).min(self.size_max)
    }

    /// Blows each marching member of wave `n` takes.
    pub fn armour_at(&self, n: u32) -> u32 {
        n.div_ceil(self.armour_every.max(1)).min(15)
    }
}

/// Building or holding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Phase {
    #[default]
    Build,
    Wave,
}

/// The endless game under way (`Game::endless`).
#[derive(Clone, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Endless {
    /// The beacon, an index into `Game::buildings`.
    pub beacon: usize,
    /// Waves sent, and waves over with the beacon standing.
    pub wave: u32,
    pub held: u32,
    pub phase: Phase,
    /// The game second the phase ends.
    pub until: f32,
    /// Soldiers sent at the beacon after a wave that wiped the squad.
    pub returned: u32,
    /// The wave after which a soldier last came back.
    pub back: u32,
    /// A wave just ended and its shop is still to open (`Game::take_shop`).
    pub shop_due: bool,
    /// The starfall's points already paid into a shop (`Starfall::earned`).
    pub found: u32,
}

impl<W: World> Game<W> {
    /// Once a game second (`turn.rs`).
    pub(super) fn time_endless(&mut self) {
        let r = self.rules.endless;
        if !r.on || self.end.is_some() {
            return;
        }
        let t = self.time();
        // Nobody is stuck: a quiet build phase is the game.
        self.stuck_run = 0;
        let Some(mut e) = self.endless.take() else {
            let at = self.larder;
            self.buildings.push(Building { kind: Kind::Beacon, at, hp: r.beacon_hp, max_hp: r.beacon_hp, built: 1.0, alive: true, on: true, working: false, crystal: None, ready: 0, touching: 0, aim: None, dense: 0, drew: 0.0, level: 1, home: (0.0, 0.0), door: false, next: 0, deck: None, loadout: None, gun: None, slot: None });
            self.endless = Some(Endless { beacon: self.buildings.len() - 1, until: t + r.first, ..Endless::default() });
            return;
        };
        if !self.buildings.get(e.beacon).is_some_and(|b| b.alive) {
            self.end = Some(End::Overrun(t));
            self.endless = Some(e);
            return;
        }
        if e.phase == Phase::Build {
            self.endless_home(&mut e, t);
            // A squad wiped gets one soldier back once a wave is over, at
            // any second of the build phase that finds nobody (checked
            // only at the wave's end, a squad that fell to the slime still
            // on the beacon a second later waited a whole wave: idle's
            // film, run seed 7, had none from 385 s on).
            if e.wave > 0 && e.back < e.wave && self.army() == 0 {
                self.endless_return(e.beacon);
                e.returned += 1;
                e.back = e.wave;
            }
        }
        if t >= e.until {
            match e.phase {
                Phase::Build => {
                    e.wave += 1;
                    e.phase = Phase::Wave;
                    e.until = t + r.wave_secs;
                    self.rules.raid.march_armour = r.armour_at(e.wave);
                    let to = self.buildings[e.beacon].at;
                    self.send_raid(RaidAim::Building(e.beacon), to, r.size_at(e.wave), r.share, false);
                }
                Phase::Wave => {
                    e.held += 1;
                    e.phase = Phase::Build;
                    e.until = t + r.gap;
                    e.shop_due = true;
                }
            }
        }
        self.endless = Some(e);
    }

    /// **The nests bud** between waves (`World::spawn_at`, Enemy's #1028
    /// for this): a wave takes the slime nearest the beacon, so the
    /// nearest nests emptied and nothing filled them again (the second
    /// film, run seed 7: two of three nests bare by 4:20, the slime down to
    /// the one that still fed it). Sending slime home as a raid
    /// (`RaidAim::Home`, the first try) did not stick: the walkers drifted
    /// back to the full nest and nest 2 never refilled in 8:40 (the third
    /// film). Now once a game second while building, every nest under
    /// `HOME_BARE` covered wakes up to `NEST_BUD` new walkers on itself,
    /// within the slime's ceiling.
    fn endless_home(&mut self, _e: &mut Endless, _t: f32) {
        let covered = self.world.crystal_covered_each();
        let cells = self.world.crystal_cells_each();
        let nests = crate::mould::endless_map::NESTS.min(cells.len());
        let spots: Vec<(f32, f32)> = self.world.crystals().iter().map(|c| c.0).collect();
        let mut room = self.ceiling.now.saturating_sub(self.world.mass() as u32);
        for (j, &n_cells) in cells.iter().enumerate().take(nests) {
            if room == 0 {
                break;
            }
            if (covered.get(j).copied().unwrap_or(0) as f32) >= HOME_BARE * n_cells as f32 {
                continue;
            }
            let Some(&at) = spots.get(j) else { continue };
            let r = (n_cells as f32 / std::f32::consts::PI).sqrt().max(2.0);
            let n = NEST_BUD.min(room);
            self.world.spawn_at(at, r, n);
            room -= n;
        }
    }

    /// **The shop between waves**, once a wave is over: whether it is the
    /// whole store (every `STORE_EVERY` waves held, else a pick of one of
    /// three) and the points it brings, `WAVE_PAY` a wave held and the
    /// starfall's since the last. None while no wave has ended since the
    /// last call. The window opens it over the paused game (`Run::endless_sale`).
    pub fn take_shop(&mut self) -> Option<(bool, u32)> {
        let earned = self.starfall.earned();
        let e = self.endless.as_mut().filter(|e| e.shop_due)?;
        e.shop_due = false;
        let pay = WAVE_PAY + earned.saturating_sub(e.found);
        e.found = earned;
        Some((e.held % STORE_EVERY == 0, pay))
    }

    /// One soldier at the beacon, in squad 0 (the squad wiped out).
    fn endless_return(&mut self, beacon: usize) {
        let at = self.buildings[beacon].at;
        let a = self.rng.f32() * std::f32::consts::TAU;
        self.add_soldier_at(at, a);
    }

    /// Crystal `c` is a nest of the endless mode's: no pump goes on it and
    /// no soldier drains it (the map puts its `endless_map::NESTS` nests
    /// first).
    pub fn sealed(&self, c: usize) -> bool {
        self.rules.endless.on && c < crate::mould::endless_map::NESTS
    }

    /// The beacon's place, while the mode is on and it stands.
    pub fn beacon_at(&self) -> Option<(f32, f32)> {
        let e = self.endless.as_ref()?;
        self.buildings.get(e.beacon).filter(|b| b.alive).map(|b| b.at)
    }

    /// The beacon's place while a wave is on: its pull on the whole map
    /// (`time_lure_paths`). Between waves the slime goes home to its nests
    /// and regrows; pulled all the time, it left them, starved on the way
    /// and shrank (the first film, run seed 7: 15,300 walkers at 2:10 to
    /// 6,500 at 5:20, two of three nests empty).
    pub fn beacon_pull(&self) -> Option<(f32, f32)> {
        let e = self.endless.as_ref()?;
        (e.phase == Phase::Wave).then(|| self.beacon_at()).flatten()
    }

    /// The share of its upkeep the slime pays now (`EndlessRules::march_upkeep`
    /// in a wave, else all of it).
    pub fn endless_upkeep(&self) -> f32 {
        if self.beacon_pull().is_some() { self.rules.endless.march_upkeep } else { 1.0 }
    }

    /// The slime's ceiling over a planet's, by the waves held.
    pub fn endless_growth(&self) -> f32 {
        let r = self.rules.endless;
        match (r.on, self.endless.as_ref()) {
            (true, Some(e)) => 1.0 + r.grow * e.held as f32,
            _ => 1.0,
        }
    }

    /// The mode's line for the HUD: the wave, the clock, the beacon.
    pub fn endless_now(&self) -> Option<String> {
        let e = self.endless.as_ref()?;
        let b = self.buildings.get(e.beacon)?;
        let left = (e.until - self.time()).max(0.0).ceil() as u32;
        let clock = format!("{}:{:02}", left / 60, left % 60);
        let health = (100.0 * b.hp / b.max_hp.max(1.0)).ceil() as u32;
        Some(match e.phase {
            Phase::Build => format!("Wave {} in {clock} \u{00B7} beacon {health}% \u{00B7} {} held", e.wave + 1, e.held),
            Phase::Wave => format!("Wave {} attacking, {clock} left \u{00B7} beacon {health}%", e.wave),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_grow_and_stop_at_their_most() {
        let r = EndlessRules::default();
        assert_eq!(r.size_at(1), r.size);
        assert!(r.size_at(5) > r.size_at(4));
        assert_eq!(r.size_at(100), r.size_max);
        assert_eq!(r.armour_at(1), 1);
        assert_eq!(r.armour_at(4), 2);
        assert_eq!(r.armour_at(1000), 15);
    }
}
