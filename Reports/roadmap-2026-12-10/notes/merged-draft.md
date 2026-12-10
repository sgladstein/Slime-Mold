# Merged roadmap draft (for adversarial review), 2026-12-10

Synthesis of three independent explorer drafts: explorer-player.md (player and designer), explorer-systems.md
(systems and Milestone 2), explorer-producer.md (producer). Evidence for each claim is in those drafts with
[checked]/[doc] tags; this file cites the draft letter. Dates are 2026, times UTC.

## 1. The answer in brief

- The parts are strong and the close-up fight looks good (A's stills: the Trunk at zoom 6 is glossy,
  lit goo; soldiers countable; shop and star map clear). But the game is not being played or measured
  as a run. Scott started 18 runs since 11-28 and none passed step 5; nothing past step 6 is logged on
  the twelve-step map (A). His last play log is 12-06 05:50Z. Five slime rules have landed or are
  queued since then that he has not played (kills stick, budding allowance, biting front, comeback
  waves, Sprawler strikes #1267).
- Nobody owns the whole. Four of the five lanes restarted 11-28 stopped within three days; 78 one-ask
  threads replaced them; NOW.md, things-to-try and the Direction handoff stopped on 11-27/28 (C). In
  the week of 11-28 to 12-05, 10-21 threads committed a day and the game went from "still too easy" to
  "way harder and less fun" with no one predicting it (C). From 12-06 the work narrowed to two long
  research threads with nothing in his hands (C).
- Milestone 2 has not been measured since 11-28. Today none of its six tests is fully met (B):
  bot clauses fail (Hard 0 decided wins in 8 for the plan bot at an hour; look-ahead 2 in 10); no run
  of 2 h; curve measure flawed; mid-planet resume breaks whenever play.cmd pulls a new build; frame
  rate: Auto sat at its 40% floor in 88% of his planet seconds since 11-28 and still dropped frames on
  planets 4-5; Experiments has 16 rows, 9 off, against his rule of three.
- **Plan for Dec 10 to about Jan 7:** week 1 make his next session count and measure the whole run
  as it is; weeks 1-3 give every slime its own readable attack with a tell and a counter (the
  critical path, the slime-fight roadmap's phase 3); weeks 2-4 make the run hold from landing to home
  world, cut a stable holiday build on Dec 22, and give the base-building half and the run's end a job;
  week 4 re-measure Milestone 2 against restated tests.
- **Five standing threads** (Direction and run, Slime fights, Squad and counterplay, Look and frame
  budget, Engine and measurement), plus at most two one-day ask threads. The coordinator routes each
  new ask to the thread that owns the area instead of starting a new thread.
- **Scott decides:** the thread model; pausing the Hard bot chase and restating the bot tests (bends
  his "Keep at Hard" pick of 12-10 03:57Z); Hold planets and a home-world finale in the run; weekly
  run builds and a holiday window; what "60 fps as shipped" means.

## 2. Where the game stands

**What it is** (A). Twelve star-map steps, each 2-3 planets marked Safe/Fair/Hard with contracts and
heat. Slime by step (run::LADDER): 1 Drifter, 2 Sprawler, 3-4 Trunk, 5-6 Swarmer, 7-8 Sporer, 9
Sleeper, 10-11 Grudge, 12 Dozer + home world. Landing sizes in A's films: 15k walkers step 1 to 128-166k
step 10. Every planet starts at 4 soldiers and ~2,000 food; kit carries over, soldiers do not. Around
it: 8 mini-boss kinds, hearts, strikers, waves, surges, starfall, hunt, dread; WASD, formations, aimed
fire, shields, healing, walls, doors, pumps, turrets; eight biomes with height, cliffs, rivers, woods,
wildlife; Endless (Hold the Beacon) as a separate mode.

**How he plays** (A, checked from play logs).
- 18 runs since 11-28: 6 never left step 1; 8 ended at step 2 (6 on a Hard pick); 2 reached step 3;
  2 reached step 5. He likes the Hard pip; an early Hard is a run-ender.
- His 11-27 run did steps 1-6 in 55 min, so 12 steps at that pace is ~1 h 50 m.
- In the run he builds 0-3 turrets; in Endless 8-14. Endless was ~110 of his 235 logged game minutes
  since 12-01, with fast-forward on 83% of game seconds on 12-06.
- 62% of his seconds since 12-01 are at zoom 8 or closer.
- His words: 11-22 "still too easy"; 12-03 "Planet 2 was so hard"; 12-04 "way harder and less fun";
  12-06 "clearing out area after area"; 12-06 21:44Z "changes that have made the game less fun which
  I did not predict"; 12-01 on Endless "Maybe it becomes a planet later on".

**Look** (A, checked from stills). Close up at zoom 6-12 the fight reads well. At map scale the slime
reads as paint: the Drifter home body a flat orange lake; slime levels draw straight seams between
crystals (a red/orange/purple polygon map on step 10); crystals big flat hexagons. Bug: a step-6
planet's end card says "PLANET 4". He sees about 16% of 4K's world pixels because Auto sits at 40% (B).

**Milestone 2 scorecard** (B).
| Test | Today | Newest evidence |
|---|---|---|
| 1 every planet ends by wipe-out; bot wins 12 steps x 3 pips; no soft lock | Rule holds; bot part fails; soft-lock check covers planets 1-3 only | hard2 12-10: Hard 5-6 plan bot 0/8 decided wins at 1 h, look-ahead 2/10 |
| 2 run of 2 h+, his own | Unproven | 124 logs since 11-28, none past planet 6 |
| 3 curve | Not met; measure flawed (a Hard loss ends early so counts fewer losses) | 11-28 curve page: walls at steps 7, 8, 11, 12 and Hard |
| 4 save and resume | Holds within one build; fails across builds (play.ps1 pulls main every launch) | only save test is a 2,000-walker race map for 5 s |
| 5 60 fps at 4K on the 1070 | Failing on planets 4-5 in his own play; late steps unmeasured | his `frames` lines: 40% floor in 96-100% of planet seconds since 12-05; P4 under 57 fps in 85% of 27 s on 12-05; last full 1070 retime 11-24 |
| 6 everything on, pages current | Failing | MOST_OFF raised 3 to 16 in eight steps 12-01..12-09; things-to-try 11-27; NOW.md 11-28 |

**Work and cost** (B, C). 386 merges (365 PRs) in 12 days; code 166.5k to 224.6k lines (+35%);
view.wgsl 6,217 to 10,366 lines; engine.wgsl 81 compute passes; 17 attack systems, 11 on clocks or
size lines. ~90 bot/curve PRs (8,153 lines, 82 Plan dials, 7 dead ends) for Hard 0 wins; steps 5-6 are
the Swarmer, whose attacks phase 3 replaces within about a week. Six decision cards wait 4-7 days.
Git pack 2.31 GiB; handoffs 55-88 KB each. CI and the merge queue are not the bottleneck (25-35 min a
batch, 82 green / 6 red of last queue runs).

## 3. Ranked problems and opportunities

1. **The run is not played as a run; its back half (steps 7-12) is untested on this build.** Fix:
   measure steps 1-12 with the bot from Options' start-on-planet kit (Safe/Fair, 3 seeds) and a
   whole-run bot game; tune walls by numbers; cut a stable build he can play through. (A, B)
2. **Nobody owns the sum: difficulty, fun, frame budget, what is on.** Fix: a standing Direction and
   run thread with a difficulty ledger (one line per change that moves difficulty, with its measured
   effect), a nightly fun check on bot games for steps 1-8, and the front page. (C)
3. **Difficulty whiplash from a stream of changes.** Fix: slime-rule and tuning changes ship in a
   weekly run build with one what-is-new line and reference numbers (bot time to win and losses on
   steps 1-3, replay of his last log to 4:00, first bite after landing); looks and fixes land any time.
   (A, B "run builds", C ledger)
4. **The slime's attacks are unreadable and mostly on clocks** (17 kinds). Phase 3 is right; each front
   must ship with a tell he can see at zoom 6-12 or hear off-screen, and a counter he can choose. The
   Sprawler's card promises "It fears fire" but `muster_fire` did not land in #1267. (A, C; memory)
5. **The player's side has no owner.** Orders a minute fell 21 to 11; walls/turrets/pumps don't change
   how the slime attacks; the Hard economy trap (bank < 400 soldier price, zero income for minutes)
   may be a human soft lock. (C, B)
6. **Frame rate and the 4K look regressed, unmeasured end to end.** (B)
7. **The landing is a knife edge, sharper with depth.** Greedy wiped 14-27 s after landing on steps 3,
   6, 8, 10; an idle four bitten at 10 s on step 10 Safe; Hard's flat +2.5 at step 2 ended 6 of his
   runs. Fix (tuning): a landing clearing from world gen; Hard's offset grows with step. (A)
8. **The base-building half has no job in the run; Endless is the proven fun.** Fix: a Hold planet type
   from Endless's rules offered as a fork every 3-4 steps, with waves "rare early, often later". (A)
9. **No run ends on a peak.** Step 12 is the biggest map and ends in a straggler hunt. Fix: a home-world
   finale (his 11-16 idea of a boss-like entity at the slime's start crystal). (A)
10. **Same slime order every run** (planet variety card open since 12-03/04). Fix: each step draws one of
    two neighbouring slimes. (A)
11. **Cards scatter and go stale; research has no exit.** Fix: a digest twice a week; reversible picks
    take the recommendation after 72 h; each research mechanism gets a pass line and two batches or two
    days, then lands or is a dead end. (C, B)
12. **Mid-planet resume fails across builds; soft-lock coverage stops at planet 3; determinism fragile.**
    Fix: run builds (play.cmd doesn't pull mid-run), a CI save test on generated recipes, a 12-step
    soft-lock sweep, a determinism lint on atomics. (B)

## 4. Roadmap, Dec 10 to about Jan 7

Critical path: phase 3 fronts in play order (Trunk, Swarmer, Sporer, then Sleeper, Grudge, Dozer; the
Sprawler took ~6 thread hours and two GitHub batches), each with its tell and counter, then the phase 4
retire card. Engineering tests (frames, saves, soft locks, Experiments) run beside it from week 1; curve
and run length are measured on the run build.

**Week 1, Dec 10-16: know where we stand; make his next session count.**
- Direction: NOW.md re-cut with a dated scorecard; things-to-try rewritten for the unplayed rules; one
  digest closing the six stale cards (by C's reading two are overtaken, three are reversible and take
  the recommendation, one is a real question: planet variety); the Experiments card (16 rows; his logs
  show he touched 7, B); the difficulty ledger starts.
- Slime: #1267 lands; Trunk front designed, lab-tested, ported or dead-ended; Swarmer design.
- Squad: a working Sprawler counter (fire on its threads burns the muster) so the landing card is true;
  the Hard economy trap looked at; the formation pick closed.
- Look: the Drifter and Sprawler front tells at zoom 6/12 and off-screen; slime-level seams; the end
  card's number; a per-pass 4K budget for planets 1-8 with Engine.
- Engine: steps 1-12 Safe/Fair table (3 seeds, start-on-planet kit); 12-step soft-lock sweep; the 1070
  frame table on 12 steps at Auto with share of seconds at the floor; CI save test on generated recipes;
  freeze the bot at a tag; the bot thread's running Hard games wrap up and it folds into Engine.
- Exit tests: every NOW.md test row has a number dated 12-14 or later; the 12-step table exists on one
  commit; the 1070 table is in Reports/; Trunk front landed or dead-ended; Experiments at 8 rows or
  fewer; things-to-try changed; no card older than 72 h blocks a thread.

**Week 2, Dec 17-23: the middle slimes; the back half holds; the holiday build.**
- Slime: Swarmer and Sporer fronts (steps 5-8), each with tell and counter; the frozen bot on steps 5-6
  before and after the Swarmer port.
- Squad: counters for the Trunk and Swarmer fronts (walls hold a lane, turrets at a choke), checked in
  bot games; the Hold planet if Scott says yes.
- Direction: tune steps 7-12 by numbers only from week 1's table (size, head start, Hard's offset by
  step, landing clearing); run-length estimate; the Dec 22 run build with a five-line note.
- Look: frame cuts to the budget; tells for the Trunk and Swarmer; Hold looks if yes.
- Engine: a whole-run bot game (steps 1-12, Fair, seed 1) with save and resume mid-planet at step 7;
  play.cmd doesn't pull mid-run; the handicap ladder on steps 1-8.
- Exit tests: fronts on steps 1-8 with clips; the bot wins Fair on every step on 2 of 3 seeds or the
  wall is named with its number; the whole-run bot game ends with no soft lock and resume matches;
  frame p95 at or under 16.7 ms on measured steps per decision 5, or a merged fix list.

**Week 3, Dec 24-30: holidays. Read his play, fix fast, change little.**
- If he wants a window: no unseen slime-rule changes to the run build Dec 22-28; fixes within 24 h.
- Slime: Sleeper, Grudge, Dozer fronts on branches; the phase 4 retire card with each scripted attack's
  share of bites from tagged logs.
- Direction: predictions for his logs written before they arrive, scored after; the finale design page.
- Exit tests: every log he sends has a scored prediction; no bug he hits stays open past a day.

**Week 4, Dec 31-Jan 7: answer his play; measure the milestone.**
- One retune pass from his holiday logs (one notch per step he names); late fronts land; scripted
  attacks he picks retire; the finale's first playable if yes; Milestone 2 re-measured on the run build.
- Exit tests: six measured rows dated Jan 4 or later; a card: Milestone 2 done, or the gap plus 2-3
  options for what is next.

## 5. Thread split and operating model

| Thread | Goal by Jan 7 | Owns | First three jobs |
|---|---|---|---|
| 1 Direction and run | He always knows what is on, new, measured and waiting; the run holds end to end | NOW.md, news/, wiki/decisions*.md, Experiments rows, the ledger, the card digest, tuning numbers, star-map/route design, Hold and finale design pages | NOW.md scorecard; card digest + Experiments card; things-to-try |
| 2 Slime fights (today's thread) | Every slime attacks its own readable way; scripted attacks retired | engine.wgsl (Enemy passes), tiers.rs, bosses/raids/shapes/bulwark, front/strikers/waves, the ladder | Trunk; Swarmer; Sporer |
| 3 Squad and counterplay (new) | Each front has a counter he can see and choose; the base half has a job | squads/steer/paths/funnel/cover/cmd/shots/buildings/doors, input.rs, squadmode.rs, guns, bullets, kit, endless.rs for Hold | Sprawler fire counter; economy trap; Trunk counter |
| 4 Look and frame budget | The fight reads at his zoom; test 5 met without losing the look | view.wgsl, marks, sprites, ui.rs, start, menu, draw, autodetail.rs, wiki/looks | front tells; level seams + end-card bug; 4K per-pass budget and cuts |
| 5 Engine and measurement (today's Engine thread + the bot thread folded in) | Milestone 2 measured weekly; PC and CI healthy; the bot as a fixed yardstick | gpu/mod.rs, turn/world/score/rules, main.rs, headless, playlog, strat*/league*, CI, scripts, play.ps1 | 12-step table + soft-lock sweep; 1070 frame table; save test + run builds |
| 0-2 ask threads | one leaf ask done in a day | leaf files only | his ask |

Rules: (1) the coordinator routes each new ask to the owning thread; an ask thread only for leaf work of
a day or less, and any lever (slime strength, squad power, economy numbers, >0.3 ms a frame) goes to its
owner. (2) A change that moves difficulty adds a ledger line and waits for the weekly run build. (3)
Cards: Direction lists all open cards Mondays and Thursdays, at most five a week; a reversible pick takes
the recommendation after 72 h; blocked never means idle. (4) Research: pass line first, two batches or
two days per mechanism, then land or dead-end. (5) Handoff state blocks at most 6 KB; standing threads
restart fresh from their handoff each Monday. (6) Only Engine schedules the 1070; lab batches go to
GitHub. (7) Experiments at most 8 rows; a new row retires an old one. (8) Each standing thread's handoff
carries an "In flight" line that Direction copies to NOW.md.

Why five: his own 11-17 answer was "About 5 standing lanes"; the merge queue can carry 100+ PRs a day so
it does not bind; the 1070 binds (one owner); his attention binds hardest (one digest). Not four: the
counter side is what the fun framework's "effect" and "choose" rest on, and fronts without counters
repeat 12-04's "harder and less fun". Not six: no standing lab (Slime runs its lab on branches), no
separate bot thread (the bot becomes Engine's yardstick).

## 6. Decisions for Scott (each with a recommendation)

1. Thread model: (a) five standing threads + at most two ask threads, asks routed to owners
   [recommended]; (b) as now, a new thread per ask plus Direction; (c) four threads (no Squad thread).
2. The bot on Hard and Milestone 2's bot tests: (a) keep pushing Hard now (his 12-10 pick); (b) pause
   Hard until the Swarmer's front lands (~Dec 17-20), then a time-boxed Hard run with a stop line; restate
   tests 1 and 3 as: bot wins Safe and Fair on every step, a 12-step soft-lock sweep, and a frozen-bot
   handicap ladder that orders steps and pips, with his 1-5 ratings as the check [recommended]; (c) ease
   Hard.
3. The run's shape: (a) Hold planets from Endless offered every 3-4 steps, plus a home-world finale
   [recommended]; (b) finale only; (c) as today.
4. How changes reach his play: (a) weekly run builds for slime rules and tuning (looks and fixes any
   time), a Dec 22 holiday build, and play.cmd not pulling mid-run [recommended]; (b) as now, every merge
   to main at the next launch.
5. What "60 fps as shipped" means: (a) p95 under 16.7 ms with at least half the seconds above Auto's 40%
   floor [recommended]; (b) p95 at any Auto level; (c) accept 45-50 fps late.

Decided small (stated, reversible): stale cards closed by the digest; Experiments back to 8 rows or
fewer using his own switch history; things-to-try rewritten; level seams; the end-card bug; the landing
clearing and Hard offset by step as tuning.

## 7. Stop or pause

- The Hard bot chase until the Swarmer front lands (decision 2).
- New world content (trees, wildlife, cliff variants, biomes) until the frame budget is known.
- New scripted attacks or mini-boss kinds; three-team contests; reports for every lab batch.
- Raising MOST_OFF.
- Endless-only features, field-notes art, music, gun-range extras unless he asks (asks go to owners).
- Parked lab studies (plumbing, average-slime model, cell cycles).

## 8. Parked ideas (from the brainstorms)

Veterans who carry between planets; a nemesis slime shaped by how you beat the last; objectives beyond
wipe-out (Extract, Burn the nest, Escort); an end-card highlight and run recap; a seed of the week; a
bot fitted to his own logs; a weekly three-minute reel of the run bot through all twelve steps; a frame
budget check in CI; a determinism lint on atomics.
