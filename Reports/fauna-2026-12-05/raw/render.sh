#!/bin/bash
# render.sh CLIP NAME KINDS [SEED]
cd /tmp/fa/py
O=/tmp/fa/out/$2; rm -rf $O; mkdir -p $O
python3 fauna.py $1 $O $3 ${4:-3} > $O.log 2>&1
ffmpeg -loglevel error -y -framerate 30 -i $O/f%05d.png -c:v libx264 -pix_fmt yuv420p -crf 21 -preset slow /tmp/fa/out/$2.mp4
echo done $2 $(ls $O | wc -l)
