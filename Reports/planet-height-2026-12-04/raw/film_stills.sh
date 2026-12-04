#!/bin/bash
# Before (main at cddaf9a, built in a worktree) and after (this branch),
# the same game each side: each planet whole-ish at zoom 2 from its middle,
# and close views at zoom 6 and 12. Lines: TAG DEPTH X Y ZOOM
# (map=planet:DEPTH:1, idle squad, at=2).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/h
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
P='p1-z2 1 200 124 2
p2-z2 2 228 144 2
p3-z2 3 256 160 2
p4-z2 4 304 188 2
p5-z2 5 364 228 2
p6-z2 6 428 268 2
p7-z2 7 512 320 2
p8-z2 8 628 392 2
p4-river-z6 4 333 188 6
p6-rock-z6 6 120 300 6
p6-rock-z12 6 90 285 12
p1-stream-z6 1 187 92 6
p2-land-z6 2 120 120 6
p5-z6 5 341 124 6'
for side in ${SIDES:-before after}; do
  OUT=$S/st-$side; mkdir -p $OUT
  BIN=./target/release/larder-world; [ $side = before ] && BIN=$BEFORE
  echo "$P" | xargs -P 6 -L1 sh -c "$BIN"' look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
