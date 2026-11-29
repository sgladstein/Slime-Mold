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
/// Walkers a soldier kills a second, out, before the game has shown it.
const PRIOR_KPS: f32 = 3.0;
/// How much the squad's kill rate must beat the slime's growth to attack.
const EDGE: f32 = 1.5;
/// Pumps the commander will stand at once.
const MOST_PUMPS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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

#[derive(Clone, Copy, Default)]
struct Snap {
    t: f32,
    mould: f32,
    killed: f32,
    lost: f32,
    income: f32,
    out: bool,
    army: f32,
}

/// What the commander remembers across thoughts.
#[derive(Default)]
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
    /// The plan as given: the dials the commander leaves alone.
    base: Option<Plan>,
    /// Soldiers at the first thought (the landing's), for losses.
    landed: u32,
    /// Where the squad stands guard while fortifying: the pump pressed most.
    pub post: Option<(f32, f32)>,
    /// The observation rows (`LARDER_OBS`), one a thought.
    pub obs: Vec<String>,
    /// Seconds in each posture, for the league's row, and changes.
    pub secs: [u32; 6],
    pub changes: u32,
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
    let (pick, why) = decide(g, mm, &r);
    if logging() {
        let row = obs_row(g, mm, sense, range, m, &r, pick);
        mm.mind.obs.push(row);
    }
    let mind = &mut mm.mind;
    let i = Posture::ALL.iter().position(|&p| p == mind.posture).unwrap_or(0);
    mind.secs[i] += EVERY as u32;
    if pick != mind.posture {
        if pick == Posture::FallBack {
            mind.fell_from = r.army.max(mind.fell_from);
        }
        mind.posture = pick;
        mind.since = t;
        mind.changes += 1;
    }
    if std::env::var_os("THINK_LOG").is_some() || std::env::var_os("STRAT_DBG").is_some() {
        eprintln!(
            "THINK t {t:.0} {} ({why}) mould {:.0} grow {:.1}/s net_out {} kill {:.1}/s kps {:.2} army {:.0} lost {:.2}/s pumps {}/{} sites pressed {} home {} income {:.1}/s bank {:.0}",
            pick.key(),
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
    dials(g, mm, pick, &r, sense);
}

impl Mind {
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
    // Bleeding: a fifth of the squad lost inside 20 s, or nothing left out.
    let bleed = r.lost * 20.0 >= (0.2 * r.army).max(3.0);
    if bleed && cur != Posture::FallBack {
        return (Posture::FallBack, "losing soldiers fast");
    }
    if cur == Posture::FallBack {
        // Back out when rebuilt, or when there is no money to rebuild with.
        let rebuilt = r.army >= (0.7 * mind.fell_from).max(6.0);
        let broke = g.bank < g.rules.soldier_cost && r.income < 1.0;
        if held < DWELL || (!rebuilt && !broke) {
            return (Posture::FallBack, "rebuilding");
        }
    }
    let strike = r.kps * r.army;
    let wins = strike > EDGE * r.grow && r.army >= 6.0;
    if cur == Posture::Attack {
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
    if minute_ago.is_some_and(|m0| r.mould > 1.25 * m0) && r.army >= 8.0 {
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
    if r.pumps > 0 && r.income > 5.0 && r.home_mass < 60 && r.army < 12.0 {
        // Pumps paying, nothing pressing: build the army at home.
        return (Posture::Expand, "pumps paying, building the army");
    }
    (Posture::Harvest, "nothing safe to pump")
}

/// The plan's dials for a posture.
fn dials(g: &Game<GpuWorld>, mm: &mut Memory, pk: Posture, r: &Read, sense: &Sense) {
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
            if r.army >= 12.0 {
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
    mm.mind.post = (pk == Posture::Fortify)
        .then(|| mm.pumps.iter().map(|(c, _)| *c).max_by_key(|&c| sense.mass_near(cs[c].0, g.world.crystal_r(c) + 1.0)).map(|c| cs[c].0))
        .flatten();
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
const CELL: f32 = 0.5;

/// The columns of a row, for the file's header.
pub(super) fn obs_header() -> String {
    let mut h = vec!["t", "mould", "grow", "net_out", "kill", "lost", "army", "kps", "sites", "pumps", "pressed", "home_mass", "income", "bank", "posture"].into_iter().map(String::from).collect::<Vec<_>>();
    for y in 0..GRID {
        for x in 0..GRID {
            h.push(format!("g{y}{x}"));
        }
    }
    h.join(",")
}

fn obs_row(g: &Game<GpuWorld>, _mm: &Memory, sense: &Sense, range: f32, m: (f32, f32), r: &Read, pick: Posture) -> String {
    let p = Posture::ALL.iter().position(|&x| x == pick).unwrap_or(0);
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
    ];
    let cell = CELL * range;
    let half = (GRID as f32 - 1.0) / 2.0;
    for y in 0..GRID {
        for x in 0..GRID {
            let at = (m.0 + (x as f32 - half) * cell, m.1 + (y as f32 - half) * cell);
            v.push(sense.mass_near(at, 0.5 * cell).to_string());
        }
    }
    v.join(",")
}
