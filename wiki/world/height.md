---
title: Height (the planets' relief)
kind: mechanism
status: open
updated: 2026-12-04
sources:
  - Reports/planet-cliffs-2026-12-04/README.md
  - Reports/planet-crags-2026-12-04/README.md
  - Reports/planet-height-2026-12-04/README.md
  - Reports/planet-review-2026-12-03/README.md
  - Reports/slime-downhill-2026-12-04/README.md
code:
  - BigDish::crag
  - BigDish::elev
  - GROUND_ELEV_SHIFT
  - Game::climb
  - Game::high_reach
  - HillRules
  - Map::crag
  - Map::height
  - Map::height_fine
  - Map::scarp
  - SCARP_FACE
  - downhill_at
  - levelgen::crags
  - levelgen::relief
  - levelgen::scarps
  - look::RISE_STEP
  - look::land_bits
---

# Height (the planets' relief)

## Now

Every generated planet has a height field from the planet generator (`levelgen::relief`, `Map::height`; not saved, so designed maps stay flat): the land rises toward rock, falls to water, climbs in terraces, and each biome lies its own way. The dish carries it as `BigDish::elev` and the view lights it (`look::land_bits`).

Rock has its own height over the land (`levelgen::crags`, `Map::crag`, `BigDish::crag`; 2026-12-04, the owner's 16:03Z ask): same outlines, and rock still blocks soldiers and slime, but each formation peaks and dips, thin rock stands lower than broad, and its faces run from sheer to sloping. Tors in the meadow and fen, tiered buttes on the barrens, hogbacks on the highlands and the core world, crags in the jungle and valley, even walls in the caves ([report](../../Reports/planet-crags-2026-12-04/README.md)).

Height changes play (owner's card, 2026-12-04 07:00Z): soldiers walk slower uphill and reach farther from high ground (`HillRules`, `Game::climb`, `Game::high_reach`), and the slime runs downhill (`downhill_at`). Path maps don't weigh slope yet.

Cliffs on open land (`levelgen::scarps`, `Map::scarp`; same ask, "are there any cliffs/sharp drops"): on every planet but the fen and the caves part of the land stands on plateaus, one or two steps up, behind sheer rock faces (rock, so soldiers, shots and slime can't pass) with ramps between. No face crosses a road, door, hedge, water or crystal; the landing, nests and crystals stand level; nothing the landing reached is cut off ([report](../../Reports/planet-cliffs-2026-12-04/README.md)).

## How it works

- **The land** (`levelgen::relief`): `Map::height`, 0 to 128 map cells in a u16; `BigDish::elev`, 0 to 64 fine cells, from `Map::height_fine`. It leans across the line from the landing to the first nest so a river falls one way; a level pad round the landing; gentle meadow and fen, mesas on the barrens, a wide sunk valley round the river, ridged highlands and core world, caves nearly level. The view sets the soil's tone, the light on slopes, crystals standing on it and rock's long shadow ([report](../../Reports/planet-height-2026-12-04/README.md)).
- **The rock** (`levelgen::crags`): a rise per rock cell in `Map::height`'s units, from the distance in from the formation's edge, its half-width, slow noise for peaks and stature, a sheer share and a ramp per biome (`Crag::of`), the beds' tilt one way a planet (hogbacks: sheer with ledges one side, a long slope the other) and ledges. The view reads it from a rock cell's look byte 1 (`look::RISE_STEP` a fine cell), lights the top from a smooth spline, bands the beds where it slopes, and casts longer shadows from taller rock. Maps with no crags keep the old 3-cell slab.
- **The squad** (`HillRules`, `hills.rs`): top speed divided by 1 + 2 x the rise a cell along the walk (a common 0.3 hill: 0.63 up, 1.15 down, at most 1.2), the slope read 2 dish cells either side; the anchor walks by the same rule uphill, not quicker down. Reach (sight, shots, defend) grows 20% a dish cell the soldier stands above two rings 12 and 24 dish cells round it, at most 50%; the soldier panel's Range shows it.
- **The scarps** (`levelgen::scarps`, in the build before `check`): plateaus where a slow noise stands over a line; each edge sheer in stretches (a face of rock flagged `SCARP_FACE`, the step inside it) or a ramp over `drop / RAMP_SLOPE` cells, sheerness read at each cell's foot on the edge. A repair pass on a 4-cell grid, walked as `walkable` walks, opens a ramp wherever faces close off ground the landing reached before. `relief` adds the step at map cells and leaves faces out of its rock; `crags` gives a face a lip rising to the rim.
- **The slime** (`downhill_at`): calm walkers lean down the land (`downhill` 1) and every walker steps 0.5 to 1.6 times by the fall ahead (`downhill_pace` 1.5) ([report](../../Reports/slime-downhill-2026-12-04/README.md)).

## Owner's word

- 2026-12-04 18:05Z: "Finish your current work with the cliffs, etc. but the new rock still just looks like you took the current rock and added depth/made it look more 3d. My question is can you make it look like actual rock formations. Kinda like a mountain range (not exactly because an actual mountain range doesn't work at this scale, but actual rock formations)."
- 2026-12-04 16:03Z: "With the height are there any cliffs/sharp drops (where I assume the soliders cannot pass. Everything looks like gently rolling hills. The rocks are basically the same with some slight variation on top ... we should try to make more realistic rock formations. These are all interesting shapes in the horizonal plane (and generally good for base building and strategy), but are mostly uniform height and sharp faces on all sides."
- 2026-12-04 07:00Z, card "Should real height change play, or only how planets look for now?": "Change play too" (slower uphill, farther sight from high ground, slime runs downhill).
- 2026-12-04 06:59Z: "you also discussed adding real height to the planets, if we are doing this that should all be a part of it" (the planet review thread).
- 2026-12-04 06:55Z: "For the rock you didn't modify the world gen at all, you just painted a texture on top (that looks worse)" (on the polish mock-ups; so rock's shape comes from the generator, not the shader).
- 2026-11-11 20:06Z: "How much does height actually influence our slime mold behaviors? I am skeptical how much fun/complexity/strategy this adds to the game" (height parked then; the 12-04 card takes it up with rules of its own).

## Tried and rejected

- Smooth hills: under a high sun they read as stains, not land; terraces with a lit and a shaded bank read as height ([report](../../Reports/planet-height-2026-12-04/README.md)).
- The land casting its own long shadow: dark stripes across the map at zoom 3; only rock's shadow adds the land's difference.
- Chamfer distances for the rise to rock: octagon facets and streaks; exact distances, blurred.
- Terraces on the rise to rock: bullseye rings round every outcrop; terraces only on the hills and valley part.

## Open

- The downhill weights (`downhill`, `downhill_pace`) are first guesses from looks; retune from play.
- Whether walking maps should go round hills (Squad lane, if routes over hills read wrong in play).
- Frame cost on the 1070: the relief (#1171) costs +0.21 to +0.23 ms a frame at 4K (Engine's 1070 run, 2026-12-04: view base +0.13 to +0.16, prep +0.07 to +0.09, CPU unchanged); the crags (#1180) are booked in the same chain.
- Real rock formations (the owner, 2026-12-04 18:05Z): "the new rock still just looks like you took the current rock and added depth ... can you make it look like actual rock formations. Kinda like a mountain range"; the cliffs' faces read as thin ribbons at zoom 3 for the same reason.
- Trees and boulders as map things, water flow and wakes: their own threads.
- Scree at a face's foot.

## Sources

- [Cliffs on open land](../../Reports/planet-cliffs-2026-12-04/README.md) (2026-12-04).
- [Rock formations](../../Reports/planet-crags-2026-12-04/README.md) (2026-12-04).
- [The slime runs downhill](../../Reports/slime-downhill-2026-12-04/README.md) (2026-12-04).
- [Real height on the planets](../../Reports/planet-height-2026-12-04/README.md) (2026-12-04).
- [Planet generation review: looks and variety](../../Reports/planet-review-2026-12-03/README.md) (2026-12-03).
