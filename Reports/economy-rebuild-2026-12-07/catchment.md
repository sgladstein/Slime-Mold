# Catchment crystals: a crystal that pays by the body round it (2026-12-07)

The thread "Find what makes slime fights fun". After the three-core test
([cores-test.md](cores-test.md)) Scott asked at 13:54Z whether "income from
crystals held, not walkers alive" is the right way for crystals to work ("Your
request was to rebuild the food economy from the ground up. That includes how
crystals/income should work"). At 14:09Z: "I think that idea makes sense.
Debate that idea versus adding cell cycle like mechanics as you suggested or
both?" At 15:51Z: "Once you get your numbers back. Fully update your plan and
run an adversarial review." Doc tab "Updated plan (12-07)":
https://claude.ai/artifact/3m6N4cj4kZJjJqFmqTtRpe#966ef32f-666d

**Result.** No catchment rule beats kills stick, at either carry, and nor do
a tight food budget or a crystal whose flow drops with the dread round it.
Kills stick stays the default. Every brake tied to the slime's size or food
slows a young, untouched slime as much as a hurt one; kills stick is the only
rule tested that knows a walker was killed, so it stops kills being replaced
and leaves growth alone. Carry 1 (`spring_bank` 1) starves a slime left
alone, again (as the 12-01 census found): below kills stick on 16 of 16
maps. Nothing built; lab patch kept
(`catchment/lab.patch`, draft PR #1233, closed unmerged).

## Today's economy, measured first

On Scott's 12-06 planet 1 replay (the Drifter; `LARDER_CATCH=1` print, raw
`catchment/raw/round1-*.txt`):

- A crystal pays `food_spring` (1.41e-5 a fine step) x its charge; a walker
  on a covered crystal cell takes min(eat cap 0.045, flow / covered cells).
  Upkeep is 2e-4 a fine step, a birth needs 1.0 and costs 0.2 (the parent's
  rest is split), carry 2. All 11 crystals pay 4 to 17 times the upkeep of
  the slime on them: food for about 93,000 walkers against a slime of
  16,000-17,000. At 3:40 the slime was 5,400 walkers on income for about
  44,000. **Food never limits the slime's size; the CPU pace cap, kills
  stick and room to bud do.**
- A covered crystal pays its whole flow with about a sixth of its cells
  covered, and stacked walkers earn 1.1-1.5x its flow.
- In his fights, cover and the body within 2 r of a crystal fall together:
  he clears crystals outright. The ring round the home crystal refilled by
  walking in 9 s.

## The rule and its keys (lab only)

Each crystal counts the walkers in reach: a disc of radius `catch_reach`
(2) x sqrt(count / pi) cells round its centre (15.4 cells on the home
crystal), summed in `pilesum` into the Pile's spare word `_f`.

| Key | Meaning |
|---|---|
| `catch_k=K` | on when > 0: a crystal pays at most K x upkeep x walkers in reach |
| `catch_pay=0` (digest) | the crystal's food is paid to walkers anywhere in reach, `min(K x upkeep, flow / walkers in reach)` each, in `life` |
| `catch_pay=1` (pay) | the flow `min(F, K x upkeep x B)` is drunk on the crystal's cells as today, in `eat` |
| `catch_reach=R` | the reach in crystal radii (2) |
| `catch_dread=D` | each sip x D / (D + the crystal's dread) |

Arms drop the pace cap and kills stick (`set=kills_stick=0
set=ceiling_pace=0`) unless named "stick". "b1" is carry 1 (`spring_bank=1`).

## Round 1: the first build

His 12-06 planet 1 replay, slime against landing at 1:00 / 2:00 / 3:00 /
4:00, regrowth by minute (1-2, 2-3, 3-4) and over 4 minutes (born walkers
over killed; his pass line 60% and slime at 3:00 at most 0.6):

| Arm | Size | Regrowth by minute | 4 min |
|---|---|---|---|
| kills stick (main) | 1.11 0.69 0.49 0.36 | 28% 44% 50% | 53% |
| food only, carry 2 | 1.40 1.27 1.48 1.78 | 86% 133% 136% | 130% |
| digest k 3 / 4 / 6 | 0.92 0.60 0.24 0.06 / ... 0.07 / 0.93 0.60 0.31 0.15 | k 6: 4% 44% 45% | -3% / 1% / 31% |
| pay k 4 | 0.92 0.59 0.22 0.06 | -7% 21% 35% | 14% |
| pay k 6 | 0.94 0.61 0.23 0.11 | 9% 31% 65% | 33% |
| pay k 8 | 0.98 0.60 0.34 0.26 | 13% 52% 81% | 51% |
| pay k 12 | 1.19 0.99 1.12 1.49 | 77% 122% 144% | 121% |
| pay k 8 + kills stick | 0.96 0.60 0.29 0.18 | 8% 23% 38% | 23% |

Digest mode spreads a crystal's food thin over every walker passing through
its reach (mean energy +0.002 a second), so no birth for minutes: dropped.
Left alone 2:30 on planet 1 (seed 1796057740, still squad): kills stick
1.66x landing, pay k 8 1.25x, k 6 1.11x, k 4 1.00x.

Batch (`.github/workflows/cores.yml`, planets 1-7, seeds 1796057740/41, 10
minutes with a still squad, half the slime culled at 5:00; raw
`catchment/raw/batch1.txt`, 14 games an arm): slime at 5:00 median 1.72x
landing kills stick, 1.67x k 8, 1.89x k 12 (lowest 1.03, 0.31, 0.57); at
10:00 1.71x, 2.09x, 2.19x. Back to 90% of the pre-cull size (read with
`tools/back.py`, which waits for the cull to show; the old reader's 5 s on
planets 5-7 was the cull not yet showing): kills stick median 185 s (never
on 3), k 8 130 s (never on 2), k 12 105 s (never on 1).

## The adversarial review (subagent, read against the raw files)

- **Births are limited by room, not energy**: 45-87% of the walkers in reach
  were ready to bud from 1:00 to 2:40 while births ran at 15-20 a second.
  The growth model (income -> births) behind k was wrong.
- **Carry 2 refills kills at once**: in the cull catchment lost 42-46%, kills
  stick 49%.
- Regrowth rose minute by minute under k 8 (2:00-4:00 65%, over the line).
- Catchment regrows a cull faster than kills stick on most planets (9 of 12
  decided pairs), and nothing caps it, so it outgrows kills stick by 10:00.
- The print's reach (crystal radius 17) was bigger than the shader's (15.4).

## Round 2: the diagnostic round

Logging added: per second births, starved, withered, walkers ready to bud
and free slots (`life` line). Replay (raw `catchment/raw/round2-*.txt`):

| Arm | Keys | Size 1:00-4:00 | Regrowth by minute | 4 min | Births / ready walker a s (min 1-2, 3-4) |
|---|---|---|---|---|---|
| kills stick | main | 1.11 0.69 0.49 0.36 | 28% 44% 50% | 53% | 0.011, 0.005 |
| kills stick, carry 1 | `spring_bank=1` | 1.08 0.71 0.46 0.39 | 30% 38% 62% | 50% | 0.045, 0.029 |
| food only, carry 1 | caps off, b1 | 1.21 0.94 0.96 | 67% 105% | 101% (to 3:45) | 0.125, 0.050 |
| catchment k 8, b1 | `catch_k=8 catch_pay=1` | 0.97 0.59 0.28 0.25 | 5% 25% 84% | 32% | 0.016, 0.182 |
| catchment k 10, b1 | `catch_k=10` | 1.04 0.64 0.40 0.44 | 21% 42% 118% | 57% | 0.047, 0.216 |
| catchment k 12, b1 | `catch_k=12` | 1.09 0.65 0.48 0.62 | 27% 60% 160% | 72% | 0.062, 0.137 |
| both: k 8 b1 + 35 s cycle | `bud_cycle=35` | 0.96 0.59 0.28 0.20 | 3% 21% 63% | 26% | 0.010, 0.140 |
| dread-scaled flow, b1 | `catch_dread=100` | 1.21 0.86 0.86 0.99 | 53% 101% 133% | 99% | 0.111, 0.101 |
| tight food, carry 2 | `K=0.3` (a fifth of today's flow) | 0.95 0.59 0.27 0.22 | -1% 11% 73% | 24% | (few ready) |
| tight food, carry 2 | `K=0.5` (a third) | 1.05 0.71 0.61 0.61 | 33% 78% 98% | 74% | 0.043, 0.097 |

The last minute's spikes in the catchment arms are a quiet minute (the squad
walking between fights, few kills), not a new regime. Left alone on planet 1
(seed 1796057740) to 5:00: kills stick 2.27x landing, tight K 0.3 1.07x,
tight K 0.5 1.81x.

Batch (raw `catchment/raw/batch2.txt`, queue `tools/queue-round2.txt`,
Cores run 47866001384: planets 1-7 on seeds 1796057740/41 plus seed
1796057742 on planets 2 and 3, 16 games an arm; paired against kills stick on
the same map, sign test):

| Arm | 5:00 median (lowest) | 10:00 median | Below kills stick (5:00, 10:00) | Below landing at 10:00 | Back to 90% after the cull (back.py) |
|---|---|---|---|---|---|
| kills stick | 1.72x (1.03) | 1.61x | - | 1 of 16 | median 190 s; never on 4 (planet 2 x3, planet 5 once) |
| kills stick, carry 1 | 1.09x (0.62) | 0.90x | 16 and 16 of 16 (p < 0.001) | 10 of 16 | never on 14 of 16 |
| catchment k 10, carry 1 | 1.21x (0.26) | 1.17x | 15 and 15 of 16 (p 0.0005) | 7 of 16 | median 215 s; never on 4 |
| both | 0.73x (0.14) | 0.36x | 16 and 16 of 16 (p < 0.001) | 13 of 16 | never on 15 of 16 |

Planet 2's Sprawler (seed 1796057740) at 10:00: kills stick 0.31x, carry 1
0.10x, catchment k 10 0.00, both 0.00.

## Why kills stick wins, and what was not tried

- A brake on income (catchment, tight food, dread-scaled flow) or on budding
  (cell cycle, carry 1) acts the same on a slime the squad has hurt and on
  a young slime nobody has touched, so any setting that holds regrowth under
  the line also holds back growth alone. Kills stick counts kills, so it
  takes back only what the squad killed.
- Dread-scaled flow does nothing: the crystals the squad fights at are
  cleared anyway; regrowth comes from the crystals it is not at.
- **Not tried: a kill-aware birth gate from the simulation**, in place of the
  CPU counter. The squad's kills already lay an alarm that relays through the
  body (`alarm_at` in `engine.wgsl`), but only on the Swarmer, Grudge,
  Sleeper and Germ tiers (`alarm_keep`), not the Drifter. Dread salt already
  blocks births where the kills are (12-05), and kills were still replaced
  elsewhere in the body, so such a gate must reach the whole body, not the
  fight. As a push on movement the alarm is a dead end (11-12); as a birth
  gate it is untried.

## Files

- `catchment/lab.patch`: the lab branch against main (the three-core keys
  of `cores/lab.patch` plus `catch_*`, the `LARDER_CATCH` replay print, the
  `LARDER_SECS` line, and the batch workflow and queue).
- `catchment/tools/`: `rep.sh`, `rep2.sh` (replay arms; REPLAY is his 12-06
  planet 1 play log, as in `research/fun/replay_arms.sh`), `alone.sh`,
  `read_rep2.py` (size, regrowth by minute, births a ready walker),
  `read_catch.py` and `income.py` (per-crystal cover, ring and income),
  `back.py` (cull recovery that waits for the drop), the two batch queues.
- `catchment/raw/`: replay prints (catch lines thinned to every 5 s), alone
  runs, batch `CORES` lines.
