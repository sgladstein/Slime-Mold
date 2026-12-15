use super::*;
use crate::gpu::larder_world::race_settings;
use crate::gpu::Settings;
use crate::mould::larder_world::{shape_keys, Rules};
use crate::mould::rounds::RoundRules;
use crate::mould::run::{does_to_you, enemy_keys, Run, PLANETS};
use crate::mould::tiers::Tier;

/// The keys a setter takes, read from its source: the first name of each
/// `"name" | "alias" => ...` arm (the aliases are the CPU's older names)
/// and each `name == "..."` in the function that starts on the line
/// holding `signature`.
///
/// Why from the source: the setters are hand-written matches with no list
/// of their keys, and turning 300 arms into a table would rewrite the two
/// files every lane's keys land in. `the_scan_finds_the_setters` fails if
/// a setter moves or changes shape, so this cannot silently find nothing.
fn keys_in(source: &str, signature: &str) -> Vec<String> {
    let mut lines = source.lines().skip_while(|l| !l.contains(signature));
    let first = lines.next().unwrap_or_else(|| panic!("no line holds `{signature}`"));
    let end = format!("{}}}", &first[..first.len() - first.trim_start().len()]);
    let mut keys: Vec<String> = Vec::new();
    for l in lines.take_while(|l| *l != end) {
        let t = l.trim_start();
        let found = if let Some(rest) = t.strip_prefix('"') {
            // An arm: a name, then `=>` after it and its aliases.
            let name = rest.split('"').next().unwrap_or("");
            let after = &rest[(name.len() + 1).min(rest.len())..];
            let arm = after.split("=>").next().is_some_and(|pat| after.contains("=>") && pat.chars().all(|c| c == '"' || c == '|' || c == ' ' || c == '_' || c.is_ascii_alphanumeric()));
            arm.then_some(name)
        } else {
            t.split("name == \"").nth(1).and_then(|r| r.split('"').next())
        };
        if let Some(k) = found.filter(|k| !k.is_empty() && !keys.iter().any(|x| x == k)) {
            keys.push(k.to_string());
        }
    }
    keys
}

fn engine_keys() -> Vec<String> {
    keys_in(include_str!("../../gpu/mod.rs"), "pub fn set(s: &mut Settings, key: &str, v: &str)")
}

fn rule_keys() -> Vec<String> {
    // `set`'s own arms (the switches, counts and specials), then the plain
    // numbers it hands to `float_mut` (split out 11-20 so the slime
    // viewer's `Rules::get` reads the same table).
    let src = include_str!("../../mould/larder_world/rules.rs");
    let mut keys = keys_in(src, "pub fn set(&mut self, name: &str, v: f32) -> bool");
    for k in keys_in(src, "fn float_mut(&mut self, name: &str) -> Option<&mut f32>") {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    keys
}

fn round_keys() -> Vec<String> {
    keys_in(include_str!("../../mould/rounds.rs"), "pub fn set(&mut self, name: &str, v: f32) -> bool")
}

#[test]
fn the_scan_finds_the_setters() {
    let (e, r, rr) = (engine_keys(), rule_keys(), round_keys());
    // 11-17: 173 engine keys, 81 rules, 16 round rules.
    assert!(e.len() > 150 && r.len() > 60 && rr.len() > 10, "{} engine keys, {} rules, {} round rules: has a setter changed shape?", e.len(), r.len(), rr.len());
    for k in ["crowd", "far_smell", "crystal_regrow", "plants"] {
        assert!(e.iter().any(|x| x == k), "engine key {k} not found");
    }
    for k in ["last_stand", "unit_paths", "raid_every", "set_block"] {
        assert!(r.iter().any(|x| x == k), "rule {k} not found");
    }
    assert!(rr.iter().any(|x| x == "mind_r"));
    // Every key found is one the setter takes: an arm of some inner match
    // (a value, not a key) would show here.
    let mut s = race_settings(1, 2, 5000);
    for k in &e {
        let took = ["0", "1", "amber", "trail", "game", "spread", "drifter", "off"].iter().any(|v| crate::gpu::set(&mut s, k, v).is_ok());
        assert!(took, "`{k}` was read as an engine key but gpu::set takes no value for it");
    }
    for k in &r {
        assert!(Rules::default().set(k, 1.0), "`{k}` was read as a rule but Rules::set does not take it");
    }
    for k in &rr {
        assert!(RoundRules::default().set(k, 1.0), "`{k}` was read as a round rule but RoundRules::set does not take it");
    }
}

/// The default game's engine settings: the sandbox (shape C on the race
/// world) and every tier on every planet of a run with the planet's keys
/// and what the tier does to you, as the window builds them.
fn default_engines() -> Vec<Settings> {
    let (_, c) = shape_keys("c").expect("shape C");
    let mut base = race_settings(1, 2, 5000);
    for (k, v) in c {
        crate::gpu::set(&mut base, k, v).unwrap();
    }
    let mut out = vec![base.clone()];
    for depth in 1..=PLANETS {
        for tier in Tier::ALL {
            let mut s = base.clone();
            for (k, v) in enemy_keys(crate::mould::run::curve_depth(depth)) {
                crate::gpu::set(&mut s, k, &v).unwrap();
            }
            tier.settings(&mut s).unwrap();
            for &(k, v) in does_to_you(tier).keys {
                crate::gpu::set(&mut s, k, v).unwrap();
            }
            out.push(s);
        }
    }
    out
}

/// The default game's rules: the sandbox's and each planet's of a run.
fn default_rules() -> Vec<Rules> {
    let mut out = vec![Rules::default()];
    for seed in 1..=4 {
        for depth in 1..=PLANETS {
            let mut run = Run::new(seed);
            run.depth = depth;
            let mut r = Rules::default();
            run.rules(&mut r);
            out.push(r);
        }
    }
    out
}

/// The keys the default game leaves off: setting one to 0 changes nothing
/// in any default game. (A key that takes no 0, such as a colour's name,
/// is not a number or a switch and is passed over.)
fn off_keys() -> (Vec<String>, Vec<String>) {
    let engines = default_engines();
    let engine = engine_keys().into_iter().filter(|k| {
        let mut took = false;
        let same = engines.iter().all(|s| {
            let mut t = s.clone();
            match crate::gpu::set(&mut t, k, "0") {
                Ok(()) => {
                    took = true;
                    t == *s
                }
                Err(_) => true,
            }
        });
        took && same
    });
    let rules = default_rules();
    let rounds = RoundRules::default();
    let rule = rule_keys().into_iter().chain(round_keys()).filter(|k| {
        rules.iter().all(|r| {
            let mut t = *r;
            t.set(k, 0.0);
            format!("{t:?}") == format!("{r:?}")
        }) && {
            let mut t = rounds;
            t.set(k, 0.0);
            format!("{t:?}") == format!("{rounds:?}")
        }
    });
    (engine.collect(), rule.collect())
}

/// Engine keys a declared switch turns on through another key, as (key,
/// the switch it is part of). None today: on 11-17 `crust=1` set the rise,
/// the fuel and the barren char and `setting=1` the scar a walker sets at
/// and wakes under, and both rows are now the Trunk's trait, so the
/// default game sets their parts on planet 3.
const PARTS: &[(&str, &str)] = &[];

/// **Keys the default game leaves at 0 that are not switches**, as of
/// 2026-11-17, each with why. Three kinds:
///
/// - `DISH`: a rule of the model from the dish games (Jones's and
///   Jenson's looks, species, grazing, the germ), which the 11-17 plan
///   froze. The squad game's slime (shape C) never sets them; they are not
///   features waiting to be turned on.
/// - `CAST`: set by the game itself when a round or a tool is used (the
///   first gas, a Mind burst), not by a key.
/// - `FILM`: a number a film forces for a picture; 0 means "as the game
///   draws it".
///
/// A new key does not belong here unless it is one of these: a feature
/// that is built and off is a switch, and goes in `SWITCHES`.
const DISH: &str = "a rule of the paused dish games' model, which shape C never sets";
const CAST: &str = "set by the game when a round or tool is cast, not by a key";
const FILM: &str = "a film's override; 0 leaves the game's own draw";
const CAMPAIGN: &str = "a rule the frozen campaign's missions set themselves; the run never uses it";
const LEVEL: &str = "set on each run planet by its mission's rules (`run::level`), which `Run::rules` does not hold";
const MODE: &str = "a game mode's own flag, set by the menu row that starts that mode";
const RELIC: &str = "set by a relic the player buys in the run's shop (`Run::round_rules`), not by a key";
const MARGIN: &str = "a margin past the guns' reach whose 0 is on (under 0 turns it off)";
const LEAST: &str = "a threshold whose 0 is its strictest setting, not off";
const NOT_SWITCHES: &[(&str, &str)] = &[
    ("graze", DISH),
    ("respawn", DISH),
    ("haze", DISH),
    ("trail_scale", DISH),
    ("reach_by", DISH),
    ("angle_by", DISH),
    ("turn_by", DISH),
    ("step_by", DISH),
    ("cap", DISH),
    ("floor", DISH),
    ("wander", DISH),
    ("sick", DISH),
    ("immune", DISH),
    ("species", DISH),
    ("zones", DISH),
    ("cycle", DISH),
    ("blocked_keep", DISH),
    ("chance", DISH),
    ("size_spread", DISH),
    ("sensor_r", DISH),
    ("convert", DISH),
    ("share", DISH),
    ("convert_r", DISH),
    ("mix_share", DISH),
    ("gas_death", CAST),
    ("gas_keep", CAST),
    ("spin_curl", CAST),
    // The origin's die-back (`World::set_starve`, 11-22): the game turns it
    // on when the origin breaks, never a key.
    ("no_eat", CAST),
    // The food spring (12-01): the game sets it at landing from
    // `spring_auto` (`ceiling.rs`); `spring=` by hand is for a film.
    ("spring", CAST),
    // Dread (12-05, his card "Dread now"): on by default, as
    // `Rules::dread_life` 20 and `dread_salt` 0.6, which the game writes
    // into these engine keys each second (`time_ceiling`,
    // `World::set_dread`); `dread=` by hand is for a test.
    ("dread", "set each game second from Rules::dread_life (on, 20 s), not by a key"),
    ("dread_salt", "set each game second from Rules::dread_salt (on, 0.6), not by a key"),
    // The budding allowance (12-08): on by default as
    // `Rules::bud_allowance` 0.02, written into this engine key each
    // second while food sets the size (`time_ceiling`,
    // `World::set_allowance`).
    ("allowance", "set each game second from Rules::bud_allowance (on, 0.02), not by a key"),
    // The biting front (12-09): the Drifter's trait as `Rules::front` 60,
    // written into this engine key each second (`time_front`,
    // `World::set_front`); `set=front=0` is the row's raid timer.
    ("muster", "set each game second from Rules::front (the Drifter's, 60 s), not by a key"),
    // The crater's cut for the look A/B of a shot's hole (11-15).
    ("scorch_keep", FILM),
    // `set=boss_kind=N` forces a mini-boss's kind for its film; 0 draws
    // one by the kinds' weights, which is the game.
    ("set:boss_kind", FILM),
    ("set:boss_siphon_shy", MARGIN),
    ("set:boss_herald_shy", MARGIN),
    ("set:boss_siege_shy", MARGIN),
    // The free recruit (`Rules::reserve`): a row until 2026-11-18. The
    // campaign's missions set it (`campaign::RESERVE`, the owner's
    // no-soft-lock pick of 11-12); squad mode has no larder to send one
    // from, and his pick for the game was free recruits off.
    ("set:reserve", CAMPAIGN),
    // The speed star's time (`Rules::par`, the count-up clock, 11-20): 0
    // is the missions' old rule (four fifths of the cap); every run planet
    // sets its own (`run::par`: 8:00, 10:00, 10:00, ...) in its level.
    ("set:par", LEVEL),
    // Carrion, the first relic (11-24): 0 until the player buys it after
    // planet 3, 5 or 7; `Run::round_rules` sets its seconds.
    ("set:carrion_secs", RELIC),
    // Backdraft (11-24): 0 until the player buys it.
    ("set:backdraft_gap", RELIC),
    // The crystal heart's hurt (`OriginRules::hurt`, 11-29): the share of
    // its most it must lose in a second to hold its refill; 0 is any loss.
    ("set:origin_hurt", LEAST),
    // The endless mode (12-01): the main menu's Endless game turns it on
    // (`Run::endless`, `Run::rules`); a run planet is never endless.
    ("set:endless", MODE),
    // The wind's direction (`TwistRules::wind_angle`): the owner dropped
    // the wind twist from the run's rolls (2026-12-01 17:39Z, his card in
    // the thread "Make every slime grow when left alone";
    // `Reports/dead-ends.md`), so no planet sets it; it is read only with
    // `set=twist=2`, kept for tests and films.
    ("set:twist_angle", "the dropped wind twist's direction, read only with set=twist=2"),
    // The energy shield (12-03, `larder_world::shields`): its level is 0
    // until the player buys it (the shop's `shield`, `Run::upgrades`); its
    // look 1 is Film (the owner's pick), the others a choice Shift+Space makes in play; a
    // bubble raised on its own by touch or by the clock is the bots' and
    // films' stand-in for Space.
    ("set:shield_lv", "0 until the player buys the Energy shield in the shop"),
    ("set:shield_look", "the shield's look, 1 Film by default; Shift+Space picks another in play"),
    ("set:shield_auto", FILM),
    ("set:shield_at", FILM),
    ("set:shield_every", FILM),
    // The shield's cards (12-04): 0 until bought (the shop's
    // `shield_pulse` and `shield_push`).
    ("set:shield_pulse", "0 until the player buys Shield pulse in the shop"),
    ("set:shield_push", "0 until the player buys Repulse in the shop"),
    // Aimed fire's spot rule (`LeadRules::focus_r`): 0 since 2026-12-04,
    // the owner's "doesn't go up consistently while shooting": the heat
    // builds wherever the held fire aims, and 0 is that rule, not a
    // feature left off.
    // The Sporer's front lab (12-15, PR #1376): raids beside the front.
    ("front_no_cond", "the Slime fights lane's Sporer lab (12-15): the front's walkers never condense into strikers; lands on its tier or goes"),
    ("set:front_raids", "the Slime fights lane's Sporer lab (12-15): raids beside the front; lands on its tier or goes"),
    ("set:focus_r", "0 means aimed fire heats wherever it aims (owner 12-04); above 0 is the old one-spot rule, kept for comparison"),
];

/// **The test the plan asks for** (job 1: "A test fails on a switch that
/// is not declared"). A key that the default game leaves off, on every
/// planet and tier, is a feature nobody plays unless they type it. Each
/// one must be a declared switch's key, a part of one, or on the short
/// list above with its reason.
#[test]
fn no_switch_is_undeclared() {
    let (engine, rules) = off_keys();
    let declared: Vec<&str> = SWITCHES.iter().flat_map(|s| s.choices.iter()).flat_map(|c| c.keys.iter().map(|(k, _)| *k)).collect();
    let known = |k: &str| declared.contains(&k) || PARTS.iter().any(|(p, _)| *p == k) || NOT_SWITCHES.iter().any(|(n, _)| *n == k);
    let missing: Vec<String> = engine.iter().cloned().chain(rules.iter().map(|k| format!("{RULE_KEY}{k}"))).filter(|k| !known(k)).collect();
    assert!(
        missing.is_empty(),
        "\n\nThe default game leaves these keys off (0 on every planet and tier), and no switch declares them:\n\n    {}\n\n\
         A feature that is built but off must be declared: add a row to SWITCHES in src/build/switches.rs \
         (its name, choices, lane, date, what the player will see and why it is off), so the game's Experiments tab lists it.\n\
         Better: turn it on. Put its value in the shape's keys, the planet's (run::enemy_keys) or a tier's, and this test passes with no row.\n\
         Only if it is not a feature at all (see NOT_SWITCHES in src/build/switches/tests.rs) does it go on that list, with its reason.\n",
        missing.join(", ")
    );
    // A part names a switch that is there.
    for (k, s) in PARTS {
        assert!(find(s).is_some(), "PARTS: {k} is part of {s}, which is not a switch (delete the line with the switch)");
    }
}

#[test]
fn the_list_is_sound() {
    let base = default_engines().remove(0);
    for (i, s) in SWITCHES.iter().enumerate() {
        let what = s.key;
        assert!(SWITCHES[..i].iter().all(|o| o.key != s.key && o.label != s.label), "{what}: declared twice");
        assert!(!s.key.is_empty() && s.key.chars().all(|c| c == '_' || c.is_ascii_lowercase() || c.is_ascii_digit()), "{what}: a key is lower case with _");
        assert!(!s.label.is_empty() && s.label.len() <= 28, "{what}: the label is two or three words");
        assert!(s.sees.len() > 20 && !s.sees.ends_with('.'), "{what}: say what the player will see, one line, no full stop");
        assert!(s.why_off.len() > 20, "{what}: say why it is not the default (a measured harm, or the either-or)");
        let d: Vec<&str> = s.since.split('-').collect();
        assert!(d.len() == 3 && s.since.len() == 10 && d.iter().all(|x| x.parse::<u32>().is_ok()), "{what}: since is YYYY-MM-DD");
        let default = s.choice(s.default).unwrap_or_else(|| panic!("{what}: its default `{}` is not one of its choices", s.default));
        assert!(default.keys.is_empty(), "{what}: the default choice sets nothing (the default game is the engine's and the rules' own values)");
        assert!(s.choices.len() >= 2, "{what}: a switch has a choice that is not its default");
        for (j, c) in s.choices.iter().enumerate() {
            assert!(s.choices[..j].iter().all(|o| o.name != c.name) && c.name != "custom" && !c.name.contains([':', ',', '_', '-']), "{what}: choice `{}`", c.name);
            if c.name == s.default {
                continue;
            }
            // Every key is one its setter takes, and the choice changes
            // the default game (window keys are the window's to check).
            let (mut e, mut r, mut rr) = (base.clone(), Rules::default(), RoundRules::default());
            for (k, v) in c.keys {
                set_key(&mut e, &mut r, &mut rr, k, v).unwrap_or_else(|err| panic!("{what}, {}: {err}", c.name));
            }
            let moved = e != base || format!("{r:?}") != format!("{:?}", Rules::default()) || format!("{rr:?}") != format!("{:?}", RoundRules::default());
            // Or a run planet's rules (as `off_keys` reads the default
            // game): a tier's trait is 0 in the sandbox (12-09, the
            // Drifter's biting front, `set:front=0`).
            let moved = moved
                || default_rules().iter().any(|d| {
                    let (mut e2, mut r2, mut rr2) = (base.clone(), *d, RoundRules::default());
                    c.keys.iter().all(|(k, v)| set_key(&mut e2, &mut r2, &mut rr2, k, v).is_ok()) && format!("{r2:?}") != format!("{d:?}")
                });
            assert!(moved || c.keys.iter().all(|(k, _)| k.starts_with(WINDOW_KEY)), "{what}, {}: its keys change nothing in the default game, so it is on already: delete the row", c.name);
            // The play log reads it back by name.
            let on = state(&keys_of(c));
            assert!(on.iter().any(|(o, n)| o.key == s.key && *n == c.name), "{what}, {}: read back as {:?}", c.name, on.iter().map(|(o, n)| (o.key, *n)).collect::<Vec<_>>());
            assert_eq!(parse_try(&format!("{}:{}", s.key, c.name.replace(' ', "_"))).map(|(o, x)| (o.key, x.name)), Ok((s.key, c.name)));
        }
        assert_eq!(parse_try(s.key).map(|(_, c)| c.name), Ok(s.tried().name));
    }
    assert!(parse_try("no_such").unwrap_err().contains("crystal_regrow"));
    assert!(parse_try("crystal_regrow:sideways").unwrap_err().contains("off, on"));
}

#[test]
fn the_keys_say_which_switches_are_on() {
    let keys = |v: &[(&str, &str)]| v.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>();
    assert_eq!(log_word(&[]), "none");
    // The default game's own keys are no switch: a planet's, a tier's
    // trait, and since 11-17 the far smell and the charge paths, which
    // were rows until the Enemy lane turned them on on every planet.
    assert_eq!(log_word(&keys(&[("panic", "1"), ("surge", "900"), ("set:pump_smell", "2"), ("far_smell", "1"), ("set:unit_paths", "1"), ("setting", "1"), ("set:set_block", "5")])), "none");
    // The row's keys name it; a later 0 turns it off again. (The list's
    // order and a choice named only when all its keys hold were tested on
    // shake and hit-stop, `feel`, until they went on in the game, 11-20.)
    assert_eq!(log_word(&keys(&[("crystal_regrow", "0.001")])), "crystal_regrow:on");
    assert_eq!(log_word(&keys(&[("crystal_regrow", "0.001"), ("crystal_regrow", "0")])), "none");
    // The window's own shake and hit-stop are no switch now.
    assert_eq!(log_word(&keys(&[("win:shake", "1"), ("win:hitstop", "1")])), "none");
    // A film's own number is custom, not lost.
    assert_eq!(log_word(&keys(&[("crystal_regrow", "0.01")])), "crystal_regrow:custom");
    // Everything at once reads back as every switch (the all-switches
    // test's keys). No row's choice covers another's today (11-17: "a
    // wall" covered plain setting, and the crust's pull the crust).
    let all = state(&all_on());
    for s in SWITCHES {
        assert!(all.iter().any(|(o, _)| o.key == s.key), "{}", s.key);
    }
}
