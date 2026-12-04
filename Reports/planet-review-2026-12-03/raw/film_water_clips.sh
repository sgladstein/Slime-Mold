#!/bin/bash
# Motion, before and after, the same game each side (film_water_stills.sh's
# sides): the valley's river by the slime at zoom 6 and 12, and the fen's
# pool at zoom 6, idle squad, 2 to 8 s every quarter second.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/water
OUT=$S/clips
mkdir -p $OUT
AT=$(python3 -c "print(','.join(str(2+0.25*i) for i in range(25)))")
for job in "river-z6 4 333 188 6" "river-z12 4 340 190 12" "fen-z6 3 385 60 6"; do for v in before after; do echo "$v $job"; done; done | xargs -P 4 -L1 sh -c 'if [ "$0" = after ]; then export LARDER_VIEW_WGSL='$S'/after.wgsl; fi; ./target/release/larder-world look='$OUT'/$0-$1 map=planet:$2:1 mode=squads hand=idle at='$AT' centre=$3,$4,$5 > '$OUT'/$0-$1.log 2>&1; echo done $0 $1 $?'
