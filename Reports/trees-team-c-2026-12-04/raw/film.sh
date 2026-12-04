#!/bin/bash
# usage: film.sh OUTDIR [wgsl]  -- stills of the same cameras
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=$1; mkdir -p $OUT
if [ -n "$2" ]; then export LARDER_VIEW_WGSL=$2; else unset LARDER_VIEW_WGSL; fi
BIN=/home/claude/Slime-Mold/target/release/larder-world
P=${P:-'meadow-z6 1 268 146 6
meadow-z12 1 268 146 12
valley-z3 4 500 250 3
valley-z6 4 547 257 6
valley-z12 4 547 257 12
valleyb-z6 4 184 213 6
jungle-z6 5 137 230 6
jungle-z12 5 137 230 12
high-z6 6 707 302 6
high-z12 6 707 302 12'}
echo "$P" | xargs -P 4 -L1 sh -c "$BIN"' look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
for d in $OUT/*/; do n=$(basename $d); cp $d/*near.png $OUT/$n.png 2>/dev/null; done
