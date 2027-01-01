---
title: The roguelike run
kind: design
status: open
updated: 2026-12-31
sources:
  - Reports/balance-review-2026-11-20/README.md
  - Reports/balance-review-2026-11-24/README.md
  - Reports/boss-cores-2026-11-20/README.md
  - Reports/breakaway-run-2026-11-15/README.md
  - Reports/curve-2026-11-28/README.md
  - Reports/curve-2026-12-27/README.md
  - Reports/curve-2026-12-29/README.md
  - Reports/curve-2026-12-31/README.md
  - Reports/enemy-switches-2026-11-17/README.md
  - Reports/flinch-2026-11-15/README.md
  - Reports/fruiting-2026-11-20/README.md
  - Reports/gun-order-2026-11-14.md
  - Reports/gun-range-2026-11-15.md
  - Reports/gun-range-box-2026-12-01/README.md
  - Reports/hunt-rerun-2026-11-28/README.md
  - Reports/lab-bait-trade-2026-11-24/README.md
  - Reports/lab-crystal-bait-2026-11-24/README.md
  - Reports/lab-hunt-2026-11-26/README.md
  - Reports/lab-march-counter-2026-11-24/README.md
  - Reports/lab-rescue-2026-11-24/README.md
  - Reports/lab-steering-2026-11-17/README.md
  - Reports/lab-twists-2026-11-24/README.md
  - Reports/late-threat-2026-11-20/README.md
  - Reports/lure-field-2026-11-18/README.md
  - Reports/menu-fixes-2026-11-15/README.md
  - Reports/mini-boss-2026-11-16/README.md
  - Reports/miniboss-moves-2026-12-02/README.md
  - Reports/miniboss-review-2026-11-20/README.md
  - Reports/origin-design-2026-11-18/README.md
  - Reports/origin-design-2026-11-22/README.md
  - Reports/phase1-waves-2026-12-09/README.md
  - Reports/phase3-sprawler-2026-12-10/README.md
  - Reports/phase3-trunk-2026-12-10/README.md
  - Reports/planet-curve-2026-11-21/README.md
  - Reports/planet-things-2026-11-18/README.md
  - Reports/planet2-sprawler-2026-11-18/README.md
  - Reports/playtest-2026-11-27/README.md
  - Reports/pump-economy-2026-11-15/README.md
  - Reports/recruit-training-2026-11-28/README.md
  - Reports/review-2026-11-25/README.md
  - Reports/review-2026-11-25/route-choice-brief.md
  - Reports/review-2026-11-26/README.md
  - Reports/roadmap-2026-12-10/README.md
  - Reports/roguelike-run-2026-11-14/README.md
  - Reports/run-progression-2026-11-15/README.md
  - Reports/run-progression-2026-11-15/does-to-you.md
  - Reports/shop-b-2026-11-15/README.md
  - Reports/shop-dps-2026-12-01/README.md
  - Reports/shop-take-out-2026-12-11/README.md
  - Reports/sim-use-2026-11-17/c4b-fire-shy-sprawler.md
  - Reports/sim-use-2026-11-17/s1-unit-paths.md
  - Reports/sim-use-2026-11-17/s2-far-smell.md
  - Reports/sim-use-2026-11-17/step0-scar-on-gpu.md
  - Reports/specks-2026-11-16/README.md
  - Reports/stand-2026-11-20/README.md
  - Reports/star-map-2026-11-26/README.md
  - Reports/starfall-2026-11-20/README.md
  - Reports/starfall-look-2026-11-21/README.md
  - Reports/store-mockups-2026-12-16/README.md
  - Reports/strategy-b-2026-11-26/README.md
  - Reports/strikers-2026-11-20/README.md
  - Reports/stronger-slime-2026-11-28/index.html
  - Reports/surge-2026-11-15/README.md
  - Reports/tower-defense-2026-12-01/README.md
  - Reports/trunk-fort-2026-11-18/README.md
  - Reports/trunk-hardening-2026-12-01/README.md
  - Reports/turret-dps-2026-12-12/README.md
  - Reports/whole-game-review-2026-11-15/README.md
code:
  - BossRules::for_depth
  - CASHED_SECS
  - CRYSTAL_CLEAR
  - Contract::pool
  - DropGround
  - DropGround::snap
  - FightTally
  - FruitRules
  - Game::boss_aim
  - Game::fruit_looks
  - Game::heart_site
  - Game::keep_panic_reach
  - Game::lump_taken
  - Game::train
  - Game::trainer
  - Game::wave_points
  - HEAT_WALKERS
  - HeartRules
  - LADDER
  - LURE_PULL
  - LoadoutCard
  - LureMark
  - PLANETS
  - Pip::offset
  - Playlog
  - RANGE_DEPTH
  - RECRUIT_TIME
  - REF_OPEN
  - ROCK_CLEAR
  - Rules::recruit_share
  - Rules::recruit_time
  - Run::buy_into
  - Run::carried
  - Run::choose
  - Run::curve
  - Run::found
  - Run::from_save
  - Run::gun
  - Run::level
  - Run::pay
  - Run::put_in
  - Run::range
  - Run::rules
  - Run::save_text
  - Run::settle
  - Run::shop
  - Run::shop_trial
  - SAVE_HEAD
  - STUCK_WARN
  - StandRules
  - StarRules::for_depth
  - StarRules::teach
  - StrikerRules
  - WIN_SHARE
  - WaveRules
  - WorldListener::coins
  - ammo_price
  - apply_levels
  - area_of
  - blows
  - bring
  - bring_shell
  - clock
  - crystal_levels
  - does_to_you
  - dps_after
  - drift_core
  - enemy_keys
  - fall_count
  - fort_mask
  - gun_price
  - head_start
  - level_max
  - limit
  - loadout_cards
  - par
  - raid_cores
  - range_args
  - range_box::map
  - reward
  - round_walk
  - run_args
  - run_hidden
  - run_shape
  - run_walkers
  - shells_at
  - shop_of
  - shrink_goal
  - size_roll
  - star_map
  - star_view
  - surge_food
  - surge_secs
  - tier_size
  - time_cores
  - time_fort
  - time_fruit
  - time_heart
  - time_lure_paths
  - time_starfall
  - time_waves
  - two_stars
---

# The roguelike run

## Now

A separate mode beside the campaign (Run on the start menu, or
`run=SEED`): eight planets on the way to the slime's home world, each one
map with one slime to cut to `shrink_goal` of its peak (`WIN_SHARE`, 0 since
11-18, the last walker; 1% from 11-15 18:02Z, 2% from 03:02Z, and before that 25% on
planet 1 down to 10%; each time the owner kept winning with slime left; under 3% the slime is broken and its
stragglers off food starve, `Rules::broken`), the tier climbing `LADDER` and walkers a fifth more each planet. The goal on the HUD counts it out: "counting from 1:00" and the walkers now before the peak starts counting, then the slime now against the count to reach, both as mass (a thickened walker twice, as the bar counts it; "12,630 walkers now → 126" at 1%), [report](../../Reports/menu-fixes-2026-11-15/README.md)). A
won planet pays points for a shop between planets that upgrades the squad,
unlocks and upgrades buildings and tools, and sells guns and gun cards
that get better deeper; a lost planet ends the run. The shop page is one
screen at every UI size (shop B, the owner's pick of 2026-11-15 19:37Z):
the planet's line and the points along the top, the carried gun's slots
and the bag pinned under it, a row of tabs (Cards, Guns, Squad, Buildings,
Tools) over a counter of offer rows (11-20) that pages, never scrolls,
and a pane at the right that tells the picked tile, else the planet's
briefing, with its Buy button; a click picks, Enter or the button buys
([report](../../Reports/shop-b-2026-11-15/README.md)). Until then it had
upgrades as a grid of command-card tiles with Buildings, Tools and Dev as
folders, and an armory of gun cards and bullet cards below, which scrolled
at large UI sizes (cards in the HUD's icons, in the carried gun's slots,
the bag, for sale). The
run starts with the average rifle and carries one gun (`Run::carried`,
the gun thread's `guns::Gun`); four guns (two until 2026-11-28) rolled for the coming planet are on
sale each shop, priced by `gun_price`, and the carried gun's budget and
slots hold the cards. The gun fires its slots left to right; the player
drags a card onto a slot to move it, buys a card for sale straight into a
slot, drags one onto the bag to take it out, or presses Q and E; a card
put in without a slot lands before the first bullet (`Run::put_in`)
([report](../../Reports/gun-order-2026-11-14.md)). Bullets are rolled (`Ammo::roll`, two a shop, priced by `ammo_price`); the fixed payload cards are no longer sold. Walkers scale with depth and the planet's area, then its open cells at level start (`open_scale`). The clock counts up (11-20; *Ending*, below), and on planets bigger than today's map the slime grows alone first (`head_start`: 11 to 87 s on planets 4-8), the clock starting on landing. The slime is shape C under the tier's keys (`run_shape`), from C's 25,000 walkers times the level's factor (`run_walkers`) and a per-planet roll of 0.8 to 1.25 (`size_roll`; owner 11-15 08:34Z: "It should vary and be more later on") and the tier's (`tier_size`: the Sprawler 0.6 since 11-18), C's slots grown to match, and then the planet's own engine keys (`enemy_keys`, 11-15, the slime-enemy thread): the slime lunges 1 s to 1.8 s (`surge_dash`), so deeper slime presses harder, and on every planet it sends specks off to fresh crystals, most often early (`roam` 300, a chance every 10 s, taken at `roam_share` 0.05 on planets 1-2 down to 0.02 on the core world; the owner, 11-16 04:58Z: "Remove the bronze, keep the specks ... Specks more often early game"): ordinary walkers crowded or feeding at a crystal break away and land there, about 1,000 on their way at once on planet 2, and the slime is 7-10% heavier at 5:00 than with none (planets 1 and 2, one seed each); the GTX 1070's step costs 0.05-0.07 ms more on planets 1-2 and 0.30-0.33 ms on the core world ([specks](../../Reports/specks-2026-11-16/README.md)). Until 11-16 it also thickened from 2 down to 1.3 births' energy (`thicken`) and from planet 2 condensed (`condense` 300) and broke away bronze pieces (the whole-game review's D2, owner 11-15 21:41Z; [breakaway](../../Reports/breakaway-run-2026-11-15/README.md)); both are out of the run, shape C and the start menu. On planets 1-3, whose tiers read no alarm of their own, C's flinch is on (`BigParams::flinch` 0.9): the slime backs off ground a volley keeps hitting and closes in when it stops, at no frame cost on the GTX 1070; planets 4-8 keep their tier's alarm ([flinch](../../Reports/flinch-2026-11-15/README.md)). Its surges come when it has eaten enough from its crystals (`Rules::surge_food`, set from `surge_food`: a third more than the sandbox's 150 food on planets 1-2, as much on 3-4, down to half on the core world, times the level's walkers, since a bigger slime eats more), at least 10 s apart and at most 80 s on planets 1-2, 60 s on 3-4, 50 s on 5, 40 s on 6-7 and 30 s on the core world (`surge_every`, the longest wait); the shop's clock line names the longest wait (`surge_secs`). Before food-driven surges they came on a fixed beat of half those waits; neither costs a frame on the GTX 1070 ([surge](../../Reports/surge-2026-11-15/README.md)); until 11-15 a run played the bare race slime by mistake, which shed nine tenths of itself in a minute ([report](../../Reports/roguelike-run-2026-11-14/README.md), *The run's slime is shape C*). Locked buildings and tools show
locked on the command card, except pumps, the main income since 2026-11-15: they are never locked, never drain their crystal (owner, 2026-11-15 17:14Z), and the shop no longer sells Pump power (owner, 11-28; `run::GONE`) ([report](../../Reports/pump-economy-2026-11-15/README.md)). Dev mode adds rows to jump planets, add points
and redraw cards. Each planet is the level generator's `levelgen::level(seed, depth)` for the run's seed ([planets](planets.md)). Not yet played by the
owner; nothing is balanced ([report](../../Reports/roguelike-run-2026-11-14/README.md)).

**Mini-bosses** (2026-11-16; the owner's answers 04:58Z and 05:23Z in [decisions](../decisions-game.md)): a piece of the slime clenches into one body and hunts the nearest soldier (`larder_world/bosses.rs`, the engine's `big::Lump`). It forms only where the slime crowds or where a big part is cut off from food, more often and stronger deeper (`BossRules::for_depth`: none on planet 1 since 11-18; every 110 s on planet 2 to 35 s on planet 8, the first at 60 s, one at once on 2-3). Each draws a grade that sets its size, the hits each member takes (4 to 15) and its touch (2 to 5 walkers), and squads shoot it first in reach (`Game::boss_aim`, by the next bullet's reach; a soldier with slime on it shoots that unless the boss is close). A cut-off part waits out the landing and never re-forms where one just ended; an armour blow counts no kill. On planet 3 one held 418 of its 426 walkers across the map; the weakest broke in 4 s, the strongest killed all eight soldiers ([report](../../Reports/mini-boss-2026-11-16/README.md), round 2 and its review fixes). The break-away's specks are separate. Each draws a **kind** as it forms (round 3, `BossKind`, weights 1 each among the kinds with a target; a cut-off part draws only the runners): a **hunter** lunges every 5 s (planet 3: 16.5 world units a second lunging, 9.3 between); a **wanderer** roots 15 s on each far fresh crystal and takes in the slime there (116 members to 233 to 415 over two crystals); a **sapper** presses into the nearest wall until it is holed across, goes through, then hunts; a **leech** rings a working pump just outside its rig (`BossRules::ring`, the engine's `Lump::ring`) and takes its pay (282.7 food in 55 s with the bank still), giving it all back if broken, and the rig under it is not worn. Members don't starve, step three walkers past the slime's crowd limit so a mini-boss shoulders through its own thick body (`LUMP_CROWD`), and a broken or spent one fades 1.5 s before its members go back to the slime.

Ending early, the goal's mass, the play log and the planets' pressure: below.
The gun range plays with its shop as a free armory (below).


## Loadouts in the shop

**Loadouts** (2026-11-27, after the owner's "Does the
page for creating gun and turret loadouts need to be improved?" and "You
can own multiple guns and then select which one you're using"): a row of
cards over the gun slots, one a loadout, says what each holds, who uses
it (Squads, a squad, Devices) and its cards, with a Quick build switch
on each turret loadout's card ("Build 1" to "Build 3", `Pick::QuickOf`)
and "+ New loadout" last (`LoadoutCard`, `menu::loadout_cards`); a click
shows that loadout in the slots. Every gun, turret design and device owned
sits on one Owned tab, tagged with the loadout it is in or Spare, and a
pick puts it in the loadout shown (`OWNED`). Until then the loadouts were
small buttons on the bottom bar beside Reroll and Hold, and the owned
things were spread over Guns, Buildings and Tools.

Since 2026-12-12 (the owner, 09:02Z: "They should vary more and be more likely to be good as later planets" and "Guns should also work that way") gun and turret rolls spread wider (`guns::SIGMA`, `turrets::SIGMA` about 1.6x, slot and shot spreads 0.9 and 1.3) and lean better with depth (`LUCK` 0.125 a planet, at most 1, added to every draw past planet 1; the grade that sets the price takes only a quarter of it, so a planet's prices stay where they were): at planet 9, 82% of guns beat the rifle both standing and walking in (74% before) and 50% of turret designs beat the Sentry near and far (35%) ([report](../../Reports/turret-dps-2026-12-12/README.md), *Rolls*).

## The star map

Since 2026-11-26 (the owner's pick of directions 1 and 4,
11-25 23:45Z: "each of those planet options should have clearly different
difficulties with greater rewards on the harder planets"): a run is
`PLANETS` 12 steps, the tuned eight-planet tables spread over them
(`curve_depth`). Between the landing world and the home world every step
offers two or three planets drawn from the run's seed (`route::star_map`),
joined to the next step's by crossing lanes, and the player picks one on
the Stars page before its shop (`Run::choose`; `Run::route` is saved). A
planet's pip moves the place on the curve it is read at (`Pip::offset`: Safe
-1, Fair 0, Hard +2.5 since 11-27, +1.5 before, after his step 6 Hard cost no soldier, [playtest](../../Reports/playtest-2026-11-27/README.md); `Run::curve`), so its slime, heart, raids and map size
and biome all follow; the species is the step's own (`LADDER` at the tuned
planet nearest the step), the same for every planet of a fork;
Safe has no twist, Hard always one. A win pays `reward` times 0.7, 1 or 1.5
by pip (`Run::pay`), and a Hard planet puts a rare tier-3 card in its shop.
Each planet has one or two optional contracts (`Contract::pool`, paid by
`Run::settle`) and a Heat switch (`HEAT_WALKERS`: a bigger slime and sooner
raids for half again the pay). The bot check that the pips are clearly
ordered: [report](../../Reports/star-map-2026-11-26/README.md). What
follows describes each planet as it was on eight steps; its numbers now
read at the planet's curve place.

**The rescue contract** (2026-11-28, Enemy; Direction's call 11-27 and the
owner's word 11-28 03:38Z, "The rescue is one of the optional
objectives/bonuses that we already have in the star map"): in about one run
in three (`route::RESCUE_ODDS`), one planet at step 3, the step that meets
the Trunk (`RESCUE_STEP`), carries `Contract::Rescue` beside its own
contract, and has no twist. At the first second two squads of three are dug
in on the thickest slime whose ring of eight doors lies on reachable ground
clear of crystals, deep from the larder (`larder_world/rescue.rs`): hidden
(smell 0; a heart does not lunge at a soldier it cannot smell), on Defend,
deaf to orders; found at 5:00 or when one of yours comes within 8 cells,
when they reek, join your squad at 0.3 of a soldier's pace and force the
strikers on. Both dug-outs at the larder keep the contract (twice a plain
contract's pay); a dug-out wiped loses it. The planet is won by wiping the
slime, as any other. Keys `rescue`, `rescue_hide`, `rescue_ring`,
`rescue_thick`, `rescue_wound`, `rescue_alarm`, `rescue_out`,
`rescue_sites`; the bot's hand `rescue@T`. Its dug-outs are cleared with 16
kill bursts, since one burst only wounds today's tougher slime (step 3 of
run seed 3: three dead at 0:03 with one). The owner first picked "goes on,
with a penalty" on a card for a wiped dug-out, then made the rescue a
contract, which is that. Prototype and timings:
[the Lab's report](../../Reports/lab-rescue-2026-11-24/README.md). On screen (Look, 11-28): a cream badge (`ui::RESCUE`, the squad's own cream; `stars::rescue_badge`) on the planet on the map and beside its pip on its card, whose twist row reads "Rescue"; on the planet the dug-outs' plates and squad tiles say "dug in" in that cream, not "auto", and the HUD's pill takes the squad sign ([card](../../Reports/pr-stills/rescue-card-2026-11-28.jpg), [planet](../../Reports/pr-stills/rescue-dug-in-2026-11-28.jpg)).

The Stars page (`world::start::stars`), redrawn 2026-11-27 after the owner's "The planet path selection map needs to be improved and planet text needs to be improved": the route runs across the top, a column a step with its slime named once over it, each planet's ring coloured and sized by its pip (Safe green and small, Fair blue, Hard red-orange, larger, with a halo) and filled with its biome's colour; under it the planets the route can go to stand side by side as cards (slime size against the planet just won, hits, twist, rare card, contracts, world and map size, where it leads, pay), and the heat switch sits beside Fly. The shop's planet-ahead lines are one fact each (`menu::shop_of`). Stills: [PR stills](../../Reports/pr-stills/star-map-cards-2026-11-27.jpg). Since 11-28 the cards are only as tall as the fullest one's facts (`card_need`; they were `CARD_H` whatever they held), and the Tough line shows the planet's slime levels as swatches in the world's colours (`LEVEL_INKS`, kept in step with `view.wgsl`'s `level_rgb`) with the hits from the orange to the darkest (`run::blows_at_level`) ([still](../../Reports/pr-stills/star-cards-fit-2026-11-28.jpg)).

Since 2026-11-26 the early steps climb faster (`run::early_lift`; the owner, 21:51Z: "You can increase the difficulty early but I don't think we should flatten out the later progression"): curve places under `LIFT_TO` 3.5 are bent up by `LIFT_BEND` 0.7, so steps 2 to 4 of twelve read 1.96, 2.56 and 3.07 (were 1.64, 2.27, 2.91) and step 5 on reads as before. A pip's offset applies after the lift. Raising steps 5 on as well was put off (owner asked, 22:12Z): the tables stop at planet 8, so a shift would flatten the last steps, and the bot already lost step 6 on all six seeds ([review](../../Reports/review-2026-11-26/README.md)).

**The twelve-step curve, 11-28** ([report](../../Reports/curve-2026-11-28/README.md)): the run bot played the owner's own build (`scott`, now its plan) on every step, pip and seed 1 to 3. It won 32 of 88 planets. Every arm walls on steps 7 and 8 (Sporer), 11, 12 and on Hard. Losses rise by step, and Fair costs more than Safe. Test 3 is not met yet. The walls are the bot's, since the owner wins these planets easily.

**The twelve-step curve, 12-27** ([report](../../Reports/curve-2026-12-27/README.md)): redefined as wins and the time to each loss per step and pip, with job-limit timeouts counted apart (seeds 1-4, main d91e8b30e). Safe 33 of 36, Fair 33 of 46, Hard 4 of 29. Fair dips at step 2 and walls at step 12; Hard walls from step 2.

**The twelve-step curve, 12-29** ([report](../../Reports/curve-2026-12-29/README.md)): the same measure on main 81fdcf835, with steps 4, 8, 10 and 12 on fcdc82ef7 (#1478). Safe 26 of 36, Fair 28 of 43, Hard 8 of 28. The early steps got easier: Fair step 2 won 4 of 4. Steps 7-12 got harder: against 12-27, 4 games better and 18 worse (p 0.004). Fair step 12 is still a wall. A curve on 4150ece44 (#1479) follows.

**The twelve-step curve, 12-31** ([report](../../Reports/curve-2026-12-31/README.md)): 4150ece44 with steps 7-11 on c8fc00efa, after #1481 took back the planet-2 Torch. Safe 32 of 36, Fair 37 of 43, Hard 10 of 30, which is 14 games better and 4 worse than 12-27. The late slide is gone except for Fair step 9 (the Hold); a bisect puts that on the Sleeper changes #1463 and #1467. Fair step 12 is still a wall. The sweep's games repeat exactly on GitHub.

## The run's length: two dials

Built 2026-11-24 (Direction's ask, after the owner's answer that day, 03:14Z: "It should be longer, at least 2 hours, but we can also double the number of planets. We also don't need to decide exactly now"). `run::PLANETS` is how many planets a run has; the per-planet tables in `run.rs` keep their eight values, tuned on eight planets, and a run of another length spreads its planets over the same curve (`run::curve_depth`, `on_curve`: planet 1 and the last read the first and last values, the ones between are read between the two nearest; `BossRules::for_curve` and `FIRST_PLANET` take the same place). `run::STRETCH` makes each planet longer: the raids' first time, gap and floor, the surges' longest wait, the mini-bosses' timing, and the planet's star (`par`) and far limit (`limit`) all run that many times as long. Both stand at 8 and 1, where every number is as before (`the_length_dials_change_nothing_at_eight_planets`). Past the seventh planet the ladder already picks one of the last three tiers at random. Not built: tiers that repeat stronger each lap, and longer planets' slime sizes.

## Which planet brings which threat

Since 2026-11-20 night (the owner, 23:32Z, after a planet 1 on a good map: "We don't need all these mini-bosses, strikers, etc. in planet one. We should save some thing for later planets", and the strikers "still fucked my shit up (on planet 1)"; `run::FIRST_PLANET`, `run::enemy_rules`). Every rule of `ENEMY_RULES` stays on in the game but waits for its planet, so each planet brings something new:

| Planet | Slime | New here |
|---|---|---|
| 1 | Drifter | the slime itself (surges, raids, specks, the lure, the heartbeat), starfall and raid cores; since 12-09 its biting front in place of raids |
| 2 | Sprawler | mini-bosses (`BossRules::for_depth`, since 11-18), fruiting, and the strikers at 0.6 of their share |
| 3 | Trunk | waves and the late lunge, the Pinwheel, the strikers in full |
| 4 | Swarmer | the slime's mortar and the last-stand heart |

What each of planets 1 to 3 does to you by about 2:00 (11-21, exit test 4, one clip a planet): planet 1 smells your pumps and eats them, planet 2's threads find the squad and mini-bosses form, planet 3's edge condenses into strikers ([report](../../Reports/planet-things-2026-11-21/README.md)).

Until then the strikers, waves, late lunge and last-stand heart, built for the big armies of planets 2 and up, all played from planet 1.

Fruiting moved to planet 2 on 11-21 after his play that night (05:21Z: "I just played planet 1 and their was mini-bosses. There were these events where the slime dispersed across the map and surrounded me randomly, halving the squad each time"). His log, on a build with the fruit fixes: at 8:44 a fruit burst raised the slime's mass from 14,045 to 17,936 in 3 s and 21 of his 28 soldiers died in those 3 s.

The bot's curve on that schedule (11-21, three plans, 9 maps, before the heart cap): planets 2 to 5 won 20, 21, 12 and 2 of 27. Planet 4 drops, and planet 5 is a wall that was already there before the late threats ([report](../../Reports/planet-curve-2026-11-21/README.md)). The rerun with the cap changed little, and on main through #723 (11-22) the rush plan won planet 4 on 9 of 9 and planet 5 on 8 of 9; switching the heart or the strikers off on planets 4 and 5 moved no result beyond noise, so no row moved. The lure plan still loses planet 5 (0 of 9; with strikers off its squad outlasts the clock instead of dying), and planet 5's size waits for Milestone 2.

## Fruiting

On since 2026-11-20 (the owner, 11-20 05:46Z: "once I get strong enough there is just lots of shooting through masses of uniform orange. Think outside the box"): when the squad is winning, the slime streams 8% of itself (at most 2,500 walkers) into a knot at its thickest slime out of the guns' reach (`larder_world/fruit.rs`, `FruitRules`, on every run planet by `ENEMY_RULES`). The knot is a lump (`Game::lump_taken`: bosses, marches and fruits share `big::LUMPS`) whose members take two blows, it swells to twice its first size, and it is drawn umber, darkening as it ripens (`LumpLook::Fruit`, its strength the ripeness, `Game::fruit_looks`). After 30 s it bursts and every walker in it flies out as a spore that lands as living slime where its throw ends (`World::sow`, the engine's `sow_pass`; GPU only; it homed on food until 11-21, but that scent holds the soldiers' smell, and on CI's run seed 2 a burst came down on the squad and bit 21 of 30 in 5 s); since 11-21 the throw stops short of the guns' reach and `clear` from the nearest living soldier (`Game::sow_steps`), because the whole throw, 600 fine cells, came down all over a planet 1 map and round the owner's squad (21 of 28 dead in 3 s at 8:44 of his play): the nearer the squad, the closer round the pod its walkers land; its swelling never takes past its cap in one grow; shot under 35% of its most members it breaks. It starts from 1:30 after the landing once kills over 30 s reach a fifth of the slime's mass (a trigger on a fall under its peak was tried and deleted: on planet 3 it fired against a squad of four nowhere near), and not under 8% of its peak; one at a time, 40 s apart ([report](../../Reports/fruiting-2026-11-20/README.md)).

## Tougher by planet, in levels

Since 2026-11-26 (the owner, 06:58Z: "the progression needs to be way stronger for the slime"): an ordinary walker takes `blows` blows (`run::BLOWS` in `enemy_keys`), one on planet 1 up to 4.5 on the core world (1.75 on planet 2; 3 there until 11-27, raised with bigger raids and sooner mini-bosses after his "Make it harder!", [playtest](../../Reports/playtest-2026-11-27/README.md)), a fraction being a share of walkers taking one more. The same day (08:24Z: "some toughness scaling and speed scaling is needed ... You could change slime color so their are 3-8 levels of slime ... one area on a later planet is the easier to kill orange slime and this other crystal is full of stronger more dangerous slime") the slime has levels (`larder_world/levels.rs`, `LevelRules`, `run::LEVEL_MAX`): each crystal has one, 0 on planet 1 up to 7 on the core world, the home crystal the highest and the rest rolled lower (`crystal_levels`). Slime born on a crystal takes its level and its children keep it; the slime there at the landing takes its nearest crystal's (`Engine::set_pile_levels`). Since 12-11 the levels also mix where they meet (`level_mix` 0.01, the Slime fights lane on Look's ask): each step a walker off a levelled crystal takes, with that chance, the level of the walkers on a random cell beside its own (engine.wgsl's `level_vote`), so two levels' bodies fringe into each other instead of meeting on a straight border; the run bot lost 0.85x and 0.94x as many soldiers on steps 2 and 3 (lab PR #1284; 0.03 made both steps easier, 0.6x) ([still](../../Reports/pr-stills/level-seams-2026-12-11.jpg)). A level takes `level_blows` 0.5 more blows, steps `level_speed` 6% faster and bites `level_bite` 0.3 walkers more (`LEVEL_BLOWS`, `LEVEL_SPEED`, `LEVEL_BITE`), and is drawn in its colour, gold through orange, red, crimson, wine, plum and indigo, by the mean level round each cell (view.wgsl's `level_rgb`), so where two crystals' slime meet the colour runs between them. GPU only (engine.wgsl's `tough_walker`, `GRADE_BITS`); mini-boss members keep their own armour; the planet's card names the hits and the highest level. The before and after page is [slime-levels-2026-11-26](../../Reports/slime-levels-2026-11-26/README.md).

## The hunt

Since 2026-11-28 (Enemy, the plan's step 5; the owner, 11-28 03:31Z, "trying to make the slime enemy stronger"): the slime follows the squad's trail (`larder_world/hunt.rs`, the Lab's of 11-26, engine key `hunt_pull`). Once a game second the cells the soldiers stand on are kept while warm, and the slime's field is the walking distance to the nearest with each place's age added (`hunt_lag` 4 dish cells a second, out to `hunt_reach` 80), so calm walkers that meet the path go along it to where the squad is now and stop on a cold trail; a masked soldier leaves none. Its pull rises by planet (`run::HUNT_PULL`: off on the landing world, about 10 at step 2, full 30 from step 6, the owner's card of 11-28 05:40Z, "Mild at step 2, full by step 6"). On today's slime (1.75 blows at step 2) the tongue now reaches the guns: in the Lab's rig on step 2, as main a kiting or standing squad of 15 lost 1 soldier in 12 games; with the hunt a standing squad lost soldiers on 5 of 6 seeds and a kiting one on 2 of 6 ([rerun](../../Reports/hunt-rerun-2026-11-28/README.md)). GPU only.

**The hunt comes in wide** (2026-11-28, Enemy; option A of the stronger-slime page, the owner's 08:56Z "focus on A"; `WaveRules::hunted`, `run::ENEMY_RULES`' `hunt_wave`, on from step 3 by `run::FIRST_PLANET`): once the trail has brought half a percent of the slime's mass (`near` 0.005) to the ring just past the guns' reach round the thickest knot of soldiers, that slime masses there for 20 s (`hunted_gather`) while the trail keeps feeding it, at the point it holds and at points 70 degrees either side (`flank`), the mass splitting to the nearer flank (`lead` 0.8), then comes in from all of them at once as any wave's strike. It needs no losses, standing or walking. The wave line in headless says `hunted`, the league line ends `waves=SENT/HUNTED`. On the bot with cards (step 3, seeds 2-5) it did not make the game harder; on the owner's standing-squad films (19 rifles, run seed 2 step 3) the slime came from two sides and killed no soldier ([page](../../Reports/stronger-slime-2026-11-28/index.html)). The armoured tongue (B, one more blow on the trail) was dropped on the same note: it read as today's game.

**The slime eats your dead** (2026-11-28, Enemy; the owner, 22:10Z: "Slime should consume my dead soldiers"; `Rules::bodies`, `fallen.rs`, `run::ENEMY_RULES`' `bodies`, on from planet 1): a fallen soldier is a unit that smells of food as Starfall's ore does (3 times a soldier's smell over 8 cells), so calm slime nearby streams onto it, and every walker on the body (2 soldier touch radii) eats 4 food a second times the slime's mass. A body holds 60 food: its mark shrinks to 0.3 of a soldier and its pool dries as it goes (`Game::body_left`), and it is gone when eaten. The food feeds the surge meter as a crystal's does (60 food is 60 / `Rules::charge` of a surge's food), so dead left in the slime bring its next surge sooner. Bodies are no unit the charge's paths lead to, and go last in a full frame. The headless log prints `bodies: N fallen, F food eaten off them, G eaten to nothing`. On the films (14 rifles holding at run seed 2 step 3, stepping back at 138 s) the slime ate one of the two bodies left behind in 9 s and had eaten 113 food 23 s after the step back ([page](../../Reports/eaten-dead-2026-11-28/index.html)).

## Waves

On since 2026-11-20 (the same thread as fruiting; `larder_world/waves.rs`, `WaveRules`, `run::ENEMY_RULES`' `wave`): from 1:30, when the squad's kills over 20 s reach an eighth of the slime's mass and the mass is down over those 20 s, the slime reads its losses. A field (`World::set_wave_field`, engine.wgsl's `wave_dist` in the raid region after the raid's blocks, pull 40, calm walkers only) leans it to two or three points 20 dish cells past the guns' reach round the thickest knot of soldiers, the points with the most slime near them, at least 70 degrees apart; for 12 s it masses there, then the field turns to the soldiers and a surge starts with the panic reach stretched to the masses (`Game::keep_panic_reach`), so it comes in from every point at once for 8 s. 45 s from one's end to the next. Since the review lane's note of 11-20 (the two fire on nearly the same signal, so nearly every fruit came with a wave) a wave and a fruit take turns: neither starts while the other runs. GPU only.

Tried in the lab 2026-12-09 (the thread "Find what makes slime fights fun"): waves from the slime's own fill, by the squad's smell, and massed at the guns' reach before a lunge, each in place of the raid clock; none came faster as the planet went on or hurt the squad more than the raids ([report](../../Reports/attacks-waves-2026-12-09/README.md)). The fourth round, the same front biting by the food each walker carries, did hurt, and is the Drifter's attack since (below).

## The biting front

On the Drifter (planet 1) since 2026-12-09, in place of the raid timer (`Rules::front` 60, its `run::does_to_you` row; `larder_world/front.rs`, engine.wgsl's Params "The biting front"; the owner's 12-04 ruling, behaviours from fields and local rules with no clocks, and 12-07, waves and lunges by slime type). A walker fed but unable to bud marks its cell; the marks spread and fade over 60 s into a muster field. Where it passes 0.9 its fed walkers march to a ring 10 dish cells past the nearest soldier's gun range and hold, and a call fires the rest of the ripe patch with them. Where the holders pass one a cell they lunge for the nearest soldier together for 10 s at four times their pace, through their own body, each biting as 1 + 4 x the food it carries. A wave past its most counts as a raid that met the squad, so one the guns beat drops a raid's core. Lab batch 4 (planet 1, four seeds, greedy bot, 10:00): the first wave at 2:43-3:00, then one every 145-169 s (the muster's fill time, not shortening late); 0-10 soldiers killed a game on three of four maps where the raid timer's killed none; bites 3.8x the raids'; the slime at 10:00 58% of the raid timer's, because each lunge spends its walkers. **The Sprawler's strikes**, on since 12-10 03:57Z (his card; `Rules::front` 100 in `SPRAWLER_RULES`, its tier keys in `SPRAWLER_KEYS`; engine.wgsl's Params "The Sprawler's strikes"): the Drifter's front alone never mustered on planet 2 (its one-cell threads leak a muster spread 0.1 a step faster than they fill it, and the squad clears slime about 80 cells round itself). Its threads and edges, not its packed body, now lay the muster by closeness to the nearest smelling soldier (`muster_smell` 20 out to 150 dish cells), kept on the cell (`muster_spread` 0) so a thread ripens by how long it has smelled the squad; walkers fire from 0.1 of the birth line, and strikes go in local groups (`call_keep` 0.8, `mass_go` 0.5, the mass spreading 0.1). Roadmap phase 3 lab, planet 2 x 8 maps x 5 min: bitten on 4 maps, where the raid timer bites none, 1 squad wiped, strikes of 56-1,287 walkers from 2-3 places, three maps struck at 0:25-0:29; a muster that filled in seconds struck at 0:20 and wiped 5 of 8 ([phase 3](../../Reports/phase3-sprawler-2026-12-10/README.md)). **The Trunk's amber springs together**, on since 12-10 21:32Z (his card; `Rules::front` 15 in `TRUNK_RULES`, its tier keys in `TRUNK_KEYS`; engine.wgsl's Params "The Trunk's amber springs together"): each shot a set walker's armour takes charges its cell's muster (`amber` 0.4), amber fills by itself over 15 s (`amber_self`), and a set walker springs as a striker when its cell passes the line or when the call, which runs only through the amber, reaches it with 0.3; so a charged patch springs at once, in place of each walker's 8 s hold, and the strikers count as the front's lunge. Lab, planet 3 x 8 maps x 5 min: 2-5 springs a game, mostly 2,000-3,700 walkers; the bot lost 3 maps and 69 soldiers against 5 and 107 with the 8 s hold; charged by shots alone the amber stood frozen ([phase 3, the Trunk](../../Reports/phase3-trunk-2026-12-10/README.md)). Since 12-11 the charge also spreads through the amber (`amber_spread` 0.5, with `amber` 0.1 a blow, the call joining at 0.4 and `call_keep` 0.6), so the amber you shoot heats as a body for several seconds before it springs, the Trunk's tell, which the Look lane draws on the set cells; at 0.4 a blow a patch sprang within a second of its first hits. Lab #1305, planet 3 x 16 maps x 5 min: the bot lost 115 soldiers and 2 maps against 100 and 2; with the call at 0.8 the warm amber kept springing (139 and 3); the slower charge without the spread showed only a thin haze (dead ends). **The Swarmer's waves**, on since 12-11 (the Slime fights lane, roadmap phase 3; `Rules::front` 60 in `SWARMER_RULES`, the Drifter's muster with its own keys left as they were): the run's steps 5 and 6 attack from the body in place of the raid timer; the last stand stays, and the Dozer, which shared its rules, keeps the raids (`DOZER_RULES`). Lab #1321, the run bot without its opening look-ahead, 8 maps a step x 5 min: waves on every map, about two a map of a median 3,800-3,900 walkers, the first at 1:03-1:46 and the rest from 2:31, streaming across the map at the squad; soldiers lost 20 against the raids' 25 on step 5 and 21 against 15 on step 6, no map lost; a 30 s fill lost 5 maps of 8, and holding 35 cells past sight with a x6 charge 2.4-4.7x the soldiers ([phase 3, the Swarmer](../../Reports/phase3-swarmer-2026-12-11/README.md)). Since 12-16 its holders gather far off (`hold_margin` 35 in `SWARMER_KEYS`, today's 10 elsewhere) and run in at the usual x4, its own "the call carries far": lab #1386, step 5 x 16 maps, 87 and then 33 soldiers lost against 54 and 34 (today's own 16 maps fell 88, 54 and 34 in three runs of one build), step 6 x 8 maps 42 against 40; x6 from today's margin lost 183 and 5 maps. The front's corner rule (#1329) fires on 1 Swarmer map of 16 inside five minutes and was not added. Its timed waves (`wave`, on a loss rate) are off since 12-16 as the Sleeper's are (lab #1387, steps 5-6 x 24 maps: 80 soldiers lost against 76, maps lost 2 against 1); the hunted waves and the last stand stay. **The Sleeper's waves**, on since 12-15 (the Slime fights lane; `Rules::front` 60 in `SLEEPER_RULES`, its keys in `SLEEPER_KEYS`): step 9 musters where it smells your soldiers, as the Sprawler does but gentler (`muster_smell` 10, `mass_go` 1). Lab #1380, 16 maps x 5 min: waves on every map, the first at 0:47-2:21, soldiers lost 56 against the raids' 51, maps lost 2 against 2. Since 12-28 its sleeping crust wakes by chance (`wake_chance` 0.1 in `SLEEPER_KEYS`, an engine key): the alarm wakes a sleeper with chance 0.1 a step, not at once. At once, each woken walker woke its eight neighbours the next step, so the crust woke as hard-edged squares 20-30 cells across in a second or two (the Look lane's film, step 9 seed 1); now the wake creeps over the ground with ragged edges for 10-12 s before the lunge. Lab, step 9 x 8 maps x 5 min: soldiers lost 56 against 46, maps 1 against 2; whole planets, step 9 seeds 1-6 every difficulty: Safe won 3 of 5 against 4 of 5, Fair and Hard lost on both builds, the wake lasting longer on 7 of 10. **Since 12-31 its ring and march are the default again** (`hold_margin` 10 and `muster_haste` 2; ring 0 from 12-27 and a quarter-pace march from 12-27 are off): the Engine lane's Fair 9 bisect (#1484) put seeds 2 and 3's early losses on those two. Lab 52986891366 (Fair 9 seeds 1-8 x 10 min): with both back 1 map lost against 2 (only both back kept seeds 2 and 3 alive; either alone, or ring 5 with march 1, lost one of them); whole planets (sweeps 53046489710 / 53046503157, step 9 Safe and Fair seeds 1-6): Fair lost 3 -> 2 (seed 2 alive past the 6-hour cut where main lost at 274 s; seeds 3 and 6 lost later, 660 -> 997 s and 201 -> 252 s), Safe the same 5 wins. The crust's creeping wake stays. The same front on the Sporer (steps 7-8) cost 73-97 soldiers against 41-45 at the x4 charge; **since 12-16 the Sporer musters by smell at half the charge** (`front` 60 in `SPORER_RULES`, the Sleeper's smell keys and `lunge_haste` 2 in `SPORER_KEYS`, in place of its raids): lab #1394, step 7 x 16 maps 166 soldiers lost against 134 (5 maps lost each), step 8 x 16 158 against 155 (4 against 6), waves on 29 of 32 maps; its pump hunt is by scent. **The Grudge's crawl** (`front` 60 with `lunge_haste` 2 on steps 10-11, on 12-16 to 12-23) passed the 300 s lab (lab #1392: 195 soldiers lost against 174 on 16 maps) but cost the bot on whole planets: the soft-lock sweep, steps 10-11, seeds 1-8, won 6 games with it against 13 with the raids, and all 7 games that differed went to the raids. It is off again; the Grudge raids on a timer (dead end). **The Dozer keeps its raids** (12-16, lab #1398, step 12 x 8 maps x 5 min): at half the charge the Drifter's muster lost 84 soldiers against 33 on the same 5 maps, and the smell muster 133 against 48 and 5 maps against 1; its sleeping body wakes all at once under fire, so every muster arrives whole (dead end). **Since 12-28 the Dozer has no raid clock** (`raid_every` 0 in `DOZER_RULES`): it attacks only when woken (its surge) and in its last stand. Lab 52060871406, step 12 x 7 maps x 15 min: 209 soldiers lost against 262, maps lost 0 against 1; whole planets (sweeps 52184106449 and 52184108574, step 12 Fair seeds 1-8): 4 lost and 4 still going at the runners' 6-hour cut on each build. Off on the other slimes. Experiments "Slime attacks: raid timer" (`set=front=0`) brings back the raids (and, on the Trunk, the 8 s hold). The last stand stays. **Comeback waves**, on since 12-09 20:08Z (his card; `Settings::muster_dread` 6, Experiments "Slime attacks: no comeback"): the squad's dead feed the muster, so a beaten wave comes back sooner. Roadmap phase 1 lab, 12-09 (the run bot, to each game's end): kills feeding the muster (A1, dose 6) gave about 1.5x the waves a minute on 12 fresh maps (median gap 85 s against 145; the comeback after a beaten wave sooner on 6, never later) and cost the bot 70 soldiers against 43, no more games; at dose 20 the waves come smaller and the guns take them (22); pumps drawing the waves changed little; no arm met the 'waves speed up late' line in short won games ([phase 1](../../Reports/phase1-waves-2026-12-09/README.md)). Until #1259 the front's centre was scaled twice, so a beaten wave's core fell off the map.

**The slow front**, on the Drifter (planet 1) and the Sprawler (planet 2) since 2026-12-11 (the owner, 07:28Z: the slime "still seems to get to every crystal on the map almost immediatly"; his pass line: about half the crystals untouched at 1:00 with attacks as strong; `DRIFTER_KEYS` in `run.rs`; engine.wgsl's `sense`, `fresh_near`): a walker on fresh ground steps 0.05 of the pace and on its own trail the tube's full pace (`step` 0.05, `step_by` 0.95:1, `trail_scale` 0.02), so the slime creeps out to the crystals instead of throwing threads to almost every one within 10 s. Attacking walkers (marching, lunging, surging, strikers, raid lumps) and every walker within 100 dish cells of a smelling soldier keep the tube's pace, so the fight round the squad is as before: without that the slime crawled onto the squad and soldiers lost fell from 123 to about 20. A slime on fewer crystals carries less food, and a lunge bites by the food it carries, so the Drifter also gets more food a crystal (`spring_auto` 2.5 against 1.5) and a harder bite (`lunge_bite` 5 against 4). Lab #1313, the run bot, planet 1 x 8 seeds x 300 s: crystals with slime at 0:10 25 of 78 against 46, at 1:00 42 against 48; soldiers lost 36 against 33, maps lost 1 against 0, the slime at 2:00 0.90x. The Sprawler's (`SPRAWLER_KEYS`) runs its tubes at 1.0, not its tier's 1.5, with food 2.5: at its own 1.5 the slow front was deadlier even on today's food (76 lost against 48); lab batch 6, planet 2 x 8 maps: crystals with slime at 0:10 12 of 92 against 29, soldiers lost 54 against 48, maps lost 2 against 1. Not on the Trunk (steps 3 and 4 of the run): on step 3 the squad lost 0.16-0.51x today's in three batches, as the slow front starves its amber springs, so it keeps today's pace. The Swarmer and later slimes were not tried. The Dec 1 slime spread as fast as today's ([report](../../Reports/slime-spread-2026-12-11/README.md)). Shape E's fast tubes (`fresh_near` 0) are unchanged.

## The heartbeat

On since 2026-11-20 (the same thread; `larder_world/heart.rs`, `HeartRules`, `run::ENEMY_RULES`' `heart`): every 6 s a beat runs out from the slime's heart (its home crystal, `Game::core`, while 30 walkers stand on it, else the crystal it holds with the most; since the 11-20 bug check it moves at most once a beat and stays while its crystal holds half the fullest's slime, where it had moved 33 times in the last 90 s of a planet 2 game) as a ring 80 dish cells long (engine.wgsl's `heart_beat`). As it passes, a calm walker leans away from the heart (25, in the readings' units; the lure's pull is 10) and steps up to 60% faster, then leans home between beats. Planet 1, run seed 1, greedy hand, 0:40 to 0:54: the slime covers 38% to 58% of a zoom 12 frame on a 6 s rhythm against 43% to 49% off; by 0:54 the squad had killed 1,242 against 707, each swell carrying slime into the guns ([report](../../Reports/heartbeat-2026-11-20/README.md)). GPU only.

## Condensed strikers

On since 2026-11-20 (the same thread, the owner's pick on the balance thread's card that day, "Condensed strikers + late lunge"; `larder_world/strikers.rs`, `StrikerRules`, `run::ENEMY_RULES`' `strikers`). His notes that day: once the squad is big enough "the slime cannot touch them", condensing could come back "although the visuals and mechanics of that would need to be much improved", and hardened slime "doesn't attack you. It makes it easier." So under 60% of its peak the slime's edge facing the squad condenses once a game second: each ordinary walker within the guns' reach and 30 dish cells of a soldier, by walking (the units' walking distance), tries with chance 1, scaled by the squad (none against 8 soldiers or fewer, all from 24: `few`, `full`), and in each 2 x 2 block of fine cells the first that tries takes in up to three of the rest (`strikers_most`, 1 to 15; engine.wgsl's `condense` and `condlead`). A condensed walker is one walker on the ground, but the slime's mass (`World::mass`, which the HUD, the goals, fruiting and waves read) counts what it holds too; it takes a blow for each walker it holds and one more to die, bites once more for each, and charges the nearest soldier at 3 times its pace; mass and bite stay the same. It is drawn as a bead in the slime's gold, larger by what it holds, with a slow pulse (view.wgsl's `draw_striker`), not the old bronze. Unlike the old condensing (11-14 to 11-17, [dead ends](../../Reports/dead-ends.md)), only the edge that can reach the squad condenses, and every condensed walker charges ([report](../../Reports/strikers-2026-11-20/README.md)). Retuned the same evening (first numbers 40%, 12 cells, 0.5, 1.5 and every squad): the balance thread's 36 planet 2 games found those bit an 80-soldier army no more than strikers off; on one planet 2 map the retune took the army from 80 to 65 late and its bank from 22,434 to 670, and a four-soldier squad on another won as it did with no strikers. Capped the same night: on planet 1 (CI's run bot, seed 1, 2:27) the full share condensed 4,218 walkers into 1,607 strikers in one second against 43 soldiers, and all 43 died within 8 s. Now at most about 150 strikers form a game second, or 2% of the living slime, whichever is fewer (`rate`, `rate_share`; the share a walker tries with is cut to that from the walkers the last pass counted in the band), and the run scales the share and the cap by planet: a quarter on planet 1 (about 37 strikers a second), 0.6 on planet 2 (90), all of it from planet 3 (`run::STRIKER_SHARE`, Direction's numbers). Planet 1, run seed 1, on lavapipe: uncapped, lost with all 43 soldiers; capped, won with 16 lost; strikers off, won with 11 lost. GPU only. Since 2026-11-22 (the thread "Make the run harder after full-game win") the cap grows with an army past 24 alive, up to 2.5 times at 60 or more, from planet 2 (`StrikerRules::army_most`, `run::STRIKER_ARMY`).

## The last-stand heart

On since 2026-11-20 evening (the same thread; D of the balance thread's brief, which put it after strikers and the lunge "as every planet's end, once A works"; `larder_world/stand.rs`, `StandRules`, `run::ENEMY_RULES`' `stand`). Once the slime is under 20% of its peak against a squad of 24 or more (`at`, `army`, the strikers' `full`), every walker left that is in no other lump gathers into one heart (a lump, as the mini-bosses' and the fruit's) on its heart crystal (the heartbeat's, `Game::heart_site`), leaving the crystals it held; it takes in the slime grown since every 3 s. Each member takes 4 blows and bites as two walkers (`armour`, `bite`). It attacks, as the owner's 14:16Z note asked of any tough slime: every 20 s the whole heart lunges at the nearest soldier at 3 times its pace for 10 s (`every`, `haste`, `lunge`), then draws back to its crystal. Each bout, its forming's first 10 s or a lunge, stops once it has taken a quarter of the squad's health, 20 soldiers' worth at most; a lunge then draws back and the whole slime bites no soldier for 5 s (`cap`, `cap_most`, `sated`; 2026-11-21, Direction's ask after the deep bug check found a first lunge killing 68 in under 8 s). Main's heart took 65 of 80 in one lunge on planet 2 map 1 and lost a whole run's planet 2 with all 37 dead; capped, 13 and none, and no capped bout took more than 16 ([scores](../../Reports/late-threat-2026-11-20/README.md)). Condensed strikers never join a lump, so its strikers keep charging round it. No new slime, and the planet is won as before at the last walker. It is drawn with its own look (`LumpLook::Heart`, a deep gold over a hot white-gold core), dimming as it is cut down. Cut under 15% of the most it held, or 150 s old (`last`, `life`), it breaks and is slime again, which starves off its food as a broken slime does: kept to the end, a heart cut low sat 130 s on its crystal, and one that charged to the end held 29 walkers pressed on the ground until the game's cap (lavapipe, the strat bot, planet 2). Once a planet; a smaller squad mops up as before ([report](../../Reports/stand-2026-11-20/README.md)). GPU only.

## Crystal hearts

Since 2026-11-26 (the owner, 11-26 00:08Z: "slime hearts stay, but they are not the win condition. Basically anytime a slime maintains a density of slime on a crystal for a 2 minutes a heart form. It is basically just another mini-boss/way to make it harder to capture core slime crystals."; after 11-25 23:57Z, "the Slime heart makes the game even easier"). A planet is won again at its last walker (`run::WIN_SHARE` 0). The origin's machinery below now runs as a mini-boss on any crystal (`larder_world/origin.rs`, `OriginRules::dense`, `OriginRules::after`, `Game::crystal_walkers`): once a second each charged crystal's walkers within its rim are weighed against its disc, and while they stand at 0.85 a fine cell or more (free walkers stand about one a fine cell at most) its clock runs, falling back three seconds a second when thinned. At 120 s a heart forms there, sized, armoured and fighting as the origin did, fed from that crystal. One lives at a time; another full clock waits for it. Cut under its floor it breaks, its walkers are ordinary slime again and its crystal's clock starts from nothing; nothing else happens. The run bot still sieges a heart as it did the origin (`strat.rs` `hunt`) but now has to wipe the body to win; its curve is not yet re-measured.

**Any loss holds its refill** (2026-11-29, Enemy; the owner, 07:04Z: "i was about to beat the heart on planet 1 and then it regrouped and was huge again", 07:10Z: "i think i was actively shooting it"): a heart refilled whenever it lost under 2% of its most in a second (`OriginRules::hurt`), 14 of planet 1's 700, which a small squad's steady fire at 12 blows a member did not reach, so it refilled every 2 s under fire, widest when nearly broken. `hurt` is now 0: any member lost holds its refill for `quiet` (4 s), so it refills only once the shooting stops.

**It heals over about 20 seconds** (2026-11-29, Enemy; the owner, 09:20Z: "yes. It should heal slower"): a take from its crystal had every free walker in its reach, so on a crystal the slime has packed one or two takes brought it back near full 4 to 8 s after the shooting stopped (Engine's siege, 11-22, saw 696 to 1,095 in one). A take now brings in at most a tenth of its size (`OriginRules::take_most`, `set=origin_take_most=`, 0 no cap), so at a take every 2 s a heart cut to its floor is full again about 20 s after the last shot.

## The origin

Until 2026-11-26, when the owner made the heart a mini-boss (above), this was the win. Built 2026-11-22 on a branch that lands once the owner calls Milestone 1 done (his card that day, "Build now, land after M1"; Direction's go with its three questions settled: a die-back of about ten seconds, draining its crystal stops its regrowth, the last walker still wins as a fallback; `larder_world/origin.rs`, `OriginRules`, `run::ENEMY_RULES`' `origin`, `run::ORIGIN_SIZE`; [design](../../Reports/origin-design-2026-11-22/README.md)). The owner's idea of 11-16: a boss at the slime's start crystal you kill to win. It is the last-stand heart from the landing: a lump of armoured walkers (4 blows, bites as two) held round the start crystal (`Game::core`), drawn with the heart's look. Every 2 s it takes in the free walkers round its crystal, its reach widening half a dish cell at a time until it holds its planet's size (400, 600, 900 on planets 1-3), up to twice that, but only while its crystal has charge: draining or pumping the crystal stops it regrowing (the GPU test: 77 members fed against 1 on a drained crystal at 14 s). It lunges at soldiers within 30 dish cells of its crystal's rim (the heart's bout and cap), and when it loses 2% of its most in a second it calls the body home (a raid on the soldier nearest it, at most every 20 s). Cut under a tenth of its most (or 50) it breaks: births stop, the slime stops eating (the engine's `no_eat`, word 929 bit 2) and its upkeep goes up 40 times, so it dies back where it stands (planet 1: 13,119 to 4,466 in the first 6 s), and after 10 s the planet is won (`End::MouldWiped`), or at the last walker. Late in a planet against an army the last stand gathers into it instead of forming a second heart. Measured on run seed 1 (lavapipe), an army on attack-move to the origin (headless `hand=origin`, `set=start_bank=`): 44 soldiers won planet 1 at 1:23 and planet 2 at 1:12, where with the origin off the same rush had not won by 8:00 (24,578 and 10,690 walkers left); 9 soldiers were wiped on both; on planet 3 neither army reached the origin by 8:00. Tuned the same morning, as Direction asked that a straight rush cost losses and minutes: its own armour 12 and bite 2 (the last stand's 4 and 1), lunges every 12 s of 8 s taking up to 40% of the squad's health (`OriginRules::armour`, `bite`, `every`, `lunge`, `cap`), sizes 800, 1,200, 1,800 on planets 1-3 regrowing to half as much again (the first 400, 600, 900 took about 900-1,900 at their first wide takes, over the most they could regrow to, so a struck origin never regrew). Then: 44 soldiers won planet 1 at 2:13 and 24 at 2:42, none lost (planet 1's slime bites softly); on planet 2, 44 were wiped at 1:50 and 24 at 1:56 (it regrew from 260 to 489 and called the body home 4 times). A second pass the same morning (44 soldiers): planet 2 at 700 won at 2:05 with 34 lost (24 soldiers were wiped), at 600 at 1:45 with 10 lost, at 800 wiped; planet 1 lost no soldier whatever was tried (bite 3, armour 15, a lunge reach of 4 or 6 radii, `origin_lunge_leash`, or the flinch off), because 44 guns cut a lunge down before it touches them. So the sizes are now 1,200, 700, 1,800 on planets 1-3: planet 1 holds 44 soldiers 2:54, planet 2 costs real losses. With the army a player has when rushing planet 1 (Direction's measure): the starting squad of 9 (4 and the 2,000 bank's 5) was wiped at 4:35 with the origin still at 1,469 of 1,492 at 2:00; the starting squad and about one early harvest, 16 (the run bot had 16 at 1:00), was wiped at 4:52, the origin at 1,211 of 1,394 at 2:00 (neither buys more as it goes; at 1,200, seed 1). Then Engine's siege (the run bot aimed at the origin, planet 2, run seed 1) lost at 11:29 with 52 rifles: the origin refilled from its charged crystal, and late on from the whole map, as fast as they cut it, holding 1,900 to 2,200. So it regrows only after 4 s with no loss of 2% of the most it held in a second (`OriginRules::quiet`, `hurt`): a sustained fight wears it down, a strike and a pull-back lets it refill. The rush on planet 2 after that: 48 soldiers won at 1:39 with 10 lost, 52 at 1:36 with 7 lost (at 10 s and 0.5%, 48 won at 1:16 with none lost). Then, with Squad's near-first rule (a soldier shoots slime 5 cells off before an origin 20 off), Engine's siege on planet 1 (seeds 1 to 3) wore the origin down only 50 to 70 a minute and never broke it in 12 min, so Direction picked smaller origins (11-22): 700, 700, 1,000 on planets 1-3 (planet 2 later 500, below), for a siege won in under 10 min. On seed 2 it then formed at 1,120 against 700 (a take on a packed crystal overshoots), so it regrows only to about its size now (`OriginRules::most` 1, was 1.5), and each take reaches only the share of its reach its shortfall asks (seed 3 had gone 696 to 1,095 in one take at 6:15, the packed slime holding about 1.6 walkers a fine cell). Engine's siege on planet 1 then won seed 1 at 4:23 (11 lost), seed 2 at 4:42 (none) and seed 3 at 7:57 (7), the origin holding 650 to 760; planet 3 won seeds 1-3 at 4:00, 4:37 and 9:14; planet 2 wiped seeds 2 and 3 at 700 (and seed 3 at 600; both won with the origin off), so planet 2 is 500, won on seeds 1-3 at 5:49, 5:16 and 5:42 (0, 8 and 7 lost). The rush is D7, the owner's. The run bot's siege (`strat.rs` `hunt`) does not aim at the origin; Engine and tools will make it, once this lands.

Planets 4 to 8 (11-24, Direction's first numbers): 1,200, 1,500, 1,800, 2,100 and 2,400, half the first 2,400 to 4,800. Engine's siege (the run bot round the origin, Scott's three maps, GTX 1070, 720 s) won 10 of 15 at half against 6 of 15 at the first sizes; planet 4 won all three at 1,200 and lost all three at 2,400. On planet 7 (and planet 8 once) the origin had swallowed the body: from planet 4 the late last stand gathers into the origin, and it took every free walker on the map at once (79,940 and 66,426 members against 4,200). It now gathers only until it holds twice its size (`OriginRules::gather_most`). Later the same day planets 5, 6 and 8 went half as much again, to 2,250, 2,700 and 3,600 (Direction: a late win should cost more than an early one; Engine's batch s, the run bot with `storm` 0.5 on six maps, 720 s): planet 5 won 3 of 6 against 4 (a wash), planet 6 5 of 6 both ways but slower (map A 5:53 to 8:00, seed 3 4:24 to 9:50), planet 8 6 of 6 both ways in 5:07 to 7:05, the size not visible there. Planet 7 stays 2,100 with the cap at 2: the siege won 3 of 6 there, and a cap of 1.25 sizes won none. The first cap (a disc widening 3 dish cells a take, cut to its shortfall) still overshot on Engine's planet 7 rerun, 13,699 on map C, as a disc that reaches a packed body takes all of it. So the gather now takes the smallest disc round its crystal holding that many walkers, and the engine admits only as many joiners as the room left (`World::grow_lump_most`, a count in the dense header each joiner takes one from; the GPU test: an origin of 134 gathered to exactly 300 of 300 in a slime of 3,103). Since the same evening no mini-boss forms or regroups on the heart (`Game::on_heart`, as none forms on a march or a fruit): on planet 7 map C a crowd wanderer formed on the packed origin at 58 s and took 954 of its 1,575 members (lavapipe), and on the GTX 1070 enough to break it at 59 s with no shot fired. A guard in the engine (no forming lump takes another's members) was tried first and dropped, as it also stopped a mortar taking back its thrown members.

The heart by planet (D7, the owner's card of 11-24 14:52Z, "Tougher heart by planet": a snipe works early and costs more later; the siege still wins under 12 minutes). The measure is the smallest squad that breaks the heart: Engine's `hand=origin2`, which closes in on the origin as the siege does, with banks of 1,600, 4,800 and 11,200 (squads of about 8, 16 and 32), run seeds 1-3, GTX 1070. At armour 12 everywhere it broke to 16 on planets 2 and 4, to 32 on planets 3, 6 and 7, and to 32 once in three on planet 8. Planet 5 broke to 8 until #830, because a shot burst its Sporer heart into spores that dropped out of its count; with that fixed no squad of 32 broke it, and the siege won 2 of 6. So planet 4's heart takes 15 blows a member (`run::ORIGIN_ARMOUR`): it breaks only to 32 (0, 0 and 3 of 3), and the siege (storm 0.5 and from 8:00, six maps, 720 s) won 5 of 6 against 4, the heart falling 50 to 77 s later on three of the four maps both won. Planet 5 stays at 12 (15 made its siege 1 of 6); its size is being measured back down from 2,250.

## A cornered slime lunges

On since 2026-11-20 (the balance thread, the other half of the owner's pick that day; `Rules::late_at`, `late_margin`, `late_haste`, `Game::keep_panic_reach`, `run::ENEMY_RULES`' `late_at` 0.4). Once the slime falls under 40% of its peak, for the rest of the planet its charges reach 25 dish cells past the guns and its surges lunge at 3x, the Swarmer's numbers, the one rule in his 19 logs that took a big army apart (32 soldiers in 30 s on his 11-19 planet 4). On the Swarmer it changes nothing. Measured with the strikers on the strategy league, by soldiers the slime bites to death in a game's last quarter (the league now counts bites apart from fire and blasts): neither made the slime bite the bot's 80-soldier army more, on planet 2 (36 games) or planet 3 (27 games, where 92% of the bot's dead burned in its own fire) ([report](../../Reports/late-threat-2026-11-20/README.md)). On as the owner's pick, its line saying so. The strikers' retune that evening (#566: from 60% of peak, a wider band, scaled by soldiers alive) is the first setting that bites the big army: on planet 2 the slime bit 28 to 37 soldiers late where the army reached 80, and four-soldier squads won again (one game a map on lavapipe); on planet 3 it won 8 of 9 against 9 of 9, one map stalling with 80 soldiers and the slime at 15 to 20% of its peak; the last-stand heart (#580) added 15 to 20 late bites on two of planet 2's big-army maps and none on the third ([report](../../Reports/late-threat-2026-11-20/README.md)). **Only the squad's cut corners it** (since 12-30, `Rules::late_cut` 1): the share is max(size / peak, 1 - killed / peak), as the cornered front's, so a slime that shrinks on its own is not cornered. The Sporer spends most of its body on fruit and spores in its first half-minute (step 8 seed 4: 71,000 walkers at 0:10, 23,000 at 0:30) and was cornered from then on. Whole planets (sweeps 52637555468 / 52637559068, Fair steps 1-4, 7, 8, seeds 1-6): steps 1-4 the same games; step 7 won 3 -> 2, step 8 2 -> 3; the lost games lasted longer on 6 of 7 pairs.

## Starfall and boss cores

On since 2026-11-20 (the owner's pick, 19:06Z: "I like starfall with boss cores. The amount of star fall should have a minimum but can sometimes happen a lot. Random selection from distribution as normal"; the options and why the first round was dropped are in the [doc](https://claude.ai/artifact/XHLmAP2RFnSAHba6orJLjW); [page](../../Reports/starfall-2026-11-20/README.md)). A planet pays shop points on top of `reward` from what the squad picks up on it (`larder_world/starfall.rs`, `StarRules::for_depth`, set by `Run::rules`; `Run::found` adds them before `won`). **Starfall:** at least 3 falls a planet, then each more with chance 0.55, at most 12 (`fall_count`: 3 or 4 on about two planets in three, 7 or more on about one in ten), at times drawn between 0:50 and 10:00 after the landing, or half the planet's par if sooner (4:00 on planet 1, 5:00 on planets 2 and 3; `par_share`, `set=star_par`; Direction 11-20, as a 4-minute planet saw one fall of its three or four), 25 s apart at least. A fall lands 14 to 60 dish cells from the nearest soldier, by slime where the grid shows some; its shadow shows for 10 s, then it lands as a blast (kill radius 4, a 20 s crater over 6, 60 health off a soldier under it). Since 2026-11-24 its crater lights no plants (`Burst::unlit`; Direction, after the balance review's planet 3 replay found star craters were what set the jungle burning in games with no fire card: a reward shouldn't burn the squad that goes to pick it up). The ore is 2.5 dish cells across, worth 30 + 10 per planet, and lasts 60 s: each soldier within 2 cells of its rim drains 2.5 points a second (times the planet's harvest, so Quick hands drains faster), each walker on it eats 1 point times the slime's mass a second, and once the slime has eaten half of one its next surge is fed (`surge_meter`). It smells three times a soldier and is a lure (`LureMark`) for its life, so the GPU slime streams to it; the lure goes when the ore or core does (drained, eaten or cooled; until the 11-20 bug check a drained ore's lure stayed its whole minute, drawing the slime to where the squad had stood). **Boss cores:** a mini-boss broken (`BossEnd::Broken`) drops a core worth 40 + 40 x its grade, a fruit shot down (`FruitEnd::Broken`) one worth 40; it lasts 15 s and walkers on it soak it back. Nothing more is drawn once a planet starts, so waiting earns nothing (the owner's 13:49Z objection to paying for crystals held). Since the starfall the base pay (`reward`) is 175 + 25 a planet plus 50 a star, not 150 + 50 a planet (Direction, 11-20): planet 1 still pays the 200 its buys are priced on, and the growth with depth comes from the drops; both are retuned after play. The bots do not go for drops yet.

**Cores the slime takes back** (2026-11-20, `larder_world/cores.rs`, the helper thread beside Starfall, the design's "walkers stream back to it, and if they get there first the boss re-forms"): a core **runs home**: from where it dropped it slides `core_drift` (8 dish cells a second) to the nearest thick slime within `core_drift_r` (60), because a boss breaks where the guns reach and a core left there was free money (first films: 0 to 4 walkers lived to reach one). It smells as ore does and is a lure where it goes, so the slime leans back in and the squad must reach into the slime for it. Once walkers have eaten `StarRules::core_reform` (0.5) of a mini-boss's core, and more than the squad took, the boss forms again on it (`BossCause::Core`) with its old kind and grade, of the walkers there (its own fading lump taken back), and carries what the core had left: broken again, it drops only that. **A beaten raid drops a core:** a march shot apart on its way, or one that met the squad and lost `raid_beat` (0.5) of its members within `raid_window` (20 s) to the shots' kills within its fight's reach (`MarchEnd::reach`: its body and the squad's gun reach where it met them; until 11-21 any kill on the map counted, and on 9 bot games on planets 1 to 3, 4 of 19 raids dropped a core, 3 of 19 after), drops one worth 40 + 40 x its members over `raid_full` (400, to 1) where it was (`Raids::ends`, `MarchEnd`); it does not re-form, and walkers who eat half of it feed the next surge. **The pot:** fresh cores hold at most `core_pot` (120 + 40 per planet) in all on a planet, so more bosses and raids from waiting pay nothing more. Six games on planets 2 and 3 ([report](../../Reports/boss-cores-2026-11-20/README.md)): 3 cores and none re-formed with the core left where the boss broke, 6 and 1 once it runs home. Walkers eat a core at `core_eat` (0.3 a second times the slime's mass, ore's is 1), because at ore's rate a wanderer re-formed 3 s after it broke. Set keys `core_eat`, `core_reform`, `core_pot`, `core_drift`, `core_drift_r`, `core_raid_beat`, `core_raid_window`, `core_raid_full`.

**Collecting** (2026-11-21, the same helper thread; the coordinator's ask after the owner's 11-20 23:17Z play, "it isn't clear how to collect the miniboss hearts"): a ring at the soldiers' reach marks where to stand, bright while soldiers are in it, with the drop's points over a gold bar of what they have taken (11-20, #602). **The look** (2026-11-21, an artist's pass the owner asked for; one mark shape, `Marks::star`, painted and lit in `view.wgsl`'s `star_at`): a fall is a soft shadow growing under a dashed red warning ring at the kill radius, ticks closing onto it, and a meteor whose white-hot head and cooling trail come down from the upper right; it lands with a flash, a ring of light out to the kill radius, sparks and a small camera shake. Ore is a cut lump of dark rock with molten cracks that cool from white gold to ember red with its life, gold flecks glinting; a core is a cut crimson gem whose heart beats faster as its life runs out, cracking in its last third, and it breaks out of its boss with a burst. The ring to stand in is a dial that fills gold clockwise with what the squad took and dark from the other side with what the slime ate (in place of the bar), gold motes stream from the drop to each soldier draining it, and an emptied drop bursts gold under its "+N", which since the owner's 05:38Z play ("starfall +xxx animation needs to be bigger and better") punches in at twice the size, white-hot, leaps clear of the squad, turns to an outlined gold stamp and rises over 2.2 s (`CASHED_SECS`) as a spray of coins skids out ([look](../../Reports/starfall-look-2026-11-21/README.md)). While soldiers take, a coin ticks every 0.15 s (`AlertKind::Coin`, `WorldListener::coins`), its note climbing two octaves of a pentatonic scale with the share taken, so a drain is heard as a run up the scale. When the squad empties a drop (`Starfall::cashed`, `Cashed`), it rings a quick high arpeggio (`AlertKind::Cashed`, on to the octave for a core), the drop vanishes at once rather than at the next second's tidy, and its "+N" rises in gold and fades over 1.6 s (`CASHED_SECS`). The HUD's resource row shows the shop points found on the planet, with "+N" beside them while they come in; before, they showed only on the end screen. **What pickups pay** (2026-11-21, after the planet pacing): on planet 1, six games with the strategy bot chasing drops, the squad took 36 points and the slime ate 851, so the planet's money is its win (`reward(1, 2)`, 250); on planets 2 and 3 the league's bots took 19 and 48 a win against `reward` 279 and 286 ([report](../../Reports/boss-cores-2026-11-20/README.md)). **The teaching fall** (Direction, 2026-11-21, from that count): on planet 1 the first fall's shadow shows at 0:50 and it lands at 1:00 on open ground 14 to 30 dish cells from the nearest soldier and, since 11-24, no more than 10 above or below it, beside the squad rather than under the bottom bar (the polish review's finding 13; `teach_dy`, set key `star_teach_dy`), where the fewest walkers are (`StarRules::teach` 50, `teach_far` 30; set keys `star_teach`, `star_teach_far`); the landing's flash and the "+N" burst are gold and half the earlier bloom (11-24); planet 1's other falls and every other planet's keep the window and land by slime. Run 1, a held squad: it landed about 40 units off on bare ground.

**Where drops lie, and picking up** (2026-11-22, the owner's play: Starfall and mini-boss cores "can both fall or move ... on top of crystals or rock/walls and become inaccessible"; a gem's pickup needs "visible animation ... with progress", the old text "way too small"; and a first-time note): a fall, a core and a core's slide home lie only where a soldier can stand and walk to from where the squad is now, clear of every crystal by 1.5 dish cells past the drop's own radius and with a dish cell of open ground past its rim (`DropGround`: the walking grid flooded from the live soldiers, built once per fall or core and never per frame (one flood over the planet's cells, as a walking map is; not timed on the GTX 1070); `CRYSTAL_CLEAR`, `ROCK_CLEAR`). Before, only the middle cell had to be open agar, which a crystal is, and falls aimed for thick slime, which sits on crystals; a core dropped at its boss's centre (over rock, or the crystal it wrapped) and slid to the thickest slime. A core that drops on bad ground is put on the nearest good ground (`DropGround::snap`), and it slides home only along a clear straight line. While soldiers drain one, gold rings pulse out from it to the dial, and a gold progress bar and a climbing "+N" sit over it after the soldiers, at the HUD's scale (`Hud::scale`, 2.5 on the owner's 4K screen); the waiting worth is 2.4 font pixels a pixel at that scale, not 1.8. Under the dial a clock counts down to when it is gone ("0:42"), red in its last 10 s and blinking in its last 5 (the owner, 11-22: "make sure the count down to the gem/starfall disappearing is also clear"). The first drop of a run (a session outside one) hangs a small panel under it, "Starfall: stand a squad on it to collect shop points" (a core's names the core), until the squad takes a point or for 30 game seconds (`StarHint`, the window's).

## Mini-bosses since the review of 11-20

The owner (11-20 05:41Z) asked for the mini-bosses to be analysed against his play and improved ([review](../../Reports/miniboss-review-2026-11-20/README.md)). On his own maps to 5:00, 3 of 17 reached the squad, none reached its errand, and 9 stood 10 s or more pressed on rock or wedged in packed slime. Now a boss forms at the crowded knot nearest the player but never inside a soldier's guns (`BossRules::near` 40 dish cells), walks round rock, walls and deep water down a walking field aimed at the farthest point it can see (`Game::boss_steer`), re-forms on its front after 6 s stuck (`Game::boss_stall`), a leech's or sapper's walk has its own 90 s clock (`BossRules::trip`), a wanderer hops to fresh crystals nearer the player, and a raid's march grows its lump from free walkers so it never takes a boss's members. After: 7 of 18 reached the squad and 40 s stood still against 258; errands are still too far to reach in 5:00. So (Direction, 11-20) the kind is drawn first and a crowd's leech or sapper forms at the crowded knot nearest its pump or wall: in the same games one sapper reached its wall, and 2 of 3 leeches met the squad guarding the pumps.

**A hit bites into a mini-boss** (2026-11-21, Direction's job from the Look lane's exit test 2; `boss_flinch` 0.5 in `run::enemy_keys`, GPU only): a member a shot hurts and leaves standing on a fresh crater runs down the crater's slope out of the hole at 1.5 times its pace for the first half of the crater, about 1 s, while `crater_shut` keeps the hole empty; then the leash and the pull close it. Race world: 51 members left in a hit's hole against 103 standing, none lost to it; a wanderer of 87 at point blank lived 2 s against 1 s. Flinching for the whole crater blew it into specks that never regrouped. Only a shot's crater counts: in a blast's 20 s crater members flinched for 19 s until the review lane's catch the same evening. A fringe of longer-leashed members and a looser rooted hold, tried for the wanderer's flat look, changed nothing on screen and were dropped ([report](../../Reports/boss-flinch-2026-11-21/README.md)).

The Mortar (the owner's pick of his doc's two proposals, 11-20 13:21Z, "Mortar first"): a fifth kind, from planet 4 on (`BossRules::for_depth`), moss with an acid core. It forms at the crowded knot nearest a player thing it can see along a clear line, never walks, and every 5 s (`lob_every`) throws the ring at its body's edge at the nearest player thing just past the guns (`lob` 30 dish cells past the longest gun's reach and the panic margin) as one `squad::Burst` pushed one way (`Game::mortar`); the thrown walkers land as ordinary slime and the rest re-form on its spot. Rock, deep water or a wall in the line stops it: walls are the answer. With nothing in reach along a clear line it walks toward your nearest thing on its trip's clock until it has a shot (one formed out of reach sat 90 s without a throw). It throws its own body away, about seven throws for one of 249; on the owner's three planet 4 maps with every boss a mortar, 7 threw 48 times by 5:00. Since the same change a fruit grows its lump instead of forming it, so it no longer swallows a mini-boss beside it (3 of 14 had been). Since 11-20 evening a throw lands as a **shell**: the body's outer part (past the radius that holds 60% of it) flung as its own lump with the mortar's bite, its look and the armour of half its grade, for 8 s (`shell_life`), then ordinary slime; on the three maps 15 shells landed a median 10 units from their target, 14 with soldiers by them. **Late in a planet** (the slime under 60% of its peak, `BossRules::late`), every new mini-boss is drawn from the top grades (`late_grade` 0.8 up), so the last are the strongest; 2 of 24 on the owner's nine maps to 7:00 ([report](../../Reports/miniboss-review-2026-11-20/README.md)). Neither full grade nor a body sized to the army (tried, not kept) holds off 50 or more soldiers: such bosses lived 1 to 3 s after contact; options for meeting a big army other than walking into its guns are in the report. Direction picked two (11-20): late in a planet, a big squad (scaled from 8 soldiers to 24, as the strikers) draws the Mortar far more often, from planet 2; and from 24 soldiers a late hunter or pinwheel goes round the squad to a building or pump its guns do not reach, else to its far side. With every boss late on the owner's maps, soldiers fallen to bosses against 30 or more rose from 6 to 20.

The Pinwheel (the owner's second pick, 11-20): a sixth kind, from planet 3 on, a runner that hunts like the hunter in deep cobalt with a sky-blue core. Within 90 world units of its prey (`spin_near`) its body unfurls into three curved arms that turn round it (`Lump::spin`, the engine's: each member leans toward the nearest of three turning spokes); farther off it walks compact, since turning all the way halved its pace. On the owner's planet 3 and 4 maps with every boss a pinwheel it reached the squad 8 times of 21 ([report](../../Reports/miniboss-review-2026-11-20/README.md)).

**Stronger and smarter by planet** (2026-11-26, the owner: "more stronger scarier smarter better progress ion scaled mini bosses. I think this is important"). A member can count only 15 blows, so the strength past that is a **ward**: a share of the blows that land glances off uncounted (`BossRules::ward_lo`/`ward_hi` by grade, 0 to 25% on planet 2 up to 30 to 65% on planet 8; packed in `Lump::armour` bits 8-15, engine.wgsl's `armoured`, GPU only). A hunter or pinwheel **stalks the lone soldier**: its prey scores its distance plus `stalk` x 8 dish cells for each other soldier within the guns' reach of it (`Game::boss_prey`; 0.4 on planet 2, full from planet 5), so it goes for the builder or the guard at a pump instead of the nearest gun in the blob, and keeps its prey while that scores within a fifth of the best. Shot under half its first members it **falls back to feed** (`BossPhase::Back`, `Game::back_point`): it runs a third faster into its own thick slime past the guns, takes in the slime round it (no more than it lost, an eighth of its first members a second), and hunts again at nine tenths or after 10 s; once on planets 2 to 4, twice from 5 (`backs`). It takes its walkers from the slime, so it makes no new slime.

## Mini-boss moves (2026-12-02)

Since the owner's pick of the behaviour doc: none of 90 in his logs from 11-26 bit a soldier), they form at the slime's front (`BossRules::front` 30: a knot's weight falls as 1 / (1 + (d / 30)^4), d in dish cells past the guns of his nearest thing, and the crowd it needs falls to half there), a runner's walk to its fight counts on its `trip` clock and not its `life`, a stuck one regroups after 3 s (`STALL_FRONT`), and the hunter is the **Pouncer**: within `stage` 20 dish cells past the guns of its prey, on a clear line, it crouches 1.5 s (`BossPhase::Crouch`, the tell) and then its whole body is thrown at the spot the prey stood on (`BossPhase::Leap`, `squad::Burst::push` at `pounce_fling` 1.5, about 0.8 s in the air), every 8 s (`pounce_every`). On planet 2 (run 1795119328, hand greedy) one formed 112 units off and pounced 49 units at 0:30, against 293 and no contact as the median in his logs. The sapper is the **Burrower** (`BossRules::burrow` 3): with more than 20 dish cells to go to its wall (or its prey, with nothing built) it dives, re-forming as a seed of `burrow_hold` 15% of itself at its leading edge and letting the rest go as ordinary slime; the seed runs at 3 times its pace and is never judged broken while down; within `burrow_near` 8 dish cells of its goal, past its full body's edge, or after 10 s, it rises, taking in the slime round it back up to the size it dived at (on planet 2: 1,245 to a seed of 209, 15 units a second against the walker's 10, rose at 570 where the slime was thin). Sliding its membership through the slime without moving walkers was tried first and dropped ([dead end](../../Reports/dead-ends.md)). The view reads each move from `lump_looks` bits 9-15 (`Game::move_bits`: 1 a pouncer's crouch or a burrower's first second up, 2 a pouncer in the air, 3 a burrower down). The pinwheel is the **Roller** (`roll_every` 8): within `stage` past the guns on a clear line it winds up 2 s where it stands, arms turning (`BossPhase::Wind`, move 1), then rolls with its arms still at 3 times its pace (`roll_haste`) through the spot its prey stood on and 20 dish cells on, for up to 2.5 s (`BossPhase::Roll`, move 2; on planet 2 about 11 units a second against 3 to 4 turning). The mortar leads a walking soldier (`mortar_lead` 1: its walk over the last second carried on for the shell's flight, cut back to a clear line in reach) and shows move 1 for the second before each throw (`MORTAR_TELL`). A burrower's seed re-forms round its centre each second down, keeping it a knot, and rests 10 s after rising (`BURROW_REST`). The leech is the **Siphon** (`siphon` 30): within its body and 30 dish cells of its pump on a clear line it stops and throws a tendril, the outer quarter of itself flung down the line in four bands, as a lump of its own that rings the pump; while 6 or more of its walkers hold round the pump (`siphon_hold`) the pump's pay goes into the leech (`Game::leech_on`); shot under that it is cut and throws again 6 s later (`siphon_rest`); with no lump free it walks and sits on the pump as before. The wanderer is the **Herald** (`herald_every` 6): with a soldier within 60 dish cells, the ordinary slime within 25 dish cells of the point halfway from its edge to that soldier (taken round the herald itself, a surge's middle stayed 157 units off and never reached the squad), up to a third of its own members (`herald_take` 0.35), surges at that soldier for 4 s as a lump of its own in the herald's colour, at twice its pace and with its bite, then is let go; the herald walks on to its crystal (move 2 for the first second after a pulse). All six of the owner's roster are built. A boss's pull is 300 since the same day (from 30): it is added to each member's smell readings, and in thick slime the trail and food smell drowned 30, so a boss crawled about a unit a second, as in the owner's logs; at 300 a leech that stood 15 s 85 units off its pump on planet 1 went 12 units a second and drained it, and a planet 2 hunter closed 16 units a second. An adversarial review of them (12-02, the owner's ask) changed: a pouncer is not judged broken or sent back to feed while crouched or in the air (its thrown walkers are not counted till they land); a burrower's seed is soft while down (armour 0, since its knot re-forms each second and forming heals blows), dives at its members now (not its first count), never re-forms where it would take a march's, fruit's, the heart's or another boss's walkers (`Game::lump_clash`), and is not regrouped while down (`Game::hold_still`); a siphon is not regrouped while it drains, lets its tendril go once its pump is no longer its goal or after 20 s (`SIPHON_MOST`), counts its hold on the pump as `leech_on` does, clenches the tendril, and walks closer during its rest; the herald tells for a second (move 1) before each surge; a mortar's first throw after sitting comes after its tell; a roll's overshoot stops short of rock; a lead stays on the map; and a throw's ring starts 1.5 dish cells past its members (`MEMBER_EDGE`), so no member is flung. Since the look thread's films the same day, a mortar throws only when its whole band is clear, not only its middle line (lines across twice its body plus `shell`; the sides of a throw from the mouth of a rock ring had struck the rock and flown off at random, its shell a median 98 to 120 units from its target; now 16), and a burrower's buried seed re-forms as far as five packed radii of the seed it dived with, not twice its present body (on a race it dwindled 95, 82, 25, 0; now held 73 to 117). **The Sapper hunts armies** (since 12-29, `BossRules::sapper_army` 1, key `boss_sapper_army`): its weight in the mini-boss draw is scaled by the squad's size on the strikers' scale (0 at 8 live soldiers, 1 from 24), so it seldom comes for a squad of 8-12, which it wiped from full health in 2 s, and comes as before for a big one. Lab 52408670124 (Fair 8, 10, 12 and Hard 3-4, 25 maps x 5 min): soldiers lost 242 -> 202, maps lost 8 -> 7. Whole planets (sweeps 52482557710 / 52554104371 and 52554112081 / 52554107854): 5 more games won (step 8 seed 2, step 10 seed 5, step 4 Fair seed 3, step 4 Hard seeds 1-2) and 1 lost where main was still going (step 12 seed 5); steps 1-3 the same games. After the owner's notes that afternoon (the pouncer, roller and burrower all "walk near them and then slightly surge", the siphon should grow and avoid soldiers, a second base attacker, the herald should support its slime) the moves were made distinct: the **Burrower** takes its whole body down (`burrow_hold` 1), all but untouchable (`BURIED_ARMOUR`), hunts the squad rather than walls, and rises with its centre 4 dish cells from its prey in a splash (`Game::splash`; on planet 1 it went about 100 units underground in 12 s and killed two on rising); the **Pouncer** checks its whole width before it leaps (a leap over the Drifter's ring wall had come down 60 units short), splashes on landing, and 2 s later hops back out past the guns (`pounce_every` 6, its clock from the hop); the **Roller** winds up with its pull, so its arms lean at last (a wind-up with no pull had none), and rolls for 4 s; the **Siphon** grows on what it steals (`siphon_grow` 0.5 walkers a unit of food, up to 3 times its first count; 165 to 362 in 12 s under fire), backs off from soldiers within the guns' reach (`siphon_shy`) and goes for a pump none guards; the **Herald** keeps out of the guns (`herald_shy`) and surges its slime from there; and a seventh kind, the **Wrecker** (`BossKind::Wrecker`, the owner's card 15:49Z), goes round soldiers for the nearest building none guards, wraps it and eats `wreck` (8%) x (1 + grade) of its health a second, going in anyway when every building is guarded. That evening the Wrecker sits with its edge still at its building and spreads into a ring round it 1.5 dish cells past the building's touch (`WRECK_RING`; a pump's ring as a siphon's), so its bite and not its body eats it (on the first film both pumps died of its touch on the way in; on planet 1 a turret held 6 s inside the ring, then fell), and the Roller's arms are in its body at last: a turning lump's leash is a star (`PIN_STAR` 0.8 in the engine, `PIN_REACH` 2 times the disc), a member off an arm past the hub runs across to it, its pull turns outward along an arm, and the arms turn at `spin` 0.06 turns a second (from 0.2, faster than its members could follow: the look thread's film had no spoke at any step); the Wrecker's ring closes over its building in 4 s (`WRECK_CLOSE`; the owner, 19:02Z, would rather it covered the building: pulled straight on, a turret died of its touch before the body was over it) and on a wall it lies along the length it eats (a rope, `WRECK_WALL`); a crouching pouncer pulls in round its centre (spread 1.7 to 1.2), since thrown walkers fly in the shape they took off in; a herald reaches its body out as a fat rope toward its nearest soldier through its tell and the first 1.5 s of each pulse (`Game::herald_feeler`, `HERALD_FEELER` 10 dish cells past its edge); and the Siphon's tendril is one thin rope from its edge to the pump (`Lump::rope`, 1.5 dish cells each side), where it had drawn onto a ring round the pump apart from the body. Later that evening an eighth kind, the **Siege** (`BossKind::Siege`, the owner's card 21:24Z, from planet 3), stands off past the guns and lobs a shell every 6 s (`siege_every`) from up to 50 dish cells past them (`siege_lob`) at your buildings and pumps, and at the squad once none is left; its shells fly over walls (`big::LUMP_LOFT`; on planet 1 one shelled a turret behind a wall from 100 units). A pouncer's leap homes on its landing point (`big::LUMP_HOME`), so the body draws into a ball in the air (the owner 21:28Z). A burrower down is truly under (`big::LUMP_UNDER`, the owner 21:39Z: "It should disappear ... You also cannot shoot it while it is underground"): on the GPU its members leave their cells and slide with the body as walkers in flight, taking no room, passing under slime, rock, crystals and walls, missed by shots and blasts, biting and laying nothing, and land where they are when it rises (on planet 1: 8 s down, about 25 units a second, up among the squad); the CPU engine keeps the armour. On 12-03 (the owner: it "just crashes into the squad like a normal slime") the Roller rolls clenched into a tight ball, and once a soldier is within twice its body's radius or the roll is spent its arms burst out and whip round where it stands for 1.5 s (`BossPhase::Whip`, `ROLL_WHIP`) before it hunts again. [Report and clips](../../Reports/miniboss-moves-2026-12-02/README.md).

## Ending early, the play log, pressure by depth

**The clock counts up** since 11-20 (owner, 14:10Z: "there should not be a countdown clock"; [decisions](../decisions-game.md)). The speed star comes for a goal met before `par` (`Rules::par`: 8:00 on planet 1, 10:00 on planets 2-3, Direction's numbers; planet 3's scaled by the old clock on 4-8, 11:30 to 31:00), which the clock shows until it passes. Only a stalemate meets `limit` (`Rules::cap`, twice the old `clock`: 30:00 on planet 1 to 111:00 on the core world), named on the clock in its last two minutes and graded as the countdown was; its end screen reads "The slime held on", not "Mission won". Before, the clock counted down from `clock` (15:00 to 55:30) with two stars before four fifths of it (`two_stars`, still the missions' rule).

Since 11-15 (the whole-game review's W17, W30 and W13;
[report](../../Reports/run-progression-2026-11-15/README.md)), a second
counts as stuck only when, besides no shot, no food taken and the bank under
a soldier's price, no soldier walked, no pump stands, nothing is being built
and shots cost food or every crystal is dry (in squad mode shots are free,
so a planet with charge left never ends stuck); from `STUCK_WARN` (10 s) a red pill on the top bar
(`run_alarms`; the goal line until 11-27) warns that the planet ends at `STUCK_END` (30 s); before, a run ended at 1:37 with
four healthy soldiers and both pumps standing. The shrink goal counts the
slime's mass (`World::mass`, the enemy's living walkers; until 11-17 a
thickened walker counted twice, so a body that thickened did not read as
shrinking; thickening was deleted). The window writes a play log
(`Playlog`), a file a round in `play-logs/` beside the game (since 11-17;
before, `larder-world-log-MAP-SEED.txt`, which the next round wrote over),
headed by the build, the switches on and the planet, a line a
game second (walkers, mass, soldiers, squads, bank, income, shots, kills,
buildings, frame p50/p95) with each command; `cargo run --release --example
playlog -- FILE` prints time to 10-40 soldiers, splits, pumps, kills a
minute against the slime's mass, and frame times. F9 in play drops a
numbered note (the second and where the camera looked).
Since 11-30 it also writes each crystal's place once, each crystal's
cover and whether the slime holds it and the squad guards it every 10 s,
soldiers' deaths by cause and place, buildings lost, each squad and a
coarse map of the slime every 10 s, and where the camera looked: of 14
reviews of his play before that, 10 found the log short and 2 replayed his
game, which drifts after 2 to 8 minutes
([review](../../Reports/play-log-review-2026-11-30/README.md)).
Since 12-09 each death line also names the slime's attacks live when the
soldiers fell (`by=`: the biting front, the nearest marching raid, a
wave, a fruit, strikers, the cornered lunge, a surge in the last 3 s,
with distances), so a log can say which attacks do the damage (the
slime-fight roadmap's phase 0; a bite cannot be traced to its walker, so
it says what was there, not what bit). A `beaten t= n=` line marks each
raid or front wave the guns beat (it drops a core).
`research/fun/fight_readout.py` reads a log into a readout: the fun
report's numbers, a row a wave (lunged, most lunging, soldiers that fell
to it, beaten), deaths by attack, the phase 1 numbers and the orders by
kind; the hourly workflow `fight-readout.yml` writes one for each new log
on the play-logs branch (`readouts/NAME.md`), and `LARDER_PLAYLOG=DIR`
makes a bot game (`league=`) write the same log.

Run seed 1, planets 1-6 ([report](../../Reports/run-progression-2026-11-15/README.md), *Measured*): idle is clearly losing by 5:00 on planets 1-3, and a four-soldier squad with the depth's average rifle kills 7-40 walkers a second while the slime's own swing is ten times that, so its kills don't show in the mass at 2:00; mass at landing grows 11x from planet 1 to 6 and the kill rate 2.5x. What rises by planet: see below.

## What each planet does to you

By minute 2 on run seed 1 (11-18, one film each,
[report](../../Reports/planet-things-2026-11-18/README.md)): planet 1's slime
eats two pumps by 1:15 but leaves a squad that builds none alone (the run
bot: 50 soldiers at health 93 at 2:00); planet 2's wears the bot's squad
down (health 35 at 1:00, 6 of 11 soldiers at 2:00); planet 3's walls its
crystals and sets where shot (12,140 walkers set by 2:00).

Planet 2 is where the run bot loses (11-18, run seeds 1 to 4, landing
straight on planet 2 with 9 soldiers,
[report](../../Reports/planet2-sprawler-2026-11-18/README.md)): mostly the
planet. On seeds 1, 3 and 4 the squad lands by crystals of 20,000 to
120,000 charge while every crystal over 130,000 sits in a slime of 23,000
to 25,000 walkers (planet 1's: 13,000), and the squad is down to 3 to 9
soldiers at 2:30. A bot that backs off farther, or the Sprawler's smell
turned down to the plain slime's, gains a little on 2 of 3 seeds; the
slime at 0.6 of its size builds 18 to 24 soldiers on all three, at 0.8
only seed 1 holds. Seed 2 lands by a free crystal of 365,000 and builds 30
soldiers at today's size. The size is Direction's to set. Since 11-24 its body is threads (Direction's pick from the Lab's prototype, [report](../../Reports/lab-threads-2026-11-24/README.md); GPU only, `gpu::Settings::thread_lanes`, `thread_shuttle`, with its trail kept 0.92 and sensors at 6): lanes let a calm walker step into a full cell holding as much trail as its own, up to 3 more there, and a fed walker walks out down the crystals' scent and back when hungry, so the disc round each crystal opens into thick spokes with bare ground between. The view's veil now paints only where walkers stand (Look's gate, `smoothstep(0.02, 0.12, wide)`), so the gaps show bare ground. Threaded, the body packs more walkers into the same ground and filled its birth ceiling, where the packed one was held by room: run seed 1 with an idle squad, 26,725 walkers at 2:00 against 14,317. So planet 2's size went from 0.6 to 0.45 (`tier_size`): 15,593 at 2:00, landing 10,384 against 13,845, the spokes the same ([page](../../Reports/sprawler-threads-2026-11-24/README.md)).

Since 11-15 (the owner's D3, 21:41Z: "Agreed. We can test it out";
[report](../../Reports/run-progression-2026-11-15/does-to-you.md)), each
rung of `LADDER` does one thing to you (`does_to_you`), named on the planet
card and in the landing alert: the Drifter smells your pumps
(`pump_smell` 20 over `lure_r` 15 cells) and comes to eat their crystals; the
Trunk walls the crystals it holds in amber and sets where you shoot it,
and since 12-01 the amber springs back at you (below; until 11-17 it had the Drifter's pump smell, so planets 1 and 3 did
the same thing); the
Sprawler smells your soldiers from far off (`smell` 4 over 4 cells) but
shies from fire (`fire_alarm` 50, since 11-17: the designer's fire-shy
tier, as a switch for every slime it fenced every fire;
[report](../../Reports/sim-use-2026-11-17/c4b-fire-shy-sprawler.md); on
run seed 1's planet 2 a plain light found nothing to burn), and since
12-01 it pays plain upkeep on barren soil (`barren_upkeep` 1, the map's 3;
on an oasis map it starved alone;
[report](../../Reports/slime-grows-alone-2026-12-01/README.md)); the
Swarmer's surges reach 25 cells past your range (`panic_margin`) and lunge
3x (`surge_haste`), and since 11-17 it makes a last stand (`last_stand`: cut
under a quarter of its peak, all of it rushes the thickest knot of soldiers,
once; the owner's 11-15 21:15Z idea, "a slime that is losing might rush you
will everything it has", given to the one tier whose card is already the
charge); the Sporer bursts into spores at an alarm of 0.3; the
Sleeper wakes at an alarm of 0.3; the Grudge (planet 7 since 11-17, when
its scar reached the GPU; [report](../../Reports/sim-use-2026-11-17/step0-scar-on-gpu.md))
reads the scar where it was hit at twice the campaign tier's weight
(`scar_weight` 1, a first number; one film, seed 1 with four soldiers standing: gone at 0:40 against 0:48 with it off, a small effect). The Sleeper's nameable thing since 11-24 is that it grows while it sleeps (Direction's pick from the Lab's prototype, [report](../../Reports/lab-sleeper-2026-11-24/README.md); GPU only, `gpu::Settings::dream`): a sleeping walker buds a sleeping child at 0.003 a step, at no cost, under the birth ceiling and only on ground under half `wake_scent` (buds on the crystals' scent woke at once and woke the body round them in waves of 100,000 with no shot fired). Its card reads "It grows while it sleeps. Every minute you farm, there is more to wake". The Lab's planet 6, seed 1: 162,813 sleeping at 2:00 against 115,022 off; the GPU test, a race world with a ceiling of twice its walkers: 1,650 asleep at 40 s against 1,351. The Grudge's, since 11-24, is scar tissue (Direction's pick from the Lab's prototype, [report](../../Reports/lab-scar-tissue-2026-11-24/README.md); GPU only, `gpu::Settings::scar_tough`): a blow on a walker standing on scar misses with chance 0.5 x min(scar / 2,000, 1), so ground the squad has fought over for about a minute grows slime that shrugs off half its hits, and fire burns the scar off where it burns (`scar_burn`). The card reads "Where you hurt it, it grows back tough. Don't fight on old ground". The view's scar tissue is now that toughness: `SCAR_FULL` 2,000, linear, where 1.0 read any scar at all as full (Look's number). The GPU test: one killing burst on scar twice the full mark leaves 39 of 76 walkers alive at 0.5, none with it off. The HUD reads it where it acts (Direction, 11-25): the share of the squad's hits over the last 10 s that scar tissue shrugged off (the engine counts each blow it turns aside, `wstat[14]`; `GpuWorld::shrugged`). The share of the body standing on full scar, read before, stayed at 1% of planet 7's slime after 3:00 on one spot whatever the lever (`scar_tough_full` 250: 0.6% at 2:00; scar laid 4 times faster: 0.9%; a wider alarm: 1.5%), because the scar is the kill zone, a sliver of 85,000-167,000 walkers. Holding one spot (run seed 1, 8 soldiers at 760,436, lavapipe): 21% of hits shrugged off at 0:30, 47-52% from 0:40 to 3:00 ([report](../../Reports/grudge-readout-2026-11-25/README.md)). Planet 8 has its own slime since 11-24, the Dozer (Direction: "P8 = the Swarmer that naps"; the Lab's pairing, [report](../../Reports/lab-pairing-2026-11-24/README.md)): the Sleeper's sleep on the Swarmer's charge, so its walkers doze off away from their crystals' scent and a shot's alarm (0.3) wakes the ground round it into a charge; it keeps the Swarmer's lunge and last stand, and the last stand now wakes every sleeper first (`World::rouse`), where before a dormant walker neither sensed nor moved and a half-asleep body sent half. Its card reads "It sleeps off every charge. Each shot wakes it, and awake it charges". Since 12-01 its sleeping field buds slowly at its edge (`dream` 0.0003, a tenth of the Sleeper's): alone it had shrunk to 0.3-0.5 of its landing by 10:00, its sleepers dying faster than its packed, fed walkers could bud ([report](../../Reports/slime-grows-alone-2026-12-01/README.md)); past planet 8 the Sleeper, Grudge and Dozer take turns (`LADDER`), where planet 8 rolled one of the Sporer, Sleeper and Grudge. A bare planet 8 start (run seed 1, greedy hand, 9 soldiers, no upgrades) landed asleep and woke where the squad fired; the squad fell at 0:48, as bare late starts do. Its size waits for the planets 5-8 curve. Run seed 1 at 2:00, each ends or wears the
four-soldier test squad (or the pumps) sooner than before: three planets that
squad survived now end it. A test: the owner's play sets the size. The run
shop no longer sells the outpost or siren (D10; `run_hidden` hides
them on the command card; the lure was out with them until 11-18), and the 40-soldier rush is left as it is (D7). A
lab prototype met D10's condition for the lure: a lure
that every walker leans toward (a walking-distance field, so walls bend it)
drew planet 1's home colony into three turrets, 4,158 walkers killed by
1:30 against 1,623 without it (run seed 1, one seed, software GPU;
[report](../../Reports/lab-steering-2026-11-17/README.md)). The owner's card,
11-18 03:03Z: "Lure now, in the three planets". The Lure comes back to the
run shop for planets 1 to 3 with that rule at a third of the lab's pull
(first numbers: pull 10, shop unlock 150, the building 300 food and 150
health, mortal); Enemy builds the field with its own GPU slot and weight,
Squad and arsenal the building and the shop item, Look and interface the
rings' colour. Both are built: the field (below), and since 11-18 the
Lure and the lures' switch are back on a run's build card, free from the
first planet with nothing to unlock (`run_lock`; Direction, 08:38Z, after
an hour as a 150 unlock that left planet 1 without it). The siren and the
outpost stay out.
The lab's later parts (same report): marks laid by every shot do not herd,
so there is no bullet steering card; a dart that sets a lure where the squad
aims takes a crystal off a colony in 30 to 45 s at pull 10, for fewer kills
(about 3,500 against 8,612 by 2:00, planet 1, run seed 1). The dart is a gun
card since 2026-11-24 (`Card::Dart`, [guns](guns.md)).
Part four, to 5:00: a colony pulled off its crystal mostly dies in the
turrets, and the crystal is resettled within one to two minutes once the
darts stop; with no turrets a raid on the squad overrides the lure, and the
port keeps that (below).

**A lure pulls** (every planet, 11-18). The lab's field is a slime rule of
the GPU engine (`lure_pull`, `run::LURE_PULL` 10 on every planet, no CPU
twin): calm slime within `Rules::lure_reach` (60 cells of walking) of a
Lure that is on, or of a lure mark (`LureMark`, for a thrown or shot lure),
leans down the walking distance to it, which is round on open ground
(`round_walk`, since 11-18: the raid's search drew octagons); the game
rebuilds the field once a game second (`time_lure_paths`). A panicking, surging, raiding or breakaway
walker and a mini-boss's member ignore it, so a lure draws the body at rest
and is no shield from a charge; a blind walker does not see it and a soured
one runs from it. In the lab's scene on the game's build, 4,461 walkers
killed by 1:30 with a Lure building (which the first raid wore down at
0:59), 5,978 with a mark that cannot be eaten, 1,813 with no lure (run seed
1, one film each, software GPU;
[report](../../Reports/lure-field-2026-11-18/README.md)).

**The Trunk's walls** (planet 3, 11-17; `TRUNK_KEYS` and `TRUNK_RULES` in
`run.rs`; [report](../../Reports/enemy-switches-2026-11-17/README.md)).
Where the Trunk is shot it sets: the hurt walkers stop where they stand,
take three blows instead of one (`setting`, `set_armour` 3) and are drawn as
amber resin. Five of them round a cell make it no ground to soldiers
(`set_block` 5), and the walking maps route round it. Its fed body does not
burn (`fire_fed`); its set walls and its starved parts do, with the crust
under them as fuel (`crust_fuel` 3). It keeps to ground it has held
(`crust_weight` +8, `crust_fast` 1). These were the simulation-use plan's
four open picks; the plan the owner approved on 11-17 had the Enemy lane
pick one configuration for one tier, and planet 3 was chosen because it is
inside Milestone 1 and its old card repeated planet 1's. One film each, run
seed 1: eight rifles holding a front had set 1,143 walkers into 1,130 wall
cells by 1:15, and two Torch shots on that wall cut it to 679 cells in two
seconds while it grew to 1,284 with no fire; the scripted rush killed 3,205
by 1:00 against 7,992 before and still fell to the first raid.

**The Trunk's fort** (planet 3, 11-18; `fort` 3 in `TRUNK_RULES`;
[report](../../Reports/trunk-fort-2026-11-18/README.md)). The owner had
pictured the walls guarding the slime's core or crystals (Owner's word), so
the Trunk walls each crystal it holds: a quarter covered by walkers holds
it, under a twentieth or dry loses it (`time_fort`), and each held crystal
gets an amber ring with four gates (`fort_mask`; the home ring's first gate
faces the map's middle, the others face home). Slime on a ring sets with no
scar once the ground has crusted, and the bulwark makes it wall; the
slime's own ways go through the gates. It still sets where it is shot. GPU
engine only. One film each, run seed 1, the squad standing still: the home
ring stands from 0:15 (1,422 walkers set), and by 3:00 3,916 walkers are
set into 3,681 wall cells against 1,321 and 1,339 with no fort, with the
slime 9% smaller. A fire on the wall burns the stretch between two gates
(the fed slime in a gate does not burn) and runs on over the crust outside.

**The Trunk's amber springs back** (planet 3, 2026-12-01; `set_spring` 8 and
`fort_sortie` 30 in `TRUNK_KEYS`, engine.wgsl's `springs`;
[report](../../Reports/trunk-hardening-2026-12-01/README.md)). The owner:
setting "makes the slime freeze which means i can just kill it with no
threat of attacking me", and he picked "Sets then springs, rings raid". A
shot walker now holds in amber 8 s, then springs out as a striker (the
striker's mark, nothing taken in, its 3x charge) at the nearest soldier; a
ring's walker that has held 8 s does the same when a soldier comes within
30 dish cells of it (a rifle reaches 24), and the ring fills again behind
it; ring walkers bud. With the spring off a set walker holds until the scar
fades, as before. The gun lab's arena (40 rifles, 4 minutes, run seeds 1-3,
paired): set slime at its peak 1,619, 1,381 and 2,707 against 2,861, 3,620
and 4,524; seed 3's standoff (11 health lost, nothing killed after 3:30)
became a fight the squad won at 3:36 losing 20 health; seed 2's squad fell
at 2:28 against 3:36; seed 1 fell at 2:58 both ways.

**Every run planet's slime** (11-17; `enemy_keys` and `ENEMY_RULES`) smells
crystals it has not reached from across the map (`far_smell`;
[report](../../Reports/sim-use-2026-11-17/s2-far-smell.md)) and its charges
go round walls instead of piling against them (`unit_paths`;
[report](../../Reports/sim-use-2026-11-17/s1-unit-paths.md)). Both were
switches until then. With both on, the scripted rush on run seed 1 still had
42 soldiers at 2:00 on planet 1 and had 7 on planet 2 against 18, one film
each ([report](../../Reports/enemy-switches-2026-11-17/README.md), *Films*).

A planet whose tier asks for a card (`bring`; the Sprawler, which shies
from fire, asks for Tinder) gets that card in one of its shop's card slots
when you don't own it, on every reroll (the game designer, 11-17 15:26Z);
drawn by chance it was in 23 of 200 planet-2 shops. A tier may ask for a
bullet too (`bring_shell`, 2026-11-18): the Sprawler and the Trunk ask for a
Torch, which is the shop's first bullet while you own none, because
Tinder's brush kills nothing until a fire runs along it and the Trunk's
amber walls burn. Since the same day a shop's two bullets are never one
shell, never the plain standard bullet the run starts with and never a
reader with nothing to read (a Shatter with no gas bullet owned, a Detonate
with no germ), and its guns are of kinds other than the one carried, each kind once before any comes twice (four guns since 2026-11-28, so the fourth repeats one)
(`Run::restock`). Tinder costs 100 and a Torch at most 100 (`TINDER_PRICE`,
`TORCH_MOST`; Direction, 11-18), so the pair fits what the least win of
planet 1 pays.

**A counter for every slime** (Direction 11-24, Milestone 2; paired
films, run seed 1, greedy squad,
[counters](../../Reports/slime-counters-2026-11-24/README.md)). Each
planet's trait has a kit answer that shows within a minute: the Drifter, a
turret beside the pump (191 of 200 at 1:30 against worn away); the
Sprawler, Tinder and a Torch (no thread on a standing squad); the Trunk, a
Torch (10,588 burned by 1:00); the Swarmer and the Dozer, a Bomb (25
soldiers at 1:30 against wiped at 0:44; 13 at 1:00 against wiped at 0:48);
the Sporer, a Germ (slime 18,714 at 0:40 against 91,854); the Sleeper, a
Flare then a Germ (10 at 1:00 against wiped at 0:38). Since then the
Swarmer and the Dozer ask for a Bomb, the Sporer a Germ and the Sleeper a
Flare (`bring_shell`), so their shop puts it first until you own one, and
the run bot buys it. The Grudge asks for none: fire burns its scar, but the
scar takes over a minute to grow and no film yet shows the answer. Gas
answers no slime that wakes on alarm (planets 4 to 8): a shot's alarm
wakes it at once.

## Planet twists

Since 2026-11-24 (Direction's job for Milestone 2's test 2, a run he wants to replay; the Lab's prototype, `Reports/lab-twists-2026-11-24/`, landing with Direction's docs), a run rolls a twist on about one planet in three from planet 2, never on two planets in a row (`run::PlanetTwist`, rolled from the run's seed and the planet, so a saved run keeps its rolls; 34.6% of planets 2 to 8 over 2,000 seeds). **Since 2026-12-01 only the cold snap rolls** (the owner's card, 17:39Z, "Drop the wind twist": the wind starved the Sprawler alone on every windy map, [report](../../Reports/slime-grows-alone-2026-12-01/README.md)); the wind's rule below stays for `set=twist=2`. A twist is a change to the slime's own walk (`larder_world/twist.rs`, GPU only, `World::set_twist`):

- **Wind**: all planet, the slime smells the crystals' scent from upwind (one of eight compass points; `Settings::wind` times `WIND_LEAD` 12 in `engine.wgsl`'s `sense_at`, two adds a sensor), so the body sits on the downwind side of its food and leans that way. Until 2026-12-01 every step was pushed a quarter of a step downwind, and the Sprawler crept off its crystals and starved alone on every windy map ([report](../../Reports/slime-grows-alone-2026-12-01/README.md)). Card: "From the west: the wind carries the slime's smells east, so it sits on that side of its crystals all planet. Stand upwind of it."
- **Cold snap**: from 0:20 for a minute the slime's step is 0.3 of its own: its streams break into beads. Card: "Cold snap at 0:20: for a minute the slime crawls in beads. Push now."

The GPU test (race world, 20 s of twist): the wind moved the body's middle 13.2 cells east against 3.3; in the cold the walkers that go farthest went 2.5 cells a second against 4.9. Smoke games (planet 2, run seed 1, greedy hand, 3:00, `set=twist=N`): none ended or soft-locked; slime at 1:00 15,229 as it is, 13,357 cold, 14,671 wind east; walkers killed by 3:00 4,383, 2,950 and 3,393; soldiers 41, 41 and 36. The landing card's line and the HUD's tell (`Run::twist`, `Game::twist_now`) are Look's. Night (sensors 2.5 times as far) stays on the Lab's branch: it only makes the slime better at what it does. Keys: `twist` (0 none, 1 cold, 2 wind), `twist_start`, `twist_len`, `twist_cold`, `twist_wind`, `twist_angle` (0 east, 90 south).

## Luck in the shop

Gun step F's shop levers (Direction, 11-24 08:54Z; the gun-system plan's,
first guesses, `Run::luck`):

- **Hold**: the bottom bar's Hold steps along the cards on offer; the held
  card comes back in every shop, free, until it is bought (`Pick::Hold`).
- **Reroll**: new cards on offer for `REROLL_PRICE` (25) points, doubling
  with each reroll in one shop, back to 25 in the next; the guns and bodies
  on offer stay (`Pick::Reroll`).
- **Mix**: about a third of the cards on offer (one of three) are of a
  family the run owns a card of (`family`: flight, trail, shape, force,
  rule) and at least one of a family it owns none of.
- **Pity**: from planet 4, where tier-3 cards are first sold, each shop in
  a row with none (`since_rare`) gives the next one a one-in-three-more
  chance of one, so the fourth surely shows one.
- Trigger and Expire are tier 3 beside Multicast, the plan's rule cards.
- **Lasts** (threshold rolls, Direction 09:51Z): a rolled Blast, Bomb,
  Flare, Dart or Mind bullet rolls how long its crater, burn, lure or
  status holds, a plain normal draw (`Ammo::lasts`, sigma 0.55 of its
  log): about one in twenty reaches `LASTING` 2.5x, shown on the card's
  Lasts bar. Gas and Mist never roll it: a sleep cloud outlasting a
  walker's waking is what sleep wearing off (11-18) stopped.
- **Relics**: one unowned relic for sale, drawn by the run's seed, on a
  Relics tab in the shops after planets 3, 5 and 7 (`Relic`,
  `RELIC_DEPTHS`); three exist, so a run that buys each sees all three.
  - **Carrion** (300): a soldier's shot that kills 3 walkers or more
    leaves a lure mark there for 3 s, at most 6
    (`RoundRules::carrion_secs`), so slime streams to its dead, into a held
    line's guns or onto an overrun squad.
  - **Fever** (250): sick slime lays twice the trail (the engine's
    `sick_trail` 2, `Run::engine_keys`), so a germ's sickness runs farther
    down the tubes it thickens. Useless without the germ (planet 4 on).
  - **Backdraft** (300): a device's Torch also lights the ground the
    squads trod in the last 90 s (`Game::trodden`) that is 8 or more dish
    cells from every living soldier, the newest 6 spots
    (`RoundRules::backdraft_gap`): fire on the ground the slime follows a
    squad in by, and on the ground it falls back to.

## Saving the run

A run is saved to `run.txt` beside the settings file (`%APPDATA%\Larder
World` on Windows; `LARDER_RUN=PATH` overrides) whenever it changes: on
landing, at each buy or move in the shop, when the loadout panel closes, at
a planet's end, on quitting, and checked every five seconds as a net
(`Run::save_text`, `SAVE_HEAD`, the window's `App::save_run`). The next
time the game opens, the main menu's "Back to the run" carries on with it,
and it is deleted when the run is won, lost or given up. Owner, 2026-11-22
04:40Z: "a run should always be autosaving and saving the run between
closing the program"; before that a run lived only in the window and was
lost on closing it (Milestone 2's "save and resume").

**The planet mid-game** (save and resume A, 2026-11-24): closing the game,
or the pause menu's Quit or Main menu, in the middle of a run's planet
writes the planet as it stands to `planet.sav` beside `run.txt`
(`Game::save`: a header with the build's commit, every GPU buffer read
back, and the whole `Game` and mission tracker through serde and bincode;
about 8 MB on planet 1, tens of milliseconds). "Back to the run" then lands
that planet and reads the save onto it, paused, instead of opening the
shop; the file is deleted once read. A save from another build or of
another planet, or one that won't read, is dropped and the planet relands
fresh with the run intact (step C, #748, whose pause-menu line said so).
Since 2026-12-10 `play.cmd` does not update while `planet.sav` exists, so
the build that wrote it reads it (`play.ps1`'s `Get-HeldSave`; `play.cmd
update` updates anyway); between planets the run's `run.txt` carries over
to a new build.
Since 2026-11-30 it is also written every 3 minutes of play, and F9 saves
the game beside the play logs (`play-saves/`, the newest 10), without
stopping the game: the save is taken between steps, every GPU buffer's
copy is queued in one submission (until then each buffer was read back on
its own, about 50 ms on the 1070), and a thread waits for the copies and
writes the file. `LARDER_REPLAY=LOG LARDER_FROM=SAVE` opens an F9 save
headless at its note, on the build that wrote it. After a crash the
planet carries on from the last autosave. On the GPU
world, `gpu/larder_world/snap.rs` lists every field of `Engine` and
`GpuWorld` as a buffer, a handle or a value, and a new field doesn't
compile until it is listed. Tests: `a_planet_saved_mid_game_loads_as_it_was`
(the same bytes after a load, and after both play on) and
`a_planet_left_mid_game_carries_on` (the window's round trip).

**Ending a run mid-planet** (owner, 2026-11-30: "There is no way to end a
run that you have started except from the shop. But if you are on planet 1
it is impossible"): the pause menu in a run has End run, which opens a
confirm page ("End this run?", Keep playing first and lit). Confirmed, the
run is given up where it stands, as the shop's Give up: kept on Past runs,
`run.txt` and `planet.sav` deleted, the main menu shown with the run's line
(`App::end_run_mid_planet`). With Options' Dev mode on, the pause menu also
has Skip planet N (dev), the shop's dev skip (`Run::skip`) taken
mid-planet: the next planet's shop opens (`App::skip_planet_mid`). Test:
`a_run_ends_from_the_pause_menu`. Stills: [the menu](../../Reports/end-run-2026-11-30/pause-main.jpg), [the confirm page](../../Reports/end-run-2026-11-30/pause-endrun.jpg).

**Past runs** (Direction, 2026-11-24): each run that ends (won, lost, or
given up from the shop, the star map or the pause menu) is added to `runs.txt` beside `run.txt`, a block of
`key=value` lines a run, oldest first (the window's `runs.rs`). It keeps the
date (UTC), the seed, how it ended and on which planet, the play time, each
planet's name, slime, stars and time, a sentence on what ended it (for a
wiped squad, what its soldiers fell to: the slime's touch, fire, a falling
star, their own blasts), and the guns, cards, device bodies and relics held.
Each planet's time comes from `Run::splits`, `played` as each planet ended,
saved in `run.txt`. The main menu's **Past runs** row (shown once a run has
ended) opens the list, newest first, with the best time on each planet
(the fastest win with a star; a dev skip is not a time). Films:
`menu=runs`, `menu=main-runs`. Tests: `a_run_keeps_each_planets_time`,
`ended_runs_read_back`, `a_given_up_run_is_kept_for_past_runs`.

## The gun range

Gun range on the start menu, or `range=SEED`, uses a run
as a free armory (`Run::range`): every gun kind owned at its average with a
rolled one of each on the rack to swap in, a bullet of every payload and set
(the standard set exact) and every other card, never sold out, and tiles to
roll them again, deeper or shallower (from `RANGE_DEPTH`), and to empty the
gun or the bag. The armory is the shop's frame with the range's tabs: Guns
as a table whose stats are green or red against the carried gun, Bullets as
a grid of shape by payload, and the modifiers' two shelves; the roll and
empty tools sit on the bottom bar ([report](../../Reports/shop-b-2026-11-15/README.md)). The gun range (the armory's button; "Back to the range" until 2026-12-03, even on the way in) plays the sandbox's round armed from it
(`range_args`), with no time limit and a 100,000 bank; H there opens the
armory over the paused round and Back re-arms every squad
([report](../../Reports/gun-range-2026-11-15.md)).

Since 2026-12-01 the round is a box, not a planet (his ask, 20:59Z: "just a
box with slime to kill"): `range_box::map` lays a walled (80 by 48 until 12-03) dish-cell
floor with the squad on a line at the left and one of four slime layouts at
`Spec::dist` (10, 20 or 35 cells): a lump on a crystal, a charge that sets
off at the squad, a spread mesh and a cord; the slime is any of the run's
kinds with its `does_to_you` keys and rules, the ground meadow, barren or wet,
the squad 1, 3 or 6 soldiers on free fire, and a still dummy switches the
slime's steps off. A panel on the right (the window's `rangebox.rs`) shows
`FightTally`, the counters the run's meter and the shop's test fight read
too: kills a second stacked by the bullet that made them, kills, shots, hit
rate and health lost, then seconds by kills, kills a hit, how far bullets
flew by how they ended, slime near the squad and kills by cause, and a
table per bullet. F5 runs a 20-second Trial that restarts the box and
pauses at its end, F6 pins it as A to compare against, F7 resets; `box=` on
the command line picks the layout (`box=charge,35,trunk,squad6`). A Trial
ends early on a cleared box and reports its time; outside one the box fills
again ([report](../../Reports/gun-range-box-2026-12-01/README.md)). A
run's shop opens the same box with "Try in the gun range": the planet
ahead's slime, toughness and ground (`Spec::ahead`), the run's gear, and an
armory of only that shop's offers, free on a copy that is never kept
(`Run::shop_trial`); Back to the shop returns to it as it was. Since the
review of 2026-12-02 ([doc](https://claude.ai/artifact/2FY4QqfZrWQ4FDQjDKDKuT))
the box lands the squad as a planet would: the squads' loadout (the copy
opens on it), the armory's upgrades (`Run::upgrades`) and gun as armed,
a run's soldier health and the curve's bite (`run::bite_at`), and no
food lost at its base; every gun on the copy's shelf is free. A Trial also
ends when the squad falls, the armory closed unchanged keeps the numbers,
F5 and F7 keep the camera on the same box and wait under the pause menu,
and the panel and meter print hits a shot (Pierce and Split hit more than
once). `FightTally` starts again from where the game's counters run back
(a new `Rounds` mid-planet) and rebases while a result is up. With A
pinned, each headline tile shows its signed change from A and A's number
under it, green or red where more is better or worse (kills a second,
kills, health lost) and grey where it can go either way (shots, hits a
shot: a blast hits less and kills more), and the result line gives both
times to clear ("cleared in 11.0 s, 13% slower than A", or which one
cleared); the shot table lists only this gear's fused shots (his pick of
the review's improvements, 2026-12-02 01:30Z, B first). Trial x5 (F8)
plays the Trial on box and game seeds 1 to 5 in a row at 4x, then shows
low, middle and high kills a second and time to clear with a dot a seed,
A's beside them when A was a x5 too (F6 pins the spread); the seeds and
speed go back after, and any other restart stops it. With A pinned,
closing the armory on new gear runs its Trial at once (a x5 when A was
one), and every Trial holds the player's orders (`Game::orders_held`:
`Game::apply` refuses each `Cmd`), so the two sides fight alike; mid-Trial
the count tiles meet A at the same second. A Toughness row (1 to 8)
sets `Spec::curve`, the slime's blows, hunt and bite as on that planet,
and the setup line names it with the blows a walker takes. Each pop
carries who let it out (`Pop::by`: a squad, a turret, a device) and its
cast slot, so bursts are credited to the squad and slot that fired them,
turrets' stay the Turret cause, and a Device cause holds the kit's bangs
(in `Game::killed` too since 2026-12-02) and its cards' casts. Design
doc: [the gun range and the run's live meter](https://claude.ai/artifact/96jbSp2iX6Z4155JX7vn1b).

Since 2026-12-03 (the owner, 04:07Z: "The gun range should be a little
bit bigger. It doesn't show DPS, only kills. This all started with DPS.
The slime should always start at the far end, we don't need an option
... I don't need an option for squad size as I can just add soldiers
through the normal HUD button, although the reset shouldn't get rid of
all of them") the box is 100 by 60 cells, every layout starts at the far
end (`range_box::FAR`, 78 cells from the line) and the squad attack-moves
to it as the box begins (`Spec::walk`, `Order::Fight`: it stands where
its guns reach), since a lump left there drew no shot in a 20 s Trial
(no gun reaches 78 cells; the long gun reaches 40). The Distance and
Squad rows are gone (Dummy sits on the Target row), and each new box
(Reset, a Trial, new gear, a cleared box) lands the most soldiers the last
one had, bought ones included (`RangeBox::army`). A DPS strip heads the
panel: a soldier's kills a second alive from the first shot
(`FightTally::per_soldier`) against the plain starting rifle's in the
same box, fought hidden a few milliseconds a frame (`rangebox::Rifle` on
`testfight::Fights`), times the shop's 10, with the shop's estimate
standing and walking in beside it; the over-time chart and the x5 spread
read DPS once each box's rifle is in. It is the quantity the shop's
fitted dials were made of (`dps::Cal`), so the two can be compared: the
rifle against itself reads 10.0, and Rifle + Pierce read 13 standing on
a Lump against the shop's 22. The armory's way into the box reads "The
gun range" (his 04:34Z: "Just name it The Gun Range"). The shop's hidden
fight keeps its standing box, a Lump 20 cells out (`stand`).

**The run's live meter** (2026-12-01, the same design, agreed 21:01Z):
every planet of a run keeps a `FightTally` from its landing (the window's
`run_tally`), and the pause menu's Shots page and the end card's Shots tab
show it (`ui/shots.rs`, filled by `draw::end_shots`): a lead sentence, five
numbers (walkers killed, kills a second on average, shots, hits a shot,
soldiers' worth of health lost), kills a second over the planet stacked by
cause (bullet strikes, bursts, fire, turrets, devices, other), kills by cause as one
bar, and a table a squad of each fused shot its loadout fires (shots, hit
share, kills, mean cells flown), since squads can carry different guns
(`FightTally::squads`). Counting costs well under a microsecond a step
(the film's `tally observe` line: 0.02 µs, plus one small slime-grid read a
second). The gun range's box keeps its own panel and
no Shots page.

## The shop's readouts

Since 2026-11-22 (the owner's ask, 04:20Z: "hover over should show what is
the info, I don't need to select ... more of visual representation of
damage speed, range ... a calculated/estimated dps of you gun"): the shop's
pane tells whatever is under the pointer with no click, and keeps the
picked thing's button for a click. A rolled bullet's damage, speed, range
and aim are bars (log scale, a standard bullet at the middle), and a gun's
numbers are bars with a white tick where yours stands. Since the owner's
08:53Z note ("supposed to make visual for speed range, etc but instead ...
everything is based on dps") every card leads with bars of the gun with
it, damage a shot, fire rate, range, speed and aim (`dps::profile`), a tick
where the gun is now, and the DPS below them is one small line. The gun's
estimated damage a second (`dps::estimate`, `src/mould/dps.rs`) shows over
the slots; every card, gun and damage upgrade that would change it carries
a "+N DPS" pill, the gun table has it as a column, and the pane shows
yours against it as two bars. The unit is the bullets' damage (the rifle's
plain strike is 10, so the starting rifle is 10 a second); it counts one
soldier with every shot landing, strikes, kill bursts, pierce, split,
multicast, carried casts and rate, and leaves out what works over time
(gas, germ, Mind bullets, fire, trails, shoves), whose cards show "DPS
same" and say what they do in words. After the review lane's check
(2026-11-22): a kill burst on the hit counts only past the strike's own
disc (so a Bomb, whose kill sits inside the rifle's strike and whose work
is the throw, reads like the bare rifle), a needle lets its payload out at
its first hit only (`shots.rs`, `one_burst`), and the rate is the
exact mean as the game fires it: from 2026-12-01 a gap that is not whole
ticks is dithered (`Game::dither_ticks`), not rounded, so every level of
Faster trigger counts on a short gap (rounded, a level on a gap of 2 to 4
ticks often bought nothing; a Rate card on the rifle read 1.875, now 2). Turret designs (the review of 2026-11-28): the turrets'
table has the DPS column too, one turret of the design with its
loadout's cards (none for one for sale), by its style as `buildings.rs`
fires it (`dps::turret_estimate`, `turret_rate`): aimed, the rifle's
bullet at `turret_every` over its rate roll times its fan; lobbed and the
hunter, its shells a volley each a strike of its blast (a Mortar's 3-cell
shell is 14.4); sprayed, its spots a sweep each struck at
`sprayer_plain`. A turret loadout's "est. DPS a turret" over the slots
is the same number (it read the rifle's before). Since 2026-12-12 (the
owner: "the turret guns should be better to buy in the store. they are
almost always lower dps than the starter") a turret shows two numbers,
near / far (`dps::turret_pair`): that estimate scaled by its family's kills
in the range box at 10 and 30 cells over the Sentry's at 10
(`TURRET_FIT`); the estimate read the lobbers, sprayers and hunters 2-10x
low, and they kill 5-14x a Sentry at 30 cells. A turret for sale is
weighed against the turret in the loadout shown, else the run's Sentry
(`Shop::turret_base`), not the squad's gun.
The same day the Picket's planet-1 rate went 0.45 to 1.0 (the Sentry's) and the Fan's 1.5 to 2.0, so each matches or beats the Sentry at its own range (Picket 1.00x near and 12x at 40 cells; Fan 1.15x near, 1.96x at 30). [Report](../../Reports/turret-dps-2026-12-12/README.md).

**Fitted to the game, two numbers** (2026-12-01, the owner's pick of
"Fitted formula plus a test fight" at 22:15Z, after a review found the
bare formula ranked Blast at 5.8 times the rifle and the scattergun at 2.4
when, with the squad walking in, Blast killed 1.1 to 1.8 times what the
rifle did and the scattergun about the same): the
shop's DPS is the formula above with each part scaled by a dial fitted in
the game (`dps::Cal`, `dps::dials`, `dps::fitted`): fire rate and the
gun's bullets a shot as a power, the kill ring of Blast and Bomb, the
plain bullet's pop, each pierce, the split pieces and a Bomb's whole
shot. The dials come from short fights in the gun lab's arena (6
soldiers, 30 s, 3 seeds, each card alone against the plain rifle, kills a
soldier-second alive) on planets 1, 3 and 5, a straight line between them
and planet 5's past it; once standing at range (`arena=6`) and once
walking straight into the thickest slime (`arena=6:close`), where a blast
near the squad is held. So a gun shows two numbers, standing / walking in
("52 / 11"), and a pick's pill both changes ("+4 / -2 DPS", each in its
own ink, the pill green or red only when both agree). A turret, which
only stands, keeps one number, on the standing dials. The bars stay the
bare formula's. Bomb now reads below the bare rifle (0.1 to 0.4 times
its kills: its work is the throw). On combinations it was not fitted on
it ranks better than the bare formula but is still about 1.3 to 1.6
times off (blast combinations read low walking in). Rejected: a table of each card's measured worth
multiplied for a deck (method B): many more runs and further off on
combinations, as multiplying misses how cards overlap
([doc](https://claude.ai/artifact/U3xcmpqWtAMrRVZYS3snk1),
[raw](../../Reports/shop-dps-2026-12-01/README.md)).

**The test fight** (2026-12-02, the second half of the same pick): the
shop also fights the gun as it stands, hidden, in the gun range's box
(`testfight.rs` in the window, on `rangebox::offscreen_box` and its
`FightTally`), against the planet ahead's slime: 3 soldiers, 20 game
seconds, a lump standing 20 cells off and a charge, two seeds each, about
4 ms of each frame until done (25 to 60 s of wall time on the software
GPU). Under the planet ahead it shows, a line a box, the time to kill the
whole box or the kills, low to high over the tries, the shots held (a
blast that would hit the squad) and the soldiers' health lost; a card
tried on adds a line a box, now and with it. It is not shown as a DPS:
the box holds 1,200 to 1,600 walkers, a strong gun runs out of slime, and
scored against the arena its ratios to the rifle were further off than
the fitted formula's ([raw](../../Reports/shop-dps-2026-12-01/README.md)).

**Trying cards on** (2026-11-28; several at once since 2026-12-05): a
card picked on the shelf goes into a copy of the run, in the gun or the
bag, free, and the shop shows the gun with it. The owner, 12-05 06:25Z:
"When trying to test out multiple items, it auto buys the earlier one or
something. When you are testing out multiple there should be a buy all
button." The buy he met was a shelf card dropped on the gun, which bought
it. Now a second card picked joins the first, a drop tries the card in
that slot, and only the pane's Buy (one card), Buy all (every card on
trial, all or none) or Enter spends points; Put back takes one off, and
leaving the tab ends the trial with the cards out and the player's own
moves kept (`Trial` in the window's `menu.rs`, `Run::keep_trials`).
Since 2026-12-11 (the owner, 21:15Z: "in the shop it should be easy to
take test cards/bullet out of you gun. It isn't now") a tried card comes
out from the gun itself: its gun copy's pane button is Put back, and a
gun card dragged anywhere off the gun's slots comes out (a tried one back
to the shelf, an owned one to the bag). Before, taking a tried card out
of the gun only moved it to the bag, still on trial, and Put back was on
the shelf's copy alone. Stills: [report](../../Reports/shop-take-out-2026-12-11/README.md).

**The store review** (2026-12-16, [doc](https://claude.ai/artifact/HntrPZUTiSMWTuh4QB6S6E);
the owner's goals below): an offer bought keeps its place for the rest
of the visit, faded and marked Bought, so the shelf neither shrinks nor
slides (`ShopTab::places` and `settle` in `start/shop.rs`; a reroll's
fresh offers fill the places, the next planet's shop starts afresh, the
armory keeps none). With several cards on trial each tile shows its own
change to the gun (it showed the whole set's) and the pane adds a line for
all of them. Give up the run takes a second click, in the shop and on the
star map. One stat language: a gun's Aim reads as the rifle's spread over
its own (x1.7, higher better), as a card's Aim multiplier does, and Damage
says Shot damage (a gun's, each shot) or Hit damage (a bullet card's). The
bigger changes are drawn in the shop's look on a mock-up page, with the
owner's pick open on how the shelf shows a card's DPS:
[report](../../Reports/store-mockups-2026-12-16/README.md). The first of
them: the offers that beat the planet ahead's slime carry an amber "vs the
Sprawler" mark (`menu::counters`: the bullet its Beat it line names, the
Sleeper's Germ too, a turret before the Drifter; not Tinder alone, which
kills nothing without a fire), and the slime's one line stays pinned at the
top of the pane while anything is picked (`Shop::pin`). The second: a
Compare tab (right click or C on a card, gun or turret, three at most):
your gun and each offer in columns, the estimate, the gun's numbers, the
budget and the price in the same units, each gap to yours a plain grey
number, not green or red, so it compares without choosing for you. The
third: cards on trial stay on through a tab change (they end at Buy, Put
back, or another buy or move), with an "N on trial" pill by the tabs that
leads back to them, their gun copies drawn as dashed ghosts, and the test
fight as bars of kills a second, now and with them. The fourth: the tabs
hold what you buy (Cards, Guns with the turrets under them, Upgrades,
Tools); what you own opens from an "Owned" button at the end of the
loadouts' row, and the old Squad tab, renamed Upgrades, stands in three
columns, Fight, Survive and Earn (`menu::item_part`). Turrets stay on the
Guns tab, as the owner ruled 11-28 ("it should be in the gun section"),
not the mock-up's tab of their own; the mock-up's "new" mark was left out,
since cards, guns and tool bodies are all new each shop. The fifth, the
owner's pick B on the DPS card (2026-12-16 21:42Z): the shelf says a
card's or upgrade's change to the gun's estimate as a plain grey number
("+8.5 / +21 DPS", "no DPS change"), and the Guns table's DPS column is one
ink; green and red stay in the pane of what you picked and on the gun's
own estimate once a card is tried. Each card carries a role tag under its
name, Damage, Fire, Control or Combo (`draw::card_role`; a rolled bullet
its payload's), so the shelf says what a card is for, not which to buy.
The gun table's other columns keep their green and red against your gun:
they compare one number each, not the whole gun. His 21:43Z call dropped
the mock-up's bigger card art, and the living card art left the cards'
faces (he leaned to removing it, 22:19Z): a card always shows its icon,
and the card picked plays its dish, the planet ahead's slime with a squad
firing it, larger in the pane ("At work on the planet ahead"). On the
card the dish took the icon's place under the cursor and a still of it
after, so a hand mixed icons and pictures. Then the other two shops: the
gun range's armory keeps its turrets under its guns, as the run's shop
does (its own turret heads their table; it sat among the guns, read
against the rifle), and its card tabs say the cards' own words, Next
bullet and Always ("Cards for the next bullet", "Cards for every bullet"
before). The Endless store marks what beats the next wave's slime and
pins its line as the shop between planets does, and its pick of three
says "take one of the three, free" with no "Take all" (one only can be
taken).

## Fireproof

Since 2026-11-22 (the owner, 07:40Z: "you should be able to upgrade fire
resistance", "or even immunity"): the Squad tab (Upgrades since 2026-12-16) sells Fireproof
(`fireproof`, 100, 200 and 300 points). Each level halves
`Rules::fire_hurt` (10 health a second at full heat) and the third makes
soldiers immune, when a squad's move also stops planning round fire and
walks straight through it (`run::fireproof_share`, `Game::fire_via`). The
pane's bars show fire's harm now and at the next level
([still](../../Reports/fireproof-2026-11-22/shop-fireproof.png)). Fire hurts
only where the squad's own Torch or Tinder lit it, so it does nothing
alone: the other half of a fire deck (the owner's Noita rule, 11-18).

## Owner's word

- 2026-11-14 15:21Z: "For now separate, but it might become the main game. I don't want to erase the campaign yet"; one level one map with a shop between: "Yes. Unless you have other suggestions. The maps should get bigger too as we progress."
- 2026-11-14 15:25Z: "the slime is taking over planets and each level is a new planet as we move towards the core slime world. This is just head cannon right now".
- 2026-11-14 15:26Z: level generation is its own thread; this one reviews it "but you don't do level generation".
- 2026-11-14 16:55Z: "Guns and bullets should have icons. This whole menu should not just be uniform buttons. There should be one area for unlocking/upgrading that should match the player menu from the screen (buildings and tools should be separate menus that you open up). The second area of the screen is for Guns/bullet cards."
- 2026-11-14 20:32Z: "How do I actually build and adjust my guns. When I buy a card it goes into the gun but I don't see how to move cards around".
- 2026-11-15 02:58Z: "everything shifts in the shop. Once you add a bag that shouldn't happen" (fixed: the page reserves two card groups; in shop B the gun and bag are pinned and hold still, a test checks it).
- 2026-12-16 18:07Z (the store review's questions): "partly 'is this better than what I have' but we need a balance between informative, lower learning curve, and players just automatically grabbing what the store says is better instead of more complex strategic choices and experimenting. We want clear ways to compare across cards and guns. We want the testing gun cards function to be user friendly and functional. consistency across pages. I don't like when the tiles change after you buy and the number of tiles decreases" (run shop first, then the armory and the Endless store; review, then mock-ups, then fixes).
- 2026-11-15 17:31Z: "Having to scroll is horrible. That's not professional." 17:41Z: "The bullet tiles could easily be half the size without even losing any info." 19:37Z: "Shop B, menu A," (the tabbed counter with a pane).
- 2026-11-15 08:34Z (to the slime thread, on a planet's slime size): "It should vary and be more later on."
- 2026-11-15 21:41Z (the review's decisions): "1. Agreed. We can test it out. 2. No. 3. Let me see the video. 4. Play first. No changes yet. 5-7) agreed" (D3 does-to-you as a test, D5 no payload card, D7 no rush brake yet, D10 no outpost, lure or siren in the run shop).
- 2026-11-18 15:56Z (play notes): "The game still ends too quick when you get close to winning. There were still slime left." (`WIN_SHARE` 0: a planet is won when its last walker dies.)
- 2026-11-15 18:02Z: "We are still winning the game with too many slime left. Drop it to 1% of peak" (`WIN_SHARE` 1%).
- 2026-11-15 03:02Z: "I know I originally said getting the last few slime stragglers is annoying but right now how it's set up I feel like I keep winning before I've actually killed everything. So maybe we need a different threshold or something" (`WIN_SHARE` 2%).
- 2026-11-14 15:33Z: "There should be a dev mode to control what level planet i go to"; rare planets with base remains or soldiers are "more of a rescue the human planet".
- 2026-11-15 02:55Z: "I need a test environment built where I can play with the guns and cards and bullets."
- 2026-11-15 08:30Z (play notes for the whole-game review): "I mostly run to the biggest crystal, harvest and create new soliders until I have 40 soliders and then I attack the slime. That is not what I want to play though"; "Some enemy slimes just hang at their home crystal ... They don't attach my pumping crystals so no need to defend"; "There needs to be more interesting progression in the enemy"; the real game is squad mode in the run; "The gun graphics need work. They should really be one of the draws of the game."
- 2026-11-18 03:11Z (in the Enemy lane's thread, on the walls the Trunk sets where it is shot): "This is interesting and I want to play test it, but when it was original suggested, I thought the walls would form protecting the core of the slime or the slime crystals giving them a base of sorts" (built as the Trunk's fort).

## Open

- The origin as the win rule (Milestone 2; the owner, 11-16 04:58Z): designed 11-18 as a sitting lump of the slime's walkers on its home crystal whose death wins the planet ([first design](../../Reports/origin-design-2026-11-18/README.md)); redesigned 11-22 on what was built since: a standing heart on the start crystal from the landing, fed only while that crystal has charge (draining it starves the origin), its death a die-back and the win, the late last stand gathering into it; Direction settled its three questions; built 11-22 on a branch that lands after Milestone 1 ([The origin](#the-origin), [design](../../Reports/origin-design-2026-11-22/README.md)).
- The whole-game review (11-15, [report](../../Reports/whole-game-review-2026-11-15/README.md)): the slime sitting at home was the bare race slime, fixed by shape C (#336); re-filmed on main, planet 3's slime wears two of four pumps to 0 by 3:00. Still open: the drain-and-buy rush reaches 40 soldiers by 2:00 on planet 1 against the live slime; what the enemy does to you planet by planet is now a test (above), awaiting play.
- Mini-boss slimes: hunter, wanderer, sapper, leech, Mortar (planet 4 on) and Pinwheel (planet 3 on) are built and on in the run (Now); each kind's look (its own thread) and the origin at each planet's start crystal (owner 04:58Z) are to come ([report](../../Reports/mini-boss-2026-11-16/README.md), round 3).
- A mortar or artillery building; rescue planets; saving a run.
- Prices, rewards and the goal by depth wait for the owner's playtest.
- The balance review (11-20, [report](../../Reports/balance-review-2026-11-20/README.md)): in the owner's 14 won planets the slime holds at half its peak or more for a median 75% of the planet, then breaks in about 1.4 minutes, so the army's size decides a planet, rush or not (put to him with D7, nothing built). At the clock a planet cut to half its peak was a 1-star win (`Cause::Cap`), the run bot's only planet 3 win on main; the owner's answer (11-20 14:10Z) is a clock that counts up, built the same day (above). On the army he answered that the slime must not grow with it; the options for a squad the slime cannot touch are the balance thread's next job, with the slime-enemy thread. Planet 2 is now the hardest of the three and is not yet measured on today's game.
- The balance review on the build with the origin (11-24, [report](../../Reports/balance-review-2026-11-24/README.md); nothing changed, the proposals went to Direction for the owner): his planets 1 to 4 take 4 to 6 minutes with 0 to 3 soldiers lost even with small squads, so the slime can't reach a squad he steers; a small squad sent at the origin wins planets 2 to 4 in 1 to 2.5 minutes on one map and fails on two (D7); fire on planet 3's plants burned most of the squad in 3 of 7 bot games, once without fire cards; planet 5 is long for its size alone.
- A big-picture review of 11-16 to 11-25 (11-25, [report](../../Reports/review-2026-11-25/README.md)): the slime still can't reach a moving squad and difficulty has come from planet-gated timers; the nightly bot wins planets 1 to 3 with a plain rifle and no buildings; next steps lead with slime pressure from its own fields and a threat audit.
- A review of 11-26's strength changes (11-26, [report](../../Reports/review-2026-11-26/README.md)): the run bot (rush, never builds) wins star-map step 6 Fair 0 of 6 times after `blows`, levels and the mini-boss ward, against 6 of 6 that morning; the slime is tougher but still does not come for the squad, and energy still goes unspent.
- Its step A (11-25, the owner's order "a then c ... then b"): a [threat audit](../../Reports/review-2026-11-25/threat-audit.md) (five comeback events read one "squad is winning" signal; the body's own reach is about 5 cells past the guns) and a Lab brief for a body that chases; step C: [five ways to choose a route](../../Reports/review-2026-11-25/route-choice.html), the star map with contracts recommended.
- The star map (the owner's pick, 11-25 23:45Z: directions 1 and 4): about 12 steps, two or three planets a step with clearly different difficulties (a curve step below, at, and 1.5 above the depth) paying x1, x1.5 and x2.25, and optional contracts ([brief](../../Reports/review-2026-11-25/route-choice-brief.md)). Not built yet. Directions 2 and 5 kept for later ([future directions](../../Reports/review-2026-11-25/future-route-directions.md)).
- Does any plan beat the plain rifle (review step B, 11-26, [report](../../Reports/strategy-b-2026-11-26/README.md); hearts off, 12 game minutes, his three maps): on planet 2 only the rifle won all three, on planet 4 only the lure plan (pumps, turrets, a lure) did, so the best plan changes with the planet (3 maps, not significant); no plan wiped planet 6 out in 12 minutes, the first thing to check on the new win rule.
- A breather planet around planet 6 (the planet review, 11-15): the owner judges the pace in play first (02:17Z, via the levelgen thread).
- A tower defense mode, "Hold the Beacon" (the owner, 12-01 00:43Z; [report](../../Reports/tower-defense-2026-12-01/README.md)): built as the main menu's Endless mode (his 01:03Z "Endless mode in the menu for now. Maybe it becomes a planet later on"), not a star-map planet; see [the endless mode](endless.md); its shop between waves (a free card each wave, the store every five) is the run's shop opened over the paused game.
- The core world with C: 364,924 walkers, frame p95 12-14 ms on the 1070 (planet 1 4.6 ms) and a 12 s head-start pause before landing; kept until play says otherwise.
- A whole-game review and roadmap (12-10, [report](../../Reports/roadmap-2026-12-10/README.md)): none of Milestone 2's exit tests is met or re-measured since 11-28, and nothing past step 6 has been played on the twelve-step map; world detail on Auto stays at its 40% floor in the window (its step-up rule wants frames under 16.0 ms, vsync feeds 16.7). Proposed to the owner, not decided: five standing lanes, steps 1-6 finished by Dec 23 with a tell and a counter for each slime's front, Milestone 2 measured Jan 7, Hold planets and a home-world finale designed in December and built in January.

## Soldiers train before they join (2026-11-28)

On every planet of a run a bought soldier trains for 6 s before it joins (`run::RECRUIT_TIME`, `Rules::recruit_time`; the owner, 2026-11-28 17:07Z: "recruiting new soldiers should have a build time. Let's start with 6 seconds per soldier. Of course you can queue multiple at once"). Buy pays at once and the squad you command trains the soldier (the lowest live squad with none commanded; `Game::trainer`). Since the owner's 22:10Z ask ("It should be clear who is building the soldiers/what unit they get added"), each squad trains its own queue, one at a time, and squads train at once (`Game::training`, `Game::train`), each slower the more squads train so splitting to recruit gains little (`Rules::recruit_share`, 0.8: 2 squads 1.15x the army's pace, 4 squads 1.32x; owner 22:47Z: "maybe splitting is a little faster but not enough that it is worth cheating"): a split leaves the queue with the squad that keeps its number, a merge hands it to the squad merged into, and a squad gone hands it to the lowest live squad. Soldiers in training count toward the cap and the climbing price (`Game::army`). Each squad's tile shows "+N" and a blue bar for its first one's progress; the Buy button shows the commanded squad's queue as a wipe and a badge; the top bar's soldier count reads "+N training" ([stills](../../Reports/recruit-training-2026-11-28/README.md)). Staged scenes and films buy with `Cmd::BuyNow`, which skips the training. Outside a run (tests, old modes) the time is 0.

## Harder from planet 2 (2026-11-22)

Harder from planet 2 since 2026-11-22 (the owner won all 8 planets that night losing 0 to 1 soldiers on 7, "Still too easy", then "scale it up. You decide what is best"; planet 1 unchanged): raids at least 35 s apart (45 on planet 1), the strikers' cap grows with an army past 24 to 2.5 times, mini-bosses tougher by the planet (weakest grade's armour 4 to 10, bite up, three at once from planet 6), and the soldier's price climbs 1/40 for each soldier alive over 30 (`Rules::soldier_step`; 2x at 70). All in `run.rs` rows, each its own "what is new" line.

Sooner from planet 2 since the evening of 2026-11-22 (his next run won planets 1-4 in under 5:02 with 14 to 35 soldiers and met 0 to 3 raids, since the first was drawn at about 4:00): the first raid at about 2:00 and the next about 100 s apart (`RAID_FIRST`, `RAID_EVERY`; 4:00 and 150 s on planet 1), and a touching walker bites 2.5 instead of 2 (`DRAIN`; since 2026-11-28, the owner's card "Both", it climbs from 2 on planet 1 to 4 on the core world, and a run's soldier lands with 70 health, `SOLDIER_HP`, not 100). Mini-bosses then: grade 0.2 to 0.7 on planet 2, pace 1.2 to 1.5 times the slime's, broken under 20% (12% by planet 8) of their first members instead of 30% (`BossRules::for_depth`). A raid's marchers take 2 blows on planet 2 up to 8 on the core world (since 2026-11-26; 2 to 4 before) until the march meets the squad or its target (`RAID_ARMOUR`, `RaidRules::march_armour`; the owner: tougher slime has a better chance of reaching the soldiers). Since 2026-11-26 (the owner, 08:40Z: "You can make raids stronger too") the gap falls from 100 s on planet 2 to 70 s on the core world and a raid takes 0.15 of the slime on planets 1-2 up to 0.3 on the core world (`RAID_SIZE`, `RaidRules::size`).

The Lab tried a counter to planet 4's armoured march from the slime's own food rule (11-24, its branch only): a hungry marcher on a charged crystal leaves its march and eats. A still squad of 8 lost no one to planet 4's marches on three seeds with mini-bosses off, so the rig had no march wall to counter; feeding did starve a wanderer heading for a crystal on one seed ([march counter](../../Reports/lab-march-counter-2026-11-24/README.md)). Tried as a wanderer counter on planets 4 and 7 (every mini-boss a wanderer), no bait squad was wiped against 2 of 6 off, and the wanderer broke on a charged crystal in 3 of 6 ([crystal bait](../../Reports/lab-crystal-bait-2026-11-24/README.md)). Settled on planet 7 with a placed wanderer on six seeds, draining the squad's own crystal beat leaving it as bait (65 soldiers at the boss's end against 48, one wipe against none, that one by another road), since a wanderer starves on the crystals on its way, not the squad's ([bait or drain](../../Reports/lab-bait-trade-2026-11-24/README.md)).

For run variety (Milestone 2's test 2), the Lab built three planet twists a run could roll, each a minute's change to the slime's own numbers (11-24, its branch only): a cold snap (its step at 0.3: streams break into beads and stall), night (sensors reach 2.5 times as far: thick roads to food and the squad) and wind (each step pushed downwind: the body leans one way). Each shows within 30 s on planet 1 and changes no outcome there; it recommends wind and the cold snap, each with a card line ([planet twists](../../Reports/lab-twists-2026-11-24/README.md)).

For step A of the 11-25 review the Lab built the hunt (11-26, its branch only): the slime smells where the soldiers stood over the last 20 s, older places weighing farther, so it follows the squad's path and stops on a cold trail. On planet 2 with the scheduled threats off the body pours after a kiting squad of 15 (more walkers killed on 6 of 6 seeds), but no kiting squad lost a soldier, with 15 or 6 rifles, since the body arrives down one corridor into the guns; it recommends keeping it as the reach and next making the body mass before it comes in ([the hunt](../../Reports/lab-hunt-2026-11-26/README.md)).

For a planet goal other than the heart, the Lab built a rescue (11-24, its branch only): three soldiers hidden deep in the slime behind a ring of doors it gnaws, found when reached, then walked home at a wounded pace their squad keeps to, while the strikers turn on the march. On planet 1 an early rescue won in 1:19 to 2:30, a late one lost all three on the march, and greedy and idle lost when the ring gave way or the hiding ran out. Timed on the GTX 1070 with the heart win dropped, planet 3 with two dug-outs plays 4 to 6.5 minutes and is won early or late; planet 4's bot dies to the Swarmer before it can try, and planet 5 is won only by an early rescue with the alarm off. It recommends building it for planet 3 first ([rescue planet](../../Reports/lab-rescue-2026-11-24/README.md)).

## Sources

- [balance review](../../Reports/balance-review-2026-11-20/README.md), *Findings*.
- [balance review, 11-24](../../Reports/balance-review-2026-11-24/README.md), *Ranked findings*.
- [march counter](../../Reports/lab-march-counter-2026-11-24/README.md), *Results*.
- [planet twists](../../Reports/lab-twists-2026-11-24/README.md), *Recommendation*.
- [rescue planet](../../Reports/lab-rescue-2026-11-24/README.md), *Recommendation*.
- [the hunt](../../Reports/lab-hunt-2026-11-26/README.md), *Recommendation*.
- [crystal bait](../../Reports/lab-crystal-bait-2026-11-24/README.md), *Results*.
- [bait or drain](../../Reports/lab-bait-trade-2026-11-24/README.md), *Results*.
- [report](../../Reports/roguelike-run-2026-11-14/README.md), *What was built*.
- [arranging the gun](../../Reports/gun-order-2026-11-14.md), *What was built*.
- [the gun range](../../Reports/gun-range-2026-11-15.md), *What was built*.
- [the gun range box](../../Reports/gun-range-box-2026-12-01/README.md), *What was built*, *Films*.
- [the whole-game review](../../Reports/whole-game-review-2026-11-15/README.md), *Re-check on main after the review*.
