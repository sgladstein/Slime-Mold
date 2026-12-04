#!/bin/bash
# Stills for the trees page (2026-12-04 pm): each look through
# LARDER_VIEW_WGSL (raw/mock_looks.py writes a.wgsl, b.wgsl, c.wgsl from
# view.wgsl as it was on main at 59de914), the same camera each look.
# "today" ran on main's binary, the rest on this branch's placement.
# Lines: TAG DEPTH X Y ZOOM (map=planet:DEPTH:1, idle, at=2).
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
T=${T:-/tmp/claude-0/t2}; BIN=${BIN:-./target/release/larder-world}
P='valley-z6 4 530 140 6
valley-z12 4 530 140 12
jungle-z6 5 630 220 6
jungle-z12 5 630 220 12
meadow-z6 1 290 170 6
fen-z6 3 60 240 6
high-z6 6 790 110 6'
for v in ${LOOKS:-place a b c}; do
  S=$T/$v; mkdir -p $S
  if [ $v = place ] || [ $v = today ]; then unset LARDER_VIEW_WGSL; else export LARDER_VIEW_WGSL=$T/wgsl/$v.wgsl; fi
  echo "$P" | xargs -P 4 -L1 sh -c "$BIN"' look='$S'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$S'/$0.log 2>&1'
done
