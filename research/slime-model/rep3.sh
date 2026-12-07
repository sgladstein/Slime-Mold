#!/bin/bash
# rep3.sh NAME KEYS... : replay Scott's 12-06 P1 with the catch + comp prints
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
name=$1; shift
cd /home/claude/Slime-Mold
LARDER_CATCH=1 LARDER_REPLAY=/home/claude/work/replay/p1_1206.txt /home/claude/work/model/larder-world run=1796536038:1 seed=11889414549443404549 mode=squads try=steer_face:fixed try=rock_shape:bands "$@" > /home/claude/work/model/rep3/$name.out 2> /home/claude/work/model/rep3/$name.err
echo "$name exit $?" >> /home/claude/work/model/rep3/done.txt
