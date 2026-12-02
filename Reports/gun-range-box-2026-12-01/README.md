# The gun range as a box of slime, 2026-12-01

Scott's ask 12-01 20:57Z ("overhaul the actual gun range ... live stats like
histograms of dps, kills, bullet range, other metrics"), 20:59Z ("just a box
with slime to kill"); design agreed 21:01Z. Page (open `index.html`):
https://claude.ai/artifact/EhCAMmewZ2XMEqJFaNgx1K. Design doc: "The gun range
and the run's live meter" (https://claude.ai/artifact/96jbSp2iX6Z4155JX7vn1b).

## What was built

- `range_box::map`: an 80 by 48 dish-cell walled box, the squad on a line 12
  cells in from the left wall, one of four shapes at 10, 20 or 35 cells
  (Lump, Charge, Mesh, Cord), meadow, barren or wet ground.
- `FightTally` (`larder_world/tally.rs`): counters by difference of the
  game's own after each step, the same set the run's meter and the shop's
  hidden test fight will read.
- The window's panel (`rangebox.rs`): five tiles, six charts, a per-shot
  table, F5 Trial (20 s, pauses on its result), F6 pin as A, F7 reset.

## Films (software Vulkan, `range=7 box=SHAPE hand=idle screen=1600x900`)

At 8 s, 20 cells, 3 soldiers, the armory's plain rifle:

| Box | Shots | Killed | Slime left |
|---|---|---|---|
| Lump, Drifter, meadow | 24 | 44 | 1,156 |
| Charge, Drifter, meadow | 25 | 186 | 1,424 |
| Mesh, Drifter, meadow | 25 | 38 | 962 |
| Cord, Trunk, barren | 26 | 41 | 1,161 |

The Charge clip (1 to 16 s): the raid leaves at 2 s, a soldier falls at
11 s, 459 killed by 16 s from 41 shots.

## Changed after the first films

- Lump: 2,500 walkers reached within 5 cells of the squad before a shot; cut
  to 1,200 and a crystal of radius 3.5.
- Charge: from the far wall the raid came in range at 11 s at every
  distance, half a Trial; its home now sits 8 cells past the distance and
  the fight starts at 1 s.
- Mesh and Cord merged into one body during a head start; they land at once.
- Soldiers on the default stance fired only at slime near them (0 shots at
  a still dummy); the box sets free fire.
- A Lump at 10 cells is cleared in 16 s (93 shots, 1,200 killed, the window
  test): a Trial now ends on a cleared box and reports its time; outside a
  Trial the box fills again.
