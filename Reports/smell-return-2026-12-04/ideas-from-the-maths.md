# Slime behaviours from the field maths (Enemy lane brief, 2026-12-04)

The doc Scott reads: [Slime behaviours from the smell maths, take two](https://claude.ai/artifact/1D2KkuiBUDqcxK9YfhH2iC). This file is the full working, by a sub-agent, checked in spots against the code.

Read-only review for Scott's ask: "review the math and brainstorm different
slime behaviors ... based on the math ... It needs to understand the actual
game play strategy too." Nothing here is built. Every idea is a field (its
sources, deposit, keep, spread, who reads it with what weight) or a local
walker rule that reads local fields and the walker's own state. No CPU timer,
no whole-slime mode or threshold, no state machine, no target picked for the
slime. Where an idea needs the CPU to touch a per-crystal number, it says so
under **Flag**.

Numbers marked *[est]* are estimates from the code's constants, not
measurements; *[unverified]* means I could not confirm it in the code.

---

## 1. The maths in one page

**Clock.** The game runs `Rules::tps` 15 ticks a second
(`larder_world/rules.rs:1693`) at `substeps = scale` = 2 fine steps a tick
(`larder_world/world.rs:885`): **30 fine steps a second**. Every keep below
is per fine step. A walker steps 1 fine cell a step (`big.rs:1585`), so a
straight walker covers **30 fine cells (15 dish cells) a second**.

**The blur law.** Every GPU field is a 3x3 mean times a keep each step
(trail `engine.wgsl:3516`, alarm `:3553`, scent `:3656`). A 3x3 mean is
diffusion with D = 1/3 fine cell² a step. With κ = -ln(keep):

- time scale τ = 1/κ steps = 1/(30 κ) s; half-life 0.693 τ
- length scale λ = sqrt(D/κ) = sqrt(τ_steps / 3) fine cells
- a steady source of strength A gives s(r) ≈ A exp(-(r-R)/λ) outside it.

| Field (source) | keep / step | τ | half-life | λ (fine) | read by |
|---|---|---|---|---|---|
| Trail, plain C (`big.rs:1587`) | 0.90 | 0.32 s | 0.22 s | 1.8 | all sensors, `so` out |
| Trail, Drifter (`tiers.rs:137`) | 0.93 | 0.46 s | 0.32 s | 2.1 | |
| Trail, Sprawler in a run (`run.rs:1006`) | 0.92 | 0.40 s | 0.28 s | 2.0 | |
| Trail, Trunk (`tiers.rs:150`) | 0.95 | 0.65 s | 0.45 s | 2.5 | |
| Crystal scent (`big.rs:1592`; lay x0.15 held, `:1594`, `engine.wgsl:3609`) | 0.97 | 1.09 s | 0.76 s | 3.3 | sensors at `sso` 36 fine (`world.rs:888`) |
| Alarm, shape C's flinch (`shapes.rs:116`, `big.rs:1559`) | 0.90 | 0.32 s | 0.22 s | 1.8 | weight -1 |
| Alarm, alarm tiers (`tiers.rs:168-213`) | 0.98 | 1.65 s | 1.14 s | 4.1 | weight +3 |
| Scar, Grudge (`tiers.rs:201`, `engine.wgsl:849`) | 0.9999, per cell, no spread | 333 s | 231 s | 0 (the alarm's 4.1) | weight +0.5 |
| Far smell (CPU walking distance, `raids.rs:392`, `big.rs:6068`) | none; rebuilt every 2 s | - | - | infinite | lean `w(d_here - d_sensor)` |

**Reach law.** Walkers compare readings, so a field has no absolute floor;
it reaches as far as its sensor gap beats the other fields' gap C there:
`r_reach ≈ sensor + λ ln(A g / C)`, g the share of the field that differs
between two sensors. Multiplying a source by f moves its edge only λ ln f
(3.3 fine cells per factor e for the scent). Worked for a free crystal (the
scent review's settled profile: 0.73 at 30 fine cells from the centre,
2.5e-3 at 48): the scent beats the far lean (gap 0.8 to 3.8 at w 0.3, below)
where the sensor reads more than about 1 to 4, i.e. a sensor within 25 to
30 fine cells of the centre, a walker within **about 60 fine cells (30 dish
cells)**. That is the report's "walkers within about 25 dish cells come back
on the crystal's own scent". Held (x0.15) shrinks it 3.3 ln(1/0.15) = 6.3
fine cells.

**Argmax law (the walker's decision).** A walker reads three sensors (ahead,
±`sa`) and turns ±`ra` toward the largest (`engine.wgsl:2425-2433`). A lean
of weight w adds `w (d_here - d_sensor)` (`far_near`, `:1946`); across a
straight walking-distance slope that is `w so cos(angle to the slope)`. Its
gap between sensors is

- heading on (keeps it straight): `w so (1 - cos sa)`
- broadside (turns it): `2 w so sin sa`

| Tier (so, sa) | heading-on gap | broadside gap | at w = 0.3 (calm, `FAR_CALM` `:1940`) |
|---|---|---|---|
| Plain C (9, 45°) | 2.6 w | 12.7 w | 0.8 / 3.8 |
| Drifter, planet 1 (18, 90°) | 18 w | 36 w | 5.4 / 10.8 |
| Trunk (18, 22.5°) | 1.4 w | 13.8 w | 0.4 / 4.1 |
| Sprawler in a run (6, 45°) | 1.8 w | 8.5 w | 0.5 / 2.5 |

The lean decides wherever the other fields' sensor gap C is smaller. On flat
ground (inside a body, where all three sensors read the same trail; or out
on open ground) C ≈ 0, so **any w > 0 turns the walker within a few steps
(ra 45° a step) and it walks at full pace**. The weight is a gate, not a
speed: it sets *which* walkers obey (C below the gap), never how fast they
go. At a body's edge C is the trail's contrast, about laid/(1 - keep) =
0.9/0.07 ≈ 13 on planet 1's Drifter (`gpu/larder_world.rs:57`: laid = 5 x
walkers / 100,000, 18k walkers) *[est]*; edge walkers facing in stay, edge
walkers whose three sensors have all left the body (λ_trail ≈ 2 fine cells,
sensors 9 to 18 out) see C ≈ 0 and go. **A body leaks toward a far target
through its rim that faces it.**

**Five consequences used below.**

1. **The CPU ramp is "silent Q, then w*/w of the way up T".** Walkers obey
   once `G w > w*`, the weight that beats their local C. Return ≈ Q + T
   w*/w + D/v. A remnant in the open has w* ≈ 0.02 to 0.1 *[est]* (its old
   crystal's dim scent), so it goes at G ≈ 0.1 to 0.3: 20 + 4 to 13 + 3
   (100 fine cells at 30 a second) = 27 to 36 s. Measured: 35 s
   (`Reports/smell-return-2026-12-04/`, built-s2). To delay the *first*
   walker you need G = 0 exactly; T only meters how many follow.
2. **Lowering w does not slow a remnant.** At w 0.15 its gap (0.4 to 1.9 on
   C) still beats C ≈ 0 in the open. Only a gate (G = 0) or a competing
   field stops it.
3. **The crystal's scent and the body's edge births bring back what is
   near** (60 fine cells; s1's 100 cells in 10 s), whatever the far smell
   does. A true quiet has to gate those too.
4. **The endgame tail is births replacing kills.** The cap is reset each
   second to living x 1.005 + 1 (`ceiling.rs:461`), so every kill opens
   room, and parents bank up to 2 births of energy (`engine.wgsl:2733`).
   dN/dt = (β - κ)N with κ = kills/N = 113/1,500 = 0.075/s and β =
   births/N ≈ 0.065/s: net about -1%/s. His log: 10% to 3% of the peak in
   147 s, ln(10/3)/147 = 0.82%/s. The model fits. **The pace cap caps
   growth, not replacement.**
5. **Kill density per cell grows as the slime shrinks.** A squad kills about
   K a second wherever it fires; a slime of N walkers at about one a cell
   in its reach takes K/N kills per cell per second: 113/1,500 = 0.075 in
   the tail, about 90/5,000 = 0.018 on a midgame front *[est]*. A rule keyed
   to kills per cell per second therefore bites late without any whole-slime
   switch.

**Stale comments found while checking (not ideas).** `tiers.rs:198-200`
says the Grudge's scar "halves in about 40 s"; at 30 steps a second 0.9999
halves in 6,931 steps = 231 s (the scent review's table agrees: 3.9 min).
`tiers.rs:172-173` says the Sleeper's `sleep_death` 1e-4 is "42 s"; it is a
mean of 333 s. `engine.wgsl:1795-1797` and `ceiling.rs:254-257` still say
the far smell's drift is "linear in its weight"; the argmax makes it a
threshold (the 12-04 review says the same).

---

## 2. Ideas, ranked

Ranked by fun and by how directly the maths backs them. Ideas 1 to 3 share
one new field, **dread** (R, "what the dead leave"); each is a separate
coupling with its own threshold, so each can land, be tuned or be dropped on
its own.

### The dread field (shared by ideas 1, 2, 3, 5, 6, 7)

- **Source:** each walker the squad kills (shot `strike` `engine.wgsl:4317`,
  burst `kill`, `firekill`; not starving or withering) adds q = 1 to a
  per-cell u32 count `kdep`, read and cleared by the trail pass. Units:
  kills per cell.
- **Update (trail pass, like the alarm and prey blocks):**
  `R_i ← keep_R [(1-s) R_i + s mean3x3(R)] + q kdep_i`
- **Numbers:** τ_R = 20 s, keep_R = exp(-1/600) = 0.998335 a step; spread
  s = 0.03 to 0.05, so D_R = s/3 ≈ 0.013, λ_R = sqrt(D_R x 600) ≈ 2.8 fine
  cells: a soft edge a few cells wide, and about a quarter of a 900-cell
  crystal's dread leaks past its rim over τ *[est]*.
- **Kills, not hits:** firing into empty ground lays nothing; the alarm
  (laid per hit, `SHOT_ALARM` 50, `squad.rs:76`) stays the flinch's.
- **On screen:** it is a real field, so drawing it as a dark residue that
  fades over a minute obeys "the picture is the data" (Look and
  interface's call and wiki/looks/art-direction.md). Ideas 1 to 3 only play
  well if the player can see why the slime stays off a crystal.
- **Cost:** one more blurred block in the trail pass (one tile array, as
  the alarm's), about +5 to 10% of that pass *[est]*, 0.03 to 0.08 ms a
  step on planet 12 (trail 0.84 ms after tiling); updated every 4th step
  with keep_R⁴ and 4x deposit it is a quarter of that and invisible at τ 20
  s. One `atomicAdd` per killed walker. W x H floats of memory.

### 1. A crystal soaked in its dead goes silent (replaces the CPU ramp)

*Player:* "Where I slaughtered it, the ground is stained, and the slime
stays away from that crystal until the stain fades; the harder I hit it, the
longer it stays away."

**Mechanism.** The far smell's source gain stops being a CPU clock and
becomes the dread on the source itself:

- `pilesum` (already a per-pile reduction on the GPU, `engine.wgsl:3918`)
  also sums R over the crystal's cells: N_p = Σ R, "the decayed count of the
  dead on it".
- `G_p = clamp( ln(N1 / N_p) / L, 0, 1 )`, written as `quiet = 1 - G_p` in
  pile word 11. `far_gain` (`:1799`) and `roam_pick` (`:5639`, skips quiet
  ≥ 1) read it unchanged. The CPU stops writing it.
- Optional 1b, the near pull: each crystal cell lays its scent x
  `clamp(ln(R1/R_j)/L, 0, 1)` (`scent` pass, `:3609`), so a stained crystal
  stops drawing the walkers within 60 fine cells too (consequence 3), and
  its clean side draws first.

The log is chosen on purpose: N_p decays as exp(-t/τ), so ln N_p falls
linearly, and G is **exactly Scott's shape: silent, then a straight ramp**:

`G(t) = clamp((t - Q)/T, 0, 1)`, with **Q = τ ln(N_end/N1)** and
**T = τ L**.

**Prediction (worked).** Pick τ = 20 s and L = 2, so T = 40 s as he chose.
The dead on a crystal at the end of a clearing of H seconds at k kills a
second: N_end = k τ (1 - e^(-H/τ)). Calibrate N1 so the report's clearing
gives his Q = 20 s: k ≈ 10/s *[est: the LARDER_CLEAR runs print cover and
walkers near, not kills]*, H = 30 s: N_end = 10 x 20 x (1 - e^-1.5) = 155,
so N1 = 155/e = **57 dead**.

| Fire on the crystal | N_end | Q = 20 ln(N_end/57) | first walkers back ≈ Q + 0.1-0.3 T + 3 s |
|---|---|---|---|
| 2.5 kills/s for 30 s | 39 | 0 (G starts at 0.19) | about 5 s: a light touch buys nothing |
| 5/s for 30 s | 78 | 6 s | 13 to 21 s |
| **10/s for 30 s (calibration)** | **155** | **20 s** | **27 to 35 s (CPU ramp measured 35 s)** |
| 20/s for 30 s | 311 | 34 s | 41 to 49 s |
| 40/s for 30 s | 622 | 48 s | 55 to 63 s |
| one mortar volley, 200 dead | 200 | 25 s | 32 to 40 s |
| **holding:** kills ≥ N1/τ = 2.9 a second on it | stays ≥ 57 | silent while the kills go on | - |

Each doubling of the slaughter adds τ ln 2 = 14 s of quiet. A slime that
keeps coming back and dying builds its own stain, so the second and third
retakes come later than the first ("it learns"). The same law runs in the
other direction: soldiers standing there without killing do not hold it,
which keeps his 19:06Z ruling ("the 20 seconds starts right away") in
spirit: only fire holds a crystal quiet. Using the sum (not the mean) makes
Q the same on a big or a small crystal.

**Gameplay.** Decision: how hard to hit a crystal before moving on
(overkill buys time, on a log), whether to come back and re-stain it, or to
spend a mortar on it. Counter-play: the slime uses the quiet elsewhere; the
hunt, surges and charges never read the far smell, so soldiers on a stained
crystal are still attacked (his 18:57Z rule). He sees the stain fade and the
slime come back as it does.

**Tier palette (optional, same field):** the Grudge ("where you hurt it, it
grows back tough") could read the gate the other way, G = 1 always and its
scar's +0.5 pull on top, so it comes straight back to its dead.

**Predicted side effects to watch.** A turret-held pump crystal: turrets
kill, the crystal goes quiet, the slime stops coming, the stain fades, it
comes again: attacks in pulses of about Q + travel *[est]*. With 1b, the
Dozer dozes where the scent is low (`wake_scent`), so a stained crystal
would put its Dozer to sleep; read unmasked scent there, or keep 1b off on
that tier.

**Cost.** One read of R per crystal cell and one `ln` per pile per step in
`pilesum`; 1b adds a read and a log per crystal cell in `scent`. Nothing per
walker. Reuses `far_gain`, `Pile::quiet`, `roam_pick`.

**Test.** `LARDER_CLEAR=T:C:HOLD` (`headless.rs:443-450`) with N_p added to
its `clear t=` line. Deciding measure, named first: seconds from the end of
the clearing to 30 covered cells. Runs: HOLD 10, 30, 60 s, two burst sizes,
s2 (remnant) and s1 (crystal 8, the fringe), paired against today's CPU
ramp. Predictions: N_p falls as e^(-t/20); return time against ln(N_end)
has a slope near τ = 20 s; the calibration clearing returns at 35 ± 10 s.
Smoke: idle hand still loses its crystals, no soft lock (R always decays).

**Dead ends.** Not a flee: nothing reads R in a sensor, so it cannot herd
the slime off soldiers (`Reports/dead-ends.md:59`, "any rule that keeps the
mould off soldiers makes their fire a free win"). Not a dimmer: the report's
rejected "dimming the crystal's scent ... the whole held-to-free change is 6
fine cells"; this zeroes the far smell's gain, the lever the maths says
works.

**Flag.** N_p is an aggregate of a field over the crystal's own cells,
computed on the GPU: the source's strength is the field at the source. No
CPU number feeds it. But today's fallback (when every free crystal is quiet,
the squad's pumps and soldiers become the sources, `raids.rs:863`) is a CPU
decision per crystal; it would read the GPU's `quiet` word back (pile words
are already read back each frame) instead of `lost_for`. Same rule, clock
replaced by the field. Idea 5 removes that fallback.

---

### 2. Salted ground: nothing is born where it died

*Player:* "The slime stops regrowing where I am killing it; it regrows
behind, and creeps back over the stain as it fades."

**Mechanism.** One more test in `breed`'s child-cell check, beside barren
and charred ground (`engine.wgsl:3004`): no child lands on a cell with
R > R_b. The parent's energy stays; `energy_flow` carries it to parents
outside the stain, who bud there.

**Prediction.** In steady fire R ≈ k_c τ (k_c kills per cell per second).
With **R_b = 0.6**, births stop where k_c > 0.6/20 = 0.03 (one kill per cell
per 33 s):

- **Endgame tail:** k_c ≈ 0.04 to 0.075 (consequence 5) gives R ≈ 0.8 to 1.5:
  blocked. Midgame front: k_c ≈ 0.018 gives R ≈ 0.36: not blocked *[est]*.
  It bites when the slime in the squad's reach is under N* = τK/R_b =
  20 x 113/0.6 ≈ **3,800 walkers**: a stronger squad breaks a bigger
  remnant.
- **Tail time:** dN/dt = (β f_out - κ)N, f_out the share of the remnant
  outside the stain. Today 0.82%/s (10% to 3% of the peak in 147 s). All in
  the stain: 7.5%/s, **10% to 3% in 16 s**. Half: 4.3%/s, 28 s. A fifth
  inside: 52 s.
- **s1, a big body beside a crystal** (100 cells refilled in 10 s by births,
  which the CPU ramp did not touch): refill held until R < R_b, τ ln(R/R_b)
  = 20 ln(1.5/0.6) = 18 s after the fire stops, then the edge creeps in.
- Total births barely change in the midgame: the cap and the energy still
  set how many; the stain sets where.

**Gameplay.** Decision: fight on the slime's crystal (its births there stop)
or elsewhere; in the endgame, camp the crystal with the most walkers, then
the next. Counter: it regrows on crystals you are not on, so leaving one
unwatched lets it rebuild. Readable: regrowth halts at the stain's line.

**Cost.** One read of R per ready parent per step (as the soil test). Fully
local, GPU only.

**Test.** s2 (`LARDER_CULL=100:0.95`) then `LARDER_CLEAR` on the remnant's
held crystal for 60 s with `hand=idle`. Deciding measure: the remnant's
e-fold time during the clearing (predicted 13 to 30 s against about 120 s),
from births (`wstat[16]`) and kills a second. s1 crystal 1: seconds to 100
cells (predicted about 18 s after the clearing, against 10 s with the
clearing still on). Smoke: planet 1 to 3 with `hand=greedy`, slime size at
2:00 within noise (midgame not bitten).

**Dead ends.** `dead-ends.md:155` (*room*: births blocked in the crowd cut
the slime 18% because it blocked births *everywhere* dense); this blocks
them only where the squad's kills are dense. `:161` (the origin whose break
"stopped births ... made the game even easier"): that stopped all births at
once, by a CPU switch; this stops them only under fire, and the slime
charges on.

---

### 3. Spoiled food: an isolated remnant panics and dries (the break)

*Player:* "If I bleed a lone crystal's slime hard enough, its food goes
foul: the slime on it goes wild, charges my squad, and dries up."

**Mechanism.** In `eat`, a crystal cell with R > R_s gives no share
(`engine.wgsl:3895`): the dead foul the food. Everything after is existing
rules:

- No share, no food news from eating (`ngather`, `:2825`).
- A walker whose only news came through that crystal hears nothing for the
  lag (150 steps = 5 s), then **panics**: creeps 1.5 s, then charges the
  nearest soldier within the gun's range + 5 dish cells (58 fine cells) at
  2x pace for 0.5 s, or runs for the nearest crystal with charge
  (`panic_to`, `:1444`).
- It also **withers**: 1% every 15 steps = 2%/s, half-life 35 s
  (`engine.wgsl:2694`, shape C's `wither` 0.01).
- A body joined to any clean crystal keeps hearing news through the slime
  (`nturn`, max over neighbours), so **only an isolated remnant breaks**.
  The midgame body never does. That is the "break" he remembers (a remnant
  drying off food), made local.

**Prediction.** With R_s = 0.6 (as R_b), a remnant whose only crystal is
under fire: income 0 at once; banked parents bud at most once more (a
walker at E = 2 buds into two of 0.9, neither ready), so births from banks
end within about N/β = 15 s; after 5 s, decline +2%/s from withering plus
the kills from its charges. With idea 2: κ ≈ 0.075 + 0.02 = 0.095/s, e-fold
10.5 s.

**Variant 3b (the neck cut).** A cell with R > R_n (higher, 1.0) also
relays no news in `nturn`. Concentrated fire across a 4 to 8 fine cell neck
then severs the lobe beyond: it panics after 5 s and withers at 2%/s. The
"Cut card" the gun plan dropped (`dead-ends.md:128`) becomes something fire
does by itself, where the player chooses to aim.

**Gameplay.** Decision: isolate a remnant on one crystal before bleeding it;
in 3b, where to aim (a neck) to sever a lobe. Counter-play: the cut part
charges, so it costs soldiers; walk away and the stain fades in τ ln(R/R_s).
Readable: the cut slime goes dull (the starve look) and lunges.

**Cost.** One read of R per crystal cell in `eat` (3b: one per cell with
news in `nturn`). Reuses wither, panic and the news.

**Test.** s2 remnant held to its one crystal, `LARDER_CLEAR` 60 s.
Deciding measure: withered per second (`wstat[18]`) from 5 s on, predicted
about 2% of the remnant per second; with `hand=greedy`, soldier bites by the
remnant in the first 10 s (more than with R_s off). 3b: a lobe on planet 2
with fire across its neck; its walkers at 20 s (predicted about 70% of
those not shot).

**Dead ends.** `dead-ends.md:80` (withering by income rejected: the fed body
"lives on its store"); this keys on news, as `wither` does today.
`:67` (shared energy starved everything at once: a cliff); spoiling one
crystal leaves a connected body fed.

---

### 4. Flanking: the slime routes round its own dead

*Player:* "After I pile up kills on one front, the next attack comes round
my side."

**Mechanism.** The hunt, wave and units maps (CPU walking distances,
rebuilt each second) price each block by the dread on it:
`step cost = base x (1 + a R_block)`. Walkers' leans down those maps are
unchanged; only the shortest paths move. The scent review's recommended
first prototype (its idea 3), now with a concrete cost field.

**Prediction.** Crossing a stain W fine cells deep at dread R costs `a R W`
extra. The squad's kill zone is about its gun range deep (W ≈ 48 fine). With
a = 4: midgame front R ≈ 0.36 gives +69 fine cells, tail R ≈ 1 gives +190.
Going round a soldier line to its side is about a quarter circle, 48 x π/2
≈ 75 fine cells. So in the midgame the approach splits between front and
flank, in the tail it comes from the side. Paths straighten τ ln(aRW/Δ) =
20 ln(69/40) ≈ 11 s after the fire stops. Firing on the flank stains it in
turn, so the attack probes round the squad.

**Gameplay.** Decision: rotate, wall a flank, or post turrets on the side
you have not used. Counter: walls cost it steps already; a squad that moves
leaves its stain behind. Readable via the stain.

**Cost.** CPU: Dijkstra with weighted edges once a second (the bucket ring
in `walk_field`, `big.rs:6068`, takes costs 2 and 3; integer costs up to
2 + 2a R need a wider ring). GPU: a coarse reduction of R (8x8 fine
squares, about 10 KB at scale 2) read back each second.

**Test.** `hand=greedy` with the squad held still (or a turret ring), planet
1 and 4. Deciding measure: the bearing of walkers entering gun range, as a
histogram per 10 s, with the cost on and off; predicted the mean bearing
swings away from the first front within 10 to 20 s.

**Dead ends.** `dead-ends.md:150` (`Rules::avoid`) was the *squad* routing
round slime; different. This keeps the slime coming at soldiers, from a new
side, so not the flee family.

**Flag.** The CPU reads a GPU field as edge costs. No per-crystal or
per-slime number.

---

### 5. The far smell as the log of a smell: dread sets a source's cost

*Player:* "When a crystal is too bloody, the slime turns on my squad or on
the next crystal instead, and the closest slime turns back first as the
stain fades."

**Mechanism.** The far lean is the gradient of a walking distance, which is
exactly -ℓ times the gradient of ln(S e^(-d/ℓ)): the log of a smell with
source strength S. Source strength enters only as a starting distance,
P = ℓ ln(1/S). So build the far field from all sources with starting
potentials (Dijkstra seeded at P_j instead of 0):

- each free crystal: `P_j = ℓ_P max(0, ln(N_j/N1))` (N_j from idea 1);
- the squad's soldiers and pumps: always sources, at a fixed P_s.

This replaces today's CPU fallback ("all quiet, then the squad") with
physics: the slime goes for whichever target is cheapest, distance plus
dread. The lean, its weight and its cost per walker do not change.

**Prediction.** P_j falls linearly at ℓ_P/τ fine cells a second, so a
stained crystal's basin regrows outward from it at about that speed: the
nearest slime turns back first. A walker at distance d from crystal j and
d_s from the squad goes for the squad while `d + P_j(t) > d_s + P_s`. With
ℓ_P = 100, P_s = 150, after the calibration clearing (P_j = 100 ln(155/57)
= 100, shrinking 5 a second): a remnant 60 from the crystal and 40 from the
squad (160 vs 190) still goes to the crystal; ℓ_P = 200 (P_j = 200) makes it
counterattack for (260 - 190)/10 = 7 s. A second free crystal at 150:
`60 + P_j < 150` after 4 s at ℓ_P 100. So the geometry decides
"counterattack or pull in", as he allowed (11-30: "Both are fine and
different slimes and different situations should call for different
reactions").

**Gameplay.** Decision: where to stand after clearing; between the remnant
and its next crystal, you become the target. Counter: walls change walking
distance, so they steer the choice.

**Cost.** CPU: seeds only (the bucket queue already handles distances); GPU:
none.

**Test.** Dump the far field before and after a clearing; paired runs with
`hand=greedy`, deciding measure: soldier bites in the 30 s after a clearing.

**Flag.** The CPU seeds each source with a number from the crystal's own
dread sum (read back). It is the field's value at the source, not a clock,
but it is a per-crystal number the CPU uses. If that is too much, idea 1
alone gives the quiet without it.

---

### 6. A wound bleeds the body (dread drains energy)

*Player:* "A small slime I keep bleeding runs out of strength everywhere,
not just where I shoot."

**Mechanism.** In `life`, upkeep `u = u0 + u_R min(R_here/R_ref, 1)`.
`energy_flow` (0.05; energy diffusion about 3 x 0.05 = 0.15 fine cell² a
step at one walker a cell) carries the loss into the connected body, so the
stain is an energy sink for everything joined to it.

**Prediction.** The body empties in about N Ē / (30 u_R N_in), N_in the
walkers in the stain. u_R = 0.002 a step (10x C's upkeep 0.0002,
`shapes.rs:11`), Ē = 1.5: a tail remnant with a third of itself in the
stain empties in 1.5 x 3/0.06 = **75 s** and stops budding (E < 1) in
about half that; a 30,000 midgame body with 5% in the stain, about 500 s,
far under its income: invisible.

**Gameplay.** Decision: keep bleeding a small slime rather than chase it.
Readable: the slime's colour dims toward starving everywhere.

**Cost.** One read of R per walker per step in `life`.

**Dead ends.** `dead-ends.md:67`: "shared energy runs dry everywhere at
once ... A cliff, not a knob". This is the same risk; its re-test condition
("sharing capped per tick or falls off with distance") is not met today.
Ranked below 2 and 3 for that reason; a softer twin of idea 2.

---

### 7. The Swarmer breathes: a fast lure and a slow inhibitor (one tier)

*Player:* "The Swarmer floods a wound, piles its dead up, pulls back for a
few seconds, and floods in again; the more I kill each wave, the longer the
gap."

**Mechanism.** An activator-inhibitor pair from two existing time scales:
the alarm (+3, τ 1.65 s, λ 4.1 fine) pulls calm walkers to a fresh wound;
dread over a threshold pushes them off: each sensor adds
`-w_R max(0, R - R_r)`. Charges, surges and panics never read it. The field
way to what `Game::time_waves` scripts.

**Prediction.** Off-phase = τ ln(R_peak/R_r) = 20 ln 2 to 20 ln 3 = **14 to
22 s** for an overshoot of 2 to 3x; on-phase is the approach time. To turn
a calm walker, the push must beat the hunt's lean (`HUNT_PULL` 30 from step
4, `run.rs:645`: heading-on gap 30 x 9 x 0.29 = 79): w_R (R - R_r) x 0.5 >
79, so w_R ≈ 300 per unit of dread over R_r *[est]*.

**Gameplay.** Decision: fire discipline: kill a whole wave to buy a long
gap, or thin it and face shorter ones. Readable: the attack's rhythm follows
the stain.

**Cost.** Three reads of R per calm walker per step (the sensor cells the
alarm already indexes).

**Dead ends.** Close to the flee family. `dead-ends.md:62` (`Tier::Wary`,
the scar read away: "scattered fire scars everywhere and herds it off every
crystal"; re-test "the avoiding reads only a spot hit many times (a
threshold on the scar)") and `:59` (the flee failed the census gate). This
is thresholded (only a repeated kill zone), leaves charges alone, and is one
tier's trait, which meets that re-test condition; it still needs the gate's
random and idle rows beside it.

---

### 8. Quorum births (an Allee effect)

*Player:* "Once I break it into scraps, the scraps cannot grow back."

**Mechanism.** A parent buds only if at least n_q of its 8 neighbours hold
walkers (8 `occ` reads per ready parent in `breed`). No new field.

**Prediction.** Neighbour counts: a packed body's rim about 5, a crater's
rim inside a body 5 to 7, a thread 2, a front 1 to 3, a lone walker 0. With
n_q = 3, bodies bud as now, scraps and threads do not: a scattered remnant
can only shrink. But a remnant packed on a crystal keeps budding at its
crater rims, so **this does not touch the on-crystal tail**; it only stops
scattered scraps.

**Gameplay.** Decision: scatter it (blasts) rather than drain it. Risk: the
Sprawler's threads and the Trunk's cords stop budding; it would be one
tier's trait (the Drifter's droplets).

**Dead ends.** `dead-ends.md:69` (`lone_upkeep`: the scouts that find
crystals are lone walkers) and `:155`/`:157` (local-density birth rules cut
the slime's size). Ranked last for that.

---

## 3. Replacing today's ramp (summary)

Today (`ceiling.rs:264`, `rules.rs:1008-1019`): a CPU clock per crystal,
`lost_for`, silent 20 s from the let-go, then linear to full over 40 s,
written to `Pile::quiet`.

Replacement (idea 1): `quiet = 1 - clamp(ln(N1/N_p)/L, 0, 1)`, N_p the dread
summed over the crystal, written by `pilesum` on the GPU. Because the dread
decays exponentially and the gain reads its log, the gain is silent for
**Q = τ ln(N_end/N1)** and then rises in a **straight line over T = τ L**.
With τ = 20 s, L = 2, N1 = 57 dead: T = 40 s, and the calibration clearing
(about 155 dead) gives Q = 20 s, his pick, and a first return near the
measured 35 s. The squad's fire then sets the delay: Q = 20 ln(dead/57) s,
+14 s per doubling, nothing for a light touch, held indefinitely by 2.9
kills a second on the crystal. Add 1b (scent mask) and idea 2 (no births in
the stain) and the near pulls (scent within 30 dish cells, edge births) are
gated too, which the CPU ramp never did.

## 4. The endgame tail (summary)

Births replace kills because the cap follows the living count each second
and parents bank 2 births: net -0.82%/s in his log. Three local rules make
losses stick, all keyed to kills per cell, which rise as K/N when the slime
shrinks, so none is a whole-slime switch:

- **Idea 2 (salted ground):** no births where R > 0.6. Bites when the slime
  in reach is under τK/R_b ≈ 3,800. Tail 10% to 3%: 16 to 52 s against 147 s.
- **Idea 3 (spoiled food):** no eating where R > 0.6; an isolated remnant
  loses its news, panics at the squad and withers at 2%/s. The local break.
- **Idea 6 (bleed):** a softer, riskier twin of 2.

Not proposed: changing the pace cap itself (a whole-slime CPU number).

## 5. Considered and dropped by the maths

- **A weaker far smell everywhere:** argmax, so a remnant in the open still
  walks at full pace (gap 0.4 to 1.9 against C ≈ 0); it only thins the rim
  leak. (He turned it down too.)
- **Hunger as the ramp:** banks of 2 births at 0.006 a second of upkeep make
  hunger a 167 to 333 s clock; raising upkeep 5-10x starved the landing
  (11-21).
- **Dimming a crystal's scent:** λ ln f, 3.3 fine cells per factor e.
- **A longer or louder alarm flee:** λ 1.8 to 4.1 fine, τ 0.3 to 1.7 s; it
  moves only walkers beside the wound (`dead-ends.md:48`), and read wider
  it is the Wary failure.
- **A slow, wide "call" smell that arrives late:** the 3x3 spread's light
  cone is 1 fine cell a step (30 a second) and walkers follow 1e-12, so it
  arrives at once unless something competes.
- **Upkeep by thin trail (drying):** it is `lone_upkeep` (dead end: scouts
  are lone), and the tail sits on crystals, where it eats.

## 6. Anything global, plainly

- Idea 1: GPU only, except today's CPU fallback reading the GPU's `quiet`
  back (same rule, clock replaced by the field).
- Idea 4: the CPU reads the dread field as edge costs (a field, no
  per-crystal number).
- Idea 5: the CPU seeds each crystal source with its dread sum: a
  per-crystal number used by the CPU (from the field, not a clock).
- Ideas 2, 3, 6, 7, 8: local GPU rules.
- Not touched, but noted: the pace cap (`ceiling.rs:461`) and the 3% break
  (`Rules::broken`, `rules.rs:1788`) are whole-slime CPU rules already in
  the game.
