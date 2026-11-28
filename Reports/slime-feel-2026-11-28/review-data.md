# Organic slime look: data the view can use (review, 2026-11-28)

No repo files changed. The prototypes are copies of `src/world/view.wgsl` in `/tmp/claude-0/c/organic/c/`, rendered with `LARDER_VIEW_WGSL`.

## 1. What makes the slime look like a filter today

Each of these was checked in a render. The debug view `c/crop_dbg.png` shows the trail in red, the engine's walkers per cell in green and the wide count in blue.

- **The red octagon around a loose walker is the Sprawler's veil.** The veil is `THREAD_VEIL * trail * smoothstep(0.02, 0.12, wide)`. On planet 2 the trail is a broad, smooth haze, so the veil's shape is set entirely by the `wide` gate. `wide` is a Gaussian with σ = 1.1 cells, and it crosses 0.02 about 2.5 cells from a lone walker. The result is a disc about 5 cells across around every walker. It is octagonal because the fine grid's bilinear blend runs at 6 px a fine cell at zoom 12. `FILM_LIFT` then lifts the rim of that disc to 95 in grey. The sharp count `near` (σ = 0.6 cells) adds a second disc about 3.5 cells across. The walker itself is only a 2-4 px dash.
- **The Trunk's gold cords are flat paint with stair-stepped edges.** They come from `CORD_VEIL * trail * smoothstep(0.15, 0.3, trail)`, and the trail behind them is a per-cell field. That smoothstep makes a contour, which steps one cell at a time at zoom 12 (`c/base_trunk/...near.png`, lower right).
- **The engine's trail cannot draw strands.** Inside a packed body the trail byte is saturated. Outside it, the trail is a diffuse haze several cells wide.

## 2. Data catalogue

| Data | Where (binding) | Across a body |
|---|---|---|
| Walker x, y | `walkers` (9), `.xy` | Exact positions. These are the only sub-cell-sharp data in the view. |
| Heading | `walkers.z` | Random in the plain body. Sorted into lanes with Streaming on. At the edge it points outward (explorers). |
| In flight | `walkers.w` (≠0 flung, <0 shot spray) | Droplets only. |
| Energy | `alive` (14) | A hill over the crystals that falls to a hungry rim. Already summed per fine cell for the fed swell (`fgrid` 3rd block). |
| News age, i.e. cut off from food | `news[k]` (15) with `state[0]` (16) | 0 in a connected body. Rises in a severed piece (ash, amber, red). |
| Level, lump member, condensed, hits | `news[dense_at+k]` (`dw`) | Level is roughly constant per slime, mixed where two slimes meet. Members and strikers are local. |
| Life state, fruit, doze, timers | `life_words` (27) = engine `spec` | Bound in the game. Varies only with a life cycle. |
| Mind status | `news[mind_at+k]` | Local. |
| Trail (byte 0) | `look` (7) | Saturated in the body, a diffuse haze outside it. Not useful inside the body. |
| Walkers on the cell (byte 1) | `look` | 0-255, from the engine's previous step. Readable in `draw_specks` (this frame's `fgrid` is not; it is being written). Prototype A uses it to find neighbours. |
| Wound (byte 2) | `look` | The thickness a hit removed. Fades in about 0.75 s. Not drawn now. |
| Food scent (byte 3) | `look` | A ring around food, near 0 in the body. |
| Germ, alarm, gas | `germ0`/`germ1` (25, 26) | Alarm is high round a firing squad (the flush). |
| Crater countdown, scar | `scar_words` (28) = engine `crater` | Bound in the game. Local to hits. |
| Crystal charge | `charge` (21), `heat` (22) | Crystal cells only. |
| Plants, crust, set, steer | `news` blocks | Per cell. |
| Engine colour | `world` (1) | Species tint, gas, crater ember. Per cell. |
| Fine-grid sums | `fgrid` (17): count and cut, level, fed, headings | Built each frame by `draw_specks`, read by `prep`. |
| **Free:** `mcell[i].w` | binding 13 | A whole free u32 per fine cell. It could carry a quantity from `prep` to `base`, or last frame's density. |

**Cheap with one new binding (a Rust change, Engine and tools plus Look):**

- Raw `trail_in` f32. Unlike the byte it is not saturated, so it varies inside the body: old paths are thicker.
- `body` per-cell energy sums.
- `age` per walker, which gives old vs. new.
- `intent`, the walker's intended move, i.e. velocity.
- `share`, what each walker took from a crystal this tick, which marks where it is feeding.

**Frame-to-frame change** (moving vs. still, advancing vs. retreating) needs history. Prototyping it is not possible in the headless renders, because `look=` records the view only at capture times. In the game it could live in `mcell.w`, stamped with its fine cell's world coordinates so that a camera pan resets it instead of smearing it.

## 3. Proposed looks, each driven by real data

1. **Necks between neighbours (cohesion).** A loose walker lays a thin film toward each walker within 2 cells (look byte 1), out to the midpoint. The neighbour lays the other half. Groups then read as one blob with surface tension, and lone walkers stay small. Data: positions and the per-cell count. *Prototyped (A).*
2. **Translucency from the walker count.** The film's opacity is a straight function of the local count, with no 0.02 gate and no lift of the faint tail, so a sparse film shows the ground in proportion to how few walkers there are. Data: `wide` and `near`. *In A.*
3. **The trail as a wet sheath, not paint.** Where there is trail and no walkers, the ground darkens a little, takes a faint tint of the slime's hue, gains gloss and rises slightly, so the light catches its edge. The slime then reads as walkers plus the mucus they left. Data: trail byte and `wide`. *Prototyped (B).*
4. **Depth from energy (light from inside).** A fed body is a deep gel lit from within. A hungry rim thins until the ground shows through it, filtered by the hue: one Beer-Lambert number, `exp(-k·depth)`. Data: the mean `alive` already in `prep`. *Prototyped (B). It barely shows on the Trunk at 60 s, where the whole body is fed. It needs a hungry body to judge.*
5. **Living grain from headings and energy.** In the body, draw each walker's speck as a short faint line along its heading, bright by its energy, in place of today's near-invisible dot. The texture is then the walkers moving, not a bump map. Data: `walkers.z` and `alive`.
6. **The leading edge from density change.** Where density grew since the last frame the edge is wet and bright: a pseudopod tip. Where it shrank, matte and drier. Data: the count history in `mcell.w`. Needs the game, not headless stills.

## 4. Prototype results

### A. Necks plus count-translucency, for loose walkers

**Diff:** `c/protoA-bridges.diff` (shader: `c/a5.wgsl`).

What it changes:
- In `draw_specks`, a walker is loose when the engine's walkers on its 3×3 cells number ≤4. A loose walker:
  - adds a neck into `fgrid` toward each occupied cell within 2.3 cells, worth 5/15 of a walker per neck and carrying the walker's level;
  - is drawn as a round speck instead of the Sprawler's dash.
- In `prep`:
  - `near` falls to `near²` where walkers are loose;
  - the veil becomes `trail · min(wide/0.5, 1)²` instead of the 0.02 gate.

Results:
- **Planet 2, zoom 12** (`c/cmp_a5_p2.png`; left today, right A; full frame `c/a5_p2/...near.png` against `c/base_p2/...near.png`):
  - The octagons are gone.
  - Walkers 1-2 cells apart merge into glossy amber pools with lit rims and soft necks.
  - A lone walker is a faint small glow with a bright point.
  - It reads as one material that pools and splits, not as stamps.
- **Planet 1, zoom 6** (`c/cmp_a5_p1.png`): almost no change. The few loose walkers there get dimmer, maybe too dim. On 11-14 the owner asked for lone walkers to be brighter, so the lone speck may need more light.

Problems still open:
- The merged pools come out orange against the red discs. The pools are thicker, and the opaque body colour differs from the thin gel colour.
- The necks add mass, so a group can stand up as a raised body.
- 5/15 is a first guess. 3/15 might keep the necks thinner.

Cost: only loose walkers pay, at 34 reads of the look and up to 24 short lines each.

**Also tried: A0 beads** (`c/protoA0-beads.diff`, `c/cmp_a_p2.png`, `c/cmp_a34_p2.png`).
- Each loose walker drawn as a lit teardrop in the droplet layer.
- The teardrops read as pasted-on seeds or carrots, and as pebbles when rounder: the "bubble wrap" that was turned down on 11-14.
- The halo stayed, because it comes from the veil.
- Rejected.

### B. Sheath plus depth from energy, for the Trunk body

**Diff:** `c/protoB-sheath-depth.diff` (shader: `c/b.wgsl`).

What it changes:
- Removes the cord's `CORD_VEIL` and `CORD_RISE`.
- Adds `organic_mat`, which replaces `fed_mat`:
  - the sheath: `trail·(1−smoothstep(0.02, 0.35, wide))`, darkened by 0.3, tinted by 0.35 of the hue, gloss 0.7, rise 0.35;
  - the depth: `exp(−3.2·mix(0.3, 1, fed))` of the ground let through, plus inner glow 0.45·fed².

Results (`c/cmp_b_trunk.png`; top today, bottom B):
- The flat gold cord with its one-cell stair edge is gone.
- The body now ends in a lit, rolled wet rim over a dark glossy sheath where it has been.
- That edge is the most organic part of either prototype.
- The sheath is murky olive on this ground. Less darkening (0.15) or a lighter tint would help.
- The body's inside hardly changes, because it is fed everywhere at 60 s.
- B drops the Trunk's cords as a trait. Direction and Enemy would have to agree to that.

## 5. What I'd build next

1. **A as a look-lane experiment row, tuned first:**
   - neck weight 3/15;
   - fix the pool colour (a gel-to-body colour step that does not jump hue);
   - restore lone-walker light at zoom 6;
   - then film it at zoom 6 and 12 on planets 1, 2 and 5.
2. **B's sheath for all slimes** (not only the Trunk), lighter and tinted per biome next to the existing barrens and fen trail traits. Keep the depth-by-energy, but judge it on a hungry or severed body, e.g. a planet-3 run with the squad draining a crystal.
3. **Bind raw `trail_in`** (one binding) so the body can show its real paths inside, where the byte is saturated now. Then try idea 5, the heading and energy grain.
4. **History in `mcell.w`** for the advancing-edge look (idea 6). It can only be judged in the window, not headless.

Frame cost was not measured, because the software GPU says nothing about the GTX 1070. A adds work only per loose walker. B adds a few ALU operations per fine cell in `prep`.
