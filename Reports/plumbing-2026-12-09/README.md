# The slime as a plumbing network: four lab tests (2026-12-09)

Thread "Find what makes slime fights fun", roadmap phase 5 (the plumbing
study). Scott 12-09 16:34Z: "Can the plumbing network be designed in a fully
simulated way between the walkers so we are not just building a separate
network/construct on top of our existing simulation ... Feel free to run your
tests first if that is most helpful." 16:29Z: "if it doesn't actually make
the game more fun or look better, then their is no point."

Lab branch `claude/plumbing-lab-1796834254` (never merged). Every run is a
replay of his 12-06 planet 1 play log (`LARDER_REPLAY`, run=1796536038:1),
4:00 long; his squad's orders replay, the slime drifts. Predictions and
scores, each written before its run: `research/slime-model/predictions.md`,
12-09 16:38Z to 17:24Z.

## Test 1: does food reach the far body by passing or by walking?

Today a cell's walkers even out their food with the eight cells round them
(`energy_flow`, 0.12 with springs; `esum` and `egain` in `engine.wgsl`).
`LAB_EFLOW` set that rate.

| Sharing | Food a walker at 1:00, by cells past the nearest crystal's rim: on / 0-8 / 8-16 / 16-32 / 32-64 | Walkers 16+ cells out at 1:30 |
|---|---|---|
| 0.12 (today) | 1.83 / 1.33 / 1.04 / 0.67 / 0.45 | 8,149 |
| 0 | 1.65 / 0.48 / 0.40 / 0.20 / 0.17 | 808 |
| 0.48 | blew up | |

Passing, not walking, carries the food: with no sharing everything more than
16 cells out starved within 90 s. So the walkers already are the pipes.
Today's 0.12 is at the explicit step's limit (eight neighbours x the rate
must stay under about 1), so no pipe can carry faster than today without
substeps; pipes have to slow the sharing elsewhere.

## Tests 2 to 4: pipes that grow with the flow (Tero's rule)

A pair of neighbouring cells shares at 0.12 x their pipe conductance: the
lower of the two cells' (or the mean, `LAB_PIPE_MEAN`), each `LAB_PIPE_MIN`
plus its pipe mark, capped at 1. Each walker adds its share of its cell's
flow vector (`body` blocks 2-3); the field pass smooths it over 1 s and the
mark follows its length over 10 s (germ blocks 10-12): linearly (test 2) or
switch-like, s^g / (K^g + s^g) (tests 3-4, Tero et al. 2007's f(|Q|)).
`LAB_PIPE_PNG` writes the stills.

| Arm | 2:00 pipe share (conductance >= 0.75) | 2:00 ring cv round the big crystal | 4:00 slime (squad's kills) |
|---|---|---|---|
| today | | 0.05 (the flow itself) | 6,839 (21,932) |
| floor 0.25, linear (A 30) | 21% | 0.04 | 15,522 (18,605) |
| floor 0.25, switch-like g 2 | 29% | 0.03 | 12,576 (20,227) |
| floor 0.25, switch-like g 4 | 26% | 0.04 | 12,602 (19,919) |
| floor 0.05, g 4, lower pair | 0.2% | 0.73 round a mark near 0 | 8,535 (13,767) |
| floor 0.05, g 4, mean pair | 4.9% | 0.91 round a mark near 0 | 6,785 (15,075) |

(Ring cv: the pipe mark's mean in 32 sectors 4-16 cells past the rim of the
crystal with the most body there, and the spread between sectors over their
mean. An even ring is low.)

![Pipe mark and food at 2:00: today, test 2, test 3, test 4](pipes-tests-2-4.png)

What it shows: with floor 0.25 the pipes lie as an even ring round each
crystal, where all its food leaves at once, fading outward; the packed body
round the big crystal stays one disc. With floor 0.05 the body starves to
about a third by 2:00 and six stubs a few cells long sit on the crystal's
rim along the grid's directions. In no arm did walkers on a pipe hold more
food than walkers off one at the same distance. Pipe patches lay only on the
bridges between two crystals.

**Why.** Every walker eats, so the food crossing each ring round a crystal
is set by the walkers beyond it. A cell that conducts better flattens its
own food slope and carries the same food, so nothing feeds back. Veins need
the food to have somewhere far to go: bridges, tendrils, far targets.

**Verdict: parked** (a dead end; line in `Reports/dead-ends.md`). Side note,
not settled: keeping food near the crystals left the slime bigger at 4:00
(5,800-15,500 against 6,839), but the squad's kills differ by up to 8,000 in
a replay that drifts, so one replay can't say how much is real.
