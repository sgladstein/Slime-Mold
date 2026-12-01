#!/bin/bash
# runC.sh JOBS LOG : each job line "seed secs gun deck mode" on planet 1; mode stand|close
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
while read seed secs gun deck mode; do
  if [ "$mode" = close ]; then export LAB_CLOSE=move; else unset LAB_CLOSE; fi
  out=$(timeout 300 target/release/larder-world gunlab=1:$seed:$secs gun=$gun deck=$deck arena=6 2>/dev/null | grep '^gunlab')
  [ -z "$out" ] && out="gunlab depth=1 seed=$seed gun=$gun deck=$deck how=timeout"
  echo "$out mode=$mode" >> $2
done < $1
echo ALLDONE >> $2
