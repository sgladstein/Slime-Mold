# Shop DPS fitted to the game (2026-12-01)

The owner asked (20:08Z) how the shop's DPS is worked out and what else
could be done, then picked "Fitted formula plus a test fight" on a card
(22:15Z). The doc with the whole review, the A-against-B test and the
hidden-fight prototype: https://claude.ai/artifact/U3xcmpqWtAMrRVZYS3snk1.
This folder keeps the fit behind the shop's numbers; [raw/README.md](raw/README.md) lists
the earlier runs.

## What the shop shows now

`dps::fitted_pair`: the bare formula (`dps::estimate`, every shot landing
in solid slime) with seven parts scaled by dials fitted in the game
(`dps::Cal`, `dps::FITS`), once for standing at range and once for
walking straight into the slime. A gun shows "standing / walking in"; the
plain rifle is 10 in both. A turret keeps one number, on the standing
dials. Planets between 1, 3 and 5 take a straight line; 6 to 12 take
planet 5's until timed on the GTX 1070.

## The fit

162 fights in the gun lab's arena on lavapipe: planets 1, 3 and 5, run
seeds 1 to 3, 30 s, 6 soldiers, each card alone on the rifle (Rate, Blast,
Wide, Scatter, Pierce, Split, Bomb) and the scattergun bare, standing
(`arena=6`) and walking in (`arena=6:close`). The measure is kills a
soldier-second alive (`alive_secs`, as planets 3 and 5 wipe the squad),
over the plain rifle's on the same seed, the median of the three seeds
(one seed in three can run away: planet 3 walking in, Rate was 2.3, 2.1
and 5.2 times the rifle). Each dial is the closed form that makes its
card's number match (`raw/fit.py`); the pop is a least-squares fit over
Wide and Scatter.

What the game measured, against the plain rifle (median of 3 seeds):

| Card alone | P1 stand | P1 walk in | P3 stand | P3 walk in | P5 stand | P5 walk in |
|---|---|---|---|---|---|---|
| Rate | 1.76 | 2.28 | 1.63 | 2.28 | 1.82 | 2.24 |
| Blast | 5.26 | 1.76 | 1.59 | 1.08 | 2.76 | 1.42 |
| Wide | 1.51 | 1.57 | 2.09 | 2.79 | 2.40 | 3.26 |
| Scatter | 1.31 | 1.78 | 1.55 | 1.73 | 1.73 | 1.56 |
| Pierce | 2.17 | 3.83 | 1.71 | 2.00 | 2.19 | 1.63 |
| Split | 2.10 | 3.14 | 1.89 | 2.54 | 2.04 | 2.60 |
| Bomb | 0.42 | 0.40 | 0.24 | 0.10 | 0.30 | 0.10 |
| Scattergun | 1.05 | 0.95 | 0.87 | 0.81 | 1.12 | 1.18 |

The bare formula said Rate 2.0, Blast 5.8 on planet 1 (2.9 on 3 and 5,
where the bot had bought heavier shots), Wide 1.56, Scatter 1.69, Pierce
2.0, Split 2.5, Bomb 1.0 and the scattergun 2.4.

What it shows:
- **Blast is held walking in** (`Rounds::reaches_squad`): 5.3x standing on
  planet 1, 1.8x walking in. The reason for two numbers.
- **Bomb kills less than the bare rifle** everywhere (0.1x to 0.4x): its
  work is the throw, which is not kills. The shop now says so ("-6 DPS");
  what it is worth shows in the hidden fight's health lost, not here.
- **More shots are worth less than their count standing** (fire rate to
  the power 0.70 to 0.87; the scattergun's pellets and bullets to 0.16 to
  0.40), and a little more walking in (rate to 1.16 to 1.19): the next
  shot lands where the last one cleared.
- **Wide pops more up close** on planets 3 and 5 (2.8x and 3.3x).

## How far off it still is

On combinations it was not fitted on (planet 1, seeds 1-3, kills over the
rifle's; `raw/combo_check.py`, `raw/combo_close.py`):
- standing, 13 builds: median off by x1.25, worst x1.98 (the bare formula
  x1.39, worst x4.93, the scattergun with Blast);
- walking in, 7 builds: median off by x1.62, worst x2.68 (bare x1.52,
  worst x10.6, Wide Blast). The bare formula ranked Wide Blast, the worst
  of the seven in the game, first; the fit ranks Pierce Blast, the best,
  first. But it reads blast combinations low walking in: a blast that goes
  off at a second hit or is carried out (Pierce, Trigger) lands away from
  the squad and is not held, and the one walking-in ring dial holds it
  anyway (Trigger Blast Blast 0.37x of what it killed). A ring dial for
  the first hit only is the next thing to try.

So the fit removes the large misreads and ranks better, but on a
combination it is still about 1.3 to 1.6 times off either way. Getting
combinations right is the second half of the pick: a short hidden fight of
the exact gun in the gun range's box, which also reports blasts held and
health lost.

## Files

- `raw/jobs-fit-stand.txt`, `raw/jobs-fit-close.txt`: the jobs
  (`depth seed secs gun deck mode`); `raw/runF.sh JOBS LOG` runs them
  (absolute paths). The logs here were made with the prototype key
  `LAB_CLOSE=move`, which became `arena=6:close`.
- `raw/gpu-fit-stand.log`, `raw/gpu-fit-close.log`: the 162 gunlab lines.
- `raw/fit.py`: `python3 fit.py gpu-fit-stand.log gpu-fit-close.log` from
  `raw/`, with the game built (`DPS_EST=1` prints the bare estimate for the
  run's rules); writes `fits.json`, whose numbers are `dps::FITS`.
- About 20 s of wall time per planet-1 fight on 4 cores, 30 to 100 s on
  planets 3 and 5 with two streams.
