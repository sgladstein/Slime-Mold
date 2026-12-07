#!/bin/bash
# today's main + lab keys (all off); necks.sh's games with set=wipe_ends=0 so a wiped squad doesn't stop the count
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
F=/home/claude/work/necks/out; mkdir -p $F
B=/home/claude/Slime-Mold/target/release/larder-world
for p in 1 2 3 4 5 6 7 8; do for h in idle squadwork; do echo "$p|$h"; done; done | xargs -P 3 -I{} bash -c '
  IFS="|" read -r p h <<< "{}"
  d='"$F"'/p$p-$h; mkdir -p $d
  '"$B"' look=$d run=1:$p hand=$h set=wipe_ends=0 necks=60,120,180,300 at=60,120,180,300 screen=960x600 > $d/log.txt 2>&1
  echo "p$p-$h exit $?"' > /home/claude/work/necks/progress.txt 2>&1
echo NECKS DONE >> /home/claude/work/necks/progress.txt
