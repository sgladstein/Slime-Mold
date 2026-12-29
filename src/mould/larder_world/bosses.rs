//! **Mini-bosses** (2026-11-16, the mini-boss thread;
//! `Reports/mini-boss-2026-11-16/`). The owner, 03:41Z: "There should be
//! random chances (when slime get concentrated) that mini-boss appear. It
//! can be similar to the condensation event (maybe even replace it). The
//! slime forms a stronger, more aggressive, sub-unit that leaves to seek
//! out the player."
//!
//! The owner's answers to round 1, 04:58Z: every kind on the page; "Remove
//! the bronze, keep the specks (specks and mini-boss are separate but both
//! happen. Specks more often early game)"; a mix of hunters and stay-put
//! kinds; chance and a visible cause both, "Chance increases with
//! progression into the run. But they also shouldn't just come out in a
//! random spot. It should spawn where there is crowding or a big part gets
//! cut off"; squads target mini-bosses first.
//!
//! Where one forms, from the mould grid once a game second (walkers on each
//! dish cell, both engines):
//! - **Crowding**: when a chance comes (`every`, drawn as raids draw
//!   theirs), a knot whose square of `reach` round it is at least `crowd`
//!   full (a walker a fine cell is full), picked weighted by how full.
//! - **A big part cut off**: a piece of slime joined to no crystal with
//!   food, of at least `cut_least` walkers, becomes one with chance `cut`
//!   each second, instead of only withering and panicking.
//!
//! The first kind, the hunter: the walkers round the knot become a lump
//! (`BigParams::lumps`, both engines; any walker, not condensed bronze): for
//! `gather` seconds it clenches where it stands (its leash alone pulls it
//! into a tight knot, the tell), then it hunts the nearest soldier, steered
//! by a pull added to what it smells and held together by its leash, so it
//! travels as one body and not as the stream of specks a breakaway or a
//! raid makes. It breaks up when it has lost most of its members or hunted
//! `life` seconds; its members are then slime far from food, which withers.
//!
//! On in a run from planet 2 (`BossRules::for_depth`, rising with the
//! planet; none on planet 1 since 11-18, the owner's play notes); off in
//! `Rules::default()` so the censuses and replays keep their games; a film
//! turns it on with `set=boss_every=40` or stages one with `boss=T,X,Y`.

use super::raids::{down_way, Way};
use super::{Game, Got, Kind, Rng, World};
use crate::mould::big::{Lump, LUMPS, RAID_BLOCK};
use crate::mould::squad::{Burst, BurstRules};

/// The mini-bosses' numbers. Times in game seconds, distances in dish
/// cells.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct BossRules {
    /// The time till the next chance, drawn from a normal distribution
    /// with this mean and `every_sd` (0: off), never under `min`; the
    /// first from the landing the same way.
    pub every: f32,
    pub every_sd: f32,
    pub first: f32,
    pub first_sd: f32,
    pub min: f32,
    /// Walkers within this of the knot join (a cut-off part: within its
    /// own size, up to twice this).
    pub reach: f32,
    /// A crowded knot: the square of side 2 `reach` + 1 dish cells round it
    /// at least this full (walkers over fine cells).
    pub crowd: f32,
    /// A part cut off from every crystal with food, of at least `cut_least`
    /// walkers, becomes one with this chance each game second (0 off),
    /// from `first` seconds after the landing (the opening's blob is often
    /// cut off), and never within `rest` seconds of one ending where it
    /// was (its own remnant, an unfed part, re-formed at once with its
    /// hits healed: review of the mini-boss PR).
    pub cut: f32,
    pub cut_least: u32,
    pub rest: f32,
    /// Fewest members it must hold a second after forming, else it falls
    /// apart at once (the chance came to nothing).
    pub least: u32,
    /// At most this many at once (up to `big::LUMPS`).
    pub most: usize,
    /// Seconds it clenches in place before it hunts, on `clench`'s leash.
    pub gather: f32,
    pub clench: f32,
    /// The hunt's steering (`big::Lump`): the pull to the soldier, the
    /// leash (x its radius) and its pace.
    pub pull: f32,
    pub leash: f32,
    pub haste: f32,
    /// It breaks up under this share of its first members, or after
    /// `life` seconds of hunting, sitting on its errand or (a wanderer)
    /// roaming. A leech's or a sapper's walk to its errand counts against
    /// `trip` instead, so the walk does not eat the time it has there
    /// (2026-11-20: on the owner's own maps two of four leeches were spent
    /// on the way and none took any food).
    pub quorum: f32,
    pub life: f32,
    pub trip: f32,
    /// **Where it forms** (2026-11-20): a crowded knot is picked weighted
    /// by how full it is over 1 + (d / `near`)^2, d its distance in dish
    /// cells from the nearest soldier or building (0: by fullness alone).
    /// By fullness alone they formed deep in the body, 130 to 330 world
    /// units from the squad on the owner's maps, and most broke up or were
    /// spent before they reached anything.
    pub near: f32,
    /// **Strength** (owner 05:23Z: "They should be significantly stronger
    /// than normal slime too and vary quite a bit in strength from boss to
    /// boss"): each one's grade is drawn evenly from `grade_lo` to
    /// `grade_hi` (0 to 1) as it forms, and sets, from the low end to the
    /// high: the blows each member takes to kill (`armour_lo` to
    /// `armour_hi`; ordinary slime takes 1), the walkers it
    /// touches a soldier as beyond itself (`bite_lo` to `bite_hi`), its
    /// size (`reach` x 1 -/+ `size`/2) and its pace (`haste` x 1 to
    /// 1 + `faster`).
    pub grade_lo: f32,
    pub grade_hi: f32,
    /// **Late in a planet** (the owner, 11-20: a late-game army crushes
    /// mini-bosses without trouble; the balance thread's brief): once the
    /// slime is under `late` of its peak mass, each one's grade is drawn
    /// from at least `late_grade`, so the last ones are the strongest.
    /// The strikers' 0.4 (`StrikerRules::below`) was tried first: on the
    /// owner's three runs, planets 2 to 4 to 7:00, no boss formed with
    /// the slime that low (its least was 0.44). At 0.6, 2 of 24 did, at
    /// 351 s and 393 s.
    pub late: f32,
    pub late_grade: f32,
    /// **Late against a big army** (11-20, Direction's pick of the
    /// review's options A and B, after the big-army census: a boss walking
    /// into 30 or more soldiers lived 1 to 3 s at any grade or size). Scaled
    /// by the squad as the strikers are (`StrikerRules::few`, `full`: none
    /// against `few` soldiers or fewer, all of it from `full`):
    /// - A: the Mortar's weight in the draw rises by `late_mortar` x that
    ///   scale once the slime is late, from planet 2 (`kinds[4]` is 0 there
    ///   until then), so the late threat lands as shells;
    /// - B: from the full scale, a late hunter or pinwheel goes round the
    ///   squad to a building or pump out of its guns' reach (else to the
    ///   squad's far side) instead of charging its front, choosing the one
    ///   nearest it within `round_far` dish cells so the trip fits.
    pub late_mortar: f32,
    /// **The Sapper hunts armies** (2026-12-28, the Slime fights lane; 0
    /// off): the buried Sapper's weight in the draw is scaled by the
    /// squad's size on the strikers' scale (`army_scale`) over this, so it
    /// seldom comes for a squad of 8-12 and comes as often as now from 24.
    /// Squad's 12-28 sweeps: the Sapper rising under the squad was the one
    /// killer on Fair 8, 10 and 12 and Hard 3-4, wiping 10-12 soldiers at
    /// full health in 2 s; a slower or smaller Sapper and the Blast buy
    /// were dead ends.
    #[serde(default)]
    pub sapper_army: f32,
    pub round_far: f32,
    pub armour_lo: f32,
    pub armour_hi: f32,
    pub bite_lo: f32,
    pub bite_hi: f32,
    pub size: f32,
    pub faster: f32,
    /// **The body** (the look thread's ask, 11-16 06:31Z: a sparse even
    /// cloud does not read as a predator; the look must come from the
    /// simulation, owner 05:28Z there). Its leash and clench tighten with
    /// the grade (x 1 - `tight` x grade), and a hunter **lunges**: every
    /// `lunge_every` seconds of the hunt (0 off) its pull and pace go up
    /// `lunge_pull` and `lunge_haste` times for `lunge` seconds, so the
    /// body bunches and surges for real (no painted pulse).
    pub tight: f32,
    pub lunge_every: f32,
    pub lunge: f32,
    pub lunge_pull: f32,
    pub lunge_haste: f32,
    /// Seconds a broken or spent one's members stay marked, unsteered and
    /// unarmoured, before they are let go (its lump not reused till
    /// then), so the view drains its colour as it scatters
    /// (`Game::lump_looks`); a fizzled one goes at once.
    pub fade: f32,
    /// **The kinds** (owner 04:58Z: "all of them"; a mix of hunters and
    /// kinds with an errand): each one's kind is drawn as it forms, by
    /// these weights (hunter, wanderer, sapper, leech, mortar, pinwheel,
    /// wrecker), among the kinds it has a target for (a sapper or a
    /// wrecker needs something built, a leech a pump, a wanderer a fresh
    /// crystal far off); a cut-off part makes only the runners (hunter,
    /// wanderer, pinwheel). `kind` 1-7 forces one (0 draws).
    pub kinds: [f32; 8],
    pub kind: f32,
    /// **The mortar** (the owner's pick, 2026-11-20 13:21Z, "Mortar
    /// first"): every `lob_every` seconds it throws the slime in a ring
    /// `shell` dish cells thick just outside its body at the nearest
    /// soldier or building within the guns' reach and `lob` dish cells
    /// more of its edge (it forms just outside the guns), each
    /// walker flying the same way (a push, `squad::Burst::push`), so the
    /// ring comes down round the target and lives on there. It does not
    /// walk, and takes half its grade's blows (`armour_at`): strong from
    /// afar, weak up close (the owner's balance rule, 11-18).
    pub lob: f32,
    pub lob_every: f32,
    /// **The pinwheel** (the owner's doc's second proposal, built
    /// 2026-11-20 after the Mortar): a hunter whose body gathers into
    /// three arms that turn about its centre at `spin` turns a second
    /// (`Lump::spin`; the way by the lump it holds, so two turn opposite
    /// ways) and sweep across the squad; its lunge is a faster turn
    /// (x `lunge_pull`) instead of a harder pull. From planet 3. 0.06
    /// since 12-02 evening, with the engine's star leash (`PIN_STAR`): at
    /// 0.2 the arms turned faster than its members could follow and the
    /// body smeared to a blob (the owner, 15:43Z: "I don't see any arms";
    /// the look thread's film had no spoke at any step).
    pub spin: f32,
    /// The pinwheel's pace on top of its grade's (`haste_at`): leaning into
    /// its arms, members spend their steps going round, and without it
    /// one walked at 2.4 units a second against a hunter's 6.3 (median 2
    /// against 4) on the owner's planet 3 and 4 maps, and reached the
    /// squad 3 times of 7. At 3 a lump walking to an aim 40 cells off on
    /// the GPU test world went as far turning as plain (11.5 cells in
    /// 4 s; 2: 7.5), but on the owner's planet 4 the body tore apart along
    /// a rock (spread 1 to 4): its arms now turn only within `spin_near`
    /// dish cells of its prey (45: 90 world units at the run's scale 2;
    /// the first cut compared 90 unscaled, the review lane's catch), and
    /// this is a small push there.
    pub spin_haste: f32,
    pub spin_near: f32,
    pub shell: f32,
    /// **What a throw does** (2026-11-20, after the owner's "a late-game
    /// army crushes minibosses"): the ring thrown stays the mortar's for
    /// `shell_life` seconds, in a lump of its own (`Shell`) aimed at the
    /// target, with the mortar's bite and its armour, and its look, so it
    /// lands and bites as the boss's own; then it is let go into the
    /// slime. Let go as it was thrown (before), the ring landed as
    /// ordinary slime that touches as one walker and the squad shot it.
    pub shell_life: f32,
    /// The wanderer: a fresh crystal (at least `fresh` of its charge left)
    /// at least `far` dish cells off; it roots there `root` seconds, eats,
    /// takes in the slime there (its reach x `grow`), and sets off again.
    pub far: f32,
    pub fresh: f32,
    pub root: f32,
    pub grow: f32,
    /// The leech holds its members in a ring round the pump it sits on,
    /// `ring` x the crystal's radius from its middle (`big::Lump::ring`; 0
    /// sits on it as a disc). 1.5 is just outside the rig, which is drawn
    /// to 1.3 (`pump_rig_r`). Look thread, 11:56Z: sat on the pump, its
    /// members lay under the crystal, the rig and the box, and almost none
    /// of it showed.
    pub ring: f32,
    /// **Warded** (2026-11-26, the owner's "more stronger scarier smarter
    /// better progress ion scaled mini bosses. I think this is
    /// important"): this share of the blows that land on a member glance
    /// off, `ward_lo` to `ward_hi` by grade (0 to 0.95; the engine's
    /// `armoured`, packed in `Lump::armour` bits 8-15). A member takes at
    /// most 15 counted blows (`HURT_BITS`), so a ward is the only way past
    /// that: at 0.5 a member of 15 lasts about 30. The dead end of 11-20
    /// (one sized to the army lived 1-3 s against 50 guns) stands for
    /// size; this is toughness, and the smarter hunt below is how it
    /// meets the guns.
    #[serde(default)]
    pub ward_lo: f32,
    #[serde(default)]
    pub ward_hi: f32,
    /// **Stalks the lone soldier**: a hunter's prey is the soldier with
    /// the least d + `stalk` x 8 x (soldiers within the guns' reach of
    /// it) dish cells, so it goes for the builder, the guard at a pump or
    /// the straggler, not the nearest gun of the blob (0: the nearest, as
    /// before). It keeps its prey while that scores within a fifth of the
    /// best, so it does not swing between two.
    #[serde(default)]
    pub stalk: f32,
    /// **Falls back to feed** (`BossPhase::Back`): a hunter shot under
    /// `back_at` of its first members runs from the squad for up to
    /// `back_secs`, taking in the slime round it (`grow_lump_most`, no
    /// more than it lost, an eighth of its first members a second) until
    /// it is back to nine tenths, then hunts again; at most `backs` times. Its walkers are the slime's own, so
    /// it costs the planet's slime and makes none.
    #[serde(default)]
    pub backs: u32,
    #[serde(default)]
    pub back_at: f32,
    #[serde(default)]
    pub back_secs: f32,
    /// **Forms at the front** (2026-12-02, the owner: "they should be
    /// better at getting to the soldiers or base"; in his 26 logs from
    /// 11-26, 90 formed a median 110 to 290 world units from his squad,
    /// closed on it at about a unit a second against a soldier's 20, and
    /// none bit a soldier). A crowded knot's weight falls as
    /// 1 / (1 + (d / `front`)^4), d its distance in dish cells past the
    /// guns' reach of the player's nearest thing, instead of `near`'s
    /// gentle 1 / (1 + (d / `near`)^2) (0: `near` as before). The crowd a
    /// knot needs falls toward the front too, to `crowd` x `front_crowd`
    /// at the guns' edge: the slime is thinner there.
    #[serde(default)]
    pub front: f32,
    #[serde(default)]
    pub front_crowd: f32,
    /// **The Pouncer** (the hunter, 2026-12-02, the owner's pick of the
    /// behaviour doc): within `stage` dish cells past the guns' reach of
    /// its prey, on a clear line, it crouches `crouch` seconds (clenched
    /// flat where it stands, its tell) and then leaps: its whole body is
    /// thrown at the spot the prey stood on as the crouch began
    /// (`squad::Burst::push`, as the mortar throws), at `pounce_fling` x a
    /// walker's step a fine step, and lands biting. Again `pounce_every`
    /// seconds after (0: no pounce, the old walk in). A squad that moves
    /// during the crouch is not where it lands.
    #[serde(default)]
    pub stage: f32,
    #[serde(default)]
    pub crouch: f32,
    #[serde(default)]
    pub pounce_every: f32,
    #[serde(default)]
    pub pounce_fling: f32,
    /// **The Burrower** (the sapper, 2026-12-02, step 2 of the owner's
    /// pick): on its way to its wall or building, or to its prey with
    /// nothing built, it dives (`Game::burrow`): it gathers into a seed of
    /// `burrow_hold` of itself at its leading edge, lets the rest go as
    /// ordinary slime, and the seed runs at `burrow` times its pace, small
    /// enough to slip past what holds a big body (the owner's sappers
    /// stood still a third of their walk). Within `burrow_near` dish cells
    /// of its goal it rises (`Game::surface`), taking in the slime round
    /// it back up to the size it dived at, and presses in. 0: it walks.
    /// Tried first and dropped (`Reports/dead-ends.md`): sliding its
    /// membership through the slime by re-forming down its way; the slime
    /// between a mini-boss and the squad on planet 2 was a quarter as
    /// thick as the boss, and it went no faster than its feet.
    /// The counter: catch the seed (a tenth of it, and unarmoured by
    /// numbers) before it rises, or burn the slime where it would rise,
    /// so it comes up small.
    /// Since 12-02 afternoon (the owner: it "reappeared away from the
    /// soldiers and then attacked similar to the others") `burrow_hold` is
    /// 1: the whole body goes down as it is, all but untouchable
    /// (`BURIED_ARMOUR`), hunts the squad (no walls: the Wrecker's), rises
    /// with its centre `burrow_near` (4) of its prey and erupts
    /// (`Game::splash`). Under 1 the seed rules above still hold.
    #[serde(default)]
    pub burrow: f32,
    #[serde(default)]
    pub burrow_hold: f32,
    #[serde(default)]
    pub burrow_near: f32,
    /// **The Roller** (the pinwheel, 2026-12-02, step 3 of the owner's
    /// pick): within `stage_reach` of its prey on a clear line, every
    /// `roll_every` seconds, it winds up where it stands for `roll_wind`
    /// seconds (its arms turning, clenched: the tell), then rolls in a
    /// straight line through the spot its prey stood on and `roll_past`
    /// dish cells on, at `roll_haste` x its pace, clenched into a ball, for
    /// at most `roll_for` seconds; once a soldier is in its arms' reach or
    /// the roll is spent, its arms whip round (`BossPhase::Whip`). Step
    /// aside while it winds up. 0: off.
    #[serde(default)]
    pub roll_every: f32,
    #[serde(default)]
    pub roll_wind: f32,
    #[serde(default)]
    pub roll_haste: f32,
    #[serde(default)]
    pub roll_for: f32,
    #[serde(default)]
    pub roll_past: f32,
    /// **The mortar's lead** (step 3): it throws at where a soldier it
    /// targets will be when the shell lands, from the soldier's walk over
    /// the last second, x this (1 full lead, 0 at where it stands). The
    /// lead is cut to `lob` past the guns and to a clear line.
    #[serde(default)]
    pub mortar_lead: f32,
    /// **The Siphon** (the leech, 2026-12-02, step 4): within its body and
    /// `siphon` dish cells of its pump, on a clear line, it stops and
    /// throws a tendril: the `siphon_share` of itself outside the rest,
    /// flung down the line in four bands that land along it, as a lump of
    /// its own (a `Shell` that does not expire) that rings the pump as a
    /// sitting leech does. While at least `siphon_hold` of the tendril's
    /// walkers hold round the pump, the pump's pay goes into the leech
    /// (`Game::leech_on`). Shoot the tendril under that and it is cut: it
    /// throws again `siphon_rest` seconds later. With no lump free it
    /// walks to the pump and sits on it, as before. 0: it walks.
    #[serde(default)]
    pub siphon: f32,
    #[serde(default)]
    pub siphon_share: f32,
    #[serde(default)]
    pub siphon_hold: f32,
    #[serde(default)]
    pub siphon_rest: f32,
    /// **A siphon grows on what it steals** (the owner, 12-02 15:43Z: "for
    /// the siphon to be interesting something needs to happen when it
    /// starts to steal your pump food, like it should grow"): each second,
    /// this many new walkers a unit of food it took, budded round its body
    /// and taken in (`World::spawn_at`, GPU only), up to `SIPHON_GROW_MOST`
    /// times its first count. 0: it only holds the food.
    #[serde(default)]
    pub siphon_grow: f32,
    /// **And it keeps clear of soldiers** (the same note: "it should also
    /// avoid soldiers when it can"): with a living soldier within the
    /// longest gun's reach, the panic margin and this many dish cells more
    /// of its edge, it lets its tendril go and backs away from that
    /// soldier, and comes back once none is. Under 0: it stands its ground.
    #[serde(default)]
    pub siphon_shy: f32,
    /// The Herald's, as `siphon_shy` (12-02 afternoon): it keeps out of
    /// the guns and sends its slime from there. Under 0: it walks on in.
    #[serde(default)]
    pub herald_shy: f32,
    /// The Wrecker's bite on the building it wraps (`BossKind::Wrecker`):
    /// this share of the building's full health a second at grade 0, twice
    /// it at grade 1, on top of what its touching walkers drain as any
    /// slime does.
    #[serde(default)]
    pub wreck: f32,
    /// **The Siege** (`BossKind::Siege`): how far past the guns' reach and
    /// the panic margin it throws, dish cells (the Mortar's `lob` is 30),
    /// how often (seconds), and how far past them it keeps (as
    /// `siphon_shy`; under 0 it walks on in).
    #[serde(default)]
    pub siege_lob: f32,
    #[serde(default)]
    pub siege_every: f32,
    #[serde(default)]
    pub siege_shy: f32,
    /// **The Herald** (the wanderer, 2026-12-02, step 5): every
    /// `herald_every` seconds, with a soldier within `herald_near` dish
    /// cells, the ordinary slime within `herald_reach` dish cells of the
    /// point halfway from its edge to that soldier, up to `herald_take` x
    /// its own members, surges at that soldier as a
    /// body of the herald's colour (a `Shell` aimed at the soldier, at
    /// `herald_haste` x pace, with its bite) for `herald_for` seconds, and
    /// is let go where it got to. The herald itself goes on to its
    /// crystal: kill it and the waves stop. 0: off.
    #[serde(default)]
    pub herald_every: f32,
    #[serde(default)]
    pub herald_reach: f32,
    #[serde(default)]
    pub herald_near: f32,
    #[serde(default)]
    pub herald_take: f32,
    #[serde(default)]
    pub herald_haste: f32,
    #[serde(default)]
    pub herald_for: f32,
}

impl BossRules {
    /// A run's planet `depth` (1 to 8): none on planet 1, then the chance
    /// rises through the run (owner 04:58Z), from a crowding chance every
    /// 150 s and a cut-off part's 2% a second on planet 2 to every 45 s and
    /// 10% on planet 8; at most one at once on planets 2-3, two from 4.
    /// Specks (breakaways) stay more common early (the slime-enemy
    /// thread's).
    ///
    /// None on planet 1 since 2026-11-18 (the owner's play notes, 15:56Z:
    /// "Mini-bosses also shouldn't show up in world one. that should be
    /// part of progression"). Until then the curve started on planet 1;
    /// it moved up a planet unchanged, so planet 2 has what planet 1 had
    /// and planet 8 still has every 45 s and 10%.
    pub fn for_depth(depth: u32) -> BossRules {
        BossRules::for_curve(depth as f32)
    }

    /// `for_depth` at a place `e` on the eight-planet curve (1 to 8), which
    /// a run of another length spreads its planets over
    /// (`run::curve_depth`, 2026-11-24): the same numbers at whole `e`.
    pub fn for_curve(e: f32) -> BossRules {
        if e < 2.0 {
            return BossRules::default();
        }
        let depth = e.min(8.0);
        let t = (depth - 2.0) / 6.0;
        BossRules {
            // Sooner and more often since 2026-11-27 (was every 150 to 45
            // s, first at 90 to 40 s): on the owner's 11-27 run the one
            // threat that cost him soldiers was a mortar landing in his
            // crowd (24 soldiers to 7 in 15 s on step 2), and step 6's five
            // mini-bosses took none of his 63. "Make it harder!" (06:54Z).
            every: 110.0 + (35.0 - 110.0) * t,
            every_sd: 25.0 + (8.0 - 25.0) * t,
            // The first one 60 s after the landing on every planet since
            // 2026-12-23 (was 60 s down to 30 s over the curve): on step 12
            // Fair a Sapper formed at 0:26 and bit the squad at 0:46 and
            // 1:01, before its guns were up. At 60 s, 300 s maps on step 12
            // lost 19 soldiers against 88 (5 maps better, none worse; 90 s
            // was no better than 60), and whole planets on step 12 Fair
            // lasted longer on 4 seeds of 8 and shorter on 1 (sweeps
            // 51438923259 / 51438927687).
            first: 60.0,
            cut: 0.02 + (0.1 - 0.02) * t,
            most: if depth >= 6.0 { 3 } else if depth >= 4.0 { 2 } else { 1 },
            // Weaker on the first planets, all of them stronger by the
            // last, and a wide spread on each. Floor raised 2026-11-22
            // evening (below): grade 0.2 to 0.7 on planet 2 (was 0 to
            // 0.6), 0.6 to 1 by planet 8 as before.
            grade_lo: 0.2 + 0.4 * t,
            grade_hi: 0.7 + 0.3 * t,
            // **Reach the squad** (2026-11-22 evening, the thread "Make
            // the run harder after full-game win"; the owner: "yes" to
            // scaling the mini-bosses). His next run after #721 (build
            // 0509374, planets 2-5): 7 mini-bosses, all broken, none took
            // a soldier; the hunters were shot apart 31 to 43 cells out
            // (under 30% of their first members) and a wanderer never
            // came nearer than 65. So they come faster (pace 1.2 to 1.5
            // times the slime's, before the grade's own `faster`) and
            // break later (under 20% of their first members on planet 2,
            // 12% by planet 8; 30% before). Not size: one sized to the
            // army lived 1-3 s against 50 guns either way (dead-ends,
            // 11-20); his squads were 14 to 35.
            haste: 1.2 + 0.3 * t,
            quorum: 0.2 - 0.08 * t,
            // The mortar from planet 4 (the proposal the owner picked); from
            // planet 3 since 2026-11-27, as the threat that hurt.
            kinds: [1.0, 1.0, 1.0, 1.0, if depth >= 3.0 { 1.0 } else { 0.0 }, if depth >= 3.0 { 1.0 } else { 0.0 }, 1.0, if depth >= 3.0 { 1.0 } else { 0.0 }],
            // Tougher by the planet (2026-11-22, the thread "Make the run
            // harder after full-game win": 54 mini-bosses on the owner's
            // 11-22 run of all 8 planets were all broken, fizzled or spent
            // without a soldier lost, under 90 guns aimed at them first):
            // the weakest grade's blows a member 4 on planet 2 to 10 by
            // planet 8 (the strongest stays at 15, the engine's most,
            // `engine.wgsl` `armoured`), its bite 1 to 4 walkers' on planet
            // 2 to 2 to 6 by planet 8, and a third at once from planet 6.
            armour_lo: 4.0 + 6.0 * t,
            bite_lo: 1.0 + t,
            bite_hi: 4.0 + 2.0 * t,
            // Stronger and smarter by planet (2026-11-26, the owner's
            // "more stronger scarier smarter ... progress ion scaled mini
            // bosses"): a ward of 0 to 25% of blows on planet 2 to 30 to
            // 65% by planet 8, stalking from a light lean on planet 2 to a
            // full one by planet 5, and falling back to feed once on
            // planets 2-4, twice from 5.
            ward_lo: 0.3 * t,
            ward_hi: 0.25 + 0.4 * t,
            stalk: (0.4 + 1.2 * t).min(1.0),
            backs: if depth >= 5.0 { 2 } else { 1 },
            // **Reach the squad, again** (2026-12-02, the owner's pick of
            // the behaviour doc, "All six"): formed at the slime's front
            // and the hunter pounces. Every planet with mini-bosses.
            front: 30.0,
            front_crowd: 0.5,
            // 6 since it hops back out after each (12-02 afternoon), its
            // clock from the hop: a pounce about every 9 s.
            pounce_every: 6.0,
            roll_every: 8.0,
            mortar_lead: 1.0,
            siphon: 30.0,
            herald_every: 6.0,
            // The Burrower: its seed at three times a mini-boss's pace.
            burrow: 3.0,
            ..BossRules::default()
        }
    }

    /// The blows a member of a grade `g` mini-boss takes (`Lump::armour`).
    pub fn armour_at(&self, g: f32) -> u32 {
        (self.armour_lo + (self.armour_hi - self.armour_lo) * g).round().clamp(1.0, 15.0) as u32
    }

    /// The share of blows that glance off a grade `g` member, 0 to 0.95.
    pub fn ward_at(&self, g: f32) -> f32 {
        (self.ward_lo + (self.ward_hi - self.ward_lo) * g).clamp(0.0, 0.95)
    }

    /// `Lump::armour` for a grade `g` member with `blows` blows: the blows
    /// in bits 0-7 and the ward x 256 in bits 8-15 (`ward_at`).
    pub fn armour_word(&self, blows: u32, g: f32) -> u32 {
        blows.min(255) | (((self.ward_at(g) * 256.0).round() as u32).min(255) << 8)
    }

    /// The walkers a member touches as beyond itself (`Lump::bite`).
    pub fn bite_at(&self, g: f32) -> u32 {
        (self.bite_lo + (self.bite_hi - self.bite_lo) * g).round().max(0.0) as u32
    }

    /// Its reach (dish cells) as it forms.
    pub fn reach_at(&self, reach: f32, g: f32) -> f32 {
        reach * (1.0 + self.size * (g - 0.5))
    }

    /// Its leash (`leash` or `clench`) at grade `g`: tighter, stronger.
    pub fn leash_at(&self, leash: f32, g: f32) -> f32 {
        leash * (1.0 - self.tight * g).max(0.1)
    }

    /// Whether `t` ticks into its hunt, at `tps`, falls in a lunge.
    pub fn lunging(&self, t: u64, tps: f32) -> bool {
        let (every, long) = ((self.lunge_every * tps).round() as u64, (self.lunge * tps).round() as u64);
        every > 0 && long > 0 && t % every < long
    }

    /// Its members' pace (`Lump::haste`) as it hunts, never under the
    /// slime's own (1; a `Lump`'s 0 is off, its own pace too).
    pub fn haste_at(&self, g: f32) -> f32 {
        self.haste.max(1.0) * (1.0 + self.faster * g)
    }
}

impl Default for BossRules {
    fn default() -> Self {
        BossRules {
            every: 0.0,
            every_sd: 15.0,
            first: 45.0,
            first_sd: 10.0,
            min: 15.0,
            reach: 6.0,
            crowd: 0.8,
            cut: 0.0,
            cut_least: 400,
            rest: 30.0,
            least: 40,
            most: 2,
            gather: 6.0,
            clench: 1.0,
            // The body probe's held body (aim 30, leash 1.3: compact 1.2,
            // aspect 2, 6 of 6 seeds; `examples/bodyprobe.rs`). 300 since
            // 12-02: the pull is added to what each member smells, and in
            // thick slime the trail and the food's smell drown 30, so a
            // boss crawled (about a unit a second in the owner's logs). On
            // planet 1 (run 1795106014, `hand=pumps`) a leech of 230 stood
            // 15 s 85 units from its pump at 30; at 300 it went 12 units a
            // second and was on the pump in 8 s. A looser leash alone (3)
            // took it 20 units in 14 s.
            pull: 300.0,
            leash: 1.3,
            haste: 1.0,
            quorum: 0.3,
            life: 90.0,
            trip: 90.0,
            near: 40.0,
            grade_lo: 0.0,
            grade_hi: 1.0,
            late: 0.6,
            late_grade: 0.8,
            late_mortar: 3.0,
            sapper_army: 1.0,
            round_far: 160.0,
            // 4 to 15 blows a member against ordinary slime's 1, and
            // touching as 2 to 5 walkers. Packed as it is, each shot that
            // lands blows about 30 members at once (planet 3, seed 1, 8
            // soldiers on free fire, every gun on the mini-boss first): at 5
            // blows a member one of 344 lasted 5 s under fire, about as long
            // as an unarmoured one of 418 had lasted before the squad aimed
            // at mini-bosses first.
            armour_lo: 4.0,
            armour_hi: 15.0,
            bite_lo: 1.0,
            bite_hi: 4.0,
            size: 0.6,
            faster: 0.4,
            tight: 0.25,
            lunge_every: 5.0,
            lunge: 1.0,
            lunge_pull: 2.0,
            lunge_haste: 2.0,
            fade: 1.5,
            kinds: [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            kind: 0.0,
            lob: 30.0,
            lob_every: 5.0,
            spin: 0.06,
            spin_haste: 1.3,
            spin_near: 45.0,
            shell: 1.5,
            shell_life: 8.0,
            far: 40.0,
            fresh: 0.5,
            root: 15.0,
            grow: 2.0,
            ring: 1.5,
            ward_lo: 0.0,
            ward_hi: 0.0,
            stalk: 0.0,
            backs: 0,
            back_at: 0.5,
            back_secs: 10.0,
            burrow: 0.0,
            burrow_hold: 1.0,
            burrow_near: 4.0,
            front: 0.0,
            front_crowd: 1.0,
            stage: 20.0,
            crouch: 1.5,
            pounce_every: 0.0,
            roll_every: 0.0,
            roll_wind: 2.0,
            roll_haste: 3.0,
            // 4 s (from 2.5, 12-02 afternoon): at 2.5 a roll on the look
            // thread's planet-1 rig stopped 25 units short of the squad.
            roll_for: 4.0,
            roll_past: 20.0,
            mortar_lead: 0.0,
            siphon: 0.0,
            siphon_share: 0.25,
            siphon_hold: 6.0,
            siphon_rest: 6.0,
            siphon_grow: 0.5,
            siphon_shy: 0.0,
            herald_shy: 0.0,
            wreck: 0.08,
            siege_lob: 50.0,
            siege_every: 6.0,
            siege_shy: 0.0,
            herald_every: 0.0,
            herald_reach: 25.0,
            herald_near: 60.0,
            herald_take: 0.35,
            herald_haste: 2.0,
            herald_for: 4.0,
            // 1.5, the mortar's (was 3): at 3 a 50-unit leap flew 0.3 s,
            // a streak of a few frames; at 1.5 about 0.7 s, long enough
            // to see it in the air (the look thread's film, 12-02).
            pounce_fling: 1.5,
        }
    }
}

/// What a mini-boss is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum BossPhase {
    /// Clenching where it formed.
    Gather,
    /// Going for soldier `k` (None: no soldier left, it holds).
    Hunt(Option<usize>),
    /// On its errand, going for a point (fine cells): a wanderer's
    /// crystal, a sapper's wall or building, a leech's pump.
    Go((f32, f32)),
    /// There: a wanderer rooted on its crystal (since the tick), a sapper
    /// pressing into the wall, a leech on the pump.
    Sit((f32, f32), u64),
    /// A hunter fallen back to feed (`BossRules::backs`): running for a
    /// point in its own thick slime away from the squad (fine cells),
    /// since the tick, taking in the slime round it as it goes.
    Back((f32, f32), u64),
    /// A hunter crouched to pounce (`BossRules::crouch`), since the tick.
    Crouch(u64),
    /// A hunter in the air (`BossRules::pounce_every`) at a point (fine
    /// cells), till the tick.
    Leap((f32, f32), u64),
    /// A pinwheel winding up to roll (`BossRules::roll_wind`), since the
    /// tick.
    Wind(u64),
    /// A pinwheel rolling (`BossRules::roll_every`) for a point (fine
    /// cells) past where its prey stood, till the tick.
    Roll((f32, f32), u64),
    /// A roller's arms bursting out once its roll hits or ends
    /// (`ROLL_WHIP`), since the tick.
    Whip(u64),
}

/// **What a mini-boss is** (`BossRules::kinds`), the view's kind number
/// (`Game::lump_looks` bits 0-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum BossKind {
    /// Comes for the squads: hunts the nearest soldier, lunging.
    Hunter = 1,
    /// Today's break-away as one body: goes for a far fresh crystal, roots
    /// there and eats, takes in the slime there, and goes on bigger.
    Wanderer = 2,
    /// Goes for what you build: presses into the wall nearest it (or, with
    /// none, the nearest building) and eats through it.
    Sapper = 3,
    /// Goes for a pump and sits on it: the pump's income is its own while
    /// it sits; breaking it pays the stolen food back.
    Leech = 4,
    /// Sits where it formed and lobs the slime round it at the nearest
    /// soldier or building in reach (`BossRules::lob`).
    Mortar = 5,
    /// A hunter whose body turns in arms (`BossRules::spin`).
    Pinwheel = 6,
    /// **The Wrecker** (the owner's card, 2026-12-02 15:49Z: "a seventh,
    /// new kind", the base-wrecker beside the Siphon): goes round your
    /// soldiers (`BossRules::siphon_shy`) for the nearest building none
    /// guards (else the nearest building, else a wall), wraps it and eats
    /// it, `wreck` of its health a second (`Game::wreck`).
    Wrecker = 7,
    /// **The Siege** (the owner's card, 2026-12-02 21:24Z: "a new eighth
    /// kind", the mortar "that goes after bases/pumps and shoots over
    /// walls and longer distances", 15:43Z): it keeps out of the guns
    /// (`siege_shy`), and from `siege_lob` dish cells past their reach
    /// throws shells as the Mortar does, at your nearest building or pump
    /// only, every `siege_every` seconds; its shells fly over walls
    /// (`big::LUMP_LOFT`). The view draws it as a Mortar (`lump_looks`
    /// has three bits for the kind).
    Siege = 8,
}

impl BossKind {
    pub const ALL: [BossKind; 8] = [BossKind::Hunter, BossKind::Wanderer, BossKind::Sapper, BossKind::Leech, BossKind::Mortar, BossKind::Pinwheel, BossKind::Wrecker, BossKind::Siege];

    pub fn name(self) -> &'static str {
        match self {
            BossKind::Hunter => "hunter",
            BossKind::Wanderer => "wanderer",
            BossKind::Sapper => "sapper",
            BossKind::Leech => "leech",
            BossKind::Mortar => "mortar",
            BossKind::Pinwheel => "pinwheel",
            BossKind::Wrecker => "wrecker",
            BossKind::Siege => "siege",
        }
    }

    /// Its kind as the view's three bits read it (`Game::lump_looks`): a
    /// siege draws as a mortar.
    pub fn look(self) -> BossKind {
        if self == BossKind::Siege { BossKind::Mortar } else { self }
    }
}

/// One mini-boss.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Boss {
    /// Its lump (`big::LUMPS`).
    pub lump: usize,
    /// The tick it formed, and where (fine cells).
    pub born: u64,
    pub at: (f32, f32),
    pub cause: BossCause,
    pub phase: BossPhase,
    /// Its members a second after forming (0 until then), and now; its
    /// centre now (fine cells).
    pub first: u32,
    pub members: u32,
    pub centre: (f32, f32),
    /// How strong it is, 0 to 1, drawn when it forms (`BossRules::grade`).
    pub grade: f32,
    pub kind: BossKind,
    /// A leech's take from the pump it sits on (bank food), paid back if
    /// it is broken; a wanderer's crystals rooted on (a bit each, up to 64).
    pub stolen: f32,
    pub visited: u64,
    /// Seconds of its `life` and its `trip` used (`BossRules::life`).
    pub lived: f32,
    pub walked: f32,
    /// Times it has fallen back to feed (`BossRules::backs`).
    #[serde(default)]
    pub backs: u32,
    /// The tick of its last pounce (`BossRules::pounce_every`; 0 none).
    #[serde(default)]
    pub pounced: u64,
    /// A burrower travelling inside the slime (`BossRules::burrow`): the
    /// members its seed dived with, 0 above ground.
    #[serde(default)]
    pub seed: u32,
    /// The tick a burrower last dived (`Game::burrow`).
    #[serde(default)]
    pub dived: u64,
    /// The tick a burrower last rose (`Game::surface`; 0 never): a second
    /// of move 1 for the view.
    #[serde(default)]
    pub rose: u64,
    /// The tick a buried burrower was shaken up by a blast or a burn over
    /// it (`Game::shaken`, 12-25; 0 never): it rose there, early, and
    /// sheds part of itself instead of erupting.
    #[serde(default)]
    pub shaken: u64,
    /// A siphon's tendril (`BossRules::siphon`): its lump + 1, 0 none.
    #[serde(default)]
    pub tendril: u8,
    /// The tick a siphon's tendril was last cut, or a herald's last tell began (0 never).
    #[serde(default)]
    pub cut: u64,
    /// Of `stolen`, the food a siphon has grown into walkers
    /// (`BossRules::siphon_grow`).
    #[serde(default)]
    pub fed: f32,
    /// A pouncer's hop in the air (`Game::pounce`): 1 at its prey, 2
    /// back out of the guns; 0 on the ground.
    #[serde(default)]
    pub hop: u8,
    /// The tick a pouncer last landed on its prey (0: it has hopped back
    /// out since).
    #[serde(default)]
    pub landed: u64,
}

/// What made a mini-boss.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum BossCause {
    /// A crowded knot.
    Crowd,
    /// A part cut off from food.
    Cut,
    /// Staged (a film's `boss=`, a test).
    Staged,
    /// Formed again on its core, the walkers there having taken it back
    /// first (`cores.rs`, 2026-11-20).
    Core,
}

/// How a mini-boss ended.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum BossEnd {
    /// Too few walkers at the knot (`BossRules::least`).
    Fizzled,
    /// Under `quorum` of its first members.
    Broken,
    /// Hunted `life` seconds.
    Spent,
}

/// The coarse squares `Game::slime_parts` joins, in dish cells a side.
pub const PART_BIN: usize = 2;

/// One piece of slime (`Game::slime_parts`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub walkers: u32,
    pub centre: (f32, f32),
    pub r: f32,
    pub squares: usize,
    pub fed: bool,
}

/// The game's mini-boss state.
#[derive(Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Bosses {
    pub live: Vec<Boss>,
    /// Every one that ended, with how and the tick.
    pub ended: Vec<(Boss, BossEnd, u64)>,
    /// The broken and spent still fading (`BossRules::fade`): each one and
    /// the tick it is let go.
    pub fading: Vec<(Boss, u64)>,
    /// Food leeches took from the pumps, and what broken ones paid back.
    pub stolen: f32,
    pub returned: f32,
    /// The tick of the next chance (drawn at the first second, then at
    /// each chance).
    pub next: Option<u64>,
    /// The fullest square a crowding chance last saw (a share of full),
    /// for tuning `BossRules::crowd`.
    pub crowd_top: f32,
    /// Each live one's way to where it is going (`Game::boss_steer`).
    ways: Vec<BossWay>,
    /// How many times one stalled on its way and gathered again (`STALL`).
    pub regrouped: u32,
    /// The mortars' throws still in flight or biting (`BossRules::
    /// shell_life`).
    pub shells: Vec<Shell>,
    /// Walkers thrown, and how many throws kept their own lump.
    pub thrown: u64,
    pub shelled: u32,
    /// Pounces leapt (`BossRules::pounce_every`).
    #[serde(default)]
    pub pounces: u32,
    /// Burrowers' dives (`BossRules::burrow`).
    #[serde(default)]
    pub dives: u32,
    /// Buried burrowers shaken up by a blast or a burn (`Game::shaken`).
    #[serde(default)]
    pub shaken: u32,
    /// This second's blasts', burns' and craters' discs (`World::take_hits`,
    /// x, y, r in dish cells), taken at the top of `time_bosses` and
    /// cleared after its bosses have moved.
    #[serde(skip)]
    pub hits: Vec<(f32, f32, f32)>,
    /// Rollers' rolls (`BossRules::roll_every`).
    #[serde(default)]
    pub rolls: u32,
    /// Siphons' tendrils thrown (`BossRules::siphon`).
    #[serde(default)]
    pub siphons: u32,
    /// Heralds' surges (`BossRules::herald_every`).
    #[serde(default)]
    pub surges: u32,
    /// Each soldier where it stood a game second ago (`BossRules::
    /// mortar_lead`), by index; empty before the first second.
    #[serde(default)]
    pub seen: Vec<(f32, f32)>,
    /// Their own draws, apart from `Game::rng`.
    rng: Rng,
}

/// **A mortar's throw** while it is still the mortar's (`BossRules::
/// shell_life`): its lump, where it was thrown, its mortar's look word
/// (`Game::lump_looks`) and the tick it is let go.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Shell {
    pub lump: usize,
    pub target: (f32, f32),
    pub look: u16,
    pub until: u64,
}

/// **A mini-boss's way** (2026-11-20): the walking distance to its goal
/// (`big::raid_field_for`, on the raids' ground, `Game::slime_ground`), a
/// word a `RAID_BLOCK` block, built off the frame and set a game second
/// after it was started, as a raid's (`raids::Way`), so the game is the
/// same however fast the thread. A lump's pull is straight at its aim, and
/// on the owner's own maps (2026-11-20, nine of his planets 2 to 4, the
/// strategy bot) 11 of 20 mini-bosses stood 10 s or more against rock or a
/// fort's ring, one 64 s; a march walks down its way (`raids::down_way`)
/// and the mini-bosses now do too.
#[derive(Debug)]
#[derive(serde::Serialize, serde::Deserialize)]
struct BossWay {
    lump: usize,
    /// The goal the field leads to (fine cells; None: the nearest live
    /// soldier, a hunter's), and the one being built.
    goal: Option<(f32, f32)>,
    field: Vec<u32>,
    building: Option<(Way, Option<(f32, f32)>)>,
    /// Where it stood when it last got anywhere (fine cells) and the
    /// seconds since (`STALL`).
    mark: (f32, f32),
    still: u32,
}

/// **A body wrapped round rock gathers again on its leading part**
/// (2026-11-20): a lump steers its members by one aim, so a body that has
/// flowed round both sides of a rock pillar is pulled into the rock from
/// one side whatever the aim, its leash holding it on the rock between
/// (on the owner's planet 2, run 1795106014, a wanderer of 249 stood 90 s
/// wrapped round a pillar with its goal in plain sight of one arm). Not
/// two dish cells on in `STALL` seconds of walking a way, and with no
/// soldier near, it forms again round the point a body's length down its
/// way (one and a half times its radius round it), counted as a new body: the arm left behind goes back to the
/// slime, and the re-formed members' hits are healed (`World::form_lump`),
/// which is why it never happens in a fight.
const STALL: u32 = 6;
/// `STALL` with `BossRules::front` on (2026-12-02).
const STALL_FRONT: u32 = 3;

/// A goal that has moved this far (dish cells) from its way's gets a new
/// way (a goal changed: a leech's pump worn down, a sapper through its
/// hole). A hunter's way leads to every live soldier at once
/// (`big::units_field_for`) and is built again each second: a way to the
/// one it hunts was never used, as the nearest soldier changed from one
/// second to the next within the squad (on the bar map it pressed up the
/// rock's near side, its way always a second stale).
const WAY_MOVED: f32 = 6.0;
/// A mortar's thrown walker's speed x `step` (as `RoundRules::fling_speed`,
/// the shove cards' push).
const MORTAR_FLING: f32 = 1.5;
/// The share of a mortar's walkers it keeps when it throws: the rest of
/// its body, and `BossRules::shell` past it, is the throw.
const SHELL_CORE: f32 = 0.6;
/// Ticks a pouncer stays in the air past its flight (`BossPhase::Leap`):
/// the lump's sums lag a step, and its members land over a few.
const LEAP_SETTLE: u64 = 8;
/// **A roller's whip** (12-03): once its roll brings a soldier within
/// its arms' reach (`WHIP_TOUCH` x its body's radius; at its edge, the
/// planet-1 rig's roll stalled 20 units off under the squad's fire and
/// never touched) or is spent, its arms burst out
/// and turn round it for `ROLL_WHIP` seconds at `WHIP_SPIN` x its usual
/// turn, on its own leash, before it hunts again.
const ROLL_WHIP: f32 = 1.5;
const WHIP_TOUCH: f32 = 2.0;
const WHIP_SPIN: f32 = 1.5;
/// Dish cells a burrower must have to go, past `BossRules::burrow_near`,
/// to dive: not a dodge under the squad's guns.
const BURROW_FROM: f32 = 20.0;
/// Seconds of a mortar's tell before each throw (`Game::move_bits`, move
/// 1; the view swells it).
const MORTAR_TELL: f32 = 1.0;
/// The longest a siphon's tendril holds on (seconds) before it is let go
/// and thrown again: two of the four lumps for a leech's whole life left
/// none for the heart or a last stand (the review, 12-02).
const SIPHON_MOST: f32 = 20.0;

/// The most a siphon grows to on what it steals, times its first count
/// (`BossRules::siphon_grow`).
const SIPHON_GROW_MOST: f32 = 3.0;
/// A siphon's tendril rope's half width, dish cells (`Lump::rope`).
const SIPHON_ROPE: f32 = 1.5;
/// How far past a building's touch a wrecker's edge is when it sits on
/// it, dish cells (`wreck_reach`): it sits before its body piles on (the
/// first film's pumps died of its touch on the way in), then covers it.
const WRECK_RING: f32 = 1.5;
/// A wrecker's half width along a wall it eats, dish cells
/// (`Game::wreck_cover`).
const WRECK_WALL: f32 = 2.0;
/// Seconds a wrecker's ring takes to close over its building
/// (`Game::wreck_cover`).
const WRECK_CLOSE: f32 = 4.0;
/// How far past a lump's reach (dish cells) a member can stand: forming
/// counts the cell a walker is in, a fling the walker's point, a cell's
/// diagonal apart.
const MEMBER_EDGE: f32 = 1.5;
/// Seconds a burrower's seed may stay down before it rises where it is.
/// 15 since the whole body goes down (12-02): on the look thread's
/// planet-1 rig a dive went 6 units a second in the open and rose at 10 s
/// 82 units short of the squad.
const BURROW_MOST: f32 = 15.0;
/// A whole burrower's armour while down (`Lump::armour`): 15 blows a
/// member and 94% of blows glancing off, and its knot re-forms (healing
/// them) each second: shots barely touch it underground.
const BURIED_ARMOUR: u32 = 15 | (240 << 8);
/// How far a burrower's eruption throws its outer part (dish cells).
const ERUPT_FLING: f32 = 12.0;
/// How far a pouncer's landing splashes its outer part (dish cells).
const LAND_FLING: f32 = 8.0;
/// Seconds a pouncer stays on its prey before it hops back out.
const LAND_STAY: f32 = 2.0;
/// A crouching pouncer's leash, times its clench (`Game::pounce`).
const CROUCH_BALL: f32 = 0.8;
/// How far past its edge a herald's feeler reaches, dish cells, and for
/// how many seconds of its pulse it holds (`Game::herald_feeler`).
const HERALD_FEELER: f32 = 10.0;
const HERALD_FEELER_FOR: f32 = 1.5;
/// Seconds after a burrower rises before it may dive again.
const BURROW_REST: f32 = 10.0;
/// **Shaken up** (`Game::shaken`, Direction 12-25 after Squad's step 12
/// finding): the share of its members a buried burrower keeps when a blast
/// or a burn over it forces it up; the rest are shaken loose as ordinary
/// slime. Since `burrow_hold` went to 1 (12-02) the whole body went down
/// all but untouchable, and the design's counter (catch the seed before it
/// rises) went with the seed. This is that counter again: hit the ground
/// over it and it comes up where it is, small, and does not erupt.
const SHAKEN_KEEP: f32 = 0.5;
/// How far past a hit's disc its shock reaches a buried body, times the
/// body's radius: on its dome (`view.wgsl`'s `bury_heave`), not its edge.
const SHAKEN_REACH: f32 = 0.5;
/// The plants a buried burrower presses down as it goes (`World::trample`
/// to this, its body's width): the furrow it leaves on grown ground, so
/// its way in reads behind its dome.
const BURROW_TROD: f32 = 0.15;
const BURROW_TROD_W: f32 = 0.6;

impl Bosses {
    /// Every way still building waited for (`Game::save`).
    pub(super) fn settle_ways(&mut self) {
        for w in &mut self.ways {
            if let Some((way, _)) = &mut w.building {
                way.settle();
            }
        }
    }
}

impl Bosses {
    pub fn new(seed: u64) -> Bosses {
        Bosses { live: Vec::new(), ended: Vec::new(), fading: Vec::new(), stolen: 0.0, returned: 0.0, next: None, crowd_top: 0.0, ways: Vec::new(), regrouped: 0, shells: Vec::new(), thrown: 0, shelled: 0, pounces: 0, dives: 0, shaken: 0, hits: Vec::new(), rolls: 0, siphons: 0, surges: 0, seen: Vec::new(), rng: Rng::new(seed ^ 0xb055_5eed) }
    }

    /// A normal draw (Box-Muller) with mean `m` and spread `sd`.
    fn normal(&mut self, m: f32, sd: f32) -> f32 {
        let u = self.rng.f32().max(1e-7);
        let v = self.rng.f32();
        m + sd * (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
}

impl Default for Bosses {
    fn default() -> Self {
        Bosses::new(0)
    }
}

impl<W: World> Game<W> {
    /// Once a game second: each mini-boss's count, phase and aim, and a
    /// new one when a chance comes.
    pub(super) fn time_bosses(&mut self) {
        let r = self.rules.boss;
        let now = self.world.ticks();
        // This second's hits (a test may lay its own before the second).
        let taken = self.world.take_hits();
        self.bosses.hits.extend(taken);
        let tps = self.rules.tps as f32;
        let secs = move |s: f32| (s.max(0.0) * tps).round() as u64;
        let lumps = self.world.lumps();
        // The faded are let go.
        let world = &mut self.world;
        self.bosses.fading.retain(|&(b, until)| {
            let keep = now < until;
            if !keep {
                world.form_lump(b.lump, None);
            }
            keep
        });
        // Throws past their time are let go into the slime.
        self.bosses.shells.retain(|sh| {
            let keep = now < sh.until;
            if !keep {
                world.set_lump(sh.lump, Lump::default());
                world.form_lump(sh.lump, None);
            }
            keep
        });
        // The ways of those gone are dropped (a way still being built
        // finishes on its own thread and is thrown away).
        let held: Vec<usize> = self.bosses.live.iter().map(|b| b.lump).collect();
        self.bosses.ways.retain(|w| held.contains(&w.lump));
        let mut k = 0;
        while k < self.bosses.live.len() {
            let mut b = self.bosses.live[k];
            let (members, centre) = lumps[b.lump].map_or((0, b.centre), |(x, y, n)| (n, (x, y)));
            // Where it was a second ago: a buried burrower crosses about
            // ten cells a second, so a hit counts along that way (`shaken`).
            let was = b.centre;
            (b.members, b.centre) = (members, centre);
            // Counted at the first second after forming (the lump's sums
            // come with the next step's results on either engine).
            let first = b.first == 0 && now > b.born;
            if first {
                b.first = members;
            }
            let leaping = matches!(b.phase, BossPhase::Crouch(..) | BossPhase::Leap(..));
            let end = if first && members < r.least.max(1) {
                Some(BossEnd::Fizzled)
            // A burrower's seed is not broken (`BossRules::burrow`): it
            // dives as a tenth of itself and is judged once it rises.
            // Nor is a pouncer in the air: its thrown walkers are not
            // counted till they land, and a leap of over a second read as
            // 10 of 73 members and broke it mid-flight (the review, 12-02).
            } else if b.first > 0 && b.seed == 0 && !leaping && (members as f32) < r.quorum * b.first as f32 {
                Some(BossEnd::Broken)
            } else if b.lived > r.life || b.walked > r.trip {
                Some(BossEnd::Spent)
            } else {
                None
            };
            if let Some(e) = end {
                // Unsteered and unarmoured at once; a broken or spent one's
                // members stay marked while it fades. A broken leech's
                // take drains back to the bank.
                self.world.set_lump(b.lump, Lump::default());
                if e == BossEnd::Broken && b.stolen > 0.0 {
                    self.earn(Got::Returned, b.stolen);
                    self.bosses.returned += b.stolen;
                }
                // Its tendril goes with it (let go next second).
                self.cut_tendril(&mut b, now);
                if e == BossEnd::Fizzled || r.fade <= 0.0 {
                    self.world.form_lump(b.lump, None);
                } else {
                    self.bosses.fading.push((b, now + secs(r.fade).max(1)));
                }
                self.bosses.ended.push((b, e, now));
                self.bosses.live.remove(k);
                continue;
            }
            let hunt = b.born + secs(r.gather);
            // Buried only while `burrow` says so again this second.
            let seed = std::mem::replace(&mut b.seed, 0);
            // **Falling back to feed** (`BossRules::backs`): a hunter shot
            // under `back_at` of its first members runs into its own thick
            // slime away from the squad, taking it in, and hunts again
            // when it is back to nine tenths or `back_secs` are up.
            let hunter = matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel);
            if hunter && now >= hunt && !leaping && b.first > 0 && b.backs < r.backs && !matches!(b.phase, BossPhase::Back(..)) && (members as f32) < r.back_at * b.first as f32 {
                if let Some(p) = self.back_point(centre) {
                    b.phase = BossPhase::Back(p, now);
                    b.backs += 1;
                }
            }
            let back = match b.phase {
                BossPhase::Back(p, since) if (members as f32) < 0.9 * b.first as f32 && now < since + secs(r.back_secs) => Some(p),
                BossPhase::Back(..) => {
                    b.phase = BossPhase::Hunt(None);
                    None
                }
                _ => None,
            };
            let round = now >= hunt && matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel) && self.boss_late() && self.army_scale() >= 1.0;
            // A burrower (`burrow`) hunts the squad, not walls: the
            // Wrecker goes for your base (the owner's card, 12-02 15:49Z).
            let burrower = b.kind == BossKind::Sapper && r.burrow > 0.0;
            let errand = if now < hunt || matches!(b.kind, BossKind::Mortar | BossKind::Siege) || back.is_some() || burrower {
                None
            } else if round {
                self.round_errand(&mut b, now)
            } else if matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel) {
                None
            } else {
                self.errand(&mut b, now)
            };
            // A siphon's tendril is let go once its leech is no longer on
            // its way to the pump it holds (the pump gone, another pump its
            // goal, hunting or fed back) or its shell ran out: left on, it
            // held a lump to the leech's end and the leech stood clenched
            // every second (the review of the moves, 12-02).
            if b.tendril > 0 {
                let tl = b.tendril as usize - 1;
                let on = matches!(b.phase, BossPhase::Go(_)) && errand.is_some_and(|q| self.bosses.shells.iter().any(|sh| sh.lump == tl && (sh.target.0 - q.0).hypot(sh.target.1 - q.1) < 1.0));
                if !on {
                    self.cut_tendril(&mut b, now);
                }
            }
            let size = self.world.size();
            let cell = move |p: (f32, f32)| crate::mould::larder_world::raid_cell(p, size);
            let strong = Lump { armour: r.armour_word(r.armour_at(b.grade), b.grade), bite: r.bite_at(b.grade), ..Lump::default() };
            let leash = r.leash_at(r.leash, b.grade);
            let clench = r.leash_at(r.clench, b.grade);
            let haste = r.haste_at(b.grade);
            let go = move |p: (f32, f32)| Lump { aim: cell(p), pull: r.pull, leash, haste, ..strong };
            // On the way (an errand's walk, a hunt): down its way round
            // rock and the slime's own walls, not straight at it.
            let body = (members as f32 / std::f32::consts::PI).sqrt();
            let regrouped = self.bosses.regrouped;
            let lump = if now < hunt {
                b.phase = BossPhase::Gather;
                Lump { aim: cell(centre), leash: clench, ..strong }
            } else if let Some(p) = back {
                // It takes in no more than it lost, an eighth of its first
                // members a second at most, from the slime round its body
                // (the wanderer's reach), and runs a third faster. Taking
                // all it lost at once (the first cut) healed a hunter of
                // 184 back to 362 in one second on planet 3 (run 1, step
                // 4), and read as nothing: now it swells over 4 s or more.
                let reach = (body * r.grow / self.world.scale()).clamp(1.0, 2.0 * r.reach);
                self.world.grow_lump_most(b.lump, (centre, reach), b.first.saturating_sub(members).min(b.first.div_ceil(8)));
                let aim = self.boss_steer(b.lump, p, false, centre, body);
                Lump { haste: haste * 1.3, ..go(aim) }
            } else if let Some(away) = if b.kind == BossKind::Siege { self.shy_of(centre, body, r.siege_shy) } else { None } {
                // A siege keeps out of the guns, as a siphon does.
                b.phase = BossPhase::Go(away);
                go(away)
            } else if matches!(b.kind, BossKind::Mortar | BossKind::Siege) {
                // Held on where it sat down (its aim its own centre let the
                // body drift with the slime round it: 28 cells in 11 s on
                // the CPU dish).
                let siege = b.kind == BossKind::Siege;
                let hold = Lump { aim: cell(b.at), pull: 0.5 * r.pull, leash: clench, armour: r.armour_word(r.armour_at(0.5 * b.grade), b.grade), ..strong };
                if self.mortar(&mut b, centre, body, now, secs(if siege { r.siege_every } else { r.lob_every }), siege) {
                    hold
                } else {
                    // Nothing in reach along a clear line: it walks toward
                    // the player's nearest thing until something is, on its
                    // trip's clock. Sitting where it formed, one on the
                    // owner's planet 4 (run 1795119328) never threw in
                    // 90 s, its nearest thing past its reach.
                    let things = if siege { self.siege_things() } else { self.player_things() };
                    let near = things.into_iter().min_by(|a, c| (a.0 - centre.0).hypot(a.1 - centre.1).total_cmp(&(c.0 - centre.0).hypot(c.1 - centre.1)));
                    match near {
                        Some(p) => {
                            b.phase = BossPhase::Go(p);
                            go(self.boss_steer(b.lump, p, false, centre, body))
                        }
                        None => hold,
                    }
                }
            } else if let Some(away) = if b.kind == BossKind::Wanderer && r.herald_every > 0.0 { self.shy_of(centre, body, r.herald_shy) } else { None } {
                // **The Herald stays behind its slime** (the owner, 12-02
                // 15:47Z: "the heralds main goal is to support the slime
                // near it, but ... it just goes near the soldiers by itself
                // and gets shot"): with a soldier within the guns' reach,
                // the panic margin and `herald_shy`, it backs off, and
                // sends the slime between at the squad from there.
                go(away)
            } else if let Some(p) = errand {
                // On its errand: going there, or sitting on it (a wanderer
                // rooted and eating, a leech holding on, both clenched; a
                // sapper pressing into the wall).
                match (b.phase, b.kind) {
                    (BossPhase::Sit(..), BossKind::Sapper | BossKind::Hunter | BossKind::Pinwheel) => go(p),
                    // Round the squad: aimed past it, not through its guns.
                    (_, BossKind::Hunter | BossKind::Pinwheel) => go(self.boss_steer(b.lump, self.round_squad(centre, p, body), false, centre, body)),
                    (BossPhase::Sit(_, since), BossKind::Wrecker) => self.wreck_cover(p, body, now.saturating_sub(since), strong, clench),
                    (BossPhase::Sit(..), kind) => {
                        // A leech rings its pump (`ring`): the pull still
                        // presses it in, onto the ring's inner edge.
                        let ring = if kind == BossKind::Leech { self.leech_ring(p) } else { 0.0 };
                        Lump { aim: cell(p), pull: 0.5 * r.pull, leash: clench, ring, ..strong }
                    }
                    // Standing off on purpose is no stall: counted as one,
                    // it regrouped every 3 s and counted its quorum again,
                    // 54 to 36 walkers, under `least` (the review, 12-02).
                    // Round the soldiers while its building is unguarded;
                    // with every one guarded it goes in anyway (on run
                    // 1795106014's planet 1, `hand=pumps`, the squad stood
                    // by both pumps and a shy wrecker hovered 40 s).
                    (BossPhase::Go(_), BossKind::Wrecker) => {
                        let guard = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * self.world.scale();
                        let guarded = self.soldiers.iter().any(|s| s.alive && (s.x - p.0).hypot(s.y - p.1) < guard);
                        match if guarded { None } else { self.shy_of(centre, body, r.siphon_shy) } {
                            Some(away) => go(away),
                            None => go(self.boss_steer(b.lump, p, false, centre, body)),
                        }
                    }
                    (BossPhase::Go(_), BossKind::Leech) if r.siphon > 0.0 => match self.shy_of(centre, body, r.siphon_shy) {
                        // Soldiers near: tendril let go, backing off.
                        Some(away) => {
                            self.cut_tendril(&mut b, now);
                            go(away)
                        }
                        None => match self.siphon(&mut b, p, centre, body, now, strong, clench) {
                            Some(l) => {
                                self.hold_still(b.lump, centre);
                                l
                            }
                            None => go(self.boss_steer(b.lump, p, false, centre, body)),
                        },
                    },
                    (BossPhase::Go(_), BossKind::Sapper) if r.burrow > 0.0 && b.visited == 0 => {
                        // Nor is a seed's crawl: a regroup would count the
                        // seed as the whole body and fizzle it.
                        if seed > 0 {
                            self.hold_still(b.lump, centre);
                        }
                        let aim = self.boss_steer(b.lump, p, false, centre, body);
                        self.burrow(&mut b, seed, p, aim, (was, centre), body, strong, clench, now).unwrap_or_else(|| go(aim))
                    }
                    _ => go(self.boss_steer(b.lump, p, false, centre, body)),
                }
            } else if let Some(l) = match b.kind {
                BossKind::Hunter if r.pounce_every > 0.0 => self.pounce(&mut b, centre, body, now, strong, clench),
                BossKind::Pinwheel if r.roll_every > 0.0 => self.roll(&mut b, centre, body, now, strong, clench),
                _ => None,
            } {
                l
            } else {
                let keep = if let BossPhase::Hunt(p) = b.phase { p } else { None };
                let prey = self.boss_prey(centre, keep);
                b.phase = BossPhase::Hunt(prey);
                // A burrower with nothing built hunts as it goes to a wall:
                // through its slime
                // (on planet 2 with the greedy hand, which builds no walls,
                // a sapper only ever hunted).
                let dug = match prey {
                    Some(s) if b.kind == BossKind::Sapper && r.burrow > 0.0 => {
                        let to = (self.soldiers[s].x, self.soldiers[s].y);
                        if seed > 0 {
                            self.hold_still(b.lump, centre);
                        }
                        let aim = self.boss_steer(b.lump, to, true, centre, body);
                        self.burrow(&mut b, seed, to, aim, (was, centre), body, strong, clench, now)
                    }
                    _ => None,
                };
                match (prey, dug) {
                    (_, Some(l)) => l,
                    (Some(s), None) => {
                        // The lunge: harder and faster for a moment.
                        let (pull, haste) = if r.lunging(now - hunt, tps) { (r.lunge_pull.max(0.0), r.lunge_haste.max(1.0)) } else { (1.0, 1.0) };
                        let aim = self.boss_steer(b.lump, (self.soldiers[s].x, self.soldiers[s].y), true, centre, body);
                        // A pinwheel's arms turn at one rate: the engine
                        // sets them at `spin` x its step count, so a faster
                        // turn for the lunge (tried first) jumped them round.
                        // Its arms only near its prey (`spin_near`): turning
                        // the whole way, leaning into the arms halved its
                        // pace (2.4 units a second against a hunter's 6.3,
                        // the squad reached 3 times of 7 on the owner's
                        // planet 3 and 4 maps), and three times the haste
                        // to make up for it tore the body apart on rock.
                        // Far off it walks as a compact hunter; close, it
                        // unfurls, which is also its tell.
                        let near = (self.soldiers[s].x - centre.0).hypot(self.soldiers[s].y - centre.1) < r.spin_near * self.world.scale();
                        let spin = if b.kind == BossKind::Pinwheel && near {
                            let way = if b.lump.is_multiple_of(2) { 1.0 } else { -1.0 };
                            way * r.spin * std::f32::consts::TAU / (tps * self.world.fine_steps().max(1) as f32)
                        } else {
                            0.0
                        };
                        let haste = if spin != 0.0 { haste * r.spin_haste.max(1.0) } else { haste };
                        Lump { aim: cell(aim), pull: r.pull * pull, leash, haste: r.haste_at(b.grade) * haste, spin, ..strong }
                    }
                    (None, None) => Lump { aim: cell(centre), leash, ..strong },
                }
            };
            if seed > 0 && b.seed == 0 {
                self.surface(&mut b, seed, centre, now);
            } else if b.kind == BossKind::Sapper && r.burrow_hold >= 1.0 && b.rose > 0 && now >= b.rose + secs(1.0) && now < b.rose + secs(2.0) {
                if b.shaken == b.rose {
                    // **Shaken up** (`shaken`): no eruption; it keeps
                    // `SHAKEN_KEEP` of itself round its centre and lets the
                    // rest go, the second after it rose (its members have
                    // landed by then).
                    let keep = (SHAKEN_KEEP * b.members as f32).max(1.0);
                    let sc = self.world.scale();
                    let reach = self.reach_holding(centre, (body / sc).max(1.0), keep);
                    self.world.form_lump(b.lump, Some((centre, reach)));
                } else {
                    // **It erupts**, the second after it rose (`surface`).
                    self.splash(b.members, centre, ERUPT_FLING);
                }
            }
            if b.kind == BossKind::Wanderer && r.herald_every > 0.0 && now >= hunt {
                self.herald(&mut b, centre, body, now);
            }
            if let (BossKind::Wrecker, BossPhase::Sit(q, _)) = (b.kind, b.phase) {
                self.wreck(&b, q);
            }
            if b.kind == BossKind::Leech && r.siphon_grow > 0.0 && b.stolen > b.fed {
                self.siphon_grow(&mut b, centre, body);
            }
            let lump = if b.kind == BossKind::Wanderer && r.herald_every > 0.0 { self.herald_feeler(&b, centre, body, now).unwrap_or(lump) } else { lump };
            self.world.set_lump(b.lump, lump);
            // Gathered again (`STALL`): counted again as a new body next
            // second, so a remnant under `least` fizzles and the quorum is
            // the new body's.
            if self.bosses.regrouped != regrouped {
                b.first = 0;
            }
            // A second of its life, or of its walk: a leech's or a
            // sapper's way to its errand (not a sapper's way on through
            // its hole, `visited` 1), a mortar's to a shot and a late
            // runner's round a big squad are its trip.
            // A runner still on its way to the front (`BossRules::front`,
            // 2026-12-02) walks on its trip's clock too, so its `life`
            // starts where the fight does: in the owner's logs a hunter
            // spent its 90 s walking and stood still, its clock run out,
            // 70 units short.
            let far = r.front > 0.0
                && match b.phase {
                    BossPhase::Hunt(Some(s)) if s < self.soldiers.len() => (self.soldiers[s].x - centre.0).hypot(self.soldiers[s].y - centre.1) > self.stage_reach(body),
                    _ => false,
                };
            if now >= hunt {
                match (b.phase, b.kind, b.visited) {
                    (BossPhase::Go(_), BossKind::Leech | BossKind::Sapper, 0) | (BossPhase::Go(_), BossKind::Mortar | BossKind::Siege | BossKind::Hunter | BossKind::Pinwheel, _) => b.walked += 1.0,
                    (BossPhase::Hunt(_), BossKind::Hunter | BossKind::Pinwheel, _) if far => b.walked += 1.0,
                    _ => b.lived += 1.0,
                }
            }
            self.bosses.live[k] = b;
            k += 1;
        }
        self.bosses.hits.clear();
        // Where each soldier stands, for next second's mortar leads.
        self.bosses.seen = self.soldiers.iter().map(|s| (s.x, s.y)).collect();
        // A boss forms only while another lump stays free after it (the
        // Enemy lane's review of 11-22, with `most` 3 from planet 6): the
        // world's `LUMPS` (4) also carry raid marches, fruits, mortar
        // shells (two free, below) and the last-stand heart, and three
        // bosses would leave them one.
        let room = |g: &Self| (0..LUMPS).filter(|&l| !g.lump_taken(l)).count() >= 2;
        if (r.every <= 0.0 && r.cut <= 0.0) || self.bosses.live.len() >= r.most.min(LUMPS) || !room(self) {
            return;
        }
        // A big part cut off from food: each second's chance, once the
        // landing's grace is over, away from the live ones and from where
        // one ended lately.
        if r.cut > 0.0 && now >= secs(r.first) {
            let parts = self.slime_parts();
            let near = r.reach * self.world.scale();
            let rest = secs(r.rest);
            for p in parts.iter().filter(|p| !p.fed && p.walkers >= r.cut_least) {
                let by = |c: (f32, f32)| (c.0 - p.centre.0).hypot(c.1 - p.centre.1) < p.r + near;
                let lately = self.bosses.ended.iter().rev().take_while(|e| now < e.2 + rest).any(|e| by(e.0.centre));
                if self.bosses.live.len() >= r.most.min(LUMPS) || !room(self) || lately || self.bosses.live.iter().any(|b| by(b.centre)) {
                    continue;
                }
                if self.bosses.rng.f32() < r.cut {
                    let reach = (p.r / self.world.scale()).clamp(1.0, 2.0 * r.reach);
                    self.form_boss(p.centre, reach, BossCause::Cut);
                }
            }
        }
        if r.every <= 0.0 {
            return;
        }
        let gap = |bs: &mut Bosses, m: f32, sd: f32| secs(bs.normal(m, sd).max(r.min));
        let next = match self.bosses.next {
            Some(t) => t,
            None => {
                let t = now + gap(&mut self.bosses, r.first, r.first_sd);
                self.bosses.next = Some(t);
                t
            }
        };
        // A chance waits for a crowded knot: tried each second once due.
        if now < next || self.bosses.live.len() >= r.most.min(LUMPS) || !room(self) {
            return;
        }
        if let Some(at) = self.crowded_knot(None) {
            self.bosses.next = Some(now + gap(&mut self.bosses, r.every, r.every_sd));
            self.form_boss(at, r.reach, BossCause::Crowd);
        }
    }

    /// The ground a mini-boss walks and throws over: the slime's ground
    /// (`slime_ground`: rock, the slime's and the player's walls closed)
    /// with deep water closed too.
    fn boss_ground(&self) -> Option<(Vec<bool>, usize, usize)> {
        self.slime_ground().map(|(mut g, w, h)| {
            let open = self.world.open_cells();
            if open.len() == g.len() {
                for (a, o) in g.iter_mut().zip(open) {
                    *a &= o;
                }
            }
            (g, w, h)
        })
    }

    /// The ground a siege's shell flies over (`big::LUMP_LOFT`): the map's
    /// open ground and your walls' cells (not agar, so the first cut, open
    /// ground alone, had a siege walk round a wall to its turret, 12-02).
    fn open_ground(&self) -> Option<(Vec<bool>, usize, usize)> {
        self.world.raid_ground().map(|(mut g, w, h)| {
            let open = self.world.open_cells();
            if open.len() == g.len() {
                for (i, (a, o)) in g.iter_mut().zip(open).enumerate() {
                    *a = (*a && o) || self.world.wall_cell(i);
                }
            }
            (g, w, h)
        })
    }

    /// What a siege throws at: your standing buildings and pumps, not your
    /// walls or soldiers.
    fn siege_targets(&self) -> Vec<(f32, f32)> {
        self.buildings.iter().filter(|w| w.alive && !matches!(w.kind, Kind::Wall { .. })).map(|w| w.at).collect()
    }

    /// What a siege throws at: your buildings, and with none left your
    /// soldiers, as a mortar (over walls still). Buildings only, it sat
    /// still once it had shelled the planet-1 rig's turret down in two
    /// throws (12-02), the squad 100 cells off.
    fn siege_things(&self) -> Vec<(f32, f32)> {
        let b = self.siege_targets();
        if b.is_empty() { self.player_things() } else { b }
    }

    /// **A mortar's second** (`BossRules::lob`): its target, the nearest
    /// soldier or building past its body and within `lob` dish cells of its
    /// edge, kept in its phase (`Sit`, with the tick it last threw), and,
    /// `every` ticks after its last throw, the throw: the ring `shell`
    /// dish cells thick round its body pushed at the target as one (a
    /// fling with a heading, `squad::Burst::push`, every walker the same
    /// way for the same steps), so the ring lands round the target. Its
    /// walkers thrown are counted in `visited`.
    /// False with nothing in reach along a clear line: it walks then.
    fn mortar(&mut self, b: &mut Boss, centre: (f32, f32), body: f32, now: u64, every: u64, siege: bool) -> bool {
        let r = self.rules.boss;
        let sc = self.world.scale();
        // A siege (`BossKind::Siege`) throws farther, at buildings only,
        // over walls.
        let lob = if siege { r.siege_lob } else { r.lob };
        let reach = body + (self.gun_range_max() + self.rules.panic_margin.max(0.0) + lob.max(0.0)) * sc;
        let d = |p: (f32, f32)| (p.0 - centre.0).hypot(p.1 - centre.1);
        // Only along a clear line: a thrown walker that meets rock, deep
        // water or a wall turns aside and lands there, and on the owner's
        // planet 4 (run 1795038793) the first throws filmed splashed on a
        // rock ridge between it and the squad. Your walls block it.
        // The whole band it throws, not only its middle line (12-02): the
        // ring flies as a block along one heading (a push), so a walker at
        // its side flies its own parallel line, and one that meets rock
        // takes a new heading at random and flies on (`fly`). On the look
        // thread's planet-1 rig (run 1795038793, boss_kind=5) a mortar
        // sat at the mouth of the Drifter's rock ring threw with its middle
        // clear: much of the ring struck the ring wall and flew off over
        // 100 cells east into the ring, where the shell's pull, a
        // straight line, held them against the rock (median 98-120 cells
        // from the target for its whole life). Lines that start off the
        // ground carry no walkers, so a wall along its side doesn't stop it.
        let ground = if siege { self.open_ground() } else { self.boss_ground() };
        let short = 4.0 * sc;
        // As wide as the ring can reach (twice its body, and `shell`): with
        // the body's radius and lines at a half and a whole of it, the
        // first throw from that mouth still lost most of its ring, its
        // walkers 20 to 30 cells out on the ring wall's side.
        let band = 2.0 * body + r.shell.max(0.0) * sc;
        let seen = |p: (f32, f32)| ground.as_ref().is_none_or(|(g, w, h)| band_clear(g, *w, *h, centre, p, band, short));
        let things = if siege { self.siege_things() } else { self.player_things() };
        let target = things.into_iter().filter(|&p| d(p) > body && d(p) <= reach && seen(p)).min_by(|a, c| d(*a).total_cmp(&d(*c)));
        let Some(t) = target else { return false };
        // Its lead (`mortar_lead`): a soldier's walk over the last second
        // carried on for the shell's flight, cut back toward the target
        // till it is in reach on a clear line.
        let lead = |g: &Self, t: (f32, f32)| -> (f32, f32) {
            let k = g.soldiers.iter().position(|s| s.alive && (s.x, s.y) == t);
            let Some(was) = k.and_then(|k| g.bosses.seen.get(k).copied()) else { return t };
            let per = (g.world.walker_step() * MORTAR_FLING).max(1e-3);
            let flight = d(t) / per / (g.world.fine_steps().max(1) as f32 * g.rules.tps as f32);
            let (vx, vy) = (t.0 - was.0, t.1 - was.1);
            // A soldier that jumped (a new life, a teleport) is not led.
            if vx.hypot(vy) > 40.0 * sc {
                return t;
            }
            let x = r.mortar_lead.max(0.0) * flight;
            // On the map: `line_clear` counts off it clear.
            let (w, h) = g.world.size();
            let on = |q: (f32, f32)| (q.0.clamp(0.0, w as f32 - 1.0), q.1.clamp(0.0, h as f32 - 1.0));
            (0..=4).map(|i| 1.0 - i as f32 / 4.0).map(|f| on((t.0 + vx * x * f, t.1 + vy * x * f))).find(|&p| d(p) > body && d(p) <= reach && seen(p)).unwrap_or(t)
        };
        let t = if r.mortar_lead > 0.0 { lead(self, t) } else { t };
        let last = match b.phase {
            BossPhase::Sit(_, t) => t,
            // Arrived from a walk (or first sat): held here from now on,
            // and its first throw `MORTAR_TELL` on, after its tell (thrown
            // at once, the first throw and each after a walk came with no
            // warning, led: the review, 12-02).
            _ => {
                b.at = centre;
                (now + (MORTAR_TELL * self.rules.tps as f32).round() as u64).saturating_sub(every.max(1)).max(1)
            }
        };
        b.phase = BossPhase::Sit(t, last);
        if now < last + every.max(1) {
            return true;
        }
        // `walker_step` is in fine cells, as the target's distance.
        let per = (self.world.walker_step() * MORTAR_FLING).max(1e-3);
        let steps = (d(t) / per).round().clamp(1.0, u16::MAX as f32) as u16;
        // The throw is its body's outer part, past the disc holding
        // `SHELL_CORE` of its walkers out to `shell` dish cells past its
        // edge, let go of first
        // so no member flies (a member thrown stays one, lands by the
        // target and runs home past its leash, dragging the centre after
        // it: a staged one of 47 on the CPU dish drifted 20 cells toward
        // the squad). From one and a half radii, its first version, a
        // throw took only the slime round it: after the first, the throws
        // on the owner's planet 4 (run 1795038793) took 1 walker each.
        // Measured on the mould grid, not from its walker count: a
        // mortar clenched on its spot packs its walkers two to a cell (a
        // spread of 0.55 of a packed disc's on the owner's planet 4), so
        // a ring from 0.7 to 1 of the packed radius held 7 to 12 of 244.
        let n = b.members.max(1) as f32;
        let inner = self.reach_holding(centre, (body / sc).max(1.0), SHELL_CORE * n);
        let outer = self.reach_holding(centre, (2.0 * body / sc).max(inner + 1.0), n).max(inner) + r.shell.max(0.1);
        self.world.form_lump(b.lump, Some((centre, inner)));
        // The ring a lump of its own (`Shell`), when one is free: it grows
        // from the walkers in no lump in the ring, flies as one (a flung
        // walker keeps its lump) and lands as the mortar's own, aimed at
        // the target, with its bite and its look.
        // Only while another lump stays free after it (the review lane,
        // 11-20): the world has `LUMPS` (4) for bosses, marches, fruits
        // and shells, and a mortar throwing every 5 s with shells living
        // 8 s held three, so a raid found none and streamed loose, a fruit
        // could not start and no other boss could form. Without a lump the
        // ring flies as ordinary slime, as before shells.
        let free: Vec<usize> = (0..crate::mould::big::LUMPS).filter(|&l| !self.lump_taken(l)).collect();
        let free = if free.len() >= 2 { free.first().copied() } else { None };
        if let Some(sl) = free {
            self.world.grow_lump(sl, (centre, outer));
            let cell = crate::mould::larder_world::raid_cell(t, self.world.size());
            // No leash: a ring walker the throw missed stays by the
            // mortar as a member, and with one the landed shell ran back
            // to its members' centre, halfway home, as a stream (filmed
            // on the owner's planet 4, run 1795038793 at 1:34). Its pull
            // brings every member to the target instead.
            let loft = if siege { crate::mould::big::LUMP_LOFT } else { 0 };
            self.world.set_lump(sl, Lump { aim: cell, pull: r.pull, armour: r.armour_word(r.armour_at(0.5 * b.grade), b.grade) | loft, bite: r.bite_at(b.grade), ..Lump::default() });
            let look = self.lump_looks()[b.lump];
            self.bosses.shells.push(Shell { lump: sl, target: t, look, until: now + ((r.shell_life.max(0.0) * self.rules.tps as f32).round() as u64).max(1) });
            self.bosses.shelled += 1;
        }
        // From `MEMBER_EDGE` past `inner`: forming counts a walker's cell
        // (floored), the fling its point, so a member on the edge was
        // flung and, landing far off, ran home (the mortar's test, once its
        // first throw waited on its tell).
        let throw = Burst { at: (centre.0 / sc, centre.1 / sc), r: (inner + MEMBER_EDGE).min(outer), fling: outer, fling_steps: steps, push: Some((t.1 - centre.1).atan2(t.0 - centre.0)), ..Burst::default() };
        let out = self.world.burst(&throw, &BurstRules { fling_speed: MORTAR_FLING, ..BurstRules::default() });
        b.visited += out.flung as u64;
        self.bosses.thrown += out.flung as u64;
        // Fed again from the slime round it while the shell holds the
        // thrown (none of them ordinary to take back): as far round as
        // holds its old body, which, as a regroup does, heals its
        // members' blows (`World::form_lump`): a mortar's blows count
        // between its throws only, and it takes half its grade's. With
        // no lump free for a shell, the thrown are ordinary walkers still
        // beside it, and stay let go.
        if free.is_some() {
            let keep = self.reach_holding(b.at, (1.5 * body / sc).max(1.0), std::f32::consts::PI * body * body);
            self.world.form_lump(b.lump, Some((b.at, keep)));
        }
        b.phase = BossPhase::Sit(t, now);
        true
    }

    /// **A burrower's second** (`BossRules::burrow`), going to `p` by
    /// `aim` (its way's next point). Above ground, with more than
    /// `BURROW_FROM` dish cells to go before `burrow_near`, it dives: it
    /// forms again as the `burrow_hold` of itself at its leading edge (the
    /// seed), letting the rest go as ordinary slime. Buried, the seed runs
    /// for `aim` at `burrow` times its pace, clenched; within
    /// `burrow_near` it rises (`Game::surface`). The lump to set, or None
    /// to walk as before. `seed` is last second's (`Boss::seed`).
    #[allow(clippy::too_many_arguments)]
    fn burrow(&mut self, b: &mut Boss, seed: u32, p: (f32, f32), aim: (f32, f32), (was, centre): ((f32, f32), (f32, f32)), body: f32, strong: Lump, clench: f32, now: u64) -> Option<Lump> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        // Measured from the edge of the body it rises to: from the
        // seed's own, on planet 2 a seed stalled 38 units from the squad
        // with 14 still to go, and never rose.
        // The whole body down (`burrow_hold` 1, 12-02 afternoon) rises
        // with its centre `burrow_near` of its prey, among the soldiers.
        let whole = r.burrow_hold >= 1.0;
        let full = if whole { 0.0 } else if seed > 0 { (seed as f32 / std::f32::consts::PI).sqrt() } else { body };
        let left = (p.0 - centre.0).hypot(p.1 - centre.1) - full - r.burrow_near.max(0.0) * sc;
        let way = (aim.0 - centre.0).hypot(aim.1 - centre.1);
        // And at most `BURROW_MOST` seconds down, should its seed stall.
        let long = seed > 0 && now.saturating_sub(b.dived) as f32 >= BURROW_MOST * self.rules.tps as f32;
        // Not again for `BURROW_REST` seconds after it rose: on run
        // 1795106014's planet 2 (the look thread's film) one rose small at
        // its 10 s and dived again the next second.
        let rested = b.rose == 0 || now.saturating_sub(b.rose) as f32 >= BURROW_REST * self.rules.tps as f32;
        if b.members == 0 || way < 1e-3 || left <= 0.0 || long || (seed == 0 && (left < BURROW_FROM * sc || !rested)) {
            return None;
        }
        // Down whole, a blast or a burn over its dome shakes it up here,
        // away from its prey (`shaken`); else it presses the plants over
        // its way down (its furrow).
        if whole && seed > 0 {
            if self.shaken(was, centre, body) {
                b.shaken = now;
                self.bosses.shaken += 1;
                return None;
            }
            let w = (BURROW_TROD_W * body / sc).max(1.0);
            self.world.trample(&[(centre.0 / sc, centre.1 / sc, w, BURROW_TROD)]);
        }
        if seed == 0 {
            // Its leading edge: half a body on toward `aim`, as far round
            // as holds its seed (`reach_holding`).
            // Its members now, not its first count: from its first, a
            // sapper shot down to a quarter rose whole (the review, 12-02).
            let size = b.members;
            let want = (r.burrow_hold.clamp(0.0, 1.0) * size as f32).max(1.0);
            let k = (0.5 * body / way).min(1.0);
            let front = (centre.0 + (aim.0 - centre.0) * k, centre.1 + (aim.1 - centre.1) * k);
            // The whole body goes down as it is: no seed to form.
            if !whole {
                let reach = self.reach_holding(front, (body / sc).max(1.0), want);
                if self.lump_clash(front, 2.0 * reach, Some(b.lump)) {
                    return None;
                }
                self.world.form_lump(b.lump, Some((front, reach)));
            }
            self.bosses.dives += 1;
            (b.seed, b.dived) = (size, now);
        } else {
            // Kept a knot: each second down it re-forms round its centre as
            // far as holds its seed, dropping its stragglers. At three
            // times its pace the seed spread from 2 to 4.6 times a packed
            // disc's in four seconds (the look thread's film), a scatter of
            // beads over 40 to 50 cells with nothing to shoot at.
            // As far as five packed radii of the seed it dived with, not
            // two of the body it has now (12-02): a seed racing on bare
            // ground strings out, the reach from its own shrinking body
            // dropped more each second, and the body shrank with it (the
            // look thread's planet-1 rig, run 1795038793 boss_kind=3: 405
            // dived as 78, then 44, 12 and 6, and once 0, broken with no
            // shot fired). At its pace a seed spreads to 4.6 times a packed
            // disc's mean distance, about 3 packed radii.
            let want = (r.burrow_hold.clamp(0.0, 1.0) * seed as f32).max(1.0);
            let most = (5.0 * (want / std::f32::consts::PI).sqrt()).max(2.0 * body);
            let reach = self.reach_holding(centre, (most / sc).max(1.0), want);
            // Never where it would take another body's walkers (a march,
            // a fruit, the heart, another boss): it crawls on through them.
            // The whole body down is not re-formed: its members travel in
            // flight (`big::LUMP_UNDER`), and forming takes in ordinary
            // walkers only, so it would let them all go.
            if !whole && !self.lump_clash(centre, reach, Some(b.lump)) {
                self.world.form_lump(b.lump, Some((centre, reach)));
            }
            b.seed = seed;
        }
        // Soft while down, its armour off (one blow kills a member): its
        // knot re-forms each second, and forming heals its members' blows
        // (`World::form_lump`), so an armoured seed could only be shot down
        // within a second (the review, 12-02). Catching the seed is the
        // counter; it keeps its bite.
        // The whole body down is out of reach instead (`BURIED_ARMOUR`): it
        // is underground, and what answers it is where it comes up.
        // And truly under (`big::LUMP_UNDER`, the owner 21:39Z: "it still
        // clearly take up its own space. It should disappear ... You also
        // cannot shoot it while it is underground"): on the GPU its
        // members leave their cells and travel with it out of reach, under
        // the slime and your walls; the armour stays for the CPU engine.
        let armour = if whole { BURIED_ARMOUR | crate::mould::big::LUMP_UNDER } else { 0 };
        Some(Lump { aim: crate::mould::larder_world::raid_cell(aim, self.world.size()), pull: r.pull, leash: clench, haste: r.haste_at(b.grade) * r.burrow.max(1.0), armour, ..strong })
    }

    /// **A wrecker's bite** (`BossRules::wreck`), once a second while it
    /// sits wrapped round the building at `q` (or on a wall's point): that
    /// building loses `wreck` x (1 + grade) of its full health, is marked
    /// under attack (no repair), and falls at 0 as slime-eaten ones do.
    fn wreck(&mut self, b: &Boss, q: (f32, f32)) {
        let r = self.rules.boss;
        let Some(k) = self.buildings.iter().position(|w| {
            w.alive
                && match w.kind {
                    Kind::Wall { to } => (nearest_on(w.at, to, q).0 - q.0).hypot(nearest_on(w.at, to, q).1 - q.1) < 0.5,
                    _ => w.at == q,
                }
        }) else {
            return;
        };
        let now = self.world.ticks();
        if self.hit_at.len() <= k {
            self.hit_at.resize(k + 1, 0);
        }
        self.hit_at[k] = now.max(1);
        let w = &mut self.buildings[k];
        w.hp -= r.wreck.max(0.0) * (1.0 + b.grade) * w.max_hp;
        if w.hp <= 0.0 {
            (w.hp, w.alive, w.working) = (0.0, false, false);
            self.lost_buildings += 1;
        }
    }

    /// **A splash** (a burrower erupting, a pouncer landing; 12-02): the
    /// outer part of a body of `members` round `centre`, past the disc
    /// holding `SHELL_CORE` of it, thrown straight out all round up to
    /// `far` dish cells. Its members keep their lump and close back in.
    fn splash(&mut self, members: u32, centre: (f32, f32), far: f32) {
        if members == 0 {
            return;
        }
        let sc = self.world.scale();
        let n = members as f32;
        let body = (n / std::f32::consts::PI).sqrt();
        let inner = self.reach_holding(centre, (body / sc).max(1.0), SHELL_CORE * n);
        let outer = self.reach_holding(centre, (2.0 * body / sc).max(inner + 1.0), n).max(inner) + self.rules.boss.shell.max(0.1);
        let per = (self.world.walker_step() * MORTAR_FLING).max(1e-3);
        let steps = (far * sc / per).round().clamp(1.0, u16::MAX as f32) as u16;
        let splash = Burst { at: (centre.0 / sc, centre.1 / sc), r: (inner + MEMBER_EDGE).min(outer), fling: outer, fling_steps: steps, ..Burst::default() };
        let out = self.world.burst(&splash, &BurstRules { fling_speed: MORTAR_FLING, ..BurstRules::default() });
        self.bosses.thrown += out.flung as u64;
    }

    /// **A siphon's growth** (`BossRules::siphon_grow`): the food it took
    /// since last second budded as new walkers round its body and taken
    /// into it, up to `SIPHON_GROW_MOST` times its first count. Food over
    /// that is kept (paid back if it is broken) but grows nothing.
    fn siphon_grow(&mut self, b: &mut Boss, centre: (f32, f32), body: f32) {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let due = ((b.stolen - b.fed) * r.siphon_grow).floor().max(0.0);
        if due < 1.0 {
            return;
        }
        b.fed += due / r.siphon_grow;
        let room = (SIPHON_GROW_MOST * b.first.max(1) as f32 - b.members as f32).max(0.0);
        let n = due.min(room) as u32;
        if n == 0 {
            return;
        }
        // Round its edge, where a bud finds room: the packed middle holds
        // none (a cell takes its crowd).
        let reach = body / sc + 3.0;
        self.world.spawn_at(centre, reach, n);
        self.world.grow_lump_most(b.lump, (centre, reach), n);
    }

    /// **Where a shy boss backs off to** (`BossRules::siphon_shy`,
    /// `herald_shy`), or None with no living soldier within the longest
    /// gun's reach, the panic margin and `shy` dish cells of its edge: 20 dish cells
    /// past that, straight away from the nearest such soldier, on the map.
    fn shy_of(&self, centre: (f32, f32), body: f32, shy: f32) -> Option<(f32, f32)> {
        if shy < 0.0 {
            return None;
        }
        let sc = self.world.scale();
        let danger = body + (self.gun_range_max() + self.rules.panic_margin.max(0.0) + shy) * sc;
        let d = |s: &&crate::mould::larder_world::Soldier| (s.x - centre.0).hypot(s.y - centre.1);
        let s = self.soldiers.iter().filter(|s| s.alive && d(s) < danger).min_by(|a, c| d(a).total_cmp(&d(c)))?;
        let l = d(&s).max(1e-3);
        let off = danger - l + 20.0 * sc;
        let (w, h) = self.world.size();
        Some(((centre.0 + (centre.0 - s.x) / l * off).clamp(0.0, w as f32 - 1.0), (centre.1 + (centre.1 - s.y) / l * off).clamp(0.0, h as f32 - 1.0)))
    }

    /// Lets go of `b`'s siphon tendril, if it has one (its shell ends
    /// this second), and starts its rest (`BossRules::siphon_rest`).
    fn cut_tendril(&mut self, b: &mut Boss, now: u64) {
        if b.tendril == 0 {
            return;
        }
        let tl = b.tendril as usize - 1;
        for sh in self.bosses.shells.iter_mut().filter(|sh| sh.lump == tl) {
            sh.until = sh.until.min(now);
        }
        (b.tendril, b.cut) = (0, now);
    }

    /// A boss holding still on purpose (a siphon draining, a seed
    /// crawling): its way's stall count starts again, so `boss_stall`
    /// does not regroup it.
    fn hold_still(&mut self, lump: usize, centre: (f32, f32)) {
        if let Some(w) = self.bosses.ways.iter_mut().find(|w| w.lump == lump) {
            (w.mark, w.still) = (centre, 0);
        }
    }

    /// Whether forming a lump of the walkers within `reach` dish cells of
    /// `at` would take another body's: a march's, a ripening fruit's or
    /// the heart's (`form_boss`'s rule), and with `own` another boss's or
    /// shell's (`World::form_lump` takes every walker in its reach).
    fn lump_clash(&self, at: (f32, f32), reach: f32, own: Option<usize>) -> bool {
        let sc = self.world.scale();
        let near = |c: (f32, f32), n: u32, k: f32| (c.0 - at.0).hypot(c.1 - at.1) < k * (n as f32 / std::f32::consts::PI).sqrt() + 2.0 * reach * sc;
        let k = self.rules.raid.march_leash.max(1.0);
        if self.raids.marching.iter().any(|m| near(m.centre, m.members, k)) || self.fruits.live.is_some_and(|f| near(f.centre, f.members, 1.0)) || self.on_heart(at, reach) {
            return true;
        }
        let Some(own) = own else { return false };
        let lumps = self.world.lumps();
        let held = self.bosses.live.iter().map(|b| b.lump).chain(self.bosses.shells.iter().map(|sh| sh.lump));
        held.filter(|&l| l != own).any(|l| lumps.get(l).copied().flatten().is_some_and(|(x, y, n)| near((x, y), n, 1.0)))
    }

    /// **Shaken up** (Direction, 12-25): whether one of this second's
    /// blasts, burns or craters (`Bosses::hits`) lay on a buried body of
    /// radius `body` on its way from `was` to `centre` this second: within
    /// the hit's disc plus `SHAKEN_REACH` of the body. Its dome shows where
    /// it is (`view.wgsl`'s `bury_heave`) and its furrow where it went.
    /// Along the way, not at its end: in the first test it crossed 10
    /// cells in the second, and a blast on where its dome had been missed.
    fn shaken(&self, was: (f32, f32), centre: (f32, f32), body: f32) -> bool {
        let sc = self.world.scale();
        self.bosses.hits.iter().any(|&(x, y, r)| {
            let q = (x * sc, y * sc);
            let n = nearest_on(was, centre, q);
            (n.0 - q.0).hypot(n.1 - q.1) <= r * sc + SHAKEN_REACH * body
        })
    }

    /// **A burrower rising** (`BossRules::burrow`): its seed takes in
    /// the slime round it up to the size it dived at (`Boss::seed`;
    /// `World::grow_lump_most`), out to twice that body's radius: it comes
    /// up its old size, out of the slime by your wall, or smaller where
    /// the slime there is thin (and is judged broken by its quorum then).
    fn surface(&mut self, b: &mut Boss, seed: u32, centre: (f32, f32), now: u64) {
        b.rose = now;
        // **It erupts** (the whole body down, 12-02 afternoon; the owner:
        // the burrower "reappeared away from the soldiers and then attacked
        // similar to the others"): its outer part, past the disc holding
        // `SHELL_CORE` of it, is thrown straight out `ERUPT_FLING` dish
        // cells all round, onto the soldiers it came up among; its members
        // keep their lump and close back in on its prey.
        // The splash waits a second (the boss loop): buried, its members
        // are in flight and land only as this second's lump goes out.
        if b.members < seed {
            let sc = self.world.scale();
            let most = 2.0 * (seed as f32 / std::f32::consts::PI).sqrt() / sc;
            let reach = self.reach_holding(centre, most.max(1.0), seed as f32);
            self.world.grow_lump_most(b.lump, (centre, reach), seed - b.members);
        }
    }

    /// **A herald's feeler** (the owner, 12-02 15:43Z, point 8: the
    /// descriptions speak of arms and tendrils, "but for the most part,
    /// they are all just blobs"; the look thread's order: Wrecker, Siphon,
    /// then Herald feelers): through its tell (`Boss::cut`) and the first
    /// `HERALD_FEELER_FOR` seconds of its pulse it reaches its body out
    /// toward the slime it sends, a fat rope (`Lump::rope`) from half a
    /// body behind its centre to `HERALD_FEELER` dish cells past its edge,
    /// toward its nearest soldier. None outside those seconds.
    fn herald_feeler(&self, b: &Boss, centre: (f32, f32), body: f32, now: u64) -> Option<Lump> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let tps = self.rules.tps.max(1) as u64;
        let telling = b.cut > b.pounced && now < b.cut + 2 * tps;
        let pulsing = b.pounced > 0 && now < b.pounced + ((HERALD_FEELER_FOR * tps as f32).round() as u64).max(1);
        if !(telling || pulsing) || b.members == 0 {
            return None;
        }
        let s = self.nearest_soldier(centre)?;
        let to = (self.soldiers[s].x, self.soldiers[s].y);
        let d = (to.0 - centre.0).hypot(to.1 - centre.1).max(1e-3);
        let (ux, uy) = ((to.0 - centre.0) / d, (to.1 - centre.1) / d);
        let (w, h) = self.world.size();
        let on = |q: (f32, f32)| (q.0.clamp(0.0, w as f32 - 1.0), q.1.clamp(0.0, h as f32 - 1.0));
        let back = on((centre.0 - ux * 0.5 * body, centre.1 - uy * 0.5 * body));
        let tip = on((centre.0 + ux * (body + HERALD_FEELER * sc), centre.1 + uy * (body + HERALD_FEELER * sc)));
        let size = (w, h);
        let cell = move |q: (f32, f32)| crate::mould::larder_world::raid_cell(q, size);
        let strong = Lump { armour: r.armour_word(r.armour_at(b.grade), b.grade), bite: r.bite_at(b.grade), ..Lump::default() };
        Some(Lump { aim: cell(back), pull: r.pull, leash: r.leash_at(r.clench, b.grade), ..strong }.rope((0.4 * body).max(2.0 * sc), cell(tip)))
    }

    /// **A herald's pulse** (`BossRules::herald_every`): due once its last
    /// (`Boss::pounced`) is `herald_every` old and a soldier stands within
    /// `herald_near`, the slime round it surges at that soldier as a
    /// short-lived lump of its own, while another lump stays free after it.
    fn herald(&mut self, b: &mut Boss, centre: (f32, f32), body: f32, now: u64) {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let tps = self.rules.tps as f32;
        if b.pounced > 0 && ((now - b.pounced) as f32) < r.herald_every * tps {
            return;
        }
        let Some(s) = self.nearest_soldier(centre) else { return };
        let to = (self.soldiers[s].x, self.soldiers[s].y);
        if (to.0 - centre.0).hypot(to.1 - centre.1) > body + r.herald_near.max(0.0) * sc {
            return;
        }
        let free: Vec<usize> = (0..LUMPS).filter(|&l| !self.lump_taken(l)).collect();
        let Some(&wl) = free.first().filter(|_| free.len() >= 2) else { return };
        let room = (r.herald_take.max(0.0) * b.members as f32).round() as u32;
        if room == 0 {
            return;
        }
        // Told first (`Boss::cut`, a wanderer's tell): a second of warning
        // before the slime round it moves; fired at once, a surge took
        // soldiers with no sign (the review, 12-02). A tell gone stale
        // (the soldier walked off) is told again.
        let tps_u = self.rules.tps.max(1) as u64;
        if b.cut <= b.pounced || now >= b.cut + 2 * tps_u {
            b.cut = now;
            return;
        }
        if now < b.cut + ((MORTAR_TELL * tps).round() as u64).max(1) {
            return;
        }
        // From halfway between its edge and the soldier, not round itself:
        // taken round the herald, a surge on planet 2 (run 1795106014, the
        // look thread's film) had its middle 157 units from the soldier
        // and closed 30 in 2 s, so none of it reached the squad; from
        // halfway, on the same run its middle went 37 to 16 units from the
        // squad in 3 s. 4 s now (`herald_for`, from 3), and a third of the
        // herald's members (`herald_take`, from a half: that surge of 323
        // took 3 of 4 soldiers).
        let d = (to.0 - centre.0).hypot(to.1 - centre.1).max(1e-3);
        let k = (body + 0.5 * (d - body).max(0.0)) / d;
        let mid = (centre.0 + (to.0 - centre.0) * k, centre.1 + (to.1 - centre.1) * k);
        self.world.grow_lump_most(wl, (mid, r.herald_reach.max(1.0)), room);
        let size = self.world.size();
        self.world.set_lump(wl, Lump { aim: crate::mould::larder_world::raid_cell(to, size), pull: r.pull, haste: r.haste_at(b.grade) * r.herald_haste.max(1.0), bite: r.bite_at(b.grade), ..Lump::default() });
        let look = self.lump_looks()[b.lump];
        self.bosses.shells.push(Shell { lump: wl, target: to, look, until: now + ((r.herald_for.max(0.0) * tps).round() as u64).max(1) });
        self.bosses.surges += 1;
        b.pounced = now;
    }

    /// **A siphon's second** (`BossRules::siphon`), on its way to its pump
    /// at `p`: the lump to set while it stands off and drains, or None to
    /// walk on as before.
    #[allow(clippy::too_many_arguments)]
    fn siphon(&mut self, b: &mut Boss, p: (f32, f32), centre: (f32, f32), body: f32, now: u64, strong: Lump, clench: f32) -> Option<Lump> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let tps = self.rules.tps as u64;
        let size = self.world.size();
        let cell = move |q: (f32, f32)| crate::mould::larder_world::raid_cell(q, size);
        let d = (p.0 - centre.0).hypot(p.1 - centre.1);
        if b.tendril > 0 {
            let tl = b.tendril as usize - 1;
            // Counted on the pump as `leech_on` counts it: a tendril held
            // short of a walled pump (the line's leeway) drained nothing and
            // was never cut (the review, 12-02).
            // A rope (`Lump::rope`) holds round the middle of its line.
            let near = self.leech_ring(p) + 6.0 * sc + 0.5 * (d - body).max(0.0);
            let held = self.world.lumps()[tl].filter(|l| (l.0 - p.0).hypot(l.1 - p.1) <= near).map_or(0, |l| l.2);
            // Landed by now (a throw's flight is under a second); under
            // `siphon_hold` it is cut.
            if now >= b.pounced + 2 * tps && (held as f32) < r.siphon_hold.max(1.0) {
                self.cut_tendril(b, now);
            } else {
                // Its rope runs from its edge as it stands now.
                let k = (body / d.max(1e-3)).min(1.0);
                let edge = (centre.0 + (p.0 - centre.0) * k, centre.1 + (p.1 - centre.1) * k);
                let rope = Lump { aim: cell(p), pull: r.pull, leash: clench, armour: strong.armour, bite: strong.bite, ..Lump::default() };
                self.world.set_lump(tl, rope.rope(SIPHON_ROPE * sc, cell(edge)));
            }
            return Some(Lump { aim: cell(b.at), pull: 0.5 * r.pull, leash: clench, ..strong });
        }
        if d > body + r.siphon.max(0.0) * sc || b.members == 0 {
            return None;
        }
        let ground = self.boss_ground();
        let k = (body / d.max(1e-3)).min(1.0);
        let edge = (centre.0 + (p.0 - centre.0) * k, centre.1 + (p.1 - centre.1) * k);
        if !ground.as_ref().is_none_or(|(g, w, h)| line_clear(g, *w, *h, edge, p, body + 3.0 * sc)) {
            return None;
        }
        // Cut lately: it walks on toward the pump, and throws again from
        // nearer.
        if b.cut > 0 && now < b.cut + (r.siphon_rest.max(0.0) * tps as f32).round() as u64 {
            return None;
        }
        // A lump of its own while another stays free after it (the
        // shells' rule: raids, fruits and other bosses need one).
        let free: Vec<usize> = (0..LUMPS).filter(|&l| !self.lump_taken(l)).collect();
        let &tl = free.first().filter(|_| free.len() >= 2)?;
        let n = b.members.max(1) as f32;
        let inner = self.reach_holding(centre, (body / sc).max(1.0), (1.0 - r.siphon_share.clamp(0.05, 0.9)) * n);
        let outer = self.reach_holding(centre, (2.0 * body / sc).max(inner + 1.0), n).max(inner) + r.shell.max(0.1);
        if self.lump_clash(centre, inner, Some(b.lump)) {
            return None;
        }
        self.world.form_lump(b.lump, Some((centre, inner)));
        self.world.grow_lump(tl, (centre, outer));
        // Clenched as a sitting leech is: unleashed, the CPU's tendril
        // drifted 40 cells past its pump in 10 s (the review, 12-02). One
        // thin rope from its edge to the pump (`Lump::rope`, 12-02 evening,
        // the look thread: it had drawn onto a ring round the pump, a blob
        // apart from the body, so nothing joined the two).
        let rope = Lump { aim: cell(p), pull: r.pull, leash: clench, armour: r.armour_word(r.armour_at(b.grade), b.grade), bite: r.bite_at(b.grade), ..Lump::default() };
        self.world.set_lump(tl, rope.rope(SIPHON_ROPE * sc, cell(edge)));
        // Four bands, the outer flying farthest: it lands as a line from
        // its edge to the pump, and holds there as the rope.
        let per = (self.world.walker_step() * MORTAR_FLING).max(1e-3);
        let heading = (p.1 - centre.1).atan2(p.0 - centre.0);
        for i in 0..4 {
            // From `MEMBER_EDGE` past `inner`, as the mortar's throw.
            let from = (inner + MEMBER_EDGE).min(outer);
            let (lo, hi) = (from + (outer - from) * i as f32 / 4.0, from + (outer - from) * (i + 1) as f32 / 4.0);
            let far = (d - body) * (i + 1) as f32 / 4.0;
            let steps = (far / per).round().clamp(1.0, u16::MAX as f32) as u16;
            let band = Burst { at: (centre.0 / sc, centre.1 / sc), r: lo, fling: hi, fling_steps: steps, push: Some(heading), ..Burst::default() };
            self.world.burst(&band, &BurstRules { fling_speed: MORTAR_FLING, ..BurstRules::default() });
        }
        let look = self.lump_looks()[b.lump];
        self.bosses.shells.push(Shell { lump: tl, target: p, look, until: now + ((SIPHON_MOST * tps as f32).round() as u64).max(1) });
        self.bosses.siphons += 1;
        (b.tendril, b.pounced, b.at, b.visited) = (tl as u8 + 1, now, centre, 1);
        Some(Lump { aim: cell(centre), pull: 0.5 * r.pull, leash: clench, ..strong })
    }

    /// **A roller's second** (`BossRules::roll_every`): the lump to set
    /// while it winds up or rolls, or None to hunt on as before. From the
    /// hunt, once its last roll (`Boss::pounced`) is `roll_every` old and
    /// its prey stands within `stage_reach` on a clear line, it winds up
    /// (`BossPhase::Wind`): clenched where it stands, its arms turning,
    /// for `roll_wind` seconds. Then it rolls (`BossPhase::Roll`) for a
    /// point through where its prey stood then and `roll_past` dish cells
    /// on, at `roll_haste` x its pace, till it gets there or `roll_for`
    /// seconds pass. Its arms turn at the one rate they always do (a
    /// faster turn jumped them round, `BossRules::spin_near`).
    fn roll(&mut self, b: &mut Boss, centre: (f32, f32), body: f32, now: u64, strong: Lump, clench: f32) -> Option<Lump> {
        let r = self.rules.boss;
        let tps = self.rules.tps as f32;
        let sc = self.world.scale();
        let size = self.world.size();
        let cell = move |p: (f32, f32)| crate::mould::larder_world::raid_cell(p, size);
        let way = if b.lump.is_multiple_of(2) { 1.0 } else { -1.0 };
        let spin = way * r.spin * std::f32::consts::TAU / (tps * self.world.fine_steps().max(1) as f32);
        // On its own leash, not clenched: clenched and turning, a roll on
        // the CPU test world made 1 to 3 cells a second against its hunt's 7.
        let leash = r.leash_at(r.leash, b.grade);
        // Its arms still while it rolls: turning, a body of 1,245 on planet
        // 2 rolled 3 to 4 units a second, slower than it hunts (6 to 14);
        // with the star leash (12-02 evening) a body of 577 on planet 1
        // rolled 10 a second the wrong way and tore (spread 1.5 to 2.8):
        // the arms' lean outweighs the roll's pull.
        //
        // 12-03 (the owner, 21:51 CST: "move like normal, then start to form
        // some arms and then just crashes into the squad like a normal
        // slime"): it rolls clenched, a tight ball (the look thread's
        // tread bands turn on it), and once it hits a soldier or its roll
        // is spent its arms burst out and whip round where it stands
        // (`BossPhase::Whip`, `ROLL_WHIP`) before it hunts again.
        let rolling = |to: (f32, f32)| Lump { aim: cell(to), pull: r.pull * r.lunge_pull.max(1.0), leash: clench, haste: r.haste_at(b.grade) * r.roll_haste.max(1.0), ..strong };
        let whip = Lump { aim: cell(centre), pull: r.pull * r.lunge_pull.max(1.0), leash, spin: spin * WHIP_SPIN, ..strong };
        match b.phase {
            BossPhase::Wind(since) => {
                // With its pull: the arms lean as hard as the lump pulls
                // (`PIN_LEAN` x |pull| in the engine), and a wind-up with
                // none had no arms at all (the owner, 12-02 15:43Z: "for the
                // roller, I don't see any arms").
                if (now - since) as f32 / tps < r.roll_wind {
                    return Some(Lump { aim: cell(centre), pull: r.pull, leash: clench, spin, ..strong });
                }
                let (dx, dy) = (b.at.0 - centre.0, b.at.1 - centre.1);
                let d = dx.hypot(dy).max(1e-3);
                let on = body + r.roll_past.max(0.0) * sc;
                // Past its prey as far as the ground stays open (rock, water,
                // walls): pressed into rock, a roll spent the rest of its
                // `roll_for` there (the review, 12-02).
                let past = |f: f32| ((b.at.0 + dx / d * on * f).clamp(0.0, size.0 as f32 - 1.0), (b.at.1 + dy / d * on * f).clamp(0.0, size.1 as f32 - 1.0));
                let ground = self.boss_ground();
                let to = [1.0, 0.5, 0.0].into_iter().map(past).find(|&q| ground.as_ref().is_none_or(|(g, w, h)| line_clear(g, *w, *h, b.at, q, 0.0))).unwrap_or(b.at);
                b.phase = BossPhase::Roll(to, now + ((r.roll_for.max(0.0) * tps).round() as u64).max(1));
                b.pounced = now;
                self.bosses.rolls += 1;
                Some(rolling(to))
            }
            BossPhase::Roll(to, until) if now < until && (to.0 - centre.0).hypot(to.1 - centre.1) > body && !self.soldiers.iter().any(|s| s.alive && (s.x - centre.0).hypot(s.y - centre.1) < WHIP_TOUCH * body) => Some(rolling(to)),
            // It hit (a soldier at its edge) or its roll is spent: the
            // ball bursts into its arms (`ROLL_WHIP`).
            BossPhase::Roll(..) => {
                b.phase = BossPhase::Whip(now);
                Some(whip)
            }
            BossPhase::Whip(since) if ((now - since) as f32) < ROLL_WHIP * tps => Some(whip),
            BossPhase::Whip(_) => {
                b.phase = BossPhase::Hunt(None);
                None
            }
            BossPhase::Hunt(Some(s)) if s < self.soldiers.len() && self.soldiers[s].alive => {
                let p = (self.soldiers[s].x, self.soldiers[s].y);
                let ready = b.pounced == 0 || (now - b.pounced) as f32 / tps >= r.roll_every;
                let d = (p.0 - centre.0).hypot(p.1 - centre.1);
                if !ready || d > self.stage_reach(body) {
                    return None;
                }
                // A clear line, as a pounce's: a roll into rock tears the
                // body apart along it (`BossRules::spin_haste`).
                let ground = self.boss_ground();
                let k = (body / d.max(1e-3)).min(1.0);
                let edge = (centre.0 + (p.0 - centre.0) * k, centre.1 + (p.1 - centre.1) * k);
                if !ground.as_ref().is_none_or(|(g, w, h)| line_clear(g, *w, *h, edge, p, body + 3.0 * sc)) {
                    return None;
                }
                b.at = p;
                b.phase = BossPhase::Wind(now);
                Some(Lump { aim: cell(centre), pull: r.pull, leash: clench, spin, ..strong })
            }
            _ => None,
        }
    }

    /// How near its prey a runner's fight starts (fine cells; its body's
    /// radius `body`): `BossRules::stage` dish cells past the guns' reach
    /// and the panic margin, past its own edge.
    fn stage_reach(&self, body: f32) -> f32 {
        let r = self.rules.boss;
        body + (self.gun_range_max() + self.rules.panic_margin.max(0.0) + r.stage.max(0.0)) * self.world.scale()
    }

    /// **A pouncer's second** (`BossRules::pounce_every`, 2026-12-02): the
    /// lump to set while it crouches or flies, or None to hunt on as
    /// before. From the hunt, once its last pounce is `pounce_every` old
    /// and its prey stands within `stage_reach` on a clear line, it
    /// crouches (`BossPhase::Crouch`): clenched where it stands, on
    /// `clench`'s leash, for `crouch` seconds. Then it leaps at where its
    /// prey stands now: its whole body, out to as far round as holds its
    /// members, is pushed that way as one (`squad::Burst::push`, the
    /// mortar's throw) for the steps that carry it there, and it flies
    /// (`BossPhase::Leap`) aimed at that spot, landing as itself, with its
    /// armour and bite. The crouch is the squad's moment to move: it lands
    /// where its prey was.
    fn pounce(&mut self, b: &mut Boss, centre: (f32, f32), body: f32, now: u64, strong: Lump, clench: f32) -> Option<Lump> {
        let r = self.rules.boss;
        let tps = self.rules.tps as f32;
        let sc = self.world.scale();
        let size = self.world.size();
        let cell = move |p: (f32, f32)| crate::mould::larder_world::raid_cell(p, size);
        // Pulled in round its centre (12-02 evening, the owner: it might
        // "look even better if when it was in the air, it condensed a
        // little into a more spherical shape"): thrown walkers fly straight
        // and do not steer, so the shape it takes off in is the one it
        // flies in, and it had crouched as it stood, a slab.
        let crouched = Lump { aim: cell(centre), pull: r.pull, leash: clench * CROUCH_BALL, ..strong };
        match b.phase {
            BossPhase::Crouch(since) => {
                if (now - since) as f32 / tps < r.crouch {
                    return Some(crouched);
                }
                let to = b.at;
                let d = (to.0 - centre.0).hypot(to.1 - centre.1);
                let per = (self.world.walker_step() * r.pounce_fling.max(0.1)).max(1e-3);
                let steps = (d / per).round().clamp(1.0, u16::MAX as f32) as u16;
                let n = b.members.max(1) as f32;
                let all = self.reach_holding(centre, (2.0 * body / sc).max(1.0), n) + 1.0;
                let leap = Burst { at: (centre.0 / sc, centre.1 / sc), r: 0.0, fling: all, fling_steps: steps, push: Some((to.1 - centre.1).atan2(to.0 - centre.0)), ..Burst::default() };
                let out = self.world.burst(&leap, &BurstRules { fling_speed: r.pounce_fling.max(0.1), ..BurstRules::default() });
                self.bosses.pounces += 1;
                let flight = (steps as u64).div_ceil(self.world.fine_steps().max(1) as u64);
                b.phase = BossPhase::Leap(to, now + flight + LEAP_SETTLE);
                (b.pounced, b.hop) = (now, 1);
                let _ = out;
                Some(Lump { aim: cell(to), pull: r.pull, leash: clench, armour: strong.armour | crate::mould::big::LUMP_HOME, ..strong })
            }
            BossPhase::Leap(to, until) if now < until => Some(Lump { aim: cell(to), pull: r.pull, leash: clench, armour: strong.armour | crate::mould::big::LUMP_HOME, ..strong }),
            BossPhase::Leap(..) => {
                // Down on its prey: it splashes onto the squad round it
                // (12-02 afternoon, the owner: its leap read as "a surge").
                if b.hop == 1 {
                    self.splash(b.members, centre, LAND_FLING);
                    b.landed = now;
                }
                b.hop = 0;
                b.phase = BossPhase::Hunt(None);
                None
            }
            // **Hit and run** (12-02 afternoon): `LAND_STAY` seconds after
            // landing it hops back out past the guns, away from its prey,
            // and crouches to pounce again from there (the owner: pouncer,
            // roller and burrower all "walk near them and then slightly
            // surge towards them").
            BossPhase::Hunt(Some(s)) if b.landed > 0 && s < self.soldiers.len() && self.soldiers[s].alive && (now - b.landed) as f32 / tps >= LAND_STAY => {
                b.landed = 0;
                let p = (self.soldiers[s].x, self.soldiers[s].y);
                let d = (centre.0 - p.0).hypot(centre.1 - p.1).max(1e-3);
                let out = self.stage_reach(body) - d;
                let ground = self.boss_ground();
                let (w, h) = self.world.size();
                let on = |q: (f32, f32)| (q.0.clamp(0.0, w as f32 - 1.0), q.1.clamp(0.0, h as f32 - 1.0));
                let to = [1.0, 0.6, 0.3].into_iter().map(|f| on((centre.0 + (centre.0 - p.0) / d * out * f, centre.1 + (centre.1 - p.1) / d * out * f))).find(|&q| (q.0 - centre.0).hypot(q.1 - centre.1) > body && ground.as_ref().is_none_or(|(g, w, h)| band_clear(g, *w, *h, centre, q, 2.0 * body, 0.0)))?;
                let far = (to.0 - centre.0).hypot(to.1 - centre.1);
                let per = (self.world.walker_step() * r.pounce_fling.max(0.1)).max(1e-3);
                let steps = (far / per).round().clamp(1.0, u16::MAX as f32) as u16;
                let n = b.members.max(1) as f32;
                let all = self.reach_holding(centre, (2.0 * body / sc).max(1.0), n) + 1.0;
                let hop = Burst { at: (centre.0 / sc, centre.1 / sc), r: 0.0, fling: all, fling_steps: steps, push: Some((to.1 - centre.1).atan2(to.0 - centre.0)), ..Burst::default() };
                self.world.burst(&hop, &BurstRules { fling_speed: r.pounce_fling.max(0.1), ..BurstRules::default() });
                let flight = (steps as u64).div_ceil(self.world.fine_steps().max(1) as u64);
                b.phase = BossPhase::Leap(to, now + flight + LEAP_SETTLE);
                // Its next pounce counts from here (`pounce_every`), and the
                // view's flight from here too (`move_bits`).
                (b.pounced, b.hop) = (now, 2);
                Some(Lump { aim: cell(to), pull: r.pull, leash: clench, armour: strong.armour | crate::mould::big::LUMP_HOME, ..strong })
            }
            BossPhase::Hunt(Some(s)) if s < self.soldiers.len() && self.soldiers[s].alive => {
                let p = (self.soldiers[s].x, self.soldiers[s].y);
                let ready = b.pounced == 0 || (now - b.pounced) as f32 / tps >= r.pounce_every;
                let d = (p.0 - centre.0).hypot(p.1 - centre.1);
                if !ready || d > self.stage_reach(body) {
                    return None;
                }
                // A clear line from its edge to the prey's: a thrown walker
                // that meets rock or a wall lands there (the mortar's
                // first throws). Its own centre may sit on the slime's
                // crust, and its prey by a building, so both ends are let
                // off by a body and three dish cells, as `boss_steer`'s.
                // Its whole body flies, so across its whole width (12-02
                // afternoon, `band_clear`): on the look thread's planet-1
                // rig a 105-unit leap over the Drifter's ring wall came
                // down 60 units short, strewn along its line (spread 9).
                let ground = self.boss_ground();
                if !ground.as_ref().is_none_or(|(g, w, h)| band_clear(g, *w, *h, centre, p, 2.0 * body, body + 3.0 * sc)) {
                    return None;
                }
                // Where it will land: the prey's spot as it crouches, kept
                // in `at` (a hunter's `at` is only where it formed).
                b.at = p;
                b.phase = BossPhase::Crouch(now);
                Some(crouched)
            }
            _ => None,
        }
    }

    /// **Where the mini-boss on `lump` steers for, going to `to`** (fine
    /// cells; its centre `centre`, its body's radius `body`, fine cells): a
    /// body's length and ten dish cells down its way (`BossWay`), as a
    /// march steers; straight at `to` until its way is built, where the
    /// way does not reach, or with no ground to walk (a test's world).
    /// Starts a new way when `to` has moved `WAY_MOVED` dish cells from
    /// the last one's goal.
    /// A hunter (`soldiers`) goes down a way to every live soldier, `to`
    /// the one it hunts. Within a look of the goal by its way it aims
    /// straight at `to`: a goal on a closed cell (a wall's line, a pump's
    /// rig) starts its way from the nearest open block, which may lie on
    /// the wall's far side, and a sapper steered for it slid along its
    /// wall instead of pressing into it (its test's hole came at 99 s
    /// against about 60).
    fn boss_steer(&mut self, lump: usize, to: (f32, f32), soldiers: bool, centre: (f32, f32), body: f32) -> (f32, f32) {
        let sc = self.world.scale();
        let goal = (!soldiers).then_some(to);
        let moved = |a: Option<(f32, f32)>| match (a, goal) {
            (Some(a), Some(to)) => (a.0 - to.0).hypot(a.1 - to.1) > WAY_MOVED * sc,
            (a, g) => a.is_some() != g.is_some(),
        };
        // Straight while nothing stands in the way (rock, the slime's own
        // walls, the player's walls and buildings) short of the goal's own
        // footprint: a way to a goal on a closed cell starts from the open
        // block nearest it, which may be on its far side, and a sapper
        // led by it round its wall's end ate at the end and holed it at
        // 99 s against 30 s straight.
        // Deep water closed too: the slime crawls there slowly, and on the
        // owner's planet 4 (run 1795038793) a hunter of 398 stood 70 s at a
        // river's edge on a raid's ground, which counts the river open.
        let ground = self.boss_ground();
        let i = match self.bosses.ways.iter().position(|w| w.lump == lump) {
            Some(i) => i,
            None => {
                self.bosses.ways.push(BossWay { lump, goal, field: Vec::new(), building: None, mark: centre, still: 0 });
                self.bosses.ways.len() - 1
            }
        };
        if ground.as_ref().is_none_or(|(g, w, h)| line_clear(g, *w, *h, centre, to, body + 3.0 * sc)) {
            // Its leading part is a body's length toward the goal. A clear
            // line is no promise: on the owner's planet 3 (run 1795119328)
            // a leech of 545 stood 54 s on open ground with its line to
            // the pump clear, its tail wedged in the packed slime behind
            // and its leash holding the head back to its centre.
            let d = (to.0 - centre.0).hypot(to.1 - centre.1).max(1e-3);
            let k = body.min(d) / d;
            self.boss_stall(i, centre, body, (centre.0 + (to.0 - centre.0) * k, centre.1 + (to.1 - centre.1) * k));
            return to;
        }
        // The way started a second ago is set.
        if let Some((way, g)) = self.bosses.ways[i].building.take() {
            let w = &mut self.bosses.ways[i];
            (w.field, w.goal) = (way.finish(), g);
        }
        let w = &self.bosses.ways[i];
        if soldiers || w.field.is_empty() || moved(w.goal) {
            let size = self.world.size();
            let way = if soldiers {
                let cells = self.soldiers.iter().filter(|s| s.alive).map(|s| crate::mould::larder_world::raid_cell((s.x, s.y), size)).collect();
                Way::start_units(ground.clone(), cells)
            } else {
                Way::start(ground.clone(), crate::mould::larder_world::raid_cell(to, size))
            };
            self.bosses.ways[i].building = Some((way, goal));
        }
        let w = &self.bosses.ways[i];
        if w.field.is_empty() || moved(w.goal) {
            return to;
        }
        let bw = self.world.size().0.div_ceil(RAID_BLOCK);
        let look = body + 10.0 * sc;
        // From the reached block nearest its centre within its body: a body
        // pressed on rock has its centre on the rock (on the bar map, 6
        // fine cells in), past `down_way`'s own two blocks.
        let Some((from, left)) = nearest_reached(&w.field, bw, centre, body) else { return to };
        if left as f32 <= look {
            return to;
        }
        // The farthest point down its way, within four looks of walking,
        // that it sees straight from where it stands (a string pulled
        // round the corner). A point a look down the way could still lie
        // behind the rock from most of its members, who are pulled straight
        // at it: on the owner's planet 2 (run 1795106014) a wanderer stood
        // 90 s on a rock ridge with its way round it.
        let seen = |p: (f32, f32)| ground.as_ref().is_none_or(|(g, gw, gh)| line_clear(g, *gw, *gh, from, p, 0.0));
        let ahead = way_points(&w.field, bw, from, 4.0 * look);
        let aim = ahead.iter().rev().find(|&&p| seen(p)).copied().or_else(|| down_way(&w.field, bw, from, look)).unwrap_or(to);
        // Stalled (`STALL`): it gathers again on its leading part.
        let lead = ahead.iter().take_while(|&&p| (p.0 - from.0).hypot(p.1 - from.1) <= body).last().copied().unwrap_or(from);
        self.boss_stall(i, centre, body, lead);
        aim
    }

    /// Counts the seconds the way's lump `i` has stood within two dish
    /// cells of where it last got anywhere, and at `STALL` with no soldier
    /// near gathers it again round `lead`, its leading part.
    fn boss_stall(&mut self, i: usize, centre: (f32, f32), body: f32, lead: (f32, f32)) {
        let sc = self.world.scale();
        let w = &mut self.bosses.ways[i];
        if (centre.0 - w.mark.0).hypot(centre.1 - w.mark.1) > 2.0 * sc {
            (w.mark, w.still) = (centre, 0);
        } else {
            w.still += 1;
        }
        let fight = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * sc + body;
        let near = self.soldiers.iter().any(|s| s.alive && (s.x - centre.0).hypot(s.y - centre.1) < fight);
        // A regroup takes every walker in its reach, so never on the heart
        // (as `form_boss`).
        // Sooner with `front` (2026-12-02): in the owner's logs since 11-26
        // his leeches stood still half their walk, sappers a third.
        let stall = if self.rules.boss.front > 0.0 { STALL_FRONT } else { STALL };
        if self.bosses.ways[i].still >= stall && !near && !self.on_heart(lead, (3.0 * body / sc).max(1.0)) {
            // As far round as holds no more walkers than it has: forming
            // takes every walker in reach, and in a thick body a first cut
            // at one and a half radii took in the slime round it (a hunter
            // of 437 on the owner's planet 3 came out at 4,630). Up to three
            // radii now (11-22): a hunter of 240 wrapped round a rock ridge
            // on planet 2 (run 1795106014) spread to three times its radius,
            // and each regroup capped at one and a half kept only what lay
            // in that, 240 to 71 to 16, until it fizzled without a fight.
            // It stops short of its size (`reach_under`), since from three
            // radii the bin that crossed it grew it each time.
            let reach = self.reach_under(lead, (3.0 * body / sc).max(1.0), std::f32::consts::PI * body * body);
            let lump = self.bosses.ways[i].lump;
            self.world.form_lump(lump, Some((lead, reach)));
            (self.bosses.ways[i].mark, self.bosses.ways[i].still) = (lead, 0);
            self.bosses.regrouped += 1;
        }
    }

    /// The largest reach round `at` (dish cells), up to `most`, whose
    /// walkers on the mould grid number no more than `want` (at least one
    /// dish cell); `most` with no grid. It reaches to the grid bin that
    /// crosses `want`, so it takes that bin's walkers too.
    fn reach_holding(&self, at: (f32, f32), most: f32, want: f32) -> f32 {
        self.ring_holding(at, most, want).1
    }

    /// As `reach_holding`, but stopping at the last bin short of `want`, so
    /// what it reaches never holds more: the regroup's (11-22), which
    /// reaching past it grew a hunter of 240 to 539 and one of 321 to 873.
    fn reach_under(&self, at: (f32, f32), most: f32, want: f32) -> f32 {
        self.ring_holding(at, most, want).0
    }

    /// The reach short of `want` walkers round `at` and the reach that
    /// crosses it (dish cells, each at least one and at most `most`).
    fn ring_holding(&self, at: (f32, f32), most: f32, want: f32) -> (f32, f32) {
        let Some((g, gw, gh, bin)) = self.boss_grid() else { return (most, most) };
        let sc = self.world.scale();
        let b = bin as f32;
        let mut near: Vec<(f32, u32)> = Vec::new();
        let r = most * sc;
        let (x0, x1) = (((at.0 - r) / b).floor().max(0.0) as usize, (((at.0 + r) / b) as usize).min(gw - 1));
        let (y0, y1) = (((at.1 - r) / b).floor().max(0.0) as usize, (((at.1 + r) / b) as usize).min(gh - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 + 0.5) * b - at.0).hypot((y as f32 + 0.5) * b - at.1);
                if d <= r && g[y * gw + x] > 0 {
                    near.push((d, g[y * gw + x]));
                }
            }
        }
        near.sort_by(|a, c| a.0.total_cmp(&c.0));
        // Short of `want` is the last ring nearer than the crossing bin's:
        // bins come in rings of four or eight at one distance, and stopping
        // at the bin before it on the same ring reaches as far.
        let mut held = 0.0;
        let (mut short, mut ring) = (1.0f32, 0.0f32);
        for &(d, n) in &near {
            if d > ring {
                (short, ring) = ((ring / sc).clamp(1.0, most), d);
            }
            held += n as f32;
            if held > want {
                return (short.min(most), (d / sc).clamp(1.0, most));
            }
        }
        (most, most)
    }

    /// Whether a lump formed round `at` (fine cells) with `reach` dish
    /// cells would reach into the heart, the origin's or the last stand's
    /// (`stand::Heart`), counted as a packed disc of its members.
    pub fn on_heart(&self, at: (f32, f32), reach: f32) -> bool {
        let sc = self.world.scale();
        self.stand.live.is_some_and(|h| (h.centre.0 - at.0).hypot(h.centre.1 - at.1) < (h.members as f32 / std::f32::consts::PI).sqrt() + 2.0 * reach * sc)
    }

    /// Forms a mini-boss round `at` (fine cells), of the walkers within
    /// `reach` dish cells (by its grade, `BossRules::reach_at`), on the
    /// first free lump, its grade drawn (`BossRules::grade_lo`); false with
    /// none free.
    pub fn form_boss(&mut self, at: (f32, f32), reach: f32, cause: BossCause) -> bool {
        // Its kind first. A crowd's leech or sapper forms at the crowded
        // knot nearest its pump or wall (Direction's call, 2026-11-20): from
        // the knot nearest the player their errands were 150 to 250 world
        // units off, walked at 1 to 4 units a second, and none of six on
        // the owner's nine maps got there inside its `trip`. Drawing them
        // only with a target within reach (Direction's first rule) drew
        // none at all: no pump or wall stood within 180 units of a knot.
        let now = self.world.ticks();
        let r = self.rules.boss;
        let mut b = Boss { lump: 0, born: now, at, cause, phase: BossPhase::Gather, first: 0, members: 0, centre: at, grade: 0.0, kind: BossKind::Hunter, stolen: 0.0, visited: 0, lived: 0.0, walked: 0.0, backs: 0, pounced: 0, seed: 0, dived: 0, rose: 0, shaken: 0, tendril: 0, cut: 0, fed: 0.0, hop: 0, landed: 0 };
        b.kind = self.pick_kind(&b);
        let mut at = at;
        // A mortar likewise takes the crowded knot nearest the player's
        // things, which (never inside the guns, `crowded_knot`) is at the
        // edge of their reach: from the knot weighted by nearness the first
        // one filmed sat 260 units off with nothing to throw at.
        if cause == BossCause::Crowd && matches!(b.kind, BossKind::Leech | BossKind::Sapper | BossKind::Mortar | BossKind::Siege) {
            if let Some(p) = self.crowded_knot(Some(&b)) {
                at = p;
            }
        }
        // Never on a march (`RaidRules::march`): a lump forming takes every
        // walker in its reach from its lump, and a march is both a crowded
        // knot and a part away from food.
        // Nor on a ripening fruit (`fruit.rs`, 2026-11-20), for the same
        // reason.
        // Nor on the heart (the origin or the last stand's, 11-24): on
        // planet 7 map C the crowd's top was the packed heart, and a Crowd
        // wanderer formed there at 58 s took 954 of its 1,575 members
        // (lavapipe, run 1795119328), on the GTX 1070 enough to break it
        // at 59 s with no shot fired. Kept out of the engine, where a
        // lump that never took another's members also stopped a mortar
        // taking its thrown members back (the CPU's mortar test).
        if self.lump_clash(at, reach, None) {
            return false;
        }
        // A lump no boss, march or fruit holds.
        let Some(lump) = (0..LUMPS).find(|&l| !self.lump_taken(l)) else { return false };
        let (mut lo, mut hi) = (r.grade_lo.clamp(0.0, 1.0), r.grade_hi.clamp(0.0, 1.0));
        if self.boss_late() {
            lo = lo.max(r.late_grade.clamp(0.0, 1.0));
            hi = hi.max(lo);
        }
        let grade = lo + (hi - lo).max(0.0) * self.bosses.rng.f32();
        self.world.form_lump(lump, Some((at, r.reach_at(reach, grade))));
        let cell = crate::mould::larder_world::raid_cell(at, self.world.size());
        self.world.set_lump(lump, Lump { aim: cell, leash: r.leash_at(r.clench, grade), armour: r.armour_word(r.armour_at(grade), grade), bite: r.bite_at(grade), ..Lump::default() });
        (b.lump, b.at, b.centre, b.grade) = (lump, at, at, grade);
        self.bosses.live.push(b);
        true
    }

    /// Its kind (`BossRules::kinds`): forced by `kind`, else drawn by the
    /// weights among the kinds with a target from where it formed (a
    /// cut-off part: the runners only).
    pub(super) fn pick_kind(&mut self, b: &Boss) -> BossKind {
        let r = self.rules.boss;
        let forced = r.kind.round() as usize;
        if (1..=BossKind::ALL.len()).contains(&forced) {
            return BossKind::ALL[forced - 1];
        }
        let army = if self.boss_late() { self.army_scale() } else { 0.0 };
        let w: Vec<f32> = BossKind::ALL
            .iter()
            .enumerate()
            .map(|(i, &kind)| {
                let runner = matches!(kind, BossKind::Hunter | BossKind::Wanderer | BossKind::Pinwheel);
                let able = matches!(kind, BossKind::Hunter | BossKind::Mortar | BossKind::Pinwheel) || (kind == BossKind::Siege && !self.siege_targets().is_empty()) || self.boss_goal(&Boss { kind, ..*b }).is_some();
                let late = if kind == BossKind::Mortar { r.late_mortar.max(0.0) * army } else { 0.0 };
                let scale = if kind == BossKind::Sapper && r.sapper_army > 0.0 { (self.army_scale() / r.sapper_army).min(1.0) } else { 1.0 };
                if (b.cause != BossCause::Cut || runner) && able { (r.kinds[i].max(0.0) + late) * scale } else { 0.0 }
            })
            .collect();
        let sum: f32 = w.iter().sum();
        if sum <= 0.0 {
            return BossKind::Hunter;
        }
        let mut x = self.bosses.rng.f32() * sum;
        for (i, &wi) in w.iter().enumerate() {
            if x < wi {
                return BossKind::ALL[i];
            }
            x -= wi;
        }
        BossKind::Hunter
    }

    /// The squad's size on the strikers' scale (`StrikerRules::few`,
    /// `full`): 0 at `few` live soldiers or fewer, 1 from `full`.
    pub fn army_scale(&self) -> f32 {
        let r = self.rules.strikers;
        let alive = self.soldiers.iter().filter(|s| s.alive).count() as f32;
        ((alive - r.few) / (r.full - r.few).max(1.0)).clamp(0.0, 1.0)
    }

    /// The live soldiers' centre and the farthest of them from it (fine
    /// cells), and the guns' reach round them; None with no soldier.
    fn squad_ring(&self) -> Option<((f32, f32), f32)> {
        let live: Vec<(f32, f32)> = self.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        if live.is_empty() {
            return None;
        }
        let n = live.len() as f32;
        let c = (live.iter().map(|p| p.0).sum::<f32>() / n, live.iter().map(|p| p.1).sum::<f32>() / n);
        let spread = live.iter().map(|p| (p.0 - c.0).hypot(p.1 - c.1)).fold(0.0, f32::max);
        let fight = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * self.world.scale();
        Some((c, spread + fight))
    }

    /// Where a body at `from` of radius `body` aims on its way to `to`
    /// round the squad (`squad_ring`): `to` while the straight line keeps
    /// clear of the ring, else the point beside the ring on `from`'s side.
    fn round_squad(&self, from: (f32, f32), to: (f32, f32), body: f32) -> (f32, f32) {
        let Some((c, ring)) = self.squad_ring() else { return to };
        let ring = ring + body;
        let n = nearest_on(from, to, c);
        if (n.0 - c.0).hypot(n.1 - c.1) >= ring || (from.0 - c.0).hypot(from.1 - c.1) < ring {
            return to;
        }
        // Off the line through the centre, on the side `from` is on.
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let l = dx.hypot(dy).max(1e-3);
        let mut side = (-dy / l, dx / l);
        if (from.0 - c.0) * side.0 + (from.1 - c.1) * side.1 < 0.0 {
            side = (-side.0, -side.1);
        }
        (c.0 + side.0 * 1.2 * ring, c.1 + side.1 * 1.2 * ring)
    }

    /// A late boss's errand round a big squad (`BossRules::round_far`):
    /// the standing building or pump nearest it that no soldier's guns
    /// reach, within `round_far`, held while it stands and stays out of
    /// reach; else the squad's far side, from which it hunts. None: it
    /// hunts as before.
    pub(super) fn round_errand(&mut self, b: &mut Boss, now: u64) -> Option<(f32, f32)> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let (c, ring) = self.squad_ring()?;
        let fight = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * sc;
        let body = (b.members as f32 / std::f32::consts::PI).sqrt();
        let soldiers: Vec<(f32, f32)> = self.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        let clear = |p: (f32, f32)| soldiers.iter().all(|q| (q.0 - p.0).hypot(q.1 - p.1) > fight);
        let d = |p: (f32, f32)| (p.0 - b.centre.0).hypot(p.1 - b.centre.1);
        let standing = |q: (f32, f32)| self.buildings.iter().any(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }) && w.at == q);
        let held = match b.phase {
            BossPhase::Go(q) | BossPhase::Sit(q, _) if standing(q) && clear(q) => Some(q),
            _ => None,
        };
        let p = held.or_else(|| {
            self.buildings
                .iter()
                .filter(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }) && clear(w.at) && d(w.at) <= r.round_far * sc)
                .map(|w| w.at)
                .min_by(|a, q| d(*a).total_cmp(&d(*q)))
        });
        let p = match p {
            Some(p) => p,
            None => {
                // The far side, once: there it hunts (`visited` 1).
                if b.visited != 0 {
                    return None;
                }
                let (dx, dy) = (c.0 - b.centre.0, c.1 - b.centre.1);
                let l = dx.hypot(dy).max(1e-3);
                let far = (c.0 + dx / l * (ring + body), c.1 + dy / l * (ring + body));
                if !self.world.open(far.0, far.1) || d(far) > r.round_far * sc {
                    return None;
                }
                if (far.0 - b.centre.0).hypot(far.1 - b.centre.1) <= body + 2.0 * sc {
                    b.visited = 1;
                    return None;
                }
                b.phase = BossPhase::Go(far);
                return Some(far);
            }
        };
        let off = d(p);
        b.phase = match b.phase {
            BossPhase::Sit(q, since) if q == p && off <= 2.0 * (body + 2.0 * sc) => BossPhase::Sit(q, since),
            _ if off <= body + 2.0 * sc => BossPhase::Sit(p, now),
            _ => BossPhase::Go(p),
        };
        Some(p)
    }

    /// Where boss `b`'s errand takes it (fine cells): a wanderer's next
    /// fresh crystal far off and not rooted on before, a sapper's nearest
    /// point of a standing wall (else the nearest building), a leech's
    /// nearest working pump. None for a hunter, or with nothing to go for.
    pub fn boss_goal(&self, b: &Boss) -> Option<(f32, f32)> {
        let d = |p: (f32, f32)| (p.0 - b.centre.0).hypot(p.1 - b.centre.1);
        let near = |ps: Vec<(f32, f32)>| ps.into_iter().min_by(|a, c| d(*a).total_cmp(&d(*c)));
        match b.kind {
            BossKind::Hunter | BossKind::Mortar | BossKind::Pinwheel | BossKind::Siege => None,
            BossKind::Wanderer => {
                // A hop toward the player (2026-11-20): the nearest fresh
                // crystal to it of those nearer the player's things than it
                // is, else the one nearest them, so it comes crystal by
                // crystal, growing at each. Until then the nearest to
                // itself, and on the owner's own maps every wanderer grazed
                // the far side of the slime and never came within 55 world
                // units of a soldier. With nothing of the player's, the
                // nearest to itself.
                let r = self.rules.boss;
                let far = r.far * self.world.scale();
                let cs = self.world.crystals();
                let ok: Vec<(f32, f32)> = cs.iter().enumerate().filter(|&(j, _)| j >= 64 || b.visited & 1 << j == 0).filter(|&(j, c)| c.1 >= r.fresh * self.start_charge.get(j).copied().unwrap_or(0.0) && c.1 > 0.0 && d(c.0) >= far).map(|(_, c)| c.0).collect();
                let mine = self.player_things();
                let to_mine = |p: (f32, f32)| mine.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f32::INFINITY, f32::min);
                let toward: Vec<(f32, f32)> = ok.iter().copied().filter(|&c| to_mine(c) < to_mine(b.centre)).collect();
                if mine.is_empty() {
                    near(ok)
                } else if toward.is_empty() {
                    ok.into_iter().min_by(|a, c| to_mine(*a).total_cmp(&to_mine(*c)))
                } else {
                    near(toward)
                }
            }
            BossKind::Sapper => {
                let walls: Vec<(f32, f32)> = self.buildings.iter().filter(|w| w.alive).filter_map(|w| if let Kind::Wall { to } = w.kind { Some(nearest_on(w.at, to, b.centre)) } else { None }).collect();
                near(walls).or_else(|| near(self.buildings.iter().filter(|w| w.alive).map(|w| w.at).collect()))
            }
            BossKind::Wrecker => {
                // Unguarded first, as a siphon's pump; a wall only with
                // nothing else built.
                let guard = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * self.world.scale();
                let built: Vec<(f32, f32)> = self.buildings.iter().filter(|w| w.alive && !matches!(w.kind, Kind::Wall { .. })).map(|w| w.at).collect();
                let free: Vec<(f32, f32)> = built.iter().copied().filter(|p| !self.soldiers.iter().any(|s| s.alive && (s.x - p.0).hypot(s.y - p.1) < guard)).collect();
                let walls: Vec<(f32, f32)> = self.buildings.iter().filter(|w| w.alive).filter_map(|w| if let Kind::Wall { to } = w.kind { Some(nearest_on(w.at, to, b.centre)) } else { None }).collect();
                near(free).or_else(|| near(built)).or_else(|| near(walls))
            }
            BossKind::Leech => {
                let pumps: Vec<(f32, f32)> = self.buildings.iter().filter(|w| w.alive && w.kind == Kind::Pump && w.up()).map(|w| w.at).collect();
                // A siphon that keeps clear of soldiers (`siphon_shy`) goes
                // for the nearest pump no soldier guards, within its guns'
                // reach and the panic margin, and only with none for the
                // nearest: on run 1795106014's planet 1 (`hand=pumps`) one
                // set on a guarded pump backed off and came back for 40 s.
                let r = self.rules.boss;
                let guard = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * self.world.scale();
                let free: Vec<(f32, f32)> = pumps.iter().copied().filter(|p| !self.soldiers.iter().any(|s| s.alive && (s.x - p.0).hypot(s.y - p.1) < guard)).collect();
                if r.siphon > 0.0 && r.siphon_shy >= 0.0 && !free.is_empty() {
                    near(free)
                } else {
                    near(pumps)
                }
            }
        }
    }

    /// Boss `b`'s errand this second: its goal, and its phase on the way
    /// (`Go`) or there (`Sit`); a wanderer that has sat out its `root`
    /// takes in the slime round it and sets off for the next. None: it has
    /// nothing to go for and hunts instead.
    fn errand(&mut self, b: &mut Boss, now: u64) -> Option<(f32, f32)> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let body = (b.members as f32 / std::f32::consts::PI).sqrt();
        if let (BossPhase::Sit(p, since), BossKind::Wanderer) = (b.phase, b.kind) {
            if now < since + (r.root.max(0.0) * self.rules.tps as f32).round() as u64 {
                return Some(p);
            }
            // Rooted long enough: it takes in the slime there and goes on.
            if let Some(j) = self.world.crystals().iter().position(|c| c.0 == p) {
                if j < 64 {
                    b.visited |= 1 << j;
                }
            }
            let reach = (body * r.grow / sc).clamp(1.0, 2.0 * r.reach);
            self.world.grow_lump(b.lump, (b.centre, reach));
        }
        // A sapper that has worn a hole through the wall where it sat goes
        // through it to the far side (`visited` 1), then hunts (2). The
        // first film's sapper sat on at its hole for 25 s after the slime
        // poured through; one that left when the wall's middle cell at its
        // spot broke slid along the wall, 45 s before the hole; one that
        // hunted from the hole slid along the wall too (the aim pulls
        // straight, the lump does not find paths).
        if b.kind == BossKind::Sapper {
            match (b.visited, b.phase) {
                (1, BossPhase::Go(p)) => {
                    if (p.0 - b.centre.0).hypot(p.1 - b.centre.1) > body.max(2.0 * sc) {
                        return Some(p);
                    }
                    b.visited = 2;
                    return None;
                }
                (1.., _) => return None,
                (_, BossPhase::Sit(q, _)) => {
                    if let Some(p) = self.hole_through(q, b.centre, body) {
                        b.visited = 1;
                        b.phase = BossPhase::Go(p);
                        return Some(p);
                    }
                }
                _ => {}
            }
        }
        // A goal it has holds while it stands (a wanderer's far crystal
        // would fall under `far` as it closes in; a sapper's nearest point
        // would slide along the wall to its end and round it, as the first
        // test run showed).
        let p = match b.phase {
            BossPhase::Go(q) | BossPhase::Sit(q, _) if self.goal_holds(b, q) => q,
            _ => self.boss_goal(b)?,
        };
        let reach = match b.kind {
            BossKind::Wanderer => self.world.crystals().iter().position(|c| c.0 == p).map_or(0.0, |j| self.world.crystal_r(j)),
            // It sits (and spreads into its ring) with its edge still at
            // the ring, before its body piles onto the building: on the
            // first film both pumps died of its touch on the way in.
            BossKind::Wrecker => self.wreck_reach(p) + 2.0 * sc,
            _ => 2.0 * sc,
        };
        let off = (p.0 - b.centre.0).hypot(p.1 - b.centre.1);
        // Once sitting it stays sat unless pushed well off (twice as far).
        b.phase = match b.phase {
            BossPhase::Sit(q, since) if q == p && off <= 2.0 * (body + reach) => BossPhase::Sit(q, since),
            _ if off <= body + reach => BossPhase::Sit(p, now),
            _ => BossPhase::Go(p),
        };
        Some(p)
    }

    /// Where a body at `from` of radius `body` goes through a hole in the
    /// standing wall through `q`: that far past the wall's far side, along
    /// its normal. None while the wall there is not holed: open ground all
    /// the way across it, from a half cell before it to a half cell past.
    fn hole_through(&self, q: (f32, f32), from: (f32, f32), body: f32) -> Option<(f32, f32)> {
        let near = |w: &super::Building| match w.kind {
            Kind::Wall { to } => {
                let n = nearest_on(w.at, to, q);
                ((n.0 - q.0).hypot(n.1 - q.1) < 0.5).then_some((w.at, to))
            }
            _ => None,
        };
        let (a, to) = self.buildings.iter().filter(|w| w.alive).find_map(near)?;
        let l = (to.0 - a.0).hypot(to.1 - a.1);
        if l <= 0.0 {
            return None;
        }
        // The normal, pointing away from the body.
        let n = (-(to.1 - a.1) / l, (to.0 - a.0) / l);
        let n = if (q.0 - from.0) * n.0 + (q.1 - from.1) * n.1 < 0.0 { (-n.0, -n.1) } else { n };
        let s = self.world.scale();
        let half = (0.5 * self.rules.wall_width + 0.5) * s;
        let steps = (4.0 * half / s).ceil().max(1.0) as i32;
        let open = (0..=steps).all(|i| {
            let o = -half + 2.0 * half * i as f32 / steps as f32;
            self.world.open(q.0 + n.0 * o, q.1 + n.1 * o)
        });
        open.then_some((q.0 + n.0 * (half + body), q.1 + n.1 * (half + body)))
    }

    /// Whether `q` is on a standing wall's line.
    fn on_wall(&self, q: (f32, f32)) -> bool {
        self.buildings.iter().filter(|w| w.alive).any(|w| match w.kind {
            Kind::Wall { to } => {
                let n = nearest_on(w.at, to, q);
                (n.0 - q.0).hypot(n.1 - q.1) < 0.5
            }
            _ => false,
        })
    }

    /// Whether goal `q` still stands for boss `b`: a wanderer's fresh
    /// crystal not yet rooted on, a point on a standing wall or a standing
    /// building for a sapper, a working pump for a leech.
    fn goal_holds(&self, b: &Boss, q: (f32, f32)) -> bool {
        let r = self.rules.boss;
        match b.kind {
            BossKind::Hunter | BossKind::Mortar | BossKind::Pinwheel | BossKind::Siege => false,
            BossKind::Wanderer => self.world.crystals().iter().enumerate().any(|(j, c)| c.0 == q && (j >= 64 || b.visited & 1 << j == 0) && c.1 > 0.0 && c.1 >= r.fresh * self.start_charge.get(j).copied().unwrap_or(0.0)),
            BossKind::Sapper => self.on_wall(q) || self.buildings.iter().any(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }) && w.at == q),
            // Its building while it stands; a wall only while nothing else
            // stands.
            BossKind::Wrecker => self.buildings.iter().any(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }) && w.at == q) || (self.on_wall(q) && !self.buildings.iter().any(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }))),
            // A shy siphon's pump stops holding once a soldier guards it
            // (`boss_goal` then picks one none guards, if there is one).
            BossKind::Leech => {
                let guard = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * self.world.scale();
                let guarded = r.siphon > 0.0 && r.siphon_shy >= 0.0 && self.soldiers.iter().any(|s| s.alive && (s.x - q.0).hypot(s.y - q.1) < guard);
                !guarded && self.buildings.iter().any(|w| w.alive && w.kind == Kind::Pump && w.up() && w.at == q)
            }
        }
    }

    /// How far from a building at `p` a wrecker's edge is when it sits
    /// on it (fine cells): `WRECK_RING` dish cells past the building's
    /// touch (`BuildRules::touch`), or a leech's ring round a pump; 0 on a
    /// wall's point.
    fn wreck_reach(&self, p: (f32, f32)) -> f32 {
        let standing = self.buildings.iter().any(|w| w.alive && !matches!(w.kind, Kind::Wall { .. }) && (w.at.0 - p.0).hypot(w.at.1 - p.1) < 1.0);
        if !standing {
            return 0.0;
        }
        let sc = self.world.scale();
        self.leech_ring(p).max((self.rules.build.touch + WRECK_RING) * sc)
    }

    /// **A wrecker over what it eats** (the owner, 12-02 19:02Z: "covered
    /// over the building instead of just surrounding it. Although not sure
    /// how this would look on a wall"): a disc pulled onto a building, or
    /// on a wall a rope along it (`Lump::rope`) its body's length each
    /// way from `p`, as wide as `WRECK_WALL`. On a building it rings it
    /// first (`wreck_reach`) and closes in over `WRECK_CLOSE` seconds
    /// (`sat` ticks since it sat), so the wrap and then the cover show:
    /// pulled straight on, a turret died of its touch before the body was
    /// over it (300 to 0 in 2 s, its edge beside it); held in a ring (that
    /// evening's first cut) it stood clear in the middle 6 s.
    fn wreck_cover(&self, p: (f32, f32), body: f32, sat: u64, strong: Lump, clench: f32) -> Lump {
        let r = self.rules.boss;
        let size = self.world.size();
        let cell = move |q: (f32, f32)| crate::mould::larder_world::raid_cell(q, size);
        let closed = (sat as f32 / (WRECK_CLOSE * self.rules.tps as f32)).min(1.0);
        let ring = self.wreck_reach(p) * (1.0 - closed);
        let ring = if ring < self.world.scale() { 0.0 } else { ring };
        let plain = Lump { aim: cell(p), pull: r.pull, leash: clench, ring, ..strong };
        let wall = self.buildings.iter().filter(|w| w.alive).find_map(|w| match w.kind {
            Kind::Wall { to } if (nearest_on(w.at, to, p).0 - p.0).hypot(nearest_on(w.at, to, p).1 - p.1) < 0.5 => Some((w.at, to)),
            _ => None,
        });
        let Some((a, b)) = wall else { return plain };
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        if l < 1.0 {
            return plain;
        }
        let (ux, uy) = ((b.0 - a.0) / l, (b.1 - a.1) / l);
        let along = |s: f32| nearest_on(a, b, (p.0 + ux * s, p.1 + uy * s));
        Lump { aim: cell(along(-body)), ..plain }.rope(WRECK_WALL * self.world.scale(), cell(along(body)))
    }

    /// The live leech sitting on building `k` (a pump), if any.
    /// The ring (fine cells) a leech sat at `p` holds round its pump: the
    /// pump's crystal's radius x `BossRules::ring`; 0 with none.
    fn leech_ring(&self, p: (f32, f32)) -> f32 {
        let r = self.rules.boss.ring;
        let pump = self.buildings.iter().find(|w| w.alive && w.kind == Kind::Pump && (w.at.0 - p.0).hypot(w.at.1 - p.1) < 1.0);
        match pump.and_then(|w| w.crystal) {
            Some(c) if r > 0.0 => self.world.crystal_r(c) * r,
            _ => 0.0,
        }
    }

    /// Or a siphon whose tendril holds `siphon_hold` walkers with its
    /// centre within the pump's ring, six dish cells and half its rope's
    /// length.
    pub fn leech_on(&self, k: usize) -> Option<usize> {
        let at = self.buildings.get(k)?.at;
        let sat = self.bosses.live.iter().position(|b| b.kind == BossKind::Leech && matches!(b.phase, BossPhase::Sit(p, _) if (p.0 - at.0).hypot(p.1 - at.1) < 1.0));
        sat.or_else(|| {
            let lumps = self.world.lumps();
            self.bosses.live.iter().position(|b| {
                // Round the middle of its rope, as `Game::siphon` counts it.
                let body = (b.members as f32 / std::f32::consts::PI).sqrt();
                let near = self.leech_ring(at) + 6.0 * self.world.scale() + 0.5 * ((b.centre.0 - at.0).hypot(b.centre.1 - at.1) - body).max(0.0);
                b.tendril > 0
                    && self.bosses.shells.iter().any(|sh| sh.lump + 1 == b.tendril as usize && (sh.target.0 - at.0).hypot(sh.target.1 - at.1) < 1.0)
                    && lumps[b.tendril as usize - 1].is_some_and(|(x, y, n)| n as f32 >= self.rules.boss.siphon_hold.max(1.0) && (x - at.0).hypot(y - at.1) <= near)
            })
        })
    }

    /// The mould grid at a dish cell a square (`World::mould_grid`) with
    /// its size, if the world gives one.
    fn boss_grid(&self) -> Option<(Vec<u32>, usize, usize, usize)> {
        let bin = (self.world.scale() as usize).max(1);
        let g = self.world.mould_grid(bin)?;
        let (w, h) = self.world.size();
        let (gw, gh) = (w.div_ceil(bin), h.div_ceil(bin));
        (g.len() >= gw * gh && gw * gh > 0).then_some((g, gw, gh, bin))
    }

    /// A crowded knot (fine cells): of the squares whose square of side
    /// 2 `reach` + 1 round them is at least `crowd` full, one picked
    /// weighted by how full, away from the live mini-bosses. With `errand`
    /// (a leech or sapper drawn there), the one nearest its pump or wall
    /// instead (`Game::form_boss`).
    fn crowded_knot(&mut self, errand: Option<&Boss>) -> Option<(f32, f32)> {
        let r = self.rules.boss;
        let sc = self.world.scale();
        let (g, gw, gh, bin) = self.boss_grid()?;
        // Box sums by a summed-area table, a square of side 2 x reach + 1.
        let mut sat = vec![0u64; (gw + 1) * (gh + 1)];
        for y in 0..gh {
            for x in 0..gw {
                sat[(y + 1) * (gw + 1) + x + 1] = g[y * gw + x] as u64 + sat[y * (gw + 1) + x + 1] + sat[(y + 1) * (gw + 1) + x] - sat[y * (gw + 1) + x];
            }
        }
        let q = r.reach.max(1.0).round() as usize;
        let boxed = |x: usize, y: usize| {
            let (x0, y0, x1, y1) = (x.saturating_sub(q), y.saturating_sub(q), (x + q + 1).min(gw), (y + q + 1).min(gh));
            sat[y1 * (gw + 1) + x1] + sat[y0 * (gw + 1) + x0] - sat[y0 * (gw + 1) + x1] - sat[y1 * (gw + 1) + x0]
        };
        let away = 2.0 * r.reach * sc;
        // A full square: a walker on each of its fine cells.
        let full = ((2 * q + 1) * (2 * q + 1) * bin * bin) as f32;
        let floor = (r.crowd.clamp(0.0, 1.0) * full).ceil() as u64;
        // Thinner at the front (`BossRules::front_crowd`): the least any
        // square may hold, checked again by its distance below.
        let front = r.front > 0.0;
        let floor_lo = if front { (r.crowd.clamp(0.0, 1.0) * r.front_crowd.clamp(0.0, 1.0) * full).ceil() as u64 } else { floor };
        let mut sums: Vec<(usize, u64)> = Vec::new();
        for y in q..gh.saturating_sub(q) {
            for x in q..gw.saturating_sub(q) {
                if g[y * gw + x] == 0 {
                    continue;
                }
                let b = boxed(x, y);
                if b < floor_lo.max(1) {
                    continue;
                }
                let p = ((x as f32 + 0.5) * bin as f32, (y as f32 + 0.5) * bin as f32);
                if self.bosses.live.iter().any(|b| (b.centre.0 - p.0).hypot(b.centre.1 - p.1) < away) {
                    continue;
                }
                sums.push((y * gw + x, b));
            }
        }
        self.bosses.crowd_top = sums.iter().map(|s| s.1 as f32 / full).fold(0.0, f32::max);
        // Nearer the player's things more likely (`BossRules::near`).
        // Never within the squad's guns (and the panic margin past them):
        // it clenches first, its tell, and one that formed on top of the
        // owner's 78 soldiers on his planet 4 (run 1795038793) was shot to
        // nothing in 3 s, still clenching.
        let mine = self.player_things();
        let fight = (self.gun_range_max() + self.rules.panic_margin.max(0.0)) * sc;
        let at = |i: usize| (((i % gw) as f32 + 0.5) * bin as f32, ((i / gw) as f32 + 0.5) * bin as f32);
        // The soldiers and the player's things by squared distance (`Near`):
        // a scan by `hypot` of every soldier and thing for every crowded
        // square, and a Mortar's line to every thing from every square,
        // took up to 60 ms in one call on planet 8 (the 4K thread's split
        // on the GTX 1070, 11-24), a stutter every new mini-boss.
        let guns: Vec<(f32, f32)> = self.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        let (near_guns, near_mine) = (Near::new(&guns), Near::new(&mine));
        // In blocks of 16 x 16 squares, each asking only the points that
        // can answer for it (`Near::for_box`).
        const BLOCK: usize = 16;
        let bw = gw.div_ceil(BLOCK);
        let mut blocks: std::collections::HashMap<usize, (Near, Near)> = std::collections::HashMap::new();
        let weights: Vec<f64> = sums
            .iter()
            .map(|&(i, b)| {
                let (bx, by) = ((i % gw) / BLOCK, (i / gw) / BLOCK);
                let (mine_here, guns_here) = blocks.entry(by * bw + bx).or_insert_with(|| {
                    let lo = (((bx * BLOCK) as f32 + 0.5) * bin as f32, ((by * BLOCK) as f32 + 0.5) * bin as f32);
                    let hi = (lo.0 + ((BLOCK - 1) * bin) as f32, lo.1 + ((BLOCK - 1) * bin) as f32);
                    (near_mine.for_box(lo, hi, 0.0).0, near_guns.for_box(lo, hi, fight).1)
                });
                if guns_here.any_within(at(i), fight) {
                    return 0.0;
                }
                let d = mine_here.nearest(at(i)) / sc;
                let w = if front && d.is_finite() {
                    // Past the guns' reach of the nearest thing, in fronts.
                    let past = ((d - fight / sc) / r.front).max(0.0);
                    let need = r.crowd.clamp(0.0, 1.0) * (r.front_crowd.clamp(0.0, 1.0) + (1.0 - r.front_crowd.clamp(0.0, 1.0)) * past.min(1.0));
                    if (b as f32) < need * full {
                        return 0.0;
                    }
                    1.0 / (1.0 + past.powi(4))
                } else if r.near > 0.0 && d.is_finite() {
                    1.0 / (1.0 + (d / r.near).powi(2))
                } else {
                    1.0
                };
                b as f64 * w as f64
            })
            .collect();
        if let Some(e) = errand {
            // A mortar's goal is the player's nearest thing.
            // (one it can throw at: a clear line, `Game::mortar`).
            let ground = if e.kind == BossKind::Mortar { self.boss_ground() } else { None };
            let short = 4.0 * sc;
            if e.kind == BossKind::Mortar {
                // The square nearest a thing it can see, the first of a tie
                // as `min_by` gives: squares in order of their nearest thing
                // seen or not (never further than the nearest it can see),
                // each one's lines walked nearest first, and done once that
                // bound passes the best found. Every square's line to every
                // thing was the cost before.
                let clear = |p: (f32, f32), q: (f32, f32)| ground.as_ref().is_none_or(|(g, w, h)| line_clear(g, *w, *h, p, q, short));
                let open: Vec<(f32, f32)> = sums.iter().zip(&weights).filter(|(_, &w)| w > 0.0).map(|(s, _)| at(s.0)).collect();
                return nearest_seen(&open, &mine, &near_mine, clear).map(|o| open[o]);
            }
            let to_goal = |p: (f32, f32)| self.boss_goal(&Boss { centre: p, ..*e }).map_or(f32::INFINITY, |g| (g.0 - p.0).hypot(g.1 - p.1));
            let i = sums.iter().zip(&weights).filter(|(_, &w)| w > 0.0).map(|(s, _)| (s.0, to_goal(at(s.0)))).filter(|s| s.1.is_finite()).min_by(|a, c| a.1.total_cmp(&c.1))?.0;
            return Some(at(i));
        }
        let total: f64 = weights.iter().sum();
        let mut pick = self.bosses.rng.f32() as f64 * total;
        let i = sums.iter().zip(&weights).find(|(_, &w)| {
            if pick < w {
                return true;
            }
            pick -= w;
            false
        })?.0;
        Some((((i.0 % gw) as f32 + 0.5) * bin as f32, ((i.0 / gw) as f32 + 0.5) * bin as f32))
    }

    /// The slime's parts (`parts`) on the mould grid, a crystal with food
    /// left feeding the parts it touches.
    pub fn slime_parts(&self) -> Vec<Part> {
        let Some((g, gw, gh, bin)) = self.boss_grid() else { return Vec::new() };
        let food: Vec<((f32, f32), f32)> = self.world.crystals().iter().enumerate().filter(|(_, c)| c.1 > 0.0).map(|(i, c)| (c.0, self.world.crystal_r(i))).collect();
        parts(&g, gw, gh, bin, &food)
    }

    /// **The mini-boss soldier `k` shoots first** (owner 04:58Z, round 1's
    /// question 6, "yes"): of the live mini-bosses whose body (a packed
    /// disc of its members, a walker a fine cell) comes within its next
    /// shot's reach (`Game::shot_reach`) and that it can see, the nearest;
    /// the point it aims at (the centre, or the body's near edge's line at
    /// that reach) and the body's radius (fine cells). A soldier with slime
    /// on it (`touching`) shoots that instead unless the mini-boss's body
    /// is within its defend reach (`Rules::defend`), so being eaten is
    /// never ignored for a body further off (review of the mini-boss PR).
    /// One function on top of the default aim so the gun thread's aim
    /// cards can put their own rule over it.
    ///
    /// The origin too (`origin.rs`, 11-22, Engine's siege table on #699):
    /// soldiers beside it on Fight shot the densest slime in reach, the
    /// body round it, not its members, so it seldom lost the 2% a second
    /// that stops its regrowth (run seed 2's planet 1: in range from 2:50
    /// to 12:00, it held 2,188 of 2,314). Only for a soldier within its
    /// reach (`OriginRules::near` past its crystal's rim, where it lunges),
    /// so it never draws fire from across the map.
    pub fn boss_aim(&self, k: usize) -> Option<((f32, f32), f32)> {
        self.boss_aim_within(k, f32::INFINITY)
    }

    /// `boss_aim`, of the bodies whose edge also comes within `limit` fine
    /// cells: `Game::target` passes `Rules::near_first` while the soldier
    /// has slime that near to shoot (11-22), so only a near body takes its
    /// fire from the walkers beside it.
    pub fn boss_aim_within(&self, k: usize, limit: f32) -> Option<((f32, f32), f32)> {
        let s = self.soldiers[k];
        let sc = self.world.scale();
        let reach = self.shot_reach(k) * sc;
        let mine = if s.touching > 0 { self.rules.defend * sc } else { f32::INFINITY }.min(limit);
        let origin = self.stand.live.filter(|h| h.origin && h.members > 0 && self.origin_reaches(k)).map(|h| (h.centre, h.members));
        self.bosses
            .live
            .iter()
            .filter(|b| b.members > 0)
            .map(|b| (b.centre, b.members))
            .chain(origin)
            .map(|(centre, members)| {
                let r = (members as f32 / std::f32::consts::PI).sqrt();
                let (dx, dy) = (centre.0 - s.x, centre.1 - s.y);
                (centre, r, dx.hypot(dy), (dx, dy))
            })
            .filter(|&(c, r, d, _)| d - r <= reach.min(mine) && self.clear_line((s.x, s.y), c))
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(c, r, d, (dx, dy))| {
                let t = (reach / d.max(0.1)).min(1.0);
                (if t < 1.0 { (s.x + dx * t, s.y + dy * t) } else { c }, r)
            })
    }

    /// How far soldier `k`'s next shot flies, dish cells: its gun's reach
    /// times the range of the bullet it fires next (`Soldier::next` of its
    /// squad's casts, as `begin_step` fires them). A buckshot's 0.6 fell
    /// short of a mini-boss its gun's reach took in, so every shot hit
    /// empty ground (review of the mini-boss PR).
    pub fn shot_reach(&self, k: usize) -> f32 {
        let s = self.soldiers[k];
        let q = s.squad as usize;
        let m = self.mods(q);
        let ammo = if m.casts > 0 { m.ammo[(s.next % m.casts) as usize] } else { Default::default() };
        // Stretched by high ground (`Game::soldier_reach`, Squad lane 2026-12-04).
        self.soldier_reach(k) * ammo.range()
    }

    /// **What the view reads of each lump** (for the look thread,
    /// 2026-11-16): 0 for a lump with no mini-boss; else bits 0-2 its kind
    /// (`BossKind`: 1 hunter, 2 wanderer, 3 sapper, 4 leech), bit 3 set once
    /// it leaves (hunting or on its errand; clear while it gathers),
    /// bits 4-7 its strength grade 0-15 (`Boss::grade`), bit 8 set while it
    /// fades after breaking up (`BossRules::fade`) and bits 9-15 how far
    /// through the fade, 0 to 127 (from the game's ticks, so it moves a
    /// frame at a time); with bit 8 clear, bits 9-15 are its move
    /// (`move_bits`).
    pub fn lump_looks(&self) -> [u16; LUMPS] {
        let mut out = [0u16; LUMPS];
        let word = |b: &Boss| b.kind.look() as u16 | (!matches!(b.phase, BossPhase::Gather) as u16) << 3 | ((b.grade.clamp(0.0, 1.0) * 15.0).round() as u16) << 4;
        let now = self.world.ticks();
        let tps = self.rules.tps as f32;
        for b in &self.bosses.live {
            out[b.lump] = word(b) | self.move_bits(b, now, tps);
        }
        for sh in &self.bosses.shells {
            out[sh.lump] = sh.look;
        }
        let (now, fade) = (self.world.ticks(), (self.rules.boss.fade.max(0.0) * self.rules.tps as f32).max(1.0));
        for (b, until) in &self.bosses.fading {
            let gone = (fade - until.saturating_sub(now) as f32).clamp(0.0, fade) / fade;
            out[b.lump] = word(b) | 1 << 8 | ((gone * 127.0).round() as u16) << 9;
        }
        out
    }

    /// **What a live one is doing, for the view** (2026-12-02, the look
    /// thread's ask: each kind's tell and attack must read): `lump_looks`
    /// bits 9-10 its move, 0 none (walking, sitting), 1 its tell (a
    /// pouncer's crouch, a burrower's first second risen, a roller's wind-up,
    /// a mortar's last second before a throw), 2 its attack (a pouncer in
    /// the air, a roller rolling, a herald's first second after a pulse), 3 buried (a burrower's seed), and bits 11-15 how far through it, 0 to 31.
    /// Only while bit 8 (fading) is clear; a fade keeps bits 9-15.
    fn move_bits(&self, b: &Boss, now: u64, tps: f32) -> u16 {
        let r = self.rules.boss;
        let (mv, k) = match b.phase {
            BossPhase::Crouch(since) => (1u16, now.saturating_sub(since) as f32 / (r.crouch.max(1e-3) * tps)),
            // Over the flight alone (the look thread, 12-02: a height of
            // sin(pi x progress) over flight and settle peaked after it
            // had landed); held at 31 while it settles.
            BossPhase::Leap(_, until) => (2, now.saturating_sub(b.pounced) as f32 / until.saturating_sub(b.pounced + LEAP_SETTLE).max(1) as f32),
            BossPhase::Wind(since) => (1, now.saturating_sub(since) as f32 / (r.roll_wind.max(1e-3) * tps)),
            BossPhase::Roll(_, until) => (2, now.saturating_sub(b.pounced) as f32 / until.saturating_sub(b.pounced).max(1) as f32),
            // Held at the roll's end while its arms whip (as a pouncer's
            // settle).
            BossPhase::Whip(_) => (2, 1.0),
            // A mortar's last `MORTAR_TELL` seconds before a throw.
            BossPhase::Sit(_, last) if matches!(b.kind, BossKind::Mortar | BossKind::Siege) && last > 0 => {
                let every = if b.kind == BossKind::Siege { r.siege_every } else { r.lob_every };
                let next = last + ((every.max(0.0) * tps).round() as u64).max(1);
                let tell = (MORTAR_TELL * tps).round() as u64;
                match now + tell >= next && now < next {
                    true => (1, (now + tell - next) as f32 / tell.max(1) as f32),
                    false => return 0,
                }
            }
            _ if b.seed > 0 => (3, 0.0),
            // A herald's tell: the second before its pulse.
            _ if b.kind == BossKind::Wanderer && r.herald_every > 0.0 && b.cut > b.pounced && now < b.cut + tps as u64 => (1, now.saturating_sub(b.cut) as f32 / tps.max(1.0)),
            // A herald's pulse: its first second after (the slime round it
            // surging, `Game::herald`).
            _ if b.kind == BossKind::Wanderer && r.herald_every > 0.0 && b.pounced > 0 && now < b.pounced + tps as u64 => (2, now.saturating_sub(b.pounced) as f32 / tps.max(1.0)),
            // A burrower rising: its first second up (its body regrows
            // round it over that second).
            _ if b.rose > 0 && now < b.rose + tps as u64 => (1, now.saturating_sub(b.rose) as f32 / tps.max(1.0)),
            _ => return 0,
        };
        mv << 9 | ((k.clamp(0.0, 1.0) * 31.0).round() as u16) << 11
    }

    /// Late in the planet (`BossRules::late`): the slime under that share
    /// of its peak mass.
    pub fn boss_late(&self) -> bool {
        self.peak > 0 && (self.mould as f32) < self.rules.boss.late * self.peak as f32
    }

    /// Where the player's things stand (fine cells): live soldiers and
    /// standing buildings.
    fn player_things(&self) -> Vec<(f32, f32)> {
        self.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).chain(self.buildings.iter().filter(|w| w.alive).map(|w| w.at)).collect()
    }

    /// **A hunter's prey** (`BossRules::stalk`): the live soldier with the
    /// least distance from `at` plus `stalk` x 8 dish cells for each other
    /// soldier within the guns' reach of it; `keep`, its prey till now,
    /// while that scores within a fifth of the best.
    pub(super) fn boss_prey(&self, at: (f32, f32), keep: Option<usize>) -> Option<usize> {
        let stalk = self.rules.boss.stalk;
        if stalk <= 0.0 {
            return self.nearest_soldier(at);
        }
        let sc = self.world.scale();
        let reach = self.gun_range_max() * sc;
        let live: Vec<usize> = (0..self.soldiers.len()).filter(|&k| self.soldiers[k].alive).collect();
        let pos = |k: usize| (self.soldiers[k].x, self.soldiers[k].y);
        let score = |k: usize| {
            let p = pos(k);
            let cover = live.iter().filter(|&&j| j != k && (pos(j).0 - p.0).hypot(pos(j).1 - p.1) < reach).count();
            (p.0 - at.0).hypot(p.1 - at.1) + stalk * 8.0 * sc * cover as f32
        };
        let best = live.iter().copied().min_by(|&a, &b| score(a).total_cmp(&score(b)))?;
        match keep.filter(|&k| k < self.soldiers.len() && self.soldiers[k].alive) {
            Some(k) if score(k) <= 1.2 * score(best) + sc => Some(k),
            _ => Some(best),
        }
    }

    /// **Where a hunter falls back to** (`BossPhase::Back`): the square of
    /// its own slime (`boss_grid`) past the squad's guns (`squad_ring` and
    /// 10 dish cells more) holding the most walkers over 1 + (d / 30 dish
    /// cells)^2, d its distance from `from`; None with no soldier or no
    /// slime out there.
    pub(super) fn back_point(&self, from: (f32, f32)) -> Option<(f32, f32)> {
        let (c, ring) = self.squad_ring()?;
        let (g, gw, gh, bin) = self.boss_grid()?;
        let sc = self.world.scale();
        let (out, near) = (ring + 10.0 * sc, 30.0 * sc);
        let mut best: Option<(f32, (f32, f32))> = None;
        for y in 0..gh {
            for x in 0..gw {
                let n = g[y * gw + x];
                if n < (bin * bin) as u32 / 2 {
                    continue;
                }
                let p = ((x * bin) as f32 + 0.5 * bin as f32, (y * bin) as f32 + 0.5 * bin as f32);
                if (p.0 - c.0).hypot(p.1 - c.1) < out {
                    continue;
                }
                let d = (p.0 - from.0).hypot(p.1 - from.1) / near;
                let w = n as f32 / (1.0 + d * d);
                if best.is_none_or(|(b, _)| w > b) {
                    best = Some((w, p));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// The live soldier nearest `at` (fine cells).
    fn nearest_soldier(&self, at: (f32, f32)) -> Option<usize> {
        (0..self.soldiers.len()).filter(|&k| self.soldiers[k].alive).min_by(|&a, &b| {
            let d = |k: usize| (self.soldiers[k].x - at.0).hypot(self.soldiers[k].y - at.1);
            d(a).total_cmp(&d(b))
        })
    }
}

/// **The slime's parts**: the squares of a mould grid (`gw` x `gh`, `bin`
/// fine cells a side) holding walkers, joined side to side or corner to
/// corner in squares of `PART_BIN` grid squares (so a part's ends a square
/// apart are one part); each part's walkers, centre (fine cells), radius
/// (fine cells, of a packed disc of its walkers) and whether it touches one
/// of the `food` discs (centre and radius, fine cells: the crystals with
/// food left).
pub fn parts(g: &[u32], gw: usize, gh: usize, bin: usize, food: &[((f32, f32), f32)]) -> Vec<Part> {
    let (cw, ch) = (gw.div_ceil(PART_BIN), gh.div_ceil(PART_BIN));
    if cw * ch == 0 || g.len() < gw * gh {
        return Vec::new();
    }
    let mut cg = vec![0u32; cw * ch];
    for y in 0..gh {
        for x in 0..gw {
            cg[(y / PART_BIN) * cw + x / PART_BIN] += g[y * gw + x];
        }
    }
    // The coarse squares each crystal's disc and a square more covers.
    let side = (bin * PART_BIN) as f32;
    let mut fed = vec![false; cw * ch];
    for &((x, y), r) in food {
        let r = r + side;
        let (x0, x1) = (((x - r) / side).floor().max(0.0) as usize, (((x + r) / side).max(0.0) as usize).min(cw - 1));
        let (y0, y1) = (((y - r) / side).floor().max(0.0) as usize, (((y + r) / side).max(0.0) as usize).min(ch - 1));
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                fed[cy * cw + cx] = true;
            }
        }
    }
    let mut seen = vec![false; cw * ch];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for start in 0..cw * ch {
        if seen[start] || cg[start] == 0 {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut n, mut sx, mut sy, mut squares, mut on_food) = (0u64, 0.0f64, 0.0f64, 0usize, false);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % cw, i / cw);
            let c = cg[i] as u64;
            n += c;
            sx += (x as f64 + 0.5) * c as f64;
            sy += (y as f64 + 0.5) * c as f64;
            squares += 1;
            on_food |= fed[i];
            for (dx, dy) in [(-1i64, -1i64), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= cw as i64 || ny >= ch as i64 {
                    continue;
                }
                let j = ny as usize * cw + nx as usize;
                if !seen[j] && cg[j] > 0 {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        let centre = ((sx / n as f64) as f32 * side, (sy / n as f64) as f32 * side);
        out.push(Part { walkers: n as u32, centre, r: (n as f32 / std::f32::consts::PI).sqrt(), squares, fed: on_food });
    }
    out
}

/// The middles of the blocks (fine cells) down `field` (a way, `bw`
/// blocks a row) from the block at `from`, each step to the neighbour
/// nearest the goal, for `look` fine cells of walking or to the goal (as
/// `raids::down_way` walks it).
fn way_points(field: &[u32], bw: usize, from: (f32, f32), look: f32) -> Vec<(f32, f32)> {
    let bh = field.len() / bw.max(1);
    let b = RAID_BLOCK as f32;
    let at = |x: i64, y: i64| (x >= 0 && y >= 0 && (x as usize) < bw && (y as usize) < bh).then(|| field[y as usize * bw + x as usize]).filter(|&d| d != u32::MAX);
    let (mut x, mut y) = ((from.0 / b).floor() as i64, (from.1 / b).floor() as i64);
    let mut out = Vec::new();
    for _ in 0..(look / b).ceil().max(0.0) as usize {
        let Some(here) = at(x, y) else { break };
        let Some((d, nx, ny)) = (-1..=1i64).flat_map(|dy| (-1..=1i64).map(move |dx| (dx, dy))).filter(|&o| o != (0, 0)).filter_map(|(dx, dy)| at(x + dx, y + dy).map(|d| (d, x + dx, y + dy))).min_by_key(|&(d, _, _)| d) else { break };
        if d >= here {
            break;
        }
        (x, y) = (nx, ny);
        out.push(((x as f32 + 0.5) * b, (y as f32 + 0.5) * b));
    }
    out
}

/// Whether the straight line from `from` to `to` (fine cells) crosses only
/// open cells of `ground` (`w` x `h`), up to `short` fine cells before `to`.
/// **Points for `crowded_knot`'s two questions** (11-24): is one closer
/// than `r`, and how far is the nearest. A scan of squared distances, the
/// root (`hypot`, as the scan it replaced took for every point) only of
/// the nearest: `hypot` for every square and point was most of the cost
/// (planet 8, 18,456 squares: 21 ms against 150 points, cloud CPU). A
/// grid of buckets was tried first and was slower for the squad's usual
/// counts (18 points: 4.8 ms against the scan's 2.4), the squares lying
/// far from the squad. The answers are the scan's but where two points
/// tie to the last bit of rounding.
struct Near {
    xs: Vec<f32>,
    ys: Vec<f32>,
}

impl Near {
    fn new(pts: &[(f32, f32)]) -> Near {
        Near { xs: pts.iter().map(|p| p.0).collect(), ys: pts.iter().map(|p| p.1).collect() }
    }

    /// Whether a point lies closer than `r` to `p`.
    fn any_within(&self, p: (f32, f32), r: f32) -> bool {
        let r2 = r * r;
        self.xs.iter().zip(&self.ys).any(|(x, y)| {
            let (dx, dy) = (x - p.0, y - p.1);
            dx * dx + dy * dy < r2 && dx.hypot(dy) < r
        })
    }

    /// The points that can answer for any place in the box from `lo` to
    /// `hi`: of `nearest`, those whose nearest corner of it is no farther
    /// than the nearest any point's farthest corner is (the rest are
    /// farther for every place in it); of `any_within(.., r)`, those
    /// nearer it than `r`. A block of squares then asks only these.
    fn for_box(&self, lo: (f32, f32), hi: (f32, f32), r: f32) -> (Near, Near) {
        let gap = |x: f32, y: f32| ((lo.0 - x).max(x - hi.0).max(0.0), (lo.1 - y).max(y - hi.1).max(0.0));
        let span = |x: f32, y: f32| ((x - lo.0).abs().max((x - hi.0).abs()), (y - lo.1).abs().max((y - hi.1).abs()));
        let pts = || self.xs.iter().zip(&self.ys).map(|(&x, &y)| (x, y));
        let near2 = |(dx, dy): (f32, f32)| dx * dx + dy * dy;
        let cap = pts().map(|(x, y)| near2(span(x, y))).fold(f32::INFINITY, f32::min);
        let keep: Vec<(f32, f32)> = pts().filter(|&(x, y)| near2(gap(x, y)) <= cap * 1.0001 + 1e-3).collect();
        let close: Vec<(f32, f32)> = pts().filter(|&(x, y)| near2(gap(x, y)) < r * r * 1.0001 + 1e-3).collect();
        (Near::new(&keep), Near::new(&close))
    }

    /// The distance to the nearest point (infinite with none).
    fn nearest(&self, p: (f32, f32)) -> f32 {
        let mut best = (f32::INFINITY, usize::MAX);
        for (i, (x, y)) in self.xs.iter().zip(&self.ys).enumerate() {
            let (dx, dy) = (x - p.0, y - p.1);
            let d2 = dx * dx + dy * dy;
            if d2 < best.0 {
                best = (d2, i);
            }
        }
        if best.1 == usize::MAX {
            return f32::INFINITY;
        }
        (self.xs[best.1] - p.0).hypot(self.ys[best.1] - p.1)
    }
}

/// Of `squares`, the first nearest a point of `mine` it sees (`clear`),
/// as a scan of every square's line to every point gives it: squares in
/// order of their nearest point seen or not (a bound, never further than
/// the nearest seen), each one's lines walked nearest first, done once the
/// bound passes the best found (`crowded_knot`'s mortar, 11-24).
fn nearest_seen(squares: &[(f32, f32)], mine: &[(f32, f32)], near: &Near, clear: impl Fn((f32, f32), (f32, f32)) -> bool) -> Option<usize> {
    let mut order: Vec<(usize, f32)> = squares.iter().enumerate().map(|(o, &p)| (o, near.nearest(p))).filter(|c| c.1.is_finite()).collect();
    order.sort_by(|a, c| a.1.total_cmp(&c.1).then(a.0.cmp(&c.0)));
    let mut best: Option<(usize, f32)> = None;
    for (o, bound) in order {
        if best.is_some_and(|b| bound > b.1) {
            break;
        }
        let p = squares[o];
        let mut by: Vec<(f32, (f32, f32))> = mine.iter().map(|q| ((q.0 - p.0).hypot(q.1 - p.1), *q)).collect();
        by.sort_by(|a, c| a.0.total_cmp(&c.0));
        let Some(v) = by.iter().find(|(_, q)| clear(p, *q)).map(|t| t.0) else { continue };
        if best.is_none_or(|b| v < b.1 || (v == b.1 && o < b.0)) {
            best = Some((o, v));
        }
    }
    best.map(|b| b.0)
}

/// `line_clear` across a whole push's band (12-02, `Game::mortar`): the
/// middle line from `from` to `to`, and the lines parallel to it at
/// quarters of `band` to each side; a side line that starts off the ground
/// carries no walkers and counts clear.
fn band_clear(ground: &[bool], w: usize, h: usize, from: (f32, f32), to: (f32, f32), band: f32, short: f32) -> bool {
    let l = (to.0 - from.0).hypot(to.1 - from.1).max(1e-3);
    let (nx, ny) = (-(to.1 - from.1) / l, (to.0 - from.0) / l);
    let on = |q: (f32, f32)| q.0 >= 0.0 && q.1 >= 0.0 && (q.0 as usize) < w && (q.1 as usize) < h && ground[q.1 as usize * w + q.0 as usize];
    line_clear(ground, w, h, from, to, short)
        && [-1.0, -0.75, -0.5, -0.25, 0.25, 0.5, 0.75, 1.0].iter().all(|&o| {
            let (ox, oy) = (nx * o * band, ny * o * band);
            let a = (from.0 + ox, from.1 + oy);
            !on(a) || line_clear(ground, w, h, a, (to.0 + ox, to.1 + oy), short)
        })
}

fn line_clear(ground: &[bool], w: usize, h: usize, from: (f32, f32), to: (f32, f32), short: f32) -> bool {
    let l = (to.0 - from.0).hypot(to.1 - from.1);
    let n = (l - short).floor();
    if n <= 0.0 {
        return true;
    }
    let (ux, uy) = ((to.0 - from.0) / l, (to.1 - from.1) / l);
    (0..=n as usize).all(|i| {
        let (x, y) = (from.0 + ux * i as f32, from.1 + uy * i as f32);
        let (x, y) = (x.max(0.0) as usize, y.max(0.0) as usize);
        x >= w || y >= h || ground[y * w + x]
    })
}

/// The middle of the block of `field` (a way, `RAID_BLOCK` blocks, `bw` a
/// row) nearest `at` (fine cells) that the way reaches, within `r` fine
/// cells and two blocks more, and its distance there.
fn nearest_reached(field: &[u32], bw: usize, at: (f32, f32), r: f32) -> Option<((f32, f32), u32)> {
    let bh = field.len() / bw.max(1);
    let b = RAID_BLOCK as f32;
    let (fx, fy) = ((at.0 / b).floor() as i64, (at.1 / b).floor() as i64);
    let q = (r / b).ceil() as i64 + 2;
    (-q..=q)
        .flat_map(|dy| (-q..=q).map(move |dx| (dx, dy)))
        .filter_map(|(dx, dy)| {
            let (x, y) = (fx + dx, fy + dy);
            let d = (x >= 0 && y >= 0 && (x as usize) < bw && (y as usize) < bh).then(|| field[y as usize * bw + x as usize]).filter(|&d| d != u32::MAX)?;
            Some((dx * dx + dy * dy, d, x, y))
        })
        .min_by_key(|&(o, d, _, _)| (o, d))
        .map(|(_, d, x, y)| (((x as f32 + 0.5) * b, (y as f32 + 0.5) * b), d))
}

/// The point of segment `a`-`b` nearest `p` (all fine cells).
fn nearest_on(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (a.0 + dx * t, a.1 + dy * t)
}

#[cfg(test)]
mod near_tests {
    use super::{line_clear, nearest_seen, Near};
    use crate::mould::Rng;

    /// Its cost against the scan, as `crowded_knot` asks on planet 8
    /// (18,456 squares over a 1,256 x 784 map): `cargo test --release
    /// near_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn near_cost() {
        let mut rng = Rng::new(3);
        let squares: Vec<(f32, f32)> = (0..18_456).map(|_| (1256.0 * rng.f32(), 784.0 * rng.f32())).collect();
        for n in [18usize, 60, 150] {
            let pts: Vec<(f32, f32)> = (0..n).map(|_| (300.0 + 200.0 * rng.f32(), 200.0 + 200.0 * rng.f32())).collect();
            let t = std::time::Instant::now();
            let scan: f32 = squares.iter().map(|p| pts.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f32::INFINITY, f32::min) + if pts.iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) < 70.0) { 1.0 } else { 0.0 }).sum();
            let ts = t.elapsed().as_secs_f64() * 1e3;
            let t = std::time::Instant::now();
            let near = Near::new(&pts);
            let mut blocks: std::collections::HashMap<(i64, i64), (Near, Near)> = std::collections::HashMap::new();
            let fast: f32 = squares
                .iter()
                .map(|&p| {
                    let key = ((p.0 / 32.0).floor() as i64, (p.1 / 32.0).floor() as i64);
                    let (m, g) = blocks.entry(key).or_insert_with(|| {
                        let lo = (key.0 as f32 * 32.0, key.1 as f32 * 32.0);
                        let (m, _) = near.for_box(lo, (lo.0 + 32.0, lo.1 + 32.0), 0.0);
                        let (_, g) = near.for_box(lo, (lo.0 + 32.0, lo.1 + 32.0), 70.0);
                        (m, g)
                    });
                    m.nearest(p) + if g.any_within(p, 70.0) { 1.0 } else { 0.0 }
                })
                .sum();
            let tf = t.elapsed().as_secs_f64() * 1e3;
            eprintln!("{n} points: scan {ts:.2} ms, near {tf:.2} ms");
            assert_eq!(scan.to_bits(), fast.to_bits());
        }
    }

    /// **`Near` answers as the scan it replaced** (11-24): on random
    /// points, clustered and spread, the nearest distance is the scan's to
    /// the bit and `any_within` agrees at every radius; and the mortar's
    /// pick (`crowded_knot`'s nearest-first walk) is the scan's square.
    #[test]
    fn near_answers_as_the_scan_does() {
        let mut rng = Rng::new(7);
        for round in 0..40 {
            let n = rng.below(60) as usize;
            let spread = if round % 2 == 0 { 2000.0 } else { 60.0 };
            let pts: Vec<(f32, f32)> = (0..n).map(|_| (500.0 + spread * rng.f32(), 300.0 + spread * rng.f32())).collect();
            let near = Near::new(&pts);
            for _ in 0..200 {
                let p = (3000.0 * rng.f32() - 200.0, 3000.0 * rng.f32() - 200.0);
                let scan = pts.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f32::INFINITY, f32::min);
                assert_eq!(near.nearest(p).to_bits(), scan.to_bits(), "nearest at {p:?}");
                let r = 300.0 * rng.f32();
                assert_eq!(near.any_within(p, r), pts.iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) < r), "within {r} of {p:?}");
            }
        }
        // The mortar's walk against the scan, on ground with walls.
        let (w, h) = (200usize, 120usize);
        let mut ground = vec![true; w * h];
        for _ in 0..30 {
            let (x, y) = (rng.below(w as u32) as usize, rng.below(h as u32) as usize);
            for dy in 0..6 {
                for dx in 0..2 {
                    if y + dy < h && x + dx < w {
                        ground[(y + dy) * w + x + dx] = false;
                    }
                }
            }
        }
        for _ in 0..50 {
            let mine: Vec<(f32, f32)> = (0..rng.below(12) as usize).map(|_| (w as f32 * rng.f32(), h as f32 * rng.f32())).collect();
            let squares: Vec<(f32, f32)> = (0..rng.below(80) as usize).map(|_| (w as f32 * rng.f32(), h as f32 * rng.f32())).collect();
            let clear = |p: (f32, f32), q: (f32, f32)| line_clear(&ground, w, h, p, q, 4.0);
            let scan = squares.iter().enumerate().map(|(o, &p)| (o, mine.iter().filter(|q| clear(p, **q)).map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f32::INFINITY, f32::min))).filter(|s| s.1.is_finite()).min_by(|a, c| a.1.total_cmp(&c.1)).map(|s| s.0);
            assert_eq!(nearest_seen(&squares, &mine, &Near::new(&mine), clear), scan, "the mortar's square");
        }
    }
}
