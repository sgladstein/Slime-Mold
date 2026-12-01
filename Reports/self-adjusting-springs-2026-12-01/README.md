# Self-adjusting springs (Lab, 2026-12-01)

Scott wants slime size to come from food without a system that constantly
needs rebalancing. The 12-01 springs census (`Reports/food-flow-exploration-2026-11-30/`)
used one hand-picked rate (8.4e-6, planet 2's Sprawler) on every slime type
and ended smaller than today on 29 of 31 maps. Its independent review found
why: every type has the same upkeep (0.0002) but landings grow with depth
while crystal charge does not, so walkers a unit of charge rise about 3x
from depth 1 to 12 and a fixed rate starves deep planets.

This prototype sets the rate per slime at landing from numbers the game
already has, with no per-type number:

- `spring_auto=K` (0 off, on this branch only): at the ceiling's first
  second `spring = K x density x upkeep`, where density is today's ceiling
  walkers a unit of held charge (3x landing over three quarters of the
  planet's charge, floored at landing over held charge). At equilibrium a
  crystal feeds flow / upkeep walkers, so food alone keeps about today's
  ceiling.
- `crystal_eat` is raised to `5 x spring x` the richest crystal's charge a
  cell (`SPRING_DRINKERS` 0.2), so a fifth of its cells drink its flow.
- The ceiling is still worked out for the log but caps no births and raises
  no upkeep; today's pace (0.5% a second) and the slots stay.
- Walkers' energy stops at birth energy (no bank), as in the census.

Code: `ceiling.rs` (`spring_auto`, `SPRING_DRINKERS`), `engine.wgsl` (`eat`,
`life`, Params `food_spring`), `gpu/mod.rs` (`spring`, `spring_auto` keys),
plus the `LARDER_BEHAVE` counter in `headless.rs`.

## The test (the review's)

[`census.ps1`](census.ps1): the six slime types that do not sleep (the
Sleeper's dream buds are free and its sleepers pay no upkeep; the Dozer
likewise) x run seeds 1796057740-43 x two arms (today, `spring_auto=1`; the
Sprawler also `thread_fed=0.3` as in the census), slime alone 10 minutes,
plus a third arm, `carry` (below): 72 games, about 75 minutes on the 1070.

Pass: no type ends below 0.7 of today's walkers at 10:00 on 3 of its 4
seeds. Fail: keep the counted ceiling.

On Scott's PC:

```
git fetch origin claude/project-thread-rxdw12
git worktree add --detach ..\slime-springs FETCH_HEAD
cd ..\slime-springs
cargo build --release --locked --bin larder-world
powershell -ExecutionPolicy Bypass -File Reports\self-adjusting-springs-2026-12-01\census.ps1
```

## First look (cloud, software GPU)

Planet 1 (Drifter), run seed 1796057740, 2 minutes: the auto rate came out
1.04e-5 (density 0.052, upkeep 2e-4), least `crystal_eat` 0.027. Today
22,176 walkers at 2:00, springs 17,248 (0.78), with 115 walkers at zero
energy and only 2,246 ready to bud against today's 11,046: the Drifter
covers its crystals whole (805 of 805 cells), so the walkers on them sit
full and waste food while the body off them, with no bank, starves. Food in
is enough for about 70,000; it is not reaching the body.

The same seed to 10:00, one run each (cloud):

| Arm | Keys over `spring_auto=1` | Walkers 1:00 / 5:00 / 10:00 | Of today at 10:00 | Ready to bud at 10:00 |
|---|---|---|---|---|
| Today | (none; no springs) | 19,777 / 34,700 / 49,990 | 1.00 | 47,360 |
| Auto | | 20,393 / 18,511 / 23,860 | 0.48 | 2,897 |
| Faster sharing | `energy_flow=0.12` (today 0.05) | 19,609 at 2:00 / 23,068 / 27,899 | 0.56 | 2,641 |
| Carry 2 | `spring_bank=2` | 23,102 at 2:00 / 30,985 / 38,518 | 0.77 | 11,693 |
| Carry 2 + sharing (`carry`) | both | 24,900 at 2:00 / 34,770 / 44,676 | 0.89 | 19,117 |

So the self-set rate gives enough food (it could feed about 72,000), but
with no bank the walkers that eat it sit full on the crystal and the body
off it cannot breed. Letting a walker carry one child's worth more
(`spring_bank=2`, a test key: the energy cap in birth energies) does most of
the work; faster sharing on top closes most of the rest. The carry bends
Scott's 11-30 21:56Z "no banking", though it is capped at 2 where today's
bank is not. The PC census runs it as a third arm.

## The census (Scott's GTX 1070, 12-01 overnight, commit 44d23f32f)

72 games, all exit 0, raw output in [`raw/pc-summary-44d23f32f.txt`](raw/pc-summary-44d23f32f.txt).
Walkers at 10:00 / crystals held, and each arm over today:

| Type, seed | Today | Auto | Carry |
|---|---|---|---|
| Drifter 40 | 47,870 / 11 | 22,886 / 11 (0.48) | 44,530 / 11 (0.93) |
| Drifter 41 | 41,238 / 9 | 22,162 / 9 (0.54) | 39,820 / 9 (0.97) |
| Drifter 42 | 27,581 / 8 | 21,296 / 11 (0.77) | 36,675 / 11 (1.33) |
| Drifter 43 | 39,388 / 7 | 14,406 / 7 (0.37) | 31,551 / 7 (0.80) |
| Sprawler 40 | died | died | died |
| Sprawler 41 | died | 10,480 / 2 | 31,052 / 4 |
| Sprawler 42 | 30,382 / 14 | 22,770 / 10 (0.75) | 31,940 / 9 (1.05) |
| Sprawler 43 | 25,599 / 11 | 7,774 / 5 (0.30) | 25,850 / 9 (1.01) |
| Trunk 40 | 52,444 / 12 | 30,397 / 12 (0.58) | 63,015 / 12 (1.20) |
| Trunk 41 | 96,704 / 16 | 53,696 / 16 (0.56) | 83,482 / 16 (0.86) |
| Trunk 42 | 80,126 / 17 | 41,296 / 17 (0.52) | 71,346 / 17 (0.89) |
| Trunk 43 | 84,794 / 12 | 41,310 / 12 (0.49) | 72,562 / 12 (0.86) |
| Swarmer 40 | 113,563 / 14 | 46,746 / 14 (0.41) | 85,206 / 14 (0.75) |
| Swarmer 41 | 81,843 / 11 | 45,705 / 10 (0.56) | 81,968 / 12 (1.00) |
| Swarmer 42 | 136,746 / 22 | 78,375 / 22 (0.57) | 118,370 / 22 (0.87) |
| Swarmer 43 | 126,832 / 22 | 81,722 / 22 (0.64) | 117,541 / 22 (0.93) |
| Sporer 40 | 146,145 / 22 | 75,264 / 19 (0.51) | 110,419 / 22 (0.76) |
| Sporer 41 | 216,193 / 32 | 128,057 / 32 (0.59) | 192,395 / 32 (0.89) |
| Sporer 42 | 171,979 / 21 | 72,066 / 20 (0.42) | 130,242 / 21 (0.76) |
| Sporer 43 | 176,405 / 26 | 111,404 / 26 (0.63) | 167,203 / 26 (0.95) |
| Grudge 40 | 145,999 / 23 | 71,869 / 18 (0.49) | 132,515 / 28 (0.91) |
| Grudge 41 | 61,452 / 7 | 43,620 / 9 (0.71) | 84,548 / 9 (1.38) |
| Grudge 42 | 57,091 / 8 | 43,503 / 14 (0.76) | 97,380 / 14 (1.71) |
| Grudge 43 | 161,117 / 31 | 98,010 / 30 (0.61) | 163,737 / 36 (1.02) |

- **Auto (the review's test) fails**: every type is under 0.7 of today on
  3 of 4 seeds except the Grudge (2 of 4). Setting the rate per type was
  not enough; with no bank the food stays on the crystals.
- **Carry passes the review's line**: no type is under 0.75 on any seed
  where today lived. Carry against today: bigger on 9 of 23 paired seeds,
  smaller on 14 (sign test p 0.40), so no size difference shows; median
  ratio 0.93. It held as many crystals or more on 21 of 23 (fewer only on the Sprawler 42 and 43).
- **The Sprawler on seed 40 died in all three arms** and today's died on
  seed 41 too (the left-alone problem the Enemy lane's "Make every slime
  grow when left alone" thread has); carry's lived on 41 at 31,052.
- Not tested: the Sleeper and Dozer (their buds and sleepers break the
  food sum), a squad's pressure (cuts, drains, pumps), the look.

## Round two (queued 12-01): Sleeper, Dozer, cuts, drains, a squad

[`census2.ps1`](census2.ps1), today against carry, the same four run seeds,
10 minutes: the Sleeper and the Dozer alone (16 games); the six types alone
with half the slime killed at 5:00 (`LARDER_CULL=300:0.5`, 48) or the
crystal it covers most emptied at 5:00 (`LARDER_DRAIN=300`, 48); the six
types against the greedy squad (48). 160 games, two at once on the 1070:

```
powershell -ExecutionPolicy Bypass -File Reports\self-adjusting-springs-2026-12-01\census2.ps1 -Part 0
powershell -ExecutionPolicy Bypass -File Reports\self-adjusting-springs-2026-12-01\census2.ps1 -Part 1
```

Deciding measures: a half cut's walkers at 10:00 over today's (cuts must
still stick, Scott 11-29, but come back), a drain's drop from 4:50 to 6:00
(the squad taking food must show), the greedy squad's soldiers and the
slime at 10:00, and the sleeping types against the 0.7 line.

## How carry looks (cloud, planet 1, run seed 1796057740)

Today on the left, carry on the right, in each still. Five-second clips
from 5:00 to 5:10 at zoom 6 and 12, held on the slime's heart
([`film/`](film/)): `clip-today-z6.mp4`, `clip-carry-z6.mp4`,
`clip-today-z12.mp4`, `clip-carry-z12.mp4`. Stills:
[`near-z6-305s.jpg`](film/near-z6-305s.jpg),
[`near-z12-305s.jpg`](film/near-z12-305s.jpg),
[`whole-map-600s.jpg`](film/whole-map-600s.jpg) (50.0k against 44.7k).
The body reads the same up close: the same goo, the same fed shine, the
heart the same. Carry sits a little thicker over its crystals, and at
10:00 it fills the right half more evenly and has not yet reached the
top left strip.

### Round two results (Scott's 1070, 12-01 17:00-19:20Z, all 160 exit 0)

Raw: [`raw/round2-summary-0-1d9ab6965.txt`](raw/round2-summary-0-1d9ab6965.txt)
(today's arms) and [`raw/round2-summary-1-1d9ab6965.txt`](raw/round2-summary-1-1d9ab6965.txt)
(carry's). Carry against today at 10:00, paired seeds (both dead dropped):

| Case | Carry bigger / smaller | Sign p | Median carry / today |
|---|---|---|---|
| Sleeper and Dozer, alone | 6 / 2 | 0.29 | 1.03 |
| Half cut at 5:00 | 9 / 14 | 0.41 | 0.92 |
| Drain at 5:00 | 6 / 17 | 0.035 | 0.87 |
| Greedy squad | 9 / 14 | 0.41 | 0.86 |

- **Sleeper 0.99-1.03, Dozer 0.93-1.20**, and the Dozer held 30-41
  crystals against today's 18-30. The sleeping types are fine.
- **Cuts show more and stick more.** A half cut at 5:00 shows at 5:10 as a
  40% drop with carry against 29% today (median of 23 and 22: today refills
  from its bank within the second), and by 10:00 carry is back to 1.09 of
  its size before the cut against today's 1.24.
- **Drains show.** After the crystal it covers most is emptied at 5:00,
  today's slime still grew to 1.31 of its 4:50 size by 10:00 (fell on 5 of
  22); carry's to 1.07 (fell on 10 of 23). The only significant difference
  in the census (p 0.035) is the one the design wants: taking food shrinks
  it.
- **Against the greedy squad** carry is smaller on planet 1 (Drifter
  0.66-0.76; the squad lives in both) and about even elsewhere (the squad
  dies in both from planet 2 on). The Sprawler died on all four seeds today
  and lived on three with carry (9,058 to 27,196).
- These runs are on main before #1037 (the Sprawler's wind and barren fix,
  the Dozer's dream) and #1040 (part two), so the Sprawler's deaths in
  today's arm are partly what #1037 fixed.

**Reading:** carry plays at today's sizes on every type (medians 0.86 to
1.03), with no hand number per type, and makes cuts and drains count more.
It bends "no banking" by letting a walker hold up to two birth energies,
where today's bank has no cap.

## Round three: the food multiplier (Scott 19:51Z, "Are there tweaks so that it can grow larger?")

[`census3.ps1`](census3.ps1), carry at `spring_auto` 1.5 and 2, slime alone,
round one's six types and seeds (today and K=1 from round one; same engine
code). Raw: [`raw/round3-summary-c446ddba5.txt`](raw/round3-summary-c446ddba5.txt).
Walkers at 10:00 over today's (22 seeds where today lived):

| K | Median | Range | Bigger than today |
|---|---|---|---|
| 1 (carry) | 0.93 | 0.75-1.71 | 8 of 22 |
| 1.5 | 1.04 | 0.81-1.78 | 14 of 22 |
| 2 | 1.08 | 0.84-1.84 | 15 of 22 |

- Twice the food gives about a sixth more slime by 10:00, not twice: most
  slimes are still growing at 10:00, held by the pace (0.5% a second) and
  free room, not by food. K moves where it would settle, not how fast it
  gets there.
- Every type moves the same way (each type's rate is its own landing's), so
  K does not tip one type against another. Walkers at zero energy at 10:00
  do not rise (median 218, 222, 189).
- The Sprawler on seed 40, dead in every other arm, was alive at 9,000 with
  K=2.
- To grow larger sooner the lever is the pace (`ceiling_pace`, Scott's
  11-29 "cuts stick"), which also makes cuts refill faster.

## On by default (12-01, PR #1052): the re-check on main

Scott's card of 19:49Z ("Bring food-driven slime size (2x carry) into the
game?": "On by default, old limit a switch") put carry in the game on main
after #1037, #1040 (part two) and #1041: `spring_auto` = `gpu::SPRING_K`
(1), `spring_bank` 2, `SPRING_FLOW` 0.12 and `SPRING_FED` 0.3 applied at
landing; the old game is `try=counted_ceiling`; the endless mode keeps the
counted ceiling. Re-check on the 1070 at 65c61a9ad (slime alone, 10:00,
walkers / crystals held; curve-out `reports/2026-12-01/recheck-springs.txt`,
df989dd6), the Grudge split early three ways because its map booms and
starves under the counted ceiling:

| Game | Food | Counted |
|---|---|---|
| Grudge 42, still at 0:30 | 101,820 / 14 | 24,358 / 6 |
| Grudge 42, still at 1:30 | 107,337 / 14 | 55,369 / 8 |
| Grudge 42, still at 2:30 | 104,904 / 14 | 45,498 / 6 |
| Trunk 42 | 71,408 / 17 | 83,360 / 17 |
| Sprawler 40 (planet 2) | 8,883 / 1 | 5,353 / 7 |

The Grudge grows steadily with food in all three (75-77k at 5:00, no
crash); counted, it boomed to 50k by 5:00 and starved to 19-37k by 7:30 in
two of three. The Trunk at 0.86 is the census's ratio for it. The Sprawler
on seed 40 (the oasis map) lives in both, small. Cloud, software GPU, 6:00:
Trunk 42 54,161 / 17 against 50,854 / 17; Sprawler 42 (planet 2) 33,825 /
10 against 24,197 / 13.

K went from 1 to 1.5 after #1052 (round three above: median 1.04 of the
counted size at 10:00, bigger on 14 of 22), with `spring_bank` 2,
`SPRING_FLOW` 0.12 and `SPRING_FED` 0.3 unchanged. Round three ran on the
Lab's engine code (before part two); the re-check above ran at K 1.
