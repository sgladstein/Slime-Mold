
## g3) planet 8's base pass: keys on d275fa9ed, then a bisect from 68402e8b6 (bench=15 run=1:8 hand=boom screen=3840x2004 centre=larder,6 detail=40 viewpasses=120; ms, each pass timed alone, median)

| run | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | keys |
|---|---|---|---|---|---|---|---|---|---|---|---|
| g3-baseline-r1-1 | 728 x 456 | zoom 6 at 667,295 | 23.56 | 24.80 | 120 | 20.664 | 12.661 | 4.776 | 1.798 | 0.862 |  |
| g3-bare_rock-r1 | 728 x 456 | zoom 6 at 667,295 | 23.41 | 24.65 | 120 | 20.331 | 12.335 | 4.651 | 1.932 | 0.843 | try=old_rock:no_foot |
| g3-baseline-r1-2 | 728 x 456 | zoom 6 at 667,295 | 23.62 | 24.92 | 120 | 20.772 | 12.718 | 4.803 | 1.811 | 0.864 |  |
| g3-cliffs-r1 | 728 x 456 | zoom 6 at 667,295 | 23.52 | 24.82 | 120 | 20.648 | 12.665 | 4.651 | 1.915 | 0.870 | try=cliffs:none |
| g3-baseline-r1-3 | 728 x 456 | zoom 6 at 667,295 | 23.63 | 24.94 | 120 | 20.761 | 12.724 | 4.802 | 1.810 | 0.864 |  |
| g3-solid_faces-r1 | 728 x 456 | zoom 6 at 667,295 | 23.64 | 24.98 | 120 | 20.766 | 12.725 | 4.801 | 1.811 | 0.864 | try=shoot_down:off |
| g3-baseline-r2-1 | 728 x 456 | zoom 6 at 667,295 | 23.61 | 24.87 | 120 | 20.758 | 12.715 | 4.801 | 1.811 | 0.863 |  |
| g3-bare_rock-r2 | 728 x 456 | zoom 6 at 667,295 | 23.41 | 24.75 | 120 | 20.334 | 12.327 | 4.649 | 1.930 | 0.843 | try=old_rock:no_foot |
| g3-baseline-r2-2 | 728 x 456 | zoom 6 at 667,295 | 23.77 | 24.94 | 120 | 20.768 | 12.725 | 4.802 | 1.811 | 0.864 |  |
| g3-cliffs-r2 | 728 x 456 | zoom 6 at 667,295 | 23.46 | 24.78 | 120 | 20.590 | 12.628 | 4.640 | 1.911 | 0.869 | try=cliffs:none |
| g3-baseline-r2-3 | 728 x 456 | zoom 6 at 667,295 | 23.62 | 24.93 | 120 | 20.760 | 12.716 | 4.802 | 1.811 | 0.864 |  |
| g3-solid_faces-r2 | 728 x 456 | zoom 6 at 667,295 | 23.63 | 24.94 | 120 | 20.766 | 12.721 | 4.802 | 1.810 | 0.864 | try=shoot_down:off |

No switch turns off only the trees. Bisect by base, bad above 9.56 ms, one run a commit:

| commit | cells | camera | frame p50 | frame p95 | view frames | view total | base | prep | trees | compose | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 63db68ca2 2026-12-11 Merge pull request #1274 from claude/project-thread-8uelb3 | 728 x 456 | zoom 6 at 667,295 | 20.68 | 22.11 | 120 | 18.048 | 10.500 | 4.640 | 1.798 | 0.737 | bad |
| cb1430781 2026-12-01 Merge pull request #1034 from claude/project-thread-du0n6i | 728 x 456 | zoom 6 at 667,295 | 13.61 | 14.66 | 120 | 11.429 | 7.512 | 3.017 | - | 0.666 | good |
| 1f4332548 2026-12-03 Merge pull request #1152 from claude/project-thread-et7i1v | 728 x 456 | zoom 6 at 667,295 | 14.08 | 15.40 | 120 | 11.939 | 7.528 | 3.496 | - | 0.667 | good |
| 9557ffaa2 2026-12-05 Merge pull request #1209 from claude/project-thread-8iu6no | 728 x 456 | zoom 6 at 667,295 | 22.46 | 23.75 | 120 | 20.385 | 15.052 | 4.344 | - | 0.724 | bad |
| 37fca5014 2026-12-04 Merge pull request #1184 from claude/project-thread-0is1bo | 728 x 456 | zoom 6 at 667,295 | 19.98 | 21.28 | 120 | 18.052 | 13.148 | 3.905 | - | 0.724 | bad |
| c59399e0c 2026-12-04 Merge pull request #1166 from claude/project-thread-5jd8cu | 728 x 456 | zoom 6 at 667,295 | 14.64 | 15.94 | 120 | 12.507 | 7.798 | 3.798 | - | 0.670 | good |
| 2cafcafc0 2026-12-04 Merge pull request #1170 from claude/project-thread-gx8z9a | 728 x 456 | zoom 6 at 667,295 | 18.82 | 20.17 | 120 | 16.687 | 11.844 | 3.855 | - | 0.728 | bad |
| f521d9825 2026-12-04 Merge pull request #1172 from claude/project-thread-5jd8cu | 728 x 456 | zoom 6 at 667,295 | 14.78 | 16.13 | 120 | 12.613 | 7.927 | 3.769 | - | 0.671 | good |
| c70e8c575 2026-12-04 Merge pull request #1176 from claude/project-thread-0is1bo | 728 x 456 | zoom 6 at 667,295 | 14.87 | 16.24 | 120 | 12.703 | 7.997 | 3.768 | - | 0.671 | good |
| fa39d0a6f 2026-12-04 Merge pull request #1171 from claude/project-thread-eu230o | 728 x 456 | zoom 6 at 667,295 | 15.03 | 16.41 | 120 | 12.861 | 8.071 | 3.856 | - | 0.672 | good |
| e4ae063be 2026-12-11 Merge pull request #1287 from claude/project-thread-8iu6no | 728 x 456 | zoom 6 at 667,295 | 20.48 | 21.95 | 120 | 17.950 | 10.435 | 4.612 | 1.787 | 0.741 | bad |

- before the import (68402e8b6..63db68ca2): first bad is 2cafcafc0 (2026-12-04 Merge pull request #1170 from claude/project-thread-gx8z9a), base 11.844 ms; the one before, fa39d0a6f, base 8.071 ms
- after the import (e4ae063be..d275fa9ed): already bad where it starts, e4ae063be base 10.435 ms, so there is no first bad commit to find at this limit
