//! **The squad's view for level 3** (12-01, the choice hierarchy,
//! `research/bot-choices-2026-12-01/choices.md`): what a learned mover sees
//! each second, and what a move drill's branch is scored from.
//!
//! Level 3 picks one of the obs grid's 49 cells round the squad (or carries
//! on) each second, so its view is egocentric and in the same squares as
//! `think::grid` (half a gun range each, 7 across): the slime now and one
//! and two seconds ago (so a surge, a gather or the slime dying shows as a
//! change), which squares are walkable ground, and the squad's own state
//! (health, bites, the order it is on and where that order points). It is
//! the squad's surroundings only, never the whole map: the owner plays from
//! one screen, and a view he could not have had would make his moves (the
//! per-second play log, `playlog.rs`'s `near` lines) the wrong teacher.
//!
//! The history is kept in the bot's memory (`Memory::view`), so a league
//! save carries it and a branch starts with the same three seconds.

use super::think::{grid, CELL, GRID};
use super::*;

/// Seconds of slime grid kept: now, one and two seconds ago.
pub(super) const HIST: usize = 3;

/// Each second, after the plan's turn: the main squad's slime grid into the
/// memory's history (newest first).
pub(super) fn remember(g: &Game<GpuWorld>, mm: &mut Memory, sense: &Sense) {
    let Some(q) = g.active else { return };
    let Some(m) = g.middle(q) else { return };
    let range = g.gun_range(q) * g.world.scale();
    let now = grid(sense, range, m);
    // A turn can come twice in a second (a load, a fresh plan): keep one
    // grid a second.
    let t = g.time().floor();
    if mm.view_t == Some(t) && !mm.view.is_empty() {
        mm.view[0] = now;
        return;
    }
    mm.view_t = Some(t);
    mm.view.insert(0, now);
    mm.view.truncate(HIST);
}

/// The columns of a view row.
pub(crate) fn header() -> String {
    let mut h: Vec<String> = Vec::new();
    for s in 0..HIST {
        for y in 0..GRID {
            for x in 0..GRID {
                h.push(format!("s{s}_{y}{x}"));
            }
        }
    }
    for y in 0..GRID {
        for x in 0..GRID {
            h.push(format!("open_{y}{x}"));
        }
    }
    for c in ["n", "hp", "hp_min", "bitten", "aiming", "order", "to_x", "to_y", "posture"] {
        h.push(c.to_string());
    }
    h.join(",")
}

/// The order kinds, in the order a view row numbers them.
fn order_kind(o: &Order) -> (u32, Option<(f32, f32)>) {
    match *o {
        Order::Hold => (0, None),
        Order::Move(x, y) => (1, Some((x, y))),
        Order::Clear(x, y) => (2, Some((x, y))),
        Order::Fight(x, y) => (3, Some((x, y))),
        Order::Build(_) => (4, None),
        Order::Guard(x, y) => (5, Some((x, y))),
        Order::Attack => (6, None),
        _ => (7, None),
    }
}

/// The main squad's view now, as a row of `header`'s columns; `None` with
/// no squad. The drills print it (`branch-view`) and the mover reads it
/// (`strat/mover.rs`), so both see the same numbers.
pub(crate) fn row(g: &Game<GpuWorld>) -> Option<String> {
    let v = values(g)?;
    let k = HIST * GRID * GRID + GRID * GRID;
    let mut out: Vec<String> = v[..k].iter().map(|x| x.to_string()).collect();
    out.push(v[k].to_string());
    out.extend(v[k + 1..k + 5].iter().map(|x| format!("{x:.3}")));
    out.push(v[k + 5].to_string());
    out.extend(v[k + 6..k + 8].iter().map(|x| format!("{x:.2}")));
    out.push(v[k + 8].to_string());
    Some(out.join(","))
}

/// `row`'s values. Slime squares missing from the history (the game's
/// first two seconds) repeat the oldest one kept.
pub(crate) fn values(g: &Game<GpuWorld>) -> Option<Vec<f32>> {
    let q = g.active?;
    let m = g.middle(q)?;
    let range = g.gun_range(q) * g.world.scale();
    let members = g.members(q);
    if members.is_empty() {
        return None;
    }
    let (hist, posture) = MEM.with_borrow(|mm| (mm.view.clone(), mm.mind.posture));
    let mut v: Vec<f32> = Vec::with_capacity(HIST * GRID * GRID + GRID * GRID + 9);
    let last = hist.last().cloned().unwrap_or_else(|| vec![0; GRID * GRID]);
    for s in 0..HIST {
        let gr = hist.get(s).unwrap_or(&last);
        v.extend(gr.iter().map(|&c| c as f32));
    }
    let cell = CELL * range;
    let half = (GRID as f32 - 1.0) / 2.0;
    for y in 0..GRID {
        for x in 0..GRID {
            let at = (m.0 + (x as f32 - half) * cell, m.1 + (y as f32 - half) * cell);
            v.push(if g.ground(at.0, at.1) { 1.0 } else { 0.0 });
        }
    }
    let n = members.len() as f32;
    let full = g.rules.hp.max(1.0);
    let hp: Vec<f32> = members.iter().map(|&k| g.soldiers[k].hp / full).collect();
    let bitten = members.iter().filter(|&&k| g.soldiers[k].touching > 0).count() as f32 / n;
    let aiming = members.iter().filter(|&&k| g.soldiers[k].aim.is_some()).count() as f32 / n;
    let (kind, to) = order_kind(&g.soldiers[members[0]].order);
    let to = to.map_or((0.0, 0.0), |p| (((p.0 - m.0) / cell).clamp(-6.0, 6.0), ((p.1 - m.1) / cell).clamp(-6.0, 6.0)));
    let posture = think::Posture::ALL.iter().position(|&x| x == posture).unwrap_or(0);
    v.push(n);
    v.push(hp.iter().sum::<f32>() / n);
    v.push(hp.iter().copied().fold(f32::MAX, f32::min));
    v.push(bitten);
    v.push(aiming);
    v.push(kind as f32);
    v.push(to.0);
    v.push(to.1);
    v.push(posture as f32);
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_has_a_column_for_every_value() {
        let h = header();
        assert_eq!(h.split(',').count(), HIST * GRID * GRID + GRID * GRID + 9);
        assert!(h.starts_with("s0_00,") && h.contains(",s2_66,open_00,") && h.ends_with(",to_y,posture"));
    }
}
