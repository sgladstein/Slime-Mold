# Performance (Scott's 12-01 ask)

Scott 12-01 19:21Z: "start a thread to go in depth exploring performance
improvements in our game." 20:40Z: the aim is "overall performance (and how
fast the bot game can run for training)", not bot games beside his play.
Not a lane: a thread that measures, ranks and builds, and sends each change
to the file's owner (mostly Engine and tools).

- Survey: [Reports/perf-survey-2026-12-01](../Reports/perf-survey-2026-12-01/README.md)
  and the doc he reads (linked there).
- Branch: `claude/project-thread-194ged`.

## State (12-02)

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
- Merged (#1059): the trail pass runs a workgroup a 16 x 16 tile (`TRAIL_TILE`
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
- Memory a bot game (12-02; Engine's PC runs 2-3 games at once and its 8
  GB caps a fourth). Engine's traces (curve-out a4497f35,
  `reports/2026-12-01/mem-1070-11-1-fair*.csv`): a full-clock planet 11
  game, army to 140, grew from 354 MB working set / 845 MB private at game
  second 10 to about 2 GB / 3.1 GB by second 2,600, then flat; the same
  with and without `LARDER_OBS`. A cloud heaptrack of the same game's first
  100 s (attached at t 10, `heaptrack -p`; `heaptrack_print -F` stacks or a
  parse of the trace's `+`/`-`/`c` lines for live bytes by site over time)
  found the heap growing 0.35 MB a game second: the walking-map cache
  (`paths`, 2.6 MB a map on planet 11, capped at 48 maps, 128 MB), and two
  lists that never shrank: `Rounds::pops` (every payload pop, 176 bytes,
  in every save) and a bot game's `WorldListener::pending` (every shot,
  72 bytes; nothing calls `hear` without drawing). Merged (#1066): bounds
  both (`POPS_MOST`, `pops_gone`/`pops_since`; `PENDING_MOST`) and adds
  `heap=`/`peak_heap=` (MB, `heap.rs`, a counting allocator) to league's
  line, to split the PC's private bytes into the game's heap and the
  driver's.
- Memory after #1066 (Engine's PC trace on main 385bc6562, curve-out
  fafc304c): the same planet 11 game peaked at 679 MB working set and
  1,209 MB private (2,148 and 3,269 before), flat from about game second
  1,100; heap 108 MB, peak 269 MB, so the rest is the driver's. By RAM
  the PC fits 5 or 6 games; on late planets the GPU caps it first (a pair
  keeps it 96% busy). Games an hour at `-Parallel 4`: Engine, in the bot
  thread's capped curve.
- Merged (#1074): the scent pass tiled as the trail (`scent_on`/`scent_v`
  in engine.wgsl, `(SCENT, tiles)` in `tick_passes`); same league rows on
  planets 4, 11 and 12 in the cloud. On the 1070 (curve-out 096b54a4,
  `passes=8`): planet 11 scent 0.436 to 0.240 ms a step (GPU step 3.059
  to 2.874), planet 12 0.799 to 0.509 (4.138 to 3.850); a planet 11
  league game identical bar the timings.
- Sense, looked into (12-02), no same-results lever: two timing-only
  rounds on the 1070 (`LARDER_SENSE_CUT`, commits 60ed694c4 and e96328f29
  on this branch, reverted; curve-out 931dbce9 and afeae50f). On planet
  11, of 0.67 ms a step: the three `sense_at` readings 0.32, the move's
  checks 0.15, the setup before the readings 0.07, the leans and the turn
  about 0; inside a reading nothing over 0.09 ms (its three atomic reads
  0.07 together, so atomics are not slow on the 1070; the scent 0.09, the
  alarm and scar 0.08, the deep-water and crater checks 0.04, the trail
  0.02, the crust 0.01). Packing the living walkers tighter would not
  help: between sorts they fill 92-100% of each 32 slots (a cloud probe of
  `energy` every step, planet 11).
- Throughput (12-02): Engine's capped curve at `-Parallel 4` (steps 5-12)
  played 12.1 game seconds a second; with four late games (steps 10-12)
  the 1070 was 96-98% busy (`nvidia-smi dmon` sm, curve-out dc6f847c), so
  the GPU's work a game second is the cap. A late game then waits about
  8.5 ms on each blocking read (planet 11, par 4: t_step 0.269 s, gpu_wait
  0.112, read_wait 0.121 a game second, 14 reads), but the GPU stays busy
  meanwhile. Nearly all of a bot game's blocking reads are the bursts'
  kill counts (`read_snaps`, about 0.7 a step); the rest are the grid at
  the start and the strikers' condense.
- The trail and scent passes now move about as much memory a step as the
  1070 carries (trail: about 85 bytes a cell read and written, 56 MB a
  run on planet 11, 0.22 ms at 256 GB/s against 0.247 measured), so more
  from them means smaller fields, which changes the results.
- Merged (#1085): a burst's `hit` and the `ignite` pass (fuel, lights,
  trodden ground) run a thread for each cell of the rows their discs reach
  (`rows_from`, `Engine::disc_rows`), not the whole dish; same league rows
  on planets 3 and 11. On the 1070 (curve-out d7eec972, a solo 60 s planet
  11 bot game, identical league lines bar `read_wait`): `read_snaps`
  waited 173.3 ms over 428 batches on main and 27.0 ms on the PR, 0.40 to
  0.06 ms of GPU a batch, about 0.16 ms of a fight step (5%). The whole-dish
  early-out passes cost far more than the survey guessed.
- The fight's own passes (curve-out 8caaf4d9, `bench=10 hand=greedy
  passes=8`, main 87b66970): planet 11 `shots` 0.010, `strike` 0.028,
  `cut` 0.005 ms a step (GPU 3.321); planet 7 about the same. 1%, not a
  lever.
- Left, each under 1-2% of a late step: `egain` reading each cell's mean
  instead of its sum and count (8 neighbours, 3 atomic loads each); the
  news turns (`nspread`, `nab`); `pcopy`'s copy of the plants (0.05 ms a
  step) folded into `fire` for the plants' block.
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

## Soldier cap (Scott 12-02 13:58Z)

"Explore performance upgrades that would allow me to increase the max
number of soldiers ... If you have 200 soldiers right now, is that
possible?" `max_squad` is 200 (his "Flat 200"); raising it is his call.

- Bench: `larder-world bench=20 run=1:11 mode=squads hand=greedy
  screen=320x200 set=start_bank=1000000000 set=recruit_time=0
  set=max_squad=N` (greedy keeps one squad of everyone). Over 256 needs
  `squad::UNITS_MAX` and `SHOTS_MAX` raised (and engine.wgsl's Squad
  arrays and GAS consts, `marks::MAX_MARKS`): timing-only commit 6f162bbc0
  on this branch, reverted in the PR.
- The 1070 at 4K, planet 11, before the fixes (curve-out
  `reports/2026-12-02/perf-1070-army-*`): frames with a step 17.1 ms at
  200, 21.1 at 400, 29.2 at 800; the CPU step 3.0 / 5.75 / 12.2 ms; the
  marks pass 0.1-0.2 / 2.5 / 4.7 ms; prepare 0.76 / 1.16 / 2.52; the GPU
  tail about 13.5 ms at every size (the 4K view). So 200 is fine and the
  step's CPU is what grows.
- Built (same games to the bit: bench end lines equal on planets 1 and 11
  at 800 with each piece on and off and with `squad1=1`, and against main
  on planets 8 and 11 at 40 and 200):
  steering's want walks share a per-pass standable-cell memo
  (`stand_memo`) and the place counts (`place_memo`, also in `squad_turn`
  ahead of `rim_spots`); `solid_at` by 16-cell blocks (`SolidGrid`);
  `clear_line` without a list; the rest point and the short gap from one
  `aim_round` (`steer_rest_short`); soldier pairs off a grid; rank by a
  heap greedy match (`nearest_first`, equal to the sorted one); the
  squad plate's group from a grid (`group_top`, draw.rs); the GPU
  `harvest` running only the units that take (a bit mask over each
  256-unit window). Tests pin each against the old way. PR #1115.
- The 1070 with these (build b77e5647f, curve-out
  `reports/2026-12-02/perf-1070-army-6f162bbc-b77e5647-cmd-out/`, same end
  lines as before): at 4K on planet 11, frames with a step 16.4 ms at 200,
  19.3 at 400, 22.8 at 800 (29.3 before); the step 2.15 / 3.38 / 5.74 ms
  (12.27 before at 800); steering 0.94 / 1.76 / 3.48 (9.08); `squad_turn`
  0.31 / 0.48 / 0.85 (1.79); `harvest` 0.53 to 0.007 ms at 800. Marks are
  unchanged: 0.1 / 2.35 / 4.7 ms. A frame is step + prepare + GPU tail
  run one after the other.
- Dropped: the smell pass tiled 64 x 64 (same scent) was faster on the
  software GPU and slower on the 1070, 0.72 to 1.13 ms at 800 (comment
  at `smell` in engine.wgsl).
- Open: the marks pass at 400+ (view.wgsl, Look's), the biggest GPU
  growth; `smell` at 800 (0.72 ms, one workgroup takes every disc in
  turn); `prepare`'s marks; the walk's remaining 2.7K lines and 95K cells
  a step at 800; and the step's CPU off the frame (it runs before the GPU
  tail, not beside it), the big lever left.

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
- heaptrack on a game that ends cleanly reports nothing leaked: attach late
  and `kill -9`, or read live bytes at a time from the trace itself. The
  bot loses planet 11 seed 1 at about 103 s on main e028dfd2.
- Every new `Engine`/`GpuWorld` field goes in `snap.rs`'s `snap_fields!`
  lists (buffers, pairs, skip or values) or the build fails.
