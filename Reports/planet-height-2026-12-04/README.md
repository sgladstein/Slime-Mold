# Real height on the planets (2026-12-04)

Scott, 12-04, on the planet review's polish mock-ups: "For the rock you
didn't modify the world gen at all, you just painted a texture on top (that
looks worse)"; then "you also discussed adding real height to the planets,
if we are doing this that should all be a part of it", and on the card at
07:00Z, "Change play too". This report is the first part: the land's height
from the planet generator and the view that shows it. The rules (slower
uphill, farther sight from high ground, slime running downhill) are the
Squad and Enemy lanes' next work. Page:
[Planets With Real Height](https://claude.ai/artifact/1qgY1NRriXpTbmCtgV54sf)
(copy: `index.html`, the JPEGs and `clips/` here). Software Vulkan in the
cloud: looks only, no GPU timing.

## What is built

- **`levelgen::relief(p, &map)`** gives every generated planet a height
  field, `Map::height`: one u16 a map cell, 65535 = `HEIGHT_FULL`, 128 map
  cells. It is not saved, so designed maps stay flat.
  - The land rises toward rock (exact distance, blurred), falls to water,
    and climbs in terraces on its hills and valley sides: a flat bench, then
    a bank over 40% of the step (`BANK`).
  - It leans across the line from the landing to the first nest, to a random
    side, so a river falls one way.
  - Rock gets a spine along its middle (distance to open ground).
  - A level pad 48 map cells round the landing.
  - Each biome's dials are a `Lie`: hills and their size, `Lay` (Rolling,
    Ridged or Mesas with its levels), the lift to rock and its reach, the
    valley's depth and width, the lean and the terrace step.
  - It is worked out on a grid of 2x2 map cells and spread bilinear.
    Only `+ - * /`, `sqrt` and `floor`, so it is the same on every
    platform. Pinned by `relief_is_pinned`; the shape is checked on
    planets 1 to 8 by
    `the_land_rises_to_rock_water_lies_low_and_the_landing_is_level`.
- **The dish**: `BigDish::elev`, one u16 a fine cell (65535 =
  `look::ELEV_FULL`, 64 fine cells), from `Map::height_fine` in
  `map_terrain`, empty on a flat map. The rules will read this field.
- **The view**: the ground look word carries the elevation's high byte in
  byte 3 and its low byte in byte 2 on agar, rock and rubble
  (`look::land_bits`; walls, crystals, doors and water keep byte 2 for their
  own use, the river current since #1169). `view.wgsl` reads it with
  `land_of` and `land_at`: the soil a shade lighter high up, the light on
  slopes, rock tops leaning with the land, crystals standing on it, and
  rock's long shadow over the land's difference.

## Numbers (seed 1, one planet per depth)

| Planet | Height, map cells | Slope p50 / p90 / p99 | Relief, ms |
|---|---|---|---|
| 1 Meadow | 0.0-20.8 | 0.015 / 0.30 / 0.83 | 23 |
| 2 Barrens | 7.5-32.4 | 0.006 / 0.25 / 0.54 | 21 |
| 3 Fen | 0.0-16.6 | 0.009 / 0.19 / 0.40 | 33 |
| 4 River valley | 0.8-51.2 | 0.14 / 0.28 / 0.62 | 40 |
| 5 Jungle | 0.1-33.1 | 0.10 / 0.40 / 0.96 | 58 |
| 6 Highlands | 8.4-46.8 | 0.18 / 0.32 / 0.72 | 80 |
| 7 Caves | 3.4-16.6 | 0.07 / 0.18 / 0.23 | 141 |
| 8 Core world | 10.2-52.2 | 0.20 / 0.33 / 0.76 | 175 |

Slope is height change a map cell, over every open cell. The relief is
worked out once when a planet is built (cloud CPU, nothing else running;
before the coarse grid it took up to 493 ms). Frame cost on the 1070:
asked of the Engine lane; the view reads one more word's bytes it already
fetched, plus `land_at`'s four reads where a slope or rock top needs it.

## Tried and left out

See `Reports/dead-ends.md`, "four first tries at the planets' relief".
Smooth hills read as stains under a high sun (so terraces); the land's own
long shadow drew dark stripes at zoom 3; chamfer distances drew octagon
facets; terraces on the rise to rock drew bullseye rings round every
outcrop. Earlier, a bank of 25% of the step drew black contour lines.

## Open

- At zoom 2 the jungle's terrace lines by its lakes still read as contour
  rings; to judge in play.
- The rules on the height: Squad (uphill, sight) and Enemy (downhill).
- Trees and boulders as map things, and water flow and wakes, are their own
  threads.

## Files

- `raw/film_stills.sh`: the stills, before (main at cddaf9a) and after
  (`SIDES=after` re-films one side); `raw/pairs.py` joins them.
- `raw/film_clips.sh` and `raw/height_clips.py`: the clips, 20 to 26 s at
  4 frames a second.
- `raw/reliefpeek.rs`: the example that printed the numbers above
  (hillshade PNGs, slope quantiles, timing); copy it to `examples/` to run.
