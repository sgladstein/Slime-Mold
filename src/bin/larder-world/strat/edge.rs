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
use std::f32::consts::SQRT_2;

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
    let open = ground(g, s);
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

/// Ground: the squares any of whose five points a soldier may stand on,
/// read again only when a wall stood or fell or the grid changed size
/// (every turn, it cost seconds a game second on a step 12 planet).
fn ground(g: &Game<GpuWorld>, s: &Sense) -> std::rc::Rc<Vec<bool>> {
    let bin = s.bin as f32;
    let key = (g.walls, s.grid.len(), s.bin);
    OPEN.with_borrow_mut(|o| {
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
    })
}

/// The flee map's window round the squad, in ranges (`flee`).
const FLEE_WINDOW: f32 = 3.0;

/// **The flee map** (`Plan::flee`, 12-03, the RTS research's second idea,
/// Brogue's safety map). Kiting steered straight away from the middle of
/// the slime in reach (`between`), which walks a squad into rock, water or
/// a corner with the slime behind it. Here, in a window of [`FLEE_WINDOW`]
/// ranges round the squad: the walking distance on ground from the
/// nearest slime square (8-way, a diagonal 1.41), times minus `k`, then
/// relaxed once more as a walk (a square is worth at most its
/// neighbour's plus the step to it), so low ground is not just far from
/// slime now but leads somewhere with room to keep going: a dead end's
/// far wall is only as low as the way out lets it be. Brogue's `k` is 1.2
/// (above 1, a square past the slime can be lower than one behind the
/// squad, so the squad slips round the slime's side where the way back is
/// shut, without walking through it). Gives the unit step toward the
/// lowest square next to the squad's, None when no slime is in the window
/// or no neighbour is lower.
pub(super) fn flee(g: &Game<GpuWorld>, s: &Sense, m: (f32, f32), range: f32, k: f32) -> Option<(f32, f32)> {
    if s.grid.is_empty() || s.gw == 0 || k.is_nan() || k <= 0.0 {
        return None;
    }
    let gw = s.gw as isize;
    let gh = (s.grid.len() / s.gw) as isize;
    let bin = s.bin as f32;
    let (mx, my) = ((m.0 / bin).floor() as isize, (m.1 / bin).floor() as isize);
    if mx < 0 || my < 0 || mx >= gw || my >= gh {
        return None;
    }
    let r = (FLEE_WINDOW * range / bin).ceil().max(2.0) as isize;
    let (x0, y0, x1, y1) = ((mx - r).max(0), (my - r).max(0), (mx + r).min(gw - 1), (my + r).min(gh - 1));
    let (ww, wh) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
    let open = ground(g, s);
    let whole = |l: usize| ((y0 + (l / ww) as isize) * gw + x0 + (l % ww) as isize) as usize;
    let slime: Vec<bool> = (0..ww * wh).map(|l| s.grid[whole(l)] >= SLIME).collect();
    let ground: Vec<bool> = (0..ww * wh).map(|l| open[whole(l)]).collect();
    let here = ((my - y0) as usize) * ww + (mx - x0) as usize;
    let best = flee_step(&slime, &ground, ww, wh, k, here)?;
    let to = s.centre(whole(best));
    let len = dist(to, m).max(0.01);
    Some(((to.0 - m.0) / len, (to.1 - m.1) / len))
}

/// The square next to `here` lowest on the flee map of a `ww` x `wh`
/// window (`flee`), if lower than `here`'s own.
fn flee_step(slime: &[bool], ground: &[bool], ww: usize, wh: usize, k: f32, here: usize) -> Option<usize> {
    let f = flee_map(slime, ground, ww, wh, k)?;
    let (best, v) = steps(here, ww, wh).filter(|&(j, _)| f[j].is_finite()).map(|(j, _)| (j, f[j])).min_by(|a, b| a.1.total_cmp(&b.1))?;
    (v < f[here] - 1e-3).then_some(best)
}

/// The eight squares round `l` in a `ww` x `wh` window, each with its
/// step's length.
fn steps(l: usize, ww: usize, wh: usize) -> impl Iterator<Item = (usize, f32)> {
    let (x, y) = ((l % ww) as isize, (l / ww) as isize);
    [(-1, 0, 1.0), (1, 0, 1.0), (0, -1, 1.0), (0, 1, 1.0), (-1, -1, SQRT_2), (1, -1, SQRT_2), (-1, 1, SQRT_2), (1, 1, SQRT_2)].into_iter().filter_map(move |(dx, dy, c)| {
        let (nx, ny) = (x + dx, y + dy);
        (nx >= 0 && ny >= 0 && (nx as usize) < ww && (ny as usize) < wh).then_some((ny as usize * ww + nx as usize, c))
    })
}

/// The flee map itself (`flee`): None with no slime in the window.
fn flee_map(slime: &[bool], ground: &[bool], ww: usize, wh: usize, k: f32) -> Option<Vec<f32>> {
    // Keys for the heap: a value in sixty-fourths of a square, shifted
    // above zero by `base`.
    let key = |v: f32, base: f32| ((v + base) * 64.0).round().max(0.0) as u64;
    // Walking distance from slime.
    let n = ww * wh;
    let mut d = vec![f32::INFINITY; n];
    let mut heap = BinaryHeap::new();
    for l in (0..n).filter(|&l| slime[l]) {
        d[l] = 0.0;
        heap.push(Reverse((0u64, l)));
    }
    if heap.is_empty() {
        return None;
    }
    while let Some(Reverse((kv, l))) = heap.pop() {
        if kv > key(d[l], 0.0) {
            continue;
        }
        for (j, c) in steps(l, ww, wh) {
            if ground[j] && d[l] + c < d[j] {
                d[j] = d[l] + c;
                heap.push(Reverse((key(d[j], 0.0), j)));
            }
        }
    }
    // Minus k times it (ground no slime reaches is the farthest seen, plus
    // a square), relaxed as a walk round the slime, never through it: a
    // slime square is shut, as rock is.
    let far = d.iter().copied().filter(|x| x.is_finite()).fold(0.0f32, f32::max) + 1.0;
    let base = k * far + 1.0;
    let mut f: Vec<f32> = (0..n).map(|l| if ground[l] && !slime[l] { -k * d[l].min(far) } else { f32::INFINITY }).collect();
    let mut heap: BinaryHeap<_> = (0..n).filter(|&l| f[l].is_finite()).map(|l| Reverse((key(f[l], base), l))).collect();
    while let Some(Reverse((kv, l))) = heap.pop() {
        if kv > key(f[l], base) {
            continue;
        }
        for (j, c) in steps(l, ww, wh) {
            if f[j].is_finite() && f[l] + c < f[j] {
                f[j] = f[l] + c;
                heap.push(Reverse((key(f[j], base), j)));
            }
        }
    }
    Some(f)
}

/// **The front** (`Plan::front`, 11-30, the owner's notes on the films:
/// "They are not going to one area and killing off the slime and slowly
/// moving forward ... they are not trying to capture more crystals"; and
/// 22:28Z: flexible over static rules). The crystal to take next, of
/// `cands`, scored rather than taken by a fixed rule: its worth (log of
/// its charge), less the slime guarding it against what the squad can
/// take (`per` walkers a soldier), less the walk to it with slime on the
/// way costing as if 40 times as long (Dijkstra on the slime grid from the
/// squad), less its distance from what we hold (the pumps and home), so
/// the front grows outward from held ground instead of jumping. Each term
/// is in ranges, weighed by `w` (the weights a drill can tune later).
#[allow(clippy::too_many_arguments)]
pub(super) fn front_pick(g: &Game<GpuWorld>, s: &Sense, m: (f32, f32), range: f32, cands: &[usize], held: &[(f32, f32)], per: f32, w: [f32; 3]) -> Option<usize> {
    if s.grid.is_empty() || cands.is_empty() {
        return None;
    }
    let gw = s.gw;
    let gh = s.grid.len() / gw;
    let bin = s.bin as f32;
    let cell = |p: (f32, f32)| -> Option<usize> {
        let (x, y) = ((p.0 / bin).floor(), (p.1 / bin).floor());
        (x >= 0.0 && y >= 0.0 && (x as usize) < gw && (y as usize) < gh).then(|| y as usize * gw + x as usize)
    };
    let start = cell(m)?;
    let open = ground(g, s);
    let mut d = vec![u32::MAX; s.grid.len()];
    let mut heap = BinaryHeap::new();
    d[start] = 0;
    heap.push(Reverse((0u32, start)));
    while let Some(Reverse((di, i))) = heap.pop() {
        if di > d[i] {
            continue;
        }
        for j in around(i, gw, gh) {
            let diag = i % gw != j % gw && i / gw != j / gw;
            let c = if s.grid[j] >= SLIME { 400 } else { 10 };
            let nd = di.saturating_add(c * if diag { 14 } else { 10 } / 10);
            // A crystal's square is no ground (solid) but is a goal.
            if (open[j] || cands.iter().any(|&k| cell(g.world.crystals()[k].0) == Some(j))) && nd < d[j] {
                d[j] = nd;
                if open[j] {
                    heap.push(Reverse((nd, j)));
                }
            }
        }
    }
    let cs = g.world.crystals();
    let army = g.alive().max(1) as f32;
    let pick = cands
        .iter()
        .filter_map(|&c| {
            let at = cs[c].0;
            // The crystal's own square, else the best square round it.
            let walk = cell(at).map(|i| std::iter::once(i).chain(around(i, gw, gh)).map(|j| d[j]).min().unwrap_or(u32::MAX))?;
            if walk == u32::MAX {
                return None;
            }
            let walk = walk as f32 / 10.0 * bin / range;
            let guard = s.mass_near(at, g.world.crystal_r(c) + range) as f32 / (per * army);
            let from_held = held.iter().map(|&h| dist(h, at)).fold(f32::INFINITY, f32::min).min(dist(m, at)) / range;
            let worth = (1.0 + cs[c].1.max(0.0) / 10_000.0).ln();
            // The last pick keeps a little lead (`STICK`), so the squad
            // finishes one crystal before the next draws it off as it walks.
            let stick = if LAST.get() == Some(c) { STICK } else { 0.0 };
            Some((c, stick + worth - w[0] * guard - w[1] * walk / 4.0 - w[2] * from_held / 4.0))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0);
    LAST.set(pick);
    pick
}

/// The lead the front's last pick keeps over the others (log-worth units:
/// 0.3 is a crystal about a third richer).
const STICK: f32 = 0.3;

/// The ground squares with the walls count and grid they were read for.
type Ground = Option<((u32, usize, usize), std::rc::Rc<Vec<bool>>)>;

thread_local! {
    /// The front's last pick (`front_pick`).
    static LAST: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A squad in a corridor with slime behind it: straight on, the
    /// corridor ends two squares later; a door beside the squad opens on a
    /// wide room. Plain distance from slime goes on down the corridor (the
    /// next square is 4 from slime, the door 3.4); the flee map takes the
    /// door, because the room behind it leads farther.
    #[test]
    fn the_flee_map_leaves_a_dead_end_for_the_open_room() {
        let (ww, wh) = (18, 6);
        let at = |x: usize, y: usize| y * ww + x;
        let mut ground = vec![false; ww * wh];
        let mut slime = vec![false; ww * wh];
        for x in 0..=6 {
            ground[at(x, 5)] = true;
        }
        ground[at(4, 4)] = true;
        for y in 0..=3 {
            for x in 2..ww {
                ground[at(x, y)] = true;
            }
        }
        slime[at(0, 5)] = true;
        slime[at(1, 5)] = true;
        assert_eq!(flee_step(&slime, &ground, ww, wh, 1.2, at(4, 5)), Some(at(4, 4)));
        // No slime in the window: no step.
        assert_eq!(flee_step(&vec![false; ww * wh], &ground, ww, wh, 1.2, at(4, 5)), None);
    }

    /// On open ground with slime along one side, the squad steps straight
    /// away from it.
    #[test]
    fn the_flee_map_on_open_ground_steps_away() {
        let (ww, wh) = (10, 10);
        let ground = vec![true; ww * wh];
        let slime: Vec<bool> = (0..ww * wh).map(|l| l % ww == 0).collect();
        let step = flee_step(&slime, &ground, ww, wh, 1.2, 5 * ww + 5).expect("a step");
        assert_eq!(step % ww, 6);
    }
}
