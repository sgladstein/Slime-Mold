---
title: Fight metrics (is a planet fun, from the play log)
kind: method
status: open
updated: 2026-12-09
sources:
  - Reports/difficulty-score-2026-12-07/README.md
  - Reports/fun-metrics-2026-12-06/README.md
  - Reports/kills-stick-2026-12-06/README.md
  - Reports/phase2-fresh-ground-2026-12-09/README.md
code:
  - Playlog
  - Rules::kills_stick
---

# Fight metrics (is a planet fun, from the play log)

## Now

A slime fight is judged by five questions drawn from game research: **close** (is
the outcome in doubt late?), **effect** (do kills make lasting progress?), **read**
(is there time to see and answer a threat?), **breathe** (are there lulls between
peaks?) and **choose** (is there time for strategic orders, not only aim?). Each is
a set of numbers read from the owner's play log by
`python3 research/fun/fun_report.py LOG...` (`--eras` for build eras with tests);
the definitions and the first bands are in the
[report](../../Reports/fun-metrics-2026-12-06/README.md), *The metrics* and
*Starting bands*.

On his logs, the builds he called less fun (12-03 to 12-06) differ from the ones he
called too easy on effect (regrowth share, treadmill time) and choose (orders a
minute, rounds over before 2 minutes), not mainly on deaths
([report](../../Reports/fun-metrics-2026-12-06/README.md), *His logs by build era*).
Replays of his 12-06 planet 1 put most of the effect loss on births refilling kills,
which kills stick (`Rules::kills_stick`, 12-06) fixes
([report](../../Reports/fun-metrics-2026-12-06/README.md), *Replays*;
[kills stick](../../Reports/kills-stick-2026-12-06/README.md)).

A rule change is judged by the dynamic it moves, not by the rule: read his next
logs with the script, and replay a log's commands under the new rule
(`research/fun/replay_arms.sh`, faithful about 4 minutes, same map only) before
asking him.

## Difficulty

No number yet grades it as he feels it. A greedy bot
squad over 4 minutes (`research/difficulty/bot_games.sh`, `score.py`) is wiped on every
map of the 12-04 build he called "way harder" and never on a build he called easy, but puts
11-21 ("holy ... harder") only about 8 points above 11-22 ("so much easier") on the same
maps; in his own logs the regrowth share separates his calls mostly through how the round
ended. Use the bot as a check for a build that breaks the squad; the missing piece is a
1-5 rating per planet ([report](../../Reports/difficulty-score-2026-12-07/README.md),
*In short* and *What a usable difficulty number needs*).

## Owner's word

- 2026-12-06 21:44Z: "we have clearly made some changes that have made the game less fun which I did not predict. Could we research, analyze a framework or something to understand what sort of dynamics make a fun challenge vs boring/frustrating. Then use that to develop metrics and adjust/analyze our slime dynamics."
- 2026-12-07 02:04Z: "Do we have a good way to measure difficulty?"; on the plan to check the metrics against his calls, "Test it out"; 03:36Z: "run an adversary review questioning if you are properly measuring difficulty".
- 2026-12-07 02:03Z (on a cleaner kills stick): "I do worry if we don't do it now, this will just get lost and never be done. If it's a better idea, why not do it now".
- 2026-12-04 19:02Z: "I am not asking for any hardcoded behaviors" (slime behaviour from the simulation only; every lever in the report keeps to it).

## Tried and rejected

- Keeping the slime off soldiers to give breathers: the flee from gunfire and the
  Wary tier made the squad's fire a free win (11-12, [`dead-ends.md`](../../Reports/dead-ends.md));
  the report's dread-quiet experiment is aimed at their re-test condition.
- Births limited by food alone in place of kills stick (12-07, his ask): on his 12-06
  planet 1 replay the slime at 3:00 was 1.48 of its landing with today's carry against
  0.49 with kills stick, since a held crystal feeds the same however many walkers die
  ([report](../../Reports/fun-metrics-2026-12-06/README.md), *Births paid from food
  alone*). Parked for his pick: income from the slime's own body (food through its tubes).
- A slow front on fresh ground (fast tubes, 12-09, the roadmap's phase 2): first touches
  later (planet 1 median 9 to 16 s), but it slowed every attack across open ground, and
  with attackers exempt planet 1 still kept 0.57x the slime at 5:00; today's slime already
  meets the 8 s line ([report](../../Reports/phase2-fresh-ground-2026-12-09/README.md),
  *In short*).

## Open

- The ranked experiments in the report (a dread-born fade, a starving remnant); none
  built. The slow front was tested 12-09 (above). First touches per crystal are in the
  play log's `touch` lines since 12-09 ([report](../../Reports/phase2-fresh-ground-2026-12-09/README.md), *The measure*).
- Bands are a first guess from his eras; headless does not write the play log yet,
  so bot games cannot be read by the script (the difficulty report reads headless
  `look=` count lines instead).
- Fit the greedy bot score to his 1-5 ratings (the end card's `rate` line, built 12-07) once 20-30 planets are rated.

## Sources

- [report](../../Reports/fun-metrics-2026-12-06/README.md), every section.
- [kills stick](../../Reports/kills-stick-2026-12-06/README.md).
- [difficulty score](../../Reports/difficulty-score-2026-12-07/README.md), every section.
- [phase 2, slow fresh ground](../../Reports/phase2-fresh-ground-2026-12-09/README.md), *In short*, *The measure*.
