# Mountain look review, round 3

You are reviewing stills from a top-down 2D game ("Plasmodia": a squad of soldiers fights a slime mould across planets). The camera looks straight down. Terrain is drawn by a fragment shader from fields made by the world generator: land height per map cell, a rock mask, the rock's own height (coarse, 1 sample per game cell), drainage. The orange glossy stuff is slime; blue hexagons are crystals; small dots/clusters are plants, trees and animals. Ignore those except where they touch the rock.

The owner's complaint (verbatim): "there is still a disconnect between the mountain and the ground. The mountains look like a separate thing placed on top or even floating a little instead of integrated into the ground."

Images (1600x790 JPEG, the same 9 spots each set; name = planet depth, spot, zoom; zoom 12 = closest, 3 = farthest):
- /tmp/review/today/<name>.jpg : the game as shipped today (this folder holds more spots; use the 9 names below)
- /tmp/review/r0/mock/<name>.jpg : round 0 mock (eroded valleys, relief light, ridged chutes, a talus fringe)
- /tmp/review/r1/mock/<name>.jpg : round 1 mock: on top of round 0, a raised land apron near the rock (world gen), no offset drop shadow under rock (the long cast shadow on the ground is traced from height and stays), contact darkening on the ground at the rock's foot, rock never darker than about half-bright (value floor), rock tinted 30% toward the planet's ground hue, calmer/coarser surface strokes.
- /tmp/review/r2/mock/<name>.jpg : round 2 mock (CURRENT): reviewers of round 1 said the value floor made dark planets' rock glow, the calmer strokes made rock putty with wood-grain bands, the bead fringe read as an ink line, and the ground's plates/cracks/ripples ran crisp to the edge. Round 2: round 0's downhill chutes back at ~60% contrast; value floor back to round 0; rock tint 40% toward the ground hue and rock albedo capped at 2x the ground's value; the bead fringe removed; a gravel-and-stones apron laid over the ground's own pattern for a few cells out from the rock (ragged outer edge, stones lit, under the slime not over it); a wider, gentler contact shade.
Names: d6-mid-z12 d2-peak-z12 d3-peak-z12 d6-mid-z6 d1-massif-z6 d5-massif-z6 d2-massif-z6 d8-massif-z6 d6-massif-z3
Planets: d1 meadow, d2 barrens, d3 fen, d5 jungle, d6 highlands, d8 core world.

You may crop/zoom with python3 + PIL into /tmp/review/crops-<yourrole>/ and Read the crops (Read shows images).

Deliver (under 450 words):
1. Verdict on round 2 vs round 1 vs today on the owner's complaint: better, worse, same, and where (name images).
2. Anything round 2 made WORSE that must be reverted or tuned (be specific: which change, which images).
3. The 4 most important remaining problems, ranked, each with a concrete fix that a programmer can build either in world generation (fields on the map grid: height, rock mask, a new per-cell weight such as scree/debris, erosion processes) or in the shader (colour, light, texture from those fields). Give numbers where you can (widths in game cells; zoom is pixels per game cell: at zoom 6 one cell is about 6 px, at zoom 12 about 12 px).
Do not edit any files outside your crops folder.
