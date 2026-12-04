#!/bin/bash
# After the look review's tunings: the "after" side again (the before frames
# are main's shader on the same games, unchanged).
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
export LARDER_VIEW_WGSL=/tmp/claude-0/pg/after2.wgsl
S=/tmp/claude-0/pg/light/stills
C=/tmp/claude-0/pg/light/clips
rm -rf $S/after-* $C/after-*
AT=$(python3 -c "print(','.join(str(12+0.25*i) for i in range(25)))")
( for s in 10 2 1 3 5 7 9 12; do for z in 6 12; do echo "still $s $z"; done; done; for job in "10 6" "10 12" "2 6"; do echo "clip $job"; done ) | xargs -P 4 -L1 sh -c 'if [ "$0" = still ]; then ./target/release/larder-world look='$S'/after-s$1-z$2 run=11:$1 mode=squads hand=idle at=12 centre=squad,$2 > '$S'/after-s$1-z$2.log 2>&1; else ./target/release/larder-world look='$C'/after-s$1-z$2 run=11:$1 mode=squads hand=idle at='$AT' centre=squad,$2 > '$C'/after-s$1-z$2.log 2>&1; fi; echo done $0 $1 $2'
echo ALL-DONE
