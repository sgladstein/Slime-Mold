# The slime gauge that grows (2026-11-30)

The owner, 11-30 00:16Z: the top bar's slime gauge ("the slime tracker")
was as wide as the slime's most so far, so "for a large portion of the
round when the slime is growing ... the bar visual doesn't actually change
because the maximum is just moving". Its reads of the cut from its most
and from its landing were useful and kept. His own idea was the planet's
most as the full width, "although I don't love making it obvious that
there is just a size of the slime stops growing at".

Six rounds of looks, each answered within minutes:

1. **Scale** (`1-scale/`, filmed in game, planet 1 run seed 1, squad
   holding at 112,44, `LARDER_CULL=330:0.3`): today, A the planet's most
   as the full track, B the bar's length its most so far on that scale,
   C a scale in quarter-landing steps over its most. He picked **B**.
2. **Styles of B** (`2-styles/`, filmed): hairline, ember, fading tail,
   count riding the end, thick. Thick was best, but he had asked for
   whole redesigns, not tweaks.
3. **Redesigns** (`3-redesigns/`, canvas mock-ups on the filmed game's
   counts over the real top bar): thick bar, living tendril, cells, trend
   line, swelling blob. He picked the **tendril**.
4. **Tendril takes** (`4-tendril/`): goo, pseudopods, braided front,
   creeping along the screen's edge. He picked **goo**.
5. **Cut and landing** (`5-cut-and-landing/`): shed skin, scab with the
   count, fading ghost with the share; fresh-growth colour turn, pinch.
   He picked the **shed skin**; the landing marks were "all too much", and
   of four quieter ones (dot, seam, soft colour turn, notch) he picked the
   **dot**.
6. **Motion inside** (`6-motion/`): the first specks, motes, streaming,
   bubbles, grains, and two with no specks (swells, sheen). He kept the
   **first specks**.

Built (`canvas.wgsl` GOO, `Canvas::goo`, `ui::gauge_bar`,
`draw.rs::slime_gauge`): the track is the planet's most (landing times
`ceiling_roof`, at most its slots) and is never drawn; a wet amber tube as
long as the slime is now, specks streaming to the tip while it grows
(over 20 s, past 0.3%), back while it shrinks; its tip swells and glows
while it grows; past it to its most, the empty skin of what was cut, its
torn end red for 4 s after a fall of 1% of its most in a second; a small
dot under where it landed; the Swarmer's red mark at its share of the
peak. The tube is 12 UI px tall (the old bar 8). Drawn per pixel on the
canvas's tiles, like the star map's planets.

The build filmed in game: `7-built/`. Open each `index.html` here to see the pages. The gauge's tooltip words are unchanged.
