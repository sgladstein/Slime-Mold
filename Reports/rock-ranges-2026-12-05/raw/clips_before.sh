#!/bin/bash
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/r2/clips
AT=$(python3 -c "print(','.join(str(20+i*0.25) for i in range(25)))")
while pgrep -f "pg/bin/before look=/tmp/claude-0/pg/r2/clips/before-h6-z6" >/dev/null || pgrep -f "pg/bin/before look=/tmp/claude-0/pg/r2/clips/before-c8-z6" >/dev/null; do sleep 5; done
printf 'h6-z12 6 12\nc8-z12 8 12\n' | xargs -P 2 -L1 sh -c 'nice /tmp/claude-0/pg/bin/before look='$S'/before-$0 map=planet:$1:1 mode=squads hand=greedy at='$AT' centre=squad,$2 > '$S'/before-$0.log 2>&1; echo done $0 $?'
