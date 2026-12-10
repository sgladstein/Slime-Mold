# Draft C: the producer's view. How to run Dec 10 to Jan 7

Explorer C, 2026-12-10. My lens is a producer's: how one owner and a fleet of Opus threads should organise the next four weeks.

Source marks:
- **[c]**: I checked it myself (git on main at 249edd0, the repo, the GitHub REST API, the thread list).
- **[d: X]**: taken from document X.
- **[m: X]**: from project memory note X, read only.

## 1. Verdict in five lines

1. The project builds very fast: 386 merges and 90 recorded rulings by Scott in 12 days. But four of the five lanes restarted on 11-28 had stopped by 12-01; Squad lasted three hours. One-ask threads replaced them, Direction went quiet after 12-01, and nobody owned the sum. Within a week the game was "way harder and less fun", and nobody had predicted it.
2. Since 12-06 the work has swung to the other extreme: two long research threads, and no play log from Scott since 12-06. Five slime rules have landed or are queued that he has not played.
3. Milestone 2 has gone unmeasured since 11-28. NOW.md and "things to try" are stale. Test 1 (the bot wins on Hard) and test 5 (60 fps at 4K) are probably failing.
4. Run five standing goal threads, one of them a Producer, plus at most two short ask threads. Keep one ledger of every change to difficulty. Send cards twice a week in a digest, and give every research job an exit.
5. Game order: slime fronts and their counters on planets 1 to 5 first, then a whole run that plays end to end, then a Milestone 2 check around Jan 7. Pause the Hard bot work, because the attacks it loses to are about to be replaced.

## 2. How the work runs today

### Plan against reality

| What the 11-17 and 11-27 plans set | Since 11-28 |
|---|---|
| Five standing lanes and a lab | The lanes started 11-28 03:14Z. Squad was resolved 3 hours later, Enemy and Look on 11-30. Direction last acted 12-01. Only Engine is left. Beside the lanes, 78 one-ask threads started between 11-28 and 12-07 [c] |
| One owner per file | Commits from 18 thread sessions changed `engine.wgsl`, 20 changed `view.wgsl`, and 31 changed the window's `main.rs`. 78 sessions committed in all [c] |
| Direction is the one queue to the owner | Rulings get recorded: 90 rows written by the threads themselves [c]. The queue does not work. Cards come from more than ten threads. Four threads are blocked on cards 4 to 7 days old [c]. Two more picks are open: the shield look and the planet variety order [d: CONTEXT]. At least five resolved threads ended on "need input" [c] |
| NOW.md is the front page, updated the same day | Last changed 11-28 [c] |
| Handoffs kept current | Four handoffs are current to 12-05 to 12-09, because the lint forces it. `direction.md` stops at 11-28. The handoffs are 55 to 88 KB each [c] |
| "Things to try", five lines | Unchanged since 11-27 [c] |
| At most three experiments off | 16 rows. `MOST_OFF` was raised eight times between 12-01 and 12-09, each time by the thread that needed a row [c] |
| A retune pass per run log (Direction with Enemy) | None after 12-01. Scott, 12-06: "we have clearly made some changes that have made the game less fun which I did not predict" [d: Reports/fun-metrics-2026-12-06] |
| One 1070 batch per milestone | Each feature quotes its own cost (trees at zoom 6: 8.1 cut to 3.9 ms [c]). The last whole-frame 4K p95 is from 11-24: 16.4 of 16.7 ms [d: NOW.md] |
| Media off main | The pack is 2.31 GiB [c], against 1.2 GB on 11-17 [d: continuation plan]. Main has taken 1,270 binary file changes since 11-28 [c] |

Keep what works:
- Asks become features within hours.
- Threads record his rulings.
- The what-is-new lint.
- The merge queue, at 25 to 35 minutes a code batch [c].
- The slime thread's pass lines and predictions.
- The hourly fight readout on each play log [d: Engine handoff].

### Throughput by day [c]

| Day | Merges | Touch src/assets | Threads committing | Threads started | Rulings | What-is-new lines |
|---|---|---|---|---|---|---|
| 11-28 | 64 | 47 | 17 | 17 | 20 | 48 |
| 11-29 | 31 | 26 | 13 | 5 | 14 | 20 |
| 11-30 | 42 | 34 | 15 | 11 | 15 | 26 |
| 12-01 | 40 | 27 | 13 | 12 | 10 | 23 |
| 12-02 | 76 | 54 | 10 | 4 | 2 | 47 |
| 12-03 | 29 | 21 | 12 | 9 | 6 | 17 |
| 12-04 | 45 | 36 | 21 | 16 | 13 | 33 |
| 12-05 | 27 | 20 | 16 | 6 | 4 | 17 |
| 12-06 | 3 | 2 | 3 | 2 | 1 | 2 |
| 12-07 | 8 | 1 | 2 | 1 | 2 | 1 |
| 12-08 | 2 | 2 | 3 | 0 | 0 | 3 |
| 12-09 | 18 | 11 | 3 | 0 | 3 | 3 |

The 386 merges are 365 PRs. 18 PRs merged more than once, a queue trap [c; m: merge-queue-gotchas]. 73% of merges touched code. Reports/README.md gained 117 lines and dead-ends.md 39 entries [c].

**Two regimes.** From 11-28 to 12-05, 10 to 21 threads committed each day. On 12-04 alone, 16 threads started, on trees, rivers, hills, downhill slime, cliffs, healing (twice), shields, repair and a three-team trees contest.

Those are the builds he called "way harder and less fun". Against his "too easy" builds of 11-22 to 11-28 [d: fun-metrics]:
- slime regrowth rose from 28% to 76%;
- deaths in the first two minutes rose from 1 in 44 rounds to 11 in 25;
- his orders a minute fell from 21 to 11.

One cause came from the Squad side: the manual-aim thread's #1153 cut auto-fire to about 40% of its kill power [m: harder-game-review-2026-12-04]. No one thread could see the sum.

From 12-06, 1 to 3 threads committed a day. They produced good research, but none of it has reached his hands. His last play log is from 12-06 05:50Z [c]. Since then these have landed or are queued: kills stick, the budding allowance, the biting front, comeback waves, and the Sprawler's strikes (#1267). No round he has logged since 11-28 goes past planet 6 [d: CONTEXT].

### Where his asks go

His rulings fell from 59 (11-28 to 12-01) to 25 (12-02 to 12-05) to 6 (12-06 to 12-09) [c]. He answers within minutes in the thread he is working in: three cards on 12-09, and the bot card at 03:57Z on 12-10. Cards in threads he has left go stale.

My reading of the six open cards:
- **Two are overtaken by later work.** The retake-pace card offered the kills-stick pace, which the budding allowance replaced on 12-08. Planet 2's A to D card is now met by the Sprawler's front.
- **Three are reversible picks a thread could make itself:** shield look, cliffs, formation rules.
- **One is a real direction question:** planet variety order.

### What stalled

**The bot on Hard.** "Make the bot win steps 5-6" merged 65 PRs since 11-28, 17% of all merges [c]. Hard is still 0 wins for every bot [d: CONTEXT].
- Seven tries came out flat with no budget to stop them: flee map, learned mover, storm first, dodge, jobs=2, sidestep, distil [c].
- Fair did improve, to 9 of 12 at full length [m: bot-dial-tuning-2026-12-03].
- Its Hard losses come from scripted attacks: a 71,000-walker raid march, Hunter and Pinwheel pounces, a buried Burrower [m: bot-hard-fixes-2026-12-09].

**Milestone 2 measurement, NOW.md and "things to try".** All three belonged to Direction, which stopped.

## 3. Ranked problems and opportunities

**1. Nobody owns the sum: difficulty, fun, the frame budget, what is on.** The evidence is above: shared files touched by 18 to 31 threads, #1153's side effect, and an unpredicted fall in fun.
- *Fix:* a Producer thread. It keeps a difficulty ledger with one line per change that moves difficulty, plus its measured effect. Once a week it runs the fun readout on bot games for planets 1 to 5 and compares it with the week before.
- *Cost:* one Opus thread at medium effort, one to two hours of activity a day.

**2. The work runs on proxies, and nothing invites him back.** Five slime rules are unplayed, and "things to try" lists November features. We may not ask him to play, but we can make his next session worth it.
- *Fix:* a new "things to try" list, and a five-line build note each week.
- *Cost:* small.

**3. Milestone 2 is unmeasured, and test 5 is at risk.** The frame was 16.4 ms on 11-24 [d]. Since then:
- the trees add 3.5 to 3.9 ms at zoom 6, even after the cut [c];
- the soldier cap went to 400;
- wildlife, flowing water, cliffs and the untimed biting front have landed [d: slime roadmap].

Fused passes took some cost back [m: perf-survey-2026-12-01]. On Hard, and on steps 7, 8, 11 and 12, the bot hits a wall it cannot win past [d: curve page].
- *Fix:* in week 1, one night on the 1070 (whole frame at 4K, all twelve steps) and a curve run on main.
- *Cost:* one PC night and one GitHub batch.

**4. The bot is chasing attacks that are about to go.** Steps 5 and 6 play tuned planet 4, the Swarmer: `curve_depth_of` gives 3.55 and 4.18 [c, run.rs]. The slime roadmap's phase 3 gives the Swarmer its own front within about a week, replacing its raid clock, and phase 4 retires the scripted attacks [d]. The bot also trails Scott, who wins planets that wall it (step 4 in 1:15) [d: curve page].
- *Fix:* D2.
- *Saves:* most of a high-effort thread for two weeks.

**5. Cards are scattered and go stale.** A thread blocked for days also breaks his 11-20 rule against stopping mid-scope.
- *Fix:* a digest twice a week. Reversible picks take the recommendation after 72 hours. Blocked threads move to their next job.

**6. The thread count swings.** 21 a day lost the sum; 2 or 3 a day put nothing in his hands.
- *Fix:* five standing threads, with his asks routed to their owners.

**7. Research has no exit.** The bot thread made seven flat tries. The slime thread made five plans in four days and logged nine dead ends on 12-07 alone [c]; its pass lines at least kept those dead ends clean.
- *Fix:* pass line first, then two batches or two days per mechanism, then land it or log a dead end. Anything over three days becomes a card.

**8. "Everything on" has eroded.** There are 16 rows against his three [c]. Some are his own "compare in play" asks, so this is his call (D5).

**9. Opportunity: the player's side is missing from the slime roadmap.** Of the fun report's five questions (close, effect, read, breathe, choose), effect and choose rest on his tools. His orders a minute fell from 21 to 11, and pumps, walls and turrets do not change how the slime attacks [d: slime roadmap].
- Each front needs a counter he can see and choose; the Sprawler's "fire burns the muster" is the model.
- Each front needs a tell he can read at zoom 6.
- The bot's economy trap is a design problem: after the pumps fall, the bank sits under 400 with no income for minutes [m: bot-hard-fixes].
- *Fix:* Squad and Look pair with each slime port.

**10. Context weight.** The pack is 2.31 GiB, the handoffs 55 to 88 KB, CLAUDE.md 12.5 KB [c]. Long threads re-read their whole context on every wake [m: token-efficiency].
- *Fix:* state blocks of 6 KB or less with the rest archived, a fresh restart every Monday, and partial clones.

**11. Opportunity: the holidays.** If he has free days from Dec 24 to Jan 1 (my assumption), that is the likeliest time for the two-hour run that tests 2 and 4 need. The aim: a run that plays end to end, with fronts through planet 5, by Dec 23 (D4).

## 4. Roadmap, Dec 10 to about Jan 7

### Week 1 (Dec 10 to 16): know where we stand; make the game worth playing

| Thread | Work |
|---|---|
| Slime | Land the Sprawler (#1267). Trunk front: design, lab, port. Swarmer front: design and lab |
| Squad | Sprawler counter: a Torch on a thread wipes its muster, and bot games show fewer strikes with fire. Close the formation card on its recommendation. Look at the economy trap |
| Look | Front tell (muster, hold, lunge) legible at zoom 6 and 12 on planets 1 and 2, from the simulation's fields. Shield look default. Settle the rock and cliff rows |
| Engine | 1070 batch on main: whole frame at 4K, steps 1 to 12, a Hard step 9, the home world, and a star-map save and resume. Curve on steps 1 to 6, Safe and Fair. The bot thread finishes its Hard games and folds in |
| Producer | Rebuild NOW.md from the numbers. Triage the stale cards. New "things to try". Start the ledger. First digest |

**Exit tests:**
- Every Milestone 2 row has a number dated 12-14 or later.
- No card older than 72 hours blocks a thread.
- `SWITCHES.len()` is 10 or less.
- The Trunk's front is on, with its what-is-new line.
- The 1070 p95 for twelve steps is on `curve-out`.
- `things-to-try.txt` has changed since 12-10.

**What Scott sees:** planets 1 to 3 each attack in their own way, the menu says what to look for, and one digest replaces six stale cards.

### Week 2 (Dec 17 to 23): fronts through planet 5, and a whole run

| Thread | Work |
|---|---|
| Slime | Port the Swarmer (steps 5 and 6) and the Sporer (steps 7 and 8, the bot's old wall). Then finish planet 1 (brainstorm 5) |
| Squad | A visible counter each for the Trunk and the Swarmer (walls hold a lane, turrets at a choke), checked in bot games |
| Look | Each front's tell, shape and counter filmed beside the Drifter, so no two slimes read alike. Then the slime look by type (B) |
| Engine | Twelve-step curve on main, Safe and Fair. Run-length estimate. Frame cuts land if week 1 was over budget |
| Producer | Two digests. Read the ledger against the readouts. Score his logs against the predictions if he played. Holiday build note |

**Exit tests:**
- Planets 1 to 5 each have their own front, on by default, with side-by-side clips.
- The twelve-step curve page has been rerun on main.
- Frame p95 is 16.7 ms or less on every step measured, or the fix is merged.
- A star-map run saves and resumes mid-planet.

**What Scott sees:** five planets that fight differently, each with a counter, ready for a long session.

### Week 3 (Dec 24 to 30): the holiday build and the back half of the run

| Thread | Work |
|---|---|
| Slime | Fronts for the Sleeper, the Grudge and the Dozer. A slime that fails two batches keeps its old attack and gets a dead-ends line. The retire card goes out with films (gate G4) |
| Squad, Look | Fixes from his logs, in his look order A then B |
| Engine | Readout on each log. A bug sweep. Hard bot work again with a three-day budget, if D2 is (b) |
| Producer | If D4 is yes: no unseen slime-rule changes to planets 1 to 5 from Dec 23 to 27 |

**Exit tests:**
- Every slime has a front, or NOW.md names it as keeping its old attack.
- The retire card has been sent.
- No soft lock from his logs is open.

**What Scott sees:** a stable run to play.

### Week 4 (Dec 31 to Jan 7): the Milestone 2 check

| Thread | Work |
|---|---|
| Engine | Final 1070 batch and curve |
| Producer | The six-row table, measured. One outside review and one bug sweep (the 11-17 plan's milestone rule). A card: Milestone 2 done, or the gap, plus two or three options for what comes next |
| Slime | Retire the scripted attacks he picks |
| Squad, Look | Polish A and B. Menus (D) only after those |

**Exit test:** six measured rows dated Jan 4 or later.

## 5. Thread split and operating model

| Thread | Goal by Jan 7 | Owns | First three jobs | Model |
|---|---|---|---|---|
| **P. Producer** | He always knows what is on, new, measured and waiting; no difficulty change goes unseen | NOW.md, things-to-try, what-is-new wording, decisions upkeep, Experiments rows, the ledger, the digest, tuning numbers | NOW.md; card triage; things-to-try and Experiments rows down to 10 | Opus, medium. No game code |
| **S. Slime fights** | Every slime its own front; scripted attacks retired; a planet ends on a peak | `engine.wgsl`, `big.rs`, `tiers.rs`, bosses, raids, shapes, bulwark, the ladder | Sprawler, Trunk, Swarmer | Opus, high. The current thread, restarted from its handoff at each phase |
| **Q. Squad and counterplay** | Each front has a counter he can see and choose | Squad, path, cover, command, shot and building files, `input.rs`, `squadmode.rs`, guns, bullets, kit | Fire counter, formation card, economy trap | Opus, high. New |
| **L. Look and world** | The fight and the slime read (A, B); planets (C) only within the frame budget | `view.wgsl`, marks, sprites, `ui.rs`, start, menu, draw, `levelgen` | Front tells, shield and cliff picks, frame cuts | Opus, medium-high. New |
| **E. Engine and measurement** | Milestone 2 measured weekly; PC and CI healthy; the bot as a measuring tool | `gpu/mod.rs`, turn, world, score, rules, `main.rs`, headless, playlog, CI, scripts, lint, the bots | 1070 batch, curve, save and resume | Opus, high. The live Engine thread plus the bot thread's handoff |
| **A1, A2. Ask threads (0 to 2)** | One leaf ask, done in a day | Leaf files only | His ask | Sonnet or Opus |

There is no Lab thread: S runs its lab on branches and GitHub. Haiku runners go through E.

### Rules

1. **Asks go to owners.** The coordinator routes each ask to the thread that owns the area. It starts an ask thread only for leaf work of a day or less. A lever always goes to its owner: slime strength, squad power, economy numbers, or anything over 0.3 ms a frame on the 1070.
2. **Ledger.** A PR that changes difficulty adds one line to P's ledger: date, PR, which way, measured effect.
3. **Cards.** Cards stay in the asking thread (his 11-28 ruling). P lists them all on Mondays and Thursdays, at most five a week. A reversible pick takes the recommendation after 72 hours and goes in the build note. Blocked never means idle.
4. **Research budget.** The pass line goes in `predictions.md` first. Each mechanism gets two batches or two days, then lands or gets a dead-ends line. A third variant needs a new written reason. Anything over three days needs a card.
5. **Front page.** P updates NOW.md on Mondays and Thursdays. Every test row has a date and a number, and an "In flight" table gives one line per thread.
6. **Handoffs.** At most 6 KB of state; history goes to `handoff/archive/`. Standing threads restart fresh each Monday. Ask threads leave their PR, what-is-new line and decisions row as the record.
7. **The PC.** Only E schedules the 1070: at most three games, never while he plays. S's lab batches go to GitHub, which replays games exactly [d: slime roadmap].
8. **Experiments.** At most 8 rows (D5). A new row retires an old one.

### Why five threads

- **His attention.** About five cards a week, in one digest. The cards that went stale were spread over threads he had left.
- **Both regimes failed.** 21 threads a day lost the sum; 2 or 3 a day put nothing in his hands. Five owners keep parallel work with one owner per lever.
- **The queue is not the limit.** At 25 to 35 minutes a batch of five, it can take over 100 PRs a day [c]. Conflicts in the shared shaders are the limit, and one owner per shader prevents them.
- **The PC is one resource.** One 1070 with 8 GB runs about three games, and a batch running beside his play slows his frames [m: perf-survey-2026-12-01].
- **Cost (reasoned, not measured).** Five threads restarted weekly from small handoffs should re-read less than 8 to 16 new threads a day, each reading 55 to 88 KB handoffs and cloning 2.3 GiB.

## 6. Decisions for Scott

**D1. How the threads are organised.**
- (a) Five standing threads plus at most two one-day ask threads.
- (b) As now: a new thread per ask, plus a Producer.
- (c) The strict lanes of 11-17.

*Recommend (a).* Option (b) is how we lost the sum. Option (c) broke because your asks did not fit lanes.

**D2. The bot on Hard, and test 1.**
- (a) Keep pushing Hard now (your 12-10 pick).
- (b) Pause Hard until the Swarmer and Sporer fronts land, about Dec 20, while the bot keeps running the curve. Test 1 becomes: the bot wins Safe and Fair on every step; Hard is judged by your 1 to 5 ratings.
- (c) Ease Hard.

*Recommend (b).* Steps 5 and 6 are the Swarmer's planet, and its raid clock and mini-bosses are about to be replaced.

**D3. Cards.**
- (a) As now.
- (b) A digest on Mondays and Thursdays, at most five cards a week. A reversible pick takes the recommendation after 72 hours and is listed so you can reverse it in play.

*Recommend (b).*

**D4. A holiday window.** If you plan a long run between Dec 23 and 27:
- (a) No slime-rule changes you have not seen to planets 1 to 5 in that window. Fixes still land.
- (b) No window ("no freeze").

*Recommend (a) only if you will play then.* It bends one of your rulings.

**D5. Experiments.**
- (a) Back to at most 8 rows, the oldest settled at each of your plays.
- (b) Keep 16.

*Recommend (a).* Sixteen rows recreates the "what is on?" problem you raised on 11-17.

## 7. Stop or pause

- The Hard bot push until the fronts land (D2). The curve keeps running.
- New world content (trees, wildlife, cliff variants, biomes) until week 1's frame numbers show headroom. Planets come after the fight and the slime in his look order anyway.
- New scripted attacks or mini-boss kinds. The roadmap is shrinking a list of seventeen.
- Lab studies with no pass line or budget: plumbing, the average-slime model, cell cycles.
- Endless mode, field-notes card art and music, unless he asks.
- Three-team contests, except for a choice that sets the art direction.
- Raising `MOST_OFF`, and a report for every lab batch (numbers go in commits and `predictions.md`).
- Pushing commits onto PRs the queue has already taken.
- More media on main. E takes up "media off main" in week 2.

## 8. Brainstorm

1. **Fun checks in CI.** The bot plays planets 1 to 5 every night. The fight readout computes the fun report's numbers: regrowth, warning time, early deaths, wave gaps, lulls. NOW.md shows a trend line per planet, and a jump flags that day's merges before he plays. The tools mostly exist (`research/fun`). It would have caught 12-04.
2. **A seed of the week.** P picks one run seed each Monday. The bot plays it nightly; if he plays, he plays it too. His log is then compared with the bot's games and with last week's, so "less fun" becomes a paired comparison at no extra effort.
3. **A ghost of Scott.** A three-day lab to fit a bot to his 200 logs: orders a minute, retreats, formations. It passes only if it predicts his wins and losses on held-out logs better than the greedy bot. The greedy bot never steps back; he does.
4. **The run in three minutes.** Each Friday E films the run bot through all twelve steps at zoom 6, as a reel linked from NOW.md. It checks our own work and shows steps 7 to 12, which he has not reached on this account.
5. **One finished planet before seven ports.** Before fronts reach planets 6 to 8, finish planet 1 completely: front, comeback, a counter he chooses, a tell that reads at zoom 6, a sound, and an end on a peak (the roadmap's direction E). It tests every link of the fight loop, so the pattern that gets copied already works in play.
