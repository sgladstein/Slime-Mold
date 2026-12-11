# 1070 frame night, 2026-12-11

GTX 1070, 4K screen (3840x2160 at 60 Hz). Exes:

- lw-fn-1d24.exe = 1d246ef78 (on main: True) Merge pull request #1304 from claude/look-handoff-mapscale; build rc 0; MD5 81596199ba4350e00f477d6264d8db22
- lw-fn-408b.exe = 408be1d9f (on main: False) Wiki: cite the amber heat report; build rc 0; MD5 21bbf571a5b3871e4facf2e478b6b0b8
- lw-fn-2e71.exe = 2e7106971 (on main: True) Merge pull request #1278 from claude/slime-lane-backlog-1796940228; build rc 0; MD5 903c97e790671d366f739cb9befc62e2
- lw-fn-99d4.exe = 99d4bde7c (on main: True) Merge pull request #1279 from claude/project-thread-em6jor; build rc 0; MD5 c7809b37f99d2c3488afb4c49391211c
- lw-fn-11ea.exe = 11ea7881d (on main: True) Merge pull request #1286 from claude/softlock-sweep; build rc 0; MD5 b6d0f99e033bd475d5d92cdc6d2d2fc3

## a) 11ea7881d, bench=120 run=1:STEP hand=idle screen=3840x2004 centre=larder,6 viewpasses=120 (ms)

| step | detail | frame p50 | frame p95 | step-frame p95 | view base | sim step (GPU ticks) | frame max | world detail |
|---|---|---|---|---|---|---|---|---|
| 1 | 100 | 44.59 | 45.60 | 45.80 | 34.743 |  | 67.72 | 100%: 100% from 0.0 s |
| 1 | 67 | 25.64 | 26.65 | 26.90 | 17.468 |  | 29.18 | 67%: 67% from 0.0 s |
| 1 | 50 | 18.13 | 19.09 | 19.31 | 11.000 |  | 25.35 | 50%: 50% from 0.0 s |
| 1 | 40 | 14.62 | 15.58 | 15.86 | 7.851 |  | 17.55 | 40%: 40% from 0.0 s |
| 1 | auto | 14.60 | 15.58 | 15.80 | 7.854 |  | 34.86 | Auto: 50% from 0.0 s, 40% from 0.9 s |
| 2 | 100 | 45.30 | 46.26 | 46.39 |  |  | 97.17 | 100%: 100% from 0.0 s |
| 2 | 67 | 25.88 | 26.99 | 27.18 |  |  | 33.88 | 67%: 67% from 0.0 s |
| 2 | 50 | 18.43 | 19.50 | 19.65 |  |  | 27.18 | 50%: 50% from 0.0 s |
| 2 | 40 | 15.03 | 16.07 | 16.27 |  |  | 24.10 | 40%: 40% from 0.0 s |
| 2 | auto | 15.05 | 16.37 | 16.46 |  |  | 23.51 | Auto: 50% from 0.0 s, 40% from 0.9 s |
| 3 | 100 | 55.52 | 56.74 | 56.82 |  |  | 71.38 | 100%: 100% from 0.0 s |
| 3 | 67 | 31.74 | 33.04 | 33.23 |  |  | 48.03 | 67%: 67% from 0.0 s |
| 3 | 50 | 22.13 | 23.27 | 23.48 |  |  | 39.09 | 50%: 50% from 0.0 s |
| 3 | 40 | 18.13 | 19.38 | 19.60 |  |  | 35.51 | 40%: 40% from 0.0 s |
| 3 | auto | 18.21 | 21.14 | 19.74 |  |  | 35.86 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 4 | 100 | 53.18 | 54.29 | 54.41 | 40.522 |  | 76.42 | 100%: 100% from 0.0 s |
| 4 | 67 | 30.18 | 31.27 | 31.42 | 20.052 |  | 45.72 | 67%: 67% from 0.0 s |
| 4 | 50 | 20.95 | 22.07 | 22.30 | 12.116 |  | 36.32 | 50%: 50% from 0.0 s |
| 4 | 40 | 16.98 | 18.03 | 18.25 | 8.559 |  | 32.42 | 40%: 40% from 0.0 s |
| 4 | auto | 17.00 | 18.08 | 18.22 | 8.566 |  | 33.14 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 5 | 100 | 66.96 | 68.01 | 68.13 |  |  | 71.45 | 100%: 100% from 0.0 s |
| 5 | 67 | 38.76 | 39.84 | 40.01 |  |  | 250.33 | 67%: 67% from 0.0 s |
| 5 | 50 | 27.44 | 28.57 | 28.68 |  |  | 32.36 | 50%: 50% from 0.0 s |
| 5 | 40 | 21.90 | 22.96 | 23.23 |  |  | 26.78 | 40%: 40% from 0.0 s |
| 5 | auto | 22.05 | 23.70 | 23.52 |  |  | 27.55 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 6 | 100 | 68.06 | 69.23 | 69.47 |  |  | 71.86 | 100%: 100% from 0.0 s |
| 6 | 67 | 39.27 | 40.47 | 40.63 |  |  | 44.35 | 67%: 67% from 0.0 s |
| 6 | 50 | 28.00 | 29.50 | 29.65 |  |  | 83.59 | 50%: 50% from 0.0 s |
| 6 | 40 | 22.22 | 23.39 | 23.55 |  |  | 27.08 | 40%: 40% from 0.0 s |
| 6 | auto | 22.33 | 24.47 | 23.66 |  |  | 28.26 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 7 | 100 | 65.01 | 66.58 | 66.74 |  |  | 79.47 | 100%: 100% from 0.0 s |
| 7 | 67 | 37.33 | 38.80 | 39.02 |  |  | 46.12 | 67%: 67% from 0.0 s |
| 7 | 50 | 26.45 | 27.96 | 28.37 |  |  | 34.81 | 50%: 50% from 0.0 s |
| 7 | 40 | 21.14 | 22.73 | 22.76 |  |  | 51.38 | 40%: 40% from 0.0 s |
| 7 | auto | 21.10 | 23.15 | 22.81 |  |  | 30.08 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 8 | 100 | 65.76 | 67.43 | 67.59 |  |  | 72.68 | 100%: 100% from 0.0 s |
| 8 | 67 | 37.76 | 39.24 | 39.31 |  |  | 46.25 | 67%: 67% from 0.0 s |
| 8 | 50 | 25.85 | 27.51 | 27.51 |  |  | 33.19 | 50%: 50% from 0.0 s |
| 8 | 40 | 20.96 | 22.46 | 22.49 |  |  | 28.19 | 40%: 40% from 0.0 s |
| 8 | auto | 20.99 | 23.51 | 22.97 |  |  | 28.21 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 9 | 100 | 54.56 | 56.01 | 56.55 |  |  | 70.70 | 100%: 100% from 0.0 s |
| 9 | 67 | 30.86 | 32.43 | 32.80 |  |  | 46.62 | 67%: 67% from 0.0 s |
| 9 | 50 | 22.20 | 23.54 | 24.26 |  |  | 37.81 | 50%: 50% from 0.0 s |
| 9 | 40 | 17.94 | 19.26 | 20.01 |  |  | 55.91 | 40%: 40% from 0.0 s |
| 9 | auto | 17.96 | 19.35 | 20.02 |  |  | 32.82 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 10 | 100 | 50.48 | 52.34 | 52.62 |  |  | 103.97 | 100%: 100% from 0.0 s |
| 10 | 67 | 29.44 | 31.14 | 31.60 |  |  | 82.71 | 67%: 67% from 0.0 s |
| 10 | 50 | 21.17 | 22.65 | 23.29 |  |  | 74.74 | 50%: 50% from 0.0 s |
| 10 | 40 | 17.67 | 18.97 | 19.81 |  |  | 88.39 | 40%: 40% from 0.0 s |
| 10 | auto | 17.65 | 19.07 | 19.86 |  |  | 72.21 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 11 | 100 | 49.18 | 50.85 | 51.39 |  |  | 63.06 | 100%: 100% from 0.0 s |
| 11 | 67 | 28.78 | 30.30 | 30.90 |  |  | 42.41 | 67%: 67% from 0.0 s |
| 11 | 50 | 21.05 | 22.38 | 23.26 |  |  | 35.48 | 50%: 50% from 0.0 s |
| 11 | 40 | 17.27 | 18.55 | 19.38 |  |  | 30.96 | 40%: 40% from 0.0 s |
| 11 | auto | 17.29 | 19.46 | 19.65 |  |  | 30.98 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 12 | 100 | 62.20 | 64.37 | 67.39 |  |  | 102.92 | 100%: 100% from 0.0 s |
| 12 | 67 | 35.51 | 37.83 | 40.34 |  |  | 65.22 | 67%: 67% from 0.0 s |
| 12 | 50 | 25.78 | 27.86 | 30.60 |  |  | 55.00 | 50%: 50% from 0.0 s |
| 12 | 40 | 21.36 | 23.20 | 26.19 |  |  | 49.65 | 40%: 40% from 0.0 s |
| 12 | auto | 21.16 | 23.02 | 26.00 |  |  | 50.44 | Auto: 50% from 0.0 s, 40% from 0.7 s |

## a) second pass: detail=auto hand=boom centre=squad,6 (ms)

| step | frame p50 | frame p95 | step-frame p95 | view base | sim step (GPU ticks) | frame max | world detail |
|---|---|---|---|---|---|---|---|
| 1 | 14.60 | 15.62 | 15.92 | 7.956 |  | 20.00 | Auto: 50% from 0.0 s, 40% from 0.9 s |
| 2 | 14.99 | 16.13 | 16.34 |  |  | 23.44 | Auto: 50% from 0.0 s, 40% from 0.9 s |
| 3 | 18.15 | 19.81 | 19.94 |  |  | 34.57 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 4 | 17.52 | 19.05 | 19.36 |  |  | 38.78 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 5 | 21.48 | 23.08 | 23.27 |  |  | 28.12 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 6 | 47.23 | 64.37 | 70.44 |  |  | 114.26 | Auto: 50% from 0.0 s, 40% from 0.3 s |
| 7 | 21.08 | 23.72 | 23.49 |  |  | 53.13 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 8 | 20.33 | 23.76 | 23.76 |  |  | 42.42 | Auto: 50% from 0.0 s, 40% from 0.6 s |
| 9 | 18.67 | 20.75 | 21.34 | 9.106 |  | 49.63 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 10 | 17.83 | 19.88 | 20.63 | 9.380 |  | 68.93 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 11 | 17.37 | 19.42 | 20.20 |  |  | 31.31 | Auto: 50% from 0.0 s, 40% from 0.7 s |
| 12 | 21.11 | 24.43 | 26.17 |  |  | 50.47 | Auto: 50% from 0.0 s, 40% from 0.7 s |

## c) Look's #1306 (slime at map scale), before 1d246ef78 and after 408be1d9f: bench=90 run=1:1 hand=idle screen=3840x2004 centre=larder,ZOOM viewpasses=120 (ms)

| build | zoom | detail | view prep pass (GPU) | CPU prepare p50 / p95 | view base | frame p50 | frame p95 |
|---|---|---|---|---|---|---|---|
| before 1d246ef78 | 3 | 100 | 0.437 | 0.83 / 1.02 | 21.934 | 27.49 | 28.39 |
| before 1d246ef78 | 3 | auto | 0.434 | 0.80 / 0.98 | 6.380 | 10.52 | 11.35 |
| before 1d246ef78 | 5 | 100 | 0.434 | 0.86 / 1.04 | 30.084 | 37.41 | 38.27 |
| before 1d246ef78 | 5 | auto | 0.434 | 0.81 / 1.01 | 9.595 | 14.14 | 15.06 |
| after 408be1d9f | 3 | 100 | 2.453 | 0.82 / 1.01 | 21.983 | 29.67 | 30.53 |
| after 408be1d9f | 3 | auto | 2.452 | 0.81 / 1.00 | 6.427 | 12.54 | 13.41 |
| after 408be1d9f | 5 | 100 | 2.453 | 0.83 / 1.01 | 30.414 | 39.82 | 40.62 |
| after 408be1d9f | 5 | auto | 2.453 | 0.83 / 1.04 | 6.824 | 13.30 | 14.27 |

## b) Auto detail #1279, before 2e7106971 and after 99d4bde7c (window about 180 s, vsync, Auto)

| build | run | how | px | seconds logged | seconds at detail=40 | detail seconds by value | gpu mean / most (ms) | wait mean |
|---|---|---|---|---|---|---|---|---|
| 2e7106971 | 1:8 | BENCH (Scott on the PC, no window) | 3840x2004 | 180 game s | see detail steps | Auto: 50% from 0.0 s, 40% from 0.6 s | - | - |
| 2e7106971 | 1:3 | BENCH (Scott on the PC, no window) | 3840x2004 | 180 game s | see detail steps | Auto: 50% from 0.0 s, 40% from 0.7 s | - | - |
| 99d4bde7c | 1:8 | BENCH (Scott on the PC, no window) | 3840x2004 | 180 game s | see detail steps | Auto: 50% from 0.0 s, 40% from 0.6 s | - | - |
| 99d4bde7c | 1:3 | BENCH (Scott on the PC, no window) | 3840x2004 | 180 game s | see detail steps | Auto: 50% from 0.0 s, 40% from 0.7 s | - | - |

wall 40095 s
