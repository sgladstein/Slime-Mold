#!/bin/bash
# Clips, before and after: 20 to 26 s every 0.25 s, the camera on the squad
# (`centre=squad,ZOOM`). Lines: SIDE TAG DEPTH ZOOM HAND.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=${S:-/tmp/claude-0/pg/t/f/clips}; mkdir -p $S
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
AT=$(python3 -c "print(','.join(str(20+i*0.25) for i in range(25)))")
P=${P:-'before core-z6 8 6 greedy
after core-z6 8 6 greedy
before highlands-z6 6 6 greedy
after highlands-z6 6 6 greedy
before core-z12 8 12 greedy
after core-z12 8 12 greedy'}
echo "$P" | xargs -P ${JOBS:-4} -L1 sh -c 'BIN=./target/release/larder-world; [ "$0" = before ] && BIN='$BEFORE'; $BIN look='$S'/$0-$1 map=planet:$2:1 mode=squads hand=$4 at='$AT' centre=squad,$3 > '$S'/$0-$1.log 2>&1; echo done $0 $1 $?'
