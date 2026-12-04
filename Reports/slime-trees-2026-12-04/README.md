# Slime meets trees (2026-12-04)

The owner, 12-04 20:39Z: "Slime under the trees looks weird. Not sure if
we just need to change the look or slime in high concentrations should
eat/destroy the trees. It also looks weird having little bits of slime go
over the tree but in high concentration areas having trees poking out of
the slime mass is weird."

[Page](https://claude.ai/artifact/Bvg4mQF5pxuk7YqnDbPbLZ) (source in
`page/`, open `index.html`); follows
[natural trees](../trees-natural-2026-12-04/README.md).

## What was wrong

On lavapipe stills of the jungle (depth 5, seed 1, idle, 60 and 120 s,
zoom 6 and 12):

- A crown over the slime was laid on the goo with no shadow and nothing
  where it met it, so it read as a sticker on the slime, not a tree
  standing in it. The tree shadow was skipped under the slime (the 1070
  cut of #1185, `tree_ground`).
- `SLIME_UNDER_CROWN` 0.9 let a tenth of the goo show through every crown:
  thin slime tinted the leaves ("little bits of slime go over the tree").

## Options mocked up (`raw/mk.py`, view shader only)

- **A, shade the slime**: the crown's shadow on the slime, none of it
  through a crown. Every tree stays.
- **B, slime swallows trees**: A, and where the slime is thick at the
  trunk the crown sinks into it, a dim green shape through the goo; back
  when the slime leaves. Look only.
- **C, thick slime eats trees** (recommended): A, and slime lying thick on
  a tree wilts it, leaves browning and thinning, to a bare snag. The
  trunk stays (soldiers still steer round it) but hides nobody. A rule in
  the slime engine's tree pass (`engine.wgsl`, Enemy lane): a wilt count
  per tree from the slime on its trunk. In the mock-up "thick" is the
  slime's depth at the trunk now (`film_th` 0.25 to 0.55), not how long
  it has lain.

## His pick: C (card, 21:25Z), built

- `engine.wgsl`'s `treeburn` (the Enemy lane's file, this pass only): a
  standing leafy tree with at least `TREE_EAT_N` 7 walkers
  (`enemy_occ`) on the 5 x 5 cells round its trunk dies, a chance of
  `TREE_EAT_P` 0.011 a plant step (15 a game second, so about 6 s held on
  average), to a snag: its form becomes `SNAG`, its trunk and radius stay.
  Memoryless, as the tree word has no bit spare for a count.
- `treeburn` now runs whenever the dish has trees, not only once a fire has
  been lit (`Engine::plant_passes`); with no fire the heat reads 0. The
  bare trees' read (`keep_trees`) likewise.
- `big::tree_bare`: a snag is bare (hides nobody), as a burning or burnt
  tree; the planet's own snags in the barrens now hide nobody either.
- `view.wgsl`'s `tree_one` browns and thins a crown by the slime's depth at
  its trunk (`film_th`, `TREE_WILT_TH` 0.25-0.55, at most 0.55 of its
  leaves, `TREE_WILT_RGB`) until the engine kills it; the slime moving off,
  the leaves come back.
- Calibration (lavapipe, jungle seed 1, idle): 8 walkers on the 3 x 3 cells
  ate nothing by 120 s; 7 on 5 x 5 kills the trees inside the body by 60 s
  and leaves the wood round it standing.
- Test: `thick_slime_eats_a_tree_and_a_far_tree_stands` (flats, a tree on
  the slime's start is a snag by 30 s with no fire, the far one leafy, one
  tree bare).

Frame cost: `treeburn` reads 25 cells a standing tree each plant step (a
thread a cell, most return at once); the view reads `film_th` once a
tree. Untimed on the 1070.

## Built while his pick was open

A's part, which all three share: `tree_one` works out the leaf clumps'
shadow under the slime too (`tree_slime`; not the land's slope or the
dark at the foot), and `shaded` lays it on the slime at
`SLIME_TREE_SHADE` 1.1; `SLIME_UNDER_CROWN` 1. Frame cost: it gives back
part of #1185's cut under a sheet of slime (that cut was 1.2 ms on the
jungle at zoom 12 with slime, all of the shadow, the foot and the land
reads); this brings back only the clumps' shadow. Untimed on the 1070.
