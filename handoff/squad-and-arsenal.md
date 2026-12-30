# Squad and arsenal lane

Standing lane since 2026-12-10 (Scott's roadmap card "Yes, five lanes as
written", 21:32Z; brief `/mnt/project-files/lane-briefs/2026-12-10/squad-and-arsenal.md`,
plan `Reports/roadmap-2026-12-10/README.md`). Thread: "Grow the squad and
arsenal". Model Opus 5.5. The lane never renames or resolves itself; when
its context is spent it writes this file and asks the coordinator for a
successor.

**Goal by early January:** every slime's front has a counter he can buy
and choose, and the base half (walls, turrets) has a job in the run.

**Owns:** `larder_world/{squads,steer,paths,funnel,cover,cmd,shots,buildings,doors,raising}.rs`,
`rounds.rs`, `guns.rs`, `bullets.rs`, `kit.rs`, the window's `input.rs`
and `squadmode.rs`, the gun sound, the Endless files (`endless*.rs`).

Rules: guns never recharge; shots stop at the first slime; bullets do not
pass door grates. A counter's PR that changes difficulty carries the bot's
numbers on steps 1-3 (before and after, same seeds) and a line in
Direction's difficulty ledger (his card 3, 12-10).

## Backlog (pull from the top)

0. **Done 12-15: the first two counters.** The Sprawler's slime burns as a
   fuse (#1372, `wick` 0.1) and so does the Trunk's amber (#1378, `wick`
   0.5; fed Trunk slime stays fireproof). Numbers are in
   `Reports/sprawler-fire-counter-2026-12-10/README.md` (*The fuse*, *The
   Trunk's amber*). Scott's 12-11 fire card is still unanswered: option A,
   the recommended one, is built. At 700-900 points no arm lost soldiers,
   so a cheaper squad's losses would be the next measure. The sweep's
   step 3 (Trunk) doesn't repeat even on main.
1. **Formation rules**: built 12-15 on `claude/formation-rules-*` (lane thread 2): `larder_world/formfight.rs` (`FormRules`, keys `form_*`, on in squad mode), hooks in `turn.rs` (aim through `Game::line_of_fire`; bite times `Game::guard_share`), Experiments row `old_formations`, `MOST_OFF` 18. Bite retune: decided by the sweep (steps 1-3, main vs branch); see State. Merged #1382. Front-rank snap built 12-16 (`Game::snap_front`, `FRONT_SNAP` 1.5 gaps, in the window's `move_front`; straight unlocked drags only). Next: the facing arc with Slime fights (arc-first targets on the GPU), or tune `form_guard` after his play. Was next: a front-rank snap to rock for lines in gaps (the 12-03 gap result), then the facing arc with Slime fights (needs arc-first targets on the GPU).
2. **The Hard economy trap**: once a Hard planet's pumps fall the bank sat
   under a soldier's 400 with no income for minutes (bot thread hard1:
   5:5 at 163 from 150 s to its loss at 372 s; 5:3 at 360 with 13
   soldiers). 12-10: **scavenging** built, `Rules::scavenge` (key
   `scavenge`), `run::SCAVENGE` 0.1: each walker the soldiers kill pays
   0.1 while the bank is under a soldier's price, never past it
   (`Game::scavenge_pay` in `cmd.rs`, called in `turn.rs` after
   `render_pay`; booked as `Got::KillBox`, whose row now reads "Kills";
   league line `scavenged=`). 12-11: gated on income too (other income
   over `SCAVENGE_WINDOW` 30 s must not buy a soldier a minute): without
   the gate the bot bought twice the soldiers on Hard (a bounty). Steps
   1-3 (run3.fair seeds 1-8): 13 planets won before, 14 after. Landed
   12-11 (#1274). `scav1` on the 1070 (Hard 5-6, seeds 1-6, 600 s): no
   signal, better 3 worse 5 tied 2 (p 1), both arms 0 won; kept on as a
   person's safety net. **12-24 check** (soft-lock sweep trap column, runs 50609012804 main 12-20 all steps seeds 1-2, 51026819209 steps 7-11 seeds 1-4): no Hard game sat in the trap for more than 50 s; the bot's Hard losses are quick wipes with soldiers dying, not a bank stuck under 400. Two Fair games did: step 3 seed 2 (210 s from 170 s, still won) and step 10 seed 4 (120 s from 290 s, lost). Closed for Hard; reopen if a person's play log shows the trap. The first full soft-lock sweep (before #1274)
   found traps on 1 Fair and 8 Fair/Hard; re-run on main with
   scavenging: softlock-sweep run 48702518297.
3. ~~The Trunk's counter~~ (done 12-15, #1378).
4. Swarmer, Sporer, Sleeper counters as each front lands. 12-16 arms on the 1070 (Engine; obs/arms-swarmer-2026-12-16/ on curve-out): the Bomb hurt against the Swarmer (8/8 pairs worse), so `bring_shell` and `beat_it` drop it there; the Germ helps the Sporer (4/4). Swarmer counters tried and none kept: mortars (12-17, 3-4 pairs each way), then Still, Gas and Spin (12-23, arms run 51314106402 on 94987922, steps 5-6 seeds 1-4, 300 s): Gas worse in 7 of 8 pairs (6 maps lost), Still 3:5, Spin 3:4. The plan with no counter won 2 and kept the other 6 open with at most 8 fallen, so the Swarmer's front does not need a bought counter today; `bring_shell` stays None there. The Sleeper's Flare against its front (12-24, arms run 51491768840 on 441c8a91, step 9 Fair seeds 1-8, 300 s): worse in 6 pairs of 8, lost 5 games against 2, so `bring_shell` and `beat_it` drop it there (and the Germ mark beside it). Open: counters for the Swarmer's and the Sleeper's fronts, if a later retune makes them hard enough to need one.
5. Walls and turrets get their job on Hold planets (built in January).
- **Line of fire back on** (Direction 12-24, 12-25): `FormRules::lob` (a held soldier with no way past fires over its friends at that share of its rate), default 1 with `block` 1. Sweeps (steps 2 and 12, Safe and Fair, seeds 1-2; plus 3 and 4 Fair seed 1, Engine's bisect cells): lob 1 won 2S1/2S2/2F1/2F2 and 3F1/4F1, where main (off) loses 2F1, 3F1, 4F1; lob 0.5/0.25 fell on 12F2 at 351/295 s against main's 687 s. 12F1 hits the job limit on every arm. A `form_clear` reward (a clear line fires faster) did nothing: the bot volleys, and a volley ignores the shot clock; dropped. Experiments row: line of fire / hold fire (lob 0) / shoulder only / neither. Branch variants on claude/lof-*.
- **Step 12's Sapper** (Direction 12-25): what kills the squad on 12 Fair is the burrowing Sapper rising among it (seed 2: 24 to 11 soldiers in a second; seed 3: it sat on the squad 12 s, 22 to 1). Bot answer in `strat.rs` (Engine's file, bot plan only): the owned shield is saved while a buried burrower (`Boss::seed`) is within 3 ranges, goes up within 0.5, and stays up while one is that near; the squad walks 1.5 ranges off a risen Sapper within 0.6 (`off_burrower`). Raising at 1.0 first held it off 4 s, then ran dry before its 15 s down and it rose inside anyway. Sweep 51799897516 vs main 51780458979 (12 Fair seeds 1-8): better s2 (246 -> 1227 s: it rose at the bubble's edge, 24 -> 17), s3 (+7 s), s5 (+51 s); worse s6 (871 -> 700, games identical to 630 s); s4, s7, s8 hit the job limit on main. Still no step 12 win. Next if wanted: a buried burrower is 94% armoured (`BURIED_ARMOUR`) and the design's own counter (catch the unarmoured seed) went with `burrow_hold` 1, so the rest is Slime fights' (told). Step 8 Fair seed 1: pumps lost at 2:00 and never re-placed; Engine's `repump` dial.
- **Step 12's Sapper, the buy** (12-26, on Slime fights' #1454: a kill, burn or crater Burst on a buried Sapper's path shakes it up with half its members and no eruption): the league bot buys Blasts first on the Dozer's planet (`league::shop`) and throws one from the squad's device on the nearest buried burrower in reach, 6 units ahead of it toward the squad (`strat::tools`, `BLAST_LEAD`), whatever `Plan::blast` says. Sweep 51902114883 vs base main+#1454 51902116947 (12 Fair seeds 1-8): better s2 (lost 467 -> lost 1182 s, 6 blasts), s3 (lost 172.9 s -> alive at the 6 h job limit), s6 (lost 700 s -> alive at the limit); worse s4 (lost 371 s, no blast thrown, vs alive at the limit); s1 and s5 both at the limit; s7-8 unread. Still no step 12 win in the 6 h a game gets.
- **The Sleeper's counter, round 2** (12-26): the shield plus Repulse bought first is worse than today's plan (arms 51979142577, step 9 Fair seeds 1-8: soldiers fallen worse on 5, better on 2, tied 1; dead-ends entry). No Sleeper buy yet; the Flare was worse too (#1435). Hold planets: the squad's share (after-wave sale, already `Run::endless_sale`; turret credit at landing; beacon kit) waits on the Hold node (Direction's `route.rs`) and Scott's three Hold cards (12-11).
- **The Sleeper's buy** (12-27, on Slime fights' #1457/#1458: its front gathers on a ring 25 cells past the guns and charges once the mass passes its go line; `FrontNow::holding`/`hold_at`): the league bot buys Blasts first on the Sleeper's planet too and throws one on the holders' middle when 150+ hold and none lunge, if a soldier is in reach (`strat::tools`, `HOLD_BLAST`). Sweep 52013726827 vs main 52013729149 (step 9 Fair seeds 1-8): s7 lost 311 s -> won (5 blasts); s1 won both (fell 38 vs 48, 4 blasts); s6 lost both (no blast); s3 main won, branch at the 6 h job limit; s2, s4, s5, s8 at the limit on one or both. Blasts were thrown only 4-5 times a winning game: the ring is often past a soldier's 24-cell reach. Next if wanted: step toward the ring to throw.
- **The Fair 7-11 look** (Direction 12-27, Engine's curve-2026-12-27): replays (sweep 52078221650, scratch branch `claude/fair-look-1798358296-strat` prints every STRAT line) repeat steps 7 and 8 exactly; 10 and 11 differ. Losses: the burrowing Sapper wipes on 8 seed 3 (67 s), 10 seeds 1 and 3 (Blasts owned, one thrown); the rest (7 seeds 1, 3, 6-8, 8 seed 1, 11 seed 1) bleed out with no pumps and the bank under a soldier's price, finished by a Pinwheel or Hunter. Blasts from step 7 were worse on step 8 (dead end). Next: the bleed, which is the bot's economy and posture (Engine's files), and more than one Blast a Sapper.
- **More than one Blast a Sapper** (Direction 12-27): no buy pays (dead end; arms 52126933898). The league line now ends `burrow=DIVES/SHAKEN` (`Bosses::dives`, `Bosses::shaken`), and with `STRAT_DBG` the bot logs `STRAT sapblast` and `STRAT sapwait` lines. Sappers dive in few games on steps 8 and 10; where one wipes the squad, a shaken half still bites.
- **#1471 taken back** (Direction 12-30, the 12-29 curve's late-step slide): the planet-2 Torch rides into every later loadout and cost steps 7-8 10 pairs to 0 (arms 52714914632 vs 52714927120). Bagging it later didn't fix it (claude/torch-bag-*, not merged). Dead-ends entry; ledger row.
- **The Sleeper's Blast, rechecked** (12-28, after #1463 moved its ring to gun reach): dropped from the Dozer/Sleeper buy in `league::shop` (arms 52255092316 vs 52255103124, step 9 Fair seeds 1-8: lost 3 -> 1 without it; one Blast thrown in 8 games). Dead-ends entry. The Dozer keeps its Blasts.
- **The Hard look** (Direction 12-28; replay sweep 52192950516, Hard steps 2-4 seeds 1-4, repeats the curve): step 2 Hard 0/4, the squad goes out at ~50 s and loses 11-16 soldiers in 5-10 s while the Sprawler doubles; the planet-2 plan never brought the Torch (spent on Split and Rate). Fixed: `league::shop` buys the counter shell first for the Sprawler and Trunk at `counter=1` (arms 52206354868: Fair 2 seeds 1-7 all won faster; Hard 2 better 5 worse 3, first win; Hard 3 better 3 worse 2). Hard 2 still walls: Direction keeps the tuning (Scott called Hard easy). Steps 3-4 Hard: 3 of 5 won, both losses a rising Sapper (sent to Slime fights).
- **Experiments rows settled** (Direction 12-28: the off-switch cap is three and there were 18): `old_shield` deleted (his 12-11 battery and 12-15 run-dry rulings answer it), `MOST_OFF` 17. Left for his play, no ruling yet: `steer_face` (12-03 ask to compare aim, fixed, walk), `repair_near` (12-04 ask), `guard_pay` (12-05 "for now"; Direction's row).
- **Column flicker** (the 12-11 pathfinding review, Direction 12-24): fixed 12-24, `funnel::COLUMN_START` 0.2 s and `COLUMN_HOLD` 1 s (`Column::for_s`). Probe `narrow_tests::probe_column_flicker` (`FLICKER_MAP=planet:1:1`): slides on planet 1, columns 11/11/8 -> 3/6/3 for 5/12/28 soldiers, under 1 s 24 -> 0; test `a_steered_squad_keeps_its_column_a_second`. The cave probe (`probe_cave`) showed about one column a leg on caves and planets 1 and 3 before and was not the case to watch.
6. **Formation rules** (Scott's card 12-10 21:55Z, "Yes, after the
   first two counters"): line of fire (with re-aim) and shoulder to
   shoulder (10% a neighbour), on by default, the slime's bite retuned to
   match, built after the Sprawler and Trunk counters. Start from
   `Reports/formations-in-a-fight-2026-12-03/raw/formfight.patch`. The
   shield look card was withdrawn: he picked Film on 12-04 (#1168).

## Since 12-04, from other threads, in this lane's files

12-05: repair mode on the HUD (wrench, I); a standing member held off the
point walks round to its place (`steer.rs`); `focus_strike` 0.5 to 0.3;
healing's light. 12-07: the end card asks how hard it was. Shields
(#1160, #1163), shop try-on and Buy all (#1216) also landed (see project
memory).
12-13 (thread "Explain the building limit", branch
`claude/project-thread-8ck98s`): `BuildRules::max` 40 to 110 on Scott's
"option 1" (the squad frame's spare room: 512 less 400 soldiers and the
home). Walls and doors still don't count. Next in that thread: an
estimate for removing the cap (a bigger `squad::UNITS_MAX` and its GPU
cost), not built.

## State (kept current; newest first)

- 2026-12-22 (later): Engine's 64-game paired batch (run 51097254583, steps 2/6/9/12 Fair, seeds 1-4) vs the pre-#1382 fight: near6 worse 12-2 (p 0.013), near3 worse 12-4, noblock (shoulder only) 4-5-7. So line of fire is OFF by default (`FormRules::block` 0), shoulder to shoulder stays; Experiments row `formation_fight` (shoulder / line of fire too / neither) replaces `old_formations`. Shots beside the mark kept for when it's on.

- 2026-12-22: Engine traced the 12-20 sweep drop (12 Fair seeds 1-2 wiped at 88/65 s, 2 Safe seed 2 lost) to #1382. Cause in code: a volley's blocked member only held, so the bot's volleying blobs (stance=1, the Sapper on step 12) fired with the front rank alone. Fix: `line_of_fire` first tries points beside the mark (`REAIM_SIDE` 3 steps of 2x`block_w`) for every shot, volley too. Arms on GitHub: fix / old / noguard on 12F s1-2, 2S s2.

- 2026-12-15 (lane thread 2, "Grow the squad and arsenal (2)"): formation rules built as the 12-03 prototype's numbers (block_near 3, block_w 0.7, guard 0.1 within 3.5, least 0.4; pivot 4, most 1.3 after sweep 1 went 6/9 a180 -> 9/9 a301 with cuts only), facing arc and splash left out. Re-aim: a held soldier takes the nearest of its squad mates' aims it can hit past friends, at most 6 tries, no farther than its own aim + 4 cells; a volley's member waits. Squad mode only (`Rules::squads`).

- 2026-12-15 (lane thread): the Trunk's counter, "Burn the amber first": fuse (`wick` 0.5 in TRUNK_KEYS) runs only through amber/cut-off slime where fire_fed (wicked() checks slime_fire). Arms 49595321850: kills > torch 7/8, soldiers lost 1 vs 11, won 3 vs 2 (most maps open at 420 s). Stacked on #1372. Sweep step 3 (Trunk) isn't repeatable on main: quote steps 1-2.
- 2026-12-15 (thread "Rework the shield as a battery"): a battery run dry
  is locked until full (`ShieldRules::dry_lock`, `Shield::locked`,
  `ShieldRules::need`; Scott 14:40Z); a merge is locked by the soldier
  majority. #1333 (the battery) merged 12-12.
- 2026-12-14 (lane thread): the Sprawler's fire counter, option A of Scott's 12-11 card (unanswered, built the recommendation): slime burns as a fuse (`wick` 0.1 in SPRAWLER_KEYS; engine.wgsl `wicked`, `plant_heat`, fuse heat stored 1+h, plant words 40-42). Arms 49366112330: Torch planet 2 won 127 s vs 156, 8/8 vs 7/8; 0.5 too strong (84 s). No soldier lost in any arm at 700 points: next measure a cheaper squad. PR claude/sprawler-fuse-*. Tell Slime fights (their shader's fire pass).
- 2026-12-12 (thread "Design an arc formation and its controls", branch
  `claude/project-thread-phkfpe`): the arc formation, Scott's card "Draw
  it" (06:12Z; doc https://claude.ai/artifact/QkXWpF8dtpBXFBJhnszwjP,
  `Reports/arc-formation-2026-12-12/`). `Formation::Arc`: ranks bent round
  a focus; `Lay` carries the count abreast and the bend into
  `offset_facing_per` / `half_width_per` / `rest_pick` (`Game::lay`,
  `lay_x`); picked, a cup at `ARC_REACH` 0.8 of `gun_range` in at most 3
  ranks, the bend growing past that (`arc_lay`); `arc_fit` widens a guard
  too tight for its ranks; odd ranks hold one fewer (staggered, for line
  of fire); curved spare spots in `rest_pick`. A line's or arc's
  front-rank drag bowed past 8% of its length bends it (`bow_bend`,
  `MoveDrag::stroke`, `Cmd::Bend` / `Cmd::QueueBend`, replay `bend` /
  `qbend`; straight = line). C cycles blob, line, arc, ring; page key V
  (`F_ARC` 51). Split by side; idle halves face the old focus
  (`Game::arc_focus`, `arc_round`). Line of fire should read places
  through `Game::lay`, so arcs come for free. `Game::middle` leaves out
  members past `STRAY`, a wide cup's horns: measure an arc's spread from
  the plain mean.
  Follow-up (same day): a walking line or arc on narrow ground stands
  fewer abreast before squeezing its spread or filing (`Squad::pinch`,
  `Game::pinch_turn`, floor `pinch_least` = ceil sqrt n, opens at
  `PINCH_OPEN` 4 a second, held like the squeeze in a column or till
  `clear_of_gap`; `rank_pinch` re-matches places as it changes; `rests`
  waits for it). The bot's cup is a plan dial `arc=1` (off; Engine's
  `strat.rs`, agreed with the bot thread 12-12 07:13Z): `arc_turn` cups
  facing the slime's weighted middle in reach (`Sense::mass_way`) when
  75% of it is within 60 degrees of that way (`ahead_share`), 40+
  walkers, squad 12+, under a quarter bitten; holds at 65% and 20; shape
  changes at most every 3 s; `fight=` gains a 6th field, turns in a cup;
  `ARC_DBG` prints each turn. Keying off the volley's mark cupped 6 turns
  a game (the mark was missing most turns). Branch drill cup1 (#1354,
  steps 3-4 F/H seeds 1-6, saves 90-180 s, 70 moments): hurt at +20 s
  less 25, more 30, same 15 (p 0.59), kills 31:33; stays off
  (`Reports/dead-ends.md`, re-test with line of fire). The drill's queue
  lines: `S:SEED:PIP MOVES=-;arc=1 H=30 AT=90/120/150/180 DIALS=ahead=0`.
  Not built: the guard play (a held crystal, slime from one side).

- 2026-12-12 (lane thread): Scott 06:14Z, store turrets read under the
  starter. The shop's turret formula read 8 of 11 families under the
  Sentry and the pane weighed turrets against the squad's gun. Range box
  (`rangebox::measure_turret_families`, ignored; still slime 10/30 cells,
  2 seeds): lobbers/sprayers/hunters 5-14x a Sentry at 30 cells, weaker
  close; Picket weaker at both; Fan 0.84x close. Shop now near / far
  (`dps::turret_pair`, `TURRET_FIT`) and `Shop::turret_base`. Report
  `Reports/turret-dps-2026-12-12/`. Then #1355: Picket rate 0.45 -> 1.0,
  Fan 1.5 -> 2.0, `TURRET_FIT` refit, ledger row (bot 8/9 a255 -> a264).
  Open: the Picket still trails the Sentry at 30 cells (rate and spread
  don't move it); the bot's turret buying is unmeasured on the curve.
- 12-12 rolls PR (claude/turret-rolls-*, on #1355): gun and turret rolls wider (SIGMA ~1.6x, slots 0.9, shots 1.3) and lean better with depth (`LUCK` 0.125/planet past 1, cap 1; grade takes 0.25 of it so prices stay). Scott 09:02Z. Numbers in Reports/turret-dps-2026-12-12 *Rolls*.
- 2026-12-11 (thread "Rework the shield as a battery", branch
  `claude/project-thread-es81aq`): the energy shield is a battery Space
  turns on and off (Scott 22:53Z), drained by time only; per-squad share
  of charge, kept on a split, size-weighted on a merge or join
  (`shields.rs` `battery_turn`, `shield_split`, `shield_merge`; hooks in
  `squads.rs` `split_these`, `Cmd::Join`, `Cmd::Merge`, and a link's Space
  in `squad_cmd`). Repulse and Pulse pay charge; the bots wait for 30% and
  turn it off after 2 s calm (`strat.rs`). The old shield (row
  `old_shield`) was deleted 12-28 (dead-ends). Open: Scott's play notes on the
  numbers (8 s / 30 s at level 1).

- 2026-12-11 (lane thread): Scott 21:15Z, taking tried cards out of the
  gun was hard. A tried card's gun copy now has Put back (its button),
  and a gun card dropped anywhere off the slots comes out (`drop_at`
  in `start.rs`; tried ones go back to the shelf via `trial_event` /
  `App::tried_card` in the window's `menu.rs`). Test
  `a_tried_card_comes_out_of_the_gun_back_to_the_shelf`. Headless
  `menu=shop@Cards@A@B@gun:A` picks A's gun copy. Gotcha: `drag=` on
  `menu=shop-mid` jumps to the star map after a trial move (that shop has
  a route pick pending), so film trials with `@` picks on `menu=shop`.
- 2026-12-04 (thread "Make hills slow soldiers and extend sight"): Scott's
  card 07:00Z, height changes play. `larder_world/hills.rs` (`HillRules`
  as `Rules::hill`, keys `hill_climb`, `hill_descend`, `hill_sight`, ...;
  0 turns one off): `Game::climb` divides top speed by 1 + 2 x rise
  uphill, up to 1.2x downhill, in `steer_all`'s cap, `squad_speed`, the
  anchor's step (uphill only: a quicker anchor downhill left planet 8's
  40-soldier move shuffling 31 s) and the old `walk`; `Game::high_reach` stretches a
  soldier's reach 20% a dish cell over two rings 12 and 24 cells round
  it, at most 50% (`soldier_reach` in `sight_read`, `target`,
  `begin_step`, `release`, `in_contact`, Enemy's `shot_reach`). Reads
  `World::elev` (`BigDish::elev`, empty on flat maps: unchanged). Built
  on #1171's branch. Not done: walking maps that go round hills; the
  bots don't seek high ground. The trees thread adds trunk dodging to
  `steer_all`'s last loop next to the climb cap.
- 2026-12-03 23:23Z to 12-04 (same thread): Scott asked to explore rules
  that make shapes matter in a fight. Prototype `formfight.rs` (`Rules::form`,
  keys `form_block`, `form_arc`, `form_guard`, `form_splash`; hooks in
  `turn.rs`; box word `gapN`) is NOT on main: it is
  `Reports/formations-in-a-fight-2026-12-03/raw/formfight.patch` (applies to
  8a7cf4089). Result: line of fire + shoulder to shoulder give line (one
  side) and ring (surrounded) a job; facing arc needs arc-first targets on
  the GPU; splash too blunt. Card to Scott open; if yes, build the two on
  by default with re-aim on a blocked shot, guard 10%, the bite retuned,
  and keep it compatible with the shield bubble (#1160).
- 2026-12-03 (thread "Make squad healing easier to use"): Scott picked
  "Huddle and hold". `HealRules::{huddle 30, hold true}` in `cover.rs`:
  Heal by a crystal that could be held packs members round its rim
  (`Game::{huddle_crystal, huddle_places, huddle_up, huddle_goal}`, the
  `Game::huddle` places by soldier, walked to through `goal_raw`'s
  `Order::Hold`); a healing squad on free fire is Defend in `stance_of`.
  `huddle=0` / `hold=false` in rules give the old game. Answered: fast heal
  needs any held crystal, not a pump. Shields (other thread) could let
  bites the bubble stops not interrupt healing.

- 2026-12-03 22:05Z-23Z (same thread, formation review): Scott asked to
  try all three steered facings, so `Rules::steer_face` (Experiments row
  "Steered formation faces", aim default, walk, fixed) and
  `Game::steer_face_turn` in `squads.rs`; the window's `SquadInput::aim`
  now sends `Cmd::Face` while steered (it never sent it before, so a
  commanded squad's `face` only came from moves). His card "Add keys,
  keep the drag": C taps the shape, C + wheel spreads (`squadmode::SHAPE`,
  `App::shape_wheel`, `App::shape_next`). Test
  `a_steered_line_faces_by_the_steer_face_rule`. Shape-vs-fight
  measurement on the gun range (planet 3, 24 soldiers) was too easy (no
  damage taken). Round two (planet 8, 12 standing, 14 paired seeds):
  one-side charge, tight blob best, wide blob/ring and both lines lose
  everyone or leave far more slime; landed inside the slime, all shapes
  equal. Final suggestions wait on his answer to the direction card.
- 2026-12-03 (thread "Make manual aiming worth using"): Scott picked
  "Edge on trigger + focus heat" from the review doc
  https://claude.ai/artifact/Qz32uRx1it5dVnui1PGeYo. `LeadRules` gained
  `auto` (0.25 of the edge on auto-fire) and the `focus_*` numbers;
  `Squad::{heat, focus, jam}`, `Game::{edge, focus_turn, focus_pierce,
  jammed}` in `squads.rs`; the jam check in `turn.rs`, the pierce in
  `shots.rs`, the "hot N%"/"jammed" plate in the window's `draw.rs`. Keys
  `lead_auto=1 focus_secs=0` give the old game. The bots never hold fire,
  so their controlled squad lost most of its edge: watch the run bot's
  numbers. Options 3-5 of the doc (aim-only weak spots, sweep fire, half
  the squad aims) are not built. #1153 merged 22:50Z. Review the same
  evening (planet 1 run seed 1, 8 soldiers at 116,182, GPU film, one
  seed): held into the clump from 30 s, 30-50 s kills were 1,325 with heat,
  1,061 with heat off and 1,023 on auto; held without letting go the squad
  jammed three times and was wiped at 53 s while jammed (heat off lost 2 by
  60 s, auto none). Follow-up: the squad tile says "jammed", and the play
  log's `near` line carries heat= and jam=.

- 2026-12-03 (thread "Stop squad fighting WASD in tight spaces"): a column
  steered back the way it came turns about (`Game::column_about` in
  `funnel.rs`, called from `squad_turn` for steered squads): tail becomes
  head, the trail is walked backwards. Probes `probe_steer_tight` and
  `probe_steer_crystal` (`narrow_tests.rs`, `steer_segments`,
  `crystal_gap_map`); film step `wasd:KEYS` in `headless.rs`; test
  `a_column_steered_back_turns_about`. Scott's 12-03 play logs: 835 WASD
  key changes against 82 right-click sends and about 13 formation drags,
  so steering is how he moves; a broader formation review is open in the
  same thread.
- 2026-11-30 22:35Z: wall selection outline is `draw::wall_outline` (capsule,
  door square) and `nearest_building` picks on the wall's line; both had
  kept Thicken's home-side band (11-16 to 11-28).
- 2026-11-30 22:04Z: Scott picked doors B (levels 1-4) and C with hazard
  stripes (level 5). Built: `draw::doors` lists door rectangles
  (`view::Door`), `View::set_doors` puts them after the lights in the
  lights buffer (no new binding; `MAX_DOORS` 32), `view.wgsl` `door_over`
  draws them over the wall; door cells now draw as their wall's stone.
- 2026-11-30 20:51Z: the wall look draws each cell's level from the
  highest wall holding it (`draw::wall_dirs`, `Building::max_hp`), not the
  cell's health (shared cells of touching walls get both hardenings, so
  seams drew the next level). Doors: Scott rejected the round-8 per-level
  gates ("Total overhall"); round 9 on the hardened-wall page sketches
  three new directions (gatehouse, shutter, open gap with posts) to pick.
- 2026-12-05 (same thread): repair mode on the top bar (Scott: "I thought
  we were making it a hud button?"): `Model::repair`, `Hit::RepairButton`,
  `HudEvent::RepairMode` (ui.rs, Look's file, small change), `App::repair_mode`,
  `set_repair_mode`/`repair_click` (squadmode.rs, which takes left/right
  clicks in the mode), `REPAIR_KEY` I, cursor `Look::Repair`. The look:
  `draw::repair_marks` (mint closing ring / wall band + wrench; amber still
  while `repair_held`). Film steps `card=wrench`, `card=bitten`.
- 2026-12-04 (thread "Make building repair less annoying", PR #1179):
  the card's Repair can be pressed with slime at the building (it was
  greyed, so Scott had to come back and time the click); the work waits
  for the calm (`Game::repair_held`) and starts by itself, and ends when
  whole. Experiments row `repair_near` (`BuildRules::repair_near`) mends
  with slime on it; Harden still waits. Scott's 17:31Z pick after the
  options doc https://claude.ai/artifact/L5mSkqwwxbioRKjmQT2L1W; "keep
  mended" (stays on after whole) was built and dropped. The bot doesn't
  order repairs.
- 2026-11-30 (thread "Stop repairing walls under slime"): repair and
  Harden wait while slime is on or within `REPAIR_NEAR` of a building
  (`Game::slime_near`/`held` in `raising.rs`); Harden runs over the wall's
  raise time (`start_harden`/`harden_turn` in `doors.rs`, `Game::hardening`);
  the hardened look reads the ground's byte 2 (`draw::wall_hard`,
  `view.wgsl` `ter_pack`/`ter_cell`). Look round 1 (tints) was too alike for Scott; round 2 gives each level a material (`wall_face`, branch claude/hardened-wall-materials).

**2026-11-30, walls stop at rock (owner 17:59Z; snap cut 19:56Z).**
`Game::wall_snap` (`larder_world/wall_snap.rs`) only shortens the player's
wall drag: each end goes at most `LAP_WIDTHS` into the first blocker
(rock, standing wall, rim, deep water), never out the far side. The
`SNAP_WIDTHS` reach on to rock past the release (#997) was cut at his
play: he wants to be able to leave it short. The window's
preview (`Model::ghost_line`) and `HudEvent::Line { WALL }` both use it;
`Cmd::Wall` itself is unchanged, so bots and play logs lay as before.
`STOP_AT_WATER` true: his card 18:37Z picked stopping at deep water too.
**2026-11-30, Shift on letting go of Split takes the most wounded (owner 20:49Z).**
`Cmd::SplitHurt` (replay `splith`), `Game::split_hurt_pick` (least hp,
ties nearest the front point), `split_these` shared with `split_off`;
`HudEvent::SquadSplitHurt(k)` (0 = the half, a Shift click); `Hud::shift`
set from the window's modifiers; preview and slider label follow Shift.
Test `split_hurt_takes_the_most_wounded`; film `FILM_HURT=N`. Not built
(offered): wheel steps one, the slider on Y, new squad steps aside.

**2026-11-30, Split: click halves, hold opens a slider (owner 19:48Z, 20:12Z).**
Replaces the row below. `Hud::split_slider` (ui.rs): `split_down` times the
press (`SPLIT_HOLD` 0.3 s); a quick release sends `SquadSplit`, a hold opens
the slider with the half under the cursor (`split_x0`), the cursor's travel
moves the split a soldier a step, any release sends `SquadSplitOff(go)`;
Esc or a right click calls it off. `SquadPanel::split_names` names both
squads. Mock-ups page in `Reports/split-row-2026-11-30/page/`. Film
`film_split_slider`.

**2026-11-30, Split's row of sizes on the squad panel (owner 17:45Z).**
The panel's Split opens a row above it (`Hud::split_row`, Look's `ui.rs`):
`SquadPanel::split_sizes` from `squadmode::split_marks` (the held Y's
sizes, half marked ½), `HudEvent::SquadSplitOff(k)` takes the k nearest
`split_front` (ahead of the middle, the way it faces); the hovered size
rings who goes (`Hud::split_choice` in `split_preview`). Esc, Split again
or a click off it closes it; a squad of two splits at once. Tests
`the_squad_panel_splits_off_a_chosen_size`, the ui squad tiles test; film
`film_split_row`.

**2026-11-29, wall builders keep their approach side (owner 06:37Z).**
`goal_raw` pushes a builder within `near` out to the side of its squad's
middle (or its own spot outside squads; home side when the middle is on
the line), not `Building::home`. Test `builders_stay_on_the_side_they_came_from`
(home flipped away from the squad; failed on main, seed 1).
**2026-11-29, line frontage and walk facing (helper 3 of the formations
review, branch `claude/project-thread-wspxk8`).** `Squad::frontage`
(abreast, for how many; `Game::frontage`, `line_per`) is set on a line
pick or send and holds while the squad is no bigger than it was set for.
`Squad::end_face`: `Cmd::FormFace` on a squad with a `dest` waits there
and turns `form_face` on arrival in `squad_turn`; a send or WASD steer
clears it. Open: a Shift-queued drag's facing still goes when the next leg
is sent (as before); the main formations thread owns that press path.

**2026-11-29, squads sent together stand side by side (formations helper 2,
review https://claude.ai/artifact/4d9J6rhtFB26EHzyp2DpQn).**
`Game::link_offsets(q, to, spread, face)` lays a link or pick out in a row
across the facing (drag's, else the way sent), each its formation's width,
`LAY_GAP` 4 gaps between, current order kept; `BAND_SPREAD` is gone.
`Cmd::GroupOrder` (replay `gorder`) carries a drag's spread and facing;
`Game::group_pace` walks the group at its slowest wade, shorter ways slower
(floor `GROUP_LEAST` 0.4). A place off the ground comes in along the row
till it stands on ground (`ONTO_STEPS`). Probe `move_tests::probe_group` (ignored).

**2026-11-29, the route line while the move button is held (formations
helper 1).** Owner 06:11Z: "Show the route line while the button is held,
not only after letting go."; 06:13Z yes to a first-time hint. A held move
builds its own walking map in the window (`squadmode.rs::RoutePreview`,
`MapBuild` 32,768 cells a frame, one map per held point) and draws the
sent order's chevrons down it (`Game::route_on`, `draw.rs::order_path`'s
`preview`) for every squad in the ghost, to its own spot. No game map is
asked for (replays unchanged). The first 3 held moves on a PC show "Drag
to spread, move around to turn" under the ghost (settings `ghost_hints`,
off with Options' Hints). Branch `claude/project-thread-9eta8g`.

**2026-11-29, pump income flattened (owner 06:41Z, thread "Balance check
the walls").** `pump_draw` = (`pump_rate` 5 + `pump_root` 0.22 x sqrt(start
food) + `pump_share` 0 x food) x level rate: run seed 1 planets 1-4 go from
5-70 a second to 7.8-27.5, totals about equal. Raids still pick the richest
pump (monotonic). Draining followed (owner 07:09Z "yes"): `BuildRules::drain_secs` 150,
`Game::drain_worth(c)` = 150 s of the level-1 pump draw over the crystal's
food; turn.rs takes harvest/worth charge and carries took x worth.

**2026-11-29, repair with part of the price; wall path marks (owner
05:58Z).** `mend_wall_turn` rebuilds rubble at the health the bank pays for
(`wall_bands_hp`, at least a tenth of whole) instead of waiting for its
whole price; buildings already paid per step. Card: "repair waits for food"
at an empty bank. `Game::build_spot(b, from)` (a wall's nearest point, as
`site`) is where `order_path`/`order_chain` draw a build order's goal: they
drew the wall's first end. Test `a_broken_wall_repairs_with_what_the_bank_holds`.

**2026-11-28, pump upgrades priced by what they add (thread "Balance check
the walls", owner 22:10Z "pump upgrading is way too good").**
`BuildRules::pump_up_payback` 90: `upgrade_price` on a pump is the larger
of `pump_up_cost x level` and 90 s of the food a second the level adds, so
small crystals keep 400/800 and big ones cost thousands. Numbers: page
https://claude.ai/artifact/UbLtqceBwXb485AAwKtybk (crystal draws by planet,
paybacks). Owner picked it on his card 2026-11-29 04:01Z; turned down: smell on upgraded pumps, weaker levels, an income cap.

**2026-11-28 22:10Z, repair is a building option (owner: "WAY too fast"
with soldiers stacking, and a right click to walk set it repairing).**
`Cmd::Repair(b, on)` sets `Game::fixing`; `repair_turn` (called from
`begin_step`, Engine's turn.rs) mends each at `BuildRules::repair` (20 s)
for its whole health, walls by length (`repair_secs`), paid as before, paused
under attack. `site` no longer counts a hurt building, so `Order::Build`
on one ends at once; the right click and `resume` only raise ghosts. Card:
Repair / Stop repair (R). Decision card to the owner on the pick
(button / capped squad / auto toggle); built the recommended button.
**2026-11-28 evening, per-squad training.** Owner 22:10Z: make clear who
trains each recruit with splits and several squads. `Game::training`
(Vec<Recruit {squad, left}>, replaces `recruits`/`recruit_left`): each
squad's first runs down, all squads at once (`Game::train`); `trainer()`
picks the commanded squad, else the lowest; `training_of(q)`. Split keeps
the queue on the original index; Merge re-tags b's to a (squads.rs); an
emptied squad's queue goes to the lowest live squad each step. `SquadRow::
training` draws "+N" and a blue bar on the tile (ui.rs). Card step
`commandN`. Design card A/B sent; A built. Owner 22:46-22:48Z: always parallel but each squad slower the more train (`Rules::recruit_share` 0.8, `Game::train_speed`, `train_eta`).

**2026-11-28, wall repair priced and paced by the placed wall (thread
"Balance check the walls", owner's card 17:56Z "Fix repair, leave wall
health").** `Game::wall_need` returns the placed health too (cells x
`wall_full(1)`): `repair_price`, `repair_left` and `mend_wall_turn` charge a
health point what it cost to build and mend a level-1 wall's health over
the raise time at any level (#935 had level 4 at a quarter the food and 4x
the speed). Test `a_hardened_wall_mends_at_its_build_price_and_the_placed_pace`.
Built on #937 (no repair under attack). `run::WALL_HP` unchanged until the
owner plays it; numbers in `Reports/wall-balance-2026-11-28.md`. Next: the
bot never hardens or repairs walls; teach it if a wall census is asked for.

**2026-11-28, recruit training (thread "Add build time to recruiting
soldiers").** Owner 17:07Z: a bought soldier trains 6 s, several queue.
`Rules::recruit_time` (0 by default, a run sets `run::RECRUIT_TIME` = 6);
`Game::buy` pays and pushes to `Game::recruits` (the commanded squad, or
None); `Game::train` (in `finish_step`, before `campaign_rules`) joins the
front one through `Game::enlist`; `Game::army` (alive + training) is what
the cap, `reprice` and every buying hand count. `Cmd::BuyNow` /
`Game::buy_now` skip the training for staged scenes (hands at t < 1 s,
runbot arenas, film.rs, `card=buyN`, `cutsquad`); `card=queueN` queues.
HUD: Buy button wipe + badge (ui.rs: a labelled button's `wait` is now a
badge on its icon), top bar "+N training", "joined" alert on arrival
(`App::trained_seen`). Strategy bots (strat.rs, utility.rs, greedy,
bot_hand, rescue) count `army()`. Not done: cancelling a queued recruit;
wall and door repair (his same message, "yes"), left for the repair work.

**2026-11-28, select, repair and re-arm buildings (thread "Select
buildings to repair and re-arm").** Owner 15:53Z asked to click a building
to see its health, repair it and change a turret's loadout; it existed only
after Esc. His card (16:13Z): Ctrl + click picks a building while a squad
stays commanded (`squad_box`; `App::building_shown` in draw.rs; Esc or a
plain click gives the card back); building bars span the building
(`Marks::health_bar`, `draw::building_health`) and Alt shows all with
numbers (`App::alt`); Repair reuses `Order::Build` on a standing hurt
building (`Game::hurt`, `hurt_at`, `repair_price`, `repair_left`, `mend` in
raising.rs; `Game::repaired`; idle soldiers never repair); Refit
(`Cmd::Refit`, `Game::refits`/`refit`) and Edit loadout on a design's card
(ids `REPAIR`, `REFIT`, `EDIT_LOADOUT`). PR #932 merged. Walls and doors
(owner 17:07Z, second PR): `World::wall_wear_at`/`mend_wall` (GPU: a read of
the wall's rows; CPU for tests; `world::wall_footprint`, `wear_of`,
`mend_cells`), `Game::worn`/`mending`/`wall_check`/`mend_wall_turn`; the
window reads a selected wall once a second (`App::wall_read`). Rubble is
counted on the GPU only (the CPU world clears a broken cell's wall flag).
No repair under attack (owner 17:35Z): `Game::hit_at`/`worn_at`,
`attacked`, `calm_left`, `REPAIR_CALM` 3 s; a wall is attacked when its
wear rose between reads under 5 s apart. The run bot does not repair. Page:
https://claude.ai/artifact/Usi2HQXfL8pb8W7ozhuGR4

**2026-11-28, formations on the move (thread "Improve squad formations on
the move").** Owner 06:12Z: spread squads "get all disorganized" when sent.
Causes measured with `move_tests::probe_order` (ignored; `MOVE_MAPS`,
`MOVE_NS`, `MOVE_SEEDS`, `MOVE_SQUEEZE=0` for the old walk): the funnel
measured the ground against the full spread, so wide squads walked as
columns, and a column re-matched its places every step. Built on his card
(07:08Z, keep the spread, squeeze in gaps): `Rules::squeeze` (on),
`Squad::squeeze`, `Game::squeeze_turn`/`spread_now`/`spread_own`, `WIDEN`;
column ranks re-matched once a second (PR #908). Part two (second PR, same
branch): the shapes list back, blob, ring, line, column (his 07:09Z "add
column to the list"); line and column face the move (`Squad::form_face`,
`Formation::offset_facing`); right-button hold shows a ghost at the target
(`MoveDrag` in squadmode.rs, `Game::ghost_places`) and a drag sets an exact
spread (`Cmd::Spread`, replay `spread q x`, `Squad::spread_x`); the
Formation page lost its spread row, `[` `]` stay. Headless card steps
`line`, `column`, `ghost[X]` film it (#915). The planet 1 seed 2 columns:
the route has a real door, which a tight blob columns through too; the part
that was the squeeze's (a column kept its tightest width, so it ended only
once every soldier was that close to the anchor) is fixed by
`Game::clear_of_gap`: the spread opens up again, in a column or not, only
once no trail point between the tail and the anchor is narrow
(column share there 67% to 56%; numbers in the report). Owner 21:57Z/21:59Z: the held
move now waits for the button to come up (`SquadInput.drag` holds the order,
`App::move_send`), a drag round the point turns the formation
(`Cmd::FormFace`, replay `formface q x y`; ghost dests from
`Game::link_offsets`), and the drag's spread has no cap (`SPREAD_MOST` is
infinite). Film steps `ghostX@DEG` and `release`.
Owner 11-29 05:02Z-06:13Z (row in `wiki/decisions-game.md`): a ring sent
onto a crystal or building stands round it (`Squad::round`, set in
`squad_turn` from `Game::round_at`, cleared by `send_squad` and steering;
`ring_round`/`ring_place`/`ring_spot`, `ring_least` a gap past the rim;
`rank_squad` matches a ring round by angle; `steer.rs::want_round` walks
each member down a map to its own place). Before: 0 or 1 of a ring of 12
or 24 in place 40 s on, planets 1 and 8; after 287 of 288. Blob places are
a hex lattice (`hex_place`, a prefix order so a loss moves nobody else). At rest a blob takes the first lattice points it can stand on and walk
to from its centre (`Game::blob_pick`), so it wraps round rock instead of
sharing one point; without it planet 8's blob of 40 took 32 s to settle.
Owner 20:17Z, every shape at rest: `Game::rest_pick` (kept in
`Game::rest_at`, dish-cell offsets; re-ranked on arrival) keeps the places
a soldier can hold and puts each other on the nearest open point of the
blob's rows, clear of the rest; `Game::ghost_stands` draws exactly those
(faint only if too little ground is open). `want_round`: a standing member
whose open place is out of its sight walks to the point till it sees it
(4 of a wide line of 24 by a crystal stood stuck 16 to 37 cells off).
Owner's card 21:12Z, "Drag the front rank" (21:39Z: the wheel spaces it): a
lone line's held move drags its front rank (`MoveDrag::end`,
`App::front_drag`/`move_front` -> `Front`, `App::move_wheel`), sent as the
order to `Game::front_anchor` plus `Cmd::FormFace` and `Cmd::Frontage`
(`Game::front_per`, `Game::ghost_stands_per`). Shift-queued front drags
carry spread and facing and, since 11-30, the frontage (`Cmd::QueueFront`,
`Squad::queue_front`). Column tile gone from the page. Film step `frontX1:Y1>X2:Y2[*X]`.
Owner 11-30 02:29Z asked for an adverse review; card 03:18Z "Everything"
(14 items, report section "Review and polish"): a dragged frontage is kept
by a later send or a recruit (`squads::FRONT_DRAGGED` in `frontage.1`,
cleared by a formation pick); `ghost_stands_per` moves a point in rock to
open ground first; a resting member whose place is in its walk line goes
straight (`steer.rs`, `walk_line`); `rest_pick` searches the shape's own
rank grid near the blocked places, then the hex rows (`blob_pick` limit
16n+64); the route preview keeps the old map drawn while it builds
(`RoutePreview::want`). The front faces right of the drag's direction
(ticks on the ghost's front rank); the wheel keeps the count abreast
(`MoveDrag::lock`) and never zooms mid-move; a drag longer than they stand
spaces them to fill it; linked lines share one front (`Front::parts`, each
sent by `Cmd::PartOrder`, which reaches one squad where `SquadOrder` reaches
the link); hints have their own counters (`HINT_KEYS`). Selection outlines
are capsules along a long group (`controls::outline_groups`, also the split
preview). Film step `pair` splits and links the commanded squad.
Owner 11-30 17:01Z/17:03Z after playing it: the wheel's count lock lets go
once the drag's length changes by a gap (`MoveDrag::lock_len`); a blob's
rows turn with a drag's facing (`Squad::blob_face`, `shape_face`,
`Formation::turns`; plain sends keep it, a line's `form_face` still follows
the way sent). Card 17:46Z "Form up over the last stretch": `squad_turn`
takes `end_face` once the point is within half the formation's width
(clamped `FORM_NEAR` 12 to `FORM_FAR` 30 cells) and 90% of its places
there stand on ground; `Squad::deploy` skips the squeeze and funnel till
arrival or a new order. Test `a_dragged_line_walks_its_way_and_turns_coming_in`.
Shift-queued moves hold and drag (`MoveDrag::queue`, `Cmd::QueueForm`,
`Squad::queue_form`, applied in `squad_next`). Film step `pumpghostX[@DEG]`
holds the button on a pump it builds on the nearest crystal. Helper
threads, same day: #963 route line while held + ghost hint, #964 line
frontage + facing on arrival (`Squad::end_face`), a third for linked squads
side by side (`Cmd::GroupOrder`); briefs in
`/mnt/project-files/formations-helpers/README.md`.

**2026-11-28, turret families (thread "Make turrets work like guns in the
shop", not this lane's thread; owner 05:49Z and 06:05Z, rows in
`wiki/decisions-game.md`).** #900: 4 guns and 3 turret designs a shop, Pump
power and the Walls row off the shop (`run::GONE`). Then: `turrets::Family`
(11 families over the 4 `TurretKind` styles, `Family::average`,
`Turret::roll_family`, `Turret::roll(kind, ..)` draws a family of the style
sold at that depth); `Turret` gains `family`, `spread`, `shots`, `blast`,
`grade` (range, rate, blast stay multipliers of the style's `BuildRules`;
`Turret::numbers` gives cells and shots a second); price as a gun's;
11-word save/replay word, the 7-word one still read. In game: a design's
`turret_gun` carries its spread and shots (Flak's fan), `fire_shells` a
cluster and blast (Bombard, Howitzer), the sprayer its spots and arc (Fan);
test `a_family_fires_its_own_numbers`. Shop: turret rows are
`ShopArea::Turrets`, a second table on the Guns tab (`gun_table(.., which,
..)`), owned ones on Owned; film key `tfam=FAMILY,..`. Food per style, not
per family (open if he wants it per family).

**2026-11-28, shots spread in time (own thread).** Owner 07:17Z: "All
soldier in a squad shouldn't fire exactly in sync. It should be more spread
out (in time)". The squad's one volley clock (`Squad::next_volley`) is gone:
every soldier fires on its own `ready`, for a volley too. `Rules::shot_spread`
(0.25, `set=shot_spread=`): each wait is the gap give or take a quarter,
whole ticks rolled evenly round it (`Game::shot_done`, a hash of soldier and
tick, not `Game::rng`), so the mean gap and the damage a second stay the
gun's (test `spread_shots_keep_the_rate_of_fire`: 974 shots in 120 s against
960 lockstep, the gap being the window's edge). A soldier idle a whole gap
waits 0 to a quarter gap before its first shot (`Game::shot_wait`), so an
opening volley ripples over several steps. The gun sound already spreads a
frame's pulls (`sound/world.rs`, up to 6 voiced); fewer land on one step now.
Clip: `Reports/pr-stills/shot-spread-2026-11-28.gif`.

**2026-11-28, split off any number (same thread).** Owner 03:42Z: "sometimes
I want to just split off 1 or 2 or a 1/4 of the squad"; halving stays easy.
Built on the recommended option of his card (hold Y, the wheel picks):
`Game::split_pick`/`split_off`, `Cmd::SplitOff` (replay `splitn`); the
window's `split_hold`, `split_sizes` (1, 2, quarter, half, three quarters),
`split_wheel` before the zoom, `split_release`; draw.rs (Look's file)
rings `split_preview` after the controls' marks with "k of n" at the cursor.
A tap of Y is `Cmd::Split` as before. Film: `film_split` (stills). Also
11-28: #887 merged; step 6 (energy) dropped by his ruling (balance from his
play logs once the stronger slime and turrets land); the Grudge re-film is
this lane's now that Enemy's readout is on main (#886). Done 11-28 on
step 10 (the Grudge on twelve steps; run seed 1, `hand=hold@600,400`):
the readout reads 42% at 0:32 and 75-82% from 0:41, but 8 soldiers are
wiped in every arm (plain 0:53, Torch 0:58 with 27 burned, Tinder + Torch
0:45 with 38). Direction: "move, don't hold" is the counter for now; rerun
once with the run bot's real step-10 army when Engine's bot fields one.
The hold hand buys at most 8 and no rule key sets a bigger landing.
Open: Scott's card on turrets (play first, recommended) and on the split
control (#893 waits on it).

**2026-11-28, the new account's lane thread (plan of 11-27, steps 3 and 6).**
Jobs from Direction, in order: turret designs in the run bot (with Engine,
who owns the bot files and does pip picks, the heart siege and the builder
arm), then give energy a job (the turret-against-soldier value test and a
soldier-price or other sink proposal, figures to Direction, who sets
prices), and the Grudge re-film with Tinder and a Torch once Enemy's
readout lands. Built first: the strategy bot buys rolled designs
(`league::buy_designs`: the best-valued offer of each kind the plan
places, when it beats the best owned by a tenth; a better gun turret goes
into the turrets' own loadout so `tcards` stay on it; `Run::quick` then
holds the best of each placed kind, the plain turret's first) and builds
them (`strat::design_slot`, `Cmd::Place`; `Cmd::Build` only with no design
of the kind). Until this every bot turret was plain whatever was bought.
Smoke, `league=4:2:150 plan=turtle,mortars=1,cards=0`: bought
`design.lobber/1.20/1.23`, mortars killed 1,372 of 5,027. Note: CI's
`scripts/run-bot-plan.txt` places no turrets, so the curve gains turrets
only with Engine's builder arm. Open: guns on turrets for the bot.

**2026-11-27, turrets bought like guns (same thread).** Owner 21:36Z,
21:42Z, 21:48Z (rows in `wiki/decisions-game.md`): turrets are rolled designs
sold in the shop, no separate mortar unlock; food cost fixed per kind, shop
price by quality; unlocks and Turret power removed; plain gun turret from
planet 1; nothing replaced; up to 3 loadouts quick to build. Built:
`src/mould/turrets.rs` (`TurretKind` Gun/Lobber/Sprayer/Hunter, `Turret`
rolls, price, rack, save word); `Run::turrets`, `turret_offers`, `quick`,
`Pick::Turret`/`CarryTurret`/`Quick`, `Loadout::turret`, save keys
`turrets`, `turret_offers`, `quick`, loadout head `@T`; `Game::designs` and
`design_decks` (3 slots, `Cmd::Design`, `Cmd::Load(DESIGN_DECKS + s)`,
armed by `Game::arm_designs`), `Building::slot`, `Cmd::Place` (replay word
`place`), `design_rolls`, `fires_over`, `design_rings`; the window's
`quick_slot` maps the turret, mortar and sprayer buttons to slots 1-3 in
runs (hunter hidden there). Open: the run bot still builds by kind (plain
rules, no design); a loadout-page redesign to suggest to Look and
interface; the value-per-food duel offered after #875.

**2026-11-27, turrets fire their loadout's gun (thread "Make turrets work
like buyable guns").** Owner 05:50Z/05:52Z: turrets should be like the guns
you buy, and were underpowered and dearer than a soldier. Built: a turret
fires its loadout's gun (`Game::turret_gun`, `turret_reach`,
`turret_every`; `Cmd::Arm(TURRET_DECK, ..)` for the default,
`Cmd::TurretArm` per turret, replay word `tarm`; `Run::turret_gun_of`,
`Run::turret_gun`); cards fit the gun, not the rack; a gun bought with the
turrets' loadout shown stays there; `turret_range` 15 to 24 (the rifle's,
scaled by the gun), `turret_cost` 500 to 350; film key `tgun=KIND`. Open:
the run bot does not put guns on turrets; mortars, sprayers and hunters
still fire only the loadout's cards (their bodies are their own guns).
Adversarial review (two agents, owner's ask 20:09Z) found turrets on the
squads' first loadout copied its gun and whole deck free: closed (that
loadout gives turrets the rifle and rack); also render circle kept at the
rifle's reach, hovered turret's ring by its own gun, mortar casts no longer
read the turrets' gun, duplicate arm commands, labels. Open from it: no
value-per-food check (base turret about 2.3x a soldier's shots per food;
a paired duel, turrets vs the same food in soldiers, is the next
measure), turret sight not gated on `ready` (GPU cost untimed), and the
owner's "a couple slots or types" may mean turret types in the Build tab.

**2026-11-24/25, the kit's sounds and the wounded pace (pathfinding
thread).** Direction 23:33Z: the Mortar, Hunter, Sprayer, Mine, Line,
Canister and Dart each voiced, weighed against the Grenade by radius
(`sound::world::blow`); new `GunVoice` Mortar/Hunter/Sprayer, `Bang::tool`,
`Kit::puffs`, the Dart heard through `Rounds::darted`; film key
`LARDER_DEVICES` (`Reports/kit-sounds-2026-11-24/`). The Lab's
wounded-pace patch landed alone as #851 (`Soldier::pace` times
`Game::wade`) for Enemy's planet 3 rescue. Open: re-film the Grudge with
Tinder and a Torch once Enemy's scar retune lands (readout 10-20% by 2:00).

**2026-11-24, a counter for every slime (pathfinding thread).** Direction
20:49Z. Paired films found an answer on every planet but the Grudge
(`Reports/slime-counters-2026-11-24/`); `bring_shell` now asks for Bomb
(Swarmer, Dozer), Germ (Sporer), Flare (Sleeper). #845 merged.
The Grudge's 3-minute hold film: its trait barely shows (1% on old scar),
so no answer reads; sent to Direction (Enemy's keys). Open: the Lab's
"wounded soldiers slow their squad" patch when it comes.

**2026-11-24, unreachable build sites (pathfinding thread).** #832 (build
variety) and #839 merged. #839: `build_blocked` refuses a site no soldier
can walk to, "no way to walk there" (`Game::walled_off`, a flood capped at
`POCKET` 8,000 dish cells). Engine's planet 7 repro: the bot's pump crystal
sat in a pocket sealed by rock; off its walking map a soldier heads
straight on (`steer::want`), so the squad stood against the rock. Open: a
soldier off the map of a reachable goal still heads straight on; #834's
bot call-off covers the bot. Next: whatever Direction sends.

**2026-11-24, build variety (pathfinding thread).** #819 (fused shots)
merged. Direction 18:37Z (test 2, replay variety): combos that should be
strong together but no rule linked. Built three, no card stronger alone:
Heave herds into any kill zone (sprayer, mortar or hunter, not only a
turret); Split pieces carry a gas, germ or Mind hit (`rounds::spreads`,
`PIECE` bit on the piece's cast); a Flare's token light (`flare_light`)
sets gas alight. Stills in `Reports/build-variety-2026-11-24/`. The Hunter
stays as it is (Direction). Card words changed in `draw.rs` (Look's file).

**2026-11-24, fused shots (pathfinding thread).** #810 (bot dials) and
#813 (the card-look options page) merged. The owner picked fused shots
(B, 15:51Z): `rounds::shots` groups the gun's cards by shot, `Shop::shots`
and `plain_shot` carry it, `start/shop.rs` frames each shot (Look's file;
the HUD thread knew first). Next: Engine's builder curve arm on the 1070
(batch x, about 2 h from 15:23Z), then fix what it shows broken in the kit.

**2026-11-24, dead cards and the bot's kit (pathfinding thread).** #802
merged (the hunter). Direction 13:42Z: no more turret bodies for this
milestone. Next PR: the cards dead alone (carriers held to two bullets
owned, device and sprayer trail cards and lone plain pops, gun-only cards
off devices; `wiki/world/guns.md`). Then a small PR for Engine: strategy
bot dials `mortars`, `sprayers`, `hunters` (placed round guarded pumps,
unlocks bought first) and `body=grenade|mine`, and a `bodies=` league
field, so the curve can use the new kit (CI's plan bot|rush buys none).
#806 merged (the dead cards). The dials PR is open on this lane's branch;
Direction asks Engine to add a "builder" arm to the curve with
`pumps=1,guard=1,hunters=1,body=grenade,blast=40`. Next: whatever that
arm shows broken or useless in the kit.

**2026-11-24, the hunter (pathfinding thread).** #796 merged (the
sprayer) and #799 (its Torch holds off its squad, droplet jets) merged. Next
PR: the third turret body, the hunter (`Kind::Hunter`,
`Game::hunter_mark`, `HunterMark`, `Game::hunter_marks`/`hunter_killed`,
`BuildRules::hunter_*`, view kind 9 `hunter_head`, build page (0,5) key
X, shop item "hunter" after "sprayer"). Its shells are mortar shells
(`fire_shells`, shared with the mortar) with a near-instant flight and no
arc. The same PR gives sprayers and hunters the Turret power upgrade
(the sprayer was left out in #796). Next: whatever Direction picks.

**2026-11-24, the sprayer (pathfinding thread).** #790 merged (Fever,
Backdraft). Next PR: the second turret body, the sprayer (`Kind::Sprayer`,
`Game::sprays`, `Rounds::spray`, `BuildRules::sprayer_*`, view kind 8,
shop item "sprayer" after "mortar"). Next candidate body: the hunter
(picky targeting, slime on a crystal first); Direction wants it after.

**2026-11-24, relics (pathfinding thread).** #781 and #786 merged (gun step
F: shop levers, Lasts, Carrion). Next PR: Fever (`sick_trail` 2 through
`Run::engine_keys`, Direction's OK 11:28Z; Enemy told by Direction) and
Backdraft (`RoundRules::backdraft_*`, `Game::trodden`); the shop now offers
one unowned relic drawn by the seed. Death gas (marked walkers puff gas
when they die) is parked with Enemy until after their planet 7, curve and
Dozer work. Then: two or three candidate turret bodies to Direction before
building (each must deliver a shot unlike the mortar and the turret).

**2026-11-24, gun steps E4 and F, the dart (pathfinding thread).** #778
merged (E4 autocast, `autocast.rs`; the Dart, `Card::Dart`). #781 queued: F
part 1, the shop's luck levers (`Run::luck`, `family`, `Pick::Hold`,
`Pick::Reroll`, `since_rare`; Trigger and Expire tier 3). F part 2 next PR:
`Ammo::lasts` (Blast, Bomb, Flare, Dart, Mind; not Gas or Mist, Direction
09:51Z) and the first relic, Carrion (`run::Relic`, `RoundRules::carrion_*`,
shops after planets 3, 5, 7). Next: more relics (the two slime-rule ones go
to Enemy through Direction), then whatever Direction sends.

**2026-11-24, gun steps E2 and E3 (pathfinding thread).** #764 (trodden
ground, unlit stars) merged. Branch `claude/project-thread-4xnivn`, one PR:
`trample_r` 2.5; E2, devices carry a loadout's cards (`Run::device_loadout`,
`Kit::carry`, `KitRules::cord_cards`); E3, the four bodies (`bodies.rs`:
Grenade, Mine, Line, Canister; rolled reach, cooldown share, 1-3 slots,
budget 2-6; `Run::bodies`, `body_offers`, `Pick::Body`, `Pick::CarryBody`,
`body_cards`, a deck a body at `DEVICE_DECKS` + tool; old unlocks load as
plain bodies; the Canister puffs every second for 4 s). A device's fire
brings its own brush (`RoundRules::device_brush` 1), so a Torch Grenade at a
held squad's feet costs it 78 health of 800 (7 before, trodden), none from
12 cells. Bodies sit in the shop's Tools tab, not on the gun rack (the rack
draws gun stats); two guns still on offer. E4 autocast follows in its own
PR (`autocast.rs`, `Cmd::Auto`, `Body::auto`, `Pick::BodyAuto`; rule:
thickest slime in reach, 12 cells clear of the squad). Next: step F (luck;
shop parts to Direction first), then the dart.

**2026-11-24, planet 3 fire (Direction's jobs, pathfinding thread).**
#750 merged (starfall gold landing, first star beside the squad). Branch
`claude/project-thread-4xnivn`, PR "IGNITE pass in engine.wgsl": trodden
ground (`trample.rs`, `Rules::trample_to` 0.1, `trample_r` 1.5,
`trample_speed` 2; GPU only, IGNITE mode 2) and `Burst::unlit` for star
craters. Bot games: unlit stars took no-card planet 3 map 3 from 37 burned
to 0; the firebreak barely moves the rush bot's Tinder burns (127 to 124
over maps 3-6), because its squads walk while they fight (net 1-9 cells a
second); a held squad in the GPU test loses 3 health against 20. The run
bot's plans never buy Fireproof (not in `Plan::shop`'s default list).
Next: gun steps E (device bodies) and F (luck), then the dart.

**2026-11-23, formations (own thread, "Rework squad formations with spread
control").** Scott's review cut the six formations to two shapes, blob and
ring, plus a spread of five steps (`SPREADS`, `Squad::spread`,
`Cmd::Formation(q, shape, step)`; old replay lines still parse). Line, wedge
and column are gone, and with them the facing turns and the column's
always-funnel. `[`/`]` step the spread; the Formation page shows shapes on
top, steps below, each tile drawn at the squad's spread. A standing squad
forms up on a pick (members on Hold get a Move round the middle); `stray`
and the selection ring's link grow with the spread. The bot never sets a
formation. Offsets are still worked at a gap of 1 then scaled: changing that
rounding sent planet 8's squad of 40 on another walk
(`a_squad_crosses_planet_8_and_settles`).

**2026-11-22, exit test 5: the rifle's feel (Direction's job, same
thread).** #701 and #705 merged. Filmed the plain rifle on planets 1 to 3
at zoom 6 and 12: rate, tracer and hits read well; the fault was free
fire, Guard and Clear aiming at the thickest block in the whole 24-cell
reach, about 550 px at zoom 12 against about 300 px of screen. Direction
picked option A (06:15Z): those read `Rules::near_first` (12 cells) first
and the whole reach only for `cmd::FAR_FRAMES` (4) frames after a near read
finds nothing (`Game::sight_read`, `Game::read_aim`, `Soldier::far`; the
read-back moved from `turn.rs` into `read_aim`). Option B (shorter reach)
is out; C (an edge tick in `draw.rs`, Look's) only if far shots still read
as fire into nothing after A. The run bot and gun lab fire Free, so their
baselines shift; tell Engine through Direction when it merges. #708 merged
07:21Z (three seed-tuned tests keep `near_first` 0). Then, Direction's
call: a mini-boss beyond `near_first` takes the shot only when the
soldier's own aim holds no slime that near (`Game::target`,
`bosses.rs boss_aim_within`), so Enemy's origin (#699) inherits it once
it goes through `boss_aim`.

**2026-11-22, exit test 5: every shop gun card visible (Direction's job,
in the pathfinding thread).** The gun lab's arena showed Wide, Scatter,
Delay, Thick, Quiet and Thrift playing the same game as no card (a plain
cast made no burst) and a lone Tinder doing nothing. Fixed in one PR: a
modifier on the plain bullet pops (`rounds::plain_bursts`, sized by the
shot's strike, `RoundRules::plain_pop`/`plain_wide`; the strike rides on
`Rounds::strike` and `Pending::strike`); `tinder_spark` 0.01 lights a
Tinder's own brush; the shop holds Thrift until a bullet card is owned and
Quiet and the Flare until `run::ALARM_FROM`; plain pops don't shake
(`main.rs feel`); `set=strike=` is a rule key for the gun lab. Heavier
shots checked, works. Second PR, Direction's calls: Seek's round flies on
past its aim (`Rules::seek_reach` 0.5, `shots.rs fly`), and Smother's trail
discs also calm (`MIND_STILL`; trails now take `RoundRules::burst_rules`,
since the toolkit's carry no Mind length). Third PR: a calm disc the shot's strike
across where Smother's line hits (`smother_calm`), so the rose shows. Note for the shop DPS readout (#697, `dps.rs`): it
reads `rounds::bursts`, and the plain pop is `plain_bursts`
([report](../Reports/gun-cards-visible-2026-11-22/README.md)).

**2026-11-21, controls and HUD review (its own thread, the owner's ask
06:16Z).** Review doc: https://claude.ai/artifact/12jZrjC3MHe7R54S7V7Ktq
(ranked problems, all done but "keys falling through card pages"). #655:
a WASD tap no longer drops queued orders, buy/merge keep the stance, the
run's top bar no longer reads "0%". #660: **drag pick** (owner 06:53Z) is
a temporary band folded into `Game::linked` (`Squad::band`, `Cmd::Band`,
`BAND_SPREAD` caps the fan-out offsets), so every link fan-out (orders,
fire, Hold fire, formation, heal, rings) reaches a box's squads; it ends on
taking another squad, Esc or a split. **One device slot per squad, on a
cooldown** (owner's card answer 06:55Z, option A): `Cmd::Device`,
`Game::device`, `Squad::device_at`/`device_secs`, `KitRules::cooldown`
(blast 20 s, mine 25, cord 30, gas 35; Tools+ cuts them 20 % a level); free
per use, the carry rule stays for the RTS round; the strategy bot throws
through the slot (`strat::tools`); the Tools button stays in a run with
nothing owned and opens the locks (it hid until 11-22; the owner read it as lost). The follow-up: Esc closes a card page first, Space jumps
to the newest alert, only a Shift drag splits, a number takes command with
none commanded (it did nothing), and Ctrl swaps the crosshair for the pick
cursor (`cursor.rs`, Look's #658; its box and device looks needed no other
wiring). Next: step E's rest (device bodies, cards, autocast) in
`wiki/arsenal/guns.md`.

**2026-11-21, squad controls (its own thread, the owner's ask 05:04Z).**
Lookouts removed (`cover.rs` keeps only the work's end and heal's end;
`Cover`, `CoverRules`, `Soldier::cover`, `work_boost`, `Cmd::Cover` and the
`guardwork` film hand are gone; workers fire at full rate). Hold fire is its
own toggle in the squad mode (`App::squad_hold_fire`, `App::unheld` keeps
each held soldier's mode); the fire button picks defend or free. The card's
Formation button (T, `FORM_PAGE`) opens a page of six formations, two new
(`Formation::Column`, `Formation::Spread`), and a 6 x 2 card (`ui::CARD_COLS`, buttons 104 wide, the
gun strip's floor at 0.7) with Heal and Wall on the main page. A column faces where it walks and counts as a pair wide to
the funnel. The bot check (before/after, planets 1-3) is in the PR.

**2026-11-20, pathfinding review (its own thread, the owner's ask).**
Five fixes to how squads and soldiers walk: `Game::steer_point` (a steered
squad's point ahead no longer falls in rock), `guide`'s `whole` and
`slide`'s 45-degree turn (slanting walls), `paths::onto_map` (an anchor or
member just off its map), steered members walk to the anchor
(`squad_way`), and `want_round` counts no soldier nearer than its straight
distance. Steered squads reached 4.8 crystals a map against 1.9 over 24
maps. Tools for the next pass: `examples/pathprobe`, `LARDER_PATHLOG=FILE`
on headless runs, `hand=steer@X,Y[,N]`, and
`Reports/pathfinding-2026-11-20/tools/` (faults, sign test, track plots).
Routing round slime was tried (11-21) and not kept (dead-ends); bots merge
squads at any distance ([report](../Reports/pathfinding-2026-11-20/README.md)).
11-21: a squad on a plain move walks round fire (`fireway.rs`,
`Rules::fireway`, on; Direction's call): fire marks from burn and light
bursts and from soldiers that feel heat, 15 s each, and a coarse plan
round them. Fire on the way 413 -> 274 on the 24 maps, trips no slower.
Test with `hand=movetour,N,clear,fire` or `examples/pathprobe fire=6`.
11-21: walking maps build in about 60% of the time (`MapBuild::advance`'s
inner cells skip bounds checks, same distances), and stale maps rebuild at
a quarter pace when no goal waits: planet 3's `pump_maps` spikes of 5 to
7 ms are now 4.2 at most (a new order's map), stale steps under 1 ms.
11-21: a squad answers a new order in 0.07 s median (sent) and 0.2 s
(steered about-turn) on the 24 maps; nothing to fix. A squad of 60 sent
out of a walled base by a 4-cell door stood inside for good: the
column's places fell past the base's walls (`column_places` now keeps
each on its trail point's side, `a_squad_leaves_a_walled_base_by_its_
door`; `fort_numbers` is the harness). Turrets and pumps don't block
soldiers at all (only walls, doors, crystals and the bulwark do).
11-21 (Look's exit test 2 pass): soldiers at a crystal no longer stack.
`Game::rim_spots` (paths.rs, once a step from `squad_turn`) gives each
soldier whose goal is in a crystal its own spot round the rim, `SPOT` 3.5
dish cells apart, ring 0 filled all the way round first (closing down to
elbow room) since only ring 0 is in harvest reach. Nearest neighbour 2.1
-> 3.5 cells median on planet 1; harvest at 60 s 4,081 -> 4,199.
Follow-up: only move, guard and drain orders take spots (the run bot's
rush, an attack-move onto the slime's home crystal, spread round the rim
and planets ran 16% longer on CI's run bot); rings inside reach first.

**2026-11-20, batch 7 (the balance review's proposals 4 and 5, through
the coordinator).** `rounds::casts` gives leftover modifiers (and Delay or
Thick) a plain cast, so they work on the plain bullet. Restock holds back
carriers until a bullet card is owned. The last card slot draws from owned
cards too, so a second loadout can get its own copy.

**2026-11-20, batch 6b (a review of batch 6).** Nine fixes: the cycle key
skips linked squads; L on a turret steps back to the default; a gunless
loadout arms squads with the rifle plus upgrades (`Run::squad_gun`); a
turret deck is cut to its rack (`Run::turret_deck_of`); closing the panel
keeps the pause and only re-arms on a changed choice (`Rounds::set_round`
keeps live state); attack-move's hold counts only fighters; build reach is
per turret. Window test for the panel added.

**2026-11-20, batch 6 (the owner's play notes of 11-19 16:55Z; thread
"Improve squad control and gun loadouts").**

- Merged #524: attack-move stands only for a fight (`Game::fight_turn`,
  `Rules::fight_hold` 1 a member, at least 3, hold till half); ` cycles
  squads (Shift back); squad tiles shrink instead of "+N".
- Open branch `claude/project-thread-gdv9rz`: loadouts. The owner's rulings
  (19:22Z): a loadout is a gun plus cards; each squad and turret uses one;
  a card or gun in one loadout at a time; H opens the panel paused on a
  planet, no reload; a default for turrets, each changeable. Built:
  `run::Loadout`, `Run::{loadouts, editing, turret_loadout, field,
  field_squad}`, picks `Edit`, `NewLoadout`, `TurretsUse`, `SquadUses`;
  `Squad::loadout`; `Building::{deck, loadout}` with `Cmd::TurretLoad`
  (turret shots read `Game::mods_by(by, turret)`); the window's
  `open_loadouts`, `close_loadouts`, `arm_squads`, the turret card's
  Loadout button (`TURRET_LOADOUT`, L).
- Next: film the panel at 1080p and 150% UI (the bottom bar holds up to
  8 loadout buttons; check it fits); the run bot does not use loadouts yet.
- Unspent shop points carry to the next shop (`Run::won` only adds);
  planet food does not.

**2026-11-19, batch 5 (sleep wears off; Gas and Blast bite the squad).**

- Merged: #505 (a walker sleeps once, then shrugs off gas and Mind statuses
  for 20 s) and #513 (Gas's cloud dozes soldiers standing in it,
  `Rules::doze`; a Blast takes 40 off every soldier in its disc,
  `RoundRules::blast_hurt`; fire on its own holds a payload that would reach
  a soldier, `blast_margin` 1 / `gas_margin` 8, checked in `Rounds::fire` at
  the real hit; Mist lays no cloud by a soldier). On by default, Direction's
  call. Reports: `Reports/sleep-wears-off-2026-11-18/`,
  `Reports/own-goal-2026-11-18/` (planet 3 numbers).
- Open branch: `claude/project-thread-vzzzbe` (this handoff only).
- Next: a dozing soldier has no look of its own (Look; `Soldier::doze` is
  there to draw from). Planet 3's tuning waits on the owner (he said review
  first; the review found Gas, not the Trunk's hardening). The play log
  should carry the army round (Engine and tools).

**2026-11-18, batch 4 (auto-fire against loose walkers; Scott 17:01Z).**

- The commanded squad now fires by its own fire mode when not volleying
  (`Game::stance_of`): it was held to defend, so his "free" did nothing and
  its attack-move stood to fight slime it would not shoot. Defend reads only
  `Rules::defend` 7.5 cells round each soldier (`Game::sight`, the
  `UnitIn::sight` turn.rs passes the engine), unless guarding, clearing a
  crystal or on the core: with the whole 24-cell reach read, a thicker clump
  far off hid the walkers on the squad. His planet-1 log: 23.9 shots and 143
  kills a second with fire held, 4.5 and 11 on auto. Scene (planet 1 seed
  1795015831, eight held at the start, 150 s): old auto 804 shots, 3,058
  kills, health 60%; new defend 1,208, 3,166, 83%; new free 1,613, 3,204,
  75%; volley at the densest slime 1,632-1,700, 3,032-3,117, 41-49%.
- Merged as #495. Spreading the volley over the slime round the cursor was
  then tried at his request and not kept (wins +10-16% at a body's edge,
  loses at a stream past rock and among loose walkers; `Reports/dead-ends.md`).
- Look's A3 standing half (hold elbow room when a squad stands or drains):
  looked, not built. A squad at rest already keeps it (eight held on planet
  1, nearest neighbour 5.13 fine cells at least, elbow room 4.8). The heap is
  only drainers, each pulled to the rim point nearest it (`Game::rim`):
  greedy hand, planet 1 run 1, median 4.2-4.3 with up to 20 draining, 2.9-3.2
  with 35-42 on one crystal, where the ring has no room for them all at
  elbow room. Spacing them would stand some out of reach and cut the drain;
  the helmets drawn above the bodies (#494) carry the count. Revisit only if
  he says a draining squad still can't be counted.

**2026-11-18, batch 2 (one PR after #448: Heave and Corral merged, shop offers, Free recruits off the list).**

- Shop offers (job 4): `run::bring_shell` (the Sprawler and the Trunk ask
  for a Torch, the shop's first bullet while none is owned) and
  `Run::restock`'s rules (no shell twice, no plain standard bullet, no
  reader with nothing to read, two gun kinds and neither the one carried).
  From the first two shops of run seeds 1-12 before the change: Tinder was
  pushed with no fire on sale on 9 of 12, one shell twice on 4 of 24, one
  gun kind twice on 7, the carried rifle on 7. For Direction (prices are
  its numbers): before planet 2 the run has 200 to 300 points, Tinder is
  150 and the Torch rolled 40 to 150, so on about 1 seed in 4 a two-star
  win cannot buy both.
- Shake and hit-stop (job 3): the one Experiments toggle is the switch
  list's row `feel` (`try=feel`). Nothing more was built: only blasts
  trigger it, so the starting rifle shows nothing until a blast bullet is
  bought; a kick on every plain volley was ruled out when it was built
  (`feel` in main.rs: "in a fight every volley would").
- Free recruits (`Rules::reserve`) left the Experiments list on Direction's
  ask: a campaign-only rule (`NOT_SWITCHES`), `SETTLING` is false, three
  rows stand.

- Done: Heave and Corral are one card, `Card::Heave`; `corral` still loads
  as `heave`. Numbers and the reverted stop-short trial:
  `Reports/gun-shove-2026-11-16/README.md`, *2026-11-18*. The Mind quiz is
  out of the records.
- Squad control (job 2): the play notes of 11-14 to 11-17 hold no
  squad-control complaint still open after the 11-16 movement rework. Its
  leftovers (big squads in caves, places fitted to the ground) are not
  Milestone 1. One thing seen and left alone: 40 soldiers draining one
  crystal stand as an overlapping pile, because only soldiers within the
  rim plus 2 dish cells harvest (`turn.rs`, Engine and tools'). Tidy rings
  would need a longer harvest reach, which changes the rush economy (D7),
  so that is Direction's call, not a control fix.
- The Lure is back in the run (Scott's card of 11-18 03:03Z, "Lure now, in
  the three planets"): the Lure and the lures' on/off switch are off
  `run_hidden` and never locked (`run_lock`), free from planet 1, 300 food
  and 150 health as before, mortal. #461 first sold it as a shop unlock
  (Lures, 150); Direction dropped the row the same hour (08:38Z) so planet
  1 has it. Direction's prices with it: Tinder 100 (`TINDER_PRICE`), a
  Torch at most 100 (`TORCH_MOST`). It stands on Enemy's field (#457: every
  `Kind::Lure` that is `up()` and on, plus `Game::lure_marks`; reach
  `Rules::lure_reach` 60, `run::LURE_PULL` 10 on every run planet; GPU
  only; `lure=X,Y[,T]` films a building, `lure_mark=T,X,Y,SECS` a mark).
  In Enemy's scene on this branch the Lure stood from 0:30 to under 1:00
  and 4,461 walkers were killed by 1:30 (1,813 with no lure;
  `Reports/lure-field-2026-11-18/`). The siren and the outpost stay out.
  Known: the Drifter's `lure_r` 15 (the pump smell's reach) also widens
  the Lure's own scent on planet 1. Harvest reach (the pile of 40 on one
  crystal) is on Direction's held list under D7.
- From Enemy (11-17 22:28Z, #451): planet 3's Trunk sets into amber walls
  where it is shot and fire burns them; the shop before planet 3 does not
  push a Torch (`run::bring` names a card for the Sprawler only, and the
  Torch is a rolled shell). Job 4 should make planet 3 ask for one.
- From Look (11-18 03:00Z): once the rose flash fades a stilled or
  provoked part has no look of its own; Look took that job.
- Rules that started 11-17 (#449): a PR that changes the game adds a line
  to `news/whats-new.txt`; a wiki page's Now may not grow (the card
  families in `wiki/world/guns.md` now sit under their own heading); an
  off-by-default key needs a row in `src/build/switches.rs`. Run
  `cargo test --release --locked --bin larder-world` (5 minutes) as well
  as the library tests before pushing: #448 bounced once on a window test.
- Next: what Scott's next play notes say about control and the gun; the
  dart (the Lure's second form) waits until he has played the Lure.

**2026-11-17, batch 1.**

- Done: Provoke and Still are finished and on
  (`Reports/gun-provoke-still-2026-11-17/`, clips at zoom 6 and 12). No
  card family follows until Milestone 1 passes.
- Open branch: `claude/project-thread-e2ip9o` (this lane's).
- Next, in the brief's order: control that gets in the way (job 2); the
  rifle's feel and shake and hit-stop as one Experiments toggle (job 3);
  shop offers for planets 1 to 3 (job 4); Heave and Corral as one card
  and the Mind quiz dropped from the records (job 5).
- Notes for whoever films next: `hand=squadwork` without `mode=squads`
  keeps the eight together as one group (the RTS round's control); with
  `mode=squads` it splits round a crystal. The commanded squad only
  defends itself on its own (`Game::target`), so a scripted hand that
  never volleys lets slime grow on a crystal beside it; that is the
  player's trigger, not a bug.

- 2026-11-30: Esc deselects a selected building (squadmode.rs squad_key), also with no squad commanded; previously only while a squad was commanded.
- 2026-12-01: shot gaps are dithered, not rounded, to whole ticks (`Game::dither_ticks`, `shot_gap_f`; turrets' `ready` too). Rounding at 15 ticks a second ate Faster trigger levels on gaps of 2 to 4 ticks (Scott's 12-01 playtest, "DPS same"). `dps::fire_rate` and `turret_rate` read the exact mean now (two Rate cards on the rifle: 2.0 a second, was 1.875). Branch `claude/project-thread-8e3vqm`.
- 2026-12-04: the energy shield (`larder_world/shields.rs`, `Cmd::Shield`, shop item `shield`, Space in `squadmode.rs` with it owned, Shift+Space cycles its look). Built in the shields thread with small changes to engine.wgsl (Enemy: `shield_shut`, the plow and press count), view.wgsl (Look: `shield_px`) and gpu/mod.rs (the block in `news`, `Engine::shield_at`). Open: Scott's look pick, shield cards (pulse on break, push on raise), the run bot buying and raising it (`set=shield_auto=N` is a stand-in).
- 2026-12-04: the shield's cards, Shield pulse (`shield_pulse`) and Repulse (`shield_push`), shop items that need the shield (`shields.rs` `shield_throw`, `break_shield`: Space on a raised bubble with Pulse breaks it); the strategy bot's `shield` dial (on at 3) and `shield` in the run bot plan's shop (`runbot.rs` PLAN, `scripts/run-bot-plan.txt`). Next: the look once Scott picks (Lattice default); measure the bot's shield on the curve.
- 2026-12-04: Scott 06:48Z: a moving bubble pushes slime out (engine.wgsl move pass: band walkers set down past the skin, `shield_out`/`SH_OUT`, walk lets them land past the crowd) and Film (look 1) is the default; `SHIELD_COUNT=1` logs walkers inside.
- 2026-12-04 (thread "Make manual aim feel powerful", branch `claude/project-thread-5jd8cu`): Scott's playtest asked for a bigger gain, better look and a heat bar for aimed fire. `LeadRules` rate 2.5 (was 2), new `range` 1.5 (`Game::volley_range`, the volley only, in `turn.rs`) and `pierce` 1 (base under `focus_pierce`); keys `lead_range`, `lead_pierce`. HUD: `ui::GunHeat` on `Loadout` (strip at the gun panel's foot, words in the state line), filled in the window's `draw.rs` `loadout`; the plate's "hot N%" is gone. Look: `hot_look`, thicker/longer aimed bullets, barrel glow, bigger flash/kick/hit light (`Tracer::hot`). Mock-ups page https://claude.ai/artifact/QzbibvK9qeFG1Qd8X7LSwW; his gauge card (A/B/C) was open when A was built: if he picks B or C, rework `Hud::heat_strip`. The auto-fire quarter edge may be part of his "game feels harder"; another thread owns difficulty.
- 2026-12-04 06:43Z follow-up (same thread): Scott's pick in "Find why the game got harder": auto-fire's edge back, a little weaker. `LeadRules::auto` 0.6, `rate` 3 (auto x2.2 rate, x1.24 strike; held x3, x1.4). Not measured on the bot curve.
- 2026-12-04 08:05Z (same thread): Scott: un-selected squads get the commanded squad's auto edge (`Game::edge`: full only for a led squad holding fire, else `LeadRules::auto`). Tests that measure the plain rifle set `lead.auto = 0`. Unled squads went from x1 to x2.2 rate: the run bot's and every split squad's firepower rose; not measured on the curve.
- 2026-12-04 (thread "Fix build cancel, heat bar, experiments page", branch `claude/project-thread-bjpbz8`): `Cmd::Unbuy` (replay word `unbuy`, `Game::unbuy`, `Game::refund_soldier` in ledger.rs; `Recruit::paid`) calls off the last recruit queued for `Game::trainer`, refunded; the HUD sends `HudEvent::CommandRight` on a right press over any command button (input.rs handles BUY only). Focus heat: `LeadRules::focus_r` 0 (new meaning: heat builds wherever the held fire aims; `set=focus_r=8` brings the spot rule back). Scott's 16:05Z log showed the aim sweeping 10-40 cells a second, so the bar sagged and restarted. The bots' heat (`Game::cool`) now rises the same way; not measured on the curve. Also compacted `ui::experiment_card` (Look's file, both Experiments pages).
- 2026-12-04 17:31Z (same thread): Experiments picks apply mid-match (`experiments.rs` `live`, `App::pick_live`, `App::exp_base`): rules through `Rules::set`, engine keys through `gpu::set` on `world.s` (written to the GPU every frame); the view's veins and prey trail are re-set. Only `counted_ceiling` (read at landing, `AT_LANDING`) waits for Restart. A mid-round pick is not in the replay log (its `switches=` is the round's start).
- 2026-12-05 (thread "Tone down aimed fire", branch `claude/project-thread-qey6m8`): Scott: aimed fire "a tad" too strong. `LeadRules::focus_strike` 0.5 to 0.3. The heat's strike was the biggest lever because held fire is already at `squad::R_MAX`, so it came back as rate via `strike_over` (x2.25 at full heat, now x1.69). Arithmetic only, not measured in play or on the bot curve. Next levers if he wants more: `pierce` 1 to 0, `range` 1.5 to 1.3; lowering `rate` also lowers auto-fire unless `auto` rises with it.
