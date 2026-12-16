
## b) rerun (2026-12-12): Auto detail #1279, before 2e7106971 and after 99d4bde7c (window about 185 s, vsync, Auto). The b) table above opened no windows (a lost line in the runner); this one replaces it.

| build | run | how | px | seconds logged | seconds at detail=40 | detail seconds by value | gpu mean / most (ms) | wait mean |
|---|---|---|---|---|---|---|---|---|
| 2e7106971 | 1:8 | window, vsync | 1600x1000 | 21 | 7 | 100:1 85:1 75:2 67:5 60:2 50:3 40:7 | no gpu= (not in this build) | 14.5 |
| 2e7106971 | 1:3 | window, vsync | 1600x1000 | 19 | 6 | 100:1 85:3 75:1 67:1 60:6 50:1 40:6 | no gpu= (not in this build) | 14.9 |
| 99d4bde7c | 1:8 | window, vsync | 1600x1000 | 21 | 9 | 100:1 85:1 75:6 67:1 60:1 50:2 40:9 | 7.64 / 19.7 | 14.4 |
| 99d4bde7c | 1:3 | window, vsync | 1600x1000 | 19 | 4 | 100:1 85:5 75:2 67:1 60:2 50:4 40:4 | 8.41 / 30.5 | 14.8 |
