# The smell experiment, stage 0: the knowledge gate (2026-11-28)

The owner, 11-28 08:31Z: "I think it could be fun if 'the slime know only
what it can smell' but it will break a lot of the behaviors that we have
and might end up less fun. Lets test it out though." Built off primary
play on this branch (`claude/project-thread-04vjrt`), never merged. Design
and its reviews: the doc "Smell design for Plasmodia"
(https://claude.ai/artifact/UrcABXB8zVwLMCi2VZPD5A); the measured review
it starts from: `Reports/scent-review-2026-11-28/`.

## What was built

`src/mould/larder_world/know.rs`, `set=know_reach=40` (0, the default, is
today's game; negative is a placebo that reads the same and gates
nothing). Once a game second a soldier or building is smelled while it
stands within `know_reach` dish cells of walking from the slime's body
(every dish cell with 2+ walkers, `round_walk_from`, built off the frame a
second late), or within the guns' reach and the panic margin of it by
air. It is known for `know_memory` (10) seconds. The hunt's trail, raid
aims (pumps, buildings, thickest knot, last stand), waves' gather and
strike, and the mini-bosses' targets take only what is known. Lures are
always known; charges, the crystals' far smell and every keep-out-of-the-
guns check are as they were. The league line gains
`know=S/A/B/U:b/l/s/x:w` (smelled and alive soldier-seconds, smelled and
standing building-seconds, raids by aim, waves).

## Batches (the owner's PC, `run-batch.ps1`)

`queue.txt`/`queue2.txt`: rush (the CI run bot), kite (rush + kite=0.8),
turtle and econ plans, planets 2 and 4, run seeds 1-6, gate off and on:
96 games a batch, `league=PLANET:SEED:0`. Batch 1 (`rows.txt`, 41 min at
2 games at a time) had a flaw: buildings still going up were never
smelled, and the charges' unit field was gated, so the charges that wore
them went for the soldiers building them (planet 2 seed 1 on llvmpipe: a
turtle that won at 278 s lost at 127 s; one gate at a time showed only the
charges' changed the game to 140 s). Batch 2 (`rows2.txt`, 65 min at one
game at a time) is the fixed build (e97b779c). `analyse.py ROWS` pairs
them; outputs in `batch1-analysis.txt`, `batch2-analysis.txt`.

Deciding measures, named before the run: soldiers lost (`fell_end`) and
wins, paired off/on by planet, seed and plan, sign test. Kill: rush or
kite lose fewer soldiers with the gate on 5 of 6 seeds on a planet; a home
plan (turtle, econ) wins more or loses fewer buildings with it on; raids
sent fall by half.

Batch 2:

| | Planet 2 | Planet 4 |
|---|---|---|
| Soldiers lost, off -> on | 94 -> 85 | 1,561 -> 1,765 |
| Pairs on lost fewer / more | 5 / 4 (p 1.00) | 6 / 12 (p 0.24) |
| Wins | 16 -> 15 | 8 -> 9 |
| Buildings lost | 27 -> 27 | 41 -> 77 |
| Raids sent | 24 -> 16 | 456 -> 425 |
| Waves sent | 0 -> 0 | 31 -> 26 |
| Squad smelled (share of soldier-seconds, on) | 70% | 76% |
| Buildings smelled (share of building-seconds, on) | 61% | 46% |

No kill rule fired in either batch (best: rush on planet 2 lost fewer on
3 of 6 seeds, more on 0). Nothing survives a correction for 8 tests.

## Findings

1. The gate does not make the game easier, and changes little: the slime
   smells the squad 70-90% of the time anyway, because it is big and the
   squad fights in or beside it. Map-wide knowledge rarely did the work.
2. Reach 20 against 40 (planet 2 seed 1, turtle, llvmpipe): 76% against
   79% of soldier-seconds smelled; the gun-range sense by air covers most.
3. Where it moved, it leaned a little harder on planet 4 (12 of 18
   differing pairs lost more soldiers; the econ bot's undefended pumps lost
   more buildings), within noise.
4. The placebo (`know_reach=-40`) played the off game exactly (planet 2
   seed 1), so the reading itself does not perturb the game.
5. Rows from the PC differ from llvmpipe's for the same seed (float
   order); pairs are always within one machine.

So knowledge is not why the game is easy; the gate is safe but invisible.
Stage 1 of the design (a prey trail the squad lays, the slime follows and
the player sees) is the part that would change how a fight reads; the
owner picked it at 14:59Z (below).

`run-batch.ps1` writes an empty `wall=` for a few games (PowerShell 5 lost
`ExitTime`); the game's own `wall=` in the row is right.

# Stage 1: the visible prey trail, and the body passes it on (2026-11-28)

The owner's card, 14:59Z: "Build the visible trail" ("Soldiers leave a
drawn trail the hunt follows instead of today's hidden map. Still off
primary play; GPU cost checked on your PC first"). At 15:57Z he asked
whether the slime that smells you could tell all the slime connected to
it, as the real mould does; at 16:13Z: "Feel free to test it out".

## What was built (engine keys, all off by default)

- `prey_life=SECS`: each soldier the mask does not hide stamps a prey
  smell round it (the germ fields' fourth block), which keeps half its
  strength every SECS, spreads a little each fine step and is eaten where
  slime stands. A calm walker that smells it (over `prey_floor`) leans up
  it by the hunt's pull. The view draws it: a cream hairline at the floor,
  a fainter one at half strength, a light stain (`view.wgsl`, `spoor`).
  The hunt's walking-distance map is still built and leads the slime to
  the trail from afar (`on_prey` in `engine.wgsl`); 2 s keeps the trail
  drawn about as long as the map's places stay warm (20 s).
- `prey_news=SECS`: the body passes it on. A cell holding slime (walkers,
  or the trail over `tube`) that smells the trail hears the news; every
  such cell takes the freshest of its eight neighbours', a step older a
  hop, so it runs a cell a fine step through connected slime only, and is
  dropped once its age and hops pass SECS. A calm walker that has heard
  leans toward where it came from. `prey_news_map=1` keeps the hunt's map
  for the slime that has not heard; `prey_news_gap=G` lets the news cross
  bare agar at G steps a cell; `prey_news_air=1` starts it from slime in
  a soldier's sight too.

## GPU cost (GTX 1070, `time-prey.ps1`, `timing/`)

Planet 2, trail off and on, twice each: +0.1 ms a game step (GPU 0.98 to
1.08 ms; the trail pass +0.053 ms, the smell pass +0.009 ms) and +0.05 ms
a frame to draw it (view base 3.58 to 3.63 ms). Planet 8's bench squads
were wiped early (28 s and 49 s), so only frame times: step frames +0.2
ms p50. The news adds one neighbour scan in the trail pass: about +0.04 ms
a step on planet 2 and +0.11 ms on planet 8 (an earlier version's timing
on the same PC, branch `claude/smell-prey-news-reach`).

## Cloud runs (llvmpipe, planet 2, rush, soldiers lost on seeds 1/3/4/5/6)

| Arm | Soldiers lost | Note |
|---|---|---|
| today's hunt | 8/0/0/9/6 (23) | seed 3 won at 72 s |
| trail alone (life 5-20 s, spread 0.1-0.25, floor to 1e-5, eat on/off, pull to 100; 20 games) | seed 1: 0-1 | seed 3 121-138 s, as hunt_pull=0 (128 s) |
| trail + map (`prey_life=2`) | 1/0/0/10/5 (16) | |
| news alone, walkers only | 0/0/1/0/0 (1) | |
| news alone, walkers and tubes | 1/0/1/0/0 (2) | |
| news alone, gap 2 / gap 4 (seeds 1/5/6) | 2/0/0, 1/0/1 | |
| news alone, from the guns' sight too | 0/0/0/0/0 | |
| trail + news + map | 1/0/0/9/13 (23) | |

The trail alone is too short: a smell that spreads at most a cell a step
reaches 10 to 20 fine cells, and the time to reach a distance grows with
its square; the hunt's map reaches 80 dish cells at once. The news alone
reaches only connected slime: a debug tint of it fills the slime along
the squad's path, and on planet 2 never the home body behind the rock
ring, which is the slime that bites today.

## Batch 3 (the owner's PC, 144 games, `queue3.txt`, `rows3.txt`)

Today's hunt (`off`) against the trail with the map (`map`, prey_life=2)
and against the trail, the news and the map (`news`, prey_life=2
prey_news=5 prey_news_map=1); planets 2 and 4, run seeds 1-6, rush, kite,
turtle and econ. Deciding measures, named before: wins and soldiers lost,
paired by seed against `off`. All 144 ran (`batch3-analysis.txt`).

| Planet, plan | Wins off / map / news | Soldiers lost off / map / news |
|---|---|---|
| 2 econ | 1 / 1 / 1 | 35 / 35 / 36 |
| 2 kite | 6 / 6 / 6 | 19 / 20 / 14 |
| 2 rush | 6 / 6 / 6 | 24 / 16 (fewer on 5 of 6, p 0.06) / 18 |
| 2 turtle | 3 / 3 / 3 | 16 / 15 / 18 |
| 4 econ | 2 / 3 / 2 | 735 / 1,060 / 809 |
| 4 kite | 0 / 0 / 0 | 170 / 147 / 178 |
| 4 rush | 1 / 2 / 0 | 229 / 201 / 277 |
| 4 turtle | 4 / 4 / 4 | 382 / 352 / 454 |

Planet 2: no win flipped in either arm. Planet 4: `map` turned 2 losses
into wins (econ seed 3, rush seed 3); `news` turned 2 wins into losses
(econ seed 5, rush seed 2) and 1 loss into a win (econ seed 3, where off
lost at 39 s). Nothing survives a correction for 16 comparisons.

## Findings

1. The visible trail with the map plays as today: no win changed on
   planet 2, and the rush squad lost a little fewer soldiers (24 to 16).
   It is safe to show, and costs 0.1 ms a step and 0.05 ms a frame.
2. The trail alone, or the news alone, makes the slime much weaker: it no
   longer finds a squad it cannot smell, and on planet 2 the slime that
   bites today is a separate piece pulled across bare ground by the map.
3. The news on top of the map leans a little deadlier on planet 4 (more
   soldiers lost in econ, rush and turtle; two wins lost), within noise.
   It is the one lever here that points toward a harder slime.
4. The PC's own earlier version of the news, compared with the trail alone
   (not today's hunt), wiped small home squads on planet 2 (econ and
   turtle, 5 wins to losses, p 0.06): the news matters most where the
   squad sits beside connected slime.

# In the game: the Experiments switch `prey` (2026-11-28)

The owner's card, 18:28Z, on "Bring the drawn trail and the slime's news
into the game?": "As an Experiments switch" ("Off by default; try=prey or
the Experiments tab turns it on. Uses one of the three off slots"). Turned
down: on for everyone (recommended), and keeping it on the branch.

What landed on main is the `news` arm of batch 3: `prey_life=2
prey_news=5`, with the hunt's map always built. The branch's other keys
were cut, not carried: `prey_news_map` (the map is always kept, since
the news without it lost planet 2's fights), `prey_news_gap` and
`prey_news_air` (without the map neither brought the bite back in the
cloud runs above: 0-3 soldiers lost against 23), and
stage 0's `know.rs` (neutral in 192 games). Their lines are in
`Reports/dead-ends.md`. Stage 0's gate and these keys stay readable on
the branch `claude/project-thread-04vjrt` at 88cfa11a.
