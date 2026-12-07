#!/bin/bash
# The bot side of the difficulty score (Reports/difficulty-score-2026-12-07): fixed hands for
# 240 game seconds on chosen builds and maps, headless, software Vulkan in the cloud.
#
#   research/difficulty/bot_games.sh JOBS OUT_DIR [HANDS]
#
# JOBS: one game set a line, `COMMIT RUN:STEP [SEED|-]` (SEED from a play log's head, or -
# for the run's own planet). HANDS: default "greedy" (his 11-15 opening: every soldier drains
# the biggest crystal, a soldier bought whenever food allows); "hold" stands 8 at landing.
# Each commit is built once in a worktree under /tmp/wt into BIN_DIR (default /tmp/bt/bin),
# sharing one target dir; then games run PAR at a time (default 2; each takes about 1.6 cores
# and 1-3 minutes on lavapipe). Read the results with research/difficulty/bot_read.py OUT_DIR.
set -u
jobs=$1; out=$2; hands=${3:-greedy}
bin=${BIN_DIR:-/tmp/bt/bin}; par=${PAR:-2}
repo=$(git rev-parse --show-toplevel)
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}
mkdir -p "$bin" "$out" /tmp/wt
for c in $(awk '{print $1}' "$jobs" | awk '!s[$0]++'); do
  [ -x "$bin/lw-$c" ] && continue
  git -C "$repo" worktree add -f /tmp/wt/$c $c >/dev/null 2>&1
  (cd /tmp/wt/$c && CARGO_TARGET_DIR=/tmp/tgt cargo build --release --locked --bin larder-world > "$out/build-$c.log" 2>&1) \
    && cp /tmp/tgt/release/larder-world "$bin/lw-$c" && echo "built $c"
done
at=1$(seq -s, 10 10 240 | sed 's/^/,/')
while read -r c r s; do
  for h in $hands; do echo "$c $r ${s:--} $h"; done
done < "$jobs" | xargs -P "$par" -L 1 bash -c '
  c=$0; r=$1; s=$2; h=$3; name=$c-${r/:/-}-$h
  grep -q "^  t 240 s" "'"$out"'/$name.out" 2>/dev/null && exit 0
  seed=""; [ "$s" = - ] || seed="seed=$s"
  timeout 900 "'"$bin"'/lw-$c" look=/tmp/bt-pics/$name run=$r $seed mode=squads hand=$h at='"$at"' screen=320x200 > "'"$out"'/$name.out" 2>&1
  echo "$name exit $?"; rm -rf /tmp/bt-pics/$name'
