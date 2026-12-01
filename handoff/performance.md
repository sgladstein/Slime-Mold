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
- Merged (#1054): bot games skip the drawing passes (`gpu::set_no_draw`, set
  by `league.rs` when nothing is filmed; `Engine::draws`); the walls' agar
  is gathered with `Gather::start` and taken the next step (`walls_owed`
  carries a pending gather through a save); the set-cells copy is kept for
  every ask in its tick; `LARDER_COSTS` also prints the engine's record and
  submit times (`gpu::gpu_costs`). Same league rows on planets 4 and 11,
  seed 1, bar timings.
- PR 3 (open): a step's passes recorded as one compute pass when untimed
  (`Engine::record_share`): recording 0.64-0.80 to 0.34-0.37 ms a step on
  the cloud CPU, same league games on planets 4 and 11.
- Tried and held: tool passes gathered into one submit a call
  (`Engine::begin_tools`, every Engine write through `put`): planet 11
  4.40 runs a step in 3.75 submits, planet 4 4.26 in 4.19 (most calls are
  one pass). Patch in the shared folder, `perf/tool-gathering-wip.patch`;
  worth a gear_turn-wide gathering only if the 1070's submit is costly.
- Next: read the 1070 runs (below); then the slime pass with the biggest
  1070 share, same results; the once-a-second rule jobs spread over the
  second (`turn.rs`; smooths the window's frames, not bot throughput).
- Asked of Engine for the 1070 (output to curve-out
  `reports/2026-12-01/perf-1070-*.txt`): a planet 11 league game with
  `LARDER_COSTS=1` on #1053 and again after #1054; two of them at once
  (seeds 1 and 2, `-pair-`); a 3840 x 2004 bench alone and beside one bot
  game; `passes=8` on planets 11 and 12. PC rows: a paired planet 11 game
  spends 12.1 ms a step outside the frame wait against 5.1 alone, so
  reads and submits inside a step may cost most when games share the GPU.
  The pass shares pick which slime pass (sense, trail, scent) to make
  cheaper for the same results.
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
