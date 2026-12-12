//! **The Experiments tab's data** (the Engine and tools lane, 2026-11-17):
//! the declared switches (`slime_mould::build::switches`) as options of
//! the start menu, and the menu's picks as a round's keys. The Look and
//! interface lane draws the tab (`menu.rs`, `start.rs`); this file only
//! says what is on it and what a pick sets.
//!
//! A pick lasts until the game closes, as every option but the UI size
//! does: each launch starts on the default game, so what is on is never a
//! leftover from last week (owner, 11-17: features left switched off are a
//! problem because he can't tell what is on or off). `try=NAME` on the
//! command line presets one (`play-new-slime.cmd` did, until the two rows
//! it turned on became every planet's on 11-17 and the script went).

use super::*;
use slime_mould::build::switches::{self, Switch, SWITCHES};
use slime_mould::world::start::{Opt, StartMenu};
use slime_mould::world::ui::{ExpInfo, Experiment};

/// What a round's keys make of switch `s`: the name of its choice, its
/// default's when nothing of it is set, or "custom" for a film's own
/// numbers.
fn now(keys: &[(String, String)], s: &Switch) -> &'static str {
    switches::state(keys).into_iter().find(|(o, _)| o.key == s.key).map_or(s.default, |(_, c)| c)
}

/// The switches a pick of which must wait for a new round: their keys are
/// read only when the slime lands. The slime size rule sets the springs
/// and the ceiling from the crystals at landing (`ceiling.rs`).
/// The rock and cliff rows (12-05) build the planet, so they wait for the
/// next one (Restart, the next planet).
const AT_LANDING: &[&str] = &["counted_ceiling", "rock_shape", "cliffs", "rock_water", "shoot_down", "old_rock"];

/// **A pick of switch `s` takes effect at once in play** (owner
/// 2026-12-04 17:31Z: "Why do experiments have to restart the match. Can
/// they not be changed mid-match?"). Until then only the window's own keys
/// (`win:`, shake and hit-stop) were live and every engine setting or rule
/// waited for Restart, because the round reads them when it is built. But
/// the engine writes its settings to the GPU every frame
/// (`Engine::write_params`, with every buffer a switch uses made up front)
/// and the rules are read every step, so a pick can go straight onto the
/// running game (`App::pick_live`). Only a switch read at landing
/// (`AT_LANDING`) still waits.
pub(super) fn live(s: &Switch) -> bool {
    !AT_LANDING.contains(&s.key)
}

/// An engine setting a switch sets, as the running game has it (`None`:
/// not one this file knows; `pick_live` then takes 0 as its value off).
fn engine_get(s: &slime_mould::gpu::Settings, key: &str) -> Option<f32> {
    Some(match key {
        "crystal_regrow" => s.crystal_regrow,
        "stream" => s.stream,
        "stream_lanes" => s.stream_lanes,
        "prey_life" => s.prey_life,
        "prey_news" => s.prey_news,
        "prey_charge" => s.prey_charge,
        "prey_rally" => s.prey_rally,
        "spring_auto" => s.spring_auto,
        _ => return None,
    })
}

/// What the Experiments cards say of `s`.
fn info(s: &Switch) -> ExpInfo {
    ExpInfo { lane: s.lane.name().into(), since: s.since.into(), sees: s.sees.into(), why_off: s.why_off.into(), live: live(s) }
}

/// One option a switch, preset from the command line's keys.
pub(super) fn options(base: &Args) -> Vec<Opt> {
    SWITCHES.iter().map(|s| Opt::new(&s.opt_key(), s.label, &s.names(), s.default, now(&base.keys, s), &format!("{}. Not on yet: {}", s.sees, s.why_off)).in_tab("Experiments").experiment(info(s))).collect()
}

/// **The pause menu's Experiments page** (2026-11-19): each switch as the
/// round's keys play it, and the pick in `next` that waits for the next
/// round, in the list's order (a row's index is its `SWITCHES` index).
pub(super) fn rows(keys: &[(String, String)], next: &[(&'static str, &'static str)]) -> Vec<Experiment> {
    SWITCHES
        .iter()
        .map(|s| {
            let mut choices = s.names();
            let at_name = now(keys, s);
            if !choices.contains(&at_name) {
                choices.push(at_name);
            }
            let find = |n: &str| choices.iter().position(|c| *c == n).unwrap_or(0);
            let at = find(at_name);
            let next = next.iter().find(|(k, _)| *k == s.key).map(|(_, c)| find(c)).filter(|&k| k != at);
            Experiment { key: s.key.into(), label: s.label.into(), choices: choices.iter().map(|c| c.to_string()).collect(), default: find(s.default), at, next, info: info(s) }
        })
        .collect()
}

/// Puts choice `c` of switch `s` on a round's keys: the keys any of its
/// choices set come off, then `c`'s go on (the default's are none).
pub(super) fn set_choice(keys: &mut Vec<(String, String)>, s: &Switch, c: &switches::Choice) {
    keys.retain(|(k, _)| !s.choices.iter().any(|o| o.keys.iter().any(|(n, _)| n == k)));
    keys.extend(switches::keys_of(c));
}

impl App {
    /// **A pick on the pause menu's Experiments page**: switch `row` of
    /// the list to its choice `choice`, as the page numbers them
    /// (`rows`). A live switch (`live`: shake and hit-stop) plays it at
    /// once; any other waits in `exp_next` for the next round this window
    /// starts (Restart, the next planet, N), which `start` puts on its
    /// keys. Either way the start menu kept under play (`parked`) takes
    /// it too, so the rounds it starts after play it: a pick lasts until
    /// the game closes, as one on the Options page does.
    pub(super) fn pick_experiment(&mut self, row: usize, choice: usize) -> Result<(), String> {
        let rows = rows(&self.args.keys, &self.exp_next);
        let (Some(s), Some(e)) = (SWITCHES.get(row), rows.get(row)) else { return Ok(()) };
        let Some(c) = e.choices.get(choice).and_then(|n| s.choice(n)) else { return Ok(()) };
        if let Some(o) = self.parked.as_mut().and_then(|m| m.options.iter_mut().find(|o| o.key == s.opt_key())) {
            if let Some(k) = o.choices.iter().position(|n| n == c.name) {
                o.at = k;
            }
        }
        self.exp_next.retain(|(k, _)| *k != s.key);
        if live(s) {
            let was_default = now(&self.args.keys, s) == s.default;
            self.pick_live(s, c, was_default);
            set_choice(&mut self.args.keys, s, c);
            // Back to the window's own defaults first: the off choice
            // sets no keys, so it would leave the last pick's standing.
            let plain = Args::default();
            for name in s.choices.iter().flat_map(|o| o.keys.iter()).filter_map(|(k, _)| k.strip_prefix(switches::WINDOW_KEY)) {
                reset_window_key(&mut self.args, &plain, name);
            }
            for (k, v) in c.keys {
                if let Some(name) = k.strip_prefix(switches::WINDOW_KEY) {
                    set_window_key(&mut self.args, name, v)?;
                }
            }
        } else if now(&self.args.keys, s) != c.name {
            self.exp_next.push((s.key, c.name));
        }
        Ok(())
    }

    /// **A live pick onto the running game** (`live`): every engine
    /// setting and rule any of the switch's choices sets goes back to what
    /// the round had with the switch at its default, then the choice's
    /// keys go on. What the round had is read the first time a switch is
    /// picked in a round, while it is still at its default
    /// (`was_default`), and kept in `exp_base` until the next round; a
    /// round that began with it on takes the rules' defaults and 0 for an
    /// engine setting (every engine key a switch sets is 0 off).
    ///
    /// A replay of the round does not see the pick (the play log's
    /// `switches=` is the round's start); a round played with one is
    /// replayed with its start's switches.
    fn pick_live(&mut self, s: &Switch, c: &switches::Choice, was_default: bool) {
        let Some(g) = self.game.as_mut() else { return };
        let keys: Vec<&str> = s.choices.iter().flat_map(|o| o.keys.iter()).map(|(k, _)| *k).filter(|k| !k.starts_with(switches::WINDOW_KEY)).collect();
        let plain = slime_mould::mould::larder_world::Rules::default();
        for &k in &keys {
            if self.exp_base.iter().any(|(b, _)| b == k) {
                continue;
            }
            let v = match k.strip_prefix(switches::RULE_KEY) {
                Some(name) if was_default => g.rules.get(name),
                Some(name) => plain.get(name),
                None if was_default => engine_get(&g.world.s, k),
                None => None,
            };
            self.exp_base.push((k.to_string(), v.unwrap_or(0.0)));
        }
        let set = |g: &mut Game<GpuWorld>, k: &str, v: &str| match k.strip_prefix(switches::RULE_KEY) {
            Some(name) => {
                if let Ok(x) = v.parse::<f32>() {
                    g.rules.set(name, x);
                }
            }
            None => {
                let _ = slime_mould::gpu::set(&mut g.world.s, k, v);
            }
        };
        for (k, v) in self.exp_base.iter().filter(|(k, _)| keys.contains(&k.as_str())) {
            set(g, k, &v.to_string());
        }
        for (k, v) in c.keys.iter().filter(|(k, _)| !k.starts_with(switches::WINDOW_KEY)) {
            set(g, k, v);
        }
        // What the view draws only while a switch is on (`wire_view`): the
        // veins of the streaming body and the prey trail.
        if let Some(v) = self.view.as_mut() {
            let e = &g.world.e;
            v.set_veins(if g.world.s.stream > 0.0 && g.world.s.stream_lanes > 0.0 { 1.0 } else { 0.0 });
            v.set_prey(g.world.s.prey_life > 0.0, Some((&e.state, e.prey_fresh_steps(&g.world.s))));
        }
    }

    /// The picks waiting for a new round, onto its keys (`start`).
    pub(super) fn take_experiments(&mut self) {
        // A new round reads its own values (`pick_live`).
        self.exp_base.clear();
        for (key, choice) in std::mem::take(&mut self.exp_next) {
            if let Some((s, c)) = switches::find(key).and_then(|s| s.choice(choice).map(|c| (s, c))) {
                set_choice(&mut self.args.keys, s, c);
            }
        }
    }
}

/// The menu's picks over the command line's keys in `a`. A switch the
/// menu moved loses the keys the command line gave it; then every switch
/// off its default sets its choice's keys (in the list's order, so where
/// two rows share a key the later row's value stands, as `try=` does).
pub(super) fn apply(a: &mut Args, base: &Args, menu: &StartMenu) {
    let pick = |s: &Switch| menu.option(&s.opt_key()).map(|o| o.value().to_string());
    let moved: Vec<&Switch> = SWITCHES.iter().filter(|s| pick(s).is_some_and(|v| v != now(&base.keys, s))).collect();
    a.keys.retain(|(k, _)| !moved.iter().any(|s| s.choices.iter().any(|c| c.keys.iter().any(|(n, _)| n == k))));
    for s in SWITCHES {
        if let Some(c) = pick(s).and_then(|v| s.choice(&v)) {
            // A switch the menu left alone keeps the command line's keys.
            if moved.iter().any(|m| m.key == s.key) || c.name != s.default {
                a.keys.extend(switches::keys_of(c));
            }
        }
    }
}

/// The window keys a switch may set (`the_switches_window_keys_are_read`
/// holds the list to these). `setlook`, the set slime's look, was one to
/// 2026-11-18 (amber is what the game draws), and `shake` and `hitstop`,
/// the camera's shake and the freeze on a hit, to 2026-11-20, when they
/// went on in the game (the owner's card: "Turn them on"); they are
/// films' tools now (`shake=0 hitstop=0`), and `set_window_key` still
/// reads them for a row that wants them back. Since 2026-12-05 the rock
/// and cliff rows' (the owner, 15:47Z: "Add all these changes you made
/// today as experiments"): the window builds the planet, so they are its
/// keys (`Args::gen`, `Args::solid_faces`); no command line key of their
/// own, `try=` sets them. `App::start` puts them back to the window's own
/// before each round's keys.
pub(super) const WINDOW_KEYS: [&str; 6] = ["rock_bands", "cliffs", "wet_rock", "slab_rock", "bare_rock", "solid_faces"];

/// Window key `name` back to its value in `plain` (the window's own
/// default, `Args::default()`).
pub(super) fn reset_window_key(a: &mut Args, plain: &Args, name: &str) {
    match name {
        "shake" => a.shake = plain.shake,
        "hitstop" => a.hitstop = plain.hitstop,
        "rock_bands" => a.gen.bands = plain.gen.bands,
        "cliffs" => a.gen.cliffs = plain.gen.cliffs,
        "wet_rock" => a.gen.wet_rock = plain.gen.wet_rock,
        "slab_rock" => a.gen.slab = plain.gen.slab,
        "bare_rock" => a.gen.bare = plain.gen.bare,
        "solid_faces" => a.solid_faces = plain.solid_faces,
        _ => {}
    }
}

/// Sets window key `name` (a switch's `win:NAME`) on a round's args
/// (`App::start`, before the round is built).
pub(super) fn set_window_key(a: &mut Args, name: &str, v: &str) -> Result<(), String> {
    let bad = |e: &dyn std::fmt::Display| format!("{}{name}={v}: {e}", switches::WINDOW_KEY);
    match name {
        "shake" => a.shake = v.parse().map_err(|e| bad(&e))?,
        "hitstop" => a.hitstop = v.parse().map_err(|e| bad(&e))?,
        "rock_bands" | "cliffs" | "wet_rock" | "slab_rock" | "bare_rock" => {
            a.gen.set(name, v.parse().map_err(|e| bad(&e))?);
        }
        "solid_faces" => a.solid_faces = v.parse::<f32>().map_err(|e| bad(&e))? > 0.5,
        _ => return Err(format!("{}{name}: the window reads no such key (it reads {})", switches::WINDOW_KEY, WINDOW_KEYS.join(", "))),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use slime_mould::build::switches::WINDOW_KEY;
    use slime_mould::world::start::StartEvent;
    use crate::bench::{gpu, offscreen};

    #[test]
    fn the_switches_window_keys_are_read() {
        for s in SWITCHES {
            for (k, v) in s.choices.iter().flat_map(|c| c.keys.iter()) {
                if let Some(name) = k.strip_prefix(WINDOW_KEY) {
                    assert!(WINDOW_KEYS.contains(&name), "switch {}: the window reads no key {k}", s.key);
                    set_window_key(&mut Args::default(), name, v).unwrap_or_else(|e| panic!("switch {}: {e}", s.key));
                }
            }
        }
        for k in WINDOW_KEYS {
            assert!(set_window_key(&mut Args::default(), k, "1").is_ok(), "{k}");
        }
        assert!(set_window_key(&mut Args::default(), "nope", "1").is_err());
    }

    /// The window's own command-line keys on 2026-11-17 that are not
    /// switches: what sets a round up (map, seed, run, mode, gun), the
    /// films' and the bench's tools (look, at, hand, boom, turret, bench),
    /// and numbers a film forces for a picture (crater, wade, spray, aim).
    const TOOLS: &str = "map seed scale walkers mission run range dev grow mode crater scent follow boss_look core_pull bullet own mass shape wade real sink spray aim gun ammo look ui menu hand rounds sound voice at bench fps stamps grid fast passes viewpasses settle squad1 spread holes select drag scroll card hover bank set centre cut turret turret2 mortar sprayer hunter lure pump outpost siren wall boss load try crustlook watch tload tgun tfam boom light lure_mark trail cross fencepick necks cutsquad screen shake hitstop";

    /// **No switch hides as a window key** (the plan's rule 3: "A switch
    /// that exists only as a command-line key is not allowed"). The
    /// engine's and the rules' keys are held by the library's
    /// `no_switch_is_undeclared`; this holds the window's own: every key
    /// `main` reads is a tool on the list above or a declared switch's
    /// window key (`WINDOW_KEYS`), so a new one is a written choice.
    #[test]
    fn no_window_key_is_an_undeclared_switch() {
        let src = include_str!("main.rs");
        let from = src.find("    for a in std::env::args().skip(1) {").expect("main's argument loop");
        let to = src[from..].find("// Any other key is an engine setting").expect("the loop's last arm") + from;
        let mut keys: Vec<&str> = Vec::new();
        for l in src[from..to].lines() {
            // The loop's own arms sit at twelve spaces: `"a" | "b" => ...`.
            let Some(arm) = l.strip_prefix("            \"").filter(|_| l.contains("=>")) else { continue };
            keys.extend(arm.split("=>").next().unwrap_or("").split('"').step_by(2).filter(|k| !k.is_empty()));
        }
        assert!(keys.len() >= 60 && keys.contains(&"map") && keys.contains(&"try"), "{} keys read from main: has its loop changed shape?", keys.len());
        // The Engine and tools lane's own keys (`version`: print the build
        // and quit, for CI), kept apart from TOOLS so that lanes editing
        // that line and this lane do not conflict.
        const ENGINE_TOOLS: &str = "version runbot";
        // The gun lab's research keys (`gunlab=` with `deck=`, `arena=`,
        // `tail=`: one deck on a run planet, printing one line).
        const LAB_TOOLS: &str = "gunlab deck arena tail";
        // The strategy league's keys (`league=` with `plan=`: one plan on a
        // run planet, printing one line; `league.rs`), and `size=F` (a run
        // level's slime F times its size, 11-24: Enemy's lever for a
        // planet's size, measured before it lands as a number in `run.rs`,
        // as `set=` measures a rule), and the league's save and branch
        // (`save_at=`/`saves=`, `branch=` with `alts=`, `reps=`,
        // `horizon=`: 11-30, `league/saves.rs`, `strat/branch.rs`), and
        // `decided=SHARE:SECS` (11-30: a training run's league game ended
        // once the slime is as good as beaten, `league::play`; off by
        // default, and never a rule of the game), and `rewind=SECS` (12-01:
        // a league game's disaster saves, `league/saves.rs`), and
        // `ahead=SECS[:EVERY[:ALTS]]` (12-03: the look-ahead bot, a league
        // game's posture chosen by playing each from a save; a bot test,
        // never a rule of the game).
        const BOT_TOOLS: &str = "league plan size save_at saves branch alts reps horizon decided rewind ahead";
        // The slime viewer's key (`viewer=PLANET`: a planet set up for
        // spawning and tuning, `viewer.rs`; the default game never reads it).
        const VIEWER_TOOLS: &str = "viewer";
        // The performance thread's key (`detail=auto|full|half`: the
        // Options page's World detail, for the bench and films at a size;
        // the same picture of the world at fewer pixels, not a switch).
        const PERF_TOOLS: &str = "detail";
        // The endless mode's key (`endless=SEED`, 12-01: the main menu's
        // Endless game on that seed, as `run=` sets up a run; a round, not
        // a switch).
        const ENDLESS_TOOLS: &str = "endless";
        // The gun range's box (`box=SHAPE,DIST,...`, 12-01: which layout
        // the range's round lays, `range_box::Spec::parse`; a round, not a
        // switch).
        const RANGE_TOOLS: &str = "box";
        // The shop's test fight (`testfight=DEPTH:SEED` with `gun=` and
        // `deck=`, 12-02: one gun's hidden fight printed, `testfight.rs`;
        // a measurement, not a switch).
        const SHOP_TOOLS: &str = "testfight";
        let tools: Vec<&str> = TOOLS.split(' ').chain(ENDLESS_TOOLS.split(' ')).chain(RANGE_TOOLS.split(' ')).chain(SHOP_TOOLS.split(' ')).chain(ENGINE_TOOLS.split(' ')).chain(LAB_TOOLS.split(' ')).chain(BOT_TOOLS.split(' ')).chain(VIEWER_TOOLS.split(' ')).chain(PERF_TOOLS.split(' ')).collect();
        let declared: Vec<&str> = SWITCHES.iter().flat_map(|s| s.choices.iter()).flat_map(|c| c.keys.iter()).filter_map(|(k, _)| k.strip_prefix(WINDOW_KEY)).collect();
        for k in keys {
            if WINDOW_KEYS.contains(&k) {
                assert!(declared.contains(&k), "window key {k} is a switch's (WINDOW_KEYS) but no row of SWITCHES sets win:{k}: declare its row in src/build/switches.rs, or move it to TOOLS if it is a film's tool");
            } else {
                assert!(tools.contains(&k), "\n\nThe window reads a new key, `{k}`. If it turns on something the default game does not play, it is a switch: add it to WINDOW_KEYS and set_window_key here, and declare its row in src/build/switches.rs with the key `win:{k}`, so the Experiments tab lists it. If it only sets a round up or serves a film or the bench, add it to TOOLS in this test.\n");
            }
        }
    }

    /// The menu's Experiments tab: one row a switch at its default, a pick
    /// sets its keys on the round (a run's too, which is `round_args`
    /// under `run_args`), a pick moved back takes the command line's keys
    /// off again, and `try=` presets a row.
    #[test]
    fn the_experiments_tab_sets_a_rounds_keys() {
        let bare = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
        let mut menu = start_menu(&bare);
        let turn = |menu: &mut StartMenu, key: &str, to: &str| {
            let o = menu.options.iter_mut().find(|o| o.key == format!("{}{key}", switches::OPT_KEY)).unwrap_or_else(|| panic!("no row for {key}"));
            o.at = o.choices.iter().position(|c| c == to).unwrap_or_else(|| panic!("{key} has no choice {to}"));
        };
        for s in SWITCHES {
            let o = menu.option(&s.opt_key()).unwrap_or_else(|| panic!("no row for {}", s.key));
            assert!(o.is_default() && o.tab == "Experiments" && o.value() == s.default, "{}: {o:?}", s.key);
        }
        let plain = round_args(&bare, false, &menu, &StartEvent::Sandbox);
        assert_eq!(switches::log_word(&plain.keys), "none");
        // The row this plays is the one left since the Enemy lane settled
        // the 11-17 list (the far smell, the trap and the crust, which this
        // test turned until then, are no longer rows), the free recruits
        // left it (11-18) and shake and hit-stop went on (11-20).
        turn(&mut menu, "crystal_regrow", "on");
        let a = round_args(&bare, false, &menu, &StartEvent::Sandbox);
        assert_eq!(switches::log_word(&a.keys), "crystal_regrow:on");
        assert!(a.keys.contains(&("crystal_regrow".into(), "0.001".into())));
        let run = run_args(&bare, &menu, &Run::new(1));
        assert_eq!(switches::log_word(&run.keys), "crystal_regrow:on", "a run's planets play the picks");
        // The command line's `try=crystal_regrow` presets the row; turning
        // it off in the menu takes its keys off the round.
        let mut cli = bare.clone();
        cli.keys.extend(switches::keys_of(switches::parse_try("crystal_regrow").unwrap().1));
        let mut menu = start_menu(&cli);
        assert_eq!(menu.option("exp:crystal_regrow").map(|o| o.value()), Some("on"));
        assert_eq!(switches::log_word(&round_args(&cli, false, &menu, &StartEvent::Sandbox).keys), "crystal_regrow:on");
        turn(&mut menu, "crystal_regrow", "off");
        let a = round_args(&cli, false, &menu, &StartEvent::Sandbox);
        assert_eq!(switches::log_word(&a.keys), "none");
        assert!(!a.keys.iter().any(|(k, _)| k == "crystal_regrow"));
        // A film's own number shows as custom and is left alone.
        let mut film = bare.clone();
        film.keys.push(("crystal_regrow".into(), "0.01".into()));
        let menu = start_menu(&film);
        assert_eq!(menu.option("exp:crystal_regrow").map(|o| o.value()), Some("custom"));
        assert!(round_args(&film, false, &menu, &StartEvent::Sandbox).keys.contains(&("crystal_regrow".into(), "0.01".into())));
    }

    /// **The pause menu's picks** (2026-11-19; live since 2026-12-04, the
    /// owner: "Can they not be changed mid-match?"): crystals refill goes
    /// on the round's keys at once; the slime size rule, read at landing,
    /// waits for the next round, shown as waiting, then is on its keys
    /// after `start`; the start menu kept under play takes each pick.
    #[test]
    fn the_pause_menu_picks_apply_live_or_at_restart() {
        let base = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() };
        let mut app = App::new(base.clone());
        app.parked = Some(start_menu(&base));
        let row = |k: &str| SWITCHES.iter().position(|s| s.key == k).unwrap();
        let pick = |app: &App, k: &str, c: &str| rows(&app.args.keys, &app.exp_next)[row(k)].choices.iter().position(|n| n == c).unwrap();
        assert!(rows(&app.args.keys, &app.exp_next).iter().all(|e| e.at == e.default && e.next.is_none()));
        // Live: on the keys at once, nothing waits.
        let regrow = row("crystal_regrow");
        assert!(live(&SWITCHES[regrow]));
        app.pick_experiment(regrow, pick(&app, "crystal_regrow", "on")).unwrap();
        assert_eq!(switches::log_word(&app.args.keys), "crystal_regrow:on", "crystals refill applies at once");
        assert!(app.exp_next.is_empty());
        assert_eq!(app.parked.as_ref().and_then(|m| m.option("exp:crystal_regrow")).map(|o| o.value()), Some("on"));
        app.pick_experiment(regrow, pick(&app, "crystal_regrow", "off")).unwrap();
        assert_eq!(switches::log_word(&app.args.keys), "none");
        // Read at landing: waits.
        let size = row("counted_ceiling");
        assert!(!live(&SWITCHES[size]));
        let counted = pick(&app, "counted_ceiling", "counted");
        app.pick_experiment(size, counted).unwrap();
        assert_eq!(switches::log_word(&app.args.keys), "none", "the size rule waits for a restart");
        let e = &rows(&app.args.keys, &app.exp_next)[size];
        assert_eq!((e.at, e.next), (e.default, Some(counted)));
        // Picked back before the restart: nothing waits.
        app.pick_experiment(size, e.default).unwrap();
        assert!(app.exp_next.is_empty());
        app.pick_experiment(size, counted).unwrap();
        app.take_experiments();
        assert_eq!(switches::log_word(&app.args.keys), "counted_ceiling:counted");
        assert!(app.exp_next.is_empty() && rows(&app.args.keys, &app.exp_next)[size].next.is_none());
        // The menu's own rounds play it too.
        let menu = app.parked.take().unwrap();
        assert_eq!(switches::log_word(&round_args(&base, false, &menu, &StartEvent::Sandbox).keys), "counted_ceiling:counted");
    }

    /// **A live pick reaches the running game** (2026-12-04): smell and
    /// crystals refill go onto its rules and engine settings mid-round,
    /// and picked back, each returns to what the round had.
    #[test]
    fn a_live_pick_changes_the_running_round() {
        let Some((device, queue)) = gpu() else { return };
        let mut app = offscreen(Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, squads: true, ..Default::default() }, (640, 400), &device, &queue).unwrap();
        app.step(1.0 / 15.0);
        let row = |k: &str| SWITCHES.iter().position(|s| s.key == k).unwrap();
        let g = |app: &App| (app.game.as_ref().unwrap().rules.smell_reach, app.game.as_ref().unwrap().world.s.crystal_regrow);
        let (smell0, regrow0) = g(&app);
        app.pick_experiment(row("smell"), 1).unwrap();
        app.pick_experiment(row("crystal_regrow"), 1).unwrap();
        assert_eq!(g(&app), (30.0, 0.001), "on in the round at once");
        app.step(1.0 / 15.0);
        app.pick_experiment(row("smell"), 0).unwrap();
        app.pick_experiment(row("crystal_regrow"), 0).unwrap();
        assert_eq!(g(&app), (smell0, regrow0), "back to the round's own");
    }

    /// The play log's header names the build and the switches.
    #[test]
    fn the_logs_header_names_the_build_and_the_switches() {
        let mut keys = vec![("panic".to_string(), "1".to_string())];
        keys.extend(switches::keys_of(switches::parse_try("crystal_regrow:on").unwrap().1));
        let extra = log_keys(&keys);
        let head = slime_mould::mould::playlog::Playlog::head("planet:1:7", 7, &[("build", slime_mould::build::build().word())].into_iter().chain(extra).collect::<Vec<_>>());
        let r = slime_mould::mould::playlog::read(&head);
        let get = |k: &str| r.head.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("build").and_then(slime_mould::build::parse).map(|b| b.1), Some(slime_mould::build::build().commit.to_string()));
        assert_eq!(get("switches"), Some("crystal_regrow:on"));
        assert_eq!(get("keys"), Some("panic=1,crystal_regrow=0.001"));
    }
}
