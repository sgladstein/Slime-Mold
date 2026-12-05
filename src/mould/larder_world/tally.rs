//! **The fight tally** (the gun range overhaul, 2026-12-01; the owner,
//! 20:57Z: "it should show live stats like histograms of dps, kills,
//! bullet range, other metrics"): what a fight's shots did, kept as running
//! totals and one row a second, for the gun range's stats panel, the run's
//! live meter and the shop DPS thread's hidden test fight. One set of
//! counters, agreed by the three threads that read them.
//!
//! It only reads what the game already counts (`Game::killed`,
//! `fire_killed`, `turret_killed`, `Rounds::killed`, `burned`, `pops`,
//! `last_shots`, `flown`, the soldiers' health) and takes differences, so
//! it changes no rule of the fight and can be started or thrown away at any
//! step. Call `observe` after every game step: `last_shots` holds only the
//! last step's legs.
//!
//! **What it cannot see.** A germ kills in the engine by making a walker
//! starve, so sickness is not among the kills (the engine would need a
//! counter of its own). A fire can't be traced back to the card that lit it,
//! so fire is one cause, not a fused shot's.

use super::{Game, World};
use crate::mould::rounds::{Card, PopBy, MAX_SLOTS, PIECE};

/// What killed a walker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A soldier's bullet striking slime (`Shot::killed`).
    Strike,
    /// A soldier's cast going off: blast, bomb, a modifier's pop, the
    /// readers (`Rounds::killed` less its trail burns and the turrets').
    Burst,
    /// Plants burning and the Scorch trail (`Game::fire_killed`,
    /// `Rounds::burned`).
    Fire,
    /// Turrets' bullets and casts (`Game::turret_killed`).
    Turret,
    /// The devices: the kit's own bangs (`Kit::killed`, in
    /// `Game::killed` since 2026-12-02) and their cards' casts
    /// (`Rounds::device_killed`; in Burst until the review's E,
    /// 2026-12-02).
    Device,
    /// The rest of `Game::killed` (none today; a new kind of kill shows here
    /// until it is named).
    Other,
}

pub const CAUSES: usize = 6;

impl Cause {
    pub const ALL: [Cause; CAUSES] = [Cause::Strike, Cause::Burst, Cause::Fire, Cause::Turret, Cause::Device, Cause::Other];

    pub fn name(self) -> &'static str {
        match self {
            Cause::Strike => "strike",
            Cause::Burst => "burst",
            Cause::Fire => "fire",
            Cause::Turret => "turret",
            Cause::Device => "device",
            Cause::Other => "other",
        }
    }
}

/// A bullet's cast slots: 0 a bullet with no cast (a plain gun's, a
/// turret's), else 1 + the cast's index in its squad's loadout
/// (`Bullet::cast`), a split piece's as its parent's.
pub const CASTS: usize = MAX_SLOTS + 1;

/// The flight histogram's bins, dish cells each, the last one open. The
/// standard rifle reaches 24 dish cells (`Rules::range`), a long gun with
/// Range cards about 50.
pub const FLIGHT_BIN: f32 = 4.0;
pub const FLIGHT_BINS: usize = 16;

/// How a bullet's flight ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightEnd {
    Hit,
    /// It flew its whole range on open ground.
    Range,
    /// A wall or rock stopped it.
    Blocked,
}

pub const ENDS: usize = 3;

impl FlightEnd {
    pub const ALL: [FlightEnd; ENDS] = [FlightEnd::Hit, FlightEnd::Range, FlightEnd::Blocked];

    pub fn name(self) -> &'static str {
        match self {
            FlightEnd::Hit => "hit",
            FlightEnd::Range => "out of range",
            FlightEnd::Blocked => "blocked",
        }
    }
}

/// The kills-a-hit histogram's bins, each its least: 0, 1-5, 6-20, 21-50,
/// 51-200, 201-1000, over 1000. One Blast kills 270 to 450 on planet 1 and
/// one Shatter on a gassed body 1,821 (the field notes thread, 12-01).
pub const KILL_EDGES: [u32; 7] = [0, 1, 6, 21, 51, 201, 1001];
pub const KILL_BINS: usize = KILL_EDGES.len();

/// The bin a hit's kills go in.
pub fn kill_bin(k: u32) -> usize {
    KILL_EDGES.iter().rposition(|&e| k >= e).unwrap_or(0)
}

/// A bin's words: "0", "1-5", .., "1001+".
pub fn kill_bin_name(b: usize) -> String {
    match (KILL_EDGES.get(b), KILL_EDGES.get(b + 1)) {
        (Some(0), _) => "0".into(),
        (Some(lo), Some(hi)) => format!("{lo}-{}", hi - 1),
        (Some(lo), None) => format!("{lo}+"),
        _ => String::new(),
    }
}

/// Of `kills`, which side of a hit: its bullet's strike or a cast's burst.
pub const STRIKES: usize = 0;
pub const BURSTS: usize = 1;

/// Walkers within this many dish cells of a squad's middle are reaching
/// it: the squad's own ground (a ring of 6 soldiers is about 4 across).
pub const NEAR: f32 = 6.0;

/// One fused shot's (cast slot's) bullets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CastTally {
    /// Bullets fired (a buckshot's pellets each).
    pub fired: u32,
    /// Slime hits (a piercing bullet's each).
    pub hits: u32,
    /// Walkers its strikes killed.
    pub kills: u64,
    /// Walkers its casts' bursts killed (`Pop::by`, `Pop::slot`; the
    /// review's E, 2026-12-02: before, a payload's bursts went to the
    /// first slot casting it, a turret's and a device's too).
    pub bursts: u64,
    /// The sum of the dish cells flown to each hit, for the mean.
    pub flight: f64,
}

/// Hits a shot fired, as the panel and the meter print it: "0.93", "2.7"
/// (the review, 2026-12-02: as a percent it read 141% for Pierce and 258%
/// for Split, whose bullets hit more than once).
pub fn hits_each(hits: u32, fired: u32) -> String {
    let v = if fired == 0 { 0.0 } else { hits as f32 / fired as f32 };
    if v >= 9.95 {
        format!("{v:.0}")
    } else if v >= 2.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

impl CastTally {
    /// Hits a shot fired: a piercing bullet's every hit and each split
    /// piece's count, so above 1 for those cards.
    pub fn hit_share(&self) -> f32 {
        if self.fired == 0 {
            0.0
        } else {
            self.hits as f32 / self.fired as f32
        }
    }

    pub fn mean_flight(&self) -> f32 {
        if self.hits == 0 {
            0.0
        } else {
            (self.flight / f64::from(self.hits)) as f32
        }
    }
}

/// One second of the fight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Second {
    pub kills: [u32; CAUSES],
    /// Strike kills by cast slot.
    pub cast_kills: [u32; CASTS],
    /// Burst kills by payload.
    pub burst_kills: Vec<(Card, u32)>,
    /// Burst kills by cast slot (`Pop::slot`), a squad's pops only.
    pub cast_bursts: [u32; CASTS],
    /// Walkers within `NEAR` of a squad, at the second's end.
    pub near: u32,
    /// Soldiers' health lost in it.
    pub hp_lost: f32,
    /// The slime's walkers at its end.
    pub mould: u32,
    /// Bullets fired in it.
    pub fired: u32,
    /// Soldier-seconds alive in it: three soldiers standing the whole
    /// second are 3.
    pub alive: f32,
}

impl Second {
    pub fn total(&self) -> u32 {
        self.kills.iter().sum()
    }
}

/// The counters `observe` takes differences of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Last {
    killed: u32,
    /// The kit's bangs (`Kit::killed`; in `killed` too since 2026-12-02).
    kit_killed: usize,
    device_killed: usize,
    fire_killed: u32,
    turret_killed: u32,
    rounds_killed: usize,
    rounds_burned: usize,
    held_own: u32,
    gassed: usize,
    flung: usize,
}

impl Last {
    fn of<W: World>(g: &Game<W>) -> Last {
        let r = &g.rounds;
        Last { killed: g.killed, kit_killed: g.kit.killed.iter().sum(), device_killed: r.device_killed, fire_killed: g.fire_killed, turret_killed: g.turret_killed, rounds_killed: r.killed, rounds_burned: r.burned, held_own: r.held_own, gassed: r.gassed, flung: r.flung }
    }

    /// Some counter is below `before`'s: the game's were replaced (a new
    /// card set, `g.rounds = Rounds::new(..)`, or a saved game read in),
    /// and a difference would wrap.
    fn behind(&self, before: &Last) -> bool {
        self.killed < before.killed
            || self.kit_killed < before.kit_killed
            || self.device_killed < before.device_killed
            || self.fire_killed < before.fire_killed
            || self.turret_killed < before.turret_killed
            || self.rounds_killed < before.rounds_killed
            || self.rounds_burned < before.rounds_burned
            || self.held_own < before.held_own
            || self.gassed < before.gassed
            || self.flung < before.flung
    }
}

/// A fight's shots and what they did, from `new` on.
#[derive(Clone, Debug, PartialEq)]
pub struct FightTally {
    /// Game seconds at the start.
    pub t0: f32,
    /// Seconds observed.
    pub secs: f32,
    pub start_mould: usize,
    pub mould: usize,
    mould_sum: f64,
    mould_n: u32,
    pub kills: [u64; CAUSES],
    pub casts: [CastTally; CASTS],
    /// `casts` split by the firing soldier's squad (`Soldier::squad`), for
    /// a run's meter, whose squads can carry different loadouts: slot 1 of
    /// one squad is not slot 1 of another.
    pub squads: Vec<[CastTally; CASTS]>,
    /// Burst kills by payload (`Pop::payload`), in the order first seen.
    pub bursts: Vec<(Card, u64)>,
    /// Bullets by how far they flew (`FLIGHT_BIN` dish cells a bin) and how
    /// they ended, `FlightEnd` in order. A soldier's only; a piercing bullet
    /// counts at each hit.
    pub flight: [[u32; FLIGHT_BINS]; ENDS],
    /// Hits by their kills (`kill_bin`): `STRIKES` a bullet's strike,
    /// `BURSTS` a cast's burst.
    pub per_hit: [[u32; KILL_BINS]; 2],
    /// Soldiers' health lost (hit points; `Rules::hp` is one soldier's).
    pub hp_lost: f32,
    /// Casts held because they would have reached the squad
    /// (`Rounds::held_own`, the Blast's self-harm hold).
    pub held: u32,
    /// Walkers put to sleep by gas and flung by bombs and shoves.
    pub gassed: u64,
    pub flung: u64,
    /// Seconds from the start to the first kill.
    pub first_kill: Option<f32>,
    /// Seconds from the start to the first bullet a soldier fired.
    pub first_shot: Option<f32>,
    /// Soldier-seconds alive from the first shot on: what a squad's kills
    /// are shared over for a gun's damage a second (`per_soldier`), so a
    /// walk up to the slime, a soldier bought or one lost don't count.
    pub soldier_secs: f64,
    /// One row a whole second, oldest first.
    pub seconds: Vec<Second>,
    /// The second being filled.
    pub now: Second,
    last: Last,
    hp: Vec<f32>,
    /// The round's pops before this number are counted (`Rounds::pops_since`:
    /// the rounds drop their oldest past `POPS_MOST`).
    pops_done: u64,
}

/// A pop's kills are all in by this many ticks after it is cast (its burst
/// runs in the step's batch, `Rounds::flush`).
const POP_SETTLE: u64 = 8;

impl FightTally {
    pub fn new<W: World>(g: &Game<W>) -> FightTally {
        FightTally {
            t0: g.time(),
            secs: 0.0,
            start_mould: g.mould,
            mould: g.mould,
            mould_sum: 0.0,
            mould_n: 0,
            kills: [0; CAUSES],
            casts: [CastTally::default(); CASTS],
            squads: Vec::new(),
            bursts: Vec::new(),
            flight: [[0; FLIGHT_BINS]; ENDS],
            per_hit: [[0; KILL_BINS]; 2],
            hp_lost: 0.0,
            held: 0,
            gassed: 0,
            flung: 0,
            first_kill: None,
            first_shot: None,
            soldier_secs: 0.0,
            seconds: Vec::new(),
            now: Second::default(),
            last: Last::of(g),
            hp: g.soldiers.iter().map(|s| s.hp.max(0.0)).collect(),
            pops_done: g.rounds.pops_made(),
        }
    }

    /// Every kill so far.
    pub fn total(&self) -> u64 {
        self.kills.iter().sum()
    }

    pub fn kills_of(&self, c: Cause) -> u64 {
        self.kills[c as usize]
    }

    /// The slime's mean walkers over the fight.
    pub fn mould_mean(&self) -> f32 {
        if self.mould_n == 0 {
            self.mould as f32
        } else {
            (self.mould_sum / f64::from(self.mould_n)) as f32
        }
    }

    /// Bullets fired, every cast slot's.
    pub fn fired(&self) -> u32 {
        self.casts.iter().map(|c| c.fired).sum()
    }

    pub fn hits(&self) -> u32 {
        self.casts.iter().map(|c| c.hits).sum()
    }

    /// Kills a second over the last `n` whole seconds (all of them if
    /// fewer).
    pub fn rate(&self, n: usize) -> f32 {
        let k = self.seconds.len().min(n);
        if k == 0 {
            return 0.0;
        }
        self.seconds[self.seconds.len() - k..].iter().map(|s| s.total() as f32).sum::<f32>() / k as f32
    }

    /// Kills a second over the whole fight.
    pub fn mean_rate(&self) -> f32 {
        if self.secs <= 0.0 {
            0.0
        } else {
            self.total() as f32 / self.secs
        }
    }

    /// Kills a soldier-second alive from the first shot on: one soldier's
    /// share of the squad's kills a second while it fights (the shop's
    /// fitted DPS is this against the plain rifle's, `dps::Cal`).
    pub fn per_soldier(&self) -> f32 {
        if self.soldier_secs <= 1e-6 {
            0.0
        } else {
            (self.total() as f64 / self.soldier_secs) as f32
        }
    }

    /// `per_soldier` over the first `n` whole seconds, from the second of
    /// the first shot (a Trial's A at the second B has reached).
    pub fn per_soldier_first(&self, n: usize) -> f32 {
        let Some(first) = self.first_shot else { return 0.0 };
        let rows = self.seconds.iter().take(n).skip(first as usize);
        let (k, alive) = rows.fold((0.0, 0.0), |(k, al), s| (k + s.total() as f32, al + s.alive));
        if alive <= 1e-6 {
            0.0
        } else {
            k / alive
        }
    }

    /// `per_soldier` over the last `n` whole seconds (all of them if
    /// fewer).
    pub fn per_soldier_last(&self, n: usize) -> f32 {
        let k = self.seconds.len().min(n);
        let rows = &self.seconds[self.seconds.len() - k..];
        let alive: f32 = rows.iter().map(|s| s.alive).sum();
        if alive <= 1e-6 {
            0.0
        } else {
            rows.iter().map(|s| s.total() as f32).sum::<f32>() / alive
        }
    }

    /// The seconds by their kills, bins of `width` kills (the last open):
    /// the damage-a-second histogram.
    pub fn rate_hist(&self, width: u32, bins: usize) -> Vec<u32> {
        let mut h = vec![0; bins.max(1)];
        for s in &self.seconds {
            let b = ((s.total() / width.max(1)) as usize).min(h.len() - 1);
            h[b] += 1;
        }
        h
    }

    /// Takes in the step just run. Call it after every step.
    /// Takes `g`'s counters as the new starting point without counting
    /// the steps since the last observe: the gun range while a Trial's
    /// result is up (the review, 2026-12-02: the step the window finished
    /// after the pause, diffed later, put its strike kills in Other).
    pub fn rebase<W: World>(&mut self, g: &Game<W>) {
        self.last = Last::of(g);
        self.pops_done = g.rounds.pops_made();
        self.hp = g.soldiers.iter().map(|s| s.hp.max(0.0)).collect();
    }

    pub fn observe<W: World>(&mut self, g: &Game<W>) {
        let since = g.time() - self.t0;
        let now = Last::of(g);
        // The game's counters ran backwards (its card set replaced
        // mid-planet, H off a run): start again from here rather than wrap
        // (the review, 2026-12-02: Burst kills read 4,294,967,296).
        if now.behind(&self.last) || g.rounds.pops_made() < self.pops_done {
            self.rebase(g);
            return;
        }
        let last = std::mem::replace(&mut self.last, now);
        let sc = g.world.scale().max(1e-6);
        // Strikes: each leg that hit slime. With flying bullets the legs
        // are the bullets in order (`Game::flown`), so a leg's flight is
        // its bullet's whole flight so far.
        let (mut strike, mut turret_strike) = (0u32, 0u32);
        for (q, sh) in g.last_shots.iter().enumerate() {
            let Some(by) = sh.by else {
                turret_strike += sh.killed;
                continue;
            };
            let c = ((sh.cast & !PIECE) as usize).min(CASTS - 1);
            let sq = g.soldiers.get(by).map_or(0, |s| s.squad as usize);
            if self.squads.len() <= sq {
                self.squads.resize(sq + 1, [CastTally::default(); CASTS]);
            }
            strike += sh.killed;
            self.now.cast_kills[c] += sh.killed;
            self.casts[c].kills += u64::from(sh.killed);
            self.squads[sq][c].kills += u64::from(sh.killed);
            if sh.fired {
                self.casts[c].fired += 1;
                self.squads[sq][c].fired += 1;
                self.now.fired += 1;
                self.first_shot.get_or_insert(since);
            }
            let before = g.flown.get(q).map_or(0.0, |b| b.flown);
            let left = g.flown.get(q).map(|b| b.left);
            let (end, d) = match sh.hit {
                Some(h) => (FlightEnd::Hit, before + (h.0 - sh.from.0).hypot(h.1 - sh.from.1)),
                None => {
                    let len = (sh.to.0 - sh.from.0).hypot(sh.to.1 - sh.from.1);
                    // A bullet still flying ended no flight this step.
                    if left.is_some_and(|l| l - len > 1e-3) {
                        continue;
                    }
                    let end = if g.world.clear(sh.to.0, sh.to.1) || super::shots::on_face(&g.world, sh.to) { FlightEnd::Range } else { FlightEnd::Blocked };
                    (end, before + len)
                }
            };
            let d = d / sc;
            if end == FlightEnd::Hit {
                self.casts[c].hits += 1;
                self.casts[c].flight += f64::from(d);
                self.squads[sq][c].hits += 1;
                self.squads[sq][c].flight += f64::from(d);
                self.per_hit[STRIKES][kill_bin(sh.killed)] += 1;
            }
            let b = ((d / FLIGHT_BIN) as usize).min(FLIGHT_BINS - 1);
            self.flight[end as usize][b] += 1;
        }
        let fire = (now.fire_killed - last.fire_killed) + (now.rounds_burned - last.rounds_burned) as u32;
        let turret = now.turret_killed - last.turret_killed;
        let rounds = (now.rounds_killed - last.rounds_killed) as u32;
        let burned = (now.rounds_burned - last.rounds_burned) as u32;
        // The turrets' casts are in `Rounds::killed` and `turret_killed`
        // both: they are the turrets'.
        // The devices' casts are in `Rounds::killed` too, and the kit's
        // bangs in `Game::killed` only.
        let dev_cast = (now.device_killed - last.device_killed) as u32;
        let device = dev_cast + (now.kit_killed - last.kit_killed) as u32;
        let burst = rounds.saturating_sub(burned).saturating_sub(turret.saturating_sub(turret_strike)).saturating_sub(dev_cast);
        let all = now.killed - last.killed;
        let other = all.saturating_sub(strike + burst + fire + turret + device);
        for (c, k) in [(Cause::Strike, strike), (Cause::Burst, burst), (Cause::Fire, fire), (Cause::Turret, turret), (Cause::Device, device), (Cause::Other, other)] {
            self.kills[c as usize] += u64::from(k);
            self.now.kills[c as usize] += k;
        }
        if all > 0 && self.first_kill.is_none() {
            self.first_kill = Some(since);
        }
        // Bursts by payload and by squad and slot, each pop once its kills
        // are in; a turret's and a device's are their causes', not the
        // squads' (the review's E).
        let tick = g.world.ticks();
        let pops = g.rounds.pops_since(self.pops_done);
        self.pops_done = self.pops_done.max(g.rounds.pops_gone);
        for p in pops.iter().take_while(|p| p.tick + POP_SETTLE <= tick) {
            if matches!(p.by, PopBy::Turret | PopBy::Device) {
                self.pops_done += 1;
                continue;
            }
            self.per_hit[BURSTS][kill_bin(p.killed as u32)] += 1;
            if let PopBy::Squad(q) = p.by {
                let (q, c) = (q as usize, (p.slot as usize).min(CASTS - 1));
                if self.squads.len() <= q {
                    self.squads.resize(q + 1, [CastTally::default(); CASTS]);
                }
                self.casts[c].bursts += p.killed as u64;
                self.squads[q][c].bursts += p.killed as u64;
                self.now.cast_bursts[c] += p.killed as u32;
            }
            if p.killed > 0 {
                match self.bursts.iter_mut().find(|(c, _)| *c == p.payload) {
                    Some(b) => b.1 += p.killed as u64,
                    None => self.bursts.push((p.payload, p.killed as u64)),
                }
                match self.now.burst_kills.iter_mut().find(|(c, _)| *c == p.payload) {
                    Some(b) => b.1 += p.killed as u32,
                    None => self.now.burst_kills.push((p.payload, p.killed as u32)),
                }
            }
            self.pops_done += 1;
        }
        // Health lost, a new soldier at the health it came with.
        for (k, s) in g.soldiers.iter().enumerate() {
            let hp = s.hp.max(0.0);
            match self.hp.get_mut(k) {
                Some(was) => {
                    if hp < *was {
                        self.hp_lost += *was - hp;
                        self.now.hp_lost += *was - hp;
                    }
                    *was = hp;
                }
                None => self.hp.push(hp),
            }
        }
        self.held += now.held_own - last.held_own;
        self.gassed += (now.gassed - last.gassed) as u64;
        self.flung += (now.flung - last.flung) as u64;
        self.mould = g.mould;
        self.mould_sum += g.mould as f64;
        self.mould_n += 1;
        // The soldiers alive over the step, from the first shot on.
        let alive = g.soldiers.iter().filter(|s| s.alive).count() as f32 * (since - self.secs).max(0.0);
        self.now.alive += alive;
        if self.first_shot.is_some() {
            self.soldier_secs += f64::from(alive);
        }
        self.secs = since;
        // A whole second done: its row, with the slime near the squads.
        while since >= (self.seconds.len() + 1) as f32 {
            let mut row = std::mem::take(&mut self.now);
            row.mould = g.mould as u32;
            row.near = g.live_squads().iter().filter_map(|&q| g.middle(q)).map(|m| g.world.walkers_in(m, NEAR * sc)).sum();
            self.seconds.push(row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    #[test]
    fn kill_bins_cover_every_count() {
        assert_eq!((kill_bin(0), kill_bin(1), kill_bin(5), kill_bin(6), kill_bin(50), kill_bin(51)), (0, 1, 1, 2, 3, 4));
        assert_eq!((kill_bin(1000), kill_bin(1001), kill_bin(u32::MAX)), (5, 6, 6));
        let names: Vec<String> = (0..KILL_BINS).map(kill_bin_name).collect();
        assert_eq!(names, ["0", "1-5", "6-20", "21-50", "51-200", "201-1000", "1001+"]);
    }

    #[test]
    fn the_tally_adds_up_to_the_games_kills_and_shots() {
        // A squad attacking the race world's slime with a Blast loadout:
        // every kill lands in one cause, every bullet fired in one cast slot,
        // and the rows a second hold every kill of the whole seconds.
        let mut w = BigDish::new(race_params(2, 2, 3000));
        w.threads = 1;
        let mut g = Game::new(w, Rules::default(), 2);
        for _ in 0..30 {
            g.step();
        }
        g.rounds = crate::mould::rounds::Rounds::new(vec![Card::Blast], crate::mould::rounds::RoundRules::default());
        g.with_rounds(|rd, g| rd.arm(g));
        g.bank = 1.0e9;
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Attack));
        }
        let mut t = FightTally::new(&g);
        let (killed0, shots0) = (g.killed, g.shots);
        for _ in 0..(30 * g.rules.tps / g.rules.frame_ticks.max(1)) {
            g.step();
            t.observe(&g);
            if g.end.is_some() {
                break;
            }
        }
        assert_eq!(t.total(), u64::from(g.killed - killed0), "causes {:?}", t.kills);
        assert_eq!(t.fired(), g.shots - shots0, "every bullet fired in one slot");
        // The squads' split adds up to the slots'.
        for c in 0..CASTS {
            let sum = |f: fn(&CastTally) -> u64| t.squads.iter().map(|s| f(&s[c])).sum::<u64>();
            let all = &t.casts[c];
            assert_eq!((sum(|x| u64::from(x.fired)), sum(|x| u64::from(x.hits)), sum(|x| x.kills)), (u64::from(all.fired), u64::from(all.hits), all.kills), "slot {c}");
        }
        assert!(t.kills_of(Cause::Strike) > 0 && t.kills_of(Cause::Burst) > 0, "causes {:?}", t.kills);
        assert_eq!(t.kills_of(Cause::Other), 0, "nothing unnamed: {:?}", t.kills);
        let rows: u64 = t.seconds.iter().map(|s| u64::from(s.total())).sum();
        assert_eq!(rows + u64::from(t.now.total()), t.total());
        assert_eq!(t.seconds.len(), t.secs as usize);
        // The Blast's bursts are its payload's, and each counted hit is in
        // the flight histogram.
        assert!(t.bursts.iter().any(|(c, k)| *c == Card::Blast && *k > 0), "bursts {:?}", t.bursts);
        let hit_flights: u32 = t.flight[FlightEnd::Hit as usize].iter().sum();
        assert_eq!(hit_flights, t.hits());
        assert_eq!(t.per_hit[STRIKES].iter().sum::<u32>(), t.hits());
        // The bursts by slot are the squad's own (the review's E): the
        // Blast's slot holds them all, split by squad as the strikes are.
        let by_slot: u64 = t.casts.iter().map(|c| c.bursts).sum();
        let by_payload: u64 = t.bursts.iter().map(|b| b.1).sum();
        assert_eq!(by_slot, by_payload, "every squad pop has its slot");
        assert!(t.casts[1].bursts > 0 && t.casts[0].bursts == 0, "slot 1 casts the Blast: {:?}", t.casts.map(|c| c.bursts));
        assert_eq!(t.squads.iter().map(|s| s[1].bursts).sum::<u64>(), t.casts[1].bursts);
    }

    /// A device's cards going off (a canister, a mine's cards) are the
    /// Device cause, not a squad's burst (the review's E, 2026-12-02).
    #[test]
    fn a_devices_casts_are_its_own_not_a_squads() {
        // As rounds.rs's `a_devices_and_a_sprayers_lone_cards_show`: the
        // slime's core, three seconds in.
        let mut g = Game::new(super::super::race_world(1, 2, 5_000), Rules::default(), 1);
        for _ in 0..(g.rules.tps * 3) {
            g.step();
        }
        let mut t = FightTally::new(&g);
        let at = g.core;
        g.with_rounds(|rd, g| rd.cast_device_at(g, at, &[Card::Blast]));
        for _ in 0..(2 * g.rules.tps / g.rules.frame_ticks.max(1)) {
            g.step();
            t.observe(&g);
        }
        assert!(g.rounds.device_killed > 0, "the device's blast killed");
        assert_eq!(t.kills_of(Cause::Device), g.rounds.device_killed as u64, "causes {:?}", t.kills);
        assert!(t.bursts.is_empty() && t.casts.iter().all(|c| c.bursts == 0), "no squad's: {:?}", t.bursts);
    }

    /// The game's counters replaced mid-fight (H off a run puts in a new
    /// `Rounds`; the review, 2026-12-02): the tally starts again from there
    /// instead of wrapping, and goes on adding up.
    #[test]
    fn the_tally_starts_again_when_the_games_counters_run_back() {
        let mut w = BigDish::new(race_params(2, 2, 3000));
        w.threads = 1;
        let mut g = Game::new(w, Rules::default(), 2);
        for _ in 0..30 {
            g.step();
        }
        let blast = || crate::mould::rounds::Rounds::new(vec![Card::Blast], crate::mould::rounds::RoundRules::default());
        g.rounds = blast();
        g.with_rounds(|rd, g| rd.arm(g));
        g.bank = 1.0e9;
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Attack));
        }
        let mut t = FightTally::new(&g);
        for _ in 0..450 {
            g.step();
            t.observe(&g);
        }
        let before = t.total();
        assert!(before > 0 && g.rounds.killed > 0, "the Blast killed");
        g.rounds = blast();
        g.with_rounds(|rd, g| rd.arm(g));
        for _ in 0..120 {
            g.step();
            t.observe(&g);
        }
        assert!(t.total() >= before && t.total() < before + 1_000_000, "no wrap: {} after {before}", t.total());
        assert!(t.kills.iter().all(|&k| k < 1_000_000), "{:?}", t.kills);
    }
}
