# R1: the owner's advocate on merged-draft.md (2026-12-10)

The core is right: slime fronts with tells and counters first, and Hold planets and a finale put to him. But in four ways the plan goes against what he asked:

- It acts on its own recommendations before he answers.
- It re-asks or quietly reverses rulings he gave recently, one of them two minutes before he asked for this review.
- It parks many of his open asks, when he has said parked ideas get lost.
- It builds the holiday and January weeks on his play.

## 1. It acts before he answers

- **The Hard bot freezes in week 1, whatever he picks.** Decision 2 asks whether to keep pushing Hard. But week 1's Engine list already says "freeze the bot at a tag; the bot thread's running Hard games wrap up and it folds into Engine", and section 7 stops "the Hard bot chase". Pick (a) is pre-empted.
- **The Experiments cut is "decided small".** The plan cuts the rows to 8 and bans raising `MOST_OFF`. But nearly every raise from 7 to 16 was his own ask, and `src/build/switches.rs:132-160` quotes each one:
  - 12-03: "Give me two options on the experiments tab to test";
  - 12-04: "add experiment for if repair can happen in enemy proximity";
  - 12-05: "Add all these changes you made today as experiments";
  - 12-06: "We need an experiment to go back to the old slime and another to the old rock".

  He uses these rows: five of his seven planet 2 tries on 12-04 05:01-05:08Z ran `smell:on` or `quiet_start:on` (play-logs). He bent the three-row rule himself, as his 11-19 "guidelines not hard rules" allows. Week 1 also lists "the Experiments card", so the plan contradicts itself.
- **The formation pick is "closed" in week 1, and stale cards take their recommendation after 72 h.** Squad controls are where he is most hands-on: decisions-game.md:113-136 holds about twenty formation, split and repair rulings in his words in three days.

## 2. Answered questions re-asked; rulings reversed unnamed

- **"Keep at Hard".** The 12-09 16:50Z card offered "Keep at Hard", "Fair first, Hard is the wall" and "Ease Hard". He picked Keep at Hard at 03:57Z, two minutes before asking for this review. Option (b) is mostly the "Fair first" option he passed on, now recommended. The plan admits the bend, but re-asking within hours reads as flip-flopping. It also ignores his 12-02 words: "If your concern is that the difficulty has increased, that's great... The problem is the bot needs to get better" (memory `bot-target-food-slime-2026-12-02`). And (b) bundles in a rewrite of Milestone 2's tests 1 and 3, a goal change of its own.
- **Weekly builds plus rule 2 make a difficulty freeze.** Rule 2 says a difficulty change "waits for the weekly run build". On 11-27 23:55Z he picked "Five lanes, no freeze" over the recommended freeze (decisions-game.md:155). The plan never cites this.
- **Decision 1 is already his ruling.** He ruled "About 5 standing lanes" on 11-17 and "Five lanes" on 11-27. The lanes were not his choice to end: the Squad lane thread resolved itself three hours after it started (agent action, 11-28 06:14Z). What is new, routing his asks away from threads of their own, is not on the card.
- **Decision 5 was answered on 11-22.** He picked "Half resolution on 4K, with a switch" over "speed up the shader" (decisions-game.md:173). Auto at 40% sits below his half, so his pick is the bar.
- **The digest overrides his 11-28 rule.** His 11-28 03:27Z rule has lanes ask in their own thread (decisions.md:39); the plan's digest is capped at five cards a week. From 12-03 to 12-05 he answered 11 cards, mostly within minutes. The stale cards are the ones stranded in threads that went quiet. A digest for those fixes it. A cap takes away how he steers the look and feel.

## 3. Parked asks, against his 12-07 worry

He said on 12-07 02:03Z: "I do worry if we don't do it now, this will just get lost and never be done. If it's a better idea, why not do it now" (wiki/method/fun-metrics.md:59). Section 7 then pauses these, and never says they were his:

- **The plumbing study.** He asked about it 12-09 16:34Z (slime roadmap, line 310). Memory marks it "PARKED for his pick (don't lose)".
- **Music and sound.** From 11-28 to 12-03 he picked the music direction and the B4 slime voice, asked for the mixer, and said "I like the square lead coming in" (decisions-game.md:138-144; wiki/looks/sound.md:232). The plan stops music, and no thread owns sound, though its fronts need a tell "heard off-screen".
- **Planet variety.** His 12-03 ask was "Add more variety between planets. Think outside the box." The plan answers it with slime order (#10) and pauses world content (trees, wildlife, cliffs, biomes).
- **His other formats and features:**
  - three-team contests (his format, 12-04 23:05Z);
  - field-notes art (12-01);
  - the gun range (12-01, 12-03);
  - Endless;
  - walls that cost steps, which he wanted in the main game after testing them in Endless (12-01 19:19Z, decisions-game.md:102).
- **"Planets that remember you"** is his kept direction (11-25, decisions-game.md:163). Section 8 files it as a brainstorm idea.
- **Phase 4 loses "a planet that ends on a peak".** Yet his sharpest note was (12-06 06:12Z): "We have gone from just the end of the game feeling like a bit of clean up to most of the game having the same feeling clearing out area after area" (`Reports/kills-stick-2026-12-06/README.md`). The finale is about the run's end, so it does not answer this.

Some pausing is fair given the frame budget. But it should be one list of his asks, each with his quote and an end date, which he can strike lines from.

## 4. It depends on his holiday play

Nobody asks him to playtest, but the back half runs on his play:

- Week 3 is "Read his play", with predictions for his logs.
- Week 4 is "One retune pass from his holiday logs".
- Decision 2(b) is checked against "his 1-5 ratings". He has rated no planets; the key needs 20-30.
- Milestone test 2 needs his own 2-hour run.

Meanwhile the Sleeper, Grudge and Dozer fronts sit "on branches" in week 3. That is against "everything lands on", and it is work he cannot see. If he does not play Dec 22 to Jan 1, weeks 3 and 4 have no input and no visible output.

## 5. Bends not flagged

- **Simulation only** (12-04 19:02Z: "I am not asking for any hardcoded behaviors").
  - Hold planets "from Endless's rules" bring back waves on a 3:30 clock (decisions-game.md:103), in the same weeks that phase 4 retires the clocked attacks.
  - The finale's "boss-like entity" needs a simulation design or a stated bend.
- **Easing early Hard is filed as "decided small".** Hard's offset grows with step (+1 at step 2, was +2.5), and a landing clearing eases landings. Together they ease the pip he picks, while his planet 2 card is open. Tuning is Direction's, but difficulty's direction is what he rules on most (11-22 "Still too easy", 11-28 "kicked up another notch", 12-02).
- **Monday restarts mean about twenty handoffs.** On 11-20 he was upset twice that threads stopped mid-work ("look lane was dropped twice", memory).

## 6. Would he recognise his game?

Partly. The exit tests in weeks 1 and 4 are measurements: dated rows, tables, Experiments at 8, no card older than 72 h. Only "Trunk front landed" is something he would see.

The Look thread is named for the frame budget, with "cuts" as a job. Yet visuals are "an important factor" (11-17), in the order A to D:

- **B, the slime itself.** Its problems are diagnosed ("flat orange lake", flat hexagon crystals) but not scheduled.
- **C, planets.** Paused.
- **D, menus and shop.** Only the end-card bug.

Nothing touches guns or cards, which he wants as "one of the draws of the game" (11-15). Shipping each front's counter as a shop card would make every new slime a buying decision.

## 7. The diagnosis

**The count holds.** I re-derived it from the 124 logs:

- 18 runs;
- the furthest step reached: step 5 twice, step 3 twice, step 2 eight times, step 1 six times.

**The reading is too strong.** Run 1796270867 has 19 logs:

- On 12-03 between 04:20 and 04:32Z he made ten planet 2 tries of one to two minutes each.
- On 12-04 he made seven more, mostly A/B tests of his new rows.

Much of "never past step 5" is him testing each day's changes. That supports batching. It weakens "knife edge" as a reason to ease the game as a small decision.

**"Endless is the proven fun" rests on time, not his words.** On 12-06 he played 4,345 game seconds in about 53 real minutes, with fast-forward on for 3,597. On a fixed wave clock, that reads at least as well as waiting. His words on Endless are about tuning it and testing walls there. He did float "Maybe it becomes a planet later on" (12-01), so Hold planets are a fair bet, but the card should offer them as a hypothesis.

## 8. The cards

Five is his ceiling ("at most five a session", decisions.md:52). Week 1 adds an Experiments card and a six-card digest on top, and decisions 2-4 each bundle two or three choices. Of the five:

- **1:** restate his ruling.
- **2:** keep his pick, with a stop line.
- **3:** right, and his.
- **4:** right, but name 11-27, and split off "play.cmd doesn't pull mid-run", a bug fix.
- **5:** already answered.

## Ranked changes

1. **Stop acting before he answers.** Take the bot freeze out of week 1. "Keep at Hard" runs under his pick with a stop line (Dec 16, or no gain in hard3). Remove "Experiments to 8" and "formation pick closed" from decided small.
2. **Cut to three cards:**
   - run shape (Hold and the finale), with the simulation-only bend named;
   - weekly builds versus every merge, quoting his 11-27 "no freeze" and the 12-03/04 testing evidence;
   - his paused asks (change 3).

   Restate the thread model as his ruling. Use his 11-22 half-resolution pick as test 5's bar. Raise restating the Milestone 2 tests in week 4, with evidence.
3. **Add "Your asks this plan pauses".** Give each ask's quote, date and end date, with a keep option: plumbing, music and sound, planet variety, world content, contests, field notes, gun range, Endless, walls that cost steps. Run the plumbing maths beside phase 3. Credit "planets that remember you" to his 11-25 direction.
4. **Keep the Experiments rows he asked for.** Retire only rows the threads made, and drop "Raising MOST_OFF" from the stop list.
5. **Leave his asks in his hands.** "Start a thread", parallel threads and contests still get threads. Routing covers only unasked work. Drop the five-a-week cap; lanes ask in their own threads.
6. **Plan for no holiday play.** Fronts land on main as they pass. A weekly films page shows progress, and no exit test needs his logs or ratings.
7. **Add a "what you will see" line each week**, with one visible-in-play exit test.
8. **Give sound an owner:** "Look, sound and frame budget". Each front's tell gets a voice cue.
9. **Restore "a planet that ends on a peak"** to phase 4.
10. **Name one B item and one D item, and end the C pause on Dec 16.** Ship counters as shop cards.
11. **Put the step-2 Hard easing and the landing clearing on his card**, or name the bend on 12-02 in their what-is-new line.
12. **Drop Monday restarts.** Restart a thread when its context is spent, and start the successor at once.

**Verdict: ship with changes.** The direction is his. The process needs to give his decisions back to him.
