# Performance survey, 2026-12-01

Scott 12-01 19:21Z: "start a thread to go in depth exploring performance
improvements in our game." The survey as he reads it:
[Performance survey: 4K frames and late planets](https://claude.ai/artifact/JknArix16ERoAdN2D4q1NR).
This file keeps its numbers and how they were taken. The 1070 runs it asks
for are listed at the end.

## 1. Why his 4K frames got worse after 11-30 evening

Bot games from the PC's batches ran on his GPU while he played. Slow
seconds are a play log's seconds whose frame p95 was over 20 ms (a missed
60 Hz refresh), at 3840 x 2004. Batch state from the PC's
`slime-curve-out/run-nolearn.log` and `run-explore2.log` ("waiting: the
owner is playing" lines, rows between them).

| Session (UTC) | Run's planet | Build | Seconds | Slow seconds | Bot game |
|---|---|---|---|---|---|
| 11-30 16:55 | 1 | 4026 | 218 | 0% | no (runner waiting) |
| 11-30 17:11 | 2 | 4026 | 1146 | 0% | no |
| 11-30 19:42 | 1 | 4048 | 278 | 0% | no |
| 11-30 19:51 | 2 | 4048 | 66 | 0% | no |
| 11-30 19:56 | 1 | 4048 | 304 | 0% | no |
| 11-30 20:08 | 2 | 4048 | 78 | 0% | no |
| 11-30 20:19 | 2 | 4070 | 77 | 1% | no |
| 11-30 20:22 | 1 | 4070 | 242 | 0% | no |
| 11-30 22:30 | 1 | 4110 | 214 | 58% | yes: a planet 12 game until 22:44 |
| 11-30 22:37 | 2 | 4110 | 227 | 62% | yes |
| 11-30 22:44 | 3 | 4110 | 102 | 39% | first 45 s |
| 12-01 01:41 | 3 (Trunk) | 4127 | 549 | 13% | no |
| 12-01 04:18 | Endless | 4150 | 1728 | 99% | yes: a 42 min planet 11 game until 04:42 |
| 12-01 04:44 | 4 | 4150 | 164 | 100% | not in the logs read (explore2b ran that morning) |
| 12-01 04:51 | 5 | 4150 | 467 | 46% | not in the logs read |
| 12-01 15:10 | Endless | 4185 | 546 | 20% | not in the logs read |

`pc-curve.ps1`'s `Busy()` stops only the *start* of the next game while the
owner's `larder-world.exe` runs; one already running carries on, and late
planets take 20 to 42 minutes a game. With a bot game running, World detail
(Auto) drops from 50% to 40%. Play-log file names say `planet-N` for the
map; the run's planet is the `log` line's `mission=Planet_K_of_12`.

Not the code: on the software GPU at 3840 x 2004 (`bench=20 run=1:2
mode=squads hand=strat:rush,aim=6 screen=3840x2004 detail=50 fps=30`), build 4070 (3e8c00e), 4110 (9fb6c7c) and main ran a frame in
370, 386 and 365 ms at the median, within run-to-run noise.

## 2. Where a late step's time goes

Software GPU (lavapipe, the cloud), main at 64be342. Its milliseconds are
20 to 40 times the 1070's; its shares and counts carry over.

GPU passes, `larder-world bench=2 run=1:11 mode=squads hand=idle screen=320x200 passes=8`
(1024 x 640 cells, 237,758 walkers; one step of two engine ticks, each pass
timed alone, median of 8 steps; 161 ms a step in all):

| Pass | ms a step | Share |
|---|---|---|
| sense | 55.6 | 34% |
| trail | 23.9 | 15% |
| scent | 14.1 | 9% |
| walk | 8.0 | 5% |
| esum | 6.2 | 4% |
| capcount | 5.4 | 3% |
| egain | 5.4 | 3% |
| draw | 5.2 | 3% |
| ripen | 5.0 | 3% |
| life | 4.9 | 3% |
| ngather | 4.4 | 3% |
| nhear | 4.0 | 2% |
| 14 others | 19.1 | 12% |

CPU by part and blocking reads, `LARDER_COSTS=1 larder-world
league=11:1:60:fair plan=bot` (and `league=6:1:120:fair`), new in this
survey's first pull request:

- The rules' own CPU: 1 to 2 ms a step (planet 11: trample 0.18, squad
  turn 0.13, pump maps 0.06 a step). Once a game second seven jobs land on
  one step: bosses 2.2 ms, hunt 1.5, unit paths 1.3, food paths 0.7,
  ceiling 0.2, heart 0.1, origin 0.1 (planet 11 means; planet 6: 1.1,
  0.6, 0.6, 0.3, 0.2, 0.1, 0.1).
- Blocking reads, planet 11, 60 s: 420 (7 a second), 241 ms waited.

  | Caller | What | Calls | ms |
  |---|---|---|---|
  | `gpu/larder_world.rs:800` | walls' agar, when the broken count moves | 128 | 75.5 |
  | `gpu/larder_world.rs:575` | `grid_now`: the whole `occ` buffer, when the GPU's summed grid is not there | 101 | 77.5 |
  | `gpu/mod.rs:3720` | `read_snaps`: a burst's struck walkers | 265 | 40.4 |
  | `gpu/mod.rs:4504`, `3481`, `4483-4` | at landing, once each | 4 | 48.0 |

  Idle bench, planet 11, 2 game s: walls read 75 times, `grid_now` 63 (the
  first game second, before the GPU's sum of the asked square arrives).
- The gun cards' bursts (`Engine::run` from `bursts`, `discs`): planet 11
  5.0 submits a step and 13,374 workgroups against 74,784 for the step's
  two ticks (52 passes); planet 6 6.0 and 5,384 against 27,288.
- 1070, from the PC's bot rows (`t_step`, `gpu_wait` by ticks): 6 ms a
  tick on planets 5-8, 9.2 on 10, 12.2 on 11 (6.8 not GPU wait), 15.4 on 12
  (7.7).

## 3. Ranked opportunities

1. Pause batch games while his game is open (suspend, resume on close):
   back to the 0-1% sessions. Engine's scripts.
2. Walls' agar with the step's own read-out instead of `Gather::read`.
3. The slime grid summed on the GPU from landing (no first-second `grid_now`).
4. The once-a-second rule jobs spread over the second's steps.
5. Bursts dispatched over their own area, inside the step's submit.
6. Burst snaps read a step later, with the step's read-out.
7. sense, trail, scent: the 1070's own shares first; any cut changes the slime (Enemy).
8. No `draw` pass in headless games (about 3% of GPU in batches).

## 4. Asked of the 1070 (through Engine)

1. One planet 11 bot game with `LARDER_COSTS=1`.
2. A 3840 x 2004 frame bench alone, then with one bot game beside it.
3. `passes=8` on planets 11 and 12.
4. After items 2 to 4 land, the window's longest late-planet step against today's.
