
## g5) planet 8's base pass by shader variant (obs/base-cost-2026-12-16 of 42c6f82f9, LARDER_VIEW_WGSL) on f46cac9d4, bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120 (ms, each pass timed alone, median)

| run | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | variant |
|---|---|---|---|---|---|---|---|---|---|---|---|
| g5-v-today-r1-1 | 728 x 456 | zoom 6 at 667,295 | 23.14 | 24.45 | 120 | 20.290 | 12.407 | 4.687 | 1.765 | 0.880 | v-today |
| g5-v-base-notrees-r1 | 728 x 456 | zoom 6 at 667,295 | 22.45 | 23.75 | 120 | 19.622 | 11.705 | 4.709 | 1.772 | 0.880 | v-base-notrees |
| g5-v-today-r1-2 | 728 x 456 | zoom 6 at 667,295 | 23.42 | 24.73 | 120 | 20.577 | 12.587 | 4.752 | 1.791 | 0.882 | v-today |
| g5-v-base-nofloor-r1 | 728 x 456 | zoom 6 at 667,295 | 22.77 | 24.05 | 120 | 19.903 | 11.936 | 4.739 | 1.785 | 0.882 | v-base-nofloor |
| g5-v-today-r1-3 | 728 x 456 | zoom 6 at 667,295 | 23.37 | 24.66 | 120 | 20.701 | 12.667 | 4.783 | 1.803 | 0.884 | v-today |
| g5-v-nosites-r1 | 728 x 456 | zoom 6 at 667,295 | 21.51 | 22.79 | 120 | 18.709 | 12.318 | 4.784 | 0.126 | 0.919 | v-nosites |
| g5-v-today-r2-1 | 728 x 456 | zoom 6 at 667,295 | 23.53 | 24.84 | 120 | 20.705 | 12.670 | 4.784 | 1.803 | 0.884 | v-today |
| g5-v-base-notrees-r2 | 728 x 456 | zoom 6 at 667,295 | 22.86 | 24.17 | 120 | 20.014 | 11.947 | 4.803 | 1.811 | 0.885 | v-base-notrees |
| g5-v-today-r2-2 | 728 x 456 | zoom 6 at 667,295 | 23.65 | 24.92 | 120 | 20.787 | 12.730 | 4.803 | 1.811 | 0.885 | v-today |
| g5-v-base-nofloor-r2 | 728 x 456 | zoom 6 at 667,295 | 23.01 | 24.33 | 120 | 20.155 | 12.087 | 4.802 | 1.810 | 0.884 | v-base-nofloor |
| g5-v-today-r2-3 | 728 x 456 | zoom 6 at 667,295 | 23.65 | 25.04 | 120 | 20.794 | 12.729 | 4.802 | 1.810 | 0.885 | v-today |
| g5-v-nosites-r2 | 728 x 456 | zoom 6 at 667,295 | 21.61 | 22.91 | 120 | 18.790 | 12.385 | 4.802 | 0.126 | 0.919 | v-nosites |

Control (a broken copy of v-today): rc 101, 0 view frames; swap proven: True
