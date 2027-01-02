//! **The strategy bot** (2026-11-19, the thread "Build a smarter bot that
//! explores strategies"; the owner, 11-18 23:58Z: "There are probably tons
//! of different strategies that I have not come up with yet", and 23:59Z:
//! "a variety of bots that play with different strategies or a bot that can
//! switch/test different strategies").
//!
//! One hand, `hand=strat:PLAN`, whose play is set by a plan of dials, so
//! each plan is its own bot and a search can walk the dials. A plan is a
//! preset name and/or `key=value` dials joined by commas:
//! `strat:turtle,go=40,lure=1`. `Plan::DIALS` lists every dial; `PRESETS`
//! the named families. With no dials it plays as the run bot does
//! (`hands::bot_hand`): drain crystals, buy soldiers, hunt.
//!
//! What it adds to the run bot, each a dial:
//! - **an economy**: pumps on the best quiet crystals near the landing
//!   (`pumps`, `walk`), upgraded (`up`), and more pumps on crystals the
//!   squad takes while out (`more`);
//! - **a base**: turrets round the first `guard` pumps on the slime's
//!   side (`turrets`), a wall arc in front (`walls`), a lure past the
//!   turrets so calm slime walks into their fire (`lure`);
//! - **timing**: soldiers bought before any building (`hold`), soldiers
//!   before the squad leaves home (`go`), the most it keeps (`cap`),
//!   whether it goes back to a raided pump (`defend`), when it steps back
//!   (`back`), and how thin the slime by its home must be before it walks
//!   in (`per`);
//! - **the shop** between planets (`shop`, `cards`), read by the league
//!   (`league.rs`), not by the hand;
//! - **switching** in the game (2026-11-20; the owner's "a bot that can
//!   switch/test different strategies", and planet 2 on today's game,
//!   where the plans that build first won 9 of 66 games and most squads
//!   were wiped by 3:04): all-out soldiers while the slime outgrows its
//!   start (`grow`), falling back home to rebuild a beaten squad
//!   (`regroup`), and a soldier's price kept back so a wiped squad is not
//!   the end of the planet (`spare`);
//! - **starving** the slime (`starve`, 11-20): with enough soldiers, clear
//!   and drain the crystal the most slime sits on, its home among them.
//!
//! It never changes the game's numbers: it plays through `Game::apply`
//! as the window does, and builds only what the run has unlocked (`own`,
//! which the league fills from the run; walls alone, as a run starts,
//! when not given).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) mod branch;
mod jobs;
mod map;
mod think;
mod edge;
pub(super) mod view;
mod mover;

/// A plan: the dials one strategy is played by.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Plan {
    /// Pumps built from home, on the best quiet crystals near it.
    pub pumps: u32,
    /// How far a pump's crystal may be for its charge, in gun ranges: a
    /// crystal's worth is its charge over 1 + walk / (`walk` ranges).
    pub walk: f32,
    /// Upgrades bought on each pump (0 to 2).
    pub up: u32,
    /// Pumps, of the first, given turrets, walls and a lure.
    pub guard: u32,
    /// Turrets round each guarded pump, on the slime's side.
    pub turrets: u32,
    /// The turret bodies round each guarded pump (11-24, Direction: no bot
    /// placed one, so the run's curve never had them): mortars behind the
    /// crystal, sprayers in front of the turrets, hunters at its sides.
    /// Each needs its unlock (`own`), which the league's shop buys first
    /// when the plan asks for the body (`league::shop`).
    pub mortars: u32,
    pub sprayers: u32,
    pub hunters: u32,
    /// A wall in front of each guarded pump: 0 none, 1 an arc, 2 a wider
    /// arc (two thirds round).
    pub walls: u32,
    /// A lure past each guarded pump's turrets.
    pub lure: bool,
    /// Defences of a pump before the next pump (`true`), or every pump
    /// first (`false`).
    pub guard_first: bool,
    /// Soldiers bought before anything is built.
    pub hold: u32,
    /// Soldiers before the squad leaves home to work and hunt.
    pub go: u32,
    /// The most soldiers it buys.
    pub cap: u32,
    /// Health (share of full) at which a bitten squad steps back.
    pub back: f32,
    /// The slime by its home crystal, walkers a soldier, under which the
    /// squad walks in (the run bot's 200).
    pub per: f32,
    /// Out of home, the squad goes back to a guarded pump with slime on it.
    pub defend: bool,
    /// Pumps put on crystals the squad takes while out (beyond `pumps`).
    pub more: u32,
    /// Out of home: 0 drain crystals by hand as the run bot does, 1 hunt
    /// the slime only.
    pub take: u32,
    /// The shop's items in the order bought, one level of each a pass
    /// (`runbot::WANTS` keys).
    pub shop: Vec<String>,
    /// Gun cards: 0 none, 1 the card the planet asks for (`run::bring`),
    /// 2 that and then any offer the points and the gun's budget allow.
    pub cards: u32,
    /// **The slime's counter shell** (11-29, the thread "Make the game bot
    /// smarter"): the league's shop buys the bullet the coming planet's
    /// slime is weak to (`run::bring_shell`: a Germ for the Sporer, a Bomb
    /// for the Dozer (the Swarmer's till 12-16, the Sleeper's Flare till
    /// 12-24: both cost the bot against their fronts), a Torch for
    /// the Sprawler and the Trunk) before the plan's own cards, and puts it
    /// in the gun's first slot. The run bot's old shop did
    /// (`runbot::shop`), the plans' did not: on the curve (a4b06d73,
    /// 44e64e8c, 498ac449) no plan carried a Germ to the Sporer, and every
    /// arm lost every step 7 and 8. Step 7 Safe seed 1, lavapipe, plan +
    /// hold10: lost at 252 s with the torch needle, won at 171 s with a
    /// Germ (slime 45k to 11k by 1:00). 0: off.
    ///
    /// 1 (the default since 11-29) buys it for the Sporer, and a Torch for the Grudge (11-30); 2 for every
    /// slime. Curve 47821972 (the owner's PC, steps 1-12, all pips, seeds
    /// 1-3, counter for every slime against none): Sporer won 10 to 1, but
    /// the Bomb lost the Swarmer 3 to 11 and the Flare the Sleeper 1 to 4;
    /// the rest within a game or two. Overall 33 to 40, differing 9:16.
    /// From 12-28 to 12-30 1 also brought the Torch to the Sprawler and
    /// the Trunk (#1471); taken back, since the run carried it into every
    /// later loadout and cost steps 7-8 (`league::shop`).
    pub counter: u32,
    /// The unlocks the run owns (`Run::has` keys); None: walls only.
    pub own: Option<Vec<String>>,
    /// Volleys aimed a second (1 to 20): the league re-aims between the
    /// plan's once-a-second turns (`aim`). The owner's planet 3 (11-18
    /// 22:10Z) gave about 3 fire points a second, 1,469 in 7:21.
    pub aim: f32,
    /// Kiting: 0 off; else, between turns, the squad steers away from the
    /// slime while more than 30 walkers are within this share of its gun
    /// range, and lets go once clear (the owner steered half the time in
    /// his planet 3 push, 372 steers in all).
    pub kite: f32,
    /// Hold crystals (Scott's 11-19 playtest, "split my squad a lot and
    /// have each of them defend a single crystal ... I stole all the
    /// crystals"): up to this many groups, each of `group` soldiers taken
    /// from the main squad, drain a crystal of their own and keep the
    /// slime off it; a group whose crystal is spent moves to the next.
    /// The main squad (controlled, where bought soldiers join) plays the
    /// plan as before. 0: one squad.
    pub split: u32,
    /// Soldiers in each holding group.
    pub group: u32,
    /// Gun cards the league puts on the shop's shelf and buys when the
    /// points allow (`league::shop`), so a plan can be tried with a card
    /// the run happened to offer (Scott's push guns: `want=heave`).
    pub want: Vec<String>,
    /// Mop up: once the slime is down to this many walkers (0: never),
    /// the squad stops draining crystals and building pumps and hunts
    /// every square with any slime left. Without it the bot stalled on the
    /// last few walkers: the sensing skips squares under 8 (`Sense`), and a
    /// planet is won only at none (`check_end`). On Scott's planet 3,
    /// `econ,cards=0` brought 70k slime down to 2 and ran out the clock
    /// draining crystals (11-19, p3 gen1).
    pub mop: u32,
    /// Switch to soldiers: while the slime is over this many times its
    /// size at the landing (0: never), every point goes to soldiers, no
    /// building is placed, and the squad goes out, as `rush` plays; back
    /// to the plan once the slime is down to its landing size. On planet 2
    /// map 3 (11-20) the slime doubled in three minutes under every
    /// build-first plan while it waited for pumps.
    pub grow: f32,
    /// Fall back: once out, a squad down to fewer than this many soldiers
    /// (0: never) goes home and rebuilds, and goes out again at `go` or
    /// twice this, whichever is more. The owner's planet 2 (11-18) went
    /// down to one soldier at 2:00 and came back; the bots' squads fought
    /// to the last.
    pub regroup: u32,
    /// Soldiers' prices the bank keeps back from buildings and upgrades
    /// (0: none). A squad wiped with a soldier's price in the bank waits
    /// for its recruit; with less, the planet is lost (`check_end`).
    pub spare: u32,
    /// Where wanted cards come from in the league's shop: set on the
    /// shelf as if offered (true, the default since 11-19), or bought only
    /// when the run offers them (false), as a real run plays. With the
    /// shelf, Wide + Rate + Needle Blast won all 17 planet 3 maps (11-20,
    /// p3n generation 5); a run that has to be offered three cards is
    /// another game. Without the shelf a payload named bare (`torch`)
    /// takes the shop's bullet of that shell in whatever set it rolled.
    pub shelf: bool,
    /// Starve the slime (0: never): out of home with at least this many
    /// soldiers, the squad goes for the crystal with the most slime on it
    /// that it can take (under `per` walkers a soldier, the slime's home
    /// among them) and clears and drains it, in place of the crystal with
    /// the most charge (`deep`: whatever its size). On planet 2 map 3
    /// (11-20) the slime held about 13k for four minutes while the squad
    /// killed 50 walkers a second elsewhere: what it lost it grew back from
    /// the big crystal it sat on.
    pub starve: u32,
    /// Starving takes the crystal with the most slime whatever its size
    /// (`true`), not only one under `per` walkers a soldier. On planet 2
    /// map 3 in the cloud (11-20) `rush,aim=6,cards=0,starve=30` built
    /// this way won in 8:20 with 41 soldiers left, the first bot win there;
    /// at `starve=20` the squad fell from 20 to 8 in a minute in the home
    /// blob and lost.
    pub deep: bool,
    /// Points the league adds to the run before its first shop (0: none),
    /// so a measure can buy what a planet's own points would not reach
    /// (Direction's 11-20 job: Heavier shots 4 against Faster trigger 4,
    /// 480 points each, from planet 1).
    pub points: u32,
    /// Out of fire (11-20; the balance thread counted 2,387 of 2,598
    /// soldiers lost on planet 3 to fire, the bot's own Needle Blast
    /// lighting the Trunk's crust, 31 to the slime's touch): a squad with a
    /// member hurt this turn while no slime is near it, and under this
    /// share of full health, steps back as a bitten one does (0: never; 1:
    /// at the first burn). At 1 (job 14-b, 11-20) the Needle Blast deck on
    /// planet 3 lost 253 soldiers in 9 games against 1,033 but won 4 of 9
    /// against 8: four ran out the clock stepping back, so a lower share
    /// keeps the push and only saves the soldiers fire is about to kill.
    pub fire: f32,
    /// The volley takes the heaviest slime at least this share of the range
    /// away when there is any (0: the heaviest in range), so a bullet that
    /// lights the ground lights it away from the squad.
    pub standoff: f32,
    /// Mines (11-20, the owner: "Do they use bombs/mines?"; no plan had
    /// used a tool): at most this many laid and not gone off, round home
    /// while the squad is there and under the squad while slime bites it
    /// (`tools`). 0: none. Needs the run's Mines (`own`, the shop's `mine`).
    pub mines: u32,
    /// Thrown blasts: one a second at the heaviest slime in reach while a
    /// blast there would take at least this many walkers (0: never). Needs
    /// the run's Blasts (the shop's `blast`).
    pub blast: u32,
    /// A second gun body (11-20, the helper thread "Teach the bot tools
    /// and guns": no bot had ever bought a gun, `Pick::Gun`): the kind the
    /// league's shop buys once the points allow, after the wanted cards
    /// (`rifle`, `carbine`, `long`, `scatter`; `any`: the best-rolled gun
    /// on offer; None: never). With `shelf` a kind not on offer is rolled
    /// for the shop as if it were, as wanted cards are.
    pub gun: Option<String>,
    /// A device body (11-24, Direction: no bot bought one) the league's
    /// shop buys when one of the kind is on offer and the points allow,
    /// and the devices then carry the squads' cards (`Pick::DevicesUse`)
    /// if they carried none: `grenade` (thrown by `blast`) or `mine`
    /// (laid by `mines`). None: never.
    pub body: Option<String>,
    /// Who fires the bought gun: 0 the main squad (it goes in loadout 1,
    /// whose cards move to it, and the rifle stays in the armory), 1 the
    /// holding groups (`split`), from a loadout of their own (`GROUPS`)
    /// with the cards in `want2`, while the main squad keeps the rifle.
    pub arm: u32,
    /// Cards for the holding groups' loadout (`arm=1`), as `want` takes
    /// them, bought after the gun.
    pub want2: Vec<String>,
    /// Cards for the turrets' loadout (`Run::turret_loadout`), as `want`
    /// takes them, bought after the squads' and fitted to the turrets'
    /// rack (2 slots, a budget of 4 before "Turret+"). No bot had put a
    /// card on its turrets.
    pub tcards: Vec<String>,
    /// The squads' gun's cards in this firing order, as `want` names them
    /// (`blast.needle/wide`), after the shop (`Pick::Move`); cards not
    /// named keep their places after these. Empty: the shop's own order
    /// (flight cards, then modifiers and triggers, then bullets).
    pub order: Vec<String>,
    /// **Drops** (11-20; the coordinator for Direction, to price the
    /// win's base pay: no bot went for starfall ore or a boss's core, so
    /// the league's numbers showed what drops pay only by chance): the
    /// squad walks to the richest ore or core on the ground that it can
    /// reach before it is gone, while at most this many walkers a soldier
    /// lie within its range of the drop (a core: of where it slides to).
    /// The risk dial: 0 never; 5 only quiet ones; 60 most of them.
    pub drops: u32,
    /// **Out of its own fire** (11-20, Direction: on planet 2, 32 of 38
    /// of the run bot's dead and 25 of 31 on another map burned in its own
    /// Tinder fires): when a quarter of the squad (at least 2) stands in
    /// fire hotter than `HOT` (`Soldier::heat`), the squad moves toward and
    /// past its cool members (back from the slime when all are hot), and
    /// for this many seconds the hunt takes no stand near where it burned.
    /// 0: off. Unlike `fire`, it reads the heat itself, so it moves before
    /// the health is gone. Off by default: stepping out of any heat at all
    /// (0.02) lost planet 2 map 1 sooner in the cloud (210 s against 348,
    /// 4 burned against 31 but 389 harvested against 10,407), since the
    /// Torch and Tinder keep some member in fire about half the time.
    pub cool: f32,
    /// **Retake when broke** (11-20, Direction: on planet 1 run seed 3 the
    /// run bot held 16 soldiers and 228 in the bank for four minutes while
    /// the slime doubled, since it drains only crystals with under 30
    /// walkers on them until it is out): with less in the bank than a
    /// soldier and no harvest for this many seconds, it drains crystals
    /// with under `per` walkers a soldier on them, as when out. 0: off.
    pub broke: f32,
    /// **Siege the slime's home** (11-21, the second stall on planet 1 run
    /// seed 3: every other crystal dry, 43 soldiers and 56 in the bank, and
    /// the hunt shot only at the thin slime away from the home crystal,
    /// which held 11,600 walkers and grew back faster than the edges died,
    /// until the 1,800 s limit): with every crystal but the home dry or
    /// barren, less in the bank than a soldier and no harvest for `broke`
    /// seconds, the hunt takes its stands on the home's slime too, once the
    /// home holds under this many times `per` walkers a soldier (seed 3's
    /// stall: 1.35 times; one cloud game each, siege on with no limit: seed
    /// 3 won at 366 s against a loss at 678 s, but seed 2 went in at 2.1
    /// times with 30 soldiers and lost them all in ten seconds). Job 00-a
    /// on the PC (11-21, CI's plan on planet 1's 11 maps): 6 wins off, 7 at
    /// 1.5, 9 at 3 (seeds 3, 5 and 6 gained, none lost), so 3 is the
    /// default. 0: off.
    pub siege: f32,
    /// **Brace for a raid** (11-24, Direction and Enemy: every planet 4
    /// loss of the run bot was a bite in the 6 to 34 s after a big armoured
    /// raid set out, where the owner loses 0 to 3 a planet): a march of at
    /// least this many members coming for the squad (`Raids::marching`, its
    /// target within 2 ranges or its body within 1.5, and its body within
    /// 4) is kited. Inside 2 ranges the squad walks a range straight away
    /// from it, shooting as it goes (`Order::Move`); farther out it stands
    /// and shoots. 0: off. Off by default until the PC's paired planet 4
    /// games say: on software Vulkan one pair at 1,500 kiting from 1.2
    /// ranges lost planet 4 map 1795038793 alike (68 and 69 fallen), and
    /// a rerun of the same game lost 34 (lavapipe games vary run to run),
    /// so one pair says nothing.
    pub brace: u32,
    /// **Dodge a raid** (12-04, the bot thread; a film of step 6 Fair: a
    /// raid of 60% of the slime, 28,439 walkers, set out for the squad from
    /// 7 ranges off and took 22 of its 29 soldiers in 30 s; `brace` sees a
    /// march only within 4 ranges, and a march walks about 9 cells a
    /// second, faster than the squad). A march of at least `DODGE_MEMBERS`
    /// whose way to its target (`March::to`, fixed when it set out) passes
    /// within 2 ranges of the squad, and whose body is within this many
    /// ranges, sends the squad sideways off that way: to 3 ranges from it on
    /// the side the squad is on (the other if that is not open ground or
    /// holds over twice the slime), where it stands and shoots. A march
    /// that meets the squad on its way pours onto it; one that reaches an
    /// empty target melts into the slime there. 0: off.
    pub dodge: f32,
    /// **Step aside** (12-09, the bot thread: films of steps 5-6 Hard, 5:1
    /// and 6:4, where a Hunter and a Pinwheel closed on the squad over
    /// some 20 s and the commander fell back only after the bites, with the
    /// Hunter 0.2 ranges off). Both tell what they will do: a Hunter
    /// crouches 1.5 s and then leaps at the spot its prey stood on as the
    /// crouch began (`BossPhase::Crouch`, the boss's `at`; "a squad that
    /// moves during the crouch is not where it lands"), and a Pinwheel
    /// winds up 2 s and then rolls straight through that spot and on
    /// (`BossPhase::Wind`; "step aside while it winds up"). While a
    /// mini-boss crouches, leaps, winds up or rolls with the squad's
    /// middle within this many ranges of where it will come down (the
    /// pounce) or of its roll's line (from its body through the spot and a
    /// range on), the squad walks sideways off that line to this many
    /// ranges and a half from it, on its own side unless that is not open
    /// ground or holds over twice the other side's slime, and the edge
    /// walk (`Plan::edge`) leaves that walk alone. 0: off.
    pub sidestep: f32,
    /// **Keep off a mini-boss it cannot out-shoot** (`shy`, 2027-01-02,
    /// Slime fights' find through the coordinator: on Fair 7 and Fair 9
    /// seed 6 one pinwheel of about 400 wiped the squad, sitting 0.8 to
    /// 1.2 ranges off it for 40 s while hp went 0.82 to 0.12 and the bot
    /// stood "rebuilding"). While a hunting Hunter or Pinwheel holds more
    /// than `SHY_PER` members a soldier and its body is within this many
    /// ranges of the squad's middle, the squad walks to this many ranges
    /// and a half from it, straight away or turned up to 135 degrees,
    /// where there is open ground with the least slime. A soldier walks
    /// faster than a hunting mini-boss, so the squad keeps it at the edge
    /// of its guns. Not while it falls back to feed. 0: off.
    pub shy: f32,
    /// **Storm the origin** (11-24, Direction and Enemy: the planet 7
    /// stalls). The origin's siege waited until every crystal but the home
    /// was dry or barren, and planet 7 has 30 crystals the squad cannot
    /// drain in 12 minutes: on the 1070 (batch p7, main 65ac7f9b) map A's
    /// origin stood at 2,594 of 2,594 members all game while 73,000 walkers
    /// were killed and the slime fell to a third, and on map C the squad
    /// stood two to three minutes with the slime at a fifth, harvesting
    /// nothing, while the origin gathered. With `storm` over 0 the siege
    /// also starts once the slime is down to `storm` times what it was when
    /// the bot landed and the squad holds `STORM_ARMY` soldiers. First
    /// games (batch q, 1070, army 20): map A won at 4:59 (0.35) and 4:24
    /// (0.5) where the bot without it held the origin untouched for 12
    /// minutes; map C lost both early (see `STORM_ARMY`). 0: off.
    /// On by default at 0.5 since batch r (1070, 2042594c, army 40, the
    /// owner's three maps plus run seeds 1 to 3). Planet 7: main, 0.35
    /// and 0.5 each won 3 of 6. 0.5 won map A (main lost at 2:58, origin
    /// untouched) and won soonest (seed 2 at 3:01 against 5:51), but timed
    /// out on map C, which main won at 6:54. Planet 4: 0.5 won all three
    /// maps, where main lost A and B at 10:27 and 11:31. Planets 5, 6 and 8
    /// won as often as batch q's arm. Same-build pairs where the arms
    /// differ: 3 better, 1 worse.
    pub storm: f32,
    /// **Storm with a big squad** (11-24, Direction: "look at run seeds 1
    /// to 3"): the siege also starts once the squad holds `army` soldiers,
    /// whatever the slime's size. In batch t (1070, 7d7857e) planet 6 run
    /// seed 2 ran out the clock with 101 soldiers beside an origin of
    /// 1,768 of 1,778, because the slime never fell to half its landing
    /// size (0.52 at 12:00), and on planet 7 run seed 1 the grudge grew
    /// from 123k to 183k while the squad held 64 and the origin stood
    /// untouched. 0: off.
    pub army: usize,
    /// **Storm on the clock**: the siege also starts `clock` seconds after
    /// the landing once the squad holds `STORM_ARMY`, whatever the slime's
    /// size (the same games: a slime that grows never storms). 0: off.
    /// On by default at 480 since batch w (1070, 72a8f01, planets 2 and 4
    /// to 7 on the owner's three maps and run seeds 1 to 3, 30 games an
    /// arm): wins 14 (as it was), 16 (`army=80`), 24 (`clock=480`).
    /// Against as it was, `clock=480` won 10 games it did not and lost
    /// none it won (sign test p 0.002); 6 of the 10 were decided after
    /// 8:00 (planet 7 map A and seed 1, planet 6 seed 2, planet 5 map A
    /// and seeds 1 and 3), the other 4 before it, where the arms play the
    /// same code, so they are the 1070's run-to-run spread (6 against 0,
    /// p 0.03). `army=80` stays off: its 2 extra wins and 1 loss are
    /// mostly games that never held 80.
    pub clock: f32,
    /// **Storm first** (12-04, the bot thread; Scott's pick that the bot
    /// win steps 5-6): once `storming` holds, the commander attacks
    /// (`think::decide`) and the hunt goes for the origin before the
    /// slime's other crystals (`starve`), a stalled push (`push`) or more
    /// pumps (`more`). Without it the storm's trigger only reached the
    /// siege when no other work was left: an attacking squad starves the
    /// slime's crystals first (`starve` 6), so on Fair and Hard steps 5-6
    /// the origin stood untouched at its most in every macro2 game
    /// (6aa53217, 27 arms, 432 games: all 73 wins on four Safe cells),
    /// with 30-87 soldiers standing at 600 s. 0: off.
    pub stormfirst: u32,
    /// **Storm first, late** (12-10, the bot thread; Scott kept the bot on
    /// Hard 5-6): as `stormfirst`, but only once the slime is down to this
    /// share of its size when the bot landed, with `stormarmy` soldiers,
    /// whatever the clock. `stormfirst` stormed early and died (a dead
    /// end, 12-04). hard2 (e94ba27a, Hard steps 5-6, 3600 s) left the
    /// plan's two Hard survivors open at the hour: 5:4 with 116 soldiers
    /// and the slime worn to 27% of its landing (39,000 at 3,300 s) and
    /// the origin at its most, never stormed; 6:3 with 200 soldiers (the
    /// cap), 12 pumps and a bank of 15,700 unspent at 3,300 s, the slime
    /// at 145,000-220,000 (its landing 132,000) and the squad harvesting
    /// and attacking far from its core (the 1070 films, 12-10). This
    /// answers 5:4, not 6:3. 0: off.
    pub stormlow: f32,
    /// **Storm first, big** (12-11, the bot thread, for hard2's 6:3 Hard
    /// above: 200 soldiers, the cap, and 15,700 in the bank with nothing
    /// to buy, the slime above its landing size and the origin untouched
    /// for the last half hour): as `stormfirst`, but only once this many
    /// soldiers stand, whatever the clock and the slime. 0: off.
    pub stormbig: u32,
    /// **The storm walks straight** (12-11, the bot thread): while
    /// `storm_first` holds, the edge walk (`Plan::edge`) is skipped, so the
    /// siege's order (the origin's crystal, or a stand by the origin)
    /// is walked the game's way, through the slime on it. The 1070 film of
    /// hard4's 6:3 Hard with `stormbig=100` (obs/films-63-storm/): the
    /// commander stormed 34 times from 2,700 s and the hunt ordered the
    /// siege (`Clear` on the home crystal 500 away, where the origin sat),
    /// but each second the edge walk re-ordered a short `Move` to "the
    /// slime's edge" or "out of the slime's reach", so the squad of 91-101
    /// moved 30 units in 100 s beside crystals of 20,000-35,000 walkers,
    /// fell back at 2,865 s, and the origin was never touched. 0: off.
    pub stormwalk: u32,
    /// **The look-ahead on this planet** (12-11, the bot thread): the
    /// league's `ahead=SECS[:EVERY[:ALTS[:UNTIL]]]` (`league/saves.rs`) as a
    /// dial of the plan's stage, so the run plan can play it on the steps
    /// where it was measured (a plan stage is a planet's). The command
    /// line's `ahead=` wins over it. Only a league game plays it (it needs
    /// the league's saves): `league=`, and so the run bot (`runbot=` is a
    /// league run); a `strat:` hand in the window reads and ignores it.
    /// ahead4 (91a7a975, steps 5-6, seeds 1-6, Fair and Hard, 3600 s, on
    /// the 1070): `30:30::600` against the plan, better in 15 pairs and
    /// worse in 3 (p 0.008); won Fair 12 of 12 (the plan 8) and Hard 2 of
    /// 6. Empty (or `0`, `off`): none.
    pub ahead: String,
    /// The squad the storm's slime and clock triggers need (`storm`,
    /// `clock`; `STORM_ARMY` until 12-04). On Fair steps 5-6 the army sat
    /// at 30-36 for minutes (storm1's 5 1 Fair: 34 at 600 s), under 40,
    /// so no storm dial changed its game.
    pub stormarmy: u32,
    /// **Push when stalled** (2026-11-28, the nightly's red Trunk): with
    /// no harvest and no new 1% low of the slime for `push` seconds, the
    /// squad clears the slime's crystal with the fewest walkers on it,
    /// whatever `per` says, and keeps at it until that crystal is dry or
    /// the stall ends. On run seed 2's step 3 (lavapipe, main 9a5ec6c) the
    /// bot was broke with 11 soldiers from 4:10 while the slime held the
    /// home (9,600 walkers) and one other crystal (7,400) and regrew as
    /// fast as the squad's stand killed it: 2:30 with the slime at 12,500
    /// give or take 300, then the heart siege; CI's seed 2 lost at 7:56
    /// with a 3:44 stall. 0: off. On at 40 since the arms batch of 11-28
    /// (GitHub, f147c81a, planet 3 on run seeds 1 to 8 and the nightly's
    /// runs 2 and 3, as is against 40): the longest stall fell in 7 pairs,
    /// rose in none, 3 tied (sign test p 0.008); planet 3 seed 4 went from
    /// a loss at 8:42 (stall 316 s) to a win at 5:34, no win was lost; the
    /// push costs soldiers (seed 3 lost 38 against 17, seed 7 41 against
    /// 14). Stalls over a minute remain on 5 of 10 (64 to 154 s).
    pub push: f32,
    /// **Wall in first** (11-28, from the owner's play logs: he lays a wall
    /// in a planet's first seconds, 4.5 s on the Trunk and 1.3 s on planet
    /// 4, where the bot built none and the hunt, #895, wiped its 9 soldiers
    /// by 0:41 to 0:53 on CI's planet 3): once, in the first 15 s, an arc of
    /// three wall pieces this many cells from the squad, across the way
    /// to the heaviest slime, which the squad then raises as any ghost.
    /// 0: never.
    pub wallin: f32,
    /// **The commander** (11-29, `strat/think.rs`): 1 reads the map, the
    /// slime and the squad every 5 s and picks a posture (expand, fortify,
    /// harvest, attack, fall back, mop up) that rewrites the economy and
    /// timing dials; 0 plays the dials as given; 2 also reads the danger
    /// net (`think.rs`) and stops an attack whose chance of a win falls.
    pub think: u32,
    /// The commander's exploration (11-30 review: "won from here" cannot
    /// rank actions the logs never vary): the share of settled thoughts
    /// that take a posture at random in place of the rule's, logged with
    /// its odds in the observation rows. 0 (the default) never; for
    /// logging runs only.
    pub explore: f32,
    /// **Learned postures** (11-30, road map: learn the judgments): on a
    /// settled thought the commander takes the posture a value model
    /// (`research/posture-value/`, fitted on the `explore` arm's random
    /// postures) rates best, when it beats the rule's pick by this margin
    /// in the model's units (the slime's log change over the next minute).
    /// 0 (the default) never; the run plan sets it.
    pub learn: f32,
    /// **The look-ahead distilled** (12-09, the bot thread; Scott 12-01:
    /// learn the choices, not hand rules): every `think::DISTIL_EVERY`
    /// seconds from `think::DISTIL_FIRST` the commander holds for the
    /// next `DISTIL_EVERY` seconds the posture a model of the look-ahead
    /// bot's picks rates best, when it rates over this margin above the
    /// plan's own choice, else lets the plan choose
    /// (`research/drills/ahead_fit.py`, weights in
    /// `research/drills/distil-weights.txt`; the model's units are the
    /// change in the look-ahead's `value` over 30 s). 0 (the default)
    /// never; needs `think`.
    pub distil: f32,
    /// **Keep distance** (11-30, the owner's notes on the films: the
    /// squads ran through the middle of the slime): the controlled squad's
    /// walks re-planned round the slime, stopping this share of its range
    /// from it to shoot (`strat/edge.rs`). 0: off.
    pub edge: f32,
    /// **The front** (11-30, the owner's notes on the films: no clearing
    /// one area and moving forward, no taking more crystals): the next
    /// crystal to drain is scored by worth, the slime guarding it, the walk
    /// with slime on the way, and its distance from held ground
    /// (`edge::front_pick`), not by worth over distance. 0: off.
    pub front: u32,
    /// **Bunker** (12-01, the owner's notes: "not going to a defendable
    /// location to bunker down"): with `think`, 1 makes the fall back stand
    /// at the map's narrowest walk between the slime and home
    /// (`think::bunker`) instead of at home. 0: off.
    pub bunker: u32,
    /// **Kite while falling back** (12-02): with `think`, while the
    /// commander's posture is the fall back, `between` kites at this share
    /// of the range (as `kite`, the larger of the two). The fall back walks
    /// home and stands there, and `edge` only re-plans walks, so slime that
    /// followed the squad home met it standing: a forced fall back from a
    /// step 5 Hard save lost 8 of 9 soldiers in 20 s. Drill kite1 (27
    /// moments of steps 5-8 Hard, 30 s): soldiers lost by +30 s, fallback
    /// 3.88, with kiting at 0.7 2.65, better in 19 moments and worse in 2.
    /// Kiting all the time (`kite=0.7`, curve ff5b77cc) kept the squad
    /// longer (14 cells to 9) but cut less slime (20 to 9) and won no more
    /// (5 to 5), so it is kept to the fall back. 0: off.
    pub fallkite: f32,
    /// **Press** (12-02): with `think`, the commander attacks on its kill
    /// rate only when the squad's kills a second beat the slime's growth
    /// by this factor (`think::EDGE`, 1.5, when 0). On the food-sized
    /// slime, which regrows what the squad kills, the posture drill
    /// postures1 (93 moments, 60 s) found forcing harvest beat the plan
    /// (which mostly attacked) by 336 food a moment counting soldiers at
    /// 400, and forcing attack matched it; curve arms `press3` and
    /// `press10` attack less. 0: `EDGE`.
    pub press: f32,
    /// **The flee map** (12-03, the RTS research's second idea, Brogue's
    /// safety map; `edge::flee`): while kiting (`kite`, `fallkite`) the
    /// squad steers down the walking distance from slime times minus
    /// this, relaxed once more as a walk, instead of straight away from
    /// the slime's middle in reach, which walks a squad into rock, water
    /// or a corner with the slime behind it. Brogue's factor is 1.2. 0:
    /// straight away, as before. Drill flee1 (1d9db2ad, 61 saves of steps
    /// 5-8, 30 s, 2 repeats): with kiting at 0.7 it kept +0.11 (se 0.20)
    /// soldiers at 1.2 and +0.24 (se 0.40) at 2, falling back -0.06 (se
    /// 0.24): nothing measurable on these maps, so it stays off
    /// (`Reports/dead-ends.md`).
    pub flee: f32,
    /// **The commander's thresholds** (12-03, after the RTS research: the
    /// bots that do best tune a few numbers inside a fixed structure, and
    /// the drills found no micro setting that changes a whole game, while
    /// steps 7-8 lose with armies of 10-30). Each is a number `think::decide`
    /// used as a constant, at the same value by default, so a curve can
    /// tune them. `bleed`: the share of the army lost inside 20 s (at
    /// least 3 soldiers) that sends it back.
    pub bleed: f32,
    /// The share of the army it fell back from at which a fall back ends.
    pub rebuilt: f32,
    /// The slime's growth over the last minute (as a factor) that sends a
    /// squad at its crystals ("losing ground").
    pub lose: f32,
    /// The fewest soldiers the commander attacks with (0: 6 on its kill
    /// rate, 8 when losing ground, as before).
    pub minarmy: u32,
    /// Below this army, with pumps paying and nothing pressing, the
    /// commander builds the army at home (expand) before anything else,
    /// and an expanding squad this big goes out to take crystals.
    pub homearmy: u32,
    /// **The learned mover** (12-01, the choice hierarchy's level 3; Scott:
    /// learn the choices, not hand rules): every 10 s the main squad walks
    /// to the grid cell a model fitted on the move drill rates best, when it
    /// beats the plan's own walk by this margin in the drill's units (the
    /// change in the chance of winning the planet a minute on;
    /// `strat/mover.rs`). 0 (the default, and the run plan's): off. The
    /// pooled fit beat the plan held out by game in the drill (180 moments
    /// better, 116 worse of 354), but on in whole games (0.01, the capped
    /// curve 8b88a6d6) the squad was wiped in 53 of 61 against 27 of 61.
    pub mover: f32,
    /// **Wall the choke** (11-30, the bot review's first hole; the owner's
    /// opening: a wall across the gap between his crystals and the slime in
    /// the first seconds, a door cut in it, pumps behind it): the map read
    /// (`strat/map.rs`) finds the cheapest wall run, rock to rock, that cuts
    /// every walk from the slime to home and the most of our crystals the
    /// landing bank pays for, less a pump; the squad walks to each piece and
    /// lays it, cuts one door where the slime's walks cross it, and only
    /// then does the bank go to pumps, which take the crystals behind the
    /// wall first. With no affordable choke it falls back to `wallin`.
    /// Off by default for now: the commander (`think.rs`) is to turn it on
    /// once paired games say it helps. The number is the share of the
    /// landing bank the wall may take (1 is read as 0.9): at 0.9 it was
    /// worse on 8 of 10 safe maps at 150 s, the wall eating the opening
    /// bank, so a lower share walls only the cheap chokes and leaves a
    /// pump's price.
    pub choke: f32,
    /// **Objectives** (11-30, road map step 5, `strat/jobs.rs`): with
    /// `think`, 1 lets the commander split a guard squad off the main one
    /// for the second job (a pressed pump, the choke's door) while the main
    /// squad plays the posture, and merge it back when the job is quiet.
    /// 2 (12-09): as 1, and a pump's job counts the raids marching at it
    /// (`jobs::value`). 0 (the default): one squad, as before.
    pub jobs: u32,
    /// **Fire discipline** (11-30, the bot review's hole 2): the owner
    /// switches stance about 2.2 times a minute and lets go of the volley
    /// against scattered walkers; the bot volleyed the whole squad at the
    /// heaviest square in reach whenever one held 8 walkers, so against
    /// loose slime every soldier shot one square while walkers on the
    /// others bit them. 1 plays `fire_turn`'s rules: the volley only on a
    /// clump (`clump`), otherwise the volley let go and each soldier on
    /// its own, at Free fire out, Defend at a post, Hold fire while the
    /// squad walks to build with no slime near (a shot is free, but every
    /// hit lays the alarm that bursts the Sporer's spores and wakes the
    /// Sleeper and the Dozer). 0 (the default): the volley always.
    pub stance: u32,
    /// **Spread by situation** (11-30, hole 6: he sets spread 668 times in
    /// 106 logs, the bot never did): 1 stands the squad tight at a post,
    /// loose against scattered slime and wide while members burn
    /// (`fire_turn`); the squeeze (`Rules::squeeze`) still narrows it in
    /// gaps. 0 (the default): the squad's spread as it is.
    pub spread: u32,
    /// **The cup by situation** (12-12, Scott's arc formation, #1349: the
    /// bot never picked a shape): 1 stands a squad of `ARC_LEAST` or more
    /// in a cup (a picked `Formation::Arc`: its ranks bent round a point
    /// 0.8 of its reach ahead, so every gun reaches a clump there) facing
    /// its volley's mark while `ARC_AHEAD` of the slime in reach is within
    /// 60 degrees of it, and in a blob again once slime comes round its
    /// sides, a quarter of it is bitten or there is no mark
    /// (`fire_turn`), at most every 3 s. 0 (the default): the squad's
    /// shape as it is. Judged on its own short outcome (health lost by
    /// the squad over +20 s, kills; Scott's 12-02 rule), by a branch drill
    /// (`MOVES=-;arc=1`, `research/drills/moves.sh`): cup1 (12-12, steps
    /// 3-4, 70 moments) found no gain, less hurt 25, more 30 (p 0.59),
    /// so it stays off till line of fire (`Reports/dead-ends.md`).
    pub arc: u32,
    /// The volley's clump under `stance`: walkers a soldier in the 3x3
    /// squares round the volley's mark (a square is 4 cells); below it
    /// the volley is let go, and taken again at 1.5 times it.
    pub clump: f32,
    /// **The energy shield** (12-04, the shields thread; the owner's 11-30
    /// "bot pieces go on when they land"): with the shield bought, Space
    /// for the bot: the squad raises its bubble when this many walkers
    /// touch its soldiers (the films' `shield_auto`, 3), and never breaks
    /// it by hand. 0: never.
    pub shield: f32,
}

/// The run's loadout the holding groups fire with `arm=1` (`Run::loadouts`:
/// 0 the squads', 1 the turrets', so the first new one).
pub(super) const GROUPS: usize = 2;

impl Default for Plan {
    /// The run bot's play (`hands::bot_hand`).
    fn default() -> Self {
        Plan {
            pumps: 0,
            walk: 4.0,
            up: 0,
            guard: 0,
            turrets: 0,
            mortars: 0,
            sprayers: 0,
            hunters: 0,
            walls: 0,
            lure: false,
            guard_first: true,
            hold: 0,
            go: 30,
            cap: 80,
            back: 0.5,
            per: 200.0,
            defend: false,
            more: 0,
            take: 0,
            shop: ["strike", "rate", "hp", "squad", "harvest", "range", "bank"].map(String::from).to_vec(),
            cards: 1,
            counter: 1,
            own: None,
            aim: 1.0,
            kite: 0.0,
            split: 0,
            group: 4,
            want: Vec::new(),
            mop: 0,
            grow: 0.0,
            regroup: 0,
            spare: 0,
            shelf: true,
            starve: 0,
            deep: false,
            points: 0,
            fire: 0.0,
            standoff: 0.0,
            mines: 0,
            blast: 0,
            gun: None,
            body: None,
            arm: 0,
            want2: Vec::new(),
            tcards: Vec::new(),
            order: Vec::new(),
            drops: 0,
            cool: 0.0,
            broke: 20.0,
            siege: 3.0,
            brace: 0,
            dodge: 0.0,
            sidestep: 0.0,
            shy: 0.0,
            storm: 0.5,
            army: 0,
            clock: 480.0,
            stormfirst: 0,
            stormlow: 0.0,
            stormbig: 0,
            stormwalk: 0,
            ahead: String::new(),
            stormarmy: STORM_ARMY as u32,
            push: 40.0,
            wallin: 0.0,
            think: 0,
            explore: 0.0,
            learn: 0.0,
            distil: 0.0,
            edge: 0.0,
            front: 0,
            bunker: 0,
            fallkite: 0.0,
            press: 0.0,
            flee: 0.0,
            bleed: 0.2,
            rebuilt: 0.7,
            lose: 1.25,
            minarmy: 0,
            homearmy: 12,
            mover: 0.0,
            choke: 0.0,
            jobs: 0,
            stance: 0,
            spread: 0,
            arc: 0,
            clump: 15.0,
            shield: 3.0,
        }
    }
}

/// Named families, each a starting point the search moves from: the dials
/// after the name win.
pub(super) const PRESETS: [(&str, &str); 8] = [
    // The run bot as it is (drain, buy, hunt).
    ("bot", ""),
    // Everything into soldiers and straight at the slime.
    ("rush", "go=0,cap=200,shop=strike/rate/hp/squad/range"),
    // Pumps and their upgrades first, a small squad until the income is up.
    ("econ", "pumps=4,up=2,hold=4,go=40,more=4,shop=pump+/bank/squad/strike/rate/hp"),
    // Pumps behind turrets, walls and a lure; the squad stays home long.
    ("turtle", "pumps=2,guard=2,turrets=3,walls=1,lure=1,hold=4,go=60,defend=1,more=2,shop=turret/turret+/pump+/strike/rate/hp"),
    // The owner's planet 3 (11-18 22:10Z): a pump, four turrets round it,
    // walls, a second pump, soldiers from 2:10, out at about 40.
    ("scott", "pumps=3,guard=1,turrets=4,walls=1,hold=4,go=40,defend=1,more=2,shop=turret/strike/rate/hp/pump+"),
    // A kill zone: turrets and a lure, no walls.
    ("lure", "pumps=2,guard=1,turrets=4,lure=1,hold=4,go=50,defend=1,more=2,shop=turret/turret+/strike/rate/hp"),
    // Pumps, no defences, a big squad early that takes crystals.
    ("boom", "pumps=2,hold=2,go=20,more=6,cap=120,shop=pump+/squad/strike/rate/hp"),
    // The run bot with pumps on what it takes in place of draining.
    ("taker", "more=8,go=20,shop=strike/rate/hp/pump+/squad"),
];

impl Plan {
    /// Every dial's key, for the search and the docs.
    pub const DIALS: [&'static str; 89] = ["pumps", "walk", "up", "guard", "turrets", "walls", "lure", "first", "hold", "go", "cap", "back", "per", "defend", "more", "take", "shop", "cards", "own", "name", "aim", "kite", "split", "group", "want", "mop", "grow", "regroup", "spare", "shelf", "starve", "deep", "points", "fire", "standoff", "mines", "blast", "gun", "arm", "want2", "tcards", "order", "drops", "cool", "broke", "siege", "brace", "storm", "mortars", "sprayers", "hunters", "body", "army", "clock", "push", "wallin", "counter", "think", "explore", "learn", "edge", "front", "bunker", "fallkite", "press", "flee", "bleed", "rebuilt", "lose", "minarmy", "homearmy", "mover", "choke", "jobs", "stance", "spread", "arc", "clump", "shield", "stormfirst", "stormarmy", "dodge", "distil", "sidestep", "stormlow", "stormbig", "ahead", "stormwalk", "shy"];

    /// `PRESET,key=value,...` (either part may be missing).
    pub fn parse(spec: &str) -> Result<Plan, String> {
        let mut p = Plan::default();
        for w in spec.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            match w.split_once('=') {
                None => {
                    let (_, dials) = PRESETS.iter().find(|x| x.0 == w).ok_or_else(|| format!("strat: no preset {w} ({})", PRESETS.map(|x| x.0).join(", ")))?;
                    let base = Plan::parse(dials)?;
                    p = Plan { own: p.own.take().or(base.own.clone()), ..base };
                }
                Some((k, v)) => p.set(k, v)?,
            }
        }
        Ok(p)
    }

    fn set(&mut self, k: &str, v: &str) -> Result<(), String> {
        let num = |v: &str| v.parse::<f32>().map_err(|e| format!("strat: {k}={v}: {e}"));
        let whole = |v: &str| num(v).map(|x| x.max(0.0).round() as u32);
        match k {
            "pumps" => self.pumps = whole(v)?,
            "walk" => self.walk = num(v)?.max(0.1),
            "up" => self.up = whole(v)?.min(2),
            "guard" => self.guard = whole(v)?,
            "turrets" => self.turrets = whole(v)?.min(8),
            "mortars" => self.mortars = whole(v)?.min(4),
            "sprayers" => self.sprayers = whole(v)?.min(4),
            "hunters" => self.hunters = whole(v)?.min(4),
            "body" => {
                self.body = match v {
                    "none" => None,
                    "grenade" | "mine" => Some(v.to_string()),
                    k => return Err(format!("strat: body={k}: grenade, mine or none")),
                }
            }
            "walls" => self.walls = whole(v)?.min(2),
            "lure" => self.lure = num(v)? > 0.0,
            "first" => self.guard_first = v == "guard",
            "hold" => self.hold = whole(v)?,
            "go" => self.go = whole(v)?,
            "cap" => self.cap = whole(v)?.max(1),
            "back" => self.back = num(v)?.clamp(0.0, 1.0),
            "per" => self.per = num(v)?.max(1.0),
            "defend" => self.defend = num(v)? > 0.0,
            "more" => self.more = whole(v)?,
            "take" => self.take = whole(v)?.min(1),
            "shop" => self.shop = v.split('/').filter(|s| !s.is_empty()).map(String::from).collect(),
            "cards" => self.cards = whole(v)?.min(2),
            "counter" => self.counter = whole(v)?.min(2),
            "think" => self.think = whole(v)?.min(2),
            "explore" => self.explore = num(v)?.clamp(0.0, 1.0),
            "learn" => self.learn = num(v)?.clamp(0.0, 10.0),
            "distil" => self.distil = num(v)?.clamp(0.0, 10.0),
            "edge" => self.edge = num(v)?.clamp(0.0, 2.0),
            "front" => self.front = whole(v)?.min(1),
            "bunker" => self.bunker = whole(v)?.min(1),
            "mover" => self.mover = num(v)?.clamp(0.0, 1.0),
            "own" => self.own = Some(v.split('/').filter(|s| !s.is_empty()).map(String::from).collect()),
            "aim" => self.aim = num(v)?.clamp(1.0, 20.0),
            "kite" => self.kite = num(v)?.clamp(0.0, 1.0),
            "fallkite" => self.fallkite = num(v)?.clamp(0.0, 1.0),
            "press" => self.press = num(v)?.max(0.0),
            "flee" => self.flee = num(v)?.clamp(0.0, 10.0),
            "bleed" => self.bleed = num(v)?.clamp(0.01, 1.0),
            "rebuilt" => self.rebuilt = num(v)?.clamp(0.0, 2.0),
            "lose" => self.lose = num(v)?.max(1.0),
            "minarmy" => self.minarmy = whole(v)?,
            "homearmy" => self.homearmy = whole(v)?,
            "split" => self.split = whole(v)?.min(12),
            "group" => self.group = whole(v)?.clamp(1, 40),
            "want" => self.want = v.split('/').filter(|s| !s.is_empty()).map(String::from).collect(),
            "mop" => self.mop = whole(v)?,
            "grow" => self.grow = num(v)?.max(0.0),
            "regroup" => self.regroup = whole(v)?,
            "spare" => self.spare = whole(v)?.min(20),
            "shelf" => self.shelf = num(v)? > 0.0,
            "starve" => self.starve = whole(v)?,
            "deep" => self.deep = num(v)? > 0.0,
            "points" => self.points = whole(v)?,
            "fire" => self.fire = num(v)?.clamp(0.0, 1.0),
            "standoff" => self.standoff = num(v)?.clamp(0.0, 0.95),
            "mines" => self.mines = whole(v)?.min(12),
            "blast" => self.blast = whole(v)?,
            "gun" => {
                self.gun = match v {
                    "" | "0" | "none" => None,
                    "any" => Some(v.to_string()),
                    k => Some(slime_mould::mould::guns::GunKind::parse(k).ok_or_else(|| format!("strat: gun={k}: rifle, carbine, long, scatter, any or none"))?.key().to_string()),
                }
            }
            "arm" => self.arm = whole(v)?.min(1),
            "want2" => self.want2 = v.split('/').filter(|s| !s.is_empty()).map(String::from).collect(),
            "tcards" => self.tcards = v.split('/').filter(|s| !s.is_empty()).map(String::from).collect(),
            "order" => self.order = v.split('/').filter(|s| !s.is_empty()).map(String::from).collect(),
            "drops" => self.drops = whole(v)?,
            "cool" => self.cool = num(v)?.max(0.0),
            "broke" => self.broke = num(v)?.max(0.0),
            "siege" => self.siege = num(v)?.max(0.0),
            "brace" => self.brace = whole(v)?,
            "dodge" => self.dodge = num(v)?.max(0.0),
            "sidestep" => self.sidestep = num(v)?.max(0.0),
            "shy" => self.shy = num(v)?.max(0.0),
            "storm" => self.storm = num(v)?.max(0.0),
            "army" => self.army = whole(v)? as usize,
            "clock" => self.clock = num(v)?.max(0.0),
            "stormfirst" => self.stormfirst = whole(v)?,
            "stormlow" => self.stormlow = num(v)?.clamp(0.0, 1.0),
            "stormbig" => self.stormbig = whole(v)?,
            "stormwalk" => self.stormwalk = whole(v)?.min(1),
            "ahead" => {
                self.ahead = match v.trim() {
                    "" | "0" | "off" => String::new(),
                    a => {
                        crate::league::saves::parse_ahead(a)?;
                        a.to_string()
                    }
                }
            }
            "stormarmy" => self.stormarmy = whole(v)?,
            "push" => self.push = num(v)?.max(0.0),
            "wallin" => self.wallin = num(v)?.max(0.0),
            "choke" => self.choke = num(v)?.clamp(0.0, 0.9),
            "jobs" => self.jobs = whole(v)?.min(2),
            "stance" => self.stance = whole(v)?.min(1),
            "spread" => self.spread = whole(v)?.min(1),
            "arc" => self.arc = whole(v)?.min(1),
            "clump" => self.clump = num(v)?.max(0.0),
            "shield" => self.shield = num(v)?.max(0.0),
            // A label for the league's rows; the hand ignores it.
            "name" => {}
            _ => return Err(format!("strat: no dial {k} ({})", Plan::DIALS.join(", "))),
        }
        Ok(())
    }

    /// The run owns unlock `key` (`Run::has`): walls alone when not given.
    pub fn owns(&self, key: &str) -> bool {
        match &self.own {
            Some(o) => o.iter().any(|x| x == key),
            None => key == "walls",
        }
    }
}

/// One building the plan wants, and the building that stands for it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Site {
    kind: Kind,
    at: (f32, f32),
    /// `Game::buildings` index once placed.
    b: Option<usize>,
    /// Times placed: a site lost three times is given up.
    tries: u8,
}

/// Serialized in a league save (`branch.rs`), so a branch plays on with
/// the bot's clocks, pump and defence lists.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Memory {
    spec: String,
    plan: Plan,
    /// Home: the first pump's crystal, else the landing.
    home: Option<(f32, f32)>,
    /// Pumps placed, by crystal, in order; each one's defences.
    pumps: Vec<(usize, Vec<Site>)>,
    /// When the bank started saving for the next building.
    saving: Option<f32>,
    /// The run bot's crystal memory: the crystal worked, its harvest when
    /// its clock started, when the clock started (it waits while the squad
    /// closes in) and the squad's nearest approach to it yet; crystals left
    /// until when; crystals ever left.
    work: Option<(usize, f32, f32, f32)>,
    left: Vec<(usize, f32)>,
    barren: Vec<usize>,
    /// Crystals a pump was refused on.
    refused: Vec<usize>,
    /// Crystals whose pump was eaten, until when they wait.
    eaten: Vec<(usize, f32)>,
    /// The ghost the squad is raising: which, since when, when a builder
    /// first reached it, and the squad's nearest approach and its time.
    /// It is called off (its price comes back) 40 s after a builder
    /// reached it, or, while none has, once the squad has come no nearer
    /// for 20 s; a pump called off unreached refuses its crystal for good.
    /// Until 11-24 a flat 40 s ran from the order. On batch x's planet 7
    /// map B the squad walked 50 cells toward a pump 464 away and stood
    /// at 405 for good, so the flat 40 s called it off, then picked the
    /// same crystal again later (two pumps and a hunter called off, 139
    /// of the first 330 s building, 6 to 8 soldiers, income 4,122 in
    /// 330 s on software Vulkan; 2,911 in 600 s on the 1070). Counting
    /// the 40 s only from arrival, alone, was worse: the squad stood for
    /// 120 s at each ghost (331 of 330 s building).
    raising: Option<Raising>,
    /// Soldiers ever bought and the most alive, for the league's row.
    pub bought: u32,
    pub peak: usize,
    /// Seconds the squad spent home, out, building and stepping back.
    pub secs: [u32; 4],
    /// Holding groups (`Plan::split`): squad and its crystal.
    held: Vec<(usize, usize)>,
    /// The slime at the landing (`Plan::grow`), and whether the plan is
    /// switched to soldiers now.
    start: f32,
    rushing: bool,
    /// The squad has been out (`Plan::regroup`), and is home rebuilding.
    been_out: bool,
    regrouping: bool,
    /// Seconds switched to soldiers and falling back, for the league's row.
    pub switched: [u32; 2],
    /// Each member's health at the last turn (`Plan::fire`), and seconds
    /// stepped back from fire, for the league's row.
    hp: Vec<(usize, f32)>,
    pub burnt: u32,
    /// Blasts thrown and mines laid (`tools`).
    tools: [u32; 2],
    /// The drops the squad set out for, by the tick each landed
    /// (`Plan::drops`).
    chased: Vec<u64>,
    /// Where members stood in fire, and until when the hunt keeps off
    /// (`Plan::cool`); seconds spent stepping out of it.
    hot: Vec<((f32, f32), f32)>,
    pub cooled: u32,
    /// Turns the squad spent braced for a raid (`Plan::brace`).
    pub braced: u32,
    /// Turns the squad spent dodging a raid (`Plan::dodge`).
    #[serde(default)]
    pub dodged: u32,
    /// Turns the squad spent stepping aside from a mini-boss's pounce or
    /// roll (`Plan::sidestep`), and whether this turn was one (the edge
    /// walk leaves it alone).
    #[serde(default)]
    pub sidestepped: u32,
    #[serde(default)]
    stepping: bool,
    /// The harvest at its last rise, and when (`Plan::broke`).
    harvest_at: (f32, f32),
    /// The siege's closing in (`hunt`): the origin's fewest members, when
    /// they last fell or the stand last stepped in, and the steps taken.
    siege_low: Option<(u32, f32, u32)>,
    /// The slime's last 1% low and when (`Plan::push`), and the crystal
    /// the squad is pushing onto.
    mould_low: (u32, f32),
    pushing: Option<usize>,
    /// The wall-in arc was laid (`Plan::wallin`).
    walled_in: bool,
    /// The commander (`Plan::think`).
    mind: think::Mind,
    /// The map read (`Plan::choke`, `strat/map.rs`), and the choke chosen
    /// from it with which pieces are laid and whether the door is cut.
    /// Not saved (`strat/branch.rs`): read again on the first turn after a
    /// load, as after a wall change.
    #[serde(skip)]
    map: Option<map::MapRead>,
    choke: ChokeJob,
    /// The objectives' guard squad (`Plan::jobs`).
    #[serde(default)]
    jobs: jobs::Jobs,
    /// Fire discipline and spread (`Plan::stance`, `Plan::spread`).
    fight: Fight,
    /// The main squad's slime grid for the last seconds, newest first, and
    /// the second the newest is of (`strat/view.rs`).
    view: Vec<Vec<u32>>,
    view_t: Option<f32>,
    /// The game second of the learned mover's next pick (`strat/mover.rs`).
    mover_t: Option<f32>,
}

/// What `fire_turn` keeps between moments.
#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Fight {
    /// The last turn's job, `fin`'s index: home, out, build, back. The
    /// fire is chosen at the top of the turn, before the job is, so it
    /// plays the last one's (a second late at most; `between` plays it
    /// too).
    job: u8,
    /// The slime round the squad is loose: the volley is let go.
    loose: bool,
    /// When the spread was last set.
    spread_at: f32,
    /// Turns in each fire mode (volley, free, defend, hold) and spread
    /// changes, for the league's row.
    secs: [u32; 4],
    spreads: u32,
    /// When the shape was last set (`Plan::arc`), and turns stood in a
    /// cup, for the league's row.
    #[serde(default)]
    arc_at: f32,
    #[serde(default)]
    cups: u32,
}

/// Where the wall across the choke stands (`Plan::choke`).
#[derive(Default, serde::Serialize, serde::Deserialize)]
enum ChokeJob {
    /// Not planned yet.
    #[default]
    Unread,
    /// No affordable choke: `wallin` plays instead.
    None,
    /// Being laid: the plan, the pieces laid, the door cut.
    Laying(map::Choke, Vec<bool>, bool),
    /// Laid (or given up at `CHOKE_BY`): pumps prefer what is behind it.
    Laid(map::Choke),
}

impl ChokeJob {
    fn plan(&self) -> Option<&map::Choke> {
        match self {
            ChokeJob::Laying(c, ..) | ChokeJob::Laid(c) => Some(c),
            _ => None,
        }
    }
}

/// Seconds after the landing by which the choke's pieces are laid or
/// given up, so a squad that cannot reach a piece does not hold the bank
/// for good (the owner cut his door at 22 s on planet 6).
const CHOKE_BY: f32 = 60.0;

thread_local! {
    static MEM: RefCell<Memory> = RefCell::new(Memory::default());
    /// The holding groups' gun and cards (`Plan::arm`), from the run's
    /// `GROUPS` loadout: the hand sees only the game, so the league sets
    /// it before each planet (`arm_groups`).
    static GROUP_ARMS: RefCell<Option<(Gun, Vec<rounds::Card>)>> = const { RefCell::new(None) };
}

/// What the holding groups fire on the next planet: the run's `GROUPS`
/// loadout's gun (with the run's upgrades) and cards, or None (they fire
/// the main squad's, as a split keeps).
pub(super) fn arm_groups(r: &Run) {
    let a = r.gun_of(GROUPS).map(|_| (r.squad_gun(GROUPS), r.cards_of(GROUPS)));
    GROUP_ARMS.with_borrow_mut(|g| *g = a);
}

/// What the league reads back after a game: soldiers bought, the most
/// alive, and the seconds home, out, building and stepping back.
pub(super) fn tally() -> (u32, usize, [u32; 4]) {
    MEM.with_borrow(|m| (m.bought, m.peak, m.secs))
}

/// Seconds the plan spent switched to soldiers (`grow`) and falling back
/// home (`regroup`).
pub(super) fn switched() -> [u32; 2] {
    MEM.with_borrow(|m| m.switched)
}

/// The commander's row for the league (`Plan::think`): seconds in each
/// posture (expand/fortify/harvest/attack/fallback/mop) and changes.
pub(super) fn thought() -> String {
    MEM.with_borrow(|m| {
        let s = m.mind.secs;
        format!("{}/{}/{}/{}/{}/{}:{}", s[0], s[1], s[2], s[3], s[4], s[5], m.mind.changes)
    })
}

/// The commander's observation rows (`LARDER_OBS`), taken, and the
/// header they go under; None when not logging.
pub(super) fn observations() -> Option<(String, Vec<String>)> {
    think::logging().then(|| (think::obs_header(), MEM.with_borrow_mut(|m| std::mem::take(&mut m.mind.obs))))
}

/// The building rows (`LARDER_OBS`, `think::log_buildings`), taken, and
/// their header; None when not logging.
pub(super) fn building_rows() -> Option<(String, Vec<String>)> {
    think::logging().then(|| {
        let rows = MEM.with_borrow_mut(|m| std::mem::take(&mut m.mind.built));
        (think::bld_header(), rows.into_iter().map(|(r, s, w, t)| format!("{r},{s},{w},{t}")).collect())
    })
}

/// The guard squads (`Plan::jobs`): sent, merged back, seconds out.
pub(super) fn guards() -> String {
    MEM.with_borrow(|m| format!("{}/{}/{}", m.jobs.splits, m.jobs.merges, m.jobs.secs))
}

/// Turns the squad spent dodging a raid (`Plan::dodge`).
pub(super) fn dodged() -> u32 {
    MEM.with_borrow(|m| m.dodged)
}

/// Turns the squad spent stepping aside from a mini-boss (`Plan::sidestep`).
pub(super) fn sidestepped() -> u32 {
    MEM.with_borrow(|m| m.sidestepped)
}

/// Turns the squad stepped back from fire (`Plan::fire`).
pub(super) fn burnt() -> u32 {
    MEM.with_borrow(|m| m.burnt)
}

/// Slime squares (`mould_grid`) round a point and on a line, shared by
/// the volley, the hunt and the defences.
pub(super) struct Sense {
    grid: Rc<Vec<u32>>,
    /// Each row's running sums (`gw + 1` a row, from 0), for `mass_near`.
    pre: Rc<Vec<u64>>,
    bin: usize,
    gw: usize,
    w: usize,
    set: Vec<u32>,
    /// The fewest walkers a square needs to count as slime to aim at or
    /// walk to: 8, or 1 when mopping up (`Plan::mop`).
    floor: u32,
}

/// `SENSE_GRID`'s entry: the grid's id, square and dish width, the grid
/// and its row sums.
type SenseGrid = (u64, usize, usize, Rc<Vec<u32>>, Rc<Vec<u64>>);

thread_local! {
    /// The last grid `Sense::of` built, with its row sums, by the GPU
    /// grid's id (`GpuWorld::held_grid_id`) and square (2026-11-30, the
    /// bot's speed): the turn and `between` built it 8-10 times a game
    /// second (each a coarsening of the whole dish grid, 0.2-0.9 ms) while
    /// the grid changes once a second. Only the raw grid is kept:
    /// `Sense::mop` changes a Sense's floor, and the set cells are asked
    /// for each time, as before (their first ask in a step takes the
    /// step's copy).
    static SENSE_GRID: RefCell<Option<SenseGrid>> = const { RefCell::new(None) };
}

impl Sense {
    pub(super) fn of(g: &Game<GpuWorld>) -> Sense {
        let sc = g.world.scale();
        let bin = (4.0 * sc).round().max(1.0) as usize;
        let (w, _) = g.world.size();
        let gw = w.div_ceil(bin);
        let id = g.world.held_grid_id(bin);
        let hit = id.and_then(|id| SENSE_GRID.with_borrow(|c| c.as_ref().filter(|c| (c.0, c.1, c.2) == (id, bin, w)).map(|c| (Rc::clone(&c.3), Rc::clone(&c.4)))));
        let (grid, pre) = hit.unwrap_or_else(|| {
            let grid = Rc::new(g.world.mould_grid(bin).unwrap_or_default());
            let pre = Rc::new(row_sums(&grid, gw));
            if let Some(id) = id {
                SENSE_GRID.with_borrow_mut(|c| *c = Some((id, bin, w, Rc::clone(&grid), Rc::clone(&pre))));
            }
            (grid, pre)
        });
        Sense { grid, pre, bin, gw, w, set: g.world.set_cells().unwrap_or_default(), floor: 8 }
    }

    /// Every walker the squares hold.
    pub(super) fn total(&self) -> u32 {
        self.grid.iter().sum()
    }

    /// Mopping up (`Plan::mop`): at most `mop` walkers left, every square
    /// with any counts. True if so.
    pub(super) fn mop(&mut self, mop: u32) -> bool {
        let on = mop > 0 && self.total() <= mop;
        if on {
            self.floor = 1;
        }
        on
    }

    pub(super) fn centre(&self, i: usize) -> (f32, f32) {
        (((i % self.gw) as f32 + 0.5) * self.bin as f32, ((i / self.gw) as f32 + 0.5) * self.bin as f32)
    }

    /// Walkers in the squares within `r` of `p`: the squares whose centre
    /// is within `r` (`dist`), exactly as a scan of every square
    /// (`mass_near_scan`, which a test holds it to) but by row spans
    /// (2026-11-30, the bot's speed: 55-133 us a call, 100+ calls a turn).
    /// In each row the squares well inside the circle are summed from the
    /// row's running sums, and the squares near its edge are tested one
    /// by one with the scan's own `dist(centre, p) <= r`. The band is a
    /// square wide or more, far beyond rounding.
    pub(super) fn mass_near(&self, p: (f32, f32), r: f32) -> u32 {
        let gw = self.gw;
        if gw == 0 || self.grid.is_empty() || !(p.0.is_finite() && p.1.is_finite() && r.is_finite()) || self.pre.len() != self.grid.len().div_ceil(gw) * (gw + 1) {
            return self.mass_near_scan(p, r);
        }
        if r < 0.0 {
            return 0;
        }
        let rows = self.grid.len().div_ceil(gw);
        let b = self.bin as f64;
        let (px, py, rr) = (f64::from(p.0), f64::from(p.1), f64::from(r));
        let band = b + 1e-2 * rr;
        // Square indices whose centre ((k + 0.5) b) lies in [lo, hi], clamped.
        let range = |lo: f64, hi: f64, n: usize| -> (usize, usize) {
            let a = (lo / b - 0.5).ceil().max(0.0);
            let z = (hi / b - 0.5).floor().min(n as f64 - 1.0);
            if a > z {
                (1, 0)
            } else {
                (a as usize, z as usize)
            }
        };
        let (y0, y1) = range(py - rr - band, py + rr + band, rows);
        let mut sum = 0u64;
        for y in y0..=y1 {
            let dy = (y as f64 + 0.5) * b - py;
            let hw = (rr * rr - dy * dy).max(0.0).sqrt();
            let (o0, o1) = range(px - hw - band, px + hw + band, gw);
            if o0 > o1 {
                continue;
            }
            let (i0, i1) = if hw > band { range(px - hw + band, px + hw - band, gw) } else { (1, 0) };
            let row = y * gw;
            let len = self.grid.len();
            let mut test = |a: usize, z: usize| {
                for x in a..=z {
                    let i = row + x;
                    if i < len && dist(self.centre(i), p) <= r {
                        sum += u64::from(self.grid[i]);
                    }
                }
            };
            if i0 > i1 {
                test(o0, o1);
            } else {
                // The middle from the running sums (a short last row's
                // missing squares hold 0 there).
                let pr = &self.pre[y * (gw + 1)..(y + 1) * (gw + 1)];
                if o0 < i0 {
                    test(o0, i0 - 1);
                }
                if i1 < o1 {
                    test(i1 + 1, o1);
                }
                sum += pr[i1 + 1] - pr[i0];
            }
        }
        sum as u32
    }

    /// `mass_near` by testing every square: what it must equal.
    fn mass_near_scan(&self, p: (f32, f32), r: f32) -> u32 {
        self.grid.iter().enumerate().filter(|&(i, _)| dist(self.centre(i), p) <= r).map(|(_, &c)| c).sum()
    }

    /// Where the walkers within `r` of `p` are, from `p`: the unit way to
    /// their weighted middle and how many there are (`Plan::arc`); None
    /// with none, or with their middle on `p`.
    pub(super) fn mass_way(&self, p: (f32, f32), r: f32) -> Option<((f32, f32), u64)> {
        let (gw, b) = (self.gw, self.bin as f32);
        if gw == 0 || b <= 0.0 || !(p.0.is_finite() && p.1.is_finite() && r.is_finite()) {
            return None;
        }
        let rows = self.grid.len().div_ceil(gw);
        let span = |c: f32, n: usize| (((c - r) / b).floor().max(0.0) as usize, (((c + r) / b).ceil().max(0.0) as usize).min(n));
        let ((x0, x1), (y0, y1)) = (span(p.0, gw), span(p.1, rows));
        let (mut sx, mut sy, mut all) = (0.0f64, 0.0f64, 0u64);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * gw + x;
                let Some(&c) = self.grid.get(i) else { continue };
                let o = self.centre(i);
                let (dx, dy) = (o.0 - p.0, o.1 - p.1);
                if c == 0 || dx.hypot(dy) > r {
                    continue;
                }
                sx += f64::from(dx) * f64::from(c);
                sy += f64::from(dy) * f64::from(c);
                all += u64::from(c);
            }
        }
        let d = sx.hypot(sy);
        (all > 0 && d > 1e-6).then(|| (((sx / d) as f32, (sy / d) as f32), all))
    }

    /// The share of the walkers within `r` of `p` whose squares lie within
    /// the cone round `dir` (a unit vector) whose half-angle's cosine is
    /// `cos` (`Plan::arc`); 0 with none in reach. Only the squares in
    /// `r`'s box are read.
    pub(super) fn ahead_share(&self, p: (f32, f32), dir: (f32, f32), r: f32, cos: f32) -> f32 {
        let (gw, b) = (self.gw, self.bin as f32);
        if gw == 0 || b <= 0.0 || !(p.0.is_finite() && p.1.is_finite() && r.is_finite()) {
            return 0.0;
        }
        let rows = self.grid.len().div_ceil(gw);
        let span = |c: f32, n: usize| (((c - r) / b).floor().max(0.0) as usize, (((c + r) / b).ceil().max(0.0) as usize).min(n));
        let ((x0, x1), (y0, y1)) = (span(p.0, gw), span(p.1, rows));
        let (mut all, mut front) = (0u64, 0u64);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * gw + x;
                let Some(&c) = self.grid.get(i) else { continue };
                let o = self.centre(i);
                let (dx, dy) = (o.0 - p.0, o.1 - p.1);
                let d = dx.hypot(dy);
                if c == 0 || d > r {
                    continue;
                }
                all += u64::from(c);
                if d < 1e-3 || (dx * dir.0 + dy * dir.1) >= cos * d {
                    front += u64::from(c);
                }
            }
        }
        if all == 0 { 0.0 } else { front as f32 / all as f32 }
    }

    /// The slime's middle, by weight.
    pub(super) fn middle(&self) -> Option<(f32, f32)> {
        let (mut sx, mut sy, mut n) = (0.0f64, 0.0f64, 0.0f64);
        for (i, &c) in self.grid.iter().enumerate().filter(|&(_, &c)| c >= self.floor) {
            let p = self.centre(i);
            sx += f64::from(p.0) * f64::from(c);
            sy += f64::from(p.1) * f64::from(c);
            n += f64::from(c);
        }
        (n > 0.0).then(|| ((sx / n) as f32, (sy / n) as f32))
    }

    /// A line of fire over open ground with no set walker on it (the run
    /// bot's `clear`).
    pub(super) fn clear(&self, g: &Game<GpuWorld>, a: (f32, f32), b: (f32, f32)) -> bool {
        let n = dist(a, b).ceil().max(1.0) as usize;
        (0..=n).all(|i| {
            let f = i as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            g.ground(x, y) && (x < 0.0 || y < 0.0 || x as usize >= self.w || self.set.get(y as usize * self.w + x as usize).is_none_or(|&c| c == 0))
        })
    }

    /// The heaviest slime squares weighed by the walk from `from`, at most 40.
    pub(super) fn ranked(&self, from: (f32, f32), range: f32) -> Vec<((f32, f32), f32)> {
        let mut v: Vec<((f32, f32), f32, f32)> = self
            .grid
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c >= self.floor)
            .map(|(i, &c)| {
                let p = self.centre(i);
                let d = dist(p, from);
                (p, d, c as f32 / (1.0 + d / (2.0 * range.max(1.0))))
            })
            .collect();
        v.sort_by(|a, b| b.2.total_cmp(&a.2));
        v.truncate(40);
        v.into_iter().map(|(p, d, _)| (p, d)).collect()
    }
}

thread_local! {
    /// Whether `between` has the squad steering away (kiting).
    static KITING: RefCell<bool> = const { RefCell::new(false) };
}

/// Between the plan's once-a-second turns (the league calls it at the
/// plan's aim rate): with `refire`, re-aims the controlled squad's volley
/// at the heaviest slime in range with a clear line, as the turn does
/// (both bots' targeting); with `kite` above 0, steers the squad away from
/// slime closer than that share of its range and lets go once clear;
/// with `mop`, aims at the last scraps too (`Plan::mop`).
pub(super) fn between(g: &mut Game<GpuWorld>, refire: bool, kite: f32, mop: u32, standoff: f32) {
    let Some(q) = g.active else { return };
    let Some(m) = g.middle(q) else { return };
    let range = g.gun_range(q) * g.world.scale();
    let mut sense = Sense::of(g);
    sense.mop(mop);
    if refire {
        let near = aim_at(g, &sense, m, range, standoff);
        // The plan's fire discipline (`Plan::stance`) between turns too:
        // at `aim=6` this re-aimed the volley six times a second and would
        // undo a turn's let-go.
        let p = MEM.with_borrow(|mm| (mm.plan.stance > 0).then(|| mm.plan.clone()));
        match p {
            Some(p) => fire_turn(g, &p, q, m, range, &sense, false, near),
            None => {
                g.apply(Cmd::Fire(q as u8, g.cool(q, near)));
            }
        }
    }
    // Falling back (`Plan::fallkite`): kite at the larger share.
    let kite = MEM.with_borrow(|mm| if mm.plan.think > 0 && mm.mind.posture == think::Posture::FallBack { kite.max(mm.plan.fallkite) } else { kite });
    if kite <= 0.0 {
        // Kiting ended (the fall back over): let go of the steer.
        if KITING.with_borrow(|k| *k) {
            g.apply(Cmd::Steer(q as u8, (0.0, 0.0)));
            KITING.with_borrow_mut(|k| *k = false);
        }
    } else {
        let r = kite * range;
        let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0u32);
        for (i, &c) in sense.grid.iter().enumerate().filter(|&(_, &c)| c > 0) {
            let p = sense.centre(i);
            if dist(p, m) <= r {
                sx += p.0 * c as f32;
                sy += p.1 * c as f32;
                n += c;
            }
        }
        let was = KITING.with_borrow(|k| *k);
        if n > 30 {
            let (cx, cy) = (sx / n as f32, sy / n as f32);
            let d = dist((cx, cy), m).max(0.01);
            let away = ((m.0 - cx) / d, (m.1 - cy) / d);
            // Down the flee map (`Plan::flee`), else straight away.
            let k = MEM.with_borrow(|mm| mm.plan.flee);
            let t0 = std::time::Instant::now();
            let down = (k > 0.0).then(|| edge::flee(g, &sense, m, range, k)).flatten();
            let us = t0.elapsed().as_micros();
            g.apply(Cmd::Steer(q as u8, down.unwrap_or(away)));
            if std::env::var_os("STRAT_DBG").is_some() && (!was || k > 0.0) {
                let how = down.map_or(String::new(), |v| format!(", down the flee map {:.0} deg off straight away ({us} us)", (v.0 * away.0 + v.1 * away.1).clamp(-1.0, 1.0).acos().to_degrees()));
                eprintln!("KITE t {:.1} away from {n} walkers within {kite:.2} of range{how}", g.time());
            }
            KITING.with_borrow_mut(|k| *k = true);
        } else if was {
            g.apply(Cmd::Steer(q as u8, (0.0, 0.0)));
            KITING.with_borrow_mut(|k| *k = false);
        }
    }
}

/// The volley's mark: the heaviest slime in range with a clear line, at
/// least `standoff` of the range away when there is any (`Plan::standoff`).
/// The squad's tools (`Plan::mines`, `Plan::blast`), once a second from
/// the league before the hand's turn (so a tool comes before the next
/// soldier: at 400 a soldier, a rush never kept a soldier's price and a
/// mine's 80 spare): the kit is the app's, not the game's, so the hand
/// cannot reach it. In the squad mode the squad sets each off from its
/// device slot (`Cmd::Device`, free, one at a time on the slot's
/// cooldown; owner 2026-11-21 06:55Z); elsewhere soldiers take one tool
/// each at the larder (`kit_between`) and a tool is paid from the bank
/// when used. Only a tool the run owns is used.
pub(super) fn tools(g: &mut Game<GpuWorld>, p: &Plan) {
    if p.blast == 0 && p.mines == 0 && !p.owns("blast") {
        return;
    }
    let Some(q) = g.active.or_else(|| g.live_squads().first().copied()) else { return };
    let Some(m) = g.middle(q) else { return };
    let slot = g.rules.squads;
    if slot && g.device_ready_in(q).0 > 0.0 {
        if std::env::var_os("STRAT_DBG").is_some() && p.owns("blast") {
            let reach = g.kit.rules.reach * g.world.scale();
            if let Some(d) = g.bosses.live.iter().filter(|b| b.seed > 0).map(|b| dist(b.centre, m)).filter(|&d| d < 2.0 * reach).min_by(f32::total_cmp) {
                eprintln!("STRAT sapwait t {:.0} dome {d:.0} from squad, device in {:.1} s", g.time(), g.device_ready_in(q).0);
            }
        }
        return;
    }
    let kr = g.kit.rules;
    let sc = g.world.scale();
    let reach = kr.reach * sc;
    let near = |g: &Game<GpuWorld>, a: (f32, f32)| if slot { g.kit.squad_thrower(g, q, a).is_some_and(|(_, n)| n) } else { g.kit.in_reach(g, a) };
    let paid = |g: &Game<GpuWorld>, price: f32| slot || g.bank >= price;
    let throw = |g: &mut Game<GpuWorld>, t: Tool| if slot { g.apply(Cmd::Device(q as u8, t)) } else { g.use_tool(t) };
    // **Shake a buried Sapper up** (12-26, on Slime fights' #1454): a
    // crater on a buried burrower's path (`Boss::seed`) brings it up where
    // it is with half its members and no eruption. Thrown at the nearest
    // one in reach, a little ahead of it on its way to the squad (it hunts
    // the squad at about 6 units a second), whatever `Plan::blast` says.
    if p.owns("blast") && paid(g, kr.blast_price) {
        let dome = g.bosses.live.iter().filter(|b| b.seed > 0).map(|b| b.centre).min_by(|a, b| dist(*a, m).total_cmp(&dist(*b, m)));
        if let Some(c) = dome {
            let d = dist(c, m);
            let lead = BLAST_LEAD.min(0.5 * d);
            let at = if d > 1.0 { (c.0 + (m.0 - c.0) / d * lead, c.1 + (m.1 - c.1) / d * lead) } else { c };
            if d <= reach + lead && near(g, at) && throw(g, Tool::Blast(at)) {
                MEM.with_borrow_mut(|mm| mm.tools[0] += 1);
                if std::env::var_os("STRAT_DBG").is_some() || std::env::var_os("SAP_DBG").is_some() {
                    eprintln!("STRAT sapblast t {:.0} dome {:.0} from squad, lead {lead:.0}, reach {reach:.0}", g.time(), d);
                }
                return;
            }
        }
    }
    // **Thin a gathering front** (12-26, on Slime fights' #1457/#1458):
    // while a front gathers on its ring (`FrontNow::holding`, nothing yet
    // lunging), a blast on the holders' middle in reach lowers the mass
    // its charge waits for, so the charge comes later and smaller.
    if p.owns("blast") && paid(g, kr.blast_price) {
        if let Some(f) = g.world.front_now().filter(|f| f.lunging == 0 && f.holding >= HOLD_BLAST) {
            let at = f.hold_at;
            if near(g, at) && throw(g, Tool::Blast(at)) {
                MEM.with_borrow_mut(|mm| mm.tools[0] += 1);
                return;
            }
        }
    }
    if p.blast == 0 && p.mines == 0 {
        return;
    }
    let sense = Sense::of(g);
    if p.blast > 0 && p.owns("blast") && paid(g, kr.blast_price) {
        let r = kr.blast_r * sc;
        let best = sense.ranked(m, reach).into_iter().filter(|&(_, d)| d <= reach).map(|(a, _)| (a, sense.mass_near(a, r))).filter(|&(a, n)| n >= p.blast && near(g, a)).max_by_key(|&(_, n)| n);
        if let Some((a, _)) = best {
            if throw(g, Tool::Blast(a)) {
                MEM.with_borrow_mut(|mm| mm.tools[0] += 1);
                // One slot: the mine waits for the next second.
                if slot {
                    return;
                }
            }
        }
    }
    // A mine waits for `mine_trigger` walkers, so it goes where slime will
    // come: round home (the first pump, else the landing) on the slime's
    // side while the squad is there, for the raids; out, under the squad
    // while slime bites it, since the slime follows where soldiers stood.
    // Two tries in the 11-20 cloud games laid 3 that nothing set off in
    // 2:30: half way to the heaviest slime, and under the squad whenever
    // thick slime was in reach (the rush walked on and the slime never
    // came back there).
    if p.mines > 0 && p.owns("mine") && (g.kit.mines.len() as u32) < p.mines && paid(g, kr.mine_price) {
        let home = MEM.with_borrow(|mm| mm.home).unwrap_or(g.larder);
        let apart = 2.0 * kr.mine_r * sc;
        let mines = g.kit.mines.clone();
        let free = |at: (f32, f32)| mines.iter().all(|&x| dist(x, at) > apart);
        let at = if dist(m, home) < reach {
            let to = sense.middle().unwrap_or(m);
            let face = (to.1 - home.1).atan2(to.0 - home.0);
            let r = 0.6 * reach;
            [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5].into_iter().map(|k| (home.0 + r * (face + k * 0.5).cos(), home.1 + r * (face + k * 0.5).sin())).find(|&a| free(a) && g.world.open(a.0, a.1) && near(g, a))
        } else {
            let bitten = g.members(q).iter().any(|&k| g.soldiers[k].touching > 0);
            (bitten && free(m)).then_some(m)
        };
        if let Some(at) = at {
            if throw(g, Tool::Mine(at)) {
                MEM.with_borrow_mut(|mm| mm.tools[1] += 1);
            }
        }
    }
}

/// Blasts thrown and mines laid this game (`tools`).
/// Drops the squad set out for this planet (`Plan::drops`).
pub(super) fn drops_chased() -> u32 {
    MEM.with_borrow(|mm| mm.chased.len() as u32)
}

/// The drop to walk to (`Plan::drops`): the most points left, less for a
/// longer walk, of the ore and cores down that the squad reaches with a
/// second to spare and whose ground holds at most `drops` walkers a
/// soldier within `range`. A core is judged where it slides to (the
/// thickest slime near it, `cores.rs`), since that is where the squad
/// will stand by the time it is drained.
fn drop_to_take(g: &Game<GpuWorld>, p: &Plan, m: (f32, f32), range: f32, sense: &Sense, n: usize) -> Option<(f32, f32)> {
    let sc = g.world.scale();
    let now = g.world.ticks();
    let tps = g.rules.tps.max(1) as f32;
    let speed = (g.rules.speed * sc).max(1e-3);
    let (at, lands, _) = g
        .starfall
        .live
        .iter()
        .filter(|d| d.down && d.left >= 5.0)
        .filter_map(|d| {
            let walk = dist(d.at, m) / speed;
            let life = d.ends.saturating_sub(now) as f32 / tps;
            let lies = if d.kind == slime_mould::mould::larder_world::DropKind::Core { d.home.unwrap_or(d.at) } else { d.at };
            (walk + 1.0 < life && sense.mass_near(lies, range) <= p.drops * n as u32).then_some((d.at, d.lands, d.left / (1.0 + walk / 20.0)))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))?;
    MEM.with_borrow_mut(|mm| {
        if !mm.chased.contains(&lands) {
            mm.chased.push(lands);
        }
    });
    Some(at)
}

/// Seconds the squad stepped out of its own fire this planet (`Plan::cool`).
pub(super) fn cooled() -> u32 {
    MEM.with_borrow(|mm| mm.cooled)
}

/// Heat over which a member counts as in fire (`Plan::cool`): 2 health a
/// second at `fire_hurt` 10. On planet 2 with the Torch and Tinder, a
/// burning member's heat ran 0.2 to 0.8 (cloud, 11-21).
const HOT: f32 = 0.2;

/// A crystal holding less than this is dry to the hunt: ten points at
/// `charge` 64. A drained crystal never reaches 0 exactly (charge stays on
/// its cells), and on planet 1 run seed 2 the bot spent 30 s at a time on
/// one holding under a point, its soldiers sent home dry each time
/// (11-21).
const DRY: f32 = 640.0;

/// Whether `at` lies within `r` of where a member burned lately (`Plan::cool`).
fn hot_near(at: (f32, f32), r: f32, t: f32) -> bool {
    MEM.with_borrow(|mm| mm.hot.iter().any(|&(h, until)| until > t && dist(h, at) < r))
}

fn centroid(ps: &[(f32, f32)]) -> (f32, f32) {
    let n = ps.len().max(1) as f32;
    (ps.iter().map(|p| p.0).sum::<f32>() / n, ps.iter().map(|p| p.1).sum::<f32>() / n)
}

pub(super) fn tools_used() -> [u32; 2] {
    MEM.with_borrow(|mm| mm.tools)
}

/// Turns in each fire mode (volley, free, defend, hold), spread
/// changes and turns in a cup (`fire_turn`), for the league's row.
pub(super) fn fire_modes() -> String {
    MEM.with_borrow(|m| {
        let f = m.fight;
        format!("{}/{}/{}/{}/{}/{}", f.secs[0], f.secs[1], f.secs[2], f.secs[3], f.spreads, f.cups)
    })
}

/// The fewest soldiers `Plan::arc` cups: below it a line or a blob has
/// every gun in reach of a point 19 cells out (the arc's design doc,
/// 2026-12-12: 12 soldiers, line 100%, blob 83%).
const ARC_LEAST: usize = 12;
/// The share of the slime in reach within 60 degrees of the mark that
/// stands a squad in a cup (`Plan::arc`).
const ARC_AHEAD: f32 = 0.75;
/// The cosine of the cone `ARC_AHEAD` counts in (60 degrees).
const ARC_CONE: f32 = 0.5;
/// The fewest walkers in reach a squad cups against (`Plan::arc`): a few
/// stragglers are no clump.
const ARC_MASS: u64 = 40;
/// A cup whose facing is this far off the mark (the cosine: about 30
/// degrees) is turned to it (`Plan::arc`); nearer, it keeps its places.
const ARC_TURN: f32 = 0.87;

/// The tightest spread and the two the rules stand at (`SPREADS`: 1.0,
/// then "loose" and "wide").
/// Ranges from the squad's middle within which a buried burrower keeps
/// the shield's charge from ordinary touches, and within which the shield
/// goes up for it (the shield in `fight`).
/// 1.0 first: the bubble held a Sapper off at 0.4 ranges for 4 s
/// (step 12 Fair seed 2, sweep 51780457011), but its 8 s ran dry before
/// the Sapper's 15 s down were up, and it rose among the squad anyway.
const BURROW_SAVE: f32 = 3.0;
/// World units ahead of a buried burrower, toward the squad, that a blast
/// thrown to shake it up lands (`tools`): about its pace for the second a
/// boss's path is judged over.
const BLAST_LEAD: f32 = 6.0;
/// Walkers gathering on a front's ring before the bot blasts them
/// (`tools`): a blast's 6-cell crater is worth its cooldown on a crowd.
const HOLD_BLAST: u32 = 150;
const BURROW_RAISE: f32 = 0.5;
/// Ranges from a risen burrower within which the squad walks off it, and
/// how far from it it walks to (`off_burrower`).
const BURROW_OFF: f32 = 0.6;
const BURROW_BACK: f32 = 1.5;
const SPREAD_TIGHT: f32 = 1.0;
const SPREAD_LOOSE: f32 = 1.9;
const SPREAD_WIDE: f32 = 2.4;
/// Walkers within half a reach of the squad, with no square thick enough
/// to aim at, that make the slime round it loose (`fire_turn`).
const LOOSE_NEAR: u32 = 20;

/// **The squad's fire and spread** (`Plan::stance`, `Plan::spread`),
/// each turn (`turn`) and between turns at the aim rate (`between`, fire
/// only). With `stance` 0 it is the volley at `aim_at`'s mark, as
/// always.
///
/// What each stance does (`Game::stance_of`, `Game::target`): a squad
/// volleying (`Cmd::Fire` with a point) fires every member at the point
/// whatever its stance; let go (`Cmd::Fire(None)`), each member fires at
/// the thickest slime it reads itself: Free near itself first (12 cells,
/// `Rules::near_first`), then its whole reach; Defend only at walkers
/// within 7.5 cells (`Rules::defend`), on it, or on what it guards or
/// clears; Hold fire at nothing, not even walkers on it, and only on the
/// controlled squad (the bot's main squad is). Attack-move and fight
/// orders fire free whatever the stance. A shot costs no food
/// (`Rules::price` 0), so holding fire saves nothing but the alarm every
/// hit lays.
///
/// The rules, in order:
/// - **Hold** while the last job was building (walking to a ghost or
///   raising it) with no square in reach thick enough to aim at, fewer
///   than 10 walkers within half a reach and none on a member.
/// - **Volley** on a clump: the 3x3 squares round the mark hold `clump`
///   walkers a soldier (once let go, 1.5 times that to take it again,
///   so it does not flicker), unless a quarter of the squad is bitten and
///   the mark is past twice the defend reach (then the volley shot over
///   the walkers eating them: the owner's 11-18 complaint).
/// - Otherwise let go: **Defend** at home (a post: the guard order and
///   its zone), **Free** anywhere else.
///
/// Spread (turns only, at most every 3 s): tight at home, wide while a
/// quarter of the squad is hot (its own fire: fewer in one blaze), loose
/// against loose slime, tight otherwise (the default it had).
#[allow(clippy::too_many_arguments)]
fn fire_turn(g: &mut Game<GpuWorld>, p: &Plan, q: usize, m: (f32, f32), range: f32, sense: &Sense, turn: bool, aim: Option<(f32, f32)>) {
    if p.stance == 0 && ((p.spread == 0 && p.arc == 0) || !turn) {
        g.apply(Cmd::Fire(q as u8, g.cool(q, aim)));
        return;
    }
    let members = g.members(q);
    let n = members.len().max(1);
    let bitten = members.iter().filter(|&&k| g.soldiers[k].touching > 0).count();
    let sq = sense.bin as f32;
    let clump = aim.map_or(0, |a| sense.mass_near(a, 1.5 * sq)) as f32 / n as f32;
    let near = sense.mass_near(m, 0.5 * range);
    let mut f = MEM.with_borrow(|mm| mm.fight);
    // Loose: a mark too thin for the volley, or slime round the squad with
    // no square thick enough to be a mark at all (on the Sporer's
    // seedlings, most of the fight: filmed 11-30, planet 7 seed 1).
    f.loose = match aim {
        Some(_) => clump < p.clump * if f.loose { 1.5 } else { 1.0 },
        None => near >= LOOSE_NEAR,
    };
    let defend = g.rules.defend * g.world.scale();
    let swamped = bitten >= (n / 4).max(2) && aim.is_some_and(|a| dist(a, m) > 2.0 * defend);
    let t = g.time();
    if p.stance > 0 {
        // Hold only with nothing to aim at: holding while a clump closed
        // in from the edge of reach (planet 11, the Grudge, run seed 2 at
        // 2:06, branched from a save) let 500 walkers reach a squad of 14
        // unshot, and the squad was wiped in 21 s (the planet lost); with
        // the volley 13 died over 120 s and the planet played on.
        let (mode, fire, stance) = if f.job == 2 && aim.is_none() && near < 10 && bitten == 0 {
            (3, None, Stance::HoldFire)
        } else if aim.is_some() && !f.loose && !swamped {
            (0, aim, if f.job == 0 { Stance::Defend } else { Stance::Free })
        } else if f.job == 0 {
            (2, None, Stance::Defend)
        } else {
            (1, None, Stance::Free)
        };
        g.apply(Cmd::Fire(q as u8, g.cool(q, fire)));
        for &k in &members {
            if g.soldiers[k].stance != stance {
                g.apply(Cmd::Stance(k, stance));
            }
        }
        if turn {
            f.secs[mode] += 1;
        }
        if turn && std::env::var_os("STANCE_DBG").is_some() {
            eprintln!("STANCE t {t:.0} job {} mode {mode} n {n} bitten {bitten} clump {clump:.1} near {near} aim {:.0}", f.job, aim.map_or(-1.0, |a| dist(a, m)));
        }
    } else {
        g.apply(Cmd::Fire(q as u8, g.cool(q, aim)));
    }
    if turn && p.spread > 0 && t - f.spread_at >= 3.0 {
        let hot = members.iter().filter(|&&k| g.soldiers[k].heat > HOT).count();
        let x = if f.job == 0 {
            SPREAD_TIGHT
        } else if hot >= (n / 4).max(1) {
            SPREAD_WIDE
        } else if f.loose {
            SPREAD_LOOSE
        } else {
            SPREAD_TIGHT
        };
        // `spread_x` 0: never set, the step's spread (the tightest).
        let now = if g.squads[q].spread_x > 0.0 { g.squads[q].spread_x } else { SPREAD_TIGHT };
        if (now - x).abs() > 0.05 {
            g.apply(Cmd::Spread(q as u8, x));
            f.spread_at = t;
            f.spreads += 1;
        }
    }
    if turn && p.arc > 0 {
        arc_turn(g, q, m, range, sense, n, bitten, t, &mut f);
    }
    MEM.with_borrow_mut(|mm| mm.fight = f);
}

/// **The cup** (`Plan::arc`), a turn: squad `q` (`n` members, `bitten` of
/// them bitten, its middle `m`) stands in a cup facing the walkers within
/// its `range` while most of them are within 60 degrees of their middle's
/// way (a clump or a front ahead, not slime all round), in a blob
/// otherwise, changing shape at most every 3 s; a cup more than 30
/// degrees off them is turned (on its way, it turns on arriving). The
/// volley's mark, tried first, was missing most turns (the squad let the
/// volley go and fired free: step 3 seed 1, 132 of 151 turns), so it cupped
/// 6 turns a game.
#[allow(clippy::too_many_arguments)]
fn arc_turn(g: &mut Game<GpuWorld>, q: usize, m: (f32, f32), range: f32, sense: &Sense, n: usize, bitten: usize, t: f32, f: &mut Fight) {
    use slime_mould::mould::larder_world::Formation;
    let sq = g.squads[q];
    // A cup holds on a little less than it takes to stand in one, so it
    // doesn't flicker on a clump at the edge of `ARC_MASS` (step 3 seed 1:
    // 29-64 walkers in reach a turn).
    let held = sq.formation == Formation::Arc;
    let (least, most) = if held { (ARC_MASS / 2, ARC_AHEAD - 0.1) } else { (ARC_MASS, ARC_AHEAD) };
    let way = sense.mass_way(m, range).filter(|&(_, all)| n >= ARC_LEAST && bitten < (n / 4).max(2) && all >= least);
    let share = way.map_or(0.0, |(dir, _)| sense.ahead_share(m, dir, range, ARC_CONE));
    let cup = share >= most;
    let ahead = way.map(|(dir, _)| dir);
    if std::env::var_os("ARC_DBG").is_some() {
        eprintln!("ARC t {t:.0} n {n} bitten {bitten} mass {} share60 {share:.2} cup {cup}", way.map_or(0, |w| w.1));
    }
    if let (true, Some(dir)) = (cup, ahead) {
        let face = sq.shape_face();
        if sq.formation != Formation::Arc || face.0 * dir.0 + face.1 * dir.1 < ARC_TURN {
            g.apply(Cmd::FormFace(q as u8, dir.0, dir.1));
        }
    }
    let want = if cup { Formation::Arc } else { Formation::Blob };
    if sq.formation != want && (sq.formation == Formation::Arc || sq.formation == Formation::Blob) && t - f.arc_at >= 3.0 {
        g.apply(Cmd::Formation(q as u8, want, sq.spread));
        f.arc_at = t;
    }
    if g.squads[q].formation == Formation::Arc {
        f.cups += 1;
    }
}

fn aim_at(g: &Game<GpuWorld>, sense: &Sense, m: (f32, f32), range: f32, standoff: f32) -> Option<(f32, f32)> {
    let ranked = sense.ranked(m, range);
    let ok = |&(a, d): &((f32, f32), f32)| d <= range && sense.clear(g, m, a);
    ranked.iter().find(|x| x.1 >= standoff * range && ok(x)).or_else(|| ranked.iter().find(|x| ok(x))).map(|&(a, _)| a)
}

/// Where the last walkers are, for the league line once the slime is down
/// to a few (why `Plan::mop` misses them): a square each, `;` between, at
/// most 6, as `x:y:walkers:set:ground:dist:clear`. `set` counts set
/// (crust) cells in the square; `dist` and `clear` (a line of fire) are
/// from the controlled squad's middle, -1 and 0 with no squad.
pub(super) fn remnant(g: &Game<GpuWorld>) -> String {
    let sense = Sense::of(g);
    let m = g.active.and_then(|q| g.middle(q));
    let h = sense.set.len().checked_div(sense.w).unwrap_or(0);
    let v: Vec<String> = sense
        .grid
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .take(6)
        .map(|(i, &c)| {
            let a = sense.centre(i);
            let (x0, y0) = ((i % sense.gw) * sense.bin, (i / sense.gw) * sense.bin);
            let set = (y0..(y0 + sense.bin).min(h)).flat_map(|y| (x0..(x0 + sense.bin).min(sense.w)).map(move |x| (x, y))).filter(|&(x, y)| sense.set[y * sense.w + x] > 0).count();
            let (d, clear) = m.map_or((-1.0, false), |m| (dist(a, m), sense.clear(g, m, a)));
            format!("{:.0}:{:.0}:{c}:{set}:{}:{d:.0}:{}", a.0, a.1, u8::from(g.ground(a.0, a.1)), u8::from(clear))
        })
        .collect();
    if v.is_empty() {
        "none".into()
    } else {
        v.join(";")
    }
}

/// Each row of `grid` (`gw` squares a row, the last maybe short) as its
/// running sums from 0, `gw + 1` a row (`Sense::mass_near`).
fn row_sums(grid: &[u32], gw: usize) -> Vec<u64> {
    if gw == 0 {
        return Vec::new();
    }
    let rows = grid.len().div_ceil(gw);
    let mut pre = Vec::with_capacity(rows * (gw + 1));
    for y in 0..rows {
        let mut s = 0u64;
        pre.push(0);
        for x in 0..gw {
            s += u64::from(grid.get(y * gw + x).copied().unwrap_or(0));
            pre.push(s);
        }
    }
    pre
}

pub(super) fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The nearest point to `p` where a `kind` may go now (`build_blocked`),
/// searched outward in half-cell rings.
pub(super) fn spot(g: &Game<GpuWorld>, kind: Kind, p: (f32, f32)) -> Option<(f32, f32)> {
    let sc = g.world.scale();
    (0..=12).flat_map(|r| (0..12).map(move |k| (r, k))).map(|(r, k)| {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        (p.0 + 0.5 * r as f32 * sc * a.cos(), p.1 + 0.5 * r as f32 * sc * a.sin())
    }).find(|q| g.build_blocked(kind, *q).is_none())
}

/// The defences of a pump on crystal `c`, facing `to` (the slime's middle):
/// turrets in an arc just off the crystal, a wall arc past them, a lure
/// past the wall within the turrets' reach.
fn defences(g: &Game<GpuWorld>, p: &Plan, c: usize, to: (f32, f32)) -> Vec<Site> {
    let sc = g.world.scale();
    let at = g.world.crystals()[c].0;
    let r = g.world.crystal_r(c);
    let face = (to.1 - at.1).atan2(to.0 - at.0);
    let on = |rad: f32, a: f32| (at.0 + rad * a.cos(), at.1 + rad * a.sin());
    let mut out = Vec::new();
    if p.owns("turret") && p.turrets > 0 {
        let n = p.turrets as f32;
        // Spread over up to 160 degrees, 40 apart.
        let step = (160.0f32 / n.max(1.0)).min(40.0).to_radians();
        for i in 0..p.turrets {
            let a = face + (i as f32 - (n - 1.0) / 2.0) * step;
            out.push(Site { kind: Kind::Turret, at: on(r + 4.0 * sc, a), b: None, tries: 0 });
        }
    }
    // The turret bodies (11-24): mortars behind the crystal, where their
    // blind ring is past the turrets; sprayers in front of the turrets,
    // where their strip lies across the slime's way in; hunters at the
    // crystal's sides, in sight of it and of the crystals beyond.
    let mut ring = |kind: Kind, n: u32, rad: f32, a0: f32, step: f32| {
        for i in 0..n {
            let a = a0 + (i as f32 - (n as f32 - 1.0) / 2.0) * step;
            out.push(Site { kind, at: on(rad, a), b: None, tries: 0 });
        }
    };
    if p.owns("mortar") {
        ring(Kind::Mortar, p.mortars, r + 4.0 * sc, face + std::f32::consts::PI, 0.6);
    }
    if p.owns("sprayer") {
        ring(Kind::Sprayer, p.sprayers, r + 6.5 * sc, face, 0.5);
    }
    if p.owns("hunter") {
        for i in 0..p.hunters {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            ring(Kind::Hunter, 1, r + 4.0 * sc, face + side * std::f32::consts::FRAC_PI_2 * (1.0 + 0.3 * (i / 2) as f32), 0.0);
        }
    }
    if p.lure {
        out.push(Site { kind: Kind::Lure, at: on(r + 11.0 * sc, face), b: None, tries: 0 });
    }
    if p.owns("walls") && p.walls > 0 {
        let half = if p.walls == 1 { 60.0f32 } else { 120.0 }.to_radians();
        let segs = if p.walls == 1 { 2 } else { 4 };
        let rad = r + 8.0 * sc;
        for s in 0..segs {
            let a0 = face - half + 2.0 * half * s as f32 / segs as f32;
            let a1 = face - half + 2.0 * half * (s + 1) as f32 / segs as f32;
            out.push(Site { kind: Kind::Wall { to: on(rad, a1) }, at: on(rad, a0), b: None, tries: 0 });
        }
    }
    out
}

/// `Mem::raising`: (ghost, since, reached, (nearest, when)).
type Raising = (usize, f32, Option<f32>, (f32, f32));

/// What the bank goes to next.
#[derive(Clone, Copy, Debug)]
enum Want {
    /// A pump on crystal `c`.
    Pump(usize),
    /// Site `s` of pump slot `i`.
    Site(usize, usize),
    /// Upgrade building `b`.
    Upgrade(usize),
}

pub(super) fn strat_hand(g: &mut Game<GpuWorld>, spec: &str) {
    turn(g, spec);
    // Keep distance (`Plan::edge`): the walk the turn left, re-planned
    // round the slime.
    // Not while stepping aside (`Plan::sidestep`), nor while storming
    // with `Plan::stormwalk`.
    let edge = MEM.with_borrow(|m| if m.stepping || (m.plan.stormwalk > 0 && storm_first(g, &m.plan, m.start)) { 0.0 } else { m.plan.edge });
    if edge > 0.0 {
        let did = edge::turn(g, edge);
        if std::env::var_os("STRAT_DBG").is_some() {
            if let Some(d) = did {
                eprintln!("EDGE t {:.1} {d}", g.time());
            }
        }
    }
    // Level 3's view keeps the last seconds' slime round the squad.
    let sense = Sense::of(g);
    MEM.with_borrow_mut(|mm| view::remember(g, mm, &sense));
    if std::env::var_os("STRAT_DBG").is_some() {
        fight_line(g, &sense);
    }
    // The learned mover (`Plan::mover`): a cell to walk to, when it rates
    // one over the plan's own.
    let mover = MEM.with_borrow(|m| m.plan.mover);
    mover::turn(g, mover);
    // A drill's or the mover's forced move (`branch::move_turn`), over all
    // of the above.
    branch::move_turn(g);
}

thread_local! {
    /// The game second `fight_line` last printed.
    static FIGHT_SEC: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) };
}

/// With `STRAT_DBG`, once a game second while slime is within 1.5 ranges
/// of the main squad: what is round it, to tell why a squad dies
/// (12-05, the bot thread: step 6 Fair seed 2 lost 13 soldiers at hp 0.95
/// in 63-67 s, and the 10 s lines could not say whether a surge, a fall
/// of ore, a mini-boss or a raid did it). `FIGHT t alive hp | slime within
/// 0.5/1/1.5 ranges | surges (meter) | ore: distance in ranges, down, and
/// walkers on it | boss: kind, distance, members | march: distance,
/// members`.
fn fight_line(g: &Game<GpuWorld>, sense: &Sense) {
    let t = g.time();
    let sec = t.floor() as i64;
    if FIGHT_SEC.get() == sec {
        return;
    }
    let Some(q) = g.active.filter(|&q| g.squads.get(q).is_some()) else { return };
    let Some(m) = g.middle(q) else { return };
    let range = (g.gun_range(q) * g.world.scale()).max(1.0);
    let near = [0.5, 1.0, 1.5].map(|k| sense.mass_near(m, k * range));
    if near[2] == 0 {
        return;
    }
    FIGHT_SEC.set(sec);
    let members = g.members(q);
    let hp = members.iter().map(|&k| g.soldiers[k].hp.max(0.0)).sum::<f32>() / members.len().max(1) as f32 / g.rules.hp.max(1.0);
    let ore: Vec<String> = g.starfall.live.iter().filter(|d| dist(d.at, m) < 4.0 * range).map(|d| format!("{:.1}{}{}", dist(d.at, m) / range, if d.down { "d" } else { "f" }, sense.mass_near(d.at, 0.3 * range))).collect();
    let boss: Vec<String> = g.bosses.live.iter().filter(|b| dist(b.centre, m) < 4.0 * range).map(|b| format!("{:?}:{:.1}:{}", b.kind, dist(b.centre, m) / range, b.members)).collect();
    let march: Vec<String> = g.raids.marching.iter().filter(|r| dist(r.centre, m) < 6.0 * range).map(|r| format!("{:.1}:{}", dist(r.centre, m) / range, r.members)).collect();
    eprintln!(
        "FIGHT t {t:.1} alive {} hp {hp:.2} | slime {}/{}/{} | surges {} ({:.0}) | ore {} | boss {} | march {}",
        members.len(),
        near[0],
        near[1],
        near[2],
        g.surges,
        g.surge_meter,
        if ore.is_empty() { "-".to_string() } else { ore.join(",") },
        if boss.is_empty() { "-".to_string() } else { boss.join(",") },
        if march.is_empty() { "-".to_string() } else { march.join(",") }
    );
}

/// The plan's turn (`strat_hand`).
fn turn(g: &mut Game<GpuWorld>, spec: &str) {
    let t = g.time();
    let fresh = MEM.with_borrow(|m| m.spec != spec) || t < 1.0;
    if fresh {
        let plan = match Plan::parse(spec) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return;
            }
        };
        MEM.with_borrow_mut(|m| *m = Memory { spec: spec.to_string(), plan, start: g.mould as f32, ..Memory::default() });
    }
    let p = MEM.with_borrow(|m| m.plan.clone());
    let sc = g.world.scale();
    // One squad: every other squad joins the first (the controlled one
    // when crystals are held), bar the holding groups and the objectives'
    // guard (`Plan::jobs`), which is never the main squad while another
    // lives.
    let live = g.live_squads();
    let guard = MEM.with_borrow(|mm| mm.jobs.squad()).filter(|_| p.jobs > 0);
    let main = if p.split > 0 || guard.is_some() {
        g.active.filter(|a| live.contains(a) && Some(*a) != guard).or(live.iter().copied().find(|&s| Some(s) != guard)).or(live.first().copied())
    } else {
        live.first().copied()
    };
    let Some(q) = main else { return };
    let holders: Vec<usize> = MEM.with_borrow(|mm| mm.held.iter().map(|h| h.0).collect());
    for &o in live.iter().filter(|&&o| o != q && (p.split == 0 || !holders.contains(&o)) && Some(o) != guard) {
        g.apply(Cmd::Merge(q as u8, o as u8));
    }
    if g.active != Some(q) {
        g.apply(Cmd::Active(q as u8));
    }
    if p.split > 0 {
        hold(g, &p, q);
    }
    let Some(m) = g.middle(q) else { return };
    let range = g.gun_range(q) * sc;
    let mut sense = Sense::of(g);
    let mopping = sense.mop(p.mop);
    let cs = g.world.crystals();
    // The commander (`Plan::think`) rewrites the plan's dials, then the
    // turn plays them.
    let p = if p.think > 0 {
        MEM.with_borrow_mut(|mm| think::think(g, mm, &sense, range, m));
        MEM.with_borrow(|mm| mm.plan.clone())
    } else {
        p
    };
    // The objectives (`Plan::jobs`): a guard split off for the second job.
    if p.think > 0 && p.jobs > 0 {
        jobs::turn(g, q, &sense, range, m);
    }
    let home = MEM.with_borrow(|mm| mm.mind.post.or(mm.home)).unwrap_or(g.larder);
    let quiet = |g: &Game<GpuWorld>, c: usize| g.world.walkers_in(cs[c].0, g.world.crystal_r(c) + 0.7 * range) < 30;

    // ---- Wall the choke (`Plan::choke`): read the map, plan, lay the
    // pieces in reach, cut the door; where the squad must walk next.
    let (choking, choke_walk) = if p.choke > 0.0 && p.owns("walls") { choke_turn(g, &sense, &p, t) } else { (false, None) };
    let choke_none = MEM.with_borrow(|mm| matches!(mm.choke, ChokeJob::None));

    // ---- Wall in first (`Plan::wallin`): three pieces across 120 degrees
    // toward the heaviest slime, laid once in the first 15 s (with `choke`,
    // only when no choke was affordable).
    if p.wallin > 0.0 && p.owns("walls") && t < 15.0 && (p.choke <= 0.0 || choke_none) && !MEM.with_borrow(|mm| mm.walled_in) {
        if let Some(to) = sense.middle() {
            let face = (to.1 - m.1).atan2(to.0 - m.0);
            let rad = p.wallin * sc;
            let on = |a: f32| (m.0 + rad * a.cos(), m.1 + rad * a.sin());
            let half = 60.0f32.to_radians();
            let mut laid = 0;
            for s in 0..3 {
                let a0 = face - half + 2.0 * half * s as f32 / 3.0;
                let a1 = face - half + 2.0 * half * (s + 1) as f32 / 3.0;
                let kind = Kind::Wall { to: on(a1) };
                if g.build_blocked(kind, on(a0)).is_none() && g.apply(Cmd::Build(kind, on(a0))) {
                    laid += 1;
                }
            }
            if std::env::var_os("STRAT_DBG").is_some() {
                eprintln!("DBG t {t:.1} wallin laid {laid} of 3 at {rad:.1} toward {to:?}, bank {:.0}", g.bank);
            }
            MEM.with_borrow_mut(|mm| mm.walled_in = true);
        }
    }

    // ---- The bank: soldiers, pumps, defences, upgrades.
    // Forget buildings that fell, so their sites are wanted again.
    MEM.with_borrow_mut(|mm| {
        // A crystal whose pump the slime ate waits 90 s for another.
        for &(c, _) in mm.pumps.iter().filter(|(c, _)| g.pump_on(*c).is_none()) {
            mm.eaten.push((c, t + 90.0));
        }
        mm.eaten.retain(|&(_, until)| until > t);
        mm.pumps.retain(|(c, _)| g.pump_on(*c).is_some());
        for (_, sites) in &mut mm.pumps {
            for s in sites.iter_mut() {
                if s.b.is_some_and(|b| !g.buildings.get(b).is_some_and(|bd| bd.alive)) {
                    s.b = None;
                }
            }
        }
    });
    // Switching (`grow`, `regroup`): each with a way in and a way out, so
    // the plan does not flicker at the line.
    let alive = g.alive() as u32;
    let (rushing, regrouping) = MEM.with_borrow_mut(|mm| {
        let size = g.mould as f32;
        if p.grow > 0.0 && mm.start > 0.0 {
            if !mm.rushing && size > p.grow * mm.start {
                mm.rushing = true;
            } else if mm.rushing && size <= mm.start {
                mm.rushing = false;
            }
        }
        if p.regroup > 0 {
            if !mm.regrouping && mm.been_out && alive < p.regroup {
                mm.regrouping = true;
            } else if mm.regrouping && alive >= p.go.max(2 * p.regroup) {
                mm.regrouping = false;
                mm.been_out = false;
            }
        }
        if mm.rushing {
            mm.switched[0] += 1;
        }
        if mm.regrouping {
            mm.switched[1] += 1;
        }
        (mm.rushing, mm.regrouping)
    });
    let out = (alive >= p.go || mopping || rushing) && !regrouping;
    if out {
        MEM.with_borrow_mut(|mm| mm.been_out = true);
    }
    // What buildings and upgrades may spend: the bank less `spare`
    // soldiers' prices.
    let keep = p.spare as f32 * g.rules.soldier_cost;
    let want = |g: &Game<GpuWorld>| -> Option<Want> {
        if rushing {
            return None;
        }
        let (pumps, home, mut refused) = MEM.with_borrow(|mm| (mm.pumps.clone(), mm.home, mm.refused.clone()));
        refused.extend(MEM.with_borrow(|mm| mm.eaten.iter().map(|e| e.0).collect::<Vec<_>>()));
        let base = home.unwrap_or(g.larder);
        // Behind the choke's wall first (`Plan::choke`), while any is free.
        let behind: Vec<usize> = MEM.with_borrow(|mm| mm.choke.plan().map(|c| c.behind.clone()).unwrap_or_default());
        let free = |c: usize| cs[c].1 > 0.0 && g.pump_on(c).is_none() && g.pump_flows(c) && quiet(g, c) && !refused.contains(&c);
        let walled = behind.iter().any(|&c| free(c));
        let next_pump = || {
            (1..cs.len())
                .filter(|&c| free(c) && (!walled || behind.contains(&c)))
                .max_by(|&a, &b| {
                    let v = |c: usize| cs[c].1.min(400_000.0) / (1.0 + dist(cs[c].0, base) / (p.walk * range).max(1.0));
                    v(a).total_cmp(&v(b))
                })
        };
        let site_want = |i: usize, sites: &[Site]| sites.iter().position(|s| s.b.is_none() && s.tries < 3).map(|s| Want::Site(i, s));
        // Pumps (and each one's defences first when `guard_first`).
        for i in 0..p.pumps as usize {
            match pumps.get(i) {
                Some((_, sites)) => {
                    if p.guard_first {
                        if let Some(w) = site_want(i, sites) {
                            return Some(w);
                        }
                    }
                }
                None => match next_pump() {
                    Some(c) => return Some(Want::Pump(c)),
                    None => break,
                },
            }
        }
        for (i, (_, sites)) in pumps.iter().enumerate() {
            if let Some(w) = site_want(i, sites) {
                return Some(w);
            }
        }
        // Upgrades.
        for (c, _) in &pumps {
            if let Some(b) = g.pump_on(*c).filter(|&b| g.buildings[b].up() && u32::from(g.buildings[b].level) <= p.up) {
                if g.upgrade_price(b).is_some() {
                    return Some(Want::Upgrade(b));
                }
            }
        }
        None
    };
    let price = |g: &Game<GpuWorld>, w: Want| match w {
        Want::Pump(c) => g.build_price(Kind::Pump, cs[c].0),
        Want::Site(i, s) => MEM.with_borrow(|mm| {
            let site = mm.pumps[i].1[s];
            g.build_price(site.kind, site.at)
        }),
        Want::Upgrade(b) => g.upgrade_price(b).unwrap_or(f32::INFINITY),
    };
    let mut bought = 0;
    for _ in 0..8 {
        // Those in training count (`Game::army`): with the 6 s training
        // (`Rules::recruit_time`) the alive count alone bought past `hold`.
        let alive = g.army() as u32;
        if alive < p.hold.min(p.cap) {
            if g.bank >= g.rules.soldier_cost && g.apply(Cmd::Buy) {
                bought += 1;
                continue;
            }
            break;
        }
        // Saving for the choke's pieces and door: nothing else is bought.
        if choking {
            break;
        }
        match want(g) {
            Some(w) => {
                let cost = price(g, w) + keep;
                if g.bank >= cost {
                    MEM.with_borrow_mut(|mm| mm.saving = None);
                    if std::env::var_os("STRAT_DBG").is_some() {
                        eprintln!("DBG t {t:.0} place {w:?} cost {cost:.0} bank {:.0} alive {}", g.bank, g.alive());
                    }
                    if !place(g, &p, w, &sense) {
                        // Refused: count it as tried so another is wanted.
                        MEM.with_borrow_mut(|mm| match w {
                            Want::Site(i, s) => mm.pumps[i].1[s].tries += 1,
                            Want::Pump(c) => mm.refused.push(c),
                            Want::Upgrade(_) => {}
                        });
                        break;
                    }
                    continue;
                }
                // Saving: no soldiers for a minute, then soldiers again.
                let since = MEM.with_borrow_mut(|mm| *mm.saving.get_or_insert(t));
                if t - since < 60.0 || alive >= p.cap {
                    break;
                }
                if g.bank >= g.rules.soldier_cost + cost.min(g.rules.soldier_cost) && g.apply(Cmd::Buy) {
                    bought += 1;
                    continue;
                }
                break;
            }
            None => {
                if alive < p.cap && g.bank >= g.rules.soldier_cost && g.apply(Cmd::Buy) {
                    bought += 1;
                    continue;
                }
                break;
            }
        }
    }
    MEM.with_borrow_mut(|mm| {
        mm.bought += bought;
        mm.peak = mm.peak.max(g.alive());
    });

    MEM.with_borrow_mut(|mm| {
        if g.harvested > mm.harvest_at.0 + 1.0 {
            mm.harvest_at = (g.harvested, t);
        }
        if mm.mould_low.1 == 0.0 || (g.mould as f32) < 0.99 * mm.mould_low.0 as f32 {
            mm.mould_low = (g.mould as u32, t.max(0.001));
        }
    });

    // ---- The squad.
    let members = g.members(q);
    let n = members.len().max(1);
    let hp = members.iter().map(|&k| g.soldiers[k].hp).sum::<f32>() / n as f32 / g.rules.hp.max(1.0);
    let bitten = members.iter().filter(|&&k| g.soldiers[k].touching > 0).count();
    // In fire (`fire`): a member hurt since the last turn with no slime on
    // it or near it (the soldiers' own heat is not read back to the hand).
    let burning = MEM.with_borrow_mut(|mm| {
        let hurt = p.fire > 0.0
            && members.iter().any(|&k| {
                let s = &g.soldiers[k];
                s.touching == 0
                    && s.hp < p.fire * g.rules.hp.max(1.0) + 0.5
                    && sense.mass_near((s.x, s.y), 0.2 * range) < 5
                    && mm.hp.iter().any(|&(j, h)| j == k && s.hp < h - 0.5)
            });
        mm.hp = members.iter().map(|&k| (k, g.soldiers[k].hp)).collect();
        if hurt {
            mm.burnt += 1;
        }
        hurt
    });
    let eaten = (hp < p.back && bitten > 0) || burning;
    // The volley: the heaviest slime in range with a clear line.
    let near = aim_at(g, &sense, m, range, p.standoff);
    fire_turn(g, &p, q, m, range, &sense, true, near);
    // The shield (`Plan::shield`): up when the slime closes in, owned and
    // cool (`Cmd::Shield` does nothing else). The old shield is never
    // broken by hand; the battery (12-11) is turned off again after
    // `ShieldRules::calm` seconds with no walker touching, to save charge.
    //
    // **Saved for the Burrower** (12-25, Direction's step 12 ask): on step
    // 12 Fair seed 2 (sweep 51760456461) a Sapper came under the slime
    // from 1.1 ranges to 0.1 over 9 s, its 289 members untouched, and rose
    // among the squad: 24 soldiers to 11 in one second, 9 to 3 at its next
    // rise. The shield was bought but spent on ordinary touches. A bubble
    // shuts out what steps or is thrown in from outside (`shields`), so
    // while a buried burrower (`Boss::seed`, the view's "buried" move) is
    // within `BURROW_SAVE` ranges the touches no longer raise it, within
    // `BURROW_RAISE` it goes up, and it is not let down while one is that
    // near.
    let buried = |k: f32| g.bosses.live.iter().any(|b| b.seed > 0 && dist(b.centre, m) < k * range);
    let (save, rise) = (buried(BURROW_SAVE), buried(BURROW_RAISE));
    if p.shield > 0.0 && !g.squads[q].shield.is_up() {
        let touched: u32 = members.iter().map(|&k| g.soldiers[k].touching).sum();
        let r = g.rules.shield;
        if (rise || touched as f32 >= p.shield && !save) && g.squads[q].shield.charge >= r.auto_least {
            g.apply(Cmd::Shield(q as u8));
        }
    } else if p.shield > 0.0 && !rise && g.squads[q].shield.calm >= g.rules.shield.calm {
        g.apply(Cmd::Shield(q as u8));
    }
    let fresh_order = |g: &Game<GpuWorld>, o: Order| !members.iter().all(|&k| g.soldiers[k].order == o);
    let log = (t - t.round()).abs() < 0.02 && (t.round() as u64).is_multiple_of(10);
    let fin = |g: &Game<GpuWorld>, doing: usize| {
        MEM.with_borrow_mut(|mm| {
            mm.secs[doing] += 1;
            mm.fight.job = doing as u8;
        });
        if log {
            eprintln!(
                "STRAT t {t:.0} {} mould {} soldiers {} hp {hp:.2} bank {:.0} killed {} turret {} pumps {} buildings {}",
                ["home", "out", "build", "back"][doing],
                g.mould,
                g.alive(),
                g.bank,
                g.killed,
                g.turret_killed,
                g.buildings.iter().filter(|b| b.alive && b.kind == Kind::Pump).count(),
                g.buildings.iter().filter(|b| b.alive).count(),
            );
        }
    };
    // Step aside (`Plan::sidestep`): a mini-boss's pounce or roll tells
    // where it will go; off its line before it goes. And off a risen
    // burrower sitting on the squad (`off_burrower`).
    let step = if p.sidestep > 0.0 { sidestep_to(g, &sense, p.sidestep, m, range) } else { None };
    let step = step.or_else(|| off_burrower(g, m, range));
    let step = step.or_else(|| if p.shy > 0.0 { off_hunter(g, &sense, p.shy, m, range, members.len()) } else { None });
    MEM.with_borrow_mut(|mm| mm.stepping = step.is_some());
    if let Some(to) = step {
        let o = Order::Move(to.0, to.1);
        if fresh_order(g, o) {
            g.apply(Cmd::SquadOrder(q as u8, o));
        }
        MEM.with_borrow_mut(|mm| mm.sidestepped += 1);
        return fin(g, 3);
    }
    if eaten {
        let away = near.unwrap_or(home);
        let d = dist(away, m).max(1.0);
        let back = (m.0 - (away.0 - m.0) / d * range, m.1 - (away.1 - m.1) / d * range);
        if near.is_some() {
            g.apply(Cmd::SquadOrder(q as u8, Order::Move(back.0, back.1)));
        } else if !g.squads[q].heal && g.bank > 0.0 {
            g.apply(Cmd::Heal(q as u8));
        }
        return fin(g, 3);
    }
    // Braced for a raid (`brace`): kite the march coming for the squad.
    if log && std::env::var_os("STRAT_DBG").is_some() {
        for r in &g.raids.marching {
            eprintln!("RAID t {t:.0} march members {} first {} centre {:.0} to {:.0} (range {range:.0})", r.members, r.first, dist(r.centre, m), dist(r.to, m));
        }
        if let Some(r) = g.raids.sent.last() {
            eprintln!("RAID t {t:.0} last sent tick {} held {} share {:.2} to {:.0} aim {:?}", r.tick, r.held, r.share, dist(r.to, m), r.aim);
        }
    }
    if p.dodge > 0.0 {
        if let Some(to) = dodge_to(g, &sense, p.dodge, m, range) {
            let o = if dist(to, m) > 0.5 * range { Order::Move(to.0, to.1) } else { Order::Fight(m.0, m.1) };
            let same = members.iter().all(|&k| std::mem::discriminant(&g.soldiers[k].order) == std::mem::discriminant(&o));
            if !same || matches!(o, Order::Move(..)) && fresh_order(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            MEM.with_borrow_mut(|mm| mm.dodged += 1);
            return fin(g, 3);
        }
    }
    if p.brace > 0 {
        let threat = g
            .raids
            .marching
            .iter()
            .filter(|r| r.members >= p.brace && r.first > 0 && (dist(r.to, m) < 2.0 * range || dist(r.centre, m) < 1.5 * range) && dist(r.centre, m) < 4.0 * range)
            .min_by(|a, b| dist(a.centre, m).total_cmp(&dist(b.centre, m)));
        if let Some(r) = threat {
            let c = r.centre;
            let dc = dist(c, m).max(1.0);
            let o = if dc < 2.0 * range {
                let away = (m.0 + (m.0 - c.0) / dc * range, m.1 + (m.1 - c.1) / dc * range);
                let dh = dist(home, m).max(1.0);
                let homeward = (m.0 + (home.0 - m.0) / dh * range, m.1 + (home.1 - m.1) / dh * range);
                let to = if g.ground(away.0, away.1) { away } else { homeward };
                Order::Move(to.0, to.1)
            } else {
                Order::Fight(m.0, m.1)
            };
            let same = members.iter().all(|&k| std::mem::discriminant(&g.soldiers[k].order) == std::mem::discriminant(&o));
            // A walk away is renewed each turn; a stand only when new.
            if !same || matches!(o, Order::Move(..)) && fresh_order(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            MEM.with_borrow_mut(|mm| mm.braced += 1);
            return fin(g, 3);
        }
    }
    // Out of its own fire (`cool`): toward and past the cool members, or
    // back from the slime when every member is hot.
    if p.cool > 0.0 {
        let (hot, cold): (Vec<usize>, Vec<usize>) = members.iter().partition(|&&k| g.soldiers[k].heat > HOT);
        if hot.len() >= (members.len() / 4).max(2) {
            let at = |ks: &[usize]| centroid(&ks.iter().map(|&k| (g.soldiers[k].x, g.soldiers[k].y)).collect::<Vec<_>>());
            let h = at(&hot);
            MEM.with_borrow_mut(|mm| {
                mm.hot.retain(|x| x.1 > t);
                mm.hot.push((h, t + p.cool));
                mm.cooled += 1;
            });
            let to = if cold.is_empty() {
                let away = near.unwrap_or(home);
                let d = dist(away, m).max(1.0);
                (m.0 - (away.0 - m.0) / d * 0.5 * range, m.1 - (away.1 - m.1) / d * 0.5 * range)
            } else {
                let c = at(&cold);
                let d = dist(c, h).max(1.0);
                (c.0 + (c.0 - h.0) / d * 0.3 * range, c.1 + (c.1 - h.1) / d * 0.3 * range)
            };
            if g.ground(to.0, to.1) {
                g.apply(Cmd::SquadOrder(q as u8, Order::Move(to.0, to.1)));
                return fin(g, 3);
            }
        }
    }
    // A drop on the ground (`drops`): it lasts a minute (a core 15 s), so
    // it comes before raising, guarding and the hunt.
    if p.drops > 0 {
        if let Some(at) = drop_to_take(g, &p, m, range, &sense, n) {
            let o = Order::Move(at.0, at.1);
            if fresh_order(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            return fin(g, 1);
        }
    }
    // To the choke's next piece (`Plan::choke`): every piece is laid
    // before the ghosts are raised, as the owner draws his wall at once.
    // Only with `BuildRules::anywhere` off: by default (on) a piece goes
    // down from anywhere, all of them in the first turn, and the builders
    // walk to raise them as any ghost.
    if let Some(at) = choke_walk {
        let o = Order::Move(at.0, at.1);
        if fresh_order(g, o) {
            g.apply(Cmd::SquadOrder(q as u8, o));
        }
        return fin(g, 2);
    }
    // A ghost of ours to raise, with no thick slime on it: the squad
    // raises it (builders add up).
    let ghost = (0..g.buildings.len())
        .filter(|&b| g.buildings[b].alive && !g.buildings[b].up())
        .filter(|&b| sense.mass_near(g.buildings[b].at, range * 0.5) < 40 * n as u32)
        .min_by(|&a, &b| dist(g.buildings[a].at, m).total_cmp(&dist(g.buildings[b].at, m)));
    if let Some(b) = ghost {
        let at_site = g.raising(b).0 > 0;
        let d = dist(g.buildings[b].at, m);
        let (reached, nearest) = MEM.with_borrow_mut(|mm| match &mut mm.raising {
            Some((x, _, reached, nearest)) if *x == b => {
                if at_site && reached.is_none() {
                    *reached = Some(t);
                }
                // Nearer by a cell or more: still closing in.
                if d < nearest.0 - g.world.scale() {
                    *nearest = (d, t);
                }
                (*reached, *nearest)
            }
            _ => {
                let reached = at_site.then_some(t);
                mm.raising = Some((b, t, reached, (d, t)));
                (reached, (d, t))
            }
        });
        if std::env::var_os("STRAT_DBG").is_some() && (t - t.round()).abs() < 0.02 && (t.round() as u64).is_multiple_of(5) {
            let bd = &g.buildings[b];
            eprintln!("DBG t {t:.0} ghost {b} {:?} built {:.2} raising {:?} d {:.1} range {range:.1} mass {} order {:?}", bd.kind, bd.built, g.raising(b), dist(bd.at, m), sense.mass_near(bd.at, range * 0.5), members.first().map(|&k| g.soldiers[k].order));
        }
        if reached.map_or(t - nearest.1 > 20.0, |r| t - r > 40.0) {
            if std::env::var_os("STRAT_DBG").is_some() {
                eprintln!("DBG t {t:.0} unbuild {b} {:?} reached {reached:?} nearest {nearest:?}, bank {:.0} alive {}", g.buildings[b].kind, g.bank, g.alive());
            }
            if reached.is_none() && g.buildings[b].kind == Kind::Pump {
                let at = g.buildings[b].at;
                let cs = g.world.crystals();
                if let Some(c) = (1..cs.len()).min_by(|&x, &y| dist(cs[x].0, at).total_cmp(&dist(cs[y].0, at))) {
                    MEM.with_borrow_mut(|mm| mm.refused.push(c));
                }
            }
            g.apply(Cmd::Unbuild(b));
            MEM.with_borrow_mut(|mm| mm.raising = None);
            return fin(g, 2);
        }
        if fresh_order(g, Order::Build(b)) {
            g.apply(Cmd::SquadOrder(q as u8, Order::Build(b)));
        }
        return fin(g, 2);
    }
    // A guarded pump with slime on it: back to it (`defend`).
    let guarded: Vec<(f32, f32)> = MEM.with_borrow(|mm| mm.pumps.iter().take(p.guard as usize).map(|(c, _)| cs[*c].0).collect());
    // A pump the objectives' guard holds (`Plan::jobs`) is left to it.
    let held_post = MEM.with_borrow(|mm| mm.jobs.post()).filter(|_| p.jobs > 0);
    if p.defend && out {
        let raided = guarded.iter().copied().filter(|&a| held_post.is_none_or(|h| dist(a, h) > range)).filter(|&a| sense.mass_near(a, range) > 60).max_by(|&a, &b| sense.mass_near(a, range).cmp(&sense.mass_near(b, range)));
        if let Some(a) = raided.filter(|&a| dist(a, m) > 1.5 * range) {
            g.apply(Cmd::SquadOrder(q as u8, Order::Fight(a.0, a.1)));
            return fin(g, 0);
        }
    }
    // Home: guard the first pump (or the landing) until `go` soldiers;
    // with no pump to guard and no plan to build one, drain as the run bot.
    // The commander's stay-home postures (`go` 999) keep home even with no pump.
    let has_home = MEM.with_borrow(|mm| mm.home.is_some()) || p.pumps > 0 || regrouping || (p.think > 0 && p.go >= 999);
    if !out && has_home {
        let o = Order::Guard(home.0, home.1);
        if fresh_order(g, o) && dist(m, home) > 0.25 * range {
            g.apply(Cmd::SquadOrder(q as u8, o));
        }
        return fin(g, 0);
    }
    // Out: a crystal to pump (`more`), else to drain (`take` 0), else hunt.
    let pumps_now = MEM.with_borrow(|mm| mm.pumps.len()) as u32;
    let first = !mopping && storm_first(g, &p, MEM.with_borrow(|mm| mm.start));
    if out && !mopping && !first && p.more > 0 && pumps_now < p.pumps + p.more {
        let free: Vec<usize> = (1..cs.len())
            .filter(|&c| cs[c].1 > 0.0 && g.pump_on(c).is_none() && g.pump_flows(c))
            .filter(|&c| sense.mass_near(cs[c].0, g.world.crystal_r(c) + range) < 120 * n as u32)
            .collect();
        // The front (`Plan::front`): the next pump goes next to held ground,
        // scored on the map (`edge::front_pick`), not worth over distance.
        let front = (p.front > 0).then(|| front_crystal(g, &p, &sense, m, range, &free, "pump")).flatten();
        let target = front.or_else(|| {
            free.iter().copied().min_by(|&a, &b| {
                let v = |c: usize| dist(cs[c].0, m) / (1.0 + cs[c].1.min(400_000.0) / 100_000.0);
                v(a).total_cmp(&v(b))
            })
        });
        if let Some(c) = target {
            if g.bank >= g.build_price(Kind::Pump, cs[c].0) && dist(cs[c].0, m) < 2.0 * range && place(g, &p, Want::Pump(c), &sense) {
                return fin(g, 2);
            }
            let o = Order::Clear(cs[c].0 .0, cs[c].0 .1);
            if fresh_order(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            return fin(g, 1);
        }
    }
    hunt(g, &p, q, m, range, &sense, &members, out, mopping);
    fin(g, 1)
}

/// The choke's turn (`Plan::choke`): reads the map when it is new or a
/// wall changed, plans the choke once, lays every piece a soldier reaches,
/// then cuts the door. Gives whether the bank is held for it, and where
/// the squad walks to reach the next piece (beside its middle, on home's
/// side).
fn choke_turn(g: &mut Game<GpuWorld>, sense: &Sense, p: &Plan, t: f32) -> (bool, Option<(f32, f32)>) {
    let dbg = std::env::var_os("MAP_DBG").is_some();
    if MEM.with_borrow(|mm| mm.map.as_ref().is_none_or(|m| m.walls_seen != g.walls)) {
        let m = map::read(g, sense);
        if dbg && !MEM.with_borrow(|mm| matches!(mm.choke, ChokeJob::Unread)) {
            eprintln!("MAP t {t:.1} reread on walls {} in {:.1} ms, ours {:?}", g.walls, m.ms, m.ours.iter().map(|o| o.0).collect::<Vec<_>>());
        }
        MEM.with_borrow_mut(|mm| mm.map = Some(m));
    }
    let mut job = MEM.with_borrow_mut(|mm| std::mem::take(&mut mm.choke));
    if matches!(job, ChokeJob::Unread) {
        // The landing bank, less the soldiers `hold` still buys, and a
        // tenth kept. The wall comes first, as the owner's does: the first
        // pump waits for the harvest. Keeping a pump's price back (1,500 of
        // 2,000) closed off a choke on 2 of 6 maps of steps 3 and 5 (seeds
        // 1 to 3): the others' cheapest cuts were 58 to 66 cells.
        let bank = g.bank - p.hold.saturating_sub(g.army() as u32) as f32 * g.rules.soldier_cost;
        let budget = p.choke * bank;
        let ch = MEM.with_borrow(|mm| {
            mm.map.as_ref().and_then(|m| {
                let ch = map::plan(g, m, budget);
                if dbg {
                    map::report(g, m, ch.as_ref(), budget);
                }
                ch
            })
        });
        job = match ch {
            Some(c) => {
                let n = c.pieces.len();
                ChokeJob::Laying(c, vec![false; n], false)
            }
            None => ChokeJob::None,
        };
    }
    let mut walk = None;
    if let ChokeJob::Laying(ch, laid, door) = &mut job {
        for (k, &(a, b)) in ch.pieces.iter().enumerate() {
            let kind = Kind::Wall { to: b };
            if !laid[k] && g.build_blocked(kind, a).is_none() && g.apply(Cmd::Build(kind, a)) {
                laid[k] = true;
                if dbg {
                    eprintln!("MAP t {t:.1} laid piece {k} ({:.0},{:.0})-({:.0},{:.0}), bank {:.0}", a.0, a.1, b.0, b.1, g.bank);
                }
            }
        }
        if laid.iter().all(|&l| l) && !*door {
            // Cut on its piece, laid or still rising (`Game::door`); with
            // no piece under it there is no door to cut.
            match ch.door.and_then(|d| g.door_from_click(d.0)) {
                Some((a, b)) => {
                    if g.apply(Cmd::Door(a, b)) {
                        *door = true;
                        if dbg {
                            eprintln!("MAP t {t:.1} door ({:.0},{:.0})-({:.0},{:.0}), bank {:.0}", a.0, a.1, b.0, b.1, g.bank);
                        }
                    }
                }
                None => *door = true,
            }
        }
        if let Some(k) = laid.iter().position(|&l| !l) {
            let (a, b) = ch.pieces[k];
            let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let l = dist(a, b).max(1e-3);
            let nrm = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
            let off = 0.4 * g.rules.range * g.world.scale();
            let side = |s: f32| (mid.0 + s * nrm.0 * off, mid.1 + s * nrm.1 * off);
            let home_d = |q: (f32, f32)| MEM.with_borrow(|mm| mm.map.as_ref().map_or(map::FAR, |m| m.walk_home(q)));
            let to = [side(1.0), side(-1.0), mid].into_iter().filter(|q| g.ground(q.0, q.1)).min_by_key(|&q| home_d(q)).unwrap_or(mid);
            walk = Some(to);
        }
        let done = (laid.iter().all(|&l| l) && *door) || t > CHOKE_BY;
        if done {
            if dbg {
                eprintln!("MAP t {t:.1} choke done: {} of {} pieces, door {door}", laid.iter().filter(|&&l| l).count(), laid.len());
            }
            walk = None;
            job = ChokeJob::Laid(std::mem::take(ch));
        }
    }
    let choking = matches!(job, ChokeJob::Laying(..));
    MEM.with_borrow_mut(|mm| mm.choke = job);
    (choking, walk)
}

/// Spend on want `w`: place the pump or site, or buy the upgrade. True if
/// the game took it.
fn place(g: &mut Game<GpuWorld>, p: &Plan, w: Want, sense: &Sense) -> bool {
    let cs = g.world.crystals();
    match w {
        Want::Pump(c) => {
            // On its rim, toward the squad: the pump snaps to the middle.
            let (cx, cy) = cs[c].0;
            let from = g.live_squads().first().and_then(|&q| g.middle(q)).unwrap_or(g.larder);
            let d = dist(from, (cx, cy)).max(1.0);
            let r = g.world.crystal_r(c) * 0.9;
            if !g.apply(Cmd::Build(Kind::Pump, (cx + (from.0 - cx) / d * r, cy + (from.1 - cy) / d * r))) {
                return false;
            }
            let to = sense.middle().unwrap_or(cs[0].0);
            let sites = if MEM.with_borrow(|mm| mm.pumps.len()) < p.guard as usize { defences(g, p, c, to) } else { Vec::new() };
            MEM.with_borrow_mut(|mm| {
                mm.home.get_or_insert((cx, cy));
                mm.pumps.push((c, sites));
            });
            true
        }
        Want::Site(i, s) => {
            let site = MEM.with_borrow(|mm| mm.pumps[i].1[s]);
            let ok = match site.kind {
                Kind::Wall { to } => g.build_blocked(site.kind, site.at).is_none() && g.apply(Cmd::Build(Kind::Wall { to }, site.at)),
                k => spot(g, k, site.at).is_some_and(|at| match design_slot(g, k) {
                    Some(s) => g.apply(Cmd::Place(s, at)),
                    None => g.apply(Cmd::Build(k, at)),
                }),
            };
            if ok {
                let b = g.buildings.len() - 1;
                MEM.with_borrow_mut(|mm| {
                    let st = &mut mm.pumps[i].1[s];
                    st.b = Some(b);
                    st.tries += 1;
                });
            }
            ok
        }
        Want::Upgrade(b) => g.apply(Cmd::Upgrade(b)),
    }
}

/// **The quick-build slot that builds `kind`** (2026-11-28, plan step 3):
/// the strongest design of it there (`Game::designs`, `league::design_power`), which `Cmd::Place`
/// raises at the same food price as a plain one, firing by its rolls and
/// its loadout's cards. None outside a run or with no design of the kind,
/// where `Cmd::Build` raises the plain building as before; until this the
/// bot built every turret plain, whatever its shop had bought.
pub(super) fn design_slot(g: &Game<GpuWorld>, kind: Kind) -> Option<u8> {
    g.designs.iter().enumerate().filter_map(|(s, d)| d.filter(|d| slime_mould::mould::larder_world::design_kind(d.kind) == kind).map(|d| (s, super::league::design_power(&d)))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(s, _)| s as u8)
}

/// Out of home with nothing to build: the run bot's play (work the
/// crystal with the most charge, leave one that pays nothing, take the
/// home when the slime by it is thin, else hunt the heaviest slime).
/// The holding groups' turn (`Plan::split`): each drains its crystal and
/// keeps it, moves on when it is spent (back into the main squad when no
/// crystal is left), and one more group splits off the main squad while it
/// has `group` soldiers to spare beyond `group` (at least four) of its own.
fn hold(g: &mut Game<GpuWorld>, p: &Plan, q: usize) {
    let cs = g.world.crystals();
    let live = g.live_squads();
    let mut held = MEM.with_borrow(|mm| mm.held.clone());
    held.retain(|&(s, _)| s != q && live.contains(&s));
    let pumped: Vec<bool> = (0..cs.len()).map(|c| g.pump_on(c).is_some()).collect();
    let free = |held: &[(usize, usize)], from: (f32, f32)| {
        (1..cs.len())
            .filter(|&c| cs[c].1 > 0.0 && !pumped[c] && !held.iter().any(|h| h.1 == c))
            .max_by(|&a, &b| {
                let v = |c: usize| cs[c].1.min(200_000.0) / (1.0 + dist(cs[c].0, from) / 60.0);
                v(a).total_cmp(&v(b))
            })
    };
    let mut i = 0;
    while i < held.len() {
        let (s, c) = held[i];
        if cs[c].1 <= 0.0 {
            let from = g.middle(s).unwrap_or(cs[c].0);
            match free(&held, from) {
                Some(n) => held[i].1 = n,
                None => {
                    g.apply(Cmd::Merge(q as u8, s as u8));
                    held.remove(i);
                    continue;
                }
            }
        }
        let at = cs[held[i].1].0;
        let o = Order::Clear(at.0, at.1);
        if g.members(s).iter().any(|&k| g.soldiers[k].order != o) {
            g.apply(Cmd::SquadOrder(s as u8, o));
        }
        i += 1;
    }
    let ms = g.members(q);
    if held.len() < p.split as usize && ms.len() as u32 >= p.group + p.group.max(4) {
        let from = g.middle(q).unwrap_or(g.larder);
        let slot = (0..slime_mould::mould::larder_world::SQUADS_MAX).find(|s| !live.contains(s));
        if let (Some(c), Some(s)) = (free(&held, from), slot) {
            let mut by: Vec<usize> = ms;
            by.sort_by(|&a, &b| dist((g.soldiers[a].x, g.soldiers[a].y), cs[c].0).total_cmp(&dist((g.soldiers[b].x, g.soldiers[b].y), cs[c].0)));
            for &k in by.iter().take(p.group as usize) {
                g.apply(Cmd::Join(k, s as u8));
            }
            // With a gun of their own (`Plan::arm`), from their loadout, as
            // the window arms a squad given one in the field (`arm_squads`).
            if let Some((gun, cards)) = GROUP_ARMS.with_borrow(|a| a.clone()) {
                g.apply(Cmd::Arm(s as u8, Some(gun)));
                g.apply(Cmd::Load(s as u8, Some(rounds::Deck::new(&cards))));
                g.squads[s].loadout = GROUPS as u8;
            }
            let at = cs[c].0;
            g.apply(Cmd::SquadOrder(s as u8, Order::Clear(at.0, at.1)));
            held.push((s, c));
        }
    }
    MEM.with_borrow_mut(|mm| mm.held = held);
}

/// The squad `Plan::storm` needs before it storms the origin: on planet 7
/// map B (11-24) the bot never held more than 13, and 13 walked into an
/// origin of 1,854 would only feed it. 20 was too few: on map C the slime
/// shrinks to a quarter by 2:00 with few walkers killed, so at 20 the
/// squad stormed at 2:00 and lost all 20 (storm 0.35 and 0.5 alike, where
/// the bot without the storm won at 7:19).
const STORM_ARMY: usize = 40;

/// A march smaller than this is shot, not dodged (`Plan::dodge`).
const DODGE_MEMBERS: u32 = 1000;

/// Where the squad at `m` steps to dodge the nearest march coming its way
/// (`Plan::dodge`, `k` ranges), or None when no march is: 3 ranges off the
/// march's way from its body to its target, on the squad's side unless
/// that is not open ground or holds over twice the other side's slime.
fn dodge_to(g: &Game<GpuWorld>, sense: &Sense, k: f32, m: (f32, f32), range: f32) -> Option<(f32, f32)> {
    let r = g
        .raids
        .marching
        .iter()
        .filter(|r| r.first > 0 && r.members >= DODGE_MEMBERS && dist(r.centre, m) < k * range && seg_dist(m, r.centre, r.to) < 2.0 * range)
        .min_by(|a, b| dist(a.centre, m).total_cmp(&dist(b.centre, m)))?;
    let (c, t) = (r.centre, r.to);
    let len = dist(c, t).max(1.0);
    let d = ((t.0 - c.0) / len, (t.1 - c.1) / len);
    // The squad's foot on the way, and its side of it.
    let along = ((m.0 - c.0) * d.0 + (m.1 - c.1) * d.1).clamp(0.0, len);
    let foot = (c.0 + d.0 * along, c.1 + d.1 * along);
    let off = (m.0 - foot.0, m.1 - foot.1);
    let side = if off.0.hypot(off.1) > 0.1 * range { (off.0 / off.0.hypot(off.1), off.1 / off.0.hypot(off.1)) } else { (-d.1, d.0) };
    let spot = |s: f32| (foot.0 + side.0 * s * 3.0 * range, foot.1 + side.1 * s * 3.0 * range);
    let open = |p: (f32, f32)| g.ground(p.0, p.1);
    let (a, b) = (spot(1.0), spot(-1.0));
    let (ma, mb) = (sense.mass_near(a, range), sense.mass_near(b, range));
    match (open(a), open(b)) {
        (true, true) if ma > 2 * mb + 100 => Some(b),
        (true, _) => Some(a),
        (false, true) => Some(b),
        (false, false) => None,
    }
}

/// Where the squad at `m` steps to get off a mini-boss's pounce or roll
/// (`Plan::sidestep`, `k` ranges), or None when none threatens it. The
/// line runs from the boss's body to where it comes down (a Hunter's
/// crouch or leap) or through its prey's spot and a range on (a
/// Pinwheel's wind-up or roll); the squad is threatened when its middle
/// is within `k` ranges of the landing spot or of the roll's line, and
/// steps to `k` and a half ranges off the line, square to it from the
/// squad's foot on it, on the squad's side unless that is not open ground
/// or holds over twice the other side's slime.
fn sidestep_to(g: &Game<GpuWorld>, sense: &Sense, k: f32, m: (f32, f32), range: f32) -> Option<(f32, f32)> {
    use slime_mould::mould::larder_world::{Boss, BossPhase};
    // Not the Burrower: it comes up among the squad at three times a
    // mini-boss's pace, and a squad of 11 at hp 0.38 on 5:1 Hard (software
    // Vulkan, 12-09) was gone 0.3 s after it rose, before its eruption.
    let threat = |b: &Boss| {
        let (c, at) = (b.centre, b.at);
        match b.phase {
            // A pounce comes down on one spot.
            BossPhase::Crouch(_) => (dist(m, at) < k * range).then(|| (c, at, dist(m, at), (b.kind, b.phase, b.members))),
            BossPhase::Leap(to, _) => (dist(m, to) < k * range).then(|| (c, to, dist(m, to), (b.kind, b.phase, b.members))),
            // A roll sweeps a line, through the spot and on.
            BossPhase::Wind(_) | BossPhase::Roll(..) => {
                let to = if let BossPhase::Roll(to, _) = b.phase { to } else { at };
                let len = dist(c, to).max(1.0);
                let end = (to.0 + (to.0 - c.0) / len * range, to.1 + (to.1 - c.1) / len * range);
                let d = seg_dist(m, c, end);
                (d < k * range).then_some((c, end, d, (b.kind, b.phase, b.members)))
            }
            _ => None,
        }
    };
    let (c, t, near, boss) = g.bosses.live.iter().filter_map(threat).min_by(|a, b| a.2.total_cmp(&b.2))?;
    if std::env::var_os("STRAT_DBG").is_some() {
        let (kind, phase, members) = boss;
        let phase = format!("{phase:?}");
        let phase = phase.split('(').next().unwrap_or("");
        eprintln!("STEP t {:.1} {kind:?} {phase} members {members} body {:.1} line {:.1} ranges off", g.time(), dist(c, m) / range, near / range);
    }
    let len = dist(c, t).max(1.0);
    let d = ((t.0 - c.0) / len, (t.1 - c.1) / len);
    let along = ((m.0 - c.0) * d.0 + (m.1 - c.1) * d.1).clamp(0.0, len);
    let foot = (c.0 + d.0 * along, c.1 + d.1 * along);
    let off = (m.0 - foot.0, m.1 - foot.1);
    let o = off.0.hypot(off.1);
    let side = if o > 0.1 * range { (off.0 / o, off.1 / o) } else { (-d.1, d.0) };
    let reach = (k + 0.5) * range;
    let spot = |s: f32| (foot.0 + side.0 * s * reach, foot.1 + side.1 * s * reach);
    let open = |p: (f32, f32)| g.ground(p.0, p.1);
    let (a, b) = (spot(1.0), spot(-1.0));
    let (ma, mb) = (sense.mass_near(a, range), sense.mass_near(b, range));
    match (open(a), open(b)) {
        (true, true) if ma > 2 * mb + 100 => Some(b),
        (true, _) => Some(a),
        (false, true) => Some(b),
        (false, false) => None,
    }
}

/// **Off a risen burrower** (12-25, Direction's step 12 ask): where the
/// squad at `m` walks when a Sapper above ground is within
/// `BURROW_OFF` ranges of its middle: `BURROW_BACK` ranges straight away
/// from it, if that is open ground. On step 12 Fair seed 3 (sweep
/// 51780457011) one rose at 0.1 ranges and sat on the squad 12 s, taking
/// 52 of its 270 members while the squad went from 22 to 1; walked off,
/// the squad fires at it from outside its bite instead.
fn off_burrower(g: &Game<GpuWorld>, m: (f32, f32), range: f32) -> Option<(f32, f32)> {
    use slime_mould::mould::larder_world::BossKind;
    if g.rules.boss.burrow <= 0.0 {
        return None;
    }
    let b = g.bosses.live.iter().filter(|b| b.kind == BossKind::Sapper && b.seed == 0 && b.members > 0).min_by(|a, b| dist(a.centre, m).total_cmp(&dist(b.centre, m)))?;
    let d = dist(b.centre, m);
    if d >= BURROW_OFF * range {
        return None;
    }
    let way = if d > 0.05 * range { ((m.0 - b.centre.0) / d, (m.1 - b.centre.1) / d) } else { (1.0, 0.0) };
    let to = (b.centre.0 + way.0 * BURROW_BACK * range, b.centre.1 + way.1 * BURROW_BACK * range);
    g.ground(to.0, to.1).then_some(to)
}

/// Members a soldier past which the squad keeps off a hunting mini-boss
/// (`Plan::shy`). Fair 9 seed 6: 375 against 14 soldiers, 27.
const SHY_PER: f32 = 10.0;

/// **Off a mini-boss it cannot out-shoot** (`Plan::shy`, `k` ranges):
/// where the squad of `n` soldiers at `m` walks when a hunting Hunter or
/// Pinwheel with over `SHY_PER` members a soldier has its body within `k`
/// ranges, or None. To `k` and a half ranges from the body, straight away
/// or turned by 45, 90 or 135 degrees either way, at that length or two
/// thirds of it: of the spots on open ground, the one with the least
/// slime within a range, the straightest on a tie.
fn off_hunter(g: &Game<GpuWorld>, sense: &Sense, k: f32, m: (f32, f32), range: f32, n: usize) -> Option<(f32, f32)> {
    use slime_mould::mould::larder_world::{BossKind, BossPhase};
    let big = |b: &&slime_mould::mould::larder_world::Boss| {
        matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel) && !matches!(b.phase, BossPhase::Back(..)) && b.members as f32 > SHY_PER * n.max(1) as f32
    };
    let b = g.bosses.live.iter().filter(big).min_by(|a, b| dist(a.centre, m).total_cmp(&dist(b.centre, m)))?;
    let d = dist(b.centre, m);
    if d >= k * range {
        return None;
    }
    let way = if d > 0.05 * range { ((m.0 - b.centre.0) / d, (m.1 - b.centre.1) / d) } else { (1.0, 0.0) };
    let reach = (k + 0.5) * range;
    let mut best: Option<(u32, usize, (f32, f32))> = None;
    for (i, deg) in [0.0f32, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0].iter().enumerate() {
        let (sn, cs) = deg.to_radians().sin_cos();
        let w = (way.0 * cs - way.1 * sn, way.0 * sn + way.1 * cs);
        for (j, f) in [1.0f32, 0.67].iter().enumerate() {
            let to = (b.centre.0 + w.0 * reach * f, b.centre.1 + w.1 * reach * f);
            if dist(to, b.centre) <= d || !g.ground(to.0, to.1) {
                continue;
            }
            let slime = sense.mass_near(to, range);
            let rank = 2 * i + j;
            if best.is_none_or(|x| slime < x.0 || slime == x.0 && rank < x.1) {
                best = Some((slime, rank, to));
            }
        }
    }
    let (_, rank, to) = best?;
    if std::env::var_os("STRAT_DBG").is_some() {
        eprintln!("SHY t {:.1} {:?} members {} at {:.2} ranges, to {:.2} (turn {})", g.time(), b.kind, b.members, d / range, dist(to, b.centre) / range, rank / 2);
    }
    (dist(to, m) > 0.3 * range).then_some(to)
}

/// The distance from `p` to the segment `a`-`b`.
fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let u = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, (a.0 + u * dx, a.1 + u * dy))
}

/// Whether the siege storms the origin now: the slime down to `storm` of
/// `start` (its size when the bot landed), the squad at `army`, or the
/// clock past `clock`, the first and last with `stormarmy` soldiers.
pub(super) fn storming(g: &Game<GpuWorld>, p: &Plan, start: f32) -> bool {
    let need = p.stormarmy as usize;
    (p.storm > 0.0 && g.alive() >= need && g.mould as f32 <= p.storm * start) || (p.army > 0 && g.alive() >= p.army) || (p.clock > 0.0 && g.time() >= p.clock && g.alive() >= need)
}

/// `Plan::stormfirst` (or `Plan::stormlow`'s worn slime, or
/// `Plan::stormbig`'s army) and an origin to storm now.
pub(super) fn storm_first(g: &Game<GpuWorld>, p: &Plan, start: f32) -> bool {
    let low = p.stormlow > 0.0 && g.alive() >= p.stormarmy as usize && g.mould as f32 <= p.stormlow * start;
    let big = p.stormbig > 0 && g.alive() >= p.stormbig as usize;
    g.stand.live.is_some_and(|h| h.origin) && (low || big || p.stormfirst > 0 && storming(g, p, start))
}

/// The siege's closest stand to the origin's middle (`hunt`).
const SIEGE_MIN: f32 = 2.0;

/// The front's pick (`Plan::front`) among `cands`: held ground is the
/// home crystal and the pumps. `STRAT_DBG` prints each pick.
fn front_crystal(g: &Game<GpuWorld>, p: &Plan, sense: &Sense, m: (f32, f32), range: f32, cands: &[usize], what: &str) -> Option<usize> {
    let cs = g.world.crystals();
    let pumps: Vec<(f32, f32)> = MEM.with_borrow(|mm| mm.pumps.iter().map(|(c, _)| cs[*c].0).collect());
    let held: Vec<(f32, f32)> = std::iter::once(cs[0].0).chain(pumps).collect();
    let c = edge::front_pick(g, sense, m, range, cands, &held, p.per, [1.0, 1.0, 1.0]);
    static DBG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *DBG.get_or_init(|| std::env::var_os("STRAT_DBG").is_some()) {
        let t = g.time();
        if (t - t.round()).abs() < 0.02 && (t.round() as u64).is_multiple_of(5) {
            eprintln!("FRONT t {t:.0} {what} pick {c:?} of {cands:?}");
        }
    }
    c
}

#[allow(clippy::too_many_arguments)]
fn hunt(g: &mut Game<GpuWorld>, p: &Plan, q: usize, m: (f32, f32), range: f32, sense: &Sense, members: &[usize], out: bool, mopping: bool) {
    let t = g.time();
    let cs = g.world.crystals();
    let fresh = |g: &Game<GpuWorld>, o: Order| !members.iter().all(|&k| g.soldiers[k].order == o);
    let left = MEM.with_borrow_mut(|b| {
        b.left.retain(|&(_, until)| until > t);
        b.left.iter().map(|l| l.0).collect::<Vec<_>>()
    });
    let home_mass = sense.mass_near(cs[0].0, g.world.crystal_r(0) + range);
    let home_ok = (home_mass as f32) < p.per * g.alive() as f32;
    let barren = MEM.with_borrow(|b| b.barren.clone());
    let held: Vec<usize> = MEM.with_borrow(|b| b.held.iter().map(|h| h.1).collect());
    let strong = out || (1..cs.len()).all(|c| cs[c].1 <= DRY || barren.contains(&c));
    // Broke (`broke`): no soldier to buy and no harvest lately, so a
    // crystal with some slime on it is worth the fight, up to `per` walkers
    // a soldier, as `home_ok` judges the home crystal.
    let broke = p.broke > 0.0 && g.bank < g.rules.soldier_cost && MEM.with_borrow(|mm| t - mm.harvest_at.1 > p.broke);
    // Siege (`siege`): the home crystal is the only food left.
    let siege = p.siege > 0.0
        && g.bank < g.rules.soldier_cost
        && (home_mass as f32) < p.siege * p.per * g.alive() as f32
        && (1..cs.len()).all(|c| cs[c].1 <= DRY || barren.contains(&c))
        && MEM.with_borrow(|mm| t - mm.harvest_at.1 > p.broke.max(10.0));
    let takeable = |c: usize| (sense.mass_near(cs[c].0, g.world.crystal_r(c) + range) as f32) < p.per * g.alive() as f32;
    // Storm first (`Plan::stormfirst`): the siege below before the slime's
    // other crystals and a stalled push.
    let start = MEM.with_borrow(|mm| mm.start);
    let first = !mopping && storm_first(g, p, start);
    // Starving (`starve`): the crystal with the most slime on it.
    if p.starve > 0 && out && !mopping && !first && g.alive() as u32 >= p.starve {
        let fed: Vec<(usize, u32)> = (0..cs.len())
            .filter(|&c| cs[c].1 > DRY && g.pump_on(c).is_none() && !held.contains(&c))
            .map(|c| (c, sense.mass_near(cs[c].0, g.world.crystal_r(c) + range)))
            .filter(|&(_, n)| n > 0 && (p.deep || (n as f32) < p.per * g.alive() as f32))
            .collect();
        // The front (`Plan::front`, 12-01): of the slime's crystals, the one
        // next to held ground, worth the most for the slime on it and the
        // walk, not the one with the most slime wherever it is (the films
        // of steps 10-12: the squad crossed the map to it through slime).
        let cands: Vec<usize> = fed.iter().map(|f| f.0).collect();
        let front = (p.front > 0).then(|| front_crystal(g, p, sense, m, range, &cands, "starve")).flatten();
        let feed = front.map(|c| (c, 0)).or_else(|| fed.iter().copied().max_by_key(|&(_, n)| n));
        if let Some((c, _)) = feed {
            let at = cs[c].0;
            let o = Order::Clear(at.0, at.1);
            if fresh(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            return;
        }
    }
    let drains = p.take == 0 && !mopping;
    let quiet = |c: usize| g.world.walkers_in(cs[c].0, g.world.crystal_r(c) + range) < 30;
    let pick = drains
        .then(|| {
            let open: Vec<usize> = (0..cs.len())
                .filter(|&c| cs[c].1 > DRY && !left.contains(&c) && !held.contains(&c) && (c > 0 || home_ok) && (strong || (c > 0 && quiet(c)) || (broke && c > 0 && takeable(c))) && g.pump_on(c).is_none())
                .collect();
            // A crystal the squad can take (under `per` walkers a soldier)
            // before one it cannot (11-24). Out, the squad counted every
            // crystal as its own and went for the biggest: on planet 7 map B
            // (1795106014) 13 soldiers walked from free crystals by the
            // landing to the slime's 741,760 crystal under 15,000 walkers,
            // 640 away, and lost (1070: income 2,100 all game).
            let easy: Vec<usize> = open.iter().copied().filter(|&c| takeable(c)).collect();
            // The front (`Plan::front`): scored on the map, takeable or not
            // (the guard term weighs what `easy` filtered).
            if let Some(c) = (p.front > 0).then(|| front_crystal(g, p, sense, m, range, &open, "drain")).flatten() {
                return Some(c);
            }
            if easy.is_empty() { open } else { easy }
                .into_iter()
                .max_by(|&a, &b| {
                    let walk = if strong || broke { 4.0 * range } else { 0.5 * range };
                    let v = |c: usize| cs[c].1.min(200_000.0) / (1.0 + dist(cs[c].0, m) / walk.max(1.0));
                    v(a).total_cmp(&v(b))
                })
        })
        .flatten();
    let work = MEM.with_borrow_mut(|b| {
        match (b.work, pick) {
            (Some((c, h, since, best)), _) if drains && cs.get(c).is_some_and(|x| x.1 > DRY) && !b.left.iter().any(|l| l.0 == c) && (c > 0 || home_ok) && g.pump_on(c).is_none() => {
                // The 30 s without harvest that make a crystal barren wait
                // while the squad closes in on it (a tenth of its range
                // nearer than ever), and run while it stands or strays.
                // Counted from the pick (until 11-24), a crystal over 30 s'
                // walk away was barren before the squad reached it: on
                // planet 7 map B (1795106014) the squad left the 741,760
                // slime crystal 639 away on the road. Counted only once
                // the squad was there (first try), a crystal it cannot
                // reach held it: that map's 240,000 crystal, which the slime
                // barely reaches either, kept the squad standing at its
                // landing for 50 s and later 140 units off it.
                let d = dist(cs[c].0, m);
                if g.harvested > h + 50.0 {
                    b.work = Some((c, g.harvested, t, d.min(best)));
                } else if d < best - 0.1 * range {
                    b.work = Some((c, g.harvested, t, d));
                } else if t - since > 30.0 && c > 0 {
                    // Left for a minute, or ten when the squad stalled short
                    // of it: map B's 240,000 crystal, which the squad never
                    // got within 100 of, came back each minute and held it
                    // standing 30 s at a time (lavapipe, 11-24).
                    let short = d > g.world.crystal_r(c) + 2.0 * range;
                    b.left.push((c, t + if short { 600.0 } else { 60.0 }));
                    if !b.barren.contains(&c) {
                        b.barren.push(c);
                    }
                    b.work = pick.filter(|&x| x != c).map(|x| (x, g.harvested, t, dist(cs[x].0, m)));
                }
            }
            (_, Some(x)) => b.work = Some((x, g.harvested, t, dist(cs[x].0, m))),
            _ => b.work = None,
        }
        b.work.map(|w| w.0)
    });
    // `STRAT_DBG=1`: the hunt's choice and every crystal each 10 s, to
    // trace a stall (how the 11-21 planet 1 stalls were found).
    static DBG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *DBG.get_or_init(|| std::env::var_os("STRAT_DBG").is_some()) && (t - t.round()).abs() < 0.02 && (t.round() as u64).is_multiple_of(10) {
        let k0 = members.first().copied();
        let carry: f32 = members.iter().map(|&k| g.soldiers[k].carry).sum();
        let homing = members.iter().filter(|&&k| g.soldiers[k].homing).count();
        let dry = members.iter().filter(|&&k| g.soldiers[k].dry).count();
        eprintln!("DBG t {t:.0} m ({:.0},{:.0}) pick {pick:?} work {work:?} left {left:?} barren {barren:?} held {held:?} broke {broke} siege {siege} strong {strong} home_ok {home_ok} home_mass {home_mass} order {:?} carry {carry:.1} homing {homing} dry {dry} origin {:?}", m.0, m.1, k0.map(|k| g.soldiers[k].order), g.stand.live.filter(|h| h.origin).map(|h| (h.members, h.most)));
        for (c, &(at, val)) in cs.iter().enumerate() {
            let r = g.world.crystal_r(c) + range;
            eprintln!("DBG   c{c} at ({:.0},{:.0}) val {val:.0} mass {} walkers {} pump {:?} d {:.0}", at.0, at.1, sense.mass_near(at, r), g.world.walkers_in(at, r), g.pump_on(c), dist(at, m));
        }
    }
    let stand_for = |a: (f32, f32)| {
        let d = dist(a, m).max(1.0);
        (a.0 - (a.0 - m.0) / d * 0.7 * range, a.1 - (a.1 - m.1) / d * 0.7 * range)
    };
    // The origin's siege (2026-11-22, Direction: "When the origin exists,
    // siege goes for it, and drains its crystal when it can reach it"):
    // with the origin on (`origin.rs`, the slime's heart on the home
    // crystal, whose break wins the planet), a run bot that clears every
    // other crystal and then shoots only the thin slime away from home
    // never wins, since the origin regrows from its crystal (run seed 1,
    // lavapipe, 11-22: planet 2 lost at 7:38). So once every crystal but
    // the home is dry or barren it goes for the origin, whatever the bank
    // and the harvest: it drains the home crystal while the home holds
    // under `per` walkers a soldier (draining stops the
    // origin's regrowth), else it takes a stand within range of the
    // origin's middle and shoots into it. First try: draining at `siege`
    // times (3) walked 52 soldiers into a home of 12,700 walkers round an
    // origin of 2,200 and lost them all in 35 s (run seed 1 planet 2,
    // lavapipe), so it drains only at `per` a soldier, as `home_ok`.
    // Push when stalled (`push`).
    if p.push > 0.0 && !mopping && !first {
        let since = MEM.with_borrow(|mm| mm.harvest_at.1.max(mm.mould_low.1));
        // From the first minute on, as the league's `stall=`.
        let stalled = t > 60.0 && t - since.max(60.0) > p.push;
        let target = MEM.with_borrow_mut(|mm| {
            if !stalled {
                mm.pushing = None;
            } else if mm.pushing.is_none_or(|c| cs.get(c).is_none_or(|x| x.1 <= DRY)) {
                mm.pushing = (0..cs.len())
                    .filter(|&c| cs[c].1 > DRY && g.pump_on(c).is_none())
                    .map(|c| (c, sense.mass_near(cs[c].0, g.world.crystal_r(c) + range)))
                    .filter(|&(_, n)| n > 0)
                    .min_by_key(|&(_, n)| n)
                    .map(|(c, _)| c);
            }
            mm.pushing
        });
        if let Some(c) = target {
            let at = cs[c].0;
            let o = Order::Clear(at.0, at.1);
            if fresh(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            return;
        }
    }
    let origin = g.stand.live.filter(|h| h.origin);
    let rest_dry = (1..cs.len()).all(|c| cs[c].1 <= DRY || barren.contains(&c));
    let storming = storming(g, p, start);
    if let Some(h) = origin.filter(|_| p.siege > 0.0 && (rest_dry || storming) && !mopping) {
        // The heart's own crystal (since 11-26 a heart forms on any
        // crystal the slime holds thick, not only the home, #858): drained
        // while it holds under `per` walkers a soldier, as the home was.
        let hc = (0..cs.len()).min_by(|&a, &b| dist(cs[a].0, h.centre).total_cmp(&dist(cs[b].0, h.centre))).unwrap_or(0);
        if cs[hc].1 > DRY && takeable(hc) {
            let o = Order::Clear(cs[hc].0 .0, cs[hc].0 .1);
            if fresh(g, o) {
                g.apply(Cmd::SquadOrder(q as u8, o));
            }
            return;
        }
        // Closing in (11-24, Direction: "fix the P1 map A stall"): from
        // 0.7 of range the squad's fire goes into the body round the
        // origin (slime within 5 cells beats an origin within 20,
        // `boss_aim_within`), and on planet 1 of the owner's map
        // 1795038793 the body regrew as fast: 26 soldiers stood 9 minutes
        // wearing the origin from 770 to 756 members, losing none (stall
        // 537 s). So each 45 s with no new low of its members the stand
        // steps 0.15 of range closer, down to `SIEGE_MIN` from its middle
        // (an origin within 8 is aimed first); a new low holds the step.
        // A stand inside the lunge reach from the start was worse (11-22),
        // so it starts where it did. The three maps' planet 1 with this:
        // won at 4:23, 4:42 and 3:59 (stall 48, 27, 22 s; 9, 6, 5
        // soldiers fallen), against 1 won and 2 open at 12:00 before.
        let steps = MEM.with_borrow_mut(|mm| {
            let (mut n, mut at, mut steps) = match mm.siege_low {
                Some(v) if v.1 <= t => v,
                _ => (h.members, t, 0),
            };
            if h.members < n {
                (n, at) = (h.members, t);
            } else if t - at >= 45.0 {
                (at, steps) = (t, steps + 1);
            }
            mm.siege_low = Some((n, at, steps));
            steps
        });
        let reach = ((0.7 - 0.15 * steps as f32) * range).max(SIEGE_MIN);
        let d = dist(h.centre, m).max(1.0);
        let st = (h.centre.0 - (h.centre.0 - m.0) / d * reach, h.centre.1 - (h.centre.1 - m.1) / d * reach);
        // As the hunt: a new stand only when out of range or blocked, or
        // when the squad was doing something else, or the stand closed in.
        // Closing in is a plain move: an attack-move stands to fight the
        // first slime in reach (`Game::engaged`), so on map 1795038793 the
        // squad's Fight stood 80 cells off the origin, in the body, for
        // 9 minutes whatever the stand.
        let far = dist(h.centre, m) > reach + 0.1 * range;
        let o = if steps > 0 && far { Order::Move(st.0, st.1) } else { Order::Fight(st.0, st.1) };
        let given = members.iter().all(|&k| std::mem::discriminant(&g.soldiers[k].order) == std::mem::discriminant(&o));
        if !given || far || !sense.clear(g, m, h.centre) {
            g.apply(Cmd::SquadOrder(q as u8, o));
        }
        return;
    }
    if let Some(c) = work.filter(|&c| c > 0 || home_ok) {
        let at = cs[c].0;
        let o = Order::Clear(at.0, at.1);
        if fresh(g, o) {
            g.apply(Cmd::SquadOrder(q as u8, o));
        }
        return;
    }
    // Hunt: from a stand with a clear line to one of the heaviest squares;
    // the home's slime only once it is thin enough to walk into.
    let by_home = |a: (f32, f32)| dist(a, cs[0].0) <= g.world.crystal_r(0) + range;
    let ranked = sense.ranked(m, range);
    // Not back into its own fire (`cool`).
    let cool_r = if p.cool > 0.0 { 0.35 * range } else { 0.0 };
    let shot = ranked.iter().map(|&(a, _)| (a, stand_for(a))).filter(|&(a, _)| home_ok || siege || !by_home(a)).find(|&(a, st)| g.ground(st.0, st.1) && sense.clear(g, st, a) && !hot_near(st, cool_r, t));
    let shot = shot.or_else(|| ranked.iter().map(|&(a, _)| (a, stand_for(a))).find(|&(a, _)| home_ok || siege || !by_home(a)));
    let Some((a, stand)) = shot.or_else(|| ranked.first().map(|&(a, _)| (a, stand_for(a)))) else { return };
    let d = dist(a, m).max(1.0);
    if (d > 0.8 * range || !sense.clear(g, m, a)) && !hot_near(stand, cool_r, t) {
        g.apply(Cmd::SquadOrder(q as u8, Order::Fight(stand.0, stand.1)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Sense::mass_near` by row spans is the scan of every square, on
    /// random grids, points (in, near and off the grid) and radii.
    #[test]
    fn mass_near_by_spans_is_the_full_scan() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..60 {
            let bin = 1 + (next() % 12) as usize;
            let w = 1 + (next() % 300) as usize;
            let gw = w.div_ceil(bin);
            let rows = 1 + (next() % 40) as usize;
            // Sometimes a short last row, as a grid that doesn't fill it.
            let len = (gw * rows).saturating_sub((next() % 2) as usize * (next() % gw as u64) as usize).max(1);
            let grid: Vec<u32> = (0..len).map(|_| if next() % 3 == 0 { 0 } else { (next() % 500) as u32 }).collect();
            let pre = Rc::new(row_sums(&grid, gw));
            let s = Sense { grid: Rc::new(grid), pre, bin, gw, w, set: Vec::new(), floor: 8 };
            let (gx, gy) = ((gw * bin) as f32, (rows * bin) as f32);
            for k in 0..300 {
                let f = |n: u64| (n % 10_000) as f32 / 10_000.0;
                let p = (f(next()) * 1.6 * gx - 0.3 * gx, f(next()) * 1.6 * gy - 0.3 * gy);
                let r = match k % 6 {
                    0 => 0.0,
                    1 => f(next()) * bin as f32,
                    2 => f(next()) * 2.0 * gx.max(gy),
                    // Radii landing on square centres exactly.
                    3 => ((next() % 20) as f32) * bin as f32 * 0.5,
                    4 => -f(next()),
                    _ => f(next()) * 40.0 * bin as f32,
                };
                // A point on a square centre too.
                let p = if k % 7 == 0 { s.centre((next() % len as u64) as usize) } else { p };
                assert_eq!(s.mass_near(p, r), s.mass_near_scan(p, r), "bin {bin} w {w} len {len} p {p:?} r {r}");
            }
        }
    }

    #[test]
    fn every_preset_parses_and_dials_win_over_it() {
        for (name, _) in PRESETS {
            Plan::parse(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let p = Plan::parse("turtle,go=12,own=walls/turret").unwrap();
        assert_eq!(p.go, 12);
        assert_eq!(p.turrets, 3);
        assert!(p.owns("turret") && !p.owns("mortar"));
        assert!(Plan::parse("nonsense").is_err());
        let p = Plan::parse("rush,pumps=1,guard=1,hunters=1,mortars=9,body=grenade").unwrap();
        assert_eq!((p.hunters, p.mortars, p.sprayers), (1, 4, 0));
        assert_eq!(p.body.as_deref(), Some("grenade"));
        assert!(Plan::parse("rush,body=x").is_err());
        assert!(Plan::parse("pumps=x").is_err());
        assert_eq!(Plan::parse("").unwrap(), Plan::default());
        assert_eq!(Plan::parse("bot,think=1").unwrap().think, 1);
        assert_eq!(Plan::default().think, 0);
        assert_eq!(Plan::parse("bot,think=1,jobs=1").unwrap().jobs, 1);
        assert_eq!(Plan::parse("bot,think=1,jobs=2").unwrap().jobs, 2);
        assert_eq!(Plan::parse("bot,think=1,jobs=5").unwrap().jobs, 2);
        assert_eq!(Plan::default().jobs, 0);
        assert_eq!(Plan::parse("bot,sidestep=1").unwrap().sidestep, 1.0);
        assert_eq!(Plan::default().sidestep, 0.0);
        assert_eq!(Plan::parse("bot,stormlow=0.25").unwrap().stormlow, 0.25);
        assert_eq!(Plan::default().stormlow, 0.0);
        assert_eq!(Plan::parse("bot,stormbig=150").unwrap().stormbig, 150);
        assert_eq!(Plan::default().stormbig, 0);
        assert_eq!(Plan::parse("bot,stormwalk=1").unwrap().stormwalk, 1);
        assert_eq!(Plan::default().stormwalk, 0);
        // The look-ahead as a dial: checked as the league's key, a later
        // `ahead=0` takes it off.
        assert_eq!(Plan::parse("bot,ahead=30:30::600").unwrap().ahead, "30:30::600");
        assert_eq!(Plan::parse("bot,ahead=30:30::600,ahead=0").unwrap().ahead, "");
        assert_eq!(Plan::default().ahead, "");
        assert!(Plan::parse("bot,ahead=30:30:-/charge").is_err());
        assert!(Plan::parse("bot,ahead=x").is_err());
        // Fire discipline and spread are off by default (`fire_turn`).
        let p = Plan::parse("rush,stance=1,spread=1,clump=9").unwrap();
        assert_eq!((p.stance, p.spread, p.clump), (1, 1, 9.0));
        assert_eq!((Plan::default().stance, Plan::default().spread), (0, 0));
        assert_eq!(Plan::parse("stance=5").unwrap().stance, 1);
        // The cup (`Plan::arc`) is off by default too.
        assert_eq!((Plan::default().arc, Plan::parse("rush,arc=1").unwrap().arc, Plan::parse("arc=3").unwrap().arc), (0, 1, 1));
    }

    /// `Sense::ahead_share`: the walkers in reach within the cone, over
    /// all in reach.
    #[test]
    fn ahead_share_counts_the_slime_in_front() {
        let (bin, gw, rows) = (4, 20, 20);
        let mut grid = vec![0u32; gw * rows];
        // From the middle square (10, 10): 30 walkers 3 squares east, 10
        // 3 squares north (y down), 60 far east, out of reach.
        grid[10 * gw + 13] = 30;
        grid[7 * gw + 10] = 10;
        grid[10 * gw + 19] = 60;
        let pre = Rc::new(row_sums(&grid, gw));
        let s = Sense { grid: Rc::new(grid), pre, bin, gw, w: gw * bin, set: Vec::new(), floor: 8 };
        let m = s.centre(10 * gw + 10);
        let r = 5.0 * bin as f32;
        assert!((s.ahead_share(m, (1.0, 0.0), r, ARC_CONE) - 0.75).abs() < 1e-6);
        assert!((s.ahead_share(m, (0.0, -1.0), r, ARC_CONE) - 0.25).abs() < 1e-6);
        assert_eq!(s.ahead_share(m, (-1.0, 0.0), r, ARC_CONE), 0.0);
        assert_eq!(s.ahead_share((0.0, 300.0), (1.0, 0.0), r, ARC_CONE), 0.0);
    }
}
