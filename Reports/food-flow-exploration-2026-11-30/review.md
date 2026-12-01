# Review of the food-flow exploration (2026-12-01)

An independent check of [gpu-prototype.md](gpu-prototype.md) and
[README.md](README.md) sections 3, 4 and 7 against the game logs, the stills
and the prototype code. I read the logs and stills before gpu-prototype.md.
Each point says what I **checked** (in code or logs) and what I
**estimate**.

Terms. *Walker*: one slime particle. *Ready*: at birth energy. *Fed*: at 0.9
of birth energy or more, the line where the Sprawler's *shuttle* turns a
walker to walk away from crystals. *Springs*: each crystal gives a fixed flow
shared by the walkers on it. *Pot*: the flow is shared by the whole body.
*Ripe*: the prototype's per-walker birth-clock flag. *Slots*: walker places,
72,217 here. Logs are `scratchpad/ctl/out-NAME.txt`, one line a second ("sp0
t 300" = the lines for 300 s). Code lines are in `scratchpad/proto`. My
scripts are in `scratchpad/review/`. Deaths = births minus the change in
walkers, as means over the window shown.

## The coordinator's questions

**Does `thread_shuttle=0` on the command line win over the tier's keys?**
Checked: yes. `start()` sets the tier's keys (`main.rs:1447`), then
`does_to_you(tier).keys` with the Sprawler's `thread_shuttle` 3
(`main.rs:1453`, `run.rs:976`), then relic keys, then the command-line
engine keys last (`main.rs:1475`; unknown keys become engine keys,
`main.rs:3241`). The tweaks file comes later but loads only with `viewer=`
(`main.rs:1372`); headless uses the same `start()`. The shader's shuttle
needs `P.thread_shuttle > 0` (`engine.wgsl:1805`). The logs agree: potS held
68% of the charge at t 45, potA 36%.

**Was potA's collapse the shuttle?** Checked: yes, beyond a first drop that
every pot run had.

With the shuttle off, potS's covered crystal cells still fell from 1,126 to
595 between t 30 and t 50, about the level today's game keeps (feat: 676 at
t 30, 529 at t 60). Only potA went on down, to 154 at t 48, and its held
crystals fell from 4 to 1; at t 40, 18,340 of its 23,075 walkers were fed.
Then it was trapped: the flow fell from 400 to 132 a second (pot lines, t 30
and t 60), so each walker gained 0.0058 a second, just under its 0.006
upkeep. Energy drifted down so slowly that 13,700 to 21,000 of about 22,000
stayed fed from t 45 to t 120, so the shuttle stayed on and births stayed
near 0: fed enough to leave its crystals, never full enough to bud.

**A slime-wide pace under the pot?** My view: yes, as the first speed
limit. Under the pot every walker with fresh news gets the same gain, so a
per-walker clock works as a slime-wide rate (bud chance times the share at
birth energy) plus a backlog of ripe walkers waiting for room. The pace
cannot build a backlog: each second's allowance (walkers x 1.005) is used or
lost, so a cut cannot release a burst, and its regrowth is known from 11-29.
Scott asked for "a general speed limit", which the pace is.

A correction: potS139's "10,000-15,000 ripe" are *ready-now* (at birth
energy). No ripe count is logged, and "tries" is the counter's estimate
(finding 2). Checked: from t 40 to t 180, potS139 ripened about 97 to 110 a
second and bore 47 to 60. So a backlog could grow by up to about 50 a
second. The burst risk is plausible but not measured.

Two cautions for batch six. With the shuttle off the Sprawler has no
threads (potS at 5:00 is dense sheets, like shuttle0), so its look cannot be
judged against feat. And pot, cap and pace keep the body full under its food
limit, which changes how a drain shows (pot section).

**Batch five so far** (checked at 00:23 UTC; potS and potS139 still running):

| Run | Walkers at t 485 | Crystals held, charge | At 10:00 |
|---|---|---|---|
| feat (today) | 58.3k | 12, 85% | 67.2k |
| featdrain (drain at 5:00) | 55.2k | 10, 96% | (62.0k at t 563) |
| potS (shuttle off) | 48.5k | 5, 59% | |
| potS139 | 39.1k | 5, 50% | |
| potA (shuttle on) | 31.0k | 2, 23% | 32.7k, 1 held, 13% |

potS bore only 7 to 13 a second at 6:00 to 7:00 (single seconds), with 10,000 to 14,600
walkers ready and 99% fed. Its gain (0.0072 a second) still beats upkeep,
so room (packing in the sheets), not food, stops it; the pot line's K is
57,000. The pot slime also takes fewer crystals (estimate: specks get no
landing reward, and with everyone fed the far smell sits at its 0.3 floor).

## Findings, most important first

**1. The birth clock that was tested is not the one the README
recommends.** Checked. The toy's cycle is a cooldown since the last bud,
whatever the energy (`toy.py:116`, `ready &= (t - last) >= cycle`). The
prototype ripens a walker only while it sits at birth energy
(`engine.wgsl:2534`: the roll is inside `energy[k] >= P.birth_at`). Under
springs only 2 to 13% of walkers are at birth energy (spr139: 470 to 2,090
of 16,000 to 23,500), so the real clock is many times slower than 139 s.
"Scott's birth speed limit makes it worse" (gpu-prototype, short answer)
holds only for this stricter rule; the README §4 and §7 rule is untested in
the game.

**2. The clocked runs shrink because the clock holds births below today's
normal death rate. Lack of room is not the main cause.** Checked.

- Births ran at 55 to 92% of the ripening rate (walkers ready x bud chance
  x 30) with the 139 s and 70 s clocks: spr139 at 5-10 min, 9.6 a second
  against 15.0; spr70, 16.4 against 29.8. With the 35 s clock it was 40 to
  82% (spr35 at 5-10 min, 27 against 65), so there room starts to matter.
- Deaths were 12 to 34 a second (spr139: 28, 15, 33, 16 by window). Today's
  game has the same deaths: feat 26, 21, 35, 17.
- The counter's "tries a second" is ready x 30 x the free-slot chance
  (`headless.rs:1077`), as if every ready walker tried every step. Under the
  clock only ripe walkers try, so "26,000-30,000 tries" and "cell free 0.000"
  are artifacts, not evidence of packing.
- "Births 0 to 5 a second" is the one second at 5:00 (5-10 minute means:
  10 to 27). spr35 did not keep shrinking: 24.3k at 10:00, above landing.

**3. The grey bands in the springs stills are map walls, not dead
network.** Checked.

gpu-prototype.md says the network is gone, "leaving grey where they were".
Main's wall-look change (#1014, `draw.rs` `wall_byte`, landed 21:08) draws a
map's walls as grey stone. Every binary built after it shows them grey
(springs, pot, and p2, which is not a springs run); feat, shuttle0 and base
were built before it and draw the same walls as dark-brown bands. The grey
shapes are identical in sp0, sp139, spr139 and sb3 at 5:00 and 10:00,
including where no slime ever went (`review/crop2.png`). The merge changed
no simulation (saves, autosave, the wall look, a door revert): the runs
compare, but the stills are not like for like.

**4. Today's Sprawler stays wide because the shuttle acts on a banked
body.** Food transport is not needed to explain the lumps. Checked, plus
one estimate.

- Today the ceiling stops births and energy banks with no cap. 73% of the
  body is fed, and the shuttle drives it outward (feat at 5-10 min: 39.4k of
  53.7k).
- Under springs, energy is capped at birth energy and a walker buds on
  reaching it, so only 21 to 31% are fed (sp0 21%, sb2 31%, sb3 29%).
- Births happen on the crystals and each child lands beside its parent, so
  growth piles up there.
- sb3 lost its network with no walker at zero energy from 2:00 to 10:00 and
  6 deaths a second after 5:00. So "the threads ... starve" and "no spare
  food" are wrong for sb3. sp0 does starve (up to 840 at zero, 61 to 107
  deaths a second), but sb3 shows starving is not needed for lumps.
- Estimate: shuttle0 (today's rules, shuttle off, an older build) is dense
  sheets at 10:00 with 95% fed. potS looks the same.
- Every run is on the Sprawler, the only slime type with a shuttle.

**5. The springs runs stop at the slots, not at a food limit.** Checked.
sp0, sb2 and sb3 level off at 67,000 to 70,000 of 72,217 slots, where a
child's slot is free only 1.4 to 3.8% of the time (`slot free`). sp0's held
crystals give about 8.4e-6 x 1.94 million = 16.3 a fine step (490 a
second), the upkeep of about 81,000 walkers on ordinary ground (estimate:
fewer on barren ground). So "at full size food just covers upkeep" is not
shown, and part of the fast regrowth after a cut is freed slots.

**6. Wrong numbers, and toy numbers given as the game's.** Checked.

- "Whole flow once a tenth of it is covered": at `spring` 8.4e-6,
  `crystal_eat` 0.02 and 417 to 512 charge a cell, a crystal needs 17 to 21%
  of its cells drinking.
  README §3 has it right ("190" for crystal 0).
- "Mean energy 1.54" and "bank about 1.5 each" are the toy's; the counter
  prints counts, not means. The game: 74% at birth energy (11-29 log), 63%
  in feat at 10:00.
- "Sharing moves food 20 to 30 cells a minute" is an estimate. It holds for
  one minute, but the reach grows with the square root of time: about 73
  cells in 10 minutes. Walkers walk far faster, so the limits are what a
  walker may carry (the cap) and whether fed walkers go out (the shuttle).

**7. Every GPU run fails the README's own test, and §7 is not updated.**
Checked. §7 asks for size within 15% of today's (27.2k, 30.5k, 39.0k):

| Run | 1:00 | 2:00 | 5:00 |
|---|---|---|---|
| sp0 | +64% | +105% | +74% |
| spr139 | -16% | -28% | -55% |
| sb3 | -4% | +3% | +37% |

sb3 "matches today's start" only up to 2:00. The toy's 139 s cycle
predicted 1.09, 1.11, 1.57 and 2.23 times landing; the game's (different)
clock gave 0.94, 0.91, 0.72 and 0.64. The README's short answer and §7 still
recommend "springs plus that birth cycle and cap" with no pointer to these
results.

**8. One seed.** Checked. The runs are deterministic (featdrain matches feat
second for second to 5:00), so a seed is one sample. Today's game varies by
seed: feat against featB (another run seed) is -16% at 10:00 and +11% at
1:00. Gaps under about 20% are inside the control's own spread: sb3 against
today at 1:00 and 2:00, and the pot runs against feat.

**9. Springs and the pot pull the surge meter opposite ways.** Checked; not
mentioned anywhere. The meter counts food eaten. Today: 8.4 a second, 37
surges by 10:00. sp0: 19.9 a second, 59 surges (about every 10 s from 0:10);
sb2 58, sb3 57. potA: 2.9 a second, 8 surges, because under the pot the
meter still counts today's eating per cell (`pilesum` sums `share`). With a
squad, springs would send waves about 1.6 times as often; README risk 6
predicted fewer.

**10. Wording.** "Holding most of the planet's food": batches 1-2 held 34%.
"The slots (68,000)": they are 72,217. "Every clocked run lost walkers":
not spr35.

## The one-pot code (`ceiling.rs:284-300`, `engine.wgsl:2353-2359`)

- **Food is lost** (checked). The gain is the flow over *every* living walker
  (`ceiling.rs:295`), but only those with fresh news receive it. Stale
  walkers (400 to 4,000 in potA) and far specks get none. Estimate: about a
  tenth of the flow is lost, more when the body spreads.
- **Other slime types will break** (checked). Dormant walkers and spores are
  in `living`, but `life` skips them, so on the Sleeper's and Sporer's
  planets the awake body is short-changed. Divide by a GPU count of fresh
  ordinary walkers.
- **The pot runs only while the ceiling does** (checked). `time_ceiling`
  returns at once with `ceiling` 0 (`ceiling.rs:179`), so §7's "turn off the
  ceiling" would freeze it. Before the first second and through the head
  start, `pot` is 0 and the slime eats as today, uncapped: potA's t 1 counts
  equal feat's.
- **Freshness** mirrors the wither test (same lag), but a slime type with
  `wither` 0 may keep no news and never be fed. The once-a-second update is
  fine (births move the divisor under 1% a second).
- **Everything moves in step** (checked). An even gain under a cap brings
  every walker to the same energy, so each rule that reads energy flips for
  the whole body at once: the shuttle at 0.9 (potA), budding at 1.0 (a wave
  of tries limited by room), the far smell's hunger weight, the fed swell.
- **A short pot thins the body at random** (code; effect estimated). All
  fresh walkers lose energy at the same rate. Barren ground (3x upkeep) and
  new children (about 0.4 energy) hit zero first. Then starving picks at
  random, 0.01 a step each, and the gain rises as they die. So the body
  thins evenly, not from the far end as README §6 hopes; only withering does
  that.
- **Drains** (estimate). At its food limit with energy near 1.0, losing 30%
  of the flow takes about 1.0 / (0.3 x 0.006), about 9 minutes, before
  anyone hits zero; then a fast fall. Under its limit, a drain only lowers
  the final size. In potSPdrain look for nothing for minutes, then a cliff,
  where today shrinks steadily.
- **Specks get no landing reward** (checked). A speck on a free crystal gets
  only the body's mean gain (0.0002 to 0.0006 a step, against springs' 0.02).
- **Not exercised:** lumps (hearts) take pot food and never starve;
  strikers and sleepers were not tested.
- **The pot line's `K` overstates** the food limit: it is flow / 0.0002 and
  ignores barren ground, the lost share and food wasted at the cap. potS
  stalled at 47k against a printed K of 57k.
- **Springs and the pot are fed on different terms.** The pot gives a
  crystal's whole flow at 10% cover (`pot_fill`); springs at 0.02 need about
  20%. Batch 5 is not like for like with batches 1-4.

## The two runs that would most change the conclusion

**Run 1: the toy's clock in the game.** A small code change: in `breed`,
roll ripening for every ordinary non-speck walker whatever its energy, and
let only a walker that is ripe and at birth energy bud. Log a ripe count
(non-speck walkers with dense-word bit 0 set) and each second's change in
`wstat[17]` and `wstat[18]`, so starving and withering are told apart.

Keys: `spring=8.4e-6 crystal_eat=0.02 set=ceiling_roof=100
set=ceiling_pace=0 bud_rate=0.00024`, plain and with
`LARDER_CULL=300:0.5`. If it grows like the toy (about 1.6 times landing at
5:00), "the speed limit makes it worse" falls.

**Run 2: springs with more fed walkers.** No code change. Keys:
`spring=8.4e-6 crystal_eat=0.02 set=ceiling_roof=100 set=ceiling_pace=0
thread_fed=0.3`; control: feat's binary with `thread_shuttle=0`. If the
network comes back, the lumps came from the shuttle's threshold, not a
transport limit.

Optional: sp0's keys plus `capacity=150000`, to see where food alone stops.

## My reading before gpu-prototype.md

Before reading the authors' account I had: (a) lumps from the shuttle acting
on few fed walkers, births on crystals, and grey that is walls (findings 3,
4); (b) the shrink from ripening only at birth energy, with births under the
ordinary death rate (findings 1, 2). Ruled out as main causes: the far
smell's hunger gate (it pulls harder to free crystals, so sp0 held 83% of
the charge at 1:00, but does not pack), `CEIL` (on in every run),
`crystal_eat` (it only sets how much cover drinks the whole flow) and
withering (stale counts like feat's). Estimate: the deaths are mostly
withering plus starving at zero; the counter cannot split them.
