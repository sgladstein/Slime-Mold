# Enemy lane

State first, kept current after every merged batch; the brief the lane was
given on 2026-11-17 is below it, unchanged.

## Backlog: the Slime fights lane (from 2026-12-10)

Since Scott's card "Yes, five lanes as written" (12-10 21:32Z) this file is
the handoff of the **Slime fights** lane: the thread "Find what makes slime
fights fun", with the Lab folded in. Its brief is
`/mnt/project-files/lane-briefs/2026-12-10/slime-fights.md` (read
`00-all-lanes.md` there first); the plan is
`Reports/roadmap-2026-12-10/README.md`. The lane is never renamed to an ask
and never resolves itself. It pulls work from the top of this list:

0. **The slime's spread** (Scott 12-11 07:28Z, top priority: "the slime still gets
   to every crystal almost immediately"; pass line about half the crystals
   untouched at 1:00 with attacks as strong). The slow front is on the
   Drifter (#1319, `DRIFTER_KEYS`) and the Sprawler (`SPRAWLER_KEYS`, its
   tubes at 1.0 not 1.5, food 2.5): fresh-ground `step` 0.05 with `step_by`
   0.95:1 and `trail_scale` 0.02; `fresh_near` 100 keeps the tube's pace
   near the squad and for attackers (engine.wgsl's `sense`); more food
   (`spring_auto`) because a slower slime carries less food and bites
   softer. The Trunk (steps 3 and 4) keeps today's pace: the slow front
   starves its springs (0.16-0.51x lost on step 3). The Swarmer (steps 5-6)
   has the Drifter's keys with food 3.5 since 12-24 (lab #1437, ledger
   row), the Sleeper (step 9) the same since 12-25 (lab #1442). The
   Sporer (steps 7-8) keeps its pace: every slow version cut its toll about
   5x (dead ends), and so does the Grudge (10-11, 74 -> 13 on step 11; dead
   ends). The Dozer (12) raids on a timer too and is untried. Item 0 is done
   for the slimes that attack from their body: league depth N plays the tier nearest
   the run's curve at step N (`curve_depth`), so depth 4 is the Trunk, not
   `LADDER[3]`. Lab #1313 closed; report `Reports/slime-spread-2026-12-11/`.
   The near-squad test loops over the units per walker: Engine times it on
   the 1070.
1. **Level seams**: on since 12-11 (`level_mix` 0.01, `Settings`; a
   walker off a levelled crystal takes a random neighbour cell's level,
   marked by `breed` in `gdep`'s sixth block, index 5, and cleared in `trail`). Lab #1284
   closed; numbers in `research/slime-model/predictions.md` (12-11 00:08Z).
   0.03 makes steps 2-3 easier (0.6x soldiers lost): don't raise it
   without a batch. Look may widen its level averaging now.
2. **A tell for each front** (Drifter, Sprawler, Trunk): Look's #1282 draws
   the muster's 0.80-0.90 core (germ block 6) and blocks 7-9 (calls, mass,
   go call) as heat and glow, read as 0..1. Tell Look before changing
   `muster_q` (0.9) or those ranges. The field dumps it was tuned on:
   `/mnt/project-files/look-lane/front-dumps-2026-12-10/` (lab
   `LAB_GERMDUMP`). The Trunk's (12-11): its amber's charge now spreads
   through the amber (`amber_spread` 0.5, below), so the shot amber heats as
   a body for some seconds before it springs; Look draws that heat on the
   set cells (its amber skin, from about 0.3 to 0.75 of the muster), landing
   after this. Not a tell: the slower charge alone (#1303, dead ends).
3. **The Swarmer's front** (steps 5-6): on since 12-11 as the Drifter's
   muster (`Rules::front` 60 in `SWARMER_RULES`; the Dozer keeps the raids
   in `DOZER_RULES`). Lab #1321 (closed; `Reports/phase3-swarmer-2026-12-11/`):
   in band on both steps. Its own character ("from far off") landed 12-16:
   `hold_margin` 35 at the usual x4 in `SWARMER_KEYS` (lab #1386 batches 2-3:
   step 5 87 and 33 fell against 54 and 34, step 6 42 against 40, a map lost
   on two runs of each; x6 from the margin 10, 183 and 5 maps lost, out).
   The corner rule (item 4) fires on 1 Swarmer map of 16 inside 300 s
   (its share left stays 0.8-0.9): not added; its last stand stays its end.
   Its timed waves are off since 12-16 (`("wave", 0.0)` in `SWARMER_RULES`;
   lab #1387, steps 5-6 x 24 maps: 80 fell against 76, maps lost 2 against 1).
   Scripted attacks left: the Dozer's raids, the timed
   waves on steps 3-4 (Trunk) and 7-8, 10-12, and every slime's last stand.
   The Trunk keeps its timed waves (12-16, lab #1390, 300 s a map, today vs
   `wave=0`): step 3 x 16 maps 70 against 63 fell (12 maps the same game:
   they rarely fire there), step 4 x 8 maps 53 against 85 (seed 4: 0 against
   19), maps lost 1 against 3 together. Out of the land band on step 4. The tell is Look's front glow
   (lunging walkers stream pink across the map); its counter is a kill
   zone (turrets, walls), today's buys. Arms on steps 5-6 strip the plan's
   opening look-ahead (#1316): it costs minutes a game second on runners.
4. **Planets end on a peak** (week 2): the cornered remnant fights back
   (his 12-06 note: "most of the game having the same feeling clearing out
   area after area"). Scott, 12-11 20:12Z: the slime must not kill itself
   by starving, nor throw itself at a squad that is not attacking. Lab
   #1324, two batches: `Rules::front_corner` (the front's muster and go
   line quicken with the share the squad cut away). From the peak on it
   moved the whole game (planet 1 lost 3-4 maps of 8); from a quarter
   (`front_corner_onset` 0.25) planet 1's last stretch sends waves on 7
   of 7 maps (1 today), 55 vs 49 soldiers fell over 8 maps, planets 2-3
   as today. It missed the land line by one map (fell after the quarter
   on 3 of 7, asked 4). On planets 1-4 (Drifter, Sprawler, Trunk) since
   12-15 (#1329), landed on its card's recommended option after the card
   sat unanswered from 12-11 22:20Z; not the Swarmer (its own last stand),
   untried. If he picks "planet 1 only", take the three keys out of
   `SPRAWLER_RULES` and `TRUNK_RULES`; if "drop", revert #1329 and add a
   dead-ends line (from the peak on it moved the whole game).
   **The peak forgets starved walkers** (#1327, 12-11, his Adis losses):
   `Game::peak` drops by the walkers the slime starves (`check_broken`),
   so the late threats (strikers 0.6, fruit, the late wave 0.4, the last
   stand 0.25, the stand) count only the squad's cut. Hunger counts in
   10 s blocks (`HungerBlock`), and only when it outnumbers the block's
   kills with no pump up and no germ loose (Engine's review: pumps,
   drains and the germ starve slime too, and that is the squad's cut).
   The landing that starved itself (Hard picks, the Sporer, the Grudge)
   is Direction's #1331 (pip_size, tier_size) from this lane's census.
   The Swarmer's front on Hard (12-12, lab #1340): stays; Hard steps 5-6
   games swing more between runs of one build than the front's whole toll.
5. **The Sporer's front: landed 12-16** at half the charge (`lunge_haste` 2,
   the Grudge's lesson) with the Sleeper's smell muster (lab #1394: step 7
   166 against 134 fell, step 8 158 against 155, 16 maps each, waves on 29
   of 32). The x4 history below stays for the record. Was: a dead end for
   now (12-15), steps 7-8 keeping their raids. Lab #1376 (closed; six Arms batches, step 7 x 8 seeds x
   300 s, 16 shards of about 1-2 games, 30-60 min a batch; reader
   `research/slime-model/sporer_read.py` on its branch). Today: 41-45
   soldiers fell over 8 maps, 1 lost, 12-15 pumps lost (step 8: 43, 2).
   The Drifter's muster barely fires on the Sporer (waves on 1 map of 8);
   the Sprawler's smell muster (`muster_smell` 10-20, `mass_go` 0.5-1)
   waves on 7-8 maps from 0:30, pumps 15-22 by scent alone, but 73-97
   fell (step 8 82-90). The cause is not the front: with the raids off
   the strikers kill more (front, no waves: 66-68); with the strikers off
   too, today 55 and that front 78. `front_no_cond` (the front's walkers
   never condense) did not help (73), so it was not kept. Scott's card
   (12-15 ~20:00Z) on landing it anyway is open; the recommended option
   (keep raids, Sleeper next) is taken. "The raids keep the strikers
   down" rests on 8-map batches whose control moved 41-55 between
   batches (strikers off made today worse, 55): read it as noise until a
   16-map paired batch shows it. A Sporer front retry needs that first.
6. **The Sleeper's front: landed 12-15** (#1380): `SLEEPER_RULES` front
   60 and the smell muster in `SLEEPER_KEYS` (`muster_smell` 10 over 150,
   `mass_go` 1, the Sprawler's other front keys). Lab batches on #1380 (Arms 49650346614, 49661263335):
   step 9 x 16 seeds, 56 fell against 51, 2 maps lost each, waves on all
   16 maps. Its timed waves are off since 12-16 (`("wave", 0.0)` in
   `SLEEPER_RULES`; lab #1383 batch 2: 33 fell against 39 on 8 maps).
   The retire-list census (lab #1383 batch 1, Arms 49685677775, today's
   game steps 1-6 and 10-12, falls credited to the nearest live attack):
   timed waves 26%, strikers 20%, fronts 20%, surges 9%, raids 3%, none
   19%. Waves off elsewhere (lab #1383 batch 2, 8 maps a step): step 4
   48 against 43, step 5 64 against 21, step 6 67 against 46. That read as
   "the scripted attacks hold the later strikers down"; **it did not hold
   up (12-16, lab #1384, Arms 49717174501)**. On 8 fresh seeds a step
   (7-14) no strikers were credited with a fall in either arm: step 5 10
   against 21 (2 maps worse, 1 better), step 6 31 against 38 (1 worse, 2
   better). Over all 16 seeds a step: step 5 6 worse, 2 better (sign test
   p 0.29), step 6 5 worse, 4 better (p 1.0). Batch 2's two big step 5
   maps replay locally (lavapipe, same build, both arms) as 0 against 0
   (seed 5: no timed wave fired at all, so both arms played one game, and
   GitHub's 26 striker deaths were run-to-run chance) and 9 against 8
   (seed 2, GitHub 3 against 21). Timed waves fire rarely on steps 5-6
   (on seed 2 the arms part only at 2:00), so turning them off moves
   little; the totals swing on one or two maps. The Swarmer keeps them
   for now (step 5 fresh seeds 10 against 21 is outside the land band's
   "within 8"); retiring them is a small, undoable call for later, not a
   finding about strikers. Scott's card (12-16 ~02:05Z) was closed on its
   recommended option (Sleeper's waves off, #1383 merged 12-16).
7. The Grudge's and Dozer's fronts. 300 s games on steps 10-12 take 10-20
   min on GitHub (one game a runner, 16 runners), so these labs run on
   GitHub after all; the PC is only for whole planets. **The Grudge
   (steps 10-11) landed 12-16 and came out 12-23** (whole planets cost the bot:
   sweeps 51026819209/51026824117 and 51109267617/51109272011, 6 won against
   13 without it, 7 of 7 differing games to the raids; lesson: a front that
   passes the 300 s lab needs a whole-planet sweep, steps x pips x seeds,
   before landing). Lab #1392, four batches: `front` 60 with
   `lunge_haste` 2. At x4 every front was 1.8-2.5x as deadly (98-144 fell
   against 53-68, 3-7 maps lost; smell muster, softer bites, later waves
   all no better); at x2 52 against 73, then 195 against 174 on 16 fresh
   maps (steps 10-11), waves on 20 of 24 maps. Its timed waves stay. The
   same slow charge on the Sporer (steps 7-8): landed 12-16 (item 5).
   **The Dozer keeps its raids** (12-16, lab #1398, step 12, 300 s, games
   10-68 min on GitHub: give the lab's shards 100 min, one game a shard):
   the Drifter's muster at x2 fell 84 against 33 on the same 5 maps; the
   Sleeper's smell muster at x2 133 against 48 on 8 maps, maps lost 5
   against 1. Dead end (`Reports/dead-ends.md`). Every front is now tried;
   NEXT: the Swarmer's gentler far charge is landed, so the open items are
   Look's tells and Squad's counters for the fronts, and the 1070 drift
   lead (Engine's pass probe).

**The 1070 repeat drift in `born`** (12-17, Engine's pass probe f3: 5:3
Hard, tick 816, only walker slots' dense words differing): a newborn's own
thread read `lives(b)` while its parent's thread was writing its `spec`, so
whether it ran `level_vote` (and rewrote its grade) followed thread order.
Newborns now skip the vote in their birth step (`icell[child_of(k)]`).
Engine re-runs the 1070 repeat pair after it merges.

**Whole-planet checks** (12-22/23, after the Grudge's front came out,
#1426): today's main against a branch set back to Dec 14 (soft-lock
sweeps, whole planets, all pips). The Sporer's front (steps 7-8, seeds
1-4): 13 won against 11, noise. The Swarmer's far hold with its waves off
(steps 5-6, seeds 1-6, runs 51222923940/51222927384): of the games with an
outcome on both sides, 1 differs (today won). The Sleeper's front (step 9,
seeds 1-6): 2 differ, both to the raids (p 0.5). All stay. A new front gets
this check before it lands.

**Step 12's early Sapper** (12-23/24): step 12 Fair lost every seed tried
on main; a mini-boss formed at 0:26 and bit at 0:46. The first mini-boss
now comes at 60 s on every planet (`BossRules::for_curve`, was 60 -> 30 s).
Numbers in the ledger row: 300 s lab fell 88 -> 19, whole planets 4 longer
1 shorter, steps 1-3 6/9 -> 7/9. Step 12 Fair still loses about half its
seeds at 10-30 min: the next lever is what kills the squad there (the
Dozer's raids, later mini-bosses), not the opening.

**The Sleeper gathers in sight** (12-27): `hold_margin` 0 (the ring at the
guns' reach; #1457's 25 put it off screen, Look's film still showed about
4 s). Step 9 x 8: fell 45 -> 62. Slower lunges bite too little (11, 24).
**The Sprawler smells from 10** (12-27, Direction: 2 Fair seed 4 wiped at
55 s by front bites): `muster_smell` 10, not 20. Step 2 x 8: lost 4 -> 1.
**The far-hunting pinwheel** (01-02): on Fair 7 seed 6 and Fair 9 seed 6 a pinwheel forms 437-440 cells off and hunts a small squad down (play log /home/claude/work/f9s6 gone with the container; replay `league=9:6:300:fair`). Tried and dead: scaling its draw by army size, `boss_life` 60, a longer Sleeper hold (`mass_go` 2-3). Next idea: a boss hunts only prey within some distance of where it formed.

**The Sleeper's ring and march back to default** (01-01): `hold_margin` 10 and `muster_haste` 2 again (#1463's ring 0 and #1467's quarter-pace march cost Fair 9 seeds 2 and 3, Engine's bisect #1484; my 12-30 revert check had #1471's Torch masking it). Whole planets Fair 9 lost 3 -> 2. `wake_chance` 0.1 stays. If Look wants the hold seen at zoom 6 again, find a tell that doesn't move the ring. The Sapper scaled harder by army (`boss_sapper_army` 3) changed no whole-planet wins: dead end.

**Only the squad's cut corners a slime** (12-30): `Rules::late_cut` 1 (`late` used raw size / peak; the Sporer fell to a third by 0:30 by sporing and was cornered all planet). Whole planets: step 7 won -1, step 8 +1, losses later on 6 of 7. Next: why step 7 Fair still loses 3-4 of 6 early (86-340 s). Checked 12-30 for Direction's 12-29 curve slide (steps 7-11): putting back the old Sporer waves and Sleeper keys (commit 45b2f5674; sweeps 52715482944 main vs 52715486057) played the same games on steps 7-8 and 10-11 and won one more on step 9 (Fair seed 2); the step 7-8 slide was Squad's #1471 Torch. Pinwheel army scaling: no help (dead end).

**The Sapper hunts armies** (12-29): `BossRules::sapper_army` 1 scales the Sapper's draw weight by `army_scale` (strikers' few 8 .. full 24). Whole planets: +5 games won, 1 extra loss on step 12. GOTCHA: a whole-planet sweep plays the commit's defaults, so turn a rule on by default in the swept commit (the first sweep compared identical games). Step 8 Fair still loses 4 of 6 on main for other reasons (seeds 1, 3, 4, 6 at 64-211 s): the next thing to look at.

**The Sleeper's crust wakes by chance** (12-28): engine key `wake_chance` (0.1 in `SLEEPER_KEYS`), from Look's film of the hold: the alarm relay woke the 8 neighbours each step, so the crust woke in hard squares. Also found: the Sleeper's whole body (13,600) turns marcher at once 570 cells off and every marcher fills the mass field, so it lunges where it gathers; a `hold_ring` key (lay mass only near the ring; branch commit 2243f2e88, not landed) made it march for real but cut losses 46 -> 10-14 (too easy alone; pair with a stronger lunge if tried again). The 2:12 mass in Look's films was the pinwheel. Buried Sapper size lab (arms 52244908586, steps 8 and 12 x 8): a small seed or no burrow changed almost nothing; it dives in few games (only step 8 seed 3 saved by no burrow). Pinwheel `roll_every` 16: passed the 600 s lab, failed whole planets (step 12 lost 2 -> 4 of 6; dead end). Next: a later first Sapper on step 8 and the Hard Trunk planets (Squad: the Sapper is the one killer on Fair 8, 10, 12 and Hard 3-4).

**The Dozer has no raid clock** (12-28): `raid_every` 0 in `DOZER_RULES`, the last timed attack among the tiers (the owner's 12-04 ruling). It attacks when woken (surge) and in its last stand. Lab 52060871406 (step 12 x 7 x 900 s) fell 262 -> 209, lost 1 -> 0; whole-planet sweeps a wash (4 lost each, 4 open at the 6-hour cut). Step 12's killers are now the buried Sapper and the pinwheels (labs 52244908586, 52184170554).

**The Sleeper marches slowly** (12-27): `muster_haste` 0.5 (was 2), the
same bite (fell 46 -> 46 on step 9 x 7). Look re-films it.
**The buried Sapper: pace and rise point are dead ends** (12-27): on step 8
seed 3 it forms with 546, burrows about 22 units a second and wipes 9 at
full hp in 2 s. `boss_burrow` 2 / 1.5 only delay it (68 -> 76 / 95 s),
`boss_burrow_near` 12 / 20 lose at 73 s, Engine's walk-off loses at either
pace. The counter is the Blast shake (#1454); Squad tests Blast plans.

**The front's holders' centre** (12-26, for Squad's Sleeper buy):
`FrontNow::hold_at`, the centre of the walkers marching to or holding on
the ring (wstat 24-25). A blow there thins the mass the charge waits on.

**The buried Sapper's counter** (12-25/26, Direction's ask after Squad's
step 12 finding): a blast, burn or crater on its way in a second shakes a
buried Sapper up where it is (`Game::shaken`, `SHAKEN_KEEP` 0.5, no
eruption), and it presses the plants over its way (`BURROW_TROD`). The GPU
world keeps the second's hit discs (`World::take_hits`, `HITS_KEPT`). Squad
builds the buy that aims at the dome; the bot doesn't yet. The Sporer's
timed waves are off (`SPORER_RULES` wave 0; they never fired: lab #1450,
whole planets 0 of 33 differ). Scripted attacks left: the Dozer's and the
Grudge's raids, the Trunk's timed waves, every slime's last stand.

Steps 7-12 get soft-lock and landing fixes only until their fronts land.

Lessons from 12-11 to 12-15:
- Don't wait on a card for a choice that can be undone: land the
  recommended option, say so, and move to the next item (this lane sat
  idle 12-12 to 12-15 on one).
- GitHub games repeat exactly on Fair steps 1-2 only. The Trunk's differ
  batch to batch, and Hard steps 5-6 swing more between two runs of one
  build (93 and 146 soldiers over 8 maps) than a front's whole toll: use
  16+ maps or repeat the control there.
- Steps 5-6 too (12-16, #1384): one map can swing 0 to 26 fell between
  two GitHub runs of one game. Read a difference as a finding only paired
  by seed over 16 maps with a sign test, and replay the outlier maps
  locally before building a story on them.
- Arms takes a pip through the seconds field: `ARM DEPTH SEED 300:hard`
  runs `league=DEPTH:SEED:300:hard`. Some seeds have no Hard planet at a
  step (step 5: seeds 2 and 7; step 6: 1, 7 and 1796057728).
- Landing census (lab #1328's reader `research/landing_census_read.py` on
  its branch): `look` with `hand=idle`, `set=wipe_ends=0
  set=soldier_cost=0` so a wiped squad doesn't end the game.

Not the Sprawler's counter from the slime's side (12-10, two lab batches,
`Reports/dead-ends.md`): fire spending its muster, or running along its
threads. Its counter is Squad and arsenal's (their #1274).

**A front lands with:** a tell he can see at zoom 6-12 or hear off-screen;
a counter he can buy (Squad and arsenal); a lab test with a two-sided band
(the bot's soldier losses on that step stay near today's); and the bot's
numbers on steps 1-3 before and after, same seeds, plus a line in
Direction's difficulty ledger (his card "Land as they pass, with numbers",
12-10 21:32Z). Research: a pass line first, then two lab batches or two days
a mechanism, then land or a `Reports/dead-ends.md` line; a front still in the
lab after three days gets a card, not a third variant.

**Landed so far:** the Drifter's biting front (#1251) and comeback waves
(#1261), the Sprawler's strikes (#1267), the Trunk's amber springs (#1271,
merged 12-10 22:03Z), the Swarmer's waves (12-11).

## The biting front (2026-12-09, the thread "Find what makes slime fights fun")

Scott (12-04 19:02Z: new slime behaviours from fields and local rules only,
no clocks; 12-07: waves and lunges, per slime type; 12-08 22:02Z: after
births, "move onto attaks"). The Drifter (planet 1) attacks from its own body
in place of the raid timer (`Rules::front` 60, its `does_to_you` row; 0
everywhere else). Engine (`Settings::muster` and its dials, engine.wgsl's
Params "The biting front"): a fed walker that cannot bud marks its cell
(`gdep` block 5), the marks spread and fade into the muster (germ block 7);
over `muster_q` 0.9 fed walkers fire (Mind kind `MIND_MARCH` 6), a call
(block 8) fires the ripe patch at once; they march to a ring `hold_margin`
cells past the nearest unit's sight and hold; holders fill the mass (block 9)
and over `mass_go` 1 they lunge (`MIND_LUNGE` 7, block 10 the go call) for 10
s at x4, passing through the body (`LUMP_CROWD`), each biting as 1 +
round(4 x its energy) through the lumps' bite passes (`lunge_bites`). The
count pass puts walkers lunging, their cell sums and the marching in
`wstat[20..24]` (the grid moved to word 24). Game: `front.rs`
(`time_front` writes the dial and reads the waves; a wave past its most goes
to `Raids::ends` as a met raid, so a beaten wave drops a core), `raids.rs`
skips the clock while `front_on` (the last stand stays), sound groans on a
wave, play log `front t= most= at=`, headless `  front N at t`. Experiments
"Slime attacks: raid timer" (`set=front=0`). Lab: four rounds on draft PR
#1244 (never merged), `Reports/attacks-waves-2026-12-09/`. Known: waves come
about every 150 s (the muster's fill time; not yet faster late), and the
lunges cost the slime about two fifths of its size by 10:00 against raids.
Off on other slimes: the planet 2 Sprawler never mustered in the lab (its
strikes below).

**Comeback waves** (12-09 20:08Z, Scott's card "Land the comeback waves",
roadmap phase 1's A1): `Settings::muster_dread` 6 (`muster_dread_half` 1;
written 0 where the front is off): a cell holding any walker lays the
muster's lay x 6 x d / (d + 1) more, d its dread (the squad's kills, about
20 s), so a beaten wave comes back sooner. Lab on 12 fresh planet 1 maps:
waves a minute 0.30 -> 0.46, median gap 145 -> 85 s, soldiers fell 43 -> 70,
games lost 1 and 1 (`Reports/phase1-waves-2026-12-09/`, lab draft #1258).
Experiments "Slime attacks: no comeback" (`muster_dread=0`). Waves still do
not rise over a game; pumps drawing waves (A2) did little and was not built.
The front's centre was scaled twice until #1259.

**The Sprawler's strikes** (12-10, roadmap phase 3, first slime; Scott's card
"Yes, land them" 12-10 03:57Z, #1267): the Sprawler (planet 2) gets the front too
(`Rules::front` 100 in `SPRAWLER_RULES`) with its own tier keys
(`SPRAWLER_KEYS`, GPU only, `run::FRONT_KEYS`): `muster_smell` 20 /
`muster_smell_r` 150 (a cell holding a walker beside an empty cell lays the
muster x 20 x the nearest smelling unit's closeness; `smell_near` in
engine.wgsl), `muster_spread` 0 (kept on its cell, so a thread ripens by time
smelled), `muster_fed` 0.1 (fires from 0.1 of the birth line), `mass_spread`
0.1, `mass_go` 0.5, `call_keep` 0.8 (strikes go in local groups). Params:
the former pads `bud_pad0/1`, `front_pad0`, `front_pad3`. Lab (draft #1265,
never merged; `Reports/phase3-sprawler-2026-12-10/`): planet 2, 8 maps, 5 min:
bitten on 4 maps (today 0), 1 wipe, strikes 56-1,287 walkers from 2-3 places;
three maps get a strike at 0:25-0:29. Not landed: alarm burning the muster
(`muster_fire`, halved bites but shots lay alarm too). The planet 1 game
replays main exactly; planet 2 seed 4 replays the lab's arm exactly.

**The Trunk's amber springs together** (12-10, roadmap phase 3, second
slime; Scott's card "Yes, land them" 12-10 21:32Z, #1271): the Trunk
(planet 3) gets the front (`Rules::front` 15 in `TRUNK_RULES`), and its tier
keys `amber` 0.4 (each shot a set walker's armour takes lays 0.4 into its
cell's muster: `amber_blow` in `strike`, gdep4 bits 24-29), `amber_self` 1
(cells holding set walkers lay the front's lay too), `amber_q2` 0.3 (a set
walker springs when its cell passes `muster_q`, or when the call, which runs
only through cells holding set walkers, reaches it with 0.3), `call_keep`
0.8 and `muster_haste` 0 (nothing else musters or marches; the fed mark is
off with the amber). Springs are today's strikers; they count as the front's
lunge (`wstat[20..23]`), so a spring is a front line in the play log and a
beaten one drops a core. `set_spring` stays as the rings' sortie hold, and
is the whole spring again with the raid timer (front 0). Params grew one row
(1488 bytes). Lab #1269 (never merged; `Reports/phase3-trunk-2026-12-10/`):
batch 1 planet 3, 8 maps, 5 min: lost 3 maps and 69 soldiers against 5 and
107 with the 8 s hold. The port's test found that a cell a shot cut that
step kept its muster without the charge (`gone` in the field pass); fixed
(`amber_charge` in both branches) and measured again in batch 2.

**The amber charges as a body** (12-11, the Trunk's tell, item 2): the keys
are now `amber` 0.1, `amber_q2` 0.4, `amber_spread` 0.5 (in `trail`, a set
cell's muster goes half the way a step to the mean of the set cells beside
it; the amber row's spare word) and `call_keep` 0.6. On seed 1 the share of
amber at 0.5 or more climbs from 0.14 to 0.93 in the 14 s before the big
spring. Lab #1300 and #1305 (never merged), planet 3, 16 maps, 5 min, the
run bot: 115 soldiers lost and 2 maps against 100 and 2 before; with the
call at 0.8, 139 and 3 (the heat stays after a spring and the warm amber
kept joining it); half the amber a blow 0.58x, join 0.6 1.30x. Readers:
`research/slime-model/ttlift.py`, `ttamber.py`, `ttseries.py` and
the lab's `LAB_GERMSTEP` dump. Test `the_amber_charges_as_a_body`.

## The budding allowance (2026-12-08, the thread "Find what makes slime fights fun")

Scott (12-07 20:17Z "is there a way to make it so that births need food and
not room?", 12-08 22:02Z "finish this. If it doesn't work move onto
attaks"). With food setting the size, births are no longer one count for the
whole slime (`ceiling_pace` 0.5%/s + kills stick): each walker earns
`Rules::bud_allowance` (0.02) births a second into its cell's allowance (the
engine's germ fields' sixth block), which spreads like the trail and fades in
`bud_allowance_life` (5 s) while over 0; `breed` buds a parent only where it
is over 0; `born` counts each birth in `gdep`'s fourth block and `trail`
takes the count off (atomic, so two births on a cell both count; the lab's
float `-=` lost some). `time_ceiling` writes it each second through
`World::set_allowance` and skips the pace and kills stick while it is on;
the counted ceiling and the endless mode (no springs) keep them.
`set=bud_allowance=0` (Experiments, "Slime size rule: kills stick") gives
12-06's births. Test `a_kill_takes_its_share_of_births`. Report
`Reports/budding-allowance-2026-12-08/` (alarm gate failed first; rates and
lives tried). Next for the thread: attacks (raids drawn by pump smell, waves
or lunges per slime type in place of the surge clock).

## Kills stick (2026-12-06, the thread "Slime retakes cleared crystals")

Scott (06:12Z) gave up on planet 1 at 17:09: he clears one crystal and the
others have filled again. Cause: the pace cap (`ceiling_pace`, 11-29) is on
the living count, set once a second, so kills inside the second reopen room
and `breed` hands it to ready parents anywhere: from 6:26 on, 52,300 born
against 55,300 killed. Fix: `Rules::kills_stick` 1 (default) makes
`time_ceiling` call `World::set_birth_allowance(cap - living)`; the GPU
world sets `Settings::born_cap` = its born total (`wstat[16]`, as last read)
plus that, written into the springs row's spare word; `breed` stops at it.
`set=kills_stick=0` gives the old births (no row: the list is at
`MOST_OFF`; Engine's "Old slime" row may take it). Test
`a_kill_frees_no_birth_elsewhere`. Report `Reports/kills-stick-2026-12-06/`.
Dread held in his game (crystal 0 empty 200 s after clearing, 6 for 100 s);
raids on his pumps retook both. If planet 1 turns too easy, the knob is the
pace (how fast it regrows when left alone), not the stick.

## The Sprawler stays on its crystals (2026-12-05, thread "Stop the Sprawler starving off its crystals")

Scott (06:21Z): the Sprawler spends most of its time off its crystals and
starves. Cause: `thread_shuttle` with the springs' fed line `SPRING_FED`
0.3 sent every walker drinking on a crystal outward, so the landing body
left its crystal in 10-20 s. Fix in `sense` (engine.wgsl): a fed walker
shuttles only when `packed(here)`. Report
`Reports/sprawler-shuttle-2026-12-05/` (replays, slime alone on two maps,
the smell leash in dead-ends). Card sent with "shuttle off" as the other
pick; switch to `thread_shuttle` 0 in `SPRAWLER_KEYS` if he picks it.

## Thick slime kills trees (2026-12-04, from the trees thread, PR #1194)

Not this lane's build, but it runs in this lane's shader. PR #1194 (queued
12-04, from the trees thread: "Slime eats trees, trees shade the slime")
makes thick
slime kill trees: a leafy tree with 7 or more walkers on the 25 cells round
its trunk turns to a snag at 1.1% a plant step, about 6 s held. The
`treeburn` pass in `engine.wgsl` now runs whenever the planet has trees,
not only with fire. A snag counts as bare ground, so it hides no scent: a
soldier under a snag is smelled in full (the crown's cover, `Rules::canopy`
0.25, ends with the tree). Check that
PR's numbers before changing `treeburn`, the scent or the canopy.

## A lost crystal smells again slowly, then dread (2026-12-04/05, the thread "Slime retakes cleared crystals")

Scott (16:32Z): the slime is back on a crystal as soon as he clears it, and
the end drags. Cause: part two (#1040) made a lost crystal the far smell's
source at once, and the far smell is what calls a remnant back (its lean
is a gate at any range, not a speed; the scent's reach is only
logarithmic). His card
(18:06Z): silent 20 s, then up to full over 40 s. Merged as #1187
(12-04 19:40Z): `Ceiling::lost_for` (seconds since the
slime let a crystal go, soldiers there or not: his 19:06Z "the 20 seconds
starts right away, not after my soldiers leave"; the first build held it
at 0 while a soldier was in gun range), `ceiling::
far_gain`, `Rules::far_quiet` 20 / `far_ramp` 40 (0 and 0: as before).
`far_sources` labels each source crystal + 1; `raids::far_field_for` reads
each block's source off the finished field (big.rs stays frozen) and packs
it in the top byte; `World::set_far_field` / `set_far_gain` (GPU only:
`Engine::food_src`, pile word 11 `Pile::quiet`). engine.wgsl: the far lean
x `far_gain(here)`; specks don't descend toward, land on or pick
(`roam_pick`) a crystal at gain 0. The 3% break and the scent unchanged.
Tests `the_far_smell_knows_each_blocks_crystal`,
`a_lost_crystal_smells_again_slowly`,
`a_lost_crystal_is_quiet_20_s_from_the_let_go_with_soldiers_there_or_not`, GPU
`a_crystal_in_its_quiet_draws_no_slime`. Clearing test
(`LARDER_CLEAR=T:C:HOLD`, headless): `Reports/smell-return-2026-12-04/`.
The slime's hunt for soldiers (prey charge, hunt, surges down the units'
way) never reads the far smell, so soldiers on a quiet crystal are charged
as before (his 18:57Z). His 19:02Z ruling: new slime behaviours come
from the simulation (fields, local walker rules), never a CPU clock,
whole-slime switch or chosen target; today's ramp clock, the 3% break and
the birth pace cap are such CPU rules already. The maths-first review:
`Reports/smell-return-2026-12-04/ideas-from-the-maths.md` (a kill-laid
dread field: 1 the crystal's gain from its dread, replacing the clock; 2
no births where dread is high; 3 no eating there).

**Dread built (12-05, his card 06:34Z "Dread now (silence + salted
ground)", after his 06:04Z game: the home crystal retaken 10 s into the
ramp by 2,000 slime idling 70-140 cells away).** engine.wgsl: `dread_kill`
(strike, kill, firekill, readkill: a ninth on each cell of the kill's
3 x 3, u32 ninths in the crater buffer's fourth block), `dread_step` (top
of the trail pass: keep a fine step, deposit taken in; third block),
`salted` in `breed` (no child over `dread_salt`), `pilesum` sums it within
twice each crystal's radius of its centre (pile word 12; the crystal's own
cells alone missed the rim kills of a camped squad and the crystal called
again at the let-go). mod.rs: Params' two spare downhill words are
`dread_keep`/`dread_salt`, keep counted in engine ticks (`plant_sub`, not
the dish's `substeps`: on a run planet that halved the fade to 10 s),
`PILE_WORDS` 16, the crater buffer 4 blocks. CPU: `Rules::dread_life` 20 s
(0: the 12-04 clock again), `dread_salt` 0.6, `dread_onset`/`dread_full`
(`ceiling::dread_gain`, gain = ln(onset/dead)/ln(onset/full), so the ramp
is life x ln(onset/full) = 40 s); `Ceiling::gain` holds each crystal's
gain, which `far_sources` reads for its all-quiet fallback. Set each second
in `time_ceiling` (`World::set_dread`, GPU only; nothing without the
ceiling). Tests `the_dead_on_a_crystal_set_its_quiet`, GPU
`the_squads_kills_leave_dread_that_fades`,
`no_slime_is_born_on_salted_ground` (slots are re-sorted once a game
second: compare slot lives only within a second). `LARDER_CLEAR`'s
`clear t=` line prints `dread=` and `gain=`. Numbers:
`Reports/smell-return-2026-12-04/README.md`, *Dread built*. Not drawn
yet: the stain is a field the Look lane could show (his rule that the
picture is the data). Suspect, unchecked: `fine_steps` in `write_params`
(15 x the dish's substeps) also times the prey trail and the Trunk's
`set_spring`; if those mean game seconds they run twice as fast on a run
planet.

## The slime runs downhill (2026-12-04, the thread "Make slime run downhill")

Scott's card (07:00Z): real height changes play. Built on the height field
of #1171 (`BigDish::elev`), branch `claude/project-thread-n2uwna`: the
engine's ground word carries the height in bits 16-31
(`GROUND_ELEV_SHIFT`); `engine.wgsl` `downhill_at` gives the way down over
2 fine cells either side (rock, walls and the dish's edge read level). A
calm walker outside a mini-boss leans down it, x `downhill` (1) x the fall
over its sensor's reach; every walker steps x 1 + `downhill_pace` (1.5) x
the fall along its heading, 0.5 to 1.6 times, never past 1.5 cells. Both
on (`gpu::DOWNHILL`, `DOWNHILL_PACE`), sent as 0 on a flat dish. Test
`the_slime_runs_downhill`. Idle squad, on against off: the river valley
(planet:4:1) 1.4 fine cells lower at 3:00 and 6% bigger; run 1796057740
steps 2 and 6 lower by 0.9 and 0.7, sizes within 3%. Report
`Reports/slime-downhill-2026-12-04/` (probe `raw/hill-probe.patch`,
`LARDER_HILL=1`). Next, from his play: the two weights.

## Why the game got harder, and food from planet 3 (2026-12-04, the thread "Find why the game got harder")

Scott's 12-04 playtest (build fd9d0ff) felt "way harder". Review: the main
cause is the squad side, #1153's auto-fire edge (a quarter) and the 3 s jam.
His planet 1 loss (Ixmum, run 1796361165) replayed from its play log on
lavapipe: as played, wiped at 4:20. With `set=lead_auto=1 set=focus_secs=0`,
all 14 lived to 5:47. lead_auto alone: 5:04. No jam alone: 5:21.
`try=counted_ceiling`: 5:08. `size=0.84` (his earlier planet 1s' roll): 4:37.
Quiet start made no difference, because the hunt is off on planet 1
(`HUNT_PULL[0]`). He picked the boost back, "a little weaker"; the aim
thread built it in #1166 (auto 0.6 of a held rate of 3). On his ask, the `counted_ceiling` row (label now "Slime size
rule") gains "food from planet 3": `Rules::spring_from` 3, read with
`Rules::planet` (set by `Run::rules`) in `time_ceiling`. The GPU test is
`food_from_planet_three_leaves_the_first_two_counted`. The pause menu's
Experiments page (`ui.rs`, Look's file) now pages instead of shrinking.
Branch `claude/project-thread-6qqnw7`. Settle the row at his next play.

## Smell and Quiet start switches (2026-12-03, the thread "Find why planet 2 was so hard")

Scott lost planet 2 (Yavor, Sprawler) ten times on 12-03 and said the slime
"beelines right for my soldiers ... from the start". On his ask he got two
Experiments rows, both gating only the hunt's trail (`hunt.rs`), so hunted
waves too: `smell` (`set:smell_reach=30`: a squad lays the trail only while
slime is within 30 dish cells of its middle, or was in the last 10 s) and
`quiet_start` (`set:quiet_start=60`: no trail for 60 s after landing).
`MOST_OFF` 5 -> 7 on his words. Replay of his 04:22Z try (blind commands):
main wiped 130 s, quiet start 162 s, smell 93 s (noise; the Sprawler is
within 30 cells of the squad nearly always, as the 11-28 knowledge gate
found). The planet 2 review (food slime regrowth, card A-D) is in project
memory `planet2-hard-review-2026-12-03`. Settle both rows at his next play.

## Every slime grows when left alone (2026-12-01, the thread "Make every slime grow when left alone")

From the 12-01 every-type census (Sprawler died on 2 of 4 maps, Dozer
0.3-0.5 of landing, Grudge 0.4-1.3):
[report](../Reports/slime-grows-alone-2026-12-01/README.md). Built on
branch `claude/project-thread-oii69y`: the Dozer dreams at 0.0003
(`run::DOZER_KEYS`; its sleepers died at ~720 a second, it budded ~50).
Its 10-minute paired check on the 1070 (still squad): ahead on 4 of 4
seeds (141k-194k → 214k-287k), above its landing on 2; a bigger `dream`
is the lever if it should grow faster. The
Grudge grows from 1:00 on every map; its landing die-off (head start
spends the off-crystal walkers' start energy) is the depth question the
springs work owns. The Sprawler dies on the maps that roll the wind
twist (seed 41: dead at 8:20 with it, 19,555 at 10:00 without); seed 40
also rolled oasis soil, so its body stands on barren ground (3x upkeep,
no births): windless it dies at `barren_upkeep` 3, holds at 1.5, grows at
1. Every wind that pushes the walkers shrinks or kills it
(`raw/sprawler-fixes.tsv`). Built (PR #1037): the wind carries the
crystals' scent (`engine.wgsl` `sense_at`, `WIND_LEAD` 12) and the
Sprawler pays plain upkeep on barren soil (`barren_upkeep` 1); seeds
40-43 at 10:00 alone: 20,806, 31,603, 18,291, 28,679. The owner picked
"Drop the wind twist" (17:39Z): runs roll only the cold snap; the wind
rule stays for `set=twist=2`.

## The Trunk's spring (2026-12-01, the thread "Revise or drop slime hardening")

Scott: setting "makes the slime freeze which means i can just kill it with
no threat of attacking me"; his card pick "Sets then springs, rings raid".
Built on branch `claude/project-thread-lmli8q` (engine.wgsl `springs`,
`set_spring` 8 and `fort_sortie` 30 in `TRUNK_KEYS`, test
`set_slime_springs_out_as_strikers`):
[report](../Reports/trunk-hardening-2026-12-01/README.md). Next, if he
finds it too strong or weak in play: the hold (8 s) and the reach (30
cells) are the levers; a sprung striker takes nothing in (`took` 0), so a
bigger bead by blows taken is the next look if he wants one.

## Now (2026-11-28 09:30Z, new thread after the account move)

- **12-01 (thread "Plan the slime's behavior overhaul")**, state at 22:10Z:
  - **Food sets the size, on by default** (Scott's card 19:49Z, "On by
    default, old limit a switch"; built by this thread from the Lab's
    branch `claude/project-thread-rxdw12`, #1052 merged 21:17Z):
    `Settings::spring_auto` = `gpu::SPRING_K` (1.5 since the Lab's round
    three on Scott's ask whether the slime can grow larger: median 1.04
    of the counted size at 10:00 against 0.93 at 1; this PR; for faster
    growth the lever is `ceiling_pace`),
    `spring_bank` 2, `SPRING_FLOW` 0.12 and `SPRING_FED` 0.3 applied at
    landing (`GpuWorld::set_spring`). The ceiling only logs (it still sets
    the crystals held for part two); the endless mode keeps the counted
    ceiling. The switch `counted_ceiling` (`spring_auto=0`) plays the old
    game; a fifth row, so `switches::MOST_OFF` is 5 on his pick. Test: `food_sets_the_slime_size_with_the_ceiling_only_counted`.
    [Report](../Reports/self-adjusting-springs-2026-12-01/README.md).
  - The ceiling's collapse: `Rules::ceiling_keep` 8 merged (#1031). Keep
    census (60 games): no change on seven types; on the Sprawler it fixed
    seed 42 and planet 2 maps 3 and 6, not map 2 (the slime walks off its
    big crystals) nor seeds 40/41 (they starve with room to grow)
    ([report](../Reports/food-flow-exploration-2026-11-30/README.md),
    *The ceiling's collapse*).
  - Part two (lost crystals smell full, specks skip held crystals, an
    unguarded crystal taken at 40 cells) merged (#1040): on the 1070, 30
    paired games, more crystals held on 17 of 22 that differed, same size.
    Its two small games, split early (a still at 0:45 or 1:40 parts a
    run; later stills share the start): the Trunk's map was chaos (+27%,
    -1%, -2% at 6:00); the Grudge's map booms then starves, in either
    arm by draw, and on the PC's old builds in 9 of 9 part two draws
    (20-28k at 10:00 against 55-60k); the 40-cell cap never fired, the
    scent piece decides the boom. Not chased further: the springs replace
    the bank the boom spends. Re-checked the Grudge's map on the
    springs build (done at K 1: no boom, 102-107k on 3 of 3 draws against
    24-55k counted) ([behaviour plan](../Reports/slime-behaviour-plan-2026-11-30/README.md),
    *Part two again*; switches patch `raw/part-two-split/split.patch`).
  - Today's slime left alone (Sprawler seeds 40/41 die, Dozer and Grudge
    shrink): the thread "Make every slime grow when left alone".
  - For the Endless thread: `World::spawn_at` (a nest buds new walkers,
    GPU only, the fling pass with `kir` 3), its pace the caller's.

This thread was rate-limited from 11-25 00:48Z to 11-27 23:04Z, then
Scott paused all work (11-27 23:02Z) to move accounts. State:

- **The slime's behaviour plan (11-30, the thread "Plan the slime's
  behavior overhaul")**: Scott 18:55Z asked for a deep plan after his
  planet 2 loss, where the slime ignored free crystals. Findings and
  plan: [report](../Reports/slime-behaviour-plan-2026-11-30/README.md),
  the doc [The slime's behaviour: a plan](https://claude.ai/artifact/AGnUESaQGq7BnBQXVidCj4).
  Since `crystal_keep` (11-21) three drives broke: the far smell's
  sources (`fresh_crystals`, `FAR_FRESH`) are every crystal, specks steer
  down it to the nearest crystal and time out, and the `reached` latch
  makes lost crystals as faint as held ones. Left alone on planet 2 it
  held 2 of 14 crystals for 10 minutes; births were held by free cells
  next to ready parents, not food. Phases: A crystal economy (steadier
  hold, held/lost/never state, far smell and specks to free crystals,
  garrison), B one colony stance, C memory, D tier temperaments, E log.
  Scott answered 19:35Z ([decisions](../wiki/decisions-game.md)): never
  idle (spread, hunt soldiers or hunt pumps when he is far); a lost
  crystal may be retaken or given up, by type and situation; each type
  its own way, but given time and no pressure every slime takes every
  crystal and reaches its 3x roof. 19:36Z he asked for an independent
  adversarial review before building: [review.md](../Reports/slime-behaviour-plan-2026-11-30/review.md).
  It found births (a free cell and a free walker place, `child_of`'s mask
  over the next power of two), not crystals, held growth; specks are
  tethered (`tether` 2 applies to roaming walkers); 79% of the Sprawler is
  fed and reads crystal smell x -3; a ceiling-based stance would settle at
  three crystals. His 19:54Z card: each crystal grows it (the 3x roof needs
  most of the planet's charge). Order now in `plan.md`, *After the review*:
  counters, control runs, then the build. Controls (planet 2 alone, 5:00):
  the Sprawler's shuttle was the largest cause (off: 5 crystals, 63% of
  the charge, against 2 and 34%); new far-smell sources alone did little
  (3, 36%); read by every calm walker 6, 47%. Built (PR after #1005, on):
  `Rules::ceiling_share` 0.75 (each crystal grows it), `Game::far_sources`
  (free crystals, then pumps and soldiers), `FAR_CALM` 0.3 and
  `SHUTTLE_FREE` 4 in `sense` (with `CEIL` only, so the CPU twin holds):
  13 of 14 crystals by 8:00, 67k at 10:00. Next: unheld crystals smell
  full, the unguarded hold capped, specks that arrive (85% still time
  out), births' numbers to Scott (19% of the pace near the roof).

- **Merged since 11-24:** #836 (D7: `run::ORIGIN_ARMOUR`, planet 4 at 15),
  #848 (no mini-boss forms or regroups on a live heart, `Game::on_heart`:
  on planet 7 map C a Crowd wanderer formed on the packed heart at 58 s and
  took 954 of its 1,575 members; an engine guard "a lump never takes
  another's members" was tried first and failed the CPU mortar test, since
  a mortar takes back its thrown members).
- **The Grudge's readout: in a PR 11-28** (Direction's pick 11-25, from
  the 11-25 patch, which applied clean on main 9a5ec6c): the HUD reads "N%
  of hits shrugged off by scar" over the last 10 s, where the share of the
  body on full scar stayed at 0.5-1.5% of planet 7's slime at 2:00 whatever
  the lever (the scar is the kill zone). Engine `wstat[14]` counts blows
  scar tissue turns aside (the mould grid moves to word 15, `WSTAT_BYTES`
  60), `GpuWorld::shrugged(ticks)`, the tell in draw.rs (Look's file),
  [the report](../Reports/grudge-readout-2026-11-25/README.md). Holding one
  spot on planet 7: 21% at 0:30, 47-52% from 0:40 to 3:00. Squad then
  films Tinder and a Torch against it.
- **Dropped** (Direction agreed 11-27): planet 5's spore burst 0.05 and
  planet 4's heart at 900. Both were tuned to win the siege on the heart,
  which no longer decides a planet (#858), and both made the slime easier.
  For the record (Engine's z5-z7, GTX 1070): the fruit gate of #830 (a
  lump's member never fruits) was the whole planet 4 drop, 2 of 6 against
  5 of 6 without it, because a heart on its crystal shed members to scent
  fruiting; 900 won 5 of 6 with a snipe of about 24.
- **The rescue: a star-map contract, in a PR 11-28** (Direction 11-27;
  Scott 11-28 03:38Z: "The rescue is one of the optional objectives/bonuses
  that we already have in the star map"). `route::Contract::Rescue`, drawn
  on one node at step 3 (`RESCUE_STEP`) in about one run in three
  (`RESCUE_ODDS`), beside the node's own contract, no twist there; the
  rule is `larder_world/rescue.rs` (`Rules::rescue`, keys `rescue*`, hand
  `rescue@T` in hands.rs, a `rescue t` line a second in headless). Sites
  are picked from the slime grid and `drop_ground().fits()`. Cleared with
  16 kill bursts (one only wounds today's slime: three dead at 0:03 on run
  seed 3 step 3). Heart ignores unsmelled soldiers (`origin_near`). Checks
  on lavapipe, run seed 3 step 3: idle holds both dug-outs past 1:00; the
  rescue hand from 0:01 with 8 rifles reached one at 0:17 and was wiped in
  the Trunk at 0:38 (one game; a real timing wants the 1070, Engine's).
  Scott's card before the contract ruling picked "goes on, with a penalty"
  for a wiped dug-out; as a contract the penalty is the pay not earned.
  Next: Look badges the contract and the HUD pill (draw.rs uses the twist
  pill for `Game::rescue_now`); the run bot does not play the rescue.
- **The hunt, merged 11-28 06:05Z (#895)** (the plan's step 5; Direction moved slime
  strength to the top on Scott's 03:31Z "trying to make the slime enemy
  stronger"). The Lab's hunt (`ec603a74`) ported: `hunt.rs`, the trail in
  the raid region's fourth quarter, the pull in a new Params row after the
  wind's (the wind row's spare words went to `blows`/`grades`;
  `PARAMS_BYTES` 1280); the Lab's haste key dropped. `run::HUNT_PULL` by
  curve place [0,10,18,30,30,30,30,30]. Rerun numbers in
  `Reports/hunt-rerun-2026-11-28/`. Scott's card, 11-28 05:40Z: "Mild at
  step 2, full by step 6". Next on the same thread: Lab's
  "mass, then come in wide" if a moving squad still gets away late.
- **Hunt at step 6** (11-28, lavapipe, every threat on, league
  `plan=rush,cap=30,go=30,shop=squad,cards=0,kite=1.2`, seeds 1-3): hunt
  off, wiped at 1:54 and 1:56, seed 3 alive at 5:00 (20 left); hunt on,
  all three wiped (2:18, 1:26, 1:49). A card-less rifle bot already loses
  step 6, so this says only that the hunt adds on top; Scott's own runs
  (step 4 won in 1:15 on 11-28) are the measure. The Difficulty thread
  (weaker walls, softer soldiers) was told the rescue's door rings need
  their health kept or `rescue_thick` raised.
- **Stronger slime (11-28, branch `claude/project-thread-ck0ucw`)**: Scott
  picked A, B and D to see (07:07Z), wanted a squad standing and shooting
  in the films (07:31Z; hand `hold@N`, run=2:3, scratch rig
  `film2.sh`), then "focus on A but try to rework or fix D" (08:56Z).
  **A, hunted waves, lands on** (`WaveRules::hunted`, key `hunt_wave`,
  `run::FIRST_PLANET` 2 = step 3+): `near` 0.005 of the mass on the ring
  just past the guns, `hunted_gather` 20 s, flank points 70 degrees,
  `lead` 0.8, standing squads too (no walk gate), trail kept warm. B
  (`hunt_armour`) and D (`hunt_tongues`) dropped, dead-ends lines;
  Params word 1 of the hunt row is spare again. Page:
  `Reports/stronger-slime-2026-11-28/`. On the bot with cards (step 3,
  seeds 2-5) A did not make the game harder; 19 standing rifles lost no
  one. Next lever if Scott wants it deadlier: a longer gather or a
  bigger `near`.
- **Regrowth review (11-29, branch `claude/project-thread-ck0ucw`)**: Scott
  asked for regrowth curves after 25-90% kills and how long his games sit
  near max. Tools: engine `cull` (Params word after `hunt`, a chance a fine
  step in `life`), headless `LARDER_CULL=T:SHARE` or `max:S1,S2,..` (each
  share once the slime has stood at 97% of its ceiling for 5 s); play log
  `t=` lines now end `ceiling= landed= heart=M/MOST`. Page:
  `Reports/slime-regrowth-2026-11-29/`. Heart fix in the same branch:
  `OriginRules::hurt` 0 (any loss holds the refill 4 s; at 2% planet 1's
  700 refilled under a small squad's fire). Merged as #971.
- **Cuts stick, 3x most, slower heart (11-29, branch
  `claude/project-thread-ck0ucw`)**: Scott's card "Both: cuts stick, max to
  3x" (09:16Z) and "It should heal slower" (09:20Z).
  `Rules::ceiling_pace` 0.005: `time_ceiling` sets the engine's birth cap
  at most that share over the *living* walkers (not `mass`: strikers'
  held walkers doubled the pace on planet 2) under the ceiling
  (`Ceiling::cap`; `Ceiling::now` stays the ceiling). `capcount` counts
  parents ready to bud into `wstat[15]` (the grid moved to word 16,
  `WSTAT_BYTES` 64) and `breed` lets each bud with chance room / ready,
  else every banked parent budded in one step after a cut (1.5%/s). A
  flat bud chance starved every slime from landing (rejected). Built as a
  pace, not the card's energy cap, because the fed swell draws walker
  energy. Page `Reports/slime-regrowth-2026-11-29/after.html`. Open
  question for his play: the start is 1-2.5 min slower to 1.8x. Shape
  C slots 75,000 (3x), `run::CEILING_GROW` 2 (was 1.5) so crystals let it
  use the room. `OriginRules::take_most` 0.1: a heart take is
  `grow_lump_most` with room a tenth of its size (about 20 s to full).
  `LARDER_CULL` max mode now waits 600 s after a cull (was 400). The
  half-map slots test bent to 55% (52.2% on the noise world). Not timed:
  1.5x the slots is 1.5x the threads in every per-slot pass (most dead
  slots return at once) and in the walker sort; ask Engine for the 1070
  retime.
- **The slime eats your dead (11-28, branch `claude/project-thread-ck0ucw`)**:
  Scott 22:10Z "Slime should consume my dead soldiers". `fallen.rs`: a
  fallen soldier is a `Who::Body` unit that smells like ore; touching
  walkers eat `eat` 4/s x mass of its `worth` 60 into `surge_meter`; the
  window shrinks the body and dries its pool by `Game::body_left` (draw.rs,
  Look's file). On in `run::ENEMY_RULES` (`bodies`) from planet 1; keys
  `bodies`, `body_worth`, `body_eat`, `body_smell`, `body_smell_r`,
  `body_touch`. `hold@N,X,Y,T,X2,Y2` in hands.rs films a squad stepping
  back from its dead. Page: `Reports/eaten-dead-2026-11-28/`. Next lever
  if it reads too weak: `body_smell` (the slime's pull to the body) or
  `body_eat`.
- **Streaming body (veins prototype), off by default**: switch `stream`
  ("Streaming slime", Experiments tab, `try=stream`; Scott 08:26Z: "the
  real veins is just a prototype or experimental option. It doesnt
  default to on"). Packed calm walkers lean toward or away from food by
  slot parity and two blocked walkers asking for each other's cell swap
  (`sense`/`walk`, `intent.w`). Measured with `LARDER_FLOW=1 sort=off`
  (headless flow line): packed walkers moving a cell a second 17-23% to
  about 45%, but coherence stays at random (the two streams cancel), so
  no lanes yet. Lanes since 16:50Z (`stream_lanes` 3, the switch sets
  it): the outgoing half reads its smell turned over and lays no trail,
  packed streaming walkers get one cell of room, and they head straight
  up or down the crystals' scent; same-side neighbours 0.86, block flow
  0.45 against 0.28 at random
  ([report](../Reports/streaming-slime-2026-11-28/README.md)). Streaks,
  not open tubes. Look draws from the scent and the trail ridges. 17:50Z: the side moved from slot parity (the walker sort scrambled it
  each second, same side 0.49 with the sort on) to two bits of the slot's
  word (`SIDE_SET` bit 24, `SIDE_OUT` bit 15; bits 16-17 are the view's),
  and a blocked streaming walker keeps its steered heading (Look's ask):
  same side 0.83 with the sort on.
- **KEEP_MOST 0.998** (scents review #911 finding 1): the trail's keep
  times `soil_keep` is capped in both trail branches, so clay no longer
  keeps a trail forever.
- **Rescue rings after the walls PR (#907)**: rings stay
  `rescue::RING_HP` 400 a cell, and `thick` 1 is one band, the same
  ring the Lab timed, so the rescue's timing at thick 1 is unchanged by
  the weaker player walls; no re-film needed.
- **Still waiting:** the Lab's strikers settle patch for lap two
  (`Reports/lab-lap-two-2026-11-24/raw/strikers-settle.patch`).
- **Twists** (#830) and their hooks (`Run::twist`, `Game::twist_now`) are
  on main; since the star map a Safe planet has none and a Hard one always
  does.

## Slime progression thread (2026-11-26)

The thread "Make the slime's progression much stronger" (owner 06:58Z: "way too easy ... progression needs to be way stronger for the slime") worked in this lane's files: #862 toughness by planet (`blows`, `run::BLOWS`), #864 crystal levels 0-7 coloured orange to indigo (`levels.rs`, dense bits 12-14, pile word 9, `level_*` keys) and stronger raids (`RAID_EVERY`/`RAID_SIZE`/`RAID_ARMOUR`), then mini-bosses stronger and smarter by planet: a ward (share of blows glancing off, `Lump::armour` bits 8-15), stalking the lone soldier (`boss_prey`), falling back to feed (`BossPhase::Back`). Retune from the owner's play; the owner ruled out faster regrowth of ordinary slime and nerfing the player's cards.

## Mini-boss review (2026-11-20, the thread "Analyse and improve the minibosses")

Not this lane's thread, but the lane's file (`bosses.rs`), so recorded
here. The owner (11-20 05:41Z): "analyze the minibosses, including looking
at my playtests and improve them". His 13 logged rounds had no boss lines,
so the review ran the strategy bot on his own maps (run seeds 1795038793,
1795106014, 1795119328, planets 2-4) to 300 s, per-kind table in the
[report](../Reports/miniboss-review-2026-11-20/README.md). Before, on 17
bosses: 2 reached the squad (both hunters), no leech or sapper got to its
errand, 3 were swallowed by a raid's march, 11 of 20 (to 420 s) stood 10 s
or more pressed on rock. Built, on by default, no engine change:

- A march grows its lump (`World::grow_lump`) instead of forming it, so it
  never takes a mini-boss's members (`start_march`, `raids.rs`).
- Bosses walk round rock: `Game::boss_steer` goes straight while the line
  is clear, else builds a `Way` off-frame (`Way::start_units` to every
  soldier for a hunter, rebuilt each second; `Way::start` to the goal
  otherwise) on the slime's ground with deep water closed, and aims at the
  farthest point down the way it can see (string-pulled). A body stuck 6 s
  with no soldier near regathers on its leading part, holding no more
  walkers than its own area (`reach_holding`), `Bosses::regrouped`;
  on a straight walk too (`Game::boss_stall`): a tail wedged in packed
  slime held a planet 3 leech 54 s on open ground with a clear line.
- They form nearer the player: a crowded knot weighs 1/(1+(d/`near`)^2),
  `BossRules::near` 40 dish cells, and none forms inside a soldier's guns.
- A leech's or sapper's walk runs on its own clock (`BossRules::trip`
  90 s), `life` counts only the time after.
- A wanderer hops toward the player (the nearest fresh crystal nearer the
  player's things than it is).
- The play log writes `raid` and `boss` lines (formed, every 5 s, ended).

After, merged with main, same nine games: 7 of 18 reached the squad,
39 s stood still against 258, none swallowed; no errand reached in 5:00
(pumps 150-250 units off; the trip or a nearer pick is tuning, unreviewed).

Then (#548, Direction's call): the kind is drawn first and a crowd's leech
or sapper forms at the crowded knot nearest its pump or wall; one sapper
reached its wall, 2 of 3 leeches met the squad guarding the pumps.

Then the Mortar (the owner's pick, 11-20 13:21Z, "Mortar first", over the
Pinwheel): `BossKind::Mortar` (5), drawn from planet 4 on
(`BossRules::for_depth`, `kinds[4]`). It forms at the crowded knot nearest
a player thing it can see along a clear line, never walks, and every
`lob_every` (5 s) throws the ring of its own body's edge at the nearest
player thing just past the guns (`lob` 30 dish cells past the longest
gun's reach and the panic margin) as one `squad::Burst` with `push`
(`Game::mortar`); thrown members are let go and the rest formed again on
its spot; with no shot along a clear line it walks toward the nearest
player thing on its trip's clock (on the owner's three planet 4 maps, all
bosses mortars: 7 mortars, 48 throws by 5:00; what they cost the player
is not measured yet). Moss skin, acid core (`LumpLook::Mortar`, Look's
`view.wgsl` case 6). Also: a fruit grows its lump instead of forming it,
so it no longer swallows a mini-boss beside it (3 of 14 had been). Set
keys `boss_mortar`, `boss_lob`, `boss_lob_every`, `boss_shell`.

Then (11-20 evening, the coordinator's ask from the balance brief): a
throw lands as a shell (`Bosses::shells`, a lump with the mortar's bite,
the armour of half its grade and its look, no leash, for `shell_life` 8 s), cut from
the body's outer part where it holds 60% (`SHELL_CORE`), and only
while another lump stays free after it (4 lumps in all); and late in a
planet (slime under `late` 0.6 of its peak, `Game::boss_late`) a new boss
is drawn from `late_grade` 0.8 up. Numbers in the report's last section.
Then the Pinwheel (the owner's second pick): `BossKind::Pinwheel` (6),
planet 3 on (`kinds[5]`), a hunter whose lump's arms turn within
`spin_near` (45 dish cells, 90 world units) of its prey: `Lump::spin` (the 32-byte row's old pad),
engine.wgsl's spokes after the lump pull (`PIN_ARMS` 3, `PIN_LEAN` 3,
`PIN_TWIST` 0.08); the turn must stay constant (phase is spin x S.t).
Look's `LumpLook::Pinwheel` (7, cobalt). Set keys `boss_pinwheel`,
`boss_spin`, `boss_spin_haste`, `boss_spin_near`. Then the big-army census: no grade or size outlasts 50 guns (a member
takes at most 15 blows); options A to E in the report, sent to
Direction. Direction picked A and B: `late_mortar` (Mortar weight x army
scale when late, from planet 2) and `Game::round_errand` (from the
full army scale, a late hunter or pinwheel goes to an out-of-reach
building or the squad's far side; `round_far` 160). Play log
`bossfell` lines. Next: what the Pinwheel's arms cost the squad; the
off-screen tell from the owner's doc.

Follow-up (Direction's call): the kind is drawn before the knot, and a
crowd's leech or sapper forms at the crowded knot nearest its errand
(`crowded_knot(Some(&boss))`). Drawing them only with a target within
100 or 180 units drew none at all on these maps (dropped).

Known limit: a lump has one aim, so on a rock bar a third of a body stays
pressed on the near side (unit test `a_mini_boss_walks_round_rock`).
Proposals in the report and the owner's doc: the Mortar first from planet
4 after Milestone 1, the Pinwheel second; a bounty; an off-screen tell.

## Condensed strikers (2026-11-20, the thread "Make the slime a more interesting enemy")

The owner's pick on the balance thread's card (11-20 15:10Z, "Condensed
strikers + late lunge"; the brief is the options doc linked under
Heartbeat). A is this lane's: `larder_world/strikers.rs`
(`StrikerRules`, `Game::time_strikers`), on in every run
(`ENEMY_RULES`' `strikers`), GPU only (`World::set_strikers`,
`World::condense`, `gpu::Engine::strikers` and `Engine::condense`).
Under 40% of its peak, once a game second, `condense` (a thread a slot)
lets each ordinary walker within the guns' reach + 12 dish cells of a
soldier (by the units' walking distance, bit 31 of `cond_r2`; as the crow
flies without one) try with chance 0.5; tries count on a word a
`RAID_BLOCK` block in the raid region's third quarter (count << 24 | the
first's slot); the next three die, taken in. `condlead` (a thread a
block) marks the first condensed (`DENSE_BIT`, bit 16 of its dense word)
holding them in `HURT_BITS`. Params' lump row: `lump_on` is also 1 with
strikers (bite cells counted), then `cond` (haste), `cond_r2`,
`cond_share`. `armoured` spends one held a blow, `dcount` adds the held
to its cell's bite, `panic_to` sends it at the nearest soldier,
`lumpform` clears the bit on joining, `ripen` never sends one off as a
speck. Counts in `wstat[8..10]`. The look: view.wgsl's `draw_striker`, a
lit bead in the droplets' layer, radius by what it holds, a 48-step pulse;
it counts as its walkers in the body, no bronze. Test:
`condensed_strikers_take_in_their_neighbours_charge_and_take_more_blows`.
The balance thread (cmsg_01LaKUNJU8dhcZFTMf8VboUgN41f84yygVjCkvqcyxGYdX)
measures it against `set=strikers=0` with its late lunge (B). Its first
score (planet 2, 36 games) found the first numbers did not bite an
80-soldier army, so A was retuned that evening: `below` 0.6, `band` 30,
`share` 1, `haste` 3, and the share scaled by the squad from `few` 8 to
`full` 24 soldiers; `most` (blows a striker takes, 1-15, packed in the
condense row's reach word) is a rule now, default still 3. The probes and
why are in `StrikerRules::default`'s comment. The balance thread scores
the retune: small squads win again, 80-soldier armies lose 28 to 37 late
and still win; map 2's mid army now loses (haste 2 is the fallback).
Merged in #566, with a fix: a lump forming over strikers no longer
deletes what they hold (lumpform skips DENSE_BIT).

**Capped, 11-20 night (#598):** the full share condensed 4,218 walkers into
1,607 strikers in one second on planet 1 (run seed 1, 43 soldiers dead in
8 s). Now `condense` counts the band's walkers (`wstat[11]`) and the game
cuts the next pass's share to about `rate` strikers a second (150, or
`rate_share` 0.02 of the slime); run.rs `STRIKER_SHARE` scales share and
rate by planet (0.25, 0.6, 1). Real yield is about a quarter of the cap
(sparse tries rarely pair in a block). The cap also ended the regrowth
the bug hunt saw (mass +1,588 the second after an uncapped formation);
keeping the taken-in slots empty did not (`Reports/dead-ends.md`).
Scott's ruling the same night: planet 1 gets no strikers; the pacing
thread gates `ENEMY_RULES` by planet (strikers from 2, waves and lunge
from 3, heart from 4). The heart's strength (68 soldiers in 8 s on planet
2) is the balance thread's to tune.

## Last-stand heart (2026-11-20 evening, the same thread)

D of the brief: `larder_world/stand.rs` (`StandRules`, `Stand`,
`Heart`), on in every run (`ENEMY_RULES`' `stand`), GPU only. Under 20%
of peak against 24+ soldiers, every free walker grows into one lump on
`Game::heart_site` (armour 4, bite 1, regrown every 3 s), lunging at the
nearest soldier every 20 s (haste 3, 10 s); it breaks under 15% of its
most or at 150 s (keeping it to the end stalled planets). Look
`LumpLook::Heart` (view.wgsl case 7). Report and clips:
`Reports/stand-2026-11-20/`. Next: the balance thread can score it on its
planet 2 jobs (bites in the last quarter); then F (buried knots) if
Scott wants more.

**11-21 (#608):** a fruit's grow is held to `fruit_reach(centre, cap)`
(one took 975 to 2,812 past a cap of 1,950), and sown spores never home
(the scent holds the soldiers' smell: a burst landed 1,455 walkers on a
squad and bit 21 of 30 in 5 s); they land where the throw ends. Every
flying spore writes its flight word, so the Sporer's draw as tailed beads.
New slime events also need a `force_*` in `larder_world/force.rs` and a
Spawn entry in `viewer.rs` (the slime viewer, #607).

## Crystals never run out; the slime's size follows them (2026-11-21, the same thread)

Scott 06:30Z: "crystals never run out from eating or pumping, and only
your squad can empty one by draining it ... this 100%"; 06:34Z he picked
option 1, size follows food. Built together, GPU only:
`crystal_keep` (`run::enemy_keys`; `eat` takes no charge, `pilesum` sums
the eating into pile word 7 for the surge meter, `World::slime_ate`) and
the ceiling (`Rules::ceiling`, `run::CEILING` 12 in `ENEMY_RULES`,
`larder_world/ceiling.rs`): covered crystal cells (pile word 8; `Pile`
is now 12 words, `gpu::PILE_WORDS`) times the landing density, roof 3x
landing or the slots; over it species 0's birth cap stops births
(`WORLD_CEIL`, `capcount`) and upkeep rises to x3 at 20% over. Numbers
and rejected variants: `wiki/model/growth.md`, *The run's ceiling*.
Film tools: headless `LARDER_DRAIN=T`, `film_ends`' `FILM_DRAIN`,
`FILM_KEYS`.

**11-22, the exit test 4 recheck:** the covered-cells ceiling broke planet
3 (the Trunk landed over it or spread off its crystal, crashed to a third
by 0:45 and set off its strikers uncut). Now the ceiling is the charge
left in the crystals it *holds* (walkers on 10% of a crystal's cells to
take it, under 5% to let go; `World::crystal_cells_each`, pile word 2)
times its walkers a unit of held charge at landing, at least 12 a held
cell; a falling ceiling is set at most 5% under the slime a second
(`CEILING_FALL`). Headless prints each crystal (`ceiling crystals t`).
Next if Scott wants a sharper shrink: `CEILING_FALL` 0.1 or
`ceiling_upkeep` 4 (measure planet 3's start again).

## The origin (2026-11-22, the same thread; on a branch until Milestone 1)

Branch `claude/project-thread-noq3o4` (draft, do not merge until Scott
calls Milestone 1 done; keep it merged up with main). `origin.rs`
(`OriginRules`, `OriginState`, `Game::time_origin`, `keep_origin`,
`break_origin`), the heart in `stand.rs` with `origin` and `gather`,
`Settings::no_eat` (word 929 bit 2), `World::set_starve`, `call_home` in
`raids.rs`, `run::ORIGIN_SIZE`, headless `hand=origin` (all soldiers the
bank buys, attack-move to the core) and the `origin t` line. GPU test
`the_origin_forms_on_its_crystal_starves_when_drained_and_its_death_wins`.
Numbers and the rush in `wiki/world/run.md`, *The origin*. Open: the run
bot never goes for the slime's home (its `home_ok` rule; also on main since
`crystal_keep`, flagged to Direction 11-22 05:05Z), the HUD's goal line
still says "kill every last walker" (Look and interface). The overshoot
is fixed (11-22 10:20Z): `most` 1 and each take's reach cut to its
shortfall (a take gets every free walker in its disc, about 1.6 a fine
cell). The origin is a `boss_aim` target for soldiers within its reach
(`origin_reaches`), under Squad's near-first rule (#715: slime 5 cells
off first, an origin 8 off first). Sizes 700, 500, 1,000 on planets 1-3:
Engine's siege (#707's run bot) wins seeds 1-3 on each in under 10 min.
The 44-soldier rush on planet 1 wins at 1:34 with none lost (D7, Scott's).
The real run bot (`runbot=1:3`, seed 1, lavapipe): origin off won planets
1 to 3 at 3:52, 5:20 and 3:55; origin on won planet 1 at 5:15 (49,814
killed against 15,265) and lost planet 2 at 7:38, because the bot's siege
never aims at the origin. Engine's siege must target `Game::core` before
this lands (Engine said after M1; Direction told 11-22 06:10Z).
Engine's siege (11-22): the origin regrows only after `quiet` 4 s with no
loss of `hurt` 2% a second, so a sustained fight wears it down.
The Sprawler's threads through its body (Direction's M1 job, 11-22): its
body packs 97% of fine cells, so nothing runs along lines there. Spacing
and room rules both tried and reverted (`Reports/dead-ends.md`, both on this
branch); (b), packed walkers that swap or flow, waits for the Lab after M1.

## The hunter's regroup (2026-11-22, the same thread)

`boss_stall` re-forms a stalled mini-boss from up to three radii round its
lead and stops at the last ring short of its size (`reach_under`). With 1.5
radii a hunter wrapped round a ridge on planet 2 (run 1795106014) shed 240
to 71 to 16; reaching past its size grew it (240 to 539). Sent to main as a
patch (`/mnt/project-files/enemy/`) through a helper thread, also on the
origin branch. It still does not close on a squad that keeps moving.

## A hit's hole and a mini-boss's flinch (2026-11-21, the same thread)

Both GPU only, in the `deep_wall` Params word (bit 0 deep wall, bit 1
solid walls, bits 3-15 the flinch's steps, bits 16-31 the shut steps).
`crater_shut` 0.5 (#670, the Look lane's A2): a crater cell is closed to
walkers for the first half of its countdown. `boss_flinch` 0.5 (Direction's
job from the Look lane's exit test 2): a lump's member on a fresh crater
runs down its slope (`lump_flinch`), so a hit bites a hole into a
mini-boss. The wanderer's flat look is the view's (a fringe and a looser
rooted hold changed nothing; `Reports/boss-flinch-2026-11-21/`). The view
side of both is the Look lane's.

## Heartbeat (2026-11-20, the same thread)

The third rule, on by default on every run planet (`ENEMY_RULES`' `heart`;
`larder_world/heart.rs`). Every 6 s a beat runs out from the home crystal
(else the crystal held most) through the body; calm walkers lean out
(25) and quicken (up to 60%, `HEART_HASTE`) as it passes. Params: the
heart's place in the ground row's last two words, its lean in the lone
step row's second, its clock (period steps | wavelength << 16) in the
fling row's second (`Engine::heart`). The balance thread's options brief
(late-planet threat) is at https://claude.ai/artifact/YD9LSGAkAorDNKg5WA2zZH:
its A (condensed strikers) and D (last-stand heart) are this lane's to
build once the owner picks.

## Waves (2026-11-20, the thread "Make the slime a more interesting enemy")

Its second rule after fruiting, on by default on every run planet
(`run::ENEMY_RULES`' `wave`; `larder_world/waves.rs`). Losing fast (the
squad's kills over 20 s at least an eighth of the slime's mass, the mass
down over them), from 1:30: a field in the raid region after the raid's
blocks (`Engine::write_wave_field`, engine.wgsl `wave_dist`, the pull in
Params word 880, the lone step row's first) leans calm walkers to two or
three points 20 dish cells past the guns round the thickest knot of
soldiers for 12 s, then to the soldiers for 8 s with a surge whose reach
is stretched to the masses (`keep_panic_reach`). `write_raid_field` now
writes only its own blocks so it never clears the wave's. The owner
dropped the rind and the civil war (11-20 14:16Z: hardened slime does not
attack, so it makes the game easier); the late-planet problem (a big
squad the slime cannot touch) is shared with the balance thread
"Keep big squads under threat late in a planet".

## Fruiting (2026-11-20, the thread "Make the slime a more interesting enemy")

Not this lane's thread, but the slime's rules, so recorded here. The owner
(11-20 05:46Z): the slime is interesting early "but once I get strong
enough there is just lots of shooting through masses of uniform orange.
Think outside the box". Built on by default on every run planet
(`run::ENEMY_RULES`' `fruit`; `larder_world/fruit.rs`,
[report](../Reports/fruiting-2026-11-20/README.md)): from 1:30 after the
landing, once the squad has killed a fifth of the slime's mass in 30 s
(a fall-under-peak test was tried and deleted: it fired on planet 3's Trunk
with the squad nowhere near), the slime takes a lump (`big::LUMPS`, shared:
`Game::lump_taken` now covers bosses, marches and fruits) for 8% of
itself at its thickest square out of the guns' reach plus 15 cells, holds
it with pull 40 and leash 1 (armour 2), swells it to twice its first size
(at most 2,500) and after 30 s bursts it: engine.wgsl's `fling` with `kir`
2 (`Engine::sow_pass`, `World::sow`) throws every walker in the knot out
as a homing spore (`SOWN`, bit 15 of `spec`) that lands on food
(`spore_reach` 36 and `spore_land` 1 are now in `run::enemy_keys` for every
planet). Under 35% of its most members it breaks. One at a time, 40 s from
one's end to the next. The view draws it as `LumpLook::Fruit` (umber,
darkening as it ripens), from the window's `main.rs`. GPU only
(`World::can_sow`). Next ideas from the same thread, not built: a slime
that reads its losses and comes in waves from several sides; a heartbeat;
a rind that grows on the side being shot.

## State (2026-11-18, the march)

**Open branch:** none (`claude/project-thread-s5k9cw` restarts from main
for the next change). Merged on 11-18: #451 (the switch settlement, job
1), #457 (the lure's field), #473 (the Trunk's fort), #478 (the lure's
field round on open ground), #480 (job 2's page and job 3's design), #486
(the planet 2 look), #490 (raids rare early, no mini-bosses on planet 1),
#496 (the march and the tether; it changed Engine and tools'
`gpu/mod.rs`, `headless.rs` and `rules.rs`, and they were told).

**The owner's play notes of 11-18** (15:56Z to 15:58Z, relayed by
Direction; in `wiki/decisions-game.md`) gave this lane three jobs, in
order: raids rare early and more often later, no mini-bosses on planet 1
(both #490, [raid ramp](../Reports/raid-ramp-2026-11-18/README.md)), and
the slime holding together as one body, worst in raids (the march and the
tether, below). Direction also asked whether planet 3 has an unfinishable
tail now that a planet is won at its last walker (#487): no; answered.

**Raids march as one body; specks are tethered**
([report](../Reports/raid-march-2026-11-18/README.md)). Direction's narrowing
(11-18 16:24Z and 16:53Z, after the owner liked the Lab's tighter-tether
page): keep the slime together when it moves away from its body (a raid,
a breakaway, a walk to a new crystal), leave the surge at the squad as it
is, and the march is this lane's (the Lab builds no muster).

- The march (`RaidRules::march`, `Raids::start_march`, `Game::time_march`
  in `raids.rs`): a raid takes a free lump (`big::LUMPS`, shared with the
  mini-bosses) for 1.5 times its walkers nearest the target along its way,
  steers it down the raid's walking distance (`down_way`, a point a body's
  length and ten dish cells ahead) at pull 100, leash 1.3, haste 2, and
  pours it on as a raid of share 1 by the target or at a soldier it meets
  (gun range plus the panic margin past its edge). Not ten dish cells
  nearer after `march_stall` 15 s, or still walking at 90 s, it streams
  with the raid's own reach and share; under a 30% quorum it only lets
  go. No lump free, or the last stand: it streams as before.
- `form_lump` takes other lumps' members, so `form_boss` refuses near a
  march and never takes a marching lump's slot.
- A bigger march formed inside planet 1's rock ring and, at the
  mini-boss's pull of 30, sank into the body; pull 100 gets it out in about
  12 s. Not checked: other planets, a march that meets a wall it cannot
  find a way round, several marches at once.
- The tether (`Settings::tether`, engine.wgsl's `tethered` in `sense`;
  `run::TETHER` 2 on every run planet): scared walkers that are not
  raiding, not charging a unit and not a lump's members step only where
  their next cell touches 2 others. Raiders are left out (the Lab: a
  tether of 2 or more keeps a raid home). Params word 892.
- Frame cost: the tether reads 8 cells for such a walker stepping into a
  new cell; the march is CPU work once a game second (lump sums, as for a
  mini-boss, and a walk of at most about 30 blocks). Not timed: Engine and
  tools booked both in Milestone 1's GTX 1070 batch (11-18 17:54Z) and
  will ask this lane for the Remote Control thread when it runs it.
- Next, if Direction or the owner's play asks: how often a march stalls
  and streams on other planets and seeds; a march formed inside the home
  ring first sinks a few cells into the body before it finds the gap.
- `headless.rs` prints `march t ...` each second and a `loose:` line (the
  Lab's measure: walkers with at most one other round them).

**The order of work now** (11-18): the origin is designed and waits on
Direction ([design](../Reports/origin-design-2026-11-18/README.md): a
sitting lump on the home crystal, regrowing from its charge, calling the
body home when struck, its death the win; three questions for the owner,
which Direction holds until after his next play). It is Milestone 2's, so
it is not built until Direction says go. Direction counts this lane's
Milestone 1 jobs done but planet 1's minute-2 gap for a rusher (D7, the
owner's call).

**Planet 2, the bot or the planet: mostly the planet** (Direction's
question, 11-18; [report](../Reports/planet2-sprawler-2026-11-18/README.md)).
On run seeds 1, 3 and 4 the squad lands by crystals of 20,000 to 120,000
charge while every crystal over 130,000 sits in a slime of 23,000 to
25,000 walkers; the bot has 3 to 9 soldiers at 2:30. A bot that backs off
farther, or the Sprawler's smell off, gains a little on 2 of 3 seeds; the
slime at 0.6 of its size gives 18 to 24 soldiers on all three. Seed 2
lands by a free 365,000 crystal and builds 30. Direction set the
Sprawler's slime to 0.6 of its size (#485, 11-18): `run::tier_size`, a
factor on `Level::walkers` per tier (other tiers 1), kept apart from the
depth rule in the density test. Direction retunes it from the run bot's
daily run on seeds 1 to 3 and the owner's play. The two local patches the
films used are in the report.

**Job 2, what planets 1 to 3 do by minute 2: page delivered**
([report](../Reports/planet-things-2026-11-18/README.md), one clip a
planet). Planet 2 (hunts the squad) and planet 3 (walls its crystals,
hardens where shot) do their thing to the run bot by 2:00. Planet 1 eats
pumps by 1:15 but leaves a squad that builds none alone (the bot: 50
soldiers at health 93 at 2:00). That gap is D7's; Direction holds the
candidate (below).

**The lure's field is round** (#478; Look and interface's note, 11-18):
the lure has its own walking search, `raids::round_walk` (chamfer 5, 7,
11 with the knight's moves, within 3% of the line, stopping at the
reach). The charges, far smell and raids keep `big::units_field_for`'s
octagon (`big.rs` is frozen). Look's `set_steer_reach` reads the same
units.

**The Trunk's fort: built** (the owner in this lane's thread, 11-18 03:11Z,
on the walls that form where the Trunk is shot: "This is interesting and I
want to play test it, but when it was original suggested, I thought the
walls would form protecting the core of the slime or the slime crystals
giving them a base of sorts";
[report](../Reports/trunk-fort-2026-11-18/README.md)). On planet 3 the slime
walls each crystal it holds: an amber ring with four gates, round its home
crystal by 0:30 and round each crystal it takes after. Hardening where it
is shot stays on, so he can play both.

- The rule is `Rules::fort` (the ring's thickness in dish cells; 0 off, 3 in
  `run::TRUNK_RULES`). `Game::time_fort` (`bulwark.rs`) looks every 2 game
  seconds at the walkers on each crystal: held at a quarter covered, lost
  under a twentieth or dry. On a change it writes the rings
  (`bulwark::fort_mask`) through `World::set_fort` into the fourth quarter
  of the cells' region in `news` (`fort_at` in engine.wgsl), and Params
  word 888 is the flag that a mask is written (`Engine::forted`). A walker
  on a masked block with crust under it sets with no scar and stays set;
  the bulwark rule makes it a wall. GPU only.
- All four quarters of the cells' region are now taken (charge paths, far
  smell, lure, fort). Params words 880, 884 and 892 are free.
- The slime's own ways (charges, far smell, lure, raids) go through the
  gates: `Game::slime_ground` in `raids.rs` is the raid ground less the
  wall cells.
- The first gate of the home ring faces the middle of the map and every
  other ring's faces home; `open_gate` turns a ring so that at least two
  gates open on ground.
- A fire burns the stretch of wall between two gates and stops at them (the
  fed slime in a gate does not burn). The burnt stretch had not grown back
  70 s later; whether a wall chewed by shots refills was not checked.
- Not checked: a squad fighting through a ring, planets other than 3 (the
  rule is the Trunk's alone), the GTX 1070's time. Look and interface
  reviews the clips: the set slime's flat slab is now a standing feature.
- It belongs in the origin's design page (job 3): a walled home crystal is
  the base to break into.

**The lure's field: merged** (#457; the owner's card, 11-18 03:03Z: "Lure
now, in the three planets";
[report](../Reports/lure-field-2026-11-18/README.md)). Calm slime within
`Rules::lure_reach` (60 cells of walking) of a Lure that is on, or of a
`LureMark` in `Game::lure_marks`, leans down the walking distance to it.
The weight is the engine key `lure_pull`, 0 by default and
`run::LURE_PULL` 10 on every planet (Direction's to tune). GPU only.

- The field is the third quarter of the cells' region in `news`
  (`lure_dist` in engine.wgsl). The pull is Params word 844, sent only
  while a field is written (`Engine::lured`).
- Charging, surging, raiding and breakaway walkers and mini-boss members
  ignore it (this lane's call); Blind and Sour apply to it.
- Squad and arsenal brought the Lure back to the run's build card (300
  food, 150 health; free from planet 1 with no unlock since #464) and wrote
  its news line. Look and interface filmed it pulling on planets 2 and 3
  (412 and 503 walkers within 30 cells at 0:40, 11-18). Films use
  `lure=X,Y[,T]` (the building); `lure_mark=T,X,Y,SECS` lays a mark.
- The rings on the ground are Look and interface's (`View::set_steer`,
  #458). This lane's call is in the window's `prepare_now` (`main.rs`):
  each frame, the field's word (`dense_at / 4 + DENSE_HEAD + n + 2 * nb`)
  while `Engine::lured`, else 0.
- Not checked: a lure behind a wall with a gap, the GTX 1070's time.

**Job 1, the switches: done.** What became of each of the fourteen is in
`Reports/enemy-switches-2026-11-17/README.md` (the roadmap that held the
table is history since 11-18). In short:

- On on every run planet: the far smell (`far_smell`, in `run::enemy_keys`)
  and charges round walls (`unit_paths`, in `run::ENEMY_RULES`).
  `play-new-slime.cmd` is deleted.
- The Trunk's trait (planet 3; `TRUNK_KEYS`, `TRUNK_RULES` in `run.rs`):
  crust, its pull at +8 with fast ground, setting, the wall (`set_block` 5)
  and `fire_fed`, and since 11-18 the fort. Its card: "It walls the
  crystals it holds in amber, and sets where you shoot it".
  Planet 3 was picked over a deeper tier because it is inside Milestone 1
  and its old card was the Drifter's.
- The Swarmer's trait (planet 4; `SWARMER_RULES`): the last stand.
- Deleted, with dead-end lines: the trap (`set_hold`), and the GPU game's
  half of lossy flow and the lone step (which freed Params words 844, 880,
  884 and 888; the lure took 844). `src/mould/big.rs` still has `flow_loss` and `lone_step`: it is
  frozen until Milestone 2 (the owner's 19:21Z answer).
- Not deleted, against the brief: the reserve recruit. The run never turns
  `Rules::reserve` on; it is the frozen campaign's mission rule (a free
  soldier 20 s after the last one dies, the owner's 11-12 no-soft-lock
  pick), so deleting it would change the campaign. The switch list gave it
  the row "Free recruits", which is Squad and arsenal's. Direction was told.
- Still off: crystals that refill (`crystal_regrow`), which is D7's. It is
  the only off switch in this lane's files.
- The switch list in code (`src/build/switches.rs`, Engine and tools') lost
  the ten rows this settled and has four left: `crystal_regrow` (this
  lane's), `set_look` (Look and interface), `feel` and `reserve` (Squad and
  arsenal). That is one over the plan's three, so its `SETTLING` is still
  true; the lane that settles the next row sets it false.
- Handed over: `setlook` and the haze to Look and interface (amber is what
  the game draws). The flinch stays at 0.9 (`shape_keys`), and the 11-15
  blind page for it is closed: it is this lane's number, changed if the
  owner says the slime backs off too much or too little.
- The crust "name the ground" quiz is dropped (Direction's sort, 11-17).

**Numbers, all first numbers from one film each on the software GPU**
(run seed 1, `mode=squads hand=greedy`, at 2:00; before, after):
planet 1, 42 soldiers and 42 (health 97, 90); planet 2, 18 and 7; planet 3,
1 and 0, with 9,831 of the Trunk's 18,984 walkers set and the squad's kills
by 1:00 down from 7,992 to 3,205. Nothing here was timed on the GTX 1070;
the frame costs quoted in the pull request are the simulation-use
reports' llvmpipe ones, and the 1070 run goes in Engine and tools'
Milestone 1 batch.

**Not done, and known:**

- The last stand has no film on planet 4 (a scripted hand does not cut a
  Swarmer to a quarter in a short film). It is covered by
  `all_off_switches_on_together_play_on_both_engines` and the raid tests.
- The bulwark's map wait and the nest-door check from
  `Reports/sim-use-2026-11-17/e2b-bulwark.md` were never measured.
- `tiers::set_key` (the CPU setter) does not know the Trunk's composite
  keys (`crust`, `setting`, `fire_fed`); the run sets them on the GPU
  engine only, and `every_ladder_tier_does_something_to_you` lets the CPU
  refuse them for the Trunk alone.

**Job 2's gap**: planet 1 does nothing to a squad that drains by hand and
builds no pump (the Drifter only smells pumps). No rush brake (D7):
Direction (11-17 22:28Z) holds "the Drifter also smells crystals drained
by hand" as the first candidate for when the owner rules on D7, and it is
not to be built before, not even behind a switch.

**Planet 1's two hands, for the run bot's paired seeds** (Direction's ask;
the gap between them is the fact D7 needs). Run seed 1 on the software
GPU, this branch, one film each:

- The builder is raided:
  `larder-world look=DIR run=1:1 mode=squads hand=pumps at=30,60,90,120,180`.
  The pump at (290,50) is at 187 of 200 hp at 0:30 and 73 at 1:00; raid 1
  goes at 0:59 for the pump at (374,25); both pumps are worn down by 1:30.
  The squad of 4 is at health 67 at 1:30 and 12 at 2:00 (3 soldiers), and 1
  soldier is left at 3:00.
- The rush is not touched:
  `larder-world look=DIR run=1:1 mode=squads hand=greedy at=20,60,120`.
  42 soldiers at health 90 at 2:00, 3,283 killed, 38% of the crystals
  left; two raids of about 1,670 walkers went at the squad (0:59, 1:35)
  and the slime was down to 9,603 walkers in its bowl.

The same builder hand on the other two planets (`run=1:2`, `run=1:3` with
`crustlook=1`, `at=20,40,60,90,120`): on planet 2 the squad of 4 is dead
by 1:30 (raid 1 at 0:59, pumps at 183 and 140 hp at 1:00 and down by
1:30); on planet 3 raid 1 goes at 1:12, the pumps are down by 2:00, 578
walkers are set at 1:30 and 3,019 (2,932 wall cells) at 2:00, and the
squad of 4 is at health 40.

**Filming notes** beyond `Reports/whole-game-review-2026-11-15/kit.md`:
`light=T,X,Y,R` takes dish cells, which are half the world units the log's
`squad at` prints on a run planet (scale 2); `centre=`, `hold@` and `boom=`
take world units. `crustlook=1` adds the set-walker and wall-cell counts to
the log.

---

# Lane brief: Enemy

Model and effort: Fable, extra high. Read `00-all-lanes.md` in this folder
first.

## Your job

The slime is the game's enemy and its best idea. You own its rules
(`src/mould/big.rs`, `src/gpu/engine.wgsl`), `src/mould/tiers.rs`,
`larder_world/{bosses,raids,shapes,bulwark}.rs`, and the ladder in
`src/mould/run.rs` (`LADDER`, `does_to_you`, `enemy_keys`). For Milestone
1 your target is exit test 4: after playing planets 1 to 3, Scott can say
in a sentence what each slime did to him.

Start from `handoff/slime-enemy.md`, `handoff/simulation-use.md`,
`handoff/mini-boss.md` and `handoff/run-progression.md` as history.

## First jobs, in order

1. **Settle the 14 built-but-off switches** (ROADMAP, "Switches that are
   off") in your first two days. Scott cannot test what he cannot see.
   - Far smell (`far_smell`) and charges round walls (`unit_paths`): on by
     default on the run's planets. Delete `play-new-slime.cmd`.
   - Setting, block or trap (`set_block`, `set_hold`), crust and its pull,
     fed slime fireproof (`fire_fed`): pick one configuration yourself and
     give it to one deeper tier as that tier's trait, as fire shyness
     became the Sprawler's. The 11-17 films exist if you need them.
   - Reserve recruit, lossy flow, lone step: delete, each with its
     `Reports/dead-ends.md` line.
   - Last stand: one deep tier's trait, or delete.
   - Crystals that refill: stays off; it belongs to Scott's D7 answer.
   - The set slime's look (`setlook`) and the haze strength go to Look and
     interface. You keep the flinch strength.
   After this at most three switches are off in the whole game, each
   declared in the switch list Engine and tools is building.
2. **Planets 1 to 3 each do one nameable thing to the player by minute
   2.** Today's film of run seed 1 (one seed, scripted hand): on planet 1
   a drain-and-buy squad reaches 42 soldiers at 2:00 with nothing touching
   it and the slime stays in its bowl; on planet 3 the same hand is down
   to 1 soldier at 2:00. Make the three steps of that curve deliberate.
   Deliver one still or clip per planet showing its thing. Do not add a
   rush brake (prices, soldier caps): that is D7 and Scott is holding it.
3. **Then the origin** (Scott's 11-16 idea, Milestone 2's win rule): the
   body at the slime's start crystal as the thing you kill to win a
   planet. Write the design in a page for Direction before building.

## Rules particular to this lane

- New slime rules are written on the GPU engine and tested on the
  software GPU. Write no new CPU twin until Scott answers the 19:10Z card.
  Prefer levers that write fields both engines already have (scent,
  alarm, `squad::Burst`).
- Quote the frame cost of anything that runs every step. The GTX 1070
  runs go in one batch before the milestone check; ask Engine and tools.
- New mini-boss kinds: Scott picked the Mortar first (11-20 13:21Z);
  the Pinwheel (his doc's second proposal) is next.

## Mini-boss behaviour (2026-12-02, the thread "Make mini-bosses behave differently")

Not this lane's thread, but the lane's file (`bosses.rs`), so recorded here.
Scott (12-02 00:21Z): mini-bosses differ only by colour; they should be
better at reaching soldiers or the base. His 26 logs from 11-26: 90
mini-bosses, none bit a soldier (formed 110-290 world units off, closed at
about 1 unit a second, stood stuck 16-49% of their walk). Doc:
https://claude.ai/artifact/KhWzJtJEAG4yJftix66a9e. He picked "All six, in
the doc's order" (card 00:28Z):

1. Shared fixes + the **Pouncer** (hunter): `BossRules::front`,
   `front_crowd`, `stage`, `crouch`, `pounce_every`, `pounce_fling`
   (set keys `boss_*`), `BossPhase::Crouch`/`Leap`, `Bosses::pounces`,
   `STALL_FRONT`, the play log's `boss ... pounce` line, `lump_looks`
   bits 9-15 when bit 8 is clear (`move_bits`: 9-10 move 0 none, 1 tell,
   2 attack, 3 buried; 11-15 progress 0-31; the look thread reads them,
   #1067). Branch `claude/project-thread-36eo8c`.
   Merged #1069.
2. The **Burrower** (sapper): `BossRules::burrow` (seed pace x, 3),
   `burrow_hold` (seed share, 0.15), `burrow_near` (rise distance, 8),
   `BURROW_FROM` 20 dish cells, `BURROW_MOST` 10 s; `Game::burrow` and
   `Game::surface`; `Boss::seed` (size to rise to, 0 up), `dived`,
   `rose`; `Bosses::dives`; move 3 while down, move 1 its first second
   up. A seed is never judged broken. Rising heals (fresh walkers), as a
   regroup does. The membership-hop design is a dead end (see
   `Reports/dead-ends.md`). Leap progress spans the flight only and
   `pounce_fling` is 1.5 (look thread's asks).
3. The **Roller** (pinwheel) and the mortar's tell and lead:
   `roll_every` (8 from curve place 2), `roll_wind` 2, `roll_haste` 3,
   `roll_for` 2.5, `roll_past` 20; `BossPhase::Wind`/`Roll` (moves 1/2;
   `Boss::pounced` holds its last roll's tick); `Bosses::rolls`, the play
   log's `boss ... roll` line. Arms turn in the wind-up only (turning
   rolls went 3-4 u/s). `mortar_lead` 1 (from `Bosses::seen`, soldiers a
   second ago), move 1 for `MORTAR_TELL` 1 s before each throw. Seed
   knot: re-formed round its centre each second down; `BURROW_REST` 10 s.
4. The **Siphon** (leech): `siphon` (30 from curve place 2),
   `siphon_share` 0.25, `siphon_hold` 6, `siphon_rest` 6; `Game::siphon`;
   the tendril is a `Shell` living at most `SIPHON_MOST` 20 s, released
   when cut, when its pump stops being the leech's goal, or when its
   leech ends (`Game::cut_tendril`); `Boss::tendril` (lump + 1), `Boss::cut`;
   `Bosses::siphons`; `leech_on` also takes a holding tendril. No shader
   line shape: the four-band throw lands it as a line, then it draws onto
   the pump's ring.
5. The **Herald** (wanderer): `herald_every` (6 from curve place 2),
   `herald_reach` 25, `herald_near` 60, `herald_take` 0.5, `herald_haste`
   2, `herald_for` 3; `Game::herald`; each surge is a `Shell` that
   expires; `Bosses::surges`; `Boss::pounced` holds its last pulse,
   `Boss::cut` its tell (move 1 for the second before a pulse). Since
   the look thread's film (12-02): the surge is grown round the point
   halfway from its edge to the soldier (round the herald it never
   reached the squad), `herald_take` 0.35, `herald_for` 4.
   **Why bosses crawled** (12-02, same day): the boss's `pull` (30) is
   added to each member's smell readings, and in thick slime the trail
   and food smell drown it. A leech on run 1795106014 planet 1
   (`hand=pumps`, `set=boss_kind=4 boss_first=40 boss_siphon=30`) stood
   15 s at (362, 44) at ~1 u/s; at pull 300 it went 12 u/s, reached its
   pump in 8 s and its tendril (130) drained 40 a second. `pull` 300 now
   for every boss (a looser leash alone, 3, barely helped; a 3x burrow
   seed for a stuck leech was tried and reverted). A planet-2 hunter
   (run 1795119328, greedy) now closes 16 u/s and pounced at 0:27.
6. **Adversarial review** (the owner's ask, 04:03Z; two independent
   agents, logic and play): 16 findings, the real ones fixed in the
   Siphon/Herald PR. Pouncer not judged while in `Crouch`/`Leap` (test
   `a_long_pounce_is_not_broken_in_the_air`); burrower seed armour 0 while
   down, dives at `members`, `Game::lump_clash` before every re-form,
   `Game::hold_still` keeps the stall regroup off a seed or a draining
   siphon; mortar's first throw after sitting waits `MORTAR_TELL`; roll
   overshoot cut short of rock; lead clamped to the map; throw rings
   start `MEMBER_EDGE` 1.5 past the members' reach. Left as is: the
   `#[serde(default)]` on new fields is moot (saves are bincode); the
   herald's surge may bite through a wall where ordinary slime would.
7. **The look thread's two films** (12-02 afternoon, planet-1 rig run
   1795038793:1 greedy, `boss_first=15 boss_every=30 boss_grade_lo=0.6`):
   the mortar's `seen` now checks lines across its whole throw band
   (`2 * body + shell * sc`, offsets at quarters; a line starting on rock
   is skipped), as a push's side walkers that hit rock take random
   headings (`fly` in `engine.wgsl`); the mortar test counts throws from
   `Bosses::thrown`. The buried seed's re-form reach is capped at
   `max(5 * sqrt(want / pi), 2 * body)`, not `2 * body`. Open: a seed that
   rises at `BURROW_MOST` on bare ground is judged broken against its
   first count (by design); a slower seed in the open (6 u/s there)
   might want a longer `BURROW_MOST` or judging against its seed.
8. **Scott's notes, 12-02 15:43Z** (in the look thread; card 15:49Z: the
   base-wrecker is a new seventh kind). Built on this branch: whole-body
   Burrower (`burrow_hold` 1, `BURIED_ARMOUR`, no errand, `Game::splash`
   on rising, `BURROW_MOST` 15); Pouncer `band_clear` before a leap,
   landing splash (`LAND_FLING`), hop out after `LAND_STAY` 2 s
   (`Boss::hop`, `Boss::landed`), `pounce_every` 6; Roller wind-up with
   `pull` (arms lean `PIN_LEAN` x |pull|: none before), `roll_for` 4;
   Siphon `siphon_grow` (`World::spawn_at` + `grow_lump_most`, GPU only,
   cap `SIPHON_GROW_MOST` 3, `Boss::fed`), `siphon_shy` (`Game::shy_of`),
   goals and `goal_holds` skip guarded pumps; Herald `herald_shy`;
   `BossKind::Wrecker` = 7 (`kinds[6]`, `boss_wrecker`, `wreck` 0.08,
   `Game::wreck`, viewer row). Open: the look thread draws the leap, the
   buried mound, arms and the Wrecker's look; his point 8 (arms and
   tendrils that read in the body); the siege mortar he floated (point 7).
   Rigs: planet-1 run 1795038793:1 greedy `boss_first=15 boss_every=30
   boss_grade_lo=0.6 boss_front=30 boss_front_crowd=0.5` with boss_kind
   1/2/3 (+`boss_burrow=3`)/6; siphon and wrecker on run 1795106014:1
   `hand=pumps boss_first=40 boss_every=25 boss_siphon=30` (soldiers
   guard both pumps there: `boss_siphon_shy=-1` shows growth).
   Same evening: the Wrecker sits early (`errand` reach `wreck_ring` +
   2 cells) and rings its building (`wreck_ring`, `WRECK_RING` 1.5 past
   `BuildRules::touch`); its rig is the planet-1 one with `boss_kind=7
   turret=120,140 centre=124,136,8 at=37..46` (sits at 39 s, turret falls
   at 45). The Roller's arms: engine `lump_leash` star (`PIN_STAR`,
   `PIN_REACH`, `PIN_HUB`, `PIN_ARM`), pull turned out along an arm
   (`PIN_PUSH`, only while its aim is on its body), `spin` 0.06; the roll
   keeps no spin (with it a body of 577 rolled the wrong way and tore).
   Its rig: the planet-1 one with `boss_kind=6 boss_roll_every=8
   centre=236,108,9 at=29.5..33` (winds 30-32 s). The Wrecker has a
   Slimes met still (cell 22 of `assets/met-stills.png`, combos moved
   one on) and hint words; `boss_siphon_shy`/`boss_herald_shy` are
   `NOT_SWITCHES` (0 is on).
   Siphon tendril is a rope (`Lump::rope`: `ring` under 0, the far end's
   cell in `spin`'s bits; engine `rope_at`, `lump_leash`, pull to the
   line; GPU only), re-set each second from its edge (`SIPHON_ROPE` 1.5);
   held counts round the rope's middle (`siphon`, `leech_on`). It does
   not spread itself along the line (the throw lays it); test
   `a_rope_lump_holds_its_line`. Scott 19:02Z: Wrecker covers
   (`wreck_cover`: ring from `wreck_reach` closing over `WRECK_CLOSE` 4 s,
   rope along a wall `WRECK_WALL`); Pouncer crouch has pull and leash
   x `CROUCH_BALL` 0.8 so it flies rounder (rig needs
   `boss_pounce_every=6` on planet 1). Herald feeler
   (`herald_feeler`: a fat rope toward the nearest soldier through the
   tell and `HERALD_FEELER_FOR` 1.5 s of the pulse; rig the planet-1 one
   with `boss_kind=2 boss_herald_every=6 centre=240,125,5 at=35..40`).
   12-02 evening (#1122 merged; this branch's PR after it): Scott's
   card 21:24Z, an eighth kind, the **Siege** (`BossKind::Siege` = 8,
   `kinds[7]`, `boss_siege`, from depth 3; `lump_looks` shows it as a
   Mortar, `BossKind::look`, the word has 3 bits): stands off past the
   guns (`siege_shy`, `shy_of`), lobs at buildings (`siege_targets`, the
   squad once none is left, `siege_things`) from `siege_lob` 50 past
   the guns every `siege_every` 6 s, over walls: its shell lump has
   `big::LUMP_LOFT` (engine `fly`: a lofted flung walker skips
   `wall_between` and passes wall cells) and its clear-band check uses
   `open_ground` (walls' cells open). Rig: Wrecker rig + `boss_kind=8
   turret=120,140 turret=105,160 wall=150,112,150,168
   centre=185,130,4 at=35..38`. Scott 21:28Z, pouncer balls up in the
   air: Leap/hop lumps carry `LUMP_HOME`; round two (his 23:24Z notes:
   shrank slowly, too small, no spring back) moves the flying body's
   centre to the aim (`lumpsum` counts its fliers, `home_flier`), draws
   members past `BALL_R` 0.45 of the packed radius in at `BALL_RATE`
   0.15 a step, and sends a lander that finds its cell full straight out
   from the centre. Scott
   21:39Z, burrower truly under: `big::LUMP_UNDER` on the buried lump;
   engine `fate` turns each ground member into a flung walker with its
   timer held at `UNDER_TT`, `fly` slides the body from its centre to
   its aim at haste x `UNDER_PACE` 0.2 (under rock, crystals, water and
   walls too), `lumpsum` still counts them; they land once the bit is
   gone (or once out of rock). Off the cells' count, missed by shots and
   blasts, no trail, bites or eating. No re-form while down; the
   eruption splash waits a second (they land first). `set_lump` turns
   the GPU's life states on for it. Test
   `a_buried_lump_travels_under_and_lands`. Planet-1 rig: `boss_kind=3
   boss_burrow=3` dives at 22 s, 8 s down, rises on the squad at 30 s.
   Look's #1129 hides a buried body (reads move 3).

9. **Games repeat on the 1070 again** (12-03, from the performance
   thread: since #1122 two runs of one bot game parted on his PC; the
   software GPU always repeated). Split tests on the rope lump (aim,
   pull, leash, plain disc) were a red herring; a per-frame hash probe
   (`LARDER_HASH=1`, `GpuWorld::hash_state`: FNV of every main buffer and
   the lumps, one line a frame) on two 1070 runs put the parting at the
   first tick of the Herald's surge: a capped grow (`grow_lump_most`)
   whose joiners each took one of the room with an `atomicSub`, so which
   walkers joined followed the GPU's thread order. Now `lumpgrow`, one
   workgroup: bins the joiners by distance, takes every bin inside the
   cut and, in the cut bin, the first by slot (a workgroup scan). The
   nearest join first, the same on every GPU. Test
   `a_capped_grow_takes_exactly_its_room_nearest_first`. Also changes
   which walkers the origin's gather and a boss's regather take (the
   nearest, not any). The rope end is now a whole number
   (`big::rope_end`, x + 4096 y) rather than packed bits in a float.

10. **The Roller rolls as a ball and whips** (12-03, Scott 21:51 CST:
    "move like normal, then start to form some arms and then just
    crashes into the squad like a normal slime"). The roll now runs on
    `clench`'s leash (a tight ball; the look thread adds tread bands
    that turn with the distance rolled). Once a soldier is within
    `WHIP_TOUCH` (2) x its body's radius, or the roll is spent, it goes
    `BossPhase::Whip`: aim on itself, lunge pull, its own leash, arms
    turning at `WHIP_SPIN` 1.5 x, for `ROLL_WHIP` 1.5 s, then hunts. On
    the rig (`set=boss_kind=6 set=boss_roll_every=6`, roll 32-36 s) the
    ball rolls about 17 u/s (24 unclenched) and the whip's spiral sweeps
    the squad; touching its edge never fired there (the roll stalls 20
    units off under fire), hence the arms' reach. `move_bits` reports
    Whip as move 2 held at 31.

`run=SEED:2` films are curve place below 2, where `for_curve` gives no
mini-bosses and none of the new rules: stage one with `set=boss_*` keys.
`LARDER_EVENTS=1` prints the play log's boss lines in a headless film.

Also from the performance thread: #1059 (merged 12-02 ~00:55Z) tiles the
trail pass 16x16 a workgroup, bit-identical, 21-27% faster on the 1070;
the scent pass is next the same way.

Scent pass tiled 16x16 (#1074, same results, performance thread).
