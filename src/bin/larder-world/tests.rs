//! The window's tests. Moved out of `larder-world.rs` unchanged (C9,
//! 2026-11-14).

#[test]
fn command_ids_are_one_registry() {
    // Unique and 1..=n, so a clash or a gap fails here, not in play.
    for (i, &(name, id)) in COMMANDS.iter().enumerate() {
        assert_eq!(id as usize, i + 1, "{name} is {id}; command ids run 1, 2, 3, ... in the table");
    }
    // Every building the build page places has exactly one command (the
    // wall is drawn with WALL, a two-click line, not a build_kind).
    use Kind as K;
    let placed = [K::Turret, K::Lure, K::Pump, K::Outpost, K::Siren, K::Mortar];
    for kind in placed {
        let ids: Vec<&str> = COMMANDS.iter().filter(|&&(_, id)| build_kind(id) == Some(kind)).map(|&(n, _)| n).collect();
        assert_eq!(ids.len(), 1, "{} has commands {ids:?}", kind.name());
    }
    // ... and exactly one sprite, the sprites running 0, 1, 2, ... (#161).
    let mut sprites: Vec<u32> = placed.iter().map(|&k| sprite_kind(k).unwrap_or_else(|| panic!("{} has no sprite", k.name()))).collect();
    sprites.sort();
    // 5 is the larder's (`LARDER_SPRITE`) and 6 a pump's rig, the mortar 7.
    let mut want: Vec<u32> = (0..placed.len() as u32 - 1).collect();
    want.push(7);
    assert_eq!(sprites, want, "building sprite kinds clash or skip");
    assert_eq!(LARDER_SPRITE, 5);
}

use super::*;

/// Every shape on the shapes page (`shape=`) is engine keys the race
/// world takes, and only A is today's 5,000 walkers.
#[test]
fn every_shape_is_keys_the_engine_takes() {
    for name in ["a", "b", "c", "d", "e"] {
        let (walkers, keys) = shape_keys(name).unwrap();
        let mut s = race_settings(1, 2, walkers);
        for (k, v) in keys {
            slime_mould::gpu::set(&mut s, k, v).unwrap_or_else(|e| panic!("shape {name}: {k}={v}: {e}"));
        }
        assert_eq!(walkers == 5_000, name == "a", "{name}");
    }
    assert!(shape_keys("f").is_none());
    assert_eq!((Rules::mass_for(5_000, 2), Rules::mass_for(1_250, 1), Rules::mass_for(25_000, 2)), (1.0, 1.0, 0.2));
}

/// **Shape C's peak against one walker a cell** (tech lead on #183,
/// 2026-11-13): `gpu::crowd_holds` checks only the start walkers, and
/// C now grows from 25,000 to its 50,000 slots within about 5 minutes
/// (shared food). Near one walker an open cell, the one-a-cell rule
/// would refuse births and block steps everywhere, not just inside the
/// body, without a word. So every map the window plays at scale 2 must
/// hold C's slots in at most half its open cells, the bound
/// `crowd_holds` sets on the start. At 2026-11-13 the worst is the
/// noise world, 34.8% (143,604 open cells); the designed maps 32.5-34.4%.
/// Inside the body the rule binds by design: that is C's sheet, and
/// what kept a fed mould's food from showing until it was shared
/// (`Reports/fed-mould-2026-11-13/`). No GPU needed.
///
/// At most 55% since 2026-11-29: C's slots went from 50,000 to 75,000
/// (the owner's card "Both: cuts stick, max to 3x"), 48.7-52.2% of these
/// maps' open cells (the noise world the most). Bent on purpose: the
/// slime's crystals set how much of that room it fills (`ceiling.rs`),
/// half the map's cells stay free at its most, and 71,500 slots (2.86
/// times its landing) to keep the old bound would not read differently.
#[test]
fn shape_c_at_its_peak_fills_at_most_half_of_any_map() {
    use slime_mould::gpu::agar_cells;
    use slime_mould::mould::big::BigDish;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Reports/larder-maps-2026-11-11/maps");
    let (walkers, keys) = shape_keys("c").unwrap();
    let mut s = race_settings(1, 2, walkers);
    for (k, v) in keys {
        slime_mould::gpu::set(&mut s, k, v).unwrap();
    }
    assert_eq!(s.capacity, 75_000, "C's slots");
    let mut worst = (0.0f32, String::new());
    for name in ["noise", "fork", "nest", "rim", "flats", "passes"] {
        let agar = if name == "noise" {
            agar_cells(&s, 2, BigDish::new)
        } else {
            let m = Map::load(&dir, name).unwrap();
            agar_cells(&s, 2, |q| BigDish::with_map(q, &m))
        };
        let full = s.capacity as f32 / agar as f32;
        eprintln!("{name}: {agar} open cells at scale 2, C's {} slots fill {:.1}%", s.capacity, 100.0 * full);
        if full > worst.0 {
            worst = (full, name.to_string());
        }
    }
    assert!(worst.0 <= 0.55, "{}: C's slots fill {:.1}% of its open cells", worst.1, 100.0 * worst.0);
}

/// The default mould is shape C, under the keys the command line gave.
#[test]
fn the_default_is_shape_c_under_given_keys() {
    let mut args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, keys: vec![("upkeep".into(), "0.001".into())], voice: true, ..Default::default() };
    default_shape(&mut args);
    assert_eq!(args.walkers, 25_000);
    let mut s = race_settings(1, 2, args.walkers);
    for (k, v) in &args.keys {
        slime_mould::gpu::set(&mut s, k, v).unwrap();
    }
    assert_eq!(args.keys.first().map(|k| k.0.as_str()), Some("upkeep"));
    assert_eq!(args.keys.last(), Some(&("upkeep".to_string(), "0.001".to_string())));
}

/// The window plays the real game: soldiers sent at the core fire,
/// their shots kill walkers, the window draws each shot's ray, and the
/// engine leaves the look's wound where a shot cut (the squad's `cut`
/// pass; before W2c only the stand-in hits wrote it). Skips with no
/// GPU (CI); the cloud's software Vulkan runs it.
#[test]
fn the_window_plays_the_real_game() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, voice: true, ..Default::default() }, (640, 400), &device, &queue).unwrap();
    let step = 1.0 / 15.0;
    // Shots fly as bullets (11-13): a tracer for every leg flown, and
    // the legs that were firings are the shots.
    let (mut rays, mut legs, mut fired) = (0, 0, 0);
    while app.game.as_ref().unwrap().time() < 12.0 {
        plan(app.game.as_mut().unwrap(), "rush");
        app.step(step);
        rays += app.tracers.iter().filter(|t| t.age == 0.0).count();
        let g = app.game.as_ref().unwrap();
        legs += g.last_shots.len();
        fired += g.last_shots.iter().filter(|s| s.fired).count() as u32;
    }
    let g = app.game.as_ref().unwrap();
    assert!(g.shots > 0 && g.killed > 0, "shots {} killed {}", g.shots, g.killed);
    assert_eq!(rays, legs, "a tracer drawn for every leg");
    assert_eq!(fired, g.shots, "the firings are the shots");
    let look = read_back(&device, &queue, &g.world.e.look);
    let wounded = look.chunks_exact(4).filter(|c| c[2] > 0).count();
    assert!(wounded > 0, "no wound in the look after {} shots", g.shots);
    app.prepare();
    let m = app.model(None, None);
    // Card 2 (2026-11-15): attack-move, stop, harvest, guard, the fire
    // button; buy, pump, the rally point, Build (Q) and Tools (E).
    assert_eq!(m.commands.len(), 10);
    assert!(m.end.is_none());
    // The build page, option 1: what you place along the top, the wall
    // among them; the lures' switch, the outpost, the door (walls thread,
    // 11-16) and Back below. (Cancel a build left it: click the building.)
    app.build_page = true;
    let m = app.model(None, None);
    assert_eq!(m.commands.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Turret", "Pump", "Mortar", "Hunter", "Sprayer", "Wall", "Door", "Lure", "Siren", "Lures, sirens on/off", "Outpost", "Back"]);
    assert!(!m.commands[9].ready, "no lures to switch");
}

/// **The tools page works in the window** (2026-11-12): soldiers take
/// tools at the larder between steps, the page lists the five, the germ
/// is ready on the GPU world, as is the sleep gas (both since 11-14), a
/// blast thrown near a soldier is paid, spends a held tool and leaves a
/// crater, and a det cord and a sleep gas cloud do too; Provoke stamps
/// its status on the engine.
#[test]
fn the_window_uses_the_tools() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    for _ in 0..10 {
        app.step(1.0 / 15.0);
    }
    let held: u32 = (0..app.game.as_ref().unwrap().soldiers.len()).map(|k| app.game.as_ref().unwrap().kit.held(k)).sum();
    assert!(held > 0, "soldiers took tools at the larder");
    app.tools_page = true;
    let m = app.model(None, None);
    assert_eq!(m.commands.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Blast", "Det cord", "Mine", "Germ", "Sleep gas", "Provoke", "Still", "Back"]);
    assert!(m.commands[0].ready && m.commands[3].ready && m.commands[4].ready, "blast, germ and gas ready on the GPU");
    let g = app.game.as_mut().unwrap();
    g.bank = 10_000.0;
    let s = g.soldiers[0];
    let k = g.world.scale();
    app.use_tool(Tool::Blast((s.x + 10.0 * k, s.y)));
    app.use_tool(Tool::Cord((s.x - 10.0 * k, s.y + 8.0 * k), (s.x + 10.0 * k, s.y + 8.0 * k)));
    app.use_tool(Tool::Gas((s.x, s.y - 10.0 * k)));
    // Provoke (2026-11-17): a Mind status on the engine.
    app.use_tool(Tool::Provoke((s.x, s.y + 10.0 * k)));
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.kit.uses[0], g.kit.uses[2], g.kit.uses[4], g.kit.uses[6]), (1, 1, 1, 1), "the blast, the cord, the gas and provoke were used");
    assert!(g.world.e.minds, "provoke stamped a Mind status on the GPU");
    assert!(g.bank < 10_000.0, "and paid");
    let cratered = g.world.e.crater_of().iter().filter(|&&c| c > 0.0).count();
    assert!(cratered > 0, "the blast left a crater");
    assert_eq!((0..g.soldiers.len()).map(|k| g.kit.held(k)).sum::<u32>(), held - 4, "four held tools spent");
}

/// Aiming a tool (owner 2026-11-16: a better visual "for aiming and
/// range" when throwing an explosive): the ghost carries a throw from the
/// soldier that would throw, with the kit's reach and the blast's crater
/// and alarm rings; in reach it can go, past it the ghost is red and says
/// how far out, and a building's ghost carries no throw.
#[test]
fn a_tool_is_aimed_with_its_thrower_and_reach() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    for _ in 0..10 {
        app.step(1.0 / 15.0);
    }
    let g = app.game.as_mut().unwrap();
    g.bank = 10_000.0;
    let sc = g.world.scale();
    let reach = g.kit.rules.reach * sc;
    let (k, _) = g.kit.thrower(g, g.larder).expect("a soldier holds a tool");
    let s = g.soldiers[k];
    // Open ground a few cells from the thrower, in reach.
    let near = (0..16).map(|i| i as f32 / 16.0 * std::f32::consts::TAU).map(|a| (s.x + 6.0 * sc * a.cos(), s.y + 6.0 * sc * a.sin())).find(|p| g.world.open(p.0, p.1)).expect("open ground by the squad");
    let m = app.model(None, Some((T_BLAST, near, None)));
    let w = m.throw.as_ref().expect("a blast's ghost is a throw");
    assert!(m.ghost_ok, "in reach it can go: {:?}", m.ghost_note);
    assert_eq!(w.reach, reach);
    assert!((w.from.0 - near.0).hypot(w.from.1 - near.1) <= reach, "thrown from a soldier in reach");
    assert_eq!(w.rings.len(), 2, "the crater and the alarm");
    let far = (s.x + 3.0 * reach, s.y);
    let m = app.model(None, Some((T_BLAST, far, None)));
    assert!(m.throw.is_some() && !m.ghost_ok, "past the reach the ghost is red");
    assert!(m.ghost_note.as_deref().is_some_and(|n| n.contains("out of reach")), "and says so: {:?}", m.ghost_note);
    // A cord lands at its middle.
    let m = app.model(None, Some((T_CORD, (s.x + 4.0 * sc, s.y), Some((s.x - 4.0 * sc, s.y)))));
    assert_eq!(m.throw.as_ref().and_then(|w| w.at), Some((s.x, s.y)));
    let m = app.model(None, Some((TURRET, near, None)));
    assert!(m.throw.is_none(), "a building is not thrown");
}

/// A campaign mission plays its own map and rules, shows its goal as the
/// objective, and ends on its own screen when the squad is lost (a rush
/// into the Flats' mould dies by 0:31 on seed 1).
#[test]
fn a_mission_shows_its_goal_and_its_end() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { seed: 1, scale: 2, walkers: 5000, mission: Some("1-landfall".into()), ..Default::default() }, (640, 400), &device, &queue).unwrap();
    assert_eq!(app.name, "flats");
    assert_eq!(app.game.as_ref().unwrap().bank, 0.0, "the mission's start_bank");
    app.prepare();
    assert!(app.model(None, None).objective.is_some_and(|o| o.starts_with("Grow your squad to")));
    // An idle squad meets nothing by a 1:00 cap. (A rush on the core was
    // lost by 2:00 until the mission's reserve recruit, Larder PR #106:
    // its squad now keeps coming back, and an idle one fires on the
    // mould that reaches it, so neither ends early.)
    app.game.as_mut().unwrap().rules.cap = 60.0;
    let step = 1.0 / 15.0;
    while app.mission.as_ref().unwrap().verdict.is_none() && app.game.as_ref().unwrap().time() < 120.0 {
        app.step(step);
    }
    // Since the Drifter is a real tier (the campaign tiers PR, #115),
    // Landfall's mould is slower and fewer and never reaches the idle
    // squad, which then has no food, no shot and an empty bank: Stuck
    // ends it before the cap. Either is the lost mission this tests.
    let v = app.mission.as_ref().unwrap().verdict.expect("lost by the 1:00 cap");
    use slime_mould::mould::campaign::Cause;
    assert!(matches!(v.cause, Cause::Cap | Cause::Stuck), "{v:?}");
    assert_eq!(v.stars, 0);
    app.prepare();
    // The end screen says the mission is lost (since 11-18 by its cause
    // in the title, in the loss's colour).
    assert!(app.model(None, None).end.is_some_and(|e| e.won == Some(false) && e.stars == Some(0)));
}

/// A GPU for the smoke tests, which skip without one, except in CI:
/// there `MOULDGPU_TEST_GPU=1` (Mesa's software Vulkan), and a missing
/// adapter fails them rather than letting them pass unrun.
fn smoke_gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let g = gpu();
    assert!(g.is_some() || std::env::var("MOULDGPU_TEST_GPU").map_or(true, |v| v != "1"), "MOULDGPU_TEST_GPU=1 but no GPU adapter");
    g
}

/// One smoke round: 60 game seconds through the bench, which does each
/// frame what the window does (the steps through its accumulator, left
/// running while it draws; the sound on tape; the HUD, marks, view and
/// canvas drawn), at 24 frames a second so some steps finish when ready
/// and the rest when the next is due, then the end screen. Scale 1 (a
/// 256 x 160 dish, 1,250 walkers): 5-9 s a round on software Vulkan,
/// against 20-24 s at scale 2 (2026-11-12).
fn smoke(device: &wgpu::Device, queue: &wgpu::Queue, mission: Option<&str>, hand: &str, fast: bool) -> String {
    let args = Args { map: mission.is_none().then(|| "fork".into()), seed: 1, scale: 1, walkers: 1250, voice: true, mission: mission.map(String::from), ..Default::default() };
    let b = Bench { secs: 60.0, hand: hand.into(), fps: 24.0, screen: (320, 200), stamps: false, grid: 0, sound: Some(String::new()), fast, passes: 0, settle: false, squad1: false, spread: true, view: None, viewpasses: 0 };
    let t0 = Instant::now();
    let last = bench(args, &b, device, queue).unwrap_or_else(|e| panic!("{mission:?} {hand}: {e}"));
    eprintln!("smoke {mission:?} {hand}{}: {last} ({:.1} s)", if fast { " fast" } else { "" }, t0.elapsed().as_secs_f32());
    last
}

/// **The window's loop does not panic on any mission** (CI smoke test,
/// 2026-11-12: the integration thread and the technical lead asked for
/// it after #114's window panic, a reserve recruit with no note, reached
/// main, as nothing in CI ran the window's own loop). Every mission file
/// plays 60 game seconds with a player AI style, a different one each
/// (`larder_world_ai`), every other one in fast forward, so frames hold
/// two or three steps (where the recruit's panic lived).
#[test]
fn the_window_plays_every_mission() {
    let Some((device, queue)) = smoke_gpu() else { return };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Reports/larder-campaign-2026-11-12/missions");
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".txt").map(String::from)).collect();
    names.sort();
    assert!(names.len() >= 3, "the missions in {}: {names:?}", dir.display());
    let styles = ["boom", "claim", "strike", "fort", "late"];
    for (i, name) in names.iter().enumerate() {
        let last = smoke(&device, &queue, Some(name), styles[i % styles.len()], i % 2 == 1);
        assert!(last.contains("t "), "{name}: {last}");
    }
}

/// **Every command on the card, pressed every game second, does not
/// panic the window** (the same smoke test's other half): `hand=every`
/// presses each ready command through the window's own `hud_event`, and
/// the unready ones as the HUD sends them, with the squad selected and
/// aimed in turn at the squad, a crystal, the core and the larder. A
/// command a thread adds to the card is pressed with the rest. The
/// squad fires (free fire is on the card), and the round's sound is on
/// tape.
#[test]
fn the_window_takes_every_command() {
    let Some((device, queue)) = smoke_gpu() else { return };
    let last = smoke(&device, &queue, None, "every", false);
    assert!(!last.contains("shots 0,"), "the pressed squad fired: {last}");
    // The card's Build page is pressed open and shut in turn, so its
    // buildings are pressed on alternate seconds (#112's buildings).
    assert!(!last.contains("buildings 0,"), "the pressed squad built: {last}");
}

/// **The player's own mould in the window** (`own=1`, 2026-11-12):
/// every command on the card, Sow and Road with the rest, pressed every
/// game second for 60 game seconds, does not panic it, and the garden's
/// t line reports both moulds.
#[test]
fn the_window_plays_the_players_own_mould() {
    let Some((device, queue)) = smoke_gpu() else { return };
    let args = Args { seed: 1, scale: 1, walkers: 625, own: true, ..Default::default() };
    let b = Bench { secs: 60.0, hand: "every".into(), fps: 24.0, screen: (320, 200), stamps: false, grid: 0, sound: Some(String::new()), fast: false, passes: 0, settle: false, squad1: false, spread: true, view: None, viewpasses: 2 };
    let last = bench(args, &b, &device, &queue).unwrap_or_else(|e| panic!("own=1: {e}"));
    assert!(last.contains("t "), "{last}");
    let app = offscreen(Args { seed: 1, scale: 1, walkers: 625, own: true, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.world.counts_by_side(), (625, 625));
    assert_eq!(g.mould, 625, "the game's mould is the enemy's");
}

/// A recruit's first shot in the same frame it joined (fast forward,
/// or a slow frame holding several steps): its tracer and flash need a
/// note, which `shot_marks` now makes itself.
#[test]
fn a_shot_from_a_soldier_with_no_note_yet_draws() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    let g = app.game.as_mut().unwrap();
    let s = *g.soldiers.last().unwrap();
    g.last_shots = vec![slime_mould::mould::larder_world::Shot { from: (s.x, s.y), to: (s.x + 5.0, s.y), hit: None, killed: 0, by: Some(g.soldiers.len() - 1), turret: None, fired: true, cast: 0, r: 2.0 }];
    app.looks.clear();
    shot_marks(app.game.as_ref().unwrap(), &mut app.tracers, &mut app.looks, None);
    assert_eq!(app.looks.len(), app.game.as_ref().unwrap().soldiers.len());
    assert!(app.looks.last().unwrap().flash > 0.0, "the shot's flash on its soldier");
}

/// The start menu's Sandbox, untouched, plays the round the bare command
/// line plays (shape C on Fork), and its options only add what was moved.
#[test]
fn the_menu_plays_the_command_lines_rounds() {
    use slime_mould::world::start::StartEvent;
    // A bare command line plays the squad mode (owner 2026-11-15 07:57Z: "squad mode is default mode"; `main`).
    let bare = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, voice: true, squads: true, ..Default::default() };
    let mut cli = bare.clone();
    default_shape(&mut cli);
    let mut menu = start_menu(&bare);
    assert!(menu.options.iter().all(|o| o.is_default()), "a bare command line presets nothing");
    let a = round_args(&bare, false, &menu, &StartEvent::Sandbox);
    assert_eq!((a.map.as_deref(), a.walkers, &a.keys, a.round, a.bullet, a.own), (cli.map.as_deref(), cli.walkers, &cli.keys, 0, None, false));
    assert!(a.squads, "the sandbox plays the squad mode by default");
    // A mission keeps its own mould: no shape C keys, no map.
    assert!(menu.missions.len() >= 3, "the campaign's missions are listed");
    assert_eq!(menu.missions[0].stem, "1-landfall");
    let m = round_args(&bare, false, &menu, &StartEvent::Mission(1));
    assert_eq!((m.mission.as_deref(), m.walkers, m.keys.len()), (Some(menu.missions[1].stem.as_str()), 5000, 0));
    // Options moved: they land as the command line's keys would.
    for o in &mut menu.options {
        o.at = o.choices.iter().position(|c| c == match o.key.as_str() { "panic" => "0", "bullet" => "0", "map" => "rim", "rounds" => "split", _ => o.value() }).unwrap();
    }
    let a = round_args(&bare, false, &menu, &StartEvent::Sandbox);
    assert_eq!((a.map.as_deref(), a.bullet, LOADOUTS[a.round].0), (Some("rim"), Some(0.0), "split"));
    assert_eq!(a.keys.last(), Some(&("panic".to_string(), "0".to_string())));
    let m = round_args(&bare, false, &menu, &StartEvent::Mission(0));
    assert_eq!(m.keys, vec![("panic".to_string(), "0".to_string())]);
    // A command line's own value is the preset, and the page's value wins.
    let mut given = bare.clone();
    given.keys.push(("wither".into(), "0".into()));
    let mut menu = start_menu(&given);
    assert_eq!(menu.changed("wither"), Some("0"));
    let w = menu.options.iter_mut().find(|o| o.key == "wither").unwrap();
    w.at = w.default;
    let a = round_args(&given, false, &menu, &StartEvent::Sandbox);
    assert_eq!(a.keys.iter().filter(|k| k.0 == "wither").map(|k| k.1.as_str()).collect::<Vec<_>>(), vec!["0.01"], "reset to C's own");
}

#[test]
fn the_loadout_panel_lights_the_next_cast_and_dims_dead_cards() {
    let r = RoundRules::default();
    let cards = |s: &str, next| gun_cards(&rounds::parse(s).unwrap(), &r, &Rules::default(), next, |c| c != rounds::Card::Germ);
    let lit = |v: &[GunCard]| v.iter().map(|c| c.next).collect::<Vec<_>>();
    // Two casts: quiet+gas, then quiet+blast; the second is next.
    let lull = cards("quiet+gas+quiet+blast", Some(1));
    assert_eq!(lit(&lull), [false, false, true, true]);
    assert_eq!(lull.iter().map(|c| c.kind).collect::<Vec<_>>(), [CardKind::Modifier, CardKind::Payload, CardKind::Modifier, CardKind::Payload]);
    // A modifier takes its payload's colour; a payload has no price a hit
    // (owner 18:38Z: "The bank is just to build the gun"), only its
    // budget cost.
    assert_eq!(lull[0].colour, lull[1].colour);
    assert_ne!(lull[0].colour, lull[3].colour);
    assert!(lull[3].about.ends_with("Budget 3."), "{}", lull[3].about);
    // A card after the last payload casts nothing; flight cards ride every
    // bullet, never lit as a cast and never idle.
    let tail = cards("blast+quiet", Some(0));
    assert_eq!((tail[0].next, tail[1].idle, tail[1].next), (true, true, false));
    // A carried cast lights with its carrier: one shot fires both.
    assert_eq!(lit(&cards("trigger+plain+blast+gas", Some(0))), [true, true, true, false]);
    assert_eq!(lit(&cards("trigger+plain+blast+gas", Some(2))), [false, false, false, true]);
    let lance = cards("pierce+split+blast", Some(0));
    assert_eq!(lance.iter().map(|c| (c.next, c.idle)).collect::<Vec<_>>(), [(false, false), (false, false), (true, false)]);
    // A payload this world cannot cast says so.
    assert!(cards("germ", Some(0))[0].about.contains("Not on this world"));
    // Short words in plain language (owner 11-15 02:57Z: "The text for
    // all the gun cards is too much. They should be simplified and
    // clarified"): one sentence each, at most 60 characters, no kind
    // jargon; the run's rolled bullets a line of numbers more.
    for c in rounds::Card::ALL {
        let (_, kind, words) = card_face(c, &r, &Rules::default());
        let low = words.to_lowercase();
        assert!(words.len() <= 60 && words.matches(". ").count() == 0 && !["payload", "modifier", "trigger", "walker", "mould"].iter().any(|j| low.contains(j)), "{c:?}: {words}");
        assert!(["Bullet", "Next bullet", "Always"].contains(&kind.label()));
    }
    assert_eq!(draw::card_words(rounds::Card::Wide, CardKind::Modifier, "Its hit is 1.6x wider."), "Next bullet: its hit is 1.6x wider.");
    let needle = rounds::Card::Ammo(rounds::Ammo::roll_of(rounds::Shell::Bomb, rounds::Set::Needle, 7, 4));
    let (_, _, words) = card_face(needle, &r, &Rules::default());
    assert!(words.len() <= 120 && words.starts_with("Damage "), "{words}");
    // Every loadout H cycles through draws, each card with a glyph and words.
    for (name, l) in LOADOUTS {
        for c in cards(l, Some(0)) {
            assert!(c.icon.is_some() && !c.about.is_empty() && !c.name.is_empty(), "{name}");
        }
    }
}

/// Rolled bullets in the window (Ctrl+H, `ammo=`): a load fits its gun's
/// budget and slots, and each card shows its glyph and its numbers.
#[test]
fn rolled_bullets_load_within_the_gun_and_show_their_numbers() {
    let r = RoundRules::default();
    for kind in GunKind::ALL {
        let gun = kind.average();
        for n in 0..20 {
            let cards = input::bullet_load(&gun, 1, n, 3);
            assert!(!cards.is_empty() && rounds::fit_gun(cards.clone(), &gun).is_ok(), "{kind:?} load {n}: {}", rounds::name(&cards));
            for (c, face) in cards.iter().zip(gun_cards(&cards, &r, &Rules::default(), Some(0), |_| true)) {
                assert!(face.icon.is_some() && face.kind == CardKind::Payload, "{c:?}");
                if let rounds::Card::Ammo(a) = c {
                    assert_eq!(face.name, a.title());
                    assert!(face.about.contains(&format!("Damage {:.1}", a.damage())), "{}", face.about);
                }
            }
        }
    }
}

/// The opening view (the art director, 11-14: "the camera opens with the
/// squad under it"): the larder is in the middle of the band between the
/// top bar and the bottom panels, at the window's sizes.
#[test]
fn the_opening_camera_frames_the_larder_above_the_bottom_panels() {
    let Some((device, queue)) = gpu() else { return };
    for screen in [(1280, 800), (1920, 1080)] {
        let app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, screen, &device, &queue).unwrap();
        let g = app.game.as_ref().unwrap();
        let (top, bottom) = Hud::insets(screen, app.canvas.as_ref().unwrap().ui);
        let y = app.camera.to_screen(g.larder).1;
        assert!(y > top + 40.0 && y < screen.1 as f32 - bottom - 40.0, "{screen:?}: the larder at y {y:.0}, the band {top:.0}..{:.0}", screen.1 as f32 - bottom);
    }
}

/// The start menu's dish is a run's planet, one of 1 to 4, while the
/// sandbox map is its default and none was given on the command line
/// (Look D, 11-20), and it plays. Skips with no GPU (CI); the cloud's
/// software Vulkan runs it.
#[test]
fn the_menu_dish_is_a_run_planet() {
    let Some((device, queue)) = gpu() else { return };
    let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, voice: true, ..Default::default() };
    let mut app = offscreen(base.clone(), (640, 400), &device, &queue).unwrap();
    app.base = Some((base.clone(), false));
    app.menu = Some(start_menu(&base));
    app.open_menu().unwrap();
    let depth = app.args.run.as_ref().map(|r| r.depth);
    assert!(depth.is_some_and(|d| (1..=4).contains(&d)) && app.mission.is_some() && app.run.is_none(), "{depth:?}");
    for _ in 0..10 {
        app.step(0.1);
    }
    assert!(app.game.as_ref().is_some_and(|g| g.time() > 0.5));
}

/// Turning the sandbox map (or the own mould) on the start menu starts the
/// dish behind it again on that map (owner, 11-14 05:04Z); turning another
/// option, or moving between rows, leaves the dish playing. Skips with no
/// GPU (CI); the cloud's software Vulkan runs it.
#[test]
fn turning_the_map_on_the_menu_switches_the_dish_behind() {
    use slime_mould::world::start::Page;
    let Some((device, queue)) = gpu() else { return };
    let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, voice: true, ..Default::default() };
    let mut app = offscreen(base.clone(), (640, 400), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.menu = Some(start_menu(&base));
    app.open_menu().unwrap();
    app.menu.as_mut().unwrap().show(Page::Options);
    // To the map row, the first on the Planet tab (Options has tabs since
    // 11-15; Right on the Game tab's first row would turn and save the UI
    // size).
    assert_eq!(app.menu.as_ref().unwrap().option("map").unwrap().tab, "Planet");
    // Screen, then Game, then Planet (the Screen tab came first on 11-22).
    app.menu_input(|m| m.key(KeyCode::Tab, true)).unwrap();
    app.menu_input(|m| m.key(KeyCode::Tab, true)).unwrap();
    // Down to Planet and back: no restart (the round's clock runs on).
    for _ in 0..3 {
        app.game.as_mut().unwrap().step();
    }
    let t = app.game.as_ref().unwrap().time();
    app.menu_input(|m| m.key(KeyCode::ArrowDown, true)).unwrap();
    app.menu_input(|m| m.key(KeyCode::ArrowUp, true)).unwrap();
    assert_eq!(app.game.as_ref().unwrap().time(), t, "moving between rows kept the dish");
    // The map row: Right turns Fork to the next map, and the dish is on it.
    let picks = app.menu_input(|m| m.key(KeyCode::ArrowRight, true)).unwrap();
    assert!(picks.is_empty());
    let next = app.menu.as_ref().unwrap().option("map").unwrap().value().to_string();
    assert_ne!(next, "fork");
    assert_eq!((app.args.map.as_deref(), app.name.as_str()), (Some(next.as_str()), next.as_str()));
    assert_eq!(app.game.as_ref().unwrap().time(), 0.0, "a fresh round");
    assert!(app.in_menu(), "still on the menu");
}

/// Y held with the wheel (owner 2026-11-28 03:42Z: split off 1 or 2 or a
/// quarter): a tap still splits off the half, a held Y rolled down to one
/// rings one soldier and letting go splits that one off; the wheel then
/// zooms again. Skips with no GPU (CI).
#[test]
fn holding_y_and_the_wheel_split_off_one_soldier() {
    let Some((device, queue)) = gpu() else { return };
    let args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, (1280, 720), &device, &queue).unwrap();
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e6;
        for _ in 0..7 {
            g.apply(Cmd::Buy);
        }
    }
    let q = app.game.as_ref().unwrap().active.unwrap();
    let n = app.game.as_ref().unwrap().members(q).len();
    assert!(n >= 8, "{n}");
    assert_eq!(squadmode::split_sizes(9), vec![1, 2, 4, 6]);
    assert_eq!(squadmode::split_sizes(2), vec![1]);
    assert!(app.squad_key(squadmode::SPLIT, true, false, false));
    assert_eq!(app.split_count(), Some((n / 2, n)), "the half first");
    assert_eq!(app.split_preview().len(), n / 2);
    for _ in 0..5 {
        assert!(app.split_wheel(-1));
    }
    assert_eq!(app.split_count(), Some((1, n)), "rolled down to one");
    assert_eq!(app.split_preview().len(), 1);
    assert!(app.squad_key(squadmode::SPLIT, false, false, false));
    let g = app.game.as_ref().unwrap();
    let b = g.active.unwrap();
    assert_ne!(b, q);
    assert_eq!((g.members(b).len(), g.members(q).len()), (1, n - 1));
    assert_eq!(app.split_count(), None);
    assert!(!app.split_wheel(1), "let go: the wheel zooms again");
    // A tap on the big squad: the half.
    app.game.as_mut().unwrap().apply(Cmd::Active(q as u8));
    assert!(app.squad_key(squadmode::SPLIT, true, false, false));
    assert!(app.squad_key(squadmode::SPLIT, false, false, false));
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.members(g.active.unwrap()).len(), (n - 1) / 2);
}

/// The squad panel's Split slider (owner 2026-11-30: "I should be able to
/// do it from the HUD"): the panel names both squads for the slider, and
/// the count it shows splits that many off. Skips with no GPU.
#[test]
fn the_squad_panel_splits_off_a_chosen_size() {
    let Some((device, queue)) = gpu() else { return };
    let args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, (1280, 720), &device, &queue).unwrap();
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e6;
        for _ in 0..7 {
            g.apply(Cmd::Buy);
        }
    }
    let q = app.game.as_ref().unwrap().active.unwrap();
    let n = app.game.as_ref().unwrap().members(q).len();
    let panel = app.model(None, None).squads.unwrap();
    let next = app.game.as_ref().unwrap().free_squad().unwrap();
    assert_eq!((panel.soldiers, panel.split_names.clone()), (n, Some((format!("Squad {}", q + 1), format!("Squad {}", next + 1)))));
    app.hud_event(HudEvent::SquadSplitOff(2)).unwrap();
    let g = app.game.as_ref().unwrap();
    let b = g.active.unwrap();
    assert_ne!(b, q);
    assert_eq!((g.members(b).len(), g.members(q).len()), (2, n - 2), "two off, and you command them");
    // Shift as Split comes up (owner 2026-11-30 20:49Z): the most wounded.
    let g = app.game.as_mut().unwrap();
    let hurt: Vec<usize> = g.members(q).into_iter().take(2).collect();
    for &k in &hurt {
        g.soldiers[k].hp = g.rules.hp * 0.3;
    }
    g.apply(Cmd::Active(q as u8));
    app.hud_event(HudEvent::SquadSplitHurt(2)).unwrap();
    let g = app.game.as_ref().unwrap();
    let mut got = g.members(g.active.unwrap());
    got.sort();
    assert_eq!(got, hurt, "the two hurt leave");
}

/// The squad panel (owner, 2026-11-14 08:22Z) in a squad-mode window: Split
/// makes a second row and commands it, a row click commands that squad,
/// Combine brings the other in. Skips with no GPU (CI).
#[test]
fn the_squad_panel_splits_switches_and_combines() {
    let Some((device, queue)) = gpu() else { return };
    let args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, (1280, 720), &device, &queue).unwrap();
    let rows = |app: &App| app.model(None, None).squads.expect("a squad panel in squad mode").rows;
    let r = rows(&app);
    assert_eq!(r.len(), 1);
    assert!(r[0].active && r[0].soldiers >= 2, "{r:?}");
    let all = r[0].soldiers;
    app.hud_event(HudEvent::SquadSplit).unwrap();
    let r = rows(&app);
    assert_eq!((r.len(), r[0].soldiers + r[1].soldiers), (2, all), "{r:?}");
    assert!(r[1].active && !r[0].active, "the new half is commanded: {r:?}");
    app.hud_event(HudEvent::Squad(0)).unwrap();
    assert!(rows(&app)[0].active);
    app.hud_event(HudEvent::SquadCombine).unwrap();
    let r = rows(&app);
    assert_eq!((r.len(), r[0].soldiers), (1, all), "{r:?}");
    // Stable keys (bug sweep's review, 11-14): a squad keeps its digit
    // while it lives. Split twice (squads 1, 2, 3), fold squad 1 into 2:
    // 2 and 3 keep their keys, and 1 picks nothing.
    app.hud_event(HudEvent::SquadSplit).unwrap();
    app.hud_event(HudEvent::SquadSplit).unwrap();
    assert_eq!(app.game.as_ref().unwrap().live_squads(), vec![0, 1, 2]);
    app.game.as_mut().unwrap().apply(Cmd::Merge(1, 0));
    let keys: Vec<String> = rows(&app).iter().map(|r| r.key.clone()).collect();
    assert_eq!(keys, ["2", "3"]);
    let active = |app: &App| app.game.as_ref().unwrap().active;
    assert!(app.squad_key(KeyCode::Digit3, true, false, false));
    assert_eq!(active(&app), Some(2));
    assert!(app.squad_key(KeyCode::Digit2, true, false, false));
    assert_eq!(active(&app), Some(1));
    app.squad_key(KeyCode::Digit1, true, false, false);
    assert_eq!(active(&app), Some(1), "key 1's squad is gone");
    // One key goes through the squads in turn, round from the last
    // (owner, 2026-11-19 16:55Z), Shift back.
    assert!(app.squad_key(squadmode::CYCLE, true, false, false));
    assert_eq!(active(&app), Some(2));
    app.squad_key(squadmode::CYCLE, true, false, false);
    assert_eq!(active(&app), Some(1), "round to the first");
    app.shift = true;
    app.squad_key(squadmode::CYCLE, true, false, false);
    app.shift = false;
    assert_eq!(active(&app), Some(2), "Shift goes back");
    // Past a squad linked with yours (review, 2026-11-20: the cycle stuck
    // on it, already commanded).
    let big = {
        let g = app.game.as_ref().unwrap();
        g.live_squads().into_iter().max_by_key(|&q| g.members(q).len()).unwrap()
    };
    let g = app.game.as_mut().unwrap();
    assert!(g.apply(Cmd::Active(big as u8)));
    let m = g.middle(big).unwrap();
    assert!(g.apply(Cmd::Split(big as u8, m)), "{} in the biggest squad", g.members(big).len());
    let live = app.game.as_ref().unwrap().live_squads();
    assert_eq!(live.len(), 3, "{live:?}");
    let a = active(&app).unwrap();
    let i = live.iter().position(|&q| q == a).unwrap();
    let next = live[(i + 1) % 3];
    assert!(app.game.as_mut().unwrap().apply(Cmd::Link(a as u8, next as u8)));
    app.squad_key(squadmode::CYCLE, true, false, false);
    assert_eq!(active(&app), Some(live[(i + 2) % 3]), "the linked squad is skipped");
    // The build page has no Outpost without the larder.
    app.build_page = true;
    let cmds = app.model(None, None).commands;
    assert!(cmds.iter().any(|c| c.name == "Turret") && !cmds.iter().any(|c| c.name == "Outpost"), "{:?}", cmds.iter().map(|c| &c.name).collect::<Vec<_>>());
    app.build_page = false;
    // The RTS round has no panel.
    let rts = Args { squads: false, ..app.args.clone() };
    let app = offscreen(rts, (640, 400), &device, &queue).unwrap();
    assert!(app.model(None, None).squads.is_none());
}

fn squad_args(squads: bool) -> Args {
    Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, squads, ..Default::default() }
}

/// **A step a command finishes keeps its shots** (bug sweep, 2026-11-14,
/// the owner's "the gun animation gets messed up sometimes"): `Game::apply`
/// finishes the step running on the GPU first, and the window never saw
/// that step, so its bullets' legs, flashes and casts were lost. In the
/// squad mode the cursor sent such a command almost every frame.
#[test]
fn a_step_a_command_finishes_keeps_its_shots() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(false), (320, 200), &device, &queue).unwrap();
    let (mut checked, mut legs) = (0, 0);
    while app.game.as_ref().unwrap().time() < 30.0 && checked < 20 {
        plan(app.game.as_mut().unwrap(), "rush");
        app.step(1.0 / 15.0);
        let g = app.game.as_mut().unwrap();
        if !g.in_flight() {
            g.begin_step();
        }
        // A command lands while the step runs, as a click does.
        g.apply(Cmd::Stance(0, Stance::Free));
        let n = g.last_shots.len();
        let before = app.tracers.len();
        app.step(0.0);
        let drawn = app.tracers.len() - before;
        assert_eq!(drawn, n, "a tracer for every leg of the step the command finished");
        if n > 0 {
            checked += 1;
            legs += n;
        }
    }
    assert!(checked >= 5, "only {checked} steps with shots ({legs} legs)");
}

/// **The squad mode's keys** (bug sweep, 2026-11-14, the owner's playtest:
/// "The shortcuts for harvesting and maybe other things doesn't work", "I
/// cannot zoom in anymore"): the card has no letter on WASD and its G
/// drains a crystal as the squad; Y splits and J joins (they were X and G,
/// over the card's Defend and Harvest); the plain wheel zooms and keeps
/// following the squad, Ctrl + wheel switches squads.
#[test]
fn the_squad_modes_keys_do_what_the_card_says() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    for _ in 0..4 {
        app.game.as_mut().unwrap().apply(Cmd::Buy);
    }
    app.squad_frame(1.0 / 60.0);
    app.prepare();
    let m = app.model(None, None);
    let wasd = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    for page in [(false, false, false), (true, false, false), (false, true, false), (false, false, true)] {
        (app.build_page, app.tools_page, app.form_page) = page;
        let m = app.model(None, None);
        for c in &m.commands {
            assert!(!wasd.contains(&c.key), "{} on {:?} steers instead", c.name, c.key);
        }
    }
    (app.build_page, app.tools_page, app.form_page) = (false, false, false);
    let key_of = |name: &str| m.commands.iter().find(|c| c.name == name).map(|c| c.key);
    assert_eq!(key_of("Drain a crystal"), Some(KeyCode::KeyG));
    assert_eq!(key_of("Attack-move"), Some(KeyCode::KeyR));
    // The fire button (X) and Hold fire (Z) are two buttons (owner
    // 2026-11-21 05:04Z); Formation (T) opens its page.
    assert_eq!(key_of("Defend"), Some(KeyCode::KeyX));
    assert_eq!(key_of("Hold fire"), Some(KeyCode::KeyZ));
    assert_eq!(key_of("Blob, tight"), Some(KeyCode::KeyT));
    // The sixth column (owner 2026-11-21 06:21Z): Heal, Pump and the wall
    // all on the main page.
    assert_eq!(key_of("Heal"), Some(KeyCode::KeyL));
    assert_eq!(key_of("Wall"), Some(KeyCode::KeyV));
    assert!(m.commands.iter().any(|c| c.id == PUMP));
    let mut slots: Vec<(u8, u8)> = m.commands.iter().map(|c| c.slot).collect();
    slots.sort_unstable();
    slots.dedup();
    assert_eq!(slots.len(), m.commands.len(), "one button a slot");
    assert!(m.help_base.as_ref().is_some_and(|h| h.iter().any(|r| r.1.starts_with("Split"))), "F1 lists the squad's keys");
    // G is the card's: it aims a drain, and merges nothing.
    assert!(!app.squad_key(KeyCode::KeyG, true, false, false));
    let (took, _) = app.hud.key(KeyCode::KeyG, true, false, &mut app.camera);
    assert!(took && app.hud.targeting().is_some_and(|t| t.0 == HARVEST), "G aims a drain");
    app.hud.cancel_targeting();
    // Y splits the controlled squad: on letting go, since a held Y picks
    // how many with the wheel (2026-11-28).
    let n = app.game.as_ref().unwrap().live_squads().len();
    assert!(app.squad_key(squadmode::SPLIT, true, false, false));
    assert_eq!(app.game.as_ref().unwrap().live_squads().len(), n, "not while Y is held");
    assert!(app.squad_key(squadmode::SPLIT, false, false, false));
    assert_eq!(app.game.as_ref().unwrap().live_squads().len(), n + 1, "Y split the squad");
    // The wheel zooms (about the squad, still following it); Ctrl + wheel
    // switches squads.
    let (z, active) = (app.camera.zoom, app.game.as_ref().unwrap().active);
    app.ctrl = false;
    assert!(!app.squad_wheel(1));
    assert!(app.squad_zoom(1));
    assert!(app.camera.zoom > z, "the wheel zoomed in: {z} -> {}", app.camera.zoom);
    assert!(app.sq.as_ref().unwrap().follow, "and still follows the squad");
    assert_eq!(app.game.as_ref().unwrap().active, active);
    app.ctrl = true;
    assert!(app.squad_wheel(1));
    assert_ne!(app.game.as_ref().unwrap().active, active, "Ctrl + wheel switched squads");
}

/// **Hold fire is its own toggle, and the Formation page picks a
/// formation** (owner 2026-11-21 05:04Z: "add a formations button to the
/// hud with good formation options. hold fire should be a seperate button
/// from defend vs free fire").
#[test]
fn hold_fire_toggles_apart_from_the_fire_mode_and_the_formation_page_picks() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    for _ in 0..3 {
        app.game.as_mut().unwrap().apply(Cmd::Buy);
    }
    app.squad_frame(1.0 / 60.0);
    let stances = |app: &App| {
        let g = app.game.as_ref().unwrap();
        g.members(g.active.unwrap()).into_iter().map(|k| g.soldiers[k].stance).collect::<Vec<_>>()
    };
    let all = |app: &App, st: Stance| stances(app).iter().all(|&s| s == st);
    assert!(all(&app, Stance::Defend));
    app.hud_event(HudEvent::Command { id: FIRE }).unwrap();
    assert!(all(&app, Stance::Free), "the fire button switches to free fire");
    app.hud_event(HudEvent::Command { id: HOLD_FIRE }).unwrap();
    assert!(all(&app, Stance::HoldFire), "hold fire holds");
    assert!(app.model(None, None).commands.iter().any(|c| c.id == HOLD_FIRE && c.on), "and its button shows it on");
    // Switched while held, they keep holding and fire that way once let go.
    app.hud_event(HudEvent::Command { id: FIRE }).unwrap();
    assert!(all(&app, Stance::HoldFire));
    assert!(app.model(None, None).commands.iter().any(|c| c.id == FIRE && c.name == "Defend"));
    app.hud_event(HudEvent::Command { id: HOLD_FIRE }).unwrap();
    assert!(all(&app, Stance::Defend), "let go, back to the mode picked: {:?}", stances(&app));
    // The Formation page (2026-11-28): the four shapes, the current one
    // lit; a pick keeps the page open. The spread is the brackets' (and a
    // drag of the move button's).
    app.hud_event(HudEvent::Command { id: FORM_PAGE }).unwrap();
    let m = app.model(None, None);
    for id in [F_BLOB, F_RING, F_LINE, F_ARC, F_BACK] {
        assert!(m.commands.iter().any(|c| c.id == id), "the page has {id}");
    }
    // Line and column are one shape (owner 2026-11-29 21:12Z card): a
    // short drag along the front rank is the column.
    assert!(!m.commands.iter().any(|c| c.id == F_COLUMN), "no column tile");
    assert!(m.commands.iter().any(|c| c.id == F_BLOB && c.on));
    app.hud_event(HudEvent::Command { id: F_RING }).unwrap();
    let sq = |app: &App| {
        let g = app.game.as_ref().unwrap();
        let s = g.squads[g.active.unwrap()];
        (s.formation, s.spread)
    };
    use slime_mould::mould::larder_world::Formation;
    assert_eq!(sq(&app), (Formation::Ring, 0));
    assert!(app.form_page, "a pick keeps the page open");
    app.hud_event(HudEvent::Command { id: F_LINE }).unwrap();
    assert_eq!(sq(&app), (Formation::Line, 0));
    app.hud_event(HudEvent::Command { id: F_ARC }).unwrap();
    assert_eq!(sq(&app), (Formation::Arc, 0));
    app.hud_event(HudEvent::Command { id: F_RING }).unwrap();
    // The brackets step the spread from the main card, within the steps.
    app.hud_event(HudEvent::Command { id: F_BACK }).unwrap();
    for _ in 0..6 {
        app.squad_key(KeyCode::BracketRight, true, false, false);
    }
    assert_eq!(sq(&app), (Formation::Ring, 4), "] stops at wide");
    assert!(app.model(None, None).commands.iter().any(|c| c.id == FORM_PAGE && c.name == "Ring, wide"));
    app.squad_key(KeyCode::BracketLeft, true, false, false);
    assert_eq!(sq(&app), (Formation::Ring, 3));
}

#[test]
fn the_squad_cameras_follow_keeps_the_squad_in_the_middle() {
    // The bug sweep (2026-11-14): the follow eased from the screen's middle
    // but `centre_on` puts a point in the middle of the band between the
    // UI's insets, so each frame it fell short and the camera came to rest
    // about 100 cells off the squad (clamped at the map's edge), and every
    // zoom in lost it. Steered right for 5 s, zoomed in twice on the way,
    // the squad's middle must stay within 3 cells of the band's middle.
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    let mut worst: f32 = 0.0;
    app.squad_key(KeyCode::KeyD, true, false, true);
    for i in 0..300 {
        if i == 100 || i == 200 {
            assert!(app.squad_zoom(1));
        }
        app.squad_frame(dt);
        app.step(dt);
        let g = app.game.as_ref().unwrap();
        let m = g.active.and_then(|q| g.middle(q)).unwrap();
        let f = app.camera.focus();
        if i >= 10 {
            worst = worst.max((m.0 - f.0).hypot(m.1 - f.1));
        }
        assert!(app.sq.as_ref().unwrap().follow, "frame {i}: the camera stopped following");
    }
    app.squad_key(KeyCode::KeyD, false, false, true);
    let (sx, sy) = app.camera.to_screen(app.game.as_ref().map(|g| g.active.and_then(|q| g.middle(q)).unwrap()).unwrap());
    eprintln!("follow: worst {worst:.2} cells off; squad on screen at ({sx:.0}, {sy:.0}), zoom {}", app.camera.zoom);
    assert!(worst < 3.0, "the camera fell {worst:.1} cells behind the squad");
    assert!((0.0..640.0).contains(&sx) && (0.0..400.0).contains(&sy), "the squad left the screen");
}

/// **No two commands on a page share a slot or a key** (bug sweep,
/// 2026-11-14: the Rally point sat at (2, 2) under the Build button, so
/// only its key reached it). Every page, in the RTS round and the squad
/// mode, with and without the player's own mould.
#[test]
fn every_command_card_page_has_its_own_slots_and_keys() {
    let Some((device, queue)) = gpu() else { return };
    for (squads, own) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut args = squad_args(squads);
        if own {
            (args.own, args.map) = (true, None);
        }
        let mut app = offscreen(args, (640, 400), &device, &queue).unwrap();
        for (build, tools) in [(false, false), (true, false), (false, true)] {
            (app.build_page, app.tools_page) = (build, tools);
            let cmds = app.model(None, None).commands;
            let page = format!("squads {squads}, own {own}, build {build}, tools {tools}");
            for (i, a) in cmds.iter().enumerate() {
                for b in &cmds[i + 1..] {
                    assert_ne!(a.slot, b.slot, "{page}: {} and {} share a slot", a.name, b.name);
                    assert_ne!(a.key, b.key, "{page}: {} and {} share a key", a.name, b.name);
                }
            }
        }
    }
}

/// **The card's Guard reaches a moving squad** (Burn a line's test until
/// the owner removed it, 2026-11-15 19:51Z; the review after the bug sweep,
/// 11-14: an order given soldier by soldier was taken back at the squad's
/// next step). The squad walks to the spot as one and keeps its zone.
#[test]
fn the_cards_guard_reaches_a_moving_squad() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_key(KeyCode::KeyD, true, false, true);
    for _ in 0..30 {
        app.squad_frame(dt);
        app.step(dt);
    }
    app.squad_key(KeyCode::KeyD, false, false, true);
    let at = {
        let g = app.game.as_ref().unwrap();
        let m = g.active.and_then(|q| g.middle(q)).unwrap();
        let sc = g.world.scale();
        g.nearest_standable((m.0 + 6.0 * sc, m.1), 8.0 * sc).unwrap()
    };
    app.hud_event(HudEvent::Point { id: GUARD, at }).unwrap();
    for _ in 0..30 {
        app.squad_frame(dt);
        app.step(dt);
    }
    let g = app.game.as_ref().unwrap();
    let q = g.active.unwrap();
    assert_eq!(g.squads[q].guard, Some(at), "the squad guards the spot");
    for k in g.members(q) {
        assert_eq!(g.guard_zone(k), Some(g.zone_at(at)), "soldier {k} keeps the zone");
    }
}

/// **The minimap in the squad mode** (review after the bug sweep,
/// 2026-11-14): a right click on it sends the squad where it shows, as in
/// the RTS round, and a left click moves the camera, not a volley at the
/// ground hidden behind the minimap.
#[test]
fn the_minimap_sends_the_squad_where_it_shows() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.squad_frame(1.0 / 60.0);
    app.prepare();
    let (x, y, w, h) = app.hud.minimap.expect("the HUD drew a minimap");
    let c = (x as f32 + w as f32 * 0.8, y as f32 + h as f32 * 0.3);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    let shows = app.hud.on_minimap(c).unwrap();
    assert!(!app.squad_button(Button::Left, true), "a left click on the minimap is the controls' (the camera)");
    assert!(app.game.as_ref().unwrap().squads.iter().all(|q| q.fire.is_none()), "and fires nothing");
    app.squad_button(Button::Left, false);
    assert!(app.squad_button(Button::Right, true));
    let g = app.game.as_ref().unwrap();
    let d = g.squads[g.active.unwrap()].dest.expect("the squad was sent");
    let sc = g.world.scale();
    assert!((d.0 - shows.0).hypot(d.1 - shows.1) <= 8.0 * sc, "sent to {d:?}, the minimap shows {shows:?}");
}

/// **A steady bottom bar** (owner, 11-14 20:19Z: "the bottom hud menu
/// changes totally when you zoom in because of the minimap"): zoomed all
/// the way out or in close, the minimap is drawn and every bottom panel
/// is where it was.
#[test]
fn the_bottom_bar_and_minimap_stay_put_at_every_zoom() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (1280, 800), &device, &queue).unwrap();
    let mut bars = Vec::new();
    for zoom in [0.0f32, 24.0] {
        let mid = (640.0, 400.0);
        app.camera.zoom_to(zoom.max(app.camera.fit()), mid);
        assert_eq!(app.camera.sees_all(), zoom == 0.0);
        app.squad_frame(1.0 / 60.0);
        app.prepare();
        assert!(app.hud.minimap.is_some(), "zoom {zoom}: a minimap");
        bars.push((app.hud.bottom, app.hud.minimap_box, app.hud.minimap));
    }
    assert_eq!(bars[0], bars[1], "the bar zoomed out and zoomed in");
}

/// A turret's look follows the game (owner's playtest 11-14 08:15Z:
/// "turrets need to look better"): its shot turns the head down the shot's
/// line and kicks it; between shots it turns toward its aim at
/// `TURRET_TURN`; its lamp is red only when the bank can't pay for a shot.
#[test]
fn a_turret_faces_its_shot_and_its_lamp_is_the_game_state() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    let g = app.game.as_mut().unwrap();
    let at = (g.larder.0 + 6.0, g.larder.1);
    g.bank += g.build_price(Kind::Turret, at);
    assert!(g.build(Kind::Turret, at));
    let k = g.buildings.len() - 1;
    (g.buildings[k].built, g.buildings[k].hp) = (1.0, g.buildings[k].max_hp);
    g.last_shots = vec![slime_mould::mould::larder_world::Shot { from: at, to: (at.0, at.1 + 5.0), hit: None, killed: 0, by: None, turret: None, fired: true, cast: 0, r: 2.0 }];
    app.blooks.clear();
    turret_fired(app.game.as_ref().unwrap(), &mut app.blooks);
    let t = app.blooks[k];
    assert!((t.facing - std::f32::consts::FRAC_PI_2).abs() < 1e-4 && t.shot == TURRET_SHOT, "down its shot, kicking: {} {}", t.facing, t.shot);
    // Aim to the right: a tenth of a second turns it TURRET_TURN / 10.
    let g = app.game.as_mut().unwrap();
    (g.buildings[k].aim, g.buildings[k].dense) = (Some((at.0 + 5.0, at.1)), g.rules.aim_min);
    turn_turrets(app.game.as_ref().unwrap(), &mut app.blooks, 0.1);
    assert!((app.blooks[k].facing - (std::f32::consts::FRAC_PI_2 - TURRET_TURN * 0.1)).abs() < 1e-4);
    let g = app.game.as_mut().unwrap();
    assert_eq!(turret_state(g, &g.buildings[k]), TURRET_TRACKING);
    g.rules.price = 1.0;
    g.bank = 0.5;
    assert_eq!(turret_state(g, &g.buildings[k]), TURRET_DRY);
    (g.bank, g.buildings[k].aim) = (10.0, None);
    assert_eq!(turret_state(g, &g.buildings[k]), TURRET_IDLE);
}

/// A step's notes for the building looks (11-14): a siren that called
/// shows its call, a load banked at an outpost flares the outpost and not
/// the larder (one banked at the larder flares the larder), and the slime's
/// bite makes a soldier flinch from the side it came from once
/// `FLINCH_HP` of damage is done.
#[test]
fn a_step_shows_a_siren_call_a_bank_at_an_outpost_and_a_bite() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    let g = app.game.as_mut().unwrap();
    let home = g.larder;
    let mut stand = |kind: Kind, at: (f32, f32)| {
        g.bank += g.build_price(kind, at);
        assert!(g.build(kind, at), "{} at {at:?}: {:?}", kind.name(), g.build_blocked(kind, at));
        let k = g.buildings.len() - 1;
        (g.buildings[k].built, g.buildings[k].hp) = (1.0, g.buildings[k].max_hp);
        k
    };
    let siren = stand(Kind::Siren, (home.0 + 6.0, home.1));
    let post = stand(Kind::Outpost, (home.0 - 14.0, home.1));
    let at = g.buildings[post].at;
    (g.buildings[siren].working, g.buildings[siren].on) = (true, true);
    (g.soldiers[0].x, g.soldiers[0].y, g.soldiers[0].carry) = (at.0 + 1.0, at.1, 0.0);
    app.looks.clear();
    join_looks(app.game.as_ref().unwrap(), &mut app.looks);
    app.looks[0].carry = 5.0;
    let mut banked = 0.0;
    step_notes(app.game.as_ref().unwrap(), &mut app.blooks, &mut app.looks, &mut banked);
    assert_eq!(app.blooks[siren].call, SIREN_CALL, "the siren's call");
    assert!(app.blooks[post].bank == BANKED && banked == 0.0, "the outpost flares, not the larder: {} {banked}", app.blooks[post].bank);
    let g = app.game.as_mut().unwrap();
    (g.soldiers[0].x, g.soldiers[0].y) = g.larder;
    app.looks[0].carry = 5.0;
    step_notes(app.game.as_ref().unwrap(), &mut app.blooks, &mut app.looks, &mut banked);
    assert_eq!(banked, BANKED, "a load at the larder flares the larder");
    // Bitten from the right: under FLINCH_HP no flinch, past it one.
    let g = app.game.as_mut().unwrap();
    let s = &mut g.soldiers[0];
    (s.touching, s.aim, s.hp) = (3, Some((s.x + 5.0, s.y)), app.looks[0].hp - 0.5 * FLINCH_HP);
    step_notes(app.game.as_ref().unwrap(), &mut app.blooks, &mut app.looks, &mut banked);
    assert_eq!(app.looks[0].flinch, 0.0, "a nibble under FLINCH_HP");
    app.game.as_mut().unwrap().soldiers[0].hp -= 0.6 * FLINCH_HP;
    step_notes(app.game.as_ref().unwrap(), &mut app.blooks, &mut app.looks, &mut banked);
    assert!(app.looks[0].flinch == FLINCH && app.looks[0].bite.abs() < 1e-4, "flinch {} from {}", app.looks[0].flinch, app.looks[0].bite);
}

fn run_base() -> Args {
    Args { map: Some("fork".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }
}

/// A run's level plays as a mission would: no sandbox map, the level's seed and walkers, and the run; the
/// sandbox after it is no run.
#[test]
fn the_menu_starts_a_runs_level_like_a_mission() {
    use slime_mould::world::start::StartEvent;
    let base = run_base();
    let menu = start_menu(&base);
    let mut r = Run::new(9);
    r.depth = 3;
    let a = run_args(&base, &menu, &r);
    let l = r.level();
    assert_eq!((a.map.as_deref(), a.mission.as_deref(), a.own, a.seed, a.keys.len()), (None, None, false, l.seed, 0));
    // Shape C's walkers by the level, whatever the base's (its keys go on
    // in `start`, under the tier's: `run_shape`).
    assert_eq!(a.walkers, run_walkers(l.walkers));
    assert_eq!(run_walkers(1.0), 25_000);
    assert_eq!(a.run.as_ref().map(|r| r.depth), Some(3));
    let mut cli = base.clone();
    cli.run = Some(r);
    assert!(round_args(&cli, false, &menu, &StartEvent::Sandbox).run.is_none(), "the sandbox is not a run");
    // The shop page shows what the run sells, by group.
    let shop = shop_of(&Run::new(1));
    assert!(shop.heading.starts_with(&format!("Planet 1 of {}", slime_mould::mould::run::PLANETS)), "{}", shop.heading);
    // The plain gun turret, owned from planet 1 (2026-11-27), on the
    // Owned tab, and in loadout 2 on the row of loadouts, quick to build.
    assert!(shop.loadouts.iter().any(|l| l.n == 2 && l.holds == "Sentry" && l.quick.is_some_and(|q| q.1 == Some(1))));
    assert!(shop.rows.iter().any(|row| row.group == slime_mould::world::start::OWNED && row.name.starts_with("Sentry")), "{:?}", shop.rows.iter().map(|r| (&r.group, &r.name)).collect::<Vec<_>>());
}

/// **A run in the window** (needs a GPU; the cloud's software Vulkan runs
/// it): planet 1 is Flats with the Drifter and its goal, locked buildings
/// show locked, a won level carries on to the shop with its points, a
/// buy and the next planet land on planet 2 with the upgrade in its rules,
/// and a lost level ends the run on the main menu. All the way the run's
/// save file (owner 2026-11-22: "a run should always be autosaving") holds
/// the run as it stands, a new window carries on from it, and the lost
/// run's save is gone.
#[test]
fn a_run_plays_a_planet_then_the_shop_then_the_next() {
    use slime_mould::mould::campaign::{Cause, Verdict};
    use slime_mould::mould::run::{reward, ITEMS};
    use slime_mould::world::start::{Page, StartEvent};
    let Some((device, queue)) = gpu() else { return };
    let base = run_base();
    let mut a = base.clone();
    a.run = Some(Run::new(1));
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    let save = std::env::temp_dir().join(format!("larder-run-save-test-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&save);
    app.run_file = Some(save.clone());
    let saved = || Run::from_save(&std::fs::read_to_string(&save).expect("a run save")).unwrap();
    // Planet 1 of the run's seed, the level generator's (#277), at its
    // star map node's world (2026-11-26).
    let spec = |r: &Run| format!("planet:{}:{}", r.map_depth(), r.node().seed);
    assert_eq!(app.name, spec(&Run::new(1)));
    app.prepare();
    let m = app.model(None, None);
    assert!(m.objective.as_deref().is_some_and(|o| o.starts_with("Wipe out every last bit of slime")), "{:?}", m.objective);
    // Turrets and walls are on the build page (Card 2); walls are owned
    // from the start.
    app.build_page = true;
    let m = app.model(None, None);
    let wall = m.commands.iter().find(|c| c.id == WALL).unwrap();
    assert!(wall.why_not.as_deref() != Some("Locked: unlock it in the shop between planets"));
    // The turret buttons are the quick-build slots (2026-11-27): the
    // first holds the plain Sentry (11-28), the others are empty, and the
    // hunter has no button of its own.
    let turret = m.commands.iter().find(|c| c.id == TURRET).unwrap();
    assert!(!turret.locked && turret.name == "Sentry", "{} {:?}", turret.name, turret.why_not);
    let empty = m.commands.iter().find(|c| c.id == MORTAR).unwrap();
    assert!(!empty.ready && empty.name == "Quick build 2", "{}", empty.name);
    assert!(m.commands.iter().all(|c| c.id != HUNTER));
    // The lure is back on a run's build card (owner's card, 2026-11-18
    // 03:03Z), free from the first planet with no unlock (Direction,
    // 08:38Z); the siren and the outpost stay out, so the switch names
    // lures alone.
    let lure = m.commands.iter().find(|c| c.id == LURE).unwrap();
    assert!(!lure.locked, "{:?}", lure.why_not);
    assert_eq!(m.commands.iter().find(|c| c.id == LURES).map(|c| c.name.as_str()), Some("Lures on/off"));
    assert!(m.commands.iter().all(|c| c.id != SIREN && c.id != OUTPOST));
    app.build_page = false;
    // A won level: the end screen carries on to the shop.
    let win = Verdict { cause: Cause::Goal, at: 300.0, stars: 2, best: 1.0 };
    app.mission.as_mut().unwrap().verdict = Some(win);
    let m = app.model(None, None);
    assert_eq!(m.carry_on.as_deref(), Some("On to the shop"));
    app.carry_on().unwrap();
    assert!(app.in_menu());
    // Planet 2 is a fork: the star map first, then the pick's shop.
    assert_eq!(app.menu.as_ref().unwrap().page, Page::Stars);
    let k = app.run.as_ref().unwrap().choices().iter().find(|n| n.k == 0).map_or_else(|| app.run.as_ref().unwrap().choices()[0].k, |n| n.k);
    app.menu_event(StartEvent::Route(k, false)).unwrap();
    let menu = app.menu.as_ref().unwrap();
    assert_eq!(menu.page, Page::Shop);
    assert!(menu.run_live);
    assert_eq!(app.run.as_ref().map(|r| (r.depth, r.points)), Some((2, reward(1, 2))));
    assert_eq!(Some(saved()), app.run.clone(), "the shop's run is saved");
    // Landing shows its card over the shop first (the time between
    // planets, 11-24; the window lands a frame later, `landing_frame`).
    app.show_landing();
    let card = app.menu.as_ref().and_then(|m| m.landing.clone()).expect("the landing card");
    assert_eq!(card.0, format!("Landing on planet 2 of {}", slime_mould::mould::run::PLANETS));
    assert_eq!(card.1, app.run.as_ref().unwrap().planet().name);
    // Buy armour, then land.
    let hp = app.run.as_ref().unwrap().shop().iter().position(|r| r.name == ITEMS[0].name).unwrap();
    app.menu_event(StartEvent::Buy(hp)).unwrap();
    assert_eq!(app.run.as_ref().unwrap().level_of("hp"), 1);
    assert_eq!(saved().level_of("hp"), 1, "a buy is saved at once");
    // A card dragged to the front of the gun (owner 20:32Z): the gun fires
    // it first, and the shop is drawn again with it there.
    app.run.as_mut().unwrap().cards = vec![(rounds::Card::Wide, true), (rounds::Card::Blast, true)];
    let blast = app.run.as_ref().unwrap().shop().iter().position(|r| r.name == "Blast").unwrap();
    app.menu_event(StartEvent::Move(blast, 0)).unwrap();
    assert_eq!(app.run.as_ref().unwrap().gun_text(), "blast+wide");
    let shop = app.menu.as_ref().unwrap().shop.as_ref().unwrap();
    let on: Vec<&str> = shop.rows.iter().filter(|r| r.on && r.area == slime_mould::world::start::ShopArea::Cards).map(|r| r.name.as_str()).collect();
    assert_eq!(on, ["Blast", "Wide"]);
    assert!(app.in_menu(), "a move is no pick of a round");
    // The gun turret's loadout (2026-11-27): a bag card goes on, and the
    // landed game's first quick-build slot carries it while the squad
    // keeps its gun.
    {
        use slime_mould::mould::run::Pick;
        let r = app.run.as_mut().unwrap();
        r.cards.push((rounds::Card::Gas, false));
        assert!(r.pick(Pick::Edit(1)));
        let gas = r.cards.iter().position(|c| c.0 == rounds::Card::Gas).unwrap();
        assert!(r.pick(Pick::Card(gas)));
        assert!(r.pick(Pick::Edit(0)));
        assert_eq!(r.squad_cards(), [rounds::Card::Blast, rounds::Card::Wide]);
    }
    app.menu_event(StartEvent::NextLevel).unwrap();
    assert!(!app.in_menu());
    assert_eq!(app.game.as_ref().unwrap().design_decks[0].map(|d| d.cards()), Some(vec![rounds::Card::Gas]));
    assert_eq!(app.game.as_ref().unwrap().designs[0].map(|d| d.kind), Some(slime_mould::mould::turrets::TurretKind::Gun));
    assert_eq!(app.game.as_ref().unwrap().rounds.round, [rounds::Card::Blast, rounds::Card::Wide]);
    assert_eq!(app.args.run.as_ref().map(|r| r.depth), Some(2));
    assert_eq!(Some(saved()), app.args.run.clone(), "the run as it landed is saved");
    // The game closed mid-planet and opened again: the menu carries on
    // with the run as it landed, on the same planet.
    {
        let mut again = offscreen(run_base(), (1280, 720), &device, &queue).unwrap();
        again.base = Some((run_base(), true));
        again.menu = Some(start_menu(&run_base()));
        again.run_file = Some(save.clone());
        again.load_run();
        assert_eq!(again.run, app.args.run, "the saved run loads");
        let m = again.menu.as_ref().unwrap();
        assert!(m.run_live && m.notice.as_deref().is_some_and(|n| n.starts_with("Your run is saved on planet 2")), "{:?}", m.notice);
        again.menu_event(StartEvent::Run).unwrap();
        assert_eq!(again.menu.as_ref().unwrap().page, Page::Shop, "Back to the run: the shop");
        again.menu_event(StartEvent::NextLevel).unwrap();
        assert_eq!((again.name.clone(), again.args.run.as_ref().map(|r| r.depth)), (spec(app.args.run.as_ref().unwrap()), Some(2)), "the same planet");
        again.run_file = None;
    }
    assert_eq!(app.game.as_ref().unwrap().rules.hp, 1.25 * slime_mould::mould::run::SOLDIER_HP);
    assert_eq!(app.name, spec(app.args.run.as_ref().unwrap()));
    // Loadouts on the planet (owner, 2026-11-19 19:22Z): H opens their
    // panel, paused, nothing for sale; the commanded squad is given the
    // turrets' loadout (Gas, no gun) and fires it once back, the run
    // keeping the choice; a turret's card steps its own loadout and back
    // to the default; opening and closing with nothing picked changes
    // nothing and keeps a pause (review, 2026-11-20).
    {
        use slime_mould::mould::run::Pick;
        app.next_round();
        assert!(app.in_menu() && app.paused && app.fielding(), "H opens the loadout panel, paused");
        let shop = app.menu.as_ref().unwrap().shop.clone().unwrap();
        assert!(shop.field && !shop.rows.iter().any(|r| !r.price.is_empty()), "nothing for sale on a planet");
        let r = app.run.as_mut().unwrap();
        assert_eq!((r.editing, r.field_squad), (0, Some((0, 0))), "it opens on the squad's loadout");
        assert!(r.pick(Pick::Edit(1)) && r.pick(Pick::SquadUses));
        app.menu_event(StartEvent::NextLevel).unwrap();
        assert!(!app.in_menu() && !app.paused && !app.fielding());
        let r = app.args.run.clone().unwrap();
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.squads[0].loadout, 1);
        assert_eq!((g.squads[0].gun, g.squads[0].deck.map(|d| d.cards())), (Some(r.squad_gun(1)), Some(vec![rounds::Card::Gas])), "squad 1 fires loadout 2: the rifle, Gas");
        assert_eq!((r.field, r.editing, r.depth), (false, 1, 2), "the planet's run keeps it");
        assert_eq!(saved(), r, "and so does its save");
        // A turret: its card's Loadout button steps it on, then back.
        let g = app.game.as_mut().unwrap();
        g.bank = 10_000.0;
        let (at, sc) = (g.larder, g.world.scale());
        let spot = (0..64).map(|i| i as f32 * 0.1).flat_map(|a| [12.0f32, 18.0, 24.0].map(|d| (at.0 + d * sc * a.cos(), at.1 + d * sc * a.sin()))).find(|&p| g.build_blocked(Kind::Turret, p).is_none()).expect("ground for a turret");
        assert!(g.apply(Cmd::Build(Kind::Turret, spot)));
        let b = g.buildings.len() - 1;
        g.buildings[b].built = 1.0;
        app.building_sel = Some(b);
        app.hud_event(HudEvent::Command { id: TURRET_LOADOUT }).unwrap();
        let bd = app.game.as_ref().unwrap().buildings[b];
        assert_eq!((bd.loadout, bd.deck.map(|d| d.cards())), (Some(0), Some(r.turret_deck_of(0))), "from the default to loadout 1, fitted to the turrets' rack");
        for _ in 0..r.loadouts.len() {
            app.hud_event(HudEvent::Command { id: TURRET_LOADOUT }).unwrap();
        }
        let bd = app.game.as_ref().unwrap().buildings[b];
        assert_eq!((bd.loadout, bd.deck), (None, None), "back on the turrets' default");
        app.building_sel = None;
        app.paused = true;
        app.next_round();
        app.menu_event(StartEvent::NextLevel).unwrap();
        assert!(app.paused, "paused as before the panel");
        app.paused = false;
        assert_eq!(app.game.as_ref().unwrap().squads[0].loadout, 1, "nothing picked: unchanged");
    }
    // A lost level ends the run.
    app.mission.as_mut().unwrap().verdict = Some(Verdict { stars: 0, cause: Cause::SquadWiped, ..win });
    assert_eq!(app.model(None, None).carry_on.as_deref(), Some("End the run"));
    app.carry_on().unwrap();
    let menu = app.menu.as_ref().unwrap();
    assert!(app.run.is_none() && !menu.run_live && menu.page == Page::Main);
    assert!(menu.notice.as_deref().is_some_and(|n| n.starts_with("The run ended on planet 2")), "{:?}", menu.notice);
    assert!(!save.exists(), "an ended run's save is gone");
}

/// **A save that does not read is moved aside**, never overwritten unseen,
/// and the menu says so; with no save there is no run.
/// **The dev skip** (owner, 2026-11-22 21:36Z: "skip planets and get
/// average amount of gold to spend at the shop"): Options' "Start on
/// planet" 4 starts a new run in planet 4's shop, paid what average wins
/// on planets 1 to 3 pay, and the shop's Dev tab (in Dev mode) skips one more.
#[test]
fn start_on_planet_skips_to_its_shop_with_the_average_pay() {
    use slime_mould::mould::run::{skip_pay, Pick};
    use slime_mould::world::start::{Page, StartEvent};
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(run_base(), (1280, 720), &device, &queue).unwrap();
    app.base = Some((run_base(), true));
    let mut menu = start_menu(&run_base());
    let start = menu.options.iter_mut().find(|o| o.key == "start").expect("the Start on planet option");
    assert_eq!(start.value(), "1", "a run starts on planet 1 by default");
    start.at = start.choices.iter().position(|c| c == "4").unwrap();
    app.menu = Some(menu);
    app.run = None;
    app.menu_event(StartEvent::Run).unwrap();
    assert!(app.in_menu(), "the shop, not a landing");
    // A fork at planet 4: the star map, then its shop (2026-11-26).
    // (A step with one way on from the last pick skips the map.)
    let pick = |app: &mut App| {
        if !app.run.as_ref().unwrap().choosing() {
            return;
        }
        assert_eq!(app.menu.as_ref().unwrap().page, Page::Stars);
        let k = app.run.as_ref().unwrap().choices()[0].k;
        app.menu_event(StartEvent::Route(k, false)).unwrap();
    };
    pick(&mut app);
    assert_eq!(app.menu.as_ref().unwrap().page, Page::Shop);
    let paid = skip_pay(1) + skip_pay(2) + skip_pay(3);
    assert_eq!(app.run.as_ref().map(|r| (r.depth, r.points, r.stars.clone())), Some((4, paid, vec![0, 0, 0])));
    // The skip row is Dev mode's since 11-24.
    app.run.as_mut().unwrap().dev = true;
    let skip = app.run.as_ref().unwrap().shop().iter().position(|r| r.pick == Pick::DevSkip).expect("the shop's skip row");
    app.menu_event(StartEvent::Buy(skip)).unwrap();
    assert_eq!(app.run.as_ref().map(|r| (r.depth, r.points)), Some((5, paid + skip_pay(4))));
    pick(&mut app);
    // On to planet 5: it lands.
    app.menu_event(StartEvent::NextLevel).unwrap();
    assert!(!app.in_menu());
    assert_eq!(app.args.run.as_ref().map(|r| r.depth), Some(5));
}

/// **A run can be ended mid-planet** (owner 2026-11-30: before, only the
/// shop or star map could give a run up, so planet 1 never could): the
/// pause menu's End run, confirmed, gives the run up on planet 1. Its save
/// and the planet's are gone, it is kept on the Past runs page, and the
/// start menu shows with no run to go back to.
#[test]
fn a_run_ends_from_the_pause_menu() {
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-end-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let mut a = base.clone();
    a.run = Some(Run::new(1));
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.run_file = Some(dir.join("run.txt"));
    app.run = app.args.run.clone();
    app.parked = Some(start_menu(&base));
    while app.game.as_ref().unwrap().time() < 3.0 {
        app.step(1.0 / 15.0);
    }
    assert!(app.planet_open());
    app.save_run();
    assert!(dir.join("run.txt").exists());
    app.hud_event(HudEvent::Menu(MenuItem::EndRun)).unwrap();
    assert!(app.in_menu() && app.run.is_none() && app.args.run.is_none());
    assert!(!dir.join("run.txt").exists(), "the run's save is deleted");
    assert!(!dir.join("planet.sav").exists(), "no planet to go back to");
    let m = app.menu.as_ref().unwrap();
    assert!(!m.run_live);
    assert!(m.notice.as_deref().is_some_and(|n| n.starts_with("Run given up on planet 1")), "{:?}", m.notice);
    assert!(m.runs.first().is_some_and(|r| r.end == "given up" && r.depth == 1), "kept on Past runs");
    // In a dev run the pause menu also skips the planet, as the shop does.
    let mut a = base.clone();
    let mut r = Run::new(1);
    r.dev = true;
    a.run = Some(r);
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.run_file = Some(dir.join("run.txt"));
    app.run = app.args.run.clone();
    app.parked = Some(start_menu(&base));
    app.step(1.0 / 15.0);
    assert_eq!(app.model(None, None).pause_skip, Some(1));
    app.hud_event(HudEvent::Menu(MenuItem::SkipPlanet)).unwrap();
    assert!(app.in_menu());
    let r = app.run.as_ref().unwrap();
    assert_eq!((r.depth, r.stars.as_slice()), (2, &[0u8][..]));
    assert!(dir.join("run.txt").exists(), "the run carries on, saved");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A planet left mid-game carries on** (save and resume A, Milestone 2,
/// Direction 2026-11-24; needs a GPU, the cloud's software Vulkan runs
/// it): ten seconds into planet 1 of a run, the pause menu's Main menu
/// writes `planet.sav`; a new window's "Back to the run" lands the planet
/// and reads it, paused, at the same game time with the same soldiers,
/// slime and bank, saving the same bytes again, and the save file is
/// gone. A save of another planet is dropped and the shop opens.
#[test]
fn a_planet_left_mid_game_carries_on() {
    use slime_mould::world::start::StartEvent;
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-planet-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let window = |run: Option<Run>| {
        let mut a = base.clone();
        a.run = run;
        let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
        app.base = Some((base.clone(), true));
        app.run_file = Some(dir.join("run.txt"));
        app
    };
    let mut app = window(Some(Run::new(1)));
    app.run = app.args.run.clone();
    app.parked = Some(start_menu(&base));
    while app.game.as_ref().unwrap().time() < 10.0 {
        app.step(1.0 / 15.0);
    }
    assert!(app.planet_open());
    // The run's play time (`Run::played`) is the frames' time, on both
    // copies of the run.
    let played = app.run.as_ref().unwrap().played;
    assert!(played > 1.0 && app.args.run.as_ref().unwrap().played == played, "{played}");
    app.save_run();
    // The game as it was left (the main menu then plays its own
    // backdrop), and its save to compare with later.
    let tag = app.planet_tag().unwrap();
    // The save finishes a step still running first; so does this.
    app.game.as_mut().unwrap().finish_step();
    let was = app.game.as_ref().unwrap();
    let (t, mould, alive, bank) = (was.time(), was.mould, was.alive(), was.bank);
    app.hud_event(HudEvent::Menu(MenuItem::MainMenu)).unwrap();
    let planet = dir.join("planet.sav");
    assert!(planet.exists(), "Main menu mid-planet saves the planet");
    let left = bincode::deserialize::<(String, Vec<u8>, Option<Tracker>, u64)>(&std::fs::read(&planet).unwrap()).unwrap().1;
    // A new window: the run's note says the planet carries on.
    let mut back = window(None);
    back.menu = Some(start_menu(&base));
    back.load_run();
    assert!(back.menu.as_ref().unwrap().notice.as_deref().is_some_and(|n| n.starts_with("Your run is saved mid-planet 1")), "{:?}", back.menu.as_ref().unwrap().notice);
    back.menu_event(StartEvent::Run).unwrap();
    assert!(!back.in_menu() && back.paused, "Back to the run lands the planet, paused");
    let g = back.game.as_ref().unwrap();
    assert_eq!((g.time(), g.mould, g.alive(), g.bank), (t, mould, alive, bank));
    assert!(!planet.exists(), "a save is read once");
    // The Shots meter counts from the resume, not from a fresh landing
    // (the review, 2026-12-02: the save's kills showed as Other).
    let m = back.run_tally.as_ref().unwrap();
    assert_eq!((m.t0, m.total(), m.fired()), (t, 0, 0), "the meter starts where the planet carries on");
    // The loaded game saves the bytes it was read from.
    assert!(back.game.as_mut().unwrap().save(&tag).unwrap() == left, "the resumed game saves the same bytes");
    // The play time came back with the run, and a paused planet adds none.
    back.step(0.1);
    for r in [back.run.as_ref(), back.args.run.as_ref()] {
        assert!((r.unwrap().played - played).abs() < 0.06, "{} against {played}", r.unwrap().played);
    }
    // Another planet's save (planet 2 of the run) relands fresh: no
    // resume, the shop opens as before.
    back.save_planet();
    assert!(planet.exists());
    let mut other = window(None);
    other.menu = Some(start_menu(&base));
    other.load_run();
    other.run.as_mut().unwrap().depth = 2;
    other.menu_event(StartEvent::Run).unwrap();
    assert!(other.in_menu() && !planet.exists(), "a save of another planet is dropped");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The gun range leaves a run's planet save be** (the review,
/// 2026-12-02; needs a GPU): a run left mid-planet, then the main menu's
/// gun range and its box, then the box's Main menu: `planet.sav` is still
/// there for Back to the run.
#[test]
fn the_gun_range_keeps_a_runs_planet_save() {
    use slime_mould::world::start::StartEvent;
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-range-sav-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let mut a = base.clone();
    a.run = Some(Run::new(1));
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.run_file = Some(dir.join("run.txt"));
    app.run = app.args.run.clone();
    app.parked = Some(start_menu(&base));
    while app.game.as_ref().unwrap().time() < 5.0 {
        app.step(1.0 / 15.0);
    }
    app.save_run();
    app.game.as_mut().unwrap().finish_step();
    app.hud_event(HudEvent::Menu(MenuItem::MainMenu)).unwrap();
    let planet = dir.join("planet.sav");
    assert!(planet.exists(), "left mid-planet");
    app.menu_event(StartEvent::Range).unwrap();
    app.menu_event(StartEvent::NextLevel).unwrap();
    assert!(app.range_box.is_some(), "in the box");
    for _ in 0..10 {
        app.step(1.0 / 15.0);
    }
    app.hud_event(HudEvent::Menu(MenuItem::Restart)).unwrap();
    assert!(planet.exists(), "the box's Restart kept the run's planet");
    app.hud_event(HudEvent::Menu(MenuItem::MainMenu)).unwrap();
    assert!(planet.exists(), "the box's Main menu kept the run's planet");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **An endless game left mid-wave carries on** (the owner, 12-01 15:28Z:
/// "Endless mode should save your run when you quit to resume later";
/// needs a GPU, the cloud's software Vulkan runs it): ten seconds into an
/// endless game, a campaign run held aside, the pause menu's Main menu
/// writes `endless.sav` and leaves the run's save be; a new window's menu
/// says so on the Endless row, and Endless lands the game as it was,
/// paused, saving the same bytes again. Quit with the shop between waves
/// open, it opens again with the same cards; Restart drops the save.
#[test]
fn an_endless_game_left_mid_wave_carries_on() {
    use slime_mould::mould::run::Sale;
    use slime_mould::world::start::StartEvent;
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-endless-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let window = |run: Option<Run>| {
        let mut a = base.clone();
        a.run = run;
        let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
        app.base = Some((base.clone(), true));
        app.run_file = Some(dir.join("run.txt"));
        app
    };
    let mut app = window(Some(Run::endless(5)));
    app.run = app.args.run.clone();
    app.held_run = Some(Run::new(3));
    app.parked = Some(start_menu(&base));
    while app.game.as_ref().unwrap().time() < 10.0 {
        app.step(1.0 / 15.0);
    }
    assert!(app.endless_open() && !app.planet_open());
    // The autosave, once due, writes it in play.
    let save = dir.join(resume::ENDLESS_FILE);
    app.saves.auto = resume::AUTOSAVE_SECS;
    for _ in 0..60 {
        app.step(1.0 / 15.0);
        if app.saves.job.is_none() && save.exists() {
            break;
        }
    }
    app.settle_saves();
    assert!(app.endless_saved().is_some_and(|e| e.fits && e.run.endless && e.panel.is_none()), "the autosave writes endless.sav");
    let tag = app.endless_tag().unwrap();
    app.game.as_mut().unwrap().finish_step();
    let was = app.game.as_ref().unwrap();
    let (t, mould, alive, bank, endless) = (was.time(), was.mould, was.alive(), was.bank, was.endless.clone());
    assert!(endless.is_some(), "the beacon stands from the first second");
    app.hud_event(HudEvent::Menu(MenuItem::MainMenu)).unwrap();
    assert!(save.exists(), "Main menu mid-game saves the endless game");
    assert!(!dir.join("planet.sav").exists() && !dir.join("run.txt").exists(), "the held run's saves are its own");
    assert_eq!(app.run.as_ref().map(|r| (r.seed, r.endless)), Some((3, false)), "the held run is back");
    let left = bincode::deserialize::<(String, Vec<u8>, Option<Tracker>, u64)>(&std::fs::read(&save).unwrap()).unwrap().1;
    // A new window: the Endless row tells the game saved, and Endless
    // carries it on.
    let mut back = window(None);
    back.menu = Some(start_menu(&base));
    back.load_saves();
    let m = back.menu.as_ref().unwrap();
    assert!(m.endless_saved.as_deref().is_some_and(|l| l.starts_with("Carry on your saved game, 0 waves held")), "{:?}", m.endless_saved);
    assert!(m.notice.as_deref().is_some_and(|n| n.contains("Endless carries on")), "{:?}", m.notice);
    back.menu_event(StartEvent::Endless).unwrap();
    assert!(!back.in_menu() && back.paused && back.endless_open(), "Endless lands the saved game, paused");
    let g = back.game.as_ref().unwrap();
    assert_eq!((g.time(), g.mould, g.alive(), g.bank, &g.endless), (t, mould, alive, bank, &endless));
    assert_eq!(back.args.run.as_ref().map(|r| (r.seed, r.endless)), Some((5, true)));
    assert!(back.game.as_mut().unwrap().save(&tag).unwrap() == left, "the resumed game saves the same bytes");
    // The shop between waves open as the window closes: it opens again
    // with its cards, its points and the panel's copy of the run.
    back.open_panel(Some((false, 4, 1)));
    assert!(back.fielding());
    let shop = back.run.clone().unwrap();
    assert_eq!((shop.sale, shop.waves_held), (Some(Sale::Pick), 1));
    back.save_planet();
    let mut again = window(None);
    again.menu = Some(start_menu(&base));
    again.load_saves();
    again.menu_event(StartEvent::Endless).unwrap();
    assert!(again.fielding(), "the shop opens again");
    let r = again.run.as_ref().unwrap();
    assert_eq!((r.sale, r.waves_held, r.points, &r.offers), (shop.sale, 1, shop.points, &shop.offers));
    assert_eq!(again.args.run.as_ref().map(|r| r.points), back.args.run.as_ref().map(|r| r.points), "the game's run is the one before the shop");
    // Closing it plays on; Restart begins a new game and drops the save.
    again.close_loadouts();
    assert!(!again.fielding() && !again.paused);
    again.hud_event(HudEvent::Menu(MenuItem::Restart)).unwrap();
    assert!(!save.exists(), "a restart drops the save");
    // A game the beacon fell in takes its save with it.
    again.save_planet();
    assert!(save.exists());
    again.game.as_mut().unwrap().end = Some(slime_mould::mould::larder::End::Overrun(1.0));
    again.save_planet();
    assert!(!save.exists(), "an ended game is not saved");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **An endless game carries on in another build** (12-01: `play.cmd`
/// pulls main on most launches, and `endless.sav` reads only in its own
/// build): with `endless.sav` gone, `endless.txt` brings the game back on
/// a fresh landing of its map: the waves sent and held, the bank, the
/// beacon's health, the walls and turrets standing, a build phase before
/// the next wave, paused.
#[test]
fn an_endless_game_carries_on_in_another_build() {
    use slime_mould::mould::larder_world::{EndlessPhase, Kind};
    use slime_mould::world::start::StartEvent;
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-endless-board-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let window = |run: Option<Run>| {
        let mut a = base.clone();
        a.run = run;
        let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
        app.base = Some((base.clone(), true));
        app.run_file = Some(dir.join("run.txt"));
        app
    };
    let mut app = window(Some(Run::endless(5)));
    app.run = app.args.run.clone();
    app.parked = Some(start_menu(&base));
    while app.game.as_ref().unwrap().time() < 4.0 {
        app.step(1.0 / 15.0);
    }
    let g = app.game.as_mut().unwrap();
    g.finish_step();
    // A wall and a turret beside the beacon, standing, and waves held.
    g.bank = 50_000.0;
    let at = g.beacon_at().unwrap();
    let mut placed = Vec::new();
    for d in [12.0f32, 18.0, 24.0, 30.0, -12.0, -18.0, -24.0, -30.0] {
        for kind in [Kind::Turret, Kind::Wall { to: (at.0 + d, at.1 + 10.0) }] {
            let p = if matches!(kind, Kind::Wall { .. }) { (at.0 + d, at.1 - 10.0) } else { (at.0 + d, at.1) };
            if placed.iter().filter(|k: &&Kind| std::mem::discriminant(*k) == std::mem::discriminant(&kind)).count() == 0 && g.build(kind, p) {
                let k = g.buildings.len() - 1;
                g.raise(k, 1.0);
                placed.push(kind);
            }
        }
    }
    assert_eq!(placed.len(), 2, "a wall and a turret placed: {placed:?}");
    let e = g.endless.as_mut().unwrap();
    (e.wave, e.held) = (4, 3);
    let beacon = e.beacon;
    g.buildings[beacon].hp *= 0.5;
    let standing = |g: &Game<GpuWorld>| {
        let mut v: Vec<(String, (i32, i32), u8)> = g.buildings.iter().filter(|b| b.alive && b.built >= 1.0 && b.kind != Kind::Beacon).map(|b| (b.kind.name().to_string(), (b.at.0.round() as i32, b.at.1.round() as i32), b.level)).collect();
        v.sort();
        v
    };
    let (was, bank, beacon_hp, army) = (standing(g), g.bank, g.buildings[beacon].hp, g.army());
    app.hud_event(HudEvent::Menu(MenuItem::MainMenu)).unwrap();
    assert!(dir.join(resume::ENDLESS_TEXT).exists() && dir.join(resume::ENDLESS_FILE).exists());
    // Another build: its whole save can't be read.
    std::fs::write(dir.join(resume::ENDLESS_FILE), b"another build").unwrap();
    let mut back = window(None);
    back.menu = Some(start_menu(&base));
    back.load_saves();
    let m = back.menu.as_ref().unwrap();
    assert!(m.endless_saved.as_deref().is_some_and(|l| l.contains("from the wave's start")), "{:?}", m.endless_saved);
    back.menu_event(StartEvent::Endless).unwrap();
    assert!(!back.in_menu() && back.paused && back.endless_open());
    let g = back.game.as_ref().unwrap();
    let e = g.endless.as_ref().unwrap();
    assert_eq!((e.wave, e.held, e.phase), (4, 3, EndlessPhase::Build));
    // A whole first build phase (`EndlessRules::first`, 30 s since 12-14).
    assert!(e.until >= g.time() + g.rules.endless.first - 1.0, "a build phase first");
    assert!((g.bank - bank).abs() < 1.0, "{} against {bank}", g.bank);
    assert!((g.buildings[e.beacon].hp - beacon_hp).abs() < 1.0);
    assert_eq!(standing(g), was, "the buildings stand where they stood");
    assert!(g.army() >= army);
    // Its next save is this build's whole game again.
    back.save_planet();
    assert!(back.endless_saved().is_some_and(|e| e.fits && e.board.is_some()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unreadable_run_save_is_moved_aside() {
    let dir = std::env::temp_dir().join(format!("larder-run-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let save = dir.join("run.txt");
    let aside = dir.join("run-unreadable.txt");
    let _ = std::fs::remove_file(&aside);
    let fresh = || {
        let mut app = App::new(run_base());
        app.menu = Some(start_menu(&run_base()));
        app.run_file = Some(save.clone());
        app
    };
    let _ = std::fs::remove_file(&save);
    let mut app = fresh();
    app.load_run();
    assert!(app.run.is_none() && app.menu.as_ref().unwrap().notice.is_none());
    std::fs::write(&save, "garbage").unwrap();
    let mut app = fresh();
    app.load_run();
    assert!(app.run.is_none() && !save.exists() && std::fs::read_to_string(&aside).unwrap() == "garbage");
    assert!(app.menu.as_ref().unwrap().notice.as_deref().is_some_and(|n| n.contains("could not be read")));
    // A good one round trips through the window's write, and no run left
    // deletes it.
    let mut app = fresh();
    app.run = Some(Run::new(9));
    app.save_run();
    let mut back = fresh();
    back.load_run();
    assert_eq!(back.run, Some(Run::new(9)));
    back.run = None;
    back.save_run();
    assert!(!save.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The gun range in the window** (owner, 11-15 02:55Z: "I need a test
/// environment built where I can play with the guns and cards and
/// bullets"): the start menu's Gun range opens its armory with nothing to
/// pay; two cards taken free (one dragged in front) and The gun range
/// start the sandbox's round armed with them, with no time limit and a
/// bank that does not run dry. H opens the armory over the paused round;
/// a rack gun swapped in and Back arm the squad with it in the same round,
/// and Restart keeps it. Leave the range goes to the main page, and the
/// gun is still built the next time.
/// **A planet won by its last walker carries the run on** (the owner's
/// play, 2026-11-18 17:20Z: winning planet 1 showed only "Play again" and
/// "Main menu"). Since WIN_SHARE is 0 (#487) a win is the Game's own end
/// (`End::MouldWiped`), which a step can reach before the mission looks;
/// the window's next step must still give the mission its verdict, so the
/// end screen carries on to the shop. The same for a wiped squad (#488):
/// the run ends rather than offering "Play again". Either way the play
/// log writes its `end` line.
#[test]
fn a_run_planet_ended_by_the_game_carries_on() {
    use slime_mould::mould::larder::End;
    let Some((device, queue)) = gpu() else { return };
    for (end, label) in [(End::MouldWiped(200.0), "On to the shop"), (End::SquadWiped(200.0), "End the run")] {
        let mut a = run_base();
        a.run = Some(Run::new(1));
        let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
        app.prepare();
        for _ in 0..10 {
            app.step(0.1);
        }
        app.settle();
        // Its play log gets its `end` line too (2026-11-22: a game ended
        // this way returned before the line was written, so most of the
        // owner's won planets logged none).
        let dir = std::env::temp_dir().join(format!("playlog-end-{}-{label}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.txt");
        std::fs::write(&path, "").unwrap();
        app.log_path = Some(path.to_string_lossy().into_owned());
        app.game.as_mut().unwrap().end = Some(end);
        app.step(0.1);
        let v = app.mission.as_ref().unwrap().verdict;
        assert!(v.is_some(), "{end:?}: the mission gave no verdict");
        assert_eq!(v.unwrap().stars > 0, matches!(end, End::MouldWiped(_)), "{end:?}: {v:?}");
        assert_eq!(app.model(None, None).carry_on.as_deref(), Some(label), "{end:?}");
        let log = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(log.lines().filter(|l| l.starts_with("end t=")).count(), 1, "{end:?}: {log}");
    }
}

/// **F9 and the autosave save the game without stopping it** (owner,
/// 2026-11-30: "I would say F9 saves", "Autosaving is also good if you can
/// make it work without pausing my game"): F9 asks for a save, the next
/// step's end takes it and a thread writes it to `play-saves/` beside the
/// play log's folder, with a `save` line in the log; it reads back onto a
/// fresh landing of the planet at the moment it was taken
/// (`LARDER_FROM`'s path). The autosave, once due, writes `planet.sav`.
#[test]
fn saves_in_play_write_the_game_without_stopping_it() {
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-saves-in-play-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("play-logs")).unwrap();
    let base = run_base();
    let window = || {
        let mut a = base.clone();
        a.run = Some(Run::new(1));
        let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
        app.run = app.args.run.clone();
        app.run_file = Some(dir.join("run.txt"));
        app
    };
    let mut app = window();
    let log = dir.join("play-logs").join("log.txt");
    std::fs::write(&log, "").unwrap();
    app.log_path = Some(log.to_string_lossy().into_owned());
    while app.game.as_ref().unwrap().time() < 6.0 {
        app.step(1.0 / 15.0);
    }
    app.drop_note();
    assert_eq!(app.saves.want, Some(resume::SaveFor::Note(1)));
    let mut frames = 0;
    while app.saves.job.is_none() && frames < 100 {
        app.step(1.0 / 15.0);
        frames += 1;
    }
    assert!(app.saves.job.is_some(), "no save taken in {frames} frames");
    app.settle_saves();
    let save = dir.join("play-saves").join("log-note1.sav");
    assert!(save.exists(), "F9's save is beside the play logs");
    let text = std::fs::read_to_string(&log).unwrap();
    let line = text.lines().find(|l| l.starts_with("save t=")).unwrap_or_else(|| panic!("no save line: {text}"));
    assert!(line.contains(" note n=1 ") && line.contains(" mb=") && !line.contains("failed"), "{line}");
    let t: f32 = line["save t=".len()..].split(' ').next().unwrap().parse().unwrap();
    // A fresh landing of the planet reads it, at the note's moment.
    let bytes = std::fs::read(&save).unwrap();
    let tag = resume::save_tag_of(&bytes).unwrap();
    let mut back = window();
    back.read_planet(&bytes, &tag).unwrap();
    let at = back.game.as_ref().unwrap().time();
    assert!((at - t).abs() <= 0.5, "loaded at {at}, saved at {t}");
    // The autosave, once due, writes the run's `planet.sav`.
    app.saves.auto = resume::AUTOSAVE_SECS;
    let mut frames = 0;
    while app.saves.job.is_none() && frames < 100 {
        app.step(1.0 / 15.0);
        frames += 1;
    }
    app.settle_saves();
    let planet = dir.join("planet.sav");
    assert!(planet.exists(), "the autosave writes planet.sav");
    assert!(resume::save_tag_of(&std::fs::read(&planet).unwrap()).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The play log names the loadout (coordinator, 2026-11-18: the logs did
/// not say which cards Scott's gun and turrets carried): the head's `gun=`,
/// `turrets=` and `bought=`, and a `gun t=..` line when the gun's cards
/// change mid-round.
#[test]
fn the_play_log_names_the_gun_and_turret_cards() {
    let Some((device, queue)) = gpu() else { return };
    let mut a = run_base();
    let mut r = Run::new(1);
    r.owned[0] = 2;
    a.run = Some(r);
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.prepare();
    let keys: Vec<(&str, String)> = app.log_loadout();
    let first = slime_mould::mould::run::ITEMS[0].key;
    assert_eq!(keys[..2], [("gun", app.gun_name()), ("turrets", "none".to_string())]);
    // A new run already owns its free items (the walls), so only ours is checked.
    assert!(keys[2].0 == "bought" && keys[2].1.split('+').any(|w| w == format!("{first}2")), "{keys:?}");
    let dir = std::env::temp_dir().join(format!("playlog-loadout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("log.txt");
    std::fs::write(&path, "").unwrap();
    app.log_path = Some(path.to_string_lossy().into_owned());
    app.log_gun = app.gun_name();
    app.game.as_mut().unwrap().rounds.round = rounds::parse("blast+wide").unwrap();
    for _ in 0..30 {
        app.step(0.1);
    }
    let log = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(log.lines().filter(|l| l.starts_with("gun t=") && l.ends_with(" blast+wide")).count(), 1, "{log}");
}

#[test]
fn the_gun_range_builds_a_gun_and_plays_it() {
    use slime_mould::mould::guns::GunKind;
    use slime_mould::mould::run::Pick;
    use slime_mould::world::start::{Page, StartEvent};
    let Some((device, queue)) = gpu() else { return };
    let base = run_base();
    let mut app = offscreen(base.clone(), (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.open_menu().unwrap();
    app.menu_event(StartEvent::Range).unwrap();
    let menu = app.menu.as_ref().unwrap();
    assert!(menu.page == Page::Shop && menu.shop.as_ref().is_some_and(|s| s.range && s.purse == "Free") && !app.armory);
    let row = |app: &App, name: &str, offer: bool| app.range.as_ref().unwrap().shop().iter().position(|r| r.name == name && matches!(r.pick, Pick::Offer(_) | Pick::Gun(_)) == offer).unwrap_or_else(|| panic!("no {name}"));
    app.menu_event(StartEvent::Buy(row(&app, "Standard blast", true))).unwrap();
    app.menu_event(StartEvent::Move(row(&app, "Wide", true), 0)).unwrap();
    let r = app.range.clone().unwrap();
    assert_eq!((r.gun_text().split('+').next(), r.gun().len(), r.points), (Some("wide"), 2, 0));
    // The shop shows them in the gun.
    let shop = app.menu.as_ref().unwrap().shop.as_ref().unwrap();
    assert_eq!(shop.rows.iter().filter(|x| x.on && x.area == slime_mould::world::start::ShopArea::Cards).count(), 2);
    app.menu_event(StartEvent::NextLevel).unwrap();
    assert!(!app.in_menu() && !app.armory && !app.paused);
    let g = app.game.as_ref().unwrap();
    assert!(g.rules.cap >= 3600.0 && g.bank >= 100_000.0, "cap {} bank {}", g.rules.cap, g.bank);
    assert_eq!(g.gun(0), r.carried());
    assert_eq!(g.rounds.cards_of(g, 0), r.gun());
    app.prepare();
    let m = app.model(None, None);
    assert!(!m.clock.contains('/') && m.objective.as_deref().is_some_and(|o| o.starts_with("Gun range")), "{} {:?}", m.clock, m.objective);
    for _ in 0..8 {
        app.step(1.0 / 15.0);
    }
    let t = app.game.as_ref().unwrap().time();
    let minimap = app.view.as_ref().map(|v| v.minimap);
    // H: the armory over the round, paused, the view's own minimap off
    // (the camera stays zoomed in under it).
    app.next_round();
    assert!(app.in_menu() && app.armory && app.paused && app.menu.as_ref().unwrap().page == Page::Shop);
    assert_eq!(app.view.as_ref().map(|v| v.minimap), minimap.map(|_| false));
    let long = app.range.as_ref().unwrap().shop().iter().position(|x| x.name == "Long gun" && matches!(x.pick, Pick::Gun(_))).unwrap();
    app.menu_event(StartEvent::Buy(long)).unwrap();
    assert_eq!(app.range.as_ref().unwrap().carried().kind, GunKind::Long);
    app.menu_event(StartEvent::NextLevel).unwrap();
    assert!(!app.in_menu() && !app.armory && !app.paused);
    assert_eq!(app.view.as_ref().map(|v| v.minimap), minimap, "the minimap as it was");
    let g = app.game.as_ref().unwrap();
    // New gear lays a fresh box on it (the review, 2026-12-02: the
    // upgrades reach its rules, and the numbers start fair).
    assert!(g.time() < t, "a fresh box: {} after {t}", g.time());
    assert!(g.soldiers.iter().all(|s| g.gun(s.squad as usize).kind == GunKind::Long), "every soldier's squad carries it");
    assert_eq!(g.rounds.cards_of(g, 0), r.gun(), "the cards came along");
    // Restart keeps the range's gun.
    app.start().unwrap();
    assert_eq!(app.game.as_ref().unwrap().gun(0).kind, GunKind::Long);
    // Leave the range: the main page over the sandbox, no range round.
    app.next_gun();
    assert!(app.armory);
    app.menu_event(StartEvent::EndRun).unwrap();
    let menu = app.menu.as_ref().unwrap();
    assert!(!app.armory && menu.page == Page::Main && menu.shop.is_none() && app.args.range.is_none());
    // The gun is still built the next time.
    app.menu_event(StartEvent::Range).unwrap();
    let r = app.range.as_ref().unwrap();
    assert_eq!((r.carried().kind, r.gun().len()), (GunKind::Long, 2));
    // Leave from the menu's armory: the main page.
    app.menu_event(StartEvent::EndRun).unwrap();
    assert_eq!(app.menu.as_ref().unwrap().page, Page::Main);
}

/// The gun range from a run's shop (the owner, 2026-12-01 21:02Z: "When
/// started from the shop, you can only test the guns/cards in the shop"):
/// the box plays the planet ahead's slime with the run's gear; its armory
/// holds only the shelf's offers, free, and no rolls; what is bought there
/// is never the run's; Back to the shop leaves the run as it was, and the
/// main menu's Gun range is its own armory again.
#[test]
fn a_runs_shop_opens_the_range_on_its_offers_and_keeps_nothing() {
    use slime_mould::mould::run::Pick;
    use slime_mould::world::start::{Page, StartEvent};
    let Some((device, queue)) = gpu() else { return };
    let base = run_base();
    let mut app = offscreen(base.clone(), (1280, 720), &device, &queue).unwrap();
    app.base = Some((base.clone(), true));
    app.open_menu().unwrap();
    let mut r = Run::new(9);
    r.points = 500;
    r.restock();
    app.run = Some(r);
    app.show_shop();
    let before = app.run.clone().unwrap();
    let shop = app.menu.as_ref().unwrap().shop.as_ref().unwrap();
    assert!(shop.to_range && !shop.range, "a run's shop offers the range");
    app.menu_event(StartEvent::ShopRange).unwrap();
    assert!(!app.in_menu() && !app.paused, "into the box");
    let spec = app.range_box.as_ref().map(|b| b.spec).unwrap();
    assert_eq!((spec.tier, spec.curve), (before.level().tier, before.level().curve), "the planet ahead's slime");
    assert!(app.range.as_ref().is_some_and(|t| t.from_shop && t.offers == before.offers));
    assert_eq!(app.run.as_ref(), Some(&before), "the run waits in its shop");
    // The armory: the shelf's offers, free, and none of the range's rolls.
    app.open_armory();
    let shop = app.menu.as_ref().unwrap().shop.as_ref().unwrap();
    assert!(shop.range && shop.from_shop && shop.purse == "Free");
    let rows = app.range.as_ref().unwrap().shop();
    assert!(!rows.iter().any(|x| matches!(x.pick, Pick::DevReroll | Pick::DevDepth(_) | Pick::EmptyGun | Pick::EmptyBag)), "no rolls from a shop");
    let k = rows.iter().position(|x| x.pick == Pick::Offer(0)).expect("the shelf's first offer");
    app.menu_event(StartEvent::Buy(k)).unwrap();
    assert_eq!(app.range.as_ref().unwrap().cards.len(), before.cards.len() + 1, "taken free on the copy");
    assert_eq!(app.run.as_ref(), Some(&before), "and not the run's");
    // Back to the shop: the run as it was, its shop again.
    app.menu_event(StartEvent::EndRun).unwrap();
    let m = app.menu.as_ref().unwrap();
    assert!(m.page == Page::Shop && m.shop.as_ref().is_some_and(|s| !s.range && s.to_range), "back in the run's shop");
    assert_eq!(app.run.as_ref(), Some(&before));
    assert!(app.range.is_none() && !app.armory);
    // The main menu's Gun range is the free armory, not the shop's.
    app.menu_event(StartEvent::Range).unwrap();
    assert!(app.range.as_ref().is_some_and(|r| r.range && !r.from_shop));
}

/// CI's curve plays `scripts/run-bot-plan.txt`'s plan and the window's
/// `runbot=` plays `runbot::PLAN`: the two stay one plan.
#[test]
fn the_run_bots_plan_is_the_one_ci_plays() {
    let file = include_str!("../../../scripts/run-bot-plan.txt");
    let line = file.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'));
    assert_eq!(line, Some(runbot::PLAN), "scripts/run-bot-plan.txt and runbot::PLAN differ");
}

/// **The run bot plays planet 1 to a verdict** (the Engine and tools lane's
/// job 4: the run bot in CI in place of smoke rounds of a fixed length).
/// Run seed 1's planet 1 at the window's own scale, with the run bot's
/// plan (`runbot::PLAN`, the strategy bot since 2026-11-20), through the
/// window's own steps (`league::play`): the planet reaches a verdict (no
/// soft lock: the play gives up a minute past the clock, `how=open`) and
/// does not end in under a minute. A win is not asserted, so a change to
/// the balance never turns CI red (the owner's "balance never blocks");
/// the league line says how it went. On 2026-11-18 the old bot won it at
/// 2:48 with 2 stars in 78 s on the cloud's software Vulkan. Planets 2 and
/// 3 cost minutes each, so they run after each landing instead
/// (`.github/workflows/run-bot.yml`).
#[test]
fn the_window_plays_planet_1_with_the_run_bot() {
    let Some((device, queue)) = smoke_gpu() else { return };
    let base = Args { seed: 1, scale: 2, walkers: 5000, ..Default::default() };
    let mut r = Run::new(1);
    r.restock();
    let t0 = Instant::now();
    let p = league::play(&base, &r, league::stage(runbot::PLAN, 1), 0.0, &device, &queue).unwrap();
    eprintln!("run bot: {} ({:.0} s)", p.line, t0.elapsed().as_secs_f32());
    assert_ne!(p.how, "open", "no verdict by the clock and a minute: a soft lock: {}", p.line);
    assert!(p.secs >= 60.0, "planet 1 ended in under a minute: {}", p.line);
}

/// The run bot's shop buys the bullet and the card planet 2 asks for (a
/// Torch, then Tinder, for the Sprawler) and spends what is left on the
/// squad. Before 2026-11-20 it bought the Tinder alone, which kills nothing
/// without fire; with both, planet 1's 250 points leave too few for a squad
/// item on run seed 1.
#[test]
fn the_run_bots_shop_spends_its_points() {
    for seed in 1..=3 {
        let mut r = Run::new(seed);
        r.restock();
        r.won(2);
        let points = r.points;
        let bought = runbot::shop(&mut r);
        assert!(bought.first().is_some_and(|b| b.contains("orch")), "seed {seed}: the Torch first: {bought:?}");
        assert!(bought.iter().any(|b| b.starts_with("Tinder")), "seed {seed}: {bought:?}");
        assert!(r.points < points, "seed {seed}: {bought:?}, {} of {points} points left", r.points);
    }
}

/// **A run's level does not panic the window's loop** (the smoke test's
/// pattern): planet 3, every command pressed every game second, its
/// locked ones too, for 60 game seconds.
#[test]
fn the_window_plays_a_runs_planet() {
    let Some((device, queue)) = smoke_gpu() else { return };
    let mut args = run_base();
    let mut r = Run::new(4);
    r.depth = 3;
    args.run = Some(r);
    let b = Bench { secs: 60.0, hand: "every".into(), fps: 24.0, screen: (320, 200), stamps: false, grid: 0, sound: Some(String::new()), fast: false, passes: 0, settle: false, squad1: false, spread: true, view: None, viewpasses: 0 };
    let last = bench(args, &b, &device, &queue).unwrap_or_else(|e| panic!("run: {e}"));
    assert!(last.contains("t "), "{last}");
}

/// **A run in squad mode, deeper in** (whole-game review, 2026-11-15:
/// squad mode is the default since #330, yet the only run smoke test above
/// plays planet 3 in the RTS round, and nothing played a deeper planet's
/// bigger map and tougher slime through the window). Planets 3 and 6 in
/// squad mode, 60 game seconds each: once with every command pressed every
/// game second (`hand=every`), once with the squad film's hand (`squads`:
/// steer, fire, split, merge back). A round that ends early (planet 6 with
/// `every` ends Stuck at 34 s on seed 4) still passes: the test is that
/// the loop does not panic, not that the round lasts.
#[test]
fn the_window_plays_a_run_in_squad_mode_at_depths_3_and_6() {
    let Some((device, queue)) = smoke_gpu() else { return };
    for depth in [3, 6] {
        for hand in ["every", "squads"] {
            let mut args = run_base();
            args.squads = true;
            let mut r = Run::new(4);
            r.depth = depth;
            args.run = Some(r);
            // 12 frames a second, so frames hold one or two steps (the
            // fast-forward path) and the four rounds cost about half the
            // 170 s they took at 24 on software Vulkan (2026-11-15).
            let b = Bench { secs: 60.0, hand: hand.into(), fps: 12.0, screen: (320, 200), stamps: false, grid: 0, sound: Some(String::new()), fast: false, passes: 0, settle: false, squad1: false, spread: true, view: None, viewpasses: 0 };
            let t0 = Instant::now();
            let last = bench(args, &b, &device, &queue).unwrap_or_else(|e| panic!("planet {depth} {hand}: {e}"));
            eprintln!("squad run planet {depth} {hand}: {last} ({:.1} s)", t0.elapsed().as_secs_f32());
            assert!(last.contains("t "), "planet {depth} {hand}: {last}");
        }
    }
}

/// Every test loadout H cycles fits a default gun's budget (owner's card,
/// 11-14 15:34Z): the presets stay playable as the budget lands.
#[test]
fn every_test_loadout_fits_the_default_budget() {
    let b = RoundRules::default().budget;
    for (name, cards) in LOADOUTS {
        let r = rounds::parse(cards).unwrap_or_else(|| panic!("{name} parses"));
        assert!(rounds::cost(&r) <= b, "{name} costs {} of {b}", rounds::cost(&r));
    }
}

/// **The timed ground refresh reads only the crystal and wall cells and
/// keeps the codes a whole-field rebuild makes** (2026-11-14: the whole
/// read-back and rebuild took 32.9 ms at 6x a planet's area on the 1070;
/// the graphics lead's condition was a byte-identical ground). On the
/// nest map (walls and crystals), with the squad rushing and wall cells
/// worn and broken by hand and three walls raised at 6 s (across a crystal,
/// on open ground, along the world's edge), every refresh over 16 game
/// seconds matches `ground_codes` from the same charge and health.
#[test]
fn the_sparse_ground_refresh_matches_a_whole_one() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(Args { map: Some("nest".into()), seed: 1, scale: 1, walkers: 1250, ..Default::default() }, (320, 200), &device, &queue).unwrap();
    let floats = |b: Vec<u8>| -> Vec<f32> { b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() };
    let walls: Vec<usize> = { let d = &app.game.as_ref().unwrap().world.e.dish; (0..d.w * d.h).filter(|&i| d.wall[i]).collect() };
    assert!(walls.len() > 10, "the nest map has walls");
    assert!(app.live.cells.len() > walls.len() && app.live.gather.is_some(), "crystal and wall cells live");
    let (mut checked, mut worn, mut raised, mut doored, mut at) = (0, false, false, false, app.ground_at);
    let wall_cells = |app: &App| app.codes.iter().filter(|&&c| c & 0xF == look::Ground::Wall as u32).count();
    let walls_before = wall_cells(&app);
    while app.game.as_ref().unwrap().time() < 16.0 {
        plan(app.game.as_mut().unwrap(), "rush");
        app.step(1.0 / 15.0);
        if !worn && app.game.as_ref().unwrap().time() > 3.0 {
            // A worn wall cell and a broken one: the refresh draws a
            // share and rubble from health it reads alone.
            let e = &app.game.as_ref().unwrap().world.e;
            let full = e.dish.wall_health.get(walls[0]).copied().filter(|h| h.is_finite()).unwrap_or(400.0);
            e.queue.write_buffer(&e.health, walls[0] as u64 * 4, &(full * 0.4).to_le_bytes());
            e.queue.write_buffer(&e.health, walls[1] as u64 * 4, &0.0f32.to_le_bytes());
            worn = true;
        }
        if !raised && app.game.as_ref().unwrap().time() > 6.0 {
            // Walls raised in play (technical lead, 11-14): across a
            // crystal, on open ground beside it, and along the world's
            // edge; only the tiles they touch are rebuilt.
            use slime_mould::mould::larder_world::World as _;
            app.settle();
            let g = app.game.as_mut().unwrap();
            let ((cx, cy), _) = g.world.crystals()[0];
            g.world.build_wall((cx - 12.0, cy), (cx + 12.0, cy), 3.0);
            g.world.build_wall((cx - 30.0, cy + 30.0), (cx - 30.0, cy + 60.0), 2.0);
            g.world.build_wall((1.0, 5.0), (1.0, 40.0), 2.0);
            g.walls += 3;
            raised = true;
        }
        if !doored && app.game.as_ref().unwrap().time() > 9.0 {
            // Doors cut into standing walls (walls thread, 11-16): no wall
            // cell changes, only `Game::doors`; the refresh that a wall
            // count's change runs draws them as doors.
            app.settle();
            let g = app.game.as_mut().unwrap();
            let n = g.world.e.dish.w * g.world.e.dish.h;
            g.doors = vec![false; n];
            for &i in walls.iter().skip(2).take(6) {
                g.doors[i] = true;
            }
            g.walls += 1;
            doored = true;
        }
        app.prepare();
        // The refresh's read is taken a frame or more on in play; here it
        // is waited for, so the codes are the cells as they stood.
        app.settle_ground();
        if app.ground_at != at {
            at = app.ground_at;
            let g = app.game.as_ref().unwrap();
            let e = &g.world.e;
            let charge = floats(read_back(&e.device, &e.queue, &e.charge));
            let health = floats(read_back(&e.device, &e.queue, &e.health));
            assert_eq!(app.codes, ground_codes(g, &app.depth, Some(&charge), Some(&health)), "t {:.1} s", g.time());
            checked += 1;
        }
    }
    // A refresh waits up to a second for a frame between steps, so 16
    // game seconds hold 6 to 16 of them (6 in 12 s on software Vulkan).
    assert!(checked >= 6, "{checked} refreshes checked");
    let g = app.game.as_ref().unwrap();
    assert_eq!(app.codes[walls[1]] & 0xF, look::Ground::Rubble as u32, "the broken wall cell drew as rubble");
    assert!(doored && walls.iter().skip(2).take(6).all(|&i| app.codes[i] & 0xF == look::Ground::Door as u32), "the doors drew as doors");
    assert!(raised && wall_cells(&app) > walls_before + 20, "the raised walls drew: {} wall cells, {walls_before} before", wall_cells(&app));
    let left: f32 = g.world.crystals().iter().map(|c| c.1).sum();
    assert!(left < app.charge0.iter().sum::<f32>(), "crystals were eaten, so charges changed: {left}");
    // In play nothing waits (performance thread, 11-22): a refresh starts
    // its read, and a later frame takes it once the GPU is done.
    app.settle();
    app.ground_at -= GROUND_EVERY;
    app.prepare();
    assert!(app.live.gather.as_ref().is_some_and(|q| q.pending()), "the refresh started a read");
    for _ in 0..200 {
        if !app.live.gather.as_ref().unwrap().pending() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        app.prepare();
    }
    assert!(!app.live.gather.as_ref().unwrap().pending(), "a later frame took the read");
    let g = app.game.as_ref().unwrap();
    let e = &g.world.e;
    let (charge, health) = (floats(read_back(&e.device, &e.queue, &e.charge)), floats(read_back(&e.device, &e.queue, &e.health)));
    assert_eq!(app.codes, ground_codes(g, &app.depth, Some(&charge), Some(&health)), "the taken read's codes");
}

/// **The squad's order lines** (owner's playtest, 2026-11-14 20:12Z and
/// 20:15Z: "there should be a line showing where the selected squad is
/// moving ... same with attack move and other commands ... if I set up
/// three moves, I should see the full path"). A move then two Shift-queued
/// orders draw one chain from the squad's middle through all three points;
/// before, a squad sent anywhere drew no line at all. Since 11-28 each leg
/// is chevrons along the squad's way (`order_path`, the owner's pick of
/// path looks): on open ground that way is the straight leg, so every
/// leg's chevrons sit on it and point toward its goal.
#[test]
fn a_squads_orders_and_queue_draw_as_one_path() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.squad_frame(1.0 / 60.0);
    let g = app.game.as_mut().unwrap();
    let q = g.active.unwrap();
    let m = g.middle(q).unwrap();
    let pts = [(m.0 + 40.0, m.1), (m.0 + 40.0, m.1 + 40.0), (m.0, m.1 + 40.0)];
    assert!(g.apply(Cmd::SquadOrder(q as u8, Order::Move(pts[0].0, pts[0].1))));
    assert!(g.apply(Cmd::SquadQueue(q as u8, Order::Fight(pts[1].0, pts[1].1))));
    assert!(g.apply(Cmd::SquadQueue(q as u8, Order::Move(pts[2].0, pts[2].1))));
    app.marks();
    // A chevron's arms in its pen's colour (not its dark under-pen): the
    // tip (`at`) and the arm's end (`half`).
    // A goal's crosshair ticks are straight; a chevron's arms slant.
    let arms: Vec<_> = app.marks.list.iter().filter(|k| k.shape == slime_mould::world::Shape::Line && k.colour[0] > 200 && (k.half.0 - k.at.0).abs() > 0.1 && (k.half.1 - k.at.1).abs() > 0.1).map(|k| (k.at, k.half, k.colour)).collect();
    let from = [m, pts[0], pts[1]];
    for (i, (&a, &b)) in from.iter().zip(&pts).enumerate() {
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let u = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        let on: Vec<_> = arms.iter().filter(|(t, _, _)| {
            let (dx, dy) = (t.0 - a.0, t.1 - a.1);
            let along = dx * u.0 + dy * u.1;
            (dx * u.1 - dy * u.0).abs() < 0.5 && along > 0.5 && along < len - 0.5
        }).collect();
        assert!(on.len() >= 6, "leg {i} ({a:?} -> {b:?}) drew {} chevron arms: {arms:?}", on.len());
        for (t, e, c) in &on {
            // Pointing at the goal: the arm runs back from the tip.
            assert!((t.0 - e.0) * u.0 + (t.1 - e.1) * u.1 > 0.0, "leg {i}: a chevron points away from its goal");
            // The attack-move leg is red, the moves cream.
            assert_eq!(c[1] < 200, i == 1, "leg {i}'s colour {c:?}");
        }
    }
    // One chain for the squad, not one per soldier: two arms a chevron.
    let n = app.game.as_ref().unwrap().members(q).len();
    let first = arms.iter().filter(|(t, _, _)| (t.1 - m.1).abs() < 0.5 && t.0 > m.0 && t.0 < pts[0].0).count();
    let tips = arms.iter().filter(|(t, _, _)| (t.1 - m.1).abs() < 0.5 && t.0 > m.0 && t.0 < pts[0].0).map(|(t, _, _)| (t.0 * 4.0).round() as i32).collect::<std::collections::BTreeSet<_>>().len();
    assert!(n > 1 && first == 2 * tips, "{n} soldiers drew {first} arms for {tips} chevrons on the first leg");
}

/// **Letting go of the squad** (owner 2026-11-15 02:58Z: "a way to
/// deselect so that you're not actually controlling any specific squad in
/// there and then you can move around the map using wasd"): Esc lets go
/// (nothing selected, every tile AUTO, Let go greyed), WASD then pans the
/// camera unpaused and steers nobody, a second Esc is the HUD's (the menu),
/// and Space, a tile or a click on a squad takes command again.
#[test]
fn esc_lets_go_of_the_squad_and_wasd_pans_until_a_squad_is_taken_again() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    for _ in 0..3 {
        app.game.as_mut().unwrap().apply(Cmd::Buy);
    }
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let q = app.game.as_ref().unwrap().active.expect("a squad controlled at the start");
    assert!(!app.controls.selected.is_empty());
    let panel = app.model(None, None).squads.unwrap();
    assert!(!panel.free && panel.rows.iter().all(|r| r.auto != r.active), "the commanded squad is not auto");
    // Esc lets go.
    assert!(app.squad_key(KeyCode::Escape, true, false, true));
    assert!(app.squad_free());
    assert_eq!(app.game.as_ref().unwrap().active, None);
    app.squad_frame(dt);
    assert_eq!(app.game.as_ref().unwrap().active, None, "the frame does not take a squad back");
    assert!(app.controls.selected.is_empty(), "nothing selected");
    let panel = app.model(None, None).squads.unwrap();
    assert!(panel.free && panel.rows.iter().all(|r| r.auto && !r.active), "every tile AUTO");
    // A second Esc is the HUD's: the squad key passes it on.
    assert!(!app.squad_key(KeyCode::Escape, true, false, true));
    // WASD pans the camera, unpaused, and steers no squad.
    assert!(!app.paused);
    app.camera.zoom_to(6.0, app.camera.to_screen(app.camera.centre()));
    let c0 = app.camera.focus();
    assert!(!app.squad_key(KeyCode::KeyD, true, false, true), "D is not the squad's");
    app.controls.wasd_pan = app.squad_free();
    let units = app.units();
    app.controls.key(KeyCode::KeyD, true, false, &units, &mut app.camera);
    for _ in 0..30 {
        app.controls.update(&mut app.camera, dt);
        app.squad_frame(dt);
        app.step(dt);
    }
    app.controls.key(KeyCode::KeyD, false, false, &units, &mut app.camera);
    let c1 = app.camera.focus();
    assert!(c1.0 > c0.0 + 1.0, "D panned the camera right: {c0:?} -> {c1:?}");
    assert!(app.game.as_ref().unwrap().squads.iter().all(|s| s.steer == (0.0, 0.0)), "no squad steered");
    // Space takes the last squad back, and the camera follows it.
    assert!(app.squad_key(KeyCode::Space, true, false, true));
    assert_eq!(app.game.as_ref().unwrap().active, Some(q));
    assert!(!app.squad_free() && app.sq.as_ref().unwrap().follow);
    // The panel's Let go, then a tile, do the same.
    app.squad_panel_event(HudEvent::SquadFree);
    assert!(app.squad_free());
    app.squad_panel_event(HudEvent::Squad(0));
    assert!(!app.squad_free());
    assert_eq!(app.game.as_ref().unwrap().active, Some(app.game.as_ref().unwrap().live_squads()[0]));
    // A click on a squad takes it.
    app.let_go();
    let m = { let g = app.game.as_ref().unwrap(); g.middle(q).unwrap() };
    app.camera.centre_on(m);
    app.squad_frame(dt);
    let at = app.camera.to_screen(m);
    app.controls.cursor = Some(at);
    world_button(&mut app, Button::Left, true);
    world_button(&mut app, Button::Left, false);
    assert_eq!(app.game.as_ref().unwrap().active, Some(q), "clicked squad taken");
}

/// **The squad's device slot** (owner 2026-11-21 06:55Z: "One device
/// slot per squad, on a cooldown"): in the squad mode the Tools page
/// throws from the commanded squad, free, and the slot's wait shows on
/// every tool and on the Tools button; a throw while it cools is refused.
/// A run with no tool yet (planet 1) keeps its Tools button, opening the locks.
#[test]
fn the_squad_mode_throws_from_its_device_slot() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, s, k) = {
        let g = app.game.as_mut().unwrap();
        g.bank = 0.0;
        let q = g.active.unwrap();
        (q, g.soldiers[g.members(q)[0]], g.world.scale())
    };
    app.tools_page = true;
    let blast = |app: &App| app.model(None, None).commands.into_iter().find(|c| c.id == T_BLAST).unwrap();
    let b = blast(&app);
    assert!(b.ready, "ready with no food and no tool held: {:?}", b.why_not);
    assert_eq!(b.cost.as_deref(), Some("20s"));
    app.use_tool(Tool::Blast((s.x + 6.0 * k, s.y)));
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.kit.uses[0], g.bank), (1, 0.0), "thrown, free");
    assert!(g.device_wait(q) > 19.0);
    let b = blast(&app);
    assert!(!b.ready && b.cooldown > 0.9, "the slot cools: {b:?}");
    for _ in 0..30 {
        app.step(1.0 / 15.0);
    }
    let b = blast(&app);
    assert!(!b.ready && b.cost.as_deref().is_some_and(|c| c.ends_with('s') && c != "20s"), "its seconds left on the price line: {b:?}");
    let m = app.model(None, Some((T_BLAST, (s.x + 6.0 * k, s.y), None)));
    assert!(!m.ghost_ok && m.ghost_note.as_deref().is_some_and(|n| n.starts_with("device ready in")), "{:?}", m.ghost_note);
    app.use_tool(Tool::Gas((s.x, s.y - 6.0 * k)));
    assert_eq!(app.game.as_ref().unwrap().kit.uses[4], 0, "no second device while it cools");
    app.tools_page = false;
    let tools = app.model(None, None).commands.into_iter().find(|c| c.id == TOOLS_PAGE).expect("a Tools button");
    assert!(tools.cost.is_some() && tools.cooldown > 0.0, "the wait shows on the Tools button too: {tools:?}");
    // A run's planet 1 owns no tool: the Tools button stays and opens the
    // page of locks (#660 hid it, which read as Tools gone; owner 11-22).
    let mut a = run_base();
    a.squads = true;
    a.run = Some(Run::new(1));
    let mut app = offscreen(a, (640, 400), &device, &queue).unwrap();
    let tools = app.model(None, None).commands.into_iter().find(|c| c.id == TOOLS_PAGE).expect("a Tools button with every tool locked");
    assert!(tools.ready && tools.key == KeyCode::KeyE, "{tools:?}");
    app.tools_page = true;
    let blast = app.model(None, None).commands.into_iter().find(|c| c.id == T_BLAST).expect("the page shows the blast");
    assert!(blast.locked, "locked until the shop sells it");
}

/// **Esc and Space in the squad mode** (controls review, 2026-11-21).
/// Esc on a card page goes back to the main card and keeps the squad; the
/// next Esc lets go. Space, while the camera follows the squad, looks at
/// the newest alert that has a place; again, it comes back to the squad.
#[test]
fn esc_closes_a_card_page_and_space_looks_at_the_newest_alert() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    for page in [(true, false, false), (false, true, false), (false, false, true)] {
        (app.build_page, app.tools_page, app.form_page) = page;
        assert!(app.squad_key(KeyCode::Escape, true, false, true));
        assert_eq!((app.build_page, app.tools_page, app.form_page), (false, false, false), "Esc closed the page {page:?}");
        assert!(!app.squad_free(), "and kept the squad");
    }
    assert!(app.squad_key(KeyCode::Escape, true, false, true));
    assert!(app.squad_free(), "on the main card Esc lets go");
    assert!(app.squad_key(KeyCode::Space, true, false, true));
    assert!(!app.squad_free() && app.sq.as_ref().unwrap().follow, "Space takes the squad back");
    // An alert with a place, far from the squad.
    let (m, far) = {
        let g = app.game.as_ref().unwrap();
        let m = g.middle(g.active.unwrap()).unwrap();
        (m, (m.0 + 60.0 * g.world.scale(), m.1))
    };
    app.hud.alert("Raid coming", Some(far), theme::WARN);
    assert!(app.squad_key(KeyCode::Space, true, false, true));
    let c = app.camera.focus();
    // (The camera stops at the map's edge, so near it, not on it.)
    assert!((c.0 - far.0).hypot(c.1 - far.1) < 0.5 * (m.0 - far.0).hypot(m.1 - far.1), "Space looked at the alert: camera {c:?}, alert {far:?}");
    assert!(!app.sq.as_ref().unwrap().follow);
    assert!(app.squad_key(KeyCode::Space, true, false, true));
    assert!(app.sq.as_ref().unwrap().follow, "again: back to the squad");
    for _ in 0..240 {
        app.squad_frame(dt);
    }
    let c = app.camera.focus();
    assert!((c.0 - m.0).hypot(c.1 - m.1) < (c.0 - far.0).hypot(c.1 - far.1), "the camera came back to the squad: {c:?}");
}

/// A mouse button on the world, routed as the window's events route one
/// past the HUD: the squad mode first, then the controls (their box).
fn world_button(app: &mut App, b: Button, down: bool) {
    if app.squad_button(b, down) {
        return;
    }
    let units = app.units();
    for c in app.controls.button(b, down, &units, &mut app.camera, None) {
        if let UiCommand::Select(picked) = c {
            app.squad_picked(&picked);
        }
    }
}

/// A left drag on the world from `a` to `b`, screen pixels.
fn drag(app: &mut App, a: (f32, f32), b: (f32, f32)) {
    app.controls.cursor = Some(a);
    world_button(app, Button::Left, true);
    app.controls.cursor = Some(b);
    world_button(app, Button::Left, false);
}

/// **A drag picks squads** (owner 2026-11-21 06:53Z: "add click and drag
/// to select multiple squads"). With none commanded a plain drag, with one
/// Ctrl + drag, boxes squads; every squad in the box is commanded as one
/// (`Cmd::Band`): one right click sends them all, their soldiers get the
/// rings. A number, or Ctrl + a click on one, takes that squad alone; a
/// plain drag with a squad commanded still fires, and Shift's box still
/// splits.
#[test]
fn a_drag_commands_every_squad_in_its_box_as_one() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    for _ in 0..5 {
        app.game.as_mut().unwrap().apply(Cmd::Buy);
    }
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    app.hud_event(HudEvent::SquadSplit).unwrap();
    app.hud_event(HudEvent::SquadSplit).unwrap();
    let live = app.game.as_ref().unwrap().live_squads();
    assert_eq!(live.len(), 3, "{live:?}");
    // A box round every soldier, on the screen.
    let frame = |app: &mut App| {
        let g = app.game.as_ref().unwrap();
        let ps: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        let (x0, x1) = ps.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (y0, y1) = ps.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        app.camera.centre_on(((x0 + x1) / 2.0, (y0 + y1) / 2.0));
        let pad = 3.0 * g.world.scale();
        (app.camera.to_screen((x0 - pad, y0 - pad)), app.camera.to_screen((x1 + pad, y1 + pad)))
    };
    app.let_go();
    app.squad_frame(dt);
    let (a, b) = frame(&mut app);
    drag(&mut app, a, b);
    let g = app.game.as_ref().unwrap();
    let q = g.active.expect("the box took command");
    assert!(!app.squad_free());
    assert_eq!(q, live[0], "the lowest leads");
    assert_eq!(g.linked(q), live, "all three are commanded as one");
    assert!(live.iter().all(|&r| g.leads(r)), "none runs on its own");
    app.squad_frame(dt);
    let all: usize = live.iter().map(|&r| app.game.as_ref().unwrap().members(r).len()).sum();
    assert_eq!(app.controls.selected.len(), all, "every picked soldier is ringed");
    // One right click sends them all.
    let to = {
        let g = app.game.as_ref().unwrap();
        let m = g.middle(q).unwrap();
        (m.0 + 12.0 * g.world.scale(), m.1)
    };
    app.controls.cursor = Some(app.camera.to_screen(to));
    world_button(&mut app, Button::Right, true);
    world_button(&mut app, Button::Right, false);
    let g = app.game.as_ref().unwrap();
    for &r in &live {
        let d = g.squads[r].dest.expect("each picked squad is sent");
        assert!((d.0 - to.0).hypot(d.1 - to.1) <= 24.0 * g.world.scale(), "squad {r} sent to {d:?}, the click at {to:?}");
    }
    // Its number takes one alone, and the pick ends.
    let other = live[2];
    assert!(app.squad_key(digit_key(other), true, false, false));
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.active, g.linked(other)), (Some(other), vec![other]), "its number takes it alone");
    assert!(!g.banded());
    // Commanding one, a plain drag fires and picks nothing.
    let (a, b) = frame(&mut app);
    drag(&mut app, a, b);
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.active, g.banded()), (Some(other), false), "a plain drag with a squad commanded fires");
    // The cursor says so: the crosshair while one is commanded, the pick's
    // look over a squad with Ctrl held, the box while a Ctrl drag runs.
    let s = { let g = app.game.as_ref().unwrap(); g.soldiers[g.members(live[1])[0]] };
    app.controls.cursor = Some(app.camera.to_screen((s.x, s.y)));
    assert_eq!(app.cursor_look(), cursor::Look::Aim);
    app.ctrl = true;
    assert_eq!(app.cursor_look(), cursor::Look::Select, "Ctrl over a squad: a click takes it");
    app.controls.cursor = Some(a);
    world_button(&mut app, Button::Left, true);
    app.controls.cursor = Some(b);
    assert_eq!(app.cursor_look(), cursor::Look::Boxing, "a Ctrl drag shows the box");
    world_button(&mut app, Button::Left, false);
    app.ctrl = false;
    app.let_go();
    assert!(app.squad_key(digit_key(other), true, false, false));
    assert_eq!(app.game.as_ref().unwrap().active, Some(other), "with none commanded, a number takes command");
    assert!(!app.squad_free());
    // Ctrl + drag picks them again, led by the one commanded.
    app.ctrl = true;
    drag(&mut app, a, b);
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.active, g.linked(other)), (Some(other), live.clone()), "Ctrl + drag picks with a squad commanded");
    // Ctrl + a click on one (on a soldier of it: the squads overlap)
    // takes it alone.
    let s = g.soldiers[g.members(live[1])[0]];
    let at = app.camera.to_screen((s.x, s.y));
    drag(&mut app, at, at);
    app.ctrl = false;
    let g = app.game.as_ref().unwrap();
    assert_eq!((g.active, g.banded()), (Some(live[1]), false), "Ctrl + click takes one squad alone");
    // Esc lets go and ends any pick.
    app.ctrl = true;
    drag(&mut app, a, b);
    app.ctrl = false;
    assert!(app.game.as_ref().unwrap().banded());
    app.let_go();
    assert!(!app.game.as_ref().unwrap().banded(), "letting go ends the pick");
    // Shift + a click on a soldier splits nothing (only Shift's box does).
    app.squad_key(KeyCode::Space, true, false, true);
    let n = app.game.as_ref().unwrap().live_squads().len();
    let s = { let g = app.game.as_ref().unwrap(); g.soldiers[g.members(live[0])[0]] };
    let at = app.camera.to_screen((s.x, s.y));
    app.shift = true;
    drag(&mut app, at, at);
    app.shift = false;
    assert_eq!(app.game.as_ref().unwrap().live_squads().len(), n, "a Shift + click split a soldier off");
}

/// The digit key of squad `q` (squad id 0 is 1).
fn digit_key(q: usize) -> KeyCode {
    [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9][q]
}

/// **One click resumes a half-built building** (owner 2026-11-15: "If you
/// start building something but have to stop you should just need to click
/// again to get the squad to resume building"). The squad lays a turret,
/// raises part of it, is sent away; a right click on the ghost, or the
/// turret card's click on it again, sends it back to raise the same ghost:
/// no second building, nothing paid again.
#[test]
fn a_click_on_a_half_built_building_sends_the_squad_back_to_it() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, sc) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (q, g.middle(q).unwrap(), g.world.scale())
    };
    let at = [(10.0, 0.0), (-10.0, 0.0), (0.0, 10.0), (0.0, -10.0), (7.0, 7.0), (-7.0, -7.0)]
        .iter()
        .map(|&(dx, dy)| (m.0 + dx * sc, m.1 + dy * sc))
        .find(|&p| app.game.as_ref().unwrap().build_blocked(Kind::Turret, p).is_none())
        .expect("room for a turret beside the squad");
    app.hud_event(HudEvent::Point { id: TURRET, at }).unwrap();
    let b = app.game.as_ref().unwrap().buildings.len() - 1;
    let built = |app: &App| app.game.as_ref().unwrap().buildings[b].built;
    for _ in 0..600 {
        if built(&app) > 0.2 {
            break;
        }
        app.squad_frame(dt);
        app.step(dt);
    }
    let part = built(&app);
    assert!(part > 0.0 && part < 1.0, "part built: {part}");
    // Sent away, it stops raising.
    let away = (m.0 - (at.0 - m.0) * 4.0, m.1 - (at.1 - m.1) * 4.0);
    app.game.as_mut().unwrap().apply(Cmd::SquadOrder(q as u8, Order::Move(away.0, away.1)));
    for _ in 0..240 {
        app.squad_frame(dt);
        app.step(dt);
    }
    let stopped = built(&app);
    assert!(stopped < 1.0 && app.game.as_ref().unwrap().raising(b).0 == 0, "nobody raises it once the squad has gone");
    let (bank, n) = { let g = app.game.as_ref().unwrap(); (g.bank, g.buildings.len()) };
    // One right click on the ghost.
    let c = app.camera.to_screen(at);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    assert!(app.squad_button(Button::Right, true));
    app.squad_button(Button::Right, false);
    {
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.squads[q].work, Some(Order::Build(b)), "the squad goes back to raise it");
        assert!(g.members(q).iter().all(|&k| g.soldiers[k].order == Order::Build(b)));
        assert_eq!((g.bank, g.buildings.len()), (bank, n), "nothing paid, no second ghost");
    }
    for _ in 0..3000 {
        if built(&app) >= 1.0 {
            break;
        }
        app.squad_frame(dt);
        app.step(dt);
    }
    assert!(built(&app) >= 1.0, "it stands: {}", built(&app));
    assert_eq!(app.game.as_ref().unwrap().buildings.len(), n);

    // The turret card's click again on a second, half-built one: the same.
    let at2 = (at.0 + (at.0 - m.0), at.1 + (at.1 - m.1));
    app.game.as_mut().unwrap().apply(Cmd::Build(Kind::Turret, at2));
    let b2 = app.game.as_ref().unwrap().buildings.len() - 1;
    app.game.as_mut().unwrap().apply(Cmd::SquadOrder(q as u8, Order::Move(away.0, away.1)));
    let (bank, n) = { let g = app.game.as_ref().unwrap(); (g.bank, g.buildings.len()) };
    app.hud_event(HudEvent::Point { id: TURRET, at: at2 }).unwrap();
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.squads[q].work, Some(Order::Build(b2)), "the card's click on its own ghost resumes it");
    assert_eq!((g.bank, g.buildings.len()), (bank, n), "and places nothing");
}

/// N on a planet named with its seed goes on to the next seed (bug check
/// 11-15: the name's seed won over the fresh `seed=`, so N reloaded the
/// same planet); other maps and seedless planets are not renamed.
#[test]
fn n_on_a_seeded_planet_goes_on_to_the_next_seed() {
    use super::input::next_planet;
    assert_eq!(next_planet("planet:3:41").as_deref(), Some("planet:3:42"));
    assert_eq!(next_planet("planet:2:7:1.5").as_deref(), Some("planet:2:8:1.5"));
    assert_eq!(next_planet("planet:3"), None);
    assert_eq!(next_planet("planet"), None);
    assert_eq!(next_planet("fork"), None);
}

/// **The menu says what the build holds** (`menu::build_page`; the plan
/// of 2026-11-17: the build number, what is new since the build last
/// played, the things to try). A PC that has not played sees every line
/// as new; one that played an older list sees the lines added since
/// first, marked, and the last build named; a tick on the page is saved
/// and read back.
#[test]
fn the_menu_says_what_the_build_holds() {
    use slime_mould::build::news::{self, Memory};
    use slime_mould::world::start::StartEvent;
    let all = news::news();
    let fresh = build_page(&Memory::unsaved());
    assert_eq!(fresh.name, slime_mould::build::build().short());
    assert_eq!(fresh.long, slime_mould::build::build().long());
    assert_eq!(fresh.news.len(), all.len());
    assert!(fresh.last.is_none() && fresh.news.iter().all(|l| l.new) && fresh.to_try.iter().all(|t| !t.tried));
    assert!(fresh.news.windows(2).all(|w| w[0].date >= w[1].date), "the newest day first");
    assert_eq!(fresh.to_try.len(), news::to_try().len());
    // The menu carries it, and its main page has the row.
    let menu = start_menu(&Args::default());
    assert_eq!(menu.build.as_ref().map(|b| b.news.len()), Some(all.len()));
    // A PC whose last round was on a list that ended three lines ago.
    let p = std::env::temp_dir().join(format!("larder-build-page-{}/settings.txt", std::process::id()));
    let _ = std::fs::remove_file(&p);
    let old: Vec<String> = all.iter().skip(3).map(|n| format!("{:08x}", n.id)).collect();
    settings::set_at(&p, "news_seen", &old.join(",")).unwrap();
    settings::set_at(&p, "last_build", "3098:abc1234:2026-11-16").unwrap();
    let page = build_page(&Memory::load_from(&p));
    assert_eq!(page.last.as_deref(), Some("build 3098, 2026-11-16"));
    assert_eq!(page.news.iter().filter(|l| l.new).count(), 3);
    assert!(page.news[..3].iter().all(|l| l.new) && page.news[3..].iter().all(|l| !l.new), "the new lines come first");
    let mut new: Vec<&str> = page.news[..3].iter().map(|l| l.sees.as_str()).collect();
    let mut want: Vec<&str> = all[..3].iter().map(|n| n.sees).collect();
    new.sort();
    want.sort();
    assert_eq!(new, want, "the three the old list did not have");
    // A build with no number is named by its commit.
    settings::set_at(&p, "last_build", "0:abc1234:2026-11-16").unwrap();
    assert_eq!(build_page(&Memory::load_from(&p)).last.as_deref(), Some("build abc1234, 2026-11-16"));
    // A tick on the page reaches this PC's memory and its file, and an
    // untick takes it off; it starts no round.
    if let Some(t) = news::to_try().first() {
        let mut app = App::new(Args::default());
        app.memory = Memory::load_from(&p);
        assert!(!app.menu_event(StartEvent::Tried(0, true)).unwrap());
        assert!(build_page(&app.memory).to_try[0].tried && Memory::load_from(&p).is_tried(t));
        assert!(app.game.is_none(), "a tick started a round");
        app.menu_event(StartEvent::Tried(0, false)).unwrap();
        assert!(!Memory::load_from(&p).is_tried(t));
        // (A tick past the list's end is nothing.)
        app.menu_event(StartEvent::Tried(99, true)).unwrap();
    }
    let _ = std::fs::remove_dir_all(p.parent().unwrap());
}

/// The menus' own lists on one screen (owner 11-15 17:31Z: "Having to
/// scroll is horrible. That's not professional."): every Options tab and
/// the campaign in one page and the key list in three at most, nothing
/// scrolling, at the worst sizes (16:9 and 21:9 at 200%, a small laptop at
/// 175%, the window as it opens at 125%), in both control modes. The
/// library's `the_menu_pages_fit_one_screen` checks every word's place.
#[test]
fn the_menus_real_lists_fit_one_screen() {
    use slime_mould::world::start::Page;
    for squads in [true, false] {
        let base = Args { squads, ..Default::default() };
        let tabs: Vec<String> = options(&base).iter().map(|o| o.tab.clone()).fold(Vec::new(), |mut t, n| {
            if !t.contains(&n) {
                t.push(n);
            }
            t
        });
        // Sound (2026-11-30): the volume, the music and the mixer.
        assert_eq!(tabs, ["Screen", "Sound", "Planet", "Game", "Experiments", "Slime tuning"]);
        for (screen, user) in [((1920, 1080), 2.0), ((1280, 540), 2.0), ((1280, 720), 2.0), ((1280, 800), 1.75), ((1600, 972), 1.25), ((1920, 1080), 1.0)] {
            let at = format!("{screen:?} at {user}, squads {squads}");
            let mut m = start_menu(&base);
            let mut c = Canvas::new(screen);
            c.ui.user = user;
            let mut draw = |m: &mut StartMenu| {
                for _ in 0..2 {
                    c.clear();
                    m.draw(&mut c);
                }
            };
            m.show(Page::Options);
            for tab in &tabs {
                draw(&mut m);
                // The Experiments tab (11-17) has a row a declared switch:
                // 14 on the day it landed (ROADMAP's table carried over),
                // which page like the key list at the big sizes, never
                // scroll. The plan's rule caps the switches
                // (`build::switches::MOST_OFF`: three, four since the
                // owner's 12-01 19:20Z ask), and at 200% on 1080 lines a
                // card takes a page, so the tab pages to that cap.
                let most = if tab == "Experiments" { slime_mould::build::switches::MOST_OFF } else { 1 };
                assert!(m.sheets() <= most && !m.scrolls(), "{at}: the {tab} tab takes {} pages (scrolls: {})", m.sheets(), m.scrolls());
                m.key(KeyCode::Tab, true);
            }
            assert_eq!(m.page, Page::Keys, "{at}: Tab after the last options tab opens the keys");
            draw(&mut m);
            // 49 lines in two columns: one page at 100% on 1080 lines, two
            // in the window as it opens at 125% and at 200% on 1080, three
            // at 200% on 720 (11-15; its text stays 15 units, the owner's
            // "the text seems too small").
            assert!(m.sheets() <= 3 && !m.scrolls(), "{at}: the key list takes {} pages", m.sheets());
            // Change keys (11-24): every squad key, two pages at most.
            m.show(Page::Bind);
            draw(&mut m);
            assert!(m.sheets() <= 2 && !m.scrolls(), "{at}: Change keys takes {} pages", m.sheets());
            m.show(Page::Keys);
            m.key(KeyCode::Tab, true);
            assert_eq!(m.page, Page::Options, "{at}: Tab on the keys goes round to the first tab");
            m.show(Page::Missions);
            draw(&mut m);
            assert!(m.sheets() == 1 && !m.scrolls(), "{at}: the campaign takes {} pages", m.sheets());
            // What the build holds (11-18): the game's own list of what
            // is new pages and never scrolls, and its five things to try
            // take two pages at most (at 200% on 720 lines).
            m.show(Page::News);
            draw(&mut m);
            assert!(!m.scrolls(), "{at}: what is new scrolls");
            m.open_news_tab(1);
            draw(&mut m);
            assert!(m.sheets() <= 2 && !m.scrolls(), "{at}: the things to try take {} pages", m.sheets());
            // The run's shop three planets in (as `menu=shop-mid` films it)
            // and the gun range's armory (Shop B, 11-15): every tab whole on
            // one screen, but the armory's eight guns and the shop's Guns
            // tab (since 2026-11-28 four guns and three turrets, two
            // tables), which may take two pages at 200% on a 540-line
            // screen.
            let mut r = Run::new(4);
            for _ in 0..3 {
                r.won(3);
            }
            r.points += 900;
            for _ in 0..3 {
                r.pick(slime_mould::mould::run::Pick::Offer(0));
            }
            for (name, shop) in [("shop", shop_of(&r)), ("armory", shop_of(&Run::range(4)))] {
                m.shop = Some(shop);
                m.show(Page::Shop);
                let n = m.shop.as_ref().map_or(0, |s| s.rows.len());
                // (Cards, Guns, Upgrades, Tools, then Owned, the drawer
                // the loadouts' row opens (12-16); Guns with the turrets,
                // Bullets, the special bullets, the trails' and shove
                // cards', Next bullet and Always.)
                for tab in 0..if name == "armory" { 6 } else { 5 } {
                    draw(&mut m);
                    // (The armory's Guns tab holds its turrets too since
                    // the store review, 12-16, as the run's shop does:
                    // eight guns and five turrets take three pages at 200%
                    // on 1080 lines, one at Scott's 4K at 250%.)
                    let most = if name == "armory" && tab == 0 { 3 } else if name == "shop" && tab == 1 { 2 } else { 1 };
                    assert!(m.sheets() <= most && !m.scrolls(), "{at}: the {name}'s tab {tab} takes {} pages ({n} rows)", m.sheets());
                    m.key(KeyCode::Tab, true);
                }
            }
        }
    }
}

/// **A building clicked with no squad commanded** (owner 2026-11-15
/// 19:51Z, option b): its panel and card; the card's Demolish pulls it
/// down for half its price, and a pump's Upgrade raises its level.
/// **Repair mode from the top bar** (owner 2026-12-05 06:29Z: "I thought
/// we were making it a hud button?"): the wrench (or I) turns it on, a
/// left click on a hurt building sets it repairing and a second stops it,
/// the squad does not fire, and a right click ends the mode.
#[test]
fn the_top_bar_wrench_repairs_what_you_click() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (1280, 720), &device, &queue).unwrap();
    app.squad_frame(1.0 / 60.0);
    let g = app.game.as_mut().unwrap();
    g.bank = 1e6;
    g.rules.build.raise = 0.0;
    let sc = g.world.scale();
    let m = g.active.and_then(|q| g.middle(q)).unwrap();
    let at = (6..40).filter_map(|d| g.nearest_standable((m.0 + d as f32 * sc, m.1), 4.0 * sc)).find(|&p| g.build_blocked(Kind::Turret, p).is_none()).unwrap();
    assert!(g.apply(Cmd::Build(Kind::Turret, at)));
    let b = g.buildings.len() - 1;
    g.buildings[b].hp = 0.5 * g.buildings[b].max_hp;
    let mdl = app.model(None, None);
    assert_eq!(mdl.repair.as_ref().map(|r| r.0), Some(false), "the wrench is on the top bar");
    app.hud_event(HudEvent::RepairMode).unwrap();
    assert!(app.repair_mode);
    assert_eq!(app.model(None, None).repair.map(|r| r.0), Some(true), "lit while on");
    let spot = app.game.as_ref().unwrap().buildings[b].at;
    app.controls.cursor = Some(app.camera.to_screen(spot));
    assert_eq!(app.cursor_look(), super::cursor::Look::Repair);
    assert!(app.squad_button(Button::Left, true));
    app.squad_button(Button::Left, false);
    let q = app.game.as_ref().unwrap().active.unwrap();
    assert!(app.game.as_ref().unwrap().repairing(b), "a click repairs it");
    assert!(!app.sq.as_ref().unwrap().firing(), "and does not fire");
    assert!(app.repair_mode, "the mode stays on for the next building");
    assert!(app.squad_button(Button::Left, true));
    assert!(!app.game.as_ref().unwrap().repairing(b), "a second click stops it");
    assert!(app.squad_button(Button::Right, true));
    assert!(!app.repair_mode, "a right click ends the mode");
    assert_eq!(app.game.as_ref().unwrap().active, Some(q), "still commanded");
    assert!(app.squad_key(super::squadmode::REPAIR_KEY, true, false, false));
    assert!(app.repair_mode, "I turns it on");
    assert!(app.squad_key(KeyCode::Escape, true, false, true));
    assert!(!app.repair_mode, "Esc ends it");
}

#[test]
fn a_building_selected_shows_its_card_and_acts() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (1280, 720), &device, &queue).unwrap();
    app.squad_frame(1.0 / 60.0);
    let g = app.game.as_mut().unwrap();
    g.bank = 1e6;
    g.rules.build.raise = 0.0;
    let sc = g.world.scale();
    let m = g.active.and_then(|q| g.middle(q)).unwrap();
    let at = (6..40).filter_map(|d| g.nearest_standable((m.0 + d as f32 * sc, m.1), 4.0 * sc)).find(|&p| g.build_blocked(Kind::Turret, p).is_none()).unwrap();
    assert!(g.apply(Cmd::Build(Kind::Turret, at)));
    let b = g.buildings.len() - 1;
    // Ctrl + click on it while a squad is commanded (2026-11-28): the card
    // and panel are the building's, the squad stays commanded, and a hurt
    // one's Repair sets it mending itself, no soldier sent (22:10Z).
    let q = g.active.expect("a squad commanded");
    g.buildings[b].hp = 0.5 * g.buildings[b].max_hp;
    app.building_sel = Some(b);
    let mdl = app.model(None, None);
    assert_eq!(mdl.info.as_ref().map(|i| i.title.as_str()), Some("Turret"));
    let repair = mdl.commands.iter().find(|c| c.id == REPAIR).expect("a Repair button");
    assert!(repair.ready, "a hurt turret can be repaired");
    app.hud_event(HudEvent::Command { id: REPAIR }).unwrap();
    let g = app.game.as_mut().unwrap();
    assert_eq!(g.active, Some(q), "still commanded");
    assert!(g.members(q).iter().all(|&k| g.soldiers[k].order != Order::Build(b)), "no soldier is sent");
    assert!(g.repairing(b), "it repairs itself");
    let mdl = app.model(None, None);
    let stop = mdl.commands.iter().find(|c| c.id == REPAIR).expect("the button stays");
    assert!(stop.ready && stop.on && stop.name == "Stop repair", "pressed again it stops");
    app.hud_event(HudEvent::Command { id: REPAIR }).unwrap();
    let g = app.game.as_mut().unwrap();
    assert!(!g.repairing(b), "stopped");
    g.buildings[b].hp = g.buildings[b].max_hp;
    // Esc gives the card back to the squad first, then lets go.
    assert!(app.squad_key(KeyCode::Escape, true, false, true));
    assert_eq!(app.building_sel, None);
    assert_eq!(app.game.as_ref().unwrap().active, Some(q));
    // A click on it while a squad is commanded fires; let go, it selects.
    app.let_go();
    app.building_sel = app.game.as_ref().unwrap().building_at(at);
    assert_eq!(app.building_sel, Some(b));
    app.controls.selected.clear();
    let mdl = app.model(None, None);
    assert_eq!(mdl.info.as_ref().map(|i| i.title.as_str()), Some("Turret"));
    let ids: Vec<u32> = mdl.commands.iter().map(|c| c.id).collect();
    assert_eq!(ids, vec![DEMOLISH, UPGRADE, REPAIR], "a turret's card: demolish, Render (the kill box pays, 2026-11-15) and Repair (2026-11-28)");
    let bank = app.game.as_ref().unwrap().bank;
    app.hud_event(HudEvent::Command { id: UPGRADE }).unwrap();
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.buildings[b].level, 2, "it renders");
    assert_eq!(g.bank, bank - g.rules.build.render_cost);
    let before = g.bank;
    app.hud_event(HudEvent::Command { id: DEMOLISH }).unwrap();
    let g = app.game.as_ref().unwrap();
    assert!(!g.buildings[b].alive);
    assert_eq!(g.bank, before + 0.5 * g.rules.build.turret_cost);
    assert_eq!(app.building_sel, None);
}

/// **Shake and hit-stop feel blasts only** (D6, 11-15): a bomb-sized blast
/// (6 kills, 80 thrown: size 0.24) adds 0.12 + 0.6 x 0.24 to the shake at
/// `shake=1` and holds the game 0.05 + 0.07 x 0.24 s at `hitstop=1`; a
/// second within 0.6 s shakes again but does not hold; blasts already felt
/// do nothing; both at 0 (the default) do nothing.
#[test]
fn blasts_shake_and_hold_only_when_asked() {
    use slime_mould::mould::rounds::{Card, Pop};
    let pop = |tick: u64| Pop { burst: Default::default(), throw: None, payload: Card::Bomb, tick, killed: 6, flung: 80, carried: false, by: Default::default(), slot: 0 };
    let (mut felt, mut trauma, mut stop, mut cool) = (0u64, 0.0f32, 0.0f32, 0.0f32);
    feel(&[pop(10)], &mut felt, &mut trauma, &mut stop, &mut cool, (0.0, 0.0));
    assert_eq!((trauma, stop, felt), (0.0, 0.0, 10), "off by default, but felt");
    let (mut felt, mut trauma, mut stop, mut cool) = (0u64, 0.0f32, 0.0f32, 0.0f32);
    let size = 6.0 / 150.0 + 80.0 / 400.0;
    feel(&[pop(10)], &mut felt, &mut trauma, &mut stop, &mut cool, (1.0, 1.0));
    assert!((trauma - (0.12 + 0.6 * size)).abs() < 1e-6, "shake {trauma}");
    assert!((stop - (0.05 + 0.07 * size)).abs() < 1e-6, "hold {stop}");
    assert_eq!(cool, 0.6);
    // Felt already: nothing more.
    let t0 = trauma;
    feel(&[pop(10)], &mut felt, &mut trauma, &mut stop, &mut cool, (1.0, 1.0));
    assert_eq!(trauma, t0);
    // A new one inside the 0.6 s: more shake, no new hold.
    stop = 0.0;
    feel(&[pop(10), pop(12)], &mut felt, &mut trauma, &mut stop, &mut cool, (1.0, 1.0));
    assert!(trauma > t0 && stop == 0.0, "shake {trauma}, hold {stop}");
}

/// **Move, then Shift + a build** (owner 2026-11-20: "If I tell a squad to
/// move here then shift (queue) build it doesn't work"): a right click
/// sends the squad, the build card with Shift held queues the build on the
/// squad (`Cmd::SquadQueue`), and the squad raises it once it gets there.
/// Before, Shift skipped the squad and queued the build soldier by soldier.
#[test]
fn a_squad_sent_then_shift_built_raises_it_once_there() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    app.game.as_mut().unwrap().bank = 1e6;
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, sc) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (q, g.middle(q).unwrap(), g.world.scale())
    };
    let open = |app: &App, p: (f32, f32)| {
        let g = app.game.as_ref().unwrap();
        g.standable(p.0, p.1) && g.build_blocked(Kind::Turret, p).is_none() && g.crystal_at(p).is_none()
    };
    let to = (0..32)
        .map(|i| i as f32 / 32.0 * std::f32::consts::TAU)
        .map(|a| (m.0 + 25.0 * sc * a.cos(), m.1 + 25.0 * sc * a.sin()))
        .find(|&p| open(&app, p) && open(&app, (p.0, p.1 + 8.0 * sc)))
        .expect("open ground to send the squad to");
    // Right click there.
    let c = app.camera.to_screen(to);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    assert!(app.squad_button(Button::Right, true));
    app.squad_button(Button::Right, false);
    app.squad_frame(dt);
    app.step(dt);
    assert!(app.game.as_ref().unwrap().squads[q].dest.is_some(), "on its way");
    // Shift + the turret card beside where it goes.
    let at = (to.0, to.1 + 8.0 * sc);
    app.shift = true;
    app.hud_event(HudEvent::Point { id: TURRET, at }).unwrap();
    app.shift = false;
    let b = app.game.as_ref().unwrap().buildings.len() - 1;
    {
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.buildings[b].at, at, "the turret's ghost was placed");
        assert_eq!(g.squads[q].queued, 1, "the build is queued on the squad");
        assert!(g.squads[q].dest.is_some(), "and the move goes on");
    }
    let built = |app: &App| app.game.as_ref().unwrap().buildings[b].built;
    for _ in 0..6000 {
        if built(&app) >= 1.0 {
            break;
        }
        app.squad_frame(dt);
        app.step(dt);
    }
    let g = app.game.as_ref().unwrap();
    assert!(built(&app) >= 1.0, "the queued build rose: {:.0}% built, squad work {:?}", built(&app) * 100.0, g.squads[q].work);
}

/// **A run's device bodies read in the fight** (Look, Direction 11-24
/// 12:18Z): with a Grenade bought, the Tools page names it Grenade (not
/// Blast) and says what it carries, the Germ that no shop sells is off
/// the page, and the squad's strip says the device slot is ready, as the
/// main card's Tools button does.
#[test]
fn a_runs_bodies_read_in_the_fight() {
    use slime_mould::mould::bodies::{Body, BodyKind};
    use slime_mould::mould::run::Pick;
    let Some((device, queue)) = gpu() else { return };
    let mut r = Run::new(1);
    let b = Body::plain(BodyKind::Grenade);
    r.points += b.price();
    r.body_offers.push(b);
    assert!(r.pick(Pick::Body(r.body_offers.len() - 1)), "the Grenade bought");
    let a = Args { squads: true, run: Some(r), ..run_base() };
    let mut app = offscreen(a, (1280, 720), &device, &queue).unwrap();
    app.prepare();
    for _ in 0..4 {
        app.step(1.0 / 15.0);
    }
    let m = app.model(None, None);
    let tools = m.commands.iter().find(|c| c.id == TOOLS_PAGE).expect("the Tools button");
    assert_eq!((tools.cost.as_deref(), tools.cost_icon), (Some("ready"), Icon::Check));
    assert!(m.squad_facts.iter().any(|f| f.text == "Device ready"), "{:?}", m.squad_facts.iter().map(|f| &f.text).collect::<Vec<_>>());
    app.tools_page = true;
    let m = app.model(None, None);
    let names: Vec<&str> = m.commands.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"Grenade") && !names.contains(&"Blast") && !names.contains(&"Germ"), "{names:?}");
    let g = m.commands.iter().find(|c| c.name == "Grenade").unwrap();
    assert!(g.ready && g.about.contains("carries"), "{}", g.about);
}

/// A run given up from the shop is kept in `runs.txt` beside the run's
/// save (the Past runs page, Direction 11-24), at the top of the menu's
/// list, and a new window reads it back.
#[test]
fn a_given_up_run_is_kept_for_past_runs() {
    use slime_mould::world::start::{Page, StartEvent};
    let Some((device, queue)) = gpu() else { return };
    let dir = std::env::temp_dir().join(format!("larder-past-runs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let base = run_base();
    let window = || {
        let mut app = offscreen(base.clone(), (1280, 720), &device, &queue).unwrap();
        app.base = Some((base.clone(), true));
        app.run_file = Some(dir.join("run.txt"));
        app.menu = Some(start_menu(&base));
        app
    };
    let mut app = window();
    let mut r = Run::new(5);
    r.played = 600.0;
    r.won(2);
    r.played = 650.0;
    app.run = Some(r);
    app.menu.as_mut().unwrap().show(Page::Shop);
    app.menu_event(StartEvent::EndRun).unwrap();
    let kept = &app.menu.as_ref().unwrap().runs;
    assert_eq!(kept.len(), 1);
    let k = &kept[0];
    assert_eq!((k.end.as_str(), k.depth, k.played, k.freed(), k.planets[0].secs, k.planets[1].secs), ("given up", 2, 650.0, 1, Some(600.0), None));
    let mut back = window();
    back.load_run();
    assert_eq!(back.menu.as_ref().unwrap().runs, app.menu.as_ref().unwrap().runs);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Change keys lists every squad key once, each one that can move.
#[test]
fn change_keys_lists_each_squad_key_once() {
    let rows = bind_rows();
    for (i, (k, w)) in rows.iter().enumerate() {
        assert!(slime_mould::world::keys::FREE.contains(k), "{w}: {k:?} cannot move");
        assert!(rows[..i].iter().all(|r| r.0 != *k), "{w}: {k:?} listed twice");
    }
}

/// A run played again on its seed (Direction 11-24) gets the same planets,
/// maps, twists and first shop; what the player buys and rerolls changes
/// the later shops from there, as it did the first time.
#[test]
fn a_seed_gives_the_same_planets_and_first_shop() {
    let (mut a, mut b) = (Run::new(1_732_456_789), Run::new(1_732_456_789));
    a.restock();
    b.restock();
    assert_eq!((a.offers.clone(), a.gun_offers.clone()), (b.offers.clone(), b.gun_offers.clone()));
    for d in 1..=slime_mould::mould::run::PLANETS {
        (a.depth, b.depth) = (d, d);
        assert_eq!((a.planet().name, a.twist(), a.level().seed), (b.planet().name, b.twist(), b.level().seed), "planet {d}");
    }
}

/// **A card tried on in the shop** (owner, 2026-11-28 08:37Z: "if you
/// click a bullet, it shows up in my gun if there is room or bag and then
/// you can add it to the gun as if you own it to see how it changes the
/// DPS"): picking a card on the shelf shows it in the gun, the run itself
/// unchanged; a move of it is made on the copy; buying it keeps it where
/// it sits and pays; Put back takes it out again (another tab keeps it,
/// 12-16), and the player's own moves made meanwhile stay.
#[test]
fn a_card_picked_on_the_shelf_is_tried_on_and_only_bought_kept() {
    use slime_mould::mould::run::{card_price, Pick};
    use slime_mould::world::start::{Page, StartEvent};
    let mut app = App::new(run_base());
    app.menu = Some(start_menu(&run_base()));
    let mut r = Run::new(9);
    r.points = 10_000;
    r.cards = vec![(rounds::Card::Wide, true), (rounds::Card::Rate, false)];
    r.restock();
    let c = r.offers[0];
    app.run = Some(r);
    app.show_shop();
    let before = app.run.clone().unwrap();
    let name = before.shop().into_iter().find(|r| r.pick == Pick::Offer(0)).unwrap().name;
    let m = app.menu.as_mut().unwrap();
    assert_eq!(m.page, Page::Shop);
    assert!(m.open_shop_tab_named(&name) && m.pick_named(&name), "{name} on the shelf");
    app.sync_trial();
    assert_eq!(app.run.as_ref(), Some(&before), "a card tried on is not the run's");
    let shop = app.menu.as_ref().unwrap().shop.as_ref().unwrap();
    let owned = |shop: &slime_mould::world::start::Shop| shop.rows.iter().filter(|r| r.area == slime_mould::world::start::ShopArea::Cards && r.price.is_empty()).count();
    assert_eq!(owned(shop), 3, "it shows in the gun or the bag");
    assert_eq!(shop.rows.iter().filter(|r| r.trying).count(), 2, "on the shelf and its copy");
    assert!(shop.was.is_some());
    // Wide moved out of the gun, on the copy: the run still has it in.
    let wide = app.trial_run().unwrap().shop().iter().position(|r| r.pick == Pick::Card(0)).unwrap();
    app.menu_event(StartEvent::Buy(wide)).unwrap();
    assert_eq!(app.run.as_ref(), Some(&before));
    assert!(!app.trial_run().unwrap().cards.iter().any(|o| o.0 == rounds::Card::Wide && o.1));
    // Another tab keeps it (the store review, 12-16); Put back ends it:
    // the card goes, the move stays.
    let m = app.menu.as_mut().unwrap();
    assert!(m.open_shop_tab_named("Guns"));
    app.sync_trial();
    assert!(app.trial_run().is_some(), "a tab change keeps the trial");
    let shelf = app.trial_run().unwrap().shop().iter().position(|r| r.pick == Pick::Offer(0)).unwrap();
    app.menu_event(StartEvent::PutBack(shelf)).unwrap();
    assert!(app.trial_run().is_none());
    let r = app.run.as_ref().unwrap();
    assert_eq!((r.points, r.offers.len(), r.cards.len()), (before.points, before.offers.len(), 2));
    assert!(r.cards.iter().all(|o| !o.1), "Wide stays out, as moved");
    // Tried on again and bought: kept as it sits, paid for, off the shelf.
    let m = app.menu.as_mut().unwrap();
    assert!(m.open_shop_tab_named(&name) && m.pick_named(&name));
    app.sync_trial();
    let at = app.trial_run().unwrap().shop().iter().position(|r| r.pick == Pick::Offer(0)).unwrap();
    app.menu_event(StartEvent::Buy(at)).unwrap();
    let r = app.run.as_ref().unwrap();
    assert_eq!(r.points, before.points - card_price(c));
    assert_eq!(r.offers.len(), before.offers.len() - 1);
    assert_eq!(r.cards.iter().filter(|o| o.0 == c).count(), before.cards.iter().filter(|o| o.0 == c).count() + 1);
}

/// **Several cards on trial at once** (the owner, 2026-12-05 06:25Z:
/// "When trying to test out multiple items, it auto buys the earlier one
/// or something. When you are testing out multiple there should be a buy
/// all button"). A shelf card dropped on the gun is tried there, never
/// bought (that drop was the buy he met); a second card picked joins the
/// first; Put back takes one off; Buy buys one and keeps the rest on
/// trial; Buy all buys every one, or none when the points don't reach.
#[test]
fn several_cards_ride_on_trial_and_only_buy_spends() {
    use slime_mould::mould::run::{card_price, Pick};
    use slime_mould::world::start::StartEvent;
    let mut app = App::new(run_base());
    app.menu = Some(start_menu(&run_base()));
    let mut r = Run::new(9);
    r.points = 10_000;
    r.cards = vec![(rounds::Card::Rate, true)];
    r.offers = vec![rounds::Card::Pierce, rounds::Card::Wide, rounds::Card::Blast];
    app.run = Some(r);
    app.show_shop();
    let before = app.run.clone().unwrap();
    let row = |app: &App, k: usize| app.trial_run().map_or(app.run.as_ref().unwrap(), |t| t).shop().iter().position(|r| r.pick == Pick::Offer(k)).unwrap();
    let pick = |app: &mut App, k: usize| {
        let name = app.run.as_ref().unwrap().shop().into_iter().find(|r| r.pick == Pick::Offer(k)).unwrap().name;
        let m = app.menu.as_mut().unwrap();
        assert!(m.open_shop_tab_named(&name) && m.pick_named(&name), "{name}");
        app.sync_trial();
    };
    // Dragged from the shelf onto slot 0: tried there, nothing paid.
    let at = row(&app, 0);
    app.menu_event(StartEvent::Move(at, 0)).unwrap();
    assert_eq!(app.run.as_ref(), Some(&before), "a drop is a try, not a buy");
    assert_eq!(app.trial.as_ref().unwrap().offers(), [0]);
    assert_eq!(app.trial_run().unwrap().gun()[0], rounds::Card::Pierce);
    // Two more picked: all three on, the run untouched.
    pick(&mut app, 1);
    pick(&mut app, 2);
    assert_eq!(app.trial.as_ref().unwrap().offers(), [0, 1, 2]);
    assert_eq!(app.run.as_ref(), Some(&before), "trying never spends");
    let shop = app.menu.as_ref().unwrap().shop.clone().unwrap();
    let t = shop.trial.as_ref().unwrap();
    let sum: u32 = before.offers.iter().map(|&c| card_price(c)).sum();
    assert_eq!((t.count, t.price.clone(), t.ready), (3, sum.to_string(), true));
    assert_eq!(shop.rows.iter().filter(|r| r.trying).count(), 6, "three on the shelf, three copies");
    // Each tried card's tile tells its own change to the real gun, as an
    // untried card's does, not the set's (the store review, 12-16: with
    // two on trial both tiles claimed the pair's DPS and stats).
    let real = shop_of(app.run.as_ref().unwrap());
    for k in 0..3 {
        let i = row(&app, k);
        assert!(shop.rows[i].trying, "offer {k} on trial");
        assert_eq!((&shop.rows[i].dps, &shop.rows[i].stats), (&real.rows[i].dps, &real.rows[i].stats), "offer {k}: its own share");
    }
    assert_ne!(shop.dps, real.rows[row(&app, 0)].dps, "the bench shows the gun with all three");
    // Wide put back: off the trial, still on the shelf, nothing paid.
    let at = row(&app, 1);
    app.menu_event(StartEvent::PutBack(at)).unwrap();
    app.sync_trial();
    assert_eq!(app.trial.as_ref().unwrap().offers(), [0, 2]);
    assert!(!app.trial_run().unwrap().cards.iter().any(|o| o.0 == rounds::Card::Wide));
    assert_eq!(app.run.as_ref(), Some(&before));
    // Pierce bought alone: paid, off the shelf, Blast still on trial (its
    // offer number one sooner).
    let at = row(&app, 0);
    app.menu_event(StartEvent::Buy(at)).unwrap();
    app.sync_trial();
    let r = app.run.as_ref().unwrap().clone();
    assert_eq!(r.points, before.points - card_price(rounds::Card::Pierce));
    assert_eq!(r.offers, [rounds::Card::Wide, rounds::Card::Blast]);
    assert_eq!(r.cards.iter().filter(|o| o.0 == rounds::Card::Pierce).count(), 1);
    assert!(!r.cards.iter().any(|o| o.0 == rounds::Card::Blast), "Blast is only tried");
    assert_eq!(app.trial.as_ref().unwrap().offers(), [1]);
    // Wide tried again, then Buy all with too few points: nothing bought.
    pick(&mut app, 0);
    assert_eq!(app.trial.as_ref().unwrap().offers(), [1, 0]);
    app.run.as_mut().unwrap().points = card_price(rounds::Card::Wide);
    app.trial.as_mut().unwrap().run.points = card_price(rounds::Card::Wide);
    app.menu_event(StartEvent::BuyAll).unwrap();
    assert_eq!(app.run.as_ref().unwrap().offers.len(), 2, "all or none");
    assert!(app.menu.as_ref().unwrap().notice.is_some());
    // With the points, Buy all takes both and ends the trial.
    app.run.as_mut().unwrap().points = 10_000;
    app.trial.as_mut().unwrap().run.points = 10_000;
    app.menu_event(StartEvent::BuyAll).unwrap();
    app.sync_trial();
    let r = app.run.as_ref().unwrap();
    assert!(r.offers.is_empty() && app.trial.is_none());
    assert_eq!(r.points, 10_000 - card_price(rounds::Card::Wide) - card_price(rounds::Card::Blast));
    assert_eq!(r.cards.len(), 4);
}

/// **A tried card comes out of the gun easily** (the owner, 2026-12-11
/// 21:15Z: "in the shop it should be easy to take test cards/bullet out
/// of you gun. It isn't now"): its gun copy's button (or a drag off the
/// gun) puts it back on the shelf, off the trial, nothing paid; Put back
/// works on the gun copy too.
#[test]
fn a_tried_card_comes_out_of_the_gun_back_to_the_shelf() {
    use slime_mould::mould::run::Pick;
    use slime_mould::world::start::StartEvent;
    let mut app = App::new(run_base());
    app.menu = Some(start_menu(&run_base()));
    let mut r = Run::new(9);
    r.points = 10_000;
    r.cards = vec![(rounds::Card::Rate, true)];
    r.offers = vec![rounds::Card::Pierce, rounds::Card::Wide];
    app.run = Some(r);
    app.show_shop();
    let before = app.run.clone().unwrap();
    let offer_row = |app: &App, k: usize| app.trial_run().map_or(app.run.as_ref().unwrap(), |t| t).shop().iter().position(|r| r.pick == Pick::Offer(k)).unwrap();
    // The gun copy of tried card `c`: its row in the copy's shop.
    let gun_row = |app: &App, c: rounds::Card| {
        let t = app.trial_run().unwrap();
        let ci = t.cards.iter().rposition(|o| o.0 == c && o.1).unwrap();
        t.shop().iter().position(|r| r.pick == Pick::Card(ci)).unwrap()
    };
    // Both dragged onto the gun: on trial.
    app.menu_event(StartEvent::Move(offer_row(&app, 0), 0)).unwrap();
    app.menu_event(StartEvent::Move(offer_row(&app, 1), 0)).unwrap();
    assert_eq!(app.trial.as_ref().unwrap().offers(), [0, 1]);
    // Pierce's gun copy taken out (its button, or dragged off the gun):
    // off the trial and out of the gun, Wide still on.
    let at = gun_row(&app, rounds::Card::Pierce);
    app.menu_event(StartEvent::Buy(at)).unwrap();
    app.sync_trial();
    assert_eq!(app.trial.as_ref().unwrap().offers(), [1]);
    assert!(!app.trial_run().unwrap().cards.iter().any(|o| o.0 == rounds::Card::Pierce));
    assert_eq!(app.run.as_ref(), Some(&before), "taking it out pays nothing");
    // Wide's gun copy Put back: the trial ends, the run as it was.
    let at = gun_row(&app, rounds::Card::Wide);
    app.menu_event(StartEvent::PutBack(at)).unwrap();
    app.sync_trial();
    assert!(app.trial.is_none());
    assert_eq!(app.run.as_ref(), Some(&before));
    assert_eq!(app.run.as_ref().unwrap().offers, before.offers, "both still on the shelf");
}

/// **A card tried on over a full gun** (2026-11-28): it waits in the bag,
/// dropped on a slot it takes that slot and the card there goes to the
/// bag; when the trial ends that card is back in its slot, and bought
/// the swap stands.
#[test]
fn a_card_tried_on_a_full_gun_swaps_and_the_gun_comes_back() {
    use slime_mould::mould::guns::Gun;
    use slime_mould::mould::run::Pick;
    use slime_mould::world::start::StartEvent;
    let mut app = App::new(run_base());
    app.menu = Some(start_menu(&run_base()));
    let mut r = Run::new(9);
    r.points = 10_000;
    r.guns[0] = Gun { budget: 4, slots: 2, ..r.guns[0] };
    r.cards = vec![(rounds::Card::Wide, true), (rounds::Card::Rate, true)];
    r.offers = vec![rounds::Card::Pierce];
    app.run = Some(r);
    app.show_shop();
    let before = app.run.clone().unwrap();
    let name = before.shop().into_iter().find(|r| r.pick == Pick::Offer(0)).unwrap().name;
    let m = app.menu.as_mut().unwrap();
    assert!(m.open_shop_tab_named(&name) && m.pick_named(&name));
    app.sync_trial();
    let t = app.trial_run().unwrap();
    assert_eq!(t.gun(), before.gun(), "no room: it waits in the bag");
    let at = t.shop().iter().position(|r| r.name == name && r.price.is_empty()).unwrap();
    app.menu_event(StartEvent::Move(at, 0)).unwrap();
    assert_eq!(app.trial_run().unwrap().gun(), [rounds::Card::Pierce, rounds::Card::Rate], "Pierce over Wide");
    assert_eq!(app.run.as_ref(), Some(&before));
    let m = app.menu.as_mut().unwrap();
    assert!(m.open_shop_tab_named("Upgrades"));
    app.sync_trial();
    assert_eq!(app.run.as_ref().unwrap().gun(), before.gun(), "Wide back in slot 1");
    assert_eq!(app.run.as_ref().unwrap().cards.len(), 2);
}

/// The held move (owner 2026-11-28 21:57Z): "As you move the mouse around
/// the click spot the formation rotates" and "The soldiers don't move to
/// the new spot until you let of of the mouse"; 21:59Z: no cap on the
/// spread. Held and dragged, the squad stays and its ghost turns and
/// spreads; let go, it goes with that spread and facing.
#[test]
fn a_held_move_turns_and_spreads_its_ghost_and_goes_on_letting_go() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, sc) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (q, g.middle(q).unwrap(), g.world.scale())
    };
    // A column: a line drags its front rank instead (owner 2026-11-29
    // 21:12Z card; `a_line_drags_its_front_rank_and_the_wheel_spaces_it`).
    app.game.as_mut().unwrap().apply(Cmd::Formation(q as u8, slime_mould::mould::larder_world::Formation::Column, 0));
    let at = app.game.as_ref().unwrap().nearest_standable((m.0 + 20.0 * sc, m.1), 10.0 * sc).unwrap();
    let c = app.camera.to_screen(at);
    let point = |app: &mut App, p: (f32, f32)| {
        app.controls.cursor = Some(p);
        app.hud.moved(Some(p));
    };
    point(&mut app, c);
    assert!(app.squad_button(Button::Right, true));
    // Dragged a quarter turn round the point (screen y is down: south) and
    // far out, past where the old cap of 3 stopped it.
    let reach = 150.0;
    for i in 0..60 {
        let a = std::f32::consts::FRAC_PI_2 * (i as f32 / 59.0);
        point(&mut app, (c.0 + reach * a.cos(), c.1 + reach * a.sin()));
        app.squad_frame(dt);
        app.step(dt);
    }
    {
        let g = app.game.as_ref().unwrap();
        let mm = g.middle(q).unwrap();
        assert!((mm.0 - m.0).hypot(mm.1 - m.1) < 1.0 * sc, "held, the squad waits: it moved {}", (mm.0 - m.0).hypot(mm.1 - m.1) / sc);
        assert!(g.squads[q].dest.is_none(), "nothing sent yet");
    }
    let (_, x) = app.move_ghost().expect("the ghost shows");
    // The ghost faces south (a column of the squad's few is near square,
    // so the drag's facing, not the ghost's shape, says so).
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    assert!(d.face.is_some_and(|f| f.1 > 0.99), "turned to face south: {:?}", d.face);
    assert!(x > 3.0, "no cap at 3: {x}");
    app.squad_button(Button::Right, false);
    let g = app.game.as_ref().unwrap();
    assert!(g.squads[q].dest.is_some(), "let go, it goes");
    // It walks facing the way it goes, east, and turns to the drag's way,
    // south, once it arrives (`Squad::end_face`; formation review 11-29).
    let f = g.squads[q].form_face;
    assert!(f.0 > 0.9, "on its way it faces the way it goes, east: {f:?}");
    let e = g.squads[q].end_face.expect("the drag's facing waits for the walk");
    assert!(e.1 > 0.99, "it will face the drag's way, south: {e:?}");
    assert!((g.spread_own(q) - x).abs() < 1e-4, "at the drag's spread");
    assert!(app.move_ghost().is_none(), "the ghost goes with the button");
}

/// A line's held move drags its front rank (owner 2026-11-29 21:12Z card,
/// "Drag the front rank"; 21:39Z: "Mouse wheel makes sense"): the drag's
/// length sets how many stand abreast, the ranks fill in behind it facing
/// away from the squad, the wheel spreads it, and letting go sends the
/// squad there with that frontage and facing.
#[test]
fn a_line_drags_its_front_rank_and_the_wheel_spaces_it() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, sc) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (q, g.middle(q).unwrap(), g.world.scale())
    };
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e6;
        while g.members(q).len() < 16 {
            assert!(g.apply(Cmd::BuyNow));
        }
    }
    let n = app.game.as_ref().unwrap().members(q).len();
    app.game.as_mut().unwrap().apply(Cmd::Formation(q as u8, slime_mould::mould::larder_world::Formation::Line, 0));
    // Open ground beside the squad, the rank running across the way to it.
    let (u, dist) = {
        let g = app.game.as_ref().unwrap();
        let open = |c: (f32, f32)| (-10..=10).all(|i| (-10..=10).all(|j| g.standable(c.0 + i as f32 * sc, c.1 + j as f32 * sc)));
        (0..16)
            .flat_map(|k| (12..40).map(move |r| (k, r)))
            .map(|(k, r)| {
                let a = k as f32 * std::f32::consts::TAU / 16.0;
                ((a.cos(), a.sin()), r as f32)
            })
            .find(|&(u, r)| open((m.0 + u.0 * r * sc, m.1 + u.1 * r * sc)))
            .expect("open ground near the squad")
    };
    let c = (m.0 + u.0 * dist * sc, m.1 + u.1 * dist * sc);
    let at = (c.0 + u.1 * 6.0 * sc, c.1 - u.0 * 6.0 * sc);
    let end = (c.0 - u.1 * 6.0 * sc, c.1 + u.0 * 6.0 * sc);
    let point = |app: &mut App, p: (f32, f32)| {
        let s = app.camera.to_screen(p);
        app.controls.cursor = Some(s);
        app.hud.moved(Some(s));
    };
    point(&mut app, at);
    assert!(app.squad_button(Button::Right, true));
    for i in 0..30 {
        let t = i as f32 / 29.0;
        point(&mut app, (at.0 + (end.0 - at.0) * t, at.1 + (end.1 - at.1) * t));
        app.squad_frame(dt);
    }
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    let f = app.move_front(&d).expect("a front rank");
    let want = app.game.as_ref().unwrap().front_per(q, 12.0 * sc, f.x);
    assert!(want > 2 && want < n, "12 cells hold {want} of {n} abreast");
    assert_eq!(f.parts.len(), 1);
    assert_eq!(f.parts[0].per, want, "a soldier each end and a gap apart between");
    assert_eq!(f.abreast, want);
    assert!(f.face.0 * u.0 + f.face.1 * u.1 > 0.99, "it faces away from the squad: {:?}", f.face);
    let (pts, x) = app.move_ghost().expect("the ghost shows");
    assert_eq!(pts.len(), n);
    // The front rank's places lie on the drag's line.
    let mid = ((d.at.0 + d.end.unwrap().0) / 2.0, (d.at.1 + d.end.unwrap().1) / 2.0);
    let front: Vec<_> = pts.iter().filter(|(p, _)| ((p.0 - mid.0) * f.face.0 + (p.1 - mid.1) * f.face.1).abs() < 0.5 * sc).collect();
    assert!(front.len() + 1 >= want, "{} of {want} on the front line: {pts:?}, front middle {mid:?}", front.len());
    // The wheel spaces it out and keeps the count abreast (review
    // 2026-11-30): the rank stretches past the drag's ends.
    let zoom = app.camera.zoom;
    assert!(app.move_wheel(1) && app.move_wheel(1) && app.move_wheel(1));
    assert_eq!(app.camera.zoom, zoom, "the wheel never zooms mid-move");
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    let f2 = app.move_front(&d).unwrap();
    assert!(f2.x > x * 1.4 && f2.abreast == f.abreast, "wider, as many abreast: {} at {}, was {} at {x}", f2.abreast, f2.x, f.abreast);
    // A hair's move keeps the count; a longer drag sets it again, at the
    // wheel's spacing (owner 2026-11-30 17:01Z: "once i adjust the spacing
    // using the scroll, the row vs column is frozen").
    let far = |k: f32| (end.0 - u.1 * k * sc, end.1 + u.0 * k * sc);
    point(&mut app, far(0.3));
    app.squad_frame(dt);
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    assert_eq!(app.move_front(&d).unwrap().abreast, f.abreast, "a hair's move keeps it");
    let gap = app.game.as_ref().unwrap().front_gap(f2.x) / sc;
    point(&mut app, far(3.0 * gap));
    app.squad_frame(dt);
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    let f3 = app.move_front(&d).unwrap();
    assert!(f3.abreast > f2.abreast && (f3.x - f2.x).abs() < 1e-4, "longer: more abreast at the same spacing: {} at {}, was {} at {}", f3.abreast, f3.x, f2.abreast, f2.x);
    point(&mut app, end);
    app.squad_frame(dt);
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    let f2 = app.move_front(&d).unwrap();
    app.squad_button(Button::Right, false);
    let g = app.game.as_ref().unwrap();
    assert!(g.squads[q].dest.is_some(), "let go, it goes");
    assert_eq!(g.frontage(q, n), f2.parts[0].per, "with the drag's frontage");
    assert!(g.squads[q].end_face.is_some_and(|e| e.0 * u.0 + e.1 * u.1 > 0.99), "facing the drag's way once there");
    assert!((g.spread_own(q) - f2.x).abs() < 1e-4, "at the wheel's spread");
    let to = g.squads[q].dest.unwrap();
    assert!((to.0 - f2.at.0).hypot(to.1 - f2.at.1) < 1e-3, "sent behind the front rank: {to:?}, want {:?}", f2.at);
}

/// A line's front-rank drag, bowed, is an arc (owner 2026-12-12 06:12Z
/// card, "Draw it"): bowed away from the way it faces a cup round a focus
/// ahead, its front rank's places on the drawn curve; let go, the squad
/// goes as an arc with that bend; drawn straight again, a line.
#[test]
fn a_bowed_front_drag_draws_an_arc() {
    use slime_mould::mould::larder_world::Formation;
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, sc) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (q, g.middle(q).unwrap(), g.world.scale())
    };
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e6;
        while g.members(q).len() < 16 {
            assert!(g.apply(Cmd::BuyNow));
        }
        g.apply(Cmd::Formation(q as u8, Formation::Line, 0));
    }
    let point = |app: &mut App, p: (f32, f32)| {
        let s = app.camera.to_screen(p);
        app.controls.cursor = Some(s);
        app.hud.moved(Some(s));
    };
    // Open ground beside the squad (as `a_line_drags_its_front_rank...`),
    // a drag 20 cells across the way to it, bowed 6 cells back toward
    // the squad as it goes: it faces away from the squad, so the bow is
    // away from its facing.
    let (u, dist) = {
        let g = app.game.as_ref().unwrap();
        let open = |c: (f32, f32)| (-10..=10).all(|i| (-10..=10).all(|j| g.standable(c.0 + i as f32 * sc, c.1 + j as f32 * sc)));
        (0..16)
            .flat_map(|k| (14..40).map(move |r| (k, r)))
            .map(|(k, r)| {
                let a = k as f32 * std::f32::consts::TAU / 16.0;
                ((a.cos(), a.sin()), r as f32)
            })
            .find(|&(u, r)| open((m.0 + u.0 * r * sc, m.1 + u.1 * r * sc)))
            .expect("open ground near the squad")
    };
    let c = (m.0 + u.0 * dist * sc, m.1 + u.1 * dist * sc);
    let at = (c.0 + u.1 * 10.0 * sc, c.1 - u.0 * 10.0 * sc);
    let end = (c.0 - u.1 * 10.0 * sc, c.1 + u.0 * 10.0 * sc);
    point(&mut app, at);
    assert!(app.squad_button(Button::Right, true));
    for i in 0..=30 {
        let t = i as f32 / 30.0;
        let k = -6.0 * sc * (std::f32::consts::PI * t).sin();
        point(&mut app, (at.0 + (end.0 - at.0) * t + u.0 * k, at.1 + (end.1 - at.1) * t + u.1 * k));
        app.squad_frame(dt);
    }
    let d = app.sq.as_ref().unwrap().drag.unwrap();
    let f = app.move_front(&d).expect("a front rank");
    assert_eq!(f.shape, Formation::Arc);
    assert!(f.bend > 0.0, "bowed away from its facing, a cup: {}", f.bend);
    let fc = f.focus.expect("its focus");
    assert!((fc.0 - c.0) * u.0 + (fc.1 - c.1) * u.1 > 0.0, "the cup's focus lies past the drag: {fc:?}");
    let g = app.game.as_ref().unwrap();
    let rad = f.bend * g.front_gap(f.x);
    // The circle through the ends and a bow of 6: radius (100 + 36) / 12 cells.
    assert!((rad / sc - 136.0 / 12.0).abs() < 1.0, "radius {} cells", rad / sc);
    let (pts, _) = app.move_ghost().expect("the ghost shows");
    let on = pts.iter().filter(|(p, _)| ((p.0 - fc.0).hypot(p.1 - fc.1) - rad).abs() < 0.3 * sc).count();
    assert!(on + 1 >= f.abreast, "{on} of {} on the drawn curve", f.abreast);
    app.squad_button(Button::Right, false);
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.squads[q].formation, Formation::Arc, "let go, it goes as an arc");
    assert!((g.squads[q].arc_bend - f.bend).abs() < 1e-4);
    assert_eq!(g.frontage(q, g.members(q).len()), f.abreast);
    // Drawn straight, a line again.
    point(&mut app, at);
    assert!(app.squad_button(Button::Right, true));
    for i in 0..=30 {
        let t = i as f32 / 30.0;
        point(&mut app, (at.0 + (end.0 - at.0) * t, at.1 + (end.1 - at.1) * t));
        app.squad_frame(dt);
    }
    app.squad_button(Button::Right, false);
    assert_eq!(app.game.as_ref().unwrap().squads[q].formation, Formation::Line);
}

/// Two lines commanded together share one front (review 2026-11-30): the
/// drag lays both along one rank, each its share by size with an empty
/// file between, and a drag longer than they stand spaces them out to
/// fill it.
#[test]
fn linked_lines_share_one_dragged_front() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, sc) = {
        let g = app.game.as_ref().unwrap();
        (g.active.unwrap(), g.world.scale())
    };
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e6;
        while g.members(q).len() < 16 {
            assert!(g.apply(Cmd::BuyNow));
        }
        let m = g.middle(q).unwrap();
        assert!(g.apply(Cmd::Split(q as u8, m)));
    }
    let (a, b) = {
        let g = app.game.as_ref().unwrap();
        let live = g.live_squads();
        assert_eq!(live.len(), 2, "{live:?}");
        (live[0], live[1])
    };
    {
        let g = app.game.as_mut().unwrap();
        assert!(g.apply(Cmd::Link(a as u8, b as u8)));
        for r in [a, b] {
            g.apply(Cmd::Formation(r as u8, slime_mould::mould::larder_world::Formation::Line, 0));
        }
        g.apply(Cmd::Active(a as u8));
        assert!(g.active.is_some_and(|r| g.linked(r).contains(&a) && g.linked(r).contains(&b)));
    }
    let m = app.game.as_ref().unwrap().middle(a).unwrap();
    let point = |app: &mut App, p: (f32, f32)| {
        let s = app.camera.to_screen(p);
        app.controls.cursor = Some(s);
        app.hud.moved(Some(s));
    };
    let drag = |app: &mut App, half: f32| -> squadmode::Front {
        let g = app.game.as_ref().unwrap();
        let open = |c: (f32, f32)| (-12..=12).all(|i| (-6..=6).all(|j| g.standable(c.0 + i as f32 * sc, c.1 + j as f32 * sc)));
        let c = (0..16)
            .flat_map(|k| (12..60).map(move |r| (k, r)))
            .map(|(k, r)| {
                let t = k as f32 * std::f32::consts::TAU / 16.0;
                (m.0 + t.cos() * r as f32 * sc, m.1 + t.sin() * r as f32 * sc)
            })
            .find(|&c| open(c))
            .expect("open ground near the squads");
        let (at, end) = ((c.0 - half * sc, c.1), (c.0 + half * sc, c.1));
        point(app, at);
        assert!(app.squad_button(Button::Right, true));
        for i in 0..30 {
            let t = i as f32 / 29.0;
            point(app, (at.0 + (end.0 - at.0) * t, at.1));
            app.squad_frame(dt);
        }
        let d = app.sq.as_ref().unwrap().drag.unwrap();
        app.move_front(&d).expect("a front rank")
    };
    let f = drag(&mut app, 8.0);
    assert_eq!(f.parts.len(), 2, "both lines on the front");
    assert_eq!(f.parts.iter().map(|p| p.per).sum::<usize>(), f.abreast);
    assert!(f.face.1 < -0.99, "dragged left to right, it faces up: {:?}", f.face);
    let gap = app.game.as_ref().unwrap().front_gap(f.x);
    let (l, r) = (f.parts[0], f.parts[1]);
    let inner = (r.mid.0 - (r.per - 1) as f32 / 2.0 * gap) - (l.mid.0 + (l.per - 1) as f32 / 2.0 * gap);
    assert!((inner - 3.0 * gap).abs() < 0.05 * gap, "an empty file between: {inner} against a gap of {gap}");
    let (pts, _) = app.move_ghost().unwrap();
    assert_eq!(pts.len(), 16, "the ghost shows both");
    app.squad_button(Button::Right, false);
    {
        let g = app.game.as_ref().unwrap();
        for p in f.parts {
            let to = g.squads[p.q].dest.expect("each squad goes");
            assert!((to.0 - p.at.0).hypot(to.1 - p.at.1) < 1e-3, "squad {} to its own part: {to:?}, want {:?}", p.q, p.at);
            assert_eq!(g.frontage(p.q, g.members(p.q).len()), p.per, "squad {} with its share", p.q);
        }
    }
    // Longer than 16 stand abreast: all abreast, spaced to fill it.
    let x0 = f.x;
    let f = drag(&mut app, 40.0);
    assert_eq!(f.abreast, 16, "all abreast");
    assert!(f.x > x0 * 1.5, "spaced out: {} was {x0}", f.x);
    let gap = app.game.as_ref().unwrap().front_gap(f.x);
    let span = (f.abreast + 2 - 1) as f32 * gap;
    assert!((span - 80.0 * sc).abs() < 0.1 * 80.0 * sc, "fills the drag: {span} of {}", 80.0 * sc);
    app.squad_button(Button::Right, false);
}

/// A held move draws its route before the button comes up (owner
/// 2026-11-29 06:11Z: "Show the route line while the button is held, not
/// only after letting go."): the window's own map to the point is built
/// in a few frames, the game is asked for none, and the route read down it
/// ends at the point. The first held moves count toward the ghost's hint.
#[test]
fn a_held_move_builds_its_route_while_held() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (m, sc, maps) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        (g.middle(q).unwrap(), g.world.scale(), g.paths_built())
    };
    let at = app.game.as_ref().unwrap().nearest_standable((m.0 + 30.0 * sc, m.1 + 20.0 * sc), 10.0 * sc).unwrap();
    let c = app.camera.to_screen(at);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    assert!(app.squad_button(Button::Right, true));
    let t0 = std::time::Instant::now();
    let mut frames = 0;
    while !app.move_route_built() && frames < 60 {
        app.squad_frame(dt);
        frames += 1;
    }
    eprintln!("preview map: {frames} frames, {:.2} ms in all", t0.elapsed().as_secs_f64() * 1e3);
    assert!(app.move_route_built(), "built within a second of frames");
    assert!(frames <= 12, "built before the ghost shows: {frames} frames");
    for _ in 0..15 {
        app.squad_frame(dt);
    }
    assert!(app.ghost_hint(), "the first held move shows the hint");
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.paths_built(), maps, "the game built no map for the held move");
    let r = app.sq.as_ref().unwrap().route.as_ref().unwrap();
    let pts = g.route_on(&r.map, r.goal, m, at);
    assert_eq!(*pts.last().unwrap(), at, "the route ends at the point");
    app.squad_button(Button::Right, false);
    assert!(app.sq.as_ref().unwrap().route.is_none(), "the preview goes with the button");
}

/// **A move's route shows at once, paused too** (owner 2026-12-11 23:13Z:
/// "When you first click to move, it shows the path as the birds fly and
/// then when the squad actually starts to move then it shows the
/// pathfinding path. It should immediately find the pathfinding path and
/// show that even while paused"). A click past rock, the button down and
/// up in one frame, and no game step after: the window's map is kept
/// (`SquadInput::sent`) and built on each frame, and the route read down
/// it walks round the rock, while the game built no map of its own.
#[test]
fn a_sent_move_shows_its_route_at_once_while_paused() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (m, at, maps) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        let m = g.middle(q).unwrap();
        let sc = g.world.scale();
        // The nearest standable point round the squad that it can't walk
        // straight to.
        let mut best = None;
        for r in (20..120).step_by(4) {
            for k in 0..32 {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                let p = (m.0 + a.cos() * r as f32 * sc, m.1 + a.sin() * r as f32 * sc);
                let blocked = (1..64).any(|i| {
                    let f = i as f32 / 64.0;
                    !g.standable(m.0 + (p.0 - m.0) * f, m.1 + (p.1 - m.1) * f)
                });
                if best.is_none() && g.standable(p.0, p.1) && blocked {
                    best = Some(p);
                }
            }
        }
        (m, best.expect("a point past rock"), g.paths_built())
    };
    let c = app.camera.to_screen(at);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    assert!(app.squad_button(Button::Right, true));
    app.squad_button(Button::Right, false);
    let mut frames = 0;
    while app.sq.as_ref().unwrap().sent.as_ref().is_none_or(|r| r.map.is_empty()) && frames < 60 {
        app.squad_frame(dt);
        frames += 1;
    }
    assert!(frames <= 12, "built within a few frames: {frames}");
    let g = app.game.as_ref().unwrap();
    assert_eq!(g.paths_built(), maps, "the game built no map: it is paused");
    let r = app.sq.as_ref().unwrap().sent.as_ref().unwrap();
    let pts = g.route_on(&r.map, r.goal, m, at);
    assert!(pts.len() > 2, "the route goes round the rock, not straight: {pts:?}");
    assert!(g.route(g.active.unwrap(), m, at, true).len() == 2, "the game's own route is still the straight line");
}

/// The kept route lives only while the squad walks to its point (owner
/// 2026-12-12 04:54Z: "new pathfinding shows crazy path when draining or
/// other not moving things"; 04:55Z: "or it isn't stable when moving and
/// shifts around"). Sent past rock, it is kept and drawn from one map as
/// the squad walks; its line's points stay put as the squad comes on a
/// cell; and once the squad is set to drain instead, it is dropped.
#[test]
fn a_kept_route_is_steady_and_goes_with_a_drain() {
    let Some((device, queue)) = gpu() else { return };
    let mut app = offscreen(squad_args(true), (640, 400), &device, &queue).unwrap();
    let dt = 1.0 / 60.0;
    app.squad_frame(dt);
    let (q, m, at) = {
        let g = app.game.as_ref().unwrap();
        let q = g.active.unwrap();
        let m = g.middle(q).unwrap();
        let sc = g.world.scale();
        let mut best = None;
        for r in (20..120).step_by(4) {
            for k in 0..32 {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                let p = (m.0 + a.cos() * r as f32 * sc, m.1 + a.sin() * r as f32 * sc);
                let blocked = (1..64).any(|i| {
                    let f = i as f32 / 64.0;
                    !g.standable(m.0 + (p.0 - m.0) * f, m.1 + (p.1 - m.1) * f)
                });
                if best.is_none() && g.standable(p.0, p.1) && blocked {
                    best = Some(p);
                }
            }
        }
        (q, m, best.expect("a point past rock"))
    };
    let c = app.camera.to_screen(at);
    app.controls.cursor = Some(c);
    app.hud.moved(Some(c));
    assert!(app.squad_button(Button::Right, true));
    app.squad_button(Button::Right, false);
    for _ in 0..30 {
        app.squad_frame(dt);
    }
    let r = app.sq.as_ref().unwrap().sent.as_ref().expect("kept while it walks");
    assert!(!r.map.is_empty());
    // Steady: a cell on, the same points past the first leg.
    let g = app.game.as_ref().unwrap();
    let a = g.route_on(&r.map, r.goal, m, at);
    let b = g.route_on(&r.map, r.goal, (m.0 + 1.0, m.1), at);
    assert!(a.len() > 3 && b.len() > 3, "round the rock: {a:?}");
    let shared = a[2..].iter().filter(|p| b.contains(p)).count();
    assert!(shared * 10 >= (a.len() - 2) * 9, "the line's points stay put: {a:?} vs {b:?}");
    // Draining instead: no walk to that point, so no kept route.
    app.game.as_mut().unwrap().apply(Cmd::SquadOrder(q as u8, Order::Clear(m.0, m.1)));
    app.squad_frame(dt);
    assert!(app.sq.as_ref().unwrap().sent.is_none(), "dropped once it is not walking there");
}

/// A run's planet is named by its step, as the landing and mission cards
/// count (the roadmap review, 12-10: a step-6 planet's end card read
/// "(PLANET 4)", its map's place on the curve); outside a run, by the
/// map's own depth.
#[test]
fn a_run_planets_title_counts_by_its_step() {
    let run = map_title("planet:4:77", 1, Some(6));
    assert!(run.ends_with("(planet 6 of 12)"), "{run}");
    let free = map_title("planet:4:77", 1, None);
    assert!(free.ends_with("(planet 4)"), "{free}");
    assert_eq!(map_title("larder", 1, Some(3)), title_case("larder"));
}

/// **A generated planet saves and loads as it was** (Engine's week-3 job
/// of the 12-10 roadmap, Milestone 2 test 4): the run's own planets, as
/// `play.cmd` lands them (levelgen's ground, height, water, woods, the
/// step's slime and its tier), not the race map of
/// `a_planet_saved_mid_game_loads_as_it_was`. On steps 2, 5 and 9 of a
/// run, five seconds in, the game saves; a fresh landing of the same
/// planet reads it and saves the same bytes; both then play on two
/// seconds and still save the same bytes, so nothing a step reads was
/// left out of the save on a generated planet either.
#[test]
fn a_generated_planet_saves_and_loads_as_it_was() {
    let Some((device, queue)) = gpu() else { return };
    for depth in [2, 5, 9] {
        let mut r = Run::new(3);
        r.restock();
        while r.depth < depth {
            r.won(2);
        }
        let window = || {
            let mut a = run_base();
            a.run = Some(r.clone());
            let mut app = offscreen(a, (640, 360), &device, &queue).unwrap();
            app.run = app.args.run.clone();
            app
        };
        let mut app = window();
        let tag = app.planet_tag().unwrap_or_else(|| format!("step {depth}"));
        let g = app.game.as_mut().unwrap();
        while g.time() < 5.0 && g.end.is_none() {
            g.step();
        }
        assert!(g.end.is_none(), "step {depth}: the planet ended at {:.1} s", g.time());
        let saved = g.save(&tag).unwrap();
        let mut back = window();
        let fresh = back.game.take().unwrap();
        let mut b = Game::from_save(&saved, &tag, fresh.world).unwrap_or_else(|e| panic!("step {depth}: {e}"));
        assert_eq!((b.time(), b.mould, b.killed), (g.time(), g.mould, g.killed), "step {depth}");
        let again = b.save(&tag).unwrap();
        assert!(again == saved, "step {depth}: the loaded planet saves other bytes ({} vs {}, {} differ)",
                again.len(), saved.len(), again.iter().zip(&saved).filter(|(x, y)| x != y).count());
        for _ in 0..30 {
            g.step();
            b.step();
        }
        let (x, y) = (g.save(&tag).unwrap(), b.save(&tag).unwrap());
        assert!(x == y, "step {depth}: played on, the two planets save other bytes ({} differ of {})",
                x.iter().zip(&y).filter(|(p, q)| p != q).count(), x.len());
        eprintln!("step {depth}: {tag}, a {:.1} MB save, {} slime at {:.1} s", saved.len() as f64 / 1e6, g.mould, g.time());
    }
}

/// The store review's mock-up 2 (12-16): the offers that beat the planet
/// ahead's slime carry a "vs the ..." mark, as its Beat it line names
/// them, and the shop pins that line for the pane while something is
/// picked; the gun range's armory has neither.
#[test]
fn the_shops_offers_that_beat_the_planet_are_marked() {
    use slime_mould::mould::bullets::{Ammo, Set, Shell};
    use slime_mould::mould::run::{Face, Pick};
    use slime_mould::mould::tiers::Tier;
    let ammo = |shell, seed| rounds::Card::Ammo(Ammo::roll_of(shell, Set::Standard, seed, 2));
    let (torch, bomb, germ) = (ammo(Shell::Torch, 1), ammo(Shell::Bomb, 2), ammo(Shell::Germ, 3));
    let offer = |c| (Face::Card(c), Pick::Offer(0));
    let marks = |t: Tier, (f, p): (Face, Pick)| menu::counters(t, f, p);
    assert!(marks(Tier::Sprawler, offer(torch)) && marks(Tier::Trunk, offer(torch)));
    assert!(!marks(Tier::Sprawler, offer(bomb)) && !marks(Tier::Sprawler, offer(rounds::Card::Tinder)), "only what the line names");
    assert!(!marks(Tier::Swarmer, offer(bomb)) && marks(Tier::Dozer, offer(bomb)), "the Swarmer's Bomb dropped 12-16");
    assert!(marks(Tier::Sporer, offer(germ)) && !marks(Tier::Sleeper, offer(germ)), "the Sleeper's Flare and Germ dropped 12-24");
    assert!(marks(Tier::Drifter, (Face::Card(torch), Pick::Turret(0))) && !marks(Tier::Sprawler, (Face::Card(torch), Pick::Turret(0))));
    assert!(!marks(Tier::Sprawler, (Face::Card(torch), Pick::Card(0))), "an owned card is not an offer");
    assert!([torch, bomb, germ].into_iter().all(|c| !marks(Tier::Grudge, offer(c))), "the Grudge has no counter yet");
    let mut r = Run::new(9);
    r.depth = 2;
    assert_eq!(r.level().tier, Tier::Sprawler);
    r.offers = vec![rounds::Card::Pierce, torch, bomb];
    let shop = menu::shop_of(&r);
    let marked: Vec<&str> = shop.rows.iter().filter(|x| x.counter.is_some()).map(|x| x.name.as_str()).collect();
    let torch_name = r.shop().into_iter().find(|x| x.pick == Pick::Offer(1)).unwrap().name;
    assert_eq!(marked, [torch_name.as_str()]);
    assert_eq!(shop.rows.iter().find_map(|x| x.counter.clone()).as_deref(), Some("vs the Sprawler"));
    let (who, line) = shop.pin.clone().unwrap();
    assert_eq!(who, "The Sprawler");
    assert!(line.contains("Torch"), "{line}");
    let armory = menu::shop_of(&Run::range(9));
    assert!(armory.pin.is_none() && armory.rows.iter().all(|x| x.counter.is_none()));
}

/// Every upgrade on the Upgrades tab has its part (Fight, Survive, Earn;
/// the store review, 12-16), so the tab keeps its three columns when an
/// upgrade is added.
#[test]
fn the_upgrades_all_have_a_part() {
    use slime_mould::mould::run::{Group, ITEMS};
    for i in ITEMS.iter().filter(|i| matches!(i.group, Group::Squad | Group::Cards)) {
        assert!(!menu::item_part(i.key).is_empty(), "{} has no part", i.key);
    }
}

/// The Endless store is the run's shop (the store review, 12-16): its
/// offers carry the counter marks and the pane pins the slime's line as
/// between planets, and its pick of three offers no "Take all" (only one
/// can be taken; `Run::keep_trials` refuses two).
#[test]
fn the_endless_store_pins_its_slime_and_takes_one() {
    let mut r = Run::endless(1);
    r.field = true;
    r.endless_sale(false, 200, 3);
    let shop = shop_of(&r);
    assert!(shop.pick_one, "the pick of three");
    assert_eq!(shop.pin.is_some(), menu::pin_of(r.level().tier).is_some(), "pinned as between planets");
    r.endless_sale(true, 200, 5);
    assert!(!shop_of(&r).pick_one, "the store every five waves sells as the shop does");
    // The armory's own turret heads its turrets' table (it sat among the
    // guns), and its card shelves say the cards' own words.
    use slime_mould::world::start::ShopArea;
    let arm = shop_of(&Run::range(4));
    let sentry = arm.rows.iter().find(|x| x.name == "Sentry" && x.price.is_empty() && x.group == "Guns");
    assert!(sentry.is_some_and(|x| x.area == ShopArea::Turrets), "{:?}", sentry.map(|x| (&x.group, x.area)));
    for g in ["Always", "Next bullet"] {
        assert!(arm.rows.iter().any(|x| x.group == g), "{g}");
    }
    assert!(!arm.rows.iter().any(|x| x.group.starts_with("Cards for")));
}

/// Every card on a run's shelf has its role tag (Scott's pick B, 12-16
/// 21:42Z), one of four; a rolled bullet says its payload's.
#[test]
fn the_shops_cards_each_say_their_role() {
    use slime_mould::mould::rounds::{Ammo, Card, Set, Shell};
    for c in Card::ALL {
        let r = draw::card_role(c);
        assert!(["Damage", "Fire", "Control", "Combo"].contains(&r.as_str()), "{c:?}: {r}");
    }
    let torch = Card::Ammo(Ammo { set: Set::Needle, shell: Shell::Torch, ..Ammo::default() });
    assert_eq!(draw::card_role(torch), "Fire");
    let plain = Card::Ammo(Ammo { set: Set::Slug, shell: Shell::Plain, ..Ammo::default() });
    assert_eq!(draw::card_role(plain), "Damage");
    let mut r = Run::new(4);
    r.won(3);
    let shop = shop_of(&r);
    let cards: Vec<_> = shop.rows.iter().filter(|x| x.group == "Cards").collect();
    assert!(!cards.is_empty());
    assert!(cards.iter().all(|x| !x.role.is_empty()), "{:?}", cards.iter().map(|x| (&x.name, &x.role)).collect::<Vec<_>>());
}
