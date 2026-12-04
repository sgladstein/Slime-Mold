#!/bin/bash
# Motion. Before and after (film_stills.sh's sides): planet 1's grove set
# alight by a Torch round at 1 s (zoom 12, 2 to 26 s every second: it
# burns to charred snags). After only: a squad of 24 sent through the
# jungle's canopy on one move (`hand=go@`), at zoom 12 and 6, 2 to 14 s
# every quarter second (real time at 4 frames a second).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=${S:-/tmp/claude-0/trees/film}
BEFORE=${BEFORE:-/tmp/claude-0/trees/before.wgsl}
OUT=$S/clips; mkdir -p $OUT
A1=$(python3 -c "print(','.join(str(2+i) for i in range(25)))")
A2=$(python3 -c "print(','.join(str(2+0.25*i) for i in range(49)))")
{
  for v in before after; do echo "$v burn-z12 1 290 170 12 $A1 hand=idle boom=1,266,149,torch"; done
  echo "after walk-z12 5 100 112 12 $A2 hand=go@150,90,24 bank=20000"
  echo "after walk-z6 5 100 110 6 $A2 hand=go@150,90,24 bank=20000"
} | xargs -P 4 -L1 sh -c 'if [ "$0" = before ]; then export LARDER_VIEW_WGSL='$BEFORE'; fi; ./target/release/larder-world look='$OUT'/$0-$1 map=planet:$2:1 mode=squads at=$6 centre=$3,$4,$5 $7 $8 $9 > '$OUT'/$0-$1.log 2>&1; echo done $0 $1 $?'
