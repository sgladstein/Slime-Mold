# WASD in tight places: a column steered back turns about (2026-12-03)

Scott, 19:59Z: "sometimes when moving the squad (using WASD) in a tight
area, it feels like the movement is fighting against my controls"; 20:16Z:
"mostly when going into the area with the slime primary/starting crystal
with a wider formation and then moving between the wall and crystal".

## Cause

In a gap narrower than its tightest blob a squad walks as a column
(`funnel.rs`): its places hang off the trail its anchor laid, behind the
anchor at the column's head. Steered back, the anchor turned round and
walked back through its own column, while every soldier ahead of it the
new way walked the *other* way to stay on its place behind it. The squad
stood or went backwards until the anchor had passed its whole column.

## Fix

`Game::column_about`: a steered column turned more than about 105 degrees
from the way its trail runs turns about where it stands. The anchor jumps
to the trail point nearest the soldier furthest the new way, the trail is
the old one walked backwards, and the squad is matched again to the turned
places at once. Each soldier just turns round.

## Measured (`narrow_tests::probe_steer_crystal`, `probe_steer_tight`)

CPU world, squads of 8, 16 and 24, seeds 1 and 2, exact spreads 1, 2.4
and 3. The crystal case: rock north of dish y 96, a crystal of radius 10
whose rim is 8 or 14 cells south of it (`crystal_gap_map`); from the gap's
mouth steered east 3 s, west 2 s, east 2 s, south-east, north-east, east,
let go. Per key: `react`, seconds till the squad's middle walks at 0.4 of
a soldier's speed the way pressed (2 s counted for never); `pace`, its mean
speed that way over a soldier's; `against`, the share of member steps
walking against the key.

| gap, spread | react before | after | pace before | after | against before | after | never before | after |
|---|---|---|---|---|---|---|---|---|
| 8, 1 | 0.40 | 0.16 | 0.59 | 0.73 | 0.045 | 0.012 | 2 | 0 |
| 8, 2.4 | 0.54 | 0.18 | 0.55 | 0.73 | 0.062 | 0.020 | 4 | 0 |
| 8, 3 | 0.54 | 0.19 | 0.52 | 0.71 | 0.060 | 0.022 | 4 | 0 |
| 14, 2.4 | 0.25 | 0.19 | 0.70 | 0.73 | 0.026 | 0.019 | 0 | 0 |
| open ground | 0.16 | 0.16 | 0.77 | 0.77 | 0.009 | 0.009 | 0 | 0 |

The reversal alone, 24 soldiers at 2.4 in the 8-cell gap: before, never
walked west within 2 s, went backwards (pace -0.18 and -0.20 on the two
seeds), 40% of member steps against the key; after, 0.33 s, pace 0.80,
4%. In a 6-cell corridor 30 long, 24 soldiers: 1.5 to 2.2 s to start back
before, 0.33 after (0.27 on open ground). Raw totals: `crystal-before.txt`,
`crystal-after.txt`.

The film (`wasd-tight.gif`, zoom 6, top before, bottom after; game seconds
27 to 34, A pressed at 28): the same map in the game on the software GPU,
24 soldiers at spread *wide*, film steps `wasd:d`, `wasd:a`, `wasd:d`,
`wasd:` (new). `still-29s.png`: two seconds after pressing A.

## Steered facings, compared (same day, 22:05Z ask)

`face-modes.gif`: the three choices of the Experiments row Steered
formation faces side by side, a line of 24 on the gun range (planet 1,
no slime near), in the game on the software GPU. Film steps: `line`,
`aim@90` (cursor south), `wasd:d` at 2 s, `wasd:s` and `aim@180` (cursor
west) at 5 s, `wasd:` at 8 s. *aim* stands across the cursor's way
(east-west while walking east with the cursor south, then north-south
once the cursor goes west); *walk* stands across the way it walks and
goes back to its first facing at 8 s; *fixed* keeps facing east (it
meets the box's south wall at 7 s and stands its last rank along it).
Rank changes while turning: at most 2 per soldier over the turn in the
test `a_steered_line_faces_by_the_steer_face_rule`.
