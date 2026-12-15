//! Squads in the caves (owner 2026-12-12 06:12Z: "improve pathfinding
//! smoothness, wasd smoothness, soldiers getting in the way of eachother in
//! the cave levels"). The probe walks a squad from cave to cave on the cave
//! planet he played (run 1797050681, step 6 Hard, `planet:7:...`), sent and
//! steered, and measures its pace against the shortest walk, how long its
//! tail takes to come in, how packed it walks and how often it turns into a
//! column and back (`Game::funnel`).

use super::*;

/// The cave planet Scott played on 2026-12-12 05:51Z.
const CAVE: &str = "planet:7:1967413926032887418";

/// One leg's numbers.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Leg {
    /// The shortest walk's seconds at a soldier's speed over the seconds the
    /// squad's middle took to come within `NEAR` dish cells of the goal.
    pub pace: f32,
    /// Seconds from then until 90% of its members are within the squad's
    /// own width of the goal.
    pub tail: f32,
    /// Mean pairs of members closer than half a gap, per member, while it
    /// walks.
    pub packed: f32,
    /// Times it went into a column or out of one.
    pub flips: u32,
    /// Share of member-steps walking under a quarter of a soldier's speed
    /// while their squad walks and they are not yet in.
    pub stalled: f32,
    /// Share of member-steps walking away from the goal (by the walking
    /// map) faster than a quarter of a soldier's speed.
    pub back: f32,
    /// Whether the middle came in at all.
    pub done: bool,
    /// Shares of its steps walking: in a column; its anchor under half its
    /// pace (waiting on its members).
    pub col: f32,
    pub wait: f32,
    /// The leg's shortest walk, seconds at a soldier's speed.
    pub ideal: f32,
    /// Share of member-steps, walking over a quarter of full speed both
    /// steps, whose way turned more than 45 degrees from the step before
    /// (jerky walking).
    pub turns: f32,
}

/// Dish cells from the goal that count as arrived.
const NEAR: f32 = 8.0;

/// Walks `n` soldiers over `legs` legs of 40 to 110 dish cells of walk
/// each, between open points the walking map reaches, sent (`steer` false)
/// or steered toward a point `AHEAD` dish cells down the shortest way,
/// re-aimed every quarter second (a player holding the keys well).
pub(super) fn cave_legs(map: &str, seed: u64, n: usize, legs: usize, steer: bool) -> Vec<Leg> {
    const AHEAD: f32 = 14.0;
    let (_, m) = crate::mould::levelgen::spec(map, 1).unwrap().unwrap();
    let mut g = super::move_tests::move_game(&m, seed, n);
    if let Some(v) = std::env::var("CAVE_CPACE").ok().and_then(|v| v.parse().ok()) {
        g.rules.column_pace = v;
    }
    let sc = g.s();
    let (w, h) = g.world.size();
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let full = g.rules.speed * sc * dt;
    let gap = g.gap() * sc;
    let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let cell = |p: (f32, f32)| (p.1.max(0.0) as usize).min(h - 1) * w + (p.0.max(0.0) as usize).min(w - 1);
    let mut out = Vec::new();
    // `CAVE_DUMP=FILE` with `CAVE_DUMP_LEG=I` (0 first): that leg's walk,
    // every third step, for pictures; `FILE.pgm` the standable ground.
    let dump_leg: Option<usize> = std::env::var("CAVE_DUMP_LEG").ok().and_then(|v| v.parse().ok()).filter(|_| steer == std::env::var_os("CAVE_DUMP_STEER").is_some());
    let mut dump = String::new();
    // The goals, fixed by the seed alone (paired across arms): each 40 to
    // 110 dish cells of walk on from the last, the first from the landing.
    let open = g.standable_cells();
    let mut goals: Vec<usize> = Vec::new();
    let mut last = cell(g.middle(0).unwrap());
    for _ in 0..legs {
        let from = super::paths::distance_map(w, h, last, |i| open[i]);
        // 5 a side step (`distance_map`).
        let (lo, hi) = ((40.0 * sc * 5.0) as u32, (110.0 * sc * 5.0) as u32);
        let pick: Vec<usize> = (0..w * h).filter(|&i| from[i] >= lo && from[i] <= hi && open[i]).collect();
        if pick.is_empty() {
            break;
        }
        last = pick[(next() % pick.len() as u64) as usize];
        goals.push(last);
    }
    for (li, &gc) in goals.iter().enumerate() {
        let open = g.standable_cells();
        let Some(mid) = g.middle(0) else { break };
        let from = super::paths::distance_map(w, h, cell(mid), |i| open[i]);
        let goal = ((gc % w) as f32 + 0.5, (gc / w) as f32 + 0.5);
        let to_goal = super::paths::distance_map(w, h, gc, |i| open[i]);
        if from[gc] == u32::MAX {
            continue;
        }
        let ideal = from[gc] as f32 / 5.0 / (g.rules.speed * sc);
        let mem = g.members(0);
        let width = g.formation_width(0) * sc / 2.0 + NEAR * sc;
        if !steer {
            g.apply(Cmd::SquadOrder(0, Order::Move(goal.0, goal.1)));
        }
        let mut leg = Leg::default();
        let (mut t, mut arrived) = (0.0f32, None::<f32>);
        let (mut was_col, mut steps, mut packed) = (g.columns[0].on, 0usize, 0.0f32);
        let (mut stalled, mut back, mut cnt) = (0usize, 0usize, 0usize);
        let mut prev: Vec<(f32, f32)> = mem.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect();
        let (mut colsteps, mut waits) = (0usize, 0usize);
        let (mut turns, mut tcnt) = (0usize, 0usize);
        let mut vel: Vec<(f32, f32)> = vec![(0.0, 0.0); prev.len()];
        let mut anchor = g.squads[0].anchor;
        let limit = (ideal * 4.0).max(30.0);
        while t < limit {
            let m0 = g.middle(0).unwrap_or(mid);
            if steer && arrived.is_none() && (steps % ((0.25 / dt).round().max(1.0) as usize) == 0) {
                // The way AHEAD dish cells down the shortest walk.
                let pts = g.route_on(&to_goal, goal, m0, goal);
                let mut left = AHEAD * sc;
                let mut aim = goal;
                for wv in pts.windows(2) {
                    let l = (wv[1].0 - wv[0].0).hypot(wv[1].1 - wv[0].1);
                    if l >= left {
                        let f = left / l.max(1e-6);
                        aim = (wv[0].0 + (wv[1].0 - wv[0].0) * f, wv[0].1 + (wv[1].1 - wv[0].1) * f);
                        break;
                    }
                    left -= l;
                }
                let d = (aim.0 - m0.0, aim.1 - m0.1);
                let l = d.0.hypot(d.1).max(1e-6);
                g.apply(Cmd::Steer(0, (d.0 / l, d.1 / l)));
            }
            g.step();
            t += dt;
            steps += 1;
            let col = g.columns[0].on;
            if arrived.is_none() {
                colsteps += col as usize;
                let a1 = g.squads[0].anchor;
                if let (Some(x), Some(y)) = (anchor, a1) {
                    waits += ((y.0 - x.0).hypot(y.1 - x.1) < 0.5 * super::squads::PACE * full) as usize;
                }
                anchor = a1;
            }
            leg.flips += (col != was_col) as u32;
            was_col = col;
            let now: Vec<(f32, f32)> = mem.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).filter(|p| p.0.is_finite()).collect();
            if now.len() != prev.len() {
                prev = now.clone();
                continue;
            }
            let m1 = g.middle(0).unwrap_or(m0);
            if arrived.is_none() {
                let mut pairs = 0;
                for i in 0..now.len() {
                    for j in i + 1..now.len() {
                        pairs += ((now[i].0 - now[j].0).hypot(now[i].1 - now[j].1) < 0.5 * gap) as usize;
                    }
                }
                packed += pairs as f32 / now.len().max(1) as f32;
                for (i, (a, b)) in prev.iter().zip(&now).enumerate() {
                    let v = (b.0 - a.0).hypot(b.1 - a.1);
                    let d = (b.0 - a.0, b.1 - a.1);
                    if let Some(o) = vel.get(i).copied() {
                        let vo = o.0.hypot(o.1);
                        if v > 0.25 * full && vo > 0.25 * full {
                            tcnt += 1;
                            turns += ((d.0 * o.0 + d.1 * o.1) / (v * vo) < std::f32::consts::FRAC_1_SQRT_2) as usize;
                        }
                    }
                    if i < vel.len() {
                        vel[i] = d;
                    }
                    let far = (b.0 - goal.0).hypot(b.1 - goal.1) > width;
                    if far {
                        cnt += 1;
                        stalled += (v < 0.25 * full) as usize;
                        let (da, db) = (to_goal[cell(*a)], to_goal[cell(*b)]);
                        back += (da != u32::MAX && db != u32::MAX && db > da && v > 0.25 * full) as usize;
                    }
                }
            }
            if dump_leg == Some(li) && steps % 3 == 0 {
                let a = g.squads[0].anchor.unwrap_or((f32::NAN, f32::NAN));
                dump += &format!("a,{t:.2},{:.1},{:.1},{},{:.1},{:.1}\n", a.0, a.1, col as u8, goal.0, goal.1);
                for (k, p) in now.iter().enumerate() {
                    dump += &format!("s,{t:.2},{k},{:.1},{:.1}\n", p.0, p.1);
                }
            }
            prev = now.clone();
            if arrived.is_none() && (m1.0 - goal.0).hypot(m1.1 - goal.1) < NEAR * sc {
                arrived = Some(t);
                leg.packed = packed / steps.max(1) as f32;
                leg.col = colsteps as f32 / steps.max(1) as f32;
                leg.wait = waits as f32 / steps.max(1) as f32;
                if steer {
                    g.apply(Cmd::Steer(0, (0.0, 0.0)));
                    g.apply(Cmd::SquadOrder(0, Order::Move(goal.0, goal.1)));
                }
            }
            if let Some(a) = arrived {
                let inn = now.iter().filter(|p| (p.0 - goal.0).hypot(p.1 - goal.1) < width).count();
                if inn * 10 >= now.len() * 9 {
                    leg.tail = t - a;
                    break;
                }
            }
        }
        if steer && arrived.is_none() {
            g.apply(Cmd::Steer(0, (0.0, 0.0)));
        }
        leg.done = arrived.is_some();
        leg.ideal = ideal;
        if std::env::var_os("CAVE_V").is_some() {
            println!("  leg n={n} steer={steer} ideal {ideal:.1}s took {:.1}s tail {:.1}s col {:.2} wait {:.2} flips {} stalled {:.3}", arrived.unwrap_or(-1.0), if arrived.is_some() && leg.tail == 0.0 { -1.0 } else { leg.tail }, leg.col, leg.wait, leg.flips, stalled as f32 / cnt.max(1) as f32);
        }
        leg.pace = arrived.map_or(0.0, |a| ideal / a.max(1e-3));
        if let Some(a) = arrived.filter(|_| leg.tail == 0.0) {
            leg.tail = limit - a;
        }
        leg.stalled = stalled as f32 / cnt.max(1) as f32;
        leg.turns = turns as f32 / tcnt.max(1) as f32;
        leg.back = back as f32 / cnt.max(1) as f32;
        out.push(leg);
        if dump_leg == Some(li) {
            let f = std::env::var("CAVE_DUMP").unwrap();
            std::fs::write(&f, &dump).unwrap();
            let mut pgm = format!("P5 {w} {h} 255\n").into_bytes();
            pgm.extend(open.iter().map(|&o| if o { 200u8 } else { 40 }));
            std::fs::write(format!("{f}.pgm"), pgm).unwrap();
        }
        // Settle before the next leg.
        for _ in 0..(2.0 / dt) as usize {
            g.step();
        }
    }
    out
}

/// `CAVE_N` (sizes, default 12,24,48,72), `CAVE_LEGS` (6), `CAVE_SEEDS`
/// (2), `CAVE_MAP`: the cave probe's numbers, sent and steered.
#[test]
#[ignore]
fn probe_cave() {
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.to_string());
    let sizes: Vec<usize> = env("CAVE_N", "12,24,48,72").split(',').map(|v| v.parse().unwrap()).collect();
    let legs: usize = env("CAVE_LEGS", "6").parse().unwrap();
    let seeds: u64 = env("CAVE_SEEDS", "2").parse().unwrap();
    let map = env("CAVE_MAP", CAVE);
    for steer in [false, true] {
        for &n in &sizes {
            let mut all = Vec::new();
            for s in 1..=seeds {
                all.extend(cave_legs(&map, s, n, legs, steer));
            }
            let k = all.len().max(1) as f32;
            let done = all.iter().filter(|l| l.done).count();
            let mean = |f: fn(&Leg) -> f32| all.iter().map(f).sum::<f32>() / k;
            println!(
                "cave {} n={n:3} legs {}/{} pace {:.2} tail {:.1}s packed {:.2} flips {:.1} stalled {:.3} back {:.3} col {:.2} wait {:.2} turns {:.3}",
                if steer { "steer" } else { "sent " },
                done,
                all.len(),
                mean(|l| l.pace),
                mean(|l| l.tail),
                mean(|l| l.packed),
                mean(|l| l.flips as f32),
                mean(|l| l.stalled),
                mean(|l| l.back),
                mean(|l| l.col),
                mean(|l| l.wait),
                mean(|l| l.turns),
            );
        }
    }
}

/// **A column walks at a soldier's pace** (owner 2026-12-12 06:12Z, the
/// caves). Squad 0's 24 soldiers sent through a door 4 dish cells wide and
/// 60 long, a cave's tunnel: they file through one or two abreast. With
/// the funnelling anchor at the open-ground `squads::PACE` (3/4 of a
/// soldier's speed) the file moved at that pace, so a squad took a third
/// longer through every tunnel than its soldiers could walk it; at
/// `Rules::column_pace` 1, all are through sooner, and no worse knotted.
#[test]
fn a_column_walks_a_long_tunnel_at_a_soldiers_pace() {
    for seed in 1..=2 {
        let mut over = [f32::MAX; 2];
        let mut worst = [0usize; 2];
        for (i, pace) in [super::squads::PACE, 1.0].into_iter().enumerate() {
            let m = super::narrow_tests::door_map(4.0, 60.0, 114.0);
            let mut g = super::narrow_tests::gap_game(&m, seed, 24);
            g.rules.column_pace = pace;
            let sc = g.s();
            let tr = super::narrow_tests::cross(&mut g, (200.0 * sc, 114.0 * sc), 30.0);
            worst[i] = super::narrow_tests::crowd(&tr, g.gap() * sc);
            over[i] = tr.iter().find(|(_, p)| p.iter().all(|q| q.0 > 180.0 * sc)).map_or(f32::MAX, |t| t.0);
        }
        eprintln!("tunnel seed {seed}: through at {over:?} s, worst knot {worst:?} (pace 0.75, 1)");
        assert!(over[1] < 30.0, "seed {seed}: through at {over:?} (pace 0.75, 1)");
        assert!(over[1] < 0.92 * over[0], "seed {seed}: through at {over:?} s (pace 0.75, 1)");
        assert!(worst[1] <= worst[0] + 1, "seed {seed}: worst knot {worst:?} (pace 0.75, 1)");
    }
}
