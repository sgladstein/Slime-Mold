#!/bin/bash
# Before (main at 61354a6, built in a worktree) and after (this branch),
# the same game each side, 2 s in. Lines: TAG DEPTH X Y ZOOM (fine cells;
# map=planet:DEPTH:1, idle squad). The spots are where the faces are
# thickest. SIDES=after re-films one side.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=/tmp/claude-0/pg/f
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
P='p2-z3 2 220 220 3
p2-z6 2 220 220 6
p2-z12 2 225 215 12
p6-z3 6 220 400 3
p6-z6 6 220 400 6
p8-z3 8 1120 160 3
p8-z6 8 1120 160 6
p8-z12 8 1120 160 12
p1-z6 1 100 60 6
p4-z6 4 100 60 6
p5-z6 5 180 280 6'
for side in ${SIDES:-before after}; do
  OUT=$S/st-$side; mkdir -p $OUT
  BIN=./target/release/larder-world; [ $side = before ] && BIN=$BEFORE
  echo "$P" | xargs -P 4 -L1 sh -c "$BIN"' look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
