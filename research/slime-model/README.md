# An average model of the slime, measured and checked (2026-12-07)

Scott, 19:05Z: "Why do our predictions keep being wrong? Aren't we modeling
this? Don't we have mathematical equations for these simulations?" Then
19:06Z: "Do it" (measure the real rates in the game logs, fit the average
equations to them, check the fit against the replay runs, trust it only
where it matches, and log every prediction as a number before its run).
Report: `Reports/slime-model-2026-12-07/README.md`.

## Files

| File | What |
|---|---|
| `data.py` | parses a replay print (`sec`, `life`, `catch`, `energy`, `comp` lines) into per-second tables |
| `feat.py` | per-second income under an arm's rule, walkers in reach (shader radius), held flow |
| `rules.py` | each replay arm's rule (pace, carry, catchment k, food scale, dread, cycle) |
| `sim.py` | the stock model (below), mode A (kills given) and mode B (kills from a reference run) |
| `fit.py`, `holdout.py` | least-squares fit on N(t); family holdout |
| `layer1.py`, `closure.py`, `windows.py` | two closures tried and dropped (births from ready walkers and kills; births = min(energy, room)) |
| `rep3.sh`, `arms.txt`, `blind.txt` | the replay runs (lab build with the `comp` print; Scott's 12-06 planet 1 log) |
| `predictions.md`, `blind_predictions.txt` | the prediction log |

The `comp` print (lab only; the whole lab build is
`Reports/slime-model-2026-12-07/lab-comp.patch` against main): every second,
walkers, energy and ready walkers within reach of a held crystal and off it,
ready walkers' free neighbour cells / 8, and births, deaths and moves
between the two since the last second.

## The model (sim.py)

One body, per second (u = upkeep, 0.006 a walker a second):

- income I: each held crystal's flow x 1.2 (walkers stack on its cells),
  capped by the rule (catchment k x u x walkers in reach; dread D / (D + dread))
- waste W = I x w(ebar), w = clip(w0 + w1 (ebar - 0.5)) per carry: food a full
  walker can't hold
- births B = min(pace cap 0.005 N + 1 when kills stick is on,
  beta x s_free x N x g(ebar)), g = share above e0 up to the carry,
  s_free = free walker slots / 65,536 (the engine's child-slot draw)
- E' = I - W - u N - 0.2 B - ebar K; N' = B - K - other deaths

Eight numbers are fitted (`P_all.npy`, the fit the blind predictions used,
made on the first copies of the runs; a refit on the repo's raw files gives
close values): e_start 0.2 (the measured start is
0.5 to 0.64: a sign the energy part is still wrong), waste w0/w1 0.13/1.51
(carry 1) and 0.02/1.63 (carry 2), beta 0.053 (carry 1) and 0.95 (carry 2),
e0 0.72.

## Reproduce

```
cd research/slime-model
python3 holdout.py        # family holdout, writes holdout.json
python3 score_blind.py    # the blind test against predictions in blind_predictions.txt
```
New runs: build the lab (`git apply Reports/slime-model-2026-12-07/lab-comp.patch`),
then `REPLAY=<his 12-06 planet 1 log> OUT=$PWD/rep3 xargs -P 4 -L 1 ./rep3.sh < arms.txt`
and gzip the `.out` files into the report's `raw/`.
