# Pathfinding and WASD in the owner's Dec 10-11 playtests

Scott, 2026-12-11 21:40Z: "can you review pathfinding (including WASD
movement) in my playtest and if it can be improved?"

## What was read

His 15 play logs of 12-11 (`play-logs/sent/2026-12-11T*` on his PC): 7 from
the night (build 1d246ef, planets 1-2, squads of 1-16) and 8 from today
(build 4a8d512, planets 1-5, squads of 26-43, steer facing `fixed`).

1. **Squad level, from the logs** (`near` lines, one a second): every held
   WASD second, every move or drain order, its path against the straight
   line, and the walking map under it (the replay's `.pgm`).
2. **Soldier level, from replays.** `LARDER_REPLAY` of each log on 4a8d512,
   software Vulkan, with `LARDER_PATHLOG` written from the replay loop
   (`replay-pathlog.patch`, not landed). Four replays track his real squad
   within a few cells for long stretches (planet 1 07:02 to 1:50, planet 1
   21:08 all 4 min, planet 2 21:11 to 5:10, planet 3 21:16 to 1:30); the
   later planets drift (the replay does not rebuild his bought cards).
3. **Probes** of his own key patterns (`probe_steer_review`: hold, taps of
   0.5 s, quick swaps, a slantwise slide along a wall; 1 to 40 soldiers).

Tools: `tools/` (`parse.py` reads a log; `stalls.py`, `moves.py`,
`wasd_size.py`, `wasd_block.py` work on the logs; `soldiers.py`,
`placegap.py`, `wiggle.py`, `coltog.py`, `togcost.py`, `anchor.py` on a
replay's path log; `runone.sh` replays one log; `logtrack.py` draws a log's
squad over the ground; the 11-20 `tracks.py` draws a replay's soldiers).

## Findings

- **Nothing stuck for long.** No squad or soldier stood stuck more than a
  few seconds in any log. In the replays, 3 soldiers stood still for 2-4 s
  while their squad walked (planet 2, a squad of 42); no straggler stayed
  more than 2.5 times the squad's spread away for 3 s or more.
- **Sent squads take the right way.** Of 77 move or drain orders over 30
  cells, 6 walked more than 1.5 times the straight distance (up to 3.5
  times). The two replayed (planet 1 at 1:22, planet 2 at 5:03, 42
  soldiers, 14 s) went round rock ridges with no shorter way through.
- **WASD keeps pace on open ground at every squad size**: held 3 s or more,
  the median squad walked 12-13 cells a second (fine cells, the logs'
  units) whether 1-5 or 26+ soldiers, 14 on open ground.
- **Steered into rock it crawled (fixed below).** With rock ahead the
  median fell to 10-11, and 13% of those seconds went under 6 (open: 0-6%).
  Planet 3 (21:16, 3:00-3:04): 26 soldiers steered north-west against a
  rock face went 4-5 a second for 4 s. Cause: pressed against rock with
  nothing open on the line, `Game::steer_point` aimed 40 cells inside the
  rock; no straight walk reached that, and no built walking map served a
  goal that moved every step (`map_for` takes a near map only with a
  straight line between the goals, never true in rock), so the anchor asked
  for a new map every few steps and stood while each was built. In the
  probe, north-west along a wall: 0.35 of open pace, 6 of 8 squads never
  reaching 0.4 of it.
- **Columns flicker.** Near rock and trees a steered squad turns into a
  column and back very often: 26 column spells in 40 s of steering (planet
  1, 5 soldiers), median 0.3 s; 16 in 62 s on planet 3. Each start moves the
  anchor to the squad's front in one step and matches soldiers to new
  places, which shows as a knot of crossing tracks (planet 1 21:08 at 3:22,
  28 soldiers, a quick east / let go / east / north-east). Measured cost
  is small: seconds with a toggle walked no slower than seconds without.
- **He steers less with big squads.** Night logs: 120-250 s of WASD a game;
  today's big-squad games 16-72 s, mostly drain orders by right click.

## Built

`Game::steer_slide` (`squads.rs`): pressed against rock with none of the
line open, the squad heads down the open way turned least from the key
(15 to 75 degrees either side, at least 3 cells of open ground), so it
slides along the rock. Steered square into a flat wall (both sides open
alike) it stands, as before. Probe, along a wall: pace 0.35 -> 0.58 of open,
start 0.86 -> 0.28 s, never-started 6 -> 0 of 8; holding east beside the
wall, open ground, taps and swaps unchanged. Test
`a_squad_steered_into_rock_slides_along_it`.

## Ranked next steps (not built)

1. **Calm the column flicker** (Squad and arsenal lane): keep a column at
   least about a second once it starts, and don't re-match places on a
   quick let-go and press. Measure first with `coltog.py` and the knot at
   planet 1 21:08 3:22; the speed cost measured so far is nil, so this is
   about the look of the squad, not its pace.
2. **A big squad's long way round** (42 soldiers, 14 s round a ridge): the
   route is right; check the drawn route shows it before he wonders why the
   squad walked away from the goal.
3. **Replays that keep his cards**, so later reviews can follow planets 4+.

## Caves (2026-12-12)

Scott, 06:12Z: "improve pathfinding smoothness, wasd smoothness, soldiers
getting in the way of eachother in the cave levels". His log of the cave
planet he had just won (05:51Z, run 1797050681, step 6 Hard,
`planet:7:1967413926032887418`) read once a second: sent squads of 41 or
more moved a median 8.6 cells a second (quartile 4.1) against 14.0 for 8
or fewer. The full replay drifted by 107 s (his bought cards are not
rebuilt), so the measuring is a probe on the same map's CPU world:
`cave_tests::probe_cave` walks a squad of 24 to 72 over fixed legs of 40
to 110 dish cells of walk between caverns, sent and steered (WASD aimed
14 cells down the shortest way, re-aimed every quarter second), and
compares each leg's time with the shortest walk at a soldier's speed.

- **What holds a big squad**: most cave passages are one or two soldiers
  wide. A squad of 72 walked 84% of its way as a column (`Game::funnel`),
  in single file, and the file moved at its head's pace, `squads::PACE`
  0.75 of a soldier's speed: the anchor of a 72-squad went 13 cells a
  second, its members 7-9 on average, and the tail came out of a long
  tunnel 9 s after the head (5 soldiers a second). Pace (shortest walk's
  time over the time taken) 0.77 at 24, 0.64 at 48, 0.57 at 72.
- **Built: a column walks at a soldier's pace** (`Rules::column_pace` 1).
  48 and 72 soldiers, 3 seeds, 6 legs each, sent and steered, paired by
  leg: 55 legs quicker, 8 slower (sign test p < 0.0001; survives a
  correction for the 10 comparisons), median time 0.92x; stalled
  member-steps 14% -> 12%; steered 48 alone not significant (11 quicker,
  4 slower). 0.95 was close (52 quicker, 10 slower, 0.94x). Test
  `a_column_walks_a_long_tunnel_at_a_soldiers_pace`: 24 through a 4-cell
  tunnel 60 long in 17.2 s, was 19.5 s, no worse knot.
- **Tried and dropped: the anchor kept off rock** (the walking map's
  shortest way hugs rock, and a blob's places there fall in it): the
  anchor's step aimed at the middle of the free ground across its way, up
  to half its formation's width off rock, eased in near the goal. Columns
  fell (72: 85% -> 74% of the walk) but no time was saved (48: pace 0.64
  -> 0.60, 72: 0.57 -> 0.54, a leg each never arrived).
- **Jerky walking** (member-steps turning more than 45 degrees from the
  last): 1.7-4.0%, lower with the column at full pace; not where the time
  goes.
- **The shield in tunnels** (from the code, not measured): the bubble is
  shaped from where the soldiers stand and cut at rock, so a column in a
  tunnel keeps one bubble; Repulse and Pulse are a disc round the squad's
  middle out to its farthest soldier with no rock test (`fling` and
  `strike` in `engine.wgsl`), so they kill and throw slime in the next
  tunnel behind rock, and slime thrown into a tunnel's wall stops there
  and turns at random (the flight's `shut`). Asked of him on a card.
- **The 06:15Z last stand** (step 7, 13 of 19 soldiers lost at 447-448 s):
  no movement jam (7-12 cells a second under WASD); the gun heat rose to
  0.95 and jammed at 447 and 448. Sent to the difficulty review.
