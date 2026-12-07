#!/bin/bash
# rep3.sh NAME KEYS... : replay Scott's 12-06 P1 with the catch + comp prints
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
name=$1; shift
cd "$(git rev-parse --show-toplevel)"
LARDER_CATCH=1 LARDER_REPLAY=${REPLAY:?his 12-06 planet 1 play log} ${LARDER:-target/release/larder-world} run=1796536038:1 seed=11889414549443404549 mode=squads try=steer_face:fixed try=rock_shape:bands "$@" > ${OUT:-rep3}/$name.out 2> ${OUT:-rep3}/$name.err
echo "$name exit $?" >> ${OUT:-rep3}/done.txt
