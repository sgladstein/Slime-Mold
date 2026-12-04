#!/bin/bash
# usage: arms.sh SCEN ; runs the ablation arms two at a time. Needs scratch commit 69dda886
# (its LARDER_CLEAR took a fourth field, the arm; main's takes T:C:HOLD only).
S=${S:-/tmp/smell-return}
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
cd "$(git rev-parse --show-toplevel)"
scen=$1
run() {
  arm=$1
  case $scen in
    s1) env LARDER_CLEAR=40:-2:30:$arm ./target/release/larder-world look=$S/runs/x-$scen-$arm run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 at=900 > $S/runs/$scen-$arm.log 2>&1 ;;
    s2) env LARDER_CULL=100:0.95 LARDER_CLEAR=112:-1:30:$arm ./target/release/larder-world look=$S/runs/x-$scen-$arm run=1796400273:1 mode=squads hand=idle set=wipe_ends=0 at=900 > $S/runs/$scen-$arm.log 2>&1 ;;
  esac
}
run base & run nofar & wait
run fakeheld & run nofar-fakeheld & wait

echo done $scen
