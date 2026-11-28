# Living goo (Look B, 2026-11-28)

The owner picked living goo from the [slime feel mock-ups](../slime-feel-2026-11-28/README.md)
(19:22Z: "Living goo looks best. Work on improving the difference/transition
between the thick slime visual and the individual walker visual"). The
slime is now one material from its thick body to a lone walker. The body is
deep and wet, its thin edge is see-through, a few walkers are beads joined
by necks, and a walker takes its slime's own colour.

Page: `index.html`, which holds 3 s clips at 10 frames a second of main
against the build. The scenes are the Trunk (run 2:3 `hand=hold@20
bank=6000`, 1:00, zoom 12 at -40,140 and zoom 6 at 40,150), the Sprawler's
front (run 1:2 `hand=greedy`, 0:25, `centre=squad`, zoom 12 and 6) and the
Drifter (run 1:1 `hand=greedy`, 0:45, 150,175, zoom 12 and 6), all at
`screen=960x540` on lavapipe.

## What changed (all in `src/world/view.wgsl`; the old looks 8 and 9 are unchanged)

- `cell_mat_c`: a Beer-Lambert material in place of the gel-to-opaque
  crossover. Absorption 0.4 and scattering 1.5 per unit of `4 th`. At 1.0
  and 0.8 the thin film under the Drifter went dark brown, a halo. The
  level colour fades in with `mk_near`, the sharp count `prep` sets.
- `prep`:
  - The body Gaussian is tapered to nothing at the 9-tap window's edge,
    which rounds the octagons.
  - The height gate runs 0.05 to 0.45 (was 0.3 to 0.6). This removes the
    cliff at the edge and most of the hammered relief.
  - A loose walker's `near` is squared.
  - The Sprawler's veil grows with `wide` squared. The old 0.02 to 0.12
    gate sat under the blur's value at the window edge.
- `lay_streak`: the level is laid along the streak with the count's
  weights, with stochastic rounding. Rounded to the nearest, a level-1
  walker's share was always 0; scaled like the count, it came out 15 times
  too much (purple).
- `draw_specks`: a loose walker (4 or fewer on its 3x3 cells) lays necks to
  occupied cells within 2.3 cells (`BRIDGE_W`, `BRIDGE_LEN`), fading with
  length. Its speck is a dot, not a dash.
- `shaded`: over the goo only, the gain is 0.55 (1.25 elsewhere), the slope
  is taken over 1.6 steps, the sheen is sampled at 9 px, and `thin_floor`
  falls only to 0.45, so the far flank of an edge no longer goes black.
- `base`: the speck mixes 60% toward the local colour lifted, not 92% toward
  pale gold. A bolting walker's red takes 0.6 per walker (was 0.5), so it
  still reads red.

## Numbers

- Mean pixel change between frames 0.1 s apart (rows 40 to 440), main
  against goo:
  - Trunk z12: 15.7 / 15.8
  - Trunk z6: 9.7 / 8.5
  - Drifter z6: 3.7 / 5.5
  - Drifter z12: 3.7 / 6.7
  - Sprawler z12: 19.5 / 20.9
  - Sprawler z6: 8.0 / 9.3

  The Drifter's loose edge moves more, because its beads are walkers
  moving.
- Tests: the slime edge now rises over 1.56 cells (bound 1.5 raised to
  1.6). A held lump's stray member reads up to 15 darker in red held than
  gathering, with no violet (tolerance 6 raised to 20).
- Cost: no extra height reads per pixel. Each walker reads 9 look cells,
  and a loose one lays up to 24 necks. Not timed (no GPU here).

## Next, if asked

The body's inside still has count-noise relief, softer than before. An EMA
of the walker count in a persistent buffer would make it flow instead of
jump, and would calm the Drifter's beads too.
