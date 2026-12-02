#!/bin/bash
# runF.sh JOBS LOG (absolute paths): each job line "depth seed secs gun deck mode"; mode stand|close
cd "$(git rev-parse --show-toplevel)"
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
while read depth seed secs gun deck mode; do
  a=6; [ "$mode" = close ] && a=6:close
  out=$(timeout 400 target/release/larder-world gunlab=$depth:$seed:$secs gun=$gun deck=$deck arena=$a 2>/dev/null | grep '^gunlab')
  [ -z "$out" ] && out="gunlab depth=$depth seed=$seed gun=$gun deck=$deck how=timeout"
  echo "$out mode=$mode" >> $2
done < $1
echo ALLDONE >> $2
