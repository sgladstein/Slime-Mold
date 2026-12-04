#!/bin/bash
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/run
mkdir -p $OUT
seq 1 12 | xargs -P 3 -I{} sh -c './target/release/larder-world look='$OUT'/s{} run=11:{} mode=squads hand=idle at=3 > '$OUT'/s{}.log 2>&1; echo done {}'
echo ALL-DONE
