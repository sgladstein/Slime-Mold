# Cliffs from above: three ways to draw a drop (2026-12-04)

Scott, 19:11Z, on the first cliffs: "It looks like a cliff edge freestanding
(like a blade in the air) and the land on both side of the cliff is the
same height. This should all be coming from a real terrain map and form a
realistic world-gen." The terrain was rebuilt first (escarpments in the
land's own height, [cliffs report](../planet-cliffs-2026-12-04/README.md)),
then three ways to draw its drops were mocked up in the game's own view on
that terrain, seed 1, 2 s in:

- **A, lit from above, like the rock**: a strip of rock along the drop,
  lit or shaded by the way it faces, chutes down it, the high ground's
  shadow on the low.
- **B, steep bare-stone land**: no strip; the land itself steep and bare
  where it drops, scree at its foot.
- **C, a visible wall**: below a rim that drops toward the bottom of the
  screen, the cliff's wall drawn as top-down strategy games draw one.

Page: [Cliffs From Above](https://claude.ai/artifact/H6UHpLEKHjh6MdLnC24DRC)
(copy: `index.html` and the `q-*.jpg` sheets here, today / A / B / C per
sheet). I recommended C. **Scott picked A** (card, 20:29Z, "A: lit from
above, like rock"); it is built in the cliffs PR.

## Files

- `raw/view-b-c.patch`: B and C as one patch on `view.wgsl` (`is_face` on
  rise byte 0 there; `cliff_wall` is C, the ground's scree and steep light
  are B). Not merged.
