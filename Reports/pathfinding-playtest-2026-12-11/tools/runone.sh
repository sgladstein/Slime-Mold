#!/bin/bash
f="$1"; b=$(basename "$f" .txt); n=${b:0:19}
h=$(head -1 "$f")
seed=$(echo "$h" | grep -o ' seed=[0-9]*' | cut -d= -f2)
run=$(echo "$h" | grep -o ' run=[0-9]*' | cut -d= -f2)
pl=$(echo "$h" | grep -o ' planet=[0-9]*' | cut -d= -f2)
keys=$(echo "$h" | grep -o ' keys=[^ ]*' | cut -d= -f2-)
extra=""; [ "$keys" != "none" ] && extra=$(echo "$keys" | tr ',' ' ' | sed 's/set:/set=/g')
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
LARDER_PATHLOG=/home/claude/rep/$n.csv LARDER_REPLAY="$f" /home/claude/Slime-Mold/target/release/larder-world run=$run:$pl seed=$seed mode=squads $extra > $n.out 2> $n.err
echo "$n exit $? $extra"
