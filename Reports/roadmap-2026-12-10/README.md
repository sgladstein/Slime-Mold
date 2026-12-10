# Slime Mold: game review and roadmap, Dec 10 to early Jan

2026-12-10, for Scott, on his ask of 2026-12-10 03:59Z: "Start a thread to do a deep review of the current state of the game and what we need to work on next. How many threads to split up the work. Build a full roadmap for the next few weeks. They run 3 independent agents explorer/brainstorm and adversarial reviews" ("Extra effort"). The live copy, with his comments, is the Claude Doc [Slime Mold: game review and roadmap](https://claude.ai/artifact/9Q38ZoNYW1eu3Fxkxucvwa); this file is its text as of revision 9. Nothing here is decided until he answers the three cards in *Decisions for you*.

## The answer in brief

The game's parts are strong and the close-up fight looks good, but nobody is playing, measuring or steering it as a whole run. The plan below fixes that in three steps. By Dec 23, steps 1-6 are finished: each slime there fights its own readable way, with a counter you can buy and a tell you can see. The twelve-step run is safe and smooth to play from Dec 22. Milestone 2 is measured on Jan 7, and the back half is finished in January.

- **Five standing threads, your five lanes of 11-17, restarted with guards so they don't dissolve again:** Direction and run; Slime fights; Squad and arsenal; Look, sound and frames; Engine and measurement. The bot thread keeps your "Keep at Hard" pick until Dec 16, then folds into Engine. Your own "start a thread" asks still get their own threads.
- **Milestone 2 lands in late January, not early January.** The evidence review found the slime work about two weeks slower than the first draft assumed. Steps 1-6 are finished by Dec 23, the Sporer by Dec 30 and the Sleeper by Jan 7. The Grudge and the Dozer follow by mid-January, because their big maps need your PC.
- **Three cards for you:** start this plan with five lanes; the run's shape (Hold planets taken from Endless, and a home-world finale: designed now, built in January); and how difficulty changes reach your play.
- **The biggest single finding is a quick fix.** World detail on Auto almost never steps back up in your window. It is fed the 16.7 ms vsync interval but needs under 16.0 ms to climb, so since 11-28 you have played 88% of planet seconds at its 40% floor. About half a day fixes it, and the game will look sharper at once.

## Where the game stands today

None of Milestone 2's six exit tests is fully met, and none has been re-measured since 11-28. The parts work; the whole has had no owner since the Direction lane went quiet on 12-01.

**What works.** At zoom 6 to 12 the fight reads well: the Trunk's lit, raised tendril reaching the squad, droplets at its tip, soldiers you can count. The shop shows each card's DPS change and the planet ahead. The star map's Safe, Fair and Hard picks are a real choice, and you use them. Landing cards read well. Asks become features within hours, and the merge queue is not a bottleneck (25-35 minutes a batch).

**How the run is played.** Since 11-28 you started 18 runs. Six ended at step 1, eight at step 2 (six of them on a Hard pick), two at step 3 and two at a Hard step 5. Nothing past step 6 has been played on the twelve-step map. Much of this is you testing each day's changes, such as ten one-minute planet 2 tries on 12-03. Your 11-27 run did steps 1-6 in 55 minutes, so twelve steps at that pace is about 1 h 50 m. Your longest recent session was Endless: about 110 of your 238 game minutes since 12-01, with 8-14 turrets there against 0-3 in the run.

**What has changed since you last played (12-06 05:50Z).** Four slime rules landed that you have not met: the budding allowance (12-08, which replaced kills stick), the Drifter's biting front (12-09), comeback waves (12-09) and the Sprawler's strikes (#1267, 12-10).

**The look at map scale.** Slime levels draw straight seams between crystals, so on step 10 the slime looks like a map of red, orange and purple countries. The Drifter's home body is a flat orange lake, and crystals are big flat hexagons. A step-6 planet's end card says "PLANET 4".

| Exit test | Today | Newest evidence |
| --- | --- | --- |
| 1. Every planet ends by wiping out the slime; the bot wins all 12 steps on all pips; no soft lock | The rule holds. The bot part fails, and soft locks are checked on planets 1-3 only | 12-10, Hard steps 5-6 at an hour: plan bot 0 of 8 decided games won, look-ahead 2 of 10 |
| 2. A run of 2 hours or more, his own | Not shown | 124 logs since 11-28, none past step 6 |
| 3. The curve: later and harder steps cost more | Not met, and the measure is flawed: a Hard loss ends early, so it counts fewer soldiers lost | 11-28 curve page: walls at steps 7, 8, 11, 12 and on Hard |
| 4. Save and resume | Holds within one build. It fails across builds, because play.cmd pulls main at every launch and sets another build's save aside | The only byte-checked save test is a 2,000-walker race map for 5 s |
| 5. 60 fps at 4K on the GTX 1070 | 98% of your seconds ran at 57 fps or better, but only because Auto sat at its 40% floor | Your own frame lines since 11-28; last whole-frame 1070 retime 11-24 |
| 6. Everything built is on, and the pages are current | Not met | 16 Experiments rows, 9 off (most added on your own asks); things-to-try from 11-27; NOW.md from 11-28 |

**How the work has run.** 386 merges in 12 days, and the code grew by 35% (166,500 to 224,600 lines). Four of the five lanes started on 11-28 had stopped by 12-01, and 78 one-ask threads took their place. Commits from 18 threads touched the slime's shader and 20 the view's, so no one could see the sum. The week of 12-04 had 16 new threads in one day, and that is the build you called "way harder and less fun". Since 12-06 the work narrowed to two long research threads. The bot thread merged 65-80 PRs and seven ideas that came out flat, and Hard is still 0 wins at 30 minutes. Steps 5-6 are the Swarmer, whose attacks the slime roadmap replaces this month. Six decision cards have waited 4 to 7 days in threads that went quiet.

## What to work on next

Ranked by what you will feel in play, then by what blocks it.

1. **Make steps 1-6 fight in ways you can read and answer.** The slime has 17 kinds of attack, 11 of them on clocks or size lines. The slime roadmap's phase 3 (a front per slime) is the right fix, but each front must land with a tell you can see at zoom 6-12 or hear off-screen, and a counter you can buy. The Sprawler shipped without either. Each front's lab test should also pass a two-sided band, so a new attack can't make its step much harder or softer than today's.
2. **Fix World detail on Auto and set a frame budget.** Auto ratchets down to 40% and climbs back only after 240 unbroken fast seconds. Your 11-22 pick ("Half resolution on 4K, with a switch") is the bar: 50% at 4K holding 60 fps. Then one 1070 night times all twelve steps, and new world content waits until the budget is known.
3. **Give the whole an owner again.** A Direction and run lane keeps NOW.md as a dated scorecard, rewrites things-to-try, keeps a ledger of every change that moves difficulty, and sweeps stranded cards. CI enforces the rules that prose didn't: a difficulty line with reference numbers on PRs that change difficulty, and a check that NOW.md is current.
4. **Make the twelve-step run safe to play end to end.** A soft-lock sweep over all twelve steps, play.cmd keeping a run's build until the run ends (so a mid-planet save survives updates), and a save test on generated planets with trees, water and height.
5. **Stop the difficulty whiplash.** Your calls went easy, easy, hard, harder, grind in 14 days while about 20 changes a day landed. How changes reach your play is card 3.
6. **The player's side needs its own lane.** Your orders a minute fell from 21 to 11. On Hard the bank can sit under a soldier's 400 with no income for minutes after the pumps fall, which may be a soft lock for a person too. Walls and turrets have no job in the run (0-3 built) while Endless uses 8-14.
7. **End planets and the run on a peak.** Your 12-06 note: "most of the game having the same feeling clearing out area after area". The cornered remnant should fight back, and step 12 needs a finale rather than a bigger mop-up.
8. **The slime at map scale, and sound.** Level seams, the flat home body and the flat crystals are your look order B. Sound has had no owner since the composer thread ended; each front's tell should have a voice.

Later, after Milestone 2: run variety (each step drawing one of two neighbouring slimes, or biomes rolled per planet), planets that remember you (your 11-25 direction), and veterans who carry between planets.

## The roadmap, Dec 10 to Jan 7

![The roadmap by lane and week: steps 1-6 finished by Dec 23, Milestone 2 measured on Jan 7](roadmap.png)

Slime fights is the critical path: each front lands with its tell from Look and its counter from Squad and arsenal. Everything else runs beside it, and nothing after Dec 22 waits on your play.

**Week 1, Dec 10-16: make your next session count.**

- *You will see:* a sharper picture at 4K once Auto can climb again, things-to-try naming the four new rules, fire burning back the Sprawler, and the Trunk attacking its own way if its lab passes.
- *Exit tests:* the Auto fix merged, with fewer seconds at the floor in a 4K window bench; every NOW.md test row has a dated number; the 1070 table on twelve steps is in Reports/; the soft-lock sweep covers twelve steps; the Trunk front landed or has a dead-ends line; things-to-try changed.

**Week 2, Dec 17-23: steps 1-6 finished, and the holiday build.**

- *You will see:* steps 1-6 each with their own attack, tell and counter card; holiday notes on Dec 22 with films of every slime; a run that keeps its build when you come back to it.
- *Exit tests:* the Swarmer front landed or dead-ended; each landed front's bot losses inside its step's band; play.cmd does not pull mid-run; CI posts the difficulty numbers; the Hold and finale design pages sent.

**Week 3, Dec 24-30: holidays. Land what passes, fix fast.**

- *You will see:* the Sporer's front on steps 7-8, and quick fixes to anything you hit.
- *Exit tests:* the Sporer landed or dead-ended; a save test on generated planets is green; no bug from your logs open past a day; the weekly films page posted.

**Week 4, Dec 31 to Jan 7: measure and decide.**

- *You will see:* the Sleeper's front, a measured scorecard, and the Milestone 2 card with the January plan.
- *Exit tests:* every scorecard row dated Jan 4 or later; the retire-list card sent with each scripted attack's share of bites.

**Mid-January:** the Grudge and Dozer fronts, run on your PC because their maps are too big for GitHub's lab job; the scripted attacks you pick retire; Hold and the finale are built if card 2 is yes. Milestone 2 closes when you play a whole run.

## The thread split: five standing lanes

Five standing threads on Opus 5.5, your own "About 5 standing lanes" of 11-17 and "Five lanes" of 11-27. The Lab folds into Slime fights, which runs its lab on branches. The bot thread runs under your "Keep at Hard" pick until Dec 16, then folds into Engine. Your "start a thread" asks, parallel threads and contests still get threads of their own.

| Lane | Goal by early January | Owns | First three jobs |
| --- | --- | --- | --- |
| **Direction and run** | You always know what is on, new, measured and waiting; no change to difficulty goes unseen | NOW.md, news/, wiki/decisions pages, the Experiments list, the difficulty ledger, tuning numbers in run.rs, route.rs and the star map, design pages for Hold and the finale | NOW.md as a dated scorecard; things-to-try for the four unplayed rules; one sweep of the six stranded cards |
| **Slime fights** (today's "Find what makes slime fights fun") | Each slime attacks its own readable way; planets end on a peak; scripted attacks retired | engine.wgsl (Enemy passes) and the Params rows it adds, tiers.rs, bosses, raids, shapes, bulwark, front, strikers, waves, hunt.rs, the ladder and slime keys in run.rs, big.rs (frozen) | the Trunk's front; fire that burns the Sprawler's muster; the Swarmer's front |
| **Squad and arsenal** | Every front has a counter you can buy and choose; the base half has a job | squads, steer, paths, cover, cmd, shots, buildings, doors, raising, rounds, guns, bullets, kit, input.rs, squadmode.rs, the Endless files | the Sprawler's counter as a shop card or tool; the Hard economy trap; the Trunk's counter |
| **Look, sound and frames** | The fight reads at your zoom, each front has a tell, 60 fps at your 11-22 bar | view.wgsl, marks, sprites, ui.rs, start, menu, draw, autodetail.rs, levelgen, wildlife, src/sound/, wiki/looks | fix Auto's step-up; level seams and the end-card number; the Drifter's and Sprawler's tells with a voice cue |
| **Engine and measurement** (today's Engine lane) | Milestone 2 measured weekly; saves and soft locks safe on 12 steps; CI guards; the only queue for your PC | gpu/mod.rs, turn, world, score, rules, main.rs, headless, hands, playlog, resume, snap, the bots, CI, scripts, play.ps1, the lint | one 1070 night on 12 steps; the 12-step soft-lock sweep; play.cmd keeps a run's build until the run ends |

**Rules that keep the lanes alive** (the last two plans broke on rules left to a thread's discipline; only the ones a lint enforced held):

- A lane is never renamed to an ask and never resolved by itself. It pulls work from a backlog at the top of its handoff, and only you end a lane.
- When a lane's context is spent, it writes its handoff and the coordinator starts its successor at once.
- New asks in a lane's area go to that lane unless you say "start a thread". An ask thread names its lane and writes a line in that lane's handoff.
- Lanes ask you in their own thread, as you ruled on 11-28. Twice a week Direction lists any card older than 72 hours in one message, so none is stranded.
- Research gets a pass line first, then two lab batches or two days per mechanism, then it lands or gets a dead-ends line.
- Shared files: a front's tell needs Slime's field, Engine's binding and Look's pass; each lane changes only its own part and names the others in the PR. Each lane edits its own Experiments row; Direction keeps the list.
- Only Engine queues jobs on your PC, by a calendar shown in NOW.md, and never while you play. Slime's lab batches go to GitHub, except the Grudge and Dozer maps, which need the PC.

**Why five, not four or six.** Your attention is the scarcest resource, then your PC; the merge queue can carry over 100 PRs a day, so it is not the limit. Four lanes (no Squad lane) was argued by three of the six agents: counters for the slime live in the slime's own shader. But the counter you buy, the guns as a draw, the economy trap, and the walls and turrets that have no job in the run are all on the player's side, and phase 3 without them repeats 12-04's "harder and less fun". Six or more brings back the card flood and the shader collisions.

## Decisions for you

Three cards in the thread, each with a recommendation. Everything else below is either already your ruling or a question a lane brings you after its first review.

1. **Start this plan with five standing lanes?** Recommended: yes, as written. The alternatives are four lanes (Squad's work split between Slime fights and ask threads) or changing the plan first.
2. **The run's shape.** Recommended: design pages for a Hold planet (Endless's beacon fight offered as a fork every 3-4 steps) and a home-world finale in December, built in January after the fronts. The alternatives are to build Hold now beside the fronts, or keep twelve wipe-out planets. Both bend your 12-04 "simulation only" ruling unless their waves come from the slime's own muster, which is how they would be designed.
3. **How difficulty changes reach your play.** Recommended: they keep landing as they pass (your 11-27 "Five lanes, no freeze"), but each PR that moves difficulty carries reference numbers from the bot on steps 1-3 and a ledger line, so a jump is seen before you play. The alternative is one weekly batch of difficulty changes, with looks and fixes landing any time.

**Kept as you ruled.** The bot keeps pushing Hard steps 5-6 under your 12-10 pick, with a stop line: it ends on Dec 16 unless the hour-long games show a clear gain, because steps 5-6 are the Swarmer and its front replaces the attacks the bot loses to. The 60 fps bar is your 11-22 pick of half resolution on 4K. Experiments rows you asked for stay; Direction shows how often you have used each, and you strike any you're done with.

**Questions the lanes will bring you after their first review:**

- Direction: ease the landing (no slime within a few gun ranges at landing) and grow Hard's offset with the step (+1 at step 2 instead of +2.5)? Hard step 2 ended 6 of your 18 runs, though some were tests.
- Squad and arsenal: the formation rules and the shield look, both waiting since 12-04.
- Look: keep or drop the cliffs (waiting since 12-05), and which planet-variety idea comes first (waiting since 12-03).
- Engine, in week 4: restate Milestone 2's bot tests, with evidence, as a fixed bot and a handicap ladder that orders steps and pips.
- Two cards are already overtaken: the retake pace (the budding allowance replaced kills stick) and planet 2's options A-D (the Sprawler's front answers it). Direction withdraws them with a note.

**Your asks this plan pauses until about Jan 7.** Strike any line to keep it going.

| Your ask | When | Why it waits |
| --- | --- | --- |
| New world content: trees, wildlife, cliff variants, biomes | 12-03 to 12-05 | Resumes about Dec 21 inside the frame budget |
| Planet variety ("Think outside the box") | 12-03 | Its card goes to Look; building waits for the budget |
| Walls that cost steps in the main game | 12-01 | After the fronts, with Hold |
| Endless-only features, field-notes art, gun-range extras | 12-01 to 12-03 | Squad's December list is the counters |
| Planets that remember you; the slime spreading between planets | 11-25 | January, after Milestone 2 |
| The plumbing network | 12-09 | Four lab tests parked it as a dead end; reopen any time |

Music and sound are not paused: Look owns them now, starting with a voice cue for each front's tell.

## What the adversarial reviews changed, and the risks left

Three reviewers attacked the merged draft: one as your advocate, one auditing every number, one writing the pre-mortem of a failed January. Their verdicts were "ship with changes", "right direction, mostly sound counts" and "right diagnosis, over-scoped, rules unenforced".

| Review finding | What changed |
| --- | --- |
| The draft froze the bot and cut Experiments before you answered, and re-asked "Keep at Hard" hours after you picked it | Your pick stands with a Dec 16 stop line; rows you asked for stay; no re-ask |
| The frame case rested on a misread: Auto sits at 40% because its step-up rule can't pass under vsync, not because the GPU is short | The first frame job is fixing Auto (half a day), and the bar is your 11-22 pick |
| Phase 3 was about two weeks optimistic. The Sprawler was the cheap case and still missed its own pass line; late maps can't run in GitHub's 60-minute lab job | Steps 1-6 by Dec 23, the Sporer by Dec 30, the Sleeper by Jan 7, the Grudge and Dozer in mid-January on the PC |
| Hold planets and the finale would starve the critical path (12-17 days) | Designed in December, built in January, put to you as a card |
| A weekly batch reverses your 11-27 "no freeze" without saying so | Recommended: land as they pass, with reference numbers and a ledger; the batch is the alternative |
| The plan paused many of your asks without naming them | The paused-asks table, with strike-out |
| Rules left to a thread's discipline broke twice; only linted ones held | Lanes never resolve themselves; CI checks the difficulty line and NOW.md |
| Weeks 3-4 depended on your holiday play | No exit test needs your logs; fronts land on main as they pass; a weekly films page shows progress |
| Monday restarts would add about twenty handoffs | Dropped; a lane restarts only when its context is spent |
| Steps 7-8 would be tuned, then their attacks replaced | Steps 7-12 get soft-lock and landing fixes only until their fronts land |

**Risks left, with the early warning for each.**

- **The lanes dissolve a third time** (the pre-mortem put it near 60%). Warning: commits from threads outside the five lanes, or a lane thread resolved. Direction checks the thread list daily.
- **Fronts make the game harder again.** Warning: deaths in the first two minutes and orders a minute in your next log, and bot losses outside a front's two-sided band.
- **Measurement eats the PC while nothing you can feel changes.** Warning: PC queue depth in NOW.md, and any week whose "what you will see" line is empty.
- **Phase 3 slips further.** Warning: a front still in the lab after three days gets a card, not a third variant.
- **Usage runs out**, as it did on 11-17 and 11-25 to 11-27. At half capacity, keep the Trunk and Swarmer fronts with counters, the Auto fix, one 1070 night, things-to-try and NOW.md; cut Hold and finale design, the whole-run bot game and map-scale look work.

## How this was made

Three explorer agents reviewed the game independently, each from one lens: the player and designer (who also filmed steps 1, 3, 6, 8 and 10 on main at 249edd0), systems and Milestone 2, and the producer. I merged their three plans into one draft. Three fresh reviewers then attacked that draft: your advocate, an evidence audit that re-checked 15 key numbers (9 held, 5 were corrected, 1 could not be checked in the repo), and a pre-mortem. This version folds in their changes.

Sources read: CLAUDE.md, NOW.md, the lane handoffs, wiki/decisions.md and wiki/decisions-game.md, Reports/README.md and dead-ends.md, the curve page of 11-28, the slime-fight roadmap of 12-09, your 124 play logs since 11-28 (their frame lines and headers), the bot thread's hard2 results of 12-10, the 386 merges since 11-28, the thread list, GitHub's CI history, and the project's memory notes.

## Notes behind this report

Kept whole, as the agents wrote them. Where a note and this page differ, this page holds: the reviews corrected the drafts.

- [Explorer A, the player and designer](notes/explorer-player.md): his play logs since 11-20, films of steps 1, 3, 6, 8 and 10 on main 249edd0 (contact sheet: [look-steps.jpg](look-steps.jpg)), the menus.
- [Explorer B, systems and Milestone 2](notes/explorer-systems.md): each exit test against the code and CI, the frame lines in his logs, ownership of files.
- [Explorer C, the producer](notes/explorer-producer.md): threads, merges, cards and lanes since 11-28, and how many threads to run.
- [The merged draft](notes/merged-draft.md): the three plans in one, before the reviews.
- [Review 1, the owner's advocate](notes/review-owner.md): what in the draft went against his rulings or picks.
- [Review 2, evidence and feasibility](notes/review-evidence.md): 15 key numbers re-checked (9 held, 5 corrected, 1 could not be checked in the repo), the Auto detail step-up rule, phase 3's pace.
- [Review 3, the pre-mortem](notes/review-premortem.md): how the plan fails by mid-January, and the guards against it.
