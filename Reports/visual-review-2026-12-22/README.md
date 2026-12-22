# Adversarial visual review (2026-12-22)

The owner, 2026-12-22 16:56Z: "perform an adversarial review of the entire
game visuals from the ground up. Extra effort". Review only: nothing in the
game is changed. Page: https://claude.ai/artifact/GAY1kJzd8stBTbRMy1Fdpy (copy: `index.html`, `img/`).

**How it was looked at.** Main 87f2b54 on llvmpipe at the owner's own
settings: 3840 wide, UI 250%, World detail 50%, zoom 8 and 12 (his 12-03 play
logs: zoom 8 in 462 of 1,093 one-second lines, 12 in 283, 16 in 139, 5.2 in
112, 6 in 61). The height is 1744, not his 2004: at 2004 a buffer passes
llvmpipe's 128 MB binding limit. Landings of run 1 steps 1 to 8 (`run=1:N
hand=greedy` or `idle`), and league games with the run bot's upgrades
(`league=3:1` and `5:2` to 2:00, `7:1` to 0:50, `10:2` to 0:35). The landing pairs of the
mock-ups are 1920x1200 at the same pixels a cell. Findings were written
before the earlier reviews were read, then checked against them.

**Not covered:** steps 9, 11 and 12 at his settings, shimmer while the camera
moves, Endless, and the 1070 cost of any fix.

## Findings, ranked

The measure for each is in brackets; lightness and differences are CIELAB.

1. **The squad is the hardest thing to see** (Look). Soldiers L 33 against
   ground 20 to 28, slime 48 to 63, crystals 63 to 65: the reverse of art
   direction rule 2, which puts units above both. About 45 px wide at zoom 8
   on 3840; `OUTLINE` is 1.5 px whatever the screen; animals grow up to 1.4
   times when zoomed out (`an_far`), soldiers don't. `mockups/sold.diff`
   (size 1.3, outline 3 px, wider rim, body 1.6 brighter): L 33 to 44 over
   the same ground at 26.5, median difference 19 to 27 (step 1 landing).
2. **Fine ground turns to static at 50% detail** (Look). Valley blades
   (`fm.s` 0.6) are about 1.1 drawn pixels wide at zoom 8. 24 detail fades
   read `P.look_zoom` (the screen's zoom), not `P.zoom` (the drawn one).
   `mockups/grass.diff` floors the blade's size and widens its edge.
   Cause upstream: film settings in `Reports/` and `handoff/` are 1280x800
   210 times, 960x600 83, 1920x1080 26, 3840x2004 5; the rule asks for zoom
   6 and 12.
3. **Germ-sick slime is flat pure red** (Slime fights and Look). The engine's
   `draw` paints the germ red (`P.sick_steps`), and `cell_mat_c` normalises
   that hue, multiplies it by the species and pushes its saturation, so it
   clips: 8.1% of the slime on screen at step 7, 0:20, reads R 250 or more
   with G and B under 60. Red is also the tougher levels' colour.
   `mockups/sick.diff`: no flat red is left in that frame and the relief shows
   again.
4. **Fire and slime are the same orange** (Look). Median burning grass
   (step 5, 1:40) 213,117,43; median slime (step 3, 0:50) 222,112,34:
   difference 4.2. The owner kept the slime's colours on 11-28, so fire
   moves. Not mocked up.
5. **The charged crystal's brightness floor flattens it** (Look). `want` 112
   in `shaded` (11-15) lifts every shaded facet to one value.
   `mockups/crystal-floor.diff` sets it to 0 and all twelve facets show.
   Check a crystal under the slime's film before landing it.
6. **One slime, three colours** (Look). Step 10's Grudge: 96,34,78 on the
   ground, 109,56,26 on the minimap, 220,154,60 in the gauge, whose colour is
   fixed in `Canvas::goo`.
7. **Blocky noise** (Look). The valley's scum and the fen's mud blotches
   threshold one octave of `vnoise`, so its lattice shows.
   `mockups/scum.diff`, `mockups/fen.diff`.
8. **The HUD covers 20.7%** of 3840x2004 at 250% (Look), the bottom band
   18.3% of the height; rule 7 allows about 15%.

## Did not hold up

- *Red clipping comes from the thin film's floor of 95*: capping the lift
  left it at 8.1%. The germ's paint is the cause (3).
- *Colour-blind players can't read the levels*: simulated (Machado 2009),
  neighbouring levels stay 13 to 33 apart.
- *A smarter upscaler*: FSR 1 against a 100% render, see `dead-ends.md`.
- *White blasts drown the fight*: the largest flat white patch is 2,534 px,
  a soldier about 1,700.
- *The shop cuts its text*: only at the film's height; at 1920x1002 and 125%
  it fits.
- *The landing card hides the squad*: it goes at the first key.
- *Planets 1 to 3 are busier than the rest*: fine contrast 4.4 to 6.7
  against planet 7's 6.4.
- *The slime reads as food on steps 3 to 5*: his pick, and the late planets'
  best feature.

## Files

`mockups/*.diff` are local shader changes for `LARDER_VIEW_WGSL`, not
finished work. `film-zooms-and-screen.diff` gives `league.rs`
`LARDER_FILM_ZOOMS=8,12` and `LARDER_FILM_SCREEN=3840x1744`, which filmed the
fights at his settings.
