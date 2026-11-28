# The twelve-step curve, 2026-11-28 (Milestone 2, test 3)

The run bot played every step of the star map on Safe, Fair and Hard, seeds 1 to 3, on build `a4b06d73`, on the GTX 1070 PC (Engine's `pc-curve.ps1`). There were three arms, 88 games each: **scott** (the bot playing Scott's own 11-28 build, #923, now the run bot's plan, #925), main (the old plan) and kitecards. Page: [`index.html`](index.html), published at https://claude.ai/artifact/BJUJZiAz4egbnzMnrQtDnq.

**Verdict: test 3 is not met yet, and the walls are the bot's.**

- Every arm lost every game on steps 7 and 8 (Sporer), 11 (the second Grudge) and 12 (Dozer), and on Hard on every step. The one exception was a single kitecards win on step 9 Fair, seed 3.
- Later steps cost more. Soldiers lost per planet on Safe and Fair rise from 0 to 6 on steps 1 and 2, to 3 to 42 on steps 3 to 6, and to 23 to 87 from step 7.
- Fair cost scott more soldiers than Safe in 19 of 26 paired games (sign p 0.03). Hard and Fair split 11 to 11, because a Hard planet ends early.
- scott won 32, main 18 and kitecards 12. Paired against main, scott won 15 and lost 1 (sign p 0.0003), with its gains on steps 5 and 6 and on step 9 Safe. Step 9 Safe takes it about 46 minutes to win.
- Scott himself wins these planets easily (step 4 in 1:15), so a wall here is a planet the bot cannot play yet. It does not mean the planet needs to be easier.

Rows: branch `curve-out`, `curve-a4b06d73.txt` (UTF-16). `raw/parse.py` turns them into `rows.json`, `raw/table.py` makes `raw/table.json` and `raw/build.py` writes the page from `raw/page.tpl`. Engine's `scripts/curve_table.py` makes the same tables by arm.

Next: Engine films the bot on the Sporer (steps 7 and 8). Then this page is rerun with a stronger bot.
