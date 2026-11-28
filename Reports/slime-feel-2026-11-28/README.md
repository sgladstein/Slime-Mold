# Slime feel mock-ups (Look B, 2026-11-28)

The owner, 18:10Z: "The individual walkers look bad with just red octagon
around them. A lot of the slime look, looks like filters/visual placed on
top of the simulation. How do we make it look more organic, natural,
simulation based, cohesive, pretty." Three reviews ran in parallel:
[review-layers.md](review-layers.md) (what each layer of the slime look does),
[review-techniques.md](review-techniques.md) (how organic sims are drawn elsewhere) and
[review-data.md](review-data.md) (what simulation data could drive the look). Then he
asked for all three feels mocked up (18:26Z).

Page: `index.html`. It holds clips at 3 s, 10 frames a second, of today
and the three mock-ups, on the Trunk at zoom 12 and 6, the Sprawler's
front at zoom 12 and the Drifter at zoom 6. Shaders: `mocks.py` writes
them from `view.wgsl` (and the data review's droplet prototype for A);
`mock-N.diff` against `view.wgsl` at the time. To run one, pass
`LARDER_VIEW_WGSL=` the generated file.

## Causes of the filter look

- **Red octagons:** the level colour is `15*dn/max(n,1e-3)` in `prep`,
  and it inflates where the count thins at a blob's edge. On the Sprawler
  it inflates more, because the count is laid along the streak and the
  level only at the head. The 9-tap window cuts the body kernel off at
  1.8 sigma, and the Sprawler's veil gate (`smoothstep(0.02, 0.12, wide)`)
  turns that cut into a flat eight-sided disc.
- **Hammered relief:** walker-count noise put through the height knee
  `smoothstep(0.3, 0.6, wide)` and the key light, so it boils from frame
  to frame.
- **Embossed rim:** the height has a cliff where the colour has none
  (slope cap 0.7, `thin_floor`), so the light draws a line on each side.

## The mock-ups

All three fade the level colour in with the walkers' own sharp count
(`near`), which removes the rings.

- **A, living goo:** light passes through by thickness (Beer-Lambert). It
  has a rim glow where thin, broad soft highlights, and slopes sampled
  wider. Loose walkers are droplets joined by necks.
- **B, slime mould veins:** a matte, see-through sheet. Thin veins run on
  the height field's crests (low gradient and negative Laplacian), which
  are where walkers crowd, and the trail beyond the body is a faint film.
- **C, glowing filaments:** a dark, see-through body with the same crests
  lit.

The veins in B and C are fragments, because a packed body has little
structure of its own. Not timed (no GPU).
