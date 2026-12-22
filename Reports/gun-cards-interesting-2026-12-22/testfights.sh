#!/bin/bash
# One deck in the shop's test fight: testfights.sh DEPTH SEED DECK (jobs: jobs.txt, `xargs -a jobs.txt -P4 -L1`)
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json LP_NUM_THREADS=1
cd "$(git rev-parse --show-toplevel)"
timeout 900 nice -n 5 target/release/larder-world testfight=$1:$2 "deck=$3" gun=rifle 2>/dev/null | grep '^testfight' >> testfights.txt || echo "FAIL $*" >> testfights.txt
