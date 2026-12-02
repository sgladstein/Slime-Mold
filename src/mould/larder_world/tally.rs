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
use crate::mould::rounds::{Card, MAX_SLOTS, PIECE};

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
    /// The rest of `Game::killed` (none today; a new kind of kill shows here
    /// until it is named).
    Other,
}

pub const CAUSES: usize = 5;

impl Cause {
    pub const ALL: [Cause; CAUSES] = [Cause::Strike, Cause::Burst, Cause::Fire, Cause::Turret, Cause::Other];

    pub fn name(self) -> &'static str {
        match self {
            Cause::Strike => "strike",
            Cause::Burst => "burst",
            Cause::Fire => "fire",
            Cause::Turret => "turret",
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
    /// Walkers within `NEAR` of a squad, at the second's end.
    pub near: u32,
    /// Soldiers' health lost in it.
    pub hp_lost: f32,
    /// The slime's walkers at its end.
    pub mould: u32,
    /// Bullets fired in it.
    pub fired: u32,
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
        Last { killed: g.killed, fire_killed: g.fire_killed, turret_killed: g.turret_killed, rounds_killed: r.killed, rounds_burned: r.burned, held_own: r.held_own, gassed: r.gassed, flung: r.flung }
    }

    /// Some counter is below `before`'s: the game's were replaced (a new
    /// card set, `g.rounds = Rounds::new(..)`, or a saved game read in),
    /// and a difference would wrap.
    fn behind(&self, before: &Last) -> bool {
        self.killed < before.killed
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
                    let end = if g.world.clear(sh.to.0, sh.to.1) { FlightEnd::Range } else { FlightEnd::Blocked };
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
        let burst = rounds.saturating_sub(burned).saturating_sub(turret.saturating_sub(turret_strike));
        let all = now.killed - last.killed;
        let other = all.saturating_sub(strike + burst + fire + turret);
        for (c, k) in [(Cause::Strike, strike), (Cause::Burst, burst), (Cause::Fire, fire), (Cause::Turret, turret), (Cause::Other, other)] {
            self.kills[c as usize] += u64::from(k);
            self.now.kills[c as usize] += k;
        }
        if all > 0 && self.first_kill.is_none() {
            self.first_kill = Some(since);
        }
        // Bursts by payload, each pop once its kills are in.
        let tick = g.world.ticks();
        let pops = g.rounds.pops_since(self.pops_done);
        self.pops_done = self.pops_done.max(g.rounds.pops_gone);
        for p in pops.iter().take_while(|p| p.tick + POP_SETTLE <= tick) {
            self.per_hit[BURSTS][kill_bin(p.killed as u32)] += 1;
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
