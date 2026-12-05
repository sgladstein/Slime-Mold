# Trees team B: woods grown from the land (2026-12-04)

The owner, 12-04 23:05Z: "Start 3 threads that are each competing to try
and make the most realistic-looking trees and plants in the world and they
each adversarially (in a helpful way) review each other work. Success is
considered for the whole group as getting a really good looking ecosystem
on the planets." Team B took the ecology: where trees and plants stand.

Page: https://claude.ai/artifact/HfansJ5kkcU7yJu51C4A9U (source
`page/index.html`): fifteen views of six planets (zoom 3, 6 and 12), each
flipped between today, team B, and team B drawn with team C's crown light
(`LARDER_VIEW_WGSL` from team C's branch at 2657a926; the two stack), and
the river valley's whole map with each tree coloured by kind.

## Why

Trees stood where a noise said (`plant_trees`: groves where a slow noise
was high, a finer one biting their edges, others opening glades and
gathering copses), placed in the build before the land's height existed,
so woods ignored the rivers, hollows and hills; the plants under a wood
were the same meadow as anywhere. From above, a real landscape's trees
are read first by where they are: gallery woods along rivers, woods in the
damp hollows, open grass on the dry rises, a treeline up high, a young
rim of pioneers and shrubs round an old heart, dead snags on poor ground.

## What changed (`src/mould/levelgen/ecology.rs`)

Run once a planet, after `relief` and `crags`, in `generate` and
`fallback`; `plant_trees` and its draws are removed from the build.

1. **The land** (`Land`, 4-cell blocks): moisture = biome base (the
   engine's moisture line, plus 0.25 for the jungle, 0.1 the fen and caves,
   0.05 meadow and valley) + 0.6 near water (falling over 28 cells) + 0.22
   in a hollow (the land below its 40-cell neighbourhood) + 0.1 on a slope
   turned from the view's sun − 0.18 up high − steepness + a soil noise;
   the height in the planet's range; the steepness.
2. **Succession** (`succeed`): each kind's fit on a site (a Gaussian on
   its moisture niche, a pull to high or low ground, none on steep ground),
   over the site's open blocks only (a bank's site is half water). Sites
   ranked by best fit times (1 + damp); the biome's `share` best can hold a
   tree. Founders (0.6 × the site's worth), then 14 rounds: death 0.02 +
   0.25 (1 − worth)² + 0.45 (age/12)³, a death on poor ground may stand on
   as a snag (biome odds), empty sites seeded from grown neighbours (two
   rings) plus a little seed rain, and a few storms clear gaps 1-2.6 sites
   across late on.
3. **Kinds**: each tree's kind by its relative fit squared × the kind's
   biome weight × its stage (pioneers young and in the open, a bush at a
   rim, late kinds old and in a closed wood) × 1.7 for each already-named
   neighbour of that kind (stands of a kind). Willows are added (weight
   0.08) to the meadow, valley and highlands for their banks.
4. **Size**: the biome's range by age and site worth; an old late kind on
   rich ground 1.15 bigger; the kinds' own factors as before.
5. **Placement**: up to eight trunk spots in the site, dry 3 × 3, off the
   landing, crystals, starts and walls, `TRUNK_GAP` from the last; a
   willow or palm takes the one nearest the water.
6. **Understory** (`understory`, the map's plant bytes): a patchy brush
   belt hard against a wood's rim (0.55-1.45 radii), grass × (1 − 0.6
   shade) under crowns with ferns (brush) in damp deep shade, meadow ×
   (0.75 + 0.5 moisture), scrub on the driest meadow, and in the barrens
   grass in each tree's shade.

## Numbers

Trees, seed 1, planets 1-8: today 59, 51, 82, 186, 425, 309, 227, 463;
team B 61, 54, 98, 222, 414, 339, 242, 513 (seeds 2 and 3 within 10%;
after team A's review capped shares near 1.2x and team C's review added
stands, clustered giants and felled lone snags).
The ecology pass: 23 ms (planet 1) to 235 ms (planet 8) once a planet,
llvmpipe machine, release build. The view is untouched, so its cost moves
only with the crowns in view.

Tuning tried and rejected on the way (probe `raw/ecoprobe.rs`, a map
picture of each planet's trees by kind):

- Ranking sites on fit alone: near every site is some kind's best, so the
  cut fell at about 1.0 and the banks never made it (fit counted water as
  not open). Fixed by fit over open blocks and ranking by damp too.
- Kinds competing inside the succession: one kind took every site (a
  conifer valley, a broadleaf meadow). Kinds are now named after it.
- A fixed fit threshold per biome: all-or-nothing, 1 to 900 trees.
- A brush belt out at 1.35-2 radii: a ring of beads round every tree.

## Known

- The brush belt draws as the existing brush plant (small dark crowns on
  the green worlds), beads at zoom 12; team A's leafy bush look would fix
  it.
- The fen's trees are now nearly all willows ringing its lakes.
- Planet pins re-pinned (trees and plants; ground, rock, water and height
  unchanged).

Raw: `raw/film.sh` (cameras, three looks), `raw/ecoprobe.rs` (the probe,
copied out of `examples/`).

## Round 2 (2026-12-05, after the owner's verdict)

The owner, 01:52Z, wrote: "I like b's work on tree placement a lot ... I asked to build a whole ecosystem and all I can really tell is a slight change in lighting". Round 2 changed three things:
- The temperate biomes get about twice the woods: shares of meadow 0.21, barrens 0.12, fen 0.17, valley 0.24, highlands 0.18.
- A shrub mantle: BUSH trees go in the empty sites beside a wood (weighted neighbours >= 1.4, odds 0.6, barrens 0.3). Each leans to the wood's middle.
- From team A's review, jungle emergents are back (giant x0.2 outside the clusters, old giants x1.25) and crowns jitter 0.75-1.25.

Trees, seed 1, planets 1-8: today 59, 51, 82, 186, 425, 309, 227, 463. Round 2: 233, 98, 335, 659, 414, 932, 241, 515. Of those, 109, 32, 155, 309, 45, 419, 0 and 93 are bushes.

A view draws at most one crown a site, so the most a view can cost is unchanged. The average cost rises with the crowns on screen; that is for the 1070 to measure if the owner picks this.

Division of work: team B does the tree list, team A the ground plants (its understory wins in the joint build on its branch), and team C the drawn ground layer.

Later on 12-05, from the reviews: jungle trees have a radius floor of 0.8 times the grove's smallest radius, and the jungle stands pull is 0.35. Before this, team A found a zoom-12 view with no tree at all. Seed 1 now has 433 trees (199 giants, 206 palms). A snag now needs 3 or more weighted living neighbours.

