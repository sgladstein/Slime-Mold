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
- Merged (#1127, Scott's card 12-02 21:25Z "Small same-results wins"):
  with the news and one body's flow on, `ngather` + `esum` run as
  `ngesum` and `nhear` + `egain` (+ `ripen` with specks) as `nhgain` /
  `nhgainr`, a thread a walker; `egain` reads each cell's count once;
  `fire` writes the plants' A block and `pcopyf` copies only the fire's.
  The 1070 (curve-out `reports/2026-12-02/perf-1070-fuse-09296121-vs-684417cf.txt`,
  `passes=8`): GPU a step 3.326 to 3.120 ms on planet 11 (-6.2%), 4.876
  to 4.578 on planet 12 (-6.1%); the five old passes 0.586 against 0.379
  for the two on 11, 0.745 against 0.468 on 12; a 60 s planet 11 bot
  game's ticks 3.63 to 3.42 ms a step over three runs each. Same league
  lines on the software GPU (planet 11 at 30 and 60 s, planet 4 at 60 s).
  The news turns (`nspread`, `nab`) are left a thread a cell (tiled was
  no better, comment at `nturn`).
- On the 1070 main 092961212 no longer repeats a bot game run to run
  (league `11:1:60:fair` three runs: killed 1063/1122/1093), where
  385bc656 and the 8a876089 drills did; the software GPU still repeats.
  Engine's bisect on the 1070 (curve-out
  `reports/2026-12-02/repeat-1070-bisect*-cmd-out`, two runs a build):
  every build to e2ddcf88 repeats (killed 1102, mould 129424); the first
  that does not is 5a20ebf16 (#1122, the Herald's feeler), and with
  `herald_feeler` returning None it repeats again. The cause (the
  mini-boss behaviour thread, 12-03 02:12Z, from Engine's per-frame
  hashes) is not the rope but the Herald's surge in the same commit: its
  capped lump grow (`lumpform`, bit 9) took members in GPU thread order,
  each joiner an `atomicSub` of the room, so which walkers joined changed
  run to run; the software GPU's fixed order hid it. Their fix takes the
  nearest first in one workgroup (cf4ab81f5, branch
  `claude/project-thread-36eo8c`). Any first-come atomic that decides
  game state breaks repeats on the 1070 the same way.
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
possible?" His card 17:16Z: "Smooth 400 first, then raise". The cap is
400 since this branch's second pull request (`Rules::max_squad`, with
`squad::UNITS_MAX` 512, `SHOTS_MAX` 2048, engine.wgsl's `Squad` arrays
and `GAS_CALM`/`GAS_SLOTS`, `marks::MAX_MARKS` 8192).

- Bench: `larder-world bench=60 run=1:11 mode=squads hand=greedy
  set=start_bank=1000000000 set=recruit_time=0 screen=3840x2004
  centre=squad,6 detail=50 viewpasses=30 set=max_squad=N` (greedy keeps
  one squad of everyone). Until #1115 `centre=squad` put the bench's
  camera at infinity, so the army runs before it timed the view with the
  soldiers off the screen; their step times stand, their view times do
  not.
- #1115 (merged 12-02): same games to the bit (bench end lines equal
  main's on planets 8 and 11 at 40 and 200, and on planets 1 and 11 at
  800 with each piece on and off). Steering's want walks share a
  standable-cell memo for the pass (`stand_memo`) and the place counts
  (`place_memo`, also in `squad_turn` ahead of `rim_spots`); `solid_at`
  by 16-cell blocks (`SolidGrid`); `clear_line` without a list; the rest
  point and the short gap from one `aim_round` (`steer_rest_short`);
  soldier pairs off a grid; rank by a heap greedy match
  (`nearest_first`); the squad plate's group from a grid (`group_top`);
  `harvest` running only the units that take. On the 1070 at 800 the
  step went 12.27 to 5.74 ms, steering 9.08 to 3.48, `harvest` 0.53 to
  0.007 ms. The smell pass tiled 64 x 64 was slower there and was dropped
  (dead end).
- Marks (this PR): `draw_marks` runs the top mark first and a mark skips
  a pixel a higher mark has claimed (`under`), as its claim would lose;
  the same claims in any order. The 1070, camera on the squad (army
  timing 3, curve-out `reports/2026-12-02/perf-1070-army3-1f268b61-cmd-out/`):
  marks 6.58 to 1.70 ms at 400, 8.24 to 2.51 at 800.
- The 1070 now, 4K, zoom 6 on the squad, World detail 50%: the view is
  17.4 ms at 200 (base 12.1, prep 3.4), 18.6 at 400, 19.5 at 800. The
  bench waits for each frame (step + prepare + view in a row): frames
  with a step 22.3 / 24.9 / 29.7 ms. Waiting for the frame before instead,
  as the window does (`LARDER_BENCH_INFLIGHT=1` in timing commit
  1f268b616, reverted): every frame p50 18.5 ms at 200 and 19.5 at 400,
  p95 21.1 and 22.9; frames with a step 18.1 and 18.9. So in the window
  the step's CPU already runs beside the GPU's drawing, 400 costs about
  1 ms a frame over 200, and 60 fps at 4K is held back by the world view
  itself at any army size (Milestone 2's exit test 5, Engine's and Look's).
- The soldier figures are most of the marks left: with them off
  (`LARDER_MARKS_SKIP=7`, army timing 3's E6, curve-out 6d39039f) marks
  took 0.110 ms at 400 against 1.701, the view 16.5 against 18.6 ms.
- Left: `prepare` grows 0.8 to 1.6 ms from 200 to 800 (draw.rs's marks;
  a streak's crowd count is 0.1 ms of it at 800); the CPU step at 800,
  5.7 ms (steering 3.5); a bot game at 400 soldiers steps slower than at
  200 (CPU about 3.4 against 2.2 ms a step on the 1070).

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
- The PC's clone checks text out with CRLF (`core.autocrlf=true`), so a
  shader patch anchored on `"\n"` (a timing switch's string replace)
  never matches there; match without the newline.
- heaptrack on a game that ends cleanly reports nothing leaked: attach late
  and `kill -9`, or read live bytes at a time from the trace itself. The
  bot loses planet 11 seed 1 at about 103 s on main e028dfd2.
- Every new `Engine`/`GpuWorld` field goes in `snap.rs`'s `snap_fields!`
  lists (buffers, pairs, skip or values) or the build fails.
