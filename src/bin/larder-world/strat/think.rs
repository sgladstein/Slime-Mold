//! **The commander** (2026-11-29, the thread "Make the game bot smarter";
//! the owner, 11-29 04:15Z: "Any strategy that is just always build 4
//! pumps is bad. The bot needs to read the map, identify good crystal to
//! either drain/build pump, evaluate the slime, decide an initial
//! strategy, continuously re-evaluate if it should harvest food, build
//! pumps, build walls/turret to protect, use soldiers to protect, attack
//! the slime to kill it or take a defensive position or get more
//! crystals").
//!
//! `think=1` on a plan. Every [`EVERY`] game seconds it reads the map, the
//! slime and the squad, picks one posture and writes the plan's dials for
//! it; the strategy bot's moves (the bank loop, raising, the hunt, the
//! volley, stepping back) then play that posture as they play any plan.
//! The plan's other dials (guns, cards, shop, aim, fire) stay as given.
//!
//! Why postures and not a score per move: the 11-19 utility bot
//! (`utility.rs`) scored 41 small choices every second, flickered between
//! them, and won 0 of 192 planet 3 games. A posture here is chosen from
//! a few rates the game itself shows over the last [`WINDOW`] seconds and
//! held at least [`DWELL`] s unless the squad is bleeding or the slime is
//! nearly gone.
//!
//! The reads:
//! - **map**: each crystal off the slime's home, worth its charge over the
//!   walk from home, pumpable when it flows and the slime is not on it;
//! - **slime**: its walkers, how fast it grows gross (its change plus what
//!   was killed), and how much presses each of our pumps;
//! - **squad**: soldiers, soldiers lost, kills a second, and the kills a
//!   soldier makes a second while out (learned in the game; [`PRIOR_KPS`]
//!   until then).
//!
//! The fight sum: out, the squad kills about `kps * soldiers` walkers a
//! second against the slime's gross growth; when that wins by
//! [`EDGE`], attack, and the measured net change while out says whether it
//! really is winning.

use super::*;

/// Seconds between two thoughts.
const EVERY: f32 = 5.0;
/// Seconds the rates are read over.
const WINDOW: f32 = 30.0;
/// Seconds a posture is held before another may take over (bar falling
/// back and mopping up).
const DWELL: f32 = 20.0;
/// Seconds starved (no pump, bank under a soldier) before `Plan::pushsmall` pushes.
const PUSH_STUCK: f32 = 60.0;
/// Walkers a soldier kills a second, out, before the game has shown it.
const PRIOR_KPS: f32 = 3.0;
/// How much the squad's kill rate must beat the slime's growth to attack.
const EDGE: f32 = 1.5;
/// Pumps the commander will stand at once.
const MOST_PUMPS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Posture {
    /// Pump the good safe crystals; soldiers enough to guard them.
    #[default]
    Expand,
    /// Slime pressing a pump: turrets and walls on it, the squad there.
    Fortify,
    /// Nothing safe to pump: out draining crystals by hand.
    Harvest,
    /// The fight sum wins: out after the slime and the crystals it holds.
    Attack,
    /// Bleeding soldiers: home, rebuild.
    FallBack,
    /// The slime is nearly gone: sweep every scrap.
    MopUp,
}

impl Posture {
    pub const ALL: [Posture; 6] = [Posture::Expand, Posture::Fortify, Posture::Harvest, Posture::Attack, Posture::FallBack, Posture::MopUp];

    /// The posture of a key (`key`), for a forced posture (`force=`).
    pub fn parse(k: &str) -> Option<Posture> {
        Posture::ALL.into_iter().find(|p| p.key() == k)
    }

    fn key(self) -> &'static str {
        match self {
            Posture::Expand => "expand",
            Posture::Fortify => "fortify",
            Posture::Harvest => "harvest",
            Posture::Attack => "attack",
            Posture::FallBack => "fallback",
            Posture::MopUp => "mop",
        }
    }
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Snap {
    t: f32,
    mould: f32,
    killed: f32,
    lost: f32,
    income: f32,
    out: bool,
    army: f32,
}

/// What the commander remembers across thoughts. Serialized with the
/// strategy bot's memory in a league save (`strat/branch.rs`), so a
/// branch carries on the commander's clocks and rates.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Mind {
    pub posture: Posture,
    since: f32,
    next: f32,
    snaps: Vec<Snap>,
    /// Kills a soldier makes a second while out, and while home, learned.
    kps: Option<f32>,
    kps_home: Option<f32>,
    /// The army when falling back started.
    fell_from: f32,
    /// When the squad last became starved (`Plan::pushsmall`: no pump
    /// standing and the bank under a soldier); None while it is not.
    starved_since: Option<f32>,
    /// The plan as given: the dials the commander leaves alone.
    pub(super) base: Option<Plan>,
    /// Soldiers at the first thought (the landing's), for losses.
    landed: u32,
    /// Where the squad stands guard while fortifying: the pump pressed most.
    pub post: Option<(f32, f32)>,
    /// The danger net's chance of a win at each thought of the last
    /// minute (`think=2`).
    pwin: Vec<(f32, f32)>,
    /// The observation rows (`LARDER_OBS`), one a thought.
    pub obs: Vec<String>,
    /// One entry a building (`LARDER_OBS` building rows, as
    /// `Game::buildings`): its row as first seen, then thoughts it stood,
    /// thoughts it was working (a turret that fired, a pump that drew) and
    /// the slime touching it summed over thoughts.
    pub built: Vec<(String, u32, u32, u64)>,
    /// Seconds in each posture, for the league's row, and changes.
    pub secs: [u32; 6],
    pub changes: u32,
    /// A posture forced until a game second (`force=` on a league branch,
    /// `strat/branch.rs`): the decision-level test plays an alternative
    /// to the rule's choice from one saved moment.
    forced: Option<(Posture, f32)>,
    /// Where the squad bunkers while falling back (`Plan::bunker`): the
    /// map's narrowest cut between the slime and what we hold, read once
    /// when the fall back starts; None stands at home as before.
    #[serde(default)]
    pub bunker: Option<(f32, f32)>,
    /// The bunker was read for this fall back (one map read each).
    #[serde(default)]
    bunker_read: bool,
    /// The game second of the distilled look-ahead's next pick
    /// (`Plan::distil`).
    #[serde(default)]
    distil_next: f32,
}

/// The reads, for the decision and the log line.
#[derive(Debug, Default)]
struct Read {
    mould: f32,
    /// Gross growth, walkers a second (change plus kills).
    grow: f32,
    /// Net change while out over the window, walkers a second (None: the
    /// squad was not out the whole window).
    net_out: Option<f32>,
    kill: f32,
    lost: f32,
    army: f32,
    kps: f32,
    /// Crystals worth a pump now, and pumps standing.
    sites: u32,
    pumps: u32,
    /// The most walkers pressing one pump, and the slime by home.
    pressed: u32,
    home_mass: u32,
    income: f32,
    /// The cheapest safe site's pump.
    pump_price: f32,
    bank: f32,
}

/// Think, if it is time: read, pick the posture, write the plan's dials
/// into `mm.plan`. Called by `strat_hand` each turn when `think` > 0.
pub(super) fn think(g: &Game<GpuWorld>, mm: &mut Memory, sense: &Sense, range: f32, m: (f32, f32)) {
    let t = g.time();
    let army = g.army() as u32;
    let lost = {
        let mind = &mut mm.mind;
        if mind.base.is_none() {
            mind.base = Some(mm.plan.clone());
            mind.landed = army;
            mind.since = t;
            mind.next = t;
        }
        (mind.landed + mm.bought).saturating_sub(army) as f32
    };
    if t < mm.mind.next {
        return;
    }
    mm.mind.next = t + EVERY;
    let out_now = mm.mind.posture_out();
    mm.mind.snaps.push(Snap { t, mould: g.mould as f32, killed: g.killed as f32, lost, income: g.income(), out: out_now, army: army as f32 });
    mm.mind.snaps.retain(|s| s.t >= t - 60.0);
    let r = read(g, mm, sense, range);
    let starved = r.pumps == 0 && g.bank < g.rules.soldier_cost;
    mm.mind.starved_since = if starved { mm.mind.starved_since.or(Some(t)) } else { None };
    // The slime round the squad, once a think (it was built twice).
    let near = grid(sense, range, m);
    // The danger net (`think=2`): this moment's chance the planet is won.
    if mm.mind.base.as_ref().is_some_and(|b| b.think >= 2) {
        if let Some(p) = danger(&r, &near, t) {
            mm.mind.pwin.push((t, p));
            mm.mind.pwin.retain(|x| x.0 >= t - 60.0);
        }
    }
    let (rule, why) = decide(g, mm, &r);
    let standing = g.buildings.iter().filter(|b| b.alive).count() as f32;
    let (rule, why) = learned(mm, rule, why, &r, standing, &near, t);
    let (pick, explored, prob) = explore(mm, rule, t);
    let why = if explored { "exploring" } else { why };
    distil(mm, rule, &r, standing, &near, t);
    // A forced posture (`force=`, a league branch) overrides the rule and
    // exploration until its time; an observation row logs it as the pick, beside the
    // rule's.
    let forced = mm.mind.forced.filter(|f| t < f.1).map(|f| f.0);
    let (pick, why) = forced.map_or((pick, why), |f| (f, "forced"));
    if logging() {
        let row = obs_row(g, mm, sense, range, m, &r, pick, (rule, explored, prob));
        mm.mind.obs.push(row);
        log_buildings(g, mm, sense, range, &r, pick);
    }
    let mind = &mut mm.mind;
    let i = Posture::ALL.iter().position(|&p| p == mind.posture).unwrap_or(0);
    mind.secs[i] += EVERY as u32;
    if pick != mind.posture {
        if pick == Posture::FallBack {
            mind.fell_from = r.army.max(mind.fell_from);
        }
        mind.bunker = None;
        mind.bunker_read = false;
        mind.posture = pick;
        mind.since = t;
        mind.changes += 1;
    }
    if std::env::var_os("THINK_LOG").is_some() || std::env::var_os("STRAT_DBG").is_some() {
        eprintln!(
            "THINK t {t:.0} {} ({why}) pwin {} mould {:.0} grow {:.1}/s net_out {} kill {:.1}/s kps {:.2} army {:.0} lost {:.2}/s pumps {}/{} sites pressed {} home {} income {:.1}/s bank {:.0}",
            pick.key(),
            mm.mind.pwin.last().filter(|x| x.0 == t).map_or("-".to_string(), |x| format!("{:.2}", x.1)),
            r.mould,
            r.grow,
            r.net_out.map_or("-".to_string(), |n| format!("{n:.1}")),
            r.kill,
            r.kps,
            r.army,
            r.lost,
            r.pumps,
            r.sites,
            r.pressed,
            r.home_mass,
            r.income,
            g.bank,
        );
    }
    dials(g, mm, pick, &r, sense, range);
}

impl Mind {
    /// Holds posture `p` until game second `until` (`forced`), from the
    /// next turn: the commander thinks then, not up to [`EVERY`] s later.
    pub(super) fn force(&mut self, p: Posture, until: f32) {
        self.forced = Some((p, until));
        self.next = 0.0;
    }

    fn posture_out(&self) -> bool {
        matches!(self.posture, Posture::Attack | Posture::Harvest | Posture::MopUp)
    }
}

fn read(g: &Game<GpuWorld>, mm: &mut Memory, sense: &Sense, range: f32) -> Read {
    let t = g.time();
    let s = &mm.mind.snaps;
    let now = *s.last().unwrap();
    let then = s.iter().find(|x| x.t >= t - WINDOW).copied().unwrap_or(now);
    let dt = (now.t - then.t).max(1.0);
    let kill = (now.killed - then.killed) / dt;
    let grow = ((now.mould - then.mould) / dt + kill).max(0.0);
    let window: Vec<&Snap> = s.iter().filter(|x| x.t >= t - WINDOW).collect();
    let all_out = window.len() >= 3 && window.iter().all(|x| x.out);
    let net_out = all_out.then_some((now.mould - then.mould) / dt);
    // Kills a soldier makes a second, learned: out from whole windows out,
    // and at home (the volley fires there too) as a floor until the squad
    // has been out. Smoke 11-29 (lavapipe): 3 a soldier at home on step 5
    // Fair seed 1, 9 out on step 7 Safe seed 1.
    let soldiers = window.iter().map(|x| x.army).sum::<f32>() / window.len().max(1) as f32;
    if soldiers >= 1.0 && window.len() >= 3 {
        let k = kill / soldiers;
        let slot = if all_out { &mut mm.mind.kps } else { &mut mm.mind.kps_home };
        *slot = Some(slot.map_or(k, |o| 0.7 * o + 0.3 * k));
    }
    let cs = g.world.crystals();
    let home = mm.home.unwrap_or(g.larder);
    let pumps = mm.pumps.len() as u32;
    let refused: Vec<usize> = mm.refused.iter().copied().chain(mm.eaten.iter().map(|e| e.0)).collect();
    let open: Vec<usize> = (1..cs.len())
        .filter(|&c| cs[c].1 > 0.0 && g.pump_on(c).is_none() && g.pump_flows(c) && !refused.contains(&c))
        .filter(|&c| g.world.walkers_in(cs[c].0, g.world.crystal_r(c) + 0.7 * range) < 30)
        .filter(|&c| dist(cs[c].0, home) < 5.0 * range)
        .collect();
    let sites = open.len() as u32;
    let pump_price = open.iter().map(|&c| g.build_price(Kind::Pump, cs[c].0)).fold(f32::INFINITY, f32::min);
    let pressed = mm.pumps.iter().map(|(c, _)| sense.mass_near(cs[*c].0, g.world.crystal_r(*c) + range)).max().unwrap_or(0);
    Read {
        mould: now.mould,
        grow,
        net_out,
        kill,
        lost: (now.lost - then.lost) / dt,
        army: now.army,
        kps: mm.mind.kps.unwrap_or_else(|| mm.mind.kps_home.map_or(PRIOR_KPS, |h| (1.3 * h).max(PRIOR_KPS))),
        sites,
        pumps,
        pressed,
        home_mass: sense.mass_near(home, 1.5 * range),
        income: (now.income - then.income) / dt,
        pump_price,
        bank: g.bank,
    }
}

fn decide(g: &Game<GpuWorld>, mm: &Memory, r: &Read) -> (Posture, &'static str) {
    let t = g.time();
    let mind = &mm.mind;
    let cur = mind.posture;
    let held = t - mind.since;
    // Nearly gone: sweep.
    let small = (mm.start * 0.03).max(1500.0);
    if r.mould < small {
        return (Posture::MopUp, "slime nearly gone");
    }
    let pl = &mm.plan;
    // **Push the small slime** (`Plan::pushsmall`, 12-27, Direction from
    // Squad's Fair 7-11 replays, sweep 52078221650): seven of the losses
    // (7 Fair seeds 1, 3, 6-8, 8 seed 1, 11 seed 1) bled out the same way:
    // every pump gone, the bank under a soldier, the squad standing back or
    // home at low hp beside a small slime until a Pinwheel or Hunter
    // finished it. Starved a minute (`PUSH_STUCK`), waiting only lets the
    // slime grow, so a slime the squad's strike could kill in `pushsmall`
    // seconds (kills a soldier makes a second, times the army) is attacked
    // with what is left, bleeding or not.
    //
    // First try (arms 52116223133, `Reports/dead-ends.md`): small as 0.4
    // of the landing size, on any posture, fired in the Sporer's first
    // minute (it falls under 0.4 by itself) and lost those games sooner.
    let stuck = mind.starved_since.is_some_and(|s0| t - s0 >= PUSH_STUCK);
    if pl.pushsmall > 0.0 && stuck && r.army >= 1.0 && r.mould <= pl.pushsmall * r.kps * r.army {
        return (Posture::Attack, "push the small slime");
    }
    // Bleeding: a fifth of the squad lost inside 20 s, or nothing left out.
    let bleed = r.lost * 20.0 >= (pl.bleed * r.army).max(3.0);
    if bleed && cur != Posture::FallBack {
        return (Posture::FallBack, "losing soldiers fast");
    }
    if cur == Posture::FallBack {
        // Back out when rebuilt, or when there is no money to rebuild with.
        let rebuilt = r.army >= (pl.rebuilt * mind.fell_from).max(6.0);
        let broke = g.bank < g.rules.soldier_cost && r.income < 1.0;
        if held < DWELL || (!rebuilt && !broke) {
            return (Posture::FallBack, "rebuilding");
        }
    }
    // Storm first (`Plan::stormfirst`): out after the origin once the
    // storm's trigger holds, whatever the other rules say.
    if super::storm_first(g, pl, mm.start) {
        return (Posture::Attack, "storm the origin");
    }
    let strike = r.kps * r.army;
    // `Plan::press` (0: `EDGE`).
    let edge = if mm.plan.press > 0.0 { mm.plan.press } else { EDGE };
    // `Plan::minarmy` (0: 6 here, 8 losing ground).
    let least = |was: f32| if pl.minarmy > 0 { pl.minarmy as f32 } else { was };
    let wins = strike > edge * r.grow && r.army >= least(6.0);
    if cur == Posture::Attack {
        // The danger net (`think=2`): the chance of a win fell a tenth or
        // more over the last 30 s of attacking, so stop. On the commander's
        // first curve (b292a960) the games it lost spent 13,300 s attacking
        // against 5,600 harvesting, the next most.
        let was = mind.pwin.iter().find(|x| x.0 >= t - WINDOW).map(|x| x.1);
        if let (Some(&(_, now)), Some(was)) = (mind.pwin.last(), was) {
            if held >= DWELL && now < was - 0.1 {
                return (if r.sites > 0 { Posture::Expand } else { Posture::Harvest }, "danger net: chances falling");
            }
        }
        // Out long enough to know: the slime still grows, so stop.
        if let Some(n) = r.net_out {
            if n > 0.01 * r.mould / WINDOW && held >= DWELL {
                return (if r.sites > 0 { Posture::Expand } else { Posture::Harvest }, "attack not gaining");
            }
        }
        return (Posture::Attack, "attack gaining");
    }
    let settled = held >= DWELL || cur == Posture::FallBack;
    if !settled {
        return (cur, "holding");
    }
    if wins {
        return (Posture::Attack, "kill rate beats growth");
    }
    // Losing ground: a minute or more home or harvesting while the slime
    // grew a quarter, with a squad to send. Waiting only lets it grow
    // more, so go at the crystals it feeds on (`starve`). Smoke 11-29,
    // step 5 Fair seed 1: fortifying from 0:20, the slime went 42,000 to
    // 67,000 by 2:50 while 31 soldiers stood at a pump killing 30 a second.
    // Read over the last minute, whatever the postures in it (a change of
    // posture reset the clock until the second smoke, so it never fired).
    let minute_ago = mind.snaps.first().filter(|s| s.t <= t - 50.0).map(|s| s.mould);
    if minute_ago.is_some_and(|m0| r.mould > pl.lose * m0) && r.army >= least(8.0) {
        return (Posture::Attack, "losing ground, go at its crystals");
    }
    // Pressing: more slime on a pump than the squad could clear (`per`'s
    // 200 walkers a soldier, a quarter of it).
    if r.pumps > 0 && r.pressed as f32 > 50.0 * r.army.max(4.0) {
        return (Posture::Fortify, "slime on a pump");
    }
    // A pump the bank can pay for inside 30 s. Smoke 11-29, step 5 Fair
    // seed 1: "safe crystals to pump" held 33 soldiers home from 3:35 to
    // 5:20 on 7 food a second, the bank never reaching a pump's price.
    let affordable = g.bank + 30.0 * r.income >= r.pump_price;
    if r.sites > 0 && r.pumps < MOST_PUMPS && affordable {
        return (Posture::Expand, "safe crystals to pump");
    }
    if r.pumps > 0 && r.income > 5.0 && r.home_mass < 60 && r.army < pl.homearmy as f32 {
        // Pumps paying, nothing pressing: build the army at home.
        return (Posture::Expand, "pumps paying, building the army");
    }
    (Posture::Harvest, "nothing safe to pump")
}

/// The plan's dials for a posture.
fn dials(g: &Game<GpuWorld>, mm: &mut Memory, pk: Posture, r: &Read, sense: &Sense, range: f32) {
    let mut p = mm.mind.base.clone().unwrap_or_default();
    p.think = 1;
    p.grow = 0.0;
    p.regroup = 0;
    p.spare = 0;
    p.guard_first = true;
    let pumps = r.pumps;
    match pk {
        Posture::Expand => {
            // One more pump a thought, so soldiers come between them.
            p.pumps = (pumps + r.sites.min(1)).min(MOST_PUMPS);
            p.up = 1;
            // Guard by how hard the slime leans on home and how fast it
            // grows (the owner's step 6 win: 9 soldiers before the pumps).
            p.hold = (4 + r.home_mass / 40 + (r.grow / 10.0) as u32).min(20);
            // A big squad does not stand at home: it takes crystals and
            // pumps them (`more`), draining as it goes.
            if r.army >= mm.plan.homearmy as f32 {
                p.go = 0;
                p.more = 2;
            } else {
                p.go = 999;
                p.more = 0;
            }
            p.take = 0;
        }
        Posture::Fortify => {
            // Its defences first (`guard_first`), then one more safe pump.
            p.pumps = (pumps + r.sites.min(1)).min(MOST_PUMPS);
            p.guard = pumps.max(1);
            p.turrets = p.turrets.max(2);
            p.walls = p.walls.max(1);
            p.hold = (6 + r.pressed / 40).min(30);
            // Stand at the pump pressed most (`Mind::post`), not home.
            p.go = 999;
            p.more = 0;
        }
        Posture::Harvest => {
            p.pumps = pumps;
            p.go = 0;
            p.take = 0;
            p.more = 2;
            p.hold = 4;
        }
        Posture::Attack => {
            p.pumps = pumps;
            p.go = 0;
            p.take = 1;
            p.starve = 6;
            p.defend = true;
            p.hold = p.cap;
            p.guard = pumps;
        }
        Posture::FallBack => {
            p.pumps = pumps;
            p.go = 999;
            p.hold = p.cap;
        }
        Posture::MopUp => {
            p.pumps = pumps;
            p.go = 0;
            p.take = 1;
            p.mop = p.mop.max(2000);
            p.hold = p.cap;
        }
    }
    let cs = g.world.crystals();
    if pk == Posture::FallBack && p.bunker > 0 && !mm.mind.bunker_read {
        mm.mind.bunker = bunker(g, sense, range, p.per * g.alive() as f32);
        mm.mind.bunker_read = true;
    }
    mm.mind.post = match pk {
        Posture::Fortify => mm.pumps.iter().map(|(c, _)| *c).max_by_key(|&c| sense.mass_near(cs[c].0, g.world.crystal_r(c) + 1.0)).map(|c| cs[c].0),
        Posture::FallBack => mm.mind.bunker,
        _ => None,
    };
    // Pumps placed before `guard` rose have no defences: give them some.
    if p.guard > 0 && (p.turrets > 0 || p.walls > 0) {
        let to = sense.middle().unwrap_or(g.world.crystals()[0].0);
        let need: Vec<usize> = mm.pumps.iter().take(p.guard as usize).enumerate().filter(|(_, (_, s))| s.is_empty()).map(|(i, _)| i).collect();
        for i in need {
            let c = mm.pumps[i].0;
            mm.pumps[i].1 = defences(g, &p, c, to);
        }
    }
    mm.plan = p;
}

/// **Bunker** (`Plan::bunker`, 12-01, the owner's notes on the films:
/// "They are not going to a defendable location to bunker down"): falling
/// back, the squad stands at the narrowest walk between the slime and
/// home and our crystals (the map's min-cut, `map::plan` with no budget),
/// half a range on home's side of it, so the slime meets it a few
/// soldiers wide. None (home, as before) when there is no cut, or it is
/// more than `BUNKER_FAR` ranges from home, or slime holds it (over half
/// of `most`, what the squad takes: `per` walkers a soldier).
fn bunker(g: &Game<GpuWorld>, sense: &Sense, range: f32, most: f32) -> Option<(f32, f32)> {
    let m = super::map::read(g, sense);
    let ch = super::map::plan(g, &m, f32::MAX / 4.0)?;
    let home = g.world.crystals()[0].0;
    let at = ch.door.map(|d| d.0).or_else(|| {
        let n = ch.pieces.len() as f32;
        (n > 0.0).then(|| {
            let s = ch.pieces.iter().fold((0.0, 0.0), |s, &(a, b)| (s.0 + a.0 + b.0, s.1 + a.1 + b.1));
            (s.0 / (2.0 * n), s.1 / (2.0 * n))
        })
    })?;
    let d = dist(at, home);
    if d > BUNKER_FAR * range {
        return None;
    }
    let back = (0.5 * range).min(d);
    let to = if d > 0.0 { (at.0 + (home.0 - at.0) / d * back, at.1 + (home.1 - at.1) / d * back) } else { at };
    // Slime already on the stand, more than half what the squad takes:
    // the cut is lost, home it is.
    let (ground, mass) = (g.ground(to.0, to.1), sense.mass_near(to, 0.5 * range) as f32);
    let ok = ground && mass < 0.5 * most;
    if std::env::var_os("STRAT_DBG").is_some() {
        eprintln!("BUNKER t {:.0} cut {} cells at ({:.0},{:.0}), stand ({:.0},{:.0}) {:.1} ranges from home, ground {ground} slime {mass:.0} of {most:.0}, ok {ok}", g.time(), ch.cells, at.0, at.1, to.0, to.1, d / range);
    }
    ok.then_some(to)
}

/// The farthest from home a bunker is taken, in gun ranges.
const BUNKER_FAR: f32 = 6.0;

/// **Observations for the danger net** (11-29, road map step 2, the
/// owner's "Do you have a path to get to phase 3?"): with `LARDER_OBS=DIR`
/// each thought keeps one row of what the commander read, and the league
/// writes a game's rows with its outcome to DIR (`league::play`). The grid
/// reuses the slime squares the turn already read (`Sense`): no new GPU
/// read (an extra one changed a planet 2 result once).
pub(super) fn logging() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARDER_OBS").is_some())
}

/// Squares across the grid round the squad, and each square's side in gun
/// ranges.
pub(super) const GRID: usize = 7;
pub(super) const CELL: f32 = 0.5;

/// The columns of a row, for the file's header.
pub(super) fn obs_header() -> String {
    let mut h = vec!["t", "mould", "grow", "net_out", "kill", "lost", "army", "kps", "sites", "pumps", "pressed", "home_mass", "income", "bank", "posture", "rule", "explored", "prob", "standing"].into_iter().map(String::from).collect::<Vec<_>>();
    for y in 0..GRID {
        for x in 0..GRID {
            h.push(format!("g{y}{x}"));
        }
    }
    h.extend(FOOD_RACE.map(String::from));
    h.join(",")
}

/// The food race's columns, after the grid (12-02, the audit of the bot's
/// training labels, Scott: "Winning games is way too high level"): a
/// posture is to be scored by what it did to the food on both sides over
/// 30-60 s, not by the planet's outcome. Our food got so far
/// (`Ledger::got_all`); the charge and the crystals the slime holds, and
/// the walkers its held food could keep (`Ceiling`: the springs' flow,
/// spring x held, over one walker's upkeep; 0 with the counted ceiling),
/// which on the food-sized slime sets how far it can regrow; and every
/// soldier's health over a soldier's full, summed. Lavapipe, step 7 Fair
/// seed 1, run plan: at 30 s our food 493, the slime holding 26 crystals
/// (3.2M charge, food for 609k walkers against its 33k), soldiers 7.0 of 8.
const FOOD_RACE: [&str; 5] = ["food_got", "slime_held", "slime_holds", "slime_feeds", "soldier_eq"];

#[allow(clippy::too_many_arguments)]
fn obs_row(g: &Game<GpuWorld>, _mm: &Memory, sense: &Sense, range: f32, m: (f32, f32), r: &Read, pick: Posture, how: (Posture, bool, f32)) -> String {
    let at = |q: Posture| Posture::ALL.iter().position(|&x| x == q).unwrap_or(0);
    let p = at(pick);
    let mut v = vec![
        format!("{:.0}", g.time()),
        format!("{:.0}", r.mould),
        format!("{:.1}", r.grow),
        r.net_out.map_or("".to_string(), |n| format!("{n:.1}")),
        format!("{:.1}", r.kill),
        format!("{:.3}", r.lost),
        format!("{:.0}", r.army),
        format!("{:.2}", r.kps),
        r.sites.to_string(),
        r.pumps.to_string(),
        r.pressed.to_string(),
        r.home_mass.to_string(),
        format!("{:.1}", r.income),
        format!("{:.0}", g.bank),
        p.to_string(),
        at(how.0).to_string(),
        u8::from(how.1).to_string(),
        format!("{:.3}", how.2),
        g.buildings.iter().filter(|b| b.alive).count().to_string(),
    ];
    v.extend(grid(sense, range, m).iter().map(|n| n.to_string()));
    let c = &g.ceiling;
    let feeds = if c.upkeep > 0.0 { c.spring * c.held / c.upkeep as f64 } else { 0.0 };
    let full = g.rules.hp.max(1.0);
    let eq: f32 = g.soldiers.iter().filter(|s| s.alive).map(|s| s.hp.max(0.0) / full).sum();
    v.extend([format!("{:.0}", g.ledger.got_all()), format!("{:.1}", c.held), c.holds.to_string(), format!("{feeds:.0}"), format!("{eq:.2}")]);
    v.join(",")
}

/// **Exploration** (`Plan::explore`, 11-30): on a settled thought (the
/// posture held `DWELL`), with chance `explore`, a posture other than mop
/// up drawn evenly in place of the rule's; returns the posture taken,
/// whether it was drawn, and the chance this policy had of taking it, so
/// a learner can weigh each logged choice. Drawn from a hash of the plan,
/// the clock, the changes so far and the slime at the landing: a game
/// replays the same. 12-02: without the landing's slime every game drew
/// the same posture at the same second (97% of explore3's pairs of games
/// at one second matched; all 96 drew Fortify at 50 s), so a posture's
/// effect could not be told from the game's clock.
fn explore(mm: &Memory, rule: Posture, t: f32) -> (Posture, bool, f32) {
    let e = mm.mind.base.as_ref().map_or(0.0, |b| b.explore);
    let settled = t - mm.mind.since >= DWELL;
    if e <= 0.0 || !settled || rule == Posture::MopUp {
        return (rule, false, 1.0);
    }
    const OPTS: [Posture; 5] = [Posture::Expand, Posture::Fortify, Posture::Harvest, Posture::Attack, Posture::FallBack];
    let k = OPTS.len() as f32;
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&mm.spec, t.to_bits(), mm.mind.changes, mm.start.to_bits()).hash(&mut h);
    let h = h.finish();
    let u = (h % 1_000_000) as f32 / 1_000_000.0;
    let draw = OPTS[((h / 1_000_000) % OPTS.len() as u64) as usize];
    let p_of = |q: Posture| e / k + if q == rule { 1.0 - e } else { 0.0 };
    if u < e {
        (draw, true, p_of(draw))
    } else {
        (rule, false, p_of(rule))
    }
}

/// **Learned postures** (`Plan::learn`, 11-30): on a settled thought (as
/// `explore`'s: held `DWELL`, the rule not mopping up) the posture the
/// value model rates best, when it beats the rule's by `learn`. The model
/// (`research/posture-value/fit.py`) is a ridge fit per posture of the
/// slime's log change over the next minute on the explore arm's randomly
/// drawn postures (curve 9765c835, 216 games); on each held-out seed its
/// pick beat the rule's (+0.47 vs +0.43, +0.34 vs +0.24, +0.33 vs +0.32),
/// mostly by attacking more. The observation row logs the result as the
/// rule's pick, so a later explore run measures the learned policy.
fn learned(mm: &Memory, rule: Posture, why: &'static str, r: &Read, standing: f32, grid: &[u32], t: f32) -> (Posture, &'static str) {
    let margin = mm.mind.base.as_ref().map_or(0.0, |b| b.learn);
    let settled = t - mm.mind.since >= DWELL;
    if margin <= 0.0 || !settled || rule == Posture::MopUp {
        return (rule, why);
    }
    let Some(v) = values(r, standing, grid, t) else { return (rule, why) };
    let at = |q: Posture| Posture::ALL.iter().position(|&x| x == q).unwrap_or(0);
    let (best, top) = v.iter().enumerate().fold((0, f32::MIN), |b, (i, &x)| if x > b.1 { (i, x) } else { b });
    if top > v[at(rule)] + margin {
        (Posture::ALL[best], "learned: rates higher")
    } else {
        (rule, why)
    }
}

/// The distilled look-ahead's first pick and the seconds between picks
/// (`Plan::distil`): the look-ahead's own (`league/saves.rs`'s
/// `AHEAD_FIRST`, `ahead=30`), so the model is played as it was fitted.
const DISTIL_FIRST: f32 = 10.0;
const DISTIL_EVERY: f32 = 30.0;

/// **The look-ahead distilled** (`Plan::distil`, 12-09): every
/// `DISTIL_EVERY` seconds, hold the posture the model of the look-ahead's
/// picks rates best for the next `DISTIL_EVERY` seconds when it rates over
/// the margin above the plan's own choice (the model's units: the gain
/// over the plan's branch), else leave the plan to choose. Held as a
/// forced posture (`Mind::forced`, as a league branch's), so the
/// observation row logs it as the pick beside the rule's. Not while
/// mopping up, which the look-ahead's alternatives never played.
///
/// The model (`research/drills/ahead_fit.py`): obs1 (3b98d710, steps 5-6
/// Fair and Hard, seeds 7-12, 1800 s, 22 look-ahead games, 664 choices),
/// a ridge per posture on `fit.py`'s features. Held out by game it gained
/// +0.018 a choice over the plan (19 games better, 3 worse); the best
/// fixed posture +0.018 (17/5), the best by game time +0.028 (19/3), the
/// look-ahead itself +0.113. Its picks: attack 39%, harvest 29%, the plan
/// 25%. The learned mover's lesson (12-02): a drill's one move is not a
/// move every 10 s, so the rhythm is the look-ahead's.
fn distil(mm: &mut Memory, rule: Posture, r: &Read, standing: f32, grid: &[u32], t: f32) {
    let margin = mm.mind.base.as_ref().map_or(0.0, |b| b.distil);
    if margin <= 0.0 || t < mm.mind.distil_next.max(DISTIL_FIRST) {
        return;
    }
    mm.mind.distil_next = t + DISTIL_EVERY;
    let v = if rule == Posture::MopUp { None } else { distil_model().and_then(|m| values_of(m, r, standing, grid, t)) };
    let best = v.map(|v| v.iter().enumerate().fold((0, f32::MIN), |b, (i, &x)| if x > b.1 { (i, x) } else { b }));
    mm.mind.forced = best.filter(|b| b.1 > margin).map(|(i, _)| (Posture::ALL[i], t + DISTIL_EVERY));
}

fn distil_model() -> Option<&'static Values> {
    static M: std::sync::OnceLock<Option<Values>> = std::sync::OnceLock::new();
    M.get_or_init(|| parse_values(include_str!("../../../../research/drills/distil-weights.txt"))).as_ref()
}

/// The posture model's weights: feature means and spreads, then one line
/// a posture (Expand, Fortify, Harvest, Attack, FallBack), its weights and
/// a bias.
type Values = (Vec<f32>, Vec<f32>, Vec<Vec<f32>>);

fn values_model() -> Option<&'static Values> {
    static M: std::sync::OnceLock<Option<Values>> = std::sync::OnceLock::new();
    M.get_or_init(|| parse_values(include_str!("../../../../research/posture-value/weights.txt"))).as_ref()
}

/// A posture model's text (`Values`): seven lines of numbers.
fn parse_values(text: &str) -> Option<Values> {
    let mut l: Vec<Vec<f32>> = text.lines().map(|l| l.split_whitespace().filter_map(|x| x.parse().ok()).collect()).collect();
    if l.len() != 7 {
        return None;
    }
    let w = l.split_off(2);
    let (mu, sd) = (l[0].clone(), l[1].clone());
    (mu.len() == sd.len() && w.iter().all(|w| w.len() == mu.len() + 1)).then_some((mu, sd, w))
}

/// Each of the five postures' value from here, or None without weights.
/// The inputs follow `fit.py`'s `feats` exactly.
fn values(r: &Read, standing: f32, grid: &[u32], t: f32) -> Option<[f32; 5]> {
    values_of(values_model()?, r, standing, grid, t)
}

/// `values` with model `m`.
fn values_of(m: &Values, r: &Read, standing: f32, grid: &[u32], t: f32) -> Option<[f32; 5]> {
    let (mu, sd, w) = m;
    let slog = |v: f32| v.signum() * v.abs().ln_1p();
    let mut x = vec![t / 600.0];
    for v in [r.mould, r.grow, r.kill, r.army, r.kps, r.sites as f32, r.pumps as f32, r.pressed as f32, r.home_mass as f32, r.income, r.bank, standing] {
        x.push(slog(v));
    }
    x.push(r.lost);
    let sum = |i: &mut dyn Iterator<Item = u32>| (i.map(|v| v as f32).sum::<f32>()).ln_1p();
    x.push(sum(&mut grid.iter().copied()));
    x.push(sum(&mut [16, 17, 18, 23, 24, 25, 30, 31, 32].iter().filter_map(|&i| grid.get(i).copied())));
    if x.len() != mu.len() {
        return None;
    }
    let z: Vec<f32> = x.iter().zip(mu).zip(sd).map(|((v, m), s)| (v - m) / s).collect();
    let mut out = [0.0; 5];
    for (o, w) in out.iter_mut().zip(w) {
        *o = w[z.len()] + z.iter().zip(w).map(|(a, b)| a * b).sum::<f32>();
    }
    Some(out)
}

/// The columns of a building row as first seen (`log_buildings`); the
/// league adds its fate (`league::play`).
pub(super) fn bld_header() -> String {
    let mut h = vec!["i", "kind", "t", "posture", "d_crystal", "d_pump", "d_home", "d_mid", "between", "open_near", "open_far", "len", "bank", "army", "mould", "income"]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
    for y in 0..BGRID {
        for x in 0..BGRID {
            h.push(format!("b{y}{x}"));
        }
    }
    h.extend(["stood", "working", "touch"].map(String::from));
    h.join(",")
}

/// Squares across the grid round a building.
const BGRID: usize = 5;

/// **Building rows** (11-30, the owner's "how does it decide where to
/// build the walls?"): the bot's defences are a fixed template
/// (`strat::defences`); a net that ranks candidate spots needs each
/// building's place and what came of it. Each thought notes buildings new
/// since the last (where they stand against crystals, pumps, home and the
/// slime, the open ground round them, a 5x5 slime grid from the squares the
/// turn already read) and counts how the standing ones fare. Distances are
/// in gun ranges, so maps of any scale compare.
fn log_buildings(g: &Game<GpuWorld>, mm: &mut Memory, sense: &Sense, range: f32, r: &Read, pick: Posture) {
    let range = range.max(1.0);
    let home = mm.home.unwrap_or(g.larder);
    let mid = sense.middle();
    let cs = g.world.crystals();
    let p = Posture::ALL.iter().position(|&x| x == pick).unwrap_or(0);
    for (i, b) in g.buildings.iter().enumerate() {
        if i == mm.mind.built.len() {
            let at = b.at;
            let d_crystal = (0..cs.len()).map(|c| (dist(at, cs[c].0) - g.world.crystal_r(c)).max(0.0)).fold(f32::INFINITY, f32::min);
            let d_pump = g
                .buildings
                .iter()
                .enumerate()
                .filter(|&(j, o)| j != i && o.alive && o.kind == Kind::Pump)
                .map(|(_, o)| dist(at, o.at))
                .fold(f32::INFINITY, f32::min);
            // +1: the spot lies straight between home and the slime's
            // middle; -1: behind home.
            let between = mid.map_or(0.0, |m| {
                let (ax, ay) = (at.0 - home.0, at.1 - home.1);
                let (bx, by) = (m.0 - at.0, m.1 - at.1);
                let n = (ax.hypot(ay) * bx.hypot(by)).max(1e-3);
                (ax * bx + ay * by) / n
            });
            let open = |rad: f32| {
                (0..8)
                    .filter(|k| {
                        let a = *k as f32 / 8.0 * std::f32::consts::TAU;
                        g.ground(at.0 + rad * a.cos(), at.1 + rad * a.sin())
                    })
                    .count()
            };
            let len = match b.kind {
                Kind::Wall { to } => dist(at, to) / range,
                _ => 0.0,
            };
            let fin = |x: f32| if x.is_finite() { format!("{:.2}", x / range) } else { String::new() };
            let mut v = vec![
                i.to_string(),
                b.kind.name().replace(' ', "_"),
                format!("{:.0}", g.time()),
                p.to_string(),
                fin(d_crystal),
                fin(d_pump),
                fin(dist(at, home)),
                mid.map_or(String::new(), |m| fin(dist(at, m))),
                format!("{between:.2}"),
                open(0.5 * range).to_string(),
                open(range).to_string(),
                format!("{len:.2}"),
                format!("{:.0}", g.bank),
                format!("{:.0}", r.army),
                format!("{:.0}", r.mould),
                format!("{:.1}", r.income),
            ];
            let cell = CELL * range;
            let half = (BGRID as f32 - 1.0) / 2.0;
            for y in 0..BGRID {
                for x in 0..BGRID {
                    let q = (at.0 + (x as f32 - half) * cell, at.1 + (y as f32 - half) * cell);
                    v.push(sense.mass_near(q, 0.5 * cell).to_string());
                }
            }
            mm.mind.built.push((v.join(","), 0, 0, 0));
        }
        let e = &mut mm.mind.built[i];
        if b.alive {
            e.1 += 1;
            e.2 += u32::from(b.working);
            e.3 += u64::from(b.touching);
        }
    }
}

/// Slime round the squad: `GRID` x `GRID` squares of `CELL` gun ranges,
/// row by row, from the squares the turn already read.
pub(super) fn grid(sense: &Sense, range: f32, m: (f32, f32)) -> Vec<u32> {
    let cell = CELL * range;
    let half = (GRID as f32 - 1.0) / 2.0;
    let mut v = Vec::with_capacity(GRID * GRID);
    for y in 0..GRID {
        for x in 0..GRID {
            let at = (m.0 + (x as f32 - half) * cell, m.1 + (y as f32 - half) * cell);
            v.push(sense.mass_near(at, 0.5 * cell));
        }
    }
    v
}

/// **The danger net** (11-29, road map step 4): a 64-input, one hidden
/// layer net trained by `research/danger-net/train.py` on the commander's
/// observations (`LARDER_OBS`) from the owner's PC (job 9f54e493: 174
/// games, 21,574 rows, steps 1-12, every pip, seeds 1-6). Held out a seed
/// at a time it scored a log loss of 0.30 to 0.41 against the base rate's
/// 0.50 to 0.69; the commander's own fight sum (kills a soldier x soldiers
/// / growth) scored the same as the base rate, so it told nothing. With
/// the posture as an input the net always chose mop up (which only comes
/// once the slime is nearly gone), so it is a value of the state only.
struct Net {
    mu: Vec<f32>,
    sd: Vec<f32>,
    w1: Vec<f32>,
    b1: Vec<f32>,
    w2: Vec<f32>,
    b2: f32,
}

fn net() -> Option<&'static Net> {
    static NET: std::sync::OnceLock<Option<Net>> = std::sync::OnceLock::new();
    NET.get_or_init(|| {
        let text = include_str!("../../../../research/danger-net/weights.txt");
        let mut lines = text.lines();
        let mut nums = || -> Option<Vec<f32>> { lines.next().map(|l| l.split_whitespace().filter_map(|x| x.parse().ok()).collect()) };
        let mu = nums()?;
        let sd = nums()?;
        let s1 = nums()?;
        let w1 = nums()?;
        let b1 = nums()?;
        let _s2 = nums()?;
        let w2 = nums()?;
        let b2 = *nums()?.first()?;
        let (d, h) = (*s1.first()? as usize, *s1.get(1)? as usize);
        (mu.len() == d && sd.len() == d && w1.len() == d * h && b1.len() == h && w2.len() == h).then_some(Net { mu, sd, w1, b1, w2, b2 })
    })
    .as_ref()
}

/// The chance this planet is won from here, or None without weights. The
/// inputs follow `train.py`'s `features` exactly: signed log of every
/// count and rate, game minutes / 10, and log of each grid square.
fn danger(r: &Read, grid: &[u32], t: f32) -> Option<f32> {
    let n = net()?;
    let slog = |v: f32| v.signum() * v.abs().ln_1p();
    let mut x = vec![
        t / 600.0,
        slog(r.mould),
        slog(r.grow),
        slog(r.net_out.unwrap_or(0.0)),
        slog(r.kill),
        r.lost,
        slog(r.army),
        r.kps,
        slog(r.sites as f32),
        slog(r.pumps as f32),
        slog(r.pressed as f32),
        slog(r.home_mass as f32),
        slog(r.income),
        0.0,
        if r.net_out.is_some() { 1.0 } else { 0.0 },
    ];
    x[13] = slog(r.bank);
    x.extend(grid.iter().map(|&v| (v as f32).ln_1p()));
    if x.len() != n.mu.len() {
        return None;
    }
    let h = n.b1.len();
    let z: Vec<f32> = x.iter().zip(&n.mu).zip(&n.sd).map(|((v, m), s)| (v - m) / s).collect();
    let mut out = n.b2;
    for j in 0..h {
        let a = n.b1[j] + z.iter().enumerate().map(|(i, v)| v * n.w1[i * h + j]).sum::<f32>();
        out += a.max(0.0) * n.w2[j];
    }
    Some(1.0 / (1.0 + (-out).exp()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's net gives what `train.py` gives for the same row (step 5
    /// Fair seed 6 at 6:45, job 9f54e493: 0.6448 in numpy).
    #[test]
    fn danger_matches_the_trainer() {
        let r = Read { mould: 19190.0, grow: 98.8, net_out: None, kill: 74.9, lost: 0.133, army: 17.0, kps: 3.91, sites: 2, pumps: 1, pressed: 0, home_mass: 47, income: 47.1, pump_price: 0.0, bank: 565.0 };
        let grid = [0, 0, 0, 0, 4, 28, 15, 0, 0, 0, 0, 14, 15, 18, 0, 0, 0, 2, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let p = danger(&r, &grid, 405.0).expect("weights load");
        assert!((p - 0.6448).abs() < 2e-3, "{p}");
    }

    /// The game's posture values are `fit.py`'s for the same row (curve
    /// 9765c835, step 6 Fair seed 1 at 0:20, the first explored thought).
    #[test]
    fn posture_values_match_the_fit() {
        let r = Read { mould: 51876.0, grow: 81.8, net_out: None, kill: 63.2, lost: 0.0, army: 7.0, kps: 8.28, sites: 7, pumps: 1, pressed: 66, home_mass: 66, income: 14.4, pump_price: 0.0, bank: 259.0 };
        let grid = [16, 6, 1, 0, 0, 0, 0, 5, 38, 3, 0, 0, 0, 0, 1, 20, 5, 2, 0, 0, 0, 1, 3, 4, 1, 0, 0, 0, 0, 1, 4, 1, 0, 0, 0, 0, 1, 4, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0];
        let v = values(&r, 4.0, &grid, 20.0).expect("weights load");
        for (got, want) in v.iter().zip([-0.00225, 0.11962, 0.18227, 0.41115, -0.10978]) {
            assert!((got - want).abs() < 1e-3, "{v:?}");
        }
    }

    /// The distilled look-ahead's values are `ahead_fit.py`'s for the same
    /// row (obs1 3b98d710, step 5 Hard seed 8 at 1:35, the row before the
    /// choice at 1:40).
    #[test]
    fn distilled_values_match_the_fit() {
        let r = Read { mould: 108644.0, grow: 395.3, net_out: None, kill: 135.0, lost: 0.0, army: 19.0, kps: 8.82, sites: 4, pumps: 0, pressed: 0, home_mass: 955, income: 60.0, pump_price: 0.0, bank: 150.0 };
        let grid = [21, 12, 25, 1, 240, 2, 5, 532, 2, 52, 0, 11, 6, 1, 724, 3, 6, 0, 0, 16, 1, 436, 0, 0, 1, 7, 85, 16, 161, 0, 1, 19, 47, 40, 7, 58, 33, 9, 56, 284, 33, 1, 0, 0, 0, 62, 570, 11, 0];
        let v = values_of(distil_model().expect("weights load"), &r, 0.0, &grid, 95.0).expect("features match");
        for (got, want) in v.iter().zip([-0.01603, -0.11648, 0.07775, -0.01069, -0.04899]) {
            assert!((got - want).abs() < 1e-3, "{v:?}");
        }
    }
}
