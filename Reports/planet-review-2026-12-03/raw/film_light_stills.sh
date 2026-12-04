#!/bin/bash
# Before (main's shader through LARDER_VIEW_WGSL) and after (the build's own),
# the same game each side: run seed 11, one step of each biome, zoom 6 and 12.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=/tmp/claude-0/pg/light/stills
mkdir -p $OUT
for s in 1 2 3 5 7 9 10 12; do for z in 6 12; do for v in before after; do echo "$s $z $v"; done; done; done | xargs -P 4 -L1 sh -c 'if [ "$2" = before ]; then export LARDER_VIEW_WGSL=/tmp/claude-0/pg/before.wgsl; fi; ./target/release/larder-world look='$OUT'/$2-s$0-z$1 run=11:$0 mode=squads hand=idle at=12 centre=squad,$1 > '$OUT'/$2-s$0-z$1.log 2>&1; echo done $0 $1 $2'
echo ALL-DONE
