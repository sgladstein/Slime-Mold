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
combination it is still about 1.3 to 1.6 times off either way. The second
half of the pick, below, was meant to close that gap; it does not, but it
shows what the number cannot.

## The test fight in the box (2026-12-02)

The shop fights the gun as it stands, hidden, in the gun range's box
(`src/bin/larder-world/testfight.rs`, on `rangebox::offscreen_box` and its
`FightTally`), against the planet ahead's slime: 3 soldiers, 20 game
seconds, a lump that stands 20 cells off ("Standing") and a charge that
pours at the squad ("Charged"), two seeds each. It runs about 4 ms of each
shop frame and finishes in 25 to 60 s of wall time on the software GPU
(untimed on the 1070). The 48 guns below were run with
`testfight=DEPTH:1 gun= deck=` on lavapipe.

**As a DPS it is worse than the fitted formula.** Its kills a second over
the plain rifle's, scored on the same arena fights as the fit
(`raw/box_vs.py`, median off by, 31 guns on planets 1, 3 and 5; the
fitted formula was fitted on 24 of them):

| | standing | walking in / charged | planet-1 combinations, standing | walking in |
|---|---|---|---|---|
| fitted formula | x1.00 | x1.01 | x1.58 | x1.44 |
| box, kills a second | x1.63 | x1.78 | x3.29 | x2.34 |
| box, best 3 seconds | x1.43 | x1.40 | x2.09 | x1.88 |

The box holds 1,200 to 1,600 walkers, so a strong gun runs out of slime:
from a few seconds in, its kills are what is left, and Blast, Pierce
Blast and Trigger Blast Blast all read alike. A bigger box would be a
small arena, back to the 30 to 100 s fights the fit ran on. So the shop
shows no kills a second from it (they still colour a tried-on card's
line, green only when both tries beat both).

**What it shows instead** (`raw/test_fight_table.py`, seed 1; "all in"
is the time to kill the whole box, else the kills in 20 s):

| Planet | Gun | Standing | held | health lost | Charged | held | health lost |
|---|---|---|---|---|---|---|---|
| 1 | rifle | 971 killed | 0/242 | 0.01 | 1437 killed | 0/245 | 0.35 |
| 1 | rifle blast | all in 11 s | 22/122 | 0.01 | all in 7-10 s | 15/97 | 0.01 |
| 1 | rifle bomb | 79-85 killed | 0/120 | 0.00 | 235-278 killed | 0/224 | 0.00 |
| 1 | rifle wide blast | all in 9-10 s | 20/94 | 0.01 | all in 6 s | 4/64 | 0.04 |
| 1 | scattergun | 550-599 killed | 0/540 | 0.01 | 1305-1402 killed | 0/572 | 0.40 |
| 3 | rifle | 1260 killed | 0/266 | 1.27 | 1467-1649 killed | 0/265 | 0.44 |
| 3 | rifle blast | all in 17-19 s | 150/181 | 1.06 | all in 8-9 s | 28/113 | 0.03 |
| 3 | rifle wide blast | 1260 killed | 264/266 | 1.27 | all in 6 s in 1 of 2, 1467 | 143/166 | 0.15 |
| 3 | scattergun | 1262 killed | 0/624 | 2.48 | 1477-1593 killed | 0/604 | 0.95 |
| 5 | rifle | 1244 killed | 0/280 | 1.44 | 1478 killed | 0/278 | 0.83 |
| 5 | rifle blast | all in 6 s in 1 of 2, 1205 | 146/179 | 0.84 | all in 7 s in 1 of 2, 1589 | 141/180 | 0.46 |
| 5 | rifle wide blast | 1244 killed | 278/280 | 1.44 | 1478 killed | 277/278 | 0.83 |

- **Wide Blast on planets 3 and 5 holds every shot standing.** That slime
  walks onto a squad that stands, the wide ring reaches the soldiers, and
  264 of 266 and 278 of 280 shots go off as plain bullets: the same kills
  and the same health lost as the bare rifle. The fitted formula still
  says 3.0 and 6.9 times the rifle standing there. This is the case the
  test fight is for.
- **A plain blast is a coin toss on planet 5**: one seed kills the box in
  6 s with 8 shots held, the other holds 138 of 140. The shop shows it as
  a range.
- **Bomb** kills a tenth to a fifth of what the rifle kills and costs no
  health: its throw is its work, which the box does not count.
- **Health lost** sorts guns the number cannot: on planet 3 the
  scattergun loses 2.5 soldiers' health standing where the rifle loses
  1.3.

In the shop ([test-fight-shop.png](test-fight-shop.png), planet 4's
shop with a scattergun; [test-fight-tried-on.png](test-fight-tried-on.png),
Pierce tried on the rifle before planet 2):

The first batch (12-01) took the landing off the clock twice (`Game::time`
already counts from it), so its tries ran past 20 s and a quick clear
read 0 s. It was fixed before this batch, whose best-3-seconds scores
match the first batch's (that measure reads the tally's own seconds).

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
- `raw/gpu-test-fight.log`: the test fight's 48 guns (16 a planet, seed
  1, `testfight=DEPTH:1 gun= deck=`, 20 to 60 s each on lavapipe);
  `raw/box_vs.py` scores it against the arena (`python3 box_vs.py
  gpu-test-fight.log peak` or `rate`, from `raw/`), and
  `raw/test_fight_table.py` prints it as the shop words it.
