//! Recording without a window: films, sound and the shot marks. Moved out
//! of `larder-world.rs` unchanged (C9, 2026-11-14).

use super::*;

/// **No window** (`look=DIR`): the round played by a simple hand, with the
/// window's whole picture (the look, marks and HUD) saved at the game
/// seconds in `at`, and the counts beside each printed: what the window
/// shows, checkable where there is no screen (the cloud's software
/// Vulkan). Hands: `rush` (all attack the core), `farm` (all harvest the
/// crystal nearest the larder, buying soldiers from 1,200 food), `idle`.
// Two more than clippy's seven: the look's options are plain values from
// the command line, and a struct for them would only rename them.
#[allow(clippy::too_many_arguments)]
pub(super) fn headless(args: Args, dir: &str, hand: &str, at: &[f32], screen: (u32, u32), wav: Option<&str>, time_holes: bool, fixed: Option<(f32, f32, f32)>, cut: Option<Cut>, bank: Option<f32>, booms: &[(f32, f32, f32, Option<Vec<rounds::Card>>)], bosses: &[(f32, f32, f32)], turrets: &[(Kind, (f32, f32), f32)], renders: &[usize], menu_page: Option<(slime_mould::world::start::Page, &str)>, hover: Option<(f32, f32)>, hover_to: Option<(f32, f32)>, select: bool, drags: &[(String, String)], scroll: i32) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    let (device, queue) = gpu().ok_or("no GPU adapter")?;
    let mut load_at = args.load_at.clone();
    let mut tload_at = args.tload_at.clone();
    let tgun = args.tgun;
    let tfam = args.tfam.clone();
    let mut app = offscreen(args, screen, &device, &queue)?;
    // `LARDER_DISH=CARDS` (living card art, 2026-12-01): the shop's card
    // dish for the run's planet ahead, loaded with CARDS, a picture each
    // `at=` game second of its loop (`card_dish`).
    if let (Ok(cards), Some(r)) = (std::env::var("LARDER_DISH"), app.args.run.as_ref()) {
        let cards = rounds::parse(&cards).ok_or("LARDER_DISH=CARDS: a card list")?;
        let t0 = std::time::Instant::now();
        let mut d = super::card_dish::CardDish::new(&device, &queue, r)?;
        println!("  card dish built in {:.2} s", t0.elapsed().as_secs_f32());
        d.show(Some(cards));
        if let (Ok(b), Some(g)) = (std::env::var("LARDER_DISH_BOOM"), d.game_mut()) {
            let c = rounds::parse(&b).ok_or("LARDER_DISH_BOOM")?;
            let at = (g.world.e.dish.w as f32 * 0.78, g.world.e.dish.h as f32 * 0.5);
            g.with_rounds(|rd, g| rd.cast_cards_at(g, at, &c));
            g.step();
            println!("  boom {b} at {at:?}: gassed {} killed {}", g.rounds.gassed, g.rounds.killed);
        }
        let (mut t, dt) = (0.0f32, 1.0 / 30.0);
        let (lw, lh) = (slime_mould::world::canvas::LIVE_W, slime_mould::world::canvas::LIVE_H);
        let target = device.create_buffer(&wgpu::BufferDescriptor { label: Some("dish copy"), size: (lw * lh * 4) as u64, usage: wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        for &want in at {
            let t0 = std::time::Instant::now();
            let n0 = t;
            while t + 1e-4 < want {
                d.tick(dt);
                t += dt;
            }
            if t > n0 {
                println!("  ticks to {t:.1} s: {:.2} ms a frame (software GPU)", t0.elapsed().as_secs_f32() * 1e3 / ((t - n0) / dt));
            }
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("dish") });
            d.record_to(&mut enc, (&target, 0, lw));
            queue.submit([enc.finish()]);
            let path = format!("{dir}/dish-{:05}ms.png", (t * 1000.0).round() as u32);
            d.picture().save(&path).map_err(|e| format!("{path}: {e}"))?;
            if let Some(g) = d.game() {
                println!("{path}: t {:.1}, {} walkers, {} killed by cards, {} gassed, cast {:?} dropped {} unsupported {} short {}, soldiers {}, shots {}", g.time(), g.world.e.alive(), g.rounds.killed, g.rounds.gassed, g.rounds.cast, g.rounds.dropped, g.rounds.unsupported, g.rounds.short, g.soldiers.iter().filter(|s| s.alive).count(), g.last_shots.len());
            }
        }
        return Ok(());
    }
    if let (Some(b), Some(g)) = (bank, app.game.as_mut()) {
        g.bank = b;
    }
    // `turret=X,Y` and the other kinds: standing from the start (the
    // building films).
    if let Some(g) = app.game.as_mut() {
        for (i, &(kind, at, _)) in turrets.iter().enumerate().filter(|(_, b)| b.2 <= 0.0) {
            stand(g, kind, at, renders.contains(&i))?;
        }
    }
    // `menu=PAGE`: the start menu's page drawn over the round, as the
    // window shows it (the menu's pictures).
    let mut shop_run = None;
    let mut more_picks: Vec<String> = Vec::new();
    let mut landing_run = None;
    if let Some((p, flag)) = menu_page {
        // `menu=shop-mid@TAB@NAME`: the shop on its tab TAB with the row
        // NAME picked (its pane), as a click picks it (Shop B, 11-15).
        let (flag, extra) = flag.split_once('@').unwrap_or((flag, ""));
        let mut m = start_menu(&app.args);
        // The gun range's armory (`range=SEED menu=shop`) over its round,
        // as H opens it; a drag changes the range's gun. Not paused: the
        // film steps through `App::step`, which holds still while paused,
        // so a frame's steps never ended (its first try hung on frame 1).
        // Give the armory's frames a few hundredths of a second apart.
        if let (slime_mould::world::start::Page::Shop, Some(r)) = (p, app.range.as_ref()) {
            m.shop = Some(shop_of(r));
            app.set_armory(true);
        }
        // The run's shop (`run=SEED menu=shop`): as after its first planet
        // won with two stars, so the picture has points to spend.
        if let (slime_mould::world::start::Page::Shop, Some(r), false) = (p, app.run.as_ref(), app.armory) {
            let mut r = r.clone();
            // Landed deep (`run=SEED:DEPTH`): the planets before count as
            // skipped, as `Run::skip` scores them, so the strip's stars sit
            // on their own planets.
            while r.stars.len() + 1 < r.depth as usize {
                r.stars.push(0);
            }
            let wave = flag == "shop-wave" || flag == "shop-store";
            if r.points == 0 && !wave {
                r.won(2);
            }
            // `menu=shop-mid` films a run three planets in: cards in the
            // gun and the bag, a second gun bought, armour and turrets, and
            // points left; `shop-build` and `shop-tools` with that tab open,
            // `shop-mid@TAB@NAME` with that tab open and that row picked.
            // `menu=shop-wave` and `shop-store` (2026-12-01): the endless
            // mode's shop between waves on the loadout panel, the pick of
            // three and the whole store, 200 points in.
            if wave {
                // As the endless mode's own run (`Run::endless`): its
                // heading and the next wave's pane, not a planet's (12-16).
                r.endless = true;
                r.field = true;
                r.field_squad = Some((0, 0));
                r.endless_sale(flag == "shop-store", 200, if flag == "shop-store" { 5 } else { 3 });
                m.notice = Some(crate::endless_shop::sale_line(flag == "shop-store", if flag == "shop-store" { 5 } else { 3 }));
            } else if flag != "shop" {
                r.won(2);
                r.won(3);
                r.points += 900;
                for _ in 0..3 {
                    r.pick(slime_mould::mould::run::Pick::Offer(0));
                }
                r.pick(slime_mould::mould::run::Pick::Gun(1));
                // A fresh offer, one more card (the gun is full: it goes
                // in the bag), and a fresh offer again.
                // Fresh draws (dev mode's redraw, so they differ).
                let reroll = |r: &mut Run| {
                    let dev = std::mem::replace(&mut r.dev, true);
                    r.pick(slime_mould::mould::run::Pick::DevReroll);
                    r.dev = dev;
                };
                reroll(&mut r);
                r.pick(slime_mould::mould::run::Pick::Offer(0));
                reroll(&mut r);
                for p in [r.shop().iter().find(|x| x.name == "Armour").map(|x| x.pick), r.shop().iter().find(|x| x.name == "Turrets").map(|x| x.pick)].into_iter().flatten() {
                    r.pick(p);
                }
                // `menu=shop-turrets` (the turrets thread, 2026-11-16): the
                // gun slots switched to the turrets' deck, with the first
                // bag card that fits put on it.
                // `menu=shop-loadouts` (the loadout page, 2026-11-27): a
                // Lobber and a Sprayer bought (each a loadout, quick to
                // build), a card on the Lobber, and an empty loadout;
                // `shop-loadouts-lobber` with the Lobber's loadout shown.
                if flag.starts_with("shop-loadouts") {
                    let points = r.points;
                    r.points = 100_000;
                    for (k, kind) in [slime_mould::mould::turrets::TurretKind::Lobber, slime_mould::mould::turrets::TurretKind::Sprayer].into_iter().enumerate() {
                        r.turret_offers = vec![slime_mould::mould::turrets::Turret::roll(kind, 11 + k as u64, 3)];
                        r.pick(slime_mould::mould::run::Pick::Turret(0));
                    }
                    r.points = points;
                    if let Some(l) = r.loadouts.iter().position(|l| l.turret.is_some_and(|t| r.turrets.get(t).is_some_and(|t| t.kind == slime_mould::mould::turrets::TurretKind::Lobber))) {
                        r.edit(l);
                        r.cards.push((slime_mould::mould::rounds::Card::Wide, false));
                        if let Some(i) = (0..r.cards.len()).find(|&i| !r.cards[i].1 && r.fits(r.cards[i].0)) {
                            r.pick(slime_mould::mould::run::Pick::Card(i));
                        }
                    }
                    let lobber = r.editing;
                    r.pick(slime_mould::mould::run::Pick::NewLoadout);
                    r.edit(if flag == "shop-loadouts-lobber" { lobber } else { 0 });
                }
                if flag == "shop-turrets" {
                    r.pick(slime_mould::mould::run::Pick::EditTurrets);
                    if let Some(i) = (0..r.cards.len()).find(|&i| !r.cards[i].1 && r.fits(r.cards[i].0)) {
                        r.pick(slime_mould::mould::run::Pick::Card(i));
                    }
                }
            }
            m.shop = Some(shop_of(&r));
            m.run_live = true;
            if flag == "shop-landing" {
                landing_run = Some(r.clone());
            }
            // The run the shop shows is the app's, so a drag (`drag=`)
            // changes it as the window's would.
            // So does a picked row (`@TAB@NAME`): a card on the shelf
            // picked is tried on in it (`App::sync_trial`).
            // And the hidden test fight's (`LARDER_TESTFIGHT=1`, 12-01).
            // And the shop card's dish (living card art, 2026-12-02),
            // which reads the cards of the shop's rows off the app's run:
            // so always.
            shop_run = Some(r);
        }
        // `menu=stars@STEP` (the star map, 2026-11-26): the run won up to
        // step STEP (2 by default), a fork picked at each step by turns,
        // so the route bends across the map.
        if let (slime_mould::world::start::Page::Stars, Some(r)) = (p, app.run.as_ref()) {
            let mut r = r.clone();
            let to: u32 = extra.parse().unwrap_or(2).clamp(2, slime_mould::mould::run::PLANETS);
            r.depth = 1;
            r.route.truncate(1);
            while (r.depth < to || !r.choosing()) && !r.over && r.depth < slime_mould::mould::run::PLANETS {
                if r.choosing() {
                    let c = r.choices();
                    let k = c[(r.depth as usize * 7 + 1) % c.len()].k;
                    r.choose(k, false);
                }
                r.won([2, 3, 1][r.depth as usize % 3]);
            }
            m.stars = Some(menu::star_view(&r));
            m.run_live = true;
            app.run = Some(r);
        }
        // `menu=main-run|main-won|main-lost` (Look D, 11-24): the main
        // page's Run row and its strip with the run three planets in, won
        // (every planet freed) or lost on planet 4.
        if let (slime_mould::world::start::Page::Main, Some(r), true) = (p, app.run.as_ref(), flag.starts_with("main-")) {
            // From planet 1, whatever planet `run=` landed on: the strip
            // reads stars by planet, and a real run reaches planet N only
            // through planets 1 to N-1 (`Run::skip` scores a 0).
            let mut r = r.clone();
            r.depth = 1;
            let n = if flag == "main-won" { slime_mould::mould::run::PLANETS } else { 3 };
            for k in 0..n {
                if !r.over {
                    r.won([2, 3, 1][k as usize % 3]);
                }
            }
            if flag == "main-lost" {
                r.lost();
            }
            // About 18 minutes a planet, so the line shows a play time.
            r.played = 1075.0 * r.depth as f32;
            if r.over {
                m.run_end = Some(menu::run_view(&r));
                m.run_live = false;
                app.run = None;
            } else {
                m.run_live = true;
                app.run = Some(r);
            }
        }
        // `menu=runs` and `main-runs` (Direction 11-24): the Past runs
        // page, and the main page with its row, over three made-up ended
        // runs on `run=`'s seed.
        if flag == "runs" || flag == "main-runs" || flag == "met" || flag == "notes" {
            if let Some(r) = app.run.clone().or_else(|| app.args.run.clone()) {
                m.runs = runs::film_runs(&r);
            }
        }
        // `menu=met` (Direction 11-24): the Slimes met page over those
        // runs, and the threats of planets 1 to 3 met with made-up counts
        // (a film's PC has seen no hint).
        // `menu=notes` (2026-12-01): the Field notes page over made-up finds.
        if flag == "met" || flag == "main-runs" || flag == "notes" {
            m.notes = super::field_notes::film_entries();
        }
        if flag == "met" || flag == "main-runs" || flag == "notes" {
            m.met = super::met::entries(&m.runs, None);
            for (k, e) in m.met.iter_mut().enumerate().filter(|(_, e)| e.group > 0) {
                if ["Strikers", "Fruiting", "Cores", "Waves", "Hunter", "Wanderer", "Pinwheel"].contains(&e.name.as_str()) {
                    (e.met, e.beaten, e.won) = (true, 2 + k as u32 % 3, u32::from(k % 4 == 0));
                }
            }
        }
        m.show(p);
        match flag {
            "shop-build" => {
                m.open_shop_tab_named("Guns");
            }
            "shop-tools" => {
                m.open_shop_tab_named("Tools");
            }
            // The landing card over the shop (the time between planets,
            // 11-24), for the run's planet as `run=` landed it.
            "shop-landing" => {
                let saved = (app.menu.take(), app.run.clone());
                app.run = landing_run.take().or_else(|| app.args.run.clone());
                app.menu = Some(start_menu(&app.args));
                app.show_landing();
                m.landing = app.menu.take().and_then(|x| x.landing);
                (app.menu, app.run) = saved;
            }
            // The build page's second tab, the things to try (11-18, the
            // Look and interface lane's).
            "news-try" => m.open_news_tab(1),
            // Options' tabs as Tab opens them: Screen (11-22), Game,
            // Planet, Experiments (11-17, the declared switches), Slime
            // tuning (named "The mould" and third until 11-24).
            "options-planet" | "options-mould" | "options-experiments" => {
                for _ in 0..match flag {
                    "options-planet" => 2,
                    "options-experiments" => 3,
                    _ => 4,
                } {
                    m.key(KeyCode::Tab, true);
                }
            }
            _ => {}
        }
        let mut extra = extra.split('@');
        if let Some(tab) = extra.next().filter(|t| !t.is_empty() && p != slime_mould::world::start::Page::Stars) {
            if !m.open_shop_tab_named(tab) {
                return Err(format!("menu=...@{tab}: no such shop tab"));
            }
        }
        if let Some(name) = extra.next() {
            if name.starts_with("buy:") || name.starts_with("cmp:") || name.starts_with("tab:") {
                more_picks.push(name.into());
            } else if !m.pick_named(name) {
                return Err(format!("menu=...@{name}: no such row on the tab"));
            }
        }
        // More names (`@TAB@A@B`): each picked after, so several cards
        // ride on trial together (12-05).
        more_picks.extend(extra.map(String::from));
        app.menu = Some(m);
    }
    if shop_run.is_some() {
        app.run = shop_run;
    }
    // A card on the shelf picked is tried on, as a click on it does.
    if app.menu.as_ref().is_some_and(|m| m.page == slime_mould::world::start::Page::Shop) {
        app.sync_trial();
        for name in &more_picks {
            // `@buy:NAME` (the store review, 12-16): that offer bought, as
            // its pane's Buy does, after the shelf's places are noted, so
            // the film shows the place it leaves.
            // (Straight on the run, not through `menu_event`, whose shop
            // turns to the star map while the film's route still forks.)
            // `@tab:NAME` (12-16): that tab opened after the picks before
            // it (the cards on trial stay on).
            if let Some(n) = name.strip_prefix("tab:") {
                if !app.menu.as_mut().is_some_and(|m| m.open_shop_tab_named(n)) {
                    return Err(format!("menu=...@tab:{n}: no such shop tab"));
                }
                app.sync_trial();
                continue;
            }
            // `@cmp:NAME` (12-16): that offer put in the compare tab, which
            // then shows.
            if let Some(n) = name.strip_prefix("cmp:") {
                let Some(m) = app.menu.as_mut() else { return Err("menu=...@cmp: no menu".into()) };
                if !m.compare_named(n) {
                    return Err(format!("menu=...@cmp:{n}: no such card, gun or turret"));
                }
                m.open_shop_tab_named(slime_mould::world::start::COMPARE);
                continue;
            }
            if let Some(n) = name.strip_prefix("buy:") {
                let (Some(m), Some(r), None) = (app.menu.as_mut(), app.run.as_mut(), app.trial.as_ref()) else {
                    return Err(format!("menu=...@buy:{n}: a run's shop, nothing on trial"));
                };
                m.settle_shelves();
                let at = m.shop.as_ref().and_then(|s| s.rows.iter().position(|x| x.name == n && !x.on && x.group != slime_mould::world::start::BAG && x.group != slime_mould::world::start::OWNED));
                let Some(pick) = at.and_then(|i| r.shop().get(i).map(|x| x.pick)) else {
                    return Err(format!("menu=...@buy:{n}: no such offer"));
                };
                r.pick(pick);
                m.shop = Some(shop_with(r, None));
                continue;
            }
            if !app.menu.as_mut().is_some_and(|m| m.pick_named(name)) {
                return Err(format!("menu=...@{name}: no such row on the tab"));
            }
            app.sync_trial();
        }
        // `LARDER_TESTFIGHT=1`: the shop's hidden test fight run to its
        // end first (`testfight.rs`, 12-01; about 25 s on the software GPU).
        if std::env::var("LARDER_TESTFIGHT").is_ok_and(|v| v != "0") {
            app.test_fight_finish();
        }
    }
    // `hover=X,Y` over a menu page: its pointer there (the shop's detail
    // box describes the card under it).
    if let (Some(m), Some(p), true) = (app.menu.as_mut(), hover, drags.is_empty()) {
        m.moved(Some(p));
    }
    // `drag=`: where each drag starts and ends on the screen, found once
    // the shop is laid out (the slots stay put as cards move).
    let mut drag_path: Vec<((f32, f32), (f32, f32))> = Vec::new();
    // The game second the shop card's dish was last played to.
    let mut dish_t = 0.0f32;
    // `go` (the range's armory closed): the drags share the frames before
    // the film's first whole second, the round plays after. A drag from a
    // gun to itself is a click on it.
    let go = drags.iter().any(|d| d.0 == "go");
    let drags: Vec<&(String, String)> = drags.iter().filter(|d| d.0 != "go").collect();
    let still = if go { at.iter().take_while(|&&t| t < at[0].floor() + 1.0).count() } else { at.len() };
    if !drags.is_empty() {
        // The shop's tab that holds the first card dragged (Shop B, 11-15:
        // the cards for sale are on a tab of their own).
        if let (Some(m), Some(a)) = (app.menu.as_mut(), drags.iter().map(|d| d.0.as_str()).find(|a| a.parse::<usize>().is_err() && *a != "bag")) {
            m.open_shop_tab_named(a);
        }
        app.prepare();
        let m = app.menu.as_ref().ok_or("drag= needs menu=shop..")?;
        let at = |s: &str| match s.parse::<usize>() {
            Ok(k) => m.slot_at(k.saturating_sub(1)),
            Err(_) if s == "bag" => m.bag_at(),
            Err(_) => m.card_at(s),
        };
        for &(a, b) in &drags {
            drag_path.push((at(a).ok_or_else(|| format!("drag=: no {a} in the shop"))?, at(b).ok_or_else(|| format!("drag=: no {b} in the shop"))?));
        }
    }
    if wav.is_some() {
        let mut bank = VoiceBank::new(48_000, app.args.seed);
        bank.set_music(slime_mould::sound::music::Music::load_game(48_000));
        app.tape = Some((bank, Vec::new()));
    }
    // The recording's ear: on the squad, at the window's opening zoom.
    let span = app.camera.span();
    let mut voice_at = u64::MAX;
    let step = { let r = Rules::default(); r.frame_ticks as f32 / r.tps as f32 };
    let mut last_sec = u64::MAX;
    // The origin's deepest fall while it stands (once a second, from the
    // `origin t` line): its members and the most it had held by then, at
    // the second it was furthest below that most, so a lost snipe shows
    // how close it came (the Enemy lane, 11-24). Its plain lowest would be
    // its birth, a handful of members.
    let mut origin_low = (0u32, 0u32);
    // `hand=` a player AI style (boom, claim, late, fort, strike) plays
    // through `larder_world_ai`, as the census does, so a campaign mission's
    // pictures show the hands its numbers were set on.
    let mut ai = match hand {
        "rush" | "farm" | "stand" | "origin" | "origin2" | "volley" | "edge" | "squads" => None,
        _ => app.game.as_ref().and_then(|g| slime_mould::mould::larder_world_ai::Hand::named(hand, g)),
    };
    // Each hit: where, its tick, the body there the tick before, and the
    // ticks it took to refill.
    type Hole = ((f32, f32), u64, f32, Option<u64>);
    let mut holes: Vec<Hole> = Vec::new();
    let mut prev_lk: Vec<u8> = Vec::new();
    // `cut=T,X,Y,R` (2026-11-13, the slime-enemy thread: does a part cut
    // off from every crystal wither?): at game time T, a ring 6 world cells
    // wide (the fine grid, as `centre=` and the squad's places) from R out
    // round (X, Y) goes off the agar for the rest of the round (`Engine::block`, as a wall the game built but
    // with no health), so the cut is held. Each game second after, the
    // walkers inside the ring (the look's walker count, channel 1) are
    // printed against their count at the cut.
    let mut cut_inside: Option<(Vec<usize>, u32)> = None;
    let mut cut_sec = u64::MAX;
    let mut watch_sec = u64::MAX;
    // `crustlook=T` (2026-11-17): the offline crust a cell, and the second
    // it was last stepped.
    let mut crust: Vec<f32> = Vec::new();
    let mut crust_walk: Vec<u8> = Vec::new();
    let mut crust_sec = u64::MAX;
    // With HOLD (`cut=T,X,Y,R,HOLD`), the ring's agar cells go back on the
    // agar HOLD game seconds after the cut, so a piece that has gone stale
    // inside can leave (does a cut-off part panic?).
    let mut ring_back: Option<(f32, Vec<usize>)> = None;
    // The soldiers `cutsquad=` set down, kept there.
    let mut squad_set: Option<Vec<usize>> = None;
    let mut boomed: Vec<usize> = Vec::new();
    let cull_env = std::env::var("LARDER_CULL").unwrap_or_default();
    let cull_auto = cull_env.starts_with("max:");
    let mut culls: Vec<(f32, f32)> = match cull_env.strip_prefix("max:") {
        Some(list) => list.split(',').filter_map(|f| f.parse::<f32>().ok()).map(|f| (0.0, f.clamp(0.0, 0.99))).collect(),
        None => cull_env.split_once(':').and_then(|(t, f)| Some((t.parse().ok()?, f.parse::<f32>().ok()?.clamp(0.0, 0.99)))).into_iter().collect(),
    };
    let (mut cull_from, mut cull_done, mut cull_near): (Option<(usize, f32)>, Option<f32>, Option<f32>) = (None, None, None);
    // `LARDER_MINES=T,X,Y;T,X,Y..` (world units): a mine laid there once T
    // has come, free and with no thrower, to film the mine's look (the
    // laid-mine look, 2026-11-22).
    let mut mines: Vec<(f32, f32, f32)> = std::env::var("LARDER_MINES")
        .unwrap_or_default()
        .split(';')
        .filter_map(|m| {
            let v: Vec<f32> = m.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (v.len() == 3).then(|| (v[0], v[1], v[2]))
        })
        .collect();
    // `LARDER_DEVICES=T,KIND,X,Y[,X2,Y2];..` (world units; KIND blast,
    // mine, cord or gas; the kit sounds, 2026-11-24): squad 0 uses that
    // device there once T has come (`Cmd::Device`, its slot made ready
    // first, so the film need not wait out a cooldown), if a soldier is in
    // reach; a cord runs from (X, Y) to (X2, Y2).
    let mut devices: Vec<(f32, Tool)> = std::env::var("LARDER_DEVICES")
        .unwrap_or_default()
        .split(';')
        .filter_map(|d| {
            let w: Vec<&str> = d.split(',').map(|x| x.trim()).collect();
            let n: Vec<f32> = w.iter().skip(2).filter_map(|x| x.parse().ok()).collect();
            let t: f32 = w.first()?.parse().ok()?;
            let tool = match (*w.get(1)?, n.as_slice()) {
                ("blast", [x, y]) => Tool::Blast((*x, *y)),
                ("mine", [x, y]) => Tool::Mine((*x, *y)),
                ("gas", [x, y]) => Tool::Gas((*x, *y)),
                ("cord", [x, y, x2, y2]) => Tool::Cord((*x, *y), (*x2, *y2)),
                _ => return None,
            };
            Some((t, tool))
        })
        .collect();
    let mut drain_at: Option<f32> = std::env::var("LARDER_DRAIN").ok().and_then(|v| v.parse().ok());
    // `LARDER_CLEAR=T:C:HOLD` (Enemy, 2026-12-04, the smell-return test,
    // `Reports/smell-return-2026-12-04/`): from game second T, crystal C
    // (-1 the most covered then, -2 the next) is cleared by a killing burst
    // each frame for HOLD s, as a squad camped on it would; then its covered
    // cells, the walkers near it and whether the slime holds it are printed
    // each second (`clear t=`), and the film ends 150 s after.
    let clear_env: Vec<String> = std::env::var("LARDER_CLEAR").unwrap_or_default().split(':').map(|x| x.to_string()).collect();
    let mut clear: Option<(f32, i32, f32)> = (clear_env.len() >= 3).then(|| (clear_env[0].parse().unwrap_or(0.0), clear_env[1].parse().unwrap_or(-1), clear_env[2].parse().unwrap_or(30.0)));
    let mut clear_last = -1i64;
    // `LARDER_FORCE=WHAT@T;..` (Look and interface, 2026-11-24, to film
    // the first-sight hints, `hints.rs`): at game second T, `stand` (the
    // last-stand heart, `Game::force_stand`), `wave` (`force_wave`) or
    // `lunge` (the cornered slime, `Game::late`), or `star` (ore falling
    // on the active squad's middle after the planet's warning,
    // `Game::force_ore`: the falling star's colour on film, and its blast
    // on the bars), `fruit` (a fruit on the slime's home crystal,
    // `force_fruit`), `boss-KIND` (a mini-boss of that kind there,
    // `force_boss`) or `core` (a mini-boss core on the squad's middle,
    // `force_core`): the Slimes met page's stills.
    let mut forces: Vec<(String, f32)> = std::env::var("LARDER_FORCE")
        .unwrap_or_default()
        .split(';')
        .filter_map(|f| f.split_once('@').and_then(|(w, t)| Some((w.trim().to_string(), t.trim().parse().ok()?))))
        .collect();
    let mut lit: Vec<usize> = Vec::new();
    let mut lured: Vec<usize> = Vec::new();
    // `trail=`: the lines laid; `cross=`: each slot's side of the line
    // (0 unknown or dead, 1 this side, 2 crossed) and the crossings.
    let mut trailed: Vec<usize> = Vec::new();
    let mut necked = 0usize;
    let mut cross_sec = u64::MAX;
    let mut sides: Vec<u8> = Vec::new();
    let mut crossed = 0usize;
    let mut picked = false;
    let mut bossed: Vec<usize> = Vec::new();
    // Soldiers fallen by a mini-boss (`bossfell` lines; the big-army census,
    // 2026-11-20): one that dies within 10 world units of a live boss's
    // body (its centre plus its radius as a packed disc) or 15 of a live
    // shell's target. A proxy: the play does not record what killed whom.
    let mut boss_fallen = 0u32;
    // `LARDER_EVENTS=1` (2026-12-02, the mini-boss behaviour thread): the
    // play log's raid and mini-boss lines (`Playlog::events`) as the game
    // runs, so a film reads its bosses as the owner's logs do.
    let mut events = std::env::var("LARDER_EVENTS").is_ok_and(|v| v == "1").then(|| (slime_mould::mould::playlog::Playlog::default(), u64::MAX));
    // `turret=X,Y,T`: the buildings still to stand, at their seconds.
    let mut late: Vec<usize> = (0..turrets.len()).filter(|&i| turrets[i].2 > 0.0).collect();
    let inside = |lk: &[u8], cells: &[usize]| -> u32 { cells.iter().map(|&i| lk[4 * i + 1] as u32).sum() };
    for (fi, &t) in at.iter().enumerate() {
        if fi > 0 && scroll != 0 {
            if let Some(m) = app.menu.as_mut() {
                m.wheel(-scroll);
            }
        }
        // `drag=`: frame `fi`'s share of its drag: the pointer on the card,
        // pressed, carried (eased) to its place, let go at seven tenths,
        // then resting there.
        if go && fi == still {
            println!("drag: frame {fi} go");
            app.menu_event(slime_mould::world::start::StartEvent::NextLevel)?;
        }
        if !drag_path.is_empty() && fi < still {
            let per = still.div_ceil(drag_path.len()).max(4);
            let (k, j) = (fi / per, fi % per);
            if let (Some(&(a, b)), Some(m)) = (drag_path.get(k), app.menu.as_mut()) {
                let held = (per as f32 * 0.7) as usize;
                let u = ((j as f32 - 1.0) / (held as f32 - 2.0).max(1.0)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                let p = (a.0 + (b.0 - a.0) * e, a.1 + (b.1 - a.1) * e - 30.0 * (std::f32::consts::PI * e).sin());
                let mut events = Vec::new();
                match j {
                    0 => m.moved(Some(a)),
                    1 => {
                        m.moved(Some(a));
                        m.button(slime_mould::world::Button::Left, true);
                    }
                    j if j < held => m.moved(Some(p)),
                    j if j == held => {
                        m.moved(Some(b));
                        events = m.button(slime_mould::world::Button::Left, false);
                        // A click picks (Shop B); Enter then buys it.
                        if a == b && events.is_empty() {
                            events = m.key(winit::keyboard::KeyCode::Enter, true);
                        }
                    }
                    _ => m.moved(Some(b)),
                }
                println!("drag: frame {fi} pointer {:.0},{:.0} {}", if j == 0 { a.0 } else if j < held { p.0 } else { b.0 }, if j == 0 { a.1 } else if j < held { p.1 } else { b.1 }, if (1..held).contains(&j) { "down" } else { "up" });
                for ev in events {
                    println!("drag: {ev:?}");
                    app.menu_event(ev)?;
                    if let Some(r) = app.range.as_ref().filter(|_| app.armory).or(app.run.as_ref()) {
                        println!("drag: the gun fires {}", r.gun_text());
                    }
                }
            }
        }
        // `real=1` (D6, 11-15): past the first frame, one window frame of
        // `t` less the last frame's time in real seconds, so a hit-stop
        // holds the game still across frames as the window does.
        let real = app.args.real && fi > 0;
        let mut once = real;
        // A mission's verdict stops the steps, as the game's end does.
        while app.game.as_ref().is_some_and(|g| (once || (!real && g.time() < t)) && g.end.is_none()) && app.mission.as_ref().is_none_or(|m| m.verdict.is_none()) {
            once = false;
            let g = app.game.as_mut().unwrap();
            let sec = g.world.ticks() / g.rules.tps as u64;
            if sec != last_sec {
                last_sec = sec;
                match ai.as_mut() {
                    Some(h) => {
                        h.play(g);
                    }
                    None => plan(g, hand),
                }
            }
            if let (Some(Cut { t: ct, x: cx, y: cy, r: cr, width: cw, .. }), None) = (cut, cut_inside.as_ref()) {
                let g = app.game.as_mut().unwrap();
                if g.time() >= ct {
                    let (w, h) = (g.world.e.dish.w, g.world.e.dish.h);
                    let (mut ring, mut core) = (Vec::new(), Vec::new());
                    for i in 0..w * h {
                        let d = ((i % w) as f32 + 0.5 - cx).hypot((i / w) as f32 + 0.5 - cy);
                        if d > cr && d <= cr + cw {
                            ring.push(i);
                        } else if d <= cr {
                            core.push(i);
                        }
                    }
                    if let Some(c) = cut.filter(|c| c.hold.is_finite()) {
                        let agar: Vec<usize> = ring.iter().copied().filter(|&i| g.world.e.dish.agar[i]).collect();
                        ring_back = Some((g.time() + c.hold, agar));
                    }

                    g.world.e.block(&ring);
                    let n0 = inside(&read_back(&device, &queue, &g.world.e.look), &core);
                    println!("  cut t {:.1} s: ring of {} fine cells round ({cx}, {cy}) r {cr}; {n0} walkers inside", g.time(), ring.len());
                    cut_inside = Some((core, n0.max(1)));
                }
            }
            // `cutsquad=X,Y[,T[,N]]`: at T the first N living soldiers (a
            // squad short of N is made up first) are set down in a row there (a staged scene, as the ring is: a
            // squad walking there through C's body dies on the way); from
            // then every one of them not near it is sent back, after the
            // hand's orders, so it stays. The rest stay with the hand.
            if let Some((sx, sy, st, n)) = cut.and_then(|c| c.squad) {
                let g = app.game.as_mut().unwrap();
                if g.time() >= st && squad_set.is_none() {
                    // With N given, a squad short of N is made up first,
                    // bought at the larder with food the scene adds.
                    if n != usize::MAX {
                        while g.alive() < n.min(g.rules.max_squad) {
                            g.bank += g.rules.soldier_cost;
                            if !g.apply(Cmd::BuyNow) {
                                break;
                            }
                        }
                    }
                    let set: Vec<usize> = (0..g.soldiers.len()).filter(|&k| g.soldiers[k].alive).take(n).collect();
                    let sc = g.world.scale();
                    for (j, &k) in set.iter().enumerate() {
                        (g.soldiers[k].x, g.soldiers[k].y) = (sx + (j as f32 - (set.len() as f32 - 1.0) / 2.0) * 1.5 * sc, sy);
                    }
                    squad_set = Some(set);
                }
                if let Some(set) = squad_set.as_ref() {
                    for &k in set {
                        let near = (g.soldiers[k].x - sx).hypot(g.soldiers[k].y - sy) < 2.0 * g.world.scale();
                        if g.soldiers[k].alive && !near && g.soldiers[k].order != Order::Move(sx, sy) {
                            g.apply(Cmd::Order(k, Order::Move(sx, sy)));
                        }
                    }
                }
            }
            if ring_back.as_ref().is_some_and(|(at, _)| app.game.as_ref().is_some_and(|g| g.time() >= *at)) {
                let (_, cells) = ring_back.take().unwrap();
                let g = app.game.as_mut().unwrap();
                g.world.e.unblock(&cells);
                println!("  cut t {:.1} s: the ring opens ({} cells back on the agar)", g.time(), cells.len());
            }
            // `load=T,NAME`: every squad loads NAME once T has come.
            if let Some((lt, cards)) = load_at.take_if(|(lt, _)| app.game.as_ref().is_some_and(|g| g.time() >= *lt)) {
                let g = app.game.as_mut().unwrap();
                let deck = rounds::Deck::new(&rounds::parse(&cards).unwrap_or_default());
                for q in 0..g.squads.len() {
                    g.apply(Cmd::Load(q as u8, Some(deck)));
                }
                println!("  load t {:.2} s: {} squads load {} (asked for {lt} s)", g.time(), g.squads.len(), LOADOUTS.iter().find(|l| l.1 == cards).map_or(cards.as_str(), |l| l.0));
            }
            // `tfam=FAMILY,..`: each standing building of a listed family's
            // style is that family's average design (quick slot 0..).
            if let Some(g) = app.game.as_mut().filter(|_| !tfam.is_empty()) {
                for (s, f) in tfam.iter().enumerate().take(slime_mould::mould::larder_world::QUICK) {
                    let d = slime_mould::mould::turrets::Turret::average(*f);
                    if g.designs.get(s).copied().flatten() != Some(d) {
                        g.apply(Cmd::Design(s as u8, Some(d)));
                        println!("  tfam t {:.2} s: slot {} is a {}", g.time(), s + 1, d.line());
                    }
                    let kind = slime_mould::mould::larder_world::design_kind(f.style());
                    for b in g.buildings.iter_mut().filter(|b| b.kind == kind && b.slot.is_none()) {
                        b.slot = Some(s as u8);
                    }
                }
            }
            // `tgun=KIND`: every turret fires KIND's average gun.
            if let Some(kind) = tgun {
                if let Some(g) = app.game.as_mut().filter(|g| g.turret_gun.map(|t| t.kind) != Some(kind)) {
                    g.apply(Cmd::Arm(slime_mould::mould::larder_world::TURRET_DECK, Some(kind.average())));
                    println!("  tgun t {:.2} s: the turrets fire the {}", g.time(), kind.name());
                }
            }
            // `tload=T,NAME`: every turret loads NAME once T has come.
            if let Some((lt, cards)) = tload_at.take_if(|(lt, _)| app.game.as_ref().is_some_and(|g| g.time() >= *lt)) {
                let g = app.game.as_mut().unwrap();
                let deck = rounds::Deck::new(&rounds::parse(&cards).unwrap_or_default());
                g.apply(Cmd::Load(slime_mould::mould::larder_world::TURRET_DECK, Some(deck)));
                println!("  tload t {:.2} s: the turrets load {} (asked for {lt} s)", g.time(), LOADOUTS.iter().find(|l| l.1 == cards).map_or(cards.as_str(), |l| l.0));
            }
            // `turret=X,Y,T`: standing whole once T has come.
            if let Some(g) = app.game.as_mut() {
                let now = g.time();
                for i in late.iter().copied().filter(|&i| now >= turrets[i].2).collect::<Vec<_>>() {
                    let (kind, at, _) = turrets[i];
                    stand(g, kind, at, renders.contains(&i))?;
                    println!("  {} t {now:.2} s: standing at {},{}", kind.name(), at.0, at.1);
                    late.retain(|&j| j != i);
                }
            }
            // `LARDER_DRAIN=T` (2026-11-21, the slime's ceiling): at game
            // second T the crystal the slime covers most is emptied at
            // once, as a squad that drained it, to film the slime
            // shrinking to what it still holds.
            if let Some(g) = app.game.as_mut() {
                let now = g.time();
                for (what, _) in forces.iter().filter(|f| now >= f.1) {
                    let ok = match what.as_str() {
                        "stand" => g.force_stand(),
                        "wave" => g.force_wave(),
                        "lunge" => {
                            g.late = true;
                            true
                        }
                        "star" => g.active.and_then(|q| g.middle(q)).is_some_and(|m| g.force_ore(m)),
                        "fruit" => g.force_fruit(g.core),
                        "core" => g.active.and_then(|q| g.middle(q)).is_some_and(|m| g.force_core(m)),
                        k => match slime_mould::mould::larder_world::BossKind::ALL.into_iter().find(|b| k.strip_prefix("boss-") == Some(b.name())) {
                            Some(kind) => g.force_boss(kind, g.core),
                            None => false,
                        },
                    };
                    println!("  force {what} t {now:.1} s: {}", if ok { "done" } else { "refused" });
                }
                forces.retain(|f| now < f.1);
            }
            if let Some((ct, idx, hold)) = clear.as_mut() {
                let g = app.game.as_mut().unwrap();
                let now = g.time();
                if now >= *ct {
                    let cs = g.world.crystals();
                    let cov = g.world.crystal_covered_each();
                    if *idx < 0 {
                        let mut o: Vec<usize> = (0..cov.len().min(cs.len())).collect();
                        o.sort_by_key(|&c| std::cmp::Reverse(cov[c]));
                        *idx = o[((-*idx) as usize - 1).min(o.len() - 1)] as i32;
                        println!("clear pick crystal {} cover {} r {:.1} at {:.0},{:.0}", *idx, cov[*idx as usize], g.world.crystal_r(*idx as usize), cs[*idx as usize].0 .0, cs[*idx as usize].0 .1);
                    }
                    let c = *idx as usize;
                    let (at, _) = cs[c];
                    let r = g.world.crystal_r(c) + 3.0 * g.world.scale();
                    // A burst's place and reach are in dish cells. The lost
                    // crystal's quiet (`Ceiling::lost_for`) runs from the
                    // let-go, as in play (12-04 19:06Z).
                    if now < *ct + *hold {
                        g.world.burst(&slime_mould::mould::squad::Burst { at: (at.0 / g.world.scale(), at.1 / g.world.scale()), r: r / g.world.scale(), kill: true, ..Default::default() }, &Default::default());
                    }
                    let sec = now.floor() as i64;
                    if sec != clear_last {
                        clear_last = sec;
                        let near = g.world.walkers_in(at, r + 20.0 * g.world.scale());
                        let held = g.ceiling.holding.get(c).copied().unwrap_or(false);
                        let lost = g.ceiling.lost_for.get(c).copied().unwrap_or(-1.0);
                        // The dead on and round it, fading, and its far smell's
                        // gain (`Rules::dread_life`, `Ceiling::gain`; 12-05).
                        let dread = g.world.crystal_dread_each().get(c).copied().unwrap_or(-1.0);
                        let gain = g.ceiling.gain.get(c).copied().unwrap_or(-1.0);
                        println!("clear t={:.0} since={:.0} cover={} near={} held={} lost={:.0} mould={} dread={:.0} gain={:.2}", now, now - *ct - *hold, cov[c], near, held as u8, lost, g.mould, dread, gain);
                        if now > *ct + *hold + 150.0 { std::process::exit(0); }
                    }
                }
            }
            if let Some(dt) = drain_at {
                let g = app.game.as_mut().unwrap();
                if g.time() >= dt {
                    drain_at = None;
                    let cs = g.world.crystals();
                    let cov = g.world.crystal_covered_each();
                    if let Some(c) = (0..cov.len().min(cs.len())).max_by_key(|&c| cov[c]) {
                        g.world.empty_crystal(c);
                        println!("  drain t {:.1} s: crystal {c} at {:.0},{:.0} emptied (charge {:.0}, {} of {} covered cells)", g.time(), cs[c].0 .0, cs[c].0 .1, cs[c].1, cov[c], cov.iter().sum::<usize>());
                    }
                }
            }
            {
                let g = app.game.as_mut().unwrap();
                let t = g.time();
                for &(_, x, y) in mines.iter().filter(|m| m.0 <= t) {
                    g.kit.mines.push((x, y));
                    g.kit.mine_near.push(0);
                    println!("  mine t {t:.2} s laid at {x},{y}");
                }
                mines.retain(|m| m.0 > t);
                for &(_, tool) in devices.iter().filter(|d| d.0 <= t) {
                    if let Some(q) = g.squads.first_mut() {
                        q.device_at = 0;
                    }
                    let ok = g.apply(Cmd::Device(0, tool));
                    println!("  device t {t:.2} s: {tool:?} {}", if ok { "used" } else { "refused (no soldier in reach, or not open ground)" });
                }
                devices.retain(|d| d.0 > t);
            }
            // `LARDER_CULL=T:SHARE` (2026-11-29, the regrowth graphs): at game
            // second T the slime is culled at random for one second
            // (`Settings::cull`), each walker dying with a chance that
            // leaves 1 - SHARE of them, then left to grow back.
            // `LARDER_CULL=max:S1,S2,..`: each share in turn, once the slime
            // has stood within 3% of its ceiling for 5 s (or 600 s after
            // the last cull ended), so one game draws every regrowth curve.
            if !culls.is_empty() {
                let g = app.game.as_mut().unwrap();
                let t = g.time();
                if cull_from.is_none() {
                    let near = g.mould as f32 >= 0.97 * g.ceiling.now as f32;
                    if !near {
                        cull_near = None;
                    } else if cull_near.is_none() {
                        cull_near = Some(t);
                    }
                    let due = match cull_auto {
                        false => t >= culls[0].0,
                        true => cull_near.is_some_and(|n| t >= n + 5.0) || cull_done.is_some_and(|d| t >= d + 600.0),
                    };
                    if due {
                        cull_from = Some((g.mould, t));
                    }
                }
                if let Some((from, ct)) = cull_from {
                    // Over one game second at a fixed chance a fine step, so
                    // SHARE of the walkers die whatever the readout's lag
                    // (a rate re-aimed each frame at the readout overshot:
                    // 79% for 25% on planet 2).
                    let share = culls[0].1;
                    if t < ct + 1.0 {
                        let ticks = g.rules.tps as f32 * g.world.fine_steps() as f32;
                        g.world.s.cull = 1.0 - (1.0 - share).powf(1.0 / ticks.max(1.0));
                    } else if t < ct + 2.0 {
                        // A second for the readout to catch up.
                        g.world.s.cull = 0.0;
                    } else {
                        g.world.s.cull = 0.0;
                        cull_done = Some(t);
                        println!("  cull t {t:.2} s: from {from} to {} walkers, {:.1}% gone (asked {:.0}%), from t {ct:.2} s; ceiling {}", g.mould, 100.0 * (1.0 - g.mould as f32 / from.max(1) as f32), 100.0 * share, g.ceiling.now);
                        culls.remove(0);
                        cull_from = None;
                        cull_near = None;
                    }
                }
            }
            // `boom=T,X,Y`: the round set off there once T has come.
            for (j, (bt, bx, by, cards)) in booms.iter().enumerate() {
                let (bt, bx, by) = (*bt, *bx, *by);
                let g = app.game.as_mut().unwrap();
                if g.time() >= bt && !boomed.contains(&j) {
                    boomed.push(j);
                    let (k0, f0, s0) = (g.rounds.killed, g.rounds.flung, g.rounds.gassed);
                    g.with_rounds(|rd, g| match cards {
                        Some(c) => rd.cast_cards_at(g, (bx, by), c),
                        None => rd.cast_at(g, (bx, by)),
                    });
                    println!("  boom t {:.2} s at {bx},{by}: {} killed, {} flung, {} gassed", g.time(), g.rounds.killed - k0, g.rounds.flung - f0, g.rounds.gassed - s0);
                }
            }
            // `light=T,X,Y,R`: a plain fire lit there once T has come.
            for (j, &(lt, lx, ly, r)) in app.args.lights.iter().enumerate() {
                let g = app.game.as_mut().unwrap();
                if g.time() >= lt && !lit.contains(&j) {
                    lit.push(j);
                    let b = slime_mould::mould::squad::Burst { at: (lx, ly), r, burn: true, ..Default::default() };
                    g.world.burst(&b, &slime_mould::mould::squad::BurstRules::default());
                    println!("  fire t {:.2} s lit at {lx},{ly} over {r}", g.time());
                }
            }
            // `lure_mark=T,X,Y,SECS`: a lure with no building there once
            // T has come (the lure's field, `Game::time_lure_paths`).
            for (j, &(mt, mx, my, secs)) in app.args.lure_marks.iter().enumerate() {
                let g = app.game.as_mut().unwrap();
                if g.time() >= mt && !lured.contains(&j) {
                    lured.push(j);
                    let until = g.world.ticks() + (secs * g.rules.tps as f32) as u64;
                    g.lure_marks.push(slime_mould::mould::larder_world::LureMark { at: (mx, my), until });
                    println!("  lure mark t {:.2} s at {mx},{my} for {secs} s", g.time());
                }
            }
            // `trail=T,X1,Y1,X2,Y2,CARDS[,lit]`: a bullet's trail laid along
            // the line once T has come (the element family's fence test).
            for (j, (tt, [x1, y1, x2, y2], cards, on_fire)) in app.args.trails.iter().enumerate() {
                let g = app.game.as_mut().unwrap();
                if g.time() >= *tt && !trailed.contains(&j) {
                    trailed.push(j);
                    // The line as given, whole (no brush gap: that is
                    // `rounds::keep_clear`, round the soldiers, in play).
                    let r = &g.rounds.rules;
                    let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
                    let k = rounds::burst_rules(&r.kit, fine);
                    let smell = g.world.food_deposit() * g.rules.smell * g.rules.frame_ticks as f32;
                    let discs = rounds::trail_bursts(rounds::trails(cards), (*x1, *y1), (*x2, *y2), r, g.world.scale(), fine, smell);
                    for mut b in discs.iter().copied() {
                        if *on_fire {
                            b.light = 1.0;
                        }
                        g.world.burst(&b, &k);
                    }
                    println!("  trail t {:.2} s: {} discs of {} from {x1},{y1} to {x2},{y2}{}", g.time(), discs.len(), rounds::name(cards), if *on_fire { ", lit" } else { "" });
                }
            }
            // `fencepick=T`: the crystals and the slime round them, once.
            if let Some(ft) = app.args.fence_pick {
                let g = app.game.as_ref().unwrap();
                if g.time() >= ft && !picked {
                    picked = true;
                    let d = &g.world.e.dish;
                    let s = d.p.scale as f32;
                    let lk = read_back(&device, &queue, &g.world.e.look);
                    for (pi, &(px, py)) in d.piles.iter().enumerate() {
                        let (cx, cy) = (px * s, py * s);
                        let (mut near, mut by) = (f32::MAX, 0u32);
                        for (i, c) in lk.chunks_exact(4).enumerate() {
                            if c[1] > 0 {
                                let r = ((i % d.w) as f32 + 0.5 - cx).hypot((i / d.w) as f32 + 0.5 - cy);
                                near = near.min(r);
                                if r <= 20.0 {
                                    by += c[1] as u32;
                                }
                            }
                        }
                        println!("  fencepick t {ft:.0} s: crystal {pi} at {cx:.0},{cy:.0}: nearest walker {near:.0}, {by} walkers within 20");
                    }
                }
            }
            // `cross=X1,Y1,X2,Y2,D`: walkers beyond the line, and the
            // crossings since the first second, each game second.
            if let Some([x1, y1, x2, y2, depth]) = app.args.cross {
                let g = app.game.as_ref().unwrap();
                let sec = g.time().floor() as u64;
                if sec != cross_sec {
                    cross_sec = sec;
                    let e = &g.world.e;
                    let n = e.n as usize;
                    let wk: Vec<f32> = read_back(&device, &queue, &e.walkers).chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
                    let spec: Vec<u32> = read_back(&device, &queue, &e.spec).chunks_exact(4).take(n).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
                    let en: Vec<f32> = read_back(&device, &queue, &e.energy).chunks_exact(4).take(n).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
                    let (ux, uy) = (x2 - x1, y2 - y1);
                    let len = ux.hypot(uy).max(1e-3);
                    // Beyond: left of the line on the screen (y down).
                    let place = |x: f32, y: f32| -> (f32, f32) { (((x - x1) * ux + (y - y1) * uy) / (len * len), ((x - x1) * uy - (y - y1) * ux) / len) };
                    sides.resize(n, 0);
                    let (mut beyond, mut on_line) = (0usize, 0usize);
                    for j in 0..n {
                        if (spec[j] >> 9) & 3 == 3 || en[j] < 0.0 {
                            sides[j] = 0;
                            continue;
                        }
                        let (t, off) = place(wk[4 * j], wk[4 * j + 1]);
                        let span = (-0.1..=1.1).contains(&t);
                        let far = span && off > 1.0 && off <= depth;
                        if far {
                            beyond += 1;
                        }
                        if span && off.abs() <= 3.0 {
                            on_line += 1;
                        }
                        match sides[j] {
                            0 => sides[j] = if far { 2 } else { 1 },
                            1 if far => {
                                sides[j] = 2;
                                crossed += 1;
                            }
                            _ => {}
                        }
                    }
                    let fire = if e.plants {
                        let (_, _, f, _) = e.plants_of();
                        let w = e.dish.w;
                        let hot = f.iter().enumerate().filter(|&(i, &v)| v > 0.0 && { let (t, off) = place((i % w) as f32 + 0.5, (i / w) as f32 + 0.5); (-0.1..=1.1).contains(&t) && off.abs() <= 6.0 }).count();
                        format!(", {hot} cells burning on the line, {} killed by fire", g.fire_killed)
                    } else {
                        String::new()
                    };
                    println!("  cross t {sec} s: {beyond} walkers beyond, {crossed} crossed, {on_line} within 3 of the line{fire}");
                }
            }
            // `boss=T,X,Y`: a mini-boss forms there once T has come, on
            // the first free lump.
            for (j, &(bt, bx, by)) in bosses.iter().enumerate() {
                let g = app.game.as_mut().unwrap();
                if g.time() >= bt && !bossed.contains(&j) {
                    bossed.push(j);
                    let reach = g.rules.boss.reach;
                    if g.form_boss((bx, by), reach, slime_mould::mould::larder_world::BossCause::Staged) {
                        let b = g.bosses.live.last().unwrap();
                        println!("  boss t {:.2} s: a {} formed round {bx},{by}, grade {:.2}", g.time(), b.kind.name(), b.grade);
                    }
                }
            }
            // The slime viewer's staged spawns (`LARDER_VIEWER_SPAWN`).
            app.viewer_staged();
            let surges = app.game.as_ref().map_or(0, |g| g.surges);
            let raids = app.game.as_ref().map_or(0, |g| g.raids.sent.len());
            let fronts = app.game.as_ref().map_or((0, 0), |g| (g.front.waves.len(), g.front.waves.last().map_or(0, |w| w.most)));
            let boss_sec = app.game.as_ref().map_or(0, |g| g.time().floor() as u64);
            let bosses_ended = app.game.as_ref().map_or(0, |g| g.bosses.ended.len());
            let bosses_born: Vec<u64> = app.game.as_ref().map_or(Vec::new(), |g| g.bosses.live.iter().map(|b| b.born).collect());
            let alive_before: Vec<bool> = app.game.as_ref().map_or(Vec::new(), |g| g.soldiers.iter().map(|s| s.alive).collect());
            app.step(if real { t - at[fi - 1] } else { step });
            // Whole steps here (the window leaves a step running while it
            // draws): the pictures, the holes and the tape read the game as
            // they did before the step split.
            app.settle();
            if let Some(g) = app.game.as_ref() {
                path_log(g);
                // Once a game second, as the window writes its log.
                if let Some((ev, sec)) = events.as_mut().filter(|(_, sec)| g.time().floor() as u64 != *sec) {
                    *sec = g.time().floor() as u64;
                    print!("{}", ev.events(g));
                }
                let by_boss = |x: f32, y: f32| {
                    g.bosses.live.iter().filter(|b| b.members > 0).any(|b| (b.centre.0 - x).hypot(b.centre.1 - y) < (b.members as f32 / std::f32::consts::PI).sqrt() + 10.0)
                        || g.bosses.shells.iter().any(|sh| (sh.target.0 - x).hypot(sh.target.1 - y) < 15.0)
                };
                let fell: Vec<(f32, f32)> = g.soldiers.iter().zip(&alive_before).filter(|(s, &was)| was && !s.alive).map(|(s, _)| (s.x, s.y)).collect();
                let n = fell.iter().filter(|&&(x, y)| by_boss(x, y)).count() as u32;
                if n > 0 {
                    boss_fallen += n;
                    println!("  bossfell t {:.1} s: {n} soldiers fell by a mini-boss ({boss_fallen} in all), {} alive", g.time(), g.alive());
                }
            }
            // `necks=T,...`: the cut count at each T (`mould::necks`), after
            // the step, so a T that is also the run's last frame counts (the
            // first census lost its 300 s count with the check before it).
            while let Some(g) = app.game.as_ref().filter(|g| necked < app.args.necks.len() && g.time() >= app.args.necks[necked]) {
                let t = app.args.necks[necked];
                necked += 1;
                let sc = g.world.scale();
                let bin = (sc as usize).max(1);
                let (fw, fh) = g.world.size();
                let (w, h) = (fw.div_ceil(bin), fh.div_ceil(bin));
                let Some(grid) = g.world.mould_grid(bin) else { continue };
                // Food: the cells within a dish cell and a half of a
                // crystal that still holds charge.
                let crystals = g.world.crystals();
                let food: Vec<bool> = (0..w * h)
                    .map(|i| {
                        let (x, y) = (((i % w) as f32 + 0.5) * bin as f32, ((i / w) as f32 + 0.5) * bin as f32);
                        crystals.iter().enumerate().any(|(c, &((cx, cy), charge))| charge > 0.0 && (x - cx).hypot(y - cy) <= g.world.crystal_r(c) + 1.5 * sc)
                    })
                    .collect();
                // Open ground: a dish cell with agar under half its fine
                // cells or more (pinholes are filled only there).
                let d = &g.world.e.dish;
                let open: Vec<bool> = (0..w * h)
                    .map(|i| {
                        let (x0, y0) = ((i % w) * bin, (i / w) * bin);
                        let cells = (y0..(y0 + bin).min(d.h)).flat_map(|y| (x0..(x0 + bin).min(d.w)).map(move |x| y * d.w + x));
                        let (on, all) = cells.fold((0, 0), |(on, all), j| (on + usize::from(d.agar[j]), all + 1));
                        2 * on >= all
                    })
                    .collect();
                let raw = |r: usize| slime_mould::mould::necks::necks(&grid, w, h, &food, &vec![false; w * h], r, 500);
                let (r2, r4) = (raw(1), raw(2));
                let line = |r: usize| {
                    let (n, cut) = slime_mould::mould::necks::necks_map(&grid, w, h, &food, &open, r, 500);
                    (n, cut, format!("necks {}: {} cuttable ({:.1}%), largest {}, {} parts of 500+", 2 * r, n.cuttable, 100.0 * n.cuttable as f32 / n.total.max(1) as f32, n.largest, n.big_parts))
                };
                let ((n, cut2, two), (_, cut4, four)) = (line(1), line(2));
                let fed = crystals.iter().filter(|c| c.1 > 0.0).count();
                println!("  necks t {t:.0} s: {} walkers, {} without food, {fed} crystals with charge; {two}; {four}", n.total, n.unfed);
                // The first census's count, pinholes left open, to compare.
                println!("  necks t {t:.0} s, pinholes open: necks 2: {} cuttable, largest {}, {} parts of 500+; necks 4: {} cuttable, largest {}, {} parts of 500+", r2.cuttable, r2.largest, r2.big_parts, r4.cuttable, r4.largest, r4.big_parts);
                // The map, 3 pixels a dish cell: red the parts a cut 2
                // cells wide starves, orange those only a cut of 4 does,
                // tan the rest of the slime on food, violet slime already
                // without food, blue the food, near-black the bare ground.
                let px = 3u32;
                let img = image::RgbImage::from_fn(w as u32 * px, h as u32 * px, |x, y| {
                    let i = (y / px) as usize * w + (x / px) as usize;
                    use slime_mould::mould::necks::{BARE, CUT, UNFED};
                    image::Rgb(match (cut2[i], cut4[i], food[i]) {
                        (CUT, ..) => [220, 40, 40],
                        (_, CUT, _) => [245, 150, 30],
                        (UNFED, ..) => [120, 80, 160],
                        (_, _, true) => [60, 140, 230],
                        (BARE, ..) => [22, 24, 28],
                        _ => [150, 135, 100],
                    })
                });
                let path = format!("{dir}/{}-{hand}-{:03}s-necks.png", file_part(&app.name), t as u32);
                img.save(&path).map_err(|e| format!("{path}: {e}"))?;
                println!("{path}");
            }
            // Each surge the game starts (food-driven surges, 11-15).
            if let Some(g) = app.game.as_ref().filter(|g| g.surges != surges) {
                println!("  surge {} starts at t {:.1} s (the slime has eaten {:.0} food)", g.surges, g.time(), g.slime_ate);
            }
            // Each raid the game sends (11-15).
            if let Some(g) = app.game.as_ref().filter(|g| g.raids.sent.len() != raids) {
                let d = g.raids.sent.last().unwrap();
                println!("  raid {} at t {:.1} s: {:?} at {:.0},{:.0}, reach {:.0} cells holding {} walkers, share {:.2}, size {:.0}% of the slime{}", g.raids.sent.len(), g.time(), d.aim, d.to.0, d.to.1, d.reach, d.held, d.share, d.size * 100.0, if d.last_stand { " (last stand)" } else { "" });
            }
            // The biting front (12-09, `front.rs`): each wave as it starts
            // lunging, and its most so far as it grows.
            if let Some(g) = app.game.as_ref().filter(|g| (g.front.waves.len(), g.front.waves.last().map_or(0, |w| w.most)) != fronts) {
                let w = g.front.waves.last().unwrap();
                println!("  front {} at t {:.1} s: {} walkers lunging at {:.0},{:.0} (wave began {:.1} s)", g.front.waves.len(), g.time(), w.most, w.at.0, w.at.1, g.at_secs(w.tick));
            }
            // Each mini-boss that forms by its rules' chances.
            if let Some(g) = app.game.as_ref() {
                for b in g.bosses.live.iter().filter(|b| !bosses_born.contains(&b.born) && b.cause != slime_mould::mould::larder_world::BossCause::Staged) {
                    let r = &g.rules.boss;
                    println!("  boss t {:.1} s: {:?} {} formed on lump {} at {:.0},{:.0} (crowd top {:.2}); grade {:.2}: {} blows a member, touches as {}, pace x{:.2}{}", g.time(), b.cause, b.kind.name(), b.lump, b.at.0, b.at.1, g.bosses.crowd_top, b.grade, r.armour_at(b.grade), 1 + r.bite_at(b.grade), r.haste_at(b.grade), if g.boss_late() { "; late" } else { "" });
                }
            }
            // Each mini-boss once a game second, and each one that ends
            // (`bosses.rs`, 2026-11-16): its members, centre and how far its
            // nearest soldier is (world units, as `centre=`).
            if let Some(g) = app.game.as_ref().filter(|g| g.time().floor() as u64 != boss_sec) {
                // How tight each one is: its members' mean distance from
                // its centre over a packed disc's (a walker a fine cell, 1
                // packed), from the walkers read back (a look's cost only).
                let (ws, dw) = if g.bosses.live.is_empty() && g.raids.marching.is_empty() && g.bosses.shells.is_empty() { (Vec::new(), Vec::new()) } else { (slime_mould::gpu::floats(&read_back(&device, &queue, &g.world.e.walkers)), g.world.e.dense_of()) };
                for b in &g.bosses.live {
                    let near = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x - b.centre.0).hypot(s.y - b.centre.1)).fold(f32::INFINITY, f32::min);
                    let ds: Vec<f32> = (0..dw.len().min(ws.len() / 4)).filter(|&k| (dw[k] >> slime_mould::mould::big::LUMP_SHIFT) & 7 == b.lump as u32 + 1).map(|k| (ws[4 * k] - b.centre.0).hypot(ws[4 * k + 1] - b.centre.1)).collect();
                    let hurt = (0..dw.len().min(ws.len() / 4)).filter(|&k| (dw[k] >> slime_mould::mould::big::LUMP_SHIFT) & 7 == b.lump as u32 + 1 && dw[k] >> slime_mould::mould::big::HURT_SHIFT > 0).count();
                    let packed = 2.0 / 3.0 * (ds.len() as f32 / std::f32::consts::PI).sqrt();
                    let tight = ds.iter().sum::<f32>() / ds.len().max(1) as f32 / packed.max(1.0);
                    println!("  boss t {:.0} s: lump {} {} {:?}, {} members (first {}, {hurt} hurt), at {:.0},{:.0}, spread {tight:.2}, stolen {:.1}; nearest soldier {near:.1}, {} alive", g.time(), b.lump, b.kind.name(), b.phase, b.members, b.first, b.centre.0, b.centre.1, b.stolen, g.alive());
                    // A ring (`big::Lump::ring`, a leech round its pump):
                    // its members' distance from what it sits on, and how
                    // many lie in each eighth round it (from the east, the
                    // way the angle turns).
                    if let (slime_mould::mould::larder_world::BossPhase::Sit(p, _), true) = (b.phase, b.kind == slime_mould::mould::larder_world::BossKind::Leech) {
                        let mut eighths = [0u32; 8];
                        let mut d: Vec<f32> = Vec::new();
                        for k in (0..dw.len().min(ws.len() / 4)).filter(|&k| (dw[k] >> slime_mould::mould::big::LUMP_SHIFT) & 7 == b.lump as u32 + 1) {
                            let (dx, dy) = (ws[4 * k] - p.0, ws[4 * k + 1] - p.1);
                            d.push(dx.hypot(dy));
                            eighths[((dy.atan2(dx) / std::f32::consts::TAU + 1.0) * 8.0) as usize % 8] += 1;
                        }
                        d.sort_by(f32::total_cmp);
                        let q = |f: f32| d.get(((d.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(0.0);
                        let cr = g.buildings.iter().find(|w| w.alive && (w.at.0 - p.0).hypot(w.at.1 - p.1) < 1.0).and_then(|w| w.crystal).map_or(0.0, |c| g.world.crystal_r(c));
                        println!("    ring: crystal radius {cr:.1}, rig {:.1}, ring {:.1}; from the pump {:.1} / {:.1} / {:.1} (10% / median / 90%); by eighths {eighths:?}", 1.3 * cr, g.rules.boss.ring * cr, q(0.1), q(0.5), q(0.9));
                    }
                }
                // A mortar's throw still its own (`Shell`): its members, how
                // far they lie from the target (median), and the soldiers
                // within 15 units of it with their mean health.
                for sh in &g.bosses.shells {
                    let mut d: Vec<f32> = (0..dw.len().min(ws.len() / 4)).filter(|&k| (dw[k] >> slime_mould::mould::big::LUMP_SHIFT) & 7 == sh.lump as u32 + 1).map(|k| (ws[4 * k] - sh.target.0).hypot(ws[4 * k + 1] - sh.target.1)).collect();
                    d.sort_by(f32::total_cmp);
                    let by: Vec<f32> = g.soldiers.iter().filter(|s| s.alive && (s.x - sh.target.0).hypot(s.y - sh.target.1) < 15.0).map(|s| s.hp).collect();
                    println!("  shell t {:.0} s: lump {} at {:.0},{:.0}, {} members, median {:.1} from it; {} soldiers within 15, health {:.0}; {} walkers thrown in {} shells so far", g.time(), sh.lump, sh.target.0, sh.target.1, d.len(), d.get(d.len() / 2).copied().unwrap_or(0.0), by.len(), by.iter().sum::<f32>() / by.len().max(1) as f32, g.bosses.thrown, g.bosses.shelled);
                }
                for (b, e, _) in &g.bosses.ended[bosses_ended..] {
                    println!("  boss t {:.0} s: lump {} {} ended {e:?} ({} members of {}; stole {:.1}, {:.1} given back so far)", g.time(), b.lump, b.kind.name(), b.members, b.first, b.stolen, g.bosses.returned);
                }
                // Each raid walking as one body (`RaidRules::march`,
                // 2026-11-18), as the mini-bosses: its members, centre,
                // spread and how far it has to go (dish cells).
                for m in &g.raids.marching {
                    let ds: Vec<f32> = (0..dw.len().min(ws.len() / 4)).filter(|&k| (dw[k] >> slime_mould::mould::big::LUMP_SHIFT) & 7 == m.lump as u32 + 1).map(|k| (ws[4 * k] - m.centre.0).hypot(ws[4 * k + 1] - m.centre.1)).collect();
                    let packed = 2.0 / 3.0 * (ds.len() as f32 / std::f32::consts::PI).sqrt();
                    let tight = ds.iter().sum::<f32>() / ds.len().max(1) as f32 / packed.max(1.0);
                    let go = (m.centre.0 - m.to.0).hypot(m.centre.1 - m.to.1) / g.world.scale();
                    println!("  march t {:.0} s: lump {}, {} members (first {}), at {:.0},{:.0}, spread {tight:.2}, {go:.0} cells to go", g.time(), m.lump, m.members, m.first, m.centre.0, m.centre.1);
                }
                // The flow inside the slime's bodies (`LARDER_FLOW=1`,
                // 2026-11-28, the Enemy lane's streaming-body experiment,
                // `stream`): each walker's move over the last game second,
                // in 4 x 4 fine-cell blocks at least 90% full; the share of
                // their walkers that moved a cell or more, and how much the
                // moves in a block run one way (|sum| over the sum of
                // lengths, weighted by the moves; 0 milling, 1 one stream).
                if std::env::var_os("LARDER_FLOW").is_some() {
                    let wk = slime_mould::gpu::floats(&read_back(&device, &queue, &g.world.e.walkers));
                    let en = slime_mould::gpu::floats(&read_back(&device, &queue, &g.world.e.energy));
                    let alive: Vec<bool> = (0..g.world.e.n as usize).map(|q| !g.world.e.grows || en[q] >= 0.0).collect();
                    // Each walker's side as the engine keeps it (the slot's
                    // word, bit 15 out, engine.wgsl's `SIDE_OUT`), which the
                    // walker sort carries with the walker, so `same side`
                    // holds with the sort on; the move columns compare a
                    // slot's place a second apart and need `sort=off`.
                    let words: Vec<u32> = read_back(&device, &queue, &g.world.e.news).chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
                    let dense = (g.world.e.dense_at / 4) as usize + slime_mould::gpu::DENSE_HEAD;
                    let inward: Vec<usize> = (0..alive.len()).map(|q| words.get(dense + q).map_or(0, |w| ((w >> 15) & 1) as usize)).collect();
                    FLOW_LAST.with(|last| {
                        let mut last = last.borrow_mut();
                        let (w, h) = (g.world.e.dish.w, g.world.e.dish.h);
                        let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
                        let mut count = vec![0u32; bw * bh];
                        for q in 0..alive.len() {
                            if alive[q] {
                                let (x, y) = ((wk[4 * q].max(0.0) as usize).min(w - 1), (wk[4 * q + 1].max(0.0) as usize).min(h - 1));
                                count[(y / 4) * bw + x / 4] += 1;
                            }
                        }
                        if last.len() == alive.len() {
                            let mut sum = vec![(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0u32); bw * bh];
                            // The same sums for each side (`inward`) apart.
                            let mut sides = vec![(0.0f32, 0.0f32, 0.0f32, 0u32); 2 * bw * bh];
                            let (mut dense, mut moved) = (0u32, 0u32);
                            for q in 0..alive.len() {
                                let Some((x0, y0)) = last[q] else { continue };
                                if !alive[q] {
                                    continue;
                                }
                                let (x, y) = (wk[4 * q], wk[4 * q + 1]);
                                let b = ((y.max(0.0) as usize).min(h - 1) / 4) * bw + (x.max(0.0) as usize).min(w - 1) / 4;
                                if count[b] < 15 {
                                    continue;
                                }
                                dense += 1;
                                let (dx, dy) = (x - x0, y - y0);
                                let l = dx.hypot(dy);
                                if (1.0..30.0).contains(&l) {
                                    moved += 1;
                                    sum[b].0 += dx;
                                    sum[b].1 += dy;
                                    sum[b].2 += l;
                                    sum[b].3 += l * l;
                                    sum[b].4 += 1;
                                    let sd = &mut sides[inward[q] * bw * bh + b];
                                    sd.0 += dx;
                                    sd.1 += dy;
                                    sd.2 += l;
                                    sd.3 += 1;
                                }
                            }
                            // Blocks with 6 movers or more; a random walk's
                            // |sum| is about the root of the summed squares.
                            let (mut num, mut den, mut rand) = (0.0f32, 0.0f32, 0.0f32);
                            for &(sx, sy, sl, sq, n) in &sum {
                                if n >= 6 {
                                    num += sx.hypot(sy);
                                    den += sl;
                                    rand += sq.sqrt();
                                }
                            }
                            // `LARDER_FLOW=PATH`: each block's sums too, rewritten each
                            // second (x y sum_x sum_y length movers walkers).
                            if let Some(path) = std::env::var_os("LARDER_FLOW").filter(|p| p != "1") {
                                let rows: Vec<String> = sum.iter().enumerate().filter(|(_, v)| v.4 > 0).map(|(b, v)| format!("{} {} {:.2} {:.2} {:.2} {} {}", b % bw, b / bw, v.0, v.1, v.2, v.4, count[b])).collect();
                                let _ = std::fs::write(path, rows.join("\n"));
                            }
                            // Lanes (`stream_lanes`): of the walkers in full
                            // blocks, the share of their right and lower
                            // neighbours on the same side (`inward`); 0.5
                            // mixed, 1 in lanes.
                            let mut side = vec![0u8; w * h];
                            for q in 0..alive.len() {
                                if alive[q] {
                                    let (x, y) = ((wk[4 * q].max(0.0) as usize).min(w - 1), (wk[4 * q + 1].max(0.0) as usize).min(h - 1));
                                    side[y * w + x] = 1 + inward[q] as u8;
                                }
                            }
                            let (mut same, mut pairs) = (0u32, 0u32);
                            for y in 1..h - 1 {
                                for x in 1..w - 1 {
                                    let c = side[y * w + x];
                                    if c == 0 || count[(y / 4) * bw + x / 4] < 15 {
                                        continue;
                                    }
                                    for n in [y * w + x + 1, (y + 1) * w + x] {
                                        if side[n] != 0 {
                                            pairs += 1;
                                            same += (side[n] == c) as u32;
                                        }
                                    }
                                }
                            }
                            let (mut sn, mut sdn) = (0.0f32, 0.0f32);
                            for &(sx, sy, sl, n) in &sides {
                                if n >= 3 {
                                    sn += sx.hypot(sy);
                                    sdn += sl;
                                }
                            }
                            println!("  flow t {:.0} s: {dense} walkers in full blocks, {:.1}% moved a cell or more, coherence {:.2} (random {:.2}; each side apart {:.2}), mean move {:.1}, same side {:.3}", g.time(), 100.0 * moved as f32 / dense.max(1) as f32, num / den.max(1e-6), rand / den.max(1e-6), sn / sdn.max(1e-6), den / moved.max(1) as f32, same as f32 / pairs.max(1) as f32);
                        }
                        *last = (0..alive.len()).map(|q| alive[q].then(|| (wk[4 * q], wk[4 * q + 1]))).collect();
                    });
                }
                // The fruit ripening (`fruit.rs`, 2026-11-20): its members,
                // centre, ripeness and nearest soldier (world units), and
                // how the last one ended.
                if let Some(f) = g.fruits.live {
                    let near = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x - f.centre.0).hypot(s.y - f.centre.1)).fold(f32::INFINITY, f32::min);
                    println!("  fruit t {:.0} s: lump {}, {} members (most {}), at {:.0},{:.0}, ripe {:.2}; nearest soldier {near:.1}", g.time(), f.lump, f.members, f.most, f.centre.0, f.centre.1, f.ripe);
                }
                // The wave (`waves.rs`, 2026-11-20): its phase, the walkers
                // at each of its points and within reach of the squad.
                if let (Some(w), Some((at, front))) = (g.waves.live.as_ref(), g.wave_counts()) {
                    let pts: Vec<String> = w.points.iter().zip(&at).map(|(p, n)| format!("{:.0},{:.0}: {n}", p.0, p.1)).collect();
                    println!("  wave t {:.0} s: {:?}{} ({} sent), points [{}], {front} walkers near the squad at {:.0},{:.0}", g.time(), w.phase, if w.hunted { " hunted" } else { "" }, g.waves.sent, pts.join("; "), w.centre.0, w.centre.1);
                }
                // The condensed strikers (`strikers.rs`, 2026-11-20): how
                // many live, what they hold, and the walkers taken in.
                if g.strikers.on {
                    let mid = g.active.and_then(|q| g.middle(q)).unwrap_or((0.0, 0.0));
                    println!("  strikers t {:.0} s: {} condensed holding {}, {} taken in all, slime {} of peak {}, squad at {:.0},{:.0}", g.time(), g.strikers.live, g.strikers.held, g.strikers.took, g.mould, g.peak, mid.0, mid.1);
                }
                // Starfall's ore and the cores (`starfall.rs`, `cores.rs`):
                // each on the ground, what it is worth, what the squad took
                // and the slime ate, and who is on it.
                for d in g.starfall.live.iter().filter(|d| d.down) {
                    let near = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x - d.at.0).hypot(s.y - d.at.1)).fold(f32::INFINITY, f32::min);
                    println!("  drop t {:.0} s: {:?} {:?} at {:.0},{:.0}, worth {:.0}, taken {:.1}, eaten {:.1}, {} soldiers and {} walkers on it; nearest soldier {near:.1}", g.time(), d.kind, d.from, d.at.0, d.at.1, d.worth, d.taken, d.eaten, d.takers, d.eaters);
                }
                // The slime's birth ceiling (`ceiling.rs`, 11-21): the
                // crystal cells it covers, smoothed, and the ceiling.
                if g.rules.ceiling > 0.0 {
                    println!("  ceiling t {:.0} s: slime {}, holds {} crystals, charge {:.0} x {:.2}, ceiling {} (landed {}), upkeep x{:.2}", g.time(), g.mould, g.ceiling.holds, g.ceiling.held, g.ceiling.density, g.ceiling.now, g.ceiling.start, g.ceiling.factor);
                    // Each crystal: its covered cells (smoothed) of its cells, its charge left, held (`*`) or not, guarded by the squad (`g`) or not.
                    let (cells, cs) = (g.world.crystal_cells_each(), g.world.crystals());
                    let each: Vec<String> = g.ceiling.cover.iter().enumerate().filter(|&(j, &v)| v >= 1.0 || g.ceiling.holding.get(j) == Some(&true)).map(|(j, &v)| format!("{j}{}{} {v:.0}/{} {:.0}%", if g.ceiling.holding.get(j) == Some(&true) { "*" } else { "" }, if g.ceiling.guarded.get(j) == Some(&true) { "g" } else { "" }, cells.get(j).copied().unwrap_or(0), 100.0 * cs.get(j).map_or(0.0, |c| c.1 as f64) / g.ceiling.full.get(j).copied().unwrap_or(1.0).max(1.0))).collect();
                    println!("  ceiling crystals t {:.0} s: {}", g.time(), each.join(", "));
                }
                // The crystal heart (`origin.rs`): its members, the most it
                // held, its reach, lunges and calls, and the hearts so far.
                if g.rules.origin.on {
                    match g.origin_hud() {
                        Some((n, most)) => {
                            if most - n.min(most) >= origin_low.1 - origin_low.0.min(origin_low.1) {
                                origin_low = (n, most);
                            }
                            println!("  origin t {:.0} s: {n} members of {most} most, deepest {} of {}, armour {}, size {:.0}, reach {:.1}, {} lunges, {} calls home, gathering {}; {} formed, {} broken", g.time(), origin_low.0, origin_low.1, g.rules.origin.armour, g.rules.origin.size, g.origin.reach, g.stand.lunges, g.origin.calls, g.stand.live.is_some_and(|h| h.gather), g.origin.formed, g.origin.broken)
                        }
                        None => {
                            let clock = g.origin.thick.iter().map(|w| w.1).fold(0.0, f32::max);
                            // The thickest crystal's walkers a fine cell
                            // (`OriginRules::dense`), charged or not.
                            let each: Vec<f32> = g.crystal_walkers().map_or(Vec::new(), |w| w.iter().map(|&(_, n, r)| n as f32 / (std::f32::consts::PI * r * r)).collect());
                            let thick = each.iter().copied().fold(0.0, f32::max);
                            let over = each.iter().filter(|&&d| d >= g.rules.origin.dense).count();
                            println!("  origin t {:.0} s: none ({} formed, {} broken; fullest clock {clock:.0} s, thickest crystal {thick:.2} a cell, {over} of {} at {:.2})", g.time(), g.origin.formed, g.origin.broken, each.len(), g.rules.origin.dense)
                        }
                    }
                }
                // The Grudge's scar tissue (11-24): the walkers on full
                // scar, and the readout's share of the last 10 s of hits
                // that scar shrugged off (`GpuWorld::shrugged`, 11-25).
                if g.world.scarred() > 0 {
                    let (off, killed) = g.world.shrugged(10 * g.rules.tps as u64);
                    println!("  scar t {:.0} s: {} of the slime's {} on full scar; shrugged off {off} of {} hits in 10 s ({:.0}%)", g.time(), g.world.scarred(), g.mould, off + killed, 100.0 * off as f64 / (off + killed).max(1) as f64);
                }
                // The rescue planet (`larder_world::rescue`): each dug-out's
                // place, soldiers left and its found, reached and home times.
                if let Some(r) = g.rescue.as_ref() {
                    let secs = |t: Option<f32>| t.map_or("-".to_string(), |t| format!("{t:.0}"));
                    let sites: Vec<String> = r.sites.iter().map(|s| format!("{:.0},{:.0} {} left, found {} reached {} home {}", s.at.0, s.at.1, s.left, secs(s.found), secs(s.reached), secs(s.home))).collect();
                    println!("  rescue t {:.0} s: {} dug-outs [{}]{}{}", g.time(), r.sites.len(), sites.join("; "), r.failed.map_or(String::new(), |t| format!(", failed at {t:.0}")), r.done.map_or(String::new(), |t| format!(", won at {t:.0}")));
                }
                if g.rules.star.on {
                    println!("  cores t {:.0} s: {} dropped, pot {:.0} of {:.0}, {} re-formed, {} raids beaten; points {:.1} (ore {:.1}, cores {:.1}), the slime ate {:.1}", g.time(), g.starfall.cores, g.cores.pot, g.rules.star.core_pot, g.cores.reformed, g.cores.raids_beaten, g.starfall.points, g.starfall.ore_taken, g.starfall.core_taken, g.starfall.eaten);
                }
                // The endless mode (2026-12-01): its wave line, the slime
                // and its ceiling, the squad.
                if let Some(e) = g.endless.as_ref().filter(|_| g.time() < 2.5) {
                    println!("  endless pods: {:?}", e.pods);
                }
                if let Some(now) = g.endless_now() {
                    println!("  endless t {:.0} s: {now}; slime {} (ceiling {}), {} soldiers, bank {:.0}", g.time(), g.world.mass(), g.ceiling.now, g.army(), g.bank);
                }
                // The last-stand heart (`stand.rs`, 2026-11-20): its members,
                // centre, nearest soldier (world units), lunging or at rest.
                if let Some(h) = g.stand.live {
                    let near = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x - h.centre.0).hypot(s.y - h.centre.1)).fold(f32::INFINITY, f32::min);
                    let alive = g.soldiers.iter().filter(|s| s.alive).count();
                    println!("  heart t {:.0} s: lump {}, {} members (most {}), at {:.0},{:.0}, {}; {} lunges; nearest soldier {near:.1}; {alive} soldiers, slime {}", g.time(), h.lump, h.members, h.most, h.centre.0, h.centre.1, if h.lunging.is_some() { "lunging" } else { "at rest" }, g.stand.lunges, g.mould);
                } else if let Some((t, most)) = g.stand.fell.filter(|f| f.0 + g.rules.tps as u64 > g.world.ticks()) {
                    println!("  heart fell t {:.1} s (it held {most} at the most, {} lunges)", t as f32 / g.rules.tps as f32, g.stand.lunges);
                }
                if let Some((t, how, n)) = g.fruits.last.filter(|l| l.0 + g.rules.tps as u64 > g.world.ticks()) {
                    println!("  fruit ended t {:.1} s: {how:?} with {n} members ({} burst, {} broken, {} walkers sown in all)", t as f32 / g.rules.tps as f32, g.fruits.burst, g.fruits.broken, g.fruits.sown);
                }
            }
            if let Some((core, n0)) = cut_inside.as_ref() {
                let g = app.game.as_ref().unwrap();
                // A step can run several ticks, so a second is counted when
                // it starts, not on a tick that is a multiple of `tps`.
                let sec = g.time().floor() as u64;
                if sec != cut_sec {
                    cut_sec = sec;
                    let n = inside(&read_back(&device, &queue, &g.world.e.look), core);
                    println!("  cut t {sec} s: {n} walkers inside ({:.2} of the cut's)", n as f32 / *n0 as f32);
                }
            }
            // `watch=X,Y,R`: the walkers in the disc and the ring round it,
            // each game second (as the cut's).
            if let Some((wx, wy, wr)) = app.args.watch {
                let g = app.game.as_ref().unwrap();
                let sec = g.time().floor() as u64;
                if sec != watch_sec {
                    watch_sec = sec;
                    let w = g.world.e.dish.w;
                    let lk = read_back(&device, &queue, &g.world.e.look);
                    let (mut disc, mut ring) = (0u32, 0u32);
                    for (i, c) in lk.chunks_exact(4).enumerate() {
                        let d = ((i % w) as f32 + 0.5 - wx).hypot((i / w) as f32 + 0.5 - wy);
                        if d <= wr {
                            disc += c[1] as u32;
                        } else if d <= 2.0 * wr {
                            ring += c[1] as u32;
                        }
                    }
                    // With contagion on (a germ cast), the sick walkers
                    // (living, past the immune count) within 2R too, for
                    // the readers' films (2026-11-17). Appended, so the
                    // Mind films' parser still matches.
                    let e = &g.world.e;
                    let sick = (g.world.s.sick > 0).then(|| {
                        let n = e.n as usize;
                        let ill: Vec<u32> = read_back(&device, &queue, &e.sick).chunks_exact(4).take(n).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
                        let spec: Vec<u32> = read_back(&device, &queue, &e.spec).chunks_exact(4).take(n).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
                        let wk: Vec<f32> = read_back(&device, &queue, &e.walkers).chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
                        // A freed slot (growth) has energy below 0.
                        let en: Vec<f32> = read_back(&device, &queue, &e.energy).chunks_exact(4).take(n).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
                        (0..n).filter(|&j| ill[j] > g.world.s.immune && (spec[j] >> 9) & 3 != 3 && en[j] >= 0.0 && (wk[4 * j] - wx).hypot(wk[4 * j + 1] - wy) <= 2.0 * wr).count()
                    });
                    let sick = sick.map_or(String::new(), |c| format!(", {c} sick within {}", 2.0 * wr));
                    // On a world with plants, the cells burning within 2R
                    // and the fire's kills so far, for the element
                    // family's films (2026-11-17). Appended, as the sick.
                    let fire = if e.plants {
                        let (_, _, f, _) = e.plants_of();
                        let hot = f.iter().enumerate().filter(|&(i, &v)| v > 0.0 && ((i % w) as f32 + 0.5 - wx).hypot((i / w) as f32 + 0.5 - wy) <= 2.0 * wr).count();
                        format!(", {hot} cells burning within {}, {} killed by fire", 2.0 * wr, g.fire_killed)
                    } else {
                        String::new()
                    };
                    println!("  watch t {sec} s: {disc} walkers within {wr} of {wx},{wy}, {ring} from {wr} to {}{sick}{fire}", 2.0 * wr);
                }
            }
            // `crustlook=T`: crust from the look once a game second (no
            // engine rule; see `Args::crust_look`).
            if let Some(tmin) = app.args.crust_look {
                let g = app.game.as_ref().unwrap();
                let sec = g.time().floor() as u64;
                if sec != crust_sec {
                    crust_sec = sec;
                    let lk = read_back(&device, &queue, &g.world.e.look);
                    crust.resize(lk.len() / 4, 0.0);
                    crust_walk = lk.chunks_exact(4).map(|c| c[1]).collect();
                    for (v, c) in crust.iter_mut().zip(lk.chunks_exact(4)) {
                        *v = if c[1] > 0 && c[0] >= tmin.max(1) { (*v + 1.0 / 60.0).min(1.0) } else { *v * 0.9942 };
                    }
                }
            }
            // `holes=1`: how long a hit's hole stays open (owner, 04:38Z:
            // "maybe part of the issue is the slime/walkers move to fast").
            // The drawn body (the view's `body`: trail x living walkers in
            // the 5 x 5 round each cell) is averaged over each hit's strike
            // disc, and a hole counts as refilled when that is back to 80% of
            // the tick before the hit. A frame's readback a tick: slow.
            if time_holes {
                let g = app.game.as_ref().unwrap();
                let (w, h) = (g.world.e.dish.w, g.world.e.dish.h);
                let lk = read_back(&device, &queue, &g.world.e.look);
                let body = |lk: &[u8], x: i32, y: i32| -> f32 {
                    let cl = |x: i32, y: i32| (y.clamp(0, h as i32 - 1) as usize) * w + x.clamp(0, w as i32 - 1) as usize;
                    let mut n = 0u32;
                    for dy in -2..=2 { for dx in -2..=2 { n += lk[4 * cl(x + dx, y + dy) + 1] as u32; } }
                    lk[4 * cl(x, y)] as f32 / 255.0 * (1.0 - (-(n as f32) / 6.0).exp())
                };
                let disc = |lk: &[u8], cx: f32, cy: f32, r: f32| -> f32 {
                    let (mut sum, mut k) = (0.0, 0);
                    let ri = r.ceil() as i32;
                    for dy in -ri..=ri { for dx in -ri..=ri { if ((dx * dx + dy * dy) as f32) <= r * r { sum += body(lk, cx as i32 + dx, cy as i32 + dy); k += 1; } } }
                    sum / k as f32
                };
                let tick = g.world.ticks();
                let r = g.rules.strike * g.world.scale();
                for t in app.tracers.iter().filter(|t| t.age == 0.0 && t.hit) {
                    let before = if prev_lk.is_empty() { f32::NAN } else { disc(&prev_lk, t.to.0, t.to.1, r) };
                    holes.push((t.to, tick, before, None::<u64>));
                }
                for hl in holes.iter_mut() {
                    if hl.2.is_nan() { continue; }
                    let v = disc(&lk, hl.0 .0, hl.0 .1, r);
                    if hl.3.is_none() && tick > hl.1 && v >= 0.8 * hl.2.max(0.05) { hl.3 = Some(tick - hl.1); }
                }
                prev_lk = lk;
            }
            if app.tape.is_some() {
                let g = app.game.as_ref().unwrap();
                let alive: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
                let n = alive.len().max(1) as f32;
                let centre = if alive.is_empty() { g.larder } else { (alive.iter().map(|p| p.0).sum::<f32>() / n, alive.iter().map(|p| p.1).sum::<f32>() / n) };
                app.hear(step, Ear { centre, half: (span.0 / 2.0, span.1 / 2.0) });
                // The mould's voice's inputs every 5 game seconds, beside
                // the recording.
                let g = app.game.as_ref().unwrap();
                let sec = (g.time() + 1e-3) as u64;
                if sec.is_multiple_of(5) && sec != voice_at {
                    voice_at = sec;
                    let s = app.listener.as_ref().unwrap().stats;
                    println!("  voice t {sec:>3} s: mould {}, growth {:+.4}/s, hunger {:.2}, eating {:.5}/s, kills {:.0}/s, inhales {}", g.mould, s.growth, s.hunger, s.eating, s.kills_per_sec, s.inhales);
                    if let Some((bank, _)) = app.tape.as_ref() {
                        let (t, w) = bank.music_state();
                        println!("  music t {sec:>3} s: heat {:.2}, held {t:.2}, layers {:.2} {:.2} {:.2} {:.2}", s.heat, w[0], w[1], w[2], w[3]);
                    }
                }
            }
        }
        if time_holes {
            let done: Vec<u64> = holes.iter().filter_map(|h| h.3).collect();
            let open = holes.iter().filter(|h| h.3.is_none()).count();
            let mut d = done.clone(); d.sort();
            let tps = app.game.as_ref().unwrap().rules.tps as f32;
            if !d.is_empty() { println!("  holes: shots that hit {} refilled {} (still open {open}); ticks to 80%: median {} ({:.2} s), q25 {}, q75 {}, max {}", holes.len(), d.len(), d[d.len() / 2], d[d.len() / 2] as f32 / tps, d[d.len() / 4], d[3 * d.len() / 4], d[d.len() - 1]); }
        }
        let g = app.game.as_ref().unwrap();
        let rd = &g.rounds;
        // Squads with their own cards (`load=`) and loaded turrets (`tload=`) count here too. A new count
        // goes last, so the reports' parsers (`raw/make_clips.py`) still match;
        // seeker turns stay printed as 0 since steering was deleted (11-17).
        if !rd.round.is_empty() || g.squads.iter().any(|s| s.deck.is_some()) || g.turret_deck.is_some() {
            println!("  rounds t {:>4.0} s: {} casts (blast, gas, germ, bomb {:?}), {} walkers killed, {} flung, {} not on this world, {} lodged, {} trail bursts, {} carried casts let out, {} walkers gassed, {} shoves, {} killed by turrets, {} casts beside another, {} batches of {} bursts, 0 seeker turns, {} soldier hits in {} cells, {} ran out of range and {} hit a wall with no slime struck, {} pulls too near to pull, {} Mind casts, {} reader casts, {} flares, {} torches, {} walkers killed by fire", g.time(), rd.cast.iter().sum::<u32>(), &rd.cast[..4], rd.killed, rd.flung, rd.unsupported, rd.waiting(), rd.trailed, g.releases, rd.gassed, rd.pushes, g.turret_killed, g.multicast, rd.batches, rd.batched, g.hits, g.hit_cells, g.missed_range, g.missed_wall, rd.short, rd.cast[4], rd.cast[5], rd.cast[6], rd.cast[7], g.fire_killed);
            // Field notes' combos seen so far (`larder_world::combos`).
            let seen: Vec<String> = g.combos.counts().filter(|c| c.1 > 0).map(|(c, n)| { let a = g.combos.at[c as usize]; format!("{} {n} @{:.0},{:.0}", c.key(), a.0, a.1) }).collect();
            if !seen.is_empty() {
                println!("  combos t {:>4.0} s: {}", g.time(), seen.join(", "));
            }
        }
        if g.shells_fired > 0 {
            let next = g.shells.last().map_or(String::new(), |s| format!(", the newest coming down at {:.0},{:.0}", s.to.0, s.to.1));
            println!("  mortar t {:>4.0} s: {} shells fired, {} landed, {} in the air, {} walkers killed by their strikes{next}", g.time(), g.shells_fired, g.shells_landed, g.shells.len(), g.mortar_killed);
        }
        for (k, b) in g.buildings.iter().enumerate().filter(|(_, b)| b.alive && b.kind == Kind::Sprayer) {
            let last = g.sprays.iter().rev().find(|s| s.sprayer == k).map_or(String::new(), |s| format!(", the last at {:.0},{:.0} to {:.0},{:.0}", s.spots[0].0, s.spots[0].1, s.spots[s.spots.len() - 1].0, s.spots[s.spots.len() - 1].1));
            println!("  sprayer t {:>4.0} s: {} sweeps by all sprayers, {} spots laid; this one aims {:?}, {} dense{last}", g.time(), g.sprays_fired, rd.sprayed, b.aim.map(|a| (a.0.round(), a.1.round())), b.dense);
        }
        if g.buildings.iter().any(|b| b.alive && b.kind == Kind::Hunter) {
            let marks: Vec<String> = slime_mould::mould::larder_world::HunterMark::ALL.iter().zip(g.hunter_marks).filter(|(_, n)| *n > 0).map(|(m, n)| format!("{n} at {}", m.name())).collect();
            println!("  hunter t {:>4.0} s: shells {}, {} walkers killed by their strikes", g.time(), if marks.is_empty() { "none yet".to_string() } else { marks.join(", ") }, g.hunter_killed);
            let (sc, bd) = (g.world.scale(), g.rules.build);
            for b in g.buildings.iter().filter(|b| b.alive && b.kind == Kind::Hunter) {
                let mark = g.hunter_mark(b.at, bd.hunter_range * sc, bd.hunter_min * sc, b.aim.filter(|_| b.dense >= g.rules.aim_min));
                println!("    the hunter at {:.0},{:.0} would mark {}", b.at.0, b.at.1, mark.map_or("nothing".to_string(), |(p, m)| format!("the {} at {:.0},{:.0}", m.name(), p.0, p.1)));
            }
        }
        // The view on the fight: the squad's middle, or the larder; or,
        // with `centre=X,Y`, one place for every frame, so a run of frames
        // plays as a clip from a still camera (the crater looks in motion,
        // 2026-11-12: a camera on the squad pans as it walks and jumps to
        // the larder when it dies).
        let alive: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        let squad = (!alive.is_empty()).then(|| (alive.iter().map(|p| p.0).sum::<f32>() / alive.len() as f32, alive.iter().map(|p| p.1).sum::<f32>() / alive.len() as f32));
        // The squad mode follows the controlled squad, as the window does.
        let squad = g.active.and_then(|q| g.middle(q)).filter(|_| g.rules.squads).or(squad);
        // A picture between two steps (a frame sequence at more frames
        // than steps; gun look, 2026-11-15): the game is at the step past
        // `t`, so the picture shows it as the window would `t` into it.
        // Bullets glide that far along their legs (`App::between`), and
        // flashes, kicks and hit lights are that much older; the notes go
        // back once it is taken.
        let step_s = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        let into = (1.0 - (g.time() - t) / step_s).clamp(0.0, 1.0);
        let notes = (app.looks.clone(), app.tracers.clone());
        if !app.args.real {
            app.sub = Some(into);
            app.age_notes(into * step_s);
        }
        let g = app.game.as_ref().unwrap();
        // The oldest, live or still fading, so a film stays on a broken
        // one while its look drains rather than jumping to a newer one.
        let boss = g.bosses.live.iter().chain(g.bosses.fading.iter().map(|f| &f.0)).min_by_key(|b| b.born).filter(|_| app.args.follow_boss).map(|b| b.centre);
        let centre = boss.or(fixed.filter(|f| f.0 != f32::INFINITY).map(|f| (f.0, f.1))).or(squad).unwrap_or(g.larder);
        if let Some(step) = app.args.card.get(fi).cloned() {
            card_step(&mut app, &step)?;
        }
        // Every squad commanded with it (its link, a drag's pick) is
        // ringed, as in the window (`squad_frame`); after the card's step,
        // which may pick them.
        let g = app.game.as_ref().unwrap();
        if let Some(q) = g.active.filter(|_| g.rules.squads) {
            app.controls.ring_link = super::squadmode::ring_link(g, q);
        }
        app.controls.selected = match g.active.filter(|_| g.rules.squads) {
            Some(q) => g.linked(q).into_iter().flat_map(|r| g.members(r)).collect(),
            None if select => (0..g.soldiers.len()).collect(),
            None => Vec::new(),
        };
        if app.sq.as_ref().is_some_and(|q| q.free) {
            app.controls.selected.clear();
        }
        app.hud.moved(hover);
        app.controls.cursor = hover;
        // The slime viewer's pointer too (its rows' hover box, 11-21).
        if hover.is_some() {
            app.viewer_moved(hover);
        }
        // `hand=buildq` with `hover=`: the turret is being placed under the
        // cursor (Q, then T), so the picture shows the placing ghost and its
        // reach ring (2026-11-14, the build-flow thread).
        if hand == "buildq" && hover.is_some() && app.hud.targeting().is_none() {
            app.build_page = true;
            app.prepare();
            let _ = app.hud.key(KeyCode::KeyT, true, false, &mut app.camera);
            app.controls.cursor = hover;
        }
        // `hand=throw` with `hover=`: a blast being aimed under the cursor
        // (the Tools page, then B), so the picture shows the throw's
        // ghost: reach, arc, area (2026-11-16, the throw-aim thread).
        // `hover=X,Y,X2,Y2` sweeps the cursor from the one to the other over
        // the frames, so a clip shows the aim leaving the reach.
        // `hand=throwgas` aims the sleep gas instead (S), for its colour.
        if hand.starts_with("throw") && hover.is_some() && app.hud.targeting().is_none() {
            app.tools_page = true;
            app.prepare();
            let key = if hand == "throwgas" { KeyCode::KeyS } else { KeyCode::KeyB };
            let _ = app.hud.key(key, true, false, &mut app.camera);
        }
        if let (Some(a), Some(b)) = (hover, hover_to) {
            let f = if at.len() > 1 { fi as f32 / (at.len() - 1) as f32 } else { 0.0 };
            let p = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            app.hud.moved(Some(p));
            app.controls.cursor = Some(p);
        }
        // The HUD sets the camera's insets as it draws, and `fit` reads
        // them: without this the run's first "all" picture was zoomed in
        // past the world's edges (fit with no insets).
        app.prepare();
        // The shop card's dish plays the film's time since the last
        // picture, at 30 steps a second (living card art, 2026-12-01).
        if let Some(d) = app.card_dish.as_mut() {
            while dish_t + 1e-4 < t {
                d.tick(1.0 / 30.0);
                dish_t += 1.0 / 30.0;
            }
        }
        dish_t = t;
        // A field note's card ages by the film's game time (discovery 2).
        if let (Some(n), Some(g)) = (app.note_toast.as_mut(), app.game.as_ref()) {
            n.age = (g.time() - n.born).max(0.0);
        }
        for tag in ["all", "near"] {
            if tag == "all" && app.menu.is_some() {
                // A menu's picture as the window frames its dish (`menu_camera`).
                app.menu_camera();
            } else {
                let zoom = if tag == "all" { app.camera.fit() } else { fixed.map_or(6.0, |f| f.2) };
                app.camera.zoom_to(zoom, app.camera.to_screen(app.camera.centre()));
                app.camera.centre_on(if tag == "all" { (app.camera.world.0 / 2.0, app.camera.world.1 / 2.0) } else { centre });
            }
            if tag == "near" {
                let (sx, sy) = app.shake();
                (app.camera.x, app.camera.y) = (app.camera.x + sx, app.camera.y + sy);
            }
            app.prepare();
            let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("shot") });
            // A field note found since the last picture: its cut, as the
            // window takes it (discovery 2), and its card shows it.
            // (Sent on its own: the view's camera is one uniform buffer.)
            if let Some((c, spot)) = app.note_snap.take() {
                let keep = super::field_notes::keep_buffer(&device);
                let mut cut = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("field note cut") });
                super::field_notes::cut(&mut cut, view, &app.camera, spot, cp, c, &keep);
                queue.submit([cut.finish()]);
                if let Some(t) = app.note_toast.as_mut() {
                    t.shot = true;
                }
            }
            view.record(&mut enc, &app.camera, None);
            if let Some(d) = app.card_dish.as_mut() {
                d.record(&mut enc, cp);
            }
            cp.record(&mut enc, &view.out, view.stride);
            queue.submit([enc.finish()]);
            // Whole seconds keep their old names; a time between (a frame
            // sequence) is named in milliseconds.
            let path = if t.fract() == 0.0 { format!("{dir}/{}-{hand}-{:03}s-{tag}.png", file_part(&app.name), t as u32) } else { format!("{dir}/{}-{hand}-{:05}ms-{tag}.png", file_part(&app.name), (t * 1000.0) as u32) };
            view.picture().save(&path).map_err(|e| format!("{path}: {e}"))?;
            println!("{path}");
        }
        if app.args.crust_look.is_some() && !crust.is_empty() {
            // The crust a cell, as the world map (a pixel a cell): black to
            // white by crust; a cell with a walker on it now tinted orange,
            // so the share of crust under the body shows.
            let w = app.game.as_ref().unwrap().world.e.dish.w;
            let h = crust.len() / w;
            let img = image::RgbImage::from_fn(w as u32, h as u32, |x, y| {
                let i = y as usize * w + x as usize;
                let v = (crust[i].clamp(0.0, 1.0) * 255.0) as u8;
                if crust_walk[i] > 0 { image::Rgb([v.max(90), v / 2 + 40, 0]) } else { image::Rgb([v, v, v]) }
            });
            let path = format!("{dir}/{}-{hand}-{:05}ms-crust.png", file_part(&app.name), (t * 1000.0) as u32);
            img.save(&path).map_err(|e| format!("{path}: {e}"))?;
            let held = |lo: f32| crust.iter().filter(|&&v| v > lo).count();
            let under = crust.iter().zip(&crust_walk).filter(|(v, n)| **v > 0.3 && **n > 0).count();
            let (c05, c30, c95) = (held(0.05), held(0.3), held(0.95));
            // The engine's own crust (`crust=1`), beside the offline one.
            let ec = app.game.as_ref().unwrap().world.e.crust_of();
            if !ec.is_empty() {
                let eh = |lo: f32| ec.iter().filter(|&&v| v > lo).count();
                // Where the walkers stand now: on old ground (crust over
                // 0.3) or new (under 0.05), the E1b films' measure.
                let on = |f: &dyn Fn(f32) -> bool| ec.iter().zip(&crust_walk).filter(|(v, n)| f(**v) && **n > 0).count();
                println!("  engine crust t {t:.0} s: {} cells over 0.05, {} over 0.3, {} over 0.95; walkers' cells on crust over 0.3 {}, under 0.05 {}", eh(0.05), eh(0.3), eh(0.95), on(&|v| v > 0.3), on(&|v| v < 0.05));
                // The scar under walkers and the set walkers (E2a's films).
                let gw = &app.game.as_ref().unwrap().world;
                if gw.s.scar_keep > 0.0 && gw.s.alarm_keep > 0.0 {
                    let sc = gw.e.scar_of();
                    let mut under: Vec<f32> = sc.iter().zip(&crust_walk).filter(|(_, n)| **n > 0).map(|(v, _)| *v).collect();
                    under.sort_by(f32::total_cmp);
                    let q = |f: f32| under.get(((under.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(0.0);
                    let set = gw.e.set_of().iter().filter(|&&w| w > 0).count();
                    let bw = app.game.as_ref().unwrap().bulwark.iter().filter(|&&b| b).count();
                    println!("  scar t {t:.0} s: under walkers p50 {:.3}, p90 {:.3}, p99 {:.3}, max {:.3}; {set} walkers set, bulwark {bw} cells", q(0.5), q(0.9), q(0.99), q(1.0));
                }
                // Fire and char (C2's films): cells burning, and char over
                // 0.3 (barren at `char_barren=0.3`).
                let e = &app.game.as_ref().unwrap().world.e;
                if e.plants {
                    let (_, _, fire, ch) = e.plants_of();
                    println!("  fire t {t:.0} s: {} cells burning, {} char over 0.3", fire.iter().filter(|&&v| v > 0.0).count(), ch.iter().filter(|&&v| v >= 0.3).count());
                }
            }
            println!("  crust t {t:.0} s: {c05} cells over 0.05, {c30} over 0.3 ({under} of those under walkers now, {:.0}%), {c95} over 0.95; walkers on {} cells", 100.0 * under as f32 / c30.max(1) as f32, crust_walk.iter().filter(|&&n| n > 0).count());
        }
        if !app.args.real {
            (app.looks, app.tracers) = notes;
        }
        app.sub = None;
        let g = app.game.as_ref().unwrap();
        let left: f32 = g.world.crystals().iter().map(|c| c.1).sum::<f32>() / app.charge0.iter().sum::<f32>().max(1.0);
        // The CPU work the window adds: the ground field (once a game
        // second) and the model and HUD layout (every frame).
        let cells = g.world.e.dish.w * g.world.e.dish.h;
        let t0 = Instant::now();
        let _ = ground_codes(g, &app.depth, Some(&vec![256.0; cells]), Some(&vec![100.0; cells]));
        let ground_ms = t0.elapsed().as_secs_f64() * 1e3;
        let t0 = Instant::now();
        for _ in 0..20 {
            let m = app.model(None, None);
            app.canvas.as_mut().unwrap().clear();
            app.hud.draw(&m, &app.controls, &app.camera, true, app.canvas.as_mut().unwrap(), &mut Marks::default());
        }
        println!("  CPU: ground field {ground_ms:.2} ms (once a game second), model and HUD {:.3} ms a frame", t0.elapsed().as_secs_f64() * 1e3 / 20.0);
        let g = app.game.as_ref().unwrap();
        if g.world.garden.is_some() {
            println!("  t {:.0} s: own mould {} (green), enemy {}", g.time(), g.world.counts_by_side().0, g.mould);
        }
        println!("  t {:.0} s: mould {}, soldiers {}, bank {:.0}, harvested {:.0}, rendered {:.0}, shots {}, killed {}, took {:.0}%, crystals left {:.3}{}{}", g.time(), g.mould, g.alive(), g.bank, g.harvested, g.rendered, g.shots, g.killed, g.take_share() * 100.0, left, g.end.map_or(String::new(), |e| format!(", ended: {}", e.band())), squad.map_or(String::new(), |(x, y)| format!("; squad at {x:.1},{y:.1}")));
        // What the slime has eaten, and the surges it built (11-15,
        // food-driven surges).
        println!("  surge: the slime ate {:.0} food ({:.1}/s); meter {:.1} of {:.0}, {} surges", g.slime_ate, g.slime_ate / g.time().max(1e-3), g.surge_meter, g.rules.surge_food, g.surges);
        // The dead the slime eats (`Rules::bodies`, `fallen.rs`).
        if g.rules.bodies.on {
            let (ate, gone) = g.bodies_eaten();
            let fell = g.soldiers.iter().filter(|s| !s.alive).count();
            println!("  bodies: {fell} fallen, {ate:.0} food eaten off them, {gone} eaten to nothing");
        }
        // Breakaways on their way (`roam`; specks of ordinary slime since
        // 11-16). The line counted condensed or thickened walkers too until
        // both were deleted (11-17); they print as 0 so the films'
        // parsers still match.
        if g.world.e.specks {
            let e = &g.world.e;
            let words = e.dense_of();
            let energy = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.energy));
            let roaming = words.iter().zip(&energy).filter(|&(&w, &v)| v >= 0.0 && w & slime_mould::mould::big::ROAM != 0).count();
            println!("  dense: 0 condensed or thick walkers, mass {} (readout {}); {roaming} breaking away", g.mould, g.world.mass());
        }
        // **Loose walkers** (2026-11-18, the Enemy lane, for the march and
        // the tether): the walkers in squares of a dish cell holding one or
        // two, the ones seen one by one rather than as slime; and the Lab's
        // count (Reports/lab-body-2026-11-18), walkers with at most one
        // other in their 8 neighbouring fine cells.
        if let (Some(grid), Some(fine)) = (g.world.mould_grid((g.world.scale() as usize).max(1)), g.world.mould_grid(1)) {
            let loose: u32 = grid.iter().filter(|&&n| (1..=2).contains(&n)).sum();
            let all: u32 = grid.iter().sum();
            let (w, h) = g.world.size();
            let at = |x: i64, y: i64| if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 { 0 } else { fine[y as usize * w + x as usize] };
            let lone: u32 = (0..w * h).filter(|&i| fine[i] > 0).filter(|&i| (-1..=1i64).flat_map(|dy| (-1..=1i64).map(move |dx| (dx, dy))).filter(|&o| o != (0, 0)).map(|(dx, dy)| at((i % w) as i64 + dx, (i / w) as i64 + dy)).sum::<u32>() <= 1).map(|i| fine[i]).sum();
            println!("  loose: {loose} walkers alone or in twos in a dish cell, {:.1}% of {all}; {lone} with at most one other round them", 100.0 * loose as f32 / all.max(1) as f32);
        }
        // What holds the live soldiers (2026-11-13, for the wading and
        // arming clips): walkers touching them, and their health.
        let live: Vec<_> = g.soldiers.iter().filter(|s| s.alive).collect();
        if !live.is_empty() {
            let n = live.len() as f32;
            println!("  squad: touching {:.1} mean, {} most; health {:.0} mean", live.iter().map(|s| s.touching as f32).sum::<f32>() / n, live.iter().map(|s| s.touching).max().unwrap_or(0), live.iter().map(|s| s.hp).sum::<f32>() / n);
        }
        for b in &g.buildings {
            println!("    {} at ({:.0}, {:.0}): hp {:.0} / {:.0}, built {:.1}, {}{}", b.kind.name(), b.at.0, b.at.1, b.hp, b.max_hp, b.built, if b.alive { "standing" } else { "worn down" }, if b.working { ", working" } else { "" });
        }
        if !g.buildings.is_empty() {
            println!("    pumped {:.0} food", g.pumped);
        }
    }
    if let (Some(path), Some((bank, tape))) = (wav, app.tape.as_ref()) {
        slime_mould::wav::write(Path::new(path), tape, 2, bank.sample_rate()).map_err(|e| format!("{path}: {e}"))?;
        let peak = tape.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let rms = (tape.iter().map(|v| v * v).sum::<f32>() / tape.len().max(1) as f32).sqrt();
        println!("{path}: {:.1} s, peak {:.3}, rms {:.4} ({:.1} dBFS)", tape.len() as f32 / 2.0 / bank.sample_rate() as f32, peak, rms, 20.0 * rms.max(1e-9).log10());
        let s = app.listener.as_ref().map(|l| l.stats).unwrap_or_default();
        println!(
            "  heard: shots {} (voiced {}), impacts {} (light {} mid {} heavy {}), kills {}, beats {}, hurts {}, fallen {}, banked {}, bought {}, walls {}, dry {}, cores {}, endings {}",
            s.shots, s.voiced, s.impacts, s.light, s.mid, s.heavy, s.kills, s.beats, s.hurts, s.fallen, s.banked, s.bought, s.walls, s.dry, s.cores, s.endings
        );
        println!(
            "  heard (C7): zips {}, sirens {}, blasts {}, pieces torn {} rejoined {} withered out {}, tells {} (charges {}); at the end {} pieces losing {:.0} walkers/s",
            s.zips, s.sirens, s.blasts, s.torn, s.rejoined, s.withered, s.tells, s.charges, s.pieces, s.withering
        );
        println!("  heard (pass two): payloads {}, raids {}, surges {}, bosses {} (broken {}), built {}, lost {}; coin ticks {}, drops emptied {}", s.payloads, s.raids, s.surges, s.bosses, s.broken, s.built, s.lost, s.coins, s.cashed);
        println!("  heard (kit): shells sent {}, landed {}, sprayer sweeps {}, line ripples {}, canister puffs {}, darts {}", s.launches, s.landings, s.sweeps, s.ripples, s.puffs, s.darts);
        println!("  heard (score): heat mean {:.2}, most {:.2}", s.heat_sum / s.heat_n.max(1) as f64, s.heat_peak);
        println!("  heard (walls eaten): gnaws {} (bites a second: mean {:.0}, most {:.0}), cells worn through {} in {} cracks", s.gnaws, s.chew_sum / s.gnaws.max(1) as f32, s.chew_peak, s.walls_broken, s.cracks);
        println!("  hits by kills (0, 1, 2, 3-4, 5-8, 9-16, 17-32, 33+): {:?}; full weight at {:.0} kills", s.kill_hist, s.full);
        let b = bank.stats;
        println!("  played: grains {} (touch {} stolen {} starve {} wither {} kills {}, verbs {}), bursts {}, alerts {}, steals {}", b.grains, b.grains_by_texture[0], b.grains_by_texture[1], b.grains_by_texture[2], b.grains_by_texture[3], b.grains_by_texture[4], b.verb_grains, b.bursts, b.alerts, b.steals);
        println!("  music: heartbeats {} (the squad's pulse, on the loops' grid while they play), stingers {}", b.heartbeats, b.stings);
        println!("  mix: {}", b.mix(-30.0).iter().map(|(n, db)| format!("{n} {db:.1}")).collect::<Vec<_>>().join(", "));
        println!("  limiter: {:.2}% of samples pulled down, deepest gain {:.2}", 100.0 * b.limited as f64 / b.samples.max(1) as f64, b.limit_min);
        println!("  not finite: {} command(s) refused, {} recover(s) (both should be 0)", b.refused, b.recovers);
        let us = &app.hear_us;
        println!("  listener: mean {:.1} us, max {:.1} us a frame over {} frames", us.iter().sum::<f32>() / us.len().max(1) as f32, us.iter().fold(0.0f32, |a, &b| a.max(b)), us.len());
    }
    Ok(())
}

/// Notes for the soldiers the game made since the last call: one bought
/// (by the card or a replay) or the reserve's free recruit
/// (`Rules::reserve`), which `finish_step` makes.
pub(super) fn join_looks(g: &Game<GpuWorld>, looks: &mut Vec<Look>) {
    for s in &g.soldiers[looks.len()..] {
        looks.push(Look::new(s));
    }
}

/// The last step's shots as tracers, and their soldiers' flashes and
/// facing (before the next step walks them on). A recruit made in one step
/// of a frame can fire in the next step of the same frame (fast forward, or
/// a slow frame), before the frame's own `join_looks`, so its note joins
/// here (2026-11-12, after #114's panic on a recruit with no note).
pub(super) fn shot_marks(g: &Game<GpuWorld>, tracers: &mut Vec<Tracer>, looks: &mut Vec<Look>, listener: Option<&mut WorldListener>) {
    if let Some(l) = listener {
        l.shots(&g.last_shots);
    }
    join_looks(g, looks);
    let pace = g.rules.bullet_speed * g.world.scale();
    for (j, s) in g.last_shots.iter().enumerate() {
        // Each leg is where the bullet flew this frame (game state, not an
        // effect), so a bullet draws as a short streak moving out.
        let from = s.from;
        let to = s.hit.unwrap_or(s.to);
        // The drawn bullet glides along its leg at its own speed
        // (`App::between`), so its hit lights when it gets there.
        let delay = g.flown.get(j).filter(|_| pace > 0.0).map_or(0.0, |b| (to.0 - from.0).hypot(to.1 - from.1) / (pace * b.speed));
        let hot = s.by.and_then(|k| g.soldiers.get(k)).map(|k| k.squad as usize).filter(|&q| g.squads.get(q).is_some_and(|sq| sq.fire.is_some())).map_or(-1.0, |q| g.squads[q].heat);
        tracers.push(Tracer { from, to, hit: s.hit.is_some(), age: 0.0, r: s.r, delay, hot });
        if !s.fired {
            continue;
        }
        if let Some(k) = s.by.filter(|&k| k < looks.len() && g.soldiers.get(k).is_some_and(|q| q.alive)) {
            looks[k].flash = FLASH;
            // An aimed shot kicks harder (owner 12-04: aiming should feel
            // powerful): half again as long, so it starts 2.25 times as far.
            looks[k].kick = if hot >= 0.0 { KICK * 1.5 } else { KICK };
            looks[k].cast = s.cast;
            looks[k].shots = looks[k].shots.wrapping_add(1);
            looks[k].facing = (s.to.1 - s.from.1).atan2(s.to.0 - s.from.0);
            looks[k].turn_to = looks[k].facing;
        }
    }
    // A harvester taking from a crystal turns to face it and its hands
    // light (harvest look, 11-14); a shot this step still sets its facing
    // above, as firing wins.
    let cs = g.world.crystals();
    for t in &g.last_takes {
        if let (Some(k), Some(c)) = (t.by.filter(|&k| k < looks.len()), cs.get(t.crystal)) {
            looks[k].take = TAKE;
            if looks[k].flash <= 0.0 {
                looks[k].facing = (c.0 .1 - t.at.1).atan2(c.0 .0 - t.at.0);
                looks[k].turn_to = looks[k].facing;
            }
        }
    }
}

/// A note per building: a turret facing the mould's core when it is new,
/// a pump its crystal's middle (its hose into the crystal it drains).
fn join_turrets(g: &Game<GpuWorld>, turrets: &mut Vec<BuildingLook>) {
    let cs = g.world.crystals();
    for b in &g.buildings[turrets.len().min(g.buildings.len())..] {
        let to = match b.crystal.and_then(|c| cs.get(c)) {
            Some(c) if b.kind == Kind::Pump => c.0,
            _ => g.core,
        };
        turrets.push(BuildingLook { facing: (to.1 - b.at.1).atan2(to.0 - b.at.0), ..BuildingLook::default() });
    }
}

/// A turret that fired this step faces down its shot and kicks (turret
/// look, owner's playtest 11-14 08:15Z): the shot is the game's, from the
/// turret's own place.
pub(super) fn turret_fired(g: &Game<GpuWorld>, turrets: &mut Vec<BuildingLook>) {
    join_turrets(g, turrets);
    for s in g.turret_shots().filter(|s| s.fired) {
        // The game starts a turret's shot at its barrel tip
        // (`TURRET_MUZZLE` touch radii out, less for mould at its foot).
        let tip = TURRET_MUZZLE * g.rules.build.touch * g.world.scale() + 0.5;
        if let Some(k) = g.buildings.iter().position(|b| b.kind == Kind::Turret && b.alive && (b.at.0 - s.from.0).hypot(b.at.1 - s.from.1) < tip) {
            (turrets[k].facing, turrets[k].shot) = ((s.to.1 - s.from.1).atan2(s.to.0 - s.from.0), TURRET_SHOT);
        }
    }
    // A mortar or hunter that fired this step faces its newest shell's
    // landing point and kicks (`Game::shells`, fired on the step's first
    // tick, before the frame's ticks ran: `>`, not `>=`, missed every one,
    // so a mortar only ever turned to its aim and never kicked, and a
    // hunter, which keeps no aim, never turned; 11-24).
    let t = g.settled_ticks();
    for sh in g.shells.iter().filter(|sh| sh.fired + u64::from(g.rules.frame_ticks) >= t) {
        if let Some(l) = turrets.get_mut(sh.mortar) {
            (l.facing, l.shot) = ((sh.to.1 - sh.from.1).atan2(sh.to.0 - sh.from.0), TURRET_SHOT);
        }
    }
}

/// Between shots a turret's head turns toward its aim (`Building::aim`,
/// what it would shoot), at `TURRET_TURN`; with nothing in reach it holds.
pub(super) fn turn_turrets(g: &Game<GpuWorld>, turrets: &mut Vec<BuildingLook>, dt: f32) {
    join_turrets(g, turrets);
    for (t, b) in turrets.iter_mut().zip(&g.buildings) {
        t.shot = (t.shot - dt).max(0.0);
        if let (Kind::Turret | Kind::Mortar | Kind::Sprayer, Some(aim)) = (b.kind, b.aim) {
            let want = (aim.1 - b.at.1).atan2(aim.0 - b.at.0);
            let mut d = want - t.facing;
            d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            t.facing += d.clamp(-TURRET_TURN * dt, TURRET_TURN * dt);
        }
    }
}

/// The window's notes of a step it saw (after `shot_marks` and
/// `turret_fired`; building looks, 11-14): a siren that called starts its
/// call; a carrier whose load went into a drop-off flares that outpost or
/// the larder (before, the larder flared on any rise of the harvest, a
/// pump's draw or a load banked at an outpost included); a soldier the
/// slime bit takes the damage, and every `FLINCH_HP` of it flinches away
/// from the bite.
pub(super) fn step_notes(g: &Game<GpuWorld>, blooks: &mut Vec<BuildingLook>, looks: &mut Vec<Look>, banked: &mut f32) {
    join_turrets(g, blooks);
    join_looks(g, looks);
    for (n, b) in blooks.iter_mut().zip(&g.buildings) {
        if b.kind == Kind::Siren && b.working && b.on {
            n.call = SIREN_CALL;
        }
    }
    // Only banking empties a living soldier's pack, at the drop-off
    // nearest it (`Game::drop_offs`, as the game's own `drop_off`).
    let drops = g.drop_offs();
    // The squad's own Blasts that went off this half second: their kill
    // discs (fine cells), which hurt the soldiers in them
    // (`RoundRules::blast_hurt`, `Rounds::fire`). Pops are kept in the
    // order they went off, so only the newest are read.
    let (now, sc) = (g.world.ticks(), g.world.scale());
    let recent = (g.rules.tps as f32 * 0.5) as u64;
    let blasts: Vec<((f32, f32), f32)> = g.rounds.pops.iter().rev().take_while(|p| p.tick + recent >= now).filter(|p| p.payload == slime_mould::mould::rounds::Card::Blast && p.burst.kill).map(|p| ((p.burst.at.0 * sc, p.burst.at.1 * sc), p.burst.r * sc)).collect();
    // Falling stars that landed this half second: their blast discs (fine
    // cells, `StarRules::kill_r`), which hurt the soldiers in them.
    let star_r = g.rules.star.kill_r * sc;
    // A step's length, game seconds (a heal's rate, `Look::mend`).
    let step = g.rules.frame_ticks as f32 / g.rules.tps.max(1) as f32;
    let stars: Vec<((f32, f32), f32)> = g.starfall.live.iter().filter(|d| d.down && d.kind == slime_mould::mould::larder_world::DropKind::Ore && d.lands <= now && d.lands + recent >= now).map(|d| (d.at, star_r)).collect();
    for (l, s) in looks.iter_mut().zip(&g.soldiers) {
        if s.alive && l.carry > 0.0 && s.carry < l.carry * 0.5 {
            let d = |p: &(f32, f32)| (p.0 - s.x).hypot(p.1 - s.y);
            let home = drops.iter().min_by(|a, b| d(a).total_cmp(&d(b))).copied().unwrap_or(g.larder);
            match g.buildings.iter().position(|b| b.kind == Kind::Outpost && b.up() && b.at == home) {
                Some(k) => blooks[k].bank = BANKED,
                None => *banked = BANKED,
            }
        }
        // What took the health (`Hurt`): a blow first, its own blast or a
        // falling star (one blow, which may land beside fire or slime: on
        // planet 3 a star on a squad in its own fire took 60 health and
        // read as fire), then fire, then the slime.
        if s.alive && s.hp < l.hp - 1e-3 {
            l.hit = HURT_BAR;
            let within = |b: &&((f32, f32), f32)| (s.x - b.0 .0).hypot(s.y - b.0 .1) <= b.1;
            let (blast, star) = (blasts.iter().find(within), stars.iter().find(within));
            let cause = match (blast, star) {
                (Some(_), _) => Hurt::Blast,
                (None, Some(_)) => Hurt::Star,
                _ if s.heat > 0.0 => Hurt::Fire,
                _ if s.touching > 0 => Hurt::Bite,
                _ => Hurt::Other,
            };
            if cause != l.cause || l.chip_left <= 0.0 {
                l.chip = 0.0;
            }
            (l.cause, l.chip, l.chip_left) = (cause, l.chip + (l.hp - s.hp), CHIP);
            if let Some(b) = blast.or(star) {
                // Thrown away from the blast's middle, as far as the blow
                // was hard (`drawn_at`).
                (l.knock, l.knock_dir) = (KNOCK, (s.y - b.0 .1).atan2(s.x - b.0 .0));
            }
        }
        if s.alive && s.touching > 0 && s.hp < l.hp {
            l.hurt += l.hp - s.hp;
            if l.hurt >= FLINCH_HP {
                l.hurt = (l.hurt - FLINCH_HP).min(FLINCH_HP);
                l.flinch = FLINCH;
                // From the slime it would shoot (`Soldier::aim`, the densest
                // mould in its sight), else from the mould's core.
                let from = s.aim.unwrap_or(g.core);
                l.bite = (from.1 - s.y).atan2(from.0 - s.x);
            }
        }
        // Healing (`Look::mend`): the health gained this step, as a rate.
        if s.alive && s.hp > l.hp + 1e-3 {
            l.mend = l.mend.max((s.hp - l.hp) / step);
        }
        (l.hp, l.carry) = (s.hp, s.carry);
    }
}

/// One step of `card=` before a frame's picture: what a player clicks on
/// the card or the world (the command card's films, 2026-11-15).
fn card_step(app: &mut App, step: &str) -> Result<(), String> {
    match step {
        "main" | "" => (app.build_page, app.tools_page, app.form_page) = (false, false, false),
        "build" => (app.build_page, app.tools_page, app.form_page) = (true, false, false),
        "tools" => (app.build_page, app.tools_page, app.form_page) = (false, true, false),
        // The squad mode's Formation page, and a pick on it (2026-11-21).
        "form" => (app.build_page, app.tools_page, app.form_page) = (false, false, true),
        "hold" => {
            app.hud_event(HudEvent::Command { id: HOLD_FIRE })?;
        }
        "blob" | "ring" | "line" | "column" | "arc" => {
            let id = match step {
                "ring" => F_RING,
                "line" => F_LINE,
                "column" => F_COLUMN,
                "arc" => F_ARC,
                _ => F_BLOB,
            };
            app.hud_event(HudEvent::Command { id })?;
        }
        // `buyN`: N soldiers bought for the squad, joined at once past their
        // training (a formation film wants a squad bigger than the
        // landing's four). `queueN`: N bought as the card's Buy does, into
        // training (`Rules::recruit_time`), to film the queue.
        s if s.starts_with("buy") && s[3..].parse::<u32>().is_ok() => {
            let g = app.game.as_mut().unwrap();
            for _ in 0..s[3..].parse::<u32>().unwrap_or(0) {
                g.bank = g.bank.max(1e5);
                g.apply(Cmd::BuyNow);
            }
        }
        // `commandN`: squad N (from 1) commanded, as its key does.
        s if s.starts_with("command") && s[7..].parse::<u8>().is_ok_and(|n| n > 0) => {
            let g = app.game.as_mut().unwrap();
            g.apply(Cmd::Active(s[7..].parse::<u8>().unwrap_or(1) - 1));
        }
        s if s.starts_with("queue") && s[5..].parse::<u32>().is_ok() => {
            let g = app.game.as_mut().unwrap();
            for _ in 0..s[5..].parse::<u32>().unwrap_or(0) {
                g.bank = g.bank.max(1e5);
                g.apply(Cmd::Buy);
            }
        }
        // A spread step (2026-11-23; the page's row went 11-28, so as the
        // bracket keys set it).
        "tight" | "close" | "open" | "loose" | "wide" => {
            let i = slime_mould::mould::larder_world::SPREAD_NAMES.iter().position(|&n| n == step).unwrap_or(0);
            app.squad_spread_step(i as u8);
        }
        // `ghost[X][@DEG]` (formations thread, 2026-11-28): the move button
        // held 25 cells east of the commanded squad's middle, its ghost
        // showing there, at exact spread X and turned to face DEG degrees
        // (0 east, 90 south) if given, as a drag sets them; `release` lets
        // go and sends it (since 21:57Z the order waits for the button).
        // Again while held: the same point, a new spread or facing.
        // `pumpghost[X][@DEG]` (owner 2026-11-29 05:02Z: "if you set the
        // circle formation around a pump, they cannot pathfind their way
        // there"): the same, held on a finished pump the step puts on the
        // nearest crystal 20 cells or more from the squad, as a right
        // click on a pump sends it.
        s if s.starts_with("pumpghost") => {
            let (x, deg) = s[9..].split_once('@').map_or((&s[9..], None), |(a, b)| (a, Some(b)));
            let x = x.parse::<f32>().unwrap_or(0.0);
            let face = deg.and_then(|d| d.parse::<f32>().ok()).map(|d| (d.to_radians().cos(), d.to_radians().sin()));
            let held = app.sq.as_ref().and_then(|sq| sq.drag);
            let g = app.game.as_mut().unwrap();
            let Some(q) = g.active else { return Ok(()) };
            let at = match held {
                Some(d) => d.at,
                None => {
                    let Some(m) = g.middle(q) else { return Ok(()) };
                    let sc = g.world.scale();
                    let d = |c: (f32, f32)| (c.0 - m.0).hypot(c.1 - m.1);
                    let cs = g.world.crystals();
                    let Some(&(c, _)) = cs.iter().filter(|c| c.1 > 0.0 && d(c.0) > 20.0 * sc).min_by(|a, b| d(a.0).total_cmp(&d(b.0))) else { return Err("no crystal for a pump".into()) };
                    g.bank = g.bank.max(1e5);
                    g.build(Kind::Pump, c);
                    if let Some(b) = g.buildings.iter_mut().rev().find(|b| b.kind == Kind::Pump) {
                        (b.built, b.hp) = (1.0, b.max_hp);
                    }
                    c
                }
            };
            if let Some(sq) = app.sq.as_mut() {
                sq.drag = Some(super::squadmode::MoveDrag::shown_at(q as u8, at, Some(Order::Move(at.0, at.1)), x, face));
            }
        }
        s if s.starts_with("ghost") => {
            // `~DX:DY` after it (helper 1, 2026-11-29): the point that many
            // cells off the squad's middle instead, to film a route round
            // rock or water.
            let (s, off) = s.split_once('~').map_or((s, (25.0, 0.0)), |(a, b)| {
                let mut p = b.split(':').map(|v| v.parse::<f32>().unwrap_or(0.0));
                (a, (p.next().unwrap_or(25.0), p.next().unwrap_or(0.0)))
            });
            let (x, deg) = s[5..].split_once('@').map_or((&s[5..], None), |(a, b)| (a, Some(b)));
            let x = x.parse::<f32>().unwrap_or(0.0);
            let face = deg.and_then(|d| d.parse::<f32>().ok()).map(|d| (d.to_radians().cos(), d.to_radians().sin()));
            let held = app.sq.as_ref().and_then(|sq| sq.drag);
            let g = app.game.as_mut().unwrap();
            let Some(q) = g.active else { return Ok(()) };
            let at = match held {
                Some(d) => d.at,
                None => {
                    let Some(m) = g.middle(q) else { return Ok(()) };
                    let sc = g.world.scale();
                    let at = (m.0 + off.0 * sc, m.1 + off.1 * sc);
                    g.nearest_standable(at, 10.0 * sc).unwrap_or(at)
                }
            };
            if let Some(sq) = app.sq.as_mut() {
                sq.drag = Some(super::squadmode::MoveDrag::shown_at(q as u8, at, Some(Order::Move(at.0, at.1)), x, face));
            }
            // The window's frames build the held move's route map a slice
            // each (`RoutePreview`); a film has none, so it is built whole
            // here and the picture shows the route.
            for _ in 0..256 {
                app.move_drag(0.0);
                if app.move_route_built() {
                    break;
                }
            }
        }
        // `frontX1:Y1>X2:Y2[*SPREAD]` (owner 2026-11-29 21:12Z card, "Drag
        // the front rank"): the move button held on the point X1, Y1 cells
        // off the squad's middle and dragged to X2, Y2, for a line; the
        // wheel's spread after `*`. `release` sends it. With a third point,
        // `frontX1:Y1>XB:YB>X2:Y2`, the drag bows through XB, YB on its
        // way (his card "Draw it", 2026-12-12): an arc.
        s if s.starts_with("front") => {
            let (s, x) = s[5..].split_once('*').map_or((&s[5..], 0.0), |(a, b)| (a, b.parse::<f32>().unwrap_or(0.0)));
            let pt = |v: &str| {
                let mut p = v.split(':').map(|v| v.parse::<f32>().unwrap_or(0.0));
                (p.next().unwrap_or(0.0), p.next().unwrap_or(0.0))
            };
            let Some((a, b)) = s.split_once('>') else { return Err(format!("front step {s}: want X1:Y1>X2:Y2")) };
            let (bow, b) = b.split_once('>').map_or((None, b), |(m, e)| (Some(m), e));
            let (a, b, bow) = (pt(a), pt(b), bow.map(pt));
            let g = app.game.as_mut().unwrap();
            let Some(q) = g.active else { return Ok(()) };
            let Some(m) = g.middle(q) else { return Ok(()) };
            let sc = g.world.scale();
            let at = (m.0 + a.0 * sc, m.1 + a.1 * sc);
            let end = (m.0 + b.0 * sc, m.1 + b.1 * sc);
            if let Some(sq) = app.sq.as_mut() {
                let mut d = super::squadmode::MoveDrag::shown_at(q as u8, at, Some(Order::Move(at.0, at.1)), x, None);
                if let Some(p) = bow {
                    d.stroke_to((m.0 + p.0 * sc, m.1 + p.1 * sc), 0.0);
                }
                d.stroke_to(end, 0.0);
                d.end = Some(end);
                sq.drag = Some(d);
            }
            for _ in 0..256 {
                app.move_drag(0.0);
                if app.move_route_built() {
                    break;
                }
            }
        }
        "release" => app.move_send(),
        // `aim@DEG` (2026-12-03, a steered formation's facing): the cursor
        // put 60 cells from the commanded squad's middle at DEG degrees (0
        // east, 90 south), as the window's mouse would; it stays there.
        s if s.starts_with("aim@") => {
            let deg = s[4..].parse::<f32>().map_err(|_| format!("aim step {s}: want aim@DEG"))?;
            let g = app.game.as_ref().unwrap();
            let Some(m) = g.active.and_then(|q| g.middle(q)) else { return Ok(()) };
            let sc = g.world.scale();
            let at = (m.0 + 60.0 * sc * deg.to_radians().cos(), m.1 + 60.0 * sc * deg.to_radians().sin());
            if let Some(sq) = app.sq.as_mut() {
                sq.want = Some(at);
            }
        }
        // `keyc`: a tap of C, the next shape (`squadmode::SHAPE`);
        // `cwheelN`: C held and the wheel rolled N notches (negative
        // closes in), then let go.
        "keyc" => {
            let _ = app.squad_key(super::squadmode::SHAPE, true, false, false);
            let _ = app.squad_key(super::squadmode::SHAPE, false, false, false);
        }
        s if s.starts_with("cwheel") => {
            let n = s[6..].parse::<i32>().map_err(|_| format!("cwheel step {s}: want cwheelN"))?;
            let _ = app.squad_key(super::squadmode::SHAPE, true, false, false);
            let _ = app.shape_wheel(n);
            let _ = app.squad_key(super::squadmode::SHAPE, false, false, false);
        }
        // `wasd:KEYS` (2026-12-03, WASD in tight places): the steering keys
        // held from now on, any of w a s d (none: all let go), sent as the
        // window sends them (`App::send_steer`).
        s if s.starts_with("wasd:") => {
            if let Some(sq) = app.sq.as_mut() {
                let k = &s[5..];
                sq.keys = [k.contains('w'), k.contains('a'), k.contains('s'), k.contains('d')];
            }
            app.send_steer();
        }
        // `pair`: the commanded squad split in two at its middle, the halves
        // linked and commanded as one, each in the formation it had (a film
        // of several lines sharing one dragged front, review 2026-11-30).
        "pair" => {
            let g = app.game.as_mut().unwrap();
            let Some(q) = g.active else { return Ok(()) };
            let Some(m) = g.middle(q) else { return Ok(()) };
            let (f, step) = (g.squads[q].formation, g.squads[q].spread);
            let before = g.live_squads();
            if !g.apply(Cmd::Split(q as u8, m)) {
                return Err("pair: the squad would not split".into());
            }
            if let Some(&r) = g.live_squads().iter().find(|r| !before.contains(r)) {
                g.apply(Cmd::Formation(r as u8, f, step));
                g.apply(Cmd::Link(q as u8, r as u8));
            }
        }
        // Esc: no squad commanded, so a click on a building selects it.
        "free" => app.let_go(),
        // The pause menu as Esc opens it in play (the second polish pass,
        // 11-24): a run's says what is saved.
        "pause" => {
            let _ = app.hud.key(KeyCode::Escape, true, false, &mut app.camera);
        }
        // A click on the newest building (as the squad mode's click does
        // with no squad commanded).
        "pick" => {
            app.let_go();
            app.building_sel = app.game.as_ref().and_then(|g| (0..g.buildings.len()).rev().find(|&b| g.buildings[b].alive));
        }
        "fire" => {
            app.hud_event(HudEvent::Command { id: FIRE })?;
        }
        // `aim:DX,DY` (12-03, aimed fire's heat): the commanded squad holds
        // fire at that many dish cells off its middle, as the left button
        // does; `aim:off` lets go.
        s if s.starts_with("aim:") => {
            let g = app.game.as_mut().unwrap();
            let Some(q) = g.active else { return Ok(()) };
            let at = if &s[4..] == "off" {
                None
            } else {
                let m = g.middle(q).ok_or("aim: no squad")?;
                let (dx, dy) = s[4..].split_once(',').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))).ok_or(format!("card={s}: aim:DX,DY or aim:off"))?;
                let sc = g.world.scale();
                Some((m.0 + dx * sc, m.1 + dy * sc))
            };
            g.apply(Cmd::Fire(q as u8, at));
        }
        // Building select and repair (2026-11-28): Ctrl + click on the
        // newest building with the squad still commanded; that building
        // hurt to half; Alt held; the card's Repair.
        "ctrlpick" => {
            app.building_sel = app.game.as_ref().and_then(|g| (0..g.buildings.len()).rev().find(|&b| g.buildings[b].alive));
            if let (Some(b), Some(g)) = (app.building_sel, app.game.as_mut()) {
                g.wall_check(b);
            }
        }
        // A wall: its cells lose half their health (through the harden
        // call with a negative gift; rubble stays rubble).
        "hurt" => {
            let g = app.game.as_mut().unwrap();
            if let Some(b) = (0..g.buildings.len()).rev().find(|&b| g.buildings[b].alive) {
                if matches!(g.buildings[b].kind, Kind::Wall { .. }) {
                    let s = g.world.scale();
                    let (a, z) = g.wall_band(b);
                    let w = g.rules.wall_width;
                    g.world.harden_wall((a.0 / s, a.1 / s), (z.0 / s, z.1 / s), w, -0.5 * g.buildings[b].max_hp);
                    g.wall_check(b);
                } else {
                    g.buildings[b].hp = 0.5 * g.buildings[b].max_hp;
                }
            }
        }
        // The squad's Heal, as the card's button or L (`squad_heal`), and
        // `wounded`: every member of the commanded squad at 40% health, to
        // film it (Huddle and hold, 2026-12-03).
        "heal" => app.squad_heal(),
        "wounded" => {
            let g = app.game.as_mut().unwrap();
            if let Some(q) = g.active {
                for k in g.members(q) {
                    g.soldiers[k].hp = 0.4 * g.rules.hp;
                }
            }
        }
        "alt" => app.alt = true,
        "repair" => {
            app.hud_event(HudEvent::Command { id: REPAIR })?;
        }
        // The newest building just bitten (its repair waits `REPAIR_CALM`
        // s), to film a repair waiting (2026-12-05).
        "bitten" => {
            let g = app.game.as_mut().unwrap();
            if let Some(b) = (0..g.buildings.len()).rev().find(|&b| g.buildings[b].alive) {
                if g.hit_at.len() <= b {
                    g.hit_at.resize(b + 1, 0);
                }
                g.hit_at[b] = g.world.ticks().max(1);
            }
        }
        // Repair mode from the top bar's wrench (2026-12-05), and the
        // newest building repaired as a click on it in the mode does.
        "wrench" => {
            app.hud_event(HudEvent::RepairMode)?;
            let spot = app.game.as_ref().and_then(|g| (0..g.buildings.len()).rev().find(|&b| g.buildings[b].alive)).map(|b| app.game.as_ref().unwrap().buildings[b].at);
            if let Some(spot) = spot {
                app.controls.cursor = Some(app.camera.to_screen(spot));
                app.repair_click();
            }
        }
        // The Tools page, and a blast from the squad's device slot 8 cells
        // ahead of it (2026-11-21), so the frame shows the slot cooling.
        "throw" => {
            app.tools_page = true;
            let Some(g) = app.game.as_mut() else { return Ok(()) };
            if let Some((q, m)) = g.active.and_then(|q| Some((q, g.middle(q)?))) {
                let f = g.squads[q].face;
                let sc = g.world.scale();
                let at = (m.0 + f.0 * 8.0 * sc, m.1 + f.1 * 8.0 * sc);
                if !g.apply(Cmd::Device(q as u8, slime_mould::mould::kit::Tool::Blast(at))) {
                    return Err(format!("card=throw: the squad's device did not go off at {at:?}"));
                }
            }
        }
        // Three squads picked as one, as a drag over them does, and sent
        // 15 cells to the right together (2026-11-21).
        "band" => {
            app.hud_event(HudEvent::SquadSplit)?;
            app.hud_event(HudEvent::SquadSplit)?;
            let Some(g) = app.game.as_mut() else { return Ok(()) };
            let live = g.live_squads();
            g.apply(Cmd::Active(live[0] as u8));
            g.apply(Cmd::Band(live.iter().fold(0u16, |m, &q| m | 1 << q)));
            if let Some(m) = g.middle(live[0]) {
                let to = (m.0 + 15.0 * g.world.scale(), m.1);
                g.apply(Cmd::SquadOrder(live[0] as u8, Order::Move(to.0, to.1)));
            }
        }
        // `squadsN` (2026-11-22, the squad strip past four squads): the
        // biggest squad split, as the Split button does, until N stand,
        // then the first commanded.
        _ if step.starts_with("squads") => {
            let want: usize = step[6..].parse().map_err(|_| format!("card={step}: squadsN"))?;
            for _ in 0..want {
                let Some(g) = app.game.as_mut() else { return Ok(()) };
                let live = g.live_squads();
                if live.len() >= want {
                    break;
                }
                let size = |q: usize| g.soldiers.iter().filter(|s| s.alive && s.squad as usize == q).count();
                let Some(&big) = live.iter().max_by_key(|&&q| size(q)) else { break };
                g.apply(Cmd::Active(big as u8));
                app.hud_event(HudEvent::SquadSplit)?;
            }
            if let Some(g) = app.game.as_mut() {
                let live = g.live_squads();
                if let Some(&q) = live.first() {
                    g.apply(Cmd::Active(q as u8));
                }
            }
        }
        "upgrade" | "demolish" | "switch" | "cancel" => {
            let id = match step {
                "upgrade" => UPGRADE,
                "demolish" => DEMOLISH,
                "switch" => SWITCH,
                _ => CANCEL_BUILD,
            };
            app.hud_event(HudEvent::Command { id })?;
        }
        _ => return Err(format!("card=: no step {step} (main, build, tools, form, free, pause, pick, ctrlpick, hurt, heal, wounded, alt, repair, wrench, bitten, fire, aim:DX,DY, hold, band, throw, upgrade, demolish, switch, cancel, a formation's name, a spread step's, buyN, queueN or commandN)")),
    }
    println!("  card: {step}");
    Ok(())
}

/// A building of `kind` standing whole at `at` (fine cells), paid for and
/// not raised: the `turret=` film keys. `render`: a level-2 turret.
fn stand(g: &mut Game<GpuWorld>, kind: Kind, at: (f32, f32), render: bool) -> Result<(), String> {
    let n = g.buildings.len();
    g.bank += g.build_price(kind, at);
    if !g.build(kind, at) {
        return Err(format!("{}={},{}: {}", kind.name(), at.0, at.1, g.build_blocked(kind, at).unwrap_or("blocked")));
    }
    // Raised whole, so a wall lays its cells in the world (setting `built`
    // by hand left a standing wall with no cells: the sapper film's first
    // run pressed on open ground).
    g.raise(n, 1.0);
    let b = &mut g.buildings[n];
    b.hp = b.max_hp;
    if render {
        b.level = 2;
    }
    Ok(())
}

/// `LARDER_PATHLOG=FILE`: every living soldier and squad, each step, as
/// CSV rows (`Game::path_rows`; the pathfinding thread's probe, 2026-11-20).
fn path_log<W: slime_mould::mould::larder_world::World>(g: &slime_mould::mould::larder_world::Game<W>) {
    static LOG: std::sync::OnceLock<Option<std::sync::Mutex<std::io::BufWriter<std::fs::File>>>> = std::sync::OnceLock::new();
    let Some(m) = LOG.get_or_init(|| std::env::var("LARDER_PATHLOG").ok().and_then(|p| std::fs::File::create(p).ok()).map(|f| std::sync::Mutex::new(std::io::BufWriter::new(f)))) else { return };
    let _ = g.path_rows(&mut *m.lock().unwrap());
}

thread_local! {
    /// The walkers' places a game second ago, for the flow line
    /// (`LARDER_FLOW`).
    static FLOW_LAST: std::cell::RefCell<Vec<Option<(f32, f32)>>> = const { std::cell::RefCell::new(Vec::new()) };
}
