#!/bin/bash
# Motion, before and after, the same game each side: the caves (step 10) and
# the barrens (step 2) with the idle squad, which shoots what comes near (a greedy squad dies in the caves by 9 s, before the landing card goes).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/light/clips
mkdir -p $OUT
AT=$(python3 -c "print(','.join(str(12+0.25*i) for i in range(25)))")
for job in "10 6" "10 12" "2 6"; do for v in before after; do echo "$job $v"; done; done | xargs -P 4 -L1 sh -c 'if [ "$2" = before ]; then export LARDER_VIEW_WGSL=/tmp/claude-0/pg/before.wgsl; fi; ./target/release/larder-world look='$OUT'/$2-s$0-z$1 run=11:$0 mode=squads hand=idle at='$AT' centre=squad,$1 > '$OUT'/$2-s$0-z$1.log 2>&1; echo done $0 $1 $2'
echo ALL-DONE
