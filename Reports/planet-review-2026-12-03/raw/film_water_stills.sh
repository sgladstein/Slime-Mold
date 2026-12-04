#!/bin/bash
# The water built (depth from the shore, the sky's swells and ripples)
# before and after, the same game each side, at=2, idle squad: the valley's
# river, a meadow stream, the fen's and the jungle's pools, zoom 6 and 12.
# Before: the binary built from the light's head (651fb10); after: the
# water branch's view.wgsl through LARDER_VIEW_WGSL.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/water
for v in before after; do sed "s/^/$v /" $S/points.txt; done | xargs -P 4 -L1 sh -c 'if [ "$0" = after ]; then export LARDER_VIEW_WGSL='$S'/after.wgsl; fi; ./target/release/larder-world look='$S'/$0-$1 map=planet:$2:1 mode=squads hand=idle at=2 centre=$3,$4,$5 > '$S'/$0-$1.log 2>&1; echo done $0 $1 $?'
