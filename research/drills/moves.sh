#!/bin/bash
# The move drill (12-01, the choice hierarchy's level 3,
# research/bot-choices-2026-12-01/choices.md): from moments of real league
# games, play the plan as is against forced moves of the main squad to
# cells of the obs grid round it (`move=DX:DY:SECS`, half a gun range a
# cell, league/saves.rs), each held SECS and then the plan again, and
# score every branch by the change in win chance over HORIZON
# (`branch-obs` lines; research/drills/learn.py). These rows are what the
# level-3 mover learns from beside the owner's per-second play log: from
# this state, which move did best.
#
#   research/drills/moves.sh BIN OUTDIR [HORIZON] [GAMES...]
#     BIN     larder-world built from the commit under test (a save loads
#             only on the binary that wrote it)
#     GAMES   STEP:SEED:PIP, default steps 5-8 Hard and Fair, seeds 1-2
#   env MOVES (alternatives, default: as played, stand, 8 ways one range
#   out), SECS (how long a move is held, 10), AT (save seconds, 60/90/120/150/180),
#   LEN (game seconds the saves are played from, 200), DIALS (plan dials
#   added to every planet's part of the run plan, as arms.yml's `dials=`:
#   `DIALS=mover=0.01` drills from the states the learned mover reaches,
#   with its own play as `-`)
#
# Each save is about 150 MB on a late planet, so a save is deleted once its
# branches are played. The games' obs CSVs land in OUTDIR/obs, but a game
# cut at LEN=200 has no outcome (every row says not won), so they are no
# good for learn.py's win model: fit it on whole games (a curve's obs, as
# obs/e871c8d3 on curve-out, 295 games), or play these to LEN=600 (the
# capped curve's cap; about a third more time a game) for labels of the
# same build:
#   python3 -I research/drills/learn_moves.py OUTDIR/drill.txt CURVE_OBS
set -e
BIN=$1; OUT=$2; H=${3:-60}; shift 3 || shift $#
GAMES=${*:-"5:1:hard 5:2:hard 6:1:hard 6:2:hard 7:1:hard 7:2:hard 8:1:hard 8:2:hard 5:1:fair 6:1:fair 7:1:fair 8:1:fair"}
S=${SECS:-10}
MOVES=${MOVES:-"-;move=0:0:$S;move=2:0:$S;move=2:2:$S;move=0:2:$S;move=-2:2:$S;move=-2:0:$S;move=-2:-2:$S;move=0:-2:$S;move=2:-2:$S"}
PLAN="$(grep -v '^#' "$(dirname "$0")/../../scripts/run-bot-plan.txt" | grep -v '^$' | head -1)"
[ -n "$DIALS" ] && PLAN="$(echo "$PLAN" | sed "s/|/,$DIALS|/g"),$DIALS"
export LARDER_OBS="$OUT/obs"
mkdir -p "$OUT/saves" "$LARDER_OBS"
for g in $GAMES; do
  IFS=: read st sd pp <<<"$g"
  d="$OUT/saves/$st-$sd-$pp"
  if [ ! -f "$d.log" ]; then
    "$BIN" league=$st:$sd:${LEN:-200}:$pp plan="$PLAN" save_at=${AT:-60/90/120/150/180} saves="$d" > "$d.log" 2>&1 || true
  fi
  for f in "$d"/*.sav; do
    [ -f "$f" ] || continue
    "$BIN" branch="$f" alts="$MOVES" reps=${REPS:-1} horizon=$H 2>/dev/null | grep "^branch" | sed "s|^|$st-$sd-$pp $(basename "$f") |"
    rm -f "$f"
  done
done
