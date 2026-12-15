---
title: Plants
kind: mechanism
status: open
updated: 2026-12-15
sources:
  - Reports/bug-check-leftovers-2026-11-15/README.md
  - Reports/burns-heal-2026-12-12/README.md
  - Reports/fire-2026-11-14/README.md
  - Reports/gun-element-2026-11-17/README.md
  - Reports/gun-tinder-2026-11-17/README.md
  - Reports/lab-forest-2026-11-18/README.md
  - Reports/plants-2026-11-14/README.md
  - Reports/plants-look-2026-11-14/README.md
  - Reports/review-fixes-2026-11-15/README.md
  - Reports/sim-use-2026-11-17/c1-dry-burns.md
  - Reports/sim-use-2026-11-17/c4-fire-alarm.md
  - Reports/sim-use-2026-11-17/c5-gas-ignites.md
  - Reports/sim-use-2026-11-17/e1b-c2-crust-effects.md
  - Reports/sprawler-fire-counter-2026-12-10/README.md
code:
  - BigDish::ignite
  - BigDish::lay_fuel
  - BigParams::crust_fuel
  - BigParams::fire_alarm
  - BigParams::fire_damp
  - BigParams::fire_dry
  - BigParams::fire_fed
  - BigParams::fire_spread
  - BigParams::gas_burn
  - BigParams::plant_grow
  - BigParams::plant_rot
  - Burst::unlit
  - Engine::trample
  - Rules::trample_to
  - plants::moisture
---

# Plants

## Now

A per-cell plant field in four kinds (meadow, jungle, reeds, scrub;
`mould::plants`), separate from the old grazing grass. It grows toward a
capacity set by soil, kind and wet and spreads from its edges, 15 plant
steps a game second, on the CPU world and the GPU engine (bit-exact twin
on llvmpipe). Fire (`BigDish::ignite`, lit by scorch rounds, blasts and
the Torch, a gun card that lights every plant within 6 cells) spreads
through plants, eats them and leaves char; wet ground, reeds and
slime with trail >= `fire_damp` 3 don't burn, so fire takes the slime's
edge, not its body (probe: 501 killed in 80 s while it grew 5,405 to
7,669). Char comes from the plants that burnt (`char_gain` 1), so a
jungle leaves darker ground than a meadow. How it is drawn: see *Look*.
Maps carry plants in the PNG's B channel (kind << 6 | density 1-63).
With the crust on (`crust=1`, 2026-11-17), crust is fuel too, worth 3
plants a unit (`crust_fuel`), and char of 0.3 or more is barren
(`char_barren`: no births, x3 upkeep): a 4-cell light on ground the slime
left ran across the whole clearing in a minute (4,382 cells burning) and
stopped at the living body, where at fuel 0 it went out in 20 s
([report](../../Reports/sim-use-2026-11-17/e1b-c2-crust-effects.md)).
**Starving slime burns** (C1, 2026-11-17, the owner's 01:13Z ruling;
`BigParams::fire_dry`, on): the trail no longer wets slime whose food news
is older than the wither lag, nor set slime, on both engines. A cut part
that went stale burnt whole in 20 s on full meadow (6 of 6 seeds; 0-6%
before), and a fed disc burnt exactly as before. But fed slime was never
wholly fireproof: fire through its thin trail took 24-65% of a fed disc in
20 s; `BigParams::fire_fed` (the Trunk's trait in a run since 11-17, off
elsewhere) makes fed slime wet whatever its trail, and took that to 0
([report](../../Reports/sim-use-2026-11-17/c1-dry-burns.md)).
**Fire lays alarm** (C4, 2026-11-17; `BigParams::fire_alarm`, off): each
fire step a burning agar cell adds `fire_alarm` x its fire to the alarm
field the flinch reads, on both engines. At 5 nothing changed (8 seeds); at
50 and 200 the slime drew back from the flames, the fire, undoused, ate
holes in the body ringed by slime, and killed 13% and 26% more
([report](../../Reports/sim-use-2026-11-17/c4-fire-alarm.md)). It is the
slime's one fire-shyness switch: the other route, heat in the sensors
(`fire_weight`), was deleted 11-17 after the crossing test below
([ROADMAP](../../ROADMAP.md), switches that are off).
**Gas burns** (C5, 2026-11-17; `BigParams::gas_burn` 0.2, on): gas cloud over it is fuel. A light lights it whatever the plants or the wet, and fire runs across it from cell to cell (half a chance per burning neighbour), using it up and killing what stands there. Sleep gas then a fire lit at its edge burned 58-66% of the sleepers on 7 of 8 seeds, against none without ([report](../../Reports/sim-use-2026-11-17/c5-gas-ignites.md)).

Fire round two (owner 19:18Z, 19:26Z): fire catches by chance, about a
cell a second on dry ground (was 5), goes out and smoulders where damp,
flickers and leaves embers; moisture (`plants::moisture`) comes from the
map's `moisture BASE SPREAD` line (levelgen, by biome), water within 8
cells and noise. Fire hurts soldiers (`Rules::fire_hurt` 10 hp/s at full
heat; 25 until 11-20) ([page](https://claude.ai/artifact/7VV82Fp79TSyGViYef4SaV)).

**Laid fuel** (2026-11-17, the Tinder gun card): `BigDish::lay_fuel`
(GPU: the IGNITE pass in lay mode) plants open, dry ground up to a level,
even where nothing grows; bare ground turns scrub. Plants over their
ground's capacity wither back to it by `plant_rot` (0.0002 a tick, about
40 s from full on barren ground), so a laid line is gone in under a
minute; with nothing laid the rule is the old one. A fire runs along the
line on ground that would not carry one: on the barrens a torch and tinder
gun killed 159 in its windows against the torch's 123
([tinder](../../Reports/gun-tinder-2026-11-17/README.md)).

Walkers do not sense fire in their sensors. Heat in the sensors
(`fire_weight`, 11-17) was built as a flag and deleted the same day: in
its A/B film the slime ringed a fire instead of walking into it, and more
of it burned, since its damp trail no longer put the fire out
([element](../../Reports/gun-element-2026-11-17/README.md)). In the game
designer's crossing test (a lit tinder line across a stream of walkers
going to food, planet 1:3, one seed, 16-45 s) 214 crossed with no line,
10 with the line, 57 with the weight at -5 (4 while it burned) and 31
with `fire_alarm` at 50 (none while it burned). Both held the stream at
the fire's edge and fewer burned (44 and 28 against 119), but the stream
crossed the char as soon as the fire died and never flowed round the
line: neither is a fence. The alarm held harder and adds no sensor read,
so it stayed ([tinder](../../Reports/gun-tinder-2026-11-17/README.md);
[dead ends](../../Reports/dead-ends.md)).

## Slime burns as a fuse

Since 2026-12-14 on the Sprawler (planet 2; `wick` 0.1 in `run::SPRAWLER_KEYS`; Squad and arsenal, the owner's card of 12-11 on its fire counter, option A, not yet answered, so the recommended one is built): a cell of slime (its trail at `fire_damp`, the mark that wets it against plant fire) catches from a burning neighbour at `wick` a neighbour, flares at full heat so the walkers on it die, and dies down by 0.8 a fire step without eating the plants under it (engine.wgsl's `wicked`; its heat is stored as 1 + h, which plant fire never reaches). Fuse fire lights no plants, and a fuse cell burns once until its char has cooled (about 20 s). A Torch on a thread runs along the slime away from the squad and never comes back over the grass, where every grass fire tried before burned more of the squad than the strikes bit. GPU only. Planet 2, 8 maps, 300 s, a Torch bought: won at 127 s on average against 156 with plain fire, 8 maps won against 7; 0.5 burned the whole slime in 84 s ([report](../../Reports/sprawler-fire-counter-2026-12-10/README.md), *The fuse*).

Since 2026-12-15 the Trunk's amber burns the same way (`wick` 0.5 in `run::TRUNK_KEYS`; its card: "Burn the amber first"): where fed slime is fireproof (`fire_fed`, the Trunk's) a fuse runs only through cells the slime leaves dry, its amber (set walkers) and cut-off slime. Planet 3, 8 maps, 420 s, a Torch: more walkers killed than with today's fire on 7 of 8 maps, 1 soldier lost against 11, 3 maps won against 2 (same report, *The Trunk's amber*).

## Trodden ground

**Trodden ground** (2026-11-24, Direction's option A for planet 3's fire;
`Rules::trample_to` 0.1, GPU only): once a game second, the plants within
`trample_r` (2.5 dish cells; 1.5 until Direction widened it the same day so the patch reads round a held squad) of a soldier holding its ground (within `trample_speed`, 2 dish cells, of where it stood a second before)
are trodden down to 0.1, their kind kept (the IGNITE pass's mode 2,
`Engine::trample`). The ground a squad holds shows as short, thin crowns,
and fire hardly crosses it: catching goes with the plants on a cell, and a
fire's heat tops out at the plants over `fire_full` (0.8). Ground already
burning is not trodden out, and a walking soldier treads nothing, so walking
into fire burns as before (`trample.rs`; the GPU tests
`trodden_ground_is_short_plants_and_fire_is_not_trodden_out` and
`a_squad_walking_into_fire_still_burns_and_one_holding_still_is_spared`).
A falling star's crater lights no plants since the same day
(`Burst::unlit`); a blast's still does.

## Burns heal

**Burns heal in stages** (the owner's card 2026-12-12 04:04Z;
`Rules::flora_regrow` 0.0074, `set=flora_regrow=0` off; GPU only, engine.wgsl
`plant`/`fire`): a cell that burns turns pioneer (kind word bit 10, its old
kind in bits 8-9); once out it greens from its roots as young grass, which
the view draws lighter with white and yellow flowers. It doesn't catch for
about 5 minutes (`FLORA_AGE`, bits 16-23), so a burn is a firebreak, then
it turns back to its old kind from the rim in. A big fire can run back over
it after that ([report](../../Reports/burns-heal-2026-12-12/README.md)).

## Look

Drawn per pixel in view.wgsl from one cubic B-spline of the plant
fields (`plant_px`), crisp at zoom 24 (11-14 ~22:00Z): each kind as
crowns on a jittered grid whose radius follows its density (meadow
tufts 0.45 cells apart, scrub 1.1, reed stems 0.4, jungle crowns 1.7),
muted green (hue 130-150; teal took the crystals' cyan), under the slime by the material's `vis`. Fire is light
on darkened ground through one continuous ember-red-orange-yellow ramp;
zoomed in, each burning crown takes the heat at its centre and burns
hotter while fresh (engine block 8 `PB_FRESH`, view only), ember grains
show the heat left on burnt ground, and char is near-black grey; a fresh
crown's top burns white-hot (luma ~240, over the slime's highlight; art
lead 11-15). Over water plants are drawn thinner and over deep water not
at all, so rivers stay blue as reeds spread over the shallows (look only;
[rivers under reeds](../../Reports/river-reeds-2026-11-15/README.md)).
Plants, char and soil detail are gone under any slime by
mid-film (`vis`, [report](../../Reports/review-fixes-2026-11-15/README.md)).
Each planet draws its own plant forms (`flora_form`, keyed by the map's
`flora` line, the biome): barrens dry thorn clumps, fen dark olive-brown moss hummocks with
yellow-green tips on the wettest ground (block 7, moisture),
valley long blades, jungle star-lobed canopy, highlands lichen rosettes,
caves pale fungus caps, core purple-magenta thorns and rings (hue 290-320, the only purple); a map with no
`flora` line keeps the meadow forms
([page](https://claude.ai/artifact/GfhdLAM5txddNwy9kT43e4))
([page](https://claude.ai/artifact/7ZFRbDuC4ahCxKVV6wDui5),
[report](../../Reports/plants-look-2026-11-14/README.md)). Before: a 3 x 3
Gaussian per cell, soft blobs ([page](https://claude.ai/artifact/5pChXx8qdHxa3qwwP27HdY)).

## Owner's word

- 2026-11-14 17:02Z: "No. This should be fully new from the old grass." (levelgen thread, asked whether plants reuse the engine grass); biomes roll their own patterns, some more likely than others; any map beatable by any strategy.
- 2026-11-14 19:18Z: "Fire should spread 5x slower. It shouldn't just be a wavefront... Sometimes it should burn out in areas... a hetergenous moisture field... It should hurt the player too." 19:26Z: "The fire should also look better... Moisture field should match where their are rivers/lakes, and change by biome." Then: plants "are mostly just green blobs right now. They need to look better."
- 2026-12-12 04:04Z (card, thread "Make flora a living ecosystem"): picked "Burns heal in stages" for in-play flora.
- 2026-11-14 17:29Z, on the brainstorm: "Slime doesn't eat plants at all." Cover: "slime senses by smells so that is a little convoluted. Lets think about it." Slow ground: "We can test this, but I am guessing it might be annoying." Fire: "I like this but need to think hard about how hard fire hurts slime. You don't want to make it too easy to just wipe out the whole slime with fire." Blocks shots, thickets, slime-eating plants, fertile battlefields: "we can try it. Need to playtest to see if it is fun." Harvest and sowing: "No." 

## Open

- Live moisture: the lab (11-18, lab branch only) made it move: rain that runs to the rivers, pools and dries, read by fire, the slime, the soldiers and the view; on planet 1 a 20 s shower pooled 6,397 of 99,200 cells for about half a minute and the slime ended a tenth smaller ([report](../../Reports/lab-forest-2026-11-18/README.md)); part two rots rain-soaked plants into food that draws the slime out to forage.
- Plants are on by default (menu Plants, `plants=0` off); maps without
  their own get `plants::stand_in` until levelgen writes them, in the
  window and (since 2026-11-15, `plants::planted`) the campaign,
  larderworld and kitplans census tools. Fire kills count in
  `Game::killed` every frame on both worlds (`Game::fire_killed`;
  [bug-check leftovers](../../Reports/bug-check-leftovers-2026-11-15/README.md)).
- Cover (plants muffling a soldier's scent) awaits the owner.
- Plants' look (owner 19:26Z: "mostly just green blobs"): per-pixel crowns built, awaiting the graphics lead and the owner; llvmpipe frame +9.5 ms at zoom 12, 1070 not timed.
- Next: shots stopped by tall plants, thickets, slime-eating plants, fertile battlefields and slow ground (off), each a switch for playtest; the 1070's frame cost.

## Sources

- [plants report](../../Reports/plants-2026-11-14/README.md), *brainstorm*.
- [plants look](../../Reports/plants-look-2026-11-14/README.md), *crowns sized by the field, fire per crown*.
- [tinder](../../Reports/gun-tinder-2026-11-17/README.md), *laid fuel, the crossing test*.
- [rivers under reeds](../../Reports/river-reeds-2026-11-15/README.md), *plants thinner over water, none over deep water*.
- [review fixes](../../Reports/review-fixes-2026-11-15/README.md), *plants under the slime, white-hot fire front*.
