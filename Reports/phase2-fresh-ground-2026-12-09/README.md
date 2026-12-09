# Slow fresh ground: the slime-fight roadmap's phase 2 (2026-12-09)

Thread "Find what makes slime fights fun", the slime-fight roadmap's phase 2
([roadmap doc](https://claude.ai/artifact/SHcFpGXvM7UDmRzGB7ETLQ), *Phase 2
first results*). The owner's 12-06 note: "Why does the slime explore the map
so fast... every crystal in less than 20 seconds." Phase 2 asks whether
fresh ground can be slow enough that you see slime creep to a new crystal,
without weakening the fight. Its pass line: a median first touch of fresh
crystals of 8 s or more on planets 1 to 4, and the slime at 5:00 within 10%
of today's.

Lab branch `claude/phase2-lab-1796849139` (draft PR #1263, never merged).
Predictions and scores, each written before its run:
`research/slime-model/predictions.md`, 12-09 20:46Z, 20:55Z and 21:33Z.

**In short:** today's slime already sits on the line (median first touch 8
to 13 s; 2 to 10 s on 12-06's measure, which used the idle hand). The
12-06 lever, fast tubes with a slow front, pushes planet 1 to 16 s, but it
slows every attack that crosses open ground: soldiers fell 25 against 118
over 40 games. Letting attacking slime keep the full step gives planets 3
and 4 their bites back, not planet 1's: a slime that reaches its crystals
later eats less and has 0.57x the walkers at 5:00. Neither form lands.

## The measure

The play log's `touch t= crystal= cells=` line (#1262): the first second a
crystal has 20 or more covered cells. A fresh crystal is one first touched
after t=1 (the landing covers some at once). Pooled per planet over five
maps (run seeds 1, 2, 3, 1796057728, 1796057729; the last two are 12-06's),
touches up to 40 s, the run bot (`scripts/run-bot-plan.txt`).

## Today, and the slow front over 40 s (software Vulkan)

Arm `slow`: engine keys `step=0.35 step_by=0.65:1 trail_scale=0.02` (0.35
of the step on fresh ground, the full step in a full tube); on planet 2 the
Sprawler's own 1.5 kept (`step=0.525 step_by=0.975:1`), since command-line
engine keys apply over the tier's.

| planet | median today | median slow | under 8 s today | under 8 s slow | fresh reached today / slow | slime at 40 s, slow / today |
|---|---|---|---|---|---|---|
| 1 Drifter | 8 s | 16 s | 12 of 25 | 5 of 19 | 25 / 19 | 1.00 |
| 2 Sprawler | 13 s | 9 s | 7 of 19 | 3 of 7 | 19 / 7 | 1.12 |
| 3 Trunk | 8.5 s | 13 s | 14 of 34 | 6 of 24 | 34 / 24 | 0.88 |
| 4 Swarmer | 7.5 s | 9 s | 17 of 34 | 13 of 29 | 34 / 29 | 0.99 |

Planet 1 seed 1796057729, today's fastest map (median 4 s), 0:01 to 0:40
(`p1-seed1796057729-0-40s.mp4`, 0:15 and 0:30 below): today sends a spray of
specks over the dark ground; the slow front reaches the crystal by the
squad as one thick finger along its tube. Turning the budding allowance off
(`set=bud_allowance=0`, seed 1) left the medians at 12, 15, 8 and 8 s.

![Planet 1 at 0:15 and 0:30, today left, slow front right](p1-seed1796057729-slow-front.jpg)

## Batch 1: five-minute games (GitHub, run 48403265295)

The same 20 maps, 300 s, `now` against `slow` (`batch1-games.txt`;
`python3 research/fun/arms_phase2.py slow Reports/phase2-fresh-ground-2026-12-09/batch1-games.txt`).

| planet | median now / slow | slime at 5:00, open in both | fell now / slow | lost now / slow | won now / slow |
|---|---|---|---|---|---|
| 1 | 9 / 16 s | 65,338 / 48,982 (0.75) | 36 / 1 | 0 / 0 | 0 / 0 |
| 2 | 12 / 16 s | too few open | 0 / 0 | 0 / 0 | 3 / 3 |
| 3 | 9 / 13.5 s | too few open | 39 / 4 | 3 / 0 | 1 / 2 |
| 4 | 8 / 9 s | 77,519 / 80,721 (1.04) | 43 / 20 | 0 / 0 | 0 / 1 |

The planet 1 waves fire in the same second (within 3 s on all five seeds)
and as big (3,200 to 5,500 lunging), then cross open ground at a third of
the pace into the guns. On GitHub's runners today's medians are 9, 12, 9
and 8 s: already at the line.

## Batch 2: the slow front for foragers only (run 48410843438)

Lab change (`lab-attackers-keep-tube-step.diff`, `engine.wgsl`): with
`trail_scale` on, a walker that is scared (panic, surge, muster march,
lunge, all through `panic_to`) or in a raid lump takes the full tube step
wherever it stands. Arm `slowfa`, the same keys and maps
(`batch2-games.txt`). The `now` games repeat batch 1's exactly, to the
walker: GitHub's runners replay a game.

| planet | median now / slowfa | slime at 5:00, open in both | fell now / slowfa | lost now / slowfa | won now / slowfa |
|---|---|---|---|---|---|
| 1 | 9 / 14.5 s | 50,319 / 28,638 (0.57) | 36 / 16 | 0 / 1 | 0 / 0 |
| 2 | 12 / 13 s | too few open | 0 / 1 | 0 / 0 | 3 / 3 |
| 3 | 9 / 14 s | too few open | 39 / 25 | 3 / 1 | 1 / 2 |
| 4 | 8 / 9 s | 83,756 / 81,526 (0.97) | 43 / 38 | 0 / 0 | 0 / 0 |

Planet 1's 16 fell all in one game (seed 2), where a comeback at 3:11
(4:15 today) wiped the squad; the other four maps lost none, against 28.
On seed 1796057728 the bot had cut the slime to one walker by 5:00.

The pre-registered land line (touches 8 s or more on all four, planet 1
fell at least 0.7x, planets 1 and 4 slime at 5:00 within 10%, games lost
within one of today's) fails on planet 1's fell (0.44x) and size (0.57x).

## Why, and what would change it

Food comes from crystals held. A front that reaches crystals later holds
less food for longer, so the slime is smaller by the time its waves fire
(the likely cause; not split out by a run). Planet 1 lands on one crystal
and has few, so every late one counts; planets 3 and 4 often land on
several at once (up to 6 covered at t=1 on these maps) and barely notice. The slime-closing line of the roadmap (1.75 to 1 gun
range in 5 s or more) was not measured: the play log's `near` grid is one
gun range a cell.

It would be worth trying again with a bigger planet 1 slime to pay for the
slower spread (a tuning choice, Direction's numbers), or if the owner sees
slime racing across a map in play. The 12-06 card (fast tubes / slower
everywhere / leave pace) closes on "leave pace" unless he picks otherwise.
