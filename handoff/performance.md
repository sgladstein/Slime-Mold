# Performance (Scott's 12-01 ask)

Scott 12-01 19:21Z: "start a thread to go in depth exploring performance
improvements in our game." Not a lane: a thread that measures, ranks and
builds, and sends each change to the file's owner (mostly Engine and tools).

- Survey: [Reports/perf-survey-2026-12-01](../Reports/perf-survey-2026-12-01/README.md)
  and the doc he reads (linked there).
- Branch: `claude/project-thread-194ged`.

## State (12-01)

- The measuring tools (first pull request): `LARDER_COSTS=1` on a league
  game prints CPU by part (`begin_step`, `frame_start`, `frame_finish`,
  `finish_step`, `gear_turn` and the rules' parts), the engine's own
  submits and workgroups (`gpu::runs`), and blocking read-backs by caller
  (`gpu::read_sites`); every league row has `read_wait=` (seconds) and
  `reads=`.
- Next, in order: batch games pause while he plays (a watcher in
  `scripts/`, run on the PC by Engine); the walls' agar read with the
  step's read-out and the grid summed from landing (`gpu/larder_world.rs`);
  the once-a-second rule jobs spread over the second (`turn.rs`).
- Asked of Engine for the 1070: a planet 11 league game with
  `LARDER_COSTS=1`; a 3840 x 2004 bench alone and beside one bot game;
  `passes=8` on planets 11 and 12.

## Gotchas

- The software GPU's milliseconds are 20-40x the 1070's, and its submits
  block, so `frame_start` and `gear_turn` look large there; use its shares
  and counts, not its times.
- A play log's file name says the map (`planet-N`); the run's planet is the
  `log` line's `mission=Planet_K_of_12`.
- PC batch logs (`slime-curve-out/*.log`) are UTF-16 for the waiter logs.
