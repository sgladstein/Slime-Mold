#!/bin/bash
# Motion, before and after (film_stills.sh's sides): planet 1's grove set
# alight by a Torch at 1 s (zoom 12, 2 to 26 s every second: it burns to
# charred snags), and the jungle's canopy by the slime's edge (zoom 12, 2
# to 8 s every quarter second).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=${S:-/tmp/claude-0/trees/film}
BEFORE=${BEFORE:-/tmp/claude-0/trees/before.wgsl}
OUT=$S/clips; mkdir -p $OUT
A1=$(python3 -c "print(','.join(str(2+i) for i in range(25)))")
A2=$(python3 -c "print(','.join(str(2+0.25*i) for i in range(25)))")
for v in before after; do echo "$v burn-z12 1 352 34 12 $A1 boom=1,343,30,torch"; echo "$v jungle-z12 5 560 150 12 $A2"; done | xargs -P 4 -L1 sh -c 'if [ "$0" = before ]; then export LARDER_VIEW_WGSL='$BEFORE'; fi; ./target/release/larder-world look='$OUT'/$0-$1 map=planet:$2:1 mode=squads hand=idle at=$6 centre=$3,$4,$5 $7 > '$OUT'/$0-$1.log 2>&1; echo done $0 $1 $?'
