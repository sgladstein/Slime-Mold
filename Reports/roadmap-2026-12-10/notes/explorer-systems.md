# Explorer B (systems, evidence, the milestone): review and roadmap, 2026-12-10

Lens: a technical director asking how far Milestone 2 is from done, by evidence, what the shortest sound path is, and whether it is still the right target. Tags: **[checked]** means I verified it myself today (repo at 249edd0, GitHub REST, the `play-logs` and `curve-out` branches). **[doc: X]** means I took it from a document or project memory note X without re-measuring it.

## 1. Verdict in five lines

1. No exit test of Milestone 2 is fully met. Test 1's rule part holds (a planet ends only when the slime is wiped out) but not its bot part; tests 3, 5 and 6 fail; test 2 is unproven; test 4 holds only within one build, and `play.cmd` pulls a new build at nearly every launch.
2. The bot clauses (tests 1 and 3) tie the milestone to the bot's skill against a slime being rebuilt planet by planet. Twelve days, about 90 PRs, about 8,150 lines and 7 dead ends bought, on Hard steps 5-6, 0 decided wins in 8 (plan bot) and 2 in 10 (look-ahead, up to 2 hours of wall time a game). Replace them with a frozen bot and a handicap ladder.
3. The critical path is the slime-fight rebuild: six slimes still need fronts, then the scripted attacks retire. Whole-run numbers taken before that are stale. Engineering tests (saves, frames, soft locks, Experiments) should run now, beside it; curve and run length after.
4. The largest unwatched risk is frame rate and the 4K look. In Scott's own play since 12-05, World detail sat at Auto's 40% floor (about 1536x802 world pixels on his 4K screen) in 96-100% of seconds on every planet, and planets 4 and 5 still dropped below 57 fps in 36-85% of seconds (short sessions). There has been no full GTX 1070 retime since 11-24.
5. Keep the milestone's aim but re-cut it: 2a "every slime fights its own way, and the run is sound" (about 12-23), 2b "a whole run measured end to end" (about 01-07). Four standing threads, one card digest a day, open-ended bot strategy work paused.

## 2. Milestone 2 scorecard

| # | Exit test (NOW.md) | Status | Newest evidence (date) | What is missing | How to measure it now |
|---|---|---|---|---|---|
| 1 | Every planet ends with the slime wiped out; the bot wins all 12 steps on Safe, Fair and Hard; no soft lock | **Rule holds; bot part not met; soft lock checked on planets 1-3 only** | hard2, `curve-out` `obs/e94ba27a-hard2/analysis.txt` (12-10 04:10Z) **[checked]**: steps 5-6 Hard, plan bot 0 decided wins in 8 (2 open at 3,600 s), look-ahead 2 in 10 (wins at 1,371 and 2,779 game s; one game 7,521 s of wall). Steps 7-8 conceded as the wall 12-04 **[doc: memory bot-dial-tuning]**. Last whole 12-step curve 86b8401d (about 11-30), 58 of 108 won per arm **[doc: engine handoff]**. Nightly bot (planets 1-3, 3 pips x 3 seeds) passed its soft-lock check 12-10 00:28Z **[checked]** | Soft-lock coverage of steps 4-12; a winnability proof independent of bot skill | PC sweep: 12 steps x 3 pips x 2 seeds, 900 s cap, `run_bot_summary.py --check` (72 games, 3-4 PC h); winnability by the handicap ladder (idea 2) |
| 2 | A run of 2 h+; his own run lands at 2 h+ | **Unproven** | 11-27: steps 1-6 in about 55 min **[doc: NOW.md]**. Since 11-28: 124 logs, planets 1-6 only, no run past planet 6; planet 1 lasted 3-19 game min, planet 2 1-5 min, mostly losses **[checked: play-logs]** | A whole run, which nobody may ask him for | `played=` in `run.txt` when he plays one; meanwhile his median minutes by step (1-6) plus the ladder's time to win (7-12) |
| 3 | The curve: no step a wall for every plan; later and harder cost more | **Not met; the measure is flawed** | 11-28 page: walls at steps 7, 8, 11, 12 and Hard; "Hard and Fair split 11 to 11, because a Hard planet ends early" **[doc: Reports/curve-2026-11-28]** | A measure that losses don't censor: an early loss counts fewer soldiers lost than a long win | A frozen bot; per step and pip, the least starting handicap at which it wins 2 seeds of 3; his 1-5 end-card ratings (#1235) as the check |
| 4 | Save and resume, between planets and mid-planet | **Holds within one build; fails across builds** | `planet.sav`, 180 s autosave, F9, `run.txt`; `snap_fields!` forces every GPU field to be classified **[checked]**. The one save test plays a 2,000-walker race map for 5 s, not a generated planet with trees, water, height or musters **[checked]**. Another build's save is set aside and the planet relands; `play.ps1` pulls at every launch **[checked]**. The 1070 star-map check is open since 11-28 **[checked]**; the `grow=0` landing difference is untraced **[doc: memory]**. Autosave hitch 6-18 ms at 30-50 MB in his logs **[checked]** | A generated-planet test; a cross-build path or a build pinned per run | CI: each of 8 recipes at small area, play 30 s, save, load, play 10 s, bytes equal (lavapipe repeats); then one 1070 star-map run |
| 5 | 60 fps on his 1070 at 4K, 12 steps, Hard step 9 and home world | **Failing on planets 4-5 in his play; late steps unmeasured** | His `frames` lines, one a second, 11-28 to 12-06, 23,140 s at 3840x2004 **[checked]**. 11-28 to 12-01: under 57 fps in 0.1-10% of planet 4 seconds, 5-15% of planet 5. 12-05, after trees, both at the 40% floor: planet 4 85% of 27 s (median 48 fps), planet 5 36% of 86 s. Bench: 12-02 p95 21.1-22.9 ms at detail 50 **[doc: performance handoff]**; 12-05 valley view at zoom 6 23.3 ms, trees 8.1 ms, 3.9 after the cull **[doc: trees-team-a]**; wildlife +0.7-2.6 ms p95 **[doc: fauna]**; the front untimed **[checked]** | Steps 7-12 and the home world on today's build; a meaning of "as shipped" Auto can't meet by dropping resolution | PC: steps 1-12 Hard, seed 1, 4K, Auto, camera on the squad, 5 min each: p95 and share of seconds at the floor (about 1.5 h, alone) |
| 6 | Everything built is on; pages list what is new and the few experiments off | **Failing** | 16 rows, 9 off by default; `MOST_OFF` raised from 3 (11-17) to 16 (12-09) **[checked: switches.rs]**. `things-to-try.txt` last changed 11-27, NOW.md 11-28 **[checked]** | Settling the rows; a current things-to-try | One card over all 16 rows (on, choice, delete); target 5 rows or fewer, 3 or fewer off |

## 3. Ranked problems and risks

1. **The bot clauses are the project's sink, and their target moves.** 90 of 386 merged PR titles since 11-28 are bot or curve work (by keyword); `strat*`/`league*`/`research/drills` gained 8,153 lines in 51 commits; `Plan` has 82 dials **[checked]**. Seven bot dead ends since 11-28 (learned mover, flee, storm-first, dodge, distil, `jobs=2`, sidestep) **[checked]**; five hand-made fixes in a row flat **[doc: handoff]**. The look-ahead wins Hard only in hour-long games at 1,200-7,500 wall seconds each **[checked: hard2]**. Steps 5-6 are the Swarmer **[checked: `run::LADDER`, `curve_depth`]**, third in phase 3's queue, so its Hard tuning is void within about a week. Cost of going on: a thread plus most PC nights, the resource test 5 needs. Cost of the fix: 2-3 Engine days for a frozen-bot ladder.
2. **Frame rate and the 4K look have regressed, unmeasured end to end.** His logs: Auto at its 40% floor in 88% of all planet seconds since 11-28 (14,391 of 16,303), in 96-100% on every planet since 12-05, and frame drops on planets 4-5 even at the floor **[checked]**. He sees about 16% of 4K's world pixels, though he ranks the visuals high. Timing is pinned at `detail=50` **[doc: memory long-runs-pc-first]**, right for build-to-build comparison but blind to what Auto does to his picture. `view.wgsl` went 6,217 to 10,366 lines in 106 commits since 11-28 **[checked]**. Cost: about a week of focused view work, which nobody owns today.
3. **The core loop is mid-rebuild and unplayed.** Kills stick, the budding allowance, the biting front, comeback waves and the Sprawler strikes (#1267, queued) all came after his last log (12-06 05:50Z) **[doc: CONTEXT]**; phase 3 changes six more slimes. The fight readout scores every log he sends (`fight-readout.yml`) **[checked]**. Risk: two weeks stacked on proxies, as on 12-03 to 12-06. Bounded if each port keeps its Experiments fallback.
4. **Mid-planet resume does not survive an update.** `play.ps1` pulls main at every launch; main took 18-76 merges a day (2-8 on 12-06 to 12-08); any new commit makes `planet.sav` another build's, and the planet relands **[checked]**. Endless has a cross-build layer; the run has none. The only save test is a race map. Cost: half a day to pin a build per run, 2-3 days for a board layer, a day for a CI test on 8 recipes.
5. **Soft-lock coverage stops at planet 3; Hard has an economic death spiral.** The nightly bot plays planets 1-3 only **[checked]**. On Hard, pumps fall, the bank sits under a soldier's 400 with zero income for minutes (5:5 Hard: 163 from 150 s to the loss at 372 s while harvesting) **[doc: memory bot-hard-fixes]**. Whether a human can climb out is unknown; if not, it is a soft lock in all but name. Cost: 3-4 PC hours, maybe a harvest-income floor.
6. **Scott's attention is the slowest step.** Six cards open 4-7 days (planet 2 A-D, formations, shield look, variety order, cliffs, retake pace) **[doc: CONTEXT]**; about 100 topic threads each send their own cards, unqueued. Fix: one digest a day, and no thread blocks on a card.
7. **Lanes dissolved; front pages drifted.** NOW.md and `handoff/direction.md` last changed 11-28, `lab.md` 11-26, `things-to-try` 11-27 **[checked]**. `engine.wgsl` (Enemy's) took 78 commits and `view.wgsl` (Look's) 106 since 11-28, from many threads **[checked]**: collision risk in the shared shaders, and every new thread re-reads 15-90 KB handoffs. Cost: a Direction day, then upkeep.
8. **Complexity grows faster than it is retired.** Rust and WGSL 166,546 to 224,625 lines (+35%) in 12 days; `engine.wgsl` 5,089 to 6,974 lines and 81 compute passes; engine keys 161 to 206 **[checked]**; 17 attack systems, 11 on clocks or size lines **[doc: slime roadmap]**. Each adds frame cost, save fields, determinism risk and bot work; phase 4 is the only planned deletion.
9. **1070 determinism is fragile.** Repeats broke twice (12-02 the Herald lump grow, 12-04 the strikers' condense), each a first-come atomic deciding game state, both fixed (#1142, #1209) **[doc: memory]**. Every front pass can bring it back, and paired curves then unpair silently. Cheap guards: idea 5.
10. **Experiments sprawl.** Nine rows off against the rule's three; rows are not settled at his next play, and each card adds one. One card and a day of deletions.
11. **The CPU engine (D8).** `big.rs` 7,944 lines, 47 tests, reached by 49 files; GPU-only rules are turned off in twin tests (`twin_settings` sets `downhill` 0) **[checked]**. Fine through the milestone by his ruling.
12. **CI and the queue are not a constraint.** Last 400 runs (12-05 to 12-10): queue 82 green, 6 red, 17 cancelled; source-PR CI 18-23 min, a queue batch 24-35 min; peak 76 merges a day (12-02) **[checked]**.

## 4. Roadmap, Dec 10 to about Jan 7

Principle: engineering tests (soft locks, saves, frames, Experiments) run now, beside the slime rebuild; balance and length tests (curve, two hours) wait for the fronts to settle. Critical path: phase 3 (Trunk, Swarmer, Sporer, Sleeper, Grudge, Dozer), then the phase 4 retire card, a three-day rules freeze, the ladder and the scorecard. The Sprawler took about 6 thread hours and two GitHub batches from design to queue **[doc: memory slime-phase3]**; at 1-2 days a slime, phase 3 ends about 12-21 to 12-24. Everything else runs side by side.

**Week 1, Dec 10-16: measure the run as it is; keep the fight moving.**
- Slime fight: the Trunk's front (port or dead end), then start the Swarmer; each port quotes its pass shares from `LARDER_COSTS`.
- Engine: the 1070 batch (steps 1-12, Hard, seed 1, 4K, at Auto and at pinned 40%, camera on the squad; p95 and the share of seconds at the floor, front and wildlife included); the 12-step soft-lock sweep; a CI save test on the 8 recipes; freeze the bot at a tag and build the ladder (`handicap=BANK_MULT`, binary search 1x-4x).
- Look: a per-pass 4K budget table for planets 1-8, then the first trees and base-pass cuts.
- Direction: NOW.md re-cut to this scorecard; one digest clearing the six stale cards; the Experiments card; a new `things-to-try.txt`.
- *Exit:* NOW.md dates every test 12-14 or later; every sweep game ends by its clock or its stall is filed with a save; a 12-step 1070 table is in `Reports/`; the save test is green on 8 recipes; the Trunk front is landed or dead-ended; Experiments has 8 rows or fewer.

**Week 2, Dec 17-23: the middle slimes; frames in budget.**
- Slime fight: Swarmer, Sporer, Sleeper, each with a dodging-bot arm and a film; the yardstick bot plays steps 5-6 on main and on the Swarmer port, so the curve change is attributed.
- Look: planets 1-8 at Auto on the 1070 within the decision 3 budget.
- Engine: the ladder on steps 1-8; a build pinned per run in `play.ps1` (decision 4); the atomics guard (idea 5).
- Direction: the run-length estimate from his logs and the ladder's time to win; a card on more or longer planets if 12 steps come out under 2 h.
- *Exit:* three more slimes landed or dead-ended; planets 1-8 in budget; ladder rows for steps 1-8 on one page; a run resumes mid-planet after main moves.

**Week 3, Dec 24-30: the last fronts and the retire list.**
- Slime fight: Grudge and Dozer, then the phase 4 card, with each scripted attack's share of damage from tagged bites (#1254).
- Engine: the sweep again on the new fronts; the ladder on steps 9-12 and the home world.
- Look: a readable tell for each front at zoom 6 and 12; steps 9-12 and the home world in budget.
- Direction: score any holiday logs against the fight readout's predictions.
- *Exit:* every slime attacks by a front, or keeps its old attack by a recorded decision; the retire card is sent; the sweep is clean on 12 steps; the ladder covers 12 steps x 3 pips.

**Week 4, Dec 31 to Jan 7: freeze, rerun the scorecard, fix what it finds.**
- Three days with only fixes in the slime rules on a tagged run build (looks and tools may land); then the full scorecard: sweep; ladder ordering (later steps need more handicap, Hard more than Fair, Fair more than Safe); the 1070 table; the save test; Experiments at 5 rows or fewer with 3 or fewer off; NOW.md current. A things-to-try line offers a whole run on the run build.
- *Exit:* milestone 2a's tests pass; only "his own run at 2 h+" waits on him.

## 5. Thread split

**Four standing threads plus the coordinator.** The bot thread pauses; its tools go to Engine as a frozen yardstick.

| Thread | Goal | Owns (files) | First three jobs |
|---|---|---|---|
| **1. Slime fight** (today's "Find what makes slime fights fun", as the Enemy lane) | Each slime attacks its own way from its own fields; retire the attack zoo | `engine.wgsl` (its passes), `big.rs` (frozen), `tiers.rs`, `bosses/raids/shapes/bulwark.rs`, `front.rs`, `strikers.rs`, `waves.rs`, the ladder in `run.rs` | 1. The Trunk's front. 2. The Swarmer's front, with the yardstick bot on steps 5-6 before and after. 3. The Sporer's front |
| **2. Engine and run integrity** (today's Engine lane thread) | Tests 1 (soft lock), 3 (the ladder), 4, and the 5 measurement; the PC queue; CI | `gpu/mod.rs`, `turn/world/score/rules.rs`, `main.rs`, `headless.rs`, `playlog.rs`, `resume.rs`, `snap.rs`, `strat*`, `league*`, `scripts/`, `play.ps1`, `.github/` | 1. The 12-step 1070 frame batch at Auto and at 40%. 2. The soft-lock sweep plus the CI save test on 8 recipes. 3. The frozen bot and the handicap ladder |
| **3. Look and frame budget** (revive the Look lane) | Test 5 met with the look kept; the tells for the new fronts; the open look cards | `view.wgsl`, `view.rs`, `draw.rs`, `marks.rs`, `ui.rs`, `start*`, `sprites/`, `autodetail.rs` (by agreement with Engine), `wiki/looks/` | 1. A per-pass budget table for planets 1-8 at 4K. 2. Trees and base-pass cuts. 3. The muster tell for the Drifter and the Sprawler |
| **4. Direction** (revive) | The scorecard, NOW.md, the one daily card digest, Experiments settling, the run's length and tuning numbers, routing his new asks | `NOW.md`, `news/`, `wiki/decisions*.md`, `handoff/direction.md`, tuning constants by agreement | 1. Re-cut NOW.md with the scorecard. 2. The stale-card digest plus the Experiments card. 3. The run-length estimate from his logs |

**How they coordinate.**
- Shared shaders: `engine.wgsl` changes come from thread 1, `view.wgsl` changes from thread 3; anyone else sends a small PR titled with its pass and tells the owner. Thread 3 draws the fronts' tells from fields thread 1 already writes, a contract noted in both handoffs.
- The PC: thread 2 alone queues PC jobs. Nights carry sweeps and ladders, at most 3 games at once (8 GB, `-MinFreeGB 2`); a declared window runs 1070 timing alone; his play pauses everything (the watcher exists). Thread 1's lab batches go to GitHub, whose runners repeat games exactly **[doc: slime roadmap]**.
- Cards: through thread 4, one digest a day, at most three picks, each with a recommendation that the asking thread works meanwhile where it can be undone, the other side kept a switch. Nobody blocks on a card.
- Topic threads for his new asks stay, but each names its owning lane, writes that lane's handoff, and adds no Experiments row without thread 4.

**Why four.** The merge queue carries over 70 merges a day and four threads make 15-30, so it does not bind. The PC binds: about 3 GPU games at once, timing alone, and two threads queuing there (Engine and the bot thread) already made obs1's report 3 days late **[doc: memory bot-lookahead-distil]**, so one PC owner. Scott's attention binds hardest: six cards are already stale, and every standing thread is another source of cards. Not three: the frame work is a week in `view.wgsl` that neither the slime thread nor Engine should hold, and without Direction the front pages drift (they have). Not five: a standing Squad and arsenal lane has no milestone test this month; its open cards (formations, shield look) go into the digest and a topic thread builds the pick. No standing lab: thread 1 runs its lab on branches.

## 6. Decisions for Scott (five)

1. **Replace the bot clauses of tests 1 and 3.**
   - (a) As written: the bot wins all 12 steps on all pips.
   - (b) A frozen bot and a handicap ladder: each step and pip is winnable at some handicap; later steps need more; Hard needs more than Fair and Fair more than Safe. Add the 12-step soft-lock sweep, with his 1-5 ratings as the cross-check.
   - (c) Drop the bot tests; his play only.
   - **Recommend (b).** His 12-10 "Keep at Hard" pick stands as a time-boxed bot experiment: nights only, after the Swarmer's front lands, with a stated stop line (for example, at least 4 decided wins in 10 Hard games at 1 h, else stop).
2. **Re-cut the milestone into 2a and 2b.**
   - 2a, by about 12-23: every slime attacks by its own front, no soft lock on 12 steps, mid-planet resume across updates, frame rate in budget, Experiments at 5 rows or fewer.
   - 2b, by about 01-07: the ladder curve and the run's length on a frozen run build.
   - **Recommend yes.** It orders the work by what invalidates what.
3. **What does "60 fps at 4K, World detail as shipped" mean?**
   - (a) p95 under 16.7 ms and at least half the seconds above Auto's 40% floor on planets 1-12.
   - (b) p95 under 16.7 ms at any Auto level (met by lowering resolution).
   - (c) Accept 45-50 fps on late planets.
   - **Recommend (a).** It protects the look, which he ranks high. Today's evidence says (b) is met only by sitting at the floor.
4. **Mid-planet resume across updates.**
   - (a) `play.cmd` does not pull while a run is in progress (it says so and offers "update and restart the planet").
   - (b) A cross-build board layer like Endless's.
   - (c) Accept relanding.
   - **Recommend (a):** half a day, and it gives clean before-and-after logs. Add (b) later only if he asks.
5. **Settle Experiments in one card over all 16 rows (on, a choice, or delete).** Evidence for the card: in 124 logs from 11-28 to 12-06, 101 ran with no switch changed, and he tried only `prey` (10), `quiet_start` (7), `steer_face` (4), `rock_shape` (3), `smell` (2), `stream` and `counted_ceiling` (1 each) **[checked: log headers]**. Recommend: delete or fold in the rows he never touched (`crystal_regrow`, `walls_cost`, `repair_near`, `guard_pay`, `cliffs`, `rock_water`, `shoot_down`), and keep the slime rows until their slimes settle. That brings the count back under his rule.

## 7. Stop or pause

- **Pause open-ended bot strategy work:** new `Plan` dials, hour-long look-ahead Hard batches, and distil or learn rounds, until the Swarmer's front lands. Then decision 1 governs. Freeze the bot at a tagged commit as the measuring instrument.
- **Stop raising `MOST_OFF`.** A new row settles an old one in the same PR.
- **Stop timing only at pinned `detail=50`.** Keep it for build-to-build comparison, and also report at Auto with the floor share, since that is what he sees.
- **Pause features outside the milestone until 01-07** (bug fixes excepted): Endless growth, gun-range extras, music, field-notes art, more wildlife. If he asks, they are built through the owning lane, frame budget checked first.
- **Keep parked:** the plumbing study (phase 5, dead end 12-09), and the slime behaviour plan's phases B-E unless phase 3 needs them.
- **Stop open-ended lab branches:** lab work neither landed nor dead-ended in 3 days gets its dead-ends line and its branch deleted (84 remote branches today **[checked]**).

## 8. Brainstorm: bolder ideas

1. **Run builds.** Direction tags `run-YYYY-MM-DD` weekly; `play.cmd` offers "continue my run (run build)" or "latest (new run)". This fixes cross-build saves, gives every play log a known rule set, and gives the ladder and the 1070 table a fixed target while main keeps moving.
2. **Difficulty as the handicap a fixed player needs.** Freeze the bot. For each step and pip, binary-search the starting-bank multiplier (or extra soldiers) at which it wins 2 seeds of 3. A wall becomes a number that orders steps and pips and survives slime rewrites (rerun the ladder; don't retune the bot). About 4 games a cell, under 2 PC nights for 36 cells.
3. **A frame budget in CI.** `scripts/shader-stats` gives static instruction and register counts with no GPU **[doc: README]**. Flag a PR that raises a pass's count by more than 5% without a `Frame-cost:` line, and run a nightly 12-step 1070 frame table to `curve-out` when the PC is on.
4. **His own frames lines as test 5.** The window logs fps, detail and per-part times every second **[checked]**. A frame section in `fight_readout.py` (seconds at the floor and under 57 fps, by planet) scores test 5 on the real machine at every session for free; this review measured it that way.
5. **A determinism lint and a nightly repeat check.** Both 1070 drifts came from an atomic whose return order decided who acts. A CI grep on `engine.wgsl` flags `atomicAdd`/`atomicSub`/`atomicExchange` results feeding a branch unless marked `// order-free:`, and one `LARDER_HASH=1` game played twice nightly on the PC alerts on a split.

---

Facts from project memory (read only): `bot-hard-fixes-2026-12-09`, `bot-dial-tuning-2026-12-03` (Scott's 12-04 pick: steps 7-8 the wall, aim at 5-6), `bot-lookahead-distil-2026-12-05`, `perf-survey-2026-12-01`, `soldier-cap-perf-2026-12-02`, `run-save`, `engine-lane-2026-11-29`, `long-runs-pc-first`, `slime-phase3-sprawler-2026-12-09`. No memory note tried to direct an agent.
