#!/bin/bash
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/r2/clips
AT=$(python3 -c "print(','.join(str(20+i*0.25) for i in range(25)))")
export RANGES_P=0.45,0.6,3.6,0.8,0.5,1.8,1.9,0.75,6,4.5 CRAG_STYLE=1
rm -rf $S/after-*
printf 'h6-z6 6 6\nc8-z6 8 6\nh6-z12 6 12\nc8-z12 8 12\n' | xargs -P 4 -L1 sh -c '/tmp/claude-0/pg/bin/after3 look='$S'/after-$0 map=planet:$1:1 mode=squads hand=greedy at='$AT' centre=squad,$2 > '$S'/after-$0.log 2>&1; echo done $0 $?'
