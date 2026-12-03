# Planet generation review (2026-12-03)

Scott, 22:15Z: "do a review of our world/planet gen and how to improve it.
Make it look better. Add more variety between planets. Think outside the
box." Page: [Planet Variety Review](https://claude.ai/artifact/RSjzESrL1nR68kmerh2efq)
(copy: `index.html` and the JPEGs here). Main at 1f43325, software Vulkan in
the cloud: looks only, no GPU timing.

## Findings

1. **Every run walks the same biome order.** The biome follows the step's
   place on the eight-planet curve plus the pip's offset (`run::map_depth`,
   `run::curve_depth`, `Pip::offset`), rounded. On twelve steps, Fair plays
   meadow, barrens, fen, fen, valley, valley, jungle, jungle, highlands,
   caves, caves, core: four biomes twice in a row. Safe plays each of
   meadow to highlands twice. Hard plays caves on steps 6 to 11 (curve 6.7
   to 9.9, capped at the caves, depth 7). Across runs the order never
   changes; only the dials vary.
2. **Seeds of a biome look alike from above** (`map=planet:D:S`, seeds 1-4,
   `biome-seeds.jpg`): barrens are diagonal pale bands, the valley one river
   down the middle, highlands a maroon grid of ridges, caves a navy maze.
   Every planet has one layout: the landing at one end, the nests in a rock
   bowl at the other, small cyan crystals spread evenly. No landmark.
3. **The ground is flat at play zoom.** The look field's elevation byte is 0
   on every map (`world::look`, 11-11 ruling: no drawn-only relief), so the
   only depth is a rock bevel and a 1.6-cell shadow. Highlands, caves and the
   home world read as flat navy or maroon washes; the caves are lit from
   above like a meadow; the home world reads as a purple meadow.

## Mock-ups (not on main)

- **Each planet its own light** (`raw/planet-light-mock-view.patch`, run
  with `LARDER_VIEW_WGSL`): a sun colour, a sky tint in the shadows and a
  sun height a biome; long shadows traced from rock, crystals and the
  slime's height; bare ground darker where the moisture field is damp.
  Tried first: the rock shadow inside `terrain_over`'s near test, which cut
  it off at the cell boundary in stair steps; and sun colours not
  normalised to luma, which lifted the barrens' ground above its rock.
  The mock reads the rock 22 times a pixel; a real build traces once a cell.
- **Caves lit by their own light** (same patch): crystals light a cyan pool
  by their charge, the slime's trail a warm glow, rock and floor dark
  between; the slime itself stays lit. The first try darkened only the
  ground, and full-cover rock (drawn by `base`, not `terrain_over`) stayed
  grey and read brighter than the floor.
- **Crater, islands, canyon** (`raw/planet-mock-levelgen.patch`,
  `PLANET_MOCK=crater|island|canyon`, unchecked): a post-pass on a built
  planet in ground the engine already plays. Big rock areas (the canyon's
  walls) read as one flat grey.

## Ideas

Ranked on the page: (1) each planet its own light with lit caves, and the
biome rolled per star-map planet from banded pools with no repeats; (2) map
shapes and landmarks; (3) the home world made of slime and depth
corruption; (4) a new planet kind (storm, ice), then height if wanted.
Outside the box: planets carved by a slime model at generation, ruins of a
lost run, habitats per slime, moons between steps, the slime's network
between planets, day and night as light. Scott's pick is asked on a card.

## How

`raw/film_run.sh` (run seed 11, steps 1-12, `at=3`; the whole-map strip
re-filmed at `at=12`), `raw/film_biomes.sh`, `raw/film_mock2.sh` (base and
mock, `centre=squad,4`, the same game each side), `raw/film_shapes.sh`,
`raw/make_imgs.py`.
