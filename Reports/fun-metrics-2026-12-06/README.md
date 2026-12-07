# What makes a slime fight fun: framework, metrics and findings (2026-12-06)

Scott, 2026-12-06 21:44Z: "we have clearly made some changes that have made the
game less fun which I did not predict. Could we research, analyze a framework or
something to understand what sort of dynamics make a fun challenge vs
boring/frustrating. Then use that to develop metrics and adjust/analyze our slime
dynamics."

The doc shown to him, with the three charts: https://claude.ai/artifact/VQA7Bb5UE4mEWRSDkbxBD1.
This file is its record in the repo. Nothing was tuned; the ranked experiments wait on him.

## In short

A fight is fun when the player can read the threat, act on it, see the action work,
breathe between peaks, and lose a close game fairly. As numbers from his 200 play
logs, the builds he called less fun (12-03 to 12-06) failed on two of those above all:

- **Effect.** The slime replaced 76% of what he killed (28% in the builds he called
  too easy, 11-22 to 11-28); 11 of 25 rounds ended before 2 minutes (1 of 44).
- **Choose.** His strategic orders fell from 21 to 11 a minute while slime sat in
  range of a squad most of every planet.

Replaying his own 12-06 planet 1 inputs: kills stick (#1226, merged 12-06 07:25Z,
after his last logged game) takes the slime to 36% of its landing size by 4:00,
where his build held it at 99%. Read and breathe are still open: walkers cross
ground about three times faster than soldiers, and nothing in the slime relaxes.

## The framework: five questions

| Question | Test | From |
|---|---|---|
| Close | Is the outcome in doubt late? | Flow (Chen 2007; Abuhamdeh and Csikszentmihalyi 2012), suspense (Ely, Frankel and Kamenica 2015), Costikyan 2013 |
| Effect | Do kills make lasting progress? | Competence (Ryan, Rigby and Przybylski 2006), Koster 2004, feedback loops (Adams and Dormans), Klimmt et al. 2009 |
| Read | Is there time to see and answer a threat? | Into the Breach (telegraphing), Doom 2016 (attack tokens), Juul 2013 (failure that is yours) |
| Breathe | Are there lulls between peaks? | Left 4 Dead's director (Booth 2009): build up, peak 3-5 s, relax 30-45 s |
| Choose | Is there time for strategic orders, not only aim? | Sid Meier (GDC 2012), CORGIS (Denisova et al. 2020) |

MDA (Hunicke, LeBlanc and Zubek 2004) explains the surprise: each recent change was
judged as a rule, none as a dynamic. Peak-end (Kahneman et al. 1993): a long clean-up
tail is remembered as the planet. Slay the Spire (GDC 2019): log every run, then judge
in play. Full table with links: the doc.

## The metrics

Eighteen numbers from lines the play log already writes (`src/mould/playlog.rs`):
tries to clear, margin, swings a minute (close); regrowth share, treadmill time, kill
multiple, retakes, clean-up tail (effect); first fight, first contact, approach
window, warning before death, death bursts (read); fighting share, breathers, contact
share (breathe); orders a minute, early quits (choose). Definitions are in
`research/fun/` (`metrics.py`, `rounds.py`, `fun_report.py`):

- **Regrowth share**: (kills minus the slime's net shrink) over kills.
- **Treadmill time**: share of 30 s windows (step 5 s) where he killed 10% of the
  landing size and the slime shrank under 2% of it.
- **Clean-up tail**: seconds from the slime first under 40% of landing to the end.
- **Approach window** (`near` lines, since 12-03): seconds from more than 20 walkers
  within 1.75 gun ranges of a squad, after a second with none there, to more than 20
  within one gun range.
- **Orders a minute**: commands in the macro set (move, buy, build, wall, stance,
  split, heal, shield and the rest listed in `metrics.py`), not aim, steer or face.
- **Early**: a round lost or quit before 2 minutes.

## His logs by build era

`python3 research/fun/fun_report.py --eras LOGS` on the 200 logs of the `play-logs`
branch (120 planet rounds of 30 s or more; medians over rounds of 60 s or more).
Output: [data/eras.txt](data/eras.txt); every round: [data/rounds.csv](data/rounds.csv).

| Era | Dates | His words | Rounds | Early | Regrowth | Treadmill | Longest lull | Orders/min | Tail (won) |
|---|---|---|---|---|---|---|---|---|---|
| E1 | 11-18 to 11-20 | early builds | 22 | 5 | 47% | 13% | 48 s | 25 | 123 s |
| E2 | 11-20 to 11-21 | "holy ... did it get harder" | 6 | 0 | 101% | 44% | 89 s | 23 | - |
| E3 | 11-22 to 11-28 | "still too easy" | 44 | 1 | 28% | 0% | 50 s | 21 | 96 s |
| E4 | 11-28 to 12-01 | after the raises | 23 | 6 | 62% | 8% | 25 s | 24 | 53 s |
| E5 | 12-03 to 12-06 | "way harder and less fun" | 25 | 11 | 76% | 25% | 29 s | 11 | 181 s |

E5 against E3, eleven tests (permutation test on medians, Fisher for early), Holm at
0.05: early (p 0.00002), orders (0.0002), treadmill (0.001), slime at 60 s (0.003),
deaths a minute (0 to 1.2, 0.007) and regrowth (0.008) survive; longest lull (0.04),
tail (0.04), fighting share, first fight and bursts do not. Planet 1 alone (7 and 9
rounds): regrowth 47% to 76%, orders 21 to 11, tail 75 s to 183 s, each p 0.03.
E5 approach window: 109 approaches, median 2 s, 51% in 2 s or less. Planet 2 on
12-03: slime in range of a squad 83-95% of seconds, first contact 4-10 s after landing.

These are his own rounds, not paired arms, and each era changed many rules.

## Two sessions on 12-06

Endless (2026-12-06T04-54-25Z, 72 min): 17 times the slime went from over 5,000
walkers to under 1,000, a new wave 1-10 minutes later; army 4 to 210. Planet 1
(2026-12-06T05-50-24Z, quit at 17:09): from 7:00 the slime held 1,043-6,429
walkers while he killed 51,600 more; 30 of 39 crystals he cleared were covered again.
Data: [data/two-sessions-1206.json](data/two-sessions-1206.json).

## Replays of his 12-06 planet 1

`research/fun/replay_arms.sh` (`LARDER_REPLAY`) on main 5878264, software Vulkan,
then `research/fun/arm_read.py`; output [data/replays-p1-1206.txt](data/replays-p1-1206.txt),
per 10 s [data/replay-slime-p1-1206.csv](data/replay-slime-p1-1206.csv). His commands
are fixed, so this is what his same play would have done. The replay under his
build's rules stays within 6% of the logged slime for 4 minutes.

| Arm | Keys | Slime at 4:00 / landing | Regrowth | Treadmill |
|---|---|---|---|---|
| Logged game (build 4847) | | 1.03 | 102% | 50% |
| His build's rules | `set=kills_stick=0` | 0.99 | 99% | 35% |
| Kills stick (main) | | 0.36 | 53% | 6% |
| Counted size | `set=kills_stick=0 try=counted_ceiling:counted` | 0.75 | 85% | 25% |
| Kills stick + counted size | `try=counted_ceiling:counted` | 0.32 | 44% | 0% |
| Slower walkers (fast tubes) | `set=kills_stick=0 step=0.35 step_by=0.65:1 trail_scale=0.02` | 0.93 | 96% | 30% |
| Dread off | `set=kills_stick=0 set=dread_life=0` | 1.05 | 103% | 52% |

Soldier losses in replays are not reliable (his build's replay lost 8 where he lost 1).
Planet 2 (2026-12-05T06-12-03Z) could not be replayed: #1202 changed rock shapes, so
his inputs walk into new walls.

### Births paid from food alone (12-07, not kept)

Scott (12-07 02:03Z) asked whether a cleaner kills stick, with births limited by food
instead of a cap, should be built now. Births already cost food in the engine (a parent
needs `birth_at` 1 energy and pays `birth_cost` 0.2); the only extra limit is the pace
cap (`ceiling_pace` 0.5% over the living, a second). So the test removes the cap and
leaves food as the only limit, same replay and build as above.

| Arm | Keys | Slime at 3:00 / landing | At 4:00 | Regrowth | Treadmill |
|---|---|---|---|---|---|
| His build's rules | `set=kills_stick=0` | 0.96 | 0.99 | 99% | 35% |
| Kills stick (main) | | 0.49 | 0.36 | 53% | 6% |
| Food only, carry 2 (today) | `set=kills_stick=0 set=ceiling_pace=0` | 1.48 | 1.78 | 130% | 70% |
| Food only, carry 1.25 | `... spring_bank=1.25` | 1.23 | 1.50 | 124% | 61% |
| Food only, carry 1 | `... spring_bank=1` | 0.96 | 1.01 (3:45) | 101% | 38% |
| Food only, carry 1, faster sharing | `... spring_bank=1 energy_flow=0.3` | 2.05 | squad wiped at 97 s | | |

Food alone regrows as fast as his build or faster. A held crystal's income
(`food_spring` x its charge, split over the cells on it) does not depend on how many
walkers the squad killed, so survivors get bigger shares and rebuild at a steady rate,
and the carry (`spring_bank`) lets the fed body breed at once after a cut. Kills stick
works because its limit shrinks as the living slime shrinks. *Re-test when:* the
slime's income depends on its own body: for example food that must travel through
tubes from a crystal to the front (cut a tube and what is past the cut starves), or a
small drink per walker, so a crystal's income needs walkers on it. That is a new
slime behaviour (his 12-04 ruling: from the simulation, fields read locally), not a
tweak, and needs his pick before it is built.

## Ranked experiments (none built; 3 and 4 need his OK)

1. **Read his next planets on kills stick** (already on). Planet 1 targets: regrowth
   under 60%, treadmill under 15%, won tail near 100 s, no quits before 2 min.
2. **Slow the front, keep the tubes fast** (card open in the spread-speed thread):
   read and choose; size barely changes (0.93 against 0.99). Targets: approach window
   2 s to 5 s or more, orders back toward 20.
3. **Dread also quiets the hunt where it is high**: a fade after a lost fight from the
   simulation; crystal pull unchanged. Targets on planet 2: contact share 83-95% to
   50-70%, a 15 s breather a minute. Guard: random and idle must not win (the flee and
   Wary dead ends, 11-12); it meets their re-test condition (reads only a spot hit
   many times, the slime still defends crystals).
4. **If the tail persists, a remnant off every crystal starves** (check the food rule
   first). Target: tail under 90 s.
5. **Not now: a local cap on walkers biting one squad** (Doom's tokens). Death bursts
   were not higher in E5.
6. **Parked, his pick: income from the slime's own body** (food that travels through
   its tubes, so a cut starves what is past it). The only food-based way found to make
   kills stick without a cap; see *Births paid from food alone*.
- **Don't** go back to counted size: little on top of kills stick, and it reverses
  his 12-01 pick.

## Starting bands

| Metric | Too easy (E3) | Less fun (E5) | First band |
|---|---|---|---|
| Regrowth share | 28% | 76% | 35-60% |
| Treadmill time | 0% | 25% | under 15% |
| Clean-up tail, won | 96 s | 181 s | under 120 s |
| Lost or quit before 2 min | 1 of 44 | 11 of 25 | under 1 in 10 |
| Deaths a minute | 0 | 1.2 | 0.5-1.5 |
| Longest lull | 50 s | 29 s | 40 s or more |
| Orders a minute | 21 | 11 | 18 or more |
| Approach window | not logged | 2 s | 5 s or more |

A first guess from his eras, to be moved by his notes.

## Log lines worth adding (Engine and tools)

- Headless writes the window's play log (`t=`, `near`, `crystals`), so bot games get
  every metric.
- `crystals` carries each crystal's dread.
- `t=` carries births in the second after kills (kills reborn).
- His call: a one-key 1-5 rating on the end card, logged as `rate`.

## Files

- `research/fun/`: `parse.py`, `metrics.py`, `rounds.py`, `stats.py`, `fun_report.py`,
  `arm_read.py`, `replay_arms.sh`.
- `data/`: `eras.txt`, `rounds.csv`, `replays-p1-1206.txt`, `replay-slime-p1-1206.csv`,
  `two-sessions-1206.json`.
- `charts/`: the doc's three chart sources.

Before this report the era numbers were computed in a scratch session; the repo
script reproduces the doc's figures (the doc was corrected to it where they
differed: E3 regrowth 30% to 28%, E5 treadmill 19% to 25%, approach window
definition fixed and median 2 s).
