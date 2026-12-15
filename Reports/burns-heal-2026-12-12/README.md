# Burns heal in stages (2026-12-12)

Scott's card, 2026-12-12 04:04Z, thread "Make flora a living ecosystem":
**"Burns heal in stages"** ("In play, a burn regrows grass in a minute or
two, then scrub, from the roots; today a burn stays bare all game"), from
the doc [Flora as a living ecosystem](https://claude.ai/artifact/4uc8d4W3Y4BX78Afgrn5jS).

## What changed

- A cell that burns turns **pioneer** (engine.wgsl `fire`: kind word bit 10,
  its old kind kept in bits 8-9). Once its fire is out it greens from its
  roots as young grass (plant words 37-38: at least 0.01 grass, twice the
  pace), not only from the burn's rim, which moved about two cells a minute.
- Young grass **doesn't catch** while it is young: it ages a 255th with
  chance `FLORA_AGE` (0.057) a plant step, full in about 5 minutes (bits
  16-23). So a fresh burn is a firebreak.
- Once full and dense (0.6 of its ceiling) it **turns back** to its old kind
  with chance `Rules::flora_regrow` (0.0074) a plant step beside an unburnt
  cell of that kind, a thirtieth of it elsewhere, so the old plants (grass,
  scrub, jungle) come back from the rim in. The cell marks itself in `plant`
  and the copy pass applies it, so no thread changes a kind its neighbours
  read in that pass.
- The view draws young grass lighter and fresher green with white and yellow
  flowers (`YOUNG_TINT`, the pioneer flush in `flowers_at`), so a burn's age
  reads from the map.
- `set=flora_regrow=0` turns it all off: the plants run exactly as before,
  as the CPU twin test does (GPU only, the owner's card 11-17 19:21Z).

## Pictures

Run 1 planet 1 (the meadow, seed 1), greedy squad, a fire lit at 0:10
(`light=10,24,72,6`), centre 60,140, zoom 6. Today's main on the left.

| File | What to see |
|---|---|
| [burn-timelapse.mp4](burn-timelapse.mp4) | Every 10 s from 0:10 to 7:00 at 4 frames a second |
| [burn-1min.jpg](burn-1min.jpg) | The fire spreading: the same on both |
| [burn-2min.jpg](burn-2min.jpg) | The first burn greening on the right |
| [burn-3min.jpg](burn-3min.jpg) | Young grass and flowers over the burn; today bare ash |
| [burn-5min.jpg](burn-5min.jpg) | Today: ash with fronts still burning. New: green, almost no flame |
| [burn-7min.jpg](burn-7min.jpg) | Today: ash everywhere. New: green, and fire running back over the oldest regrowth |

## Tried and dropped

- **The kill ground blooms** (the second half of the recommended option):
  the kills' dread laid a nutrient that lifted the plants' ceiling and pace
  and drew fed ground deeper green. Frames at 2:30 and 3:30 were the same
  with it and without: the slime dies on bare ground round the crystals.
- **No hold**: the rim turned back within a minute and the meadow that came
  back caught from the fire's last embers, more flame at 3:00 than today. A
  3-minute hold (0.094) let fronts run back from 5:00. Both in
  `Reports/dead-ends.md`.

## Cost

No new pass: a few more reads and writes of the cell's own kind word in
`plant` and `fire` (which run every plant step), and the view reads the kind
word it already read. Not timed on the 1070.
