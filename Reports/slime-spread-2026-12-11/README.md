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
standing still, a play-log line a second (scratch `LARDER_COVER`): crystals
with any slime at 10 s 60 of 102 on Dec 1 and 57 of 103 today; at 1:00 75
and 76; 20 or more cells at 1:00 44 and 48. The start blob covers 17-27 of
them. The pace never changed. `dec1-vs-today-p1.jpg`, `-p3.jpg`: seed 1 at
1, 10, 30 and 60 s.

## The lab (#1313, never merged)

`claude/pace-lab-1796974179`. The run bot, planets 1-4, 5 minutes a game,
on GitHub (Arms). "Any slime" is one covered cell on the crystal.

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
| 4 Swarmer (t1 food 2.5 bite 8; t2 bite 6) | 50 (0) | 26 (0) | 26 (0), 6 maps |

All planets: any slime at 0:10 52% today, 33% either row; at 1:00 51%
against 42-43%. The software GPU's step time a game second 1.03x.

## Landed

Planet 1 (the Drifter), t2's keys in `run.rs` `DRIFTER_KEYS`: in band
(soldiers lost 1.09x, maps lost within one, the slime at 2:00 0.90x). The
port replays the lab arm exactly (planet 1 seed 1, 60 s). Planets 2-4 keep
today's pace; whether to keep tuning them is his card (12-11 11:4xZ).

## Not kept

A smaller start (dead ends) and the slow front alone (dead ends: it moved
bites, not only the spread). Readers: `research/slime-model/pace_read.py`
(the lab's play-log `cover` lines every 10 s); predictions and scores in
`research/slime-model/predictions.md`.
