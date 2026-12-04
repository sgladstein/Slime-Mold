# The slime runs downhill (2026-12-04)

Scott's card at 07:00Z, "Should real height change play, or only how
planets look for now?": "Change play too" (slower uphill and farther sight
for the squad, slime that runs downhill). This is the slime's half, the
Enemy lane's, on the height field of #1171. Page:
[Slime Runs Downhill](https://claude.ai/artifact/A1RkVN6PRp5qvemmdvoEdM) (copy:
`index.html`, `clips/` and the still here). Software Vulkan in the cloud:
looks and counts only, no GPU timing.

## What is built

- **The height in the engine.** `world_data` puts `BigDish::elev` (65535 =
  64 fine cells) in the ground word's bits 16-31 (`GROUND_ELEV_SHIFT`,
  free until now); `engine.wgsl` `elev_at` reads it. A flat or designed
  map's word is unchanged.
- **The way down** (`downhill_at`): the land's fall per fine cell from its
  height 2 fine cells either side, so the generator's terrace banks read as
  one slope. Rock, a wall or the dish's edge reads as the walker's own
  height, so a cliff it cannot enter neither pushes nor pulls it; deep water
  lies low and is open to the read, so the slime runs to a river's bank and
  stops there (`deep_shut`).
- **The lean** (`downhill`, 1): a calm walker outside a mini-boss adds
  `downhill` x the fall over its sensor's reach to each sensor's reading, in
  fine cells, as the far smell and the lure count cells nearer. The body
  pours out of its rock bowls and down the valleys, and climbs only up a
  strong trail or scent.
- **The pace** (`downhill_pace`, 1.5): every walker's step, calm, raiding or
  charging, x 1 + `downhill_pace` x the fall per cell along its heading,
  from 0.5 (`DOWN_SLOW`) to 1.6 (`DOWN_FAST`), never past 1.5 cells (the
  crust's cap, so no step skips thin rock). Slime toils up a bank at half
  pace and pours down it.
- On by default (`gpu::DOWNHILL`, `DOWNHILL_PACE`; keys `downhill=`,
  `downhill_pace=`, 0 off); both are sent as 0 on a dish with no height.
  GPU only (the owner's card, 11-17 19:21Z: no CPU twin).
- Test `the_slime_runs_downhill`: the river map's east bank tilted a
  quarter cell a cell; after 10 s the slime's middle (4,000 walkers) moves
  downhill against both off by 8.8 cells with the lean alone, 1.3 with the
  pace alone, 10.0 with both, its mean height 2.5 fine cells lower; a flat
  map runs the same to the bit on or off.

## Numbers (idle squad, on against off, same game)

Mean height under the living walkers, fine cells (the open ground's mean in
brackets), and walkers:

| Game | t | On | Off | Walkers on / off |
|---|---|---|---|---|
| `map=planet:4:1` (river valley) | 90 s | 14.59 | 16.24 (13.60) | 26,915 / 25,776 |
| | 180 s | 13.04 | 14.48 | 34,317 / 32,337 |
| `run=1796057740:2` | 120 s | 8.50 | 9.68 (9.32) | 14,838 / 15,366 |
| | 240 s | 8.35 | 9.25 | 21,591 / 21,839 |
| `run=1796057740:6` | 120 s | 14.08 | 14.70 (14.67) | 51,321 / 51,927 |
| | 240 s | 13.48 | 14.17 | 72,093 / 74,586 |

Every slime still grows when left alone (the 12-01 rule): sizes within 3%
of off on the run steps, 6% bigger on the river valley. The wind twist's
push starved the Sprawler (`Reports/dead-ends.md`, 12-01) because it pushed
every walker one way across the whole map; the land's fall is local and
ends in a valley with food in it.

Smoke, greedy hand, run 1796057740, on against off: step 1 at 7:00 neither
ended, slime 9,870 against 9,291, soldiers 45 against 46, kills 28,410
against 31,370; step 4 wiped the greedy squad at 15 s on and 14 s off (the
same with it off, so not this change). No soft lock, no early end.

## Frame cost

The sense pass reads 5 ground words and 4 agar words more a walker a step
and does about 30 more operations, only on a planet with height. Not timed
here (software Vulkan); the next 1070 batch (Engine and tools) times it.

## How it was measured

`raw/hill-probe.patch` (not in the game): `LARDER_HILL=1` prints the
living walkers' mean height each game second in `headless.rs`. Off is
`downhill=0 downhill_pace=0`. Clips: `map=planet:4:1 hand=idle`, 40 to 80 s
every half second, the whole map and `centre=240,250,6` / `250,265,12`,
put side by side by `raw/compose.py`.
