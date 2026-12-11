//! **Save and branch** (2026-11-30, the bot review's step 4,
//! `research/bot-review-2026-11-30/method.md`): whole-game paired runs
//! cannot judge one bot change (a pair of games diverges as if
//! independent, so a 5-point win-rate gain needs about 1,200 pairs), so a
//! piece of the bot is judged at the decision level instead: save a
//! league game mid-planet, play several alternatives from that moment for
//! a minute or two, several times each, and compare what each did in that
//! time.
//!
//! - `save_at=T1/T2/...` on a `league=` job writes the whole game at those
//!   game seconds (since the landing) to `saves=DIR` (default `saves`), as
//!   `league-STEP-SEED-PIP-TTTs.sav`: the game and every GPU buffer
//!   (`Game::save`, as the window's planet save), the window's mission
//!   tracker, the run as its save text, the plan, and the strategy bot's
//!   memory (`strat/branch.rs`, with why it is saved and not rebuilt).
//! - `branch=FILE alts=A;B;C reps=K horizon=H` plays each alternative K
//!   times for H game seconds from the save and prints a `branch` line a
//!   run, then a `branch-sum` line an alternative with each number's mean
//!   and spread. An alternative is plan dials (`key=value` joined by `,`)
//!   added to the saved plan, plus `force=POSTURE[:SECS]` to hold one
//!   commander posture (`think::Posture`) for SECS (the horizon if not
//!   given), plus `move=DX:DY[:SECS]` to send the main squad to the obs
//!   grid's cell DX, DY (half a range a cell, -3 to 3) and keep it there
//!   for SECS (10 if not given; `strat::branch::move_turn`); `-` plays the
//!   saved plan as it was.
//!
//! On software Vulkan (lavapipe) a branch is an exact replay: three
//! repeats of an alternative, in one process or in two, matched to the
//! walker at +30, +60 and +120 s (11-30, step 5 seed 3 at 90 s), so
//! repeats there say nothing and `reps=1` will do. On the GTX 1070 the
//! GPU sums in a different order from run to run, so a branch there is a
//! sample: K repeats an alternative, with the spread beside each mean.
//!
//! A branch with the saved plan is not the saved game's own continuation:
//! the two part within 10 s (slime 34,316 against 34,489 at 100 s). The
//! game does not save the hunt's trail of the squad (`Game::hunt`,
//! rebuilt within seconds), and the window's state round the game (its
//! notes and hit-stop) starts afresh. Compare branches with branches.
//!
//! - `rewind=SECS` on a `league=` job (12-01, the owner's "anytime the bot
//!   loses or like a large portion of their squad is killed, you could
//!   always run that back a minute and see if alternatives would have
//!   resulted in the squad surviving") keeps a save of the game every
//!   `REWIND_EVERY` game seconds in memory, the last SECS and one more.
//!   When the squad falls to `DISASTER` of the most it held in the last
//!   SECS (at least `DISASTER_MIN` soldiers then), or is wiped, the save
//!   from SECS before is written as `league-STEP-SEED-PIP-TTTs-rewind.sav`
//!   (TTT its own second) with a `league-rewind` line; at most one a SECS.
//!   `research/drills/rewind.sh` branches the alternatives from each. The
//!   score is the planet, not survival alone (his worry: it could teach
//!   running away): slime killed and the slime's size beside soldiers lost.
//!
//! - `ahead=SECS[:EVERY[:ALTS[:UNTIL]]]` on a `league=` job (12-03, the bot
//!   thread): the look-ahead bot, to tell a limit of the bot from a limit
//!   of the planet (the RTS research's "oracle" hand,
//!   https://claude.ai/artifact/5R1fTjgBy97opPzE8w5y5r). Every EVEN game
//!   seconds (SECS if not given) from `AHEAD_FIRST` on, the game is saved
//!   in memory and each alternative played SECS from it, as `branch=`
//!   plays one (`run_once`); then the save is read back and the game goes
//!   on with the best alternative's posture held EVERY seconds. The
//!   alternatives (ALTS, joined by `/`; `AHEAD_ALTS` if not given) are
//!   commander postures (`think::Posture`'s keys) and `-`, the plan's own
//!   choice, so the look-ahead can always keep the plan. Best is `value`
//!   at the branch's end (the squad's strength over the slime's), a won
//!   branch over every other and a lost one under. The game played on is
//!   a fresh run of the chosen posture from the save, never a branch's own
//!   end, so on the 1070 (where a branch is a sample) the look-ahead does
//!   not keep the luckiest of its draws. Each choice prints a
//!   `league-ahead` line; the league line gets `ahead=` with each
//!   alternative's picks. A game costs about 1 + alternatives x SECS /
//!   EVERY times its own wall time (on the 1070, hard2: 1.4 to 2.7 wall
//!   seconds a game second, against 0.13 for the plan alone).
//!   UNTIL (12-11, the bot thread) stops choosing at that game second and
//!   leaves the rest of the game to the plan (an empty ALTS keeps
//!   `AHEAD_ALTS`: `ahead=30:30::600`). On hard2's Hard games its biggest
//!   gains were early (0-4 min: harvest beat the plan's pick in 45 of 57
//!   choices, and 5:3's fallback at 220 s, +0.75, came 3 s before the
//!   plan's squad died there), and the plan's Hard losses mostly come in
//!   the first 10 minutes, so a look-ahead over the opening alone may keep
//!   most of the gain at a fraction of the cost.
//!
//! The save is refused by another build (`Game::from_save` checks the
//! commit), so a branch runs on the binary that saved it. Other command
//! line keys (`size=` and the like) must be given again as they were.

use super::*;
use std::cell::RefCell;
use slime_mould::mould::campaign::Tracker;
use slime_mould::mould::larder_world::RaidAim;

/// A league save's first field.
const HEAD: &str = "plasmodia league save 1";

/// One saved moment of a league game.
#[derive(serde::Serialize, serde::Deserialize)]
struct Moment {
    head: String,
    /// The run, as its save file's text (`Run::save_text`).
    run: String,
    /// The plan this planet played (`stage`).
    spec: String,
    /// Game seconds since the landing.
    at: f32,
    /// `Game::save`'s bytes, and the tag it was saved under.
    tag: String,
    game: Vec<u8>,
    /// The window's mission tracker and its clock (`App::follow_mission`).
    mission: Option<Tracker>,
    mission_sec: u64,
    /// The driver's last turn (`Driver::last_sec`), so the branch does not
    /// play the saved second's turn twice.
    last_sec: u64,
    /// The strategy bot's memory (`strat::branch::save_memory`).
    mem: Vec<u8>,
    /// The run's route as the league set it (`league::planet`), node and
    /// heat a step. `Run::from_save` keeps a route only as far as each leg
    /// is reachable from the last, as a player's always is; the league
    /// lands a pip's planet "reachable or not", so on 11-30 a Safe save on
    /// step 5 or 6 of seed 3 read back as the step's Fair planet (another
    /// slime size: "buffer walkers is 2479760 bytes, the save has
    /// 1504352"), and step 5 Hard of seed 1 as Fair too.
    route: Vec<(u8, bool)>,
}

thread_local! {
    /// `save_at=`'s seconds and `saves=`'s folder.
    static WANTED: RefCell<(Vec<f32>, String)> = RefCell::new((Vec::new(), "saves".to_string()));
}

/// `save_at=T1/T2/...` (game seconds since the landing).
pub(in super::super) fn set_at(v: &str) -> Result<(), String> {
    let at = v.split('/').filter(|s| !s.is_empty()).map(|s| s.parse::<f32>().map_err(|e| format!("save_at={v}: {e}"))).collect::<Result<Vec<_>, _>>()?;
    WANTED.with_borrow_mut(|w| w.0 = at);
    Ok(())
}

/// `saves=DIR`.
pub(in super::super) fn set_dir(v: &str) {
    WANTED.with_borrow_mut(|w| w.1 = v.to_string());
}

/// The seconds to save at, latest first (`play` pops from the end).
pub(super) fn wanted() -> Vec<f32> {
    let mut v = WANTED.with_borrow(|w| w.0.clone());
    v.sort_by(|a, b| b.total_cmp(a));
    v
}

/// The save's tag (`Game::save`): the planet, so a save is not read onto
/// another.
fn tag_of(r: &Run) -> String {
    format!("league run {} step {} planet {}", r.seed, r.depth, r.level().seed)
}

/// Writes the game `app` plays now (run `r`, plan `spec`) to `saves=`.
pub(super) fn write(app: &mut App, r: &Run, spec: &str, last_sec: u64) -> Result<(), String> {
    let (at, bytes, ms) = moment(app, r, spec, last_sec)?;
    let path = path_of(r, at, "")?;
    std::fs::write(&path, &bytes).map_err(|e| format!("{path}: {e}"))?;
    println!("league-save path={path} at={at:.1} bytes={} save_ms={ms:.0}", bytes.len());
    Ok(())
}

/// The save's path in `saves=` (made if missing), `suffix` after the second.
fn path_of(r: &Run, at: f32, suffix: &str) -> Result<String, String> {
    let dir = WANTED.with_borrow(|w| w.1.clone());
    std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
    Ok(format!("{dir}/league-{}-{}-{}-{:03}s{suffix}.sav", r.depth, r.seed, r.pip().name().to_lowercase(), at.round() as u32))
}

/// Seconds between the rewind's saves in memory.
pub(super) const REWIND_EVERY: f32 = 15.0;
/// The game second of the rewind's first save. The plan's memory starts
/// fresh on every turn under a second (`strat::turn`), so a branch from an
/// earlier save lost its alternative's dials and forced posture on its
/// first turn (12-01: 7-1-hard's 0 s rewind save refused `force=fallback`,
/// its memory still the default plan with no commander).
const REWIND_FIRST: f32 = 2.0;
/// A disaster: the squad at or under this share of the most it held in
/// the last `rewind=` seconds.
const DISASTER: f32 = 0.6;
/// The fewest soldiers a squad held for its fall to count.
const DISASTER_MIN: usize = 5;

/// The rolling saves of `rewind=SECS` (`play`): saved moments, the squad
/// each second, and the last disaster written.
#[derive(Default)]
pub(super) struct Rewind {
    pub secs: f32,
    kept: Vec<(f32, Vec<u8>)>,
    alive: Vec<(f32, usize)>,
    last: f32,
}

thread_local! {
    /// `rewind=`'s seconds (0: off).
    static REWIND: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// `rewind=SECS`.
pub(in super::super) fn set_rewind(v: &str) -> Result<(), String> {
    let s: f32 = v.parse().map_err(|e| format!("rewind={v}: {e}"))?;
    REWIND.set(s.max(0.0));
    Ok(())
}

impl Rewind {
    pub(super) fn new() -> Rewind {
        Rewind { secs: REWIND.get(), last: f32::NEG_INFINITY, ..Default::default() }
    }

    /// Each frame before the moves: keep a save every `REWIND_EVERY`, read
    /// the squad, and on a disaster write the save from `secs` before.
    pub(super) fn frame(&mut self, app: &mut App, r: &Run, spec: &str, last_sec: u64) -> Result<(), String> {
        if self.secs <= 0.0 {
            return Ok(());
        }
        let g = app.game.as_ref().ok_or("rewind: no game")?;
        let (now, alive) = (g.time(), g.alive());
        if self.alive.last().is_none_or(|a| now - a.0 >= 1.0) {
            self.alive.push((now, alive));
            self.alive.retain(|a| now - a.0 <= self.secs);
        }
        if now >= REWIND_FIRST && self.kept.last().is_none_or(|k| now - k.0 >= REWIND_EVERY) {
            let (at, bytes, _) = moment(app, r, spec, last_sec)?;
            self.kept.push((at, bytes));
            let keep = self.secs + REWIND_EVERY;
            self.kept.retain(|k| now - k.0 <= keep);
        }
        let most = self.alive.iter().map(|a| a.1).max().unwrap_or(0);
        let fell = most >= DISASTER_MIN && (alive == 0 || (alive as f32) <= DISASTER * most as f32);
        if fell && now - self.last >= self.secs {
            // The save nearest `secs` before, else the oldest kept.
            let back = now - self.secs;
            if let Some((at, bytes)) = self.kept.iter().rfind(|k| k.0 <= back + 0.5 * REWIND_EVERY).or(self.kept.first()) {
                let path = path_of(r, *at, "-rewind")?;
                std::fs::write(&path, bytes).map_err(|e| format!("{path}: {e}"))?;
                println!("league-rewind path={path} at={at:.1} fell_at={now:.1} alive={alive} most={most}");
                self.last = now;
            }
        }
        Ok(())
    }
}

/// The game `app` plays now as a league save's bytes: its second, the
/// bytes, and the ms they took.
fn moment(app: &mut App, r: &Run, spec: &str, last_sec: u64) -> Result<(f32, Vec<u8>, f64), String> {
    let t0 = std::time::Instant::now();
    let m = moment_of(app, r, spec, last_sec)?;
    let bytes = bincode::serialize(&m).map_err(|e| format!("save: {e}"))?;
    Ok((m.at, bytes, t0.elapsed().as_secs_f64() * 1e3))
}

/// The game `app` plays now as a league save.
fn moment_of(app: &mut App, r: &Run, spec: &str, last_sec: u64) -> Result<Moment, String> {
    if spec.starts_with("util:") {
        return Err("save_at=: the utility bot's memory is not saved; use a strategy plan".into());
    }
    let tag = tag_of(r);
    let g = app.game.as_mut().ok_or("save: no game")?;
    let at = g.time();
    let game = g.save(&tag)?;
    Ok(Moment {
        head: HEAD.into(),
        run: r.save_text(),
        spec: spec.into(),
        at,
        tag,
        game,
        mission: app.mission.clone(),
        mission_sec: app.mission_sec,
        last_sec,
        mem: strat::branch::save_memory()?,
        route: r.route.iter().map(|l| (l.k, l.heat)).collect(),
    })
}

/// The saved run, on the route the league gave it (`Moment::route`).
fn run_of(m: &Moment) -> Result<Run, String> {
    let mut r = Run::from_save(&m.run)?;
    r.route = m.route.iter().map(|&(k, heat)| run::Leg { k, heat }).collect();
    if r.level().seed.to_string() != m.tag.rsplit(' ').next().unwrap_or_default() {
        return Err(format!("branch: the run read back lands planet {}, the save is of {:?}", r.level().seed, m.tag));
    }
    Ok(r)
}

/// One alternative: its name as given, its plan dials and its forced
/// posture with the seconds it is held.
struct Alt {
    name: String,
    dials: Vec<(String, String)>,
    force: Option<(String, f32)>,
    /// `move=DX:DY[:SECS]`: the cell and seconds of a forced move
    /// (`strat::branch::force_move`).
    mv: Option<(i32, i32, f32)>,
}

/// A forced move's seconds when `move=` names none: level 3's choices
/// are judged over 3-20 s.
const MOVE_SECS: f32 = 10.0;

fn parse_alts(v: &str, horizon: f32) -> Result<Vec<Alt>, String> {
    let mut out = Vec::new();
    for a in v.split(';').map(str::trim).filter(|a| !a.is_empty()) {
        let mut alt = Alt { name: a.to_string(), dials: Vec::new(), force: None, mv: None };
        for w in a.split(',').map(str::trim).filter(|w| !w.is_empty() && *w != "-") {
            let (k, x) = w.split_once('=').ok_or_else(|| format!("alts: {w} is not key=value (a preset would replace the whole plan)"))?;
            if k == "force" {
                let (p, s) = x.split_once(':').map_or((x, None), |(p, s)| (p, Some(s)));
                let secs = s.map_or(Ok(horizon), |s| s.parse::<f32>().map_err(|e| format!("alts: {w}: {e}")))?;
                alt.force = Some((p.to_string(), secs));
            } else if k == "move" {
                let bad = || format!("alts: {w}: move=DX:DY[:SECS], DX and DY whole cells from -{r} to {r}", r = strat::branch::MOVE_REACH);
                let mut it = x.split(':');
                let cell = |s: Option<&str>| s.and_then(|s| s.parse::<i32>().ok()).filter(|c| c.abs() <= strat::branch::MOVE_REACH);
                let (dx, dy) = (cell(it.next()).ok_or_else(bad)?, cell(it.next()).ok_or_else(bad)?);
                let secs = it.next().map_or(Ok(MOVE_SECS.min(horizon)), |s| s.parse::<f32>().map_err(|_| bad()))?;
                alt.mv = Some((dx, dy, secs));
            } else {
                // Checked here, so a bad dial fails before a GPU world is built.
                Plan::parse(w)?;
                alt.dials.push((k.to_string(), x.to_string()));
            }
        }
        out.push(alt);
    }
    if out.is_empty() {
        out.push(Alt { name: "-".into(), dials: Vec::new(), force: None, mv: None });
    }
    Ok(out)
}

/// The look-ahead's first choice, in game seconds since the landing: the
/// commander's memory must have its first think behind it (`REWIND_FIRST`)
/// and the squad its first orders.
const AHEAD_FIRST: f32 = 10.0;
/// The look-ahead's alternatives when `ahead=` names none: the plan's own
/// choice and the five postures a planet is played in (mop-up only
/// sweeps a slime nearly gone, and the plan picks it then).
const AHEAD_ALTS: [&str; 6] = ["-", "expand", "fortify", "harvest", "attack", "fallback"];
/// Seconds of steady income (`value`) counted as food in hand.
const AHEAD_INCOME_SECS: f32 = 60.0;

/// `ahead=`'s seconds a branch, seconds between choices, alternatives and
/// the game second it stops choosing.
pub(in super::super) type AheadKey = (f32, f32, Vec<String>, Option<f32>);

thread_local! {
    /// `ahead=`'s setting (None: off).
    static AHEAD: RefCell<Option<AheadKey>> = const { RefCell::new(None) };
}

/// `ahead=SECS[:EVERY[:ALTS[:UNTIL]]]` (see the module's docs).
pub(in super::super) fn set_ahead(v: &str) -> Result<(), String> {
    AHEAD.set(Some(parse_ahead(v)?));
    Ok(())
}

/// `ahead=`'s setting read, as the command line's key and the plan's
/// dial (`Plan::ahead`) give it.
pub(in super::super) fn parse_ahead(v: &str) -> Result<AheadKey, String> {
    let bad = || format!("ahead={v}: SECS[:EVERY[:ALT/ALT/...[:UNTIL]]], SECS, EVERY and UNTIL game seconds over 0, each ALT - or a posture (none: all)");
    let mut w = v.split(':');
    let secs: f32 = w.next().and_then(|s| s.parse().ok()).filter(|&s: &f32| s > 0.0).ok_or_else(bad)?;
    let every: f32 = match w.next() {
        Some(s) => s.parse().ok().filter(|&e: &f32| e > 0.0).ok_or_else(bad)?,
        None => secs,
    };
    let alts: Vec<String> = match w.next().filter(|s| !s.trim().is_empty()) {
        Some(s) => s.split('/').map(str::trim).filter(|a| !a.is_empty()).map(String::from).collect(),
        None => AHEAD_ALTS.iter().map(|a| a.to_string()).collect(),
    };
    if alts.len() < 2 || alts.iter().any(|a| a != "-" && !strat::branch::is_posture(a)) {
        return Err(bad());
    }
    let until: Option<f32> = match w.next() {
        Some(s) => Some(s.parse().ok().filter(|&u: &f32| u > 0.0).ok_or_else(bad)?),
        None => None,
    };
    if w.next().is_some() {
        return Err(bad());
    }
    Ok((secs, every, alts, until))
}

/// A game's worth to the look-ahead: the log of the squad's strength over
/// the slime's. The squad's is its soldiers (alive and in training) and
/// its food as soldiers at today's price: the bank and `AHEAD_INCOME_SECS`
/// of steady income (pumps, guards, the kill box; a hand drain stops with
/// the posture that made it). A log ratio, so cutting the slime by a tenth
/// is worth the same at any size, and a squad of 10 losing 2 counts as
/// much as one of 40 losing 8.
fn value(g: &Game<GpuWorld>) -> f32 {
    use slime_mould::mould::larder_world::Got;
    let inc = g.income_now(10);
    let steady: f32 = [Got::Pump, Got::Guard, Got::KillBox, Got::Returned].iter().map(|&k| inc[k as usize]).sum();
    let ours = g.army() as f32 + (g.bank.max(0.0) + AHEAD_INCOME_SECS * steady) / g.rules.soldier_cost.max(1.0);
    (1.0 + ours).ln() - (1.0 + g.mould as f32).ln()
}

/// How the look-ahead ranks a branch: a won planet over any other, sooner
/// better; a lost one under any other, later better; else `value`.
fn rank(o: &Outcome) -> f32 {
    match o.how {
        "won" => 1e4 - o.secs,
        "lost" => -1e4 + o.secs,
        _ => o.value,
    }
}

/// The look-ahead bot in a league game (`ahead=`, see the module's docs).
pub(super) struct Ahead {
    secs: f32,
    every: f32,
    alts: Vec<Alt>,
    next: f32,
    /// The game second it stops choosing (`ahead=`'s UNTIL), the plan
    /// playing on alone.
    until: Option<f32>,
    /// Each alternative's picks so far.
    picks: Vec<u32>,
}

impl Ahead {
    /// Its setting as `ahead=SECS:EVERY:ALTS` names it, for file names.
    pub(super) fn key(&self) -> String {
        let names: Vec<&str> = self.alts.iter().map(|a| a.name.as_str()).collect();
        let until = self.until.map_or(String::new(), |u| format!(":{u}"));
        format!("ahead={}:{}:{}{until}", self.secs, self.every, names.join("/"))
    }

    /// The look-ahead `ahead=` asked for, if any.
    pub(super) fn new() -> Option<Ahead> {
        AHEAD.with_borrow(|a| a.clone()).map(Ahead::of)
    }

    /// The look-ahead the planet's plan asks for (`Plan::ahead`, read when
    /// the plan was), when the command line asked for none.
    pub(super) fn of_plan(v: &str) -> Option<Ahead> {
        parse_ahead(v).ok().map(Ahead::of)
    }

    fn of((secs, every, names, until): AheadKey) -> Ahead {
        let alts: Vec<Alt> = names.iter().map(|n| Alt { name: n.clone(), dials: Vec::new(), force: (n != "-").then(|| (n.clone(), secs)), mv: None }).collect();
        Ahead { secs, every, picks: vec![0; alts.len()], alts, next: AHEAD_FIRST, until }
    }

    /// Each frame before the moves: at a choice, play every alternative
    /// `secs` from this moment, read the moment back, and return the
    /// driver that plays on from it with the best alternative's posture
    /// held `every` seconds.
    pub(super) fn frame(&mut self, app: &mut App, r: &Run, spec: &str, last_sec: u64) -> Result<Option<Driver>, String> {
        let now = app.game.as_ref().ok_or("ahead: no game")?.time();
        // Past UNTIL the last pick's posture runs out its `every` seconds
        // (its forced hold) and the plan plays on.
        if now < self.next || self.until.is_some_and(|u| now >= u) {
            return Ok(None);
        }
        self.next = now + self.every;
        let t0 = std::time::Instant::now();
        let m = moment_of(app, r, spec, last_sec)?;
        let start = value(app.game.as_ref().unwrap());
        // What the commander saw at this moment (`LARDER_OBS`), taken before
        // any branch plays, for `league-ahead-obs` below.
        let seen = strat::branch::last_obs();
        let mut got = Vec::new();
        for alt in &self.alts {
            let o = run_once(app, r, &m, alt, self.secs)?;
            got.push((rank(&o), o));
        }
        // The first of equals, so a posture that played as the plan did
        // (software Vulkan repeats a branch exactly) leaves the plan its own.
        let best = (0..got.len()).fold(0, |b, i| if got[i].0 > got[b].0 { i } else { b });
        let pick = &self.alts[best];
        let held = Alt { name: pick.name.clone(), dials: Vec::new(), force: pick.force.as_ref().map(|(p, _)| (p.clone(), self.every)), mv: None };
        let drv = load(app, r, &m, &held)?;
        self.picks[best] += 1;
        // Each alternative: its worth's change over the branch (`value`,
        // won / lost for a decided planet), slime change and soldiers lost.
        let each: Vec<String> = self
            .alts
            .iter()
            .zip(&got)
            .map(|(a, (_, o))| {
                let v = match o.how {
                    "won" | "lost" => o.how.to_string(),
                    _ => format!("{:+.3}", o.value - start),
                };
                format!("{}:{v}:{:.0}:{:.0}", a.name, o.nums[0], o.nums[2])
            })
            .collect();
        println!("league-ahead at={:.0} pick={} value={start:.3} alts={} wall={:.1}", m.at, pick.name, each.join("/"), t0.elapsed().as_secs_f32());
        // 12-05, the bot thread: to teach the commander the look-ahead's
        // picks, each choice with what the commander saw then (its
        // last observation row, `think::obs_header`'s columns: `rule` is
        // the plan's own pick, `posture` the one played, which the last
        // choice may have forced) beside the line above's alternatives.
        // Only with `LARDER_OBS`, so a plain `ahead=` log is as it was.
        if let Some(row) = seen {
            println!("league-ahead-obs at={:.0} pick={} row={row}", m.at, pick.name);
        }
        Ok(Some(drv))
    }

    /// Each alternative's picks, as `NAME:N` joined by `/`.
    pub(super) fn picks(&self) -> String {
        self.alts.iter().zip(&self.picks).map(|(a, n)| format!("{}:{n}", a.name)).collect::<Vec<_>>().join("/")
    }
}

/// What one run of a branch did over its horizon.
struct Outcome {
    /// Slime mass change, walkers killed, soldiers lost, buildings lost,
    /// bank change, income (food in) over the branch.
    nums: [f32; 6],
    /// The slime's mass at +30, +60 and +120 s (None past the horizon or
    /// the end).
    marks: [Option<usize>; 3],
    how: &'static str,
    secs: f32,
    wall: f32,
    load_ms: f32,
    /// The commander's observation rows at the start and the end, with
    /// `LARDER_OBS` (`strat::branch::last_obs`).
    obs: (Option<String>, Option<String>),
    /// The game's worth at the end, as the look-ahead ranks it (`value`).
    value: f32,
    /// The main squad's level-3 view at the start (`strat::view::row`).
    view: Option<String>,
    /// The main squad's soldiers at the start, their health then, and at
    /// +10, +20 and +30 s the health they had lost so far and the seconds
    /// they had slime in reach to fire at, averaged over them (`Squad`).
    squad: Squad,
    /// Raids aimed at the soldiers over the branch (sent in it or up to
    /// `RAID_BEFORE` before it), and the turns the squad spent dodging one
    /// (`Plan::dodge`): the raid drill's tags.
    raids: u32,
    dodged: u32,
}

/// A raid sent this long before a branch (game seconds) may still be
/// marching when it starts.
const RAID_BEFORE: f32 = 30.0;

/// What a move did to the squad that made it (12-02, Scott: "for learning
/// to move/kite, shouldn't the only metric that matters is minimizing
/// damage to the soldiers (while staying within firing range?"). Scored
/// by win chance over 120 s, one branch was about 60% repeat noise
/// (moves5) and the mover learned to cut slime at any cost to the squad.
#[derive(Default)]
struct Squad {
    n: usize,
    hp: f32,
    /// Health lost (each step's drop, so healing does not hide a hit; a
    /// death loses what was left), at +10, +20 and +30 s.
    hurt: [Option<f32>; 3],
    /// Seconds with slime in reach (`Soldier::aim`, as it fires), each
    /// soldier's alive time averaged over the squad, at +10, +20 and +30 s.
    reach: [Option<f32>; 3],
}

/// The seconds `Squad`'s marks are taken at.
const SQUAD_MARKS: [f32; 3] = [10.0, 20.0, 30.0];

const NUMS: [&str; 6] = ["d_mould", "killed", "soldiers_lost", "buildings_lost", "d_bank", "income"];

/// `branch=FILE` (see the module's docs).
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn branch(base: Args, file: &str, alts: &str, reps: u32, horizon: f32, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    let t0 = std::time::Instant::now();
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let m: Moment = bincode::deserialize(&bytes).map_err(|e| format!("{file}: {e}"))?;
    if m.head != HEAD {
        return Err(format!("{file}: not a league save ({:?})", m.head));
    }
    let r = run_of(&m)?;
    let alts = parse_alts(alts, horizon)?;
    println!("branch-save path={file} bytes={} read_ms={:.0} at={:.1} plan={} depth={} seed={}", bytes.len(), t0.elapsed().as_secs_f64() * 1e3, m.at, m.spec, r.depth, r.seed);
    println!("branch-view-cols {}", strat::view::header());
    // One planet landed for every run, each run's save read onto the last
    // one's world (see `run_once`).
    let mut app = offscreen(planet_args(&base, &r), (320, 200), device, queue)?;
    let mut all: Vec<(String, Vec<Outcome>)> = Vec::new();
    for alt in &alts {
        let mut runs = Vec::new();
        for rep in 0..reps.max(1) {
            let o = run_once(&mut app, &r, &m, alt, horizon)?;
            let marks = o.marks.map(|x| x.map_or("-".to_string(), |v| v.to_string()));
            let nums: Vec<String> = NUMS.iter().zip(o.nums).map(|(k, v)| format!("{k}={v:.0}")).collect();
            println!(
                "branch alt={} rep={rep} at={:.0} horizon={horizon:.0} how={} secs={:.1} {} mould30={} mould60={} mould120={} raids={} dodged={} load_ms={:.0} wall={:.1}",
                alt.name,
                m.at,
                o.how,
                o.secs,
                nums.join(" "),
                marks[0],
                marks[1],
                marks[2],
                o.raids,
                o.dodged,
                o.load_ms,
                o.wall
            );
            // The main squad's health lost and seconds in reach at +10,
            // +20 and +30 s (`Squad`), for scoring a move by what it cost
            // the squad that made it.
            let q = &o.squad;
            let three = |v: &[Option<f32>; 3]| v.iter().map(|x| x.map_or("-".to_string(), |x| format!("{x:.1}"))).collect::<Vec<_>>().join("/");
            println!("branch-squad alt={} rep={rep} at={:.0} n={} hp={:.0} hurt={} reach={}", alt.name, m.at, q.n, q.hp, three(&q.hurt), three(&q.reach));
            // With `LARDER_OBS`: what the commander saw at the save and at
            // the end (the header is `think::obs_header`), so a learner can
            // score the branch by the change in its chance of a win.
            if let (Some(a), Some(b)) = &o.obs {
                println!("branch-obs alt={} rep={rep} at={:.0} start={a}", alt.name, m.at);
                println!("branch-obs alt={} rep={rep} at={:.0} end={b}", alt.name, m.at);
            }
            // The squad's view at the start (level 3's, `strat/view.rs`;
            // columns on the `branch-view-cols` line), for the move drill.
            if let Some(v) = &o.view {
                println!("branch-view alt={} rep={rep} at={:.0} start={v}", alt.name, m.at);
            }
            runs.push(o);
        }
        all.push((alt.name.clone(), runs));
    }
    for (name, runs) in &all {
        let n = runs.len() as f32;
        let stat = |f: &dyn Fn(&Outcome) -> Option<f32>| {
            let v: Vec<f32> = runs.iter().filter_map(f).collect();
            if v.is_empty() {
                return "-".to_string();
            }
            let k = v.len() as f32;
            let mean = v.iter().sum::<f32>() / k;
            let sd = if v.len() > 1 { (v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (k - 1.0)).sqrt() } else { 0.0 };
            format!("{mean:.0}~{sd:.0}")
        };
        let mut parts: Vec<String> = (0..NUMS.len()).map(|i| format!("{}={}", NUMS[i], stat(&|o: &Outcome| Some(o.nums[i])))).collect();
        for (i, s) in [30, 60, 120].into_iter().enumerate() {
            parts.push(format!("mould{s}={}", stat(&|o: &Outcome| o.marks[i].map(|v| v as f32))));
        }
        let won = runs.iter().filter(|o| o.how == "won").count();
        let lost = runs.iter().filter(|o| o.how == "lost").count();
        let wall = runs.iter().map(|o| o.wall).sum::<f32>() / n;
        println!("branch-sum alt={name} n={} won={won} lost={lost} {} wall={wall:.1}", runs.len(), parts.join(" "));
    }
    Ok(())
}

/// Reads moment `m` onto the world `app` holds (see `run_once`), with
/// alternative `alt`'s dials, forced posture and forced move, and returns
/// the driver that plays on from it.
fn load(app: &mut App, r: &Run, m: &Moment, alt: &Alt) -> Result<Driver, String> {
    let old = app.game.take().ok_or("branch: no planet landed")?;
    let Game { world, .. } = old;
    app.game = Some(Game::from_save(&m.game, &m.tag, world)?);
    app.mission = m.mission.clone();
    app.mission_sec = m.mission_sec;
    // The window's own notes of the game, as `App::start` leaves them for
    // a new one: a soldier's look each (the last run's held more soldiers
    // than the save: an index past the end on the first step), no marks,
    // and no hit-stop holding the steps (the save carries none).
    if let Some(g) = app.game.as_ref() {
        app.looks = g.soldiers.iter().map(Look::new).collect();
    }
    app.blooks.clear();
    app.tracers.clear();
    (app.stop, app.stop_cool, app.trauma) = (0.0, 0.0, 0.0);
    // The alternative's dials are the plan's last, so they win over its
    // own (`Plan::parse` reads left to right).
    let extra: Vec<String> = alt.dials.iter().map(|(k, v)| format!("{k}={v}")).collect();
    let spec = if extra.is_empty() { m.spec.clone() } else { format!("{},{}", m.spec, extra.join(",")) };
    let mut drv = Driver::new(&spec, r)?;
    drv.last_sec = m.last_sec;
    strat::arm_groups(r);
    strat::branch::restore_memory(&m.mem, &drv.hand, &alt.dials, alt.force.as_ref().map(|(p, s)| (p.as_str(), m.at + s)))?;
    strat::branch::force_move(alt.mv);
    Ok(drv)
}

/// One run of alternative `alt` from moment `m` on `app`'s planet, for
/// `horizon` game seconds or to the planet's verdict.
///
/// The save is read onto the world `app` holds (`resume.rs`'s
/// `read_planet`), the first run's landed as `play` lands it, each later
/// run's the one before it played. Landing the planet afresh for each run
/// spent 16-24 s of software Vulkan on step 5's head start alone. A world
/// landed with no head start (`grow=0`) is *not* the same: the same
/// alternative then played to another outcome (slime change -4,779 in
/// 60 s against -4,316), so some state outside `World::save_state` follows
/// the landing. A reused world gives a run the fresh one's numbers
/// (11-30, step 5 seed 3 at 90 s, software Vulkan: a fresh landing, then
/// `force=expand` and the plan again on the reused world, matched to the
/// walker what each played on a fresh landing), and loads in
/// about 0.2 s.
fn run_once(app: &mut App, r: &Run, m: &Moment, alt: &Alt, horizon: f32) -> Result<Outcome, String> {
    let t0 = std::time::Instant::now();
    let mut drv = load(app, r, m, alt)?;
    let load_ms = t0.elapsed().as_secs_f32() * 1e3;
    let obs_start = strat::branch::last_obs();
    let view = strat::view::row(app.game.as_ref().unwrap());
    let t1 = std::time::Instant::now();
    let g = app.game.as_ref().unwrap();
    let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let lost = |g: &Game<GpuWorld>| (g.soldiers.len() - g.alive()) as f32;
    let start = [g.mould as f32, g.killed as f32, lost(g), g.lost_buildings as f32, g.bank, g.income()];
    let mut marks = [None; 3];
    // The main squad as the branch starts (a forced move's, `branch::move_turn`).
    let crew: Vec<usize> = g.active.map(|q| g.members(q)).unwrap_or_default();
    let hp_of = |g: &Game<GpuWorld>, k: usize| if g.soldiers[k].alive { g.soldiers[k].hp.max(0.0) } else { 0.0 };
    let mut last: Vec<f32> = crew.iter().map(|&k| hp_of(g, k)).collect();
    let mut sq = Squad { n: crew.len(), hp: last.iter().sum(), ..Default::default() };
    let (mut hurt, mut reach, mut t_prev) = (0.0f32, 0.0f32, g.time());
    let raid_from = g.world.ticks().saturating_sub((RAID_BEFORE * g.rules.tps as f32) as u64);
    let dodged0 = strat::dodged();
    loop {
        app.follow_mission();
        let verdict = app.mission.as_ref().and_then(|t| t.verdict);
        let g = app.game.as_mut().unwrap();
        let since = g.time() - m.at;
        for (i, s) in [30.0, 60.0, 120.0].into_iter().enumerate() {
            if marks[i].is_none() && since >= s {
                marks[i] = Some(g.mould);
            }
        }
        // Since the last step: each soldier's drop in health, and the
        // step's seconds for each alive soldier with slime to fire at.
        let dt = g.time() - t_prev;
        t_prev = g.time();
        let aim_min = g.rules.aim_min;
        for (j, &k) in crew.iter().enumerate() {
            let h = hp_of(g, k);
            hurt += (last[j] - h).max(0.0);
            last[j] = h;
            let s = &g.soldiers[k];
            if s.alive && s.aim.is_some() && s.dense >= aim_min {
                reach += dt / crew.len() as f32;
            }
        }
        for (i, s) in SQUAD_MARKS.into_iter().enumerate() {
            if sq.hurt[i].is_none() && since >= s {
                (sq.hurt[i], sq.reach[i]) = (Some(hurt), Some(reach));
            }
        }
        if verdict.is_some() || g.end.is_some() || since >= horizon {
            break;
        }
        drv.moves(g);
        app.step(step);
        app.settle();
    }
    let g = app.game.as_ref().unwrap();
    let verdict = app.mission.as_ref().and_then(|t| t.verdict);
    let how = match (verdict, g.end) {
        (Some(v), _) if v.stars > 0 => "won",
        (Some(_), _) | (None, Some(_)) => "lost",
        (None, None) => "open",
    };
    let now = [g.mould as f32, g.killed as f32, lost(g), g.lost_buildings as f32, g.bank, g.income()];
    let mut nums = [0.0; 6];
    for i in 0..6 {
        nums[i] = now[i] - start[i];
    }
    // A branch that ended before a mark (the planet won or lost) has what
    // it had then at that mark.
    for (i, &mark) in SQUAD_MARKS.iter().enumerate() {
        if sq.hurt[i].is_none() && (how != "open" || g.time() - m.at >= mark) {
            (sq.hurt[i], sq.reach[i]) = (Some(hurt), Some(reach));
        }
    }
    let raids = g.raids.sent.iter().filter(|r| r.tick >= raid_from && matches!(r.aim, RaidAim::Soldiers(_))).count() as u32;
    let dodged = strat::dodged().saturating_sub(dodged0);
    Ok(Outcome { nums, marks, how, secs: g.time() - m.at, wall: t1.elapsed().as_secs_f32(), load_ms, obs: (obs_start, strat::branch::last_obs()), value: value(g), view, squad: sq, raids, dodged })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternatives_read_dials_and_a_forced_posture() {
        let a = parse_alts("-; think=0,go=4 ;force=attack:30;force=expand", 60.0).unwrap();
        assert_eq!(a.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["-", "think=0,go=4", "force=attack:30", "force=expand"]);
        assert!(a[0].dials.is_empty() && a[0].force.is_none());
        assert_eq!(a[1].dials, [("think".to_string(), "0".to_string()), ("go".to_string(), "4".to_string())]);
        assert_eq!(a[2].force, Some(("attack".to_string(), 30.0)));
        // Held for the horizon when no seconds are given.
        assert_eq!(a[3].force, Some(("expand".to_string(), 60.0)));
        assert_eq!(parse_alts("", 60.0).unwrap().len(), 1);
        // A preset would replace the whole plan; a dial that is not one fails.
        assert!(parse_alts("rush", 60.0).is_err());
        assert!(parse_alts("nodial=1", 60.0).is_err());
        // A forced move: a grid cell, its seconds (10, or the horizon if
        // shorter), and nothing outside the 7x7 grid.
        let m = parse_alts("move=2:-1;move=0:0:4;edge=1.2,move=-3:3", 6.0).unwrap();
        assert_eq!(m.iter().map(|a| a.mv).collect::<Vec<_>>(), [Some((2, -1, 6.0)), Some((0, 0, 4.0)), Some((-3, 3, 6.0))]);
        assert_eq!(m[2].dials, [("edge".to_string(), "1.2".to_string())]);
        assert_eq!(parse_alts("move=1:1", 60.0).unwrap()[0].mv, Some((1, 1, 10.0)));
        assert!(parse_alts("move=4:0", 60.0).is_err());
        assert!(parse_alts("move=1", 60.0).is_err());
        assert!(parse_alts("move=a:b", 60.0).is_err());
    }

    #[test]
    fn the_look_ahead_reads_its_seconds_and_postures() {
        let got = || AHEAD.with_borrow(|a| a.clone());
        set_ahead("30").unwrap();
        let all = || AHEAD_ALTS.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert_eq!(got(), Some((30.0, 30.0, all(), None)));
        // UNTIL, with the alternatives left at all of them.
        set_ahead("30:30::600").unwrap();
        assert_eq!(got(), Some((30.0, 30.0, all(), Some(600.0))));
        assert_eq!(Ahead::new().unwrap().key(), "ahead=30:30:-/expand/fortify/harvest/attack/fallback:600");
        set_ahead("20:10:-/attack/fallback").unwrap();
        assert_eq!(got(), Some((20.0, 10.0, vec!["-".into(), "attack".into(), "fallback".into()], None)));
        let a = Ahead::new().unwrap();
        assert_eq!(a.key(), "ahead=20:10:-/attack/fallback");
        // `-` plays the plan's own choice; a posture is held the branch's seconds.
        assert_eq!(a.alts.iter().map(|a| a.force.clone()).collect::<Vec<_>>(), [None, Some(("attack".into(), 20.0)), Some(("fallback".into(), 20.0))]);
        assert_eq!(a.picks(), "-:0/attack:0/fallback:0");
        // One alternative is no choice; a key that is no posture, or no
        // seconds, fails.
        for bad in ["30:30:attack", "30:30:-/charge", "0", "30:0", "x", "30:30::0", "30:30::x", "30:30::600:1"] {
            assert!(set_ahead(bad).is_err(), "{bad}");
        }
        AHEAD.set(None);
        assert!(Ahead::new().is_none());
    }

    #[test]
    fn a_branch_lands_the_planet_the_league_saved_even_off_the_route() {
        // Step 5 Safe of seed 3 is not reachable from the league's Fair
        // route: the run's save text alone reads back as the Fair planet.
        let mut r = Run::new(3);
        r.restock();
        while r.depth < 5 {
            r.won(2);
        }
        let k = r.star_map().steps[4].iter().find(|n| n.pip == Pip::Safe).map(|n| n.k).unwrap();
        r.route.resize(4, run::Leg::default());
        r.route.push(run::Leg { k, heat: false });
        assert_ne!(Run::from_save(&r.save_text()).unwrap().level().seed, r.level().seed, "the save text alone drops the leg");
        let m = Moment {
            head: HEAD.into(),
            run: r.save_text(),
            spec: String::new(),
            at: 0.0,
            tag: tag_of(&r),
            game: Vec::new(),
            mission: None,
            mission_sec: 0,
            last_sec: 0,
            mem: Vec::new(),
            route: r.route.iter().map(|l| (l.k, l.heat)).collect(),
        };
        let b = run_of(&m).unwrap();
        assert_eq!((b.level().seed, b.pip()), (r.level().seed, Pip::Safe));
        assert_eq!(b.level().walkers, r.level().walkers);
    }
}
