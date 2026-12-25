//! **How a squad moves, measured** (squad movement rework, 2026-11-16;
//! owner: "It is still clunky overall"). Scripted moves on the CPU world,
//! every soldier's walk step by step, and the numbers that say what a
//! player sees as clunky: soldiers that stop and start, snap their way,
//! walk back when the squad stops, or pile up. `measure_moves` prints them
//! (ignored, run by hand); the tests below keep the rework's gains.

use super::narrow_tests::{door_map, gaps};
use super::*;
use crate::mould::big::BigDish;
use crate::mould::map;

/// `m`'s world at the window's scale (2), squad mode, `n` soldiers in
/// squad 0, settled for 2 s at the landing.
pub(super) fn move_game(m: &map::Map, seed: u64, n: usize) -> Game<BigDish> {
    let d = BigDish::with_map(race_params(seed, 2, 500), m);
    let on = |k: &str| std::env::var(k).map_or(true, |v| v != "0");
    let mut g = Game::new(d, Rules { squads: true, max_squad: n.max(40), steer: on("MOVE_STEER"), funnel: on("MOVE_FUNNEL"), ..Rules::default() }, seed);
    g.bank = 1e9;
    while g.alive() < n {
        assert!(g.apply(Cmd::Buy));
    }
    for _ in 0..2 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    g
}

/// A scripted move: at each time (game seconds from the start), a command.
pub(super) type Script = Vec<(f32, Cmd)>;

/// Every step: squad 0's members' positions and whether it moves as one
/// (steered or sent).
pub(super) struct Track {
    pub t: Vec<f32>,
    pub pos: Vec<Vec<(f32, f32)>>,
    pub moving: Vec<bool>,
    pub steer: Vec<(f32, f32)>,
    /// Steps a member's walk waited on a walking map being built.
    pub waits: usize,
    /// The slowest step's movement turn (squads, elbow room, walks), ms.
    pub worst_ms: f64,
    pub mean_ms: f64,
    pub p95_ms: f64,
}

pub(super) fn play(g: &mut Game<BigDish>, script: &Script, secs: f32) -> Track {
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let steps = (secs / dt) as usize;
    let mut tr = Track { t: Vec::new(), pos: Vec::new(), moving: Vec::new(), steer: Vec::new(), waits: 0, worst_ms: 0.0, mean_ms: 0.0, p95_ms: 0.0 };
    let mut next = set_scene(g, script);
    let m = g.members(0);
    let mut total = 0.0;
    let mut all = Vec::with_capacity(steps);
    for i in 0..steps {
        let t = i as f32 * dt;
        while next < script.len() && script[next].0 <= t + 1e-4 {
            g.apply(script[next].1);
            next += 1;
        }
        let (ms, _) = movement_cost(g, dt);
        tr.worst_ms = tr.worst_ms.max(ms);
        total += ms;
        all.push(ms);
        let w0 = g.map_waits;
        g.step();
        tr.waits += (g.map_waits - w0) as usize;
        tr.t.push(t + dt);
        tr.pos.push(m.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect());
        let sq = g.squads[0];
        tr.moving.push(sq.steer != (0.0, 0.0) || sq.dest.is_some());
        tr.steer.push(sq.steer);
    }
    tr.mean_ms = total / steps.max(1) as f64;
    all.sort_by(f64::total_cmp);
    tr.p95_ms = all.get(all.len() * 95 / 100).copied().unwrap_or(0.0);
    tr
}

/// Plays a script's commands before time 0 (they set the scene: a split,
/// a formation), unrecorded; the index of the first command at 0 or after.
pub(super) fn set_scene(g: &mut Game<BigDish>, script: &Script) -> usize {
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let mut next = 0;
    let mut t = script.first().map_or(0.0, |c| c.0.min(0.0));
    while t < -1e-4 {
        while next < script.len() && script[next].0 <= t + 1e-4 {
            g.apply(script[next].1);
            next += 1;
        }
        g.step();
        t += dt;
    }
    next
}

/// The movement part of a step, timed on a copy of the game's movers (the
/// real step runs it again): ms, and how many walks and anchor steps
/// waited on a walking map (`Game::map_waits`) in the real step. The
/// walking maps it asks for are taken back too, or the real step's
/// `pump_maps` starts them a step early and fewer walks wait (review,
/// 2026-11-16).
fn movement_cost(g: &mut Game<BigDish>, dt: f32) -> (f64, usize) {
    let asked = g.paths.asked.clone();
    let saved = (g.squads.clone(), g.columns.clone(), g.soldiers.clone(), g.ranks.clone(), g.ranked, g.map_waits);
    let t0 = std::time::Instant::now();
    g.set_solid(g.solid_now());
    g.squad_turn(dt);
    if g.rules.squads && g.rules.steer {
        g.steer_all(dt);
    } else {
        g.elbow_room(dt);
        for k in 0..g.soldiers.len() {
            if g.soldiers[k].alive {
                g.walk(k, dt);
            }
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let before;
    (g.squads, g.columns, g.soldiers, g.ranks, g.ranked, before) = saved;
    g.map_waits = before;
    g.paths.asked = asked;
    (ms, 0)
}

/// What a track says, over the steps it moves as one (`Track::moving`)
/// unless said otherwise.
#[derive(Debug, Default)]
pub(super) struct Feel {
    /// Share of soldier-steps a member barely moved (under a quarter of a
    /// full walk step) while its squad moved: stop-and-go.
    pub still: f32,
    /// Mean change of a member's step from the one before, in full walk
    /// steps: jerk (a smooth walk is near 0, a stop or a snap 1).
    pub jerk: f32,
    /// Mean turn of a walking member's heading step to step, degrees.
    pub turn: f32,
    /// The squad's middle's speed over a soldier's full speed.
    pub pace: f32,
    /// Root mean square distance of the members from the middle, dish cells.
    pub spread: f32,
    /// After the squad stopped moving as one: dish cells a member walked
    /// back against the last way it went, mean.
    pub back: f32,
    /// Seconds from the squad stopping to every member standing still.
    pub settle: f32,
    /// Seconds from the squad starting to move as one to its stopping, if
    /// it did (without it, `back` and `settle` read 0: it never stopped;
    /// review, 2026-11-16).
    pub arrive: Option<f32>,
    /// Seconds from the squad starting to move until its middle first
    /// walks at half a soldier's speed: how soon a key or a click shows.
    pub start: Option<f32>,
}

pub(super) fn feel(g: &Game<BigDish>, tr: &Track) -> Feel {
    let sc = g.s();
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let full = g.rules.speed * sc * dt;
    let n = tr.pos[0].len();
    let mut f = Feel::default();
    let (mut ss, mut sn, mut jn, mut tn, mut tc, mut pn, mut sp) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for i in 2..tr.pos.len() {
        if !tr.moving[i] || !tr.moving[i - 1] {
            continue;
        }
        let mid = |p: &[(f32, f32)]| {
            let (x, y) = p.iter().fold((0.0, 0.0), |a, q| (a.0 + q.0, a.1 + q.1));
            (x / n as f32, y / n as f32)
        };
        let (m0, m1) = (mid(&tr.pos[i - 1]), mid(&tr.pos[i]));
        f.pace += (m1.0 - m0.0).hypot(m1.1 - m0.1) / full;
        pn += 1.0;
        sp += (tr.pos[i].iter().map(|q| (q.0 - m1.0).powi(2) + (q.1 - m1.1).powi(2)).sum::<f32>() / n as f32).sqrt() / sc;
        for k in 0..n {
            let v0 = (tr.pos[i - 1][k].0 - tr.pos[i - 2][k].0, tr.pos[i - 1][k].1 - tr.pos[i - 2][k].1);
            let v1 = (tr.pos[i][k].0 - tr.pos[i - 1][k].0, tr.pos[i][k].1 - tr.pos[i - 1][k].1);
            let (l0, l1) = (v0.0.hypot(v0.1), v1.0.hypot(v1.1));
            ss += (l1 < 0.25 * full) as u32 as f32;
            sn += 1.0;
            f.jerk += (v1.0 - v0.0).hypot(v1.1 - v0.1) / full;
            jn += 1.0;
            if l0 > 0.25 * full && l1 > 0.25 * full {
                let c = ((v0.0 * v1.0 + v0.1 * v1.1) / (l0 * l1)).clamp(-1.0, 1.0);
                tc += c.acos().to_degrees();
                tn += 1.0;
            }
        }
    }
    // The first step moving as one, and the first its middle walks at half
    // a soldier's speed after it.
    let first = tr.moving.iter().position(|&m| m);
    if let Some(a) = first {
        let mid = |p: &[(f32, f32)]| {
            let (x, y) = p.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0, s.1 + q.1));
            (x / n as f32, y / n as f32)
        };
        f.start = (a.max(1)..tr.pos.len()).find(|&i| {
            let (m0, m1) = (mid(&tr.pos[i - 1]), mid(&tr.pos[i]));
            (m1.0 - m0.0).hypot(m1.1 - m0.1) >= 0.5 * full
        }).map(|i| (i - a) as f32 * dt);
    }
    f.still = ss / sn.max(1.0);
    f.jerk /= jn.max(1.0);
    f.turn = tc / tn.max(1.0);
    f.pace /= pn.max(1.0);
    f.spread = sp / pn.max(1.0);
    // The first stop after moving: walking back and settling.
    if let Some(stop) = (1..tr.moving.len()).find(|&i| tr.moving[i - 1] && !tr.moving[i] || tr.steer[i - 1] != (0.0, 0.0) && tr.steer[i] == (0.0, 0.0)) {
        let dir = {
            let a = &tr.pos[stop.saturating_sub(8)];
            let b = &tr.pos[stop];
            let (x, y) = a.iter().zip(b).fold((0.0, 0.0), |s, (p, q)| (s.0 + q.0 - p.0, s.1 + q.1 - p.1));
            let l = x.hypot(y).max(1e-6);
            (x / l, y / l)
        };
        let mut back = 0.0;
        for i in stop + 1..tr.pos.len() {
            for k in 0..n {
                let v = (tr.pos[i][k].0 - tr.pos[i - 1][k].0, tr.pos[i][k].1 - tr.pos[i - 1][k].1);
                back += (-(v.0 * dir.0 + v.1 * dir.1)).max(0.0);
            }
        }
        f.back = back / n as f32 / sc;
        let quiet = |i: usize| (0..n).all(|k| (tr.pos[i][k].0 - tr.pos[i - 1][k].0).hypot(tr.pos[i][k].1 - tr.pos[i - 1][k].1) < 0.05 * full);
        let last_busy = (stop + 1..tr.pos.len()).rev().find(|&i| !quiet(i)).unwrap_or(stop);
        f.settle = (last_busy - stop) as f32 * dt;
        f.arrive = first.map(|a| (stop - a) as f32 * dt);
    }
    f
}

/// A move measured: name, map, its script (from the game at the start, in
/// fine cells) and how long it runs, seconds.
pub(super) type Move = (&'static str, map::Map, Box<dyn Fn(&Game<BigDish>) -> Script>, f32);

/// The moves measured (`Move`). The
/// planets are run seed `seed`'s (the first measures had both seeds on run
/// seed 1's planets, one sample; review, 2026-11-16).
pub(super) fn moves(seed: u64) -> Vec<Move> {
    let open = door_map(0.0, 0.0, 0.0);
    let mut v: Vec<Move> = Vec::new();
    // WASD: east, then north (a quarter turn), then west (about turn),
    // then let go.
    v.push(("steer", open.clone(), Box::new(|_| vec![(0.0, Cmd::Steer(0, (1.0, 0.0))), (4.0, Cmd::Steer(0, (0.0, -1.0))), (7.0, Cmd::Steer(0, (-1.0, 0.0))), (10.0, Cmd::Steer(0, (0.0, 0.0)))]), 15.0));
    // A right click 50 cells off on open ground, as a blob, a wide blob
    // and a ring (line and wedge went 2026-11-23).
    for (name, shape, spread) in [("send", Formation::Blob, 0), ("wide", Formation::Blob, 4), ("ring", Formation::Ring, 0)] {
        v.push((name, open.clone(), Box::new(move |g| {
            let (sc, at) = (g.s(), g.middle(0).unwrap());
            vec![(-2.0, Cmd::Formation(0, shape, spread)), (0.0, Cmd::SquadOrder(0, Order::Move(at.0 + 50.0 * sc, at.1 + 10.0 * sc)))]
        }), 15.0));
    }
    // Sent 50 cells east, then after 3 s back where it began.
    v.push(("reverse", open.clone(), Box::new(|g| {
        let (sc, at) = (g.s(), g.middle(0).unwrap());
        vec![(0.0, Cmd::SquadOrder(0, Order::Move(at.0 + 50.0 * sc, at.1))), (3.0, Cmd::SquadOrder(0, Order::Move(at.0, at.1)))]
    }), 15.0));
    // Two squads through each other over the 8-cell bridge: the squad
    // splits, the half nearer the far bank crosses first (30 s, unrecorded),
    // then each is sent to the other's side. Squad 0 is measured.
    v.push(("cross", map::river(false, true), Box::new(|g| {
        let (sc, at) = (g.s(), g.middle(0).unwrap());
        let far = (175.0 * sc, 114.0 * sc);
        vec![(-30.0, Cmd::Split(0, far)), (-30.0, Cmd::SquadOrder(1, Order::Move(far.0, far.1))), (0.0, Cmd::SquadOrder(0, Order::Move(far.0, far.1))), (0.0, Cmd::SquadOrder(1, Order::Move(at.0, at.1)))]
    }), 30.0));
    for (name, m, goal) in gaps() {
        let name: &'static str = match name {
            "bridge8" => "bridge8",
            "door6long" => "door6long",
            _ => "door8slant",
        };
        v.push((name, m, Box::new(move |g| vec![(0.0, Cmd::SquadOrder(0, Order::Move(goal.0 * g.s(), goal.1 * g.s())))]), 22.0));
    }
    // A run's planets: sent from the landing to the crystal furthest from
    // it within 120 dish cells as the crow flies (the walk is longer),
    // round whatever rock is in the way; the first planet and the last
    // (6x the area, where walking maps cost most).
    for (name, depth) in [("planet1", 1u32), ("planet8", 8)] {
        v.push((name, crate::mould::levelgen::level(seed, depth), Box::new(far_crystal), 40.0));
    }
    v
}

/// A move order to the crystal furthest from squad 0 within 120 dish
/// cells, just off its rim.
fn far_crystal(g: &Game<BigDish>) -> Script {
    let (sc, at) = (g.s(), g.middle(0).unwrap());
    let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
    let c = g.world.crystals().into_iter().map(|c| c.0).filter(|&c| d(c) <= 120.0 * sc).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(at);
    vec![(0.0, Cmd::SquadOrder(0, Order::Move(c.0, c.1)))]
}

/// Prints the feel of every move for squads of `MOVE_NS` (default 12, 40,
/// 100, 200) on seeds 1-2: `MOVE=steer,send cargo test --release --lib
/// measure_moves -- --ignored --nocapture`.
#[test]
#[ignore]
fn measure_moves() {
    let pick = std::env::var("MOVE").ok();
    let ns: Vec<usize> = std::env::var("MOVE_NS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![12, 40, 100, 200]);
    let seeds: Vec<u64> = std::env::var("MOVE_SEEDS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![1, 2]);
    let names: Vec<&str> = moves(1).iter().map(|v| v.0).collect();
    for name in names {
        if pick.as_ref().is_some_and(|p| !p.split(',').any(|x| x == name)) {
            continue;
        }
        for &n in &ns {
            for &seed in &seeds {
                let (_, m, script, secs) = moves(seed).into_iter().find(|v| v.0 == name).unwrap();
                let mut g = move_game(&m, seed, n);
                let s = script(&g);
                let tr = play(&mut g, &s, secs);
                let f = feel(&g, &tr);
                println!(
                    "{name:>10} n={n:>3} seed={seed} still={:.2} jerk={:.2} turn={:>5.1} pace={:.2} spread={:>5.1} back={:>5.2} settle={:>4.1}s arrive={} start={} waits={} move ms mean={:.3} p95={:.2} worst={:.2}",
                    f.still,
                    f.jerk,
                    f.turn,
                    f.pace,
                    f.spread,
                    f.back,
                    f.settle,
                    f.arrive.map_or("never".into(), |a| format!("{a:>4.1}s")),
                    f.start.map_or("never".into(), |a| format!("{a:.2}s")),
                    tr.waits,
                    tr.mean_ms,
                    tr.p95_ms,
                    tr.worst_ms
                );
            }
        }
    }
}

/// Writes squad 0's walk for one move as CSV (t, k, x, y in dish cells) to
/// `$MOVE_CSV`, with the ground beside it (`.ground`), for plots:
/// `MOVE=steer MOVE_N=40`.
#[test]
#[ignore]
fn dump_move() {
    let which = std::env::var("MOVE").unwrap_or("steer".into());
    let n: usize = std::env::var("MOVE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let (_, m, script, secs) = moves(1).into_iter().find(|v| v.0 == which).unwrap();
    let mut g = move_game(&m, 1, n);
    let sc = g.s();
    let sl = script(&g);
    let tr = play(&mut g, &sl, secs);
    let mut s = String::from("t,k,x,y\n");
    for (t, p) in tr.t.iter().zip(&tr.pos) {
        for (k, q) in p.iter().enumerate() {
            s += &format!("{t:.3},{k},{:.2},{:.2}\n", q.0 / sc, q.1 / sc);
        }
    }
    let path = std::env::var("MOVE_CSV").unwrap();
    std::fs::write(&path, s).unwrap();
}

/// Prints squad 0's anchor, middle and stuck members each game second of
/// one move (`MOVE`, `MOVE_N`), for finding where a squad sticks.
#[test]
#[ignore]
fn trace_move() {
    let which = std::env::var("MOVE").unwrap_or("planet1".into());
    let n: usize = std::env::var("MOVE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let (_, m, script, secs) = moves(1).into_iter().find(|v| v.0 == which).unwrap();
    let mut g = move_game(&m, 1, n);
    let sc = g.s();
    let sl = script(&g);
    let mut next = set_scene(&mut g, &sl);
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    for i in 0..(secs / dt) as usize {
        while next < sl.len() && sl[next].0 <= i as f32 * dt + 1e-4 {
            g.apply(sl[next].1);
            next += 1;
        }
        let before: Vec<(f32, f32)> = g.soldiers.iter().map(|s| (s.x, s.y)).collect();
        g.step();
        if i % 15 == 0 {
            let sq = g.squads[0];
            let mid = g.middle(0).unwrap();
            let still = g.members(0).iter().filter(|&&k| (g.soldiers[k].x - before[k].0).hypot(g.soldiers[k].y - before[k].1) < 0.3).count();
            let k0 = g.members(0)[0];
            println!(
                "t={:.0} anchor={:?} mid=({:.0},{:.0}) dest={:?} map={:?} vel=({:.1},{:.1}) still={still}/{} waits={} k0=({:.0},{:.0}) v=({:.1},{:.1}) goal={:?}",
                i as f32 * dt,
                sq.anchor.map(|a| ((a.0 / sc) as i32, (a.1 / sc) as i32)),
                mid.0 / sc,
                mid.1 / sc,
                sq.dest.map(|a| ((a.0 / sc) as i32, (a.1 / sc) as i32)),
                sq.map,
                sq.vel.0,
                sq.vel.1,
                g.members(0).len(),
                g.map_waits,
                g.soldiers[k0].x / sc,
                g.soldiers[k0].y / sc,
                g.soldiers[k0].vx,
                g.soldiers[k0].vy,
                g.goal(k0).map(|a| ((a.0 / sc) as i32, (a.1 / sc) as i32))
            );
        }
    }
}

/// After a move has ended: which members still walk, and toward what
/// (`MOVE`, `MOVE_N`), for finding what keeps a squad from settling.
#[test]
#[ignore]
fn trace_settle() {
    let which = std::env::var("MOVE").unwrap_or("planet8".into());
    let n: usize = std::env::var("MOVE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let (_, m, script, secs) = moves(1).into_iter().find(|v| v.0 == which).unwrap();
    let mut g = move_game(&m, 1, n);
    let sc = g.s();
    let sl = script(&g);
    let mut next = set_scene(&mut g, &sl);
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let full = g.rules.speed * sc;
    for i in 0..(secs / dt) as usize {
        while next < sl.len() && sl[next].0 <= i as f32 * dt + 1e-4 {
            g.apply(sl[next].1);
            next += 1;
        }
        let before: Vec<(f32, f32)> = g.soldiers.iter().map(|s| (s.x, s.y)).collect();
        g.step();
        if g.squads[0].dest.is_none() && i % 30 == 0 {
            let movers: Vec<String> = g
                .members(0)
                .iter()
                .filter(|&&k| (g.soldiers[k].x - before[k].0).hypot(g.soldiers[k].y - before[k].1) > 0.05 * full * dt)
                .map(|&k| {
                    let s = g.soldiers[k];
                    let goal = g.goal(k).unwrap_or((s.x, s.y));
                    let o = g.place(k);
                    format!("k{k} at ({:.1},{:.1}) v=({:.1},{:.1}) goal d={:.1} slot|o|={:.1} order={:?} line={}", s.x / sc, s.y / sc, s.vx, s.vy, (goal.0 - s.x).hypot(goal.1 - s.y) / sc, o.0.hypot(o.1), s.order, g.walk_line((s.x, s.y), goal))
                })
                .collect();
            println!("t={:.1} movers {}: {}", i as f32 * dt, movers.len(), movers.iter().take(4).cloned().collect::<Vec<_>>().join(" | "));
        }
    }
}

/// One move's feel: squad `n` on seed `seed` (`moves`).
fn feel_of(name: &str, seed: u64, n: usize) -> (Feel, Track) {
    let (_, m, script, secs) = moves(seed).into_iter().find(|v| v.0 == name).unwrap();
    let mut g = move_game(&m, seed, n);
    let s = script(&g);
    let tr = play(&mut g, &s, secs);
    (feel(&g, &tr), tr)
}

/// **Steered with WASD, a squad walks in step and stops in its places**
/// (squad movement rework, 2026-11-16). 40 soldiers east, north, west, let
/// go: before, every member dashed and stood (jerk 0.04 but a walk drawn
/// in jumps), and on letting go they ran past their places and walked back
/// 0.36 cells each; now they stop where they are (0.00) within 0.3 s.
#[test]
fn a_steered_squad_walks_in_step_and_stops_in_its_places() {
    let (f, _) = feel_of("steer", 1, 40);
    assert!(f.jerk < 0.08 && f.still < 0.05, "{f:?}");
    assert!(f.back < 0.05 && f.settle < 1.0, "{f:?}");
}

/// **Two squads cross on a bridge** (review, 2026-11-16): 20 each way over
/// the 8-cell bridge. Braking alone they stood face to face for 14 s;
/// stepping aside they pass, the measured squad over in 17.5 s.
#[test]
fn two_squads_pass_each_other_on_a_bridge() {
    let (f, _) = feel_of("cross", 1, 40);
    assert!(f.arrive.is_some_and(|a| a < 24.0), "{f:?}");
}

/// **A squad crosses planet 8's caves to a crystal and settles** (squad
/// movement rework, 2026-11-16): 40 soldiers, run seed 1's eighth planet.
/// Before the fix to queuing, two of them pushed each other for 20 s after
/// arriving.
#[test]
fn a_squad_crosses_planet_8_and_settles() {
    let (f, tr) = feel_of("planet8", 1, 40);
    assert!(f.arrive.is_some() && f.settle < 10.0, "{f:?}");
    assert!(tr.waits < 200, "map waits {}", tr.waits);
}

/// Formation thread probe (2026-11-28): how far a moving squad's members
/// stand from their formation places, by shape and spread.
#[test]
#[ignore]
fn probe_order() {
    let ns: Vec<usize> = std::env::var("MOVE_NS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![12, 24, 40]);
    let seeds: Vec<u64> = std::env::var("MOVE_SEEDS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![1, 2]);
    let maps: Vec<String> = std::env::var("MOVE_MAPS").map(|v| v.split(',').map(String::from).collect()).unwrap_or(vec!["open".into(), "planet1".into(), "planet8".into()]);
    for mname in &maps {
        for (shape, spread) in [(Formation::Blob, 0u8), (Formation::Blob, 2), (Formation::Blob, 4), (Formation::Ring, 0), (Formation::Ring, 3)] {
            for &n in &ns {
                for &seed in &seeds {
                    let m = match mname.as_str() {
                        "open" => door_map(0.0, 0.0, 0.0),
                        "planet1" => crate::mould::levelgen::level(seed, 1),
                        _ => crate::mould::levelgen::level(seed, 8),
                    };
                    let mut g = move_game(&m, seed, n);
                    g.rules.squeeze = std::env::var("MOVE_SQUEEZE").map_or(true, |v| v != "0");
                    g.apply(Cmd::Formation(0, shape, spread));
                    for _ in 0..4 * g.rules.tps / g.rules.frame_ticks { g.step(); }
                    let sc = g.s();
                    let at = g.middle(0).unwrap();
                    let goal = if mname == "open" { (at.0 + 50.0 * sc, at.1 + 10.0 * sc) } else {
                        let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
                        g.world.crystals().into_iter().map(|c| c.0).filter(|&c| d(c) <= 120.0 * sc).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(at)
                    };
                    // At rest, before the move.
                    let rest_off = |g: &Game<BigDish>| {
                        let ms = g.members(0);
                        let Some(Order::Move(x, y)) = ms.first().map(|&k| g.soldiers[k].order) else { return f32::NAN };
                        ms.iter().map(|&k| { let o = g.place(k); (g.soldiers[k].x - x - o.0 * sc).hypot(g.soldiers[k].y - y - o.1 * sc) }).sum::<f32>() / ms.len() as f32 / sc
                    };
                    let before = rest_off(&g);
                    g.apply(Cmd::SquadOrder(0, Order::Move(goal.0, goal.1)));
                    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
                    let ms = g.members(0);
                    let mut last_rank: Vec<u16> = ms.iter().map(|&k| g.ranks.get(k).copied().unwrap_or(0)).collect();
                    let (mut steps, mut off, mut form_off, mut col, mut flips, mut swaps, mut far) = (0usize, 0.0f32, 0.0f32, 0usize, 0usize, 0usize, 0.0f32);
                    let mut was_col = false;
                    let (mut ratio, mut sqz) = (0.0f32, 0.0f32);
                    let mut arrive = None;
                    for i in 0..(60.0 / dt) as usize {
                        g.step();
                        let sq = g.squads[0];
                        let Some(a) = sq.anchor else {
                            if sq.dest.is_none() && arrive.is_none() { arrive = Some(i as f32 * dt); }
                            if arrive.is_some() && i as f32 * dt > arrive.unwrap() + 3.0 { break; }
                            continue;
                        };
                        steps += 1;
                        let on = g.columns[0].on;
                        col += on as usize;
                        flips += (on != was_col) as usize;
                        was_col = on;
                        let gap = g.form_gap(0);
                        let nn = ms.len();
                        let mut worst = 0.0f32;
                        for (j, &k) in ms.iter().enumerate() {
                            let s = g.soldiers[k];
                            let o = g.place(k);
                            let d = (s.x - a.0 - o.0 * sc).hypot(s.y - a.1 - o.1 * sc) / sc;
                            off += d;
                            worst = worst.max(d);
                            let r = g.ranks[k];
                            let fo = sq.formation.offset(r as usize, nn, gap);
                            form_off += (s.x - a.0 - fo.0 * sc).hypot(s.y - a.1 - fo.1 * sc) / sc;
                            if r != last_rank[j] { swaps += 1; last_rank[j] = r; }
                        }
                        far += worst;
                        // The squad's spread as walked: members' RMS from
                        // their middle against the formation's own at its
                        // own spread, and the spread it walks at.
                        let mid = ms.iter().fold((0.0, 0.0), |s, &k| (s.0 + g.soldiers[k].x / nn as f32, s.1 + g.soldiers[k].y / nn as f32));
                        let rms = (ms.iter().map(|&k| (g.soldiers[k].x - mid.0).powi(2) + (g.soldiers[k].y - mid.1).powi(2)).sum::<f32>() / nn as f32).sqrt() / sc;
                        let own_gap = g.gap() * g.spread_own(0);
                        let want = ((0..nn).map(|r| { let o = sq.formation.offset(r, nn, own_gap); o.0 * o.0 + o.1 * o.1 }).sum::<f32>() / nn as f32).sqrt();
                        ratio += rms / want.max(1e-3);
                        sqz += g.spread_now(0) / g.spread_own(0);
                    }
                    let after = rest_off(&g);
                    let nn = ms.len() as f32;
                    let st = steps.max(1) as f32;
                    println!("{mname:>8} {:>4} s{spread} n={n:>3} seed={seed} rest_before={before:.2} moving: off={:.2} worst={:.2} formoff={:.2} column={:.0}% flips={flips} rank_changes/member={:.1} spread_kept={:.2} squeeze={:.2} arrive={} rest_after={after:.2}",
                        shape.name(), off / st / nn, far / st, form_off / st / nn, 100.0 * col as f32 / st, swaps as f32 / nn, ratio / st, sqz / st,
                        arrive.map_or("never".into(), |a| format!("{a:.1}s")));
                }
            }
        }
    }
}

/// Group move probe (2026-11-29, side-by-side squads): k squads of n sent
/// together to the far crystal; arrival spread and places 5 s after.
#[test]
#[ignore]
fn probe_group() {
    for mname in ["planet1", "planet8"] {
        for (k, n) in [(2usize, 12usize), (2, 24), (3, 12), (3, 24)] {
            for seed in [1u64, 2] {
                let m = crate::mould::levelgen::level(seed, if mname == "planet1" { 1 } else { 8 });
                let mut g = move_game(&m, seed, n * k);
                g.apply(Cmd::Active(0));
                let sc = g.s();
                let mut qs = vec![0usize];
                for i in 1..k {
                    let at = g.middle(0).unwrap();
                    let p = (at.0, at.1 + if i == 1 { 30.0 } else { -30.0 } * sc);
                    assert!(g.apply(Cmd::SplitOff(0, n as u8, p)));
                    qs.push(g.active.unwrap());
                }
                for &q in &qs[1..] {
                    g.apply(Cmd::Link(0, q as u8));
                }
                for _ in 0..4 * g.rules.tps / g.rules.frame_ticks { g.step(); }
                let at = g.middle(0).unwrap();
                let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
                let goal = g.world.crystals().into_iter().map(|c| c.0).filter(|&c| d(c) <= 120.0 * sc).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(at);
                g.apply(Cmd::SquadOrder(0, Order::Move(goal.0, goal.1)));
                let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
                let mut arrive: Vec<Option<f32>> = vec![None; qs.len()];
                let mut i = 0usize;
                loop {
                    g.step();
                    let t = i as f32 * dt;
                    i += 1;
                    for (j, &q) in qs.iter().enumerate() {
                        if arrive[j].is_none() && g.squads[q].dest.is_none() { arrive[j] = Some(t); }
                    }
                    let last = arrive.iter().map(|a| a.unwrap_or(f32::MAX)).fold(0.0, f32::max);
                    if t > 90.0 || (last < f32::MAX && t > last + 5.0) { break; }
                }
                // Places 5 s after the last arrives: each member from its
                // own place round its own order point.
                let mut off = 0.0f32;
                let mut cnt = 0.0f32;
                let mut mixed = 0;
                let mids: Vec<(f32, f32)> = qs.iter().map(|&q| g.middle(q).unwrap_or((0.0, 0.0))).collect();
                for (j, &q) in qs.iter().enumerate() {
                    for kk in g.members(q) {
                        let s = g.soldiers[kk];
                        if let Order::Move(x, y) = s.order {
                            let o = g.place(kk);
                            off += (s.x - x - o.0 * sc).hypot(s.y - y - o.1 * sc) / sc;
                            cnt += 1.0;
                        }
                        let own = (s.x - mids[j].0).hypot(s.y - mids[j].1);
                        if mids.iter().enumerate().any(|(i2, m)| i2 != j && (s.x - m.0).hypot(s.y - m.1) < own) { mixed += 1; }
                    }
                }
                let a: Vec<f32> = arrive.iter().map(|a| a.unwrap_or(f32::NAN)).collect();
                let spread = a.iter().cloned().fold(f32::MIN, f32::max) - a.iter().cloned().fold(f32::MAX, f32::min);
                let apart = (mids[0].0 - mids[1].0).hypot(mids[0].1 - mids[1].1) / sc;
                println!("{mname} k={k} n={n} seed={seed} arrive={a:.1?} arrive_spread={spread:.1}s off_5s={:.2} mixed={mixed} mid0-1={apart:.1}", off / cnt.max(1.0));
            }
        }
    }
}
/// A squad of `n` sent onto the nearest crystal 25 cells or more away with
/// a finished pump on it, in a ring at spread step `spread`, as a right
/// click on the pump sends it; 40 s on.
fn ring_round_pump(planet: u32, seed: u64, n: usize, spread: u8) -> Game<BigDish> {
    let m = crate::mould::levelgen::level(seed, planet);
    let mut g = move_game(&m, seed, n);
    let at = g.middle(0).unwrap();
    let sc = g.s();
    let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
    let cs = g.world.crystals();
    let &(c, _) = cs.iter().filter(|c| c.1 > 0.0 && d(c.0) > 25.0 * sc).min_by(|a, b| d(a.0).total_cmp(&d(b.0))).unwrap();
    assert!(g.build(Kind::Pump, c));
    let b = g.buildings.len() - 1;
    (g.buildings[b].built, g.buildings[b].hp) = (1.0, g.buildings[b].max_hp);
    g.apply(Cmd::Formation(0, Formation::Ring, spread));
    g.apply(Cmd::SquadOrder(0, Order::Move(c.0, c.1)));
    for _ in 0..40 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    g
}

/// A ring sent onto a pump stands round the whole crystal (owner
/// 2026-11-29 05:02Z: "if you set the circle formation around a pump, they
/// cannot pathfind their way there"). Before, the ring stood round the
/// point it stopped at, by the near rim: half its places fell in the
/// crystal, and 0 or 1 of a ring of 12 or 24 stood in its place 40 s on
/// (planets 1 and 8, seeds 1 to 3); after, 287 of 288 over the same runs
/// at three spreads. Here planet 1 seed 1, both sizes, tight and wide.
#[test]
fn a_ring_sent_onto_a_pump_stands_round_it() {
    for (n, spread) in [(12, 0u8), (24, 0), (24, 4)] {
        let g = ring_round_pump(1, 1, n, spread);
        let sc = g.s();
        let ms = g.members(0);
        let c = g.squads[0].round.expect("sent onto the crystal");
        let off: Vec<f32> = ms.iter().map(|&k| g.goal_raw(k).map_or(f32::MAX, |p| (g.soldiers[k].x - p.0).hypot(g.soldiers[k].y - p.1) / sc)).collect();
        let placed = off.iter().filter(|&&d| d < 1.0).count();
        assert!(placed + 1 >= ms.len(), "n {n} spread {spread}: {placed} of {} in their places, {off:?}", ms.len());
        // All the way round: a member in every quarter round the crystal.
        let mut quarters = [false; 4];
        for &k in &ms {
            let a = (g.soldiers[k].y - c.1).atan2(g.soldiers[k].x - c.0).rem_euclid(std::f32::consts::TAU);
            quarters[((a / std::f32::consts::FRAC_PI_2) as usize).min(3)] = true;
        }
        assert!(quarters.iter().all(|&q| q), "n {n} spread {spread}: round the crystal, {quarters:?}");
    }
}

/// The blob's even rows (owner 2026-11-29 05:02Z: "it should be more
/// orderly"; 05:04Z: "as tight as possible"): each place a gap from its
/// nearest, about half as wide as the sunflower it replaced, and the
/// places for one fewer are those for n bar the last, so a loss moves
/// nobody else.
#[test]
fn the_blob_stands_in_even_rows() {
    for n in [7usize, 12, 19, 24, 40, 100] {
        let p: Vec<(f32, f32)> = (0..n).map(|r| Formation::Blob.offset(r, n, 1.0)).collect();
        for i in 0..n {
            let near = (0..n).filter(|&j| j != i).map(|j| (p[i].0 - p[j].0).hypot(p[i].1 - p[j].1)).fold(f32::MAX, f32::min);
            assert!((near - 1.0).abs() < 1e-3, "n {n}: place {i}'s nearest is {near} gaps");
        }
        let wide = p.iter().map(|q| q.0.hypot(q.1)).fold(0.0, f32::max);
        let spiral = (0..n).map(|k| slot(k, 1.0)).map(|q| q.0.hypot(q.1)).fold(0.0, f32::max);
        assert!(wide < 0.62 * spiral + 1.0, "n {n}: {wide} gaps out against the spiral's {spiral}");
        let fewer: Vec<(f32, f32)> = (0..n - 1).map(|r| Formation::Blob.offset(r, n - 1, 1.0)).collect();
        assert_eq!(&p[..n - 1], &fewer[..], "n {n}: one fewer keeps the rest");
    }
}

/// A Shift-queued move takes its drag's spread and facing when it starts
/// (owner 2026-11-29 06:12Z).
#[test]
fn a_queued_move_takes_its_drags_spread_and_facing() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 12);
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    let a = g.middle(0).unwrap();
    let sc = g.s();
    let to = g.nearest_standable((a.0 + 12.0 * sc, a.1), 8.0 * sc).unwrap();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    g.apply(Cmd::SquadQueue(0, Order::Move(a.0, a.1)));
    g.apply(Cmd::QueueForm(0, 2.0, 0.0, 1.0));
    assert_eq!(g.squads[0].queued, 1);
    assert!(g.spread_own(0) < 1.5, "not yet");
    for _ in 0..30 * g.rules.tps / g.rules.frame_ticks {
        g.step();
        if g.squads[0].queued == 0 {
            break;
        }
    }
    assert_eq!(g.squads[0].queued, 0, "the queued move started");
    assert!((g.spread_own(0) - 2.0).abs() < 1e-4, "at its drag's spread: {}", g.spread_own(0));
    let f = g.squads[0].end_face.unwrap_or(g.squads[0].form_face);
    assert!(f.1 > 0.99, "facing its drag's way, south: {f:?}");
}

/// The ghost shows where each soldier ends up (owner 2026-11-29 20:17Z:
/// "the formation doesn't take into account walls, rock, etc"): a wide
/// line sent beside a crystal, so part of it falls in it, stands on the
/// ghost's places once there, each on open ground and none two to a spot.
/// Before, a place in rock sent its soldier to the middle and the ghost
/// drew it faint where nobody stood.
#[test]
fn a_line_by_a_crystal_stands_where_its_ghost_showed() {
    for (shape, n) in [(Formation::Line, 24usize), (Formation::Ring, 12), (Formation::Blob, 24)] {
        let m = crate::mould::levelgen::level(1, 1);
        let mut g = move_game(&m, 1, n);
        let at = g.middle(0).unwrap();
        let sc = g.s();
        let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
        let cs = g.solid.clone();
        let &(c, r) = cs.iter().filter(|c| d(c.0) > 25.0 * sc).min_by(|a, b| d(a.0).total_cmp(&d(b.0))).unwrap();
        // Beside the crystal, across the way there, so the formation's
        // side lies in it.
        let (ux, uy) = ((c.0 - at.0) / d(c), (c.1 - at.1) / d(c));
        let to = (c.0 - uy * (r + 3.0 * sc), c.1 + ux * (r + 3.0 * sc));
        g.apply(Cmd::Formation(0, shape, 4));
        g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
        for _ in 0..40 * g.rules.tps / g.rules.frame_ticks {
            g.step();
        }
        let sq = g.squads[0];
        let ghost = g.ghost_stands(0, sq.rank_at, g.spread_own(0), sq.shape_face());
        assert!(ghost.iter().all(|&(p, ok)| ok && g.standable(p.0, p.1)), "{shape:?}: every ghost place held");
        for i in 0..ghost.len() {
            for j in i + 1..ghost.len() {
                let (a, b) = (ghost[i].0, ghost[j].0);
                assert!((a.0 - b.0).hypot(a.1 - b.1) > 0.7 * g.gap() * sc, "{shape:?}: ghost places {i} and {j} share a spot");
            }
        }
        let ms = g.members(0);
        let on = ghost.iter().filter(|&&(p, _)| ms.iter().any(|&k| (g.soldiers[k].x - p.0).hypot(g.soldiers[k].y - p.1) < 1.0 * sc)).count();
        let near: Vec<f32> = ghost.iter().map(|&(p, _)| ms.iter().map(|&k| (g.soldiers[k].x - p.0).hypot(g.soldiers[k].y - p.1) / sc).fold(f32::MAX, f32::min)).collect();
        assert!(on + 1 >= n, "{shape:?}: {on} of {n} ghost places stood on, nearest soldier to each {near:.1?} cells");
    }
}

/// A line set `Cmd::Frontage` abreast stands so, its front rank's middle
/// where `Game::front_anchor` put it (owner 2026-11-29 21:12Z card, "Drag
/// the front rank"), and `Game::front_per` counts a soldier at each end.
#[test]
fn a_line_stands_its_dragged_frontage() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 24);
    let sc = g.s();
    let x = g.spread_own(0);
    let gap = g.gap() * x * sc;
    assert_eq!(g.front_per(0, 0.0, x), 1);
    assert_eq!(g.front_per(0, 7.0 * gap, x), 8);
    assert_eq!(g.front_per(0, 1e6, x), 24);
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    let mid = g.middle(0).unwrap();
    let front = g.nearest_standable((mid.0 + 20.0 * sc, mid.1), 10.0 * sc).unwrap();
    let face = (1.0, 0.0);
    let to = g.front_anchor(0, front, Formation::Line, 8.into(), x, face);
    assert!((front.0 - to.0 - 1.0 * gap).abs() < 1e-3, "three ranks of 8: the front a rank ahead of the middle");
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    assert!(g.apply(Cmd::FormFace(0, face.0, face.1)));
    assert!(g.apply(Cmd::Frontage(0, 8)));
    assert_eq!(g.frontage(0, 24), 8);
    assert!(!g.apply(Cmd::Frontage(0, 0)), "none abreast is no frontage");
    let places: Vec<(f32, f32)> = g.ghost_stands_per(0, to, x, face, Formation::Line, 8.into()).into_iter().map(|(p, _)| p).collect();
    let ahead = places.iter().filter(|p| (p.0 - front.0).abs() < 0.1 * sc).count();
    assert_eq!(ahead, 8, "8 on the front rank's line");
}

/// A drawn bend makes a line an arc and a straight drag makes it a line
/// again (his card "Draw it", 2026-12-12: line and arc are one gesture);
/// a picked arc is a cup at `ARC_REACH` of its gun's reach whatever its
/// spread; a Shift-queued bowed drag bends it when its move starts.
#[test]
fn a_drawn_bend_makes_a_line_an_arc_and_back() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 24);
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    assert!(g.apply(Cmd::Bend(0, 8.0)));
    assert_eq!(g.squads[0].formation, Formation::Arc);
    assert!(g.apply(Cmd::Frontage(0, 10)));
    assert_eq!(g.lay(0, 24), Lay { per: 10, bend: 8.0 });
    assert!(g.apply(Cmd::Bend(0, 0.0)));
    assert_eq!(g.squads[0].formation, Formation::Line);
    assert_eq!(g.frontage(0, 24), 10, "drawn straight, a line as many abreast");
    g.apply(Cmd::Formation(0, Formation::Blob, 0));
    assert!(!g.apply(Cmd::Bend(0, 8.0)), "a blob is not drawn");
    // Picked: the cup's focus at `ARC_REACH` of the reach, at any spread.
    for step in [0, 3] {
        g.apply(Cmd::Formation(0, Formation::Arc, step));
        let lay = g.lay(0, 24);
        let r = lay.bend * g.gap() * g.spread_own(0);
        assert!(lay.bend > 0.0 && (r - ARC_REACH * g.gun_range(0)).abs() < 1e-3, "step {step}: {lay:?}, {r} cells");
    }
    // Queued: the bend waits for its move.
    let a = g.middle(0).unwrap();
    let sc = g.s();
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    let to = g.nearest_standable((a.0 + 12.0 * sc, a.1), 8.0 * sc).unwrap();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    g.apply(Cmd::SquadQueue(0, Order::Move(a.0, a.1)));
    assert!(g.apply(Cmd::QueueFront(0, 6)));
    assert!(g.apply(Cmd::QueueBend(0, -9.0)));
    assert_eq!(g.squads[0].formation, Formation::Line, "not yet");
    for _ in 0..30 * g.rules.tps / g.rules.frame_ticks {
        g.step();
        if g.squads[0].queued == 0 {
            break;
        }
    }
    assert_eq!(g.squads[0].queued, 0, "the queued move started");
    assert_eq!((g.squads[0].formation, g.squads[0].arc_bend, g.frontage(0, 24)), (Formation::Arc, -9.0, 6), "a guard 6 abreast");
}

/// A picked cup sent to open ground stands round its focus, every
/// soldier within its gun's reach of it (the design doc's case for the
/// arc, 2026-12-12: a blob of 40 has 30% of its guns on a point 19 cells
/// ahead), and an arc split in two keeps that focus.
#[test]
fn a_cup_stands_round_its_focus_in_reach() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 24);
    let sc = g.s();
    g.apply(Cmd::Formation(0, Formation::Arc, 0));
    let a = g.middle(0).unwrap();
    // Open ground a way off: every place there standable.
    let to = (0..16)
        .flat_map(|k| (2..6).map(move |r| (k, r as f32 * 10.0)))
        .map(|(k, r)| {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            (a.0 + t.cos() * r * sc, a.1 + t.sin() * r * sc)
        })
        .find(|&p| g.ghost_places(0, p, 1.0, (1.0, 0.0)).iter().all(|q| g.standable(q.0, q.1)) && g.standable(p.0 + 30.0 * sc, p.1))
        .expect("open ground");
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    g.apply(Cmd::FormFace(0, 1.0, 0.0));
    for _ in 0..40 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    let f = g.arc_focus(0, g.squads[0].dest.or(g.squads[0].anchor).unwrap_or(to)).unwrap();
    let reach = g.gun_range(0) * sc;
    let d: Vec<f32> = g.members(0).iter().map(|&k| (g.soldiers[k].x - f.0).hypot(g.soldiers[k].y - f.1) / sc).collect();
    let near = d.iter().filter(|&&d| d * sc <= reach).count();
    assert!(near + 1 >= d.len(), "{near} of {} within the reach of its focus: {d:.1?}", d.len());
    // Split: both halves face that focus from either side.
    let n = g.split_off(0, (to.0, to.1 - 1000.0 * sc), 12).expect("a split");
    for _ in 0..20 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    for r in [0, n] {
        let mid = g.middle(r).unwrap();
        let ff = g.squads[r].form_face;
        let want = ((f.0 - mid.0), (f.1 - mid.1));
        let l = want.0.hypot(want.1);
        assert!(g.squads[r].formation == Formation::Arc && (ff.0 * want.0 + ff.1 * want.1) / l > 0.9, "half {r} faces the focus: {ff:?}");
        let d = g.members(r).iter().filter(|&&k| (g.soldiers[k].x - f.0).hypot(g.soldiers[k].y - f.1) <= reach * 1.1).count();
        assert!(d + 1 >= g.members(r).len(), "half {r}: {d} of {} near the focus", g.members(r).len());
    }
}

/// Members of a resting squad off their goals 60 s after a move `r` cells
/// toward direction `i` of 16 (planet 1 seed 1, 24 soldiers, spread 2.4).
fn stuck_after(shape: Formation, i: usize, r: f32) -> Option<usize> {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 24);
    let mid = g.middle(0).unwrap();
    let sc = g.s();
    let a = i as f32 * std::f32::consts::TAU / 16.0;
    let to = g.nearest_standable((mid.0 + a.cos() * r * sc, mid.1 + a.sin() * r * sc), 8.0 * sc)?;
    g.apply(Cmd::Formation(0, shape, 4));
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    for _ in 0..60 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    Some(g.members(0).iter().filter(|&&k| g.goal_raw(k).is_some_and(|p| (g.soldiers[k].x - p.0).hypot(g.soldiers[k].y - p.1) > 3.0 * sc)).count())
}

#[test]
#[ignore]
fn probe_stuck_behind_rock() {
    for shape in [Formation::Line, Formation::Blob] {
        let v: Vec<Option<usize>> = (0..16).map(|i| stuck_after(shape, i, 30.0)).collect();
        eprintln!("{shape:?} {v:?}");
    }
}

/// The ghost's cost (`Game::rest_pick` in `ghost_stands_per`) for big
/// squads round planet 1: the worst and mean of 36 targets, ms.
#[test]
#[ignore]
fn probe_ghost_cost() {
    let m = crate::mould::levelgen::level(1, 1);
    for (n, per) in [(40usize, 2usize), (40, 16), (100, 1), (200, 1), (200, 20)] {
        let mut g = move_game(&m, 1, n);
        g.apply(Cmd::Formation(0, Formation::Line, 4));
        let mid = g.middle(0).unwrap();
        let sc = g.s();
        let (mut worst, mut sum) = (0.0f64, 0.0f64);
        for i in 0..36 {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            let r = 10.0 + 15.0 * (i / 12) as f32;
            let at = (mid.0 + a.cos() * r * sc, mid.1 + a.sin() * r * sc);
            let t = std::time::Instant::now();
            let v = g.ghost_stands_per(0, at, 2.4, (a.cos(), a.sin()), Formation::Line, per.into());
            let ms = t.elapsed().as_secs_f64() * 1e3;
            assert_eq!(v.len(), n);
            worst = worst.max(ms);
            sum += ms;
        }
        eprintln!("n {n} per {per}: worst {worst:.2} ms, mean {:.2} ms", sum / 36.0);
    }
}

/// A resting squad's members reach the places the ghost showed (review
/// 2026-11-30), planet 1 seed 1, 24 soldiers at spread 2.4, 30 cells off
/// toward three of 16 ways round. Before: a line 7 of 24 and a blob 3 off
/// their places 60 s on, held behind rock short of a place the middle saw
/// (`want_round`); a blob by the map's top edge 16, its rows not found
/// within four times its count (`blob_pick`), so 15 crowded one point.
#[test]
fn a_resting_squad_reaches_the_places_its_ghost_showed() {
    for (shape, i) in [(Formation::Line, 9), (Formation::Blob, 9), (Formation::Blob, 14)] {
        let stuck = stuck_after(shape, i, 30.0).expect("ground there");
        assert!(stuck <= 1, "{shape:?} way {i}: {stuck} of 24 off their places");
    }
}

/// A dragged frontage outlives a later plain send and a recruit (review
/// 2026-11-30: "a dragged frontage is lost on a later send or a
/// recruit"), and a new formation clears it.
#[test]
fn a_dragged_frontage_outlives_a_send_and_a_recruit() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 20);
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    let line = g.frontage(0, 20);
    let a = g.middle(0).unwrap();
    let sc = g.s();
    assert!(g.apply(Cmd::Frontage(0, 5)));
    assert_ne!(line, 5);
    let to = g.nearest_standable((a.0 + 12.0 * sc, a.1), 8.0 * sc).unwrap();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    assert_eq!(g.frontage(0, g.members(0).len()), 5, "a plain send keeps it");
    let n = g.members(0).len();
    assert!(g.apply(Cmd::Buy));
    for _ in 0..10 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    assert!(g.members(0).len() > n, "the recruit joined");
    assert_eq!(g.frontage(0, g.members(0).len()), 5, "a recruit keeps it");
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    assert_ne!(g.frontage(0, g.members(0).len()), 5, "a new formation clears it");
}

/// A Shift-queued front drag keeps its frontage until its move starts
/// (review 2026-11-30), and a front with nothing queued takes at once.
#[test]
fn a_queued_front_takes_its_frontage_when_it_starts() {
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, 12);
    g.apply(Cmd::Formation(0, Formation::Line, 0));
    let a = g.middle(0).unwrap();
    let sc = g.s();
    let to = g.nearest_standable((a.0 + 12.0 * sc, a.1), 8.0 * sc).unwrap();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    let before = g.frontage(0, 12);
    g.apply(Cmd::SquadQueue(0, Order::Move(a.0, a.1)));
    assert!(g.apply(Cmd::QueueFront(0, 3)));
    assert_eq!(g.frontage(0, 12), before, "not yet");
    for _ in 0..30 * g.rules.tps / g.rules.frame_ticks {
        g.step();
        if g.squads[0].queued == 0 {
            break;
        }
    }
    assert_eq!(g.squads[0].queued, 0, "the queued move started");
    assert_eq!(g.frontage(0, 12), 3, "with its drag's frontage");
    assert!(g.apply(Cmd::QueueFront(0, 4)));
    assert_eq!(g.frontage(0, 12), 4, "nothing queued: at once");
}

/// A ghost pointed into rock shows the soldiers' real places (review
/// 2026-11-30: it was all faint, though they stand beside it): most of
/// them on open ground.
#[test]
fn a_ghost_in_rock_shows_where_they_stand() {
    let m = crate::mould::levelgen::level(1, 1);
    let g = move_game(&m, 1, 16);
    let a = g.middle(0).unwrap();
    let sc = g.s();
    let rock = (5..60)
        .flat_map(|r| (0..32).map(move |k| (r, k)))
        .map(|(r, k)| {
            let t = k as f32 * std::f32::consts::TAU / 32.0;
            (a.0 + t.cos() * r as f32 * sc, a.1 + t.sin() * r as f32 * sc)
        })
        .find(|&p| !g.ground(p.0, p.1) && g.nearest_standable(p, 6.0 * sc).is_some())
        .expect("rock near the squad");
    for f in [Formation::Blob, Formation::Line] {
        let mut g = move_game(&m, 1, 16);
        g.apply(Cmd::Formation(0, f, 0));
        let pts = g.ghost_stands(0, rock, g.spread_own(0), (1.0, 0.0));
        let ok = pts.iter().filter(|p| p.1).count();
        assert!(ok * 4 >= pts.len() * 3, "{f:?}: {ok} of {} places can stand", pts.len());
    }
}

/// A blob turns with a drag (owner 2026-11-30 17:03Z: "blob cannot rotate.
/// You should be able to rotate"): its places turn with the drag's facing,
/// and a later plain send keeps the turn, as a line's way does not.
#[test]
fn a_blob_turns_with_a_drag_and_keeps_it() {
    let n = 10;
    for r in 0..n {
        let e = Formation::Blob.offset_facing_per(r, n, 1, 2.0, (1.0, 0.0));
        let s = Formation::Blob.offset_facing_per(r, n, 1, 2.0, (0.0, 1.0));
        assert!((s.0 + e.1).abs() < 1e-5 && (s.1 - e.0).abs() < 1e-5, "place {r}: {e:?} turned a quarter is {s:?}");
    }
    let m = crate::mould::levelgen::level(1, 1);
    let mut g = move_game(&m, 1, n);
    assert_eq!(g.squads[0].shape_face(), (1.0, 0.0));
    assert!(g.apply(Cmd::FormFace(0, 0.0, 1.0)));
    assert_eq!(g.squads[0].shape_face(), (0.0, 1.0), "turned at once, standing");
    let a = g.middle(0).unwrap();
    let sc = g.s();
    let to = g.nearest_standable((a.0 + 14.0 * sc, a.1), 8.0 * sc).unwrap();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    assert_eq!(g.squads[0].shape_face(), (0.0, 1.0), "a plain send keeps a blob's turn");
    // Sent with a drag's facing: turned once there.
    g.apply(Cmd::SquadOrder(0, Order::Move(a.0, a.1)));
    assert!(g.apply(Cmd::FormFace(0, -1.0, 0.0)));
    for _ in 0..30 * g.rules.tps / g.rules.frame_ticks {
        g.step();
        if g.squads[0].dest.is_none() {
            break;
        }
    }
    assert_eq!(g.squads[0].shape_face(), (-1.0, 0.0), "the drag's facing once there");
}

/// **A steered formation faces where it aims, the way it walks, or stays**
/// (`Rules::steer_face`; owner 2026-12-03 22:05Z: "I would like to test out
/// all three of your options to compare"). A line of 16 facing east,
/// steered north for 2 s with its guns aimed west, then let go. Aim: it
/// wheels round to face west, members keeping their files (before
/// 2026-11-23 the cursor turned a line at once and it reshuffled: here
/// at most a few re-matches, not one every 20 degrees). Walk: it faces
/// north while steered and east again once let go. Fixed: east throughout.
#[test]
fn a_steered_line_faces_by_the_steer_face_rule() {
    let open = door_map(0.0, 0.0, 0.0);
    for mode in [STEER_FACE_AIM, STEER_FACE_WALK, STEER_FACE_FIXED] {
        let mut g = move_game(&open, 1, 16);
        g.rules.steer_face = mode;
        // Commanded, so its guns face where it aims (`Cmd::Face`), not
        // the way it walks.
        g.apply(Cmd::Active(0));
        g.apply(Cmd::Formation(0, Formation::Line, 0));
        g.apply(Cmd::FormFace(0, 1.0, 0.0));
        let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        for _ in 0..(2.0 / dt) as usize {
            g.step();
        }
        let m = g.middle(0).unwrap();
        g.apply(Cmd::Face(0, (m.0 - 100.0, m.1)));
        g.apply(Cmd::Steer(0, (0.0, -1.0)));
        let mem = g.members(0);
        let mut moved = 0;
        let mut last: Vec<u16> = mem.iter().map(|&k| g.ranks[k]).collect();
        for _ in 0..(2.0 / dt) as usize {
            g.step();
            let now: Vec<u16> = mem.iter().map(|&k| g.ranks[k]).collect();
            moved += last.iter().zip(&now).filter(|(a, b)| a != b).count();
            last = now;
        }
        let f = g.squads[0].form_face;
        match mode {
            STEER_FACE_AIM => {
                assert!(f.0 < -0.95, "aim: faces west, {f:?}");
                assert!(moved <= 2 * mem.len(), "aim: wheeled with few re-matches, {moved} rank changes");
            }
            STEER_FACE_WALK => assert!(f.1 < -0.95, "walk: faces north while steered, {f:?}"),
            _ => assert!(f.0 > 0.99, "fixed: still east, {f:?}"),
        }
        g.apply(Cmd::Steer(0, (0.0, 0.0)));
        g.step();
        let f = g.squads[0].form_face;
        match mode {
            STEER_FACE_AIM => assert!(f.0 < -0.95, "aim: keeps the facing it wheeled to, {f:?}"),
            _ => assert!(f.0 > 0.99, "walk and fixed: east once let go, {f:?}"),
        }
    }
}

/// A straight front rank dragged to a soldier or so short of rock reaches
/// it (`Game::snap_front`, the 12-03 formation review's "front-rank
/// snap"): the end stands half a gap off the rock; an end in the open
/// stays where it was dropped, and one dropped on rock comes back out.
#[test]
fn a_front_rank_snaps_its_ends_to_rock_near_them() {
    let m = crate::mould::levelgen::level(1, 1);
    let g = move_game(&m, 1, 24);
    let sc = g.s();
    let gap = g.front_gap(g.spread_own(0));
    let step = 0.5 * sc;
    // Rock `t` fine cells east of `p`, open ground from p back west for
    // 8 gaps and on past them for the snap's reach.
    let find = || {
        let (w, h) = (m.w as f32 * sc, m.h as f32 * sc);
        let mut y = 20.0 * sc;
        while y < h - 20.0 * sc {
            let mut x = 20.0 * sc + 12.0 * gap;
            while x < w - 20.0 * sc {
                if !g.standable(x, y) && g.standable(x - step, y) {
                    let back = (1..((12.0 * gap) / step) as usize).all(|i| g.standable(x - step - i as f32 * step, y));
                    if back {
                        return Some(((x - step, y), x));
                    }
                }
                x += step;
            }
            y += 4.0 * sc;
        }
        None
    };
    let (open, rock) = find().expect("rock with open ground west of it");
    let near = (open.0 - 1.0 * gap, open.1);
    let far = (open.0 - 8.0 * gap, open.1);
    let (a, b) = g.snap_front(far, near, gap);
    assert_eq!(a, far, "an end in the open stays put");
    assert!((b.1 - near.1).abs() < 1e-3 && (rock - gap / 2.0 - b.0).abs() <= step + 1e-3, "the end a gap short of rock reaches it: {b:?}, rock at {rock}");
    let (_, b) = g.snap_front(far, (rock + step, open.1), gap);
    assert!(b.0 < rock && g.standable(b.0, b.1), "an end dropped on rock comes back out: {b:?}");
    let (_, b) = g.snap_front(far, (open.0 - 3.0 * gap, open.1), gap);
    assert_eq!(b, (open.0 - 3.0 * gap, open.1), "three gaps short of the rock it stays");
}
