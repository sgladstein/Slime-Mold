#!/bin/bash
# Clips, before and after: 20 to 26 s every 0.25 s. Lines: TAG DEPTH X Y ZOOM HAND.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/f/clips; mkdir -p $S
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
AT=$(python3 -c "print(','.join(str(20+i*0.25) for i in range(25)))")
P='before barrens-z6 2 220 220 6 greedy
after barrens-z6 2 220 220 6 greedy
before highlands-z6 6 220 400 6 greedy
after highlands-z6 6 220 400 6 greedy'
echo "$P" | xargs -P 4 -L1 sh -c 'BIN=./target/release/larder-world; [ "$0" = before ] && BIN='$BEFORE'; $BIN look='$S'/$0-$1 map=planet:$2:1 mode=squads hand=$6 at='$AT' centre=$3,$4,$5 > '$S'/$0-$1.log 2>&1; echo done $0 $1 $?'
