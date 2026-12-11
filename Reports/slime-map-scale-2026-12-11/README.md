# The slime at map scale (2026-12-11)

Look, sound and frames lane, the owner's look order B (the slime itself).
The roadmap review (12-10) found that at map scale the slime "reads as
paint, not a creature": the Drifter's home body a flat orange lake, the
crystals big flat hexagons.

Page: `index.html` here (before and after stills at zoom 2, 2.5 and 4, a
6 s clip at zoom 3, the crystal at zoom 4).
Film: `run=2:1 mode=squads hand=greedy centre=80,118,Z at=150` (planet 1
of run 2, the Drifter's home at 2:30; the clips `at=140,140.1,..,145.9`).

## What was flat, and why

- At zoom 6 and up the home body has a fine wet crinkle: `prep` works two
  fine cells a cell there, and the 40% of the sharp walker count the body
  keeps (`dense`) shows its walkers' clumps. Below zoom 6 `View::fine` gave
  one fine cell a cell, so every Gaussian in `prep` was twice as wide in the
  world and the count noise averaged out: the body was one smooth sheet of
  saturated orange with a bevelled rim.
- What else varies inside the body: only the walkers' energy (`fed`), a
  broad hill over the home crystal (debug render: about 0.5 over the lake,
  1 by the crystal). Tried as relief and as tone:
  - FED_RISE x4 below zoom 6 and the goo's light gain x2: the rim gained
    a lit and shaded bevel, the inside stayed flat (the hill is too broad
    to light).
  - FED_E from (0, 2) to (0.8, 2.2), so the lake reads hungrier: the lake
    goes duller and browner, still flat. Neither kept.
- The crystal: its cut lines (`seam`) faded out from zoom 5 to 3.5, so
  under the slime's film it was a pale hexagon with no edges.

## What changed

- `View::fine`: two fine cells a cell from zoom 2 (`FINE2_ZOOM`; was 6).
  The body's crinkle at zoom 2-5 is now zoom 6's, smaller. It boils as
  the walkers move, as at zoom 6 (the picture is the data). Zoom 6 and up
  are unchanged.
- The crystal's seams show from zoom 2 (fade 2 to 3).

## Cost

`prep` works 4 times the fine cells it did at zoom 2-6. At zoom 2 with 2
fine cells a cell it has as many cells as at zoom 1 with one, which ran
already (`grid` sizes the buffers from `FINE2_ZOOM`), so no zoom costs more
than zoom 1. Not timed: the cloud has no GPU; asked Engine for a 1070 lap
of `prep` at zoom 3 in its next batch. Auto World detail takes up any
slack.
