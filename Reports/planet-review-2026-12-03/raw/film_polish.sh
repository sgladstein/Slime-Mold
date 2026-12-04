#!/bin/bash
# The polish mock-ups (water, rock, trees and boulders, 12-04): the same
# place and game each side, today's shader then the mock
# (`planet-polish-mock-view.patch` applied to a copy of view.wgsl, through
# LARDER_VIEW_WGSL). Lines: TAG DEPTH X Y ZOOM (map=planet:DEPTH:1, at=2).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
MOCK=${MOCK:-/tmp/claude-0/pg/looks/mock/all.wgsl}
P='d4-river-z6 4 333 188 6
d4-river-z12 4 333 188 12
d1-stream-z6 1 187 92 6
d1-rock-z12 1 111 124 12
d3-pool-z6 3 385 60 6
d5-pool-z6 5 341 124 6
d2-land-z6 2 120 120 6
d6-rock-z6 6 120 300 6'
for side in now mock; do
  OUT=/tmp/claude-0/pg/looks/$side; mkdir -p $OUT
  if [ $side = mock ]; then export LARDER_VIEW_WGSL=$MOCK; else unset LARDER_VIEW_WGSL; fi
  echo "$P" | xargs -P 4 -L1 sh -c './target/release/larder-world look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
