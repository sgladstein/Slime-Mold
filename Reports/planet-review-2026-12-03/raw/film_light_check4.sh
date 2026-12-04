#!/bin/bash
# The light rewritten (compare with light_check4_cmp.py) (sky in mcell.w, worked out by the whole workgroup)
# against the 675b0d3 after side: the same games, so near-identical pictures.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
unset LARDER_VIEW_WGSL
S=/tmp/claude-0/pg/light/check4
mkdir -p $S
for j in "2 6" "9 6" "12 6" "1 12"; do echo $j; done | xargs -P 4 -L1 sh -c './target/release/larder-world look='$S'/after-s$0-z$1 run=11:$0 mode=squads hand=idle at=12 centre=squad,$1 > '$S'/after-s$0-z$1.log 2>&1; echo done $0 $1'
echo ALL-DONE
