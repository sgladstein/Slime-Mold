#!/bin/bash
# clip.sh NAME WGSL(or -) MAP X Y ZOOM [START] [N] [HAND]
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
NAME=$1; W=$2; MAP=$3; X=$4; Y=$5; Z=$6; ST=${7:-2}; N=${8:-45}; HAND=${9:-idle}; BIN=${BIN:-./target/release/larder-world}
OUT=/tmp/claude-0/clips/$NAME; rm -rf $OUT; mkdir -p $OUT
AT=$(python3 -c "print(','.join(str(round($ST+i/15,4)) for i in range($N)))")
if [ "$W" != "-" ]; then export LARDER_VIEW_WGSL=$W; fi
$BIN look=$OUT map=$MAP mode=squads hand=$HAND at=$AT centre=$X,$Y,$Z $EXTRA > $OUT.log 2>&1
python3 /tmp/claude-0/sortf.py $OUT
ffmpeg -y -loglevel error -framerate 15 -i $OUT/f%04d.png -vf "crop=1280:700:0:0" -c:v libx264 -pix_fmt yuv420p -crf 20 /tmp/claude-0/clips/$NAME.mp4
echo done $NAME $(ls $OUT/*-near.png | wc -l)
