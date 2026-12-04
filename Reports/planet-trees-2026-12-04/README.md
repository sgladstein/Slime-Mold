# Trees from the planet generator (2026-12-04)

The owner, 12-04 06:55Z, on the planet polish mock-ups: "You did not nail
it here. Your tree/plants look like floating green clouds." The mock-up
(`Reports/planet-review-2026-12-03/raw/planet-polish-mock-view.patch`) drew
a soft four-lobed disc a hash per block in the view shader alone, its
shadow offset a crown's width off it: nothing in the map or the game, no
trunk, nothing touching the ground. This thread (split off the planet
review at his 07:01Z "should we start up multiple threads") makes trees map
things.

Page: https://claude.ai/artifact/TfvJNRA7BdiN62e8ZDXajr (source `page/index.html`) (before and after stills of every biome, two clips).

## What is built

- **Placed by the generator.** `levelgen::plant_trees`, its own function
  with its own draws (`STREAM_TREES`), so no other part of a planet moved:
  groves where a slow noise is high, biggest at a grove's heart, and a few
  lone trees; one tree at most a `map::TREE_SITE` (8 map cells) block,
  its trunk on dry open ground (no rock, water, bridge or barren soil within
  a cell and a half), off the landing, the crystals, the slime's starts and
  soft-rock walls. Each biome its forms and sizes (`Grove::of`): oaks and a
  few firs on the meadow, acacias and dead snags on the barrens, willows by
  the fen's water, oaks and firs in the valley, giant canopy trees in the
  jungle, firs in the highlands, giant mushroom caps in the caves, purple
  trees on the core world. The map's `.txt` carries them as `tree x y r
  form` (`map::Tree`). Seed 1: 206, 183, 173, 606, 2446, 807, 656 and 1514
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

## Tried and dropped

- A crown leaning up the screen (`TREE_LEAN` 0.35) to show the trunk: the
  trunk stayed under the crown, so it read the same; dropped for straight
  down, as the rest of the world is drawn.
- The crown's shadow under itself (a tree as tall as its crown is wide):
  read as a bush. Twice as tall, the trunk's shadow shows.
- A fir's shadow as a disc on the trunk's line: read as a lollipop.
- A burnt-out tree as a stump with rings: a target mark at zoom 12.
- Clusters as separate domes (hard max): dark seams, a bunch of balls.

## Open

- **How trees and soldiers interact** (the owner, 12-04 08:01Z: "How do
  trees and soldiers interact. That is going to be crucial"). Today they
  walk and shoot through them; only a burning tree's heat hurts them.
  Options on a card in the thread; it goes to Squad and arsenal.
- The height field (the planet thread) should lift each tree's foot and
  shadow with the ground.
- Frame cost on the 1070 (Engine and tools): only pixels within three sites
  of a tree pay; the jungle (a canopy over most of the map) is the dearest.

## Files

- `raw/film_stills.sh`, `raw/film_clips.sh`: the stills and clips, main's
  `view.wgsl` against this branch's through `LARDER_VIEW_WGSL`.
- `raw/make_media.py`: the pairs and the mp4s into `page/`.
