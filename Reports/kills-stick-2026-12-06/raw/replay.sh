#!/bin/bash
# Replays the owner's 12-06 planet 1 game from its play log on the software
# GPU, one arm: main (kills_stick=0, the births before 12-06), stick (the
# default), or stick at another pace (pace1 = ceiling_pace 0.01).
# Usage: replay.sh LOG ARM OUT  (from the repo root, after a release build)
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
log=$1; arm=$2; out=$3
extra=""
[ "$arm" = main ] && extra="set=kills_stick=0"
[ "$arm" = pace1 ] && extra="set=ceiling_pace=0.01"
env LARDER_REPLAY=$log ./target/release/larder-world run=1796536038:1 seed=11889414549443404549 mode=squads try=steer_face:fixed try=rock_shape:bands $extra > $out 2>&1
