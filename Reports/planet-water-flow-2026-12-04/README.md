# Moving rivers, wakes and water polish (2026-12-04)

Scott, 12-04 06:55Z on the water mock-up: "The water is the right direction
probably better than the original, but could still use some polish and
shine"; 06:56Z "I didn't literally mean shine" / "unless you actually think
that will make it look better"; 06:57Z "but could water be moving?" / "(in a
river)"; 06:59Z "when the solider move through it should disturb water and
rivers". Split from the planet review thread
([planet review](../planet-review-2026-12-03/README.md), *Built: water from
its shore*, #1162 the base). Page:
https://claude.ai/artifact/XcgnoRWYCx5K7GLP4F4Jes (`page/`).

## Built: the river's current and a moving surface

- **The current** (`look::river_flow`, once a map, `add_flow` in the
  window and the card dish): over a box 113 cells across round each water
  cell (`FLOW_REACH` 56), the water cells' second moments give the long
  axis and how long and thin the water there is. Strength
  `smoothstep(0.35, 0.7)` of the anisotropy; speed the strength times
  `40 / width` clamped to 0.5-1 (a 50-cell river 0.8 of full, a stream
  full). The axis has no way along it: the ways grow out from each body's
  strongest cell, widest first, each cell taking the way nearer its
  neighbour's, then every body is turned to run the way most of the map's
  water runs (pointed down the screen). A byte a water cell in the
  ground's byte 2 (5 bits the way, 3 the speed), which only crystals and
  walls use, so the view needs no new buffer and `sky_tile`'s layout and
  `mcell.z` bits 24-31 are untouched. Unit test: a 30-cell band runs one
  way all along it at speed 5+ of 7, a round pond's middle is still.
  Planet 4 seed 1 in false colour: one way along the whole river.
- **The surface** (`view.wgsl`, `flow_at`, `water_surface`): the swell, the
  wind ripples and two new parts are drawn from two copies of the pattern
  slid along current + a slow wind (`WATER_WIND`) for `FLOW_CYCLE` 2.4 s
  each and crossfaded half a cycle apart (the flow-map method), scaled back
  to one layer's contrast. Full current `FLOW_FULL` 2.6 cells a second.
  Measured on planet 4's river at zoom 6: the surface's best-fit shift
  between frames two steps apart is 1 to 3 px down the screen (the
  river's way); contrast pulses about 5% over a cycle.
- **Its clock**: the uniform's `water_t` (was `sky_spare0`), the game's
  time plus the share of a step the frame is past the last one
  (`View::set_water_time`, the bullets' `between`), wrapped to an hour; at
  15 steps a second the water jumped visibly at 60 frames before this.
- **Polish kept**: the sun on the ripples' crests in short pieces
  (`WATER_GLINT` 30, the crest band's top times a finer noise; full-length
  crest glints read as grey worms at zoom 12, and an earlier try's glitter
  streaks as rain), a little more on the current; foam flecks in the
  shallowest water by the bank (`WATER_FOAM` 0.7, depth under 0.5, more
  where it runs). Kept the value order: deep water stays darkest.
- **Drawn, not simulated**: the current bends the 11-09 "no drawn-only
  effects" ruling at Scott's ask.
- Cost: lavapipe shows none it can time; the 1070's at 4K comes through
  Engine and tools (base and prep), added here when measured.

Clips (lavapipe, same game each side, idle squad, 2-6 s at 1/15 s):
`page/{before,after}-{river-z6,river-z12,fen-z6}.mp4`; scripts in `raw/`
(`clip.sh NAME WGSL MAP X Y ZOOM START N`; before = main's `view.wgsl`
through `LARDER_VIEW_WGSL`).

## Next: wakes

The soldiers' prey trail is an Experiments switch, off by default, so wakes
can't come from it. Plan: a small ripple field in the view (a wave equation
on the water cells round the screen), pushed down under the slime's body
and each soldier in water, so moving through water sends rings out behind.
