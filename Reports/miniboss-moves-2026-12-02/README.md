# Mini-boss moves (2026-12-02)

The owner, 12-02 00:21Z: "In my play, I haven't noticed big differences
between them other then color, but they should behave different, they
should be better at getting to the soldiers or base." The behaviour doc
(https://claude.ai/artifact/KhWzJtJEAG4yJftix66a9e) proposed one
signature move per kind; he picked "All six, in the doc's order" (card,
00:28Z). This folder holds the measurement and the first step.

## Before: what his play logs show

His 26 play logs from 11-26 to 12-01 (planets 2 to 6), the `boss` lines
every 5 s, read with `tools/bosslog.py` and `tools/bossmove.py` (argument:
the folder of logs). World units; a soldier walks 20 a second.

| Kind | Formed | Broken / Spent / Fizzled | Formed this far (median) | Closest (median) | Within 30 | Pace | Closing | Stuck |
|---|---|---|---|---|---|---|---|---|
| Hunter | 17 | 6 / 7 / 4 | 293 | 77 | 2 of 14 | 3.2 /s | 1.0 /s | 16% |
| Pinwheel | 25 | 11 / 8 / 6 | 117 | 41 | 3 of 19 | 2.0 /s | 1.0 /s | 21% |
| Sapper | 8 | 5 / 3 / 0 | 214 | 48 | 2 of 8 | 1.8 /s | 0.2 /s | 33% |
| Leech | 14 | 5 / 9 / 0 | 140 | 81 | 3 of 14 | 0.6 /s | 0.4 /s | 49% |
| Wanderer | 17 | 4 / 11 / 2 | 185 | 44 | 3 of 15 | 1.2 /s | 0.6 /s | 30% |
| Mortar | 9 | 8 / 1 / 0 | 108 | 45 | 1 of 9 | 1.7 /s | 0.0 /s | 8% |

No soldier was bitten to death by a mini-boss in those logs (three fell
within 40 units of a hunter, all burned by his own fire).

## Step 1: form at the front, and the Pouncer

What was built is in `wiki/world/run.md`, *Mini-boss moves*. Staged on
planet 2 (`run=1795119328:2 mode=squads hand=greedy set=boss_kind=1
set=boss_every=25 set=boss_first=15 set=boss_first_sd=0
set=boss_pounce_every=8 set=boss_front=30 set=boss_front_crowd=0.5`,
lavapipe; step 2 of a run sits below curve place 2, where the run gives
no mini-bosses, so the keys stand in for planet 3's): the hunter formed
112 units from the squad (the logs' median 293), walked to 49 in 9 s,
crouched, leapt at 0:30 from 216,124 to 174,148 with 1,245 members and
landed on the squad; two soldiers fell to it by 0:32. Before the pounce
the line was blocked by rock from 97 to 65 units, so it walked.

| Clip | Zoom | What to look for |
|---|---|---|
| [pounce-z6.mp4](pounce-z6.mp4) | 6 | 0:26 to 0:33: the violet body comes down the slope, sits still and tight (the crouch), streaks across in one throw and lands on the squad by the crystal |
| [pounce-z12.mp4](pounce-z12.mp4) | 12 | the landing, close |
| [pounce-z6-strip.jpg](pounce-z6-strip.jpg) | 6 | 28.9 s crouching, 29.8 s, 30.4 s in the air, 31.1 s landed |

The CPU test `a_pouncer_crouches_then_leaps_at_its_prey`: leapt 26.5
cells, landed 6.6 from the spot.

Cost: all of it runs once a game second on the CPU (one push burst a
pounce, a line test a second while in reach); nothing a step.
