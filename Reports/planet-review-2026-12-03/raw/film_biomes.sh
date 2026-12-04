#!/bin/bash
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/biomes
mkdir -p $OUT
for d in 1 2 3 4 5 6 7; do for s in 1 2 3 4; do echo "$d $s"; done; done | xargs -P 3 -L1 sh -c './target/release/larder-world look='$OUT'/d$0s$1 map=planet:$0:$1 mode=squads hand=idle at=1 > '$OUT'/d$0s$1.log 2>&1; echo done $0 $1'
echo ALL-DONE
