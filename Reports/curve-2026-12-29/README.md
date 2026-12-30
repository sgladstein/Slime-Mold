# The twelve-step curve, 12-29 (scorecard row 3)

Engine and measurement, for Direction. This is the same measure as [curve-2026-12-27](../curve-2026-12-27/README.md): the run bot (`hand=greedy` league, the bot's plan) on GitHub's soft-lock sweep, steps 1-12, pips Safe, Fair and Hard, seeds 1-4, on software Vulkan.

**Builds.**
- Main 81fdcf835 for every step, sweep [52407248510](https://github.com/sgladstein/Slime-Mold/actions/runs/52407248510).
- Steps 4, 8, 10 and 12 again on main fcdc82ef7, which adds #1478 (the buried Sapper hunts big squads). That is sweep [52634858825](https://github.com/sgladstein/Slime-Mold/actions/runs/52634858825).
- #1478 changes only those steps. Slime fights checked that steps 1-3 play the same games with it.

The curve below is the combined one: fcdc82ef7 for steps 4, 8, 10 and 12, and 81fdcf835 for the rest. **It is the curve before #1479** (the Sporer's "cornered" fix, main 4150ece44). A full curve on 4150ece44 is running, sweep [52704249931](https://github.com/sgladstein/Slime-Mold/actions/runs/52704249931), and will replace this one as row 3's number.

**Definition**, unchanged from 12-27:
- Each cell gives the games won out of the games that finished, and the game-second at which each lost game ended.
- A **timeout** is a game cut off by GitHub's 355-minute job limit. It is counted apart.
- "none" means the run has no planet of that pip at that step.

| Step | Safe | Fair | Hard |
|---|---|---|---|
| 1 | none | 4/4 | none |
| 2 | 4/4 | 4/4 | 2/4 (lost at 129, 167 s) |
| 3 | 3/3 | 4/4 | 2/2 |
| 4 | 4/4 | 4/4 | 2/3 (lost at 234 s) |
| 5 | 3/3 | 4/4 | 0/0, 3 timeouts |
| 6 | 3/3 | 3/4 (lost at 2520 s) | 0/2 (lost at 244, 460 s), 1 timeout |
| 7 | 1/4 (lost at 96, 121, 709 s) | 2/4 (lost at 164, 177 s) | 0/4 (lost at 122, 131, 137, 231 s) |
| 8 | 2/4 (lost at 346, 594 s) | 1/4 (lost at 143, 201, 212 s) | 1/4 (lost at 153, 203, 252 s) |
| 9 | 2/3 (lost at 755 s) | 0/3 (lost at 184, 230, 361 s), 1 timeout | 0/3 (lost at 85, 147, 415 s) |
| 10 | 2/4 (lost at 232, 577 s) | 2/4 (lost at 642, 4860 s) | 0/3 (lost at 102, 138, 836 s) |
| 11 | 2/4 (lost at 330, 1097 s) | 0/3 (lost at 306, 333, 450 s), 1 timeout | 1/3 (lost at 269, 862 s) |
| 12 | none | 0/1 (lost at 669 s), 3 timeouts | none |
| **All** | **26/36** | **28/43**, 5 timeouts | **8/28**, 4 timeouts |

**81fdcf835 alone** (before #1478):
- All: Safe 26/36, Fair 26/43 with 5 timeouts, Hard 6/28 with 4 timeouts.
- Step 4: Fair 3/4, Hard 0/3.
- Step 8: Safe 2/4, Fair 0/4 (lost at 64-143 s), Hard 1/4.
- Step 10: Fair lost at 1138 s rather than 642 s, and Hard's third loss came at 154 s rather than 836 s.
- Step 12 played out the same on both builds.

**Against 12-27** (main d91e8b30e): Safe 33/36, Fair 33/46 with 2 timeouts, Hard 4/29 with 3 timeouts. Paired by step, pip and seed:

| Steps | Better (lost to won) | Worse (won to lost) | Sign-test p |
|---|---|---|---|
| 1-6 | 7 | 1 | 0.07 |
| 7-12 | 4 | 18 | 0.004 |
| All | 11 | 19 | 0.20 |

On 81fdcf835 alone, steps 7-12 were 4 better and 19 worse (p 0.003).

**What it says.**
- **The early steps got easier.** Fair step 2, the Sprawler, went from 1/4 to 4/4, and Hard step 2 from 0/4 to 2/4. Hard steps 3-4 won 4 of 5, against 2 of 5.
- **The late steps got clearly harder,** and this survives a correction for the three rows above.
  - Safe steps 7-11 won 9/19, against 16/19 on 12-27.
  - Fair steps 7-11 won 5/18, against 12/19.
  - Fair step 9 (the Hold) went from 3/3 to 0/3, and Fair step 11 from 2/4 to 0/3.
  - Most of the new losses come early, under 400 s.
- Fair step 12 is still a wall: 0/1 and 3 timeouts.
- #1478 gave back a little on step 8 (Fair 0/4 to 1/4) and step 4 (Fair 3/4 to 4/4, Hard 0/3 to 2/3).

**Where the late slide could come from.** These are the merges between the two builds that touch `src/`. None has been tested on its own against the late steps.
- Slime fights:
  - #1454: the Sapper blasted up small; the Sporer without timed waves.
  - #1457, #1463, #1467 and #1475: the Sleeper's front holds farther off, gathers in sight, marches in slowly, and its crust wakes as a creeping blob.
  - #1458: where the front's holders gather (count pass).
  - #1463 also makes the Sprawler smell from 10.
  - #1472: the Dozer has no raid clock.
- The bot: #1455 and #1460 (Blasts), #1471 (Torch first), #1473 (no Blasts for the Sleeper).
- #1469: the old timed shield deleted.

The 4150ece44 curve will show how much of the slide #1479 wins back, since its fix is aimed at the Sporer on steps 7-8.

**Flags from the sweep's check.**
- 9 games ended in timeouts. Hard step 5 timed out on all 3 of its games, and Fair step 12 timed out 3 times.
- No soft locks, and no economy trap of 120 s or more.

Raw rows (every column of both sweeps): [raw-rows.md](raw-rows.md).
