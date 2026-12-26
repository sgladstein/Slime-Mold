# The slime's spread: a slow front on fresh ground (12-11)

The Slime fights lane, for Scott's ask (12-11 07:28-07:30Z, relayed): "The
slime still seems to get to every crystal on the map almost immediatly. I
thought we changed that?" ... "Compare it to the old slime" ... "Dec 1. Right
now I think we are at all crystals touched by 10 seconds. Your picture sounds
good". The picture he approved: about half the crystals untouched at 1:00,
with attacks as strong as today's.

Page: https://claude.ai/artifact/A9GB3hbPwY4HvmzanznazM (this folder's
`index.html`, built by `make.py` from `page.html`; the film and pictures
beside it).

## Dec 1 against today

The build before food-sized slime (main `aba40a108`, 12-01 20:38Z, the
parent of #1052) against main 12-11, planets 1-4 x seeds 1-2, the squad
standing still, a play-log line a second (scratch `LARDER_COVER`). The 8 maps have 8
to 17 crystals each (about 13, the one the slime starts on included);
summed over them, crystals with any slime at 10 s 60 of 102 on Dec 1 and
57 of 103 today (about 7 a map); at 1:00 75
and 76; 20 or more cells at 1:00 44 and 48. The start blob covers 17-27 of
them. The pace never changed. `dec1-vs-today-p1.jpg`, `-p3.jpg`: seed 1 at
1, 10, 30 and 60 s.

## The lab (#1313, never merged)

`claude/pace-lab-1796974179`. The run bot, planets 1-4, 5 minutes a game,
on GitHub (Arms). "Any slime" is one covered cell on the crystal.
Crystal counts are summed over a batch's maps (8 to 17 crystals a map).
"Planet" here is the run's step: step N plays the slime nearest the
run's curve there (`curve_depth`), so steps 3 and 4 are both the Trunk and
the Swarmer comes at step 5. Every "planet 4" below is the Trunk's
second step.

| batch | arm | any slime 0:10 | 1:00 | soldiers lost | maps lost | slime 2:00 |
|---|---|---|---|---|---|---|
| 1-3 (16 maps, 201 crystals) | today | 109 | 109 (54%) | 123 | 0 | 1 |
| 1 | slow front 0.05 (`step` 0.05, `step_by` 0.95:1, `trail_scale` 0.02; attackers keep the tube's pace) | 61 | 75 (37%) | 21 | 0 | 0.87 |
| 2 | + full pace within 100 cells of a soldier (`fresh_near`) | 63 | 86 (43%) | 41 | 0 | 1.01 |
| 3 | smaller start (40% of the walkers) | 74 | 84 (42%) | 28 | 0 | 0.50 |
| 3 | f05n100 + food 2.5 a crystal (`spring_auto`) | 69 | 95 (47%) | 83 | 1 | 0.96 |
| 4 (own today: 108, 128 lost, 1 map) | + bite 6 (`lunge_bite`) | 71 | 95 of 187 | 142 | 4 | 0.96 |
| 4 | food 3.5 | 63 | 93 (46%) | 102 | 3 | 1.04 |

Batch 4 by planet (food 3.5): soldiers lost 21 / 50 / 18 / 13 against
33 / 21 / 49 / 25: the slow front moves each planet's fights differently.
Why a slower slime bites less with the same size and the same waves: a
lunging walker bites by the food it carries (1 + `lunge_bite` x its
energy), and a slime on fewer crystals carries less (planet 1 seed 1: the
same wave at 2:41, 5,838 walkers against 5,750, killed nobody where today's
killed 14).

Batch 5, each planet its own keys, 8 maps a planet (396 crystals), on main
with the Trunk's amber spread (#1310):

| planet | today | t1 | t2 |
|---|---|---|---|
| 1 Drifter (t1 food 2.5 bite 6; t2 food 2.5 bite 5) | 33 lost (0 maps); 46 / 48 of 78 at 0:10 / 1:00 | 54 (1) | 36 (1); 25 / 42 of 78 |
| 2 Sprawler (slow front at its step 1.5; t1 today's food; t2 food 2.0) | 48 (1) | 76 (4) | 61 (3) |
| 3 Trunk (t1 food 2.5; t2 a 0.15 front, food 2.5) | 73 (2) | 37 (0) | 10 (0), 7 maps |
| 4 Trunk again (t1 food 2.5 bite 8; t2 bite 6) | 50 (0) | 26 (0) | 26 (0), 6 maps |

All planets: any slime at 0:10 52% today, 33% either row; at 1:00 51%
against 42-43%. The software GPU's step time a game second 1.03x.

Batch 6 (Arms 48799533222), steps 2-4 on main with planet 1's slow
front (#1319), 8 maps each; soldiers lost (maps lost); any slime at 0:10
and 1:00 of the planet's crystals; the slime at 2:00 against today's on
paired maps:

| planet | today | a | b |
|---|---|---|---|
| 2 Sprawler (a: its tubes at 1.0 not 1.5, food 2.5; b: fresh step 0.3 at its own 1.5) | 48 (1); 29 / 27 of 92 | 54 (2); 12 / 18; 1.32x | 78 (3); 19 / 30; 0.76x |
| 3 Trunk (a: food 2.5, `call_keep` 0.8; b: a 0.15 front, food 2.5, `call_keep` 0.8) | 89 (3); 64 / 65 of 110 | 30 (0); 46 / 49; 0.95x | 24 (0); 49 / 55; 0.92x |
| 4 Trunk again (a: food 3.5; b: food 2.5, `surge_haste` 4) | 32 (0); 66 / 62 of 116 | 31 (0); 40 / 58; 1.06x | 23 (0); 44 / 63; 0.97x |

Step 2's a won 4 maps of 8 by 5:00 against today's 6 (its slime at 5:00
43k against 20k). The software GPU's step time 1.01-1.02x.

## Landed

Planet 1 (the Drifter), batch 5's t2 keys in `run.rs` `DRIFTER_KEYS`
(#1319): in band (soldiers lost 1.09x, maps lost within one, the slime at
2:00 0.90x). The port replays the lab arm exactly (planet 1 seed 1, 60 s).

Planet 2 (the Sprawler), batch 6's a in `SPRAWLER_KEYS` (12-11, on the
recommended answer of his card of 11:4xZ): soldiers lost 1.13x, maps lost
2 against 1, crystals with slime at 0:10 12 against 29, the slime at 2:00
1.32x. Its port replays the lab arm exactly (planet 2 seed 1, 60 s).

The Trunk (steps 3 and 4) keeps today's pace: tier keys cover both steps,
and on step 3 no row came in band in three batches (soldiers lost
0.16-0.51x today's: the slow front starves its amber springs, which are its
kills), though step 4 did (a: 0.97x). The Swarmer and the slimes after it
were not tried until 12-24.

The Swarmer (steps 5 and 6), 12-24 (lab #1437, Arms 51562389045, 8 seeds a
step, 300 s; crystals first touched from the play log's `touch` lines, since
main has no `cover` lines): the Drifter's keys with food 3.5 in
`SWARMER_KEYS`. Crystals touched by 1:00 88 -> 62 of 126 (step 5, 49% clean)
and 90 -> 76 of 124; soldiers lost 27 -> 27 and 38 -> 40, a map lost each;
the slime at 5:00 0.87x (food 2.5: the same spread, 0.73x). Whole-planet
sweeps (all 36 pairs): 6 differ, 3 each way.

Steps 7-9, 12-25 (labs #1442 and #1444, 8 seeds a step, 300 s). The Sleeper
(step 9) with the Swarmer's keys: crystals touched by 1:00 153 -> 130 of
253 (49% clean), soldiers lost 41 -> 50, a map lost each, the slime at 5:00
1.1x; landed. Whole-planet sweeps: 10 pairs in at landing, none differ.
The Sporer (steps 7-8) does not take it: touched by 1:00 150 -> 98-115 of
208 and 165 -> 96-130 of 222, but soldiers lost 105 -> 15-20 and 80 -> 13-28
in every version (the Swarmer's keys; the slow step alone; without the fuel
bite; `fresh_near` 200).

The Grudge (steps 10-11), 12-25 (lab #1448, the Swarmer's keys): touched by
1:00 127 -> 100 of 224 and 153 -> 95 of 265, but soldiers lost 66 -> 39 and
74 -> 13, maps lost 2 and 0 both. Not landed. The Dozer (step 12) was not
tried: it raids on a timer as the Grudge does.

## Not kept

A smaller start (dead ends) and the slow front alone (dead ends: it moved
bites, not only the spread). Readers: `research/slime-model/pace_read.py`
(the lab's play-log `cover` lines every 10 s); predictions and scores in
`research/slime-model/predictions.md`.
