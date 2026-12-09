# Slime attacks from its own rules: three lab rounds against the raid timer

2026-12-09, the thread "Find what makes slime fights fun". Scott 12-08
22:02Z: "finish this. If it doesn't work move onto attaks." The plan is the
doc [Slime attacks from the simulation](https://claude.ai/artifact/4tGq1Uojskb2bvR5oN3FTt)
(stage 2: waves from the slime's own state in place of the raid clock;
his 12-04 ruling: new slime behaviour from fields and local rules, no
clocks or computer-picked targets). Lab branch only, never merged
(`claude/attacks-lab-17967746842437`, draft PR #1244); the code is
[lab.patch](lab.patch) on top of the budding allowance (56ad782).
Predictions were logged before every run in
`research/slime-model/predictions.md` (2026-12-09 sections) and are scored
there. Nothing in the game changed.

**Verdict: no round passed; raids and the surge stay.** The slime's own
rules can now launch a wave that arrives as one mass (round 3), but no
version came faster as the planet went on, and none hurt the squad more
than today's raids: at today's bite (2 hp a walker a second, 70 hp
soldiers) 30-55 rifles cut a 3,000-5,000 front down before it touches them.
That repeats the origin's finding of 11-22 (`wiki/world/run.md`, The
origin: "planet 1 lost no soldier whatever was tried ... because 44 guns
cut a lunge down before it touches them").

## The setup

Every game: the greedy bot, 10 game minutes, raids off in the wave arms
(`set=raid_every=0`), against `ctl` (today's raids). Lavapipe on GitHub
(`.github/workflows/muster.yml` on the lab branch, 16 shards). Planet 1 on
run seeds 1796057740-43, planet 2 on 40-41. Planets 3 and 4 (batch 1) are
void: `run=SEED:3` lands the planet 1 squad (4 soldiers) on 30,000-38,000
walkers and every arm was wiped at 0:13-0:22. A wave is 300 or more walkers
marching (rounds 1-2) or lunging (round 3). Readers: [batch_read.py](../../research/slime-model/attacks/batch_read.py)
on `raw/batchN.txt.gz` (the shards' tagged lines: the per-second muster
line every 5 s and while anything marches, raid lines, the game's end line).

## Round 1: waves from full slime (muster)

A walker that is fed but cannot bud lays muster on its cell (`muster=TAU`,
a field that spreads and fades); where it passes `muster_q` the walkers
there march for the nearest unit (`muster_haste` 2), and a call relayed
through the patch (`muster_q2`) sends the whole patch at once.

| Arm (planet 1, seeds 40 / 41) | First | By 10:00 | Gaps | Slime at 10:00 | Soldiers lost to waves |
|---|---|---|---|---|---|
| ctl (raids) | 3:21 / 1:03 | 5 / 6 | 55-175 s | 8,952 / 16,047 | 0 |
| tau 30, Q 0.9 | 1:19 / 1:16 | 7 / 7 | 73-83 s | 3,519 / 4,693 | 0 |
| tau 60, Q 0.9 | 2:59 / 2:42 | 3 / 3 | 148-159 s | 6,912 / 8,928 | 0 |
| tau 60, Q 0.95 | 4:22 / 3:44 | 2 / 2 | 196-217 s | 7,099 / 10,369 | 0 |

**The gap is a clock set by tau.** A planet 1 slime is full all game, so a
fired cell refills from 0 to Q in tau x ln(rho / (rho - Q)), 2.3 tau at Q
0.9 and 3.0 tau at 0.95 (with the march, 77, 150 and 200 s against 78, 150
and 205 measured). Nothing in the rule rises over a planet. The Sprawler
(planet 2) never fills, so it never sent one.

## Round 2: waves where the slime smells the squad

The muster laid by a fed walker is scaled by ln(1 + S), S summing
1 - d / `muster_d` over the soldiers, so it builds near the squad and
faster as the squad grows. With a 40-cell reach no wave came: under 1% of
the slime is ever within 40 cells of a soldier, and the full slime sits 80
to 160+ cells away (the squad clears everything inside its guns' reach).
With 160 and 240 cells (24 games, run 48200551436):

| Arm | First wave, P1 median | Waves by 10:00 | Gaps shorten (of 4) | Slime at 10:00 | Wiped (of 6) |
|---|---|---|---|---|---|
| ctl | 3:23 | 5-6 | - | 8,952-16,047 | 1 |
| reach 160, Q 0.75 | 2:08 | 1-10 | 2 | 2,000-9,200 | 1 |
| reach 160, Q 0.9 | 3:32 | 2-9 | 1 | 2,200-9,200 | 1 |
| reach 240, Q 0.75 | 0:58 | 5-13 | 2 | 1-1,700 | 2 |

Gaps became irregular (12-250 s) but did not shorten: each wave costs the
slime more than the squad's growth adds, and the squad reaches its cap
(40-55) by 4:00-5:00. No soldier was bitten to death by a wave on planet 1
in any of the 12 wave games. On film (planet 1 seed 43, 1:20-1:40) the wave
leaves the body as thin streams; of 3,360 walkers lost in 18 s only about
1,800 were shot, and the rest starved crossing open ground.

## Round 3: mass at the edge, then lunge

A fired walker walks only to a hold ring (`hold_margin` 10 cells past the
nearest unit's sight, which is its gun reach) and waits; holders fill a
mass field; where it passes `mass_go` they lunge for the nearest unit at
`lunge_haste` for `lunge_secs`, and a go call through the mass sends the
whole front. On film the front now surges at the squad as one body, and the
slime no longer starves on the way. 24 games (run 48205857104), planet 1:

| Arm | First lunge (median) | Lunges by 10:00 | Bite hp (median) | Bitten dead (4 maps) | Slime at 10:00 (median, share of ctl) |
|---|---|---|---|---|---|
| ctl (raids) | 3:23 | 5-6 raids | 288 | 7 (seed 43 only) | 12,518 |
| flat muster, lunge x4 for 4 s | 2:52 | 3-4 | 341 | 8 (seed 43 only) | 11,386 (91%) |
| the same, lunge x6 for 3 s | 2:52 | 3-4 | 418 | 9 (seed 43 only) | 10,159 (81%) |
| fired by smell (160, Q 0.9), lunge x4 | 3:34 | 2-16 | 395 | 2 (seed 43 only) | 5,757 (46%) |

The rule set before the run ("hurts": bite hp at least twice ctl's,
soldiers dead on 2 of 4 maps, the slime keeping 75% of ctl's) fails for all
three: 1.2-1.5x the bites, deaths only on the one map where today's slime
also kills, and the smell arm spends its slime in lunges every 15-35 s.
Flat muster's lunges come every 142-150 s, the tau clock again.

## What it means for the next step

- When and how a wave comes is not what makes it matter on planet 1; the
  bite and the guns are. A front that reaches 30-55 rifles deals 150-400
  hp in total. Today's CPU waves (11-20, mass 20 cells past the guns, then
  in from every point) and the cornered slime's 3x lunges (11-20) work the
  same way; the 3x lunge is the one rule that took a big army apart in his
  logs, on the Swarmer (planet 4).
- A rising driver is needed for "rare early, often later": fill saturates,
  the squad's smell plateaus at its cap, and waves shrink the slime. Only
  something that keeps growing over a planet (the slime's own losses, the
  player's pumps) can shorten the gaps without a clock.
- Re-test the massed front (round 3) with a stronger bite on a lunge, for
  example one scaled by the walker's stored energy (the doc's "lunges from
  fuel"), or on a later planet's slime, before it replaces the raid timer.

Dead ends: [Reports/dead-ends.md](../dead-ends.md), the three 2026-12-09
entries.
