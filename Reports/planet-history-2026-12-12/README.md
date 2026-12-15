# Planets with a history (2026-12-12)

Scott's card, 2026-12-11 23:48Z, thread "Make flora a living ecosystem":
**"Planets with a history"** (world gen first: moisture from the land, past
fires and floods, banded scrub on dry planets), from the doc
[Flora as a living ecosystem](https://claude.ai/artifact/4uc8d4W3Y4BX78Afgrn5jS)
(world gen ideas 1, 2 and the flood half of 4), PR #1334. Banded scrub
(idea 3) came in a second PR, below.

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
a Klausmeier water-and-plant model for banded scrub did not form bands in
three tries (one band or blow-up); banded scrub came later from the relief
(below).

## Banded scrub on the Barrens (second PR)

`ecology::banded`: the Barrens' scrub stands in bands along the land with
bare crust between, as dryland brush does where rain runs off the crust into
the band below (tiger bush), and in a maze of strips on the flats. A band is
where the blurred height, over a step of 36 map cells x the planet's median
slope, has its phase in the first 0.36 of the step; two slow noises bend the
bands into arcs and a third breaks them; slopes over twice the median thin
them; ground under about half the median slope gets the maze. Each band is
thickest at its upslope edge. In the view (`view.wgsl`, `Form::dense`) the
Barrens' scrub clumps follow the scrub's density instead of a noise alone,
so a band draws as a thicket of thorn bushes and its edge thins.

| Still | What to see |
|---|---|
| [barrens-bands-zoom6.jpg](barrens-bands-zoom6.jpg) | Run 1 planet 2 (Munus, the Sprawler), centre 400,250 at 0:02, zoom 6, today's main left: scattered clumps; after: curving bands and strips of scrub on the crust |
| [barrens-bands-zoom12.jpg](barrens-bands-zoom12.jpg) | Centre 430,230, zoom 12: thickets in arcs |
| [barrens-bands-whole.jpg](barrens-bands-whole.jpg) | The whole planet at 0:02: the bands follow the land's contours |
| [barrens-bands-later.jpg](barrens-bands-later.jpg) | After, idle squad, centre 300,330, zoom 6, at 0:02 and 2:30 (the slime takes the squad at 2:42): the bands hold and thicken (scrub creeps out from each edge at its own slow pace, so they widen over a long game) |

Seed 1 barrens: scrub 61,203 map cells at mean density 0.41 -> 74,405 cells
(the game holds scrub to 0.5, so bands load at 0.35-0.5). No trees change.
Fire needs plants to catch (`fire_fuel`), so a fire runs along a band and
stops at the crust.

Tried and dropped: a Klausmeier water-and-plant model in a script (one band
or a blow-up in three tries); wider bands (a step of 44 or 56 cells, 0.42 of
it scrub): they turned into blobs that follow the noise more than the land;
banding the Highlands too: a mottle of scrub over their lichen that read as
noise (their slopes are steep and broken), so they keep their grass; a
looser clump (0.3) in the view kept the bands but drew them as a scatter of
small bushes at zoom 12.
