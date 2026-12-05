#!/bin/bash
# pan.sh OUT DEPTH X0 Y0 X1 Y1 ZOOM N [wgsl]
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
OUT=$1; D=$2; X0=$3; Y0=$4; X1=$5; Y1=$6; Z=$7; N=$8
mkdir -p $OUT
if [ -n "$9" ]; then export LARDER_VIEW_WGSL=$9; else unset LARDER_VIEW_WGSL; fi
BIN=/home/claude/Slime-Mold/target/release/larder-world
seq 0 $((N-1)) | xargs -P 4 -I{} sh -c "x=\$(python3 -c 'print(round($X0+($X1-$X0)*{}/($N-1),2))'); y=\$(python3 -c 'print(round($Y0+($Y1-$Y0)*{}/($N-1),2))'); $BIN look=$OUT/f{} map=planet:$D:1 mode=squads hand=idle at=2 centre=\$x,\$y,$Z > /dev/null 2>&1; cp $OUT/f{}/*near.png $OUT/\$(printf %03d {}).png"
ffmpeg -y -loglevel error -framerate 12 -i $OUT/%03d.png -vf "crop=1280:670:0:40,scale=960:-2" -c:v libx264 -pix_fmt yuv420p -crf 26 $OUT.mp4
