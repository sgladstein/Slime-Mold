#!/bin/bash
# The review page's stills and clips (12-05), as run. `before` is main at
# the cliffs (#1188), `after6` this branch's final code. SPOTS lines:
# tag planet seed x y zoom, x and y in world units (map cells / 2). The
# rule: the map's centre at zoom 3; the first nest at zoom 6; that nest's
# front door (150 map cells from it toward the landing) and the rock cell
# nearest the map's centre at zoom 12. Then `pairs.py` and `join.py`.
OUT=$1; mkdir -p $OUT
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
SPOTS='s2p1-z3 1 2 200 124 3
s2p2-z3 2 2 228 144 3
s2p3-z3 3 2 256 160 3
s2p4-z3 4 2 304 188 3
s2p5-z3 5 2 364 228 3
s2p6-z3 6 2 428 268 3
s2p8-z3 8 2 628 392 3
s5p4-z3 4 5 304 188 3
s5p6-z3 6 5 428 268 3
s5p8-z3 8 5 628 392 3
s2n1-z6 1 2 75 75 6
s2n4-z6 4 2 98 114 6
s2n6-z6 6 2 120 300 6
s2n8-z6 8 2 1136 471 6
s3p8-z6 8 3 628 392 6
s2d6-z12 6 2 195 300 12
s2d2-z12 2 2 141 110 12
s2r6-z12 6 2 431 224 12
s5r4-z12 4 5 293 180 12'
echo "$SPOTS" | while read t d s x y z; do for side in before after; do echo "$side $t $d $s $x $y $z"; done; done | xargs -P 3 -L1 sh -c 'B=/tmp/claude-0/pg/bin/before; [ $0 = after ] && B=/tmp/claude-0/pg/bin/after6; $B look='$OUT'/$0-$1 map=planet:$2:$3 mode=squads hand=idle at=2 centre=$4,$5,$6 > '$OUT'/$0-$1.log 2>&1'
# Clips, 20 to 26 s every 0.25 s, the greedy bot.
AT=$(python3 -c "print(','.join(str(20+i*0.25) for i in range(25)))")
printf 'before s2p6-z6 6 2 squad,6\nafter s2p6-z6 6 2 squad,6\nbefore s2r6-z12 6 2 431,224,12\nafter s2r6-z12 6 2 431,224,12\nbefore s2n4-z6 4 2 98,114,6\nafter s2n4-z6 4 2 98,114,6\n' | xargs -P 4 -L1 sh -c 'B=/tmp/claude-0/pg/bin/before; [ $0 = after ] && B=/tmp/claude-0/pg/bin/after6; $B look='$OUT'/clips/$0-$1 map=planet:$2:$3 mode=squads hand=greedy at='$AT' centre=$4 > /dev/null 2>&1'
