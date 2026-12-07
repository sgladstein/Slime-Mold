#!/bin/bash
# rep.sh NAME KEYS... : replay Scott's 12-06 P1 with the catch print
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
name=$1; shift
cd REPO
LARDER_CATCH=1 LARDER_REPLAY=REPLAY target/release/larder-world run=1796536038:1 seed=11889414549443404549 mode=squads try=steer_face:fixed try=rock_shape:bands "$@" > OUT/rep2/$name.out 2> OUT/rep2/$name.err
echo "$name exit $?" >> OUT/rep2/done.txt
