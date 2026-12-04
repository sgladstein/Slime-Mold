# Cliffs on open land (2026-12-04)

Scott, 16:03Z: "With the height are there any cliffs/sharp drops (where I
assume the soliders cannot pass. Everything looks like gently rolling
hills." There were none: the relief's steepest banks climbed about a cell a
cell. The rock half of that ask (rock with its own height) merged in #1180
([report](../planet-crags-2026-12-04/README.md)). This is the cliffs half.
Page: [Cliffs On Open Land](https://claude.ai/artifact/M2PaatRQFidGmZgudvHR6q) (copy:
`index.html`, the JPEGs and `clips/` here). Before is main at 61354a6.
Software Vulkan in the cloud: looks only, no GPU timing.

## What is built

- **`levelgen::scarps`**, in `build_with` before `check` (its own stream,
  `STREAM_SCARPS`, keyed by the attempt): plateaus where a slow noise
  stands over a line, one or two levels each a step `drop` map cells up.
  Each plateau's edge is in places sheer, a band of rock (the face) that
  blocks soldiers and slime as all rock does, with the land stepping up
  across it; elsewhere a ramp, the step spread over `drop / RAMP_SLOPE`
  (0.28) cells. How sheer an edge is runs along it in stretches (`run`),
  read at each cell's foot on the edge so it holds across the edge. A
  sheer face's rim and foot are ragged, the foot a little out over the low
  ground.
- **What stays clear**: no face across a road, a nest's door or breach, a
  hedge or gate, water, or a crystal (`keep_off`); the landing, the nests'
  bowls and the crystals stand level, off every edge (`level` discs, the
  nearest one wins); water lies on the low ground (a gorge where a river
  cuts a plateau).
- **Nothing cut off**: on a 4-cell grid walked as `walkable` walks (any
  rock shuts a cell, narrowed by one, the dish's rim shut), ground the
  landing reached before the faces must still be reached; where faces
  close off a piece over 8 cells, a face between it and the walked ground
  turns to a ramp about 70 map cells across, biggest piece first.
- **Per biome** (`Scarp::of`): meadow 8-cell steps, a third of the edges
  sheer; barrens two levels of 14, 60% sheer; valley 12, half sheer; jungle
  10; highlands two levels of 16, 60% sheer; core world two of 16; none on
  the fen (low and wet) or in the caves (their rock is walls already).
- **The rest**: `Map::scarp` holds the step a map cell with `SCARP_FACE` on
  faces; `relief` adds the step at map cells (sharp across a face) and
  leaves faces out of the rock its land rises to; `crags` leaves faces out
  of the formations and gives each a lip rising from nothing at its foot to
  2 cells at the rim. The view is unchanged: a face is rock, lit by the
  land's slope across it, and casts rock's long shadow onto the low ground.

## Numbers

Seed 1, depths 1 to 8: the share of the map that is face rock, and of the
land a step or more up.

| Planet | faces | land up | top step (map cells) |
|---|---|---|---|
| 1 Meadow | 0.21% | 70% | 8.8 |
| 2 Barrens | 1.46% | 94% | 33.5 |
| 3 Fen | 0 | 0 | 0 |
| 4 Valley | 0.18% | 56% | 14.4 |
| 5 Jungle | 0.13% | 29% | 9.3 |
| 6 Highlands | 1.32% | 60% | 36.8 |
| 7 Caves | 0 | 0 | 0 |
| 8 Core world | 1.41% | 55% | 28.7 |

Seeds 1 to 4, depths 1 to 8 (32 planets): every planet passes `check` on
the same attempt as without scarps (four take a second or later attempt,
the same four, for the same reasons). Before the repair pass, 5 of 32 took
extra attempts for crystals walled in. `plateaus_stand_behind_sheer_faces_and_cut_nothing_off`
checks every planet's faces and checks.

Cost: once a build attempt, about 10 ms on the meadow to 225 ms on the core
world (keep-off 30, distances 60, repair 47, cells 61 there). The frame
cost is none: faces are rock.

## Tried and left out

- Sheerness read where each cell stands: where its stretches ran along
  the edge, a ramp's upper half met a face's lower half, a lip with rock
  specks along it. Read at the foot on the edge now.
- Level discs applied each in turn: a crystal's neighbour across a line
  pulled it back over, and a face ran through the crystal (barrens). The
  nearest disc alone now, and faces kept off crystals outright.
- A face's lip the same height across it, and smooth rim and foot: the
  foot stood up from the low ground as a bevel too, and a face read as a
  wall laid on the land. The lip now rises to the rim and both edges are
  ragged; at zoom 3 the faces still read as thin ribbons, which the
  formations work that follows takes up.
- The repair's flood by the majority of a cell's ground, and without the
  rim: it found ways the game's walk doesn't (round faces along the map's
  edge), and three highland crystals stayed cut off.

## Files

- `raw/film_stills.sh`, `raw/pairs.py`, `raw/film_clips.sh`, `raw/clips.py`.
