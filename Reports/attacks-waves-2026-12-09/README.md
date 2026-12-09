# Slime attacks from its own rules: four lab rounds against the raid timer

2026-12-09, the thread "Find what makes slime fights fun". Scott 12-08
22:02Z: "finish this. If it doesn't work move onto attaks." The plan is the
doc [Slime attacks from the simulation](https://claude.ai/artifact/4tGq1Uojskb2bvR5oN3FTt)
(stage 2: waves from the slime's own state in place of the raid clock;
his 12-04 ruling: new slime behaviour from fields and local rules, no
clocks or computer-picked targets). Lab branch only, never merged
(`claude/attacks-lab-17967746842437`, draft PR #1244); the code is
[lab.patch](lab.patch) (all four rounds, on main at 3ae7433).
Predictions were logged before every run in
`research/slime-model/predictions.md` (2026-12-09 sections) and are scored
there. Nothing in the game changed.

**Round 4 (added the same night): the fuel bite makes the front hurt.**
Round 3's massed front with each lunging walker biting by the food it
carries killed soldiers on three of four planet 1 maps where the raids
killed on one, at 3.8x to 10x their bites, but it fails the pre-registered
line on the slime's size (58-62% of the raid timer's at 10:00, line 75%)
and its waves still come on the muster's ~150 s clock. Below, after round 3.

**Verdict on rounds 1-3: no round passed; raids and the surge stay.** The slime's own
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

## Round 4: the front bites by its fuel

Round 3's flat-muster front (tau 60, Q 0.9, Q2 0.6, mass at the ring, lunge
x4) with each lunging walker touching as 1 + round(`lunge_bite` x its
energy), through the lumps' bite passes, as a lump member's bite. Pilots
f4 and f9 (4 s lunges, planet 1 seed 1796057740, 300 s) bit 443 and 553 hp
by 5:00 and killed 0 and 2: the 4 s lunge ran out 5-10 cells short of the
squad (lunging 2,852-3,018 at 3:01-3:03, 150 at 3:05). So the batch's
lunges last up to 10 s (`lunge_secs=10`; the fuel, 0.05 a second down to
0.3, ends most). 24 games (run 48210795040), planet 1 seeds 1796057740-43
(each map 40 / 41 / 42 / 43; median in brackets):

| Arm | First lunge | Lunges by 10:00, gaps | Bite hp | Bitten dead | Slime at 10:00 (share of ctl) |
|---|---|---|---|---|---|
| ctl (raids) | raids from 1:03-4:44 | 5-6 raids | 443 / 85 / 133 / 567 (288) | 0 / 0 / 0 / 7 | 8,952 / 16,047 / 12,053 / 12,983 (12,518) |
| f4L: bite 4 | 2:43-3:00 | 3, 145-167 s | 1,247 / 750 / 931 / 1,377 (1,089, 3.8x) | 5 / 0 / 2 / 10 | 7,135 / 10,482 / 7,053 / 7,381 (7,258, 58%) |
| f9L: bite 9 | 2:43-3:00 | 3, 145-169 s | 2,041 / 1,252 / 1,485 / 2,041 (1,763, 6.1x) | 12 / 0 / 6 / 13 | 7,067 / 10,426 / 7,022 / 7,348 (7,208, 58%) |
| f9Lh6: bite 9, x6 | 2:43-3:00 | 2-3, 146-154 s | 2,783 / 3,313 / 3,176 / 2,716 (2,980, 10x) | 16 / 40 / 39 / 36 | 7,045 / 9,107 / 7,142 / 8,394 (7,768, 62%) |

Soldiers at 10:00, ctl 55 / 52 / 50 / 33, f4L 50 / 52 / 48 / 30. Planet 2
(seeds 40-41): no arm lunged (the Sprawler had no fed walker it could not
feed), so every arm played as ctl without raids: seed 40 won, seed 41
wiped at 4:27-4:33 as ctl. The "hurts" rule (bites at least 2x ctl's,
deaths on 2 of 4 maps, slime at least 75% of ctl's, wipes no more than
ctl's) passes on bites and deaths for all three and on wipes for f4L and
f9L, and fails on the slime's share for all three: the 10 s lunges spend
about 4,000 walkers a game whatever the bite (the three arms end within
700 of each other), where round 3's 4 s lunges kept 91%. The cadence is
still the muster's fill (145-169 s), not shortening late.

Read: the bite was what was missing. 30-55 rifles cut a front down, but a
front whose every walker bites as 3-5 (energy 0.5-1 at bite 4) still
reaches and kills. f4L is the gentlest arm that kills on most maps; f9Lh6
is a wipe machine. The slime's lower size at 10:00 is the price of a wave
that commits: it is also what a beaten wave should cost it.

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
  Done as round 4 (above): it hurts. Open after it: gaps that shorten late
  (a rising driver), and the slime's size cost of 10 s lunges.

Dead ends: [Reports/dead-ends.md](../dead-ends.md), the three 2026-12-09
entries.
