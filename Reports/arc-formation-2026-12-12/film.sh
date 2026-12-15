#!/bin/bash
# Films of the drawn arc on the gun range: planet 3's charge, 40 soldiers.
# Frames: the drag held (its ghost) at 1.2-1.8 s, let go at 2.0, then
# every 0.25 s to 13 s. Card steps run one a frame.
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
DRAG=${DRAG:-front20:-18>8:0>20:18}
NAME=${NAME:-cup}
BOX=${BOX:-charge,squad40,stand,planet3,seed1}
AT="0.5,0.75,1.0,1.2,1.4,1.6,1.8,2.0"
ST="line/tight/main/$DRAG/main/main/main/release"
for i in $(seq 1 ${FRAMES:-44}); do AT="$AT,$(python3 -c "print(round(2.0+$i*0.25,2))")"; done
for Z in ${ZOOMS:-6 12}; do
  D=/tmp/arc2/$NAME-z$Z; mkdir -p $D
  LARDER_HINTS=off ./target/release/larder-world look=$D range=1 mode=squads box=$BOX seed=1 hand=idle "card=$ST" at=$AT centre=squad,$Z > $D/log.txt 2>&1 &
done
wait
echo done
