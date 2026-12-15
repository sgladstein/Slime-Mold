# Direction lane: handoff

The lane that keeps the project pointed at the milestone and is the one
queue to the owner. It owns `NOW.md`, `wiki/decisions*.md`, the content of
the game's "what is new" and "things to try" lists, the record of his play
sessions and the tuning numbers. The brief it was started from is at the
end.

## Backlog (Direction and run, from 2026-12-10), pull from the top

Brief: `/mnt/project-files/lane-briefs/2026-12-10/direction-and-run.md`
(and `00-all-lanes.md`); plan: `Reports/roadmap-2026-12-10/README.md`.
Thread: "Shape the run and set direction". Never renamed or resolved by itself.

1. ~~Record his three 12-10 21:32Z picks; NOW.md as a dated scorecard; CLAUDE.md lane table~~ (this PR).
2. ~~Rewrite `news/things-to-try.txt` (from 11-27) for the four rules he has not played: budding allowance (#1242), the Drifter's biting front (#1251), comeback waves, the Sprawler's strikes (#1267).~~ (12-10, with the end card's 1-5 rating as the fifth line.)
3. ~~Sweep the six stranded cards: withdraw retake pace (12-06) and planet 2 options A-D (12-03) with a note; formation rules and shield look (12-04) to Squad and arsenal; cliffs (12-05) and planet variety (12-03/04) to Look, sound and frames.~~ Done 12-10: the two overtaken threads asked to withdraw; Squad and Look re-asked theirs; the shield look was already answered (12-04 06:48Z).
4. ~~Start the difficulty ledger (one line per merged difficulty change: PR, step, bot numbers steps 1-3 before/after); CI check with Engine.~~ `news/difficulty-ledger.md` from 12-11; Engine builds the lint check and the `softlock-sweep.yml` steps 1-3 command named in its header.
5. Ask him after the first review: ease the landing and grow Hard's offset with the step (+1 at step 2 instead of +2.5)?
6. ~~Hold and finale design pages by Dec 23 (waves from the slime's own muster, never a clock: his 12-04 19:02Z ruling).~~ Doc 12-11 https://claude.ai/artifact/4R4G2zYwTqc5kG7iKMzib7, repo `Reports/hold-finale-design-2026-12-11/`; three cards open (where, how won, heart break), plus the landing/Hard card.
7. Holiday notes Dec 22 with films of every slime; weekly films page.
8. Standing: twice a week list cards older than 72 h; daily check the thread list for lanes resolved and commits from threads outside the five lanes; Experiments rows with his usage counts so he can strike any; keep the scorecard rows dated within a week.

Done 12-12: his card "Hard lands 0.75" (08:43Z, thread "Review farthest playtest's difficulty"): `pip_size` Hard 0.5 -> 0.75 with a Hard sweep leg (steps 3-7, pips hard, seeds 1-3) in the ledger row; his 06:38Z ruling (slime scales with his damage and shield, planet 1 never hunts pumps, death is normal) in decisions-game.md.

Done 12-11: ledger on main (#1285); planet 2's landing card reworded on Squad's numbers (fire alone lost 11 of 12).

Done 12-11 evening: landing sizes, Sporer 0.75 and Grudge 0.5 (`tier_size`), on Slime fights' census (lab #1328); Scott's Hard planet 5 Swarmer (136,876 landed, 53% starved by 1:30) still to explain: a Hard pick's bigger map and curve, not the species.

Gaps found: his "Keep at Hard" pick (12-10 03:57Z, bot thread) is not yet in `wiki/decisions-game.md`.

## State (2026-11-28 03:30Z), read this first

- **New account, new threads** (Scott 11-28 03:14Z, "Go with your recommendation"): five lane threads, Lab paused, no difficulty freeze. NOW.md already had the hold dropped (a14463c); this pass only marks #848 merged.
- **Jobs sent 03:20Z**, from the plan's steps: Engine (handoff rewrite; run bot picks by pip, turret designs, no heart siege, builder arm; 1070 retime and star-map save check; PC league PAUSE now, rebuild on main later; handoff lint; D8 list). Squad (handoff; turret-design logic for the bot with Engine; energy sink proposal with figures, prices are Direction's). Enemy (Grudge readout redo, rescue node at step 3, hunt rerun under an hour, retune with Direction per run log). Look (handoff; star map and slime colours against art direction; rescue badge; then A to D).
- **Added scope:** record every ask Scott makes in any thread in `wiki/decisions-game.md` and here.
- **His rulings 03:27Z and 03:31Z:** lanes ask him after their first review when a task is unclear or forks (CLAUDE.md, #888). The game being too easy is the core problem, so a stronger slime and better turrets come first. The plan's step 6 (energy sink) is dropped, and economy costs follow his playtests. Enemy is reordered so the hunt rerun goes first. Squad is on turret designs in the bot (#887), then better turrets.
- **D8 closed** (his card 05:38Z, "Keep it, no new twins"): the CPU engine stays through Milestone 2; removal revisited after it.
- **Told Engine (05:20Z):** a nightly stall becomes a named WALL line in the summary, not a failure; soft locks still fail. Hard walls step 2 for the bot's plan on 3 of 3 seeds, which is a finding for the curve page. The push dial is on (#889).
- **Open with him:** the shop DPS mock-up (other thread, 11-28 03:13Z); Squad's turret card; the auto-delete-branches switch.
- **Curve page done** (#926, `Reports/curve-2026-11-28/`): test 3 is not met. The bot walls on steps 7, 8, 11 and 12 and on Hard. Engine is on the Sporer.
- **For the next balance pass** (independent review, 11-28 16:16Z, [doc](https://claude.ai/artifact/PiJCGAp3ddPS21aymPdH55); nothing changed yet, and it gets reviewed before any tuning):
  - A fully hardened planet 1 wall holds about a quarter of what a fully Thickened one did, for the same 20 food a cell.
  - Healing is a fixed amount a second, so at 70 hp a full heal is about 30% quicker and cheaper.
  - Each Bombard cluster shell carries the loadout's cards, so a 6-shell Bombard lands 6 payloads a volley. That's a strong combination to watch, per his Noita-style rule.
- **Next:** his next run log gets one retune pass with Enemy and the points above. Rerun the curve page once the bot passes the Sporer.

## State (2026-11-27 23:55Z), read this first

- **Gap:** this project's threads were out of usage 11-25 01:00Z to 11-27 23:00Z. Meanwhile Scott's other project built the star map (#860), hearts as a crystal mini-boss (#858), slime levels and toughness (#862 #864 #865), the early lift (#868), Hard +2.5 (#870), harder from step 2 (#873), turrets on loadout guns and bought like guns (#871 #875 #876) and the HUD slime bar (#872), all on his chat rulings, recorded in `wiki/decisions-game.md`. Review [doc](https://claude.ai/artifact/6dmCXQ5GC3H1w8LN4ZWGrE), plan [doc](https://claude.ai/artifact/57RBPNiFdCkUk4DZwN28nG) (his card 23:55Z: five lanes, Lab paused, no freeze; in the repo as `Reports/plan-2026-11-27/`, #882). He paused all work at 23:02Z and moved it to a new account (23:36Z); see `handoff/account-move-2026-11-27.md`.
- **NOW.md re-anchored** to twelve steps (#881): tests 1, 3, 4, 5 reworded; lane table from the plan; a difficulty hold (since dropped by his card); the rescue planet as a star-map node.
- **Told Enemy (23:45Z):** dropping P5 spore 0.05 and P4 heart 900 is right; #848 and the Grudge readout stand; the rescue planet is a node at the Trunk's step, heart rule dropped. The difficulty hold I gave with it was overruled by his card at 23:55Z ("Five lanes, no freeze"): lanes keep raising difficulty on his notes, one retune pass a run log.
- **D7 is moot as a rush brake:** a heart snipe no longer wins a planet.
- **Next (on the new account):** send each lane its first job (NOW.md's table) and ask each to rewrite its handoff from its own commits since 11-24. After his next run's log, the one retune. Then D8.

## State (2026-11-24 20:10Z), read this first

- **Milestone 2 tests:** 4 (save and resume) and 5 (60 fps at his 4K on the 1070, P8 p95 16.4 with #820) pass. Test 3 (curve): fourth pass won 21 of 24 on his maps, P7 on all three; the fifth pass (main and builder arms, 96 games, plus P8 size 1.4) runs on the PC once #836 lands, then Direction builds the curve page. Test 1 rides on it. Test 2 (two hours) waits on his run-length card. Test 6 holds (one experiment off, Crystals refill).
- **His answers today:** D7 "Tougher heart by planet" (card 14:52Z; Enemy's #836: a snipe needs 16 on P2, 32 from P3, P4's heart 15 blows a member). Card look **B, fused shots** (15:51Z "B is best"; Squad builds it, D's hover trace waits, no Noita wrap). Both in `wiki/decisions-game.md`.
- **Still open with him:** the run length card (both roads, 12 planets at 1.3x recommended). D8 (CPU engine), not yet asked. The auto-delete-branches switch.
- **Planet 5:** Enemy retunes it (Sporer's burst first) only if both fifth-pass arms win 2 of 6 or fewer.
- **Built today on main or queued:** planet twists Wind and Cold snap (#830, about one planet in three from 2), first-sight hints (#828), hurt colours on soldier bars (#831), Past runs page (#817), faster between-planet flow (#812), words pass (#825; what-is-new history reworded, `speck` added to words.txt), dead shop cards fixed (#806), Sprayer and Hunter, bot dials for turret bodies, the bot's storm (0.5 size, clock 8:00) and crystal pick fixes.
- **Lab:** wanderer feeding is a dead end (drain beats bait); lap two has sizes (0.7 of the rule), rigs, smoke checks and the `strikers_settle` patch for Enemy, ready if he picks 12 or 16 planets. Night twist kept on its branch. Rescue planet (#833) approved as an occasional goal from planet 3 with the heart win dropped there; the Lab now stretches it to 4 to 8 minutes on planets 3 to 5 before anyone builds it.
- **Lane jobs:** NOW.md's table. Every lane has a next job; check list_threads for idle ones.
- **Gotcha:** never reset this branch while one of its PRs is still queued (11-24: #823's head was overwritten and had to be rebuilt).

## State (2026-11-24 04:35Z), read this first

- **Milestone 2 front page is on main** (#742): six tests in `NOW.md`. The origin is on main (#699), the siege bot #707 is queued, and the pause menu's "Quit mid-planet" line is merged (#748).
- **Decided today:**
  - The game is called **Plasmodia** (03:47Z). The HUD thread has it for the title art, and the binaries keep their names. The words the player reads are in `news/words.txt`.
  - Save and resume: C now (#748), then A, a true snapshot, after the siege curve. B, replay, is dropped because it drifts.
  - Planet 3 fire: Squad builds A, the trodden firebreak (a GPU-only IGNITE "clear" mode). Enemy is told and will review it.
  - P4 to P8 origin sizes: Enemy runs P4 in the cloud and P5 to P8 on his PC, or on Arms if the PC is unreachable. The target is a siege win under 12 minutes, each planet costing more than the one before.
- **Open with him:** a card on the heart snipe (D7, balance review finding 1), recommending a tougher heart by planet. The balance review is [doc](https://claude.ai/artifact/NpSbWkL8M5AAedn38pC49R) and #743.
- **Planned after his next planets 2 to 4:** if he loses 0 to 3 soldiers a planet, RAID_ARMOUR goes up one step a planet and STRIKER_ARMY is full at 40 (balance review finding 3).
- **Still to ask:** D8, the CPU engine, with the middle path recommended. Then the two roads to a two-hour run, once Enemy's curve refactor lands.

## State (2026-11-18)

- **Done:** `NOW.md` and the lane rules in `CLAUDE.md` (#447); the 11-17
  decisions in both decisions pages, D8 included; the plan copied to
  `Reports/continuation-plan-2026-11-17.md`; the pending picks sorted
  (below); the lab's steering report carried to main (#450); the old front
  pages moved to `Reports/handoff-2026-11-17.md` and
  `Reports/roadmap-2026-11-17.md` with stubs left at the root;
  `news/things-to-try.txt` taken over.
- **The Lure is in the game** (his card, 11-18 03:03Z: "Lure now, in the
  three planets"; row in `wiki/decisions-game.md`): Enemy's field (#457),
  Look's rings (#458), Squad's building (#461, #464). This lane's numbers:
  pull 10; on the Build page from planet 1 with nothing to unlock (a shop
  unlock would have kept it off planet 1, where the rush is tested;
  `run_lock` never locks it); 300 food and 150 health; Tinder 100 and the
  shop's sure Torch at most 100 (before planet 2 a run has 200 to 300
  points, and Tinder without a fire is a wasted buy). It has its line in
  `news/things-to-try.txt`, second after the rush. Retune after he plays.
  Nothing is open with the owner now.
- **From the lab's part two** (11-18, `Reports/lab-steering-2026-11-17/`):
  no bullet steering card. A tuning lead for the pull: a strong lure that
  drags a colony off its crystal shrinks it without kills (10,386 alive
  against 11,460 by 2:00, 1,565 killed against 10,533), so a high pull is
  a second way to win a crystal, not only a kill zone. Keep the game's
  pull at 10 until he has played it.
- **The dart waits** (the lab's part three, 11-18): a lure fired where the
  squad aims, at pull 10, takes a crystal off a colony in 30 to 45 s and
  leaves the planet's slime 22% smaller by 2:00, for fewer kills (about
  3,500 against 8,612) and less food. The lab says build it as the Lure's
  second form. Not placed: it is more than his card covered and it changes
  how a crystal is won, so it waits until he has played the Lure building.
  Then put it to him once, with the clips, or give it to Squad if his play
  notes ask for it. Its price and cooldown are this lane's.
- **Held for D7:** Enemy's idea that the Drifter also smells crystals being
  drained by hand. It is a rush brake, so it is not built, not even behind a
  switch. Enemy's job 2 page (11-18, run seed 1, one clip a planet) shows
  the gap it would fill: by minute 2 planet 2 hunts the squad and planet 3
  walls its crystals, but planet 1 eats two pumps by 1:15 and leaves a hand
  that builds none alone (50 soldiers, health 93). So exit test 4 fails on
  planet 1 for the rusher only, and that is D7: put it to him with his play,
  not before. Enemy's planet 1 finding is beside the rush on the list of things
  to try: a hand building pumps is raided at 0:59 and both pumps are worn
  down by 1:30, while the hand-draining rush has 42 soldiers at health 90
  at 2:00. `crystal_regrow` stays off for the same reason.
- **Also held for D7:** the harvest reach. 40 soldiers draining one crystal
  stand in an overlapping pile, because only soldiers within the rim plus
  2 cells harvest (Squad, 11-18); tidy rings need a longer reach, which is
  the rush economy.
- **The switch list** has two rows since #460 (the set slime's look
  deleted, amber stays): `crystal_regrow` (D7's) and `feel` (shake and
  hit-stop, his to judge in play). Lines in `news/whats-new.txt` should not
  name a row count, which goes stale (fixed 11-18 after Look's #471 showed
  the file in the game).
- **The run bot's first cut** (#463, Engine and tools, 11-18; run seed 1,
  a measurement, nothing changed for it): planet 1 is won at 2:48 with 2
  stars by the rush (drain the biggest crystal to 50 soldiers, walk into
  the home crystal: 9,300 walkers to 110 in 28 s), far under exit test 1's
  8 to 12 minutes; planet 2 is lost at the 15:00 clock with or without
  Tinder (the Sprawler's threads eat the 9-soldier landing squad before it
  drains). Planet 1's time is the rush, which is D7's and his. Planet 2 is
  this lane's tuning once the bot plays it on seeds 1 to 3 (the Run bot
  workflow's summary): if a played planet 2 is still lost, the landing
  squad or the Sprawler's size is the number to move. Then post the curve.
- **His play notes, 11-18 15:56Z** (sorted the same hour; record in
  `wiki/decisions-game.md`): Enemy has raids rare early and ramping later
  (targets in NOW.md), no mini-bosses on planet 1, and slime that leaves
  its body moving as one; Engine and tools ends the run when the last
  soldier dies; the Lab has the brief on the slime as one body (a day,
  then a page and a recommendation). Direction's own: `WIN_SHARE` 0, a
  planet won when its last walker dies. Watch the run bot's daily run for
  a tail on planet 3, where the Trunk's walls are set walkers that count.
  When Enemy's raid ramp lands, rewrite things-to-try line 1 (it says the
  pumps are raided about a minute in).
  The Lab's answer on one body (`Reports/lab-body-2026-11-18/`): a tether
  for marchers (no step into a cell touching fewer than 2 others) cut loose
  walkers in raid 1 from 365 to 114 at 1:03 and in a calm breakaway from
  407 to 192, at a cost in kills (799 against 1,212 by 1:16) that the
  raid's size should win back; placed with Enemy for the walk pass, 11-18.
  Part two (tether 3, 4, edge contact): every tether of 2 or more keeps a
  raid at home (raid kills 0:59 to 1:16: 379 untethered, 41 at tether 2,
  20 to 34 tighter), so the tether is for roaming and breakaway walkers
  and a raid leaves as one held body (Enemy's march). He liked the tight
  look (16:51Z, "i like it").
- **Planet 2's slime at 0.6 of its size** (11-18, this lane's tuning;
  `run::tier_size`). Enemy's look (`Reports/planet2-sprawler-2026-11-18/`)
  found the planet, not the bot: on run seeds 1, 3 and 4 a slime of 23,000
  to 25,000 walkers holds every big crystal and the bot has 3 to 9 soldiers
  at 2:30; at 0.6 it has 18 to 24 on all three, at 0.8 only one seed
  holds. 0.6 is the size measured to build on every seed; it puts planet
  2 at about planet 1's count on a bigger map, so the Sprawler's threads
  and fire shyness are what make it harder. Next: the run bot's daily run
  on seeds 1 to 3 says whether planet 2 is now won; retune from that and
  from his play (0.7 if it is too easy).
- **Old branches** (Engine and tools' Branches workflow, 11-18): 91 merged
  branches deleted, 56 unmerged listed in the run's summary
  (actions run 44317767827), most of them one-commit runner and census
  branches of 11-10 to 11-12. Live: the Lab's `claude/project-thread-4tc75h`.
  Deleting unmerged work cannot be undone, so it is his call: ask once,
  with a list and a recommendation, when there is another question for him.
- **The origin's design** (Enemy's job 3, #480,
  `Reports/origin-design-2026-11-18/README.md`): a sitting lump of the
  slime's own walkers on its home crystal; killing it wins the planet and
  the rest dies back over five seconds. It is Milestone 2's and holds three
  questions for him with Enemy's recommendations (die-back or instant end;
  call home when struck; the 1% rule kept as a second win). Not asked yet:
  the win rule is his to settle in play. Ask once, with the dart and the
  wet-planet trait, after his next play; Enemy builds nothing of it until
  then.
- **11-19, settled this lane:** Gas sold from planet 2 (uncommon) and Mist
  from planet 4 (rare), with Plain and Blast the only shells before
  planet 2 (#506). Gas and Blast bite the squad, by the gentler rule
  (#513, Squad and arsenal): fire on its own holds a payload that would
  reach a soldier; aimed volleys and drifting clouds keep the danger.
  **Watch:** on planet 3 carrying Gas or Blast still costs a third to a
  half of the squad by 120 s (Squad's check, greedy hand). Judge it from
  his next play and the run bot, not on a guess. A dozing soldier has no
  look yet; asked of Look and interface.
- **Needle Blast, one burst per bullet** (his card, 11-20 01:23Z): the gun
  lab (#527) and the strategy bots (#529) found Needle Blast, common, the
  base of every top deck. A needle now lets its payload out at its first
  slime hit and flies on plain (`shots.rs`, Squad's file, built here).
  **Next:** the bots re-check planet 3 (seek+wide+blast.needle won 9 of 9
  maps before; no cards 5 of 9). Once #527 is on main, add a line on it to
  `wiki/world/gun-cards.md`.
- **Roadmap check, 11-20 05:40Z** (his ask, 01:24Z): 89 PRs since 11-18,
  nearly all in the milestone. Test 1 is behind: the run bot stalls on
  planet 2, and the strategy bots win planet 3 only when started there, in
  4 to 5 minutes. Tests 2, 4 and 5 are built and his to judge. On test 3,
  the bots' mixed search learned to rush planets 1 and 2. On test 6, `feel`
  (D6, his) and `crystal_regrow` (Enemy, since 11-11) are still off. Small
  drift: Look C (rock) began before A and B were done. Next: one bot
  through 1 to 3 (Engine and tools with the strategy bots), planet 3's
  length after #532, and the two switches.
- **The balance review** (11-20, #539, doc
  https://claude.ai/artifact/EbhGU5rMAt7XC8P5zocjYc), taken by this lane:
  exit test 1 now reads about 30 minutes for planets 1 to 3 (his clean runs
  took 18:27 and 21:18), with "held on" counted apart from a win; slime sizes
  are not retuned for short planets; Needle Blast gets no further change
  (1 run in 213 meets the best deck by planet 3). The strategy thread gets
  a planet 2 job on today's game, with slug bullets in its split test,
  before anyone touches the Sprawler. **His answers, 11-20 14:10Z**
  (rows in `wiki/decisions-game.md`): no countdown clock, but a count-up
  clock with stars for being under a time. On the snowball, no slime that
  grows with the army; the real problem is that a big squad can't be
  touched. He suggests stronger mini-bosses late in a planet and condensed,
  tougher slime. Both went to the balance thread, which owns the ideas (his
  word). Crystal pay stays with the shop-money thread, where he is
  answering.
- **Mini-boss errands** (11-20, #547's question): leeches and sappers
  never reached their pump or wall in 5:00. The nearest target was 150 to
  250 units off, at 1 to 4 units a second, on a 90 s trip. Direction's call:
  a nearer target, with the trip unchanged. A first rule, drawing a leech
  or sapper only with its target within reach, drew none on his maps: every
  crowded knot was 190 to 250 units from a pump or wall. So, on the
  thread's proposal, a drawn leech or sapper forms at the crowded knot
  nearest its target. It keeps all four kinds, as he asked, and the 90 s
  trip.
- **Condensed strikers + late lunge** (his card, 11-20 15:10Z, row in
  `wiki/decisions-game.md`): the slime thread builds the strikers, the
  balance thread the late lunge. This lane only records it.
- **Heavier shots past the strike cap** (#557, merged 11-20): the squad
  you lead was already at `squad::R_MAX` (7), so the card did nothing for
  it. Past the cap it now fires faster by (wanted / cap) squared, about
  1.4 times a level. Raising the cap was rejected: the GPU clears a
  15 x 15 box a shot.
- **The Pull card's units were checked** (coordinator's question, 11-20):
  no fix is needed. `walker_step` is in fine cells, as is the room, and the
  mortar (`bosses.rs`) uses the same formula.
- **Heavier shots measured** (bot job 14-a, 192 games): with a Blast deck
  it is about equal to Armour (18 and 19 wins of 24; Faster trigger 13,
  none 9), so no retune. Four levels cost 1,200 points, not 480.
- **Own fire** (#564, bot jobs 14 and 14-b): `fire_hurt` 25 to 10, and the
  planet 2 card warns of it. Job 14-0-a (321 games, 11-20 21:22Z) scored
  10 and 5. At 10, Tinder and a Torch are still a cost on planet 2 (rush
  11 / 3 of 11 wins, no fire against Torch; +200 points changes nothing,
  so it is the fire), never too strong. At 5 they become a real choice
  (rush 11 / 7, lure 5 / 7). On planet 3 the Needle Blast deck's own
  fires kill 1,033 soldiers at 25, 856 at 10 and 342 at 5, with 8, 9 and 9
  wins of 9. **Kept at 10**: it keeps blast fire dangerous (the Noita
  rule), and the bot never aims fire away from its squad, so a careful
  player does better than these rows. If his play finds the Torch still
  a trap, 5 is measured and ready, or give the Torch more upside rather
  than a lower price.
- **Base pay with the starfall** (#573 built it, Scott's 19:06Z pick):
  `reward` 175 + 25 a planet plus 50 a star (was 150 + 50 a planet), so
  planet 1 keeps 200 and depth growth comes from drops. Retune once a bot
  or his play shows how much ore a player takes.
- **Starfall by half the par** (11-20, the bug check's finding): falls
  were drawn across 0:50 to 10:00 while his planet 1 took a median 4:05,
  so a short planet saw one of its three or four. Now the window ends by
  half the planet's par if sooner (`StarRules::par_share` 0.5,
  `set=star_par`): 4:00 on planet 1, 5:00 on planets 2 and 3. Ore paid is
  higher as a result (about 4 falls seen, not 1 or 2); retune `worth` once
  his play or a drop-taking bot shows what is taken.
- **11-21, Milestone 1 checks** (all docs in NOW.md): test 1's bot half
  passes (job 00-c: the run bot wins 10 of 11 whole runs on his maps, no
  soft lock, a won run 13 to 15 min; the rush plan does as well, which is
  D7's question, his). Test 4's three sentences and clips are in
  (`Reports/planet-things-2026-11-21/`). Look's test 2 pass is closed
  (#670, #671, #675, #676, #678, #679; Look C #680). Rulings recorded:
  fruiting to planet 2 (#644), crystals never run out (06:30), raid gap
  floor 45 s (#652). Slime size following food is built (`crystal_keep`
  and the ceiling, `handoff/enemy.md`); planets 4 and 5
  (rush 5 and 3 of 9) wait on the heart/strikers arms job on a build with
  #681 before any row moves. Losses in the smoke table doubled between
  the first and second day's main (59 to 115 on 9 planets, Enemy's #670
  to #681); planets are still won.
- **11-24 03:09Z, Milestone 1 done** (his words in the slime thread).
  NOW.md rewritten for Milestone 2 with six exit tests (origin wins every
  planet, a run length he picks, the eight-planet curve, save and resume,
  60 fps at his 4K screen on the 1070, everything on). Asked him the run
  length on a card (today about 75 min); he answered 03:14Z: at least
  two hours, longer planets or twice as many, not decided exactly. Next:
  cost both roads with Enemy and Engine. D8, the CPU engine, is asked
  next, once Engine lists what stands on that engine. Things to try
  now lead with the origin.
- **11-22 morning (Chicago night)**: he won all eight planets ("Still
  too easy"); #721 raised planets 2 to 8 partway (row in
  `wiki/decisions-game.md`). Next: Engine's run bot on his 11 maps and the
  bot thread's league on planets 1 to 5 on that build; if his next log
  overshoots, lower the soldier price climb and the striker scaling
  first. The origin (#699 draft, Engine's #707 siege) is ready for when
  he calls Milestone 1 done: sizes 700, 500, 1,000; the siege wins
  planets 1 to 3 on seeds 1 to 3 under 10 min; a 44-soldier rush still
  wins planet 1 at 1:34 (D7, his). #714 (seed 8 drain) closed: #708
  fixed seed 8. Ore and core worth stay (drops pay about 5x chance for
  half a minute a planet, job 14-0-f).
- **11-22 night, Direction's calls** (all routed by thread):
  difficulty between his two nights: #690 plus a 1.5x held-crystal ceiling,
  now a row per planet (`run::CEILING_GROW`, #709); if his next planet 1
  log still reads easy, `CEILING_GROW[0] = 2` (`wiki/model/growth.md`).
  Run bot at 1.5x: 10 of 11 on his maps, seed 8 planet 1 stalls (harvest
  stops, 136 banked); #700 gates stalls over 60 s and fixes the film bot.
  Gun cards (#701, #705): every planet 1 shop card shows; Seek flies half
  again past its aim, Smother is held to planet 2 and calms a strike-sized
  disc. Free fire, Guard and Clear read 12 cells first (#708): off-screen
  shots at zoom 12 fall from about 70% to under 10%, planet 1 gets easier
  (36 alive against 22 in the gun lab). The origin (#699, draft, lands
  after Milestone 1): planet 1 size 1,200, planet 2 700; an early rush
  with 9 or 16 soldiers is wiped, 44 or more win fast (D7, his); it
  refills only after 4 s unhurt; Engine builds the siege's origin target
  on a branch off it. Sprawler threads through the body: trial of a
  thinner mesh at today's total walkers (Enemy), else the Lab after
  Milestone 1. Look B body texture alone failed (dead-ends).
- **Clocks held (11-22 03:30Z, Direction)**: Engine's pace table (#686
  adds a "pace by planet" job to the run bot; `scripts/play_log_summary.py
  --since 2026-11-20` reads his logs after `git fetch origin play-logs`).
  The bot wins each planet in 4 to 6 min (P3 seed 3 9:20), none held on.
  Scott on builds 2487 to 2978: P1 won 10:11 and 11:11, lost 7:17 and
  16:34, quit twice; P2 won once at 20:56, lost twice. His planet 1 sits
  in the 8 to 12 min band and his three planets come to about 30 min, so
  no clock or par moves: the bot is quicker than him, which is not a
  clock fault. Watch his planet 2 (one win at 21 min) and his loss rate
  (half of recent P1 and P2) in the next logs, several of which predate
  the 11-21 pacing; review before any planet retune (his 11-18 rule).
- **Planets 4 and 5 arms (11-22 04:13Z, Engine's #688 tool)**: one
  seed each, 12 game min cap. P4 seed 1: as is won 5:01, 0 lost; heart off
  4:50; strikers off 4:07 with 16 lost (the heart bit them). P5 seed 1
  (peak 137,640): no arm finished; slime left 23k to 35k at 12:00, the
  arms identical to about 9:30. Direction: no FIRST_PLANET row moves;
  planet 5's size waits for Milestone 2's eight-planet curve. P5 is slow
  on cloud runners (12 game min = 19 to 24 real min).
- **The origin (11-22 04:15Z)**: Enemy's design
  (`Reports/origin-design-2026-11-22/`, #690). Direction settled its
  three questions: a die-back of about 10 s, draining its crystal stops
  its regrowth, the last walker still wins as a fallback. Card to Scott:
  build now on a branch, land when he calls Milestone 1 done
  (recommended), or land on, or wait. Enemy builds on a branch meanwhile.
- **Planet 1 regression and the pacing** (11-20 night): the bot lost
  maps 1 and 2 of CI's run seeds that the 17:00Z build won. The bot thread
  bisected it to #566 (strikers retune); #598's rate cap alone won back map
  1, not map 2. Scott then ruled (23:32, "We don't need all these
  mini-bosses, strikers, etc. in planet one") and #606 gates each threat by
  planet (`FIRST_PLANET` in `run.rs`): strikers from 2, waves and the late
  lunge from 3, the heart from 4; it wins seeds 1 and 2 back. Seed 3 is a
  bot harvest stall (the bot thread's `broke` dial, in hand).
- **Own fire: no automatic step-out** (Direction, 11-21 00:45Z, to the
  pathfinding thread): on planet 3, 92% of the bot's deaths are its own
  Needle Blast fire, but burning yourself is the deck's price (Noita rule;
  11-13 16:15 ruling), and the bot's step-out dial cost wins. Revisit only
  if his play says it feels wrong; the step-out is built and is the first
  thing to try.
- **The bug check's balance items** (11-20): the heart's 68 soldiers in
  8 s goes to the balance thread (bar: about 20 in its first 10 s; it now
  starts on planet 4); striker regrowth was the mass condense, covered by
  #598; raid cores count only kills in the raid's own fight (#610).
- **Late bosses against a big army** (#587's options, 11-20 21:35Z,
  Direction's pick, not raised to the owner: it is how to build his
  "stronger mini-bosses near the end"): A, the Mortar weighted up late and
  allowed late from planet 2 (the big armies are on planet 2), and B, a
  big army's late bosses run errands round it instead of charging its
  front. Not C, D or E. Measure: boss kills in a game's last quarter
  against 30 or more soldiers, paired by map; small squads no worse.
- **The Trunk's veins are parked until Milestone 2** (11-19): the Lab's
  prototype (#515) and Look's three checks found nothing to draw, because
  the body is packed. The idea worth keeping is food flowing along the
  trail's ridges.
- **Next:** check each lane's lines in `news/whats-new.txt` as they land
  and keep `news/things-to-try.txt` to five (refreshed 11-18 for Provoke
  and Still, the Trunk's walls and the flinch look). When the owner plays,
  sort the log (the `play-logs` branch, since #452) and his notes within
  the hour. When the run bot exists, the curve for planets 1 to 3.
- **The play record** exists since #452: a log a round with the build
  number and F9 notes, pushed by `play.cmd` to the `play-logs` branch. No
  session of his is on it yet; his notes so far are the dated rows of
  `wiki/decisions-game.md`.

## The pending picks, sorted (2026-11-17)

Everything that was listed as waiting on the owner on 11-17 (HANDOFF,
*Loose ends at the move*; ROADMAP, *Switches that are off* and *Playtest
pack 11-17*), with who settles it now under his card "Threads decide small,
ask big". None of these is asked of him; he vetoes in play.

| Was waiting on him | Now | Who |
|---|---|---|
| Far smell (`far_smell`) and charges round walls (`unit_paths`); `play-new-slime.cmd` | On by default on the run's planets; delete the second script | Enemy |
| Setting, block or trap (`set_block`, `set_hold`), crust and its pull, fed slime fireproof (`fire_fed`): four blind films | Pick one configuration and give it to one deeper tier as its trait; the films exist if wanted | Enemy |
| The set slime's look (`setlook`: glaze or amber) | Decide | Look and interface |
| Haze strength | Settled by Look and interface, 11-17: there is no haze any more. The lime wash was the engine's alarm paint; the alarm now shows only on slime, as a warm orange flush in the slime's own colour, and bare ground shows nothing | closed when its PR merges |
| Flinch strength | Set it | Enemy |
| Mini-boss colour (Violet, Ember, Ink) | Decide | Look and interface |
| Fen moat or rock rims | Delete the moat: he saw no difference | Look and interface |
| Heave and Corral as one card | Decide; the plan would merge them | Squad and arsenal |
| The Mind bullets quiz, the crust "name the ground" quiz | Drop both: play shows whether they read | Squad and arsenal; Enemy |
| The door-grate bullets question | Answered 11-17 03:08Z: bullets do not pass doors | closed |
| Camera shake and hit-stop (D6) | One Experiments toggle; second on the list of things to try | Squad and arsenal, with Look and interface |
| Last stand | One deep tier's trait, or delete | Enemy |
| Lossy flow, lone step | Delete, each with its `Reports/dead-ends.md` line | Enemy |
| Reserve recruit (`Rules::reserve`) | Kept: it has no `set=` name and the run never uses it; it is the frozen campaign's mission rule (his 11-12 04:44Z no-soft-lock pick), so it is not a switch (Enemy, 11-17) | closed |
| Crystals that refill | Stays off: it belongs to his D7 answer | Direction holds it |
| Specks amount, mortar strength, the size of what each planet does to you | Tuning notes from his next play | Direction |
| Run pacing, shop prices, the breather planet | His next play and the bot's curve | Direction |
| Sound levels, plants | His next play | Direction notes it; no lane job until he says |
| The next turret body, one deck per body | Parked with the turret work | parked |
| GTX 1070 timings (homing, Mind bullets, Grudge memory, plants, mini-boss lumps, crust and setting) | One batch before the Milestone 1 check | Engine and tools |
| Dish-era decisions 2 to 8 | Closed 11-17 as not needed while paused | closed |

What still waits on him is in `NOW.md`, *What waits on the owner*.

## The brief (planning thread, 2026-11-17)

Model and effort: Fable, high. Read `00-all-lanes.md` in this folder first.

### Your job

Keep the project pointed at Milestone 1 and keep Scott's attention cheap.
You own `NOW.md`, the content of the game's "what is new" and "things to
try" lists, the record of Scott's play sessions, `wiki/decisions*.md`, and
the tuning numbers (prices, clocks, rewards, slime sizes). You are the one
queue to Scott: other lanes send you questions, and you ask him at most
once a session, each question with a recommendation. He answers numbered
lists and decision cards quickly.

### First jobs, in order

1. **One docs pull request that resets the front door.**
   - `NOW.md`, at most 100 lines: the milestone and its six exit tests,
     each lane's top three jobs, and the queue of what waits on Scott.
   - `CLAUDE.md`: point threads at `NOW.md` instead of `HANDOFF.md` and
     `ROADMAP.md`, and carry the lane rules from `00-all-lanes.md` (lanes
     and owned files, nobody asks for a playtest, everything lands on,
     lighter records). Keep Scott's rulings that the plan keeps: fun over
     fidelity, the picture is the simulation, build first and balance
     later, brainstorms start from the model.
   - `wiki/decisions.md` and `wiki/decisions-game.md`: record the 11-17
     decisions below with their quotes and times.
   - `HANDOFF.md` and `ROADMAP.md` move under `Reports/` as history once
     Engine and tools has changed the wiki lint that requires links from
     `HANDOFF.md`. Agree the order with that lane through the coordinator.
2. **Sort every pending pick** as in the plan's table "What I would let
   the lanes settle", and tell each lane what it now decides. Close the
   dish-era decisions 2 to 8 on HANDOFF as "not needed while paused"
   (Scott, 19:07Z, "5)Yes").
3. **Write the first "things to try" list**, at most five items, most
   important first. First item: the rush on planet 1 on the new build
   (D7). Second: camera shake and hit-stop (D6) as an Experiments toggle.
4. **When Scott plays**, sort the play log and his notes within the hour
   into lane jobs, tuning changes or "not now", mark what he tried as
   tried, and update both lists.
5. **When the run bot exists** (Engine and tools), have it play planets 1
   to 3 on paired seeds and post the curve: time to win, soldiers, income
   and losses by planet.

### Decisions of 2026-11-17 to record (Scott's words, UTC)

- 17:12-17:13, four cards: "About 5 standing lanes"; "Threads decide
  small, ask big"; "A game I love to play; release maybe"; "Slice first,
  plus one lab thread".
- 17:25: "I have playtested many times. the threads don't always know that
  and I often cannot playtest when a specific thread asks. But the game is
  not unplayed." On features landing switched off: "this is a problem.
  There is a lot of work going on in parallel and when I have time to
  playtest, I don't know what is on/off and what needs to be tested." And:
  "I didn't see any specific directions about improving the visuals, but
  that is an important factor".
- 17:39: "For the visuals, I am happy to start with your recommendations,
  but we should explore all your suggestions, priority in the order that
  you listed A->B->C->D" (A the fight round the squad, B the slime itself,
  C planets and terrain, D menus, shop and screens).
- 17:39, on `play.cmd` sending play logs to the public repository: "yes
  play logs is a great idea".
- 19:07, to ten numbered questions: go on the plan ("1) Yes"); Windows
  only for now, D9 ("3) Yes"); his own mould stays parked, D12 ("4)
  Sure"); close the dish-era decisions ("5)Yes"); never assign him to a
  pull request or request his review ("6)Yes"); delete old merged
  branches and delete branches on merge ("7)Yes"); films and stills on an
  archive branch ("8) Yes"); models as quoted in `00-all-lanes.md`. On
  D8 he asked "is there any reason to even have the CPU twin?" and at
  19:21 chose on a card "GPU only for new rules, keep old CPU": new slime
  rules on the GPU engine only, today's CPU engine unchanged, its removal
  decided at Milestone 2. Record that and close D8. The lab's first prototype
  (steering) had no answer and goes ahead on the plan's recommendation.

### Not yours

Building features. If a lane is blocked on another lane, you unblock it by
deciding or by asking Scott once; you do not write the code.
