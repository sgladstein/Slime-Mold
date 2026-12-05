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
