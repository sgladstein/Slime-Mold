# Veins in the streaming slime (Look B, 2026-11-28)

The owner, 08:26Z: "Land it, then real veins. But the real veins is just a
prototype or experimental option. It doesnt default to on". The veins are
drawn only while Enemy's Streaming slime switch is on (`stream`,
Experiments; `try=stream`), from the walkers' headings: `draw_specks`
sums each walker's heading into a fourth fine-grid block, `prep` blurs it
with the body's Gaussian (about a cell), and `vein_mat` lights and
glosses where the walkers head one way (a lane) and darkens where the
headings cancel (a seam).

Page: `index.html` (data view, then zoom 6 and 12 clips, off and on); the
Trunk, run seed 2 step 3, `hand=hold@20 bank=6000 try=stream`, 1:00 to
1:03, the default walker sort, lavapipe.

What it took:

- The trail's ridges first (Enemy's reading of the lanes): the look's trail
  byte is saturated inside a packed body, and the crystals' scent the
  lanes follow is not in the view's data. Nothing to draw.
- Headings, before two engine fixes: noise. The walker sort reshuffled
  each walker's side once a second (same side 0.49 in the game as played,
  0.855 with `sort=off`), and a blocked walker stored a random heading,
  about two thirds of a packed body each step. Enemy fixed both in #938
  (the side in the walker's own word; a blocked streaming walker keeps
  its steered heading): same side 0.82-0.83 with the sort on.

What shows: a moving network of glossy cords and darker seams a few cells
wide, not fixed tubes; a stretch streaming one way reads as one sheet.

Frame cost: one more atomic add a walker in `draw_specks` and one more
separable blur in `prep`, only while the switch is on; not timed.
