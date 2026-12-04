#!/bin/bash
# Before and after stills of each biome's trees (the trees thread,
# 2026-12-04): the same game each side, main's view.wgsl (no trees drawn)
# against this branch's, through LARDER_VIEW_WGSL. Lines: TAG DEPTH X Y
# ZOOM (map=planet:DEPTH:1, idle, at=2); X Y a grove from the planet's
# `tree` lines (world cells, map cells / 2): each planet's densest grove
# (trees in a 160 x 120 map-cell window) 330 map cells or more from the
# slime's starts (nearer, the slime covered it by 2 s) and planet 1's loneliest tree,
# for the trees two and a half times bigger (sites of 20 map cells).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=${S:-/tmp/claude-0/trees/film}
BEFORE=${BEFORE:-/tmp/claude-0/trees/before.wgsl}
P='d1-meadow-z12 1 290 170 12
d1-meadow-z6 1 290 170 6
d1-lone-z24 1 111.75 34.25 24
d2-barrens-z12 2 60 190 12
d3-fen-z12 3 60 240 12
d4-valley-z12 4 530 140 12
d4-valley-z6 4 530 140 6
d5-jungle-z12 5 630 220 12
d5-jungle-z6 5 630 220 6
d6-highlands-z12 6 790 110 12
d6-highlands-z24 6 790 110 24
d7-caves-z12 7 450 290 12
d8-core-z12 8 520 710 12'
for side in before after; do
  OUT=$S/$side; mkdir -p $OUT
  if [ $side = before ]; then export LARDER_VIEW_WGSL=$BEFORE; else unset LARDER_VIEW_WGSL; fi
  echo "$P" | xargs -P 4 -L1 sh -c './target/release/larder-world look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
