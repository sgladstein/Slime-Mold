//! **Buildings** for the Larder world (owner, 2026-11-12 04:23Z: "turrets,
//! walls, and other building"). Each building works through something the
//! mould already does, not a drawn-on effect (the owner's bar: the mould is
//! integral to play, and several plans should counter each other):
//!
//! - **Turret**: a gun that does not move and fires at the densest mould
//!   it can see, at its own rate, paid per shot like a soldier's
//!   (`Rules::price`). Its hits lay the Swarmer's alarm (the squad frame's
//!   `SHOT_ALARM`), so against a Swarmer it calls the swarm onto itself.
//! - **Lure**: a beacon that lays food scent, the field the mould climbs,
//!   and burns bank food each second it is on (`Cmd::Toggle` switches it).
//!   It pulls the mould into a turret line, off a farmed crystal or away
//!   from the larder, at the price of a slower economy.
//! - **Pump**: stands on a crystal, centred on it, and drains its charge
//!   into the bank with no carriers: the main income since 2026-11-15
//!   (owner: draining the biggest crystal by hand gave "a full squad of 40
//!   within the first 30 seconds"). It draws by the crystal's size and
//!   can be upgraded (`Game::upgrade`, owner: "you should be able to
//!   upgrade them. Pumps on bigger crystals should give you more"). It is
//!   food on a crystal to the mould, so a target.
//! - **Wall**: today's wall (`BigDish::build_wall`) as one kind, so the
//!   soldier controls thread's build orders raise walls and turrets alike.
//!
//! **Why stationary units.** Turret, lure and pump are units in the squad
//! frame (`squad::Frame`): a turret is a unit's sight and touch plus a
//! `ShotIn`, a lure a unit's smell, a pump a unit's take. The frame is
//! already one tested path on the CPU and the GPU (W2a: one GPU frame
//! equals `squad::frame` exactly), so the buildings play the same on both
//! worlds without a new engine pass or binding. The cost is units: the
//! frame takes at most `squad::UNITS_MAX` (512 since 12-02), so with the
//! soldiers (`Rules::max_squad`, 400) and the larder there is room for
//! `BuildRules::max` (110) buildings.
//!
//! **Raised over time** (owner's card, 2026-11-12 04:41Z: "Soldiers build
//! over time"). A building is placed as a ghost with `built` 0 to 1 and
//! acts only once whole. Soldiers on `Order::Build` stand at it and add to
//! `built` (`Game::build_turn`), `BuildRules::raise` seconds for a lone
//! builder, builders adding up; an idle soldier in range takes up a ghost
//! by itself. A ghost
//! holds a tenth of its health and gains the rest as it rises, and the
//! mould wears a ghost as it wears a building. A wall writes its cells into
//! the world, at full health, when it is whole.

use super::{Game, Got, Paid, Shot, World};
use crate::mould::guns::Gun;
use crate::mould::rounds::Deck;
use crate::mould::turrets::{Turret, TurretKind};
use crate::mould::squad::{Burst, BurstRules, ShotIn, UnitIn, UnitOut};

/// What a building is. A wall carries its far end (fine cells); its near
/// end is the building's `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Turret,
    Lure,
    Pump,
    /// A second drop-off for carriers (`Game::drop_offs`). It smells of the
    /// bank as the larder does, at `outpost_hoard` of its strength, and
    /// walkers touching it steal from the bank as at the larder.
    Outpost,
    /// An alarm on a pole: while on, every `siren_every` seconds it lays
    /// `siren_alarm` over `siren_r` dish cells through the squad toolkit's
    /// burst (`World::burst`, no kill, the alarm field's one writer). The
    /// mould tiers answer the alarm (`mould::tiers`): a Sleeper wakes, a
    /// Sporer bursts its spores, a Swarmer floods the place. The plain mould
    /// has no alarm sense and ignores it. A way to call the mould where the
    /// player wants it (a turret line, away from a crystal) or to wake a
    /// Sleeper on the player's own clock.
    Siren,
    /// **The beacon** (2026-12-01, the endless mode, `endless.rs`): the
    /// building the slime must destroy. The owner, 12-01 01:11Z: "a random
    /// building that acts what you need to defend but soldiers shouldn't
    /// be spawned there". Placed by the game at the landing, never built
    /// or sold; slime on it bites it as it bites any building, and the
    /// game is lost when it falls. It pulls the slime from the whole map
    /// (the lure's field, `Game::time_lure_paths`).
    Beacon,
    Wall { to: (f32, f32) },
    /// The turrets' first new body from the run shop's tree (owner,
    /// 2026-11-17 00:47Z, "Mortar anyway"; 2026-11-16 22:10Z: "the point is
    /// a longer range than anything else in the game"). It lobs a shell at
    /// the thickest slime it sees within `mortar_range`, over walls, and
    /// the shell lands `mortar_flight` + its distance over `mortar_speed`
    /// seconds later (`Game::shells`) as a wide strike there, carrying the
    /// turrets' deck's next cast. It can't hit slime within `mortar_min`
    /// of itself: that is what turrets and soldiers are for.
    Mortar,
    /// **The sprayer**, the second turret body (Direction 11-24 11:42Z,
    /// from the owner's 11-16 card: "mortar over walls, sprayer, fan").
    /// It aims at nothing: every `sprayer_every` seconds it sweeps a cone
    /// of `sprayer_arc` at the slime it sees within `sprayer_range` and
    /// lays the turrets' deck's next cast at `sprayer_spots` points along
    /// the arc at the slime's distance (`Game::sprays`, laid by
    /// `Rounds::spray`), on the ground whether slime is there or not. A
    /// gas, brush, fire or crater card makes a strip the slime must
    /// cross; Plain lays only a thin kill (`sprayer_plain`), a weak buy.
    Sprayer,
    /// **The hunter**, the third turret body (Direction 11-24 12:33Z, from
    /// the candidates sent 11:35Z: "picky targeting, slime on a crystal
    /// first"). Every `hunter_every` seconds it fires one fast flat shell
    /// (`Game::shells`, in the air `hunter_flight` + distance over
    /// `hunter_speed`) at the slime that matters most within
    /// `hunter_range` and a clear line, in this order (`Game::hunter_mark`):
    /// the slime on the nearest crystal it covers (the slime's size follows
    /// the crystals it holds, owner 11-21), a ripening fruit, a mini-boss,
    /// a marching raid, the origin's heart, and only then the thickest
    /// slime it sees. Its strike is a mortar's, carrying the next cast. A
    /// flat shot: rock and walls stop it, where a mortar's lob goes over.
    Hunter,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Turret => "turret",
            Kind::Lure => "lure",
            Kind::Pump => "pump",
            Kind::Outpost => "outpost",
            Kind::Siren => "siren",
            Kind::Beacon => "beacon",
            Kind::Wall { .. } => "wall",
            Kind::Mortar => "mortar",
            Kind::Sprayer => "sprayer",
            Kind::Hunter => "hunter",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Building {
    pub kind: Kind,
    /// Fine cells.
    pub at: (f32, f32),
    pub hp: f32,
    pub max_hp: f32,
    /// 0 a ghost, 1 whole; it acts only when whole.
    pub built: f32,
    pub alive: bool,
    /// A lure or siren that is on (the player's switch); every other kind
    /// ignores it.
    pub on: bool,
    /// Doing its job this frame: a turret that fired, a lure laying scent,
    /// a pump that drew charge. For the window's marks.
    pub working: bool,
    /// The pump's crystal.
    pub crystal: Option<usize>,
    /// Tick of a turret's next shot or a siren's next call; for a wall,
    /// the tick its last sliver began to wait for its footprint to clear
    /// (`Game::build_turn`), 0 before.
    pub(super) ready: u64,
    /// What it read last frame.
    pub touching: u32,
    pub aim: Option<(f32, f32)>,
    pub dense: u32,
    /// Food a pump drew from its crystal last frame (0 for every other
    /// kind): the window lights its draw line by it (building looks,
    /// 11-14). Read only; no rule uses it.
    pub drew: f32,
    /// A pump's level, 1 to `PUMP_LEVELS` (`Game::upgrade`); 1 for every
    /// other kind.
    pub level: u8,
    /// A wall's home side, a unit vector square to its line (zero for
    /// every other kind): its builders and its squad's defenders stand on
    /// this side, so the risen wall leaves nobody with the slime (owner's
    /// playtest, 2026-11-16 01:45Z). Chosen when it is placed
    /// (`Game::wall_home`).
    pub home: (f32, f32),
    /// A wall that is a door (`Cmd::Door`, `doors`): its cells are wall to
    /// the slime, which bites them as any wall's, and ground to soldiers.
    pub door: bool,
    /// A turret's next cast in the turrets' deck's turn
    /// (`Game::turret_deck`), as `Soldier::next` is a soldier's.
    pub next: u8,
    /// A turret's own cards (`Cmd::TurretLoad`, owner 2026-11-19: each
    /// turret can be changed one by one); None fires the turrets' deck
    /// (`Game::turret_deck`, the default). Read it through
    /// `Game::turret_cards`.
    pub deck: Option<Deck>,
    /// The run's loadout its `deck` came from, for the window to name and
    /// re-arm; None while it follows the default.
    pub loadout: Option<u8>,
    /// The gun its own loadout holds (`Cmd::TurretArm`, 2026-11-27),
    /// read only while it has a deck of its own (`deck`); None there is
    /// the standard rifle. Read it through `Game::turret_gun`.
    pub gun: Option<Gun>,
    /// The run's quick-build slot it was built from (`Cmd::Place`,
    /// `Game::designs`; owner 2026-11-27 21:48Z): its design's rolls and
    /// cards. None: built by kind (`Cmd::Build`), by `BuildRules` alone.
    pub slot: Option<u8>,
}

/// A mortar's shell in the air (`Kind::Mortar`, `Game::shells`): fired
/// from `from` at tick `fired`, it comes down on `to` at tick `lands` as a
/// strike `r` fine cells wide carrying cast `cast` (0 plain) of the
/// turrets' deck. The window draws it along its arc from these numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Shell {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub fired: u64,
    pub lands: u64,
    pub r: f32,
    pub cast: u8,
    /// The mortar that fired it (`Game::buildings`).
    pub mortar: usize,
}

/// A sprayer's sweep (`Kind::Sprayer`, `Game::sprays`): fired from `from`
/// (fine cells) at tick `fired`, cast `cast` (0 plain) of the sprayer's
/// cards at each of `spots` (fine cells, left to right along the arc).
/// `laid` once the rounds have cast it (`Rounds::spray`); the window draws
/// the jet from these numbers for `SPRAY_SHOW` seconds.
#[derive(Clone, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Spray {
    pub from: (f32, f32),
    pub spots: Vec<(f32, f32)>,
    pub fired: u64,
    pub cast: u8,
    /// The sprayer that fired it (`Game::buildings`).
    pub sprayer: usize,
    pub laid: bool,
}

/// How long a sweep is kept for the window to draw its jet (seconds).
pub const SPRAY_SHOW: f32 = 0.5;

/// What a hunter's shell was fired at (`Game::hunter_mark`), in its order
/// of choice; `Game::hunter_marks` counts each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunterMark {
    Crystal,
    Fruit,
    Boss,
    Raid,
    Origin,
    Slime,
}

impl HunterMark {
    pub const ALL: [HunterMark; 6] = [HunterMark::Crystal, HunterMark::Fruit, HunterMark::Boss, HunterMark::Raid, HunterMark::Origin, HunterMark::Slime];
    pub fn name(self) -> &'static str {
        match self {
            HunterMark::Crystal => "crystal",
            HunterMark::Fruit => "fruit",
            HunterMark::Boss => "boss",
            HunterMark::Raid => "raid",
            HunterMark::Origin => "origin",
            HunterMark::Slime => "slime",
        }
    }
}

impl Building {
    /// Whole and standing.
    pub fn up(&self) -> bool {
        self.alive && self.built >= 1.0
    }
}

/// A pump's levels (`Game::upgrade`).
pub const PUMP_LEVELS: u8 = 3;
/// The squad id `Cmd::Load` loads every turret with (`Game::turret_deck`;
/// `load 255 army` puts them back on plain strikes).
pub const TURRET_DECK: u8 = 255;

/// The average rifle's range and rate (`GunKind::Rifle`), which a
/// turret's `BuildRules::turret_range` and `turret_every` are for; a
/// mounted gun scales them by its own (`Game::turret_reach`).
const RIFLE_RANGE: f32 = 24.0;
const RIFLE_RATE: f32 = 1.0;

/// The building kinds a bought turret design raises, in
/// `TurretKind::ALL` order.
pub const DESIGN_KINDS: [Kind; 4] = [Kind::Turret, Kind::Mortar, Kind::Sprayer, Kind::Hunter];

/// Quick-build slots (`Game::designs`; owner 2026-11-27 21:48Z: "two to
/// three loadouts ... that you can just quick build").
pub const QUICK: usize = 3;

/// The `Cmd::Load` ids of the quick-build slots' decks
/// (`Game::design_decks`), below the devices' (`gear::DEVICE_DECKS`).
pub const DESIGN_DECKS: u8 = 242;

/// The building a turret design of `kind` raises.
pub fn design_kind(kind: TurretKind) -> Kind {
    DESIGN_KINDS[TurretKind::ALL.iter().position(|&k| k == kind).unwrap_or(0)]
}

/// A turret's levels: 2 renders the slime it kills (`BuildRules::render_food`).
pub const TURRET_LEVELS: u8 = 2;

/// A pump stops once its crystal holds this share of its starting charge
/// or less (`Game::pump_flows`): the mould has eaten it.
pub const PUMP_DRY: f32 = 0.01;

/// How far out a turret's shot starts, in its touch radii: the tip of the
/// barrels the window draws (`Marks::turret`, the head one touch radius
/// with barrels to 1.7).
pub const TURRET_MUZZLE: f32 = 1.7;

/// The buildings' numbers. Distances in dish cells, times in game seconds,
/// food from the bank, as `Rules`. First numbers for play, to be set by
/// the census: a turret is a tougher, faster-firing soldier that cannot
/// walk or harvest and does not count against `max_squad`; a pump draws a
/// sixth of a soldier's harvest rate but never walks; a lure smells twice
/// a soldier.
#[derive(Clone, Copy, Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct BuildRules {
    /// Buildings standing at once, walls not counted. 110 since 2026-12-13
    /// (owner, thread "Explain the building limit": "option 1", raise it
    /// to the frame's spare room): the squad frame's 512 units less 400
    /// soldiers and the larder leave 111. 40 from 11-12, when the frame
    /// held 96 units (less 40 soldiers and the larder, 55); the frame
    /// grew to 256 (11-16) and 512 (12-02) and the 40 was left behind.
    /// Bodies and starfall drops take only what is left after these.
    pub max: usize,
    /// No building within this of another, dish cells.
    pub gap: f32,
    /// Seconds a lone builder takes to raise a building (a wall: per
    /// `WALL_RAISE_LEN` dish cells of length); 0 is whole when placed.
    /// 8 (2026-11-12, seeds 5-12, cap 900, against 0, the hands sending
    /// their nearest soldier to raise what they place): every plan still
    /// beats idle and random 8-0; turtle is lower on 7 of 8 (p 0.016),
    /// guard and pumps on 7 (p 0.07), wall, ring and killzone even. The
    /// cost falls on the turret plans, which had the edge on every tier.
    pub raise: f32,
    /// Seconds a building takes to repair itself from nothing to whole
    /// (`Cmd::Repair`, `Game::repair_secs`; a wall per `WALL_RAISE_LEN`
    /// of its length). Default `REPAIR_SECS`; a save from before it takes
    /// that too.
    #[serde(default = "repair_default")]
    pub repair: f32,
    /// **Repair carries on with slime at the building** (the Experiments
    /// row `repair_near`, owner 2026-12-04 17:31Z: "add experiment for if
    /// repair can happen in enemy proximity"): a repair ignores slime on
    /// or by it and fresh bites (`Game::held`), as Command & Conquer's and
    /// Riftbreaker's do, so the slime's bites race the mending. Off, the
    /// rules of 11-28 17:35Z and 11-30 17:24Z hold. Harden still waits.
    #[serde(default)]
    pub repair_near: bool,
    pub turret_cost: f32,
    pub turret_hp: f32,
    pub turret_range: f32,
    pub turret_every: f32,
    /// Turrets see and fire over walls (`UnitIn::over`; owner, 2026-11-16
    /// 19:50Z: "turrets can fire over walls, lobbed fire goes over walls,
    /// but regular guns shots do not"). `set=turret_over=0` turns it off
    /// for films and tries.
    pub turret_over: bool,
    /// The mortar (`Kind::Mortar`): its price, health, reach and shells.
    /// Reach 80 dish cells, the longest in the game: the long gun averages
    /// 40 on the first planet and 56 at its deepest (`guns::GunKind::Long`,
    /// `DEPTH_STAT_MAX`), and the owner ruled no cap on Range cards
    /// (2026-11-16 22:11Z), so it only starts longest.
    pub mortar_cost: f32,
    pub mortar_hp: f32,
    pub mortar_range: f32,
    /// Its blind ring: slime nearer than this it can't hit (dish cells).
    pub mortar_min: f32,
    /// Seconds between shells.
    pub mortar_every: f32,
    /// A shell's strike radius (dish cells; the frame caps every strike
    /// at `squad::R_MAX` fine cells).
    pub mortar_blast: f32,
    /// A shell's flight: `mortar_flight` seconds plus its distance over
    /// `mortar_speed` dish cells a second.
    pub mortar_flight: f32,
    pub mortar_speed: f32,
    /// The sprayer (`Kind::Sprayer`): its price and health, its reach and
    /// blind ring (dish cells), seconds between sweeps, the cone's width
    /// (radians), the points laid along it, and Plain's kill radius at
    /// each (dish cells; a turret's strike is 2.5). First guesses.
    pub sprayer_cost: f32,
    pub sprayer_hp: f32,
    pub sprayer_range: f32,
    pub sprayer_min: f32,
    pub sprayer_every: f32,
    pub sprayer_arc: f32,
    pub sprayer_spots: u32,
    pub sprayer_plain: f32,
    /// The hunter (`Kind::Hunter`): its price and health, its reach and
    /// blind ring (dish cells), seconds between shells, its strike radius
    /// (dish cells, as `mortar_blast`), and a shell's flight (seconds plus
    /// distance over dish cells a second: a flat shot, about 0.6 s over 40
    /// cells to a mortar's 1.7; at 150 cells a second it landed within the
    /// step it was fired and was never drawn). First guesses.
    pub hunter_cost: f32,
    pub hunter_hp: f32,
    pub hunter_range: f32,
    pub hunter_min: f32,
    pub hunter_every: f32,
    pub hunter_blast: f32,
    pub hunter_flight: f32,
    pub hunter_speed: f32,
    /// The least slime on a crystal (walkers, or covered cells on the GPU
    /// world) for the hunter to call it held: a few strays crossing one
    /// drew every shell in the first film (11-24).
    pub hunter_hold: f32,
    pub lure_cost: f32,
    pub lure_hp: f32,
    /// The lure's scent, as a multiple of a soldier's (`Rules::smell`, a
    /// share of a full pile's), over a disc of `lure_r` dish cells.
    ///
    /// 8 over 6 cells (`examples/worldbuild.rs`, 2026-11-12, race world at
    /// scale 2, 5,000 walkers, the lure 0.35 of the way from the core, 8
    /// seeds, on against off): walkers within 8 cells of it at 20 s were
    /// more on 8 of 8 (p 0.008; 26-93 against 7-34), and the mould then
    /// wore the lure down on 3 of 8 seeds within the minute, after which
    /// the crowd thinned. The first numbers, 2 over 3 cells, drew more on 7
    /// of 8 at 20 s with 1 tie but by a few walkers (1-42 against 0-34),
    /// too few to see on screen. The measure named before the run, the
    /// count at 60 s, was not significant for either (6-2 and 7-1, p 0.29
    /// and 0.07): by then a strong lure is eaten. A lure is bait the mould
    /// takes, not a standing beacon.
    pub lure_smell: f32,
    pub lure_r: f32,
    // The lure's burn (`lure_burn`, food a second while on, 2 at first)
    // was 0 from 2026-11-14 04:53Z (owner: "There should be no maintenance
    // costs in this game") and removed later that day: a lure costs its
    // price once.
    pub pump_cost: f32,
    pub pump_hp: f32,
    /// Food a second every level-1 pump draws, however small its crystal...
    pub pump_rate: f32,
    /// ...plus this times the square root of its crystal's starting food
    /// (`Game::pump_draw`). **A flatter curve** (the owner, 2026-11-29
    /// 06:41Z: "The the biggest crystals should be worth less and the
    /// smallest worth more ... the curret set up makes largest crystals
    /// worth so much that nothing else matters and the smallest ones
    /// worthless"; the slime and the crystals' sizes unchanged). 5 + 0.22
    /// root: 160 food pays 7.8 a second, 1,000 pays 12, 4,500 pays 20 and
    /// 10,500 pays 27.5, a 3.5x spread where 1/150 of the food with a floor
    /// of 5 (2026-11-15 to 11-29) gave 5, 6.7, 30 and 70, a 14x one; each
    /// of run seed 1's planets 1 to 4 pumps about as much in all (141 to
    /// 169 a second at level 1 before, 142 to 205 after).
    pub pump_root: f32,
    /// **Draining is flattened the same way** (the owner, 2026-11-29
    /// 07:09Z, "yes" to: small crystals bank more a unit drained and big
    /// ones less): a crystal drained by soldiers banks this many seconds of
    /// its level-1 pump draw in all (`Game::drain_worth`), at the same
    /// food a second a soldier (`Rules::harvest`), so a 160-food crystal
    /// banks 1,170 and a 10,500 one 4,125 (was 160 and 10,500). 150 is
    /// what 1/150 a second made a crystal's size before, so a planet's
    /// crystals bank about as much in all. The charge taken, and so the
    /// slime's food and ceiling, is unchanged. 0: a crystal banks its size.
    pub drain_secs: f32,
    /// And this share of its crystal's starting food a second (0 since
    /// 2026-11-29; 1/150, with `pump_rate` as a floor, before).
    pub pump_share: f32,
    /// Each pump level past the first multiplies its draw by this...
    pub pump_up_rate: f32,
    /// ...and the food each charge it draws is worth by this, so an
    /// upgrade pays more in all, not only sooner.
    pub pump_up_yield: f32,
    /// An upgrade to level `n + 1` costs at least `n` times this, from the
    /// bank at once...
    pub pump_up_cost: f32,
    /// ...and at least this many seconds of the food a second it adds
    /// (`Game::upgrade_price`). **Pump upgrades priced by what they add**
    /// (the owner, 2026-11-28 22:10Z: "pump upgrading is way too good";
    /// the pump balance check): a pump draws a share of its crystal, so a
    /// flat 400 then 800 bought 15 s paybacks on the big crystals (two
    /// levels turned 30 food a second into 105 on planet 3's second
    /// crystal, for ever) and 90 s on the small ones. 90: the small
    /// crystals' price stays as it was (5 a second adds 4.4, then 8.2).
    pub pump_up_payback: f32,
    /// A working pump's scent, as a multiple of a soldier's, over
    /// `lure_r` (0: none beyond its crystal's own). The pump as bait.
    pub pump_smell: f32,
    /// **The kill box pays** (2026-11-15, the defenses thread): a turret
    /// upgraded once (`Game::upgrade`, `render_cost` food) renders the
    /// slime: every walker a shot kills within its range pays
    /// `render_food` into the bank, whoever fired (`Game::render_pay`). The
    /// owner, 21:15Z: "the kill box pays but only with an upgrade". Why
    /// the kill and not the shot: with raids (`RaidRules`) the slime comes
    /// to a defense in waves, and a lure with rendering turrets round it is
    /// then a farm the player built, not a tax on the slime's trickle.
    pub render_cost: f32,
    pub render_food: f32,
    pub outpost_cost: f32,
    pub outpost_hp: f32,
    /// The outpost's bank smell as a share of the larder's (`Rules::hoard`).
    pub outpost_hoard: f32,
    pub siren_cost: f32,
    pub siren_hp: f32,
    /// Seconds between a siren's calls.
    pub siren_every: f32,
    /// The alarm a call lays (`squad::SHOT_ALARM` is one hit's) over
    /// `siren_r` dish cells, and the alarm field's keep if no tier has
    /// turned it on (the toolkit's 0.95). First numbers: three hits' alarm
    /// over a turret's reach, every 4 s, a call loud and wide enough that a
    /// Swarmer's flood is seen across the screen.
    pub siren_alarm: f32,
    pub siren_r: f32,
    pub siren_keep: f32,
    /// How near the mould must be to wear a building, dish cells (its
    /// footprint).
    pub touch: f32,
    /// Health a walker touching a building takes a game second, times
    /// `Rules::mass`. 1, what soldiers and buildings shared (`Rules::drain`)
    /// until soldiers' bite went to 2 a walker whatever the mass
    /// (2026-11-12, the owner: walking into the slime "should be very
    /// deadly"); buildings were not part of that ask.
    pub drain: f32,
    /// A building may be placed anywhere, not only within a soldier's
    /// range (`Rules::range`): the window sends the selected soldiers, or
    /// with none selected the nearest free one (`Cmd::Send`), to walk
    /// there and raise it. Owner's playtest, 2026-11-12 22:06Z: "having
    /// to be near the build location to build is annoying". Off is the
    /// old rule, for replays and census hands that relied on it.
    pub anywhere: bool,
    /// How near its site a builder raises from, dish cells: from the
    /// building's middle, or for a wall from its line (plus a crystal's
    /// rim for a ghost placed on one). A builder walks straight at the
    /// site and stops the moment it is this near, on the side it came
    /// from. Owner, 2026-11-14 08:10Z: "Right now soldiers center
    /// themselves on the build spot but it would be best if they just
    /// started building when they got in range", and building a turret by
    /// the enemy, "keep my soldiers on one side". 6 (the turret's touch,
    /// 2, plus 4): a squad of eight stands in an arc on its side. Before
    /// it, 3 cells plus the soldier's place in its squad's sunflower round
    /// the ghost, so a squad walked round to stand on every side.
    pub reach: f32,
    /// The share of its price a standing building pays back when pulled
    /// down (`Game::demolish`, the building card's Demolish). Half, owner
    /// 2026-11-15 21:37Z ("Demolishing a building giving half back is
    /// good"), so pulling down and rebuilding elsewhere costs something;
    /// calling off a part-built one (`unbuild`) gives all of it back.
    pub demolish: f32,
}

fn repair_default() -> f32 {
    super::REPAIR_SECS
}

impl Default for BuildRules {
    fn default() -> Self {
        BuildRules {
            max: 110,
            gap: 2.5,
            raise: 8.0,
            repair: super::REPAIR_SECS,
            repair_near: false,
            turret_cost: 350.0,
            turret_hp: 300.0,
            turret_range: 24.0,
            turret_every: 0.5,
            turret_over: true,
            mortar_cost: 600.0,
            mortar_hp: 200.0,
            mortar_range: 80.0,
            mortar_min: 8.0,
            mortar_every: 4.0,
            mortar_blast: 3.0,
            mortar_flight: 0.6,
            mortar_speed: 35.0,
            sprayer_cost: 450.0,
            sprayer_hp: 200.0,
            sprayer_range: 24.0,
            sprayer_min: 4.0,
            sprayer_every: 1.5,
            sprayer_arc: 1.05,
            sprayer_spots: 6,
            sprayer_plain: 1.0,
            hunter_cost: 550.0,
            hunter_hp: 160.0,
            hunter_range: 60.0,
            hunter_min: 6.0,
            hunter_every: 5.0,
            hunter_blast: 3.0,
            hunter_flight: 0.1,
            hunter_speed: 80.0,
            hunter_hold: 12.0,
            lure_cost: 300.0,
            lure_hp: 150.0,
            lure_smell: 8.0,
            lure_r: 6.0,
            // 500 and 200 until 2026-12-11 (the owner's card "Sturdier or
            // cheaper pumps", after his Dec 10-11 play logs: 38 of 45 pumps
            // lost, a median 57 s alive against a 50 s payback, so draining
            // and buying soldiers netted about 5x what pumps did by 2:00).
            pump_cost: 400.0,
            pump_hp: 400.0,
            pump_rate: 5.0,
            pump_root: 0.22,
            pump_share: 0.0,
            drain_secs: 150.0,
            pump_up_rate: 1.5,
            pump_up_yield: 1.25,
            pump_up_cost: 400.0,
            pump_up_payback: 90.0,
            pump_smell: 0.0,
            render_cost: 600.0,
            render_food: 0.25,
            outpost_cost: 400.0,
            outpost_hp: 300.0,
            outpost_hoard: 0.25,
            siren_cost: 300.0,
            siren_hp: 150.0,
            siren_every: 4.0,
            siren_alarm: 150.0,
            siren_r: 15.0,
            siren_keep: 0.95,
            touch: 2.0,
            drain: 1.0,
            anywhere: true,
            reach: 6.0,
            demolish: 0.5,
        }
    }
}

/// A ghost's health, as a share of the whole building's.
const GHOST_HP: f32 = 0.1;

/// Dish cells a flood out from a building site covers before
/// `Game::walled_off` counts it open: past every rock-sealed pocket seen
/// (planet 7's held a crystal in 3,988 fine cells), and a bounded cost a
/// click (about 32,000 fine cells at the window's scale 2).
const POCKET: f32 = 8000.0;

/// Who a unit in the frame is.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Who {
    Soldier(usize),
    Larder,
    Building(usize),
    /// What lies on the ground (`starfall.rs`): a fall or a core.
    Drop(usize),
    /// A fallen soldier's body (`fallen.rs`), by soldier.
    Body(usize),
}

impl<W: World> Game<W> {
    /// The food a building of `kind` costs (a wall by its length).
    pub fn build_price(&self, kind: Kind, at: (f32, f32)) -> f32 {
        let b = self.rules.build;
        match kind {
            // The same for every design of a kind (owner, 2026-11-27
            // 21:42Z: "turret food cost doesn't change based on quality.
            // Only the shop cost is variable").
            Kind::Turret => b.turret_cost,
            Kind::Mortar => b.mortar_cost,
            Kind::Sprayer => b.sprayer_cost,
            Kind::Hunter => b.hunter_cost,
            Kind::Lure => b.lure_cost,
            Kind::Pump => b.pump_cost,
            Kind::Outpost => b.outpost_cost,
            Kind::Siren => b.siren_cost,
            // Never built: the game places it (`endless.rs`).
            Kind::Beacon => f32::INFINITY,
            Kind::Wall { to } => self.wall_price(at, to),
        }
    }

    /// Buildings standing or being raised.
    pub fn standing(&self) -> usize {
        self.buildings.iter().filter(|b| b.alive && !matches!(b.kind, Kind::Wall { .. })).count()
    }

    /// Why a building can't go at `at` now, or None if it can.
    pub fn build_blocked(&self, kind: Kind, at: (f32, f32)) -> Option<&'static str> {
        let sc = self.s();
        if self.bank < self.build_price(kind, at) {
            return Some("not enough food");
        }
        if self.rules.build.anywhere {
            if !self.soldiers.iter().any(|s| s.alive) {
                return Some("no soldier to build it");
            }
        } else if !self.reachable(at) {
            return Some("no soldier in range");
        }
        if let Kind::Wall { to } = kind {
            return (!self.rules.build.anywhere && !self.reachable(to)).then_some("no soldier in range");
        }
        // A pump snaps to its crystal's middle (owner, 2026-11-15: "it
        // should automatically center itself on the crystal"), so it is
        // judged there; the crystal's cells are not open ground.
        let at = if kind == Kind::Pump {
            let Some(c) = self.pump_crystal(at) else { return Some("a pump goes on a crystal") };
            if self.sealed(c) {
                return Some("a slime nest: no pump goes on it");
            }
            if self.pump_on(c).is_some() {
                return Some("this crystal has a pump: click it with the pump to upgrade");
            }
            self.world.crystals()[c].0
        } else {
            at
        };
        if kind != Kind::Pump && !self.world.open(at.0, at.1) {
            return Some("not open ground");
        }
        if self.walled_off(kind, at) {
            return Some("no way to walk there");
        }
        if self.standing() >= self.rules.build.max {
            return Some("too many buildings");
        }
        let gap = self.rules.build.gap * sc;
        if self.buildings.iter().any(|b| b.alive && !matches!(b.kind, Kind::Wall { .. }) && (b.at.0 - at.0).hypot(b.at.1 - at.1) < gap) {
            return Some("too close to another building");
        }
        None
    }

    /// Whether no living soldier can walk to a building placed at `at`
    /// (a pump's crystal middle): the ground by it lies in a pocket that
    /// rock or walls close all round (Engine 11-24, the run bot on planet
    /// 7, seed 1795106014: it put its first pump on a crystal in a sealed
    /// pocket of 3,988 fine cells across the rock maze, and the squad
    /// sent to raise it walked 50 cells, then stood 405 off against the
    /// rock for 110 s: off the walking map, `want` heads straight on).
    /// A flood out from the ground by the site over open ground and doors
    /// (side steps, as `distance_map` walks round a corner), until it
    /// meets a soldier's cell or covers `POCKET` dish cells, so a big
    /// region costs a bounded walk and only a small closed one refuses.
    /// The slime's bulwark and solid crystals don't count as closing it:
    /// both pass.
    pub(super) fn walled_off(&self, kind: Kind, at: (f32, f32)) -> bool {
        use super::paths::{cell, GOAL_SEARCH, RIM};
        let sc = self.s();
        let (w, h) = self.world.size();
        let open = |i: usize| {
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            self.world.open(x, y) || self.door_at(x, y)
        };
        // The ground a builder would stand on: the site, or for a pump
        // (or a site on a crystal) the nearest open cell past its rim.
        let from = match self.solid_at(at) {
            None if open(cell(w, h, at)) => Some(cell(w, h, at)),
            solid => {
                let r = solid.map_or(0.0, |(_, r)| r) + (RIM + GOAL_SEARCH) * sc;
                let (cx, cy, n) = (at.0.floor() as i64, at.1.floor() as i64, r.ceil() as i64);
                let mut best: Option<(f32, usize)> = None;
                for y in (cy - n).max(0)..=(cy + n).min(h as i64 - 1) {
                    for x in (cx - n).max(0)..=(cx + n).min(w as i64 - 1) {
                        let i = y as usize * w + x as usize;
                        let d = (x as f32 + 0.5 - at.0).hypot(y as f32 + 0.5 - at.1);
                        let ground = open(i) && self.solid_at((x as f32 + 0.5, y as f32 + 0.5)).is_none();
                        if d <= r && ground && best.is_none_or(|b| d < b.0) {
                            best = Some((d, i));
                        }
                    }
                }
                best.map(|b| b.1)
            }
        };
        let Some(from) = from else { return kind == Kind::Pump };
        let mine: std::collections::HashSet<usize> = self.soldiers.iter().filter(|s| s.alive).map(|s| cell(w, h, (s.x, s.y))).collect();
        if mine.is_empty() {
            return false;
        }
        let cap = (POCKET * sc * sc) as usize;
        let mut seen = std::collections::HashSet::from([from]);
        let mut todo = vec![from];
        while let Some(i) = todo.pop() {
            if mine.contains(&i) || seen.len() >= cap {
                return false;
            }
            let (x, y) = (i % w, i / w);
            for j in [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten() {
                if open(j) && seen.insert(j) {
                    todo.push(j);
                }
            }
        }
        true
    }

    /// The crystal a pump placed at `at` goes on: the nearest whose disc,
    /// and a cell or two round it, holds the point (`crystal_at`, the
    /// harvest click's), so a click on its rim finds it.
    pub fn pump_crystal(&self, at: (f32, f32)) -> Option<usize> {
        self.crystal_at(at).map(|(i, _)| i)
    }

    /// The pump (standing or a ghost) on crystal `c`, if any.
    pub fn pump_on(&self, c: usize) -> Option<usize> {
        self.buildings.iter().position(|b| b.alive && b.kind == Kind::Pump && b.crystal == Some(c))
    }

    /// Food a second pump `b` draws while its crystal lasts: the larger of
    /// `pump_rate`, `pump_root` times the root of its crystal's starting
    /// food and `pump_share` of it, times
    /// `pump_up_rate` a level past the first. 0 for anything else.
    pub fn pump_draw(&self, b: usize) -> f32 {
        let Some(bd) = self.buildings.get(b).filter(|bd| bd.kind == Kind::Pump) else { return 0.0 };
        let Some(c) = bd.crystal else { return 0.0 };
        let r = self.rules.build;
        let full = self.start_charge.get(c).copied().unwrap_or(0.0) / self.rules.charge;
        (r.pump_rate + r.pump_root * full.max(0.0).sqrt() + r.pump_share * full) * r.pump_up_rate.powi(i32::from(bd.level.max(1)) - 1)
    }

    /// Food banked for each food's worth of charge soldiers take from
    /// crystal `c` (`BuildRules::drain_secs`): its level-1 pump draw over
    /// that many seconds, over its starting food. 1 when off.
    pub fn drain_worth(&self, c: usize) -> f32 {
        let r = self.rules.build;
        let full = self.start_charge.get(c).copied().unwrap_or(0.0) / self.rules.charge;
        if r.drain_secs <= 0.0 || full <= 0.0 {
            return 1.0;
        }
        (r.pump_rate + r.pump_root * full.sqrt() + r.pump_share * full) * r.drain_secs / full
    }

    /// Whether a pump on crystal `c` pays: the crystal holds more than
    /// `PUMP_DRY` of its starting charge. A pump never drains it (owner,
    /// 2026-11-15), so only the mould eating it stops one; the share, not
    /// 0, because a crystal eaten down keeps crumbs on its cells.
    pub fn pump_flows(&self, c: usize) -> bool {
        let start = self.start_charge.get(c).copied().unwrap_or(0.0);
        self.world.crystals().get(c).is_some_and(|x| start > 0.0 && x.1 > PUMP_DRY * start)
    }

    /// The food each food's worth of charge pump `b` draws banks
    /// (`pump_up_yield` a level past the first).
    pub fn pump_yield(&self, b: usize) -> f32 {
        let level = self.buildings.get(b).map_or(1, |bd| bd.level.max(1));
        self.rules.build.pump_up_yield.powi(i32::from(level) - 1)
    }

    /// What upgrading building `b` costs now, or None if it can't be
    /// upgraded (not a standing pump, or at `PUMP_LEVELS`).
    pub fn upgrade_price(&self, b: usize) -> Option<f32> {
        let bd = self.buildings.get(b).filter(|bd| bd.up())?;
        match bd.kind {
            Kind::Pump if bd.level < PUMP_LEVELS => {
                let r = self.rules.build;
                let adds = self.pump_draw(b) * self.pump_yield(b) * (r.pump_up_rate * r.pump_up_yield - 1.0);
                Some((r.pump_up_cost * f32::from(bd.level)).max(r.pump_up_payback * adds))
            }
            Kind::Turret if bd.level < TURRET_LEVELS => Some(self.rules.build.render_cost),
            // Harden (`doors`): each level at the wall's first price. A door
            // cut into a wall hardens with it, so only its wall does.
            Kind::Wall { to } if bd.level < super::WALL_LEVELS && !(bd.door && self.door_host(bd.at, to).is_some()) && !self.hardening_now(b) => Some(self.wall_price(bd.at, to)),
            _ => None,
        }
    }

    /// **The gun turret `k` fires** (owner, 2026-11-27: "Turrets should be
    /// more similar to guns that you can buy them"): its own loadout's
    /// (`Building::gun`) while it has one, else the turrets' default
    /// (`Game::turret_gun`, `Cmd::Arm(TURRET_DECK, ..)`). A loadout with
    /// no gun fires the standard rifle at these rules, so the squad's
    /// Longer barrels and Faster trigger reach turrets too (he, 05:52Z:
    /// turrets were "underpowered right now compared to guns (with squad
    /// upgrade)"). None: the turrets' default.
    ///
    /// A mortar, sprayer or hunter has no gun (its body is its own): the
    /// standard rifle, so the casts its shots carry (`release`) don't
    /// fly as far as the turrets' long gun (adversarial review,
    /// 2026-11-27).
    pub fn turret_gun(&self, k: Option<usize>) -> Gun {
        let b = k.and_then(|k| self.buildings.get(k));
        // A bought design fires the plain rifle scaled by its own rolls
        // (`design_rolls`): its loadout is the design and cards, no gun
        // (owner, 2026-11-27 21:36Z).
        // Since 2026-11-28 a design's family rolls its own fan: bullets a
        // pull and their spread (a Flak's 2 to 6, a Repeater's wilder aim);
        // reach and rate stay its rolls on the rifle (`turret_reach`).
        if let Some(d) = k.filter(|_| b.is_some_and(|b| b.kind == Kind::Turret)).and_then(|k| self.design_at(k)) {
            return Gun { spread: d.spread, shots: d.shots.max(1), ..Gun::standard(&self.rules) };
        }
        if b.is_some_and(|b| b.kind != Kind::Turret || b.slot.is_some()) {
            return Gun::standard(&self.rules);
        }
        let g = match b.filter(|b| b.deck.is_some()) {
            Some(b) => b.gun,
            None => self.turret_gun,
        };
        g.unwrap_or_else(|| Gun::standard(&self.rules))
    }

    /// How far turret `k` sees and fires, dish cells: `BuildRules::
    /// turret_range` is a turret's reach with the average rifle, and a
    /// gun reaches that times its range over the rifle's (a long gun
    /// farther, a scattergun closer), stretched by its Range cards.
    pub fn turret_reach(&self, k: Option<usize>) -> f32 {
        let g = self.turret_gun(k);
        let m = self.turret_mods_of(k);
        self.rules.build.turret_range * g.range / RIFLE_RANGE * k.map_or(1.0, |k| self.design_rolls(k).0) * (1.0 + self.rules.range_card * m.reach as f32)
    }

    /// How far round turret `k` its Render pays (`render_pay`), dish
    /// cells: the rifle's reach with its Range cards, whatever gun it
    /// holds, so a long gun's reach doesn't multiply the kill box's
    /// income (adversarial review, 2026-11-27: 2.8x the area of a rifle
    /// turret's on the gun alone).
    pub fn render_reach(&self, k: usize) -> f32 {
        let g = Gun::standard(&self.rules);
        let m = self.turret_mods_of(Some(k));
        self.rules.build.turret_range * g.range / RIFLE_RANGE * self.design_rolls(k).0 * (1.0 + self.rules.range_card * m.reach as f32)
    }

    /// Seconds between turret `k`'s shots: `BuildRules::turret_every` with
    /// the average rifle, divided by the gun's rate over the rifle's (a
    /// turret fires twice as fast as a soldier holding the same gun) and
    /// by its Rate cards.
    pub fn turret_every(&self, k: Option<usize>) -> f32 {
        let g = self.turret_gun(k);
        let m = self.turret_mods_of(k);
        self.rules.build.turret_every * RIFLE_RATE / g.rate.max(0.01) / k.map_or(1.0, |k| self.design_rolls(k).1) / (1.0 + self.rules.rate_card * m.rate as f32).max(0.01)
    }

    /// **Building `k`'s turret design** (owner, 2026-11-27: turrets are
    /// bought like guns, `turrets::Turret`): the one in the quick-build
    /// slot it was built from (`Building::slot`, `Game::designs`). None
    /// outside a run, or for a building placed by kind, which fires by
    /// `BuildRules` alone.
    pub fn design_at(&self, k: usize) -> Option<Turret> {
        self.buildings.get(k).and_then(|b| b.slot).and_then(|s| self.designs.get(s as usize).copied().flatten())
    }

    /// **Places quick-build slot `s`'s design at `at`** (`Cmd::Place`): the
    /// building its kind raises, at that kind's food price (the same for
    /// every design, owner 21:42Z), firing by its rolls and cards.
    pub fn place_design(&mut self, s: usize, at: (f32, f32)) -> bool {
        let Some(d) = self.designs.get(s).copied().flatten() else { return false };
        if !self.build(design_kind(d.kind), at) {
            return false;
        }
        let k = self.buildings.len() - 1;
        self.buildings[k].slot = Some(s as u8);
        true
    }

    /// The quick-build slots whose design building `k` could fire (Refit,
    /// 2026-11-28): every filled slot whose design is of `k`'s body, its
    /// own among them.
    pub fn refits(&self, k: usize) -> Vec<usize> {
        let Some(bd) = self.buildings.get(k).filter(|b| b.alive) else { return Vec::new() };
        (0..self.designs.len()).filter(|&s| self.designs[s].is_some_and(|d| design_kind(d.kind) == bd.kind)).collect()
    }

    /// **Refit building `k` to slot `s`'s design** (`Cmd::Refit`): it fires
    /// that design's rolls and loadout from the next shot. Only a design of
    /// its own body (a turret stays a turret), only a building that already
    /// fires a design. False otherwise or if it already fires `s`'s.
    pub fn refit(&mut self, k: usize, s: usize) -> bool {
        let ok = self.buildings.get(k).is_some_and(|b| b.alive && b.slot.is_some() && b.slot != Some(s as u8)) && self.refits(k).contains(&s);
        if ok {
            self.buildings[k].slot = Some(s as u8);
        }
        ok
    }

    /// Building `k`'s design rolls: (reach, rate) multipliers, 1 without.
    /// What quick-build slot `s` places (`Game::designs`) and the reach
    /// rings its ghost shows, dish cells: its kind's reach (and blind
    /// ring) by the design's range roll and its loadout's Range cards.
    pub fn design_rings(&self, s: usize) -> Option<(Kind, Vec<f32>)> {
        let d = self.designs.get(s).copied().flatten()?;
        let b = &self.rules.build;
        let m = self.design_decks.get(s).copied().flatten().map_or_else(super::BulletMods::default, |d| crate::mould::rounds::flight(&d.cards()));
        let up = d.range * (1.0 + self.rules.range_card * m.reach as f32);
        let kind = design_kind(d.kind);
        let rings = match kind {
            Kind::Mortar => vec![b.mortar_range * up, b.mortar_min],
            Kind::Sprayer => vec![b.sprayer_range * up],
            Kind::Hunter => vec![b.hunter_range * up, b.hunter_min],
            _ => vec![b.turret_range * up],
        };
        Some((kind, rings))
    }

    pub fn design_rolls(&self, k: usize) -> (f32, f32) {
        self.design_at(k).map_or((1.0, 1.0), |d| (d.range, d.rate))
    }

    /// Whether building `k` sees and fires over walls: its design's roll,
    /// else `BuildRules::turret_over` (the hunter never, the mortar always).
    pub fn fires_over(&self, k: usize) -> bool {
        let Some(b) = self.buildings.get(k) else { return self.rules.build.turret_over };
        match (b.kind, self.design_at(k)) {
            (Kind::Mortar, _) => true,
            (Kind::Hunter, _) => false,
            (_, Some(d)) => d.over,
            _ => self.rules.build.turret_over,
        }
    }

    /// The standing turret whose middle is within its touch of `at` (fine
    /// cells), nearest first: the one a click on it upgrades.
    pub fn turret_at(&self, at: (f32, f32)) -> Option<usize> {
        let r = self.rules.build.touch * self.s() * 1.5;
        (0..self.buildings.len())
            .filter(|&k| self.buildings[k].alive && self.buildings[k].kind == Kind::Turret)
            .map(|k| (k, (self.buildings[k].at.0 - at.0).hypot(self.buildings[k].at.1 - at.1)))
            .filter(|&(_, d)| d <= r)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// The kill box pays (`BuildRules::render_food`): each shot's kills
    /// that landed within a rendering turret's range, into the bank, once
    /// a frame, and each cast's where its burst went off (`Rounds::flush`,
    /// 2026-11-16: before, a blasting kill box paid less than a plain
    /// one). Returns the food.
    pub(crate) fn render_pay(&mut self, hits: &[(Option<(f32, f32)>, u32)]) -> f32 {
        let b = self.rules.build;
        if b.render_food <= 0.0 {
            return 0.0;
        }
        // The turrets' reach with their deck's Range cards (`turret_mods`),
        // as they aim and fire (independent review, 2026-11-16).
        // Each turret's own Range cards when it has a deck of its own
        // (`Building::deck`, 2026-11-19).
        let reach_of = |k: usize| self.render_reach(k) * self.s();
        let renders: Vec<((f32, f32), f32)> = self.buildings.iter().enumerate().filter(|(_, t)| t.up() && t.kind == Kind::Turret && t.level >= 2).map(|(k, t)| (t.at, reach_of(k))).collect();
        if renders.is_empty() {
            return 0.0;
        }
        let n: u32 = hits.iter().filter_map(|&(h, k)| h.filter(|h| renders.iter().any(|&(t, reach)| (t.0 - h.0).hypot(t.1 - h.1) <= reach)).map(|_| k)).sum();
        let food = n as f32 * b.render_food;
        self.earn(Got::KillBox, food);
        self.rendered += food;
        food
    }

    /// Upgrade pump `b` a level (`Cmd::Upgrade`), paid from the bank at
    /// once. True if it went up.
    pub fn upgrade(&mut self, b: usize) -> bool {
        match self.upgrade_price(b) {
            Some(p) if self.bank >= p => {
                let what = if matches!(self.buildings[b].kind, Kind::Wall { .. }) { Paid::Harden } else { Paid::Upgrade };
                self.spend(what, p, self.buildings[b].at, Some(b));
                self.spent += p;
                if matches!(self.buildings[b].kind, Kind::Wall { .. }) {
                    self.start_harden(b);
                } else {
                    self.buildings[b].level += 1;
                }
                true
            }
            _ => false,
        }
    }

    /// Place a building of `kind` at `at` (fine cells), paid now. True if
    /// placed. With `BuildRules::raise` 0 it is whole at once.
    pub fn build(&mut self, kind: Kind, at: (f32, f32)) -> bool {
        if self.build_blocked(kind, at).is_some() {
            return false;
        }
        let price = self.build_price(kind, at);
        self.spend(Paid::of(kind), price, at, Some(self.buildings.len()));
        self.spent += price;
        let crystal = if kind == Kind::Pump { self.pump_crystal(at) } else { None };
        // On its crystal's middle (`build_blocked`).
        let at = crystal.map_or(at, |c| self.world.crystals()[c].0);
        let b = self.rules.build;
        let hp = match kind {
            Kind::Turret => b.turret_hp,
            Kind::Mortar => b.mortar_hp,
            Kind::Sprayer => b.sprayer_hp,
            Kind::Hunter => b.hunter_hp,
            Kind::Lure => b.lure_hp,
            Kind::Pump => b.pump_hp,
            Kind::Outpost => b.outpost_hp,
            Kind::Siren => b.siren_hp,
            Kind::Beacon => self.rules.endless.beacon_hp,
            Kind::Wall { .. } => self.wall_full(1),
        };
        // A ghost starts at a tenth of its health and gains the rest as it
        // rises (`raise`), so a half-built building is weaker.
        let home = if let Kind::Wall { to } = kind { self.wall_home(at, to) } else { (0.0, 0.0) };
        // The ground cleared under it: the trees whose trunks it stands on
        // go (the owner 12-04 17:29Z: "building through trees should
        // remove them"), so a wall never runs through a trunk or a turret
        // sits in a crown.
        self.clear_trees_under(kind, at);
        self.buildings.push(Building { kind, at, hp: GHOST_HP * hp, max_hp: hp, built: 0.0, alive: true, on: true, working: false, crystal, ready: 0, touching: 0, aim: None, dense: 0, drew: 0.0, level: 1, home, door: false, next: 0, deck: None, loadout: None, gun: None, slot: None });
        if b.raise <= 0.0 {
            let k = self.buildings.len() - 1;
            self.raise(k, 1.0);
        }
        true
    }

    /// Add `amount` (0..1 of the whole) to building `k`; at 1 it stands,
    /// and a wall writes its cells into the world. The soldier controls
    /// thread's build order calls this.
    pub fn raise(&mut self, k: usize, amount: f32) {
        let Some(b) = self.buildings.get(k).copied() else { return };
        if !b.alive || b.built >= 1.0 {
            return;
        }
        let built = (b.built + amount).min(1.0);
        self.buildings[k].built = built;
        self.buildings[k].hp = (b.hp + (1.0 - GHOST_HP) * b.max_hp * (built - b.built)).min(b.max_hp);
        if built >= 1.0 && matches!(b.kind, Kind::Wall { .. }) {
            self.wall_bands(k);
        }
    }

    /// Call off ghost `b` (`Cmd::Unbuild`): it is gone and its whole price
    /// goes back to the bank, however far it had risen (owner, 2026-11-14:
    /// "There should be no maintenance costs in this game", so a change of
    /// mind costs only the builders' time). Its builders take their next
    /// order (`build_turn`). The food returned, or None if `b` is not a
    /// ghost (a standing building is not sold back).
    pub fn unbuild(&mut self, b: usize) -> Option<f32> {
        // (The endless mode's beacon is never called off or pulled down: its
        // price is infinite, and pulled down it lost the game with an
        // infinite refund, the review 12-01.)
        let bd = self.buildings.get(b).copied().filter(|bd| bd.alive && bd.built < 1.0 && bd.kind != Kind::Beacon)?;
        let price = self.build_price(bd.kind, bd.at);
        self.buildings[b].alive = false;
        self.refund(Paid::of(bd.kind), price, bd.at, b);
        self.spent -= price;
        Some(price)
    }

    /// Pull down standing building `b` (`Cmd::Demolish`): it is gone and
    /// `BuildRules::demolish` of its price comes back. Not a wall: its
    /// cells are the world's (the GPU dish has no way to lift them yet),
    /// and not a ghost (`unbuild` calls those off for the whole price).
    /// The food returned, or None.
    pub fn demolish(&mut self, b: usize) -> Option<f32> {
        let bd = self.buildings.get(b).copied().filter(|bd| bd.alive && bd.built >= 1.0 && !matches!(bd.kind, Kind::Wall { .. } | Kind::Beacon))?;
        let back = self.rules.build.demolish * self.build_price(bd.kind, bd.at);
        self.buildings[b].alive = false;
        self.refund(Paid::of(bd.kind), back, bd.at, b);
        self.spent -= back;
        Some(back)
    }

    /// The ghost nearest `p` within its footprint and a cell, if any (the
    /// window's cancel click; a wall by its line).
    pub fn ghost_at(&self, p: (f32, f32)) -> Option<usize> {
        self.nearest_building(p, |bd| bd.built < 1.0)
    }

    /// The live building nearest `p` within its footprint and a cell,
    /// standing or not (the window's click that selects a building, owner
    /// 2026-11-15 19:51Z).
    pub fn building_at(&self, p: (f32, f32)) -> Option<usize> {
        self.nearest_building(p, |_| true)
    }

    fn nearest_building(&self, p: (f32, f32), keep: impl Fn(&Building) -> bool) -> Option<usize> {
        let r = (self.rules.build.touch + 1.0) * self.s();
        let d = |bd: &Building| {
            let q = match bd.kind {
                // A wall's line: it is one band at every level since 11-28
                // (until 11-30 this still reached toward the home side as
                // far as Thicken's old bands, so a click beside a hardened
                // wall's home face picked it).
                Kind::Wall { to } => super::paths::nearest_on(bd.at, to, p),
                _ => bd.at,
            };
            (q.0 - p.0).hypot(q.1 - p.1)
        };
        (0..self.buildings.len())
            .filter(|&b| self.buildings[b].alive && keep(&self.buildings[b]))
            .map(|b| (b, d(&self.buildings[b])))
            .filter(|&(_, x)| x <= r)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(b, _)| b)
    }

    /// The unfinished building a click at `p` means (owner 2026-11-15:
    /// "If you start building something but have to stop you should just
    /// need to click again to get the squad to resume building"): a ghost
    /// under the click (`ghost_at`), else the pump rig still going up on
    /// the crystal under it, whose rim reaches past a ghost's footprint.
    /// The window sends builders back to it with `Order::Build`: no new
    /// placement, so nothing is paid twice.
    pub fn unfinished_at(&self, p: (f32, f32)) -> Option<usize> {
        self.ghost_at(p).or_else(|| self.pump_crystal(p).and_then(|c| self.pump_on(c)).filter(|&b| !self.buildings[b].up()))
    }

    /// The hurt standing building under `p` (`Game::hurt`): a right click
    /// on it sends the squad to repair it (2026-11-28), as one on a ghost
    /// sends it back to build.
    pub fn hurt_at(&self, p: (f32, f32)) -> Option<usize> {
        self.building_at(p).filter(|&b| self.hurt(b))
    }

    /// Switch lure or siren `k` on or off. True if it is one.
    pub fn toggle(&mut self, k: usize) -> bool {
        match self.buildings.get_mut(k) {
            Some(b) if b.alive && matches!(b.kind, Kind::Lure | Kind::Siren) => {
                b.on = !b.on;
                true
            }
            _ => false,
        }
    }

    /// Whether a turret's shell clears the line from `a` to `b`: as
    /// `clear_line`, but over built walls (`World::wall_cell`, standing or
    /// rubble), so a turret behind its own wall fires over it at the slime
    /// outside (`squad::over_wall`, the frame's twin). Rock still blocks.
    pub fn lob_line(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (w, h) = self.world.size();
        crate::mould::squad::path(w, h, a, b).into_iter().all(|i| self.world.wall_cell(i as usize) || self.world.clear((i as usize % w) as f32 + 0.5, (i as usize / w) as f32 + 0.5))
    }

    /// Shells at `to` from building `k` with cards `m` (`Kind::Mortar`,
    /// `Kind::Hunter`): the next cast in the cards' turn, a multicast's
    /// volley fanned round the aim and pellets fanned within each, every
    /// one `blast` dish cells times its ammo's reach wide (capped at
    /// `squad::R_MAX` fine cells), in the air `flight` seconds plus its
    /// distance over `speed` dish cells a second (`Game::shells`).
    fn fire_shells(&mut self, k: usize, m: &super::BulletMods, to: (f32, f32), blast: f32, flight: f32, speed: f32) {
        let sc = self.s();
        let t = self.world.ticks();
        let at = self.buildings[k].at;
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let d = dx.hypot(dy).max(0.1);
        let n = m.casts;
        let cast = if n > 0 {
            let c = self.buildings[k].next % n;
            self.buildings[k].next = (c + 1) % n;
            m.cycle[c as usize]
        } else {
            0
        };
        let mut volley = vec![cast];
        while let Some(&w) = volley.last().filter(|&&c| c > 0).map(|&c| &m.with[c as usize - 1]).filter(|&&w| w > 0 && !volley.contains(&w)) {
            volley.push(w);
        }
        self.multicast += volley.len() as u32 - 1;
        let nv = volley.len();
        let a0 = dy.atan2(dx);
        // Its design's family (2026-11-28): a strike times its blast roll,
        // and a cluster (a Bombard's 2 to 6 shells) spread evenly round
        // the aim within its spread, each shell its own strike.
        let (n_shells, spread, blast) = self.design_at(k).map_or((1, 0.0, blast), |d| (d.shots.max(1), d.spread, blast * d.blast));
        for (v, &cast) in volley.iter().enumerate() {
            let ammo = if cast > 0 { m.ammo[cast as usize - 1] } else { Default::default() };
            let shape = ammo.set.shape();
            let r = (blast * sc * ammo.reach()).min(crate::mould::squad::R_MAX) * shape.r;
            let side = if nv > 1 { (v as f32 / (nv - 1) as f32 * 2.0 - 1.0) * crate::mould::rounds::VOLLEY_FAN } else { 0.0 };
            let pellets = shape.pellets.max(1);
            for p in 0..pellets {
                let a = a0 + side + if pellets > 1 { (p as f32 / (pellets - 1) as f32 * 2.0 - 1.0) * shape.fan } else { 0.0 };
                let mid = (at.0 + a.cos() * d, at.1 + a.sin() * d);
                for c in 0..n_shells {
                    // The first at the aim, the rest on a ring round it.
                    let to = if c == 0 || spread <= 0.0 {
                        mid
                    } else {
                        let q = std::f32::consts::TAU * c as f32 / (n_shells - 1) as f32 + a0;
                        (mid.0 + q.cos() * spread * sc, mid.1 + q.sin() * spread * sc)
                    };
                    let far = (to.0 - at.0).hypot(to.1 - at.1);
                    let lands = t + self.secs(flight + far / sc / speed.max(0.1)).max(1);
                    self.shells_fired += 1;
                    self.shells.push(Shell { from: at, to, fired: t, lands, r, cast, mortar: k });
                }
            }
        }
    }

    /// The middle of the thickest 3 x 3 dish cells of slime within `r` fine
    /// cells of `at` (the mould grid a dish cell a square, as
    /// `walkers_in`); None with no grid or no slime there. A hunter aims
    /// here on a crystal it marks: its middle was often bare, the slime
    /// eating round its rim (first film, 11-24: 7 killed in 4 shells).
    fn thickest_near(&self, at: (f32, f32), r: f32) -> Option<(f32, f32)> {
        let (w, h) = self.world.size();
        let bin = (self.world.scale() as usize).max(1);
        let g = self.world.mould_grid(bin)?;
        let (gw, gh) = (w.div_ceil(bin) as i64, h.div_ceil(bin) as i64);
        let b = bin as f32;
        let span = (r / b).ceil() as i64;
        let (cx, cy) = ((at.0 / b) as i64, (at.1 / b) as i64);
        let mut best: Option<(u32, (f32, f32))> = None;
        for y in (cy - span).max(0)..(cy + span + 1).min(gh) {
            for x in (cx - span).max(0)..(cx + span + 1).min(gw) {
                let p = ((x as f32 + 0.5) * b, (y as f32 + 0.5) * b);
                if (p.0 - at.0).hypot(p.1 - at.1) > r {
                    continue;
                }
                let mut n = 0;
                for yy in (y - 1).max(0)..(y + 2).min(gh) {
                    for xx in (x - 1).max(0)..(x + 2).min(gw) {
                        n += g.get((yy * gw + xx) as usize).copied().unwrap_or(0);
                    }
                }
                if n > 0 && best.is_none_or(|(m, _)| n > m) {
                    best = Some((n, p));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// **A hunter's mark** (`Kind::Hunter`) from `at`: the first in this
    /// order within `reach` fine cells, no nearer than `min`, on a clear
    /// line (`clear_line`: rock and walls stop a flat shot). The middle of
    /// the nearest crystal with `hunter_hold` slime on it (`World::crystal_covered_each`
    /// on the GPU world, the walkers on its disc elsewhere): the slime's
    /// size follows the crystals it holds (owner, 11-21), so this is the
    /// slime the player most wants gone, and the nearest, not the most
    /// held, lets the player choose the crystal by where they build (the
    /// most held is the slime's own start crystal, all game), at its
    /// thickest slime (`thickest_near`). Then a ripening fruit, the
    /// nearest mini-boss, the nearest marching raid, the origin's heart,
    /// and last `aim`, the thickest slime it sees.
    pub fn hunter_mark(&self, at: (f32, f32), reach: f32, min: f32, aim: Option<(f32, f32)>) -> Option<((f32, f32), HunterMark)> {
        let ok = |p: (f32, f32)| {
            let d = (p.0 - at.0).hypot(p.1 - at.1);
            d >= min && d <= reach && self.clear_line(at, p)
        };
        let near = |p: &(f32, f32)| (p.0 - at.0).hypot(p.1 - at.1);
        let crystals = self.world.crystals();
        let covered = self.world.crystal_covered_each();
        let on = |c: usize| if covered.is_empty() { self.world.walkers_in(crystals[c].0, self.world.crystal_r(c)) as usize } else { covered.get(c).copied().unwrap_or(0) };
        let hold = self.rules.build.hunter_hold.max(1.0) as usize;
        let crystal = (0..crystals.len())
            .map(|c| crystals[c].0)
            .enumerate()
            .filter(|&(c, p)| ok(p) && on(c) >= hold)
            .min_by(|a, b| near(&a.1).total_cmp(&near(&b.1)))
            .map(|(c, p)| self.thickest_near(p, self.world.crystal_r(c) + 2.0 * self.world.scale()).filter(|&q| ok(q)).unwrap_or(p));
        let nearest = |v: Vec<(f32, f32)>| v.into_iter().filter(|&p| ok(p)).min_by(|a, b| near(a).total_cmp(&near(b)));
        let fruit = self.fruits.live.filter(|f| f.members > 0).map(|f| f.centre).filter(|&p| ok(p));
        let boss = || nearest(self.bosses.live.iter().filter(|b| b.members > 0).map(|b| b.centre).collect());
        let raid = || nearest(self.raids.marching.iter().filter(|m| m.members > 0).map(|m| m.centre).collect());
        let origin = || self.stand.live.filter(|h| h.origin && h.members > 0).map(|h| h.centre).filter(|&p| ok(p));
        crystal
            .map(|p| (p, HunterMark::Crystal))
            .or(fruit.map(|p| (p, HunterMark::Fruit)))
            .or_else(|| boss().map(|p| (p, HunterMark::Boss)))
            .or_else(|| raid().map(|p| (p, HunterMark::Raid)))
            .or_else(|| origin().map(|p| (p, HunterMark::Origin)))
            .or_else(|| aim.filter(|&p| ok(p)).map(|p| (p, HunterMark::Slime)))
    }

    /// The buildings' turn before the frame: their units (and a turret's
    /// shot) into the frame, a lure's food out of the bank.
    pub(super) fn building_units(&mut self, units: &mut Vec<UnitIn>, shots: &mut Vec<ShotIn>, shooters: &mut Vec<super::Firer>, who: &mut Vec<Who>, from: &mut Vec<Option<usize>>) {
        let r = self.rules;
        let b = r.build;
        let sc = self.s();
        let t = self.world.ticks();
        let strike = (r.strike * sc).min(crate::mould::squad::R_MAX);
        // Mortar shells that come down this frame: a short leg into their
        // landing point, as wide as the shell's strike, fired by their
        // mortar (`Firer`), so its cast, kills and Render go to it. The
        // shell was in the air until now: nothing on its way was hit.
        let mut i = 0;
        while i < self.shells.len() {
            let sh = self.shells[i];
            if sh.lands > t {
                i += 1;
                continue;
            }
            self.shells.remove(i);
            let (dx, dy) = (sh.to.0 - sh.from.0, sh.to.1 - sh.from.1);
            let d = dx.hypot(dy).max(1e-3);
            let (ux, uy) = (dx / d, dy / d);
            shots.push(ShotIn { from: (sh.to.0 - ux, sh.to.1 - uy), to: (sh.to.0 + 0.5 * ux, sh.to.1 + 0.5 * uy), r: sh.r, over: true });
            shooters.push((None, sh.cast, Some(sh.mortar)));
            self.shells_landed += 1;
        }
        // Sweeps the window has drawn and the rounds have laid go.
        let shown = self.secs(SPRAY_SHOW).max(1);
        self.sprays.retain(|s| !s.laid || s.fired + shown > t);
        for k in 0..self.buildings.len() {
            let bd = self.buildings[k];
            // A pump's `working` is decided after the frame
            // (`building_out`), so it is not cleared here: the window
            // draws while the GPU runs the frame (`begin_step` then
            // `finish_step` apart), and clearing it here put every
            // pump's lamps and charge out for one drawn frame in two, a
            // rapid blink (owner, 2026-11-20: "The crystal pump rapid
            // blinking looks bad").
            if bd.kind != Kind::Pump {
                self.buildings[k].working = false;
            }
            if !bd.alive || matches!(bd.kind, Kind::Wall { .. }) {
                continue;
            }
            let mut u = UnitIn { x: bd.at.0, y: bd.at.1, touch: b.touch * sc, ..UnitIn::default() };
            if !bd.up() {
                // A ghost does nothing yet, but the mould can wear it.
                units.push(u);
                who.push(Who::Building(k));
                from.push(None);
                continue;
            }
            let mut crystal = None;
            match bd.kind {
                Kind::Turret => {
                    // The turrets' cards (`Game::turret_deck`, 2026-11-16):
                    // their Range and Rate cards stretch every turret's
                    // reach and rate as they do a squad's gun, and each
                    // shot carries the next cast in the deck's turn, as a
                    // soldier's does (`Building::next`). No deck, plain
                    // strikes as before.
                    let m = self.turret_mods_of(Some(k));
                    // Its gun (2026-11-27): reach, rate, and a
                    // scattergun's fan of bullets a shot.
                    let gun = self.turret_gun(Some(k));
                    let reach = self.turret_reach(Some(k)) * sc;
                    u.sight = reach;
                    // A turret sees and fires over walls (`UnitIn::over`,
                    // `lob_line`); a soldier's gun does not (owner,
                    // 2026-11-16 19:50Z: "turrets can fire over walls,
                    // lobbed fire goes over walls, but regular guns shots
                    // do not"). Its shell still stops at rock.
                    let over = self.fires_over(k);
                    u.over = over;
                    if bd.ready <= t && self.bank >= r.price && bd.dense >= r.aim_min {
                        if let Some(aim) = bd.aim {
                            let (dx, dy) = (aim.0 - bd.at.0, aim.1 - bd.at.1);
                            let d = dx.hypot(dy).max(0.1);
                            if d <= reach + 4.0 && if over { self.lob_line(bd.at, aim) } else { self.clear_line(bd.at, aim) } {
                                // From the barrel tip, not the turret's middle
                                // (art director, 11-14: the drawn head's barrels
                                // reach 1.7 touch radii), capped at half the way
                                // to the aim so mould at its foot is still hit.
                                // The line was checked clear from the middle,
                                // which covers the barrel.
                                let mz = (TURRET_MUZZLE * b.touch * sc).min(0.5 * d);
                                let from = (bd.at.0 + dx / d * mz, bd.at.1 + dy / d * mz);
                                let n = m.casts;
                                let cast = if n > 0 {
                                    let c = bd.next % n;
                                    self.buildings[k].next = (c + 1) % n;
                                    m.cycle[c as usize]
                                } else {
                                    0
                                };
                                // Its multicast volley, fanned as a gun's.
                                let mut volley = vec![cast];
                                while let Some(&w) = volley.last().filter(|&&c| c > 0).map(|&c| &m.with[c as usize - 1]).filter(|&&w| w > 0 && !volley.contains(&w)) {
                                    volley.push(w);
                                }
                                self.multicast += volley.len() as u32 - 1;
                                let nv = volley.len();
                                let a0 = dy.atan2(dx);
                                for (v, &cast) in volley.iter().enumerate() {
                                    // Its bullet card (`bullets::Ammo`), as a
                                    // soldier's: damage widens the strike, its
                                    // set's pellets fan, range stretches the reach.
                                    // Its spread is not read: a turret aims true,
                                    // as it did before it took cards.
                                    let ammo = if cast > 0 { m.ammo[cast as usize - 1] } else { Default::default() };
                                    let shape = ammo.set.shape();
                                    let hit_r = (strike * ammo.reach()).min(crate::mould::squad::R_MAX) * shape.r;
                                    let far = reach * ammo.range();
                                    let side = if nv > 1 { (v as f32 / (nv - 1) as f32 * 2.0 - 1.0) * crate::mould::rounds::VOLLEY_FAN } else { 0.0 };
                                    let pellets = shape.pellets.max(1);
                                    // A gun of several bullets a shot fans
                                    // them evenly across its spread at the
                                    // aim (a turret still aims true: no
                                    // random scatter, as before it had guns).
                                    let n_shots = gun.shots.max(1);
                                    // Read at no nearer than 4 cells, so a
                                    // fan at slime on the barrel stays a fan
                                    // and does not spray sideways.
                                    let half = (gun.spread * ammo.spread() * sc / d.max(4.0 * sc)).atan();
                                    for s in 0..n_shots {
                                        let fan = if n_shots > 1 { (s as f32 / (n_shots - 1) as f32 * 2.0 - 1.0) * half } else { 0.0 };
                                        for p in 0..pellets {
                                            let a = a0 + side + fan + if pellets > 1 { (p as f32 / (pellets - 1) as f32 * 2.0 - 1.0) * shape.fan } else { 0.0 };
                                            shots.push(ShotIn { from, to: (bd.at.0 + a.cos() * far, bd.at.1 + a.sin() * far), r: hit_r, over });
                                            shooters.push((None, cast, Some(k)));
                                        }
                                    }
                                }
                                let every = self.turret_every(Some(k));
                                self.buildings[k].ready = t + self.dither_ticks(every * self.rules.tps as f32, 0x7000_0000 + k as u64, t);
                                self.buildings[k].working = true;
                                self.pay(Paid::Shots, r.price);
                                self.spent += r.price;
                            }
                        }
                    }
                }
                Kind::Mortar => {
                    // The turrets' deck as a turret fires it: Range cards
                    // stretch its reach, Rate cards its rate, each shell
                    // carries the next cast (multicast and pellets fan
                    // shells round the aim). Its own cards if it has them.
                    let m = self.turret_mods_of(Some(k));
                    let (dr, dt) = self.design_rolls(k);
                    let reach = b.mortar_range * dr * sc * (1.0 + r.range_card * m.reach as f32);
                    // It looks only the frame before it may fire: its sight
                    // reads (reach / BIN)^2 blocks, about 6,000 at reach
                    // 160 fine cells, so the other frames cost nothing.
                    u.sight = if bd.ready <= t + 2 * u64::from(r.frame_ticks) { reach } else { 0.0 };
                    // Lobbed: over walls always (owner, 2026-11-16 19:50Z:
                    // "lobbed fire goes over walls").
                    u.over = true;
                    if bd.ready <= t && self.bank >= r.price && bd.dense >= r.aim_min {
                        if let Some(aim) = bd.aim {
                            let (dx, dy) = (aim.0 - bd.at.0, aim.1 - bd.at.1);
                            let d = dx.hypot(dy).max(0.1);
                            if d >= b.mortar_min * sc && d <= reach + 4.0 && self.lob_line(bd.at, aim) {
                                self.fire_shells(k, &m, aim, b.mortar_blast, b.mortar_flight, b.mortar_speed);
                                let every = b.mortar_every / dt / (1.0 + r.rate_card * m.rate as f32).max(0.01);
                                self.buildings[k].ready = t + self.dither_ticks(every * self.rules.tps as f32, 0x7000_0000 + k as u64, t);
                                self.buildings[k].working = true;
                                self.pay(Paid::Shots, r.price);
                                self.spent += r.price;
                            }
                        }
                    }
                }
                Kind::Sprayer => {
                    // As a mortar sees: the frame before it may fire, the
                    // thickest slime in its reach (Range cards stretch it).
                    let m = self.turret_mods_of(Some(k));
                    let (dr, dt) = self.design_rolls(k);
                    let reach = b.sprayer_range * dr * sc * (1.0 + r.range_card * m.reach as f32);
                    u.sight = if bd.ready <= t + 2 * u64::from(r.frame_ticks) { reach } else { 0.0 };
                    u.over = self.fires_over(k);
                    if bd.ready <= t && self.bank >= r.price && bd.dense >= r.aim_min {
                        if let Some(aim) = bd.aim {
                            let (dx, dy) = (aim.0 - bd.at.0, aim.1 - bd.at.1);
                            let d = dx.hypot(dy).max(0.1);
                            if d <= reach + 4.0 {
                                // The arc at the slime's distance, never
                                // nearer than the blind ring: a strip
                                // across the way it comes.
                                let d = d.max(b.sprayer_min * sc);
                                let n = m.casts;
                                let cast = if n > 0 {
                                    let c = bd.next % n;
                                    self.buildings[k].next = (c + 1) % n;
                                    m.cycle[c as usize]
                                } else {
                                    0
                                };
                                let a0 = dy.atan2(dx);
                                // Its design's spots and arc (a Fan's
                                // wide one, 2026-11-28), else the rules'.
                                let (spots, arc) = self.design_at(k).map_or((b.sprayer_spots, b.sprayer_arc), |d| (d.shots, b.sprayer_arc * d.spread / 60.0));
                                let spots = spots.max(1);
                                let at = |i: u32| {
                                    let f = if spots > 1 { i as f32 / (spots - 1) as f32 - 0.5 } else { 0.0 };
                                    let a = a0 + f * arc;
                                    (bd.at.0 + a.cos() * d, bd.at.1 + a.sin() * d)
                                };
                                self.sprays.push(Spray { from: bd.at, spots: (0..spots).map(at).collect(), fired: t, cast, sprayer: k, laid: false });
                                self.sprays_fired += 1;
                                let every = b.sprayer_every / dt / (1.0 + r.rate_card * m.rate as f32).max(0.01);
                                self.buildings[k].ready = t + self.dither_ticks(every * self.rules.tps as f32, 0x7000_0000 + k as u64, t);
                                self.buildings[k].working = true;
                                self.pay(Paid::Shots, r.price);
                                self.spent += r.price;
                            }
                        }
                    }
                }
                Kind::Hunter => {
                    // It sees as a mortar does, the frame before it may
                    // fire, but picks its own mark (`hunter_mark`): the
                    // thickest slime is its last choice, not its first.
                    let m = self.turret_mods_of(Some(k));
                    let (dr, dt) = self.design_rolls(k);
                    let reach = b.hunter_range * dr * sc * (1.0 + r.range_card * m.reach as f32);
                    u.sight = if bd.ready <= t + 2 * u64::from(r.frame_ticks) { reach } else { 0.0 };
                    u.over = false;
                    if bd.ready <= t && self.bank >= r.price {
                        let aim = bd.aim.filter(|_| bd.dense >= r.aim_min);
                        if let Some((to, what)) = self.hunter_mark(bd.at, reach, b.hunter_min * sc, aim) {
                            self.fire_shells(k, &m, to, b.hunter_blast, b.hunter_flight, b.hunter_speed);
                            self.hunter_marks[what as usize] += 1;
                            let every = b.hunter_every / dt / (1.0 + r.rate_card * m.rate as f32).max(0.01);
                            self.buildings[k].ready = t + self.dither_ticks(every * self.rules.tps as f32, 0x7000_0000 + k as u64, t);
                            self.buildings[k].working = true;
                            self.pay(Paid::Shots, r.price);
                            self.spent += r.price;
                        }
                    }
                }
                Kind::Lure => {
                    if bd.on {
                        u.smell_r = b.lure_r * sc;
                        u.smell = self.world.food_deposit() * r.smell * b.lure_smell * r.frame_ticks as f32;
                        self.buildings[k].working = true;
                    }
                }
                Kind::Pump => {
                    if let Some(c) = bd.crystal {
                        // No take from the dish: a pump never drains its
                        // crystal (owner, 2026-11-15 17:14Z: "Pumped crystals
                        // last forever", the pump's edge over hand draining).
                        // It pays `pump_draw` in `building_out` while the
                        // crystal has charge, so only the mould eating it
                        // ends a pump. Until then (PR #322) it took
                        // `pump_draw` of charge a second through `UnitIn::take`
                        // over the whole crystal and pumped a crystal dry in
                        // 2.5 minutes. Bigger crystals give more (`pump_draw`).
                        // The mould wears it over the crystal it stands on.
                        u.touch = u.touch.max(self.world.crystal_r(c));
                        u.smell_r = b.lure_r * sc;
                        u.smell = self.world.food_deposit() * r.smell * b.pump_smell * r.frame_ticks as f32;
                        crystal = Some(c);
                    }
                }
                Kind::Siren => {
                    // Before the frame starts, so the world is idle: the
                    // call goes through the burst, the alarm's one writer.
                    if bd.on && bd.ready <= t {
                        let burst = Burst { at: (bd.at.0 / sc, bd.at.1 / sc), alarm: b.siren_alarm, alarm_r: b.siren_r, ..Burst::default() };
                        self.world.burst(&burst, &BurstRules { alarm_keep: b.siren_keep, ..BurstRules::default() });
                        self.buildings[k].ready = t + self.secs(b.siren_every);
                        self.buildings[k].working = true;
                        self.sirens += 1;
                    }
                }
                Kind::Outpost => {
                    u.smell_r = 3.0 * sc;
                    u.smell = self.world.food_deposit() * r.hoard * b.outpost_hoard * self.bank.max(0.0) / 10_000.0 * r.frame_ticks as f32;
                }
                // It smells of food to the slime, as a hoard does, so a body
                // near it closes on it (`EndlessRules::beacon_smell`).
                Kind::Beacon => {
                    u.smell_r = 4.0 * sc;
                    u.smell = self.world.food_deposit() * r.endless.beacon_smell * r.frame_ticks as f32;
                }
                Kind::Wall { .. } => unreachable!(),
            }
            units.push(u);
            who.push(Who::Building(k));
            from.push(crystal);
        }
    }

    /// The buildings' turn after the frame: what each read, a pump's take
    /// into the bank, and the mould's wear.
    pub(super) fn building_out(&mut self, k: usize, u: &UnitOut, dt: f32) {
        let r = self.rules;
        let bd = &mut self.buildings[k];
        bd.touching = u.touching;
        bd.aim = u.target;
        bd.dense = u.dense;
        bd.drew = 0.0;
        let (up, kind, crystal) = (bd.up(), bd.kind, bd.crystal);
        if kind == Kind::Pump {
            // Cleared here, not before the frame (`building_units`).
            bd.working = false;
        }
        if up && kind == Kind::Pump {
            if let Some(c) = crystal.filter(|&c| self.pump_flows(c)) {
                let food = self.pump_draw(k) * dt * self.pump_yield(k);
                let bd = &mut self.buildings[k];
                bd.working = true;
                bd.drew = food;
                if let Some(i) = self.leech_on(k) {
                    // A leech mini-boss on the rig (2026-11-16): the pump
                    // still drains the crystal, but its pay goes into the
                    // leech, and back to the bank only if it is broken
                    // (`Game::time_bosses`).
                    self.bosses.live[i].stolen += food;
                    self.bosses.stolen += food;
                } else {
                    self.earn_by(Got::Pump, food, k);
                    self.harvested += food;
                    self.pumped += food;
                }
                // The crystal's working spot still lights under the rig
                // (`Game::last_takes`), with the charge the food stands for.
                self.last_takes.push(super::Take { by: None, crystal: c, at: self.buildings[k].at, took: food * r.charge });
            }
        }
        // By mass, as the larder's steal: the bank's loss follows the body's cover, not its walker count.
        if up && kind == Kind::Outpost && u.touching > 0 {
            let take = (r.steal * r.mass * u.touching as f32 * dt).min(self.bank.max(0.0));
            self.pay(Paid::Eaten, take);
            self.stolen += take;
        }
        // A leech keeps the rig it feeds on standing: it wants the pay,
        // so a pump under one is the player's to win back, not lost.
        let leeched = kind == Kind::Pump && self.leech_on(k).is_some();
        let bd = &mut self.buildings[k];
        if u.touching > 0 && !leeched {
            // By mass (`BuildRules::drain` 1 x mass, #174): a building outlasts a thick body for a while; walls go "slowly" (owner, 11-11 15:24Z).
            bd.hp -= r.build.drain * r.mass * u.touching as f32 * dt;
            // Under attack: no repair for a while (`Game::attacked`).
            let now = self.world.ticks();
            if self.hit_at.len() <= k {
                self.hit_at.resize(k + 1, 0);
            }
            self.hit_at[k] = now.max(1);
            let bd = &mut self.buildings[k];
            if bd.hp <= 0.0 {
                bd.hp = 0.0;
                bd.alive = false;
                bd.working = false;
                self.lost_buildings += 1;
            }
        }
    }

    /// Where carriers can bank: the larder first, then each standing
    /// outpost (for the soldier controls thread's nearest drop-off).
    pub fn drop_offs(&self) -> Vec<(f32, f32)> {
        std::iter::once(self.larder).chain(self.buildings.iter().filter(|b| b.kind == Kind::Outpost && b.up()).map(|b| b.at)).collect()
    }

    /// The turrets' shots of the last frame, for the window's tracers (they
    /// are in `last_shots` with the soldiers'; a shot no soldier fired is a
    /// turret's, which also finds a turret bullet's later legs).
    pub fn turret_shots(&self) -> impl Iterator<Item = &Shot> {
        self.last_shots.iter().filter(|s| s.by.is_none())
    }
}

/// Whether the cell at `p` is a built wall's (`World::wall_cell`): what
/// a turret's bullet flies over (`Bullet::over`).
pub fn wall_at<W: World>(world: &W, p: (f32, f32)) -> bool {
    let (w, h) = world.size();
    p.0 >= 0.0 && p.1 >= 0.0 && (p.0 as usize) < w && (p.1 as usize) < h && world.wall_cell(p.1 as usize * w + p.0 as usize)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    fn small(seed: u64) -> Game<BigDish> {
        // Whole when placed: these tests are of what buildings do; raising
        // them has its own tests (`BuildRules::raise` set in each).
        Game::new(race_world(seed, 1, 1_000), Rules { start_bank: 1e6, build: BuildRules { raise: 0.0, ..BuildRules::default() }, ..Rules::default() }, seed)
    }

    /// A soldier at `at`, so a building there is in reach.
    fn stand(g: &mut Game<BigDish>, at: (f32, f32)) {
        g.soldiers[0].x = at.0;
        g.soldiers[0].y = at.1;
    }

    /// An open cell near `p`.
    fn open_near(g: &Game<BigDish>, p: (f32, f32)) -> (f32, f32) {
        for r in 0..40 {
            for k in 0..16 {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                let q = (p.0 + r as f32 * a.cos(), p.1 + r as f32 * a.sin());
                if g.world.open(q.0, q.1) {
                    return q;
                }
            }
        }
        panic!("no open cell near {p:?}");
    }

    #[test]
    fn building_commands_round_trip_as_lines() {
        for c in [Cmd::Build(Kind::Turret, (10.5, 20.25)), Cmd::Build(Kind::Lure, (1.0, 2.0)), Cmd::Build(Kind::Pump, (3.0, 4.5)), Cmd::Build(Kind::Wall { to: (7.0, 8.5) }, (5.0, 6.0)), Cmd::Toggle(3)] {
            assert_eq!(Cmd::parse(&c.to_line()), Some(c), "{}", c.to_line());
        }
    }

    #[test]
    fn a_building_needs_a_soldier_near_food_and_room() {
        let mut g = small(1);
        let far = open_near(&g, g.core);
        assert_eq!(g.build_blocked(Kind::Turret, far), None, "anywhere: a soldier walks there");
        g.rules.build.anywhere = false;
        assert_eq!(g.build_blocked(Kind::Turret, far), Some("no soldier in range"));
        g.rules.build.anywhere = true;
        let at = open_near(&g, (g.larder.0 + 8.0, g.larder.1));
        let bank = g.bank;
        assert!(g.apply(Cmd::Build(Kind::Turret, at)));
        assert_eq!(bank - g.bank, g.rules.build.turret_cost);
        assert!(g.buildings[0].up(), "whole at once while `raise` is 0");
        assert_eq!(g.build_blocked(Kind::Lure, (at.0 + 1.0, at.1)), Some("too close to another building"));
        // Off every crystal, in reach, away from the turret.
        let off = (0..64)
            .map(|i| {
                let a = i as f32 * 0.7;
                (g.larder.0 + (4.0 + i as f32 * 0.2) * a.cos(), g.larder.1 + (4.0 + i as f32 * 0.2) * a.sin())
            })
            .find(|&p| g.world.open(p.0, p.1) && g.reachable(p) && g.crystal_at(p).is_none() && (p.0 - at.0).hypot(p.1 - at.1) > 3.0)
            .expect("open ground off the crystals");
        assert_eq!(g.build_blocked(Kind::Pump, off), Some("a pump goes on a crystal"));
        g.bank = 10.0;
        assert_eq!(g.build_blocked(Kind::Lure, open_near(&g, (g.larder.0 - 8.0, g.larder.1))), Some("not enough food"));
    }

    /// A site no soldier can walk to is refused (Engine 11-24: the run
    /// bot's pump in a pocket sealed by planet 7's rock, its squad stood
    /// against the rock): a square of wall round open ground away from
    /// the squad closes it, and a site inside is "no way to walk there",
    /// while the same site with one side left open, or the squad itself
    /// inside, is not.
    #[test]
    fn a_site_sealed_off_from_every_soldier_is_refused() {
        let ring = |open_side: bool, squad_inside: bool| {
            let mut g = small(1);
            let s = g.s();
            let c = open_near(&g, (g.larder.0 - 30.0 * s, g.larder.1));
            let h = 6.0 * s;
            let (a, b, cc, d) = ((c.0 - h, c.1 - h), (c.0 + h, c.1 - h), (c.0 + h, c.1 + h), (c.0 - h, c.1 + h));
            g.wall_cells(a, b);
            g.wall_cells(b, cc);
            g.wall_cells(cc, d);
            if !open_side {
                g.wall_cells(d, a);
            }
            if squad_inside {
                g.soldiers[0].x = c.0 + 2.0 * s;
                g.soldiers[0].y = c.1;
            }
            (g.walled_off(Kind::Turret, c), g.build_blocked(Kind::Turret, c))
        };
        assert_eq!(ring(false, false), (true, Some("no way to walk there")), "closed all round");
        assert!(!ring(true, false).0, "one side open");
        assert!(!ring(false, true).0, "a soldier inside walks to it");
    }

    #[test]
    fn a_ghost_acts_only_once_raised() {
        let mut g = small(2);
        g.rules.build.raise = 10.0;
        let at = open_near(&g, (g.larder.0 + 8.0, g.larder.1));
        let to = (at.0, at.1 + 8.0);
        assert!(g.build(Kind::Wall { to }, at));
        assert_eq!(g.walls, 0, "a ghost wall writes no cells");
        assert!(!g.world.wall.iter().any(|&w| w));
        g.raise(0, 0.6);
        assert_eq!(g.walls, 0);
        g.raise(0, 0.6);
        assert_eq!((g.walls, g.buildings[0].built), (1, 1.0));
        assert!(g.world.wall.iter().any(|&w| w), "whole: its cells are in the world");
    }

    #[test]
    fn a_turret_fires_on_mould_in_sight_and_kills() {
        let mut g = small(3);
        let at = open_near(&g, (g.core.0 + 10.0, g.core.1));
        stand(&mut g, at);
        g.soldiers[0].stance = Stance::HoldFire;
        assert!(g.build(Kind::Turret, at));
        for _ in 0..(g.rules.tps * 10) {
            g.step();
        }
        let b = g.buildings[0];
        assert!(g.shots > 5 && g.killed > 0, "a turret by the core: {} shots, {} killed", g.shots, g.killed);
        assert!(b.hp < b.max_hp || !b.alive, "the mould wore it: {} of {}", b.hp, b.max_hp);
        // Shots cost what a soldier's do.
        assert!((g.spent - g.rules.build.turret_cost - g.shots as f32 * g.rules.price).abs() < 1e-2);
    }

    /// **A turret fires its gun** (owner, 2026-11-27: "Turrets should be
    /// more similar to guns that you can buy them"): with no gun, the
    /// rifle at `turret_range` and `turret_every`; a long gun reaches
    /// farther and fires slower, a carbine the other way, and a
    /// scattergun fires its fan of bullets in each shot. A turret on a
    /// loadout of its own fires that loadout's gun, and back on the
    /// default, the default's again.
    #[test]
    fn a_turret_fires_its_gun() {
        use crate::mould::guns::GunKind;
        let run = |gun: Option<GunKind>| {
            let mut g = small(3);
            let at = open_near(&g, (g.core.0 + 10.0, g.core.1));
            stand(&mut g, at);
            g.soldiers[0].stance = Stance::HoldFire;
            assert!(g.apply(Cmd::Arm(TURRET_DECK, gun.map(|k| k.average()))));
            assert!(g.build(Kind::Turret, at));
            let (reach, every) = (g.turret_reach(Some(0)), g.turret_every(Some(0)));
            let (mut fired, mut shots) = (0, 0);
            for _ in 0..(g.rules.tps * 10) {
                let n = g.shots;
                g.step();
                if g.buildings[0].working {
                    fired += 1;
                    shots = shots.max(g.shots - n);
                }
            }
            (reach, every, fired, shots)
        };
        let b = BuildRules::default();
        let rifle = run(None);
        assert_eq!((rifle.0, rifle.1), (b.turret_range, b.turret_every), "no gun: the rifle");
        let long = run(Some(GunKind::Long));
        assert!(long.0 > rifle.0 && long.1 > rifle.1, "{long:?} against {rifle:?}");
        let carbine = run(Some(GunKind::Carbine));
        assert!(carbine.0 < rifle.0 && carbine.1 < rifle.1, "{carbine:?} against {rifle:?}");
        assert!(rifle.2 > 0 && carbine.2 > rifle.2, "the carbine fires more often: {carbine:?} against {rifle:?}");
        let scatter = run(Some(GunKind::Scatter));
        assert!(scatter.2 > 0 && scatter.3 >= GunKind::Scatter.average().shots, "a fan a shot: {scatter:?}");
        // One turret on its own loadout's gun, then back on the default.
        let mut g = small(3);
        let at = open_near(&g, (g.core.0 + 10.0, g.core.1));
        stand(&mut g, at);
        assert!(g.build(Kind::Turret, at));
        assert!(g.apply(Cmd::TurretLoad(0, Some(2), Some(Deck::new(&[])))));
        assert!(g.apply(Cmd::TurretArm(0, Some(GunKind::Long.average()))));
        assert_eq!(g.turret_gun(Some(0)).kind, GunKind::Long);
        assert_eq!(g.turret_gun(None).kind, GunKind::Rifle);
        assert!(g.apply(Cmd::TurretLoad(0, None, None)));
        assert_eq!(g.turret_gun(Some(0)).kind, GunKind::Rifle);
        // A mortar has no gun: the turrets' long gun is not its reach
        // (review, 2026-11-27), and its Render circle stays the rifle's.
        assert!(g.apply(Cmd::Arm(TURRET_DECK, Some(GunKind::Long.average()))));
        assert_eq!(g.turret_gun(Some(0)).kind, GunKind::Long);
        assert_eq!(g.render_reach(0), g.rules.build.turret_range);
        let m = open_near(&g, (g.core.0 - 10.0, g.core.1));
        assert!(g.build(Kind::Mortar, m));
        let mk = g.buildings.len() - 1;
        assert_eq!(g.turret_gun(Some(mk)).kind, GunKind::Rifle);
        // The replay's words read back.
        let c = Cmd::TurretArm(0, Some(GunKind::Scatter.average()));
        assert_eq!(Cmd::parse(&c.to_line()), Some(c));
    }

    /// **A turret fires over its own wall; a rifle does not** (owner,
    /// 2026-11-16 19:50Z: "turrets can fire over walls, lobbed fire goes
    /// over walls, but regular guns shots do not"). A box of wall round a
    /// spot by the core: a turret in it hits slime outside, over the wall;
    /// a soldier in it fires, but never a shot whose hit is past the wall.
    #[test]
    fn a_turret_fires_over_its_own_wall_and_a_rifle_does_not() {
        let run = |turret: bool| {
            let mut g = small(3);
            // Open ground with no mould in the box and the most mould
            // from 8 to 14 cells out, in the turret's range.
            let occ = g.world.occupancy().to_vec();
            let (w, h) = (g.world.w as i32, g.world.h as i32);
            let around = |p: (i32, i32), r0: i32, r1: i32| -> usize {
                (-r1..=r1).flat_map(|dy| (-r1..=r1).map(move |dx| (dx, dy))).filter(|&(dx, dy)| (r0 * r0..=r1 * r1).contains(&(dx * dx + dy * dy))).map(|(dx, dy)| (p.0 + dx, p.1 + dy)).filter(|&(x, y)| x >= 0 && y >= 0 && x < w && y < h).map(|(x, y)| occ[(y * w + x) as usize] as usize).sum()
            };
            let open = |p: (i32, i32)| (-9..=9).all(|dy| (-9..=9).all(|dx| g.world.open((p.0 + dx) as f32 + 0.5, (p.1 + dy) as f32 + 0.5)));
            let p = (10..h - 10).step_by(2).flat_map(|y| (10..w - 10).step_by(2).map(move |x| (x, y))).filter(|&p| around(p, 0, 9) == 0 && open(p)).max_by_key(|&p| around(p, 8, 14)).expect("open ground");
            let at = (p.0 as f32 + 0.5, p.1 as f32 + 0.5);
            stand(&mut g, at);
            for k in 0..g.soldiers.len() {
                g.soldiers[k].stance = if k == 0 && !turret { Stance::Free } else { Stance::HoldFire };
            }
            if turret {
                assert!(g.build(Kind::Turret, at));
            }
            let r = 6.0;
            for (a, b) in [((-r, -r), (r, -r)), ((r, -r), (r, r)), ((r, r), (-r, r)), ((-r, r), (-r, -r))] {
                World::build_wall(&mut g.world, (at.0 + a.0, at.1 + a.1), (at.0 + b.0, at.1 + b.1), 2.0);
            }
            // A hit outside the box went over its wall.
            let past = |p: (f32, f32)| (p.0 - at.0).abs().max((p.1 - at.1).abs()) > r + 1.0;
            let (mut over, mut fired, mut killed) = (0, 0, 0);
            for _ in 0..(g.rules.tps * 10) {
                g.step();
                for s in g.last_shots.iter().filter(|s| s.by == if turret { None } else { Some(0) }) {
                    fired += s.fired as u32;
                    if s.hit.is_some_and(past) {
                        over += 1;
                        killed += s.killed;
                    }
                }
            }
            (fired, over, killed)
        };
        let (fired, over, killed) = run(true);
        eprintln!("the turret: {fired} shots, {over} over the wall, {killed} killed");
        assert!(over > 3 && killed > 0, "the turret: {fired} shots, {over} over the wall, {killed} killed");
        let (fired, over, _) = run(false);
        eprintln!("the soldier: {fired} shots, {over} over the wall");
        assert_eq!(over, 0, "the soldier: {fired} shots, {over} over the wall");
    }

    /// **Turrets fire the turrets' deck** (2026-11-16, the turrets
    /// thread's first step): with `Cmd::Load(TURRET_DECK, ..)` every turret
    /// shot carries the deck's next cast, which goes off where it hits
    /// slime as a soldier's does; with none, plain strikes and no casts.
    /// The squad holds fire, so every shot and cast is the turret's.
    #[test]
    fn turrets_fire_the_turret_deck() {
        use crate::mould::rounds::{parse, Deck};
        let run = |deck: Option<&str>, own: bool| {
            let mut g = small(3);
            let at = open_near(&g, (g.core.0 + 10.0, g.core.1));
            stand(&mut g, at);
            for k in 0..g.soldiers.len() {
                g.soldiers[k].stance = Stance::HoldFire;
            }
            assert!(g.build(Kind::Turret, at));
            // It renders (`render_pay`), so the kill box's pay is read too.
            assert!(g.upgrade(0));
            match deck {
                // A turret's own cards (`Cmd::TurretLoad`, 2026-11-19).
                Some(d) if own => assert!(g.apply(Cmd::TurretLoad(0, Some(2), Some(Deck::new(&parse(d).unwrap()))))),
                Some(d) => assert!(g.apply(Cmd::Load(TURRET_DECK, Some(Deck::new(&parse(d).unwrap()))))),
                None => {}
            }
            // The game casts its turrets' cards itself (`Game::rounds`,
            // 11-20; until then this test ran a `Rounds` of its own).
            let (mut carried, mut soldiers) = (0, 0);
            for _ in 0..(g.rules.tps * 10) {
                g.step();
                carried += g.last_shots.iter().filter(|s| s.by.is_none() && s.fired && s.cast > 0).count();
                soldiers += g.last_shots.iter().filter(|s| s.by.is_some()).count();
            }
            (g.shots, carried, g.rounds.cast.iter().sum::<u32>(), soldiers, g.killed, g.turret_killed, g.rendered)
        };
        let (shots, carried, cast, soldiers, plain, by_turret, plain_paid) = run(None, false);
        assert_eq!(by_turret, plain, "plain: every kill is the turret's");
        assert!(shots > 5 && carried == 0 && cast == 0 && soldiers == 0, "plain: {shots} shots, {carried} carrying, {cast} cast");
        let (shots, carried, cast, soldiers, killed, by_turret, paid) = run(Some("blast"), false);
        eprintln!("blast turret: {shots} shots, {carried} carrying a cast, {cast} cast, killed {killed} against {plain} plain; rendered {paid:.1} against {plain_paid:.1}");
        // Its blasts' kills are the turret's (`Rounds::flush`), and they
        // pay in its render reach, so a blasting kill box pays more than a
        // plain one (the independent review, 2026-11-16).
        assert_eq!(by_turret, killed, "blast: every kill is the turret's, its casts' too");
        assert!(paid > plain_paid, "blast rendered {paid} against {plain_paid}");
        assert!(soldiers == 0 && carried > 5 && cast > 0, "blast: {shots} shots, {carried} carrying, {cast} cast");
        assert!(killed > plain, "a blasting turret kills more: {killed} against {plain}");
        // The command round-trips, so replays keep it.
        let c = Cmd::Load(TURRET_DECK, Some(Deck::new(&parse("blast").unwrap())));
        assert_eq!(Cmd::parse(&c.to_line()), Some(c));
        // One turret with blast cards of its own (a loadout, owner
        // 2026-11-19) and the turrets' deck empty: the same as the deck's.
        let (_, carried, cast, _, own, ..) = run(Some("blast"), true);
        assert!(carried > 5 && cast > 0 && own > plain, "its own blast: {carried} carrying, {cast} cast, killed {own} against {plain} plain");
        for c in [Cmd::TurretLoad(4, Some(2), Some(Deck::new(&parse("blast+wide").unwrap()))), Cmd::TurretLoad(0, None, None)] {
            assert_eq!(Cmd::parse(&c.to_line()), Some(c));
        }
    }

    /// **A mortar lobs shells far, and they strike only where they land**
    /// (the turrets thread, owner 2026-11-17 00:47Z, "Mortar anyway"):
    /// built 30 cells from the core, past a turret's reach, it fires
    /// shells that stay in the air for their flight and come down as
    /// strikes at least `mortar_min` from it; their kills are the
    /// turrets' (`turret_killed`) and counted as its own
    /// (`mortar_killed`). With its blind ring past everything it fires
    /// nothing.
    #[test]
    fn a_mortar_lobs_shells_that_strike_where_they_land() {
        let run = |blind: f32| {
            let mut g = small(3);
            g.rules.build.mortar_min = blind;
            let at = open_near(&g, (g.core.0 + 30.0, g.core.1));
            for k in 0..g.soldiers.len() {
                g.soldiers[k].stance = Stance::HoldFire;
            }
            assert!(g.apply(Cmd::Build(Kind::Mortar, at)));
            let sc = g.s();
            let (mut strikes, mut nearest, mut flight) = (0, f32::INFINITY, u64::MAX);
            for _ in 0..(g.rules.tps * 12) {
                g.step();
                for sh in &g.shells {
                    flight = flight.min(sh.lands - sh.fired);
                }
                for s in g.last_shots.iter().filter(|s| s.turret == Some(0)) {
                    strikes += 1;
                    nearest = nearest.min((s.from.0 - at.0).hypot(s.from.1 - at.1));
                }
            }
            (g.shells_fired, g.shells_landed, strikes, nearest / sc, flight, g.mortar_killed, g.turret_killed, g.killed)
        };
        let (fired, landed, strikes, nearest, flight, by_mortar, by_turrets, killed) = run(BuildRules::default().mortar_min);
        eprintln!("mortar: {fired} shells, {landed} landed, {strikes} strikes, nearest {nearest:.1} cells out, flight {flight} ticks, {by_mortar} killed by them ({by_turrets} by turrets, {killed} in all)");
        assert!(fired >= 2 && landed >= 1 && strikes == landed as usize, "{fired} fired, {landed} landed, {strikes} strikes");
        assert!(nearest >= BuildRules::default().mortar_min - 1.0, "a strike only where a shell lands, {nearest} cells out");
        assert!(flight as f32 >= BuildRules::default().mortar_flight * 15.0, "in the air {flight} ticks");
        assert!(by_mortar > 0 && by_turrets >= by_mortar && killed == by_turrets, "{by_mortar} by its shells, {by_turrets} by turrets, {killed} in all");
        let (fired, ..) = run(1e4);
        assert_eq!(fired, 0, "nothing outside its blind ring, nothing fired");
        let c = Cmd::Build(Kind::Mortar, (10.5, 20.25));
        assert_eq!(Cmd::parse(&c.to_line()), Some(c));
    }

    /// **A family fires its own numbers** (owner, 2026-11-28: turret
    /// families, each rolled as a gun is): a Bombard lobs a cluster of
    /// `shots` shells round its aim, each `blast` times the mortar's
    /// strike; a Fan lays `shots` spots over its own arc; a Flak fires
    /// `shots` bullets a pull.
    #[test]
    fn a_family_fires_its_own_numbers() {
        use crate::mould::turrets::{Family, Turret};
        let run = |d: Turret, out: f32| {
            let mut g = small(3);
            g.rules.start_bank = 1e6;
            g.bank = 1e6;
            let at = open_near(&g, (g.core.0 + out, g.core.1));
            for k in 0..g.soldiers.len() {
                g.soldiers[k].stance = Stance::HoldFire;
            }
            assert!(g.apply(Cmd::Design(0, Some(d))) && g.apply(Cmd::Place(0, at)));
            let k = g.buildings.len() - 1;
            let (mut volleys, mut spots, mut radii, mut pulls) = (Vec::new(), None, Vec::new(), std::collections::BTreeMap::new());
            for _ in 0..(g.rules.tps * 12) {
                let before = g.shells_fired;
                g.step();
                if g.shells_fired > before {
                    volleys.push(g.shells_fired - before);
                    radii.extend(g.shells.iter().map(|sh| sh.r / g.s()));
                }
                if spots.is_none() {
                    spots = g.sprays.first().map(|sp| sp.spots.len());
                }
                for _ in g.last_shots.iter().filter(|s| s.turret == Some(k)) {
                    *pulls.entry(g.world.ticks()).or_insert(0u32) += 1;
                }
            }
            (volleys, spots, radii, pulls.into_values().collect::<Vec<_>>())
        };
        let b = BuildRules::default();
        let bomb = Turret { shots: 4, ..Turret::average(Family::Bombard) };
        let (volleys, ..) = run(bomb, 30.0);
        assert!(!volleys.is_empty() && volleys.iter().all(|&v| v == 4), "{volleys:?}");
        let how = Turret { blast: 1.7, ..Turret::average(Family::Howitzer) };
        let (_, _, radii, _) = run(how, 30.0);
        assert!(!radii.is_empty() && radii.iter().all(|&r| r > b.mortar_blast * 1.3), "a bigger strike than a mortar's: {radii:?}");
        let fan = Turret { shots: 9, ..Turret::average(Family::Fan) };
        let (_, spots, ..) = run(fan, 12.0);
        assert_eq!(spots, Some(9));
        let flak = Turret { shots: 5, ..Turret::average(Family::Flak) };
        let (.., pulls) = run(flak, 8.0);
        assert!(!pulls.is_empty() && pulls.iter().all(|&n| n % 5 == 0), "{pulls:?}");
    }

    /// **A sprayer lays its cast in a strip** (the second turret body,
    /// Direction 11-24 11:42Z): every sweep lays `sprayer_spots` casts on
    /// an arc at the slime's distance, ground or slime, its kills the
    /// turrets'. With Plain it lays only a thin kill, fewer kills than a
    /// plain turret in the same place; with Gas it gasses the slime.
    #[test]
    fn a_sprayer_lays_its_cast_in_a_strip() {
        use crate::mould::rounds::{Card, Deck};
        let run = |kind: Kind, deck: Option<Card>| {
            let mut g = small(3);
            let at = open_near(&g, (g.core.0 + 22.0, g.core.1));
            for k in 0..g.soldiers.len() {
                g.soldiers[k].stance = Stance::HoldFire;
            }
            g.load(TURRET_DECK as usize, deck.map(|c| Deck::new(&[c])));
            assert!(g.apply(Cmd::Build(kind, at)));
            let sc = g.s();
            let mut arcs = Vec::new();
            for _ in 0..(g.rules.tps * 12) {
                g.step();
                if arcs.is_empty() {
                    if let Some(sp) = g.sprays.first() {
                        let d: Vec<f32> = sp.spots.iter().map(|p| (p.0 - sp.from.0).hypot(p.1 - sp.from.1) / sc).collect();
                        arcs.push((sp.spots.len(), d));
                    }
                }
            }
            (g.sprays_fired, g.rounds.sprayed, g.turret_killed, g.rounds.gassed, arcs)
        };
        let (fired, sprayed, plain_kills, _, arcs) = run(Kind::Sprayer, None);
        let b = BuildRules::default();
        eprintln!("sprayer, plain: {fired} sweeps, {sprayed} spots, {plain_kills} killed");
        assert!(fired >= 4, "{fired} sweeps in 12 s");
        assert_eq!(sprayed, fired * b.sprayer_spots, "every spot laid, slime there or not");
        let (n, d) = &arcs[0];
        assert_eq!(*n, b.sprayer_spots as usize);
        assert!(d.iter().all(|&x| (x - d[0]).abs() < 0.01 && x >= b.sprayer_min - 0.01 && x <= b.sprayer_range + 3.0), "one arc at one distance: {d:?}");
        let (.., turret_kills, _, _) = run(Kind::Turret, None);
        eprintln!("turret, plain: {turret_kills} killed");
        assert!(plain_kills < turret_kills, "Plain is a weak buy in a sprayer: {plain_kills} against a turret's {turret_kills}");
        let (gf, _, _, gassed, _) = run(Kind::Sprayer, Some(Card::Gas));
        eprintln!("sprayer, gas: {gf} sweeps, {gassed} gassed");
        assert!(gassed > 0, "a gas strip");
        let c = Cmd::Build(Kind::Sprayer, (10.5, 20.25));
        assert_eq!(Cmd::parse(&c.to_line()), Some(c));
    }

    /// **A hunter picks its mark** (the third turret body, Direction 11-24
    /// 12:33Z): the slime on a crystal before the thickest slime it sees,
    /// on a flat line, its fast shells striking there and killing as a
    /// mortar's do.
    #[test]
    fn a_hunter_shoots_the_slime_on_a_crystal_first() {
        let mut g = small(3);
        for k in 0..g.soldiers.len() {
            g.soldiers[k].stance = Stance::HoldFire;
        }
        // Let the slime reach its crystals first.
        for _ in 0..(g.rules.tps * 6) {
            g.step();
        }
        let sc = g.s();
        let cs = g.world.crystals();
        let hold = BuildRules::default().hunter_hold as u32;
        let held: Vec<(usize, u32)> = (0..cs.len()).map(|c| (c, g.world.walkers_in(cs[c].0, g.world.crystal_r(c)))).filter(|&(_, n)| n >= hold).collect();
        eprintln!("crystals held: {held:?} of {}", cs.len());
        let &(c, _) = held.first().expect("the slime on a crystal by 6 s");
        let at = open_near(&g, (cs[c].0 .0 + 20.0 * sc, cs[c].0 .1));
        let reach = BuildRules::default().hunter_range * sc;
        let thick = (at.0 - 8.0 * sc, at.1);
        let mark = g.hunter_mark(at, reach, 0.0, Some(thick));
        eprintln!("from {at:?}: {mark:?}");
        assert_eq!(mark.map(|m| m.1), Some(HunterMark::Crystal), "a held crystal in reach comes first");
        // With every crystal out of reach it takes the thickest slime.
        let near = g.hunter_mark(at, 9.0 * sc, 0.0, Some(thick));
        assert!(near.is_none() || near.map(|m| m.1) == Some(HunterMark::Slime) || held.iter().any(|&(c, _)| (cs[c].0 .0 - at.0).hypot(cs[c].0 .1 - at.1) <= 9.0 * sc), "{near:?}");
        assert!(g.apply(Cmd::Build(Kind::Hunter, at)));
        let mut flight = u64::MAX;
        for _ in 0..(g.rules.tps * 16) {
            g.step();
            for sh in &g.shells {
                flight = flight.min(sh.lands - sh.fired);
            }
        }
        let fired: u32 = g.hunter_marks.iter().sum();
        eprintln!("hunter: marks {:?} (crystal, fruit, boss, raid, origin, slime), {} shells, flight {flight} ticks, {} killed by them", g.hunter_marks, g.shells_fired, g.hunter_killed);
        assert!(fired >= 2, "{fired} shots in 16 s");
        assert!(g.hunter_marks[HunterMark::Crystal as usize] > 0, "it shot the slime on a crystal");
        assert!(flight <= g.secs(1.0), "a flat fast shell: {flight} ticks");
        assert!(g.hunter_killed > 0, "its strikes kill");
        let c = Cmd::Build(Kind::Hunter, (10.5, 20.25));
        assert_eq!(Cmd::parse(&c.to_line()), Some(c));
    }

    #[test]
    fn a_turret_shot_leaves_from_its_barrel_tip() {
        // The window draws the barrels to `TURRET_MUZZLE` touch radii; the
        // shot starts there (art director, 11-14), on the line to its aim,
        // and never past half the way, so mould at its foot is still hit.
        let mut g = small(1);
        let at = open_near(&g, (g.core.0 + 10.0, g.core.1));
        stand(&mut g, at);
        g.soldiers[0].stance = Stance::HoldFire;
        assert!(g.build(Kind::Turret, at));
        let tip = TURRET_MUZZLE * g.rules.build.touch * g.s();
        let mut seen = 0;
        for _ in 0..(g.rules.tps * 10) {
            g.step();
            for s in g.turret_shots().filter(|s| s.fired) {
                let out = (s.from.0 - at.0).hypot(s.from.1 - at.1);
                let along = ((s.from.0 - at.0) * (s.to.0 - at.0) + (s.from.1 - at.1) * (s.to.1 - at.1)) / ((s.to.0 - at.0).hypot(s.to.1 - at.1) * out.max(1e-6));
                assert!(out <= tip + 1e-3 && out > 0.0 && along > 0.999, "from {out} out (tip {tip}), along {along}");
                seen += 1;
            }
        }
        assert!(seen > 3, "{seen} turret shots");
    }

    #[test]
    fn a_siren_calls_with_the_alarm_every_few_seconds_while_on() {
        let run = |on: bool| {
            let mut g = small(4);
            let at = open_near(&g, (0.6 * g.larder.0 + 0.4 * g.core.0, 0.6 * g.larder.1 + 0.4 * g.core.1));
            stand(&mut g, at);
            assert!(g.apply(Cmd::Build(Kind::Siren, at)));
            if !on {
                assert!(g.apply(Cmd::Toggle(0)));
            }
            let mould = g.world.living();
            for _ in 0..(g.rules.tps * 9) {
                g.step();
            }
            let i = at.1 as usize * g.world.w + at.0 as usize;
            (g.sirens, g.world.alarm.get(i).copied().unwrap_or(0.0), g.world.alarm.len(), mould)
        };
        // Calls at 0, 4 and 8 s; the plain mould has no alarm until then.
        let (calls, alarm, len, _) = run(true);
        assert_eq!(calls, 3);
        assert!(len > 0 && alarm > 0.0, "the siren's alarm on its cell: {alarm}");
        let (calls, _, len, _) = run(false);
        assert_eq!((calls, len), (0, 0), "a siren switched off calls nothing and turns no alarm on");
        // It kills nothing: the call is a burst with no kill.
        let mut g = small(4);
        let at = open_near(&g, g.core);
        stand(&mut g, at);
        let before = g.world.living();
        assert!(g.build(Kind::Siren, at));
        g.begin_step();
        assert_eq!(g.world.living(), before, "the call killed walkers");
        assert!(Cmd::parse(&Cmd::Build(Kind::Siren, at).to_line()) == Some(Cmd::Build(Kind::Siren, at)));
    }

    #[test]
    fn a_lure_lays_scent_while_on() {
        let run = |on: bool| {
            let mut g = small(4);
            // Open ground between the bases, away from the crystals' scent.
            let at = open_near(&g, (0.6 * g.larder.0 + 0.4 * g.core.0, 0.6 * g.larder.1 + 0.4 * g.core.1));
            stand(&mut g, at);
            assert!(g.build(Kind::Lure, at));
            if !on {
                assert!(g.apply(Cmd::Toggle(0)));
            }
            for _ in 0..(g.rules.tps * 4) {
                g.step();
            }
            let i = at.1 as usize * g.world.w + at.0 as usize;
            g.world.scent[i]
        };
        let (scent_on, scent_off) = (run(true), run(false));
        assert!(scent_on > 2.0 * scent_off.max(1e-6), "scent at the lure {scent_on}, off {scent_off}");
    }

    /// No upkeep (owner, 2026-11-14 04:53Z: "There should be no
    /// maintenance costs in this game"): a lure left on costs nothing once
    /// it is paid for, and nothing else standing drains the bank.
    #[test]
    fn standing_buildings_cost_nothing_to_keep() {
        let mut g = small(4);
        let at = open_near(&g, (0.6 * g.larder.0 + 0.4 * g.core.0, 0.6 * g.larder.1 + 0.4 * g.core.1));
        stand(&mut g, at);
        assert!(g.build(Kind::Lure, at));
        let siren = open_near(&g, (at.0 + 8.0, at.1));
        stand(&mut g, siren);
        assert!(g.build(Kind::Siren, siren));
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Stance(k, Stance::HoldFire));
        }
        let spent = g.spent;
        let mut working = false;
        for _ in 0..(g.rules.tps * 6) {
            g.step();
            working |= g.buildings[0].working;
        }
        assert!(working, "the lure gave off scent");
        assert_eq!(g.spent - spent, 0.0, "upkeep paid");
    }

    #[test]
    fn a_pump_draws_its_crystal_into_the_bank() {
        let mut g = small(5);
        let (c, centre) = g.crystal_at(g.larder).expect("the larder stands on a crystal");
        let charge = g.world.crystals()[c].1;
        assert!(g.build(Kind::Pump, centre) || g.build(Kind::Pump, open_near(&g, centre)));
        let bank = g.bank;
        let mut drew = 0.0;
        for _ in 0..(g.rules.tps * 10) {
            g.step();
            drew += g.buildings[0].drew;
        }
        let want = 10.0 * g.pump_draw(0);
        // `Building::drew`, the window's draw line, is the pump's take.
        assert!((drew - g.pumped).abs() < 1e-3 * want, "drew {drew}, pumped {}", g.pumped);
        assert!((g.pumped - want).abs() < 0.05 * want, "pumped {} in 10 s", g.pumped);
        assert!(g.bank > bank);
        // A pump never drains its crystal (owner, 2026-11-15: "Pumped
        // crystals last forever"); only the mould eats it.
        assert!(g.world.crystals()[c].1 >= charge - 1e-3 * charge, "{} of {charge} left", g.world.crystals()[c].1);
        assert_eq!(g.taken[c], 0.0, "the pump took no charge");
        assert!(g.last_takes.iter().any(|t| t.by.is_none() && t.crystal == c), "the crystal's working spot lights");
        // The window draws between `begin_step` and `finish_step`: a pump
        // that is working stays lit there too, or it blinks (2026-11-20).
        assert!(g.buildings[0].working, "the pump works");
        g.begin_step();
        assert!(g.buildings[0].working, "a pump stays lit while the frame runs");
        g.finish_step();
        assert!(g.buildings[0].working, "and after it");
    }

    #[test]
    fn a_pumped_crystal_lasts_until_the_mould_eats_it() {
        let mut g = small(5);
        let (c, centre) = g.crystal_at(g.larder).unwrap();
        assert!(g.build(Kind::Pump, centre));
        assert!(g.pump_flows(c));
        // The mould eating it down to crumbs (here by hand) stops the pump.
        let d = &mut g.world;
        for i in 0..d.charge.len() {
            if usize::from(d.pile_of[i]) == c + 1 {
                d.charge[i] = 0.0;
            }
        }
        d.pile_charge[c] = 0.0;
        assert!(!g.pump_flows(c), "an eaten crystal pays nothing");
        let pumped = g.pumped;
        for _ in 0..g.rules.tps {
            g.step();
        }
        assert_eq!(g.pumped, pumped, "no pay from an eaten crystal");
    }

    #[test]
    fn a_pump_snaps_to_its_crystals_middle_one_a_crystal() {
        let mut g = small(5);
        let (c, centre) = g.crystal_at(g.larder).expect("the larder stands on a crystal");
        let r = g.world.crystal_r(c);
        // A click on the rim (owner, 2026-11-15: "it should automatically
        // center itself on the crystal").
        let rim = (centre.0 + 0.9 * r, centre.1);
        assert_eq!(g.build_blocked(Kind::Pump, rim), None);
        assert!(g.build(Kind::Pump, rim));
        assert_eq!((g.buildings[0].at, g.buildings[0].crystal), (centre, Some(c)));
        assert_eq!(g.pump_on(c), Some(0));
        assert!(g.build_blocked(Kind::Pump, centre).is_some_and(|w| w.contains("upgrade")), "one pump a crystal");
    }

    #[test]
    fn a_bigger_crystal_pumps_more() {
        let mut g = small(5);
        let (c, centre) = g.crystal_at(g.larder).unwrap();
        assert!(g.build(Kind::Pump, centre));
        let b = g.rules.build;
        let full = g.start_charge[c] / g.rules.charge;
        let at = |f: f32| b.pump_rate + b.pump_root * f.sqrt() + b.pump_share * f;
        assert!((g.pump_draw(0) - at(full)).abs() < 1e-3);
        g.start_charge[c] *= 4.0;
        let more = g.pump_draw(0);
        g.start_charge[c] /= 16.0;
        let less = g.pump_draw(0);
        assert!(more > less && (more - at(4.0 * full)).abs() < 1e-3, "{more} against {less}");
        assert!((less - at(full / 4.0)).abs() < 1e-3 && less > b.pump_rate, "a small crystal pays more than the base");
    }

    /// The owner, 2026-11-29 06:41Z: the biggest crystals worth less, the
    /// smallest more. A crystal 64 times the size pumps under 4 times as much.
    #[test]
    fn pump_income_spreads_little_with_crystal_size() {
        let b = BuildRules::default();
        let at = |f: f32| b.pump_rate + b.pump_root * f.sqrt() + b.pump_share * f;
        assert!(at(160.0) > 7.0 && at(160.0) < 9.0, "{}", at(160.0));
        assert!(at(10_240.0) < 30.0 && at(10_240.0) / at(160.0) < 4.0, "{}", at(10_240.0));
    }

    /// 2026-11-28 22:10Z ("pump upgrading is way too good"): an upgrade
    /// costs about `pump_up_payback` seconds of what it adds, so a pump on
    /// a crystal drawing 30 a second pays 2,362 for level 2, not 400.
    #[test]
    fn a_pump_upgrade_on_a_rich_crystal_costs_what_it_adds() {
        let mut g = small(5);
        g.rules.build.pump_rate = 30.0;
        g.bank = 1e6;
        let (_, centre) = g.crystal_at(g.larder).unwrap();
        assert!(g.build(Kind::Pump, centre));
        let d = g.pump_draw(0);
        assert!(d >= 30.0);
        let price = g.upgrade_price(0).unwrap();
        assert!((price - 90.0 * 0.875 * d).abs() < 1e-2 * price, "{price} for {d} a second");
        assert!(g.apply(Cmd::Upgrade(0)));
        let next = g.upgrade_price(0).unwrap();
        let adds = g.pump_draw(0) * g.pump_yield(0) * (1.5 * 1.25 - 1.0);
        assert!((next - 90.0 * adds).abs() < 1e-2 * next, "{next}: 90 s of {adds}");
    }

    #[test]
    fn an_upgraded_pump_draws_more_and_costs_from_the_bank() {
        let pumped = |level: u8| {
            let mut g = small(5);
            let (_, centre) = g.crystal_at(g.larder).unwrap();
            assert!(g.build(Kind::Pump, centre));
            for l in 1..level {
                let (bank, price) = (g.bank, g.upgrade_price(0).expect("a standing pump below the top"));
                let r = g.rules.build;
                let adds = g.pump_draw(0) * g.pump_yield(0) * (r.pump_up_rate * r.pump_up_yield - 1.0);
                assert_eq!(price, (r.pump_up_cost * f32::from(l)).max(r.pump_up_payback * adds));
                assert!(g.apply(Cmd::Upgrade(0)));
                assert_eq!(g.bank, bank - price);
            }
            assert_eq!(g.buildings[0].level, level);
            let income = g.income();
            for _ in 0..(g.rules.tps * 5) {
                g.step();
            }
            (g.pumped, g.income() - income, g.pump_draw(0) * g.pump_yield(0))
        };
        let (one, three) = (pumped(1), pumped(PUMP_LEVELS));
        assert!(three.0 > 2.0 * one.0, "level 3 {} against level 1 {} in 5 s", three.0, one.0);
        assert!((three.1 - three.0).abs() < 1e-3 * three.0, "the income is the pumping");
        assert!((three.0 - 5.0 * three.2).abs() < 0.05 * three.0, "{} pumped for {} a second", three.0, three.2);
        let mut g = small(5);
        let (_, centre) = g.crystal_at(g.larder).unwrap();
        assert!(g.build(Kind::Pump, centre));
        g.buildings[0].level = PUMP_LEVELS;
        assert_eq!(g.upgrade_price(0), None, "the top level");
        assert!(!g.apply(Cmd::Upgrade(0)));
        assert_eq!(Cmd::parse(&Cmd::Upgrade(4).to_line()), Some(Cmd::Upgrade(4)));
    }

    #[test]
    fn building_comes_out_of_the_bank_not_the_income() {
        // Owner, 2026-11-15: the flow "should always be positive. When you
        // build something, it should just automatically subtract".
        let mut g = small(3);
        g.rules.build.raise = 8.0;
        let at = open_near(&g, (g.larder.0 + 8.0, g.larder.1));
        let (bank, income) = (g.bank, g.income());
        assert!(g.apply(Cmd::Build(Kind::Turret, at)));
        assert_eq!((g.bank, g.income()), (bank - g.rules.build.turret_cost, income));
        let mut last = g.income();
        for _ in 0..(g.rules.tps * 10) {
            g.step();
            assert!(g.income() >= last, "income never falls");
            last = g.income();
        }
    }

    #[test]
    fn a_ghost_gains_health_as_it_rises() {
        let mut g = small(7);
        g.rules.build.raise = 10.0;
        let at = open_near(&g, (g.larder.0 + 8.0, g.larder.1));
        assert!(g.build(Kind::Turret, at));
        let max = g.buildings[0].max_hp;
        assert_eq!(g.buildings[0].hp, 0.1 * max);
        g.raise(0, 0.5);
        assert!((g.buildings[0].hp - 0.55 * max).abs() < 1e-3);
        g.raise(0, 0.5);
        assert!((g.buildings[0].hp - max).abs() < 1e-3 && g.buildings[0].up());
    }

    #[test]
    fn an_outpost_is_a_drop_off() {
        let mut g = small(8);
        let at = open_near(&g, (g.larder.0 + 8.0, g.larder.1 + 4.0));
        assert_eq!(g.drop_offs(), vec![g.larder]);
        assert!(g.build(Kind::Outpost, at));
        assert_eq!(g.drop_offs(), vec![g.larder, at]);
        assert!(Cmd::parse(&Cmd::Build(Kind::Outpost, at).to_line()) == Some(Cmd::Build(Kind::Outpost, at)));
    }

    /// A full squad, the larder and `BuildRules::max` buildings fit the squad
    /// frame (`squad::UNITS_MAX`), which drops units past it silently.
    #[test]
    fn a_full_squad_and_every_building_fit_the_frame() {
        let r = Rules::default();
        assert!(r.max_squad + 1 + r.build.max <= crate::mould::squad::UNITS_MAX);
        let mut g = small(9);
        g.rules.build.gap = 0.0;
        while g.buy() {}
        assert_eq!(g.alive(), r.max_squad);
        let mut placed = 0;
        for i in 0..400 {
            let a = i as f32 * 2.4;
            let at = (g.larder.0 + (2.0 + 0.05 * i as f32) * a.cos(), g.larder.1 + (2.0 + 0.05 * i as f32) * a.sin());
            if g.build(Kind::Lure, at) {
                placed += 1;
            }
        }
        assert_eq!(placed, r.build.max, "the cap stops the next one");
    }

    #[test]
    fn same_buildings_same_hash() {
        let plan = |g: &mut Game<BigDish>| {
            if g.time() as u32 == 1 {
                let at = open_near(g, (g.larder.0 + 8.0, g.larder.1));
                g.apply(Cmd::Build(Kind::Turret, at));
                let at = open_near(g, (g.larder.0 - 8.0, g.larder.1));
                g.apply(Cmd::Build(Kind::Lure, at));
            }
            if g.time() as u32 == 3 {
                g.apply(Cmd::Toggle(1));
            }
        };
        let mut a = small(6);
        for _ in 0..(a.rules.tps * 6) {
            if a.world.ticks().is_multiple_of(a.rules.tps as u64) {
                plan(&mut a);
            }
            a.step();
        }
        let text = a.replay_text(6);
        let mut b = small(6);
        assert!(Game::replay(&mut b, &text));
        assert_eq!(a.world.hash(), b.world.hash());
        assert_eq!(a.buildings, b.buildings);
    }

    /// **A hurt building told to repair mends itself, paying as it goes**
    /// (repair, owner's card 2026-11-28 16:13Z; no soldier since 22:10Z):
    /// back to whole in its lost share of `REPAIR_SECS` however many
    /// soldiers stand by, for about the share of its price it had lost,
    /// and then it stops. Soldiers beside it, idle or sent to it, do not
    /// mend it, and Refit takes only a design of its body.
    #[test]
    fn a_hurt_building_repairs_itself_for_its_lost_share() {
        let mut g = small(12);
        g.rules.build.raise = 4.0;
        g.bank = 5000.0;
        let at = open_near(&g, (g.larder.0 + 6.0, g.larder.1));
        assert!(g.build(Kind::Turret, at));
        g.raise(0, 1.0);
        assert!(g.buildings[0].up() && !g.hurt(0));
        let max = g.buildings[0].max_hp;
        g.buildings[0].hp = 0.5 * max;
        assert!(g.hurt(0) && g.hurt_at(at) == Some(0));
        let owed = g.repair_price(0);
        assert!((owed - 0.5 * g.build_price(Kind::Turret, at)).abs() < 1e-2, "half its price: {owed}");
        // Idle soldiers next to it leave it alone.
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Hold));
        }
        for _ in 0..g.rules.tps {
            g.step();
        }
        assert!(g.soldiers.iter().all(|s| s.order != Order::Build(0)), "no repair without an order");
        // Every soldier sent to it: they don't mend it (a squad no longer
        // repairs, 22:10Z).
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Build(0)));
        }
        for _ in 0..g.rules.tps {
            g.step();
        }
        assert_eq!(g.buildings[0].hp, 0.5 * max, "soldiers don't repair");
        // Just bitten: no mending for `REPAIR_CALM` s (owner 17:35Z).
        g.hit_at = vec![g.world.ticks().max(1)];
        assert!(g.attacked(0));
        assert!(g.apply(Cmd::Repair(0, true)) && g.repairing(0));
        for _ in 0..(g.rules.tps * 2) {
            g.step();
        }
        assert_eq!(g.buildings[0].hp, 0.5 * max, "not mended while under attack");
        let t0 = g.time();
        let mut took = None;
        for _ in 0..(g.rules.tps * 30) {
            g.step();
            if !g.hurt(0) {
                took = Some(g.time() - t0);
                break;
            }
        }
        assert_eq!(g.buildings[0].hp, max, "mended whole");
        // Half its health at `REPAIR_SECS` for all of it, after the calm.
        let half = 0.5 * g.repair_secs(0);
        assert!((g.repair_secs(0) - REPAIR_SECS).abs() < 1e-3);
        let took = took.unwrap();
        assert!(took >= half - 0.2 && took <= half + REPAIR_CALM + 0.5, "half of {REPAIR_SECS} s, crowd or none: {took} s");
        assert!((g.repaired - owed).abs() < 0.05 * owed, "paid about its lost share: {} of {owed}", g.repaired);
        g.step();
        assert!(!g.repairing(0), "then it stops");
        assert!(!g.apply(Cmd::Repair(0, true)), "a whole one has nothing to repair");
        // The Experiments row `repair_near` (2026-12-04): it mends with the
        // slime still biting it.
        g.buildings[0].hp = 0.5 * max;
        g.hit_at = vec![g.world.ticks().max(1)];
        g.rules.build.repair_near = true;
        assert!(g.attacked(0) && !g.repair_held(0));
        assert!(g.apply(Cmd::Repair(0, true)));
        g.step();
        assert!(g.buildings[0].hp > 0.5 * max, "mends under attack with the row on");
        assert_eq!(Cmd::parse(&Cmd::Repair(3, true).to_line()), Some(Cmd::Repair(3, true)));
        assert_eq!(Cmd::parse(&Cmd::Repair(3, false).to_line()), Some(Cmd::Repair(3, false)));
        // Refit: no design, nothing to take.
        assert!(g.refits(0).is_empty() && !g.apply(Cmd::Refit(0, 0)));
        assert_eq!(Cmd::parse(&Cmd::Refit(3, 1).to_line()), Some(Cmd::Refit(3, 1)));
    }

    #[test]
    fn soldiers_raise_a_ghost_over_time_and_builders_add_up() {
        let mut g = small(11);
        g.rules.build.raise = 4.0;
        let at = open_near(&g, (g.larder.0 + 6.0, g.larder.1));
        assert!(g.apply(Cmd::Build(Kind::Turret, at)));
        assert!(!g.buildings[0].up(), "a ghost while it is raised");
        let ghost = g.buildings[0].hp;
        // One soldier sent: it walks there and raises it.
        g.apply(Cmd::Order(0, Order::Build(0)));
        for k in 1..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Move(g.larder.0 - 20.0, g.larder.1)));
        }
        let mut half = None;
        for n in 0..(g.rules.tps * 30) {
            g.step();
            if half.is_none() && g.buildings[0].built >= 0.5 {
                half = Some((n, g.buildings[0].hp));
            }
            if g.buildings[0].up() {
                break;
            }
        }
        let (_, hp_half) = half.expect("it rose past half");
        assert!(hp_half > ghost && hp_half < g.buildings[0].max_hp, "half-built is weaker: {hp_half}");
        assert!(g.buildings[0].up(), "a lone builder raises it in its time");
        g.step();
        assert_eq!(g.soldiers[0].order, Order::Hold, "then it holds");
        // Two builders on the next: about twice as fast.
        let time = |g: &mut Game<BigDish>, n: usize| {
            let at2 = open_near(g, (g.larder.0, g.larder.1 + 8.0));
            assert!(g.apply(Cmd::Build(Kind::Turret, at2)));
            let b = g.buildings.len() - 1;
            for k in 0..n {
                g.soldiers[k].x = at2.0;
                g.soldiers[k].y = at2.1;
                g.apply(Cmd::Order(k, Order::Build(b)));
            }
            for k in n..g.soldiers.len() {
                g.apply(Cmd::Order(k, Order::Move(g.larder.0 - 20.0, g.larder.1)));
            }
            let mut t = 0;
            while !g.buildings[b].up() && t < 1000 {
                g.step();
                t += 1;
            }
            t
        };
        let mut a = small(12);
        a.rules.build.raise = 4.0;
        let mut b = small(12);
        b.rules.build.raise = 4.0;
        for g in [&mut a, &mut b] {
            g.rules.build.gap = 0.0;
        }
        let (one, two) = (time(&mut a, 1), time(&mut b, 2));
        assert!(two * 3 < one * 2, "two builders {two} ticks, one {one}");
        let _ = g;
    }

    /// **A worn wall repairs itself** (the owner, 2026-11-28 17:07Z: walls
    /// and doors repairable too): its cells' lost health read
    /// (`wall_check`), told to repair (no soldier since 22:10Z), every cell back to full and the
    /// lost share of its price paid. On the CPU world; its rubble path
    /// (`wall_bands`) runs on the GPU's mirror.
    #[test]
    fn a_worn_wall_repairs_itself() {
        let mut g = small(15);
        g.rules.build.raise = 2.0;
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        assert!(g.buildings[w].up());
        g.wall_check(w);
        assert!(!g.hurt(w), "whole as built: {:?}", g.worn.get(w));
        let full = g.buildings[w].max_hp;
        let s = g.s();
        let (a, z) = g.wall_band(w);
        let cells = wall_footprint(g.world.p.scale as f32, (g.world.w, g.world.h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), g.rules.wall_width);
        let walls: Vec<usize> = cells.into_iter().filter(|&i| g.world.wall[i]).collect();
        assert!(!walls.is_empty());
        for &i in &walls {
            g.world.wall_health[i] = 0.5 * full;
        }
        g.wall_check(w);
        assert!(g.hurt(w), "worn once read");
        assert!(g.attacked(w), "worn since a read a moment ago: under attack");
        let owed = g.repair_price(w);
        assert!((owed - 0.5 * g.build_price(g.buildings[w].kind, a)).abs() < 0.01 * owed, "half its price: {owed}");
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Hold));
        }
        assert!(g.apply(Cmd::Repair(w as u32, true)));
        for _ in 0..(g.rules.tps * 30) {
            g.step();
            if !g.hurt(w) {
                break;
            }
        }
        assert!(!g.hurt(w), "mended");
        assert!(walls.iter().all(|&i| g.world.wall_health[i] >= full - 1e-3), "every cell full");
        assert!((g.repaired - owed).abs() < 0.05 * owed, "paid about its lost share: {} of {owed}", g.repaired);
    }

    /// **A broken wall starts repairing with part of its price in the
    /// bank** (owner 2026-11-29 05:58Z: "I should be able to start
    /// repairing until i run out of food"): its rubble is built again at
    /// the health the bank pays for, and the bank runs down to about none.
    /// Before, the rubble waited for its whole price.
    #[test]
    fn a_broken_wall_repairs_with_what_the_bank_holds() {
        let mut g = small(15);
        g.rules.build.raise = 2.0;
        g.rules.build.repair = 2.0;
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        let full = g.buildings[w].max_hp;
        let s = g.s();
        let (a, z) = g.wall_band(w);
        let cells = wall_footprint(g.world.p.scale as f32, (g.world.w, g.world.h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), g.rules.wall_width);
        let walls: Vec<usize> = cells.into_iter().filter(|&i| g.world.wall[i]).collect();
        // Every cell broken to rubble.
        for &i in &walls {
            g.world.agar[i] = true;
            g.world.wall_health[i] = 0.0;
        }
        g.wall_check(w);
        assert_eq!(g.worn[w].1 as usize, walls.len(), "all rubble");
        let owed = g.repair_price(w);
        g.bank = 0.3 * owed;
        assert!(g.apply(Cmd::Repair(w as u32, true)));
        for _ in 0..(g.rules.tps * 10) {
            g.step();
        }
        g.wall_check(w);
        assert_eq!(g.worn[w].1, 0, "the rubble stands again: {:?}", g.worn[w]);
        let hp: f32 = walls.iter().map(|&i| g.world.wall_health[i]).sum::<f32>() / walls.len() as f32;
        assert!(hp > 0.2 * full && hp < 0.5 * full, "at what the bank paid: {hp} of {full}");
        assert!(g.bank < 0.05 * owed + 2.0 * g.rules.tps as f32, "the bank spent: {} of {}", g.bank, 0.3 * owed);
        assert!(g.repairing(w), "still repairing, waiting for food");
    }

    /// The owner's card, 2026-11-28 17:56Z ("Fix repair, leave wall
    /// health"): a hardened wall's health costs as much to mend as it did
    /// to build, and it mends at the placed wall's pace, so a level-4 wall
    /// half worn owes twice its first price and takes twice its
    /// `repair_secs` (no soldier since 22:10Z).
    #[test]
    fn a_hardened_wall_mends_at_its_build_price_and_the_placed_pace() {
        let mut g = small(15);
        g.rules.build.raise = 2.0;
        g.bank = 1e6;
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        for _ in 0..3 {
            assert!(g.apply(Cmd::Upgrade(w)));
            // Hardening takes the wall's raise time (owner 2026-11-30).
            for _ in 0..(g.rules.tps * 30) {
                if !g.hardening_now(w) {
                    break;
                }
                g.step();
            }
            assert!(!g.hardening_now(w), "hardened");
        }
        assert_eq!(g.buildings[w].level, 4);
        let full = g.buildings[w].max_hp;
        assert!((full - 4.0 * g.wall_full(1)).abs() < 1e-3);
        let s = g.s();
        let (a, z) = g.wall_band(w);
        let cells = wall_footprint(g.world.p.scale as f32, (g.world.w, g.world.h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), g.rules.wall_width);
        let walls: Vec<usize> = cells.into_iter().filter(|&i| g.world.wall[i]).collect();
        for &i in &walls {
            g.world.wall_health[i] = 0.5 * full;
        }
        g.wall_check(w);
        let price = g.build_price(g.buildings[w].kind, a);
        let owed = g.repair_price(w);
        assert!((owed - 2.0 * price).abs() < 0.01 * owed, "half of four levels: twice the first price, {owed} of {price}");
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Hold));
        }
        // A quick pace, so it is whole before the dish's slime reaches it
        // (at 20 s it was bitten 13 s in, and waited, before it was done).
        g.rules.build.repair = 2.0;
        assert!(g.apply(Cmd::Repair(w as u32, true)));
        let t0 = g.time();
        let mut mended_at = None;
        let limit = (2.0 * g.repair_secs(w) + 10.0) as u64;
        for _ in 0..(g.rules.tps as u64 * limit) {
            g.step();
            if !g.hurt(w) {
                mended_at = Some(g.time());
                break;
            }
        }
        let took = mended_at.expect("mended") - t0;
        let secs = g.repair_secs(w);
        // Twice the repair time of work, after the calm the wear asks for.
        assert!(took >= 2.0 * secs - 0.5, "the placed wall's pace: {took} s for 2 x {secs} s");
        assert!((g.repaired - owed).abs() < 0.05 * owed, "paid what building it cost: {} of {owed}", g.repaired);
    }

    /// The dish cell (fine cells, its middle) with the most walkers.
    fn thickest(g: &Game<BigDish>) -> (f32, f32) {
        let bin = (g.s() as usize).max(1);
        let grid = g.world.mould_grid(bin).unwrap();
        let gw = g.world.w.div_ceil(bin);
        let i = (0..grid.len()).max_by_key(|&i| grid[i]).unwrap();
        assert!(grid[i] > 0, "slime in the dish");
        (((i % gw) as f32 + 0.5) * bin as f32, ((i / gw) as f32 + 0.5) * bin as f32)
    }

    /// **Slime on or by a wall stops its repair** (owner 2026-11-30
    /// 17:24Z): a wall worn right through to rubble with the slime on it
    /// was no longer "attacked" (its wear can't rise), so it mended and
    /// its rebuilt rubble pushed the slime out. Now `slime_near` holds it,
    /// with no fresh bite needed, and a wall away from the slime mends.
    #[test]
    fn a_broken_wall_with_slime_on_it_does_not_repair() {
        let mut g = small(15);
        g.rules.build.anywhere = true;
        g.rules.build.raise = 2.0;
        g.rules.build.repair = 2.0;
        let at = thickest(&g);
        let sc = g.s();
        assert!(g.apply(Cmd::Wall((at.0, at.1 - 4.0 * sc), (at.0, at.1 + 4.0 * sc))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        assert!(g.buildings[w].up());
        // Every cell broken to rubble, and the slime on it again.
        let s = g.s();
        let (a, z) = g.wall_band(w);
        let cells = wall_footprint(g.world.p.scale as f32, (g.world.w, g.world.h), (a.0 / s, a.1 / s), (z.0 / s, z.1 / s), g.rules.wall_width);
        let walls: Vec<usize> = cells.into_iter().filter(|&i| g.world.wall[i]).collect();
        for &i in &walls {
            g.world.agar[i] = true;
            g.world.wall_health[i] = 0.0;
        }
        g.wall_check(w);
        g.wall_check(w);
        assert!(g.hurt(w));
        assert!(!g.attacked(w), "rubble can't wear: not under attack");
        assert!(g.slime_near(w), "but the slime is on it");
        assert!(g.held(w));
        assert!(g.apply(Cmd::Repair(w as u32, true)), "it can be told to");
        let bank = g.bank;
        for _ in 0..(g.rules.tps * 2) {
            g.step();
        }
        g.wall_check(w);
        assert!(g.slime_near(w), "the slime still there (seed 15)");
        assert_eq!(g.repaired, 0.0, "nothing mended with the slime there");
        assert!(g.worn[w].1 > 0, "rubble left");
        assert!(g.bank >= bank - 1e-3, "nothing paid");
        assert_eq!(g.repair_left(w), None);
        // Away from the slime, at the larder, a worn wall mends (the
        // tests above): `slime_near` is false there.
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        let far = g.buildings.len() - 1;
        g.raise(far, 1.0);
        assert!(!g.slime_near(far), "no slime by the larder's wall");
    }

    /// **Hardening takes the wall's raise time and waits for slime** (owner
    /// 2026-11-30 17:26Z): the level is bought at once, its cells gain the
    /// new health a tenth at a time over `harden_secs`, it can't be bought
    /// again meanwhile, and a wall with slime by it doesn't gain any.
    #[test]
    fn a_wall_hardens_over_its_raise_time_and_not_with_slime_by_it() {
        let mut g = small(15);
        g.rules.build.raise = 2.0;
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        let one = g.wall_full(1);
        assert!(g.apply(Cmd::Upgrade(w)));
        assert_eq!(g.buildings[w].level, 2, "the level is bought");
        assert!(g.hardening_now(w));
        assert!((g.buildings[w].max_hp - one).abs() < 1e-3, "its cells not yet");
        assert_eq!(g.upgrade_price(w), None, "not twice at once");
        assert!(!g.apply(Cmd::Upgrade(w)));
        let secs = g.harden_secs(w);
        assert!(secs > 0.0);
        let t0 = g.time();
        let mut mid = None;
        for _ in 0..(g.rules.tps as f32 * (secs + 5.0)) as u32 {
            g.step();
            if mid.is_none() && g.time() - t0 >= 0.5 * secs {
                mid = Some(g.buildings[w].max_hp);
            }
            if !g.hardening_now(w) {
                break;
            }
        }
        let took = g.time() - t0;
        assert!(!g.hardening_now(w), "done");
        assert!(took >= secs - 0.2 && took <= secs + 1.0, "{took} s for {secs} s");
        let mid = mid.unwrap();
        assert!(mid > one + 1.0 && mid < g.wall_full(2) - 1.0, "part way at half time: {mid}");
        assert!((g.buildings[w].max_hp - g.wall_full(2)).abs() < 1e-3);
        assert!(g.upgrade_price(w).is_some(), "the next level on sale");

        // Over the slime: bought, but no health goes in while it is by.
        let mut g = small(15);
        g.rules.build.anywhere = true;
        g.rules.build.raise = 2.0;
        let at = thickest(&g);
        let sc = g.s();
        assert!(g.apply(Cmd::Wall((at.0, at.1 - 4.0 * sc), (at.0, at.1 + 4.0 * sc))));
        let w = g.buildings.len() - 1;
        g.raise(w, 1.0);
        assert!(g.slime_near(w), "built on the slime: it is pressed against it");
        assert!(g.apply(Cmd::Upgrade(w)));
        assert_eq!(g.harden_left(w), None, "waits");
        g.step();
        assert!(g.slime_near(w), "the slime still there (seed 15)");
        assert!((g.buildings[w].max_hp - g.wall_full(1)).abs() < 1e-3, "no health while slime is by");
    }

    #[test]
    fn an_idle_soldier_raises_a_ghost_in_range_and_a_wall_stands_only_when_whole() {
        let mut g = small(13);
        g.rules.build.raise = 2.0;
        let (x, y) = g.larder;
        assert!(g.apply(Cmd::Wall((x - 10.0, y - 5.0), (x - 10.0, y + 5.0))));
        assert!(!g.world.wall.iter().any(|&w| w), "no wall cells while a ghost");
        // Nobody ordered: the idle squad at the larder takes it up.
        for _ in 0..(g.rules.tps * 20) {
            g.step();
            if g.buildings[0].up() {
                break;
            }
        }
        assert!(g.buildings[0].up(), "raised by the idle squad");
        assert!(g.world.wall.iter().any(|&w| w), "its cells are in the world once whole");
        assert_eq!(Cmd::parse(&Cmd::Order(2, Order::Build(7)).to_line()), Some(Cmd::Order(2, Order::Build(7))));
    }

    #[test]
    fn a_build_far_away_sends_a_soldier_who_then_goes_back_to_work() {
        let mut g = small(14);
        g.rules.build.raise = 2.0;
        // Every soldier busy: walking away from the site.
        let (x, y) = g.larder;
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Move(x - 6.0, y)));
        }
        let far = open_near(&g, ((x + g.core.0) / 2.0, (y + g.core.1) / 2.0));
        assert!(!g.reachable(far), "the site is out of every soldier's range");
        assert!(g.apply(Cmd::Build(Kind::Turret, far)));
        assert_eq!(g.raising(0), (0, 0));
        assert_eq!(g.raise_left(0), None, "nobody raising it yet");
        assert_eq!(Cmd::parse(&Cmd::Send(0).to_line()), Some(Cmd::Send(0)));
        assert!(g.apply(Cmd::Send(0)));
        let k = (0..g.soldiers.len()).find(|&k| g.soldiers[k].order == Order::Build(0)).expect("one soldier sent");
        assert_eq!(g.raising(0), (0, 1), "on the way");
        assert_eq!((g.soldiers[k].queued, g.soldiers[k].queue[0]), (1, Order::Move(x - 6.0, y)), "its walk is kept for after");
        let mut seen = None;
        for _ in 0..(g.rules.tps * 120) {
            g.step();
            if seen.is_none() {
                seen = g.raise_left(0);
            }
            if g.buildings[0].up() {
                break;
            }
        }
        let left = seen.expect("a time left showed while it rose");
        assert!(left > 0.0 && left <= 2.0, "{left}");
        assert!(g.buildings[0].up(), "it walked there and raised it");
        g.step();
        assert_eq!(g.soldiers[k].order, Order::Move(x - 6.0, y), "then back to its order");
        assert!(!g.apply(Cmd::Send(0)), "nothing to send to once it stands");
    }

    #[test]
    fn an_idle_soldier_is_sent_before_a_busy_one() {
        let mut g = small(15);
        g.rules.build.raise = 2.0;
        let (x, y) = g.larder;
        for k in 1..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Move(x - 6.0, y)));
        }
        let at = open_near(&g, (x + 8.0, y));
        assert!(g.apply(Cmd::Build(Kind::Turret, at)));
        assert_eq!(g.send(0), Some(0), "soldier 0 is the only idle one");
        assert_eq!(g.soldiers[0].queued, 0, "an idle soldier has nothing to go back to");
    }
}
