# Trees contest, team C: crowns lit like an aerial photo (2026-12-04)

Scott 12-04 23:05Z asked for three competing threads making the most
realistic trees and plants, reviewing each other. Team C took rendering:
where trees stand is today's world gen; only `view.wgsl` changes.

Page: https://claude.ai/artifact/EqP9DNmfKh4WEFgFUdCa97 (source `page/`,
films `raw/film.sh` with the cameras in `raw/cams.txt`, pans `raw/pan.sh`).
Branch `claude/project-thread-lvh3es`; not merged until Scott picks.

What changed (tree_one, crowns, leaf_cells): whole-crown dome slope joined
to each clump's; clumps shading clumps (sun ray against each clump's
ellipsoid); leaf clusters (jittered cells, holes between, edge in whole
clusters, a finer set on top) from ~4 px a cluster; warm sun and cool sky;
light through thin rims; shadow edges broken by the clusters; one broadleaf
in 12 paler/yellower, one in 20 redder. Jungle floor: two lobe sets, leaf
clusters, neighbours' shade (fall 0.3), patchy per-crown greens, jitter 0.8.

Rejected: a dark seam round every cluster (turtle shell); clusters on palm
fronds (cauliflower).

Cost: not yet timed on the 1070; estimate a few tenths of a ms at 4K.

## Round 2 (12-05): the ground layer

Scott 12-05 01:52Z found the first rounds of A and C too subtle in stills and
liked B's placement. Team C's share of the plainly visible ecosystem, commit
23e96200 (view.wgsl only): wildflower drifts by planet (`flowers_at`), a
forest floor where crowns crowd (`wood_floor`, from `TreePx::fl`), reeds with
cattails on meadow, valley and jungle shores. Later, dry-ground flower colours (dcb42c5e) and jungle herbs in patches
(0c00cd3b, team A's review). The page's top section (`page/r2-*.jpg`) is
today vs the joint A+B+C branch (7f8b8151 plus 0c00cd3b) side by side,
with 2x crops, filmed with `raw/film.sh` and the cameras in `raw/cams2.txt`.

Rejected: a pastel wash of each drift's mean colour (read as paint); round
bright flower discs (fireflies on dark fen ground); a litter ring round each
lone tree (dirt donuts).
