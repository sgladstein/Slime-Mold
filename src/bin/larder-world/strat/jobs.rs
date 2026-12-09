//! **Objectives in place of one posture** (2026-11-30, road map step 5;
//! the bot review's second hole, `research/bot-review-2026-11-30/
//! strategy.md`: "One global posture cannot do several things at once").
//! The commander (`think.rs`) picks one posture for the whole game and the
//! turn folds every squad into the first, so the bot could not keep a
//! guard on a pressed pump or the wall's door while its army pushed, as
//! the owner does (two squads building at 7 s on planet 3, a guard on the
//! door on planet 6).
//!
//! `jobs=1` (with `think`): every [`EVERY`] s the commander lists jobs,
//! each a place and a value, from what the turn already reads:
//! - **the main job**, the posture's (push the heart, hold the post, keep
//!   home, drain, mop up): the main squad plays it exactly as before, so
//!   with no second job nothing changes;
//! - **hold pump C**: the slime on and coming at each of our pumps;
//! - **hold the door D**: the slime by the choke's door (`Plan::choke`),
//!   weighed [`DOOR_WEIGHT`] times, since a door broken lets the slime at
//!   every crystal behind the wall.
//!
//! The best second job far enough from the main one ([`APART`]) and worth
//! [`ON`] or more gets a guard squad split off the main one once the main
//! squad holds [`MIN_ARMY`]; the guard stands there (`Order::Guard`) and
//! fires by its stance, and the main squad's `defend` no longer turns back
//! for that pump. It merges back once its place has been quiet ([`OFF`])
//! for [`QUIET`] s, when it is down to one soldier, when its pump is gone
//! with no other job to take, or when the posture falls back or mops up
//! (every soldier wanted). Each thought logs its jobs under `THINK_LOG`.
//!
//! `jobs=2` (12-09): a pump's job also counts the raids marching at it
//! (`value`), so no guard is sent into a march it cannot hold.
//!
//! First version: one guard at most, no budget per job (the bank stays
//! the posture's), the posture's reads still count the guard's soldiers in
//! the army. Rejected for now: a guard on every pump (a planet 5 army of
//! 20 split four ways stands four groups of 5 that each lose to a raid of
//! 300, `per`'s 200 walkers a soldier read the other way).

use super::think::Posture;
use super::*;

/// Seconds between two assignments: the commander's own beat.
const EVERY: f32 = 5.0;
/// The main squad's size before a guard leaves it: [`GUARD_MIN`] for the
/// guard and [`MAIN_KEEP`] left. 16 was tried first: on step 5 Fair seed 1
/// (lavapipe, 240 s) the squad reached 16 only at 2:45, after the pump it
/// could have kept was eaten.
const MIN_ARMY: usize = 12;
/// What the main squad keeps: the posture's losing-ground push wants 8
/// (`think::decide`), its attack 6.
const MAIN_KEEP: usize = 8;
/// Soldiers a guard takes: one for each [`PER_GUARD`] walkers on its job,
/// at least this many and at most [`GUARD_MAX`], and never so many that
/// the main squad drops under [`MAIN_KEEP`].
const GUARD_MIN: usize = 4;
const GUARD_MAX: usize = 10;
/// The most walkers a guard soldier is sent against: half the run bot's
/// `per` (200 walkers a soldier before it walks in). A job heavier than
/// this for the guard it would get is the main squad's (the posture's
/// fortify) or lost: on step 5 Fair seed 1 a pump held 1,500 to 4,900
/// weighed walkers from 0:15 to 1:30, where a guard of 10 would only feed
/// the slime.
const MOST_PER_GUARD: f32 = 100.0;
/// Walkers a guarding soldier is set against: the posture's fortify line
/// (`think::decide`: more than 50 a soldier on a pump fortifies).
const PER_GUARD: f32 = 50.0;
/// A job's worth, in walkers weighed, before a guard is sent to it: the
/// `defend` line (60 walkers within a range of a guarded pump).
const ON: f32 = 60.0;
/// Under this its place counts as quiet.
const OFF: f32 = 20.0;
/// Seconds quiet before the guard merges back: the posture's `DWELL`, so
/// a guard does not flicker on a raid that comes in waves.
const QUIET: f32 = 20.0;
/// Gun ranges a second job must stand from the main squad's place: nearer,
/// the main squad already covers it.
const APART: f32 = 2.0;
/// How far past what its soldiers are sent against ([`MOST_PER_GUARD`]) a
/// guard's job may grow before the guard gives it up: a quarter more, so
/// a guard sent at the line is not called back on the next thought.
const OUTMATCHED: f32 = 1.25;
/// Gun ranges a guard may be sent from the main squad.
const REACH: f32 = 6.0;
/// The door's weight against a pump's (see the module's head).
const DOOR_WEIGHT: f32 = 1.5;
/// `jobs=2`: a raid marching at a target within this many gun ranges of a
/// pump's crystal counts whole on the pump's job (see `value`).
const MARCH_REACH: f32 = 2.0;

/// What a job is.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Goal {
    /// The posture's own job, played by the main squad.
    Main(Posture),
    /// Keep the slime off our pump on crystal `c`.
    Pump(usize),
    /// Keep the slime out of the choke's door.
    Door,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Job {
    pub goal: Goal,
    pub at: (f32, f32),
    pub value: f32,
}

/// A guard squad at its job.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Guard {
    pub squad: usize,
    pub job: Job,
    since: f32,
    /// Since when its place has been quiet.
    quiet: Option<f32>,
}

/// Serialized with the bot's memory (`strat/branch.rs`).
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Jobs {
    next: f32,
    pub guard: Option<Guard>,
    /// Guards sent, merged back, and seconds a guard stood, for the logs.
    pub splits: u32,
    pub merges: u32,
    pub secs: u32,
}

impl Jobs {
    /// The guard squad, which the turn's fold leaves alone.
    pub(super) fn squad(&self) -> Option<usize> {
        self.guard.map(|g| g.squad)
    }

    /// Where the guard stands, which the main squad's `defend` leaves to it.
    pub(super) fn post(&self) -> Option<(f32, f32)> {
        self.guard.map(|g| g.job.at)
    }
}

fn logging() -> bool {
    std::env::var_os("THINK_LOG").is_some() || std::env::var_os("STRAT_DBG").is_some()
}

/// The jobs this moment: the main one first, then the others by value.
fn list(g: &Game<GpuWorld>, mm: &Memory, sense: &Sense, range: f32, m: (f32, f32)) -> Vec<Job> {
    let cs = g.world.crystals();
    let pk = mm.mind.posture;
    let home = mm.home.unwrap_or(g.larder);
    let at = match pk {
        Posture::Fortify => mm.mind.post.unwrap_or(home),
        Posture::FallBack => home,
        _ if mm.plan.go >= 999 => home,
        _ => m,
    };
    let mut v = vec![Job { goal: Goal::Main(pk), at, value: f32::INFINITY }];
    // A pump's slime: on it, and a quarter of what stands within three
    // ranges (coming at it, so a guard is there before the bite).
    let marches = mm.plan.jobs >= 2;
    for &(c, _) in &mm.pumps {
        let goal = Goal::Pump(c);
        v.push(Job { goal, at: cs[c].0, value: value(g, sense, range, goal, cs[c].0, marches) });
    }
    if let ChokeJob::Laid(ch) = &mm.choke {
        if let Some((d, _)) = ch.door {
            v.push(Job { goal: Goal::Door, at: d, value: value(g, sense, range, Goal::Door, d, marches) });
        }
    }
    v[1..].sort_by(|a, b| b.value.total_cmp(&a.value));
    v
}

/// A job's worth: the slime on its place (a pump's, and a quarter of what
/// stands within three ranges, coming at it, so a guard is there before
/// the bite; the door's, weighed).
///
/// With `marches` (`jobs=2`, 12-09, the bot thread): a pump's job also
/// counts, whole, every raid marching at a target within `MARCH_REACH`
/// ranges of its crystal, wherever the march is. The film of step 5 Hard
/// seed 3 (b911f30c, 1070, obs/films-hard-collapse/ on curve-out): at
/// 2:40 a guard of 10 was split to a pump worth 513 while a march of
/// 71,040 (60% of the slime) walked at it from 5 ranges off, outside the
/// three ranges the job counts; by 2:54 one guard was left, the pump
/// gone, and the squad of 13 sat home under a soldier's price until it
/// was wiped at 3:43. Counted, the job is over what a guard is sent
/// against, so none is sent, and a guard already there is called back
/// (`OUTMATCHED`) before the march arrives.
fn value(g: &Game<GpuWorld>, sense: &Sense, range: f32, goal: Goal, at: (f32, f32), marches: bool) -> f32 {
    match goal {
        Goal::Pump(c) => {
            let on = sense.mass_near(at, g.world.crystal_r(c) + range) as f32;
            let near = sense.mass_near(at, 3.0 * range) as f32;
            let reach = g.world.crystal_r(c) + MARCH_REACH * range;
            let coming: f32 = if marches { g.raids.marching.iter().filter(|r| dist(r.to, at) <= reach).map(|r| r.members as f32).sum() } else { 0.0 };
            on + 0.25 * (near - on).max(0.0) + coming
        }
        Goal::Door => DOOR_WEIGHT * sense.mass_near(at, 1.5 * range) as f32,
        Goal::Main(_) => f32::INFINITY,
    }
}

/// A guard of `n` can walk from `from` to its job at `to`: no more than
/// [`REACH`] ranges, and no more slime along the way (sampled every half
/// range, the job's own place left out, as its value counts it) than the
/// guard is sent against at its post. Without this, on step 5 Fair seed 1
/// (lavapipe) a guard of 4 split from an attack 280 cells off walked back
/// across the map to a pump worth 200 and was wiped 18 s later.
fn reach(sense: &Sense, range: f32, from: (f32, f32), to: (f32, f32), n: usize) -> bool {
    let d = dist(from, to);
    if d > REACH * range {
        return false;
    }
    let steps = (d / (0.5 * range)).ceil().max(1.0) as usize;
    let on_way: u32 = (1..steps)
        .map(|i| {
            let f = i as f32 / steps as f32;
            (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f)
        })
        .filter(|&p| dist(p, to) > range)
        .map(|p| sense.mass_near(p, 0.5 * range))
        .sum();
    (on_way as f32) <= PER_GUARD * n as f32
}

/// Soldiers a guard takes for a job of this worth, given `room`.
fn size(v: f32, room: usize) -> usize {
    ((v / PER_GUARD).ceil() as usize).clamp(GUARD_MIN, GUARD_MAX).min(room)
}

/// The job's worth now (its place re-read), or None when it is gone.
fn worth(jobs: &[Job], j: &Job) -> Option<f32> {
    jobs.iter().find(|x| x.goal == j.goal).map(|x| x.value)
}

/// The objective turn (`Plan::jobs`): after the commander has thought,
/// list the jobs, split a guard off main squad `q` for the second, keep it
/// at its post, and merge it back when its job is done.
pub(super) fn turn(g: &mut Game<GpuWorld>, q: usize, sense: &Sense, range: f32, m: (f32, f32)) {
    let t = g.time();
    let live = g.live_squads();
    // A guard gone (wiped, or the main squad gone and the guard taken as
    // main) is forgotten; the fold merges whatever is left.
    MEM.with_borrow_mut(|mm| {
        if let Some(gd) = mm.jobs.guard {
            if gd.squad == q || !live.contains(&gd.squad) {
                if logging() {
                    eprintln!("JOBS t {t:.0} guard {} gone ({})", gd.squad, if gd.squad == q { "now the main squad" } else { "wiped" });
                }
                mm.jobs.guard = None;
            }
        }
    });
    let thinking = MEM.with_borrow(|mm| t >= mm.jobs.next);
    if thinking {
        let (jobs, posture) = MEM.with_borrow_mut(|mm| {
            mm.jobs.next = t + EVERY;
            (list(g, mm, sense, range, m), mm.mind.posture)
        });
        let main_at = jobs[0].at;
        let main_n = g.members(q).len();
        let all_in = matches!(posture, Posture::FallBack | Posture::MopUp);
        let room = main_n.saturating_sub(MAIN_KEEP).min(GUARD_MAX);
        // The guard walks from the main squad, or, sent on, from its post.
        let from = MEM.with_borrow(|mm| mm.jobs.guard).and_then(|gd| g.middle(gd.squad)).unwrap_or(m);
        let second = jobs[1..]
            .iter()
            .find(|j| j.value >= ON && j.value <= MOST_PER_GUARD * room as f32 && dist(j.at, main_at) > APART * range && reach(sense, range, from, j.at, size(j.value, room)))
            .copied();
        let mut why = "";
        let guard = MEM.with_borrow(|mm| mm.jobs.guard);
        match guard {
            Some(mut gd) => {
                let n = g.members(gd.squad).len();
                let now = worth(&jobs, &gd.job);
                let back = if all_in {
                    Some("every soldier wanted")
                } else if n <= 1 {
                    Some("down to one")
                } else if now.is_some_and(|v| v > OUTMATCHED * MOST_PER_GUARD * n as f32) {
                    // A raid the guard cannot hold: back to the main squad
                    // before it is wiped. Without this, on step 5 Fair seed
                    // 1 (lavapipe) a guard of 4 stood on a pump while its
                    // slime rose from 160 to 500 and died to the last, and
                    // the four lost turned the posture to falling back.
                    Some("outmatched")
                } else {
                    match now {
                        None => match second {
                            Some(j) => {
                                gd.job = j;
                                gd.quiet = None;
                                why = "its pump gone, to the next job";
                                None
                            }
                            None => Some("its pump gone"),
                        },
                        Some(v) => {
                            gd.job.value = v;
                            if v < OFF {
                                let since = *gd.quiet.get_or_insert(t);
                                // Quiet here and another job hot: go there
                                // in place of merging.
                                match second.filter(|j| j.goal != gd.job.goal) {
                                    Some(j) if t - since >= QUIET => {
                                        gd.job = j;
                                        gd.quiet = None;
                                        why = "quiet, to a hotter job";
                                        None
                                    }
                                    _ if t - since >= QUIET => Some("its place quiet"),
                                    _ => None,
                                }
                            } else {
                                gd.quiet = None;
                                None
                            }
                        }
                    }
                };
                match back {
                    Some(w) => {
                        g.apply(Cmd::Merge(q as u8, gd.squad as u8));
                        MEM.with_borrow_mut(|mm| {
                            mm.jobs.guard = None;
                            mm.jobs.merges += 1;
                        });
                        why = w;
                        if logging() {
                            eprintln!("JOBS t {t:.0} merge guard {} ({n} soldiers, {:.0} s out) back into {q}: {w}", gd.squad, t - gd.since);
                        }
                    }
                    None => MEM.with_borrow_mut(|mm| mm.jobs.guard = Some(gd)),
                }
            }
            None if !all_in && main_n >= MIN_ARMY => {
                if let Some(j) = second {
                    let n = size(j.value, room);
                    let before = live.clone();
                    if n >= GUARD_MIN && g.apply(Cmd::SplitOff(q as u8, n as u8, j.at)) {
                        // The half split off takes the player's control
                        // (`split_off`); the main squad keeps it, so bought
                        // soldiers still join it.
                        if g.active != Some(q) {
                            g.apply(Cmd::Active(q as u8));
                        }
                        if let Some(s) = g.live_squads().into_iter().find(|s| !before.contains(s)) {
                            g.apply(Cmd::SquadOrder(s as u8, Order::Guard(j.at.0, j.at.1)));
                            MEM.with_borrow_mut(|mm| {
                                mm.jobs.guard = Some(Guard { squad: s, job: j, since: t, quiet: None });
                                mm.jobs.splits += 1;
                            });
                            why = "split";
                            if logging() {
                                eprintln!("JOBS t {t:.0} split guard {s} of {n} from {q} ({main_n}) to {:?} at ({:.0},{:.0}) worth {:.0}", j.goal, j.at.0, j.at.1, j.value);
                            }
                        }
                    }
                }
            }
            None => {}
        }
        if logging() {
            let top: Vec<String> = jobs[1..].iter().take(3).map(|j| format!("{:?}@({:.0},{:.0})={:.0}", j.goal, j.at.0, j.at.1, j.value)).collect();
            let gd = MEM.with_borrow(|mm| mm.jobs.guard);
            eprintln!(
                "JOBS t {t:.0} main {posture:?} sq {q} n {main_n} at ({:.0},{:.0}) | jobs {} | guard {} {why}",
                main_at.0,
                main_at.1,
                if top.is_empty() { "-".to_string() } else { top.join(" ") },
                gd.map_or("-".to_string(), |gd| format!("sq {} n {} {:?} worth {:.0} quiet {}", gd.squad, g.members(gd.squad).len(), gd.job.goal, gd.job.value, gd.quiet.map_or("-".to_string(), |s| format!("{:.0}s", t - s)))),
            );
        }
    }
    // Each turn: the guard stands at its post (an order given once is kept,
    // but a soldier the slime pushed off or a fresh job needs it again).
    if let Some(gd) = MEM.with_borrow(|mm| mm.jobs.guard) {
        // Outmatched between thoughts: a raid wipes a guard of 4 inside the
        // commander's 5 s (step 5 Fair seed 1: 499 weighed at 2:10, none
        // left at 2:13), so this is read every turn.
        let n = g.members(gd.squad).len();
        let marches = MEM.with_borrow(|mm| mm.plan.jobs >= 2);
        let v = value(g, sense, range, gd.job.goal, gd.job.at, marches);
        if v > OUTMATCHED * MOST_PER_GUARD * n as f32 {
            g.apply(Cmd::Merge(q as u8, gd.squad as u8));
            MEM.with_borrow_mut(|mm| {
                mm.jobs.guard = None;
                mm.jobs.merges += 1;
            });
            if logging() {
                eprintln!("JOBS t {t:.0} merge guard {} ({n} soldiers, {:.0} s out) back into {q}: outmatched ({v:.0})", gd.squad, t - gd.since);
            }
            return;
        }
        let o = Order::Guard(gd.job.at.0, gd.job.at.1);
        if g.members(gd.squad).iter().any(|&k| g.soldiers[k].order != o) {
            g.apply(Cmd::SquadOrder(gd.squad as u8, o));
        }
        MEM.with_borrow_mut(|mm| mm.jobs.secs += 1);
    }
}
