//! **The play log** (whole-game review W13, 2026-11-15): what a round in the
//! window did, a line a game second, so a thread can read the owner's play
//! instead of asking for it. The window writes one file a round into the
//! folder `play-logs/` beside the game (gitignored), named by when the
//! round began, its map and its seed (`file_name`); `examples/playlog.rs`
//! reads one back and prints the summary (`summary`). Until 2026-11-17 it
//! was `larder-world-log-MAP-SEED.txt` beside the replay, which the next
//! round on the same map and seed wrote over, so a session of play left
//! only its last round. `play.cmd` sends the folder to the repository's
//! `play-logs` branch when the game quits (the owner, 11-17 17:39Z: "yes
//! play logs is a great idea").
//!
//! The replay (`Game::replay_text`) already holds the commands, but it
//! replays only on the machine that made it (CPU and GPU maths differ
//! across machines) and says nothing of what happened. The log says what
//! happened in plain numbers: the mould's walkers and mass, soldiers,
//! squads, the bank, income, shots and kills, the buildings standing, and
//! the window's frame times (p50 and p95 over the second), with each
//! command at the second it was given.
//!
//! The format is one record a line, `key=value` words after a tag:
//!
//! ```text
//! log map=planet:1:7 seed=7 when=2026-11-17T21:03:11Z build=3127:d08583d:2026-11-17 mode=squads planet=1 run=7 tier=drifter switches=far_smell:on keys=far_smell=1
//! t=12 mould=1834 mass=1834 soldiers=6 squads=1 bank=40 income=120 pumped=0 shots=55 killed=300 pumps=0 turrets=0 walls=0 other=0 crystals=0.991 stuck=0 p50=3.1 p95=6.0
//! cmd t=12.4 order 0 move 310 200
//! note n=1 t=47.2 x=310 y=200 zoom=6.0
//! spend t=14.0 what=pump food=500 b=0
//! end t=301 verdict=lost
//! ```
//!
//! A reader skips any word it doesn't know, so new words can be added.
//!
//! **What else it writes** (2026-11-30, the log review, after threads had
//! replayed or re-played the owner's rounds to learn what the log lacked):
//! `map` lines once (each crystal's place and size, the larder), `fell`
//! and `lost` lines when soldiers fall (by cause and place) or buildings go
//! down, and every 10 s a `crystals` line (charge, take, cover, held,
//! guarded), a `squad` line per squad and a coarse `slime` map; since
//! 2026-12-09 a `touch` line when the slime first reaches each crystal
//! (`Playlog::touches`). The window
//! adds `frames` (with the camera's `at=`), `sound` and `gun` lines. The
//! review page and its source: `Reports/play-log-review-2026-11-30/`.
//!
//! **A note** (2026-11-17, the plan's play record) is the player's mark:
//! F9 in play writes the game second and where the camera was looking, so
//! "note 2 was the slime walking through my wall" in a sentence afterwards
//! points a thread at the exact second of the log. It has no words of its
//! own yet: typing in play needs a text field the HUD does not have.

use super::larder_world::{BossPhase, Game, Kind, World};

/// The folder the window writes its logs in, beside the game.
pub const DIR: &str = "play-logs";

/// A moment as the log writes it, UTC: `2026-11-17T21:03:11Z` from seconds
/// since 1970 (the standard library has no calendar; this is the usual
/// days-to-date arithmetic, good for any date the game will see).
pub fn stamp(unix_secs: u64) -> String {
    let (days, rem) = (unix_secs / 86_400, unix_secs % 86_400);
    // Days since 0000-03-01, in 400-year eras of 146,097 days.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// A round's log file in `DIR`: when it began (`stamp`, its colons as
/// dashes for Windows), the map and the seed, so files sort by time and
/// no round writes over another.
pub fn file_name(when: &str, map: &str, seed: u64) -> String {
    let safe = |s: &str| s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect::<String>();
    format!("{}-{}-{seed}.txt", safe(when), safe(map))
}

/// The writer: gathers a second's frame times and the commands since the
/// last line, and gives the text to append.
#[derive(Clone, Debug, Default)]
pub struct Playlog {
    frames: Vec<f32>,
    cmds: usize,
    /// The raids and ended mini-bosses already written, and the ticks the
    /// live mini-bosses written formed at (`events`).
    raids: usize,
    ended: usize,
    born: Vec<u64>,
    /// The biting front's waves already written (`Game::front`, 12-09).
    fronts: usize,
    /// Raids and front waves beaten so far (`Cores::raids_beaten`, each a
    /// core dropped; 12-09, the fight readout).
    beaten: u32,
    /// Pounces already written (`Bosses::pounces`, 2026-12-02).
    pounces: u32,
    /// Rolls already written (`Bosses::rolls`, 2026-12-02).
    rolls: u32,
    /// The ledger's one-off spends already written (`spends`).
    spends: usize,
    /// The map is written once a round (`map`), at its first second.
    mapped: bool,
    /// The crystals the slime has reached this round (`touches`).
    touched: Vec<bool>,
    /// Each soldier's and building's life at the last second, and the
    /// soldiers' fall counters then (`losses`).
    alive: Vec<bool>,
    up: Vec<bool>,
    fell: [u32; 3],
    /// The surges counted at the last second and the game second the count
    /// last rose (`losses`' `by=`).
    surge: (u32, f32),
    /// The slime's births and deaths at the last second (`life_words`).
    life: Option<crate::mould::larder_world::SlimeLife>,
}

/// Frame-time quantile `q` (0-1) in milliseconds of `ms` (sorted here).
fn quantile(ms: &mut [f32], q: f32) -> f32 {
    if ms.is_empty() {
        return 0.0;
    }
    ms.sort_by(f32::total_cmp);
    ms[((ms.len() - 1) as f32 * q).round() as usize]
}

impl Playlog {
    /// The header line.
    pub fn head(map: &str, seed: u64, extra: &[(&str, String)]) -> String {
        let mut s = format!("log map={} seed={seed}", map.replace(' ', "_"));
        for (k, v) in extra {
            s += &format!(" {k}={}", v.replace(' ', "_"));
        }
        s + "\n"
    }

    /// The player's mark `n` (from 1) at game second `t`, with the place
    /// the camera was centred on (world units) and its zoom.
    pub fn note(n: u32, t: f32, at: (f32, f32), zoom: f32) -> String {
        format!("note n={n} t={t:.1} x={:.0} y={:.0} zoom={zoom:.1}\n", at.0, at.1)
    }

    /// One window frame took `ms` milliseconds.
    pub fn frame(&mut self, ms: f32) {
        self.frames.push(ms);
    }

    /// The commands given since the last call (from `Game::log`), one line
    /// each at their game second.
    pub fn commands<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = String::new();
        // A new round's log starts again from 0.
        if g.log.len() < self.cmds {
            self.cmds = 0;
        }
        for (t, c) in &g.log[self.cmds..] {
            let secs = t.saturating_sub(g.landed) as f32 / g.rules.tps as f32;
            s += &format!("cmd t={secs:.1} {}\n", c.to_line());
        }
        self.cmds = g.log.len();
        s
    }

    /// **The slime's events since the last call** (2026-11-20, the
    /// mini-boss thread): each raid sent, each mini-boss as it forms and
    /// ends, and every 5 game seconds each live one's phase, members and
    /// place (world units) and its nearest soldier. The logs said nothing
    /// of either until then, so a thread reading the owner's play could not
    /// tell what a mini-boss had done to him.
    ///
    /// ```text
    /// raid t=204.0 to=22,170 held=14738 share=0.60 size=0.17
    /// front t=163.0 most=3903 at=310,122
    /// beaten t=171.0 n=1
    /// boss t=190.0 formed kind=hunter cause=Crowd grade=0.50 at=325,69
    /// boss t=195.0 kind=hunter phase=hunt members=437 at=324,70 near=330
    /// boss t=205.0 ended=Broken kind=hunter members=15 first=437 stole=0
    /// boss t=212.0 pounce kind=hunter members=380 at=300,120 to=330,150
    /// ```
    pub fn events<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = String::new();
        let t = g.time();
        if g.raids.sent.len() < self.raids || g.bosses.ended.len() < self.ended {
            (self.raids, self.ended) = (0, 0);
            self.born.clear();
        }
        for r in &g.raids.sent[self.raids..] {
            s += &format!("raid t={t:.1} to={:.0},{:.0} held={} share={:.2} size={:.2}{}\n", r.to.0, r.to.1, r.held, r.share, r.size, if r.last_stand { " last_stand=1" } else { "" });
        }
        self.raids = g.raids.sent.len();
        // The biting front's waves (12-09, in the raid timer's place), each
        // once its lunge is over (15 game seconds on), with the most of it
        // that lunged at once and where.
        if g.front.waves.len() < self.fronts {
            self.fronts = 0;
        }
        let over = g.world.ticks().saturating_sub(15 * g.rules.tps as u64);
        for w in g.front.waves[self.fronts..].iter().take_while(|w| w.tick <= over) {
            s += &format!("front t={:.1} most={} at={:.0},{:.0}\n", g.at_secs(w.tick), w.most, w.at.0, w.at.1);
            self.fronts += 1;
        }
        // A raid or front wave the guns beat (it drops a core), each time
        // the count rises: `beaten t=SECS n=TOTAL`.
        if g.cores.raids_beaten < self.beaten {
            self.beaten = 0;
        }
        if g.cores.raids_beaten > self.beaten {
            s += &format!("beaten t={t:.1} n={}\n", g.cores.raids_beaten);
            self.beaten = g.cores.raids_beaten;
        }
        for (b, how, _) in &g.bosses.ended[self.ended..] {
            s += &format!("boss t={t:.1} ended={how:?} kind={} members={} first={} stole={:.0}\n", b.kind.name(), b.members, b.first, b.stolen);
        }
        self.ended = g.bosses.ended.len();
        // Each pounce as it leaps (the mini-boss behaviour thread,
        // 2026-12-02): from where, to where, its nearest soldier then.
        if g.bosses.pounces < self.pounces {
            self.pounces = 0;
        }
        if g.bosses.pounces > self.pounces {
            for b in g.bosses.live.iter().filter(|b| matches!(b.phase, BossPhase::Leap(..)) && b.pounced + g.rules.tps as u64 > g.world.ticks()) {
                let BossPhase::Leap(to, _) = b.phase else { continue };
                s += &format!("boss t={t:.1} pounce kind={} members={} at={:.0},{:.0} to={:.0},{:.0}\n", b.kind.name(), b.members, b.centre.0, b.centre.1, to.0, to.1);
            }
            self.pounces = g.bosses.pounces;
        }
        // Each roll as it sets off (the same thread): from where, to where.
        if g.bosses.rolls < self.rolls {
            self.rolls = 0;
        }
        if g.bosses.rolls > self.rolls {
            for b in g.bosses.live.iter().filter(|b| matches!(b.phase, BossPhase::Roll(..)) && b.pounced + g.rules.tps as u64 > g.world.ticks()) {
                let BossPhase::Roll(to, _) = b.phase else { continue };
                s += &format!("boss t={t:.1} roll kind={} members={} at={:.0},{:.0} to={:.0},{:.0}\n", b.kind.name(), b.members, b.centre.0, b.centre.1, to.0, to.1);
            }
            self.rolls = g.bosses.rolls;
        }
        let every = (5 * g.rules.tps) as u64;
        for b in &g.bosses.live {
            if !self.born.contains(&b.born) {
                self.born.push(b.born);
                s += &format!("boss t={t:.1} formed kind={} cause={:?} grade={:.2} at={:.0},{:.0}\n", b.kind.name(), b.cause, b.grade, b.at.0, b.at.1);
            } else if g.world.ticks().saturating_sub(b.born) / every != g.world.ticks().saturating_sub(b.born + g.rules.tps as u64) / every {
                let phase = match b.phase {
                    _ if b.seed > 0 => "burrow",
                    BossPhase::Gather => "gather",
                    BossPhase::Hunt(_) => "hunt",
                    BossPhase::Go(_) => "go",
                    BossPhase::Sit(..) => "sit",
                    BossPhase::Back(..) => "back",
                    BossPhase::Crouch(_) => "crouch",
                    BossPhase::Leap(..) => "leap",
                    BossPhase::Wind(_) => "wind",
                    BossPhase::Roll(..) => "roll",
                    BossPhase::Whip(_) => "whip",
                };
                let near = g.soldiers.iter().filter(|x| x.alive).map(|x| (x.x - b.centre.0).hypot(x.y - b.centre.1)).fold(f32::INFINITY, f32::min);
                s += &format!("boss t={t:.1} kind={} phase={phase} members={} at={:.0},{:.0} near={near:.0}\n", b.kind.name(), b.members, b.centre.0, b.centre.1);
            }
        }
        self.born.retain(|&k| g.bosses.live.iter().any(|b| b.born == k));
        s
    }

    /// **The food ledger's spends since the last call** (2026-11-30, the
    /// economy readout): each one-off spend at its tick, what it bought,
    /// its food (negative for a refund) and its building. Before, a thread
    /// worked spends out from the bank's fall beside each command.
    ///
    /// ```text
    /// spend t=70.7 what=soldier food=400
    /// spend t=150.5 what=pump food=500 b=3
    /// ```
    pub fn spends<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = String::new();
        let all = &g.ledger.spends;
        if all.len() < self.spends {
            self.spends = 0;
        }
        for sp in &all[self.spends..] {
            s += &format!("spend t={:.1} what={} food={:.0}", g.at_secs(sp.tick), sp.what.key(), sp.food);
            if let Some(b) = sp.building {
                s += &format!(" b={b}");
            }
            s += "\n";
        }
        self.spends = all.len();
        s
    }

    /// **The map, once a round** (2026-11-30, the log review): each
    /// crystal's place, radius, cells and charge at the landing, and the
    /// larder, so the 10 s `crystals` words and every `at=` can be put on
    /// the map without replaying the round (`LARDER_REPLAY` printed this;
    /// the log did not). Same units as every other `at=`.
    ///
    /// ```text
    /// map crystal=0 at=310,200 r=20.0 cells=1257 charge=81230
    /// map larder=120,96 size=1024x640 scale=2
    /// ```
    pub fn map<W: World>(&mut self, g: &Game<W>) -> String {
        if self.mapped {
            return String::new();
        }
        self.mapped = true;
        self.touched.clear();
        let cells = g.world.crystal_cells_each();
        let mut s = String::new();
        for (j, (at, charge)) in g.world.crystals().iter().enumerate() {
            s += &format!("map crystal={j} at={:.0},{:.0} r={:.1} cells={} charge={charge:.0}\n", at.0, at.1, g.world.crystal_r(j), cells.get(j).copied().unwrap_or(0));
        }
        let (w, h) = g.world.size();
        s += &format!("map larder={:.0},{:.0} size={w}x{h} scale={}\n", g.larder.0, g.larder.1, g.world.scale());
        s
    }

    /// **Losses since the last second** (2026-11-30, the log review): the
    /// soldiers that fell, by cause and place, and each building that went
    /// down. Before, the log had only the living count, so a thread could
    /// not tell a bite from a burn (the 11-24 planet 3 fire was found by a
    /// replay) or which wall fell. A soldier dies three ways
    /// (`Game::fell_bitten`, `fell_burned`, `fell_starfall`); `near=` is the
    /// nearest live mini-boss's kind and distance, if any.
    ///
    /// ```text
    /// fell t=123.0 bitten=2 burned=0 starfall=0 at=310,200;315,204 squads=0,0 near=hunter:12 by=front:18,raid:64,surge
    /// lost t=140.0 b=3 kind=wall at=300,190
    /// ```
    ///
    /// `by=` (2026-12-09, the slime-fight roadmap's phase 0: which attacks
    /// matter?) names the slime's attacks live when they fell, with the
    /// distance from the first of them to the attack's centre where it has
    /// one: `front` (the biting front lunging, `World::front_now`), `raid`
    /// (the nearest marching raid), `wave` or `hunted` (`Waves::live`),
    /// `fruit` (`Fruits::live`), `strikers` (their count), `cornered`
    /// (`Game::late`, the cornered lunge) and `surge` (a surge in the last
    /// 3 s); `none` when no attack was live. A bite cannot be traced to its
    /// walker, so this says what was there, not what bit.
    pub fn losses<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = String::new();
        let t = g.time();
        let fell = [g.fell_bitten, g.fell_burned, g.fell_starfall];
        if g.soldiers.len() < self.alive.len() || fell.iter().zip(&self.fell).any(|(a, b)| a < b) || g.surges < self.surge.0 {
            // A new round.
            self.alive.clear();
            self.up.clear();
            self.fell = [0; 3];
            self.surge = (0, f32::NEG_INFINITY);
        }
        if g.surges > self.surge.0 {
            self.surge = (g.surges, t);
        }
        let gone: Vec<usize> = (0..self.alive.len()).filter(|&k| self.alive[k] && !g.soldiers[k].alive).collect();
        if !gone.is_empty() {
            let at: Vec<String> = gone.iter().map(|&k| format!("{:.0},{:.0}", g.soldiers[k].x, g.soldiers[k].y)).collect();
            let sq: Vec<String> = gone.iter().map(|&k| g.soldiers[k].squad.to_string()).collect();
            let d = |i: usize| fell[i].saturating_sub(self.fell[i]);
            s += &format!("fell t={t:.1} bitten={} burned={} starfall={} at={} squads={}", d(0), d(1), d(2), at.join(";"), sq.join(","));
            let (x, y) = (g.soldiers[gone[0]].x, g.soldiers[gone[0]].y);
            if let Some(b) = g.bosses.live.iter().min_by(|a, b| (a.centre.0 - x).hypot(a.centre.1 - y).total_cmp(&(b.centre.0 - x).hypot(b.centre.1 - y))) {
                s += &format!(" near={}:{:.0}", b.kind.name(), (b.centre.0 - x).hypot(b.centre.1 - y));
            }
            s += &format!(" by={}", self.attacks_by(g, (x, y), t));
            s += "\n";
        }
        self.alive = g.soldiers.iter().map(|x| x.alive).collect();
        self.fell = fell;
        if g.buildings.len() < self.up.len() {
            self.up.clear();
        }
        for (k, b) in g.buildings.iter().enumerate() {
            if self.up.get(k) == Some(&true) && !b.alive {
                s += &format!("lost t={t:.1} b={k} kind={} at={:.0},{:.0}\n", b.kind.name(), b.at.0, b.at.1);
            }
        }
        self.up = g.buildings.iter().map(|b| b.alive).collect();
        s
    }

    /// **When the slime reaches each crystal** (2026-12-09, the slime-fight
    /// roadmap's phase 2: room to breathe at landing; the owner, 12-06:
    /// "every crystal in less than 20 seconds"): the first second each
    /// crystal has `TOUCH_CELLS` or more slime cells on it, once a round.
    /// Crystals it lands on read at the first second.
    ///
    /// ```text
    /// touch t=4.0 crystal=3 cells=27
    /// ```
    pub fn touches<W: World>(&mut self, g: &Game<W>) -> String {
        touch_lines(&mut self.touched, &g.world.crystal_covered_each(), g.time())
    }

    /// The slime's attacks live at game second `t`, with each one's
    /// distance from `at` where it has a centre (`losses`' `by=`).
    fn attacks_by<W: World>(&self, g: &Game<W>, at: (f32, f32), t: f32) -> String {
        let d = |p: (f32, f32)| (p.0 - at.0).hypot(p.1 - at.1);
        let mut by: Vec<String> = Vec::new();
        if let Some(f) = g.world.front_now().filter(|f| f.lunging > 0) {
            by.push(format!("front:{:.0}", d(f.at)));
        }
        if let Some(r) = g.raids.marching.iter().map(|m| d(m.centre)).min_by(f32::total_cmp) {
            by.push(format!("raid:{r:.0}"));
        }
        if let Some(w) = &g.waves.live {
            by.push(format!("{}:{:.0}", if w.hunted { "hunted" } else { "wave" }, d(w.centre)));
        }
        if let Some(f) = &g.fruits.live {
            by.push(format!("fruit:{:.0}", d(f.centre)));
        }
        if g.strikers.live > 0 {
            by.push(format!("strikers:{}", g.strikers.live));
        }
        if g.late {
            by.push("cornered".into());
        }
        if t - self.surge.1 <= 3.0 {
            by.push("surge".into());
        }
        if by.is_empty() {
            "none".into()
        } else {
            by.join(",")
        }
    }

    /// **Every 10 s, each squad and where the slime is** (2026-11-30, the
    /// log review): a squad's living soldiers, their centre, mean health
    /// and its first soldier's order; and the slime as a coarse map.
    ///
    /// The map is the mould grid the world already keeps
    /// (`World::mould_grid_held`: on the GPU, the one the frame's readout
    /// summed for the raids and the sound, never a read-back of its own,
    /// Engine 11-30), summed in squares of `unit` (the units of `at=`),
    /// one character a square, rows split by `/`: `.` none, else `1`-`9`
    /// then `a`-`z` for at least 2^(c-1) walkers (`1` one, `2` 2-3, `a`
    /// 512-1023). About 600 bytes a line on planet 1, 4 KB a minute with
    /// the squad lines. No line when the world kept no grid that second.
    ///
    /// ```text
    /// squad t=60 q=0 n=12 at=310,200 hp=64 order=move
    /// slime t=60 unit=32 w=32 h=20 total=24133 ......12a3..../....
    /// ```
    pub fn tens<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = String::new();
        let sec = g.time().round() as u64;
        if !sec.is_multiple_of(10) {
            return s;
        }
        let mut qs: Vec<u8> = g.soldiers.iter().filter(|x| x.alive).map(|x| x.squad).collect();
        qs.sort_unstable();
        qs.dedup();
        for q in qs {
            let men: Vec<&crate::mould::larder_world::Soldier> = g.soldiers.iter().filter(|x| x.alive && x.squad == q).collect();
            let n = men.len() as f32;
            let (x, y, hp) = men.iter().fold((0.0, 0.0, 0.0), |a, m| (a.0 + m.x / n, a.1 + m.y / n, a.2 + m.hp / n));
            let order = format!("{:?}", men[0].order);
            let order = order.split(['(', ' ', '{']).next().unwrap_or("").to_lowercase();
            s += &format!("squad t={sec} q={q} n={} at={x:.0},{y:.0} hp={hp:.0} order={order}\n", men.len());
        }
        let (w, h) = g.world.size();
        let sc = g.world.scale().max(1.0) as usize;
        // About 32 squares across, a whole number of the grid the raids
        // and the heart ask for (`sc` cells), so the GPU world can sum it
        // from the one it keeps.
        let bin = (w.div_ceil(32).div_ceil(sc) * sc).max(sc);
        if let Some(grid) = g.world.mould_grid_held(bin) {
            let (gw, gh) = (w.div_ceil(bin), h.div_ceil(bin));
            if grid.len() == gw * gh {
                let total: u64 = grid.iter().map(|&n| n as u64).sum();
                let rows: Vec<String> = grid.chunks(gw).map(|row| row.iter().map(|&n| grid_char(n)).collect()).collect();
                s += &format!("slime t={sec} unit={bin} w={gw} h={gh} total={total} {}\n", rows.join("/"));
            }
        }
        s
    }

    /// **Each second, each squad and the slime round it** (2026-12-01, the
    /// bot thread: the owner gives about a command a second and the 10 s
    /// `squad` lines could not tie a command to what he saw, so only 10 of
    /// his logs, ~4,300 commands, were any use for a bot that learns from
    /// his play). A squad's living soldiers, centre, mean health, first
    /// soldier's order and stance, the formation's facing; where it shoots
    /// (`aim=`, `none` when no soldier has a mark) and whether that was the
    /// player's held point (`aimby=manual`, `Squad::fire`) or the guns'
    /// own marks (`auto`, their mean); where it is sent (`dest=`, `none`)
    /// and its WASD steer (`steer=`, `moveby=manual` while it is held);
    /// and the slime
    /// round it as the commander sees it (`strat/think.rs` `grid`, the
    /// numbers its `LARDER_OBS` rows hold): 7 x 7 squares of half its gun
    /// range, row by row, each the walkers in the world's 4-cell squares
    /// whose centre is within half a square of its middle. `cell=` is that
    /// square's side in `at=` units. The grid is the one the world already
    /// holds (`mould_grid_held`, never a read-back); no `g=` when it kept
    /// none. About 150-250 bytes a squad a second.
    ///
    /// ```text
    /// near t=61 q=0 n=12 at=310,200 hp=64 order=move stance=defend face=0.71,-0.71 aim=330,180 aimby=auto dest=400,150 steer=0.00,0.00 moveby=auto cell=24 heat=0.00 jam=0 g=0,0,3,...
    /// ```
    pub fn near<W: World>(&mut self, g: &Game<W>) -> String {
        const GRID: usize = 7;
        let mut s = String::new();
        let sec = g.time().round() as u64;
        let sc = g.world.scale().max(1.0);
        let bin = (4.0 * sc).round().max(1.0) as usize;
        let (w, _) = g.world.size();
        let gw = w.div_ceil(bin);
        let grid = g.world.mould_grid_held(bin).filter(|v| gw > 0 && !v.is_empty());
        let mut qs: Vec<u8> = g.soldiers.iter().filter(|x| x.alive).map(|x| x.squad).collect();
        qs.sort_unstable();
        qs.dedup();
        for q in qs {
            let men: Vec<&crate::mould::larder_world::Soldier> = g.soldiers.iter().filter(|x| x.alive && x.squad == q).collect();
            let n = men.len() as f32;
            let (x, y, hp) = men.iter().fold((0.0, 0.0, 0.0), |a, m| (a.0 + m.x / n, a.1 + m.y / n, a.2 + m.hp / n));
            let order = format!("{:?}", men[0].order);
            let order = order.split(['(', ' ', '{']).next().unwrap_or("").to_lowercase();
            let stance = format!("{:?}", men[0].stance).to_lowercase();
            let sq = g.squads.get(q as usize);
            let face = sq.map_or((1.0, 0.0), |sq| sq.face);
            let cell = 0.5 * g.gun_range(q as usize) * sc;
            let pt = |p: Option<(f32, f32)>| p.map_or("none".to_string(), |p| format!("{:.0},{:.0}", p.0, p.1));
            // What the squad did, the same whichever way he plays (the bot
            // thread, 12-01: he switches between WASD with his own aim and
            // click-to-move with the guns' own aim): where it shoots (his
            // held point, else the mean of what its soldiers aim at), where
            // it is sent, and which of each was his.
            let manual_aim = sq.and_then(|sq| sq.fire);
            let aims: Vec<(f32, f32)> = men.iter().filter_map(|m| m.aim).collect();
            let auto_aim = (!aims.is_empty()).then(|| {
                let k = aims.len() as f32;
                aims.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / k, a.1 + p.1 / k))
            });
            let (aim, aimby) = match (manual_aim, auto_aim) {
                (Some(p), _) => (Some(p), "manual"),
                (None, Some(p)) => (Some(p), "auto"),
                _ => (None, "none"),
            };
            let steer = sq.map_or((0.0, 0.0), |sq| sq.steer);
            let moveby = if steer != (0.0, 0.0) { "manual" } else { "auto" };
            s += &format!(
                "near t={sec} q={q} n={} at={x:.0},{y:.0} hp={hp:.0} order={order} stance={stance} face={:.2},{:.2} aim={} aimby={aimby} dest={} steer={:.2},{:.2} moveby={moveby} cell={cell:.0}",
                men.len(),
                face.0,
                face.1,
                pt(aim),
                pt(sq.and_then(|sq| sq.dest)),
                steer.0,
                steer.1
            );
            // Aimed fire's heat and jam (`LeadRules`, 12-03), to tune them
            // from his games.
            if let Some(sq) = sq {
                s += &format!(" heat={:.2} jam={}", sq.heat, u8::from(sq.jam > 0.0));
            }
            if let Some(grid) = &grid {
                let half = (GRID as f32 - 1.0) / 2.0;
                let r = 0.5 * cell;
                let mut v = Vec::with_capacity(GRID * GRID);
                for gy in 0..GRID {
                    for gx in 0..GRID {
                        let at = (x + (gx as f32 - half) * cell, y + (gy as f32 - half) * cell);
                        v.push(near_sum(grid, gw, bin as f32, at, r).to_string());
                    }
                }
                s += &format!(" g={}", v.join(","));
            }
            s += "\n";
        }
        s
    }

    /// The second's line (with the commands and the slime's events before
    /// it), and the frame times start again.
    pub fn second<W: World>(&mut self, g: &Game<W>) -> String {
        let mut s = self.map(g);
        s += &self.commands(g);
        s += &self.spends(g);
        s += &self.events(g);
        s += &self.touches(g);
        // LAB (12-11, the slime's spread): every 10 s, the crystals with any
        // slime on them, with 20 cells or more, and with half their cells.
        let tt = g.time().round() as u32;
        if tt.is_multiple_of(10) && (g.time() - tt as f32).abs() < 0.5 {
            let cov = g.world.crystal_covered_each();
            let cells = g.world.crystal_cells_each();
            let n1 = cov.iter().filter(|&&c| c >= 1).count();
            let n20 = cov.iter().filter(|&&c| c >= 20).count();
            let nh = cov.iter().zip(&cells).filter(|(&c, &n)| n > 0 && 2 * c >= n).count();
            s += &format!("cover t={tt} n={} c1={n1} c20={n20} half={nh} mould={}\n", cov.len(), g.mould);
        }
        s += &self.losses(g);
        s += &self.tens(g);
        s += &self.near(g);
        let up = |k: fn(&Kind) -> bool| g.buildings.iter().filter(|b| b.up() && k(&b.kind)).count();
        let pumps = up(|k| *k == Kind::Pump);
        let turrets = up(|k| *k == Kind::Turret);
        let walls = up(|k| matches!(k, Kind::Wall { .. }));
        let other = g.buildings.iter().filter(|b| b.up()).count() - pumps - turrets - walls;
        let mut squads: Vec<u8> = g.soldiers.iter().filter(|x| x.alive).map(|x| x.squad).collect();
        squads.sort_unstable();
        squads.dedup();
        let full: f32 = g.world.crystals().iter().map(|c| c.1).sum::<f32>();
        // Every 10 s, each crystal's charge left and what the squad took
        // from it (2026-11-21: a review of the owner's planet 1 could not
        // tell which crystals still fed the slime from the total alone),
        // then its covered cells (smoothed, as the ceiling reads them) and
        // whether the slime holds it (`h`) and the squad guards it (`g`),
        // or `-` for neither (2026-11-30: a review of his planet 2 had to
        // replay his game, which drifts after about two minutes, to learn
        // which crystals the slime counted). `charge/taken/cover/hg`; a
        // reader that splits on `/` and takes the first two still works.
        let sec = g.time().round() as u64;
        if sec.is_multiple_of(10) {
            let (taken, _) = g.crystal_takes();
            let c = &g.ceiling;
            let reached = g.world.crystals_reached();
            let each: Vec<String> = g
                .world
                .crystals()
                .iter()
                .enumerate()
                .map(|(i, k)| {
                    let mut f = String::new();
                    if c.holding.get(i) == Some(&true) {
                        f.push('h');
                    }
                    if c.guarded.get(i) == Some(&true) {
                        f.push('g');
                    }
                    // Reached (`r`): the slime has laid tube on it, so it
                    // smells at `fed_scent` (2026-11-30).
                    if reached.get(i) == Some(&true) {
                        f.push('r');
                    }
                    if f.is_empty() {
                        f.push('-');
                    }
                    format!("{:.0}/{:.0}/{:.0}/{f}", k.1, taken.get(i).copied().unwrap_or(0.0), c.cover.get(i).copied().unwrap_or(0.0))
                })
                .collect();
            s += &format!("crystals t={sec} {}\n", each.join(" "));
        }
        let p50 = quantile(&mut self.frames, 0.5);
        let p95 = quantile(&mut self.frames, 0.95);
        self.frames.clear();
        s += &format!(
            "t={:.0} mould={} mass={} soldiers={} squads={} bank={:.0} income={:.0} pumped={:.0} shots={} killed={} pumps={pumps} turrets={turrets} walls={walls} other={other} charge={full:.0} took={:.3} stuck={} p50={p50:.1} p95={p95:.1} ceiling={} cap={} landed={} heart={} by_fire={} by_turret={} by_mortar={} by_hunter={} lost={}{}{}\n",
            g.time(),
            g.mould,
            g.world.mass(),
            g.alive(),
            squads.len(),
            g.bank,
            g.income(),
            g.pumped,
            g.shots,
            g.killed,
            g.take_share(),
            g.stuck_run,
            // The slime's ceiling now and its landing walkers (2026-11-29,
            // the regrowth review: the owner asked how much of a game the
            // slime spends near its most, which the walkers alone could
            // not tell), and its crystal heart, members/most, or - .
            g.ceiling.now,
            // The engine's birth cap under the ceiling (`Ceiling::cap`,
            // 2026-11-30, the slime behaviour plan: growth waiting on the
            // pace, not on food or room).
            g.ceiling.cap,
            g.ceiling.start,
            g.origin_hud().map_or("-".to_string(), |(m, most)| format!("{m}/{most}")),
            // Kills by source and buildings lost (2026-11-30, the log
            // review): `killed` alone could not say what did the work.
            g.fire_killed,
            g.turret_killed,
            g.mortar_killed,
            g.hunter_killed,
            g.lost_buildings,
            self.life_words(g),
            // The ledger's totals (2026-11-30): food in by kind and out by
            // kind, nonzero ones only, as `in_drain=` and `out_soldier=`.
            ledger_words(&g.ledger),
        );
        s
    }
}

impl Playlog {
    /// **The slime's births and deaths this second** (2026-11-30, the log
    /// review and the slime behaviour plan: whether its growth waits on
    /// food, room or the ceiling), as ` born= starved= withered=` this
    /// second and ` ready= specks=` now (`World::slime_life`), on worlds
    /// that count them (the GPU's); nothing on others. The first second
    /// gives the totals since the landing.
    fn life_words<W: World>(&mut self, g: &Game<W>) -> String {
        let Some(now) = g.world.slime_life() else { return String::new() };
        let was = self.life.filter(|w| w.born <= now.born && w.starved <= now.starved && w.withered <= now.withered).unwrap_or_default();
        self.life = Some(now);
        format!(" born={} starved={} withered={} ready={} specks={}", now.born - was.born, now.starved - was.starved, now.withered - was.withered, now.ready, now.specks)
    }
}

/// A coarse square's walkers as one character: `.` none, else the bit
/// length of the count as `1`-`9` then `a`-`z` (`slime` lines).
/// Walkers in the squares (side `bin`, `gw` across) whose centre is within
/// `r` of `p`, as `strat.rs` `Sense::mass_near_scan`, over only the rows
/// and columns that can reach.
fn near_sum(grid: &[u32], gw: usize, bin: f32, p: (f32, f32), r: f32) -> u32 {
    let rows = grid.len().div_ceil(gw);
    let span = |c: f32, n: usize| -> (usize, usize) {
        let a = ((c - r) / bin - 0.5).ceil().max(0.0);
        let z = ((c + r) / bin - 0.5).floor().min(n as f32 - 1.0);
        if !(a.is_finite() && z.is_finite()) || a > z { (1, 0) } else { (a as usize, z as usize) }
    };
    let ((x0, x1), (y0, y1)) = (span(p.0, gw), span(p.1, rows));
    let mut sum = 0u32;
    for gy in y0..=y1.min(rows.saturating_sub(1)) {
        for gx in x0..=x1 {
            let (cx, cy) = ((gx as f32 + 0.5) * bin, (gy as f32 + 0.5) * bin);
            if ((cx - p.0).powi(2) + (cy - p.1).powi(2)).sqrt() <= r {
                sum += grid.get(gy * gw + gx).copied().unwrap_or(0);
            }
        }
    }
    sum
}

fn grid_char(n: u32) -> char {
    match 32 - n.leading_zeros() {
        0 => '.',
        b @ 1..=9 => char::from(b'0' + b as u8),
        b => char::from(b'a' + (b - 10).min(25) as u8),
    }
}

/// The ledger's nonzero totals as ` in_KIND=F` and ` out_KIND=F` words.
fn ledger_words(l: &crate::mould::larder_world::Ledger) -> String {
    use crate::mould::larder_world::{Got, Paid};
    let mut s = String::new();
    for k in Got::ALL {
        if l.got_of(k).abs() >= 0.5 {
            s += &format!(" in_{}={:.0}", k.key(), l.got_of(k));
        }
    }
    for k in Paid::ALL {
        if l.paid_of(k).abs() >= 0.5 {
            s += &format!(" out_{}={:.0}", k.key(), l.paid_of(k));
        }
    }
    s
}

/// One second's numbers, read back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Second {
    pub t: f32,
    pub mould: u32,
    pub mass: u32,
    pub soldiers: u32,
    pub squads: u32,
    pub bank: f32,
    pub income: f32,
    pub shots: u32,
    pub killed: u32,
    pub pumps: u32,
    pub turrets: u32,
    pub walls: u32,
    pub other: u32,
    pub p50: f32,
    pub p95: f32,
}

/// A log read back: its header words, seconds and commands.
#[derive(Clone, Debug, Default)]
pub struct Read {
    pub head: Vec<(String, String)>,
    pub secs: Vec<Second>,
    /// (game second, the command's line)
    pub cmds: Vec<(f32, String)>,
    /// The player's marks: (number, game second, the camera's centre).
    pub notes: Vec<(u32, f32, (f32, f32))>,
    pub end: Option<String>,
}

fn words(line: &str) -> impl Iterator<Item = (&str, &str)> {
    line.split_whitespace().filter_map(|w| w.split_once('='))
}

/// Reads a log; lines it can't read are skipped (a log cut off by a crash
/// still reads).
pub fn read(text: &str) -> Read {
    let mut r = Read::default();
    for line in text.lines() {
        let (tag, rest) = line.split_once(' ').unwrap_or((line, ""));
        match tag {
            "log" => r.head = words(rest).map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            "cmd" => {
                let (t, c) = rest.split_once(' ').unwrap_or((rest, ""));
                if let Some(t) = t.strip_prefix("t=").and_then(|v| v.parse().ok()) {
                    r.cmds.push((t, c.to_string()));
                }
            }
            "note" => {
                let get = |k: &str| words(rest).find(|(n, _)| *n == k).and_then(|(_, v)| v.parse::<f32>().ok());
                if let (Some(n), Some(t)) = (get("n"), get("t")) {
                    r.notes.push((n as u32, t, (get("x").unwrap_or(0.0), get("y").unwrap_or(0.0))));
                }
            }
            "end" => r.end = Some(rest.to_string()),
            _ if tag.starts_with("t=") => {
                let mut s = Second::default();
                for (k, v) in words(line) {
                    let f = v.parse::<f32>().unwrap_or(0.0);
                    let u = f.max(0.0) as u32;
                    match k {
                        "t" => s.t = f,
                        "mould" => s.mould = u,
                        "mass" => s.mass = u,
                        "soldiers" => s.soldiers = u,
                        "squads" => s.squads = u,
                        "bank" => s.bank = f,
                        "income" => s.income = f,
                        "shots" => s.shots = u,
                        "killed" => s.killed = u,
                        "pumps" => s.pumps = u,
                        "turrets" => s.turrets = u,
                        "walls" => s.walls = u,
                        "other" => s.other = u,
                        "p50" => s.p50 = f,
                        "p95" => s.p95 = f,
                        _ => {}
                    }
                }
                r.secs.push(s);
            }
            _ => {}
        }
    }
    r
}

/// The reader's summary: what the review asked of the owner's play (time
/// to N soldiers, splits, pumps, shots per kill, buildings, frame times).
pub fn summary(r: &Read) -> String {
    let mut out = String::new();
    let head: Vec<String> = r.head.iter().map(|(k, v)| format!("{k} {v}")).collect();
    out += &format!("{}\n", head.join(", "));
    let Some(last) = r.secs.last() else {
        return out + "no seconds logged\n";
    };
    let clock = |t: f32| format!("{}:{:02}", t as u32 / 60, t as u32 % 60);
    out += &format!("played {} ({} seconds logged), {} commands{}\n", clock(last.t), r.secs.len(), r.cmds.len(), r.end.as_ref().map_or(String::new(), |e| format!(", {e}")));
    let to = |n: u32| r.secs.iter().find(|s| s.soldiers >= n).map_or("never".to_string(), |s| clock(s.t));
    out += &format!("soldiers: most {}; 10 at {}, 20 at {}, 30 at {}, 40 at {}\n", r.secs.iter().map(|s| s.soldiers).max().unwrap_or(0), to(10), to(20), to(30), to(40));
    let most = |f: fn(&Second) -> u32| r.secs.iter().map(f).max().unwrap_or(0);
    let first = |f: fn(&Second) -> u32| r.secs.iter().find(|s| f(s) > 0).map_or("never".to_string(), |s| clock(s.t));
    out += &format!("squads at once: most {} (first split {})\n", most(|s| s.squads), r.secs.iter().find(|s| s.squads > 1).map_or("never".to_string(), |s| clock(s.t)));
    out += &format!("pumps: most {} (first {}); turrets most {} (first {}); walls most {}; other buildings most {}\n", most(|s| s.pumps), first(|s| s.pumps), most(|s| s.turrets), first(|s| s.turrets), most(|s| s.walls), most(|s| s.other));
    out += &format!("shots {}, killed {} ({:.1} a shot)\n", last.shots, last.killed, last.killed as f32 / last.shots.max(1) as f32);
    let peak = r.secs.iter().max_by_key(|s| s.mass).cloned().unwrap_or_default();
    out += &format!("slime mass: peak {} at {}, last {}\n", peak.mass, clock(peak.t), last.mass);
    // A minute at a time: kills a second against the slime's change.
    out += "minute  kills/s  mass at end  income/s  soldiers\n";
    let mut prev = Second::default();
    for m in 0..=(last.t / 60.0).ceil() as u32 {
        let Some(s) = r.secs.iter().rfind(|s| s.t <= (m + 1) as f32 * 60.0) else { continue };
        if s.t <= prev.t {
            continue;
        }
        let dt = (s.t - prev.t).max(1.0);
        out += &format!("{:>6}  {:>7.1}  {:>11}  {:>8.1}  {:>8}\n", m + 1, (s.killed.saturating_sub(prev.killed)) as f32 / dt, s.mass, (s.income - prev.income) / dt, s.soldiers);
        prev = s.clone();
    }
    let mut p50: Vec<f32> = r.secs.iter().map(|s| s.p50).collect();
    let mut p95: Vec<f32> = r.secs.iter().map(|s| s.p95).collect();
    out += &format!("frame ms: median of the seconds' p50 {:.1}, of their p95 {:.1}, worst p95 {:.1}\n", quantile(&mut p50, 0.5), quantile(&mut p95.clone(), 0.5), quantile(&mut p95, 1.0));
    let mut kinds: Vec<(String, u32)> = Vec::new();
    for (_, c) in &r.cmds {
        let k = c.split_whitespace().next().unwrap_or("").to_string();
        match kinds.iter_mut().find(|(n, _)| *n == k) {
            Some(e) => e.1 += 1,
            None => kinds.push((k, 1)),
        }
    }
    kinds.sort_by_key(|a| std::cmp::Reverse(a.1));
    out += &format!("commands: {}\n", kinds.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    // The player's marks, each with the second's numbers beside it.
    for (n, t, at) in &r.notes {
        let near = r.secs.iter().rfind(|s| s.t <= *t).or(r.secs.first());
        let then = near.map_or(String::new(), |s| format!(": {} soldiers, slime mass {}, {} killed", s.soldiers, s.mass, s.killed));
        out += &format!("note {n} at {} looking at {:.0},{:.0}{then}\n", clock(*t), at.0, at.1);
    }
    out
}

/// Slime cells on a crystal that count as the slime having reached it
/// (`Playlog::touches`): a few walkers' worth, not one passing speck.
pub const TOUCH_CELLS: usize = 20;

/// The `touch` lines for crystals first at `TOUCH_CELLS` or more covered
/// cells (`cov`, crystal by crystal; empty where the world does not count
/// them), marking them in `touched`.
fn touch_lines(touched: &mut Vec<bool>, cov: &[usize], t: f32) -> String {
    if touched.len() != cov.len() {
        touched.resize(cov.len(), false);
    }
    let mut s = String::new();
    for (j, &c) in cov.iter().enumerate() {
        if !touched[j] && c >= TOUCH_CELLS {
            touched[j] = true;
            s += &format!("touch t={t:.1} crystal={j} cells={c}\n");
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::larder_world::{race_world, Cmd, Order, Rules};

    #[test]
    fn a_crystal_is_touched_once_when_slime_first_covers_enough_of_it() {
        let mut touched = Vec::new();
        assert_eq!(touch_lines(&mut touched, &[30, 0, 19], 1.0), "touch t=1.0 crystal=0 cells=30\n");
        assert_eq!(touch_lines(&mut touched, &[40, 5, 20], 2.0), "touch t=2.0 crystal=2 cells=20\n");
        assert_eq!(touch_lines(&mut touched, &[0, 25, 0], 3.0), "touch t=3.0 crystal=1 cells=25\n");
        assert_eq!(touch_lines(&mut touched, &[50, 50, 50], 4.0), "");
        assert_eq!(touch_lines(&mut Vec::new(), &[], 1.0), "");
    }

    #[test]
    fn a_log_is_named_by_when_it_began() {
        assert_eq!(stamp(0), "1970-01-01T00:00:00Z");
        // 2026-11-17 21:03:11 UTC, and a leap day.
        assert_eq!(stamp(1_794_949_391), "2026-11-17T21:03:11Z");
        assert_eq!(stamp(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(stamp(1_709_251_200), "2024-03-01T00:00:00Z");
        assert_eq!(file_name("2026-11-17T21:03:11Z", "planet:1:7", 7), "2026-11-17T21-03-11Z-planet-1-7-7.txt");
        assert_eq!(file_name("2026-11-17T21:03:11Z", "../a b", 1), "2026-11-17T21-03-11Z----a-b-1.txt");
    }

    #[test]
    fn a_log_reads_back_what_it_wrote() {
        let mut g = Game::new(race_world(1, 1, 1_000), Rules::default(), 1);
        let mut log = Playlog::default();
        let mut text = Playlog::head("planet:1:7", 7, &[("mode", "squads".into())]);
        let tps = g.rules.tps;
        for sec in 0..3 {
            if sec == 1 {
                let s = g.soldiers[0];
                g.apply(Cmd::Order(0, Order::Move(s.x + 20.0, s.y)));
                g.apply(Cmd::Buy);
            }
            for _ in 0..tps {
                g.step();
                log.frame(4.0);
            }
            log.frame(9.0);
            text += &log.second(&g);
        }
        text += &Playlog::note(1, 2.4, (310.0, 200.0), 6.0);
        text += "end t=3 verdict=test\n";
        let r = read(&text);
        assert_eq!(r.head[0], ("map".to_string(), "planet:1:7".to_string()));
        assert_eq!(r.secs.len(), 3);
        assert_eq!(r.secs[2].t, 3.0);
        assert_eq!(r.secs[2].soldiers as usize, g.alive());
        assert_eq!(r.secs[2].mass as usize, g.world.mass());
        assert_eq!(r.secs[0].p50, 4.0);
        assert_eq!(r.cmds.len(), g.log.len());
        assert!(r.cmds[0].1.starts_with("order 0"), "{:?}", r.cmds);
        assert_eq!(r.notes, vec![(1, 2.4, (310.0, 200.0))]);
        let s = summary(&r);
        assert!(s.contains("played 0:03") && s.contains("commands: "), "{s}");
        assert!(s.contains("note 1 at 0:02 looking at 310,200: "), "{s}");
        // A cut-off line is skipped, not an error.
        let cut = read(&format!("{text}t=4 mould=1"));
        assert_eq!(cut.secs.len(), 4);
    }

    /// The 10 s crystals line (2026-11-30): each crystal's charge, the
    /// squad's take, its smoothed cover and whether the slime holds it and
    /// the squad guards it, as the ceiling read them that second.
    #[test]
    fn a_log_writes_each_crystal_held_and_guarded() {
        let mut g = Game::new(race_world(1, 1, 1_000), Rules::default(), 1);
        for _ in 0..10 * g.rules.tps {
            g.step();
        }
        // The race world counts no cover, so set what the ceiling read.
        let n = g.world.crystals().len();
        assert!(n >= 2, "the race world has crystals");
        g.ceiling.cover = (0..n).map(|j| j as f64 + 0.4).collect();
        g.ceiling.holding = (0..n).map(|j| j == 0).collect();
        g.ceiling.guarded = (0..n).map(|j| j == 1).collect();
        let text = Playlog::default().second(&g);
        let line = text.lines().find(|l| l.starts_with("crystals t=10 ")).expect("a crystals line at 10 s");
        let each: Vec<&str> = line.split_whitespace().skip(2).collect();
        assert_eq!(each.len(), n, "{line}");
        for (j, w) in each.iter().enumerate() {
            let parts: Vec<&str> = w.split('/').collect();
            assert_eq!(parts.len(), 4, "charge/taken/cover/flags: {w}");
            assert_eq!(parts[2], j.to_string(), "{w}");
            assert_eq!(parts[3], ["h", "g"].get(j).copied().unwrap_or("-"), "{w}");
        }
        assert_eq!(read(&text).secs.len(), 1, "the second reads back as before");
    }

    /// The `near` grid's sum (12-01): the squares whose centre is within
    /// `r`, as the commander's `Sense::mass_near_scan`.
    #[test]
    fn the_near_grid_sums_the_squares_within_reach() {
        // 4 x 3 squares of side 4, numbered so a sum names its squares.
        let grid: Vec<u32> = (0..12).map(|i| 1 << i).collect();
        // At square (1, 1)'s centre with r 2: only that square.
        assert_eq!(near_sum(&grid, 4, 4.0, (6.0, 6.0), 2.0), 1 << 5);
        // r 4: it and its four neighbours, not the corners.
        assert_eq!(near_sum(&grid, 4, 4.0, (6.0, 6.0), 4.0), (1 << 5) | (1 << 1) | (1 << 4) | (1 << 6) | (1 << 9));
        // Off the grid: nothing, and no panic.
        assert_eq!(near_sum(&grid, 4, 4.0, (-50.0, 6.0), 4.0), 0);
        assert_eq!(near_sum(&grid, 4, 4.0, (6.0, 500.0), 4.0), 0);
    }

    /// The map once, losses as they happen, squads and the slime's coarse
    /// map every 10 s (2026-11-30, the log review).
    #[test]
    fn a_log_writes_the_map_losses_squads_and_slime() {
        let mut g = Game::new(race_world(1, 1, 1_000), Rules::default(), 1);
        let mut log = Playlog::default();
        let mut text = String::new();
        for sec in 1..=10 {
            for _ in 0..g.rules.tps {
                g.step();
            }
            if sec == 5 {
                g.soldiers[0].alive = false;
                g.fell_burned += 1;
            }
            if sec == 7 {
                g.cores.raids_beaten += 1;
            }
            text += &log.second(&g);
        }
        eprintln!("{text}");
        let beaten: Vec<&str> = text.lines().filter(|l| l.starts_with("beaten ")).collect();
        assert_eq!(beaten, ["beaten t=7.0 n=1"], "a beaten raid or wave once, when it is beaten");
        let n = g.world.crystals().len();
        assert_eq!(text.matches("map crystal=").count(), n, "each crystal once");
        assert_eq!(text.matches("map larder=").count(), 1);
        let fell: Vec<&str> = text.lines().filter(|l| l.starts_with("fell ")).collect();
        assert_eq!(fell.len(), 1, "{fell:?}");
        assert!(fell[0].starts_with("fell t=5.0 bitten=0 burned=1 starfall=0 at=") && fell[0].contains(" squads=0"), "{}", fell[0]);
        assert!(fell[0].contains(" by="), "the attacks live when they fell: {}", fell[0]);
        assert!(text.lines().any(|l| l.starts_with("squad t=10 q=0 n=") && l.contains(" order=")), "a squad line at 10 s");
        // Each second a `near` line a squad, with its 7 x 7 slime grid.
        let near: Vec<&str> = text.lines().filter(|l| l.starts_with("near ")).collect();
        assert_eq!(near.iter().filter(|l| l.contains(" q=0 ")).count(), 10, "one a second: {near:?}");
        let g7 = near[9].split(" g=").nth(1).expect("the CPU world sums its grid");
        assert_eq!(g7.split(',').count(), 49, "{}", near[9]);
        for w in [" stance=", " face=", " aim=", " aimby=", " dest=", " steer=", " moveby=", " cell=", " heat=", " jam="] {
            assert!(near[9].contains(w), "{w} in {}", near[9]);
        }
        let slime = text.lines().find(|l| l.starts_with("slime t=10 ")).expect("the CPU world sums its grid");
        let (w, h) = (slime.split(" w=").nth(1).unwrap().split(' ').next().unwrap(), slime.split(" h=").nth(1).unwrap().split(' ').next().unwrap());
        let map = slime.rsplit(' ').next().unwrap();
        assert_eq!(map.split('/').count(), h.parse::<usize>().unwrap(), "{slime}");
        assert!(map.split('/').all(|r| r.len() == w.parse::<usize>().unwrap()), "{slime}");
        assert!(map.chars().any(|c| c != '.' && c != '/'), "the slime shows: {slime}");
        assert!(text.contains(" by_fire=") && text.contains(" lost=0"), "kills by source");
        assert_eq!(read(&text).secs.len(), 10, "the seconds read back as before");
        assert_eq!((grid_char(0), grid_char(1), grid_char(3), grid_char(512), grid_char(u32::MAX)), ('.', '1', '2', 'a', 'w'));
    }

    /// The slime's events (`Playlog::events`, 2026-11-20): a mini-boss's
    /// forming, its state every 5 game seconds and its end are lines of
    /// their own, which the reader skips.
    #[test]
    fn a_log_writes_a_mini_boss_as_it_forms_and_ends() {
        use crate::mould::larder_world::{BossCause, BossRules};
        let mut g = Game::new(race_world(1, 1, 1_000), Rules::default(), 1);
        g.rules.boss = BossRules { least: 1, gather: 1.0, life: 6.0, quorum: 0.0, kind: 1.0, ..BossRules::default() };
        g.step();
        let living: Vec<usize> = (0..g.world.walkers.len()).filter(|&k| g.world.lives(k)).collect();
        let (x, y) = living.iter().fold((0.0, 0.0), |a, &k| (a.0 + g.world.walkers[k].0, a.1 + g.world.walkers[k].1));
        assert!(g.form_boss((x / living.len() as f32, y / living.len() as f32), 6.0, BossCause::Staged));
        let mut log = Playlog::default();
        let mut text = String::new();
        for _ in 0..12 {
            for _ in 0..g.rules.tps {
                g.step();
            }
            text += &log.second(&g);
        }
        eprintln!("{text}");
        assert_eq!(text.matches(" formed kind=hunter cause=Staged").count(), 1, "formed once");
        assert!(text.contains(" kind=hunter phase=hunt members="), "its state");
        assert_eq!(text.matches(" ended=Spent kind=hunter").count(), 1, "ended once");
        assert_eq!(read(&text).secs.len(), 12, "the seconds read back as before");
    }
}
