//! The game's rules: `Rules` and the mould's core (`Core`, `CoreKind`).
//! Moved out of `larder_world.rs` unchanged (C9, 2026-11-14).

use super::*;

/// What the mould's core is, and what it does while a squad holds it
/// (core defence, PR 3, 2026-11-12; the shape is the tiers thread's, so
/// each tier can say its own through `Tier::core`). A mould with no tier
/// of its own gets `Core::of(&rules)`: headless, with `Rules::core_pull`.
///
/// **No king by default** (owner, 2026-11-12 20:21Z: "remove the king rule.
/// As long as the slime has food/crystal energy it can make walkers.
/// Headless."). Before, a squad that held the core clear for 5 s stopped
/// births on the whole map for good; in the 64-seed race census that was
/// the only way any plan crippled the mould (rush took it 34 times, strike
/// 12; farm, wall and fort reached the cap 64 of 64), so the best plan was
/// always to walk at the core (slime-enemy review,
/// `Reports/slime-enemy-review-2026-11-12.md`). `CoreKind::Fixed` stays
/// for a tier that wants one fatal weak spot. The pull stays: the mould
/// still closes over soldiers at its home, which is what kept random from
/// walking into the hub (below).
///
/// Why a pull: with craters on (#113) the random hand wiped the plain
/// mould on 11 of 32 race seeds (201-232; 5 of 32 without craters) and no
/// plan beat it after Holm. In the window (seed 204) its soldiers, sent
/// one at a time on Attack, walk into the hub in the first minute and
/// fire into the densest walkers, killing about 1,200 in 30 s, while the
/// holes around them don't refill and the body never comes for them;
/// farm and strike fight at the network's edge. With soldiers at the
/// core smelling like a lure the hub closes over them. Over both seed
/// blocks (race 5-36 and 201-232, 15-minute games, against the same code
/// at pull 0): random took the core on 5 of 64 games (18 without) and
/// wiped the mould on 5 (18 without); every plan beats random 29-3 or
/// better on each block, all under Holm (201-232 had none without); farm,
/// wall, fort and idle play the same within chance; strike, the planned
/// core attack, still takes it on 12 (13 without) and scores higher on
/// 45 of 64 (17 lower); and a rush that fails to take it loses its squad
/// on 8 of the 10 failures on 201-232.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Core {
    pub kind: CoreKind,
    /// Game seconds a squad must hold the core with no walker touching it
    /// before it falls.
    pub secs: f32,
    /// A soldier within twice `Rules::core_r` of the core lays this many
    /// times its own scent over `BuildRules::lure_r` (a lure's reach): the
    /// body is drawn onto a squad at its core through the scent it already
    /// follows, nothing drawn. 0 is none. A headless core pulls too (since
    /// headless became the default); the Sprawler sets 0.
    pub pull: f32,
}

/// How a core falls (`Core`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum CoreKind {
    /// Held clear for `Core::secs`, it falls for good: births stop.
    Fixed,
    /// No core: nothing to hold, so only a wipe ends the mould; births go
    /// on wherever a walker is fed. The default since 2026-11-12 20:21Z
    /// (`Core::of`); first the tiers thread's Sprawler. The Drifter's
    /// migrating core is to come: it needs to know where the body is on
    /// the GPU, which the GPU world can't read back cheaply yet.
    ///
    /// A third kind, `Regrow { starve_secs }`, was built and merged in
    /// PR #163 (the tiers thread's Trunk: the core falls, and grows back
    /// unless the whole body eats nothing for `starve_secs`), then taken
    /// out: the owner's no-king ruling (2026-11-12 20:21Z, "remove the
    /// king rule ... Headless") left no tier to use it. Its code is in
    /// #163's merge if a core comes back (`Reports/dead-ends.md`).
    Headless,
}

impl Core {
    /// The core of a mould with no tier of its own: headless, so taking
    /// its home stops nothing; it still pulls (`Core::pull`).
    pub fn of(r: &Rules) -> Core {
        Core { kind: CoreKind::Headless, secs: r.core_secs, pull: r.core_pull }
    }
}

/// Every number in the game layer: M3's (`larder::Rules`) where the rule
/// carried over, so a census can be read against M3's.
#[derive(Clone, Copy, Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Rules {
    /// Ticks a game second (M3: 15, an eighth of the dish's 120).
    pub tps: u32,
    /// Ticks a squad frame: the squad reads and acts this often.
    pub frame_ticks: u32,
    /// Dish cells a game second.
    pub speed: f32,
    /// How far a soldier sees and fires, dish cells.
    pub range: f32,
    /// What each `Range` gun card adds, as a fraction of `range`
    /// (`Game::gun_range`). 1 since 2026-11-14 15:40Z (the owner's notes:
    /// "2-4x distance or rate of fire"): one card 48 cells, two 72, three
    /// 96; 0.5 before (36, 48).
    pub range_card: f32,
    /// What each `Rate` gun card adds to how often a soldier fires: 1 is
    /// twice as often with one card, three times with two.
    pub rate_card: f32,
    /// Radius of a shot's strike, dish cells (at most `squad::R_MAX` fine).
    pub strike: f32,
    /// Game seconds between one soldier's shots.
    pub shot_every: f32,
    /// **Shots spread in time** (owner 2026-11-28: "All soldier in a squad
    /// shouldn't fire exactly in sync. It should be more spread out (in
    /// time)"): each wait between one soldier's shots is its gun's gap
    /// give or take this share of it, rolled whole ticks round the gap so
    /// the mean, and so the damage a second, stays the gun's; and a soldier
    /// that stood idle waits up to this share before its first shot, so an
    /// opening volley ripples down the line instead of landing on one
    /// step. 0 is the lockstep every squad fired in before.
    #[serde(default = "shot_spread_default")]
    pub shot_spread: f32,
    /// How fast a shot flies, dish cells a game second; 0 is the instant
    /// ray every shot was until 2026-11-13. Why (owner, 11-13 02:37Z):
    /// "Would it look better if the round was a moving bullet instead of a
    /// ray? I suspect it would", and yes to building it. A bullet is game
    /// state (`Game::bullets`), not a drawing: each frame it flies one leg,
    /// which the engines trace exactly as they traced a whole ray (stop at
    /// the first slime, strike there), so neither engine changed and the
    /// mould can grow into a bullet's path or leave it before it lands.
    pub bullet_speed: f32,
    /// What a split bullet makes (`Bullet::split`, the rounds' `split`
    /// card): `split_n` bullets fanned `split_fan` radians either side of
    /// the parent's heading, each `split_range` dish cells long with
    /// `split_r` of its strike radius. Pierce (`Bullet::pierce`) carries a
    /// bullet `pierce_gap` strike radii past its hit, so the next leg does
    /// not land in the same hole.
    pub split_n: u8,
    pub split_fan: f32,
    pub split_range: f32,
    pub split_r: f32,
    pub pierce_gap: f32,
    /// A seek card's catch: dish cells a card either side of the line
    /// where the bullet reaches its aim point and on its last leg
    /// (`Game::catches`; the owner picked homing in the shot trace,
    /// 2026-11-16 19:38Z). It hit 89.1% of shots on thin slime against
    /// 80.3% with no card (13 of 13 paired windows). The seek turn that
    /// steered bullets onto the slime ahead (`seek_turn` and its
    /// `seek_after`, `seek_r`, `seek_cone`, `seek_min`, `seek_gap`) was off
    /// from 11-16 for no gain (hits 89.4%, kills 543 against 554,
    /// `Reports/gun-seek-2026-11-16`) and deleted 11-17 (the technical
    /// lead's off-switch review; `Reports/dead-ends.md`).
    pub seek_catch: f32,
    /// **A seeking round flies on past the stand-off** (2026-11-22,
    /// Direction's call on exit test 5): a seek card's bullet flies this
    /// share of its aimed length further a card, so a shot that misses
    /// the near slime goes on and its last leg catches (`seek_catch`) a
    /// walker past where the squad stands off; the squad's range and
    /// stand-off are the gun's (`Game::gun_range`), unchanged. With the
    /// catch alone, the rifle on planet 1 already struck slime with 89% of
    /// its shots (92% with a Seek) and a lone Seek added 9 kills in the gun
    /// lab's arena; flying on, 94% and +283 (planet 2: +881).
    pub seek_reach: f32,
    /// Food a shot costs. 0 since 2026-11-12: the owner's playtest (04:13Z)
    /// ran the bank dry with soldiers left, who could then neither fight
    /// nor harvest past the mould ("energy required for shooting isn't
    /// fun"); a soldier's fire rate (`shot_every`) is the limit. Was 10
    /// (M3's), against 30 food a second a harvester takes.
    pub price: f32,
    pub hp: f32,
    /// Health a walker touching a soldier takes a game second: its bite,
    /// whatever the mould's walker count (`Rules::mass` does not shrink
    /// it). 2 since 2026-11-12 (the owner, 22:18Z, playing shape C: "I can
    /// walk my group of soliders into the thickest part of the slime and
    /// kill most of the slime and harvest the whole crystal without losing
    /// a single soldier"; 22:22Z: "walking directly into the enemy should
    /// be very deadly"). Was 1 x `mass`, 0.2 a walker at C's 25,000: 40
    /// soldiers walked into C's thickest part at 240 s lost none in 60 s
    /// on race seeds 1-4 (`examples/thickprobe.rs`); at 2 a walker they
    /// lose 26 to 35 of 40 (the report's *Thick slime*). A walker touches
    /// a soldier on about a third of its frames there (most 1-4 walkers,
    /// 20 or more on 1%), so a soldier on the edge lives and one in the
    /// middle dies in seconds. Buildings keep their own
    /// (`BuildRules::drain`). Today's 5,000-walker mould (shape A, mass 1)
    /// bites twice what it did.
    pub drain: f32,
    /// Health a soldier standing in fire loses a game second at full heat
    /// (x the heat on its cell, `UnitOut::heat`): the owner (11-14 19:18Z)
    /// "It should hurt the player too". 10 (Direction, 2026-11-20): ten
    /// seconds in the hottest fire kills, so it still hurts but a squad
    /// can fight beside its own fire. Was 25 (four seconds), and the
    /// strategy bot (jobs 14 and 14-b, Reports/strategy-bots-2026-11-19/pc/)
    /// found the planet 2 card's advice, Tinder and a Torch, ruinous: rush
    /// won 11 of 11 maps without fire cards and 2 with them (p .001), the
    /// squad burning, and stepping back out of hurt changed little (1 of
    /// 11); on planet 3 stepping back lost 253 soldiers against 1,033.
    pub fire_hurt: f32,
    /// **Trodden ground** (`Game::trample`, Direction's option A, 11-24):
    /// once a game second, the plants within `trample_r` dish cells of a
    /// soldier who holds its ground (stands within `trample_speed` dish
    /// cells of where it stood a second before) are trodden down to this, their
    /// kind kept: short plants, still on screen, that fire hardly catches
    /// in and burns cool on (its catch goes with the plants, its heat tops
    /// out at plants over `fire_full` 0.8, so 0.1 caps it at an eighth).
    /// Burning ground is not trodden out: walking into fire still burns.
    /// On the GPU world only (the 11-17 rule). Why: on planet 3 a blast's
    /// crater (Needle Blast; a falling star's until 11-24) lights the
    /// jungle and Tinder's brush, the fire runs in to a squad holding a
    /// crystal, and the squad burned (Tinder rush, map 3: 26 soldiers to 7
    /// in 15 s). 0 is off.
    pub trample_to: f32,
    /// 2.5 (Direction, 11-24): at 1.5, the first build's, the trodden
    /// disc sat mostly under the soldier's own sprite and hardly showed.
    pub trample_r: f32,
    pub trample_speed: f32,
    /// **Burns heal in stages** (the owner's card 2026-12-12 04:04Z, thread
    /// "Make flora a living ecosystem"): a burnt cell grows back as pioneer
    /// grass with
    /// flowers, then, once dense, takes back its old kind with this
    /// chance a plant step beside an unburnt cell of it (a thirtieth of
    /// it elsewhere), so brush and jungle creep back in from a burn's rim.
    /// 0.0074 is about 9 s a cell at 15 plant steps a second. 0 off: a
    /// burn grows back as what it was. GPU only (engine.wgsl `plant`).
    #[serde(default = "flora_regrow_default")]
    pub flora_regrow: f32,
    /// **Your own sleep gas** (2026-11-18, the owner's Noita rule: "Any
    /// single spell that is incredibly powerful is also really
    /// dangerous"): a soldier standing where the gas cloud is this many
    /// times the level that puts the slime to sleep (`KitRules::gas_sleep`)
    /// dozes: it does not fire until the cloud thins (it still walks, 11-19)
    /// (`Soldier::doze`, read by `World::clouds`). 0 is off. Fire on its
    /// own does not cast gas onto the squad (`RoundRules::gas_margin`).
    pub doze: f32,
    /// Walkers within this many dish cells touch a soldier.
    pub touch: f32,
    /// Elbow room: the least distance between two living soldiers'
    /// centres, in `touch` radii (0 is off). Closer pairs step apart each
    /// frame, at most a wading walk step, only onto standable ground
    /// (`Game::elbow_room`). Before it (main at 3d31dd3) a squad walked
    /// from the larder in one column at one speed and stood stacked: in
    /// the `volley` clip at 0:23, 7 of 9 soldiers sat within one drawn
    /// figure of each other and the window showed 2 (art review
    /// 2026-11-14, rule 6: every soldier countable at zoom 6). At 1.3 the
    /// window's figures (1.15 touch radii, shoulders 0.8 of that) still
    /// overlapped in a five-soldier knot at zoom 6; 1.6 shows each one.
    /// It goes with wider sunflower slots (`Game::slot`, 2.52 dish cells a
    /// ring at 1.6, 1.5 with elbow room off), so a squad at rest is not
    /// pushed off its slots. It spreads a squad's drain over more ground, so it is a
    /// census baseline break, not a balance call.
    pub elbow: f32,
    /// **Solid trunks** (the trees thread, 2026-12-04; the owner's card,
    /// 08:09Z: "I will give you a shot with A but I am concerned how
    /// soldiers will walk through a grove with solid trucks. If you can
    /// implement it and make it look natural, go for it"): no soldier's
    /// centre comes nearer a tree's trunk than this many dish cells
    /// (`Game::trunk_step`), and one walking at a trunk turns aside before
    /// it (`Game::dodge_trunks`), so a squad threads a grove. 0 is off.
    /// Trunks stand `levelgen::TRUNK_GAP` apart or more, so a soldier fits
    /// between any two.
    #[serde(default = "trunk_default")]
    pub trunk: f32,
    /// **A canopy hides the squad's scent** (the same card: "a squad under
    /// a canopy is harder for the slime to smell: groves become ambush
    /// spots"): a soldier under a leafy crown smells this share of its
    /// own (`Game::under_canopy`) and lays no prey trail. A burning or
    /// burnt tree hides nothing. 1 is off.
    #[serde(default = "canopy_default")]
    pub canopy: f32,
    /// Walk round a wall's corner, not across it (`downhill`, 2026-11-14,
    /// on): the step across was refused in `Game::walk`, so a soldier at a
    /// wall's end stood still for good (the owner's "stuck on the wall").
    /// Off is the old path, kept for the engine twins in mouldgpu: a walk
    /// rule plays the same on both engines, but it moves where the squad
    /// goes, and seed 3's chaos then parted the crater twin's moulds past
    /// its bound (951 GPU against 1049 CPU at 30 s).
    pub corners: bool,
    /// Cells of walking map built a step (`paths::MAP_POPS`, 2026-11-14:
    /// a fixed slice a step, so a 6x planet's new map no longer stalls one
    /// step). `usize::MAX` is the old pace, kept for the engine twins in
    /// mouldgpu: each goal's own map, built whole the step it is asked for.
    /// A walk rule plays the same on both engines, but waiting a step or
    /// two for a map moves where the squad goes, and seed 3's chaos then
    /// parted the twins' moulds past their bound (crater twin 1585 GPU
    /// against 1316 CPU at 25 s; core twin 1630 against 1467, and with
    /// whole maps a step late 1573 kills against 1279).
    pub map_pops: usize,
    /// Wading (the owner, 2026-11-12 14:42Z: "soldiers should be heavily
    /// slowed down if they try to run into the thick slime"): a soldier
    /// with this many walkers touching it walks at half speed, and slower
    /// as more press on it, speed / (1 + (touching / wade)²). A walker or
    /// two at a tendril barely slow it (2 touching: 90%); the middle of a
    /// body holds it to a fifth (12 touching, as a rush meets on race seeds
    /// 1-4, where touching runs 0 to 26). The read is the frame's touch
    /// count, the same on both engines, so the GPU needs nothing new. 0 is
    /// off. Every walker counts whole, at any `Rules::mass`, since
    /// 2026-11-13 (the owner, 15:55Z, of shape C: "why are they not way
    /// slowing down. I thought we implemented that"): counted at C's mass
    /// of 0.2 a walker, half speed took 30 touching, and a soldier with 26
    /// on it in C's body still walked at 57% (now 5%). The video the owner
    /// remembered working was the 5,000-walker mould, mass 1.
    pub wade: f32,
    /// A soldier's scent, as a share of a full pile's, laid on the agar
    /// within `smell_r` dish cells of it.
    pub smell: f32,
    pub smell_r: f32,
    /// Food a soldier takes from a crystal a game second, how much it can
    /// carry, and the charge one food is.
    pub harvest: f32,
    pub carry: f32,
    pub charge: f32,
    /// Defend fires on mould this near, dish cells.
    pub defend: f32,
    /// A soldier that reads its gun's whole reach (free fire, guarding,
    /// clearing a crystal) reads this near itself first, dish cells, and
    /// the whole reach only when no slime is this near (`Game::sight`).
    /// 0: always the whole reach, the way before 11-22. 12: about the
    /// screen's half-height round the squad at zoom 12, so free fire goes
    /// to the slime the player can see before a thicker clump off screen
    /// (filmed 11-22: at zoom 12 the rifle's 24-cell reach is about 550
    /// px, and a free squad fired up off the screen at nothing visible
    /// while walkers stood near it). It follows the 11-18 Defend fix,
    /// where a defending squad read only 7.5 cells for the same reason.
    pub near_first: f32,
    /// A Guard order's zone round a plain spot, dish cells (a crystal's or
    /// a building's is its own edge plus `GUARD_RIM`): slime in it is shot
    /// whatever the stance but hold fire (`Game::guard_zone`, owner
    /// 2026-11-15 19:51Z). About the defend reach, so a guard on open
    /// ground covers the ground it stands round.
    pub guard_r: f32,
    /// Walkers the aimed 4 x 4 block must hold before a soldier fires at
    /// it. 1 (any): on rush seed 2 over 200 s, 1 wasted 1 shot of 200 and
    /// killed 1,600 walkers, 2 killed 1,486 and 4 killed 1,452, once the
    /// sight check stopped shots into rock (before it, 104 of 200 shots
    /// hit nothing at 1 and 2 of 199 at 4). Whole walkers, not by mass:
    /// at 1 it is presence, the same at any mass.
    pub aim_min: u32,
    /// Walkers in reach, per living member, a squad on attack-move must
    /// see before it stands to fight (`Game::fight_turn`); fewer, and it
    /// walks on, shooting them as it goes. At least `FIGHT_LEAST`. 0: the
    /// old way, where any soldier with one walker in reach stood still.
    /// The owner, 2026-11-19 16:55Z: "when one single walker gets in the
    /// range of one soldier the whole squad stops ... one walker is too
    /// few to stop everyone. Think about a smarter attack move".
    pub fight_hold: f32,
    pub core_r: f32,
    pub core_secs: f32,
    /// The core's pull (`Core::pull` for a mould with no tier of its own):
    /// a soldier within twice `core_r` of the core smells like a lure,
    /// this many times its own scent over `BuildRules::lure_r`, so the
    /// body comes for a squad at its core. 0 is off. 8, a lure's own
    /// strength (`BuildRules::lure_smell`), since 2026-11-12: on seeds
    /// 201-208 pull 4 still let random take the core on 2 and pull 16 cut
    /// strike's takes to 2 of 8, where 8 left random none and strike its
    /// 3. See `Core` for the census.
    pub core_pull: f32,
    /// The cap, game seconds (owner, 04:04Z: 15 minutes). In a run it is
    /// no countdown since 2026-11-20 (owner, 14:10Z: "there should not be a
    /// countdown clock"): only a stalemate reaches it (`run::limit`).
    pub cap: f32,
    /// The speed star's time, game seconds: a goal met before it earns a
    /// star (`campaign::Tracker`). 0 is the missions' old rule, four fifths
    /// of the cap (`campaign::two_stars`). A run sets it by planet
    /// (`run::par`) and the clock counts up to it (owner, 2026-11-20 14:10Z:
    /// "a count up clock and stars ... for being under a certain time").
    pub par: f32,
    pub start_bank: f32,
    pub squad: usize,
    pub soldier_cost: f32,
    /// **The soldier's price climbs with the living army** (2026-11-22, the
    /// thread "Make the run harder after full-game win"; the owner, 08:52Z:
    /// "scale it up. You decide what is best"; Direction's lever, the 11-20
    /// balance review's first finding, the army snowball). Over
    /// `soldier_from` soldiers alive each one costs `soldier_step` share
    /// more of the base price (`Game::reprice`): with 30 and 40, 400 up to
    /// 30 alive, 2x at 70, 2.5x at 90. It bites on the army's size at any
    /// time, not on an early push (not the D7 rush brake). 0 `soldier_step`
    /// is off (the default; a run sets it from planet 2, `run::Run::rules`).
    pub soldier_from: f32,
    pub soldier_step: f32,
    /// **Scavenging** (2026-12-10, Squad and arsenal; the roadmap's "Hard
    /// economy trap"): food each walker your soldiers kill pays while the
    /// bank is under a soldier's price (`Game::scavenge_pay`), never past
    /// that price. Once a Hard planet's pumps fell the bank could sit under
    /// 400 with no income for minutes (the bot thread's hard1 games: step 5
    /// seed 5 at 163 from 150 s to its loss at 372 s; seed 3 at 360 with 13
    /// soldiers). A squad that still fights can always earn its next
    /// soldier. Booked as kills (`Got::KillBox`). 0 is off (the default
    /// here; a run sets it, `run::SCAVENGE`).
    #[serde(default)]
    pub scavenge: f32,
    /// **A bought soldier's training time**, game seconds (owner,
    /// 2026-11-28 17:07Z: "recruiting new soldiers should have a build
    /// time. Let's start with 6 seconds per soldier. Of course you can
    /// queue multiple at once"). Buying pays at once and the commanded
    /// squad trains the soldier (`Game::training`): one at a time in a
    /// squad, every squad at once, each joining the squad that trained it.
    /// 0 is off: a bought
    /// soldier joins at once (the default here, for the tests and the old
    /// modes; a run sets it, `run::RECRUIT_TIME`).
    #[serde(default)]
    pub recruit_time: f32,
    /// **How squads training at once share the speed** (owner, 2026-11-28
    /// 22:46-22:48Z: independent queues are gameable by splitting, but
    /// "maybe splitting is a little faster but not enough that it is worth
    /// cheating ... always in parallel, just the speed is adjusted"): with
    /// `n` squads training each goes at `n^-recruit_share` of the speed, so
    /// the army's total is `n^(1 - share)`: at 0.8, 2 squads 1.15x, 4 squads
    /// 1.32x, 8 squads 1.52x. 1 is a fair split (no gain), 0 independent.
    #[serde(default = "recruit_share_default")]
    pub recruit_share: f32,
    /// The most soldiers alive at once. 400 since 2026-12-02 (owner's card
    /// in the thread "Raise the soldier cap past 200": "Smooth 400 first,
    /// then raise"; on the GTX 1070 at 4K a frame with 400 costs about 1 ms
    /// more than with 200 once the marks skip covered pixels, `under` in
    /// view.wgsl). 200 from 2026-11-16 (owner, after the soldier-cap
    /// thread's measures: "Flat 200, the realistic max", "I want to test
    /// the max"); 40 before, the M2 design number. The
    /// window's soldiers' turn costs about 0.01 ms a soldier a step on a
    /// planet-1 map and 0.03 ms on a 6x planet (cloud CPU,
    /// `examples/soldiercap.rs`; `Reports/soldier-cap-2026-11-16.md`).
    /// Held under `squad::UNITS_MAX` less the home and every building.
    pub max_squad: usize,
    /// Food a dish cell of wall costs, and its width in dish cells.
    pub wall_cost: f32,
    pub wall_width: f32,
    /// A placed wall's cell health (`Game::wall_full`), and the share of
    /// it each upgrade adds: level `l` holds `wall_hp * (1 + wall_harden *
    /// (l - 1))` a cell. Since 2026-11-28 (the owner's card "Both" and
    /// 06:07Z: walls "should not actually get thicker when upgrading, they
    /// get stronger (more health per cell). I just layer the walls in play
    /// to thicken") an upgrade hardens the wall in place; from 11-16 it
    /// added a band of cells on the home side (Thicken). 400 and 1 here,
    /// the world's old cell health; a run sets `wall_hp` by planet
    /// (`run::WALL_HP`), a quarter of that on planet 1 and less deeper.
    pub wall_hp: f32,
    pub wall_harden: f32,
    /// **Walls cost the slime steps** (`wall_ways.rs`, the owner's card
    /// 2026-12-01 18:10Z): a cell of the player's wall is worth this many
    /// fine cells of walking to a raid's way and a lure's at a plain
    /// wall's health, more as hardened, so the slime goes by a gap when its
    /// detour is shorter and otherwise bites through the wall's cheapest
    /// stretch. 0 (the planets', bar the Experiments row `walls_cost`):
    /// walls are rock to its ways. The endless mode sets 80
    /// (`run::ENDLESS_WALL_WALK`).
    pub wall_walk: f32,
    /// Set slime blocks soldiers (E2b, the owner's 01:13Z "Both"): a fine
    /// cell with this many set walkers or more in its 3 x 3 is no ground to
    /// soldiers' feet until the count falls under half of it
    /// (`Game::bulwark`). 0 off; 5 on the Trunk's planet since 2026-11-17
    /// (`run::does_to_you`), where slime sets. The trapping alternative
    /// (`set_hold`: bulwark cells stayed ground and held a soldier to a
    /// share of its speed) was the other side of this A/B and was deleted
    /// the same day (`Reports/dead-ends.md`).
    pub set_block: f32,
    /// **The fort** (2026-11-18, the Enemy lane; `bulwark.rs`'s
    /// `time_fort`): the slime walls each crystal it holds. The game marks
    /// a ring this many dish cells thick round the crystal, with gates,
    /// and slime on the ring sets with no shot needed (`World::set_fort`),
    /// so `set_block` makes it a wall. 0 off; 3 on the Trunk's planet
    /// (`run::does_to_you`); `set=fort=N`. GPU engine only.
    pub fort: f32,
    /// The larder smells of the bank, `hoard` times a full pile per 10,000
    /// food (M2), and walkers touching it take `steal` food a game second.
    pub hoard: f32,
    pub steal: f32,
    /// A carrier whose crystal has run dry (the frame gave under half its
    /// ask and the whole crystal holds less than one frame's ask) walks
    /// home with what it has, banks it and holds there (`Soldier::dry`). On:
    /// under score v2 (`Game::score`) farm and wall are even with it off
    /// (2026-11-12). Under W2b's score it cost farm 10 of 10 (WM1), because
    /// that score counted a crystal with crumbs left as held.
    pub home_dry: bool,
    /// Turrets, lures, pumps and walls (`buildings`).
    pub build: BuildRules,
    /// **Larder overrun** (campaign thread, the owner's pick 2026-11-12
    /// 04:44Z): the round is lost (`End::Overrun`) once the mould has held
    /// the larder (a walker within its 3 dish cells) with the bank under 1
    /// food for this many game seconds straight. 0 is off. **20 s by
    /// default since PR 4** (the economy; integration, 11-12 17:10Z: the
    /// owner ruled on 11-11 that an idle player should lose, and idle
    /// survived 46 of 48 games): a mould at the larder eats the bank dry
    /// and then takes the round. (It was paired with the rations, removed
    /// 2026-11-14, which also emptied an idle squad's bank.) Before PR
    /// 4 a campaign mission turned it on.
    pub overrun: f32,
    /// **Reserve recruit** (the same pick): while fewer than 2 soldiers live
    /// and the bank can't buy one, the larder makes a free soldier after
    /// each this many game seconds of it, unless the mould holds the larder.
    /// With it on, a wiped squad is no loss while a recruit can still come.
    /// 0, the default, is off.
    pub reserve: f32,
    /// **The last soldier's death ends the round**, however much food is
    /// in the bank and whatever the reserve would send (1 on, 0 off, the
    /// default). A run turns it on (`Run::rules`): the owner reached planet
    /// 2, lost every soldier and saw them come back (2026-11-18 15:56Z:
    /// "you should lose if all your soliders die"). Free play, missions and
    /// the censuses keep the old rule, where a bank that can buy a soldier,
    /// or a recruit that can come, keeps the round going.
    pub wipe_ends: f32,
    // Rations and hunger (`ration`, `hunger`; PR 4, the economy: food a
    // second each soldier ate from the bank, and hit points lost when it
    // couldn't pay) were removed on 2026-11-14 after being off by default
    // since 01:49Z (owner: "I don't know when it was decided that I have to
    // keep my solider fed or they die, but that is bad"; 04:53Z: "There
    // should be no maintenance costs in this game"). Food buys soldiers,
    // walls, buildings and heals; nothing costs food to keep.
    // `Reports/dead-ends.md` has the numbers.
    /// A carrier back from a dry crystal with nothing queued walks on to
    /// the nearest crystal with charge left (`Game::seek`), the mould's
    /// home excepted, rather than holding at the larder (owner, 11-12
    /// 04:22Z: better orders for harvesting). Only to a safe crystal
    /// (`Game::seek`). On, for the window and the census alike (one game):
    /// on seeds 5-20 the gate holds, farm 10 higher and 5 lower than with
    /// it off (p 0.30), wall 4 and 11 (p 0.12). The first version (nearest
    /// to the soldier, any crystal) cost wall 14 of 16 (p 0.004) and was
    /// replaced (`Reports/dead-ends.md`).
    pub seek: bool,
    /// **The hole under fire**: game seconds of crater (`squad::Frame::
    /// crater`, the squad toolkit's scorch field) each hit lays on its
    /// strike's cells, so sustained fire carves a hole the mould can't
    /// re-knit until the fire stops (owner, 11-12 04:39Z). 0 is off. A
    /// walker standing in a crater still stops a shot (`squad::shots`).
    /// 10: on the race world (seeds 1-8), four soldiers firing for 20 s
    /// left a median hole of 60 dish cells against 29 with none (8 of 8
    /// larger), hits landed 5.3 dish cells out instead of 3.8, kills rose
    /// from 163 to 741, and 79% of the hole was left 5 s after the last
    /// shot; 1 and 3 s gave +2 and +5, 30 s less (kills halve once the
    /// near rim is empty). A strike (the toolkit's `scorch_keep` 0.1,
    /// `scorch_full` 30) bites at full strength until the last second.
    /// Gate (race 5-36, the Fork and the Rim 5-20): farm, wall, fort and
    /// strike beat idle 32-0 and random 24-8 or better, all under Holm;
    /// strike no longer beats farm (20-12, p 0.22; 28-4 without craters).
    /// Before the walker stop, shots flew over walkers in the holes and
    /// the rush hand's squad was wiped on 22 of 32 seeds (9 with it, 7
    /// without craters). Random wiped the mould on 7 of 32 race seeds
    /// against 2 without craters (5-0 by seed, p 0.06). Why a crater and
    /// not a flee: the mould turning from gunfire made a bigger hole but
    /// let random hold the core (`Reports/dead-ends.md`); the crater
    /// changes only the struck cells.
    ///
    /// **4.5 s since 2026-11-12, the owner's pick** (17:29Z: "Can we do
    /// 4.5 s? I am thinking between the 3 and 6"), after clips of the
    /// cone crater (PR 3b) with the squad firing into the thick ring on
    /// the core crystal (`larder-world hand=volley`): at 10 s the hole
    /// was still pocked 4 s after the fire stopped (15:18Z: "3 fills in
    /// too slow still", said of a flat-crater clip), at 3 s it closed in
    /// about 2 s, at 1 s it looked like none. Set on the clips and the
    /// tests, with no census (the owner's 17:26Z testing rule: a census
    /// is not a gate for a look). Any time works, not just whole seconds:
    /// the countdown is in fine steps (`World::fine_steps` a tick).
    ///
    /// **2 s since 2026-11-14, the owner's pick** (card, 01:05Z: "Shorter
    /// craters, 2 s"), after playing shape C (11-12 22:18Z: "The craters
    /// last too long"). The card's other choices were a crater that keeps
    /// half the trail under it (`scorch_keep` 0.5, so thick mould closes
    /// it soonest) and keeping 4.5 s. Two seconds answers "too long"
    /// directly, and since aims see their slime (#198) a squad by a wall
    /// fires about four times as often, so a hole under steady fire is
    /// renewed before it closes. On shape C (the Fork, seed 1, three
    /// hands) a hit's hole is back to 80% of its body in a median 0.5 to
    /// 0.9 s, against 1.3 to 3.9 s at 4.5 s, and a shot kills 2-6% fewer
    /// (`Reports/larder-crater-2s-2026-11-14.md`). Set from the card
    /// with smoke checks, no census (the 17:26Z testing rule).
    pub crater: f32,
    /// How far into the slime a shot's blast is centred, in strike radii
    /// (`squad::Frame::sink`): on along the shot's line from the first
    /// slime it meets, to the last slime within this many radii. 1 since
    /// 2026-11-12: the owner, playing shape D (22:06Z), found a squad
    /// standing off a large mass "barely seems to do damage, but if I move
    /// them into the mold, they destroy it easily", and said "Yes" (23:14Z)
    /// to centring the blast inside the slime. A blast centred on the
    /// body's edge spent about half its disc on open ground. 0 is the edge
    /// hit as before (`sink=0` on the window and the example). On shape C
    /// a squad standing still on free fire went from 12.6 kills a shot to
    /// 20.3, walking in from 42.0 to 47.9
    /// (`Reports/larder-shot-sink-2026-11-12.md`). Named sink, not bite
    /// (its first name): the mould's bite is its damage to soldiers
    /// (`drain`).
    pub sink: f32,
    /// **The spray** (gun look, 2026-11-15, the owner 08:30Z: "The gun
    /// graphics need work. They should really be one of the draws of the
    /// game. They need to be really satisfying."): every walker a shot
    /// kills flies out of the hit as a droplet, back toward the shooter,
    /// for up to `spray_secs`, the furthest `spray_reach` cells, slowing to
    /// a stop, and dies where it lands (`squad::Frame::spray`). Noita's
    /// splash, the world's own matter in flight: each hit visibly blows
    /// slime out of the body, with nothing drawn on the slime (the owner's
    /// 11-12 ruling against stamps), and the kills are as without it. 0
    /// seconds: none (`spray=0` in the window). (A first version threw the
    /// living mould past the strike and let it live: 22% fewer kills by 30
    /// s, 1 to 29 walkers in the air, too few to see; `Reports/dead-ends.md`.)
    /// 0.3 s and 5 cells until the bold spray (11-15: the owner saw no
    /// difference between all of a hit's kills flying and a quarter); now
    /// 0.45 s and 7, drawn hot in their own layer (`view.wgsl`).
    pub spray_secs: f32,
    pub spray_reach: f32,
    /// The share of a shot's kills that spray (`squad::Frame::spray_share`;
    /// `spray_share=` in the window): 1 throws every kill. Asked of the
    /// owner as a blind A/B (the whole-game review, 11-15, wanted a few
    /// walkers a hit), so a choice, not a measured default.
    pub spray_share: f32,
    /// The controlled squad's edge (`squads`, owner 2026-11-14 04:08Z:
    /// "whoever you are actively controlling is stronger"; 04:18Z: faster
    /// fire and harder hits, seen in the bullets and the holes).
    pub lead: super::LeadRules,
    /// Formations in a fight (`formfight.rs`, 2026-12-03): line of
    /// fire and shoulder to shoulder, on in squad mode (Scott 12-10).
    #[serde(default)]
    pub form: super::FormRules,
    /// The squad mode (`squads`, owner 2026-11-14 04:49Z: "a separate
    /// mode for right now. Not erase the other game"): formations by
    /// squad, the controlled squad's edge and bought
    /// soldiers joining it. Off, the game plays as before (squad commands
    /// still apply, but nothing sends them).
    pub squads: bool,
    /// Squads funnel through places narrower than their formation (on;
    /// `funnel`, owner 2026-11-15). Off, the formation's places that fall
    /// in rock all go to the anchor, as before.
    pub funnel: bool,
    /// A moving squad squeezes its spread to the ground's width (on;
    /// `Squad::squeeze`, formations thread 2026-11-28, owner 06:12Z: "on
    /// some when i tell them to move they get all disorganized"): it
    /// narrows where the ground narrows and opens up again past it, and
    /// funnels into a column only where even its tightest blob does not
    /// fit. Off (`set=squeeze=0`), a spread squad funnels wherever its
    /// full spread does not fit, as before: a wide blob of 40 walked 99%
    /// of a planet 1 or 8 walk as a column.
    #[serde(default = "super::yes")]
    pub squeeze: bool,
    /// A funnelling squad's anchor goes at this share of a soldier's speed
    /// (`squads::PACE`, 0.75, otherwise). 1 since 2026-12-12 (owner 06:12Z
    /// on the caves, "soldiers getting in the way of eachother"): most cave
    /// passages are one or two soldiers wide, and the file walked at its
    /// head's 3/4 pace (`cave_tests`; `set=column_pace=0.75` for before).
    #[serde(default = "column_pace_default")]
    pub column_pace: f32,
    /// Which way a steered squad's formation faces (owner 2026-12-03
    /// 22:05Z, of three ways offered on a card: "I would like to test out
    /// all three of your options to compare"; the Experiments row
    /// `steer_face`). `STEER_FACE_AIM` (1, the default): where its guns
    /// face (`Squad::face`, the cursor for the commanded squad), wheeling
    /// round at `FACE_TURN` with a dead band of `FACE_DEAD`, so it does
    /// not reshuffle as the mouse moves (it did before 2026-11-23, when a
    /// line turned with the cursor at once). `STEER_FACE_WALK` (2): the
    /// way it is steered, and back to the facing it had once let go.
    /// `STEER_FACE_FIXED` (0): steering never turns it (owner 2026-11-28
    /// 17:07Z), only a drag or a send.
    #[serde(default = "super::steer_face_aim")]
    pub steer_face: u8,
    /// Soldiers in the squad mode walk with a velocity (on; `steer`,
    /// squad movement rework 2026-11-16, owner: "It is still clunky
    /// overall"): they speed up and slow down, walk in step with their
    /// squad, follow the squad's way past rock and keep their elbow room
    /// by steering (`Game::steer_all`). Off is the walk before it: full
    /// speed straight at the place each step, shoved apart after.
    pub steer: bool,
    /// A squad on a plain move walks round fire where there is a way round
    /// (`fireway.rs`, pathfinding thread 2026-11-21, Direction's call); a
    /// squad standing to fight in fire is left as it is. Off walks straight
    /// through, as before (`set=fireway=0`).
    pub fireway: bool,
    /// The larder (on). Off (the squad mode, owner 2026-11-14 04:18Z: "get
    /// rid of the whole larder system"), a crystal is *drained* or
    /// *guarded* (owner's card 04:27Z): a soldier harvesting it banks the
    /// charge as it takes it, nothing carried, until it runs dry for both
    /// sides; and a crystal with soldiers standing by it and no walker on
    /// it is guarded, paying `guard` into the bank without being used up
    /// (owner 04:28Z: "guarding has to be more valuable in the long run").
    /// No larder to rob or smell; bought soldiers start by the squad.
    pub larder: bool,
    /// Game seconds a guarded crystal takes to pay what draining it whole
    /// would, and it goes on paying: past that, guarding is worth more.
    pub guard: f32,
    /// Whether a guarded crystal pays `guard` into the bank (`guard_pay`).
    /// Off since 2026-12-05 (owner 06:46Z, on the Food panel's "Other":
    /// "I didn't even know that about the guarding and there is no
    /// indicator, I wasn't even trying. We should get rid of that for
    /// now"): standing by a crystal still holds it (the fast heal, the
    /// slime's ceiling) but pays nothing. The Experiments row `guard_pay`
    /// turns it back on.
    #[serde(default)]
    pub guard_pays: bool,
    /// Walkers on a crystal (whole) that stop its guard paying: shape C
    /// lays a thin film nearly everywhere, so with 0 no crystal paid on
    /// the Fork.
    pub guard_walkers: u32,
    /// With no larder, the share of `harvest` a soldier drains by hand
    /// (owner, 2026-11-15: "I just run to the biggest Crystal harvest the
    /// whole thing and I have a full squad of 40 within the first 30
    /// seconds"; pumps are the main income now, `BuildRules::pump_share`).
    /// 1 was the old rule: a starting squad of four draining 120 food a
    /// second. With the larder, carrying is its own brake and this is
    /// not read.
    pub hand: f32,
    /// Healing (owner 2026-11-14 15:06Z: "Units should be able to heal but
    /// it cost energy, and requires units to be idle for bit, maybe only
    /// near a captured crystal"): `Game::heal`.
    pub heal: super::HealRules,
    /// What the planet's height does to the squad (`hills.rs`, owner's
    /// card 2026-12-04 07:00Z): slower uphill, farther reach from high
    /// ground. Keys `hill_climb`, `hill_descend`, `hill_sight`, ...; 0
    /// turns one off.
    #[serde(default)]
    pub hill: super::HillRules,
    /// The squads' energy shields (`shields.rs`, 12-03): the shop's level
    /// and the bubble's clocks.
    #[serde(default)]
    pub shield: super::ShieldRules,
    /// Aim spread, dish cells at the target: each shot's line turns by a
    /// uniform angle that moves its aim up to this far to either side of
    /// the target. 0 aims dead on and draws no random number. The default
    /// is the rifle's `guns::RIFLE_SPREAD` since 11-15 (owner 08:10Z: a
    /// small base spread, so bullet cards' spread shows on it); until
    /// then 0, so games stayed as they were. A look switch for the owner's
    /// A/B (game designer, 11-12): a fixed-radius strike repeated on one
    /// target reads as a round stamp; a smaller strike scattered over a
    /// wider patch at the same kills a second may read as gunfire.
    pub spread: f32,
    /// Soldiers walk round a crystal with charge left, not over it (owner,
    /// 11-12 14:43Z: "shouldn't be able to stand on top of the crystal"):
    /// they harvest from its rim, bank at the rim of a larder that sits on
    /// one, and a goal inside one moves to its rim (`Game::standable`,
    /// `Game::rim`). Shots still fly over crystals.
    pub crystal_solid: bool,
    /// How much one walker counts in a fight: a walker touching a building
    /// or the larder does `mass` times `BuildRules::drain` (or `steal`).
    /// Not a soldier's: a walker's bite (`drain`) is whole at any count
    /// since 2026-11-12, when shape C's 0.2 a walker let 40 soldiers stand
    /// in its thickest part and lose none, and its hold on a soldier's
    /// legs (`wade`) since 2026-11-13.
    /// 1 (the default) is today's 5,000-walker mould. A denser mould is
    /// the same body cut into more, smaller walkers, so it plays at
    /// 5,000 / its walkers at scale 2 (`Rules::mass_for`); without that the 25,000-walker
    /// sheet, mesh and trunk shapes wiped an idle squad on the Fork in
    /// 0:47 to 1:56 (`Reports/slime-questions-2026-11-12/`), which is the
    /// walker count, not the shape. Shots are unchanged: a crater kills
    /// the walkers in its cells, so a denser body already loses more to
    /// each one. Agreed with the Larder thread (11-12, reference density
    /// over density); first set by the owner's shape playtest (20:21Z).
    pub mass: f32,
    /// The broken mould (owner, 2026-11-12 22:06-22:07Z, playing shape D:
    /// "after killing almost all the mold, having the kill the few random
    /// stragglers spread across the map to win is annoying"; "There are
    /// still clearly lone walkers moving around"): once the mould falls
    /// under `broken` times its peak walkers, its upkeep is `broken_starve`
    /// times (`World::set_upkeep`), so its stragglers off food starve in a
    /// second or two, while any on a crystal still eat and can breed it
    /// back over the line, which gives the upkeep back. 0 is off. Why not a
    /// lone walker's own upkeep (`BigParams::lone_upkeep`): at 25,000
    /// walkers only about 1% are alone at any time, 3 and 10 times did not
    /// lower that, and 10 cost the spread (15.5 crystals at 180 s against
    /// 19.5, 4 of 4 seeds; `examples/loneprobe.rs`).
    pub broken: f32,
    pub broken_starve: f32,
    /// **A scared piece's reach follows the guns** (2026-11-14, the game
    /// designer's review of #249). A cut-off walker charges a unit within
    /// `BigParams::panic_r` dish cells; the game keeps that at the gun's
    /// `range` plus this many dish cells, once a game second, so range
    /// cards move it too. Why: the rule was built with the reach 5 cells
    /// past a gun's 15 (20); at the range of 24 (#249) soldiers firing from
    /// 21-24 cells sat outside the trigger and shot a cut piece down with
    /// no risk, so the last stand stopped being a threat. 5 keeps the
    /// first rule's margin (29 at range 24). Negative leaves the world's
    /// own `panic_r` (a test or a probe that sets it).
    pub panic_margin: f32,
    /// **A cornered slime lunges** (2026-11-20, the balance thread, the
    /// brief "Keeping a big squad under threat", option B): once the slime
    /// falls under `late_at` of its peak (0 off), for the rest of the
    /// planet its surges reach `late_margin` dish cells past the guns (if
    /// that is more than `panic_margin`) and lunge at `late_haste` (if
    /// faster than the world's `surge_haste`). Why: in the owner's 19 play
    /// logs the slime killed 1 to 1.6 soldiers a minute at every army
    /// size, so a 41+ army lost 2.4% of itself a minute; the one rule that
    /// took a big army apart was the Swarmer's lunge (`panic_margin` 25,
    /// `surge_haste` 3: 32 soldiers in 30 s on his 11-19 planet 4). The
    /// slime's size is not touched (the owner, 11-20 14:10Z: no slime that
    /// grows with the army); only how far and fast what is left charges.
    pub late_at: f32,
    /// **Only the squad's cut corners it** (`late_cut`, 2026-12-29, the
    /// Slime fights lane; 1 on, 0 the raw size as before): the slime's
    /// share for `late_at` is max(size / peak, 1 - killed / peak), as the
    /// cornered front's (`front::corner_share`), so a slime that shrinks
    /// on its own is not cornered. The Sporer (steps 7-8) spends most of
    /// its body on fruit and spores in its first half-minute (step 8 seed
    /// 4: 71,000 walkers at 0:10, 23,000 at 0:30), so it was "cornered"
    /// from then on, lunging from 10 cells farther at the late haste all
    /// planet (Engine, 12-27: step 7 38 of 38 deaths under it).
    #[serde(default)]
    pub late_cut: f32,
    pub late_margin: f32,
    pub late_haste: f32,
    /// **The slime's size follows the crystal it holds** (2026-11-21, the
    /// thread "Make the slime a more interesting enemy"; the owner's pick
    /// "1", 06:34Z, after his 06:30Z ruling that only the squad empties a
    /// crystal). Once a game second (`Game::time_ceiling`) the slime's
    /// ceiling is the charge left in the crystals it holds (walkers on a
    /// tenth of their cells, smoothed) times its walkers a unit of held
    /// charge at landing, at least `ceiling` walkers a held cell; never
    /// over `ceiling_roof` times its landing walkers (or its slots). Over it no walker is born and its upkeep rises, to
    /// `ceiling_upkeep` times 20% over, so a slime that loses a crystal
    /// shrinks to what the rest holds. 0 is off (`ceiling.rs`).
    ///
    /// `ceiling_grow`: the room a slime has over its landing on the
    /// crystals it landed on (the held-charge ceiling times this), so it
    /// regrows after the squad's first cuts (2026-11-22, the thread "Set
    /// difficulty between last two playtests": at 1 it never grew past
    /// its landing and his planets fell in 4:40 to 8:19; before the
    /// ceiling it refilled its slots, twice its landing, and planets took
    /// 11 to 21 minutes; he asked for in between).
    pub ceiling: f32,
    pub ceiling_grow: f32,
    pub ceiling_roof: f32,
    pub ceiling_upkeep: f32,
    /// **Cuts stick** (2026-11-29, the owner's card "Both: cuts stick, max
    /// to 3x"): under its ceiling the slime grows at most this share of
    /// its walkers a second (`Game::time_ceiling` sets the engine's birth
    /// cap that far over it), so a cut comes back at a steady pace and a
    /// deep one takes minutes. 0 off.
    ///
    /// Why: at its ceiling its walkers keep eating, and each bank of
    /// energy buds the moment a cut opens room, so 25% came back in 2 to
    /// 35 s on planets 1 to 4 and 50% in 37 s to 2:35 (run seed 1, the
    /// squad holding fire; `Reports/slime-regrowth-2026-11-29/`). The
    /// owner, 11-29: "I don't get the satisfaction of a tough battle if
    /// they recover quickly." Rejected: capping each walker's energy at
    /// the ceiling (the card's wording): a newborn's 0.4 is the cap that
    /// stops a cut refilling at once (one at `birth_at` still lets every
    /// survivor bud once), and the fed swell (`view.wgsl`, `FED_E` 0 to 2)
    /// draws that energy, so a slime at its most would look starved.
    #[serde(default = "ceiling_pace_default")]
    pub ceiling_pace: f32,
    /// **Each crystal grows it** (2026-11-30, the owner's card "Should
    /// every crystal the slime takes make it bigger?": "Each crystal grows
    /// it"): the share of the planet's crystal charge (as it landed) that
    /// fills the slime's roof (`ceiling_roof` times its landing walkers).
    /// The ceiling is the charge it holds times roof / (this x all the
    /// charge), at least its landing walkers on the crystals it landed on;
    /// `ceiling_grow` is not used. 0 keeps the rule before it (the held
    /// charge's landing density times `ceiling_grow`).
    ///
    /// Why: on his planet 2 three big crystals filled its 3x roof, so the
    /// other eleven gave it no reason to grow and taking or guarding them
    /// changed nothing you could see (`Reports/slime-behaviour-plan-2026-11-30/`).
    /// Turned down on the card: the roof at half the charge, and the rule
    /// as it was.
    #[serde(default)]
    pub ceiling_share: f32,
    /// **A crystal the slime took stays its own until the squad comes for
    /// it** (2026-12-01, the owner's "yes" to fixing the slime's size limit
    /// collapsing when it loses its home crystal): with no soldier
    /// guarding it (none within gun range of its rim, no building on it), a
    /// crystal the slime holds is kept while this many of its cells are
    /// covered (smoothed), however thin the slime has spread over it; once
    /// the squad has guarded it `ceiling::CEILING_GUARD_HOLD` (5) seconds in
    /// a row it is let go under `ceiling::CEILING_LET_GO` (5%) as before.
    /// Crystals never run out from the slime's own eating (11-21), and only
    /// the squad takes them (11-30 19:35Z: "given time (and no solider
    /// pressure) every slime should eventually take all the crystals and
    /// grow to max size"). 0 keeps the rule before it (a share of the
    /// slime, `ceiling::CEILING_LET_GO_SLIME`).
    ///
    /// Why: on run 1796057733's planet 2 (a Sprawler, hard pip, no soldier
    /// near) the slime spread off its 939-cell home crystal as it probed,
    /// from 746 covered cells at 0:15 to 62 at 1:00, and a dip under the 47
    /// that 5% keeps let it go at 1:17; at 5 to 7% cover it never met the
    /// 10% that takes it back. Its ceiling fell from 52,927 to 31,588,
    /// under its 33,250 walkers, so births stopped and upkeep rose x1.53;
    /// it fell to 18,600 to 22,200 by 3:00, and at 10:00 five draws had
    /// 47 (starved out), 25,200, 25,900, 30,100 and 33,100 walkers. With
    /// this rule two of those draws had 34,400 and 52,400, holding 9
    /// crystals, upkeep never raised.
    #[serde(default = "ceiling_keep_default")]
    pub ceiling_keep: f32,
    /// **The run planet food first sets the slime's size on** (2026-12-04,
    /// the owner's "slime size rules go to experiment tab", after his
    /// playtest where planet 1's slime regrew what he killed): before it,
    /// a run planet keeps the counted ceiling, as `spring_auto` 0 does
    /// everywhere (`Game::time_ceiling`). 0, food on every planet (the
    /// default). The Experiments row `counted_ceiling`'s "food from planet
    /// 3" sets 3.
    #[serde(default)]
    pub spring_from: f32,
    /// **A lost crystal smells again slowly** (2026-12-04, the owner's
    /// pick on the thread "Slime retakes cleared crystals"): the game
    /// seconds after the slime lets a crystal go (`Ceiling::lost_for`;
    /// from the let-go, soldiers there or not: the owner, 19:06Z, "the 20
    /// seconds starts right away, not after my soldiers leave") that its
    /// far smell stays silent and the specks pass it by, then the
    /// seconds its far smell takes to come back to full, in a straight
    /// line (`ceiling::far_gain`; engine.wgsl `far_gain`). 0 and 0 keep
    /// the rule before it: full at once.
    ///
    /// Why: the owner, 12-04 16:32Z, "I clear a crystal move on they are
    /// immediately back. Adds a lot of clean up work to the end." Part two
    /// (12-01) made a crystal the slime does not hold the far smell's
    /// source the moment it is let go, so on his 16:05 planet 1 the
    /// slime's remnant (4-10% of its peak, 7:58 to 10:25) took back 13
    /// crystals, three within 10 s. With the far smell off one crystal,
    /// a 5% remnant's first 30 cells came back in 18-53 s against 5 s
    /// (`Reports/smell-return-2026-12-04/`). He picked 20 s silent and 40 s
    /// to full ("Both of these are too strong. I just want the smell
    /// decreased or it needs to ramp back up", 17:22Z): the far smell's
    /// lean is a gate (a walker obeys once its gain beats its local
    /// contrast), which puts the first walkers back at about quiet + ramp x
    /// w*/w + travel, 27-36 s (measured 35 s with the clock held through a
    /// clearing, `ceiling::far_gain`).
    #[serde(default = "far_quiet_default")]
    pub far_quiet: f32,
    #[serde(default = "far_ramp_default")]
    pub far_ramp: f32,
    /// **Dread** (2026-12-05, the thread "Slime retakes cleared crystals";
    /// engine.wgsl's `dread_kill`, `dread_step`, `salted`): each walker the
    /// squad kills leaves a dead on the ground round it that fades over
    /// `dread_life` seconds (its 1/e time; 0 off, and the clock above
    /// rules instead). A crystal the slime does not hold calls it with
    /// `dread_gain` of its far smell: silent while the dead on and round
    /// it (within twice its radius, where a camped squad kills the slime
    /// coming in) number `dread_onset` or more, full at `dread_full` or fewer, and
    /// between in a straight line in the log of the dead. The dead fade
    /// as e^-t/life, so the log falls in a straight line: a crystal is
    /// silent life x ln(dead / onset) seconds after the killing stops,
    /// then comes back to full over life x ln(onset / full) = 40 s. The
    /// squad's fire sets the quiet, no clock: about 14 s more each time
    /// the dead double, none after a light touch, and silent while the
    /// squad keeps killing there. No child is born on a cell whose dread
    /// is over `dread_salt` (0 off): where the squad keeps killing, the
    /// slime cannot regrow, only walk back in.
    ///
    /// Why: the owner, 12-05 06:10Z, on the clock of 12-04: "The slime
    /// still just seem to go right back to crystal that I just killed
    /// them off." His 06:04Z planet 1: the home crystal let go at 1:25,
    /// silent to 1:45, retaken at 1:55 with the far smell at a quarter: a
    /// walker turns to its highest sensor, so any far smell over 0 sends
    /// one in the open at full pace, and 20 s was his walk to the next
    /// crystal. And 12-04 19:02Z: "I am not asking for any hardcoded
    /// behaviors": the field is the simulation's, laid by kills
    /// (`Reports/smell-return-2026-12-04/ideas-from-the-maths.md`, ideas 1
    /// and 2).
    #[serde(default = "dread_life_default")]
    pub dread_life: f32,
    #[serde(default = "dread_salt_default")]
    pub dread_salt: f32,
    #[serde(default = "dread_onset_default")]
    pub dread_onset: f32,
    #[serde(default = "dread_full_default")]
    pub dread_full: f32,
    /// **Kills stick** (2026-12-06, the thread "Slime retakes cleared
    /// crystals"; 1 on, 0 off): in a game second the slime bears at most
    /// the room its birth cap gave as the second began (`ceiling_pace`
    /// over its living walkers, or the ceiling), however many the squad
    /// kills in it (`World::set_birth_allowance`, the engine's
    /// `born_cap`). With it off the cap counts only the living, so each
    /// walker killed in the second made room again and a fed parent
    /// anywhere on the map budded into it.
    ///
    /// Why: the owner, 12-06 06:12Z, after giving up on planet 1 at
    /// 17:09: "even after I kill all the slime off one crystal they are
    /// immediately back ... by the time i finish the next to original all
    /// have slime again". His log: from 6:26 to the end the slime bore
    /// 52,300 while he killed 55,300, and in seconds he killed 50 or more
    /// it bore 66% of them again that second (34-43% in his 12-03 and
    /// 12-04 morning games, 59% on 12-04 evening), on the crystals he was
    /// not at. This is the owner's 11-29 card "Both: cuts stick, max to
    /// 3x" as its words have it, "grows at most half a percent of its
    /// walkers a second": the pace was built as a cap on the living, which
    /// keeps a single cut but not a squad that kills every second.
    #[serde(default = "kills_stick_default")]
    pub kills_stick: f32,
    /// **The budding allowance** (2026-12-08, the thread "Find what makes
    /// slime fights fun"; 0 off): with food setting the size (the springs
    /// on), each walker earns this many births a second where it stands,
    /// which spread a little and fade in `bud_allowance_life` seconds
    /// unless spent, and a parent buds only where some is left
    /// (`World::set_allowance`, the engine's `Settings::allowance`). It
    /// replaces the ceiling's pace (`ceiling_pace`) and kills stick there:
    /// both are left as they are for the counted ceiling and the endless
    /// mode, and `set=bud_allowance=0` brings them back.
    ///
    /// Why: kills stick held his 12-06 planet 1 kills (regrowth 53% in the
    /// replay of his game) but as one count for the whole slime, half a
    /// percent of it a second, so a slime left alone grew no faster than
    /// that. Births paid by the walkers alive where they stand hold kills
    /// as well (56% at 0.02 in the same replay) and let a whole body bud
    /// faster when left alone: 2.04x its landing at 10:00 against 1.61x,
    /// ahead on 12 of 14 maps (`Reports/budding-allowance-2026-12-08/`).
    /// The owner, 12-07 20:17Z: "is there a way to make it so that births
    /// need food and not room?", and 12-08 22:02Z "finish this".
    /// Turned down: births limited by food alone (any carry or spring K:
    /// a hurt slime regrows as fast as a young one grows), and an alarm
    /// relayed through the body that stops budding (it only delayed the
    /// refill, 112-126% regrowth).
    #[serde(default = "bud_allowance_default")]
    pub bud_allowance: f32,
    #[serde(default = "bud_allowance_life_default")]
    pub bud_allowance_life: f32,
    /// **The biting front** (2026-12-09, the thread "Find what makes slime
    /// fights fun"; 0 off): the muster's time constant in game seconds.
    /// On, the slime attacks from its own body in place of the raid clock
    /// (`raids.rs`, which leaves it the last stand): a walker fed but
    /// unable to bud marks its cell, a patch marked over nine tenths sends
    /// its walkers to hold just past the nearest soldier's gun range, and
    /// where enough hold they lunge together for ten seconds, biting by the
    /// food each carries (the engine's `Settings::muster` and its dials;
    /// `front.rs`). A wave the guns beat drops a raid's core.
    ///
    /// The Drifter's trait (`run::does_to_you`), the slime it was tested
    /// on: on planet 1 its waves killed 0-10 soldiers a bot game on three
    /// of four maps, where the raid timer's killed none on those maps
    /// (lab batch 4, `Reports/attacks-waves-2026-12-09/`). The owner,
    /// 12-04 19:02Z: new slime behaviours from the simulation only, no
    /// clocks; 12-07: waves and lunges, per slime type. Off everywhere
    /// else: the planet 2 Sprawler never mustered (no fed walker it could
    /// not feed), so it would have lost its attacks.
    #[serde(default)]
    pub front: f32,
    /// **The cornered slime gathers faster** (planets end on a peak,
    /// 2026-12-11; two lab batches on #1324). Its share left is
    /// max(mass / peak, 1 - killed / peak), so slime the squad has not cut,
    /// or that starved itself, stays at 1 (the owner, 12-11 20:12Z: the
    /// slime must not kill itself, nor throw itself at a squad that is not
    /// attacking it). Under `front_corner_onset` of it (share / onset, at
    /// most 1) the front's time constant is tau x max(0.1, share^k) for
    /// `front_corner` k > 0, and the holders' go line (`mass_go`) x
    /// max(0.2, share^k2) for `front_corner_mass` k2 > 0: a smaller body
    /// musters sooner and goes with fewer holders. Batch 1 (onset 1, from
    /// the peak on) moved the whole game: on planet 1 the squad's kills
    /// pass the regrowing peak by 3:00, so the share was the mass's 0.6-0.9
    /// mid-game and 3-4 maps of 8 were lost (1 today). Batch 2, onset 0.25,
    /// k 2, k2 2: planet 1's last stretch sent waves on 7 of 7 maps (1
    /// today), 55 soldiers fell over 8 maps (49), the same maps lost;
    /// planets 2-3 as today. Onset 0.4: 85 fell. The tau alone (k2 0): 2 of
    /// 5 maps.
    #[serde(default)]
    pub front_corner: f32,
    #[serde(default)]
    pub front_corner_mass: f32,
    #[serde(default)]
    pub front_corner_onset: f32,
    /// The run planet this is, 1 the landing world (`Run::rules`); 0
    /// outside a run (free play, the gun range, the censuses).
    #[serde(default)]
    pub planet: u32,
    /// **The slime surges when it has eaten** (2026-11-15, the slime-enemy
    /// thread with the game designer, after #343's fixed clock): food (in
    /// the bank's units, `charge` a food) the slime eats from its crystals
    /// to build one surge (`Game::surge_meter`). When the meter holds this
    /// much and `surge_min` game seconds have passed since the last surge
    /// (or the landing), the next surge starts and the meter empties; with
    /// nothing eaten one still comes after the world's `surge_every`, the
    /// longest wait. 0 keeps the world's fixed clock. Works only on a world
    /// whose slime surges (`World::surge_every` above 0).
    /// Why: the owner, 11-15 08:34Z, wants the slime to "keep getting
    /// stronger by holding onto its crystals and getting more of them". A
    /// fixed beat ignored that; this one comes sooner the more crystals the
    /// slime holds, and taking crystals or starving it pushes it back.
    /// On at 150 food (`SURGE_FOOD`) with a floor of 10 s; shape C's
    /// `surge` of 1800 steps (60 s) is the longest wait. On the Fork
    /// (squad mode, seed 1, no soldier near) C eats 2.3 food a second in
    /// its first 10 s, 6.9 at 50-60 s and 11 at 150-180 s as it spreads
    /// over its crystals, so its first surge comes at about 43 s, against
    /// the old beat's 30, and the gaps shrink to about 14 s by 3:00: nine
    /// surges in three minutes against six (Reports/surge-2026-11-15/README.md,
    /// *Food-driven*). 120 brought the gaps to 11 s by 2:00.
    pub surge_food: f32,
    pub surge_min: f32,
    /// **Raids** (2026-11-15, the defenses thread; `raids.rs`): the slime
    /// spends what it eats on waves at the player's richest holding.
    pub raid: super::RaidRules,
    /// **Charges round walls** (the simulation-use plan's S1, 2026-11-17;
    /// `raids.rs`'s `time_unit_paths`): the units' walking distance,
    /// rebuilt once a game second, which surging and panicking walkers go
    /// down instead of steering straight at a unit (`set=unit_paths=1`).
    /// Off until the owner's blind films.
    pub unit_paths: bool,
    /// **A lure's reach** (2026-11-18, the Enemy lane; `raids.rs`'s
    /// `time_lure_paths`): how far, in dish cells of walking, the lure's
    /// field goes from a Lure or a lure mark; calm slime inside it leans
    /// toward the lure (`gpu::Settings::lure_pull`). 60, the lab's rig
    /// (`Reports/lab-steering-2026-11-17`); `set=lure_reach=N`.
    pub lure_reach: f32,
    /// **The hunt** (2026-11-26, the Lab; `hunt.rs`): how far, in dish
    /// cells of walking with a place's age added, the squad's trail
    /// reaches (`hunt_reach`), and how many dish cells a second of age
    /// adds (`hunt_lag`). A place older than `hunt_reach / hunt_lag`
    /// seconds has run cold. Read only while the slime has a pull
    /// (`gpu::Settings::hunt_pull`).
    pub hunt_reach: f32,
    pub hunt_lag: f32,
    /// **Quiet start** (2026-12-03, the owner's "quiet start (60
    /// seconds)" after a planet 2 where the slime came at his squad from
    /// the landing): for this many game seconds after the landing the
    /// squad lays no hunt trail (`hunt.rs`), so the slime has no map to
    /// it and no hunted wave can gather; it still bites what it touches.
    /// 0, off (the Experiments row `quiet_start` sets 60).
    #[serde(default)]
    pub quiet_start: f32,
    /// **Smell** (2026-12-03, the owner's ask to try "the slime only finds
    /// you if it smells you" in play): a squad lays the hunt trail only
    /// while slime is within this many dish cells of its middle, and for
    /// `SMELL_KEEP` seconds after; a squad the slime has not smelled is not
    /// on its map. 0, off (every squad lays it; the Experiments row
    /// `smell` sets 30, the prey charge's reach). The 11-28 knowledge gate
    /// (`Reports/dead-ends.md`) gated the hunt, raids, waves and
    /// mini-bosses; this gates the hunt (and so the hunted waves) only.
    #[serde(default)]
    pub smell_reach: f32,
    /// **Mini-bosses** (2026-11-16, the mini-boss thread; `bosses.rs`):
    /// slime at a crowded knot or a big part cut off from food clenches
    /// into a lump that hunts the nearest soldier. Off here (`boss_every`
    /// and `boss_cut` 0); a run sets `BossRules::for_depth`.
    pub boss: super::BossRules,
    /// **Fruiting** (2026-11-20; `fruit.rs`): hurt, the slime streams
    /// into a knot out of the guns' reach that ripens and bursts into
    /// spores over the planet. Off here; a run turns it on
    /// (`run::ENEMY_RULES`). GPU only.
    pub fruit: super::FruitRules,
    /// **Waves** (2026-11-20; `waves.rs`): losing walkers fast, the slime
    /// pulls back out of the guns' reach to two or three points round the
    /// squad, masses there and comes in from all of them at once. Off
    /// here; a run turns it on (`run::ENEMY_RULES`). GPU only.
    pub wave: super::WaveRules,
    /// **The heartbeat** (2026-11-20; `heart.rs`): beats run outward from
    /// the slime's heart through its body, and its edge swells and ebbs
    /// with them. Off here; a run turns it on (`run::ENEMY_RULES`). GPU
    /// only.
    pub heart: super::HeartRules,
    /// **Condensed strikers** (2026-11-20; `strikers.rs`): late in a
    /// planet the slime's edge facing the squad condenses, each walker
    /// taking in up to three, four times as tough and as biting, and
    /// charges. Off here; a run turns it on (`run::ENEMY_RULES`). GPU
    /// only.
    pub strikers: super::StrikerRules,
    /// **Starfall and boss cores** (2026-11-20; `starfall.rs`): ore falls
    /// a few times a planet and broken mini-bosses and fruits drop cores,
    /// each paying shop points to the soldiers who reach it before the
    /// slime eats it. Off here; a run turns it on
    /// (`StarRules::for_depth`).
    pub star: super::StarRules,
    /// **The last-stand heart** (2026-11-20; `stand.rs`): late in a planet
    /// against an army, what is left of the slime gathers into one
    /// armoured heart on its heart crystal that lunges at the squad. Off
    /// here; a run turns it on (`run::ENEMY_RULES`). GPU only.
    pub stand: super::StandRules,
    /// **The origin** (2026-11-22; `origin.rs`): the slime's heart on its
    /// start crystal from the landing, fed from that crystal, which you
    /// kill to win the planet. Off here; a run turns it on
    /// (`run::ENEMY_RULES`). GPU only.
    pub origin: super::OriginRules,
    /// **A planet twist** (2026-11-24; `twist.rs`): the cold snap or the
    /// wind, rolled by the run (`run::Run::twist`). None here. GPU only.
    pub twist: super::TwistRules,
    /// **The slime's levels** (2026-11-26; `levels.rs`): each crystal's
    /// level, rolled by the run (`run::LEVEL_MAX`). Off here. GPU only.
    #[serde(default)]
    pub levels: super::LevelRules,
    /// **The rescue planet** (2026-11-28; `rescue.rs`): two dug-in squads
    /// to walk home, on a Rescue node of the star map
    /// (`run::Run::rescue`). Off here.
    #[serde(default)]
    pub rescue: super::RescueRules,
    /// **The endless mode** (2026-12-01; `endless.rs`): hold the beacon
    /// against waves. Off here; the menu's Endless run turns it on
    /// (`run::Run::endless`).
    #[serde(default)]
    pub endless: super::EndlessRules,
    /// **The slime eats your dead** (2026-11-28; `fallen.rs`): a fallen
    /// soldier smells of food and the slime eats it for its surge. On in a
    /// run (`run::ENEMY_RULES`), off here.
    #[serde(default)]
    pub bodies: super::BodyRules,
}

/// `Rules::recruit_share`'s default.
fn recruit_share_default() -> f32 {
    0.8
}

/// `Rules::ceiling_pace`'s default: half a percent of its walkers a
/// second, so the slime doubles in no less than about 2:20.
pub const CEILING_PACE: f32 = 0.005;

fn ceiling_pace_default() -> f32 {
    CEILING_PACE
}

/// `Rules::ceiling_keep`'s default: the covered cells that keep a crystal
/// nobody guards (`ceiling::CEILING_LEAST_CELLS`, the fewest that take
/// one): a thread or a ring of a few walkers is the slime still on it.
pub const CEILING_KEEP: f32 = 8.0;

fn ceiling_keep_default() -> f32 {
    CEILING_KEEP
}

/// `Rules::far_quiet`'s default (the owner's pick, 2026-12-04 18:06Z).
pub const FAR_QUIET: f32 = 20.0;
/// `Rules::far_ramp`'s default (the same pick).
pub const FAR_RAMP: f32 = 40.0;

fn far_quiet_default() -> f32 {
    FAR_QUIET
}

fn far_ramp_default() -> f32 {
    FAR_RAMP
}

/// `Rules::dread_life`'s default, seconds (2026-12-05).
pub const DREAD_LIFE: f32 = 20.0;
/// `Rules::dread_salt`'s default: the ground's dead, fading, about 0.6 a
/// cell (a kill lays a ninth on each cell of its 3 x 3, so 5 or 6 recent
/// kills round a cell). The maths doc's R_b: births stop where the squad
/// kills one walker a cell every 33 s or more (steady dread = kills a
/// second x 20 s), as on the endgame's last crystals (0.8 to 1.5), not on
/// the midgame front (about 0.36, an estimate). 1.5 at first, which the
/// 12-05 clearing never reached: its first wipe laid 0.9 a cell.
pub const DREAD_SALT: f32 = 0.6;
/// `Rules::dread_onset`'s default: the dead on and round a crystal under which its
/// far smell starts back. The maths doc's N1 (10 kills a second for a 30 s
/// clearing, 155 dead, silent 20 s after it); measured 12-05 on the
/// `LARDER_CLEAR` remnant clearing: 236 dead at its end, the far smell back
/// 42 s after and the remnant's body at 55 s, against 7 s and 32 s on the
/// 12-04 clock (`Reports/smell-return-2026-12-04/`, *Dread built*).
pub const DREAD_ONSET: f32 = 57.0;
/// `Rules::dread_full`'s default: the dead under which it is full again,
/// so the ramp takes `DREAD_LIFE` x ln(57 / 7.7) = 40 s.
pub const DREAD_FULL: f32 = 7.7;

/// `Rules::flora_regrow`'s default (2026-12-12).
pub const FLORA_REGROW: f32 = 0.0074;

fn flora_regrow_default() -> f32 {
    FLORA_REGROW
}

fn dread_life_default() -> f32 {
    DREAD_LIFE
}

fn dread_salt_default() -> f32 {
    DREAD_SALT
}

fn dread_onset_default() -> f32 {
    DREAD_ONSET
}

fn dread_full_default() -> f32 {
    DREAD_FULL
}

fn kills_stick_default() -> f32 {
    1.0
}

/// `Rules::bud_allowance`'s default: 2% of a birth a walker a second.
pub const BUD_ALLOWANCE: f32 = 0.02;

fn bud_allowance_default() -> f32 {
    BUD_ALLOWANCE
}

/// `Rules::bud_allowance_life`'s default: the allowance fades in 5 s.
fn bud_allowance_life_default() -> f32 {
    5.0
}

/// `Rules::trunk`'s default: a dish cell of room round a trunk.
fn trunk_default() -> f32 {
    1.0
}

/// `Rules::canopy`'s default: a quarter of the scent under a crown.
fn canopy_default() -> f32 {
    0.25
}

/// `Rules::shot_spread`'s default: a quarter of the gap.
fn column_pace_default() -> f32 {
    1.0
}

fn shot_spread_default() -> f32 {
    0.25
}

/// `Rules::ceiling_grow`'s default: a slime on the crystals it landed on
/// may regrow to this times its landing walkers (1 was #690's: no
/// regrowth; the game before the ceiling refilled to 2). Under
/// `Rules::ceiling_roof` and its slots, as the rest of the ceiling.
pub const CEILING_GROW: f32 = 1.5;

/// `Rules::surge_food`'s default: food the slime eats to build a surge.
pub const SURGE_FOOD: f32 = 150.0;

impl Rules {
    /// **Set one rule by name** (the window's `set=NAME=V`, 2026-11-15, the
    /// whole-game review's W44: no reviewer could film a pump's scent on,
    /// as the window took no rule keys). False if there is no such rule.
    pub fn set(&mut self, name: &str, v: f32) -> bool {
        // Raids (`RaidRules`, 11-15): `raid_every=0` turns them off,
        // `last_stand=1` on.
        if name == "last_stand" {
            self.raid.last_stand = v > 0.0;
            return true;
        }
        // `raid_march=0` (Enemy lane, 2026-11-18): raids stream walker by
        // walker, as before the march.
        if name == "raid_march" {
            self.raid.march = v > 0.0;
            return true;
        }
        // `turret_over=0`: turrets stop at walls as soldiers' guns do.
        if name == "turret_over" {
            self.build.turret_over = v > 0.0;
            return true;
        }
        // `repair_near=1` (the Experiments row, 2026-12-04): repair goes
        // on with slime at the building.
        // `guard_pay=1` (the Experiments row, 2026-12-05): a guarded
        // crystal pays into the bank again.
        if name == "guard_pay" {
            self.guard_pays = v > 0.0;
            return true;
        }
        if name == "repair_near" {
            self.build.repair_near = v > 0.0;
            return true;
        }
        // The shields' whole numbers (`ShieldRules`): `shield_lv=N` owns
        // it at level N without the shop, `shield_look=N` its look.
        match name {
            "shield_lv" => {
                self.shield.level = v.clamp(0.0, 9.0) as u8;
                return true;
            }
            "shield_look" => {
                self.shield.look = v.clamp(0.0, 3.0) as u8;
                return true;
            }
            "shield_pulse" => {
                self.shield.pulse = v.clamp(0.0, 9.0) as u8;
                return true;
            }
            "shield_push" => {
                self.shield.push = v.clamp(0.0, 9.0) as u8;
                return true;
            }
            // Run dry, wait for full (12-15): 1 the default, 0 from `least`.
            "shield_dry_lock" => {
                self.shield.dry_lock = v.clamp(0.0, 1.0) as u8;
                return true;
            }
            _ => {}
        }
        // Mini-bosses' whole numbers (`BossRules`).
        match name {
            "boss_least" => {
                self.boss.least = v.max(0.0) as u32;
                return true;
            }
            "boss_cut_least" => {
                self.boss.cut_least = v.max(0.0) as u32;
                return true;
            }
            "boss_most" => {
                self.boss.most = (v.max(0.0) as usize).min(crate::mould::big::LUMPS);
                return true;
            }
            "boss_backs" => {
                self.boss.backs = v.max(0.0) as u32;
                return true;
            }
            _ => {}
        }
        // `max_squad=N` (soldier-cap thread, 11-16): the most soldiers
        // alive, so the 1070 bench can time big armies (`hand=greedy` buys
        // to it). Past `squad::UNITS_MAX` less the home and every building
        // a soldier would drop out of the frame, so it is held under that.
        if name == "max_squad" {
            let room = crate::mould::squad::UNITS_MAX - 1 - self.build.max;
            self.max_squad = (v.max(1.0) as usize).min(room);
            return true;
        }
        // The squad movement rework's walk (`steer`, 2026-11-16) and the
        // narrow places' columns (`funnel`, 11-15): `set=steer=0` films
        // the walk before it.
        if name == "steer" {
            self.steer = v > 0.0;
            return true;
        }
        if name == "fireway" {
            self.fireway = v > 0.0;
            return true;
        }
        if name == "funnel" {
            self.funnel = v > 0.0;
            return true;
        }
        if name == "squeeze" {
            self.squeeze = v > 0.0;
            return true;
        }
        if name == "column_pace" {
            self.column_pace = v.clamp(0.3, 1.0);
            return true;
        }
        if name == "steer_face" {
            self.steer_face = (v.max(0.0).round() as u8).min(super::STEER_FACE_WALK);
            return true;
        }
        // Fruiting (`FruitRules`, 2026-11-20): `fruit=1` on; `fruit_armour`
        // and `fruit_throw` whole numbers.
        match name {
            "fruit" => {
                self.fruit.on = v > 0.0;
                return true;
            }
            // Starfall (`StarRules`, 2026-11-20): `star=1` on, `star=0` off;
            // `star_least` and `star_most` whole numbers.
            "star" => {
                self.star.on = v > 0.0;
                return true;
            }
            "star_least" => {
                self.star.least = v.clamp(0.0, 64.0) as u32;
                return true;
            }
            "star_most" => {
                self.star.most = v.clamp(0.0, 64.0) as u32;
                return true;
            }
            "fruit_armour" => {
                self.fruit.armour = v.clamp(0.0, 15.0) as u32;
                return true;
            }
            "fruit_throw" => {
                self.fruit.throw = v.clamp(2.0, 60000.0) as u16;
                return true;
            }
            // Waves (`WaveRules`, 2026-11-20): `wave=1` on; `wave_sides`
            // a whole number.
            "wave" => {
                self.wave.on = v > 0.0;
                return true;
            }
            // Hunted waves (`waves.rs`, 2026-11-28): the hunt catching up
            // starts a wave that fills its flanks.
            "hunt_wave" => {
                self.wave.hunted = v > 0.0;
                return true;
            }
            "heart" => {
                self.heart.on = v > 0.0;
                return true;
            }
            "strikers" => {
                self.strikers.on = v > 0.0;
                return true;
            }
            "strikers_most" => {
                self.strikers.most = v.clamp(1.0, 15.0) as u32;
                return true;
            }
            "stand" => {
                self.stand.on = v > 0.0;
                return true;
            }
            "origin" => {
                self.origin.on = v > 0.0;
                return true;
            }
            "origin_armour" => {
                self.origin.armour = v.clamp(0.0, 15.0) as u32;
                return true;
            }
            // The slime's highest level (`levels.rs`; 0 all orange).
            "level_max" => {
                self.levels.max = v.clamp(0.0, 7.0) as u32;
                return true;
            }
            // The slime eats the dead (`fallen.rs`).
            "bodies" => {
                self.bodies.on = v > 0.0;
                return true;
            }
            // The endless mode (`endless.rs`).
            "endless" => {
                self.endless.on = v > 0.0;
                return true;
            }
            // The rescue planet's dug-outs (`rescue.rs`).
            "rescue" => {
                self.rescue.on = v > 0.0;
                return true;
            }
            "rescue_thick" => {
                // 0 reads as 1 where the ring is dug (`rescue_dig`).
                self.rescue.thick = v.clamp(0.0, f32::from(super::WALL_LEVELS)) as u32;
                return true;
            }
            "rescue_sites" => {
                self.rescue.sites = v.clamp(1.0, 4.0) as u32;
                return true;
            }
            // 0 none, 1 the cold snap, 2 the wind (`twist.rs`).
            "twist" => {
                self.twist.kind = match v as u32 {
                    1 => super::Twist::Cold,
                    2 => super::Twist::Wind,
                    _ => super::Twist::None,
                };
                return true;
            }
            "origin_bite" => {
                self.origin.bite = v.clamp(0.0, 15.0) as u32;
                return true;
            }
            "stand_armour" => {
                self.stand.armour = v.clamp(0.0, 15.0) as u32;
                return true;
            }
            "stand_bite" => {
                self.stand.bite = v.clamp(0.0, 15.0) as u32;
                return true;
            }
            "wave_sides" => {
                self.wave.sides = v.clamp(0.0, 8.0) as u32;
                return true;
            }
            _ => {}
        }
        if name == "unit_paths" {
            self.unit_paths = v > 0.0;
            return true;
        }
        match self.float_mut(name) {
            Some(f) => {
                *f = v;
                true
            }
            None => false,
        }
    }

    /// **A rule's value by name** (the slime viewer, 2026-11-20: its Rules
    /// page shows each number before it is changed): the value `set`
    /// takes, a switch as 1 or 0. None for a name `set` does not know.
    pub fn get(&self, name: &str) -> Option<f32> {
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        Some(match name {
            "last_stand" => on(self.raid.last_stand),
            "raid_march" => on(self.raid.march),
            "turret_over" => on(self.build.turret_over),
            "repair_near" => on(self.build.repair_near),
            "guard_pay" => on(self.guard_pays),
            "boss_least" => self.boss.least as f32,
            "boss_cut_least" => self.boss.cut_least as f32,
            "boss_most" => self.boss.most as f32,
            "boss_backs" => self.boss.backs as f32,
            "max_squad" => self.max_squad as f32,
            "steer" => on(self.steer),
            "funnel" => on(self.funnel),
            "squeeze" => on(self.squeeze),
            "column_pace" => self.column_pace,
            "steer_face" => self.steer_face as f32,
            "fruit" => on(self.fruit.on),
            "star" => on(self.star.on),
            "star_least" => self.star.least as f32,
            "star_most" => self.star.most as f32,
            "fruit_armour" => self.fruit.armour as f32,
            "fruit_throw" => self.fruit.throw as f32,
            "wave" => on(self.wave.on),
            "hunt_wave" => on(self.wave.hunted),
            "heart" => on(self.heart.on),
            "strikers" => on(self.strikers.on),
            "strikers_most" => self.strikers.most as f32,
            "stand" => on(self.stand.on),
            "origin" => on(self.origin.on),
            "origin_armour" => self.origin.armour as f32,
            "level_max" => self.levels.max as f32,
            "twist" => self.twist.kind as u32 as f32,
            "bodies" => on(self.bodies.on),
            "rescue" => on(self.rescue.on),
            "endless" => on(self.endless.on),
            "rescue_thick" => self.rescue.thick as f32,
            "rescue_sites" => self.rescue.sites as f32,
            "origin_bite" => self.origin.bite as f32,
            "stand_armour" => self.stand.armour as f32,
            "stand_bite" => self.stand.bite as f32,
            "wave_sides" => self.wave.sides as f32,
            "unit_paths" => on(self.unit_paths),
            _ => *self.clone().float_mut(name)?,
        })
    }

    /// The rules that are one number each, by name (`set` and `get`).
    fn float_mut(&mut self, name: &str) -> Option<&mut f32> {
        if name.starts_with("form_") {
            return self.form.field(name);
        }
        Some(match name {
            "raid_first" => &mut self.raid.first,
            "raid_first_sd" => &mut self.raid.first_sd,
            "raid_min" => &mut self.raid.min,
            "raid_gap_min" => &mut self.raid.gap_min,
            "raid_every" => &mut self.raid.every,
            "raid_every_sd" => &mut self.raid.every_sd,
            "raid_size" => &mut self.raid.size,
            "raid_size_sd" => &mut self.raid.size_sd,
            "raid_size_min" => &mut self.raid.size_min,
            "raid_size_max" => &mut self.raid.size_max,
            "raid_share" => &mut self.raid.share,
            "raid_lure_r" => &mut self.raid.lure_r,
            "raid_late" => &mut self.raid.late,
            "raid_ramp" => &mut self.raid.ramp,
            "raid_early" => &mut self.raid.early,
            "raid_early_at" => &mut self.raid.early_at,
            "raid_early_sd" => &mut self.raid.early_sd,
            "raid_march_pull" => &mut self.raid.march_pull,
            "raid_march_leash" => &mut self.raid.march_leash,
            "raid_march_haste" => &mut self.raid.march_haste,
            "raid_march_quorum" => &mut self.raid.march_quorum,
            "raid_march_time" => &mut self.raid.march_time,
            "raid_march_stall" => &mut self.raid.march_stall,
            "raid_march_size" => &mut self.raid.march_size,
            "lure_reach" => &mut self.lure_reach,
            "beacon_hp" => &mut self.endless.beacon_hp,
            "beacon_smell" => &mut self.endless.beacon_smell,
            "endless_first" => &mut self.endless.first,
            "endless_every" => &mut self.endless.every,
            "endless_clear" => &mut self.endless.clear,
            "endless_pull" => &mut self.endless.pull,
            "endless_size" => &mut self.endless.size,
            "endless_step" => &mut self.endless.size_step,
            "endless_upkeep" => &mut self.endless.march_upkeep,
            "endless_march_time" => &mut self.endless.march_time,
            "hunt_reach" => &mut self.hunt_reach,
            "hunt_lag" => &mut self.hunt_lag,
            "quiet_start" => &mut self.quiet_start,
            "smell_reach" => &mut self.smell_reach,
            "star_tail" => &mut self.star.tail,
            "star_first" => &mut self.star.first,
            "star_last" => &mut self.star.last,
            "star_par" => &mut self.star.par_share,
            "star_teach" => &mut self.star.teach,
            "star_teach_far" => &mut self.star.teach_far,
            "star_teach_dy" => &mut self.star.teach_dy,
            "star_gap" => &mut self.star.gap,
            "star_warn" => &mut self.star.warn,
            "star_life" => &mut self.star.life,
            "star_worth" => &mut self.star.worth,
            "star_take" => &mut self.star.take,
            "star_eat" => &mut self.star.eat,
            "star_near" => &mut self.star.near,
            "star_far" => &mut self.star.far,
            "star_hurt" => &mut self.star.hurt,
            "core_worth" => &mut self.star.core_worth,
            "core_life" => &mut self.star.core_life,
            "core_reform" => &mut self.star.core_reform,
            "core_pot" => &mut self.star.core_pot,
            "core_eat" => &mut self.star.core_eat,
            "core_drift" => &mut self.star.core_drift,
            "core_drift_r" => &mut self.star.core_drift_r,
            "core_raid_beat" => &mut self.star.raid_beat,
            "core_raid_window" => &mut self.star.raid_window,
            "core_raid_full" => &mut self.star.raid_full,
            "fruit_first" => &mut self.fruit.first,
            "fruit_hurt" => &mut self.fruit.hurt,
            "fruit_window" => &mut self.fruit.window,
            "fruit_floor" => &mut self.fruit.floor,
            "fruit_every" => &mut self.fruit.every,
            "fruit_size" => &mut self.fruit.size,
            "fruit_swell" => &mut self.fruit.swell,
            "fruit_least" => &mut self.fruit.least,
            "fruit_most" => &mut self.fruit.most,
            "fruit_ripen" => &mut self.fruit.ripen,
            "fruit_grow_every" => &mut self.fruit.grow_every,
            "fruit_grow" => &mut self.fruit.grow,
            "fruit_quorum" => &mut self.fruit.quorum,
            "fruit_clear" => &mut self.fruit.clear,
            "fruit_pull" => &mut self.fruit.pull,
            "fruit_leash" => &mut self.fruit.leash,
            "fruit_spread" => &mut self.fruit.spread,
            "heart_lean" => &mut self.heart.lean,
            "heart_period" => &mut self.heart.period,
            "heart_len" => &mut self.heart.len,
            "heart_held" => &mut self.heart.held,
            "strikers_below" => &mut self.strikers.below,
            "strikers_band" => &mut self.strikers.band,
            "strikers_share" => &mut self.strikers.share,
            "strikers_haste" => &mut self.strikers.haste,
            "strikers_few" => &mut self.strikers.few,
            "strikers_full" => &mut self.strikers.full,
            "strikers_rate" => &mut self.strikers.rate,
            "strikers_rate_share" => &mut self.strikers.rate_share,
            "stand_at" => &mut self.stand.at,
            "stand_army" => &mut self.stand.army,
            "stand_pull" => &mut self.stand.pull,
            "stand_leash" => &mut self.stand.leash,
            "stand_lunge_leash" => &mut self.stand.lunge_leash,
            "stand_every" => &mut self.stand.every,
            "stand_lunge" => &mut self.stand.lunge,
            "stand_haste" => &mut self.stand.haste,
            "stand_grow_every" => &mut self.stand.grow_every,
            "stand_last" => &mut self.stand.last,
            "stand_life" => &mut self.stand.life,
            "stand_cap" => &mut self.stand.cap,
            "stand_cap_most" => &mut self.stand.cap_most,
            "stand_sated" => &mut self.stand.sated,
            "origin_size" => &mut self.origin.size,
            "twist_start" => &mut self.twist.start,
            "twist_len" => &mut self.twist.len,
            "twist_cold" => &mut self.twist.cold_step,
            "twist_wind" => &mut self.twist.wind,
            "twist_angle" => &mut self.twist.wind_angle,
            "origin_most" => &mut self.origin.most,
            "origin_gather_most" => &mut self.origin.gather_most,
            "origin_grow_every" => &mut self.origin.grow_every,
            "origin_widen" => &mut self.origin.widen,
            "origin_floor" => &mut self.origin.floor,
            "origin_floor_min" => &mut self.origin.floor_min,
            "origin_near" => &mut self.origin.near,
            "body_worth" => &mut self.bodies.worth,
            "body_eat" => &mut self.bodies.eat,
            "body_smell" => &mut self.bodies.smell,
            "body_smell_r" => &mut self.bodies.smell_r,
            "body_touch" => &mut self.bodies.touch,
            "rescue_hide" => &mut self.rescue.hide,
            "rescue_out" => &mut self.rescue.out,
            "rescue_alarm" => &mut self.rescue.alarm,
            "rescue_ring" => &mut self.rescue.ring,
            "rescue_wound" => &mut self.rescue.wound,
            "origin_call_loss" => &mut self.origin.call_loss,
            "origin_call_every" => &mut self.origin.call_every,
            "origin_dense" => &mut self.origin.dense,
            "origin_after" => &mut self.origin.after,
            "origin_every" => &mut self.origin.every,
            "origin_lunge" => &mut self.origin.lunge,
            "origin_cap" => &mut self.origin.cap,
            "origin_cap_most" => &mut self.origin.cap_most,
            "origin_lunge_leash" => &mut self.origin.lunge_leash,
            "origin_quiet" => &mut self.origin.quiet,
            "origin_hurt" => &mut self.origin.hurt,
            "origin_take_most" => &mut self.origin.take_most,
            "wave_first" => &mut self.wave.first,
            "wave_window" => &mut self.wave.window,
            "wave_loss" => &mut self.wave.loss,
            "wave_every" => &mut self.wave.every,
            "wave_apart" => &mut self.wave.apart,
            "wave_stand" => &mut self.wave.stand,
            "wave_disc" => &mut self.wave.disc,
            "wave_least" => &mut self.wave.least,
            "wave_gather" => &mut self.wave.gather,
            "wave_gather_pull" => &mut self.wave.gather_pull,
            "wave_reach" => &mut self.wave.reach,
            "wave_strike" => &mut self.wave.strike,
            "wave_strike_pull" => &mut self.wave.strike_pull,
            "wave_near" => &mut self.wave.near,
            "wave_flank" => &mut self.wave.flank,
            "wave_lead" => &mut self.wave.lead,
            "wave_hunted_gather" => &mut self.wave.hunted_gather,
            "fight_hold" => &mut self.fight_hold,
            "boss_every" => &mut self.boss.every,
            "boss_every_sd" => &mut self.boss.every_sd,
            "boss_first" => &mut self.boss.first,
            "boss_first_sd" => &mut self.boss.first_sd,
            "boss_min" => &mut self.boss.min,
            "boss_reach" => &mut self.boss.reach,
            "boss_crowd" => &mut self.boss.crowd,
            "boss_cut" => &mut self.boss.cut,
            "boss_gather" => &mut self.boss.gather,
            "boss_clench" => &mut self.boss.clench,
            "boss_pull" => &mut self.boss.pull,
            "boss_leash" => &mut self.boss.leash,
            "boss_haste" => &mut self.boss.haste,
            "boss_quorum" => &mut self.boss.quorum,
            "boss_life" => &mut self.boss.life,
            "boss_grade_lo" => &mut self.boss.grade_lo,
            "boss_grade_hi" => &mut self.boss.grade_hi,
            "boss_armour_lo" => &mut self.boss.armour_lo,
            "boss_armour_hi" => &mut self.boss.armour_hi,
            "boss_bite_lo" => &mut self.boss.bite_lo,
            "boss_bite_hi" => &mut self.boss.bite_hi,
            "boss_ward_lo" => &mut self.boss.ward_lo,
            "boss_ward_hi" => &mut self.boss.ward_hi,
            "boss_stalk" => &mut self.boss.stalk,
            "boss_back_at" => &mut self.boss.back_at,
            "boss_back_secs" => &mut self.boss.back_secs,
            "boss_size" => &mut self.boss.size,
            "boss_faster" => &mut self.boss.faster,
            "boss_tight" => &mut self.boss.tight,
            "boss_lunge_every" => &mut self.boss.lunge_every,
            "boss_lunge" => &mut self.boss.lunge,
            "boss_lunge_pull" => &mut self.boss.lunge_pull,
            "boss_lunge_haste" => &mut self.boss.lunge_haste,
            "boss_fade" => &mut self.boss.fade,
            "boss_kind" => &mut self.boss.kind,
            "boss_hunter" => &mut self.boss.kinds[0],
            "boss_wanderer" => &mut self.boss.kinds[1],
            "boss_sapper" => &mut self.boss.kinds[2],
            "boss_leech" => &mut self.boss.kinds[3],
            "boss_mortar" => &mut self.boss.kinds[4],
            "boss_pinwheel" => &mut self.boss.kinds[5],
            "boss_wrecker" => &mut self.boss.kinds[6],
            "boss_siege" => &mut self.boss.kinds[7],
            "boss_siege_lob" => &mut self.boss.siege_lob,
            "boss_siege_every" => &mut self.boss.siege_every,
            "boss_siege_shy" => &mut self.boss.siege_shy,
            "boss_front" => &mut self.boss.front,
            "boss_front_crowd" => &mut self.boss.front_crowd,
            "boss_stage" => &mut self.boss.stage,
            "boss_crouch" => &mut self.boss.crouch,
            "boss_pounce_every" => &mut self.boss.pounce_every,
            "boss_pounce_fling" => &mut self.boss.pounce_fling,
            "boss_burrow" => &mut self.boss.burrow,
            "boss_burrow_hold" => &mut self.boss.burrow_hold,
            "boss_burrow_near" => &mut self.boss.burrow_near,
            "boss_roll_every" => &mut self.boss.roll_every,
            "boss_roll_wind" => &mut self.boss.roll_wind,
            "boss_roll_haste" => &mut self.boss.roll_haste,
            "boss_roll_for" => &mut self.boss.roll_for,
            "boss_roll_past" => &mut self.boss.roll_past,
            "boss_mortar_lead" => &mut self.boss.mortar_lead,
            "boss_siphon" => &mut self.boss.siphon,
            "boss_siphon_share" => &mut self.boss.siphon_share,
            "boss_siphon_hold" => &mut self.boss.siphon_hold,
            "boss_siphon_rest" => &mut self.boss.siphon_rest,
            "boss_siphon_grow" => &mut self.boss.siphon_grow,
            "boss_siphon_shy" => &mut self.boss.siphon_shy,
            "boss_herald_shy" => &mut self.boss.herald_shy,
            "boss_wreck" => &mut self.boss.wreck,
            "boss_herald_every" => &mut self.boss.herald_every,
            "boss_herald_reach" => &mut self.boss.herald_reach,
            "boss_herald_near" => &mut self.boss.herald_near,
            "boss_herald_take" => &mut self.boss.herald_take,
            "boss_herald_haste" => &mut self.boss.herald_haste,
            "boss_herald_for" => &mut self.boss.herald_for,
            "boss_spin" => &mut self.boss.spin,
            "boss_spin_haste" => &mut self.boss.spin_haste,
            "boss_spin_near" => &mut self.boss.spin_near,
            "boss_lob" => &mut self.boss.lob,
            "boss_lob_every" => &mut self.boss.lob_every,
            "boss_shell" => &mut self.boss.shell,
            "boss_shell_life" => &mut self.boss.shell_life,
            "boss_late" => &mut self.boss.late,
            "boss_late_grade" => &mut self.boss.late_grade,
            "boss_late_mortar" => &mut self.boss.late_mortar,
            "boss_sapper_army" => &mut self.boss.sapper_army,
            "boss_round_far" => &mut self.boss.round_far,
            "boss_far" => &mut self.boss.far,
            "boss_fresh" => &mut self.boss.fresh,
            "boss_root" => &mut self.boss.root,
            "boss_grow" => &mut self.boss.grow,
            "boss_ring" => &mut self.boss.ring,
            "last_stand_at" => &mut self.raid.last_stand_at,
            "seek_catch" => &mut self.seek_catch,
            "seek_reach" => &mut self.seek_reach,
            "near_first" => &mut self.near_first,
            "hill_climb" => &mut self.hill.climb,
            "hill_descend" => &mut self.hill.descend,
            "hill_descend_max" => &mut self.hill.descend_max,
            "hill_base" => &mut self.hill.base,
            "hill_sight" => &mut self.hill.sight,
            "hill_sight_max" => &mut self.hill.sight_max,
            "hill_sight_r" => &mut self.hill.sight_r,
            "shield_pool" => &mut self.shield.pool,
            "shield_margin" => &mut self.shield.margin,
            "shield_wide" => &mut self.shield.wide,
            "shield_auto" => &mut self.shield.auto,
            "shield_at" => &mut self.shield.at,
            "shield_every" => &mut self.shield.at_every,
            "shield_pulse_far" => &mut self.shield.pulse_far,
            "shield_push_far" => &mut self.shield.push_far,
            "shield_fling" => &mut self.shield.fling,
            "shield_cap" => &mut self.shield.cap,
            "shield_cap_per" => &mut self.shield.cap_per,
            "shield_refill" => &mut self.shield.refill,
            "shield_refill_per" => &mut self.shield.refill_per,
            "shield_least" => &mut self.shield.least,
            "shield_push_cost" => &mut self.shield.push_cost,
            "shield_pulse_cost" => &mut self.shield.pulse_cost,
            "shield_calm" => &mut self.shield.calm,
            "shield_auto_least" => &mut self.shield.auto_least,
            "lead_rate" => &mut self.lead.rate,
            "lead_strike" => &mut self.lead.strike,
            "lead_auto" => &mut self.lead.auto,
            "focus_secs" => &mut self.lead.focus_secs,
            "focus_r" => &mut self.lead.focus_r,
            "focus_cool" => &mut self.lead.focus_cool,
            "focus_jam" => &mut self.lead.focus_jam,
            "focus_pierce" => &mut self.lead.focus_pierce,
            "focus_strike" => &mut self.lead.focus_strike,
            "lead_range" => &mut self.lead.range,
            "lead_pierce" => &mut self.lead.pierce,
            "shot_spread" => &mut self.shot_spread,
            "strike" => &mut self.strike,
            "pump_smell" => &mut self.build.pump_smell,
            "pump_hp" => &mut self.build.pump_hp,
            "lure_smell" => &mut self.build.lure_smell,
            "lure_r" => &mut self.build.lure_r,
            "smell" => &mut self.smell,
            "trunk" => &mut self.trunk,
            "canopy" => &mut self.canopy,
            "smell_r" => &mut self.smell_r,
            "hoard" => &mut self.hoard,
            "panic_margin" => &mut self.panic_margin,
            "late_at" => &mut self.late_at,
            "late_cut" => &mut self.late_cut,
            "ceiling" => &mut self.ceiling,
            "ceiling_grow" => &mut self.ceiling_grow,
            "ceiling_roof" => &mut self.ceiling_roof,
            "ceiling_upkeep" => &mut self.ceiling_upkeep,
            "ceiling_pace" => &mut self.ceiling_pace,
            "ceiling_share" => &mut self.ceiling_share,
            "ceiling_keep" => &mut self.ceiling_keep,
            "spring_from" => &mut self.spring_from,
            "far_quiet" => &mut self.far_quiet,
            "far_ramp" => &mut self.far_ramp,
            "dread_life" => &mut self.dread_life,
            "dread_salt" => &mut self.dread_salt,
            "dread_onset" => &mut self.dread_onset,
            "dread_full" => &mut self.dread_full,
            "kills_stick" => &mut self.kills_stick,
            "bud_allowance" => &mut self.bud_allowance,
            "bud_allowance_life" => &mut self.bud_allowance_life,
            "front" => &mut self.front,
            "front_corner" => &mut self.front_corner,
            "front_corner_mass" => &mut self.front_corner_mass,
            "front_corner_onset" => &mut self.front_corner_onset,
            "late_margin" => &mut self.late_margin,
            "late_haste" => &mut self.late_haste,
            "surge_food" => &mut self.surge_food,
            "surge_min" => &mut self.surge_min,
            "range" => &mut self.range,
            "drain" => &mut self.drain,
            "doze" => &mut self.doze,
            "cap" => &mut self.cap,
            "par" => &mut self.par,
            "start_bank" => &mut self.start_bank,
            "soldier_cost" => &mut self.soldier_cost,
            "soldier_from" => &mut self.soldier_from,
            "soldier_step" => &mut self.soldier_step,
            "scavenge" => &mut self.scavenge,
            "recruit_time" => &mut self.recruit_time,
            "recruit_share" => &mut self.recruit_share,
            // Walls (the walls thread, 11-16): thickness films and tries.
            "wall_width" => &mut self.wall_width,
            "wall_cost" => &mut self.wall_cost,
            "wall_hp" => &mut self.wall_hp,
            "wall_harden" => &mut self.wall_harden,
            "wall_walk" => &mut self.wall_walk,
            // Reserve recruit (11-17): its switch (`build::switches`,
            // "Free recruits") needs a key; until then only a campaign
            // mission's own rules could set it.
            "reserve" => &mut self.reserve,
            "wipe_ends" => &mut self.wipe_ends,
            "set_block" => &mut self.set_block,
            "fort" => &mut self.fort,
            // Fire on soldiers (11-20, Direction's slope check: the strategy
            // bot's fire arms at 5, 10 and 25 a second).
            "fire_hurt" => &mut self.fire_hurt,
            "trample_to" => &mut self.trample_to,
            "trample_r" => &mut self.trample_r,
            "trample_speed" => &mut self.trample_speed,
            "flora_regrow" => &mut self.flora_regrow,
            _ => return None,
        })
    }

    /// The fight weight of one walker in a mould that starts with
    /// `walkers` on a world of `scale` (`Rules::mass`): today's density,
    /// 5,000 at scale 2 (1,250 at scale 1, 20,000 at 4), counts 1 each.
    pub fn mass_for(walkers: usize, scale: usize) -> f32 {
        (1_250 * scale * scale) as f32 / walkers.max(1) as f32
    }
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            tps: 15,
            frame_ticks: 1,
            speed: 10.0,
            // 24 since 2026-11-14 08:08Z (owner's playtest: "gun range
            // should be increased"); 15 before. Soldiers' sight and every
            // shot's reach, mouse-aimed volleys included.
            range: 24.0,
            range_card: 1.0,
            rate_card: 1.0,
            strike: 2.5,
            shot_every: 1.0,
            shot_spread: shot_spread_default(),
            bullet_speed: 45.0,
            split_n: 3,
            split_fan: 0.5,
            split_range: 6.0,
            split_r: 0.7,
            pierce_gap: 2.0,
            seek_catch: 2.0,
            seek_reach: 0.5,
            price: 0.0,
            hp: 100.0,
            drain: 2.0,
            fire_hurt: 10.0,
            trample_to: 0.1,
            trample_r: 2.5,
            trample_speed: 2.0,
            flora_regrow: FLORA_REGROW,
            doze: 1.0,
            touch: 1.5,
            elbow: 1.6,
            trunk: trunk_default(),
            canopy: canopy_default(),
            corners: true,
            map_pops: super::paths::MAP_POPS,
            wade: 6.0,
            smell: 0.5,
            smell_r: 2.0,
            harvest: 30.0,
            carry: 300.0,
            charge: 64.0,
            defend: 7.5,
            near_first: 12.0,
            guard_r: 8.0,
            aim_min: 1,
            fight_hold: 1.0,
            core_r: 5.0,
            core_secs: 5.0,
            core_pull: 8.0,
            cap: 900.0,
            par: 0.0,
            start_bank: 2000.0,
            squad: 4,
            soldier_cost: 400.0,
            soldier_from: 30.0,
            soldier_step: 0.0,
            scavenge: 0.0,
            recruit_time: 0.0,
            recruit_share: recruit_share_default(),
            max_squad: 400,
            wall_cost: 20.0,
            wall_width: 2.0,
            wall_hp: 400.0,
            wall_harden: 1.0,
            wall_walk: 0.0,
            set_block: 0.0,
            fort: 0.0,
            hoard: 1.0,
            steal: 1.0,
            home_dry: true,
            build: BuildRules::default(),
            overrun: 20.0,
            reserve: 0.0,
            wipe_ends: 0.0,
            seek: true,
            crater: 2.0,
            sink: 1.0,
            spray_secs: 0.45,
            spray_reach: 7.0,
            spray_share: 1.0,
            lead: super::LeadRules::default(),
            form: super::FormRules::default(),
            squads: false,
            fireway: true,
            funnel: true,
            squeeze: true,
            column_pace: column_pace_default(),
            steer_face: super::STEER_FACE_AIM,
            steer: true,
            larder: true,
            guard: 120.0,
            guard_pays: false,
            guard_walkers: 8,
            hand: 0.2,
            heal: super::HealRules::default(),
            hill: super::HillRules::default(),
            shield: super::ShieldRules::default(),
            spread: crate::mould::guns::RIFLE_SPREAD,
            crystal_solid: true,
            mass: 1.0,
            broken: 0.03,
            broken_starve: 50.0,
            panic_margin: 5.0,
            late_at: 0.0,
            late_cut: 1.0,
            ceiling: 0.0,
            ceiling_grow: CEILING_GROW,
            ceiling_roof: 3.0,
            ceiling_upkeep: 3.0,
            ceiling_pace: ceiling_pace_default(),
            ceiling_share: 0.0,
            ceiling_keep: ceiling_keep_default(),
            spring_from: 0.0,
            far_quiet: far_quiet_default(),
            far_ramp: far_ramp_default(),
            dread_life: dread_life_default(),
            dread_salt: dread_salt_default(),
            dread_onset: dread_onset_default(),
            dread_full: dread_full_default(),
            kills_stick: kills_stick_default(),
            bud_allowance: bud_allowance_default(),
            bud_allowance_life: bud_allowance_life_default(),
            front: 0.0,
            front_corner: 0.0,
            front_corner_mass: 0.0,
            front_corner_onset: 0.0,
            planet: 0,
            late_margin: 25.0,
            late_haste: 3.0,
            surge_food: SURGE_FOOD,
            surge_min: 10.0,
            raid: super::RaidRules::default(),
            unit_paths: false,
            lure_reach: 60.0,
            hunt_reach: 80.0,
            hunt_lag: 4.0,
            quiet_start: 0.0,
            smell_reach: 0.0,
            boss: super::BossRules::default(),
            fruit: super::FruitRules::default(),
            wave: super::WaveRules::default(),
            heart: super::HeartRules::default(),
            strikers: super::StrikerRules::default(),
            star: super::StarRules::default(),
            stand: super::StandRules::default(),
            origin: super::OriginRules::default(),
            twist: super::TwistRules::default(),
            rescue: super::RescueRules::default(),
            endless: super::EndlessRules::default(),
            bodies: super::BodyRules::default(),
            levels: super::LevelRules::default(),
        }
    }
}
