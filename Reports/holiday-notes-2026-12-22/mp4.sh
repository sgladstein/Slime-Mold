#!/bin/bash
# mp4.sh DIR A B OUT: near frames from game second A to B, 8 fps.
D=$1; A=$2; B=$3; OUT=$4; T=$(mktemp -d); i=0
for f in $(ls $D/*-near.png | python3 -c "
import sys,re
fs=[l.strip() for l in sys.stdin]
def t(f):
    m=re.search(r'-(\d+)(ms|s)-near', f); v=int(m.group(1)); return v/1000 if m.group(2)=='ms' else v
for f in sorted(fs,key=t):
    if $A<=t(f)<=$B: print(f)
"); do ln -s $f $T/$(printf %04d $i).png; i=$((i+1)); done
ffmpeg -y -loglevel error -framerate 8 -i $T/%04d.png -vf "scale=960:-2" -c:v libx264 -pix_fmt yuv420p -crf 30 -preset slow $OUT
rm -rf $T; ls -la $OUT | awk '{print $5, $9}'
