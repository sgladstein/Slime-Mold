#!/bin/bash
# $1 depth, $2 seed, $3 tag prefix, $4 extra keys
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
B=/home/claude/Slime-Mold/target/release/larder-world
d=$1; s=$2; p=$3; k=$4
run(){ tag=$1; c=$2; ( if [ -n "$c" ]; then export LARDER_CULL=300:$c; fi; $B look=/tmp/claude-0/rg/l-$tag run=$s:$d mode=squads hand=idle set=wipe_ends=0 at=900 $k > $tag.txt 2>&1; echo "exit $?" >> $tag.txt ) & }
run $p-c0 ""; run $p-c10 0.1; run $p-c25 0.25; run $p-c50 0.5; wait
run $p-c75 0.75; wait
