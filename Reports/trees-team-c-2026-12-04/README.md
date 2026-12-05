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
