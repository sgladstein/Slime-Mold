---
title: Larder, the mould as the enemy (Larder World)
kind: design
status: open
updated: 2026-11-27
sources:
  - Reports/bug-sweep-2026-11-14.md
  - Reports/build-flow-2026-11-14/README.md
  - Reports/cloud-plan-2026-11-14.md
  - Reports/fed-mould-2026-11-13/README.md
  - Reports/flinch-2026-11-15/README.md
  - Reports/free-camera-2026-11-15/README.md
  - Reports/gpu-readout-2026-11-12.md
  - Reports/gun-tinder-2026-11-17/README.md
  - Reports/larder-build-plan-2026-11-11.md
  - Reports/larder-buildings-2026-11-12.md
  - Reports/larder-campaign-2026-11-12.md
  - Reports/larder-crater-2s-2026-11-14.md
  - Reports/larder-economy-2026-11-12.md
  - Reports/larder-m1-2026-11-11.md
  - Reports/larder-m2-2026-11-11.md
  - Reports/larder-m3-2026-11-11.md
  - Reports/larder-maps-2026-11-11.md
  - Reports/larder-playtest-fixes-2026-11-14.md
  - Reports/larder-shot-sink-2026-11-12.md
  - Reports/larder-wading-2026-11-13.md
  - Reports/larder-world-roadmap-2026-11-11.md
  - Reports/levelgen-review-2026-11-15/README.md
  - Reports/life-gpu-2026-11-11.md
  - Reports/mould-shooter-2026-11-11.md
  - Reports/narrow-squads-2026-11-15/README.md
  - Reports/pump-economy-2026-11-15/README.md
  - Reports/raid-march-2026-11-18/README.md
  - Reports/raid-ramp-2026-11-18/README.md
  - Reports/raids-2026-11-15/README.md
  - Reports/resume-build-2026-11-15/README.md
  - Reports/rts-research-2026-11-10.md
  - Reports/sim-use-2026-11-17/README.md
  - Reports/sim-use-2026-11-17/b-provoke-still.md
  - Reports/sim-use-2026-11-17/c1-dry-burns.md
  - Reports/sim-use-2026-11-17/c4-fire-alarm.md
  - Reports/sim-use-2026-11-17/c4b-fire-shy-sprawler.md
  - Reports/sim-use-2026-11-17/c5-gas-ignites.md
  - Reports/sim-use-2026-11-17/e1a-crust.md
  - Reports/sim-use-2026-11-17/e1b-c2-crust-effects.md
  - Reports/sim-use-2026-11-17/e2a-setting.md
  - Reports/sim-use-2026-11-17/e2b-bulwark.md
  - Reports/sim-use-2026-11-17/e2b-look.md
  - Reports/sim-use-2026-11-17/pack-films.md
  - Reports/sim-use-2026-11-17/s1-unit-paths.md
  - Reports/sim-use-2026-11-17/s2-far-smell.md
  - Reports/sim-use-2026-11-17/step0-scar-on-gpu.md
  - Reports/soldier-controls-2026-11-12.md
  - Reports/species-gpu-2026-11-11.md
  - Reports/squad-mode-2026-11-14/README.md
  - Reports/surge-2026-11-15/README.md
  - Reports/turret-growth-2026-11-16/README.md
  - Reports/units-read-2026-11-14/README.md
  - Reports/wall-sides-2026-11-16/README.md
  - Reports/walls-2026-11-16/README.md
  - research/sources/creeper-world-2025.md
code:
  - BigParams::flinch
  - BigParams::sand_keep
  - BuildRules
  - Cmd::Send
  - Core
  - CoreKind
  - Dish::fire
  - Dish::step_cost
  - Engine::record_count
  - Engine::record_share
  - Engine::set_squad
  - Game::begin_step
  - Game::build
  - Game::door
  - Game::drop_offs
  - Game::eaten
  - Game::elbow_room
  - Game::ground
  - Game::hungry
  - Game::income
  - Game::lob_line
  - Game::pump_draw
  - Game::raise
  - Game::raise_left
  - Game::raise_secs
  - Game::rim
  - Game::send
  - Game::settled_ticks
  - Game::standable
  - Game::take_share
  - Game::time_surges
  - Game::wall_home
  - Game::with_tier
  - GpuWorld
  - GpuWorld::frame_start
  - MapBuild
  - Marks::pump_rig
  - Params::light_weight
  - Params::pieces
  - Params::wound
  - Rules::broken
  - Rules::core_pull
  - Rules::crater
  - Rules::crystal_solid
  - Rules::drain
  - Rules::elbow
  - Rules::funnel
  - Rules::home_dry
  - Rules::sink
  - Rules::surge_food
  - Rules::wade
  - Tier::core
  - Tracker
  - View::set_alive
  - crowd_holds
  - distance_map
  - larder_world::Game
  - race_params
  - race_settings
  - squad::Frame::crater
  - squad::Frame::sink
  - squad::UNITS_MAX
  - squad::frame
  - squad::over_wall
  - squad::sink
---

# Larder, the mould as the enemy (Larder World)

## Now

**Larder World is the line all Larder work now goes to** (owner, 2026-11-11
14:06Z: "Put everything into the world version"): a squad in a persistent
world on the GPU big dish, energy crystals that run out, several mould
species. Six gated phases, W0-W5
([roadmap](../../Reports/larder-world-roadmap-2026-11-11.md); live doc
https://claude.ai/artifact/1N2NHKefAzKxUMZcr3ktjJ), replacing M4-M6 below.
**Done:** W1a, the world's fields on the CPU big dish (PR #64); W1b, the
same fields on the GPU engine; W2a, the squad's hooks (PR #74); W2b, M3's
rules on the world, on the CPU and the engine; WM1, designed
[maps](maps.md) loaded on both.
**Playable:** `cargo run --release --bin larder-world -- map=fork` (W2c's first cut: the real rules on the GPU world, on a map). `mouldgpu`'s Q squad is the UI's stand-in, with no rules. **Smoke tests (CI, 2026-11-12):** `the_window_plays_every_mission` and `the_window_takes_every_command` play every mission file and `hand=every` (each command on the card pressed each game second) for 60 game seconds through `larder-world -- bench`, at scale 1 with the sound on tape, on CI's software Vulkan; a new mission file or card command is covered without a new test. Keep them green. **Rounds** (2026-11-12): `-- rounds=trap` starts the squad with a loadout of cards on its shots and H cycles the loadouts in play; gas and germ cards wait for the GPU port ([report](../../Reports/rounds-2026-11-12.md)). **Bullets** (11-13): shots fly at `Rules::bullet_speed` (45; `bullet=0` in the window for the old rays), with the pierce and split cards on top.
**Squad mode** (own pages: [squad mode](squad-mode.md), [economy](economy.md), [guns](guns.md); owner, 2026-11-14 04:08-04:49Z, a separate mode: `larder-world mode=squads`, or Control: squads on the start menu's options; the default in the window since 2026-11-15 07:57Z, "squad mode is default mode", with `mode=rts` or Control: rts for the RTS round, and the campaign's missions still RTS). You steer one squad with WASD and it volleys at the cursor while you hold the left button. Squads split, merge and switch, and the one you control fires twice as often with a 1.4x strike. In this mode the bottom middle panel shows a tile per squad (hotkey, soldiers, state); a click takes command, and Split and Combine sit on its header line (owner 08:22Z, 08:48Z). There is no larder in this mode: each crystal is drained into the bank or guarded for 1/120 of its charge left each second (`Rules::squads`, `Rules::larder`, `Rules::guard`; [report](../../Reports/squad-mode-2026-11-14/README.md), [page](https://claude.ai/artifact/JVSTNATVeyXGivTGoT9HU7)). After the owner's playtest (08:01Z) a squad steered into rock or the map's edge no longer waits there for good, and each soldier takes the nearest free place in its formation, which for a blob or ring no longer turns with the cursor (`Game::rank_squad`; [bug sweep](../../Reports/bug-sweep-2026-11-14.md)). The command card's keys now come before the squad's own: split is Y, join is J, the wheel zooms about the squad and Ctrl + wheel switches squads; the camera's follow keeps the squad in the middle of the view, and a step a command finishes keeps its shots on screen (`App::catch_up`). A squad sent past a dead end now walks round it, and a wedge or line no longer waits for its own tail (`Game::shape_off`). From the owner's 15:06Z notes: a squad draining or building with slime near posts a third of itself as guards (Guards: none, some, more; key I) on thin ground toward the slime, and its workers make up most of their work (3 of 8 on guard cost 22.5%); a squad told to heal (Heal, key L; owner 2026-11-15 07:41Z: "Healing should be a specific action", it was automatic until then) stops and heals for food from the bank, fully in 10 s by a held crystal and in a minute elsewhere; Shift + right click queues a squad's orders; Combine and Link work only while squads touch, and a link of squads is commanded as one (`cover.rs`, `Cmd::SquadQueue`, `Cmd::Link`). After the owner's 20:12Z playtest the controlled squad draws one line from its middle through its order and every queued one (red for attack-move), and WASD pans the camera while the game is paused ([report](../../Reports/order-lines-2026-11-14/README.md), [page](https://claude.ai/artifact/4bbZ1NXACyVKnbXfxgkuXR)). If the controlled squad of a link dies, control passes to the rest of the link (a soft-lock until 11-15; [bug check](../../Reports/bug-check-2026-11-15/README.md)). **Esc lets go of the squad** (owner 2026-11-15 02:58Z; also Let go on the squad panel's header): nothing is controlled, each squad keeps its orders, fires and guards on its own, every tile says AUTO and every squad on the map "N auto", WASD pans the camera unpaused, and a second Esc opens the menu; a click on a squad, its tile, its number or Space takes command again (`Cmd::Active(u8::MAX)`, `SquadInput::free`; a soldier bought meanwhile joins the lowest live squad; [report](../../Reports/free-camera-2026-11-15/README.md)). A squad that meets ground narrower than its formation (a bridge, a door) funnels: it tapers into a column along the way it came, queues through and forms up past the gap (`Rules::funnel`, on; owner 11-15 03:00Z). For 24-32 soldiers at straight gaps the worst knot falls from 8-14 others within a gap to 6-8, at 0.6-1.6 s more to cross ([report](../../Reports/narrow-squads-2026-11-15/README.md), [page](https://claude.ai/artifact/Pa4SQzNxAAp9WSTrikKZfS)).
**On the 1070** (2026-11-12): with a step's ticks spread over the frames until the next, the Fork at scale 8 and 100,000 walkers draws every frame in 5.5 ms (p95 6.62 against 20.39), under W2c's 10 ms; the squad's unit passes are no longer a cost ([report, *On the GTX 1070*](../../Reports/gpu-readout-2026-11-12.md)). The GPU keeps the one-walker-a-cell rule while the start walkers are at most half the agar, as the CPU census does, and says when it drops it (`gpu::crowd_holds`; [report, *Two GPU fixes*](../../Reports/gpu-readout-2026-11-12.md)). The census on both engines (`larderworld census gpu=both`, `campaign gpu=both`) finds no bias over 32 seeds and five hands; the Rim mission's leak on the GPU is open (3 of 4 seeds hold, against 4 of 4 on the CPU). The maps' soil plays on the GPU since 2026-11-12. A stalemate now scores the charge taken and the mould's size (score v2).
**Buildings, built 2026-11-12** ([report](../../Reports/larder-buildings-2026-11-12.md), [page](https://claude.ai/artifact/Xutp7S9tyPoz4ghxhaCSrj)): turret, lure, pump, outpost and wall as one `Building` type, each a still unit of the squad frame (one pass on both engines, twin-tested; `squad::UNITS_MAX` 64 to 96). The window's build page is Q. Placed as ghosts that soldiers raise (`Order::Build`, `BuildRules::raise` 8 s for a lone builder; idle soldiers in range take one up; [controls report](../../Reports/soldier-controls-2026-11-12.md)): the turret plans pay most for it. Builders walk straight at the ghost and raise it from `BuildRules::reach` (6 cells) on the side they came from, none past it or on it; a wall's builders stand on the side their squad came from since 2026-11-29 (owner 06:37Z: "the solider should always stay on the side that they approach the build site from"; from 11-16 to then they, and its squad's guards, stood on its home side, the side with less slime or else the landing's (where a builder's spot there is rock, the nearest open one along the wall; [walls report](../../Reports/walls-2026-11-16/README.md))), and it waits up to 4 s at 99.5% for its footprint to clear, so nobody is left with the slime (owner, 2026-11-16 01:45Z; `Game::wall_home`, [report](../../Reports/wall-sides-2026-11-16/README.md)), the slime eats a standing wall cell by cell in the simulation (`wall_hp` 400 a fine cell, 1 a bump) and cannot cross it until a hole is through: a ring round a squad on planet 1 let slime in 90 s after contact at 2 cells and about 290 s at 4, and at 8 cells lost a quarter in 8:00; eaten cells are rubble, ground, drawn as gravel with the slime over it since 2026-11-16 (before, rubble drew as a low wall over the slime, so the slime seemed to climb over walls; [report](../../Reports/walls-2026-11-16/README.md)); soldiers go through their own walls by doors and walls thicken (owner's picks, 2026-11-16 14:24Z and 14:25Z; [report](../../Reports/walls-2026-11-16/README.md)): a door (`Game::door`, build page, G) is a stretch of wall that stays wall to the slime (bitten at a wall's pace) and to shots (owner, 2026-11-17 03:08Z: bullets do not pass doors), and is ground to soldiers (`Game::ground`, `Game::doors`), cut at once when drawn along a standing wall or raised like a wall across a gap, drawn as a timber grate; Thicken on a wall's card (`Game::upgrade`) adds a band of its width on its home side, 2, 4, 6 then 8 cells, each at the wall's first price, and the doors in it thicken with it; turrets see and shoot over walls (rock and water still block) while soldiers' guns stop at walls and doors, and thrown tools land over walls (owner, 2026-11-16 19:50Z; `UnitIn::over`, `ShotIn::over`, `Game::lob_line`, `squad::over_wall`, the GPU's `OVER` bit; filmed, a turret ring held 646 of 646 wall cells to 3:00 against 335 without; [report](../../Reports/walls-2026-11-16/README.md)), and Shift queues builds, on one builder when nobody is selected (owner, 2026-11-14 08:10Z; [report](../../Reports/build-flow-2026-11-14/README.md)); an unfinished building can be called off for its whole price back (`Game::unbuild`; since 2026-11-15 by clicking it and the card's Call it off, Del) and a standing one pulled down for half (`Game::demolish`; owner 2026-11-15 21:37Z: half back for a demolish, all of it for a part-built one called off), and a ring shows the build reach while placing. A right click on an unfinished building (or its build card's click on it again) sends the squad back to finish it, with nothing placed or paid again (owner, 2026-11-15 07:50Z; `Game::unfinished_at`, [report](../../Reports/resume-build-2026-11-15/README.md)). A building may be ordered anywhere (owner, 22:06Z; `BuildRules::anywhere`): with nobody selected the nearest free soldier walks out (`Cmd::Send`) and goes back to its order after, and the ghost stays faint with a bar and the seconds left until it stands (`Game::raise_left`; [controls report, part 4](../../Reports/soldier-controls-2026-11-12.md), [page](https://claude.ai/artifact/JX94pzk5N7T9Ec7EGMWbGa)). Soldiers can't stand on a crystal with charge left (owner, 14:43Z; `Rules::crystal_solid`): they harvest, bank and build from its rim, and the solid disc shrinks with the charge so they eat in from the edge ([controls report, part 3](../../Reports/soldier-controls-2026-11-12.md)). On the baseline with craters, 8 s builds and core defence (main 9f5e4a4), buying soldiers beats building on the race world (army best on 22 of 32 seeds), while ring and guard turrets are best on the nest, where army falls below idle: the best plan changes with the map. No scorcher (owner, 04:46Z). **Pumps are the main income since 2026-11-15** (owner: draining the biggest crystal by hand gave "a full squad of 40 within the first 30 seconds"; [report](../../Reports/pump-economy-2026-11-15/README.md)): with no larder a soldier drains at a fifth of `Rules::harvest` (`Rules::hand` 0.2); a pump snaps onto its crystal's middle, draws 1/150 of the crystal's starting food a second (at least 5, `BuildRules::pump_share`, `Game::pump_draw`), so bigger crystals pay more, never drains it (owner, 2026-11-15 17:14Z; only the slime eating the crystal stops a pump, `Game::pump_flows`), and takes two upgrades (`Game::upgrade`, `Cmd::Upgrade`: 400 then 800 food, each 1.5x the draw and 1.25x the food per charge); it is drawn as a steel rig built round the crystal (`Marks::pump_rig`). The food readout's rate is income only (`Game::income`), never negative; every cost leaves the bank at once. The siren (2026-11-12) calls with the alarm through the toolkit's burst: a Swarmer floods to it (8 of 8 seeds at 20 s), the plain mould ignores it; a flinching slime (shape C since 11-15) reads the call at -1, but a siren standing in it on the Fork is worn down as fast ([flinch](../../Reports/flinch-2026-11-15/README.md), *Smoke checks*).
**Campaign (W5), designed and approved 2026-11-12 04:44Z, eight missions built by 11-14:** eight missions on the v2 maps, each one verb against one tier, shown to the player as a goal sentence and bar with one to three stars, with a no-soft-lock rule and a dead-time measure; only unlocked verbs carry between missions ([design](../../Reports/larder-campaign-2026-11-12.md)). The mission layer (`mould::campaign`) and missions 1-3 are built: `larder-world -- mission=1-landfall` plays one, and `examples/campaign.rs` is its census ([report, *The mission layer, built*](../../Reports/larder-campaign-2026-11-12.md)). Tuned on the plain mould (four seeds): the AI meets missions 1-3 in 2:31-2:48, 1:42-5:31 and 10:00-11:41, idle and random never; mission 3 does not yet need walls, and missions 2-3 are scored on both engines since the GPU world reads its mould grid (#101) ([report, *Missions 1-3 tuned*](../../Reports/larder-campaign-2026-11-12.md)). In the window the Rim mould trails out the north-east gap by 5:00 on seed 1 ([pictures](https://claude.ai/artifact/Pu2j5ComXhUPTAMv4MyMRJ)), yet the GPU census holds that seed (peak leak 0.050, inside the 5% allowance): the trail is 2-5% of the walkers spread thin (at most 3 in a 4 x 4 bin), so the goal line now says the share outside against the 5% allowed ([report, *What the player sees outside the Rim*](../../Reports/larder-campaign-2026-11-12.md)). On the real tiers with craters (census v8, seeds 1-8): Landfall the AI 40/40, idle and random 0; First contact now asks to retake the Drifter's home crystal, which never leaves it (strike 8/8 by wiping it, the rest 0); The gaps uses a thick-mould leak rule (no 4 x 4 bin outside with 16+ walkers), and walling the gaps holds 24/24 while every other hand holds 0/56 ([report, *Missions 1-3 on the real tiers*](../../Reports/larder-campaign-2026-11-12.md)). On the 1070 at 32 seeds both engines agree on The gaps: walls hold 32/32 on each, every other hand 0/32; the GPU wipes an unwalled squad slightly sooner (claim 24-8, p 0.007, median 25 s), and on Landfall too (claim 32/32 at 1:08 on both, idle and random 0) ([report, *The gaps and Landfall on the CPU and the 1070*](../../Reports/larder-campaign-2026-11-12.md)). On the drifting, headless Drifter (#133, #143, #164) First contact is now "Break the Drifter: cut it below a tenth of its size" (`goal shrink 0.1`, peak counted after 1:00, so no straggler hunt); measured as a wipe (`shrink 0`), strike 4/4 at 7:17-8:01, random 2/4 (a Drifter tuning note), claim and idle 0 with bars at 0.33 and 0.06; goals about crystals it took never started, because it leaves home only when provoked ([report, *First contact on the drifting, headless Drifter*](../../Reports/larder-campaign-2026-11-12.md)). After the economy (#170), shapes (#174), sink (#181) and hunger-16 (#180) PRs both missions were re-tuned on 4 seeds: First contact with rations off (strike 4/4 at 7:10-7:43, random 2/4 late, claim 0 at 0.49, idle 0), and The gaps as "Wall the gaps: keep the mould inside the Rim for 5:00" (the goal names its one winning verb; design review, 01:33Z) with rations off and the bite halved (walls 3/4, every other hand 0/4); missions set the rules they teach (`rule ration`, `rule drain`). Missions 4-7 are built (census v13, seeds 1-4, two winning plans each, idle and random 0/16 each): Cut the cord (Trunk, rations on, shrink 0.2; strike 4/4, cut+strike 4/4), Kill zone (Swarmer, three middle crystals clear a minute; claim 4/4, kill zone+claim 4/4), The nest (Sleeper, rations off, shrink 0.5; strike 4/4, turrets+strike 3/4) and Spore season, whose "6 of 8 clear" never passed 3 and, after a charge race the design review called dead time, became "keep the spores off your two home crystals for a minute" (census v14: pumps 3/4 and pumps with turrets 2/4, farming alone, idle and random 0/4); after elbow room (#227) the strike plans need 14 and 12 soldiers, and Spore season is now "keep the spores off your landing crystal for a minute" (census v16: pumps and turrets 4/4, farming 4/4, pumps alone 2/4, idle and random 0/4); the scripted building plans moved to `mould::plans`, and `Mission::list` gives the start menu its list ([report, *Missions 4-7 built*](../../Reports/larder-campaign-2026-11-12.md)). Mission 8, Two moulds, is built: your own mould (the gardeners on a designed map, `own_mould::garden_on_map` on both engines) against the Swarmer on the Passes, standing in for the Grudge until its scar is on the GPU; the goal is your mould's share of all the slime, 0.6 held a minute (`goal outgrow`); sowing 3/4, sowing with a lure behind the enemy 3/4, farming alone 3/4, idle 0/4, random 2/4 by feeding its start bank early (a tuning note) ([report, *Mission 8 built*](../../Reports/larder-campaign-2026-11-12.md)).

## Larder World so far

**W1a** (PR #64): crystals that run dry or refill (`crystal_charge`,
`crystal_eat`, `crystal_regrow`), rock and wet terrain, a rectangular world,
and player walls (`build_wall`) that mould pressing on wears down to slow
rubble (owner, 15:24Z: walls must not seal a crystal for good). All on the
big dish, CPU, off by default. Wall health defaults to 400: a whole caged mould breaks out
in 20-30 s, while a passing tube never breaks a wall. (Since 2026-11-28 a run's player walls are weaker, 100 a cell on planet 1 down to 33 on the core world, `run::WALL_HP`, and the wall's upgrade hardens its cells instead of thickening it, `Game::harden`; the owner's card that day, [decisions](../decisions-game.md).) Crystal charge flows
inside a crystal (`crystal_flow` 0.01), so the mould eats whole crystals. (In the run
since 2026-11-21 it no longer empties one: only the squad does,
`crystal_keep`; [growth](../model/growth.md).)
With growth (scratch, no player), charge sets how long the mould lasts, not
how big it gets: charge 512 gives an idle mould about 10-12 minutes of
food on the 512 × 320 world
([report](../../Reports/larder-world-roadmap-2026-11-11.md), *Crystal
sizing with growth*).
Walls leak 0.9 of their scent, so a walled crystal still calls and a growing
mould gets through a ring in about 90 s; sealed, it walked past. Owner,
16:48Z: crystals are hexagons, and gunfire hits the first mould in its path.

**W1b**: the crystals, terrain and walls run on the GPU engine
(`Engine::build_wall`), and one GPU tick matches one CPU tick on nine world dishes, with all 17
planted bugs caught ([report, *W1b*](../../Reports/larder-world-roadmap-2026-11-11.md)).
(Fixed 11-11: a wall built on the GPU with growth on also moved the empty
slots under it, putting cell counts off and closing cells; the wall twin
test now has a growth dish, [species on the GPU, *A wall
fix*](../../Reports/species-gpu-2026-11-11.md).) On the GTX 1070 the world adds 0.25 ms to the frame at 1024 × 640 (1.73 to
2.11 ms). **W2**, Larder in the world, is planned in three steps: engine
hooks, M3's rules as a game layer, then the window ([report, *W2
plan*](../../Reports/larder-world-roadmap-2026-11-11.md)). **W2a** is
built (`mould::squad`, `Engine::set_squad`): shots stop at the first
cell that looks like slime (trail for 26/255) or at a wall, and strike a
disc; soldiers lay smell; each unit reads its touch and its densest block
in sight, and harvests crystal charge. One GPU frame equals the CPU's
exactly. On the 1070, 8 to 40 units add 1.0-1.5 ms a frame, mostly the
units pass running one thread a unit; W2c cuts it. A hit lays a tier's
alarm on the GPU too ([life on the GPU](../../Reports/life-gpu-2026-11-11.md)).

**W2b** (`mould::larder_world`, `gpu::larder_world`): M3's squad on the
world. Soldiers harvest crystal charge and carry it home, buy, fire, build
walls, and lose food at the larder to the mould. The game runs on the CPU
race world and on the engine, which takes `scale` engine ticks a game tick
to match the CPU's fine steps; a GPU test plays both for 20 s and they stay
within 8%. The first census found soldiers stuck behind rock firing into it
(13 kills from 80 shots), so soldiers now walk on a distance map and fire
only along a clear line (1,282 kills from 200 shots on the same seed).
Since 2026-11-14 the maps are built a slice a step (`MapBuild`,
`Game::pump_maps`: 131,072 cells a step, a 6x planet's map in six or
seven steps), a soldier waits for a new one, a squad's slots share one, and
a wall going up leaves the old maps walked until each is rebuilt: a game
step's max at 6x went from 186 to 12 ms ([report, *Walking maps at
6x*](../../Reports/levelgen-2026-11-14/README.md)). Since 2026-11-15 a
steered squad takes any map within `STEER_NEAR` of its moving goal, the
cache holds 34 maps at 6x, and a map being built when a wall goes up
finishes and then goes stale: a squad steered round rock at 6x gets past
in 16.4 s (never in 60 s before) ([report, *The technical findings,
fixed*](../../Reports/levelgen-review-2026-11-15/README.md)).
On held-out seeds 5-20 idle and random lose on 16 of 16 and farm and wall
beat both 16-0; no hand wipes the mould, a farm holds 27-64% of the
contested crystals at the cap, one wall adds nothing over farming, and a
rush kills about 900 walkers and then dies, within 36 s on 10 of 16 seeds.
**Score v2** (2026-11-12, [report, *Score v2 and the dry crystal*](../../Reports/larder-world-roadmap-2026-11-11.md)):
a stalemate scores the squad's share of the charge taken over the game
(`Game::take_share`) and the mould's size against its start. The gate holds
16-0 under it, a carrier leaves a dry crystal and holds at the larder
(`Rules::home_dry`), and the farm hand, which had stood on emptied
crystals, now harvests twice the food and kills five times the walkers.
**Playtest fixes** (2026-11-12, [report, *Playtest fixes*](../../Reports/larder-world-roadmap-2026-11-11.md)): after
the owner's first playtest, shots are free (`Rules::price` 0, the fire
rate the only limit), and soldiers smell like prey (`Rules::smell` 0.5 over
`smell_r` 2 dish cells). A mould that turns from fresh gunfire (the alarm
the shots lay read at -1, `larder_world::FLEE_WEIGHT`, an opt-in) carves
the hole the owner asked for, 102 dish cells after 20 s of four soldiers'
fire against 29 ([page](https://claude.ai/artifact/5wQ3xSk8pBN6uig1rxKd4R)),
but as the default it failed the gate: random held the core, which the
mould no longer defended, and wiped the mould on 12 of 16 seeds. Without
it the gate holds on the race world (32 seeds), the Fork and the Rim, but
strike beats every plan (farm 28-4) with food left unspent. **The hole
from the crater** (PR 2, [report, *The hole under fire*](../../Reports/larder-world-roadmap-2026-11-11.md)):
each hit lays the toolkit's crater on its strike disc for `Rules::crater`
10 game seconds (CPU and GPU), where the trail keeps a tenth a step, and
a walker standing in a crater still stops a shot. Four soldiers' fire
leaves a hole of 60 dish cells after 20 s against 29 without it (8 of 8
seeds), kills 741 walkers against 163, and the hole closes over about
10 s once firing stops. The gate holds (race 32 seeds, the Fork, the
Rim): every plan beats idle and random under Holm and strike no longer
beats farm (20-12, n.s.); random wiped the mould on 7 of 32 race seeds
against 2 without craters (p 0.06). On the second block (race 201-232)
no plan beats random after Holm with craters (20-12 to 23-9), against
farm's 25-7 without them, and random wiped the mould on 11 of 32 against
5 (7 seeds only with craters): holes that don't refill let a careless
squad clear and hold the core. At #122's build time (raise 8) the
building hands still beat idle 32-0 and random 25-7 on race 5-36. Ruled 11-12 11:16-11:22Z: craters stay on,
and core defence is the next PR, ahead of running costs. The round
holes read as stamps to the designer and the graphics thread, so two look
switches, both off, went on the page blind for the owner to pick from:
`Rules::spread` (a smaller strike, scattered, at the same kills) and
`BigParams::scorch_cone` (a soft-edged crater); neither moves the hole
beyond chance. **The core fights back** (PR 3, [report, *Core
defence*](../../Reports/larder-world-roadmap-2026-11-11.md)): a soldier
within twice `core_r` of the core smells like a lure (`Rules::core_pull`
8, a lure's strength, over `lure_r`), so the hub closes over a squad
standing in it. Over both seed blocks random wiped the mould on 5 of 64
games (18 without) and every plan beats random after Holm on both
(201-232 had none without); farm, wall, fort and idle play the same
within chance; strike still takes the core on 12 (13 without) and a rush
that fails loses its squad on 8 of 10 (201-232). The core is a `Core
{ kind, secs, pull }` a tier can set (`Tier::core`, read by
`Game::with_tier`): `Fixed` or `Headless` (only a wipe ends it). A
third kind, `Regrow { starve_secs }` (a fallen core grew back unless the
body starved; [report, *A core that grows back*](../../Reports/larder-world-roadmap-2026-11-11.md)),
was built for the Trunk in PR #163 and taken out in PR 4 after the
owner's no-king ruling (2026-11-12 20:21Z: "remove the king rule ...
Headless"; [dead end](../../Reports/dead-ends.md)). The core rule is not what holds
farm, wall and fort to the cap: without it (`core=headless`, race 5-20)
they stalemate in 16 of 16 games as with it, and the player wins 2 of
112 games instead of 6. **No king since 2026-11-12 20:21Z** (owner: "remove the king rule ... Headless"): `Core::of` is `Headless`, so every mould, tiers included, makes walkers while it has food, and holding its home stops nothing; the home keeps its pull (the Sprawler's is 0), and the window shows no core ring. A walker weighs `Rules::mass` (5,000 / the start walkers at scale 2; 1 by default; 0.2 on shape C) only on the larder's and an outpost's steal and a building's wear, so there a denser mould is the same body cut finer; the owner's shape playtest (`larder-world -- shape=a..e`) uses it ([report](../../Reports/slime-questions-2026-11-12/README.md)). Everything else counts walkers whole (the integration thread's audit, 2026-11-13; each reader carries a comment saying which, and `walkers_count_whole_on_soldiers_and_by_mass_on_the_larder_and_buildings` runs them at mass 1 and 0.2): the bite and wading on a soldier (owner rulings), presence rules (Defend's fire, a held crystal, core or larder, the AI's retreat), the aim, shot stops and kills, upkeep, and ratios (score size, the broken mould, mission shrink goals). The sound's kill weight and the view's body thickness scale by density by their own laws. The player AI's body reads (`dare`, `HELD`, `wall_alarm`) are whole walkers against numbers set on the 5,000-walker mould, so on C they trip at about a fifth of the thickness; that is the AI thread's to retune. **The broken mould** (2026-11-12, after the owner's D playtest): under 3% of its peak walkers its upkeep is 50 times (`Rules::broken`, `broken_starve`), so stragglers off food die within about 25 s instead of growing it back, and the window says so ([report, *Stragglers*](../../Reports/slime-questions-2026-11-12/README.md)). **Shape C shares its food** in the window since 2026-11-13 (`energy_flow` 0.05, the one-body rule; the owner, 22:22Z: "I cannot tell if it is getting stronger by holding the crystals"; picked in the blind A/B, 02:39Z: "Definitely film 1"; a part cut off from every crystal stays whole for 75 s or more, then dies at once; food that fades as it travels (`flow_loss`, off, both engines) halves that wait but still kills it at once, and withering (`wither`, both engines: a part that has heard no news of food for 5 s thins) leaves uncut C unchanged; **a cut-off part of C withers** since 11-13 15:53Z, at 0.01 (the owner picked it from a blind A/B/C, "B is the best but still too fast. ... Lets just double it and call it good. I will have to playtest": 74% of a cut piece left at 20 s, 15% at 90 s; `wither=0` plays without it): fed walkers along the network breed where there is room, so the body swells round the crystals it holds (Fork seed 1, 5:00: 45,237 walkers and 17.1% of the screen against 13,956 and 7.0%). Packing fed walkers two a cell (`fed_crowd`, deleted 11-17) added walkers but not picture, as the look's thickness is full at about one walker a cell ([report and blind A/B](../../Reports/fed-mould-2026-11-13/README.md)). At its peak C's 50,000 slots fill at most 34.8% of a map's open cells at scale 2 (a test holds it to half, `crowd_holds`'s bound on the start); inside the body the one-a-cell rule binds by design, two-thirds to four-fifths of its walkers boxed in ([report, *One walker a cell at the peak*](../../Reports/fed-mould-2026-11-13/README.md)). Strike
still beats farm about 2 to 1 because food doesn't bind. **Wading, and
the cone crater** (PR 3b, the owner's 14:41-14:43Z rulings; [report,
*Wading, and the cone crater by default*](../../Reports/larder-world-roadmap-2026-11-11.md)):
the race world's crater is the cone (look 3; `scorch_cone`, full 150, keep
0; the toolkit's blasts stay flat), and a soldier walks at
`speed / (1 + (touching / wade)²)` (`Rules::wade` 6: half speed with 6
walkers touching, a fifth with 12). **Elbow room** since 2026-11-14 (`Rules::elbow` 1.6 touch radii, `Game::elbow_room`; [report](../../Reports/units-read-2026-11-14/README.md)): living soldiers closer than that step apart each frame, at most a walk step at max(wade, 0.5), onto standable ground only, so a squad no longer walks stacked (7 of 9 within one figure before); the sunflower slots widen with it. A census baseline break. **Every walker counts whole** toward wading since 2026-11-13 (the owner, 15:55Z, of shape C: "why are they not way slowing down"; [report](../../Reports/larder-wading-2026-11-13.md), [page](https://claude.ai/artifact/DKoWuDZja5GGeMTUuJFLMR)): counted at C's mass of 0.2, a soldier with 12 walkers on it walked at 86% and with 26 at 57%; now 20% and 5%. Walking in was already deadly since the bite below (eight soldiers dead 5-7 s after contact); the slowed squad lives about 2 s longer because it gets less deep. A rule keeping a soldier's blast off its own touch circle was dropped (the owner, 16:15Z: a soldier rushed while standing still must be able to shoot what reaches it; [dead end](../../Reports/dead-ends.md)). **A unit aims only at slime it can see** (#198): the densest block within its sight with every cell on the line to it agar (`squad::sees`, both engines, to the bit; soldiers, turrets and the garden). Before, the densest block was taken through walls and the game then held the shot, so eight soldiers at a channel mouth by a wall fired 47 shots in 26 s; now 198, killing 486 against 261 ([report, *Aims that see*](../../Reports/larder-wading-2026-11-13.md)). **A soldier walking to a burn line shoots what reaches it** (2026-11-14): a burn point out of reach falls through to its own aim and stance, where it fired nothing before; on C the `volley` squad, wading short of its line, fired 0 shots after its order and now 22 ([report, *A burning soldier shoots what reaches it on the way*](../../Reports/larder-crater-2s-2026-11-14.md)). **A walker's bite on a soldier is 2 health a second at any walker count** since 2026-11-12 (`Rules::drain`; the owner: walking into the slime "should be very deadly"); was 1 x `mass`, which let 40 soldiers stand in C's thickest part and lose none in 60 s ([report, *Thick slime*](../../Reports/slime-questions-2026-11-12/README.md)); buildings keep 1 x `mass` (`BuildRules::drain`). Over both blocks random wipes the
mould on 4 of 64 (5 at #126) and every plan, the rush included, beats
random after Holm; the cone moves no score, and wading mostly slows
random's killing. **Each hit's crater lasts 2 s** (`Rules::crater`) since 2026-11-14, the owner's card pick (01:05Z: "Shorter craters, 2 s", over a crater keeping half its trail and keeping 4.5 s), after playing C (11-12 22:18Z: "The craters last too long"); it was 4.5 s from the owner's 11-12 17:29Z pick from clips of the squad firing into the thick body. On C a hit's hole refills in a median 0.5 to 0.9 s against 1.3 to 3.9 s at 4.5 s, and a shot kills 2-6% fewer ([report](../../Reports/larder-crater-2s-2026-11-14.md)). **A fresh hole is shut to walkers** since 2026-11-21 (`crater_shut` 0.5 in `run::enemy_keys`, GPU only, the Look lane's A2): for the first half of a crater's countdown no walker steps, jumps, senses or is born into it, so the hole holds about 1 s and closes from the rim in (the cone). Only a crater no longer than the guns' is shut: a blast's, a mine's, det cord's or the Blast card's 20 s crater stood as a wall to the slime for 19 s until the review lane's catch the same evening, and now shuts only for about 1 s near its end, as it counts down through the guns' window. Race world, a 6-cell kill: 0 walkers back in its middle until three quarters of the crater, against 4, 10, 16 open; planets 1-3 greedy smoke games kept squad health and kills about level. **The economy** (PR 4; [report](../../Reports/larder-economy-2026-11-12.md)):
**No upkeep since 2026-11-14** (owner, 01:49Z: soldiers must not need feeding; 04:53Z: "There should be no maintenance costs in this game"): nothing costs food to keep. Rations and hunger (`Rules::ration`, `Rules::hunger`, PR 4's economy, #170) and the lure's burn (`BuildRules::lure_burn`) were first set to 0 and then removed from the code that evening (the owner, 20:10Z, still saw upkeep; the `ration=` and `hunger=` keys went with them; `soldiers_cost_nothing_to_keep` holds it; [dead end](../../Reports/dead-ends.md)). Food buys soldiers, walls, buildings, tools and heals (squad mode), and the mould eats it at the larder and outposts. The same playtest's fixes: tools weigh nothing (`KitRules::tool_weight` 0; five tools had filled a soldier selected at the larder, which then turned home from a harvest order), wall builders stand beside the line rather than on it, a soldier in rock or a wall walks out, a goal in one becomes the nearest ground, and paths no longer cut a wall's corner ([report](../../Reports/larder-playtest-fixes-2026-11-14.md)). `Rules::overrun` 20 s is on. Off by default for other threads:
`Rules::reserve`, `Game::stuck`, `Game::density`. **Shots sink in**
([report](../../Reports/larder-shot-sink-2026-11-12.md), [page](https://claude.ai/artifact/4iJTF66gpSNoJxnLgUtyiG)):
a hit's blast is centred on the last slime along the shot's line within
`Rules::sink` strike radii (1) of the first slime it met, not on that
first cell, so fire from outside a body strikes slime all round, while
against a strand it stays on the strand (`squad::sink`, both engines, to
the bit). The owner's 22:06Z playtest found a squad standing in one spot
"barely" hurt a large mass that walking in destroyed; on shape C a squad
standing still on free fire now kills 20.3 a shot (12.6 before), walking
in 47.9 (42.0), so the gap is 2.4 times, down from 3.3.
Since 11-13 a part of shape C cut off from its crystals panics (`panic`
2): it charges a soldier or building within 5 dish cells past the gun's
range (29 at today's 24; `Rules::panic_margin`, since the game designer's
review of the range change, so a squad at full range is still in reach),
or runs for a crystal. Bits a squad's own shots knock off charge it too, and are shot
as they come: in the window the farm squad has 30 soldiers at 2:30
against 33 without. Those bits are mostly lone walkers and make 4-6% of
the squad's bites (CPU, 2 seeds; losses 26 and 24 against 25 and 25), so
panic has no size floor. Four soldiers shoot a 112-walker charge down; a
163-walker piece kills all four in 2 s. Since the game designer's review
the warning creeps at half pace (`panic_creep` 0.5): the piece slides at
the soldiers for about 3 s before it lands, against about 1.5 s, and a
charge at a unit gives up after a 0.5 s dash (`panic_dash` 15), so a
squad that pulls back in time gets clear (5 of 6 seeds at 24 cells,
half a second late) and one that stands does not ([fed mould, *A cut-off part panics*](../../Reports/fed-mould-2026-11-13/README.md)).
Since 11-15 the whole body **surges** too (`surge_every` 900 in shape C,
both engines): every 30 s the slime joined to its crystals within the
same reach of a soldier or building creeps at the nearest for 1.5 s,
then lunges for 1 s at twice its pace. Standing at the edge to shoot is
no longer safe: on the Fork the first lunge took 2 of 9 soldiers by
32.5 s (9 of 9 without) and the second wiped the last 3. A squad out of
reach is untouched, so the surge presses the player only where the body
already is ([surge](../../Reports/surge-2026-11-15/README.md)). Later that
day the surges became **food-driven** (`Rules::surge_food` 150, on;
`Game::time_surges`): a surge comes once the slime has eaten 150 food
from its crystals (the crystals' charge gone less what the units took), at
least 10 s after the last and at most shape C's `surge`, now 1800 steps
(60 s), the longest wait; the engine gets the step through
`BigParams::surge_at`. On the Fork C eats 2.3 food a second at first and
11 by 3:00, so the first surge comes at 43 s and the gaps shrink from 22 s
to 14 s: nine surges in three minutes against the clock's six, each 3-7 s
later with four pumps taking food. A run's planets scale the food with the
level's walkers (`run::surge_food`). On the GTX 1070 the surges' frame
cost does not show, clock or food-driven, and the squad twins pass.
Since 11-15 the slime also **raids** (owner, 20:56Z: a big defense
"just ends with the mold clustering around its own crystals"; 21:15Z:
"Raids is the number 1 option") at random times: since 11-16 each
raid draws its wait from a normal distribution (never under 20 s) and
its size the same way; since 11-18 they are **rare early and often later**
(the owner's play notes, 15:56Z: "Occasionally a raid can happen early in
a session but not every time. and they can happen often later on in a
session, but not right at the begining"; `RaidRules::gap_at`,
`Raids::first_raid`): counted from the landing, the first comes at 4:00
+/- 40 s, or in one game in five at 1:20 +/- 20 s, and the wait falls in a
line from 150 +/- 45 s at the landing to 45 +/- 13.5 s by 10:00, never
under 45 s between two raids since 11-21 (`RaidRules::gap_min`, Direction:
the owner's planet 1 game drew gaps down to 26 s past 10:00, and one raid
took a third of his squad) (until
then 60 +/- 20 s all game and the first about 1:15, so his planet 1 and 2
rounds that day met raids at 1:08 and 0:54; planet 1 of run seed 1 now
raids from 3:15 and its first pump stands to 3:24, against 0:59 and 1:12:
[raid ramp](../../Reports/raid-ramp-2026-11-18/README.md)); the size is drawn (mean
15% of the slime's mass, spread 6%, within 4-40%), at the player's best
pump (owner 01:48Z: raids "regardless", not "so consistent as every 400
food", the rule until then), else a building, else the soldiers, from
beyond the surge's reach (`Rules::raid`, `raids.rs`; `BigParams::raid_*`
on both engines, the squad twin exact). A lure that is on within 40 cells
of the target takes the raid, so a lure ringed by turrets is a kill box
(in a run the calm slime within 60 cells streams to it too since 11-18,
the lure's field: [the run](run.md)),
and a turret's one upgrade (600 food) makes it
render (select the turret, Render): each walker killed in its range pays 0.25 food (owner: "the kill
box pays but only with an upgrade"). The last stand (`set=last_stand=1`; the Swarmer's trait in a run since 11-17,
off elsewhere) sends the whole slime once at the soldiers when it falls
under a quarter of its peak. On a Fork turtle to 4:00, 4 raids took 2 of 3 pumps and the
turrets killed 38% more; the slime grew as before. Raiders walk round
walls: a worker thread builds the raid's walking distance on 2x2 blocks
(`big::raid_field_for`, 6 ms on planet 8, 0.22 ms on the frame) and the
raid goes a game second after it is decided
([raids](../../Reports/raids-2026-11-15/README.md)). Since 11-18 a raid
**marches as one body** (the owner's play notes, 15:56Z: the slime "feels
more like a bunch of individual walkers instead of a single slime unit",
worst in raids; `RaidRules::march`): 1.5 times its walkers, those nearest
the target, are held as one lump (`big::Lump`, no mini-boss look) and walk
down the raid's walking distance (pull 100, leash 1.3, twice a walker's
pace), then pour on as a raid of every walker there by the target, or at
the squad if they meet it (the surge he does not mind). On planet 1 of run
seed 1 with the first raid forced at 0:20, walkers seen alone (at most one
other round them) averaged 404 a frame while it was out against the
stream's 635; it took the pump by the squad at 0:50 where the stream took
the far one at 0:34, and the squad stood at 75 at 0:56 against 59
([raid march](../../Reports/raid-march-2026-11-18/README.md)); specks are
tethered the same day ([growth](../model/growth.md)). From 11-22 a run sets it by planet (`run::RAID_GAP_MIN`): 45 on planet 1, 35 from planet 2.

**Turrets grow both ways** (owner's card, 2026-11-16 21:36Z: "Both: tree
bodies, card barrels"; the tree lives in the run shop only, 21:41Z "I lean
shop"): a tech tree will unlock turret bodies, each a different way to
deliver a shot (mortar over walls, sprayer, fan are proposed), and gun cards
fill each body's barrel. Built so far: every turret fires one shared turret
deck (`Game::turret_deck`, `Cmd::Load(TURRET_DECK, ..)`, no menu yet), each
shot carrying the deck's next cast as a soldier's does, with its Range and
Rate cards on every turret. In the shove page's kill box over 10 s, sleep gas
on the turrets doubled the game's kills and corral (now part of Heave) raised the turrets' own
kills from 231 to 427, while a bomb deck flung the slime away from the guns
and lowered kills ([report](../../Reports/turret-growth-2026-11-16/README.md)).
Each turret shot records the turret that fired it (`Bullet::turret`), so a
turret cast's kills count as the turret's, Render pays on cast kills, and
Pull drags slime toward the turret (step 2a). In a run the turrets' cards
come out of the squad's bag: the shop's **Edit the turrets' cards** button
switches the gun slots to a turret rack of 2 slots and budget 4 (more with
Turret power), and a card there is one the squad doesn't fire (step 2b).
**Turrets fire their loadout's gun** since 2026-11-27 (owner, 05:50Z:
"Turrets should be more similar to guns that you can buy them";
`Game::turret_gun`, `Game::turret_reach`, `Game::turret_every`,
`Run::turret_gun_of`): `BuildRules::turret_range` and `turret_every` are a
turret's reach and gap with the average rifle (24 cells, 0.5 s, so twice a
soldier's rate), and a mounted gun scales them by its range and rate over the
rifle's; a scattergun's bullets fan evenly across its spread, a turret still
aiming true. Its cards fit the gun's slots and budget; a loadout with no gun
fires the rifle at the run's rules and the turret rack, and so does the
squads' own first loadout, so turrets can't copy the squads' gun and deck
for nothing (adversarial review, 2026-11-27). A mortar, sprayer or hunter
has no gun but fires the same cards; Render pays within the rifle's reach
whatever gun the turret holds (`Game::render_reach`). The squad's Longer
barrels and Faster trigger reach turrets too, and a turret costs 350 food,
less than a soldier (was 15 cells and 500 food; he, 05:52Z: turrets were
"underpowered right now compared to guns (with squad upgrade)").
**Turrets are bought like guns** since 2026-11-27 (owner, 21:36Z: "You buy
"turrets" like you buy guns now. They have different rates of fire, range,
some could shoot over walls, Some can't"; 21:42Z and 21:48Z;
`mould::turrets`). Since 2026-11-28 they **mirror the guns** (owner,
05:49Z: "It should mirror the gun system, in fact is should be in the gun
section ... There should be many familys of turrets with there base stats
randomly selected from a distribution and cost based on how good the
turret is"; 06:05Z, families over all random): eleven **families**
(`turrets::Family`) over the four firing styles (`TurretKind`, the
building each raises): aimed Sentry, Repeater (fast, short), Picket (slow,
far) and Flak (2 to 6 shots a pull); lobbed Mortar, Bombard (a cluster of
small shells) and Howitzer (farthest, one big shell); sprayed Sprayer and
Fan (a wide, short arc of 6 to 12 spots); picky Hunter and Lancer (lighter
shots, twice as often). Each family is an average of every stat (range,
rate, spread or arc, shots, strike, over-walls chance, slots, budget;
`Family::average`), rolled per design as a gun is (`Turret::roll_family`:
each stat times `exp(sigma z)`, slots and shots plus a normal draw), so
families of one style overlap; some are first sold on later planets
(Picket, Flak and Hunter from 2, Bombard and Fan from 3, Howitzer and
Lancer from 4). The price is a gun's (`Turret::price`: (110 + 40 x planet)
x grade squared, a third more for a rolled over-walls), and the food to
build stays fixed per style (21:42Z). They sit on the shop's **Guns tab**,
a second table under the guns, each against the turret in the loadout
shown; three a shop, each of a different style while one is left (two of
four kinds on a Build tab before, with only reach, rate and rack rolled).
A run
starts with the plain gun turret in loadout 2; the turret unlocks and
Turret power are gone. Nothing is replaced: each design bought takes a
loadout of its own, whose cards every turret built from it fires
(`Run::design_cards`). Up to three turret loadouts are **quick to build**
(`Run::quick`, the loadout bar's Quick build): the Build page's first three
building buttons are those slots, each named for its design, and placing
one builds its kind (`Cmd::Place`, `Building::slot`, `Game::designs`),
reaching and firing by its rolls (`Game::design_rolls`, `fires_over`).
The first turret body is the **mortar** (owner's card, 2026-11-17 00:47Z,
"Mortar anyway"), unlocked in the run shop after Turrets: a building that
lobs a shell every 4 s at the thickest slime it sees within 80 dish cells,
the longest reach in the game, over walls. The shell is in the air for
0.6 s plus its distance over 35 cells a second (`Game::shells`, drawn on
its arc over its shadow) and comes down as a strike 3 cells wide carrying
the turrets' deck's next cast; it can't hit slime within 8 cells of
itself. On the Fork, 60 cells behind the squad, its 5 shells in 20 s
killed 390 walkers ([report](../../Reports/turret-growth-2026-11-16/README.md)).
The second body is the **sprayer** (Direction 11-24 11:42Z, from the
owner's 11-16 list), unlocked in the run shop after Mortars (250 points;
450 food, build page slot (1, 4), key N). It aims at nothing: every 1.5 s
it sweeps a 60-degree cone at the slime it sees within 24 dish cells and
lays the turrets' deck's next cast at 6 spots along the arc at the
slime's distance (no nearer than 4 cells), on bare ground as on slime
(`Game::sprays`, `Rounds::spray`). Gas, Tinder, Torch or Blast cards make
a strip of gas, brush, fire or craters across the slime's way; with Plain,
or no cards, each spot is only a kill 1 cell wide (`sprayer_plain`), so
Plain is a weak buy: in 12 s on the race world a plain sprayer killed 93
to a plain turret's 206 in the same place, and a gas sprayer put
walkers to sleep 12,676 times, counted each cast (`a_sprayer_lays_its_cast_in_a_strip`). The window
draws each sweep's jet fanning across the arc in the card's colour for
half a second (`SPRAY_SHOW`); what stays is the cast's own work
([clips](../../Reports/sprayer-2026-11-24/README.md)). Its head
is the turret's base under a flat fan nozzle (building kind 8 in the
view's shader).
The third body is the **hunter** (Direction 11-24 12:33Z, `Kind::Hunter`),
which is picky about what it shoots. Every 5 s (`hunter_every`) it fires
one fast flat shell, a mortar's shell flying at 80 dish cells a second
with no arc, at the first of these within 60 cells on a clear line
(`Game::hunter_mark`):
1. The slime on the nearest crystal it has taken, at least `hunter_hold`
   12 there, aimed at the thickest of it (the slime's size follows the
   crystals it holds).
2. A ripening fruit.
3. A mini-boss.
4. A marching raid.
5. The origin's heart.
6. Last, the thickest slime it sees.

Rock and walls stop its shot, where a mortar's lob goes over. Its strike
is a mortar's, carrying the turrets' next cast. `Game::hunter_marks`
counts its shells by mark. Its head is one long barrel with a scope
(building kind 9). The run shop sells it after the sprayer, and Turret
power upgrades sprayers and hunters too
([clips](../../Reports/hunter-2026-11-24/README.md)).
For films (11-15, the whole-game review's W44), `larder-world
set=NAME=V` sets one `Rules` number by name (`Rules::set`: pump_smell,
lure_smell, lure_r, smell, smell_r, hoard, panic_margin, range, drain,
cap, start_bank; an unknown name stops with an error), and the engine
keys `scent_keep` (the food scent kept a step, 0.97) and `fed_scent` (a
reached crystal's share of it, 0.15) turn the food scent up or down on
both engines.
Shape C also **flinches** from fire since 11-15 (`BigParams::flinch` 0.9,
both engines, the whole-game review's W19): its walkers read the alarm the
shots lay at -1 (`FLINCH_WEIGHT`), and at keep 0.9 one shot's alarm is gone
in a few fine steps, so a ring opens round a squad that keeps firing and
closes when it stops (the old flee was the same rule at keep 0.98, a
retreat). It is folded into the alarm when the world is made
(`flinch_alarm`) and only on a slime with no alarm of its own, so the
Swarmer still floods to a wound. On planet 1, squad hand, five paired
seeds to 2:00, it changed who wins on no steady side (soldiers left fewer
on 3 seeds, more on 1, p 0.63), and the CPU test holds 27 walkers on a
spot under steady fire against 383; four strengths are up as a blind A/B
for the owner ([flinch](../../Reports/flinch-2026-11-15/README.md)). The
start menu's Options page sets it (Flinch, 0 off). On the GTX 1070 it
leaves the frame where it was (p95 7.8 ms on planet 1) and costs the
engine's step 0.05 ms.
Taking crystals barely shrinks C: at its cap it eats three times its
upkeep, so on one crystal of 23 it holds 50,000 walkers for two minutes
before it falls (10,369 at six). Making size follow held food, and a
higher collapse threshold, are parked by the owner's ruling below (11-14,
[fed mould, *Does its size follow*](../../Reports/fed-mould-2026-11-13/README.md)).

## Small-dish milestones (M1-M3)

The evidence the world builds on: what the squad's tools do and why the
plans formed a ladder.

Brainstorm: [`mould-shooter-2026-11-11.md`](../../Reports/mould-shooter-2026-11-11.md).
A squad shoots the mould; both want the same food; the player's larder is a
pile the mould steals from. The owner chose a squad, solo, tests first, and
ruled that a held ring of fire should stop all mould: after a snip fix it
does (0 stolen, 16/16). **Priced** (every shot costs food, the larder runs
dry, fronts slowed to arrive at about 32 s), ringing forever is never the
best plan: once the larder is dry the ring guards nothing. But one plan,
ring the larder while it has food then mow the eaters off the other piles,
tops all 16 seeds at shot prices 10 and 40, and at 120 no shooting pays. It
is a ladder with a timing choice, not counter-strategies, because the mould
does not adapt to the squad. Three independent reviews are in the report's
folder.

**Build, M2** ([report](../../Reports/larder-m2-2026-11-11.md)): with
spending (soldiers, bait, turrets) and three mould answers (hoard smell,
hunger, drops), the gate fails on held-out seeds: no plan crosses over
between a fed and a lean field, and one plan (bait the mould away, farm,
expand once it is small) is best on 12-13 of 16. Hoard smell makes saving
cost and drops keep a lean mould alive; hunger barely acts. Next, per the
plan: one more mould answer that makes waiting lose against a lean mould.

**Build, M3** ([report](../../Reports/larder-m3-2026-11-11.md)): two such
answers (spores, a dormant crust) failed and were cut. What loosened the
ladder was the soldiers: firing from range instead of walking onto an eaten
pile, spreading shots, and a loose formation. On held-out seeds no plan is
best on 13+ of 16 any more. The window has groups, a scent view and replays;
its frame on Scott-Desktop is 7.2 ms mean with 40 soldiers. Next: the
owner's playtest.


## Owner's word

- 2026-11-12 04:39Z: "A group of soldiers shooting the slime should start carving out a bigger and bigger hole that doesn't refill while being shot at" (04:38Z, on two drawn hits: "Neither. Both of those look like stamps. Placed on the slime that fade. Maybe part of the issue is the slime/walkers move to fast.").
- 2026-11-12 04:13Z (first playtest): the slime did not feel like one organism; shooting killed many walkers but "visually it didn't impact much"; "the slime mostly ignored my soldiers unless they walked into the slime"; "energy required for shooting isn't fun".
- 2026-11-11 14:54Z (14:55: "just my initial thought", for playtests to settle): test crystals that run out against ones that don't. Run-out crystals go with the race (an idle player should be overrun), refilling ones probably with the landing. Walls first, the Sporer and Sleeper tiers and a player-owned species are agreed. A CPU world for small tests, and the 1070 for GPU work.
- 2026-11-11 14:25Z: the mould tier ladder is agreed, and it grows as research finds new behaviours. Walls or weapons can come first.
- 2026-11-11 14:14Z: the early leader's win rate is a per-mould difficulty, not a gate. There should be mould tiers from easy to hard, and player walls, upgrades and weapons, so strategy depends on the mix.
- 2026-11-11 14:09Z: also explore a race start, "both the player and the mold starting in one small area and then we're both trying to expand at the same time".
- 2026-11-11 14:07Z: a player AI thread for automated testing; later "two soldier teams against multiple molds so in the future the AI could also play soldiers".
- 2026-11-11 14:06Z: "A longer persistent world. Maybe a campaign. Crystal should run out which forces you to expand. Several species sounds interesting. Put everything into the world version."
- 2026-11-11 14:01Z: "You should also be moving your game into the big dish ... should become more of a world, and the food should probably become more something like energy crystals".
- 2026-11-11 04:04Z (card): "Both": food stops arriving late in the round, and a 15-game-minute cap ends any stalemate on share of the map held.
- 2026-11-11 03:38Z: "Start with 4 and can grow to 40. They should definitely die and be attacked by the slime. The round ends when the soldiers or slime are all dead?"
- 2026-11-11 03:14Z: "Rts-style. When you finish your current task, let's develop a full detailed plan of how to build the demo".
- 2026-11-11 03:03Z: "Yes." (to the priced-ring test).
- 2026-11-11 01:50Z: "Shooting should be able to directly cut through a branch after a free seconds and holding a ring of fire should stop all mold from getting to the food".
- 2026-11-11 00:30Z: "Squad, start just you against the mold, tests first" (and asked why a browser build, since the browser cannot run the GPU-scale game).
- 2026-11-11 00:18Z: "brainstorm a demo where the slime mold is the enemy. The player is a soldier or unit of soldiers who can shoot the mold to destroy parts of it. The player needs food to upgrade, build defenses, etc. and the slime mold wants food to expand/survive, etc,"

## Tried and rejected

- A ring of cuts raised round a pile once the mould is near (a ring held from the start works): [`dead-ends.md`](../../Reports/dead-ends.md), Larder entry.
- Spores and a dormant crust as the mould's fourth answer ([`dead-ends.md`](../../Reports/dead-ends.md), two Larder entries).
- The reader buying soldiers toward an army once the mould is small: the extra soldiers feed a starving mould ([`dead-ends.md`](../../Reports/dead-ends.md), larderm2 entry).

## Open

- **While there are no playtests and no 1070** (owner, 2026-11-14 00:28Z): the cloud work, what waits for play or the PC, and the picks the reviewers settle are in [cloud-plan-2026-11-14.md](../../Reports/cloud-plan-2026-11-14.md).
- **Maps** (owner, 19:29Z: "We will want maps though. That should be part of the plan"). Height is parked after the owner's 20:06Z challenge; ground is tested before it goes on a map. On 16 paired seeds every soil kind changes the mould: slow (wet) and barren ground halve it, sand makes it spread further, clay traps it (`BigParams::sand_keep`, `clay_keep`, `barren_upkeep`, off unless a map sets `BigDish::soil`). Five flat maps (Rim, Fork, Flats, Nest, Passes) wait on the map loader and the W2b harness ([report, *Which ground the mould feels*](../../Reports/larder-maps-2026-11-11.md), [page](https://claude.ai/artifact/XPwkBkTAzsWq3Wg37pff7K)).
- Larder World, phase by phase, per the roadmap; the open questions there (world size, whether two soldier teams are allies or rivals, fog of war) are the owner's; how a campaign mission ends and what carries are decided (11-12 04:44Z).
- The M3 window stays playable (`cargo run --release --bin larder -- 17`). Hunger barely acts on the small dish and needs a lower bar or should go.

- Make the mould answer the squad so plans can counter each other: smell growing with the bank, starving mould fighting harder at a ring, drops that pull fronts away, layouts where the best piles differ.
- The build plan, reviewed by three independent agents and revised ([larder-build-plan-2026-11-11.md](../../Reports/larder-build-plan-2026-11-11.md); Claude Doc https://claude.ai/artifact/5ricncRubPz7WTBGJZFnHs): M1-M3 built, M4-M6 replaced by the world phases (11-11 14:06Z). M1 ([report](../../Reports/larder-m1-2026-11-11.md)): fortress and farmer beat idle and random 16/16 held-out; four soldiers attacking die in about 45 s.
- Re-run smell on a dish the mould takes 30 s or more to cross.
- Versus (two squads, one mould) is set aside for now (owner, 00:30Z: solo first).
- **The slime shapes its world** (owner, 2026-11-17 00:45Z: the slime building terrain first, then reacting fields and faking its signals; plan first, reviewed, then built): the Grudge's scar on the GPU as a threat memory, crust its walkers return to, walkers that set into a living wall where it was hurt (soaking shots, blocking soldiers, the slime flowing through; owner 01:13Z), cut-off and set slime dry and burning on fuel, crust burning to barren char, provoke and still on its food news ([plan, draft 3](../../Reports/sim-use-2026-11-17/README.md); doc https://claude.ai/artifact/9dMLbiVKoK58zVMAqSCCxb). Step 0 built 11-17: the scar on the GPU, the Grudge the run's planet 7 ([report](../../Reports/sim-use-2026-11-17/step0-scar-on-gpu.md)). E1a built 11-17: crust in both engines and its satin look, behind `crust=1` ([report](../../Reports/sim-use-2026-11-17/e1a-crust.md), [page](https://claude.ai/artifact/7S91NqGRDSopYhhje3giS6)). E1b and C2 built 11-17: the slime can read its crust (`crust_weight`; under 0 it moves on and covered 36% more ground by 5:00 at -8) and fast ground (`crust_fast`, capped at 1.5 cells), and crust burns (`crust_fuel` 3) to barren char (`char_barren` 0.3), both in `crust=1` ([report](../../Reports/sim-use-2026-11-17/e1b-c2-crust-effects.md)). E2a built 11-17: walkers on crust set where the scar says they were hurt (stop, no births, `set_armour` blows to kill, wake under `set_wake`), behind `setting=1`; a standing rifle line killed 39% fewer with it on planet 3 and fewer on 4 of 4 seeds; no look of its own and no soldier blocking until E2b ([report](../../Reports/sim-use-2026-11-17/e2a-setting.md), [page](https://claude.ai/artifact/Vx8Qz8v3VAqvZaUL95FMK2)). E2b's first part built 11-17: set slime is no ground to soldiers (`set=set_block=5`: 5 set walkers in a 3 x 3, held to half), read by `Game::ground` and by the walking maps, which are staled for it at most every 5 s; a rushing squad is held at the set rim (lasted 8-9 s longer) or routed round it ([report](../../Reports/sim-use-2026-11-17/e2b-bulwark.md)). The designer's other way, `set=set_hold=0.05` (set slime holds a soldier at a twentieth of its speed instead of blocking), kept a rush as deadly as without, and was deleted 11-17 ([dead end](../../Reports/dead-ends.md)). Set slime's own look is amber resin, colour, gloss and glow only (the pale glaze and the key `setlook=` were deleted 11-18) ([report](../../Reports/sim-use-2026-11-17/e2b-look.md)). B1 and B2 built 11-17: Provoke (deaf to food news, so it panics and charges) and Still (no charge, no crystal), Mind statuses on both engines with test devices on the tools page, left out of runs; a provoked disc reached a standing soldier on 8 of 8 seeds, a still disc held back from a surge but the slime behind it came round ([report](../../Reports/sim-use-2026-11-17/b-provoke-still.md)). C4 built 11-17 and left off: burning ground lays alarm (`fire_alarm`), which at a small value changed nothing and at 50 made the slime ring the fire and the undoused fire eat holes in it, as the gun thread's `fire_weight` did ([report](../../Reports/sim-use-2026-11-17/c4-fire-alarm.md)); in the crossing test it held a stream at a lit line harder than `fire_weight` (31 crossed against 57), so it is the one fire-shyness switch and `fire_weight` was deleted ([tinder](../../Reports/gun-tinder-2026-11-17/README.md)). Set for every slime it fenced every fire, so since 11-17 it is the Sprawler's own trait in a run (`fire_alarm` 50 in `does_to_you`, the designer's fire-shy tier; [report](../../Reports/sim-use-2026-11-17/c4b-fire-shy-sprawler.md)). C5 built 11-17 and on: sleep gas burns when fire reaches it, so gas then a scorch, blast or torch burns the cloud's sleepers ([report](../../Reports/sim-use-2026-11-17/c5-gas-ignites.md)). S1 built 11-17 (`unit_paths`, on on every run planet since the same day): surging and panicking walkers charging a soldier walk down the soldiers' walking distance, rebuilt once a game second, so walls bend the charge; behind a cup of walls half as many piled at the wall but as many reached the soldier ([report](../../Reports/sim-use-2026-11-17/s1-unit-paths.md), [page](https://claude.ai/artifact/5aGbKQjUbXnULqYqGnY7tB)). S2 built 11-17 (`far_smell`, on on every run planet since the same day): a hungry body leans down the walking distance to crystals it hasn't touched and specks walk it; on planet 3 the slime reached 59 crystals in 2:30 against 47 and ended bigger on 8 of 8 seeds ([report](../../Reports/sim-use-2026-11-17/s2-far-smell.md), [page](https://claude.ai/artifact/NgZ29e1vfagrbnuuJ1AZST)). **Settled 11-17** (the Enemy lane, under the plan the owner approved that day: everything on, one tier's trait, or deleted): the far smell and the charge paths are on on every run planet; crust, its pull at +8 with fast ground, setting, the wall (`set_block` 5) and `fire_fed` are together the Trunk's trait on planet 3, and the last stand is the Swarmer's on planet 4 ([run](run.md), *What each planet does to you*); the trap, lossy flow and the lone step were deleted. The four films those picks were drawn from are in the [pack](../../Reports/sim-use-2026-11-17/pack-films.md).

## Sources

- [larder-campaign-2026-11-12.md](../../Reports/larder-campaign-2026-11-12.md): the campaign's design (W5): missions, goal bar and stars, pacing, no soft lock, dead time.
- [larder-world-roadmap-2026-11-11.md](../../Reports/larder-world-roadmap-2026-11-11.md): the world plan, phases W0-W5 and their gates.
- [larder-maps-2026-11-11.md](../../Reports/larder-maps-2026-11-11.md): maps and ground kinds (WM2, WM3), a plan.
- [life-gpu-2026-11-11.md](../../Reports/life-gpu-2026-11-11.md): the tiers' life cycle and the shots' alarm on the GPU.
- [species-gpu-2026-11-11.md](../../Reports/species-gpu-2026-11-11.md): the species rules on the GPU, and a fix to walls built with growth on.
- [mould-shooter-2026-11-11.md](../../Reports/mould-shooter-2026-11-11.md): the whole brainstorm.
- [rts-research-2026-11-10.md](../../Reports/rts-research-2026-11-10.md) and the [Creeper World card](../../research/sources/creeper-world-2025.md): the nearest published game with a simulated enemy.
