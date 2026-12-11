# Prediction log

Every prediction about the slime is written here, as a number, before the
run that tests it, and scored after. Started 2026-12-07 on Scott's ask
("Why do our predictions keep being wrong? ... Do it"), thread "Find what
makes slime fights fun".

Format: date and time written | what is predicted | by what (model, version,
or reasoning) | the run that tests it | result | scored.

## 2026-12-07 19:28Z: six rule variants never run before

Model `sim.py` (stock model: births = min(pace, beta x s_free x N x g(ebar)),
income x (1 - waste(ebar)), energy stock), parameters fitted on the 20
replay arms of the catchment test, mode B (kills and crystals held taken
from the kills-stick run of Scott's 12-06 planet 1 replay, kills scaled by
(N / N_ref)^0.7). Raw: `blind_predictions.txt`. Runs: `blind.txt` on the
same replay.

| Arm | Keys | Slime / landing 1:00 2:00 3:00 4:00 | Regrowth by minute 1-2 2-3 3-4 |
|---|---|---|---|
| stick1pct | `set=ceiling_pace=0.01` | 1.29 1.30 1.46 1.63 | 1.01 1.23 1.28 |
| c6b1 | caps off, carry 1, `catch_k=6 catch_pay=1` | 0.86 0.41 0.23 0.13 | 0.00 0.23 0.25 |
| p16 | caps off, carry 2, `catch_k=16 catch_pay=1` | 1.16 0.95 0.91 0.88 | 0.67 0.91 0.93 |
| tight05b1 | caps off, carry 1, `spring_auto=0.5` | 0.86 0.48 0.37 0.35 | 0.17 0.64 0.88 |
| dread20 | caps off, carry 1, `catch_dread=20` | 1.14 0.91 0.74 0.76 | 0.64 0.64 1.04 |
| food075 | caps off, carry 2, `spring_auto=0.75` | 0.96 0.77 0.74 0.79 | 0.65 0.94 1.12 |

Result (scored 19:35Z, `score_blind.py`): regrowth by minute, actual

| Arm | Actual 1-2 2-3 3-4 | Error |
|---|---|---|
| stick1pct | 0.57 1.17 1.40 | +0.44 +0.06 -0.12 |
| c6b1 | 0.04 0.13 0.36 | -0.04 +0.10 -0.11 |
| p16 | 0.73 1.27 1.72 | -0.06 -0.36 -0.79 |
| tight05b1 | 0.22 0.59 0.92 | -0.05 +0.05 -0.04 |
| dread20 | 0.30 0.97 1.48 | +0.34 -0.33 -0.44 |
| food075 | 0.56 1.11 1.15 | +0.09 -0.17 -0.03 |

Mean error 0.20 (the rule of thumb "caps off 100%, pace cap its pace" 0.43);
11 of 18 within 0.15; pass or fail on the 60% line right on 14 of 18 (rule of
thumb 10). Scored: **useful for ranking, not for a result near the line.**

## 2026-12-07 20:57Z: births that need food (less crystal food, kills stick kept)

(Commit ea210b5, 20:57:15Z, pushed before the runs began; the header first said
21:08Z, a slip.)

Scott 20:17Z: "is there a way to make it so that births need food and not
room?"; 20:54Z "test it out." Arms: `spring_auto` (K, crystal food a second;
1.5 today) at 0.75 (half), 0.5 (a third) and 0.3 (a fifth), kills stick on
(main's pace cap), carry 2. Runs: his 12-06 planet 1 replay (`rep3.sh`) and
the left-alone batch (planets 1-7, 16 games an arm, half culled at 5:00).

**Replay**, model `sim.py` mode B, P_all (`predict_food.py`; the model's own
stick line is there to show its bias: stick actually ran 1.11 0.69 0.49 0.36,
regrowth 53%):

| Arm | Slime / landing 1:00 2:00 3:00 4:00 | Regrowth by minute 1-2 2-3 3-4 | 4 min |
|---|---|---|---|
| stick (K 1.5) | 1.06 0.74 0.57 0.44 | 0.44 0.58 0.52 | 60% |
| fs075 (K 0.75) | 0.93 0.63 0.48 0.35 | 0.42 0.56 0.49 | 49% |
| fs05 (K 0.5) | 0.86 0.52 0.38 0.27 | 0.27 0.53 0.46 | 34% |
| fs03 (K 0.3) | 0.86 0.41 0.27 0.18 | 0.00 0.44 0.42 | 18% |

**Left alone** (reasoning, not the model, which has no left-alone mode:
today's batch 2 kills stick 1.72x at 5:00, 1.61x at 10:00, back to 90% in a
median 190 s, never on 4 of 16; planet 1 alone without the pace cap K 0.5 grew
0.80 of kills stick and K 0.3 0.47, and the two brakes together bite a little
more than the tighter one alone):

| Arm | 5:00 median | 10:00 median | Back to 90% after the cull | Below landing at 10:00 |
|---|---|---|---|---|
| stick | 1.72x | 1.60x | 190 s, never on 4 | 1 |
| fs075 | 1.60x | 1.45x | 210 s, never on 5 | 2 |
| fs05 | 1.35x | 1.15x | 280 s, never on 8 | 5 |
| fs03 | 0.85x | 0.65x | never on 14 | 13 |

Also predicted: births follow food in fs05 and fs03 (births use under half the
kills-stick allowance on the replay; under 10% of crystal food wasted at the
carry cap, against a third to four fifths today).

Result, replay (scored 21:03Z, `food_check.py` on the runs; kills stick
re-ran walker for walker as before):

| Arm | Actual size 1:00-4:00 | Actual regrowth by minute | 4 min (pred) | Births / allowance | Walkers ready to bud |
|---|---|---|---|---|---|
| stick | 1.11 0.69 0.49 0.36 | 0.28 0.44 0.50 | 53% (60%) | 86% | 48% |
| fs075 | 1.10 0.75 0.56 0.39 | 0.36 0.50 0.45 | 55% (49%) | 82% | 35% |
| fs05 | 1.03 0.66 0.42 0.35 | 0.24 0.40 0.61 | 45% (34%) | 67% | 13% |
| fs03 | 0.95 0.60 0.28 0.17 | 0.00 0.09 0.36 | 16% (18%) | 30% | 1% |

Regrowth by minute on the three new arms: mean error 0.10, 7 of 9 within
0.15, pass or fail on the 60% line right on 8 of 9. Size: the model ran low
by 0.1-0.2 in minutes 1-2 on every arm (its energy start, the known weak
part). Predicted births follow food: right for fs03 (30% of the allowance,
1% ready), half right for fs05 (67%, 13% ready: food binds most seconds, the
pace cap still some). The waste estimate is not usable here: fs03, with no
walker full, still shows 26-38%, so the energy budget's floor is about a
third (the earlier "a third to four fifths wasted" read is too high by about
that much).

Result, left alone (scored 22:30Z, `food_alone.py`, 15 of 16 maps; the 16th,
1796057741 planet 7, had not finished):

| Arm | 5:00 median (pred) | 10:00 median (pred) | Back to 90% (pred) | Below landing at 10:00 (pred) |
|---|---|---|---|---|
| stick | 1.59x (1.72) | 1.59x (1.60) | 210 s, never on 4 (190 s, 4) | 1 (1) |
| fs075 | 1.48x (1.60) | 1.34x (1.45) | 220 s, never on 6 (210 s, 5) | 5 (2) |
| fs05 | 1.28x (1.35) | 0.98x (1.15) | 260 s, never on 5 (280 s, 8) | 8 (5) |
| fs03 | 0.81x (0.85) | 0.67x (0.65) | 230 s, never on 5 (never on 14) | 11 (13) |

Scored: growth medians within 0.17, every arm below today on 15 of 15 maps at
both times as predicted. Wrong on the cull: a culled slime on scarce food came
back (10 of 15 at K 0.3), because the same crystals then feed half the
walkers; that is the memoryless argument, and I should have applied it.
Verdict: not built; report `Reports/food-births-2026-12-07/README.md`.

## 2026-12-08 20:57Z: alarm-gated budding

Scott's card (12-08 20:41Z "next steps?"; the alarm test started while the
card waits). Lab keys (engine.wgsl `trail`, `rebuild_bars`, `life`): with
the alarm field on (`alarm_keep=0.98`), a hit lays 50 alarm (today's
`SHOT_ALARM`), the cull lays `cull_alarm=50`; on cells with walkers the
alarm keeps the most of its 3 x 3 round (capped at 50) and falls tenfold in
`alarm_hold` seconds, so it runs through the connected body; no walker buds
where it is over `bud_alarm=5`, so a connected body does not bud for
`alarm_hold` seconds after the last kill. Not the model (it has no space):
reasoning from the smoke run (whole body over the gate from about 1:40 of
his replay on) and the batches of 12-07.

Arms: al60 = gate 60 s, kills stick and pace cap off (no counter at all);
al120 = gate 120 s, same; al60p = gate 60 s with the old pace cap on the
living (`set=kills_stick=0`). stick = today.

**Replay** (his 12-06 planet 1):

| Arm | Size / landing 1:00 2:00 3:00 4:00 | Regrowth by minute 1-2 2-3 3-4 | 4 min | Walkers over the gate, 2:00-4:00 |
|---|---|---|---|---|
| al60 | 1.20 0.70 0.35 0.20 | 0.50 0.15 0.15 | 25% | over 90% |
| al120 | 1.20 0.68 0.32 0.18 | 0.45 0.10 0.10 | 20% | over 90% |
| al60p | 1.11 0.60 0.32 0.18 | 0.35 0.15 0.15 | 22% | over 90% |

**Left alone** (16 maps an arm, half culled at 5:00, the cull laying alarm):

| Arm | 5:00 median | 10:00 median | Back to 90% after the cull | Below landing at 10:00 |
|---|---|---|---|---|
| stick | 1.60x | 1.60x | 210 s | 1 |
| al60 | 2.30x | 2.20x | 120 s | 1 |
| al120 | 2.30x | 2.00x | 180 s | 1 |
| al60p | 1.60x | 1.45x | 270 s | 2 |

The claim under test: a body that is being shot does not regrow, and a young
one nobody shoots grows at least as fast as today.

Result, replay (scored 21:12Z; `food_check.py`, alarm print):

| Arm | Actual size 1:00-4:00 | Actual regrowth by minute | 4 min (pred) | Over the gate 2:00-4:00 (pred) |
|---|---|---|---|---|
| al60 | 1.32 0.68 0.81 1.40 | 0.20 1.23 17.4 | 126% (25%) | 53% (over 90%) |
| al120 | 1.31 0.70 0.46 1.19 | 0.19 0.56 9.96 | 112% (20%) | 87% (over 90%) |
| al60p | 1.14 0.64 0.44 0.58 | 0.11 0.60 4.88 | 66% (22%) | 45% (over 90%) |

All three wrong, and all fail. Two causes, both missed: the alarm leaks (on
cells it fell from about 24 to 3 in 15 s after a burst of kills, as walkers
move off cells and an empty cell's alarm fades in under 2 s; a burst that
kills everything near the hit leaves the alarm out of the survivors' reach),
and with no pace cap any release refills the body at once (minute 3-4,
few kills, al60 grew from 0.81 to 1.40x landing). A gate delays regrowth; it
does not brake it.

## 2026-12-08 21:09Z: the budding allowance (round two)

Lab keys (engine.wgsl `trail`, `rebuild_bars`, `born`; the germ fields'
sixth block): every walker earns `permit` births a second into its cell's
allowance, which spreads as the trail does and fades in `permit_life`
seconds while over 0; a parent buds only where the allowance is over 0 and
the birth spends 1 there. Kills stick and the pace cap off: no counter. It
is kills stick's 0.5% a second made local: a kill takes its walker's share
away and frees no birth. Reasoning, not the model: the allowance reaches
room only from about 10 cells (5 s) or 20 cells (20 s) round it, so births
use less of it than kills stick's 86%, and a 20 s life banks about 0.1 of a
birth a walker that kills can spend.

Arms: pm5 = 0.5% a second, life 5 s; pm20 = 0.5%, life 20 s; pm5x2 = 1%,
life 5 s.

| Arm | Replay 4 min regrowth | Size / landing at 3:00 | Births / 0.5% allowance | Alone 5:00 median | Back to 90% after cull | Below landing at 10:00 |
|---|---|---|---|---|---|---|
| pm5 | 37% | 0.42 | 60% | 1.40x | 250 s | 2 |
| pm20 | 50% | 0.48 | 80% | 1.55x | 220 s | 1 |
| pm5x2 | 75% | 0.60 | 140% | 2.00x | 150 s | 1 |

(A 30 s debug run of pm5 was looked at after these predictions and before
the scored runs: births did not spend the allowance, a bug, fixed: life,
breed and born run before `trail` in a tick and must use `germ_in`. The
same bug voided the cull's alarm in the al* left-alone batch.)

Result, replay (scored 21:27Z):

| Arm | Actual size 1:00-4:00 | Regrowth by minute | 4 min (pred) | Size at 3:00 (pred) | Births / 0.5% allowance (pred) |
|---|---|---|---|---|---|
| pm5 | 0.95 0.62 0.24 0.08 | -0.01 0.12 0.19 | 11% (37%) | 0.24 (0.42) | 24% (60%) |
| pm20 | 0.95 0.62 0.21 0.06 | 0.01 0.20 0.16 | 15% (50%) | 0.21 (0.48) | 29% (80%) |
| pm5x2 | 0.98 0.61 0.33 0.25 | 0.07 0.37 0.66 | 35% (75%) | 0.33 (0.60) | 56% (140%) |

Order right, size wrong: the allowance is far more local than I reckoned
(in the first 30 s of pm5 births spent 14% of it); interior walkers' shares
fade before they reach room. All three pass the replay lines; the question
is growth alone.

## 2026-12-08 21:28Z: the allowance, round 2b (left alone, and two more rates)

Arms: pm5x2 (1%, life 5 s), pm5x4 (2%, life 5 s), pm20x2 (1%, life 20 s);
stick = today. Reasoning from the replay above (births a fifth to a half of
what the rate would give).

| Arm | Replay 4 min regrowth | Size at 3:00 | Alone 5:00 median | 10:00 median | Back to 90% after cull | Below landing at 10:00 |
|---|---|---|---|---|---|---|
| stick | 53% (run) | 0.49 (run) | 1.59x | 1.59x | 210 s, never on 4 | 1 |
| pm5x2 | 35% (run) | 0.33 (run) | 1.20x | 1.05x | 300 s, never on 8 | 6 |
| pm5x4 | 60% | 0.45 | 1.50x | 1.40x | 250 s, never on 5 | 3 |
| pm20x2 | 40% | 0.35 | 1.30x | 1.15x | 280 s, never on 7 | 5 |

Result, round 2b replay (scored 21:35Z): pm5x4 sizes 1.05 0.62 0.36 0.38,
regrowth by minute 0.15 0.46 1.06, 4 min 56% (pred 60%), size at 3:00 0.36
(pred 0.45), births 99% of the 0.5% allowance; pm20x2 0.97 0.61 0.32 0.24,
0.07 0.41 0.65, 37% (pred 40%), 0.32 (pred 0.35), 62%. Close this time,
with the replay of round two to reason from.

Verdict rule, written 22:07Z before the left-alone batch is read (Scott
22:02Z: "finish this. If it doesn't work move onto attaks"): the allowance
works if one rate passes his replay (regrowth 60% or less, size at 3:00 0.6
or less) and, left alone, is not below kills stick at 10:00 on more maps than
above it (sign test not significant against it), with no more maps below
landing at 10:00 than kills stick plus one.

Result, round 2b left alone (scored 23:14Z; 15 of 16 maps, planet 7 seed
1796057740 still running; `food_alone.py`):

| Arm | 5:00 median (pred) | 10:00 median (pred) | Back to 90% (pred) | Below landing at 10:00 (pred) |
|---|---|---|---|---|
| stick | 1.85x (1.59x) | 1.64x (1.59x) | 210 s, never on 4 (210 s, 4) | 1 (1) |
| pm5x2 | 1.68x (1.20x) | 1.47x (1.05x) | 240 s, never on 4 (300 s, 8) | 4 (6) |
| pm5x4 | 1.92x (1.50x) | 2.15x (1.40x) | 155 s, never on 2 (250 s, 5) | 1 (3) |
| pm20x2 | 1.75x (1.30x) | 1.39x (1.15x) | 205 s, never on 5 (280 s, 7) | 2 (5) |

Wrong in direction for every allowance arm: predicted to grow slower than
kills stick alone, pm5x4 grew faster (above it at 10:00 on 13 of 15, p
0.007). From the replay I took births as a fixed fraction of the rate; left
alone the whole body earns and nothing caps the total. Verdict rule
(22:07Z): pm5x4 passes. Built as the default (`Rules::bud_allowance` 0.02,
life 5 s). The ported build (atomic spend) re-ran his replay at 61% (lab
56%), sizes 1.05 0.62 0.41 0.46, and two left-alone maps as the lab did.

## 2026-12-08 23:34Z: attacks stage 1-2 pilot, waves from muster

Scott 22:02Z "If it doesn't work move onto attaks"; the plan is the attacks
doc (https://claude.ai/artifact/4tGq1Uojskb2bvR5oN3FTt). Lab keys: `muster=TAU`
(the field: cells holding a fed walker, or a marching one, as a share of the
cells round them; spread 0.1 a step, keep for TAU s), `muster_q` (the share
over which a walker marches), `muster_haste` (its pace, as the raids' 2),
`muster_low` (0.3, the energy it needs to keep marching). Seen before these
were written: one smoke run, planet 1 seed 1796057740, still squad, field
only: walkers on cells over 0.7 from about 45 s (738), 2,800 by 2:00, 5,400
by 3:20; most 0.97 by 2:10.

Pilot, planet 1 seed 1796057740, greedy hand, 300 s: control (today's raids,
field only) against muster 30 s, q 0.9, haste 2, raids off
(`set=raid_every=0`). A wave = a run of seconds with 300 or more walkers
marching.

| Arm | First raid or wave | Waves or raids by 5:00 | Most marching | Soldiers lost by 5:00 |
|---|---|---|---|---|
| control | 3:20 (the clock's draw, as the smoke run) | 2 | - | 1 |
| muster q 0.9 | 1:20 | 4 | 2,000 | 3 |

Result, pilot (scored 23:43Z): control raids at 3:21 and 4:33 (13%,
15%), soldiers 43 at 5:00. Muster q 0.9: marching from 1:26 (pred 1:20) but
never stopped: one run to 5:00, most 3,385 marching (pred 4 waves, 2,000);
soldiers 43 at 5:00 as control (pred 3 lost). The marchers kept their cells
over 0.9 (fed walkers lay muster as they go, a body packed round them), so
the field made a steady push, not waves. Wrong on the shape.

## 2026-12-08 23:43Z: pilot 2, a patch fires at once and spends its muster

Change: a fed walker on a cell over q fires (its Mind word set to march for
`muster_secs` 30), the cell's muster is spent to 0 that step, marchers lay
none, burn `muster_burn` 0.05 energy a second and stop under 0.3, and do not
bud. Same map and hand, 300 s, raids off.

| Arm | First wave | Waves by 5:00 | Most marching | Gap between waves | Soldiers at 5:00 |
|---|---|---|---|---|---|
| fire q 0.9 | 1:30 | 4 | 1,500 | 60-90 s | 41 |

Result, pilot 2 (scored 23:50Z): no wave. Cells crossed 0.9 one at a
time, each firing its own few walkers: marching 3 at 1:19, 50-240 from 2:00 to
5:00 (pred: waves of 1,500 every 60-90 s). Soldiers not lost. Wrong: without
coupling the cells don't fire together.

## 2026-12-08 23:50Z: pilot 3, the call (a patch fires together)

Change: a firing cell sends a call (the germ fields' eighth block) that runs a
cell a step through cells whose muster is over `muster_q2` (0.6), kept 0.97 a
hop; a fed walker on such a cell that hears it fires too. Same map, hand,
300 s, raids off; q 0.9.

| Arm | First wave | Waves (300+ marching) by 5:00 | Most marching | Gap | Soldiers at 5:00 |
|---|---|---|---|---|---|
| call q 0.9 / 0.6 | 1:25 | 3 | 1,500 | 60-100 s | 41 |

Result, pilot 3 (scored 23:57Z): waves. Starts 1:19, 3:00, 4:39
(pred 1:25, gaps 60-100 s: 101 and 99 s), 2,158, 3,379 and 3,857 marching
(pred 1,500), each the full 30 s; 43 soldiers at 5:00 (pred 41). But the
frames show the marchers (the fed walkers inside the big crystal's body)
did not leave it: the unfed rim, at the crowd limit, held them in. No
marcher died in a wave.

## 2026-12-08 23:57Z: pilot 4, marchers pass through the body

Change: a marcher steps into cells holding up to `LUMP_CROWD` (3) more, as a
raid's lump does. Same settings.

| Arm | First wave | Waves by 5:00 | Most marching | Marchers killed in a wave | Soldiers at 5:00 |
|---|---|---|---|---|---|
| pass-through | 1:20 | 3 | 2,500 | half | 38 |

Result, pilot 4 (scored 00:04Z): waves at 1:19, 2:35, 3:56 (pred
1:20; 3 by 5:00 as predicted), 2,155, 3,338, 3,642 marching (pred 2,500),
each melting to 0 in 20-30 s as it reached the squad and was shot (killed
25,087 by 5:00 against 17,928 in pilot 3); the slime 7,589 at 5:00
(control 9,798); soldiers 42 at 5:00 (pred 38; control 43). Frame at 1:30:
a stream from the big left body into the squad.

## 2026-12-09 00:04Z: stage 2 batch, waves against today's raids

Planets 1-4 on seeds 1796057740 and 41, greedy hand, 10 minutes (lab
workflow muster.yml, queue scripts/muster-queue.txt). Arms: ctl (today's
raids), w30 (pilot 4), w60 (muster lasts 60 s), w60q95 (60 s, fires over
0.95). A wave = 300 or more marching; medians over the maps where any came.

| Arm | First raid or wave, planet 1 / 2 / 3-4 | Waves or raids by 10:00 | Peak marching | Planet 2 (Sprawler) waves | Squads wiped (of 8) |
|---|---|---|---|---|---|
| ctl | 3:20 / 3:40 / 3:30 | 6 | - | (raids 6) | 1 |
| w30 | 1:20 / none / 1:30 | 7 | 2,500 | 0-1 | 2 |
| w60 | 2:00 / none / 2:10 | 5 | 3,500 | 0 | 2 |
| w60q95 | 2:45 / none / 2:50 | 4 | 3,500 | 0 | 1 |

Stage 2 passes for an arm if its first wave on planet 1 lands between 2:00
and 5:00, its gaps shorten from the first half to the second, and it wipes
no more squads than ctl.

### Scored 2026-12-09 00:30Z (run 48192877662, draft lab PR #1244)

Planets 3 and 4 are void: the bot lands there with the planet 1 squad (4
soldiers) on 30,000-38,000 walkers and was wiped at 0:13-0:22 in every arm,
ctl included. Planet 2 waves arms never fired (the Sprawler never fills), so
all three ran the same game with raids off. Read on planet 1 and 2 only.

| Arm | First, P1 (seeds 40 / 41) | P2 | By 10:00, P1 | Peak marching | Wiped (P1-2, of 4) |
|---|---|---|---|---|---|
| ctl | 3:21 / 1:03 (pred 3:20: 1 of 2) | 0:59 / 2:01 (pred 3:40: miss) | 5 / 6 (pred 6: ok) | - | 1 (pred 1: hit) |
| w30 | 1:19 / 1:16 (pred 1:20: hit) | none (hit) | 7 / 7 (pred 7: hit) | 2,842 / 4,585 (pred 2,500) | 1 (pred 2) |
| w60 | 2:59 / 2:42 (pred 2:00: miss, 45-60 s late) | none (hit) | 3 / 3 (pred 5: miss) | 4,489 / 6,052 (pred 3,500: miss) | 1 (pred 2) |
| w60q95 | 4:22 / 3:44 (pred 2:45: miss, 1-1.5 min late) | none (hit) | 2 / 2 (pred 4: miss) | 4,712 / 7,152 (pred 3,500: miss) | 1 (pred 1: hit) |

Gaps on planet 1: w30 73-83 s, w60 148-159 s, w60q95 196-217 s, flat from
first to last. Rule: w60 and w60q95 pass the first-wave window; **no arm
passes "gaps shorten"**; all pass on wipes. **Stage 2 fails as built.**

Why the predictions missed, and the formula that fits: once a patch is
full (fill share rho near 1, which planet 1 holds all game), a cell refills
from 0 to Q in tau x ln(rho / (rho - Q)): 2.3 tau at Q 0.9, 3.0 tau at 0.95.
Plus the march, that is 69 + 8, 138 + 12 and 180 + 20 s against 78, 150
and 205 measured. I guessed the long-tau arms from the pilot by eye instead
of using it. **The gap is a clock set by tau**: nothing in the rule rises
over a planet, so nothing shortens it.

Second finding, not in the rule: **waves feed the guns.** No soldier was
lost to a wave on planet 1 (soldier counts match ctl minute by minute). A
w60 wave of 4,241 marchers lost ~6,000 walkers in 30 s to the squad (it
eats some of the body it crosses), and the slime at 10:00 was 3,500-4,700
(w30) and 6,900-8,900 (w60) against ctl's 9,000 / 16,000. Marchers set off
from the whole body and arrive as a stream, near ones first.

## 2026-12-09 00:35Z: round 2 pilots, muster laid by smell of the squad

Muster now lays ln(1 + S) where a fed walker marks a cell, S = sum over
soldiers of 1 - d / 40 cells (`muster_d=40`), so it builds only where the
slime smells the squad and faster as the squad grows. Gap at full fill =
tau x ln(g / (g - Q)), g = ln(1 + S). Planet 1 seed 1796057740, greedy, 300 s,
raids off, tau 60, haste 2, call 0.7 Q. Batch ctl on this map: raids at 3:21
and 4:33, no soldier lost.

| Pilot | Q | First wave | Waves by 5:00 | Peak marching | Soldiers bitten to death by 5:00 |
|---|---|---|---|---|---|
| s1 | 2.0 | 2:30 | 2 | 1,500 | 3 |
| s2 | 1.6 | 1:45 | 3 | 1,500 | 4 |

### Scored 00:51Z: s1 and s2 sent no wave

Muster never passed 0.02 in either (most 0.00-0.02 all game), so both
games were the same raid-free game: no wave, no soldier bitten to death
(409 hp of bites by 5:00). Every prediction missed. Why (diagnostic d1,
flat muster, walkers by distance to the nearest soldier): from 0:20 to 4:00
under 1% of the slime is within 40 cells of a soldier and none of the cells
over 0.7 muster is within 80; the squad clears everything inside its guns'
reach. The full, can't-bud slime sits 80+ cells away. A 40-cell smell
reaches only slime that has room.

## 2026-12-09 00:51Z: pilots s3 and s4, smell reach 160 cells

Same as s1/s2 with `muster_d=160`. At 2:00 (23 soldiers) a cell 100 cells
away has S 8.6, g 2.26.

| Pilot | Q | First wave | Waves by 5:00 | Peak marching | Soldiers bitten to death by 5:00 |
|---|---|---|---|---|---|
| s3 | 2.0 | 3:00 | 2 | 3,000 | 1 |
| s4 | 1.6 | 2:30 | 3 | 3,000 | 2 |

### Scored 00:56Z: s3 and s4 sent no wave either

Muster peaked at 0.98 (3:00) and was 0.55 at 1:00, 0.83 at 2:00, so it
never reached 1.6 or 2.0: both games again matched s1 (409 hp of bites, no
death). The squad walks between crystals and the body's distance to it
swings from under 80 to over 160 cells within a minute (d1/s3 bands), so a
patch's smell does not hold for a 60 s muster. g x rho stays near 1, not the
2.3 I assumed (S read as if all soldiers stood at one distance).

## 2026-12-09 00:56Z: round 2 batch (GitHub, muster.yml)

Planet 1 seeds 1796057740-43 and planet 2 seeds 40-41, greedy, 10 min,
24 games. Arms: ctl (raids), sq75 (Q 0.75, reach 160), sq90 (Q 0.9, reach
160), sq75d240 (Q 0.75, reach 240); tau 60, haste 2, call at 2/3 of Q.
Gap at full fill = 60 x ln(g / (g - Q)); from s3, g x rho about 0.8 at 2:00
and 1.0 at 3:00, rising with the squad.

| Arm | First wave, P1 median | Waves by 10:00, P1 median | Gaps shorten (P1 seeds of 4) | Peak marching | P2 waves | Wiped (of 6) |
|---|---|---|---|---|---|---|
| ctl | 3:20 | 5 raids | - | - | raids | 1 |
| sq75 | 1:50 | 6 | 3 | 2,000 | 0 | 1 |
| sq90 | 2:50 | 4 | 3 | 2,000 | 0 | 1 |
| sq75d240 | 1:20 | 9 | 2 | 2,500 | 0 | 1 |

Pass rule as before: first wave on planet 1 between 2:00 and 5:00
(median), the mean gap in the second half under the first half's on 3 of
4 planet 1 seeds, and no more wipes than ctl.

### Scored 01:23Z: round 2 batch (run 48200551436)

| Arm | First wave, P1 (seeds 40-43) | Median | Waves by 10:00 | Gaps shorten | Peak marching | P2 waves | Wiped (of 6) |
|---|---|---|---|---|---|---|---|
| ctl | raids 3:21 / 1:03 / 3:25 / 4:44 | 3:23 (pred 3:20: hit) | 5 / 6 / 6 / 5 | - | - | raids | 1 (pred 1: hit) |
| sq75 | 2:39 / 1:38 / 5:34 / 1:11 | 2:08 (pred 1:50: near) | 2 / 10 / 1 / 7, med 4.5 (pred 6) | 2 of 4 (pred 3) | 2,463-3,656 (pred 2,000) | 1 on seed 40 (pred 0) | 1 (hit) |
| sq90 | 2:46 / 4:18 / 5:38 / 1:22 | 3:32 (pred 2:50: miss) | 2 / 9 / 3 / 6, med 4.5 (pred 4: hit) | 1 of 4 (pred 3: miss) | 2,589-4,013 (pred 2,000: miss) | 0 (hit) | 1 (hit) |
| sq75d240 | 1:27 / 1:07 / 0:46 / 0:48 | 0:58 (pred 1:20: near) | 13 / 5 / 13 / 12 (pred 9) | 2 of 4 (pred 2: hit) | 2,460-4,600 (pred 2,500) | 1 each (pred 0: miss) | 2 (pred 1: miss) |

**Round 2 fails**: no arm passes "gaps shorten" (sq90's first wave is in
the window, its gaps lengthen on 2 seeds); d240 comes too early and wipes
the squad on planet 2 seed 40 at 2:15 (ctl won that map). Gaps are now
irregular (12-250 s) instead of a tau clock, but they do not shorten,
because each wave costs the slime more than the squad's growth adds: the
slime at 10:00 on planet 1 is 1-9,200 in the wave arms against ctl's
8,900-16,000, and the squad reaches its cap (40-55) by 4:00-5:00, so its
smell stops rising.

Still **no soldier bitten to death by a wave on planet 1** (0 in all 12
wave games; ctl lost 7 on seed 43 to today's slime). Film f1 (sq90, seed
43, 1:20-1:40): the wave leaves the big body as thin pink tendrils, not a
mass, and of 3,360 walkers lost in 18 s only ~1,800 were shot: the rest
starved crossing open ground (births 700 in the window). A wave from 80-160
cells away dies before it arrives, whatever starts it.

## 2026-12-09 01:28Z: round 3 pilots, mass at the edge then lunge

Fired walkers (flat muster, tau 60, Q 0.9, call 0.6: batch 1's w60, whose
first wave on this map came at 2:59) walk to a hold ring 10 cells past the
nearest unit's sight and wait; holders fill a mass field (holders a cell,
2 s); where it passes `mass_go` they lunge at haste 4 for 4 s and the go
call takes the whole front. Planet 1 seed 1796057740, greedy, 300 s, raids
off. w60 on this map: soldiers bitten dead 0, slime 9,425 at 5:00.

| Pilot | mass_go | First lunge | Lunges by 5:00 | Peak lunging | Soldiers bitten dead by 5:00 | Slime at 5:00 |
|---|---|---|---|---|---|---|
| m1 | 1.0 | 3:05 | 2 | 2,500 | 3 | 11,000 |
| m2 | 2.0 | 3:10 | 1 | 3,000 | 4 | 11,000 |

### Scored 01:33Z: m1 and m2

Both lunged once by 5:00, at 3:02 (m1: 3,071 lunging at once; m2: 904 then
1,916 on the call), against the first prediction of 3:05 / 3:10 (hits) and
2 / 1 lunges (m1 miss). No soldier bitten to death in either (pred 3 / 4:
misses); bites 139 / 167 hp across the lunge. Slime at 5:00: 11,666 /
11,423 against 11,000 predicted and w60's 9,425: no starving trickle, the
front surges at the squad as one mass (film m1, 3:02-3:10). The holders
stand at the gun's range + 10 cells, so the lunge crosses the whole range.

## 2026-12-09 01:33Z: round 3 batch (GitHub)

Planet 1 seeds 1796057740-43, planet 2 seeds 40-41, greedy, 10 min. Arms:
ctl (raids; P1 bites 443 / 85 / 133 / 567 hp in batch 2, median 288, 7
bitten dead on seed 43); m60 (flat muster fires, mass at the ring, lunge at
haste 4 for 4 s, mass_go 1); msq90 (the same fired by the squad's smell,
reach 160, Q 0.9); m60h6 (m60 lunging at haste 6 for 3 s).

| Arm | First lunge, P1 median | Lunges by 10:00, P1 median | Bite hp, P1 median | Bitten dead, P1 total | Slime at 10:00, P1 median | Wiped (of 6) |
|---|---|---|---|---|---|---|
| ctl | (raid 3:23) | (5.5 raids) | 288 | 7 | 12,000 | 1 |
| m60 | 3:10 | 3 | 700 | 1 | 9,000 | 1 |
| msq90 | 3:30 | 4 | 800 | 2 | 7,000 | 1 |
| m60h6 | 3:10 | 3 | 1,000 | 3 | 9,500 | 1 |

Rule set before the run: the massed front **hurts** if its median bite hp
on planet 1 is at least twice ctl's, soldiers die to it on at least 2 of 4
maps, the slime at 10:00 keeps at least 75% of ctl's (waves do not just
feed the guns), and wipes are no more than ctl's. Cadence is read against
the stage 2 rule (first in 2:00-5:00, gaps shorten) and reported, not
passed on.

### Scored 01:53Z: round 3 batch (run 48205857104)

Planet 1, seeds 1796057740-43 (planet 2: no arm lunged; seed 40 the bot
wins and seed 41 the squad is wiped at 4:27-4:33 in every arm, as ctl).

| Arm | First lunge | Lunges by 10:00 | Bite hp | Bitten dead | Slime at 10:00 (share of ctl) |
|---|---|---|---|---|---|
| ctl | (raids 3:21 / 1:03 / 3:25 / 4:44) | (5 / 6 / 6 / 5) | 443 / 85 / 133 / 567, med 288 | 0 / 0 / 0 / 7 | 8,952 / 16,047 / 12,053 / 12,983, med 12,518 |
| m60 | 3:00 / 2:43 / 2:54 / 2:49, med 2:52 (pred 3:10) | 3 / 4 / 3 / 3 (pred 3: hit) | 493 / 188 / 178 / 723, med 341 (pred 700: miss) | 0 / 0 / 0 / 8 (pred 1) | med 11,386, 91% (pred 9,000: miss) |
| m60h6 | same as m60 (pred 3:10) | 3 / 4 / 3 / 3 (hit) | 523 / 243 / 313 / 847, med 418 (pred 1,000: miss) | 0 / 0 / 0 / 9 (pred 3) | med 10,159, 81% (pred 9,500: hit) |
| msq90 | 2:49 / 4:20 / 5:40 / 1:25, med 3:34 (pred 3:30: hit) | 2 / 13 / 16 / 15, med 14 (pred 4: miss) | 465 / 289 / 324 / 569, med 395 (pred 800: miss) | 0 / 0 / 0 / 2 (pred 2: hit) | med 5,757, 46% (pred 7,000) |

The "hurts" rule fails for every arm: bite hp is 1.2x, 1.5x and 1.4x ctl's
(rule 2x), and soldiers died only on seed 43, where ctl lost 7 to today's
slime too (rule: 2 of 4 maps). m60 and m60h6 keep the slime (91%, 81%);
msq90 spends it in small lunges every 15-35 s once it starts (46%). Cadence:
m60 is the tau clock again (gaps 142-150 s); msq90 starts late on two maps
and then lunges every 15-35 s, "rare early, often later" in steps, not a
ramp (gaps shorten on 2 of 4).

What three rounds show: the slime's own rules can now make a wave that
arrives as one mass (round 3), but at today's bite (2 hp a walker a second,
70 hp soldiers) a 3,000-5,000 front that reaches 30-55 soldiers deals
150-400 hp in total: the guns win every contact. Whether a wave matters is
set by the bite and the guns, not by when or how it comes.

## 2026-12-09 02:01Z: round 4 pilots, the fuel bite

m1's setup (flat muster tau 60, Q 0.9, mass at the ring, lunge x4 for 4 s,
planet 1 seed 1796057740, greedy, 300 s, raids off) with a lunging walker
touching as 1 + round(`lunge_bite` x its energy), as a lump member's bite.
m1 on this map: one lunge at 3:02, 139 hp of bites in it (453 by 5:00), no
soldier dead, slime 11,666 at 5:00. Lungers' energy guessed at about 0.8.

| Pilot | lunge_bite | Bite hp by 5:00 | Soldiers bitten dead by 5:00 | Slime at 5:00 |
|---|---|---|---|---|
| f4 | 4 | 900 | 4 | 11,600 |
| f9 | 9 | 1,450 | 10 | 11,600 |

### Scored 02:06Z: f4 and f9

Bites by 5:00: f4 443 (pred 900: miss), f9 553 (pred 1,450: miss); bitten
dead: f4 0 (pred 4: miss), f9 2 (pred 10: miss); slime at 5:00 11,326 and
11,712 (pred 11,600: hits). In the lunge (3:01-3:05) f9's bites rose 123
hp against f4's 20 and m1's 13. Film f9 3:04: the front engulfs the one
soldier standing off the squad's edge and stops 5-10 cells short of the
rest: the lunge's 4 s run out (lunging 2,852-3,018 at 3:01-3:03, 150 at
3:05) before the bulk arrives, so the bite never meets the squad.

## 2026-12-09 02:06Z: round 4 batch (GitHub)

Planet 1 seeds 1796057740-43, planet 2 seeds 40-41, greedy, 10 min. Every
fuel arm is round 3's flat-muster front (m60) with lunges lasting up to 10 s
(`lunge_secs=10`, so the fuel, 0.05 a second down to 0.3, ends most of
them). Arms: ctl (raids), f4L (bite 4), f9L (bite 9), f9Lh6 (bite 9, haste
6). Round 3's m60 on these maps: bites 178-723 (median 341), dead 8 (seed 43
only), slime 11,386 (91% of ctl).

| Arm | Bite hp, P1 median | Bitten dead, P1 total (maps with any) | Slime at 10:00, share of ctl | Wiped (of 6) |
|---|---|---|---|---|
| ctl | 288 | 7 (1) | 100% | 1 |
| f4L | 800 | 12 (3) | 85% | 1 |
| f9L | 1,200 | 30 (4) | 85% | 1 |
| f9Lh6 | 1,400 | 36 (4) | 80% | 2 |

Rule: as round 3's "hurts" (bites at least 2x ctl's, deaths on 2 of 4
maps, slime at least 75% of ctl's, wipes no more than ctl's).

### Scored 02:23Z: round 4 batch (run 48210795040)

Planet 1, seeds 1796057740-43 (planet 2: no arm lunged; seed 40 won, seed
41 wiped at 4:27-4:33 in every arm, as ctl).

| Arm | Bite hp (median, x ctl) | Bitten dead (maps with any) | Slime at 10:00 (median, share of ctl) | Wiped (of 6) |
|---|---|---|---|---|
| ctl | 443 / 85 / 133 / 567 (288) | 0 / 0 / 0 / 7 (1) | 8,952 / 16,047 / 12,053 / 12,983 (12,518) | 1 |
| f4L | 1,247 / 750 / 931 / 1,377 (1,089, 3.8x; pred 800) | 5 / 0 / 2 / 10 (3; pred 12 on 3: hit) | 7,135 / 10,482 / 7,053 / 7,381 (7,258, 58%; pred 85%: miss) | 1 (hit) |
| f9L | 2,041 / 1,252 / 1,485 / 2,041 (1,763, 6.1x; pred 1,200) | 12 / 0 / 6 / 13 (3; pred 30 on 4: near) | 7,067 / 10,426 / 7,022 / 7,348 (7,208, 58%; pred 85%: miss) | 1 (hit) |
| f9Lh6 | 2,783 / 3,313 / 3,176 / 2,716 (2,980, 10x; pred 1,400) | 16 / 40 / 39 / 36 (4; pred 36: miss, 131) | 7,045 / 9,107 / 7,142 / 8,394 (7,768, 62%; pred 80%) | 2: seed 43 wiped at 5:26 (pred 2: hit) |

The "hurts" rule passes on bites and deaths for all three and on wipes for
f4L and f9L, and **fails on the slime's share for all three** (58-62%
against the 75% line): the longer lunges (10 s against round 3's 4 s) cost
about 4,000 walkers a game whatever the bite (f4L, f9L and f9Lh6 end within
700 of each other), while round 3's 4 s lunges kept 91%. Lunges still come
every 145-169 s (the tau clock). **The fuel bite makes the front
dangerous**: at bite 4 the squad lost 0-10 soldiers a game to it, at bite 9
0-13, at bite 9 and haste 6 16-40 and one wipe.

## 2026-12-09 16:26Z: does a cornered Drifter lunge by itself? (roadmap phase 0, item 5)

The roadmap's direction E guessed that the budding allowance gives a climax
for free: a small slime earns few births, so its fed walkers cannot bud and
fill the muster. Check on main (e94ba27a7): planet 1, seeds 1796057740 and
1796057741, `hand=idle set=wipe_ends=0`, 600 s, with and without
`LARDER_CULL=240:0.9` (nine in ten walkers killed at random at 4:00).

Prediction, written before the run: **it does not.** The muster is laid per
cell by fed walkers there, so a random cull thins every cell tenfold and the
field falls under its line. The allowance regrows the remnant about tenfold
in two minutes (2% of a birth a walker a second), and the muster then needs
its usual 150 s. So: no wave within 90 s of the cull on either seed, and the
first wave after the cull 150 to 300 s after it (against the control's next
wave at its usual gap). If a wave does come within 90 s, direction E holds
and phase 4 can retire the cornered lunge on the Drifter.

## 2026-12-09 16:32Z: does the run bot still win planets 1 and 2? (roadmap phase 0, item 4, gate G0)

Since the budding allowance (#1242) and the Drifter's front (#1251), nobody
has played the run bot on main. Arms batch (`scripts/arms-queue.txt`): the
run bot's plan on steps 1 and 2, run seeds 1 to 3, the planet's own clock;
`now` is main, `before` adds `set=bud_allowance=0 set=front=0` (kills stick
and the raid timer, the rules of 12-07). 12 games, about an hour of runners.

Prediction, before the run: step 1 won on all three seeds in both arms, the
front costing `now` more soldiers (at least 1.2x `before`'s lost, summed);
step 2 won on as many seeds in `now` as in `before`, or one fewer (the
allowance grows the Sprawler 2.15x alone against 1.64x, but the bot fights
it from the start). Gate G0 fails if `now` loses a step-1 game that `before`
wins, or two step-2 games.

### Scored 16:47Z: the cornered-remnant check

Local, software Vulkan, main e94ba27a7. Waves (start, most walkers lunging):

| Game | Waves |
|---|---|
| c40 (no cull) | 2:59 3,182; 5:33 5,041; 6:15 5,754; 6:30 98; 8:05 8,040; 8:25 15,748 |
| k40 (cull 4:00) | 2:59 3,182; 7:46 2,497; 8:15 3,460; 9:41 11,694 |
| c41 (no cull) | 2:43 3,935; 3:03 120; 4:59 6,123; 7:24 12,616; 8:06 1,433; 8:25 274 |
| k41 (cull 4:00) | 2:43 3,935; 3:03 120; 6:20 2,581; 7:49 4,671; 8:50 6,403; 9:38 6,108 |

**Prediction held**: no wave within 90 s of the cull on either seed; the
first after it came 226 s (k40) and 140 s (k41, just under the 150 s
guessed) later, small, once the remnant had regrown. A cornered Drifter
does not lunge by itself: direction E's free climax fails, so the cornered
lunge and the last-stand heart stay. Seen on the way: with the idle squad
never shooting back, the waves grew with the slime (3,182 to 15,748 walkers
by 8:25) and came faster (gaps 154 s down to 15-95 s), and every idle squad
was wiped by 10:00 (slime 46,496-55,573 from about 13,000).

### Scored 16:47Z: does the run bot still win planets 1 and 2? (run 48350405923)

| Step, seed | before (12-07 rules) | now (main) |
|---|---|---|
| 1, 1 | won 8:10, lost 5, peak slime 20,393 | won 9:05, lost 7, peak 22,825 |
| 1, 2 | won 5:27, lost 5, peak 14,258 | won 7:21, lost 10, peak 18,430 |
| 1, 3 | won 6:21, lost 10, peak 13,184 | **lost** (squad wiped 10:33), lost 38, peak 20,331 |
| 2, 1 | won 2:44 | won 5:26 |
| 2, 2 | won 2:59 | won 2:53 |
| 2, 3 | won 1:56 | won 2:11 |

(Lost = 4 + bought - alive at the end.) **Prediction missed on step 1**
(won on all three seeds: no, seed 3 lost) and held on step 2 (all won in
both). Soldiers lost on step 1: 55 against 20 (2.75x; predicted at least
1.2x). The slime peaked 1.12-1.54x higher on every step-1 seed. **Gate G0
fails**: `now` loses a step-1 game `before` wins. Not yet split between the
allowance and the front.

## 2026-12-09 16:47Z: G0 split, the allowance or the front? (arms batch 2)

Step 1 only, seeds 1 to 3: `allow` (`set=front=0`: the allowance with the
raid timer) and `front` (`set=bud_allowance=0`: kills stick with the
front); seeds 4 to 6 for `now` and `before` too. 12 games, about an hour.

Prediction, before the run: the allowance does most of it, because the
slime peaked higher on every seed and the front alone (lab round 4, greedy
hand) cost the squad 0-10 soldiers a game. `allow` loses at least as many
soldiers as `front` summed over seeds 1-3, and neither loses a game (the
seed-3 loss needs both). On seeds 4-6 `now` loses at least 1.5x the
soldiers `before` does, and wins no fewer than one game fewer.

### Scored 17:19Z: G0 split (run 48353714656), and a correction to batch 1

Correction: batch 1's "lost" (4 + bought - alive) counts soldiers that never
fell (before seed 1: lost 5, fell 0). Soldiers that fell (`fell_end`,
every one bitten): batch 1 step 1 before 0 / 3 / 6 = 9, now 7 / 10 / 38 = 55.

Batch 2, step 1, soldiers that fell (all games won):

| Seed | allow (budding rule, raid timer) | front (front, kills stick) | before | now |
|---|---|---|---|---|
| 1 | 1 (7:15) | 11 (10:32) | | |
| 2 | 3 (8:25) | 5 (6:17) | | |
| 3 | 0 (7:54) | 1 (6:17) | | |
| 4 | | | 4 (6:41) | 7 (7:25) |
| 5 | | | 4 (9:11) | 1 (8:55) |
| 6 | | | 3 (5:07) | 0 (5:38) |

**Prediction wrong**: the front does most of it (17 fell against the
allowance's 4); neither lost a game (held); on seeds 4-6 `now` lost 8
against `before`'s 11 (wrong: not 1.5x). Over six seeds `now` lost more
soldiers on 4 (sign test p 0.69) and one game (seed 3, with both rules
together). Read: the biting front costs the bot a few soldiers a game, as it
was built to; the budding rule alone costs about none; the seed-3 loss is
one game in six. Scott's 12-02 ruling (a harder slime is fine; the bot must
get better) covers it: no retune.

## 2026-12-09 16:38Z: plumbing test 1, does food reach the far body by passing or by walking? (LAB ONLY)

Scott's 16:34Z question: can the slime's plumbing be built from the walkers
alone? Lab branch `claude/plumbing-lab-1796834254`: `LAB_EFLOW` sets the
sharing between touching walkers outright, and `LAB_PLUMB` prints every 10 s
the walkers' mean food by distance from the nearest crystal's rim (in, 0-8,
8-16, 16-32, 32-64, 64+ cells) and by how many walkers stand in the 5 x 5
round them (1-8, 9-16, 17+). Replay of his 12-06 planet 1 (faithful about 4
minutes), read at 60, 120, 180 and 240 s. Arms: today's sharing (0.12), none
(0), four times (0.48).

Prediction, before the run: **walking moves the food.** Walkers cross a
crystal's reach every 4 to 5 s at about 30 cells a second, far faster than
sharing spreads food (about 4 cells squared a second). So with sharing off,
the mean food 16 to 64 cells out stays within 15% of today's at every read,
and four times the sharing also stays within 15%. Thick body (17+) and thin
(1-8) differ by under 20% in every arm: no plumbing today. If sharing off
cuts the far body's food by more than 30%, passing matters, and the adapting
pipes (option 2) can be built without first making walkers carry less.

### Scored 16:48Z: plumbing test 1

Replay of his 12-06 planet 1, mean food a walker by distance from the
nearest crystal's rim (walkers:mean), and the slime at 4:00:

| Arm | 60 s: in / 0-8 / 8-16 / 16-32 / 32-64 | 90 s: walkers 16+ cells out | 4:00 slime |
|---|---|---|---|
| sharing 0.12 (today) | 1.83 / 1.33 / 1.04 / 0.67 / 0.45 | 8,149 | 6,839 (his squad killed 21,932) |
| sharing 0 | 1.65 / 0.48 / 0.40 / 0.20 / 0.17 | 808 | 8,129 (killed 9,466) |
| sharing 0.48 | blew up: 8 x 0.48 > 1 breaks the step, so food swung and walkers starved everywhere (40 walkers at 2:00) | | |

**Prediction wrong.** Passing between walkers, not walking, carries the
food off the crystals: with no sharing everything more than 16 cells out
starved within about 90 s, and the slime lived hugging its crystals until
it regrew there. So the walkers already are the pipes. Two more findings:
today's 0.12 is at the fastest rate the step allows (eight neighbours x
0.12 is about 1), so a tube cannot carry faster than today without
substeps, and adapting pipes must slow the sharing off the tubes instead;
and thick and thin body show no food difference today (thin 0.77-1.34,
thick 0.74-1.11): no plumbing signature yet.

### 2026-12-09 16:56Z: plumbing test 2 (adapting pipes), before the runs

Lab branch claude/plumbing-lab-1796834254. A pair of cells shares at 0.12 x
the lower of their two conductances; a cell's conductance is `LAB_PIPE_MIN`
plus its pipe mark, capped at 1; the mark follows the length of the cell's
flow vector smoothed over 1 s (`LAB_PIPE_VTAU`), at rest `LAB_PIPE_A` x that
length, with a 10 s time (`LAB_PIPE_TAU`). Replay of his 12-06 planet 1, as
test 1. Arms: p25 (min 0.25, A 30), p10 (min 0.1, A 30), p25a100 (min 0.25,
A 100); today's arm is test 1's e12 (the code with pipes off is today's).
"Pipe" = an occupied cell with conductance at least 0.75.

1. Pipes form but don't take everything: at 2:00, pipe share of occupied
   cells p25 10-30%, p10 5-25%, p25a100 30-60%.
2. Pipes carry food: at 2:00, walkers on pipe cells 8-32 cells out hold at
   least 1.3x the food of walkers off pipe at the same distance (p25, p10).
3. The far body thins: walkers 16+ cells out at 1:30 (today 8,149) p25
   5,000-7,500, p10 2,500-5,500.
4. Slime at 4:00 (today 6,839): p25 4,900-7,200, p10 3,400-5,500.

Biggest doubt: the smoothed flow vector is still mostly noise, so pipes
form as a halo round each crystal (where the food slope is steep) rather
than lines; the film decides that, not these numbers.

### Scored 17:11Z: plumbing test 2

Replay of his 12-06 planet 1 (today = test 1's e12; min 1 with the new code
gave the same game to the walker, 6,839 at 4:00).

| Arm | 2:00 pipe share | 2:00 food on / off pipe, 8-16 and 16-32 out | 1:30 walkers 16+ out | 4:00 slime (squad's kills) |
|---|---|---|---|---|
| today | | | 8,149 | 6,839 (21,932) |
| p25 | 21% | 1.08 / 0.99, 0.94 / 0.70 (77 on) | 9,327 | 15,522 (18,605) |
| p10 | 11% | none on pipe past 16 | 7,431 | 11,488 (18,862) |
| p25a100 | 73% | 1.11 / 1.35, 0.85 / 0.94 | 8,394 | 8,215 (21,508) |

1 held for p25 and p10, wrong for p25a100 (73%). 2 wrong: pipe walkers hold
no more food than their neighbours at the same distance. 3 wrong: the far
body did not thin by 1:30 (its food fell: 32-64 out 0.18 p25, 0.07 p10, today
0.47). 4 wrong, the slime came out bigger, but the squad's kills differ by
up to 3,300 in a replay that drifts, so one replay can't say why. The doubt
held: stills (pipe mark beside food, every 30 s) show a bright ring round
each crystal, where all its food leaves at once, fading outward evenly; the
packed body round the big crystal is one disc with a ring, no lines. Only
between two crystals did patches of pipe lie along the bridge.

### 17:11Z: plumbing test 3 (a switch-like pipe response), before the runs

The mark follows s^g / (K^g + s^g) of the smoothed flow s (Tero et al. 2007's
f(|Q|) with g over 1) up to A = 1.5, K 0.02, min 0.25: a cell with a bit more
flow gains much more mark, so a line should take its sides' food. Arms: l30
(test 2's p25 again, for the new measure), g2 (g 2), g4 (g 4), and today
(min 1). New measure: round the crystal with the most body 4-16 cells past
its rim, the mark's mean in 32 sectors and their coefficient of variation
(cv; an even ring is low, spokes high).

1. At 2:00 ring cv: today and l30 under 0.25, g2 0.3-0.6, g4 over 0.5.
2. Pipe share at 2:00: g2 10-30%, g4 5-20%.
3. The g4 still at 2:00 shows at least three separate spokes in the big
   crystal's disc.
4. Pipe walkers 8-32 out hold at least 1.3x the food of those off pipe at
   the same band (g2, g4).

### Scored 17:19Z: plumbing test 3

Ring cv round the big crystal at 2:00: today 0.05, l30 0.04, g2 0.03, g4 0.04
(1 wrong for g2 and g4: still an even ring). Pipe share at 2:00: g2 29%, g4
26% (2 held for g2, wrong for g4). Stills: g4 at 1:30-2:30 is the same ring
as test 2 (3 wrong). Pipe walkers 8-16 out 1.08 vs 1.00 (g2), 1.13 vs 1.10
(g4) (4 wrong). Slime at 4:00 g2 12,576, g4 12,602 (today 6,839; kills
20,227 and 19,919 vs 21,932). Why: in a packed disc every walker eats, so
the food crossing each radius is fixed by the walkers beyond it; a pipe that
conducts better only flattens its own slope and carries the same food, so
nothing feeds back. A floor of 0.25 lets the ground between pipes feed
itself.

### 17:19Z: plumbing test 4 (pipes that must compete), before the runs

Floor 0.05 (the ground between pipes shares at a twentieth of today), g 4,
K 0.02, A 1.5. Arms: n4 (pair = the lower of the two cells, as before), m4
(pair = the mean, so a pipe can feed its sides), m2 (mean, g 2).

1. Ring cv round the big crystal at 2:00 over 0.3 in n4 and m4 (spokes),
   0.2-0.5 in m2.
2. The far body starves: walkers 32+ cells out at 2:00 under half of l30's
   2,226 in n4.
3. Slime at 4:00 under 10,000 in all three (l30 15,522).

### Scored 17:24Z: plumbing test 4, and the plumbing study's verdict

| Arm | 2:00 ring cv (mark mean) | 2:00 pipe share | 2:00 walkers 32+ out | 4:00 slime (kills) |
|---|---|---|---|---|
| l30 (test 3) | 0.04 (0.72) | 21% | 2,226 | 15,522 (18,605) |
| n4 | 0.73 (0.005) | 0.2% | 393 | 8,535 (13,767) |
| m4 | 0.91 (0.066) | 4.9% | 138 | 6,785 (15,075) |
| m2 | 0.07 (0.50) | 19% | 240 | 5,801 (17,246) |

1 held on the letter for n4 and m4 but not in substance: the cv is spread
round a mark near zero, and the m4 still shows six stubs 3-5 cells long on
the crystal's rim along the grid's directions, not spokes through the body;
m2 is the ring again (wrong). 2 held (the far body starved), 3 held (the
whole body shrank: occupied cells 16,300 at 1:00 to 4,900-6,000 at 2:00).

**Verdict:** flow-adapted conductance on today's sharing (Tero's rule, linear
or switch-like, min or mean pairs, floor 0.25 or 0.05) lays an even ring
round each crystal, or starves the body, and never veins through a packed
body; pipe walkers hold no more food than their neighbours. Condition: every
walker eats, so food demand is spread through the body; veins would need the
food to have somewhere far to go (bridges, tendrils), the only place a patch
of pipe lay. Parked; dead-end line on main.

## 2026-12-09 17:51Z: phase 1, waves that build (A1 dread, A2 pumps), lab arms batch

Lab branch claude/phase1-lab-1796838168. A fed walker that cannot bud lays
the muster x (1 + muster_dread x d / (d + 1)) on a cell with dread d (A1:
the slime masses fastest where the squad has been killing it), and x (1 +
muster_pump x the nearest pump's closeness, 1 - distance / 40 cells) (A2:
pumps draw the waves). The run bot's plan on planet 1, seeds 1 to 4, to its
verdict; arms `front` (today), `a1` (muster_dread 2), `a2` (muster_pump
1.5), `both`. Every game writes its play log; the fight readout scores it.
Pilots: two 4-minute games of a1 and a2 on seed 1 run beside it, for
sanity only (does each key change the first wave against today's 2:48,
4,935 lunging).

Prediction, before the batch:

1. Waves come more often: waves a game, summed over the 4 seeds, front 8-12,
   a1 12-20, a2 10-18, both 14-24.
2. They speed up late (the pass line, median second-half gap at most 0.6x
   the first half's) in at most 1 of 4 games for front, 2-3 of 4 for a1,
   at most 1 of 4 for a2 (pumps do not grow), 2-3 of 4 for both.
3. First wave between 2:00 and 5:00 in every game of every arm; a1 no
   earlier than front (no kills before the first wave), a2 earlier by 0-40 s.
4. Soldiers that fell to the front, summed: front 3-12 (batch 2's front arm
   lost 17 on three seeds, all causes), a1 and a2 at least front's, both
   the most; no arm loses more than one game.
5. Slime peak within 15% of front's in every arm (the lay changes when a
   wave goes, not how much slime there is).

Scored 2026-12-09 18:30Z (run 48366737024): **mostly unscorable.** The
artifacts (play logs) cannot be fetched from the cloud sessions (the proxy
refuses the blob host), so the wave counts, gaps and first-wave times
(predictions 1 to 3) were never read; the job logs carry only each game's
summary row. What the rows give:

- 4 (deaths, all causes, as fell_end; split by attack not readable): front
  7/10/38/7 (62, seed 3 LOST), a1 3/11/16/4 (34), a2 5/9/27/10 (51), both
  3/23/26/7 (59, seed 2 LOST). One loss at most per arm: right.
- 5 (peak within 15% of front's): right, trivially: the peaks are identical
  per seed across arms (22,825 / 18,430 / 20,331 / 16,358), so every arm's
  peak came before its first wave.
- A pilot on seed 1 showed a1's form (fed walkers' lay x dread gain) changes
  nothing to 4:00: kills fall at the slime's edge, where no walker is fed.
  The rows still differ from front's later in the game, so a1 is not void
  after 4:00, or CI games are not repeatable across machines; unknown.
- Found after: the front's centre was read at twice its real place (PR
  #1259), so the play logs' `by=front:` tags in this batch are wrong too.

Batch 2 prints the play logs' attack lines into the job log.

## 2026-12-09 18:35Z: phase 1 batch 2: A1 second form at two doses, A2, both, a dodging bot

Lab branch claude/phase1-lab-1796838168 with the front-centre fix (#1259).
A1 second form: a cell holding any walker lays muster_lay x muster_dread x
d/(d+1) on dread d. Seed-1 pilots to 4:00: dose 6 identical to the front
alone (first wave 2:41, 5,830 lunging); dose 20 adds a 137-walker
counter-lunge at the squad at 2:27 (beaten), then the same big wave.
Dodging bot (fdodge=3): while 500+ walkers lunge anywhere and 300+ are
within 3 ranges of the squad, it walks to the clearest open spot 3 ranges
off. Arms on planet 1, seeds 1 to 4, full games: front, a1lo (6), a1hi
(20), a2 (pump 1.5, 40 cells), both (20 + pump), frontdg, bothdg. A "wave"
below is a front line; "big" is one of 500 or more lunging.

Prediction, before the batch:

1. Big waves a game, summed over 4 seeds: front 8-14 (a clock of ~150 s
   from ~2:40 in games of 6-10 min); a1lo within 2 of front; a1hi within 3
   of front; a2 10-18; both 10-18.
2. Small waves (under 500): front and a1lo 0-4 summed; a1hi 8-30; both
   8-30.
3. The pass line (median second-half gap at most 0.6x the first half's,
   all waves): front 0-1 of 4 games, a1lo 0-1, a1hi 1-3, a2 0-1, both 1-3.
4. First wave of any size between 2:00 and 5:00: every game of front, a1lo
   and a2; a1hi and both may come earlier (before 2:00 in 0-2 games).
5. Soldiers fell (fell_end, summed): a1hi at least 1.2x front's; frontdg at
   most front's; the dodge fires (dodged > 0) in at least 3 of 4 frontdg
   games.
6. Slime at 10:00 at least 85% of front's where both reach it: a1lo, a2
   yes; a1hi and both 80-100%.

Scored 2026-12-09 19:16Z (run 48376287235; read with
`research/fun/arms_joblog.py` from the job logs). Per arm, summed over
seeds 1 to 4: waves (big), soldiers fell (fell_end), games lost, slime at
5:00 mean (games end before 10:00, so 5:00 stands in for prediction 6).

| arm | waves (big) | fell | lost | slime 5:00 | speed-up games |
|---|---|---|---|---|---|
| front | 23 (23) | 46 (7/9/27/3) | 1 | 15,848 | 1 |
| a1lo (6) | 30 (27) | 83 (31/22/28/2) | 2 | 15,993 | 1 |
| a1hi (20) | 23 (18) | 22 (5/8/4/5) | 0 | 14,747 | 2 |
| a2 | 16 (15) | 49 (6/15/28/0) | 0 | 13,698 | 0 |
| both | 24 (20) | 35 (5/17/7/6) | 0 | 14,390 | 1 |
| frontdg | 9 (9) | 43 (3/18/21/1) | 1 | 14,377 | 0 |
| bothdg | 21 (19) | 36 (5/20/11/0) | 1 | 16,692 | 0 |

1. Big waves: front 8-14 WRONG (23: seed 3 ran 14 min to a loss with 12
   waves); a1lo within 2 WRONG (+4); a1hi within 3 WRONG (-5); a2 10-18
   right (15); both 10-18 WRONG (20).
2. Small waves: front and a1lo 0-4 right (0, 3); a1hi and both 8-30 WRONG
   (5, 4): dose 20 made a few small lunges, not many.
3. Speed-up games: all five right (1, 1, 2, 0, 1).
4. First wave 2:00-5:00 in front, a1lo, a2: right (every game 2:22 to
   2:53); a1hi and both before 2:00 in 0-2: right (0).
5. a1hi fell at least 1.2x front: WRONG, the other way (22 against 46:
   its waves come sooner and smaller and the guns take them, every game won
   faster). frontdg at most front: right (43). Dodge fires in 3 of 4:
   right (4 of 4: 16, 6, 6, 15 dodges).
6. Slime at 5:00 at least 85% (a1lo, a2) and 80-100% (a1hi, both): right
   (101%, 86%, 93%, 91%).

What it says: A1 is not inert after the first wave. A wave the squad shoots
down leaves dread, and at dose 6 the next big wave comes back in 27-88 s
instead of today's ~150 s (seed 1: gaps 33, 27, 88, 58, 31 against 72,
76); the bot lost 83 soldiers against 46 and two games against one (paired
by seed 3 of 4 higher, sign test p 0.63: too few seeds to call). At dose
20 the dread fires lunges before the body is full: more, smaller waves
that feed the guns. Today's front already speeds up late in a long game
the slime is winning (seed 3: gaps 150 then 10-113 s), because the fed
body grows. The dodging bot cut deaths on 3 seeds and was wiped at 3:05 on
the fourth.

Correction (2026-12-09 19:32Z, on a closer read of the same games): the "27-88 s in
place of ~150 s" above overstates it. Today's front's later gaps are short
too (all gaps after the first: median 72 s, front; 56 s, a1lo); only the
first comeback is sooner, on 2 of 4 maps (33 against 72 s, 82 against
145 s; seeds 3 and 4 the same). Waves a minute of game: front 0.54, a1lo
0.68. Local re-runs of seed 2 differ from GitHub's (today's front also came
back at 59 s there), so the cloud and the runners do not repeat each other.

## 2026-12-09 19:32Z: phase 1 confirmation, today's front against A1 at dose 6 on 12 fresh maps

Same lab build as batch 2. Planet 1, seeds 5 to 16 (not used to pick the
dose), the run bot to each game's end, arms front and a1lo (muster_dread 6,
half 1).

Prediction, before the batch:

1. Soldiers fell, summed: a1lo at least 1.3x front's; higher on at least 8
   of the 12 seeds (ties not counted).
2. Waves a minute of game, pooled: a1lo 1.1x to 1.4x front's.
3. The first comeback (gap after the first wave) is shorter in a1lo on at
   least 6 of the 12 seeds, the same (within 5 s) on most of the rest.
4. Games lost: a1lo at least front's.
5. "Waves speed up late" (second-half median gap at most 0.6x the
   first's): at most 3 of 12 in either arm.

Scored 2026-12-09 20:03Z (run 48387230092; `arms_joblog.py`, paired by seed). Soldiers
fell front 43, a1lo 70 (1.63x); a1lo higher on 5 seeds, lower on 2, tied on
5 (sign test p 0.45). Waves a minute of game front 0.30, a1lo 0.46 (1.49x);
all gaps after the first: median 145 s against 85 s. First comeback sooner
on 6 seeds, the same on 5, later on none (seed 8's front had no second
wave). Lost 1 each (seed 14, the same game in both). Speed-up games 0 and 1.

1. At least 1.3x: right (1.63x). Higher on at least 8 of 12: WRONG (5;
   five seeds tied, most at 0 deaths in both).
2. 1.1x to 1.4x: WRONG, more (1.49x).
3. Sooner on at least 6, the same on most of the rest: right (6, 5).
4. Lost at least front's: right (1 and 1).
5. At most 3 of 12 speed up in either arm: right (0 and 1).

So A1 at dose 6 holds on fresh maps: a beaten wave comes back sooner (the
gap now follows how much the squad killed, not only the muster's ~150 s
fill), about half again as many waves a minute; the bot loses more
soldiers on a few maps, no more games. It does not make waves rise over a
game.

## 2026-12-09 20:46Z: phase 2, slow fresh ground (fast tubes, slow front)

Roadmap phase 2 (doc of 12-09). Today's build (main d5c79feb5 + the touch
line of #1262), run bot (`scripts/run-bot-plan.txt`), 40 s games on
software Vulkan, planets 1-4 x seeds 1, 2, 3, 1796057728, 1796057729 (20
maps). Measure: the `touch` line (first second a crystal has 20 covered
cells); a fresh crystal is one first touched after t=1; pooled per planet.

Today ("now"): median first touch 8.0, 13, 8.5, 7.5 s on planets 1-4;
under 8 s 12 of 25, 7 of 19, 14 of 34, 17 of 34.

Arm "slow": engine keys `step=0.35 step_by=0.65:1 trail_scale=0.02`
(12-06's lever: 0.35 of the step on fresh ground, the full step in a full
tube); on planet 2 the Sprawler's 1.5 kept, so `step=0.525
step_by=0.975:1`.

Prediction, before the run:

1. Pooled median first touch at least 12 s on every planet.
2. Under 8 s: at most 1 in 5 of the fresh crystals on every planet.
3. Fewer fresh crystals reached by 40 s on at least 3 of the 4 planets.
4. Slime alive at 40 s within 10% of now's on planets 1, 3 and 4 (pooled
   over the 5 maps); planet 2 (the Sprawler walks off its crystals) may
   fall more.

Pass line (roadmap): median first touch at least 8 s on planets 1-4, and
slime at 5:00 within 10% (the 5:00 check is a second, longer run).

Scored 2026-12-09 20:55Z (local, software Vulkan; touches up to 40 s, pooled over the
5 maps of each planet):

| planet | now median | slow median | now under 8 s | slow under 8 s | fresh reached now / slow | slime at 40 s slow / now |
|---|---|---|---|---|---|---|
| 1 Drifter | 8.0 s | 16 s | 12 of 25 | 5 of 19 | 25 / 19 | 1.00 |
| 2 Sprawler | 13 s | 9 s | 7 of 19 | 3 of 7 | 19 / 7 | 1.12 |
| 3 Trunk | 8.5 s | 13 s | 14 of 34 | 6 of 24 | 34 / 24 | 0.88 |
| 4 Swarmer | 7.5 s | 9 s | 17 of 34 | 13 of 29 | 34 / 29 | 0.99 |

1. At least 12 s on every planet: WRONG (planets 2 and 4 at 9 s; planet 2's
   9 s is of 7 crystals, its fresh ground nearly stops).
2. At most 1 in 5 under 8 s: WRONG on all four (26%, 43%, 25%, 45%).
3. Fewer fresh crystals reached by 40 s on at least 3 planets: right (4).
4. Slime at 40 s within 10% on planets 1, 3, 4: WRONG on planet 3 (-12%).

The lever doubles planet 1's median and meets the roadmap's 8 s line on
all four planets (today's sits on it: 8, 13, 8.5, 7.5). It slows the
Swarmer least. Film of planet 1 seed 1796057729 (today's fastest map,
median 4 s): the slow front reaches out as thick fingers, today's as a
spray of specks.

## 2026-12-09 20:55Z: phase 2, slow front at 5:00 (GitHub arms batch)

Same arms, planets 1-4 x the same 5 seeds, 300 s, on GitHub's runners
(lab branch claude/phase2-lab-*, `scripts/arms-queue.txt`). Comeback waves
on in both (main after #1261).

Prediction, before the batch:

1. Slime alive at 5:00 (`at300`), pooled per planet: slow within 10% of
   now on at least 3 of the 4 planets.
2. First touches (PLOG `touch`, up to 40 s): slow's median at least 8 s on
   all four planets; now's under 8 s on at least one.
3. Planet 1: soldiers fell (`fell_end`, summed) in slow at most now's; the
   first wave (first `front` line) within 30 s of now's on at least 3 of
   the 5 seeds.
4. Games lost: slow at most now's.

Scored 2026-12-09 21:31Z (run 48403265295, 40 games, all finished; read from the job
logs). Touches up to 40 s, pooled per planet:

| planet | median now / slow | under 8 s now / slow | fresh reached now / slow | slime at 5:00 now / slow (open games) | fell now / slow | lost now / slow | won now / slow |
|---|---|---|---|---|---|---|---|
| 1 | 9 / 16 s | 12 / 5 | 27 / 19 | 65,338 / 48,982 (0.75) | 36 / 1 | 0 / 0 | 0 / 0 |
| 2 | 12 / 16 s | 7 / 3 | 17 / 8 | 2 open each | 0 / 0 | 0 / 0 | 3 / 3 |
| 3 | 9 / 13.5 s | 13 / 6 | 33 / 26 | 1 and 3 open | 39 / 4 | 3 / 0 | 1 / 2 |
| 4 | 8 / 9 s | 17 / 13 | 35 / 29 | 77,519 / 80,721 on the 4 seeds open in both (1.04) | 43 / 20 | 0 / 0 | 0 / 1 |

Planet 1 waves: the first wave in the same second, or within 3 s, on all 5
seeds, about as big (3,200-5,500 lunging); soldiers fell 17, 8, 9, 2, 0
against 0, 0, 0, 1, 0.

1. Slime at 5:00 within 10% on at least 3 planets: WRONG (planet 1 -25%;
   planets 2 and 3 end too often to compare; planet 4 +4% on the 4 seeds
   open in both).
2. Slow at least 8 s on all four: right (16, 16, 13.5, 9). Now under 8 s
   on at least one: WRONG (9, 12, 9, 8 on GitHub's runners).
3. Planet 1 fell slow at most now's: right (1 against 36). First wave
   within 30 s on at least 3 of 5: right (5).
4. Lost slow at most now's: right (0 against 3, all planet 3).

So the slow front does slow fresh ground, but it also slows every attack
that crosses open ground: the waves still fire on time and as big, and
then crawl into the guns. Soldiers fell 118 against 25 over the batch, the
bot loses no planet 3 game (3 before), and planet 1 keeps a quarter less
slime at 5:00. Not landable as it is.

## 2026-12-09 21:31Z: phase 2, slow front for foragers only (attackers keep the tube step)

Lab change (engine.wgsl, this branch only): with `trail_scale` on, a walker
that is scared (panic, surge, muster march, lunge) or in a raid lump takes
the full tube step wherever it stands; the slow front is the foragers'.
Arms `slowfa` (same keys as `slow`) against `now`, the same 20 maps,
300 s.

Prediction, before the batch:

1. First touches: slowfa within 2 s of slow's median on every planet, at
   least 8 s on all four.
2. Planet 1 soldiers fell (summed): slowfa at least 0.5x now's.
3. Planet 3 games lost: slowfa at least 2.
4. Planet 1 slime at 5:00 (pooled): slowfa 0.8x to 1.0x now's.

Pass line to land it: touches at least 8 s on all four planets, planet 1
fell at least 0.7x now's, planet 1 and 4 slime at 5:00 within 10%, games
lost at least now's minus 1.

Scored 2026-12-09 22:07Z (run 48410843438, 40 games; the `now` games repeat batch 1's
to the walker, so GitHub's runners replay a game exactly):

| planet | median now / slowfa | fresh reached now / slowfa | slime at 5:00, seeds open in both | fell now / slowfa | lost now / slowfa | won now / slowfa |
|---|---|---|---|---|---|---|
| 1 | 9 / 14.5 s | 27 / 22 | 50,319 / 28,638 (0.57; seed 1796057728 down to 1 walker) | 36 / 16 (all 16 in seed 2, lost at 4:19) | 0 / 1 | 0 / 0 |
| 2 | 12 / 13 s | 17 / 9 | 1,255 / 10,575 (2 seeds) | 0 / 1 | 0 / 0 | 3 / 3 |
| 3 | 9 / 14 s | 33 / 30 | 21,609 / 15,269 (1 seed) | 39 / 25 | 3 / 1 | 1 / 2 |
| 4 | 8 / 9 s | 35 / 28 | 83,756 / 81,526 (0.97) | 43 / 38 | 0 / 0 | 0 / 0 |

Planet 1 waves: the first in the same second on all 5 seeds, as big; the
comeback sooner on seed 2 (191 s against 255 s), which wiped the squad.

1. Within 2 s of slow's median, at least 8 s on all four: WRONG on planet 2
   (13 against 16 s); at least 8 s on all four right.
2. Planet 1 fell at least 0.5x now's: WRONG (0.44x, and all in one game;
   none on the other four seeds against 28).
3. Planet 3 lost at least 2: WRONG (1).
4. Planet 1 slime at 5:00 0.8x to 1.0x now's: WRONG (0.57x).

Land line: touches at least 8 s on all four, yes; planet 1 fell at least
0.7x, no (0.44x); planets 1 and 4 slime at 5:00 within 10%, no on planet 1
(0.57x), yes on planet 4 (0.97x); lost at least now's minus 1, yes (2
against 3). FAILS. Letting the attack run at full speed gives back
planets 3 and 4's bites, not planet 1's: a slime that reaches its crystals
later eats less and is smaller by 5:00 (planet 1 0.57x, one map down to a
walker), so its waves come from less. Today's slime already meets the 8 s
line on GitHub (9, 12, 9, 8 s), so phase 2's build does not land.

## 2026-12-09 23:12Z: roadmap phase 3, the Sprawler's front, batch 1 (lab)

Planet 2 x 8 seeds (1-6, 1796057728, 1796057729) x 300 s, the run bot.
Arms: now (today: raid clock, no front); strike (the front, its muster laid
by thread cells, not the packed body, by closeness to the nearest smelling
soldier, `muster_smell` 20 over `muster_smell_r` 150 cells, kept on its
thread by `muster_spread` 0.02, fired from 0.3 of the birth line, tau 40 s,
a local go call `call_keep` 0.8, strikes at mass 0.7); strong (smell 30,
call_keep 0.9, mass 1.0); fire (strike with `muster_fire` 50: alarm over
50 burns the muster; fire lays 50 alarm on the Sprawler, but shots lay 50
too). Local pilots (cloud software GPU, seeds 1 and 1796057728, 150-180 s):
strike-like forms gave 0 bites; without the thread gate a 1,000-5,000
walker wave either wiped the squad or bit nobody. A strike is a play log
`front` line with most >= 50.

Prediction, before the batch:

1. Soldiers fell, summed over 8 maps: now 0-3; strike >= 5 and > now;
   strong > strike.
2. First strike in strike: between 0:45 and 2:00 on at least 4 of the
   maps that have one; earlier than 0:45 on at least 1 (a squad landing
   near threads).
3. Two or more strike places at least 60 cells apart in a game: at least
   half of strike's games with 2+ strikes.
4. Slime at 5:00 (at300, paired): strike at least 0.85x now on at least 5
   of the maps both have open at 5:00 (raids are off with the front).
5. Wipes (squad gone): strike 0; strong at least 1.
6. Fire: strikes summed at most 0.7x strike's (shots lay alarm too, so it
   may cut most of them).

Land line for a port: strike or strong meets 2 (first strike 0:45-2:00 on
half the maps or more), fell >= 1 on at least 3 maps, at most 1 wipe, 3,
and 4.

Scored 2026-12-09 23:30Z (run 48428130135, job logs). now: 0 bitten on all
8 maps (won 5, open 3). strike: soldiers fell 80 summed (71 bitten, on 7
of 8 maps), squad wiped on 5 of 8 (seed 3 at 0:46), strikes 16 summed of 425-4,318 walkers, most
maps one strike, the first at 0:20-0:26 on 5 maps (87, 88, 66 s on the
rest), no map open at 5:00. strong: fell 70 (61 bitten), wiped 4 of 8. fire:
fell 55 (50 bitten), wiped 2 of 8, open 1; strikes 10 (0.63x strike's), first strikes
later on 3 maps (116, 192, 117 s against 87, 88, 66).

1. now 0-3: right (0). strike >= 5 and > now: right (80). strong >
   strike: WRONG (70 < 80).
2. 0:45-2:00 on at least 4: WRONG (3 of 8). Earlier than 0:45 on at
   least 1: right (5).
3. Two places in half of strike's games with 2+ strikes: right, barely
   (1 of 2: seed 1796057728's seven strikes came from 2 places).
4. Slime at 5:00: VOID (no strike game open at 5:00).
5. strike 0 wipes: WRONG (5). strong at least 1: right (4).
6. Fire at most 0.7x strike's strikes: right (0.63x), and it wiped 2
   squads, not 5.

Fails the land line: strikes come at once (a thread cell near a landing
squad fills its muster in about 3 s at smell 20, tau 40) and big (most
cells fill together, so one strike of hundreds to thousands); 400 lunging
walkers kill a planet 2 squad.

## 2026-12-09 23:48Z: roadmap phase 3, the Sprawler's front, batch 2 (lab)

Planet 2 x the same 8 seeds x 300 s; now and batch 1's arms are not played
again. New lab key `mass_spread` (the mass's own spread; 0 = the
muster's). slow: the muster kept on its cell (`muster_spread` 0, so a
thread cell ripens by how long it smells the squad, not by how many cells
round it are full), tau 150 s, fired from 0.1 of the birth line, strikes at
mass 0.5 with the mass spreading 0.1; slowfire: slow with `muster_fire` 50;
slow100: tau 100; firesmall: batch 1's fire arm with strikes at mass 0.4
and `lunge_bite` 2. Local pilots (cloud GPU, 180 s): slow-like forms on
seed 3 gave one 191-walker strike at 1:12 (batch 1's strike wiped that
squad at 0:46); on seed 1796057728 holders gathered (97-160) with no
strike by 3:00.

Prediction, before the batch:

1. Wipes: slow at most 2 of 8 (strike's 5); slowfire at most slow's.
2. First strike (most >= 50) in slow: at 0:45 or later on at least 6 of
   the maps that have one.
3. Soldiers bitten, summed: slow between 5 and 40 (now 0, strike 80).
4. slow100 strikes earlier than slow on at least 5 of the maps both have
   one, and bites more in sum.
5. firesmall: wipes at most 1, bitten summed below fire's 60.
6. Strikes from 2+ places (60 cells apart) in at least half of slow's
   games with 2+ strikes.
7. Slime at 5:00: slow at least 0.85x now on at least half of the maps
   both have open.

Land line for a port: one arm with at most 1 wipe, first strike 0:45 or
later on at least 6 of its maps with one, bites on at least 3 maps, and 6.

Scored 2026-12-10 00:06Z (run 48434030621, job logs; now and fire from run
48428130135). Wiped: slow 1 (seed 4, 3:56), slowfire 1 (seed 4, 3:14),
slow100 1 (seed 5, 3:08), firesmall 3. Bitten, summed (maps with any):
slow 42 (3), slowfire 20 (2), slow100 56 (4), firesmall 47 (6); now 0.
First strikes: slow 34, 110, 64, 43, 34, 172 s (2 maps none); slow100 25,
109, 54, 29, 29, 47, 118, 137 s; slowfire 40, 115, 42, 206, 260 s.
Strike sizes: slow 66-718, slow100 56-1,287, slowfire 83-1,514,
firesmall 52-3,653. Slime at 5:00 where both open: slow seed 5 8,132 vs
now 25,804, seed 1796057728 6,313 vs 983; slow100 seed 1796057728 8,282
vs 983.

1. slow at most 2 wipes: right (1). slowfire at most slow's: right (1).
2. slow first strike 0:45 or later on at least 6 of its maps: WRONG (3 of
   6; 34, 43 and 34 s on three).
3. slow bitten 5-40: WRONG, just over (42).
4. slow100 earlier on at least 5 of the maps both have one: right (6 of
   6), and bites more: right (56 against 42).
5. firesmall at most 1 wipe: WRONG (3); bitten below fire's 60: right
   (47; fire's was 50 bitten, 55 fell: batch 1's score first said 60).
6. 2+ places in half of slow's multi-strike games: right (2 of 3).
7. slow at 5:00 at least 0.85x now on half the maps both open: right,
   barely (1 of 2).

Land line: no arm meets it. slow100 comes closest: 1 wipe in 8, bites on 4
maps, 2-3 places in 3 of its 4 multi-strike games, first strike 0:45 or
later on 5 of 8 (needs 6). Fire burning the muster (slowfire) cuts bites
(20 against 42) and makes first strikes later, but wipes the same. A
smaller mass line alone (firesmall) does not make strikes small: the
whole ripe area still fires at once.

## 2026-12-10 04:36Z: roadmap phase 3, the Trunk's front, batch 1 (lab)

Lab branch claude/phase3-trunk-lab-1796875473, written before the batch
(Arms on the lab PR, scripts/arms-queue.txt): planet 3 x seeds 1-6,
1796057728, 1796057729 x 300 s, the run bot. Arms: now (each set walker
springs 8 s after it sets, raids on the clock), noraid (the same spring,
front on with nothing mustering, so no raid clock), amber15 (shots on the
amber's armour charge its cell's muster 0.4 a blow, amber fills by itself
over tau 15 s, a cell over 0.9 springs and its call takes amber holding
0.3 or more with it; no 8 s hold), amber15q6 (called amber needs 0.6),
amber25 (tau 25 s). Local pilots on seed 1 (software GPU, 150 s): today
lost at 2:16 with 8 fell (fruit, raids); amber from shots alone left 4-6k
amber frozen and sprang 150-260 (easier); with its own fill, springs of
1,400-2,900 in 2-3 episodes, 1-7 fell by the front.

1. now loses 3-5 of the 8 maps.
2. noraid within one map of now, fell 0.7-1.3x now.
3. amber15: maps lost at most now's; fell 0.6-1.2x now; deaths by the
   front on at least 4 maps; 2-4 spring episodes a map (bursts 30 s or
   more apart), the biggest 1,000-2,500; first burst 0:20-0:40 on at least
   6 maps.
4. amber15q6 fell at most 0.7x amber15's.
5. amber25 has fewer episodes than amber15 (median one fewer), fell at most
   amber15's.
6. Slime at 5:00, amber15 within 25% of now on most maps both open.

Land line for an amber arm (all four): maps lost at most now's; fell
0.5-1.25x now; front deaths on at least 3 maps; 2 or more spring episodes
on at least 5 of 8 maps.

Scored 2026-12-10 05:2xZ (run 48473274843, job logs; research reader
/home/claude/work/p3tarms/readt.py, not in the repo). Soldiers fell
(fell_end, summed over 8 maps) and maps lost: now 107, 5 lost (won 1, open
2); noraid 89, 5; amber15 69, 3; amber15q6 37, 1; amber25 56, 3. Deaths with
a bite from the front (strikers counted as the front's lunge): amber15 on 6
maps, amber15q6 6, amber25 5. Spring episodes (seconds with strikers alive
up 100 or more, merged when under 30 s apart) a map: amber15 4, 2, 3, 3, 2,
3, 5, 3; amber25 3, 3, 2, 5, 2, 4, 1, 3. Biggest episode a map, amber15:
2,843, 2,881, 12,050 (seed 3 at 0:15), 3,570, 3,411, 3,507, 2,045, 3,707.
First burst, amber15: 29, 21, 15, 20, 21, 24, 16, 17 s. Amber held at most
3,574-12,263 walkers a map.

1. now loses 3-5: right (5).
2. noraid within one map, fell 0.7-1.3x: right (5 maps, 0.83x). The raid
   clock leaving changes little; the amber is what lowers the toll.
3. amber15: lost at most now's, right (3); fell 0.6-1.2x, right (0.64x);
   front deaths on 4+ maps, right (6); 2-4 episodes, right on 7 of 8 (one
   map 5); biggest 1,000-2,500, WRONG (7 of 8 bigger, 2,045-12,050); first
   burst 0:20-0:40 on 6+ maps, WRONG (5; three at 0:15-0:17).
4. amber15q6 fell at most 0.7x amber15's: right (0.54x).
5. amber25 one episode fewer: WRONG (median 3 both); fell at most
   amber15's: right (56 against 69).
6. Slime at 5:00 within 25% on most maps both open: WRONG, 1 of 2 (seed 6
   12,865 against 43,949; seed 1796057728 69,695 against 67,714).

Land line: amber15 and amber25 meet it (lost 3 of 8 against 5, fell 0.64x
and 0.52x, front deaths on 6 and 5 maps, 2+ episodes on 8 and 7);
amber15q6 is too soft (0.35x). The amber springs make planet 3 easier for
the bot than the 8 s drizzle, and every map's first spring comes within
0:15-0:29 of the first shots on the amber.

## 2026-12-10 06:30Z: roadmap phase 3, the Trunk's front, batch 2 (lab)

Lab PR #1269, written before the batch: batch 1's amber dropped the charge
of a shot on any cell the shot cut that same step (the field pass keeps a
cut cell's muster as it was), which the port's software-GPU test found.
Fixed; planet 3 x the same 8 seeds x 300 s. amber15f, amber25f = batch 1's
arms with the fix; amber15fire = amber15f with fire burning the charge.
Today's games (now: 107 fell, 5 lost) are not replayed (no amber in them).

1. amber15f: more fell than batch 1's amber15 (69), 69-110; maps lost 3-5;
   first burst no later than amber15's on at least 6 of 8 maps.
2. amber25f: fell 56-85 (batch 1's amber25 56 up to 1.5x).
3. amber15fire: fell at most amber15f's, and maps lost at most amber15f's.

Land line as batch 1's (against now): maps lost at most 5; fell 53-134;
front deaths on at least 3 maps; 2+ spring episodes on at least 5 of 8.

Scored 2026-12-10 06:5xZ (run 48487903002, job logs). amber15f and
amber25f played batch 1's amber15 and amber25 games exactly, map for map
(69 fell, 3 lost; 56, 3): on planet 3 no cell a shot cut ever held a blow
on a set walker in the same step, so the fix changes nothing there (it
matters on the test's race world, where a lone set cell is shot over and
over). amber15fire: 53 fell, 2 lost (won 2), front deaths on 7 maps, 2+
springs on 7; seed 1796057728 lost at 1:30 (14 fell) where amber15 kept it
open with 6.

1. amber15f more fell than 69: WRONG (69, the same games); maps lost 3-5:
   right (3); first burst no later on 6+: right (the same on all 8).
2. amber25f fell 56-85: right (56, the same games).
3. amber15fire at most amber15f's fell and maps lost: right (53, 2).

Land line: amber15f and amber25f meet it as batch 1's arms did;
amber15fire misses it by a hair (53 fell against the 53.5 floor).

## 2026-12-10 21:52Z: fire burns the Sprawler's muster, batch 1 (lab)

Slime fights lane, week 1 (the lane brief: `muster_fire` did not land in
#1267 because shots lay alarm too, so it halved bites without fewer wipes;
it needs a fire-only burn). Lab key `fire_muster` R: within R cells of a
burning cell (fire's heat over the plants' burn line, `firekill`'s test) the
front's muster, mass, call and go call are spent. Planet 2 x 8 seeds (1-6,
1796057728, 1796057729) x 300 s, GitHub. Arms: now (today, the run bot with
no cards), torch (the bot brings a torch needle: cards=2,want=torch.needle),
burn1 and burn2 (torch with `fire_muster` 1 and 2). Local pilot, seed
1796057728, 150 s (software GPU, not GitHub's games): torch wiped at 1:44
(10 fell, all to strikes), burn1 wiped at 2:29 (11 fell).

1. torch against now: the torch needle alone (no Split, Rate, Range) is a
   weaker gun on planet 2: fell at least now's, maps lost at least now's.
2. burn1 against torch: fell at most 0.8x; maps lost at most torch's;
   front deaths still on at least 3 maps.
3. burn2: fell at most burn1's.
4. On maps both torch and burn1 lose, burn1's wipe comes later on most.

Land line (fire is the Sprawler's counter): a burn arm with fell at most
0.8x torch's AND fewer maps lost than torch (or both 0 and fell at most
0.7x) AND front deaths on at least 3 maps. Without fire nothing changes by
construction (the key reads only burning cells), so step 2's band holds
for a squad that brings none.

Scored 2026-12-10 22:4xZ (run 48656549019, job logs; all 32 games played).

| Arm | Fell | Maps lost | Bitten by the front | Maps with a front death |
|---|---|---|---|---|
| now (no cards) | 59 | 1 (won 6, 1 open) | 48 | 4 |
| torch | 91 | 6 (1 open) | 35 | 6 |
| burn1 | 79 | 7 (1 open) | 36 | 6 |
| burn2 | 85 | 7 (1 open) | 36 | 6 |

First strikes come at the same seconds with and without the burn (seed 4:
0:41 in all three torch arms). Wipes moved both ways (seed 1796057728 1:43
-> 2:03 / 2:22; seed 1796057729 4:04 -> 1:28 / 3:13).

1. torch fell and lost at least now's: right (91 vs 59, 6 vs 1). The torch
   needle alone is a much weaker planet 2 gun for the bot.
2. burn1 fell at most 0.8x torch's: WRONG (0.87x), lost at most torch's:
   WRONG (7 vs 6); front deaths on 3+ maps: right (6).
3. burn2 fell at most burn1's: WRONG (85 vs 79).
4. burn1's wipe later on most maps lost in both: WRONG (3 later, 2 sooner, 1 same, of 6).

Land line: not met. Spending the muster where fire burns changes nothing the
bot can see: bites by the front 35 -> 36. Likely why (not yet measured): the
Sprawler's threads keep a strong trail (`thread_trail` 1), and a cell whose
trail is over the plants' wet line does not burn (`slime_fire` returns 0
and the trail decides), so fire stops at the thread instead of running
along it to the muster. Squad and arsenal's 12-map batch the same day (draft
#1274): Tinder and a Torch cut strikes about 70% but lost 11 of 12 (kills
halved, own soldiers burned).

## 2026-12-10 22:47Z: fire burns the Sprawler's muster, batch 2 (lab)

Batch 1 found fire stops at the Sprawler's threads: a cell whose trail is
over the plants' wet line counts as wet. Lab bit `thread_dry`: a thin cell
(walkers on it, its 3 x 3 not packed) never wets against fire, so fire runs
along a thread wherever there is fuel (plants, or crust) under it. Planet 2
x the same 8 seeds x 300 s. Arms: dry (torch + thread_dry), dryburn (dry +
`fire_muster` 1), drynow (no cards + thread_dry: the bot carries no fire, so
this should play batch 1's now unless something else lights fires).
Compared with batch 1's torch (91 fell, 6 lost, 35 bitten by the front)
and now (59, 1, 48). Local pilot, seed 1796057728, 150 s: dry and dryburn
both still open at 2:30 with no front bites, where torch was wiped at 1:44.

1. drynow plays now's games (fell 59, lost 1) within 10% on fell, lost the same.
2. dry: bitten by the front at most 0.7x torch's (at most 24); fell at most
   torch's; maps lost at most torch's.
3. dryburn: bitten by the front at most dry's.
4. dry or dryburn: the slime is bigger at the end than torch's on most maps
   (threads burning cost kills, not slime).

Land line (fire is the Sprawler's counter, on top of Squad and arsenal's
loadout work): dry or dryburn with front bites at most 0.7x torch's AND
maps lost fewer than torch's AND drynow within 10% of now on fell with the
same maps lost (no change without fire).

Scored 2026-12-10 23:5xZ (run 48666055094, job logs; all 24 games played).

| Arm | Fell | Maps lost | Bitten by the front | Maps with a front death |
|---|---|---|---|---|
| torch (batch 1) | 91 | 6 | 35 | 6 |
| dry | 84 | 4 (won 1, 3 open) | 31 | 6 |
| dryburn | 86 | 7 (won 1) | 32 | 6 |
| drynow | 59 | 1 | 48 | 4 |
| now (batch 1) | 59 | 1 | 48 | 4 |

1. drynow plays now's games: right (the same 8 games exactly: without fire
   nothing changes).
2. dry front bites at most 0.7x torch's (24): WRONG (31, 0.89x); fell at
   most torch's: right (84); maps lost at most torch's: right (4).
3. dryburn bites at most dry's: WRONG (32 vs 31).
4. not scored (the end sizes are not in the job logs' PLOG lines).

Land line: not met (bites 0.89x, not 0.7x; dryburn lost 7). Two batches on
the mechanism: fire is not the Sprawler's counter from the slime's side.
dry's maps paired against torch: 2 better (seed 3 won, seed 1796057729
open), 1 worse (seed 4 open where torch won), 5 the same; sign p 1.0.

## 2026-12-11 00:08Z: the levels mix at their borders (`level_mix`), batch 1 (lab)

Slime fights lane, on Look's 12-10 ask (step 10's levels meet on straight
borders, "a map of countries"). Lab key `level_mix` p: each step a walker
off a levelled crystal takes, with chance p, the level marked this step on
a random cell beside its own (`breed` marks each cell in `gdep` block 5;
`level_vote` in `born`). A rule at birth alone (the first try) left packed
borders straight, since packed bodies seldom bud at their borders. Films on
step 10 seed 1 (cloud GPU, 60 and 90 s): 0.002 barely moves a border, 0.01
gives a speckled fringe where orange meets purple, 0.03 a broad mixed band
and purple specks deep into the orange. GitHub batch, the run bot, 300 s:
steps 2 and 3 x 8 seeds (now, mix01, mix03; step 2's now is lab #1277 batch
1's, 59 fell, 1 lost), step 6 x 4 seeds (now, mix01).

1. mix01: soldiers fell within 0.8-1.25x now on step 2 and on step 3; maps
   lost within one of now's on each.
2. mix03: fell further from now than mix01 on at least one step.
3. Step 6 mix01: fell within 0.7-1.4x now (4 maps).

Land line (two-sided band, the lane's rule for a change to a step's slime):
mix01 within 0.8-1.25x now's fell and within one map lost on steps 2 and 3.
Step 1 cannot change (every walker is level 0 there).

Scored 2026-12-11 01:4xZ (Arms run 48678948117, job logs; the reader
keys games by step, arm and seed). Soldiers fell, maps lost, won, of 8:

| step | now | mix01 | mix03 |
|---|---|---|---|
| 2 | 59 fell, 1 lost, 6 won (lab #1277) | 50, 2, 5 | 37, 1, 5 |
| 3 | 69, 3, 1 | 65, 2, 0 | 40, 2, 1 |
| 6 (4 maps) | 18, 1, 0 | 19, 1, 0 | - |

Step 2's now was played by the same plan (cards=0, rifle) on the same
seeds. Its games and mix01's part on 5 of 8 maps (seed 4 won with 15
fell against lost with 13; seed 3 won both, 8 fell against 0): level
marks change which walker carries which level from step 2's first border
on, so single maps are chaos and only the totals compare.

1. mix01 within 0.8-1.25x on steps 2 and 3, lost within one: right (0.85x,
   2 against 1; 0.94x, 2 against 3).
2. mix03 further from now than mix01 on at least one step: right on both
   (0.63x, 0.58x): a broad mixed band makes the slime easier (why is not
   measured).
3. Step 6 mix01 within 0.7-1.4x: right (1.06x).

Land line: mix01 meets it. Ported on at 0.01 (the films' choice, Look's
pick); step 1 replays today's game exactly (seed 1, 60 s, play logs equal
line for line, level_mix 0.01 against 0).
## 2026-12-11 03:1xZ: the Trunk's tell, a slower amber charge, batch 1 (lab)

Slime fights lane, after Look's 12-11 check (filmed `league=3:1` at zoom 10):
the amber reads one even gold up to each spring, and a test skin on the
muster (germ block 6) lit only in the second a patch sprang, so no view
tell can lead the Trunk's spring. Lab field dumps (planet 3 seed 1, 75 s,
a dump every 5 ticks): today (amber 0.4 a blow, join at 0.3) a quarter of
the cells that spring do so within 0.4 s of charging past 0.15, median 3.3
s, and 100-350 cells sit at 0.5-0.9 at a time. amber 0.1 with join 0.5:
1,200-1,300 cells sit at 0.5-0.9 for about 15 s before the spring at 0:49,
median lead 16.7 s, 92% of springing cells over 4 s; amber 0.05: 50
springing cells, median 14 s (a lead, but few springs).

Arms, step 3 x 8 seeds x 300 s: now (= #1271's game: 69 fell, 3 lost),
a10 (amber 0.1, amber_q2 0.5), a10q3 (amber 0.1), a05 (amber 0.05,
amber_q2 0.5).

1. now replays #1271's 69 fell, 3 lost exactly (nothing on step 3 changed
   since).
2. a10: fewer soldiers fell than now, within 0.8-1.25x (55-86); lost 2-4.
3. a05: fell under 0.8x now (too soft: too few springs).
4. a10q3: fell at least a10's (a lower join level springs more cells).

Land line (two-sided band and a tell): an arm whose fell is within
0.8-1.25x now's and maps lost within one of now's, and whose local dumps on
seeds 1-3 give a median lead of at least 4 s with at least 75% of springing
cells over 2 s. Steps 1-2 have no amber (it is the Trunk's key).

Scored 2026-12-11 04:0xZ (Arms run 48704852012, job logs). Soldiers
fell, maps lost, won, of 8 on step 3:

| arm | fell | lost | won |
|---|---|---|---|
| now | 43 | 2 | 1 |
| a10 (0.1, join 0.5) | 34 (0.79x) | 0 | 2 |
| a10q3 (0.1, join 0.3) | 70 (1.63x) | 2 | 1 |
| a05 (0.05, join 0.5) | 21 (0.49x) | 0 | 4 |

1. now replays #1271's 69 / 3: WRONG (43 / 2). Main moved since: most
   likely Squad's #1274 (the squad's own fire no longer burns its
   soldiers; the run bot buys a Torch on step 3).
2. a10 within 0.8-1.25x, lost 2-4: WRONG, just under (0.79x, 0 lost).
3. a05 under 0.8x: right (0.49x).
4. a10q3 at least a10's fell: right (70 against 34).

The tell measure in the land line was ill-posed: "lead from 0.15" counts
amber's own fill (`amber_self`), which lifts the whole amber to 0.15-0.3
evenly; today scores 8.3 s on it (seed 1, amber cells only) though Look
saw no tell. The measure that matches what Look saw is contrast: among
amber cells that spring, the share whose muster was at least 0.5 three
seconds before, over the share of all amber cells at 0.5 then (lift; 1 =
no tell). Seed 1: today 1.1 (no tell); a10 2.5 (at 0.7, 3.3; 5 s before,
2.0). No arm meets the land line (a10's band fails by a hair).

## 2026-12-11 04:0xZ: the Trunk's tell, batch 2 (lab)

Between a10 (0.79x) and a10q3 (1.63x): the join level sets the springs'
reach, the amber a blow the tell. Step 3 x the same 8 seeds x 300 s, on the
same base as batch 1 (now = 43 fell, 2 lost, not played again): a10q4
(amber 0.1, join 0.4), a10q45 (0.1, 0.45), a12 (0.12, 0.5).

1. a10q4: fell 45-65 (within 1.05-1.5x now); maps lost 1-3.
2. a10q45: fell between a10's 34 and a10q4's.
3. a12: fell 34-50.
4. Contrast (local dumps, seeds 1-3, 3 s before, at 0.5): every arm at
   least 2.

Land line (restated before this batch): fell within 0.8-1.25x now's
(35-53) and maps lost within one of now's (1-3), and contrast at least 2 on
seeds 1-3 (3 s before, muster 0.5). If two arms pass, the one nearer now's
fell.

Scored 2026-12-11 04:3xZ (Arms run 48710417268). Step 3, 8 maps, against
now's 43 fell, 2 lost:

| arm | fell | lost | won | contrast seed 1 (0.5 / 0.7) |
|---|---|---|---|---|
| a10q4 (0.1, join 0.4) | 55 (1.28x) | 0 | 1 | 1.9 / 2.2 |
| a10q45 (0.1, join 0.45) | 63 (1.47x) | 1 | 4 | 2.1 / 2.6 |
| a12 (0.12, join 0.5) | 71 (1.65x) | 1 | 1 | 2.6 / 3.4 |

Contrast on seeds 1-3 (3 s before, local dumps): now 1.1-1.2 (at 0.7,
1.3-1.5); a10 2.5 / 1.9 / 1.8 (at 0.7, 3.3 / 2.4 / 2.1); a10q3 1.6 / 1.5 /
1.4.

1. a10q4 fell 45-65: right (55); maps lost 1-3: WRONG (0).
2. a10q45 between a10's 34 and a10q4's 55: WRONG (63, more than a10q4).
3. a12 34-50: WRONG (71).
4. contrast at least 2 everywhere: open (seeds 2-3 running).

No arm meets the land line. The totals are not monotonic in the join level
(a10q45 above a10q4), and per map no arm differs from now by a sign test
(a10 against now: 3 maps more fell, 3 fewer, 2 the same; a10q4: 4 more, 3
fewer, 1 the same): on 8 maps the band's edges are within the noise of
one lost map (12-26 fell). Batch 3 plays more seeds of the two arms at the
band's edges rather than a new variant.

## 2026-12-11 04:3xZ: the Trunk's tell, batch 3 (lab): more maps

Step 3 x 8 new seeds (7-14) x 300 s: now, a10 (amber 0.1, join 0.5),
a10q4 (0.1, join 0.4). Read over all 16 maps (batches 1-3).

1. a10 over 16 maps: fell 0.8-1.0x now's.
2. a10q4 over 16 maps: fell 1.05-1.3x now's.
3. Maps lost: both within two of now's over 16.

Land line over 16 maps: fell within 0.8-1.25x now's and maps lost within
two of now's (one per 8 maps, as before); the contrast as before (at least
2 at 0.5 three seconds before on seeds 1-3, or at 0.7 if Look draws the top
of the range). Of two that pass, the better contrast (a10).

Scored 2026-12-11 05:0xZ (Arms run 48714603758). Seeds 7-14: now 71
fell, 0 lost; a10 18, 0; a10q4 50, 1. Over all 16 maps: now 114 fell, 2
lost; a10 52 (0.46x), 0; a10q4 105 (0.92x), 1. Two maps decide much of
it (now's seeds 13 and 14, 21 and 34 fell); per map a10 against now is 6
more, 6 fewer, 4 the same.

1. a10 0.8-1.0x over 16: WRONG (0.46x; batch 3 18 against 71).
2. a10q4 1.05-1.3x over 16: WRONG (0.92x).
3. Maps lost within two: right (0 and 1 against 2).

Land line: a10q4 meets the band (0.92x, 1 lost against 2) but not the
contrast as written (at 0.5: 1.9 / 1.5 / 1.7 on seeds 1-3; at 0.7: 2.2 /
1.8 / 1.7; today 1.1-1.2 and 1.3-1.5); a10 has the contrast (2.5 / 1.9 /
1.8; at 0.7, 3.3 / 2.4 / 2.1) and fails the band (0.46x). The 2x bar was
this lane's guess at what reads; the test of a tell is a film, so a10q4
goes to Look to film on main (the keys exist there) before it lands or is
written off.

## 2026-12-11 05:4xZ: the Trunk's tell, a charge that spreads through the amber, batch 1 (lab)

Look filmed the slower charge (amber 0.1, join 0.4; PR #1303, closed): a
thin haze on a few dozen edge cells and specks, never a patch, so it is
not a tell. Lab key `amber_spread` s: on a set cell, the muster goes s of
the way a step to the mean of the set cells beside it, so a hit patch of
amber heats as a whole. Pilot (planet 3 seed 1, 75 s, amber 0.1, join 0.4,
s 0.5): no local hot spot (the amber is one connected body, so the whole
of it charges): the share of amber at muster 0.5 or more climbs from 0.14
at 0:28 to 0.93 at 0:42, and the big spring comes at 0:43-0:47 (1,650 of
2,600 amber walkers), like the Drifter's core heating before its wave; the
first small springs (0:25-0:29, about 670 walkers) come before any heat.
s 1.0 dilutes the charge (hot share 0.34-0.59, contrast under 1). Filmed
with Look's amber skin (0.5-0.9 smoothstep): the amber sits at 0.5-0.8, so
the skin tints it only faintly; Look's range would move down.

Arms, step 3 x 16 seeds (1-6, 7-14, 1796057728, 1796057729) x 300 s, on
this branch's main (with #1290's level mix, so now is played again): now,
s5 (amber 0.1, join 0.4, spread 0.5), s3 (amber 0.1, join 0.4, spread
0.3).

1. s5: fell within 0.8-1.25x now's; maps lost within two of now's.
2. s3: between s5 and #1303's slower charge alone (0.92x of its now).
3. Local dumps, seeds 1-3, s5: the share of amber at 0.5 or more rises by
   at least 0.4 in the 10 s before each spring of 500 walkers or more.

Land line: fell within 0.8-1.25x and lost within two of now's over 16
maps, and Look's film says the heat reads before the big springs.

Scored 06:3xZ (Arms run 48722603226, 16 maps each; fell / lost / won):
now 100 / 2 / 2, s5 139 / 3 / 4 (1.39x), s3 135 / 2 / 0 (1.35x).

1. s5 within 0.8-1.25x: WRONG (1.39x, too hard); lost within two: right.
2. s3 between s5 and 0.92x: right on the letter (1.35x), but the spread
   itself, not its size, makes it harder.
3. Heat rise before each big spring: PARTLY. Seed 1's big spring (0:43)
   and the first big springs on seeds 2 and 3 follow a rise of 0.4 or
   more; after them the amber stays warm (0.5-0.7) and walkers leave it at
   100-300 a second with no rise before (springs on the call at join 0.4,
   or set walkers shot, which the dump can't tell apart); the first small
   springs (0:25-0:29) come before any heat.

Land line: not met (band). The warm amber left after a spring keeps
feeding the front, so the planet gets harder.

## 2026-12-11 06:3xZ: the Trunk's tell, a charge that spreads through the amber, batch 2 (lab)

Batch 1's spread (0.5) heats the amber as a whole before the big spring
(Look's film with the skin at 0.3-0.75: about 6-8 s of glowing amber
reads), but leaves it warm afterwards, so it is 1.35-1.39x harder. Three
ways to make the warm plateau spring less, all with spread 0.5, on the
same base and 16 seeds (now is batch 1's, replayed exactly, not run again):
q6 (amber 0.1, join 0.6: the call takes only hot amber), c6 (amber 0.1,
join 0.4, call_keep 0.6: the call reaches fewer cells), h5 (amber 0.05,
join 0.5: half the charge a hit, so the heat climbs slower).

1. h5: fell within 0.8-1.25x of now's (100), lost within two.
2. q6: 1.0-1.3x.
3. c6: harder than q6 (the warm amber still joins at 0.4).

Land line (the last batch for this mechanism, by the lane's two-batch
rule): an arm within 0.8-1.25x and lost within two of now's over 16 maps,
whose local seed 1 dump still shows the heat rise before the big spring;
else the spreading charge gets its dead-ends line with the slower charge's
and the Trunk's tell goes to Scott as a card.

Scored 07:3xZ (Arms run 48729416215, 16 maps each; fell / lost / won;
now from batch 1, 100 / 2 / 2): h5 58 / 1 / 2 (0.58x), q6 130 / 2 / 2
(1.30x), c6 115 / 2 / 2 (1.15x).

1. h5 within 0.8-1.25x: WRONG (0.58x, softer: half the charge a hit, and
   the warm amber joins the call less).
2. q6 1.0-1.3x: right (1.30x, at the edge).
3. c6 harder than q6: WRONG (1.15x against 1.30x): a shorter call springs
   less of the warm amber than a higher join does.

Land line: c6 meets the band (1.15x, 2 lost against 2; paired by seed it
lost more on 8 maps, fewer on 7 and as many on 1, so no shift a sign test sees); its
local seed 1 dump (75 s) shows the heat before the big spring: the share
of amber at 0.5 or more climbs from 0.06 at 0:26 to 0.95 at 0:42, and
about 1,900 walkers spring at 0:42-0:48; the first small springs
(0:25-0:29, about 630) still come before any heat. LANDS: ported with
`call_keep` 0.6 on the Trunk.

## 2026-12-11 08:0xZ: the slime reaching every crystal at once, batch 1 (lab)

Scott (12-11 07:28Z): "The slime still seems to get to every crystal on the
map almost immediately"; 07:30Z: "Right now I think we are at all crystals
touched by 10 seconds", and the pass line, about half the crystals still
untouched at 1:00 with attacks as strong as today's, "sounds good". His
Dec 1 slime (main aba40a108, before food-sized slime, #1052) spreads at
today's pace: planets 1-4 x seeds 1-2, idle squad, crystals with any slime
on them 60 of 102 at 0:10 and 75 at 1:00 on Dec 1, 57 of 103 and 76 today
(20 cells or more: 32 and 44 on Dec 1, 36 and 48 today); the start alone
covers 17-27 of them. Lab rule: with fast tubes on (`trail_scale`
0.02, `step_by`), a forager's step on fresh ground falls to `step`, while
an attacking walker (scared, marching, lunging, surging, a striker, in a
raid lump) keeps the full tube step (roadmap phase 2's slowfa). Pilots,
planet 3 seed 1, idle, any slime at 1:00: today 16 of 17; step 0.15 12;
0.07 11; 0.03 11 (the start covers 4 and sits beside several more);
roaming specks, far smell and surges off change little.

Arms (play log `cover` lines every 10 s: crystals with 1, 20 cells,
half their cells), steps 1-4 x seeds 1, 2, 3, 1796057728 x 300 s, the run
bot: now, f15 (`step` 0.15 on fresh ground), f05 (0.05).

1. now: any slime on 65% or more of the crystals at 1:00 (all 16 maps).
2. f15: 55-65% at 1:00; f05: 50-60%.
3. f05: soldiers fell 0.6-0.9x now's; the slime at 5:00 0.7-0.9x now's.
4. f15 between now and f05 on both.

Land line: an arm at 50% or under at 1:00, with soldiers fell 0.8-1.25x,
the slime at 5:00 0.8x or more, and maps lost within two of now's. If the
slower front alone can't get there, the next batch starts the slime
smaller.

Scored 08:5xZ (Arms run 48740899189; any slime / 20 cells at 1:00 of all
crystals; soldiers fell; maps lost / won): now 109/201 (54%) / 72, fell 123,
0 / 5; f15 80/201 (40%) / 54, fell 19, 0 / 5; f05 75/201 (37%) / 52, fell
21, 0 / 8. Bites 118 -> 10 and 14; the bot's income and soldiers bought the
same (170k-174k, 395-421); the slime at 1:00 about the same, at 2:00 0.75x
on step 1.

1. now 65% or more at 1:00: WRONG (54%; the bot clears crystals as it goes,
   where the idle squad's maps had 74%).
2. f15 55-65%, f05 50-60%: WRONG (40% and 37%, slower than that).
3. f05 fell 0.6-0.9x: WRONG (0.17x).
4. f15 between: on the spread yes, on soldiers fell no (19 against 21).

Land line: not met. The spread line is met, but the slime also crawls onto
the squad on fresh ground, so it bites far less (the fronts fire at the
same times; what bites is mostly slime flowing over soldiers).

## 2026-12-11 09:0xZ: the slime reaching every crystal at once, batch 2 (lab)

Lab key `fresh_near` R: within R dish cells of a smelling soldier every
walker keeps the full tube step, so the slow front slows the slime's spread
over the map and not its fight round the squad. Same 16 maps; now is batch
1's (the lab's sense change does nothing with `trail_scale` 0, and the base
is the same). Arms: f05n100 (fresh step 0.05, R 100), f05n200 (R 200),
f15n100 (0.15, R 100).

1. f05n100: any slime at 1:00 45% or under; soldiers fell 0.5-0.9x now's.
2. f05n200: 50% or under; fell 0.7-1.1x.
3. f15n100: spread between f05n100 and now; fell between f05n100's and
   now's.

Land line (the second and last batch for this mechanism): an arm at 50% or
under at 1:00 with soldiers fell 0.8-1.25x now's, maps lost within two, and
the slime at 2:00 0.8x or more on paired maps; else the dead-ends line and
a card for Scott with what each costs.

Scored 09:5xZ (Arms run 48749933406; now from batch 1; any slime at 1:00;
soldiers fell; maps lost / won): f05n100 86/201 (43%), fell 41 (0.33x),
0 / 6; f05n200 100/201 (50%), fell 32 (0.26x), 2 / 3; f15n100 93/201
(46%), fell 51 (0.41x), 0 / 5. By step, fell now / f05n100: 33 / 1,
21 / 24, 52 / 2, 17 / 14.

1. f05n100 45% or under: right (43%); fell 0.5-0.9x: WRONG (0.33x).
2. f05n200 50% or under: right (50%); fell 0.7-1.1x: WRONG (0.26x).
3. f15n100 between on both: right.

Land line: not met. Full pace near the squad brought back planet 2's
bites only. On planet 1 seed 1 the first wave fires at the same second with
the same size (161 s, 5,838 walkers against 5,750) and kills nobody where
today's killed 14: the cause is not found (lunging and marching walkers
keep the tube step). The slow front gets its dead-ends line; the spread's
next try is a smaller start.

## 2026-12-11 09:5xZ: the slime reaching every crystal at once, batch 3 (lab)

Lab `LAB_START` F (league games): the slime lands with F of its walkers,
its blob about F^0.5 as wide, with the full start's density (so the food
springs and every walker-count threshold stay as today's). Pilot, planet 3
seed 1 with the bot, 70 s: crystals with any slime at 1:00, 7 of 17 at
F 0.3 against 9; the slime stayed about 10k walkers against 27k. Arms, same
16 maps (now from batch 1): s4 (F 0.4), s4f (F 0.4 with f05n100), fk25
(f05n100 with `spring_auto` 2.5 against 1.5: more food a crystal, so the
slower slime is bigger).

1. s4: any slime at 1:00 40-50%; soldiers fell 0.5-0.9x now's; the slime
   at 2:00 0.6-0.9x on paired maps.
2. s4f: 30-40% at 1:00; fell under s4's.
3. fk25: spread as f05n100's (43%) within 5 points; fell 0.5-1.0x.

Land line: an arm at 50% or under at 1:00 with fell 0.8-1.25x, maps lost
within two, and the slime at 2:00 0.8x or more on paired maps.

Scored 10:5xZ (Arms run 48758157491; now from batch 1; any slime at 1:00;
soldiers fell; maps lost / won; the slime at 2:00 summed over paired maps
against now's): s4 84/201 (42%), fell 28 (0.23x), 0 / 6, slime at 2:00
0.50x (1 of 14 maps at 0.8x or more); s4f 43/201 (21%), fell 25, 0 / 9,
0.31x; fk25 95/201 (47%), fell 83 (0.67x), 1 / 6, 0.96x (11 of 15 maps
at 0.8x or more). By step, fell now / fk25: 33 / 7, 21 / 23, 52 / 31,
17 / 22.

1. s4 40-50%: right (42%); fell 0.5-0.9x: WRONG (0.23x); slime at 2:00
   0.6-0.9x: WRONG (0.50x). A smaller start stays small: it holds fewer
   crystals, so it eats less, and it never catches up in 5 minutes.
2. s4f 30-40%: WRONG (21%, slower than predicted); fell under s4's: right
   (25 against 28).
3. fk25 within 5 points of 43%: right (47%); fell 0.5-1.0x: right (0.67x).

Land line: not met (fk25 is closest: spread and size pass, fell 0.67x).
Why the slower slime kills less with the same size and the same waves: a
lunging walker bites by the food it carries (`lunge_bite` x its energy,
engine.wgsl's touch), and a slime on fewer crystals carries less. More
food (fk25) doubled f05n100's kills (41 to 83). The smaller start gets its
dead-ends line (after one batch: it is a different slime, half the size
at 2:00, not a slower one).

## 2026-12-11 10:5xZ: the slime reaching every crystal at once, batch 4 (lab)

The slow front with more food (fk25's keys) and a harder fuel bite, so the
slime that holds fewer crystals early bites as hard as today's. Run by hand
on the branch (the PR conflicts with main), with now again. Planet 2's
slow front is now scaled to the Sprawler's step 1.5 (its tier key; batches
1-3 cut its tube step to 1.0). Same 16 maps. Arms: b6
(f05n100, `spring_auto` 2.5, `lunge_bite` 6 against 4), b8 (the same, bite
8), k35 (f05n100, `spring_auto` 3.5, bite 4).

1. b6: any slime at 1:00 within 5 points of fk25's 47%; soldiers fell
   0.8-1.1x now's.
2. b8: spread as b6's within 5 points; fell 1.0-1.4x.
3. k35: 48-56% at 1:00; fell 0.75-1.05x.

Land line (this mechanism's last batch, then a card): an arm at 50% or
under at 1:00 with fell 0.8-1.25x, maps lost within two, and the slime at
2:00 0.8x or more on paired maps.

Scored 11:4xZ (Arms run 48768022701, dispatched on the branch; now again
in the batch: 108/201 at 1:00, fell 128, 1 / 5; any slime at 1:00 of the
crystals on maps still running; fell; maps lost / won; the slime at 2:00
summed over paired maps): b6 95/187 (51%), fell 142 (1.11x), 4 / 6, 0.96x;
b8 91/180 (51%), fell 153 (1.20x), 5 / 4, 0.96x; k35 93/201 (46%), fell
102 (0.80x, 0.797), 3 / 4, 1.04x. At 0:10: now 109, b6 and b8 71, k35 63.
By planet, fell (lost) now / b6 / b8 / k35: planet 1 33 (0) / 34 (1) /
32 (1) / 21 (1); planet 2 21 (0) / 60 (3) / 67 (4) / 50 (2); planet 3
49 (1) / 31 (0) / 31 (0) / 18 (0); planet 4 25 (0) / 17 (0) / 23 (0) /
13 (0). Planet 2 with bite 6 or 8 wiped the squad at 0:52-1:05 on seeds 1
and 3.

1. b6 spread within 5 points of 47%: right (51%); fell 0.8-1.1x: WRONG
   (1.11x, and 4 maps lost against 1).
2. b8 within 5 points of b6: right; fell 1.0-1.4x: right (1.20x).
3. k35 48-56%: WRONG (46%); fell 0.75-1.05x: right (0.80x).

Land line: not met. b6 and b8 lose 3-4 more maps than now, two of them
inside 1:05 on planet 2 (the Sprawler's slow front back at its own pace
1.5, with more food and the harder bite). k35 sits at the line overall
(0.797x) but by planet it is planet 2 2.4x deadlier and planet 3 0.37x: the
bite does nothing on planet 3 (b6 and b8 play the same games there), whose
kills are the amber's strikers. The slow front moves each planet's fights
differently; landing it is a tuning pass per planet. Card to Scott.

## 2026-12-11 11:5xZ: the slime reaching every crystal at once, batch 5 (lab)

The slow front tuned per planet, as tier keys would carry it, on main
merged in (the Trunk's amber spread, #1310). 8 seeds a planet (1, 2, 3,
1796057728, 4, 5, 6, 1796057729) x 300 s; now again. The slow front is
fresh step 0.05 with full pace within 100 cells of a soldier; planet 2's
is scaled to the Sprawler's step 1.5.

- t1: planet 1 food 2.5 bite 6 (batch 4's b6 there: 34 against 33);
  planet 2 today's food and bite; planet 3 food 2.5 (fk25 there: 31
  against 52); planet 4 food 2.5 bite 8 (b8 there: 23 against 25).
- t2: planet 1 food 2.5 bite 5; planet 2 food 2.0; planet 3 the slower
  front at 0.15 with food 2.5; planet 4 food 2.5 bite 6.

1. now: planet 3 loses more soldiers than batch 4's now (the amber spread
   ran 1.15x in its lab).
2. t1, soldiers fell against now by planet: 1 0.8-1.25x; 2 0.6-1.2x with
   maps lost within one; 3 0.5-0.9x; 4 0.8-1.25x. Any slime at 1:00
   45-50% overall, at 0:10 under 36%.
3. t2: 1 0.7-1.1x; 2 0.9-1.6x; 3 0.6-1.0x; 4 0.7-1.1x.

Land line: for each planet a row (t1 or t2, as each tier carries its own
keys) with soldiers fell 0.75-1.33x now's on its 8 maps and maps lost
within one of now's; with those rows, any slime at 1:00 50% or under and at
0:10 40% or under overall, and the slime at 2:00 0.8x or more on paired
maps. A planet with no row in band keeps today's pace.

Scored 12:4xZ (Arms run 48775498696; t2 lost 3 games to the shards' time
budget: 7 maps on planet 3, 6 on planet 4; any slime of 396 crystals at
0:10 / 1:00; soldiers fell (maps lost) by planet 1-4; the slime at 2:00
against now's on paired maps):

| arm | 0:10 | 1:00 | planet 1 | planet 2 | planet 3 | planet 4 | slime 2:00 |
|---|---|---|---|---|---|---|---|
| now | 205 (52%) | 202 (51%) | 33 (0) | 48 (1) | 73 (2) | 50 (0) | 1 |
| t1 | 129 (33%) | 167 (42%) | 54 (1) | 76 (4) | 37 (0) | 26 (0) | 0.90 / 0.61 / 0.95 / 0.96 |
| t2 | 117 (33%) | 154 (43%) | 36 (1) | 61 (3) | 10 (0) | 26 (0) | 0.90 / 0.98 / 0.97 / 0.96 |

Planet 1 at 0:10 / 1:00: now 46 / 48 of 78, t2 25 / 42. The software
GPU's step time a game second: 1.03x now's (a rough sign, not a timing).

1. now's planet 3 above batch 4's: right (73 on 8 maps against 49 on 4;
   per map 9.1 against 12.3: the four added seeds are milder).
2. t1: planet 1 0.8-1.25x WRONG (1.64x); 2 0.6-1.2x WRONG (1.58x, 4 lost);
   3 0.5-0.9x right (0.51x); 4 0.8-1.25x WRONG (0.52x). Spread 45-50% at
   1:00 WRONG (42%); under 36% at 0:10 right (33%).
3. t2: 1 0.7-1.1x right (1.09x); 2 0.9-1.6x right (1.27x); 3 0.6-1.0x
   WRONG (0.16x per map); 4 0.7-1.1x WRONG (0.69x per map).

Land line, per planet: planet 1 lands with t2's keys (fell 1.09x, maps
lost 1 against 0, the slime at 2:00 0.90x, crystals with slime at 0:10
32% against 59%). Planet 2 has no row in band (t2 1.27x but 3 maps lost
against 1: the Sprawler's slow front at its own pace is deadlier even on
today's food, t1); planets 3 and 4 have none (0.16-0.69x). They keep
today's pace until a row is in band.

## 2026-12-11 14:1xZ: the slime reaching every crystal at once, batch 6 (lab)

Planets 2-4 (planet 1 landed with #1319), on main. 8 seeds a planet x
300 s; now again. Arms (each planet its own keys, as tier keys would carry
them; the slow front is fresh step 0.05 with full pace within 100 cells of
a soldier unless named):

- a: planet 2 the slow front with the Sprawler's tube at 1.0 (its step 1.5
  overridden, as batches 1-3 ran it) and food 2.5 (fk25 there: 23 lost
  against 21 on 4 maps); planet 3 food 2.5 and the call reaching further
  (`call_keep` 0.8 against 0.6); planet 4 food 3.5.
- b: planet 2 a gentler fresh step at the Sprawler's own pace (0.3 of 1.5,
  today's food); planet 3 the 0.15 front, food 2.5, `call_keep` 0.8;
  planet 4 food 2.5 and faster surges (`surge_haste` 4 against 3).

1. a: planet 2 fell 0.8-1.3x with maps lost within one; planet 3 0.6-1.0x;
   planet 4 0.6-0.9x.
2. b: planet 2 1.0-1.5x; planet 3 0.4-0.8x; planet 4 0.7-1.1x.

Land line, per planet as batch 5's: a row with fell 0.75-1.33x now's and
maps lost within one, any slime at 0:10 under now's, the slime at 2:00
0.8x or more on paired maps. A planet with no row in band keeps today's
pace, and the slow front's tuning there ends with this batch.

Scored 15:0xZ (Arms run 48799533222; soldiers fell (maps lost); any slime
at 0:10 of the planet's crystals; the slime at 2:00 against now's on paired
maps):

| planet | now | a | b |
|---|---|---|---|
| 2 (92 crystals) | 48 (1), 29 | 54 (2), 12, 1.32x | 78 (3), 19, 0.76x |
| 3 (110) | 89 (3), 64 | 30 (0), 46, 0.95x | 24 (0), 49, 0.92x |
| 4 (116) | 32 (0), 66 | 31 (0), 40, 1.06x | 23 (0), 44, 0.97x |

The software GPU's step time 1.01-1.02x now's.

1. a: planet 2 0.8-1.3x within one map: right (1.13x, 2 lost against 1);
   planet 3 0.6-1.0x WRONG (0.34x); planet 4 0.6-0.9x WRONG (0.97x, more).
2. b: planet 2 1.0-1.5x WRONG (1.63x); planet 3 0.4-0.8x WRONG (0.27x);
   planet 4 0.7-1.1x right (0.72x, though under the land band's 0.75).

Land line: planet 2 lands with a's keys (the Sprawler's tube at 1.0 with
fresh step 0.05, food 2.5: 1.13x, maps lost 2 against 1, 0:10 12 against
29, slime at 2:00 1.32x); planet 4 is in band with a's keys (food 3.5:
0.97x, no maps lost, 0:10 40 against 66, 1.06x). Planet 3 has no row in band in
three batches (0.16-0.51x: the slow front starves the Trunk's springs, its
kills) and keeps today's pace; its tuning ends here.

Found at the port (15:2xZ): "planet" N in these batches is the run's step
N, which plays the slime nearest the run's curve there (`curve_depth`):
steps 3 and 4 are both the Trunk (the ARMS rows say `tier=trunk`), and the
Swarmer comes at step 5. Every "planet 4" above (batches 1-6) is the
Trunk's second step, not the Swarmer. Tier keys cover both of the Trunk's
steps, and step 3 has no row in band, so the Trunk keeps today's pace;
planet 2 lands (`SPRAWLER_KEYS`, a's keys). The Swarmer was not tried.

## 2026-12-11 17:4xZ: the Swarmer's front, batch 1 (lab)

Roadmap phase 3, the fourth slime (lane backlog item 3). The Swarmer plays
the run's steps 5 and 6. Its card: "Its surges charge you from far off.
Cut it to a quarter and all of it comes." The roadmap's line for its
front: "the call carries far, so holders fire from far off". Today it has
no front: raids on a timer (they took 2-4 pumps a game), surges and
cut-off pieces that charge from 25 cells past the guns, and the last stand.

Local look (main a94400ba4, step 5, seeds 1-2, the run bot without the
opening look-ahead, 300 s): 2 and 1 soldiers fell, the squad grew to 22-24,
both maps open at 5:00, the slime 54-61k. The Drifter's front as it is
(`set=front=60`, seed 1): one wave of 5.5-6.6k walkers at 2:43, a thin
pink jet from the far side of the map that the squad shot down; nobody
fell; with the hold 35 cells out and the charge at x6, the same.

Arms, step 5 x 8 seeds (1, 2, 3, 1796057728, 4, 5, 6, 1796057729) x
300 s, the plan without its look-ahead on every arm: now; f60 (the
Drifter's front as it is); f30h6 (`front` 30, `lunge_haste` 6: fills
twice as fast and charges faster); f30h6q6 (and `muster_q` 0.6: more
cells ripe, bigger waves).

1. now: soldiers fell 5-20 over the 8 maps, maps lost 0-1.
2. f60: 1-2 waves a map from 2:30, fell at most now's (the raids stop
   taking pumps, so the squad is richer).
3. f30h6: 2-4 waves a map from 1:15, fell 1-2x now's, maps lost within one.
4. f30h6q6: waves 1.5x f30h6's size, fell 2-4x now's, a map lost more.

Land line, the brief's two-sided band: waves on 6 or more maps, the first
at 0:45 or later; soldiers fell 0.75-1.5x now's, or within 8 of it if
that is wider; maps lost within one of now's; the slime at 2:00 0.8x
now's or more on paired maps. No arm in band: batch 2 changes one dial
toward the band.

Scored 18:2xZ (Arms run 48838994179; `research/slime-model/swarm_read.py`):

| arm | soldiers fell (paired more/fewer/tie) | maps lost | waves (maps) | first wave | median wave | pumps lost | slime 2:00 |
|---|---|---|---|---|---|---|---|
| now | 25 | 0 | 0 (23 raids) | - | - | 10 | 1 |
| f60 | 20 (3/2/3) | 0 | 17 (8) | 1:03, then 2:31-2:49 | 3,871 | 17 | 1.00x |
| f30h6 | 110 (7/1/0) | 5 | 22 (7) | 0:47-1:15 | 4,243 | 8 | 1.01x |
| f30h6q6 | 106 (6/0/2) | 6 | 21 (8) | 0:35-1:35 | 241 | 13 | 1.18x |

No map won by 5:00 on any arm.

1. now 5-20 fell: WRONG (25); maps lost 0-1 right.
2. f60: right (about 2 waves a map from 2:30; fell 0.8x now's).
3. f30h6: waves right (about 3 a map from 0:47-1:15); fell 1-2x WRONG
   (4.4x), maps lost within one WRONG (5).
4. f30h6q6: WRONG on all three (median wave 241: many small waves, not
   bigger ones; fell 4.2x; 6 maps lost).

Land line: f60 is in band (waves on 8 maps, the first at 1:03; fell 0.80x,
paired 3 more, 2 fewer, 3 ties; maps lost 0 against 0; the slime at 2:00
1.00x). The faster fill is far out of it: a wave every minute from about
1:15 wipes squads that the raid timer leaves alone.


## 2026-12-11 18:3xZ: the Swarmer's front, batch 2 (lab)

The Swarmer's tier keys cover steps 5 and 6, so f60 needs step 6 too. And
f60 is the Drifter's front as it is; the Swarmer's own line is "holders
fire from far off". f60far holds 35 cells past the squad's sight, not 10
(`hold_margin`), and charges at x6, not x4 (`lunge_haste`). Arms: step 5
f60far (now and f60 not rerun: GitHub's games repeat batch to batch);
step 6 now, f60, f60far; 8 seeds each, as batch 1.

1. Step 6 now: soldiers fell 20-40, maps lost 0-1.
2. Step 6 f60: fell 0.7-1.1x now's, waves on 6 or more maps.
3. f60far: fell 0.8-1.3x f60's on both steps (a longer run under fire,
   but faster), first waves within 10 s of f60's.

Land line, each step as batch 1's. f60far lands if in band on both steps
and its run-up reads on film; else f60 if in band on step 6; else a card.

Scored 19:2xZ (Arms run 48846598758, with batch 1's step 5 now and f60):

| step | arm | soldiers fell (paired more/fewer/tie) | maps lost | waves (maps) | first wave | median wave | slime 2:00 |
|---|---|---|---|---|---|---|---|
| 5 | now | 25 | 0 | 0 (23 raids) | - | - | 1 |
| 5 | f60 | 20 (3/2/3) | 0 | 17 (8) | 1:03, 2:31-2:49 | 3,871 | 1.00x |
| 5 | f60far | 61 (4/2/2) | 1 | 16 (8) | 1:03, 2:31-2:49 | 3,105 | 1.00x |
| 6 | now | 15 | 0 | 0 (24 raids) | - | - | 1 |
| 6 | f60 | 21 (3/2/3) | 0 | 17 (8) | 1:46, 2:37-2:45 | 3,807 | 0.99x |
| 6 | f60far | 70 (6/1/1) | 1 | 11 (8) | 1:10, 2:36-2:45 | 5,374 | 1.00x |

1. Step 6 now 20-40 fell: WRONG (15); maps lost 0-1 right.
2. Step 6 f60 0.7-1.1x: WRONG (1.4x, though within 8 of now's); waves on
   6 or more maps right (8).
3. f60far 0.8-1.3x f60's: WRONG (3.0x on step 5, 3.3x on step 6): the far
   charge at x6 lands whole where the x4 one is shot thin. First waves
   within 10 s of f60's: right.

Land line: f60 is in band on both steps (step 5 0.80x, step 6 1.40x and
within 8; no map lost; the slime at 2:00 1.00x and 0.99x) and lands as the
Swarmer's `Rules::front` 60. f60far is out (2.4x and 4.7x now's, a map lost
on each step): a gentler far charge (x4 from far, or x6 from near) is a
later lab's question, not this landing.

## Planets end on a peak: the cornered slime gathers faster (12-11)

Lane backlog item 4 (the roadmap's "planets end on a peak"): today a won
planet ends in a clean-up. Arms batch 6 (step 2, `now`): 0 waves after the
slime fell under a quarter of its peak on 6 won maps, 3 soldiers fell
after it; sweep games: 0 fell after the quarter on 7 of 11 won maps. Local
LABPEAK lines (step 2 seeds 3 and 6): in the tail nearly all the slime is
fed and held at the birth line (ready 775 of 817 at 2:10), and 70-300
walkers hold at the ring, but too few in one place pass the go line
(`mass_go` 1), so 0-76 lunge.

The lab key (`Rules::front_corner`, LAB ONLY): the share left is
max(mass / peak, 1 - killed / peak), so only what the squad cut away
counts (the owner, 12-11 20:12Z: the slime must not kill itself by
starving, nor throw itself at a squad that is not attacking it). The
front's tau x max(0.1, share^k); `front_corner_mass` k2: the go line x
max(0.2, share^k2).

Batch 1 (Arms on the lab PR): steps 1-3 x seeds 1-6, 1796057728/9 x 600 s.
Arms: `now`; `c1` (k 1, k2 1); `c2` (k 2, k2 2); `c2t` (k 2, go line as is).

Predictions, written before the batch:
1. `now`: waves after the quarter on at most 2 of the maps that reach it
   on each step; soldiers fell after it 0 on most.
2. `c2`: waves after the quarter on at least half the maps that reach it;
   soldiers fell after the quarter at least 1 on half of them; all fell
   1.0-1.5x now's; slime starved by the game's end within 1.25x now's.
3. `c1` fells more than `c2` before the quarter (it moves the whole game:
   at share 0.8 the go line is 0.8 and the tau 0.8x).
4. `c2t` (tau only) changes little: the tail's limit is the go line, not
   the muster's fill.

Land line (per step, paired seeds): waves after the quarter on at least
half the maps reaching it; soldiers fell after it at least 1 on at least
half of them; all fell 0.75-1.5x now's (or within 8); maps lost within 1;
slime starved by the end within 1.25x now's (or within 100); the tail
(quarter to win) median not over now's + 30 s. Idle control (local,
`look` with `hand=idle`, steps 1-2 seeds 1-2, 300 s): mass and starved
within 5% of now's.

Scored 21:3xZ (Arms run 48867727785, all 96 games; reader
`/home/claude/work/peakarms/peak_read.py`, PEAK lines every 5 s):

| step | arm | soldiers fell (paired more/fewer) | maps won/lost | maps reaching a quarter: waves after on / fell after on | tail median | starved by the end |
|---|---|---|---|---|---|---|
| 1 | now | 49 | 7/1 | 7: 1 / 1 | 45 s | 4,317 |
| 1 | c1 | 181 (8/0) | 1/3 | 5: 4 / 4 | 164 s | 3,648 |
| 1 | c2 | 177 (8/0) | 2/4 | 5: 3 / 5 | 150 s | 4,029 |
| 1 | c2t | 172 (8/0) | 2/4 | 6: 3 / 5 | 43 s | 3,417 |
| 2 | now | 86 | 4/3 | 4: 1 / 3 | 42 s | 8,595 |
| 2 | c1 | 84 (3/4) | 4/3 | 4: 0 / 3 | 33 s | 3,785 |
| 2 | c2 | 109 (7/1) | 3/4 | 4: 1 / 4 | 57 s | 4,006 |
| 2 | c2t | 55 (1/3) | 4/4 | 5: 2 / 4 | 39 s | 3,765 |
| 3 | now | 100 | 5/2 | 6: 3 / 4 | 86 s | 39,730 |
| 3 | c1 | 57 (1/6) | 6/1 | 7: 2 / 5 | 150 s | 44,518 |
| 3 | c2 | 66 (2/5) | 6/1 | 7: 2 / 4 | 94 s | 38,333 |
| 3 | c2t | 90 (5/3) | 5/2 | 6: 1 / 3 | 161 s | 39,722 |

1. `now` waves after the quarter on at most 2 maps: right on steps 1-2,
   WRONG on step 3 (3, the Trunk's amber springs); fell after it 0 on
   most: right on step 1 only.
2. `c2`: waves after on half: right on step 1 only; fell after on half:
   right; all fell 1.0-1.5x: WRONG (3.6x, 1.27x, 0.66x); starved: right.
3. `c1` fells more than `c2` before the quarter: WRONG on steps 2-3.
4. `c2t` changes little: WRONG (3.5x on step 1).

Nothing lands: step 1 is out on every arm (3-4 maps lost of 8 against 1,
fell 3.5x). Why: the share moves the whole game, not the end. On step 1
the squad's kills pass the slime's peak by about 3:00 (it regrows), so
the kill guard stops holding and the share is the mass's: 0.9 at 2:30,
0.6-0.75 by 3:30-5:00; tau x0.8 down to x0.4 then, and the fells in
minutes 3-6 went from 28 to 98-119. Waves shot down shrink the slime,
which quickens the next: a loop. The idle check (local, planets 1-2) was
the same as today's, as built.

## Planets end on a peak, batch 2 (12-11)

Lab key `front_corner_onset`: the share counts only under the onset
(share / onset, at most 1), so nothing changes until the squad has cut
the slime under it. Arms: `now`; `o40` (k 2, go line k2 2, onset 0.4);
`o25` (the same, onset 0.25); `o40t` (k 2, go line as is, onset 0.4).
Steps 1-3 x the same 8 seeds x 600 s.

Predictions, written before the batch:
1. `o25`: step 1 fell 0.75-1.5x now's and maps lost within 1; waves after
   the quarter on half the maps reaching it on step 1, fewer on step 2
   (its tails are about 40 s).
2. `o40` fells more than `o25` on step 1 but under 2x now's.
3. `o40t` has fewer maps with waves after the quarter than `o40` on steps
   1-2 (the go line is the tail's limit).
4. Starved by the end within 1.25x now's on every arm and step.

Land line: as batch 1's. Second and last batch on this mechanism (the
lane's research rule): if no arm passes, a dead-ends line and the card.

Scored 22:2xZ (Arms run 48879192784, all 96 games; reader `peak_read.py`):

| step | arm | soldiers fell (paired more/fewer) | maps won/lost | maps reaching a quarter: waves after on / fell after on | tail median | starved by the end |
|---|---|---|---|---|---|---|
| 1 | now | 49 | 7/1 | 7: 1 / 1 | 45 s | 4,317 |
| 1 | o25 | 55 (3/0) | 6/1 (1 open at 10:00) | 7: 7 / 3 | 52 s | 4,370 |
| 1 | o40 | 85 (4/0) | 6/2 | 7: 6 / 4 | 39 s | 4,131 |
| 1 | o40t | 82 (2/0) | 6/2 | 7: 3 / 2 | 55 s | 4,198 |
| 2 | now | 86 | 4/3 | 4: 1 / 3 | 42 s | 8,595 |
| 2 | o25 | 91 (3/0) | 4/3 | 4: 1 / 4 | 47 s | 8,736 |
| 2 | o40 | 105 (4/0) | 3/4 | 4: 1 / 4 | 64 s | 8,646 |
| 2 | o40t | 90 (2/1) | 4/3 | 4: 1 / 3 | 41 s | 8,691 |
| 3 | now | 76 | 6/1 | 7: 3 / 5 | 75 s | 35,472 |
| 3 | o25 | 74 (3/3) | 4/2 | 6: 2 / 4 | 81 s | 40,417 |
| 3 | o40 | 59 (3/3) | 6/2 | 6: 1 / 4 | 112 s | 38,512 |
| 3 | o40t | 102 (4/1) | 6/2 | 6: 2 / 4 | 134 s | 39,328 |

1. `o25` step 1 fell 0.75-1.5x (1.12x) and lost within 1: RIGHT; waves
   after the quarter on half the maps on step 1 (7 of 7), fewer on step 2
   (1 of 4): RIGHT.
2. `o40` fells more than `o25` on step 1 but under 2x now's (1.73x): RIGHT.
3. `o40t` fewer maps with waves after than `o40` on steps 1-2: step 1
   right (3 of 7 against 6 of 7), step 2 equal (1 each): HALF.
4. Starved within 1.25x now's: RIGHT on every full arm (step 3 `o25`
   1.14x).

Land line: no arm passes every step. `o25` passes step 1 on all but one
count (soldiers fell after the quarter on 3 of 7 maps, the line asked 4)
and fails waves-after on steps 2 (1 of 4) and 3 (2 of 6), where `now`
has as many: the Sprawler's last stretch lasts about 45 s and the Trunk's
amber springs already fight there. `o40` is out on step 1 (1.73x fell).
`now`'s step 3 differs from batch 1 (fell 76 against 100): the Trunk
games repeat on GitHub no better than on lavapipe. Second batch on the
mechanism: card to the owner 22:3xZ (land `o25` on planets 1-4, rec.;
drop it with a dead-ends line; planet 1 only). Port draft #1329.
