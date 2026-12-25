//! **The switch list**: every feature that is built but is not what the
//! default game plays, declared once (the plan of 2026-11-17, rule 3:
//! "Everything lands on by default ... A switch that exists only as a
//! command-line key is not allowed: it must be declared in the switch
//! list", which the game's Experiments tab shows).
//!
//! Why a list in code: on 11-17 the owner said features left switched off
//! are a problem, because he cannot tell what is on or off or what needs
//! testing. Before this the list was a table in ROADMAP ("Switches that
//! are off") kept by hand, and the keys were scattered over `gpu::set`,
//! `Rules::set` and the window's arguments. Now:
//!
//! - [`SWITCHES`] is the one list. Each row has a name, its choices (each
//!   a set of the game's own keys), its default, the lane that owns it,
//!   the date it landed and one line on what the player will see.
//! - The window takes `try=NAME` or `try=NAME:CHOICE` and the menu's
//!   Experiments tab turns the same rows; the play log's header says which
//!   were off their default ([`state`], [`log_word`]).
//! - `no_switch_is_undeclared` (below) fails when the engine or the rules
//!   gain a key that the default game leaves off and no row declares. So a
//!   new off feature cannot land without a row here.
//! - `mouldgpu`'s all-switches test plays every row's first non-default
//!   choice together ([`all_on`]), so a new row is played without editing
//!   that test.
//!
//! The rule for a row (plan, rule 3): off is allowed only for a measured
//! harm or for one side of a real either-or, at most [`MOST_OFF`] at once
//! across all lanes, and each ends at the owner's next play: on, one
//! tier's trait, or deleted with its `Reports/dead-ends.md` line. The
//! list began on 11-17 as ROADMAP's table as it stood, 14 rows. The Enemy
//! lane settled ten of them that day. On 11-18 the free recruits left the
//! list as a campaign-only rule and Look and interface settled the set
//! slime's look (amber). Two are left, and `MOST_OFF` is held by the
//! compiler (`SETTLING` is false).

/// The lanes of the 11-17 plan, as a row's owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Direction,
    Enemy,
    Squad,
    Look,
    Engine,
    Lab,
}

impl Lane {
    pub fn name(self) -> &'static str {
        match self {
            Lane::Direction => "Direction",
            Lane::Enemy => "Enemy",
            Lane::Squad => "Squad and arsenal",
            Lane::Look => "Look and interface",
            Lane::Engine => "Engine and tools",
            Lane::Lab => "Lab",
        }
    }

    /// The lane a "what is new" line names (`news`): its first word,
    /// lower case.
    pub fn from_word(w: &str) -> Option<Lane> {
        Some(match w.trim().to_ascii_lowercase().as_str() {
            "direction" => Lane::Direction,
            "enemy" => Lane::Enemy,
            "squad" => Lane::Squad,
            "look" => Lane::Look,
            "engine" => Lane::Engine,
            "lab" => Lane::Lab,
            _ => return None,
        })
    }
}

/// The prefix of a rule's key among the engine keys (the window's
/// `Args::keys`): `set=unit_paths=1` on the command line is kept as
/// `("set:unit_paths", "1")`, set through `Rules::set` or `RoundRules::set`.
pub const RULE_KEY: &str = "set:";

/// The prefix of a key only the window reads (`win:shake`: the
/// command line's `shake=`). The window sets it (`larder-world`'s
/// `set_window_key`); the library's worlds ignore it.
pub const WINDOW_KEY: &str = "win:";

/// One value a switch can take: its name on the Experiments tab and after
/// `try=NAME:`, and the keys it sets. A plain key is an engine setting
/// (`gpu::set`), `set:NAME` a rule, `win:NAME` a window key. The default
/// choice sets nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: &'static str,
    pub keys: &'static [(&'static str, &'static str)],
}

/// A declared switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switch {
    /// Its one name: `try=KEY` on the command line, in the play log and as
    /// the Experiments tab's option key (`exp:KEY`, `OPT_KEY`).
    pub key: &'static str,
    /// Two or three words for its row.
    pub label: &'static str,
    /// Its values; the first that is not `default` is what `try=KEY` and
    /// the all-switches test turn on.
    pub choices: &'static [Choice],
    /// The default game's choice, by name.
    pub default: &'static str,
    pub lane: Lane,
    /// The day it landed, YYYY-MM-DD.
    pub since: &'static str,
    /// One line: what the player will see with it on.
    pub sees: &'static str,
    /// Why it is not the default: the measured harm, or the either-or it
    /// is one side of.
    pub why_off: &'static str,
}

const OFF: Choice = Choice { name: "off", keys: &[] };

const fn on(keys: &'static [(&'static str, &'static str)]) -> Choice {
    Choice { name: "on", keys }
}

/// The most switches that may be off their built form at once, across all
/// lanes (plan, rule 3). Three until 2026-12-01; four on the owner's own
/// ask that day (19:20Z, "Can you just add it to the experiment tab in the
/// main game?", of walls costing the slime steps, built for the endless
/// mode), with the three rows before it standing. Five on his card of the
/// same day (19:49Z, "On by default, old limit a switch"): food sets the
/// slime's size and the counted ceiling it replaced stays a switch
/// (`counted_ceiling`).
///
/// Seven on the owner's ask of 2026-12-03 05:11Z ("Give me two options on
/// the experiments tab to test. One is turning the smell feature on and
/// another is quiet start (60 seconds)"), after a planet 2 where the slime
/// came at his squad from the landing: `smell` and `quiet_start`.
///
/// Eight on the owner's ask of 2026-12-03 22:05Z ("I would like to test
/// out all three of your options to compare", of which way a steered
/// formation faces): `steer_face`, its default the recommended one.
///
/// Nine on the owner's ask of 2026-12-04 17:31Z ("Lets move to a repair
/// button. add experiment for if repair can happen in enemy proximity"):
/// `repair_near`.
///
/// Ten on the owner's word of 2026-12-05 06:46Z, of guarding paying food
/// ("We should get rid of that for now"): `guard_pay`, off, kept as a row
/// so it can be played again.
///
/// Fourteen on the owner's ask of 2026-12-05 15:47Z, of the day's rock and
/// cliff changes ("Add all these changes you made today as experiments
/// With controls to tests different combinations"): `rock_shape`,
/// `cliffs`, `rock_water` and `shoot_down`, each on by default, with the
/// 12-04 game a choice.
///
/// Fifteen on the owner's ask of 2026-12-06 05:56Z ("We need an
/// experiment to go back to the old slime and another to the old rock"):
/// `old_rock`, the rock before the 12-04 height work.
///
/// Sixteen on the owner's card of 2026-12-09 14:56Z, "Yes, land them" (the thread "Find what makes
/// slime fights fun": the biting slime waves land in place of the raid
/// timer, the old raids kept as an Experiments choice): `slime_attacks`.
///
/// Seventeen on the owner's ask of 2026-12-11 22:53Z (the energy shield as
/// a battery he turns on and off, landed on by default, the old timed
/// shield kept as a row so he can play both): `old_shield`.
///
/// Eighteen on the owner's ask of 2026-12-10 21:57Z, of the formation
/// rules he picked on his card that evening ("once this is built we will
/// need to playtest to make sure it is fun"): `formation_fight` (until
/// 12-22 `old_formations`), the formation rules' choices to compare in play.
pub const MOST_OFF: usize = 18;

/// True while the list is over `MOST_OFF`. It stood at four after the
/// Enemy lane settled its rows of ROADMAP's table (11-17). Two left on
/// 2026-11-18. The free recruits (`Rules::reserve`): a rule the frozen
/// campaign's missions set (the owner's no-soft-lock pick, 11-12 04:44Z),
/// squad mode has no larder to send a recruit from, and the owner's pick
/// for the game was free recruits off, so it was never an experiment for
/// the run (the Squad and arsenal lane, on Direction's ask). The set
/// slime's look: Look and interface settled it as amber, what the game
/// drew, and deleted the glaze and the unmarked side
/// (`Reports/sim-use-2026-11-17/e2b-look.md`). Two rows stand: shake and
/// hit-stop (Squad and arsenal), crystals that refill (held with the
/// owner's answer on the rush, D7). So this is false, and a row over the
/// count stops the build.
pub const SETTLING: bool = false;

// The count, held by the compiler: with `SETTLING` false, a row past
// `MOST_OFF` does not build.
const _: () = assert!(SETTLING || SWITCHES.len() <= MOST_OFF, "more switches are declared than the plan allows (MOST_OFF): settle one (on, a tier's trait, or deleted) before adding another");

/// **The list.** It began as ROADMAP's "Switches that are off" table of
/// 2026-11-17 (14 rows). The Enemy lane settled ten that day: the far
/// smell and the charge paths are on on every run planet
/// (`run::enemy_keys`, `run::ENEMY_RULES`); the crust, its pull, setting,
/// the wall and fireproof fed slime are the Trunk's trait and the last
/// stand the Swarmer's (`run::does_to_you`); lossy flow, the lone step and
/// the trap (`set_hold`) were deleted (`Reports/dead-ends.md`). What
/// became of each is in `Reports/enemy-switches-2026-11-17/README.md`.
/// Look and interface settled the set slime's look on 11-18: amber is
/// what the game draws, and its glaze and its unmarked side were deleted
/// with the window key `setlook` (`Reports/dead-ends.md`).
/// Shake and hit-stop (`feel`, the window keys `shake` and `hitstop`) went
/// on in the default game on the owner's card of 2026-11-20 22:05Z ("Turn
/// them on"); `shake=0 hitstop=0` turns them off for a film.
///
/// To add one: a row here, in the same change as the key. To settle one:
/// make its choice the engine's or the rules' own default (or a tier's
/// trait in `tiers.rs` / `run::does_to_you`) and delete the row, or delete
/// the feature and the row and add the `Reports/dead-ends.md` line.
pub const SWITCHES: &[Switch] = &[
    Switch {
        key: "crystal_regrow",
        label: "Crystals refill",
        choices: &[OFF, on(&[("crystal_regrow", "0.001")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-11-11",
        sees: "A crystal your squad drained slowly fills again",
        why_off: "Since 11-21 only your squad empties a crystal. Off, a drained crystal stays empty, so draining is a lasting win; on decides whether it comes back",
    },
    Switch {
        key: "stream",
        label: "Streaming slime",
        choices: &[OFF, on(&[("stream", "6"), ("stream_lanes", "3")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-11-28",
        sees: "Inside a thick slime body half the walkers stream in toward its crystals and half out toward its edge, sorted into lanes; its surface turns from even bumps to streaks",
        why_off: "A prototype the owner asked for as an experiment, not the default (11-28 08:26Z: \"the real veins is just a prototype or experimental option\")",
    },
    Switch {
        key: "prey",
        label: "Prey trail",
        choices: &[OFF, on(&[("prey_life", "2"), ("prey_news", "5"), ("prey_charge", "2"), ("prey_rally", "1.5")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-11-28",
        sees: "Your soldiers leave a faint cream trail on the ground that fades in a few seconds; slime that smells it charges your nearest soldier at twice its pace, and half the slime it touches rushes in too",
        why_off: "The scent thread's experiment, which the owner chose to keep as a switch (11-28 18:28Z: \"As an Experiments switch\"); since his 11-29 pick (\"It charges you\") it wiped the planet 2 bots sooner on 10 of 10 paired games",
    },
    Switch {
        key: "walls_cost",
        label: "Walls cost steps",
        choices: &[OFF, on(&[("set:wall_walk", "80")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-12-01",
        sees: "Raids and lured slime no longer treat your walls as solid rock: they go round by a gap when it is not far, and otherwise head for the cheapest stretch of wall and eat through it, so walling everything in no longer leaves the slime with nowhere to go",
        why_off: "Built for the endless mode on the owner's card (12-01 18:10Z, \"Walls cost steps (cheapest way)\"), on there; he asked for it here as an experiment while he tries it in Endless first (19:19Z, 19:20Z)",
    },
    Switch {
        key: "counted_ceiling",
        label: "Slime size rule",
        choices: &[
            Choice { name: "food", keys: &[] },
            Choice { name: "counted", keys: &[("spring_auto", "0")] },
            Choice { name: "food from planet 3", keys: &[("set:spring_from", "3")] },
            Choice { name: "kills stick", keys: &[("set:bud_allowance", "0")] },
        ],
        default: "food",
        lane: Lane::Enemy,
        since: "2026-12-01",
        sees: "Counted: the slime's size is capped by a count of the crystals it holds, as before 12-01, instead of by the food its crystals give, so it no longer regrows what you kill from a bank of food. Food from planet 3: planets 1 and 2 play the counted cap and food sets the size from planet 3 on. Kills stick: births held to half a percent of the whole slime a second (12-06 to 12-08) instead of paid by the walkers alive where they stand, so a slime left alone grows slower",
        why_off: "The owner's card of 12-01 19:49Z (\"On by default, old limit a switch\"): food sets the size by default, and the counted limit stays to compare in play. Food from planet 3 on his ask of 12-04 (\"slime size rules go to experiment tab\"), after a playtest where planet 1 felt much harder. Kills stick is the birth rule his 12-06 to 12-08 games played, kept to compare with the budding allowance that replaced it (12-08, \"finish this\")",
    },
    Switch {
        key: "slime_attacks",
        label: "Slime attacks",
        choices: &[Choice { name: "waves", keys: &[] }, Choice { name: "no comeback", keys: &[("muster_dread", "0")] }, Choice { name: "raid timer", keys: &[("set:front", "0")] }],
        default: "waves",
        lane: Lane::Enemy,
        since: "2026-12-09",
        sees: "Raid timer: the planet 1 to 3 slimes (the Drifter, the Sprawler and the Trunk) send raids on a drawn timer at your pumps and buildings, as before 12-09, instead of their own attacks: the Drifter's well-fed slime massing just past your guns and lunging at you all at once, biting by the food it carries, the Sprawler's threads striking where they have smelled your soldiers for a while, and the Trunk's amber springing at you together once your shots have charged it (with the timer, each walker springs 8 s after it sets, as before 12-10). No comeback: the attacks, but the slime you kill no longer brings the next one sooner (each waits for the body to fill again, about 2:30 on the Drifter)",
        why_off: "The owner's card of 12-09 14:56Z (\"Yes, land them\") put the biting waves in the raid timer's place on the Drifter, the slime they were tested on, and kept the old raids to compare in play; the Sprawler's thread strikes took its raid timer's place on 12-10, and the Trunk's amber springs its own on 12-10",
    },
    Switch {
        key: "smell",
        label: "Slime hunts by smell",
        choices: &[OFF, on(&[("set:smell_reach", "30")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-12-03",
        sees: "The slime only follows a squad it has smelled: a squad with no slime within 30 dish cells of it for 10 seconds drops off its map, so slime across the planet no longer heads straight for you, and running away from it works",
        why_off: "The owner's ask to test it in play (12-03 05:11Z), after a planet 2 where the slime beelined at his squad from the landing; the 11-28 knowledge gate it follows was neutral in 192 bot games",
    },
    Switch {
        key: "quiet_start",
        label: "Quiet start",
        choices: &[OFF, on(&[("set:quiet_start", "60")])],
        default: "off",
        lane: Lane::Enemy,
        since: "2026-12-03",
        sees: "For the first 60 seconds after landing the slime does not hunt your squad: no slime heads for you from across the map and no hunted wave gathers, so you have time to build; slime you walk into still bites",
        why_off: "The owner's ask to test it in play (12-03 05:11Z), after a planet 2 where he had no time to build pumps or defences before the slime arrived",
    },
    Switch {
        key: "steer_face",
        label: "Steered formation faces",
        choices: &[Choice { name: "aim", keys: &[] }, Choice { name: "fixed", keys: &[("set:steer_face", "0")] }, Choice { name: "walk", keys: &[("set:steer_face", "2")] }],
        default: "aim",
        lane: Lane::Squad,
        since: "2026-12-03",
        sees: "While you steer with WASD, a blob or a line wheels round to face where you aim (aim), keeps the facing a drag or a send gave it (fixed, as before), or faces the way you walk and turns back once you let go (walk)",
        why_off: "The owner's ask to compare all three in play (12-03 22:05Z); aim, the recommendation, is the default till he picks",
    },
    Switch {
        key: "repair_near",
        label: "Repair with slime near",
        choices: &[OFF, on(&[("set:repair_near", "1")])],
        default: "off",
        lane: Lane::Squad,
        since: "2026-12-04",
        sees: "A building told to repair mends even with slime on it or biting it, so the mending races the bites (as in Command & Conquer); off, it waits until the slime has gone",
        why_off: "The owner's ask to test it in play (12-04 17:31Z); off keeps his 11-28 and 11-30 rulings that nothing mends with slime at it",
    },
    Switch {
        key: "guard_pay",
        label: "Guarding pays food",
        choices: &[OFF, on(&[("set:guard_pay", "1")])],
        default: "off",
        lane: Lane::Direction,
        since: "2026-12-05",
        sees: "Soldiers standing by a crystal with little slime on it earn food each second, shown as Guarding in the Food panel",
        why_off: "The owner, 12-05 06:46Z: he did not know guarding paid, nothing on screen showed it, so it is off for now",
    },
    // The 12-05 rock and cliff changes (the owner, 15:47Z: "Add all these
    // changes you made today as experiments With controls to tests
    // different combinations"). Window keys: the window builds the planet
    // (`levelgen::Gen`), so a pick takes effect on the next planet.
    Switch {
        key: "rock_shape",
        label: "Rock shapes",
        choices: &[Choice { name: "ranges", keys: &[] }, Choice { name: "bands", keys: &[("win:rock_bands", "1")] }],
        default: "ranges",
        lane: Lane::Look,
        since: "2026-12-05",
        sees: "Bands: rock outlines as on 12-04, each ridge a band of even width with straight parallel edges cut square at the passes, nest rims as rings and pillars as round discs, on the old hogback climb; ranges (the game) stands each formation as a small mountain range with peaks, spurs and gullies",
        why_off: "The owner's ask (12-05 15:47Z) to play the day's changes in any combination; ranges, what PR #1202 landed, is the default",
    },
    Switch {
        key: "cliffs",
        label: "Cliffs",
        choices: &[Choice { name: "few", keys: &[] }, Choice { name: "many", keys: &[("win:cliffs", "1")] }, Choice { name: "none", keys: &[("win:cliffs", "2")] }],
        default: "few",
        lane: Lane::Look,
        since: "2026-12-05",
        sees: "Many: the cliffs as on 12-04, two beds of them on the barrens, highlands and core world and every short or crowded face standing (up to 300 or more a planet); none: no cliffs at all, the land rising in slopes; few (the game) keeps only long faces well apart",
        why_off: "The owner's ask (12-05 15:47Z) to play the day's changes in any combination; few, his one attempt at fewer and bigger cliffs (06:19Z), is the default",
    },
    Switch {
        key: "rock_water",
        label: "Rock in water",
        choices: &[Choice { name: "kept out", keys: &[] }, Choice { name: "allowed", keys: &[("win:wet_rock", "1")] }],
        default: "kept out",
        lane: Lane::Look,
        since: "2026-12-05",
        sees: "Allowed: rock stands in rivers and lakes as on 12-04, a ridge or a rim across a river like a wall over the water; kept out (the game): rivers cut through rock and lakes clear it",
        why_off: "The owner's ask (12-05 15:47Z) to play the day's changes in any combination; kept out, the fix for his rock wall over a river (06:42Z), is the default",
    },
    Switch {
        key: "shoot_down",
        label: "Shoot down cliffs",
        choices: &[Choice { name: "on", keys: &[] }, Choice { name: "off", keys: &[("win:solid_faces", "1")] }],
        default: "on",
        lane: Lane::Squad,
        since: "2026-12-05",
        sees: "Off: a cliff's face stops shots and sight both ways, as on 12-04, so soldiers on top cannot fire down at slime below; on (the game): they shoot and see down it, and from below the face still stops them",
        why_off: "The owner's ask (12-05 15:47Z) to play the day's changes in any combination; on, the fix for his \"you cannot shot down a cliff\" (06:14Z), is the default",
    },
    // The owner, 12-06 05:56Z: "an experiment to go back ... to the old
    // rock". One row for the whole pre-height rock, beside the 12-05 rows
    // that each turn one part back to 12-04.
    // Its middle choice (the mountains look, 12-12): the rock before its
    // foot, so today's mountains can be played against the 12-11 ones
    // without a row of their own (`MOST_OFF`).
    Switch {
        key: "old_rock",
        label: "Old rock",
        choices: &[OFF, Choice { name: "no foot", keys: &[("win:bare_rock", "1")] }, on(&[("win:slab_rock", "1")])],
        default: "off",
        lane: Lane::Look,
        since: "2026-12-06",
        sees: "No foot (12-12): the ranges as they were on 12-11, with no valleys cut by water, the land not climbing into the rock, no notches where gullies leave it and no scree at its foot. On: rock as before the 12-04 height work (PRs #1171 and #1180), flat slabs of one low height in the old straight outlines, no cliffs, rock allowed in water, and the land no longer climbing toward it; the land's own hills, valleys and rivers stay. While it is on, the Rock shapes, Cliffs and Rock in water rows wait",
        why_off: "The owner's ask (12-06 05:56Z) to play the old rock again; off is today's rock, ranges with real height",
    },
    // The owner, 12-11 22:53Z: the shield "should be not relate to damage
    // at all. It should be fully timed ... a battery". The battery is the
    // game; the shield before it stays a row to play against.
    Switch {
        key: "old_shield",
        label: "Old shield",
        choices: &[OFF, on(&[("set:shield_battery", "0")])],
        default: "off",
        lane: Lane::Squad,
        since: "2026-12-11",
        sees: "On: the energy shield as before 12-11, Space raises it for a set time (6 s at level 1), slime pressing on it wears it down and breaks it, then it cools 30 s; Shield pulse fires when it breaks. Off (the game): a battery you turn on and off with Space, drained only by time",
        why_off: "The owner's ask (12-11 22:53Z) to rework the shield as a battery; off is the battery, the old shield kept to compare in play",
    },
    // The owner's card, 12-10 21:55Z ("Yes, after the first two
    // counters"), and 21:57Z: "once this is built we will need to playtest
    // to make sure it is fun" (`formfight.rs`). Line of fire went off by
    // default on 12-22: in 64 paired bot games (steps 2, 6, 9, 12 Fair,
    // seeds 1-4) every form of it did worse than the fight before it
    // (worse 12 of 16 pairs at 3 or 6 cells), shoulder to shoulder alone
    // even (4 better, 5 worse). Back on 12-25 (Direction: an off switch
    // is temporary) as a soldier that never holds: it shoots beside its
    // friends, or over them when there is no way past (`FormRules::lob` 1);
    // the old hold is a choice.
    Switch {
        key: "formation_fight",
        label: "Formation fight",
        choices: &[
            Choice { name: "line of fire", keys: &[] },
            Choice { name: "hold fire", keys: &[("set:form_lob", "0")] },
            Choice { name: "shoulder only", keys: &[("set:form_block", "0")] },
            Choice { name: "neither", keys: &[("set:form_block", "0"), ("set:form_guard", "0")] },
        ],
        default: "line of fire",
        lane: Lane::Squad,
        since: "2026-12-15",
        sees: "Line of fire (the game): shoulder to shoulder (the slime bites a soldier 10% less for each neighbour close by past four, 10% more for each short of four), and a soldier with a friend on its shot shoots beside the mark or at a squad mate's slime, or over its friends when there is no way past. Hold fire: it waits instead (the 12-15 rule). Shoulder only: shots pass through friends. Neither: the fight before 12-15",
        why_off: "The owner's ask (12-10 21:57Z) to playtest the formation rules; the strict hold cost the run bot (12-22), so the game's line of fire never holds and the hold is a choice",
    },
];

/// A switch by its key.
pub fn find(key: &str) -> Option<&'static Switch> {
    SWITCHES.iter().find(|s| s.key == key)
}

impl Switch {
    pub fn choice(&self, name: &str) -> Option<&'static Choice> {
        self.choices.iter().find(|c| c.name == name)
    }

    /// The names of its choices, for a menu's row.
    pub fn names(&self) -> Vec<&'static str> {
        self.choices.iter().map(|c| c.name).collect()
    }

    /// The choice `try=KEY` turns on: the first that is not the default.
    pub fn tried(&self) -> &'static Choice {
        self.choices.iter().find(|c| c.name != self.default).expect("a switch has a choice that is not its default (the_list_is_sound)")
    }

    /// Its key as an option on the menu's Experiments tab (`exp:crust`),
    /// clear of the engine keys the other tabs use.
    pub fn opt_key(&self) -> String {
        format!("{OPT_KEY}{}", self.key)
    }
}

/// The prefix of a switch's option key on the menu's Experiments tab.
pub const OPT_KEY: &str = "exp:";

/// `try=` read: `NAME` (its first choice off the default) or
/// `NAME:CHOICE`. The error names what there is.
pub fn parse_try(v: &str) -> Result<(&'static Switch, &'static Choice), String> {
    let (key, choice) = v.split_once(':').map_or((v, None), |(k, c)| (k, Some(c)));
    let s = find(key).ok_or_else(|| format!("try={v}: no such switch (one of {})", SWITCHES.iter().map(|s| s.key).collect::<Vec<_>>().join(", ")))?;
    let c = match choice {
        None => s.tried(),
        // The tab's names have spaces; the command line may write them
        // with `_` or `-`.
        Some(n) => s.choices.iter().find(|c| c.name == n || c.name.replace(' ', "_") == n || c.name.replace(' ', "-") == n).ok_or_else(|| format!("try={v}: {} is one of {}", s.key, s.names().join(", ")))?,
    };
    Ok((s, c))
}

/// The value a key last took in `keys` (the last wins, as the game sets
/// them in order).
fn last<'a>(keys: &'a [(String, String)], k: &str) -> Option<&'a str> {
    keys.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// Two values of a key are the same setting (`1` and `1.0`, `on` and `1`).
fn same(a: &str, b: &str) -> bool {
    let num = |v: &str| match v {
        "on" | "true" | "yes" => Some(1.0),
        "off" | "false" | "no" => Some(0.0),
        _ => v.parse::<f32>().ok(),
    };
    a == b || matches!((num(a), num(b)), (Some(x), Some(y)) if x == y)
}

/// **What a round's keys turned on**: every switch that is off its
/// default under `keys` (the window's `Args::keys`: the command line's
/// and the menu's, rules as `set:NAME`, window keys as `win:NAME`), with
/// the name of the choice whose keys are all set, or "custom" when some of
/// a switch's keys are set but to no choice's values (a film's own
/// numbers, such as `crystal_regrow=0.01`).
///
/// It reads only the keys given on top of the default game, so a tier's
/// own trait (the Sprawler's `fire_alarm`) is not a switch that is on.
pub fn state(keys: &[(String, String)]) -> Vec<(&'static Switch, &'static str)> {
    let mut out = Vec::new();
    for s in SWITCHES {
        // The choice with the most keys that all hold wins: on 11-17 "a
        // wall" (setting and set_block) was not to be read as plain
        // setting. No two rows share a key since the Enemy lane settled
        // those; the rule stays for the next either-or that does.
        let held = s.choices.iter().filter(|c| !c.keys.is_empty() && c.keys.iter().all(|(k, v)| last(keys, k).is_some_and(|got| same(got, v)))).max_by_key(|c| c.keys.len());
        // Keys that are this switch's alone (no other switch's choice sets
        // them), given a value that is not "off".
        let own = |k: &str| !SWITCHES.iter().any(|o| o.key != s.key && o.choices.iter().any(|c| c.keys.iter().any(|(n, _)| *n == k)));
        let stray = s.choices.iter().flat_map(|c| c.keys.iter()).any(|(k, _)| own(k) && last(keys, k).is_some_and(|got| !same(got, "0")));
        match held {
            Some(c) if c.name != s.default => {
                // A switch whose every key belongs to a bigger choice of
                // another switch that also holds is that other switch's
                // doing (`setting=1` under "a wall").
                let covered = SWITCHES.iter().any(|o| o.key != s.key && o.choices.iter().any(|oc| oc.keys.len() > c.keys.len() && c.keys.iter().all(|k| oc.keys.contains(k)) && oc.keys.iter().all(|(k, v)| last(keys, k).is_some_and(|got| same(got, v)))));
                if !covered {
                    out.push((s, c.name));
                }
            }
            None if stray => out.push((s, "custom")),
            _ => {}
        }
    }
    out
}

/// The play log's word for `state`: `crystal_regrow:on`, or
/// `none`.
pub fn log_word(keys: &[(String, String)]) -> String {
    let on = state(keys);
    if on.is_empty() {
        return "none".into();
    }
    on.iter().map(|(s, c)| format!("{}:{}", s.key, c.replace(' ', "_"))).collect::<Vec<_>>().join(",")
}

/// The keys that set `choice` of `s`, to push onto a round's keys.
pub fn keys_of(choice: &Choice) -> Vec<(String, String)> {
    choice.keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// Every switch at its first choice off the default, together: the keys
/// the all-switches test plays (`mouldgpu`'s
/// `all_off_switches_on_together_play_on_the_engine`). Where two rows set
/// one key, the later row's value stands, as in a round.
pub fn all_on() -> Vec<(String, String)> {
    SWITCHES.iter().flat_map(|s| keys_of(s.tried())).collect()
}

/// The same with every switch at its last choice: the other side of an
/// either-or with three choices (none today; the set slime's look was
/// one to 11-18), which the all-switches test plays as its second round.
pub fn all_last() -> Vec<(String, String)> {
    SWITCHES.iter().flat_map(|s| keys_of(s.choices.iter().rev().find(|c| c.name != s.default).expect("a choice off the default"))).collect()
}

/// **Sets one key** of a choice on the library's own parts: an engine
/// setting on `s`, a rule on `rules` or `rounds`. A window key is left to
/// the window (Ok). The error is the setter's.
pub fn set_key(s: &mut crate::gpu::Settings, rules: &mut crate::mould::larder_world::Rules, rounds: &mut crate::mould::rounds::RoundRules, k: &str, v: &str) -> Result<(), String> {
    if k.starts_with(WINDOW_KEY) {
        return Ok(());
    }
    match k.strip_prefix(RULE_KEY) {
        Some(name) => {
            let x: f32 = v.parse().map_err(|e| format!("set={name}={v}: {e}"))?;
            // Both take it: a rule either has is set (`sick_upkeep` is
            // nobody's twice).
            let (a, b) = (rules.set(name, x), rounds.set(name, x));
            if a || b {
                Ok(())
            } else {
                Err(format!("set={name}: no such rule"))
            }
        }
        None => crate::gpu::set(s, k, v),
    }
}

#[cfg(test)]
mod tests;
