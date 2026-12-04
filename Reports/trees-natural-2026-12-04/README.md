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
- **Look A, matte woodland (`view.wgsl` `tree_one`; the recommended one,
  built while the owner picks).** The crown at 1.15 of its radius high (a
  fir 1.45, an acacia 1.0) instead of 2 to 2.3, so its shadow touches the
  foot and the trunk's line hides; the crown off its trunk by up to a
  sixth of its width; leaf masses of uneven size and reach; the folds
  darker (0.45 to 1 by sky, was 0.7 to 1); no highlight; each tree its own
  green from yellowish to bluish; the shadow narrower and ragged at two
  scales; a crown's shadow falls on lower crowns more (cover takes 0.45 of
  it off, was 0.75).
- **Looks B and C (mock-ups only)**: `raw/look-b-vs-a.diff`,
  `raw/look-c-vs-a.diff`; B quantises the light into three bands with a
  thin dark edge, C draws a crown as fourteen small clumps with ground
  between.

Frame cost: look A adds no loop and one hash per tree to `tree_one`; C would
double the leaf loop (14 masses, was 7). Untimed on the 1070.

## Rejected or open

- A tree per smaller site (10 cells, for true clumps closer than 20) needs
  `tree_px` to scan about 9 x 9 sites, not 5 x 5: three times the tree
  draw's cost. Not tried; the copse noise and full jitter give clumps
  within today's sites.
- The owner's pick between A, B and C is asked on a card; A is in the pull
  request until he answers.
