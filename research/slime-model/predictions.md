# Prediction log

Every prediction about the slime is written here, as a number, before the
run that tests it, and scored after. Started 2026-12-07 on Scott's ask
("Why do our predictions keep being wrong? ... Do it"), thread "Find what
makes slime fights fun".

Format: date and time written | what is predicted | by what (model, version,
or reasoning) | the run that tests it | result | scored.

## 2026-12-07 19:28Z: six rule variants never run before

Model `sim.py` (stock model: births = min(pace, beta x s_free x N x g(ebar)),
income x (1 - waste(ebar)), energy stock), parameters fitted on the 20
replay arms of the catchment test, mode B (kills and crystals held taken
from the kills-stick run of Scott's 12-06 planet 1 replay, kills scaled by
(N / N_ref)^0.7). Raw: `blind_predictions.txt`. Runs: `blind.txt` on the
same replay.

| Arm | Keys | Slime / landing 1:00 2:00 3:00 4:00 | Regrowth by minute 1-2 2-3 3-4 |
|---|---|---|---|
| stick1pct | `set=ceiling_pace=0.01` | 1.29 1.30 1.46 1.63 | 1.01 1.23 1.28 |
| c6b1 | caps off, carry 1, `catch_k=6 catch_pay=1` | 0.86 0.41 0.23 0.13 | 0.00 0.23 0.25 |
| p16 | caps off, carry 2, `catch_k=16 catch_pay=1` | 1.16 0.95 0.91 0.88 | 0.67 0.91 0.93 |
| tight05b1 | caps off, carry 1, `spring_auto=0.5` | 0.86 0.48 0.37 0.35 | 0.17 0.64 0.88 |
| dread20 | caps off, carry 1, `catch_dread=20` | 1.14 0.91 0.74 0.76 | 0.64 0.64 1.04 |
| food075 | caps off, carry 2, `spring_auto=0.75` | 0.96 0.77 0.74 0.79 | 0.65 0.94 1.12 |

Result (scored 19:35Z, `score_blind.py`): regrowth by minute, actual

| Arm | Actual 1-2 2-3 3-4 | Error |
|---|---|---|
| stick1pct | 0.57 1.17 1.40 | +0.44 +0.06 -0.12 |
| c6b1 | 0.04 0.13 0.36 | -0.04 +0.10 -0.11 |
| p16 | 0.73 1.27 1.72 | -0.06 -0.36 -0.79 |
| tight05b1 | 0.22 0.59 0.92 | -0.05 +0.05 -0.04 |
| dread20 | 0.30 0.97 1.48 | +0.34 -0.33 -0.44 |
| food075 | 0.56 1.11 1.15 | +0.09 -0.17 -0.03 |

Mean error 0.20 (the rule of thumb "caps off 100%, pace cap its pace" 0.43);
11 of 18 within 0.15; pass or fail on the 60% line right on 14 of 18 (rule of
thumb 10). Scored: **useful for ranking, not for a result near the line.**
