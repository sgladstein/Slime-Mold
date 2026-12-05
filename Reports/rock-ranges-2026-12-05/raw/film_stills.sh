#!/bin/bash
# stills2.sh OUT : before (cliffs PR head) and after (new outlines, RANGES_P, ridge relief)
OUT=$1; mkdir -p $OUT
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
export RP=${RP:-0.45,0.6,3.6,0.8,0.5,1.8,1.9,0.75,6,4.5}
echo "$SPOTS" | while read t d x y z; do for side in ${SIDES:-before after}; do echo "$side $t $d $x $y $z"; done; done | xargs -P 4 -L1 sh -c 'if [ $0 = after ]; then AFTER=$AFTER RANGES_P=$RP CRAG_STYLE=1 ${AFTER:-/tmp/claude-0/pg/bin/after} look='$OUT'/$0-$1 map=planet:$2:1 mode=squads hand=idle at=2 centre=$3,$4,$5 > '$OUT'/$0-$1.log 2>&1; else /tmp/claude-0/pg/bin/before look='$OUT'/$0-$1 map=planet:$2:1 mode=squads hand=idle at=2 centre=$3,$4,$5 > '$OUT'/$0-$1.log 2>&1; fi'
