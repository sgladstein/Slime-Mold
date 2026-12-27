# Now

The front page: what is being built, who builds it, and what waits on the
owner. Kept by the Direction and run lane (last change 2026-12-11), which
owns it; send it changes, don't edit it. At most 100 lines. The rules are in
[`CLAUDE.md`](CLAUDE.md), each lane's state in `handoff/<lane>.md`, the plan
and its reasons in [the 12-10 roadmap](Reports/roadmap-2026-12-10/README.md)
(his three cards of 12-10 21:32Z, in [decisions](wiki/decisions.md)).

## Milestone 2: a whole run

The roguelike run in squad mode, twelve steps on the star map, as a run he
wants to finish and replay. Milestone 1 (three planets) closed 11-24 on his
word. The plan measures Milestone 2 on Jan 7 and closes it in late January,
when he plays a whole run. Milestone 3, a release, only if he chooses one.

## Scorecard

Every row carries the date and source of its number. A row older than a
week is re-measured or marked stale.

| Exit test | Today | Measured | Source |
|---|---|---|---|
| 1. Every planet ends by wiping out the slime (his 11-26 ruling); the run bot wins all 12 steps on Safe, Fair and Hard; no soft lock | Rule holds; no soft lock (2 Hard games at the 355-min job limit, still playing). Run bot won Safe 20 of 20 (back to 12-14), Fair 14 of 24 (12-14: 18; 7 of the 10 losses on seed 1), Hard 2 of 12 (3 of 13). Step 12 still never wins, but loses at 519-596 s, not the 67 s wipe of 12-20. The 12-20 drop came from #1382's line of fire (Engine bisect), off since #1419; Squad is making it pay to turn it back on | 12-24 | Engine's `softlock-sweep.yml` run 51472354682 (main d35c01093) |
| 2. A run of 2 hours or more, his own | Not shown. His farthest is his 12-12 run: steps 1-7, Hard on 3-7, lost on step 7 (the Sporer). His 11-27 steps 1-6 took 55 min (about 1 h 50 m for twelve) | 12-12, stale | play logs; [difficulty review](https://claude.ai/artifact/D1ZQDYBxvaVrDvtse18Toj) |
| 3. The curve: no step walls every plan; later steps and higher pips cost more (measured as wins of finished games plus time to each loss, job-limit timeouts apart) | Not met. Higher pips cost more at every step: Safe won 33 of 36, Fair 33 of 46 (2 timeouts), Hard 4 of 29 (3 timeouts). Fair walls at step 12 (0 of 3) and dips at step 2 (1 of 4); Fair steps 1-6 won 21 of 24, steps 7-12 won 12 of 22. Hard walls from step 2. One draw per cell (seeds 1-2 and 3-4 agree within one win); no soft lock, three economy-trap candidates (4 Fair s4, 7 Fair s1 and s2) | 12-27 | Engine's curve run 51895581887 (main d91e8b30e), Reports/curve-2026-12-27/ (#1461) |
| 4. Save and resume | Holds within one build, now tested on generated planets at steps 2, 5 and 9 byte for byte (#1371); fails across builds (play.cmd pulls main each launch and sets another build's save aside) | 12-26 | Engine's save test #1371, passed on main af1cccd59 (steps 2, 5, 9, then 2 s of play on both copies) |
| 5. 60 fps at 4K on the GTX 1070, World detail as shipped | Not met. Engine's 1070 night (12-11): even on Auto, which settles at 40%, frames miss 60 fps from step 3 on; steps 5-8 and 12 run about 21-22 ms p50, worse than 11-24's P8 on Auto (14-16 ms). Engine is checking for a regression | 12-11, stale (no 1070 timing since; Engine's retime of Hard step 9 and the home world is in its backlog) | Engine's 1070 night |
| 6. Everything built is on; the pages are current | Not met: 18 Experiments rows declared, each an off choice (the cap `MOST_OFF` is 18, raised on his asks); the newest is the formation fight, whose default is line of fire again (#1445) with hold fire, shoulder only and neither as its other choices; things-to-try current (five lines, last changed 12-16 for the Swarmer and the Sporer); this page refreshed 12-26 | 12-26 | `src/build/switches.rs`, `news/things-to-try.txt` |

## The calendar (to Jan 7)

- **Week 1, Dec 10-16:** his next session counts. Auto detail fix, this scorecard, things to try, the Trunk's front, one 1070 night on twelve steps, a 12-step soft-lock sweep. Dec 16: the bot's stop line.
- **Week 2, Dec 17-23:** steps 1-6 finished, each slime with its own attack, a tell you can see or hear, and a counter you can buy. Dec 22: holiday build and notes with films of every slime. Hold and finale design pages sent.
- **Week 3, Dec 24-30:** holidays. Land what passes, fix fast. The Sporer's front.
- **Week 4, Dec 31-Jan 7:** the Sleeper's front, every scorecard row dated Jan 4 or later, the Milestone 2 card.
- **Mid-January:** Grudge and Dozer fronts on his PC, the scripted attacks he picks retire, Hold and the finale built.

## Each lane's top jobs

| Lane | Thread | Top jobs, in order |
|---|---|---|
| Direction and run | "Shape the run and set direction" | The difficulty ledger with Engine's check; Hold and finale cards (design written 12-11); holiday notes with films Dec 22 |
| Slime fights | "Find what makes slime fights fun" (Lab folded in) | The Trunk's front; fire that burns the Sprawler's muster; the Swarmer's front |
| Squad and arsenal | new | The Sprawler's counter as a shop card or tool; the Hard economy trap; the Trunk's counter |
| Look, sound and frames | new | Fix Auto's step-up; level seams and the end-card number; the Drifter's and Sprawler's tells with a voice cue |
| Engine and measurement | "Build engine and tools lane" | One 1070 night on 12 steps; the 12-step soft-lock sweep; play.cmd keeps a run's build until the run ends |

The bot thread ("Make the bot win steps 5-6") keeps his "Keep at Hard" pick
until Dec 16, then folds into Engine unless its hour-long games show a clear gain.

## Rules for every lane (12-10)

- A lane is never renamed to an ask and never resolves itself; only he ends one. It pulls work from a backlog at the top of its handoff.
- New asks in a lane's area go to that lane unless he says "start a thread".
- **Difficulty** (his card, 12-10): a PR that moves difficulty lands when it passes, with the bot's numbers on steps 1-3 (before and after, same seeds) and a line in the difficulty ledger ([`news/difficulty-ledger.md`](news/difficulty-ledger.md)).
- Research: a pass line first, two lab batches or two days per mechanism, then it lands or gets a `Reports/dead-ends.md` line.
- Only Engine queues jobs on his PC, never while he plays. Its calendar goes here once Engine sets it.

## What waits on the owner

Nobody asks him to playtest. Lanes ask in their own thread with a
recommendation; twice a week Direction lists any card older than 72 hours.

| What | Lane | State |
|---|---|---|
| Formation rules (line of fire, shoulder to shoulder) | Squad and arsenal | Re-asked in its thread 12-10 (the 12-04 shield look was answered 12-04 06:48Z, #1168) |
| Keep or drop the cliffs; which planet-variety idea first | Look, sound and frames | Re-asked in its thread 12-10 |
| Hold planets and the finale: where Holds go, how a Hold is won, what the home-world heart's break does ([design](Reports/hold-finale-design-2026-12-11/README.md)) | Direction | Three cards, 12-11 |
| Ease the landing; Hard's step-2 lift | Direction | Card, 12-10 |
| "Automatically delete head branches" in the repository settings | none | His switch |

**Paused until about Jan 7** (his asks; strike any to keep it going): new world
content until the frame budget is known (about Dec 21); walls that cost steps
in the run; Endless-only features, field-notes art, gun-range extras; planets
that remember you and the slime spreading between planets; the plumbing network.

## Things to try at the next play

At most five, offers, not requests: [`news/things-to-try.txt`](news/things-to-try.txt),
shown beside "What is new" ([`news/whats-new.txt`](news/whats-new.txt)).
Today (12-11): the Swarmer's new waves at step 5, planet 1's biting waves,
the Sprawler's strikes, the battery shield, and the end card's
1-5 difficulty rating.

## Where things are

- Rulings, quoted and timed: [`wiki/decisions.md`](wiki/decisions.md), [`wiki/decisions-game.md`](wiki/decisions-game.md).
- What is true now, by subject: [`wiki/index.md`](wiki/index.md). Tried and rejected: `Reports/dead-ends.md`.
- Earlier front pages and plans (11-17, 11-27, 11-28) are history: `Reports/continuation-plan-2026-11-17.md`, `Reports/plan-2026-11-27/`.
