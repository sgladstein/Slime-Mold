# Trees from the planet generator (2026-12-04)

The owner, 12-04 06:55Z, on the planet polish mock-ups: "You did not nail
it here. Your tree/plants look like floating green clouds." The mock-up
(`Reports/planet-review-2026-12-03/raw/planet-polish-mock-view.patch`) drew
a soft four-lobed disc a hash per block in the view shader alone, its
shadow offset a crown's width off it: nothing in the map or the game, no
trunk, nothing touching the ground. This thread (split off the planet
review at his 07:01Z "should we start up multiple threads") makes trees map
things.

Page: https://claude.ai/artifact/TfvJNRA7BdiN62e8ZDXajr (source `page/index.html`) (before and after stills of every biome, a burn, a squad walking a grove at zoom 12 and 6).

## What is built

- **Placed by the generator.** `levelgen::plant_trees`, its own function
  with its own draws (`STREAM_TREES`), so no other part of a planet moved:
  groves where a slow noise is high, biggest at a grove's heart, and a few
  lone trees; one tree at most a `map::TREE_SITE` (20 map cells) block,
  trunks at least `TRUNK_GAP` 14 map cells apart, crowns 9 to 20 map
  cells (two to three soldiers across), its trunk on dry open ground (no rock, water, bridge or barren soil within
  a cell and a half), off the landing, the crystals, the slime's starts and
  soft-rock walls. Each biome its forms and sizes (`Grove::of`): oaks and a
  few firs on the meadow, acacias and dead snags on the barrens, willows by
  the fen's water, oaks and firs in the valley, giant canopy trees in the
  jungle, firs in the highlands, giant mushroom caps in the caves, purple
  trees on the core world. The map's `.txt` carries them as `tree x y r
  form` (`map::Tree`). Seed 1: 45, 38, 47, 136, 361, 245, 166 and 335
  trees on planets 1 to 8 (`every_planet_stands_trees_one_a_site_on_dry_ground`
  prints seeds 1-3).
- **Carried by the game.** The dish holds a word a site at the site's first
  cell (`BigDish::tree`, `big::tree_word`: radius, trunk's place, burn,
  form, variant, and a bit for "a tree within three sites"); on the GPU it
  is plant block 9 (words 32-35 of the plant head hold the site size and
  the burn numbers). No CPU twin (the 11-17 ruling): the CPU only carries
  the start.
- **Burnt by fire.** `treeburn`, this thread's own pass in `engine.wgsl`,
  after `fire`, a thread a cell: a tree lights when the heat in the 3 x 3
  cells round its trunk (last step's, so two trees a cell apart read the
  same heat on every GPU) reaches `TREE_LIGHT` 0.3; while it burns it holds
  its trunk's cell at `TREE_HEAT` 0.9 and burns `TREE_BURN` 0.85 of 255 a
  game tick (about 5 s); then a charred snag stands.
  `trees_burn_down_and_a_far_tree_stands` (software GPU): the three lit
  trees of a row burnt through within 20 s, the far one stood.
- **Drawn standing.** `view.wgsl`'s `tree_px` reads the 5 x 5 sites round a
  pixel (two more toward the sun, whose trees' shadows reach it) when its
  own site's near bit is set; `tree_one` draws a crown of leaf clusters
  joined by a soft max of their heights (one body with lumps), lit toward
  the sun with leaf clumps tipping the normal, darker low and in the folds;
  a tree stands about twice its crown's width, so its shadow falls clear of
  the crown with the trunk's shadow joining the two; a fir's shadow is its
  cone's wedge; the shadow is dappled and takes the planet's sky like rock's
  long shadow; burning, the leaves go to char and embers in holes and the
  limbs show; no cast shadow in the caves. Under the slime, as the plants.

## Trees and soldiers

The owner, 08:01Z: "How do trees and soldiers interact. That is going to
be crucial". His card, 08:09Z, option A of four (solid trunks, and a
canopy that hides the squad's scent): "I will give you a shot with A but I
am concerned how soldiers will walk through a grove with solid trucks. If
you can implement it and make it look natural, go for it".

- **Trees at a soldier's scale first.** Filmed with a squad, the first
  trees (sites of 8 map cells, crowns 2.5 to 4 fine cells) were a
  soldier's size, their trunks 2 to 4 fine cells apart against a soldier's
  6.9-cell figure: a solid grove would have been a hedge, and a squad
  stood on a grove as on a bush. Now sites are 20 map cells, crowns two
  and a half times bigger, trunks 7 fine cells apart or more, so a soldier
  walks between any two (`levelgen` test: every planet, seeds 1-3).
- **Solid trunks that soldiers flow round** (`larder_world/trees.rs`): a
  soldier walking at a trunk within 3.5 trunk rooms ahead turns aside, to
  the side the trunk is not on (dead ahead, right or left by its number,
  so a file splits), more the nearer and straighter ahead
  (`dodge_trunks`); a step that still ends inside a trunk's room
  (`Rules::trunk`, 1 dish cell) ends on its rim with the step's speed
  along it (`trunk_step`); where that rim is rock or another trunk the step
  goes ahead, so a trunk never holds anyone. The walking map knows nothing
  of trunks: a path runs through a grove and the soldiers find their way
  between the trees on it. Measured
  (`a_squad_walks_through_a_grove_round_the_trunks`, a grove of 154 trees,
  trunks 18 map cells apart): 16 soldiers (seeds 1, 2) and 40 (seed 1)
  arrive across it at the same game second as across open ground (12.3,
  12.1 and 11.9 s), stand still no more (0.0-0.1 steps a soldier), and no
  centre comes nearer a trunk than its room (2.00 fine cells; 0.05-0.20
  with trunks off).
- **Under the leaves.** `view.wgsl`'s `canopy_on` lays the crown back over
  a soldier under it at half its cover, so a squad in a grove is seen
  through the leaves (drawn over the crowns it walked on a hedge); every
  soldier still shows at zoom 6.
- **The canopy hides the scent.** A soldier under a leafy crown (within
  0.8 of its radius) smells `Rules::canopy` 0.25 of its own and lays no
  prey trail (`under_canopy`, in the turn's units). A burning or burnt tree
  hides nobody: the GPU world reads the site words' burn bytes back once a
  game second (`GpuWorld::keep_trees`, a `Gather` started at one readout
  and taken at the next, as the walls'; a save takes one still out).
  `a_soldier_under_a_canopy_smells_less_unless_it_burnt`.

## On the hills

Built 12-04 once the height field (#1171) was on main. Seen from straight
above, a tree on a hill stands where it stood; what the hill changes is its
shadow and which crown hides which. `tree_one` reads the land at the trunk
and where the shadow would lie on flat ground, and from that slope stretches
the whole shadow (crown, trunk and a bare tree's limbs) by `1 / (1 + g sl)`,
held to 0.4-2.2 times: longer where the land falls away from the sun,
shorter where it climbs. Two crowns that overlap sort by their tops plus the
land under them, so the one up the hill covers the one below. Planet 6
(highlands, seed 1) at zoom 12, main on the left and this change on the
right: 13,448 of 1,024,000 pixels changed by more than 8 levels; on the
jungle's dense canopy 18,668, on the flat meadow none in the near view.

![Highlands at zoom 12, before and after](hills-shadow-pair.jpg)

Cost: two bilinear land reads (eight ground words) per tree near a pixel;
untimed on the 1070 with the rest of the tree draw.

## Tried and dropped

- Sites of 8 map cells, crowns 2.5 to 4 fine cells: a soldier's size (see
  *Trees and soldiers*); grown two and a half times, 12-04.
- A crown leaning up the screen (`TREE_LEAN` 0.35) to show the trunk: the
  trunk stayed under the crown, so it read the same; dropped for straight
  down, as the rest of the world is drawn.
- The crown's shadow under itself (a tree as tall as its crown is wide):
  read as a bush. Twice as tall, the trunk's shadow shows.
- A fir's shadow as a disc on the trunk's line: read as a lollipop.
- A burnt-out tree as a stump with rings: a target mark at zoom 12.
- Clusters as separate domes (hard max): dark seams, a bunch of balls.

## Open

- Frame cost on the 1070 (Engine and tools): only pixels within three sites
  of a tree pay; the jungle (a canopy over most of the map) is the dearest.

## Files

- `raw/film_stills.sh`, `raw/film_clips.sh`: the stills and clips, main's
  `view.wgsl` against this branch's through `LARDER_VIEW_WGSL`.
- `raw/make_media.py`: the pairs and the mp4s into `page/`.
