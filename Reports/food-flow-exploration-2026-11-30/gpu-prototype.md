# Food in the game itself: the GPU prototype (2026-11-30 night to 12-01)

The [README](README.md)'s numbers come from a toy with no space. This page
puts the same rules into the game's own GPU engine and watches planet 2 grow.
It is a lab prototype on a scratch worktree, never on main. An independent
review checked it against the logs and code ([review.md](review.md)); its
corrections are folded in below and listed at the end. A *walker* is one
particle of slime; *upkeep* is the food a walker burns each second to live;
*fed* means at 0.9 of birth energy or more, the line where the Sprawler's
*shuttle* turns a walker to walk away from crystals.

## The short answer

> **Revised 12-01 05:30Z after the census on every slime type**
> ([below](#batch-8-every-slime-type)). Springs as tuned on planet 2 does
> not carry to the other slime types: left alone 10 minutes, the springs
> slime ended smaller than today's on 29 of 31 paired maps (p 5e-7), at a
> quarter to half today's size for the Drifter, Trunk, Swarmer, Sporer and
> Grudge. Under springs the slime settles near spring x held charge /
> upkeep; every type has the same upkeep, but landings grow with run depth
> and crystal charge does not, so deeper planets have less food a walker.
> A rate set per planet at landing from today's density would match
> today's ceiling by construction; untested, and a lab thread takes it.
> Springs as tested is not adopted.

> **Revised 12-01 02:30Z after batch 7** (clean runs and six paired maps,
> [below](#batch-7-clean-runs-and-six-paired-maps)). Scott asked why springs
> gave up far crystals. It does not: that reading came from batch 6's two
> 10-minute runs, both hit by a drain or a half cut at 5:00. Left alone on
> six maps, springs with today's pace and the shuttle at 0.3 ended 10 minutes
> at sizes like today's and held as much ground or more. It starts faster
> and runs hungrier. One map also swings widely on its own (today's slime,
> same seed and build: 67,200 with 11 crystals, or 43,400 with 3, after a
> still taken at 2:00), so every single-run comparison below is one draw.
> The bullets below are the 12-01 morning reading; where batch 7 overturns
> them, it wins.

- **Food sets the size, and too fast at the start.** With crystals as
  springs the slime grows with what it drinks. Planet 2's crystals could feed
  about 81,000 walkers (review, finding 5), so springs alone fill the 72,217
  slots by 5:00: 44,700 walkers at 1:00 against today's 27,200.
- **Without a bank the Sprawler loses its network, though it does not
  starve.** Its threads come from its shuttle: a fed walker reads the
  crystals' scent backwards and walks out. Today the ceiling stops births and
  energy banks, so most of the body is fed and walks out. Under springs a
  walker buds the moment it is full, so only 21 to 31% are fed, and the body
  piles up on its crystals like today's game with the shuttle off.
- **Lowering the shuttle's fed line and keeping today's pace brings the
  network back for a while** (batch 6): at 5:00 the slime spreads threads and
  bodies like today's, 17% bigger. But it then lives at the edge of its food
  (up to 1,720 walkers at zero energy, where today has 0 to 11), gives up the
  far crystals (40% of the charge at 10:00 against today's 70%), and a half
  cut comes back to 36,500 by 10:00 against today's 54,800.
- **The birth clock as built was stricter than designed** (it ticked only at
  full energy), so births fell below the ordinary death rate and the slime
  shrank. Today's slime-wide pace is the speed limit that works with springs.
- **One shared pot** fails twice: with the shuttle on, the evenly fed body
  walked off its crystals; with the shuttle off and the pace on, it grew to
  only 30,200 by 5:00.
- **So food can set the size, but it does not drop in.** Today's behaviours
  (the shuttle, the far smell, specks) were tuned on a body with food to
  spare; at its food limit the slime packs, starves at its edges and lets go
  of crystals. Getting today's play back means retuning them, more than the
  two to three days the README guessed.

## What was built

Patch: [`springs-prototype.patch`](springs-prototype.patch) (on main
`e99d724`, PR #1015's tree, with the `LARDER_BEHAVE` counter of
`Reports/slime-behaviour-plan-2026-11-30/raw/behave-counter.patch`). Every key
is 0 (off) unless set on the command line.

| Key | Rule | Where |
|---|---|---|
| `spring` | Each crystal gives `spring` x its charge a fine step, shared equally among the walkers on its charged cells, each taking at most `crystal_eat`. With it on, energy stops at `birth_energy` (no bank). | `engine.wgsl` `eat`, `life` |
| `bud_rate` | The birth clock. Batches 1-2: a walker at birth energy may bud on a fine step with this chance. Batch 3 on: a walker *at birth energy* becomes ripe with this chance a step, then buds as soon as it finds room, and its child starts unripe. Both tick only at full energy (review, finding 1). | `breed`, `born` |
| `pot_spring`, `pot_fill` | One pot. Each second the game adds up the crystals' flow (`pot_spring` x charge, in proportion to cover up to `pot_fill` of the cells, 0.1) and divides it by the living walkers; every walker that has heard food news within the withering lag gains that share each fine step, and the walker on the crystal eats nothing extra. Energy stops at birth energy. | `ceiling.rs`, `life` |

The ceiling is made non-binding with `set=ceiling_roof=100` (it is still
worked out but never stops a birth or raises upkeep), and the pace with
`set=ceiling_pace=0`, so size comes only from food and the slots.

**Calibration** (README section 3): a flow of 7.67e-6 of the charge a fine
step (0.00023 a second) gives planet 2's landing ceiling, 42,200 walkers, and
3x at three quarters of its charge. The runs use 8.4e-6, a tenth more, and
`crystal_eat=0.02` (4x today's), so 17 to 21% of a crystal's cells drink its
whole flow (review, finding 6).

**Runs.** Planet 2 of run seed 1796057728 (the Sprawler, landing 24,210
walkers), the slime alone (`hand=idle`, `set=wipe_ends=0`), 10 game minutes on
the software GPU, stills at 5:00 and 10:00, four runs at a time. `LARDER_CULL=
300:0.5` kills half the slime at 5:00; `LARDER_DRAIN=300` empties the crystal
it covers most at 5:00. The runs are deterministic (a cut or drain run matches
its plain run second for second to 5:00), so one seed is one sample; today's
game itself differs by 11 to 16% between two run seeds (review, finding 8).

**Controls**, same seed: `feat` is main after PR #1015; `shuttle0` is the same
with the Sprawler's shuttle off. Both binaries were built before main's wall
look (#1014), so their stills draw map walls dark brown; every later binary
draws the same walls as grey stone. The grey shapes are walls, not slime
(review, finding 3).

## Batches 1 to 3: springs, and springs with a birth clock

Each cell: walkers, crystals held (today's 10% test), the planet's charge
held, births in that second. The cut is at 5:00.

| Run | 1:00 | 2:00 | 5:00 | 5:10 | 7:00 | 10:00 |
|---|---|---|---|---|---|---|
| **Today** (`feat`) | 27.2k, 5, 69%, 73/s | 30.5k, 6, 73%, 67/s | 39.0k, 6, 72%, 90/s | 39.4k, 7, 61%, 76/s | 50.5k, 10, 96%, 140/s | 67.2k, 11, 70%, 64/s |
| Today, half cut at 5:00 | | | 39.0k | 21.5k, 6, 78%, 88/s | 32.7k, 9, 69%, 167/s | 54.8k, 8, 48% |
| Today, shuttle off (`shuttle0`) | 26.6k, 4, 68% | 30.1k, 5, 82% | 43.5k, 5, 63% | 44.1k | 49.7k | 57.2k, 6, 64% |
| **Springs** (`sp0`) | 44.7k, 6, 83%, 396/s | 62.6k, 10, 95%, 211/s | 68.0k, 12, 98%, 105/s | 68.3k, 12, 79%, 132/s | 65.8k, 9, 75%, 80/s | 67.2k, 10, 76%, 11/s |
| Springs, clock 139 s on each try (`sp139`) | 22.5k, 2, 34% | 21.5k, 2, 34% | 16.7k, 3, 36% | 16.6k | 15.9k | 15.4k, 2, 34% |
| the same, half cut (`sp139cut`) | | | 16.7k | 8.3k | 7.8k | 7.3k |
| clock 70 s on each try (`spc70`) | 22.4k | 21.5k | 17.2k | 17.1k | 16.2k | 15.8k, 2, 34% |
| clock 35 s on each try (`spc35`) | 22.5k | 21.6k | 15.8k | 15.7k | 13.9k | 11.7k, 6, 70% |
| clock 70 s, sharing x3 (`spc70f`) | 22.4k | 21.0k | 18.8k | 18.7k | 17.0k | 15.0k, 5, 56% |
| clock 139 s, sharing x3 (`spc139f`) | 22.7k | 21.5k | 19.3k | 19.2k | 18.5k | 17.5k, 2, 34% |
| clock 139 s, ripe flag (`spr139`) | 22.8k, 2, 34% | 22.1k | 17.4k | 17.3k | 16.8k | 15.4k, 6, 59% |
| clock 70 s, ripe flag (`spr70`) | 23.1k | 22.6k | 19.1k | 19.0k | 18.5k | 18.4k, 6, 57% |
| clock 35 s, ripe flag (`spr35`) | 23.9k | 23.8k | 21.6k | 21.7k | 22.7k | 24.3k, 9, 82% |
| clock 70 s, ripe flag, half cut (`spr70cut`) | | | 19.1k | 9.6k | 10.1k | 10.0k |

**Springs alone** grow far faster than today: the slime reaches most of the
planet's charge in its first minute (83% against 69%), every crystal it
touches feeds it, and with food to spare it buds about 400 a second. It stops
at the slots, not at its food.

**It packs into sheets on its crystals.** At 5:00 and 10:00 the springs slime
is dense red sheets on and round its crystals, where today's spreads in a
wide body and threads between them. `shuttle0` looks like the springs runs, so
the difference is the shuttle, not the food. Today 22,171 of 39,021 walkers
are fed at 5:00 and 50,908 of 67,250 at 10:00; under springs 15,491 of
68,015 and 14,822 of 67,239. Some of the springs body does starve (sp0 had up
to 840 walkers at zero energy and 61 to 107 deaths a second), but the
birth-at-3 run below shows starving is not needed for the sheets.

**The clocked runs shrank because the clock held births below the ordinary
death rate.** Deaths were 12 to 34 a second, as in today's game (feat 17 to
35). Births ran at 55 to 92% of the ripening rate, and ripening needs a
walker at full energy, which only 2 to 13% were. The counter's "tries a
second" and "cell free" assume every ready walker tries each step, which is
false under a clock, so the "no room" reading in an earlier draft of this page
was wrong (review, finding 2). The slowest clocks shrank most; the 35 s ripe
clock ended above its landing (24,300). A half cut under a clock never came
back (7,300 and 10,000 at 10:00, against today's 54,800).

## Batch 4: dearer births instead of a clock

Growth with food is about (food in - upkeep) / the food a new walker costs,
so a dearer birth is the other way to slow it. `birth_energy=2` and `3` (the
energy cap with it), springs as above, no clock.

| Run | 1:00 | 2:00 | 5:00 | 5:10 | 6:00 | 7:00 | 10:00 |
|---|---|---|---|---|---|---|---|
| **Today** (`feat`) | 27.2k | 30.5k | 39.0k | 39.4k | 43.1k | 50.5k | 67.2k |
| Today, half cut | | | 39.0k | 21.5k | 25.7k | 32.7k | 54.8k |
| Springs (`sp0`) | 44.7k | 62.6k | 68.0k | 68.3k | 67.6k | 65.8k | 67.2k |
| Springs, half cut (`sp0cut`) | | | 68.0k | 36.7k, 333/s | 49.9k, 285/s | 59.8k | 66.2k |
| Birth at 2 (`sb2`) | 30.5k, 252/s | 42.1k, 207/s | 68.5k | 68.9k | 70.0k | 70.2k | 70.4k |
| Birth at 2, half cut (`sb2cut`) | | | 68.5k | 36.3k, 239/s | 48.6k, 354/s | 61.8k | 71.0k |
| **Birth at 3** (`sb3`) | 26.0k, 95/s | 31.4k, 75/s | 53.4k, 113/s | 54.5k | 59.6k | 64.2k | 69.9k |

- **Birth at 3 is within 4% of today at 1:00 and 2:00**, then faster
  (+37% at 5:00), meeting at the slots by 10:00.
- **Cuts come straight back**: three quarters back within two minutes
  (59,800 and 61,800 at 7:00, against today's 32,700), as the toy said: the
  food did not shrink, the mouths did. Part of it is freed slots, since the
  runs were at the slots when cut.
- **The sheets stay.** Birth at 3 had no walker at zero energy from 2:00 to
  10:00 and about 6 deaths a second after 5:00, yet at 10:00 it is five dense
  lumps with most of the map bare. With births at 3.0 the shuttle's fed line
  is 2.7, and 22,499 of 69,935 walkers reached it.

## Batch 5: one pot

Every walker joined to the body (fresh food news) gains the crystals' total
flow divided by the walkers, a fine step. The shuttle-on runs (`potA`,
`pot139`) were stopped or kept as a record of one failure; `potS` and
`potS139` have `thread_shuttle=0`.

| Run | 1:00 | 2:00 | 5:00 | 7:00 | 10:00 |
|---|---|---|---|---|---|
| **Today** (`feat`) | 27.2k, 5, 69% | 30.5k, 6, 73% | 39.0k, 6, 72% | 50.5k, 10, 96% | 67.2k, 11, 70% |
| Today, shuttle off (`shuttle0`) | 26.6k, 4, 68% | 30.1k, 5, 82% | 43.5k, 5, 63% | 49.7k, 5, 63% | 57.2k, 6, 64% |
| Pot, shuttle on (`potA`) | 22.6k, 4, 37% | 22.6k, 3, 54% | 28.5k, 2, 34% | 29.7k, 1, 13% | 32.7k, 1, 13% |
| **Pot, shuttle off** (`potS`) | 24.5k, 4, 68% | 30.2k, 3, 48% | 44.5k, 4, 50% | 47.3k, 5, 59% | 50.0k, 5, 50% |
| Pot, shuttle off, clock 139 s (`potS139`) | 23.0k, 3, 48% | 24.7k, 3, 48% | 33.4k, 5, 64% | 37.7k, 4, 50% | 41.6k, 5, 50% |

- **With the shuttle on, an evenly fed body leaves its crystals.** At 40 s
  18,340 of 23,075 walkers were fed, the shuttle turned them all outward, and
  the charge held fell from 68% to 13% by 50 s. The flow fell from 400 to 132
  a second, just under upkeep, so the body stayed fed enough to keep walking
  away but never full enough to bud (review).
- **With it off, the pot tracks today's game without the shuttle** to 5:00
  (24,500, 30,200 and 44,500 against 26,600, 30,100 and 43,500), then lags
  (50,000 against 57,200 at 10:00). Births start late (about 45 s, while the
  landing body fills from its start energy) and are held by room, not food:
  at 10:00 49,913 of 50,027 walkers are fed and the gain (0.0074 a second)
  beats upkeep (0.006).
- **The pot takes fewer crystals**: 4 to 5 held against today's 6 to 11.
  Estimate (review): a speck reaching a free crystal gets only the body's
  mean share, and with everyone fed the far smell sits at its floor.
- The 139 s ripe clock again costs growth (41,600 at 10:00).

## Batch 6: today's pace, and a lower fed line

Two changes on top: the pace left at today's 0.5% of the slime a second
(`set=ceiling_roof=100` only), and for springs the shuttle's fed line at 0.3
of birth energy instead of 0.9 (`thread_fed=0.3`). Springs runs:
`spring=8.4e-6 crystal_eat=0.02 set=ceiling_roof=100 thread_fed=0.3`. Pot
runs: `pot_spring=8.4e-6 set=ceiling_roof=100 thread_shuttle=0`. Each was run
with a drain and with a half cut at 5:00; the first five minutes of the two
are the same run.

| Run | 1:00 | 2:00 | 5:00 | 5:10 | 6:00 | 7:00 | 10:00 |
|---|---|---|---|---|---|---|---|
| **Today** (`feat`) | 27.2k, 5, 69% | 30.5k, 6, 73% | 39.0k, 6, 72% | 39.4k | 43.1k | 50.5k | 67.2k, 11, 70% |
| Today, drain at 5:00 (`featdrain`) | | | 39.0k | 38.9k | 43.1k | 48.5k | 65.0k, 11, 83% |
| Today, half cut | | | 39.0k | 21.5k | 25.7k | 32.7k | 54.8k, 8, 48% |
| **Springs, pace, fed 0.3**, drain (`spP3drain`) | 34.6k, 5, 63% | 42.5k, 7, 92% | 45.5k, 9, 56% | 47.3k | 53.9k | 47.3k | 57.1k, 7, 32% |
| the same, half cut (`spP3cut`) | | | 45.5k | 23.4k | 25.9k | 28.6k | 36.5k, 6, 40% |
| Pot, pace, drain (`potSPdrain`) | 23.1k, 4, 68% | 24.7k, 3, 48% | 30.2k, 5, 59% | 30.4k | 30.7k | 31.2k | 32.8k, 2, 41% |
| Pot, pace, half cut (`potSPcut`) | | | 30.2k | 15.8k | 17.1k | 18.6k | 23.6k, 3, 49% |

- **The network comes back at 5:00.** The springs slime with the lower fed
  line spreads threads and bodies over most of the map, as today's does. By
  10:00 it has let go of the left half (both runs), and its bodies are lumps
  on the crystals it kept.
- **It starts faster than today** (+27%, +39% and +17% at 1:00, 2:00 and
  5:00): births run at the pace for two minutes (167 of 173 at 1:00), then
  food binds (58 to 81 a second against a pace of 215 to 227 from 2:00 to
  5:00).
- **It lives at the edge of its food.** From 2:00 on, 22 to 1,720 walkers sit
  at zero energy at any moment (today: 0 to 34) and 2,600 to 11,300 under 0.1.
- **A drain shows, late and as a swing.** Emptying the crystal it covered most
  (655 cells, 651 covered) first freed room, so births jumped from 58 to 238 a
  second and the slime grew to 53,900 by 6:00; a minute later it starved back
  to 47,300 (1,720 at zero), then grew again. Today's slime shows almost
  nothing (65,000 at 10:00 against 67,200 without the drain).
- **A half cut sticks harder than today**: 36,500 at 10:00 against 54,800,
  births 50 a second on average against today's 131. Fewer walkers drink
  less, and the cut slime let go of crystals (5 held to 3 within a minute).
- **Surges as today**: 38 by 10:00 against 37 (food eaten 8.8 a second
  against 8.4).
- **The pot with the pace is too slow** (30,200 at 5:00): every walker is
  ready at once, so the pace's lottery mostly picks walkers inside the packed
  body, which have no free cell.

## Batch 7: clean runs and six paired maps

Scott (12-01 01:16Z): "Slimes already and are supposed to pack around
crystals (whole still probing for new food/crystals and raiding). Why do they
give up on far crystals?" Batch 6's two 10-minute springs runs had both been
hit at 5:00 (a drain, a half cut), so first the same arm was run with nothing
done to it (stills every 2 minutes), then today (`lw-feat`) against springs
(`lw-spring2`, `spring=8.4e-6 crystal_eat=0.02 set=ceiling_roof=100
thread_fed=0.3`, today's pace) on planet 2 of four more run seeds
(1796057730 to 33), stills at 5:00 and 10:00. Same seed, same map: the
stills show the same crystals and walls in both arms (Scott 12-01 01:55Z:
"make sure you use the same planet"). Map 1 is 1796057728, map 2 ...29;
today's arm on maps 1 and 2 is `feat` and `featB`.

| Map (crystals) | Walkers 1:00, today / springs | 10:00 | Held at 10:00 | Charge held | Under 0.1 energy at 10:00 | At zero |
| --- | --- | --- | --- | --- | --- | --- |
| 1 (14) | 27.2k / 34.6k | 67.2k / 63.4k | 11 / 13 | 70% / 80% | 625 / 4,036 | 11 / 50 |
| 2 (22) | 30.1k / 38.1k | 56.2k / 42.8k | 10 / 8 | 48% / 31% | 5,708 / 6,860 | 175 / 952 |
| 3 (22) | 28.2k / 39.4k | 37.3k / 68.0k | 7 / 11 | 31% / 57% | 6,461 / 8,820 | 225 / 202 |
| 4 (11) | 22.9k / 27.4k | 60.0k / 31.2k | 8 / 7 | 70% / 72% | 268 / 6,310 | 0 / 597 |
| 5 (11) | 27.6k / 30.8k | 52.2k / 51.9k | 9 / 10 | 65% / 85% | 4,376 / 13,738 | 63 / 1,038 |
| 6 (14) | 33.4k / 38.7k | 47 / 43.4k | 0 / 7 | 0% / 52% | 0 / 12,746 | 47 / 1,279 |

Sign tests over the six maps (two-sided): springs bigger at 1:00 on 6 of 6
(p 0.03, +12% to +40%); bigger at 10:00 on 2 (p 0.69); more crystals held
on 4 (p 0.69); more charge held on 5 (p 0.22); more walkers under 0.1 on 6
(p 0.03). With five measures none survives a Bonferroni correction (0.01).

- **Springs does not give up far crystals when left alone.** On map 1 it
  held all 14 from 6:00 to 8:00 and 13 at 10:00, with rings and threads over
  the whole map like today's best run.
- **It runs hungrier and swings more late.** Maps 4 and 6 fell about 30%
  between 5:00 and 10:00 (45.6k to 31.2k, 62.3k to 43.4k).
- **Runs are chaotic.** `featclean` (today, map 1, stills at 2, 4, 5, 6, 8
  and 10 minutes) matched `feat` to the step through 2:00 and then parted:
  43.4k with 3 crystals and upkeep x1.53 at 10:00, against 67.2k with 11.
  A still (`at=`) changes the run after it. One run per map is one draw.
- **Today's slime died out on map 6.** At 5:00 it was thin strands along the
  map's edges, off its crystals (cover 5 to 65 cells a crystal), with 1,381
  walkers at the shuttle's fed line; by 6:00 none was ready to breed (born 4
  a second of a pace of 60) and it starved to 47 by 10:00 under a ceiling of
  23,000 to 54,000 (6:00 to 8:00), upkeep x1.00. Its specks timed out 76%.
  Not a food question; it breaks Scott's 11-30 19:35Z ruling and goes to the
  behaviour work. Still: [`stills/map-six.jpg`](stills/map-six.jpg).

Log extracts (every 30 s: ceiling, crystals, risk, births) are in
[`raw/batch-7/`](raw/batch-7/).

## Batch 8: every slime type

Scott's card (12-01 02:54Z): "Test springs on every slime type". The same
two arms as batch 7 (today, and springs with today's pace, `spring=8.4e-6
crystal_eat=0.02 set=ceiling_roof=100`, `thread_fed=0.3` on the Sprawler)
on each slime type's planet of the twelve-step run (depth 1 Drifter, 2
Sprawler, 3 Trunk, 5 Swarmer, 7 Sporer, 9 Sleeper, 10 Grudge, 12 Dozer;
default pip), run seeds 1796057740 to 43, slime alone 10 game minutes
(`hand=idle set=wipe_ends=0`), on Scott's GTX 1070 from
[`census/`](census/README.md) (main `c018d9cc0` with the patch; 64 games, all
exited 0). Extract: [`raw/census-every-type.tsv`](raw/census-every-type.tsv)
(walkers at 1, 2, 5 and 10 minutes, crystals and charge held, walkers under
0.1 energy, upkeep, landing size and ceiling at 10:00; the full
`summary.txt` stays on his PC).

| Slime type | Today at 10:00 (mean) | Springs | Springs / today | Today / landing | Springs / landing |
| --- | --- | --- | --- | --- | --- |
| Drifter | 39,838 | 19,430 | 0.49 | 1.7 to 2.7 | 0.9 to 1.2 |
| Sprawler | 10,288 | 14,078 | 1.37 | 0 to 2.0 | 0 to 2.4 |
| Trunk | 74,597 | 28,894 | 0.39 | 1.7 to 3.0 | 0.6 to 1.2 |
| Swarmer | 115,510 | 56,938 | 0.49 | 1.8 to 3.0 | 0.8 to 1.9 |
| Sporer | 178,242 | 57,213 | 0.32 | 1.6 to 2.7 | 0.4 to 1.1 |
| Sleeper | 251,586 | 244,374 | 0.97 | 2.0 to 2.3 | 2.0 to 2.2 |
| Grudge | 103,932 | 27,472 | 0.26 | 0.4 to 1.3 | 0.1 to 0.4 |
| Dozer | 127,835 | 94,875 | 0.74 | 0.3 to 0.5 | 0.3 to 0.4 |

Sign tests over the 32 pairs (two-sided): springs smaller at 10:00 on 29
of 31 (one tie, both wiped; p 5e-7), on all four maps of every type but the
Sprawler (bigger on 2 of 3); bigger at 1:00 on 14 of 32 (p 0.60); more
crystals held at 10:00 on 6 of 21 (p 0.08). The first survives any
correction.

- **Springs ties size to the planet's charge, not its landing.** Today's
  ceiling counts the charge held times a density set at landing (3 times
  the landing over three quarters of the charge), so every type grows
  toward its roof. Under springs the slime levels off near spring x held
  charge / upkeep (about 0.042 x the held charge at 8.4e-6), and every type
  has the default shape's upkeep (0.0002; neither `tiers.rs` nor `run.rs`
  sets it). Landings grow with depth (1 + 0.2 a step times the tier's
  size, `run.rs`) while crystal charges come from biome tables that do not,
  so walkers a unit of charge rise about 3x from depth 1 to 12. The rate
  that reaches today's ceiling is 2.5 to 3.4 times the tested one on the
  Drifter, 2.6 to 4.8 on the Trunk, 1.7 to 3.8 on the Swarmer, 2.7 to 7.3
  on the Sporer and 8 to 28 on the Grudge (the independent review, 12-01;
  this page first read it as each type's appetite, which the code does not
  bear out). The springs Drifter sits flat at about 1.1 times its landing
  from 2:00 to 10:00: a food balance, not slow growth.
- **A rate set at landing would close most of it, untested.** spring =
  upkeep x today's density gives today's ceiling as the food balance by
  construction, and follows sizes, pips and charges with no hand tuning. It
  leaves out the cap a walker drinks (`crystal_eat` must scale with the
  rate, or a deep planet's slime must cover every cell of a crystal to
  draw its flow), growth that is not food (the Sleeper's dream buds cost no
  energy and its sleepers pay no upkeep, which is why it matched; the
  Dozer's sleepers die, so it shrank in both arms), and the Sprawler's
  lanes stacking up to 4 walkers on a crystal cell. Across seeds of one
  type the matching rate varied 1.5 to 3.5 times, so expect about 50% either
  way. A lab thread tests it (12-01).
- **What weakens the comparison** (none overturns the 20 of 20 on the five
  types that pack crystals): "today" is `c018d9cc0`, before
  `Rules::ceiling_keep` and the Trunk's spring; the rate was set on the
  Sprawler at the hard pip, which lands it at 24,000 to 30,000 against
  10,000 to 13,000 here; the idle squad fires at slime in its reach, and
  raids and hunts grow with depth; the still at 5:00 changes the run after
  it, so 10:00 is one draw past a nudge; landing sizes differ up to 6%
  between arms.
- **Today's slime does not always grow when left alone.** The Sprawler
  died out on 2 of 4 maps in both arms (seed 40 wiped by 3:07 today and
  3:51 with springs; seed 41 at 659 walkers today, 5,263 with springs). The
  Dozer shrank to 0.3 to 0.5 of its landing (91,000 to 172,000 from
  248,000 to 323,000) under ceilings of 553,000 to 970,000, and the Grudge
  ended at 0.4 to 1.3 of its landing. Both break Scott's 11-30 19:35Z ruling
  that every slime, given time and no soldier pressure, takes every crystal
  and grows to its most. (An idle squad still fires at slime in its reach,
  so "alone" is not quite alone near the landing.) These are behaviour
  questions, not food ones; a new Enemy thread takes them (12-01), and
  until they are fixed neither arm is a fair baseline for those three.

## What it means for the design

> **Revised after batch 7.** Springs with today's pace played close to today
> on planet 2 with one key changed (the shuttle's fed line). The cost is in
> the other slime types, which read energy in their own ways and are
> untested. The Claude Doc now recommends running the same paired check on
> every slime type's planets first; the food budget on today's ceiling stays
> the cheaper fallback. The paragraph below is the morning's reading.

Today's ceiling already works like a food budget added up for the whole
slime (the charge it holds, times a rate, is the most walkers it keeps), with
the walkers themselves overfed so the body has food to spread on. The game's
behaviours were built on that spare food. Making each walker live on what it
drinks is the more honest simulation, but it turns the slime into a different
animal that holds less and packs more, and each behaviour would need retuning
to get today's play back. The recommendation (the Claude Doc this report
backs) is to make the ceiling's budget a real food sum first (crystal flow,
pumps, upkeep), keep the walkers' spare food, and leave walker-level springs
as a lab branch with its known path: springs, today's pace, and the readers
of energy retuned one by one.

## What the review corrected

The independent review ([review.md](review.md)) found, and this page now
says:

1. The clock tested ticked only at full energy, unlike the toy's cooldown;
   "the speed limit makes it worse" holds only for that rule.
2. The clocked runs shrank because births fell below the ordinary death
   rate; the "no room" reading came from a counter that assumes every ready
   walker tries each step.
3. The grey bands in the later stills are map walls in main's new wall look
   (#1014), not dead slime.
4. The lumps come from the Sprawler's shuttle needing a fed (banked) body,
   not from food failing to reach the far body; birth at 3 lost its network
   with no walker at zero.
5. Springs stop at the slots, not at a food limit.
6. Smaller: about a fifth, not a tenth, of a crystal's cells drink its whole
   flow; "mean energy 1.54" was the toy's number; sharing's reach grows with
   the square root of time (about 73 cells in 10 minutes).
7. Springs triple the surge meter (it counts food eaten: 59 surges by 10:00
   against today's 37); the pot nearly stops it (8), because it still counts
   eating per cell.

## Notes for whoever builds it

From the review's reading of the pot code (`ceiling.rs`, `life`):

- Divide the flow by a GPU count of fresh, ordinary walkers, not by all
  living ones: stale walkers, specks, dormant walkers (the Sleeper) and
  spores get nothing, so about a tenth of the flow is lost now, more on those
  planets.
- The pot runs inside the ceiling's once-a-second update; it must not depend
  on the ceiling rule being on.
- An even gain under a cap moves every walker's energy together, so every
  rule that reads energy flips for the whole body at once: the shuttle, the
  far smell's hunger, budding, the fed-swell look. Each needs a new key (the
  pot's balance, or distance from food).
- A short pot thins the body evenly, not from its far end; only withering
  cuts from the far end.
- The surge meter must count the pot's flow, not per-cell eating.
