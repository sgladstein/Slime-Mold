#!/bin/bash
# The disaster rewind (12-01, the owner's: "anytime the bot loses or like a
# large portion of their squad is killed, you could always run that back a
# minute and see if alternatives would have resulted in the squad
# surviving"): play whole league games with `rewind=60`, which writes the
# save from a minute before each disaster (the squad down to 60% of its
# most in that minute, or wiped; league/saves.rs), then play each
# alternative from it for HORIZON game seconds.
#
#   research/drills/rewind.sh BIN OUTDIR [HORIZON] [GAMES...]
#     BIN     larder-world built from the commit under test (a save loads
#             only on the binary that wrote it)
#     GAMES   STEP:SEED:PIP, default steps 4-8 Hard (step 3 has none)
#
# Read the `branch-sum` lines on the planet, not on survival alone (his
# worry: it could teach running away): d_mould (the slime's change) and
# killed beside soldiers_lost. An alternative that keeps the squad by
# leaving the slime to grow is no better.
set -e
BIN=$1; OUT=$2; H=${3:-90}; shift 3 || shift $#
GAMES=${*:-"4:1:hard 4:2:hard 5:1:hard 5:2:hard 6:1:hard 6:2:hard 7:1:hard 8:1:hard"}
PLAN="$(grep -v '^#' "$(dirname "$0")/../../scripts/run-bot-plan.txt" | grep -v '^$' | head -1)"
# As played; bunker now; keep farther off; push on; dig in at a pump.
ALTS=${ALTS:-"-;force=fallback,bunker=1;edge=1.2;force=attack;force=fortify"}
mkdir -p "$OUT"
for g in $GAMES; do
  IFS=: read st sd pp <<<"$g"
  d="$OUT/$st-$sd-$pp"
  [ -d "$d" ] || "$BIN" league=$st:$sd:0:$pp plan="$PLAN" rewind=60 saves="$d" > "$d.log" 2>&1 || true
  for f in "$d"/*-rewind.sav; do
    [ -f "$f" ] || continue
    "$BIN" branch="$f" alts="$ALTS" reps=${REPS:-3} horizon=$H 2>/dev/null | grep "^branch" | sed "s|^|$st-$sd-$pp $(basename "$f") |"
  done
done
