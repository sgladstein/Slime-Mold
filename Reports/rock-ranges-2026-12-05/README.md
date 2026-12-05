# Rock outlines as mountain ranges (2026-12-05)

The thread "Add cliffs and real rock formations". Pages, newest first:

- [Fewer, Bigger Cliffs](https://claude.ai/artifact/HGwjC5y4MMBZW9vASUdx3E) (source and
  notes `cliffs/`, [README](cliffs/README.md)): the one attempt at the
  cliffs on the owner's 12-05 06:19Z note, with rock out of the water and
  shots down a cliff.
- [Rock Ranges Reviewed](https://claude.ai/artifact/T8yjibdm2kFZ3fVAsQayob) (source `review/`): the version
  after the owner's adversarial review, on seed 2 (every planet but the
  caves) and seed 5 at spots picked by rule.
- [Rock Outlines As Ranges](https://claude.ai/artifact/FHEPjHPJfqeReUKNDSBWDV)
  (source `index.html` here, stills `r-*.jpg`, clips `clips/`): the first
  version, seed 1 at hand-picked spots; superseded.
- [Rock Formations Three
  Ways](https://claude.ai/artifact/MkAUNUYYUqAPDC2ahPuQRz) (`shapes/`):
  three shapes on today's outlines.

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
times 0.12 + 0.88 (height / 16)^0.75, the height eased toward 1.4 times 16,
then the gullies, on the ranges' rock only. So the crests run along each
spine and spur. Benches and tors went.

After the review (below), two more calls of `ranges` with their own salt:

5. **Rims** (`RANGES_RIMS`, ridge 20, foot noise 0.5): each nest's ring is
   the band; the ring stays whole (so the bowl keeps its door and breach),
   its height at least a roof 0.6 of the way in, bent by a slow noise; the
   spurs run out from it, kept off the bowl, the roads (`F_CLEAR`: spurs
   ease off, the crest doesn't), the door and the breach.
6. **Pillars** (`RANGES_PILLARS`, ridge 11, foot 0.35): each pillar a knot
   of two to four lobes, kept whole, with a peak and short spurs, off the
   lanes, crystals, nests and landing.
7. `tidy` on every call: rock specks under 60 cells go, pockets of ground
   under 1500 cells the rock walls round are filled. The shut-border
   thread is 3 to 5 cells either side by a slow noise. A pass's slot and
   disc and a nest's door are cut with ragged sides, never smaller.

## Numbers

On the final code (after the review):

- `which_attempt` (seeds 1-4, planets 1-8): 27 of 32 build on the first
  attempt, against 28 on main (s1 p6, s3 p1, s3 p8, s4 p5, s4 p6 take a
  later one). The first cut, with spurs into pass mouths and nests, sent 5
  of 32 to later attempts. Every planet still passes `check`.
- Shut borders (the review's probe: flood the two areas a border divides,
  attempt 0, seeds 1-4): 391 borders crossable within their two areas,
  against 396 on main (20 newly, 25 no longer). Before the review's fixes
  74 more could be crossed than on main.
- Rock on the ground (seeds 1-5, every planet but the caves): 5.11 M cells
  against 4.77 M (+7%); highlands -7%, core world +20%.
- `move_tests` pass, the ignored ones too; the levelgen tests pass (the
  four pins re-pinned).
- Generation (`generate`, retries included, seeds 1-4, one thread in the
  cloud): the core world 4.3 s a planet against 2.2 s on main, the
  highlands 2.5 s against 1.1 s, the meadow 0.28 s against 0.16 s. Paid
  once when a planet is made. Cut from 5.4 s by running each rim on its own
  window and skipping cells no noise can lift to rock; the rest is the
  ranges (0.4 s a core world), the pillars (0.8 s where there are any) and
  the ridges' gullies in `crags` (0.35 s).
- Frame cost: no change on the CPU; the chutes and talus on steep rock in
  `view.wgsl` (8 `face_noise` reads a steep rock pixel, the 5x5 scree search
  now also on rock) are not timed on the 1070.

## The review (owner, 12-05 02:00Z: "Run an independent adversarial review of your work")

Two independent reviewers, one on the code, one on the look. Found, and
what was done:

- 74 shut borders crossable that main kept shut: the thread came from the
  crest (dashed where the band ran at a slant) and tapered near open
  ground. Now from each border's own line (`core`), whole to its ends.
  Routing roads over the old bands as rock was tried and dropped: it
  closed 1 border and made a highlands nest's direct way 4 wide.
- Platform maths (`sin`, `cos`, `atan2`, `powf` against the file's rule):
  replaced by `turn` (series on a quarter turn) and `root4`.
- Grooves ruled across the rims' flat tops (the roof's flat top, drained):
  rims are ranges now, gullies only on ranges' rock, and the height eases
  toward its cap instead of cutting off flat.
- Only about half the rock was ranges (rims and pillars kept the old
  shapes; meadow 16% ranges, highlands 85%): rims and pillars as ranges.
- Holes, specks and long even tubes up (holes 45k to 91k cells): `tidy`
  and the thread's width by noise.
- The page showed seed 1's best spots: the new page uses seeds 2 and 5 at
  spots picked by rule.
- The what's-new line said every formation; it now says outside the caves.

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
