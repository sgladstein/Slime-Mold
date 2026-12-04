# Rock formations: rock with its own height (2026-12-04)

Scott, 16:03Z: "With the height are there any cliffs/sharp drops (where I
assume the soliders cannot pass. Everything looks like gently rolling
hills. The rocks are basically the same with some slight variation on top.
The current rocks are shapes but we should try to make more realistic rock
formations. These are all interesting shapes in the horizonal plane (and
generally good for base building and strategy), but are mostly uniform
height and sharp faces on all sides."

The answer then: no cliffs. The land's steepest banks climb about a cell a
cell, and every rock was one slab 3 cells tall with a thin bevel all round;
the height only tilted its top. This report is the rock half: real
formations, same outlines. Cliffs on open land come next in the same
thread. Page:
[Rock Formations](https://claude.ai/artifact/JfkBvKEjxQeh6eS3UaEyyk) (copy: `index.html`,
the JPEGs and `clips/` here). Main at 59de914 is the before. Software
Vulkan in the cloud: looks only, no GPU timing.

## What is built

- **`levelgen::crags(p, &map)`** (its own stream, so nothing else on a
  planet moves): a rise over the land for every rock map cell,
  `Map::crag` (in `Map::height`'s units), 0 off rock. On the relief's
  coarse cells (a fine cell at scale 2):
  - how far in from its edge each rock cell is (exact distance, lightly
    smoothed), and the formation's half-width near it (a 17-cell max
    filter, blurred), so a thin wall stands lower than a broad massif;
  - peaks and saddles along a formation (slow noise), and each
    formation's own stature (a slower one, 0.5 to 1.35);
  - the faces: a share of the height sheer at the edge (`cliff`), the rest
    climbing over `ramp` map cells in, varied along the face by noise;
  - the beds' tilt (`dip`): one direction a planet, so on the highlands and
    the core world a ridge is a hogback, sheer facing one way and one long
    slope to its crest the other;
  - ledges (`tiers`) on the barrens, the valley, the highlands and the core
    world; a faint broken top.
  - Per biome (`Crag::of`): meadow tors 12 tall, rounded; barrens buttes 22
    in three tiers; fen 7; valley 18; jungle 14; highlands 30 with dip
    0.85; caves 8, even; core world 32.
- **The dish and the look word**: `BigDish::crag` (fine cells, `elev`'s
  units) from `Map::crag_fine`; a rock cell's byte 1 (unused by rock until
  now) holds the rise, `look::RISE_STEP` 8 a fine cell. A map with no crags
  (the designed maps, the range box) gives every rock the old 3-cell slab,
  so they look as they did.
- **The view**: `tcell`'s height byte holds up to `TER_TALL` 32 cells (was
  4). `terrain()` sums rock's rise as a cubic B-spline over its 4 x 4 cells
  with its slope (`Ter::rv`, `Ter::rg`), so `terrain_top` lights the
  formation's own top: a sheer face is a lit or shaded band at the edge, a
  slope a wide one, capped at `ROCK_SLOPE` 1.3. Faces away from the sun keep
  0.35 of the light. The beds show as bands by height where the rock slopes
  (`ROCK_BED` 1.4 fine cells, `ROCK_BED_AMP` 0.09). Rock's long shadow
  (`sky_ray`) already added the rock's height, so tall rock casts farther.
  The bevel fades where rock meets the ground low.

## Numbers

Rock's rise over the land, seed 1, map cells (the old slab: 6, a 3-fine-cell
slab at scale 2). `rock_stands_at_many_heights_and_only_rock_has_a_rise`
checks the spread on every planet and that only rock has one.

| Planet | rock cells | p50 | p90 | p98 | max |
|---|---|---|---|---|---|
| 1 Meadow | 20,341 | 6.1 | 10.5 | 12.1 | 13.1 |
| 2 Barrens | 27,857 | 14.4 | 25.5 | 27.3 | 27.9 |
| 3 Fen | 44,468 | 2.2 | 3.9 | 4.7 | 5.3 |
| 4 Valley | 78,306 | 9.2 | 15.0 | 17.0 | 19.8 |
| 5 Jungle | 106,624 | 7.5 | 11.6 | 13.9 | 17.3 |
| 6 Highlands | 297,955 | 17.2 | 25.4 | 29.0 | 33.9 |
| 7 Caves | 1,188,651 | 7.3 | 9.5 | 10.8 | 12.5 |
| 8 Core world | 513,407 | 16.2 | 27.4 | 35.1 | 43.2 |

Frame cost:
`terrain()` reads nothing new (the rise rides in the `tcell` word it already
reads; a few multiply-adds a solid cell), and `terrain_top` adds a sine and
a hash on rock pixels; the 1070 timing is asked of Engine.

## Tried and left out

- A broken top at a fifth of the height in blocks 7 map cells across: read
  as crumpled foil at zoom 12 (kept at 0.06, 12 cells).
- The slope capped at 2.2 and no fill light: a hogback's long back went
  near black at zoom 12.
- Ledge risers over 0.3 of a tier: steeper than a fine cell holds, so they
  stair-stepped along diagonal scarps at zoom 6 (now half a tier); the
  exact edge distance's contours did the same (now smoothed).
- The rock's slope from the cells bilinear (two reads a side): faceted
  along cell lines at zoom 12; the B-spline in `terrain()` is smooth and
  reads nothing new.

## Files

- `raw/film_stills.sh` (before and after, `SIDES=after` re-films one side),
  `raw/pairs.py`; `raw/film_clips.sh`, `raw/clips.py`.
