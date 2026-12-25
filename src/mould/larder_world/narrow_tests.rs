//! Squads through narrow gaps (owner, 2026-11-15: "it gets awkward moving
//! with large squads through narrow areas").

use super::*;
use crate::mould::big::BigDish;
use crate::mould::map;

/// A test map: the river map's crystals, landing (dish 75, 125) and mould,
/// with a band of rock from dish x 120 to `120 + long` and one door
/// through it `wide` dish cells wide centred on dish y `door`.
pub(super) fn door_map(wide: f32, long: f32, door: f32) -> map::Map {
    let mut m = map::river(false, false);
    let k = map::MAP_SCALE;
    for y in 0..m.h {
        for x in 0..m.w {
            let (dx, dy) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
            m.ground[y * m.w + x] = if (120.0..120.0 + long).contains(&dx) && (dy - door).abs() > wide / 2.0 { map::G_ROCK } else { 0 };
        }
    }
    m
}

/// The narrow places the tests and films cross: (name, map, goal in dish
/// cells).
pub(super) fn gaps() -> Vec<(&'static str, map::Map, (f32, f32))> {
    vec![
        ("bridge8", map::river(false, true), (175.0, 114.0)),
        ("door6long", door_map(6.0, 30.0, 114.0), (190.0, 114.0)),
        ("door8slant", door_map(8.0, 10.0, 95.0), (175.0, 130.0)),
    ]
}

/// The river test map's world (bridge 8 dish cells wide at dish y 110-118,
/// x 120-136), squad mode, `n` soldiers in squad 0, no slime near.
pub(super) fn bridge_game(seed: u64, n: usize) -> Game<BigDish> {
    gap_game(&map::river(false, true), seed, n)
}

/// `m`'s world in the squad mode, `n` soldiers in squad 0.
pub(super) fn gap_game(m: &map::Map, seed: u64, n: usize) -> Game<BigDish> {
    let d = BigDish::with_map(race_params(seed, 1, 500), m);
    let funnel = std::env::var("NARROW_FUNNEL").map_or(true, |v| v != "0");
    let mut g = Game::new(d, Rules { squads: true, funnel, max_squad: 64, ..Rules::default() }, seed);
    g.bank = 1e6;
    while g.alive() < n {
        assert!(g.apply(Cmd::Buy));
    }
    for _ in 0..2 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    g
}

/// Per step: (time, positions of squad 0).
pub(super) fn cross(g: &mut Game<BigDish>, to: (f32, f32), secs: f32) -> Vec<(f32, Vec<(f32, f32)>)> {
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    let mut out = Vec::new();
    let t0 = g.time();
    let steps = (secs * g.rules.tps as f32 / g.rules.frame_ticks as f32) as usize;
    for _ in 0..steps {
        g.step();
        let m = g.members(0);
        out.push((g.time() - t0, m.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect()));
    }
    out
}

#[test]
#[ignore]
fn measure_bridge() {
    for (name, map, goal) in gaps().into_iter().filter(|g| std::env::var("NARROW_MAP").map_or(true, |m| m == g.0)) {
    for n in std::env::var("NARROW_NS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect::<Vec<usize>>()).unwrap_or(vec![8, 16, 24, 32]) {
        for seed in 1..=2u64 {
            let mut g = gap_game(&map, seed, n);
            let sc = g.s();
            let m0 = g.middle(0).unwrap();
            let to = (goal.0 * sc, goal.1 * sc);
            let tr = cross(&mut g, to, 60.0);
            // All past the river's far bank (dish x 137).
            let over = tr.iter().find(|(_, p)| p.iter().all(|q| q.0 > 152.0 * sc)).map(|t| t.0);
            // All within 3 gaps of the goal's blob.
            let settled = tr.iter().find(|(_, p)| p.iter().all(|q| (q.0 - to.0).hypot(q.1 - to.1) < (g.gap() * (n as f32).sqrt() + 2.0) * sc)).map(|t| t.0);
            // Walking: total path, total backward (away from goal x) path.
            let (mut walked, mut back) = (0.0, 0.0);
            for w in tr.windows(2) {
                for (a, b) in w[0].1.iter().zip(&w[1].1) {
                    walked += (b.0 - a.0).hypot(b.1 - a.1);
                    if b.0 < a.0 { back += a.0 - b.0; }
                }
            }
            let mut stuck = 0usize; // soldier-steps not moving while not yet settled
            for w in tr.windows(2) {
                if settled.is_some_and(|s| w[1].0 > s) { break; }
                for (a, b) in w[0].1.iter().zip(&w[1].1) {
                    if (b.0 - a.0).hypot(b.1 - a.1) < 1e-3 * sc { stuck += 1; }
                }
            }
            println!("{name} n={n} seed={seed} start=({:.0},{:.0}) over={over:?} settled={settled:?} walked/soldier={:.0} back/soldier={:.1} still-steps/soldier={:.0} jam={:.2} crowd={}", m0.0 / sc, m0.1 / sc, walked / n as f32 / sc, back / n as f32 / sc, stuck as f32 / n as f32, jam(&tr, g.gap() * sc), crowd(&tr, g.gap() * sc));
        }
    }
    }
}

/// Worst crowding at the gap: the most soldier pairs closer than half a
/// gap at once among those within 12 dish cells of dish x 128, per soldier.
pub(super) fn jam(tr: &[(f32, Vec<(f32, f32)>)], gap: f32) -> f32 {
    let sc = gap / 2.52;
    tr.iter().map(|(_, p)| {
        let n = p.len();
        let p: Vec<(f32, f32)> = p.iter().copied().filter(|q| (q.0 / sc - 128.0).abs() < 20.0).collect();
        let mut c = 0;
        for i in 0..p.len() { for j in i + 1..p.len() { if (p[i].0 - p[j].0).hypot(p[i].1 - p[j].1) < 0.5 * gap { c += 1; } } }
        c as f32 / n as f32
    }).fold(0.0, f32::max)
}

/// Writes squad 0's walk over the bridge as CSV (t, k, x, y in dish cells)
/// to `$NARROW_CSV`, for plotting.
#[test]
#[ignore]
fn dump_bridge() {
    let n: usize = std::env::var("NARROW_N").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
    let which = std::env::var("NARROW_MAP").unwrap_or("bridge8".into());
    let (_, map, goal) = gaps().into_iter().find(|g| g.0 == which).unwrap();
    let mut g = gap_game(&map, 1, n);
    let sc = g.s();
    let to = (goal.0 * sc, goal.1 * sc);
    let tr = cross(&mut g, to, 22.0);
    let mut s = String::from("t,k,x,y\n");
    for (t, p) in tr.iter().step_by(2) {
        for (k, q) in p.iter().enumerate() {
            s += &format!("{t:.3},{k},{:.2},{:.2}\n", q.0 / sc, q.1 / sc);
        }
    }
    let path = std::env::var("NARROW_CSV").unwrap();
    std::fs::write(&path, s).unwrap();
    // Standable dish cells, one row of 0/1 a line.
    let (w, h) = g.world.size();
    let mut m = String::new();
    for y in 0..h {
        for x in 0..w {
            m.push(if g.standable(x as f32 + 0.5, y as f32 + 0.5) { '1' } else { '0' });
        }
        m.push('\n');
    }
    std::fs::write(format!("{path}.ground"), m).unwrap();
}

/// Saves the narrow places as map files (`map=DIR/NAME` in the window) to
/// `$NARROW_MAPS`.
#[test]
#[ignore]
fn save_gap_maps() {
    let dir = std::path::PathBuf::from(std::env::var("NARROW_MAPS").unwrap());
    for (name, m, _) in gaps() {
        m.save(&dir, name).unwrap();
    }
    // The way between a home crystal and a wall (`probe_steer_crystal`).
    crystal_gap_map(8.0, 10.0).save(&dir, "crystalgap8").unwrap();
}

/// Worst knot at the gap: the most other soldiers within one gap of any
/// soldier within 20 dish cells of dish x 128.
pub(super) fn crowd(tr: &[(f32, Vec<(f32, f32)>)], gap: f32) -> usize {
    let sc = gap / 2.52;
    tr.iter().map(|(_, p)| {
        p.iter().filter(|q| (q.0 / sc - 128.0).abs() < 20.0).map(|a| p.iter().filter(|b| (b.0 - a.0).hypot(b.1 - a.1) < gap).count() - 1).max().unwrap_or(0)
    }).max().unwrap_or(0)
}

/// Furthest member of squad 0 from its middle, dish cells.
fn spread(g: &Game<BigDish>) -> f32 {
    let m = g.middle(0).unwrap();
    g.members(0).iter().map(|&k| (g.soldiers[k].x - m.0).hypot(g.soldiers[k].y - m.1)).fold(0.0, f32::max) / g.s()
}

/// **A big squad funnels through a narrow door** (owner, 2026-11-15). 24
/// soldiers sent through a door 6 cells wide and 30 long: before, the
/// formation's places in the rock all fell back to the anchor and the
/// squad went through as one knot (10 others within a gap of one soldier
/// at worst, seeds 1 and 2: 10 and 9); funnelling, it queues (6 and 6), is
/// all through within 16 s and stands as a blob again past the door.
///
/// With the squad movement rework's walk (`Rules::steer`, 2026-11-16) a
/// squad queues without the column too (worst knot 6 off, 7 on, seed 1),
/// since soldiers brake behind slower ones instead of shoving, but it
/// stalls in the door: the column is what gets it through first. The old
/// walk's comparison (fewer knots with the column) is kept for it.
#[test]
fn a_big_squad_funnels_through_a_door_and_forms_up_after() {
    for steer in [false, true] {
        for seed in 1..=2 {
            let mut worst = [0usize; 2];
            let mut after = [0.0f32; 2];
            let mut over = [None; 2];
            for (i, funnel) in [false, true].into_iter().enumerate() {
                let (_, m, goal) = gaps().into_iter().find(|g| g.0 == "door6long").unwrap();
                let mut g = gap_game(&m, seed, 24);
                g.rules.funnel = funnel;
                g.rules.steer = steer;
                let sc = g.s();
                let tr = cross(&mut g, (goal.0 * sc, goal.1 * sc), 20.0);
                worst[i] = crowd(&tr, g.gap() * sc);
                after[i] = spread(&g);
                over[i] = tr.iter().find(|(_, p)| p.iter().all(|q| q.0 > 152.0 * sc)).map(|t| t.0);
                if funnel {
                    assert!(over[i].is_some_and(|t| t < 16.0), "steer {steer} seed {seed}: through at {:?}", over[i]);
                    assert!(!g.columns[0].on && g.squads[0].dest.is_none(), "steer {steer} seed {seed}: arrived and out of the column");
                }
            }
            assert!(worst[1] <= 7, "steer {steer} seed {seed}: worst knot {worst:?} (off, on)");
            if steer {
                // Within a second: the blob's even rows (2026-11-29,
                // `hex_place`) pack a tight 24 into half the spiral's
                // width, and seed 1 crosses as fast without the funnel
                // (12.3 s against 12.9 s with it); the funnel's work there
                // is the knot, held under 7 above.
                assert!(over[0].is_none_or(|t| over[1].is_some_and(|u| u < t + 1.0)), "seed {seed}: through at {over:?} (off, on)");
            } else {
                assert!(worst[1] < worst[0], "seed {seed}: worst knot {worst:?} (off, on)");
            }
            assert!(after[1] < after[0] + 1.0, "steer {steer} seed {seed}: stands {after:?} cells wide after (off, on)");
        }
    }
}

/// **A wide squad funnels through** (owner's review of the formations,
/// 2026-11-23: the spread is its own setting; the column formation that
/// filed through doors went with it). The same 24 soldiers through the
/// long 6-cell door and over the 8-cell bridge tight, wide and in a wide
/// ring: the funnel takes each through two-or-so abreast, so the wide ones
/// are all over not much after the tight blob, with no worse a knot.
#[test]
fn a_wide_squad_funnels_through_a_door_and_a_bridge() {
    let shapes = [(Formation::Blob, 0), (Formation::Blob, 4), (Formation::Ring, 4)];
    for name in ["door6long", "bridge8"] {
        for seed in 1..=2 {
            let mut over = [None; 3];
            let mut worst = [0usize; 3];
            for (i, (f, s)) in shapes.into_iter().enumerate() {
                let (_, m, goal) = gaps().into_iter().find(|g| g.0 == name).unwrap();
                let mut g = gap_game(&m, seed, 24);
                g.apply(Cmd::Formation(0, f, s));
                let sc = g.s();
                let tr = cross(&mut g, (goal.0 * sc, goal.1 * sc), 24.0);
                worst[i] = crowd(&tr, g.gap() * sc);
                over[i] = tr.iter().find(|(_, p)| p.iter().all(|q| q.0 > 136.0 * sc)).map(|t| t.0);
            }
            println!("{name} seed {seed}: all through at {over:?} s, worst knot {worst:?} (tight, wide, wide ring)");
            for i in 1..3 {
                assert!(over[i].is_some_and(|t| over[0].is_none_or(|u| t <= u + 8.0)), "{name} seed {seed}: through at {over:?} (tight, wide, wide ring)");
                assert!(worst[i] <= worst[0].max(4) + 3, "{name} seed {seed}: worst knot {worst:?} (tight, wide, wide ring)");
            }
        }
    }
}

/// **The spread** (owner's review, 2026-11-23 03:33Z: "more control over
/// the spread/tightness"): on open ground each step stands a squad of 24
/// wider than the one before, in a blob and in a ring, near the room its
/// places ask, and its middle holds still.
#[test]
fn each_spread_step_stands_the_squad_wider() {
    for f in Formation::ALL {
        let mut last = 0.0;
        for step in 0..crate::mould::larder_world::SPREADS.len() as u8 {
            let mut g = gap_game(&door_map(0.0, 0.0, 0.0), 1, 24);
            g.apply(Cmd::Formation(0, f, step));
            let sc = g.s();
            let m = g.middle(0).unwrap();
            let m = (m.0 - 30.0 * sc, m.1);
            cross(&mut g, m, 12.0);
            // The plain mean (`Game::middle` leaves out members past
            // `STRAY`, as an arc's horns stand).
            let n = g.members(0).len();
            let m2 = g.members(0).iter().fold((0.0, 0.0), |a, &k| (a.0 + g.soldiers[k].x / n as f32, a.1 + g.soldiers[k].y / n as f32));
            let wide = g.members(0).iter().map(|&k| (g.soldiers[k].x - m2.0).hypot(g.soldiers[k].y - m2.1)).sum::<f32>() / n as f32 / sc;
            // Its places as it lays them (`Game::lay`), measured from their
            // own middle, as the soldiers are.
            let o: Vec<(f32, f32)> = (0..n).map(|r| f.offset_facing_per(r, n, g.lay(0, n), g.form_gap(0), g.squads[0].shape_face())).collect();
            let c = (o.iter().map(|p| p.0).sum::<f32>() / n as f32, o.iter().map(|p| p.1).sum::<f32>() / n as f32);
            let asked = o.iter().map(|p| (p.0 - c.0).hypot(p.1 - c.1)).sum::<f32>() / n as f32;
            // A picked arc holds its focus at its reach (`ARC_REACH`), so a
            // wider step bends it tighter, in more ranks, rather than
            // standing it further out: its members' gap is what widens.
            let wide = if f == Formation::Arc {
                let m = g.members(0);
                m.iter().map(|&a| m.iter().filter(|&&b| b != a).map(|&b| (g.soldiers[a].x - g.soldiers[b].x).hypot(g.soldiers[a].y - g.soldiers[b].y)).fold(f32::MAX, f32::min)).sum::<f32>() / n as f32 / sc
            } else {
                wide
            };
            let asked = if f == Formation::Arc { g.form_gap(0) } else { asked };
            println!("{f:?} step {step}: {n} soldiers stand {wide:.1} cells from the middle (an arc: their nearest) on average, their places {asked:.1}");
            assert!(wide > last + if f == Formation::Arc { 0.1 } else { 0.5 }, "{f:?} step {step}: {wide} cells, the step before {last}");
            assert!((wide - asked).abs() < 0.2 * asked + 1.0, "{f:?} step {step}: stands {wide} cells out, its places {asked}");
            // Its places' middle: an arc's stands toward its focus from
            // the point it was sent to, where its middle file stands.
            let m = (m.0 + c.0 * sc, m.1 + c.1 * sc);
            assert!((m2.0 - m.0).hypot(m2.1 - m.1) < 6.0 * sc, "{f:?} step {step}: the middle walked off");
            last = wide;
        }
    }
}

/// **A walking line or arc stands fewer abreast before it files**
/// (`Game::pinch_turn`; the arc's design doc, 2026-12-12). A cup of 24
/// (about 38 cells across) or a line of 24 dragged 16 abreast (40) sent
/// through a door 20 cells wide folds its horns back into ranks and walks
/// the door in its shape, where without the cut (`Rules::squeeze` off:
/// at the tightest spread the squeeze has nothing else to close) it filed
/// into a column; past it, it stands its own count abreast again.
#[test]
fn a_walking_line_or_arc_folds_its_horns_back_through_a_door() {
    for shape in [Formation::Arc, Formation::Line] {
        for seed in 1..=2 {
            let mut col = [0usize; 2];
            let mut least = [usize::MAX; 2];
            for (i, squeeze) in [false, true].into_iter().enumerate() {
                let mut g = gap_game(&door_map(20.0, 20.0, 114.0), seed, 24);
                g.rules.squeeze = squeeze;
                g.apply(Cmd::Formation(0, shape, 0));
                if shape == Formation::Line {
                    g.apply(Cmd::Frontage(0, 16));
                }
                let own = g.lay(0, 24).per;
                let sc = g.s();
                g.apply(Cmd::SquadOrder(0, Order::Move(175.0 * sc, 114.0 * sc)));
                let mut through = None;
                for step in 0..(30 * g.rules.tps / g.rules.frame_ticks) {
                    g.step();
                    col[i] += g.columns[0].on as usize;
                    least[i] = least[i].min(g.lay(0, 24).per);
                    if through.is_none() && g.members(0).iter().all(|&k| g.soldiers[k].x > 140.0 * sc) {
                        through = Some(step);
                    }
                }
                println!("{shape:?} seed {seed} squeeze {squeeze}: {own} abreast, cut to {}, {} steps in a column, through at step {through:?}", least[i], col[i]);
                assert!(through.is_some(), "{shape:?} seed {seed} squeeze {squeeze}: all through the door");
                if squeeze {
                    assert!(least[i] < own && least[i] >= pinch_least(24), "{shape:?} seed {seed}: cut from {own} to {}", least[i]);
                    assert!(g.squads[0].dest.is_none() && g.squads[0].pinch == 0.0 && g.lay(0, 24).per == own, "{shape:?} seed {seed}: arrived and opened up");
                }
            }
            assert!(col[1] * 2 < col[0], "{shape:?} seed {seed}: {col:?} steps in a column (uncut, cut)");
        }
    }
}

/// A pinched arc keeps its bend and stands narrower; a guard too tight
/// for its squad at fewer abreast bends wider (`pinch_lay`).
#[test]
fn a_pinched_arc_keeps_its_bend() {
    let mut g = gap_game(&door_map(0.0, 0.0, 0.0), 1, 24);
    g.apply(Cmd::Formation(0, Formation::Arc, 0));
    let own = g.lay(0, 24);
    g.squads[0].pinch = 7.0;
    let cut = g.lay(0, 24);
    assert_eq!((cut.per, cut.bend), (7, own.bend));
    assert!(Formation::Arc.half_width_per(24, cut) < 0.6 * Formation::Arc.half_width_per(24, own));
    g.apply(Cmd::Bend(0, -4.0));
    g.squads[0].pinch = 0.0;
    let guard = g.lay(0, 24);
    g.squads[0].pinch = 5.0;
    let cut = g.lay(0, 24);
    assert!(cut.per == 5 && cut.bend <= guard.bend, "{guard:?} cut to {cut:?}");
}

/// **A pick shows at once** (2026-11-23): a squad standing still takes a
/// new spread or shape where it stands, without being sent anywhere.
#[test]
fn a_standing_squad_forms_up_on_a_pick() {
    let mut g = gap_game(&door_map(0.0, 0.0, 0.0), 2, 12);
    let sc = g.s();
    let m = g.middle(0).unwrap();
    cross(&mut g, (m.0 - 20.0 * sc, m.1), 10.0);
    // As a squad never sent anywhere stands: its members on Hold.
    for k in g.members(0) {
        g.soldiers[k].order = Order::Hold;
    }
    let out = |g: &Game<BigDish>| {
        let m = g.middle(0).unwrap();
        g.members(0).iter().map(|&k| (g.soldiers[k].x - m.0).hypot(g.soldiers[k].y - m.1)).sum::<f32>() / g.members(0).len() as f32 / g.s()
    };
    let (before, at) = (out(&g), g.middle(0).unwrap());
    g.apply(Cmd::Formation(0, Formation::Ring, 4));
    for _ in 0..(6 * g.rules.tps / g.rules.frame_ticks) {
        g.step();
    }
    let after = out(&g);
    let m = g.middle(0).unwrap();
    println!("standing squad of 12: {before:.1} cells out tight, {after:.1} as a wide ring; middle moved {:.1}", (m.0 - at.0).hypot(m.1 - at.1) / sc);
    assert!(after > 1.8 * before, "the squad stood {before} cells out, then {after}");
    assert!((m.0 - at.0).hypot(m.1 - at.1) < 3.0 * sc, "it stayed where it stood");
}

/// A squad steered (WASD) at a bridge from off to one side crosses it
/// funnelling, and one steered along the river bank does not funnel for
/// good: open ground on its far side is room enough.
#[test]
fn a_steered_squad_crosses_a_bridge_and_open_ground_stays_a_blob() {
    let mut g = bridge_game(3, 24);
    let sc = g.s();
    // Toward the bridge's mouth, then straight on east.
    g.apply(Cmd::Steer(0, (1.0, -0.2)));
    let mut funnelled = false;
    for _ in 0..(14.0 * g.rules.tps as f32 / g.rules.frame_ticks as f32) as usize {
        let m = g.middle(0).unwrap();
        if m.0 > 110.0 * sc {
            g.apply(Cmd::Steer(0, (1.0, 0.0)));
        }
        g.step();
        funnelled |= g.columns[0].on;
    }
    let m = g.middle(0).unwrap();
    assert!(funnelled, "funnelled at the bridge");
    assert!(m.0 > 140.0 * sc, "over the bridge: middle at x {}", m.0 / sc);
    // Steered south along the far bank, the river at its side.
    g.apply(Cmd::Steer(0, (0.0, 1.0)));
    let mut on = 0;
    for _ in 0..(5.0 * g.rules.tps as f32 / g.rules.frame_ticks as f32) as usize {
        g.step();
        on += g.columns[0].on as usize;
    }
    let steps = (5.0 * g.rules.tps as f32 / g.rules.frame_ticks as f32) as usize;
    assert!(on < steps / 2, "funnelled {on} of {steps} steps along an open bank");
}

/// Frame cost: the squads' turn (`Game::squad_turn`, which funnels) for
/// 32 soldiers crossing the long door, funnel on and off, mean per step.
#[test]
#[ignore]
fn time_funnel() {
    let (_, m, goal) = gaps().into_iter().find(|g| g.0 == "door6long").unwrap();
    for funnel in [false, true, false, true] {
        let mut g = gap_game(&m, 1, 32);
        g.rules.funnel = funnel;
        let sc = g.s();
        g.apply(Cmd::SquadOrder(0, Order::Move(goal.0 * sc, goal.1 * sc)));
        let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        let (mut t, mut n, mut on) = (0.0f64, 0, 0);
        for _ in 0..(16.0 / dt) as usize {
            // The turn alone on a copy of the step's start: the real step
            // runs it again, so time it on the squads' state as it stands.
            let saved = (g.squads.clone(), g.columns.clone(), g.soldiers.clone(), g.ranks.clone(), g.ranked);
            let t0 = std::time::Instant::now();
            g.squad_turn(dt);
            t += t0.elapsed().as_secs_f64();
            n += 1;
            on += g.columns[0].on as usize;
            (g.squads, g.columns, g.soldiers, g.ranks, g.ranked) = saved;
            g.step();
        }
        println!("funnel={funnel} squad_turn mean {:.1} us over {n} steps ({on} funnelling)", t / n as f64 * 1e6);
    }
}

/// WASD in tight places (owner, 2026-12-03 19:59Z: "sometimes when moving
/// the squad (using WASD) in a tight area, it feels like the movement is
/// fighting against my controls"; 20:16Z: "mostly when going into the area
/// with the slime primary/starting crystal with a wider formation and then
/// moving between the wall and crystal"). Squad 0 of `n` at exact spread
/// `x` is first sent to `start` (30 s, unrecorded), then steered by `keys`
/// (game seconds from then, a direction; (0, 0) lets go) to `end`. For
/// each key held: how soon the squad's middle walks at 0.4 of a soldier's
/// speed the way pressed (`react`, None if never), its mean speed that
/// way over a soldier's (`pace`), and the share of member-steps walking
/// against the key, back along it faster than a quarter of a full step
/// (`against`); and the share of steps in a column.
pub(super) fn steer_segments(m: &map::Map, seed: u64, n: usize, x: f32, start: (f32, f32), keys: &[(f32, (f32, f32))], end: f32) -> (Vec<(Option<f32>, f32, f32)>, f32) {
    let mut g = super::move_tests::move_game(m, seed, n);
    let sc = g.s();
    g.apply(Cmd::Spread(0, x));
    g.apply(Cmd::SquadOrder(0, Order::Move(start.0 * sc, start.1 * sc)));
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    for _ in 0..(30.0 / dt) as usize {
        g.step();
    }
    let mem = g.members(0);
    let full = g.rules.speed * sc * dt;
    let pos = |g: &Game<BigDish>| mem.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect::<Vec<_>>();
    let mid = |p: &[(f32, f32)]| {
        let s = p.iter().fold((0.0, 0.0), |a, q| (a.0 + q.0, a.1 + q.1));
        (s.0 / p.len() as f32, s.1 / p.len() as f32)
    };
    let mut prev = pos(&g);
    let mut out = Vec::new();
    let steps = (end / dt) as usize;
    let mut col = 0;
    // (key, react, pace sum, against, member-steps, steps)
    let mut seg: Option<(usize, Option<f32>, f32, f32, f32, f32)> = None;
    let mut ki = 0;
    for i in 0..=steps {
        let t = i as f32 * dt;
        if ki < keys.len() && keys[ki].0 <= t + 1e-4 || i == steps {
            if let Some((j, react, pace, against, cnt, ns)) = seg.take() {
                if keys[j].1 != (0.0, 0.0) {
                    out.push((react, pace / ns.max(1.0), against / cnt.max(1.0)));
                }
            }
            if i == steps {
                break;
            }
            g.apply(Cmd::Steer(0, keys[ki].1));
            seg = Some((ki, None, 0.0, 0.0, 0.0, 0.0));
            ki += 1;
        }
        g.step();
        col += g.columns[0].on as usize;
        let now = pos(&g);
        if let Some((j, react, pace, against, cnt, ns)) = seg.as_mut() {
            let d = keys[*j].1;
            let l = d.0.hypot(d.1).max(1e-6);
            let d = (d.0 / l, d.1 / l);
            let (m0, m1) = (mid(&prev), mid(&now));
            let v = ((m1.0 - m0.0) * d.0 + (m1.1 - m0.1) * d.1) / full;
            if react.is_none() && v >= 0.4 {
                *react = Some(t + dt - keys[*j].0);
            }
            *pace += v;
            *ns += 1.0;
            for (a, b) in prev.iter().zip(&now) {
                *against += ((((b.0 - a.0) * d.0 + (b.1 - a.1) * d.1) / full) < -0.25) as u32 as f32;
                *cnt += 1.0;
            }
        }
        prev = now;
    }
    (out, col as f32 / steps as f32)
}

/// A map with rock north of dish y 96 and one crystal of radius `r` dish
/// cells whose rim is `gap` dish cells south of the rock at dish x 140:
/// the way between a nest's home crystal and its bowl's wall. The slime's
/// nest is moved far off (dish 240, 150), so nothing fights.
pub(super) fn crystal_gap_map(gap: f32, r: f32) -> map::Map {
    let mut m = map::river(false, false);
    let k = map::MAP_SCALE;
    for y in 0..m.h {
        for x in 0..m.w {
            let dy = (y as f32 + 0.5) / k;
            m.ground[y * m.w + x] = if dy < 96.0 { map::G_ROCK } else { 0 };
        }
    }
    m.items.crystals = vec![
        map::Crystal { x: 140.0 * k, y: (96.0 + gap + r) * k, r: r * k, charge: 512.0 },
        map::Crystal { x: 240.0 * k, y: 150.0 * k, r: 8.0 * k, charge: 384.0 },
    ];
    m.items.moulds = vec![(240.0 * k, 150.0 * k)];
    m
}

fn steer_probe_print(label: &str, maps: &[(String, map::Map, (f32, f32))], keys: &[(f32, (f32, f32))], end: f32) {
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let list = |s: String| s.split(',').map(|x| x.parse::<f32>().unwrap()).collect::<Vec<_>>();
    let ns = list(env("STEER_NS", "8,16,24"));
    let spreads = list(env("STEER_SPREADS", "1,2.4"));
    let seeds = list(env("STEER_SEEDS", "1,2"));
    let mut tot = std::collections::BTreeMap::<String, (f32, f32, f32, f32, f32)>::new();
    for (name, m, start) in maps {
        for &n in &ns {
            for &x in &spreads {
                for &seed in &seeds {
                    let (segs, col) = steer_segments(m, seed as u64, n as usize, x, *start, keys, end);
                    let mut row = format!("{label} {name} n={n:>2} x={x} s={seed}:");
                    for (j, (r, p, a)) in segs.iter().enumerate() {
                        row += &format!(" [{j}] r={} p={p:.2} a={a:.2}", r.map_or(" -- ".into(), |r| format!("{r:.2}")));
                        let e = tot.entry(format!("{name} x={x}")).or_default();
                        e.0 += r.unwrap_or(2.0);
                        e.1 += p;
                        e.2 += a;
                        e.3 += 1.0;
                        e.4 += r.is_none() as u32 as f32;
                    }
                    println!("{row} col={col:.2}");
                }
            }
        }
    }
    for (k, v) in tot {
        println!("TOTAL {label} {k} react={:.2} pace={:.2} against={:.3} never={}", v.0 / v.3, v.1 / v.3, v.2 / v.3, v.4);
    }
}

/// Corridors (`STEER_MAP` widths, 0 for open ground): steered east, west,
/// east, north into its wall, north-east, east, let go.
#[test]
#[ignore]
fn probe_steer_tight() {
    let widths: Vec<f32> = std::env::var("STEER_MAP").unwrap_or("0,6,10".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let maps: Vec<_> = widths.iter().map(|&w| (format!("w={w:>2}"), if w == 0.0 { door_map(0.0, 0.0, 0.0) } else { door_map(w, 30.0, 114.0) }, if w == 0.0 { (100.0, 114.0) } else { (132.0, 114.0) })).collect();
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let keys = [(0.0, (1.0, 0.0)), (3.0, (-1.0, 0.0)), (6.0, (1.0, 0.0)), (8.0, (0.0, -1.0)), (9.5, (R, -R)), (11.0, (1.0, 0.0)), (13.0, (0.0, 0.0))];
    steer_probe_print("corridor", &maps, &keys, 16.0);
}

/// Between a crystal and a wall (`crystal_gap_map`, `STEER_GAPS` dish
/// cells, default 8 and 14; radius 10): from the gap's west mouth steered
/// east through it, west, east, south-east into the crystal, north-east
/// into the wall, east, let go.
#[test]
#[ignore]
fn probe_steer_crystal() {
    let gaps: Vec<f32> = std::env::var("STEER_GAPS").unwrap_or("8,14".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let maps: Vec<_> = gaps.iter().map(|&g| (format!("gap={g:>2}"), crystal_gap_map(g, 10.0), (118.0, 96.0 + g / 2.0))).collect();
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let keys = [(0.0, (1.0, 0.0)), (3.0, (-1.0, 0.0)), (5.0, (1.0, 0.0)), (7.0, (R, R)), (8.5, (R, -R)), (10.0, (1.0, 0.0)), (12.0, (0.0, 0.0))];
    steer_probe_print("crystal", &maps, &keys, 15.0);
}

/// **Steered back between a crystal and a wall, a wide squad turns at
/// once** (owner, 2026-12-03 20:16Z: "moving between the wall and
/// crystal"). 24 soldiers at spread 2.4 in the 8-cell way between a home
/// crystal and rock walk it as a column; steered back, the column turns
/// about (`Game::column_about`). Before, the anchor walked back through
/// its own column while the members ahead of it walked the other way: the
/// squad went backwards (-0.2 of a soldier's speed), 40% of member steps
/// against the key, and never walked the new way in 2 s. Now 0.33 s, 0.8.
#[test]
fn a_column_steered_back_turns_about() {
    let keys = [(0.0, (1.0, 0.0)), (3.0, (-1.0, 0.0)), (5.0, (0.0, 0.0))];
    let (segs, col) = steer_segments(&crystal_gap_map(8.0, 10.0), 1, 24, 2.4, (118.0, 100.0), &keys, 6.0);
    assert!(col > 0.2, "walked the gap as a column: {col}");
    let (react, pace, against) = segs[1];
    assert!(react.is_some_and(|r| r < 0.6) && pace > 0.5 && against < 0.1, "{segs:?}");
}

/// Rock north of dish y 96 and nothing else near: `crystal_gap_map` with
/// its crystal moved far off west (the slime's nest stays, far east).
fn wall_map() -> map::Map {
    let mut m = crystal_gap_map(60.0, 4.0);
    m.items.crystals[0].x = 40.0 * map::MAP_SCALE;
    m
}

/// **Steered slantwise into rock, a squad slides along it** (playtest
/// pathfinding review, 2026-12-11; `Game::steer_slide`). North-east into
/// a wall, then north-west along it. Before, pressed against the wall the
/// anchor aimed 40 cells inside the rock and waited on a new walking map
/// every few steps: north-west it went at 0.35 of its open pace and 6 of 8
/// squads (1 to 40 soldiers) never got to 0.4 of it; now 0.58, all of them
/// within 0.3 s.
#[test]
fn a_squad_steered_into_rock_slides_along_it() {
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let keys = [(0.0, (R, -R)), (5.0, (-R, -R)), (9.0, (0.0, 0.0))];
    for n in [1, 24] {
        let (segs, _) = steer_segments(&wall_map(), 1, n, 1.0, (110.0, 112.0), &keys, 9.0);
        let (react, pace, _) = segs[1];
        assert!(react.is_some_and(|r| r < 0.6) && pace > 0.45, "n={n}: {segs:?}");
    }
}

/// Review probe (2026-12-11, playtest pathfinding review): the owner's own
/// key patterns, on open ground and along a wall (`wall_map`), the squad
/// starting 16 cells south of it. `STEER_PAT` slide, tap, hold or swap.
#[test]
#[ignore]
fn probe_steer_review() {
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let wall = wall_map();
    let maps = vec![("open".to_string(), door_map(0.0, 0.0, 0.0), (100.0, 114.0)), ("wall".to_string(), wall, (110.0, 112.0))];
    let pat = std::env::var("STEER_PAT").unwrap_or("slide".into());
    let keys: Vec<(f32, (f32, f32))> = match pat.as_str() {
        // North-east into the wall and along it, then north-west.
        "slide" => vec![(0.0, (R, -R)), (5.0, (-R, -R)), (10.0, (0.0, 0.0))],
        // Taps east: 0.5 s held, 0.3 s let go.
        "tap" => (0..10).flat_map(|i| [(i as f32 * 0.8, (1.0, 0.0)), (i as f32 * 0.8 + 0.5, (0.0, 0.0))]).collect(),
        // Held east for comparison.
        "hold" => vec![(0.0, (1.0, 0.0)), (8.0, (0.0, 0.0))],
        // Quick swaps east / north-east / east.
        "swap" => (0..10).map(|i| (i as f32 * 0.4, if i % 2 == 0 { (1.0, 0.0) } else { (R, -R) })).chain([(4.0, (0.0, 0.0))]).collect(),
        _ => panic!("STEER_PAT"),
    };
    let end = keys.last().unwrap().0 + 1.0;
    steer_probe_print(&pat, &maps, &keys, end);
}


/// **Column spells while steered** (the 12-11 pathfinding review: near rock
/// a steered squad filed into a column and out again every 0.3 s or so).
/// Per pattern of keys, along the wall (`wall_map`): how many column
/// spells began, their median length, and how many were under 1 s.
#[test]
#[ignore]
fn probe_column_flicker() {
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    type Keys = Vec<(f32, (f32, f32))>;
    let pats: Vec<(&str, Keys)> = vec![
        ("slide", vec![(0.0, (R, -R)), (5.0, (-R, -R)), (10.0, (0.0, 0.0))]),
        ("tap", (0..12).flat_map(|i| [(i as f32 * 0.8, (-1.0, 0.0)), (i as f32 * 0.8 + 0.5, (0.0, 0.0))]).collect()),
        ("swap", (0..12).map(|i| (i as f32 * 0.4, if i % 2 == 0 { (-1.0, 0.0) } else { (-R, -R) })).chain([(4.8, (0.0, 0.0))]).collect()),
        ("hug", vec![(0.0, (0.0, -1.0)), (3.0, (-1.0, 0.0)), (8.0, (1.0, 0.0)), (13.0, (0.0, 0.0))]),
    ];
    for n in [5, 12, 28] {
        for (name, keys) in &pats {
            let (mut spells, mut short, mut lens) = (0, 0, Vec::new());
            for seed in 1..=3 {
                // `FLICKER_MAP=planet:STEP:SEED`: that planet from its landing.
                let spec = std::env::var("FLICKER_MAP").ok();
                let m = spec.as_deref().map_or_else(wall_map, |s| crate::mould::levelgen::spec(s, 1).unwrap().unwrap().1);
                let mut g = super::move_tests::move_game(&m, seed, n);
                let sc = g.s();
                if spec.is_none() {
                    g.apply(Cmd::SquadOrder(0, Order::Move(110.0 * sc, 112.0 * sc)));
                }
                let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
                for _ in 0..(30.0 / dt) as usize {
                    g.step();
                }
                let end = keys.last().unwrap().0 + 2.0;
                let (mut ki, mut on, mut since) = (0, g.columns[0].on, 0.0);
                for i in 0..(end / dt) as usize {
                    let t = i as f32 * dt;
                    if ki < keys.len() && keys[ki].0 <= t + 1e-4 {
                        g.apply(Cmd::Steer(0, keys[ki].1));
                        ki += 1;
                    }
                    g.step();
                    let now = g.columns[0].on;
                    if now && !on {
                        spells += 1;
                        since = t;
                    } else if on && !now {
                        lens.push(t - since);
                        short += (t - since < 1.0) as usize;
                    }
                    on = now;
                }
            }
            lens.sort_by(f32::total_cmp);
            let med = lens.get(lens.len() / 2).copied().unwrap_or(0.0);
            println!("flicker n={n:2} {name:5} spells {spells:3} median {med:.2}s under 1 s {short}");
        }
    }
}

/// **A column lasts** (12-24, `funnel::COLUMN_START`, `COLUMN_HOLD`): 12
/// soldiers on planet 1 steered north-east then north-west from the
/// landing brush past rock; before, 11 column spells in three seeds, 8
/// under a second (most one step long). Now no spell ends within a second.
#[test]
fn a_steered_squad_keeps_its_column_a_second() {
    const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let keys = [(0.0, (R, -R)), (5.0, (-R, -R)), (10.0, (0.0, 0.0))];
    let m = crate::mould::levelgen::spec("planet:1:1", 1).unwrap().unwrap().1;
    let mut g = super::move_tests::move_game(&m, 2, 12);
    let dt = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    for _ in 0..(30.0 / dt) as usize {
        g.step();
    }
    let (mut ki, mut on, mut since, mut short) = (0, g.columns[0].on, 0.0, Vec::new());
    for i in 0..(12.0 / dt) as usize {
        let t = i as f32 * dt;
        if ki < keys.len() && keys[ki].0 <= t + 1e-4 {
            g.apply(Cmd::Steer(0, keys[ki].1));
            ki += 1;
        }
        g.step();
        let now = g.columns[0].on;
        if now && !on {
            since = t;
        } else if on && !now && t - since < 0.99 {
            short.push(t - since);
        }
        on = now;
    }
    assert!(short.is_empty(), "column spells under a second: {short:?}");
}
