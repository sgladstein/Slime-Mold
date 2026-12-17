
## g4) planet 8's base pass, bisect after the import: e4ae063be (10.435 ms in g3) to d275fa9ed (12.71), bad above 11.5 ms, one run a commit (bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120; ms, each pass timed alone, median)

| commit | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f59473465 2026-12-12 Merge pull request #1344 from claude/route-idle-fix-1797051277 | 728 x 456 | zoom 6 at 667,295 | 20.82 | 22.41 | 120 | 18.204 | 10.385 | 4.567 | 1.891 | 0.837 | good |
| d4a6bdd3d 2026-12-12 Merge pull request #1365 from claude/project-thread-2m0hck | 728 x 456 | zoom 6 at 667,295 | 23.25 | 24.54 | 120 | 20.553 | 12.529 | 4.725 | 1.783 | 0.906 | bad |
| a637bc501 2026-12-12 Merge pull request #1357 from claude/shield-rock-1797064973 | 728 x 456 | zoom 6 at 667,295 | 20.86 | 22.17 | 120 | 18.043 | 10.245 | 4.539 | 1.878 | 0.825 | good |
| b3b133ec8 2026-12-12 Merge pull request #1360 from claude/project-thread-s06sbm | 728 x 456 | zoom 6 at 667,295 | 20.87 | 22.19 | 120 | 18.204 | 10.335 | 4.577 | 1.893 | 0.830 | good |
| 15aaffa7e 2026-12-12 Merge pull request #1362 from claude/project-thread-o4gy5p | 728 x 456 | zoom 6 at 667,295 | 22.43 | 23.73 | 120 | 19.749 | 11.862 | 4.688 | 1.766 | 0.832 | bad |
| 12f060988 2026-12-12 Merge pull request #1361 from claude/project-thread-s06sbm | 728 x 456 | zoom 6 at 667,295 | 20.87 | 22.07 | 120 | 18.060 | 10.246 | 4.538 | 1.877 | 0.829 | good |
| 83e33242f 2026-12-12 Merge pull request #1362 from claude/project-thread-o4gy5p | 728 x 456 | zoom 6 at 667,295 | 22.43 | 23.71 | 120 | 19.730 | 11.849 | 4.681 | 1.764 | 0.831 | bad |

- after the import (e4ae063be..d275fa9ed), limit 11.5 ms: first bad is 83e33242f (2026-12-12 Merge pull request #1362 from claude/project-thread-o4gy5p), base 11.849 ms; the one before, 12f060988, base 10.246 ms
