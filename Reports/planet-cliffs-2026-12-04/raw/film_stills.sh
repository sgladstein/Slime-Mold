#!/bin/bash
# Before (main, built in a worktree) and after (this branch), the same game
# each side, 2 s in. Lines: TAG DEPTH X Y ZOOM (fine cells;
# map=planet:DEPTH:1, idle squad). Spots where the faces stand, chosen from
# the generator's map dumps. SIDES=after re-films one side.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=${S:-/tmp/claude-0/pg/t/f/fin}
BEFORE=${BEFORE:-/tmp/claude-0/pg/main-target/release/larder-world}
P='b2-z3 2 215 154 3
b2-z6 2 106 221 6
b2-z12 2 53 231 12
h6-z3 6 182 459 3
h6-z6 6 182 459 6
h6-z12 6 162 488 12
c8-z3 8 752 133 3
c8-z6 8 736 66 6
c8-z12 8 53 236 12
p1-z6 1 249 125 6
p4-z6 4 181 66 6
p5-z6 5 125 66 6'
for side in ${SIDES:-before after}; do
  OUT=$S/st-$side; mkdir -p $OUT
  BIN=./target/release/larder-world; [ $side = before ] && BIN=$BEFORE
  echo "$P" | xargs -P ${JOBS:-4} -L1 sh -c "$BIN"' look='$OUT'/$0 map=planet:$1:1 mode=squads hand=idle at=2 centre=$2,$3,$4 > '$OUT'/$0.log 2>&1'
done
