#!/bin/bash
# mp4.sh DIR OUT: the near frames of a film, in time order, at 8 fps (0.25 s a frame = 2x).
D=$1; OUT=$2; T=$(mktemp -d)
i=0
for f in $(ls $D/*-near.png | python3 -c "
import sys,re
fs=[l.strip() for l in sys.stdin]
def t(f):
    m=re.search(r'-(\d+)(ms|s)-near', f); v=int(m.group(1)); return v/1000 if m.group(2)=='ms' else v
for f in sorted(fs,key=t):
    if t(f)>=1.0: print(f)
"); do ln -s $f $T/$(printf %04d $i).png; i=$((i+1)); done
ffmpeg -y -loglevel error -framerate 8 -i $T/%04d.png -vf "crop=940:690:10:40,scale=940:-2" -c:v libx264 -pix_fmt yuv420p -crf 30 -preset slow $OUT
rm -rf $T; ls -la $OUT
