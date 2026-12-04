---
title: Height (the planets' relief)
kind: mechanism
status: open
updated: 2026-12-04
sources:
  - Reports/planet-height-2026-12-04/README.md
  - Reports/planet-review-2026-12-03/README.md
  - Reports/slime-downhill-2026-12-04/README.md
code:
  - BigDish::elev
  - GROUND_ELEV_SHIFT
  - Game::climb
  - Game::high_reach
  - HillRules
  - Map::height
  - Map::height_fine
  - downhill_at
  - levelgen::relief
  - look::land_bits
---

# Height (the planets' relief)

## Now

Every generated planet has a height field from the planet generator (`levelgen::relief`), stored on the map (`Map::height`, 0 to 128 map cells in a u16; not saved, so designed maps stay flat). The land rises toward rock, falls to water, climbs in terraces on its hills and valley sides, and leans across the line from the landing to the first nest so a river falls one way; rock gets a spine along its middle. A level pad round the landing. Each biome sets its own lie: gentle rolling meadow and fen, flat-topped mesas on the barrens, a wide sunk valley round the river, ridged highlands and core world, caves nearly level.

The dish carries it as `BigDish::elev` (0 to 64 fine cells in a u16, from `Map::height_fine`), empty on a flat map. The ground look word carries it to the view (`look::land_bits`), where it sets the soil's tone, the light on slopes, rock tops leaning with the land, crystals standing on it and rock's long shadow over the land below.

By the owner's card (2026-12-04 07:00Z) height changes play. The squad (`HillRules`, `hills.rs`, on by default): a soldier's top speed is divided by 1 + 2 x the rise a cell along where it walks (`Game::climb`; a common 0.3 hill walks up at 0.63 and down at 1.15, at most 1.2), the slope read 2 dish cells either side so terraces read as one hill, and the squad's anchor walks by the same rule uphill (not quicker downhill). A soldier's reach (its read of the slime, its shots, its defend reach) grows 20% a dish cell its ground stands above two rings of points 12 and 24 dish cells round it, at most 50% (`Game::high_reach`); low ground takes nothing off. The soldier panel's Range shows it. Path maps don't weigh slope yet.

**The slime runs downhill** (`downhill_at`, on): calm walkers lean down the land (`downhill` 1) and every walker steps 0.5 to 1.6 times by the fall ahead (`downhill_pace` 1.5) ([report](../../Reports/slime-downhill-2026-12-04/README.md)).

## Owner's word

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
- Frame cost on the 1070 (Engine and tools).
- Trees and boulders as map things, water flow and wakes: their own threads.

## Sources

- [The slime runs downhill](../../Reports/slime-downhill-2026-12-04/README.md) (2026-12-04).
- [Real height on the planets](../../Reports/planet-height-2026-12-04/README.md) (2026-12-04).
- [Planet generation review: looks and variety](../../Reports/planet-review-2026-12-03/README.md) (2026-12-03).
