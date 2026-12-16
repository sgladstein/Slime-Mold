//! What the window draws from the game: marks, the HUD's model, the
//! ground, the end and mission screens. Moved out of `larder-world.rs`
//! unchanged (C9, 2026-11-14).

use super::*;
use slime_mould::mould::larder_world::{Got, Paid, HEAL_BEAT};
use slime_mould::mould::larder_world::tally::{self, FightTally};
use slime_mould::world::ui::{eco_colour, EcoPump, EcoRow, EcoSpend, EndEconomy, EndShots, Ending, FoodPanel, ShotsRow, ShotsSquad, SquadFact, ECO_DRAIN, ECO_KILL, ECO_LEECH, ECO_PUMP, ECO_REST};

/// The look's ground field from the game's world: rock, wet and agar from
/// the engine's CPU mirror; crystals from its own cells (`pile_of`, so
/// each map crystal's size and shape is the one the mould eats); with
/// `charge`, each crystal cell's share of its full charge; with `health`,
/// each wall cell's share of its full health, and a wall the GPU has worn
/// through drawn as rubble (the mirror keeps it a wall); and the map's
/// soil, which the engine plays since 2026-11-12 (WM3: sand thins the
/// trail, clay keeps it, barren ground starves and takes no births), so
/// the look draws it (#84). `depth` is the crystals' depth
/// (`App::depth`), worked out once a world.
pub(super) fn ground_codes(g: &Game<GpuWorld>, depth: &[u8], charge: Option<&[f32]>, health: Option<&[f32]>) -> Vec<u32> {
    let d = &g.world.e.dish;
    let cells = d.w * d.h;
    let pile = |i: usize| d.pile_of.get(i).copied().unwrap_or(0) as usize;
    let charge_share: Vec<f32> = match charge {
        Some(c) => (0..cells).map(|i| if pile(i) > 0 { c[i] / d.pile_fill.get(pile(i) - 1).copied().unwrap_or(d.p.crystal_charge).max(1e-6) } else { 0.0 }).collect(),
        None => Vec::new(),
    };
    let dirs = wall_dirs(g);
    let broken = |i: usize| health.is_some_and(|h| d.wall.get(i).copied().unwrap_or(false) && h[i] <= 0.0);
    let wall_share: Vec<f32> = match health {
        Some(h) => (0..cells).map(|i| if d.wall.get(i).copied().unwrap_or(false) { let full = d.wall_health.get(i).copied().unwrap_or(f32::INFINITY); if full.is_finite() && full > 0.0 { h[i] / full } else { 1.0 } } else { 0.0 }).collect(),
        None => Vec::new(),
    };
    let wall: Vec<bool> = (0..cells).map(|i| d.wall.get(i).copied().unwrap_or(false) && !broken(i)).collect();
    let agar: Vec<bool> = (0..cells).map(|i| d.agar[i] || broken(i)).collect();
    let mut codes = look::ground(d.w, cells, &Fields { agar: &agar, rock: &d.rock, wet: &d.wet, wall: &wall, wall_share: &wall_share, crystal: &d.pile_of, charge_share: &charge_share, elev: &d.elev, crag: &d.crag, scree: &d.scree, soil: &d.soil, depth });
    for (i, c) in codes.iter_mut().enumerate() {
        if broken(i) {
            // The land under it kept (bytes 2 and 3: `ground` coded the
            // broken cell as ground).
            *c = look::code(Ground::Rubble, 0.0) | (*c & 0xFFFF_0000);
        } else if wall[i] && g.doors.get(i).copied().unwrap_or(false) {
            // A door's cell: a wall's code, health and all, of its own kind,
            // with its wall's level and direction: the look draws it as its
            // wall's stone, and the door itself over it (`doors`).
            *c = ((*c & !15) | Ground::Door as u32) & !(255 << 16) | wall_byte(g, &dirs, i) << 16;
        } else if wall[i] {
            *c = (*c & !(255 << 16)) | wall_byte(g, &dirs, i) << 16;
        }
    }
    look::mark_far(d.w, &mut codes);
    codes
}

/// The side of the tiles a new wall's cells are grouped in, to re-mark
/// the ground's `look::FAR` bit round them (`refresh_ground`).
const WALL_TILE: usize = 32;
/// Seconds a drop's "+N" rises and fades after the squad empties it.
const CASHED_SECS: f32 = 2.2;
/// A label drawn after the soldiers (`App::marks`' `over`): where, its
/// offset in pixels, the text, its scale and colour.
type OverLabel = ((f32, f32), (f32, f32), String, f32, [u8; 4]);

/// The cells a timed ground refresh can change (`App::refresh_ground`):
/// the crystals' (their charge) and the walls' (their health), row-major,
/// gathered on the GPU and read back alone (`gpu::Gather`). Everything
/// else the ground draws stays put between walls going up.
#[derive(Default)]
pub(super) struct Live {
    pub cells: Vec<u32>,
    pub gather: Option<slime_mould::gpu::Gather>,
    /// The 32-cell tiles of walls raised since the gather's read began,
    /// marked again (`look::mark_far_box`) once the read's codes are in:
    /// the marks read the new wall cells' codes.
    pub tiles: Vec<(usize, usize)>,
}

pub(super) fn live_cells(g: &Game<GpuWorld>, old: &Live) -> Live {
    let e = &g.world.e;
    let d = &e.dish;
    let cells: Vec<u32> = (0..d.w * d.h).filter(|&i| d.wall.get(i).copied().unwrap_or(false) || d.pile_of.get(i).copied().unwrap_or(0) > 0).map(|i| i as u32).collect();
    let gather = slime_mould::gpu::Gather::new(&e.device, &e.queue, &cells, old.gather.as_ref());
    Live { cells, gather, tiles: Vec::new() }
}

/// Wall cell `i`'s byte 2 for the look (`view.wgsl`'s `ter_pack` and
/// `wall_face`; a crystal's depth elsewhere): its Harden level in the high
/// nibble in thirds of a level, 0 placed to 12 at level 5, by the full
/// cell health of the highest wall holding it (`Building::max_hp`; a map's
/// walls, with no building, draw as placed), so a hardening wall
/// crossfades in steps; and the
/// direction of the wall it belongs to in the low nibble (`wall_dirs`), so
/// its courses, straps and plates run along the wall (owner 2026-11-30
/// 18:36Z: "your textures should align to the orientation/width/thickness
/// of the wall").
pub(super) fn wall_byte(_g: &Game<GpuWorld>, dirs: &[u8], i: usize) -> u32 {
    u32::from(dirs.get(i).copied().unwrap_or(0))
}

/// The outline round a wall from `a` to `b`, `r` out from its line, as
/// segments: a capsule (half-circle ends, as its cells lie), or a door's
/// rectangle with square ends.
pub(super) fn wall_outline(a: (f32, f32), b: (f32, f32), r: f32, square: bool) -> Vec<((f32, f32), (f32, f32))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy);
    let t = if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) };
    let n = (-t.1, t.0);
    let mut pts: Vec<(f32, f32)> = Vec::new();
    // One end then the other, each a half turn round its end point.
    for (c, s) in [(b, 1.0f32), (a, -1.0)] {
        if square {
            pts.push((c.0 + s * (n.0 * r), c.1 + s * (n.1 * r)));
            pts.push((c.0 - s * (n.0 * r), c.1 - s * (n.1 * r)));
        } else {
            const STEPS: usize = 12;
            for k in 0..=STEPS {
                let ang = std::f32::consts::PI * k as f32 / STEPS as f32;
                let (ca, sa) = (ang.cos(), ang.sin());
                // From +n round past +t (at b) to -n; mirrored at a.
                let v = (s * (n.0 * ca + t.0 * sa), s * (n.1 * ca + t.1 * sa));
                pts.push((c.0 + r * v.0, c.1 + r * v.1));
            }
        }
    }
    (0..pts.len()).map(|i| (pts[i], pts[(i + 1) % pts.len()])).collect()
}

/// The standing doors as the look draws them (`view::Door`): each its own
/// rectangle along its wall's line, so it has square ends at any angle
/// (owner 2026-11-30 20:51Z: "why are they oval shapped instead of
/// rectangle"; the cells' smoothed field rounded the wall over a door's
/// ends), at its wall's level and its health.
pub(super) fn doors(g: &Game<GpuWorld>) -> Vec<slime_mould::world::view::Door> {
    let s = g.world.scale();
    let (lo, step) = (g.wall_full(1), g.wall_full(2) - g.wall_full(1));
    g.buildings
        .iter()
        .filter(|bd| bd.door && bd.up())
        .filter_map(|bd| {
            let Kind::Wall { to } = bd.kind else { return None };
            let level = if step <= 0.0 { 0.0 } else { ((bd.max_hp - lo) / step).clamp(0.0, 4.0) };
            let health = if bd.max_hp > 0.0 { (bd.hp / bd.max_hp).clamp(0.0, 1.0) } else { 1.0 };
            Some(slime_mould::world::view::Door { a: bd.at, b: to, half: 0.5 * g.rules.wall_width * s, level, health })
        })
        .collect()
}

/// Each cell's `wall_byte`: the level in its high nibble (above), and in
/// the low nibble the angle of the
/// standing wall whose footprint holds it, in sixteenths of a half turn
/// (0 along x, 4 a diagonal, 8 along y). A wall cell no standing wall
/// holds is the planet's own soft rock (the map's hedges, nest rings and
/// gates): `SOFT_ROCK`. Worked out from the walls themselves when the
/// ground is coded (a few footprints).
pub(super) fn wall_dirs(g: &Game<GpuWorld>) -> Vec<u8> {
    let (w, h) = g.world.size();
    let mut out = vec![SOFT_ROCK; w * h];
    let s = g.world.scale();
    let (lo, step) = (g.wall_full(1), g.wall_full(2) - g.wall_full(1));
    for b in 0..g.buildings.len() {
        let bd = g.buildings[b];
        if !bd.up() || !matches!(bd.kind, Kind::Wall { .. }) {
            continue;
        }
        let (a, z) = g.wall_band(b);
        let ang = (z.1 - a.1).atan2(z.0 - a.0).rem_euclid(std::f32::consts::PI);
        let k = ((ang / std::f32::consts::PI * 16.0).round() as u32 % 16) as u8;
        // The level in thirds from the wall's own full cell health, not the
        // cell's: a cell two walls share was hardened by both (`harden_wall`
        // adds), so two touching level-2 walls drew a level-3 seam, and a
        // worn cell drew the level below (owner's 20:17Z ask, filmed). The
        // higher of the walls holding a cell wins.
        let hard = if step <= 0.0 { 0 } else { ((bd.max_hp - lo) / step * 3.0).round().clamp(0.0, 14.0) as u8 };
        for i in slime_mould::mould::larder_world::wall_footprint(s, (w, h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), g.rules.wall_width) {
            let had = if out[i] == SOFT_ROCK { 0 } else { out[i] >> 4 };
            out[i] = had.max(hard) << 4 | k;
        }
    }
    out
}

/// The planet's own soft rock in a wall cell's byte 2 (`wall_dirs`): level
/// nibble 15, which no wall reaches (level 5 is 12). The view draws it as
/// rock that rises out of the ground, not as a laid wall (the mountains
/// look's reviews, 12-12: the nest rings' arcs in the slime's pools read
/// as pill-shaped slabs stuck on).
pub(super) const SOFT_ROCK: u8 = 0xF0;

/// A crystal or wall cell's code as `ground_codes` makes it from `charge`
/// and `health` (None: no walls), keeping `old`'s `look::FAR` bit: a
/// crystal is never hard terrain and a wall stays hard as it wears to
/// rubble, so no cell's neighbourhood changes.
pub(super) fn live_code(g: &Game<GpuWorld>, depth: &[u8], dirs: &[u8], i: usize, old: u32, charge: f32, health: Option<f32>) -> u32 {
    let d = &g.world.e.dish;
    let is_wall = d.wall.get(i).copied().unwrap_or(false);
    let elev = d.elev.get(i).copied().unwrap_or(0);
    if is_wall && health.is_some_and(|h| h <= 0.0) {
        return look::code(Ground::Rubble, 0.0) | look::land_bits(elev, false) | (old & look::FAR);
    }
    let base = if is_wall {
        let share = match health {
            Some(h) => {
                let full = d.wall_health.get(i).copied().unwrap_or(f32::INFINITY);
                if full.is_finite() && full > 0.0 {
                    h / full
                } else {
                    1.0
                }
            }
            None => 1.0,
        };
        // A door's cells (`Game::doors`) wear as a wall's; their own kind
        // draws them as a gate. Re-coded here once a door is cut into a
        // standing wall too, since the timed pass runs when walls change.
        look::code(if g.doors.get(i).copied().unwrap_or(false) { Ground::Door } else { Ground::Wall }, share)
    } else {
        let p = d.pile_of.get(i).copied().unwrap_or(0) as usize;
        look::code(Ground::Crystal, charge / d.pile_fill.get(p - 1).copied().unwrap_or(d.p.crystal_charge).max(1e-6))
    };
    // A wall's or door's byte 2 is its Harden level and direction (`wall_byte`), a crystal's its depth.
    let b2 = if is_wall { wall_byte(g, dirs, i) } else { depth.get(i).copied().unwrap_or(0) as u32 };
    base | b2 << 16 | look::land_bits(elev, true) | ((d.soil.get(i).copied().unwrap_or(0) & 7) as u32) << 4 | (old & look::FAR)
}

/// A round's end, not a mission's (the sandbox): what ended it in the
/// title, the round's numbers, and the score. `place` is the map.
pub(super) fn end_screen(end: End, g: &Game<GpuWorld>, t: f32, place: String) -> Ending {
    let (title, won, at) = match end {
        End::MouldWiped(t) => ("The slime is wiped out", Some(true), t),
        End::SquadWiped(t) => ("The squad is lost", Some(false), t),
        End::Overrun(t) => ("The slime overran your base", Some(false), t),
        End::Cap(s) if s > 0.5 => ("Time: you took more of the crystals", Some(true), t),
        End::Cap(s) if s < 0.5 => ("Time: the slime took more of the crystals", Some(false), t),
        End::Cap(_) => ("Time: an even race", None, t),
    };
    let mut lines = Vec::new();
    if let End::Cap(s) = end {
        lines.push(format!("You took {:.0}% of the charge gone from the crystals", s * 100.0));
    }
    lines.push(format!("Score {:+.2} (a win is over 1, a loss under -1)", g.score().unwrap_or(0.0)));
    Ending { place, title: title.into(), won, stars: None, says: String::new(), tiles: end_tiles(g, at), lines, curve: g.curve.clone(), economy: Some(Box::new(end_economy(g))), eco_tile: Some(ECO_TILE), shots: None, rate: true }
}

/// A mission's end: the cause in the title (stars when won), one sentence
/// under it saying what happened with the numbers that matter (`lead`),
/// the round's numbers, and for a starred end what earned each star
/// (`star_line`). A run's planet adds its own line (`App::model`).
pub(super) fn mission_screen(tr: &Tracker, g: &Game<GpuWorld>) -> Ending {
    let v = tr.verdict.expect("a verdict");
    use slime_mould::mould::campaign::Cause;
    let title = if v.cause == Cause::Cap {
        // A stalemate's limit (`run::limit`), or a mission's cap: the slime
        // was not beaten, whatever the star (balance review, 11-20: "Mission
        // won" over a planet still holding 22,090 walkers).
        "The slime held on".to_string()
    } else if v.stars > 0 {
        "Mission won".to_string()
    } else {
        match v.cause {
            Cause::SquadWiped => "The squad is lost",
            Cause::Overrun => "The slime took your base",
            Cause::Stuck => "Out of food",
            Cause::MouldWiped => "The slime is gone, the goal missed",
            Cause::Cap | Cause::Goal => "Out of time",
        }
        .to_string()
    };
    let lines = if v.stars > 0 { vec![star_line(tr, g, v)] } else { Vec::new() };
    Ending { place: tr.mission.name.clone(), title, won: Some(v.stars > 0), stars: Some(v.stars), says: lead(g, v), tiles: end_tiles(g, v.at), lines, curve: g.curve.clone(), economy: Some(Box::new(end_economy(g))), eco_tile: Some(ECO_TILE), shots: None, rate: true }
}

/// A fact's first letter in capitals, as the HUD's other labels (the
/// polish review, 11-24: "blob, tight · fire: defend" read as a debug line).
fn upper_first(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// What happened, one sentence with its numbers (Milestone 1's last look
/// job, Direction 2026-11-22: "each saying what happened in a sentence
/// with the numbers that matter"): when, the slime against its peak, and
/// the soldiers. It took the place of two lines that said less: the
/// slime tier's landing sentence ("It walls the crystals it holds in
/// amber...", which the landing alert says) and `Tracker::cause_line`
/// ("The mould took the larder at 0:39 with the bank empty (best 0% of
/// the goal)"), which called the slime the mould under a title calling it
/// the slime, and gave the bar's best but not the slime's size.
fn lead(g: &Game<GpuWorld>, v: slime_mould::mould::campaign::Verdict) -> String {
    use slime_mould::mould::campaign::Cause;
    let at = clock(v.at);
    let peak = g.peak.max(g.mould);
    let (left, top) = (walkers(g.mould), walkers(peak));
    let share = format!("{:.0}%", 100.0 * g.mould as f32 / peak.max(1) as f32);
    let n = g.soldiers.len();
    let lost = g.soldiers.iter().filter(|s| !s.alive).count();
    let with = match lost {
        0 => format!("with none of your {n} soldiers lost"),
        k if k == n => format!("with all {n} of your soldiers lost"),
        k => format!("with {k} of your {n} soldiers lost"),
    };
    match v.cause {
        Cause::Goal if g.mould == 0 => format!("You wiped out the slime in {at}, from a peak of {top}, {with}."),
        Cause::Goal => format!("You broke the slime in {at}, down to {left} of its {top} peak, {with}."),
        Cause::Cap => format!("The clock reached {at} with the slime still {left} strong, {share} of its {top} peak."),
        Cause::SquadWiped => format!("Your last soldier fell at {at}, with the slime {left} strong, {share} of its {top} peak."),
        Cause::Overrun => format!("The slime reached your base at {at} with no food in the bank to fight it off, {left} strong, {share} of its {top} peak."),
        Cause::Stuck => {
            let from = clock((v.at - slime_mould::mould::campaign::STUCK_END).max(0.0));
            format!("From {from} to {at} there was no food to buy a soldier or fire a shot, with the slime {left} strong.")
        }
        Cause::MouldWiped => format!("The slime is gone at {at}, but this mission's goal was the squad's, and it fell short at {:.0}%.", 100.0 * v.best),
    }
}

/// What earned each star and what the missing ones ask for ("2 stars:
/// the goal, in under 10:00; 2 or fewer soldiers lost earns the third").
/// The stars are the goal, the speed (`Rules::par`, else four fifths of
/// the cap) and the mission's bonus, as `Tracker::update` gives them.
fn star_line(tr: &Tracker, g: &Game<GpuWorld>, v: slime_mould::mould::campaign::Verdict) -> String {
    use slime_mould::mould::campaign::{two_stars, Bonus, Cause};
    let of = |n: u8| format!("{n} star{}", if n == 1 { "" } else { "s" });
    if v.cause != Cause::Goal {
        // A held-on or squad-goal end graded by the bar: half the goal.
        return format!("{}: the goal half met ({:.0}%)", of(v.stars), 100.0 * v.best);
    }
    let par = if g.rules.par > 0.0 { g.rules.par } else { two_stars(g.rules.cap) };
    let quick = v.at < par;
    let bonus = v.stars as i32 - 1 - i32::from(quick) > 0;
    let fast = format!("in under {}", clock(par));
    let extra = match tr.mission.bonus {
        Some(Bonus::LoseAtMost(k)) => Some(format!("{k} or fewer soldiers lost")),
        Some(Bonus::StolenAtMost(f)) => Some(format!("{f:.0} or less food stolen")),
        None => None,
    };
    let mut got = vec!["the goal".to_string()];
    let mut miss = Vec::new();
    if quick { got.push(fast) } else { miss.push(fast) }
    if let Some(e) = extra {
        if bonus { got.push(e) } else { miss.push(e) }
    }
    let mut line = format!("{}: {}", of(v.stars), got.join(", "));
    if !miss.is_empty() {
        let next = if v.stars == 1 && miss.len() == 2 { "the other two" } else if v.stars == 1 { "the second" } else { "the third" };
        line += &format!("; {} earn{} {next}", miss.join(" and "), if miss.len() == 1 { "s" } else { "" });
    }
    line
}

/// Game seconds as the HUD's clock ("4:07").
fn clock(t: f32) -> String {
    format!("{}:{:02}", t as u32 / 60, t as u32 % 60)
}

/// The end screen's numbers (Look and interface, 2026-11-18): how long
/// the round ran, the walkers killed, the shots and kills a shot, the
/// soldiers standing and lost, the food harvested, and the slime left
/// against its peak. Before they were one grey line, cut off at 100%.
fn end_tiles(g: &Game<GpuWorld>, at: f32) -> Vec<(String, String)> {
    let lost = g.soldiers.iter().filter(|s| !s.alive).count();
    let shots = if g.shots > 0 { format!("shots, {:.1} kills each", g.killed as f32 / g.shots as f32) } else { "shots".into() };
    vec![
        (format!("{}:{:02}", at as u32 / 60, at as u32 % 60), "played".into()),
        (grouped(g.killed as usize), "slime killed".into()),
        (grouped(g.shots as usize), shots),
        (format!("{}", g.alive()), if lost == 0 { "soldiers standing, none lost".into() } else { format!("soldiers standing, {lost} lost") }),
        // Food in, all sources; the tile opens the Economy tab (owner,
        // 2026-11-29: "How much was from pumping? How much was from
        // harvesting"). It counted `harvested` before, the bank's draw
        // alone.
        food_tile(g),
        (format!("{} of {}", walkers(g.mould), walkers(g.peak.max(g.mould))), "slime left, of its peak".into()),
    ]
}

/// Which of `end_tiles` is the food's, which opens the Economy tab.
const ECO_TILE: usize = 4;

/// The food tile: everything that came in, and the pumps' share.
fn food_tile(g: &Game<GpuWorld>) -> (String, String) {
    let l = &g.ledger;
    let got = l.got_all() - l.got_of(Got::Granted);
    let (pumped, drained) = (l.got_of(Got::Pump), l.got_of(Got::Drain));
    let what = if got < 0.5 {
        "food in".into()
    } else if pumped >= drained {
        format!("food in, {:.0}% pumped", 100.0 * pumped / got)
    } else {
        format!("food in, {:.0}% drained", 100.0 * drained / got)
    };
    (grouped(got.max(0.0).round() as usize), what)
}

/// The end card's Economy tab from the game's food ledger
/// (`larder_world::Ledger`; owner, 2026-11-29 22:53Z, picked "Build all
/// three steps" 2026-11-30 00:18Z): food in a second by source, the bank,
/// every spend at its second (those of one kind within `GROUP_S` as one
/// pin, so a queue of seven soldiers reads as one), the slime's raids, and
/// the three tables.
pub(super) fn end_economy(g: &Game<GpuWorld>) -> EndEconomy {
    let l = &g.ledger;
    let secs = l.rows.len().max(1) as f32;
    let income: Vec<[f32; 3]> = l.rows.iter().map(|r| {
        let rest = r.got_all() - r.got[Got::Pump as usize] - r.got[Got::Drain as usize] - r.got[Got::Granted as usize];
        [r.got[Got::Pump as usize], r.got[Got::Drain as usize], rest.max(0.0)]
    }).collect();
    let bank: Vec<f32> = l.rows.iter().map(|r| r.bank).collect();
    let spends = eco_spends(g, &bank);
    let raids: Vec<f32> = g.raids.sent.iter().map(|r| g.at_secs(r.tick)).collect();
    // In.
    let mut ins: Vec<EcoRow> = Vec::new();
    for k in Got::ALL {
        let food = l.got_of(k) as f32;
        if food < 0.5 {
            continue;
        }
        let colour = match k {
            Got::Pump => ECO_PUMP,
            Got::Drain => ECO_DRAIN,
            Got::KillBox => ECO_KILL,
            Got::Returned => ECO_LEECH,
            _ => ECO_REST,
        };
        ins.push(EcoRow { name: k.name().into(), colour, count: None, food, lost: 0.0 });
    }
    // Out, with what was lost: soldiers who died at the average price, and
    // buildings the slime broke at what they cost.
    let dead = g.soldiers.iter().filter(|s| !s.alive).count() as u32;
    let mut outs: Vec<EcoRow> = Vec::new();
    for k in Paid::ALL {
        let food = l.paid_of(k) as f32;
        if food < 0.5 {
            continue;
        }
        let (n, bought) = l.bought(k);
        let count = (n > 0).then_some(n);
        let lost = match k {
            Paid::Soldier if n > 0 => bought / n as f32 * dead.min(n) as f32,
            // A fallen building's price (its own account less upgrades and
            // repairs, which have rows of their own), at most the row.
            Paid::Pump | Paid::Turret | Paid::Wall | Paid::Building => fell_paid(g, k).min(food),
            _ => 0.0,
        };
        outs.push(EcoRow { name: k.name().into(), colour: eco_colour(k.key()), count, food, lost });
    }
    // Every pump's own account.
    let mut pumps: Vec<EcoPump> = Vec::new();
    for (b, bd) in g.buildings.iter().enumerate() {
        if bd.kind != slime_mould::mould::larder_world::Kind::Pump {
            continue;
        }
        let Some(bt) = l.built.get(b) else { continue };
        let Some(placed) = bt.placed.map(|t| g.at_secs(t)) else { continue };
        pumps.push(EcoPump {
            name: place_from(g.larder, bd.at).to_string(),
            placed,
            stood: bt.gone.map(|t| g.at_secs(t) - placed),
            fell: bt.fell,
            drew: bt.drew,
            paid: bt.paid,
            back: bt.back.map(|t| (g.at_secs(t) - placed).max(0.0)),
        });
    }
    // The six numbers.
    let got = (l.got_all() - l.got_of(Got::Granted)) as f32;
    let paid = (l.paid_all() - l.paid_of(Paid::Taken)) as f32;
    let price = g.rules.soldier_cost;
    let under = bank.iter().filter(|&&b| b < price).count();
    let mut run = 0usize;
    let mut longest = 0usize;
    for &b in &bank {
        run = if b < price { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let mean = if bank.is_empty() { g.bank } else { bank.iter().sum::<f32>() / bank.len() as f32 };
    let kpis = vec![
        (grouped(got.round().max(0.0) as usize), "food in".to_string()),
        (grouped(paid.round().max(0.0) as usize), "spent".to_string()),
        (grouped(g.bank.round().max(0.0) as usize), "left in the bank".to_string()),
        (grouped((got / secs * 60.0).round().max(0.0) as usize), "food a minute".to_string()),
        (format!("{:.0}%", 100.0 * under as f32 / bank.len().max(1) as f32), format!("of it under {} food, longest {}", grouped(price.round() as usize), clock(longest as f32))),
        (grouped(mean.round().max(0.0) as usize), "the bank on average".to_string()),
    ];
    // The lead: where food came from, and what it went on.
    let share = |f: f64| if got > 0.5 { (100.0 * f / f64::from(got)).round() } else { 0.0 };
    let top = outs.iter().filter(|o| !o.name.is_empty()).max_by(|a, b| a.food.total_cmp(&b.food));
    // Its sources, biggest first, those under a percent left out.
    let mut from: Vec<(f64, &str)> = [(l.got_of(Got::Pump), "pumps"), (l.got_of(Got::Drain), "draining"), (l.got_of(Got::Guard) + l.got_of(Got::KillBox) + l.got_of(Got::Returned), "the rest")].into_iter().filter(|(f, _)| share(*f) >= 1.0).collect();
    from.sort_by(|a, b| b.0.total_cmp(&a.0));
    let from: Vec<String> = from.iter().map(|(f, w)| if share(*f) >= 99.5 { format!("all from {w}") } else { format!("{:.0}% from {w}", share(*f)) }).collect();
    let mut lead = format!("{} food came in", grouped(got.round().max(0.0) as usize));
    match from.len() {
        0 => {}
        1 => lead += &format!(", {}", from[0]),
        n => lead += &format!(", {} and {}", from[..n - 1].join(", "), from[n - 1]),
    }
    if let (Some(t), true) = (top, paid > 0.5) {
        lead += &format!("; {:.0}% of what you spent went on {}", 100.0 * t.food / paid, t.name.to_lowercase());
    }
    lead += ".";
    EndEconomy { lead, kpis, income, bank, spends, raids, ins, outs, pumps }
}

/// Where a place is from the base ("north-east").
fn place_from(from: (f32, f32), to: (f32, f32)) -> &'static str {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if dx.hypot(dy) < 8.0 {
        return "by the base";
    }
    compass(dy.atan2(dx).to_degrees())
}

/// The ledger's spends for a chart: a kind's within `GROUP_S` of its last
/// as one (a queue of seven soldiers is one pin), a refund apart, each
/// with the bank at the end of its last second (`bank`, a second each).
fn eco_spends(g: &Game<GpuWorld>, bank: &[f32]) -> Vec<EcoSpend> {
    const GROUP_S: f32 = 2.5;
    let l = &g.ledger;
    let bank_at = |t: f32| bank.get((t.max(0.0) as usize).min(bank.len().saturating_sub(1))).copied().unwrap_or(g.bank);
    // Spends, a kind's within GROUP_S of its last as one; a refund apart.
    let mut spends: Vec<(EcoSpend, Paid, u32, f32)> = Vec::new();
    for sp in &l.spends {
        let t = g.at_secs(sp.tick);
        match spends.last_mut() {
            Some((e, k, n, last)) if *k == sp.what && (e.food > 0.0) == (sp.food > 0.0) && t - *last <= GROUP_S => {
                e.food += sp.food;
                *n += 1;
                *last = t;
            }
            _ => spends.push((EcoSpend { t, colour: eco_colour(sp.what.key()), food: sp.food, what: String::new(), bank: 0.0 }, sp.what, 1, t)),
        }
    }
    spends.into_iter().map(|(mut e, k, n, last)| {
        let one = k.one();
        e.what = match (n, e.food < 0.0) {
            (_, true) => format!("{one} refunded"),
            (1, _) => one.to_string(),
            (n, _) => format!("{n} {}", plural(one)),
        };
        e.bank = bank_at(last);
        e
    }).collect()
}

/// The Food panel's numbers (2026-11-30): what came in over the last 3
/// seconds by source (the top bar's rate, split: 2026-12-05), the last two
/// minutes, the last spends, what the bank buys now and how soon the next
/// soldier is, and the sum that makes the bank.
/// The seconds the top bar's food rate and the Food panel read over.
/// Three, the owner's pick of 2026-12-05 06:46Z ("They should both be
/// last 3 seconds").
const FOOD_RATE_SECS: usize = 3;

pub(super) fn food_panel(g: &Game<GpuWorld>) -> FoodPanel {
    let l = &g.ledger;
    // In `FOOD_SOURCES` order; food given from outside the rules (scenes,
    // films) is left out here and in the top bar alike.
    let by = |v: [f32; Got::N]| [Got::Pump, Got::Drain, Got::Guard, Got::KillBox, Got::Returned].map(|k| v[k as usize].max(0.0));
    let now = by(g.income_now(FOOD_RATE_SECS));
    let from = l.rows.len().saturating_sub(120);
    let strip: Vec<[f32; 5]> = l.rows[from..].iter().map(|r| by(r.got)).collect();
    let strip_bank: Vec<f32> = l.rows[from..].iter().map(|r| r.bank).collect();
    let bank: Vec<f32> = l.rows.iter().map(|r| r.bank).collect();
    let mut spends = eco_spends(g, &bank);
    spends.reverse();
    spends.truncate(6);
    let price = g.rules.soldier_cost.max(1.0);
    let rate: f32 = now.iter().sum();
    let n = (g.bank / price).floor() as u32;
    let afford = match n {
        0 if rate > 0.05 => format!("A soldier ({}) in {} at this rate", grouped(price as usize), clock((price - g.bank) / rate)),
        0 => format!("A soldier costs {}: nothing coming in", grouped(price as usize)),
        1 => "Enough for a soldier".to_string(),
        n => format!("Enough for {n} soldiers"),
    };
    let got = l.got_all() as f32;
    let paid = l.paid_all() as f32;
    let sum = format!("{} at landing + {} in − {} out = {}", grouped(l.start.round().max(0.0) as usize), grouped(got.round().max(0.0) as usize), grouped(paid.round().max(0.0) as usize), grouped(g.bank.round().max(0.0) as usize));
    FoodPanel { bank: g.bank, now, strip, strip_bank, t: g.at_secs(g.world.ticks()), spends, afford, sum }
}

/// What the slime broke of a kind of building, at what each cost.
fn fell_paid(g: &Game<GpuWorld>, k: Paid) -> f32 {
    let l = &g.ledger;
    l.spends.iter().filter(|s| s.what == k && s.food > 0.0).filter(|s| s.building.is_some_and(|b| l.built.get(b as usize).is_some_and(|bt| bt.fell))).map(|s| s.food).sum()
}

/// A spend's word for more than one ("Soldier" → "soldiers").
fn plural(one: &str) -> String {
    let low = one.to_lowercase();
    if low.ends_with('s') || low.ends_with('g') {
        low
    } else {
        format!("{low}s")
    }
}

/// Walkers as the top bar counts them from 10,000 ("42.3k"), else whole
/// ("1,558").
fn walkers(n: usize) -> String {
    // From 100,000 whole thousands: the last planet's "153.9k of 180.5k"
    // ran out of its tile (end screens, 2026-11-22).
    if n >= 100_000 {
        format!("{}k", (n as f32 / 1000.0).round())
    } else if n >= 10_000 {
        thousands(n)
    } else {
        grouped(n)
    }
}

/// The meter's Shots page and tab (the gun range overhaul, 2026-12-01):
/// the planet's `FightTally` as the card shows it. Kills a second go in at
/// most `RATE_COLS` columns, each the mean of its seconds; a squad gets a
/// table when it fired, a row for each fused shot that fired or killed,
/// named from its loadout now (`Rounds::casts_of`).
pub(super) fn end_shots(t: &FightTally, g: &Game<GpuWorld>) -> EndShots {
    const RATE_COLS: usize = 120;
    let secs = t.seconds.len();
    let per = secs.div_ceil(RATE_COLS).max(1);
    let rate: Vec<[f32; tally::CAUSES]> = t
        .seconds
        .chunks(per)
        .map(|ch| {
            let mut v = [0.0f32; tally::CAUSES];
            for sec in ch {
                for (k, n) in sec.kills.iter().enumerate() {
                    v[k] += *n as f32;
                }
            }
            v.map(|x| x / ch.len() as f32)
        })
        .collect();
    let total = t.total();
    let (fired, hits) = (t.fired(), t.hits());
    let causes = t.kills;
    let top = (0..tally::CAUSES).max_by_key(|&k| causes[k]).filter(|&k| causes[k] > 0);
    let lead = match top {
        Some(k) => format!(
            "{} shots, {} hits each; {} walkers killed, {:.0}% by {}.",
            grouped(fired as usize),
            tally::hits_each(hits, fired),
            grouped(total as usize),
            100.0 * causes[k] as f32 / total.max(1) as f32,
            slime_mould::world::ui::CAUSE_NAMES[k].to_lowercase()
        ),
        None if fired > 0 => format!("{} shots and nothing killed yet.", grouped(fired as usize)),
        None => "No shots yet.".to_string(),
    };
    // A planet carried on from its save counts from there.
    let lead = if t.t0 >= 1.0 { format!("Since you carried on at {}: {lead}", clock(t.t0)) } else { lead };
    let hp = g.rules.hp.max(1.0);
    let kpis = vec![
        (grouped(total as usize), "walkers killed".to_string()),
        (format!("{:.1}", t.mean_rate()), "kills a second, on average".to_string()),
        (grouped(fired as usize), "shots fired".to_string()),
        (tally::hits_each(hits, fired), "hits a shot (pierce and split hit more than once)".to_string()),
        (format!("{:.1}", t.hp_lost / hp), "soldiers' worth of health lost".to_string()),
    ];
    // A shot's kills are its strikes' and its bursts' (the review,
    // 2026-12-02: strikes alone made a Blast shot look weak), each pop
    // credited to the squad and slot that let it out (`Pop::by`, the
    // review's E; before, a payload's bursts went to the first squad and
    // slot casting it, turrets' and devices' too).
    let squads = t
        .squads
        .iter()
        .enumerate()
        .filter(|(_, sq)| sq.iter().any(|c| c.fired > 0))
        .map(|(q, sq)| {
            let casts = g.rounds.casts_of(g, q);
            let cards = g.rounds.cards_of(g, q);
            let rows = sq
                .iter()
                .enumerate()
                .filter(|(_, c)| c.fired > 0 || c.kills > 0 || c.bursts > 0)
                .map(|(c, x)| ShotsRow { name: super::rangebox::cast_name(&casts, &cards, c), ink: slime_mould::world::ui::shot_ink(c), fired: x.fired, hits: x.hits, kills: x.kills + x.bursts, flight: x.mean_flight() })
                .collect();
            ShotsSquad { name: format!("Squad {} · {}", q + 1, capital(&g.gun(q).title())), rows }
        })
        .collect();
    EndShots { lead, kpis, rate, per: per as f32, length: secs as f32, from: t.t0, causes, squads }
}

/// A count with its thousands set off ("12,630").
pub(super) fn grouped(n: usize) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub(super) fn summary(g: &Game<GpuWorld>) -> String {
    format!("{} soldiers left, {:.0} food harvested, {} slime killed with {} shots, {} walls", g.alive(), g.harvested, thousands(g.killed as usize), g.shots, g.walls)
}

/// A turret's lamp from the game's state: dark while rising or with no
/// mould in reach, red when the bank can't pay for a shot (`Rules::price`;
/// shots are free by default, so a turret is never dry then), amber when
/// it has mould to shoot at (`Building::aim`, as `Game` fires).
pub(super) fn turret_state<W: World>(g: &Game<W>, b: &Building) -> u32 {
    if !b.up() {
        TURRET_IDLE
    } else if g.bank < g.rules.price {
        TURRET_DRY
    } else if b.aim.is_some() && b.dense >= g.rules.aim_min {
        TURRET_TRACKING
    } else {
        TURRET_IDLE
    }
}

/// An order line from `from` through each order's point: the first as a
/// line, each queued one (Shift) a fainter line ending in a small ring, so a
/// queue of moves reads as the whole path. Red for fighting (attack-move,
/// the core), white else. `homing`: the first order is a harvest carrying
/// home, so it heads for the larder. A first order closer than a dish
/// cell (a squad settling where it was let go) draws nothing.
fn order_chain(marks: &mut Marks, g: &Game<GpuWorld>, from: (f32, f32), orders: impl Iterator<Item = (Order, bool)>, homing: bool, sc: f32) {
    let mut from = from;
    for (n, (o, queued)) in orders.enumerate() {
        let to = match o {
            Order::Move(x, y) | Order::Fight(x, y) => Some((x, y)),
            Order::Clear(..) if n == 0 && homing => Some(g.larder),
            Order::Clear(x, y) => Some((x, y)),
            Order::Attack => Some(g.core),
            Order::Burn(a, b) => Some(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
            Order::Guard(x, y) => Some((x, y)),
            // A wall: the near point of its line, where they really walk.
            Order::Build(b) => g.build_spot(b, from),
            Order::Hold => None,
        };
        let Some(to) = to else { continue };
        if n == 0 && !queued && (to.0 - from.0).hypot(to.1 - from.1) < sc {
            continue;
        }
        let later = n > 0 || queued;
        let a = if later { 150 } else { 210 };
        let colour = if matches!(o, Order::Attack | Order::Fight(..)) { [255, 110, 110, a] } else { [255, 255, 255, a - 20] };
        marks.line(from, to, 2.0, colour);
        marks.ring(to, if later { 1.0 } else { 1.4 } * sc, colour);
        from = to;
    }
}

/// Dish cells from the last move sent's point within which a leg reads
/// its kept map (`order_path`'s `kept`): squads sent side by side stand
/// this far apart at most at a wide spread.
pub(super) const KEPT_NEAR: f32 = 60.0;

/// **A squad's planned path** (owner 2026-11-28 07:09Z: "Could we improve
/// the visual of the squads planned path?"; of a solid route line, marching
/// chevrons and dots a walking second apart, all filmed in the game, he
/// picked the chevrons at 07:29Z; page in `Reports/path-look-2026-11-28/`):
/// for each order, chevrons along the way the squad will really walk
/// (`Game::route`), drifting toward the goal, cream on a dark pen as the
/// selection ring is; red for fighting. The current leg is brighter, a
/// queued one (Shift) fainter with its number at its goal. Each goal is a
/// ring with a dot, a fight's a ring with a crosshair.
/// Before, `order_chain` drew a one-pixel dotted line straight to each
/// goal, through water and rock the squad walked round; it lost itself on
/// bright slime and at 4K. `ui` is the HUD's scale, so the pens keep their
/// size on screen. The goal mark is where the formation ghost of a held
/// order goes (the formations thread, 2026-11-28).
///
/// `preview`: a held move's walking map and its point (`RoutePreview`,
/// owner 2026-11-29 06:11Z: "Show the route line while the button is held,
/// not only after letting go."), which the route is read down instead of
/// the game's maps (`Game::route_on`).
///
/// `kept`: the last move sent's map and its point (`SquadInput::sent`), read
/// down for a leg to near that point that the game's maps don't serve yet
/// (owner 2026-12-11 23:13Z: the route showed as the crow flies till the
/// squad began to walk, and not at all while paused).
#[allow(clippy::too_many_arguments)]
fn order_path(marks: &mut Marks, g: &Game<GpuWorld>, q: usize, from: (f32, f32), orders: impl Iterator<Item = (Order, bool)>, zoom: f32, ui: f32, preview: Option<(&[u32], (f32, f32))>, kept: Option<(&[u32], (f32, f32))>) {
    let sc = g.world.scale();
    // Screen pixels between chevrons, and how fast they drift, at 100%.
    const GAP: f32 = 22.0;
    const DRIFT: f32 = 26.0;
    // Most chevrons a leg: a longer leg spaces them out. Each is 4 marks
    // (`MAX_MARKS` is 4,096 for the whole frame).
    const MOST: f32 = 60.0;
    const INK: [u8; 4] = [14, 13, 10, 150];
    let px = 1.0 / zoom.max(1e-3);
    let pen = (2.0 * ui).round().max(2.0) as u32;
    let ink = pen + 2;
    let t = g.time();
    let mut from = from;
    for (n, (o, queued)) in orders.enumerate() {
        let to = match o {
            Order::Move(x, y) | Order::Fight(x, y) | Order::Clear(x, y) | Order::Guard(x, y) => Some((x, y)),
            Order::Attack => Some(g.core),
            Order::Burn(a, b) => Some(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
            // A wall: the near point of its line, where they really walk.
            Order::Build(b) => g.build_spot(b, from),
            Order::Hold => None,
        };
        let Some(to) = to else { continue };
        if n == 0 && !queued && (to.0 - from.0).hypot(to.1 - from.1) < sc {
            continue;
        }
        let later = n > 0 || queued;
        let fight = matches!(o, Order::Attack | Order::Fight(..));
        let hue = if fight { [255, 120, 105] } else { [250, 246, 228] };
        let a = if later { 165.0 } else { 235.0 };
        let pts = match preview {
            Some((map, goal)) => g.route_on(map, goal, from, to),
            None => match kept {
                // A squad linked to the one commanded stands off the point
                // (`Game::link_offsets`); `route_on` leaves the map once it
                // can walk straight to its own spot. Read down the kept map
                // for the whole walk, not only till the game has its own:
                // the game swaps maps as it goes (near maps, slices), and
                // the line jumped with each swap (owner 2026-12-12 04:55Z:
                // "it isn't stable when moving and shifts around"). Only for
                // the walk now under way: a drain, a build or a queued leg
                // went down the old map to its goal and then on (04:54Z:
                // "crazy path when draining").
                Some((map, goal)) if !later && matches!(o, Order::Move(..) | Order::Fight(..) | Order::Guard(..)) && (to.0 - goal.0).hypot(to.1 - goal.1) <= KEPT_NEAR * g.world.scale() => g.route_on(map, goal, from, to),
                _ => g.route(q, from, to, !later),
            }
        };
        let total: f32 = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        let gap = (GAP * ui * px).max(total / MOST);
        let arm = 5.0 * ui * px;
        let mut next = (t * DRIFT * ui * px) % gap;
        let mut done = 0.0;
        for w in pts.windows(2) {
            let (p0, p1) = (w[0], w[1]);
            let l = (p1.0 - p0.0).hypot(p1.1 - p0.1);
            if l < 1e-4 {
                continue;
            }
            let u = ((p1.0 - p0.0) / l, (p1.1 - p0.1) / l);
            while next <= done + l {
                let d = next;
                next += gap;
                // Out of the squad's middle and short of the goal's ring.
                let left = total - d;
                if left < 10.0 * ui * px {
                    continue;
                }
                let fade = (d / (18.0 * ui * px)).clamp(0.0, 1.0) * (left / (30.0 * ui * px)).clamp(0.35, 1.0);
                if fade <= 0.02 {
                    continue;
                }
                let tip = (p0.0 + u.0 * (d - done), p0.1 + u.1 * (d - done));
                let ends = [-1.0f32, 1.0].map(|side| (tip.0 - (u.0 + u.1 * side) * arm, tip.1 - (u.1 - u.0 * side) * arm));
                let c = [hue[0], hue[1], hue[2], (a * fade) as u8];
                let k = [INK[0], INK[1], INK[2], (INK[3] as f32 * fade) as u8];
                for e in ends {
                    marks.stroke(tip, e, ink, k);
                }
                for e in ends {
                    marks.stroke(tip, e, pen, c);
                }
            }
            done += l;
        }
        // The goal.
        let c = [hue[0], hue[1], hue[2], a as u8];
        let rr = if later { 5.0 } else { 7.0 } * ui;
        marks.ring_thin(to, rr + ui, 1.5 * ui + 1.0, INK);
        marks.ring_thin(to, rr, 1.5 * ui, c);
        if fight {
            for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let (a0, a1) = ((rr + 2.0 * ui) * px, (rr + 6.0 * ui) * px);
                marks.stroke((to.0 + dx * a0, to.1 + dy * a0), (to.0 + dx * a1, to.1 + dy * a1), pen, c);
            }
        } else {
            marks.push(slime_mould::world::Mark::new(slime_mould::world::Shape::Disc, to, (1.6 * ui, 1.6 * ui), c));
        }
        if later {
            let fs = ui.round().max(1.0);
            marks.label(to, (rr + 3.0 * ui, -3.5 * fs), &format!("{}", n + 1), fs, c);
        }
        from = to;
    }
}

/// Turret `k` (`Marks::turret`), drawn `half` world units, and the light
/// of its shot at the muzzle, as a soldier's lights the ground.
fn turret_mark(marks: &mut Marks, lights: &mut Vec<Light>, looks: &[BuildingLook], g: &Game<GpuWorld>, k: usize, half: f32) {
    let b = &g.buildings[k];
    let look = looks.get(k).copied().unwrap_or_default();
    let built = if b.up() { 1.0 } else { b.built };
    let fl = look.shot / TURRET_SHOT;
    let m = (b.at.0 + look.facing.cos() * half * 1.8, b.at.1 + look.facing.sin() * half * 1.8);
    // Its muzzle flash, under the head so the barrels cover its root (gun
    // look, 2026-11-15), as a soldier's: a rifle's jets in a plain shot's
    // gold, for the first `FLASH` of the kick.
    let jf = ((look.shot - (TURRET_SHOT - FLASH)) / FLASH).clamp(0.0, 1.0);
    if jf > 0.0 {
        marks.muzzle_flash(m, half * 0.9, look.facing, 0, k as u32 * 13, jf, flame(&card_look(None)), MUZZLE_CORE);
    }
    if b.kind == Kind::Mortar {
        marks.mortar(b.at, half, built, b.hp / b.max_hp.max(1.0), look.facing, fl, turret_state(g, b));
    } else if b.kind == Kind::Sprayer {
        marks.sprayer(b.at, half, built, b.hp / b.max_hp.max(1.0), look.facing, fl, turret_state(g, b));
    } else if b.kind == Kind::Hunter {
        marks.hunter(b.at, half, built, b.hp / b.max_hp.max(1.0), look.facing, fl, turret_state(g, b));
    } else {
        marks.turret(b.at, half, built, b.hp / b.max_hp.max(1.0), look.facing, fl, turret_state(g, b));
    }
    if fl > 0.0 {
        let sc = g.world.scale();
        lights.push(Light { at: m, reach: MUZZLE_LIGHT * sc, lift: 3.0, colour: [255.0, 220.0, 170.0], strength: 0.6 * fl });
    }
}

/// The endless mode's pill card (`Game::endless_now`).
const ENDLESS_CARD: &str = "Endless: the slime comes in waves for your beacon. Build walls, turrets and pumps between waves; the game ends when the beacon falls.";
/// Its card between waves, when a click calls the next (`Game::call_wave`).
const ENDLESS_CALL: &str = "Click or press N to call the wave now: it comes as soon as the nests refill, and you get the food your pumps would have made meanwhile and a shop point for every 2 seconds skipped.";

/// A building's mark colour; None for walls, which the world draws.
pub(super) fn building_colour(k: Kind) -> Option<[u8; 4]> {
    match k {
        Kind::Turret => Some([150, 200, 255, 255]),
        Kind::Mortar => Some([190, 175, 255, 255]),
        Kind::Sprayer => Some([150, 235, 200, 255]),
        Kind::Hunter => Some([255, 170, 150, 255]),
        Kind::Lure => Some([255, 196, 90, 255]),
        Kind::Pump => Some([90, 220, 230, 255]),
        Kind::Outpost => Some([214, 196, 150, 255]),
        Kind::Siren => Some([255, 120, 120, 255]),
        Kind::Beacon => Some([120, 220, 255, 255]),
        Kind::Wall { .. } => None,
    }
}

pub(super) fn crystal_name(i: usize) -> String {
    if i == 0 {
        "The slime's home crystal".into()
    } else {
        format!("Crystal {i}")
    }
}

/// An order in a few words, for the squad strip's queue.
fn order_word(o: Order) -> &'static str {
    match o {
        Order::Hold => "hold",
        Order::Move(..) => "move",
        Order::Fight(..) => "attack-move",
        Order::Clear(..) => "drain a crystal",
        Order::Build(..) => "build",
        Order::Burn(..) => "burn a line",
        Order::Guard(..) => "guard",
        Order::Attack => "attack the core",
    }
}

pub(super) fn stance_name(s: Stance) -> &'static str {
    match s {
        Stance::HoldFire => "hold fire",
        Stance::Defend => "defend",
        Stance::Free => "free fire",
    }
}

/// A round's map for the window's title, opening alert and end card: a
/// generated planet by its own name ("Vesk, a fen planet (planet 3)"),
/// any other map as `title_case` says it. In a run, `step` is the run's
/// planet (its step on the star map), which the landing and mission cards
/// count by: the map's own depth is its place on the difficulty curve,
/// and until 2026-12-10 a step-6 planet's end card read "(PLANET 4)"
/// beside landing cards reading "Planet 6 of 12" (the roadmap review).
pub(super) fn map_title(name: &str, seed: u64, step: Option<u32>) -> String {
    match slime_mould::mould::levelgen::spec_planet(name, seed) {
        Some(Ok(p)) => match step {
            Some(d) => format!("{}, a {} planet (planet {d} of {})", p.name, p.biome.name(), slime_mould::mould::run::PLANETS),
            None => format!("{}, a {} planet (planet {})", p.name, p.biome.name(), p.depth),
        },
        _ => title_case(name),
    }
}

/// A map's name as part of a file name: no folders, and no colons
/// (`planet:3:42`), which Windows refuses.
pub(super) fn file_part(name: &str) -> String {
    name.replace(['/', '\\'], "_").replace(':', "-")
}

pub(super) fn title_case(s: &str) -> String {
    let s = s.rsplit('/').next().unwrap_or(s);
    let mut c = s.chars();
    match c.next() {
        Some(f) => format!("The {}{}", f.to_uppercase(), c.as_str()),
        None => String::new(),
    }
}

/// "trap" as "Trap".
pub(super) fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

pub(super) fn thousands(n: usize) -> String {
    if n >= 10_000 {
        format!("{:.1}k", n as f32 / 1000.0)
    } else {
        format!("{n}")
    }
}

impl App {
    /// The look's ground from the world's cells: once a game second (the
    /// crystals drain, the walls wear), and at once when a wall goes up.
    ///
    /// The crystal and wall cells' charge and health come from a gather
    /// started on one frame and taken on a later one, one to a few frames
    /// on (performance thread, 2026-11-22). The read used to wait for
    /// the GPU's whole queue, the view of the frame before among it: at 4K
    /// on the 1070 that was 3-5 ms a refresh and up to 13 ms, the larger
    /// part of the once-a-second hitch with the step's own read-back.
    pub(super) fn refresh_ground(&mut self) {
        let t0 = Instant::now();
        let took = self.take_ground();
        let (Some(g), Some(_)) = (&self.game, &self.ground) else { return };
        let t = g.time();
        // The timed refresh still starts its read on a frame between steps,
        // up to a second late: on software Vulkan a submit runs behind the
        // queue's work, and one behind a step in shares took 20-46 ms there
        // (0.7 ms between steps, 11-22). A new wall starts at once.
        let late = t - self.ground_at;
        if (late < GROUND_EVERY || (g.in_flight() && late < 2.0 * GROUND_EVERY)) && g.walls == self.ground_walls {
            if took {
                self.note_ground(t0, 0.0);
            }
            return;
        }
        let e = &g.world.e;
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
        let floats = |b: Vec<u8>| -> Vec<f32> { b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
        let d = &e.dish;
        let any_wall = d.wall.iter().any(|&w| w);
        let cells = d.w * d.h;
        let is_wall = |i: usize| d.wall.get(i).copied().unwrap_or(false);
        let mut read = 0.0;
        if self.codes.len() != cells || self.wall_mask.len() != cells {
            // A new world: every cell, read back and waited for (once).
            let charge = floats(read_back(&e.device, &e.queue, &e.charge));
            let health = any_wall.then(|| floats(read_back(&e.device, &e.queue, &e.health)));
            read = ms(t0);
            self.codes = ground_codes(g, &self.depth, Some(&charge), health.as_deref());
            if let Some(buf) = &self.ground {
                e.queue.write_buffer(buf, 0, &self.codes.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>());
            }
            self.live = live_cells(g, &self.live);
            self.wall_mask = (0..cells).map(is_wall).collect();
        } else {
            // A wall went up (technical lead, 2026-11-14: rebuilding every
            // cell for it was the 25-32 ms hitch at 6x a planet's area, and
            // the AI and the player both raise walls in play): its cells
            // join the gathered ones, and the 32-cell tiles it touches are
            // re-marked (`mark_far_box`) when the gather's codes are in,
            // each grown by the mark's reach.
            if g.walls != self.ground_walls {
                let changed: Vec<usize> = (0..cells).filter(|&i| is_wall(i) != self.wall_mask[i]).collect();
                if !changed.is_empty() {
                    for &i in &changed {
                        self.wall_mask[i] = is_wall(i);
                    }
                    // A new gather drops the old one's read, so its tiles
                    // wait for the new one's.
                    let mut tiles = std::mem::take(&mut self.live.tiles);
                    self.live = live_cells(g, &self.live);
                    tiles.extend(changed.iter().map(|&i| ((i % d.w) / WALL_TILE, (i / d.w) / WALL_TILE)));
                    tiles.sort_unstable();
                    tiles.dedup();
                    self.live.tiles = tiles;
                    // A cell that stopped being a wall (the CPU dish's
                    // rubble; the GPU's walls wear to rubble but stay
                    // walls) and holds no crystal: its code from the dish.
                    let f = look::Fields { agar: &d.agar, rock: &d.rock, wet: &d.wet, wall: &d.wall, crystal: &d.pile_of, soil: &d.soil, elev: &d.elev, crag: &d.crag, scree: &d.scree, ..Default::default() };
                    for &i in changed.iter().filter(|&&i| !is_wall(i) && d.pile_of.get(i).copied().unwrap_or(0) == 0) {
                        self.codes[i] = look::cell(&f, i, self.depth.get(i).copied().unwrap_or(0));
                    }
                }
            }
            // Once a game second: only the crystal and wall cells, gathered
            // alone, and only the runs where a code changed written
            // (technical lead, 2026-11-14: the whole field read back and
            // rebuilt took 4.6 ms at today's area and 32.9 ms at 6x on
            // the 1070, a dropped frame a second from 4x).
            match &self.live.gather {
                Some(q) => q.start(&e.device, &e.queue, &e.charge, &e.health),
                None => {
                    (self.ground_at, self.ground_walls) = (t, g.walls);
                    self.apply_ground(Vec::new(), Vec::new());
                    self.note_ground(t0, read);
                    return;
                }
            }
        }
        (self.ground_at, self.ground_walls) = (t, g.walls);
        self.note_ground(t0, read);
    }

    /// The gather's read, if it is in: the codes it changes, written.
    fn take_ground(&mut self) -> bool {
        let Some(g) = &self.game else { return false };
        let Some(got) = self.live.gather.as_ref().and_then(|q| q.take(&g.world.e.device)) else { return false };
        self.apply_ground(got.0, got.1);
        true
    }

    /// The crystal and wall cells' codes from their gathered `charge` and
    /// `health` (bytes, in `live.cells`' order; empty with no live cells),
    /// then the raised walls' tiles marked again.
    fn apply_ground(&mut self, charge: Vec<u8>, health: Vec<u8>) {
        let (Some(g), Some(buf)) = (&self.game, &self.ground) else { return };
        let e = &g.world.e;
        let d = &e.dish;
        let floats = |b: Vec<u8>| -> Vec<f32> { b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
        let any_wall = d.wall.iter().any(|&w| w);
        let (charge, health) = (floats(charge), any_wall.then(|| floats(health)));
        let write = |codes: &[u32], a: usize, b: usize| e.queue.write_buffer(buf, a as u64 * 4, &codes[a..b].iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>());
        // Rows of changed cells written as runs: a crystal eaten
        // changes a few rows of it, not the buffer.
        let dirs = wall_dirs(g);
        let mut run: Option<(usize, usize)> = None;
        for (k, &i) in self.live.cells.iter().enumerate() {
            let i = i as usize;
            let c = live_code(g, &self.depth, &dirs, i, self.codes[i], charge[k], health.as_ref().map(|h| h[k]));
            if c == self.codes[i] {
                continue;
            }
            self.codes[i] = c;
            run = match run {
                Some((a, b)) if b == i => Some((a, i + 1)),
                _ => {
                    if let Some((a, b)) = run {
                        write(&self.codes, a, b);
                    }
                    Some((i, i + 1))
                }
            };
        }
        if let Some((a, b)) = run {
            write(&self.codes, a, b);
        }
        // The new walls' tiles, marked again and written row by row.
        let r = look::FAR_REACH;
        for (tx, ty) in std::mem::take(&mut self.live.tiles) {
            let xs = ((tx * WALL_TILE).saturating_sub(r), ((tx + 1) * WALL_TILE + r).min(d.w));
            let ys = ((ty * WALL_TILE).saturating_sub(r), ((ty + 1) * WALL_TILE + r).min(d.h));
            look::mark_far_box(d.w, &mut self.codes, xs, ys);
            for y in ys.0..ys.1 {
                write(&self.codes, y * d.w + xs.0, y * d.w + xs.1);
            }
        }
    }

    /// A refresh's cost since `t0`, `read` ms of it a read-back waited for
    /// (the bench prints them).
    fn note_ground(&mut self, t0: Instant, read: f64) {
        let (n, sum, most, most_read) = self.ground_cost;
        let all = t0.elapsed().as_secs_f64() * 1e3;
        self.ground_cost = (n + 1, sum + all, most.max(all), most_read.max(read));
    }

    /// Waits for a started gather and takes it (tests: the codes then
    /// match the cells as they stood when it began).
    #[cfg(test)]
    pub(super) fn settle_ground(&mut self) {
        if let Some(g) = &self.game {
            if self.live.gather.as_ref().is_some_and(|q| q.pending()) {
                g.world.e.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
                self.take_ground();
            }
        }
    }

    pub(super) fn marks(&mut self) {
        self.marks.clear();
        let between = self.between();
        let Some(g) = &self.game else { return };
        let sc = g.world.scale();
        let zoom = self.camera.zoom;
        // The wildlife (Scott's card 12-08: grazers, birds and fish): fish
        // and the animals on the ground first, under everything the
        // squad is and does; the birds in the air after the soldiers.
        let t_wild = g.time() + between * g.rules.frame_ticks as f32 / g.rules.tps as f32;
        super::wildlife::frame(&mut self.wildlife, g, &self.depth, t_wild);
        // Only those on screen (each animal's body and shadow within it).
        let cam = &self.camera;
        let seen = |a: &slime_mould::world::fauna::Drawn| {
            // 2.0: a raptor's fingers reach 1.35 body lengths out, a
            // standing wader's bill 1.45, the strider's side-view shadow
            // 1.95 (12-12)
            let m = 2.0 * a.size + a.shadow + 2.0;
            let (x1, y1) = (cam.x + cam.screen.0 / cam.zoom, cam.y + cam.screen.1 / cam.zoom);
            a.at.0 > cam.x - m && a.at.0 < x1 + m && a.at.1 > cam.y - m && a.at.1 < y1 + m
        };
        if let Some(w) = &self.wildlife {
            use slime_mould::world::marks::AnimalPart;
            // The barrens' striders' long side-view shadows first, under
            // every body: a mark claims its pixels whole, shadow and
            // body, so drawn with its body a strider's shadow cut away
            // the grazers it fell over (the 12-12 review).
            use slime_mould::world::fauna::GRAZER;
            let strider = |a: &slime_mould::world::fauna::Drawn| a.kind == GRAZER && a.kin == 1;
            for a in w.ground.iter().filter(|a| strider(a) && seen(a)) {
                self.marks.animal(a, AnimalPart::Shadow, w.fade);
            }
            for a in w.ground.iter().filter(|a| seen(a)) {
                self.marks.animal(a, if strider(a) { AnimalPart::Body } else { AnimalPart::Whole }, w.fade);
            }
            // The birds' shadows on the ground, under the squad.
            for a in w.air.iter().filter(|a| seen(a)) {
                self.marks.animal(a, AnimalPart::Shadow, w.fade);
            }
        }
        // The squad's look and its barrels' mouths, by the run's Armour.
        let skin = armour_skin(self.run.as_ref().map_or(0, |r| r.level_of("hp")));
        let mouth = MUZZLE[skin as usize];
        // The larder (the squad's base: bought soldiers stand there and
        // carried food is banked there) and the core's ring (stand in it
        // with no mould near for 5 s to take it). Game objects, not the
        // simulation, so marks.
        if g.rules.larder {
        // The larder is a sprite in soldier A's style (art review
        // 2026-11-14: it was a plain beige square), drawn from the game's
        // state: its charge cells lit while the bank holds food, darkening
        // as the mould holds it with the bank dry (the overrun count). The
        // faint ring is the ground a walker must reach to hold it. Drawn
        // 2.2 dish cells (was 1.6) since the buildings went soldier-scale
        // (11-14), so the store stays bigger than an outpost.
        self.marks.building_pulse(g.larder, 2.2 * sc, LARDER_SPRITE, 1.0, 1.0 - g.overrun_share(), g.bank >= 1.0, self.banked / BANKED);
        self.marks.ring(g.larder, 3.0 * sc, [214, 196, 150, 90]);
        } else {
            // No larder (the squad mode): each guarded crystal's ring, the
            // game's count of who holds it (`Game::guarded`).
            for &i in &g.guarded {
                let c = g.world.crystals()[i].0;
                self.marks.ring(c, g.world.crystal_r(i) + 2.0 * sc, [94, 214, 132, 170]);
            }
        }
        // The squads' number plates, drawn after every figure (Look A,
        // 11-28): pushed here they went under the soldiers drawn later,
        // and at zoom 12 on planet 4 a neighbour's gun barrel lay across
        // the selected squad's "1 *".
        let mut plates: Vec<OverLabel> = Vec::new();
        if g.rules.squads {
            // Each squad's number over its middle (the key that controls
            // it: its id + 1, kept while it lives), the controlled one bright,
            // the rest "auto": they run on their own orders (owner
            // 2026-11-15 02:58Z: "easier to confirm that the squad is now
            // running on its own"). A squad linked with the controlled one
            // is commanded with it, so it is not auto.
            for q in g.live_squads() {
                let n = q;
                if let Some(m) = g.middle(q) {
                    let lit = g.active == Some(q);
                    // A rescue's dug-out (Enemy's #891): it takes no orders,
                    // so "auto" told the player it could be commanded. Its
                    // plate says what it is, in the rescue's cream (11-28).
                    let dug = g.rescue.as_ref().is_some_and(|r| r.live() && g.members(q).iter().any(|&k| r.pinned(k)));
                    // Aimed fire's heat is not on the plate (owner 12-04:
                    // "the overheat indicator text is horrible"): it is the
                    // gun panel's heat strip (`ui::GunHeat`) and the glow of
                    // the barrels and the shots. From 12-03 the plate read
                    // "1 * hot 79%" and "jammed" in the heat's colour.
                    let colour = if dug {
                        slime_mould::world::ui::RESCUE
                    } else if lit {
                        [255, 255, 255, 255]
                    } else {
                        [200, 210, 220, 170]
                    };
                    let label = format!("{}{}", n + 1, if dug { " dug in" } else if lit { " *" } else if g.leads(q) { "" } else { " auto" });
                    // Above its topmost soldier, so the soldiers' sprites
                    // don't cover the number (the longer "N auto" label of
                    // 11-15 showed only its tail over a spread squad). Over
                    // the soldiers round the one nearest its middle (play-zoom
                    // pass, 11-20): a squad in two groups put its number at
                    // the middle's x and the far group's top, over empty
                    // ground or water between them.
                    let members = g.members(q);
                    let d = |k: usize| (g.soldiers[k].x - m.0).hypot(g.soldiers[k].y - m.1);
                    let core = members.iter().copied().min_by(|&a, &b| d(a).total_cmp(&d(b)));
                    // Its group: the soldiers linked to that one through
                    // neighbours at most `LABEL_LINK` cells apart. The number
                    // goes over that soldier, above the group's soldiers in
                    // its column (`LABEL_COLUMN`), so a squad strung out on a
                    // slant has it over its middle, not over empty ground
                    // level with its top end.
                    let (x, top) = core.map_or((m.0, m.1), |c| {
                        let at: Vec<(f32, f32)> = members.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect();
                        let first = members.iter().position(|&k| k == c).unwrap_or(0);
                        let x = at[first].0;
                        let top = group_top(&at, first, LABEL_LINK * sc, LABEL_COLUMN * sc);
                        (x, top)
                    });
                    // On a small dark plate (polish review 11-23, finding
                    // 5: bare, the number sat on the selection ring's line
                    // and read as part of it).
                    let scale = if lit { 2.0 } else { 1.5 };
                    let off = (-4.0, -(3.0 * sc * zoom).clamp(24.0, 48.0));
                    plates.push(((x, top), off, label, scale, colour));
                }
            }
        }
        if self.larder_sel {
            self.marks.selected(g.larder, 3.6 * sc * zoom);
        }
        // The building selected (option b), ringed as a soldier is; a wall
        // is outlined along its whole length and thickness instead, so one
        // of two walls side by side is the one lit (2026-11-30). The
        // building under the cursor gets a fainter outline before the
        // click, when a click would pick it.
        let shown = self.building_shown(g);
        let hover = if shown.is_none() && self.squad_free() { self.cursor_world().and_then(|c| g.building_at(c)).filter(|&b| g.buildings[b].alive) } else { None };
        for (bk, strong) in shown.map(|b| (b, true)).into_iter().chain(hover.map(|b| (b, false))) {
            let bd = &g.buildings[bk];
            let (ink, ring) = if strong { (slime_mould::world::marks::SELECTED_INK, slime_mould::world::marks::SELECTED) } else { ([14, 13, 10, 90], [250, 246, 228, 120]) };
            match bd.kind {
                Kind::Wall { to } => {
                    // Round the wall's own edge (owner 2026-11-30 22:35Z:
                    // "The selection box around walls doesn't line up
                    // properly. Also it would be better if it actually
                    // surrounded the wall edges instead of just being a
                    // hard rectangle"): the capsule its cells fill
                    // (`wall_footprint`, half its width round the line from
                    // end to end) a little out, a door's rectangle square.
                    // Until then it was the band Thicken laid on the home
                    // side (11-16 to 11-28), so a hardened wall's box sat
                    // off to one side and a placed wall's was a bare line.
                    for (p, q) in wall_outline(bd.at, to, 0.5 * g.rules.wall_width * sc + 0.35 * sc, bd.door) {
                        self.marks.stroke(p, q, 3, ink);
                        self.marks.line(p, q, 0.0, ring);
                    }
                }
                _ => {
                    let at = bd.at;
                    let r = (g.rules.build.touch + 1.0) * sc * zoom;
                    self.marks.ring_thin(at, r - 1.0, 1.0, ink);
                    self.marks.ring_thin(at, r, 1.0, ring);
                }
            }
        }
        // What is guarded (`Order::Guard`, `Squad::guard`): the zone its
        // guards keep, a ring in the order line's white, so the player sees
        // what the order covers.
        let mut zones: Vec<((f32, f32), f32)> = g.soldiers.iter().filter_map(|s| match s.order {
            Order::Guard(x, y) if s.alive => Some(g.zone_at((x, y))),
            _ => None,
        }).collect();
        if g.rules.squads {
            zones.extend(g.live_squads().into_iter().filter_map(|q| g.squads[q].guard.map(|p| g.zone_at(p))));
        }
        zones.dedup();
        for (p, r) in zones {
            self.marks.ring(p, r, [200, 230, 255, 150]);
        }
        if let Order::Move(x, y) | Order::Clear(x, y) = g.rally {
            if self.larder_sel || !self.controls.selected.is_empty() {
                self.marks.line(g.larder, (x, y), 2.0, [214, 196, 150, 110]);
                self.marks.ring((x, y), 1.2 * sc, [214, 196, 150, 160]);
            }
        }
        // The core ring marks a home that can be taken, so a headless mould
        // (the default since 11-12 20:21Z: no king) shows none.
        if g.core_rule.kind != CoreKind::Headless {
            let core = if g.core_down.is_some() { [94, 214, 132, 200] } else { [242, 98, 98, 150] };
            self.marks.ring(g.core, g.rules.core_r * sc, core);
        }
        // Buildings: sprites in soldier A's style (`Marks::building`,
        // src/world/sprites/buildings.svg), drawn from the game's state:
        // rising as they are built, darkening as they are hurt, the lamp
        // lit while working. Their effects (a lure's scent, a pump's
        // dimming crystal, a turret's hits) are the simulation's own fields;
        // walls are ground. The bars stay as UI.
        // A turret's reach (art director, 11-14): a faint dashed ring round
        // the one under the cursor, and round the spot while placing one.
        // Buildings can't be selected, so hovering stands in for that. A
        // dashed ring of lines claims only its own pixels (one big ring
        // mark walks its whole box: 0.7 ms at 480 pixels).
        let cursor = self.controls.cursor.filter(|&p| !self.hud.over(p));
        // A mortar's two rings: its reach and its blind ring inside.
        let bld = g.rules.build;
        // A turret's by its gun (2026-11-27): the hovered one's own, a
        // placed one the default's.
        // A design's by its range roll (2026-11-27).
        let rings = |k: Kind, b: Option<usize>| {
            let dr = b.map_or(1.0, |b| g.design_rolls(b).0);
            match k {
                Kind::Mortar => vec![bld.mortar_range * dr, bld.mortar_min],
                Kind::Sprayer => vec![bld.sprayer_range * dr],
                Kind::Hunter => vec![bld.hunter_range * dr, bld.hunter_min],
                _ => vec![g.turret_reach(b)],
            }
        };
        // Placing: a run's quick-build slot shows its design's rings.
        let placing = self.hud.targeting().and_then(|t| match quick_slot(t.0).filter(|_| self.args.run.is_some()) {
            Some(s) => g.design_rings(s).map(|r| r.1),
            None => build_kind(t.0).filter(|k| matches!(k, Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter)).map(|k| rings(k, None)),
        });
        let placing = placing.zip(cursor.and_then(|p| self.hud.aim(p, &self.camera)));
        let over = cursor.and_then(|p| self.camera.world_at(p)).and_then(|w| {
            g.buildings.iter().enumerate().find(|(_, b)| b.alive && matches!(b.kind, Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter) && (b.at.0 - w.0).hypot(b.at.1 - w.1) < g.rules.build.touch * sc * 1.3).map(|(k, b)| (rings(b.kind, Some(k)), b.at))
        });
        for (at, reach) in placing.into_iter().chain(over).flat_map(|(rs, at)| rs.into_iter().map(move |r| (at, r))) {
            let reach = reach * sc;
            let n = if reach > 60.0 { 180 } else { 72 };
            for i in 0..n {
                let (a0, a1) = (i as f32 / n as f32 * std::f32::consts::TAU, (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU);
                self.marks.line((at.0 + reach * a0.cos(), at.1 + reach * a0.sin()), (at.0 + reach * a1.cos(), at.1 + reach * a1.sin()), 0.0, [240, 232, 200, 110]);
            }
        }
        let mut turrets = Vec::new();
        // The buildings' lights, lit after the frame's lights are cleared.
        let mut glows: Vec<Light> = Vec::new();
        for (k, b) in g.buildings.iter().enumerate() {
            if !b.alive {
                continue;
            }
            // A ghost's progress (owner's playtest 2026-11-12: "a faint
            // building with a progress bar that fills in as it builds so I
            // can tell how long until it is complete"): the bar is
            // `built`, and beside it the seconds left at the rate its
            // builders raise it now (`Game::raise_left`), "on the way"
            // while they walk, "no builder" when nobody is sent.
            // The bar spans the building on screen (10-40 pixels each side).
            let wide = (g.rules.build.touch * sc * zoom).clamp(10.0, 40.0);
            let progress = |marks: &mut Marks, at: (f32, f32), below: f32| {
                marks.bar(at, below, (wide, 2.0), b.built, [235, 235, 235, 255], [40, 40, 40, 220]);
                // The seconds left as text; "on the way" and "no builder"
                // as a figure striding, or standing struck through (art
                // director, 11-14: two ghosts side by side ran their words
                // into each other).
                let (x, y) = (wide + 4.0, below - 5.0);
                let ink = [235, 235, 235, 230];
                match (g.raise_left(k), g.raising(k)) {
                    (Some(t), _) => marks.label(at, (x, y), &format!("{}s", t.ceil() as u32), 1.5, ink),
                    (None, (_, n)) if n > 0 => marks.icon(at, (x, y), WALKING, 1.5, ink),
                    _ => {
                        marks.icon(at, (x, y), STANDING, 1.5, [200, 200, 200, 200]);
                        marks.icon(at, (x, y), SLASH, 1.5, [235, 80, 70, 255]);
                    }
                }
            };
            // Repairing, or waiting to (owner 2026-12-05 06:47Z: "There
            // should be a visible effect when a building/wall is actively
            // repairing").
            if b.up() && g.repairing(k) {
                repair_marks(&mut self.marks, g, k, (g.rules.build.touch * sc).max(11.0 / zoom) * zoom, g.rules.wall_width * sc * zoom);
            }
            if let Kind::Wall { to } = b.kind {
                // A wall is ground once whole; until then a faint dashed
                // line where it will stand, with its bar at the middle.
                if !b.up() {
                    self.marks.line(b.at, to, 3.0, [235, 220, 180, 170]);
                    progress(&mut self.marks, ((b.at.0 + to.0) / 2.0, (b.at.1 + to.1) / 2.0), 6.0);
                }
                continue;
            }
            if building_colour(b.kind).is_none() {
                continue;
            }
            let Some(kind) = sprite_kind(b.kind) else { continue };
            // Every building soldier-scale (building looks, 11-14; they were
            // 0.7 touch radii, smaller than a soldier's 1.15, and the turret
            // went to a whole one first).
            let half = (g.rules.build.touch * sc).max(11.0 / zoom);
            // A lure switched off is not working.
            let working = b.working && (!matches!(b.kind, Kind::Lure | Kind::Siren) || b.on);
            let built = if b.up() { 1.0 } else { b.built };
            if matches!(b.kind, Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter) {
                // A gun that reads at zoom 6 as clearly as a soldier (owner's
                // playtest 11-14 08:15Z: "turrets need to look better"; it
                // was drawn 0.7 touch radii, smaller than a soldier's 1.15):
                // its head turned to its aim, kicking as it fires, its lamp
                // the game's state (mould in reach, or a bank too low to pay
                // for a shot).
                // A standing one is drawn after the bullets, with its bar,
                // below; a ghost here, under its progress bar.
                if b.up() {
                    turrets.push((k, half));
                    continue;
                }
                turret_mark(&mut self.marks, &mut self.lights, &self.blooks, g, k, half);
            } else {
                let n = self.blooks.get(k).copied().unwrap_or_default();
                let health = b.hp / b.max_hp.max(1.0);
                match b.kind {
                    // A burning lure's lamp, and its scent lit where the
                    // engine's scent field really is (a scent light, lit
                    // by the look's scent byte): it spreads while the lure
                    // burns and fades with the field once it stops.
                    Kind::Lure => {
                        self.marks.building(b.at, half, kind, built, health, working);
                        if working && b.up() {
                            glows.push(Light { at: b.at, reach: g.rules.build.lure_r * sc * 1.6, lift: -2.0, colour: [150.0, 235.0, 80.0], strength: 1.3 });
                        }
                    }
                    // A rig built round its crystal (owner, 2026-11-15: "it
                    // should probably just change the whole appearance of
                    // the crystal like you've built some sort of structure
                    // around it"), the pump's head on the crystal's middle,
                    // lit by its draw this frame (`Building::drew`) of its
                    // full draw (`Game::pump_draw`): a crystal running dry
                    // dims it. Until 11-15 the pump stood by the crystal
                    // with its hose turned in and a drawn line of charge.
                    Kind::Pump => {
                        let frame = g.rules.frame_ticks as f32 / g.rules.tps as f32;
                        let full = if b.up() { (b.drew / (g.pump_draw(k) * g.pump_yield(k) * frame).max(1e-6)).clamp(0.0, 1.0) } else { 0.0 };
                        let c = b.crystal.and_then(|c| g.world.crystals().get(c).map(|x| (c, x.0)));
                        if let Some((ci, cat)) = c {
                            self.marks.pump_rig(cat, pump_rig_r(g, ci), built, health, working, full, b.level);
                            if full > 0.0 {
                                glows.push(Light { at: cat, reach: 5.0 * sc, lift: 3.0, colour: [92.0, 224.0, 232.0], strength: 0.8 * full });
                            }
                        }
                        // The head faces up the screen, its hose down into
                        // the crystal under it.
                        self.marks.building_facing(b.at, half, kind, built, health, working, 0.0, -std::f32::consts::FRAC_PI_2);
                        if b.up() && b.level > 1 {
                            let below = (half * zoom).max(2.0) + 5.0;
                            self.marks.label(b.at, (-6.0, -below - 10.0), &"I".repeat(b.level as usize), 1.5, [126, 232, 240, 255]);
                        }
                    }
                    // A mini larder: its cells and lamp flare as a carrier
                    // banks a load there.
                    Kind::Outpost => self.marks.building_pulse(b.at, half, kind, built, health, working, n.bank / BANKED),
                    // A call: the lamp and horns flare red with a red light
                    // for `SIREN_CALL`; the call itself is the engine's alarm
                    // field, which the view draws spreading and fading
                    // (`View::set_alarm`; before, rings timed from the call
                    // ran out to `siren_r`, a drawn effect).
                    Kind::Siren => {
                        let f = n.call / SIREN_CALL;
                        self.marks.building_pulse(b.at, half, kind, built, health, f > 0.0, f);
                        if f > 0.0 {
                            glows.push(Light { at: b.at, reach: g.rules.build.siren_r * sc * 0.6, lift: 4.0, colour: [255.0, 90.0, 60.0], strength: 1.2 * f });
                        }
                    }
                    _ => self.marks.building(b.at, half, kind, built, health, working),
                }
            }
            let below = (half * zoom).max(2.0) + 5.0;
            // Health once it stands (a ghost's lower hp is its progress,
            // shown by the bar below and the sprite's seam).
            if b.up() {
                building_health(&mut self.marks, b, half * zoom, below, self.alt || self.repair_mode);
            }
            if !b.up() {
                progress(&mut self.marks, b.at, below + 4.0);
            }
        }
        // Laid mines (`Kit::mines`; owner 2026-11-22: "When I place a mine,
        // I don't see anything visible": until then a mine was in the game
        // and never drawn). One `Marks::star` each, painted in `view.wgsl`
        // (`star_at`, MINE): a squat olive casing near a soldier's size
        // with a cream rim, an amber lamp blinking once every 1.4 s, faster
        // and whiter as slime gathers in its reach (`Kit::mine_near` over the
        // trigger), and a faint dashed ring at that reach (`mine_r`). As it
        // is laid (`MINE_LAY`) the ring sweeps in bright and the casing
        // drops in under a steady lamp: the cue that it is down.
        {
            use slime_mould::world::marks::STAR_MINE;
            const MINE_LAY: f32 = 0.6;
            let dt = (self.clock - self.mine_clock).clamp(0.0, 0.25);
            self.mine_clock = self.clock;
            let kr = g.kit.rules;
            let trigger = g.kit.mine_trigger(g).max(1) as f32;
            let reach = kr.mine_r * sc;
            let half = reach * 1.3;
            let body = 0.8 * soldier_r(g, zoom);
            let old = std::mem::take(&mut self.mine_looks);
            for (i, &at) in g.kit.mines.iter().enumerate() {
                let (laid, phase) = old.iter().find(|m| m.0 == at).map_or((self.clock, 0.0), |m| (m.1, m.2));
                let near = (g.kit.mine_near.get(i).copied().unwrap_or(0) as f32 / trigger).clamp(0.0, 1.0);
                let phase = (phase + dt * (0.7 + 5.0 * near * near)).fract();
                self.mine_looks.push((at, laid, phase));
                let lay = ((self.clock - laid) / MINE_LAY).clamp(0.0, 1.0);
                self.marks.star(at, half, STAR_MINE, body / half, (lay * 255.0).round() as u32, phase, near, [236, 224, 176, 255], [255, 204, 96, 255], true);
            }
        }
        // Starfall and boss cores (`Game::starfall`, 2026-11-20), drawn as
        // an artist would (the visual pass, owner 2026-11-21 03:36Z; one
        // mark shape, `Marks::star`, painted and lit in `view.wgsl`'s
        // `star_at`), every part from the game's own drop. Before, discs
        // and rings: a shadow disc, a ring and a short streak for a fall;
        // a flat orange disc for ore and a pink one for a core, a ring
        // that closed as it cooled, a thin ring to stand in and a bar.
        // - Coming: a soft shadow growing under a dashed warning ring at
        //   the kill radius, ticks closing onto it, and the ore itself, a
        //   white-hot head and a cooling trail with sparks, coming down
        //   from high up on the right and lighting the ground as it nears.
        // - Landing: a flash, a ring of light out to the kill radius and
        //   sparks thrown along it, a shake; the crater is the engine's.
        // - Down: a lump of cut dark rock with molten cracks cooling from
        //   white gold to ember red as its life runs out, gold flecks
        //   glinting; a core is a cut crimson gem with a heart that beats
        //   faster as its life runs out, cracking in its last third, and
        //   breaks out of its boss with a burst. Both shrink with what is
        //   left in them.
        // - Collecting: the ring to stand in is a dial that fills gold
        //   clockwise with what the squad took and dark from the other
        //   side with what the slime ate (in place of the bar), and gold
        //   motes stream from the drop to each soldier draining it.
        // Their words go on after the soldiers (`over`, below): at zoom 12
        // a squad standing on a drop hid its points and its "+N".
        let mut over: Vec<OverLabel> = Vec::new();
        #[allow(clippy::type_complexity)]
        let mut over_bars: Vec<((f32, f32), f32, (f32, f32), f32, [u8; 4], [u8; 4])> = Vec::new();
        {
            use slime_mould::mould::larder_world::DropKind;
            use slime_mould::world::marks::{STAR_BURST, STAR_CORE, STAR_DIAL, STAR_METEOR, STAR_ORE, STAR_TARGET};
            let now = g.world.ticks();
            let star = g.rules.star;
            let tps = g.rules.tps.max(1) as f32;
            // The game moves in ticks (15 a second) and the window draws
            // between them: the window's own clock since the tick began
            // carries a fall's descent and a burst on smoothly.
            if self.star_tick.0 != now {
                self.star_tick = (now, self.clock);
            }
            let sub = ((self.clock - self.star_tick.1) * tps).clamp(0.0, 1.0);
            let ticks = now as f32 + sub;
            // A landing shakes the camera a little (`shake=` times the Options
            // page's Screen shake, as a blast: at 0% a landing kept shaking).
            if g.starfall.landed != self.star_felt {
                if g.starfall.landed > self.star_felt {
                    self.trauma = (self.trauma + 0.35 * self.args.shake * shake_user()).min(1.0);
                }
                self.star_felt = g.starfall.landed;
            }
            let fade = |c: [u8; 4], a: f32| [c[0], c[1], c[2], (c[3] as f32 * a.clamp(0.0, 1.0)) as u8];
            const ORE_GLOW: [u8; 4] = [255, 170, 60, 220];
            const ORE_HOT: [u8; 4] = [255, 236, 180, 255];
            const CORE_GLOW: [u8; 4] = [235, 60, 85, 220];
            const CORE_PALE: [u8; 4] = [255, 210, 220, 255];
            const WARN: [u8; 4] = [255, 92, 60, 255];
            const GOLD: [u8; 4] = [255, 214, 90, 255];
            const GOLD_HOT: [u8; 4] = [255, 246, 200, 255];
            let soldiers: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
            for (n, d) in g.starfall.live.iter().enumerate() {
                // Emptied by the squad this second: its points are in, and
                // the "+N" below takes its place (`Starfall::cashed`).
                if d.down && d.left <= 0.01 {
                    continue;
                }
                let seed = (d.at.0 * 7.0 + d.at.1 * 13.0) as u32 ^ d.lands as u32;
                let hit = star.kill_r * sc;
                if !d.down {
                    // How near, smooth between ticks.
                    let span = d.lands.saturating_sub(d.warned).max(1) as f32;
                    let w = ((ticks - d.warned as f32) / span).clamp(0.0, 1.0);
                    self.marks.star(d.at, hit * 1.4, STAR_TARGET, w, seed, 0.0, 0.0, WARN, ORE_GLOW, true);
                    // In from high up and to the right, fast at the end,
                    // growing as it comes down toward the camera.
                    let fall = (1.0 - w).powf(1.6) * 70.0 * sc;
                    let dir = (0.55f32 / 1.1413, -1.0f32 / 1.1413);
                    let head = (d.at.0 + dir.0 * fall, d.at.1 + dir.1 * fall);
                    let rc = (d.r * zoom * (0.12 + 0.3 * w * w)).max(1.2);
                    let trail = (6.0 + 12.0 * w) * sc;
                    let mid = (head.0 + dir.0 * 0.5 * trail, head.1 + dir.1 * 0.5 * trail);
                    let phase = (self.clock * 1.3).fract();
                    self.marks.star(mid, 0.5 * trail + 4.0 * rc / zoom.max(1e-3), STAR_METEOR, rc, seed, phase, 0.0, ORE_GLOW, ORE_HOT, false);
                    glows.push(Light { at: head, reach: (4.0 + 4.0 * w) * sc, lift: 6.0, colour: [255.0, 170.0, 90.0], strength: 0.4 + 0.7 * w * w });
                    // The ground under it, lit as it comes.
                    if w > 0.6 {
                        glows.push(Light { at: d.at, reach: hit * 1.6, lift: 4.0, colour: [255.0, 160.0, 80.0], strength: 0.8 * ((w - 0.6) / 0.4).powi(2) });
                    }
                    continue;
                }
                let w = d.warmth(now);
                let full = (d.left / d.worth.max(1e-3)).clamp(0.0, 1.0);
                let age = (ticks - d.lands as f32) / tps;
                let reach = d.r + star.reach * sc;
                let on = d.takers > 0;
                let core = d.kind == DropKind::Core;
                let (glow, pale) = if core { (CORE_GLOW, CORE_PALE) } else { (ORE_GLOW, ORE_HOT) };
                let r = d.r * (0.5 + 0.5 * full.sqrt());
                if core {
                    // Its beat quickens from 1.1 to 3.5 a second as its
                    // life runs out (the phase is that rate's integral, so
                    // it never jumps).
                    let life = d.ends.saturating_sub(d.lands).max(1) as f32 / tps;
                    let a = age.max(0.0);
                    let beat = (1.1 * a + 2.4 * a * a / (2.0 * life)).fract();
                    self.marks.star(d.at, r * 2.2, STAR_CORE, w, seed, beat, full, glow, pale, true);
                    let thump = (-(beat / 0.08).powi(2)).exp() + 0.6 * (-((beat - 0.2) / 0.08).powi(2)).exp();
                    glows.push(Light { at: d.at, reach: (3.5 + 3.0 * full) * sc, lift: 3.0, colour: [240.0, 60.0, 90.0], strength: (0.7 + 0.9 * thump) * full.max(0.25) });
                    // Breaking out of its boss.
                    if age < 0.6 {
                        self.marks.star(d.at, d.r * 3.0, STAR_BURST, age / 0.6, seed, 0.0, 0.0, glow, pale, false);
                    }
                } else {
                    let phase = (self.clock * 0.45).fract();
                    self.marks.star(d.at, r * 2.0, STAR_ORE, w, seed, phase, 0.0, glow, pale, true);
                    glows.push(Light { at: d.at, reach: (3.0 + 3.0 * full) * sc, lift: 3.0, colour: [255.0, 190.0, 90.0], strength: (0.3 + 0.9 * w * w) * full.max(0.2) });
                    // The impact: a flash, a ring out to the kill radius
                    // and sparks along it (no bigger than its damage).
                    if age < 0.8 {
                        let k = age.max(0.0) / 0.8;
                        // Gold, not white, and its light no wider than the
                        // ring (11-24, the polish review's finding 13: the
                        // landing read as a white bloom about 120 px across,
                        // the brightest thing on screen; the light reached
                        // twice the kill radius at 2.2).
                        self.marks.star(d.at, hit, STAR_BURST, k, seed, 0.0, 0.0, ORE_GLOW, [255, 196, 70, 255], false);
                        glows.push(Light { at: d.at, reach: hit, lift: 6.0, colour: [255.0, 180.0, 50.0], strength: 0.9 * (1.0 - k).powi(2) });
                    }
                }
                // Where to stand to collect it (owner's play, 11-20 23:17Z:
                // "it isn't clear how to collect the miniboss hearts"),
                // filling with what was taken and eaten; over the drop,
                // whose glow reaches past it.
                let worth = d.worth.max(1e-3);
                self.marks.star(d.at, reach, STAR_DIAL, d.taken / worth, seed, d.eaten / worth, if on { 1.0 } else { 0.0 }, pale, glow, false);
                // Gold motes streaming from it to each soldier draining it:
                // what the squad takes, seen going to them.
                if on && d.left > 0.01 {
                    for (j, &p) in soldiers.iter().enumerate().filter(|(_, p)| (p.0 - d.at.0).hypot(p.1 - d.at.1) <= reach) {
                        let (dx, dy) = (p.0 - d.at.0, p.1 - d.at.1);
                        let len = dx.hypot(dy).max(1e-3);
                        let from = (d.at.0 + dx / len * r * 0.6, d.at.1 + dy / len * r * 0.6);
                        for m in 0..4 {
                            let t = (self.clock * 1.4 + m as f32 / 4.0 + (j * 7 + n * 3) as f32 * 0.137).fract();
                            let e = t * t;
                            let e0 = (t - 0.2).max(0.0).powi(2);
                            let at = |e: f32| (from.0 + (p.0 - from.0) * e, from.1 + (p.1 - from.1) * e - 1.2 * sc * (std::f32::consts::PI * e).sin());
                            let a = (1.0 - t) * 0.6 + 0.4;
                            self.marks.streak(at(e), at(e0), 2.0, fade(GOLD, 0.8 * a), fade(GOLD_HOT, a));
                        }
                    }
                }
                // Its words and the pick-up's progress, in the HUD's own
                // size (`Hud::scale`, 2.5 on a 4K screen at 250%): the owner
                // (11-22) on the old 1.8-pixel label: "I think there is some
                // text now, but it is way too small", and asked for "visible
                // animation showing that you are picking it up with
                // progress".
                let ui = self.hud.scale.max(1.0);
                let ring = (reach * zoom).max(6.0);
                let above = ring + 6.0 * ui;
                let shadow = [20, 10, 10, 230];
                // How long until it is gone, under the dial (owner, 11-22:
                // "make sure the count down to the gem/starfall disappearing
                // is also clear"): its seconds as a clock, pale, turning red
                // in its last 10 s and blinking in its last 5. Before, only
                // the ore's cracks cooling and the core's quickening beat
                // said so.
                {
                    let left = d.ends.saturating_sub(now) as f32 / tps;
                    let secs = left.ceil() as u32;
                    let text = format!("{}:{:02}", secs / 60, secs % 60);
                    let sc_t = 2.0 * ui;
                    let x = -0.5 * (6.0 * text.len() as f32 - 1.0) * sc_t;
                    let y = ring + 4.0 * ui;
                    let blink = if left < 5.0 { 0.45 + 0.55 * (0.5 + 0.5 * (self.clock * std::f32::consts::TAU * 2.0).cos()) } else { 1.0 };
                    let colour = if left < 10.0 { fade(WARN, blink) } else { fade(pale, 0.9) };
                    let o = 0.6 * sc_t;
                    over.push((d.at, (x + o, y + o), text.clone(), sc_t, fade(shadow, blink)));
                    over.push((d.at, (x, y), text, sc_t, colour));
                }
                if on {
                    // Collecting: gold rings open from the gem out to the
                    // dial, one after another, while soldiers drain it
                    // (screen pixels, so they read at any zoom).
                    let r0 = (d.r * zoom).max(4.0 * ui);
                    let r1 = ring.max(r0 + 12.0 * ui);
                    for m in 0..3 {
                        let k = (self.clock * 1.5 + m as f32 / 3.0).fract();
                        let e = 1.0 - (1.0 - k) * (1.0 - k);
                        self.marks.ring_thin(d.at, r0 + (r1 - r0) * e, (2.5 * (1.0 - k) + 0.8) * ui, fade(GOLD_HOT, 0.85 * (1.0 - k)));
                    }
                    // Progress: a gold bar filling with what the squad has
                    // of what it can still get (it fills as the gem empties
                    // into them; what the slime eats shortens the way).
                    let got = (d.taken / (d.taken + d.left).max(1e-3)).clamp(0.0, 1.0);
                    let half = (30.0 * ui, 4.0 * ui);
                    // After the soldiers, as the words are: a squad
                    // standing on the drop hid a bar drawn among it.
                    over_bars.push((d.at, -above - half.1, (half.0 + 1.5 * ui, half.1 + 1.5 * ui), 0.0, shadow, shadow));
                    over_bars.push((d.at, -above - half.1, half, got, GOLD, [70, 48, 20, 230]));
                    // "+N" over the bar, the number climbing as it comes in.
                    let text = format!("+{}", d.taken.floor() as u32);
                    let sc_t = 3.2 * ui;
                    let x = -0.5 * (6.0 * text.len() as f32 - 1.0) * sc_t;
                    let y = -above - 2.0 * half.1 - 5.0 * ui - 7.0 * sc_t;
                    let o = 0.6 * sc_t;
                    over.push((d.at, (x + o, y + o), text.clone(), sc_t, shadow));
                    over.push((d.at, (x, y), text, sc_t, GOLD_HOT));
                } else {
                    // Waiting: what it is worth.
                    let text = format!("{}", d.left.ceil() as u32);
                    let sc_t = 2.4 * ui;
                    let x = -0.5 * (6.0 * text.len() as f32 - 1.0) * sc_t;
                    let y = -above - 7.0 * sc_t;
                    let o = 0.6 * sc_t;
                    over.push((d.at, (x + o, y + o), text.clone(), sc_t, shadow));
                    over.push((d.at, (x, y), text, sc_t, fade(pale, 0.95)));
                }
            }
            // The moment the points come in (Boss cores thread, 2026-11-21):
            // a drop the squad emptied leaves its "+N" in gold as the coin
            // chime rings. Before, the drop just shrank away and nothing
            // said it had paid. The owner after playing (11-21 05:38Z):
            // "starfall +xxx animation needs to be bigger and better". Now
            // it pops: the number punches in from small to 6.4 pixels a
            // font pixel (the drop's label is 1.8, the old "+N" 2.4) in
            // white-hot as it leaps up clear of the squad, settles to 5
            // and turns gold, then rises and
            // fades over `CASHED_SECS`; it is cut as a bevelled gold
            // stamp (a dark outline all round, a deep amber edge under the
            // gold face) so it reads on the slime's own gold. A spray of
            // coins skids out from the drop and glints, a gold
            // burst rings out where it lay and the ground there lights up.
            for c in &g.starfall.cashed {
                let age = (ticks - c.tick as f32) / tps;
                if age >= CASHED_SECS {
                    continue;
                }
                let seed = (c.at.0 * 5.0 + c.at.1 * 11.0) as u32;
                // Half the size it was and gold, not white (11-24, the
                // polish review's finding 13: a white flash about 120 px
                // across, the brightest thing on screen, for 40 points; an
                // effect is never bigger than what it does). Its flash's
                // colour is deep gold rather than `GOLD_HOT`, and the light
                // under it a third as strong, so neither blows out white.
                if age < 0.7 {
                    let k = age.max(0.0) / 0.7;
                    self.marks.star(c.at, star.ore_r * sc * 1.8, STAR_BURST, k, seed, 0.0, 0.0, GOLD, [255, 196, 70, 255], false);
                    glows.push(Light { at: c.at, reach: 4.5 * sc, lift: 5.0, colour: [255.0, 180.0, 50.0], strength: 1.2 * (1.0 - k).powi(2) });
                }
                // The coins: sprayed out all round from the drop, a little
                // more away from the camera's top, slowing as they skid to
                // rest on the ground, glinting as they turn, then gone.
                if age < 1.4 {
                    let n = (6.0 + c.taken / 6.0).clamp(10.0, 18.0) as u32;
                    for i in 0..n {
                        let h = |j: u32| ((seed.wrapping_mul(2654435761).wrapping_add(i * 97 + j * 31)) % 1000) as f32 / 1000.0;
                        let ang = std::f32::consts::TAU * (i as f32 + 0.6 * h(1)) / n as f32;
                        let reach = (5.0 + 6.0 * h(2)) * sc;
                        let t = age - 0.05 * h(3);
                        if t <= 0.0 {
                            continue;
                        }
                        // Out to `reach` with a drag (most of it in the
                        // first third of a second).
                        let d = |t: f32| reach * (1.0 - (-6.0 * t).exp());
                        let at = |t: f32| (c.at.0 + ang.cos() * d(t), c.at.1 + ang.sin() * d(t) * 0.85 - 2.0 * sc * (1.0 - (-6.0 * t).exp()));
                        let left = (1.0 - ((t - 0.9) / 0.5).max(0.0)).clamp(0.0, 1.0);
                        let glint = 0.55 + 0.45 * (age * 14.0 + 6.0 * h(4)).sin().abs();
                        self.marks.streak(at(t), at((t - 0.035).max(0.0)), 3.2, fade(GOLD, 0.75 * left), fade(GOLD_HOT, left * glint));
                    }
                }
                // The number: punch in, settle, rise and fade.
                let scale = if age < 0.12 {
                    2.0 + 4.4 * (age / 0.12)
                } else if age < 0.3 {
                    6.4 - 1.4 * ((age - 0.12) / 0.18)
                } else {
                    5.0
                };
                // Up out of the squad at once (it stood on the drop and hid
                // a number drawn among it), then on up as it fades.
                let k = (age - 0.3).max(0.0) / (CASHED_SECS - 0.3);
                let lift = 1.0 - (-age / 0.12).exp();
                let y = -30.0 * lift - 40.0 * k.sqrt() - 3.5 * scale - (star.reach + star.ore_r) * sc * zoom * lift;
                let a = (1.0 - k.powi(3)).clamp(0.0, 1.0);
                let hot = 1.0 - (age / 0.35).clamp(0.0, 1.0);
                let mixc = |a: [u8; 4], b: [u8; 4], t: f32| [0, 1, 2, 3].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8);
                let face = fade(mixc(GOLD, [255, 236, 160, 255], hot), a);
                let edge = fade([196, 112, 20, 255], a);
                let ink = [16, 8, 4, (235.0 * a) as u8];
                let text = format!("+{}", c.taken.round() as u32);
                let x = -3.0 * scale * text.len() as f32;
                let o = (0.5 * scale).max(1.0);
                for (dx, dy) in [(-o, -o), (0.0, -o), (o, -o), (-o, 0.0), (o, 0.0), (-o, o), (0.0, o), (o, o), (0.0, 2.0 * o)] {
                    over.push((c.at, (x + dx, y + dy + o), text.clone(), scale, ink));
                }
                over.push((c.at, (x, y + o), text.clone(), scale, edge));
                over.push((c.at, (x, y), text, scale, face));
            }
        }
        for (k, s) in g.soldiers.iter().enumerate() {
            if !s.alive {
                continue;
            }
            if let Order::Burn(a, b) = s.order {
                self.marks.line(a, b, 4.0, [255, 150, 60, 200]);
            }
            // In the squad mode the squad's own line is drawn below, one
            // for the squad rather than one per soldier.
            if self.controls.selected.contains(&k) && !g.rules.squads {
                let orders = std::iter::once(s.order).chain(s.queue[..s.queued as usize].iter().copied());
                order_chain(&mut self.marks, g, (s.x, s.y), orders.map(|o| (o, false)), s.homing, sc);
            }
        }
        // The controlled squad's order and its queue (Shift), and those of
        // the squads linked to it, as one chain each (owner's playtest,
        // 2026-11-14 20:12Z and 20:15Z: "there should be a line showing
        // where the selected squad is moving ... same with attack move and
        // other commands ... if I set up three moves, I should see the full
        // path"). Before, a squad sent somewhere drew nothing: its soldiers
        // hold no order of their own while the squad moves (`Squad::dest`),
        // and a drain drew a line from every soldier.
        // While the move button is held (`MoveDrag`), its ghost's squads
        // draw the way they will walk there instead (owner 2026-11-29
        // 06:11Z: "Show the route line while the button is held, not only
        // after letting go."), each from its middle to its own spot in the
        // ghost (`Game::link_offsets`), down the window's preview map
        // (`RoutePreview`): straight till that map is built, a few frames.
        let held = self.sq.as_ref().and_then(|sq| sq.drag.filter(|d| d.shown && d.order.is_some()).map(|d| (d, sq.route.as_ref())));
        if let (Some((d, route)), true) = (held, g.rules.squads) {
            let preview = route.map(|r| (r.map.as_slice(), r.goal)).unwrap_or((&[], d.at));
            // A front rank dragged: each squad to its stretch's middle
            // behind it (`Front`).
            let goes: Vec<(usize, Option<(f32, f32)>)> = match self.move_front(&d) {
                Some(f) => f.parts.iter().map(|p| (p.q, Some((p.at.0 - d.at.0, p.at.1 - d.at.1)))).collect(),
                None => g.link_offsets(d.q as usize, d.at, (d.sent > 0.0).then_some(d.sent), d.face),
            };
            for (r, off) in goes {
                let (Some(off), Some(mid), Some(o)) = (off, g.middle(r), d.order) else { continue };
                let to = (d.at.0 + off.0, d.at.1 + off.1);
                let o = match o {
                    Order::Fight(..) => Order::Fight(to.0, to.1),
                    Order::Guard(..) => Order::Guard(to.0, to.1),
                    _ => Order::Move(to.0, to.1),
                };
                order_path(&mut self.marks, g, r, mid, std::iter::once((o, false)), self.camera.zoom, self.hud.scale.max(1.0), Some(preview), None);
            }
        } else if let Some(q) = g.active.filter(|_| g.rules.squads) {
            for r in g.linked(q) {
                let (Some(mid), sq) = (g.middle(r), &g.squads[r]) else { continue };
                let lead = g.members(r).first().map(|&k| g.soldiers[k].order);
                let now = match (sq.dest, sq.work, lead) {
                    (Some((x, y)), _, _) if sq.steer == (0.0, 0.0) => Some(if sq.fight { Order::Fight(x, y) } else { Order::Move(x, y) }),
                    (None, Some(o), _) => Some(o),
                    (None, None, Some(o @ (Order::Attack | Order::Burn(..)))) => Some(o),
                    _ => None,
                };
                let orders = now.map(|o| (o, false)).into_iter().chain(sq.queue[..sq.queued as usize].iter().map(|&o| (o, true)));
                order_path(&mut self.marks, g, r, mid, orders, self.camera.zoom, self.hud.scale.max(1.0), None, self.sq.as_ref().and_then(|sq| sq.sent.as_ref()).filter(|r| !r.map.is_empty()).map(|r| (r.map.as_slice(), r.goal)));
            }
        }
        // A shot's line, only while shots are rays: with bullets flying
        // (`bullet_speed` > 0) the bullet's own streak shows its path, and
        // the line beside it was a painted effect.
        for t in self.tracers.iter().filter(|_| g.rules.bullet_speed <= 0.0) {
            let a = (255.0 * (1.0 - t.age / TRACER)).clamp(0.0, 255.0) as u8;
            self.marks.line(t.from, t.to, 0.0, if t.hit { [255, 236, 170, a] } else { [200, 200, 200, a / 2] });
        }
        // Each bullet in flight (`Game::bullets`) as Noita draws a spell
        // (Reports/noita-spell-look-2026-11-14.md): a streak along this
        // frame's travel (`draw_as_long`), in the colour of the payload it
        // carries (`Bullet::cast`, `Rounds::cast_of`; a plain shot, a
        // turret's or a split piece is pale gold; until the recharge went,
        // 18:05Z, it took its soldier's next cast), and a light that lights
        // the real slime as it flies over it.
        // Its shape is its cards: wide is bigger, quiet dimmer, pierce a
        // long thin lance, split a fatter head, scatter three heads.
        // (Before 11-14: a 3-pixel disc and a line, the same for every
        // card; the owner's playtest: "really bad".)
        self.lights.clear();
        self.lights.append(&mut glows);
        self.doors = doors(g);
        let t = g.world.ticks();
        let tps = g.rules.tps as f32;
        // A tracer as long as 0.08 s of its flight at its own speed (gun
        // look, 2026-11-15; was 0.06 s at the rules' speed for every
        // bullet), so a slug's and a needle's read apart.
        let travel = g.rules.bullet_speed * sc * TRACE_SECS;
        let body_r = soldier_r(g, zoom);
        // Each bullet glides along the leg it flew in the last step, by how
        // far the frame is toward the next (`App::between`), at its own
        // speed, and stops at what it hit.
        let between = self.between();
        let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        let first_bullet = self.lights.len();
        for (leg, b) in g.last_shots.iter().zip(&g.flown) {
            let end = leg.hit.unwrap_or(leg.to);
            let gone = (end.0 - leg.from.0).hypot(end.1 - leg.from.1);
            let flew = (between * g.rules.bullet_speed * b.speed * sc * step).min(gone);
            let b = &slime_mould::mould::larder_world::Bullet { at: (leg.from.0 + b.dir.0 * flew, leg.from.1 + b.dir.1 * flew), ..*b };
            // A payload this world can't cast yet flies plain, as it lands.
            let castable = |c: &rounds::Cast| match c.payload {
                rounds::Card::Gas => g.world.has_gas(),
                rounds::Card::Germ => g.world.has_germ(),
                _ => true,
            };
            let cast = b.by.and_then(|k| g.soldiers.get(k)).and_then(|s| g.rounds.cast_of(g, s.squad as usize, b.cast)).filter(castable);
            // Aimed fire (`LeadRules`): its heat, when its squad holds fire.
            // An aimed bullet is a third thicker and half again as long
            // (its strike is 1.4 times auto-fire's), and its colour runs
            // with the heat (`hot_look`; owner 12-04: "it needs to look/feel
            // better when I manually aim").
            let aimed = b.by.and_then(|k| g.soldiers.get(k)).map(|s| s.squad as usize).filter(|&q| g.squads[q].fire.is_some()).map(|q| g.squads[q].heat);
            let look = match (aimed, cast) {
                (Some(h), None) => hot_look(h),
                _ => card_look(cast.map(|c| c.payload)),
            };
            // Wide, and the bullet's damage (`Ammo::reach`), widen it.
            let wide = rounds::RoundRules::default().wide.powi(cast.map_or(0, |c| c.wide) as i32) * cast.map_or(1.0, |c| c.ammo.reach());
            let quiet = cast.is_some_and(|c| c.quiet);
            let core = (0.22 * sc * zoom).clamp(1.6, 5.0) * wide * if b.split > 0 { 1.3 } else { 1.0 } * if b.pierce > 0 { 0.8 } else { 1.0 };
            let core = if aimed.is_some() { core * 1.35 } else { core };
            let mut len = travel * b.speed * if b.pierce > 0 { 2.4 } else { 1.0 } * if aimed.is_some() { 1.5 } else { 1.0 };
            // A soldier's bullet comes out of its barrel (gun look,
            // 2026-11-15): hidden inside the gun, its tail never further
            // back than the muzzle, and drawn the barrel's offset to the
            // side of the aim line (the game fires from the soldier's
            // middle), closing on the line over its first four body radii.
            // Before, a fresh bullet's streak lay over the soldier's own
            // body and left it beside the gun.
            let mut head = b.at;
            // Its light comes up over its first three body radii out of the
            // barrel: a scattergun's pellets all leave the mouth together,
            // and their lights there would add up over the soldier; the
            // mouth's light is the flash's (`MUZZLE_LIGHT`).
            let mut lit = 1.0;
            if let Some(s) = b.by.and_then(|k| g.soldiers.get(k)).filter(|s| s.alive) {
                let from = (b.at.0 - s.x).hypot(b.at.1 - s.y);
                let out = from - mouth.0 * body_r;
                if out <= 0.0 {
                    continue;
                }
                lit = (out / (3.0 * body_r)).clamp(0.0, 1.0);
                len = len.min(out);
                let side = (-b.dir.1 * mouth.1 * body_r, b.dir.0 * mouth.1 * body_r);
                let near = |d: f32| (1.0 - d / (4.0 * body_r)).clamp(0.0, 1.0);
                head = (b.at.0 + side.0 * near(out), b.at.1 + side.1 * near(out));
                let back = (b.at.0 - b.dir.0 * len, b.at.1 - b.dir.1 * len);
                let tail = (back.0 + side.0 * near(out - len), back.1 + side.1 * near(out - len));
                // A shot still crossing its own squad is dimmed (exit test
                // 2 pass, 11-21): with 40 soldiers the back ranks' comets
                // lay between every front-rank soldier at zoom 12, a field
                // of streaks over the squad that hid the hits at the
                // slime's edge. It brightens to full as it clears them.
                let crowd = g.soldiers.iter().filter(|o| o.alive && !std::ptr::eq(*o, s) && (o.x - head.0).hypot(o.y - head.1) < IN_SQUAD * body_r).count();
                let keep = 1.0 - IN_SQUAD_DIM * ((crowd as f32 - 1.0) / 2.0).clamp(0.0, 1.0);
                let glow = [look.glow[0], look.glow[1], look.glow[2], ((if quiet { 90.0 } else { 235.0 }) * keep) as u8];
                let c = look.core;
                self.marks.streak(head, tail, core, glow, [(c[0] as f32 * keep) as u8, (c[1] as f32 * keep) as u8, (c[2] as f32 * keep) as u8, c[3]]);
            } else {
                let tail = (b.at.0 - b.dir.0 * len, b.at.1 - b.dir.1 * len);
                let glow = [look.glow[0], look.glow[1], look.glow[2], if quiet { 90 } else { 235 }];
                self.marks.streak(b.at, tail, core, glow, look.core);
            }
            let glow = [look.glow[0], look.glow[1], look.glow[2], if quiet { 90 } else { 235 }];
            // A carrier (`Bullet::carry`, the Trigger card, 2026-11-16)
            // shows what it carries: a short bead at its head in the carried
            // cast's colour, so a plain bullet carrying a blast reads as one.
            if b.carry > 0 {
                if let Some(c) = b.by.and_then(|k| g.soldiers.get(k)).and_then(|s| g.rounds.cast_of(g, s.squad as usize, b.carry)).filter(castable) {
                    let l = card_look(Some(c.payload));
                    let bead = core * 0.7;
                    let tail = (head.0 - b.dir.0 * 3.0 * bead, head.1 - b.dir.1 * 3.0 * bead);
                    self.marks.streak(head, tail, bead, [l.glow[0], l.glow[1], l.glow[2], 255], l.core);
                }
            }
            if cast.is_some_and(|c| c.scatter) {
                let side = (-b.dir.1 * 0.9 * sc, b.dir.0 * 0.9 * sc);
                for f in [-1.0, 1.0] {
                    let h = (b.at.0 + side.0 * f - b.dir.0 * 0.6 * sc, b.at.1 + side.1 * f - b.dir.1 * 0.6 * sc);
                    self.marks.streak(h, (h.0 - b.dir.0 * len * 0.6, h.1 - b.dir.1 * len * 0.6), core * 0.6, glow, look.core);
                }
            }
            // The bullet's own light: its strike's disc (`Bullet::r`), what
            // it kills (owner 20:22Z: "only the size of the damage. The same
            // for all affects"). It reached 7 cells at 0.9 until 11-14, then
            // 2.5 (#296); with every shot
            // carrying a card (no recharge, #288) and pierce flying on
            // through the body, each hit swept a disc 14 cells across over
            // the slime (owner 20:09Z: "each bullet that hit has a huge wave
            // that goes out. it is too much").
            self.lights.push(Light { at: head, reach: b.r, lift: 3.0, colour: look.light, strength: lit * if quiet { 0.2 } else { 0.5 } });
        }
        // Bullets in a crowd share their light (play-zoom pass, 11-20): 46
        // rifles firing down one lane on planet 4 added up to a white
        // column over the slime they hit, an effect far bigger than its
        // damage. Each bullet's light is divided by the square root of the
        // bullets within its reach (itself counted), so a lone shot lights
        // as before and a volley lights a little more than one, not 46
        // times.
        dim_crowded(&mut self.lights[first_bullet..]);
        // Each soldier's muzzle flash while it burns (`FLASH`), at the
        // mouth of its kicked-back barrel, under the soldiers so the
        // barrel is drawn over the flash's root. Its colour is the cast the
        // shot carried, its shape the squad's gun (`Marks::muzzle_flash`).
        for (k, s) in g.soldiers.iter().enumerate() {
            let Some(l) = self.looks.get(k).filter(|l| s.alive && l.flash > 0.0) else { continue };
            let kind = g.squads.get(s.squad as usize).and_then(|q| q.gun).map_or(GunKind::Rifle, |gun| gun.kind);
            let look = card_look(g.rounds.cast_of(g, s.squad as usize, l.cast).map(|c| c.payload));
            let at = drawn_at(s, l, body_r);
            let tip = muzzle(at, l.facing, body_r, mouth);
            let (len, id) = match kind {
                GunKind::Rifle => (1.15, 0),
                GunKind::Carbine => (1.0, 1),
                GunKind::Long => (1.5, 2),
                GunKind::Scatter => (1.1, 3),
            };
            // Aimed fire's flash: in the heat's colour, half again as long.
            let held = g.squads.get(s.squad as usize).filter(|q| q.fire.is_some()).map(|q| q.heat);
            let look = match (held, g.rounds.cast_of(g, s.squad as usize, l.cast)) {
                (Some(h), None) => hot_look(h),
                _ => look,
            };
            let len = (len * body_r * if held.is_some() { 1.5 } else { 1.0 }).max(10.0 / zoom);
            let seed = l.shots.wrapping_mul(7).wrapping_add(k as u32 * 37);
            self.marks.muzzle_flash(tip, len, l.facing, id, seed, l.flash / FLASH, flame(&look), MUZZLE_CORE);
        }
        // Mortar shells in the air (`Game::shells`), each where its flight
        // puts it this frame: the game holds where it was fired, where it
        // comes down and when, and the shell rides an arc between them,
        // lifted toward the top of the screen, over its shadow on the
        // ground, which darkens and shrinks as it drops.
        let now = g.settled_ticks() as f32 + between * g.rules.frame_ticks as f32;
        let plain = card_look(None);
        for sh in &g.shells {
            // A hunter's shell flies flat and fast, a tracer with a longer
            // tail; a mortar's rides its arc.
            let hunter = g.buildings.get(sh.mortar).is_some_and(|b| b.kind == Kind::Hunter);
            let (arc, trail) = if hunter { (0.0, 0.3) } else { (MORTAR_ARC, 0.05) };
            let span = sh.lands.saturating_sub(sh.fired).max(1) as f32;
            let at = |f: f32| {
                let d = (sh.to.0 - sh.from.0).hypot(sh.to.1 - sh.from.1);
                let lift = 4.0 * arc * d * f * (1.0 - f);
                ((sh.from.0 + (sh.to.0 - sh.from.0) * f, sh.from.1 + (sh.to.1 - sh.from.1) * f), lift)
            };
            let f = ((now - sh.fired as f32) / span).clamp(0.0, 1.0);
            let (ground, lift) = at(f);
            let (back, back_lift) = at((f - trail).max(0.0));
            let shade = (70.0 + 110.0 * f) as u8;
            self.marks.disc(ground, (0.5 + 0.4 * (1.0 - f)) * sc, [8, 8, 6, shade], false);
            let head = (ground.0, ground.1 - lift);
            let tail = (back.0, back.1 - back_lift);
            let core = (0.3 * sc * zoom).clamp(2.0, 6.0);
            self.marks.streak(head, tail, core, [plain.glow[0], plain.glow[1], plain.glow[2], 235], plain.core);
        }
        // Sprayers' sweeps (`Game::sprays`): the jet fans from the nozzle
        // across the arc, left to right over the first half of
        // `SPRAY_SHOW`, in the colour of the card it lays (`card_look`),
        // each spot a splash where the cast went down. What stays after is
        // the cast's own work in the world (gas, fire, a crater): the jet
        // only says whose it is, as a tracer does for a shot.
        let show = (slime_mould::mould::larder_world::SPRAY_SHOW * g.rules.tps as f32).max(1.0);
        for sp in &g.sprays {
            let age = (now - sp.fired as f32) / show;
            if !(0.0..1.0).contains(&age) {
                continue;
            }
            let payload = (sp.cast as usize).checked_sub(1).and_then(|i| rounds::turret_casts_of(g, Some(sp.sprayer)).get(i).map(|c| c.payload));
            let look = card_look(payload);
            let n = sp.spots.len().max(1);
            let sweep = (age * 2.2).min(1.0);
            let fade = 1.0 - ((age - 0.45) / 0.55).clamp(0.0, 1.0);
            let half = g.rules.build.touch * sc;
            for (i, &to) in sp.spots.iter().enumerate() {
                let at = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
                if at > sweep {
                    break;
                }
                let (dx, dy) = (to.0 - sp.from.0, to.1 - sp.from.1);
                let d = dx.hypot(dy).max(1e-3);
                let mouth = (sp.from.0 + dx / d * half * 1.1, sp.from.1 + dy / d * half * 1.1);
                // A burst of droplets, not a beam (Look's review of #796:
                // full-length lines read as lasers): five short dashes
                // flying out from the mouth to the spot as the sweep
                // passes, each fainter and thinner than the one ahead,
                // gone as they land.
                let u = ((age * 2.2 - at) * 4.0).clamp(0.0, 1.6);
                let core = (0.12 * sc * zoom).clamp(1.0, 2.5);
                for k in 0..5 {
                    let head = u - 0.14 * k as f32;
                    if !(0.0..=1.0).contains(&head) {
                        continue;
                    }
                    let tail = (head - 0.07).max(0.0);
                    let p = |f: f32| (mouth.0 + (to.0 - mouth.0) * f, mouth.1 + (to.1 - mouth.1) * f);
                    // Thins out with the distance flown, as a spray does.
                    let a = (200.0 * fade * (1.0 - 0.18 * k as f32) * (1.0 - 0.5 * head)) as u8;
                    let w = core * (1.0 - 0.15 * k as f32);
                    self.marks.streak(p(head), p(tail), w, [look.glow[0], look.glow[1], look.glow[2], a], look.core);
                }
                // Where it landed, a splash while it fades.
                if u >= 1.0 {
                    self.marks.disc(to, (0.6 + 0.5 * fade) * sc, [look.glow[0], look.glow[1], look.glow[2], (120.0 * fade) as u8], false);
                }
            }
        }
        // Turrets over the bullets, so a shot leaving the barrel tip
        // (`TURRET_MUZZLE`; mould at its foot is shot from nearer) comes
        // out of the barrels rather than lying over them (turret look,
        // 11-14).
        for (k, half) in turrets {
            turret_mark(&mut self.marks, &mut self.lights, &self.blooks, g, k, half);
            let b = &g.buildings[k];
            building_health(&mut self.marks, b, half * zoom, (half * zoom).max(2.0) + 5.0, self.alt || self.repair_mode);
        }
        // A burst lights the world for its first tenth of a second (Noita's
        // explosion light lasts 0.08 s at 8 radii), brighter the more it
        // killed; after that only what it did stays: the hole, the crater,
        // the sleepers, the sick colour.
        for p in g.rounds.pops.iter().rev() {
            let age = (t.saturating_sub(p.tick)) as f32 / tps;
            if age > BURST_LIGHT {
                break;
            }
            let f = 1.0 - age / BURST_LIGHT;
            let look = card_look(Some(p.payload));
            let at = (p.burst.at.0 * sc, p.burst.at.1 * sc);
            // A bomb's light reaches its throw ring and grows with the walkers
            // thrown, so the flash and the spray read as one (#225).
            let thrown = (p.flung as f32 / 400.0).min(1.0);
            // Its own radius, what it kills, sleeps or sickens (owner 20:22Z:
            // "the blast light affect should only be the size of the damage.
            // The same for all affects"); a bomb's throw ring is not damage.
            // Was 3 radii after Noita's 8, then 1.5 (#296): every shot now
            // casts, so a payload squad lit the whole front each volley.
            self.lights.push(Light { at, reach: p.burst.r * sc, lift: 4.0, colour: look.light, strength: f * f * (1.0 + (p.killed as f32 / 200.0).min(1.0) + 0.5 * thrown) });
        }
        // A burning flare (`Card::Flare`, `Rounds::burning`) is an ember
        // where it burns and a hot red light round it, for as long as it
        // burns, guttering out over its last `FLARE_GUTTER`: game state,
        // not a painted pulse. The light reaches half as far as the alarm,
        // so it is never bigger than what the flare does (the owner's rule
        // above) and marks the flare more than it washes the ground. Until
        // 2026-11-17 a flare's only sign was the alarm field's haze on the
        // ground it lay on; the view now shows the alarm on slime alone
        // (`view.wgsl`, `flush_at`), and a flare's strike has no radius for
        // the burst light above, so one cast onto bare ground to draw a
        // Swarmer would have shown nothing.
        let flare = card_look(Some(rounds::Card::Flare));
        for (at, reach, left) in g.rounds.burning(t) {
            let f = (left as f32 / tps / FLARE_GUTTER).min(1.0);
            let at = (at.0 * sc, at.1 * sc);
            self.marks.streak(at, at, (0.3 * sc * zoom).clamp(1.5, 6.0), [flare.glow[0], flare.glow[1], flare.glow[2], (255.0 * f) as u8], flare.core);
            self.lights.push(Light { at, reach: 0.5 * reach * sc, lift: 3.0, colour: flare.light, strength: FLARE_LIGHT * f });
        }
        // Plain hits (a shot with no cast) light their spot as the tracer
        // fades, and a muzzle lights round the soldier as it fires.
        // Once the drawn bullet gets there (`Tracer::delay`), white-hot for
        // its first moment, then gold, falling as the square of what is
        // left (gun look, 2026-11-15; was gold at 0.5 falling straight from
        // the step's start, before the bullet arrived). 1.4 at the peak lit
        // a soldier white when slime at its feet was hit; 0.9 is a flash
        // that still reads over the bright slime.
        // One volley's hits share one hit's light: a scattergun's pellets
        // (pushed together, from one mouth in one step) each light their
        // share, so a fan landing on one spot lights it as one hit does.
        // Summed, four pellets 2 cells out lit the squad white (gun look,
        // 2026-11-15).
        let ts = &self.tracers;
        let mut i = 0;
        while i < ts.len() {
            let n = ts[i..].iter().take_while(|t| t.from == ts[i].from && t.age == ts[i].age).count();
            let volley = &ts[i..i + n];
            i += n;
            let share = 1.0 / volley.iter().filter(|t| t.hit).count().max(1) as f32;
            for tr in volley.iter().filter(|tr| tr.hit) {
                let age = tr.age - tr.delay;
                if !(0.0..TRACER).contains(&age) {
                    continue;
                }
                let f = 1.0 - age / TRACER;
                let hot = (f * 2.0 - 1.0).max(0.0);
                let colour = [255.0, 214.0 + 41.0 * hot, 150.0 + 100.0 * hot];
                // An aimed hit lands heavier (owner 12-04): a wider,
                // brighter light, reddening with the volley's heat; it
                // strikes 1.4 times as wide and fires 2.5 times as often.
                if tr.hot >= 0.0 {
                    let h = tr.hot;
                    let colour = [255.0, (214.0 + 41.0 * hot) * (1.0 - 0.45 * h), (150.0 + 100.0 * hot) * (1.0 - 0.7 * h)];
                    self.lights.push(Light { at: tr.to, reach: tr.r * 1.3, lift: 3.0, colour, strength: 1.3 * f * f * share });
                    continue;
                }
                self.lights.push(Light { at: tr.to, reach: tr.r, lift: 3.0, colour, strength: 0.9 * f * f * share });
            }
        }
        for (k, s) in g.soldiers.iter().enumerate() {
            let fl = self.looks.get(k).map_or(0.0, |l| l.flash / FLASH);
            if let Some(l) = self.looks.get(k).filter(|_| s.alive && fl > 0.0) {
                // At the barrel's mouth (gun look, 2026-11-15; was at the
                // soldier's middle, under its body).
                let tip = muzzle(drawn_at(s, l, body_r), l.facing, body_r, mouth);
                self.lights.push(Light { at: tip, reach: MUZZLE_LIGHT * sc, lift: 3.0, colour: [255.0, 220.0, 170.0], strength: 0.6 * fl });
            }
            // The slime biting it (the owner, 2026-11-18 18:04Z and
            // 18:08Z: "it just looks like more of the same slime"): while
            // any walker is within its touch (`Soldier::touching`, the
            // walkers that bite it, `squad::read`), that disc, whose slime
            // the view draws in its own crimson (`Light::bite`). Until
            // 11-18 a bite was an orange light on the bitten side, 3.5 dish
            // cells across the radius (2.3 touches; cut to the touch in
            // #498 that day), on gold slime: it read as more slime, and lit
            // a wader's squad in an orange wash.
            // It throbs with each flinch (every `FLINCH_HP` of damage).
            if s.alive && s.touching > 0 {
                let f = self.looks.get(k).map_or(0.0, |l| l.flinch / FLINCH);
                self.lights.push(Light::bite((s.x, s.y), g.rules.touch * sc, 0.75 + 0.25 * f));
            }
        }
        // A lodged cast (delay, thick) is an ember where it waits, its light
        // swelling as its fuse burns down (delay) or steady (thick).
        for (c, at, due) in g.rounds.lodged() {
            let look = card_look(Some(c.payload));
            let left = due.saturating_sub(t) as f32 / tps;
            let f = if c.trigger == Some(rounds::Card::Delay) { 1.0 - (left / g.rounds.rules.delay_secs).clamp(0.0, 1.0) } else { 0.4 };
            self.marks.streak(at, at, (0.18 * sc * zoom).clamp(1.2, 4.0), [look.glow[0], look.glow[1], look.glow[2], (90.0 + 150.0 * f) as u8], look.core);
            self.lights.push(Light { at, reach: MUZZLE_LIGHT * sc, lift: 2.0, colour: look.light, strength: 0.3 + 0.7 * f });
        }
        // A soldier is drawn its touch wide (walkers that close drain it),
        // and at least 8 pixels across the radius, so it reads at any zoom
        // (at 0.9 dish cells, the stand-in's size, it was a 4-pixel dot at
        // the whole map's zoom).
        // Drawn 1.15 times that and at least 10 pixels since the art review
        // (2026-11-14: a 20-pixel olive disc at zoom 6); elbow room
        // (`Rules::elbow`, 1.6 touch radii) keeps the bodies apart. The
        // dead first, so the living are drawn over them.
        // Healing (owner 12-04): the heartbeat by a held crystal and the
        // pools of light under healing soldiers, light on the ground under
        // the figures (`heal_light`); each figure lit as the beat reaches
        // it (`heal_tint`).
        let heal_tint = heal_light(&mut self.lights, &self.looks, g, body_r);
        let r = body_r;
        let since = g.time();
        // The landing (Look D, 2026-11-20): each soldier drops in, its
        // shadow on the ground firming under it (`landing`).
        if since < LAND_SECS + LAND_STAGGER * g.soldiers.len() as f32 {
            for (k, s) in g.soldiers.iter().enumerate().filter(|(_, s)| s.alive) {
                let (_, _, u) = landing(k, since, r);
                if u < 1.0 {
                    let a = (40.0 + 110.0 * u) as u8;
                    self.marks.disc((s.x, s.y), r * (0.55 + 0.35 * u), [0, 0, 0, a], false);
                }
            }
        }
        let order = g.soldiers.iter().enumerate().filter(|(_, s)| !s.alive).chain(g.soldiers.iter().enumerate().filter(|(_, s)| s.alive));
        for (k, s) in order {
            let l = self.looks.get(k).copied().unwrap_or(Look::new(s));
            // The load as charge in its pack, the take as light at its
            // hands (harvest look, 11-14; the carry bar is gone).
            let carry = if g.rules.carry > 0.0 { s.carry / g.rules.carry } else { 0.0 };
            let at = if s.alive { drawn_at(s, &l, r) } else { (s.x, s.y) };
            let bite = if s.alive { l.flinch / FLINCH } else { 0.0 };
            // The fallen lie as they fell, in a pool of blood that spreads
            // over `POOL_GROW` (the owner's playtest, 2026-11-18 16:12Z).
            // Where the slime eats the dead (`Rules::bodies`, Enemy 11-28),
            // the body shrinks and its pool dries as it goes, and nothing is
            // left once it is eaten: the size is the food left
            // (`Game::body_left`).
            if !s.alive {
                let left = g.body_left(k);
                if left <= 0.0 {
                    continue;
                }
                let n = self.marks.len();
                self.marks.fallen(at, r * (0.3 + 0.7 * left), l.facing, team_colour(0), (l.fallen / POOL_GROW).min(1.0) * left, k as u32 * 97 + 13);
                self.marks.dress_since(n, skin);
                continue;
            }
            // No sprite flash: the muzzle flash is its own mark, drawn
            // above as light (gun look, 2026-11-15).
            let n = self.marks.len();
            let (lift, grow, _) = landing(k, since, r);
            let at = (at.0, at.1 - lift);
            self.marks.soldier_bitten(at, r * grow, l.facing, team_colour(0), 0.0, s.alive, carry, l.take / TAKE, bite, l.bite);
            self.marks.dress_since(n, skin);
            self.marks.doze_since(n, doze_tint(s.doze, g.rules.doze), g.dozing(k));
            if let Some(&tint) = heal_tint.get(k).filter(|&&v| v > 0.01) {
                self.marks.heal_since(n, tint);
            }
        }
        // Every living soldier's head again, above every body, so a packed
        // squad shows each one (Look A3, a squad of 40 you can count: at
        // planet 1's first crystal 35 soldiers stood 3.3 fine cells from
        // their nearest, under half a figure across, and later figures'
        // shoulders hid earlier ones' heads).
        for (k, s) in g.soldiers.iter().enumerate().filter(|(_, s)| s.alive) {
            let l = self.looks.get(k).copied().unwrap_or(Look::new(s));
            let carry = if g.rules.carry > 0.0 { s.carry / g.rules.carry } else { 0.0 };
            let n = self.marks.len();
            let (lift, grow, _) = landing(k, since, r);
            let at = drawn_at(s, &l, r);
            self.marks.soldier_head((at.0, at.1 - lift), r * grow, l.facing, team_colour(0), 0.0, carry, l.take / TAKE, l.flinch / FLINCH, l.bite);
            self.marks.dress_since(n, skin);
            self.marks.doze_since(n, doze_tint(s.doze, g.rules.doze), g.dozing(k));
            if let Some(&tint) = heal_tint.get(k).filter(|&&v| v > 0.01) {
                self.marks.heal_since(n, tint);
            }
        }
        if let Some(w) = &self.wildlife {
            let cam = &self.camera;
            let (x1, y1) = (cam.x + cam.screen.0 / cam.zoom, cam.y + cam.screen.1 / cam.zoom);
            for a in &w.air {
                let m = 1.7 * a.size + 2.0;
                if a.at.0 > cam.x - m && a.at.0 < x1 + m && a.at.1 > cam.y - m && a.at.1 < y1 + m {
                    self.marks.animal(a, slime_mould::world::marks::AnimalPart::Body, w.fade);
                }
            }
        }
        // The bars after every figure, so a neighbour never hides one.
        // Aimed fire's heat on the guns themselves (owner 12-04, the
        // mock-ups' look 2): each barrel of a squad that holds fire glows
        // from dull red to white as its volley heats, and throbs a dull red
        // while it is jammed. The heat is the game's (`Squad::heat`); it
        // replaced "hot 79%" on the squad's plate.
        {
            let pulse = (g.time() * 9.0).sin() * 0.5 + 0.5;
            for (k, s) in g.soldiers.iter().enumerate().filter(|(_, s)| s.alive) {
                let q = s.squad as usize;
                let Some(sq) = g.squads.get(q) else { continue };
                let jam = g.jammed(q);
                let h = if jam { 0.55 + 0.25 * pulse } else { sq.heat };
                if h < 0.06 {
                    continue;
                }
                let Some(l) = self.looks.get(k) else { continue };
                let at = drawn_at(s, l, body_r);
                let tip = muzzle(at, l.facing, body_r, mouth);
                let back = muzzle(at, l.facing, body_r, (mouth.0 - 0.55, mouth.1));
                let glow = if jam { [200, 40, 30, (200.0 * h) as u8] } else { [255, (150.0 - 90.0 * h) as u8, 40, (90.0 + 165.0 * h) as u8] };
                let core = if jam { [255, 90, 60, 255] } else { [255, (200.0 + 55.0 * h) as u8, (120.0 + 135.0 * h * h) as u8, 255] };
                self.marks.streak(tip, back, (0.09 * sc * zoom).clamp(1.0, 3.0) * (0.6 + 0.6 * h), glow, core);
                self.lights.push(Light { at: tip, reach: 0.6 * MUZZLE_LIGHT * sc, lift: 2.0, colour: [255.0, 110.0 + 80.0 * h, 60.0], strength: 0.35 * h });
            }
        }
        for (k, s) in g.soldiers.iter().enumerate() {
            let hp = s.hp / g.rules.hp;
            let hit = self.looks.get(k).is_some_and(|l| l.hit > 0.0);
            let mend = self.looks.get(k).map_or(0.0, |l| (l.mend / g.rules.heal.rate.max(1e-3)).min(1.0));
            if s.alive && (hp < BAR_HP || hit || mend > 0.02) {
                // Health only when low, just hurt or healing (art direction
                // rule 6; `HURT_BAR`, `BAR_HP`).
                let below = (r * zoom * 0.9).max(2.0) + 5.0;
                self.marks.health((s.x, s.y), below, hp);
                // Healing (12-04): the fill's leading edge lit pale mint,
                // as bright as the rate, three pixels wide.
                if mend > 0.02 && hp < 0.95 {
                    let a = mend.sqrt();
                    let c = slime_mould::world::ui::health_colour(hp);
                    let mix = |i: usize, w: u8| (w as f32 * a + c[i] as f32 * (1.0 - a)) as u8;
                    let lit = [mix(0, 225), mix(1, 255), mix(2, 230), 255];
                    let edge = -9.0 + 18.0 * hp;
                    let left = (edge - 3.0).max(-9.0);
                    if edge - left > 0.4 {
                        let mid = (left + edge) / 2.0 / zoom.max(1e-3);
                        self.marks.bar((s.x + mid, s.y), below, ((edge - left) / 2.0, 1.5), 1.0, lit, lit);
                    }
                }
                // The health just lost, in the colour of what took it
                // (Look A, 11-24: `Hurt`): exactly as long as the damage
                // on the bar, fading over `CHIP`. Drawn whatever the health,
                // so a nick from its own blast shows too.
                if let Some(l) = self.looks.get(k).filter(|l| l.chip_left > 0.0 && l.chip > 0.0) {
                    let top = (hp + l.chip / g.rules.hp).min(1.0);
                    let a = (l.chip_left / CHIP).min(1.0).sqrt();
                    let c = hurt_colour(l.cause);
                    // Fading toward the bar's dark, not see-through (a
                    // mark's colour replaces what is under it).
                    let mix = |i: usize| (c[i] as f32 * a + slime_mould::world::marks::HEALTH_GONE[i] as f32 * (1.0 - a)) as u8;
                    let lit = [mix(0), mix(1), mix(2), 255];
                    // Its own short bar over the dark part only, from the
                    // health left to where it was: the inner bar is 18
                    // pixels wide (`Marks::health`), and a bar's anchor is a
                    // world point (a mark's colours replace what is under
                    // them, so a see-through back would cut a hole).
                    // A one-pixel dark notch at its left where the health
                    // left meets it (the colour check, 11-24: a bite's
                    // crimson on a red bar, and fire's orange on an amber
                    // one under protanopia and deuteranopia, read as more
                    // of the bar). The notch is cut from the chip, so it
                    // grows nothing.
                    let notch = if hp > 0.0 { 1.0 } else { 0.0 };
                    let (left, right) = (-9.0 + 18.0 * hp + notch, -9.0 + 18.0 * top);
                    if right - left > 0.4 {
                        let mid = (left + right) / 2.0 / zoom.max(1e-3);
                        self.marks.bar((s.x + mid, s.y), below, ((right - left) / 2.0, 1.5), 1.0, lit, lit);
                    }
                }
            }
        }
        for (at, below, half, fill, colour, back) in over_bars {
            self.marks.bar(at, below, half, fill, colour, back);
        }
        for (at, off, text, scale, colour) in over {
            self.marks.label(at, off, &text, scale, colour);
        }
        let units = self.units();
        self.controls.prune(&units);
        // No selection outline round a squad told to heal (owner 12-08
        // 20:42Z: "the white formation circle always shows up when
        // healing. Stop that."): packed round its crystal (`Game::huddle`),
        // the outline of the whole squad ran as one big white circle round
        // the huddle and over the heartbeat's light. It is still selected
        // (its card, its orders); the outline is back once it stops
        // healing.
        let shown: Vec<_> = units
            .into_iter()
            .map(|mut u| {
                if g.soldiers.get(u.id).is_some_and(|s| g.squads.get(s.squad as usize).is_some_and(|q| q.heal)) {
                    u.alive = false;
                }
                u
            })
            .collect();
        self.controls.marks(&shown, &self.camera, r, &mut self.marks);
        // Over the selection rings too, so a ring's line never runs
        // through the number (polish review 11-23, finding 5).
        for (at, off, text, scale, colour) in plates {
            self.marks.plate(at, off, &text, scale, LABEL_PLATE);
            self.marks.label(at, off, &text, scale, colour);
        }
        // The move button held (formations thread, 2026-11-28; owner
        // 06:12Z: "if you click and hold the ghost the of soliders in the
        // new location in formation show up"): a thin accent ring where
        // each soldier will stand (accent, as the split's rings: white
        // already means selected), and the spread by the cursor while it
        // drags. A ring a little over half a soldier's size: at the soldier's
        // own size (0.8) a tight squad's rings ran into one tangle at
        // zoom 12, and this keeps each place apart.
        if let Some((pts, x)) = self.move_ghost() {
            let px = (r * self.camera.zoom * 0.55).max(2.0);
            // A place its soldier can't hold, drawn faint: only when too
            // little ground lies open near the point for all of them
            // (`Game::ghost_stands`; every other place is where its
            // soldier will stand).
            let faint = [theme::ACCENT[0], theme::ACCENT[1], theme::ACCENT[2], theme::ACCENT[3] / 3];
            // A front rank dragged: a tick out of each front rank place the
            // way it will face, so the front side reads at a glance (review
            // 2026-11-30: every ring looked the same, and which side was
            // the front had to be guessed).
            let front = self.sq.as_ref().and_then(|s| s.drag).and_then(|d| self.move_front(&d));
            if let Some(f) = &front {
                let gap = g.front_gap(f.x);
                let tick = 1.6 * px / self.camera.zoom.max(1e-3);
                let mut i = 0;
                for part in &f.parts {
                    let n = g.members(part.q).len();
                    for &(p, _) in pts.iter().skip(i).take(n) {
                        // An arc's front rank is the one on the drawn curve,
                        // each tick toward its focus (a cup) or away (a
                        // guard); a line's, the rank ahead.
                        let (front, way) = match f.focus {
                            Some(c) => {
                                let (dx, dy) = (c.0 - p.0, c.1 - p.1);
                                let d = dx.hypot(dy).max(1e-3);
                                let s = f.bend.signum();
                                ((d - f.bend.abs() * gap) * s < 0.5 * gap, (dx / d * s, dy / d * s))
                            }
                            None => ((p.0 - part.mid.0) * part.face.0 + (p.1 - part.mid.1) * part.face.1 > -0.5 * gap, part.face),
                        };
                        if front {
                            let a = (p.0 + way.0 * tick * 0.6, p.1 + way.1 * tick * 0.6);
                            let b = (p.0 + way.0 * tick * 1.3, p.1 + way.1 * tick * 1.3);
                            self.marks.stroke(a, b, 2, theme::ACCENT);
                        }
                    }
                    i += n;
                }
                // A cup's focus: the point every gun on its front rank
                // stands the same distance from.
                if let (Some(c), true) = (f.focus, f.bend > 0.0) {
                    self.marks.ring_thin(c, px * 1.6, 1.2, theme::ACCENT);
                }
            }
            for (p, ok) in pts {
                self.marks.ring_thin(p, px, 1.2, if ok { theme::ACCENT } else { faint });
            }
            // A drag turns it (21:57Z: "As you move the mouse around the
            // click spot the formation rotates"): a dashed line from the
            // point to the cursor shows the way it will face.
            // A line, a column and a blob turn (owner 2026-11-30 17:03Z);
            // a ring looks the same any way round.
            if let (Some(c), Some(d)) = (self.cursor_world(), self.sq.as_ref().and_then(|s| s.drag).filter(|d| d.face.is_some() && g.squads.get(d.q as usize).is_some_and(|sq| sq.formation.turns()))) {
                self.marks.line(d.at, c, 6.0, theme::ACCENT);
            }
            if let (Some(at), true) = (self.cursor_world(), self.sq.as_ref().and_then(|s| s.drag).is_some_and(|d| d.shown)) {
                let i = slime_mould::mould::larder_world::nearest_step(x) as usize;
                let name = slime_mould::mould::larder_world::SPREAD_NAMES[i];
                // A front rank dragged: how many stand abreast too.
                let label = match &front {
                    Some(f) if f.bend > 0.0 => format!("Cup, {} abreast, {name} ({x:.1}x)", f.abreast),
                    Some(f) if f.bend < 0.0 => format!("Guard, {} abreast, {name} ({x:.1}x)", f.abreast),
                    Some(f) => format!("{} abreast, {name} ({x:.1}x)", f.abreast),
                    None => format!("{name} ({x:.1}x)"),
                };
                let off = (self.label_side(at, &label), -18.0);
                self.marks.plate(at, off, &label, 1.5, LABEL_PLATE);
                self.marks.label(at, off, &label, 1.5, theme::TEXT);
            }
            // The first few held moves say what a drag does (owner
            // 2026-11-29 06:13Z: "drag to spread, move around to turn";
            // `GHOST_HINTS`), under the spread by the cursor, or under the
            // point with no cursor (a film).
            if self.ghost_hint() {
                let d = self.sq.as_ref().and_then(|s| s.drag);
                if let Some(at) = self.cursor_world().or(d.map(|d| d.at)) {
                    let line = d.is_some_and(|d| self.front_drag(&d));
                    let text = if line { super::squadmode::FRONT_HINT } else { super::squadmode::GHOST_HINT };
                    let off = (self.label_side(at, text), 4.0);
                    self.marks.plate(at, off, text, 1.5, LABEL_PLATE);
                    self.marks.label(at, off, text, 1.5, theme::ACCENT);
                }
            }
        }
        // Y held (Squad and arsenal, 2026-11-28): the soldiers a split
        // would take, ringed, and "2 of 9" at the cursor.
        let going = self.split_preview();
        if !going.is_empty() {
            // Grouped as the selection rings are (`Controls::marks`), so the
            // ones that go read as one outline and never cross (art
            // direction rule 6), in the accent blue, as white already
            // means selected (Look's review of #893).
            let ring = (r * self.camera.zoom * 0.95).max(2.0) + 2.0;
            let at: Vec<(f32, f32)> = going.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect();
            for o in slime_mould::world::controls::outline_groups(&at, ring / self.camera.zoom.max(1e-6), self.controls.ring_link) {
                o.stroke(o.r, self.camera.zoom, 2, theme::ACCENT, &mut self.marks);
            }
            if let (Some((k, n)), Some(at)) = (self.split_count(), self.cursor_world()) {
                let label = format!("{k} of {n}");
                let off = (12.0, -18.0);
                self.marks.plate(at, off, &label, 1.5, LABEL_PLATE);
                self.marks.label(at, off, &label, 1.5, theme::TEXT);
            }
        }
    }

    pub(super) fn model(&self, hover: Option<(f32, f32)>, ghost: Option<Ghost>) -> Model {
        let Some(g) = &self.game else { return Model::default() };
        let r = g.rules;
        let sc = g.world.scale();
        let sel = self.living(&self.controls.selected);
        // Held at the end through its beat (`ending`).
        let t = self.clock_now(g);
        let clock = |t: f32| format!("{}:{:02}", t as u32 / 60, t as u32 % 60);
        // Income only (owner, 2026-11-15: the flow "should always be
        // positive"; build costs "should just come out of the bank"): the
        // rate food came in over the last 3 game seconds, read from the
        // ledger like the Food panel's head so the two always agree
        // (2026-12-05: the top bar read `Game::income` over 10 s of the
        // window's clock and the panel the ledger over 3 s, so his
        // screenshot showed +13/s over +11/s). It was once the bank's net
        // change, so a placed building showed as "-50/s" for 10 s.
        let rate = (g.ledger.rows.len() >= 2).then(|| g.income_rate(FOOD_RATE_SECS));
        let lost = g.soldiers.iter().filter(|s| !s.alive).count();
        let took = g.take_share();
        let mut m = Model {
            resources: vec![
                Resource {
                    icon: Icon::Crystal,
                    colour: theme::ENERGY,
                    label: "Food: the bank, and what comes in a second over the last 3 seconds (pumps, draining, the kill box). Click it for where it comes from. Soldiers, walls and buildings cost it once, straight from the bank".to_string(),
                    value: format!("{:.0}", g.bank),
                    rate: rate.map(|v| format!("+{v:.0}/s")),
                },
                // Starfall and cores (Boss cores thread, 2026-11-21): the
                // shop points found this planet, with what is coming in now
                // (the drops soldiers stand on, and those just emptied), so
                // a pickup is seen to pay where the money is counted.
                // Before, they showed only on the planet's end screen.
                Resource {
                    icon: Icon::Upgrade,
                    colour: [255, 214, 90, 255],
                    label: "Shop points found on this planet: stand soldiers by fallen ore or a broken boss's core to take them. The win pays its own points at the end".into(),
                    value: format!("{}", g.starfall.earned()),
                    rate: {
                        let now = g.world.ticks();
                        let recent = (CASHED_SECS * g.rules.tps as f32) as u64;
                        let taking: f32 = g.starfall.live.iter().filter(|d| d.down && d.takers > 0 && d.left > 0.01).map(|d| d.taken).sum::<f32>()
                            + g.starfall.cashed.iter().filter(|c| now.saturating_sub(c.tick) < recent).map(|c| c.taken).sum::<f32>();
                        (taking >= 1.0).then(|| format!("+{}", taking.floor() as u32))
                    },
                },
                Resource { icon: Icon::Soldier, colour: theme::TEXT, label: format!("Soldiers alive (at most {})", r.max_squad), value: format!("{}", g.alive()), rate: if g.training.is_empty() { (lost > 0).then(|| format!("-{lost} lost")) } else { Some(format!("+{} training", g.training.len())) } },
                Resource { icon: Icon::Mould, colour: [196, 220, 120, 255], label: if g.world.garden.is_some() { "The enemy slime: how much is alive".into() } else { "The slime: how much is alive".into() }, value: thousands(g.mould), rate: g.core_down.map(|_| "core taken".into()) },
                Resource { icon: Icon::Target, colour: theme::ACCENT, label: "Your share of the charge gone from the crystals (with the slime's size, the score at 15:00)".into(), value: format!("{:.0}%", took * 100.0), rate: None },
            ],
            // The gun range has no time limit to show. A run's planet counts
            // up (owner, 2026-11-20 14:10Z: "there should not be a countdown
            // clock"): the time, then the speed star's time until it passes,
            // and the stalemate's limit only in its last two minutes.
            clock: if self.args.range.is_some() || r.endless.on {
                clock(t)
            } else if r.par > 0.0 {
                if t < r.par {
                    format!("{}  \u{b7}  star by {}", clock(t), clock(r.par))
                } else if t >= r.cap - 120.0 {
                    format!("{}  \u{b7}  the planet ends at {}", clock(t), clock(r.cap))
                } else {
                    clock(t)
                }
            } else {
                format!("{} / {}", clock(t), clock(r.cap))
            },
            speed: if self.paused { Some("Paused".into()) } else if self.fast { Some("x4".into()) } else { None },
            // The top bar's wrench (owner 2026-12-05), in the squad game.
            repair: self.sq.is_some().then(|| {
                let key = slime_mould::world::ui::key_name(super::squadmode::REPAIR_KEY).unwrap_or_default();
                (self.repair_mode, if self.repair_mode { format!("Repair mode: click hurt buildings to repair them; right click, Esc or {key} to stop") } else { format!("Repair ({key}): then click hurt buildings to repair them") })
            }),
            // The switches this round plays off their default (the play
            // log's `switches=` says the same).
            // The slime viewer's saved tweaks count as not the default game.
            trying: slime_mould::build::switches::state(&self.args.keys).into_iter().map(|(s, choice)| format!("{} {choice}", s.label)).chain((!self.tweaks.is_empty()).then(|| format!("your slime tweaks ({})", self.tweaks.count()))).collect(),
            // Every switch, for the pause menu's Experiments page.
            experiments: experiments::rows(&self.args.keys, &self.exp_next),
            most_off: slime_mould::build::switches::MOST_OFF,
            objective: Some(if let Some(tr) = &self.mission {
                origin_line(g, tr.progress_line())
            } else if self.range_box.as_ref().is_some_and(super::rangebox::RangeBox::holds_orders) {
                "Gun range: a Trial, your orders wait for its end; F7 stops it".into()
            } else if self.args.range.is_some() {
                "Gun range: F5 a 20 s Trial, F8 on five seeds, F6 pins it as A, F7 resets, H the armory".into()
            } else if g.core_rule.kind == CoreKind::Headless {
                "Wipe out the slime, or out-harvest it and cut it down by 15:00".into()
            } else if g.core_down.is_some() {
                "Core taken: wipe out the slime, or cut it down by 15:00".into()
            } else {
                "Take the slime's core, or out-harvest it and cut it down by 15:00".into()
            }),
            idle: g.soldiers.iter().filter(|s| s.alive && s.order == Order::Hold).count(),
            // No hover card while WASD steers (the screen moves under a still cursor).
            aiming: self.sq.as_ref().is_some_and(|q| q.steering()),
            // The food pill opens the Food panel; the pause menu shows the
            // planet's economy so far (2026-11-30).
            food_at: Some(0),
            food: self.hud.food_open().then(|| Box::new(food_panel(g))),
            economy: self.hud.wants_economy().then(|| Box::new(end_economy(g))),
            shots: self.run_tally.as_ref().filter(|_| self.hud.wants_economy()).map(|t| Box::new(end_shots(t, g))),
            ..Model::default()
        };
        m.selection = sel.iter().map(|&k| {
            let s = g.soldiers[k];
            let badge = match s.order {
                Order::Hold => None,
                Order::Move(..) => Some(Icon::Move),
                Order::Fight(..) => Some(Icon::Attack),
                Order::Build(..) => Some(Icon::Wall),
                Order::Clear(..) => Some(Icon::Crystal),
                Order::Burn(..) => Some(Icon::Burn),
                Order::Guard(..) => Some(Icon::Shield),
                Order::Attack => Some(Icon::Attack),
            };
            Card { id: k, icon: Icon::Soldier, team: 0, hp: s.hp / r.hp, badge }
        }).collect();
        if sel.len() == 1 {
            let k = sel[0];
            let s = g.soldiers[k];
            let doing = match s.order {
                Order::Hold => "holding",
                Order::Move(..) => "moving",
                Order::Fight(..) if s.dense > 0 => "fighting its way",
                Order::Fight(..) => "attack-moving",
                Order::Build(b) => match g.buildings.get(b) {
                    Some(bd) => match bd.kind {
                        Kind::Turret => "building a turret",
                        Kind::Mortar => "building a mortar",
                        Kind::Sprayer => "building a sprayer",
                        Kind::Hunter => "building a hunter",
                        Kind::Lure => "building a lure",
                        Kind::Pump => "building a pump",
                        Kind::Outpost => "building an outpost",
                        Kind::Siren => "building a siren",
                        Kind::Beacon => "at the beacon",
                        Kind::Wall { .. } => "building a wall",
                    },
                    None => "building",
                },
                Order::Clear(..) if s.homing => "carrying charge home",
                Order::Clear(..) => "harvesting a crystal",
                Order::Burn(..) => "holding a burn line",
                Order::Guard(..) => "guarding",
                Order::Attack => "attacking the core",
            };
            m.info = Some(Info {
                icon: Icon::Soldier,
                colour: team_colour(0),
                title: format!("Soldier {}", k + 1),
                subtitle: format!("{doing}, {}", stance_name(s.stance)),
                hp: Some((s.hp / r.hp, format!("{:.0} / {:.0}", s.hp, r.hp))),
                stats: vec![
                    ("Carrying".into(), format!("{:.0} / {:.0}", s.carry, r.carry)),
                    ("Stance".into(), stance_name(s.stance).into()),
                    ("Gun".into(), g.gun(s.squad as usize).title()),
                    // Its own: high ground stretches it (`Game::high_reach`).
                    ("Range".into(), match g.high_reach(k) {
                        h if h > 1.005 => format!("{:.0} cells (high ground +{:.0}%)", g.soldier_reach(k), (h - 1.0) * 100.0),
                        _ => format!("{:.0} cells", g.gun_range(s.squad as usize)),
                    }),
                    ("A shot".into(), if r.price > 0.0 { format!("{:.0} food", r.price) } else { format!("free, one every {:.1} s", g.gun(s.squad as usize).every()) }),
                    ("Slime on it".into(), format!("{}", s.touching)),
                    ("Tools held".into(), format!("{} / {}", g.kit.held(k), g.kit.rules.carry_max)),
                ],
                note: None,
            });
        }
        if let Some(bk) = self.building_shown(g) {
            m.info = Some(self.building_info(g, bk));
        }
        if self.larder_sel && sel.is_empty() {
            m.info = Some(Info {
                icon: Icon::Hold,
                colour: [214, 196, 150, 255],
                title: "Your base".into(),
                subtitle: match g.rally {
                    Order::Clear(..) => "new soldiers go to harvest".into(),
                    Order::Move(..) => "new soldiers go to the rally point".into(),
                    _ => "new soldiers wait here".into(),
                },
                hp: None,
                stats: vec![("Bank".into(), format!("{:.0}", g.bank)), ("Harvested".into(), format!("{:.0}", g.harvested)), ("Eaten by the slime".into(), format!("{:.0}", g.stolen)), ("Soldiers".into(), format!("{} / {}", g.alive(), r.max_squad))],
                note: Some("B buys a soldier. Right-click sets where new soldiers go; on a crystal they start harvesting it.".into()),
            });
        }
        // The hover card: a crystal or the larder under the cursor.
        if let Some(p) = hover {
            if (p.0 - g.larder.0).hypot(p.1 - g.larder.1) <= 3.0 * sc {
                m.hover = Some(Info {
                    icon: Icon::Hold,
                    colour: [214, 196, 150, 255],
                    title: "Your base".into(),
                    subtitle: "your base".into(),
                    hp: None,
                    stats: vec![("Bank".into(), format!("{:.0}", g.bank)), ("Harvested".into(), format!("{:.0}", g.harvested)), ("Eaten by the slime".into(), format!("{:.0}", g.stolen))],
                    note: Some("Harvesters bring charge here; bought soldiers stand here. Slime touching it eats the bank.".into()),
                });
            } else if let Some((i, c)) = g.crystal_at(p) {
                let charge = g.world.crystals()[i].1;
                let full = self.charge0.get(i).copied().unwrap_or(1.0).max(1.0);
                m.hover = Some(Info {
                    icon: Icon::Crystal,
                    colour: theme::ENERGY,
                    title: crystal_name(i),
                    subtitle: format!("{:.0}% of its charge left", 100.0 * charge / full),
                    hp: Some((charge / full, format!("{:.0} food", charge / r.charge))),
                    stats: vec![("Size".into(), format!("{:.0} cells across", 2.0 * g.world.crystal_r(i) / sc))],
                    note: Some(if (c.0 - g.core.0).hypot(c.1 - g.core.1) < 1.0 { "Where the slime grew from. Stand on it with no slime near for 5 s to take it.".into() } else { "Right-click with soldiers selected to harvest it and hold it.".into() }),
                });
            }
        }
        let any = !sel.is_empty();
        let squads = self.sq.is_some();
        // The commanded squad's device slot (and those commanded with it):
        // seconds left, the cooldown it was set to (`Game::device_ready_in`).
        let device_slot = g.active.filter(|_| squads).map(|q| g.device_ready_in(q));
        let stance = sel.first().map(|&k| g.soldiers[k].stance).filter(|&f| sel.iter().all(|&k| g.soldiers[k].stance == f));
        let need = |cost: f32| (g.bank < cost).then(|| format!("Need {:.0} more food", cost - g.bank));
        let no_sel = || Some(if squads { "Take command of a squad first".to_string() } else { "Select soldiers first".to_string() });
        // Those in training count toward the cap (`Game::army`).
        let full = g.army() >= r.max_squad;
        let b = r.build;
        let room = g.standing() < b.max;
        // A building placed by a click (the build page's, and Pump on the
        // main card, owner's Card 2 of 2026-11-15 19:38Z).
        let place = |id: u32, slot: (u8, u8), icon: Icon, name: &str, key: KeyCode, cost: f32, about: String| Command {
            target: Target::Point { radius: b.touch * sc },
            cost: Some(format!("{cost:.0}")),
            ready: g.bank >= cost && room,
            why_not: if room { need(cost) } else { Some(format!("At most {} buildings", b.max)) },
            about,
            ..Command::new(id, slot, icon, name, key)
        };
        let pump = |slot: (u8, u8)| place(PUMP, slot, Icon::Pump, "Pump", KeyCode::KeyU, b.pump_cost, format!("The main income. Snaps onto a crystal and draws it into the bank, more from bigger crystals ({:.0} a second plus {:.2} times the square root of its food). Click a pumped crystal to upgrade it: {:.1}x the draw and {:.2}x the food a level, 3 levels, for {:.0} s of the food it adds (at least {:.0}).", b.pump_rate, b.pump_root, b.pump_up_rate, b.pump_up_yield, b.pump_up_payback, b.pump_up_cost));
        // The card's slots are (row, column) on its 5 x 2 grid (`ui::CARD_COLS`).
        // Card 2 (owner 2026-11-15 19:38Z): one fire button that cycles,
        // Pump on the main card, Heal and Lookouts off the squad panel onto
        // it, the wall on the Build page, no empty tile. Burn a line went
        // (owner 19:51Z) and Guard took its F.
        let at = |rts: (u8, u8), sq: (u8, u8)| if squads { sq } else { rts };
        let fire_name = match stance {
            Some(Stance::HoldFire) => "Hold fire",
            Some(Stance::Free) => "Free fire",
            Some(Stance::Defend) => "Defend",
            None if any => "Mixed fire",
            None => "Fire",
        };
        let fire_about = format!(
            "Click to cycle what the soldiers shoot by themselves: hold fire (nothing), defend (only slime within {:.0} cells, on a crystal it works or on what it guards; the default) and free fire (the thickest slime in reach, {:.0} cells{}). Z, X and C pick one.",
            r.defend,
            g.gun_range(sel.first().map_or(0, |&k| g.soldiers[k].squad as usize)),
            if r.price > 0.0 { format!("; every shot costs {:.0} food", r.price) } else { String::new() }
        );
        // The squad mode's fire mode, apart from Hold fire (owner 2026-11-21
        // 05:04Z: "hold fire should be a separate button from defend vs
        // free fire"): a held soldier's mode is the one it goes back to
        // (`App::unheld`).
        let mode_of = |k: usize| match g.soldiers[k].stance {
            Stance::HoldFire => self.unheld.get(&k).copied().unwrap_or(Stance::Defend),
            st => st,
        };
        let mode = sel.first().map(|&k| mode_of(k)).filter(|&f| sel.iter().all(|&k| mode_of(k) == f));
        let held = any && sel.iter().all(|&k| g.soldiers[k].stance == Stance::HoldFire);
        let mut cmds = vec![
            Command { target: Target::Point { radius: 2.0 * sc }, ready: any, why_not: no_sel(), about: format!("Walk there, stopping to fire freely at any slime in reach on the way. Click the core to attack it: stand on it with no slime near for {:.0} s and it can grow no more. Shift queues it.", r.core_secs), ..Command::new(ATTACK, (0, 0), Icon::Attack, "Attack-move", KeyCode::KeyA) },
            Command { ready: any, why_not: no_sel(), about: "Drop the order and stand still; still fires by its stance.".into(), ..Command::new(STOP, (0, 1), Icon::Stop, "Stop", KeyCode::KeyS) },
            Command { target: Target::Point { radius: 2.0 * sc }, ready: any, why_not: no_sel(), about: format!("Go to a crystal, hold it, and carry its charge to your base, {:.0} food a load. Right-click on a crystal does the same.", r.carry), ..Command::new(HARVEST, at((0, 2), (0, 2)), Icon::Crystal, "Harvest a crystal", KeyCode::KeyG) },
            Command {
                target: Target::Point { radius: r.guard_r * sc },
                ready: any,
                why_not: no_sel(),
                about: format!("Click a spot, a building or a crystal: the {} goes there and shoots slime coming onto it ({:.0} cells round a spot, {:.0} past a crystal's or a building's edge), on top of its own defence, till it gets another order. Not on hold fire.", if squads { "squad" } else { "soldier" }, r.guard_r, GUARD_RIM),
                ..Command::new(GUARD, at((0, 3), (0, 1)), Icon::Shield, "Guard", KeyCode::KeyF)
            },
            if squads {
                Command {
                    ready: any,
                    why_not: no_sel(),
                    about: format!(
                        "Click to switch what the soldiers shoot by themselves: defend (only slime within {:.0} cells, on a crystal it works or on what it guards; the default) or free fire (the thickest slime in reach, {:.0} cells{}). Hold fire is its own button; switched here while held, they fire this way once it is let go.",
                        r.defend,
                        g.gun_range(sel.first().map_or(0, |&k| g.soldiers[k].squad as usize)),
                        if r.price > 0.0 { format!("; every shot costs {:.0} food", r.price) } else { String::new() }
                    ),
                    ..Command::new(FIRE, (0, 3), if mode == Some(Stance::Free) { Icon::Target } else { Icon::Eye }, match mode {
                        Some(Stance::Free) => "Free fire",
                        Some(_) => "Defend",
                        None if any => "Mixed fire",
                        None => "Fire",
                    }, KeyCode::KeyX)
                }
            } else {
                Command {
                    ready: any,
                    why_not: no_sel(),
                    about: fire_about,
                    also: vec![(KeyCode::KeyZ, HOLD_FIRE), (KeyCode::KeyX, DEFEND), (KeyCode::KeyC, FREE)],
                    ..Command::new(FIRE, (0, 4), match stance {
                        Some(Stance::HoldFire) => Icon::Close,
                        Some(Stance::Free) => Icon::Target,
                        _ => Icon::Eye,
                    }, fire_name, KeyCode::KeyX)
                }
            },
            // Training (`Rules::recruit_time`, owner 2026-11-28 17:07Z): the
            // queue of the squad B would train in (the commanded one, else
            // the lowest; 22:10Z: clear who trains each one) as the button's
            // wipe and badge. Every squad's own queue is on its tile. The
            // button stays live: more can be queued.
            {
                let who = g.trainer();
                let (queued, left) = g.training_of(who);
                let train = r.recruit_time;
                let mut about = if squads { "A new soldier, at the side of the squad you command (or your first squad), firing as it does.".to_string() } else { "A new soldier at your base.".to_string() };
                if train > 0.0 {
                    let by = who.map_or(String::new(), |q| format!(" Squad {} trains it;", q + 1));
                    about += &format!(" Paid now.{by} each soldier takes {train:.0} s, one after another in a squad. Every squad trains its own at once (its tile shows +N and a blue bar), each a little slower the more squads train. A split leaves the queue with the squad that keeps its number; combining joins the queues.");
                    if queued > 0 {
                        about += &format!(" In training here: {queued}, the next joins in {:.0} s. Right click to call the last one off, its food paid back.", g.train_eta(who).ceil());
                    }
                }
                Command {
                    cost: Some(format!("{:.0}", r.soldier_cost)),
                    ready: g.bank >= r.soldier_cost && !full,
                    why_not: if full { Some(format!("The squad is at its most, {}", r.max_squad)) } else { need(r.soldier_cost) },
                    about,
                    cooldown: if queued > 0 && train > 0.0 { (left / train).clamp(0.02, 1.0) } else { 0.0 },
                    wait: (queued > 0).then(|| format!("{queued}")),
                    ..Command::new(BUY, (1, 0), Icon::Recruit, "Buy a soldier", KeyCode::KeyB)
                }
            },
            // Pump's main-card slot is Heal's in the squad mode (below,
            // 2026-11-21); there Pump is on the Build page only.
            pump((1, 1)),
            Command { about: "Turrets, pumps, walls, lures and sirens.".into(), ..Command::new(BUILD_PAGE, (1, 3), Icon::Turret, "Build", KeyCode::KeyQ) },
            match device_slot {
                // The device slot's wait shows on the button that opens
                // the page too, so it is seen without opening it.
                // The seconds left go on the price line (the middle's
                // "14s" ran over the button's name).
                // Ready, it says so with a tick (Direction 12:18Z: a sign
                // when the slot is ready or charging, without opening it).
                Some((wait, total)) => Command {
                    cooldown: if wait > 0.0 { (wait / total.max(1e-3)).min(1.0) } else { 0.0 },
                    cost: Some(if wait > 0.0 { format!("{:.0}s", wait.ceil()) } else { "ready".into() }),
                    cost_icon: if wait > 0.0 { Icon::Clock } else { Icon::Check },
                    about: "The squad's device slot: blast, det cord, mine, sleep gas, whichever the run has. One at a time, free; after each the slot recharges (the device's own time) before the next.".into(),
                    ..Command::new(TOOLS_PAGE, (1, 4), Icon::Tools, "Tools", KeyCode::KeyE)
                },
                None => Command {
                    about: "The squad's tools: blast, det cord, mine, germ, sleep gas. Every soldier at your base picks one up; a selected soldier there takes up to five, and each one held costs carry.".into(),
                    ..Command::new(TOOLS_PAGE, (1, 4), Icon::Tools, "Tools", KeyCode::KeyE)
                },
            },
        ];
        // The squad mode's Hold fire and Formation (owner 2026-11-21
        // 05:04Z). Hold fire takes Heal's (0, 4), beside the fire button;
        // Formation takes the last slot, (1, 5), and opens the Formation
        // page.
        if squads {
            // The card's sixth column (owner 06:21Z: "Shrink the gun section
            // to get another column. Add walls to the main page."): Heal at
            // (0, 5), the wall at (1, 2) (as on the Build page, V). For a
            // few minutes Heal sat on the Formation page and then in Pump's
            // slot (owner 06:14Z: "heal is in formation?").
            let heal_off = g.active.map_or(no_sel(), |a| super::squadmode::heal_off(g, a));
            cmds.push(Command { ready: heal_off.is_none(), why_not: heal_off, about: "The squad stops where it is and heals, paying food from the bank: fast by a crystal you hold, slow elsewhere. Any order ends it.".into(), ..Command::new(HEAL_ORDER, (0, 5), Icon::Heart, "Heal", super::squadmode::HEAL_KEY) });
            cmds.push(Command {
                target: Target::Line { width: r.wall_width * sc },
                // The price a cell, bare: "20/cell" ran past the narrower
                // button's edge.
                cost: Some(format!("{:.0}", r.wall_cost)),
                ready: g.bank >= r.wall_cost,
                why_not: need(r.wall_cost),
                about: format!("A wall the slime has to wear through: {:.0} health a cell, Harden for more. Both ends within a soldier's range; {:.0} food a cell of its length. Doors are on the Build page.", r.wall_hp, r.wall_cost),
                ..Command::new(WALL, (1, 2), Icon::Wall, "Wall", KeyCode::KeyV)
            });
            cmds.push(Command {
                ready: any,
                on: held,
                why_not: no_sel(),
                about: "Click to stop the squad shooting by itself, and again to let it fire as the fire button says. Holding the left button still fires its volley at the cursor.".into(),
                ..Command::new(HOLD_FIRE, (0, 4), Icon::HoldFire, "Hold fire", KeyCode::KeyZ)
            });
            let f = g.active.map(|a| (g.squads[a].formation, g.squads[a].spread));
            let named = f.map(|(f, s)| {
                let mut n = super::squadmode::form_name(f, s);
                n[..1].make_ascii_uppercase();
                n
            });
            cmds.push(Command {
                ready: f.is_some(),
                why_not: no_sel(),
                about: format!("How the squad stands: a blob or a ring, and how far apart, tight to wide (now {}). Opens the formation page; [ and ] step the spread from anywhere.", named.as_deref().unwrap_or("none")),
                ..Command::new(FORM_PAGE, (1, 5), f.map_or(Icon::Formation, |(f, s)| form_icon(f, s)), named.as_deref().unwrap_or("Formation"), super::squadmode::FORMATION)
            });
        }
        // The rally point at (1, 2), or on the build page with the larder's
        // other places when sowing has that slot (own=1 fills the main
        // page). The squad mode has none (`squad_card_key`).
        let rally = Command {
            target: Target::Point { radius: 2.0 * sc },
            ready: true,
            about: "Where bought soldiers go: on a crystal they start harvesting it, elsewhere they walk there. Also: select your base and right-click.".into(),
            ..Command::new(RALLY, (1, 2), Icon::Rally, "Rally point", KeyCode::KeyR)
        };
        let mut rally = Some(rally);
        if g.world.garden.is_none() {
            cmds.extend(rally.take());
        }
        // The player's own mould (own=1): Sow on the main page in the RTS
        // round (the rally point's slot), on the tools page in the squad
        // mode (its main page is full); Road on the tools page.
        let mut road: Option<Command> = None;
        let mut sow: Option<Command> = None;
        if let Some(gd) = &g.world.garden {
            let all = |t: Task| any && sel.iter().all(|&k| gd.tasks.get(k) == Some(&t));
            let s = Command { ready: any, on: all(Task::Feed), why_not: no_sel(), about: format!("Sow your own slime (green): while on, the soldier spends {:.0} food a second from the bank, spread as charge where it walks, which your slime eats and grows on. Walk it where you want your slime to go. Press again to stop.", gd.tend.feed), ..Command::new(SOW, if squads { (1, 1) } else { (1, 2) }, Icon::Crystal, "Sow your slime", KeyCode::KeyW) };
            if squads {
                sow = Some(s);
            } else {
                cmds.push(s);
            }
            road = Some(Command { ready: any, on: all(Task::Road), why_not: no_sel(), about: "Lay a road of your slime's trail where the soldier walks, free: your slime follows it. Lead it to food or into the enemy, where it converts the enemy's slime it outweighs. Press again to stop.".into(), ..Command::new(ROAD, (1, 0), Icon::Road, "Lay a road", KeyCode::KeyY) });
        }
        if self.form_page && squads {
            // The Formation page: the shapes alone (owner 2026-11-28 06:12Z:
            // "go back to the old formation list that is just shapes and
            // spread is set when moving the solders", 07:09Z: "add column
            // to the list"). The spread is set by holding the move button
            // and dragging (`squadmode::MoveDrag`), or [ and ]. From 11-23
            // to 11-28 the page had two shapes on top and five spread steps
            // below. Each shape is drawn at the squad's spread; a pick
            // keeps the page open; T, Esc or Back close it.
            let now = g.active.map(|a| (g.squads[a].formation, g.squads[a].spread));
            let step = now.map_or(0, |n| n.1);
            let form = |id: u32, slot: (u8, u8), key: KeyCode, about: &str| {
                let f = super::form_of(id).unwrap_or_default();
                let mut name = f.name().to_string();
                name[..1].make_ascii_uppercase();
                let about = if id == F_LINE || id == F_ARC { about.to_string() } else { format!("{about} Hold the right button to see it where you send the squad; drag to spread it out or close it in.") };
                Command { ready: now.is_some(), on: now.map(|n| n.0) == Some(f), why_not: no_sel(), about, ..Command::new(id, slot, form_icon(f, step), &name, key) }
            };
            cmds = vec![
                form(F_BLOB, (0, 0), KeyCode::KeyZ, "A crowd round its middle: every gun near the others, the way to walk and fight. The default."),
                form(F_RING, (0, 1), KeyCode::KeyX, "A circle with its middle empty, facing out: for holding ground round a crystal, a pump or a turret with slime on every side."),
                // Line and column are one shape (owner 2026-11-29 21:12Z
                // card, "Drag the front rank"): a drag one or two abreast is
                // the column. `Formation::Column` stays for old replays.
                form(F_LINE, (0, 2), KeyCode::KeyC, "Ranks with every gun to the front, for a slime coming from one side. Hold the right button and drag along where the front rank should stand: the longer the drag, the more stand abreast (drag short for a column through a door), and the ranks fill in behind it. Bow the drag and it bends into an arc. Roll the wheel while holding to space them out or close them in."),
                // The arc (owner 2026-12-12, his card "Draw it"): a line's
                // drag, bowed. Its key is free on the page (Z, X, C taken).
                form(F_ARC, (0, 3), KeyCode::KeyV, "Ranks bent round a point. Bowed away from the slime it is a cup: every gun on its front rank stands as far from the point it curves round, so all of them reach a clump, a mini-boss or a gap's mouth at once. Bowed toward the slime it is a guard, a slice of a ring round a crystal or a pump. Hold the right button and drag along where the front rank should stand, bowing the drag to bend it; drawn straight it is a line again. Picked here or with C it is a cup round a point just inside its guns' reach."),
            ];
            cmds.push(Command { about: "Back to the squad's commands.".into(), ..Command::new(F_BACK, (1, 5), Icon::Back, "Back", super::squadmode::FORMATION) });
        }
        if self.tools_page {
            let k = &g.kit;
            let kr = k.rules;
            let held: u32 = (0..g.soldiers.len()).filter(|&i| g.soldiers[i].alive).map(|i| k.held(i)).sum();
            let device = device_slot;
            let tool = |id: u32, slot: (u8, u8), icon: Icon, name: &str, key: KeyCode, target: Target, price: f32, works: bool, about: String| match device {
                // The squad mode's device slot (`Cmd::Device`; owner
                // 2026-11-21 06:55Z): free, its cooldown beside it, and the
                // slot's wait on every button, since they share it.
                Some((wait, total)) => {
                    let cd = match id {
                        T_BLAST => kr.blast_cd,
                        T_CORD => kr.cord_cd,
                        T_MINE => kr.mine_cd,
                        T_GERM => kr.germ_cd,
                        T_GAS => kr.gas_cd,
                        _ => kr.mind_cd,
                    };
                    // Ready: the device's own cooldown on the price line;
                    // cooling: the slot's seconds left there instead (in
                    // the button's middle they ran over its name). A body
                    // on autocast (gun step E4, `Game::autocast`) says
                    // "auto" there too.
                    let tool = match id {
                        T_BLAST => 0,
                        T_MINE => 1,
                        T_CORD => 2,
                        T_GAS => 4,
                        _ => 8,
                    };
                    let auto = tool < 8 && g.autocast & (1 << tool) != 0;
                    let tag = if auto { " auto" } else { "" };
                    let auto_about = if auto { format!(" On autocast: it goes off on its own when the slot is ready and thick slime is in reach, at least {:.0} cells from the squad (the shop's Tools tab switches it).", kr.auto_gap) } else { String::new() };
                    Command {
                        target,
                        cost: Some(if wait > 0.0 { format!("{:.0}s{tag}", wait.ceil()) } else { format!("{cd:.0}s{tag}") }),
                        cost_icon: Icon::Clock,
                        ready: works && wait <= 0.0,
                        cooldown: if wait > 0.0 { (wait / total.max(1e-3)).min(1.0) } else { 0.0 },
                        why_not: if !works { Some("Not on the GPU world yet".into()) } else { (wait > 0.0).then(|| format!("The squad's device slot recharges: ready in {:.0} s", wait.ceil())) },
                        about: format!("{about} The squad's one device slot: a soldier of the squad within {:.0} cells sets it off, free, then the slot recharges for {cd:.0} s before any device goes again.{auto_about}", if tool < 8 && kr.reaches[tool] > 0.0 { kr.reaches[tool] } else { kr.reach }),
                        ..Command::new(id, slot, icon, name, key)
                    }
                }
                None => Command {
                    target,
                    cost: Some(format!("{price:.0}")),
                    ready: works && held > 0 && g.bank >= price,
                    why_not: if !works { Some("Not on the GPU world yet".into()) } else if held == 0 { Some("No soldier holds a tool; they take them at your base".into()) } else { need(price) },
                    about,
                    ..Command::new(id, slot, icon, name, key)
                },
            };
            cmds = vec![
                tool(T_BLAST, (0, 0), Icon::Grenade, "Blast", KeyCode::KeyB, Target::Point { radius: kr.blast_r * sc }, kr.blast_price, true, format!("Kills the slime within {:.0} cells and leaves a crater it can't hold trail in for {:.0} s. The blast's alarm wakes and stirs the slime nearby.{}", kr.blast_r, kr.crater_secs, if device.is_some() { String::new() } else { format!(" Thrown by a soldier holding a tool within {:.0} cells.", kr.reach) })),
                tool(T_CORD, (0, 1), Icon::Burn, "Det cord", KeyCode::KeyC, Target::Line { width: 2.0 * kr.cord_r * sc }, kr.cord_price, true, format!("A line of small blasts, each with its crater: a cut the slime can't knit for {:.0} s.{} At most {:.0} cells.", kr.crater_secs, if device.is_some() { String::new() } else { format!(" {:.0} food a cell.", kr.cord_price) }, kr.cord_max)),
                tool(T_MINE, (0, 2), Icon::Mine, "Mine", KeyCode::KeyD, Target::Point { radius: kr.mine_r * sc }, kr.mine_price, true, format!("Goes off as a blast when slime {} strong stands within {:.0} cells of it.", k.mine_trigger(g), kr.mine_r)),
                tool(T_GERM, (0, 3), Icon::Spore, "Germ", KeyCode::KeyG, Target::Point { radius: kr.germ_r * sc }, kr.germ_price, g.world.has_germ(), format!("Makes the slime within {:.0} cells sick; sickness travels along its tubes and starves what it passes.", kr.germ_r)),
                tool(T_GAS, (0, 4), Icon::Sleep, "Sleep gas", KeyCode::KeyS, Target::Point { radius: kr.gas_r * sc }, kr.gas_price, g.world.has_gas(), format!("Puts the slime within {:.0} cells to sleep for {:.0} s: it doesn't eat or bite. A blast or gunfire nearby wakes it.", kr.gas_r, kr.gas_secs)),
                // Provoke and Still (the simulation-use plan's B1 and B2,
                // 2026-11-17): test devices for the Mind statuses the gun
                // cards will cast; runs leave them out (`run_hidden`).
                tool(T_PROVOKE, (1, 2), Icon::Alert, "Provoke", KeyCode::KeyX, Target::Point { radius: kr.mind_r * sc }, kr.provoke_price, true, format!("The slime within {:.0} cells hears no news of food for {:.0} s: after 5 s it believes it is cut off, greys and charges the nearest soldier, or runs for a crystal.", kr.mind_r, kr.provoke_secs)),
                tool(T_STILL, (1, 3), Icon::Hold, "Still", KeyCode::KeyZ, Target::Point { radius: kr.mind_r * sc }, kr.still_price, true, format!("The slime within {:.0} cells stops charging for {:.0} s: no surge, panic or raid. It eats nothing meanwhile, so held long it starves and greys.", kr.mind_r, kr.still_secs)),
                Command { about: "Back to the soldiers' commands.".into(), ..Command::new(T_BACK, (1, 5), Icon::Back, "Back", KeyCode::KeyE) },
            ];
            cmds.extend(road);
            cmds.extend(sow);
        }
        if self.build_page {
            let lures = g.buildings.iter().filter(|q| q.alive && matches!(q.kind, Kind::Lure | Kind::Siren)).count();
            // Option 1 of the build page (owner 2026-11-15 19:53Z): what you
            // place along the top, the wall among them, most built first;
            // the switch and Back below. Cancel a build left it: click the
            // building instead (`App::building_sel`).
            cmds = vec![
                place(TURRET, (0, 0), Icon::Turret, "Turret", KeyCode::KeyT, b.turret_cost, format!("A gun that does not move: fires its loadout's gun at the thickest slime, now within {:.0} cells every {:.1} s, over walls. Its hits call a Swarmer. Slime touching it wears it down. Select a turret to make it render: {:.0} food, then slime killed in its range pays {:.2} food for each slime it kills.", g.turret_reach(None), g.turret_every(None), b.render_cost, b.render_food)),
                pump((0, 1)),
                place(MORTAR, (1, 2), Icon::Bomb, "Mortar", KeyCode::KeyB, b.mortar_cost, format!("Lobs a shell over walls at the thickest slime it sees within {:.0} cells, the longest reach there is, every {:.1} s; the shell lands a second or two later as a wide strike. It can't hit slime within {:.0} cells of itself. Fires the turrets' cards.", b.mortar_range, b.mortar_every, b.mortar_min)),
                place(HUNTER, (0, 5), Icon::Target, "Hunter", KeyCode::KeyX, b.hunter_cost, format!("Every {:.0} s one fast flat shot within {:.0} cells, at what matters most: the slime on the nearest crystal it holds, then a ripening fruit, a mini-boss, a marching raid, the slime's heart, and only then the thickest slime. Rock and walls stop its shot. Fires the turrets' cards.", b.hunter_every, b.hunter_range)),
                place(SPRAYER, (1, 4), Icon::Gas, "Sprayer", KeyCode::KeyN, b.sprayer_cost, format!("Sweeps a cone every {:.1} s at the slime within {:.0} cells and lays the turrets' next card in a strip of {} spots across the way it comes, on bare ground too. Wants field cards (gas, Tinder, Torch, Blast's craters); with Plain it lays only a thin kill.", b.sprayer_every, b.sprayer_range, b.sprayer_spots)),
                Command {
                    target: Target::Line { width: r.wall_width * sc },
                    cost: Some(format!("{:.0}/cell", r.wall_cost)),
                    ready: g.bank >= r.wall_cost,
                    why_not: need(r.wall_cost),
                    about: format!("A wall the slime has to wear through: {:.0} health a cell, Harden for more. Both ends within a soldier's range; costs {:.0} food a cell of its length.", r.wall_hp, r.wall_cost),
                    ..Command::new(WALL, (0, 2), Icon::Wall, "Wall", KeyCode::KeyV)
                },
                Command {
                    target: Target::Point { radius: 0.5 * slime_mould::mould::larder_world::DOOR_WIDTHS * r.wall_width * sc },
                    cost: Some(format!("{:.0}/cell", r.wall_cost)),
                    ready: g.bank >= r.wall_cost,
                    why_not: need(r.wall_cost),
                    about: "A door: a stretch of wall your soldiers walk through. To the slime it is wall, eaten at a wall's pace, and shots stop at it. Click a wall to cut one in, at once and as thick as the wall (a rising wall gets it as it rises). Costs as a wall that long.".into(),
                    ..Command::new(DOOR, (1, 3), Icon::Door, "Door", KeyCode::KeyG)
                },
                place(LURE, (0, 3), Icon::Lure, "Lure", KeyCode::KeyL, b.lure_cost, "Calm slime streams to it, round rock and walls, and eats it: draw it into your guns or off a crystal. Charging slime ignores it. Free to keep on.".to_string()),
                place(SIREN, (0, 4), Icon::Siren, "Siren", KeyCode::KeyY, b.siren_cost, format!("Calls every {:.0} s with the alarm the slime's kinds answer: a Sleeper wakes, a Sporer bursts, a Swarmer floods in. Plain slime ignores it.", b.siren_every)),
                Command { ready: lures > 0, why_not: Some("No lures or sirens".into()), about: "Switch every lure and siren on, or every one off if all are on.".into(), ..Command::new(LURES, (1, 0), Icon::Lure, "Lures, sirens on/off", KeyCode::KeyJ) },
                place(OUTPOST, (1, 1), Icon::Outpost, "Outpost", KeyCode::KeyI, b.outpost_cost, "A second drop-off for carried charge. It smells of your bank, and slime touching it eats from the bank.".into()),
                Command { about: "Back to the soldiers' commands.".into(), ..Command::new(BACK, (1, 5), Icon::Back, "Back", KeyCode::KeyQ) },
            ];
            // No Outpost without the larder (the squad mode): with nothing
            // carried home its only effects were smelling of the bank and
            // letting the mould eat from it (bug sweep's review, 11-14).
            if !g.rules.larder {
                cmds.retain(|c| c.id != OUTPOST);
            }
            // The rally point comes here only in the RTS round with the
            // player's own mould (sowing has its main-page slot): then every
            // slot is taken, and the mortar, the newest, gives up its own
            // (1, 2). Runs, and the squad mode, have no rally point.
            if rally.is_some() {
                cmds.retain(|c| c.id != MORTAR);
            }
            cmds.extend(rally.take());
        }
        // The squad mode: the card's letters off WASD (`squad_card_key`),
        // its words for a game with no larder.
        if squads {
            cmds = cmds
                .into_iter()
                .filter_map(|mut c| {
                    c.key = squad_card_key(c.id, c.key)?;
                    match c.id {
                        HARVEST => {
                            c.name = "Drain a crystal".into();
                            c.about = "The squad drains the crystal into the bank, fast, until it is gone for both sides. Ctrl + right click does the same; a plain right click guards it instead.".into();
                        }
                        ATTACK => c.about = "Send the squad there, stopping to fire at any slime in reach on the way; on the core, attack it.".into(),
                        BUY => c.about = "A new soldier joins the squad you control, at its side.".into(),
                        _ => {}
                    }
                    Some(c)
                })
                .collect();
        }
        // A building clicked with no soldiers or squad (owner 2026-11-15
        // 19:51Z, option b): its own card.
        if let Some(bk) = self.building_shown(g) {
            cmds = self.building_card(g, bk);
        }
        // A run's locks (`Run::has`): what its shop has not unlocked shows,
        // dimmed, with where to get it.
        if let Some(run) = &self.args.run {
            cmds.retain(|c| !run_hidden(c.id));
            // With no tool bought yet (a run's planet 1) the Tools button
            // stays and opens the page of locks: #660 (11-21) hid it, and
            // the owner read that as Tools gone from the card in runs
            // (2026-11-22 04:39Z: "we lost access to tool in the menu").
            if [T_BLAST, T_CORD, T_MINE, T_GAS].iter().all(|&id| run_lock(id).is_some_and(|k| !run.has(k))) {
                if let Some(c) = cmds.iter_mut().find(|c| c.id == TOOLS_PAGE) {
                    c.cost = None;
                    c.about = "The squad's devices: blast, mine, det cord, sleep gas. None unlocked yet in this run: the shop between planets sells them.".into();
                }
            }
            for c in &mut cmds {
                // A run has no sirens (`run_hidden`): the switch is the
                // lures' alone.
                if c.id == LURES {
                    c.name = "Lures on/off".into();
                    c.about = "Switch every lure on, or every one off if all are on.".into();
                    c.why_not = Some("No lures".into());
                }
                // An owned device body (gun step E3; Look, Direction 12:18Z):
                // its button takes the body's name, as the shop sells it,
                // and says what it carries. Bodies are the run's, every
                // squad's slot sets off the same one (Squad, 13:32Z).
                if let Some(kind) = body_of_button(c.id).filter(|&k| run.body_of(k).is_some()) {
                    c.name = kind.name().into();
                    let cards = run.body_cards(kind);
                    c.about = format!("{} {}", c.about, if cards.is_empty() { "It carries no cards: give it a loadout in the shop (or one marked \"Devices use this\").".to_string() } else { format!("It carries {}.", slime_mould::mould::rounds::name(&cards)) });
                }
                // The turret buttons are the quick-build slots (owner,
                // 2026-11-27 21:48Z; `quick_slot`): each takes its
                // design's name, icon and price, and says how it rolled
                // and what it fires; an empty one says how to fill it.
                if let Some(s) = quick_slot(c.id) {
                    let cost_now = |cost: f32| (g.bank >= cost && room, if room { need(cost) } else { Some(format!("At most {} buildings", b.max)) });
                    match (g.designs.get(s).copied().flatten(), run.quick.get(s)) {
                        (Some(d), Some(&l)) => {
                            let kind = slime_mould::mould::larder_world::design_kind(d.kind);
                            let cost = g.build_price(kind, (0.0, 0.0));
                            let cards = run.design_cards(l);
                            let fires = if cards.is_empty() { "no cards yet: give its loadout some in the shop".to_string() } else { slime_mould::mould::rounds::name(&cards) };
                            c.name = d.family.name().into();
                            c.icon = building_icon(kind);
                            c.cost = Some(format!("{cost:.0}"));
                            (c.ready, c.why_not) = cost_now(cost);
                            c.about = format!("Quick build {}: {}'s {}. {} {}. Every one fires {fires}. The shop's loadout bar picks which loadouts are here.", s + 1, run.loadout_name(l), d.title(), d.family.about(), d.line());
                        }
                        _ => {
                            c.name = format!("Quick build {}", s + 1);
                            c.icon = Icon::Turret;
                            c.cost = None;
                            c.ready = false;
                            c.why_not = Some("Empty: show a turret loadout in the shop and click Quick build".into());
                            c.about = format!("A slot for one of your turret loadouts (at most {}): its turret built here, as often as you like.", slime_mould::mould::larder_world::QUICK);
                        }
                    }
                    // All three along the top row, where the run's hidden
                    // siren and hunter were.
                    c.slot = [(0, 0), (0, 4), (0, 5)][s];
                }
                if run_lock(c.id).is_some_and(|k| !run.has(k)) {
                    c.ready = false;
                    c.locked = true;
                    c.why_not = Some("Locked: unlock it in the shop between planets".into());
                    c.about = format!("Locked in this run (the shop sells it). {}", c.about);
                }
            }
        }
        for c in &mut cmds {
            if c.ready {
                c.why_not = None;
            }
        }
        // Shop points only where ore falls (a run's planets).
        if !g.rules.star.on {
            m.resources.retain(|r| r.icon != Icon::Upgrade);
        }
        // A run's planet is won by wiping the slime out, with no score at
        // 15:00, so the share of the crystals' charge taken said nothing
        // there (controls review, 2026-11-21: "0%" sat on the bar all game).
        if self.args.run.is_some() {
            m.resources.retain(|r| r.icon != Icon::Target);
        }
        // A run's planet (owner, 11-27: "Everything should be as
        // unobtrusive on the screen as possible"): the slime's count moves
        // to its gauge in the middle (`slime_gauge`), and the shop points
        // show once there are some, or some coming.
        if self.args.run.as_ref().is_some_and(|r| !r.range) {
            m.resources.retain(|r| r.icon != Icon::Mould && !(r.icon == Icon::Upgrade && r.value == "0" && r.rate.is_none()));
        }
        if g.world.garden.is_some() {
            // The player's own mould beside the enemy's, in its colour.
            let own = g.world.counts_by_side().0;
            // After the enemy's (a run's shop points sit before the soldiers).
            let at = m.resources.iter().position(|r| r.icon == Icon::Mould).map_or(3, |i| i + 1).min(m.resources.len());
            m.resources.insert(at, Resource { icon: Icon::Mould, colour: [120, 230, 90, 255], label: format!("Your own slime (green): how much is alive. Sow it ({}); lay its roads from the tools page (E, then Y); it converts enemy slime it outweighs", if self.sq.is_some() { "U" } else { "W" }), value: thousands(own), rate: None });
        }
        m.commands = cmds;
        m.buildings = g
            .buildings
            .iter()
            .filter(|b| b.alive)
            .map(|b| Site {
                kind: b.kind.name(),
                at: b.at,
                to: if let Kind::Wall { to } = b.kind { Some(to) } else { None },
                r: r.build.touch * sc,
                hp: b.hp,
                max_hp: b.max_hp,
                built: b.built,
                working: b.working,
            })
            .collect();
        let throw = ghost.and_then(|(id, at, from)| self.throw_ghost(g, id, at, from));
        // The Starfall hint hangs below its drop's own dial; a first-sight
        // hint (`hints.rs`) rings its thing at the simulation's own size.
        (m.hint, m.hint_ring) = match (&self.star_hint.show, &self.hints.show) {
            (Some(h), _) => (Some(h.clone()), 0.0),
            (None, Some((text, at, ring, a))) => (Some((text.clone(), *at, *ring, *a)), *ring),
            (None, None) => (None, 0.0),
        };
        m.coach = self.coach.show.clone();
        let run = self.args.run.as_ref().filter(|r| !r.range);
        let tier = run.map(|r| r.level().tier);
        m.tell = tier.and_then(|t| slime_tell(g, t));
        // A Rescue planet's line takes the twist's pill (it has no twist).
        m.twist_click = g.endless_calls();
        m.twist = match (g.endless_now(), g.rescue_now()) {
            (Some(now), _) => Some((Icon::Outpost, now, if g.endless_calls() { ENDLESS_CALL } else { ENDLESS_CARD }.to_string())),
            (None, Some(now)) => Some((Icon::Group, now, slime_mould::mould::run::RESCUE_CARD.to_string())),
            (None, None) => run.and_then(|r| r.twist()).and_then(|t| twist_tell(g, &t)),
        };
        // A run's middle (owner, 11-27): the slime's size as a bar in the
        // goal line's place, the heart and the stalemate as red pills. The
        // goal stays in the model for the pause menu, as its own words
        // alone: "(1%: slime count 40,149 \u{2192} 0); a heart guards a
        // crystal: 1,660 of 1,660 left, breaks under 166" ran onto a row
        // of its own and said what the gauge now shows.
        if let (Some(tier), Some(tr)) = (tier, &self.mission) {
            m.gauge = Some(slime_gauge(g, tier));
            m.alarms = run_alarms(g, tr);
            m.objective = Some(tr.mission.says.clone());
        }
        // The landing card: whole for `INTRO_SECS` of game time (it holds
        // while paused), then fading over `INTRO_FADE`; or, from the
        // player's first key or click (`intro_seen`), fading over
        // `INTRO_GONE` of real time, whichever is sooner.
        m.intro = self.intro.as_ref().and_then(|(i, at)| {
            let since = g.time() - at;
            let shown = ((INTRO_SECS + INTRO_FADE - since) / INTRO_FADE).clamp(0.0, 1.0);
            let pressed = self.intro_seen.map_or(1.0, |t| (1.0 - t.elapsed().as_secs_f32() / INTRO_GONE).clamp(0.0, 1.0));
            let a = shown.min(pressed);
            (a > 0.0).then(|| slime_mould::world::ui::Intro { alpha: a, ..i.clone() })
        });
        (m.ghost_ok, m.ghost_note) = match ghost {
            _ if throw.is_some() => {
                let (_, ok, note) = throw.as_ref().unwrap();
                (*ok, Some(note.clone()))
            }
            Some((HARVEST, at, _)) => match g.crystal_at(at) {
                Some((i, _)) => (true, Some(format!("harvest {}", crystal_name(i).to_lowercase()))),
                None => (false, Some("not on a crystal".into())),
            },
            // Laid as `Game::wall_snap` makes the drag (owner 2026-11-30):
            // stopped at rock, lapped into it.
            Some((WALL, at, Some(from))) => match g.wall_snap(from, at) {
                None => (false, Some("only rock or water under this line".into())),
                Some((from, at)) => {
                let price = g.wall_price(from, at);
                if g.bank < price {
                    (false, Some(format!("{price:.0} food, {:.0} short", price - g.bank)))
                } else if let Some(why) = g.build_blocked(Kind::Wall { to: at }, from) {
                    (false, Some(why.into()))
                } else {
                    (true, Some(format!("{price:.0} food, release to lay")))
                }
                }
            },
            Some((WALL, at, None)) if !g.rules.build.anywhere && !g.reachable(at) => (false, Some("out of every soldier's range".into())),
            // A door: where it goes (`Game::door_line`), and so its price.
            // A door: a click on a wall (`Game::door_from_click`), and so
            // its price.
            Some((DOOR, at, _)) => match g.door_from_click(at) {
                None => (false, Some("click on a wall".into())),
                Some((from, to)) => {
                    let (a, b, _) = g.door_line(from, to);
                    let price = g.wall_price(a, b);
                    if g.bank < price {
                        (false, Some(format!("{price:.0} food, {:.0} short", price - g.bank)))
                    } else if let Some(why) = g.build_blocked(Kind::Wall { to: b }, a) {
                        (false, Some(why.into()))
                    } else {
                        (true, Some(format!("{price:.0} food, click to cut a door in this wall")))
                    }
                }
            },
            // On a crystal with a pump: the pump's upgrade (owner,
            // 2026-11-15: "you should be able to upgrade them").
            Some((PUMP, at, _)) if g.pump_crystal(at).and_then(|c| g.pump_on(c)).is_some() => {
                let b = g.pump_crystal(at).and_then(|c| g.pump_on(c)).unwrap();
                let level = g.buildings[b].level;
                match g.upgrade_price(b) {
                    Some(p) if g.bank >= p => (true, Some(format!("upgrade to level {}: {p:.0} food, click", level + 1))),
                    Some(p) => (false, Some(format!("upgrade to level {}: {p:.0} food, {:.0} short", level + 1, p - g.bank))),
                    None if !g.buildings[b].up() => (false, Some("its pump is still being built".into())),
                    None => (false, Some(format!("its pump is at the top level ({level})"))),
                }
            }
            // On a standing turret: its render upgrade (the kill box pays).
            Some((TURRET, at, _)) if g.turret_at(at).is_some() => {
                let b = g.turret_at(at).unwrap();
                match g.upgrade_price(b) {
                    Some(p) if g.bank >= p => (true, Some(format!("render: {p:.0} food, click"))),
                    Some(p) => (false, Some(format!("render: {p:.0} food, {:.0} short", p - g.bank))),
                    None if !g.buildings[b].up() => (false, Some("its turret is still being built".into())),
                    None => (false, Some("this turret already renders".into())),
                }
            }
            Some((id, at, _)) if self.places(id).is_some() => {
                let kind = self.places(id).unwrap();
                match g.build_blocked(kind, at) {
                    Some(why) => (false, Some(why.into())),
                    None if g.reachable(at) => (true, Some(format!("{:.0} food, click to build", g.build_price(kind, at)))),
                    None => (true, Some(format!("{:.0} food, click: a soldier walks there", g.build_price(kind, at)))),
                }
            }
            _ => (true, None),
        };
        m.throw = throw.map(|t| t.0);
        m.ghost_snap = match ghost {
            Some((PUMP, at, _)) => g.pump_crystal(at).map(|c| (g.world.crystals()[c].0, pump_rig_r(g, c))),
            _ => None,
        };
        m.ghost_line = match ghost {
            Some((WALL, at, Some(from))) => g.wall_snap(from, at),
            _ => None,
        };
        // The card waits while the end plays out in the picture (`ending`).
        // The gun range's box never shows an end card: a cleared box fills
        // again (`App::range_frame`).
        let shown = self.end_shown() && self.range_box.is_none();
        if let Some(tr) = self.mission.as_ref().filter(|t| shown && t.verdict.is_some()) {
            let mut end = mission_screen(tr, g);
            if let (Some(r), Some(v)) = (&self.args.run, tr.verdict) {
                use slime_mould::mould::run;
                let last = r.depth >= run::PLANETS;
                // A run's planet: which, and its slime. The slime's own
                // sentence (`run::does_to_you`) sat under the title until
                // 2026-11-22; the landing alert says it, and the card's
                // sentence is now what happened (`lead`).
                let tier = r.level().tier;
                end.place = format!("Planet {} of {} · {} · {}", r.depth, run::PLANETS, r.planet().name, title_case(tier.name()));
                // A stalemate's limit keeps its own title ("The slime held
                // on"): the run goes on, but the planet is not freed.
                if v.stars > 0 && v.cause != slime_mould::mould::campaign::Cause::Cap {
                    end.title = if last { "The home world is free".into() } else { format!("Planet {} freed", r.depth) };
                }
                let (label, line) = match (v.stars > 0, last) {
                    (true, true) => {
                        // The run's stars: the planets before (`Run::won`
                        // adds this one after the card) and this one's.
                        let stars: u32 = r.stars.iter().map(|&s| s as u32).sum::<u32>() + v.stars as u32;
                        ("The home world is free", format!("The run is won: all {} planets freed, {stars} of {} stars", r.depth, 3 * r.depth))
                    }
                    (true, false) => {
                        // Starfall and boss cores (`Game::starfall`) on top of the win's.
                        let (won, found) = (run::reward(r.depth, v.stars), g.starfall.earned());
                        let line = if found > 0 { format!("+{won} points for the planet, +{found} from starfall and cores ({} now)", r.points + won + found) } else { format!("+{won} points for the shop ({} now)", r.points + won) };
                        ("On to the shop", line)
                    }
                    // The endless mode's beacon fell: the waves it held,
                    // not a run's planets (the review, 12-01).
                    (false, _) if r.endless => {
                        let held = g.endless.as_ref().map_or(0, |e| e.held);
                        ("Back to the menu", format!("The beacon fell after {held} wave{} held", if held == 1 { "" } else { "s" }))
                    }
                    (false, _) => {
                        let freed = r.depth - 1;
                        let stars: u32 = r.stars.iter().map(|&s| s as u32).sum();
                        let line = match freed {
                            0 => format!("The run ends on planet 1 of {}", run::PLANETS),
                            1 => format!("The run ends on planet 2 of {}, after 1 planet freed ({stars} of 3 stars)", run::PLANETS),
                            f => format!("The run ends on planet {} of {}, after {f} planets freed ({stars} of {} stars)", r.depth, run::PLANETS, 3 * f),
                        };
                        ("End the run", line)
                    }
                };
                end.lines.push(line);
                m.carry_on = Some(label.into());
            }
            m.end = Some(end);
        } else if let Some(end) = g.end.filter(|_| shown) {
            m.end = Some(end_screen(end, g, t, map_title(&self.name, self.args.seed, self.run_step())));
        }
        // The end card's Shots tab (the gun range overhaul, 2026-12-01).
        if let (Some(e), Some(tally)) = (m.end.as_mut(), self.run_tally.as_ref()) {
            e.shots = Some(Box::new(end_shots(tally, g)));
        }
        m.help = if self.sq.is_some() {
            m.help_base = Some(squad_help());
            vec![
                ("Place a building".into(), "The squad walks there and raises it".into()),
                ("P".into(), "Pause".into()),
                ("Tab".into(), "Four times faster, or back".into()),
                ("N".into(), "Start the next map".into()),
                // The squad mode's build page has no outpost (no larder) and
                // has walls, doors and the mortar (controls review,
                // 2026-11-21: this row still named the RTS round's page).
                ("Q".into(), "Build page: wall, door, turret, mortar, pump, lure; Q again goes back".into()),
                ("E".into(), "Tools page: blast, det cord, mine, germ, sleep gas; E again goes back".into()),
            ]
            .into_iter()
            // In a run N does not skip the planet (`App::key`).
            .filter(|(k, _): &(String, String)| !(self.args.run.is_some() && k == "N"))
            .collect()
        } else { vec![
            ("Right click".into(), "Move there; on a crystal, harvest it".into()),
            ("Shift + order".into(), "Queue it after the soldiers' current orders".into()),
            ("Place a building".into(), "The selected soldiers walk there and raise it; idle soldiers nearby help".into()),
            ("A, click".into(), "Attack-move there; on the core, attack it".into()),
            ("Click your base".into(), "Select it: B buys, right click sets the rally point".into()),
            ("P".into(), "Pause".into()),
            ("Tab".into(), "Four times faster, or back".into()),
            ("N".into(), "Start the next map".into()),
            ("Q".into(), "Build page: turret, lure, pump, outpost; Q again goes back".into()),
            ("E".into(), "Tools page: blast, det cord, mine, germ, sleep gas; E again goes back".into()),
        ] };
        m.main_menu = self.base.is_some();
        // Save and resume (2026-11-24, Direction): the pause menu says what
        // a quit keeps. Since A (`resume.rs`) the planet is saved as it
        // stands; step C's line said it relanded fresh. Only where the run
        // is saved (the window's run.txt).
        m.pause_note = if self.planet_open() && self.run_file.is_some() {
            vec!["Quit any time: this planet and".into(), "your run are saved.".into()]
        } else if self.endless_open() && self.run_file.is_some() {
            // (12-01: the endless game is saved as it stands too.)
            vec!["Quit any time: this endless".into(), "game is saved as it stands.".into()]
        } else {
            Vec::new()
        };
        // The dev skip mid-planet (owner 2026-11-30), as the shop's row.
        m.pause_skip = if self.planet_open() {
            self.args.run.as_ref().filter(|r| r.dev && !r.range && !r.field && r.depth < slime_mould::mould::run::PLANETS).map(|r| r.depth)
        } else {
            None
        };
        // The run on the pause menu (second polish pass, 11-24): only
        // while the menu is open, as `run_view` clones the run a planet.
        m.pause_run = if self.hud.menu_open() && self.planet_open() {
            self.run.as_ref().filter(|r| !r.range).map(|r| {
                let mut v = menu::run_view(r);
                v.mid = true;
                v
            })
        } else {
            None
        };
        // The planet's landing card again on the pause menu (Direction
        // 11-24): the slime's line and the twist, under the goal.
        m.pause_planet = (self.hud.menu_open() && self.planet_open()).then(|| self.intro.as_ref().map(|(i, _)| i.clone())).flatten();
        // The frame readout (Options > Screen, Direction 11-24): the World
        // detail the view draws at, and whether Auto picked it.
        m.readout = readout_on().then(|| {
            let pct = self.view.as_ref().map_or(100, |v| v.percent());
            let auto = super::volume::detail_user() == "Auto";
            format!("World detail {pct}%{}", if auto { ", Auto" } else { "" })
        });
        m.loadout = Some(self.loadout(g, &sel));
        // A building selected takes the panel for its own state (option
        // b); a click on open ground, a tile's number or Space gives the
        // squads back.
        m.squads = if self.building_shown(g).is_some() && m.info.is_some() { None } else { self.squad_panel() };
        if m.squads.is_some() {
            m.squad_facts = self.squad_facts(g);
        }
        m
    }

    /// The commanded squad's settings for the squad panel's strip (controls
    /// review, 2026-11-21), most wanted first: its formation, what it
    /// shoots by itself, its queued orders, its loadout in a run, and the
    /// tools its soldiers carry. Fire and lookouts also name themselves on
    /// the card's buttons; the strip is where the rest had no place.
    fn squad_facts(&self, g: &Game<GpuWorld>) -> Vec<SquadFact> {
        let Some(q) = g.active else { return Vec::new() };
        let Some(sq) = g.squads.get(q) else { return Vec::new() };
        let members = g.members(q);
        // A squad wiped out stays `active` (the HUD read "0 squads" over a
        // strip of "fire: mixed, 0 tools" at a loss, 11-21): nothing to say.
        if members.is_empty() {
            return Vec::new();
        }
        let mut out = vec![SquadFact {
            icon: form_icon(sq.formation, sq.spread),
            text: upper_first(&super::squadmode::form_name(sq.formation, sq.spread)),
            about: format!("How the squad stands as it moves and holds: a blob or a ring, tight to wide ({} opens the formation page; [ and ] step the spread)", slime_mould::world::ui::key_name(super::squadmode::FORMATION).unwrap_or_default()),
        }];
        let stance = members.first().map(|&k| g.soldiers[k].stance).filter(|&st| members.iter().all(|&k| g.soldiers[k].stance == st));
        out.push(SquadFact {
            icon: Icon::Target,
            text: match stance { Some(st) => format!("Fire: {}", stance_name(st)), None => "Fire: mixed".into() },
            about: "What its soldiers shoot by themselves, the card's Fire button: hold fire, defend or free fire".into(),
        });
        let queued: Vec<&str> = sq.queue.iter().take(sq.queued as usize).map(|&o| order_word(o)).collect();
        out.push(SquadFact {
            icon: Icon::Move,
            text: if queued.is_empty() { "No orders queued".into() } else { format!("{} queued", queued.len()) },
            about: if queued.is_empty() { "Shift with an order queues it after the one it is on".into() } else { format!("Next: {}. Shift with an order adds one", queued.join(", then ")) },
        });
        if let Some(r) = self.args.run.as_ref() {
            out.push(SquadFact {
                icon: gun_icon(g.gun(q).kind),
                text: r.loadout_name(sq.loadout as usize),
                about: format!("It fires {} with {}'s cards. H edits the loadouts", g.gun(q).title(), r.loadout_name(sq.loadout as usize)),
            });
        }
        // The squad mode's device slot (Direction 12:18Z, Squad's tools
        // read in the fight): ready or its seconds, and the run's bodies,
        // in place of the tools carried, which the slot does not use.
        if self.sq.is_some() {
            if let Some(r) = self.args.run.as_ref() {
                let owned: Vec<&str> = slime_mould::mould::bodies::BodyKind::ALL.into_iter().filter(|&k| r.body_of(k).is_some()).map(|k| k.name()).collect();
                let (wait, _) = g.device_ready_in(q);
                out.push(if owned.is_empty() {
                    SquadFact { icon: Icon::Grenade, text: "No devices".into(), about: "The squad's device slot is empty: the shop's Tools tab sells a Grenade, a Mine, a Line and a Canister".into() }
                } else {
                    let auto = r.bodies.iter().filter(|b| b.auto).map(|b| b.kind.name()).collect::<Vec<_>>();
                    let about = format!("The device slot sets off one of {} at a time (E opens them), then recharges{}", owned.join(", "), if auto.is_empty() { String::new() } else { format!("; on autocast: {}", auto.join(", ")) });
                    if wait > 0.0 {
                        SquadFact { icon: Icon::Clock, text: format!("Device in {:.0}s", wait.ceil()), about }
                    } else {
                        SquadFact { icon: Icon::Check, text: "Device ready".into(), about }
                    }
                });
                return out;
            }
        }
        let tools: u32 = members.iter().map(|&k| g.kit.held(k)).sum();
        out.push(SquadFact {
            icon: Icon::Grenade,
            text: if tools == 1 { "1 tool".into() } else { format!("{tools} tools") },
            about: format!("Tools its soldiers carry, at most {} each: E opens the Tools page", g.kit.rules.carry_max),
        });
        out
    }

    /// The loadout panel (`ui::Loadout`): the squad's round, with the gun
    /// of the one selected soldier (or the first selected, or the first
    /// alive) lit at the cast its next shot fires.
    fn loadout(&self, g: &Game<GpuWorld>, sel: &[usize]) -> Loadout {
        let rd = &g.rounds;
        let scope: Vec<usize> = if sel.is_empty() { (0..g.soldiers.len()).filter(|&k| g.soldiers[k].alive).collect() } else { sel.to_vec() };
        let lead = scope.first().copied();
        // The squad owns the gun and its cards (owner 11-14 16:46Z): the
        // controlled squad's, else the lead soldier's.
        let q = g.active.or(lead.map(|k| g.soldiers[k].squad as usize)).unwrap_or(0);
        let gun = g.gun(q);
        let round = rd.cards_of(g, q);
        let next = lead.and_then(|k| rd.next(g, k));
        let cards = gun_cards(&round, &rd.rules, &g.rules, next, |c| match c {
            rounds::Card::Gas => g.world.has_gas(),
            rounds::Card::Germ => g.world.has_germ(),
            _ => true,
        });
        let name = match LOADOUTS.iter().find(|(_, c)| rounds::parse(c).unwrap_or_default() == round) {
            Some((n, _)) => n.to_string(),
            // Rolled bullets (Ctrl+H, a run's): their words are numbers.
            None if round.iter().any(|c| matches!(c, rounds::Card::Ammo(_))) => "rolled bullets".into(),
            None => rounds::name(&round),
        };
        let whose = match (sel.len(), lead) {
            (_, None) => "no soldiers".to_string(),
            (1, Some(k)) => format!("Soldier {}", k + 1),
            (0, Some(k)) => format!("Soldier {} (squad)", k + 1),
            (n, Some(k)) => format!("Soldier {} (of {n})", k + 1),
        };
        let own = g.squads.get(q).is_some_and(|s| s.deck.is_some());
        let whose = if own { format!("{whose}, squad {}'s own cards", q + 1) } else { whose };
        Loadout {
            name: if round.is_empty() { "Plain".into() } else { capital(&name) },
            whose,
            cards,
            slots: (gun.slots as usize).max(1),
            gun: Some((gun_icon(gun.kind), capital(&gun.title()), gun.line())),
            // The budget (owner's card, 11-14 15:34Z) under the cards.
            note: if self.args.range.is_some() {
                Some(if round.is_empty() { "No cards: H, the armory".into() } else { format!("Cost {} of {}  ·  H, the armory", rounds::cost(&round), gun.budget) })
            } else if let Some(r) = self.args.run.as_ref() {
                // A run's loadouts: H opens their panel (2026-11-19; before,
                // H only refused in a run, so the strip had no button).
                let l = r.loadout_name(g.squads.get(q).map_or(0, |s| s.loadout as usize));
                Some(if round.is_empty() { format!("{l}, no cards  ·  H, loadouts") } else { format!("{l}  ·  cost {} of {}  ·  H, loadouts", rounds::cost(&round), gun.budget) })
            } else if round.is_empty() {
                Some("No cards: H or the button for a loadout".into())
            } else {
                Some(format!("Cost {} of {}", rounds::cost(&round), gun.budget))
            },
            cycle: Some((NEXT_ROUND, KeyCode::KeyH)),
            // Every squad's gun, so the strip keeps its width as the
            // commanded squad changes (the steady-HUD pass, 11-20).
            widest: (0..g.squads.len()).map(|q| g.gun(q).slots as usize).max().unwrap_or(0),
            // Aimed fire's heat on the commanded squad's gun (owner 12-04).
            heat: g.active.filter(|_| g.rules.lead.focus_secs > 0.0).map(|q| {
                let sq = &g.squads[q];
                let steps = g.rules.lead.focus_pierce.max(0.0).round() as usize;
                GunHeat {
                    heat: sq.heat,
                    aiming: sq.fire.is_some(),
                    jam: sq.jam,
                    jam_secs: g.rules.lead.focus_jam,
                    pierce: g.focus_pierce(q),
                    steps: (1..=steps).map(|k| k as f32 / (steps + 1) as f32).collect(),
                }
            }),
            // The shield's charge and recharge under it, once owned (owner
            // 12-04 20:39Z).
            shield: g.active.filter(|_| g.rules.shield.level > 0).and_then(|q| g.squads.get(q)).map(|sq| {
                let sh = &sq.shield;
                let r = &g.rules.shield;
                if r.battery() {
                    // The battery (12-11): the bar is its charge, on or off;
                    // off and short of `least` (or run dry and not full
                    // again, 12-15), it is dim.
                    let c = sh.charge.clamp(0.0, 1.0);
                    let refill = r.refill_secs();
                    ShieldGauge { up: sh.is_up(), charge: c, wait: (1.0 - c) * refill, wait_full: refill, ready: c >= r.need(sh) }
                } else {
                    ShieldGauge {
                        up: sh.is_up(),
                        charge: if sh.full > 0.0 { sh.pool / sh.full } else { 0.0 },
                        wait: sh.cool,
                        wait_full: r.cool_secs() * if sh.broke { 1.0 + r.broke } else { 1.0 },
                        ready: sh.cool <= 0.0,
                    }
                }
            }),
        }
    }
}

/// A gun kind's icon (`mould::guns`): the HUD's loadout strip, and the
/// run's shop (the roguelike thread draws guns with it).
pub(super) fn gun_icon(k: GunKind) -> Icon {
    match k {
        GunKind::Rifle => Icon::Rifle,
        GunKind::Carbine => Icon::Carbine,
        GunKind::Long => Icon::LongGun,
        GunKind::Scatter => Icon::Scattergun,
    }
}

/// A payload's colour in the panel: its bullets' glow (`card_look`), so a
/// card and its shot in the world match.
pub(super) fn payload_colour(c: rounds::Card) -> [u8; 4] {
    // A rolled bullet in its payload's colour.
    let c = c.ammo().map_or(c, |a| a.shell.card());
    let g = card_look(Some(c)).glow;
    [g[0], g[1], g[2], 255]
}

/// A card's glyph, frame and words for the loadout panel and the shop,
/// with the round's own numbers: a short sentence, the kind said beside
/// it (`CardKind::label`). The owner, 11-15 02:57Z: "The text for all the
/// gun cards is too much. They should be simplified and clarified". Until
/// then each card had one to three sentences, a rolled bullet its numbers
/// twice with a standard bullet's beside them, and the shop added how to
/// click and drag to every card.
impl App {
    /// A toolkit tool's aim (`Model::throw`; owner 2026-11-16: a better
    /// visual "for aiming and range" when throwing an explosive): its
    /// thrower (`Kit::thrower`, the soldier whose held tool `use_tool`
    /// spends), reach, colour and rings, whether it can go (so a click out
    /// of reach is refused with the reason, as a building's red ghost is,
    /// where it was taken and then alerted "Too far"), and the note by the
    /// cursor. None for anything but the thrown tools, or with no soldier
    /// able to throw at all.
    pub(super) fn throw_ghost(&self, g: &Game<GpuWorld>, id: u32, at: (f32, f32), from: Option<(f32, f32)>) -> Option<(Throw, bool, String)> {
        let kr = g.kit.rules;
        let sc = g.world.scale();
        // The tools' colours: fire for the blasts, amber for a mine that
        // waits, sickly green for the germ, the gas's lavender.
        let (tint, rings, price) = match id {
            T_BLAST => ([255, 168, 72, 255], vec![(kr.crater_r * sc, 150), (2.0 * kr.blast_r * sc, 70)], kr.blast_price),
            T_CORD => ([255, 168, 72, 255], Vec::new(), from.map_or(0.0, |f| kr.cord_price * (f.0 - at.0).hypot(f.1 - at.1))),
            T_MINE => ([240, 204, 96, 255], vec![(kr.blast_r * sc, 150)], kr.mine_price),
            T_GERM => ([176, 226, 96, 255], Vec::new(), kr.germ_price),
            T_GAS => ([176, 156, 255, 255], Vec::new(), kr.gas_price),
            // Provoke an alarm red, Still a cool blue apart from the gas's
            // lavender.
            T_PROVOKE => ([255, 120, 96, 255], Vec::new(), kr.provoke_price),
            T_STILL => ([120, 200, 230, 255], Vec::new(), kr.still_price),
            _ => return None,
        };
        let land = match (id, from) {
            (T_CORD, Some(f)) => ((f.0 + at.0) / 2.0, (f.1 + at.1) / 2.0),
            _ => at,
        };
        // The squad mode's device slot (`Cmd::Device`, 2026-11-21): the
        // thrower is the nearest soldier of the squad whose slot goes (the
        // one you command first, then those commanded with it), free, and
        // the slot may be recharging.
        let squad = g.active.filter(|_| g.rules.squads);
        let (k, near) = match squad {
            Some(q) => {
                let mut order = g.linked(q);
                order.sort_by_key(|&r| r != q);
                let ready = |r: &usize| g.device_wait(*r) <= 0.0;
                let r = order.iter().copied().filter(ready).find(|&r| g.kit.squad_thrower(g, r, land).is_some_and(|x| x.1)).or_else(|| order.iter().copied().find(ready)).unwrap_or(q);
                g.kit.squad_thrower(g, r, land)?
            }
            None => g.kit.thrower(g, land)?,
        };
        let wait = squad.map_or(0.0, |q| g.device_ready_in(q).0);
        let price = if squad.is_some() { 0.0 } else { price };
        let food = |p: f32| if squad.is_some() { String::new() } else { format!("{p:.0} food, ") };
        let s = g.soldiers[k];
        let reach = kr.reach * sc;
        let d = (s.x - land.0).hypot(s.y - land.1);
        let (ok, note) = if !near {
            (false, format!("{:.0} cells out of reach", ((d - reach) / sc).max(1.0)))
        } else if wait > 0.0 {
            (false, format!("device ready in {:.0} s", wait.ceil()))
        } else if let (T_CORD, Some(f)) = (id, from) {
            let len = (f.0 - at.0).hypot(f.1 - at.1);
            if len > kr.cord_max * sc {
                (false, format!("a cord is at most {:.0} cells", kr.cord_max))
            } else if g.bank < price {
                (false, format!("{price:.0} food, {:.0} short", price - g.bank))
            } else {
                (true, format!("{}release to lay", food(price)))
            }
        } else if id == T_CORD {
            (true, if squad.is_some() { "drag to lay".to_string() } else { format!("{:.0} food a cell, drag to lay", kr.cord_price) })
        } else if !g.world.open(land.0, land.1) {
            (false, "not on open ground".to_string())
        } else if g.bank < price {
            (false, format!("{price:.0} food, {:.0} short", price - g.bank))
        } else {
            (true, format!("{}click to throw", food(price)))
        };
        let at = (land != at).then_some(land);
        Some((Throw { from: (s.x, s.y), from_r: 1.3 * soldier_r(g, self.camera.zoom), reach, tint, at, rings }, ok, note))
    }
}

pub(super) fn card_face(c: rounds::Card, r: &RoundRules, w: &Rules) -> (Icon, CardKind, String) {
    let split_n = w.split_n;
    use rounds::Card as C;
    let k = &r.kit;
    match c {
        C::Plain => (Icon::Bullet, CardKind::Payload, "Just its hit.".into()),
        // A rolled bullet (owner 16:46Z): its numbers, then what its
        // payload does; its set's glyph when it is plain.
        C::Ammo(a) => {
            let (icon, words) = match a.shell {
                rounds::Shell::Plain => (ammo_icon(a.set), String::new()),
                s => {
                    let (i, _, w) = card_face(s.card(), r, w);
                    (i, format!(" {w}"))
                }
            };
            // Its set's shape (`bullets::Shape`, 2026-11-16) after the numbers.
            let shape = match a.set {
                rounds::Set::Standard => String::new(),
                _ => format!(" {}", rounds::Card::Ammo(a).about()),
            };
            (icon, CardKind::Payload, format!("{}.{shape}{words}", ammo_numbers(&a)))
        }
        C::Blast => (Icon::Blast, CardKind::Payload, format!("Kills slime within {:.0} cells; its crater holds {:.0} s.", k.blast_r, k.crater_secs)),
        C::Gas => (Icon::Gas, CardKind::Payload, format!("Puts slime within {:.0} cells to sleep.", k.gas_r)),
        C::Germ => (Icon::Germ, CardKind::Payload, format!("Infects slime within {:.0} cells; the sickness spreads.", k.germ_r)),
        // Blast and bomb apart (2026-11-16): the bomb throws, the blast holds.
        C::Bomb => (Icon::Bomb, CardKind::Payload, format!("Throws slime {:.0} cells out; kills little.", r.bomb_r * r.bomb_ring)),
        C::Wide => (Icon::Wide, CardKind::Modifier, format!("Its hit is {:.1}x wider.", r.wide)),
        C::Scatter => (Icon::Scatter, CardKind::Modifier, format!("Its hit becomes {} smaller ones.", r.scatter_n)),
        C::Quiet => (Icon::Quiet, CardKind::Modifier, "It doesn't alarm the slime.".into()),
        C::Delay => (Icon::Delay, CardKind::Trigger, format!("It goes off {:.0} s after landing.", r.delay_secs)),
        C::Thick => (Icon::Thick, CardKind::Trigger, format!("It waits until slime crowds round it (up to {:.0} s).", r.thick_secs)),
        C::Pierce => (Icon::Pierce, CardKind::Flight, "Bullets go through one slime hit.".into()),
        C::Split => (Icon::Split, CardKind::Flight, format!("Splits in {split_n} on landing; pieces carry gas, germ or Mind.")),
        // Trails (2026-11-14): each reuses the glyph of the field it lays.
        C::Scorch => (Icon::Burn, CardKind::Flight, format!("Bullets burn a line the slime avoids for {:.0} s.", r.trail_crater_secs)),
        C::Bait => (Icon::Bait, CardKind::Flight, "Bullets leave a scent line the slime follows.".into()),
        C::Mist => (Icon::Gas, CardKind::Flight, "Bullets leave a thin sleeping gas.".into()),
        // Range (owner, 11-14 08:39Z): reuses free fire's target glyph.
        C::Range => (Icon::Target, CardKind::Flight, format!("Shoots {:.0}% farther ({:.0} cells).", 100.0 * w.range_card, w.range * w.range_card)),
        // The owner's notes (11-14 15:06Z): rate of fire, reduce cost, disrupt scent.
        C::Rate => (Icon::Fast, CardKind::Flight, format!("Fires {:.0}x as often.", 1.0 + w.rate_card)),
        C::Thrift => (Icon::Upgrade, CardKind::Modifier, format!("The next card costs {} less budget.", rounds::THRIFT)),
        C::Smother => (Icon::Close, CardKind::Flight, "Bullets wipe the slime's scent and calm what they hit.".into()),
        // The element family's second card (2026-11-17).
        C::Tinder => (Icon::Tinder, CardKind::Flight, "Bullets lay a line of dry brush that fire runs along.".into()),
        // The carriers (2026-11-16, step B of the gun-system review).
        C::Trigger => (Icon::Carry, CardKind::Trigger, "It carries the one after it, let out where it hits.".into()),
        C::Expire => (Icon::CarryStop, CardKind::Trigger, "It carries the one after it, let out where it stops.".into()),
        C::Multicast => (Icon::Multicast, CardKind::Trigger, "It fires the one after it too, in the same shot.".into()),
        C::Seek => (Icon::Seek, CardKind::Flight, "Bullets fly on past their aim and strike slime beside them.".into()),
        // The shove cards (owner 2026-11-16 05:11Z: "corral and push the
        // slime onto areas. Into a kill zone").
        // One card since 2026-11-17 (Heave and Corral merged).
        C::Heave => (Icon::Heave, CardKind::Modifier, format!("Shoves slime to your nearest kill zone or back, {:.1}x a card.", r.heave)),
        C::Pull => (Icon::Pull, CardKind::Modifier, "Its hit drags slime toward the gun.".into()),
        // The Mind bullets (2026-11-16, step D): a status, no kill.
        C::Blind => (Icon::Blind, CardKind::Payload, format!("Slime within {:.0} cells is blind for {:.0} s: it walks straight on.", r.mind_r, r.mind_secs)),
        C::Sour => (Icon::Sour, CardKind::Payload, format!("Slime within {:.0} cells turns from its own trail for {:.0} s.", r.mind_r, r.mind_secs)),
        C::Spin => (Icon::Spin, CardKind::Payload, format!("Slime within {:.0} cells turns in tight rings for {:.0} s.", r.mind_r, r.mind_secs)),
        // Provoke and Still (2026-11-17): the devices' statuses as cards,
        // for the devices' seconds.
        C::Provoke => (Icon::Provoke, CardKind::Payload, format!("Slime within {:.0} cells feels cut off for {:.0} s and charges.", r.mind_r, r.kit.provoke_secs)),
        C::Still => (Icon::Still, CardKind::Payload, format!("Slime within {:.0} cells is calm for {:.0} s: no charge, no eating.", r.mind_r, r.kit.still_secs)),
        // The readers (2026-11-16, step D): a kill of one state only.
        C::Shatter => (Icon::Shatter, CardKind::Payload, format!("Kills the slime gas put to sleep within {:.0} cells.", r.read_r)),
        C::Detonate => (Icon::Detonate, CardKind::Payload, format!("Kills the sick slime within {:.0} cells; let it spread first.", r.detonate_r)),
        // The route family (2026-11-17, step D): moves the slime, kills none.
        C::Flare => (Icon::Flare, CardKind::Payload, format!("Burns {:.0} s, alarms slime in {:.0} cells, lights gas, kills none.", r.flare_secs, r.flare_r)),
        // The dart (2026-11-24): the Lure's second form, a lure mark.
        C::Dart => (Icon::Lure, CardKind::Payload, format!("Draws calm slime to where it hits for {:.0} s.", r.dart_secs)),
        // The element family (2026-11-17, step D): the fire kills, not the hit.
        C::Torch => (Icon::Torch, CardKind::Payload, format!("Sets plants within {:.0} cells on fire; the fire kills slime.", r.torch_r)),
    }
}

/// What a card is for, as the shop's tag says it (Scott's pick B, 12-16
/// 21:42Z): Damage (it kills, or makes the gun kill more), Fire (it
/// starts or feeds a fire), Control (it moves, calms or blinds the slime
/// and kills little), Combo (it works through another card: a carrier, a
/// timer, Thrift, or a reader of a state another card sets). A rolled
/// bullet with a payload says its payload's role alone: its Hit damage
/// bar already says it hits, and "Fire · Damage" beside "vs the
/// Sprawler" took a second line on a 1080 screen and cut its sentence.
/// A tag, not a ranking: it says what to build round a card.
pub(super) fn card_role(c: rounds::Card) -> String {
    use rounds::Card as C;
    let role = |c: C| match c {
        C::Plain | C::Ammo(_) | C::Blast | C::Germ | C::Wide | C::Scatter | C::Pierce | C::Split | C::Range | C::Rate | C::Seek => "Damage",
        C::Torch | C::Tinder => "Fire",
        C::Gas | C::Mist | C::Bomb | C::Blind | C::Sour | C::Spin | C::Still | C::Provoke | C::Bait | C::Dart | C::Smother | C::Flare | C::Heave | C::Pull | C::Scorch | C::Quiet => "Control",
        C::Trigger | C::Expire | C::Multicast | C::Delay | C::Thick | C::Thrift | C::Shatter | C::Detonate => "Combo",
    };
    match c {
        C::Ammo(a) => role(a.shell.card()).to_string(),
        _ => role(c).to_string(),
    }
}

/// A rolled bullet's numbers in a line: "Damage 6.3, speed 1.9x, range
/// 1.7x, spread 0.6x".
pub(super) fn ammo_numbers(a: &rounds::Ammo) -> String {
    format!("Damage {:.1}, speed {:.1}x, range {:.1}x, spread {:.1}x", a.damage(), a.speed(), a.range(), a.spread())
}

/// A card's words with its kind before them ("Next bullet: its hit is
/// 1.6x wider."), as the shop's detail box says them; Thrift works on a
/// card, not a bullet, so says only its own.
pub(super) fn card_words(c: rounds::Card, kind: CardKind, words: &str) -> String {
    if c == rounds::Card::Thrift {
        return words.to_string();
    }
    let mut w = words.chars();
    let first = w.next().map(|f| f.to_lowercase().collect::<String>()).unwrap_or_default();
    format!("{}: {first}{}", kind.label(), w.as_str())
}

/// A bullet set's glyph (`mould::bullets::Set`): the shop's and the
/// loadout strip's.
pub(super) fn ammo_icon(s: rounds::Set) -> Icon {
    match s {
        rounds::Set::Standard => Icon::Bullet,
        rounds::Set::Slug => Icon::Slug,
        rounds::Set::Needle => Icon::Needle,
        rounds::Set::Buckshot => Icon::Buckshot,
    }
}

/// The loadout panel's cards: each card in order, the run of cards that
/// makes the cast `next` lit (a cast is the modifiers and trigger before a
/// payload, and the payload), cards after the last payload idle. Flight
/// cards ride every bullet, so they are never idle.
pub(super) fn gun_cards(round: &[rounds::Card], r: &RoundRules, w: &Rules, next: Option<usize>, castable: impl Fn(rounds::Card) -> bool) -> Vec<GunCard> {
    let payloads = round.iter().filter(|c| c.kind() == rounds::Kind::Payload).count();
    let mut cast = 0;
    let mut out = Vec::new();
    // Each card's cast: the payload it goes with.
    let mut runs = Vec::new();
    for &c in round {
        runs.push(cast);
        if c.kind() == rounds::Kind::Payload {
            cast += 1;
        }
    }
    let payload_of = |j: usize| round.iter().filter(|c| c.kind() == rounds::Kind::Payload).nth(j).copied();
    // The next cast, the casts it carries (`Card::Trigger`) and those fired
    // beside it (`Card::Multicast`, 2026-11-16) light together: they go
    // out in one shot.
    let links = rounds::casts(round);
    let mut lit: Vec<usize> = next.into_iter().collect();
    let mut k = 0;
    while k < lit.len() {
        for j in links.get(lit[k]).into_iter().flat_map(|c| c.child.into_iter().chain(c.with)).map(usize::from) {
            if !lit.contains(&j) {
                lit.push(j);
            }
        }
        k += 1;
    }
    for (i, &c) in round.iter().enumerate() {
        let (icon, kind, mut about) = card_face(c, r, w);
        about = format!("{about} Budget {}.", c.cost());
        let flight = kind == CardKind::Flight;
        let idle = !flight && runs[i] >= payloads;
        let goes_with = if flight { None } else { payload_of(runs[i]) };
        let colour = match (kind, goes_with) {
            (CardKind::Flight, _) => [96, 214, 214, 255],
            (_, Some(p)) => payload_colour(p),
            (_, None) => [146, 156, 168, 255],
        };
        if kind == CardKind::Payload && !castable(c.ammo().map_or(c, |a| a.shell.card())) {
            about.push_str(" Not on this world yet.");
        }
        // A rolled payload bullet's set in the corner (its glyph is its
        // payload's); a plain one's glyph is already its set.
        let badge = match c {
            rounds::Card::Ammo(a) if a.shell != rounds::Shell::Plain => Some(ammo_icon(a.set)),
            _ => None,
        };
        out.push(GunCard {
            icon: Some(icon),
            badge,
            name: c.title(),
            kind,
            colour,
            about,
            next: !flight && !idle && lit.contains(&runs[i]),
            idle,
        });
    }
    out
}

/// A burning flare's light (`Card::Flare`): its strength at the flare (a
/// siren's call is 1.2, a burst's first frame 1 and up; at 1 a flare on
/// the dark ground did not read at zoom 6), and the seconds over which it
/// gutters out at the end of its burn.
const FLARE_LIGHT: f32 = 2.5;
const FLARE_GUTTER: f32 = 0.5;

/// How long a burst lights the world, game seconds.
const BURST_LIGHT: f32 = 0.12;
/// How far a light with no damage of its own reaches, in cells: a
/// soldier's or turret's muzzle, a lodged cast's ember. Every light that
/// does damage reaches only as far as its damage: a bullet and a hit their
/// strike (`Bullet::r`, `Shot::r`), a burst its radius (owner 20:22Z).
/// Until 11-14 a bullet's lit 7 cells, a hit's 4, a muzzle's 5, a turret's
/// 6 and a burst 3 radii, which over the slime read as a wave from every
/// hit once every shot carried a card (owner 20:09Z: "it is too much");
/// #296 cut them to 2.5 cells and 1.5 radii.
const MUZZLE_LIGHT: f32 = 1.0;
/// The mouth of a soldier's barrel in its sprite's frame, body radii, for
/// each Armour look (`armour_skin`): olive, slate, dark camo. Measured by
/// src/world/sprites/cut.py, which puts every gun's tip at x 1.45; across,
/// on the right hand's side. Until 11-19 it was one point, (1.45, 0.305),
/// sprite A's rifle (soldier.svg: y 0.22 to 0.39), which no living soldier
/// wears now.
const MUZZLE: [(f32, f32); 3] = [(1.45, 0.11), (1.45, 0.12), (1.45, 0.23)];
/// A muzzle flash's white-hot core.
const MUZZLE_CORE: [u8; 4] = [255, 250, 232, 255];

/// A muzzle flash's flame: the cast's glow burnt warmer (less green and
/// blue), so the jets read as fire round the white core rather than as
/// one white blot.
fn flame(look: &CardLook) -> [u8; 4] {
    [look.glow[0], (look.glow[1] as f32 * 0.75) as u8, (look.glow[2] as f32 * 0.5) as u8, 255]
}
/// Divides each light's strength by the square root of how many of
/// `lights` lie within its reach, itself counted (`O(n²)`: a few hundred
/// bullets at most).
fn dim_crowded(lights: &mut [Light]) {
    let at: Vec<((f32, f32), f32)> = lights.iter().map(|l| (l.at, l.reach)).collect();
    for (i, l) in lights.iter_mut().enumerate() {
        let r2 = at[i].1 * at[i].1;
        let n = at.iter().filter(|(p, _)| (p.0 - at[i].0 .0).powi(2) + (p.1 - at[i].0 .1).powi(2) <= r2).count().max(1);
        l.strength /= (n as f32).sqrt();
    }
}

/// A bullet's streak is dimmed by up to `IN_SQUAD_DIM` while two or more
/// of its own side's soldiers (besides its shooter) stand within
/// `IN_SQUAD` body radii of its head (exit test 2 pass, 11-21).
const IN_SQUAD: f32 = 2.5;
const IN_SQUAD_DIM: f32 = 0.65;
/// Seconds of a bullet's flight its tracer shows.
const TRACE_SECS: f32 = 0.08;
/// A mortar shell's arc: its peak lifts it this share of its flight's
/// length toward the top of the screen (the view is from above, so the
/// lift and the shadow under it are what read as height).
const MORTAR_ARC: f32 = 0.25;

/// The soldiers' look by the run's Armour upgrade (`run::ITEMS` "hp", 0 to
/// 4 levels; owner, 2026-11-19 14:41Z: "our base soldier should be olive
/// that upgraded to slate that upgrades to heavy", and 15:11Z: "Replace
/// heavy with dark camo"): olive with none, slate at 1 and 2, dark camo at
/// 3 and 4, so the squad shows what you bought (`Marks::dress_since`).
pub(super) fn armour_skin(level: u8) -> u32 {
    match level {
        0 => 0,
        1 | 2 => 1,
        _ => 2,
    }
}

/// A soldier's drawn radius, world cells: its touch 1.15 times over, and
/// at least 10 pixels, so it reads at any zoom (see `marks`).
/// How much of the sleep gas's lavender a soldier takes (`Marks::doze_since`,
/// 2026-11-19), from the cloud's level at its feet (`Soldier::doze`) over
/// the level that puts it out (`Rules::doze`, `at`): a faint quarter as the
/// cloud reaches toward that level, then from 0.4 while it is out up to all
/// of it at `DOZE_DEEP` times the level, so a gassed squad shows how deep it
/// sleeps and clears as the cloud thins (a cast's cloud starts near 20
/// times the level and thins to it in about 15 s).
fn doze_tint(doze: f32, at: f32) -> f32 {
    if at <= 0.0 || doze <= 0.0 {
        return 0.0;
    }
    let l = doze / at;
    if l < 1.0 { 0.25 * l } else { 0.4 + 0.6 * ((l - 1.0) / (DOZE_DEEP - 1.0)).min(1.0) }
}

/// The cloud's level, in times the level that puts a soldier out, at which
/// it takes all of the gas's lavender (`doze_tint`).
const DOZE_DEEP: f32 = 8.0;

pub(super) fn soldier_r<W: World>(g: &Game<W>, zoom: f32) -> f32 {
    (g.rules.touch * g.world.scale() * 1.15).max(10.0 / zoom)
}

/// Where a living soldier is drawn, `r` world cells across the radius: its
/// place, jerked back from a bite (a fifth of `r` at once, easing home over
/// `FLINCH`) and kicked back along its aim by its last shot (gun look,
/// 2026-11-15: a fifth of `r` at once, easing home over `KICK`).
/// The landing (Look D, 2026-11-20: a planet began with the squad simply
/// there; the brief's "a landing that happens in the picture"): soldier
/// `k` drops over `LAND_SECS`, one after another `LAND_STAGGER` apart, from
/// `LAND_LIFT` body radii up the screen and half again its size, easing in
/// as it falls, over its shadow on the ground, which firms as it comes
/// down. Only the drawing: the soldier stands where it is from the first
/// tick. Tried and dropped: a ring of dust spreading from each soldier's
/// feet, which read as a drawn pulse (art direction rule 1), a UI ring,
/// not dust.
const LAND_SECS: f32 = 0.55;
const LAND_STAGGER: f32 = 0.04;
const LAND_LIFT: f32 = 7.0;

/// The top (least y) of the soldiers at `at` linked to soldier `first`
/// through neighbours at most `link` apart, of those within `column` of
/// its x: where a squad's number plate goes (`App::marks`). Neighbours
/// are found on a grid of cells a hair over `link` wide, so rounding
/// never puts two linked soldiers two cells apart: trying every member
/// for every member reached was 320,000 distances a frame for a squad of
/// 800 (2026-12-02). The group and its top are the same whatever order
/// it is reached in. Off the map's numbers, every member is tried.
fn group_top(at: &[(f32, f32)], first: usize, link: f32, column: f32) -> f32 {
    let x = at[first].0;
    let size = 1.01 * link;
    let cell = |p: (f32, f32)| ((p.0 / size).floor() as i64, (p.1 / size).floor() as i64);
    let finite = size > 0.0 && at.iter().all(|p| p.0.is_finite() && p.1.is_finite());
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
    if finite {
        for (j, &p) in at.iter().enumerate() {
            grid.entry(cell(p)).or_default().push(j);
        }
    }
    let every: Vec<usize> = if finite { Vec::new() } else { (0..at.len()).collect() };
    let mut seen = vec![false; at.len()];
    let mut todo = vec![first];
    seen[first] = true;
    let mut top = at[first].1;
    while let Some(i) = todo.pop() {
        if (at[i].0 - x).abs() <= column {
            top = top.min(at[i].1);
        }
        let (cx, cy) = cell(at[i]);
        let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (cx + dx, cy + dy))).filter_map(|c| grid.get(&c)).flatten().chain(every.iter());
        let mut found = Vec::new();
        for &j in near {
            if !seen[j] && (at[j].0 - at[i].0).hypot(at[j].1 - at[i].1) <= link {
                seen[j] = true;
                found.push(j);
            }
        }
        todo.extend(found);
    }
    top
}

/// How far apart two soldiers of a squad may stand and still count as one
/// group for its number (`App::marks`' squad labels), in dish cells.
const LABEL_LINK: f32 = 4.0;
/// Half the width of the column over that soldier whose soldiers the
/// number clears, in dish cells.
const LABEL_COLUMN: f32 = 1.5;
/// The plate under a squad's number (`Marks::plate`): near-black, a
/// little of the world through it.
const LABEL_PLATE: [u8; 4] = [14, 18, 24, 190];

/// Soldier `k`'s landing `since` game seconds after the landing, `r` its
/// body radius: how far up it is drawn (world cells), its size's factor,
/// and how far down it has come (0-1).
pub(super) fn landing(k: usize, since: f32, r: f32) -> (f32, f32, f32) {
    let u = ((since - LAND_STAGGER * k as f32) / LAND_SECS).clamp(0.0, 1.0);
    let e = (1.0 - u) * (1.0 - u);
    (LAND_LIFT * r * e, 1.0 + 0.5 * e, u)
}

pub(super) fn drawn_at(s: &slime_mould::mould::larder_world::Soldier, l: &Look, r: f32) -> (f32, f32) {
    let jerk = (l.flinch / FLINCH).powi(2) * 0.2 * r;
    let kick = (l.kick / KICK).powi(2) * 0.2 * r;
    // Its own squad's blast throws it a third of its size away from the
    // blast's middle, easing back (Look A, 11-24: a blow you can see land,
    // no bigger than the soldier).
    let knock = (l.knock / KNOCK).powi(2) * 0.35 * r;
    (s.x - l.bite.cos() * jerk - l.facing.cos() * kick + l.knock_dir.cos() * knock, s.y - l.bite.sin() * jerk - l.facing.sin() * kick + l.knock_dir.sin() * knock)
}

/// A hurt's colour on the health bar (`Hurt`): the slime's bite its
/// crimson (`Light::bite`), fire an ember orange, the squad's own blast a
/// white-hot gold, a falling star (and anything else) a cold violet. None
/// is the bar's green, amber or red.
pub(super) fn hurt_colour(h: Hurt) -> [u8; 4] {
    match h {
        Hurt::Bite => [215, 30, 70, 255],
        Hurt::Fire => [255, 120, 25, 255],
        Hurt::Blast => [255, 244, 205, 255],
        Hurt::Star | Hurt::Other => [175, 150, 255, 255],
    }
}

/// The mouth of the barrel of a soldier drawn at `at`, facing `facing`,
/// `r` world cells across the radius, `mouth` in its frame (`MUZZLE`).
pub(super) fn muzzle(at: (f32, f32), facing: f32, r: f32, mouth: (f32, f32)) -> (f32, f32) {
    let (c, s) = (facing.cos(), facing.sin());
    (at.0 + r * (mouth.0 * c - mouth.1 * s), at.1 + r * (mouth.0 * s + mouth.1 * c))
}

/// A held volley's plain bullet at heat `h` (`LeadRules`): a plain shot's
/// gold cold, through orange, to a white-hot core in a red glow at full.
pub(super) fn hot_look(h: f32) -> CardLook {
    let h = h.clamp(0.0, 1.0);
    let mix = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| -> [f32; 3] {
        let (u, x, y) = if h < 0.5 { (h * 2.0, a, b) } else { (h * 2.0 - 1.0, b, c) };
        [x[0] + (y[0] - x[0]) * u, x[1] + (y[1] - x[1]) * u, x[2] + (y[2] - x[2]) * u]
    };
    let glow = mix([255.0, 214.0, 120.0], [255.0, 140.0, 50.0], [255.0, 64.0, 36.0]);
    let core = mix([255.0, 250.0, 230.0], [255.0, 236.0, 190.0], [255.0, 255.0, 255.0]);
    let light = mix([255.0, 220.0, 160.0], [255.0, 160.0, 80.0], [255.0, 110.0, 70.0]);
    CardLook { glow: glow.map(|v| v as u8), core: [core[0] as u8, core[1] as u8, core[2] as u8, 255], light }
}

/// A payload's colours: the streak's glow and hot core, and its light.
pub(super) struct CardLook {
    pub glow: [u8; 3],
    pub core: [u8; 4],
    pub light: [f32; 3],
}

/// Each payload in its own colour, as each Noita spell is (blast hot
/// orange, gas violet, germ acid green, bomb ice blue; none, a plain shot,
/// pale gold).
pub(super) fn card_look(payload: Option<rounds::Card>) -> CardLook {
    let (glow, core, light): ([u8; 3], [u8; 3], [f32; 3]) = match payload {
        Some(rounds::Card::Blast) => ([255, 120, 40], [255, 236, 190], [255.0, 160.0, 80.0]),
        Some(rounds::Card::Gas) => ([165, 110, 255], [236, 222, 255], [180.0, 140.0, 255.0]),
        Some(rounds::Card::Germ) => ([110, 255, 70], [226, 255, 196], [140.0, 255.0, 110.0]),
        // A bomb throws and a blast burns (2026-11-16, the gun-system
        // review's step A): ice blue, so the two read apart. It burned
        // redder than the blast's orange (#225), and the two were hard to
        // tell apart at a front.
        Some(rounds::Card::Bomb) => ([90, 200, 255], [222, 246, 255], [130.0, 210.0, 255.0]),
        // The Mind bullets (2026-11-16): one rose-magenta family, so a
        // status shot reads apart from a kill.
        Some(rounds::Card::Blind | rounds::Card::Sour | rounds::Card::Spin | rounds::Card::Provoke | rounds::Card::Still) => ([255, 90, 190], [255, 220, 242], [255.0, 130.0, 210.0]),
        // The readers (2026-11-16): a paler flash of what each reads, the
        // gas's violet and the germ's green gone toward white.
        Some(rounds::Card::Shatter) => ([205, 170, 255], [248, 244, 255], [215.0, 190.0, 255.0]),
        Some(rounds::Card::Detonate) => ([215, 255, 60], [250, 255, 220], [225.0, 255.0, 110.0]),
        // The flare (2026-11-17): a signal flare's hot red, apart from
        // the blast's orange.
        Some(rounds::Card::Flare) => ([255, 60, 70], [255, 226, 220], [255.0, 90.0, 90.0]),
        // The dart (2026-11-24): the Lure building's amber.
        Some(rounds::Card::Dart) => ([255, 196, 90], [255, 240, 214], [255.0, 205.0, 120.0]),
        // The torch (2026-11-17): a flame's yellow, more saturated than a
        // plain shot's pale gold and apart from the blast's orange.
        Some(rounds::Card::Torch) => ([255, 225, 0], [255, 252, 210], [255.0, 235.0, 70.0]),
        _ => ([255, 200, 110], [255, 248, 222], [255.0, 214.0, 150.0]),
    };
    CardLook { glow, core: [core[0], core[1], core[2], 255], light }
}

/// The run's unlock (`mould::run::ITEMS`) a command needs, if any: the
/// buildings and the tools the shop sells.
/// The outer radius of pump rig round crystal `c` (`Marks::pump_rig`),
/// world cells: the crystal's hexagon is 1/1.3 of it, so the frame sits
/// just outside the crystal and its pylons a little further.
pub(super) fn pump_rig_r<W: World>(g: &Game<W>, c: usize) -> f32 {
    g.world.crystal_r(c) * 1.3
}

/// Buildings a run never offers (owner, 2026-11-15 21:41Z, D10): the
/// outpost is out, and the siren stays out until it visibly draws the
/// slime. The shop doesn't sell them (`run::ITEMS`). The lure and the
/// lures' switch were hidden with them until 2026-11-18 (owner's card,
/// 03:03Z: "Lure now, in the three planets"); it needs no unlock
/// (`run_lock`).
/// A formation's icon on the card at spread step `step`: its soldiers as
/// dots.
fn form_icon(f: slime_mould::mould::larder_world::Formation, step: u8) -> Icon {
    use slime_mould::mould::larder_world::Formation;
    let shape = match f {
        Formation::Blob => 0,
        Formation::Ring => 1,
        Formation::Line => 2,
        Formation::Column => 3,
        Formation::Arc => 4,
    };
    Icon::form(shape, step)
}

pub(super) fn run_hidden(id: u32) -> bool {
    // Provoke and Still are test devices until the gun thread's cards.
    // The Germ tool is never sold (`run_lock`): its locked button said
    // "the shop sells it" and no shop did (Look, 11-24); sickness comes
    // from the Germ gun card.
    matches!(id, SIREN | OUTPOST | HUNTER | T_PROVOKE | T_STILL | T_GERM)
}

/// The device body that is tool button `id` (`bodies::BodyKind`).
fn body_of_button(id: u32) -> Option<slime_mould::mould::bodies::BodyKind> {
    use slime_mould::mould::bodies::BodyKind;
    Some(match id {
        T_BLAST => BodyKind::Grenade,
        T_MINE => BodyKind::Mine,
        T_CORD => BodyKind::Line,
        T_GAS => BodyKind::Canister,
        _ => return None,
    })
}

pub(super) fn run_lock(id: u32) -> Option<&'static str> {
    Some(match id {
        WALL | DOOR => "walls",
        // The turret buttons are the quick-build slots (2026-11-27,
        // `quick_slot`): an empty slot says so itself. The hunter is a
        // design kind, built through a slot.
        TURRET | MORTAR | SPRAYER | HUNTER => return None,
        // The lure is free from the first planet (Direction, 2026-11-18
        // 08:38Z, on the owner's "Lure now, in the three planets"): for an
        // hour it was a shop unlock, which left planet 1 without it.
        LURE | LURES => return None,
        // Pumps are the main income: never locked (owner, 2026-11-15).
        PUMP => return None,
        OUTPOST => "outpost",
        SIREN => "siren",
        T_BLAST => "blast",
        T_MINE => "mine",
        T_CORD => "cord",
        T_GAS => "gas",
        // Never sold: the GPU world casts no germ yet.
        T_GERM => "germ",
        _ => return None,
    })
}

/// A building's icon on its card and panel.
fn building_icon(k: Kind) -> Icon {
    match k {
        Kind::Turret => Icon::Turret,
        Kind::Mortar => Icon::Bomb,
        Kind::Sprayer => Icon::Gas,
        Kind::Hunter => Icon::Target,
        Kind::Lure => Icon::Lure,
        Kind::Pump => Icon::Pump,
        Kind::Outpost => Icon::Outpost,
        Kind::Siren => Icon::Siren,
        Kind::Beacon => Icon::Outpost,
        Kind::Wall { .. } => Icon::Wall,
    }
}

/// A building's name with a capital, for the panel's title.
fn building_title(k: Kind) -> String {
    let n = match k {
        Kind::Wall { .. } => "wall",
        k => k.name(),
    };
    let mut c = n.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The selected building (owner 2026-11-15 19:51Z, option b: "Click a
/// building to select it when no squad is selected"): its panel and its
/// card. The research's take (Reports/menu-layout-research-2026-11-15):
/// in the squad mode the left button fires and the right sends, so the
/// click selects only with no squad commanded.
impl App {
    /// The panel: health, level and state.
    /// The building whose panel and card show: the one selected while it
    /// stands, with no soldiers selected in the RTS round, or in the squad
    /// mode whether or not a squad is commanded (Ctrl + click picks one
    /// while commanding, 2026-11-28; the squad's members are `selected`).
    pub(super) fn building_shown(&self, g: &Game<GpuWorld>) -> Option<usize> {
        let free = self.sq.is_some() || self.controls.selected.is_empty();
        self.building_sel.filter(|&bk| free && g.buildings.get(bk).is_some_and(|bd| bd.alive))
    }

    pub(super) fn building_info(&self, g: &Game<GpuWorld>, bk: usize) -> Info {
        let bd = g.buildings[bk];
        let mut stats = Vec::new();
        let subtitle = if !bd.up() {
            stats.push(("Built".into(), format!("{:.0}%", bd.built * 100.0)));
            let builders = g.soldiers.iter().filter(|s| s.alive && s.order == Order::Build(bk)).count();
            stats.push(("Builders".into(), format!("{builders}")));
            if builders == 0 { "being built, nobody on it".to_string() } else { "being built".to_string() }
        } else {
            match bd.kind {
                Kind::Pump => {
                    stats.push(("Level".into(), format!("{} of {PUMP_LEVELS}", bd.level)));
                    stats.push(("Draws".into(), format!("{:.0} food a second", g.pump_draw(bk) * g.pump_yield(bk))));
                    // The level in the subtitle: the panel's stats show only
                    // where it is wide.
                    let doing = if bd.crystal.is_some_and(|c| g.pump_flows(c)) { format!("pumping {:.0} food a second", g.pump_draw(bk) * g.pump_yield(bk)) } else { "its crystal is spent".into() };
                    format!("level {} of {PUMP_LEVELS}, {doing}", bd.level)
                }
                Kind::Turret => {
                    // Its gun (2026-11-27: turrets fire their loadout's gun).
                    let gun = g.turret_gun(Some(bk));
                    stats.push(("Gun".into(), gun.kind.name().to_string()));
                    stats.push(("Range".into(), format!("{:.0} cells", g.turret_reach(Some(bk)))));
                    stats.push(("Rate".into(), format!("{:.1} shots a second", 1.0 / g.turret_every(Some(bk)).max(1e-3))));
                    if bd.working { "firing".into() } else { "watching".into() }
                }
                Kind::Mortar => {
                    let b = &g.rules.build;
                    stats.push(("Range".into(), format!("{:.0} to {:.0} cells", b.mortar_min, b.mortar_range)));
                    let up = g.shells.iter().filter(|s| s.mortar == bk).count();
                    stats.push(("Shells in the air".into(), format!("{up}")));
                    if up > 0 { "shelling".into() } else { "watching".into() }
                }
                Kind::Sprayer => {
                    let b = &g.rules.build;
                    stats.push(("Range".into(), format!("{:.0} to {:.0} cells", b.sprayer_min, b.sprayer_range)));
                    stats.push(("Sweep".into(), format!("{} spots every {:.1} s", b.sprayer_spots, b.sprayer_every)));
                    if bd.working || g.sprays.iter().any(|s| s.sprayer == bk) { "spraying".into() } else { "watching".into() }
                }
                Kind::Hunter => {
                    let b = &g.rules.build;
                    stats.push(("Range".into(), format!("{:.0} to {:.0} cells", b.hunter_min, b.hunter_range)));
                    stats.push(("Picks".into(), "slime on a crystal, then fruit, mini-bosses, raids, the heart".into()));
                    if g.shells.iter().any(|s| s.mortar == bk) { "firing".into() } else { "watching".into() }
                }
                Kind::Lure | Kind::Siren => {
                    if bd.on { "on".into() } else { "off".into() }
                }
                Kind::Outpost => "standing".into(),
                Kind::Beacon => "hold it: the game ends when it falls".into(),
                Kind::Wall { .. } => {
                    let level = g.buildings[g.wall_of(bk)].level;
                    // One band at every level since 11-28 (Harden adds
                    // health, not thickness); until 11-30 this still said
                    // Thicken's width times the level.
                    let cells = g.rules.wall_width;
                    stats.push(("Thickness".into(), format!("{cells:.0} cells, level {level} of {WALL_LEVELS}")));
                    // Its wear (walls repairable, 2026-11-28 17:07Z), as last
                    // read (`Game::wall_check`, once a second while selected).
                    let (lost, broken, n) = g.worn.get(bk).copied().unwrap_or((0.0, 0, 0));
                    if n > 0 {
                        let worn = if broken > 0 { format!("{lost:.0} health lost, {broken} of {n} cells broken") } else { format!("{lost:.0} health lost over {n} cells") };
                        stats.push(("Wear".into(), worn));
                    }
                    if bd.door { format!("{cells:.0} cells thick; your soldiers walk through, the slime eats it as wall") } else { format!("{cells:.0} cells thick; the slime wears it slowly") }
                }
            }
        };
        // A bought design names itself and its rolls and cards
        // (2026-11-28): the body's fixed numbers above are its kind's.
        let design = g.design_at(bk);
        if let Some(d) = design {
            stats.insert(0, ("Design".into(), d.line()));
            let slot = bd.slot.map_or(0, usize::from);
            let cards: Vec<String> = g.design_decks.get(slot).copied().flatten().map(|d| d.cards().iter().map(|c| c.title()).collect()).unwrap_or_default();
            stats.insert(1, ("Cards".into(), if cards.is_empty() { "none, plain shots".into() } else { cards.join(", ") }));
        }
        stats.push(("Slime on it".into(), format!("{}", bd.touching)));
        // Being mended (2026-11-28): how long, or why not.
        let hw = g.wall_of(bk);
        let subtitle = if g.hardening_now(hw) {
            // Hardening over time (owner 2026-11-30 17:26Z).
            match g.harden_left(hw) {
                Some(t) => format!("hardening, {}s to level {}", t.ceil() as u32, g.buildings[hw].level),
                None => "slime at it: hardening waits".to_string(),
            }
        } else if g.hurt(bk) && g.attacked(bk) && !g.repairing(bk) && g.repair_held(bk) {
            "under attack: Repair now and it mends once left alone".to_string()
        } else if g.hurt(bk) && g.slime_near(bk) && !g.repairing(bk) && g.repair_held(bk) {
            "slime at it: Repair now and it mends once the slime leaves".to_string()
        } else if g.hurt(bk) && g.repairing(bk) {
            match g.repair_left(bk) {
                // Paid as it goes: an empty bank pauses it (2026-11-29).
                Some(_) if g.bank < 1.0 => "repair waits for food".to_string(),
                Some(t) => format!("repairing, {}s to whole", t.ceil() as u32),
                // Ordered with the slime at it (owner 2026-12-04): it
                // waits, then starts by itself.
                None => "repair queued: mends once the slime leaves".to_string(),
            }
        } else {
            subtitle
        };
        Info {
            icon: if bd.door { Icon::Door } else { building_icon(bd.kind) },
            colour: theme::TEXT,
            title: match design {
                _ if bd.door => "Door".into(),
                Some(d) => format!("{} {}", d.title(), building_title(bd.kind).to_lowercase()),
                None => building_title(bd.kind),
            },
            subtitle,
            // A wall's bar is its cells' health in all, as last read
            // (2026-11-28 17:07Z); its building health never falls.
            hp: Some(match (bd.kind, g.worn.get(bk).copied()) {
                (Kind::Wall { .. }, Some((lost, broken, n))) if n > 0 => {
                    let whole = n as f32 * bd.max_hp;
                    let left = (whole - lost - broken as f32 * bd.max_hp).max(0.0);
                    (left / whole, format!("{:.0}%", 100.0 * left / whole))
                }
                _ => (bd.hp / bd.max_hp.max(1.0), format!("{:.0} / {:.0}", bd.hp, bd.max_hp)),
            }),
            stats,
            // Short enough for the panel at 4K (the HUD review, 2026-11-30:
            // "Its actions are on the card. Click open gr..." ran off it).
            note: Some("Click open ground to let it go.".into()),
        }
    }

    /// The card: call off a ghost, pull down a standing building (half its
    /// price back, owner 2026-11-15 21:37Z),
    /// upgrade a pump, switch a lure or siren.
    ///
    /// Each action has one slot on every building (the HUD review, owner
    /// 2026-11-30: B): Repair first under R, the building's own step up
    /// (Upgrade, Render, Harden, or Switch) second under U or J, then
    /// Loadout, Edit loadout and Refit, and Demolish or Call it off always
    /// last, away from the hand, as Back is on the pages. Before, each sat
    /// where it was added: Demolish first, a hole, Repair fourth.
    pub(super) fn building_card(&self, g: &Game<GpuWorld>, bk: usize) -> Vec<Command> {
        let bd = g.buildings[bk];
        let price = g.build_price(bd.kind, bd.at);
        let mut cmds = Vec::new();
        if !bd.up() {
            cmds.push(Command {
                cost: Some(format!("+{price:.0}")),
                about: format!("Call it off: its whole price, {price:.0} food, comes back, and its builders go on to their next order."),
                ..Command::new(CANCEL_BUILD, (0, 5), Icon::CallOff, "Call it off", KeyCode::Delete)
            });
        } else {
            let wall = matches!(bd.kind, Kind::Wall { .. });
            let beacon = bd.kind == Kind::Beacon;
            let back = g.rules.build.demolish * price;
            cmds.push(Command {
                cost: (!wall && !beacon).then(|| format!("+{back:.0}")),
                ready: !wall && !beacon,
                why_not: if beacon { Some("The beacon stays: the game ends when it falls".to_string()) } else { wall.then(|| "A wall can't be pulled down yet: the slime wears it away".to_string()) },
                about: format!("Pull it down: {:.0}% of its price, {back:.0} food, comes back.", g.rules.build.demolish * 100.0),
                ..Command::new(DEMOLISH, (0, 5), Icon::Demolish, "Demolish", KeyCode::Delete)
            });
        }
        if bd.kind == Kind::Pump {
            let up = g.upgrade_price(bk);
            let need = up.filter(|&p| g.bank < p);
            cmds.push(Command {
                cost: up.map(|p| format!("{p:.0}")),
                ready: up.is_some() && need.is_none(),
                why_not: Some(match (up, need) {
                    (_, Some(p)) => format!("Need {:.0} more food", p - g.bank),
                    (None, _) if !bd.up() => "Still being built".to_string(),
                    _ => "At its top level".to_string(),
                }),
                about: format!("The next level: {:.1}x the draw and {:.2}x the food from it. {PUMP_LEVELS} levels.", g.rules.build.pump_up_rate, g.rules.build.pump_up_yield),
                ..Command::new(UPGRADE, (0, 1), Icon::Upgrade, "Upgrade", KeyCode::KeyU)
            });
        }
        // A turret's one upgrade renders it (the kill box pays, owner
        // 2026-11-15 21:15Z: "only with an upgrade").
        if bd.kind == Kind::Turret {
            let up = g.upgrade_price(bk);
            let need = up.filter(|&p| g.bank < p);
            let b = &g.rules.build;
            cmds.push(Command {
                cost: up.map(|p| format!("{p:.0}")),
                ready: up.is_some() && need.is_none(),
                why_not: Some(match (up, need) {
                    (_, Some(p)) => format!("Need {:.0} more food", p - g.bank),
                    (None, _) if !bd.up() => "Still being built".to_string(),
                    _ => "It already renders".to_string(),
                }),
                about: format!("Render: every bit of slime killed within {:.0} cells of it, by any shot, pays {:.2} food.", g.render_reach(bk), b.render_food),
                ..Command::new(UPGRADE, (0, 1), Icon::Render, "Render", KeyCode::KeyU)
            });
        }
        // Its loadout in a run (owner 2026-11-19 19:22Z: "a default loadout
        // for turrets and then it can be changed one by one in the game"):
        // each press the next; H edits what they hold.
        // Not for a bought design's building (2026-11-27): every one of a
        // design fires the design's loadout (owner, 21:42Z).
        if let (Some(r), true) = (self.args.run.as_ref(), matches!(bd.kind, Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter) && g.design_at(bk).is_none()) {
            let now = bd.loadout.map_or(r.turret_loadout, usize::from);
            let cards: Vec<String> = r.turret_deck_of(now).iter().map(|c| c.title()).collect();
            let cards = if cards.is_empty() { "no cards".to_string() } else { cards.join(", ") };
            let follows = if bd.loadout.is_none() { ", the turrets' default" } else { "" };
            // A turret names its gun (2026-11-27).
            let gun = if bd.kind == Kind::Turret { format!(" with its {}", g.turret_gun(Some(bk)).kind.name()) } else { String::new() };
            cmds.push(Command {
                ready: r.loadouts.len() > 1,
                why_not: Some("One loadout only: make another with H".into()),
                about: format!("It fires {}{follows}{gun} ({cards}). Click for the next loadout; H edits them.", r.loadout_name(now)),
                ..Command::new(TURRET_LOADOUT, (0, 2), Icon::Loadout, &format!("Loadout {}", now + 1), KeyCode::KeyL)
            });
        }
        // Harden (the owner, 2026-11-28 06:07Z: more health a cell, not
        // more cells; Thicken from 11-16 added a band): at the wall's
        // first price; a door cut into a wall hardens its wall, and itself
        // with it.
        if matches!(bd.kind, Kind::Wall { .. }) && bd.up() {
            let w = g.wall_of(bk);
            let up = g.upgrade_price(w);
            let need = up.filter(|&p| g.bank < p);
            let level = g.buildings[w].level;
            let (now, next) = (g.wall_full(level), g.wall_full(level + 1));
            cmds.push(Command {
                cost: up.map(|p| format!("{p:.0}")),
                ready: up.is_some() && need.is_none(),
                why_not: Some(match (up, need) {
                    (_, Some(p)) => format!("Need {:.0} more food", p - g.bank),
                    _ if g.hardening_now(w) => format!("Hardening to level {level} now"),
                    _ if level >= WALL_LEVELS => format!("At its strongest, {now:.0} health a cell"),
                    _ => "This wall can't be hardened".to_string(),
                }),
                about: format!(
                    "Harden: every cell of this wall goes from {now:.0} to {next:.0} health over {:.0} s, for its first price; worn cells keep their wear, and its stone changes with each level (plain rock, fieldstone, dressed stone, reinforced, then futuristic). It waits while slime is on or beside it. Lay another wall behind it to make it thicker. Level {level} of {WALL_LEVELS}.",
                    g.harden_secs(w)
                ),
                ..Command::new(UPGRADE, (0, 1), Icon::Harden, "Harden", KeyCode::KeyU)
            });
        }
        // Repair (owner's card, 2026-11-28 16:13Z; no soldier since 22:10Z):
        // it mends itself at `REPAIR_SECS` for its whole health, paying as
        // it goes; pressed again it stops. Walls and doors too (17:07Z):
        // their cells' wear, then their rubble.
        //
        // **Pressable with slime at it** (owner 2026-12-04 16:32Z: "I have
        // to keep going back over and over to hope that slime isn't close
        // enough and I can click the button"; 17:31Z: "a repair button").
        // From 11-28 17:35Z to then the button was greyed while slime was
        // at the building or had bitten it in the last `REPAIR_CALM` s,
        // though the work underneath already waited for the calm. Now the
        // order is taken and the work starts by itself once the slime has
        // gone (or at once with the Experiments row `repair_near`), and
        // ends when whole, as Command & Conquer's wrench does.
        if bd.up() && bd.kind != Kind::Beacon {
            let price = g.repair_price(bk);
            let hurt = g.hurt(bk);
            let busy = g.repairing(bk);
            let waits = g.repair_held(bk);
            let calm = g.calm_left(bk).filter(|_| waits);
            let near = waits && g.slime_near(bk);
            let anyway = g.rules.build.repair_near;
            cmds.push(Command {
                cost: hurt.then(|| format!("{price:.0}")),
                ready: hurt || busy,
                on: busy,
                why_not: Some(if let Some(t) = calm.filter(|_| hurt) {
                    format!("Under attack: it mends once the slime has left it alone for {:.0} s ({:.0} s now)", slime_mould::mould::larder_world::REPAIR_CALM, t.ceil())
                } else if hurt && near {
                    "Slime is at it: it mends once the slime has gone".to_string()
                } else if !hurt { if matches!(bd.kind, Kind::Wall { .. }) { "Not worn".to_string() } else { "Not hurt".to_string() } } else { String::new() }),
                about: if anyway {
                    format!(
                        "Repair: it mends itself back to {:.0} health, no soldier needed, {:.0} s from nothing to whole, paying as it goes (about {price:.0} food in all; it pauses when the bank is empty). Experiment on: it mends even with slime on it, racing the bites. It stops once whole; press again to stop sooner.",
                        bd.max_hp,
                        g.repair_secs(bk)
                    )
                } else {
                    format!(
                        "Repair: it mends itself back to {:.0} health, no soldier needed, {:.0} s from nothing to whole, paying as it goes (about {price:.0} food in all; it starts with any food in the bank, pauses when the bank is empty and carries on as food comes in). Press it any time: with slime on or beside it, or bitten in the last {:.0} s, it waits and starts by itself once the slime has gone. It stops once whole; press again to stop sooner.",
                        bd.max_hp,
                        g.repair_secs(bk),
                        slime_mould::mould::larder_world::REPAIR_CALM
                    )
                },
                ..Command::new(REPAIR, (0, 0), Icon::Repair, if busy { "Stop repair" } else { "Repair" }, KeyCode::KeyR)
            });
        }
        // Refit and Edit loadout (2026-11-28): a bought design's building
        // takes another quick-build design of its body, or opens the
        // loadout panel on its design's loadout (every copy shares it,
        // owner 2026-11-27 21:42Z).
        if let (Some(r), Some(slot)) = (self.args.run.as_ref(), bd.slot.filter(|_| g.design_at(bk).is_some())) {
            let others: Vec<usize> = g.refits(bk).into_iter().filter(|&s| s != slot as usize).collect();
            let next = others.iter().copied().find(|&s| s > slot as usize).or_else(|| others.first().copied());
            let name = |s: usize| g.designs.get(s).copied().flatten().map_or_else(String::new, |d| d.title());
            cmds.push(Command {
                ready: next.is_some(),
                why_not: Some(format!("No other {} design in your quick-build slots: mark one on the loadout panel (H)", building_title(bd.kind).to_lowercase())),
                about: match next {
                    Some(n) => format!("Refit: this one building fires your {} (quick slot {}) from its next shot, free. Its health stays.", name(n), n + 1),
                    None => "Refit: fire another design of this body, from your quick-build slots.".into(),
                },
                ..Command::new(REFIT, (0, 4), Icon::Refit, "Refit", KeyCode::KeyF)
            });
            let l = r.quick.get(slot as usize).copied();
            cmds.push(Command {
                ready: l.is_some(),
                why_not: Some("Its design is not in a loadout".into()),
                about: format!("Edit loadout: opens the loadout panel on {} (pauses). Every {} built from it fires what you set.", l.map_or("its loadout".into(), |l| r.loadout_name(l)), name(slot as usize)),
                ..Command::new(EDIT_LOADOUT, (0, 3), Icon::EditLoadout, "Edit loadout", KeyCode::KeyH)
            });
        }
        if matches!(bd.kind, Kind::Lure | Kind::Siren) {
            cmds.push(Command {
                about: if bd.on { "Switch it off: no scent, no calls, till you switch it on.".into() } else { "Switch it on again.".into() },
                ..Command::new(SWITCH, (0, 1), building_icon(bd.kind), if bd.on { "Switch off" } else { "Switch on" }, KeyCode::KeyJ)
            });
        }
        for c in &mut cmds {
            if c.ready {
                c.why_not = None;
            }
        }
        cmds
    }
}

/// A standing building's health bar (2026-11-28, owner's card "Alt
/// bars"): as wide as the building on screen (`on_screen` pixels each
/// side of it, 12 to 40), shown while it is hurt (under 95%), and on every
/// building with its number while Alt is held. It was the soldiers' 20
/// pixel bar, a speck under a turret at 4K.
fn building_health(marks: &mut Marks, b: &Building, on_screen: f32, below: f32, alt: bool) {
    let hp = b.hp / b.max_hp.max(1.0);
    if hp >= 0.95 && !alt {
        return;
    }
    let half = on_screen.clamp(12.0, 40.0);
    marks.health_bar(b.at, below, half, hp);
    if alt {
        marks.label(b.at, (half + 4.0, below - 5.0), &format!("{:.0}", b.hp), 1.5, [235, 235, 235, 230]);
    }
}

/// The planet's slime's trait as a number the simulation already keeps
/// (Direction 11-24, the planet's introduction, job 2): no invented meter,
/// and none where the simulation has no cheap number. The Sleeper and the
/// Dozer: the share of the slime asleep (`GpuWorld::asleep`, the engine's
/// per-frame count); the Grudge: the share of the squad's hits scar
/// tissue shrugged off over the last 10 s (`GpuWorld::shrugged`); the Swarmer: how near its
/// last stand is (the slime against its peak, `RaidRules::last_stand_at`).
fn slime_tell(g: &Game<GpuWorld>, tier: slime_mould::mould::tiers::Tier) -> Option<(Icon, String, String)> {
    use slime_mould::mould::tiers::Tier;
    let alive = g.mould.max(1) as f32;
    let pct = |n: usize| (100.0 * n as f32 / alive).round().min(100.0) as u32;
    match tier {
        Tier::Sleeper | Tier::Dozer => {
            let n = g.world.asleep();
            Some((Icon::Sleep, format!("{}% asleep", pct(n)), format!("{} of the slime's {} are asleep; shots and noise wake them", grouped(n), grouped(g.mould))))
        }
        // The Grudge reads where its trait acts (Direction, 11-25): the
        // share of the squad's hits over the last 10 s that scar tissue
        // shrugged off (`GpuWorld::shrugged`). The share of the body on
        // full scar stayed at 1% of planet 7's slime after 3:00 on one
        // spot, because the scar is the kill zone.
        Tier::Grudge => {
            let (off, killed) = g.world.shrugged(10 * g.rules.tps as u64);
            let hits = off + killed;
            let share = if hits == 0 { 0 } else { (100.0 * off as f64 / hits as f64).round() as u32 };
            Some((Icon::Shield, format!("{share}% of hits shrugged off by scar"), format!("In the last 10 s, scar tissue shrugged off {} of your {} hits: where you hurt it, it grows back tough. Move, or burn the scar", grouped(off as usize), grouped(hits as usize))))
        }
        Tier::Swarmer => {
            let r = &g.rules.raid;
            if !r.last_stand || g.peak == 0 {
                return None;
            }
            // (Past the line the stand has fired: `Raids` keeps that to
            // itself, and the slime does not climb back over its peak's
            // quarter fast.)
            if (g.mould as f32) < r.last_stand_at * g.peak as f32 {
                return Some((Icon::Alert, "All of it is coming".into(), "Cut below a quarter of its peak, the slime has rushed you with everything it has".into()));
            }
            // Until then the slime gauge's red mark is the tell (11-27);
            // the pill said "96% of its peak, all rush at 25%" beside it.
            None
        }
        _ => None,
    }
}

/// Game seconds of cut the slime gauge shows pale on its fill's end.
const GAUGE_CUT_SECS: usize = 3;
/// Game seconds a cut's torn end glows red on the slime gauge.
const GAUGE_HEAT_SECS: usize = 4;
/// Game seconds the slime gauge reads its growth over (which way its specks stream).
const GAUGE_FLOW_SECS: usize = 20;

/// **The slime gauge** (`ui::SlimeGauge`; owner, 2026-11-27: "it should
/// be easy to tell how big it is, compared to its start size and peak
/// size"): the walkers now, at the landing's first count, at the most,
/// and the most over the last `GAUGE_CUT_SECS` counts, so a volley's cut
/// shows as a pale piece that the fill leaves behind. The Swarmer's
/// all-out rush is its red mark, until it fires.
fn slime_gauge(g: &Game<GpuWorld>, tier: slime_mould::mould::tiers::Tier) -> slime_mould::world::ui::SlimeGauge {
    use slime_mould::mould::tiers::Tier;
    let now = g.mould as u32;
    let start = g.curve.first().map_or(now, |p| p.0);
    let peak = (g.peak as u32).max(now).max(start);
    let recent = g.curve.iter().rev().take(GAUGE_CUT_SECS).map(|p| p.0).max().unwrap_or(now);
    let raid = &g.rules.raid;
    let line = (tier == Tier::Swarmer && raid.last_stand && g.peak > 0 && (g.mould as f32) >= raid.last_stand_at * g.peak as f32).then_some(raid.last_stand_at);
    let pct = (100.0 * now as f32 / peak.max(1) as f32).round() as u32;
    let mut tip = format!("Slime {} now ({pct}% of its most)  \u{b7}  {} at landing (white mark)  \u{b7}  {} at its most", grouped(now as usize), grouped(start as usize), grouped(peak as usize));
    if line.is_some() {
        tip += "  \u{b7}  under the red mark all of it rushes you";
    }
    // The planet's most (11-30): its landing times the ceiling's roof, at
    // most its slots, the track's unseen end, so the bar grows as it does.
    let land = if g.ceiling.start > 0 { g.ceiling.start } else { start as usize };
    let mut most = (land as f32 * g.rules.ceiling_roof.max(1.0)) as usize;
    if g.world.slots() > 0 {
        most = most.min(g.world.slots());
    }
    // How fresh its last cut is: a fall of 1% of its most in a second
    // within the last `GAUGE_HEAT_SECS` (the torn end's red fades over it).
    let fall = (peak as f32 * 0.01).max(20.0) as u32;
    let since = g.curve.windows(2).rev().take(GAUGE_HEAT_SECS).position(|w| w[0].0 > w[1].0 + fall);
    let heat = since.map_or(0.0, |k| 1.0 - k as f32 / GAUGE_HEAT_SECS as f32);
    // Which way it is going over the last `GAUGE_FLOW_SECS`: growing or
    // shrinking past 0.3% of its size, else holding (a slow drift).
    let back = g.curve.iter().rev().nth(GAUGE_FLOW_SECS).map_or(now, |p| p.0) as f32;
    let change = (now as f32 - back) / (now.max(1) as f32);
    let flow = if change > 0.003 { 1.0 } else if change < -0.003 { -1.0 } else { 0.15 };
    slime_mould::world::ui::SlimeGauge { name: title_case(tier.name()), now, start, peak, recent, count: thousands(g.mould), line, tip, most: most as u32, heat, flow, time: g.time() }
}

/// A run's red pills (11-27), which were tails on the goal line: the
/// stalemate's count once it shows, and a heart on a crystal.
fn run_alarms(g: &Game<GpuWorld>, tr: &Tracker) -> Vec<(Icon, String, String)> {
    use slime_mould::mould::campaign::{STUCK_END, STUCK_WARN};
    let mut out = Vec::new();
    if tr.verdict.is_none() && tr.stuck_run as f32 >= STUCK_WARN {
        let left = (STUCK_END - tr.stuck_run as f32).max(0.0);
        out.push((Icon::Clock, format!("Nothing happening: ends in {left:.0} s"), "Walk, harvest, pump or fight, or the planet ends".into()));
    }
    match g.origin_hud() {
        Some((members, most)) if most > 0 => {
            let r = g.rules.origin;
            let breaks = (r.floor * most as f32).max(r.floor_min).ceil() as u32;
            // "Heart 696, breaks under 70" read as two facts with no
            // ask (the 11-27 review at 4K): it says what to do now.
            out.push((Icon::Heart, format!("Heart {}: cut it under {}", grouped(members as usize), grouped(breaks as usize)), format!("A heart guards a crystal the slime held thick: {} of {} left. Cut it under {} to break it", grouped(members as usize), grouped(most as usize), grouped(breaks as usize))));
        }
        Some(_) => out.push((Icon::Heart, "A heart is forming".into(), "The slime has held a crystal thick for two minutes: a heart grows there".into())),
        None => {}
    }
    out
}

/// The planet's twist as a pill beside the tell (Enemy's #830, `twist.rs`):
/// the cold snap counts down to its start and then its end, and goes when
/// it is over; the wind says where it blows from all planet. The hover is
/// the planet card's line (`PlanetTwist::card`).
fn twist_tell(g: &Game<GpuWorld>, t: &slime_mould::mould::run::PlanetTwist) -> Option<(Icon, String, String)> {
    use slime_mould::mould::larder_world::TwistNow;
    let mmss = |secs: f32| {
        let n = secs.max(0.0).ceil() as u32;
        format!("{}:{:02}", n / 60, n % 60)
    };
    match g.twist_now()? {
        TwistNow::ColdIn(s) => Some((Icon::Clock, format!("Cold snap in {}", mmss(s)), t.card())),
        TwistNow::Cold(s) => Some((Icon::Still, format!("Cold snap: {} left", mmss(s)), "The slime crawls at a third of its pace until the cold lifts. Push now.".into())),
        TwistNow::ColdOver => None,
        TwistNow::Wind(a) => Some((Icon::Fast, format!("Wind from the {}", compass(a + 180.0)), t.card())),
    }
}

/// A compass point's name for an angle (0 east, 90 south), as the twist's
/// card names it (`run::PlanetTwist::card`).
fn compass(deg: f32) -> &'static str {
    const NAMES: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];
    NAMES[((deg.rem_euclid(360.0) / 45.0).round() as usize) % 8]
}

/// Game seconds the landing card (`ui::Intro`) stays whole, and fades.
const INTRO_SECS: f32 = 9.0;
const INTRO_FADE: f32 = 1.5;
/// Real seconds the landing card takes to fade once the player presses a
/// key or a button (`App::intro_seen`; owner, 2026-11-26).
const INTRO_GONE: f32 = 0.35;

/// The goal line with a crystal heart alive (`origin.rs`; the origin's
/// line, Look and interface 2026-11-24, until the owner's 11-26 ruling
/// that a heart is a mini-boss, not the win): the mission's own line, and
/// how much is left of the heart after it.
fn origin_line(g: &Game<GpuWorld>, line: String) -> String {
    match g.origin_hud() {
        Some((members, most)) if most > 0 => {
            let r = g.rules.origin;
            let breaks = (r.floor * most as f32).max(r.floor_min).ceil() as u32;
            format!("{line}; a heart guards a crystal: {} of {} left, cut it under {}", grouped(members as usize), grouped(most as usize), grouped(breaks as usize))
        }
        Some(_) => format!("{line}; a heart is forming on a crystal"),
        None => line,
    }
}

/// **The first minute** (Direction 11-24, the planet's introduction, job
/// 3): on a run's first planet, before it has been freed, three short
/// steps in a panel over the command bar, each until it is done or its
/// time is up: how to move, how to fight, what to kill. In the window it
/// shows until a run finishes it once (`settings` key `coached`); the
/// films and tests show it on every first planet and never write.
#[derive(Default)]
pub(super) struct Coach {
    /// The planet it is watching (run seed, game time at landing) and
    /// where the squad stood then.
    at: Option<(u64, f32)>,
    from: Option<(f32, f32)>,
    step: usize,
    /// Game time the step began.
    since: f32,
    pub(super) done: bool,
    /// What the HUD shows: the step's words, "1 of 3", its opacity.
    pub(super) show: Option<(String, String, f32)>,
}

/// The steps' words, and the most game seconds each stays.
const COACH: [(&str, f32); 3] = [
    ("Right click the ground to send your squad there, or steer it with W, A, S and D", 25.0),
    ("Your soldiers shoot slime in reach by themselves. Hold the left button and all of them fire where you point", 14.0),
    ("Kill every last bit of slime to free the planet. Slime that holds a crystal thick for two minutes grows a heart there", 16.0),
];

/// Game seconds after landing before the first step, so the landing card
/// is read first.
const COACH_AFTER: f32 = 4.0;

impl Coach {
    /// `want`: this planet is one to coach (a run's planet 1, not freed).
    pub(super) fn update(&mut self, g: &Game<GpuWorld>, run: Option<u64>, want: bool) {
        self.show = None;
        let (Some(seed), true, false) = (run, want, self.done) else { return };
        let t = g.time();
        let mid = g.active.and_then(|q| g.middle(q));
        if self.at.map(|a| a.0) != Some(seed) || self.at.is_some_and(|a| t < a.1) {
            *self = Coach { at: Some((seed, t)), from: mid, since: t + COACH_AFTER, ..Coach::default() };
        }
        if t < self.since {
            return;
        }
        // Step 1 is done once the squad has gone 6 dish cells.
        let moved = matches!((self.from, mid), (Some(a), Some(b)) if ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() > 6.0 * g.world.scale());
        let age = t - self.since;
        let (words, most) = COACH[self.step];
        if age >= most || (self.step == 0 && moved && age > 2.0) {
            self.step += 1;
            self.since = t + 1.0;
            if self.step == COACH.len() {
                self.done = true;
            }
            return;
        }
        let a = (age / 0.5).min(1.0) * ((most - age) / 1.0).clamp(0.0, 1.0);
        self.show = Some((words.to_string(), format!("{} of {}", self.step + 1, COACH.len()), a));
    }
}

/// **The frame readout** (Direction 11-24: "an optional frame readout in
/// Options, off by default: the last 10 seconds' p95 frame time and the
/// current World detail, in a corner", so Milestone 2's test 5, 60 frames
/// a second at 4K, can be read on the owner's own screen). Saved as
/// `frames=on` beside the settings; read once, then kept here.
static READOUT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub(super) fn readout_on() -> bool {
    use std::sync::atomic::Ordering;
    match READOUT.load(Ordering::Relaxed) {
        0 => {
            let on = slime_mould::world::settings::get("frames").as_deref() == Some("on");
            READOUT.store(if on { 2 } else { 1 }, Ordering::Relaxed);
            on
        }
        k => k == 2,
    }
}

/// The readout on or off, saved.
pub(super) fn set_readout(on: bool) {
    READOUT.store(if on { 2 } else { 1 }, std::sync::atomic::Ordering::Relaxed);
    if let Err(e) = slime_mould::world::settings::set("frames", if on { "on" } else { "off" }) {
        eprintln!("larder-world: the frame readout was not saved ({e})");
    }
}

/// One mend's sweep: a ring closing in on a repairing building, or a band
/// running along a repairing wall, this long, seconds.
const MEND_RUN: f32 = 1.1;
/// The repair wrench (5x7, bit 4 the left column): an open jaw on a handle.
const WRENCH: [u8; 7] = [0b10001, 0b11011, 0b01110, 0b00100, 0b00100, 0b00100, 0b00110];

/// **What a repair looks like** (owner 2026-12-05 06:47Z: "There should be
/// a visible effect when a building/wall is actively repairing"; the
/// coordinator's note: a different one while it waits, clean and
/// readable, no particles). Mending: the healing mint (`HEAL_MINT`, the
/// squad's heal), a ring closing in on the building every `MEND_RUN` s, or
/// on a wall a band running end to end along it, and a mint wrench over
/// it. Waiting for the slime to leave (`Game::repair_held`) or for food:
/// the wrench and a still ring or line in amber, nothing moving, so it
/// reads at a glance as paused. `half_px` is the building's half size on
/// screen, `wall_px` a wall's width.
fn repair_marks(marks: &mut Marks, g: &Game<GpuWorld>, b: usize, half_px: f32, wall_px: f32) {
    let bd = g.buildings[b];
    let waits = g.repair_held(b) || g.bank < 1.0;
    let mint = [HEAL_MINT[0] as u8, HEAL_MINT[1] as u8, HEAL_MINT[2] as u8, 255];
    let amber = [242, 192, 84, 255];
    let phase = (g.time() / MEND_RUN).fract();
    let with = |c: [u8; 4], a: f32| [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8];
    let (mid, lift) = match bd.kind {
        Kind::Wall { to } => {
            let mid = ((bd.at.0 + to.0) / 2.0, (bd.at.1 + to.1) / 2.0);
            let at = |t: f32| (bd.at.0 + (to.0 - bd.at.0) * t, bd.at.1 + (to.1 - bd.at.1) * t);
            let wide = (0.3 * wall_px).clamp(2.0, 10.0) as u32;
            if waits {
                // Still amber dashes down its middle: paused, not moving.
                for i in 0..10 {
                    let t = i as f32 / 10.0;
                    marks.stroke(at(t + 0.03), at(t + 0.07), (wide / 2).max(2), with(amber, 0.6));
                }
            } else {
                // A band a fifth of the wall long running from end to end,
                // brightest at its head.
                let head = phase * 1.2;
                let tail = (head - 0.2).max(0.0);
                if tail < 1.0 {
                    marks.stroke(at(tail), at(head.min(1.0)), wide, with(mint, 0.5));
                    marks.stroke(at((head - 0.05).clamp(0.0, 1.0)), at(head.min(1.0)), wide, with(mint, 0.95));
                }
            }
            (mid, 10.0)
        }
        _ => {
            if waits {
                marks.ring_thin(bd.at, half_px * 1.35, 1.5, with(amber, 0.6));
            } else {
                // Closing in and brightening as it lands: work going in.
                let r = half_px * (1.9 - 0.7 * phase);
                marks.ring_thin(bd.at, r, 2.0, with(mint, 0.2 + 0.7 * phase));
                marks.ring_thin(bd.at, half_px * 1.2, 1.0, with(mint, 0.35));
            }
            (bd.at, half_px * 1.6 + 8.0)
        }
    };
    let scale = 3.0;
    let off = (-2.5 * scale, -lift - 7.0 * scale);
    // A dark copy a pixel down and right first, so it reads on bright slime.
    marks.icon(mid, (off.0 + 1.5, off.1 + 1.5), WRENCH, scale, [10, 12, 16, 200]);
    marks.icon(mid, off, WRENCH, scale, if waits { amber } else { mint });
}

/// Healing's heartbeat, after the beat: the crest runs out over this long,
/// two fainter rings `ECHO_GAP` behind it, and the crystal's flare fades
/// with this e-folding time.
const BEAT_RUN: f32 = 0.75;
const ECHO_GAP: f32 = 0.13;
const ECHOES: usize = 2;
const BEAT_FLARE: f32 = 0.18;
const HEAL_CYAN: [f32; 3] = [110.0, 225.0, 255.0];
const HEAL_MINT: [f32; 3] = [140.0, 255.0, 180.0];

/// **Healing's heartbeat** (owner 12-04 22:56Z picked the heartbeat and
/// the healing ground of five directions; 12-05 01:18Z: "Your descriptions
/// of ripples of light and pools of light sound a lot better than it
/// actually looks ... it more looks like just a circle, then rippling
/// light", and "Drop the rest of the directions"). All of it is light on
/// the ground (`Light`), lighting the ground's own relief; nothing is
/// drawn over it (the first cut drew the ripple and each pool's edge as
/// rings, which read as circles). A held crystal someone heals by beats
/// every `HEAL_BEAT` seconds of game time: it flares, and a ripple of
/// light (`Light::ring`, a crest and `ECHOES` fainter rings behind it)
/// runs out past the farthest soldier healing by it in `BEAT_RUN`. Each
/// healing soldier stands in a pool of light as bright as its healing,
/// which swells as the crest passes under it (away from a crystal, on the
/// beat itself), and its figure is lit with it (the returned tint, 0-1, a
/// soldier). The sound beats with it (`HEAL_BEAT` in `sound::world`).
/// Tried and dropped the same day: Pulse, Gather, Numbers; and before,
/// threads, motes, streams and sparkles
/// ([healing looks](../../Reports/heal-looks-2026-12-04/README.md) and its
/// sequels).
pub(super) fn heal_light(lights: &mut Vec<Light>, looks: &[Look], g: &Game<GpuWorld>, body_r: f32) -> Vec<f32> {
    let heal = g.rules.heal;
    let fast = heal.rate.max(1e-3);
    let sc = g.world.scale();
    let mut tint = vec![0.0f32; g.soldiers.len()];
    let age = g.time().rem_euclid(HEAL_BEAT);
    let crystals = g.world.crystals();
    // (soldier, where, share, the held crystal it heals by and how far)
    let mut healers = Vec::new();
    for (k, s) in g.soldiers.iter().enumerate().filter(|(_, s)| s.alive) {
        let Some(l) = looks.get(k) else { continue };
        let share = (l.mend / fast).min(1.0);
        if share < 0.02 {
            continue;
        }
        let at = drawn_at(s, l, body_r);
        let held = (share > 0.25)
            .then(|| {
                g.guarded.iter().copied().filter_map(|i| {
                    let (c, _) = *crystals.get(i)?;
                    let (d, cr) = ((at.0 - c.0).hypot(at.1 - c.1), g.world.crystal_r(i));
                    (d <= cr + heal.near * sc && d > 1e-3).then_some((i, d))
                }).min_by(|a, b| a.1.total_cmp(&b.1))
            })
            .flatten();
        healers.push((k, at, share, held));
    }
    // Each beating crystal: its index, middle, radius, farthest healer,
    // and the most any healer by it heals.
    type Beat = (usize, (f32, f32), f32, f32, f32);
    let mut beats: Vec<Beat> = Vec::new();
    for &(_, _, share, held) in &healers {
        let Some((i, d)) = held else { continue };
        match beats.iter_mut().find(|b| b.0 == i) {
            Some(b) => (b.3, b.4) = (b.3.max(d), b.4.max(share)),
            None => beats.push((i, crystals[i].0, g.world.crystal_r(i), d, share)),
        }
    }
    // The crest's radius `a` seconds after the beat, and the share of its
    // run left; None once it has run out.
    let crest = |cr: f32, far: f32, a: f32| -> Option<(f32, f32)> {
        let p = a / BEAT_RUN;
        (0.0..1.0).contains(&p).then_some((cr + (far + 1.5 * body_r - cr) * (1.0 - (1.0 - p) * (1.0 - p)), 1.0 - p))
    };
    for &(_, c, cr, far, share) in &beats {
        let flare = (-age / BEAT_FLARE).exp();
        lights.push(Light { at: c, reach: 2.0 * cr + body_r, lift: 2.5, colour: HEAL_CYAN, strength: (0.3 + 1.3 * flare) * (0.5 + 0.5 * share) });
        for e in 0..=ECHOES {
            if let Some((r, left)) = crest(cr, far, age - e as f32 * ECHO_GAP) {
                let half = body_r * (0.45 + 0.4 * (1.0 - left));
                lights.push(Light::ring(c, r, half, HEAL_CYAN, 2.2 * left.powf(1.2) * 0.45f32.powi(e as i32) * (0.5 + 0.5 * share)));
            }
        }
    }
    for &(k, at, share, held) in &healers {
        let swell = match held.and_then(|(i, d)| beats.iter().find(|b| b.0 == i).map(|b| (b, d))) {
            Some((&(_, _, cr, far, _), d)) => crest(cr, far, age).map_or(0.0, |(r, left)| {
                let x = (d - r) / (0.9 * body_r);
                (-x * x).exp() * left.max(0.5)
            }),
            None => (-age / 0.25).exp(),
        };
        let colour = if held.is_some() { HEAL_CYAN } else { HEAL_MINT };
        // A disc of light (a ring light of radius 0), so it glows a little
        // of itself as the ripple does and reaches past the figure's edge.
        lights.push(Light::ring(at, 0.0, 2.2 * body_r, colour, (0.3 + 0.5 * share) * (0.5 + 1.3 * swell)));
        tint[k] = 0.85 * swell * share.max(0.4);
    }
    tint
}
