# Play log review, 2026-11-30

Scott (11-30 18:45Z, from the planet 2 review): "do a full review of the
logs recording and how threads have used the logs and what info was
missing. How often are threads having to replay my game because the log
doesn't have what they need?"

Page: https://claude.ai/artifact/EnAkmP8NDN6mL6PQJtq1bU (source
`index.html` here).

## Findings

14 times from 11-18 to 11-30 a thread read his play logs for an answer
(from the project's threads and their saved notes; threads from before the
11-27 account move are counted from their notes). 4 found what they needed.
10 found the log short:

- 2 replayed his real game with `LARDER_REPLAY` (11-21 planet 1, drifted at
  8:30; 11-30 planet 2, drifted at 1:57 against 19:06 for real).
- 2 played his seeds with the bot instead (11-18 gun cards, 11-20
  mini-bosses).
- 6 worked it out indirectly or guessed (sound, frame split, bot teacher,
  walls, ceiling time, spends).

Each gap got one log line after the fact (gun cards, raid/boss, sound,
crystals, frames, ceiling, spends, and #1000's cover/held/guarded).

## Added (11-30)

- #1000: `crystals` per crystal `charge/taken/cover/flags`.
- This change: `map` lines once (crystals, larder); `fell` (soldiers by
  cause bitten/burned/starfall, place, squad, nearest mini-boss); `lost`
  (buildings, kind, place); every 10 s `squad` (alive, centre, mean hp,
  order) and `slime` (coarse map from `World::mould_grid_held`, the grid
  the frame readout already summed, never a read-back of its own: Engine's
  condition); on the `t=` line `cap=` and kills by source `by_fire=
  by_turret= by_mortar= by_hunter=` and `lost=`; on `frames` the camera's
  `at=`.
- Cost: about 130 B/s more (8 KB a minute against his 37 KB a minute
  today; his 19-minute planet 2 log was 699 KB), so about 1 MB more on a
  2-hour run. CPU only, once a second or every 10 s; no new GPU work.

## Added second (11-30, after the coordinator's go)

GPU counters in the frame readout (no new read-back): `wstat` words 16-18
running totals of walkers born, starved (or culled) and withered, word 19
specks out (cleared each count), word 15 parents ready; the mould grid
moves from word 16 to 20 (`WSTAT_BYTES` 64 to 80). The readout also copies
the `reached` buffer (256 bytes). The log: `born= starved= withered=` this
second and `ready= specks=` now on `t=`, and `r` on the crystals line.
One atomic per birth, death and speck, in passes that already write.

## Still missing

Each wall's health, burning cells, starfall and core drops and pickups.

## A save to look inside his game

The planet save exists (`Game::save`, `planet.sav` from Main menu, league
`save_at=`): 7.7 MB in about 50 ms on his 1070 (#757, 11-24); the
league's 80 MB and 0.3 s include the bot's memory and lavapipe. What is missing is saves taken while he plays. Options put to
Scott: F9 also saves (recommended), every 3 minutes, both, or none. Saves
stay on his PC.
