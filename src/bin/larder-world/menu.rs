//! **The start menu** (cloud plan 2026-11-14, C2): the window opens on it
//! when run with no arguments (or `menu=1`), over a live sandbox round,
//! the one Sandbox would start. It is `slime_mould::world::start`'s widget;
//! this file fills it from the game (the campaign's missions, today's
//! switches and their defaults, the key card) and turns a pick into the
//! round's `Args`, as the command line would have given them.
//!
//! Any other argument starts that round at once, as before, so every
//! command line keeps working; `menu=1` with them opens the menu with
//! those values preset (a preset that differs from the default shows in
//! amber), and `menu=PAGE` (`main`, `campaign`, `options`, `keys`, `news`)
//! with `look=DIR` films that page over the round (the pictures on the
//! page).
//!
//! It also says what the build holds (`build_page`, from the Engine and
//! tools lane's `slime_mould::build`): the build in the main page's
//! corner, what is new with the lines new to this PC marked, and the
//! things to try with their ticks.

use super::*;
use slime_mould::mould::run::{self as run, Pick};
use slime_mould::mould::run::{Face, Group};
use slime_mould::mould::dps::Profile;
use slime_mould::mould::guns;
use slime_mould::mould::bullets::{Set, Shell};
use slime_mould::build::news::{self, Memory};
use slime_mould::world::start::{BuildPage, Entry, Glance, LoadoutCard, NewsLine, Opt, Page, Shop, ShopArea, ShopRow, ShotTag, StartEvent, StartMenu, TryLine, BAG, LOADOUT_ROW, OWNED};

/// The campaign's missions, as `mission=STEM` names them, in their order
/// (the number before the dash). Files that do not parse are skipped, with
/// a word on stderr. (The campaign thread's `Mission::list` will do this
/// in the library; switch to it when it lands.)
pub(super) fn missions() -> Vec<(String, Mission)> {
    let dir = slime_mould::build::root().join("Reports/larder-campaign-2026-11-12/missions");
    let mut out: Vec<(u32, String, Mission)> = Vec::new();
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let p = e.path();
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()).filter(|_| p.extension().is_some_and(|x| x == "txt")) else { continue };
        let n = stem.split('-').next().and_then(|d| d.parse().ok()).unwrap_or(u32::MAX);
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| Mission::parse(&t)) {
            Ok(m) => out.push((n, stem.to_string(), m)),
            Err(e) => eprintln!("larder-world: {}: {e}", p.display()),
        }
    }
    out.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    out.into_iter().map(|(_, s, m)| (s, m)).collect()
}

/// The engine keys the options page sets, with shape C's values as their
/// defaults (`shape_keys("c")`, the default mould).
const ENGINE_OPTS: [&str; 6] = ["panic", "wither", "energy_flow", "roam", "surge", "flinch"];

/// The options that change the world itself: when one is turned, the dish
/// behind the menu starts again on the new world (owner, 11-14 05:04Z:
/// "when you switch the map in the menu it should switch in the
/// background"). An option that picks a new kind of world (a game mode)
/// goes here too; the rest wait for the round.
const DISH_OPTS: [&str; 2] = ["map", "own"];

/// The dish options' values, to tell when one moved.
fn dish_key(m: &StartMenu) -> Vec<String> {
    DISH_OPTS.iter().filter_map(|k| m.option(k).map(|o| o.value().to_string())).collect()
}

/// The value a key last took in `keys` (the last wins, as `gpu::set` plays them).
fn key_value<'a>(keys: &'a [(String, String)], k: &str) -> Option<&'a str> {
    keys.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// The options page for the command line's `base` (its values preset).
pub(super) fn options(base: &Args) -> Vec<Opt> {
    let (_, c) = shape_keys(DEFAULT_SHAPE).expect("the default shape");
    let c_default = |k: &str| c.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string()).unwrap_or_else(|| "0".into());
    let map_now = base.map.clone().unwrap_or_else(|| "noise".into());
    let maps: Vec<&str> = MAPS.iter().copied().chain(["noise"]).collect();
    // Every loadout: the GPU world has cast the germ since 11-14
    // (`GpuWorld::has_germ`), and gas since #211. Until 2026-11-16 the
    // germ's were left out ("the GPU world casts no germ yet").
    let loadouts: Vec<&str> = LOADOUTS.iter().map(|l| l.0).collect();
    let bullet = Rules::default().bullet_speed;
    let num = |v: f32| format!("{v}");
    let mut o = vec![
        Opt::new("map", "Sandbox map", &maps, "fork", &map_now, "The sandbox's map (noise: a made-up race world)"),
        Opt::new("planet", "Planet", &["1", "2", "3", "4", "5", "6", "7", "8"], "1", &planet_now(base), "Which planet of a run Random planet lands on: its biome and nests (8 is the core world)"),
        Opt::new("own", "Your own slime", &["off", "on"], "off", if base.own { "on" } else { "off" }, "A green slime the squad sows and feeds; sandbox on the race world"),
        Opt::new("mode", "Control", &["squads", "rts"], "squads", if base.squads { "squads" } else { "rts" }, "Squads: steer one squad with WASD, fire at the cursor, split and merge; guard or drain crystals"),
        Opt::new("rounds", "Rounds", &loadouts, LOADOUTS[0].0, LOADOUTS[base.round].0, "The squad's loadout at the start (H cycles it in play)"),
        Opt::new("bullet", "Bullet speed", &["0", "30", "45", "60", "90"], &num(bullet), &base.bullet.map_or(num(bullet), num), "Cells a game second a shot flies; 0 is the instant ray"),
    ];
    let notes = [
        ("panic", "Panic", &["0", "1", "2", "4"][..], "A cut-off part charges the squad or bolts for food; 0 is off"),
        ("wither", "Wither", &["0", "0.005", "0.01", "0.02"][..], "How fast a part cut off from food thins; 0 is off"),
        ("energy_flow", "Shared food", &["0", "0.025", "0.05", "0.1"][..], "How much food the body shares from its crystals; 0 is off"),
        // Condense (11-14) and Thicken (11-15) left the menu on 11-16: the
        // owner, 04:58Z, "Remove the bronze, keep the specks"; both rules
        // were deleted 11-17.
        // Slime breaks away (11-14, `BigParams::roam`; from ordinary slime
        // since 11-16): how often (steps) a ripe walker may leave for an
        // untouched crystal far off. Off in the sandbox; the run sets it
        // per planet (`run::enemy_keys`).
        ("roam", "Breakaway", &["0", "150", "300", "600"][..], "Slime crowded or feeding at a crystal sends specks off to a fresh crystal farther away; steps between chances (300 is 10 s); 0 is off"),
        // The body surges (11-15, `BigParams::surge_every`): steps between
        // surges (30 a second); on in shape C at 900 (30 s).
        ("surge", "Surge", &["0", "900", "1800", "3600"][..], "When the slime has eaten enough from its crystals, the slime near your soldiers and buildings creeps toward them, then lunges; the longest wait between surges in steps (1800 is 60 s); 0 is off"),
        // The body flinches from fire (11-15, `BigParams::flinch`): on in
        // shape C at 0.9, the alarm field's keep a fine step; a slime with
        // an alarm of its own (the Swarmer's) keeps it.
        ("flinch", "Flinch", &["0", "0.8", "0.9", "0.95"][..], "Slime a shot lands near backs off for a moment, so a ring opens round soldiers who keep firing; higher lasts longer; 0 is off"),
        // Plants (11-14, `mould::plants`): on by default; a stand-in
        // field on maps without their own. Fire from blasts and scorch
        // rounds burns through them.
        ("plants", "Plants", &["0", "1"][..], "Plants grow on the map and burn: blasts and scorch rounds light them, the slime's body stops fire; 0 is off"),
    ];
    for (k, label, choices, note) in notes {
        // Plants are an engine setting (`Settings::plants`, on), not a
        // shape key, so the shape's fallback "0" would show them off.
        let d = if k == "plants" { "1".to_string() } else { c_default(k) };
        let now = key_value(&base.keys, k).map_or(d.clone(), str::to_string);
        o.push(Opt::new(k, label, choices, &d, &now, note));
    }
    // The run's dev mode (owner, 11-14 15:33Z): the shop's rows to jump
    // planets, add points and redraw cards. A run's setting, not a round's.
    o.push(Opt::new("dev", "Dev mode", &["off", "on"], "off", if base.dev { "on" } else { "off" }, "The run's shop gets rows to jump planets, add points and redraw the cards"));
    // The dev skip (owner, 11-22 21:36Z): a new run starts in the shop
    // before this planet, each planet before it skipped for its average
    // pay (`run::skip_pay`). The shop's Dev tab skips one more at a time.
    let starts: Vec<String> = (1..=run::PLANETS).map(|d| d.to_string()).collect();
    let starts: Vec<&str> = starts.iter().map(String::as_str).collect();
    o.push(Opt::new("start", "Start on planet", &starts, "1", "1", "Dev: a new run skips the planets before this one, pays what an average win on each pays, and opens the shop; the shop's Dev tab skips one planet at a time"));
    // The UI's size (owner, 11-14 08:07Z): turned here it takes effect at
    // once and is saved; not a round's setting, so `round_args` skips it.
    let sizes: Vec<String> = settings::STEPS.iter().map(|&v| settings::percent(v)).collect();
    let sizes: Vec<&str> = sizes.iter().map(String::as_str).collect();
    // First on the page (the review, 11-15: it was the last of 15 rows,
    // below the fold, and the one the owner needed).
    // The declared switches (`build::switches`; the Engine and tools
    // lane, 11-17), one row each on their own tab: `experiments.rs` says
    // what is on it, this file and `start.rs` how it is drawn.
    o.extend(experiments::options(base));
    // The volume (sound pass two, 2026-11-20), second: taken at once and
    // saved, like the UI size; not a round's setting.
    let vols: Vec<String> = settings::VOLUME_STEPS.iter().map(|&v| settings::percent(v)).collect();
    let vols: Vec<&str> = vols.iter().map(String::as_str).collect();
    // The music under it (2026-11-22, `sound::score`): the planet's music
    // bed and its air, on at 100%; 0% leaves only the game's own sounds.
    o.insert(0, Opt::new("music", "Music and air", &vols, "100%", &settings::percent(music_user()), "The planet's music bed and its wind, water and insects, under every other sound; 0% turns them off"));
    o.insert(0, Opt::new("volume", "Volume", &vols, "100%", &settings::percent(volume_user()), "Every sound, over the first-run level; 0% is silent, and O mutes in play"));
    o.insert(0, Opt::new("ui", "UI and text size", &sizes, "100%", &settings::percent(ui_user()), "Every panel, card, tooltip and this menu, over the screen's own scale; Ctrl + and Ctrl - anywhere"));
    // The screen shake under the sound (the owner, 2026-11-22, looked for
    // it here and found none): taken at once and saved, not a round's.
    let shakes: Vec<String> = settings::SHAKE_STEPS.iter().map(|&v| settings::percent(v)).collect();
    let shakes: Vec<&str> = shakes.iter().map(String::as_str).collect();
    // The world's detail under it (performance thread, 2026-11-22): the
    // owner's 4K screen drew the world at 8 times the pixels the GTX 1070
    // was timed at. Taken at once and saved, not a round's. Steps from
    // 100% to 40% since 11-24 (the owner approved a quality slider).
    o.insert(3, Opt::new("detail", "World detail", &settings::DETAIL_STEPS, "Auto", detail_user(), "How many of the screen's pixels the world is drawn at, each way. Auto starts at the screen's own step (half on a 4K screen) and steps down toward 40% only while frames run slower than 60 a second; 100% draws every pixel, lower steps are softer and faster. Text, panels and soldiers stay sharp"));
    // First-sight hints (`hints.rs`, Direction 11-24): one line under each
    // of the slime's later threats the first time it shows on this PC.
    // Taken at once and saved, not a round's.
    o.push(Opt::new("hints", "Hints", &["on", "off"], "on", if super::hints::saved_on() { "on" } else { "off" }, "A line under each new threat the first time you meet it (strikers, waves, mini-bosses, fruiting and more), and how to collect a Starfall"));
    // The frame readout (Direction 11-24), off by default: under the clock.
    o.insert(4, Opt::new("frames", "Frame readout", &["off", "on"], "off", if super::draw::readout_on() { "on" } else { "off" }, "Under the clock: the last ten seconds' slowest frames (the 95th percentile, in ms; amber past 17.5, slower than 60 a second), frames a second, and the World detail the world is drawn at now"));
    o.insert(3, Opt::new("shake", "Screen shake", &shakes, "100%", &settings::percent(shake_user()), "How hard the camera shakes when a blast lands; 0% keeps it still"));
    // The mixer (2026-11-30), on the Sound tab after the music: guns, hits, the slime's
    // voice, every other effect, each over its balance (`synth::BAL_GUN`).
    for (k, (key, label, words)) in settings::MIX_ROWS.iter().enumerate() {
        o.push(Opt::new(key, label, &vols, "100%", &settings::percent(mix_user(k)), &format!("{words}; 100% is the game's own balance, 0% off")));
    }
    // The page's tabs (11-15, the owner's "Having to scroll is horrible"):
    // the game's own settings, the planet's, and the mould's rules, each
    // tab one screen; the key list is the last tab. Tabs come in the
    // order their first setting does.
    let mut o = o
        .into_iter()
        .map(|opt| {
            let tab = match opt.key.as_str() {
                // How the game shows on this screen (performance thread,
                // 11-22): the World detail row did not fit the Game tab
                // at 1280 x 540 and 200%, so the UI size, the world's
                // detail and the shake have a tab of their own, first.
                "ui" | "detail" | "shake" | "frames" => "Screen",
                // The sound and its mixer (2026-11-30): a tab of their own.
                "volume" | "music" => "Sound",
                k if k.starts_with("mix_") => "Sound",
                "map" | "planet" | "own" | "plants" => "Planet",
                // The slime's rules as raw numbers (Panic 2, Wither 0.01):
                // a tuning tab, last before Keys and named for what it is
                // (polish review finding 11, 11-24: "The mould" third read
                // as the developer's console among the player's settings).
                "panic" | "wither" | "energy_flow" | "roam" | "surge" | "flinch" => TUNING_TAB,
                k if k.starts_with(slime_mould::build::switches::OPT_KEY) => "Experiments",
                _ => "Game",
            };
            opt.in_tab(tab)
        })
        .collect::<Vec<_>>();
    // Tabs come in the order of their first row: the tuning rows last.
    o.sort_by_key(|opt| opt.tab == TUNING_TAB);
    o
}

/// The Options tab of the slime's tuning numbers.
pub(super) const TUNING_TAB: &str = "Slime tuning";

/// The key card's rows (the start menu's Keys page; in play F1 shows the
/// HUD's own, built from the command card). In the squad game, its keys
/// only, under headings (a row with no words, `squadmode::squad_help`);
/// in the RTS round its own rows, then the squad mode's.
pub(super) fn key_card(squads: bool) -> Vec<(String, String)> {
    let rts: Vec<(String, String)> = [
        ("Left click / drag", "Select soldiers"),
        ("Right click", "Move; on a crystal, harvest it"),
        ("Shift + order", "Queue it after the current orders"),
        ("Ctrl + 1-9, 1-9", "Make a group, select it (twice: look)"),
        ("Wheel, middle drag", "Zoom, pan; arrows, the screen edge and WASD while paused pan"),
        ("A, click", "Attack-move; on the core, attack it"),
        ("S", "Stop"),
        ("G", "Harvest"),
        ("F, click", "Guard a spot, building or crystal: keep slime off it"),
        ("Z / X / C", "Hold fire, defend, free fire (the fire button cycles them)"),
        ("B", "Buy a soldier (or select your base)"),
        ("U, click", "Place a pump on a crystal (again on one: upgrade it)"),
        ("R", "Your base's rally point"),
        ("Q", "Build page: turret, pump, wall (V, drag), lure, siren, outpost"),
        ("Click a building", "With no soldier selected: select it (cancel, demolish, upgrade, switch)"),
        ("E", "Tools page: blast, det cord, mine"),
        ("H", "Next round loadout"),
        ("Shift+H", "Roll a test gun for the squad (rifle, carbine, long gun, scattergun in turn)"),
        ("Ctrl+H", "Roll test bullets for the squad, as many as its gun holds"),
        ("H (gun range)", "The armory: every gun, card and bullet, free"),
        ("P", "Pause"),
        ("Tab", "Four times faster, or back"),
        ("N", "Next map"),
        ("M", "Minimap"),
        ("F2", "Scent view: what the slime smells"),
        ("F9", "Drop a note in the play log: marks this moment and place"),
        ("O / K", "Sound; the slime's voice"),
        ("Space", "Look at the newest alert"),
        ("Esc", "Cancel placing, or the menu"),
        ("F1 or ?", "The key card"),
        ("Ctrl + / Ctrl -", "Bigger or smaller UI and text (saved)"),
    ]
    .iter()
    .map(|&(k, v)| (k.to_string(), v.to_string()))
    .collect();
    let k = |id: u32, key: KeyCode| squad_card_key(id, key).and_then(slime_mould::world::ui::key_name).unwrap_or_default();
    if squads {
        // The squad game's keys only, in groups (polish review finding
        // 11, 11-24): the RTS round's rows, its test guns, the next map
        // and the scent view are gone from the card it plays by; they
        // stay on the RTS round's own card below.
        let mut squad = squad_help();
        let at = |rows: &[(String, String)], head: &str| rows.iter().position(|r| r.0 == head && r.1.is_empty()).map_or(rows.len(), |i| i + 1);
        let fight = at(&squad, "Fighting");
        squad.insert(fight + 2, (format!("{}, {}, {}", k(ATTACK, KeyCode::KeyA), k(HARVEST, KeyCode::KeyG), k(GUARD, KeyCode::KeyF)), "On the card: attack-move, drain a crystal, guard".into()));
        // Each key by the name it is pressed by now (`world::keys`: moved
        // in Options' Change keys, the card names the new one).
        let n = |key: KeyCode| slime_mould::world::ui::key_name(key).unwrap_or_default();
        let more: Vec<(String, String)> = vec![
            ("Building and tools".into(), String::new()),
            (n(KeyCode::KeyQ), format!("Build page: turret, pump, wall ({}, drag), door, lure, siren", n(KeyCode::KeyV))),
            (n(KeyCode::KeyE), "Tools page: blast, det cord, mine, germ, sleep gas".into()),
            (n(KeyCode::KeyH), "Swap to the next loadout".into()),
            ("The game".into(), String::new()),
            (n(KeyCode::KeyP), "Pause".into()),
            ("Tab".into(), "Four times faster, or back".into()),
            (n(KeyCode::KeyM), "Minimap".into()),
            (format!("{} / {}", n(KeyCode::KeyO), n(KeyCode::KeyK)), "Sound; the slime's voice".into()),
            ("F9".into(), "Drop a note in the play log: marks this moment and place".into()),
            ("Esc".into(), "Cancel placing, or the menu".into()),
            ("F1 or ?".into(), "The key card".into()),
            ("Ctrl + / Ctrl -".into(), "Bigger or smaller UI and text (saved)".into()),
            // The gun range's own keys (the review, 2026-12-02: the card
            // did not list them), one line so the list keeps its pages.
            ("F5 / F8 / F6 / F7".into(), "Gun range: a 20 s Trial, or on 5 seeds; pin as A; a fresh box".into()),
        ];
        let tools = at(&more, "Building and tools");
        let mut more = more;
        more.insert(tools + 2, (format!("{}, {} (tools page)", k(T_MINE, KeyCode::KeyD), k(T_GAS, KeyCode::KeyS)), format!("Mine, sleep gas ({}, {} and {} steer)", n(KeyCode::KeyA), n(KeyCode::KeyS), n(KeyCode::KeyD))));
        squad.extend(more);
        squad
    } else {
        let mut squad = vec![("Squad mode".to_string(), "Options: Control, squads (or mode=squads)".to_string())];
        squad.extend(squad_help().into_iter().filter(|r| !r.1.is_empty()));
        squad.push((format!("{}, {}, {}", k(ATTACK, KeyCode::KeyA), k(HARVEST, KeyCode::KeyG), k(GUARD, KeyCode::KeyF)), "The card for the squad: attack-move, drain, guard".into()));
        squad.push((format!("{}, {} (tools page)", k(T_MINE, KeyCode::KeyD), k(T_GAS, KeyCode::KeyS)), "Mine, sleep gas (A, S and D steer)".into()));
        rts.into_iter().chain(squad).collect()
    }
}

/// **The keys Change keys can move** (Direction 11-24: "every squad
/// key"), as the game reads them, with what each does in the squad game.
/// The page shows the key pressed for each now (`world::keys`); a key the
/// squad game does not use is not listed, and moving a listed key onto one
/// leaves the old key doing nothing.
pub(super) fn bind_rows() -> Vec<(KeyCode, String)> {
    use super::squadmode::{CYCLE, FORMATION, HEAL_KEY, LOOSER, MERGE, SPLIT, TIGHTER};
    use KeyCode as K;
    let card = |id: u32, key: KeyCode| squad_card_key(id, key).unwrap_or(key);
    [
        (K::KeyW, "Steer up"),
        (K::KeyA, "Steer left"),
        (K::KeyS, "Steer down"),
        (K::KeyD, "Steer right"),
        (card(ATTACK, K::KeyA), "Attack-move (tools page: mine)"),
        (K::KeyG, "Drain a crystal (build page: door)"),
        (K::KeyF, "Guard (tools page: sleep gas)"),
        (K::KeyX, "Fire: defend or free fire"),
        (K::KeyZ, "Hold fire"),
        (HEAL_KEY, "Heal"),
        (super::squadmode::REPAIR_KEY, "Repair mode"),
        (K::KeyB, "Buy a soldier (tools page: blast)"),
        (K::KeyV, "Wall"),
        (K::KeyC, "Det cord (tools page)"),
        (K::KeyU, "Pump (build page)"),
        (K::KeyQ, "Build page"),
        (K::KeyE, "Tools page"),
        (FORMATION, "Formation page"),
        (TIGHTER, "Stand tighter"),
        (LOOSER, "Stand looser"),
        (CYCLE, "Next squad"),
        (SPLIT, "Split the squad"),
        (MERGE, "Combine squads"),
        (K::KeyH, "Next loadout"),
        (K::KeyP, "Pause"),
        (K::KeyM, "Minimap"),
        (K::KeyO, "Sound"),
        (K::KeyK, "The slime's voice"),
    ]
    .into_iter()
    .map(|(k, w)| (k, w.to_string()))
    .collect()
}

/// The menu for the command line's `base`.
pub(super) fn start_menu(base: &Args) -> StartMenu {
    let entries = missions()
        .into_iter()
        .map(|(stem, m)| {
            // Its map small in the note (second polish pass, 11-24).
            let dir = slime_mould::build::root().join("Reports/larder-maps-2026-11-11/maps");
            let glance = slime_mould::mould::map::Map::load(&dir, &m.map).ok().map(|mp| glance_from(&mp, 96));
            Entry { stem, detail: format!("{}{}", title_case(&m.map), m.tier.as_ref().map_or(String::new(), |t| format!(", {}", title_case(t)))), name: m.name, says: m.says, glance }
        })
        .collect();
    let mut menu = StartMenu::new(slime_mould::world::GAME_NAME, entries, options(base), key_card(base.squads));
    menu.edit_maps = true;
    menu.planets = true;
    menu.binds = bind_rows();
    menu.most_off = slime_mould::build::switches::MOST_OFF;
    // What the build holds, as a PC that has not played sees it (every
    // line new, nothing ticked): the window puts its own memory over it
    // when it opens the menu (`App::open_menu`). A film may show a PC
    // that has played by naming its settings file (`LARDER_SETTINGS`),
    // which is read here and never written: nothing in a film plays a
    // round or ticks a row.
    let seen = std::env::var_os("LARDER_SETTINGS").filter(|v| !v.is_empty()).map_or_else(Memory::unsaved, |p| Memory::load_from(std::path::Path::new(&p)));
    menu.build = Some(build_page(&seen));
    menu
}

/// **What the build says of itself**, for the menu (`start::BuildPage`),
/// as `memory` has it: which build this is, the last one played here, the
/// "what is new" list with the lines no round has been played on marked,
/// and the things to try with their ticks.
///
/// The new lines come first, and each part is the newest first by the
/// day a line was written. The file's own order is the order pull
/// requests merged in, which on 11-18 already had three lines of 11-17
/// under five of 11-18.
pub(super) fn build_page(memory: &Memory) -> BuildPage {
    let b = slime_mould::build::build();
    let mut lines: Vec<NewsLine> = news::news().iter().map(|n| NewsLine { date: n.date.into(), lane: n.lane.name().into(), sees: n.sees.into(), try_it: n.try_it.into(), new: memory.is_new(n) }).collect();
    lines.sort_by(|a, b| b.new.cmp(&a.new).then_with(|| b.date.cmp(&a.date)));
    let last = memory.last_build.as_ref().map(|(n, commit, date)| {
        let name = if *n > 0 { format!("build {n}") } else { format!("build {commit}") };
        if date.is_empty() { name } else { format!("{name}, {date}") }
    });
    BuildPage { name: b.short(), long: b.long(), last, news: lines, to_try: news::to_try().iter().map(|t| TryLine { text: t.text.into(), tried: memory.is_tried(t) }).collect() }
}

/// The round a run's level plays: the options over the command line, as a
/// mission takes them (the tier's own mould, not shape C; the engine keys
/// only where moved off their default), the control mode the options
/// pick, and the level's seed and walkers.
pub(super) fn run_args(base: &Args, menu: &StartMenu, r: &Run) -> Args {
    let mut a = round_args(base, true, menu, &StartEvent::Sandbox);
    let level = r.level();
    a.mission = None;
    a.map = None;
    a.own = false;
    a.seed = level.seed;
    // Shape C's walkers by the level (`run_walkers`); its keys go on in
    // `start`, under the tier's (`run_shape`).
    a.walkers = run_walkers(level.walkers);
    a.run = Some(r.clone());
    a
}

/// **What beats each slime** (Direction 11-24, "a counter for every
/// slime"; Squad checked each in paired one-minute films, PR #845,
/// `Reports/slime-counters-2026-11-24/`), for the landing card, the shop's
/// planet ahead and the pause card. The Sprawler's and the Trunk's own
/// lines already name theirs ("add a Torch to a gun", "Burn the
/// walls"); the Grudge has none yet. With #845 the shop before planets 4,
/// 5, 6 and 8 puts that bullet first, so the advice can be taken.
pub(super) fn beat_it(tier: Tier) -> Option<&'static str> {
    match tier {
        Tier::Drifter => Some("Guard each pump with a turret"),
        Tier::Dozer => Some("Bomb bullets throw its charge back"),
        Tier::Sporer => Some("Germ bullets rot it from within"),
        Tier::Sleeper => Some("Flare it awake, then Germ it"),
        // The Swarmer's Bomb cost the bot against its front (12-16,
        // `run::bring_shell`): no line till a counter beats it.
        Tier::Sprawler | Tier::Trunk | Tier::Swarmer | Tier::Grudge => None,
    }
}

/// **The offers that beat a slime** (the store review, 12-16, mock-up 2:
/// cards and turrets that answer the planet's Beat it line carry a mark):
/// the bullet the line names (`run::bring_shell`, the one the shop puts
/// first), the Sleeper's Germ too ("Flare it awake, then Germ it"), and a
/// turret before the Drifter ("Guard each pump with a turret"). Not the
/// Sprawler's Tinder (`run::bring`): alone it lays brush and kills
/// nothing until a fire runs along it, and the pinned line names the
/// Torch, so a mark on it would send a player to a dead buy. Offers only:
/// an owned card is already yours. The Grudge has no counter yet, so no
/// marks.
pub(super) fn counters(tier: Tier, face: Face, pick: Pick) -> bool {
    match (pick, face) {
        (Pick::Turret(_), _) => tier == Tier::Drifter,
        (Pick::Offer(_), Face::Card(c)) => {
            let shell = match c {
                rounds::Card::Ammo(a) => Some(a.shell),
                c => Shell::of(c),
            };
            shell.is_some_and(|x| run::bring_shell(tier) == Some(x) || (tier == Tier::Sleeper && x == Shell::Germ))
        }
        _ => false,
    }
}

/// The Upgrades tab's name (12-16; "Squad" until then).
pub(super) const UPGRADES: &str = "Upgrades";

/// An upgrade's part of the Upgrades tab (the store review's mock-up 5,
/// 12-16: ten tiles read as three short lists): what the squad hits with,
/// what keeps it alive, and what it earns or lands with. Empty for any
/// other key, which lays the tab out ungrouped
/// (`the_upgrades_all_have_a_part` keeps every key in one).
pub(super) fn item_part(key: &str) -> &'static str {
    match key {
        "strike" | "rate" | "range" => "Fight",
        "hp" | "fireproof" | "shield" | "shield_pulse" | "shield_push" => "Survive",
        "squad" | "bank" | "harvest" | "draw" => "Earn",
        _ => "",
    }
}

/// The planet ahead's slime and what beats it, pinned in the shop's pane
/// while an offer is picked (`Shop::pin`, 12-16). The Sprawler's and the
/// Trunk's own lines name their counter (`beat_it` leaves them out for
/// that); in the pin, with the briefing out of view, it is said again.
pub(super) fn pin_of(tier: Tier) -> Option<String> {
    match tier {
        Tier::Sprawler => Some("It fears fire: add a Torch to a gun that already hits hard.".into()),
        Tier::Trunk => Some("Burn its amber first: a Torch.".into()),
        t => beat_it(t).map(|b| format!("{} {b}.", slime_mould::world::ui::BEAT_IT)),
    }
}

/// The shop page's contents for run `r` (the gun range's armory when
/// `r` is the range's).
pub(super) fn shop_of(r: &Run) -> Shop {
    let l = r.level();
    let p = r.planet();
    // The planet ahead in short lines, one fact each (2026-11-27, the
    // owner: "planet text needs to be improved"). Until then two long
    // lines ran six facts together with semicolons, and measured the slime
    // against the first planet's ("0.4 times" on planet 2 read as a
    // smaller slime); now against the planet just won, as the star map's
    // cards do.
    let mut lines = Vec::new();
    if r.depth == run::PLANETS {
        lines.push("The slime's home world: beat it and the run is won.".to_string());
    }
    let pip = if r.range { String::new() } else { format!(", {}{}", r.node().pip.name(), if r.leg().heat { " with heat" } else { "" }) };
    let mut first = format!("A {} world{pip}.", p.biome.name());
    if r.depth >= 2 && !r.range {
        let mut before = r.clone();
        before.depth -= 1;
        first += &format!(" {}.", bigger_than(l.walkers, before.level().walkers, "The slime"));
    }
    lines.push(first);
    // What this tier does to you (`run::does_to_you`) is the pane's own
    // block above these lines since the planet's introduction (11-24).
    let does = run::does_to_you(l.tier).says;
    // How tough it is here (`run::blows`, 2026-11-26): the blows orange
    // slime takes and the highest level its crystals reach
    // (`run::level_max`), so the card says why the guns that cleared the
    // last planet take longer on this one.
    let b = run::blows(l.curve);
    let top = run::level_max(l.curve);
    if top > 0 {
        lines.push(format!("It takes {} hit{}. Its crystals reach level {top}: on a higher level the slime is darker, tougher and bites harder.", hits_words(b), if b < 1.05 { "" } else { "s" }));
    } else if b > 1.0 {
        lines.push(format!("It takes {} hits.", hits_words(b)));
    }
    // How often it surges here (`run::enemy_keys`), and its head start.
    let mut surge = format!("It surges as it feeds, at least every {:.0} s.", run::surge_secs(l.curve));
    if l.grow > 0.0 {
        surge += &format!(" It spreads for {:.0} s before you land.", l.grow);
    }
    lines.push(surge);
    // The level's speed star (`run::par`); the clock counts up (owner,
    // 2026-11-20), so there is no time limit to tell, only the star's.
    let par = l.mission.rules(Rules::default()).par;
    let secs = par.round() as u32;
    lines.push(format!("A star for winning under {}:{:02}.", secs / 60, secs % 60));
    // Its pay and contracts (the star map, 2026-11-26).
    if !r.range {
        let n = r.node();
        let mut deal = format!("A two-star win pays {} points.", r.pay(2));
        if !n.contracts.is_empty() {
            deal += &format!(" Bonus: {}.", n.contracts.iter().map(|&c| format!("{} (+{})", contract_words(c, par), c.pay(r.curve()))).collect::<Vec<_>>().join(", "));
        }
        lines.push(deal);
    }
    // The endless mode's pane (12-01): the waves, not a planet ahead.
    if r.endless {
        lines = endless_lines(r);
    }
    if r.range {
        lines = vec![
            "Everything is free. Put cards in the gun: the squad fires them left to right, over and over.".into(),
            format!("Guns and bullets are rolled as on planet {}; the buttons along the bottom roll them again, deeper or shallower", r.depth),
        ];
    }
    // The cards' words and colours as the HUD's loadout strip shows them,
    // with the run's own rules.
    let mut rules = Rules::default();
    r.rules(&mut rules);
    let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
    // The slots and budget of what the gun slots show: the squad's gun,
    // or the turrets' rack (`Run::rack`).
    let gun = r.armed_of(r.editing).unwrap_or_else(|| r.rack());
    let raw = r.shop();
    let picks: Vec<Pick> = raw.iter().map(|row| row.pick).collect();
    // The gun's cards in slot order, as the shop's gun row lists them (the
    // rows it marks in the gun), for the fused shots (owner, 11-24).
    let in_gun: Vec<rounds::Card> = raw.iter().filter(|row| row.on).filter_map(|row| if let Face::Card(c) = row.face { Some(c) } else { None }).collect();
    let (shots, plain_shot) = rounds::shots(&in_gun);
    let rows = raw
        .into_iter()
        .map(|row| {
            let after = dps_after(r, row.pick);
            let (group, area) = match row.group {
                // The range: its own rows on the left, the shelf by what a
                // card works on, then the bag.
                Group::Dev if r.range => (String::new(), ShopArea::Upgrades),
                // The gun slots' switch to the turrets' deck: a bottom-bar
                // button (`Pick::EditTurrets`).
                // The loadouts' buttons too (2026-11-19).
                // The loadouts' own rows on their row of cards over the
                // gun slots (2026-11-27), the rest on the bottom bar.
                _ if matches!(row.pick, Pick::Edit(_) | Pick::NewLoadout | Pick::Quick | Pick::QuickOf(_)) => (LOADOUT_ROW.to_string(), ShopArea::Upgrades),
                _ if matches!(row.pick, Pick::EditTurrets | Pick::TurretsUse | Pick::DevicesUse | Pick::SquadUses | Pick::Reroll | Pick::Hold) => (String::new(), ShopArea::Upgrades),
                // Every gun, turret and device owned on one tab, each with
                // the loadout it is in (2026-11-27).
                _ if !r.range && matches!(row.pick, Pick::Carry(_)) => (OWNED.to_string(), ShopArea::Guns),
                // Turrets on the Guns tab since 2026-11-28 (owner, 05:49Z:
                // "it should be in the gun section"), a table of their own
                // under the guns; owned ones on the Owned tab.
                _ if !r.range && matches!(row.pick, Pick::CarryTurret(_)) => (OWNED.to_string(), ShopArea::Turrets),
                _ if matches!(row.pick, Pick::Turret(_)) => ("Guns".to_string(), ShopArea::Turrets),
                // The armory's own turret heads its turrets' table (12-16:
                // it sat in the guns', its numbers against the rifle's).
                _ if r.range && matches!(row.pick, Pick::CarryTurret(_)) => ("Guns".to_string(), ShopArea::Turrets),
                _ if !r.range && matches!(row.pick, Pick::CarryBody(_)) => (OWNED.to_string(), ShopArea::Upgrades),
                Group::Cards if r.range => (range_shelf(&row).to_string(), ShopArea::Cards),
                // "Upgrades" (the store review, 12-16): "Squad" held the
                // bank's supply drop and more cards on offer too.
                Group::Squad | Group::Cards if matches!(row.face, Face::Item(_)) => (UPGRADES.to_string(), ShopArea::Upgrades),
                // Each a tab of the shop's counter (Shop B, 11-15).
                Group::Build | Group::Tools | Group::Relics | Group::Dev => (row.group.name().to_string(), ShopArea::Upgrades),
                Group::Guns => ("Guns".to_string(), ShopArea::Guns),
                _ => (if row.price.is_empty() { BAG } else { "Cards" }.to_string(), ShopArea::Cards),
            };
            let mut s = ShopRow::new(&group, area, Icon::Upgrade, &row.name);
            (s.about, s.price, s.state, s.ready, s.on) = (row.about.clone(), row.price, row.state, row.ready, row.on);
            (s.dps, s.no_room) = (after.map(|a| a.0.dps), after.is_some_and(|a| a.1));
            // A turret design's own estimate (the review of 11-28: the
            // turrets' table had no DPS to weigh against the guns'): one
            // turret of it, with the cards of the loadout it is in; one
            // for sale goes into a loadout of its own, so none.
            let design = match row.pick {
                Pick::Turret(i) => r.turret_offers.get(i).map(|t| (*t, Vec::new())),
                Pick::CarryTurret(i) => r.turrets.get(i).map(|t| (*t, r.loadouts.iter().position(|l| l.turret == Some(i)).map_or(Vec::new(), |j| r.cards_of(j)))),
                _ => None,
            };
            if let Some((t, cards)) = design {
                s.dps = Some(slime_mould::mould::dps::turret_pair(&t, &cards, &rules, &rr, r.depth));
            }
            s.stats = after.map_or(Vec::new(), |a| profile_bars(&a.0));
            if !r.range && (r.endless || !r.field) && counters(l.tier, row.face, row.pick) {
                s.counter = Some(format!("vs the {}", draw::capital(l.tier.name())));
            }
            match row.face {
                Face::Item(key) => {
                    s.icon = item_icon(key);
                    if group == UPGRADES {
                        s.part = item_part(key).to_string();
                    }
                    let max = run::ITEMS.iter().find(|i| i.key == key).map_or(1, |i| i.max);
                    s.level = (r.level_of(key), max);
                    s.bars = item_bars(key, s.level.0);
                    // A device body (gun step E3, 11-24): its kind as the
                    // name and its four rolls as bars, as a gun's are
                    // (second polish pass, Direction 08:41Z: the rolls
                    // were packed into a title the card cut off). An
                    // offer of a kind the run owns shows each roll as the
                    // owned one's and then its own.
                    let body = match row.pick {
                        Pick::Body(i) => r.body_offers.get(i).map(|b| (b, r.body_of(b.kind).and_then(|j| r.bodies.get(j)))),
                        Pick::CarryBody(i) => r.bodies.get(i).map(|b| (b, None)),
                        _ => None,
                    };
                    // A body's autocast switch reads as a switch, lit when
                    // on: as its tool's unlock (level 1 of 1) it wore the
                    // owned tick beside "autocast: off" (Look, 11-24).
                    // A relic's line opened "A relic, rare: For the rest of
                    // the run" (Look, 11-24): the tab says Relics, the card
                    // says what it does, rare last.
                    if row.group == Group::Relics {
                        s.about = format!("{} Rare: one relic a shop.", draw::capital(s.about.trim_start_matches("A relic, rare: ")));
                    }
                    if matches!(row.pick, Pick::BodyAuto(_)) {
                        s.level = (0, 0);
                        s.bars = Vec::new();
                    }
                    // A turret design by its family, its numbers as bars
                    // (2026-11-27; owned and for sale since 11-28), as a
                    // gun's are.
                    let design = match row.pick {
                        Pick::CarryTurret(i) => r.turrets.get(i),
                        Pick::Turret(i) => r.turret_offers.get(i),
                        _ => None,
                    };
                    if let Some(t) = design {
                        s.name = t.family.name().to_string();
                        s.level = (0, 0);
                        s.bars = turret_bars(t);
                    }
                    if let Some((b, mine)) = body {
                        s.name = b.kind.name().to_string();
                        s.level = (0, 0);
                        s.bars = body_bars(b, mine);
                        // ("laid along a drag; ..." followed the title.)
                        s.about = draw::capital(&s.about);
                    }
                }
                Face::Card(c) => {
                    let (icon, kind, words) = draw::card_face(c, &rr, &rules);
                    s.icon = icon;
                    s.tint = kind.colour(draw::payload_colour(c));
                    s.cost = c.cost();
                    s.role = draw::card_role(c);
                    // Its kind and words, the run's note after them (too
                    // big for the gun), its budget last (owner 11-15
                    // 02:57Z: the cards' text "should be simplified").
                    s.about = format!("{} Budget {}.", row.about.replacen(c.about(), &draw::card_words(c, kind, &words), 1), c.cost());
                    if let rounds::Card::Ammo(a) = c {
                        // A rolled bullet: its set as a badge, its rolls
                        // as bars (the owner, 2026-11-22: "more of visual
                        // representation of damage speed, range").
                        s.badge = Some(draw::ammo_icon(a.set));
                        s.bars = ammo_bars(&a);
                        // The range's shelf holds one of each shape and
                        // payload: a grid of them, so its tiles need no
                        // names (all three menu researchers, 11-15).
                        if r.range {
                            let set = Set::ALL.iter().position(|&x| x == a.set).unwrap_or(0) as u8;
                            let shell = Shell::ALL.iter().position(|&x| x == a.shell).unwrap_or(0) as u8;
                            let payload = if a.shell == Shell::Plain { "Bullet".to_string() } else { draw::capital(a.shell.key()) };
                            s.cell = Some(((set, draw::capital(a.set.key())), (shell, payload)));
                        }
                    }
                }
                Face::Gun(g) => {
                    s.icon = draw::gun_icon(g.kind);
                    // No gun is labelled lucky (owner 18:18Z).
                    s.tint = theme::TEXT;
                    s.bars = gun_bars(&g);
                    s.about = format!("{} {}", g.kind.about(), row.about);
                }
                Face::Dev => {
                    s.icon = match row.pick {
                        Pick::DevDepth(1) => Icon::Upgrade,
                        Pick::DevDepth(_) => Icon::Hold,
                        Pick::EmptyGun => Icon::Close,
                        Pick::EmptyBag => Icon::Stop,
                        _ => Icon::Fast,
                    }
                }
            }
            s
        })
        .collect();
    let row_of = |p: Pick| picks.iter().position(|&x| x == p);
    let loadouts = if r.range { Vec::new() } else { loadout_cards(r, &row_of) };
    Shop {
        loadouts,
        new_loadout: row_of(Pick::NewLoadout),
        heading: if r.from_shop {
            "The gun range: your gear and the shop's offers, free to try".into()
        } else if r.range {
            "The gun range".into()
        } else if r.endless {
            format!("Endless: {} wave{} held", r.waves_held, if r.waves_held == 1 { "" } else { "s" })
        } else {
            format!("{} next: {}", l.mission.name, l.mission.says)
        },
        lines,
        purse: if r.range { "Free".into() } else { format!("{} points", r.points) },
        rows,
        slots: gun.slots,
        budget: (slime_mould::mould::rounds::cost(&r.gun()), gun.budget),
        range: r.range,
        from_shop: r.from_shop,
        // A run's shop between planets opens the range on its offers; not
        // the loadout panel on a planet, nor the endless mode's.
        to_range: !r.range && !r.endless && !r.field && !r.over,
        turrets: r.editing_turrets(),
        bench: {
            let gun = r.gun_of(r.editing).map_or_else(|| "no gun: the turrets' rack, a squad fires the plain rifle".to_string(), |g| draw::capital(&g.title()));
            format!("{}  ·  {gun}", r.loadout_name(r.editing))
        },
        field: r.field,
        glance: (!r.range && !r.endless).then(|| glance_of(r.seed, r.depth)),
        pane: r.endless.then(|| "THE NEXT WAVE".to_string()),
        dps: dps_of(r).map(|p| p.dps),
        turret_base: turret_base(r),
        stats: dps_of(r).map_or(Vec::new(), |p| profile_bars(&p)),
        run: (!r.range && !r.endless).then(|| run_view(r)),
        slime: (!r.range && !does.is_empty()).then(|| (title_case(l.tier.name()), does.to_string())),
        beat: beat_it(l.tier).filter(|_| !r.range).map(str::to_string),
        // The Endless store too (12-16: one shop on every page; its slime
        // is the next wave's), not the loadout panel on a planet.
        pin: (!r.range && (r.endless || !r.field)).then(|| pin_of(l.tier).map(|p| (title_case(l.tier.name()), p))).flatten(),
        pick_one: r.sale == Some(run::Sale::Pick),
        twist: r.planet_line(),
        shots: shots
            .into_iter()
            .map(|t| match t {
                rounds::Shot::Fired(n) => ShotTag::Fired(n),
                rounds::Shot::Every => ShotTag::Every,
                rounds::Shot::Idle => ShotTag::Idle,
            })
            .collect(),
        plain_shot,
        was: None,
        // Filled in each frame by the hidden test fight (`testfight.rs`).
        test: None,
        test_was: None,
        trial: None,
    }
}

/// The run's first turret, by name, and its near / far DPS with the cards
/// of the loadout it is in (`Shop::turret_base`).
fn turret_base(r: &Run) -> Option<(String, slime_mould::mould::dps::Dps)> {
    let t = r.turrets.first()?;
    let cards = r.loadouts.iter().position(|l| l.turret == Some(0)).map_or(Vec::new(), |j| r.cards_of(j));
    let mut rules = Rules::default();
    r.rules(&mut rules);
    let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
    Some((t.title(), slime_mould::mould::dps::turret_pair(t, &cards, &rules, &rr, r.depth)))
}

/// The cards on the shelf tried on (the owner, 2026-11-28 08:37Z: "if you
/// click a bullet, it shows up in my gun if there is room or bag and then
/// you can add it to the gun as if you own it to see how it changes the
/// DPS"): `run` is a copy of the run with them in (`Run::try_on`), which
/// the shop shows and its own cards' moves change. It is never saved or
/// landed: a buy makes the copy, the other tried cards taken out, the
/// run (`Run::keep_trial`); anything else takes them all back out of the
/// copy, keeping those moves (`Run::untry`), and makes that the run.
///
/// Several at once since 12-05 (the owner, 06:25Z: "When trying to test
/// out multiple items, it auto buys the earlier one or something. When
/// you are testing out multiple there should be a buy all button"): a
/// second card picked joins the first instead of replacing it, a shelf
/// card dragged onto the gun is tried there instead of bought (that drop
/// was the buy he met), and the pane buys one, puts one back, or buys
/// them all.
pub(super) struct Trial {
    /// The offers on trial, in the order tried: each offer's number and
    /// its card.
    on: Vec<(usize, rounds::Card)>,
    pub(super) run: Run,
    /// The player's own cards a tried card was dropped over
    /// (`Run::swap_in`), each with its slot and the tried card that took
    /// it: put back when that card's trial ends, so trying a card on a
    /// full gun leaves the gun as it was.
    out: Vec<(rounds::Card, usize, rounds::Card)>,
}

impl Trial {
    /// The run with the cards on (the hidden test fight's, `testfight.rs`).
    pub(super) fn run(&self) -> &Run {
        &self.run
    }

    /// Offer `k` is on trial.
    fn has(&self, k: usize) -> bool {
        self.on.iter().any(|o| o.0 == k)
    }

    /// The offers on trial, by number.
    #[cfg(test)]
    pub(super) fn offers(&self) -> Vec<usize> {
        self.on.iter().map(|o| o.0).collect()
    }
}

/// `copy` with the tried cards `on` taken back out and the cards they had
/// been dropped over (`out`) back in their slots, every other move kept;
/// `real` is the run the trial started from (`Run::untry` reckons by it).
fn untried(copy: &Run, real: &Run, on: &[(usize, rounds::Card)], out: &[(rounds::Card, usize, rounds::Card)]) -> Run {
    let mut r = copy.clone();
    for &(_, c) in on.iter().rev() {
        r.untry(c, real.in_gun(c));
    }
    for &(c, slot, by) in out.iter().rev() {
        if !on.iter().any(|o| o.1 == by) {
            continue;
        }
        if let Some(i) = r.cards.iter().rposition(|o| o.0 == c && !o.1) {
            r.pick(Pick::Move(i, slot));
        }
    }
    r
}

/// The shop page for run `r`, with the cards tried on if there are any:
/// the slots show the gun with them; the shelf's chips and the pane still
/// measure against the gun as it is (`Shop::was`), the tried cards' own
/// chips say what the gun does with them all, and `Shop::trial` sums
/// them for the pane's Buy all.
pub(super) fn shop_with(r: &Run, trial: Option<&Trial>) -> Shop {
    let Some(t) = trial else { return shop_of(r) };
    let real = shop_of(r);
    let mut shop = shop_of(&t.run);
    let picks: Vec<Pick> = t.run.shop().iter().map(|x| x.pick).collect();
    // The copy has a card more for each tried, so its rows after the
    // cards sit that many later than the run's.
    let m = t.on.len();
    let first = picks.iter().position(|p| matches!(p, Pick::Card(_)));
    let n = picks.iter().filter(|p| matches!(p, Pick::Card(_))).count();
    let mine: Vec<usize> = t.on.iter().filter_map(|&(_, c)| t.run.trial_at(c, r.in_gun(c))).collect();
    for (i, row) in shop.rows.iter_mut().enumerate() {
        match picks.get(i) {
            Some(&Pick::Card(ci)) => row.trying = mine.contains(&ci),
            // A card on trial shows what it does on its own, as every
            // other card on the shelf does: the run's offers come before
            // its cards, so the real shop's row is this one. The bench and
            // the pane show the gun with all of them (the store review,
            // 2026-12-16: with two on trial each tile showed the pair's
            // change, so Pierce beside Needle torch claimed Needle torch's
            // speed and aim, +14 / +33 DPS on both tiles).
            Some(&Pick::Offer(k)) if t.has(k) => {
                if let Some(o) = real.rows.get(i) {
                    (row.dps, row.no_room, row.stats) = (o.dps, o.no_room, o.stats.clone());
                }
                row.trying = true;
            }
            _ => {
                let j = match first {
                    Some(f) if i >= f + n => i - m,
                    _ => i,
                };
                if let Some(o) = real.rows.get(j) {
                    (row.dps, row.no_room, row.stats) = (o.dps, o.no_room, o.stats.clone());
                }
            }
        }
    }
    shop.was = Some((real.dps, real.stats));
    let free = r.range || r.sale == Some(run::Sale::Pick);
    let sum: u32 = if free { 0 } else { t.on.iter().map(|&(_, c)| run::card_price(c)).sum() };
    shop.trial = Some(slime_mould::world::start::TrialBuy { count: m, price: if free { String::new() } else { sum.to_string() }, ready: free || sum <= r.points });
    shop
}

/// **The run's star map as the Stars page draws it** (2026-11-26,
/// `mould::route`): every planet of every step, its pips and lanes, and
/// for each one the route can reach next, what its card tells.
///
/// The card's words (2026-11-27, the owner: "the planet path selection
/// map needs to be improved and planet text needs to be improved"): the
/// slime's size against the planet just won (it said "0.4 times the first
/// planet's", which read as a smaller slime on a later planet and named a
/// planet nobody remembers), the blows it takes, the map's size, and a
/// speed contract as a time on the clock ("Win in 60% of the star's time"
/// asked for sums).
pub(super) fn star_view(r: &Run) -> slime_mould::world::start::StarView {
    use slime_mould::mould::run::{self, Leg};
    use slime_mould::world::start::{StarNode, StarView};
    let map = r.star_map();
    let open: Vec<u8> = if r.choosing() { r.choices().iter().map(|n| n.k).collect() } else { Vec::new() };
    let steps: Vec<Vec<StarNode>> = map
        .steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let d = i as u32 + 1;
            step.iter()
                .map(|n| {
                    let taken = r.route.get(i).is_some_and(|l| l.k == n.k);
                    let here = d == r.depth && open.contains(&n.k);
                    // The planet as the run would land on it: the route so
                    // far, then this node.
                    let mut at = r.clone();
                    at.depth = d;
                    at.route.resize(i, Leg::default());
                    at.route.push(Leg { k: n.k, heat: false });
                    let (l, p) = (at.level(), at.planet());
                    let mut hot = at.clone();
                    hot.route[i].heat = true;
                    let e = at.curve();
                    let par = l.mission.rules(Rules::default()).par;
                    StarNode {
                        k: n.k,
                        lane: n.lane,
                        pips: n.pip.count(),
                        to: n.to.clone(),
                        name: p.name,
                        slime: title_case(l.tier.name()),
                        biome: p.biome.name().to_string(),
                        twist: at.planet_line(),
                        rescue: n.contracts.contains(&slime_mould::mould::route::Contract::Rescue),
                        size: l.walkers,
                        hits: run::blows(e),
                        level_top: run::level_max(e),
                        top_hits: run::blows_at_level(e, run::level_max(e)),
                        area: (p.size.0 * p.size.1) as f32,
                        pay: at.pay(2),
                        heat_pay: hot.pay(2),
                        about: n.pip.about().to_string(),
                        contracts: n.contracts.iter().map(|&c| (contract_words(c, par), c.pay(e))).collect(),
                        taken: taken && (d < r.depth || !r.choosing()),
                        open: here,
                        stars: if taken { r.stars.get(i).copied() } else { None },
                    }
                })
                .collect()
        })
        .collect();
    // The planet just won, which the cards measure the next against.
    let last = (r.depth >= 2).then(|| r.route.get(r.depth as usize - 2).and_then(|l| steps.get(r.depth as usize - 2)?.iter().find(|n| n.k == l.k))).flatten();
    let heading = format!("Choose planet {} of {}", r.depth, run::PLANETS);
    let heat_says = format!("Slime +{:.0}%, raids sooner, pays x{:.1}", (run::HEAT_WALKERS - 1.0) * 100.0, run::HEAT_PAY_X10 as f32 / 10.0);
    StarView {
        at: r.depth,
        heading,
        tally: r.line(),
        purse: format!("{} points", r.points),
        heat_says,
        last_size: last.map(|n| n.size),
        last_area: last.map(|n| n.area),
        steps,
    }
}

/// A contract's words where its planet's speed star is `par` seconds: the
/// quick one as a time on the planet's clock, which counts up.
pub(super) fn contract_words(c: slime_mould::mould::route::Contract, par: f32) -> String {
    match c {
        slime_mould::mould::route::Contract::Quick(p) if par > 0.0 => {
            let t = (par * p as f32 / 100.0).round() as u32;
            format!("Win before {}:{:02}", t / 60, t % 60)
        }
        _ => c.name(),
    }
}

/// "2" or "2-3": the blows a bit of slime takes (`run::blows`).
pub(super) fn hits_words(b: f32) -> String {
    if b.fract() < 0.05 || b.fract() > 0.95 {
        format!("{:.0}", b.round())
    } else {
        format!("{:.0}-{:.0}", b.floor(), b.ceil())
    }
}

/// "Its slime is 30% bigger than the last planet's": a size against the
/// planet just won, in words (within 5% is "about the same").
pub(super) fn bigger_than(now: f32, last: f32, what: &str) -> String {
    let f = now / last.max(1e-3);
    if (f - 1.0).abs() < 0.05 {
        format!("{what} is about the last planet's size")
    } else if f >= 1.95 {
        format!("{what} is {f:.1} times the last planet's")
    } else if f > 1.0 {
        format!("{what} is {:.0}% bigger than the last planet's", (f - 1.0) * 100.0)
    } else {
        format!("{what} is {:.0}% smaller than the last planet's", (1.0 - f) * 100.0)
    }
}

/// The run as the menu's caption, the shop's strip and the end of a run
/// show it (`start::RunView`, Look D, 11-24): each planet's name and
/// slime, the stars won, where it stands.
pub(super) fn run_view(r: &Run) -> slime_mould::world::start::RunView {
    use slime_mould::mould::run;
    use slime_mould::world::start::{RunStop, RunView};
    let n = run::PLANETS.max(r.depth);
    let stops = (1..=n)
        .map(|d| {
            let mut at = r.clone();
            at.depth = d;
            let stars = r.stars.get(d as usize - 1).copied();
            RunStop { name: at.planet().name, slime: title_case(at.level().tier.name()), stars, here: d == r.depth && stars.is_none(), lost: r.over && !r.victory() && d == r.depth }
        })
        .collect();
    RunView { stops, depth: r.depth, points: r.points, played: (r.played > 0.0).then_some(r.played), over: r.over, won: r.victory(), mid: false }
}

/// The estimated damage a second of the gun the shop's slots show
/// (`mould::dps`): its gun as armed (the turrets' rack for a loadout with
/// none), its cards, the run's rules.
fn dps_of(r: &Run) -> Option<Profile> {
    profile_with(r, &r.gun())
}

/// The gun the shop's slots show, as armed, fired with `cards`
/// (`mould::dps::profile`).
fn profile_with(r: &Run, cards: &[rounds::Card]) -> Option<Profile> {
    let gun = r.armed_of(r.editing).unwrap_or_else(|| r.rack());
    let mut rules = Rules::default();
    r.rules(&mut rules);
    let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
    // The dials fitted for the planet the shop's picks are for (12-01).
    let mut p = slime_mould::mould::dps::profile(&gun, cards, &rules, &rr, r.depth);
    // A turret design's loadout (11-28): its damage a second and its rate
    // as the design fires them (`dps::turret_estimate`), so the slots'
    // "est. DPS a turret" agrees with the turrets' table (it read the
    // rifle's: a Mortar 8.6 over a table's 3.2). Its reach as it fires.
    if let Some(t) = r.loadouts.get(r.editing).and_then(|l| l.turret).and_then(|i| r.turrets.get(i)) {
        // A turret stands; near and far since 12-12 (`dps::turret_pair`).
        let d = slime_mould::mould::dps::turret_estimate(t, cards, &rules, &rr, r.depth);
        p.dps = slime_mould::mould::dps::turret_pair(t, cards, &rules, &rr, r.depth);
        p.rate = slime_mould::mould::dps::turret_rate(t, cards, &rules);
        p.damage = d / p.rate.max(1e-3);
        p.range = t.numbers().0 * (1.0 + rules.range_card * cards.iter().filter(|&&c| c == rounds::Card::Range).count() as f32);
    }
    Some(p)
}

/// A gun's stats as the shop's bars (the owner, 2026-11-22 08:53Z: "make
/// visual for speed range, etc"): damage a shot, fire rate, range, bullet
/// speed and aim, each on a log scale from a quarter to four times the
/// starting rifle's, which sits in the middle (damage to sixteen times), so a card's bar and the
/// tick of the gun without it share one scale. Aim is the spread turned
/// over, so a longer bar is better on every row.
/// A spread (dish cells at the target) as the store writes aim: how much
/// tighter than the rifle's, "x1.0" for the rifle, "x1.7" for the long
/// gun, "x0.1" for a scattergun. Higher is better everywhere, as on a
/// bullet card's Aim (`ammo_bars`). Until the store review (2026-12-16)
/// guns and turrets wrote the spread itself, where lower is better, so a
/// scattergun's "Aim 4.2" read as good aim beside a Needle's "Aim x1.8".
fn aim_text(spread: f32) -> String {
    let x = guns::RIFLE_SPREAD / spread.max(1e-3);
    if x < 0.95 { format!("x{x:.2}").trim_end_matches('0').to_string() } else { format!("x{x:.1}") }
}

fn profile_bars(p: &Profile) -> Vec<(String, f32, String)> {
    let bar = |x: f32| (0.5 + x.max(1e-3).ln() / 16f32.ln()).clamp(0.04, 1.0);
    let rules = Rules::default();
    vec![
        // Damage on a longer scale, a quarter to sixteen times the rifle's
        // (the rifle a third of the way): a scattergun's shot is 58 and a
        // pierce on it 144, both past four times.
        // "Shot damage", not "Damage" (the store review, 2026-12-16): a
        // bullet card's own row is its one hit, this the whole shot's,
        // and side by side both read "Damage" (Needle 6 beside Pierce
        // "99 -> 197").
        ("Shot damage".to_string(), ((p.damage / 10.0 * 4.0).max(1e-3).ln() / 64f32.ln()).clamp(0.04, 1.0), format!("{:.0}", p.damage)),
        ("Fire rate".to_string(), bar(p.rate / (1.0 / rules.shot_every.max(1e-3))), format!("{:.1}/s", p.rate)),
        ("Range".to_string(), bar(p.range / rules.range.max(1e-3)), format!("{:.0}", p.range)),
        ("Speed".to_string(), bar(p.speed / rules.bullet_speed.max(1e-3)), format!("{:.0}", p.speed)),
        ("Aim".to_string(), bar(guns::RIFLE_SPREAD / p.spread.max(1e-3)), aim_text(p.spread)),
    ]
}

/// That estimate once `pick` is made, on a copy of the run with the points
/// to make it (so an offer too dear shows what it would do), and whether
/// it is only what it would be with room: a card that would go to the bag
/// (the gun's slots or budget full) is reckoned in the gun anyway, where
/// the game puts cards (`hypothetical`), so a full gun still shows what a
/// card is worth. None for a pick that changes no gun, or that the run
/// refuses.
fn dps_after(r: &Run, pick: Pick) -> Option<(Profile, bool)> {
    let card = match pick {
        Pick::Offer(i) => r.offers.get(i).copied(),
        Pick::Card(i) => r.cards.get(i).filter(|c| !c.1).map(|c| c.0),
        Pick::Gun(_) | Pick::Carry(_) => None,
        Pick::Item(i) if matches!(run::ITEMS.get(i).map(|x| x.key), Some("strike" | "rate")) => None,
        _ => return None,
    };
    let mut t = r.clone();
    t.points = t.points.max(1_000_000);
    let done = t.pick(pick);
    match card {
        // A card meant for the gun that did not go in.
        Some(c) if !done || t.gun().len() <= r.gun().len() => Some((hypothetical(r, c)?, true)),
        _ if !done => None,
        _ => Some((dps_of(&t)?, false)),
    }
}

/// The estimate with card `c` in the gun past its slots and budget, where
/// `Run::put_in` would put it: after the cards of its rank, before the
/// first of a later one (flight cards, then modifiers and triggers, then
/// bullets).
fn hypothetical(r: &Run, c: rounds::Card) -> Option<Profile> {
    use rounds::Kind as K;
    let rank = |c: rounds::Card| match c.kind() {
        K::Flight => 0,
        K::Modifier | K::Trigger => 1,
        K::Payload => 2,
    };
    let mut cards = r.gun();
    let at = cards.iter().position(|&o| rank(o) > rank(c)).unwrap_or(cards.len());
    cards.insert(at, c);
    profile_with(r, &cards)
}

/// A rolled bullet's numbers as bars against a standard bullet's: each on
/// a log scale from a quarter to four times (`bullets::MULT_MIN`, `MAX`),
/// a standard bullet's at the middle. Spread reads as Aim, so a longer bar
/// is better on every row.
fn ammo_bars(a: &slime_mould::mould::bullets::Ammo) -> Vec<(String, f32, String)> {
    use slime_mould::mould::bullets::DAMAGE;
    let bar = |x: f32| (0.5 + x.max(1e-3).ln() / 16f32.ln()).clamp(0.04, 1.0);
    let times = |x: f32| format!("x{x:.1}");
    vec![
        ("Hit damage".to_string(), bar(a.damage() / DAMAGE), format!("{:.0}", a.damage())),
        ("Speed".to_string(), bar(a.speed()), times(a.speed())),
        ("Range".to_string(), bar(a.range()), times(a.range())),
        ("Aim".to_string(), bar(1.0 / a.spread().max(1e-3)), times(1.0 / a.spread().max(1e-3))),
    ]
    .into_iter()
    // How long its crater, burn, lure or status holds (gun step F's
    // threshold roll, `Ammo::lasts`), for the payloads that last.
    .chain(a.shell.lasting().then(|| ("Lasts".to_string(), bar(a.lasts()), times(a.lasts()))))
    .collect()
}

/// The endless mode's shop pane: the next wave, how the store comes, what
/// a wave pays, and the cards' depth (`Run::roll_depth`).
fn endless_lines(r: &Run) -> Vec<String> {
    use slime_mould::mould::larder_world::{EndlessRules, STORE_EVERY, WAVE_PAY};
    let e = EndlessRules::default();
    let next = r.waves_held + 1;
    let mut lines = vec![format!(
        "Wave {next} is {:.0}% of the slime, each of its marchers taking {} hit{}.",
        100.0 * e.size_at(next),
        e.armour_at(next) + 1,
        if e.armour_at(next) == 0 { "" } else { "s" }
    )];
    lines.push(format!(
        "The nests refill it to {:.0}% of its landing size (as far as the map holds), however much you killed.",
        100.0 * (1.0 + e.grow * r.waves_held as f32)
    ));
    let every = e.every.round() as u32;
    lines.push(format!(
        "A wave comes every {}:{:02}, whatever is left of the last; kill {:.0}% of it and you have a break until the next.",
        every / 60,
        every % 60,
        100.0 * e.clear
    ));
    lines.push("In a break, N or a click on the wave's pill calls the next early, for the food the wait would have made and a point per 2 seconds.".into());
    let to_store = STORE_EVERY - r.waves_held % STORE_EVERY;
    lines.push(if r.sale == Some(run::Sale::Store) { format!("The store opens every {STORE_EVERY} waves; this is it.") } else { format!("The store opens after wave {}.", r.waves_held + to_store) });
    lines.push(format!("Each wave held pays {WAVE_PAY} points; the starfall your squad picks up pays too."));
    lines.push(format!("Cards are drawn as on planet {}, a planet deeper every {} waves.", r.roll_depth(), run::ENDLESS_WAVES_DEEPER));
    lines.push("The game ends when the beacon falls.".into());
    lines
}

/// The planet ahead drawn small for the shop's pane (`start::Glance`),
/// from the map the level generator makes for the run's seed and depth.
/// Kept for the last planet asked, since the shop is rebuilt after every
/// buy and a map takes a moment to make.
fn glance_of(seed: u64, depth: u32) -> Glance {
    thread_local! {
        static LAST: std::cell::RefCell<Option<((u64, u32), Glance)>> = const { std::cell::RefCell::new(None) };
    }
    if let Some(g) = LAST.with(|l| l.borrow().as_ref().filter(|(k, _)| *k == (seed, depth)).map(|(_, g)| g.clone())) {
        return g;
    }
    let m = slime_mould::mould::levelgen::level(seed, depth);
    // 96 across (64 until 11-24; the pane blends between cells too).
    let g = glance_from(&m, 96);
    LAST.with(|l| *l.borrow_mut() = Some(((seed, depth), g.clone())));
    g
}

/// `m` as a glance `across` cells wide: each cell the mean colour of the
/// map cells under it, rock, deep and shallow water and the soils in the
/// game's own dark values, so the shapes read as the planet will.
pub(super) fn glance_from(m: &Map, across: usize) -> Glance {
    use slime_mould::mould::{big, map};
    let w = across.min(m.w).max(1);
    let h = ((w * m.h) as f32 / m.w as f32).round().max(1.0) as usize;
    let colour = |g: u8| -> [f32; 3] {
        let soil = g >> 4;
        if g & map::G_ROCK != 0 {
            [92.0, 88.0, 82.0]
        } else if soil == big::SOIL_DEEP {
            [22.0, 40.0, 66.0]
        } else if soil == big::SOIL_BRIDGE {
            [104.0, 86.0, 60.0]
        } else if g & map::G_WET != 0 {
            [34.0, 58.0, 74.0]
        } else {
            match soil {
                big::SOIL_SAND => [74.0, 68.0, 52.0],
                big::SOIL_CLAY => [66.0, 54.0, 44.0],
                big::SOIL_BARREN => [70.0, 68.0, 62.0],
                _ => [44.0, 52.0, 40.0],
            }
        }
    };
    let mut cells = Vec::with_capacity(w * h);
    for j in 0..h {
        for i in 0..w {
            let (x0, x1) = (i * m.w / w, ((i + 1) * m.w / w).max(i * m.w / w + 1));
            let (y0, y1) = (j * m.h / h, ((j + 1) * m.h / h).max(j * m.h / h + 1));
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            // Every second map cell each way: the mean is as good, at a
            // quarter of the reads.
            for y in (y0..y1.min(m.h)).step_by(2) {
                for x in (x0..x1.min(m.w)).step_by(2) {
                    let c = colour(m.ground[y * m.w + x]);
                    for k in 0..3 {
                        sum[k] += c[k];
                    }
                    n += 1.0;
                }
            }
            let n = f32::max(n, 1.0);
            // A little under the game's values: the pane is darker than
            // the world, and the marks on it must stand out.
            let k = 0.8 / n;
            cells.push([(sum[0] * k) as u8, (sum[1] * k) as u8, (sum[2] * k) as u8, 255]);
        }
    }
    let (mw, mh) = (m.w as f32, m.h as f32);
    Glance {
        w,
        h,
        cells,
        crystals: m.items.crystals.iter().map(|c| (c.x / mw, c.y / mh, c.r / mw)).collect(),
        moulds: m.items.moulds.iter().map(|&(x, y)| (x / mw, y / mh)).collect(),
        landing: m.items.landing.map(|(x, y)| (x / mw, y / mh)),
    }
}

/// The range's heading for a card row: the shelf's by what the card
/// works on, or the bag.
fn range_shelf(row: &run::Row) -> &'static str {
    match (row.pick, &row.face) {
        // The shove cards their own shelf (2026-11-16): with them on the
        // next bullet's, that tab took two pages at 200% on 1080 lines.
        // With the trails since 11-17 (below).
        (Pick::Offer(_), Face::Card(rounds::Card::Heave | rounds::Card::Pull)) => "Trails and shoves",
        // The dart (2026-11-24) moves the slime too: on the special
        // bullets' tab it took two pages at 200% on 1080 lines.
        (Pick::Offer(_), Face::Card(rounds::Card::Ammo(a))) if a.shell == rounds::Shell::Dart => "Trails and shoves",
        // The Mind bullets too (2026-11-16): three more rows of the
        // bullets' grid put that tab on three pages at 200% on 1080 lines.
        // The readers (Shatter, Detonate) share it: their own tab would
        // have been the armory's seventh for two rows; so do the flare and
        // the torch (2026-11-17), the route and element families' payloads.
        (Pick::Offer(_), Face::Card(rounds::Card::Ammo(a))) if a.shell.special() => "Special bullets",
        // The trails off every bullet's shelf (2026-11-17): with Tinder,
        // the fifth trail, it took two pages at 200% on 1080 lines. They
        // share the shove cards' tab (eight rows): a seventh tab ran the
        // tab row under the card's panel at 200% on 1920 x 1080.
        (Pick::Offer(_), Face::Card(c)) if rounds::trails(&[*c]) != [0; rounds::TRAILS] => "Trails and shoves",
        // In the cards' own words (the store review, 12-16: each card
        // opens "Always:" or "Next bullet:", the tabs said "Cards for every
        // bullet" and "Cards for the next bullet").
        (Pick::Offer(_), Face::Card(c)) => match c.kind() {
            rounds::Kind::Payload => "Bullets",
            rounds::Kind::Flight => "Always",
            _ => "Next bullet",
        },
        _ => BAG,
    }
}

/// The gun range's round: the sandbox's, as its pick would start it,
/// armed from the range's armory (`r`).
pub(super) fn range_args(base: &Args, chosen: bool, menu: &StartMenu, r: &Run) -> Args {
    let mut a = round_args(base, chosen, menu, &StartEvent::Sandbox);
    // The armory's gun and cards, not the command line's.
    (a.gun, a.ammo) = (None, None);
    a.range = Some(r.clone());
    a
}

/// An upgrade's icon: the command card's own for what it unlocks.
fn item_icon(key: &str) -> Icon {
    match key {
        "hp" => Icon::Heart,
        // Carrion, the first relic (gun step F): a lure where slime died.
        "carrion" => Icon::Lure,
        "fever" => Icon::Germ,
        "backdraft" => Icon::Flamer,
        "strike" => Icon::Attack,
        "rate" => Icon::Fast,
        "range" => Icon::Eye,
        "squad" => Icon::Recruit,
        "bank" => Icon::Crystal,
        "harvest" => Icon::Upgrade,
        "fireproof" => Icon::Fireproof,
        "shield" => Icon::Shield,
        "shield_pulse" => Icon::Blast,
        "shield_push" => Icon::Heave,
        "walls" => Icon::Wall,
        "turret" => Icon::Turret,
        "turret+" => Icon::Upgrade,
        "tools+" => Icon::Tag,
        "mortar" => Icon::Bomb,
        "sprayer" => Icon::Gas,
        "hunter" => Icon::Target,
        "lure" => Icon::Lure,
        "pump+" => Icon::Crystal,
        "outpost" => Icon::Hold,
        "siren" => Icon::Alert,
        "blast" => Icon::Grenade,
        "mine" => Icon::Mine,
        "cord" => Icon::Burn,
        "gas" => Icon::Sleep,
        "draw" => Icon::Menu,
        _ => Icon::Upgrade,
    }
}

/// An upgrade's effect as the shop's bars, now and at its next level
/// (the owner, 2026-11-22: "more of visual representation"); empty for an
/// upgrade with none drawn yet.
fn item_bars(key: &str, level: u8) -> Vec<(String, f32, String)> {
    match key {
        "fireproof" => {
            let bar = |l: u8| {
                let f = run::fireproof_share(l);
                (f, if f <= 0.0 { "immune".to_string() } else { format!("{:.0}%", 100.0 * f) })
            };
            let (now, now_t) = bar(level);
            let mut b = vec![("Fire harm now".to_string(), now, now_t)];
            if level < 3 {
                let (next, next_t) = bar(level + 1);
                b.push((format!("At level {}", level + 1), next, next_t));
            }
            b
        }
        // The energy shield (12-03): how long its battery holds and how fast
        // it refills, against its top level.
        "shield" => {
            let at = |l: u8| slime_mould::mould::larder_world::ShieldRules { level: l, ..Default::default() };
            let top = at(4);
            let mut b = Vec::new();
            for (name, l) in [("Now".to_string(), level), (format!("At level {}", level + 1), level + 1)] {
                if l == 0 || l > 4 {
                    continue;
                }
                let r = at(l);
                // The battery (12-11): its full seconds and its refill.
                b.push((format!("{name}: holds"), r.cap_secs() / top.cap_secs(), format!("{:.0} s", r.cap_secs())));
                b.push((format!("{name}: refills"), top.refill_secs() / r.refill_secs(), format!("{:.0} s", r.refill_secs())));
            }
            b
        }
        // Its cards (12-04): how far each throws the slime past the skin.
        "shield_pulse" | "shield_push" => {
            let far = |l: u8| {
                let r = slime_mould::mould::larder_world::ShieldRules { pulse: l, push: l, ..Default::default() };
                if key == "shield_pulse" { r.pulse_cells().0 + r.pulse_cells().1 } else { r.push_cells() }
            };
            let mut b = Vec::new();
            for (name, l) in [("Throws now".to_string(), level), (format!("At level {}", level + 1), level + 1)] {
                if (1..=3).contains(&l) {
                    b.push((name, far(l) / far(3), format!("{:.0} cells", far(l))));
                }
            }
            b
        }
        _ => Vec::new(),
    }
}

/// A gun's numbers as the shop's bars, each against about the best a run
/// finds.
/// A device body's rolls as bars (second polish pass, 11-24): reach,
/// cooldown (shorter fills more), card slots and budget, each filled across
/// its roll's range (`bodies::REACH` and the rest); with `mine`, the body
/// of that kind the run owns, each value reads as its then this one's.
/// A body's tool's own cooldown, seconds (`KitRules`), before its roll.
fn tool_cd(kind: slime_mould::mould::bodies::BodyKind) -> f32 {
    use slime_mould::mould::bodies::BodyKind;
    let k = slime_mould::mould::kit::KitRules::default();
    match kind {
        BodyKind::Grenade => k.blast_cd,
        BodyKind::Mine => k.mine_cd,
        BodyKind::Line => k.cord_cd,
        BodyKind::Canister => k.gas_cd,
    }
}

fn body_bars(b: &slime_mould::mould::bodies::Body, mine: Option<&slime_mould::mould::bodies::Body>) -> Vec<(String, f32, String)> {
    use slime_mould::mould::bodies::{Body, BUDGET, COOL, REACH, SLOTS};
    let span = |v: f32, lo: f32, hi: f32| (0.15 + 0.85 * (v - lo) / (hi - lo)).clamp(0.0, 1.0);
    let rows = |b: &Body| {
        [
            ("Reach", span(b.reach, REACH.0, REACH.1), format!("{:.0}", b.reach)),
            // Seconds, the tool's own cooldown times the roll (the
            // percentage read as nothing in the shop, Direction 12:18Z),
            // before the run's Cheaper tools.
            ("Cooldown", span(COOL.1 - b.cool, 0.0, COOL.1 - COOL.0), format!("{:.0} s", tool_cd(b.kind) * b.cool)),
            ("Card slots", span(b.slots as f32, SLOTS.0 as f32, SLOTS.1 as f32), b.slots.to_string()),
            ("Budget", span(b.budget as f32, BUDGET.0 as f32, BUDGET.1 as f32), b.budget.to_string()),
        ]
    };
    let was = mine.map(rows);
    rows(b)
        .into_iter()
        .enumerate()
        .map(|(k, (l, f, v))| {
            let v = match &was {
                Some(w) if w[k].2 != v => format!("{} \u{2192} {v}", w[k].2),
                _ => v,
            };
            (l.to_string(), f, v)
        })
        .collect()
}

/// The run's loadouts as the shop's row of cards (2026-11-27): what each
/// holds, who uses it, its cards, and a turret's quick-build switch;
/// `row_of` finds the shop row of a pick.
fn loadout_cards(r: &Run, row_of: &dyn Fn(Pick) -> Option<usize>) -> Vec<LoadoutCard> {
    let mut v = Vec::new();
    for (i, l) in r.loadouts.iter().enumerate() {
        let Some(row) = row_of(Pick::Edit(i)) else { continue };
        let turret = l.turret.and_then(|t| r.turrets.get(t));
        let body = l.body.and_then(|b| r.bodies.get(b));
        let (holds, kind, icon) = if let Some(t) = turret {
            (t.family.name().to_string(), "Turret", item_icon(run::turret_key(t.kind)))
        } else if let Some(b) = body {
            (b.kind.name().to_string(), "Device", item_icon(b.kind.key()))
        } else if let Some(g) = r.gun_of(i) {
            (draw::capital(&g.title()), "Gun", draw::gun_icon(g.kind))
        } else if i == 0 {
            // The squads' first with no gun fires the plain rifle.
            ("Plain rifle".to_string(), "Gun", Icon::Rifle)
        } else {
            ("Nothing yet".to_string(), "Empty", Icon::Carry)
        };
        let mut roles = Vec::new();
        if i == 0 {
            roles.push("Squads".to_string());
        }
        if let Some((q, _)) = r.field_squad.filter(|f| f.1 == i) {
            roles.push(format!("Squad {}", q + 1));
        }
        if r.device_loadout == Some(i) && r.has_device() {
            roles.push("Devices".to_string());
        }
        let quick = turret.and_then(|_| row_of(Pick::QuickOf(i))).map(|q| (q, r.quick.iter().position(|&x| x == i).map(|k| k as u8 + 1)));
        v.push(LoadoutCard { n: i + 1, holds, kind: kind.to_string(), icon, roles, cards: r.cards_of(i).len(), shown: i == r.editing, row, quick });
    }
    v
}

/// A turret design's rolls as bars (2026-11-27), as a body's are.
fn turret_bars(t: &slime_mould::mould::turrets::Turret) -> Vec<(String, f32, String)> {
    use slime_mould::mould::turrets::TurretKind;
    // Its numbers as the game fires them (2026-11-28: turrets mirror the
    // guns), on one scale for every family so the table's columns compare:
    // reach to 120 cells (a howitzer's), rate to 5 a second (a repeater's).
    let (reach, rate, strike) = t.numbers();
    let mut b = vec![
        ("Range".to_string(), reach / 120.0, format!("{reach:.0}")),
        ("Rate".to_string(), (rate / 5.0).sqrt(), format!("{rate:.2}/s")),
    ];
    match t.kind {
        TurretKind::Gun => b.push(("Aim".to_string(), 1.0 - t.spread / 8.0, aim_text(t.spread))),
        TurretKind::Sprayer => b.push(("Arc".to_string(), t.spread / 180.0, format!("{:.0}\u{b0}", t.spread))),
        _ => {}
    }
    if t.shots > 1 {
        b.push(("Shots".to_string(), t.shots as f32 / 12.0, t.shots.to_string()));
    }
    if strike > 0.0 {
        b.push(("Strike".to_string(), strike / 6.0, format!("{strike:.1}")));
    }
    b.push(("Over walls".to_string(), if t.over { 1.0 } else { 0.0 }, if t.over { "yes" } else { "no" }.to_string()));
    b.push(("Budget".to_string(), t.budget as f32 / 30.0, t.budget.to_string()));
    b.push(("Slots".to_string(), t.slots as f32 / 6.0, t.slots.to_string()));
    b
}

fn gun_bars(g: &slime_mould::mould::guns::Gun) -> Vec<(String, f32, String)> {
    let mut b = vec![
        ("Range".to_string(), g.range / 48.0, format!("{:.0}", g.range)),
        ("Rate".to_string(), g.rate / 3.0, format!("{:.1}/s", g.rate)),
        ("Aim".to_string(), 1.0 - g.spread / 8.0, aim_text(g.spread)),
    ];
    if g.shots > 1 {
        b.push(("Shots".to_string(), g.shots as f32 / 6.0, format!("{}", g.shots)));
    }
    b.push(("Budget".to_string(), g.budget as f32 / 30.0, format!("{}", g.budget)));
    b.push(("Slots".to_string(), g.slots as f32 / 6.0, format!("{}", g.slots)));
    b
}

/// A page by its `menu=` name.
pub(super) fn page_named(name: &str) -> Option<Page> {
    // (`shop-mid@TAB@NAME`: a tab and a pick, `headless`.)
    let name = name.split('@').next().unwrap_or(name);
    Some(match name {
        // (`main-run`, `main-won`, `main-lost`: the Run row with a run
        // three planets in, a won run, a run lost on planet 4, `headless`.)
        "1" | "main" | "main-run" | "main-won" | "main-lost" | "main-runs" => Page::Main,
        // (The Past runs page over three made-up runs, `headless`.)
        "runs" => Page::Runs,
        // (The Slimes met page over those runs, `headless`.)
        "met" => Page::Met,
        // (The Field notes page over made-up finds, `headless`.)
        "notes" => Page::Notes,
        "campaign" | "missions" => Page::Missions,
        "options" | "options-planet" | "options-mould" | "options-experiments" => Page::Options,
        "keys" => Page::Keys,
        "change-keys" => Page::Bind,
        // (`news-try`: its second tab, the things to try.)
        "news" | "news-try" => Page::News,
        "shop" | "shop-wave" | "shop-store" | "shop-mid" | "shop-build" | "shop-tools" | "shop-turrets" | "shop-landing" | "shop-loadouts" | "shop-loadouts-lobber" => Page::Shop,
        // (`stars@STEP`: the star map with the route picked up to STEP,
        // `headless`.)
        "stars" => Page::Stars,
        _ => return None,
    })
}

/// The round the menu's pick plays: the command line's `base` with the
/// options over it, and shape C unless the command line chose a mould
/// (`chosen`) or the round is a mission or the own mould's garden (which
/// keep their own, as `main` does).
pub(super) fn round_args(base: &Args, chosen: bool, menu: &StartMenu, pick: &StartEvent) -> Args {
    let mut a = base.clone();
    let val = |k: &str| menu.option(k).map(|o| o.value().to_string());
    // The engine keys the page owns: its value replaces the command line's.
    a.keys.retain(|(k, _)| !ENGINE_OPTS.contains(&k.as_str()));
    // Not a run's level unless `run_args` makes it one, nor the gun range
    // unless `range_args` does.
    a.run = None;
    a.range = None;
    match pick {
        StartEvent::Mission(i) => {
            a.mission = menu.missions.get(*i).map(|e| e.stem.clone());
            a.own = false;
            // The missions are written for the larder.
            a.squads = false;
        }
        // A generated planet from `seed=` (`menu_event` gives the round a
        // fresh seed), at the Planet option's depth.
        StartEvent::RandomPlanet => {
            a.mission = None;
            a.map = Some(format!("planet:{}", val("planet").unwrap_or_else(|| "1".into())));
            a.own = false;
            a.squads = val("mode").as_deref() == Some("squads");
        }
        _ => {
            a.mission = None;
            a.map = val("map").filter(|m| m != "noise");
            a.own = val("own").as_deref() == Some("on");
            a.squads = val("mode").as_deref() == Some("squads");
            if a.own {
                a.map = None; // the garden plays on the race world
            }
        }
    }
    if let Some(r) = val("rounds").and_then(|n| LOADOUTS.iter().position(|l| l.0 == n)) {
        a.round = r;
    }
    a.bullet = match menu.option("bullet") {
        Some(o) if !o.is_default() => o.value().parse().ok(),
        _ => base.bullet,
    };
    if !chosen && a.mission.is_none() && !a.own {
        default_shape(&mut a);
    }
    // On a mission or the garden (their own mould) only a value moved off
    // its default is set; on shape C the default is C's own anyway.
    for k in ENGINE_OPTS {
        if let Some(v) = menu.changed(k) {
            a.keys.push((k.to_string(), v.to_string()));
        }
    }
    // The Experiments tab's picks, last so they stand over the rest.
    experiments::apply(&mut a, base, menu);
    a
}

impl App {
    /// The start menu is up over a live round.
    pub(super) fn in_menu(&self) -> bool {
        self.menu.is_some()
    }

    /// Opens the start menu over a fresh sandbox round (the one its
    /// Sandbox would start with today's options), the camera on the whole
    /// map.
    pub(super) fn open_menu(&mut self) -> Result<(), String> {
        let Some((base, chosen)) = self.base.clone() else { return Ok(()) };
        let mut menu = self.menu.take().unwrap_or_else(|| start_menu(&base));
        // What this PC has seen and ticked, over the menu's own (a PC
        // that has not played). The no-window films keep the menu's: their
        // memory is never this PC's.
        if self.window.is_some() {
            menu.build = Some(build_page(&self.memory));
            // Each slime and threat, as this PC has met them (`met.rs`).
            menu.met = super::met::entries(&menu.runs, self.run.as_ref());
            menu.notes = super::field_notes::entries();
        }
        self.args = round_args(&base, chosen, &menu, &StartEvent::Sandbox);
        // A run's planet behind the menu (Look D, 11-20): one of planets 1
        // to 4 of a run on the clock's seed, its slime grown by the level's
        // head start, as the game is now played. Until 11-20 the dish was
        // the sandbox's map (the Fork, the old herding puzzle's walls). A map
        // picked on the Planet tab, or given on the command line, still
        // shows here, so that tab keeps its preview.
        if !chosen && !self.args.own && menu.option("map").is_none_or(|o| o.is_default()) {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs());
            let mut r = Run::new(secs);
            r.depth = 1 + (secs % 4) as u32;
            self.args = run_args(&base, &menu, &r);
        }
        self.name = self.args.map.clone().unwrap_or_else(|| "noise".into());
        self.menu = Some(menu);
        self.paused = false;
        self.start()?;
        self.menu_camera();
        Ok(())
    }

    /// The map filling the window, under no HUD (Look D, 11-20): zoomed to
    /// cover the screen, its edges cropped, not fitted whole inside black
    /// bands as a board on a table (before 11-20).
    pub(super) fn menu_camera(&mut self) {
        self.camera.set_inset(0.0, 0.0);
        let (screen, world) = (self.camera.screen, self.camera.world);
        let z = (screen.0 / world.0).max(screen.1 / world.1).max(self.camera.fit());
        self.camera.zoom_to(z, self.camera.to_screen(self.camera.centre()));
        self.camera.centre_on((self.camera.world.0 / 2.0, self.camera.world.1 / 2.0));
    }

    /// A key or a click on the menu (`input`): what it picked, after the
    /// dish behind is started again if it turned a world option (`DISH_OPTS`).
    pub(super) fn menu_input(&mut self, input: impl FnOnce(&mut StartMenu) -> Vec<StartEvent>) -> Result<Vec<StartEvent>, String> {
        let Some(m) = self.menu.as_mut() else { return Ok(Vec::new()) };
        let before = dish_key(m);
        let picks = input(m);
        // The UI size option, applied the moment it turns.
        if let Some(v) = m.option("ui").and_then(|o| settings::parse_size(o.value())).filter(|&v| v != ui_user()) {
            self.set_ui(v);
        }
        if let Some(v) = self.menu.as_ref().and_then(|m| m.option("volume")).and_then(|o| settings::parse_volume(o.value())).filter(|&v| v != volume_user()) {
            self.set_volume(v);
        }
        if let Some(v) = self.menu.as_ref().and_then(|m| m.option("music")).and_then(|o| settings::parse_volume(o.value())).filter(|&v| v != music_user()) {
            self.set_music(v);
        }
        for (i, (key, ..)) in settings::MIX_ROWS.iter().enumerate() {
            if let Some(v) = self.menu.as_ref().and_then(|m| m.option(key)).and_then(|o| settings::parse_volume(o.value())).filter(|&v| v != mix_user(i)) {
                self.set_mix(i, v);
            }
        }
        if let Some(v) = self.menu.as_ref().and_then(|m| m.option("detail")).map(|o| o.value().to_string()).filter(|v| v != detail_user()) {
            self.set_detail(&v);
        }
        if let Some(v) = self.menu.as_ref().and_then(|m| m.option("shake")).and_then(|o| settings::parse_volume(o.value())).filter(|&v| v != shake_user()) {
            self.set_shake(v);
        }
        if let Some(on) = self.menu.as_ref().and_then(|m| m.option("frames")).map(|o| o.value() == "on").filter(|&on| on != super::draw::readout_on()) {
            super::draw::set_readout(on);
        }
        if let Some(on) = self.menu.as_ref().and_then(|m| m.option("hints")).map(|o| o.value() == "on").filter(|&on| on != super::hints::saved_on()) {
            let _ = settings::set("hints", if on { "on" } else { "off" });
            self.hints.on = on;
        }
        let Some(m) = self.menu.as_mut() else { return Ok(picks) };
        if picks.is_empty() && dish_key(m) != before {
            self.open_menu()?;
        }
        Ok(picks)
    }

    pub(super) fn menu_events(&mut self, picks: Vec<StartEvent>, event_loop: &ActiveEventLoop) {
        // Landing: the menu waits for it (`landing_frame`).
        if self.landing_due.is_some() {
            return;
        }
        for p in picks {
            // A run's next planet lands a frame later, under its landing
            // card (Direction 11-24, the time between planets: the planet
            // and its head start were built with the shop frozen under the
            // pressed button, up to an estimated 3 s on the 1070 for
            // planet 8's 87 s head start).
            if p == StartEvent::NextLevel && self.run.is_some() && !self.fielding() && !self.ranging() {
                self.show_landing();
                self.landing_due = Some(2);
                return;
            }
            match self.menu_event(p) {
                Ok(true) => {
                    self.save_replay();
                    self.save_run();
                    event_loop.exit();
                }
                Ok(false) => {}
                Err(e) => return self.fail(event_loop, e),
            }
        }
        // The card tried on follows the shop's pick.
        if self.in_menu() {
            self.sync_trial();
        }
    }

    /// The shop's landing card for the run's next planet.
    pub(super) fn show_landing(&mut self) {
        let Some(r) = self.run.as_ref() else { return };
        let level = r.level();
        let slime = draw::title_case(level.tier.name());
        let line = if level.grow > 0.0 { format!("{slime} has had {:.0} s to spread", level.grow) } else { slime };
        let card = (format!("Landing on planet {} of {}", r.depth, slime_mould::mould::run::PLANETS), r.planet().name, line);
        if let Some(m) = self.menu.as_mut() {
            m.landing = Some(card);
        }
    }

    /// Counts down a landing (`App::landing_due`) and lands at 0: the
    /// landing card has been on screen a frame by then.
    pub(super) fn landing_frame(&mut self, event_loop: &ActiveEventLoop) {
        match self.landing_due {
            None => {}
            Some(n) if n > 0 => self.landing_due = Some(n - 1),
            Some(_) => {
                self.landing_due = None;
                if let Some(m) = self.menu.as_mut() {
                    m.landing = None;
                }
                match self.menu_event(StartEvent::NextLevel) {
                    Ok(true) => event_loop.exit(),
                    Ok(false) => {}
                    Err(e) => self.fail(event_loop, e),
                }
            }
        }
    }

    /// What a pick on the menu does; true to quit.
    pub(super) fn menu_event(&mut self, ev: StartEvent) -> Result<bool, String> {
        let Some(ev) = self.trial_event(ev) else { return Ok(false) };
        match ev {
            StartEvent::Quit => return Ok(true),
            StartEvent::Range => self.show_armory(),
            // The slime viewer (`viewer.rs`): a run's planet 1, its panel
            // open; Main menu leaves it.
            StartEvent::Viewer => {
                let Some((base, _)) = self.base.clone() else { return Ok(false) };
                let Some(menu) = self.menu.take() else { return Ok(false) };
                let mut r = Run::new(fresh_seed());
                r.dev = true;
                r.restock();
                self.args = run_args(&base, &menu, &r);
                (self.args.viewer, self.args.squads, self.args.dev) = (true, true, true);
                self.round = self.args.round;
                self.parked = Some(menu);
                self.tweaks = slime_mould::world::tweaks::Tweaks::load();
                self.viewer = Some(viewer::Viewer::new(&self.tweaks));
                self.apply_look_tweaks();
                self.start()?;
                self.paused = false;
            }
            // The endless mode (2026-12-01): planet 1's kit on the mode's
            // map, held round a beacon (`Run::endless`). A run under way
            // waits aside, saves and all, and comes back after.
            StartEvent::Endless => {
                // A game saved on quitting carries on (`resume.rs`,
                // `endless.sav`); else a new one.
                if self.resume_endless()? {
                    return Ok(false);
                }
                let Some((base, _)) = self.base.clone() else { return Ok(false) };
                let Some(menu) = self.menu.take() else { return Ok(false) };
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs());
                let r = Run::endless(seed);
                if !self.endless_on() {
                    self.held_run = self.run.take();
                }
                self.args = run_args(&base, &menu, &r);
                self.run = Some(r);
                self.round = self.args.round;
                self.parked = Some(menu);
                self.start()?;
                self.paused = false;
            }
            // The gun range from a run's shop (the overhaul, 2026-12-01).
            StartEvent::ShopRange => self.open_shop_range()?,
            StartEvent::NextLevel if self.fielding() => self.close_loadouts(),
            StartEvent::EndRun if self.fielding() => self.close_loadouts(),
            StartEvent::NextLevel if self.ranging() => {
                if self.armory {
                    self.close_armory();
                } else {
                    // Into the range, armed from the armory.
                    let (Some((base, chosen)), Some(r), Some(menu)) = (self.base.clone(), self.range.clone(), self.menu.take()) else { return Ok(false) };
                    self.args = range_args(&base, chosen, &menu, &r);
                    self.round = self.args.round;
                    self.name = self.args.map.clone().unwrap_or_else(|| "noise".into());
                    self.parked = Some(menu);
                    // The box's own alert names its slime (`App::start`),
                    // and its panel the keys.
                    self.start()?;
                    self.paused = false;
                }
            }
            // Out of a range opened from a run's shop: back to that shop.
            StartEvent::EndRun if self.ranging() && self.range.as_ref().is_some_and(|r| r.from_shop) => self.close_shop_range()?,
            StartEvent::EndRun if self.ranging() => {
                // Leaves the range for the main page (the gun stays built
                // for next time).
                if self.armory {
                    self.set_armory(false);
                    self.parked = self.menu.take();
                    return self.back_to_menu().map(|()| false);
                }
                if let Some(m) = self.menu.as_mut() {
                    m.shop = None;
                    m.show(Page::Main);
                }
            }
            // A planet left mid-game carries on (save and resume A,
            // `resume.rs`); else the shop, then the next planet.
            StartEvent::Run if self.run.is_some() => {
                if !self.resume_planet()? {
                    self.show_shop();
                }
            }
            StartEvent::Run | StartEvent::NextLevel => {
                let Some((base, _)) = self.base.clone() else { return Ok(false) };
                let fresh = self.run.is_none();
                // The seed typed on the Run row, or Past runs' "Play this
                // run again" (Direction 11-24); taken once.
                let typed = self.menu.as_mut().and_then(|m| std::mem::take(&mut m.run_seed).parse::<u64>().ok());
                let mut r = self.run.take().unwrap_or_else(|| {
                    // A new run on a new seed each time (the clock), so two
                    // runs differ; `run=SEED` on the command line repeats one.
                    let seed = typed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs()));
                    Run::new(seed)
                });
                let Some(menu) = self.menu.take() else { return Ok(false) };
                r.dev = menu.option("dev").is_some_and(|o| o.value() == "on");
                // Options' "Start on planet": a new run skips to it and
                // opens the shop there (`Run::skip`), rather than landing.
                let start = menu.option("start").and_then(|o| o.value().parse::<u32>().ok()).unwrap_or(1);
                if fresh && start > 1 {
                    r.restock();
                    while r.depth < start && r.skip() {}
                    self.run = Some(r);
                    self.menu = Some(menu);
                    self.show_shop();
                    self.save_run();
                    return Ok(false);
                }
                self.args = run_args(&base, &menu, &r);
                self.run = Some(r);
                self.round = self.args.round;
                self.parked = Some(menu);
                // A planet landing fresh: any planet saved before is old.
                self.drop_planet();
                self.start()?;
                self.paused = false;
                // As it lands: closed mid-planet, it lands here again.
                self.save_run();
            }
            // The star map's pick: the route on, then its shop.
            StartEvent::Route(k, heat) => {
                if let Some(r) = self.run.as_mut() {
                    let done = r.choose(k, heat);
                    if let Some(m) = self.menu.as_mut() {
                        m.notice = (!done).then(|| "That planet is not a way on from here".into());
                    }
                }
                self.show_shop();
            }
            StartEvent::Buy(i) => {
                if let Some(r) = self.shop_run() {
                    if let Some(row) = r.shop().get(i) {
                        let p: Pick = row.pick;
                        if !r.pick(p) {
                            if let Some(m) = self.menu.as_mut() {
                                m.notice = Some(format!("{}: {}", row.name, if row.ready { "can't be done" } else { "not enough points, or locked" }));
                            }
                        }
                    }
                }
                self.show_shop();
            }
            // A bullet card dragged (or Q/E) to another slot of the gun.
            // One for sale is tried on there in a run's shop (12-05: a
            // drop bought it until the owner met it as "it auto buys the
            // earlier one"); the range's free shelf fits it.
            StartEvent::Move(i, slot) if self.shop_run().is_some_and(|r| !r.range && matches!(r.shop().get(i).map(|x| x.pick), Some(Pick::Offer(_)))) => {
                if let Some(Pick::Offer(k)) = self.shop_run().and_then(|r| r.shop().get(i).map(|x| x.pick)) {
                    self.add_trial(k, Some(slot));
                }
                self.show_shop();
            }
            // Buy all and Put back with nothing on trial: nothing to do.
            StartEvent::BuyAll | StartEvent::PutBack(_) => self.show_shop(),
            StartEvent::Move(i, slot) => {
                if let Some(r) = self.shop_run() {
                    if let Some(row) = r.shop().get(i) {
                        let done = match row.pick {
                            Pick::Card(ci) => r.pick(Pick::Move(ci, slot)),
                            Pick::Offer(k) => r.buy_into(k, slot),
                            _ => true,
                        };
                        if !done {
                            if let Some(m) = self.menu.as_mut() {
                                m.notice = Some(format!("{}: over the gun's budget or slots, or not enough points", row.name));
                            }
                        }
                    }
                }
                self.show_shop();
            }
            StartEvent::EndRun => {
                let gone = self.run.take();
                if let Some(r) = gone.as_ref().filter(|r| !r.range) {
                    let why = format!("Given up in the shop before planet {}, with {}.", r.depth, r.line());
                    self.keep_run(r, "given up", why);
                }
                let line = gone.map(|r| format!("Run given up on planet {}: {}", r.depth, r.line()));
                if let Some(m) = self.menu.as_mut() {
                    m.run_live = false;
                    m.shop = None;
                    m.notice = line;
                    m.show(Page::Main);
                }
                self.save_run();
            }
            // A thing to try ticked or unticked: this PC remembers.
            StartEvent::Tried(i, tried) => {
                if let Some(t) = news::to_try().get(i) {
                    self.memory.set_tried(t, tried);
                }
            }
            // A past run again, on its seed: a new run as the Run row
            // starts one (never over a run under way: the page says so).
            StartEvent::Replay(seed) => {
                if self.run.is_some() {
                    return Ok(false);
                }
                if let Some(m) = self.menu.as_mut() {
                    m.run_seed = seed.to_string();
                }
                return self.menu_event(StartEvent::Run);
            }
            // Change keys (`world::keys`): the two keys swap, saved beside
            // the settings, and the key card names the new ones.
            StartEvent::Bind(meant, key) => {
                slime_mould::world::keys::bind(meant, key, true);
                self.keys_changed();
            }
            StartEvent::ResetKeys => {
                slime_mould::world::keys::reset(true);
                self.keys_changed();
            }
            StartEvent::EditMaps => {
                let note = match launch_editor() {
                    Ok(()) => "The map editor opened in its own window".to_string(),
                    Err(e) => e,
                };
                if let Some(m) = self.menu.as_mut() {
                    m.notice = Some(note);
                }
            }
            pick => {
                let (Some((base, chosen)), Some(menu)) = (self.base.clone(), self.menu.take()) else { return Ok(false) };
                self.args = round_args(&base, chosen, &menu, &pick);
                if pick == StartEvent::RandomPlanet {
                    self.args.seed = fresh_seed();
                }
                self.round = self.args.round;
                self.name = self.args.map.clone().unwrap_or_else(|| "noise".into());
                // Kept for Main menu, on the page it was left on.
                self.parked = Some(menu);
                self.start()?;
                self.paused = false;
            }
        }
        Ok(false)
    }

    /// The key card again, after a key moved.
    fn keys_changed(&mut self) {
        let squads = self.base.as_ref().is_some_and(|(b, _)| b.squads);
        if let Some(m) = self.menu.as_mut() {
            m.keys = key_card(squads);
        }
    }

    /// The armory up over the range's round, or not. The view draws a
    /// minimap of its own whenever the camera doesn't see the whole map,
    /// and the armory leaves the round's camera as it was (zoomed in), so
    /// the minimap is switched off under it and back as it was after.
    pub(super) fn set_armory(&mut self, on: bool) {
        if on == self.armory {
            return;
        }
        self.armory = on;
        if let Some(v) = self.view.as_mut() {
            if on {
                self.armory_minimap = std::mem::replace(&mut v.minimap, false);
            } else {
                v.minimap = self.armory_minimap;
            }
        }
    }

    /// The shop page on show is the gun range's armory.
    pub(super) fn ranging(&self) -> bool {
        self.menu.as_ref().and_then(|m| m.shop.as_ref()).is_some_and(|s| s.range)
    }

    /// The run the shop page shows: the tried-on copy while a card is
    /// tried on, else the one it buys for.
    fn shown_run(&self) -> Option<&Run> {
        if let Some(t) = &self.trial {
            return Some(&t.run);
        }
        if self.ranging() {
            self.range.as_ref()
        } else {
            self.run.as_ref()
        }
    }

    /// The copy of the run a card is tried on in, if one is.
    #[cfg(test)]
    pub(super) fn trial_run(&self) -> Option<&Run> {
        self.trial.as_ref().map(|t| &t.run)
    }

    /// The cards tried on follow the shop's pick (`Trial`): a card on the
    /// shelf picked joins the trial; anything else picked, or nothing (an
    /// other tab, Esc), keeps it (the store review, 12-16: a tab change
    /// ended the trial, so a gun could not be looked at with the cards on
    /// trial in it). It ends at Buy, Put back, or any other buy or move
    /// (`trial_event`). Called after every input to the menu, and by the
    /// pictures after their pick.
    pub(super) fn sync_trial(&mut self) {
        let i = self.menu.as_ref().and_then(|m| m.picked_row());
        let pick = i.and_then(|i| self.shown_run().and_then(|r| r.shop().get(i).map(|row| row.pick)));
        match pick {
            Some(Pick::Offer(k)) if !self.trial.as_ref().is_some_and(|t| t.has(k)) => {
                if !self.add_trial(k, None) {
                    return;
                }
            }
            _ => return,
        }
        // The shop page drawn again as it stands (not `show_shop`, which
        // may turn to the star map), and the run saved: ending a trial
        // keeps the player's own moves.
        self.redraw_shop();
        self.save_run();
    }

    /// The shop page drawn again over the run or the range as it stands,
    /// the trial on it.
    fn redraw_shop(&mut self) {
        let ranging = self.ranging();
        let r = if ranging { self.range.as_ref() } else { self.run.as_ref() };
        if let (Some(m), Some(r)) = (self.menu.as_mut().filter(|m| m.page == Page::Shop && m.shop.is_some()), r) {
            m.shop = Some(shop_with(r, self.trial.as_ref()));
        }
    }

    /// Offer `k` on trial beside any already on, put in the gun (into
    /// `slot` when it was dropped there, else where a buy puts it) or the
    /// bag; one already on and dropped on a slot moves there. False when
    /// there is no such offer.
    fn add_trial(&mut self, k: usize, slot: Option<usize>) -> bool {
        let Some(real) = self.shop_run().map(|r| r.clone()) else { return false };
        let mut t = self.trial.take().unwrap_or_else(|| Trial { on: Vec::new(), run: real.clone(), out: Vec::new() });
        let Some(&c) = t.run.offers.get(k) else {
            self.trial = (!t.on.is_empty()).then_some(t);
            return false;
        };
        if t.has(k) {
            if let (Some(slot), Some(i)) = (slot, t.run.trial_at(c, real.in_gun(c))) {
                t.run.pick(Pick::Move(i, slot));
            }
        } else {
            let made = match slot {
                Some(s) => t.run.try_at(k, s),
                None => t.run.try_on(k),
            };
            if let Some(run) = made {
                t.run = run;
                t.on.push((k, c));
            }
        }
        let on = !t.on.is_empty();
        self.trial = on.then_some(t);
        on
    }

    /// The cards tried on taken back out, every other move made meanwhile
    /// kept, and that the run.
    fn end_trial(&mut self) {
        let Some(t) = self.trial.take() else { return };
        if let Some(r) = self.shop_run() {
            *r = untried(&t.run, r, &t.on, &t.out);
        }
    }

    /// Offer `k` off the trial (the pane's Put back), the others staying
    /// on; the last one off ends it.
    fn put_back(&mut self, k: usize) {
        let Some(mut t) = self.trial.take() else { return };
        let Some(real) = self.shop_run().map(|r| r.clone()) else { return };
        if let Some(p) = t.on.iter().position(|o| o.0 == k) {
            let one = t.on.remove(p);
            t.run = untried(&t.run, &real, &[one], &t.out);
            let left = t.on.iter().any(|o| o.1 == one.1);
            t.out.retain(|o| o.2 != one.1 || left);
        }
        if t.on.is_empty() {
            if let Some(r) = self.shop_run() {
                *r = t.run;
            }
        } else {
            self.trial = Some(t);
        }
    }

    /// The tried offers `ks` bought where they sit (the pane's Buy, or
    /// Buy all for every one on): all or none. The rest stay on trial,
    /// tried on again over the run with those bought. False (nothing
    /// changed) when the points do not reach.
    fn buy_tried(&mut self, ks: &[usize]) -> bool {
        let Some(t) = self.trial.take() else { return false };
        let Some(real) = self.shop_run().map(|r| r.clone()) else {
            self.trial = Some(t);
            return false;
        };
        let rest: Vec<(usize, rounds::Card)> = t.on.iter().copied().filter(|o| !ks.contains(&o.0)).collect();
        let bought: Vec<usize> = t.on.iter().map(|o| o.0).filter(|k| ks.contains(k)).collect();
        let mut kept = untried(&t.run, &real, &rest, &t.out);
        if bought.is_empty() || !kept.keep_trials(&bought) {
            self.trial = Some(t);
            return false;
        }
        // Those bought left the shelf (not the range's, which never sells
        // out), so each offer after them is a number sooner.
        let gone = |k: usize| if kept.range { 0 } else { bought.iter().filter(|&&b| b < k).count() };
        let mut next = Trial { on: Vec::new(), run: kept.clone(), out: Vec::new() };
        for &(k, c) in &rest {
            let k = k - gone(k);
            if let Some(run) = next.run.try_on(k).filter(|_| next.run.offers.get(k) == Some(&c)) {
                next.run = run;
                next.on.push((k, c));
            }
        }
        if let Some(r) = self.shop_run() {
            *r = kept;
        }
        self.trial = (!next.on.is_empty()).then_some(next);
        true
    }

    /// A menu event while cards are tried on: a buy of one keeps it where
    /// it sits (Buy all keeps them all), Put back takes one off, a move or
    /// a click of the gun's or the bag's cards is made on the copy, a
    /// shelf card dropped on the gun joins the trial there, and anything
    /// else ends the trial first (a shop pick made then on the run, as
    /// the copy's row named it; the rest passed on). None when it was
    /// dealt with here.
    fn trial_event(&mut self, ev: StartEvent) -> Option<StartEvent> {
        let Some(mut t) = self.trial.take() else { return Some(ev) };
        let mut note = None;
        match ev {
            StartEvent::BuyAll => {
                let ks: Vec<usize> = t.on.iter().map(|o| o.0).collect();
                self.trial = Some(t);
                let done = self.buy_tried(&ks);
                if !done {
                    note = Some("Not enough points for them all".to_string());
                }
                return self.trial_done(note, done);
            }
            StartEvent::PutBack(i) => {
                let k = t.run.shop().get(i).and_then(|r| match r.pick {
                    Pick::Offer(k) => Some(k),
                    Pick::Card(ci) => self.tried_card(&t, ci),
                    _ => None,
                });
                self.trial = Some(t);
                if let Some(k) = k {
                    self.put_back(k);
                }
                return self.trial_done(None, k.is_some());
            }
            _ => {}
        }
        let row = match ev {
            StartEvent::Buy(i) | StartEvent::Move(i, _) => t.run.shop().get(i).map(|r| (r.pick, r.name.clone(), r.ready)),
            _ => None,
        };
        let Some((pick, name, ready)) = row else {
            self.trial = Some(t);
            self.end_trial();
            return Some(ev);
        };
        // A tried card in the gun taken out (its pane button, or dragged
        // off the gun) goes back on the shelf, off the trial: the owner,
        // 2026-12-11 21:15Z, "in the shop it should be easy to take test
        // cards/bullet out of you gun. It isn't now". Until then taking
        // it out only moved it to the bag, still on trial, and Put back
        // was on the shelf's copy alone.
        if let (StartEvent::Buy(_), Pick::Card(ci)) = (&ev, pick) {
            if let Some(k) = self.tried_card(&t, ci).filter(|_| t.run.cards.get(ci).is_some_and(|o| o.1)) {
                self.trial = Some(t);
                self.put_back(k);
                return self.trial_done(None, true);
            }
        }
        let mut refocus = false;
        match (ev, pick) {
            (StartEvent::Buy(_), Pick::Offer(k)) if t.has(k) => {
                self.trial = Some(t);
                refocus = self.buy_tried(&[k]);
                if !refocus {
                    note = Some(format!("{name}: not enough points"));
                }
            }
            (StartEvent::Buy(_), Pick::Card(_)) => {
                if !t.run.pick(pick) {
                    note = Some(format!("{name}: can't be done"));
                }
                self.trial = Some(t);
            }
            (StartEvent::Move(_, slot), Pick::Card(ci)) => {
                // A tried card from the bag over a card in the gun
                // (`Run::swap_in`): that card is noted, to go back.
                let real = self.shop_run().map(|r| r.clone());
                let by = real.and_then(|real| t.on.iter().map(|o| o.1).find(|&c| t.run.trial_at(c, real.in_gun(c)) == Some(ci)));
                let from_bag = t.run.cards.get(ci).is_some_and(|o| !o.1);
                let before = t.run.gun();
                if !t.run.pick(Pick::Move(ci, slot)) {
                    note = Some(format!("{name}: over the gun's budget or slots"));
                } else if let Some(by) = by.filter(|_| from_bag && t.run.gun().len() == before.len()) {
                    if let Some(&c) = before.get(slot) {
                        t.out.push((c, slot, by));
                    }
                }
                self.trial = Some(t);
            }
            // A shelf card dropped on the gun in a run's shop is tried
            // there, never bought (12-05); the range's shelf is free and
            // fits it as before.
            (StartEvent::Move(_, slot), Pick::Offer(k)) if !t.run.range => {
                self.trial = Some(t);
                self.add_trial(k, Some(slot));
            }
            (ev, pick) => {
                self.trial = Some(t);
                self.end_trial();
                let done = self.shop_run().is_some_and(|r| match (ev, pick) {
                    (StartEvent::Move(_, slot), Pick::Offer(k)) => r.buy_into(k, slot),
                    (StartEvent::Move(_, slot), Pick::Card(ci)) => r.pick(Pick::Move(ci, slot)),
                    (StartEvent::Move(..), _) => true,
                    _ => r.pick(pick),
                });
                if !done {
                    note = Some(format!("{name}: {}", if ready { "can't be done" } else { "not enough points, or locked" }));
                }
            }
        }
        self.trial_done(note, refocus)
    }

    /// The offer whose tried card is the copy's card `ci`, if it is one.
    fn tried_card(&self, t: &Trial, ci: usize) -> Option<usize> {
        let real = if self.ranging() { self.range.as_ref() } else { self.run.as_ref() }?;
        t.on.iter().find(|&&(_, c)| t.run.trial_at(c, real.in_gun(c)) == Some(ci)).map(|o| o.0)
    }

    /// After a trial's event: its notice, the shop drawn again. After a
    /// buy or a Put back (`refocus`) the pick goes to the last card still
    /// on trial, or to nothing when none is: the shelf's numbers moved
    /// under it, and left there it would try another card on.
    fn trial_done(&mut self, note: Option<String>, refocus: bool) -> Option<StartEvent> {
        if let (Some(n), Some(m)) = (note, self.menu.as_mut()) {
            m.notice = Some(n);
        }
        self.show_shop();
        if refocus {
            let row = self.trial.as_ref().and_then(|t| {
                let k = t.on.last()?.0;
                t.run.shop().iter().position(|r| r.pick == Pick::Offer(k))
            });
            if let Some(m) = self.menu.as_mut() {
                if !row.is_some_and(|i| m.pick_shop_row(i)) {
                    m.unpick();
                }
            }
        }
        None
    }

    /// The run the shop page on show buys for: the range's in its
    /// armory, else the roguelike run's.
    fn shop_run(&mut self) -> Option<&mut Run> {
        if self.ranging() {
            self.range.as_mut()
        } else {
            self.run.as_mut()
        }
    }

    /// The gun range's armory as the menu's shop page (a new range the
    /// first time), over the menu's dish or the range round.
    pub(super) fn show_armory(&mut self) {
        // The main menu's armory after a range opened from a run's shop
        // was left another way (the Esc menu's Main menu).
        if self.armory_from_shop() && !self.armory {
            self.range = self.dev_range.take();
        }
        let r = self.range.get_or_insert_with(|| Run::range(fresh_seed()));
        if let Some(m) = self.menu.as_mut() {
            m.shop = Some(shop_with(r, self.trial.as_ref()));
            if m.page != Page::Shop {
                m.show(Page::Shop);
            }
        }
    }

    /// The range plays a run's shop (`Run::from_shop`), not the main
    /// menu's armory.
    pub(super) fn armory_from_shop(&self) -> bool {
        self.range.as_ref().is_some_and(|r| r.from_shop)
    }

    /// **The gun range from a run's shop** (the owner, 2026-12-01 21:02Z:
    /// "When started from the shop, you can only test the guns/cards in
    /// the shop"): the box on the planet ahead's slime, toughness and
    /// ground (`Spec::ahead`), armed from a copy of the run with the
    /// shelf's offers free (`Run::shop_trial`); H opens that copy as the
    /// armory. The run itself waits in its shop untouched (and is saved
    /// as it stands), and the main menu's armory waits aside.
    pub(super) fn open_shop_range(&mut self) -> Result<(), String> {
        let Some(run) = self.run.as_ref().filter(|r| !r.range && !r.endless && !r.field && !r.over) else { return Ok(()) };
        let spec = slime_mould::mould::range_box::Spec::ahead(run);
        let trial = run.shop_trial();
        let (Some((base, chosen)), Some(menu)) = (self.base.clone(), self.menu.take()) else { return Ok(()) };
        if !self.armory_from_shop() {
            self.dev_range = self.range.take();
        }
        self.range = Some(trial.clone());
        self.args = range_args(&base, chosen, &menu, &trial);
        self.args.range_box = Some(spec);
        self.round = self.args.round;
        self.name = self.args.map.clone().unwrap_or_else(|| "noise".into());
        self.parked = Some(menu);
        self.start()?;
        self.paused = false;
        Ok(())
    }

    /// Out of a range opened from a run's shop, back into that shop as it
    /// was: nothing tried there is kept, and the main menu's armory comes
    /// back for its own Gun range.
    pub(super) fn close_shop_range(&mut self) -> Result<(), String> {
        self.set_armory(false);
        self.range = self.dev_range.take();
        if self.menu.is_some() {
            self.parked = self.menu.take();
        }
        self.back_to_menu()?;
        self.show_shop();
        Ok(())
    }

    /// I in the range round: the armory over it, the round paused under
    /// it (the parked menu brought back on its shop page).
    pub(super) fn open_armory(&mut self) {
        if self.args.range.is_none() || self.in_menu() {
            return;
        }
        let Some((base, _)) = self.base.clone() else {
            self.hud.alert("The armory is on the start menu's Gun range", None, theme::WARN);
            return;
        };
        let mut menu = self.parked.take().unwrap_or_else(|| start_menu(&base));
        if self.window.is_some() {
            menu.build = Some(build_page(&self.memory));
        }
        self.menu = Some(menu);
        self.set_armory(true);
        self.paused = true;
        self.show_armory();
    }

    /// Back from the armory to the range round: its gun on every squad
    /// and the army's round its cards (each squad back on it), the menu
    /// parked again, play on. Restart and N keep it (`args.range`).
    pub(super) fn close_armory(&mut self) {
        self.set_armory(false);
        if let Some(mut m) = self.menu.take() {
            m.shop = None;
            m.show(Page::Main);
            self.parked = Some(m);
        }
        self.paused = false;
        let Some(r) = self.range.clone() else { return };
        // The box (the review, 2026-12-02): nothing changed, nothing lost,
        // the Trial or result on screen stays; changed gear lays a fresh
        // box, so the upgrades reach its rules too and the numbers that
        // follow are a fair start.
        if let Some(spec) = self.range_box.as_ref().map(|rb| rb.spec) {
            if self.args.range.as_ref() == Some(&r) {
                // A Trial's result stays up, paused, as it was.
                self.paused = self.range_box.as_ref().is_some_and(|rb| rb.trial == super::rangebox::Trial::Done);
                return;
            }
            self.args.range = Some(r);
            self.range_fresh(spec);
            return;
        }
        if let Some(g) = self.game.as_mut() {
            let mut rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
            r.round_rules(&mut rr);
            g.rounds = Rounds::new(r.squad_cards(), rr);
            let gun = r.carried();
            for q in 0..g.squads.len() {
                g.apply(Cmd::Arm(q as u8, Some(gun)));
                g.apply(Cmd::Load(q as u8, None));
            }
        }
        let cards: Vec<String> = r.squad_cards().iter().map(|c| c.title()).collect();
        let what = if cards.is_empty() { format!("{}, no cards: plain shots", draw::capital(&r.carried().title())) } else { format!("{}: {}", draw::capital(&r.carried().title()), cards.join(", ")) };
        self.hud.alert(&what, None, theme::ACCENT);
        self.args.range = Some(r);
        // The range's numbers start again on the new gear.
        self.range_rearmed();
    }

    /// The loadout panel is up over a run's planet (`Run::field`).
    pub(super) fn fielding(&self) -> bool {
        self.armory && self.run.as_ref().is_some_and(|r| r.field)
    }

    /// H on a run's planet (owner, 2026-11-19 19:22Z: "A key (or a HUD
    /// button) opens the loadout panel and pauses the game"): the shop's
    /// page with only the guns and cards owned, nothing for sale, showing
    /// the loadout the commanded squad uses, the planet paused under it.
    pub(super) fn open_loadouts(&mut self) {
        self.open_panel(None);
    }

    /// The loadout panel, or with `sale` (whole store, points in) the
    /// endless mode's shop between waves on it (`Run::endless_sale`).
    pub(super) fn open_panel(&mut self, sale: Option<(bool, u32, u32)>) {
        if self.args.run.is_none() || self.in_menu() {
            return;
        }
        let Some((base, _)) = self.base.clone() else { return };
        let Some(g) = self.game.as_ref() else { return };
        let q = g.active.or_else(|| g.live_squads().first().copied()).unwrap_or(0);
        let l = g.squads.get(q).map_or(0, |s| s.loadout as usize);
        // The run as the planet has it (`args.run`), the menu's copy too.
        let Some(mut r) = self.args.run.clone() else { return };
        r.field = true;
        if let Some((store, pay, held)) = sale {
            r.endless_sale(store, pay, held);
        }
        r.field_squad = Some((q as u8, l));
        self.field_was = l;
        self.field_paused = self.paused;
        r.edit(l.min(r.loadouts.len() - 1));
        self.run = Some(r);
        let mut menu = self.parked.take().unwrap_or_else(|| start_menu(&base));
        if self.window.is_some() {
            menu.build = Some(build_page(&self.memory));
        }
        self.menu = Some(menu);
        self.set_armory(true);
        self.paused = true;
        self.show_shop();
    }

    /// Back to the planet from the loadout panel: every squad armed from
    /// the loadout it uses (the panel's squad from the one picked for it),
    /// the turrets from theirs, at once (no reload, owner 19:22Z), the run
    /// kept for the next shop, play on.
    pub(super) fn close_loadouts(&mut self) {
        self.set_armory(false);
        if let Some(mut m) = self.menu.take() {
            m.shop = None;
            m.show(Page::Main);
            self.parked = Some(m);
        }
        // Paused as before it (P then H then Esc stays paused).
        self.paused = self.field_paused;
        let Some(r) = self.run.as_mut() else { return };
        r.field = false;
        r.sale = None;
        let chosen = r.field_squad.take();
        let r = r.clone();
        let before = self.args.run.replace(r.clone());
        let Some(g) = self.game.as_mut() else { return };
        // What the endless mode's store sold lands at once (the run's
        // upgrades are otherwise read as a planet lands).
        if let Some(b) = before.filter(|_| r.endless) {
            crate::endless_shop::land_upgrades(g, &b, &r);
        }
        // The army's round, keeping what is live (`Rounds::set_round`).
        g.rounds.set_round(r.squad_cards(), r.budget());
        // Only a squad given another loadout (`Pick::SquadUses`), and its
        // links, change: opening and closing set every linked squad to the
        // commanded one's (review, 2026-11-20).
        if let Some((q, l)) = chosen.filter(|c| c.1 != self.field_was) {
            // The squad and every squad linked with it.
            for o in g.linked(q as usize) {
                if let Some(s) = g.squads.get_mut(o) {
                    s.loadout = l as u8;
                }
            }
        }
        arm_squads(g, &r);
        let names: Vec<String> = r.cards_of(chosen.map_or(0, |c| c.1)).iter().map(|c| c.title()).collect();
        let l = chosen.map_or(0, |c| c.1);
        let what = format!("{}: {}", r.loadout_name(l), if names.is_empty() { "no cards, plain shots".to_string() } else { names.join(", ") });
        self.hud.alert(&what, None, theme::ACCENT);
        self.save_run();
    }

    /// The shop page, filled from the run (the menu up, its dish behind).
    pub(super) fn show_shop(&mut self) {
        if self.ranging() {
            return self.show_armory();
        }
        let Some(r) = self.run.as_mut() else { return };
        // A fork ahead: the star map first (2026-11-26), its shop after.
        if r.choosing() && !r.field {
            if let Some(m) = self.menu.as_mut() {
                m.stars = Some(star_view(r));
                m.shop = None;
                m.run_live = true;
                if m.page != Page::Stars {
                    m.show(Page::Stars);
                }
            }
            self.save_run();
            return;
        }
        if let Some(m) = self.menu.as_mut() {
            m.stars = None;
            r.dev = m.option("dev").is_some_and(|o| o.value() == "on");
            if let Some(t) = self.trial.as_mut() {
                t.run.dev = r.dev;
            }
            m.shop = Some(shop_with(r, self.trial.as_ref()));
            m.run_live = true;
            if m.page != Page::Shop {
                m.show(Page::Shop);
            }
        }
        // Each buy, move and pick in the shop comes back through here.
        self.save_run();
    }

    /// The run saved when the game last closed, as the run under way (the
    /// main menu's "Back to the run"). A save that does not read is moved
    /// aside to `run-unreadable.txt` with a word on the menu, never
    /// overwritten unseen.
    pub(super) fn load_run(&mut self) {
        // The runs that ended, for the Past runs page.
        self.load_runs();
        let Some(p) = self.run_file.clone() else { return };
        let Ok(text) = std::fs::read_to_string(&p) else { return };
        let note = match Run::from_save(&text) {
            Ok(r) if !r.over => {
                let (depth, line) = (r.depth, r.line());
                self.run_saved = text;
                self.run = Some(r);
                if self.planet_saved().is_some() {
                    format!("Your run is saved mid-planet {depth} ({line}): Back to the run carries on where you left")
                } else {
                    format!("Your run is saved on planet {depth} ({line}): Back to the run carries on")
                }
            }
            Ok(_) => {
                let _ = std::fs::remove_file(&p);
                return;
            }
            Err(e) => {
                let aside = p.with_file_name("run-unreadable.txt");
                let _ = std::fs::rename(&p, &aside);
                eprintln!("larder-world: the saved run did not load ({e}); moved to {}", aside.display());
                format!("The saved run could not be read ({e}); it was moved to {}", aside.display())
            }
        };
        if let Some(m) = self.menu.as_mut() {
            m.run_live = self.run.is_some();
            m.notice = Some(note);
        }
    }

    /// The runs that ended and the run saved, read as the window opens,
    /// and the endless game saved.
    pub(super) fn load_saves(&mut self) {
        self.load_run();
        self.note_endless();
    }

    /// **Saves the run** to its file (`run_file`) if it changed since the
    /// last write, or deletes the file once there is no run under way (given
    /// up, lost or won). Called wherever the run changes (landing, each buy
    /// in the shop, the loadout panel closing, a planet's end) and on
    /// quitting, and every few seconds as a net (`autosave`). Written to a
    /// side file and renamed over the save, so a crash mid-write leaves the
    /// last good save.
    pub(super) fn save_run(&mut self) {
        let Some(p) = self.run_file.clone() else { return };
        // An endless game is not saved, and a run held aside meanwhile
        // keeps its own save (`App::held_run`).
        if self.endless_on() {
            return;
        }
        // The run in the shop, or as it landed on the planet being played;
        // the loadout panel's copy is the window's until it closes.
        let live = self.run.as_ref().filter(|r| !r.over && !r.range && !r.field).or(self.args.run.as_ref().filter(|r| !r.over && self.run.is_some()));
        let Some(r) = live else {
            self.drop_planet();
            if !self.run_saved.is_empty() || p.exists() {
                if let Err(e) = std::fs::remove_file(&p).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }) {
                    eprintln!("larder-world: the finished run's save was not removed ({}: {e})", p.display());
                }
                self.run_saved.clear();
            }
            return;
        };
        let text = r.save_text();
        if text == self.run_saved {
            return;
        }
        match write_save(&p, &text) {
            Ok(()) => self.run_saved = text,
            Err(e) => eprintln!("larder-world: the run was not saved ({e})"),
        }
    }

    /// The save as a net, every few seconds of the window's time.
    pub(super) fn autosave(&mut self) {
        if self.run_file.is_none() || self.run_checked.is_some_and(|t| t.elapsed().as_secs_f32() < AUTOSAVE_SECS) {
            return;
        }
        self.run_checked = Some(Instant::now());
        self.save_run();
    }

    /// An endless game is the window's run now (`Run::endless`).
    pub(super) fn endless_on(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.endless)
    }

    /// The end screen's carry-on in a run: the level's verdict goes to the
    /// run (a win's points and the next planet; a loss ends it), then the
    /// shop, or the main menu with the run's line when it is over. With
    /// no menu (`menu=0`) the next planet starts at once.
    pub(super) fn carry_on(&mut self) -> Result<(), String> {
        let Some(v) = self.mission.as_ref().and_then(|t| t.verdict) else { return Ok(()) };
        let Some(mut r) = self.args.run.clone() else { return Ok(()) };
        // The endless mode has no next planet: its end is the waves held.
        if r.endless {
            let held = self.game.as_ref().and_then(|g| g.endless.as_ref()).map_or(0, |e| e.held);
            // The beacon fell: nothing to carry on.
            self.drop_endless();
            if self.base.is_none() {
                println!("larder-world: the endless game is over: {held} waves held");
                self.args.run = None;
                self.run = self.held_run.take();
                return Ok(());
            }
            self.back_to_menu()?;
            if let Some(m) = self.menu.as_mut() {
                m.notice = Some(format!("Endless: the beacon fell after {held} wave{} held", if held == 1 { "" } else { "s" }));
            }
            return Ok(());
        }
        // What the squad took from starfall and boss cores (`Game::starfall`).
        r.found(self.game.as_ref().map_or(0, |g| g.starfall.earned()));
        // The slime that ended a lost planet, for the Past runs page.
        let slime = title_case(r.level().tier.name());
        // The planet's contracts (star map, 2026-11-26): each kept one
        // pays before the win's own points.
        let mut kept_line = None;
        if let (Some(g), Some(tr)) = (self.game.as_ref(), self.mission.as_ref()) {
            let broken = g.bosses.ended.iter().filter(|(_, e, _)| *e == slime_mould::mould::larder_world::BossEnd::Broken).count() as u32;
            let o = slime_mould::mould::route::Outcome { won: v.stars > 0, at: v.at, par: g.rules.par, lost: tr.lost() as u32, broken, pumped: g.pumped, found: g.starfall.earned(), rescued: g.rescued() };
            let kept: Vec<String> = r.settle(&o).into_iter().filter(|c| c.1).map(|(c, _, p)| format!("{} +{p}", c.name())).collect();
            if !kept.is_empty() {
                kept_line = Some(format!("Contract kept: {}", kept.join(", ")));
            }
        }
        // Field notes: each combo found on the planet keeps its best count
        // against this slime (`field_notes.rs`).
        if let Some(g) = self.game.as_ref() {
            let at = super::field_notes::Where { run: self.run_file.as_deref().map_or(0, |f| super::runs::load(&super::runs::path_beside(f)).len() as u32 + 1), planet: r.depth, slime: slime.clone() };
            self.notes.ended(g, &at, self.window.is_some());
        }
        if v.stars > 0 {
            r.won(v.stars);
        } else {
            r.lost();
        }
        // Each threat that showed on the planet counts it, beaten or lost
        // (the Slimes met page, `hints::Hints::ended`).
        self.hints.ended(v.stars > 0, self.window.is_some());
        if r.over {
            let why = match (r.victory(), self.game.as_ref()) {
                (true, _) => format!("All {} planets freed, {} of {} stars.", r.stars.len(), r.stars.iter().map(|&s| u32::from(s)).sum::<u32>(), 3 * r.stars.len()),
                (false, Some(g)) => runs::why_lost(v, g, &slime),
                (false, None) => format!("{slime} won planet {}.", r.depth),
            };
            self.keep_run(&r, if r.victory() { "won" } else { "lost" }, why);
        }
        if self.base.is_none() {
            if r.over {
                println!("larder-world: the run is over: {}", r.line());
                self.args.run = None;
                self.run = None;
                return Ok(());
            }
            self.args.seed = r.level().seed;
            self.args.run = Some(r.clone());
            self.run = Some(r);
            return self.start();
        }
        let over = r.over.then(|| if r.victory() { format!("The home world is free: the run is won. {}", r.line()) } else { format!("The run ended on planet {}: {}", r.depth, r.line()) });
        let end = r.over.then(|| run_view(&r));
        self.run = if r.over { None } else { Some(r) };
        self.back_to_menu()?;
        if let Some(m) = self.menu.as_mut() {
            m.run_live = self.run.is_some();
            // The run's end is the Run row's summary (`StartMenu::run_end`,
            // Look D, 11-24); the notice line keeps the words for a film
            // or a screen too small for the summary.
            m.run_end = end;
            m.notice = over.or(kept_line);
        }
        if self.run.is_some() {
            self.show_shop();
        }
        // Won on to the next planet, or over: the save follows.
        self.save_run();
        Ok(())
    }

    /// The pause menu's dev skip (owner 2026-11-30): the planet under way
    /// counts as won with its average pay, as the shop's Skip planet row
    /// (`Run::skip`), and the next planet's shop opens.
    pub(super) fn skip_planet_mid(&mut self) -> Result<(), String> {
        let Some(mut r) = self.args.run.clone().or_else(|| self.run.clone()) else { return Ok(()) };
        if !r.dev || !r.skip() {
            return Ok(());
        }
        self.drop_planet();
        let line = format!("Planet {} skipped (dev): {}", r.depth - 1, r.line());
        self.args.run = Some(r.clone());
        self.run = Some(r);
        self.back_to_menu()?;
        if let Some(m) = self.menu.as_mut() {
            m.run_live = true;
            m.notice = Some(line);
        }
        self.show_shop();
        self.save_run();
        Ok(())
    }

    /// The pause menu's End run, confirmed (owner 2026-11-30: a run could
    /// only be given up in the shop or on the star map, so not at all on
    /// planet 1): the run is given up where it stands, as the shop's Give
    /// up does. It goes on the Past runs page, its save and the planet's
    /// are deleted, and the start menu shows with the run's line.
    pub(super) fn end_run_mid_planet(&mut self) -> Result<(), String> {
        let gone = self.args.run.take().or_else(|| self.run.clone());
        self.run = None;
        if let Some(r) = gone.as_ref().filter(|r| !r.range) {
            let why = format!("Given up on planet {}, with {}.", r.depth, r.line());
            self.keep_run(r, "given up", why);
        }
        self.drop_planet();
        self.back_to_menu()?;
        if let Some(m) = self.menu.as_mut() {
            m.run_live = false;
            m.notice = gone.map(|r| format!("Run given up on planet {}: {}", r.depth, r.line()));
        }
        // No run under way: the save is deleted.
        self.save_run();
        Ok(())
    }

    /// Back to the start menu from play (the Esc menu's or the end
    /// screen's Main menu).
    pub(super) fn back_to_menu(&mut self) -> Result<(), String> {
        self.save_replay();
        // Out of an endless game: it is over, and a run held aside comes
        // back (`StartEvent::Endless`).
        if self.endless_on() {
            self.run = self.held_run.take();
        }
        self.set_armory(false);
        // Out of the slime viewer: the look as saved, not as left.
        if self.viewer.take().is_some() {
            self.args.viewer = false;
            self.tweaks = slime_mould::world::tweaks::Tweaks::load();
            self.reset_look();
        }
        self.menu = self.parked.take();
        if let Some(m) = self.menu.as_mut() {
            m.show(Page::Main);
            m.run_live = self.run.is_some();
            m.shop = None;
        }
        self.note_endless();
        self.open_menu()
    }
}

/// The Planet option's value for the command line's map: its depth when
/// the map is a planet, else the first.
fn planet_now(base: &Args) -> String {
    base.map.as_deref().and_then(|m| slime_mould::mould::levelgen::spec_planet(m, base.seed)).and_then(Result::ok).map_or("1".into(), |p| p.depth.min(8).to_string())
}

/// A seed for a new planet: the clock's, kept to six digits so the title's
/// "seed 482913" can be typed back as `seed=` to play the planet again.
pub(super) fn fresh_seed() -> u64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    t % 1_000_000
}

/// Starts the map editor (`larder-edit`, #209) beside this binary.
fn launch_editor() -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = me.with_file_name(format!("larder-edit{}", std::env::consts::EXE_SUFFIX));
    if !exe.exists() {
        return Err("No map editor built: cargo build --release --bin larder-edit".into());
    }
    std::process::Command::new(&exe).current_dir(slime_mould::build::root()).spawn().map(|_| ()).map_err(|e| format!("The map editor did not start: {e}"))
}

/// Every live squad armed from the run's loadout it uses (`Squad::loadout`,
/// `Cmd::Arm` and `Cmd::Load`, so a replay keeps it), and the turrets from
/// theirs (`Run::turret_cards`), and the devices from theirs
/// (`Run::body_cards`). A loadout past the run's (an old replay)
/// is the first.
pub(super) fn arm_squads(g: &mut Game<GpuWorld>, r: &Run) {
    for q in g.live_squads() {
        let l = (g.squads[q].loadout as usize).min(r.loadouts.len() - 1);
        g.apply(Cmd::Arm(q as u8, Some(r.squad_gun(l))));
        g.apply(Cmd::Load(q as u8, Some(rounds::Deck::new(&r.cards_of(l)))));
    }
    let t = r.turret_cards();
    g.apply(Cmd::Load(slime_mould::mould::larder_world::TURRET_DECK, (!t.is_empty()).then(|| rounds::Deck::new(&t))));
    g.apply(Cmd::Arm(slime_mould::mould::larder_world::TURRET_DECK, r.turret_gun()));
    // Each body's cards (gun step E, `Run::body_cards`) as they now
    // stand.
    for kind in slime_mould::mould::bodies::BodyKind::ALL {
        let d = r.body_cards(kind);
        g.apply(Cmd::Load(slime_mould::mould::larder_world::DEVICE_DECKS + kind.tool() as u8, (!d.is_empty()).then(|| rounds::Deck::new(&d))));
    }
    // Which bodies go off on their own (gun step E4).
    g.apply(Cmd::Auto(r.autocast()));
    // The turret designs and their cards (2026-11-27).
    g.arm_designs(r);
    // Turrets on a loadout of their own (`Building::loadout`) take its
    // cards, and a turret its gun (2026-11-27), as they now stand.
    for b in 0..g.buildings.len() {
        if let Some(l) = g.buildings[b].loadout.filter(|_| g.buildings[b].alive) {
            let l = (l as usize).min(r.loadouts.len() - 1);
            g.apply(Cmd::TurretLoad(b as u32, Some(l as u8), Some(rounds::Deck::new(&r.turret_deck_of(l)))));
            if g.buildings[b].kind == slime_mould::mould::larder_world::Kind::Turret {
                g.apply(Cmd::TurretArm(b as u32, r.turret_gun_of(l)));
            }
        }
    }
}

/// Seconds between the window's checks that the run's save is current
/// (`App::autosave`): each check costs a few hundred bytes of text, and a
/// write only when the run changed.
pub(super) const AUTOSAVE_SECS: f32 = 5.0;

/// Where the run is saved: `run.txt` beside the settings file
/// (`settings::path`: `%APPDATA%\Larder World` on Windows), or
/// `LARDER_RUN=PATH`.
pub(super) fn run_save_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("LARDER_RUN").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p));
    }
    Some(settings::path()?.with_file_name("run.txt"))
}

/// Writes `text` to a side file and renames it over `p`.
pub(super) fn write_save(p: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let tmp = p.with_extension("txt.new");
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, p).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod glance_tests {
    /// The shop's planet glance (Look D, 11-21) holds the whole planet:
    /// every cell coloured, its crystals, a nest and the landing, all on
    /// the map; and a second ask for the same planet is the same glance.
    #[test]
    fn the_glance_holds_the_planet() {
        for depth in 1..=4 {
            let g = super::glance_of(7, depth);
            assert_eq!(g.w, 96, "planet {depth}");
            assert_eq!(g.cells.len(), g.w * g.h, "planet {depth}");
            assert!(g.crystals.len() >= 6 && !g.moulds.is_empty() && g.landing.is_some(), "planet {depth}: {} crystals, {} nests", g.crystals.len(), g.moulds.len());
            let on = |x: f32, y: f32| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
            assert!(g.crystals.iter().all(|&(x, y, _)| on(x, y)) && g.moulds.iter().all(|&(x, y)| on(x, y)), "planet {depth}: a mark off the map");
            assert_eq!(super::glance_of(7, depth), g, "planet {depth}: the kept glance differs");
        }
    }
}


#[cfg(test)]
mod body_bar_tests {
    use super::body_bars;
    use slime_mould::mould::bodies::{Body, BodyKind};

    /// A device body's rolls read as four bars, an offer of an owned kind
    /// as the owned one's value then its own (second polish pass, 11-24).
    #[test]
    fn a_body_reads_as_four_bars() {
        let plain = Body::plain(BodyKind::Grenade);
        let b = body_bars(&plain, None);
        assert_eq!(b.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Reach", "Cooldown", "Card slots", "Budget"]);
        assert_eq!(b[0].2, "24");
        assert!(b.iter().all(|x| (0.0..=1.0).contains(&x.1)));
        let better = Body { reach: 31.0, cool: 0.9, ..plain };
        let b = body_bars(&better, Some(&plain));
        assert_eq!(b[0].2, "24 \u{2192} 31");
        assert_eq!(b[1].2, "20 s \u{2192} 18 s", "the Grenade's 20 s blast cooldown times the roll");
        assert_eq!(b[2].2, "2");
        assert!(b[1].1 > body_bars(&plain, None)[1].1, "a shorter cooldown fills more");
    }
}
