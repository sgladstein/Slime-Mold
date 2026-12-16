
## g) planet 8 frame regression check: old 68402e8b6 (main on 11-24) and today's main d275fa9ed, bench=150 run=1:8 hand=idle|boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120, twice each, alternating (ms); hand=boom for the comparison. Both builds take spread= (68402e8b6 too, main.rs:2808), so both normal runs spread steps over frames.

### hand=idle

| build | run | frames (game s) | frame p50 | frame p95 | frame max after 1 s | view base | CPU prepare p50 / p95 | step p50 / p95 (frames with a step) | GPU line | world detail |
|---|---|---|---|---|---|---|---|---|---|---|
| old 68402e8b6 (11-24) | g-6840-idle-r1 | 9000 (150 s) | 13.31 | 14.06 | 49.71 | 6.516 | 0.25 / 0.32 | 0.86 / 1.11 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| today d275fa9ed | g-d275-idle-r1 | 1338 (22.3 s) | 23.32 | 24.59 | 30.02 | - (0 view frames) | 1.36 / 2.13 | 0.51 / 0.76 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| old 68402e8b6 (11-24) | g-6840-idle-r2 | 9000 (150 s) | 13.58 | 14.25 | 48.83 | 6.595 | 0.25 / 0.32 | 0.86 / 1.11 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| today d275fa9ed | g-d275-idle-r2 | 1342 (22.4 s) | 23.58 | 24.77 | 30.53 | - (0 view frames) | 1.37 / 2.14 | 0.51 / 0.75 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |

### hand=boom (used for the comparison: an idle game ended before 120 game s: d275fa9ed run 1 ended at 22.3 game s; d275fa9ed run 2 ended at 22.4 game s)

| build | run | frames (game s) | frame p50 | frame p95 | frame max after 1 s | view base | CPU prepare p50 / p95 | step p50 / p95 (frames with a step) | GPU line | world detail |
|---|---|---|---|---|---|---|---|---|---|---|
| old 68402e8b6 (11-24) | g-6840-boom-r1 | 9000 (150 s) | 13.68 | 16.83 | 50.38 | 6.602 | 0.27 / 0.33 | 1.62 / 4.22 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| today d275fa9ed | g-d275-boom-r1 | 1674 (27.9 s) | 23.59 | 24.89 | 30.43 | - (0 view frames) | 1.40 / 2.15 | 0.53 / 0.79 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| old 68402e8b6 (11-24) | g-6840-boom-r2 | 9000 (150 s) | 13.68 | 16.80 | 49.89 | 6.604 | 0.27 / 0.33 | 1.61 / 4.19 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |
| today d275fa9ed | g-d275-boom-r2 | 1674 (27.9 s) | 23.58 | 24.90 | 30.56 | - (0 view frames) | 1.40 / 2.14 | 0.53 / 0.80 | GPU: no step timestamps, as each step ran in shares (spread=0 for them) | 40%: 40% from 0.0 s |

### extra: one spread=0 run a build, hand=boom (steps whole in a frame, so the GPU step timestamps print; not part of the comparison)

| build | run | frames (game s) | frame p50 | frame p95 | frame max after 1 s | view base | CPU prepare p50 / p95 | step p50 / p95 (frames with a step) | GPU line | world detail |
|---|---|---|---|---|---|---|---|---|---|---|
| old 68402e8b6 (11-24) | g-6840-boom-spread0 | 9000 (150 s) | 11.65 | 19.03 | 50.16 | 6.638 | 0.27 / 0.33 | 1.64 / 4.24 | GPU (timestamps, median of 2250 steps): the step's ticks 4.50 ms, its drawing 0.38 ms | 40%: 40% from 0.0 s |
| today d275fa9ed | g-d275-boom-spread0 | 1673 (27.9 s) | 23.64 | 26.15 | 30.51 | - (0 view frames) | 1.38 / 2.00 | 0.93 / 1.22 | GPU (timestamps, median of 418 steps): the step's ticks 2.64 ms, its drawing 0.16 ms | 40%: 40% from 0.0 s |
