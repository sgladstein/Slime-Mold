//! **Films of squads moving** (squad movement rework, 2026-11-16): the
//! window's own game, camera and drawing, stepped at a real frame rate
//! and every frame saved, so what a player sees between the game's 15
//! steps a second shows too (the narrow-gap films of 11-15 saved one
//! frame a step, which hid it). Ignored; run by hand on software Vulkan:
//!
//! `FILM=DIR FILM_MAP=planet:1:1 FILM_N=40 FILM_DO=steer cargo test
//! --release --bin larder-world film_moves -- --ignored --nocapture`
//!
//! `FILM_DO`: `steer` (WASD east, north, west, let go, through the
//! window's own keys), `send:X,Y` (a right click there, dish cells) or
//! `far` (a right click on the crystal furthest within 120 dish cells).
//! `FILM_FPS` (60), `FILM_SECS` (12), `FILM_ZOOM` (8), `FILM_SIZE`
//! (960x540), `FILM_FOLLOW` (1: the camera follows the squad as in play;
//! 0: it stays on `FILM_CENTRE`, dish cells).

use super::*;

#[test]
#[ignore]
fn film_moves() {
    let env = |k: &str| std::env::var(k).ok();
    let num = |k: &str, d: f32| env(k).map_or(d, |v| v.parse().unwrap());
    let pair = |v: &str| {
        let (a, b) = v.split_once(',').unwrap();
        (a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap())
    };
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((960, 540), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let args = Args { map: Some(env("FILM_MAP").unwrap_or("planet:1:1".into())), seed: num("FILM_SEED", 1.0) as u64, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, size, &device, &queue).unwrap();
    let n = num("FILM_N", 40.0) as usize;
    {
        let g = app.game.as_mut().unwrap();
        g.rules.max_squad = g.rules.max_squad.max(n);
        // `FILM_STEER=0`: the walk before the rework (`Rules::steer`).
        if env("FILM_STEER").is_some_and(|v| v == "0") {
            g.rules.steer = false;
        }
        g.bank = 1e9;
        while g.alive() < n && g.apply(Cmd::BuyNow) {}
    }
    let fps = num("FILM_FPS", 60.0);
    let dt = 1.0 / fps;
    let zoom = num("FILM_ZOOM", 8.0);
    let follow = env("FILM_FOLLOW").is_none_or(|v| v != "0");
    // Two game seconds for the bought soldiers to gather.
    for _ in 0..(2.0 / dt) as usize {
        app.squad_frame(dt);
        app.step(dt);
    }
    let what = env("FILM_DO").unwrap_or("steer".into());
    let sc = app.game.as_ref().unwrap().world.scale();
    let centre = env("FILM_CENTRE").map(|v| pair(&v)).map(|c| (c.0 * sc, c.1 * sc)).unwrap_or_else(|| app.game.as_ref().unwrap().middle(0).unwrap());
    app.camera.centre_on(centre);
    app.camera.zoom_to(zoom, app.camera.to_screen(centre));
    app.camera.centre_on(centre);
    if let Some(sq) = app.sq.as_mut() {
        sq.follow = follow;
        sq.put = None;
    }
    let order = |app: &mut App, p: (f32, f32)| {
        app.game.as_mut().unwrap().apply(Cmd::SquadOrder(0, Order::Move(p.0, p.1)));
    };
    if let Some(p) = what.strip_prefix("send:") {
        let p = pair(p);
        order(&mut app, (p.0 * sc, p.1 * sc));
    } else if what == "far" {
        let g = app.game.as_ref().unwrap();
        let at = g.middle(0).unwrap();
        let d = |c: (f32, f32)| (c.0 - at.0).hypot(c.1 - at.1);
        let c = g.world.crystals().into_iter().map(|c| c.0).filter(|&c| d(c) <= 120.0 * sc).max_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap();
        order(&mut app, c);
    }
    // `steer`: the window's own keys, W A S D.
    let keys = |t: f32| -> [bool; 4] {
        if t < 3.0 {
            [false, false, false, true]
        } else if t < 5.5 {
            [true, false, false, false]
        } else if t < 8.0 {
            [false, true, false, false]
        } else {
            [false; 4]
        }
    };
    // `FILM_RAW=1`: soldiers drawn where the game's last step put them
    // (as before the rework), not between steps.
    if env("FILM_RAW").is_some_and(|v| v == "1") {
        app.sub = Some(1.0);
    }
    // Each frame: where the first members are drawn, on the screen.
    let mut log = String::from("f,k,wx,wy,sx,sy\n");
    let secs = num("FILM_SECS", 12.0);
    for f in 0..(secs / dt) as usize {
        let t = f as f32 * dt;
        if what == "steer" {
            let k = keys(t);
            if let Some(sq) = app.sq.as_mut() {
                if sq.keys != k {
                    sq.keys = k;
                    app.send_steer();
                }
            }
        }
        app.squad_frame(dt);
        if !follow {
            app.camera.centre_on(centre);
        }
        app.step(dt);
        app.marks();
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        view.picture().save(format!("{dir}/f{f:04}.png")).unwrap();
        let a = app.between();
        let g = app.game.as_ref().unwrap();
        for (i, k) in g.members(0).into_iter().take(8).enumerate() {
            let s = g.soldiers[k];
            let w = (s.was.0 + (s.x - s.was.0) * a, s.was.1 + (s.y - s.was.1) * a);
            let p = app.camera.to_screen(w);
            log += &format!("{f},{i},{:.3},{:.3},{:.2},{:.2}\n", w.0, w.1, p.0, p.1);
        }
    }
    std::fs::write(format!("{dir}/drawn.csv"), log).unwrap();
}

/// **The end screens** (Look and interface, 2026-11-18): a run's planet
/// won, a run's planet lost and a sandbox round at its clock, each played
/// `FILM_SECS` (60) game seconds by the scripted hand `FILM_HAND`
/// (greedy), then ended as the game would end it, and the window's whole
/// picture saved as `DIR/end-<case>.png`. Ignored; run by hand on
/// software Vulkan:
///
/// `FILM=DIR cargo test --release --bin larder-world film_ends --
/// --ignored --nocapture`
///
/// `FILM_SIZE` (1280x800), `FILM_UI` (the UI size, 1 for 100%),
/// `FILM_CASES` (`won,lost,sandbox`; also `held`, planet 2 at the
/// stalemate limit, and `runwon`, the last planet won), `FILM_KEYS` (keys over the run's),
/// `FILM_DRAIN` (a second to empty the slime's most covered crystal).
#[test]
#[ignore]
fn film_ends() {
    use slime_mould::mould::larder::End;
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((1280, 800), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let secs: f32 = env("FILM_SECS").map_or(60.0, |v| v.parse().unwrap());
    let hand = env("FILM_HAND").unwrap_or("greedy".into());
    let cases = env("FILM_CASES").unwrap_or("won,lost,sandbox".into());
    for case in cases.split(',') {
        // The command line's own defaults (`main`'s `args`).
        let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, ..Default::default() };
        let args = match case {
            // Planet 1 of run seed 1 (the Drifter), won; planet 3 (the
            // Trunk), lost.
            // `held` (2026-11-22): planet 2 at the stalemate's limit;
            // `runwon`: the last planet won, the run's end.
            "won" | "lost" | "held" | "runwon" => {
                let mut r = Run::new(1);
                r.depth = match case {
                    "won" => 1,
                    "held" => 2,
                    "lost" => 3,
                    _ => slime_mould::mould::run::PLANETS,
                };
                // The run's earlier planets, won, for the lines that count them.
                r.stars = (1..r.depth).map(|d| [3, 2, 3, 1][d as usize % 4]).collect();
                run_args(&base, &start_menu(&base), &r)
            }
            _ => Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() },
        };
        // `FILM_KEYS` (2026-11-21, a before-and-after of the slime's
        // graph): engine keys and `set:RULE` keys over the run's, as
        // `k=v,k=v` (`crystal_keep=0,set:ceiling=0`).
        let mut args = args;
        for kv in env("FILM_KEYS").iter().flat_map(|v| v.split(',').map(str::to_string).collect::<Vec<_>>()) {
            let (k, v) = kv.split_once('=').expect("FILM_KEYS=k=v,k=v");
            args.keys.push((k.to_string(), v.to_string()));
        }
        let mut app = offscreen(args, size, &device, &queue).unwrap();
        if let Some(u) = env("FILM_UI") {
            app.canvas.as_mut().unwrap().ui.user = u.parse().unwrap();
        }
        app.prepare();
        let step = 1.0 / 15.0;
        let mut last = u64::MAX;
        // `FILM_DRAIN=T` (2026-11-21): at game second T the crystal the
        // slime covers most is emptied, as headless `LARDER_DRAIN`.
        let mut drain = env("FILM_DRAIN").map(|v| v.parse::<f32>().unwrap());
        while app.game.as_ref().is_some_and(|g| g.time() < secs && g.end.is_none()) {
            let g = app.game.as_mut().unwrap();
            let sec = g.world.ticks() / g.rules.tps as u64;
            if sec != last {
                last = sec;
                hands::plan(g, &hand);
            }
            if drain.is_some_and(|t| g.time() >= t) {
                drain = None;
                let cov = g.world.crystal_covered_each();
                if let Some(c) = (0..cov.len()).max_by_key(|&c| cov[c]) {
                    g.world.empty_crystal(c);
                    println!("drain t {:.1}: crystal {c}, {} of {} covered cells", g.time(), cov[c], cov.iter().sum::<usize>());
                }
            }
            app.step(step);
        }
        let g = app.game.as_mut().unwrap();
        let t = g.time();
        if case == "lost" {
            for s in g.soldiers.iter_mut() {
                s.alive = false;
            }
        }
        if g.end.is_none() {
            g.end = Some(match case {
                "won" | "runwon" => End::MouldWiped(t),
                "lost" => End::SquadWiped(t),
                "held" => End::Cap(0.3),
                _ => End::Cap(0.62),
            });
        }
        app.step(step);
        let fit = app.camera.fit();
        app.camera.zoom_to(fit, app.camera.to_screen(app.camera.centre()));
        app.camera.centre_on((app.camera.world.0 / 2.0, app.camera.world.1 / 2.0));
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/end-{case}.png");
        view.picture().save(&path).unwrap();
        let m = app.model(None, None);
        println!("{path}: {:?}", m.end.as_ref().map(|e| (&e.title, &e.tiles, &e.lines)));
        // `FILM_RATE=N` (2026-12-07): the difficulty rating picked with
        // its key, `DIR/end-<case>-rated.png`.
        if let Some(n) = env("FILM_RATE") {
            let key = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5][n.parse::<usize>().unwrap().clamp(1, 5) - 1];
            let (_, ev) = app.hud.key(key, true, false, &mut app.camera);
            println!("rate key {n}: {ev:?}");
            app.prepare();
            let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
            view.record(&mut enc, &app.camera, None);
            cp.record(&mut enc, &view.out, view.stride);
            queue.submit([enc.finish()]);
            let path = format!("{dir}/end-{case}-rated.png");
            view.picture().save(&path).unwrap();
        }
        // The Economy tab (2026-11-30), as a click on its tab opens it;
        // `FILM_HOVER=X,Y` (pixels) reads a chart there.
        app.hud.show_end_tab(1);
        if let Some(v) = env("FILM_HOVER") {
            let (x, y) = v.split_once(',').unwrap();
            app.hud.moved(Some((x.parse().unwrap(), y.parse().unwrap())));
        }
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/end-{case}-economy.png");
        view.picture().save(&path).unwrap();
        if let Some(e) = m.end.as_ref().and_then(|e| e.economy.as_ref()) {
            println!("{path}: {} | {:?} | ins {:?} | outs {:?} | pumps {:?} | {} spends, {} rows", e.lead, e.kpis, e.ins, e.outs, e.pumps, e.spends.len(), e.bank.len());
        }
        // The Shots tab (2026-12-01): `DIR/end-<case>-shots.png`.
        app.hud.show_end_tab(2);
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/end-{case}-shots.png");
        view.picture().save(&path).unwrap();
        if let Some(s) = m.end.as_ref().and_then(|e| e.shots.as_ref()) {
            println!("{path}: {} | {:?} | causes {:?} | {} squads", s.lead, s.kpis, s.causes, s.squads.len());
        }
        app.hud.show_end_tab(0);
    }
}

/// **The end's beat** (Look and interface, 2026-11-20, `ending`): a run's
/// planet played by `FILM_HAND` (greedy) to its verdict or `FILM_SECS`
/// game seconds, ended as `film_ends` ends it if it has not ended, then
/// the beat filmed as the window plays it, `FILM_FPS` (15) frames a
/// second at zoom `FILM_ZOOM` (6) on the squad, until a second after the
/// card is up: `DIR/<case>/f0000.png` on. `FILM_CASES` (`won,lost`): the
/// Drifter's planet 1 and the Trunk's planet 3 of run seed 1, as
/// `film_ends`.
///
/// `FILM=DIR cargo test --release --bin larder-world film_end_beat --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_end_beat() {
    use slime_mould::mould::larder::End;
    let env = |k: &str| std::env::var(k).ok();
    let num = |k: &str, d: f32| env(k).map_or(d, |v| v.parse().unwrap());
    let dir = env("FILM").expect("FILM=DIR");
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((960, 540), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let secs = num("FILM_SECS", 90.0);
    let hand = env("FILM_HAND").unwrap_or("greedy".into());
    let zoom = num("FILM_ZOOM", 6.0);
    let dt = 1.0 / num("FILM_FPS", 15.0);
    for case in env("FILM_CASES").unwrap_or("won,lost".into()).split(',') {
        let out = format!("{dir}/{case}");
        std::fs::create_dir_all(&out).unwrap();
        let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, ..Default::default() };
        let mut r = Run::new(1);
        r.depth = if case == "won" { 1 } else { 3 };
        let mut app = offscreen(run_args(&base, &start_menu(&base), &r), size, &device, &queue).unwrap();
        app.prepare();
        let mut last = u64::MAX;
        let over = |app: &App| app.game.as_ref().is_none_or(|g| g.end.is_some() || g.time() >= secs) || app.mission.as_ref().is_some_and(|m| m.verdict.is_some());
        while !over(&app) {
            let g = app.game.as_mut().unwrap();
            let sec = g.world.ticks() / g.rules.tps as u64;
            if sec != last {
                last = sec;
                hands::plan(g, &hand);
            }
            app.step(1.0 / 15.0);
        }
        let verdict = app.mission.as_ref().and_then(|m| m.verdict);
        let g = app.game.as_mut().unwrap();
        if g.end.is_none() && verdict.is_none() {
            if case == "lost" {
                for s in g.soldiers.iter_mut() {
                    s.alive = false;
                }
            }
            let t = g.time();
            g.end = Some(if case == "won" { End::MouldWiped(t) } else { End::SquadWiped(t) });
        }
        println!("{case}: t {:.1}, end {:?}, verdict {:?}, mould {}", g.time(), g.end, verdict.map(|v| (v.cause, v.stars)), g.mould);
        let n = g.soldiers.len().max(1) as f32;
        let at = g.soldiers.iter().fold((0.0, 0.0), |a, s| (a.0 + s.x / n, a.1 + s.y / n));
        app.beat = Some(Default::default());
        app.camera.centre_on(at);
        app.camera.zoom_to(zoom, app.camera.to_screen(at));
        app.camera.centre_on(at);
        for f in 0..((ending::END_BEAT + 1.0) / dt) as usize {
            app.step(dt);
            app.marks();
            app.prepare();
            let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
            view.record(&mut enc, &app.camera, None);
            cp.record(&mut enc, &view.out, view.stride);
            queue.submit([enc.finish()]);
            view.picture().save(format!("{out}/f{f:04}.png")).unwrap();
        }
        let g = app.game.as_ref().unwrap();
        println!("{case}: after the beat, world living {}, card {}", g.world.living(), app.model(None, None).end.is_some());
    }
}

/// **The pause menu's pictures** (Look and interface, 2026-11-19): a
/// sandbox round on the Fork a few seconds in, Esc pressed, and the
/// menu filmed; with `FILM_PAGES=main,experiments` each page in turn
/// (the Experiments page is clicked open from the menu's own button). A
/// switch may be preset as the command line's `try=` would
/// (`FILM_TRY=feel,crystal_regrow`), and `FILM_PICK=crystal_regrow`
/// turns one on from the page itself, so the picture shows a pick
/// waiting for Restart. `FILM_UI=2` for 200%; `FILM_RUN=1` plays planet 1 of a dev run.
///
/// `FILM=DIR cargo test --release --bin larder-world film_pause --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_pause() {
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((1920, 1080), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let mut args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    for t in env("FILM_TRY").unwrap_or_default().split(',').filter(|t| !t.is_empty()) {
        args.keys.extend(slime_mould::build::switches::keys_of(slime_mould::build::switches::parse_try(t).unwrap().1));
    }
    // FILM_RUN=1: planet 1 of a dev run from the start menu, so the
    // menu shows the run, Skip planet and End run (2026-11-30).
    let in_run = env("FILM_RUN").is_some();
    if in_run {
        let mut r = Run::new(1);
        r.dev = true;
        args.run = Some(r);
    }
    let base = args.clone();
    let mut app = offscreen(args, size, &device, &queue).unwrap();
    if in_run {
        app.base = Some((base, true));
        app.run = app.args.run.clone();
        app.run_file = Some(std::path::Path::new(&dir).join("run.txt"));
    }
    if let Some(u) = env("FILM_UI") {
        app.canvas.as_mut().unwrap().ui.user = u.parse().unwrap();
    }
    app.prepare();
    for _ in 0..(4.0 * 15.0) as usize {
        app.step(1.0 / 15.0);
    }
    let (_, ev) = app.hud.key(KeyCode::Escape, true, false, &mut app.camera);
    assert_eq!(ev, vec![HudEvent::Menu(MenuItem::Opened)]);
    let shoot = |app: &mut App, name: &str| {
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/pause-{name}.png");
        view.picture().save(&path).unwrap();
        println!("{path}");
    };
    for page in env("FILM_PAGES").unwrap_or("main".into()).split(',') {
        film_pause_page(&mut app, page, env("FILM_PICK").as_deref());
        shoot(&mut app, page);
    }
}

/// Opens pause menu page `page` (`main`: as Esc left it; `endrun`: End
/// run's confirm page (with `FILM_RUN`); `experiments`,
/// with `pick`'s switch turned to its first choice off the default from
/// the page, as a click on it would).
fn film_pause_page(app: &mut App, page: &str, pick: Option<&str>) {
    match page {
        "main" => {}
        "endrun" => app.hud.show_end_run(),
        "experiments" => {
            app.hud.show_experiments();
            if let Some(key) = pick {
                let row = slime_mould::build::switches::SWITCHES.iter().position(|s| s.key == key).expect("FILM_PICK: no such switch");
                let s = &slime_mould::build::switches::SWITCHES[row];
                let choice = s.names().iter().position(|n| *n == s.tried().name).unwrap();
                app.pick_experiment(row, choice).unwrap();
            }
        }
        _ => panic!("no pause page {page}"),
    }
}

/// **The held-Y split** (owner 2026-11-28 03:42Z): stills of a squad of
/// ten with Y held at each size the wheel steps through, the soldiers that
/// would go ringed and "k of n" at the cursor, which sits east of the
/// squad. `FILM_ZOOM` (8).
///
/// `FILM=DIR cargo test --release --bin larder-world film_split --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_split() {
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, (960, 540), &device, &queue).unwrap();
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e9;
        while g.alive() < 10 && g.apply(Cmd::BuyNow) {}
    }
    let dt = 1.0 / 15.0;
    for _ in 0..30 {
        app.squad_frame(dt);
        app.step(dt);
    }
    let zoom = env("FILM_ZOOM").map_or(8.0, |v| v.parse().unwrap());
    let centre = app.game.as_ref().unwrap().middle(0).unwrap();
    app.camera.centre_on(centre);
    app.camera.zoom_to(zoom, app.camera.to_screen(centre));
    app.camera.centre_on(centre);
    if let Some(sq) = app.sq.as_mut() {
        sq.follow = false;
    }
    let sc = app.game.as_ref().unwrap().world.scale();
    app.controls.cursor = Some(app.camera.to_screen((centre.0 + 8.0 * sc, centre.1)));
    assert!(app.squad_key(squadmode::SPLIT, true, false, false));
    let n = app.split_count().unwrap().1;
    let steps = squadmode::split_sizes(n).len();
    for _ in 0..steps {
        app.split_wheel(1);
    }
    for _ in 0..steps {
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let (k, n) = app.split_count().unwrap();
        let path = format!("{dir}/split-{k}-of-{n}.png");
        view.picture().save(&path).unwrap();
        println!("{path}");
        app.split_wheel(-1);
    }
}

/// **Split's slider on the squad panel** (owner 2026-11-30 17:45Z: "I
/// should be able to do it from the HUD"; 20:12Z: hold, move, release at
/// the split): a squad of `FILM_N` (10) with Split held, the cursor moved
/// from Split to a few places, the soldiers that would go ringed
/// (`DIR/split-slider-K.png`, K how many go). `FILM_SIZE` (1280x720),
/// `FILM_ZOOM` (8), `FILM_UI`.
///
/// `FILM=DIR cargo test --release --bin larder-world film_split_slider --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_split_slider() {
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((1280, 720), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
    let mut app = offscreen(args, size, &device, &queue).unwrap();
    if let Some(u) = env("FILM_UI") {
        app.canvas.as_mut().unwrap().ui.user = u.parse().unwrap();
    }
    {
        let g = app.game.as_mut().unwrap();
        g.bank = 1e9;
        let want: usize = env("FILM_N").map_or(10, |v| v.parse().unwrap());
        while g.alive() < want && g.apply(Cmd::BuyNow) {}
    }
    let dt = 1.0 / 15.0;
    for _ in 0..30 {
        app.squad_frame(dt);
        app.step(dt);
    }
    let zoom = env("FILM_ZOOM").map_or(8.0, |v| v.parse().unwrap());
    let centre = app.game.as_ref().unwrap().middle(0).unwrap();
    app.camera.centre_on(centre);
    app.camera.zoom_to(zoom, app.camera.to_screen(centre));
    app.camera.centre_on(centre);
    if let Some(sq) = app.sq.as_mut() {
        sq.follow = false;
    }
    let shoot = |app: &mut App, name: &str| {
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/{name}.png");
        view.picture().save(&path).unwrap();
        println!("{path}");
    };
    // Split held: the slider opens with the half under the cursor, and
    // the cursor's travel moves the split.
    app.prepare();
    let at = app.hud.split_button().expect("a Split button");
    app.hud.moved(Some(at));
    app.prepare();
    app.hud.open_split();
    // FILM_HURT=N: N soldiers at a third of their health, and Shift held,
    // so the slider takes the most wounded (owner 2026-11-30 20:49Z).
    if let Some(h) = env("FILM_HURT").and_then(|v| v.parse::<usize>().ok()) {
        let g = app.game.as_mut().unwrap();
        let q = g.active.unwrap();
        for k in g.members(q).into_iter().rev().take(h) {
            g.soldiers[k].hp = g.rules.hp * 0.33;
        }
        app.hud.shift = true;
    }
    let s = app.hud.scale;
    for dx in [0.0, -60.0, 45.0, 200.0] {
        app.hud.moved(Some((at.0 + dx * s, at.1 - 20.0 * s)));
        app.prepare();
        let k = app.hud.split_choice().unwrap();
        shoot(&mut app, &format!("split-slider-{k}"));
    }
}

/// **The Food panel and the pause menu's Economy page** (2026-11-30, step 3
/// of the owner's economy readout): planet 1 of run seed 1 played by
/// `FILM_HAND` (strat:scott) for `FILM_SECS` (150) game seconds, then the
/// Food panel opened as a click on the food pill opens it
/// (`DIR/food.png`), and the pause menu on its Economy page
/// (`DIR/pause-economy.png`). `FILM_SIZE` (1920x1080), `FILM_UI`.
///
/// `FILM=DIR cargo test --release --bin larder-world film_food --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_food() {
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((1920, 1080), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let secs: f32 = env("FILM_SECS").map_or(150.0, |v| v.parse().unwrap());
    let hand = env("FILM_HAND").unwrap_or("strat:scott".into());
    let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, ..Default::default() };
    let r = Run::new(1);
    let args = run_args(&base, &start_menu(&base), &r);
    let mut app = offscreen(args, size, &device, &queue).unwrap();
    if let Some(u) = env("FILM_UI") {
        app.canvas.as_mut().unwrap().ui.user = u.parse().unwrap();
    }
    app.prepare();
    let mut last = u64::MAX;
    while app.game.as_ref().is_some_and(|g| g.time() < secs && g.end.is_none()) {
        let g = app.game.as_mut().unwrap();
        let sec = g.world.ticks() / g.rules.tps as u64;
        if sec != last {
            last = sec;
            hands::plan(g, &hand);
        }
        app.step(1.0 / 15.0);
    }
    let shoot = |app: &mut App, name: &str| {
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/{name}.png");
        view.picture().save(&path).unwrap();
        println!("{path}");
    };
    app.hud.show_food(true);
    let m = app.model(None, None);
    if let Some(f) = &m.food {
        println!("food: now {:?} | {} | {} | {} spends", f.now, f.afford, f.sum, f.spends.len());
    }
    shoot(&mut app, "food");
    app.hud.show_food(false);
    let (_, ev) = app.hud.key(KeyCode::Escape, true, false, &mut app.camera);
    assert_eq!(ev, vec![HudEvent::Menu(MenuItem::Opened)]);
    shoot(&mut app, "pause-main");
    app.hud.show_economy();
    shoot(&mut app, "pause-economy");
    // The Shots page (2026-12-01, the run's live meter from the gun
    // range's counters): `DIR/pause-shots.png`. And what the meter's
    // counting costs a step (`FightTally::observe`, run every step of a
    // run's planet): the last step's shots observed again and again.
    if let Some(g) = app.game.as_ref() {
        let mut t = slime_mould::mould::larder_world::tally::FightTally::new(g);
        let at = std::time::Instant::now();
        for _ in 0..2000 {
            t.observe(g);
        }
        println!("tally observe: {:.2} µs a step ({} shots this step)", at.elapsed().as_secs_f64() * 1e6 / 2000.0, g.last_shots.len());
    }
    app.hud.show_shots();
    let m = app.model(None, None);
    if let Some(s) = &m.shots {
        println!("shots: {} | {:?} | causes {:?} | {} squads", s.lead, s.kpis, s.causes, s.squads.len());
    }
    shoot(&mut app, "pause-shots");
}

/// **The gun range's A against B** (improvement B, the owner's pick
/// 2026-12-02 01:30Z): a box (`FILM_BOX`, a Charge at the far end by
/// default; `charge,20` until 12-03) run as a
/// Trial with the armory's plain rifle, pinned as A, then the card
/// `FILM_CARD` (Pierce) fitted in the armory, which lays a fresh box, and
/// a second Trial: `DIR/range-a.png` on A's result and `DIR/range-ab.png`
/// on B's, the tiles' changes from A beside each number. `FILM_SIZE`
/// (1600x900); `FILM_X5=1` plays a Trial x5 a side (the spread).
///
/// `FILM=DIR cargo test --release --bin larder-world film_range_ab --
/// --ignored --nocapture`
#[test]
#[ignore]
fn film_range_ab() {
    use slime_mould::mould::range_box::Spec;
    use slime_mould::mould::run::Pick;
    let env = |k: &str| std::env::var(k).ok();
    let dir = env("FILM").expect("FILM=DIR");
    std::fs::create_dir_all(&dir).unwrap();
    let Some((device, queue)) = gpu() else { panic!("no gpu") };
    let size = env("FILM_SIZE").map_or((1600, 900), |v| {
        let (a, b) = v.split_once('x').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    });
    let spec = Spec::parse(&env("FILM_BOX").unwrap_or("charge".into())).unwrap();
    let run = Run::range(3);
    let args = Args { squads: true, seed: spec.seed, scale: 2, walkers: 5000, range: Some(run.clone()), range_box: Some(spec), ..Default::default() };
    let mut app = offscreen(args, size, &device, &queue).unwrap();
    app.range = Some(run.clone());
    let shoot = |app: &mut App, name: &str| {
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/{name}.png");
        view.picture().save(&path).unwrap();
        println!("{path}");
    };
    // FILM_X5=1: each side a Trial x5 (seeds 1 to 5) instead of one Trial.
    let x5 = env("FILM_X5").is_some();
    let trial = |app: &mut App| {
        app.prepare();
        // With A pinned, closing the armory on new gear already started
        // the Trial (pick C).
        let running = app.range_box.as_ref().is_some_and(|rb| rb.holds_orders());
        if !running && x5 {
            app.range_series();
        } else if !running {
            app.range_trial();
        }
        let step = app.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32).unwrap();
        for _ in 0..((if x5 { 120.0 } else { 40.0 }) / step) as usize {
            if app.paused {
                break;
            }
            app.step(step);
            app.settle();
            app.range_frame(step);
        }
        // The plain rifle's hidden fights done, so the DPS shows (12-03).
        app.rifle_finish();
        let rb = app.range_box.as_ref().unwrap();
        let t = &rb.tally;
        let rifle = app.rifle_rate(&rb.spec);
        println!("trial: {:.1} s, {} shots, {} hits, {} killed, {:.1} hp lost, first shot {:?}, {:.2} kills a soldier-second, rifle {rifle:?}", t.secs, t.fired(), t.hits(), t.total(), t.hp_lost, t.first_shot, t.per_soldier());
        if let Some(sp) = rb.spread.as_ref() {
            println!("spread: {sp:?}");
        }
    };
    trial(&mut app);
    shoot(&mut app, "range-a");
    app.range_pin();
    let card = env("FILM_CARD").unwrap_or("Pierce".into());
    let mut more = app.range.clone().unwrap();
    let rows = more.shop();
    let Some(pick) = rows.iter().find(|x| matches!(x.pick, Pick::Offer(_)) && x.name.contains(card.as_str())).map(|x| x.pick) else {
        let names: Vec<&str> = rows.iter().filter(|x| matches!(x.pick, Pick::Offer(_))).map(|x| x.name.as_str()).collect();
        panic!("FILM_CARD {card} is not on offer; these are: {names:?}");
    };
    assert!(more.pick(pick));
    app.range = Some(more);
    app.close_armory();
    // B's Trial 5 s in: the orders-held line.
    let step = app.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32).unwrap();
    for _ in 0..(5.0 / step) as usize {
        app.step(step);
        app.settle();
        app.range_frame(step);
    }
    shoot(&mut app, "range-b-mid");
    trial(&mut app);
    shoot(&mut app, "range-ab");
}
