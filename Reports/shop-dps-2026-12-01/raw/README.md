# Shop DPS re-measure, 2026-12-01 (raw)

Raw output for the doc "Shop DPS: how it is worked out, and other ways"
(https://claude.ai/artifact/U3xcmpqWtAMrRVZYS3snk1). Main at 64be342.
The fit behind the shop's numbers (12-01 late) is in `../README.md`; the
files below are the earlier runs.

- `harness.patch`: the 11-27 CPU test (`dps_review_measure`, rounds.rs) and
  the DPS_PICK/DPS_MOCK keys (headless.rs), plus `DPS_EST=1` on `gunlab=`
  (runbot.rs), which prints the shop's estimate for the run's rules and exits.
- `cpu-measure.log`: `DPS_SEEDS=2,3,4 slime_mould-* --ignored dps_review_measure`;
  `python3 parse_cpu.py cpu-measure.log` gives ratios to the rifle.
- `gpu-arena.log`: `larder-world gunlab=D:S:30 gun=G deck=C arena=6` on
  lavapipe, planets 1 and 4, seeds 1-2 (`run1.sh`, `jobs*.txt`; jobs.txt
  was cut short and replaced by jobs2.txt plus two reruns);
  `python3 parse_gpu.py gpu-arena.log`.
- `print.log`: `dps::tests::print_numbers`.
- `chart.jsx`: the doc's chart module with its rows.

## A, B and C (12-01 evening)

- `prototype-a-c.patch`: everything in `src/` behind these runs. `dps::Cal`
  and `estimate_cal` (A's seven dials; `DPS_CAL=alpha,ring,pop,pierce,split,beta,bomb`
  with `DPS_EST=1` prints A's number), `LAB_CLOSE=move` in `arena_hand`
  (the walk-in fight), and `held=` (`Rounds::held_own`) in the gunlab line.
- `gpu-arena-ab.log`: 50 games, planet 1, seeds 1-3, 30 s, singles and
  combos. `python3 ab.py` (run from this folder) fits A at range, builds B
  and scores both; it writes `cal.json`. `ab_close.py` does the same on the
  11-27 CPU up-close numbers. `ab-chart.jsx` is the doc's A-vs-B chart.
- `gpu-hidden-fight.log`: the hidden-fight prototype, 96 games: 20 s on
  seeds 4-6, `mode=stand` (arena as above) and `mode=close`
  (`LAB_CLOSE=move`). `gpu-walkin-reference.log`: 48 walk-in games, 30 s,
  seeds 1-3. Both from `runC.sh JOBS LOG` with `jobs-*.txt`.
  `python3 C.py` scores C against A and today and prints the
  more-than-kills table. `c-chart.jsx` is the doc's C-vs-A chart.
- About 10 s of wall time per 20 s game on lavapipe (4 cores).
- The scripts read the scratch file names: `gpu-arena-a.log` to `-d.log`
  (here `gpu-arena.log` plus `gpu-arena-ab.log`), `c1.log` (here
  `gpu-hidden-fight.log`) and `c2.log` (here `gpu-walkin-reference.log`).
  Link those names before running.
