
## b) at 4K, windows maximised (2026-12-16): Auto detail #1279, before 2e7106971 and after 99d4bde7c (window about 185 s, vsync, Auto). The rerun above was at 1600x1000, the size the game opens at; this one replaces it.

| build | run | how | px | seconds logged | seconds at detail=40 | detail seconds by value | gpu mean / most (ms) | wait mean |
|---|---|---|---|---|---|---|---|---|
| 2e7106971 | 1:8 | window, vsync | 1600x1000 | 21 | 11 | 100:1 85:1 75:2 67:1 60:3 50:2 40:11 | no gpu= (not in this build) | 14.5 |
| 2e7106971 | 1:3 | window, vsync | 2560x1490 | 19 | 15 | 75:1 67:1 60:1 50:1 40:15 | no gpu= (not in this build) | 15 |
| 99d4bde7c | 1:8 | window, vsync | 2560x1490 | 21 | 17 | 75:1 67:1 60:1 50:1 40:17 | 11.3 / 25.8 | 14.5 |
| 99d4bde7c | 1:3 | window, vsync | 2560x1490 | 19 | 12 | 75:1 67:1 60:4 50:1 40:12 | 9.96 / 34.3 | 14.9 |
