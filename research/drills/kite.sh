#!/bin/bash
# The kite drill (11-30, the owner's "training rooms for specific skills"):
# from saved moments where the squad meets a late slime, play each
# alternative for HORIZON game seconds and score it on slime killed per
# soldier lost. Real games, real slime: the saves are league games' own
# moments (league/saves.rs), so nothing the bot learns here is a toy's.
#
#   research/drills/kite.sh BIN OUTDIR "ALTS" [HORIZON]
#     BIN     larder-world built from the commit under test (a save loads
#             only on the binary that wrote it)
#     ALTS    branch alternatives, `;`-separated, e.g. "edge=0;edge=0.7"
# Moments: steps 10-12 (Grudge, Dozer), seeds 1-3, at 30, 60 and 100 s.
set -e
BIN=$1; OUT=$2; ALTS=$3; H=${4:-60}
PLAN="$(grep -v '^#' "$(dirname "$0")/../../scripts/run-bot-plan.txt" | grep -v '^$' | head -1)"
mkdir -p "$OUT/saves"
for g in 10:1:fair 10:2:fair 11:2:hard 11:1:hard 12:1:fair 12:2:fair; do
  IFS=: read st sd pp <<<"$g"
  d="$OUT/saves/$st-$sd-$pp"
  [ -d "$d" ] || "$BIN" league=$st:$sd:105:$pp plan="$PLAN" save_at=30/60/100 saves="$d" > "$d.log" 2>&1 || true
  for f in "$d"/*; do
    [ -f "$f" ] || continue
    "$BIN" branch="$f" alts="$ALTS" reps=${REPS:-3} horizon=$H 2>/dev/null | grep "^branch" | sed "s|^|$st-$sd-$pp |"
  done
done
