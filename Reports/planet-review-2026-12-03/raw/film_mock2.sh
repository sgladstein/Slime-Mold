#!/bin/bash
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/mockfilm2
mkdir -p $OUT
for s in 1 2 5 9 10 12; do for v in base mock; do echo "$s $v"; done; done | xargs -P 4 -L1 sh -c 'if [ "$1" = mock ]; then export LARDER_VIEW_WGSL=/tmp/claude-0/pg/mock/mock.wgsl; fi; ./target/release/larder-world look='$OUT'/$1-s$0 run=11:$0 mode=squads hand=idle at=12 centre=squad,4 > '$OUT'/$1-s$0.log 2>&1; echo done $0 $1'
echo ALL-DONE
