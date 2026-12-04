#!/bin/bash
# usage: ramp.sh SCEN ARM IDX   (ARM today|ramp; IDX the crystal, -1 the most covered at T, -2 the next)
# s1: the full slime, cleared from 0:40; s2: culled to 5% at 1:40, cleared from 1:52. 30 s each, then 150 s watched.
S=${S:-/tmp/smell-return}; mkdir -p $S/runs
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
cd "$(git rev-parse --show-toplevel)"
scen=$1; arm=$2; idx=$3
extra=""
[ "$arm" = today ] && extra="set=far_quiet=0 set=far_ramp=0"
case $scen in
  s1) env LARDER_CLEAR=40:$idx:30 ./target/release/larder-world look=$S/runs/p-$scen-$arm-$idx run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 $extra at=900 > $S/runs/p-$scen-$arm-$idx.log 2>&1 ;;
  s2) env LARDER_CULL=100:0.95 LARDER_CLEAR=112:$idx:30 ./target/release/larder-world look=$S/runs/p-$scen-$arm-$idx run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 $extra at=900 > $S/runs/p-$scen-$arm-$idx.log 2>&1 ;;
esac
echo done $scen $arm $idx
