# Can a number say how hard a planet feels? (2026-12-07)

Scott, 2026-12-07 02:04Z: "Do we have a good way to measure difficulty?" Then, on the plan
to check the fight metrics against the games he called too hard or too easy: "Test it out"
(02:04Z). At 03:36Z: "run an adversary review questioning if you are properly measuring
difficulty" (its findings are folded in below, *Adversarial review*). Nothing was tuned.

## In short

- **A bot can flag a build that breaks the squad, but it cannot yet grade difficulty as he
  feels it.** A fixed squad playing his 11-15 opening (`hand=greedy`) for 4 minutes is
  wiped on every map of the 12-04 build he called "way harder" (8 of 8) and on 2 of 4
  shared maps of the 12-03 build, and never on a build he called easy (0 of 27 games).
- **The finer step he felt most, 11-21 "holy ... harder" against 11-22 "so much easier", is
  small for the bot**: on the same map the 11-21 build scores higher on 10 of 12 maps (sign
  test p 0.04), but by about 10 points on a 0-100 scale, inside one map's noise. A
  10-minute window does not make it cleaner.
- **His own logs separate his calls well, but mostly by how the round ended.** The
  regrowth share (what he killed that grew back) has AUC 0.92 between hard and easy rounds,
  but "not won" alone has 0.85, and among won rounds the regrowth share has 0.61.
- **What is missing is labels, not formulas**: 3 hard and 5 easy sittings, from two short
  stretches. A one-key 1-5 rating at the end of each planet would give tens of labels a
  week.
- **Today's main** (9409c4f, unplayed) scores 39 on the shared maps, between the 11-22 builds
  (22-27) and 12-03 (65): a wipe on shared map run 1 step 2 and on Yavor, 0-31 elsewhere.

## His calls

`research/difficulty/labels.py` holds each sitting he judged, as UTC windows over the
play-log `when=` stamps, with his words and where they are recorded.

| Sitting (UTC) | Builds | His words | Label |
|---|---|---|---|
| 11-18 22:05 to 22:30, planets 3-4 | 2190 | planet 3 too easy (the sleep gun); Mist turrets stopped everything | easy |
| 11-20 23:00 to 11-21 07:00 | 2736-2978 | "holy ... did it get harder"; next night "so much easier" than this | hard |
| 11-22 03:50 to 04:50 | 3072, 3087 | "so much easier" than 11-20 night; wants in between | easy |
| 11-22 07:10 to 08:35 | 3121 | "I just beat the whole game. Still too easy" | easy |
| 11-22 20:45 to 21:25 | 3182 | "still too easy" | easy |
| 11-25 23:40 to 11-27 05:20 | 3585-3627 | no words on the sitting; 11-28 "I keep saying this every time I play" | easy? (left out) |
| 11-28 03:35 to 06:05 | 3673 | "difficulty needs to be kicked up another notch" | easy |
| 12-03 04:15 to 04:35, planet 2 | 4522 | "Planet 2 was so hard" (ten tries on Yavor) | hard |
| 12-04 05:00 to 06:50 | 4592 | "way harder and less fun" | hard |
| 12-06 05:45 to 06:10, planet 1 | 4847 | gave up at 17:09, every cleared crystal refilled | grind (left out) |

## His logs: which numbers separate

`python3 research/difficulty/label_check.py LOGS` on the 200 logs of the `play-logs`
branch (120 planet rounds of 30 s or more; 16 hard and 23 easy rounds of 60 s or more).
Output: [data/label-check.txt](data/label-check.txt); every round: [data/rounds.csv](data/rounds.csv).
AUC is the chance a hard round's number is above an easy one's (0.5 none, 1 always).

| Number | AUC (90% bootstrap) | Planets 1-2 only |
|---|---|---|
| Regrowth share (whole round) | 0.92 [0.83, 0.98] | 0.93 |
| Slime's peak over landing | 0.87 [0.77, 0.96] | 0.90 |
| Treadmill time | 0.86 [0.74, 0.96] | 0.92 |
| Not won (review's check) | 0.85 | |
| Slime at 120 s over landing | 0.79 [0.64, 0.92] | 0.77 |
| Deaths a minute | 0.77 [0.64, 0.90] | 0.73 |
| Lost or quit before 2 min | 0.68 | 0.63 |
| Soldiers lost by 120 s over fielded | 0.54 | 0.54 |
| Orders a minute | 0.33 (lower when hard) | 0.44 |

Sitting medians of the regrowth share: hard 1.01, 1.57, 0.92; easy 0.43, 0.46, 0.26, 0.47,
0.35 (leave one sitting out: AUC 0.89-0.98). But 14 of 16 hard rounds were not won and 19 of
23 easy ones were; when he wins the slime ends near 0 and the share is just 1 - 1/kills; when
he quits with the slime above its landing size the share is over 1 even with little fighting
(7 of the 14 hard non-wins killed under 0.65 of the landing). So in his logs it is mostly a
record of how the round ended, and it moves with the regrowth rules themselves (kills stick
lowers it by construction). Soldier losses barely separate because he quits and restarts.

## Bot games on the builds he judged

`research/difficulty/bot_games.sh JOBS OUT` builds each commit in a worktree and plays
`hand=greedy` (every soldier drains the biggest crystal, a soldier bought whenever food
allows; and `hand=hold`, eight standing at landing, as a control) headless on software
Vulkan; `research/difficulty/score.py OUT [--upto SECS]` scores each game
**D = 50 x bite + 50 x grow**: bite is the share of soldiers lost (1 if wiped), grow the
share of the squad's kills the slime grew back (clipped 0 to 1; 1 if wiped). Jobs:
[his maps](raw/jobs-his-maps.txt), [shared maps](raw/jobs-shared-maps.txt) (runs 1-2,
steps 1-2 on every build), [swapped maps](raw/jobs-swapped-maps.txt) (11-21 and 11-22 builds
on each other's maps), [600 s](raw/jobs-600s.txt). Game lines: [raw/games/](raw/games/),
[raw/games600/](raw/games600/); scores [data/bot-score.txt](data/bot-score.txt),
[data/bot-score-600s.txt](data/bot-score-600s.txt), every game [data/bot-games.csv](data/bot-games.csv).

Shared maps, 240 s (run:step; `w` wiped):

| Build (his sitting) | Label | 1:1 | 1:2 | 2:1 | 2:2 | Shared mean |
|---|---|---|---|---|---|---|
| fd9d0ff (12-04) | hard | 100w | 100w | 100w | 100w | 100 |
| ced0641 (12-03) | hard | 32 | 100w | 28 | 100w | 65 |
| ff87786 (11-21) | hard | 31 | 48 | 4 | 40 | 31 |
| 2ebd441 (11-21) | hard | 31 | 48 | 4 | 42 | 31 |
| a54867a (11-22) | easy | 25 | 45 | 0 | 36 | 27 |
| 7d77925 (11-22) | easy | 24 | 44 | 0 | 37 | 26 |
| 0509374 (11-22) | easy | 24 | 44 | 0 | 36 | 26 |
| 863cd27 (11-28) | easy | 16 | 50 | 20 | 0 | 22 |
| 161d5bd (11-26) | easy? | 25 | 41 | 0 | 0 | 17 |
| 5bb39d4 (12-06) | grind | 34 | 100w | 30 | 2 | 42 |
| 9409c4f (main 12-07) | unplayed | 31 | 100w | 26 | 0 | 39 |

- **Wipes carry it.** Every game on 12-04's build was wiped (15-201 s, most with 5-7
  soldiers fielded: the auto-fire cut of #1153). On shared maps, hard against easy is AUC
  0.76 over all games and 0.61 over the hard games that were not wiped.
- **The planets differ by era.** The same run:step lands a different slime from 11-28 on
  (run 1 step 1: 13,119 walkers on the 11-21/22 builds, 16,268 from 11-28, 15,583 on 12-06
  and main; step 2: 13,845, 9,877, 9,207), so shared maps hold the map fixed only inside an
  era. Every wipe on 1:2 is on the newer, smaller planet.
- **11-21 against 11-22, same maps** (both eras land the same slime): 11-21 higher on 10 of
  12 (his 11-21 maps 58/5, 80/50, 55/45; his 11-22 maps 53/41, 2/10, 46/50, 28/26, 100w/27;
  shared 31/24, 48/44, 4/0, 40/37; sign test p 0.04), median gap about 8 points.
- **600 s** (shared maps 1:1, 1:2, 2:2): 11-21 scored 52, 95, 60 (lost 2, 43, 10 soldiers);
  the 11-22 builds 47-53 except a54867a 2:2 wiped at 497 s (lost 0-5 elsewhere). Longer
  catches 11-21's late threat on one map, and adds an easy build's wipe on another.
- `hold` separates less (an easy build's planet 2 wiped it at 226 s); run 2 step 1 starves
  on every build before main (0-4), so its grow is noise.

## What a usable difficulty number needs

What can be claimed today: **a greedy bot over 4 minutes catches a build that breaks the
squad** (12-04 on every map, 12-03 on half) and **never flagged a build he called easy**.
It does not grade the middle he cares about: 11-21 sits about 5 to 10 points above the 11-22
builds, and the "in between" he asked for on 11-22 would be a window of a few points.

Proposed, in order of cost:

1. **A one-key 1-5 rating on the end card**, logged as `rate` (Engine; already in the fun
   report's log asks). The cheapest fix and the one that matters: every planet becomes a
   label, the rating itself is the player-side difficulty number, and the bot can be fitted
   to it in a week of his play.
2. **The bot number, as a check for big breaks**: `bot_games.sh` greedy, 240 s, on 12 fixed
   maps (runs 1-6, steps 1-2) of the current planet generator, each build paired by map
   against the last build he rated; report wipes, bite and grow apart and a sign test on the
   pairs. A wipe where the last rated build had none means "look before he plays". About 12
   games, 25 minutes in the cloud or a few minutes on the 1070.
3. **From his logs, read the outcome first**: rounds won, lost or quit before 2 min, then
   regrowth share over the windows when he was fighting (not over the whole round).
4. **No bands yet.** The first ones (under 30 for "too easy" and so on) were fitted to eight
   builds and one game a map; one rerun of the same game differed by 3 points after 120 s.

## Adversarial review

An independent agent attacked the method on Scott's ask (03:36Z), with the scripts and data
and without the conclusions. Its findings, most damaging first, and what changed:

1. *Outside wipes the bot score barely separates; the first draft's "shared-map means" were
   all-map means.* Corrected (31 and 31 against 22-27, not 36 and 43 against 17-28).
2. *Shared maps are not the same maps across eras; his-maps separation (AUC 1.00) mixes
   build with map choice.* Checked: landing sizes differ by era; the swapped-map runs it
   asked for put the 11-21 against 11-22 gap at about 8 points, not 25-50.
3. *His regrowth share mostly records how the round ended.* Agreed; it is now a check
   behind the outcome, not the score.
4. *Few labels from two eras.* Agreed; the rating is the first proposal.
5. *Bands fitted to noise.* Dropped.
6. *Greedy builds no walls, cannot quit; bite is diluted by 30-50 bought soldiers; a squad
   that never engages reads as easy.* Stands: the bot reads the slime against one simple
   opening, not against his play (the 11-28 sitting he won with walls is out of its reach).
7. *Arithmetic*: the "8 to 17 points" line was wrong; corrected.

Its verdict: the score flags a build that breaks the squad and his non-wins line up with the
sittings he called hard, but it does not yet measure difficulty as he feels it. This report
agrees.

## Files

- `research/difficulty/`: `labels.py` (his calls), `label_check.py` (his logs),
  `bot_games.sh` (build and play), `bot_read.py` and `score.py` (the bot side).
- `data/`: `label-check.txt`, `rounds.csv`, `bot-score.txt`, `bot-score-600s.txt`, `bot-games.csv`.
- `raw/`: the job lists and each game's per-10 s lines (`raw/games/`, `raw/games600/`).

## Built after: the rating key (2026-12-07 19:05Z)

Scott: "add the rating key". The end card asks "How hard was it?" over five boxes, 1 too
easy to 5 too hard; a number key or a click picks one and writes `rate t=T n=N` to the play
log (the last pick counts). `label_check.py` takes a rating over the sittings' words as
the label. Still: [end-card-rating.png](end-card-rating.png) (planet 1 at 0:20 ended by the
film, 4 picked).
