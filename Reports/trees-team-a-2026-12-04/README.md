# Trees contest, team A (2026-12-04 / 05)

Page: https://claude.ai/artifact/JUxWnpST6q5bPh8VBZksU7 (source `page/`, open `index.html`).

The owner (12-04 23:05Z) set three threads competing on the most realistic
trees and plants, reviewing each other. Team A worked from the land: in
round 1 the woods leaned to the damp and every wood got a mantle of bushes
(world gen, `levelgen/ecology.rs` understory), with leafy bush drawing
(`view.wgsl` shape 5). The three teams then stacked: team B's placement,
team A's understory, team C's crown light, on branch
`claude/project-thread-hy26hm`.

Round 2 (12-05, after the owner's 01:52Z "all I can really tell is a slight
change in lighting"): grass coloured by the plants' moisture (green by water,
straw on dry rises; not the fen), a few broadleaf and birch crowns turned gold
or copper on dry ground, reed beds up to 20 (valley, meadow) or 34 (fen) map
cells from the water, scrub clumps on the driest rises; merged with team B's
fuller woods and bush mantle and team C's wildflowers, forest floor and
cattails. The page shows today and the stack side by side at zoom 6 and 12.

Notes: reeds off wet ground wither to the sim's dry share (0.3) over minutes
(`plants.rs`, unchanged). Software GPU only; not timed on the 1070.

## Cost on the 1070 (12-05, after the merge, #1207)

`eco-cost.ps1` (copy in the project folder `trees-timing/`; Scott's PC,
4K, world detail Auto, view passes timed alone, median of 120 frames, two
rounds; before = bc9f9167, eco = 5ea9b116, eco-notrees = eco with
`tree_site()` 0). View total, ms, rounds 1 / 2:

| View | before | eco | eco, no trees |
|---|---|---|---|
| valley z6 | 16.36 / 16.43 | 23.28 / 23.59 | 16.40 / 16.62 |
| meadow z6 | 9.61 / 12.74 | 12.11 / 12.24 | 12.47 / 12.66 |
| fen z6 | 12.39 / 12.61 | 16.05 / 16.31 | 12.22 / 12.43 |
| highlands z6 | 17.03 / 17.19 | 19.00 / 19.36 | 15.54 / 15.83 |
| jungle z6 | 19.12 / 19.35 | 21.97 / 22.18 | 15.61 / 15.79 |
| valley z12 | 11.16 / 11.32 | 16.17 / 16.39 | 11.08 / 11.24 |

All of the rise is in the base pass and all of it is the trees (eco with no
trees is today's cost or under): +7.0 ms on the valley at zoom 6, +5.1 at
zoom 12, +3.7 fen, +2.9 jungle, +2.1 highlands, meadow even (its first
"before" round, 9.6, looks off). Engine and tools' pinned run (detail 50,
D:-side) supersedes these.

First cut (12-05): `tree_px` skipped `tree_one` for a tree whose crown and
shadow can't reach the pixel (crown 1.4 r, shadow within 1.35 r of the line
0.85 r down the sun) and sums only its forest floor there, where the old
test let through the whole 2.2 r circle. Same picture on lavapipe (the only
differing pixels were the HUD's banner). Untimed.

## Brush fire look (12-05)

The owner, 12-05 06:26Z: "burning undergrowth or small plants is very
fake" (the grass blades only turned orange). `view.wgsl` now draws a
ragged flame front leaned by `FIRE_WIND`, burnt stalks with glowing tips,
ember cracks and sparks in the hot char, and grey ash streaks on the burnt
ground. Stills, today above and new below, river valley (planet 4), two
bombs at 2 s, 20 s and 40 s in, zoom 6 and 12: `fire/`. Filmed on lavapipe
with `LARDER_VIEW_WGSL`; the sim's heat, fresh and char fields are unchanged.
