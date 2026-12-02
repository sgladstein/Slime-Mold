# Performance survey, 2026-12-01

Scott 12-01 19:21Z: "start a thread to go in depth exploring performance
improvements in our game." At 20:40Z he set the aim: "overall performance
(and how fast the bot game can run for training)". The survey as he reads
it: [Performance survey](https://claude.ai/artifact/JknArix16ERoAdN2D4q1NR).
This file keeps its numbers and how they were taken. The 1070 runs it asks
for are listed at the end.

## 1. Bot games for training, in short

Late planets are GPU-bound once two games share the 1070: at planet 12 a
bot step takes 15.4 ms alone and each of a pair runs 1.53 times slower, so
the pair gives 1.3 times the games an hour (the PC's 12-01 rows). On the
software GPU most of a step's GPU is three slime passes (sense, trail,
scent: 58%), then the gun cards' bursts (about 7% of a fight step), then a
drawing pass no bot game looks at (3%). On the 1070 about half a step is
not GPU wait; the cloud's CPU puts the rules at 1-2 ms a step, recording
0.6-0.8 ms and the bot about 0.3 ms, so the 1070 run with `LARDER_COSTS=1`
(below) is needed to split the rest.

A side finding, not the aim: batch games that run while he plays share his
GPU (58-99% of his 4K seconds over 20 ms with one running, 0-1% without;
`pc-curve.ps1`'s `Busy()` only stops the *start* of a game). Engine's
watcher pauses them. Not the code: builds 3e8c00e, 9fb6c7c and main ran a
3840 x 2004 software-GPU frame in 370, 386 and 365 ms at the median.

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

### On the 1070 (Engine's runs, 12-01; curve-out `reports/2026-12-01/perf-1070-*.txt`)

- Planet 11 league game, `LARDER_COSTS=1`, 60 game s, #1053 build: 6.1 ms
  a step, `frame_finish` (the GPU wait) 4.4 of it; `frame_start` 0.92;
  `gear_turn` 0.37; the rules about 0.5. After #1054 (main 517ae42b, the
  food-sized slime, so not the same game): the engine's record 0.628 ms a
  call, its submit 0.064 ms a call.
- Paired (two planet 11 games at once, seeds 1 and 2, #1053): 9.2 ms a
  step; `frame_finish` 6.4; `gear_turn` 1.22, nearly all the burst snaps'
  read (`read_snaps`, 241 reads, 830 ms: 3.4 ms a read, against 0.3 alone);
  the walls' read 318 ms (gone in #1054). `t_step` 8.3 s against 5.5 alone.
- GPU a step, each pass alone (`bench=2 hand=idle passes=8`): planet 11
  3.2 ms (sense 21%, trail 19%, scent 14%, egain 5%, draw 4%); planet 12
  4.5 ms (trail 26%, scent 18%, sense 9%, fate 6%, plant 5%, draw 5%).
  Trail on planet 12 is 0.58 ms a run over 985k cells, many times what
  reading and writing its field once would take.
- 3840 x 2004 bench on planet 2, alone and beside a planet 11 bot game:
  frame p50 11.15 and 11.16 ms (the bot game had ended before the bench's
  measured frames; not a clean A/B).

## 3. Ranked opportunities

By win for bot training first, then for the game in play.

| # | Change | Win | Risk | State |
|---|---|---|---|---|
| 1 | sense, trail, scent: same results, cheaper memory use | 54% of planet 11's GPU, 53% of planet 12's on the 1070 | must stay identical (Enemy's shader) | next; 1070 timing from 12-04 |
| 2 | Bursts in one submit a step, over their own area | 3-7 submits a step at 0.064 ms each on the 1070 | medium | dropped: about 0.2 ms a step |
| 3 | Bot games skip the drawing passes (`gpu::set_no_draw`) | ~3% of a step's GPU | none: same games | built (PR 2) |
| 4 | Fewer engine ticks a step on late planets | up to half a late step's GPU | changes the slime: a design call | option only |
| 5 | A step's passes as one compute pass | recording a step 0.64-0.80 to 0.34-0.37 ms CPU | none: same games | built (PR 3) |
| 6 | The bot's set cells from the step's copy | 122 read-backs a minute on planet 4 | none | built (PR 2) |
| 7 | Walls' agar read without a stall (`Gather::start`/`take`) | 118-128 stalls a minute on planet 11 | the broken-wall map is a step later; same games on the seeds checked | built (PR 2) |
| 8 | Once-a-second rule jobs spread over the second | ~6 ms off one step a second | games differ slightly | next |
| 9 | More bot games at once | 1.3x at planet 12 | RAM | in use |

Item 2, tried: the engine's tool passes and their writes gathered into
one command buffer a call (`Engine::begin_tools`; writes staged and copied
in order). Per call it saved little, as most tool calls are one pass (a
bullet's trail disc, a torch, a germ): planet 11 4.40 runs a step in 3.75
submits, planet 4 4.26 in 4.19; same GPU tests green. A gathering across
the whole `gear_turn` would make it one submit a step but needs every read
and submit in it to flush first. (Wrong, 12-02: on the 1070 a batch of
bursts' whole-dish passes took 0.40 ms of GPU; see section 5.) So the win
looked like the submits' CPU, which the
cloud can't time: held until the 1070's `the engine's submit` ms says it
pays. The patch is in the project's shared folder (`perf/tool-gathering-wip.patch`).

PR 2's check: `league=4:1:60:fair` and `league=11:1:30:fair`, seed 1, with
and without the three changes: the same league rows bar the timing fields;
the walls' blocking reads 118 to 0.

## 4. Asked of the 1070 (through Engine)

1. One planet 11 bot game with `LARDER_COSTS=1`.
2. A 3840 x 2004 frame bench alone, then with one bot game beside it.
3. `passes=8` on planets 11 and 12.
4. After items 2, 7 and 8 land, the window's longest late-planet step against today's.

## 5. What the 1070 said, and what was built (12-02)

Engine's runs are on curve-out under `reports/2026-12-01/` and
`reports/2026-12-02/`; each change played the same league games, bar
timings, in the cloud and on the 1070.

| Change | Planet 11 on the 1070 | PR |
|---|---|---|
| trail pass in 16 x 16 tiles | trail 0.620 to 0.492 ms a step (planet 12: 1.158 to 0.842) | #1059 |
| memory a bot game: two lists bounded | peak private 3,269 to 1,209 MB; heap 108 MB, the rest the driver's | #1066 |
| scent pass in 16 x 16 tiles | scent 0.436 to 0.240 ms a step (planet 12: 0.799 to 0.509) | #1074 |
| a burst's `hit` and `ignite` over the rows their discs reach | bursts' GPU 0.40 to 0.06 ms a batch, about 0.16 ms of a fight step (60 s bot game, 428 batches; `read_snaps`' wait on an idle GPU) | #1085 |

A bot game's GPU step on planet 11 is now about 2.74 ms with drawing
skipped, against 3.2 at the survey (planet 12: 3.65 against 4.5), before
#1085's share of a fight step. The PC runs four bot games at once (12.1 to
15.2 game seconds a second over Engine's capped curves), and with four
late games the 1070 is 96-98% busy (`nvidia-smi dmon`), so the GPU's work
a game second is the cap; the blocking reads that remain (the bursts'
counts, about 0.7 a step) wait for the other games' work but leave the GPU
no idle time.

Looked into, no same-results lever:

- `sense` (0.67 ms a step on planet 11): two timing-only rounds
  (`LARDER_SENSE_CUT`, reverted) put 0.32 ms in its three sensor readings,
  0.15 in the move's checks and 0.07 in the setup; no part of a reading is
  over 0.09 ms, and its atomic reads (0.07 together) are not slow on the
  1070. The walkers fill 92-100% of each 32 slots between sorts, so
  packing them would not help.
- `trail` and `scent` now move about as much memory a step as the 1070
  carries (trail about 85 bytes a cell, 0.22 ms at 256 GB/s against 0.247
  measured).
- The fight's own passes (`shots`, `strike`, `cut`): about 0.04 ms a step
  in a planet 11 or 7 fight, 1%.

Left, each under 1-2% of a late step: `pcopy`'s plant copy (0.05 ms) folded
into `fire`; `egain` reading cell means; the news turns. The large lever
left is a design one (section 3, item 4).
