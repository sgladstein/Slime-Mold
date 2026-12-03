#!/bin/bash
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/shapes
mkdir -p $OUT
run() { name=$1; shift; ./target/release/larder-world look=$OUT/$name "$@" mode=squads hand=idle > $OUT/$name.log 2>&1; echo done $name; }
PLANET_MOCK=island run island-p1s3 map=planet:1:3 at=1 &
PLANET_MOCK=crater run crater-p2s2 map=planet:2:2 at=1 &
wait
PLANET_MOCK=canyon run canyon-p4s1 map=planet:4:1 at=1 &
PLANET_MOCK=crater run crater-p1s4 map=planet:1:4 at=1 &
wait
echo ALL-DONE
