
## g7) planet 8's base pass by shader variant (obs/base-cost-2026-12-22 of d5733730c, LARDER_VIEW_WGSL) on 87f2b544d, bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120 (ms, each pass timed alone, median)

| run | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | variant |
|---|---|---|---|---|---|---|---|---|---|---|---|
| g7-v-today-r1-1 | 728 x 456 | zoom 6 at 667,295 | 22.87 | 24.17 | 120 | 19.989 | 12.062 | 4.686 | 1.763 | 0.918 | v-today |
| g7-v-noferns-r1 | 728 x 456 | zoom 6 at 667,295 | 22.72 | 24.02 | 120 | 19.832 | 11.876 | 4.709 | 1.773 | 0.918 | v-noferns |
| g7-v-today-r1-2 | 728 x 456 | zoom 6 at 667,295 | 23.11 | 24.44 | 120 | 20.242 | 12.223 | 4.744 | 1.788 | 0.921 | v-today |
| g7-v-noflowers-r1 | 728 x 456 | zoom 6 at 667,295 | 22.85 | 24.15 | 120 | 19.953 | 11.955 | 4.737 | 1.784 | 0.920 | v-noflowers |
| g7-v-today-r2-1 | 728 x 456 | zoom 6 at 667,295 | 23.19 | 24.51 | 120 | 20.386 | 12.319 | 4.782 | 1.803 | 0.922 | v-today |
| g7-v-noferns-r2 | 728 x 456 | zoom 6 at 667,295 | 23.03 | 24.31 | 120 | 20.212 | 12.111 | 4.800 | 1.811 | 0.924 | v-noferns |
| g7-v-today-r2-2 | 728 x 456 | zoom 6 at 667,295 | 23.34 | 24.67 | 120 | 20.468 | 12.372 | 4.801 | 1.810 | 0.925 | v-today |
| g7-v-noflowers-r2 | 728 x 456 | zoom 6 at 667,295 | 23.11 | 24.35 | 120 | 20.223 | 12.114 | 4.800 | 1.809 | 0.924 | v-noflowers |
| g7-87f2-today-r1 | 728 x 456 | zoom 6 at 667,295 | 23.36 | 24.64 | 120 | 20.523 | 12.399 | 4.815 | 1.815 | 0.926 | v-today |
| g7-de93-own-r1 | 728 x 456 | zoom 6 at 667,295 | 23.69 | 25.04 | 120 | 20.784 | 12.727 | 4.804 | 1.811 | 0.871 | own |
| g7-87f2-today-r2 | 728 x 456 | zoom 6 at 667,295 | 23.38 | 24.68 | 120 | 20.488 | 12.392 | 4.802 | 1.810 | 0.926 | v-today |
| g7-de93-own-r2 | 728 x 456 | zoom 6 at 667,295 | 23.66 | 24.99 | 120 | 20.769 | 12.720 | 4.801 | 1.810 | 0.872 | own |

Control (a broken copy of v-today): rc 101, 0 view frames; swap proven: True
