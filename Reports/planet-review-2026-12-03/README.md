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

## Polish what is there (2026-12-04)

The owner (12-04 01:46Z): "These are all good ideas and I want to keep
them, but half my request was to improve the look of what we already have
(water, River, rock) and small adds like trees, etc. explore in this
direction too." Up close on all eight planets (`map=planet:D:1`, at=2):
water is a flat dark fill with no surface or depth from the shore, and the
valley river's deep middle draws as a hard-edged black block (the deep
cells' square outline, blurred over one cell; also on main before the
light); rock is a smooth grey slab with a few cracks; plants are an even
carpet of dots, and nothing breaks up the ground.

Mock-ups (`raw/planet-polish-mock-view.patch` on the light branch's
`view.wgsl`, `raw/film_polish.sh`, pairs in `polish/`): water deepening
from every shore (the share of water on rings 1.5, 3 and 5.5 cells round,
and the deep cells' own wide blur) with the planet's sky in slow swells and
wind ripples; rock as Voronoi plates about 4 cells across with a rough
two-octave relief and cracks only in places, and pebbles in the 1.6 cells
outside its edge; groves of trees (by biome) and lone boulders placed by a
hash on open plain ground, each with a shadow down the planet's sun. Tried
and changed on the way: plates 1.6 and 3 cells across read as cobblestone
paving; trees scattered evenly read as confetti, so they come in groves;
the sky's swell on deep water lifted the fen's pools out of their dark
middle, so it fades with depth.

Order recommended: water (fixes a flaw on every wet planet; depth worked
out per fine cell in `prep`), rock (rock pixels only), then trees and
boulders as map things from the planet generator (the slime flows over
them, fire burns trees, later cover). Not mocked: flowers, reeds and lily
pads, cacti and bones, fallen logs, glowing cave fungi, driftwood. A moving
river current would bend "nothing drawn only", so it is left out. The
owner's pick is asked on a card.

## Built: water from its shore (2026-12-04, while the polish pick is open)

The first of the recommended polish, on by default (`view.wgsl`
`water_cell`, `water_depth_at`; the depth byte in `mcell.z` bits 16-23).
Each whole cell's depth is the share of water on rings 1.5, 3 (turned
22.5 degrees) and 5.5 cells round, smoothed and squared, or the share of
deep cells on the outer two over 16, whichever is more; worked out once a
cell by the workgroup in `sky_tile` (which now always runs, the light's
rays and crystals only when the light is on), bilinear into each fine cell.
A water pixel blends the bed (the fen's peat) to the shallow colour by
depth 0.45 and on to the deep colour from 0.35, then adds the planet's sky
(`planet_sky`, or `WATER_SKY` with the light off) in slow swells and, from
zoom 3 to 7, wind ripples (`WATER_RIPPLE`), both less over the deep.
Across the valley's river at zoom 12 the luma went from 20 at the bank and
6 in a square block to 18 and 10-12 across the middle; a meadow stream from
a flat 20 to 20 at the bank and 11-14 in the middle; ground stays 40-60.
`deep_depth` (the one-cell blend of the deep cells that drew the block) is
gone. Before and after, the same game each side, in `built-water/` (stills
at zoom 6 and 12, `raw/film_water_stills.sh`, `raw/water_pairs.py`; clips
of the river at zoom 6 and 12 and the fen at 6, `raw/film_water_clips.sh`,
`raw/water_clips.py`). On the 1070 at 4K (Engine, 12-04, detail 50, idle
squad, medians of 3, identical games; d611ad2 against 43f78c1): base +0.01
to +0.24 ms, prep +0.03 to +0.07 ms on 1:11, 1:12, the cave 11:10 and the
valley 4:1 (base itself varies 1.2 to 1.8 ms within a build, so the
largest is near the noise; the valley's river may not have been on
screen).

## Built: each planet its own light (2026-12-03, while the pick was open)

The first half of the recommended pick, on by default (`view.wgsl`
`planet_sun`, `planet_sky`, `planet_rise`, `sky_tile`, `cave_rock`; turned on
by `View::set_plants`, so the view's tests keep the old white sun). Each
biome's sun and sky colours are divided by their luma, so the value order
holds; on the slime the light's hue is taken out. Rock's long shadow
(16 terrain reads 0.85 cells apart toward the sun) and, in the caves, the
crystals' light by charge and the trail's glow (4 trail reads) are worked
out a whole cell at a time by the whole workgroup at `prep`'s start
(`sky_tile`: the rays split across threads, the crystals near the tile
listed once), then bilinear into each fine cell's material word
(`mcell`'s unused fourth), so `shaded` gets the light with the material's
own four reads. The first build kept the words in a second plane of
`tcell`, worked out by one thread in four deep in `prep` and read again in
`shaded`: 0.8 to 1.2 ms a frame at 4K on the 1070 (12-04), half in each
pass, and a cheaper ray changed nothing measurable, so the cost was where
the work sat; the rewrite draws the same pictures (mean difference under
0.07 of a level, `raw/film_light_check4.sh`). Left out from the mock-up: the slime's own long shadow (it needs
heights `prep` is still writing, so a pass of its own), and a lamp round the
squad in the caves. The look review of #1158 (12-04) tuned three things,
re-filmed on the after side (`raw/film_light_after2.sh`): cave rock to 0.30
(at 0.16 it vanished into the floor), the trail glow from seven taps to the
one under the cell (a halo wider than the slime, near the trail the owner
turned down on 11-29), and softer barrens and valley suns with the slime's
hue fully kept (the orange sun pulled the hardpan toward the slime). Before and after, the same game each side:
`built/` (stills at zoom 6 and 12, `raw/film_light_stills.sh`,
`raw/light_pairs.py`; clips at zoom 6 and 12, `raw/film_light_clips.sh`,
`raw/light_clips.py`). A greedy squad is lost in the caves by 9 s, before the
landing card goes, so the clips use the idle squad from 12 s. The
rewrite cost the 1070 +0.60 to 0.70 ms at 4K (base 0.43-0.46, prep
0.17-0.26); `sky_pair` then cut each pixel's share (two bytes, colours
stored divided by their luma; same pictures, mean difference under 0.13 of
a level on all 8 planets). As merged (43f78c1 against c489bd4) the light
cost +0.55 ms a frame on 1:11 (base +0.41, prep +0.18; the other two
planets' rounds too noisy to use), the same as before the cut: on the
1070 the cut changed nothing measurable, though RADV's static count fell
(base VALU +265 to +195 over main, 128 VGPRs throughout). Where base's
0.4 ms goes is still open.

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
