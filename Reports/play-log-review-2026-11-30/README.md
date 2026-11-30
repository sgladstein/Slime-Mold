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

## Still missing (not built)

Enemy's GPU counters each second (births, deaths, parents ready, scouts
out), per crystal `reached`, each wall's health, burning cells, starfall
and core drops and pickups, and a mid-planet save (the only real end to
replays). Costs and reasons are on the page.
