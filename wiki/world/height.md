---
title: Height (the planets' relief)
kind: mechanism
status: open
updated: 2026-12-12
sources:
  - Reports/cliffs-from-above-2026-12-04/README.md
  - Reports/mountains-look-2026-12-12/README.md
  - Reports/planet-cliffs-2026-12-04/README.md
  - Reports/planet-crags-2026-12-04/README.md
  - Reports/planet-height-2026-12-04/README.md
  - Reports/planet-review-2026-12-03/README.md
  - Reports/rock-ranges-2026-12-05/README.md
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
  - levelgen::ranges
  - levelgen::relief
  - levelgen::scarps
  - look::RISE_STEP
  - look::land_bits
---

# Height (the planets' relief)

## Now

Every generated planet has a height field from the planet generator (`levelgen::relief`, `Map::height`; not saved, so designed maps stay flat): the land rises toward rock, falls to water, climbs in terraces, and each biome lies its own way. The dish carries it as `BigDish::elev` and the view lights it (`look::land_bits`).

Rock formations are small mountain ranges (`levelgen::ranges`, 2026-12-05; the owner's 23:01Z "still wallshaped"): a crest with uneven peaks and bent, forking spurs that taper, its foot the outline, and rock's own height on the same map (`levelgen::crags`, `Map::crag`, `BigDish::crag`), so crests and gullies follow the spurs. Ridges on every biome (his pick R1), the caves' walls aside. Rock still blocks soldiers and slime; passes, nests and the landing stay open ([report](../../Reports/rock-ranges-2026-12-05/README.md)).

Height changes play (owner's card, 2026-12-04 07:00Z): soldiers walk slower uphill and reach farther from high ground (`HillRules`, `Game::climb`, `Game::high_reach`), and the slime runs downhill (`downhill_at`). Path maps don't weigh slope yet.

Cliffs on open land (`levelgen::scarps`): escarpments in the land's own height. Off the fen and the caves the land climbs through one hard bed; where that step is steep, long (72 map cells or more) and not just in front of another face it is a sheer face of rock, elsewhere a slope (his 12-05 06:19Z "too many ... too close together": now none to three on the smaller planets, the most on the core world; [page](../../Reports/rock-ranges-2026-12-05/cliffs/README.md)). From below a face stops soldiers, shots, sight and slime; from on top shots and sight go down over it (06:14Z). Rock stays out of rivers and lakes (06:42Z). Faces drawn as his pick A (12-04 20:29Z) ([report](../../Reports/planet-cliffs-2026-12-04/README.md)).

## How it works

- **The land** (`levelgen::relief`): `Map::height`, 0 to 128 map cells in a u16; `BigDish::elev`, 0 to 64 fine cells, from `Map::height_fine`. It leans across the line from the landing to the first nest so a river falls one way; a level pad round the landing; gentle meadow and fen, mesas on the barrens, a wide sunk valley round the river, ridged highlands and core world, caves nearly level. The view sets the soil's tone, the light on slopes, crystals standing on it and rock's long shadow ([report](../../Reports/planet-height-2026-12-04/README.md)).
- **The rock's outline** (`levelgen::ranges`, in `build_with`): the old ridges, fronts and mesas only say where rock may stand (`F_RIDGE`, `F_FRONT`, `F_MESA`), where it must taper (`F_OPEN`: open borders, pass mouths, gaps in fronts) and where it never goes (`F_SLOT`). On each band's crest (its medial axis) a spine stands as high as its half-width times a slow noise (saddles to massifs); peaks sit on the crest 1.6 to 3.2 ridges apart, each throwing two to six spurs across it that bend, narrow as the 0.75 power of what is left and sometimes fork; all of it eases off ground kept open, nests (170 map cells) and the landing (130); noise at 30 and 10 cells breaks the foot; a thread 3 to 5 cells either side of each shut border's own line keeps it shut; specks under 60 cells go and pockets of ground under 1500 it walls round are filled (`tidy`). Rock is where that height is above 0, and the height goes on to `crags` in `Map::crag` (`LIFT_UNIT`). Each nest's rim is a range too, its ring kept whole (so the bowl keeps its door and breach) with a crest round it and spurs out between the roads; off the caves each pillar is a knot of two to four lobes with a peak and short spurs (`RANGES_RIMS`, `RANGES_PILLARS`: their own calls of `ranges`).
- **The rock's height** (`levelgen::crags`): a ridge (`Shape::Ridge`) stands on the range's height: the formation's stature (per biome `Crag::of`, slow noise for peaks) times 0.12 + 0.88 (height / 16)^0.75, the height eased toward 1.4 times 16 (cut off there, a massif's top was flat and the gullies grooved it), then gullies cut by the water gathered on it, on the ranges' rock only. The caves' walls (`Shape::Hogback`) climb from the edge as before: a rise per rock cell in `Map::height`'s units, from the distance in from the formation's edge, its half-width, slow noise for peaks and stature, a sheer share and a ramp per biome (`Crag::of`), the beds' tilt one way a planet (hogbacks: sheer with ledges one side, a long slope the other) and ledges. The view reads it from a rock cell's look byte 1 (`look::RISE_STEP` a fine cell), lights the top from a smooth spline, bands the beds where it slopes, and casts longer shadows from taller rock. Maps with no crags keep the old 3-cell slab; the Experiments row Old rock (`old_rock`, `Gen::slab`, 2026-12-06) builds every planet so ([stills](../../Reports/old-rock-2026-12-06/README.md)).
- **The squad** (`HillRules`, `hills.rs`): top speed divided by 1 + 2 x the rise a cell along the walk (a common 0.3 hill: 0.63 up, 1.15 down, at most 1.2), the slope read 2 dish cells either side; the anchor walks by the same rule uphill, not quicker down. Reach (sight, shots, defend) grows 20% a dish cell the soldier stands above two rings 12 and 24 dish cells round it, at most 50%; the soldier panel's Range shows it.
- **The scarps** (`levelgen::scarps`, in the build before `check`, after the fords): one hard bed a biome (`beds_of`) at a share of the open land's height range (its 3rd to 97th percentile), each adding a step of `drop` map cells as the land passes up through it, eased over a band `SCARP_SOFT` wide in height, wider in valleys (flow gathered on a 4-cell grid, priority-flood D8) and where the bed is soft (a slow noise), with the rim crenellated by noise. A face (rock, flagged `SCARP_FACE`) is where the step's slope passes `SCARP_SHEER` and the land's with it; `ramp` (near roads, water, hedges and rock, and where the repair opens one) eases the step to `RAMP_SLOPE`. The beds lie in the land without its rise to rock (else every rock was ringed by a cliff). Repair: a grid flood, then the squad's own walk, opens a ramp where faces cut ground off or lengthen a way to a crystal or nest by over a third; a failsafe clears faces along the old way. Thinning (`thin`, before and after the repair, and once at the end): faces as 8-connected parts, longest first; a part goes if it spans under `SCARP_MIN_LEN` (72) across, or if over `SCARP_NEAR` (0.3) of it lies within `SCARP_GAP` (48) straight out from a kept face (along the step's slope); a part that goes is softened in the step itself (`soften`: the step eased toward `gentle`, the bed's step over the land blurred by 2, climbing no steeper than `RAMP_SLOPE`), and the last pass clears any face cell left. `relief` adds the step; `crags` marks a face's cells at `HEIGHT_FULL` (rise byte 255, `look::is_face`), which the view draws as the cliff.
- **Down a cliff** (`squad::falls`, `face_ways`, `sees_from`; `shots.rs` `fire_top`, `fire_step`; the shots kernel's `falls` in `engine.wgsl`): a shot's or a look's line starts at the height of its first cell; it passes a face cell whose height is at most that plus `FACE_EYE` (one fine cell) and takes the face's height, and it stops at a face above it. So from the high side a bullet or a look goes down over the face to the slime below, and from below the face blocks. `BigDish::face` (from `Map::face_fine`) marks a face's fine cells; on the GPU the ground word's high half carries the face's height on rock (`GROUND_NO_FACE` on other rock).
- **Water** (`levelgen::build_with`): rock stays out of rivers and lakes: a river clears rock within `RIVER_GORGE` (4 map cells) of its water and a lake clears it (not in the caves, nor within 100 of a nest or 170 of the landing); a nest's rim ring skips deep water (it must stay whole to keep the door), its spurs and the pillars all water.
- **Experiments** (`levelgen::Gen`, on `Planet`; 12-05 15:47Z): the window builds a planet with the Experiments rows `rock_shape` (bands: the 12-04 band loop, square door and pass cuts, discs, `Shape::Hogback` everywhere), `cliffs` (many: the 12-04 beds and `SCARP_HARD_SIZE`, no `thin`; none: no beds) and `rock_water` (allowed: no gorge or lake clearing, rims, spurs and pillars over water), window keys `rock_bands`, `cliffs`, `wet_rock` (`levelgen::spec_with`); `shoot_down` off (`solid_faces`) takes the `SCARP_FACE` marks off the built map (`Map::solid_faces`), so faces stop lines both ways and look the same. All at 12-04 is main's map before #1202 cell for cell (`the_12_04_choices_build_the_12_04_planets`); all 12 mixes pass `check`.
- **The slime** (`downhill_at`): calm walkers lean down the land (`downhill` 1) and every walker steps 0.5 to 1.6 times by the fall ahead (`downhill_pace` 1.5) ([report](../../Reports/slime-downhill-2026-12-04/README.md)).

## Owner's word

- 2026-12-05 15:47Z: "Add all these changes you made today as experiments With controls to tests different combinations" (the four Experiments rows).
- 2026-12-05 06:42Z: "I am playing a playtest where there is a rock wall over a river that doesn't make sense".
- 2026-12-05 06:19Z: "The cliffs have made things worse. There are too many, spots with tiny cliff faces, or cliff faces too close together that is not fun and doesn't look good. One attempt to fix it or we drop it" ([page](../../Reports/rock-ranges-2026-12-05/cliffs/README.md)).
- 2026-12-05 06:14Z: "Also you cannot shot down a cliff that doesn't play right".
- 2026-12-04 23:01Z, on the three shapes drawn on today's outlines: "ridges and some today are the best, but the biggest issue is still the super straight parallel edges. You are still have not gone past just adjusting the texture or relief profile of the original rock walls. They are still wallshaped. Do you understand?" (card closed as R1, ridges; [page](../../Reports/rock-ranges-2026-12-05/shapes/index.html)).
- 2026-12-04 20:29Z, card "Which way should cliffs read in the straight-down view?": "A: lit from above, like rock" (not B, steep bare-stone land, or C, a visible wall below the rim as top-down strategy games draw one; [mock-ups](../../Reports/cliffs-from-above-2026-12-04/README.md)).
- 2026-12-04 19:11Z: "Your cliffs on open land doesn't look right. It looks like a cliff edge freestanding (like a blade in the air) and the land on both side of the cliff is the same height. This should all be coming from a real terrain map and form a realistic world-gen."
- 2026-12-04 18:05Z: "Finish your current work with the cliffs, etc. but the new rock still just looks like you took the current rock and added depth/made it look more 3d. My question is can you make it look like actual rock formations. Kinda like a mountain range (not exactly because an actual mountain range doesn't work at this scale, but actual rock formations)."
- 2026-12-04 16:03Z: "With the height are there any cliffs/sharp drops (where I assume the soliders cannot pass. Everything looks like gently rolling hills. The rocks are basically the same with some slight variation on top ... we should try to make more realistic rock formations. These are all interesting shapes in the horizonal plane (and generally good for base building and strategy), but are mostly uniform height and sharp faces on all sides."
- 2026-12-04 07:00Z, card "Should real height change play, or only how planets look for now?": "Change play too" (slower uphill, farther sight from high ground, slime runs downhill).
- 2026-12-04 06:59Z: "you also discussed adding real height to the planets, if we are doing this that should all be a part of it" (the planet review thread).
- 2026-12-04 06:55Z: "For the rock you didn't modify the world gen at all, you just painted a texture on top (that looks worse)" (on the polish mock-ups; so rock's shape comes from the generator, not the shader).
- 2026-11-11 20:06Z: "How much does height actually influence our slime mold behaviors? I am skeptical how much fun/complexity/strategy this adds to the game" (height parked then; the 12-04 card takes it up with rules of its own).

## Tried and rejected

- Rock outlines from today's bands made rougher (12-04, Python mock-ups then the game): a ragged edge, eroded flanks, ridged noise round the crest all still read as a wall with a rough edge; spurs at even steps read as a comb or thorns; peaks with a round body each as beads on a string ([report](../../Reports/rock-ranges-2026-12-05/README.md)).
- Benches (mesas and buttes) and tors (rounded blocks) as rock shapes: the owner picked ridges (23:01Z); the code went.
- The rock's height from its distance in, on the new outlines: big massifs read as dough at zoom 12; the range's own height replaced it.
- Smooth hills: under a high sun they read as stains, not land; terraces with a lit and a shaded bank read as height ([report](../../Reports/planet-height-2026-12-04/README.md)).
- The land casting its own long shadow: dark stripes across the map at zoom 3; only rock's shadow adds the land's difference.
- Chamfer distances for the rise to rock: octagon facets and streaks; exact distances, blurred.
- Terraces on the rise to rock: bullseye rings round every outcrop; terraces only on the hills and valley part.
- Cliffs as plateaus where a slow noise stands over a line (the first scarps, 12-04): the step ignored the land, so a face stood on level ground with the same height either side, "a blade in the air" (owner 19:11Z). Escarpments from the land's own height replaced them.
- Beds in the land with its rise to rock: every rock was ringed by a cliff, a moat round each outcrop.
- Two hard beds a biome, and short or crowded faces let go by laying a ramp over them (12-05): two beds stacked two lines of faces; ramps on the land's terraces, and the cut eased in and out across a ramp's edge, made new slivers, about 70 faces left after every round. One bed, and faces softened in the step itself, replaced them.
- Faces at `SCARP_SHEER` 0.7: the step's whole flank, ribbons several cells wide of slope about 1.2, flat asphalt with a lit outline. 1.4 keeps the sheer core.
- A face's chutes read in the slope's own frame (`dot(p, tangent)`): far from the map's corner a small turn of the frame swept the noise by many cells, drawing arcs like contour lines across the face. Smeared down the fall line now.
- A face soil-dark and as black as its slope gives away from the sun: a black band with a lit rim read as a trench. Rock's stone now, kept above 0.42 of the light.

## Open

- The downhill weights (`downhill`, `downhill_pace`) are first guesses from looks; retune from play.
- Whether walking maps should go round hills (Squad lane, if routes over hills read wrong in play).
- Frame cost on the 1070: the relief (#1171) costs +0.21 to +0.23 ms a frame at 4K (Engine's 1070 run, 2026-12-04: view base +0.13 to +0.16, prep +0.07 to +0.09, CPU unchanged); the crags (#1180) +0.10 to +0.20 ms (almost all the view's base pass). The cliffs' look (faces' chutes, scree's 5x5 search, the shadow from the rim) is not timed yet.
- Generating the escarpments takes about 0.27 s a build attempt on average (seeds 1-4, all depths, one thread; most on the highlands and core world), paid on landing.
- The steep rock's chutes and the talus at a formation's foot (`terrain_top`, `ground_cell`) are not timed on the 1070.
- Faces on the core world and highlands run several cells wide where the land under them is gentle (the step's width is its height band over the land's slope); at zoom 3 every face reads as a thin line with its shadow.
- Trees and boulders as map things, water flow and wakes: their own threads.
- The look (review 2026-12-12): rock reads as smooth putty at zoom 6-12 and sits on the land with no foot; a mock-up of stream-power valleys in `crags` plus relief light and chutes in the view reads as mountains; which to build first is on the owner's card ([review](../../Reports/mountains-look-2026-12-12/README.md)). The owner then said the rock looked placed on top, even floating; three review rounds traced that to an offset outline shadow, a crisp lit rim and ground running unchanged to the edge, and a mock with no offset shadow, value tied to the ground, a land apron and a gravel foot reads as grounded. Built the same day (on by default, `old_rock`'s "no foot" plays the 12-11 rock): valleys cut by water in `crags`, the land's apron, notches where gullies leave the rock and `Map::scree` (`levelgen::foot`; not in the caves), read by the view from open ground's byte 1, because `terrain()` reaches only about half a cell past the rock's edge. Then the reviewers' last three: rock takes the planet's sun and sky colour like the ground (at 60%), its slope and value ease in over 4 cells from the edge, the long shadow is sharp at the foot and softer far out (`SKY_PEN`) with a contact shade round every foot, and the map's own soft rock (a nest's ring, hedges, gates) is drawn as rock with boulders, not as a laid wall (`draw::SOFT_ROCK`).

## Sources

- [Cliffs from above](../../Reports/cliffs-from-above-2026-12-04/README.md) (2026-12-04).
- [Mountains look review](../../Reports/mountains-look-2026-12-12/README.md) (2026-12-12).
- [Cliffs on open land](../../Reports/planet-cliffs-2026-12-04/README.md) (2026-12-04).
- [Cliffs, one attempt](../../Reports/rock-ranges-2026-12-05/cliffs/README.md) (2026-12-05).
- [Rock formations](../../Reports/planet-crags-2026-12-04/README.md) (2026-12-04).
- [Rock outlines as ranges](../../Reports/rock-ranges-2026-12-05/README.md) (2026-12-05).
- [The slime runs downhill](../../Reports/slime-downhill-2026-12-04/README.md) (2026-12-04).
- [Real height on the planets](../../Reports/planet-height-2026-12-04/README.md) (2026-12-04).
- [Planet generation review: looks and variety](../../Reports/planet-review-2026-12-03/README.md) (2026-12-03).
