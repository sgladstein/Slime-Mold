#!/bin/bash
# The 12-05 dread clearing runs (software Vulkan), from the repo root:
#   arms.sh SCEN ARM IDX OUT   SCEN s1|s2, ARM dread|clock, IDX the crystal
# s1: planet 1 at 40 s, crystal IDX cleared 30 s; s2: 95% of the slime
# culled at 100 s, crystal IDX cleared from 112 s for 30 s. clock is the
# 12-04 ramp (dread off). Each prints `clear t=` lines a second.
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
scen=$1; arm=$2; idx=$3; o=$4
extra=""
[ "$arm" = clock ] && extra="set=dread_life=0"
case $scen in
  s1) env LARDER_CLEAR=40:$idx:30 ./target/release/larder-world look=$o run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 $extra at=900 ;;
  s2) env LARDER_CULL=100:0.95 LARDER_CLEAR=112:$idx:30 ./target/release/larder-world look=$o run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 $extra at=900 ;;
esac | grep -E "^clear (t=|pick)"
