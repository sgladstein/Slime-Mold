# Performance (Scott's 12-01 ask)

Scott 12-01 19:21Z: "start a thread to go in depth exploring performance
improvements in our game." 20:40Z: the aim is "overall performance (and how
fast the bot game can run for training)", not bot games beside his play.
Not a lane: a thread that measures, ranks and builds, and sends each change
to the file's owner (mostly Engine and tools).

- Survey: [Reports/perf-survey-2026-12-01](../Reports/perf-survey-2026-12-01/README.md)
  and the doc he reads (linked there).
- Branch: `claude/project-thread-194ged`.

## State (12-01)

- Merged (#1053): `LARDER_COSTS=1` on a league game prints CPU by part
  (`begin_step`, `frame_start`, `frame_finish`, `finish_step`, `gear_turn`
  and the rules' parts), the engine's own submits and workgroups
  (`gpu::runs`), and blocking read-backs by caller (`gpu::read_sites`);
  every league row has `read_wait=` (seconds) and `reads=`.
- PR 2 (open): bot games skip the drawing passes (`gpu::set_no_draw`, set
  by `league.rs` when nothing is filmed; `Engine::draws`); the walls' agar
  is gathered with `Gather::start` and taken the next step (`walls_owed`
  carries a pending gather through a save); the set-cells copy is kept for
  every ask in its tick; `LARDER_COSTS` also prints the engine's record and
  submit times (`gpu::gpu_costs`). Same league rows on planets 4 and 11,
  seed 1, bar timings.
- Next, in order: bursts in one submit a step, each dispatched over its own
  area (`GpuWorld::bursts`, `Engine::burst`, the `hit` pass's bounds:
  Enemy's shader); a step's passes as one compute pass (`record_share`);
  the once-a-second rule jobs spread over the second (`turn.rs`).
- Asked of Engine for the 1070 (queued for when #1053 landed; output to
  curve-out `reports/2026-12-01/perf-1070-<sha8>.txt`): a planet 11 league
  game with `LARDER_COSTS=1`; a 3840 x 2004 bench alone and beside one bot
  game; `passes=8` on planets 11 and 12. The pass shares pick which slime
  pass (sense, trail, scent) to make cheaper for the same results.
- Engine owns the watcher that pauses batch games while he plays; don't
  build a second one.

## Gotchas

- The software GPU's milliseconds are 20-40x the 1070's, and its submits
  run the work, so `frame_start` and `gear_turn` look large there; use its
  shares and counts, not its times.
- On the 1070 about half a late step is not GPU wait (PC rows: planet 11
  10-12 ms a step, ~5 ms of it CPU side); the cloud can't split that.
- A play log's file name says the map (`planet-N`); the run's planet is the
  `log` line's `mission=Planet_K_of_12`.
- PC batch logs (`slime-curve-out/*.log`) are UTF-16 for the waiter logs.
- Every new `Engine`/`GpuWorld` field goes in `snap.rs`'s `snap_fields!`
  lists (buffers, pairs, skip or values) or the build fails.
