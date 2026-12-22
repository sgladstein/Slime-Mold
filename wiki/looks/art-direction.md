---
title: Art direction for Larder World (the style guide)
kind: look
status: open
updated: 2026-12-22
sources:
  - Reports/art-review-2026-11-14/README.md
  - Reports/biome-ground-2026-11-15/README.md
  - Reports/bug-check-2026-11-15/README.md
  - Reports/crisp-terrain-2026-11-14/README.md
  - Reports/crystal-cut-2026-11-24/README.md
  - Reports/crystal-harvest-2026-11-14/README.md
  - Reports/dark-ground-2026-11-14/README.md
  - Reports/drifter-sheet-2026-11-24/README.md
  - Reports/droplets-2026-11-18/README.md
  - Reports/fallen-soldier-2026-11-18/README.md
  - Reports/flinch-look-2026-11-17/README.md
  - Reports/front-tell-2026-12-10/README.md
  - Reports/ground-edges-2026-11-14/README.md
  - Reports/heal-directions-2026-12-04/README.md
  - Reports/heal-heartbeat-2026-12-05/README.md
  - Reports/heal-looks-2026-12-04/README.md
  - Reports/heal-looks-redo-2026-12-04/README.md
  - Reports/hud-review-2026-11-30/README.md
  - Reports/levelgen-review-2026-11-14/README.md
  - Reports/lure-rings-2026-11-18/README.md
  - Reports/mini-boss-look-2026-11-16/README.md
  - Reports/miniboss-before-after-2026-12-02/README.md
  - Reports/miniboss-guide-2026-12-02/README.md
  - Reports/miniboss-look-2026-12-02/README.md
  - Reports/path-look-2026-11-28/README.md
  - Reports/planet-ground-2026-11-20/README.md
  - Reports/planet-height-2026-12-04/README.md
  - Reports/planet-review-2026-12-03/README.md
  - Reports/planet-trees-2026-12-04/README.md
  - Reports/polish-review-2026-11-24/README.md
  - Reports/raised-walls-2026-11-18/README.md
  - Reports/river-look-2026-11-14/README.md
  - Reports/sim-use-2026-11-17/e2b-look.md
  - Reports/slime-feel-2026-11-28/README.md
  - Reports/slime-goo-2026-11-28/README.md
  - Reports/slime-trail-2026-11-28/README.md
  - Reports/slime-veins-2026-11-28/README.md
  - Reports/soil-materials-2026-11-14/README.md
  - Reports/soldier-skins-2026-11-19/README.md
  - Reports/squad-heads-2026-11-18/README.md
  - Reports/value-order-2026-11-15/README.md
  - Reports/view-cost-2026-11-21/README.md
  - Reports/visual-review-2026-12-22/README.md
code:
  - LumpLook
  - theme
---

# Art direction for Larder World (the style guide)

## Now

One look for the whole game, which every graphics thread follows: **living
light on dark ground**. The slime is the brightest, warmest, most detailed
thing on screen; the ground is dark and quiet; hard shapes (rock, walls,
crystals) are crisp; your units are high-contrast and countable; light
(muzzle, impact, crystal charge) only ever shows something the simulation
did. The first review (11-14) found the slime out of focus, cell stairs on hard shapes, an uncountable squad and a HUD over the fight; by 68870d0 those are fixed and the ground dark (#247); open: the tint discs, a pebbly frontier, flat grey spent crystals and the map editor ([review](../../Reports/art-review-2026-11-14/README.md), *After*).
Since 2026-11-17 the Look and interface lane holds this guide and its
ranked look jobs, in the owner's order.
The 12-22 adversarial review, filmed at the owner's own settings (4K, World detail 50%, zoom 8 and 12), finds the direction right but rule 2 broken: soldiers measure darker than the slime and the crystals. It ranks eight findings, squad first; none is built yet ([visual review](../../Reports/visual-review-2026-12-22/README.md)).
The 11-24 polish review ranks fifteen spots that still look unfinished, worst first: the slime soft and smeared at zoom 6 though crisp from far out, cell stairs where it meets water, crystals drawn as flat cubes, spent crystals as grey umbrellas, marks crowding a big squad, and a HUD that reads as a developer panel ([polish review](../../Reports/polish-review-2026-11-24/README.md)).

## The rules

1. **The picture is the data.** Every pixel comes from a field or a game
   state; no painted pulse, no stamps, no outline or threshold on a graded
   quantity (owner 11-09/11-10, [decisions](../decisions.md)). An effect is
   light on a real change, lasting as long as the change: Noita looks the
   way it does because the world changes, the glow only shows it.
2. **Value order, darkest to brightest**: ground; rock and walls; thin slime
   film; crystals; thick slime veins; your units; light (muzzle, impact,
   burning). A thing that matters more is never darker than one that
   matters less. Check by turning a frame grey: the order must still read.
3. **One hue a role.** Ground cool and low in saturation (slate, dark loam);
   rock neutral grey; walls warm grey whose brightness is their health; the
   slime warm gold to amber, grey as it starves (#212's ramp), each enemy
   species its own hue (the Swarmer lemon, the Sporer coral, the Grudge
   copper, 11-24); crystals the only cyan (`theme::ENERGY` family);
   your team cream and olive with one accent colour; danger red
   (`theme::BAD`) for warnings only; plants muted green (the fen's moss
   olive-brown, the caves' fungi mauve-grey), the core planet's flora
   purple-magenta (hue 290-320), the only purple on the map; starfall's ore molten gold in dark rock and a boss core a crimson gem, both lit by their own heat, with a fall's warning ring the danger red (2026-11-21, [run](../world/run.md), *Starfall and boss cores*)
   ([review fixes](../../Reports/review-fixes-2026-11-15/README.md)); a
   mini-boss its members' own skin, by kind (`LumpLook`): the hunter
   violet (skin hue about 265, core 280), the wanderer pale bone, the
   leech near-black ink whose core turns the charge's cyan as it drinks a
   pump, the sapper ember crimson at your
   walls, the mortar (11-20, planet 4 on) moss green lit by an acid core,
   saturated where the plants are muted; the pinwheel (11-20, planet 3 on)
   deep cobalt with a sky-blue core, bluer and darker than the hunter's
   violet, its three arms the members' own; dark, mid and pale, parting by value as well as hue; not
   bronze (owner 11-16); its colour, dome and core light all from where its
   members are (once out on its errand, wherever they stand, however thick
   the slime round them); a packed body keeps swelling with its members past
   its dome's full cover, so a gathering or rooted one shows folds, not a
   flat slab, and one sitting on a crystal is drawn over it (11-21), and a broken or spent one's look drains into the slime
   over its 1.5 s fade ([mini-boss look](../../Reports/mini-boss-look-2026-11-16/README.md),
   round 2; the hunter kept violet 11-19). A new colour needs a role nobody has.
   In play (owner, 12-02) they read only as colour: the body takes the slime's shape. Plan: a tell first (skin darkens, membrane burns), then a silhouette per kind with the new behaviours, skins at zoom 10+ last ([mini-boss looks](../../Reports/miniboss-look-2026-12-02/README.md)). Built so far: the tell (#1067); the pouncer's lift shadow and its thrown members keeping its colour (#1072), the shadow redrawn after his "not even close" (12-02) as the body's own shape cast down the light, following it through the air, softer the higher it is; a whole buried burrower not drawn at all, only a dome of ground the size of its body with a ring of cracks round its rim moving over it (his pick of four, 12-03) (the 12-02 brown slab read as "a body in a dirt skin", and the ground-coloured patch of #1121 as "just changes appearance"); the Wrecker (the base-eater, 12-02) magenta with a hot pink core; the burrower's seed as a rust stain under a gold film that heaves the sheet, its colour flooding back as it rises (#1084); the roller's front membrane burning as it rolls, and its hub and bands turning over its body with the ground it covers (12-03), and shells flying in their boss's colour, on a lob from their thrower (lifted off their shadow and swelling at the top, so one clearly crosses a wall; 12-03); a herald's surge keeping its colour as it streams out thin (not yet where it reaches the squad). Skins per kind, static, bending the everything-is-the-simulation rule, shown from about zoom 4 (fading in over 3.5 to 5.5 screen pixels a cell) so a boss at rest reads as its kind at zoom 6: hunter plates, burrower segment bands, siphon veins, herald rings, the mortar's lit crater vent, the roller's lit hub (nothing over its arms, which are the engine's). After the 12-02 review the tell shows only before a move that hurts, fades out as the move starts, and keeps the bone herald pale. Each kind's moves, stats by planet and real-time clips: [mini-boss field guide](../../Reports/miniboss-guide-2026-12-02/README.md) (the Mortar's clips re-filmed after its aim fix, #1107: its shell now comes down round the squad, as scattered drops rather than a ring). Before and after for his 12-02 notes, with the Siphon, the Herald and its feeler (one rope reaching toward the squad before a surge), the Pouncer balling up in mid-air, the Burrower gone under (no hole, no body, only the heave), the Wrecker closing over its building and the new Siege lobbing over a wall: [mini-boss moves](../../Reports/miniboss-before-after-2026-12-02/README.md).
   The ground follows this since 11-14 (slate, flat luma 38; [dark ground](../../Reports/dark-ground-2026-11-14/README.md)). Each soil has its own material from the soil field since 11-14 (sand ripples, clay cracks, ash speckle, dark water with a smooth edge and shore, raised rock with a lit rim), so planets read apart in grey; the ripples bend and fade out below zoom 3, and barren ash sits a clear step under rock ([soil materials](../../Reports/soil-materials-2026-11-14/README.md)). Water is a clear step darker than any ground, deep water darker again toward its middle, with a shallow margin, waterline and damp bank; since 12-04 every pond, pool and stream deepens from its shore (the share of water on rings 1.5, 3 and 5.5 cells round, and of the deep cells on the outer two, worked out once a cell in `prep`, `water_cell`), from the bed showing at the bank (about 20) to about 11 in the middle, and a river darkens over about five cells toward its deep run (before, the deep cells drew a hard-edged black block in their square outline); its surface carries the planet's sky in slow swells, less over the deep, and wind ripples from zoom 3 to 7 (`WATER_SKY`, `WATER_RIPPLE`) ([planet review](../../Reports/planet-review-2026-12-03/README.md), *Built: water*); since 12-04 it moves: a river's surface slides along its current, worked out once a map from the water's shape (long thin water runs, round water stays still under a slow wind; `look::river_flow`, `flow_at`, `water_surface`), with the sun's glints in short pieces on the crests (`WATER_GLINT`; long glints read as worms or rain) and foam flecks in the shallowest water at the bank (`WATER_FOAM`); the current is drawn, bending the 11-09 ruling at the owner's ask; wakes are simulated: a wave field on the water pushed by the soldiers wading and the slime's body, drawn as the light on its slopes from zoom 3 (`ripple`, `ripple_light`); both cost the 1070 under 0.1 ms a frame at 4K ([moving rivers](../../Reports/planet-water-flow-2026-12-04/README.md)); bridges are plank decks; soft rock at full health is a mid-grey under thin slime ([river look](../../Reports/river-look-2026-11-14/README.md)). Play is assumed zoomed in (owner, 11-14 20:21Z): every boundary between grounds, soils, water and plant patches and kinds, is drawn crisp at the pixel up to 24 px a cell, and no texture shows the cell grid ([ground edges](../../Reports/ground-edges-2026-11-14/README.md)); a shortcut past the soil spline must cover all 4 x 4 cells it reads, or the shore and bridge shading steps at cell middles; the full test costs about 0.2 ms of GPU a frame on the 1070 ([bug check](../../Reports/bug-check-2026-11-15/README.md)). Value order since 11-15, on every planet: ground 41-51, rock 50-60 (hedges and rubble too), soft rock 60-72 darkening with damage, thin slime above rock with a shade floor on its far flank, crystal faces 110 and up, thick slime 140 and up; shallow water about 20 above deep (11-28: open shallow water lit by its gloss had come out at the ground's value on planets 8 and 10, so `WET_RGB` and `FEN_WET_RGB` are a quarter darker: shallow 27-31, deep 8); off the map is darker than cave rock; hedges are lumpy and grained, not tubes; the rock bevel is at most 5 px; below zoom 1 and on the minimap each cell is drawn from the shaded materials ([value order](../../Reports/value-order-2026-11-15/README.md)). Each planet's plain soil has its own hue at every zoom and its own close look from its biome (the map's `flora`): brown meadow loam, tan barrens hardpan, olive fen mud (the loam a dark umber and the mud olive since 11-21: before, both read as the same slate at play zoom), warm valley silt, red-brown jungle humus, neutral highland gravel, blue-grey cave dust, the texture in from zoom 3 to 8, all kept in the ground's value band; thin film has an absolute floor of 95 before shading over any ground ([planet ground](../../Reports/biome-ground-2026-11-15/README.md)).
4. **Sharp at every zoom, 1 to 24.** Hard shapes have exact edges worked
   out at the screen pixel and antialiased over one pixel; no cell stair is
   visible at any zoom. The slime's edge is where its walker density falls
   off, soft over at most two pixels at zoom 6 and closer; no blur wider
   than that anywhere in the world view. Rock, walls and rubble meet it
   ([crisp terrain](../../Reports/crisp-terrain-2026-11-14/README.md); crystals show live charge and glow where taken, [crystal harvest](../../Reports/crystal-harvest-2026-11-14/README.md)).
   A crystal is a cut gem (a bevelled rim, a twelve-facet crown, a darker
   table); a spent one lies low and rock-dark, its rim crumbled
   ([crystal cut](../../Reports/crystal-cut-2026-11-24/README.md)). Its two
   fracture lines went on 11-28 (owner: "randomly oriented sharp lines ...
   should be improved or removed"): they showed nothing the game did.
5. **The slime looks alive.** Thick parts raised and glossy (one key light,
   top left, a specular highlight), thin film translucent over the ground,
   grain only where walkers really are sparse (the frontier), and motion
   you can see in a two-second clip.
   A slime's thin film ends at its own trail's contour, about a cell wide,
   and takes the light, never a halo fading over many pixels
   ([Drifter sheet](../../Reports/drifter-sheet-2026-11-24/README.md)).
   The states play hangs on read at zoom 6 within a second, all from the
   data: a cut-off piece withering loses light and cools as its energy
   drops while the fed body stays brightest; a panic lean shows as a
   brighter, denser front facing its target; a shot's hole is clear the
   moment it opens (it refills in about 2 s); slime under the alarm (backing
   off from fire, or called by a siren) flushes warm orange, deepest where
   shots land now, and bare ground shows no alarm (`flush_at`); a slime front about to attack heats round its home crystal to a hotter, glossier gold as its muster's core grows, and its edge glows in the last second or two as the calls, holders and go call collect (`front_at`, 12-10; [front tell](../../Reports/front-tell-2026-12-10/README.md)) (alarm:
   [flinch look](../../Reports/flinch-look-2026-11-17/README.md)). Check: a three-frame strip
   (fed, cut at +30 s, leaning) turned grey still shows the difference
   (game designer review, 11-14).
6. **Units read at zoom 6.** Every soldier countable (figures never draw
   exactly on top of one another), its facing visible, selection a thin
   ring (one ring round a squad, never crossing rings), health shown only
   under 70% or for 2 s after a hurt (the squad's health is on its tile),
   a squad's number on a small dark plate; the dead look dead; buildings show their
   state (rising, hurt, working) in their sprite (soldier sprite A's style,
   owner 11-11 16:48Z). A selected squad's planned path is chevrons drifting along
   the way it will really walk, cream on a dark pen (red for a fight), wide
   enough to keep their size at any UI scale; queued goals numbered (owner's
   pick 11-28; [path look](../../Reports/path-look-2026-11-28/README.md)).
7. **The HUD serves the fight.** In play the HUD covers at most about 15% of
   the screen, collapses when nothing is selected, and never sits over what
   the camera opens on. Its look stays the `theme` set in `ui.rs`.
   One glyph, one meaning (owner 2026-11-30: Harden and Repair had shared
   the chevron): no two buttons share an icon unless they do the same
   thing, and a building's buttons keep one slot each, Repair first and
   Demolish last. Where the card is too narrow for names, a square button
   still shows one word under its icon (his pick B; [HUD review](../../Reports/hud-review-2026-11-30/README.md)).
   A button's name is one phrase, never a label and a colon ("Defend", not
   "Fire: defend"); an empty gun strip is one quiet line, not a box; the
   coaching line stands clear of the chips on the bar's top edge.
   The mouse cursor says what a click will do (owner 11-21): a crosshair
   while a squad is commanded, its own look for every command waiting for a
   point, the arrow lit over anything clickable; all drawn by the game as
   system cursors with one outline, shadow and top light, in the roles'
   colours (`cursor.rs`, [sheet](../../Reports/cursors-2026-11-21/sheet.png)).
8. **Shapes the owner fixed**: crystals are hexagons; shots stop at the
   first slime (owner 11-11 15:50-16:48Z); soldiers wear their Armour:
   olive, slate, dark camo (11-19, [skins](../../Reports/soldier-skins-2026-11-19/README.md)).

## How a look is judged and shipped

- Look in motion, at zoom 6 and 12, never stills alone (owner 11-12
  14:28Z): a before and an after clip of 5 to 10 s on an Artifact page, and
  one line for the game's "what is new" list. Small choices are the lane's
  and the owner vetoes in play; a blind A/B with the key off the page is
  kept for a choice that sets the whole art direction (11-17).
- Quote the frame cost on llvmpipe, before and after.
- A look lands when it works and can be seen (testing rule, 11-12 17:26Z):
  if a better look changes balance, retune the numbers, don't keep the
  uglier look.
- One owner: the Look and interface lane reviews every lane's visible
  change against this guide.

## Owner's word

- 2026-11-14 01:49Z: "Graphics need a big improvement. The crystals are pixelated. The slime looks very blurry/out of focus. The flashes of chaos bullets are really bad."
- 2026-11-14 01:50Z: "The bullets shouldn't just be flashy effects. Research how noita does their wand animations."
- 2026-11-14 02:24Z: "I want another thread to review all graphics ... We need to polish this game up"
- 2026-11-17 17:39Z: "we should explore all your suggestions, priority in the order that you listed A->B->C->D"
- 2026-11-19 00:08Z: "multiple looks could eventually apply to different slimes"

## Look jobs, ranked

In the owner's order; A is Milestone 1's look test (`NOW.md`, exit test 2).

**A. The fight round the squad**

1. Done (11-17, 18): the flinch on the slime alone ([flinch look](../../Reports/flinch-look-2026-11-17/README.md)); the Lure's rings ([lure rings](../../Reports/lure-rings-2026-11-18/README.md)); flushed and set slime apart ([settled](../../Reports/sim-use-2026-11-17/e2b-look.md)); droplets of slime ([droplets](../../Reports/droplets-2026-11-18/README.md)); the fallen in blood ([fallen](../../Reports/fallen-soldier-2026-11-18/README.md)).
2. A hit is the slime's own reaction: the hole and how it closes (shots fly as comets). 11-21: a shot crossing its own squad is dimmed until it clears the front (`draw.rs`, `IN_SQUAD`), so a 40-soldier squad at zoom 12 is not a field of streaks; the hole that holds is Enemy's #670 (crater cells shut to walkers), A2's view side needs no extra drawing with #670 in (a dark charred notch with the engine's embers, closing in about 1 s). The fallen are inked and rim-lit as the living are (11-21).
3. Done (11-18): a squad countable by its heads ([heads](../../Reports/squad-heads-2026-11-18/README.md)).
4. Done (11-18): no light past its damage; biting slime crimson ([bite](../../Reports/biting-slime-2026-11-18/README.md)).
5. Done (11-18): status slime glows rose ([mind](../../Reports/mind-status-2026-11-18/README.md)).
6. Checked (11-18): fire at zoom 12 has no cell steps.
7. 11-24 (Direction's Look A ask): what hurt a soldier reads as it lands. The health it just lost stays on its bar for 1.2 s in the colour of what took it (the slime's crimson, fire's ember orange, its own blast white-hot, a falling star violet; `hurt_colour` in `draw.rs`), as long as the damage and no longer; its own squad's blast throws it a third of its size from the blast's middle (`KNOCK`); the fallen alert names the killer.

8. 12-04 (owner: "Healing needs an animation"), settled 12-05: healing is light on the ground, nothing drawn. A held crystal someone heals by beats once a game second; a ripple of light runs out through the squad (`Light::ring`, a band of light lighting the ground's relief) and each healing soldier stands in a pool of light as bright as its healing, swelling as the ripple passes; the health bar shows while healing, its growing edge mint. Rejected on the way (his words): swaying strands ("an alien tentacle attaching to their brains"), drifting motes ("bugs flying around them"), streams and sparkles, and drawn rings ("more looks like just a circle") ([heartbeat](../../Reports/heal-heartbeat-2026-12-05/README.md), [looks](../../Reports/heal-looks-2026-12-04/README.md), [redone](../../Reports/heal-looks-redo-2026-12-04/README.md), [directions](../../Reports/heal-directions-2026-12-04/README.md)).
**B. The slime itself**, a look a slime (owner, 11-19): Sprawler dashes (done, `SlimeLook`; 11-21 their light goes to a deeper amber, `THREAD_RGB`, not the pale gold every other slime's specks take, which read round the squad as the shots' own tracers, Direction's call for exit test 2); the Trunk's cords, its trail a translucent tube off the body (11-20, [cords](../../Reports/trunk-cords-2026-11-20/README.md)), on its trail's contour since 11-24 ([cord edge](../../Reports/trunk-cord-edge-2026-11-24/README.md)); the Swarmer swelling into raised beads where its alarm is (11-20, `SlimeLook::Swell`); the Sleeper's dormant crust, a dull matte rind where its walkers sleep and gold where they wake (11-20, `SlimeLook::Dormant`); the Dozer's nap on planet 8, a pale straw crust asleep and the Swarmer's lemon and swell awake (11-24, `SlimeLook::Doze`, [Dozer's nap](../../Reports/dozer-nap-2026-11-24/README.md)); the Grudge's scars, the ground it was hurt on darkened and its slime there paler scar tissue (11-20, `SlimeLook::Scarred`); the Sporer's spores in flight as small seeds with short tails, not tracers (11-21, `SlimeLook::Spores`); each late slime its own colour at rest, the Swarmer lemon, the Sporer coral, the Grudge copper, the rest gold (11-24, `species_hue`, [species hues](../../Reports/slime-species-hues-2026-11-24/README.md)); the slime's levels by crystal (#864, 11-26, `level_rgb`, orange to indigo) fail rules 3 and 5 on later steps, flat violet, plum and crimson that the hunter, the bite and the core world's plants already hold; three options went to the owner on 11-28 and he kept today's (05:37Z: "Todays colors are still best. I like the vibrancy. All your new suggestions are too monotone."), so the levels' vivid hues stand and bend rule 3 by his word ([level colours](../../Reports/slime-level-colours-2026-11-28/README.md)); the body lit from its food (11-28, the owner's pick of the slime up close: a packed body's only varying data is its walkers' energy, a hill over each crystal, so the body rises, glows and shines by it and dulls at the hungry rim, `fed_mat`, [fed glow](../../Reports/slime-fed-glow-2026-11-28/README.md)); veins inside the thick body, an experiment behind Enemy's Streaming slime (owner 08:26Z: "It doesnt default to on"): lanes glossy and lit a little from inside where the walkers head one way, seams darker where their headings cancel (11-28, `vein_mat`, [veins](../../Reports/slime-veins-2026-11-28/README.md)); the slime reads as a filter on the simulation (owner 11-28 18:10Z): red octagons from the level colour's ratio, count-noise relief, an embossed rim; three feels mocked up ([slime feel](../../Reports/slime-feel-2026-11-28/README.md)); he picked living goo (19:22Z: "Living goo looks best. Work on improving the difference/transition between the thick slime visual and the individual walker visual"), built the same day: one translucent material by thickness (Beer-Lambert, no gel-to-opaque band), the level colour in with the walkers that carry it (no rings), the body kernel tapered (no octagons), a softer, broader light on the slime only (no embossed rim or hammered relief), loose walkers as beads joined by necks, specks in the slime's own colour ([living goo](../../Reports/slime-goo-2026-11-28/README.md)); it bends the 11-14 bubble-wrap ruling a little, a small cluster now a low dome of goo; then the trail (11-28 21:43Z: the Trunk's flat gold area had no walkers; it was the trail drawn as slime, still while the walkers moved): stain, none, thin goo, a wake and dried crust were mocked up, with a softer edge (no yellow outline, a see-through margin from the body's count), and he picked no trail (11-29 04:17Z: "no trail was still best"); the veil constants are 0 and stay tunable in the viewer ([slime trail](../../Reports/slime-trail-2026-11-28/README.md)); set slime as a hard material (raised 11-18, [raised walls](../../Reports/raised-walls-2026-11-18/README.md)); the Trunk's tell (12-11): the shot amber heats as its spreading charge climbs, deep orange, then pale near-white with a hard gloss before it springs, hotter and whiter than the body so it reads as charging, not melting (`amber_mat`, `AMBER_CHARGE`, [amber heat](../../Reports/trunk-amber-heat-2026-12-11/README.md)); loose specks that read as one body, not pebbles (the Sprawler's threads lie in a faint film of their trail since 11-20, `THREAD_VEIL`); the origin's look once Enemy builds it; the slime at map scale (12-11): below zoom 6 the body was drawn from a grid half as fine, so a big body was a flat orange lake at zoom 2-5; `View::fine` now gives two fine cells a cell from zoom 2 (`FINE2_ZOOM`, was 6), so the walkers' crinkle shows there too, and a crystal's cut lines show from zoom 2 ([map scale](../../Reports/slime-map-scale-2026-12-11/README.md)). Every slime's fight as it plays today, zoom 6 and 12 (12-14, [slime films](../../Reports/slime-films-2026-12-14/README.md)).

**C. Planets and terrain**: stronger grounding (faint shadows at play zoom; 11-21: each building casts its own silhouette away from the light, `BUILD_CAST` 0.22 of its radius in two taps, `BUILD_SHADOW` 0.5, over a faint contact disc, so a turret no longer reads pasted on; 11-20: each crystal casts its hexagon swept away from the light, `GEM_CAST` 0.55 of its radius times its height share, at most 8 cells, `GEM_SHADOW` 0.6 dark at its foot, on the slime as on the ground; rock's cast `TER_CAST` 1.6 cells, `TER_SHADE` 0.55); done 11-20: rock as stone (#534), planet 1's meadow in patches by the water (#535), a spent crystal a cracked husk of frosted glass (rays and chords from a blow at its middle, coming in as the charge goes; `GEM_HUSK`, `GEM_SHARD`, `GEM_RAYS`, `GEM_SPENT` in `view.wgsl`; since 11-24 lower, rock-dark and crumbled, see rule 4); a crystal under the slime shows its charge, the mould's film over it thinning by `GEM_THROUGH` of the charge left, so a full one is cyan glass under a gold veil and an eaten one sinks under the gold (11-21); one visual trait a planet that only it has (planet 1 done; 11-20, planets 2 and 3: the slime's trail on bare land, as pale dust tracks on the barrens, `DUST*`, and a wet slick with a cool sheen and glints in the fen, `SLICK_*`, both in `shaded` from `trail_lin`; 11-24, planets 4 to 8 by biome: the valley's river scum, the jungle's undergrowth wilting, the highlands' gravel gaps filled with dried residue, the caves' phosphor pins, the core world's flora lit along the trail, [trail traits](../../Reports/planet-trail-traits-2026-11-24/README.md)). Also 11-20, planets 2 and 3's ground and plants, as planet 1's meadow ([barrens and fen ground](../../Reports/planet-ground-2026-11-20/README.md)): the barrens' hardpan as mud plates with curled rims (`HARDPAN_*`), its barren bands a salt pan at the ash's value (`SALT_*`), thorn scrub dark olive with straw tips; the fen's reeds as standing blades in tussocks and its moss as cushions; their plants cast shadows away from the light (`Form::fall`, `PLANT_SHADOW`). Round 2: the fen's water green-black bog water at the navy's values (`FEN_WET_RGB`, `FEN_DEEP_RGB`), rock by planet (`rock_tint`: barrens sandstone in beds, `STRATA`; fen wet stone with moss patches, `ROCK_MOSS`). 12-03, each planet its own light (the owner's "make it look better"): a sun colour, a sky colour in the shade and a sun height that sets how far rock's long shadow reaches, by biome, divided by luma so the value order holds (`planet_sun`, `planet_sky`, `planet_rise`); bare ground darker where it is damp; the caves dark, lit only by their crystals by charge, the slime's trail and gunfire, the slime itself kept lit (`sky_tile` in `prep`, read with the material, `cave_rock`; [planet review](../../Reports/planet-review-2026-12-03/README.md)). 12-04, water from its shore: depth from the share of water round each cell, the bed at the bank, the sky's swells and wind ripples on the surface (rule above, *water*); calmed 12-11 and 12-12 on Scott's word ("writhing and flashing"): the crests fade in by drawn pixels a cell, not the look zoom, so they never alias below 100% World detail, and no glints ([water calm](../../Reports/water-calm-2026-12-12/README.md)). 12-04, real height from the planet generator (the owner: rock shaped in world generation, not painted on): the land climbs in terraces (a bench, then a bank over 40% of the step, so each step has a lit and a shaded bank under a high sun), rock rises from it with a spine along its middle and leans its top with the land, the soil a shade lighter high up, rock's long shadow over the land's difference; the land casts no long shadow of its own ([Height](../world/height.md), [report](../../Reports/planet-height-2026-12-04/README.md)). 12-04, trees from the planet generator (the owner on the mock-up drawn by the shader alone: "Your tree/plants look like floating green clouds"): each a crown of leaf clusters with height, lit toward the sun, dark in its folds, over a dark ring at its foot, its shadow cast from the trunk down the sun (a tree stands about twice its crown's width, so the trunk's shadow joins the crown to its shadow), a fir's a cone's wedge; by biome oak, fir, willow, jungle giant, acacia, dead snag, cave cap and the core's purple tree, in the plants' muted greens below the thin slime; burning, its leaves go to char and embers and its limbs show, then a charred snag stands; under the slime as the plants are; no cast shadow in the caves; on the hills a tree's shadow falls on the land, longer down a slope away from the sun, and a crown up the hill covers one below (`tree_px`, `tree_one`, `TREE_SHADE`; [trees](../../Reports/planet-trees-2026-12-04/README.md)).

**D. Menus, shop and screens**: the star map's route (11-28, the owner: "It does not at all look like you are selecting a path of planets"; he picked A of three mock-ups, [route options](../../Reports/star-route-options-2026-11-28/index.html)): round two the same day (his notes: fog ahead, realistic planets, no wobble and no hard lattice angles; [round two](../../Reports/star-route-round-two-2026-11-28/index.html)): the planets are lit worlds worked out on the GPU from their world type and their own seed, so none repeat (`canvas.wgsl` `planet_rgb`), they stand in rows and the lanes run as a transit map's, level with one rounded slant between lanes (`transit`), past two steps after the one ahead the map is fog to the home world; the route taken a solid trail, the three ways on solid arrows in their difficulty's colour, "YOU" over the planet just won, the far future fading toward the home world, and no column band; win and lose screens with the planet's numbers (done 11-18, [ends](../../Reports/end-screens-2026-11-18/README.md); 11-22, Milestone 1 test 6: each card's line under the title is one sentence of what happened with its numbers, `lead` in `draw.rs`: when, the slime's walkers against its peak, the soldiers lost; a won planet's line says what earned each star and what the missing ones ask for, `star_line`; a lost or won run counts the planets freed and their stars. It replaced the slime tier's landing sentence, which the landing alert keeps); a landing, a win and a loss that happen in the picture (the landing done 11-20: the soldiers drop in one by one over their shadows, `draw::landing`; a dust ring at their feet tried and dropped as a drawn pulse; the end done 11-20: the world plays on for 2.4 s with the clock held and the camera drawing back before the card, `ending.rs`); then the shop and the menus. The origin, 11-24 (Milestone 2): the slime's heart on its home crystal is a near-black crust lit hot orange from inside where its members pack, and the goal line names it with its members left and the floor it breaks at (`origin_line`). HUD, 11-27 (owner: the slime's size "much more visually and intuitively", the HUD "as unobtrusive ... as possible", a goal line that ran onto rows of its own): in a run the top bar's middle is the slime's gauge (`SlimeGauge`, `gauge_bar`); since 11-30 (owner: while it grew the bar sat full) its track is the planet's most and is never drawn, so the bar lengthens as the slime grows: a tube of goo to its size now with specks streaming to the tip while it grows and back while it shrinks, the empty skin of what was cut out to its most with the torn end red for 4 s, a small dot under its landing, the Swarmer's rush as a red mark (`canvas.wgsl` GOO; [six rounds](../../Reports/slime-gauge-2026-11-30/README.md)); the heart and the stalemate are red pills (`run_alarms`) beside the tell and the twist, all in the bar's row where they fit (one row on 1080 lines up to 125%), else one row under it; the goal itself is read on the landing card and the pause menu ([page](../../Reports/slime-gauge-2026-11-27/README.md)). HUD, 11-22: five or more squads keep full-height tiles, compact (key, big soldier count, bar, an AUTO dot) and past about nine two rows of small ones, never squat "1: 4" boxes; a state word is whole or absent (`Hud::squad_tiles`). Shop, 11-20: the counter's offers as shelf rows with their one-line effect (`shelf_row` in `start/shop.rs`; bends shop B's half-size tiles while every offer fits on one page); an empty bag as one strip saying what it holds, and the pane's idle page without the top bar's heading again; the shop dimmed darker behind, and its rows taller with the whole text when the counter has room. 11-21: up to six offers on a counter with room are a hand of tall cards centred on it (`hand`, `hand_card`: band, large icon, name, price, all it does, pips), where shelf rows at their tallest left half the counter dark; bends shop B's half-size tiles further. With nothing picked the pane shows the planet ahead as a small map (`start::Glance`, built in `menu::glance_of` from the level generator's map: ground in 64 coarse cells at the game's values, crystals cyan, the slime's home crystal amber in a glow, the landing a white ring). Menus, 11-20: the main menu's dish fills the window, with a shade under the title, and is a run's planet 1 to 4 (the Fork while a sandbox map is picked). 11-24, a pass at 4K and 250%: a hand card grows to show all it says (`hand_need`; its face grows a seventh only where the fullest card still fits), the pause card hides the planet's introduction and the coaching behind it, and the inner pages (Options, Campaign, What is new, Past runs) run wider (note pane to 600, list to 760) over the dish dimmed at 185 of 255.

Also open: the 1070 cost of the new looks: the 11-21 batch timed the view's `base` pass at 3.4 ms of a 5 ms frame; part by part ([view cost](../../Reports/view-cost-2026-11-21/README.md)) the plants 1.04 ms, soil 0.49, all of `shaded`'s lighting 2.65, and the plants' crowns are now skipped under the slime (no saving measured in the larder shot, little slime over plants there; the plants' cost is on bare ground); a second pass (11-21) skipped far crowns' clump noise and shared the slope's height reads; the 11-22 1070 batch (planet 3, 35k slime, `base` 5.6 ms) found the shared read 1.27 ms slower, so it is reverted, the crown layer about 2 ms (its 3 x 3 neighbours per kind per pixel), and on Scott's 4K screen the world now draws at half size by default (World detail, Options, Screen)); the first review's open issues ([review](../../Reports/art-review-2026-11-14/README.md), *Who takes what*).

## Sources

- [Art review 2026-11-14](../../Reports/art-review-2026-11-14/README.md).
- [Planet art review 2026-11-14](../../Reports/levelgen-review-2026-11-14/README.md).
