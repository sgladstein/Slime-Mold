# Prey trail looks (2026-11-29)

Scott (11-29 07:14Z) liked the prey trail following his squad and fading, and asked for different looks for it. Five looks of the same field (`prey_px`, germ block 4), only `spoor()` in `view.wgsl` changed, filmed on planet 2 (`run=1:2 mode=squads hand=greedy try=prey centre=squad,6|12 at=6..22`, `film.sh`):

- A today: cream hairline at the floor, a fainter one at half, a light lift.
- B scent grains: one world-fixed speck a fine cell, lit where `0.8 * (u+0.1)^1.6` beats its hash. Twice as dense read as spilled sugar.
- C trodden track: ground darkened toward 0.4 by `smoothstep(-0.3, 0.6, u)`, a cream sheen over 0.5. The only purely graded one (rule 1). Half that strength was lost in the squad's light.
- D contour map (recommended): five 1 px lines at u = 0, 0.2 ... 0.8, brighter when fresher; reads as a wake of streamlines. Bends rule 1 as today does.
- E D plus a pink flush on slime standing on the scent: weak (the slime eats the trail where it stands) and close to a bitten soldier's red; better keyed to the scent thread's news age (germ block 5) once its charge lands.

Round 2 (Scott 07:53Z: contour map best, asked for a gassy glowy aura following it):

- F D over a soft glow by the scent, `smoothstep(-0.35, 1, u)^2`, mint at the floor to cream fresh, 0.42 strength (0.26 was too faint at zoom 6). Recommended.
- G F broken into puffs of world-fixed value noise (`p * 0.16`, two octaves). Noise stretched along the trail (across the gradient) came out as crumpled paper, as the gradient's direction turns every cell.

`looks.patch` holds all seven behind `SPOOR_LOOK` (0 to 6; 3 is D, 5 F, 6 G). No game change. Page: `index.html`, https://claude.ai/artifact/LZPzskRTyV4KNhA94btpvB
