# Cliffs, one attempt (2026-12-05)

The thread "Add cliffs and real rock formations", on three notes from the
owner's play the same night. Page: [Fewer, Bigger
Cliffs](https://claude.ai/artifact/HGwjC5y4MMBZW9vASUdx3E) (source `index.html` here,
stills `*.jpg`, scripts `raw/`).

## The asks

- 06:14Z: "Also you cannot shot down a cliff that doesn't play right".
- 06:19Z: "The cliffs have made things worse. There are too many, spots with
  tiny cliff faces, or cliff faces too close together that is not fun and
  doesn't look good. One attempt to fix it or we drop it".
- 06:42Z: "I am playing a playtest where there is a rock wall over a river
  that doesn't make sense".

## What was measured first

Cliff faces as 8-connected parts of the generator's face cells
(`raw/zz_faces.rs`), on today's main (bc1f04b62). Seeds 1 to 4: up to 376
faces on a planet; 70 to 90% of them under 40 map cells across; nearly every
face had another within 48 cells. Seeds 6 and 7 (used in no tuning, the
page's seeds) are in the table below.

## What was built

- **One hard bed a biome** (`beds_of`; two stacked two lines of faces).
- **Thinning** (`levelgen::scarps`, `thin`): a face part goes if it spans
  under `SCARP_MIN_LEN` (72 map cells) across, or if over `SCARP_NEAR` (0.3)
  of it lies within `SCARP_GAP` (48) straight out from a kept, longer face.
  A face that goes is softened in the step itself: `soften` eases the
  bed's step toward `gentle`, the step over the land blurred, climbing no
  steeper than `RAMP_SLOPE`, so it becomes a slope, not a ramp cut over a
  face. Run before and after the connectivity repair; a last pass clears
  any face cell left.
- **No rock in water**: a river clears rock within `RIVER_GORGE` (4 map
  cells) of its water and a lake clears it (outside the caves, 100 off
  nests, 170 off the landing); a nest's rim ring skips deep water (it must
  stay whole to keep the door), its spurs and the pillars all water.
- **Down a cliff**: a shot's or a look's line starts at its first cell's
  height and passes a face no higher than that plus one fine cell
  (`squad::falls`, `FACE_EYE`); from below the face stops it. CPU
  (`shots.rs`, `paths.rs`, `tally.rs`, `squad.rs`) and the GPU's shots
  kernel (`engine.wgsl` `falls`, the face's height in the ground word,
  `gpu/mod.rs`). Tests: `a_soldier_shoots_down_a_cliff_not_up_it`
  (`hills.rs`) and `a_shot_goes_down_a_cliff_not_up_it_on_the_gpu`
  (`gpu/larder_world.rs`, software Vulkan).

## Numbers

Faces a planet, today's main against this branch, seeds 6 and 7 (the fen
and the caves have none on either):

| Planet | Today: faces | under 40 across | another within 48 | New: faces | under 40 | within 48 |
|---|---|---|---|---|---|---|
| s6 1 Meadow | 2 | 2 | 2 | 0 | 0 | 0 |
| s6 2 Barrens | 16 | 11 | 11 | 2 | 0 | 0 |
| s6 4 River valley | 16 | 12 | 15 | 1 | 0 | 0 |
| s6 5 Jungle | 26 | 26 | 22 | 0 | 0 | 0 |
| s6 6 Highlands | 70 | 52 | 60 | 3 | 0 | 0 |
| s6 8 Core world | 333 | 222 | 314 | 44 | 0 | 16 |
| s7 1 Meadow | 6 | 6 | 6 | 0 | 0 | 0 |
| s7 2 Barrens | 16 | 9 | 11 | 0 | 0 | 0 |
| s7 4 River valley | 15 | 14 | 14 | 0 | 0 | 0 |
| s7 5 Jungle | 57 | 54 | 53 | 3 | 0 | 0 |
| s7 6 Highlands | 133 | 98 | 125 | 9 | 0 | 2 |
| s7 8 Core world | 222 | 169 | 203 | 9 | 0 | 2 |

Planets built on the first try, seeds 1 to 4: 27 of 32 (28 on main, 27
before this fix). All 28 planet tests pass, re-pinned. The GPU test's
bullet down the face hit the patch below at dish y 153.5; the one up the
face hit nothing.

## Tried and not kept

- Letting short and crowded faces go by opening a ramp over them: about 70
  faces were left after every round, as a ramp on the land's terraces and
  the cut eased across a ramp's edge made new slivers
  ([dead ends](../../dead-ends.md)).
- Rims and ranges that skip every wet cell: 25 of 32 planets built first
  try, and seed 4's highlands needed attempt 6. Skipping deep water only:
  27 of 32, that planet on attempt 2. Rivers and lakes away from nests
  still clear rock of any depth. The first stills then showed a rim's spurs
  running out into a jungle lake (seed 6), so spurs stop at any water
  (still 27 of 32).

## How the stills were made

`raw/film.sh` (spots chosen by a rule before looking: the map's centre at
zoom 3; at zoom 6 the face nearest the map's centre on the new map, and on
today's map the rock nearest the centre with water both sides),
`raw/pairs.py` (today left, new right), `raw/ov.py` (whole planets from
`raw/zz_mapdump.rs`: rock grey, water blue, cliff faces red, drawn 5 cells
thick so a 2-cell face shows). Software Vulkan, for looks only.

## Experiments rows (15:47Z)

His later ask: "Add all these changes you made today as experiments With
controls to tests different combinations". Rows `rock_shape`, `cliffs`,
`rock_water`, `shoot_down` (`levelgen::Gen`, `Map::solid_faces`). Still
`switches.jpg`: planet 6 seed 6, the whole map at 2 s, today, each row's
12-04 choice alone, cliffs none, all four at 12-04, and main before #1202 on
the same seed (the last two the same map; commands in
`raw/switches-runs.txt`, each `look=... map=planet:6:6 mode=squads hand=idle
at=2` plus the `try=` keys). A planet whose build changes takes another
attempt, so its layout can move (bands here).
