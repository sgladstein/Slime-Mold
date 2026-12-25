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
//! - **Waves on a clock** (his 18:14Z ruling: "I think waves should work
//!   on a timer ... There is no "pre-specified" break between waves. You
//!   only get a break if you kill all the slime and it isn't time for the
//!   next wave yet"). `first` seconds to build, then a wave every `every`
//!   seconds whatever is left of the last; each wave is a raid at the
//!   beacon of `size_at` of the slime's mass (most of it, against a raid's
//!   15%), as one marching body where a lump is free, its members taking
//!   `armour_at` blows, the nests waking its shortfall in its first
//!   `SPAWN_SECS`. Once `clear` of the wave's slime is dead the wave is
//!   beaten and the rest of its time is a break, which "Next wave" cuts
//!   short (`Game::call_wave`). The planet's random raids are off
//!   (`RaidRules::every` 0).
//! - **No other end.** The slime is never wiped (its nests regrow it),
//!   the clock never runs out, and a squad wiped out is no loss: "If all
//!   your soldiers die, a new one is produced at the beacon at the end of
//!   the wave / between waves." Only the beacon's fall ends it.
//!
//! The shop between waves (a pick of one of three each wave, the full
//! store every five, his 00:47Z ask and 01:11Z "agreed") is the window's
//! (`Game::take_shop`). The numbers here are first guesses, to tune in
//! play.

use super::raids::RaidAim;
use super::ledger::Got;
use super::{Building, End, Game, Kind, World};

/// "Next wave" (`Game::call_wave`) starts the wave this many seconds
/// later at the soonest, the nests filling meanwhile, and pays a shop point for every
/// `CALL_PAY_SECS` of the build phase it skipped.
pub const CALL_SECS: f32 = 5.0;
const CALL_PAY_SECS: f32 = 2.0;
/// A called wave waits for the slime to be this share of its size.
const CALL_FULL: f32 = 0.9;
const NEST_ASK: f32 = 4.0;
/// The food a call pays is at the rate of the last this many seconds.
const CALL_RATE_SECS: usize = 30;
/// A wave's first seconds, in which the nests wake its shortfall (the
/// slime under its size as it sets off) and it cannot be beaten: a wave on
/// the clock may set off with the last one's slime still out and the
/// nests not refilled. As long as a pod wave's late waking (`POD_LATE`).
pub const SPAWN_SECS: f32 = 15.0;
/// A wave is beaten no sooner than this many seconds after its spawning.
const CLEAR_AFTER: f32 = 10.0;

/// The whole store every this many waves held, a pick of one of three
/// after the others (the owner, 12-01 01:11Z, "agreed").
pub const STORE_EVERY: u32 = 5;
/// Shop points a wave held pays (a run planet's win pays about 200, so
/// five waves are about a planet).
pub const WAVE_PAY: u32 = 40;

/// The endless mode's numbers (`Rules::endless`). Times in game seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EndlessRules {
    pub on: bool,
    /// The beacon's health, and its smell of food to the slime (the
    /// outpost's hoard smell is the bank's; this one is fixed).
    pub beacon_hp: f32,
    pub beacon_smell: f32,
    /// The beacon's pull on the calm slime reaches this far, dish cells
    /// of walking (the lure's is 60), and leans it this many times as
    /// hard as a lure (`Game::beacon_way`): at 3 wave 1's slime was 80%
    /// still to kill two minutes after it set off against 84% at 1 (and 80%
    /// at 6; film, run seed 7, idle), its body over the map onto the squad.
    pub pull_reach: f32,
    pub pull: f32,
    /// Building time before wave 1; then a wave sets off every `every`
    /// seconds, beaten or not (the owner, 12-01 18:14Z: "the timer needs
    /// to be long enough and the slime needs to be aggressive enough that
    /// most slime has attacked and either been killed or killed you by the
    /// time the timer is up"; "Next wave" brings it sooner). On run seed
    /// 7's map wave 1's body reaches the beacon about two minutes after it
    /// sets off (films, idle squad), so 3:30 leaves about a minute and a
    /// half of fight before the next.
    pub first: f32,
    pub every: f32,
    /// The share of the wave's slime (its most since it set off, the
    /// whole slime: the beacon pulls all of it) that must be dead for the
    /// wave to be beaten and a break to begin. Before (12-01 05:00Z to
    /// 18:14Z) a wave ended at 85% dead and a 40 s break followed, so a
    /// squad that kept a few walkers alive kept the wave from ending and
    /// farmed food on a slime that was no threat (his 18:14Z note).
    pub clear: f32,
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
    /// The slime's ceiling grows by this share of its landing a wave held
    /// (`ceiling.rs`), and never falls under it, so a slime killed off
    /// still comes back as big (`Game::endless_home`); it may regrow
    /// `pace` of its walkers a second between waves (`Rules::ceiling_pace`
    /// on a planet is a few tenths of a percent, too slow to refill a
    /// wave's losses in a build phase). At 0.15 with the ceiling free to
    /// fall, the owner's 12-01 04:18Z game had waves of 13,000 walkers,
    /// then 6,000, then 330 to 490 from wave 6 once his squad had cleared
    /// the nests (the birth cap follows the walkers alive), and he quit at
    /// 50,000 food with nothing to spend it on: "Then got super easy".
    pub grow: f32,
    pub pace: f32,
    /// The slime's upkeep while a wave is on, a share of its own: the
    /// march from the far nests is two minutes, and on its own upkeep half
    /// the wave starved on the way (films, run seed 7, idle: 29,500
    /// walkers to 16,400 in 20 s with 2,500 shot) and wave 1 took 5
    /// health off the beacon.
    pub march_upkeep: f32,
    /// A wave's march walks this long before it lets go and streams
    /// (`RaidRules::march_time`, 90 s on a planet; 12-25, open since
    /// 12-01): the march from the far nests takes about two minutes (wave
    /// 1 touched the beacon 2:10 after setting off, the films above), so at
    /// 90 s it let go mid-map and came the rest of the way as loose
    /// walkers, the stream the march was built to replace. It still lets
    /// go at once when it meets the squad or stalls (`march_stall`).
    pub march_time: f32,
}

impl Default for EndlessRules {
    fn default() -> Self {
        EndlessRules {
            on: false,
            // 1000 and 30 s since 2026-12-14 (the owner's card, "Beacon
            // 1000, wave 1 at 0:30", after "I tried to lose and couldn't"
            // on 12-13): at 3000 and 60 s wave 1 first touched the beacon
            // about 3:10 in (a 2-minute march from the far nests) and bit
            // it at 10 to 25 health a second, so a squad thrown away at
            // 0:28 still had the beacon standing at 3:57 and four idle
            // soldiers at it lost only at 6:05 (headless replays of his
            // map, run seed 1796270839). Now 2:55 and 4:33. Tried: 1200
            // alone (idle 4:58), 600 alone (4:01), no march upkeep (6:55,
            // no help): the arrival, not the bite, set the pace.
            beacon_hp: 1000.0,
            beacon_smell: 4.0,
            pull_reach: 4000.0,
            pull: 3.0,
            first: 30.0,
            every: 210.0,
            clear: 0.95,
            size: 0.6,
            size_step: 0.04,
            size_max: 0.9,
            share: 0.9,
            armour_every: 2,
            grow: 0.25,
            pace: 0.03,
            march_upkeep: 0.25,
            march_time: 180.0,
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
    /// The game second the next wave sets off.
    pub until: f32,
    /// Soldiers sent at the beacon after a wave that wiped the squad.
    pub returned: u32,
    /// The wave after which a soldier last came back.
    pub back: u32,
    /// A wave was just held (beaten, or still on as the next set off) and
    /// its shop is still to open (`Game::take_shop`).
    pub shop_due: bool,
    /// The starfall's points already paid into a shop (`Starfall::earned`).
    pub found: u32,
    /// The wave's slime at its most since it set off (`Game::wave_left`),
    /// and the second it set off.
    pub set_off: u32,
    pub began: f32,
    /// Walkers killed in all as it set off (`Game::killed`).
    pub kills0: u32,
    /// Shop points owed for waves called early (`Game::call_wave`).
    pub early: u32,
    /// The second "Next wave" was pressed in this build phase, if it was.
    pub called: Option<f32>,
    /// Food a called wave paid as it set off, for the window to tell
    /// (`Game::take_call_paid`).
    pub call_paid: Option<f32>,
    /// The slime's pods at the map's edges (`Game::endless_pods`).
    pub pods: Vec<(f32, f32)>,
    /// Mini-bosses this wave still owes, and how many have formed in all
    /// (`Game::endless_boss`).
    pub bosses_due: u32,
    pub bosses_formed: u32,
    /// The slime's mass as a pod wave's pods began waking it, this build
    /// phase (`Game::refill_spots`).
    pub pod_base: Option<u32>,
    /// Waves sent with the slime at the engine's slots (`World::slots`):
    /// each adds a blow to the marchers' armour, as the slime can grow no
    /// more (the review, 12-01: from about wave 8 its size stood still).
    pub over: u32,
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
            let pods = self.endless_pods(at);
            self.endless = Some(Endless { beacon: self.buildings.len() - 1, until: t + r.first, pods, ..Endless::default() });
            return;
        };
        if !self.buildings.get(e.beacon).is_some_and(|b| b.alive) {
            self.end = Some(End::Overrun(t));
            self.endless = Some(e);
            return;
        }
        match e.phase {
            Phase::Build => {
                let by = e.called.map_or(e.until, |c| c + CALL_SECS);
                let n = e.wave + 1;
                self.endless_home(&mut e, t, n, by);
                self.endless_called(&mut e, t);
            }
            Phase::Wave => {
                // Its first seconds wake its shortfall; after them the
                // slime breeds no more until it is beaten (`ceiling.rs`).
                if t < e.began + SPAWN_SECS {
                    let (n, by) = (e.wave, e.began + SPAWN_SECS);
                    self.endless_home(&mut e, t, n, by);
                } else {
                    e.pod_base = None;
                }
                e.set_off = e.set_off.max(self.world.mass() as u32);
                self.endless_boss(&mut e, t);
                if self.wave_beaten(&e) {
                    // A break until the clock's next wave.
                    e.phase = Phase::Build;
                    e.called = None;
                    e.pod_base = None;
                    self.endless_held(&mut e);
                }
            }
        }
        // A squad wiped gets one soldier back once a wave is held, at any
        // second after that finds nobody (checked only at the wave's end,
        // a squad that fell to the slime still on the beacon a second
        // later waited a whole wave: idle's film, run seed 7, had none
        // from 385 s on).
        if e.held > 0 && e.back < e.held && self.army() == 0 {
            self.endless_return(e.beacon);
            e.returned += 1;
            e.back = e.held;
        }
        if t >= e.until {
            // The clock's wave, whatever is left of the last: still on, it
            // was held all its time and its shop opens now.
            if e.phase == Phase::Wave {
                self.endless_held(&mut e);
            }
            e.wave += 1;
            e.phase = Phase::Wave;
            e.until = t + r.every;
            e.called = None;
            e.set_off = self.world.mass() as u32;
            e.began = t;
            e.kills0 = self.killed;
            e.bosses_due = Self::endless_bosses(e.wave);
            let slots = self.world.slots();
            if slots > 0 && self.endless_want() as usize * 100 >= slots * 95 {
                e.over += 1;
            }
            self.rules.raid.march_armour = (r.armour_at(e.wave) + e.over).min(15);
            self.rules.raid.march_time = r.march_time;
            let to = self.buildings[e.beacon].at;
            self.send_raid(RaidAim::Building(e.beacon), to, r.size_at(e.wave), r.share, false);
        }
        self.endless = Some(e);
    }

    /// Every wave sent is held now: the beacon stood through it, beaten or
    /// on until the next set off. Its shop is due (one a second at most,
    /// and a wave is held once).
    fn endless_held(&self, e: &mut Endless) {
        if e.held < e.wave {
            e.held = e.wave;
            e.shop_due = true;
        }
    }

    /// Whether the wave on now is in its first seconds, the nests still
    /// waking its slime; past them it breeds no more until it is beaten
    /// (`ceiling.rs`), so "all of it dead" can be reached: the nests'
    /// breeding hid the kills (a greedy bot's wave stood at "37% to go"
    /// for three minutes, film, run seed 7, 12-01).
    pub(super) fn endless_fighting(&self) -> bool {
        self.endless.as_ref().is_some_and(|e| e.phase == Phase::Wave && self.time() >= e.began + SPAWN_SECS)
    }

    /// **The nests refill** between waves (`World::spawn_at`, Enemy's
    /// #1028 for this): once a game second while building, the slime's
    /// shortfall under its ceiling (which never falls under its landing
    /// times `endless_growth`, `ceiling.rs`) is woken on the nests, spread
    /// over the seconds left so it is full as the wave sets off. Nests no
    /// soldier guards take it first: one with the squad on it gets new
    /// slime only while every nest has.
    ///
    /// Before (12-01 04:18Z, the owner's game): a nest under a fifth
    /// covered budded 100 walkers a second up to the ceiling, which fell
    /// with the slime; once his squad had cleared the nests the slime came
    /// back at about 450 a wave. Before that, sending slime home as a raid
    /// (`RaidAim::Home`) did not stick: the walkers drifted back to the
    /// full nest (the third film, run seed 7).
    ///
    /// Since the clock's waves (12-01 18:14Z): in a break before wave `n`,
    /// and in wave `n`'s own first `SPAWN_SECS` (one that set off with the
    /// last still out, or called early), by second `by`.
    fn endless_home(&mut self, e: &mut Endless, t: f32, n: u32, by: f32) {
        let (spots, goal) = self.refill_spots(e, by - t, n);
        let short = goal.saturating_sub(self.world.mass() as u32);
        if short == 0 || spots.is_empty() {
            return;
        }
        // Asked for `NEST_ASK` times the second's share: about a third of
        // the walkers asked for land (rock, water and full cells in the
        // disc), so the even share left the slime at 7,800 of its 28,300
        // as wave 2 set off (film, run seed 7, 97% culled at 2:30). At
        // most the whole shortfall a second, so a nest that lands them all
        // stops at the mark.
        let secs = (by - t).max(1.0);
        let n = ((NEST_ASK * short as f32 / secs).ceil() as u32).min(short);
        // One spot a second, in turn, with all of it: the engine draws
        // its wakes from the step and the slot alone, so a second spot in
        // the same second drew the same slots and got only those that had
        // failed to land at the first (the bug check, 12-01).
        let (at, r) = spots[t as usize % spots.len()];
        self.world.spawn_at(at, r, n);
    }

    /// The wave is beaten: `clear` of its slime is dead, its spawning and
    /// a few seconds over.
    fn wave_beaten(&self, e: &Endless) -> bool {
        self.time() >= e.began + SPAWN_SECS + CLEAR_AFTER && self.wave_left(e) <= 0.0
    }

    /// The share of the wave still to die to beat it: of `clear` x its
    /// slime at its most (`Endless::set_off`), the slime it has lost since,
    /// killed or starved (the whole slime: the beacon pulls all of it, and
    /// it breeds no more past its spawning, `endless_fighting`).
    fn wave_left(&self, e: &Endless) -> f32 {
        if e.set_off == 0 {
            return 0.0;
        }
        let want = (self.rules.endless.clear * e.set_off as f32).max(1.0);
        let dead = e.set_off.saturating_sub(self.world.mass() as u32) as f32;
        (1.0 - dead / want).clamp(0.0, 1.0)
    }

    /// The slime's size the nests refill it to between waves: its landing
    /// grown by the waves held, not the ceiling's roof (three times the
    /// landing from the first second: filled to that before wave 1, the
    /// slime was three times its landing).
    pub(super) fn endless_want(&self) -> u32 {
        ((self.ceiling.start as f32 * self.endless_growth()) as u32).min(self.ceiling.now)
    }

    /// **Next wave** (the owner, 12-01 04:37Z: "there should be a way to
    /// start the next wave because most waves after the initial few, the
    /// slime die halfway through and then I have to sit and wait"): in a
    /// build phase, the wave sets off `CALL_SECS` from now, or as soon
    /// after as the nests have refilled the slime to `CALL_FULL` of its
    /// size (`Game::endless_called`): called the second the squad had
    /// wiped it, the wave would be the scraps. Whether it was called.
    pub fn call_wave(&mut self) -> bool {
        if !self.endless_calls() {
            return false;
        }
        let t = self.time();
        self.endless.as_mut().is_some_and(|e| {
            e.called = Some(t);
            true
        })
    }

    /// A called wave sets off once the slime is refilled, paying a shop
    /// point for every `CALL_PAY_SECS` of the build phase skipped and the
    /// food the squad's pumps and guards would have brought in meanwhile,
    /// at the last `CALL_RATE_SECS`' rate (his 04:43Z: "There
    /// should also a food bonus equal to how much food I would harvest
    /// just waiting because otherwise it will always be beneficial to
    /// wait"). The ledger books it as food given.
    fn endless_called(&mut self, e: &mut Endless, t: f32) {
        let Some(c) = e.called else { return };
        if t < c + CALL_SECS || t >= e.until || (self.world.mass() as f32) < CALL_FULL * self.endless_want() as f32 {
            return;
        }
        // Pumps and guards, not drains: a drain empties its crystal, and
        // ten seconds of the whole squad draining before a call paid half
        // a minute of it again from nothing (the review, 12-01).
        let now = self.income_now(CALL_RATE_SECS);
        let rate = (now[Got::Pump as usize] + now[Got::Guard as usize]).max(0.0);
        let skipped = e.until - t;
        e.early += (skipped / CALL_PAY_SECS) as u32;
        let food = rate * skipped;
        self.bank += food;
        e.call_paid = Some(food);
        e.until = t;
    }

    /// The food a called wave paid as it set off, once.
    pub fn take_call_paid(&mut self) -> Option<f32> {
        self.endless.as_mut()?.call_paid.take()
    }

    /// **The shop between waves**, once a wave is over: whether it is the
    /// whole store (every `STORE_EVERY` waves held, else a pick of one of
    /// three) and the points it brings, `WAVE_PAY` a wave held and the
    /// starfall's since the last. None while no wave has ended since the
    /// last call, with the waves held. The window opens it over the paused game (`Run::endless_sale`).
    pub fn take_shop(&mut self) -> Option<(bool, u32, u32)> {
        let earned = self.starfall.earned();
        let e = self.endless.as_mut().filter(|e| e.shop_due)?;
        e.shop_due = false;
        let pay = WAVE_PAY + earned.saturating_sub(e.found) + std::mem::take(&mut e.early);
        e.found = earned;
        Some((e.held % STORE_EVERY == 0, pay, e.held))
    }

    /// `n` soldiers at the beacon: what the store's Bigger landing sold
    /// between waves (on a planet it reads only as the squad lands).
    pub fn land_at_beacon(&mut self, n: usize) {
        let Some(at) = self.beacon_at() else { return };
        for k in 0..n {
            let a = (k as f32 + self.rng.f32()) / n.max(1) as f32 * std::f32::consts::TAU;
            self.add_soldier_at(at, a);
        }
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
    /// in a wave, else all of it), over its growth (`endless_growth`): the
    /// nests' food held about 40,000 walkers, and the refill woken past
    /// that starved as fast as it woke (film, run seed 7: 41,100 before
    /// wave 5 against 45,300 wanted, 39,300 ten seconds later), so a slime
    /// twice its landing pays half as much a walker.
    pub fn endless_upkeep(&self) -> f32 {
        let wave = if self.beacon_pull().is_some() { self.rules.endless.march_upkeep } else { 1.0 };
        if self.rules.endless.on { wave / self.endless_growth().max(1.0) } else { wave }
    }

    /// A wave may be called now (`Game::call_wave`).
    pub fn endless_calls(&self) -> bool {
        let t = self.time();
        self.endless.as_ref().is_some_and(|e| e.phase == Phase::Build && e.called.is_none() && e.until > t + CALL_SECS)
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
            Phase::Build if e.called.is_some() => format!("Wave {} coming as the nests refill (by {clock}) \u{00B7} beacon {health}% \u{00B7} {} held", e.wave + 1, e.held),
            // A break is earned: the last wave was beaten (the first
            // build phase is none).
            Phase::Build => format!("{}Wave {}{} in {clock} (N: now) \u{00B7} beacon {health}% \u{00B7} {} held", if e.wave > 0 { "Beaten! " } else { "" }, e.wave + 1, wave_extra(e.wave + 1, !e.pods.is_empty()), e.held),
            Phase::Wave => format!("Wave {} attacking, {:.0}% to kill \u{00B7} wave {}{} in {clock} \u{00B7} beacon {health}%", e.wave, (100.0 * self.wave_left(e)).ceil(), e.wave + 1, wave_extra(e.wave + 1, !e.pods.is_empty())),
        })
    }
}

/// What comes with wave `n` beyond the slime, for the HUD (" with a
/// sapper", " from the edges too").
pub fn wave_extra(n: u32, pods: bool) -> String {
    use super::endless_waves::{BOSS_EVERY, BOSS_KINDS, BOSS_MOST, POD_EVERY};
    let mut out = String::new();
    if n >= BOSS_EVERY && n.is_multiple_of(BOSS_EVERY) {
        // The kinds come in turn over the bosses formed so far, which the
        // waves before formed if they could: the first of this wave's.
        let before: u32 = (1..n).map(|k| (k / BOSS_EVERY).min(BOSS_MOST) * u32::from(k.is_multiple_of(BOSS_EVERY))).sum();
        out += &format!(" with a {}", BOSS_KINDS[before as usize % BOSS_KINDS.len()].name());
    }
    if pods && n.is_multiple_of(POD_EVERY) {
        out += " from the edges too";
    }
    out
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

    /// "Next wave" sets the wave off within a few seconds of the call and
    /// owes shop points for the seconds skipped; a second call while it is
    /// on its way does nothing.
    #[test]
    fn a_called_wave_comes_early_and_pays() {
        use super::super::{race_world, Rules};
        // A 60 s build phase (the default before 12-14), so a call at 5 s
        // skips about 50 s.
        let rules = Rules { endless: EndlessRules { on: true, first: 60.0, ..EndlessRules::default() }, ..Rules::default() };
        let mut g = Game::new(race_world(1, 1, 1_000), rules, 1);
        while g.endless.is_none() || g.time() < 5.0 {
            g.step();
        }
        assert!(g.call_wave(), "between waves a wave can be called");
        assert!(!g.endless_calls(), "called once");
        assert!(!g.call_wave(), "a second call does nothing");
        let called = g.time();
        while g.endless.as_ref().is_some_and(|e| e.phase == Phase::Build) && g.time() < 60.0 {
            g.step();
        }
        let e = g.endless.as_ref().unwrap();
        assert_eq!(e.phase, Phase::Wave, "the wave set off");
        assert!(g.time() < called + CALL_SECS + 3.0, "early: {} after a call at {called}", g.time());
        assert!(e.early >= 20, "shop points for about 50 s skipped: {}", e.early);
        assert!(g.take_call_paid().is_some(), "the window hears what it paid");
    }

    /// **Waves on the clock** (the owner, 12-01 18:14Z): the next wave sets
    /// off `every` seconds after the last whatever is left of it, holding
    /// it (its shop due); a wave whose slime is dead past its spawning is
    /// beaten, and the rest of its time is a break in which the slime
    /// breeds again and a wave can be called.
    #[test]
    fn waves_come_on_the_clock_and_a_break_is_earned() {
        use super::super::{race_world, Rules};
        let endless = EndlessRules { on: true, first: 5.0, every: 40.0, ..EndlessRules::default() };
        let mut g = Game::new(race_world(1, 1, 1_000), Rules { endless, ..Rules::default() }, 1);
        let wave = |g: &Game<_>| g.endless.as_ref().map_or((0, 0, Phase::Build), |e| (e.wave, e.held, e.phase));
        while wave(&g).0 < 1 && g.time() < 10.0 {
            g.step();
        }
        let began = g.time();
        assert_eq!(wave(&g), (1, 0, Phase::Wave), "wave 1 at {began}");
        assert!(!g.endless_fighting(), "spawning first");
        assert!(!g.endless_calls(), "no call while a wave is on");
        while wave(&g).0 < 2 && g.time() < began + 45.0 {
            g.step();
        }
        assert_eq!(wave(&g), (2, 1, Phase::Wave), "wave 2 on the clock, wave 1 held unbeaten, at {}", g.time());
        assert!((g.time() - began - 40.0).abs() < 1.5, "40 s on: {}", g.time() - began);
        assert!(g.take_shop().is_some(), "its shop opens");
        assert_eq!(g.rules.raid.march_time, EndlessRules::default().march_time, "a wave's march walks the far nests' two minutes");
        // Past its spawning the slime breeds no more; 99% of it gone, the
        // wave is beaten.
        let two = g.time();
        while g.time() < two + SPAWN_SECS + 1.0 {
            g.step();
        }
        assert!(g.endless_fighting());
        g.endless.as_mut().unwrap().set_off = 100 * g.world.mass() as u32;
        while wave(&g).2 == Phase::Wave && g.time() < two + 39.0 {
            g.step();
        }
        assert_eq!(wave(&g), (2, 2, Phase::Build), "beaten by {}", g.time());
        assert!(g.time() >= two + SPAWN_SECS + CLEAR_AFTER, "not before its spawning and {CLEAR_AFTER} s");
        assert!(g.endless_now().is_some_and(|l| l.starts_with("Beaten!")), "{:?}", g.endless_now());
        assert!(g.endless_calls(), "a break: the next can be called");
        while wave(&g).0 < 3 && g.time() < two + 45.0 {
            g.step();
        }
        assert!((g.time() - two - 40.0).abs() < 1.5, "wave 3 still on the clock: {}", g.time() - two);
    }
}
