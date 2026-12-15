//! **Rounds** (2026-11-12, the owner's "Build it" on the Flashes of Chaos
//! research, `Reports/flashes-of-chaos-guns-2026-11-12.md`): a soldier's
//! ammunition as up to four cards in order, after the ammo-card guns of
//! Flashes of Chaos and the spell decks of Noita's wands. Every card works
//! through a field the mould already reads (the kill and its crater, the
//! alarm, sleep, the germ), so what a round does is drawn by the mould
//! itself, not painted on top.
//!
//! **Cards**, four kinds:
//! - *Payloads* are the squad toolkit's tools (`mould::kit`), cast where a
//!   soldier's shot hit: `Blast` (kill, crater, alarm), `Gas` (sleep),
//!   `Germ` (contagion). Firing one is free: "The bank is just to build
//!   the gun. How many and which cards" (owner 18:38Z). Until then each
//!   cast was paid from the bank at the toolkit's price (blast 60, gas
//!   150, germ 300, bomb 60), skipped when the bank was short; with the
//!   recharge gone eight soldiers on `lull` spent 373 a second, a 2,000
//!   start bank in about 5 s. The reviewers' call (game designer and technical
//!   lead, 15:31Z): no third weapons system, the payloads are the toolkit.
//!   `Bomb` (2026-11-14, the owner's "Do we have explosions yet. That
//!   should also be a thing", after Noita's splash,
//!   `Reports/noita-spell-look-2026-11-14.md` step 3) is the one payload
//!   that is the rounds' own: a smaller kill and crater than a blast, and a
//!   ring out to `bomb_ring` x its radius whose live mould is thrown
//!   outward as real walkers (`squad::Burst::fling`) that land and live
//!   on. It cuts the body and spreads it, a trade against blast and germ.
//! - *Modifiers* change the next payload: `Wide` (radius x `wide`),
//!   `Scatter` (`scatter_n` smaller bursts round the hit), `Quiet` (no
//!   alarm, so a Sleeper or a flee tier is not woken or warned).
//! - *Triggers* decide when the next payload goes off: `Delay` (it lodges
//!   and fires `delay_secs` later, once the mould has flowed back over the
//!   hole) and `Thick` (it waits up to `thick_secs` until `thick_n` walkers
//!   stand within `thick_r`: the mould sets off its own trap).
//! - *Flight* cards (2026-11-13, the owner's "Why doesn't ours change the
//!   flight too?" and yes to moving bullets then pierce and split) change
//!   every bullet the soldier fires, not a cast: `Pierce` flies on through
//!   one more slime hit, each striking; `Split` breaks the spent bullet
//!   into `Rules::split_n` pieces fanned on past the hit. They need
//!   bullets (`Rules::bullet_speed` above 0) and are game state, so both
//!   worlds fly them alike (`Game::landed`). Like the others they cost
//!   budget and fill a slot.
//!
//! **How a round fires** (Noita's deck): the cards are read left to right
//! into casts, each a run of modifiers and at most one trigger ending in a
//! payload; cards after the last payload do nothing. Every shot a soldier
//! fires carries the next cast in turn (`Soldier::next`, `Bullet::cast`),
//! back to the first after the last, at the gun's own rate of fire, and
//! the cast goes off where the bullet hits slime; a bullet that hits none
//! casts nothing. There is no recharge (owner 18:05Z: "Why does the gun
//! have a recharge at all. That shouldn't be a thing. It has a rate of
//! fire. It never has to stop to recharge or switch to regular bullets").
//! Until then a gun recharged `RoundRules::recharge` 2 s plus each card's
//! weight (a payload 1 s, Wide 1 s, any other 0.5 s) after its last cast,
//! firing plain shots meanwhile, and a hit, not a shot, took the next
//! cast. What limits a round is its gun's budget and slots
//! (`fit_gun`).
//!
//! **Bursts.** A cast compiles to a list of `squad::Burst`s (centre,
//! radius, kill, alarm, crater, gas, germ), applied by `World::burst`, so
//! rounds run on either world. Until 2026-11-12 evening this module had its
//! own `Burst` and a CPU-only `apply` with the same fields (agreed with the
//! squad toolkit thread so the switch was an import). On a world without
//! gas or germ (`World::has_gas`, `has_germ`; the GPU world has both
//! since 11-14) those payloads are not cast and cost nothing,
//! counted in `Rounds::unsupported`. Soldiers only (turret rounds later).
//!
//! **Caps** (technical lead): at most `PENDING_MAX` lodged casts at once
//! (a new one past the cap is dropped and counted in `Rounds::dropped`),
//! and at most `scatter_n` bursts a cast, so one frame casts at most a
//! burst list of soldiers x `scatter_n`.
pub use super::bullets::{Ammo, Set, Shell};
use super::big;
use super::kit::KitRules;
use super::larder_world::{combos, BulletMods, Game, LureMark, World};
pub use super::squad::Burst;
use super::squad::BurstRules;

/// Most lodged casts (Delay and Thick) waiting at once.
pub const PENDING_MAX: usize = 64;
/// Most pops kept (`Rounds::pops`); past it the newest `POPS_MOST / 2`
/// stay. Everything that reads them reads the newest: the window lights a
/// burst for 0.1 s, the squad's blast check looks back half a second, the
/// sound hears those since its last frame. Until 12-02 every pop of the
/// game was kept, 176 bytes each, in every save and clone, growing with
/// the army all game (the performance thread: about 15 a game second on
/// planet 11 with 14 soldiers; a bot game there reaches 140).
pub const POPS_MOST: usize = 1 << 14;
/// Cards the standard rifle holds (`guns::Gun::standard`); a rolled gun
/// holds its own `Gun::slots`, up to `MAX_SLOTS`.
pub const SLOTS: usize = 4;
/// Most cards any gun holds (`guns::SLOTS_MAX`): what a round reads.
pub const MAX_SLOTS: usize = super::guns::SLOTS_MAX as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Card {
    /// The standard plain bullet: its strike and nothing more (a payload,
    /// since the payloads are bullets, owner 18:05Z).
    Plain,
    /// A rolled bullet (`bullets`): a payload, a set, damage and speed,
    /// range and spread multipliers, and its own cost.
    Ammo(Ammo),
    Blast,
    Bomb,
    Gas,
    Germ,
    Wide,
    Scatter,
    Quiet,
    Delay,
    Thick,
    Pierce,
    Split,
    Scorch,
    Bait,
    Mist,
    Range,
    Rate,
    Thrift,
    Smother,
    /// **Trigger** (2026-11-16, step B of the gun-system review; the owner's
    /// 11-14 15:06Z notes, "trigger next card on hit", and 11-16 02:34Z: "I
    /// thought we were planning on building a trigger card"): the bullet of
    /// the cast it is in carries the next cast and releases it where it
    /// hits slime (`Cast::child`, `Game::landed`).
    Trigger,
    /// **On-expire** (2026-11-16, step B): as `Trigger`, and it releases
    /// where its bullet stops without a hit too (a wall, the end of its
    /// range).
    Expire,
    /// **The shove cards** (owner 2026-11-16 05:10Z: "The slug looks fun";
    /// 05:11Z: "There should be ways to modify the pushback. I could image
    /// a gun that lets you corral and push the slime onto areas. Into a
    /// kill zone"). Each gives the next bullet a shove if its set has none
    /// (`RoundRules::shove`; the slug's is its own, `bullets::Shape`).
    /// `Heave`: the shove reaches and throws `RoundRules::heave` times as
    /// far, a card, and it pushes the slime toward the nearest turret within
    /// `RoundRules::corral_reach`, as a block (`squad::Burst::push`); with
    /// no turret there it shoves on along the bullet's line, away from the
    /// gun. Until 2026-11-17 these were two cards, Heave (farther) and
    /// Corral (toward a turret): one shove in two cards (the game
    /// designer, 11-17 12:23Z), merged by the Squad and arsenal lane on the
    /// plan's recommendation. Alone the old Heave only kept slime off the
    /// squad and killed little (26 turret kills against plain's 157 in
    /// 3 s, `Reports/gun-shove-2026-11-16/`), and the old Corral with no
    /// turret was already a plain shove on. `corral` still parses as this
    /// card (`from_name`), so old decks and replays load.
    Heave,
    /// The shove drags the slime toward the gun, as a block: into the
    /// squad's crossfire, and nearer its soldiers.
    Pull,
    /// **Multicast** (2026-11-16, step B of the gun-system review: "the
    /// next two or three groups as one volley"): the shot that fires the
    /// cast it is in fires the next cast too, side by side in the same
    /// shot (`Cast::with`); a second multicast in that cast adds a third.
    Multicast,
    /// **Seek** (2026-11-16, step C of the gun-system review, the owner's
    /// 02:34Z "homing"; homing in the shot trace, the owner's 19:38Z pick):
    /// a bullet that would pass beside slime strikes it. On the leg that
    /// passes its aim point, or its last, the shot trace catches live slime
    /// or walkers within `Rules::seek_catch` cells a card of its line
    /// (`Game::catches`, `squad::trace`), in both engines. The first tries
    /// turned the bullet toward slime ahead no bullet had picked
    /// (`Game::steer`, `Rules::seek_turn`; deleted 11-17): it read slime a
    /// second old and missed as often (Reports/gun-seek-2026-11-16/).
    Seek,
    /// **The Mind bullets** (2026-11-16, step D of the gun-system review,
    /// its first family: "Mind is the family only this game can have",
    /// Jones's patterns change with how walkers sense). Each is a payload
    /// that kills nothing: the walkers within `RoundRules::mind_r` of its
    /// hit sense differently for `RoundRules::mind_secs`
    /// (`squad::Burst::mind`, `BigDish::mind`), and the network's texture
    /// shows it. `Blind`: sensors read nothing but walls, so the slime
    /// walks straight, into water and fire, and turns only off walls.
    Blind,
    /// Trail-following flips (`big::MIND_SOUR`): the slime turns from its
    /// own trail, so the network frays into fog and knits back after.
    Sour,
    /// Curls `RoundRules::spin_curl` degrees more each fine step
    /// (`big::MIND_SPIN`): it circles in place and stops advancing, so a
    /// vein breaks into a chain of knots.
    Spin,
    /// **The readers** (2026-11-16, step D of the gun-system review, its
    /// second family, "readers and marks": a bullet that cashes in a state
    /// another put on the slime). Each is a payload that kills only the
    /// walkers in the state it reads (`squad::Burst::read`,
    /// `BigDish::read_strike`), so it pays only after another card's work.
    /// `Shatter`: the walkers asleep from gas within `RoundRules::read_r`.
    Shatter,
    /// The sick walkers (`big::READ_SICK`) within `RoundRules::detonate_r`,
    /// wider, as the germ's sickness spreads along the veins from its hit;
    /// the germ is this family's mark, so there is no mark card.
    Detonate,
    /// **The route family** (2026-11-17, step D of the gun-system review,
    /// its third: "trail, food scent, soldier scent, alarm; the slime
    /// reroutes"). `Flare` is a payload that kills nothing and lays the
    /// alarm a strike lays (`squad::Burst::alarm`), wider and stronger,
    /// and burns: it lays it again every `RoundRules::flare_every` for
    /// `flare_secs` (`Rounds::burning`). What the slime does with an alarm
    /// is its tier's own rule: a flinching mould (shape C on planets 1-3,
    /// `BigParams::flinch`) backs off the flare while it burns, the
    /// Swarmer floods to it, the Sleeper's crust wakes and rushes it (the
    /// tiers' decoy, `Reports/mould-tiers-2026-11-11.md`). One shot's
    /// alarm on a flinching mould is gone in a few fine steps, hence the
    /// burn.
    Flare,
    /// **The dart** (2026-11-24, the Lure's second form; the lab's
    /// steering prototype, `Reports/lab-steering-2026-11-17/`: a dart that
    /// sets a lure where the squad aims took a crystal off a colony in 30
    /// to 45 s at pull 10, for fewer kills). A route payload that kills
    /// nothing and leaves a lure mark (`LureMark`, the GPU world's lure
    /// field) where it hits for `RoundRules::dart_secs`, at most
    /// `dart_max` live, the oldest replaced: calm slime streams to it
    /// round rock and walls, onto whatever stands there, the squad too.
    Dart,
    /// **The element family** (2026-11-17, step D of the gun-system
    /// review, its fourth: "fire, water, plants; the ground the slime
    /// stands on"). `Torch` is a payload that kills nothing itself and
    /// lights every plant within `RoundRules::torch_r` (`squad::Burst::
    /// light`, `BigDish::ignite`): the fire does the killing, on whatever
    /// thin slime stands in it or walks into it, and spreads through the
    /// plants by the ground's moisture, so a planet's biome sets what one
    /// torch does (a meadow or a jungle burns; barrens, fens and caves
    /// hardly). Living slime thick enough to be damp does not burn, so the
    /// torch eats an edge, not a body, and fire hurts soldiers who stand in
    /// it (`Rules::fire_hurt`).
    Torch,
    /// **Tinder** (2026-11-17, the element family's second card, the game
    /// designer's order 08:43Z: "Torch, then Tinder, with Douse held"; the
    /// plan's "Seeder (a dry fuel line)"): a flight card, a trail. Every
    /// bullet's leg lays dry brush along its flight (`RoundRules::trail_fuel`
    /// plants a cell in discs of `trail_r`, `BigDish::lay_fuel`; bare ground
    /// turns scrub, which burns best), even on ground where nothing grows,
    /// and it withers back in under a minute (`BigParams::plant_rot`). It
    /// kills nothing: a later fire (a torch, a blast, a scorch trail on the
    /// same gun, which lights what it lays) runs along the line, so a squad
    /// can draw where a fire goes on the barrens and fens, where the plants
    /// alone hardly burn.
    Tinder,
    /// **Provoke and Still** (2026-11-17, the Mind family's last two; the
    /// owner, 01:13Z, on the simulation-use thread's signals: both carried
    /// devices and gun cards, this thread making the cards). Payloads that
    /// kill nothing and lay a Mind status on the walkers within
    /// `RoundRules::mind_r`, for the devices' seconds (`KitRules::
    /// provoke_secs`, `still_secs`; `BurstRules::mind_steps_for`).
    /// `Provoke` (`big::MIND_DEAF`): deaf to food news, so once its news is
    /// older than the wither lag the part believes it is cut off: it turns
    /// the cut-off grey, panics (charges a soldier within `panic_r`, or runs
    /// for a crystal) and withers, as a part a wall cut off does. It is the
    /// cut family's answer where the slime's shape leaves nothing to cut
    /// (the cut count, `Reports/gun-cut-count-2026-11-17/`): it fakes the
    /// cut. A charge needs open ground to a soldier.
    Provoke,
    /// `Still` (`big::MIND_STILL`): no panic, surge, raid or breakaway, and
    /// no crystal taken (its share spilled); it keeps walking the network.
    /// It stops the charge and the bite of what it hits.
    Still,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Payload,
    Modifier,
    Trigger,
    Flight,
}

impl Card {
    /// The fixed cards (not `Ammo`, which is rolled).
    pub const ALL: [Card; 36] = [Card::Plain, Card::Blast, Card::Bomb, Card::Gas, Card::Germ, Card::Wide, Card::Scatter, Card::Quiet, Card::Delay, Card::Thick, Card::Pierce, Card::Split, Card::Scorch, Card::Bait, Card::Mist, Card::Range, Card::Rate, Card::Thrift, Card::Smother, Card::Trigger, Card::Expire, Card::Heave, Card::Pull, Card::Multicast, Card::Seek, Card::Blind, Card::Sour, Card::Spin, Card::Shatter, Card::Detonate, Card::Flare, Card::Dart, Card::Torch, Card::Tinder, Card::Provoke, Card::Still];

    pub fn kind(self) -> Kind {
        match self {
            Card::Plain | Card::Ammo(_) | Card::Blast | Card::Bomb | Card::Gas | Card::Germ | Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still | Card::Shatter | Card::Detonate | Card::Flare | Card::Dart | Card::Torch => Kind::Payload,
            Card::Wide | Card::Scatter | Card::Quiet | Card::Heave | Card::Pull => Kind::Modifier,
            Card::Delay | Card::Thick | Card::Trigger | Card::Expire | Card::Multicast => Kind::Trigger,
            Card::Pierce | Card::Split | Card::Scorch | Card::Bait | Card::Mist | Card::Range | Card::Rate | Card::Smother | Card::Seek | Card::Tinder => Kind::Flight,
            Card::Thrift => Kind::Modifier,
        }
    }

    /// Its kind's name (a rolled bullet's is "ammo"; `title` and `word`
    /// give its own).
    pub fn name(self) -> &'static str {
        match self {
            Card::Plain => "plain",
            Card::Ammo(_) => "ammo",
            Card::Blast => "blast",
            Card::Bomb => "bomb",
            Card::Gas => "gas",
            Card::Germ => "germ",
            Card::Wide => "wide",
            Card::Scatter => "scatter",
            Card::Quiet => "quiet",
            Card::Delay => "delay",
            Card::Thick => "thick",
            Card::Pierce => "pierce",
            Card::Split => "split",
            Card::Scorch => "scorch",
            Card::Bait => "bait",
            Card::Mist => "mist",
            Card::Range => "range",
            Card::Rate => "rate",
            Card::Thrift => "thrift",
            Card::Smother => "smother",
            Card::Trigger => "trigger",
            Card::Expire => "expire",
            Card::Multicast => "multicast",
            Card::Seek => "seek",
            Card::Heave => "heave",
            Card::Pull => "pull",
            Card::Blind => "blind",
            Card::Sour => "sour",
            Card::Spin => "spin",
            Card::Provoke => "provoke",
            Card::Still => "still",
            Card::Shatter => "shatter",
            Card::Detonate => "detonate",
            Card::Flare => "flare",
            Card::Dart => "dart",
            Card::Torch => "torch",
            Card::Tinder => "tinder",
        }
    }

    /// Its name to show: "Needle gas" for a rolled bullet, else its name.
    pub fn title(self) -> String {
        match self {
            Card::Ammo(a) => a.title(),
            c => {
                let n = c.name();
                n[..1].to_uppercase() + &n[1..]
            }
        }
    }

    /// Its text form in a round (`parse`, `name`): its name, or a rolled
    /// bullet's `Ammo::word`.
    pub fn word(self) -> String {
        match self {
            Card::Ammo(a) => a.word(),
            c => c.name().to_string(),
        }
    }

    /// The bullet it fires: a payload's standard one, a rolled bullet's
    /// own. None for a card that is no bullet.
    pub fn ammo(self) -> Option<Ammo> {
        match self {
            Card::Ammo(a) => Some(a),
            c => Shell::of(c).map(Ammo::standard),
        }
    }

    /// What the card does, in a few words (the shop and the HUD say its
    /// kind beside it, and the window's `card_face` puts in the numbers).
    /// The owner, 11-15 02:57Z: "The text for all the gun cards is too
    /// much. They should be simplified and clarified"; until then each
    /// line led with its kind's jargon (payload, modifier, trigger, flight).
    pub fn about(self) -> &'static str {
        match self {
            Card::Plain => "Just its hit.",
            Card::Ammo(a) => match a.set {
                Set::Standard => "Its own damage, speed, range and spread.",
                Set::Slug => "Its hit shoves the slime back.",
                Set::Needle => "Hits up to 3 times in a line.",
                Set::Buckshot => "Fires 4 small pellets in a fan.",
            },
            Card::Blast => "Kills slime where it hits and leaves a crater.",
            Card::Gas => "Puts slime where it hits to sleep.",
            Card::Germ => "Infects slime where it hits; the sickness spreads.",
            Card::Bomb => "Throws the slime it hits outward; kills little.",
            Card::Wide => "Its hit is wider.",
            Card::Scatter => "Its hit becomes three smaller ones.",
            Card::Quiet => "It doesn't alarm the slime.",
            Card::Delay => "It goes off a few seconds after landing.",
            Card::Thick => "It waits until slime crowds round it.",
            Card::Pierce => "Bullets go through one slime hit.",
            Card::Split => "Bullets split where they land; the pieces carry a gas, germ or Mind bullet's hit.",
            Card::Scorch => "Bullets burn a line the slime avoids.",
            Card::Bait => "Bullets leave a scent line the slime follows.",
            Card::Mist => "Bullets leave a thin sleeping gas.",
            Card::Range => "Shoots twice as far.",
            Card::Rate => "Fires twice as often.",
            Card::Thrift => "The next card costs less budget.",
            Card::Smother => "Bullets wipe the slime's scent and calm what they hit.",
            Card::Trigger => "Carries the next bullet and lets it out where it hits. Needs a bullet after it.",
            Card::Expire => "Carries the next bullet and lets it out where it stops. Needs a bullet after it.",
            Card::Multicast => "Fires the next bullet with it, in the same shot. Needs a bullet after it.",
            Card::Seek => "Bullets fly on past their aim and strike slime beside them.",
            Card::Blind => "Blinds slime where it hits: it walks straight on.",
            Card::Sour => "Slime where it hits turns from its own trail.",
            Card::Spin => "Slime where it hits turns in tight rings.",
            Card::Provoke => "Slime where it hits feels cut off: it panics and charges.",
            Card::Still => "Slime where it hits stays calm: no charge, no eating.",
            Card::Shatter => "Kills sleeping slime where it hits.",
            // "Let it spread": the game designer, 11-17 08:22Z: detonate
            // late, once the germ's wave has spread, is the card's lesson (2 s
            // after the germ it cut the wave short: the body 19,590 at 40 s
            // against 17,628, `Reports/gun-readers-2026-11-17/`).
            Card::Detonate => "Kills sick slime where it hits; let it spread first.",
            Card::Flare => "Burns where it hits, alarming slime and lighting gas; kills none.",
            Card::Dart => "Calm slime streams to where it hits for a while; kills none.",
            Card::Torch => "Sets the plants where it hits on fire.",
            Card::Tinder => "Bullets lay a line of dry brush that fire runs along.",
            Card::Heave => "Its hit shoves the slime into your nearest turret's fire, or back.",
            Card::Pull => "Its hit drags the slime toward the gun.",
        }
    }

    /// What the card takes of a gun's budget (`RoundRules::budget`; the
    /// owner's notes, 11-14 15:06Z: "Each card should have a cost and guns
    /// have x amount of bank to spend", and their card at 15:34Z: the
    /// budget is a capacity checked when the gun is loaded). A payload is
    /// the most, a card that changes every bullet next, a tweak least.
    pub fn cost(self) -> u32 {
        match self {
            Card::Ammo(a) => a.cost as u32,
            Card::Plain => 1,
            Card::Bomb | Card::Germ => 4,
            Card::Blast | Card::Gas | Card::Scorch | Card::Mist | Card::Multicast => 3,
            Card::Wide | Card::Scatter | Card::Pierce | Card::Split | Card::Bait | Card::Range | Card::Rate | Card::Smother | Card::Trigger | Card::Expire | Card::Heave | Card::Seek => 2,
            // Kills nothing, as the gas (3) doesn't; a few seconds' status.
            Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still => 2,
            // Kills only what another card set up, which paid for it.
            Card::Shatter | Card::Detonate => 2,
            // Kills nothing; moves the slime, as the Mind bullets do.
            Card::Flare | Card::Dart => 2,
            // Kills only by the fire, which needs plants and spares a damp
            // body: below the blast (3), with the flare.
            Card::Torch => 2,
            // Kills nothing by itself, as the bait (2) doesn't.
            Card::Tinder => 2,
            Card::Thrift => 0,
            Card::Quiet | Card::Delay | Card::Thick | Card::Pull => 1,
        }
    }

    /// How rare the card is: 1 common, 2 uncommon, 3 rare. A run hands
    /// out higher tiers deeper in (the roguelike thread's rewards).
    ///
    /// Gas uncommon and Mist rare since 2026-11-18 (Direction, on the
    /// owner's play that day: sleep on his gun made planet 3 "way too
    /// easy" and Mist on his planet 4 turrets "basically stopped
    /// everything"; "there are no single OP spells"). Gas was common and
    /// sold from planet 1, Mist uncommon; the sleep is a find, not a
    /// default (`Reports/sleep-wears-off-2026-11-18/`, the audit).
    pub fn tier(self) -> u8 {
        match self {
            Card::Ammo(a) => a.shell.card().tier(),
            // The rule cards at tier 3 (gun step F, Direction 11-24
            // 08:54Z: the plan's "rule cards at tier 3"; Trigger and Expire
            // were tier 2).
            Card::Bomb | Card::Germ | Card::Multicast | Card::Mist | Card::Trigger | Card::Expire => 3,
            Card::Gas => 2,
            Card::Scatter | Card::Thick | Card::Split | Card::Scorch | Card::Thrift | Card::Smother | Card::Heave | Card::Pull | Card::Seek => 2,
            Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still | Card::Shatter | Card::Flare | Card::Dart | Card::Torch | Card::Tinder => 2,
            Card::Detonate => 3,
            _ => 1,
        }
    }

    pub fn from_name(s: &str) -> Option<Card> {
        // `corral` was a card of its own until 2026-11-17 (`Card::Heave`).
        let s = if s == "corral" { "heave" } else { s };
        Card::ALL.into_iter().find(|c| c.name() == s)
    }

    /// A card from its text form (`word`): a fixed card's name or a rolled
    /// bullet's `ammo/...`.
    pub fn from_word(s: &str) -> Option<Card> {
        Card::from_name(s).or_else(|| Ammo::from_word(s).map(Card::Ammo))
    }
}

/// A bullet's leg this step: from, to (its hit or the leg's end).
type Leg = ((f32, f32), (f32, f32));

/// A bullet that hit slime this step and carries a cast: the soldier
/// (None: a turret, 2026-11-16), the hit (fine cells), the cast (`Bullet::cast`), the bullet's
/// heading (a unit vector) and its strike radius (fine cells).
type Hit = (Option<usize>, (f32, f32), u8, (f32, f32), f32, Option<usize>);

/// A squad's own cards (`Squad::deck`; owner 11-14 16:46Z, "The squad owns
/// the gun"): up to `MAX_SLOTS`, held as a value so a squad, a split half
/// and a replay line (`Cmd::Load`) carry it. A squad with none fires the
/// army's round (`Rounds::round`, the H loadout).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Deck {
    cards: [Option<Card>; MAX_SLOTS],
}

impl Deck {
    /// The first `MAX_SLOTS` of `cards`.
    pub fn new(cards: &[Card]) -> Deck {
        let mut d = Deck::default();
        for (slot, &c) in d.cards.iter_mut().zip(cards) {
            *slot = Some(c);
        }
        d
    }

    pub fn cards(&self) -> Vec<Card> {
        self.cards.iter().flatten().copied().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.cards[0].is_none()
    }
}

/// A round written as `blast` or `quiet+gas+germ`.
pub fn parse(s: &str) -> Option<Vec<Card>> {
    if s == "none" || s.is_empty() {
        return Some(Vec::new());
    }
    let v: Option<Vec<Card>> = s.split('+').map(Card::from_word).collect();
    v.filter(|v| v.len() <= MAX_SLOTS)
}

/// A round's cost against a gun's budget (`Card::cost`). A `Thrift`
/// takes `THRIFT` off the card after it (not below 0); thrift after thrift
/// stacks on the next card that is not one.
pub fn cost(round: &[Card]) -> u32 {
    let mut cut = 0;
    let mut sum = 0;
    for &c in round {
        if c == Card::Thrift {
            cut += THRIFT;
        } else {
            sum += c.cost().saturating_sub(cut);
            cut = 0;
        }
    }
    sum
}

/// What a `Thrift` takes off the next card's cost.
pub const THRIFT: u32 = 2;

/// A set of cards that does not fit a gun: what it costs, the budget, and
/// how many cards against `SLOTS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Over {
    pub cost: u32,
    pub budget: u32,
    pub cards: usize,
}

/// The cards, if they fit a gun of `budget`: their cost within it and at
/// most `SLOTS` of them (the standard rifle's slots).
pub fn fit(round: Vec<Card>, budget: u32) -> Result<Vec<Card>, Over> {
    fit_in(round, budget, SLOTS)
}

/// The cards, if they fit `gun` (owner 11-14 16:46Z: "Each gun defines
/// the budget and slot count"): cost within its budget, no more cards
/// than its slots.
pub fn fit_gun(round: Vec<Card>, gun: &super::guns::Gun) -> Result<Vec<Card>, Over> {
    fit_in(round, gun.budget, gun.slots as usize)
}

fn fit_in(round: Vec<Card>, budget: u32, slots: usize) -> Result<Vec<Card>, Over> {
    let c = cost(&round);
    if c <= budget && round.len() <= slots.min(MAX_SLOTS) {
        Ok(round)
    } else {
        Err(Over { cost: c, budget, cards: round.len() })
    }
}

pub fn name(round: &[Card]) -> String {
    if round.is_empty() {
        return "none".into();
    }
    round.iter().map(|c| c.word()).collect::<Vec<_>>().join("+")
}

fn own_fire_margin_default() -> f32 {
    3.0
}

#[derive(Clone, Copy, Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct RoundRules {
    /// `Wide`: radius factor.
    pub wide: f32,
    /// **The plain bullet's pop** (2026-11-22, exit test 5): a plain cast
    /// with a modifier on it (Wide, Scatter, Delay, Thick) lays a kill at
    /// its hit (`plain_bursts`) this share of the shot's own strike (the
    /// hole the bullet cut, `Game::strike_of`), so it follows the squad,
    /// Heavier shots and the bullet's shape. Before, a plain cast made no
    /// burst, so these four cards on the rifle's plain bullet played the
    /// very same game as no card (the gun lab's arena, planet 1, 9
    /// soldiers, 60 s, seeds 1-4: every count equal), though the balance
    /// review's batch 7 had given them the plain cast. Delay and Thick
    /// echo the hit a little smaller; a Scatter's three pops are this x
    /// `scatter_r`.
    pub plain_pop: f32,
    /// A Wide's plain pop, as a share of the shot's strike (each Wide
    /// multiplies). Not `wide` (1.6): a pop 2.5 dish cells x 1.6 beside a
    /// 2.5-cell strike gave a lone Wide (cost 1) +3,516 kills over the
    /// gun lab's four seeds, near the Blast's +3,884 (cost 3), against the
    /// owner's Noita rule; a hole a quarter wider is the card's own.
    pub plain_wide: f32,
    /// `Scatter`: bursts, each at radius x `scatter_r`, set round the hit
    /// `scatter_d` radii out.
    pub scatter_n: usize,
    pub scatter_r: f32,
    pub scatter_d: f32,
    pub delay_secs: f32,
    /// `Thick`: walkers within `thick_r` dish cells that set it off, and how
    /// long it waits before it goes off anyway.
    pub thick_n: u32,
    pub thick_r: f32,
    pub thick_secs: f32,
    /// `Bomb`: its kill radius (dish cells), the fling ring's outer radius
    /// x that, how long the walkers nearest the kill fly (game seconds;
    /// the ring's outer edge barely moves), a flung walker's speed x
    /// `step` a fine step, and its crater (radius, seconds).
    /// At the race world's 30 fine steps a second and step 1, 0.5 s at 1.5
    /// throws the inner edge 22 fine cells, 11 dish cells.
    ///
    /// **Blast and bomb apart** (2026-11-16, the gun-system review's step
    /// A; the owner, 02:34Z: "two of them are just two different sized
    /// explosions"): the blast holds ground (it kills a 6-cell disc and its
    /// crater keeps the slime off for `KitRules::crater_secs`, 20 s), the
    /// bomb throws and kills little: a 2.5-cell kill, the ring out to the
    /// same 10 cells thrown for 0.7 s (the inner edge about 15 dish cells),
    /// and a 1 s crater, so the slime flows back. Until then the bomb killed
    /// 4 cells, threw for 0.5 s and held a 4-cell crater 6 s: the throw
    /// landed round the hole, which filled back in about a second
    /// (`Reports/explosions-2026-11-14/README.md`), and the two read as a
    /// big and a small hole.
    pub bomb_r: f32,
    /// **A blast hurts your own** (2026-11-18, the owner's Noita rule:
    /// "Any single spell that is incredibly powerful is also really
    /// dangerous"): health a living soldier inside a `Blast`'s kill disc
    /// loses (`Rules::hp` is 100). Shots stop at the first slime, so a
    /// blast reaches soldiers when it goes off in slime on top of them:
    /// firing blasts into a body that has reached the squad is a choice.
    /// 0 is off.
    pub blast_hurt: f32,
    /// Game seconds after a blast hurts a soldier before another can: a
    /// gun firing blasts into slime round the squad lands several a
    /// second, and at 5 health each with no gap the greedy squad on
    /// planet 3 (run 1795038793) still shot itself to nothing.
    pub blast_gap: f32,
    /// **Fire on its own keeps its dangers off the squad** (2026-11-19,
    /// Direction's rule on the dangers): a soldier or turret firing on its
    /// own, not a squad's aimed volley, holds a payload whose kill disc
    /// (a Blast's, with `blast_hurt`) or sleep gas or cloud (a Gas's, with
    /// `Rules::doze`) would reach a living soldier: its bullet's strike
    /// kills as a plain shot's does and the payload is not cast. The reach
    /// is the burst's own radius plus these dish cells (a cloud spreads
    /// past its burst). Your own aimed volleys, and a cloud drifting onto
    /// the squad, keep the whole danger. Why: soldiers fire on their own at
    /// the slime at their feet, so with both dangers and no hold the greedy
    /// squad on planet 3 shot or gassed itself to nothing at every strength
    /// tried (`Reports/own-goal-2026-11-18/`). Tried first and dropped:
    /// holding by the aim point in `Game::begin_step`, which stopped a
    /// one-card gun from firing at all and missed where the shot really
    /// stops (the first slime on its line). Measured on planet 3,
    /// `hand=greedy`, soldiers standing at 120 s (none lost to it alone):
    /// a gun of plain+gas with a gas margin of 4 still wiped on run 1 (21
    /// standing with no doze); 8 left 11 (and 1 on run 1795038793, which
    /// is wiped at 114 s with no doze). Plain+blast at margin 1: 8 and 13
    /// standing against 13 and 20 with no hurt. A doze threshold of 2
    /// instead of a wider margin did not help (1 standing on run 1).
    pub blast_margin: f32,
    pub gas_margin: f32,
    /// **A sprayer's fire holds off its own squad** (Direction 11-24
    /// 12:33Z): a sprayer's spot whose light (`Card::Torch`) would reach
    /// within this many dish cells of a living soldier is not lit, as gas
    /// holds by `gas_margin`. Fire that spreads to them later is fair (they
    /// see it coming, and trodden ground breaks it); a fresh light at their
    /// feet was planet 3's Tinder complaint again. Soldiers' and turrets'
    /// own Torch bullets are not held. `set=` key.
    pub spray_fire_margin: f32,
    /// **A soldier's own Torch on auto-fire lights no closer than this to
    /// the squad** (2026-12-10, Squad and arsenal, the Sprawler's counter):
    /// a light (a Torch's, `flare_light` or more) whose disc comes within
    /// this many dish cells of a living soldier is laid without its fire;
    /// the bullet still kills. Fire that spreads to the squad later still
    /// burns (the owner's 11-14 "It should hurt the player too"), and a
    /// held trigger lights anywhere. Why: planet 2's card says "bring
    /// Tinder and a Torch", and on 12 maps the run bot carrying them lost
    /// 11 (Split and Rate lost 2), burning 1-18 of its own soldiers a game,
    /// most lit at its feet as the slime closed (draft PR #1274). As
    /// `spray_fire_margin` does for sprayers. 0 is off.
    #[serde(default = "own_fire_margin_default")]
    pub own_fire_margin: f32,
    pub bomb_ring: f32,
    pub bomb_secs: f32,
    pub fling_speed: f32,
    pub bomb_crater_r: f32,
    pub bomb_crater_secs: f32,
    /// **Trails** (the flight cards `Scorch`, `Bait`, `Mist`, 2026-11-14,
    /// after Noita's burning and gunpowder trails: step 5 of
    /// `Reports/noita-spell-look-2026-11-14.md`): each soldier bullet's leg
    /// a frame lays bursts every `trail_r` along it, radius `trail_r` dish
    /// cells (x the square root of the copies of the card): crater for
    /// `trail_crater_secs`, food scent `trail_bait` x a soldier's frame of
    /// smell, or `trail_cloud` of gas cloud. Free: the cards cost budget.
    ///
    /// `Bait` replaced `Alarm` on 2026-11-14 (owner's card, 09:02Z): the
    /// alarm trail laid `trail_alarm` 0.5 x a blast's alarm, which the
    /// default mould ignores (`alarm_weight` 0); only the Sleeper, Swarmer
    /// and Grudge walked to it, so on most maps the card did nothing.
    pub trail_r: f32,
    pub trail_crater_secs: f32,
    pub trail_bait: f32,
    pub trail_cloud: f32,
    /// `Tinder`'s fuel (2026-11-17): a disc of its trail plants every open
    /// cell under this many to this many (`BigDish::lay_fuel`); 1, a full
    /// jungle's, at which a fire burns at full heat (`fire_full` 0.8). One
    /// copy or several: the copies widen the disc, as the other trails'.
    pub trail_fuel: f32,
    /// ... laid only where no living soldier is within `trail_fuel_gap`
    /// dish cells of the disc (6; `keep_clear`): laid from the muzzle, the
    /// brush led every fire back to the squad (torch+tinder on planets 1-3,
    /// 2026-11-17: as few as 2 of 8 soldiers left after a 10 s window,
    /// against 8 of 8 with the torch alone; `Reports/gun-tinder-2026-11-17/`).
    /// Not along the leg: a bullet flies over several frames and each
    /// frame's leg starts where the last ended, shorter than the gap, so a
    /// gap along the leg (the first try) laid nothing in play. The other
    /// trails start at the muzzle as before.
    pub trail_fuel_gap: f32,
    /// **Tinder sparks** (2026-11-22, exit test 5): this share of Tinder
    /// bullets that hit slime light their own brush where they hit (the
    /// last disc still laid, `spark`), and the fire runs back along the
    /// line toward the squad, as far as the brush goes (it stops
    /// `trail_fuel_gap` short). Before, a lone Tinder laid brush nothing
    /// lit: in the gun lab's arena (planet 1, 9 soldiers, 60 s, seeds 1-4)
    /// it killed 9 more than no card, all from fires already burning. A
    /// Torch still lights every hit; this is the card's own weaker fire.
    /// One spark runs along every strip it touches, so the share matters
    /// less than it looks: over the same four seeds a lone Tinder killed
    /// +3,913 at 0.25, +3,727 at 0.1, +2,656 at 0.05 and +2,712 at 0.03,
    /// past the Torch alone (+1,837, the card that lights); at 0.01, +1,768
    /// (three seeds of four up), about the Torch's, and the pair still
    /// +5,057. A few sparks a minute: the fire is what you see.
    pub tinder_spark: f32,
    /// **Smother's calm at its hit** (2026-11-22, Direction: "every card
    /// has to show something, and a faint rose won't"): where a Smother
    /// bullet strikes slime, a calm disc (`big::MIND_STILL`, with the
    /// scent wiped) this share of the shot's own strike across. Its line
    /// alone calmed the few walkers standing on it, a rose speck or two a
    /// frame at zoom 12; kept to the strike so the effect is no bigger than
    /// the card.
    pub smother_calm: f32,
    /// `Scorch` also burns: kills the walkers within its crater radius
    /// along the flight (owner, 2026-11-14 08:41Z, after "how are scorch
    /// and alarm different. It just makes a virtual wall for the slime?").
    /// Off, scorch is the crater wall alone, as #244 built it.
    pub trail_burn: bool,
    /// **The shove cards** (`Card::Heave`, `Pull`, 2026-11-16): a
    /// bullet whose set has no shove of its own shoves `shove` strike radii
    /// past its hit for `shove_secs` (the slug's own is 3 radii, 0.25 s);
    /// each `Heave` reaches and throws `heave` times as far, and pushes
    /// toward a turret within `corral_reach` dish cells of the hit.
    pub shove: f32,
    pub shove_secs: f32,
    pub heave: f32,
    pub corral_reach: f32,
    /// **Pull stops short** (owner 2026-11-16 19:40Z, on the card "Stop it
    /// short of the squad"): a pull's slime lands no nearer than this many
    /// dish cells to the shooter; a hit already that near pulls nothing.
    /// Dragged right onto the squad, pull+plain lost all 8 soldiers in
    /// 10 s (`Reports/gun-shove-2026-11-16/`).
    pub pull_short: f32,
    /// **The Mind bullets** (`Card::Blind` and on, 2026-11-16): their
    /// status's reach in dish cells (x the bullet's area, as the gas's),
    /// how long it lasts, and a spinning walker's curl in degrees a fine
    /// step (`BigParams::spin_curl`).
    /// `set=` keys (`RoundRules::set`) tune them by eye.
    pub mind_r: f32,
    /// **Statuses wear off** (2026-11-18; `BurstRules::mind_rest`): game
    /// seconds after a Mind status ends before the same status takes that
    /// walker again. Without it a turret firing Still kept every walker in
    /// front of it from ever charging, as Mist's sleep did.
    pub mind_rest: f32,
    pub mind_secs: f32,
    pub spin_curl: f32,
    /// **The readers** (`Card::Shatter`, `Detonate`, 2026-11-16): their
    /// reach in dish cells (x the bullet's area). Shatter's covers a gas
    /// hit's (`KitRules::gas_r`, 12); Detonate's is twice that, for the
    /// sickness that has spread from a germ's hit (5). `set=` keys.
    pub read_r: f32,
    pub detonate_r: f32,
    /// **The route family** (`Card::Flare`, 2026-11-17): a flare's alarm a
    /// lay (a blast's is the toolkit's `blast_alarm`, 50, and every shot's
    /// `squad::SHOT_ALARM`, 50) over `flare_r` dish cells (x the bullet's
    /// area), laid again every `flare_every` seconds for `flare_secs`.
    /// `set=` keys.
    pub flare_alarm: f32,
    pub flare_r: f32,
    pub flare_secs: f32,
    pub flare_every: f32,
    /// **A flare sets gas alight** (Direction 11-24, build variety: Flare
    /// "burns where it hits" and Gas is fuel, `BigParams::gas_burn`, yet
    /// the two did nothing together). A flare's first lay lights this
    /// share of the plants within `torch_r` (x the bullet's area): so few
    /// that no plant catches, but a gas cloud over `gas_burn` lights
    /// whatever the share (`BigDish::ignite`, the GPU's `ignite`) and the
    /// fire runs through it. Alone a flare lights nothing, as before. 0:
    /// off. `set=` key.
    pub flare_light: f32,
    /// **The element family** (`Card::Torch`, 2026-11-17): a torch lights
    /// this share (`torch_light`, 1: all) of the cells with fuel within
    /// `torch_r` dish cells (x the bullet's area): a blast's crater (7)
    /// lights 0.12 out to a cell past it, a scorch line 0.4 of its disc.
    /// `set=` keys.
    pub torch_r: f32,
    pub torch_light: f32,
    /// **The dart** (`Card::Dart`, 2026-11-24): its lure mark's seconds
    /// (the lab's darts held a lure 12 s) and how many darts' marks live
    /// at once in a game, the oldest replaced (a lure field is rebuilt
    /// once a game second over every mark, `time_lure_paths`). First
    /// guesses. `set=` keys.
    pub dart_secs: f32,
    pub dart_max: u32,
    /// **Carrion**, the first relic (gun step F, Direction 11-24 09:51Z;
    /// `run::Relic::Carrion`): a soldier's shot that kills
    /// `carrion_kills` walkers or more leaves a lure mark where it hit for
    /// `carrion_secs` (0: off, the default; the relic sets it), at most
    /// `carrion_max` live, the oldest replaced. Slime streams to where its
    /// own died: into the guns of a squad holding a line, onto one being
    /// overrun. First guesses. `set=` keys.
    pub carrion_secs: f32,
    pub carrion_kills: u32,
    pub carrion_max: u32,
    /// **Backdraft**, a relic (`run::Relic::Backdraft`, Direction 11-24
    /// 11:28Z): when a device's fire lights (`cast_device_at`, a Torch in
    /// its cards), the ground the squads trod in the last `backdraft_secs`
    /// (`Game::trodden`) that is at least `backdraft_gap` dish cells from
    /// every living soldier catches too: brush (`device_brush`) and a
    /// light in a disc of `backdraft_r`, the newest `backdraft_max` spots.
    /// It walls off the ground a squad left, which is where the slime
    /// follows it in, and burns a squad that falls back onto it. 0 gap:
    /// off, the default; the relic sets it. First guesses. `set=` keys.
    pub backdraft_gap: f32,
    pub backdraft_r: f32,
    pub backdraft_secs: f32,
    pub backdraft_max: u32,
    /// **A device's fire brings its own brush** (gun step E3, Direction
    /// 11-24 07:01Z: a Torch Grenade at the squad's own feet should burn
    /// it as a Tinder brush does, the owner's Noita rule): a fire a body's
    /// cards light (`Rounds::cast_device_at`) first plants its disc to
    /// this, as `trail_fuel` does, with no `trail_fuel_gap` round the
    /// squad. Why: the trodden firebreak (`Rules::trample_to`) had cut
    /// the grass round a held squad to 0.1, so a Torch Grenade on its own
    /// middle cost 8 soldiers 7 health in 15 s, against 28 untrodden
    /// (llvmpipe, flats, one seed). 0: a device's Torch lights only what
    /// grows. `set=` key.
    pub device_brush: f32,
    /// A gun's budget (`Card::cost`, `fit`, `Rounds::build`): 10 fits
    /// every test loadout the window's H cycles (the dearest, shock, is
    /// 10). A run may grow it (the roguelike thread).
    pub budget: u32,
    /// The toolkit's numbers for the payloads (radii, prices, crater).
    pub kit: KitRules,
}

impl Default for RoundRules {
    fn default() -> Self {
        RoundRules {
            wide: 1.6,
            plain_pop: 0.8,
            plain_wide: 1.25,
            scatter_n: 3,
            scatter_r: 0.6,
            scatter_d: 1.5,
            delay_secs: 3.0,
            thick_n: 40,
            thick_r: 5.0,
            thick_secs: 30.0,
            bomb_r: 2.5,
            blast_hurt: 40.0,
            blast_gap: 2.0,
            blast_margin: 1.0,
            gas_margin: 8.0,
            spray_fire_margin: 3.0,
            own_fire_margin: own_fire_margin_default(),
            bomb_ring: 4.0,
            bomb_secs: 0.7,
            fling_speed: 1.5,
            bomb_crater_r: 2.5,
            bomb_crater_secs: 1.0,
            trail_r: 2.0,
            trail_crater_secs: 4.0,
            trail_bait: 40.0,
            trail_cloud: 0.4,
            trail_fuel: 1.0,
            trail_fuel_gap: 6.0,
            tinder_spark: 0.01,
            smother_calm: 1.0,
            trail_burn: true,
            shove: 2.0,
            shove_secs: 0.25,
            heave: 1.5,
            corral_reach: 40.0,
            pull_short: 6.0,
            mind_r: 8.0,
            mind_secs: 6.0,
            mind_rest: 20.0,
            spin_curl: 35.0,
            read_r: 12.0,
            detonate_r: 24.0,
            flare_alarm: 100.0,
            flare_r: 16.0,
            flare_secs: 3.0,
            flare_every: 0.2,
            flare_light: 1e-6,
            torch_r: 6.0,
            torch_light: 1.0,
            device_brush: 1.0,
            dart_secs: 12.0,
            dart_max: 4,
            carrion_secs: 0.0,
            carrion_kills: 3,
            carrion_max: 6,
            backdraft_gap: 0.0,
            backdraft_r: 4.0,
            backdraft_secs: 90.0,
            backdraft_max: 6,
            budget: 10,
            // The germ round's sick pay a sixth of the toolkit's upkeep
            // (10 against 60; 2026-11-17, the game designer's call, 05:40Z:
            // "retune it now. It's numbers, so it doesn't wait for the
            // balance pass"). At 60 one germ round took 48% of plain C's
            // walkers in 20 s (race world, seed 0, one cast on the Fork lobe
            // at 20 s, walkers at 40 s; 76% in runs that carried the GPU
            // world's middle-seeding bug, fixed in `GpuWorld`'s burst). The
            // planets' spread comes from each tier's `germ_resist` and
            // `germ_upkeep` (the strong planets' sick pay 6 times this, the
            // toolkit's 60): `tiers.rs`, shape C's in `larder_world::shapes`,
            // `Reports/gun-route-2026-11-17/`.
            kit: KitRules { sick_upkeep: 10.0, ..KitRules::default() },
        }
    }
}

impl RoundRules {
    /// The bursts' shared settings (`burst_rules`, the toolkit's) with
    /// the rounds' own: the bomb's fling speed, and the Mind bullets'
    /// length and settings (2026-11-16). Provoke and Still last as long
    /// as the devices' (`KitRules::provoke_secs` 12, `still_secs` 10;
    /// 2026-11-17).
    pub fn burst_rules(&self, fine: f32) -> BurstRules {
        let steps = |secs: f32| (secs * fine).round().clamp(1.0, u16::MAX as f32) as u16;
        BurstRules {
            fling_speed: self.fling_speed,
            mind_steps: steps(self.mind_secs),
            deaf_steps: steps(self.kit.provoke_secs),
            still_steps: steps(self.kit.still_secs),
            mind_rest: (self.mind_rest * fine).round().clamp(0.0, u16::MAX as f32) as u16,
            spin_curl: self.spin_curl.to_radians(),
            ..burst_rules(&self.kit, fine)
        }
    }

    /// A rule by name (`larder-world set=NAME=V`, as `Rules::set`), false
    /// for none: the Mind bullets' and the readers' numbers, to tune by eye.
    pub fn set(&mut self, name: &str, v: f32) -> bool {
        if let Some(n) = match name {
            "dart_max" => Some(&mut self.dart_max),
            "carrion_kills" => Some(&mut self.carrion_kills),
            "carrion_max" => Some(&mut self.carrion_max),
            "backdraft_max" => Some(&mut self.backdraft_max),
            _ => None,
        } {
            *n = v.max(1.0) as u32;
            return true;
        }
        let r = match name {
            "plain_pop" => &mut self.plain_pop,
            "plain_wide" => &mut self.plain_wide,
            "tinder_spark" => &mut self.tinder_spark,
            "smother_calm" => &mut self.smother_calm,
            "mind_r" => &mut self.mind_r,
            "mind_secs" => &mut self.mind_secs,
            "mind_rest" => &mut self.mind_rest,
            "blast_hurt" => &mut self.blast_hurt,
            "blast_gap" => &mut self.blast_gap,
            "blast_margin" => &mut self.blast_margin,
            "gas_margin" => &mut self.gas_margin,
            "spray_fire_margin" => &mut self.spray_fire_margin,
            "own_fire_margin" => &mut self.own_fire_margin,
            "spin_curl" => &mut self.spin_curl,
            "provoke_secs" => &mut self.kit.provoke_secs,
            "still_secs" => &mut self.kit.still_secs,
            "gas_immune" => &mut self.kit.gas_immune,
            "gas_secs" => &mut self.kit.gas_secs,
            "read_r" => &mut self.read_r,
            "detonate_r" => &mut self.detonate_r,
            "flare_alarm" => &mut self.flare_alarm,
            "flare_r" => &mut self.flare_r,
            "flare_secs" => &mut self.flare_secs,
            "flare_every" => &mut self.flare_every,
            "flare_light" => &mut self.flare_light,
            "torch_r" => &mut self.torch_r,
            "torch_light" => &mut self.torch_light,
            "device_brush" => &mut self.device_brush,
            "dart_secs" => &mut self.dart_secs,
            "carrion_secs" => &mut self.carrion_secs,
            "backdraft_gap" => &mut self.backdraft_gap,
            "backdraft_r" => &mut self.backdraft_r,
            "backdraft_secs" => &mut self.backdraft_secs,
            "trail_fuel" => &mut self.trail_fuel,
            "trail_fuel_gap" => &mut self.trail_fuel_gap,
            // The germ round's own contagion (2026-11-17), in its kit so
            // the toolkit's germ dish keeps `KitRules::default`'s
            // (the rounds' upkeep is 10, the toolkit's 60).
            "sick_secs" => &mut self.kit.sick_secs,
            "sick_upkeep" => &mut self.kit.sick_upkeep,
            "sick_catch" => &mut self.kit.sick_catch,
            _ => return false,
        };
        *r = v;
        true
    }
}

/// A payload with what its modifiers and trigger made of it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Cast {
    /// What it casts where it hits: `Card::Plain` (nothing), `Blast`,
    /// `Bomb`, `Gas` or `Germ`, a rolled bullet's by its shell.
    pub payload: Card,
    /// The bullet that carries it: its damage and multipliers (a fixed
    /// card's is its standard bullet).
    pub ammo: Ammo,
    pub wide: u32,
    pub scatter: bool,
    pub quiet: bool,
    pub trigger: Option<Card>,
    /// The cast its bullet carries and lets out (`Card::Trigger`,
    /// `Card::Expire`): its index in the round's casts. A carried cast is
    /// fired only by its carrier, not in the gun's own turn (`cycle`).
    pub child: Option<u8>,
    /// Its bullet lets the child out where it stops without a hit too
    /// (`Card::Expire`).
    pub expire: bool,
    /// `Heave` cards on it, and the way its shove pushes (`Card::Pull`
    /// or `Card::Pull`; None: away from the gun). Any of them gives the
    /// bullet a shove (`Rounds::shove`).
    pub heave: u8,
    pub herd: Option<Card>,
    /// The cast fired beside it in the same shot (`Card::Multicast`): its
    /// index in the round's casts. Like a carried cast it leaves the gun's
    /// own turn (`cycle`); every shot of this cast fires it too.
    pub with: Option<u8>,
}

/// Most carriers in a chain: a carried cast may carry one more, and a
/// third carrier's cast is fired in turn instead (the technical lead's caps
/// in the plan: depth 2).
pub const CARRY_DEPTH: usize = 2;

/// A split piece's cast (`Bullet::cast`, `Shot::cast`): its parent's,
/// with this bit set. A piece casts only a status its parent's payload
/// lays (`spreads`), its burst `split_r` times as wide; every other
/// payload it leaves behind, as all of them did until 2026-11-24.
pub const PIECE: u8 = 0x80;

/// The payloads a split piece carries on (`PIECE`): the ones that leave a
/// state in the slime, sleep, sickness or a Mind (Direction 11-24, build
/// variety: Split and a status bullet did nothing together, the pieces
/// were plain). Kills, throws and fire stay with the bullet that split,
/// so Split and Blast is no stronger than before.
pub fn spreads(payload: Card) -> bool {
    matches!(payload, Card::Gas | Card::Germ | Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still)
}

/// The angle between the bullets a multicast shot fires side by side
/// (`Card::Multicast`), radians: about a cell apart at 12 cells, so each
/// finds its own slime and the eye sees two shots.
pub const VOLLEY_FAN: f32 = 0.08;

/// The round's casts, left to right. Modifiers and triggers apply to the
/// next payload; a second trigger before it replaces the first.
///
/// A `Trigger` or `Expire` makes its cast carry the next one (`Cast::child`),
/// up to `CARRY_DEPTH` deep; a carrier with no cast after it carries none.
/// A `Multicast` makes its cast fire the next one not yet taken beside it
/// (`Cast::with`), each copy one more; links of both kinds count toward
/// the same depth.
/// The turrets' casts (`Game::turret_deck`), left to right; none without
/// a deck, so plain turrets cast nothing.
pub fn turret_casts<W: World>(g: &Game<W>) -> Vec<Cast> {
    g.turret_deck.map(|d| casts(&d.cards())).unwrap_or_default()
}

/// Turret `b`'s casts: its own cards (`Building::deck`, 2026-11-19), else
/// the turrets' deck (`Game::turret_cards`).
pub fn turret_casts_of<W: World>(g: &Game<W>, b: Option<usize>) -> Vec<Cast> {
    g.turret_cards(b).map(|d| casts(&d.cards())).unwrap_or_default()
}

/// Turret `b` fires cards of its own, not the turrets' deck.
fn own_deck<W: World>(g: &Game<W>, b: Option<usize>) -> bool {
    b.and_then(|b| g.buildings.get(b)).is_some_and(|b| b.deck.is_some())
}

pub fn casts(round: &[Card]) -> Vec<Cast> {
    let mut out: Vec<Cast> = Vec::new();
    let (mut wide, mut scatter, mut quiet, mut trigger, mut carry) = (0, false, false, None, None);
    let (mut heave, mut herd, mut multi) = (0, None, 0u8);
    let mut multis: Vec<u8> = Vec::new();
    for &c in round.iter().take(MAX_SLOTS) {
        match c {
            Card::Wide => wide += 1,
            Card::Scatter => scatter = true,
            Card::Quiet => quiet = true,
            Card::Delay | Card::Thick => trigger = Some(c),
            Card::Trigger | Card::Expire => carry = Some(c == Card::Expire || carry == Some(true)),
            Card::Heave => heave += 1,
            Card::Pull => herd = Some(c),
            Card::Multicast => multi += 1,
            // Flight cards ride on every bullet, not on a cast (`flight`).
            Card::Pierce | Card::Split | Card::Scorch | Card::Bait | Card::Mist | Card::Range | Card::Rate | Card::Smother | Card::Thrift | Card::Seek | Card::Tinder => {}
            Card::Plain | Card::Ammo(_) | Card::Blast | Card::Bomb | Card::Gas | Card::Germ | Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still | Card::Shatter | Card::Detonate | Card::Flare | Card::Dart | Card::Torch => {
                let ammo = c.ammo().unwrap_or_default();
                out.push(Cast { payload: ammo.shell.card(), ammo, wide, scatter, quiet, trigger, child: None, expire: carry == Some(true), heave, herd, with: None });
                multis.push(multi);
                // Marks a carrier for now: linked below.
                if carry.is_some() {
                    out.last_mut().unwrap().child = Some(u8::MAX);
                }
                (wide, scatter, quiet, trigger, carry) = (0, false, false, None, None);
                (heave, herd, multi) = (0, None, 0);
            }
        }
    }
    // Modifiers and a Delay or Thick with no payload after them work on
    // the gun's plain bullet (balance review, 2026-11-20): a cast of
    // `Card::Plain` takes them, so a lone Wide or Scatter bought in the
    // first shop changes the rifle's shots (exit test 5) instead of doing
    // nothing. Carriers and Multicast still need a cast after them: a
    // plain one would carry nothing.
    if wide > 0 || scatter || quiet || trigger.is_some() || heave > 0 || herd.is_some() {
        let ammo = Card::Plain.ammo().unwrap_or_default();
        out.push(Cast { payload: ammo.shell.card(), ammo, wide, scatter, quiet, trigger, child: None, expire: false, heave, herd, with: None });
        multis.push(multi);
        if carry.is_some() {
            out.last_mut().unwrap().child = Some(u8::MAX);
        }
    }
    // Each carrier takes the cast after it, and each multicast the next
    // cast not yet taken (one more a copy, each fired beside the last),
    // unless that would make a chain deeper than `CARRY_DEPTH`.
    let mut depth = vec![0usize; out.len()];
    let mut taken = vec![false; out.len()];
    for i in 0..out.len() {
        if out[i].child.is_some() {
            if i + 1 < out.len() && !taken[i + 1] && depth[i] < CARRY_DEPTH {
                out[i].child = Some((i + 1) as u8);
                depth[i + 1] = depth[i] + 1;
                taken[i + 1] = true;
            } else {
                (out[i].child, out[i].expire) = (None, false);
            }
        }
        let mut at = i;
        for _ in 0..multis[i] {
            let Some(j) = (i + 1..out.len()).find(|&j| !taken[j]) else { break };
            if depth[at] >= CARRY_DEPTH {
                break;
            }
            out[at].with = Some(j as u8);
            depth[j] = depth[at] + 1;
            taken[j] = true;
            at = j;
        }
    }
    out
}

/// Which shot a card of the gun's row joins, for the shop's fused shots
/// (the owner's pick, 2026-11-24 15:51Z: "B is best"; options page
/// `Reports/card-links-2026-11-24/`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Shot `n` of the gun's turn, counted from 0: a bullet, the cards
    /// before it that change it, and the casts it carries or fires beside
    /// it (`Cast::child`, `Cast::with`).
    Fired(u8),
    /// A flight card: it rides on every bullet (`flight`).
    Every,
    /// A carrier, multicast or thrift with no bullet after it, or a card
    /// past the gun's last slot: it does nothing.
    Idle,
}

/// Each card's shot (`Shot`) as `casts` groups `round`, and the shot of
/// the gun's own plain bullet when leftover cards put one on the end
/// (a lone Wide's), which no card in the row stands for.
pub fn shots(round: &[Card]) -> (Vec<Shot>, Option<u8>) {
    let cs = casts(round);
    // Each cast's first cast: a carried or fired-beside cast joins its
    // carrier's shot (links only point later, `casts`).
    let mut root: Vec<usize> = (0..cs.len()).collect();
    for i in 0..cs.len() {
        for j in [cs[i].child, cs[i].with].into_iter().flatten().map(usize::from) {
            if j > i && j < cs.len() {
                root[j] = root[i];
            }
        }
    }
    let mut number = vec![0u8; cs.len()];
    let mut n = 0u8;
    for i in 0..cs.len() {
        if root[i] == i {
            number[i] = n;
            n = n.saturating_add(1);
        } else {
            number[i] = number[root[i]];
        }
    }
    // The cards to casts, as `casts` walks them.
    let mut out = vec![Shot::Idle; round.len()];
    let mut waiting: Vec<usize> = Vec::new();
    let mut k = 0usize;
    for (i, &c) in round.iter().enumerate().take(MAX_SLOTS) {
        match c.kind() {
            Kind::Flight => out[i] = Shot::Every,
            Kind::Payload => {
                for &w in waiting.iter().chain([&i]) {
                    out[w] = number.get(k).map_or(Shot::Idle, |&x| Shot::Fired(x));
                    // A carrier or multicast whose bullet has nothing to
                    // carry or fire beside it does nothing (`casts`).
                    let linked = cs.get(k).is_some_and(|c| match round[w] {
                        Card::Trigger | Card::Expire => c.child.is_some(),
                        Card::Multicast => c.with.is_some(),
                        _ => true,
                    });
                    if !linked {
                        out[w] = Shot::Idle;
                    }
                }
                waiting.clear();
                k += 1;
            }
            Kind::Modifier | Kind::Trigger => waiting.push(i),
        }
    }
    // Leftovers: those that change a bullet go on the plain one when
    // `casts` added it; carriers, multicasts and thrifts do nothing.
    let plain = (k < cs.len()).then(|| number[k]);
    for w in waiting {
        let takes = !matches!(round[w], Card::Trigger | Card::Expire | Card::Multicast | Card::Thrift);
        if let (true, Some(p)) = (takes, plain) {
            out[w] = Shot::Fired(p);
        }
    }
    (out, plain)
}

/// The casts one shot of cast `i` fires (indices in `casts`): `i` and the
/// casts beside it (`Cast::with`), in order.
pub fn volley(casts: &[Cast], i: usize) -> Vec<usize> {
    let mut v = vec![i];
    while let Some(j) = casts.get(*v.last().unwrap()).and_then(|c| c.with) {
        if v.contains(&(j as usize)) {
            break;
        }
        v.push(j as usize);
    }
    v
}

/// The casts a gun fires in its own turn, left to right, as cast ids (1 +
/// the index in `casts`): every cast no other carries.
pub fn cycle(casts: &[Cast]) -> Vec<u8> {
    let carried: Vec<u8> = casts.iter().flat_map(|c| c.child.into_iter().chain(c.with)).collect();
    (0..casts.len() as u8).filter(|i| !carried.contains(i)).map(|i| i + 1).collect()
}

/// The round's flight cards as every soldier bullet carries them: each
/// `pierce` one more slime hit flown through, each `split` one more
/// generation of pieces; and its casts, one a payload, which its shots
/// carry in turn.
pub fn flight(round: &[Card]) -> BulletMods {
    let cards = || round.iter().take(MAX_SLOTS);
    let n = |k: Card| cards().filter(|&&c| c == k).count() as u8;
    let all = casts(round);
    let mut m = BulletMods { pierce: n(Card::Pierce), split: n(Card::Split), reach: n(Card::Range), rate: n(Card::Rate), seek: n(Card::Seek), ..BulletMods::default() };
    for (i, c) in all.iter().enumerate() {
        m.ammo[i] = c.ammo;
        m.child[i] = c.child.map_or(0, |j| j + 1);
        m.expire[i] = c.expire;
        m.with[i] = c.with.map_or(0, |j| j + 1);
    }
    let turn = cycle(&all);
    m.casts = turn.len() as u8;
    m.cycle[..turn.len()].copy_from_slice(&turn);
    m
}

/// The round's trail cards as every soldier bullet lays them: copies of
/// `Scorch`, `Bait`, `Mist`, `Smother` and `Tinder`.
pub fn trails(round: &[Card]) -> [u8; TRAILS] {
    let n = |k: Card| round.iter().take(MAX_SLOTS).filter(|&&c| c == k).count() as u8;
    [n(Card::Scorch), n(Card::Bait), n(Card::Mist), n(Card::Smother), n(Card::Tinder)]
}

/// The trail cards (`trails`).
pub const TRAILS: usize = 5;

/// The bursts a trail lays along one bullet leg from `from` to `to` (fine
/// cells): a disc every `trail_r` from the leg's start, each with every
/// trail the round has. None without trail cards. `smell` is a soldier's
/// frame of food scent (`Rules::smell` x the world's `food_deposit` x
/// `frame_ticks`), the bait's unit. Tinder's fuel is laid before a
/// scorch's burn on the same disc lights it (`squad::burst`).
pub fn trail_bursts(n: [u8; TRAILS], from: (f32, f32), to: (f32, f32), r: &RoundRules, scale: f32, fine: f32, smell: f32) -> Vec<Burst> {
    if n == [0; TRAILS] {
        return Vec::new();
    }
    let (a, b) = ((from.0 / scale, from.1 / scale), (to.0 / scale, to.1 / scale));
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let gap = r.trail_r.max(0.25);
    let discs = (len / gap).ceil().max(1.0) as usize;
    let f = |c: u8| (c as f32).sqrt();
    let rr = r.trail_r * f(n.into_iter().max().unwrap_or(0));
    let crater = if n[0] > 0 { (r.trail_crater_secs * fine).round().clamp(0.0, u16::MAX as f32) as u16 } else { 0 };
    let bait = r.trail_bait * smell * n[1] as f32;
    let cloud = r.trail_cloud * n[2] as f32;
    let fuel = if n[4] > 0 { r.trail_fuel } else { 0.0 };
    // **Smother calms its line** (2026-11-22, Direction's call on exit
    // test 5): the walkers on it take the Still status (no charge, no
    // eating, `big::MIND_STILL`) as well as losing the scent. The scent
    // wipe alone is not drawn: in the gun lab's arena on planet 1 a lone
    // Smother killed 89 fewer than no card and on planet 2 827 fewer with
    // 3 seeds of 4 hurt less, but nothing on screen said why.
    let mind = if n[3] > 0 { big::MIND_STILL as u8 } else { 0 };
    (1..=discs)
        .map(|j| {
            let t = (j as f32 * gap / len.max(1e-6)).min(1.0);
            let at = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            Burst { at, r: rr, burn: n[0] > 0 && r.trail_burn, crater, crater_r: if crater > 0 { r.trail_r * f(n[0]) } else { 0.0 }, bait, smother: n[3] > 0, mind, cloud, fuel, ..Burst::default() }
        })
        .collect()
}

/// Whether a Tinder bullet that hit slime at `at` (fine cells) sparks
/// (`RoundRules::tinder_spark`, the share that do): by the hit's place, so
/// both engines and a replay pick the same bullets.
pub fn spark(at: (f32, f32), share: f32) -> bool {
    let h = (at.0.to_bits() ^ at.1.to_bits().rotate_left(16)).wrapping_mul(0x9E37_79B1);
    ((h >> 16) as f32 / 65_536.0) < share
}

/// Tinder's brush kept clear of the squad (`RoundRules::trail_fuel_gap`):
/// a disc within `gap` dish cells of any of `soldiers` (dish cells) lays no
/// fuel, and a disc left with nothing to do is dropped.
pub fn keep_clear(discs: &mut Vec<Burst>, soldiers: &[(f32, f32)], gap: f32) {
    for b in discs.iter_mut() {
        if b.fuel > 0.0 && soldiers.iter().any(|&(x, y)| (x - b.at.0).hypot(y - b.at.1) < gap) {
            b.fuel = 0.0;
        }
    }
    discs.retain(|b| b.burn || b.crater > 0 || b.bait > 0.0 || b.smother || b.cloud > 0.0 || b.fuel > 0.0);
}

/// Whether a plain cast pops (`RoundRules::plain_pop`): only with a Wide,
/// a Scatter, a Delay or a Thick on it.
fn plain_pops(c: &Cast) -> bool {
    c.payload == Card::Plain && (c.wide > 0 || c.scatter || c.trigger.is_some())
}

/// The plain bullet's pop at `at` (fine cells) for a shot that struck
/// `strike` fine cells (`RoundRules::plain_pop`): a kill and nothing else,
/// no crater and no alarm past every shot's own. None without a modifier.
pub fn plain_bursts(c: &Cast, at: (f32, f32), strike: f32, r: &RoundRules, scale: f32) -> Vec<Burst> {
    if !plain_pops(c) {
        return Vec::new();
    }
    let share = if c.wide > 0 { r.plain_wide.powi(c.wide as i32) } else { r.plain_pop };
    let at = (at.0 / scale, at.1 / scale);
    let one = Burst { at, r: strike / scale * share, kill: true, ..Burst::default() };
    scatter(c, one, at, r)
}

/// The bursts one cast makes at `at` (fine cells); `scale` fine cells a
/// dish cell and `fine` fine steps a game second.
pub fn bursts(c: &Cast, at: (f32, f32), r: &RoundRules, scale: f32, fine: f32) -> Vec<Burst> {
    // The plain bullet's kill is the shot's strike (`turn.rs`); its pop,
    // with a modifier on it, is `plain_bursts`.
    if c.payload == Card::Plain {
        return Vec::new();
    }
    let k = &r.kit;
    // Wide, the bullet's damage (`Ammo::reach`: area as damage), and its
    // set's share (a buckshot pellet's, `bullets::Shape::r`).
    let f = r.wide.powi(c.wide as i32) * c.ammo.reach() * c.ammo.set.shape().r;
    let steps = |secs: f32| (secs * fine).round().clamp(0.0, u16::MAX as f32) as u16;
    let at = (at.0 / scale, at.1 / scale);
    let alarm = if c.quiet { 0.0 } else { k.blast_alarm };
    let none = Burst { at, r: 0.0, kill: false, burn: false, alarm: 0.0, alarm_r: 0.0, crater: 0, crater_r: 0.0, unlit: false, gas: 0, germ: false, bait: 0.0, smother: false, fling: 0.0, fling_steps: 0, push: None, cloud: 0.0, mind: 0, read: 0, light: 0.0, fuel: 0.0, sight: 0.0 };
    let mind = |m: u32| Burst { r: r.mind_r * f, mind: m as u8, ..none };
    let one = match c.payload {
        // A crater lasts as the bullet's roll (`Ammo::lasts`, gun step F).
        Card::Blast => Burst { r: k.blast_r * f, kill: true, alarm, alarm_r: 2.0 * k.blast_r * f, crater: steps(k.crater_secs * c.ammo.lasts()), crater_r: k.crater_r * f, ..none },
        Card::Bomb => {
            let br = r.bomb_r * f;
            Burst { r: br, kill: true, alarm, alarm_r: 2.0 * br, crater: steps(r.bomb_crater_secs * c.ammo.lasts()), crater_r: r.bomb_crater_r * f, fling: br * r.bomb_ring, fling_steps: steps(r.bomb_secs).max(1), ..none }
        }
        Card::Gas => Burst { r: k.gas_r * f, gas: steps(k.gas_secs), ..none },
        Card::Germ => Burst { r: k.germ_r * f, germ: true, ..none },
        Card::Blind => mind(big::MIND_BLIND),
        Card::Sour => mind(big::MIND_SOUR),
        Card::Spin => mind(big::MIND_SPIN),
        Card::Provoke => mind(big::MIND_DEAF),
        Card::Still => mind(big::MIND_STILL),
        Card::Shatter => Burst { r: r.read_r * f, read: big::READ_SLEEP, ..none },
        Card::Detonate => Burst { r: r.detonate_r * f, read: big::READ_SICK, ..none },
        // No kill (`r` 0): the alarm alone, unless Quiet took it.
        Card::Flare => Burst { alarm: if c.quiet { 0.0 } else { r.flare_alarm }, alarm_r: r.flare_r * f, r: if r.flare_light > 0.0 { r.torch_r * f } else { 0.0 }, light: r.flare_light, ..none },
        // No kill and no alarm: the fire alone.
        Card::Torch => Burst { r: r.torch_r * f, light: r.torch_light, ..none },
        _ => return Vec::new(),
    };
    scatter(c, one, at, r)
}

/// One burst as a cast lays it: alone, or a Scatter's ring of smaller ones
/// round it.
fn scatter(c: &Cast, one: Burst, at: (f32, f32), r: &RoundRules) -> Vec<Burst> {
    if !c.scatter {
        return vec![one];
    }
    let n = r.scatter_n.max(1);
    let d = one.r * r.scatter_d;
    (0..n)
        .map(|j| {
            let a = j as f32 * std::f32::consts::TAU / n as f32;
            let q = r.scatter_r;
            Burst { at: (at.0 + d * a.cos(), at.1 + d * a.sin()), r: one.r * q, alarm_r: one.alarm_r * q, crater_r: one.crater_r * q, fling: one.fling * q, ..one }
        })
        .collect()
}

/// The bursts' shared settings from the toolkit's rules, as `Kit` makes
/// them; `fine` fine steps a game second. The rounds' own `Bomb` adds the
/// fling's speed (`Rounds::fire`).
pub fn burst_rules(k: &KitRules, fine: f32) -> BurstRules {
    let sick_steps = (k.sick_secs * fine).round().max(1.0) as u16;
    let (gas_keep, gas_linger) = k.gas_cloud(fine);
    BurstRules {
        alarm_keep: k.alarm_keep,
        gas_death: k.gas_death,
        gas_keep,
        gas_dose: k.gas_dose,
        gas_sleep: k.gas_sleep,
        gas_linger,
        sick_steps,
        immune_steps: (k.immune_secs * fine).round().min(u16::MAX as f32 - sick_steps as f32) as u16,
        gas_immune: (k.gas_immune * fine).round().clamp(0.0, u16::MAX as f32) as u16,
        sick_upkeep: k.sick_upkeep,
        sick_catch: k.sick_catch,
        sick_deposit: k.sick_deposit,
        sick_keep: k.sick_keep,
        fling_speed: 0.0,
        mind_steps: 0,
        spin_curl: 0.0,
        deaf_steps: 0,
        still_steps: 0,
        mind_rest: 0,
    }
}

/// Whether a world can cast this payload.
fn castable<W: World>(w: &W, p: Card) -> bool {
    match p {
        Card::Gas => w.has_gas(),
        Card::Germ => w.has_germ(),
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
struct Pending {
    cast: Cast,
    at: (f32, f32),
    /// The heading of the bullet that lodged it (a bomb throws away
    /// from the gun, `Rounds::fire`).
    dir: (f32, f32),
    /// Tick it goes off by (Delay) or gives up waiting and goes off (Thick).
    due: u64,
    /// A turret's: its kills are the turrets' (`Game::turret_killed`).
    turret: bool,
    /// Fired on its own (`Rounds::auto`).
    auto: bool,
    /// The shot's strike, fine cells (a plain pop's size, `plain_bursts`).
    strike: f32,
    /// A Trigger or Expire let it out (`Rounds::carried`).
    carried: bool,
    /// Whose, and its slot (`Rounds::pop_by`).
    #[serde(default)]
    by: PopBy,
    #[serde(default)]
    slot: u8,
}

/// A burning flare (`Card::Flare`, 2026-11-17): its alarm burst, the tick
/// it lays it again and the tick it goes out.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
struct Burn {
    burst: Burst,
    next: u64,
    out: u64,
}

/// Who let a pop out (the gun range review's E, the owner's pick
/// 2026-12-02 01:30Z): a squad's soldier, a turret or sprayer, or a
/// device. Before, the fight tally gave a payload's bursts to the first
/// squad slot casting it, turrets' and devices' too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum PopBy {
    /// Not known: a staged cast (`cast_at`), or a pop saved before.
    #[default]
    Unknown,
    /// A soldier of squad `0`.
    Squad(u8),
    Turret,
    Device,
}

/// One burst as the window or a page draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Pop {
    pub burst: Burst,
    /// A bomb's throw as its own burst, centred back toward the gun
    /// (`Rounds::fire`, 2026-11-16); `burst` is then its kill and crater
    /// alone. None: `burst` was the whole of it.
    pub throw: Option<Burst>,
    pub payload: Card,
    pub tick: u64,
    pub killed: usize,
    pub flung: usize,
    /// A Trigger or Expire carried it and let it out (`Cast::child`): its
    /// kills are a Carried charge's (`larder_world::combos`).
    pub carried: bool,
    /// Who let it out, and the cast slot (1 on; 0 none) of the bullet
    /// that carried it.
    #[serde(default)]
    pub by: PopBy,
    #[serde(default)]
    pub slot: u8,
}

/// The army's rounds: one loadout for every squad without its own cards
/// (the game designer: loadouts per squad, set at the larder or between
/// missions, not per soldier mid-fight), and what was cast. Which cast a
/// shot carries is game state (`Soldier::next`, `Bullet::cast`).
#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Rounds {
    pub rules: RoundRules,
    pub round: Vec<Card>,
    casts: Vec<Cast>,
    pending: Vec<Pending>,
    /// Flares still burning (`Card::Flare`), at most `PENDING_MAX`.
    burning: Vec<Burn>,
    /// Casts by payload (blast, gas, germ, bomb, the Mind bullets
    /// together and the readers together, since 2026-11-16, the flare and
    /// the torch, 11-17), walkers killed by rounds, walkers flung by bombs,
    /// and casts dropped at `PENDING_MAX` (lodged casts and burning flares
    /// each).
    pub cast: [u32; 8],
    pub killed: usize,
    pub flung: usize,
    pub dropped: u32,
    /// Casts skipped because this world has no gas or germ yet.
    pub unsupported: u32,
    /// Trail bursts laid (`trail_bursts`), all kinds.
    pub trailed: u32,
    /// Walkers the `Scorch` trail burned (in `killed` too).
    pub burned: usize,
    /// Slug shoves (`bullets::Shape::shove`) and the walkers they threw
    /// (in `flung` too).
    pub shoves: u32,
    pub shoved: usize,
    /// Of `shoves`, those that pushed one way (`Card::Heave`, `Pull`).
    pub pushes: u32,
    /// Pulls that hit within `RoundRules::pull_short` of the shooter (and a
    /// reach) and so pulled nothing.
    pub short: u32,
    /// Walkers put to sleep by rounds' gas (`squad::BurstOut::gassed`).
    pub gassed: usize,
    /// Soldiers a blast hurt, and of them those it killed
    /// (`RoundRules::blast_hurt`).
    pub blast_hits: u32,
    pub blast_kills: u32,
    /// The tick before which each soldier cannot be hurt by a blast again
    /// (`RoundRules::blast_gap`).
    blast_safe: Vec<u64>,
    /// Payloads held because they would have reached the squad
    /// (`RoundRules::blast_margin`).
    pub held_own: u32,
    /// Torch lights laid without fire, too near the squad
    /// (`RoundRules::own_fire_margin`).
    #[serde(default)]
    pub unlit_own: u32,
    /// The cast going off now was fired on its own (not a squad's aimed
    /// volley), so `fire` keeps its dangers off the squad.
    auto: bool,
    /// The strike of the shot whose cast goes off now, fine cells (a
    /// plain pop's size, `plain_bursts`).
    strike: f32,
    /// The payloads gone off lately, oldest first (`POPS_MOST`).
    pub pops: Vec<Pop>,
    /// Pops dropped from the front of `pops`: the round's pop `n` is
    /// `pops[n - pops_gone]` (`pops_since`).
    pub pops_gone: u64,
    /// This step's payload and shove bursts, run as one batch at its end
    /// (`World::bursts`; `Rounds::flush`), with what each counts for.
    queued: Vec<(Burst, BurstRules, Due)>,
    /// Of `queued`, those a turret's cast laid (`Game::turret_killed`).
    queued_turret: Vec<bool>,
    /// The casts going off now are a turret's (`after_step`), so `fire`
    /// marks their bursts in `queued_turret`.
    by_turret: bool,
    /// The cast going off now was let out by a Trigger or Expire
    /// (`Cast::child`), so its pops count to a Carried charge.
    carried: bool,
    /// Who the cast going off now is (`Pop::by`) and its slot.
    #[serde(default)]
    pop_by: PopBy,
    #[serde(default)]
    pop_slot: u8,
    /// Walkers the devices' casts killed (`PopBy::Device`), of `killed`:
    /// the fight tally's Device cause with the kit's own bangs.
    #[serde(default)]
    pub device_killed: usize,
    /// The casts going off now are a device's (`cast_device_at`): each
    /// fire they light brings this much brush (`RoundRules::device_brush`).
    brush: f32,
    /// The cast going off now is a split piece's (`PIECE`): its bursts
    /// this many times as wide (`Rules::split_r`).
    piece: Option<f32>,
    /// Statuses split pieces carried on (`PIECE`, `spreads`).
    pub pieces: u32,
    /// The live darts' lure marks (`Card::Dart`), oldest first: where
    /// (fine cells) and the tick each ends.
    darts: Vec<((f32, f32), u64)>,
    /// Darts thrown (each also in `cast`'s route slot).
    pub darted: u32,
    /// Carrion's live marks (as `darts`) and the marks it has laid.
    carrion: Vec<((f32, f32), u64)>,
    pub carrioned: u32,
    /// Trodden spots Backdraft lit (`backdraft`).
    pub backdrafts: u32,
    /// Spots sprayers' sweeps laid (`spray`).
    pub sprayed: u32,
    /// Casting a sprayer's sweep now (`spray`): its fire holds off its own
    /// squad (`RoundRules::spray_fire_margin`).
    spraying: bool,
    /// Batches run (`flush`) and the bursts in them.
    pub batches: u32,
    pub batched: u32,
}

/// What a queued burst's counts go to: its pop (`Rounds::pops`), or a
/// shove.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
enum Due {
    Pop(usize),
    Shove,
    /// A burning flare's lay again: it kills nothing, so counts nothing.
    Burn,
}

/// Field notes (`larder_world::combos`): a trail's discs (dish cells,
/// `scale` fine cells each) as the combos see them: Tinder's brush and
/// Mist's gas first, then the lights on them (a Scorch trail's burn;
/// Tinder's own spark lights only gas).
fn note_discs<W: World>(g: &mut Game<W>, discs: &[Burst], s: f32) {
    let (t, tps) = (g.world.ticks(), g.rules.tps as f32);
    for b in discs {
        let at = (b.at.0 * s, b.at.1 * s);
        if b.fuel > 0.0 {
            g.combos.brush(at, b.r * s, t);
        }
        if b.cloud > 0.0 {
            g.combos.gas(at, b.r * s, t);
        }
    }
    for b in discs.iter().filter(|b| b.burn || b.light > 0.0) {
        let kind = if b.burn { combos::Light::Fire } else { combos::Light::Spark };
        g.combos.lit((b.at.0 * s, b.at.1 * s), b.r * s, kind, t, tps);
    }
}

/// A payload's place in `Rounds::cast`; plain bullets are not counted.
fn slot(p: Card) -> Option<usize> {
    match p {
        Card::Blast => Some(0),
        Card::Gas => Some(1),
        Card::Germ => Some(2),
        Card::Bomb => Some(3),
        Card::Blind | Card::Sour | Card::Spin | Card::Provoke | Card::Still => Some(4),
        Card::Shatter | Card::Detonate => Some(5),
        Card::Flare | Card::Dart => Some(6),
        Card::Torch => Some(7),
        _ => None,
    }
}

impl Rounds {
    /// A gun with these cards, unchecked (the window's test loadouts).
    pub fn new(round: Vec<Card>, rules: RoundRules) -> Self {
        let casts = casts(&round);
        Rounds { rules, round, casts, ..Default::default() }
    }

    /// The army's round changed mid-planet (the loadout panel): its cards
    /// and budget, keeping what is live (casts lodged or on a fuse, flares
    /// burning, the counts). A new `Rounds` dropped them (review,
    /// 2026-11-20).
    pub fn set_round(&mut self, round: Vec<Card>, budget: u32) {
        self.casts = casts(&round);
        self.round = round;
        self.rules.budget = budget;
    }

    /// A gun with these cards if they fit `rules.budget` (`fit`): how a
    /// run equips the cards a player owns.
    pub fn build(round: Vec<Card>, rules: RoundRules) -> Result<Self, Over> {
        fit(round, rules.budget).map(|r| Rounds::new(r, rules))
    }

    /// Puts the round's flight cards and its count of casts on the game's
    /// soldier bullets (also done by every `after_step`, so a game rounds
    /// join late still flies them from the next shot).
    pub fn arm<W: World>(&self, g: &mut Game<W>) {
        g.bullet_mods = flight(&self.round);
    }

    /// Flares burning: where (dish cells), their reach (dish cells) and
    /// the ticks left.
    pub fn burning(&self, now: u64) -> impl Iterator<Item = ((f32, f32), f32, u64)> + '_ {
        self.burning.iter().map(move |b| (b.burst.at, b.burst.alarm_r, b.out.saturating_sub(now)))
    }

    /// Each burning flare lays its alarm again when it is due
    /// (`RoundRules::flare_every`), into this step's batch, and goes out
    /// at its end (`flare_secs`).
    fn burn<W: World>(&mut self, g: &mut Game<W>) {
        if self.burning.is_empty() {
            return;
        }
        let t = g.world.ticks();
        let every = ((self.rules.flare_every * g.rules.tps as f32).round() as u64).max(1);
        let k = self.rules.burst_rules(g.rules.tps as f32 * g.world.fine_steps() as f32);
        let mut lays = Vec::new();
        self.burning.retain_mut(|b| {
            if t >= b.out {
                return false;
            }
            if t >= b.next {
                lays.push(b.burst);
                b.next += every;
            }
            true
        });
        for b in lays {
            self.queued.push((b, k, Due::Burn));
            self.queued_turret.push(false);
        }
    }

    /// Lodged casts waiting.
    pub fn waiting(&self) -> usize {
        self.pending.len()
    }

    /// The round's casts, left to right.
    pub fn casts(&self) -> &[Cast] {
        &self.casts
    }

    /// The cards squad `q` fires: its own (`Squad::deck`, `Cmd::Load`) or
    /// the army's round.
    pub fn cards_of<W: World>(&self, g: &Game<W>, q: usize) -> Vec<Card> {
        match g.squads.get(q).and_then(|s| s.deck) {
            Some(d) => d.cards(),
            None => self.round.clone(),
        }
    }

    /// Squad `q`'s casts, left to right (`casts` of `cards_of`).
    /// The turrets' are `turret_casts`.
    pub fn casts_of<W: World>(&self, g: &Game<W>, q: usize) -> Vec<Cast> {
        match g.squads.get(q).and_then(|s| s.deck) {
            Some(d) => casts(&d.cards()),
            None => self.casts.clone(),
        }
    }

    /// The cast a shot of squad `q`'s carries (`Shot::cast`,
    /// `Bullet::cast`; 0 plain): its `cast - 1`th, None if plain or past
    /// the end (its cards changed in flight).
    pub fn cast_of<W: World>(&self, g: &Game<W>, q: usize, cast: u8) -> Option<Cast> {
        let i = ((cast & !PIECE) as usize).checked_sub(1)?;
        match g.squads.get(q).and_then(|s| s.deck) {
            Some(d) => casts(&d.cards()).get(i).copied(),
            None => self.casts.get(i).copied(),
        }
    }

    /// The index (into its squad's `casts_of`) of the cast soldier `k`'s
    /// next shot carries; None when its squad's cards have no payload.
    pub fn next<W: World>(&self, g: &Game<W>, k: usize) -> Option<usize> {
        let s = g.soldiers.get(k)?;
        let m = g.mods(s.squad as usize);
        let n = m.casts as usize;
        (n > 0).then(|| m.cycle[s.next as usize % n] as usize - 1)
    }

    /// Pops the round has had, the dropped ones included.
    pub fn pops_made(&self) -> u64 {
        self.pops_gone + self.pops.len() as u64
    }

    /// The round's pops from its `n`th on, those still kept.
    pub fn pops_since(&self, n: u64) -> &[Pop] {
        let i = n.saturating_sub(self.pops_gone).min(self.pops.len() as u64);
        &self.pops[i as usize..]
    }

    /// Past `POPS_MOST` pops, the oldest go.
    fn trim_pops(&mut self) {
        if self.pops.len() > POPS_MOST {
            let gone = self.pops.len() - POPS_MOST / 2;
            self.pops.drain(..gone);
            self.pops_gone += gone as u64;
        }
    }

    /// Lodged casts: what, where (fine cells), and the tick each goes off
    /// by.
    pub fn lodged(&self) -> impl Iterator<Item = (Cast, (f32, f32), u64)> + '_ {
        self.pending.iter().map(|p| (p.cast, p.at, p.due))
    }

    /// After each `Game::step`: each soldier's bullet that hit slime this
    /// step casts the cast it carries (`Shot::cast`, its squad's cards),
    /// and lodged casts that are due go off. A split piece casts only
    /// its parent's status, smaller (`PIECE`).
    pub fn after_step<W: World>(&mut self, g: &mut Game<W>) {
        // Before any pop of this step: `queued` holds their places.
        self.trim_pops();
        // Field notes (`larder_world::combos`): the step's fire kills to a
        // lit fuse or firedamp, and its bullets' kills to the zones a
        // Heave, Pull or Dart opened.
        {
            let t = g.world.ticks();
            let fk = g.fire_killed;
            g.combos.fire(fk, t);
            let kills: Vec<((f32, f32), u32, bool)> = g.last_shots.iter().filter(|s| s.killed > 0).filter_map(|s| s.hit.map(|h| (h, s.killed, s.by.is_none()))).collect();
            for (at, n, turret) in kills {
                g.combos.killed(at, n, turret, t);
            }
        }
        self.arm(g);
        self.lay_trails(g);
        self.carrion(g);
        self.spray(g);
        let t = g.world.ticks();
        let tps = g.rules.tps;
        // Each squad casts its own cards (`casts_of`): the army's round, or
        // its own deck (`Cmd::Load`, the squad owns the gun, 11-14).
        let mut by_squad: Vec<Option<Vec<Cast>>> = vec![None; g.squads.len()];
        let hits: Vec<Hit> = g
            .last_shots
            .iter()
            .filter(|s| s.cast > 0)
            .filter_map(|s| {
                let (dx, dy) = (s.to.0 - s.from.0, s.to.1 - s.from.1);
                let d = dx.hypot(dy).max(1e-3);
                s.hit.map(|h| (s.by, h, s.cast, (dx / d, dy / d), s.r, s.turret))
            })
            .collect();
        // A turret's shot (`by` None) casts from the turrets' deck
        // (`Game::turret_deck`, 2026-11-16), in the slot past the squads'.
        by_squad.push(None);
        for (by, hit, cast, dir, hit_r, turret) in hits {
            // A split piece (`PIECE`) casts its parent's status, smaller.
            let (piece, cast) = (cast & PIECE != 0, cast & !PIECE);
            // A bullet flies on when its soldier falls: it still casts. Its
            // gun is where a Pull drags toward: the soldier, or the turret
            // that fired it (`Shot::turret`).
            let (q, gun) = match by {
                Some(k) => match g.soldiers.get(k) {
                    Some(s) => (s.squad as usize, Some((s.x, s.y))),
                    None => continue,
                },
                None => (g.squads.len(), turret.and_then(|t| g.buildings.get(t)).map(|b| b.at)),
            };
            self.by_turret = by.is_none();
            (self.pop_by, self.pop_slot) = (if by.is_some() { PopBy::Squad(q as u8) } else { PopBy::Turret }, cast);
            self.strike = hit_r;
            // A turret fires on its own; a soldier does unless its squad
            // has a fire order (the player's aimed volley).
            self.auto = by.is_none() || g.squads.get(q).is_none_or(|sq| sq.fire.is_none());
            if q >= by_squad.len() {
                continue;
            }
            // A turret with its own cards (`Building::deck`) casts from
            // them; the rest share the turrets' deck's slot.
            let c = if by.is_none() && own_deck(g, turret) {
                turret_casts_of(g, turret).get(cast as usize - 1).copied()
            } else {
                by_squad[q].get_or_insert_with(|| if by.is_none() { turret_casts(g) } else { self.casts_of(g, q) }).get(cast as usize - 1).copied()
            };
            let Some(c) = c else { continue };
            // Let out by a Trigger or Expire: some cast of its loadout
            // carries this one (`Cast::child`).
            let ci = cast as usize - 1;
            self.carried = if by.is_none() && own_deck(g, turret) {
                turret_casts_of(g, turret).iter().any(|x| x.child.map(usize::from) == Some(ci))
            } else {
                by_squad[q].as_ref().is_some_and(|l| l.iter().any(|x| x.child.map(usize::from) == Some(ci)))
            };
            if piece {
                if spreads(c.payload) && castable(&g.world, c.payload) {
                    self.piece = Some(g.rules.split_r);
                    self.fire(g, &Cast { trigger: None, ..c }, hit, Some(dir));
                    self.piece = None;
                    self.pieces += 1;
                    let t = g.world.ticks();
                    g.combos.spore(hit, t);
                }
                continue;
            }
            // A slug shoves where it hits, whatever it carries, and so does
            // any bullet with a shove card.
            let shape = c.ammo.set.shape();
            if shape.shove > 0.0 || c.heave > 0 || c.herd.is_some() {
                self.shove(g, hit, dir, hit_r, shape, &c, gun);
            }
            // A plain bullet's strike was all it had (`Game::step`),
            // unless a modifier gives it a pop (`RoundRules::plain_r`).
            let sl = slot(c.payload);
            if sl.is_none() && !plain_pops(&c) {
                continue;
            }
            if !castable(&g.world, c.payload) {
                self.unsupported += 1;
            } else {
                if let Some(sl) = sl {
                    self.cast[sl] += 1;
                }
                match c.trigger {
                    None => self.fire(g, &c, hit, Some(dir)),
                    Some(tr) => {
                        if self.pending.len() >= PENDING_MAX {
                            self.dropped += 1;
                        } else {
                            let secs = if tr == Card::Delay { self.rules.delay_secs } else { self.rules.thick_secs };
                            self.pending.push(Pending { cast: c, at: hit, dir, due: t + (secs * tps as f32).round() as u64, turret: by.is_none(), auto: self.auto, strike: hit_r, carried: self.carried, by: self.pop_by, slot: self.pop_slot });
                        }
                    }
                }
            }
        }
        self.by_turret = false;
        self.auto = false;
        self.carried = false;
        (self.pop_by, self.pop_slot) = (PopBy::Unknown, 0);
        self.burn(g);
        self.flush(g);
        if self.pending.is_empty() {
            return;
        }
        // Thick: walkers within `thick_r` dish cells, by the world's own
        // count (exact on the CPU, the frame's mould grid on the GPU; until
        // 2026-11-12 evening a scan of the CPU occupancy here).
        let rr = self.rules.thick_r * g.world.scale();
        let near = |w: &W, p: (f32, f32)| w.walkers_in(p, rr);
        let mut go = Vec::new();
        self.pending.retain(|p| {
            let fire = t >= p.due || (p.cast.trigger == Some(Card::Thick) && near(&g.world, p.at) >= self.rules.thick_n);
            if fire {
                go.push(*p);
            }
            !fire
        });
        for p in go {
            self.by_turret = p.turret;
            self.auto = p.auto;
            self.strike = p.strike;
            self.carried = p.carried;
            (self.pop_by, self.pop_slot) = (p.by, p.slot);
            self.fire(g, &p.cast, p.at, Some(p.dir));
            self.by_turret = false;
            self.auto = false;
            self.carried = false;
            (self.pop_by, self.pop_slot) = (PopBy::Unknown, 0);
        }
        self.flush(g);
    }

    /// Runs the step's queued bursts as one batch (`World::bursts`: on the
    /// GPU one read-back for them all, 2026-11-16) and adds up what each
    /// did, to its pop or the shoves. Bursts in a step never read each
    /// other's counts, so batching moves no walker: the same bursts run in
    /// the same order.
    fn flush<W: World>(&mut self, g: &mut Game<W>) {
        if self.queued.is_empty() {
            return;
        }
        let q = std::mem::take(&mut self.queued);
        let tur = std::mem::take(&mut self.queued_turret);
        let list: Vec<(Burst, BurstRules)> = q.iter().map(|&(b, k, _)| (b, k)).collect();
        let outs = g.world.bursts(&list);
        // Fire lit (a burn or a light, `squad::burst`): squads on a move
        // walk round it for a while (`Game::mark_hot`, `fireway.rs`).
        // Bursts are in dish cells. Not a blast's crater: it lights 12% of
        // its cells and only where there is fuel, so most mark no fire and
        // a blast deck would mark the whole front; a fire one does light
        // is marked by the first soldier who feels it (`turn.rs`).
        let s = g.world.scale();
        for (b, _) in &list {
            // (A flare's token light, `flare_light`, lights only gas.)
            if b.burn || b.light > self.rules.flare_light {
                g.mark_hot((b.at.0 * s, b.at.1 * s), b.r * s);
            }
        }
        self.batches += 1;
        self.batched += q.len() as u32;
        let sc = g.world.scale();
        // Field notes (`larder_world::combos`): gas laid, then lights
        // landing on it or on Tinder's brush, then each burst's kills.
        let (t, tps) = (g.world.ticks(), g.rules.tps as f32);
        for (b, _, _) in &q {
            if b.gas > 0 || b.cloud > 0.0 {
                g.combos.gas((b.at.0 * sc, b.at.1 * sc), b.r * sc, t);
            }
        }
        for (b, _, _) in &q {
            let fire = b.burn || b.crater > 0 || b.light > self.rules.flare_light;
            if fire || b.light > 0.0 {
                let kind = if fire { combos::Light::Fire } else { combos::Light::Spark };
                g.combos.lit((b.at.0 * sc, b.at.1 * sc), b.r * sc, kind, t, tps);
            }
        }
        let mut kills = Vec::new();
        for (j, ((b, _, due), out)) in q.iter().zip(outs).enumerate() {
            if out.killed > 0 {
                let at = (b.at.0 * sc, b.at.1 * sc);
                g.combos.killed(at, out.killed, tur.get(j).copied().unwrap_or(false), t);
                if let Due::Pop(i) = *due {
                    if let Some(p) = self.pops.get(i) {
                        g.combos.burst(p.payload, p.carried, at, out.killed, t);
                    }
                }
            }
            let (killed, flung) = (out.killed as usize, out.flung as usize);
            // A turret's cast kills are the turrets' (they were counted as
            // the soldiers' until the independent review, 2026-11-16), and
            // every cast's kills in a rendering turret's reach pay as a
            // shot's do (`Game::render_pay`, "whoever fired").
            if tur.get(j).copied().unwrap_or(false) {
                g.turret_killed += out.killed;
            }
            if out.killed > 0 {
                kills.push((Some((b.at.0 * sc, b.at.1 * sc)), out.killed));
            }
            self.killed += killed;
            self.flung += flung;
            self.gassed += out.gassed as usize;
            g.killed += out.killed;
            match *due {
                Due::Pop(i) => {
                    self.pops[i].killed += killed;
                    self.pops[i].flung += flung;
                    if self.pops[i].by == PopBy::Device {
                        self.device_killed += killed;
                    }
                }
                Due::Shove => self.shoved += flung,
                Due::Burn => {}
            }
        }
        g.render_pay(&kills);
    }

    /// Every cast of the round at once at `at` (fine cells), free and with
    /// no trigger: a staged scene for a film or a test (`larder-world
    /// boom=`), the same bursts a hit there would cast.
    pub fn cast_at<W: World>(&mut self, g: &mut Game<W>, at: (f32, f32)) {
        // The first squad's deck when it has one (`load=`, so a paired
        // film can boom the cards it loads; 2026-11-16), else the round.
        let cs = self.casts_of(g, 0);
        self.cast_all(g, &cs, at);
    }

    /// Every cast of `cards` at once at `at`, as `cast_at` the round's:
    /// `boom=T,X,Y,CARDS`, so a film can set a state off with one card and
    /// read it with another seconds later (the readers, 2026-11-16).
    pub fn cast_cards_at<W: World>(&mut self, g: &mut Game<W>, at: (f32, f32), cards: &[Card]) {
        self.cast_all(g, &casts(cards), at);
    }

    /// A dart's hit at `at` (fine cells): a lure mark there for
    /// `dart_secs`, the oldest live dart's taken off first once
    /// `dart_max` are live.
    fn dart<W: World>(&mut self, g: &mut Game<W>, at: (f32, f32), lasts: f32) {
        let now = g.world.ticks();
        self.darts.retain(|d| d.1 > now);
        while self.darts.len() >= self.rules.dart_max.max(1) as usize {
            let old = self.darts.remove(0);
            g.lure_marks.retain(|m| (m.at, m.until) != old);
        }
        let until = now + (self.rules.dart_secs * lasts * g.rules.tps as f32).round().max(1.0) as u64;
        g.lure_marks.push(LureMark { at, until });
        g.combos.darted(at, combos::DART_R * g.world.scale(), until);
        self.darts.push((at, until));
        self.darted += 1;
    }

    /// Carrion (`RoundRules::carrion_secs`): this step's soldier shots
    /// that killed `carrion_kills` or more each leave a lure mark where
    /// they hit.
    fn carrion<W: World>(&mut self, g: &mut Game<W>) {
        let r = &self.rules;
        if r.carrion_secs <= 0.0 {
            return;
        }
        let now = g.world.ticks();
        let until = now + (r.carrion_secs * g.rules.tps as f32).round().max(1.0) as u64;
        let at: Vec<(f32, f32)> = g.last_shots.iter().filter(|s| s.by.is_some() && s.killed >= r.carrion_kills).filter_map(|s| s.hit).collect();
        let most = r.carrion_max.max(1) as usize;
        self.carrion.retain(|d| d.1 > now);
        for p in at {
            while self.carrion.len() >= most {
                let old = self.carrion.remove(0);
                g.lure_marks.retain(|m| (m.at, m.until) != old);
            }
            g.lure_marks.push(LureMark { at: p, until });
            self.carrion.push((p, until));
            self.carrioned += 1;
        }
    }

    /// A device's cards going off at `at` (`Kit::carry`): as
    /// `cast_cards_at`, but a fire they light brings its own brush, as a
    /// Tinder line does (`RoundRules::device_brush`).
    ///
    /// **A device's cards all show** (dead cards, Direction 11-24 13:42Z):
    /// a Wide, Scatter, Delay or Thick with no bullet after it pops the
    /// plain bullet where the device goes off, as on a gun
    /// (`plain_bursts`, the squad's strike), and its trail cards (Scorch,
    /// Bait, Mist, Smother, Tinder) lay their disc there (`lay_spot_trails`).
    /// Before, `cast_all` cast only bullet cards, so a device holding only
    /// modifiers or trail cards did nothing at all.
    pub fn cast_device_at<W: World>(&mut self, g: &mut Game<W>, at: (f32, f32), cards: &[Card]) {
        self.brush = self.rules.device_brush;
        let was_by = (self.pop_by, self.pop_slot);
        (self.pop_by, self.pop_slot) = (PopBy::Device, 0);
        let cs = casts(cards);
        self.cast_all(g, &cs, at);
        let was = self.strike;
        self.strike = (g.rules.strike * g.world.scale()).min(crate::mould::squad::R_MAX);
        for c in cs.iter().filter(|c| plain_pops(c)) {
            self.fire(g, c, at, None);
        }
        self.strike = was;
        self.flush(g);
        self.lay_spot_trails(g, trails(cards), &[at]);
        self.brush = 0.0;
        (self.pop_by, self.pop_slot) = was_by;
        if cs.iter().any(|c| c.payload == Card::Torch) {
            self.backdraft(g);
        }
    }

    /// Sprayers' sweeps (`Game::sprays`, `Kind::Sprayer`): each lays its
    /// cast of the sprayer's cards (its own, else the turrets' deck) at
    /// every spot on its arc, on the ground whether slime is there or not,
    /// as a turret's (its kills the turrets'). A Plain cast, or no cards,
    /// lays only a thin kill (`BuildRules::sprayer_plain`): the sprayer
    /// wants field cards. Counts in `sprayed`.
    fn spray<W: World>(&mut self, g: &mut Game<W>) {
        if g.sprays.iter().all(|s| s.laid) {
            return;
        }
        let sc = g.world.scale();
        let plain_r = g.rules.build.sprayer_plain;
        let todo: Vec<crate::mould::larder_world::Spray> = g.sprays.iter_mut().filter(|s| !s.laid).map(|s| {
            s.laid = true;
            s.clone()
        }).collect();
        let (was_turret, was_auto, was_strike, was_by) = (self.by_turret, self.auto, self.strike, (self.pop_by, self.pop_slot));
        self.by_turret = true;
        self.auto = true;
        self.spraying = true;
        self.strike = plain_r * sc;
        for sp in todo {
            // Its trail cards lay their disc at every spot too: a Tinder
            // sprayer a strip of brush, a Scorch one a burnt strip (dead
            // cards, 11-24: the sprayer's shop line asked for Tinder, and
            // trail cards fire no bullet here, so they laid nothing).
            let n = trails(&g.turret_cards(Some(sp.sprayer)).map(|d| d.cards()).unwrap_or_default());
            self.lay_spot_trails(g, n, &sp.spots);
            let c = (sp.cast as usize).checked_sub(1).and_then(|i| turret_casts_of(g, Some(sp.sprayer)).get(i).copied());
            (self.pop_by, self.pop_slot) = (PopBy::Turret, sp.cast);
            for &at in &sp.spots {
                match c {
                    Some(c) if c.payload != Card::Plain || plain_pops(&c) => self.fire(g, &c, at, None),
                    _ => {
                        let b = Burst { at: (at.0 / sc, at.1 / sc), r: plain_r, kill: true, ..Burst::default() };
                        let k = self.rules.burst_rules(g.rules.tps as f32 * g.world.fine_steps() as f32);
                        let i = self.pops.len();
                        self.queued.push((b, k, Due::Pop(i)));
                        self.queued_turret.push(true);
                        self.pops.push(Pop { burst: b, throw: None, payload: Card::Plain, tick: g.world.ticks(), killed: 0, flung: 0, carried: false, by: PopBy::Turret, slot: sp.cast });
                    }
                }
                self.sprayed += 1;
            }
        }
        self.flush(g);
        self.spraying = false;
        (self.by_turret, self.auto, self.strike) = (was_turret, was_auto, was_strike);
        (self.pop_by, self.pop_slot) = was_by;
    }

    /// Backdraft (`RoundRules::backdraft_gap`): a device's fire lights the
    /// ground the squads left (`Game::trodden`), newest first, none within
    /// `backdraft_gap` of a living soldier. Counts in `backdrafts`.
    fn backdraft<W: World>(&mut self, g: &mut Game<W>) {
        let r = self.rules;
        if r.backdraft_gap <= 0.0 {
            return;
        }
        let sc = g.world.scale();
        let now = g.world.ticks();
        let since = now.saturating_sub((r.backdraft_secs * g.rules.tps as f32).round() as u64);
        let men: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x / sc, s.y / sc)).collect();
        let spots: Vec<(f32, f32)> = g
            .trodden
            .iter()
            .rev()
            .filter(|t| t.2 >= since)
            .filter(|t| men.iter().all(|m| (m.0 - t.0).hypot(m.1 - t.1) >= r.backdraft_gap))
            .take(r.backdraft_max as usize)
            .map(|t| (t.0, t.1))
            .collect();
        if spots.is_empty() {
            return;
        }
        let k = r.burst_rules(g.rules.tps as f32 * g.world.fine_steps() as f32);
        for at in spots {
            let b = Burst { at, r: r.backdraft_r, light: r.torch_light, fuel: r.device_brush.max(0.5), ..Burst::default() };
            self.queued.push((b, k, Due::Burn));
            self.queued_turret.push(false);
            self.backdrafts += 1;
        }
        self.flush(g);
    }

    fn cast_all<W: World>(&mut self, g: &mut Game<W>, cs: &[Cast], at: (f32, f32)) {
        for c in cs {
            if let Some(sl) = slot(c.payload) {
                self.cast[sl] += 1;
                self.fire(g, c, at, None);
            }
        }
        self.flush(g);
    }

    /// Trail cards `n` (`trails`) laid as one disc at each of `spots`
    /// (fine cells), as a bullet's leg lays them (`trail_bursts`), for
    /// what fires no bullet: a device going off (`cast_device_at`) and a
    /// sprayer's sweep (`spray`). Tinder's brush and Mist's cloud keep
    /// off the soldiers as on a leg (`trail_fuel_gap`, `gas_margin`).
    fn lay_spot_trails<W: World>(&mut self, g: &mut Game<W>, mut n: [u8; TRAILS], spots: &[(f32, f32)]) {
        if !g.world.has_gas() {
            n[2] = 0;
        }
        if n == [0; TRAILS] {
            return;
        }
        let s = g.world.scale();
        let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
        let k = self.rules.burst_rules(fine);
        let smell = g.world.food_deposit() * g.rules.smell * g.rules.frame_ticks as f32;
        let near: Vec<(f32, f32)> = g.soldiers.iter().filter(|x| x.alive).map(|x| (x.x / s, x.y / s)).collect();
        let doze = g.rules.doze > 0.0;
        let mut burned = 0;
        for &at in spots {
            let mut discs = trail_bursts(n, at, at, &self.rules, s, fine, smell);
            keep_clear(&mut discs, &near, self.rules.trail_fuel_gap);
            if doze {
                for b in discs.iter_mut() {
                    if b.cloud > 0.0 && near.iter().any(|&(x, y)| (x - b.at.0).hypot(y - b.at.1) <= b.r + self.rules.gas_margin) {
                        b.cloud = 0.0;
                    }
                }
                discs.retain(|b| b.burn || b.crater > 0 || b.bait > 0.0 || b.smother || b.cloud > 0.0 || b.fuel > 0.0);
            }
            note_discs(g, &discs, s);
            for b in discs {
                burned += g.world.burst(&b, &k).killed as usize;
                self.trailed += 1;
            }
        }
        if n[0] > 0 && self.rules.trail_burn {
            burned += g.world.burned() as usize;
        }
        self.killed += burned;
        self.burned += burned;
        g.killed += burned as u32;
    }

    /// Every soldier bullet's leg this step lays the round's trails
    /// (`trail_bursts`), up to its hit. A gas trail needs a world with gas.
    fn lay_trails<W: World>(&mut self, g: &mut Game<W>) {
        // Each leg lays its squad's trails (`cards_of`).
        let gas = g.world.has_gas();
        // The turrets' trails (`Game::turret_deck`) in the slot past the
        // squads'; with no deck they lay none, as before.
        let tq = g.squads.len();
        let mut of: Vec<Option<[u8; TRAILS]>> = vec![None; tq + 1];
        let mut any = [0u8; TRAILS];
        let legs: Vec<(Leg, [u8; TRAILS], Option<f32>)> = g
            .last_shots
            .iter()
            .map(|s| (s, s.by.map_or(tq, |k| g.soldiers.get(k).map_or(0, |x| x.squad as usize))))
            .map(|(s, q)| {
                let find = |cards: Vec<Card>| {
                    let mut n = trails(&cards);
                    if !gas {
                        n[2] = 0;
                    }
                    n
                };
                // A turret with its own cards lays their trails.
                let n = if q == tq && own_deck(g, s.turret) {
                    find(g.turret_cards(s.turret).map(|d| d.cards()).unwrap_or_default())
                } else {
                    *of[q].get_or_insert_with(|| find(if q == tq { g.turret_deck.map(|d| d.cards()).unwrap_or_default() } else { self.cards_of(g, q) }))
                };
                for (a, b) in any.iter_mut().zip(n) {
                    *a = (*a).max(b);
                }
                ((s.from, s.hit.unwrap_or(s.to)), n, s.hit.map(|_| s.r))
            })
            .collect();
        if any == [0; TRAILS] {
            return;
        }
        let s = g.world.scale();
        let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
        // The rounds' own burst rules, so Smother's calm lasts the Still's
        // `still_secs` (the toolkit's alone carry no Mind length).
        let k = self.rules.burst_rules(fine);
        let smell = g.world.food_deposit() * g.rules.smell * g.rules.frame_ticks as f32;
        let mut burned = 0;
        let n = any;
        // Where the living soldiers stand (dish cells), for Tinder's gap.
        let doze = g.rules.doze > 0.0;
        let soldiers: Vec<(f32, f32)> = if n[2] > 0 && doze { g.soldiers.iter().filter(|x| x.alive).map(|x| (x.x / s, x.y / s)).collect() } else { Vec::new() };
        let near: Vec<(f32, f32)> = if n[4] > 0 { g.soldiers.iter().filter(|x| x.alive).map(|x| (x.x / s, x.y / s)).collect() } else { Vec::new() };
        for ((from, to), legn, hit) in legs {
            if legn == [0; TRAILS] {
                continue;
            }
            let mut discs = trail_bursts(legn, from, to, &self.rules, s, fine, smell);
            if legn[4] > 0 {
                keep_clear(&mut discs, &near, self.rules.trail_fuel_gap);
                if hit.is_some() && spark(to, self.rules.tinder_spark) {
                    if let Some(b) = discs.last_mut().filter(|b| b.fuel > 0.0) {
                        b.light = b.light.max(self.rules.torch_light);
                    }
                }
            }
            // Smother calms a disc where its line strikes slime, the
            // shot's own strike across (`RoundRules::smother_calm`).
            if let (true, Some(r)) = (legn[3] > 0, hit) {
                discs.push(Burst { at: (to.0 / s, to.1 / s), r: r / s * self.rules.smother_calm, smother: true, mind: big::MIND_STILL as u8, ..Burst::default() });
            }
            // Mist laid from the muzzle would sleep its own shooter
            // (`Rules::doze`, 2026-11-19): no cloud disc within its radius
            // and `gas_margin` of a living soldier.
            if legn[2] > 0 && doze {
                for b in discs.iter_mut() {
                    if b.cloud > 0.0 && soldiers.iter().any(|&(x, y)| (x - b.at.0).hypot(y - b.at.1) <= b.r + self.rules.gas_margin) {
                        b.cloud = 0.0;
                    }
                }
                discs.retain(|b| b.burn || b.crater > 0 || b.bait > 0.0 || b.smother || b.cloud > 0.0 || b.fuel > 0.0);
            }
            note_discs(g, &discs, s);
            for b in discs {
                burned += g.world.burst(&b, &k).killed as usize;
                self.trailed += 1;
            }
        }
        // The GPU's burns (the CPU counted its own above); the plants'
        // fire's kills were taken in `finish_step`, so none are here.
        if n[0] > 0 && self.rules.trail_burn {
            burned += g.world.burned() as usize;
        }
        self.killed += burned;
        self.burned += burned;
        g.killed += burned as u32;
    }

    /// A slug's shove (`bullets::Shape::shove`) where a bullet heading
    /// `dir` struck slime at `hit` with radius `r` (fine cells): a fling
    /// with no kill, centred a strike radius back toward the gun, so its
    /// ring lies round and past the hole and throws every walker in it away
    /// from the gun, those at the hole furthest. Centred on the hit, the
    /// ring's near half threw slime at the shooter.
    ///
    /// **The shove cards** (2026-11-16): a set with no shove shoves
    /// `RoundRules::shove` radii; each `Heave` multiplies the reach and the
    /// throw by `RoundRules::heave`. A card's shove is a push
    /// (`squad::Burst::push`): every walker in the disc of that reach round
    /// the hit flies one heading: straight on along the bullet's line, or
    /// with a `Heave` toward the nearest turret within `corral_reach` of the
    /// hit (none: straight on), with `Pull` toward the gun that fired (`gun`: the soldier, or the turret). A slug
    /// with no turret in a heave's reach and no `Pull` keeps its own throw out from behind the
    /// hit (step A), farther with each `Heave`.
    #[allow(clippy::too_many_arguments)]
    fn shove<W: World>(&mut self, g: &mut Game<W>, hit: (f32, f32), dir: (f32, f32), r: f32, shape: super::bullets::Shape, c: &Cast, gun: Option<(f32, f32)>) {
        let s = g.world.scale();
        let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
        let kr = self.rules.burst_rules(fine);
        let rr = &self.rules;
        let (shove, secs) = if shape.shove > 0.0 { (shape.shove, shape.shove_secs) } else { (rr.shove, rr.shove_secs) };
        let h = rr.heave.powi(c.heave as i32);
        let steps = (secs * h * fine).round().clamp(1.0, u16::MAX as f32) as u16;
        let reach = (1.0 + shove * h) * r;
        let toward = match c.herd {
            Some(Card::Pull) => gun,
            // A heave herds (the old Corral): toward the nearest kill zone
            // in reach of the hit, if there is one. A turret's or a
            // sprayer's is the building itself; a mortar's or a hunter's
            // is twice its least range out from it on the hit's side, as
            // neither can shell slime at its foot. (Until 2026-11-24 only
            // plain turrets herded: Heave and the turret bodies built that
            // day did nothing together, Direction's build-variety ask.)
            None if c.heave > 0 => {
                let far = rr.corral_reach * s;
                let br = g.rules.build;
                g.buildings
                    .iter()
                    .filter(|b| b.up())
                    .filter_map(|b| {
                        use super::larder_world::Kind;
                        let out = |min: f32| {
                            let (dx, dy) = (hit.0 - b.at.0, hit.1 - b.at.1);
                            let d = dx.hypot(dy).max(1e-3);
                            let o = (2.0 * min * s).min(d);
                            (b.at.0 + dx / d * o, b.at.1 + dy / d * o)
                        };
                        match b.kind {
                            Kind::Turret | Kind::Sprayer => Some(b.at),
                            Kind::Mortar => Some(out(br.mortar_min)),
                            Kind::Hunter => Some(out(br.hunter_min)),
                            _ => None,
                        }
                    })
                    .filter(|t| (t.0 - hit.0).hypot(t.1 - hit.1) <= far)
                    .min_by(|a, b| (a.0 - hit.0).hypot(a.1 - hit.1).total_cmp(&(b.0 - hit.0).hypot(b.1 - hit.1)))
            }
            _ => None,
        };
        // A pull flies its slime only as far as `pull_short` dish cells
        // from the shooter, its nearest walker (a reach from the hit)
        // included; with no room, none.
        let steps = match (c.herd, toward) {
            (Some(Card::Pull), Some(t)) => {
                let room = (t.0 - hit.0).hypot(t.1 - hit.1) - reach - rr.pull_short * s;
                let per = (g.world.walker_step() * rr.fling_speed).max(1e-3);
                let most = (room / per).floor();
                if most < 1.0 {
                    self.short += 1;
                    return;
                }
                steps.min(most.min(u16::MAX as f32) as u16)
            }
            // A heave onto a turret is not stopped short as a pull is.
            // Tried with the merge (2026-11-18, the shove report's scene,
            // 3 s): landing the slime `pull_short` in front of the turret
            // cut the turret's kills from 99 to 23 with one heave and from
            // 29 to 20 with two (plain bullets: 78); stopping the throw at
            // the turret itself changed nothing (99 and 29: the throw ends
            // before it). The turret kills what is flown toward it; a
            // second heave by a turret throws wider and feeds it less.
            _ => steps,
        };
        let heading = match toward.filter(|t| (t.0 - hit.0).hypot(t.1 - hit.1) > 1e-3) {
            Some(t) => Some((t.1 - hit.1).atan2(t.0 - hit.0)),
            // A shove a card gave pushes straight on along the bullet's
            // line. The slug's own throws out from behind the hit (step A),
            // which a standard bullet's shove can't copy: thrown out from
            // behind, 61 of 89 went away from the gun (seed 2), the rest
            // sideways or back at the squad.
            None if shape.shove <= 0.0 => Some(dir.1.atan2(dir.0)),
            None => None,
        };
        let b = match heading {
            // A push: the disc round the hit, one heading.
            Some(a) => Burst { at: (hit.0 / s, hit.1 / s), r: 1e-3, fling: reach / s, fling_steps: steps, push: Some(a), ..Burst::default() },
            None => {
                let at = ((hit.0 - dir.0 * r) / s, (hit.1 - dir.1 * r) / s);
                Burst { at, r: r / s, fling: reach / s, fling_steps: steps, ..Burst::default() }
            }
        };
        if b.push.is_some() {
            self.pushes += 1;
        }
        // Field notes: a Heave toward a turret opens a kill zone there, a
        // soldier's Pull a crossfire between the hit and the gun.
        let (t, tps) = (g.world.ticks(), g.rules.tps as f32);
        match (c.herd, toward) {
            (None, Some(to)) if c.heave > 0 => g.combos.heaved(to, rr.corral_reach * s, t, tps),
            (Some(Card::Pull), Some(to)) if !self.by_turret => g.combos.pulled(hit, to, reach, t, tps),
            _ => {}
        }
        self.shoves += 1;
        self.queued.push((b, kr, Due::Shove));
        self.queued_turret.push(self.by_turret);
    }

    /// Whether a cast's bursts would put a danger on a living soldier: a
    /// Blast's kill disc (with `blast_hurt`), or gas or cloud (with
    /// `Rules::doze`), each with its margin (`RoundRules::blast_margin`).
    fn reaches_squad<W: World>(&self, g: &Game<W>, c: &Cast, bs: &[Burst]) -> bool {
        let s = g.world.scale();
        let blast = c.payload == Card::Blast && self.rules.blast_hurt > 0.0;
        let gas = g.rules.doze > 0.0;
        bs.iter().any(|b| {
            let r = if blast && b.kill {
                b.r + self.rules.blast_margin
            } else if gas && (b.gas > 0 || b.cloud > 0.0) {
                b.r + self.rules.gas_margin
            } else if self.spraying && b.light > self.rules.flare_light {
                b.r + self.rules.spray_fire_margin
            } else {
                return false;
            };
            g.soldiers.iter().any(|x| x.alive && (x.x / s - b.at.0).hypot(x.y / s - b.at.1) <= r)
        })
    }

    /// Casts `c` at `at` (fine cells), from a bullet heading `dir` (None:
    /// a staged cast, `cast_at`).
    ///
    /// **A bomb throws away from the gun** (2026-11-16, step A): with a
    /// heading, its kill and crater stay on the hit and its throw is a
    /// burst of its own, the ring centred its kill radius back toward the
    /// gun and reaching as far past the hit, as a slug's shove is
    /// (`Rounds::shove`). Thrown all round the hit (the 11-14 bomb), the
    /// near half flew at the squad: with the step-A bomb's longer throw
    /// the squad's health at 33 s fell from 76 to 49 against main's bomb
    /// (the Fork's hold, one seed; `Reports/gun-shapes-2026-11-16/`).
    fn fire<W: World>(&mut self, g: &mut Game<W>, c: &Cast, at: (f32, f32), dir: Option<(f32, f32)>) {
        let s = g.world.scale();
        let t = g.world.ticks();
        let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
        let mut k = self.rules.burst_rules(fine);
        // A Mind status lasts as the bullet's roll (`Ammo::lasts`).
        let lasts = c.ammo.lasts();
        if lasts != 1.0 {
            let stretch = |n: u16| ((n as f32 * lasts).round().clamp(1.0, u16::MAX as f32)) as u16;
            (k.mind_steps, k.deaf_steps, k.still_steps) = (stretch(k.mind_steps), stretch(k.deaf_steps), stretch(k.still_steps));
        }
        let mut bs = if c.payload == Card::Plain { plain_bursts(c, at, self.strike, &self.rules, s) } else { bursts(c, at, &self.rules, s, fine) };
        // A split piece's status, as wide as the piece is (`PIECE`).
        if let Some(k) = self.piece {
            for b in &mut bs {
                b.r *= k;
                b.alarm_r *= k;
            }
        }
        if c.payload == Card::Dart {
            self.dart(g, at, lasts);
            return;
        }
        if self.brush > 0.0 {
            for b in bs.iter_mut().filter(|b| b.light > self.rules.flare_light) {
                b.fuel = b.fuel.max(self.brush);
            }
        }
        if self.auto && self.reaches_squad(g, c, &bs) {
            self.held_own += 1;
            return;
        }
        // A soldier's own Torch on auto-fire: no fresh light at the squad's
        // feet (`RoundRules::own_fire_margin`).
        if self.auto && !self.spraying && !self.by_turret && self.rules.own_fire_margin > 0.0 {
            let (m, fl) = (self.rules.own_fire_margin, self.rules.flare_light);
            for b in bs.iter_mut().filter(|b| b.light > fl) {
                if g.soldiers.iter().any(|x| x.alive && (x.x / s - b.at.0).hypot(x.y / s - b.at.1) <= b.r + m) {
                    b.light = 0.0;
                    b.fuel = 0.0;
                    self.unlit_own += 1;
                }
            }
        }
        for b in bs {
            let (burst, throw) = match dir.filter(|_| b.fling > b.r) {
                Some(d) => {
                    let back = (b.at.0 - d.0 * b.r, b.at.1 - d.1 * b.r);
                    (Burst { fling: 0.0, fling_steps: 0, ..b }, Some(Burst { at: back, r: b.r, fling: b.fling + b.r, fling_steps: b.fling_steps, ..Burst::default() }))
                }
                None => (b, None),
            };
            // Counted when the step's batch runs (`flush`).
            let i = self.pops.len();
            for p in std::iter::once(burst).chain(throw) {
                self.queued.push((p, k, Due::Pop(i)));
                self.queued_turret.push(self.by_turret);
            }
            self.pops.push(Pop { burst, throw, payload: c.payload, tick: t, killed: 0, flung: 0, carried: self.carried, by: self.pop_by, slot: self.pop_slot });
            // A blast hurts the soldiers in its kill disc (2026-11-18,
            // `RoundRules::blast_hurt`).
            if c.payload == Card::Blast && burst.kill && self.rules.blast_hurt > 0.0 {
                let (cx, cy, rr) = (burst.at.0 * s, burst.at.1 * s, burst.r * s);
                let gap = (self.rules.blast_gap * g.rules.tps as f32).round() as u64;
                self.blast_safe.resize(g.soldiers.len(), 0);
                for (j, sd) in g.soldiers.iter_mut().enumerate().filter(|(_, sd)| sd.alive && (sd.x - cx).hypot(sd.y - cy) <= rr) {
                    if t < self.blast_safe[j] {
                        continue;
                    }
                    self.blast_safe[j] = t + gap;
                    sd.hp -= self.rules.blast_hurt;
                    sd.rest = 0.0;
                    self.blast_hits += 1;
                    if sd.hp <= 0.0 {
                        sd.alive = false;
                        sd.hp = 0.0;
                        sd.carry = 0.0;
                        self.blast_kills += 1;
                    }
                }
            }
            // A flare burns on (`burn`), its first lay this one.
            if c.payload == Card::Flare && burst.alarm > 0.0 {
                if self.burning.len() >= PENDING_MAX {
                    self.dropped += 1;
                } else {
                    let every = ((self.rules.flare_every * g.rules.tps as f32).round() as u64).max(1);
                    let out = t + (self.rules.flare_secs * lasts * g.rules.tps as f32).round() as u64;
                    // (Its later lays alarm only: its first lit any gas.)
                    self.burning.push(Burn { burst: Burst { r: 0.0, light: 0.0, ..burst }, next: t + every, out });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The budget (owner's card, 11-14 15:34Z: capacity at loadout): a set
    /// that costs more than the gun's budget, or has more than `SLOTS`
    /// cards, is refused and says by how much; one that fits builds.
    #[test]
    fn old_pops_go_past_the_most_and_are_still_numbered() {
        let mut rd = Rounds::default();
        let pop = |tick| Pop { burst: Burst::default(), throw: None, payload: Card::Plain, tick, killed: 0, flung: 0, carried: false, by: PopBy::Unknown, slot: 0 };
        rd.pops.extend((0..POPS_MOST as u64 + 1).map(pop));
        rd.trim_pops();
        assert_eq!(rd.pops.len(), POPS_MOST / 2);
        assert_eq!(rd.pops_made(), POPS_MOST as u64 + 1, "dropped pops still count");
        assert_eq!(rd.pops_since(rd.pops_made() - 1)[0].tick, POPS_MOST as u64, "the newest stays where it was");
        assert_eq!(rd.pops_since(0).len(), POPS_MOST / 2, "the dropped ones are gone");
        rd.trim_pops();
        assert_eq!(rd.pops.len(), POPS_MOST / 2, "under the most nothing goes");
    }

    #[test]
    fn a_gun_takes_only_the_cards_its_budget_holds() {
        let r = RoundRules::default();
        let ok = parse("scatter+blast+wide+blast").unwrap();
        assert_eq!(cost(&ok), 10);
        assert!(Rounds::build(ok, r).is_ok(), "10 fits a 10 budget");
        let dear = vec![Card::Bomb, Card::Germ, Card::Blast];
        assert_eq!(Rounds::build(dear.clone(), r).err(), Some(Over { cost: 11, budget: 10, cards: 3 }));
        assert!(Rounds::build(dear, RoundRules { budget: 11, ..r }).is_ok(), "a bigger gun takes it");
        // Thrift (the owner's "reduce cost"): 2 off the next card.
        assert_eq!(cost(&parse("thrift+bomb+thrift+bomb").unwrap()), 4);
        assert_eq!(cost(&parse("thrift+thrift+bomb").unwrap()), 0, "two thrifts stack, not below 0");
        assert_eq!(cost(&parse("blast+thrift").unwrap()), 3, "a thrift with nothing after saves nothing");
        let five = vec![Card::Quiet; 5];
        assert_eq!(fit(five, 99).err().map(|o| o.cards), Some(5), "at most SLOTS cards");
        assert!(Card::ALL.iter().all(|c| (c.cost() >= 1 || *c == Card::Thrift) && (1..=3).contains(&c.tier())));
    }

    /// The Mind bullets (2026-11-16, step D): each is a payload that casts
    /// one status burst at its hit (no kill, no alarm), wide by `Wide` as
    /// the gas, and counts in the Mind slot; the burst rules carry its
    /// length and the spin's curl in radians.
    #[test]
    fn a_mind_bullet_casts_its_status_and_kills_nothing() {
        let r = RoundRules::default();
        for (name, kind) in [("blind", big::MIND_BLIND), ("sour", big::MIND_SOUR), ("spin", big::MIND_SPIN)] {
            let c = Card::from_name(name).unwrap();
            assert_eq!((c.kind(), c.word(), slot(c)), (Kind::Payload, name.to_string(), Some(4)));
            let cast = casts(&parse(&format!("wide+{name}")).unwrap())[0];
            let b = bursts(&cast, (40.0, 20.0), &r, 2.0, 120.0);
            assert_eq!(b.len(), 1);
            assert_eq!((b[0].mind as u32, b[0].kill, b[0].alarm, b[0].at), (kind, false, 0.0, (20.0, 10.0)));
            assert!((b[0].r - r.mind_r * r.wide).abs() < 1e-4, "{name}: {} wide", b[0].r);
        }
        let k = r.burst_rules(120.0);
        assert_eq!(k.mind_steps, (r.mind_secs * 120.0) as u16);
        assert!((k.spin_curl - r.spin_curl.to_radians()).abs() < 1e-6);
        let mut tuned = r;
        assert!(tuned.set("spin_curl", 50.0) && tuned.spin_curl == 50.0 && !tuned.set("no_such", 1.0));
        // Provoke and Still (2026-11-17): the same, for the devices'
        // seconds; Blind, Sour and Spin keep `mind_secs`.
        for (name, kind, secs) in [("provoke", big::MIND_DEAF, r.kit.provoke_secs), ("still", big::MIND_STILL, r.kit.still_secs)] {
            let c = Card::from_name(name).unwrap();
            assert_eq!((c.kind(), c.word(), slot(c), c.cost(), c.tier()), (Kind::Payload, name.to_string(), Some(4), 2, 2));
            assert_eq!(Shell::of(c).map(|s| (s.mind(), s.special())), Some((true, true)));
            let b = bursts(&casts(&parse(name).unwrap())[0], (40.0, 20.0), &r, 2.0, 120.0);
            assert_eq!((b.len(), b[0].mind as u32, b[0].kill, b[0].alarm, b[0].r), (1, kind, false, 0.0, r.mind_r));
            assert_eq!(k.mind_steps_for(kind), (secs * 120.0) as u16, "{name}");
        }
        assert_eq!(k.mind_steps_for(big::MIND_SPIN), k.mind_steps);
        assert!(tuned.set("provoke_secs", 20.0) && tuned.burst_rules(120.0).mind_steps_for(big::MIND_DEAF) == 2400);
    }

    /// **Provoke and Still as cards** (2026-11-17): a round's hit on the
    /// CPU race world stamps the status on every walker within `mind_r`
    /// to the end of its seconds (12 and 10, not the 6 the other Mind
    /// bullets last), counts in the Mind slot and kills nothing.
    #[test]
    fn provoke_and_still_rounds_stamp_the_devices_seconds() {
        use crate::mould::big::MIND_T;
        use crate::mould::larder_world::race_world;
        let r = RoundRules::default();
        for (name, kind, secs) in [("provoke", big::MIND_DEAF, r.kit.provoke_secs), ("still", big::MIND_STILL, r.kit.still_secs)] {
            let mut g = Game::new(race_world(3, 2, 5_000), Rules::default(), 3);
            for _ in 0..20 {
                g.step();
            }
            let k = (0..g.world.walkers.len()).find(|&k| g.world.lives(k)).expect("a walker");
            let (x, y, _) = g.world.walkers[k];
            let living = World::living(&g.world);
            let mut rd = Rounds::new(parse(name).unwrap(), r);
            rd.cast_at(&mut g, (x, y));
            let d = &g.world;
            let rr = r.mind_r * d.p.scale as f32;
            let near: Vec<usize> = (0..d.walkers.len()).filter(|&j| d.lives(j) && (d.walkers[j].0 - x).hypot(d.walkers[j].1 - y) <= rr - 0.01).collect();
            let fine = g.rules.tps as f32 * d.p.substeps as f32;
            let end = (d.steps as u32 + (secs * fine).round() as u32) & MIND_T;
            assert!(near.len() > 10 && near.iter().all(|&j| d.mind_of(j) == kind && d.mind[j] & MIND_T == end), "{name}: {} walkers near, each to step {end}", near.len());
            assert_eq!((rd.cast[4], World::living(d)), (1, living), "{name}: one Mind cast, nothing killed");
        }
    }

    /// The readers (2026-11-16, step D): each is a payload that casts one
    /// read burst at its hit (no kill, alarm or crater), wide by `Wide`,
    /// Shatter over `read_r` and Detonate over `detonate_r`, counted in the
    /// readers' slot. On the CPU world a shatter alone kills nothing, and
    /// gas then shatter at one point kills what the gas put to sleep.
    #[test]
    fn a_reader_casts_its_read_and_kills_only_that_state() {
        let r = RoundRules::default();
        for (name, kind, reach) in [("shatter", big::READ_SLEEP, r.read_r), ("detonate", big::READ_SICK, r.detonate_r)] {
            let c = Card::from_name(name).unwrap();
            assert_eq!((c.kind(), c.word(), slot(c)), (Kind::Payload, name.to_string(), Some(5)));
            let b = bursts(&casts(&parse(&format!("wide+{name}")).unwrap())[0], (40.0, 20.0), &r, 2.0, 120.0);
            assert_eq!(b.len(), 1);
            assert_eq!((b[0].read, b[0].kill, b[0].alarm, b[0].crater, b[0].mind, b[0].at), (kind, false, 0.0, 0, 0, (20.0, 10.0)));
            assert!((b[0].r - reach * r.wide).abs() < 1e-4, "{name}: {} wide", b[0].r);
        }
        let mut tuned = r;
        assert!(tuned.set("read_r", 5.0) && tuned.set("detonate_r", 9.0) && (tuned.read_r, tuned.detonate_r) == (5.0, 9.0));
        use crate::mould::larder_world::race_world;
        let play = |round: &str| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            for _ in 0..30 {
                g.step();
            }
            let living: Vec<usize> = (0..g.world.walkers.len()).filter(|&k| g.world.lives(k)).collect();
            let (x, y) = living.iter().fold((0.0, 0.0), |a, &k| (a.0 + g.world.walkers[k].0, a.1 + g.world.walkers[k].1));
            let at = (x / living.len() as f32, y / living.len() as f32);
            let mut rd = Rounds::new(parse(round).unwrap(), RoundRules::default());
            rd.cast_at(&mut g, at);
            (rd.gassed, rd.killed, rd.cast)
        };
        let (_, alone, cast) = play("shatter");
        assert_eq!((alone, cast[5]), (0, 1), "a shatter alone kills nothing");
        let (gassed, killed, cast) = play("gas+shatter");
        eprintln!("gas then shatter: {gassed} gassed, {killed} killed");
        assert!(gassed > 50 && killed == gassed && cast[1] == 1 && cast[5] == 1, "the shatter takes the gassed: {gassed}, {killed}");
    }

    /// **The route family** (2026-11-17, step D): a flare is a payload
    /// that kills nothing and lays the alarm (`flare_alarm` over
    /// `flare_r`, wide by `Wide`; none when Quiet); it counts in its own
    /// slot and burns, laying it again every `flare_every` until
    /// `flare_secs` are out.
    #[test]
    fn a_flare_burns_its_alarm_and_kills_nothing() {
        let r = RoundRules::default();
        let c = Card::Flare;
        assert_eq!((c.kind(), c.word(), slot(c), c.cost(), c.tier()), (Kind::Payload, "flare".to_string(), Some(6), 2, 2));
        let b = bursts(&casts(&parse("wide+flare").unwrap())[0], (40.0, 20.0), &r, 2.0, 120.0);
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].kill, b[0].alarm, b[0].crater, b[0].light, b[0].at), (false, r.flare_alarm, 0, r.flare_light, (20.0, 10.0)));
        assert!((b[0].r - r.torch_r * r.wide).abs() < 1e-4, "its token light over a torch's disc: {}", b[0].r);
        assert!((b[0].alarm_r - r.flare_r * r.wide).abs() < 1e-4, "{} wide", b[0].alarm_r);
        let hush = bursts(&casts(&parse("quiet+flare").unwrap())[0], (40.0, 20.0), &r, 2.0, 120.0);
        assert_eq!(hush[0].alarm, 0.0, "a quiet flare alarms nothing");
        let mut tuned = r;
        assert!(tuned.set("flare_secs", 1.0) && tuned.set("flare_r", 7.0) && (tuned.flare_secs, tuned.flare_r) == (1.0, 7.0));
        // The burn on the race world: one cast, then a step at a time.
        use crate::mould::larder_world::race_world;
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        for _ in 0..10 {
            g.step();
        }
        let mut rd = Rounds::new(parse("flare").unwrap(), r);
        let at = (100.0, 100.0);
        rd.cast_at(&mut g, at);
        assert_eq!((rd.cast[6], rd.killed, rd.burning(g.world.ticks()).count()), (1, 0, 1));
        let tps = g.rules.tps as f32;
        let (every, secs) = ((r.flare_every * tps).round() as u32, (r.flare_secs * tps).round() as u32);
        let mut lays = 0;
        for _ in 0..secs + 2 {
            g.step();
            let before = rd.batched;
            rd.after_step(&mut g);
            lays += rd.batched - before;
        }
        eprintln!("a flare over {secs} ticks, every {every}: {lays} lays again");
        assert_eq!(lays, secs / every - 1 + u32::from(secs % every != 0), "it lays again every {every} ticks until it goes out");
        assert_eq!((rd.burning(g.world.ticks()).count(), rd.killed), (0, 0), "out, and it killed nothing");
    }

    /// **A flare sets gas alight** (Direction 11-24, build variety): its
    /// token light (`flare_light`) is far too small to catch plants, but
    /// gas over `gas_burn` is fuel enough (`BigDish::ignite`, C5). On the
    /// flats map planted as in the torch test, a flare alone on the
    /// slime's edge lights nothing; the same flare a second after a gas
    /// shell there lights the cloud, and its fire kills.
    #[test]
    fn a_flare_lights_a_gas_cloud_and_alone_lights_nothing() {
        use crate::mould::larder_world::race_params;
        use crate::mould::map::Map;
        use crate::mould::plants::pack;
        let r = RoundRules::default();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Reports/larder-maps-2026-11-11/maps");
        let play = |gas: bool| {
            let mut m = Map::load(&dir, "flats").unwrap();
            m.plants = (0..m.ground.len()).map(|i| pack([0, 1, 3, 0][(i / m.w / 160).min(3)], 1.0)).collect();
            let mut g = Game::new(BigDish::with_map(race_params(3, 1, 2_000), &m), Rules::default(), 3);
            for _ in 0..10 * g.rules.tps {
                g.step();
            }
            let home = g.world.homes[0];
            let s = g.world.scale();
            let w = &g.world;
            let at = (0..w.walkers.len())
                .filter(|&k| w.lives(k))
                .map(|k| (w.walkers[k].0, w.walkers[k].1))
                .min_by(|a, b| ((a.0 / s - home.0).hypot(a.1 / s - home.1) - 30.0).abs().total_cmp(&((b.0 / s - home.0).hypot(b.1 / s - home.1) - 30.0).abs()))
                .unwrap();
            if gas {
                let mut rd = Rounds::new(parse("gas").unwrap(), r);
                rd.cast_at(&mut g, at);
                for _ in 0..g.rules.tps {
                    g.step();
                }
            }
            let mut rd = Rounds::new(parse("flare").unwrap(), r);
            let (lit0, fire0) = (g.world.burning, g.world.fire_killed);
            rd.cast_at(&mut g, at);
            let lit = g.world.burning - lit0;
            for _ in 0..3 * g.rules.tps {
                g.step();
            }
            (lit, g.world.fire_killed - fire0)
        };
        let (lit, burned) = play(false);
        assert_eq!((lit, burned), (0, 0), "a flare alone lights nothing");
        let (lit, burned) = play(true);
        eprintln!("a flare in a gas cloud: {lit} cells lit, {burned} burned in 3 s");
        assert!(lit > 0 && burned > 0, "the cloud caught and its fire killed: {lit} lit, {burned} burned");
    }

    /// **The dart** (2026-11-24): a route payload with no burst, a lure
    /// mark where it hits for `dart_secs`, counted with the flare; a fifth
    /// dart takes the oldest live one's mark off, and a mark run out is
    /// no longer counted against `dart_max`.
    #[test]
    fn a_dart_leaves_a_lure_mark_and_at_most_dart_max_live() {
        use crate::mould::larder_world::race_world;
        let c = Card::Dart;
        assert_eq!((c.kind(), c.word(), slot(c), c.cost(), c.tier()), (Kind::Payload, "dart".to_string(), Some(6), 2, 2));
        let r = RoundRules::default();
        let mut tuned = r;
        assert!(tuned.set("dart_secs", 3.0) && tuned.set("dart_max", 2.0) && (tuned.dart_secs, tuned.dart_max) == (3.0, 2));
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        g.step();
        let mut rd = Rounds::new(parse("dart").unwrap(), r);
        for k in 0..6 {
            rd.cast_at(&mut g, (100.0 + 10.0 * k as f32, 100.0));
        }
        assert_eq!((rd.cast[6], rd.darted, rd.killed, rd.batched), (6, 6, 0, 0), "no burst, nothing killed");
        let at: Vec<_> = g.lure_marks.iter().map(|m| m.at.0).collect();
        assert_eq!(at, vec![120.0, 130.0, 140.0, 150.0], "the four newest marks");
        let end = g.lure_marks[0].until;
        assert_eq!(end - g.world.ticks(), (r.dart_secs * g.rules.tps as f32) as u64);
        // Run out, they no longer count: a new dart keeps the other marks.
        let mut rd = Rounds::new(parse("dart").unwrap(), tuned);
        g.lure_marks.clear();
        rd.cast_at(&mut g, (10.0, 10.0));
        while g.world.ticks() < g.lure_marks[0].until {
            g.step();
        }
        g.lure_marks.push(LureMark { at: (1.0, 1.0), until: u64::MAX });
        rd.cast_at(&mut g, (20.0, 10.0));
        rd.cast_at(&mut g, (30.0, 10.0));
        assert!(g.lure_marks.iter().any(|m| m.at == (1.0, 1.0)), "a Lure's own mark is never taken off");
        assert_eq!(g.lure_marks.iter().filter(|m| m.until > g.world.ticks() && m.at.1 == 10.0).count(), 2);
    }

    /// **Carrion** (gun step F's first relic): off by default; on, a
    /// soldier's shot that killed `carrion_kills` leaves a lure mark where
    /// it hit, a turret's or a thinner kill none, at most `carrion_max`.
    /// And **Lasts**: a blast bullet's crater, a dart's lure and a flare's
    /// burn hold for the roll's times their rule's.
    #[test]
    fn carrion_draws_slime_to_kills_and_lasts_stretches_craters() {
        use crate::mould::larder_world::{race_world, Shot};
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        g.step();
        let shot = |at: (f32, f32), killed: u32, by: Option<usize>| Shot { from: (0.0, 0.0), to: at, hit: Some(at), killed, by, turret: None, fired: true, cast: 0, r: 1.0 };
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        g.last_shots = vec![shot((50.0, 50.0), 10, Some(0))];
        g.lure_marks.clear();
        rd.after_step(&mut g);
        assert!(g.lure_marks.is_empty() && rd.carrioned == 0, "off without the relic");
        let mut rd = Rounds::new(Vec::new(), RoundRules { carrion_secs: 3.0, carrion_max: 2, ..RoundRules::default() });
        g.last_shots = vec![shot((50.0, 50.0), 10, Some(0)), shot((60.0, 50.0), 2, Some(0)), shot((70.0, 50.0), 10, None), shot((80.0, 50.0), 3, Some(1)), shot((90.0, 50.0), 5, Some(1))];
        rd.after_step(&mut g);
        let at: Vec<f32> = g.lure_marks.iter().map(|m| m.at.0).collect();
        assert_eq!((rd.carrioned, at), (3, vec![80.0, 90.0]), "soldiers' kills of 3 or more, the newest two");
        assert_eq!(g.lure_marks[0].until - g.world.ticks(), 3 * g.rules.tps as u64);
        // Lasts.
        let r = RoundRules::default();
        let c = casts(&[Card::Ammo(Ammo { lasts: 300, ..Ammo::standard(Shell::Blast) })])[0];
        let plain = casts(&[Card::Blast])[0];
        let crater = |c: &Cast| bursts(c, (10.0, 10.0), &r, 2.0, 30.0)[0].crater;
        assert_eq!(crater(&c), 3 * crater(&plain), "a crater lasting 3x");
        let mut rd = Rounds::new(Vec::new(), r);
        g.lure_marks.clear();
        rd.cast_cards_at(&mut g, (20.0, 20.0), &[Card::Ammo(Ammo { lasts: 250, ..Ammo::standard(Shell::Dart) })]);
        assert_eq!(g.lure_marks[0].until - g.world.ticks(), (r.dart_secs * 2.5 * g.rules.tps as f32) as u64, "a dart's lure 2.5x");
    }

    /// **A sprayer's fire holds off its own squad** (Direction 11-24
    /// 12:33Z): of two Torch spots, the one whose fire would reach within
    /// `spray_fire_margin` of a soldier is held, the far one lit.
    #[test]
    fn a_sprayers_fire_holds_off_its_squad() {
        use crate::mould::larder_world::{race_world, Spray};
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        g.step();
        let me = g.soldiers.iter().find(|s| s.alive).map(|s| (s.x, s.y)).expect("a soldier");
        let sc = g.world.scale();
        let far = (me.0 + 40.0 * sc, me.1);
        g.load(crate::mould::larder_world::TURRET_DECK as usize, Some(Deck::new(&[Card::Torch])));
        g.sprays.push(Spray { from: me, spots: vec![me, far], fired: g.world.ticks(), cast: 1, sprayer: 0, laid: false });
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        rd.spray(&mut g);
        assert_eq!((rd.sprayed, rd.held_own), (2, 1), "the spot at the squad's feet held, the far one lit");
    }

    /// **A device's and a sprayer's cards all show** (dead cards,
    /// Direction 11-24 13:42Z): a device holding only a Wide pops the
    /// plain bullet where it goes off and kills, one holding only Tinder
    /// or Scorch lays its trail's disc there, and a sprayer with Tinder
    /// lays a disc at every spot. Before, each did nothing.
    #[test]
    fn shots_group_each_bullet_with_its_cards() {
        use Shot::*;
        // Wide changes the blast; Trigger makes the plain bullet carry the
        // gas; the Delay left over goes on the gun's own plain bullet.
        let (s, plain) = shots(&parse("wide+blast+trigger+plain+gas+delay").unwrap());
        assert_eq!(s, vec![Fired(0), Fired(0), Fired(1), Fired(1), Fired(1), Fired(2)]);
        assert_eq!(plain, Some(2));
        // Pierce rides on every bullet, wherever it sits.
        let (s, plain) = shots(&parse("pierce+blast+wide").unwrap());
        assert_eq!((s, plain), (vec![Every, Fired(0), Fired(1)], Some(1)));
        // A carrier with nothing after it does nothing, and adds no plain.
        let (s, plain) = shots(&parse("blast+trigger").unwrap());
        assert_eq!((s, plain), (vec![Fired(0), Idle], None));
        // So does one before the last bullet, with nothing left to carry.
        let (s, _) = shots(&parse("blast+multicast+bomb").unwrap());
        assert_eq!(s, vec![Fired(0), Idle, Fired(1)]);
        // A carrier before the last bullet carries the plain one.
        let (s, plain) = shots(&parse("trigger+blast+wide").unwrap());
        assert_eq!((s, plain), (vec![Fired(0), Fired(0), Fired(0)], Some(0)));
    }

    #[test]
    fn a_devices_and_a_sprayers_lone_cards_show() {
        use crate::mould::larder_world::{race_world, Spray};
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        for _ in 0..(g.rules.tps * 3) {
            g.step();
        }
        let at = g.core;
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        rd.cast_device_at(&mut g, at, &[Card::Wide]);
        let wide: usize = rd.pops.iter().filter(|p| p.payload == Card::Plain).map(|p| p.killed).sum();
        assert!(wide > 0, "a lone Wide pops on the slime: {wide} killed");
        for c in [Card::Tinder, Card::Scorch] {
            let mut rd = Rounds::new(Vec::new(), RoundRules::default());
            rd.cast_device_at(&mut g, at, &[c]);
            assert_eq!(rd.trailed, 1, "{c:?}: one disc where the device went off");
        }
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        rd.cast_device_at(&mut g, at, &[Card::Range]);
        assert!(rd.trailed == 0 && rd.pops.is_empty(), "a gun-only card does nothing on a device (`run::gun_only` keeps it off)");
        let sc = g.world.scale();
        g.load(crate::mould::larder_world::TURRET_DECK as usize, Some(Deck::new(&[Card::Tinder])));
        let spots: Vec<(f32, f32)> = (0..4).map(|i| (at.0 + (i as f32 * 3.0 - 4.5) * sc, at.1)).collect();
        g.sprays.push(Spray { from: (at.0, at.1 + 20.0 * sc), spots, fired: g.world.ticks(), cast: 0, sprayer: 0, laid: false });
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        rd.spray(&mut g);
        assert_eq!((rd.sprayed, rd.trailed), (4, 4), "a Tinder sprayer lays brush at every spot");
    }

    /// **Backdraft** (a relic, 11-24): off by default. On, a device's Torch
    /// lights the trodden spots (`Game::trodden`) at least `backdraft_gap`
    /// from every living soldier, newest first, at most `backdraft_max`,
    /// none older than `backdraft_secs`; a device with no Torch lights
    /// none.
    #[test]
    fn backdraft_lights_the_ground_the_squads_left() {
        use crate::mould::larder_world::race_world;
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        g.step();
        let now = g.world.ticks();
        let sc = g.world.scale();
        let me = g.soldiers.iter().find(|s| s.alive).map(|s| (s.x / sc, s.y / sc)).expect("a soldier");
        let old = now.saturating_sub(200 * g.rules.tps as u64);
        g.trodden = vec![(me.0 + 30.0, me.1, old), (me.0 + 3.0, me.1, now), (me.0 + 20.0, me.1, now), (me.0, me.1 + 20.0, now), (me.0 - 20.0, me.1, now)];
        let at = (me.0 * sc, me.1 * sc);
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        rd.cast_device_at(&mut g, at, &[Card::Torch]);
        assert_eq!(rd.backdrafts, 0, "off without the relic");
        let mut rd = Rounds::new(Vec::new(), RoundRules { backdraft_gap: 8.0, backdraft_max: 2, ..RoundRules::default() });
        rd.cast_device_at(&mut g, at, &[Card::Blast]);
        assert_eq!(rd.backdrafts, 0, "no fire, no backdraft");
        rd.cast_device_at(&mut g, at, &[Card::Torch]);
        assert_eq!(rd.backdrafts, 2, "the newest two far enough and recent enough");
    }

    /// **The element family** (2026-11-17, step D): a torch is a payload
    /// with no kill, alarm or crater of its own that lights the plants
    /// within `torch_r` (wide by `Wide`), all of them at `torch_light` 1,
    /// counted in its own slot. On the flats map fully planted, one torch
    /// on the slime in the thickest grass near the home lights the plants
    /// there and kills nothing at its cast; the fire it starts kills
    /// walkers in the seconds after (102 cells lit, 68 burned in 4 s, out
    /// within a second: the grass under a body is damp, `plants::
    /// moisture`). On the same world with no plants it lights nothing and
    /// nothing dies of fire.
    #[test]
    fn a_torch_lights_the_plants_and_the_fire_kills() {
        let r = RoundRules::default();
        let c = Card::Torch;
        assert_eq!((c.kind(), c.word(), slot(c), c.cost(), c.tier()), (Kind::Payload, "torch".to_string(), Some(7), 2, 2));
        assert_eq!(Shell::of(c).map(|s| s.special()), Some(true));
        let b = bursts(&casts(&parse("wide+torch").unwrap())[0], (40.0, 20.0), &r, 2.0, 120.0);
        assert_eq!(b.len(), 1);
        assert_eq!((b[0].kill, b[0].burn, b[0].alarm, b[0].crater, b[0].light, b[0].at), (false, false, 0.0, 0, r.torch_light, (20.0, 10.0)));
        assert!((b[0].r - r.torch_r * r.wide).abs() < 1e-4, "{} wide", b[0].r);
        let mut tuned = r;
        assert!(tuned.set("torch_r", 9.0) && tuned.set("torch_light", 0.5) && (tuned.torch_r, tuned.torch_light) == (9.0, 0.5));
        use crate::mould::larder_world::race_params;
        use crate::mould::map::Map;
        use crate::mould::plants::pack;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Reports/larder-maps-2026-11-11/maps");
        let play = |planted: bool| {
            let mut m = Map::load(&dir, "flats").unwrap();
            if planted {
                // Meadow, scrub and jungle in bands (the plants' twin test's
                // cover, with no reeds, which never catch).
                m.plants = (0..m.ground.len()).map(|i| pack([0, 1, 3, 0][(i / m.w / 160).min(3)], 1.0)).collect();
            }
            let mut g = Game::new(BigDish::with_map(race_params(3, 1, 2_000), &m), Rules::default(), 3);
            for _ in 0..10 * g.rules.tps {
                g.step();
            }
            // In thick grass: of the living walkers within 40 dish cells
            // of the home, the one with the most plants within 3 cells
            // (fire kills at `fire_kill` heat, which thin grass, or grass
            // the slime has worn, never reaches: its heat is capped by its
            // fuel, `plants::fire_step`).
            let home = g.world.homes[0];
            let s = g.world.scale();
            let w = &g.world;
            let fuel = |p: (f32, f32)| {
                let (cx, cy) = (p.0 as i64, p.1 as i64);
                let mut f = 0.0f32;
                for y in (cy - 3 * s as i64).max(0)..=(cy + 3 * s as i64).min(w.h as i64 - 1) {
                    for x in (cx - 3 * s as i64).max(0)..=(cx + 3 * s as i64).min(w.w as i64 - 1) {
                        f += w.plant.get(y as usize * w.w + x as usize).copied().unwrap_or(0.0);
                    }
                }
                f
            };
            let edge = (0..w.walkers.len())
                .filter(|&k| w.lives(k))
                .map(|k| (w.walkers[k].0, w.walkers[k].1))
                .filter(|p| (p.0 / s - home.0).hypot(p.1 / s - home.1) <= 40.0)
                .max_by(|a, b| fuel(*a).total_cmp(&fuel(*b)))
                .unwrap();
            let mut rd = Rounds::new(parse("torch").unwrap(), r);
            let lit0 = g.world.burning;
            rd.cast_at(&mut g, edge);
            let lit = g.world.burning - lit0;
            let killed_at_cast = rd.killed;
            let fire0 = g.world.fire_killed;
            for _ in 0..4 * g.rules.tps {
                g.step();
            }
            (rd.cast[7], lit, killed_at_cast, g.world.fire_killed - fire0)
        };
        let (cast, lit, at_cast, burned) = play(true);
        eprintln!("a torch on the planted flats: {lit} cells lit, {at_cast} killed at the cast, {burned} burned in 4 s");
        assert_eq!((cast, at_cast), (1, 0), "one torch, and no kill of its own");
        assert!(lit > 50, "it lit the plants: {lit}");
        assert!(burned > 0, "its fire killed walkers");
        let (cast, lit, _, burned) = play(false);
        assert_eq!((cast, lit, burned), (1, 0, 0), "no plants: nothing lit, nothing burned");
    }

    /// **Tinder lays a fuel line a fire runs along** (the element family's
    /// second card, 2026-11-17): a flight card that lays `trail_fuel`
    /// along every bullet's leg (`trails`, `trail_bursts`). On the flats
    /// map planted only in its top band, a tinder line laid across bare
    /// ground from 15 dish cells out to the slime's edge, then a torch at
    /// its outer end: the fire runs down the line to the slime and kills
    /// some of its edge (59 cells laid at scale 1, 21 lit, the fire within
    /// half a cell of the edge, 44 burned in 10 s). With no tinder the same
    /// torch lights nothing there.
    #[test]
    fn tinder_lays_a_line_that_a_fire_runs_along() {
        let r = RoundRules::default();
        let c = Card::Tinder;
        assert_eq!((c.kind(), c.word(), slot(c), c.cost(), c.tier(), Shell::of(c)), (Kind::Flight, "tinder".to_string(), None, 2, 2, None));
        assert_eq!(trails(&parse("tinder+tinder+torch").unwrap()), [0, 0, 0, 0, 2]);
        let mut line = trail_bursts([0, 0, 0, 0, 1], (0.0, 0.0), (40.0, 0.0), &r, 2.0, 120.0, 1.0);
        assert!(line.len() == 10 && line.iter().all(|b| b.fuel == r.trail_fuel && !b.kill && !b.burn && b.crater == 0 && b.r == r.trail_r), "a plain fuel disc every 2 to the leg's end");
        keep_clear(&mut line, &[(0.0, 0.0)], r.trail_fuel_gap);
        assert_eq!((line.len(), line[0].at), (8, (6.0, 0.0)), "none within `trail_fuel_gap` 6 of the soldier at the muzzle");
        let mut scorched = trail_bursts([1, 0, 0, 0, 1], (0.0, 0.0), (40.0, 0.0), &r, 2.0, 120.0, 1.0);
        keep_clear(&mut scorched, &[(0.0, 0.0)], r.trail_fuel_gap);
        assert!(scorched.len() == 10 && scorched[0].fuel == 0.0 && scorched[2].fuel == r.trail_fuel, "the scorch from the muzzle, the brush from the gap");
        // A bullet's later leg, past the gap along its flight but with a
        // soldier beside it: no brush there either.
        let mut flight = trail_bursts([0, 0, 0, 0, 1], (20.0, 0.0), (30.0, 0.0), &r, 2.0, 120.0, 1.0);
        keep_clear(&mut flight, &[(0.0, 0.0), (12.0, 1.0)], r.trail_fuel_gap);
        assert_eq!(flight.iter().map(|b| b.at.0).collect::<Vec<_>>(), vec![], "every disc of 10-15 within 6 of the soldier at 12,1");
        let mut flight = trail_bursts([0, 0, 0, 0, 1], (20.0, 0.0), (40.0, 0.0), &r, 2.0, 120.0, 1.0);
        keep_clear(&mut flight, &[(0.0, 0.0)], r.trail_fuel_gap);
        assert_eq!(flight.len(), 5, "a later leg 10-20 with the squad back at the muzzle: all laid");
        let mut tuned = r;
        assert!(tuned.set("trail_fuel", 0.6) && tuned.trail_fuel == 0.6 && tuned.set("trail_fuel_gap", 0.0) && tuned.trail_fuel_gap == 0.0);
        use crate::mould::larder_world::race_params;
        use crate::mould::map::Map;
        use crate::mould::plants::{pack, SCRUB};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Reports/larder-maps-2026-11-11/maps");
        let play = |tinder: bool| {
            let mut m = Map::load(&dir, "flats").unwrap();
            // Plants in the top 40 rows only, so the dish has a plant field
            // and the rest is bare.
            m.plants = (0..m.ground.len()).map(|i| if i / m.w < 40 { pack(0, 1.0) } else { 0 }).collect();
            let mut g = Game::new(BigDish::with_map(race_params(3, 1, 2_000), &m), Rules::default(), 3);
            for _ in 0..10 * g.rules.tps {
                g.step();
            }
            let home = g.world.homes[0];
            let s = g.world.scale();
            let w = &g.world;
            // The living walker farthest from the home within 40 dish cells:
            // the slime's edge, on bare ground.
            let edge = (0..w.walkers.len())
                .filter(|&k| w.lives(k))
                .map(|k| (w.walkers[k].0, w.walkers[k].1))
                .filter(|p| (p.0 / s - home.0).hypot(p.1 / s - home.1) <= 40.0)
                .max_by(|a, b| (a.0 / s - home.0).hypot(a.1 / s - home.1).total_cmp(&(b.0 / s - home.0).hypot(b.1 / s - home.1)))
                .unwrap();
            let (dx, dy) = (edge.0 / s - home.0, edge.1 / s - home.1);
            let d = dx.hypot(dy).max(1e-3);
            let out = (edge.0 + 15.0 * s * dx / d, edge.1 + 15.0 * s * dy / d);
            let k = burst_rules(&r.kit, g.rules.tps as f32 * g.world.fine_steps() as f32);
            let mut laid = 0;
            if tinder {
                let fine = g.rules.tps as f32 * g.world.fine_steps() as f32;
                // The whole line: `trail_bursts` lays no gap (that is `keep_clear`, in play).
                for b in trail_bursts(trails(&[Card::Tinder]), out, edge, &r, s, fine, 1.0) {
                    g.world.burst(&b, &k);
                }
                laid = g.world.plant.iter().zip(&g.world.plant_kind).filter(|&(&p, &kd)| p >= r.trail_fuel && kd == SCRUB).count();
            }
            let mut rd = Rounds::new(parse("torch").unwrap(), r);
            let lit0 = g.world.burning;
            rd.cast_at(&mut g, out);
            let lit = g.world.burning - lit0;
            let fire0 = g.world.fire_killed;
            // How far down the line from the torch the fire got: the
            // nearest charred cell to the edge, in dish cells.
            let mut reach = f32::MAX;
            for _ in 0..10 {
                for _ in 0..g.rules.tps {
                    g.step();
                }
                let w = &g.world;
                for (i, &c) in w.char.iter().enumerate() {
                    if c > 0.0 {
                        let (x, y) = ((i % w.w) as f32 / s, (i / w.w) as f32 / s);
                        reach = reach.min((x - edge.0 / s).hypot(y - edge.1 / s));
                    }
                }
            }
            let left = g.world.plant.iter().zip(&g.world.plant_kind).filter(|&(&p, &kd)| p >= 0.5 * r.trail_fuel && kd == SCRUB).count();
            (laid, lit, reach, g.world.fire_killed - fire0, left)
        };
        let (laid, lit, reach, burned, left) = play(true);
        eprintln!("tinder on the bare flats: {laid} cells laid, the torch lit {lit}, the fire got within {reach:.1} dish cells of the edge, {burned} burned in 10 s; {left} cells still half laid");
        assert!(laid > 40, "the line was laid: {laid} cells");
        assert!(lit > 20, "the torch lit the laid brush: {lit}");
        assert!(reach < 6.0, "the fire ran down the line toward the edge: {reach:.1} dish cells short");
        let (_, lit, _, burned, _) = play(false);
        assert_eq!((lit, burned), (0, 0), "no tinder on bare ground: nothing lit, nothing burned");
    }

    /// **A flare moves the slime by its own alarm rule** (the route
    /// family, 2026-11-17): on the race world warmed 20 s, a flare at the
    /// edge of the body. A flinching mould (`BigParams::flinch` 0.9, shape
    /// C's) has fewer walkers within 12 dish cells 2 s later than with no
    /// flare; a mould that walks to alarm (the Swarmer's `alarm_keep` 0.98,
    /// `alarm_weight` 3) has more.
    #[test]
    fn a_flare_pushes_a_flinching_mould_and_draws_a_swarmer() {
        use crate::mould::larder_world::race_world;
        let near = |flare: bool, swarm: bool| {
            let mut d = race_world(1, 2, 5_000);
            if swarm {
                (d.p.alarm_keep, d.p.alarm_weight) = (0.98, 3.0);
            } else {
                d.p.flinch = 0.9;
                d.p = d.p.flinched();
            }
            let mut g = Game::new(d, Rules::default(), 1);
            let tps = g.rules.tps;
            for _ in 0..20 * tps {
                g.step();
            }
            // Thin slime: of every 25th living walker, the one with
            // nearest 60 others within 12 dish cells (the same spot with
            // and without the flare, as the game is the same to here).
            let w = &g.world;
            let r = 12.0 * w.scale();
            let living: Vec<usize> = (0..w.walkers.len()).filter(|&k| w.lives(k)).collect();
            let around = |p: (f32, f32)| living.iter().filter(|&&k| (w.walkers[k].0 - p.0).hypot(w.walkers[k].1 - p.1) <= r).count();
            let at = living.iter().step_by(25).map(|&k| (w.walkers[k].0, w.walkers[k].1)).min_by_key(|&p| around(p).abs_diff(60)).unwrap();
            let mut rd = Rounds::new(parse("flare").unwrap(), RoundRules::default());
            if flare {
                rd.cast_at(&mut g, at);
            }
            for _ in 0..2 * tps {
                g.step();
                rd.after_step(&mut g);
            }
            let r = 12.0 * g.world.scale();
            let w = &g.world;
            (0..w.walkers.len()).filter(|&k| w.lives(k) && (w.walkers[k].0 - at.0).hypot(w.walkers[k].1 - at.1) <= r).count()
        };
        let (calm, flinch) = (near(false, false), near(true, false));
        let (still, swarm) = (near(false, true), near(true, true));
        eprintln!("within 12 cells 2 s on: flinching {calm} -> {flinch} with a flare, swarmer {still} -> {swarm}");
        assert!(flinch * 10 < calm * 9, "a flinching mould backs off a flare: {calm} -> {flinch}");
        assert!(swarm * 10 > still * 11, "a swarmer floods to it: {still} -> {swarm}");
    }

    #[test]
    fn trail_cards_lay_discs_along_the_leg_and_cast_nothing() {
        let r = RoundRules::default();
        let round = parse("scorch+bait+bait+mist").unwrap();
        assert!(casts(&round).is_empty());
        assert_eq!(trails(&round), [1, 2, 1, 0, 0]);
        // A 9-dish-cell leg at scale 2: a disc every 2 cells, the last on the end.
        let b = trail_bursts(trails(&round), (2.0, 4.0), (20.0, 4.0), &r, 2.0, 30.0, 1.0);
        assert_eq!(b.len(), 5);
        assert_eq!(b.last().unwrap().at, (10.0, 2.0));
        let one = b[0];
        assert!(!one.kill && one.burn && one.gas == 0 && one.fling == 0.0, "scorch burns, counted later");
        let cold = RoundRules { trail_burn: false, ..r };
        assert!(!trail_bursts([1, 0, 0, 0, 0], (0.0, 0.0), (9.0, 0.0), &cold, 1.0, 30.0, 1.0)[0].burn);
        assert!(!trail_bursts([0, 1, 1, 0, 0], (0.0, 0.0), (9.0, 0.0), &r, 1.0, 30.0, 1.0)[0].burn, "only scorch burns");
        assert_eq!(one.crater, (r.trail_crater_secs * 30.0) as u16);
        assert!((one.bait - 2.0 * r.trail_bait).abs() < 1e-4 && one.alarm == 0.0 && (one.r - r.trail_r * 2f32.sqrt()).abs() < 1e-5, "two baits: twice the scent, over the wider disc");
        assert!((one.cloud - r.trail_cloud).abs() < 1e-6 && one.crater_r == r.trail_r);
        assert!(trail_bursts([0; TRAILS], (0.0, 0.0), (9.0, 0.0), &r, 1.0, 30.0, 1.0).is_empty());
        // Smother wipes the scent and calms its line (2026-11-22); no
        // other trail calms.
        let calm = trail_bursts([0, 0, 0, 1, 0], (0.0, 0.0), (9.0, 0.0), &r, 1.0, 30.0, 1.0);
        assert!(calm.iter().all(|b| b.smother && b.mind == big::MIND_STILL as u8 && !b.kill));
        assert_eq!(one.mind, 0);
    }

    /// A mist round on the CPU world: the bullets' flight lays a real cloud
    /// and nothing is cast or paid for (the race world has the kit's cloud
    /// only once a burst brings `BurstRules::gas_keep`, so the trail turns it on).
    #[test]
    fn a_mist_round_lays_a_cloud_along_the_flight() {
        use crate::mould::larder_world::{race_world, Cmd, Order};
        let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
        for k in 0..g.soldiers.len() {
            assert!(g.apply(Cmd::Order(k, Order::Attack)));
        }
        let mut rd = Rounds::new(parse("mist").unwrap(), RoundRules::default());
        while g.time() < 20.0 && rd.trailed == 0 {
            g.step();
            rd.after_step(&mut g);
        }
        assert!(rd.trailed > 0, "the squad's bullets laid a trail");
        assert!(g.world.gas_cloud.iter().any(|&v| v > 0.0), "the trail is a real cloud");
        assert_eq!(rd.cast, [0; 8], "a trail casts nothing");
    }

    /// **Split pieces carry a status shell's hit** (Direction 11-24, build
    /// variety): a split gas, germ or Mind bullet's pieces each cast that
    /// payload where they land, over `split_r` of its disc
    /// (`Rounds::pieces`), so Split spreads a status over a bigger patch;
    /// a split blast's pieces cast nothing (a kill stays one per bullet),
    /// and so does a split plain round.
    #[test]
    fn split_pieces_carry_a_status_shell_and_not_a_blast() {
        use crate::mould::larder_world::{race_world, Cmd, Order};
        assert!(spreads(Card::Gas) && spreads(Card::Germ) && spreads(Card::Still) && !spreads(Card::Blast) && !spreads(Card::Plain) && !spreads(Card::Flare));
        let run = |round: &str| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            for k in 0..g.soldiers.len() {
                assert!(g.apply(Cmd::Order(k, Order::Attack)));
            }
            let mut rd = Rounds::new(parse(round).unwrap(), RoundRules::default());
            while g.time() < 30.0 && rd.pieces == 0 {
                g.step();
                rd.after_step(&mut g);
            }
            rd.pieces
        };
        let gas = run("split+gas");
        eprintln!("split gas: {gas} pieces cast by 30 s");
        assert!(gas > 0, "the pieces cast gas");
        assert_eq!((run("split+blast"), run("split")), (0, 0), "a blast's or a plain round's pieces cast nothing");
    }

    /// **A blast hurts your own** (2026-11-18, `RoundRules::blast_hurt`):
    /// a blast cast on a soldier takes `blast_hurt` off it and every other
    /// soldier inside its kill disc, and none outside it; at 0 it hurts
    /// no one.
    #[test]
    fn a_blast_hurts_the_soldiers_in_its_disc() {
        use crate::mould::larder_world::race_world;
        let run = |hurt: f32| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            let at = (g.soldiers[0].x, g.soldiers[0].y);
            let mut rd = Rounds::new(parse("blast").unwrap(), RoundRules { blast_hurt: hurt, ..RoundRules::default() });
            let reach = rd.rules.kit.blast_r * g.world.scale();
            let inside: Vec<bool> = g.soldiers.iter().map(|s| (s.x - at.0).hypot(s.y - at.1) <= reach).collect();
            rd.cast_at(&mut g, at);
            (inside, g.soldiers.iter().map(|s| s.hp).collect::<Vec<f32>>(), rd.blast_hits)
        };
        let (inside, hp, hits) = run(40.0);
        let full = Rules::default().hp;
        assert!(inside[0] && hits as usize == inside.iter().filter(|&&i| i).count(), "every soldier in the disc is hit: {hits}, {inside:?}");
        for (i, h) in inside.iter().zip(&hp) {
            assert_eq!(*h, if *i { full - 40.0 } else { full }, "{inside:?} {hp:?}");
        }
        let (_, hp, hits) = run(0.0);
        assert!(hits == 0 && hp.iter().all(|&h| h == full), "off hurts no one");
        // Fired on its own (`Rounds::auto`, 2026-11-19), a blast or gas
        // that would reach a soldier is held, and one well clear goes off.
        for round in ["blast", "gas"] {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            let at = (g.soldiers[0].x, g.soldiers[0].y);
            let mut rd = Rounds::new(parse(round).unwrap(), RoundRules::default());
            rd.auto = true;
            rd.cast_at(&mut g, at);
            assert!(rd.held_own == 1 && rd.pops.is_empty() && rd.blast_hits == 0, "{round}: held at the squad's feet");
            let far = (at.0 + 60.0 * g.world.scale(), at.1);
            assert!(g.soldiers.iter().all(|s| (s.x - far.0).hypot(s.y - far.1) > 30.0 * g.world.scale()));
            rd.cast_at(&mut g, far);
            assert!(rd.held_own == 1 && !rd.pops.is_empty(), "{round}: cast clear of the squad");
        }
    }

    /// A soldier's own Torch on auto-fire (`RoundRules::own_fire_margin`,
    /// 2026-12-10): at the squad's feet it still goes off, without its
    /// fire; well clear it lights; aimed (not auto) it lights anywhere.
    #[test]
    fn an_auto_torch_lights_no_fire_at_the_squads_feet() {
        use crate::mould::larder_world::race_world;
        let lit = |auto: bool, far: bool| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            let mut at = (g.soldiers[0].x, g.soldiers[0].y);
            if far {
                at.0 += 60.0 * g.world.scale();
            }
            let mut rd = Rounds::new(parse("torch").unwrap(), RoundRules::default());
            rd.auto = auto;
            rd.cast_at(&mut g, at);
            assert_eq!(rd.pops.len(), 1, "the cast goes off");
            (rd.pops[0].burst.light > 0.0, rd.unlit_own)
        };
        assert_eq!(lit(true, false), (false, 1), "auto, at the feet: no fire");
        assert_eq!(lit(true, true), (true, 0), "auto, well clear: fire");
        assert_eq!(lit(false, false), (true, 0), "aimed: fire anywhere");
    }

    /// Scorch burns (owner, 2026-11-14 08:41Z): the slime on a scorch
    /// bullet's flight dies, counted in the game's kills, and more dies
    /// than the plain bullets alone kill on the same seed.
    #[test]
    fn a_scorch_round_burns_the_slime_on_the_line() {
        use crate::mould::larder_world::{race_world, Cmd, Order};
        let run = |round: &str| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            for k in 0..g.soldiers.len() {
                assert!(g.apply(Cmd::Order(k, Order::Attack)));
            }
            let mut rd = Rounds::new(parse(round).unwrap(), RoundRules::default());
            while g.time() < 20.0 && g.end.is_none() {
                g.step();
                rd.after_step(&mut g);
            }
            (rd.burned, g.killed)
        };
        let (burned, killed) = run("scorch");
        let (none, plain) = run("none");
        assert_eq!(none, 0);
        assert!(burned > 0 && killed > plain, "burned {burned}, killed {killed} vs plain {plain}");
    }

    /// The squad owns the gun and its cards (owner 11-14 16:46Z): a squad
    /// loaded with its own deck (`Cmd::Load`) casts and flies those cards
    /// and no other squad does; both halves of a split carry the cards
    /// (owner 18:05Z); unloaded, a squad fires the army's round again.
    #[test]
    fn a_squad_with_its_own_cards_casts_them_and_the_army_does_not() {
        use crate::mould::larder_world::{race_world, Cmd, Order};
        let mut g = Game::new(race_world(1, 2, 5_000), Rules { squads: true, ..Rules::default() }, 1);
        let rd = Rounds::new(Vec::new(), RoundRules::default());
        assert!(g.apply(Cmd::Load(0, Some(Deck::new(&parse("pierce+range+blast").unwrap())))));
        assert_eq!(rd.casts_of(&g, 0).len(), 1);
        assert_eq!((g.mods(0).pierce, g.mods(0).reach), (1, 1));
        assert!((g.gun_range(0) - 2.0 * g.rules.range).abs() < 1e-4, "its range card doubles its reach");
        let m = g.middle(0).unwrap();
        let b = g.split(0, (m.0 + 30.0, m.1)).expect("a split");
        assert_eq!(rd.cards_of(&g, 0), parse("pierce+range+blast").unwrap(), "the half left behind keeps the cards");
        assert_eq!(rd.cards_of(&g, b), parse("pierce+range+blast").unwrap(), "the new half carries a copy");
        assert!(g.apply(Cmd::Load(b as u8, None)));
        assert_eq!(rd.cards_of(&g, 0), parse("pierce+range+blast").unwrap(), "a copy: unloading one half leaves the other's");
        assert!(rd.casts_of(&g, b).is_empty() && g.mods(b) == BulletMods::default(), "unloaded: the army's plain round");
        assert_eq!(g.gun_range(b), g.rules.range);
        // In play: squad 0's hits cast blasts; with no deck nobody's do.
        let blasts = |own: bool| {
            let mut g = Game::new(race_world(1, 2, 5_000), Rules::default(), 1);
            let mut rd = Rounds::new(Vec::new(), RoundRules::default());
            if own {
                g.apply(Cmd::Load(0, Some(Deck::new(&[Card::Blast]))));
                // This test runs its own `Rounds` to look between a step and its
                // casts, so the game's own (`Game::gear`, 11-20) stays off.
                g.gear = false;
            }
            for k in 0..g.soldiers.len() {
                g.apply(Cmd::Order(k, Order::Attack));
            }
            while g.time() < 15.0 && g.end.is_none() {
                g.step();
                rd.after_step(&mut g);
            }
            rd.cast[0]
        };
        assert_eq!(blasts(false), 0);
        assert!(blasts(true) > 0, "the loaded squad blasts");
        assert_eq!(Cmd::parse(&Cmd::Load(3, Some(Deck::new(&[Card::Wide, Card::Blast]))).to_line()), Some(Cmd::Load(3, Some(Deck::new(&[Card::Wide, Card::Blast])))));
        assert_eq!(Cmd::parse(&Cmd::Load(3, None).to_line()), Some(Cmd::Load(3, None)));
        assert_eq!(Cmd::parse(&Cmd::Load(1, Some(Deck::default())).to_line()), Some(Cmd::Load(1, Some(Deck::default()))), "an empty deck: plain, not the army's");
    }

    #[test]
    fn flight_cards_ride_every_bullet_and_cast_nothing() {
        let r = RoundRules::default();
        let round = parse("pierce+split+split+blast").unwrap();
        let f = flight(&round);
        assert_eq!((f.pierce, f.split, f.reach, f.rate, f.casts), (1, 2, 0, 0, 1));
        assert_eq!(f.ammo[0], Ammo::standard(Shell::Blast), "the blast card fires a standard blast bullet");
        let f = flight(&parse("range+range+pierce").unwrap());
        assert_eq!((f.pierce, f.split, f.reach, f.rate, f.casts), (1, 0, 2, 0, 0));
        assert_eq!(casts(&round).len(), 1);
        assert_eq!(casts(&parse("split").unwrap()), vec![]);
        assert_eq!(flight(&parse("blast+wide+gas+quiet").unwrap()).casts as usize, casts(&parse("blast+wide+gas+quiet").unwrap()).len());
        let mut g = Game::new(BigDish::new(race_params(1, 1, 500)), Rules::default(), 1);
        Rounds::new(round, r).arm(&mut g);
        assert_eq!(g.bullet_mods, flight(&parse("pierce+split+split+blast").unwrap()));
        assert_eq!(g.gun_range(0), g.rules.range);
        Rounds::new(parse("range+blast").unwrap(), r).arm(&mut g);
        assert!((g.gun_range(0) - g.rules.range * (1.0 + g.rules.range_card)).abs() < 1e-4, "one Range card stretches the reach");
    }

    /// Exit test 5 (2026-11-22): a modifier on the plain bullet gives it
    /// a pop, a kill sized by the shot's own strike (a quarter wider a
    /// Wide, a little smaller an echo, split a Scatter), and the bare
    /// plain bullet still makes none (its kill is the strike).
    #[test]
    fn a_modifier_gives_the_plain_bullet_a_pop() {
        let r = RoundRules::default();
        let (at, strike, scale) = ((40.0, 20.0), 5.0, 2.0);
        let pop = |deck: &str| plain_bursts(&casts(&parse(deck).unwrap())[0], at, strike, &r, scale);
        assert!(plain_bursts(&casts(&[Card::Plain])[0], at, strike, &r, scale).is_empty(), "a bare plain bullet pops nothing");
        assert!(bursts(&casts(&parse("wide").unwrap())[0], at, &r, scale, 120.0).is_empty(), "the pop is plain_bursts' alone");
        let w = pop("wide");
        assert_eq!(w.len(), 1);
        assert!(w[0].kill && w[0].alarm == 0.0 && w[0].crater == 0 && w[0].light == 0.0 && w[0].at == (20.0, 10.0), "{:?}", w[0]);
        assert!((w[0].r - strike / scale * r.plain_wide).abs() < 1e-4, "a Wide pop is wider than the strike: {}", w[0].r);
        assert!(pop("wide+wide")[0].r > w[0].r, "two Wides wider still");
        assert_eq!(pop("scatter").len(), r.scatter_n, "a Scatter splits it");
        for deck in ["delay", "thick"] {
            let b = pop(deck);
            assert!(b.len() == 1 && b[0].kill && (b[0].r - strike / scale * r.plain_pop).abs() < 1e-4, "{deck}: {b:?}");
        }
    }

    #[test]
    fn modifiers_and_triggers_go_to_the_next_payload() {
        let round = parse("wide+blast+thick+gas").unwrap();
        let c = casts(&round);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].payload, c[0].wide, c[0].trigger), (Card::Blast, 1, None));
        assert_eq!((c[1].payload, c[1].wide, c[1].trigger), (Card::Gas, 0, Some(Card::Thick)));
        // Modifiers after the last payload work on a plain bullet
        // (2026-11-20); a carrier there carries nothing.
        let c = casts(&parse("blast+quiet").unwrap());
        assert_eq!((c.len(), c[1].payload, c[1].quiet), (2, Card::Plain, true));
        assert_eq!(casts(&parse("blast+trigger").unwrap()), casts(&parse("blast").unwrap()));
        let c = casts(&parse("wide").unwrap());
        assert_eq!((c.len(), c[0].payload, c[0].wide), (1, Card::Plain, 1), "a lone Wide widens the plain bullet");
        // A round reads up to `MAX_SLOTS` (a rolled gun's most, 6); the
        // rifle's 4 is `fit`'s to check.
        assert!(parse("blast+blast+blast+blast+blast+blast+blast").is_none());
        let five = parse("blast+blast+blast+blast+blast").unwrap();
        assert_eq!(fit(five, 99).err().map(|o| o.cards), Some(5));
        assert_eq!(name(&round), "wide+blast+thick+gas");
    }

    #[test]
    fn scatter_splits_a_payload_and_quiet_lays_no_alarm() {
        let r = RoundRules::default();
        let c = casts(&parse("scatter+quiet+blast").unwrap())[0];
        let b = bursts(&c, (100.0, 100.0), &r, 2.0, 30.0);
        assert_eq!(b.len(), r.scatter_n);
        assert!(b.iter().all(|b| b.alarm == 0.0 && b.r < r.kit.blast_r && b.kill));
        let loud = bursts(&casts(&parse("blast").unwrap())[0], (100.0, 100.0), &r, 2.0, 30.0);
        assert_eq!(loud.len(), 1);
        assert!(loud[0].alarm > 0.0);
    }

    use crate::mould::big::BigDish;
    use crate::mould::kit::{Kit, Tool};
    use crate::mould::larder_world::{race_params, Cmd, Order, Rules};

    fn game(seed: u64) -> Game<BigDish> {
        let mut w = BigDish::new(race_params(seed, 2, 3000));
        w.threads = 1;
        let mut g = Game::new(w, Rules::default(), seed);
        for _ in 0..30 {
            g.step();
        }
        g
    }

    #[test]
    fn a_blast_burst_is_a_kit_blast() {
        // The squad toolkit thread's ask (11-12 16:15Z): a burst and a kit
        // blast leave the same dish on the same seed, so the switch to the
        // shared burst list can be checked.
        let (mut a, mut b) = (game(3), game(3));
        assert_eq!(a.world.hash(), b.world.hash(), "two games of one seed differ");
        let s = a.soldiers[0];
        let p = (s.x + 4.0, s.y);
        let mut kit = Kit::new(KitRules { carry_max: 0, ..KitRules::default() });
        assert!(kit.use_tool(&mut a, Tool::Blast(p)));
        let r = RoundRules { kit: kit.rules, ..RoundRules::default() };
        let fine = b.rules.tps as f32 * b.world.p.substeps as f32;
        let c = casts(&[Card::Blast])[0];
        let k = burst_rules(&r.kit, fine);
        let killed: usize = bursts(&c, p, &r, b.world.p.scale as f32, fine).iter().map(|x| b.world.burst(x, &k).killed as usize).sum();
        assert_eq!(killed, kit.killed[0]);
        // The larder smells of the bank, so both pay the kit's price (a
        // round's cast is free since 18:38Z; the kit's tools still cost).
        b.bank -= r.kit.blast_price;
        assert_eq!(a.bank, b.bank);
        assert_eq!(a.world.hash(), b.world.hash());
        assert_eq!(a.world.scorch, b.world.scorch);
        for _ in 0..20 {
            a.step();
            b.step();
        }
        assert_eq!(a.world.hash(), b.world.hash());
    }

    /// **A bomb** (11-14): it kills a small core, and the live mould in its
    /// ring flies straight out from the centre, lands within its flight,
    /// and lives on there: the body is cut and spread at once.
    #[test]
    fn a_bomb_flings_its_rim_and_the_flung_live_on() {
        use crate::mould::big::{LIFE_SPORE, LIFE_WALKER};
        let mut g = game(3);
        let d = &g.world;
        let (mut x, mut y, mut m) = (0.0, 0.0, 0.0);
        for (j, &(wx, wy, _)) in d.walkers.iter().enumerate() {
            if d.lives(j) {
                (x, y, m) = (x + wx, y + wy, m + 1.0);
            }
        }
        let p = (x / m, y / m);
        let r = RoundRules::default();
        let fine = g.rules.tps as f32 * g.world.p.substeps as f32;
        let c = casts(&[Card::Bomb])[0];
        let k = r.burst_rules(fine);
        let b = bursts(&c, p, &r, g.world.p.scale as f32, fine);
        assert_eq!(b.len(), 1);
        let living = World::living(&g.world);
        let from = g.world.walkers.clone();
        let out = g.world.burst(&b[0], &k);
        let flung: Vec<usize> = (0..from.len()).filter(|&j| g.world.flung.get(j) == Some(&true)).collect();
        assert!(out.killed > 10 && out.flung as usize == flung.len() && flung.len() > 50, "killed {}, flung {}", out.killed, out.flung);
        assert!(flung.iter().all(|&j| g.world.life[j] == LIFE_SPORE), "the flung are in flight");
        let dist = |q: (f32, f32, f32)| (q.0 - p.0).hypot(q.1 - p.1);
        let ring = b[0].fling * g.world.p.scale as f32;
        // Their flight, then a few ticks to land on a free cell.
        for _ in 0..(r.bomb_secs * g.rules.tps as f32) as usize + 6 {
            g.step();
        }
        let landed = flung.iter().filter(|&&j| !g.world.flung[j] && g.world.life[j] == LIFE_WALKER).count();
        let out_far = flung.iter().filter(|&&j| dist(g.world.walkers[j]) > dist(from[j]) + 1.0).count();
        let beyond = flung.iter().filter(|&&j| g.world.lives(j) && dist(g.world.walkers[j]) > ring).count();
        eprintln!("bomb: killed {}, flung {}, landed {landed}, {out_far} further out, {beyond} beyond the ring; living {living} then {}", out.killed, flung.len(), World::living(&g.world));
        assert!(landed * 10 >= flung.len() * 9, "{landed} of {} landed", flung.len());
        assert!(out_far * 10 >= flung.len() * 8, "{out_far} of {} thrown outward", flung.len());
        assert!(beyond * 4 >= flung.len(), "{beyond} of {} landed beyond the ring", flung.len());
    }

    /// No recharge (owner 18:05Z: "It has a rate of fire. It never has to
    /// stop to recharge or switch to regular bullets"): every shot a
    /// soldier fires carries the next cast in turn, a scattergun's whole
    /// fan the same one, and every slime hit casts what its bullet
    /// carries. Lodged casts go off later.
    #[test]
    fn every_shot_fires_the_next_card_in_turn_and_the_gun_never_recharges() {
        use crate::mould::guns::GunKind;
        // On the attack, so the squad meets the mould whatever its shots'
        // timing (with bullets, 11-13, Defend on seed 2 hit only the thin
        // edge: ten casts, none killing).
        let attack = |g: &mut Game<BigDish>| {
            g.bank = 1.0e9;
            for k in 0..g.soldiers.len() {
                g.apply(Cmd::Order(k, Order::Attack));
            }
        };
        for scatter in [false, true] {
            let mut g = game(2);
            attack(&mut g);
            if scatter {
                g.apply(Cmd::Arm(0, Some(GunKind::Scatter.average())));
            }
            let mut rd = Rounds::new(parse("blast+wide+gas").unwrap(), RoundRules::default());
            rd.arm(&mut g);
            // Each soldier's shots, a frame at a time, by the cast they carry.
            let mut seq: Vec<Vec<u8>> = vec![Vec::new(); g.soldiers.len()];
            let mut hits = [0u32; 2];
            let (mut legs, mut fans) = (0, 0);
            for _ in 0..15 * 30 {
                g.step();
                rd.after_step(&mut g);
                let mut now: Vec<Vec<u8>> = vec![Vec::new(); g.soldiers.len()];
                for s in &g.last_shots {
                    if let (Some(k), true) = (s.by, s.fired) {
                        now[k].push(s.cast);
                    }
                    if s.hit.is_some() && s.by.is_some() && s.cast > 0 {
                        hits[s.cast as usize - 1] += 1;
                    }
                }
                for (k, v) in now.into_iter().enumerate().filter(|(_, v)| !v.is_empty()) {
                    assert!(v.iter().all(|&c| c == v[0]), "soldier {k}'s fan carries one cast: {v:?}");
                    legs += v.len();
                    fans += 1;
                    seq[k].push(v[0]);
                }
            }
            assert!(fans > 0 && rd.cast[0] > 0 && rd.cast[1] + rd.unsupported > 0, "cast {:?}", rd.cast);
            if scatter {
                assert!(legs >= 3 * fans, "the scattergun's fan: {legs} bullets in {fans} shots");
            }
            for (k, v) in seq.iter().enumerate() {
                assert!(v.iter().all(|&c| c == 1 || c == 2), "soldier {k}: never a plain shot: {v:?}");
                assert!(v.windows(2).all(|w| w[1] == 3 - w[0]), "soldier {k}: blast, gas, blast, ...: {v:?}");
            }
            // Every hit cast what its bullet carried, recharge or none.
            assert_eq!(rd.cast[0], hits[0], "a blast on every blast bullet's hit");
            assert_eq!(rd.cast[1] + rd.unsupported, hits[1]);
            assert!(rd.killed > 0, "cast {:?} pops {:?}", rd.cast, &rd.pops[..rd.pops.len().min(3)]);
            // The old recharge (2 s, plus 1 a payload and 1 for Wide) let
            // a soldier cast at most 2 a 5 s, 12 in these 30 s.
            if !scatter {
                assert!(rd.cast[0] + rd.cast[1] > 12 * g.soldiers.len() as u32 / 2, "{:?} casts from {} soldiers", rd.cast, g.soldiers.len());
            }
            eprintln!("scatter {scatter}: {fans} shots, {legs} bullets, cast {:?}, killed {}", rd.cast, rd.killed);
        }
        // A lodged cast goes off later, every one a blast.
        let mut h = game(2);
        attack(&mut h);
        let mut lodged = Rounds::new(parse("delay+blast").unwrap(), RoundRules::default());
        for _ in 0..15 * 30 {
            h.step();
            lodged.after_step(&mut h);
        }
        assert!(lodged.cast[0] > 0 && lodged.pops.iter().all(|p| p.payload == Card::Blast));
        // (Or held: a blast going off by the squad, `RoundRules::blast_margin`.)
        assert!(lodged.pops.len() as u32 + lodged.waiting() as u32 + lodged.dropped + lodged.held_own >= lodged.cast[0]);
        // Firing is free (owner 18:38Z: "The bank is just to build the
        // gun"): an empty bank still blasts, and the round spends none.
        let mut p = game(2);
        attack(&mut p);
        p.bank = 0.0;
        let mut free = Rounds::new(vec![Card::Blast], RoundRules::default());
        // 20 s, was 10: with organic starts (2026-11-15, `start_shape`) seed
        // 2's squad had cast no blast by 10 s, the mould's edge lying
        // elsewhere; the claim is about the bank, not the walk.
        for _ in 0..15 * 20 {
            p.step();
            free.after_step(&mut p);
        }
        assert!(free.cast[0] > 0, "an empty bank blasts");
        assert_eq!(p.bank, 0.0, "and pays nothing for it");
    }

    /// Rolled bullets (owner 16:46Z; payloads are bullets, 18:05Z): a
    /// bullet card's damage widens the strike (area as damage) and its
    /// payload's burst, its speed, range and spread scale the gun's, and
    /// it writes and reads back as text in a round.
    #[test]
    fn a_bullet_cards_numbers_ride_its_shots() {
        let slug = Ammo { shell: Shell::Plain, set: Set::Slug, depth: 1, damage: 200, speed: 50, range: 50, spread: 100, cost: 2, lasts: 100 };
        let fast = Ammo { shell: Shell::Blast, set: Set::Needle, depth: 1, damage: 400, speed: 200, range: 150, spread: 50, cost: 5, lasts: 100 };
        let round = vec![Card::Ammo(slug), Card::Wide, Card::Ammo(fast)];
        assert_eq!(parse(&name(&round)), Some(round.clone()), "{}", name(&round));
        assert_eq!(cost(&round), 2 + 2 + 5);
        let c = casts(&round);
        assert_eq!((c.len(), c[0].payload, c[1].payload, c[1].wide), (2, Card::Plain, Card::Blast, 1));
        let r = RoundRules::default();
        assert!(bursts(&c[0], (50.0, 50.0), &r, 2.0, 30.0).is_empty(), "a plain bullet casts nothing");
        let b = bursts(&c[1], (50.0, 50.0), &r, 2.0, 30.0);
        assert!((b[0].r - r.kit.blast_r * r.wide * 2.0).abs() < 1e-4, "damage 40: a blast twice as wide, then Wide: {}", b[0].r);
        // In play: the slug's bullets fly at half speed, half range, with
        // a wider strike; the blast needle's at twice the speed.
        let mut g = game(2);
        g.bank = 1.0e9;
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Attack));
        }
        g.apply(Cmd::Load(0, Some(Deck::new(&round))));
        let strike = (g.rules.strike * g.world.scale()).min(crate::mould::squad::R_MAX);
        let reach = g.gun_range(0) * g.world.scale();
        let mut seen = [0; 2];
        for _ in 0..15 * 20 {
            g.step();
            for b in g.bullets.iter().filter(|b| b.by.is_some()) {
                match b.cast {
                    1 => {
                        seen[0] += 1;
                        assert_eq!(b.speed, 0.5);
                        assert!((b.r - (strike * 2f32.sqrt()).min(crate::mould::squad::R_MAX)).abs() < 1e-4 && b.r > strike, "a wider strike: {} against {strike}", b.r);
                        assert!(b.left <= 0.5 * reach + 1e-3, "half the range: {} of {reach}", b.left);
                    }
                    2 => {
                        seen[1] += 1;
                        assert_eq!(b.speed, 2.0);
                    }
                    // A blast needle past its burst flies on with no cast
                    // (one burst per bullet, 2026-11-20).
                    0 => assert!(b.speed == 2.0 && b.pierce < crate::mould::bullets::NEEDLE_PIERCE, "only a needle past its burst flies on with no cast: {b:?}"),
                    c => panic!("a plain bullet from a loaded squad: cast {c}"),
                }
            }
        }
        assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    }

    /// A plain bullet of `set` at standard numbers: only its shape differs.
    fn plain(set: Set) -> Card {
        Card::Ammo(Ammo { set, ..Ammo::standard(Shell::Plain) })
    }

    /// **A Pull on a turret's shot drags toward that turret** (2026-11-16,
    /// the independent review: with no shooter id it shoved away along the
    /// shot's line): the push heads from the hit to the gun it is given.
    #[test]
    fn a_pull_heads_for_the_gun_that_fired() {
        let mut g = game(1);
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        let c = casts(&parse("pull+plain").unwrap())[0];
        let sc = g.world.scale();
        let hit = (40.0 * sc, 40.0 * sc);
        // A turret 30 cells straight "down" from the hit, the shot flying
        // across: the pull must head for the turret, not along the shot.
        let gun = (40.0 * sc, 70.0 * sc);
        rd.shove(&mut g, hit, (1.0, 0.0), 2.0, c.ammo.set.shape(), &c, Some(gun));
        let a = rd.queued.first().and_then(|q| q.0.push).expect("a push");
        assert!((a - std::f32::consts::FRAC_PI_2).abs() < 1e-3, "heading {a}");
        assert_eq!(rd.queued_turret, vec![false]);
    }

    fn attacking(seed: u64) -> Game<BigDish> {
        let mut g = game(seed);
        g.bank = 1.0e9;
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Attack));
        }
        g
    }

    /// **Each set has its own shape** (2026-11-16, the gun-system review's
    /// step A): a needle flies on through two more slime hits, buckshot
    /// fires a fan of four pellets half a strike's radius each, a slug
    /// shoves where it hits; the standard bullet is as it was.
    #[test]
    fn each_set_has_its_own_shape() {
        let r = RoundRules::default();
        let round: Vec<Card> = Set::ALL.into_iter().map(plain).collect();
        let mut g = attacking(2);
        // The plain rifle's strike (`LeadRules::auto` 0), as written.
        g.rules.lead.auto = 0.0;
        g.apply(Cmd::Load(0, Some(Deck::new(&round))));
        // This test runs its own `Rounds` to look between a step and its
        // casts, so the game's own (`Game::gear`, 11-20) stays off.
        g.gear = false;
        let mut rd = Rounds::new(Vec::new(), r);
        let strike = (g.rules.strike * g.world.scale()).min(crate::mould::squad::R_MAX);
        // By set (cast 1 standard, 2 slug, 3 needle, 4 buckshot): shots
        // fired (a soldier's frame), bullets fired, slime hits.
        let (mut shots, mut bullets, mut hits) = ([0u32; 4], [0u32; 4], [0u32; 4]);
        for _ in 0..15 * 30 {
            g.step();
            let mut now = vec![[0u32; 4]; g.soldiers.len()];
            for s in g.last_shots.iter().filter(|s| s.by.is_some()) {
                let c = s.cast as usize - 1;
                if s.fired {
                    now[s.by.unwrap()][c] += 1;
                    bullets[c] += 1;
                    let want = if c == 3 { 0.5 * strike } else { strike };
                    assert!((s.r - want).abs() < 1e-4, "set {c}: r {} against {want}", s.r);
                }
                if s.hit.is_some() {
                    hits[c] += 1;
                }
            }
            for n in now {
                for c in 0..4 {
                    shots[c] += (n[c] > 0) as u32;
                    // A rifle fires one bullet a shot; buckshot four.
                    assert!(n[c] == 0 || n[c] == if c == 3 { 4 } else { 1 }, "set {c}: {} bullets in a shot", n[c]);
                }
            }
            for b in g.bullets.iter().filter(|b| b.by.is_some() && b.fresh) {
                assert_eq!(b.pierce, if b.cast == 3 { 2 } else { 0 }, "{b:?}");
            }
            rd.after_step(&mut g);
        }
        eprintln!("shots {shots:?}, bullets {bullets:?}, hits {hits:?}, shoves {} threw {}", rd.shoves, rd.shoved);
        assert!(shots.iter().all(|&n| n > 0), "{shots:?}");
        assert_eq!(bullets[3], 4 * shots[3]);
        // Each plain bullet hits once at most; a needle can hit three times.
        assert!(hits[0] <= bullets[0] && hits[1] <= bullets[1]);
        assert!(hits[2] > bullets[2], "a needle flies on: {} hits from {} bullets", hits[2], bullets[2]);
        // Every slug hit shoved, and only slug hits.
        assert!(hits[1] > 0 && rd.shoves == hits[1] && rd.shoved > 0, "{} shoves for {} slug hits", rd.shoves, hits[1]);
        assert_eq!(rd.killed, 0, "a shove kills none");
        // A buckshot payload's burst is a pellet's share of it.
        let c = casts(&[Card::Ammo(Ammo { set: Set::Buckshot, ..Ammo::standard(Shell::Blast) })])[0];
        let b = bursts(&c, (50.0, 50.0), &r, 2.0, 30.0);
        assert!((b[0].r - 0.5 * r.kit.blast_r).abs() < 1e-4, "{}", b[0].r);
    }

    /// **One burst per bullet** (owner's card, 2026-11-20 01:23Z): a
    /// needle carrying a Blast bursts at its first slime hit only and
    /// flies on through its other hits as a plain needle (cast 0); until
    /// then it burst at each of its three hits.
    #[test]
    fn a_needle_blast_bursts_once_a_bullet() {
        let needle = Card::Ammo(Ammo { set: Set::Needle, ..Ammo::standard(Shell::Blast) });
        let mut g = attacking(2);
        g.apply(Cmd::Load(0, Some(Deck::new(&[needle]))));
        // This test runs its own `Rounds` to look between a step and its
        // casts, so the game's own (`Game::gear`, 11-20) stays off.
        g.gear = false;
        let mut rd = Rounds::new(Vec::new(), RoundRules::default());
        let (mut bullets, mut bursting, mut on) = (0u32, 0u32, 0u32);
        for _ in 0..15 * 30 {
            g.step();
            // Squad 0's soldiers, the ones with the deck.
            for s in g.last_shots.iter().filter(|s| s.by.is_some_and(|k| g.soldiers[k].squad == 0)) {
                bullets += s.fired as u32;
                if s.hit.is_some() {
                    if s.cast > 0 {
                        bursting += 1;
                    } else {
                        on += 1;
                    }
                }
            }
            rd.after_step(&mut g);
        }
        eprintln!("bullets {bullets}, hits carrying the blast {bursting}, plain hits flown on {on}");
        assert!(bursting > 0 && bursting <= bullets, "{bursting} bursting hits from {bullets} bullets");
        // Before the rule every hit of theirs carried the blast.
        assert!(on > 0, "the needle flies on past its burst");
    }

    /// A slug's shove throws the slime it hits away from the gun, and the
    /// shove kills none; a bomb's throw goes away from the gun too.
    #[test]
    fn a_slug_shoves_and_a_bomb_throws_away_from_the_gun() {
        for (card, seed) in [(plain(Set::Slug), 2), (plain(Set::Slug), 3), (Card::Bomb, 2), (Card::Bomb, 3)] {
            let slug = card != Card::Bomb;
            let mut g = attacking(seed);
            // The whole reach read every frame, as these seeds were set
            // at: near first (`Rules::near_first`, 11-22) aims the squad at
            // thin slime beside it, and seed 3's slug then threw 47 of 60
            // away from the gun, under the 8 in 10. The throw's way is the
            // card's, not the aim's.
            g.rules.near_first = 0.0;
            // In lockstep (`Rules::shot_spread` 0, 11-28), as these seeds
            // were set at too: with shots spread in time most steps hold one
            // hit, so another lone hit is the one measured, and the squad's
            // other shots land on its walkers during the shove. Seed 3's
            // slug then threw 48 of 69 away from the gun, under the 8 in 10
            // (seed 2: 128 of 147). The throw's way is the card's.
            g.rules.shot_spread = 0.0;
            g.apply(Cmd::Load(0, Some(Deck::new(&[card]))));
            // This test runs its own `Rounds` to look between a step and its
            // casts, so the game's own (`Game::gear`, 11-20) stays off.
            g.gear = false;
            let mut rd = Rounds::new(Vec::new(), RoundRules::default());
            let mut checked = false;
            for _ in 0..15 * 30 {
                g.step();
                let hits: Vec<_> = g.last_shots.iter().filter(|s| s.by.is_some() && s.hit.is_some()).cloned().collect();
                let (before, was, killed) = (g.world.walkers.clone(), g.world.flung.clone(), g.killed);
                rd.after_step(&mut g);
                assert!(!slug || g.killed == killed, "a shove kills none");
                if hits.len() != 1 {
                    continue;
                }
                let thrown: Vec<usize> = (0..before.len()).filter(|&j| g.world.flung.get(j) == Some(&true) && was.get(j) != Some(&true)).collect();
                if thrown.len() < 40 {
                    continue;
                }
                let s = &hits[0];
                let (dx, dy) = (s.to.0 - s.from.0, s.to.1 - s.from.1);
                let d = dx.hypot(dy);
                let secs = if slug { crate::mould::bullets::SLUG_SHOVE_SECS } else { rd.rules.bomb_secs };
                for _ in 0..(secs * g.rules.tps as f32) as usize + 4 {
                    g.step();
                }
                let away = thrown.iter().filter(|&&j| (g.world.walkers[j].0 - before[j].0) * dx / d + (g.world.walkers[j].1 - before[j].1) * dy / d > 0.0).count();
                eprintln!("{card:?} seed {seed}: {} thrown, {away} away from the gun", thrown.len());
                assert!(away * 10 >= thrown.len() * 8, "{card:?} seed {seed}: {away} of {} thrown away from the gun", thrown.len());
                checked = true;
                break;
            }
            assert!(checked, "{card:?} seed {seed}: no lone hit that threw");
        }
    }

    /// **Carriers** (2026-11-16, step B): a `Trigger` or `Expire` makes its
    /// cast carry the next one, which leaves the gun's own turn; a chain
    /// stops at `CARRY_DEPTH`, and a carrier with nothing after it carries
    /// nothing.
    #[test]
    fn a_carrier_takes_the_next_cast_out_of_the_turn() {
        let c = casts(&parse("trigger+plain+blast").unwrap());
        assert_eq!((c[0].child, c[0].expire, c[1].child), (Some(1), false, None));
        assert_eq!(cycle(&c), vec![1]);
        let f = flight(&parse("trigger+plain+blast+gas").unwrap());
        assert_eq!((f.casts, &f.cycle[..2], &f.child[..3]), (2, &[1, 3][..], &[2, 0, 0][..]));
        assert_eq!(f.ammo[1], Ammo::standard(Shell::Blast), "ammo stays by cast index");
        let c = casts(&parse("expire+plain+blast").unwrap());
        assert!(c[0].expire && c[0].child == Some(1));
        // A chain: the plain carries the gas, which carries the blast.
        // (With six slots three carriers leave the third nothing to carry,
        // so `CARRY_DEPTH` is a guard for longer guns.)
        let c = casts(&parse("trigger+plain+expire+gas+blast").unwrap());
        assert_eq!(c.iter().map(|c| (c.child, c.expire)).collect::<Vec<_>>(), vec![(Some(1), false), (Some(2), true), (None, false)]);
        assert_eq!(cycle(&c), vec![1]);
        let c = casts(&parse("trigger+plain+trigger+gas+trigger+blast").unwrap());
        assert_eq!(c.iter().map(|c| c.child).collect::<Vec<_>>(), vec![Some(1), Some(2), None]);
        // Nothing after it.
        assert_eq!(casts(&parse("trigger+blast").unwrap())[0].child, None);
        assert_eq!(cycle(&casts(&parse("plain+trigger").unwrap())), vec![1]);
        for c in [Card::Trigger, Card::Expire] {
            assert_eq!((c.kind(), Card::from_word(c.name())), (Kind::Trigger, Some(c)));
        }
    }

    /// **A trigger's cast goes off where its bullet hit** (step B): with
    /// `trigger+plain+blast` the gun fires only the plain bullet, and every
    /// blast is let out where one of those hit slime, so each shot that
    /// lands blasts (a blast in turn only every second shot). The plain
    /// hit kills the slime there first, so the blast flies on through the
    /// hole it made and goes off at the next slime along the plain bullet's
    /// line: within 3 dish cells of the hit, or further straight on.
    #[test]
    fn a_trigger_blasts_where_its_bullet_hits() {
        let mut out = Vec::new();
        for round in ["trigger+plain+blast", "plain+blast"] {
            let mut g = attacking(2);
            // At the plain rifle's rate, as written (before 12-04 every
            // squad not led fired with no edge; `LeadRules::auto`).
            g.rules.lead.auto = 0.0;
            g.apply(Cmd::Load(0, Some(Deck::new(&parse(round).unwrap()))));
            // This test runs its own `Rounds` to look between a step and its
            // casts, so the game's own (`Game::gear`, 11-20) stays off.
            g.gear = false;
            // Where a carried blast lands, not what it does to the squad:
            // with `blast_hurt` on (2026-11-18) the squad attacking at close
            // range killed itself down to 3 of 8 by 30 s, and one blast
            // released from a fallen soldier's bullet landed 16.8 dish cells
            // from any plain hit counted here.
            let mut rd = Rounds::new(Vec::new(), RoundRules { blast_hurt: 0.0, ..RoundRules::default() });
            // Each plain hit and the bullet's heading.
            let mut hits: Vec<((f32, f32), (f32, f32))> = Vec::new();
            let (mut near, mut far, mut off) = (0, 0, 0);
            for _ in 0..15 * 30 {
                g.step();
                for s in g.last_shots.iter().filter(|s| s.by.is_some()) {
                    if s.fired && round.starts_with("trigger") {
                        assert_eq!(s.cast, 1, "the blast is never fired in turn");
                    }
                    if let (Some(h), 1) = (s.hit, s.cast) {
                        let d = (s.to.0 - s.from.0).hypot(s.to.1 - s.from.1).max(1e-3);
                        hits.push((h, ((s.to.0 - s.from.0) / d, (s.to.1 - s.from.1) / d)));
                    }
                }
                let before = rd.pops.len();
                rd.after_step(&mut g);
                let sc = g.world.scale();
                for p in rd.pops[before..].iter().filter(|p| p.payload == Card::Blast) {
                    let at = (p.burst.at.0 * sc, p.burst.at.1 * sc);
                    let ahead = |&(h, d): &((f32, f32), (f32, f32))| {
                        let v = ((at.0 - h.0) / sc, (at.1 - h.1) / sc);
                        let n = v.0.hypot(v.1);
                        (n <= 3.0, n <= g.rules.range && (v.0 * d.0 + v.1 * d.1) >= n * 0.35f32.cos())
                    };
                    match hits.iter().map(ahead).fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1)) {
                        (true, _) => near += 1,
                        (false, true) => far += 1,
                        _ => off += 1,
                    }
                }
            }
            eprintln!("{round}: releases {}, blasts {}, killed {}, plain hits {}; blasts by a hit {near}, straight on from one {far}, neither {off}", g.releases, rd.cast[0], rd.killed, hits.len());
            if round.starts_with("trigger") {
                assert!(g.releases > 20 && rd.cast[0] > 20 && rd.cast[0] <= g.releases, "releases {} blasts {}", g.releases, rd.cast[0]);
                assert_eq!(off, 0, "every blast goes off by a plain hit or on along its line");
            } else {
                assert_eq!(g.releases, 0);
            }
            out.push((rd.cast[0], rd.killed));
        }
        assert!(out[0].0 > out[1].0, "a trigger blasts on every landing shot: {out:?}");
    }

    /// **Multicast links** (step B): a multicast's cast fires the next
    /// cast not yet taken beside it, a second copy a third; the casts
    /// beside it leave the gun's turn; a trigger in the same cast takes the
    /// cast after it first; past `CARRY_DEPTH` copies do nothing.
    #[test]
    fn a_multicast_fires_the_next_cast_beside_its_own() {
        let w = |r: &str| casts(&parse(r).unwrap()).iter().map(|c| c.with).collect::<Vec<_>>();
        assert_eq!(w("multicast+plain+blast"), vec![Some(1), None]);
        assert_eq!(cycle(&casts(&parse("multicast+plain+blast").unwrap())), vec![1]);
        assert_eq!(w("multicast+multicast+plain+blast+gas"), vec![Some(1), Some(2), None]);
        assert_eq!(volley(&casts(&parse("multicast+multicast+plain+blast+gas").unwrap()), 0), vec![0, 1, 2]);
        assert_eq!(w("multicast+multicast+multicast+plain+blast+gas"), vec![Some(1), Some(2), None], "a third copy is past the depth");
        // The trigger carries the blast; the multicast fires the gas beside.
        let c = casts(&parse("multicast+trigger+plain+blast+gas").unwrap());
        assert_eq!((c[0].child, c[0].with), (Some(1), Some(2)));
        assert_eq!(cycle(&c), vec![1]);
        // Nothing after it: a plain shot alone.
        assert_eq!(w("multicast+plain"), vec![None]);
        assert_eq!(cycle(&casts(&parse("plain+blast+multicast").unwrap())), vec![1, 2]);
        let f = flight(&parse("plain+multicast+blast+gas").unwrap());
        assert_eq!((f.casts, &f.cycle[..2], &f.with[..3]), (2, &[1, 2][..], &[0, 3, 0][..]));
        assert_eq!((Card::Multicast.kind(), Card::from_word("multicast"), Card::Multicast.tier()), (Kind::Trigger, Some(Card::Multicast), 3));
    }

    /// **A multicast shot fires both** (step B): with `multicast+plain+blast`
    /// every soldier shot fires a plain bullet and a blast side by side
    /// (`Game::multicast` one a shot), so blasts come every shot instead of
    /// every second one, and the step's bursts run as one batch.
    #[test]
    fn a_multicast_shot_fires_its_casts_side_by_side() {
        let mut out = Vec::new();
        for round in ["multicast+plain+blast", "plain+blast"] {
            let mut g = attacking(2);
            g.apply(Cmd::Load(0, Some(Deck::new(&parse(round).unwrap()))));
            // This test runs its own `Rounds` to look between a step and its
            // casts, so the game's own (`Game::gear`, 11-20) stays off.
            g.gear = false;
            let mut rd = Rounds::new(Vec::new(), RoundRules::default());
            let (mut fired, mut pairs) = ([0u32; 3], 0);
            for _ in 0..15 * 30 {
                g.step();
                let mut by: Vec<(usize, u8)> = g.last_shots.iter().filter(|s| s.fired).filter_map(|s| s.by.map(|k| (k, s.cast))).collect();
                for &(_, c) in &by {
                    fired[c as usize] += 1;
                }
                by.sort();
                pairs += by.windows(2).filter(|w| w[0].0 == w[1].0 && w[0].1 == 1 && w[1].1 == 2).count();
                rd.after_step(&mut g);
            }
            eprintln!("{round}: fired {fired:?}, side by side {pairs}, multicast {}, blasts {}, killed {}, batches {} of {} bursts", g.multicast, rd.cast[0], rd.killed, rd.batches, rd.batched);
            if round.starts_with("multicast") {
                assert!(fired[1] > 20 && fired[1] == fired[2] && g.multicast == fired[1], "every shot fires both: {fired:?}, multicast {}", g.multicast);
                assert_eq!(pairs as u32, fired[1], "each soldier's plain and blast go out in the same step");
            } else {
                assert_eq!(g.multicast, 0);
                assert!(fired[1].abs_diff(fired[2]) <= 8, "in turn: {fired:?}");
            }
            assert!(rd.batched >= rd.batches, "bursts run in batches");
            out.push((fired[2], rd.cast[0]));
        }
        assert!(out[0].0 > out[1].0 * 3 / 2, "a multicast fires a blast every shot: {out:?}");
    }

    /// **The shove cards** (owner 2026-11-16 05:11Z: "a gun that lets you
    /// corral and push the slime onto areas. Into a kill zone"): a heave
    /// gives a standard bullet a shove straight on along its line, and two
    /// throw it farther; with a turret in reach it pushes the slime it hits
    /// toward the nearest one (the old Corral card, merged into Heave
    /// 2026-11-17); a pull toward the gun; each a block on one heading. Each
    /// on the first lone hit that throws 40 walkers or more, measured once
    /// the throw is over.
    #[test]
    fn shove_cards_push_the_slime_where_they_say() {
        use crate::mould::larder_world::Kind as Building;
        let mut thrown_far = Vec::new();
        // The rounds, and whether a turret stands in the heave's reach.
        // A sprayer is a kill zone too (11-24, build variety): a heave by one
        // throws onto it as onto a turret.
        for (round, deck, with_turret) in [("heave", "heave+plain", false), ("two heaves", "heave+heave+plain", false), ("heave by a turret", "heave+plain", true), ("heave by a sprayer", "heave+plain", true), ("pull", "pull+plain", true)] {
            let kind = if round == "heave by a sprayer" { Building::Sprayer } else { Building::Turret };
            let mut g = attacking(2);
            // As in `a_slug_shoves_and_a_bomb_throws_away_from_the_gun`: near
            // first (11-22) left the pull no lone hit that threw on seed 2.
            g.rules.near_first = 0.0;
            g.apply(Cmd::Load(0, Some(Deck::new(&parse(deck).unwrap()))));
            // This test runs its own `Rounds` to look between a step and its
            // casts, so the game's own (`Game::gear`, 11-20) stays off.
            g.gear = false;
            let sc = g.world.scale();
            // A turret beside the first soldier to hit slime, 12 cells off
            // its line, for the heave to push toward.
            let mut turret = if with_turret { None } else { Some((f32::MAX, f32::MAX)) };
            // The squad attacks, so its hits soon lie past the default
            // reach of a turret it passed: here the heave reaches 100.
            let mut rd = Rounds::new(Vec::new(), RoundRules { corral_reach: 100.0, ..RoundRules::default() });
            let mut checked = false;
            for _ in 0..20 * 30 {
                g.step();
                let hits: Vec<_> = g.last_shots.iter().filter(|s| s.by.is_some() && s.hit.is_some()).cloned().collect();
                if turret.is_none() {
                    let Some(s) = hits.first() else {
                        rd.after_step(&mut g);
                        continue;
                    };
                    let d = (s.to.0 - s.from.0).hypot(s.to.1 - s.from.1);
                    let side = (-(s.to.1 - s.from.1) / d, (s.to.0 - s.from.0) / d);
                    let spot = (0..48)
                        .map(|i| {
                            let (off, f) = ((12.0 + (i / 2) as f32) * sc, if i % 2 == 0 { 1.0 } else { -1.0 });
                            (s.from.0 + side.0 * off * f, s.from.1 + side.1 * off * f)
                        })
                        .find(|&q| g.build_blocked(kind, q).is_none())
                        .expect("room for a turret");
                    assert!(g.build(kind, spot));
                    let t = g.buildings.len() - 1;
                    g.buildings[t].built = 1.0;
                    turret = Some(g.buildings[t].at);
                    rd.after_step(&mut g);
                    continue;
                }
                let turret = turret.unwrap();
                let (before, was) = (g.world.walkers.clone(), g.world.flung.clone());
                let pushes = rd.pushes;
                rd.after_step(&mut g);
                if hits.len() != 1 {
                    continue;
                }
                let thrown: Vec<usize> = (0..before.len()).filter(|&j| g.world.flung.get(j) == Some(&true) && was.get(j) != Some(&true)).collect();
                if thrown.len() < 40 {
                    continue;
                }
                let s = &hits[0];
                let h = s.hit.unwrap();
                let d = (s.to.0 - s.from.0).hypot(s.to.1 - s.from.1);
                let way = match round {
                    "heave by a turret" | "heave by a sprayer" => {
                        let n = (turret.0 - h.0).hypot(turret.1 - h.1);
                        ((turret.0 - h.0) / n, (turret.1 - h.1) / n)
                    }
                    "pull" => (-(s.to.0 - s.from.0) / d, -(s.to.1 - s.from.1) / d),
                    _ => ((s.to.0 - s.from.0) / d, (s.to.1 - s.from.1) / d),
                };
                // A heave's hit past `corral_reach` of the turret pushes
                // straight on: wait for one in reach.
                if round.starts_with("heave by") && (turret.0 - h.0).hypot(turret.1 - h.1) / sc > rd.rules.corral_reach {
                    continue;
                }
                let pushed = rd.pushes > pushes;
                assert!(pushed, "{round}: a card's shove is a push");
                let heaves = deck.matches("heave").count() as i32;
                let secs = rd.rules.shove_secs * rd.rules.heave.powi(heaves);
                for _ in 0..(secs * g.rules.tps as f32) as usize + 4 {
                    g.step();
                }
                let moved: Vec<(f32, f32)> = thrown.iter().map(|&j| (g.world.walkers[j].0 - before[j].0, g.world.walkers[j].1 - before[j].1)).collect();
                let along = moved.iter().filter(|m| m.0 * way.0 + m.1 * way.1 > 0.0).count();
                // A push flies every one on the heading: of those that moved
                // a cell or more, 7 in 10 lie within 0.5 rad of it (a wall
                // turns some, and each walks a little once landed; a throw
                // out from a centre spreads them over half a circle).
                let free: Vec<&(f32, f32)> = moved.iter().filter(|m| m.0.hypot(m.1) >= 1.0).collect();
                let lined = free.iter().filter(|m| (m.0 * way.0 + m.1 * way.1) / m.0.hypot(m.1) >= 0.5f32.cos()).count();
                let mean = moved.iter().map(|m| m.0.hypot(m.1)).sum::<f32>() / moved.len() as f32 / sc;
                eprintln!("{round}: {} thrown, {along} the way it says, {lined} of {} free ones on its line, mean throw {mean:.1} cells", thrown.len(), free.len());
                assert!(along * 10 >= thrown.len() * 8, "{round}: {along} of {} thrown the way it says", thrown.len());
                if pushed {
                    assert!(lined * 10 >= free.len() * 7 && !free.is_empty(), "{round}: {lined} of {} on the push's line", free.len());
                }
                if !with_turret {
                    thrown_far.push(mean);
                }
                checked = true;
                break;
            }
            assert!(checked, "{round}: no lone hit that threw");
        }
        assert!(thrown_far[1] > thrown_far[0], "two heaves throw farther than one: {thrown_far:?}");
        for c in [Card::Heave, Card::Pull] {
            assert_eq!((c.kind(), Card::from_word(c.name())), (Kind::Modifier, Some(c)));
        }
        // The old card's name loads as the merged one (old decks, replays).
        assert_eq!(Card::from_word("corral"), Some(Card::Heave));
    }

    /// Blast and bomb apart (2026-11-16): at one spot the blast kills more
    /// and throws none, the bomb kills little and throws more than it kills,
    /// and the blast's crater outlasts the bomb's many times over.
    #[test]
    fn a_blast_holds_and_a_bomb_throws() {
        let r = RoundRules::default();
        let (mut a, mut b) = (game(3), game(3));
        let d = &a.world;
        let (mut x, mut y, mut m) = (0.0, 0.0, 0.0);
        for (j, &(wx, wy, _)) in d.walkers.iter().enumerate() {
            if d.lives(j) {
                (x, y, m) = (x + wx, y + wy, m + 1.0);
            }
        }
        let p = (x / m, y / m);
        let fine = a.rules.tps as f32 * a.world.p.substeps as f32;
        let k = r.burst_rules(fine);
        let sc = a.world.p.scale as f32;
        let blast = bursts(&casts(&[Card::Blast])[0], p, &r, sc, fine)[0];
        let bomb = bursts(&casts(&[Card::Bomb])[0], p, &r, sc, fine)[0];
        let (ba, bb) = (a.world.burst(&blast, &k), b.world.burst(&bomb, &k));
        eprintln!("blast killed {} flung {}; bomb killed {} flung {}", ba.killed, ba.flung, bb.killed, bb.flung);
        assert!(ba.killed > 2 * bb.killed && ba.flung == 0, "blast {ba:?} bomb {bb:?}");
        assert!(bb.flung > bb.killed, "bomb {bb:?}");
        assert!(blast.crater >= 10 * bomb.crater && bomb.fling > blast.r, "{blast:?} {bomb:?}");
    }
}
