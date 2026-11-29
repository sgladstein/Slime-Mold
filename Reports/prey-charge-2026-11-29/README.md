# The slime charges what it smells (2026-11-29)

The owner, 11-29 07:14Z, after playing the Prey trail switch: "I like the
prey trail concept. It was fun/cool watching the scent trail follow me and
fade. 1) I didn't really feel like it made a huge difference when some
slime smelled me. so if it doesn't signficantly impact the slime behavior
then it is pointless." At 07:45Z he picked "It charges you" on the card
"Pick how the slime should react when it smells you". He turned down "The
body closes in from all sides" and "Just a stronger pull". His second point
(other looks for the trail) went to its own thread.

## Why the trail did little

A walker that smelled the trail leaned up it with the hunt's weight
(`prey_w` = `hunt_pull`), clamped to the sensor's reach, as the hunt's
own lean is. It took the hunt's place (`on_prey` turns the hunt's lean
off), and the hunt's map already pointed at the same squad. So smelling
swapped one nudge for another of the same size and the same aim. In 144
games no win changed (`Reports/smell-experiment-2026-11-28/`). On step 1
(planet 1) `hunt_pull` is 0, so there the trail changed nothing at all.

## What was built (`engine.wgsl` `prey_charge_to`, in `panic_to` after raids)

- A walker standing on the trail (over `prey_floor`) bolts for the nearest
  soldier that lays it, within `prey_reach` (30 dish cells), at
  `prey_charge` (2) of its pace, down the units' walking distance as a
  surge does.
- A walker whose slime heard the news fresher than `prey_fresh` (1 s of
  its age and its hops together, so within about that many fine steps of
  slime from where it was smelled) charges at `prey_rally` (1.5), if its
  draw is under `prey_share` (0.5).
- The trail is eaten where the charge runs over it, and the news ages a
  step a hop, so the charge ends where the smell does. It runs on every
  planet, with or without the hunt's pull.
- The switch `prey` now sets `prey_charge=2 prey_rally=1.5` beside
  `prey_life=2 prey_news=5`. Engine Params 1328 to 1344 bytes. No CPU twin.

## Games (cloud, llvmpipe; planet 2, run seeds 1, 3, 4, 5, 6)

The run bot's rush plan (`league=2:SEED:0
plan=bot,want=torch.standard|rush,aim=6,cards=0`) and its kite plan (the
same with `kite=0.8`), in three arms: `off` (today's game), `prey`
(`prey_life=2 prey_news=5`, the switch as merged in #942) and `charge`
(`try=prey`, the switch with the charge). Measures: wins, and the seconds
until the squad was wiped. Soldiers lost is the whole squad in nearly every
lost game, so it does not separate the arms. Rows: `raw/rows.txt`.

| Plan, seed | off | prey | charge |
|---|---|---|---|
| rush 1 | won 360 s | won 438 s | lost 20 s |
| rush 3 | lost 98 s | won 148 s | lost 38 s |
| rush 4 | lost 72 s | lost 45 s | lost 34 s |
| rush 5 | lost 40 s | lost 42 s | lost 34 s |
| rush 6 | lost 21 s | lost 30 s | lost 17 s |
| kite 1 | lost 151 s | lost 193 s | lost 145 s |
| kite 3 | won 168 s (7 lost) | won 170 s (6 lost) | won 159 s (9 lost) |
| kite 4 | won 402 s | lost 138 s | lost 113 s |
| kite 5 | lost 139 s | lost 138 s | lost 75 s |
| kite 6 | lost 171 s | lost 138 s | lost 77 s |

Against `off`, `charge` was harder on all 10 pairs: two wins became
losses (rush 1, kite 4), seven losses came sooner, and kite 3 was won by
both with 9 soldiers lost against 7 (sign test, 10 of 10, p 0.002). Wins:
3 of 10 off, 3 prey, 1 charge. `prey` against `off` changed nothing
steady (one win gained, rush 3, and one lost, kite 4).

Main's bots already lose planet 2 most of the time (11-29 build: soldiers
70 health, recruits train 6 s), so these are bot games on a hard planet,
not a balance finding. The switch stays off by default.

## Clips

`off-vs-charge-z6.mp4`: planet 2, run seed 6, greedy hand, 8 to 20 s at
half-second frames, zoom 6, off on the left and charge on the right. From
about 12 s the body to the squad's right streams in along the trail and
piles on the squad; off, it reaches the squad more thinly. The page:
`index.html` (`Reports/pages.md`).
