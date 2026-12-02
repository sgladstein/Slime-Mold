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
- Merged (#1057): a step's passes recorded as one compute pass when
  untimed (`Engine::record_share`): recording 0.64-0.80 to 0.34-0.37 ms a
  step on the cloud CPU, same league games on planets 4 and 11.
- PR #1059: the trail pass runs a workgroup a 16 x 16 tile (`TRAIL_TILE`
  in engine.wgsl; `tiles` in `tick_passes`): each cell's value after the
  deposit is worked out once for the tile and its rim into workgroup
  memory, and each cell sums its 3 x 3 from there in the same order with
  the same terms (Enemy agreed 12-01, asking that the why-comments and the
  germ and alarm terms stay as they read). On the 1070 (Engine's runs,
  curve-out `reports/2026-12-01/perf-1070-tile-*.txt`): trail 0.620 to
  0.492 ms a step on planet 11, 1.158 to 0.842 on planet 12; the same
  planet 11 league rows. Same league rows in the cloud on planets 4, 11
  and 12; GPU twin tests green. The news spread (`nspread`, `nab`) tiled
  the same way was even on planet 11 and slower on planet 12 (sparse news),
  so it stays a thread a cell (comment at `nturn`).
  `LARDER_COSTS=gpu` on a league game also prints the GPU time of a
  step's ticks (timestamps; `Stamps::ticks_only` with no drawing). On the
  1070, planet 11 with #1059: ticks 3.79 ms a step against a 4.24 ms wait,
  so the bursts, tools and readout are under 0.5 ms; the ticks are the
  lever.
- Why the GPU: paired planet 11 games on the 1070 ran 2 steps in 9.2 ms
  against a GPU that needs 4.4 ms a step, so pairs are nearly GPU-bound
  (96% busy) and training throughput moves with the GPU's ms a step; the
  read waits inside a paired step cost little throughput, as the other
  game's frame fills the GPU meanwhile.
- Next: `sense` (21% of planet 11's GPU step, 9% of 12's) and `scent`
  (14%, 18%; near a streaming pass already: its 3 x 3 reads are plain
  loads, its cost the counters it clears), each for the same results, timed
  on the 1070 through Engine (`passes=8` on planets 11 and 12, main and the
  branch). The bursts' `hit` and `kill` in one pass a step are worth at
  most part of the 0.45 ms above.
- Small, not built: `grid_now` (larder_world.rs) read the whole of `occ`
  back 102 times in a 60 s planet 11 bot game on the 1070 (about 1 ms
  each): asks at a square that is not a multiple of the summed one move it
  and miss. Summing on the GPU and reading the small grid would give the
  same numbers.
- The 1070 runs so far are on curve-out, `reports/2026-12-01/perf-1070-*.txt`
  (the survey quotes them); ask Engine for more, with both builds' shas.
- Engine owns the watcher that pauses batch games while he plays; don't
  build a second one.
- The once-a-second rule jobs spread over the second (`turn.rs`) would
  smooth the window's frames, not bot throughput; not started.

## Gotchas

- The software GPU's milliseconds are 20-40x the 1070's, and its submits
  run the work, so `frame_start` and `gear_turn` look large there; use its
  shares and counts, not its times.
- A pass made cheaper on the GPU's memory can read slower on the software
  GPU: there atomics are plain cached loads and a `workgroupBarrier` costs
  (trail tiled: 13.2 to 13.8 ms a run on planet 11 there, 21% faster on
  the 1070). Check same results in the cloud; time on the 1070.
- On the 1070 about half a late step is not GPU wait (PC rows: planet 11
  10-12 ms a step, ~5 ms of it CPU side); the cloud can't split that.
- A play log's file name says the map (`planet-N`); the run's planet is the
  `log` line's `mission=Planet_K_of_12`.
- PC batch logs (`slime-curve-out/*.log`) are UTF-16 for the waiter logs.
- Every new `Engine`/`GpuWorld` field goes in `snap.rs`'s `snap_fields!`
  lists (buffers, pairs, skip or values) or the build fails.
