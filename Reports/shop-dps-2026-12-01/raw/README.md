# Shop DPS re-measure, 2026-12-01 (raw)

Raw output for the doc "Shop DPS: how it is worked out, and other ways"
(https://claude.ai/artifact/U3xcmpqWtAMrRVZYS3snk1). Main at 64be342.
Not a report yet: kept here so the numbers outlive the cloud session.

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
