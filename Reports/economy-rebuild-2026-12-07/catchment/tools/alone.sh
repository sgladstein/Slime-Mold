#!/bin/bash
# alone.sh NAME RUN SECS KEYS... : still squad, nothing bites, per-second line
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json LARDER_SECS=1
name=$1; run=$2; secs=$3; shift 3
cd REPO
target/release/larder-world look=/tmp/alone_$name run=$run mode=squads hand=still set=drain=0 set=wipe_ends=0 at=$secs "$@" > OUT/alone/$name.out 2>&1 < /dev/null
echo "$name exit $?" >> OUT/alone/done.txt
