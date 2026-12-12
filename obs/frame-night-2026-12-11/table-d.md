
## e) the wildlife thread's #1335 (wading grazers and the wing clatter), before 4e77eb021 and after be71bc3dd (#1335's head (not merged yet)): bench=90 run=1:1 hand=boom screen=3840x2004 centre=squad,6 detail=50, twice each, alternating (ms)

| build | run | frame p50 | frame p95 | worst frame | CPU prepare p50 | CPU prepare p95 | step p50 (frames with a step) | step p95 (frames with a step) |
|---|---|---|---|---|---|---|---|---|
| before 4e77eb021 | 1 | 17.84 | 18.81 | 102.25 | 0.84 | 1.10 | 0.57 | 0.93 |
| after be71bc3dd | 1 | 18.10 | 19.16 | 148.59 | 0.84 | 1.07 | 0.57 | 0.93 |
| before 4e77eb021 | 2 | 18.10 | 19.13 | 32.46 | 0.84 | 1.10 | 0.57 | 0.97 |
| after be71bc3dd | 2 | 18.18 | 19.27 | 37.49 | 0.85 | 1.07 | 0.58 | 0.87 |
