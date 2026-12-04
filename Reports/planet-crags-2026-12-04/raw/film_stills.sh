#!/bin/bash
# Before (main at 59de914, built in a worktree) and after (this branch),
# the same game each side, 2 s in. Lines: TAG DEPTH X Y ZOOM
# (map=planet:DEPTH:1, idle squad). SIDES=after re-films one side.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/c
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
P='p1-z3 1 200 124 3
p2-z6 2 315 150 6
p3-z3 3 256 160 3
p4-z6 4 333 188 6
p5-z6 5 341 124 6
p6-z3 6 428 268 3
p6-rock-z6 6 120 300 6
p6-rock-z12 6 90 285 12
p7-z6 7 512 320 6
p8-z3 8 628 392 3
p8-z6 8 748 320 6
p8-z12 8 740 330 12'
for side in ${SIDES:-before after}; do
  OUT=$S/st-$side; mkdir -p $OUT
  BIN=./target/release/larder-world; [ $side = before ] && BIN=$BEFORE
  echo "$P" | xargs -P 6 -L1 sh -c "$BIN"' look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
