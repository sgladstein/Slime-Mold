#!/bin/bash
# Motion, before and after, the same game each side (film_stills.sh's
# sides): the valley's terraces by the slime at zoom 6, a highland ridge at
# zoom 12 and the meadow's streams at zoom 6, the squad on the greedy hand
# so it walks the land, 20 to 26 s every quarter second.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/h
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
OUT=$S/clips; mkdir -p $OUT
AT=$(python3 -c "print(','.join(str(20+0.25*i) for i in range(25)))")
for job in "valley-z6 4 333 188 6 idle" "ridge-z12 6 90 285 12 idle" "meadow-z6 1 187 92 6 greedy" "valley-z12 4 300 170 12 idle"; do for v in before after; do echo "$v $job"; done; done | xargs -P 8 -L1 sh -c 'BIN=./target/release/larder-world; [ "$0" = before ] && BIN='$BEFORE'; $BIN look='$OUT'/$0-$1 map=planet:$2:1 mode=squads hand=$6 at='$AT' centre=$3,$4,$5 > '$OUT'/$0-$1.log 2>&1; echo done $0 $1 $?'
