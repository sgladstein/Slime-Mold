# Rock outlines as mountain ranges (2026-12-05)

The thread "Add cliffs and real rock formations". Page: [Rock Outlines As
Ranges](https://claude.ai/artifact/FHEPjHPJfqeReUKNDSBWDV) (source
`index.html` here, stills `r-*.jpg`, clips `clips/`). The earlier page of
three shapes on today's outlines, [Rock Formations Three
Ways](https://claude.ai/artifact/MkAUNUYYUqAPDC2ahPuQRz), is in `shapes/`.

## The ask

- 2026-12-04 18:05Z: "make it look like actual rock formations. Kinda like
  a mountain range".
- 23:01Z, on the three shapes (ridges, benches, tors) drawn on today's
  outlines: "ridges and some today are the best, but the biggest issue is
  still the super straight parallel edges. You are still have not gone past
  just adjusting the texture or relief profile of the original rock walls.
  They are still wallshaped." So the ridges, and the outline itself changes.

## What was built

`levelgen::ranges` draws each formation as a height map whose foot is the
outline. `build_with` no longer stands rock in a band either side of each
shut border; it flags where rock may stand (`F_RIDGE`, `F_FRONT` at 0.8 of
the front's half-width, `F_MESA`), where it must taper (`F_OPEN`: open
borders, a pass's mouth 3 ridges either side of its slot, gaps in fronts)
and where it never goes (`F_SLOT`). Then:

1. **The crest**: the band's medial axis (cells at least as deep as their
   eight neighbours). A spine stands on it as high as the band's half-width
   times a slow noise (200 cells): a saddle a quarter of it, a massif seven
   tenths.
2. **Peaks** at uneven steps along the crest, 1.6 to 3.2 ridges apart.
3. **Spurs**: two to six from each peak, alternating sides across the
   crest's direction (its crest cells' long axis), bending at each of five
   segments, half-width falling as the 0.75 power of what is left, 40% of
   them forking once.
4. Spurs eased to nothing within 60% of the distance to ground kept open,
   to the ground round each nest (170 map cells) and the landing (130); the
   foot broken by noise at 30 and 10 cells; a 3-cell thread along each
   shut crest keeps shut borders shut.

The height is carried to `crags` in `Map::crag` (`LIFT_UNIT`), and every
biome's rock but the caves' is now a ridge on it (`Shape::Ridge`): stature
times 0.12 + 0.88 (height / 16)^0.8, capped at 1.4, then the gullies. So
the crests run along each spine and spur. Benches and tors went.

## Numbers

- `which_attempt` (seeds 1-4, planets 1-8): 29 of 32 build on the first
  attempt (s3 p1, s4 p5, s4 p6 take the 2nd, 2nd and 3rd), against 28 on
  the cliffs' build. The first cut, with spurs into pass mouths and nests,
  sent 6 of 32 to later attempts ("no way round 16 wide").
- `move_tests` (22, including `a_squad_crosses_planet_8_and_settles`) pass.
- Generation: one more exact distance pass and the spurs, paid on landing.
- Frame cost: no change on the CPU; the chutes and talus on steep rock in
  `view.wgsl` (8 `face_noise` reads a steep rock pixel, the 5x5 scree search
  now also on rock) are not timed on the 1070.

## Tried and dropped (Python mock-ups on the same bands, then in the game)

- A ragged edge on today's band, eroded flanks (flow on a tent of the band),
  ridged noise round the crest: all still read as a band, a wall with a
  rough edge.
- Spurs at even steps along the crest: a comb, or thorns.
- Peaks with a round body each: beads on a string.
- Fronts at their full width: every massif on a front was a disc 50 cells
  across.
- The crest's half-width read straight off its 4-cell grid: once the rock's
  height came from this map, square terraces 4 cells across at zoom 12;
  blurred and read bilinear now.
- The rock's height from its distance in (today's crags) on the new
  outlines: big massifs read as dough at zoom 12, the relief not following
  the spurs.

## Raw

`raw/` holds the filming scripts as run against the mock-up build
(a1dba2588, which still had the `RANGES_P` and `CRAG_STYLE` tuning keys;
both are gone): `film_stills.sh` (`SPOTS` lines `tag depth x y zoom`,
before and after), `pairs.py` (side by side), `clips_before.sh`,
`clips_after.sh` (20 to 26 s every 0.25 s, camera on the squad, greedy),
`join.py` (pairs into mp4 at 4 fps).
