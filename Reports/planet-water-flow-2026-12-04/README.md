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
- Cost: see *The 1070's cost* below.

Clips (lavapipe, same game each side, idle squad, 2-6 s at 1/15 s):
`page/{before,after}-{river-z6,river-z12,fen-z6}.mp4`; scripts in `raw/`
(`clip.sh NAME WGSL MAP X Y ZOOM START N`; before = main's `view.wgsl`
through `LARDER_VIEW_WGSL`).

## Built: wakes

The soldiers' prey trail is an Experiments switch, off by default, so the
wakes can't come from it. Instead the view keeps a wave field on the water
(`view.wgsl`, *The ripples*): a height a world cell in two halves, stepped
once a frame (leapfrog, the new step written over the step before's) over
the shown cells and a 12-cell rim (`ripple`), with dry cells held at 0 so
waves stop at the bank. What pushes it is the simulation's own: the
slime's body presses the water down where the look's thickness lies, and
each living soldier on a wet cell presses a disc of radius `WADER_R` 1.2
(`View::set_waders`, `ripple_stamp`), bobbing 2.5 times a second at its own
phase, so wading sends rings out and walking leaves them behind. Wave speed
`RIPPLE_C` 9 cells a game second, lasting `RIPPLE_TAU` 1.1 s; a step per
frame from the water's clock (none paused, none zoomed out past 2); drawn
from zoom 3 as the field's slope under the key light (`ripple_light`: the
sky on the lit side, a third as much dark on the far side, the sun's glint
on the steepest lit faces).

Tried and changed: `RIPPLE_SHADE` 34 showed nothing (slopes are about 0.1
a cell); at 220 with the dark side at full the wake's far side read as a
black hole, so the dark side is a third. Without the bob a squad left one
broad trough, not rings. A bug on the way: the headless films draw the
whole map and the near view each frame, and the far one reset the clock,
so no step ever ran; the clock now holds while zoomed out.

The dispatch's z count names the half a step writes, so one pass serves
both halves with no second uniform. The ripples need the uniform's two
spare words (`ripple`, `ripple_c2`) and binding 29 (`ripple_words`: two
halves of world cells, then 512 waders). Buffer: 8 bytes a world cell
(5 MB at 1x, about 31 MB at 6x).

Clips (planet 4 seed 1, `hand=rush`, the squad followed, 9.5-13.5 s):
`page/wake-z6.mp4`, `page/wake-z12.mp4`, and the same with the ripples'
light at 0, `page/wakeoff-*.mp4`.

## The 1070's cost (Engine and tools, 12-04 17:31Z)

4K, detail 50, 5 interleaved rounds, each merge against its own parent, the
same game both sides; raw output in the curve-out repo, commit 6ace0f70,
`reports/2026-12-04/perf-1070-rivers-1169-1173/`. Base pass min-max within
about 0.03 ms.

| Change | View | Frame | Base | Prep | Ripple |
|---|---|---|---|---|---|
| #1169 rivers | valley z6 (340,190) | +0.03 | +0.028 | 0 | |
| #1169 rivers | valley z12 | +0.04 | +0.044 | 0 | |
| #1169 rivers | wading (rush, squad,6) | +0.04 | +0.031 | 0 | |
| #1173 + #1176 wakes | valley z6 | +0.03 | +0.013 | 0 | 0.014 |
| #1173 + #1176 wakes | valley z12 | +0.05 | +0.039 | 0 | 0.007 |
| #1173 + #1176 wakes | wading | +0.05 | +0.013 | 0 | 0.014 |

The wade pass alone: 0.003 ms with soldiers in the water (a 10 s probe).
Both together: under 0.1 ms a frame at 4K, nothing else moved by 0.1 ms.

