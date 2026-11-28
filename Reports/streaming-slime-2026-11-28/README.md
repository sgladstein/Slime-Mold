# Streaming slime: lanes inside a packed body (Enemy, 2026-11-28)

The veins prototype for the Look lane (the owner, 11-28 08:26Z: "Land it,
then real veins. But the real veins is just a prototype or experimental
option. It doesnt default to on"). Switch `stream` (Experiments tab,
`try=stream`): `stream=6 stream_lanes=3`, off by default.

## The measure

`LARDER_FLOW=1` with `sort=off` (the walker sort reorders slots) prints a
flow line each game second for walkers in 4 x 4 fine-cell blocks at
least 15 full:

- *moved*: the share that moved a cell or more in the second;
- *coherence*: how much the moves in a block run one way (|sum| over the
  summed lengths), against a random walk's (*random*), and the same for
  each side (slot parity) apart;
- *same side*: of the walkers' right and lower neighbours, the share on
  the same side (0.5 mixed, 1 fully sorted).

The Trunk, run seed 2 step 3, 19 soldiers standing at the landing
(`hand=hold@20 bank=6000`), lavapipe, 0:58 to 1:00, one game each.

| Arm | moved | coherence (random) | each side | same side | slime at 1:00 |
|---|---|---|---|---|---|
| off | 44-47% | 0.39-0.46 (0.34) | 0.49-0.53 | 0.50 | 26,681 |
| `stream=6` (on main, #919) | 44-45% | 0.32 (0.35) | 0.39 | 0.71 | 26,681 |
| lean down the scent, `stream=50` | | 0.31-0.34 (0.34) | 0.39 | 0.72 | |
| + lanes (`stream_lanes=1`) | | 0.33 (0.34) | 0.39 | 0.77 | |
| + room (`2`) | 58-68% | 0.29-0.34 (0.27) | 0.36-0.38 | 0.76-0.78 | 28,676-30,352 |
| + steer (`3`, the switch) | 36-38% | **0.45 (0.28)** | 0.49 | **0.86** | 28,074 |

What each step found:

1. **`stream` alone** (half the packed walkers lean in, half out, and two
   blocked walkers facing each other swap cells): more walkers move, but
   the two halves swap through each other, so a block's moves cancel.
   Its lean read the far smell (`food_dist`), whose blocks are 8 cells
   wide and flat inside one, so most packed walkers had no lean at all
   (a lean of 6 or 200 changed nothing). It now reads the crystals'
   scent where the walker stands.
2. **Lanes**: the outgoing half reads its smell turned over and lays no
   trail, so it keeps off the ridges the incoming half lays. The halves
   sort (0.77), but sorted blocks of one side jam: a walker can only swap
   with one going the other way.
3. **Room**: a packed streaming walker may step into a cell one over the
   crowd, so a stream leaves holes. More walkers move, but in random
   directions: a blocked walker takes a random new heading, and the lean
   only nudges the next one. The freed cells fill with births (+2,000 to
   +3,700 walkers at 1:00).
4. **Steer**: a packed streaming walker heads straight up or down the
   scent, within half a turn step. Blocks now flow one way (0.45 against
   0.28) and the halves sort into lanes (0.86).

## With the walker sort on (the game's default)

The first cut (#934) took a walker's side from its slot's parity, and was
measured with `sort=off`. The Look lane found that the walker sort
(`sort=tile`, on in the game) reorders the slots once a game second, so
every walker drew a new side each second: same-side neighbours 0.49 with
the sort on. Two fixes:

- **The side is now the walker's own** (engine.wgsl `SIDE_SET`,
  `SIDE_OUT`): two bits of the slot's word, which the sort carries with
  the walker, set at random the first time a walker is packed. The
  heading as the side was tried first and dropped: a blocked walker's new
  heading flips it, and same-side neighbours fell to 0.50 with the sort
  on or off.
- **A blocked streaming walker keeps its steered heading** (the Look
  lane's ask): the view reads each walker's heading for the veins, and a
  blocked walker's random new heading made speckle.

The same game, 0:58 to 1:00 (the flow line now reads the side from the
word):

| Arm | moved | coherence (random) | same side |
|---|---|---|---|
| sort on (default), switch on | (slots change walkers) | (meaningless) | **0.82-0.83** |
| `sort=off`, switch on | 25-26% | 0.42-0.45 (0.30) | 0.83 |

## What shows

At zoom 12 the body's surface goes from even bumps to streaks running
along the scent (`zoom12-stills.jpg`, top off, bottom on; clips
`zoom12-off.mp4`, `zoom12-lanes.mp4`, and zoom 6 the same). The lanes are
a few cells wide, so the body does not open into tubes with bare ground
between: it stays packed, with the incoming half's trail ridges as the
lanes. `flowmap.png` shows the block flow off and on.

For the Look lane, the heading is in data the view already has: up the
crystals' scent on the incoming lanes, which are the trail's ridges
(only the incoming half lays trail), and down it in the troughs between.

Frame cost: a packed streaming walker reads its 3 x 3 occupancy and four
scent samples a step, every step; not timed (no GPU here).
