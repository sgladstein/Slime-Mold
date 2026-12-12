# Mountains look review (2026-12-12)

Scott 2026-12-12 03:58Z: "evaluate the mountains visual and how to make it
look better". Page: https://claude.ai/artifact/GfZRG6pXmKS78KuMUCcWFt (copy:
`index.html` here, with every still and the pan clip).

## How

Main at 7388d98, planets 1-8 on seed 3 (`map=planet:D:3 mode=squads
hand=idle at=1`, 1600x1000, software Vulkan). Spots picked by rule
(`rockspots.rs.txt`, a scratch example): the 64x64 window with the most
rock, the rock nearest the map's centre, the highest rock (land + crag), the
cliff face nearest the centre, all more than 96 map cells in from the edge.
Zoom 3, 6 and 12. `centre=` takes map cells / 2 on generated planets.

## Findings

1. **Putty, not stone.** At zoom 6-12 formations are smooth folds. Rock's
   height is one sample a game cell (two map cells, `crags` on `COARSE` 2),
   cubic B-spline in the view; light caps rock slopes at `ROCK_SLOPE` 1.3
   and lifts shade to 0.35 + 0.65; the generator's gullies cut a third.
2. **Cut-outs on the land.** Hard rounded outline, ground unchanged to the
   edge; no foothills, scree, talus or boulders.
3. **One shape, one grey.** Spine-and-spurs on every planet; the core world
   is confetti of small blobs. Only the barrens' sandstone and fen moss
   differ.
4. **Cliffs read as worms.** Open-land faces a cell wide, beaded; shadows
   read as ruts; grid-straight land tone edges beside the meadow's cliff.
   Not mocked (keep-or-drop card open).

## Mock-up (scratch, not landed)

`mock-levelgen.diff`: 14 rounds of stream-power erosion on each range's
coarse height after today's gullies (cut = K sqrt(area) slope, K 0.04,
capped at 0.4 slope a round, floor 0.12 of the start). Outline and walkable
cells unchanged. Build time (cloud, seed 3): +0.1 to +0.8 s a planet, core
world 12.6 s -> 14.5 s; it runs `drain_area` over the whole coarse grid,
so restricting it to the rock's boxes would cut most of that.

`mock-view.diff`: rock slopes lit to 2.6 at 1.5x relief, sky fill 0.3 +
0.7, crest light and gully shade from the height's curvature (five
samples of land + rise), high rock lighter; ridged chutes down every slope
from zoom 3.5-6.5 (today only slopes over 0.5); the outline broken by a
ridged noise under half a cell; a scree apron outside the edge (too faint).
Not timed on the 1070; estimate +0.2-0.4 ms a frame at 4K, mostly the
curvature, which could move to prep once a cell.

Seen: the valleys do most of the branching (the three-way stills); shaded
flanks darker than today; fen moss reads less.

## Ranked options (card in the thread)

1. Valleys + light + eroded stone (the mock-up), tuned and timed.
2. The foot: scree and talus fans from the generator, boulders as map things.
3. Rock per planet type (granite + snow, mesas, mossy boulders, karst towers,
   glassy core rock).
4. Core world: fewer, bigger formations.
5. Cliffs: drop, or a face that reads as a drop (waits on the open card).

## Grounded rock: three review rounds (12-12 08:48Z ask)

Scott 08:47Z: "there is still a disconnect between the mountain and the
ground ... placed on top or even floating a little"; 08:48Z: "run a
multi-agent review/workflow to keep improving the landscape". Each round,
three fresh reviewers (environment artist, art director, geomorphologist)
judged the same 9 stills (today, earlier rounds, current; brief in
[review-brief.md](review-brief.md)), then I fixed what they agreed on. The page's
"Update" section shows today, round 0-3 strips and today vs round 3.

- Round 0 = the mock-up above. Floating cues they named: `terrain_over`'s
  offset copy of the outline (`TER_CAST`) read as a drop shadow; a crisp lit
  rim; the ground's plates/cracks/ripples ran unchanged to the edge.
- Round 1: land apron near rock in `relief_with` (`MK_FOOT`, 0.4 lift over
  22 map cells + 0.35 lift exp(-d/5)) and the rock's rise eased over its
  outer 7 coarse cells in `crags`; offset outline shadow kept on walls only
  (the height-traced `sky_ray` shadow stays); contact shade; value floor
  0.5 + 0.55; tint 30% to `plain_soil` hue; calmer strokes. Rejected: the
  value floor (dark planets' rock glowed, 4x the ground) and the calm
  strokes (putty with wood-grain bands).
- Round 2: round 0's chutes back at ~60%; floor back to 0.3 + 0.7; tint 40%;
  rock albedo capped at 2x `plain_soil`'s value; bead fringe removed; a
  gravel apron over the ground (`mk_scree`, before `terrain_over`), under
  the slime (`mat_at` vis/body/gem). Gotcha: `terrain()`'s field reaches
  only ~0.5 cell past the edge, so the apron needs its own distance (a
  stride-2 scan of `tcell`, 11x11, radius 10 cells); and zoom is pixels
  per game cell (6 px a cell at zoom 6), so stone sizes went 4x up.
- Round 3: gravel in the ground's hue (55% toward ground hue x 0.9 with 30%
  rock), stones on a jittered 0.85-cell grid (r2's distance-keyed noise drew
  contour rings), width 3-7 cells varying along the foot, contact shade
  0.1, shade floor 0.36 + 0.64, value cap 1.7x. All three reviewers rated
  round 2 best and round 3 builds on it.

Diffs: `mock-view-round3.diff`, `mock-levelgen-round3.diff` (env
`MK_ERODE=0.04 MK_FOOT=1`). Not for landing as they are: the apron's scan
is far too dear for the 1070.

Still wanted (reviewers' consensus, for the real build):
1. Scree as a generator field: route each rock cell's drop downhill, fans
   2 + 0.5 sqrt(upstream cells) (max 8) below chute mouths, ~0 on ridge
   ends; plants thin on scree (d5's canopy is greyed by the shader today).
   The view reads it as one byte a cell.
2. Light land + rock from one height so lit slopes carry across the edge;
   spread the brightness step over 4-5 cells.
3. Gully notches: cut the outline back where the top 15% of the rock's
   flow leaves it, within 2 cells; dry channels start at the fans.
4. Contact-hardening cast shadow (sharp at the foot, 2-3 cells soft far out),
   shadows floored at ~35-40% of lit ground.
5. The pill-shaped slabs in slime pools (jungle, core) are untouched and
   still look stuck on.

## Built (12-12, Scott 15:43Z: "Why haven't we built ... the things the reviewers want")

On by default; `old_rock`'s "no foot" choice (`bare_rock`) plays the 12-11
rock. Generator (`levelgen`): the valleys (`ERODE_K` 0.04 x 14 on
`rock_drain`, the rock's cells only), the land apron, the rock eased up from
its edge, then `foot`: notches where the top 15% of the rock's water leaves
it (only into rock 6+ coarse cells thick, so never through a rim) and
`Map::scree`, a load per edge cell by its rise and water spread down the
land (fans below gullies), plus no trees on scree over half. Not in the
caves. View: `scree_at`/`scree_over` read open ground's byte 1 (one lookup
per pixel against the mock's ~120), the soil's own detail fading under it;
the rest of round 3's view as mocked.

Numbers (cloud, seed 3, `generate`): +0.1 to +0.5 s a planet, core world
13.25 -> 13.77 s; notches take 3-5% of the rock cells. Every mix of the rock
choices still passes `check` (crystals, nests, ways in); the 12-04 choices
still build the 12-04 planets bit for bit; movement and cave tests pass.
Frame cost: not timed (the owner paused PC jobs 12-12 06:28Z); estimate
0.1-0.3 ms at 4K for the scree, view changes as the mock's +0.2-0.4 ms.

Stills `built-*.jpg` (same spots, today's are `today-*.jpg`); pans
`built-pan-*.mp4` (top today, bottom built).

## Built, part two (12-12): one light, the contact shadow, soft rock

The reviewers' last three items, on by default (view only, no switch: a
look change the lane can reverse).

- **One light across land and rock.** Rock's top takes the planet's light
  colour as the ground does (`shaded`'s grade: the sun's where lit, the
  sky's in shade), at 60% (`TER_GRADE`; at full the core world's rock went
  its soil's magenta and the highlands' a cold blue). Its slope lift
  (`MK_EXAG`) and cap ease in over its first 4 cells from the ground's, and
  its value eases from the ground's at the foot (35% at the edge), so a lit
  slope carries across the outline and the value changes over cells.
- **The contact shadow.** `sky_ray`'s soft edge is `rise x (0.5 + 0.2 d)`
  cells at `d` cells out (`SKY_PEN`): sharp at the foot, about 3 cells soft
  13 cells out. It was a fixed 1.2 of height, a 3.4-cell blur under the
  meadow's sun and 10 under the barrens', so the shadow came away from the
  foot. Plus a contact shade on every side (`TER_CONTACT` 0.22, by the
  terrain field's own fall-off, about a cell wide), not under walls.
- **The pill slabs were the planet's own soft rock** (a nest's ring arcs,
  hedges and gates: map walls), drawn as a freshly laid wall: level,
  beveled, an offset drop shadow, one grey. `draw::wall_dirs` now marks a
  wall cell no standing wall holds as `SOFT_ROCK` (level nibble 15), and the
  view draws it as rock: rock's stone and tint, a heap of boulders
  (`boulders`, `SOFT_BOULDER` 1.5, stones about 2 cells across;
  `SOFT_STONE` 0.8 read as crumpled foil), a lumpy outline (`SOFT_LUMP`
  0.6), no bevel or offset shadow, rock's foot. Still darkens as it is worn.
  Tried: a dome from the distance in (the field's distance runs off within
  a cell and a half, so it drew a rim). The capsule shape stays where the
  slime's pool rings it: the slime's hole is the walls' cells.

Stills `lit-*.jpg` (same spots as `built-*.jpg`), `lit-d5-ring-z12.jpg` and
`lit-d8-ring-z12.jpg` the soft rock in the slime's pools at zoom 12,
`lit-compare.jpg` before (left) and after. Frame cost: not timed (PC jobs
paused); the grade and contact shade are a few multiplies a terrain pixel,
the boulders three value-noise pairs on soft rock only, `sky_ray` one more
multiply a sample.
