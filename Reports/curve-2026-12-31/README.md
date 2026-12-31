# The twelve-step curve, 12-31 (scorecard row 3)

Engine and measurement, for Direction. This uses the same measure and run bot as [curve-2026-12-27](../curve-2026-12-27/README.md) and [curve-2026-12-29](../curve-2026-12-29/README.md): GitHub's soft-lock sweep, steps 1-12, pips Safe, Fair and Hard, seeds 1-4, on software Vulkan.

**Builds.**
- Steps 1-6 and 12: main 4150ece44, which has #1478 (the Sapper hunts big squads) and #1479 (the Sporer's cornered fix). Sweep [52704249931](https://github.com/sgladstein/Slime-Mold/actions/runs/52704249931).
- Steps 7-11: main c8fc00efa, which also has #1481 (takes back #1471's planet-2 Torch, the step 7-8 slide Direction and Squad found). Sweep [52833711179](https://github.com/sgladstein/Slime-Mold/actions/runs/52833711179).
- 4150ece44 alone gives Safe 26/36, Fair 30/45 with 3 timeouts, and Hard 7/30 with 2 timeouts.

Each cell gives the games won out of those that finished, and the game-second of each loss. Timeouts (GitHub's 355-minute job limit) are counted apart, and "none" means no planet of that pip at that step.

| Step | Safe | Fair | Hard |
|---|---|---|---|
| 1 | none | 4/4 | none |
| 2 | 4/4 | 4/4 | 2/4 (lost at 129, 167 s) |
| 3 | 3/3 | 4/4 | 2/2 |
| 4 | 4/4 | 4/4 | 2/3 (lost at 234 s) |
| 5 | 3/3 | 4/4 | 0/1 (lost at 338 s), 2 timeouts |
| 6 | 3/3 | 3/4 (lost at 2520 s) | 0/3 (lost at 244, 322, 460 s) |
| 7 | 2/4 (lost at 373, 851 s) | 3/4 (lost at 853 s) | 3/4 (lost at 588 s) |
| 8 | 4/4 | 4/4 | 0/4 (lost at 104, 218, 220, 407 s) |
| 9 | 3/3 | 0/2 (lost at 274, 660 s), 2 timeouts | 0/3 (lost at 72, 148, 297 s) |
| 10 | 3/4 (lost at 552 s) | 4/4 | 1/3 (lost at 282, 1404 s) |
| 11 | 3/4 (lost at 373 s) | 3/4 (lost at 119 s) | 0/3 (lost at 600, 830, 1285 s) |
| 12 | none | 0/1 (lost at 669 s), 3 timeouts | none |
| **All** | **32/36** | **37/43**, 5 timeouts | **10/30**, 2 timeouts |

**Against the earlier curves**, paired by step, pip and seed:

| Against | Steps 1-6 | Steps 7-12 | All |
|---|---|---|---|
| 12-27 (Safe 33/36, Fair 33/46, Hard 4/29) | 7 better, 1 worse (p 0.07) | 7 better, 3 worse (p 0.34) | 14 better, 4 worse (p 0.03) |
| 12-29 (Safe 26/36, Fair 28/43, Hard 8/28) | the same games | 19 better, 3 worse (p 0.001) | 19 better, 3 worse (p 0.001) |

**What it says.**
- The late slide of 12-29 is gone. Steps 7-11 won Safe 15/19, Fair 14/18 and Hard 4/17, against 16/19, 12/19 and 2/17 on 12-27.
- The early gain holds: Fair step 2, the Sprawler, won 4/4, and Hard steps 2-4 won 6/9.
- **Fair step 9 (the Hold) is the one cell still below 12-27.** It won 0 of 2 finished games with 2 timeouts, against 3/3 at 3780 s.
- Fair step 12 is still a wall, with 0/1 and 3 timeouts. Hard still walls from step 5.

**Games repeat on GitHub.** Safe and Fair steps 7 and 9 were re-run on d91e8b30e (run [52714620264](https://github.com/sgladstein/Slime-Mold/actions/runs/52714620264)). All 14 finished games matched 12-27 to the game-second. So a change in a cell between two builds comes from the build, not from the draw.

**Bisect of Fair step 9.** Seeds 2 and 3 were capped at 600 game-seconds, on d91e8b30e and on every merge since that touches `src/`. Each point is one arms run on a lab branch `claude/bisect9-<commit>`. The two ends match the sweeps (184 and 361 s on 81fdcf835, 274 s on c8fc00efa).

| Build | Seed 2 | Seed 3 |
|---|---|---|
| d91e8b30e to #1460 | alive at 600 s | alive at 600 s |
| #1463 (the Sleeper gathers in sight; the Sprawler smells from 10) | alive at 600 s | **lost at 146 s** |
| #1467 (the Sleeper marches in slowly) | **lost at 583 s** | lost at 129 s |
| #1471 (Torch first) | lost at 348 s | lost at 304 s |
| #1475 to #1479 | lost at 184 s | lost at 361 s |
| #1481 (Torch taken back) | lost at 274 s | alive at 600 s (lost at 660 s in the sweep) |

Slime fights' #1463 and #1467 turn the Hold from a win into a loss for this bot. #1471 and #1475 make the loss come sooner, and #1481 wins back part of the time.

Raw rows: [raw-rows.md](raw-rows.md).
