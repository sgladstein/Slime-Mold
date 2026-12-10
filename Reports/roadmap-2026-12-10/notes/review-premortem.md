# R3: pre-mortem of the merged roadmap (merged-draft.md)

Reviewer 3, red team. It is January 7, 2027. Scott is not playing a game he loves, Milestone 2 is not done, and the threads are tangled again. Why?

**The short answer.** D repeats the operating rules of 11-17 and 11-27, which failed twice, and adds more scope than either plan had. From 11-28 to 12-10 only lint-enforced rules held: handoffs and what-is-new lines stayed current because a lint fails a PR without them (C, section 2). Every rule left to a thread's discipline failed: one owner per file, Direction as the one queue, `MOST_OFF`, NOW.md. Almost all of D's fixes are of that second kind, and it parks the CI ideas that would have been of the first ("a frame budget check in CI; a determinism lint", D section 8).

## 1. Five failure stories

**F1. The lanes dissolve a third time (about 60%).**
- **What happens.** Squad and Look start Dec 10-11. Scott plays the Sprawler build and sends a burst of asks (59 rulings 11-28 to 12-01, C). Squad takes one, renames itself to it, finishes and is resolved, as the 11-28 Enemy lane became "Graph slime regrowth after kills" and was resolved 11-30 (`threads-since-11-28.txt`).
- **Why it spreads.** Other asks land while owners are busy; Scott hates waiting (memory, 11-20), so the coordinator starts ask threads past the cap of two. On 11-28 it started a Difficulty thread while Enemy and Direction were both live (memory `direction-lane-2026-11-28`).
- **The Monday restart.** D's weekly fresh restart is where lanes die: on 11-20 the Look lane was dropped twice at a handoff.
- **What D has against it.** A text rule addressed to the same coordinator. Decision 1, a card he has already answered this way twice (11-17 and 11-27).
- **Signal.** More than two threads outside the lanes commit on two days running, or a lane is renamed or resolved.

**F2. Phase 3 runs long and makes the game harder again (about 55%).**
- **The Sprawler's real cost.** Its "6 thread hours" bought a front that missed its own pass line by one map and lacks the fire counter its card promises; its first batch wiped 5 of 8 squads (`slime-fight-roadmap-2026-12-09.md`).
- **Every pass line points up.** Phase 1 needs "bites at least today's front"; the Sprawler, soldiers bitten "at least as often as today's (today none)". Every port makes its slime harder.
- **Later slimes are slow to test.** They carry 100k to 365k walkers; planet 5 already took about 20 real minutes a game on the software GPU (memory `arms-batch`). And Gate G3 needs "your next play of that planet", past step 6 where he has never played on this build.
- **The likely course.** The Trunk lands around Dec 15 and the Swarmer around Dec 21, so the holiday build has two unseen fronts on steps 3-6, where his runs already die. His holiday log reads "way harder" again.
- **Signals.** The Trunk is not landed by Dec 15. A lab arm wipes the bot on more than 2 of 8 maps. Deaths in the first two minutes of his logs reach 12-04's 11 in 25.

**F3. Measurement eats the Engine thread and the PC (about 55%).**
- **The record.** Engine was alive throughout. Yet the 1070 retime (last full one 11-24) and the star-map save check (open since 11-28) went undone for 12 days while it served the bot thread (B).
- **D's load.** Week 1 gives the same thread the 12-step table, a 72-game soft-lock sweep, the 1070 frame table, the CI save test, freezing the bot, winding down the bot's Hard games and the per-pass budget table. Week 2 adds the whole-run game, the launcher change and a two-night handicap ladder.
- **The PC.** It runs only when Scott leaves it on. 118 of his 200 logs start 04:00-06:59Z, the same night slot the batches use (`play-log-files.txt`).
- **The chain.** Week 1 slips, so week 2's tuning of steps 7-12 slips, and the Dec 22 build ships untuned.
- **Signal.** No 1070 table by Dec 14.

**F4. Hold planets and the finale starve the critical path (about 40%; higher if he says yes, and these are the cards he says yes to).**
- **Cost.** A puts Hold at 5-7 days and the finale at 7-10, each across three threads: more than all of phase 3.
- **Hold.** On 12-01 he put Endless "outside Milestone 2 by his choice" (`wiki/decisions-game.md` line 108).
- **The finale.** A "multi-phase heart" is a scripted attack. It runs against his 12-04 rule that behaviours come from the simulation, not hardcoded clocks, and against phase 4, which retires scripted attacks.
- **Milestone 2.** Hold adds a row to every test: bot, save, frames, curve, soft lock.
- **Signal.** Any Hold or finale PR before the Swarmer's front lands.

**F5. The loop never closes (about 50%).**
- **No play.** His last log was 12-06, his longest gap since 11-18. Weeks 3-4 depend on his logs. If he does not play, the Dec 22-28 window freezes a week for nothing, and test 2 (his own two-hour run) cannot pass. Nobody has logged a run past step 6 on this account.
- **The freeze, again.** Decision 4 asks again for the difficulty freeze he turned down on 11-27 ("Five lanes, no freeze" over the recommended freeze, line 155). If he says no again, the ledger has no gate.
- **The cards.** Week 1 puts five plan decisions, a six-card digest, a 16-row Experiments card and the Trunk card before him. That is far over D's "five a week". The 72-hour default then deletes rows he asked for himself (`walls_cost` 12-01, cliffs 12-05).
- **Signals.** No log by Dec 20. A pick taken by default that he reverses.

## 2. The big bets

**Five threads, not four.** A and B both chose four and both left out Squad. D sided with C and cites his 11-17 "About 5 standing lanes", but that answer was given to a five-lane set-up that has now dissolved twice. Every extra standing thread adds a card source, a handoff and a Monday restart.

**A Squad and counterplay thread.** All three of its first jobs belong to other threads: the fire counter is `muster_fire`, a key in Slime's `engine.wgsl` passes; the economy trap is Direction's tuning number; the Trunk counter waits on a Trunk front with no design yet. It would also be a second thread that moves difficulty, and #1153's cut to auto-fire, from the squad side, helped cause 12-04's "way harder". His December asks were mostly squad-side, so it is the thread likeliest to become an ask-catcher; the Squad lane lasted three hours on 11-28. Counters are field rules of the slime, so give them to Slime.

**Hold and the finale now.** Only after Milestone 2. A design page at most in this window.

**Restating the bot tests.** Half a goalpost move. Dropping "the bot wins Hard" is honest, since the Swarmer attacks it loses to are about to be replaced. But the restatement also drops any evidence that Hard can be won, while Hard step 2 ended 6 of his 18 runs (A). It reverses a pick he made six hours earlier, and the handicap ladder is a new bot project under another name. Keep Hard in the test as a ratio (Hard needs at most k times Fair's handicap), and freeze the wording until Jan 7.

**Batching difficulty changes.** The goal is right; a calendar batch is the wrong tool. A weekly build with two fronts, two counters, a landing clearing and a new Hard offset makes it harder to see which change did what, not easier. Use A's per-PR reference numbers instead: the bot's time to win on steps 1-3, a replay of his last log, and the first bite. Offer the run build to him; don't recommend it.

**Measure first, or build what he feels first.** Five of D's seven week-1 exit tests are measurements or documents. What decides whether he gets past step 5 is cheap and sits in D's "decided small" list: the landing clearing, Hard's offset growing with the step, a real fire counter. Those come first. Measuring steps 7-12 helps no one until a run reaches them, and D replaces their attacks one to three weeks after tuning them.

## 3. The strongest alternative: a short run he loves, with the rules in CI

**Milestone 2a, by Dec 22.**
- Steps 1-6 (Drifter, Sprawler, Trunk, Swarmer) each get a front, a counter, a tell and a two-sided difficulty band.
- Week 1 lands the landing clearing and Hard's offset by step.
- Steps 7-12 keep today's attacks, with only a soft-lock sweep on GitHub, numbers tuning and one 1070 night.

**Four threads:** Direction, Slime with counters, Look and frames, Engine. Ask threads go on as today, because the coordinator will start them anyway.

**Enforced in CI:** a `Difficulty:` trailer on any PR that touches a difficulty constant, with CI posting the reference numbers; an owner quote to raise `MOST_OFF`; a NOW.md staleness check; C's nightly fun readout on steps 1-6.

**In January:** the Sporer through the Dozer, Hold and the finale, copying a pattern proven in his play.

**Does it beat D?**
- **On a game he loves and threads that stay untangled: yes.** It works where he plays (every round he has logged since 11-28 was on planets 1-6), halves the scope, and enforces the sum by machine.
- **On Milestone 2: no worse.** Test 2 needs his own two-hour run, so D's chance of finishing by Jan 7 is under 10% either way.
- **Its real cost.** If he plays a whole run over the holidays, steps 7-12 still meet him with the old attacks.

## 4. At half capacity

Not hypothetical: usage ran out on 11-17 and from 11-25 to 11-27. **Cut** the Squad thread, Hold and the finale, the handicap ladder, the whole-run bot game, the Sleeper, Grudge and Dozer fronts, the 8-recipe save test (keep "play.cmd does not pull mid-run"), map-scale look work and Monday restarts. **Keep** the Trunk and Swarmer fronts with counters, the landing clearing and Hard offset, one 1070 night, the Experiments card, things-to-try, NOW.md and the CI difficulty trailer.

## 5. Ranked changes to D

1. **Safeguard: enforce in CI, not in prose.** A `Difficulty:` trailer with reference numbers that CI posts. An owner quote to raise `MOST_OFF`. A NOW.md staleness check. Bring back the frame-budget and fun-readout checks from the parked list.
2. **Safeguard: make lanes persist mechanically.** A lane never renames itself to an ask and is never resolved; it pulls work from a backlog in its handoff. Drop the Monday restart. Direction checks `list_threads` daily.
3. **Cut the Squad thread; run four.** Counters go to Slime, economy numbers to Direction, squad asks to ask threads.
4. **Cut Hold and the finale from this window.** A design page in week 4 at most.
5. **Reorder week 1 toward what he feels.** The landing clearing, Hard offset by step, a real Sprawler fire counter, the Trunk front, the end-card bug, things-to-try. One 1070 night. The late-half table moves to week 2 on GitHub.
6. **Scope phase 3 to steps 1-6 before Dec 22.** The Sporer through the Dozer in January. Never tune steps 7-12 and then replace their attacks.
7. **Give each front's pass line a two-sided band.** Bot losses must stay within a margin of the step's baseline, in place of "bites at least today's".
8. **Use per-PR reference numbers in place of the calendar batch.** Offer the run build as his choice, quoting his 11-27 "no freeze".
9. **Hold the card budget, starting with D itself.** One card for D's five decisions, with defaults. Never delete by default an Experiments row he asked for. The 72-hour default applies to looks only.
10. **Set a PC calendar.** The bot's Hard games stop now. The 1070 frame table is the first night. The queue goes in NOW.md.
11. **Restate the bot tests once.** Hard stays as a ratio, the ladder is capped at two Engine days, and the wording is frozen.
12. **Plan for no holiday play.** Weeks 3-4 must not wait on his logs. No freeze unless he says he will play. The Jan 7 card says up front that test 2 needs his run.
13. **Put early-warning lines in NOW.md:** threads committing outside the lanes; first-two-minute deaths and orders a minute in his last log; fronts landed against plan; PC queue depth; cards older than 72 hours.

**Verdict:** the right diagnosis, carried by the same unenforced rules that failed twice and over-scoped by a third; cut to four threads and steps 1-6, and put the rules in CI.
