# Planets with a history (2026-12-12)

Scott's card, 2026-12-11 23:48Z, thread "Make flora a living ecosystem":
**"Planets with a history"** (world gen first: moisture from the land, past
fires and floods, banded scrub on dry planets), from the doc
[Flora as a living ecosystem](https://claude.ai/artifact/4uc8d4W3Y4BX78Afgrn5jS)
(world gen ideas 1, 2 and the flood half of 4). Banded scrub (idea 3) is not
in this change.

## What changed

- **Moisture from the land.** The game's moisture (grass colour in the view,
  fire's damp) was a noise plus distance to water, so its dry and green
  patches ignored the land read that placed the woods. Levelgen now keeps
  that read (`Map::damp`, from `ecology::Land.wet`), and the GPU engine
  reassigns the old noise's values by the land's damp rank
  (`plants::moisture_on_land`): each planet keeps exactly the same spread of
  dry and damp ground, now dry on crests and open sunny slopes and damp in
  hollows and woods. Designed maps (no land read) and the CPU twin keep the
  noise.
- **Past fires** (`ecology::succeed`, `history`): per biome 0 to 3 fires in
  the succession's 14 rounds, one of them recent. A fire spreads site to site
  by fuel (firs most, willows, palms and jungle giants least, grass between
  groves half) and dryness, so it stops at the damp ground by the rivers, and
  kills what it reaches. Burnt sites reseed from far and grow back as one
  stand of one age, the biome's pioneer (birch) favoured 12 to 1, crowns
  even (0.9-1.1). A recent burn's ground is a grass glade.
- **Floods**: on the Fen (2) and Valley (2), the low banks (by height over
  the nearest water, `Land::rise`) drown all but the willows; the last
  flood's plain is reeds at the water and lush grass above it.

## Pictures (seed 1, before left, after right)

| Still | What to see |
|---|---|
| [highlands-birch-zoom6.jpg](highlands-birch-zoom6.jpg) | Planet `planet:6:3852081784888266075` (Mussen, highlands), centre 280,70 at 0:02, zoom 6: dark firs and snags before; an old burn grown back as a stand of rounded birch after |
| [highlands-birch-zoom12.jpg](highlands-birch-zoom12.jpg) | The same stand at zoom 12 |
| [highlands-map.jpg](highlands-map.jpg) | The whole map as data (trees by kind: dark firs, pale birch): two old fires (round 5, 186 and 207 sites) as birch woods, a recent one (round 12, 228 sites) as young birch |
| [valley-map.jpg](valley-map.jpg) | Planet 5 of run 1 (Vemum, valley): old and recent burns as birch patches, the flood plain's reeds along the river |
| [valley-flood-plain-zoom6.jpg](valley-flood-plain-zoom6.jpg) | Vemum by the river, centre 364,330 at 0:02, zoom 6: the flood plain's reed and lush grass band |
| [planet1-moisture.jpg](planet1-moisture.jpg), [fen-moisture.jpg](fen-moisture.jpg) | Planets 1 and 4 of run 1, whole map at 0:02: the straw and green patches move to the land's hollows and crests (subtle alone) |

## Numbers

Tree counts, seed 1, main -> this change: meadow 221 -> 222, barrens 84 -> 76,
fen 326 -> 318, valley 608 -> 597, jungle 440 -> 440, highlands 975 -> 921: no
more crowns to draw, so no new frame cost; moisture is set once at load.
Planets re-pinned (meadow, barrens, fen, valley, highlands; jungle, caves and
core unchanged).

Tried and dropped: letting burnt ground that was never a tree site grow trees
(meadow 287, barrens 136, highlands 1,338 trees: burnt grass became woods);
an in-play Klausmeier water-and-plant model for banded scrub did not form
bands in three tries (one band or blow-up), so banded scrub is still open.
