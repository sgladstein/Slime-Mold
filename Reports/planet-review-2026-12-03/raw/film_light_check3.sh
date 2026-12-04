#!/bin/bash
# The cheaper shadow ray and sky read against the last after side: the same
# games, so the pictures should match to the pixel or near it.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
export LARDER_VIEW_WGSL=/tmp/claude-0/pg/after3.wgsl
S=/tmp/claude-0/pg/light/check3
mkdir -p $S
for j in "2 6" "9 6" "12 6" "1 12"; do echo $j; done | xargs -P 4 -L1 sh -c './target/release/larder-world look='$S'/after-s$0-z$1 run=11:$0 mode=squads hand=idle at=12 centre=squad,$1 > '$S'/after-s$0-z$1.log 2>&1; echo done $0 $1'
echo ALL-DONE
