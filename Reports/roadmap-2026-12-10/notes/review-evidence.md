# R2: evidence and feasibility audit of merged-draft.md (2026-12-10)

Method: I re-derived each claim from the repo (main 249edd0, then origin/main 0181b16 after #1267 merged), the 200 play logs on `origin/play-logs` (headers, `t=` and `frames` lines, parsed with awk), `curve-out`, and GitHub REST. Facts marked (memory) come from read-only project notes: `slime-phase3-sprawler-2026-12-09`, `slime-phase3-trunk-2026-12-10`, `engine-lane-2026-11-29`. No memory note tried to direct an agent.

One trap runs through all three drafts. A log file named `planet-N` uses N for the curve place (`map=planet:N`), not the step. The step is the header's `planet=` field. Hard adds 2.5 places, so "planet 4" in a filename is usually a Hard step 2.

## Claims table

| Claim | Verdict | Evidence |
|---|---|---|
| 18 runs since 11-28, none past step 5; nothing past step 6 on the 12-step map | **Confirmed** | 18 `run=` ids: 6 ended at step 1, 8 at step 2 (6 on a Hard pick), 2 at step 3, 2 at a Hard step 5. Step 6 appears only on 11-27. He did reach planets 7-8 on the old 8-planet map (11-22, 11-25). |
| Auto at the 40% floor in 88% of planet seconds | **Number confirmed, reading wrong** | 14,391 of 16,303 `frames` lines (89 logs); already 76% on 11-24..27. Auto stepped down 57 times and up twice. In the window it is fed the vsync interval (at least 16.7 ms, `main.rs` `auto_frame`), but a step up needs p95 + cost < `ROOM_MS` 16.0 or 240 unbroken fast seconds (`autodetail.rs`). The share mostly measures that rule, not missing GPU headroom. |
| Frames dropped on "planets 4-5" | **Wrong label** | These are curve places 4-5, i.e. Hard picks of steps 2-3. On 12-05: 27 s at a steady ~48 fps (31k-walker Sprawler, zoom 6), and 86 s with 36% of seconds under 57 fps (88-98k Trunk). Since 11-28, only 1.6% of planet seconds fell under 57 fps. |
| MOST_OFF 16, 9 rows off | **Confirmed** | 16 rows, 9 default off. Raised 3 → 16 in eight commits (12-01..12-09), each on Scott's own ask or card. |
| Steps 5-6 are the Swarmer | **Confirmed** | `curve_depth_of` gives 3.55 and 4.18; `nearest` gives 4, i.e. `LADDER[3]`. The species follows the step, not the pip. |
| Four of five lanes stopped within three days | **Not repo-verifiable** | Comes from the thread list only. `direction.md` and NOW.md last changed 11-28. The other lane handoffs were kept current by topic threads. |
| `muster_fire` did not land in #1267 | **Confirmed; implication overstated** | Merged 04:20:59Z: "Not landed: alarm burning the muster", and the key is absent on main. "It fears fire" is still true: `fire_alarm` 50 (fire as a fence) stays in `SPRAWLER_KEYS`. |
| hard2: Hard 0/8 (plan bot), 2/10 (look-ahead) | **Confirmed** | `obs/e94ba27a-hard2/analysis.txt`. Main: 8 losses and 2 games open at 3,600 s. Look-ahead won at 1,371 s and 2,779 s. Only 10 games an arm. |
| Only save test: 2,000-walker race map, 5 s | **Confirmed, with nuance** | That GPU test checks bytes equal. A window test round-trips F9 and the autosave on the 1,250-walker fork map at 6 s, checking only the time. No test uses a generated planet. |
| play.ps1 pulls main every launch | **Confirmed** | `git pull --ff-only origin main` unless there are local edits or no network. `resume.rs` sets another build's save aside. |
| Endless ~110 of 235 game minutes since 12-01 | **Confirmed** | 110.3 of 238.4. 72 of those minutes are one 12-06 session, mostly on fast-forward. |
| ~90 bot PRs, 7 bot dead ends | **Say 65-80** | 80 by a word-bounded keyword match; the loose match's 87 includes "both". C counts 65 for the bot thread. The 7 dead ends are confirmed. |
| The Sprawler took ~6 thread hours | **Misleading** | 22:20Z pick to 04:20Z merge is 6 h of wall time, of which 3.7 h was waiting on his card. The lab was about 2 h, reusing the Drifter's passes (#1250-1251). Both batches missed the land line; it shipped with no tell and no counter. |
| 11-27: steps 1-6 in 55 min | **Confirmed, dated** | 37 planet minutes, on the build he called "too easy". |
| Five unplayed rules, including kills stick | **Four** | #1242 replaced kills stick with the budding allowance; kills stick is now an Experiments choice. |

## Feasibility of the critical path

The Sprawler was the cheapest slime phase 3 will see. Its map is small (about 30k walkers), and it reused the Drifter's muster passes; 8 maps × 300 s ran in 15-18 minutes a batch on 8 GitHub shards. Scott also answered its card the same night. Even so, neither batch met the land line. Fire, part of its pass line, could not be separated from shots.

The Trunk already needs a new mechanism: amber charge in spare muster bits and a new 16-byte Params row. Its first pilot made the game easier (memory).

The late slimes do not fit the plan's lab rule, "lab batches go to GitHub". The Arms job has a 60-minute timeout and a 35-minute game budget. Engine's handoff records step 12 at 1/13 real time on software Vulkan, so a 5-minute step-12 game takes about 65 minutes. So the Grudge (128-166k walkers) and the Dozer and home world (about 365k) need the PC or a workflow change. The plan gives the PC to Engine alone.

On top of that, each port needs:
- a card when its design forks;
- a Look tell and a Squad counter;
- the plan's own weekly-build rule and Dec 22-28 freeze.

Realistic dates:
- Trunk, Swarmer and Sporer, attack only: about Dec 19-22.
- Sleeper, Grudge and Dozer: about Jan 5-12.
- Tells and counters for all seven: mid-January.

"1-2 days a slime" holds only for the attack, and only on steps 1-6. D's "late fronts land" in week 4 has no slack, so the Jan 4-7 Milestone 2 re-measure would run on fronts that have only just landed, or have not.

**Engine, week 1.** The tools exist: `pc-curve.ps1`, `curve.yml`, `curve_table.py`, `run_bot_summary.py --check`, `view-cost.ps1` and `LARDER_COSTS=gpu`.

The compute fits if the PC is on:
- The 12-step table and a 72-game sweep take about 2-4 PC hours each, at the 12 game-s/wall-s measured on 12-02 (memory).
- On GitHub they take tens of runner hours. CLAUDE.md's census rule then needs his OK, and on 12-01 he stopped a curve he called "36 hours of work" (memory).

The 1070 table needs the PC alone, and his evening play pauses every batch. That puts it in competition with the session the plan most wants him to have.

What is not built yet:
- the CI save test;
- a handicap key (none exists);
- run builds;
- folding in the bot thread.

Memory also records Remote Control pauses on usage limits, runners dying when that session restarts, and a bot report that arrived 3 days late. Expect the table, the sweep and the save test in week 1, and the 1070 table and the ladder in week 2.

## Ownership and conflicts

Sessions committing since 11-28: `engine.wgsl` 18, `view.wgsl` 20, `main.rs` 31, `run.rs` 18, `gpu/mod.rs` 18, `switches.rs` 12.

- **`gpu/mod.rs`** is Engine's in D, but every front adds Params there; #1267 added 31 lines.
- **`run.rs`** has three writers in D: Slime (the ladder, `*_KEYS`, `does_to_you`), Direction (tuning constants) and Squad (Hold needs `Level`, the mission and the star map).
- **`switches.rs`** is Direction's in D, yet every port edits its row; #1267 did.
- **Counters live in Slime's shader.** `muster_fire` and the Trunk's planned `amber_fire` are `engine.wgsl` and `gpu/mod.rs` keys.
- **Tells span three owners.** `view.wgsl` reads no muster field today, so a tell needs Slime's field, Engine's binding and Look's pass.
- **Frame cuts reach Slime's passes.** On planet 8 the simulation's GPU time is about half the frame (`autodetail.rs` notes: 12.4 ms a step, 3.1 a frame).
- **Orphans:**
  - `levelgen.rs`: the landing clearing.
  - `resume.rs` and `snap.rs`: needed for the save test and run builds.
  - The Endless family: `endless.rs` exists and is named for Hold, but its siblings `endless_waves.rs`, `endless_board.rs`, `endless_map.rs` and `endless_shop.rs` are not.
  - Also unowned: `route.rs`, `wildlife.rs`, `hunt.rs`, `rounds.rs`, `raising.rs`, `big.rs`.

## Exit tests: can a tool measure them today?

**Week 1.**
- The 12-step table: yes (curve tools), given runner time or the PC.
- The 1070 table: partly.
  - Only 10 of the 19 anchors in `view-cost.ps1`'s `knockouts.json` (from 11-15) still occur once in today's `view.wgsl`.
  - The bench has no vsync, so Auto there does not behave as it does in his window.
- "Every NOW.md row has a number": test 2 can only be an estimate without his run.
- Trunk landed or dead-ended, Experiments at 8 rows or fewer, things-to-try changed: countable. The Experiments row count needs his card.
- "No card older than 72 h blocks a thread": no tool, only thread states.

**Week 2.**
- The curve test ends "or the wall is named" and the frame test "or a merged fix list". Neither can fail.
- The whole-run game with resume at step 7:
  - `league=run:SEED:12` and `save_at`/`branch` exist;
  - the run overruns `curve.yml`'s 300-minute timeout on software Vulkan, so it is PC-only;
  - 1070 repeats broke twice (12-02, 12-04), so "resume matches within 1%" can fail for reasons unrelated to saving.

**Week 3.** The hourly `fight-readout.yml` supports scored predictions. Nothing finds his bugs except reading logs.

**Week 4.** Test 2 needs his own run, and tests 1 and 3 change only if he accepts decision 2.

## Ranked corrections

1. **Re-read the frame evidence before buying a week of view work.**
   - In his vsync'd window Auto almost never steps up: `ROOM_MS` 16.0 is below the 16.7 ms interval it is fed (2 step-ups against 57 step-downs).
   - First, instrument or fix the step-up rule in `autodetail.rs`, about half a day.
   - Until then, drop "88% at the floor" as proof of a GPU shortfall, and drop decision 5(a)'s floor-share criterion.
   - Restate the facts: 98.4% of his seconds were at 57 fps or better. The drops were on Hard steps 2-3.
2. **Re-date phase 3.**
   - Trunk, Swarmer and Sporer: about Dec 21.
   - The late three: about Jan 5-12, run on the PC.
   - Tells and counters: mid-January.
   - Move the Milestone 2 re-measure after the last front, or scope it to steps 1-8.
3. **Fix ownership before starting five threads.**
   - Slime owns its `gpu/mod.rs` Params, its snap fields, and the engine passes behind counters; Squad designs the counters.
   - Split `run.rs` by section, and give `route.rs`, Hold and the Endless files one owner.
   - Name owners for `levelgen.rs`, and for `resume.rs` and `snap.rs` (Engine).
4. **Settling Experiments is Scott's card, not "decided small".** Every raise from 4 to 16 was his ask or card, including `old_rock` on 12-06.
5. **Make the exit tests able to fail.** Remove "or the wall is named" and "or a merged fix list". Restate week 4's test 2 as the bot's whole-run length plus his median minutes per step.
6. **Don't tune steps 7-8 in week 2** from a table the Sporer port invalidates the same week. Tune steps 9-12 only.
7. **Load Engine's week 1 honestly.** Name each batch's runner time and get his OK where CLAUDE.md requires it. Plan the 1070 table and the ladder for week 2; the handicap key does not exist yet.
8. **Fix the frame-table method.**
   - Time at pinned 50% and 40% (Engine's 12-04 rule).
   - Score his window's Auto from his own `frames` lines.
   - Refresh `knockouts.json` first.
9. **Don't use the Sprawler's "~6 thread hours" as a per-slime rate.** Say: about 2 h of lab plus a 3.7 h card wait; missed the land line; no tell, no counter.
10. **Reword the fire counter.** The `fire_alarm` fence works; what is missing is fire as an answer to strikes, an `engine.wgsl` pass. Scope Squad's week 1 job to design and bot checks.
11. **Count four unplayed rules, not five.**
12. **Say "65-80 bot PRs"**, not ~90.

**Verdict:** The plan points the right way and most of its counts check out. But its frame-rate case rests on a misread metric, its phase 3 dates are about two weeks optimistic, and the files every front touches (`gpu/mod.rs`, `run.rs`, `switches.rs`, the counter passes) remain contested.
