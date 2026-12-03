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

## A against B at a glance (2026-12-02)

Scott's pick of the review's improvements, B first. Film `film_range_ab`
(software Vulkan, 1600x900): a 20 s Trial with the armory's rifle, F6, a
card added, the armory closed (a fresh box), a second Trial.

| Box | A: Rifle | B | Tiles (B against A) |
|---|---|---|---|
| Charge 20, 3 soldiers, + Pierce | 20 s, 1,436 killed, 122 shots | cleared in 12 s, 1,600 killed, 68 shots | kills a second +86%, shots -44%, hits a shot +44%, health lost -96% |
| Lump 20, 3 soldiers, + Standard blast | 20 s, 974 killed | cleared in 11 s, 1,197 killed | kills a second +123%, hits a shot 0.45 (-54%, grey) |
| Lump 20, 6 soldiers, + Standard blast | cleared in 15 s, 1,209 killed | cleared in 17 s, 1,193 killed | "13% slower than A", kills a second -13% |

Stills: `ab-pierce.jpg` (the whole screen, Pierce), `ab-blast-squad6-panel.jpg`
(the panel's top, both cleared). With six rifles the blast is slower: the
squad already clears a Lump, and a blast's 0.23 hits a shot wastes shots.

## Trial x5 (2026-12-02)

Improvement A: `FILM_X5=1 film_range_ab`, Charge 20, 3 soldiers, each side
on seeds 1 to 5.

| Gear | Kills a second, low / middle / high | Time to clear | Cleared |
|---|---|---|---|
| Rifle | 69 / 72 / 74 | 20 s+ each | 0 of 5 |
| Rifle + Pierce | 109 / 124 / 133 | 12 / 13 / 15 s | 5 of 5 |

Still: `x5-pierce-panel.jpg`. One seed's luck moves kills a second about
7% for the rifle and 20% with Pierce, which a single Trial cannot show.

## Toughness (2026-12-02)

Improvement D: the setup's Toughness row. `film_range_ab`, Charge 20, 3
soldiers, `planet4` (2.8 blows a walker): Rifle 739 killed and 105 health
lost in 20 s (planet 1: 1,436 and 34); + Pierce 1,600 killed, 96 lost,
not cleared in 20 s (planet 1: cleared in 12 s).

## Bigger, the far end, DPS (2026-12-03)

Scott, 04:07Z: "The gun range should be a little bit bigger. It doesn't
show DPS, only kills. This all started with DPS. The slime should always
start at the far end, we don't need an option ... I don't need an option
for squad size as I can just add soldiers through the normal HUD button,
although the reset shouldn't get rid of all of them." 04:34Z, of the
armory's "Back to the range": "Just name it The Gun Range".

- The box is 100 by 60 dish cells (was 80 by 48). Every layout starts at
  the far end, 78 cells from the line. Before anything else was built, a
  Lump put there with today's code drew no shot in a 20 s Trial (rifle,
  0 shots, 0 killed): no gun reaches 78 cells. So the squad attack-moves
  to the slime as the box begins and stands where its guns reach; the
  rifle's first shot came 5.5 s in on a Lump, 3.9 s on a Charge.
- The Distance and Squad rows are gone. A new box lands the most soldiers
  the last one had; buying two and pressing F7 lands them all (test
  `the_far_box_walks_up_reads_dps_and_keeps_bought_soldiers`).
- **DPS a soldier** heads the panel. Measured as the shop's fitted DPS was
  made: a soldier's kills a second alive from the first shot, against the
  plain starting rifle's in the same box (fought hidden, 4 ms a frame),
  times the shop's 10. The rifle against itself reads 10.0 on every seed
  (the hidden fight is the same fight), so a number differs from 10 only
  by the gear. Rejected: the area each landed hit covers (the bare
  formula's unit: a ring that grazes the slime counts whole, the error the
  fitted dials correct), and kills times a walker's blows (no tie to the
  shop's 10).

Films (`film_range_ab`, 1600x900, Rifle as A, + Pierce as B, 3 soldiers,
planet 1 Drifter, meadow):

| Box | Rifle kills a soldier-second | + Pierce | Pierce DPS | Shop's estimate (standing / walking in) |
|---|---|---|---|---|
| Lump, seed 1 | 20.05 | 25.07 | 12.5 | 22 / 38 |
| Charge, seed 1 | 26.09 | 32.47 | 12.4 | 22 / 38 |
| Lump x5, low / middle / high | 10 each seed | | 13 / 14 / 17 | |

So on these boxes the shop reads Pierce at about 1.6 to 3 times what it
does. `far-lump-pierce.jpg`: the Lump A/B result; `far-x5-pierce.jpg`:
the x5 spread with its DPS row.
