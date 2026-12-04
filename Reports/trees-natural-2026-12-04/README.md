# Trees that look natural (2026-12-04, afternoon)

The owner, 12-04 16:32Z, after playing with the trees of
[planet-trees-2026-12-04](../planet-trees-2026-12-04/README.md): "trees
still look bad. They are too evenly distributed, they look like a uniform
shiny floating canopy on a stick."

Page: https://claude.ai/artifact/WLmpPp97pXjU6tkL22Eesr (source
`page/index.html`): seven views of five planets, each flipped between
today, the new placement with today's crowns, and crown looks A, B and C.

## Why they looked that way

- **Evenly spread.** `plant_trees` stood one tree in each 20-map-cell site
  where the grove noise was high, three in four of them, the trunk kept
  3 to 16.5 cells into its site: a planted grid. Sizes came from one
  uniform draw, so a grove was one size.
- **Floating on a stick.** The crown stood twice its width high, so its
  shadow fell a crown's width off with the trunk's shadow as a thin line
  between them: a lollipop on the ground.
- **Shiny and uniform.** A paler highlight on every sunlit leaf tip, seven
  near-equal leaf masses in a ring round the trunk (a rosette), and one
  green per form.

## Art review (what a wood looks like from above; what games do)

Trees clump (seed falls near the parent); a wood's edge is ragged with
outliers, and its heart has clearings; sizes run from many young to a few
giants, the young at the edges; leaves are matte, a crown is lumps with
dark holes; inside a wood crowns touch and shade each other. Top-down
strategy and colony games draw a forest as a mass first, place trees by a
density noise with a second noise for gaps, keep shadows short and on the
foot, and vary size, tint and turn per tree. Sources:
[art tips for building forests](https://www.gamedeveloper.com/art/art-tips-for-building-forests),
[tree spatial patterns from aerial lidar](https://mdpi.com/2072-4292/12/4/712),
[Factorio trees](https://mods.factorio.com/mod/Trees).

## What changed

- **Placement (world gen, `plant_trees`; lands with any look).** The trunk
  anywhere in its site (half map cells 0.5 to 19.5); a finer noise bites
  the grove's edge ragged; a clearing noise opens glades in its heart; a
  copse noise gathers the lone trees into small copses (`lone` times 0.25
  to 9.25); a grove fills 97% of its sites at its heart. Sizes skewed small
  (`size` squared), smaller at an edge, and one in ten in a deep grove a
  giant (up to 1.3 times the biome's largest, capped at a site). Kept: one
  tree a site, trunks `TRUNK_GAP` 14 apart (a soldier walks between any
  two), off the landing, crystals, starts and walls. Every planet's pin
  moved (the tree lines only; the ground and plants are unmoved).
- **Look A, matte woodland (`view.wgsl` `tree_one`; recommended, built
  first while the owner picked, then replaced by C below).** The crown at 1.15 of its radius high (a
  fir 1.45, an acacia 1.0) instead of 2 to 2.3, so its shadow touches the
  foot and the trunk's line hides; the crown off its trunk by up to a
  sixth of its width; leaf masses of uneven size and reach; the folds
  darker (0.45 to 1 by sky, was 0.7 to 1); no highlight; each tree its own
  green from yellowish to bluish; the shadow narrower and ragged at two
  scales; a crown's shadow falls on lower crowns more (cover takes 0.45 of
  it off, was 0.75).
- **Looks B and C (mock-ups)**: `raw/look-b-vs-a.diff`,
  `raw/look-c-vs-a.diff`; B quantises the light into three bands with a
  thin dark edge, C draws a crown as fourteen small clumps with ground
  between.

## His pick and notes (12-04 17:29Z), built

"airy and work on the shadows, they seem to often be at an extreme angle
and placed on top of the tree. Make sure slime looks like it is going under
the tree. building through trees should remove them unless you have
another suggestion"

- **C, airy**: A's matte colour and lean kept; the crown a spray of 14
  clumps (9 for an acacia, 16 for a jungle giant) on a golden-angle spiral
  (`tree_clump`, `tree_layout`).
- **Shadows**: they had been thrown by the sun's slope and the land's,
  `hc * sl` off the crown, up to about four radii on a low-sun planet down
  a slope, so they lay across the next crowns. Now at most 0.85 of the
  crown's radius off it, in the crown's own clumps (the same
  `tree_clump`s moved down the sun, soft-edged), never on a crown (the
  ground's shadow is taken off fully under one, was 0.75 off), and the
  trunk's line drawn only for a bare or burning tree or a fir.
- **Slime under the trees**: the trees are read under the slime too (they
  were skipped where no ground showed), and at the end of `shaded` a crown
  is laid over whatever hides the ground, 0.9 of it
  (`SLIME_UNDER_CROWN`), lit as on open ground, so the goo shows only
  between the clumps.
- **Building clears trees**: placing any building clears the trees whose
  trunk stands within its footprint (`BuildRules::touch`), or a wall's
  half width, plus half the crown (`Game::clear_trees_under`,
  `World::clear_trees`, `BigDish::clear_trees`; on the GPU the site words
  are written back, `Engine::put_tree_words`, and the bare-tree gather is
  rebuilt). They go when it is placed, so calling a ghost off leaves the
  ground clear. Test `a_building_clears_the_trees_under_it`.

Frame cost, the 1070 at 4K, World detail 50%, view base pass ms (Engine
and tools ran `tree-cost.ps1`, curve-out 81ae99e9,
`reports/2026-12-04/perf-1070-tree-cost-1185/`; two rounds each):

| view | airy (f94d098) | no trees drawn | look A (main 61354a6) |
|---|---|---|---|
| jungle zoom 6 | 18.36 / 18.83 | 12.49 / 12.71 | 17.52 / 17.83 |
| valley zoom 6 | 15.31 / 15.58 | 11.98 / 12.22 | 14.81 / 15.12 |
| jungle zoom 12 | 14.40 / 14.70 | 10.12 / 10.34 | 13.65 / 13.81 |
| jungle, slime at 30 s, zoom 12 | 14.11 / 14.31 | 10.30 / 10.31 | 13.38 / 13.39 |

So the trees cost 3.3 to 6 ms of the view, airy 0.5 to 0.9 over A, and
4 ms under a sheet of slime. Cut in the same PR, with the same picture
(lavapipe stills identical but for main's own changes): a tree is skipped
past 2.2 r from its trunk (1.4 r for a crown alone), not 5.5 r, now the
shadow lies at most 0.85 r off; a clump past its widest edge reads no
noise; under the slime and for a soldier's canopy only the crown is worked
out (`tree_ground`), not the shadow, the dark at the foot or the land
reads. Timed again on the 1070 (Engine and tools, curve-out d57cfa7b,
`reports/2026-12-04/perf-1070-tree-cost-1185-v2/`; solo, 4K, detail 50,
mean of two rounds that agree within 0.4 ms; base pass, ms):

| view | cut (621454a) | no trees drawn | airy before the cut (f94d098) | trees' cost, change |
|---|---|---|---|---|
| jungle zoom 6 | 17.17 | 12.59 | 18.76 | 4.6, down 1.6 |
| valley zoom 6 | 14.75 | 12.16 | 15.50 | 2.6, down 0.75 |
| jungle zoom 12 | 13.42 | 10.28 | 14.62 | 3.1, down 1.2 |
| jungle, slime at 30 s, zoom 12 | 13.15 | 10.32 | 14.33 | 2.8, down 1.2 |

So the cut takes about a quarter off the trees (jungle zoom 6 view total
24.1 to 22.5 ms); they still cost 2.6 to 4.6 ms of the base pass at 4K.
The biome kinds (below) are not in this timing.

Frame cost: look A adds no loop and one hash per tree to `tree_one`; C would
double the leaf loop (14 masses, was 7). Untimed on the 1070.

## Polish and each biome's kinds (his note 12-04 18:55Z)

"This looks good and is passable, but do one more round of
refinement/polish to make them look better and more natural. 2) Add more
tree variety that changes based on biome." Look 7 on the page.

- Five new kinds (`map::tree_form` 8-12): birch (pale, small, 11 loose
  clumps), palm (8 toothed fronds, `tree_frond`, drooping from a bare
  stem), bush (0.45 of a tree, low and dense), cypress (narrow, tall, near
  black-green) and a clump of caps (the caves). The form now takes 4 bits
  of the tree word (24-27) and the variant 3 (28-30); `treeburn` reads
  neither.
- Each biome its mix (`Grove::of`'s `kinds`, weights): meadow broadleaf 6,
  birch 3, bush 2, fir 1; barrens acacia 3, snag 2, bush 2, palm 1; fen
  willow 4, bush 2, birch 1, broadleaf 1; valley broadleaf 3, fir 2,
  cypress 1, birch 1, bush 1; jungle giant 3, palm 2, bush 1; highlands fir
  4, cypress 1, birch 1, bush 1; caves cap 2, caps 2; core growth 3, bush 1.
  A kind is picked 0.6 by a slow noise of the place and 0.4 by chance, so
  kinds stand in patches. Sizes by kind (bush 0.45, cypress 0.6, birch
  0.75, caps 0.85, palm 0.9 of the drawn radius).
- Polish on every crown: each clump its own shade, the crease where two
  clumps meet darker, a grove sharing a cast of green (a slow noise, 0.65,
  the tree's own 0.35); an acacia a flat umbrella of 14 small clumps (9 big
  ones read as a broadleaf); a cap's spots round dots that glow a little
  pale mauve (`CAP_GLOW`; the caves' caps had gone near black, and a
  noise's blobs read as camouflage), the caps smooth rather than leafy; a
  fir's shadow at most 0.6 of its height long.
- Planet fingerprints (`PINNED`, `MORE_PINNED`) re-pinned: the kinds draw
  from the tree stream only.

Frame cost: per tree no new loop but the palm's (8 fronds, in place of a
broadleaf's 14 clumps) and the caps' spots (9 hashes, caves only); a
birch, bush or cypress has fewer clumps than the broadleaf it replaces, an
acacia 14 for 9. Not timed on the 1070.

## Rejected or open

- A tree per smaller site (10 cells, for true clumps closer than 20) needs
  `tree_px` to scan about 9 x 9 sites, not 5 x 5: three times the tree
  draw's cost. Not tried; the copse noise and full jitter give clumps
  within today's sites.
- A tree could fall (a stump) rather than vanish when built over; the
  owner asked for removal, so it vanishes.
