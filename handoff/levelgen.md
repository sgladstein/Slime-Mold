# Handoff: procedural planets (levelgen), 2026-11-17

This area is the roguelike run's generated levels, from the thread "Generate
roguelike levels procedurally", which started 2026-11-14. The wiki page is
[`wiki/world/planets.md`](../wiki/world/planets.md) and holds the full
history with links to every report.

## What it owns

- **`src/mould/levelgen.rs`.**
  - `level(seed, depth) -> Map` and `planet(seed, depth)` (name, biome, size).
  - Eight biomes in a set order (Meadow ... Caves, then the core world, which
    is 8th), each rolled on four dials (openness, water, soil, crystal pattern).
  - Every planet is checked before play (`check`). A failed check retries, and
    an open-plan `fallback` is the last resort.
  - Results are pure, with no platform maths, and pinned by the tests
    `planets_are_pinned` and `every_dial_is_pinned`. Re-pin only when a change
    means to move a planet, and say so in the commit.
- **The walking-map cache** in `src/mould/larder_world/paths.rs`:
  `distance_map`, `MapBuild` (built a slice a step, `MAP_POPS`), `map_for`,
  `pump_maps`, `trim_maps` and `stale_maps`. `MAP_NEAR` is 12 dish cells
  (#382). How soldiers move over these maps is not this area. That code is
  `steer.rs`, `walk`, `guide` and `squads.rs`, from the squad movement rework,
  #392.

## State: everything merged, no open PRs or branches

- **Planets.**
  - Map fixes #323, front doors and back roads #327, fen lakes #329, caves #337.
  - Per-biome openings #345, rivers off the nests #352, cave gates off pools #355.
  - Map sharing for 200 soldiers #382.
  - All the map items from the three planet reviews are done
    ([review](../Reports/levelgen-review-2026-11-15/README.md)).
- **Tools.**
  - `cargo run --release --example planets -- seeds=1-20 depths=D out=DIR`
    writes a survey plus maps (PNG and TXT) for each planet.
  - `larder-world map=planet:D:S` plays a planet. `look=DIR hand=idle` renders
    frames (llvmpipe works in the cloud).
  - Counting scripts live in the reports' `raw/` folders: `gatewater.py`,
    `nestwater.py` and `fc.py` (false-colour layouts).
  - `examples/soldiercap` and `move_tests.rs` (`MOVE=planet8`) measure the
    map cache at 6x.

## Planet review, 2026-12-03

- The owner asked for planets that look better and differ more
  ([report and page](../Reports/planet-review-2026-12-03/README.md), PR #1155).
  Every run plays the same biome order, seeds of a biome look alike, and the
  ground is flat. His pick of what to build first was asked on a card in the
  review's thread; check it before starting the next part.
- **Each planet its own light** (the recommended first pick, built while the
  card was open): `view.wgsl`'s `planet_sun`, `planet_sky`, `planet_rise` by
  the map's flora, rock's long shadow and the caves' light worked out by the
  whole workgroup at `prep`'s start (`sky_tile`) into `mcell`'s fourth word,
  read with the material (`mat_at`, `under_sky`) in `shaded`, rock tops in
  the caves through `cave_rock`. The first build cost the 1070 0.8 to 1.2 ms
  a frame at 4K; the workgroup layout +0.60 to 0.70 ms (base 0.43-0.46, prep
  0.17-0.26); then `sky_pair` (two bytes a pixel, colours stored divided by
  their luma), merged in #1158: +0.55 ms a frame on 1:11 as merged (base
+0.41, prep +0.18), the same as before the cut, so where base's 0.4 ms
goes is still open (not ALU count, by RADV's stats; maybe registers held
through `shaded` on NVIDIA). `View::set_plants`
  turns it on (`sky`, the uniform's last row since the shields took its
  word), so the view's own tests keep the old white sun. Static stats with
  no GPU: `scripts/shader-stats/`.
- **Water from its shore** (the owner's 12-04 polish ask, his card's
  recommended first): `water_cell` in `sky_tile` gives each whole cell a
  depth from the share of water on three rings round it and of the deep
  cells on the outer two, into `mcell.z` bits 16-23; `soil_detail`'s water
  reads it bilinear (`water_depth_at`), bed at the bank to the deep colour,
  the planet's sky in swells and wind ripples (static: a moving current
  would bend "nothing drawn only"). 1070, 4K: base +0.01 to +0.24 ms,
  prep +0.03 to +0.07 (#1162). `deep_depth` is gone; `deep_at` stays for
  bridges. Before and after in the report's `built-water/`.
- **Moving rivers** (12-04, his "could water be moving?"; the water
  thread): `look::river_flow` gives each water cell a current from the
  water's shape (second moments over a 113-cell box), once a map, in the
  ground's byte 2; `view.wgsl`'s `water_surface` slides the surface along
  it (two crossfaded layers), with crest glints and bank foam; `water_t`
  in the uniform glides between steps. With real height (#1171) the way
  along a river can come from downhill (`river_flow`'s last pass). Wakes:
  a wave field in the view (`ripple` pass, `ripple_words` binding 29, two
  halves a world cell then 512 waders), pushed by soldiers on wet cells
  (`View::set_waders` from main.rs) and the slime's look thickness, drawn
  as slope light (`ripple_light`). Report
  `Reports/planet-water-flow-2026-12-04/`.
- **Trees, built (12-04, the trees thread, branch
  `claude/project-thread-gx8z9a`)**: `plant_trees` (its own function, its
  own draws `STREAM_TREES`, so nothing else on a planet moved) stands
  groves where a slow noise is high and a few lone trees, one at most a
  `map::TREE_SITE` (20 map cells; 8 at first made a crown a soldier's
  size) block, trunks `TRUNK_GAP` 14 apart, by `Grove::of(biome)`; the map's
  `tree x y r form` lines (`map::Tree`, `map::tree_form`). The dish holds
  a word a site (`BigDish::tree`, `big::tree_word`; plant block 9 on the
  GPU, words 32-35 of the plant head), `treeburn` in `engine.wgsl` burns
  them (a burning tree holds its trunk's cell at `TREE_HEAT`), and
  `view.wgsl`'s `tree_px` draws them from the 5 x 5 sites round a pixel.
  A tree the slime eats becomes form `STUMP` (13; never planted by the
  generator), drawn by `tree_stump` (12-05, the owner found the eaten
  snag looked bad); `big::tree_bare` counts it bare.
  Every planet re-pinned for the tree lines. Trees and soldiers (his card
  12-04 08:09Z, option A, same PR): `larder_world/trees.rs` (`Trunks`,
  built once from `World::trees`; `dodge_trunks` and `trunk_step` in
  `steer_all`, `under_canopy` in the turn's units), `Rules::trunk` 1 and
  `Rules::canopy` 0.25; the GPU world reads which trees are bare once a
  game second (`GpuWorld::keep_trees`, a `Gather` of the site words), and
  `view.wgsl`'s `canopy_on` lays the crown over a soldier under it. Tests
  in `tree_tests.rs`. Since the relief (12-04, same thread): a tree's shadow
  falls on the land, longer down a slope away from the sun and shorter up
  one, and a crown higher up the hill draws over one below it
  (`tree_one`, `land_at`). Open: the 1070 cost of the tree draw is not
  yet timed.
  [Report](../Reports/planet-trees-2026-12-04/README.md).
- **Natural trees (12-04 pm, branch `claude/project-thread-wu17l2`)**:
  the owner found them "too evenly distributed ... a uniform shiny
  floating canopy on a stick". `plant_trees` now puts a trunk anywhere in
  its site, bites a grove's edge with a finer noise (`bite`), opens
  clearings (`glade`), gathers lone trees into copses, and skews sizes
  small with one in ten a giant in a deep grove. He picked C, airy
  (17:29Z): `tree_one` draws clumps from `tree_clump`/`tree_layout`, the
  shadow is the same clumps at most 0.85 r off and never on a crown,
  crowns are laid over the slime (`SLIME_UNDER_CROWN`), and a building
  placed over trees clears them (`Game::clear_trees_under`,
  `World::clear_trees`, `Engine::put_tree_words`). Then (his 18:55Z
  note) each biome its kinds: forms 8-12 (birch, palm, bush, cypress,
  caps), the form 4 bits of the tree word and the variant 3, picked in
  patches by `Grove::of`'s `kinds` and a slow noise; crown polish in
  `tree_one` (clump shades, creases, a grove's green, `tree_frond`,
  `cap_spots`). Open: the 1070 cost of the kinds is untimed.
  [Report](../Reports/trees-natural-2026-12-04/README.md).
  Slime and trees (his 20:39Z note, "Slime under the trees looks weird"):
  crowns shade the slime (`tree_slime`, `SLIME_TREE_SHADE`) and cover it
  whole (`SLIME_UNDER_CROWN` 1). His card (21:25Z) picked C, built:
  `treeburn` (Enemy lane's `engine.wgsl`, that pass only) kills a leafy
  tree to a `SNAG` with `TREE_EAT_N` 7 walkers on the 25 cells round its
  trunk, `TREE_EAT_P` a plant step; it runs fire or not; `big::tree_bare`
  counts snags bare; the view browns a crown by the slime's depth at its
  trunk (`TREE_WILT_*`).
  [Page and report](../Reports/slime-trees-2026-12-04/README.md).
- **Real height, 12-04** (his card at 07:00Z: height changes play, not
  looks only; [report and page](../Reports/planet-height-2026-12-04/README.md)).
  - `levelgen::relief(p, &map)` gives every generated planet a height field,
    `Map::height` (u16 a map cell, 65535 = `HEIGHT_FULL` 128 map cells; not
    saved, so designed maps stay flat). The land rises toward rock, falls to
    water, climbs in terraces on the vale and hills part, and tilts across the
    landing-to-first-nest line so rivers fall one way; rock gets a spine along
    its middle. A level pad 48 map cells round the landing. Each biome's
    dials are a `Lie` (hills, their size, `Lay` Rolling, Ridged or Mesas,
    lift to rock and its reach, the vale, the tilt, the terrace step).
    Worked on a grid of 2x2 map cells and spread bilinear: 21 to 175 ms a
    planet in the cloud, once at landing. Pinned by `relief_is_pinned`;
    `the_land_rises_to_rock_water_lies_low_and_the_landing_is_level` checks
    the shape on planets 1-8.
  - The dish: `BigDish::elev` (u16 a fine cell, 65535 = `look::ELEV_FULL` 64
    fine cells), from `Map::height_fine` in `map_terrain`; empty on a flat
    map. **This is the field the Squad (slower uphill, farther sight from
    high ground) and Enemy (slime runs downhill) rules read.**
  - The look word: the elevation's high byte in byte 3, its low byte in byte
    2 on agar, rock and rubble (`look::land_bits`); walls, crystals, doors
    and water keep byte 2 for their own use. `view.wgsl`'s `land_of`,
    `land_at` read it: the soil's tone, the light on slopes, rock tops
    leaning with the land, crystals standing on it, rock's long shadow over
    the land's difference.
  - Tried and left out (dead ends): smooth hills (read as stains under a
    high sun, so terraces), the land casting its own long shadow (dark
    stripes at zoom 3), chamfer distances (octagon facets), terraced rise to
    rock (bullseye rings).
- **Rock formations (crags), 12-04 16:03Z ask** ([report](../Reports/planet-crags-2026-12-04/README.md)):
  `levelgen::crags(p, &map)` (own stream `STREAM_CRAGS`, per-biome `Crag` dials:
  tall, cliff share, ramp, round, dip, peaks, size, tiers) gives rock map cells
  a rise over the land, `Map::crag` -> `BigDish::crag` -> a rock cell's look byte 1
  (`look::RISE_STEP` 8 a fine cell; no crags = the old 3-cell `SLAB`). The view's
  `tcell` height byte now holds up to `TER_TALL` 32 cells (was 4); `terrain()`
  adds rock's rise spline and slope (`Ter::rv`, `rg`) for `terrain_top`'s light,
  beds by height (`ROCK_BED`), the slope capped at `ROCK_SLOPE`. Pinned by
  `crags_are_pinned`; shape by `rock_stands_at_many_heights_and_only_rock_has_a_rise`.
  Merged in #1180.
- **Cliffs on open land (scarps), same ask, rebuilt after his 19:11Z note** ([report](../Reports/planet-cliffs-2026-12-04/README.md)):
  the first cut (plateaus from a slow noise) stood faces on level land, "a
  blade in the air". Now `levelgen::scarps` (own stream `STREAM_SCARPS`) builds
  escarpments in the land's own height: hard beds per biome (`beds_of`: share
  of the open land's 3-97% height range, drop in map cells; none on the fen
  and caves) add a step as the land passes up through them, eased over
  `SCARP_SOFT` of height (wider in valleys from D8 flow on a 4-cell grid, and
  where the bed is soft), rims crenellated. Faces (`G_ROCK`, `SCARP_FACE`) are
  the step's sheer core (`SCARP_SHEER` 1.4); a `ramp` field (near roads,
  water, hedges, rock, and wherever repair opens one) eases the step to
  `RAMP_SLOPE`. The beds lie in `relief_with(.., false)` (the land without
  its rise to rock; with it every rock had a cliff moat). `cut_fords` runs
  first. Repair: grid flood, then the squad's exact walk (`walkable`,
  `walk_from`), a ramp where a target is cut off or its way is over a third
  longer; failsafe clears faces along the old way. All 32 planets (seeds
  1-4) pass `check` on the same attempt as with no scarps
  (`which_attempt`, ignored test). Faces are marked in `Map::crag` at
  `HEIGHT_FULL` (rise byte 255 = `look::is_face`; `crag_fine` keeps it
  whole). View (Scott's card pick A, 20:29Z): `ter_cell` rock-grey stone,
  `terrain_top` slope light capped at `FACE_SLOPE`, chutes smeared down
  the fall line (`face_noise`), lit lip, darker toward the foot, shade kept
  over 0.42; `ground_cell` scree at the foot; `sky_ray` casts from the rim;
  `land_e` tints high ground. Mock-ups B and C in
  `Reports/cliffs-from-above-2026-12-04/`. Merged in #1188 (12-05), with
  faces kept 40 cells off a crystal's rim (`keep_off`; at 12 one stood in a
  squad's places on the core world and broke
  `a_squad_crosses_planet_8_and_settles`).
- **Rock outlines as ranges, 12-05** (his 18:05Z "Kinda like a mountain
  range" and 23:01Z "still the super straight parallel edges ... still
  wallshaped"; [report](../Reports/rock-ranges-2026-12-05/README.md),
  branch `claude/project-thread-eu230o`, draft PR #1202 until his OK on
  the review page): `build_with` flags where rock may stand (`F_RIDGE`,
  `F_FRONT` at `RANGE_FRONT` 0.8 of a front's width, `F_MESA`), taper
  (`F_OPEN`), keep spurs off (`F_CLEAR`) or never go (`F_SLOT`), and
  `levelgen::ranges` (own stream `STREAM_RANGES`, a salt a call) draws the
  height: a spine on each band's crest, peaks 1.6 to 3.2 ridges apart, 2
  to 6 bent forking spurs a peak, eased off open ground, nests (170) and
  the landing (130), a thread 3-5 cells along each shut border's line,
  `tidy` (specks out, small walled pockets filled). Called again for each
  nest's rim on its own window (`RANGES_RIMS`, the ring kept whole) and
  for the pillars (`RANGES_PILLARS`, knots of lobes). The height rides in
  `Map::crag` (`LIFT_UNIT`) to `crags`, where every biome but the caves is
  `Shape::Ridge` on it (gullies on ranges' rock only). After his
  adversarial review (12-05 02:00Z): leaks fixed (391 crossable borders
  against main's 396 on the probe), pure maths only (`turn`, `root4`),
  rims and pillars ranged, ragged door and pass cuts. 27 of 32 planets
  build first try (28 on main), every check and move test passes; a core
  world takes 4.3 s to build in the cloud against 2.2 s. Open: the chutes
  and talus on steep rock in `view.wgsl` are untimed on the 1070; some
  ranges read spiky at zoom 3; fen ranges thin.
- **Cliffs, one attempt, 12-05** (his 06:19Z "too many, spots with tiny
  cliff faces, or cliff faces too close together ... One attempt to fix it
  or we drop it", 06:14Z "you cannot shoot down a cliff", 06:42Z "a rock
  wall over a river"; [page](../Reports/rock-ranges-2026-12-05/cliffs/README.md),
  same branch and PR #1202): one hard bed a biome (`beds_of`), and in
  `scarps` a `thin` pass lets a face go when it spans under `SCARP_MIN_LEN`
  (72) across or over `SCARP_NEAR` (0.3) of it lies within `SCARP_GAP` (48)
  straight out from a kept face; a let-go face is softened in the step
  itself (`soften`: `step_at` eases the step toward `gentle`, the bed's step
  over the land blurred, climbing no steeper than `RAMP_SLOPE`), and a last
  pass clears any face cell left. Ramps laid over short faces never
  converged (dead end). Water: rivers clear rock within `RIVER_GORGE` (4) of
  the water and lakes clear rock (outside the caves, 100 off nests, 170 off
  the landing); a nest's rim ring skips deep water (all water cost 2
  first-try planets), its spurs and the pillars all water. Shots and sight:
  `squad::falls` lets a line pass a face cell no higher than the line's top
  plus `FACE_EYE` (a fine cell), so from the high side a bullet or a look
  goes down over the face and from the low side it stops; `Map::face_fine`
  -> `BigDish::face` -> `World::faces`; the GPU's ground word carries the
  face's height on rock (`GROUND_NO_FACE` for other rock) and the shots
  kernel's `falls` does the same. Test `a_soldier_shoots_down_a_cliff_not_up_it`
  (hills.rs). The new core world map put `a_squad_crosses_planet_8_and_settles`'
  squad by a small crystal, where a standing member whose place was round
  it shoved for 8 s against the member on the point; `steer.rs`
  `want_round` now sends a member held off the point down a map to its own
  place (Squad lane's file, told). Open: his keep-or-drop answer.
- **The day's changes as Experiments rows, 12-05** (his 15:47Z "Add all
  these changes you made today as experiments With controls to tests
  different combinations"): `levelgen::Gen` on `Planet` (`bands`,
  `cliffs`: `Cliffs::Few`/`Many`/`None`, `wet_rock`), set by the window keys
  `rock_bands`, `cliffs`, `wet_rock` (`Args::gen`, `spec_with`), and
  `solid_faces` (`Map::solid_faces` after the build). Rows `rock_shape`,
  `cliffs`, `rock_water`, `shoot_down` in `build/switches.rs`, all
  `AT_LANDING`; `MOST_OFF` 14. Each old piece is the 12-04 code kept behind
  its flag (the band loop, `beds_of`'s old beds, `SCARP_HARD_SIZE_12_04`,
  no `thin`, the old door and pass cuts, discs), so all at 12-04 builds
  main's pre-#1202 maps exactly (test pins). Not wired: the endless map and
  the shop's small planet glance build with the defaults.
- **Next polish:** boulders as map things from the planet generator. Rock plates and scree as real cells
  are not built: the ridges' spine and the rise read as stone now; look
  again after his play.
- **Next, if he picks it:** the biome rolled per star-map planet from banded
  pools with no repeats (bends his 11-14 set order). The map-shape mock-up
  (crater, islands, canyon) is a patch in the report's `raw/`.

## Trees contest stack (merged 12-05)

The owner's three-team trees contest (12-04 23:05Z) landed as one stack on
his pick (12-05 04:00Z, "Merge the ecosystem work so I can play test"):

- Team B, `levelgen/ecology.rs` `grow` / `succeed`: woods placed after the
  height by damp and a short succession on the tree sites (replaces
  `plant_trees`); `finish()` runs it in `generate` and the fallback.
- Team A, `ecology.rs` `understory`: scrub thickets and tall grass round
  each wood, grass by damp, reed beds up to 20 (valley, meadow) or 34 (fen)
  map cells from water, scrub clumps on dry rises, low herbs on bare jungle
  ground. `view.wgsl`: leafy bushes (shape 5), grass coloured by
  `plant_moist` (GRASS_*), a few turning crowns (TREE_TURN, olive and rust).
- Team C, `view.wgsl` only: crown light in `tree_one`, wildflowers
  (`flowers_at`), forest floor (`wood_floor`), cattails.
- Reports: `Reports/trees-team-{a,b,c}-2026-12-04/`. 1070 (12-05, team A's
  README): trees +7 ms a frame on the valley at zoom 6, 4K; first cut is
  a tighter cull in `tree_px` (untimed); Engine and tools time it pinned.
- Reeds off wet ground wither to the sim's dry share 0.3 (`plants.rs`), so
  the outer reed beds thin over minutes; that is the sim's, left alone.
- Brush fire look (12-05, owner: "burning undergrowth or small plants is
  very fake"), `view.wgsl` only: burning plants char to dark stalks with
  glowing tips (`plant_kind_layer`), the fire block in `shaded` draws a
  ragged flame front leaned by FIRE_WIND, ember cracks in the hot char and
  sparks; burnt ground gets grey ash streaks (BURN_ASH_RGB). Same sim, same
  heat, fresh and char fields. Stills in
  `Reports/trees-team-a-2026-12-04/fire/`.

## Planets with a history (12-12, thread "Make flora a living ecosystem")

Scott's card 12-11 23:48Z picked world gen first. Built on branch
`claude/project-thread-p23i0v` ([report](../Reports/planet-history-2026-12-12/README.md)):

- `Map::damp` (map cells, 0-255): `ecology::Land.wet`, written by
  `ecology::grow`. Not saved. `plants::moisture_from_map` (called in
  `Engine::with_map`, GPU only; `big.rs` is frozen) reassigns the noise
  patches by the damp's rank, so the spread of moisture is unchanged.
- `ecology::history(biome)` -> (fires, floods, most share a fire takes);
  `Past { burnt, flood }` from `succeed`; draws from `STREAM_HISTORY` (10).
  Fires: lit at a dry wooded site, a random-order frontier, catch
  `0.8 x ring weight x fuel x dryness`, relit up to 4 times if under a
  third of its cap. Burnt sites reseed with `+2` pull and pick pioneers
  x12 (not bushes), crowns 0.9-1.1. `RECENT` rounds before the end the
  last fire; the understory makes it a grass glade. Floods: `Land::rise`
  (height over the nearest wet block) under the flood's reach and within
  48 map cells of water drown non-willows; the last flood's plain is reeds
  under 0.35 of its reach and lush grass above.
- `LARDER_HISTORY_LOG=1` prints each fire and flood while a planet is made.
- Banded scrub (`ecology::banded`, Barrens only, second PR): bands where
  the blurred height over a step of `BAND` (36) x the planet's median
  slope has phase under `BAND_ON` (0.36), bent by two slow noises, broken
  by a third, thinned on slopes over twice the median; a maze of strips
  where the slope is under about half the median. Scrub densities are a
  share of `KIND[SCRUB].cap` x `SOIL_CAP` (the load clips to them).
  view.wgsl: `Form::dense` makes the Barrens' scrub clumps follow the
  density (0.75), so a band draws as a thicket and its edge thins.
  Tried and dropped: wider bands (44 or 56, 0.42 of the step) read as
  blobs; the Highlands banded read as noise; clump 0.3 drew a scatter.
  In play nothing keeps the crust bare: scrub creeps out from the bands
  at its pace (bands still clear at 2:30).
- Burns heal in stages (in play, his card 12-12 04:04Z,
  [report](../Reports/burns-heal-2026-12-12/README.md)): engine.wgsl
  `plant`/`fire` keep a burnt cell's old kind in its kind word (bits 8-9,
  pioneer bit 10, turn-back mark bit 11, age bits 16-23); plant words 36-39
  (`Engine::set_flora`, from `Rules::flora_regrow` each turn): regrow
  chance, root sprout 0.01, pioneer pace +1, age chance `FLORA_AGE` 0.057
  (about 5 minutes, in which young grass doesn't catch). The view's
  `PlantPx::young` tints and flowers it. Off (`set=flora_regrow=0`) the
  plants run as before, so the CPU twin test is unchanged; `snap.rs` skips
  `Engine::flora` (set again each turn). Kill-ground bloom dropped (no
  visible difference). Watch: a big fire runs back over regrowth once its
  hold ends.
- Open: the Jungle's windthrow thickets; bands that stay sharp in play.

## Waiting on the owner

- **Fen moat or rock rims**: a blind A/B, with the key in
  `Reports/levelgen-fen-moats-2026-11-15/raw/ab-key.txt`. The moat
  (`Recipe::moat`) is built but off. The owner couldn't see the difference
  (11-15), so it stays off unless one side stands out in play.
- **Breather planet**: the owner chose "Wait for your playtest" (11-15). There
  is no smaller rich planet yet.
- **Looks to judge in play**:
  - the dark clay bank under a cave gate on a sill (cave seed 16, zoom 6);
  - whether a river valley with one river plays as well as one with two.

## Next steps, none started

- Twists shown before landing, and rare rescue planets (base ruins, stranded
  soldiers). Do these with the run's code (`wiki/world/run.md`).
- Coarser walking maps at 6x, for example on 2x2 blocks. When all squads are
  ordered at once, the 8 new maps queue for about 3 s
  ([report](../Reports/map-sharing-2026-11-16/README.md)).
- The pins have never been run on Windows. A planet built on Windows should
  match one built in the cloud.
- `wiki/world/planets.md` is over the wiki's 12 KB cap and should be split
  (the lint warns).

## Notes for whoever picks this up

- Set slime ("bulwark", #413, off by default) and doors (#395) both change
  `standable_cells`. The bulwark calls `stale_maps` at most every 5 game
  seconds, and only after 16 or more cells change. Making every map stale
  more often than that never lets the queue drain at 6x: one map takes 6-7
  steps, and up to 34 are cached.
- When a planet change moves the queue, the usual clash is two appended
  lines in `Reports/README.md`, `Reports/pages.md` or `Reports/dead-ends.md`.
  Merge main, keep both lines, then label the PR `queue` again.
