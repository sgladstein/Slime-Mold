#!/bin/bash
# The cliffs-and-water page's stills (12-05), as run. `before` is main
# (bc1f04b62, what the owner plays), `after` this branch (its last commit). SPOTS lines: tag
# planet seed x y zoom, x and y in world units (map cells / 2). Seeds 6 and
# 7, used in no tuning. The rule, chosen before looking: the map's centre
# at zoom 3; at zoom 6 the cliff face nearest the map's centre on the new
# map, and the rock on main nearest the centre with water both sides of it
# (a wall in water).
OUT=$1; mkdir -p $OUT
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
SPOTS='s6p1-z3 1 6 200 124 3
s6p2-z3 2 6 228 144 3
s6p4-z3 4 6 304 188 3
s6p5-z3 5 6 364 228 3
s6p6-z3 6 6 428 268 3
s6p8-z3 8 6 628 392 3
s7p6-z3 6 7 428 268 3
s7p8-z3 8 7 628 392 3
s6p4-cliff-z6 4 6 460 250 6
s6p6-cliff-z6 6 6 476 173 6
s6p8-cliff-z6 8 6 518 437 6
s7p6-cliff-z6 6 7 362 274 6
s6p5-water-z6 5 6 350 217 6
s1p5-water-z6 5 1 373 202 6
s7p8-water-z6 8 7 545 338 6'
echo "$SPOTS" | while read t d s x y z; do for side in before after; do echo "$side $t $d $s $x $y $z"; done; done | xargs -P 4 -L1 sh -c 'B=/tmp/claude-0/pg/bin/main_now; [ $0 = after ] && B=/tmp/claude-0/pg/bin/after_final; $B look='$OUT'/$0-$1 map=planet:$2:$3 mode=squads hand=idle at=2 centre=$4,$5,$6 > '$OUT'/$0-$1.log 2>&1'
