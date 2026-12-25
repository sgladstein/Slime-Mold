#!/bin/bash
# film2.sh STEP ZOOM SEED FROM TO
cd /home/claude/Slime-Mold; export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=$1; Z=$2; SD=$3; A=$4; B=$5; D=/tmp/hn/f$S-z$Z; rm -rf $D; mkdir -p $D
AT=$(python3 -c "print(','.join(str($A+i*0.5) for i in range(int(($B-$A)*2)+1)))")
start=$(date +%s)
LARDER_HINTS=off ./target/release/larder-world look=$D run=$SD:$S mode=squads hand=greedy at=$AT centre=squad,$Z > $D/log.txt 2>&1
rm -f $D/*-all.png
echo "f$S z$Z exit $? $(( $(date +%s)-start ))s" >> /tmp/hn/done2.txt
