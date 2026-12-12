# The water calmed again: no flashing at any zoom (2026-12-12)

Scott 05:04Z, after #1309: "you were supposed to calm down the water but
at least at some zooms it looks like it is writhing and flashing".

Cause: the ripples' crests faded in by the *look* zoom (3 to 7), but they
are drawn in the small picture, whose pixels a cell are `P.zoom` (the look
zoom times the World detail). At Auto's 40% floor, zoom 12 draws 4.8
pixels a cell, so the crests (a band every 1.85 cells) were 9 pixels apart
with 1-2 pixel tops: they aliased into a crawling moire as the surface
drifted, and the glints (short pieces of crest tops) winked on and off as
the two flow layers cross-faded.

Changed (`view.wgsl` water): the crests fade in by `P.zoom` from 4.5 to 9;
the bank's foam by `P.zoom` from 4 to 7; the glints off (`WATER_GLINT` 0);
the crests a third weaker (`WATER_RIPPLE` 15 -> 10).

Measured on planet 1 of run 2 (lake, centre 20,230, 2 s at 10 frames a
second), the mean grey change between frames over the water / each
pixel's range over the 2 s:

| | before | after |
|---|---|---|
| zoom 12, detail 40% | 1.34 / 9.2 | 0.46 / 3.2 |
| zoom 9, detail 40% | 1.19 / 8.1 | 0.33 / 2.4 |
| zoom 12, detail 100% | 1.52 / 10.6 | 0.87 / 5.9 |
| zoom 6, detail 100% | 0.82 / 6.0 | 0.47 / 3.4 |
| zoom 3, detail 100% | 0.83 / 5.7 | 0.82 / 5.7 (crests already off) |

Still: `zoom12-detail40-before-after.jpg` (left before). Clips in the
project folder, `look-lane/water-calm-2026-12-12/`.
