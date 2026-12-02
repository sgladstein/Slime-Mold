#!/bin/bash
cd /home/claude/Slime-Mold
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
timeout 600 target/release/larder-world gunlab=$1:$2:30 gun=$3 deck=$4 arena=6 2>/dev/null | grep '^gunlab' || echo "gunlab depth=$1 seed=$2 gun=$3 deck=$4 how=timeout"
