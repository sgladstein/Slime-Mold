#!/bin/bash
# usage: arms.sh SCEN ; runs 5 arms two at a time
S=/tmp/claude-0/-home-claude/60a55688-e6ee-57e3-8406-baa79e1be567/scratchpad
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
cd /home/claude/Slime-Mold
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
