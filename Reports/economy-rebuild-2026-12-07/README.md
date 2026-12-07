# The slime and its food rebuilt from the ground up: three plans and a review

Scott, 2026-12-07 02:45Z: "If you were to rebuild the entire food economy and
slime behaviour/mechanics from the ground up. How would you do it?" Then
02:49Z: "Actually run two independent agents that also build new slime food
economy from the ground up. They can have slightly different perspectives and
then bring in a third agent to review your plan and both the other plans and
brainstorm." Thread "Find what makes slime fights fun". Nothing here is built;
no game was run (the plans' toy models are Python, in `toys/`).

Doc (all four, one tab each, with the drawing of Plan 2):
https://claude.ai/artifact/3m6N4cj4kZJjJqFmqTtRpe

## The plans

| Plan | Lens | Core idea | File |
|---|---|---|---|
| 1. Nurseries and flags | the player's side first | The slime buds only on its crystals (a per-walker sip); elsewhere it is an army spending what it carries. A pumped crystal is a flag the slime must raid to take back. Waves come from a muster field round full nurseries. | [plan-1-nurseries.md](plan-1-nurseries.md) |
| 2. Plumbing | the thread's own | Food becomes sap in the ground that flows through the slime's tubes (Tero's rule); walkers bud where sap is high, die where it ran out; no caps. | [plan-2-plumbing.md](plan-2-plumbing.md) |
| 3. One living body | the organism first | Three conserved stocks: a crystal stock that dims as it is drunk and refills (a chemostat, shared with pumps), body food, tubes. Birth needs fed, ripe (140 s cycle) and crowded; fast burn and self-digestion fade a cut part; fuel-limited lunges replace the surge clock. | [plan-3-one-body.md](plan-3-one-body.md) |

## The review, in short

[review.md](review.md), read blind. Verdict: build a hybrid led by Plan 1's
core (births only on crystals) with Plan 3's crystal stock (shared with
pumps, crystals glow with it); keep today's upkeep and withering; not yet
Plan 3's 3.3x upkeep or Plan 2's sap field. Findings that others should not
re-derive:

- Plan 2's cut verb meets two dead ends it did not cite: the cutprobe
  (11-12, a cut re-bridged within 2 s) and the Cut card count (11-17, one cut
  isolates under 2% of the slime in 21 of 22 counts). Its re-test needs a held
  gap or slow veins (the review's idea 3).
- Plan 1's steady size is 3A, not 4A (every birth burns 0.4); its size
  follows crystal area where the sip binds (#659's trap).
- Plan 3's cell cycle leaks: a rested slime regrows a 50% cut in about 25 s,
  not 118 s; 3.3x upkeep means a die-off at landing.
- All three agree: delete the counted size caps, carry back to 1, pumps and
  slime share a crystal, a pump's smell (not the CPU) draws raids, the surge
  clock goes, slow fresh ground and fast tubes.
- Next step it recommends: a two-day test of three birth cores (N: births on
  crystals; C: cell cycle and quorum; NC: births on crystals paid from a
  crystal stock) against kills stick and food-only carry 1, on Scott's 12-06
  planet 1 replay, a 50% cull and a 10-minute left-alone run; and, at no code
  cost, a re-run of the Cut card count before any supply-line work.

Scott's choice of next step was asked on a card (12-07 03:3xZ): test the
three cores first (recommended), build the hybrid now, or read and choose.
He picked the test at 03:41Z and answered the five choices at 04:20Z.

## The three-core test (12-07)

[cores-test.md](cores-test.md). Only a cell cycle makes kills stick from
the slime's own body. Births on crystals already happen at carry 1, and a
crystal stock leaves regrowth where it was. A 35 s cycle matches kills stick
on his 12-06 replay (49% regrowth against 53%), but every cycle length grew
the slime more slowly alone (8 of 8 maps), and planet 2's Sprawler died out
after a 50% cull on 2 to 4 of 4 maps. Kills stick stays. The lab keys are
kept as [cores/lab.patch](cores/lab.patch). The Cut card count re-run: in
squad play one cut strands a median 0% (idle 5.3%, largest part 5.5%).
