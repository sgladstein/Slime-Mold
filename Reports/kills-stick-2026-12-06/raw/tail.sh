#!/bin/bash
# usage: tail.sh MAP ARM   MAP: scott|r2  ARM: main|stick|pace1
S=${OUT:-.}  # where the films and traces go
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
# run from the repo root after a release build
map=$1; arm=$2
case $map in
  scott) m="run=1796536038:1 seed=11889414549443404549 try=rock_shape:bands" ;;
  r2) m="run=1796400273:1" ;;
esac
extra=""
[ "$arm" = main ] && extra="set=kills_stick=0"
[ "$arm" = pace1 ] && extra="set=ceiling_pace=0.01"
at=$(seq -s, 30 10 450)
mkdir -p $S/look-$map-$arm; env LARDER_CULL=150:0.9 ./target/release/larder-world look=$S/look-$map-$arm $m mode=squads hand=greedy $extra at=$at > $S/$map-$arm.out 2>&1
echo done $map $arm
