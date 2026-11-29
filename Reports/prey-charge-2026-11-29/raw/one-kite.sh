#!/bin/bash
arm=$1; seed=$2; D=$(dirname "$0")
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
case $arm in
 off) keys="";;
 prey) keys="prey_life=2 prey_news=5";;
 charge) keys="try=prey";;
esac
"$D/lw" league=2:$seed:0 "plan=bot,want=torch.standard,kite=0.8|rush,aim=6,cards=0,kite=0.8" $keys > "$D/kout-$arm-$seed.txt" 2> "$D/kerr-$arm-$seed.txt"
echo "done $arm $seed $?" >> "$D/kdone.txt"
