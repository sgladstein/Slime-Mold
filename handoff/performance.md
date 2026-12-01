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
- PR 4 (open): the trail pass and the food news' spread turns (`nspread`,
  `nab`, `nba`) run a workgroup a 16 x 16 tile (`TRAIL_TILE` in
  engine.wgsl; `tiles` in `tick_passes`): each cell's value after the
  deposit (or its news) is worked out once for the tile and its rim into
  workgroup memory, and each cell sums its 3 x 3 from there in the same
  order with the same terms (Enemy agreed 12-01, asking that the
  why-comments and the germ and alarm terms stay as they read).
  Same league rows on planets 4, 11 and 12; GPU twin tests green. The
  software GPU can't show the gain (its atomics are plain loads and its
  barriers cost); the 1070's `passes=8` on planets 11 and 12, before and
  after, decides it: revert if trail is not faster there.
  `LARDER_COSTS=gpu` on a league game also prints the GPU time of a
  step's ticks (timestamps; `Stamps::ticks_only` with no drawing), so
  `gpu_wait` less it is the bursts', tools' and readout's share.
- Tried and held: tool passes gathered into one submit a call
  (`Engine::begin_tools`, every Engine write through `put`): planet 11
  4.40 runs a step in 3.75 submits, planet 4 4.26 in 4.19 (most calls are
  one pass). Patch in the shared folder, `perf/tool-gathering-wip.patch`;
  worth a gear_turn-wide gathering only if the 1070's submit is costly.
- Why the GPU: paired planet 11 games on the 1070 ran 2 steps in 9.2 ms
  against a GPU that needs 4.4 ms a step, so pairs are nearly GPU-bound
  (96% busy) and training throughput moves with the GPU's ms a step; the
  read waits inside a paired step cost little throughput, as the other
  game's frame fills the GPU meanwhile.
- Next, for the 1070 batch (asked of Engine 12-01): main
  before and after PR 4, `bench=2 run=1:11` and `run=1:12 mode=squads
  hand=idle screen=320x200 passes=8`, and a planet 11 league game with
  `LARDER_COSTS=gpu`. Then, by those numbers: the bursts' `hit` and `kill`
  passes for a step's bursts in one pass each (about 4.4 bursts a
  fighting step on planet 11, each a full-dish and a full-slot pass; per
  walker the bursts in order, so the same kills and counts); or `sense`
  (21% on planet 11). Scent is near a streaming pass already (its 3 x 3
  reads plain loads; its cost the counters it clears).
- Small, not built: `grid_now` (larder_world.rs) read the whole of `occ`
  back 102 times in a 60 s planet 11 bot game on the 1070 (about 1 ms
  each): asks at a square that is not a multiple of the summed one move it
  and miss. Summing on the GPU and reading the small grid would give the
  same numbers.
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
- The once-a-second rule jobs spread over the second (`turn.rs`) would
  smooth the window's frames, not bot throughput; not started.

## Gotchas

- The software GPU's milliseconds are 20-40x the 1070's, and its submits
  run the work, so `frame_start` and `gear_turn` look large there; use its
  shares and counts, not its times.
- A pass made cheaper on the GPU's memory can read slower on the software
  GPU: there atomics are plain cached loads and a `workgroupBarrier` costs
  (trail tiled: 13.2 to 13.8 ms a run on planet 11, within its noise).
  Check same results in the cloud; time on the 1070.
- On the 1070 about half a late step is not GPU wait (PC rows: planet 11
  10-12 ms a step, ~5 ms of it CPU side); the cloud can't split that.
- A play log's file name says the map (`planet-N`); the run's planet is the
  `log` line's `mission=Planet_K_of_12`.
- PC batch logs (`slime-curve-out/*.log`) are UTF-16 for the waiter logs.
- Every new `Engine`/`GpuWorld` field goes in `snap.rs`'s `snap_fields!`
  lists (buffers, pairs, skip or values) or the build fails.
