# Why the Sprawler walked off its crystals and starved (2026-12-05)

Scott, 2026-12-05 06:21Z: "The sprawler seems to spend most of its time off
its crystals and seems to starve itsself to death sometimes."

## His game

Play log `2026-12-05T06-12-03Z-planet-2-8584974001928587129-...` (build
4783:bc1f04b, run 1796416614, planet 2 Yaven, the Sprawler, landed 10,867
on crystal 0, r 20, 1,047 cells). The squad stayed 200 units away
for the first 2:30. Crystal 0's covered cells (play log `crystals` lines):
451 at 0:10, 147 at 0:20, 52 at 0:30, 17 at 0:50, 8 at 1:00. All seven
crystals together held under 60 covered cells from 0:40 to 1:20. The slime
never grew (births about equal to withering), so his 9,761 kills took it
from 10,867 to 1 by 5:54.

## Replays (software GPU, his commands to 2:00, `LARDER_REPLAY`)

Crystal 0's covered cells and the slime at 0:20 / 1:00 / 2:00 (a
scratch `cover=` print on the replay's `sec` line). The squad's fight
drifts between arms, so cover is the measure, not the slime's size.

| arm | 0:20 | 1:00 | 2:00 |
|---|---|---|---|
| main | 32 (10,257) | 1 (8,940) | 30 (9,046) |
| `downhill=0 downhill_pace=0` | 42 | 3 | 11 |
| `downhill=0` | 35 | 6 | 19 |
| `thread_shuttle=0` | 620 | 479 | 297 |
| leash: shuttle only where `scent_in` >= 3 | 42 | 15 | 230 |
| packed: shuttle only where `packed(here)` | 436 | 432 | 272 |

The downhill lean is not the cause. The shuttle is.

## Left alone (his map, squad wiped at 0:24, `set=wipe_ends=0`, to 5:00)

The slime (crystal 0's cover) at 1:00, 2:00, 3:00, 4:00, 4:30 and 5:00,
and the mean of all crystals' covered cells a second:

| arm | 1:00 | 2:00 | 3:00 | 4:00 | 4:30 | 5:00 | mean cover |
|---|---|---|---|---|---|---|---|
| main | 10,383 (6) | 12,563 (32) | 13,908 (54) | 14,304 (36) | 12,044 (48) | 11,240 (4) | 136 |
| shuttle off | 9,203 (512) | 10,655 (253) | 13,298 (183) | 15,796 (3) | 17,217 (6) | 18,398 (52) | 330 |
| packed | 9,432 (437) | 10,980 (381) | 13,666 (156) | 16,871 (24) | 18,502 (11) | 20,287 (52) | 311 |

Main crashed from 14,473 at 4:10 to 10,717 at 4:45 with no kill. `thread_fed=1.5`
gave the same run as main to the walker: under springs the fed line is
`SPRING_FED` 0.3 whatever the tier's key says.

A second planet 2 map (run 1796057728:2, alone): main 13,035 / 17,465 at
1:00 / 2:00; off 11,728 / 14,618 / 17,936 / 20,967 / 22,921 at 1:00-5:00;
packed 11,836 / 14,901 / 18,131 / 21,133 / 21,837. That map's big crystal
sits away from the landing and every arm grows; the starving needs a map
like his. One seed each: a draw, not a census.

## Cause

`thread_shuttle` (the Sprawler's threads, Lab 11-24): a walker fed past
`thread_fed` reads the crystals' scent x -3 and walks out. With food-driven
size (12-01) the fed line became 0.3 (`SPRING_FED`) so the shuttle would not
stall, and a walker drinking on a crystal is always over it. At landing the
whole body is fed, so it pours off its own crystal in 10-20 s and lies as a
ring round it (still below). Since food now sets the size, a body off its
crystals has no income: it holds even at best and the squad's kills, or a
mass hunger, wear it down.

## Fix (built, PR on branch `claude/project-thread-xkd71l`)

A fed walker reads the scent backwards only when every cell round it holds a
walker (`packed`, the stream's test). The walkers squeezed out of a full
crystal still walk out along the lanes, and come back up the scent when
hungry; a walker with a free cell beside it eats where it is. The body sits
on the crystal as a star of thick spokes (stills, 1:00, left main, right
packed): [near](base-vs-packed-060s-near.jpg), [whole map](base-vs-packed-060s-all.jpg).

Rejected: the smell leash (above: cover fell as fast, the outward lean
starts on the crystal itself); the shuttle off (works, loses the two-way
thread traffic, the Sprawler's look since 11-24).
