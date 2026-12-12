//! **Trees and the squad** (`trees.rs`; the trees thread, 2026-12-04, the
//! owner's card 08:09Z: solid trunks and a canopy that hides the squad's
//! scent, "If you can implement it and make it look natural, go for it").
//! A squad walks through a grove without snagging and no soldier stands in
//! a trunk; a soldier under a leafy crown smells a share of its own and
//! lays no prey trail, under a burnt one its own.

use super::*;
use crate::mould::big::BigDish;
use crate::mould::map;

/// A flat world 1024 x 640 map cells with its landing at (300, 320) and,
/// with `grove`, a grove of crowns of 15 map cells from map x 380 to 620
/// and y 200 to 440: rows 16 cells apart, trunks 18 along a row, each row
/// half a step over from the last (trunks 18 apart, `levelgen`'s groves'
/// closest is 14).
fn grove_map(grove: bool) -> map::Map {
    let (w, h) = (1024, 640);
    let mut trees = Vec::new();
    if grove {
        for (j, y) in (200..=440).step_by(16).enumerate() {
            let off = if j % 2 == 0 { 0.0 } else { 9.0 };
            for x in (380..=620).step_by(18) {
                trees.push(map::Tree { x: x as f32 + off, y: y as f32, r: 15.0, form: map::tree_form::BROADLEAF });
            }
        }
    }
    let items = map::Items {
        crystals: vec![map::Crystal { x: 900.0, y: 80.0, r: 20.0, charge: 384.0 }, map::Crystal { x: 200.0, y: 560.0, r: 20.0, charge: 384.0 }],
        moulds: vec![(960.0, 600.0)],
        landing: Some((300.0, 320.0)),
        walls: Vec::new(),
        moisture: None,
        flora: None,
        trees,
    };
    map::Map { w, h, ground: vec![0u8; w * h], plants: Vec::new(), height: Vec::new(), crag: Vec::new(), scarp: Vec::new(), damp: Vec::new(), scree: Vec::new(), items }
}

/// `grove_map`'s world at the window's scale (2), squad mode, `n`
/// soldiers in squad 0 settled at the landing, trunks `trunk` (dish cells).
fn grove_game(grove: bool, n: usize, trunk: f32, seed: u64) -> Game<BigDish> {
    let d = BigDish::with_map(race_params(seed, 2, 500), &grove_map(grove));
    let mut g = Game::new(d, Rules { squads: true, max_squad: n.max(40), trunk, ..Rules::default() }, seed);
    g.bank = 1e9;
    while g.alive() < n {
        assert!(g.apply(Cmd::Buy));
    }
    for _ in 0..2 * g.rules.tps / g.rules.frame_ticks {
        g.step();
    }
    g
}

/// Squad 0 sent across the grove to map (700, 320): the game seconds until
/// every member stands near the goal (None in 40 s), the nearest any
/// soldier's centre came to a trunk (fine cells), and the steps a soldier
/// stood still before then, a soldier.
fn through_grove(g: &mut Game<BigDish>) -> (Option<f32>, f32, f32) {
    let sc = g.s();
    let to = (700.0 * sc / map::MAP_SCALE, 320.0 * sc / map::MAP_SCALE);
    let trunks = g.world.trees();
    g.apply(Cmd::SquadOrder(0, Order::Move(to.0, to.1)));
    let n = g.members(0).len();
    let near = (g.gap() * (n as f32).sqrt() + 2.0) * sc;
    let t0 = g.time();
    let (mut nearest, mut still, mut arrived) = (f32::MAX, 0usize, None);
    let mut was: Vec<(f32, f32)> = g.members(0).iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect();
    for _ in 0..40 * g.rules.tps / g.rules.frame_ticks {
        g.step();
        let now: Vec<(f32, f32)> = g.members(0).iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect();
        for p in &now {
            for &(c, _) in &trunks {
                nearest = nearest.min((p.0 - c.0).hypot(p.1 - c.1));
            }
        }
        if arrived.is_none() {
            still += now.iter().zip(&was).filter(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3 * sc).count();
            if now.iter().all(|p| (p.0 - to.0).hypot(p.1 - to.1) < near) {
                arrived = Some(g.time() - t0);
            }
        }
        was = now;
    }
    (arrived, nearest, still as f32 / n as f32)
}

/// **A squad threads a grove** (`trees.rs`): 16 and 40 soldiers sent
/// across a grove of 154 trees arrive about as soon as across open ground (within
/// a third more, and 3 s), none stands still on the way much longer than
/// across the open, and none comes inside a trunk's room (a hair under
/// it: a step's slide round a rim ends on it). With trunks off they walk
/// through the trunks.
#[test]
fn a_squad_walks_through_a_grove_round_the_trunks() {
    for (seed, n) in [(1, 16), (2, 16), (1, 40)] {
        let (open, _, open_still) = through_grove(&mut grove_game(false, n, 1.0, seed));
        let mut g = grove_game(true, n, 1.0, seed);
        let room = g.rules.trunk * g.s();
        let (grove, nearest, still) = through_grove(&mut g);
        let (_, off_nearest, _) = through_grove(&mut grove_game(true, n, 0.0, seed));
        eprintln!("seed {seed}, {n} soldiers: open {open:?} s (still {open_still:.1} steps a soldier), grove {grove:?} s (still {still:.1}), nearest a trunk {nearest:.2} fine cells (room {room}), trunks off {off_nearest:.2}");
        let (open, grove) = (open.expect("across the open"), grove.expect("through the grove in 40 s"));
        assert!(grove <= 1.34 * open + 3.0, "seed {seed}: the grove took {grove:.1} s, the open {open:.1} s");
        assert!(still <= open_still + 8.0, "seed {seed}: stood still {still:.1} steps a soldier in the grove, {open_still:.1} in the open");
        assert!(nearest >= 0.95 * room, "seed {seed}: a soldier {nearest:.2} fine cells from a trunk, room {room}");
        assert!(off_nearest < 0.5 * room, "seed {seed}: with trunks off one walks through: {off_nearest:.2}");
    }
}

/// **A canopy hides the squad's scent** (`Rules::canopy`): a soldier under
/// a leafy crown lays `canopy` of the scent of one in the open and no prey
/// trail; under the same tree burnt (its burn byte set, as the GPU's
/// `treeburn` leaves it) it lays its own; with the rule off (1), its own.
#[test]
fn a_soldier_under_a_canopy_smells_less_unless_it_burnt() {
    let units = |bare: bool, canopy: f32| {
        let mut g = grove_game(true, 2, 1.0, 1);
        g.rules.canopy = canopy;
        let sc = g.s();
        let (c, r) = g.world.trees()[0];
        if bare {
            let i = g.world.tree_cells()[0] as usize;
            g.world.tree[i] |= 255 << 16;
        }
        (g.soldiers[0].x, g.soldiers[0].y) = (c.0 + 0.4 * r, c.1);
        (g.soldiers[1].x, g.soldiers[1].y) = (300.0 * sc / map::MAP_SCALE, 320.0 * sc / map::MAP_SCALE);
        g.begin_step();
        let f = &g.flight.as_ref().expect("a frame in flight").f;
        (f.units[0].smell, f.units[0].prey, f.units[1].smell, f.units[1].prey, g.rules.canopy)
    };
    let (under, prey, open, open_prey, k) = units(false, 0.25);
    assert!(open > 0.0 && (under - k * open).abs() <= 1e-4 * open, "under a crown {under}, in the open {open}");
    assert!(!prey && open_prey, "no prey trail under the crown");
    let (under, prey, open, _, _) = units(true, 0.25);
    assert!((under - open).abs() <= 1e-4 * open && prey, "under a burnt tree: {under} against {open}");
    let (under, _, open, _, _) = units(false, 1.0);
    assert!((under - open).abs() <= 1e-4 * open, "the rule off: {under} against {open}");
}

/// **A building clears the trees it stands on** (the owner 12-04 17:29Z:
/// "building through trees should remove them"): a wall along the grove's
/// first row takes that row's trees and leaves the next row (16 map cells
/// off) standing; a turret on a tree takes that tree alone; the soldiers'
/// trunks follow.
#[test]
fn a_building_clears_the_trees_under_it() {
    use super::buildings::Kind;
    let mut g = grove_game(true, 1, 1.0, 3);
    let sc = g.s();
    let at = |x: f32, y: f32| (x * sc / map::MAP_SCALE, y * sc / map::MAP_SCALE);
    let trees = g.world.trees();
    let on = |t: &((f32, f32), f32), y: f32| (t.0 .1 - at(0.0, y).1).abs() < 1.0;
    let row = trees.iter().filter(|t| on(t, 200.0)).count();
    assert!(row > 5, "{row} trees on the first row");
    g.clear_trees_under(Kind::Wall { to: at(630.0, 200.0) }, at(370.0, 200.0));
    let after = g.world.trees();
    assert_eq!(after.len(), trees.len() - row, "the wall's row went, no other");
    assert!(after.iter().all(|t| !on(t, 200.0)));
    let one = *after.iter().find(|t| on(t, 216.0)).unwrap();
    g.clear_trees_under(Kind::Turret, one.0);
    let left = g.world.trees();
    assert_eq!(left.len(), trees.len() - row - 1, "the turret's tree alone");
    assert!(!left.contains(&one));
    g.trunks_ready();
    assert_eq!(g.trunks.at.len(), left.len(), "the soldiers' trunks follow");
}
