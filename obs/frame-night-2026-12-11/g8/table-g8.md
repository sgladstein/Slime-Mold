
## g8) planet 8's base pass before d86021f99 and after 27eb35841 (#1427 flower heads, #1429, #1428 crest cells), own shaders, one warm-up discarded, bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120 (ms, each pass timed alone, median)

| run | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | variant |
|---|---|---|---|---|---|---|---|---|---|---|---|
| g8-before-r1 | 728 x 456 | zoom 6 at 667,295 | 23.01 | 24.34 | 120 | 20.149 | 12.169 | 4.724 | 1.778 | 0.919 | own |
| g8-after-r1 | 728 x 456 | zoom 6 at 667,295 | 22.65 | 23.96 | 120 | 19.759 | 11.789 | 4.740 | 1.775 | 0.900 | own |
| g8-before-r2 | 728 x 456 | zoom 6 at 667,295 | 23.06 | 24.33 | 120 | 20.203 | 12.204 | 4.736 | 1.783 | 0.920 | own |
| g8-after-r2 | 728 x 456 | zoom 6 at 667,295 | 22.90 | 24.23 | 120 | 20.006 | 11.948 | 4.797 | 1.798 | 0.904 | own |
| g8-before-r3 | 728 x 456 | zoom 6 at 667,295 | 23.30 | 24.61 | 120 | 20.472 | 12.377 | 4.800 | 1.809 | 0.924 | own |
| g8-after-r3 | 728 x 456 | zoom 6 at 667,295 | 23.00 | 24.30 | 120 | 20.119 | 12.016 | 4.826 | 1.809 | 0.906 | own |

base means: before 12.250, after 11.918, after minus before -0.332
