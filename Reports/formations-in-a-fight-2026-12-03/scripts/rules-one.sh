#!/bin/bash
# one.sh RULE SCEN BOX SHAPE SPREAD SEED
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
R=$1; S=$2; BOX=$3; SH=$4; SP=$5; SEED=$6
case $R in
  none) K="";;
  block) K="set=form_block=1";;
  arc) K="set=form_arc=3";;
  guard) K="set=form_guard=0.15";;
  splash) K="set=form_splash=0.3";;
  bg) K="set=form_block=1 set=form_guard=0.15";;
  bgs) K="set=form_block=1 set=form_guard=0.15 set=form_splash=0.1";;
  all) K="set=form_block=1 set=form_arc=3 set=form_guard=0.15 set=form_splash=0.3";;
esac
P=$(echo $BOX | grep -o "planet[0-9]*"); D=out/$R-$S$P-$SH-$SP-$SEED; mkdir -p $D; cd $D
timeout 900 /tmp/claude-0/film/lw-form look=. range=1 mode=squads "box=$BOX,seed$SEED" seed=$SEED hand=idle $K card=$SH/$SP/main at=0.5,1,1.5,10,20,30,40,50,60 > log.txt 2>&1
rm -f *.png
echo "$R $S$P $SH $SP $SEED | $(grep -E '^  t [0-9]+ s:' log.txt | tail -1 | cut -c1-90)"
