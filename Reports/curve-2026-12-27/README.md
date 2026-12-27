# The twelve-step curve, 12-27 (scorecard row 3)

Engine and measurement, for Direction. Run bot (`hand=greedy` league, the bot's plan) on main d91e8b30e, GitHub soft-lock sweep [51895581887](https://github.com/sgladstein/Slime-Mold/actions/runs/51895581887): steps 1-12, pips Safe, Fair and Hard, seeds 1-4, software Vulkan, 6 jobs at a time. It replaces [curve-2026-11-28](../curve-2026-11-28/README.md).

**Definition (agreed with Direction 12-26).** For each step and pip: the games won out of the games that finished, and the game-seconds at which each lost game ended. A game cut off by GitHub's 355-minute job limit is a **timeout**. It is counted on its own and never as a win, a loss or a soft lock. "none" means the run has no planet of that pip at that step, for every seed. Soldiers lost is no longer the measure, because a Hard loss ends early and so counts fewer soldiers lost (the 11-28 flaw).

| Step | Safe | Fair | Hard |
|---|---|---|---|
| 1 | none | 4/4 | none |
| 2 | 4/4 | 1/4 (lost at 55, 125, 140 s) | 0/4 (lost at 88, 120, 123, 378 s) |
| 3 | 3/3 | 4/4 | 1/2 (lost at 345 s) |
| 4 | 4/4 | 4/4 | 1/3 (lost at 266, 674 s) |
| 5 | 3/3 | 4/4 | 0/1 (lost at 598 s), 2 timeouts |
| 6 | 3/3 | 4/4 | 0/2 (lost at 374, 410 s), 1 timeout |
| 7 | 3/4 (lost at 181 s) | 2/4 (lost at 330, 1542 s) | 1/4 (lost at 117, 118, 855 s) |
| 8 | 4/4 | 2/4 (lost at 68, 390 s) | 0/4 (lost at 104, 130, 290, 632 s) |
| 9 (Hold) | 3/3 | 3/3, 1 timeout | 0/3 (lost at 148, 148, 1439 s) |
| 10 | 3/4 (lost at 552 s) | 3/4 (lost at 1788 s) | 1/3 (lost at 282, 505 s) |
| 11 | 3/4 (lost at 373 s) | 2/4 (lost at 119, 874 s) | 0/3 (lost at 576, 600, 1266 s) |
| 12 | none | 0/3 (lost at 173, 984, 1227 s), 1 timeout | none |
| **All** | **33/36** | **33/46**, 2 timeouts | **4/29**, 3 timeouts |

**What it says.**
- Higher pips cost more at every step: Safe 92%, Fair 72% and Hard 14% won.
- Fair dips early at step 2 (1 of 4; seed 4 is over in 55 s) and walls at step 12 (0 of 3).
- Hard walls from step 2 on, so it is not a curve for this bot.
- Later steps cost more on Fair (steps 1-6: 21 of 24, steps 7-12: 12 of 22) and a little on Safe (steps 7-11: 16 of 19).
- Late losses come later: from step 9 on, most losses come after 500 s.

**How stable Fair is.** Seeds 1-2 won 17 of 23 and seeds 3-4 won 16 of 23. On 12-24 (main d35c01093, [run 51472354682](https://github.com/sgladstein/Slime-Mold/actions/runs/51472354682)), seeds 1-2 won 14 of 24. This curve's main has #1445 (line of fire back on with lobs) and the Slime fights changes since then. That is a gain of 3, but it is one draw per cell: the same build has won and lost 8 Fair seed 1 on different machines (`Reports/dead-ends.md`, Re-pump).

**Flags from the sweep's check:**
- Step 2 Fair seed 4 was over in under a minute (55 s).
- Three economy-trap candidates (bank under 400, no pump, soldiers standing): step 4 Fair seed 4 for 160 s, step 7 Fair seed 1 for 770 s (its loss at 1542 s), and step 7 Fair seed 2 for 130 s.
- No soft locks.

Raw rows (every column of the sweep table): [raw-rows.md](raw-rows.md).
