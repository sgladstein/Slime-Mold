#!/bin/bash
# Replay a play log's commands under one rule set (Reports/fun-metrics-2026-12-06).
# Usage: replay_arms.sh NAME LOG SEED:PLANET SEED [ARM KEYS...]
# The log's header gives the run seed, planet and map seed. Software Vulkan in the cloud
# (about 2.5 min a game); the map must be the one the log was played on.
name=$1; log=$2; run=$3; seed=$4; shift 4
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}
LARDER_REPLAY=$log target/release/larder-world run=$run seed=$seed mode=squads "$@" > "$name.out" 2> "$name.err"
echo "$name exit $?"
