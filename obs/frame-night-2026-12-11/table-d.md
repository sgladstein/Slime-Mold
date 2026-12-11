
## d) Slime fights' #1319 (the slow front on planet 1), before 5b5ccd84c and after 3dd601251 (#1319's merge on main): bench=60 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50 passes=60, twice each (ms)

| build | run | sense (GPU ms a step, median) | sense ms a run | sim step (GPU ticks) | frame p95 | frame p50 |
|---|---|---|---|---|---|---|
| before 5b5ccd84c | 1 | 0.130 | 0.066 |  | 18.96 | 17.96 |
| after 3dd601251 | 1 | 0.141 | 0.071 |  | 19.02 | 17.99 |
| before 5b5ccd84c | 2 | 0.129 | 0.066 |  | 19.23 | 18.17 |
| after 3dd601251 | 2 | 0.141 | 0.071 |  | 19.19 | 18.15 |
