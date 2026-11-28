# Slime look: a layer audit (2026-11-28)

The shader is `src/world/view.wgsl`. Line numbers are from the current tree. Debug renders and their shader copies are in `/tmp/claude-0/c/organic/a/`. The comparison images are `cmp2`–`cmp9.png`, and `sim.py` is an offline model of `prep` for one walker. No repo files were changed.

## 1. Layers, from walker to pixel

| # | Layer (where) | Data | Key constants | Grown or filter |
|---|---|---|---|---|
| 1 | Engine colour (`cell_colour`, `colour_at` 1364) | the engine's `world` RGB for each cell | 4x4 Gaussian, σ 0.55 cells | Grown, but mostly overridden (below) |
| 2 | Splat (`draw_specks` 4431, `lay_streak`) | each walker into a fine cell: count, ash, level (`dcnt`), lump, energy, heading, dormant | fine = 2 from zoom 6, else 1. Sprawler: the count is spread along a streak, but the **level stays only at the head** (4525 vs 4540) | Grown |
| 3 | Blur (`prep` 2431–2470) | the counts | 9 taps (±4 fine cells). SHARP_S 0.6 → σ 1.2 fine cells. BODY_S 1.1 → σ **2.2** fine cells, cut at **1.8σ** | Filter: the window's square support shows (§2) |
| 4 | Saturation, `near`/`wide` (2583–2584) | blurred counts / BODY_N | `1-exp(-25 n/ws·kf²/n0)`, n0 = 6 × density ratio, set so the median body is about 2/3 | Grown, but it sits on its own knee (§3) |
| 5 | Trail (`look_trail` 1917) | look byte 0 | 4x4 Gaussian | Grown |
| 6 | Colour thickness `th0`, `tm` (2596–2677) | trail × mix(near, wide) | dense 0.6. Per-look floors: THREAD_VEIL 0.3 (2619), CORD_VEIL 0.3 (2623), SHEET_VEIL 0.4. `tm = max(th, 0.4·near)` | Mixed: the veils are fixed-thickness stamps |
| 7 | Height `th_h` (2641–2686) | th × **smoothstep(0.3, 0.6, wide)**, + fed, lump, swell, set rise | FED_RISE 0.35, CORD_RISE 0.5 | Filter-like: a gate turns count noise into relief |
| 8 | Level (2570) | 15·dn/max(n, 1e-3) | the **ratio of two truncated sums** | Filter: a hard disc and rim (§2) |
| 9 | Material (`cell_mat_c` 1385–1501) | hue, tm, level, cut | saturation push ×1.45 (1455), level mix (1456), gel = soil × tint, lift to grey 95 (1474, 1500), `opaque` = smoothstep(0.05, 0.35) (1491) | Filter: one flat colour past th 0.35. In `r2.wgsl` (albedo only) the whole Trunk is one red |
| 10 | Material modifiers (2709–2716) | absorb flash, alarm flush, lump, set, dormant, scar, fed, vein | each a mix toward a fixed colour | Grown (each comes from a field), but painted as tints |
| 11 | Height curve (`cell_height` 1033) | th_h | `5(1-e^{-2.6th})/0.926` | Neutral, but steep where the body sits |
| 12 | Upsample (`mat_at` 2737, `cells_height` 1313) | packed material and height | material bilinear from 6 px fine cells at zoom 12 (8 bits each); height B-spline | Filter: the colour is non-linear before it is interpolated, so small blobs get polygon edges |
| 13 | Light (`shaded` 3520–3640) | height, film_h, gloss | slope cap 0.7 (3530); shade = 1 + 1.25(n·l − l.z) (3537); cast shadow sampled 3 cells toward the light, 35% (3542); spec exponent 22 + 46·gloss over 6 px (3594–3602); `thin_floor` (3615) | Mixed: one high-gain light turns any height noise into an embossed texture |
| 14 | Speck light (`base` 4855–4865) | walkers for each screen pixel | each walker mixed up to 0.92 toward pale gold (255, 222, 130), or THREAD_RGB dashes; size zoom/3 px (4691) | Filter: a sprinkle in a fixed colour on top, blind to the level colour |

## 2. The red octagons round loose walkers (planet 2, zoom 12)

The halo is two layers stacked. Both come from the 9-tap window at fine = 2.

**Shape and hard edge: the Sprawler's thread veil, line 2619.**

```
if (P.slime_look == 1u) { th0 = max(th0, THREAD_VEIL * trail * smoothstep(0.02, 0.12, wide)); }
```

- `wide` is BODY_S at fine 2: σ 2.2 fine cells, summed over ±4 taps (2431–2436, 2464–2468), so the sum is cut at 1.8σ.
- For one walker, `wide` is 0.45 at the walker, **0.107 at the last tap on an axis, then 0 one fine cell further**. On the diagonal (4,4) it is 0.022.
- The gate's floor (0.02) sits below the axis value at the cut-off (0.107). So the veil stays at about 95% to the window's edge and then drops to nothing in one fine cell.
- The support is the 9x9 square with its corners trimmed by the Gaussian: an **octagon 9 fine cells (4.5 world cells, about 54 px at zoom 12) across**. It is a flat plateau with tm about 0.17–0.18 (`sim.py` prints the profile: 0.172 → 0 at ±5).
- Gating the veil above the edge value (`d2.wgsl`, smoothstep(0.15, 0.35)) or switching it off (`d3.wgsl`) removes the big octagons (`cmp2.png`).

**The red colour: the level is a ratio, lines 2570 and 4525/4540.**

```
level = clamp(15.0 * dn / max(n, 1e-3), 0.0, 7.0);
```

- For the Sprawler, `lay_streak` spreads the walker's count `n` over up to 12 fine cells of its tail. Its level `dcnt` is added only at the head's cell (4540).
- Near the head the ratio is inflated up to about 3.75× (clamped at 7). Level 1 orange becomes crimson or wine at the blob's rim. Behind the tail it falls toward gold.
- The `l1.wgsl` debug (`cmp3.png`) shows the level brightest in a **ring** round each walker.
- Laying the walker as a dot in the fine grid (`f1.wgsl`, `cmp4.png`) makes the level uniform, and **the red rims vanish**: the blobs turn an even orange.

**Also at the window edge, for every slime:**
- Where `n` falls under 1e-3, the level drops to 0, which is gold. Its support is a radius-4.9 circle clipped by the ±4 square: another octagon.
- On a gold trail film this gives the **red octagon discs and fine-cell staircases** seen on the Trunk's cords (`cmp5.png`, bottom) and on planet 3's gold cord at 45 s.
- At fine 1 (zoom under 6) the same kernels fit their window and the discs come out round.

**Not the cause:**
- The minimum-thickness rule `tm = max(th, 0.4·near)` (2677) makes only a small round inner disc, about ±3 fine cells.
- The bilinear `mat_at` adds small facets but not the octagon.

**Verdict:** a truncated 9x9 window at fine 2 (BODY_S too wide for 4 taps), with a gate threshold set below the truncation value, gives the shape. A level ratio whose numerator and denominator have different footprints gives the red rim.

## 3. The rim at the body's edge and the even bumpy relief

**The relief is walker-count noise on the calibration's knee.**
- `r2.wgsl` (no light) shows the Trunk's albedo as almost flat red: all the relief comes from the light.
- `h1.wgsl` shows trail ≈ 1 and fed ≈ 0. th_h is about 0.6–0.75, with a gentle mottle.
- BODY_N is set so that the median body reads 2/3 (comment at 984–997). So `wide` in the body sits around 0.6: on the steep part of `1-exp` and **right on the height gate's knee, smoothstep(0.3, 0.6, wide)** (2641).
- Poisson noise in the count under σ 1.1 cells becomes domes and pits 1–3 cells wide. The steep height curve (1033) and the light (gain about 0.9 per unit slope, capped at 0.7) make every patch the same embossed metal. It re-rolls every frame.
- Saturating the counts (`r4.wgsl`: 75 in place of 25) flattens it almost completely. Lowering the gate (`r5.wgsl`, smoothstep(0.05, 0.3)) halves the pits (`cmp8.png`).
- The sharp share (dense 0.6 → 1.0, `r1`) and the fed rise (`h2`) change nothing visible.

**The rim:**
- The height has its own gate (2641) that the colour does not. At the edge, th_h falls from about 4 units to 0 within the band where `wide` goes 0.6 → 0.3, while the colour carries on.
- That cliff is always at the 0.7 slope cap (3530). It draws a **lit bright line on the upper-left of every body and lump, and a dark line on the lower-right**: shade = 1 + 1.25(0.16 − 0.70) ≈ 0.33.
- `thin_floor` (3615) is 0.85 for thin film but **drops to 0.15 for th 0.25–0.6**, exactly the edge band, so that far flank goes nearly black.
- The 3-cell cast shadow (3542) deepens pits and lays a parallel band beside raised cords (diff map `shadowdiff.png`). It is secondary.
- In colour: from th 0.35 down to 0.05 the albedo crosses from the pushed body colour to the gel. The gel is soil × tint plus a lift to grey 95 in the pure hue (1466–1500). For red levels it comes out a darker brick red, which reads as a red ring inside the dark line.

## 4. The five worst "filter" offenders, and the fix from sim data

1. **Level colour as a windowed ratio** (2570, 4540)
   - **Problem:** hard red discs, staircases and crimson rims, and gold everywhere no walker is.
   - **Fix:** lay `dcnt` along the streak with the same weights as `cnt`, in `lay_streak`. Take the level under the body Gaussian with a pseudo-count, `Σg2·dn / (Σg2·n + 0.05)`, and fade its weight by the walker density. Better still, have the engine lay a level-weighted trail, so trail and cords keep the colour of the walkers that laid them and fade as the trail fades. The colour then grows and decays with the sim.
2. **Truncated BODY_S window at fine 2** (2431, 2584; it feeds the thread veil 2619, the cord `off` 2621, the height gate, set and fed)
   - **Problem:** every `wide` consumer has a square support with a cliff.
   - **Fix:** keep 3σ inside the window. Either run the `wide` blur on the world-cell grid at fine 2 (σ 1.1 cells fits 4 taps) and upsample, or widen the tile rim to 6 (13 taps).
   - Gate the Sprawler veil on its trail's own contour (the `SHEET_EDGE`/`CORD_EDGE` pattern), not on `wide`.
3. **Relief from count noise** (2583–2584, 2641, 1033)
   - **Problem:** the body sits on the gate's knee by calibration, so the noise reads as hammered metal.
   - **Fix:**
     - Use `wide` only to find the edge, and saturate it inside: a gate at about 0.1–0.3, or a count gain of 3×.
     - Take relief from fields with structure: trail age and strength, energy (`fed`), heading coherence (the vein `flow`).
     - Smooth the count over time (an EMA in a persistent buffer) so the surface flows instead of boiling.
4. **The emboss rim** (2641, 3530, 3537, 3615, 3542)
   - **Problem:** the height gate makes a cliff the colour doesn't have, and the light outlines it.
   - **Fix:**
     - Derive the height from the same thickness as the colour, with a liquid meniscus profile (h ∝ √tm at the edge), so the slope is set by real density.
     - Make `thin_floor` monotonic in th.
     - Scale the cast shadow by the real height step and soften it with distance.
     - Replace the gel/opaque crossover by Beer-Lambert absorption, `albedo = soil·e^{-k·tm} + hue·(1 − e^{-k·tm})`, so thick slime goes deeper in colour without a band.
5. **The speck sprinkle** (4857–4865, 4691)
   - **Problem:** every walker is a fixed pale-gold or orange dot or dash pasted on, blind to the slime's colour and sized in screen pixels. Over a red body it reads as a cream starfield; on planet 2 as orange tracers.
   - **Fix:** tint the speck from the local albedo (the level colour, lifted), and size it in world units. Better, let each walker add a small bump to the height (and gloss) so the key light picks it out as a wet bead in the body's own material.

Also worth folding in: the saturation push (1455) clips channels to flat poster colour, and `opaque` saturates at th 0.35, so the albedo carries nothing above it. Beer-Lambert (offender 4) gives the body tonal depth from its real thickness.
