#!/bin/bash
# film2.sh NAME LOOK ZOOM AT [WGSL]
N=$1; L=$2; Z=$3; AT=$4; W=$5
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
[ -n "$W" ] && export LARDER_VIEW_WGSL=$W
B=/home/claude/Slime-Mold/target/release/larder-world
mkdir -p $N
$B look=$N run=1795106014:2 mode=squads hand=greedy set=boss_kind=1 set=boss_first=15 set=boss_first_sd=0 set=boss_every=30 follow=boss boss_look=$L centre=squad,$Z at=$AT > $N/log.txt 2>&1
