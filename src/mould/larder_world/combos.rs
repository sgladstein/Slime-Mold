//! **Combos the game sees happen** (field notes; the owner, 2026-12-01
//! 20:57Z: "Lets add Field notes", from the shop-explains design's idea 5:
//! "A combo's page opens only when the game sees that combo happen in a
//! fight").
//!
//! Each combo is a rule interaction with an event the fight can count, and
//! this keeps the planet's count of each (`Combos::n`), where it last
//! happened, and the little state it takes to see them. The window turns a
//! count past `Combo::need` into a field-notes page (`field_notes.rs`), so
//! an accident doesn't count.
//!
//! How each is seen, all from what the gun cards already do
//! (`rounds.rs` calls in here):
//!
//! - **Fuse**: a light (a Torch, a Blast's crater, a burning Scorch trail)
//!   lands on brush the squad's Tinder laid in the last `BRUSH_SECS`; the
//!   plants' fire kills for `FIRE_SECS` after are the fuse's. Tinder's own
//!   spark is not a second card, so it lights no fuse.
//! - **Firedamp**: a light, a flare's token light or Tinder's spark lands in
//!   gas or Mist laid in the last `GAS_SECS`; the fire kills after are its.
//! - **Sleep and shatter**, **Let it spread**: what Shatter and Detonate
//!   kill. A reader kills only the state another card put on the slime
//!   (`squad::Burst::read`), so every one of its kills is the pair.
//! - **Carried charge**: kills by a cast a Trigger or Expire carried and let
//!   out (`Cast::child`).
//! - **Kill zone**: a Heave shoves slime toward a turret; the turrets' kills
//!   within `corral_reach` of it for `ZONE_SECS` are the zone's.
//! - **Crossfire**: a Pull drags slime toward the squad; the squad's kills
//!   between the hit and the gun for `ZONE_SECS` are its.
//! - **Lured in**: the turrets' kills within `DART_R` of a live Dart mark.
//! - **Spore cloud**: the statuses Split pieces carried on (`PIECE`), a
//!   count of pieces, as a status kills nothing itself.
//!
//! What it can't see (the gun range thread's `FightTally` notes the same):
//! a germ's deaths are starving walkers with no counter, so "Let it spread"
//! counts Detonate's kills only; a fire can't be traced to the cell that
//! lit it, so fire kills while a fuse is lit all count to it, plants that
//! would have burned anyway included.

use serde::{Deserialize, Serialize};

/// The combos, in the field notes' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Combo {
    Fuse,
    Firedamp,
    Shatter,
    Spread,
    Carried,
    KillZone,
    Crossfire,
    Lured,
    Spores,
}

pub const COMBOS: usize = 9;

/// Seconds a brush disc Tinder laid stays fuel (`BigParams::plant_rot`
/// withers it in under a minute).
pub const BRUSH_SECS: f32 = 45.0;
/// Seconds after a light that the fire's kills count to its combo.
pub const FIRE_SECS: f32 = 20.0;
/// Seconds a gas or Mist cloud stays (the toolkit's sleep lasts about 8 s;
/// the cloud thins over about as long again).
pub const GAS_SECS: f32 = 15.0;
/// Seconds a shove's zone credits the kills that follow.
pub const ZONE_SECS: f32 = 5.0;
/// A Dart mark's reach for the turrets' kills, dish cells.
pub const DART_R: f32 = 14.0;
/// Most brush discs, gas spots and zones kept (oldest dropped).
const KEEP: usize = 256;

impl Combo {
    pub const ALL: [Combo; COMBOS] = [Combo::Fuse, Combo::Firedamp, Combo::Shatter, Combo::Spread, Combo::Carried, Combo::KillZone, Combo::Crossfire, Combo::Lured, Combo::Spores];

    /// Its page's name.
    pub fn name(self) -> &'static str {
        match self {
            Combo::Fuse => "Fuse",
            Combo::Firedamp => "Firedamp",
            Combo::Shatter => "Sleep and shatter",
            Combo::Spread => "Let it spread",
            Combo::Carried => "Carried charge",
            Combo::KillZone => "Kill zone",
            Combo::Crossfire => "Crossfire",
            Combo::Lured => "Lured in",
            Combo::Spores => "Spore cloud",
        }
    }

    /// The settings key's word (`field_notes`).
    pub fn key(self) -> &'static str {
        match self {
            Combo::Fuse => "fuse",
            Combo::Firedamp => "firedamp",
            Combo::Shatter => "shatter",
            Combo::Spread => "spread",
            Combo::Carried => "carried",
            Combo::KillZone => "killzone",
            Combo::Crossfire => "crossfire",
            Combo::Lured => "lured",
            Combo::Spores => "spores",
        }
    }

    pub fn from_key(k: &str) -> Option<Combo> {
        Combo::ALL.into_iter().find(|c| c.key() == k)
    }

    /// Its two sides, as the player reads them; a blank shows the second
    /// and a "?" for the first.
    pub fn cards(self) -> (&'static str, &'static str) {
        match self {
            Combo::Fuse => ("Torch, Blast or Scorch", "Tinder"),
            Combo::Firedamp => ("Torch, Flare or Blast", "Gas or Mist"),
            Combo::Shatter => ("Gas or Mist", "Shatter"),
            Combo::Spread => ("Germ", "Detonate"),
            Combo::Carried => ("a bullet that kills", "Trigger or Expire"),
            Combo::KillZone => ("a turret", "Heave"),
            Combo::Crossfire => ("the squad's fire", "Pull"),
            Combo::Lured => ("a turret", "Dart"),
            Combo::Spores => ("Gas, Germ or a Mind bullet", "Split"),
        }
    }

    /// The one-line clue a blank shows.
    pub fn riddle(self) -> &'static str {
        match self {
            Combo::Fuse => "Tinder lays a road. Something has to start the walk.",
            Combo::Firedamp => "Sleeping gas doesn't like a spark.",
            Combo::Shatter => "It cashes in something that makes the slime sleep.",
            Combo::Spread => "It cashes in a sickness. Let it spread first.",
            Combo::Carried => "Something has to ride inside it, and it has to kill.",
            Combo::KillZone => "Shove the slime into something that shoots on its own.",
            Combo::Crossfire => "Drag it close, then don't stop shooting.",
            Combo::Lured => "Call the slime to a place that is already shooting.",
            Combo::Spores => "The pieces carry more than lead, if you give them something.",
        }
    }

    /// What its page says once found.
    pub fn words(self) -> &'static str {
        match self {
            Combo::Fuse => "Fire runs along the brush Tinder lays, so a light at one end walks into the slime, even on ground that hardly burns.",
            Combo::Firedamp => "Gas burns. A light in a cloud sets it off with the sleeping slime inside.",
            Combo::Shatter => "Shatter kills only sleeping slime. Gas it first and the whole cloud breaks at once.",
            Combo::Spread => "Detonate kills only sick slime. Put a germ in, let the sickness run, then set it off.",
            Combo::Carried => "A Trigger carries the next bullet and lets it out where it hits, so the charge goes off inside the slime.",
            Combo::KillZone => "Heave throws the slime toward your nearest turret, and the turret does the rest.",
            Combo::Crossfire => "Pull drags the slime toward the gun, into the whole squad's fire.",
            Combo::Lured => "Calm slime streams to a Dart's mark. Put the mark where a turret is waiting.",
            Combo::Spores => "Split pieces carry a gas, germ or Mind bullet's hit, so one shot spreads its status three ways.",
        }
    }

    /// What its number counts.
    pub fn unit(self) -> &'static str {
        match self {
            Combo::Fuse | Combo::Firedamp => "burned",
            Combo::Shatter => "shattered",
            Combo::Spread => "detonated",
            Combo::KillZone | Combo::Lured => "killed by turrets",
            Combo::Carried | Combo::Crossfire => "killed",
            Combo::Spores => "pieces spread",
        }
    }

    /// The count on one planet that makes it a find, so an accident
    /// doesn't count (the design's "say 50 cells"; walkers die by the
    /// hundred: one Blast kills 270 to 450 on planet 1, one Shatter on a
    /// gassed body 1,821).
    pub fn need(self) -> u64 {
        match self {
            Combo::Spores => 20,
            _ => 150,
        }
    }
}

/// What a zone credits: the turrets' kills or the squad's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum By {
    Turrets,
    Squad,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Zone {
    combo: u8,
    at: (f32, f32),
    r: f32,
    until: u64,
    by: By,
}

/// One planet's combos, on `Game::combos`. Positions are fine cells.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Combos {
    /// Each combo's count this planet (`Combo::ALL` order).
    pub n: [u64; COMBOS],
    /// Where each last added to its count, and the tick.
    pub at: [(f32, f32); COMBOS],
    pub tick: [u64; COMBOS],
    /// Tinder's brush discs: centre, radius, tick laid.
    brush: Vec<((f32, f32), f32, u64)>,
    /// Gas and Mist: centre, radius, tick laid.
    gas: Vec<((f32, f32), f32, u64)>,
    zones: Vec<Zone>,
    /// The tick a lit fuse and a lit firedamp stop counting fire, and where.
    fuse: (u64, (f32, f32)),
    firedamp: (u64, (f32, f32)),
    /// `Game::fire_killed` when last read.
    fire_seen: u32,
}

/// What kind of light landed (`Combos::lit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// A Torch, a Blast's crater, a Scorch trail's burn: lights brush and gas.
    Fire,
    /// A flare's token light or Tinder's own spark: lights gas only.
    Spark,
}

fn keep<T>(v: &mut Vec<T>) {
    if v.len() > KEEP {
        let cut = v.len() - KEEP;
        v.drain(..cut);
    }
}

impl Combos {
    fn add(&mut self, c: Combo, n: u64, at: (f32, f32), t: u64) {
        if n == 0 {
            return;
        }
        let i = c as usize;
        self.n[i] += n;
        self.at[i] = at;
        self.tick[i] = t;
    }

    /// Each combo's count, with the combo.
    pub fn counts(&self) -> impl Iterator<Item = (Combo, u64)> + '_ {
        Combo::ALL.into_iter().map(|c| (c, self.n[c as usize]))
    }

    /// Brush Tinder laid at `at`, radius `r` (fine cells).
    pub(crate) fn brush(&mut self, at: (f32, f32), r: f32, t: u64) {
        self.brush.push((at, r, t));
        keep(&mut self.brush);
    }

    /// Gas or Mist laid at `at`, radius `r`.
    pub(crate) fn gas(&mut self, at: (f32, f32), r: f32, t: u64) {
        self.gas.push((at, r, t));
        keep(&mut self.gas);
    }

    /// A light landed at `at`, radius `r`: a fuse if it touches live
    /// brush, a firedamp if it touches live gas.
    pub(crate) fn lit(&mut self, at: (f32, f32), r: f32, kind: Light, t: u64, tps: f32) {
        let secs = |s: f32| (s * tps).round() as u64;
        let touches = |v: &[((f32, f32), f32, u64)], life: u64| v.iter().any(|&(p, pr, laid)| t.saturating_sub(laid) <= life && (p.0 - at.0).hypot(p.1 - at.1) <= pr + r);
        if kind == Light::Fire && touches(&self.brush, secs(BRUSH_SECS)) {
            self.fuse = (t + secs(FIRE_SECS), at);
        }
        if touches(&self.gas, secs(GAS_SECS)) {
            self.firedamp = (t + secs(FIRE_SECS), at);
        }
    }

    /// Once a step: the plants' fire's kills since the last read go to a
    /// lit fuse and a lit firedamp.
    pub(crate) fn fire(&mut self, fire_killed: u32, t: u64) {
        let n = u64::from(fire_killed.saturating_sub(self.fire_seen));
        self.fire_seen = fire_killed;
        if n == 0 {
            return;
        }
        if t < self.fuse.0 {
            self.add(Combo::Fuse, n, self.fuse.1, t);
        }
        if t < self.firedamp.0 {
            self.add(Combo::Firedamp, n, self.firedamp.1, t);
        }
    }

    /// A Heave shoved slime toward a turret at `at`: the turrets' kills
    /// within `r` of it for `ZONE_SECS`.
    pub(crate) fn heaved(&mut self, at: (f32, f32), r: f32, t: u64, tps: f32) {
        self.zone(Combo::KillZone, at, r, t + (ZONE_SECS * tps).round() as u64, By::Turrets);
    }

    /// A Pull dragged slime from `hit` toward a soldier's gun at `gun`.
    pub(crate) fn pulled(&mut self, hit: (f32, f32), gun: (f32, f32), r: f32, t: u64, tps: f32) {
        let mid = ((hit.0 + gun.0) / 2.0, (hit.1 + gun.1) / 2.0);
        let half = (hit.0 - gun.0).hypot(hit.1 - gun.1) / 2.0;
        self.zone(Combo::Crossfire, mid, half + r, t + (ZONE_SECS * tps).round() as u64, By::Squad);
    }

    /// A Dart's mark at `at` until tick `until`.
    pub(crate) fn darted(&mut self, at: (f32, f32), r: f32, until: u64) {
        self.zone(Combo::Lured, at, r, until, By::Turrets);
    }

    fn zone(&mut self, c: Combo, at: (f32, f32), r: f32, until: u64, by: By) {
        self.zones.push(Zone { combo: c as u8, at, r, until, by });
        keep(&mut self.zones);
    }

    /// Kills at `at` (fine cells), by a turret or not: each live zone they
    /// fall in that credits that side counts them, once a combo.
    pub(crate) fn killed(&mut self, at: (f32, f32), n: u32, turret: bool, t: u64) {
        if n == 0 || self.zones.is_empty() {
            return;
        }
        self.zones.retain(|z| z.until > t);
        let mut hit = [false; COMBOS];
        for z in &self.zones {
            let side = if turret { By::Turrets } else { By::Squad };
            if z.by == side && (z.at.0 - at.0).hypot(z.at.1 - at.1) <= z.r {
                hit[z.combo as usize] = true;
            }
        }
        for c in Combo::ALL {
            if hit[c as usize] {
                self.add(c, u64::from(n), at, t);
            }
        }
    }

    /// A payload's burst killed `n` at `at`: the readers' kills are their
    /// pair's, a carried cast's are the carrier's.
    pub(crate) fn burst(&mut self, payload: crate::mould::rounds::Card, carried: bool, at: (f32, f32), n: u32, t: u64) {
        use crate::mould::rounds::Card;
        let n = u64::from(n);
        match payload {
            Card::Shatter => self.add(Combo::Shatter, n, at, t),
            Card::Detonate => self.add(Combo::Spread, n, at, t),
            _ => {}
        }
        if carried {
            self.add(Combo::Carried, n, at, t);
        }
    }

    /// A split piece carried its parent's status on at `at`.
    pub(crate) fn spore(&mut self, at: (f32, f32), t: u64) {
        self.add(Combo::Spores, 1, at, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_on_brush_lights_a_fuse_and_its_fire_counts() {
        let mut c = Combos::default();
        c.brush((10.0, 10.0), 3.0, 0);
        c.fire(40, 1);
        assert_eq!(c.n[Combo::Fuse as usize], 0, "fire before a light is nobody's");
        c.lit((14.0, 10.0), 2.0, Light::Spark, 2, 15.0);
        c.fire(60, 3);
        assert_eq!(c.n[Combo::Fuse as usize], 0, "Tinder's own spark is no second card");
        c.lit((14.0, 10.0), 2.0, Light::Fire, 4, 15.0);
        c.fire(260, 5);
        assert_eq!(c.n[Combo::Fuse as usize], 200);
        c.fire(300, 4 + 21 * 15);
        assert_eq!(c.n[Combo::Fuse as usize], 200, "a fuse goes out after FIRE_SECS");
    }

    #[test]
    fn old_brush_and_far_lights_light_nothing() {
        let mut c = Combos::default();
        c.brush((10.0, 10.0), 3.0, 0);
        c.lit((40.0, 10.0), 2.0, Light::Fire, 2, 15.0);
        c.lit((12.0, 10.0), 2.0, Light::Fire, (BRUSH_SECS * 15.0) as u64 + 30, 15.0);
        c.fire(100, (BRUSH_SECS * 15.0) as u64 + 31);
        assert_eq!(c.n[Combo::Fuse as usize], 0);
    }

    #[test]
    fn zones_credit_their_side_only() {
        let mut c = Combos::default();
        c.heaved((50.0, 50.0), 20.0, 0, 15.0);
        c.killed((55.0, 50.0), 30, false, 1);
        assert_eq!(c.n[Combo::KillZone as usize], 0, "a squad kill is not the turrets'");
        c.killed((55.0, 50.0), 30, true, 1);
        c.killed((95.0, 50.0), 30, true, 1);
        assert_eq!(c.n[Combo::KillZone as usize], 30);
        c.killed((55.0, 50.0), 30, true, 200);
        assert_eq!(c.n[Combo::KillZone as usize], 30, "the zone closes after ZONE_SECS");
        c.pulled((80.0, 0.0), (0.0, 0.0), 5.0, 300, 15.0);
        c.killed((40.0, 2.0), 7, false, 301);
        assert_eq!(c.n[Combo::Crossfire as usize], 7);
    }

    #[test]
    fn readers_and_carriers_count_their_kills() {
        use crate::mould::rounds::Card;
        let mut c = Combos::default();
        c.burst(Card::Shatter, false, (0.0, 0.0), 300, 1);
        c.burst(Card::Blast, true, (0.0, 0.0), 120, 2);
        c.burst(Card::Blast, false, (0.0, 0.0), 500, 3);
        assert_eq!((c.n[Combo::Shatter as usize], c.n[Combo::Carried as usize], c.n[Combo::Spread as usize]), (300, 120, 0));
    }

    #[test]
    fn every_combo_has_its_words() {
        for c in Combo::ALL {
            assert_eq!(Combo::from_key(c.key()), Some(c));
            assert!(!c.name().is_empty() && !c.riddle().is_empty() && !c.words().is_empty() && !c.unit().is_empty());
            for w in ["walker", "mould", "larder", "dish", "tier"] {
                assert!(!c.riddle().to_lowercase().contains(w) && !c.words().to_lowercase().contains(w), "{c:?}: {w}");
            }
        }
    }
}
