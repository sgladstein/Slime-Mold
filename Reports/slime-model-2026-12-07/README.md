# An average model of the slime, measured and tested blind (2026-12-07)

Thread "Find what makes slime fights fun". Scott, 19:05Z: "Why do our
predictions keep being wrong? Aren't we modeling this? Don't we have
mathematical equations for these simulations?" The answer (thread, 19:0xZ):
each walker's rules are exact formulas, but nothing gave the crowd's
behaviour, and the shortcut sums used for the 12-07 plans left out what
decided the results. Proposed: measure the real rates in the game, fit
average equations to them, test them against the replays, trust them only
where they hold, and log every prediction as a number before its run.
19:06Z: "Do it". Code and log: `research/slime-model/`.

**Result.** The average model, fitted on the 20 replay arms of the
catchment test, predicted six rule variants never run before to within
0.20 of regrowth a minute on average (11 of 18 minutes within 0.15), and
got pass or fail on his 60% line right on 14 of 18, against 0.43 and 10 of
18 for the rule of thumb "caps off regrows 100%, a pace cap regrows its
pace". It is good enough to rank ideas and to rule out ones that cannot
pass. It is not good enough to settle a result near the line: those still
need a run. The part it gets wrong is where the food goes inside the body.

## What was measured

Scott's 12-06 planet 1 replay (the same map and his commands, 4 minutes),
re-run with a per-second print of the slime split into the body within
reach of a held crystal and the rest (`comp`, `lab-comp.patch`). The runs
repeat the earlier ones walker for walker.

- **Births need room, not food.** A ready walker buds only into an empty
  cell beside it, and only when its child slot is free (the slot draw:
  free slots / 65,536). With the caps off, births matched that room rule
  within a factor of two (0.44 to 1.18 of it over 4 minutes, on the 7 arms with no cap and food to bud).
  Walkers stand one to a cell on a crystal, so the full ones in the middle
  can't bud; births happen at the edges and in holes.
- **Kills make room.** A walker killed among fed walkers leaves a hole a
  fed walker fills. With food plentiful and no cap, the slime regrew what
  he killed about one for one (food only, carry 1: 101%; dread-scaled
  flow: 99%).
- **The pace cap binds most of the time.** With kills stick, births used
  87% of the 0.5%-a-second allowance (73% at carry 1, 76% with a 1% pace).
- **A third to four fifths of crystal food is thrown away** at the carry
  cap: the walkers on a crystal are full and boxed in (energy budget per
  arm, income at 1.0 to 1.2 walkers a covered cell): kills stick 64-70%,
  carry 1 76-80%, food only 56-63%, catchment 42-55%, tight food 6-39%.
  (Correction, 12-07 evening: with no walker full, K 0.3 with kills stick
  still reads 26-38%, so this budget's floor is about a third and these
  shares are high by about that; [food births](../food-births-2026-12-07/README.md).)
- **Walkers don't stay put.** A walker within reach of a crystal leaves it
  within 4 to 5 s on average, on every arm, so the body mixes; a
  two-part model (fed and unfed) was dropped.
- **Kills depend on the squad more than on the slime.** Across arms, kills
  a second rose with the slime's size to a power of 0.2 to 0.7 after the
  first two minutes.

## The model

`research/slime-model/sim.py`, one second a step: income from the
crystals held (capped by the rule), waste at the carry cap rising with the
body's mean energy, births = min(the pace cap, beta x free slots x walkers x
the share of energy above a threshold), energy stock = income - waste -
upkeep - 0.2 a birth - the energy of the killed. Eight numbers are fitted.
One of them sits at its bound (the model starts the slime with energy 0.2,
measured 0.5 to 0.64): the energy part is still wrong in a way the fit
hides.

Two simpler closures were tried and dropped: births = min(energy surplus x
eta, room x walkers) (R² 0.61, carry 1 over-predicted, carry 2 under), and
births from measured ready walkers and kills (errors 15-98% an arm).

## Tests

**Family holdout** (fitted without the family, kills given;
`holdout.py` on the repo's raw files): regrowth a minute within 0.15 on 56%
of 61 arm-minutes, within 0.25 on 70%, mean error 0.19; pass or fail on the
60% line agreed on 84%; arms ranked with Spearman 0.83. (On the first
copies of the runs, with p12s cut at 3:37: 54%, 70%, 87%, 0.82.) Worst: pace with catchment (p8s predicted 0.55-0.66 a minute against
0.08-0.38), food only carry 1 minute 2-3 (1.81 against 1.05).

**Blind test** (predicted 19:28Z and committed before the runs; mode B:
kills and crystals held from the kills-stick run, kills x (N / N_ref)^0.7):

| Arm | Keys | Regrowth 1-2 / 2-3 / 3-4, actual | Predicted |
|---|---|---|---|
| kills stick, 1% pace | `set=ceiling_pace=0.01` | 0.57 1.17 1.40 | 1.01 1.23 1.28 |
| catchment k 6, carry 1 | caps off, `spring_bank=1 catch_k=6 catch_pay=1` | 0.04 0.13 0.36 | 0.00 0.23 0.25 |
| catchment k 16, carry 2 | caps off, `catch_k=16 catch_pay=1` | 0.73 1.27 1.72 | 0.67 0.91 0.93 |
| food x 1/3, carry 1 | caps off, `spring_bank=1 spring_auto=0.5` | 0.22 0.59 0.92 | 0.17 0.64 0.88 |
| dread-scaled flow, D 20 | caps off, `spring_bank=1 catch_dread=20` | 0.30 0.97 1.48 | 0.64 0.64 1.04 |
| food x 1/2, carry 2 | caps off, `spring_auto=0.75` | 0.56 1.11 1.15 | 0.65 0.94 1.12 |

Mean error 0.20 (rule of thumb 0.43); 11 of 18 within 0.15; pass or fail
right on 14 of 18 (rule of thumb 10). Slime size against landing at 1-4
minutes: mean error 0.19. Misses: a heavy kill minute (1% pace, minute 1-2;
the kill closure), and late, quiet minutes where a big food supply refills
faster than the model allows (k 16, dread 20).

## What to trust it for

- Ranking ideas and ruling out ones far from the line, before building.
- Not a number within about 0.2 of the line: run it (the 21 replay arms
  take about 45 minutes on four cores; `research/slime-model/rep3.sh`).
- A rule that changes where walkers stand or move (a gate by alarm, a
  slower front) is outside it: it has no space. Those need a run first,
  then a refit.

## Rules taken from it

1. Every prediction goes in `research/slime-model/predictions.md` as a
   number before its run, and is scored after.
2. A rule that only looks at the slime as it is now (its size, food,
   crystals) treats a hurt slime like a young one of the same size, so it
   can't both regrow slowly after kills and grow fast young (12-07 thread).
   Kills stick passes because it counts kills. Check any new brake against
   this first.
3. Births are limited by room; kills make room. A brake on food alone
   lowers regrowth only by starving the slime.

## Files

- `lab-comp.patch`: the lab build used (the catchment lab keys plus the
  `comp` print), against main at 0c77285. Not for merge.
- `raw/`: the 27 replay prints, gzipped (sec, life, catch and comp lines
  every second: the 21 catchment arms and the 6 blind ones).
- Model, fits, tests and the log: `research/slime-model/`.
