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
