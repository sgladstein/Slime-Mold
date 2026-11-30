# Bot training throughput on the PC (read-only study, 2026-11-30)

Nothing was built or run except a single-file `rustc` microbench of the grid scans
(cloud CPU, `scratchpad/mb/mb.rs`) and Python over the 1,813 games in `origin/curve-out`.

## 1. Where a league game's wall time goes

**One blocking GPU round trip every game tick.** `league.rs:615-637`: each loop calls
`app.step(step)` (`main.rs:2080`, `g.begin_step()` submits one tick, `frame_ticks` 1 at
`tps` 15, `rules.rs:1394`), then `app.settle()` (`main.rs:2392`) calls `finish_step`, which
waits in `GpuWorld::take` (`gpu/larder_world.rs:643-650`, `device.poll(Wait)`). That is 15
waits a game second, and the CPU and the GPU never work at the same time. On the 1070 the GPU
step is 0.9-1.5 ms and the CPU step 0.9 ms p50, 5 ms p95 on the Trunk
(`Reports/pc-batch-1070-m1-2026-11-21.md`). Measured: 25x is about 2.7 ms a tick, and 4.9x
(step 12) about 13.6 ms. So late steps are mostly CPU: the rules, walking maps and up to 200
soldiers (`Reports/README.md`, soldier-cap: 6 ms CPU step at 200). Overlapping ticks inside one
process would change what the bot sees, so it is ruled out. The overlap has to come from
separate processes.

**mould_grid is not a readback per turn.** The GPU sums the grid into the step's packed readout
once a game second (`GRID_EVERY` 15, `gpu/larder_world.rs:125, 919-929`). `mould_grid`
(`:1554`) clones it, but the rules ask for squares of `scale` and the bot for 4x`scale`, so
every bot ask runs `coarser()` (`:569`) over the whole dish-resolution grid. Bench: 0.22 ms
(400x248), 0.36 ms (512x320), 0.86 ms (640x400) a call.

**The bot's per-second cost (`strat.rs`) is probably 10-30% of wall.** This is an estimate and
needs the timer in section 4.
- `Sense::of` (`strat.rs:891`) builds a coarser copy on every call. It is called by the turn
  (`:1040, :1294, :1458`) and by `between` (`:979`), which runs at the aim rate (`aim=6`, the
  run plan; `league.rs:497-516`). That is about 8-10 copies a game second, 2-9 ms, though the
  grid changes only once a second.
- `GpuWorld::walkers_in` (default `world.rs:472`) clones the whole dish-cell grid
  (0.4-1 MB) and scans every cell with `hypot`: **0.7-1.9 ms a call**. The bot calls it per
  crystal in filters: `strat.rs:1474` and `:2194` (`quiet`), `think.rs:284`.
- `mass_near` (`strat.rs:918`) is a linear scan of 6-16k squares, 55-133 µs a call. There
  are about 100+ calls a turn: crystals at `:2161-2297`, jobs value/reach at
  `jobs.rs:171-198` (up to 12 samples a job), and the think grid of 49 calls
  (`think.rs:730`), run up to twice a think (`:190`, `:197`, with `learn=0.05`).
- `edge.rs` Dijkstra (`:59-170`, with 5 `standable` probes per square) only runs with
  `edge>0`, which the run plan doesn't set.
- The set-cell copy (`set_cells`, `gpu/larder_world.rs:1580`) is reset every step
  (`:930`) and used up by the first reader, so every `Sense::of` on a Trunk planet
  (`set_block`) does a fresh blocking `read_back_range` with a new staging buffer. This is
  rare: it only happens on Trunk planets.
- Minor: the league keeps asking for an autosave every 180 game s (`resume.rs:144, 291`).
  The snapshot is taken and then dropped because `run_file` is None (`resume.rs:266-285`).

## 2. 2-3 games at once

Nothing shared breaks:
- There is no port and no save file: `planet_file()` is None in the offscreen app.
- There is no play log, since `log_path` stays None.
- `LARDER_OBS` names carry depth/seed/pip plus a hash (`league.rs:765, 785`).
- `MEM` is thread-local per process.
- `gpu-timing.lock` is only read.

What does contend:
- **RAM**: 0.9 GB a game, with about 2 GB free. Two at once is the safe default; three only
  with Chrome closed.
- **The rows file**: concurrent `Tee-Object -Append` could interleave or hit sharing errors
  on Windows, so only the parent may write it.
- **CPU cores**: each game is single-threaded (no rayon).
- **`wall=`**: it inflates under sharing, so rows need a `par=` tag.
- **GPU**: 1-1.5 ms of a 2.7-13.6 ms tick, so there is plenty of room.

Expected gain: about 1.7-1.9x at N=2 and about 2.3-2.6x at N=3 (if 4+ cores and the RAM is
there). The GPU work interleaves into the idle gaps.

The patch is `throughput-parallel.patch` (`git apply --check` passes). It adds `-Parallel N`
(default 1) and `-MinFreeGB` (default 1.2):
- It queues the unplayed games and launches each with `Start-Process` (BelowNormal priority),
  with stdout and stderr in `-Out\running\<key>.out/.err`.
- It polls every 2 s. Only the parent appends rows (the same `Tee-Object`, so the encoding
  is unchanged) and pushes every `-Every`.
- It stops starting new games while the owner plays, while the lock exists, or (for game 2
  and later) when memory is low.
- A `finally` kills its children on Ctrl+C. Resume by existing row is unchanged.
- Rows read `wall=W par=N` (`curve_table.py:40` ignores keys after `wall=`).

It has not been run under PowerShell here, so a `-DryRun` then `-Parallel 2 -Steps 1` smoke
on the PC comes first.

## 3. Ending decided games early (training only)

Data: 1,813 curve games, 762 won. The test is the slime at ≤X% of its peak at two
consecutive 30 s marks, not rising, at least 1 soldier alive:

| X | wins cut | wall saved | non-wins that met it |
|---|---|---|---|
| 0.5% | 148 | ~10.7% | 0 |
| 1% | 186 | ~11.6% | **0** |
| 2% | 210 | ~12.9% | 1 (step 8 Hard wiped after 1,039 left) |
| 3% | - | ~13.8% | 2 |

A single-mark ≤1-2% test met it in 4-6 lost games: Hard steps 7-8, squad wiped after the
slime was cut to under 1%. So the hold matters.

Rule:
- **Condition**: `g.mould <= share * peak_mould`, no live heart
  (`g.stand.live.filter(|h| h.origin).is_none()`), `g.alive() >= 1`, held for `hold`
  seconds with no new rise.
- **Where**: checked per turn inside the `if drv.moves(g)` block (`league.rs:597-635`),
  setting `cut = Some(since)` and breaking. The per-second check saves more than the
  30 s-mark lower bound above.
- **Key**: `decided=0.01:30` (a league-only key, default off; it is a tool key, not a game
  rule, but Engine may want a `switches.rs` row).
- **Row**: `how=decided won=1 ended=decided stars=- secs=<cut>` plus `decided=0.01:30`. This
  keeps `curve_table.py` (which counts `how=="won"` and medians `secs`) from mixing
  truncated times into test 3. Training labels (obs/bld CSV `won`) take 1. Curve rows for the
  page must come from runs without the key.

## 4. Cheap bot-side speedups (results bit-identical)

1. **One `Sense` per grid second.** Cache it, with the coarse grid, keyed on the grid's tick
   in `GpuWorld` (or a thread-local in `strat.rs`). That removes 8-10 `coarser`+clone calls a
   second: −2 to −9 ms/game-s.
2. **`walkers_in` without the clone.** Borrow the held grid (`mould_grid_held`-style
   accessor returning `&[u32]`) and scan only the bounding box of the disc. That takes
   0.7-1.9 ms to about 5-20 µs a call.
3. **`mass_near` by row prefix sums.** Build the prefix sums once per Sense (11-42 µs).
   Each disc query sums whole row spans; make it exact by testing the span ends with the
   same `dist(centre(i), p) <= r`. Bench: 55-133 µs to 0.3-1 µs a call, so −5 to −15 ms a
   turn. Add a test that it equals the scan on random grids.
4. **Compute `think::grid` once per think**, not twice (`think.rs:190, 197`).
5. **Instrument first.** Add `t_bot=`, `t_step=` and `gpu_wait=` (`g.world.wait_ms`,
   already counted, `:651`) to the league line, so one PC game names the split.
6. Skip the autosave snapshot when `planet_file()` is None. This is minor.

Items 1-3 together: plausibly 10-25% of wall on mid steps. The share is largest where the
map is big and there are many crystals.

## 5. Ranked

| # | Change | Gain | Risk | Effort |
|---|---|---|---|---|
| 1 | `-Parallel 2` (3 if RAM allows) | 1.7-2.5x games/h | low; RAM, so the guard | patch ready |
| 2 | Sense cache + `walkers_in` borrow + span `mass_near` | ~10-25% | low if equality-tested | ~half a day |
| 3 | `decided=0.01:30` for training runs | ~11-13% wall | label noise ≈0 on history; rows must be kept apart | ~2 h |
| 4 | league timers (`t_bot`, `gpu_wait`) | names the real split | none | 1 h |
| 5 | think grid once, skip dead autosave, Trunk set-cell copy kept per tick | 1-3% | none | 1 h |

Combined: roughly 2.3-3.5x the games an hour at N=2-3.
