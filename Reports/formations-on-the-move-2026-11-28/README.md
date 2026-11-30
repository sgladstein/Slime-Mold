# Formations on the move (2026-11-28)

Owner, 2026-11-28 06:12Z: "If I change a formation at rest the solider make
it good but on some when i tell them to move they get all disorganized."
Thread "Improve squad formations on the move".

## Why they fell apart

Measured with the ignored test `move_tests::probe_order` (CPU world, window
scale): squad 0 as a blob at spread steps 0, 2 and 4 and a ring at 0 and 3,
12, 24 and 40 soldiers, run seeds 1 and 2, on open ground and on the run's
planets 1 and 8, sent to the furthest crystal within 120 cells.

- On open ground every spread holds its shape (about half a cell from each
  place, the walk's own lag).
- On planets 1 and 8 the funnel (`funnel.rs`) measured the ground against the
  formation's full width, which the spread multiplies (2.4 times at the
  widest). A wide blob of 24 or 40 found narrow ground almost everywhere and
  walked 99% of the walk as a column (both planets, seed 1), its soldiers 11
  to 22 cells from their places; three seconds after arriving they were
  still 10 to 21 cells off.
- A column matched its soldiers to its places again every step: 25 to 80
  changes of place per soldier on one walk, the visible shuffle. Tight blobs
  did it too, whenever they funnelled.

## What changed

His card, 07:08Z: "Keep its spread, squeeze in gaps".

- `Rules::squeeze` (on): a moving squad squeezes its spread to the
  narrowest free width at its anchor, its next point and a formation's width
  ahead (`Game::squeeze_turn`), at once and a gap short of it, and opens up
  again at `WIDEN` (0.6 a second) past it. The funnel then makes a column only
  where even the tightest blob doesn't fit.
- In a column each soldier keeps its place, matched again once a second.
- `set=squeeze=0` plays the walk before.

## Before and after

`walks.txt` holds every walk (off: mean cells from its place while moving;
col: share of the walk in a column; swaps: place changes per soldier; kept:
spread walked against the formation's own; after: cells off 3 s after
arriving). The 36 walks at a spread above the tightest:

| Measure | Before | After | Better / worse |
|---|---|---|---|
| Cells from its place while moving | 9.24 | 6.22 | 29 / 4 (sign test p < 1e-5) |
| Place changes per soldier | 22.1 | 3.9 | 31 / 0 |
| Share of the walk in a column | 41% | 31% | 17 / 14 |
| Cells off 3 s after arriving | 8.5 | 7.1 | 19 / 11 |

All 60 walks: place changes 21.5 to 4.2 (47 better, 0 worse). On planet 1,
seed 2, spread squads went into a column more often (24% to 63% for a wide
blob of 12); the column there still keeps its places. See "The planet 1
columns" below.

Tried and reverted: ending a column once every soldier is within the
squad's own spread's width (not the squeezed one) cut those columns but
took a wide blob of 24 through the long 6-cell door in 20 to 22 s against
11 (`a_wide_squad_funnels_through_a_door_and_a_bridge`). Never matching a
column again: planet 8's 40 took 30 s to settle (`a_squad_crosses_planet_8
_and_settles`, bound 10 s).

## Films

Software Vulkan, `run=1:1 mode=squads hand=movetour,30,clear,wide
set=start_bank=100000 centre=squad,Z`, frames every half second from 2 to
30 s, played at twice speed, `set=squeeze=0` on the left. The two runs
part after a few seconds (the squads take different ways).
`wide-squad-z6.mp4`, `wide-squad-z12.mp4`, and a still at zoom 12
(`zoom12-before-after.jpg`): before, a wide squad strung out in a column
with stragglers; after, a squeezed blob.

## Part two: shapes and the drag ghost

The Formation page holds four shapes again, blob, ring, line and column (the
owner's 07:09Z "add column to the list"). Line and column face the way the
squad was last sent. Holding the right button on a move shows a ghost of the
squad's places at the target, and a drag sets the spread from 1.0 to 3.0.

- `line-ghost-tight-wide.jpg`: 24 soldiers on planet 1 at zoom 6, a line
  sent east, its ghost at spread 1.0 (left) and 2.6 (right).
- `column-ghost-z6.mp4`, `column-ghost-z12.mp4`: the same squad as a column
  at spread 1.3, sent east, forming two abreast along the move inside its
  ghost (13 s, real time).

Filmed with `larder-world look=DIR run=1:1 mode=squads set=start_bank=100000
centre=squad,Z card=buy20/column/ghost1.3 at=2,2.2,...`; the headless `ghost[X]`
step holds the move button with the squad sent 25 cells east.

## The planet 1 columns (follow-up, same day)

Planet 1, seed 2: the route has a real door, about half a tight blob of 24
wide, and a second pinch near the crystal; a tight blob columns 53 to 65% of
that walk with or without the squeeze. Logging every step of the column
showed about 90% of the squeezed squads' column time came after the narrow
ground: the column kept the width it went in with (the tightest), and a
column ends only once every soldier is within that width of the anchor, so
one straggler held it to the end of the walk.

Fix (`Game::clear_of_gap`, on with `Rules::squeeze`): the spread may open up
again, in a column or out of it, only once no point of the column's trail
between the squad's last soldier and its anchor is too narrow for its
tightest blob (a probe every 2 dish cells of trail, only while the squad is
squeezed and would widen). So a column opens up, and ends, once the gap is
behind all of it, and a squad whose column ends at a door's mouth no longer
opens up with its tail still in the door.

Same 90 walks (`move_tests::probe_order`), main against the fix:

| Measure | Before | After | Better / worse |
|---|---|---|---|
| Planet 1 seed 2, spread walks: share in a column | 67% | 56% | 5 / 1 |
| All 36 spread walks on planets: share in a column | 31% | 28% | 7 / 5 |
| All 36: cells off their places while moving | 7.44 | 7.35 | 7 / 12 (p 0.36) |
| All 36: seconds to arrive | 17.75 | 17.84 | 5 / 12 (p 0.14) |

Tight squads and open ground are unchanged (their spread never widens).
None of the changes is significant after correction; the fix takes back the
part of the extra columns that was the squeeze's, and the rest is the door.

Tried and rejected on the way:
- Opening the squeeze in any column: columns 31% to 21% (19 better, 0
  worse), but a wide 24 took 19 s through the long door instead of 11 (both
  seeds), arrivals on planet 1 seed 2 2.8 s slower (8 of 8), and 19 of 24
  walks were further off 3 s after arriving.
- Opening it once the column's last soldier stands on wide ground: that
  soldier stands on wide ground before it goes into the door too; the
  bridge took 16 to 20 s.

While testing, a hair's float difference sent main's wide 24 through the
long door in 19 s instead of 11: its column ended at the door's mouth and
the squad opened up with its tail still inside, which knotted the tail there.
With the trail check that case takes 10.6 s.

## The held move turns and waits (owner, 21:57Z and 21:59Z)

His notes after play: turning a line or column was "not intuiative at all";
"As you move the mouse around the click spot the formation rotates"; "The
soldiers don't move to the new spot until you let of of the mouse"; and the
spread's cap of 3 was "too small. I would say no max at all".

Now the right button held on a move keeps the order till it comes up. The
cursor's distance from the point sets the spread (no cap) and its way round
the point the facing (`Cmd::FormFace`), with a dashed line from the point
to the cursor. Letting go sends the squad, then its spread and facing.

- `drag-turn-z6.mp4`, `drag-turn-z12.mp4`: 24 soldiers in a line on planet
  1, the button held 25 cells east; the ghost turns from north to south as
  it widens from 1.0 to 5.0 while the squad stands, then goes on release.
  Filmed with `card=buy20/line/ghost1.00@-90/.../ghost5.00@90/release`.
- Test: `a_held_move_turns_and_spreads_its_ghost_and_goes_on_letting_go`
  (window): held a second, the squad has not moved; let go, it faces the
  drag's way at the drag's spread (past 3).

## Squads sent together stand side by side (2026-11-29)

Formations helper 2, from the review https://claude.ai/artifact/4d9J6rhtFB26EHzyp2DpQn.
`Game::link_offsets` lays a link or a drag's pick out in a row across the
facing (the drag's, else the way sent), each squad its formation's width,
`LAY_GAP` gaps between, order across kept; `Game::group_pace` walks them at
the slowest wade, a shorter way slower (floor `GROUP_LEAST`).

Ignored test `move_tests::probe_group`: 2 and 3 squads of 12 and 24, linked,
sent to the far crystal on planets 1 and 8, seeds 1-2 (16 walks), run with
`LAY_GAP` 2 (now 4: the film still read as one blob at 2):

| Measure | main | branch | better / worse |
|---|---|---|---|
| Members nearer another squad's middle, 5 s after the last arrives (all walks) | 9-27 each walk | 0 (one walk 1) | 16 / 0 |
| Mean member distance from its place, 5 s after (cells) | 3.06 | 1.85 | 14 / 2 |
| Arrival spread, first to last squad (s) | 1.79 | 0.86 | 11 / 4 |
| Squads 0-1 middles apart at the end (cells) | 0.6-11.5 | 19-29 | |

Sign test on the mixing: p = 2^-16; on places 14 of 16, p ≈ 0.004.

`side-by-side-2026-11-29.jpg`: map fork seed 1, 49 soldiers split into 25 +
12 + 12, picked together, held move 25 cells east at spread 1.3 facing east,
`card=buy45/band/ghost1.3@0/release at=1,1.5,2,2.5,9`, `centre=272,112,Z`.
Top: the ghost (main piles three ghosts on the point; now a row north to
south). Below: 9 s, zoom 6 and 12.

## A line dragged 90 degrees off its route (2026-11-29)

Helper 3 of the 11-29 formation review: a drag's facing (`Cmd::FormFace`)
now waits for the walk (`Squad::end_face`), and a line keeps its frontage
as soldiers die (`Squad::frontage`).

- `line90-before-after-z6.jpg`: 28 soldiers as a line on planet 1, sent 25
  cells east with the drag turned to face south (`card=buy24/line/ghost1.6@90/release`),
  at 3, 6, 9 and 15 s. Top, main before: it walks the whole way already
  turned, a file two deep along its route. Bottom: it walks facing east,
  two ranks of 14 across its route, and turns to face south on arriving
  (about 9 s); by 15 s it stands in two ranks facing south, two stragglers
  still closing from the north end.
- `line90-before-after-z12.jpg`: the same order at zoom 12 with frames at 8,
  16 and 24 s (another frame list, so another game: the squad is sent into
  the slime at the crystal and fights there).

## Rings round pumps, the blob's rows, queued drags (2026-11-29)

Owner 05:02Z: "if you set the circle formation around a pump, they cannot
pathfind their way there. also improve the main blob formation, it should
be more orderly"; 05:04Z: "the tightest formations should be as tight as
possible"; 06:12Z: rings round any building, and yes to Shift-queued moves
taking a drag.

- **Ring round a pump.** A squad sent onto a crystal stops by its near rim,
  and its ring stood round that point: half the places fell in the crystal
  and the rest had no straight walk, so the ring stood as a crescent on the
  near side (`pump-ring-before-z8.jpg`). Now a ring sent onto a crystal or
  a building stands round the whole of it, a gap clear of the rim
  (`Squad::round`, `Game::ring_round`, `ring_place`), its places handed out
  by the way round (`rank_squad`), pulled in toward the crystal where rock
  is, and each member walks to its own place down a map (`want_round`).
  Rings of 12 and 24 at spreads tight, open and wide on planets 1 and 8,
  seeds 1 to 3 (36 runs, 40 s): in their places 0 or 1 a ring before,
  287 of 288 soldiers after (straight matching alone left 1 to 11 of a
  wide 24 off; places in rock and a ring pressed onto the rim the rest).
  `pump-ring-z6.mp4`, `pump-ring-z12.mp4`: 24 soldiers, ring, sent onto a
  pump the film step builds (`card=buy20/ring/pumpghost1/release`), 25 s
  at 2x.
- **The blob's rows.** The blob is a hexagonal lattice nearest the middle
  first (`hex_place`) instead of M3's sunflower spiral, so it stands in
  even rows, each soldier a gap (2.52 cells) from its neighbours, shoulder
  to shoulder at the tightest: a tight 24 is about half as wide. Each
  shell is ordered so a loss moves nobody else. At rest a blob takes the
  first lattice points on open ground with a straight walk from its
  middle (`Game::blob_pick`), so it wraps round a crystal or rock in the
  same rows: with the first n wherever they lay, 15 of 40 by a crystal on
  planet 8 shared the middle as their spot and jostled 20 to 30 s
  (`measure_moves`, planets 1 and 8, n 24 and 40, seeds 1 to 3, settle
  s): spiral 1.0 2.5 0.9 2.6 1.3 1.6 / 3.5 4.3 1.3 3.8 18.0 23.9; rows
  first-n 4.8 28.0 26.3 22.4 26.8 25.9 / 5.5 18.2 20.9 32.3 15.0 20.0;
  rows picked 1.5 2.7 1.9 1.8 1.7 6.3 / 1.5 18.2 5.7 1.2 1.5 17.5. Tried
  and dropped: a looser lattice (1.1 to 1.4 gaps still jostled), letting
  standing squad-mates give way, closing right onto the place, and a
  re-match once a second while jammed (none moved the planet 8 run).
  `blob-rows-z12.jpg`: 24 at rest, tight.
- **Tightest.** The rows already stand at elbow room's spacing (the
  soldiers' figures touch at zoom 12); closer would stack figures, so the
  tightest is unchanged at 1.0 and the blob's rows are what close it up.
- **The ghost** draws a place a soldier can't hold faint
  (`Game::ghost_stands`; replaced at 20:17Z, below), sits by the near rim on a crystal for a blob,
  line or column, round it for a ring; the turning line shows only for a
  line or a column.
- **Queued moves** (Shift) hold and drag as a move does; the drag's spread
  and facing start with that leg (`Cmd::QueueForm`, `Squad::queue_form`).
- Tests: `a_ring_sent_onto_a_pump_stands_round_it`,
  `the_blob_stands_in_even_rows`,
  `a_queued_move_takes_its_drags_spread_and_facing`. Eased:
  `a_steered_squad_moves_together_and_settles_when_let_go` (4.6 gaps, was
  4.5: 4.57 with the rows) and the door test's funnel-on time (within a
  second of funnel-off: 12.9 against 12.3 s, seed 1).

## The ghost shows where each soldier ends up (2026-11-29 20:17Z)

Scott: "When seeing the ghost, the formation doesn't take into account
walls, rock, etc. Can we implement that so you actual see where each
solider will end up."

Before, a resting squad's place in rock, a crystal or past a wall sent its
soldier to the squad's middle (`place_at`), where it stood wherever the
crowd let it, and the ghost drew that place faint. Now every shape at rest
uses `Game::rest_pick`: the places a soldier can hold stay, and each other
one goes to the nearest open point of the blob's rows (on ground, a
straight walk from the middle, 0.75 gap clear of every other place). A
blob keeps `blob_pick`. The ghost draws the same spots.

One steering fix came with it: a standing member whose place was open but
out of its sight (a crystal between) was held at its place's distance from
the middle and never saw it. Planet 1 seed 1, a line of 24 at spread 2.4
beside a crystal: 4 of 24 stood 16 to 37 cells off 40 s on. It now walks to
the middle till it sees its place, and all 24 stand on their ghost spots.

Test: `a_line_by_a_crystal_stands_where_its_ghost_showed` (line of 24, ring
of 12, blob of 24, spread 2.4, beside planet 1's nearest crystal): every
ghost spot open, none two to a spot, and at least n - 1 stood on.

The first film caught one more: a squad that arrived squeezed (`Squad::squeeze`,
a line between two crystals) picked its places at the squeezed spread and
kept them once open, half as far apart as the ghost. A squad now picks them
only at its own spread, re-ranked when it has opened up. Film:
[ghost-true-z6.mp4](ghost-true-z6.mp4), still [ghost-true-z6.jpg](ghost-true-z6.jpg)
(left the ghost at release, right the line 20 s on; planet 1, a line of 24
at spread 2.4 split round the crystal it was sent beside).

## Drag the front rank (2026-11-29 21:12Z card)

Scott asked for a more flexible way to set rows and columns than line and
column, perhaps a box from two corners. Two corners give an upright box
only, so the formation could not turn; he picked "Drag the front rank", and
the wheel for spacing (21:39Z). A lone line's held move now drags its front
rank: the drag's length sets how many stand abreast, the ranks fill in
behind, facing away from the squad, and the wheel spaces them while held.
Line and column are one shape on the page. Film:
[front-rank-z6.mp4](front-rank-z6.mp4), still
[front-rank-z6.jpg](front-rank-z6.jpg) (planet 1, 24 soldiers, a 34-cell
front east of the squad: 15 abreast, two ranks).

## Review and polish (2026-11-30, card "Everything")

Scott asked for an independent adverse review of the ghost and front-rank
work (02:29Z). Two reviewers found 6 bugs and 8 polish items; he picked all
of them (card 03:18Z, "Everything"; 03:19Z: "Otherwise everything").

Bugs:

1. A dragged frontage was lost on a later plain send or a recruit (the
   send re-derived it). Now marked as dragged (`FRONT_DRAGGED`) and kept
   until a formation pick. Test `a_dragged_frontage_outlives_a_send_and_a_recruit`.
2. A Shift-queued front drag lost its frontage. `Cmd::QueueFront` carries
   it with the queued leg. Test `a_queued_front_takes_its_frontage_when_it_starts`.
3. A ghost pointed into rock drew every place faint, though the soldiers
   stand beside it. The point moves to open ground first. Test
   `a_ghost_in_rock_shows_where_they_stand`.
4. Soldiers stood stuck behind rock. A resting member whose place is in a
   straight walk goes straight to it. Planet 1, 16 ways x 30 cells, 24
   soldiers, members over 3 cells off their place after 60 s, summed: line
   14 to 2, blob 19 to 16, then 0 to 1 a way after the blob search limit
   (next item) went from 4n+16 to 16n+64. Test
   `a_resting_squad_reaches_the_places_its_ghost_showed`.
5. `rest_pick` was slow: 57 ms for a held ghost of a 200-soldier column.
   It now searches only near the blocked places, in the shape's own rank
   grid first: worst under 7 ms, mean 0.2 to 4 ms, over 36 targets each
   for 40, 100 and 200 soldiers (`probe_ghost_cost`, ignored).
6. The route preview restarted its map on every frame of a drag and
   flickered. It keeps the old route drawn until the new one is built.

Polish:

- The front faces to the right of the drag's direction: drag left to right
  and it faces up. Ticks on the ghost's front rank show the way.
- The wheel keeps the count abreast and stretches the rank (it used to
  thin the rank on the same drag), and never zooms while the button is
  held, for any shape.
- A drag longer than the squad can stand abreast spaces it out to fill
  the drag.
- Lines commanded together share one front, each its share by size, an
  empty file between. Filming caught every linked squad going to the last
  part sent (a squad order reaches the whole link); each part now goes by
  `Cmd::PartOrder`, to that squad alone.
- The hints have their own counters, flip left at the screen's right edge,
  and the key card mentions the front drag and the wheel.
- A selected group much longer than wide gets a slim outline along it
  (the smaller of a circle and a capsule), not a circle round empty
  ground. The Y split preview uses the same outlines.

Films (planet 1, zoom 6 then 12, the drag held 0.9 s then let go):
[front-review-line-z6.mp4](front-review-line-z6.mp4) (24 soldiers, a
30-cell drag right to left below them: 12 abreast in two ranks, facing
down), [front-review-pair-z6.mp4](front-review-pair-z6.mp4) (27 split
into two linked lines of 14 and 13, one 60-cell drag: two lines side by
side), [front-review-pair-z12.mp4](front-review-pair-z12.mp4) (15 as 8
and 7, a 28-cell drag); still
[front-review-pair-z6.jpg](front-review-pair-z6.jpg) (the held ghost, and
the two lines 18 s later).

## Forming up over the last stretch (2026-11-30 17:46Z card)

Playing the front drag, Scott found squads walked up in their walking shape
and then moved into position, awkward for a front line; he asked about
starting at 80-90% of the way. A share of the walk starts far off on a long
march (perhaps before a door) and at once on a short one, so the card
offered a distance tied to the formation, and he picked it. A squad sent
with a drag's facing now takes it once the point is half its formation's
width away (12 to 30 cells), if nine in ten of its places there are open
ground, and walks the rest in its full shape, out of any column or
squeeze. Before, a line of 10 sent 20 cells with a quarter-turn facing
turned 0.1 cells out (once it stood); now about 12 cells out
(`a_dragged_line_walks_its_way_and_turns_coming_in`). Film:
[deploy-z6.mp4](deploy-z6.mp4) (planet 1, 24 soldiers walk north-west as a
file and turn into a front facing east over the last stretch).
