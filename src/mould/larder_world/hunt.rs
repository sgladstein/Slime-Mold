//! **The hunt** (2026-11-26, the Lab; brief
//! `Reports/review-2026-11-25/lab-brief-slime-reach.md`): the slime follows
//! the squad's trail.
//!
//! The 11-25 review found the body could not reach a squad that keeps
//! walking: its own pull on the squad was the panic charge, the guns'
//! reach plus 5 cells, and a kiting squad of 15 on planet 2 lost no
//! soldier by 5:00 on 5 of 6 run seeds with the scheduled threats off.
//! The soldiers' smell is in the food scent, which keeps 0.97 a step and
//! so is gone about a second after the squad has walked on.
//!
//! The trail here is the brief's third direction, a prey scent that leads:
//! once a game second the places the soldiers stand are kept for as long
//! as they are warm, and the slime's field is the walking distance to the
//! nearest of them with each place's age added as distance
//! (`Rules::hunt_lag` dish cells a second). With the lag faster than the
//! squad walks, a place a second newer is always nearer down the field
//! than the one behind it, so a walker that meets the path goes along it
//! toward the squad, the way an animal follows a scent trail and not
//! straight at its prey. The field stops at `Rules::hunt_reach`, so a
//! place older than reach / lag seconds pulls nothing: a squad that gets
//! far enough ahead leaves the slime a cold trail and it stops, which is
//! the brief's fourth direction (giving up) without a clock. Calm walkers
//! lean down it by `gpu::Settings::hunt_pull` (engine.wgsl's `hunt_dist`).
//!
//! Built off the frame and set a game second later, as the lure's field
//! (`time_lure_paths`), so the game is the same however fast the thread.

use super::raids::{round_walk_from, Way};
use super::*;

/// The squad's warm places and the trail being built.
#[derive(Default)]
pub(super) struct Hunt {
    /// Each game second's soldier cells (fine cells, x | y << 16), oldest
    /// first, with the second they were taken.
    places: std::collections::VecDeque<(u64, Vec<u32>)>,
    /// The trail started a second ago.
    way: Option<Way>,
    /// Whether the world holds a trail to clear once none is warm.
    set: bool,
    /// The game second each squad was last smelled (`Rules::smell_reach`).
    smelled: Vec<Option<u64>>,
}

/// Seconds a squad stays on the slime's map after it was last smelled
/// (`Rules::smell_reach`); the 11-28 knowledge gate's 10.
const SMELL_KEEP: u64 = 10;

impl<W: World> Game<W> {
    /// Once a game second: the trail started a second ago is set, today's
    /// places are kept, the cold ones dropped, and a new trail is started.
    pub(super) fn time_hunt(&mut self) {
        if !self.world.hunt_pull() {
            return;
        }
        // A gathering hunted wave (`waves.rs`) keeps the trail warm: with
        // it cold while the wave gathered (tried 11-28) the stream behind
        // stopped coming and the gathering was the few walkers already
        // near; warm, the stream keeps coming down the trail into the
        // gathering's pull and piles up there.
        if let Some(way) = self.hunt.way.take() {
            self.world.set_hunt_field(way.finish());
        } else if self.hunt.set {
            self.world.set_hunt_field(Vec::new());
            self.hunt.set = false;
        }
        let r = self.rules;
        let sc = self.world.scale();
        let now = self.world.ticks() / r.tps.max(1) as u64;
        let (w, h) = self.world.size();
        let cell = |x: f32, y: f32| (x.clamp(0.0, w as f32 - 1.0) as u32) | ((y.clamp(0.0, h as f32 - 1.0) as u32) << 16);
        // Quiet start (`Rules::quiet_start`): no trail at all until then.
        let since = (self.world.ticks().saturating_sub(self.landed)) as f32 / r.tps.max(1) as f32;
        let quiet = since < r.quiet_start;
        // Smell (`Rules::smell_reach`): only squads with slime near their
        // middle now or in the last `SMELL_KEEP` seconds lay the trail.
        let known: Vec<bool> = if r.smell_reach > 0.0 && !quiet {
            let reach = r.smell_reach * sc;
            for q in self.live_squads() {
                let near = self.middle(q).is_some_and(|m| self.world.walkers_in(m, reach) > 0);
                if self.hunt.smelled.len() <= q {
                    self.hunt.smelled.resize(q + 1, None);
                }
                if near {
                    self.hunt.smelled[q] = Some(now);
                }
            }
            self.hunt.smelled.iter().map(|t| t.is_some_and(|t| now.saturating_sub(t) <= SMELL_KEEP)).collect()
        } else {
            Vec::new()
        };
        let smelt = |q: usize| r.smell_reach <= 0.0 || known.get(q).copied().unwrap_or(false);
        // A masked soldier (the toolkit's mask, smell 0) leaves no trail.
        let here: Vec<u32> = if quiet {
            Vec::new()
        } else {
            self.soldiers.iter().filter(|s| s.alive && s.smell > 0.0 && smelt(s.squad as usize)).map(|s| cell(s.x, s.y)).collect()
        };
        self.hunt.places.push_back((now, here));
        let lag = r.hunt_lag.max(0.0) * sc;
        let reach = r.hunt_reach.max(0.0) * sc;
        // Places whose age alone takes them past the reach are cold.
        let warm = |at: u64| (now.saturating_sub(at) as f32) * lag <= reach;
        while self.hunt.places.front().is_some_and(|p| !warm(p.0)) {
            self.hunt.places.pop_front();
        }
        let from: Vec<(u32, u32)> = self.hunt.places.iter().flat_map(|(at, cells)| {
            let age = ((now - at) as f32 * lag).round() as u32;
            cells.iter().map(move |&c| (c, age))
        }).collect();
        // **Several tongues** (D of the owner's three to see, 11-28 07:07Z;
        // tried and dropped the same morning, Reports/dead-ends.md): the
        // trail started at two points beside the squad, either side of the
        // way to the slime near it, so the slime would come round at it as
        // two tongues. As two lines out from the squad the field was flat
        // along them and the slime stalled in one body out of reach; as two
        // start points with the squad's own trail set back, it read like
        // the hunt without it on the films.
        if from.is_empty() {
            return;
        }
        let Some((agar, gw, gh)) = self.slime_ground() else { return };
        let limit = reach as u32;
        self.hunt.way = Some(Way::start_with(move || round_walk_from(&agar, gw, gh, &from, limit)));
        self.hunt.set = true;
    }
}
