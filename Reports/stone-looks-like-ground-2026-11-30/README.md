# Stone drew as open ground (2026-11-30)

Scott, 20:21Z: "Stone on the planet now just looks like ground."

**Cause.** PR #996 (Harden changes a wall's look, commit edd724a) put a
`var hard` and comments between `if (kind == ROCK)` and the wall's branch
in `view.wgsl`'s `ter_pack`. That ended the `if / else if` chain, so a rock
cell fell to the new chain's last `else { return 0u; }` and was packed as
open ground: no height, no stone, the soil beneath showing. Bisected with
`LARDER_VIEW_WGSL` on the same seed (`run=1:1 mode=squads hand=idle at=5`):
the shader from 3bfa3c8 drew rock, every shader from edd724a on did not.

**Fix.** `hard` declared before the chain and the wall's branch an
`else if` again. Walls and doors pack exactly as before.

[before-after.jpg](before-after.jpg): main today (left) and fixed (right),
planets 1 to 3, seed 1, 5 s in, the near view.
