# Organic slime: outside techniques mapped to the view

**Method.** I used WebSearch to find each source and its link. I did not read the papers in full; the summaries below come from what I already knew. I tried to fetch the StarCraft II SIGGRAPH 2008 deck, but it does not cover creep, so the creep notes are also from memory. The engine facts come from `src/world/view.wgsl`:
- `walkers` holds x, y and heading for each walker.
- `look` holds four bytes a cell: trail, count, wound and scent.
- `prep` splats walkers onto the fine grid (1 or 2 sub-cells a cell) and blurs it with two Gaussians (`SHARP_S` 0.6 cells, `BODY_S` 1.1 cells) into `hcell`/`mcell`.
- `shaded` already mixes a gel over the soil by thickness: `film = 1-exp(-40 th)`, `opaque = smoothstep(.05,.35,th)`.

I looked at the stills in `base/sheet.png`, `p2z6` and `p2z12`.

**What the stills show.**
- Loose walkers at the frontier (planet 2) read as round orange blobs, each with a soft red-orange halo about a cell wide.
- At zoom 6 they make a confetti of separate stamps, not a sheet or a vein.
- The look inside the body is good. The trouble is at low density.

**Diagnosis.** Two causes:
1. **Each loose walker is stamped with an isotropic kernel.** A lone walker becomes a Gaussian on a 2-sub-cell grid, cut off by the tile and given a smoothstep edge. That makes a round blob with flat facets, the "octagon".
2. **The blob ignores everything around it.** It has no heading, no neighbours, no history and no link to the trail it is laying. So the picture looks like a filter laid over points rather than a material.

GTX 1070 budget at 4K, for scale:
- 4K is 8.3 Mpx. One full-screen read and write of 16 B a pixel costs about 0.5–0.6 ms (256 GB/s).
- The fine grid at zoom 6 is about 1280 × 720, or 0.9 M cells. A pass over it costs about 0.05 ms.
- 50 k walkers × 25 atomics costs about 0.1–0.2 ms.

---

## Ranked top 6

### 1. Heading-oriented anisotropic kernels (Yu & Turk 2010, adapted)
**Idea.**
- Yu & Turk give each particle an ellipsoid kernel taken from the weighted covariance (PCA) of its neighbours.
- A particle inside a strand is stretched along the strand.
- Isolated particles shrink rather than swell.

**Input.** Particle positions and a neighbour search. In 2D you need a 2×2 covariance per particle, which has a closed-form eigensolve.

**Engine has it.** Yes, and there is a cheaper route than neighbour PCA: every walker carries a **heading**. Physarum frontier walkers line up along the trails they lay, so the field of headings *is* the anisotropy.

**Slot-in.**
- **Splat.** In `draw_specks`, add two more fine-grid channels: the doubled-angle heading `(cos 2θ, sin 2θ)` in fixed point. Doubling the angle means opposite headings agree on the axis.
- **Blur.** In `prep`, after the count Gaussian, compute each fine cell's mean orientation and its coherence `c = |mean|`. Then replace the isotropic `SHARP_S` blur with an oriented one:
  - along the axis, σ∥ = `SHARP_S·(1+2c)`;
  - across it, σ⊥ = `SHARP_S·(1−0.5c)`.
- The oriented blur can be 9 taps along the line plus 3 across, or a 2-pass skewed separable filter.
- Where coherence is low (inside the body, where headings are random) it falls back to today's kernel exactly.

**Fallback without headings.** Use the structure tensor of the count field: smoothed outer products of its gradient (Weickert, coherence-enhancing diffusion). This is Yu & Turk's PCA done on the grid.

**Cost.** About 0.15–0.3 ms: 2 more atomic channels, plus one oriented pass over the fine grid.

**Fixes.**
- Loose walkers become short comet strands that link head to tail along their path, not octagons.
- The frontier reads as a fan of veins.
- It is the simulation's own heading on screen.

### 2. Trail as the connective sheet; walkers as granules inside it
**Idea, from real Physarum and Sage Jenson's work.**
- Real Physarum's advancing fan is one continuous thin translucent sheet, with a lace of veins behind it.
- Jenson's and Jones's pictures draw **only the trail field**, through a non-linear tone curve. Their filaments are 1–2 px and never blobby, because the trail is continuous and already diffused.

**Engine has it.** Yes: `look` byte 0. `CORD_EDGE` already draws planet 3's trail as cords.

**Slot-in.**
- In `shaded`, below a walker-density threshold, take the film's thickness from `max(th_walkers, k·tone(trail))`, using a steep tone curve (`pow`, or `1-exp`) so only real trail lines show.
- Draw walkers in the sparse zone as small, bright, sharp granules (σ about 0.3 cells) *inside* that film.
- Those moving granules show cytoplasmic streaming. It is simulation, not decoration.

**Cost.** About 0: one more bilinear read of a byte that is already sampled.

**Fixes.** Separate stamps become one membrane with moving grains, which joins the loose walkers.

**Watch.** The dead-ends entry from 11-15: lighting the faint tail widened the edge from 0.96 to 1.74 cells. Gate the trail sheet by its own tone curve, not by a lift.

### 3. Beer–Lambert absorption, colour as the absorption spectrum
**Idea.** This is the standard step in screen-space fluid rendering (Green 2010; van der Laan 2009): transmitted light = `ground · exp(−σ_rgb · thickness)`. Choose σ_rgb so the light that passes through is the slime level's hue. Then:
- thin slime is a pale tint of the level's colour over the ground;
- thick slime is deep and very saturated;
- the hue darkens and saturates with depth, as amber or jelly does.

This keeps the orange-to-indigo levels vivid, and the colour now *means* thickness.

**Engine has it.** Yes, as `th` and `level_rgb`.

**Slot-in.**
- In `shaded`, replace the linear `mix(soil, gel, film)` and the `opaque` smoothstep with `soil·exp(−σ(lvl)·D·th) + scatter(lvl)·(1−exp(−D·th))`. Set σ from `-log(level_rgb/255)`.
- Drop any additive glow that reaches past the walkers' thickness. Light should come only from thickness or energy, as the 11-28 fed glow does.

**Cost.** About 0, ALU only.

**Fixes.** "Filter on top": the ground's cracks show through the thin slime, tinted. Halos turn into thin, see-through film.

### 4. Refraction of the ground by the slime's slope
**Idea.** SSFR's refraction step: sample the background at `uv + η·∇h·th`. Seen from above, the ground's cracks and pebbles visibly bend at a vein's flanks. That is the strongest single cue that a clear material lies *on* the ground and is not painted over it.

**Engine has it.** Yes. `shaded` already takes the height gradient for bump relief, and the ground is evaluated per pixel.

**Slot-in.** In `shaded`, compute the ground (soil, plants, crust) at `(x,y) + η·grad(h)·min(th,0.4)` instead of at `(x,y)`, before the Beer–Lambert mix. Clamp the offset to about 0.5 cell so walls don't leak. Optionally brighten where the slope converges (a cheap caustic).

**Cost.** About 0.05 ms, since the ground is evaluated once either way, only at a moved point. Note: plant sprites at the moved point may cost a little more cache.

**Fixes.** The slime looks like a wet lens lying on the world. The ground under it moves as the slime moves, which is the simulation showing through.

### 5. Temporal accumulation (and a flow field for free)
**Idea.**
- Keep the fine density in a persistent buffer: `D_t = mix(D_{t−1}, D_splat, α)`, with α from game dt (about 0.35 at 60 fps).
- Optionally reproject it along the cell's mean walker velocity first (semi-Lagrangian, as in From Dust's height fields).
- Sparse walkers then leave short smooth smears instead of popping cell to cell. Fronts flow and stop boiling.

**Input.** Fine-grid density over frames. The mean velocity comes from the heading channels of idea 1.

**Engine has it.** Not yet. `hcell` is rebuilt every frame on a window anchored to the camera, so the history buffer must be stored in **world** fine-cell coordinates, or shifted by the camera's (ox, oy) on a pan.

**Slot-in.** Add a ping-pong buffer between splat and blur. `prep` reads the history, blends it with the new splat and writes it back.

**Cost.** One f32 read and write per fine cell: about 0.05–0.15 ms and 4–15 MB.

**Fixes.**
- Boiling.
- Loose walkers read as moving things, not flickering stamps.
- Pairs well with 1: the comet tails are history.

**Watch.**
- The front lags 2–3 frames. Pick α so a 1-cell move settles in about 50 ms.
- Headless filming needs a few warm-up frames.
- Frame-identity tests must replay the same frame sequence.

### 6. Soft jelly light: wrap diffuse, transmission by thickness, a thin-edge rim
**Idea.**
- **Wrap lighting** (GPU Gems ch. 16): `(N·L + w)/(1 + w)`. It softens the hard terminator on the bump relief.
- **Thickness-based transmission** (the GDC 2011 "fast translucency" approximation): light leaking through the thin edge of the body is `scatter·exp(−k·th)`.
- **A Fresnel-like rim** where `th` is small and `|∇h|` is large.

Together, a vein glows faintly along its thin flanks and the core stays deep. The rim is derived from thickness, not a drawn outline.

**Engine has it.** Yes: `th`, the normal from `hcell`, and the per-bullet lights.

**Slot-in.** Change the lighting terms in `shaded` only. Bullet point lights then shine *through* thin slime, which helps fight-reading under the owner's look-order item A.

**Cost.** About 0, ALU only.

**Fixes.** It replaces the plastic gloss-on-a-heightmap look with a jelly look.

---

## Weighed and ranked lower

**SSFR depth smoothing: bilateral, curvature flow, narrow-range filter.** These smooth a 3D depth across particle spheres. Here the height field is 2.5D and the two-sigma blur already does that job. A bilateral weight on count might calm the "cauliflower" inside the body, for about 0.1 ms.

**Metaballs / SDF.** Today's pipeline already is a sum of Gaussians with a smoothstep iso. The one useful part is a compact kernel (`(1−r²)³`) in place of the clipped 9×9, so a lone stamp has no corners. Ideas 1–2 do this better.

**StarCraft II creep, as I recall it.** A spread field drives a ground decal whose edge is thresholded through tiling noise, with vein normal maps. That texture is painted on, which breaks the owner's rule. The one lesson: it sits *on* the ground through lighting, not glow.

**Splatoon ink.** A low-resolution paint field, smoothly upsampled, with normals from coverage and an anti-aliased iso: in effect today's pipeline.

**Noita.** Honest per-cell pixels with no blur. At zoom 6–12 that would be pixel art, so no. Its lesson feeds ideas 2 and 5: detail must **move with the material**, as a walker property or a flow-advected texture (Portal 2 flow maps). Noise fixed to the screen under moving slime is what reads as "a filter".

**Toon ramps.** They look stylised rather than organic, and their steps are thresholds. Use one only as a smooth ramp on Beer–Lambert depth.

**From Dust.** Depth-shaded height fields with absorption and advection. It supports ideas 3 and 5.

## Order to try

Start with **2 + 3 + 4**, which are nearly free and touch only `shaded`, and film them at zoom 6 and 12. Then add **1** (`draw_specks` + `prep`) for the octagons, then **5**, then **6**.

Ideas 1 and 5 change how the walkers' count becomes thickness. Re-check the edge-sharpness measure ("the slime edge is as sharp as its walkers", 0.96 cells) after each.

## Sources

- van der Laan, Green, Sainz 2009, *Screen Space Fluid Rendering with Curvature Flow*: https://www.win.tue.nl/~wstahw/edu/2IV05/andrei/particle_rendering/provided/p91-van_der_laan.pdf
- Green, GDC 2010, *Direct3D Effects* (SSFR: thickness, Beer's law, refraction): https://developer.download.nvidia.com/presentations/2010/gdc/Direct3D_Effects.pdf
- NVIDIA, *Fluid Simulation in Alice: Madness Returns*: https://developer.nvidia.com/content/fluid-simulation-alice-madness-returns
- Yu & Turk 2010, *Reconstructing Surfaces of Particle-Based Fluids Using Anisotropic Kernels*: https://faculty.cc.gatech.edu/~turk/my_papers/sph_surfaces.pdf
- Truong & Yuksel 2018, *A Narrow-Range Filter for Screen-Space Fluid Rendering*: https://www.cemyuksel.com/research/papers/narrowrangefilter.pdf
- GPU Gems ch. 16, *Real-Time Approximations to Subsurface Scattering* (wrap lighting): https://developer.nvidia.com/gpugems/gpugems/part-iii-materials/chapter-16-real-time-approximations-subsurface-scattering
- Vlachos, SIGGRAPH 2010, *Water Flow in Portal 2* (flow maps): https://www.advances.realtimerendering.com/s2010/Vlachos-Waterflow(SIGGRAPH%202010%20Advanced%20RealTime%20Rendering%20Course).pdf
- Jones, *Characteristics of pattern formation… Physarum transport networks*: https://uwe-repository.worktribe.com/output/980579
- Jones 2015, *The emergence and dynamical evolution of complex transport networks…*: https://ics-websites.science.uu.nl/docs/vakken/b2nb/stuff/The%20emergence%20and%20dynamical%20evolution%20of%20complex%20transport%20networks%20from%20simple%20low-level%20behaviours%20-%20J.%20Jones%20-%202015.pdf
- Sage Jenson (retrospective): https://retrospective.feralfile.com/ff1/artists/sage-jenson-3kv
- Bleuje, *interactive-physarum* (trail-only rendering, GPU): https://github.com/Bleuje/interactive-physarum
- Purho, GDC 2019, *Exploring the Tech and Design of Noita*: https://gdcvault.com/play/1025695/Exploring-the-Tech-and-Design
- Bel & Vimont, *Developing the interactive dynamic natural world of From Dust*: https://history.siggraph.org/learning/developing-the-interactive-dynamic-natural-world-of-from-dust-by-bel-and-vimont/
- StarCraft II, SIGGRAPH 2008 (terrain layering; it does not cover creep): https://www.advances.realtimerendering.com/s2008/SIGGRAPH2008%20-%20StarCraftII.pdf
