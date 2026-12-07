# The three-core test (2026-12-07)

Scott picked "Test the three cores first" on 12-07 at 03:41Z (the review's
section 6). The three birth rules ran behind lab keys, with every key off by
default (`cores/lab.patch`, branch `claude/project-thread-m90ilv`, draft PR
#1230, closed unmerged). The game is unchanged.

**Result.** Only the cell cycle changes how fast the slime regrows after
kills. Births only on crystals (arm N) already happen today at carry 1. The
crystal stock (arm NC) leaves regrowth where it was. A 35 s cycle matches
kills stick on his replay. But at every cycle length tested, 20 s to 140 s,
the slime grows more slowly when left alone (8 of 8 maps, sign test p
0.008). Planet 2's Sprawler died out after a 50% cull on 2 to 4 of its 4
maps, against 0 of 4 today. The review's fear that the cycle leaks (a 50%
cut regrown in 25 s) is wrong: cuts stick too well, if anything. Kills
stick stays.

## The arms

Every arm drops the pace cap and kills stick and sets carry to 1
(`set=kills_stick=0 set=ceiling_pace=0 spring_bank=1`), the 12-07
food-only arm.

| Arm | Keys | Rule |
|---|---|---|
| N (Plan 1) | `nursery=1 set=spring_drinkers=0.8` | A parent buds only on or touching a crystal cell; the eat cap needs 80% of a crystal's cells to drink its whole flow (today 20%) |
| C (Plan 3) | `bud_cycle=140 quorum=6` | A walker divides only 140 s after its last division (a countdown in the top half of `age`), with 6 others in the 5 x 5 round it |
| NC (idea 1) | `nursery=1 stock=40` | N, with each crystal's stock (Pile word 13) drawn by its covered share at 4x the refill and refilled in 40 s; each drinker sips in proportion to the stock (5f/(1+4f) of today's flow at covered share f) |
| Splits of C | `bud_cycle=S` (20, 35, 50, 70, 140), `quorum=6` alone | which half of C does the work |
| Controls | main (kills stick); food only, carry 1 | |

**N changes nothing at carry 1.** On his 12-06 planet 1 map, left alone for
2 minutes, `nursery=1` played the same game as the food-only arm, walker for
walker. A fed walker buds at once where it ate. A walker reaches the birth
energy only by drinking on a crystal, and it can bank only one birth. With
carry 2 the key bites (24,244 against 26,326 at 1:00), so the bar works. His
answer 1 ("agreed": breed only on crystals) is already true of today's game.

## (a) His 12-06 planet 1 replay

`research/fun/replay_arms.sh` with his inputs, then `arm_read.py`
([cores/replay-p1-1206.txt](cores/replay-p1-1206.txt)). The pass line:
regrowth to 4:00 at or under 60%, and the slime at 3:00 at or under 0.6 of
its landing.

| Arm | Slime at 3:00 | At 4:00 | Regrowth | Pass |
|---|---|---|---|---|
| Kills stick (main) | 0.49 | 0.36 | 53% | yes |
| Food only, carry 1 | 0.96 | 1.01 | 101% | no |
| N | 0.76 | 0.97 | 98% | no |
| NC | 0.88 | 0.98 | 99% | no |
| C (140 s + quorum 6) | 0.26 | 0.10 | 21% | yes |
| Quorum 6 alone | 0.67 | 0.85 | 92% | no |
| Cycle 140 s alone | 0.28 | 0.13 | 26% | yes |
| Cycle 70 s + quorum 6 | 0.26 | 0.14 | 25% | yes |
| Cycle 50 s | 0.33 | 0.26 | 39% | yes |
| Cycle 35 s | 0.40 | 0.38 | 49% | yes |
| Cycle 20 s | 0.46 | 0.49 | 62% | no, just over |

The cycle does the work; the quorum does little. Why: with food only, the
slime's births are paid by what its crystals pay, and a thin slime on a
crystal drinks its whole flow (N), or most of it (NC: 5f/(1+4f) is still
0.8 at half cover). Kills do not lower that income, so the slime regrows at
the same rate whatever he kills. A cycle makes births a rate per walker: a
body that has lost half bears half as fast. That is kills stick from the
body itself, with no counted cap.

## (b) and (c) Culled by half at 5:00, left alone to 10:00

`.github/workflows/cores.yml` on GitHub runners: planets 1 (the Drifter)
and 2 (the Sprawler), run seeds 1796057740-43, a still squad that nothing
bites (`hand=still set=drain=0 set=wipe_ends=0`, the 12-01 grows-alone
rig), half the slime culled at random at 5:00 (`LARDER_CULL=300:0.5`), and
the slime and crystals held once a second (`LARDER_SECS=1`). The left-alone
reading is at 5:00, before the cull, to halve the runner time. Raw lines:
[cores/round1.txt](cores/round1.txt), [round2](cores/round2.txt),
[round3](cores/round3.txt); `cores/read_cores.py` reads them. Round 1's
planet 2 games for C, C70 and the 140 s cycle ran without the cycle: the
first cut skipped explorer slimes, and the Sprawler explores. Round 2
re-ran them after the fix.

Slime over its landing (4 maps each, low to high):

| Arm | Planet 1 at 5:00 | Planet 1 at 10:00 | Planet 2 at 5:00 | Planet 2 at 10:00 | Died out |
|---|---|---|---|---|---|
| Kills stick | 1.63-2.26 | 1.64-2.13 | 1.28-2.36 | 0.31-1.69 | 0 of 8 |
| Food only | 1.15-2.00 | 0.95-1.98 | 1.38-2.71 | 0.61-2.80 | 0 of 8 |
| NC | 1.16-1.95 | 0.86-1.86 | 0.55-2.52 | 0.07-2.56 | 0 of 8 |
| Cycle 20 s | 1.11-1.59 | 0.91-1.54 | 0.36-1.65 | 0-1.26 | 2 of 8 |
| Cycle 35 s | 1.09-1.46 | 0.86-1.37 | 0.26-1.43 | 0-0.80 | 2 of 8 |
| Cycle 50 s | 1.06-1.37 | 0.84-1.29 | 0.25-1.29 | 0-0.57 | 2 of 8 |
| Cycle 140 s | 0.96-1.26 | 0.61-0.96 | 0.25-0.87 | 0-0.01 | 4 of 8 |
| C (140 s + quorum) | 1.01-1.24 | 0.58-0.88 | 0.17-0.83 | 0-0.07 | 3 of 8 |

- **Back to 90% after the cull** (within 5 minutes): kills stick on 4 of 4
  planet 1 maps (200-230 s) and 0 of 4 on planet 2; food only on 3 and 3
  (50-290 s); every cycle arm on 0 to 2 of 8. The cull's dead are not the
  squad's kills, so kills stick lets them be reborn at its pace.
- **Alone, before the cull:** every cycle arm is smaller than food only at
  5:00 on 8 of 8 maps (sign test p 0.008 each; all six cycle arms survive
  Holm's correction over those six, 0.0078 x 6 = 0.047). On planet 1 every
  game but one is over its landing by 5:00 (the lowest, 0.96, a 140 s
  cycle).
- **Crystals held:** planet 2's still squad keeps a body parked on it, so
  every arm holds under 80% there (15-56% today). The 80% line is not a
  measure on this rig.
- **Planet 2 dies out.** The Sprawler walks off its crystals and starves
  ([sprawler-shuttle-2026-12-05](../sprawler-shuttle-2026-12-05/README.md)). Its births all
  happen on crystal cells, at most one walker a cell, and a cycle of S
  seconds lets each cell bear at most once every S seconds. After the cull
  its starving outran that on 2 of 4 maps at every length, and on seed 40
  it was already under its landing by 5:00 at every length (today's slime: 1.28).

## (d) The Cut card count, re-run

`cores/cut-count.sh` (necks.sh with `set=wipe_ends=0`) on today's main,
run seed 1, planets 1-8, idle and squad-work hands
([cores/cut-count-12-07.txt](cores/cut-count-12-07.txt)). 27 counts: a part
of 500 or more walkers behind one neck 4 dish cells wide in 11 (10 of 19
idle, 1 of 8 in squad play); the cuttable share's median 1.9% (idle 5.3%,
squad play 0.0%); the largest single part 5.5% of the slime. In 11-17 it was
under 2% in 21 of 22. Cuts matter a little more when the slime is left
alone, but not in a fight. Plan 2's cut verb still needs a held gap
(slow veins) before it is worth building, as the review said.

## What follows

- **Kills stick stays the birth rule.** It passes his replay and lets every
  slime grow back from a cull. The cell cycle is the one organic rule that
  makes kills stick, and 35 s matches it on planet 1. It cannot replace kills
  stick everywhere until the Sprawler stops starving off its crystals (its
  shuttle card, 12-05).
- **The crystal stock is for the read, not for regrowth.** NC's value is
  the glow that shows the stock and pumps sharing it. Scott answered 2 with
  "none", so a pumped crystal gives the slime nothing until it kills the
  pump.
- **Lab keys are kept as a patch** ([cores/lab.patch](cores/lab.patch)):
  `nursery`, `bud_cycle`, `quorum`, `stock`, `set=spring_drinkers`,
  `LARDER_SECS`, the Cores workflow.

## Scott's answers to the review's five choices (12-07 04:20Z)

1. Breed only on crystals: "agreed" (already true at carry 1, above).
2. A pumped crystal: "my instinct, says none but also does it even matter?
   Slime attacks my pumps so it isn't like the two are ever co-existing on
   the pumps."
3. Cut-off slime: "don't care. Cutting isn't a common thing ... if I made
   one cut the slime is still connected to a different crystal." Withering
   stays.
4. Waves or lunges: "both. Different slimes can behave different or maybe
   different behaviors based on different environmental or fight stage
   conditions."
5. About two weeks of Enemy work, stage by stage: "yes, for now".
