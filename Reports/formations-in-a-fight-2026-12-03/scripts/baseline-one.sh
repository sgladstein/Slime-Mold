#!/bin/bash
# one.sh SCEN BOX SHAPE SPREAD SEED
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
S=$1; BOX=$2; SH=$3; SP=$4; SEED=$5
D=out/$S-$SH-$SP-$SEED; mkdir -p $D; cd $D
timeout 900 /tmp/claude-0/film/lw-face look=. range=1 mode=squads "box=$BOX,seed$SEED" seed=$SEED hand=idle card=$SH/$SP/main at=0.5,1,1.5,10,20,30,40,50,60 > log.txt 2>&1
rm -f *.png
echo "$S $SH $SP $SEED | $(grep -E '^  t [0-9]+ s:' log.txt | tail -1) | $(grep -E 'ended' log.txt | head -1)"
