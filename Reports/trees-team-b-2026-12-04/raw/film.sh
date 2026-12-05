#!/bin/bash
# Team B stills: TAG DEPTH X Y ZOOM, on main's binary (today) and this branch's (eco).
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
cd /home/claude/Slime-Mold
P='meadow-z3 1 220 140 3
meadow-z6 1 280 165 6
meadow-z12 1 280 165 12
barrens-z3 2 228 144 3
fen-z3 3 300 150 3
fen-z6 3 341 80 6
fen-z12 3 341 80 12
valley-z3 4 378 189 3
valley-z6 4 385 195 6
valley-z12 4 385 195 12
jungle-z3 5 194 259 3
jungle-z6 5 194 259 6
jungle-z12 5 194 259 12
high-z3 6 418 314 3
high-z6 6 418 314 6'
for v in ${LOOKS:-eco today}; do
  S=/tmp/tb/film/$v; mkdir -p $S
  unset LARDER_VIEW_WGSL
  if [ $v = today ]; then BIN=/tmp/tb/main-lw; else BIN=./target/release/larder-world; fi
  if [ $v = ecoC ]; then export LARDER_VIEW_WGSL=/tmp/tb/wgsl/c.wgsl; fi
  if [ $v = todayC ]; then BIN=/tmp/tb/main-lw; export LARDER_VIEW_WGSL=/tmp/tb/wgsl/c.wgsl; fi
  echo "$P" | xargs -P 4 -L1 sh -c "$BIN"' look='$S'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$S'/$0.log 2>&1'
done
echo FILM DONE
