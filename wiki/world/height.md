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

By the owner's card (2026-12-04 07:00Z) height changes play. **The slime runs downhill** (Enemy lane, 2026-12-04): the engine carries the height in the ground word's high half (`GROUND_ELEV_SHIFT`), and every walker reads the way down where it stands (`downhill_at`, the fall over 2 fine cells either side; rock and walls read as level). A calm walker leans down the land, x `Settings::downhill` (1) x the fall over its sensor's reach, so the body pours out of its rock bowls into valleys and pools on river banks; every walker, raids and charges too, steps x 1 + `downhill_pace` (1.5) x the fall along its heading, from half pace uphill to 1.6 times down. On by default, nothing on a flat map. The Squad lane builds slower walking uphill and farther sight from high ground on the same field.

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

- The squad's rules on it (Squad lane): slower uphill, farther sight from high ground.
- The downhill weights (`downhill`, `downhill_pace`) are first guesses from looks; retune from play.
- Frame cost on the 1070 (Engine and tools).
- Trees and boulders as map things, water flow and wakes: their own threads.

## Sources

- [The slime runs downhill](../../Reports/slime-downhill-2026-12-04/README.md) (2026-12-04).
- [Real height on the planets](../../Reports/planet-height-2026-12-04/README.md) (2026-12-04).
- [Planet generation review: looks and variety](../../Reports/planet-review-2026-12-03/README.md) (2026-12-03).
