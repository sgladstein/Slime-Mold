# The Sprawler's strikes: the slime-fight roadmap's phase 3, first slime (2026-12-09/10)

Thread "Find what makes slime fights fun", the slime-fight roadmap's phase 3
([roadmap doc](https://claude.ai/artifact/SHcFpGXvM7UDmRzGB7ETLQ), *Phase 3,
first slime: the Sprawler*). Phase 3 gives every slime an attack from its
own body, as the Drifter's biting front (#1251) did on planet 1, in the
roadmap's order (Sprawler, Trunk, Swarmer, Sporer, Sleeper, Grudge, Dozer).
The owner picked "Leave pace, start phase 3" at 12-09 22:20Z.

Lab branch `claude/phase3-sprawler-lab-1796854961` (draft PR #1265, never
merged; its engine diff is `lab-phase3.diff` here). Predictions and scores,
each written before its run: `research/slime-model/predictions.md`, 12-09
23:1xZ and 23:4xZ. Games: `batch1-games.txt`, `batch2-games.txt` (the job
logs' `ARMS` rows and the play logs' `PLOG` lines), read with
`python3 research/fun/arms_phase3.py now,slow100 Reports/phase3-sprawler-2026-12-10/batch*-games.txt`.

**In short:** planet 2 had no attack that worked. The bot lost no soldier
on 8 of 8 maps, and the Drifter's front, switched on there, never fired.
Two lab keys let the Sprawler's threads ripen a muster where they smell
the squad. The best form (`slow100`) bit soldiers on 4 of 8 maps and wiped
1 squad, with strikes of 56-1,287 walkers from 2-3 places. It misses the
pre-registered line "first strike at 0:45 or later on 6 of 8" by one map.
Faster forms wiped 5 of 8 squads by 0:20-1:30.

## Planet 2 today

8 maps (run seeds 1-6, 1796057728, 1796057729), 300 s, the run bot
(`scripts/run-bot-plan.txt`), GitHub's runners (they replay a game
exactly). The bot won 5 by 2:06-4:02 and left 3 open at 5:00, bitten 0
times. The raid timer's raids run up a thread to a pump and are shot down.

The Drifter's front as it is (`set=front=60` on planet 2, cloud GPU, 3
maps) fired no wave. Two reasons:

1. A thread is one cell wide. With the muster spreading 0.1 of the way to
   its 3 x 3 mean a step, a thread cell leaks its muster sideways faster
   than it fills: its level settles near the lay over the leak (about
   factor / 15 to factor / 25), under the 0.9 line.
2. The squad clears slime about 80 dish cells round itself, so a smell
   reach of 75 cells (the first pilots) touched no slime at all. The
   reach has to be about 150.

## The lab keys

- `muster_smell`, `muster_smell_r`: a cell holding a walker beside an empty
  cell lays `muster_lay` x smell x the nearest smelling unit's closeness
  (1 - distance / R). Without the empty-cell gate, the packed home disc
  near a landing fired 2,800 walkers at 0:16 and wiped seed 1's squad.
- `muster_fed`: a walker fires from this share of the birth line (thread
  walkers are rarely at the line); only a walker at the line marks its cell
  fed, as before.
- `mass_spread`: the holders' mass spreads on its own (0 = the muster's),
  so a muster kept on its cell does not make each holder lunge on arrival.
- `muster_fire`: the muster x max(0, 1 - alarm / muster_fire). The
  Sprawler's fire lays 50 alarm where it burns, but so does every shot
  that hits (`squad::SHOT_ALARM`), so this is "alarm burns the muster", not
  fire alone.

Lab-only counters (`LABMU` lines with `LAB_FRONT=1`): the cells over the
muster's line and over a third of it, summed over the steps.

## Batch 1 (run 48428130135): the muster fills in seconds

Common: `set=front=40 muster_fed=0.3 muster_q=0.9 muster_spread=0.02
muster_smell_r=150`. strike: smell 20, `call_keep` 0.8 (the go call stays
local), mass 0.7. strong: smell 30, call 0.9, mass 1.0. fire: strike with
`muster_fire` 50.

| arm | wiped | maps with a soldier bitten | bitten | strikes | first strike | sizes |
|---|---|---|---|---|---|---|
| now | 0 of 8 | 0 | 0 | 0 | none | none |
| strike | 5 | 7 | 71 | 16 | 0:20-0:26 on 5 maps, 66-88 s on 3 | 57-4,318 |
| strong | 4 | 6 | 61 | 10 | 0:17-0:21 on 4 | 388-2,580 |
| fire | 2 | 5 | 50 | 10 | later on 3 maps (116, 192, 117 s) | 104-1,440 |

A thread near a landing squad ripens in about 3 s (factor up to 21 over a
40 s muster), and most of a ripe area fires together: one strike of
hundreds to thousands of walkers, and 400 lunging walkers kill a planet 2
squad (6-12 soldiers in the first two minutes).

## Batch 2 (run 48434030621): the muster stays on its cell

slow: `set=front=150 muster_spread=0 mass_spread=0.1 muster_fed=0.1
mass_go=0.5`, smell 20 over 150, call 0.8. slowfire: slow with
`muster_fire` 50. slow100: slow at `set=front=100`. firesmall: batch 1's
fire arm with mass 0.4 and `lunge_bite` 2.

| arm | wiped | maps bitten | bitten | first strike 0:45 or later | first strikes (s) | sizes | 2+ places |
|---|---|---|---|---|---|---|---|
| slow | 1 | 3 | 42 | 3 of 6 | 34, 110, 64, 43, 34, 172 | 66-718 | 2 of 3 games |
| slowfire | 1 | 2 | 20 | 3 of 5 | 40, 115, 42, 206, 260 | 83-1,514 | 1 of 4 |
| slow100 | 1 | 4 | 56 | 5 of 8 | 25, 109, 54, 29, 29, 47, 118, 137 | 56-1,287 | 3 of 4 |
| firesmall | 3 | 6 | 47 | 3 of 8 | 17-21 on 5 maps; 48, 67, 100 | 52-3,653 | 1 of 3 |

Kept on its cell, a thread ripens by how long it has smelled the squad,
so the nearest threads go first and strikes come one patch at a time.
slow100 comes closest to the land line (at most 1 wipe, first strike at
0:45 or later on 6 maps, bites on 3 or more, 2+ places in half the
multi-strike games): it misses the first-strike part by one map. Its
three early strikes came at 0:25-0:29 where the squad landed beside
threads; one of them bit nobody. Alarm burning the muster halves the
bites (slowfire 20 against slow's 42) and wipes the same. A lower mass
line alone (firesmall) does not make strikes small, because the whole ripe
area still goes at once. Slime at 5:00 could be compared on only one or two
maps (most games end before), so that part of the pass line is not met or
failed.

## Pictures

- `p2-map4-slow100-1m36-1m56.jpg`: planet 2 map 4, slow100 on the cloud
  GPU (it does not replay GitHub's games), 1:36 to 1:56. A thread from the
  home body reaches the squad on its crystal and lunges down it.
- `p2-map28-batch1-strike-1m00-2m20.mp4`: map 1796057728, batch 1's strike
  arm on the cloud GPU, 1:00 to 2:20 at a frame every 2 s: thin fingers of
  lunging slime reach for the squad.

## Next

A card to the owner (12-10 ~00:15Z): land slow100 as the Sprawler's
front in place of its raid timer (recommended; the raid timer stays the
Experiments choice), one more lab round on the early strikes and fire, a
slow snare instead, or leave planet 2 and design the Trunk's front.
