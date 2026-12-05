#!/bin/sh
# How the three source films were made (fauna mock-ups, 2026-12-05).
# Run from a checkout of the flora contest stack (claude/project-thread-hy26hm
# at a0ed565e) with fauna-dump.patch applied: it writes world.bin once and a
# .walk (walker counts) and .json (camera, soldiers) beside every "near" frame.
# Software Vulkan, no GPU:
#   apt-get install -y mesa-vulkan-drivers
#   export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
# Frames are taken 15 a game second; fauna.py steps the animals twice a
# frame and writes 30 frames a second.
set -e
times() { python3 -c "import sys;a,b=float(sys.argv[1]),float(sys.argv[2]);n=int(round((b-a)*15));print(','.join(f'{a+i/15:.4f}' for i in range(n)))" "$1" "$2"; }
LW=target/release/larder-world
export FAUNA_DUMP=1
# A: planet 4 (river valley) seed 1, zoom 6. Eight soldiers walk to a post by the
#    river and stand on free fire; the slime comes to them.
$LW look=/tmp/fa/cA map=planet:4:1 'hand=hold@410,125,20,350,115' centre=360,110,6 at=$(times 10 30) > /tmp/fa/cA/log
# B: the same game at zoom 12 on the soldiers wading the river.
$LW look=/tmp/fa/cB map=planet:4:1 'hand=hold@410,125,20,350,115' centre=392,124,12 at=$(times 12 25) > /tmp/fa/cB/log
# R: Endless seed 1, nobody playing: the first wave rolls through a grove.
$LW look=/tmp/fa/cR endless=1 hand=idle centre=200,185,6 at=$(times 56 78) > /tmp/fa/cR/log
# Then the animals, one clip per cast (render.sh CLIP NAME KINDS [SEED]):
#   render.sh /tmp/fa/cR R-birds birds; render.sh /tmp/fa/cR R-today none
#   render.sh /tmp/fa/cA A-birds birds; render.sh /tmp/fa/cA A-today none
#   render.sh /tmp/fa/cA A-fish fish;   render.sh /tmp/fa/cB B-fish fish
#   render.sh /tmp/fa/cB B-today none;  render.sh /tmp/fa/cA A-all birds,fish,grazers
#   HERD_AT=345,140 render.sh /tmp/fa/cA A-grazers grazers
