#!/bin/bash
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
cd /home/claude/Slime-Mold
AT=$(seq -s, 6 1 22)
run(){ i=$1 z=$2; d=/tmp/claude-0/film/v$i-z$z; mkdir -p $d; LARDER_VIEW_WGSL=/tmp/claude-0/sp/view$i.wgsl ./target/release/larder-world look=$d run=1:2 mode=squads hand=greedy try=prey centre=squad,$z at=$AT > $d/log.txt 2>&1; }
for i in 2; do run $i 6 & run $i 12 & wait; done
echo ALLDONE > /tmp/claude-0/film/done
