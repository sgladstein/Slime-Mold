# Cliffs on open land (2026-12-04)

Scott, 16:03Z: "With the height are there any cliffs/sharp drops (where I
assume the soliders cannot pass. Everything looks like gently rolling
hills." There were none: the relief's steepest banks climbed about a cell a
cell. The rock half of that ask (rock with its own height) merged in #1180
([report](../planet-crags-2026-12-04/README.md)). This is the cliffs half.

The first cut (plateaus where a slow noise stood over a line) drew him this,
19:11Z: "It looks like a cliff edge freestanding (like a blade in the air)
and the land on both side of the cliff is the same height. This should all
be coming from a real terrain map and form a realistic world-gen." So the
terrain was rebuilt as escarpments in the land's own height, and three ways
to draw a drop from straight above were mocked up on it
([Cliffs From Above](../cliffs-from-above-2026-12-04/README.md)). He picked
**A, lit from above, like rock** (card, 20:29Z).

Page: [Cliffs On Open Land](https://claude.ai/artifact/M2PaatRQFidGmZgudvHR6q)
(copy: `index.html`, the JPEGs and `clips/` here). Before is main at
66b988f. Software Vulkan in the cloud: looks only, no GPU timing.

## What is built

- **Escarpments** (`levelgen::scarps`, in `build_with` after the fords and
  before `check`; own stream `STREAM_SCARPS`, keyed by the attempt). Each
  biome has one or two hard beds (`beds_of`): a share of the open land's
  height range (its 3rd to 97th percentile, so the beds sit in the land
  that is there) and a drop in map cells. Where the land passes up through
  a bed, a step of `drop` is added, eased over `SCARP_SOFT` of height, so
  the land behind the step is always the higher. The ease widens where
  water gathers (D8 flow on a 4-cell grid after a priority flood: valleys
  cut the rims back) and where the bed is soft (a slow noise, so a rim runs
  in sheer stretches and slopes), and the rim's line is crenellated by
  noise scaled to the slope.
- **Faces**: where the step's slope passes `SCARP_SHEER` (1.4) and the
  land's with it, a map cell is a face (`G_ROCK`, flagged `SCARP_FACE` in
  `Map::scarp`; an opening drops specks). Faces are rock: soldiers, shots
  and slime can't pass them.
- **Ramps** (`ramp`, 0 to 1): the step eased down to `RAMP_SLOPE` (0.4)
  near roads, doors, hedges and water (6 to 26 cells) and near rock (12 to
  36), and wherever the repair opens one. The beds lie in the land without
  its rise to rock (`relief_with(.., false)`); with that rise every rock
  was ringed by a cliff.
- **What stays clear**: no face across a road, door, breach, hedge or
  water, nor within 40 cells of a crystal's rim, the ground a squad holds
  it from (`keep_off`; at 12 a face crossed the places of a squad of 40
  on the core world and a soldier pressed into it for 30 s,
  `a_squad_crosses_planet_8_and_settles`); the landing, the nests' bowls and the crystals
  stand level (`level` discs, holds blended by weight, each eased back over
  `PAD_EASE`, wider in a ramp: a disc's fade had made two beds' drop as
  steep as a face). The landing's hold weighs most, so its pad stays level
  with a crystal near it.
- **Nothing cut off**: a flood on the 4-cell grid, then the squad's own
  walk (`walkable`, `walk_from`, `reach`): where a crystal or nest is cut
  off or its way grows by over a third, a ramp opens where the old way
  crossed a face; a failsafe clears faces along the old way.
- **The rest**: `Map::scarp` holds the step a map cell; `relief` adds it;
  `crags` marks a face's cells at `HEIGHT_FULL` (rise byte 255,
  `look::is_face`) and `crag_fine` keeps that mark whole.
- **The look (A)**, `view.wgsl`: a face is a strip of rock-grey stone
  (`ter_cell`), lit by its real slope (capped at `FACE_SLOPE` 3, not rock's
  1.3) so a face toward the sun is bright and one away is in shade, kept
  above 0.42 of the light; chutes and buttresses down its fall line
  (`face_noise` smeared along it); a lit lip on the rim; darker toward its
  foot, with a dark seam where it meets the ground. Scree at the foot
  (`ground_cell`, a 5x5 search for a higher face); the face casts from its
  rim (`sky_ray`); high ground a little paler (`land_e`).

## Numbers

Seeds 1 to 4, depths 1 to 8 (32 planets): every planet passes `check` on
the same attempt as with no escarpments at all (`which_attempt`, an
ignored test; four take a later attempt, the same four for the same
reasons: a crystal or a nest's way round on seed 3 depths 1 and 6, seed 4
depths 4 and 5). `plateaus_stand_behind_sheer_faces_and_cut_nothing_off`
checks every planet's faces stand at a step and its checks pass.

Seed 1, the beds and the share of open land in faces:

| Planet | beds (share of range, drop in map cells) | faces |
|---|---|---|
| 1 Meadow | 0.55, 8 | 0.1% |
| 2 Barrens | 0.4 and 0.75, 16 each | 1.6% |
| 3 Fen | none | 0 |
| 4 Valley | 0.55, 12 | 0.3% |
| 5 Jungle | 0.5, 10 | 0.1% |
| 6 Highlands | 0.35 and 0.7, 16 each | 2.8% |
| 7 Caves | none | 0 |
| 8 Core world | 0.35 and 0.7, 18 each | 2.1% |

Cost: generating the 32 planets' attempts took 54.6 s against 26.8 s with
no escarpments (one thread), about 0.27 s a build attempt on average, most
on the highlands and core world; paid once on landing. Frame cost not
timed: the faces' chutes (ten noise reads a face pixel), the scree's 5x5
search on ground near hard terrain and the rim's shadow (in the sky rays,
on the rays' existing reads).

## Tried and left out

- **Plateaus from a slow noise** (the first cut): the step ignored the
  land, so a face stood on level ground with the same height either side,
  "a blade in the air" (Scott, 19:11Z).
- **Beds in the land with its rise to rock**: a cliff round every rock.
- **The nearest level disc alone**: its edge switched between discs, seams
  like a Voronoi map; holds blended by weight now.
- **The landing's hold weighed as a crystal's**: a crystal in its reach
  holding the step across a rim tilted the pad (the meadow, seed 1: 23.0
  to 23.9 map cells).
- **`SCARP_SHEER` 0.7**: a face was the step's whole flank, ribbons several
  cells wide of slope about 1.2 that read as flat asphalt with a lit
  outline. 1.4 keeps the sheer core.
- **Crags' fine cells read as the mean of four map cells**: beside a face
  the mean read as a crag 16 fine cells tall, bumps along every face's
  edge.
- **The face's shadow cast from its own land**: rays met the face at
  different heights partway up the step and the shadow fell in streaks.
  Cast from the rim now.
- **Chutes in the slope's own frame** (`dot(p, tangent)`): far from the
  map's corner a small turn of the frame swept the noise by many cells,
  drawing arcs like contour lines across the face.
- **Soil-dark faces as dark as their slope gives**: a face away from the
  sun went black, and a black band with a lit rim read as a trench.
- **Looks B and C** (mock-ups, not his pick): B, the land itself steep and
  bare with no strip, soft, a dark smudge up close; C, the wall drawn below
  the rim as top-down strategy games do, clear at every zoom but bending
  the straight-down view.

## Open

- Faces on the core world and highlands run several cells wide where the
  land under them is gentle (a step's width is its height band over the
  land's slope); at zoom 3 every face reads as a thin line with its shadow.
- Rock formations in the same language (his 18:05Z note), next.

## Files

- `raw/film_stills.sh`, `raw/pairs.py`: the stills, before and after.
- `raw/film_clips.sh`, `raw/clips.py`: the clips, 20 to 26 s, greedy hand.
