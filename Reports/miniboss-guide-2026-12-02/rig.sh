#!/bin/bash
# rig.sh NAME KIND ZOOM AT  (env RUN, HAND, EXTRA, FOLLOW)
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
mkdir -p $1
/home/claude/Slime-Mold/target/release/larder-world look=$1 run=${RUN:-1795106014:4} mode=squads hand=${HAND:-greedy} set=boss_kind=$2 set=boss_first=${FIRST:-15} set=boss_first_sd=0 $EXTRA ${FOLLOW-follow=boss} centre=${CENTRE:-squad,$3} at=$4 > $1/log.txt 2>&1
