# Births that need food: less crystal food with kills stick kept (2026-12-07)

Scott, thread "Find what makes slime fights fun", 20:17Z: "So is there a way
to make it so that births need food and not room?"; 20:54Z: "test it out."

**Verdict: not built.** Less crystal food does make food set the births, but it
holds back a young slime far more than it holds back regrowth after kills.
Kills stick with today's food (`spring_auto` 1.5) stays.

## What was run

Every arm keeps kills stick on (main's pace cap, 0.5% a second), carry 2. The
only change is the crystal food a second, `spring_auto` (K): 1.5 today, 0.75
(half), 0.5 (a third) and 0.3 (a fifth). Predictions were committed before
any run (ea210b5, `research/slime-model/predictions.md`).

- **His 12-06 planet 1 replay** (`research/slime-model/rep3.sh`, the lab build
  of `Reports/slime-model-2026-12-07/lab-comp.patch`; prints in
  `Reports/slime-model-2026-12-07/raw/fs*.out.gz`; kills stick re-ran walker
  for walker). Read with `research/slime-model/food_check.py`.
- **Left alone**, planets 1-7 on seeds 1796057740/41 plus 1796057742 on
  planets 2 and 3 (16 maps an arm), still squad, half the slime culled at
  random at 5:00, 10 game minutes (the Cores workflow of the lab patch, draft
  PR #1237 never merged; queue `queue.txt`, lines `raw/batch.txt.gz`). Read
  with `research/slime-model/food_alone.py`. One map (1796057741 planet 7)
  had not finished when this was written; 15 maps an arm below.

## Replay

| Arm | Size / landing 1:00-4:00 | Regrowth by minute | 4 min | Births / kills-stick allowance | Walkers ready to bud |
|---|---|---|---|---|---|
| today (K 1.5) | 1.11 0.69 0.49 0.36 | 28% 44% 50% | 53% | 86% | 48% |
| K 0.75 | 1.10 0.75 0.56 0.39 | 36% 50% 45% | 55% | 82% | 35% |
| K 0.5 | 1.03 0.66 0.42 0.35 | 24% 40% 61% | 45% | 67% | 13% |
| K 0.3 | 0.95 0.60 0.28 0.17 | 0% 9% 36% | 16% | 30% | 1% |

At K 0.5 food sets most births (13% of walkers ready against 48%); at K 0.3
all of them. All pass the replay lines (regrowth under 60%, slime at 3:00
under 0.6), K 0.75 only just.

## Left alone (15 maps an arm, paired against today on the same map)

| Arm | 5:00 median (lowest) | 10:00 median | Below today (5:00, 10:00) | Below landing at 10:00 | Back to 90% after the cull | Ready before the cull |
|---|---|---|---|---|---|---|
| today | 1.59x (1.03) | 1.59x | - | 1 | 210 s, never on 4 | 29% |
| K 0.75 | 1.48x (0.49) | 1.34x | 15 and 15 of 15 (p 0.0001) | 5 | 220 s, never on 6 | 25% |
| K 0.5 | 1.28x (0.25) | 0.98x | 15 and 15 of 15 (p 0.0001) | 8 | 260 s, never on 5 | 20% |
| K 0.3 | 0.81x (0.20) | 0.67x | 15 and 15 of 15 (p 0.0001) | 11 | 230 s, never on 5 | 13% |

Planet 2's Sprawler at 10:00 (seeds 40/41/42): today 0.31/1.50/1.64x; K 0.75
0.00/1.34/0.33; K 0.5 0.00/0.98/0.11; K 0.3 0.00/0.41/0.00.

## Why

A crystal pays the same whether the slime on it is young or has just been
shot, and births that wait on food turn that pay into walkers at the same
rate either way. After a cull the upkeep halves and the same crystals feed
half the walkers, so the hurt slime regrows about as fast as today (back to
90% in 260 s against 210 s) while the young slime, with the same pay, grows
slowly. Kills stick counts kills, so it slows only the regrowth. This is the
memoryless argument of `Reports/slime-model-2026-12-07/README.md` in the
game, and the tight-food result of the catchment test with kills stick added.

Pumps: a pump never drains its crystal (`buildings.rs`, owner 2026-11-15), so
the slime on a pumped crystal still eats its full flow. Scarce food therefore
does not make pumping cost the slime births; only crystals the slime loses do.

## Predictions, scored

Replay (model, mode B): regrowth by minute on the three new arms, mean error
0.10, 7 of 9 within 0.15, pass or fail on the 60% line right on 8 of 9; 4 min
predicted 49/34/18% against 55/45/16%. Sizes ran 0.1-0.2 low in minutes 1-2
(the model's energy start). Left alone (reasoning, not the model): growth
medians within 0.17 (K 0.5 10:00 predicted 1.15x, ran 0.98x); wrong on the
cull: a culled slime at K 0.3 was predicted not to come back on 14 of 16 and
came back on 10 of 15, the same memoryless effect.

The energy budget's "waste at the carry cap" read is not usable: K 0.3, with
no walker full, still shows 26-38%, so its floor is about a third and the
model report's "a third to four fifths wasted" is too high by about that.
