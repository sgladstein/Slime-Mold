//! **The slime's size follows the crystal it holds** (`Rules::ceiling`,
//! 2026-11-21, the thread "Make the slime a more interesting enemy").
//!
//! The owner, 11-21 06:30Z, on the rule that "crystals never run out from
//! eating or pumping, and only your squad can empty one by draining it":
//! "this 100%"; at 06:34Z he picked option 1 of three: the slime's size
//! follows the food it holds. With `crystal_keep` a crystal the slime sits
//! on feeds it for ever, so without a ceiling it refills its slots (twice
//! its landing walkers) on any crystal, and the squad taking crystals off
//! it changes nothing you can see.
//!
//! Once a game second the slime's ceiling is set from the crystals it
//! **holds**: those with walkers on at least `CEILING_HELD` of their cells
//! (smoothed over `CEILING_SMOOTH` seconds, crystal by crystal; let go
//! under `CEILING_LET_GO` while the squad guards it, and with no guard
//! only under `Rules::ceiling_keep` covered cells), each
//! counted by the charge it has left. Times its walkers a unit of held
//! charge at the landing, at least `Rules::ceiling` a cell's worth. So a
//! planet starts with its slime at its ceiling (its start plays as
//! before), the ceiling rises as it takes more crystals and falls as the
//! squad drains or takes one, never over `Rules::ceiling_roof` times its
//! landing walkers or its slots.
//!
//! - Over the ceiling no walker is born (the engine's `CEIL`, species 0's
//!   birth cap).
//! - Under it the slime grows at most `Rules::ceiling_pace` of its walkers
//!   a second (11-29, the owner's "cuts stick"): the birth cap is set that
//!   far over its walkers, so what it banked at the ceiling cannot refill
//!   a cut in seconds.
//! - Over the ceiling its upkeep rises, to `Rules::ceiling_upkeep` times
//!   at `CEILING_OVER` over, so the walkers that lost their food starve
//!   within a minute or so and the slime shrinks to what it still holds;
//!   at or under it the upkeep is the shape's.
//! - A ceiling that falls under the slime is set at most `CEILING_FALL`
//!   under its size, a second at a time, so it shrinks over tens of
//!   seconds and not in one starving crash.
//! - **Each crystal grows it** (`Rules::ceiling_share`, 2026-11-30, the
//!   owner's card "Should every crystal the slime takes make it bigger?":
//!   "Each crystal grows it"): on a run planet its roof needs three
//!   quarters of all the planet's charge, not the charge it landed on
//!   times `ceiling_grow`, so every crystal it takes or loses moves its
//!   ceiling. On his planet 2 three big crystals had filled the roof
//!   and the other eleven gave it no reason to grow
//!   (`Reports/slime-behaviour-plan-2026-11-30/`). At least its landing
//!   walkers on the crystals it landed on.
//! - **Food sets the size instead** (`Settings::spring_auto`, on since the
//!   owner's card of 2026-12-01 19:49Z, "On by default, old limit a
//!   switch"; the Lab's self-adjusting springs): at landing each crystal
//!   is given a food flow, K x this ceiling's walkers a unit of charge x
//!   the shape's upkeep (`gpu::SPRING_K`), shared among the walkers on it,
//!   and a walker holds at most two birth energies. The ceiling is still
//!   worked out every second, for the log, the endless mode (which keeps
//!   it) and the crystals held, but caps no births and raises no upkeep:
//!   the pace and the slots stay. The switch `counted_ceiling` plays the
//!   counted ceiling as it was.
//! - Each second it tells the world which crystals it holds
//!   (`World::set_held`, 2026-12-01, the behaviour plan's part two): one
//!   it does not hold lays its full scent and draws specks, so the slime
//!   is drawn back to the crystals it lost; an unguarded one is taken at
//!   `CEILING_UNGUARDED_MOST` covered cells at most.
//!
//! Rejected:
//! - The first cut (#659, 11-21): the ceiling from the crystal *cells* it
//!   covered (with a walker on them) times its walkers a covered cell at
//!   landing, at most 25. Planet 3's Trunk broke it (the Enemy lane's exit
//!   test 4 recheck, 11-22, run seeds 1-3): it landed at 32 a cell, so its
//!   ceiling was under its size from the first second, or its walkers
//!   spread off the crystal (1,856 covered cells to 1,242 by 0:24, seed
//!   1); either way upkeep x3 took it from about 40,000 walkers to 12,000
//!   to 15,000 by 0:45, which set off its strikers (under 60% of its peak)
//!   with no cut by the player, and seed 2's squad died at 2:57. How many
//!   walkers stand on a crystal is the slime's shape, not its food.
//!
//! And before it (measured 11-21 morning, planet 1, run seeds 1-3, greedy):
//! - The upkeep raised everywhere, all the time: x2 cut the slime at 1:00
//!   by 29% (7,959 against 11,261 on seed 1), x3 by 52%. At landing most of
//!   the slime is off its crystal on its start energy, so it starved.
//! - The floor at the landing walkers (the plan as first written): a slime
//!   that held any crystal at all regrew to its landing size, so draining
//!   its crystals did not shrink it. A floor on the density instead keeps
//!   the start and lets the size follow the crystal.
//! - A ceiling from the food it ate a second (its income) over the income
//!   at 1:00, enforced by upkeep alone (a prototype): income swings with
//!   surges and fights, so the ceiling swung with it, and upkeep never
//!   stopped births.

use super::{Game, World};

/// Seconds each crystal's covered cells are smoothed over: a surge or a
/// shot that empties a crystal's rim for a moment does not drop it.
pub const CEILING_SMOOTH: f64 = 5.0;

/// The share of a crystal's cells the slime must cover (smoothed) to take
/// it: a few walkers that wander onto a crystal do not.
pub const CEILING_HELD: f64 = 0.1;

/// The share under which it lets a crystal it held go: a crystal the squad
/// has cleared down to a fringe is no longer the slime's. Under
/// `CEILING_HELD`, so a crystal on the edge does not flicker in and out
/// (planet 3, seed 2, 11-22: its ceiling swung between 41,000 and 79,000
/// a few seconds apart with one share for both).
pub const CEILING_LET_GO: f64 = 0.05;

/// **A crystal nobody guards is the slime's once a small share of it sits
/// there** (2026-11-27, the owner's planet 2 of run 1795753581: "it had
/// full control of the map and all crystals but one and then it just
/// died, starved itself"). With no live soldier within gun range of its
/// rim and no squad building on it, the cover a crystal needs is at most
/// this share of the slime's walkers (`CEILING_LET_GO_SLIME` to keep it,
/// or since 12-01 only `Rules::ceiling_keep` cells), and at least
/// `CEILING_LEAST_CELLS` cells, and since 12-01 at most
/// `CEILING_UNGUARDED_MOST` to take. At 25,000 walkers this share is 125
/// cells, over the 91 its planet 2 home (905 cells) needed anyway, so on
/// its own it only ever helped a small slime; the 40-cell cap is what lets
/// a big one take a big crystal.
///
/// Why: the cover a crystal needs was only a share of its own cells, which
/// a slime shot down to a fraction of its size could not meet on its big
/// home crystal. His squad cut the Sprawler from 29,000 walkers to 3,500
/// at 5:49, a mortar then wiped the squad, and the slime spread over the
/// map with its pumps gone, but it never held its home crystal again: it
/// needed 91 covered cells of 905, while a threaded slime keeps only a few
/// tenths of a percent of its walkers on a crystal at once (an unshot
/// 25,000 on the same planet: 76 to 105 cells). So its ceiling stayed at
/// the small crystals it held, about 4,900; when his last soldiers drained
/// one its ceiling fell under it and it starved to 2,000 by 9:11
/// (`Reports/playtest-2026-11-27`). On the software GPU, the same planet
/// with its home crystal cut out at 1:40: before, it let the crystal go at
/// 2:10 (32 cells covered) and starved to 1,321 by 2:40; after, it kept it
/// and grew back to 4,082 by 3:20.
pub const CEILING_HELD_SLIME: f64 = 0.005;

/// The share of the slime under which it lets an unguarded crystal go
/// (`CEILING_HELD_SLIME`'s `CEILING_LET_GO`), with `Rules::ceiling_keep`
/// at 0 (from 12-01 an unguarded crystal is kept down to that many cells;
/// at 33,000 walkers this share was 83 cells, so it never kept a big
/// slime's crystal that its own 5% let go).
pub const CEILING_LET_GO_SLIME: f64 = 0.0025;

/// The fewest covered cells that take or keep an unguarded crystal: a
/// walker or two wandering onto one do not.
pub const CEILING_LEAST_CELLS: f64 = 8.0;

/// The most covered cells an unguarded crystal needs to be taken, however
/// big the slime and the crystal (2026-12-01, the behaviour plan's part
/// two, with `World::set_held`: a crystal the slime does not hold smells
/// full and draws its specks, so it comes back to the ones it lost).
///
/// Why: with `CEILING_HELD_SLIME` alone the need grew with the slime, so a
/// big slime needed ever more cover on a big crystal: on planet 2 alone
/// (11-30, the build of #1015, 60,000 walkers) its 905-cell crystal sat at
/// 35 covered cells against 91 needed and its 625-cell one at 27 against
/// 63. Forty cells is a crystal's worth of threads crossing it, held for
/// the 5 s of `CEILING_SMOOTH`. Keeping one is `Rules::ceiling_keep`'s.
///
/// Measured with part two's scent and specks (Scott's GTX 1070, 12-01, 30
/// paired games against main with `ceiling_keep`, slime alone 10 minutes,
/// every slime type's planet and planet 2's six hard maps): more crystals
/// held at 10:00 on 17 of the 22 games that differed (sign test p 0.02),
/// size unchanged (bigger on 17 of 29, p 0.46; two games 29% smaller, the
/// Trunk and the Grudge on run seed 1796057742). Built and parked on
/// 11-30, before `ceiling_keep`: then the held set flipped fast enough to
/// drop the ceiling under the slime on one map (the behaviour plan's
/// *Part two, parked*); with the keep rule its upkeep never rose there.
pub const CEILING_UNGUARDED_MOST: f64 = 40.0;

/// Game seconds in a row the squad must guard a crystal before the slime,
/// spread thin over it, lets it go (`Rules::ceiling_keep`, 12-01): a
/// soldier walking past for a second or two does not take it, a squad that
/// stands there does. Without it, a big slime's thin crystal (8 covered
/// cells keep it unguarded, 5% of its cells guarded) went the moment a
/// soldier passed, and taking it back asked the same 10% that had trapped
/// it before (the review of the change, 12-01).
pub const CEILING_GUARD_HOLD: f64 = 5.0;

/// How far under the slime a falling ceiling may be set: when it loses a
/// crystal its ceiling follows it down, at most this share under its size,
/// so its upkeep stays mild while births are stopped, and it shrinks over
/// tens of seconds instead of all at once. With the whole fall at once
/// (11-22, planet 3, seed 1, the squad taking a crystal that held 45% of
/// its charge at 0:30), upkeep x3 for 20 s starved its whole off-crystal
/// body together: 36,683 walkers at 0:40, 16,224 at 0:50, half its new
/// ceiling.
pub const CEILING_FALL: f64 = 0.05;

/// How far over its ceiling the slime pays the whole of
/// `Rules::ceiling_upkeep` (a share; under it, in proportion).
pub const CEILING_OVER: f64 = 0.2;

#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Ceiling {
    /// The walkers the slime landed with, once read (0 before).
    pub start: usize,
    /// Its walkers a unit of held charge at the landing, at least
    /// `Rules::ceiling` a cell's worth.
    pub density: f64,
    /// Each crystal's covered cells, smoothed.
    pub cover: Vec<f64>,
    /// Each crystal's charge at the landing (its whole worth).
    pub full: Vec<f64>,
    /// Whether it holds each crystal now.
    pub holding: Vec<bool>,
    /// Whether the squad guards each crystal now (a live soldier within
    /// gun range of its rim, or a building on it): the test that lets an
    /// unguarded crystal go to a small share of the slime. Kept for the
    /// play log (2026-11-30: a review of the owner's planet 2 had to
    /// replay his game to learn it).
    #[serde(default)]
    pub guarded: Vec<bool>,
    /// The game seconds in a row the squad has guarded each crystal (0 when
    /// it does not): a held crystal counts as guarded for keeping only after
    /// `CEILING_GUARD_HOLD`.
    #[serde(default)]
    pub guard_for: Vec<f64>,
    /// The game seconds since the slime last let each crystal go, or -1
    /// where it never has (landed off it, or holds it): a lost crystal's far smell comes back over
    /// `Rules::far_quiet` + `far_ramp` (`far_gain`, 2026-12-04).
    #[serde(default)]
    pub lost_for: Vec<f64>,
    /// Each crystal's far smell gain as last set (`World::set_far_gain`):
    /// from the dead on and round it with dread on (`dread_gain`, 12-05), else from
    /// the clock (`far_gain`).
    #[serde(default)]
    pub gain: Vec<f32>,
    /// The charge the slime holds now.
    pub held: f64,
    /// The crystals it holds now.
    pub holds: usize,
    /// The ceiling now (0 before the first second or with the rule off).
    pub now: u32,
    /// The engine's birth cap now: the ceiling, or under it no more than
    /// `Rules::ceiling_pace` over the slime's walkers.
    #[serde(default)]
    pub cap: u32,
    /// The shape's upkeep, before any raise.
    pub upkeep: f32,
    /// The upkeep's factor now (1 at or under the ceiling).
    pub factor: f32,
    /// The food spring set at landing (`Settings::spring_auto`; 0 with the
    /// counted ceiling). With it on the ceiling is still worked out, for
    /// the log and the endless mode, but caps no births and raises no
    /// upkeep.
    #[serde(default)]
    pub spring: f64,
}

/// Self-adjusting springs (the Lab, 12-01; its census review's 5x): the
/// share of the richest crystal's cells (by charge a cell) that can drink
/// its whole flow, so the least `crystal_eat` follows the spring. Batch 1-7's hand pick
/// (`crystal_eat=0.02` at `spring=8.4e-6` on planet 2) was about a fifth.
pub const SPRING_DRINKERS: f64 = 0.2;

/// **A crystal's far smell from the dead on and round it** (`Rules::dread_life`,
/// 2026-12-05; the owner, 06:10Z: the slime "still just seem to go right
/// back to crystal that I just killed them off"): 0 while the dread on and
/// round it (the squad's kills within twice its radius, fading; engine.wgsl
/// `dread_step`, `pilesum`) is
/// `onset` or more, 1 at `full` or less, and between in a straight line in
/// the log of it. The dread fades as e^-t/life, so its log falls in a
/// straight line: the crystal is silent life x ln(dread / onset) after the
/// killing stops, then rises to full over life x ln(onset / full). The
/// squad's fire sets the quiet, where `far_gain` was a clock: every
/// doubling of the dead adds life x ln 2 (14 s at 20 s).
pub fn dread_gain(dead: f32, onset: f32, full: f32) -> f32 {
    if dead <= full.max(0.0) || onset <= full {
        return 1.0;
    }
    if dead >= onset {
        return 0.0;
    }
    ((onset / dead).ln() / (onset / full.max(1e-6)).ln()).clamp(0.0, 1.0)
}

/// **A lost crystal's far smell, 0 to 1** (2026-12-04, the owner's pick:
/// `Rules::far_quiet` 20 s silent, then `far_ramp` 40 s up to full in a
/// straight line), `lost_for` game seconds after the slime let it go (the
/// clock starts at the let-go, the owner 12-04 19:06Z; -1: never, or held
/// again; full). Used when dread is off (`Rules::dread_life` 0) or on a
/// world that keeps none. The GPU leans each walker down the far smell x the gain of the crystal its patch of ground is nearest
/// (engine.wgsl `far_gain`), and while it is 0 the specks pass the
/// crystal by (`roam_pick`).
///
/// Why a ramp and not a dimmer smell: the far smell's lean (w x the
/// distance a sensor saves, the same at any range) is a gate, not a speed.
/// A walker turns to its highest sensor, so once the lean's gap between
/// sensors beats the other fields' there it walks at full pace, and on
/// open ground any w over 0 does: a weaker far smell everywhere would not
/// slow a remnant, only a gain of exactly 0 holds its first walker, and
/// the ramp meters how many follow (back in about quiet + ramp x w*/w +
/// travel, 27-36 s; measured 35 s with the clock held through a clearing).
/// The first write-up called the drift linear in w; the 12-04 review
/// corrected it. The crystal's own scent reaches out only with the log of
/// its strength (3.3 fine cells a factor e), so dimming that moves its
/// edge a few cells (`Reports/smell-return-2026-12-04/`).
pub fn far_gain(lost_for: f64, quiet: f32, ramp: f32) -> f32 {
    if lost_for < 0.0 {
        return 1.0;
    }
    let t = lost_for as f32 - quiet.max(0.0);
    if t < 0.0 {
        0.0
    } else if ramp <= 0.0 {
        1.0
    } else {
        (t / ramp).min(1.0)
    }
}

impl<W: World> Game<W> {
    /// Once a game second, after `check_broken`: the slime's birth ceiling
    /// from the crystals it holds, and its upkeep over it
    /// (`Rules::ceiling`).
    pub(super) fn time_ceiling(&mut self) {
        let r = self.rules;
        if r.ceiling <= 0.0 {
            return;
        }
        let covered = self.world.crystal_covered_each();
        let cells = self.world.crystal_cells_each();
        let crystals = self.world.crystals();
        let charge: Vec<f64> = crystals.iter().map(|c| c.1 as f64).collect();
        // Each crystal the squad guards: a live soldier within its gun
        // range of the rim, or a building of the squad's on it
        // (`CEILING_HELD_SLIME`).
        let sc = self.s();
        // A soldier in gun range of its rim (`manned`), or a building on it.
        let manned: Vec<bool> = crystals
            .iter()
            .enumerate()
            .map(|(j, &(c, _))| {
                let cr = self.world.crystal_r(j);
                self.soldiers.iter().any(|s| s.alive && (s.x - c.0).hypot(s.y - c.1) <= cr + self.gun_range(s.squad as usize) * sc)
            })
            .collect();
        let guarded: Vec<bool> = manned.iter().enumerate().map(|(j, &m)| m || self.buildings.iter().any(|b| b.alive && b.crystal == Some(j))).collect();
        let (slots, mould, living) = (self.world.slots(), self.mould, self.world.living());
        let first = self.ceiling.start == 0;
        let sealed: Vec<bool> = (0..covered.len()).map(|j| self.sealed(j)).collect();
        let grown = self.endless_growth() as f64;
        let march = self.endless_upkeep();
        let fighting = self.endless_fighting();
        let c = &mut self.ceiling;
        if first {
            c.cover = covered.iter().map(|&v| v as f64).collect();
            c.full = charge.clone();
        }
        c.cover.resize(covered.len(), 0.0);
        c.holding.resize(covered.len(), false);
        c.lost_for.resize(covered.len(), -1.0);
        c.guarded.clone_from(&guarded);
        c.guard_for.resize(guarded.len(), 0.0);
        for (t, &g) in c.guard_for.iter_mut().zip(&guarded) {
            *t = if g { *t + 1.0 } else { 0.0 };
        }
        for (s, &v) in c.cover.iter_mut().zip(&covered) {
            *s += (v as f64 - *s) / CEILING_SMOOTH;
        }
        // The charge it holds, and a cell's worth of it (for the density's
        // floor).
        let (mut held, mut held_cells) = (0.0, 0.0);
        c.holds = 0;
        for (j, (&cov, hold)) in c.cover.iter().zip(c.holding.iter_mut()).enumerate() {
            let n = cells.get(j).copied().unwrap_or(0) as f64;
            let mut need = n * if *hold { CEILING_LET_GO } else { CEILING_HELD };
            // An unguarded crystal needs at most a share of the slime to
            // take, and to keep only `Rules::ceiling_keep` cells, however
            // thin the slime has spread over it, until the squad has stood
            // guard `CEILING_GUARD_HOLD` seconds (not at the landing, whose
            // density stays as it was).
            let keep = *hold && r.ceiling_keep > 0.0;
            let guard = if keep { c.guard_for.get(j).is_none_or(|&t| t >= CEILING_GUARD_HOLD) } else { guarded.get(j).copied().unwrap_or(true) };
            if !first && !guard {
                let slime = if keep { r.ceiling_keep as f64 } else { (mould as f64 * if *hold { CEILING_LET_GO_SLIME } else { CEILING_HELD_SLIME }).max(CEILING_LEAST_CELLS) };
                // To take, at most `CEILING_UNGUARDED_MOST` cells, however
                // big the slime and the crystal; with no keep rule, to keep
                // at most half that (or a big slime's crystal, taken at 40
                // and let go under its share of the slime, 45 cells at
                // 60,000 walkers on 905, would flip every second: the
                // review, 12-01).
                let most = if *hold { CEILING_UNGUARDED_MOST * CEILING_LET_GO / CEILING_HELD } else { CEILING_UNGUARDED_MOST };
                let slime = if keep { slime } else { slime.min(most) };
                need = need.min(slime);
            }
            // The endless mode's nests are its sources, held whether the
            // slime sits on them or is out on a wave (`Game::sealed`).
            let was = *hold;
            *hold = n > 0.0 && (cov >= need || sealed[j]);
            // A crystal let go starts its far smell's quiet (`far_gain`)
            // at once, the second the slime lets it go, whoever stands
            // there (the owner, 12-04 19:06Z: "the 20 seconds starts right
            // away, not after my soldiers leave"). The first build held the
            // clock at 0 while a soldier was in gun range of it, so a quiet
            // could not run out while he stood there; he ruled that out.
            // The slime's hunt for soldiers never read the far smell, so
            // soldiers on a quiet crystal are charged as before (18:57Z).
            // One taken back is no longer lost.
            if let Some(t) = c.lost_for.get_mut(j) {
                let lost = *t >= 0.0 || (was && !first);
                *t = if *hold || !lost {
                    -1.0
                } else if was && !first {
                    0.0
                } else {
                    *t + 1.0
                };
            }
            if *hold {
                let (now, full) = (charge.get(j).copied().unwrap_or(0.0), c.full.get(j).copied().unwrap_or(0.0));
                held += now.min(full).max(0.0);
                held_cells += n * if full > 0.0 { (now / full).clamp(0.0, 1.0) } else { 0.0 };
                c.holds += 1;
            }
        }
        c.held = held;
        if first {
            if held <= 0.0 {
                // Landed holding nothing (a world that does not count its
                // crystals): no ceiling yet.
                c.cover.clear();
                c.holding.clear();
                return;
            }
            c.start = mould.max(1);
            let per_cell = held / held_cells.max(1.0);
            let floor = (mould as f64 / held).max(r.ceiling as f64 / per_cell.max(1e-9));
            let all: f64 = c.full.iter().map(|&f| f.max(0.0)).sum();
            c.density = if r.ceiling_share > 0.0 && all > 0.0 {
                // **Each crystal grows it** (`Rules::ceiling_share`, the
                // owner's card 2026-11-30): the roof needs that share of
                // all the planet's charge, so every crystal it takes moves
                // its ceiling. At least its landing walkers on the
                // crystals it landed on: a slime that landed on little
                // grows only by taking more.
                let roof = c.start as f64 * r.ceiling_roof.max(1.0) as f64;
                (roof / (r.ceiling_share as f64 * all)).max(floor)
            } else {
                // `ceiling_grow` (11-22): room over the landing to regrow
                // into, on the density so the ceiling still follows the
                // charge it holds.
                floor * r.ceiling_grow.max(0.1) as f64
            };
            c.upkeep = self.world.upkeep();
            // **Self-adjusting springs** (the Lab, 12-01; on since Scott's
            // card of 19:49Z, for food-driven size that does not need
            // rebalancing, 11-30 21:31Z): at
            // equilibrium a crystal's flow feeds flow / upkeep walkers, so
            // a spring of K x density x upkeep keeps about K x the walkers
            // today's ceiling gives the charge held, on every slime type,
            // from numbers the landing already has. The fixed spring of the
            // 12-01 census (8.4e-6, planet 2's Sprawler) was a quarter to
            // half today's size on five of eight types. Not in the endless
            // mode, whose slime grows by the waves it holds through this
            // ceiling (`Game::endless_home`).
            // Nor on a run planet before `Rules::spring_from` (the
            // Experiments row's "food from planet 3", 12-04): those keep
            // the counted ceiling.
            let early = r.spring_from > 0.0 && r.planet > 0 && (r.planet as f32) < r.spring_from;
            let k = if r.endless.on || early { 0.0 } else { self.world.spring_auto() as f64 };
            if k > 0.0 {
                c.spring = k * c.density * c.upkeep as f64;
                let rich = c.full.iter().zip(cells.iter()).filter(|(_, &n)| n > 0).map(|(&f, &n)| f.max(0.0) / n as f64).fold(0.0, f64::max);
                let eat = c.spring * rich / SPRING_DRINKERS;
                self.world.set_spring(c.spring as f32, eat as f32);
            }
        }
        // The endless mode's slime grows with each wave held
        // (`EndlessRules::grow`), its roof with it.
        let mut ceil = (held * c.density * grown).min(c.start as f64 * r.ceiling_roof.max(1.0) as f64 * grown);
        // Nor under its landing grown so: killed off, it still comes back
        // as big (`Game::endless_home`; the owner's 12-01 04:18Z game, his
        // squad on the nests, had waves of 450 walkers from wave 6).
        if r.endless.on {
            ceil = ceil.max(c.start as f64 * grown);
        }
        if slots > 0 {
            ceil = ceil.min(slots as f64);
        }
        if !first && ceil < mould as f64 * (1.0 - CEILING_FALL) {
            ceil = (mould as f64 * (1.0 - CEILING_FALL)).min(c.now as f64);
        }
        c.now = ceil.round().max(1.0) as u32;
        // Cuts stick (`Rules::ceiling_pace`, 11-29): a second's births at
        // most this share of its walkers, however much energy it banked
        // at its ceiling. At least one walker, so a remnant still grows.
        // Over its living walkers, the count the engine's cap is held to,
        // not its mass: with the walkers condensed strikers hold counted
        // in (`World::mass`) planet 2's slime grew about 1% a second at a
        // pace of 0.5% (run seed 1, the first try).
        // With food springs food sets the size: the ceiling only logs, and
        // births are held by the pace and the slots alone.
        let roof = if c.spring > 0.0 { if slots > 0 { slots as u32 } else { u32::MAX } } else { c.now };
        // **The budding allowance** (`Rules::bud_allowance`, 12-08): with
        // food setting the size, births are paid by the walkers alive where
        // they stand (the engine's own field), in place of the pace and
        // kills stick, which counted the whole slime at once.
        let budding = c.spring > 0.0 && r.bud_allowance > 0.0;
        c.cap = if r.ceiling_pace > 0.0 && !budding { roof.min((living as f64 * (1.0 + r.ceiling_pace as f64) + 1.0).ceil() as u32) } else { roof };
        // An endless wave past its spawning breeds no more until it is
        // beaten (`Game::endless_fighting`, the owner's 12-01 18:14Z
        // ruling: a break only once all the slime is dead): its nests' own
        // births kept a wave from ever being beaten.
        if fighting {
            c.cap = c.cap.min(living as u32);
        }
        self.world.set_ceiling(c.cap.max(1));
        // **Kills stick** (`Rules::kills_stick`, 12-06): the room the cap
        // gives now is all the second's births, so a walker killed in it
        // frees none.
        self.world.set_birth_allowance((r.kills_stick > 0.0 && !budding).then(|| c.cap.max(1).saturating_sub(living as u32)));
        self.world.set_allowance(if budding { r.bud_allowance } else { 0.0 }, r.bud_allowance_life);
        // The scent and the specks read which crystals it holds (engine.wgsl
        // `pile_dim`, `roam_pick`): one it does not hold smells full and
        // draws specks (`World::set_held`, 12-01).
        self.world.set_held(&c.holding);
        // A crystal it lost smells again as the dead the squad left round it
        // fade (`Rules::dread_life`, `dread_gain`, 12-05), on a world that
        // keeps dread (the GPU's); else by the clock (`Rules::far_quiet`,
        // `far_ramp`). Engine.wgsl `far_gain`, `roam_pick`. A crystal the
        // slime holds calls nobody either way.
        self.world.set_dread(r.dread_life, r.dread_salt);
        let dread = self.world.crystal_dread_each();
        let by_dread = r.dread_life > 0.0 && dread.len() == c.lost_for.len();
        c.gain = (0..c.lost_for.len())
            .map(|j| if !by_dread { far_gain(c.lost_for[j], r.far_quiet, r.far_ramp) } else if c.holding.get(j).copied().unwrap_or(false) { 1.0 } else { dread_gain(dread[j], r.dread_onset, r.dread_full) })
            .collect();
        self.world.set_far_gain(&c.gain);
        // A broken slime starves on its own rule (`check_broken`), which
        // saves and gives back the upkeep it found.
        if self.broken.is_some() {
            return;
        }
        let over = if c.spring > 0.0 { 0.0 } else { ((mould as f64 / ceil.max(1.0) - 1.0) / CEILING_OVER).clamp(0.0, 1.0) };
        c.factor = 1.0 + (r.ceiling_upkeep - 1.0).max(0.0) * over as f32;
        self.world.set_upkeep(c.upkeep * c.factor * march);
    }
}

#[cfg(test)]
mod tests {
    use super::{dread_gain, far_gain};

    /// **The dead on a crystal set its quiet** (2026-12-05): silent while
    /// the dread is at the onset or over, full at `full` or under, and
    /// between in a straight line in its log; since dread fades as
    /// e^-t/life, the quiet is life x ln(dead / onset) and each doubling of
    /// the dead adds life x ln 2.
    #[test]
    fn the_dead_on_a_crystal_set_its_quiet() {
        let (onset, full) = (57.0, 7.7);
        let g = |d: f32| dread_gain(d, onset, full);
        assert_eq!(g(0.0), 1.0, "no dead");
        assert_eq!(g(full), 1.0);
        assert_eq!(g(onset), 0.0, "silent at the onset");
        assert_eq!(g(7000.0), 0.0);
        let mid = (onset * full).sqrt();
        assert!((g(mid) - 0.5).abs() < 1e-4, "half way up in the log: {}", g(mid));
        // A dread that fades e^-t/life from N reaches the onset at life
        // ln(N / onset) and full 40 s later at the defaults.
        let life = 20.0f32;
        let at = |n: f32, t: f32| g(n * (-t / life).exp());
        let n = 2000.0f32;
        let q = life * (n / onset).ln();
        assert_eq!(at(n, q - 0.5), 0.0, "still silent just before {q} s");
        assert!(at(n, q + 0.5) > 0.0, "calls just after");
        let ramp = life * (onset / full).ln();
        assert!((ramp - 40.0).abs() < 0.1, "ramp {ramp} s");
        assert!(at(n, q + ramp + 0.5) >= 1.0);
        assert_eq!(dread_gain(100.0, 5.0, 7.7), 1.0, "onset under full: off");
    }

    /// **A lost crystal smells again slowly** (2026-12-04, the owner's
    /// pick): silent for the quiet, then up in a straight line to full;
    /// never lost, full; with no quiet and no ramp, full at once.
    #[test]
    fn a_lost_crystal_smells_again_slowly() {
        let g = |t: f64| far_gain(t, 20.0, 40.0);
        assert_eq!(g(-1.0), 1.0, "never lost");
        assert_eq!(g(0.0), 0.0);
        assert_eq!(g(19.0), 0.0, "silent through the quiet");
        assert_eq!(g(20.0), 0.0);
        assert_eq!(g(40.0), 0.5, "half way up the ramp");
        assert_eq!(g(60.0), 1.0);
        assert_eq!(g(600.0), 1.0);
        assert_eq!(far_gain(0.0, 0.0, 0.0), 1.0, "off: full at once");
        assert_eq!(far_gain(5.0, 10.0, 0.0), 0.0, "a quiet with no ramp");
        assert_eq!(far_gain(10.0, 10.0, 0.0), 1.0);
    }
}
