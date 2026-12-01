//! **Keep distance** (`Plan::edge`, 2026-11-30, the owner's notes on the
//! bot's films of steps 10 to 12: "The biggest issue is that they don't
//! try at all to keep distance from the slime ... they just running right
//! through the middle of the slime, which causes them to slowly lose
//! health through the run and makes it easy to get surrounded and
//! killed"). Until this every walk the bot ordered (`Order::Clear` on a
//! crystal, `Order::Move` home) went the game's way, the shortest walk on
//! ground, through any slime on it.
//!
//! After the plan's turn, the controlled squad's walk is re-planned on
//! the slime grid (`Sense`, a square of 4 dish cells a scale): the cheapest
//! route on standable ground where slime costs a lot and ground within
//! `edge` of the squad's range of slime costs more the closer it is. The
//! squad walks that route a stretch at a time and stops where it first
//! comes within `edge` of a range of slime, so it shoots the slime from
//! its edge and walks on as the slime dies: it clears ground and moves
//! forward, which the films lacked. Standing inside that distance, it
//! first walks to the nearest ground outside it.
//!
//! A walk that never comes near slime is left as the plan ordered it.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Walkers a square holds to count as slime here (the aim's floor).
const SLIME: u32 = 8;
/// A walk ordered this close is left alone (a share of range).
const NEAR: f32 = 0.6;
/// The most of the route one order walks (a share of range), so the next
/// turn re-plans on the slime as it is then.
const STRETCH: f32 = 2.0;

/// The re-planned walk's turn (`Plan::edge`): re-orders the controlled
/// squad when its walk would take it within `edge` of a range of slime.
/// Gives what it did, for the debug line.
pub(super) fn turn(g: &mut Game<GpuWorld>, edge: f32) -> Option<&'static str> {
    let q = g.active?;
    let m = g.middle(q)?;
    let members = g.members(q);
    let k0 = *members.first()?;
    let to = match g.soldiers[k0].order {
        Order::Clear(x, y) | Order::Move(x, y) | Order::Fight(x, y) => (x, y),
        _ => return None,
    };
    let range = g.gun_range(q) * g.world.scale();
    let sense = Sense::of(g);
    let t0 = std::time::Instant::now();
    let wp = plan(g, &sense, m, to, range, edge);
    if std::env::var_os("EDGE_MS").is_some() {
        eprintln!("EDGE_MS {:.2} cells {}", t0.elapsed().as_secs_f64() * 1e3, sense.grid.len());
    }
    let wp = wp?;
    let o = Order::Move(wp.0 .0, wp.0 .1);
    if !members.iter().all(|&k| g.soldiers[k].order == o) {
        g.apply(Cmd::SquadOrder(q as u8, o));
    }
    Some(wp.1)
}

/// Where the squad at `m` walks next on its way to `to`, and why, or None
/// to leave the walk as ordered.
fn plan(g: &Game<GpuWorld>, s: &Sense, m: (f32, f32), to: (f32, f32), range: f32, edge: f32) -> Option<((f32, f32), &'static str)> {
    if dist(m, to) < NEAR * range || s.grid.is_empty() {
        return None;
    }
    let gw = s.gw;
    let gh = s.grid.len() / gw;
    let bin = s.bin as f32;
    let cell = |p: (f32, f32)| -> Option<usize> {
        let (x, y) = ((p.0 / bin).floor(), (p.1 / bin).floor());
        (x >= 0.0 && y >= 0.0 && (x as usize) < gw && (y as usize) < gh).then(|| y as usize * gw + x as usize)
    };
    let (start, goal) = (cell(m)?, cell(to)?);
    // Ground: a square any of whose five points a soldier may stand on,
    // read again only when a wall stood or fell or the grid changed size
    // (every turn, it cost seconds a game second on a step 12 planet).
    let key = (g.walls, s.grid.len(), s.bin);
    let open: std::rc::Rc<Vec<bool>> = OPEN.with_borrow_mut(|o| {
        if o.as_ref().is_none_or(|(k, _)| *k != key) {
            let v: Vec<bool> = (0..s.grid.len())
                .map(|i| {
                    let c = s.centre(i);
                    let h = 0.3 * bin;
                    [(0.0, 0.0), (-h, -h), (h, -h), (-h, h), (h, h)].iter().any(|d| g.standable(c.0 + d.0, c.1 + d.1))
                })
                .collect();
            *o = Some((key, std::rc::Rc::new(v)));
        }
        o.as_ref().map(|(_, v)| v.clone()).unwrap_or_default()
    });
    // Squares from the nearest slime square (8-way, over any ground).
    let slime: Vec<bool> = s.grid.iter().map(|&c| c >= SLIME).collect();
    let mut clear = vec![u32::MAX; s.grid.len()];
    let mut queue = std::collections::VecDeque::new();
    for (i, _) in slime.iter().enumerate().filter(|(_, &on)| on) {
        clear[i] = 0;
        queue.push_back(i);
    }
    while let Some(i) = queue.pop_front() {
        for j in around(i, gw, gh) {
            if clear[j] == u32::MAX {
                clear[j] = clear[i] + 1;
                queue.push_back(j);
            }
        }
    }
    let keep = (edge * range / bin).max(1.0);
    let near = |i: usize| (clear[i] as f32) < keep;
    // Standing too close: out first, to the nearest ground outside it.
    if near(start) {
        let mut seen = vec![false; s.grid.len()];
        let mut queue = std::collections::VecDeque::from([start]);
        seen[start] = true;
        while let Some(i) = queue.pop_front() {
            if !near(i) {
                return Some((s.centre(i), "out of the slime's reach"));
            }
            for j in around(i, gw, gh) {
                if open[j] && !seen[j] {
                    seen[j] = true;
                    queue.push_back(j);
                }
            }
        }
        return None;
    }
    // The cheapest walk from the goal back (Dijkstra), slime dear and its
    // reach dearer the closer.
    let cost = |i: usize| -> u32 {
        let mut c = 10;
        if slime[i] {
            c += 400;
        }
        if near(i) {
            c += (40.0 * (keep - clear[i] as f32)) as u32;
        }
        c
    };
    let mut d = vec![u32::MAX; s.grid.len()];
    let mut heap = BinaryHeap::new();
    d[goal] = 0;
    heap.push(Reverse((0u32, goal)));
    while let Some(Reverse((di, i))) = heap.pop() {
        if di > d[i] || i == start {
            if i == start {
                break;
            }
            continue;
        }
        for j in around(i, gw, gh).filter(|&j| open[j] || j == start) {
            let diag = i % gw != j % gw && i / gw != j / gw;
            let step = cost(j) * if diag { 14 } else { 10 } / 10;
            let nd = di.saturating_add(step);
            if nd < d[j] {
                d[j] = nd;
                heap.push(Reverse((nd, j)));
            }
        }
    }
    if d[start] == u32::MAX {
        return None;
    }
    // Down the walk from the squad: stop short of the slime's reach, else
    // a stretch along.
    let most = (STRETCH * range / bin).max(2.0) as usize;
    let (mut at, mut path) = (start, vec![start]);
    while at != goal && path.len() <= most {
        let next = around(at, gw, gh).filter(|&j| d[j] < d[at]).min_by_key(|&j| d[j])?;
        if near(next) {
            if at == start {
                return Some((m, "at the slime's edge, shooting"));
            }
            return Some((s.centre(at), "to the slime's edge"));
        }
        path.push(next);
        at = next;
    }
    // No slime's reach on this stretch: leave the walk as ordered unless
    // the straight walk would cross it.
    let steps = (dist(m, to) / (0.5 * bin)).ceil() as usize;
    let straight_near = (1..steps.min(4 * most)).any(|k| {
        let f = k as f32 / steps as f32;
        cell((m.0 + f * (to.0 - m.0), m.1 + f * (to.1 - m.1))).is_some_and(near)
    });
    straight_near.then(|| (s.centre(at), "round the slime"))
}

/// The ground squares with the walls count and grid they were read for.
type Ground = Option<((u32, usize, usize), std::rc::Rc<Vec<bool>>)>;

thread_local! {
    /// The ground squares (`plan`), with the walls count and grid they
    /// were read for.
    static OPEN: std::cell::RefCell<Ground> = const { std::cell::RefCell::new(None) };
}

/// The eight squares around square `i`.
fn around(i: usize, gw: usize, gh: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % gw) as isize, (i / gw) as isize);
    [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)].into_iter().filter_map(move |(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        (nx >= 0 && ny >= 0 && (nx as usize) < gw && (ny as usize) < gh).then(|| ny as usize * gw + nx as usize)
    })
}
