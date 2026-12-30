# Engine and tools: the lane's handoff

Rewritten 2026-11-28 by the new Engine thread (account move, plan
[`Reports/plan-2026-11-27/README.md`](../Reports/plan-2026-11-27/README.md),
steps 3 and 4). The lane brief and the state log from 11-17 to 11-27 are
in [`engine-and-tools-2026-11-17-to-27.md`](engine-and-tools-2026-11-17-to-27.md):
read it for how a tool came to be, not for orders.

## What the lane owns

`src/gpu/mod.rs`, `larder_world/{turn,world,score,rules}.rs`, the window's
`main.rs`, `headless.rs`, `hands.rs`, `src/mould/playlog.rs`, CI
(`.github/workflows/`), `scripts/`, `play.ps1`, `wiki/lint.py`; by use, the
bots: `strat.rs` (the strategy and run bot), `league.rs`, `runbot.rs`.
Squad and arsenal writes the turret-design part of the bot in these files
(#887, 11-28).

## Milestone 2 tests this lane serves

1 (the run bot wipes every step out), 3 (the curve by step and pip), 4 (save
and resume of a star-map run), 5 (60 fps at 4K on the GTX 1070).

## State, 2026-11-28

- **12-15, the bot thread hands its work to this lane** (CLAUDE.md: the
  bots fold into Engine and measurement after Dec 16). Scott's aim, his
  cards 12-04 and 12-10: the run bot wins steps 5-6, Hard included ("Keep
  at Hard"); steps 7-8 keep their difficulty; he wants choices learned,
  not hand rules (12-01), and a harder slime is fine: the bot must get
  better (12-02). The rule: a bot piece goes on in the run plan only when
  it wins paired whole games (`research/drills/arm_pairs.py ROWS`, sign
  test; won sooner > open with more alive > lost later).
  - **On in the plan**: the opening look-ahead on steps 5-6 only
    (`ahead=30:30::600` in stages 5 and 6 of `scripts/run-bot-plan.txt`,
    mirrored in `runbot.rs` PLAN; a test keeps them equal). ahead4: 18
    better, 4 worse (p 0.004; Fair 12 of 12 won). Cost on the 1070: 1.4-2.7
    wall s a game second for 600 s; run its curves at -Parallel 2.
  - **Open: wave1** (`research/drills/wave1-arms.txt`, Hard steps 5-6,
    seeds 1-6, 3600 s, LARDER_OBS, logs kept): main against `every15`
    (`ahead=30:15::600`), `see60` (`ahead=60:30::600`) and `noahead`
    (`ahead=0`). Why: on cd77a44d (storm5) the plan lost all 10 Hard
    games, and in 5:3 one strike took 19 of 20 soldiers in 4 s at 131 s,
    after the look-ahead chose at 100 s (seeing to 130) and at 130 s.
    Read: if `every15` or `see60` beats main on Hard pairs, it replaces
    the stage dial (plan file and PLAN), then a Fair check; if `noahead`
    ties main, the look-ahead no longer pays on today's Hard (#1327,
    #1331's half-size landing) and its cost should come out of the plan
    after a Fair check. Main moved since storm5, so compare only within
    wave1.
  - **What kills Hard squads** (films and logs): the economy trap (bank
    under 400 soldier price, no pump, at 2-6 min); hunters, surges and
    plain bites (Slime fights' lab #1340: Hard 5-6 squads peak at 10-15
    soldiers without the look-ahead, and the Swarmer's front takes 3-5 a
    map); the Burrower has no counter. The league line's `waves=` counts
    the hunt's waves (`waves.rs`), not the front's.
  - **Dead ends, all off** (`Reports/dead-ends.md`): the learned mover
    (12-02), storm-first, dodge, distil (a chooser fitted on the look-ahead's picks
    loses to the plan: obs1, hard2 91:117), jobs=2, sidestep, stormlow,
    stormbig, stormwalk, arc (Squad's cup dial). Off without a dead-ends
    line: learned postures (`learn=0.05`, dropped 12-02 for attacking 71%
    of the time on the food slime) and the micro dials press, kite,
    spread and late (12-03 curves 52ebcf8a, 111bb421: whole-game neutral).
  - **Next ideas, in order**: wave1's verdict; teach the plan the
    look-ahead's Hard picks (`ahead_read.py GAMES_DIR` on wave1's obs:
    its Hard gain was harvest over the plan's pick in 0-4 min, 45 of 57
    choices in hard2); an exit from the economy trap; a Burrower counter.
    Pairs on the 1070 carry noise while games part from themselves (the
    drift above).
  - Tools: `arm_pairs.py`, `ahead_read.py`, `ahead_fit.py`,
    `tune_read.py`, `curve_tune.py`, `rewind.sh` (branch drills);
    `pc-curve.ps1 -ArmFile` (dial arms per line). STRAT_DBG prints FIGHT,
    THINK, JOBS, EDGE lines a second, the look-ahead's branches included.
- **12-10, the soft-lock sweep** (`.github/workflows/softlock-sweep.yml`,
  `scripts/softlock_sweep.py`): every step on its own (`league=STEP:SEED:0:PIP`,
  the planet's clock and a minute), the run bot's plan, with STRAT_DBG; the
  reader fails on `how=open`, a game under a minute or no league line, and
  lists the Hard economy trap (bank under 400, no pump, bank not rising,
  soldiers standing; 120 s or more) without failing. Weekly (Sunday 03:41Z)
  and by hand; inputs steps, pips, seeds. It is also the difficulty
  ledger's bot command (`news/difficulty-ledger.md`, Direction): steps 1-3,
  Fair, seeds 1-3, on main and on the PR's branch. First full run 12-10
  (run 48654049926, 72 planets; a runner's apt failing to find
  mesa-vulkan-drivers is the runner's, rerun the job). PC queue while it
  was offline 12-10/11: bot endgame films, scav1 (Squad's scavenging,
  00b2016), the 1070 frame night (with #1279 before/after), hard3.
- **12-10, lane renamed Engine and measurement** (Scott's 21:32Z pick of the
  five-lane plan; brief `/mnt/project-files/lane-briefs/2026-12-10/engine-and-measurement.md`).
  Backlog, in order: (1) one 1070 night on all twelve steps, frame cost by
  step and render scale, with Look's Auto detail fix if it has landed;
  (2) the twelve-step soft-lock sweep, with the Hard economy trap (bank
  under 400, no income, no pump) as a candidate; (3) done 12-10:
  `play.ps1` holds the update while `planet.sav` exists (`Get-HeldSave`,
  `play.cmd update` overrides), and `Get-CiBuild` keeps the build already
  in `target\ci` for this code before going to the network. Then: a CI
  line for difficulty (his card 3), a `NOW.md` scorecard check, a save test
  on generated planets, the scorecard measured by Jan 4. Only this lane
  queues PC jobs, by a calendar in `NOW.md`.
- **12-29/30, the curve again and the late slide** (row 3,
  [`Reports/curve-2026-12-29/`](../Reports/curve-2026-12-29/README.md),
  #1480): 81fdcf835 (+#1478 on steps 4, 8, 10, 12). Safe 26/36, Fair
  28/43, Hard 8/28. Against 12-27: steps 1-6 7 better 1 worse; steps 7-12
  4 better 18 worse (p 0.004). Direction and Squad found the step 7-8
  cause: #1471's planet-2 Torch kept in the gun (13 of 16 won without it
  against 6, p 0.002); taken back in #1481 (c8fc00efa). Running: the full
  curve on 4150ece44 (#1479, sweep 52704249931), steps 7-11 on c8fc00efa
  (sweep 52833711179; Direction swaps these into the 4150ece44 curve for
  NOW rows 1 and 3), and Safe/Fair 7 and 9 on d91e8b30e (52714620264) to
  see which cell repeats, for a bisect if step 9 or later still slides.
  Table script: Reports/curve-2026-12-29 method (wins/finished, loss
  times, timeouts apart; paired sign test by step, pip, seed). Bot dead
  ends this stretch (`Reports/dead-ends.md`): push the small slime
  (`pushsmall`, both tries, #1470/#1474) and claiming a crystal on step 12
  when none is free (`claim`/`claimany`, #1476); lab branches
  `claude/pushsmall-1227`, `claude/claim-1227`, `claude/step12-pumps-1228`.
- **12-27, the curve and why the bot loses** (scorecard row 3,
  [`Reports/curve-2026-12-27/`](../Reports/curve-2026-12-27/README.md),
  #1461): Safe 33/36, Fair 33/46, Hard 4/29 on d91e8b30e, seeds 1-4.
  Fair losses were read with the play log and the bot's log (local
  replays; step 12 on scratch branch `claude/step12-botlog-1227`, whose
  sweep prints `BOT`/`PLOG` lines: run 52076792931, not for merge).
  Step 2 (now Slime fights'): front bites, every pump gone by t 70 and
  never back. Step 8 seed 3 and step 12 seeds 3 and 5: a buried Sapper
  rises under the squad (10 to 0 in 2 s). Step 7: the pumps go by t 200
  and the squad bleeds under the cornered lunge. Step 12 seeds 2 and 6:
  no pump held (seed 2 none all game), the slime grows to 400-500k and
  mini-bosses (pinwheels most) wear the squad down. Walking off a buried
  Sapper is a dead end at `boss_burrow` 3; the dial `unburrow` waits on
  branch `claude/burrow-dodge-1227` for Slime fights' slower-Sapper lab.
  Next bot jobs: hold pumps on step 12 (seed 2 "nothing safe to pump" all
  game) and the Attack read that says "gaining" while the slime grows.
- **12-22, look-ahead 60 s** (wave2, de935f7c, Hard 5-6, seeds 7-18, the
  1070, `curve-de935f7c-wave2.txt` on curve-out): see60 17:4 against main
  (p 0.007), so the steps 5-6 stages now carry ahead=60:30::600 (plan file
  and `runbot.rs` PLAN). Also 12-22: the 12-20 sweep's drop is #1382 (the
  formation fight), found with the sweep's new `commit` input (#1417);
  the born race fix #1412 repeats on the 1070 (f4: two pairs equal).
  arms.yml takes `commit`, `shards` and `budget` on dispatch, so a batch
  of 360 s games (about 33 min each on lavapipe) fits: Squad's formation
  batch ran as 64 shards of one game when the PC lacked memory.
- **12-16, wave1 read** (bot thread's Hard 5-6 test, run on the 1070 on
  53726462, `curve-53726462-wave1.txt` on curve-out, UTF-16): no arm won.
  see60 (ahead=60:30::600) 7:3 against main, p 0.34, 3 open to main's 2;
  every15 4:6; noahead 4:6 and loses far sooner (592 s mean vs 1051), so
  the look-ahead stays. wave2 (`research/drills/wave2-arms.txt`) reruns
  see60 on seeds 7-18 before any dial swap.
- **12-14, save test on generated planets** (week 3, Milestone 2 test 4):
  `a_generated_planet_saves_and_loads_as_it_was` (larder-world tests)
  lands run 3's steps 2, 5 and 9 as the window does, saves at 5 s, reads
  onto a fresh landing, saves the same bytes, and both play on 2 s to the
  same bytes (12.4, 28.0, 65.0 MB at the test's 1,250 walkers; 128 s on
  lavapipe). It holds within one build; test 4's across-build failure is
  play.cmd's update (held while `planet.sav` exists, #1275), not the save.
- **12-14, the PC is paused** (Scott 12-12 06:28Z: "pause any proccesing
  or testing on my local PC"). Nothing of ours runs there; queue nothing
  until he says resume. Waiting, in order: g (frame regression, 68402e8b6
  vs main, planet 8, detail 40, idle then boom, plus spread=0), f2 (news
  drift probe, `LARDER_HASH=1 LARDER_HASH_BUFS=news,walkers
  LARDER_HASH_CHUNK=65536`, #1346), the bot thread's wave1, h (#1343
  animal shading, steps 4-5, zoom 6/12), part b (#1279 Auto in real 4K
  windows). Long runs go to GitHub meanwhile: the 12-step sweep on main
  for Direction's holiday notes, run 49355282358 (12-14 18:02Z).
- **12-14, drift on the 1070, unconfirmed**: main 5:3 Hard parts from
  itself run alone; `news` parts first at a tick that moves (2228, 2406),
  walkers a tick later; the pass probe over 2198-2229 matched. Suspects by
  reading: `shield_press`'s capped `if ((w >> 24u) < 255u) atomicAdd(...,
  1u << 24)` (racy cap, can wrap) and `spawn_one`'s `atomicAdd(&occ[j])`
  crowd race. f2's chunked hashes name the cell block.
- **12-14, scorecard check** (week 2): `wiki/lint.py` `scorecard_current`.
  A `NOW.md` scorecard row with no date in Measured fails always; a row
  over 7 days old without "stale" fails only a PR that changes `NOW.md`
  (judged on its last commit's date), else warns, so nobody else's PR
  turns red as days pass.
- **12-11, save memory** (the look-ahead's OOM on the PC, ahead4): a
  step 5-6 planet save is ~170-250 MB (GPU buffers ~133 MB on 5:3 Hard,
  `news` 39 and `germ` 18 the largest; the dish 37 MB of values). `Later::bytes`
  grew the save to the world's bytes, then the tail's extend doubled it
  (the 496 MB block); `from_save` copied the world's bytes out again. Now
  reserved exactly and read in place. Measure with a scratch
  `eprintln!` of `stringify!($b)` and `size()` in `snap_fields!`.
- **12-11, soft-lock sweep first run** (run 48654049926, main of 12-10
  22Z, 2 seeds x 12 steps x 3 pips): no `how=open` anywhere. Real flags:
  step 2 Hard seed 1 lost at 15 s and step 12 Fair seed 2 at 51 s (under
  a minute); economy traps of 120 s+ on 1 Fair s1/s2, 8 Fair s2, 8 Hard
  s1; 9 Fair s1 ended at the clock with a 234k bank unspent. Three
  clock-length planets (9 Fair s2, 10 Fair s1, 11 Safe s1) hit the 180 min
  job limit on the software GPU, not a lock: now 355. Steps with no planet
  of a pip now print `skip=no-planet` instead of failing. The table goes to
  the job log too (artifacts and step summaries can't be read from a cloud
  session; the planet jobs' logs carry each league line).
- **12-11, difficulty-ledger check** (his card 3): `wiki/lint.py`
  `ledger_kept` fails a PR that changes `run.rs`, `route.rs`, `tiers.rs`,
  `guns.rs`, `turrets.rs` or `engine.wgsl` (whole file: a script cannot
  tell an Enemy pass from a look pass) unless it adds a row to
  `news/difficulty-ledger.md` (Direction's, #1285) whose bot column has
  `->` with a number on each side, or a commit carries `No-difficulty:
  <why>`. Per PR in the merge queue's batch, as the news rule.
- **12-09, fight readout** (the slime-fight thread's roadmap, phase 0, in
  this lane's files): `beaten t= n=` play-log line (`Cores::raids_beaten`
  rising), `LARDER_PLAYLOG=DIR` writes a league game's play log
  (`league.rs`), `research/fun/fight_readout.py`, and the hourly
  `fight-readout.yml` that commits `readouts/NAME.md` to the play-logs
  branch for each log without one. On; no switch.

- **12-07, difficulty rating on the end card** (Scott 19:05Z "add the rating
  key", after `Reports/difficulty-score-2026-12-07`): keys 1-5 or a click on
  the end card's row (`ui::Ending::rate`, `Hud::rate_row`, `HudEvent::Rate`)
  write `rate t=T n=N` to the play log (input.rs; the last pick counts).
  `research/difficulty/label_check.py` takes a rating over the sittings'
  words as the label (1-2 easy, 3 right, 4-5 hard). On by default, no switch.
  Next: once 20-30 planets are rated, fit the greedy bot score (`score.py`)
  to the ratings. Film: `FILM_RATE=N` in `film_ends`. ui.rs is Look's file:
  a small change, told through the PR title.
- **12-06, Old rock row and five cards a page** (Scott 05:56Z): `old_rock`
  (window key `slab_rock`, `levelgen::Gen::slab`) builds rock with no crag
  (the 3-cell slab) and no rise of the land to it, and its key forces the
  12-04 bands, no cliffs and rock in water in either order. Both Experiments
  pages hold at least `ui::EXP_PER_PAGE` (5) cards, stepping the page down to
  `EXP_SHRINK` (0.8) of the UI size if need be (start.rs and ui.rs, Look's
  files). No old slime row: the fast-spread thread found no older pace; it
  sends the keys if Scott picks a pace.
- **12-03, merge queue starts again on its own.** GitHub blocks
  `pull_request_target` by default in public repos from 12-02, so every
  labelled queue run ended in startup_failure from 12-02 22:56Z. A label now
  starts `queue-kick.yml` (plain `pull_request` [labeled]), which dispatches
  `merge-queue.yml` on main; the queue keeps no `pull_request_target`
  trigger. Its cron moved off the quarter hours (7,22,37,52), since GitHub
  was dropping nearly every `*/15` run. If the kick ever fails, dispatch the
  queue by hand: `gh api -X POST repos/sgladstein/Slime-Mold/actions/workflows/merge-queue.yml/dispatches -f ref=main`.
- **12-02, kit kills in `Game::killed`** (gun range thread's find): `Kit::bang`
  (blasts, mines, cords) now adds its kills to `Game::killed`, as guns,
  casts and trail burns already did; the tally's Device cause no longer adds
  `Kit::killed` on top. Play change: fruiting's hurt, endless kills and raid
  ends now see kit kills. Test `kit::a_blasts_kills_are_in_the_games_count`.
- **12-01, per-second play log line** (this branch, for the bot thread's
  imitation learning from Scott's logs): `near` a squad a second in
  `src/mould/playlog.rs` (aim and who aimed, dest, WASD steer, and the
  commander's 7x7 slime grid round the squad from the held grid). Also
  12-01: #1042 `pc-curve.ps1 -Decided/-Name/-Skip` (capped curve games);
  PC queue state in project memory `engine-lane-2026-11-29`.

- **Merged #889 (11-28 05:50Z)**: `push=40` (after 40 s with no harvest and
  no new 1% low, clear the slime's thinnest crystal; arms batch 1: longest
  stall fell in 7 pairs, rose in 0, p 0.008; batch 2: push=20 won 2 of 6
  planet 3 games against 4 for 40); the heart siege clears the live heart's
  own crystal; `league=run:SEED[:TO[:SECS[:PIP]]]` and `pick_pip` (that
  pip, else the nearest); every league line has `pip=`; arms rows
  `runN.PIP` and `dials=`; run-bot.yml plays seeds 1 to 3 times Safe, Fair,
  Hard, a stall over a minute is a WALL line (Direction's word), soft
  locks fail; one ore notice; the handoff lint. First runs by pip: Safe
  won 8 of 9 planets, Hard lost step 2 (Sprawler) on all three seeds, a
  finding for the curve page (Direction: Scott wants it harder).
- **The curve kit** (#898, #904 merged; arms PR open on
  `claude/project-thread-8iu6no`). `scripts/pc-curve.ps1` (the owner's PC:
  its own clone `slime-curve`, one planet a game `league=STEP:SEED:SECS:PIP`,
  arms from `$ArmDials`: main, builder, kite, kitecards, kitebuild; default
  main, kitecards, kitebuild; waits while he plays or `gpu-timing.lock`
  exists, resumes from its rows, `-Push` to branch `curve-out`),
  `.github/workflows/curve.yml` (the GitHub fallback, by hand only: a whole
  curve is about 280 games, tens of runner hours, so name the part and its
  time first), `scripts/curve_table.py` (the table by arm, step and pip, and
  the paired checks). First PC rows (c596e7c6, seed 1, main/builder): every
  Safe step won, Hard step 2 lost at 77 s, Fair 3 to 5 lost to the hunt
  (#895; `hunt_pull=0` kept 44 alive). Direction 06:51Z: a bot result, not
  a retune signal; the curve needs an arm with a real build, hence the
  kite arms. kitebuild still built no pump on steps 3 and 4: the builder
  dials' pump wait is the next thing to look at if it stays bare.
- **The scott arm** (Scott's own build from his 11-28 play logs: carbine,
  Split, Rate, Range, torch needle; Armour, Heavier shots, trigger, barrels,
  Fireproof): step 5 Fair full clock won seeds 1-3 where main lost all
  three; the curve's default arms are now main, scott, kitecards. Next:
  the whole curve (a4b06d73): scott 32 wins, main 18, kitecards 12, 15
  pairs to 1; so scott's build is now the run bot's plan (Direction 11-28),
  the nightly summary says the plan changed, and the curve's `old` arm keeps
  the plan before it. Curve arms now: main (= scott), old, kitecards. The
  curve page (test 3) can go ahead on the new plan's rows.
- **Wall in first** (open PR, `wallin=CELLS` in strat.rs): CI's planet 3
  losses since #901 are the hunt wiping 9 soldiers inside a minute, not a
  stall. One arc of three walls toward the heaviest slime in the first
  15 s; walled squads then burned on the Trunk's crust, so it is tried with
  `fire=0.5`. Seed 1 Fair, 300 s: plan alone wiped at 0:32; wallin=8
  wiped at 2:12 (all burned); wallin=8,fire=0.5 23 alive, slime 33k to
  10k. Arms batch 3 (planet 3, seeds 1-8, full clock): plan 2 wins, fire=0.5
  5, wallin=8,fire=0.5 7 (5 pairs to 0); the plan's own torch needles
  burned 297 of its 319 fallen. Both dials joined the plan (#930), with
  turret designs ranked by `league::design_power` and the `pumps` curve arm
  (pumps=4,more=6,hold=4) for the bot thread's steps 5-12 PC job.
- **PC strategy league** (`C:\Users\Scott\Code\slime-league`, detached HEAD,
  src tree `cb8d00f3`, the 11-22 build): paused 11-28 03:27Z with a `PAUSE`
  file (Scott allowed the Remote Control card). Two worker Pythons were
  running; delete `PAUSE` only after the clone is rebuilt on main.
- **Where long runs go** (Scott, 11-28 03:34Z): his PC when it is on and
  connected (Remote Control, the league clone), else GitHub's checks.

- **League film** (11-29, for the bot thread): `LARDER_FILM=DIR
  LARDER_FILM_AT=5,30,60 [LARDER_FILM_ZOOM=6]` on any `league=` game saves
  the window's whole-map and near pictures at those seconds (1280x800), so
  a league game with its run's upgrades can be looked at; the bare `look=`
  start has none and reads nothing like it.

- **The slime's counter shell** (`counter=1`, default on; the thread
  "Make the game bot smarter", 11-29): the league's shop buys
  `run::bring_shell` for the coming slime (Germ for the Sporer, Bomb for
  the Swarmer and Dozer, Flare for the Sleeper, Torch for the Sprawler
  and Trunk) before the plan's cards and fits it in the gun's first slot,
  bagging the last other card if a cheap gun's budget needs it. No plan
  had carried a Germ to the Sporer; with one the bot won its first
  step 7 games (lavapipe, seed 1 Safe). Review doc and road map:
  https://claude.ai/artifact/DQVT8SysMzYzCkpAmDNtXj.
- **The commander** (`think=1`, off by default until a PC curve beats
  today's plan; `strat/think.rs`, the same thread, 11-29, after the
  owner's "Any strategy that is just always build 4 pumps is bad"):
  every 5 s it reads the crystals (safe pumpable sites near home), the
  slime (size, gross growth, slime on each pump) and the squad (army,
  losses, kills a soldier learned in the game), picks a posture
  (expand, fortify, harvest, attack, fall back, mop up) held at least
  20 s, and rewrites the economy and timing dials the turn plays.
  `THINK_LOG=1` prints each decision and its numbers; the league row
  gains `think=E/F/H/A/B/M:changes` (seconds per posture). Hand-set dial
  tests (pumps, hold10, mop) are stopped: bot work builds this.
- **Observations for the danger net** (`LARDER_OBS=DIR`, the same
  thread, 11-29): a `think=1` league game writes
  `DIR/obs-STEP-SEED-PIP-PLANHASH.csv`, one row a thought (the
  commander's reads, its posture, a 7x7 slime grid round the squad from
  the squares the turn already read) with the planet's outcome. Trainer:
  `research/danger-net/train.py DIR` (numpy; held-out seed; must beat the
  base rate and the fight sum on log loss).
- **The danger net** (`think=2`, 11-29): `research/danger-net/weights.txt`
  (trained on job 9f54e493's 174 games; held-out seeds 0.30-0.41 log loss
  against 0.50-0.69 for the base rate; the fight sum told nothing) is
  read into the game with `include_str!`; `think=2` stops an attack when
  its chance of a win fell 0.1 in 30 s. `THINK_LOG` prints `pwin`. Retrain
  with `train.py DIR --hold 6 --out research/danger-net/weights.txt`;
  `danger_matches_the_trainer` pins one row's output.
- **Building rows** (`LARDER_OBS`, 11-30, owner: "how does it decide
  where to build the walls?"): the same game also writes
  `DIR/bld-STEP-SEED-PIP-PLANHASH.csv`, one row a building: where it was
  put (distances in gun ranges to crystals, pumps, home, the slime's
  middle; how far it lies between home and the slime; open ground round
  it; a 5x5 slime grid), thoughts it stood and worked, and its fate from
  the food ledger (placed, gone, fell, drew, paid, paid back). For a
  placement ranker; the 11-30 review (bot doc, "Review round two") warns
  that lifetime alone rewards hiding buildings, so rank on branch results.
- **Bot road map, revised (owner's card 11-30 03:15Z: "Yes, revised
  order")**, in the bot doc's "Review round two"; reviewers' reports in
  `research/bot-review-2026-11-30/`. Order: honest measurement, map
  reading, placement from the map, save-and-branch, objectives in place
  of postures, tempo per slime kind, fighting, run level, nets last.
- **`explore=E`** (11-30): the commander takes a random posture on a
  settled thought with chance E, logged (`rule`, `explored`, `prob`).
  Curve arms `honest` (think=1,shelf=0) and `explore` (+explore=0.2);
  `shelf=0` is how any result quoted as the bot's skill should be run
  (the default shelf shows the bot's wanted cards as if offered).
  12-02: the draw hashed only the plan, the second and the change count,
  so every game drew the same posture at the same second (97% of
  explore3's pairs matched); it now hashes the landing's slime too.
  explore3 (86e50b6d) and earlier explore runs are confounded with the
  game's clock.
- **Save and branch** (11-30, `league/saves.rs`, `strat/branch.rs`):
  `league=... save_at=90/150 saves=DIR` writes the game and the bot's
  memory (~80 MB each, ~0.3 s); `branch=FILE "alts=think=1;force=attack;force=expand:30" reps=3 horizon=60`
  plays each alternative from it and prints `branch`/`branch-sum` lines.
  On lavapipe repeats are exact (drift 0); the 1070's spread is not
  measured yet. A save loads only on the build that wrote it.
  11-30: a league save now carries the run's route (`Moment::route`):
  `Run::from_save` cut the league's off-route pip legs, so a Safe save on
  steps 5-6 of seed 3 branched onto the Fair planet (walkers buffer
  refused); the branch checks it lands the saved planet. The window's
  planet save is not hit (a player's route is always reachable).
- **Map read and `choke=1`** (11-30, `strat/map.rs`): walking distances,
  lanes and a min-cut choke on a 2-cell grid (1-2 ms a read); `choke=1`
  walls the choke with a door before the first pump (0.9 of the landing
  bank) and pumps behind it. Off by default: on 10 safe maps with an
  affordable choke it was worse 8 of 10 on soldiers at 150 s (the wall
  eats the opening bank). Next: cheap chokes only, pump first, judged by
  branches. `MAP_DBG=1`; stills in `Reports/bot-map-2026-11-30/`.
- **Jobs** (`jobs=1` with think, 11-30, `strat/jobs.rs`): a guard squad
  splits off for the second job (a pressed pump, the choke's door) while
  the main squad plays the posture; merges back when quiet, outmatched or
  down to one. Branches from 4 saved moments: 3 better (slime -16.5k vs
  -7.9k on 5-3 fair), 1 worse; 17 whole-game pairs even. Off by default.
- **Fire discipline** (`stance=1`, `spread=1`, `clump=15`, 11-30,
  `fire_turn`): volley only on a clump, else Free out / Defend at home /
  Hold while walking to build with nothing near; spread tight at a post,
  loose on loose slime, wide while burning. Kept 2 squads alive that
  plain lost before 2:00; minutes 2-4 losses 6 fewer / 4 more (p 0.75);
  spread cost soldiers twice (torch fire). Off by default.
- `Game::save` now settles a wave's walking field (waves.rs); before, a
  save while it built failed with `Way::Building cannot be serialized`.
- **Explore run** (curve-9765c835, 11-30, all 216 games): explore 66
  wins vs honest 59, differing pairs 8:1 (p 0.04), gains on Hard and steps
  10-11 — random postures beat the rules, so the rules' choices are the
  weak part. Step 1 Safe lost 0/3 on both arms: unchecked.
- **Learned postures** (`learn=M`, 11-30, `think::learned`): a ridge fit
  per posture (`research/posture-value/fit.py`, weights.txt beside it) of
  the slime's log change over the next minute, on the explore rows; on a
  settled thought the commander takes the best-rated posture when it beats
  the rule's by M. Held-out seeds: model's pick +0.47/+0.34/+0.33 vs the
  rule's +0.43/+0.24/+0.32; it attacks far more. Was on in the run plan
  at 0.05 (off since 12-02, below); curve arms `nolearn` (learn=0),
  `learn` (0.05) and `learned` (honest + learn).
  Refit after each explore run: `python3 -I research/posture-value/fit.py
  OBSDIR` (held-out report), `--hold 99 --out .../weights.txt` (all rows),
  then fix the test row in `posture_values_match_the_fit`.
  **Food slime (12-02):** in lost games on steps 5-8 the commander
  attacks 81% of the time (59% in won games); `fit.py --value FOOD_OBS`
  (#1102) scores explored postures by the change in P(won) - P(lost)
  instead of slime cut. explore3 (`explore=0.3` with the plan's learn on,
  86e50b6d, steps 5-8, seeds 4-12, obs on curve-out `obs/86e50b6d/`).
  **Off in the run plan (12-02):** capped curve 40495c2c (steps 5-8,
  seeds 1-3): posture shares Attack 71% with them, 40% without; without
  them the squad lasted longer in 17 games, shorter in 6 (p 0.035), won
  4 vs 3, wiped 19 vs 22. The won-minus-lost refit (branch
  claude/project-thread-ue5xye-refit, 96a29635, unmerged: Attack 25%,
  Expand 37%, FallBack 17%) won 3, wiped 20, and lasted longer than
  without in 8, shorter in 16. Curve arm `learn` puts the old ones back.
  explore4 (288 more games from 96a29635, `obs/96a29635-explore4/`) is
  the next data; the label itself is being re-thought (Scott 12-02:
  score each drill on its own tactical outcome, not winning).
  Curve 86b8401d (#990 on main, 216 games, main vs nolearn): 58 wins
  each, differing pairs 6:6. Time shares barely moved (attack 36% vs
  37%, mop 31% vs 28%): the learned picks change little and win nothing.
  Kept on (not worse); next is a refit with more rows and a longer
  outcome than the next minute's slime change.
  **Food race (12-02, the audit):** a posture is to be scored on what it
  did to the food on both sides over 30-60 s, not the planet's outcome.
  Obs rows (and so `branch-obs`) end with `think::FOOD_RACE`: food_got,
  slime_held, slime_holds, slime_feeds (the walkers its held food could
  keep), soldier_eq. `research/posture-value/race.py DRILL` reads a posture
  drill (moves.sh with `MOVES="-;force=expand:30;..."`) for each part's
  signal (choice share, repeat r) and each posture's change against the
  plan.
- **Grudge counter** (11-30, owner's ask to film steps 10-12; films in the
  project's bot-films folder): the bot carried step 7's Germ onto the
  Grudge (resists it), 73-98% of hits shrugged off by scar, squads wiped
  by 2:19. `counter=1` now brings a Torch to the Grudge too (league.rs
  shop). Lavapipe, 300 s, steps 10-11 seeds 1-3: lost 5 of 6 before, 2 of
  6 after (3 pairs better, none worse).
- Owner's notes on the films (memory bot-play-notes-2026-11-30): keep
  distance from slime, a front line that takes crystals, bunker at a
  choke, walls only where the map says. Next, in that order, each as a
  scored choice (his 22:28Z: flexible over static, but working first).
- **Keep distance** (`edge=F`, 11-30, `strat/edge.rs`, on in the run plan
  at 0.7; curve arm `noedge`): after the plan's turn the controlled
  squad's Clear/Move/Fight walk is re-planned on the Sense grid (Dijkstra,
  slime dear, its reach dearer the closer), walked a stretch at a time;
  it stops 0.7 of range from slime to shoot and walks on as the slime
  dies, and backs out first when inside that. 0.6 ms a turn (ground read
  cached on the walls count). Smoke on lavapipe was too slow to finish
  (step 12 at 1/13 real time); one game, step 12 Fair seed 1 at 5:00: 49
  alive, 0 fallen. Needs the PC curve. Risk to watch: the origin siege,
  whose stand points sit inside slime.
- Drill script `research/drills/kite.sh` (saves at 30/60/100 s on steps
  10-12, then `branch=` alternatives for 60 s); not run yet.
- **The front** (`front=1`, 12-01, `edge::front_pick`, on in the run
  plan; curve arm `nofront`): the attack posture's target (`starve`, was
  the crystal with the most slime anywhere), the drain pick and the next
  pump are scored: log worth, less slime guarding it over `per` x army,
  less the walk (Dijkstra from the squad, slime squares 40x), less its
  distance from held ground (home, pumps); the last pick keeps 0.3. Same
  PR: `wallin=8` dropped from the run plan (Scott's "random wall"; arm
  `wallin` puts it back, arm `choke3` tries a cheap map choke). Smoke:
  step 4 seed 1, picks hold on one crystal and move on (FRONT lines with
  `STRAT_DBG`).
- **Bunker** (`bunker=1` with think, 12-01, `think::bunker`, on in the
  run plan; arm `nobunker`): on entering the fall back, one map read and
  `map::plan` with no budget gives the narrowest cut between the slime and
  home plus our crystals; the squad guards half a range on home's side of
  its door (or middle) instead of at home. Refused (home as before) past
  6 ranges, off ground, or with slime there over half of `per` x army.
  `BUNKER` lines with `STRAT_DBG`.
- **Disaster rewinds** (`rewind=SECS` on a league job, 12-01,
  `league/saves.rs` `Rewind`): a save in memory every 15 s; when the squad
  falls to 60% of its most in the last SECS (5 or more then) or is wiped,
  the save from SECS before is written `...-rewind.sav`. A failed save is
  logged, not fatal. `research/drills/rewind.sh` plays steps 4-8 Hard
  with `rewind=60` and branches 5 alternatives (as played, bunker now,
  edge 1.2, attack, fortify) for 90 s; judge on d_mould and killed beside
  soldiers_lost (Scott's worry: teaching it to run away). Found on the
  way: a save with a raid's way still building failed ("Way::Building
  cannot be serialized"); `Raids::settle_ways` now settles `pending`.
- **Posture refit, round three** (12-01, explore2's 324 rows on
  ac3a467f, seeds 4-12, plus 9765c835's): held out by seed, the model's
  pick beat the rule's on 7 of 12 seeds at 60 s, 8 of 12 at 120 s
  (`FIT_H=24`, mean +0.17), 9 of 12 at 180 s (`FIT_H=36`, +0.13); with
  `--won`, no better than the rule. Not built in: 9 of 12 is p 0.15 on a
  sign test, and round one's 3-of-3 held-out gain played 58-58 on the
  curve. `learn=0.05` (round one's weights) stays as it is.
- **Forced moves** (12-01, the hierarchy's level 3, `research/bot-choices-2026-12-01/`):
  a branch alternative `move=DX:DY[:SECS]` sends the main squad to the obs
  grid's cell DX, DY (half a range a cell, -3..3) and holds that order on
  it for SECS (10) over the plan's own (`strat::branch::move_turn`);
  buying, building and fire go on. `research/drills/moves.sh` plays the
  plan, stand and 8 ways one range out from saves at 60-180 s on steps
  5-8, LARDER_OBS on, deleting each save once branched. Smoke (lavapipe,
  step 5 Hard s1 at 80 s, 20 s horizon): west one range killed 6,559 and
  left the slime -90 against the plan's 1,839 and +3,497; the other moves
  were within 15% of the plan.
  On GitHub when the PC can't take it: `.github/workflows/drills.yml`
  plays `scripts/drills-queue.txt` (a pull request that changes the queue
  runs it), one game a job on one shared build, 12 at a time, every
  `branch` line in the job log as `DRILL <game> <save> ...`. First run 12-01:
  moves2, steps 5-8 seeds 3-6 all pips, 48 games, about 2 runner hours each.
- **Level 3's view** (12-01, `strat/view.rs`): each second the bot keeps the
  main squad's 7x7 slime grid (think::grid's squares) for the last 3 s in
  `Memory::view`; `view::row` adds walkable squares, health, bites, the
  order and where it points, and the posture (205 columns). A branch prints
  `branch-view-cols` once and `branch-view ... start=ROW` per run.
  `research/drills/learn_moves.py DRILL OBS_DIR` fits a ridge per move on
  it, each moment used in all 8 turns and mirrors of the square, and judges
  it leave-one-moment-out against the plan and the best fixed move. Only
  the squad's surroundings, never the whole map, so Scott's per-second
  `near` lines can teach the same view.
- **The learned mover** (12-01/02, `strat/mover.rs`, dial `mover`, off in
  the run plan, curve arm `mover`): every 10 s, with no
  forced move on, it scores each drill move from the view (`view::values`,
  the drill's `branch-view` row) with one pooled ridge on 19 features of the
  view and the move's cell (`dest_feats`; weights in
  `research/drills/mover-weights.txt` from `learn_moves.py --save`), and
  sends the main squad to the best move's cell (`branch::force_move`) when
  its predicted gain over the plan passes the margin. The weights file
  carries one moment and Python's gains for it; the test checks the bot's
  features give the same. `STRAT_DBG` prints `MOVER` lines.
  Data: the PC's moves (40 moments, 944ae9d7), GitHub's moves2 (#1056,
  517ae42b) and the PC's moves3 (195, e028dfd2, `LEN=600` so its own games
  label the win model). Win models: a drill's own 200 s games all say not
  won, so never fit on them; use a curve's obs or `LEN=600`'s. Held out by
  game on 354 moments: pooled 180/116 better/worse than the plan (p < 0.001)
  and 180/139 than the best fixed move (p 0.025); one ridge a move on the
  whole view 178/136 and 168/137. Weights fitted on the 314 moments of the
  food-sized slime builds. **Then off again (12-02):** on the capped curve
  (8b88a6d6, `main` with it against `nomover`, seeds 1-3, 600 s) the squad
  was wiped in 53 of 61 games with it, 27 of 61 without (steps 5-8: 29 of
  34 against 16; it kills more slime first). The drill scores one move
  then the plan; the game chains a move every 10 s. **Refit (12-02)** with
  moves4 (`DIALS=mover=0.01 LEN=600`, horizon 120, steps 5-8, seeds 11-13,
  a35ce03c, rows and obs in curve-out `obs/a35ce03c-moves4/`: 96 moments
  from the mover's own games, its play as `-`) and moves2's full 205 (run
  46757153382): 496 moments, held out by game 286/175 against the plan and
  234/164 against the best fixed move. On moves4's moments alone nothing
  beat the mover's play (all near 50/50). Curve arms `mover` (0.01, fires
  on about 85% of moments) and `mover3` (0.03, about 40%) against `main`:
  c1d34db1 steps 5-8, mover wiped 28 of 34 against main's 18, so it stays
  off. Cause: the drill's win model was fitted on moves3's 42 games and
  barely counted lost soldiers; on 717 curve games the edge vanishes.
  `learn_moves.py --value` (#1100) scores by P(won) - P(lost)
  (`learn.value_model`); fit it on hundreds of whole curve games, never a
  drill's. **Repeats (12-02, moves5, REPS=3,
  `research/drills/repeats.py ROWS OBS`):** about 60% of one branch's
  score is repeat noise (r 0.37 between repeats); the best move is worth
  +0.10 a moment on fresh repeats. `branch_obs` now keeps every repeat and
  the learners average them. **New label (12-02, Scott: "minimizing
  damage to the soldiers (while staying within firing range"):** the
  `branch-squad` line (league/saves.rs `Squad`) logs the main squad's
  soldiers and health at the start, and at +10/+20/+30 s the health they
  lost and their seconds with slime in reach; `learn_moves.py --hurt[=W]
  [--reach-cost=C]` scores a move by minus the health lost over W s in
  soldiers, less C a second its reach falls below 0.8 of the moment's best
  alternative's. Lavapipe smoke (step 5 Fair at 30 s, health 607): plan
  1.7 lost / 7.6 s in reach at +10 s, west 2.9 / 8.7, east 31.3 / 2.7.
  Drills for it run with a 30 s horizon and REPS=3 (`repeats.py` for the
  signal check). Audit of every learner's label:
  https://claude.ai/artifact/W7PXUBnA1f5V1fkw7mfMKZ.
  **Falling back and kiting (12-02, drill kite1 on 8a876089, 27 moments
  of steps 5-8 Hard seeds 21-23 at 60/120/180 s, 30 s branches,
  `obs/8a876089-kite1/` on curve-out):** the fall back (forced, or the
  commander's "losing soldiers fast") walks every soldier home and
  stands; `edge` only re-plans walks (`edge::plan` returns at `NEAR` of
  the goal), so slime that follows the squad home meets it standing. On
  a 5:18 Hard 60 s save it lost 8 of 9 in 20 s. Squad health lost by
  +30 s, in soldiers, mean of 27: plan 2.76, fallback 3.88 (worse than
  the plan 18 moments to 5, p 0.011), fallback with `kite=0.7` 2.65
  (better than plain fallback 19 to 2, p < 0.001; seconds in reach 16.9
  against 21.0, at the 0.8 line), plan with `kite=0.7` 2.34 (better
  than the plan 12 to 6, p 0.24, reach unchanged), `kite=0.5` no help
  to either. Curve arm `kite7` (`kite=0.7`) is the whole-game check.
  Capped curve ff5b77cc (main vs kite7, steps 5-8, seeds 1-3, 34 cells,
  600 s; the 1070 no longer repeats games exactly on that build): won 4
  / 2, wiped 19 / 18, outcome 5 better 5 worse; the squad lasted longer
  with kite in 14 cells and shorter in 9 (median 584 s against 384), but
  kite left more slime in 20 and less in 9 (p 0.06). So kiting stays out
  of the plan in general and runs only while falling back: `fallkite=0.7`
  (12-02, `Plan::fallkite`, `strat::between` kites at the larger of
  `kite` and it while the commander's posture is FallBack; the steer is
  let go when kiting ends). Curve arm `nofallkite`.
  **kite2** (09296121, 189 moments of steps 5-8 Hard and Fair seeds
  24-29 at 60-180 s, 20 s branches, REPS=2; builds from #1122 on no
  longer repeat exactly on the 1070, so repeats are real samples):
  soldiers lost by +20 s, plan 2.54, kite=0.5 2.19, 0.7 2.03, 0.9 1.91,
  edge=1.0 2.34, edge=1.0,kite=0.9 1.89 (kite=0.9 better than the plan
  in 93 moments, worse in 36); kills in 20 s 1,900, 1,857, 1,778, 1,672,
  1,706, 1,531; seconds in reach barely move (13.1-13.7 of 20), so reach
  is no guard against kiting off. A ridge per alternative on the view
  (slime by ring, its change, health, bites, posture) picks no better
  than the best fixed distance held out by game (36/46 on health alone;
  56/54 with kills kept at weight 3). Level-3 choices learned per moment
  have now failed three ways (cells on win chance, cells on health, kite
  distance on health); the gain is in a fixed setting. Arms `kite5`
  (kite=0.5, the cheapest in kills) and `press3`/`press10` (`Plan::press`,
  the commander's attack threshold over the slime's growth, `think::EDGE`
  1.5: attack less, harvest more) are the next capped curve.
  **moves7 and postures1 (12-02, Scott's labels):** the health label
  repeats (moves7, 8184b0e1, 149 moments: r 0.90 where the 1070's
  repeats differ, `research/drills/hurt_repeats.py DRILL [W] [C]`), but
  no mover on the 7x7 view picks the best cell held out by game (pooled
  10/19 against the plan, per move 42/74); dead-ends entry. postures1
  (8a876089, 93 moments, 60 s, `research/posture-value/race.py`): food
  (r 0.83) and squad strength (r 0.74) repeat, the slime's held food
  barely (0.62); on food + 400 x squad change, harvest beats the plan by
  336 a moment (45/42), fallback loses 1,359 (19/70), fortify 1,150, and
  a ridge on the start row does no better than always harvest. Note
  `learn_moves.py`'s sign test printed p 1.000 past 63 moments (numpy
  int64 2 ** n); fixed.
- **Dial tuning and the flee map** (12-03, after the RTS research Scott
  asked for, doc https://claude.ai/artifact/5R1fTjgBy97opPzE8w5y5r: the
  bots that do best learn a few numbers inside a fixed structure). Capped
  curve 52ebcf8a (34 cells): main, `press3`, `press10` and `kite5` each won
  4 (won or decided), squads lasted alike, and attacking less or kiting at
  half a range left more slime (press3 15 cells to 4, p 0.02; kite5 19 to
  8, p 0.05), so the plan stays; no arm won a step 7 or 8 (Sporer, armies
  of 10-30, every fallen soldier bitten). A Lanchester threshold (kite when
  slime near over squad strength passes a fitted line) on kite2 did no
  better than always kiting. Paired-branch tuning:
  `research/drills/tune_alts.py [N] [SEED]` writes a balanced random design
  of dial sets for moves.sh's MOVES; `research/drills/tune_read.py DRILL
  [W] [FLOOR]` scores each set against the plan at the same save on
  soldiers saved by +W s and kills, fits each dial level's main effect
  (resampled se) and ranks combinations above a kill floor. tune1 (27 sets
  of kite, fallkite, edge, standoff, spread, stance; 72 saves of steps 5-8
  seeds 31-33 Hard and Fair, 30 s) runs on the PC from 12-03 01:57Z, rows
  drill-tune1-<sha>.txt on curve-out. `flee=K` (`edge::flee`, Brogue's
  safety map): while kiting, the squad steers down minus K times the
  walking distance from slime, relaxed once more as a walk round the
  slime, in a window of 3 ranges, instead of straight away from the
  slime's middle (which walks into rock or a dead end); off by default
  until a drill and a curve say. Smoke (5:21 Hard 120 s save, lavapipe,
  one branch each, 30 s): the steer ran 3-155 degrees off straight away,
  0.33 ms a call (median, 0.8 most; 5 a second while kiting only); fall
  back lost 186 hp plain and 239 with flee=1.2, kite=0.7 187 and 216,
  kills 3,830 and 4,474, 6,477 and 7,183: one moment, so a drill decides.
  **tune1** (ad18290b, curve-out obs/ad18290b-tune1/, 52 saves x 26 sets,
  30 s, REPS 1): main effects on soldiers kept by +30 s (se) and kills:
  kite 0.5 / 0.7 / 0.9 +0.48 (0.19) / +0.67 (0.33) / +0.88 (0.34) for
  -4% / -8% / -21% kills; `stance=0` -0.76 (0.43), so the plan's stance
  holds; `spread=1` +0.12 (0.06) at +1% kills; edge, standoff and
  fallkite within noise. By step it splits: on steps 5-6 (plan 2.08 lost)
  kiting keeps 0.03-0.26, on steps 7-8 (plan 5.85 lost) 0.81 / 1.49 /
  2.14 for -9% / -19% / -22% kills, which fits the 12-02 curve (kite7 on
  steps 7-8: median squad life 347 s against 163, slime left alike; on
  5-6 more slime left). Curve arms `spread1` and `late9`/`late7`
  (`$ArmFrom` in pc-curve.ps1: kiting at 0.9 / 0.7 from step 7 on, the
  plan's stages repeated per step) are next.
  **flee1** (1d9db2ad, curve-out obs/1d9db2ad-flee1/, 61 saves x 9 sets x
  2 repeats, 30 s): the flee map buys nothing measurable (with kite=0.7:
  +0.11 se 0.20 at K 1.2, +0.24 se 0.40 at K 2; falling back -0.06 se
  0.24; kills alike); off, dead-ends entry. Its kite=0.7 against the plan
  on steps 7-8 kept only +0.12 (se 0.11, 27 moments), against tune1's
  +1.49 (se 0.64, 21 moments): the curve decides.
- **Whole games say the micro is done; tune the commander** (12-03).
  Capped curve 111bb421 (34 cells, steps 5-8): main won 6 (one on step 8),
  spread1 5, late9 5, late7 4, slime left alike (late7 left more in 14
  cells, less in 7, p 0.08); late9's median squad life on steps 7-8 402 s
  against 281, but 8 cells longer and 8 shorter. With attack-less, kite5
  (52ebcf8a) and kite7 (ff5b77cc), no micro dial has moved a whole game:
  on steps 7-8 the army stays at 10-30 and the slime regrows. So the
  commander's own constants are now dials, at their old values by default
  (`Plan::bleed` 0.2, `rebuilt` 0.7, `lose` 1.25, `minarmy` 0 = 6/8,
  `homearmy` 12; `think::decide`, and `homearmy` also sets when an
  expanding squad goes out), and round one of a whole-game tuning plays
  them: `research/drills/macro1-arms.txt` (26 sets from `tune_alts.py
  --arms`, with press), `scripts/pc-curve.ps1 -ArmFile FILE` (arms from a
  file; without -Arms, main and every arm in it), read by
  `research/drills/curve_tune.py ROWS ARMFILE [STEPS]` (per arm life and
  slime cut against main by cell, each level's main effect with resampled
  se, best combinations). Steps 7-8, seeds 1-3, all pips: 486 games.
- **The look-ahead bot** (12-03, `ahead=SECS[:EVERY[:ALTS]]` on a league
  job, `league/saves.rs`): to tell a limit of the bot's choices from a
  limit of the planet. Every EVERY game seconds it saves the game in
  memory, plays the plan's own choice and each commander posture SECS
  from it (`run_once`, as `branch=`), reads the save back and goes on
  with the best posture held EVERY seconds. Best is `value` at the
  branch's end: ln(1 + soldiers + (bank + 60 s of pump/guard/kill-box
  income) / soldier price) - ln(1 + slime), a won branch over all and a
  lost one under. The game goes on from the save, never from a branch's
  end, so on the 1070 it does not keep its luckiest draw. A
  `league-ahead` line a choice; `ahead=NAME:N/...` on the league line.
  About 7 times a game's wall time at `ahead=30` by the branch count;
  on the 1070 in hard2, 1.4 to 2.7 wall seconds a game second against
  0.13 for the plan. Arm `ahead` in `pc-curve.ps1`. If it wins steps 7-8
  where main does not, better choices can win them (then learn them: the
  choices are training rows); if not, the limit is the planet's balance
  or the micro. **UNTIL** (12-11, `ahead=SECS:EVERY:ALTS:UNTIL`, empty
  ALTS for all; arm `ahead600` = `ahead=30:30::600`): stops choosing at
  that game second and the plan plays on. For Hard: in hard2 the
  look-ahead's gain over the plan was biggest in the first 4 minutes,
  and the plan's Hard losses mostly come in the first 10, at a cost of
  up to 27 wall minutes for those 10. Lavapipe check (5:1 Fair,
  `ahead=10:10:-/attack:40`, 70 s): choices at 10, 20 and 30 s, none
  after.
- **Steps 7-8 are not a limit of the bot's choices** (12-04 results).
  macro1 (a1a20cbc, `origin/curve-out` curve-a1a20cbc-macro1.txt, 486
  games, steps 7-8, 18 cells): 1 win (t05, step 7), main 0; no dial level
  2 se past the plan's on life or slime (`curve_tune.py`: best lose=1.1
  +21 s (se 12), bleed=0.1 +18 (13)). ahead1 (1f433254,
  curve-1f433254-ahead1.txt, game logs obs/1f433254-ahead1/games/): the
  look-ahead won 0 of 18, main 0 of 18; it lived longer in 8 cells and
  shorter in 6 (4 both to the cap), left less slime in 12 and more in 5
  (sign p 0.14); 235 choices (fallback 56, fortify 41, plan 38, attack 35,
  harvest 35, expand 30); its best posture beat the plan's own by 0.13 in
  `value` a choice on average, and lost 0.98 soldiers in 30 s against the
  plan's 1.61. At the last choice before most wipes every posture lost
  the squad. e871c8d3's capped curve (12-01) won 10 of 12 on steps 7-8.
  Put to Scott as a card 12-04 00:10Z: ease steps 7-8 (recommended),
  a deeper look-ahead over moves and buys, or aim the bot at steps 5-6.
- **Steps 5-6 next** (Scott's card 12-04 01:44Z: steps 7-8 stay the
  wall for now; the bot aims at winning steps 5-6). ahead2 (6aa53217,
  curve-6aa53217-ahead2.txt, logs obs/6aa53217-ahead2/games/, seeds 1-6,
  32 paired cells): the look-ahead won 7, main 5 (3 against 1); wiped 7
  against 14 (8 cells against 1, sign p 0.04); lived longer in 16 cells,
  shorter in 7. Its wins, and main's, come when the origin falls; most
  open games at 600 s hold 34-87 soldiers beside an origin at its most,
  and four origins fell at 567-592 s, just after `clock=480`'s storm.
  So `research/drills/storm1-arms.txt` (clock 300/360, army 40/60,
  storm 0.8) plays next on steps 5-6, after macro2 (macro1's sets there).
- **Storm first** (12-04, `Plan::stormfirst`, `stormarmy`; an off dial,
  in `Reports/dead-ends.md`: on for an hour after storm2, off after
  storm3, storm4 confirmed, below). macro2 (6aa53217, macro1's 26 sets on
  steps 5-6, 432 games): no dial level 2 se past the plan; all 73 wins on
  four Safe cells, and on Fair and Hard the origin stood at its most in
  every game. Why: the storm's triggers (`storm`, `army`, `clock`) only
  reach the siege when the hunt has nothing else to do, and an attacking
  squad starves the slime's crystals first (`starve` 6 in Attack's
  dials), an expanding or harvesting one takes more pumps (`more`), and
  the Fair armies sat at 30-36, under `STORM_ARMY` 40. storm1's first 78
  games (fd9d0ffa) agree: on four Fair cells every arm played the same
  game to the second (the 1070 now repeats exactly). `stormfirst=1`: once
  `storming` holds, `think::decide` picks Attack ("storm the origin") and
  the hunt skips starve, push and more for the siege. Arms:
  `research/drills/storm2-arms.txt`.
  storm2 (a139263e, curve-a139263e-storm2.txt, steps 5-6, seeds 1-6, 32
  cells, 600 s): every storm-first arm won 13-14 to main's 12 and cut the
  slime more (+0.10 to +0.15 of its landing); on Fair the slime left was
  0.19-0.23 against 0.52; Hard (every squad dies before a storm) and Safe
  unchanged. f300 (`stormfirst=1,clock=300`) went into the run plan
  (#1191). storm3 (ebad46ab, curve-ebad46ab-storm3.txt, the same cells at
  900 s, `nostorm` the old plan): won 14 to nostorm's 17 (0 cells won by
  storm-first alone, 3 by nostorm alone), wiped 11 to 7, nostorm lived
  longer in 16 cells and shorter in 8. Given 900 s, the old plan's 8:00
  storm breaks the same Fair origins, so storm2's gain was the earlier
  clock seen through a 600 s cap. Off again.
  **The paired games part early.** In storm2 and storm3, 17 of 32 pairs
  first differ at 60-210 s with 8-23 soldiers, when stormfirst cannot act
  (it needs 40 alive, or 5:00 with 40); the same pairs part at the same
  mark in both runs. storm1 (fd9d0ffa) played whole Fair games alike to
  the second. So either the 1070 no longer repeats a game (a race back
  since #1142) or something reads the plan before the storm; storm4's
  `same` arm (`stormarmy=40`, the default) tells them apart. Until then a
  paired count on the 1070 is closer to two samples than to one pair.
  storm4 (e881216e, curve-e881216e-storm4.txt, same cells, 900 s): main
  won 14, `same` 13, f 14, f300 14. `same` (a dial at its default)
  differed from main in 26 of 32 games, 6 changing the result, most
  first parting at 60-210 s, some by 3 slime cells of 79,000. So a
  32-cell curve on the 1070 moves by 1-3 wins on chance alone; f and f300
  lived shorter than main in 18 and 15 cells (longer in 5 and 3, p 0.01)
  against `same`'s 11/7, so storm-first went to dead-ends. Engine's
  LARDER_HASH probe (main three times, `same` once, 5:1 Hard; curve-out
  reports/2026-12-04/repeat-storm4/): main does not repeat itself (parts
  at ticks 1621 and 1846, walker buffers first, a lump moving), so it is
  a race on the 1070, back since fd9d0ffa; Engine is bisecting it. Main's stuck games: Hard
  0 of 10 (half wiped by 230 s with no pump, half open at 900 s with
  46-102 soldiers and the origin never touched), Fair 6 of 12; films of
  6:3 Hard, 6:3 Fair and 5:6 Hard asked of Engine (obs/films-storm4/).
- **Raid dodge** (12-04, `Plan::dodge`, an off dial, in
  `Reports/dead-ends.md` after raid1, below). The films of storm4's stuck games (obs/films-storm4/,
  f6ef6f1f): step 6 Fair seed 3, a raid of 28,439 walkers (60% of the
  slime) set out at 160 s for the squad of 29 with no building standing
  (`RaidAim::Soldiers`), marched 344 then 256 cells off at ~9 cells a
  second, and left 7 soldiers by 220 s; `brace` (off) sees a march only
  within 4 ranges. `dodge=K`: a march of 1,000+ whose way (body to its
  fixed `to`) passes within 2 ranges of the squad, body within K ranges,
  sends the squad 3 ranges sideways off the way (`strat::dodge_to`), where
  it stands and shoots, whatever the march's aim (one for a pump that
  walks through the squad counts too). The league line
  carries `dodged=` and branch lines carry `raids=` (aimed at soldiers,
  sent in the branch or 30 s before) and `dodged=`. The raid drill:
  `ALTS="-;dodge=7;dodge=4;brace=1000;force=fallback" REPS=2
  research/drills/rewind.sh BIN OUT 60 5:1:fair ... 6:6:hard`; read
  soldiers_lost, killed and d_mould on branches with `raids` > 0.
  On Hard the films show the other loss: a squad of 4-15 buying soldiers
  at 400 never reaches the 900 for a pump and dies by 2:00.
  raid1 (Engine, 86442042, curve-out obs/86442042-raid1/, 23 full-clock
  games with `rewind=60`, 13 disaster saves, 60 s, REPS 2): 3 saves had
  a raid at the soldiers; soldiers lost summed, `-` 96, dodge=7 114
  (worse at 4 saves, better at none), dodge=4 96, brace=1000 100,
  force=fallback 128 (better at 3: 5:4 Hard 152 s 0 against 22, 5:6 Fair
  362 s 1 against 8; worse at 6, 6:2 Hard 1247 s 72 against 31). Most
  alts matched `-` to the soldier in 60 s. **The league games with the
  whole clock** (no cap): Fair won 9 of 12 (in 471-2037 s), lost 5:6
  (squad, 1151 s), 6:2 (squad, 67 s) and 6:3 (held, 2520 s); Hard won 2
  of 11 (5:5 and 6:2, by holding, 3780 and 4860 s), 6 wiped by 230 s.
  So the 600-900 s capped curves count about half the Fair wins. 6:2
  Fair loses the same way every run: 13 soldiers at hp 0.95 at 60 s all
  bitten by 67 s (`bitten_end=13`). Its film (obs/films-62fair-plan/,
  86442042) shows a fall of ore landing 1.4 ranges off at 62 s while a
  Wrecker mini-boss (413) closes on the pump the squad stands by; at
  d612ce9d (other merges) the same game no longer wipes, so it was
  dropped. `FIGHT` lines (#1208, STRAT_DBG, once a second with slime
  within 1.5 ranges: alive, hp, slime within 0.5/1/1.5 ranges, surges,
  ore, bosses, marches near) are there for the next one.
  **The 1070 repeats again** after #1209 (Engine: the strikers'
  `condense` pass picked walkers by thread order). Next: base1, main
  against `ahead` (look-ahead, ahead=30) on steps 5-6 Fair and Hard,
  seeds 1-6, `-Secs 1800`, exact pairs; then distil what the look-ahead
  picks where it wins into the commander.
  **The teaching kit** (12-05): with `LARDER_OBS` an `ahead=` game
  prints `league-ahead-obs at= pick= row=` after each `league-ahead`
  line (the commander's last obs row then; `rule` is the plan's pick).
  `research/drills/ahead_read.py GAMES_DIR` reads the `.out` files:
  per game the pick's summed gain over the plan's `-` branch, per
  posture and by game time and planet, and with obs rows a ridge
  chooser per posture held out by game (learn.py's features) against
  the plan as is and the best fixed posture. On ahead1 (steps 7-8,
  1f433254, 235 choices, no obs) the pick left the plan at 197; every
  posture's mean over all choices was at or under the plan's (-0.08 to
  0.00), so any gain is in choosing by the moment, and those branches
  were single draws on the racing 1070 (a winner's curse inflates the
  pick's own gain). Lavapipe check: 5:1 Fair, ahead=10:10:-/attack,
  three choices, 73 columns as the header.
  **base1** (18b703ee, exact pairs, no game logs kept): Fair both win
  10/11, the look-ahead sooner in 8 of 10; Hard no wins, alive at 1800 s
  look-ahead 5/10 against 3/10 (the plan's wipes go out early, 155-184
  s); pairs 15 better, 6 worse (p 0.078). **obs1** (3b98d710, ahead arm
  with LARDER_OBS, seeds 7-12, 22 games, 664 choices; logs and obs on
  curve-out obs/3b98d710-obs1/): the look-ahead's pick gains +0.113 a
  choice over the plan's branch; no fixed posture beats the plan by
  much (attack +0.018, the rest under). **The look-ahead distilled**
  (12-09, `distil=MARGIN`, off): `research/drills/ahead_fit.py
  GAMES_DIR --save research/drills/distil-weights.txt` fits a ridge per
  posture (fit.py's features) to its gain over the plan; the commander
  (`think::distil`) every 30 s from 10 s holds the posture rated best for
  30 s when over MARGIN, else the plan's (the look-ahead's rhythm; not
  in mop-up). Held out by game: +0.018 a choice, 19 games better and 3
  worse (p 0.001); best fixed +0.018 (17/5), best by game time (0-2,
  2-8, 8+ min) +0.028 (19/3). Picks: attack 39%, harvest 29%, plan 25%.
  **distil1** (b911f30c with #1245 and budding allowance #1242, base1's
  planets, exact pairs, 37 min): distil better in 12 pairs, main in 10;
  won 8 against 9. On Hard it harvested almost all game, never
  fortified, and lost main's two open games (5:4, 6:3); a dead end, off
  (`Reports/dead-ends.md`). main here won fewer Fair games than base1's
  (9 of 12 against 10 of 11; other commits). Hard is where every bot
  loses (plan, look-ahead, distil: 0 wins): most Hard losses come at 2-6
  min, when the squad loses its pump and a third to half of itself in
  10 s, then sits with a bank under a soldier's 400 (main 5:3 Hard: 13
  soldiers, bank 360, no pump, 40 s, wiped at 223 s). The 1070 films
  (obs/films-hard-collapse/) show two causes: (a) 5:3 Hard, the guard job
  splits 10 soldiers off to a pump just as a march of 71k walkers comes
  for it, and pump and guard go together; (b) 5:1 and 6:4 Hard, a Hunter
  or Pinwheel closes over some 20 s and the commander falls back only
  after the bites (the Hunter 0.2 ranges off). Two dials (12-09, off):
  **`jobs=2`** (as 1, and a pump's job counts the members of the raids
  marching within its crystal and 2 ranges, `jobs::value`, so the guard
  is not sent into a march it cannot hold); **`sidestep=K`** (while a
  mini-boss crouches, leaps, winds up or rolls with the squad's middle
  within K ranges of its landing spot or roll line, the squad walks
  square off the line to K+0.5 ranges, and the edge walk leaves it
  alone; `strat::sidestep_to`). The league line gains `guards=` (sent/
  merged/seconds out) with `jobs=` and `sidestepped=` with `sidestep=`.
  Smoke on software Vulkan (12-09, 5:1 Hard, same game to 56 s): through
  a Pinwheel's roll the squad kept hp 0.76 with sidestep against 0.65
  with the plan; with STRAT_DBG each sidestep prints `STEP t kind phase
  members body line` (ranges). The same game then lost at 105 s to a
  Burrower (Sapper) that closed buried from 3.1 ranges in 7 s and rose
  among 11 soldiers at hp 0.38: all gone 0.3 s after it rose, before its
  eruption, so sidestep leaves it alone (no counter yet; the step 5 shop
  had no shield). jobs=2 on 5:3 Hard (240 s) sent no guard at all (a
  march put 6,675 on a pump's job at 180 s); open with 17 alive.
  **hard1** (e7d9b797, `research/drills/hard1-arms.txt`, 88 games,
  exact pairs; logs and obs on curve-out obs/e7d9b797-hard1/; read with
  `research/drills/arm_pairs.py ROWS guards sidestepped`): jobs2 4
  better, 7 worse, 11 the same; sidestep 9:12; both 10:12. Hard 0 wins
  in every arm (main open 2 of 10). Both dials stay off, dead ends
  (`Reports/dead-ends.md`). main moved in 2 of 22 games from distil1's
  (other commits). Five hand-made pieces in a row (storm-first, dodge,
  distil, jobs=2, sidestep) came out flat on whole games. Scott's card
  (12-10 03:57Z): keep at Hard. **hard2** (e94ba27a, Hard steps 5-6,
  seeds 1-6, -Secs 3600, main against ahead=30; logs obs/e94ba27a-hard2/):
  the look-ahead won 2 of 10 (5:3 at 1,371 s, 6:3 at 2,779 s, breaking
  6:3's origin 8 times), the plan none, but the plan's 5:4 and 6:3 were
  open at the hour. The STRAT_DBG films (curve-out
  obs/films-hard-endgame/, 12-10, the same games): 5:4, 116 soldiers,
  the slime worn from 137,000 to 39,000 by 3,300 s (27% of its landing
  at the end) and the origin at its most, never stormed; 6:3, 200
  soldiers (the cap) with 12 pumps and a bank of 15,700 at 3,300 s
  (37,000 at the end) unspent, the slime at 145,000-220,000 (landing
  132,000), the squad harvesting and attacking far from the core, the
  origin at its most all game (`origin=1855/1855:1:0`). Per game second
  the look-ahead costs about 7 times the plan's wall time. hard2's obs
  CSVs are the look-ahead's games only: both arms had the same plan
  text, so the look-ahead's files overwrote the plan's (fixed 12-11: the
  file key adds `ahead=`). **`stormbig=N`** (12-11, off): `storm_first`
  also once N soldiers stand, whatever the clock and the slime, for
  6:3's stalemate (`stormlow` answers 5:4's worn slime, not 6:3's). Next
  after hard3: hard4 with hard3's better arm, `stormbig=150` and both. **`stormlow=F`** (12-10, off): `storm_first` also once the slime
  is at most F of its landing with `stormarmy` alive, whatever the clock.
  **hard3** (9457d85e, `research/drills/hard3-arms.txt`: main, stormlow
  0.5 and 0.25; steps 5-6, seeds 1-6, Fair and Hard, -Secs 3600; rows
  curve-9457d85e-hard3.txt, logs obs/9457d85e-hard3/): flat, a dead end
  (`Reports/dead-ends.md`): 4 better, 4 worse, 14 the same for each
  level, the same wins (Fair 9 of 12, Hard 0 of 10). At 0.5, 5:4 Hard
  fell under half its landing at 2,870 s and the squad lost no one for
  600 s without breaking the origin (1,301 members at the end), then
  lost 33 in 40 s at 3,500 s. **hard4** (98f56660,
  `research/drills/hard4-arms.txt`; rows curve-98f56660-hard4.txt, logs
  and `storm.txt` in obs/98f56660-hard4/): stormbig flat, a dead end
  (`Reports/dead-ends.md`): won main 10 of 22, big150 9, big100 9 of 21,
  low50big150 11; pairs 12:9, 10:10, 12:8. On Hard the army reached 100
  only in 6:3 (9-78 at most elsewhere), and there the storm never harmed
  the origin (the film, obs/films-63-storm/, 12-11: big100 reached 100
  at 2,695 s and THINK stormed 34 times, the hunt ordered the siege
  (`Clear` on the home crystal c0, 500 away, where the origin sits) but
  the edge walk (`Plan::edge`, `strat/edge.rs`) re-ordered a short
  `Move` each second, "to the slime's edge" / "out of the slime's
  reach", so the squad moved 30 units in 100 s at the edge of 20,000-
  35,000-walker crystals and fell back at 2,865 s; the film parted from
  hard4's game at 90 s, the 1070 drift back). main moved between hard3
  and hard4 (70 commits, among them scavenging and no own fire at the
  squad's feet): 5:4 Hard lost at 445 s where hard3's stood open. So
  steps 5-6 Hard are decided in the opening, not the endgame: next is
  **ahead4** (main against `ahead600`, the look-ahead over the first 10
  minutes, seeds 1-6, Fair and Hard, 3600 s; rows
  curve-91a7a975-ahead4.txt, logs obs/91a7a975-ahead4/): ahead600 better
  in 15 pairs, worse in 3 (p 0.008); Fair won 12 of 12 against the
  plan's 8 (the plan lost 5:5, 5:6 and 6:2 at 76-89 s), Hard won 2 of 6 (5:3 at 1,390 s, 5:4 at 3,406 s), 5:1 open with 142;
  worse only 6:2 Hard (595 s against 1,709 s), and 5:2, 6:1 Fair won
  later. Four ahead600 Hard games (5:5, 6:3, 6:4, 6:5) ran out of the
  PC's memory (about 496 MB a look-ahead save, 4 games side by side on
  8 GB); rerun at -Parallel 1 (5:5 and 6:3 open, 6:4 lost later, 6:5
  lost where main stood open): 18 better, 4 worse (p 0.004; Fair 10:2,
  Hard 8:2). **In the run plan from 12-11** on steps 5 and 6 only (seven
  stages; steps 1-4 and 7 on as before, so the ledger's steps 1-3 do not
  move); Engine runs steps 5-6 curves at -Parallel 2 for the memory
  (#1316). **`stormwalk=1`** (12-11, off): while `storm_first` holds the
  edge walk is skipped, so the siege's order is walked straight (the
  6:3 film above). Next: **storm5** (`research/drills/storm5-arms.txt`:
  the plan against `stormbig=100` and `=50` with `stormwalk=1`, Hard
  steps 5-6, seeds 1-6, 3600 s, -Parallel 2), for ahead4's three Hard
  games open at the hour. **storm5 done** (12-12, cd77a44d, rows
  curve-cd77a44d-storm5.txt, logs obs/cd77a44d-storm5/): no arm won (0
  of 10 each); big100walk 7:3 (p 0.34), big50walk 3:6; the storm almost
  never fired (armies peaked under 100; 50 only in 6:3 and 6:6), so a
  dead end untested in effect (`Reports/dead-ends.md`). **Hard got
  worse**: the same plan lost all 10 Hard games (5 by 5:30, peak 15-76
  soldiers) where ahead4's ahead600 had won 2 and held 3 open. Engine's
  STRAT_DBG 5:3 Hard (obs/drift-5-3-hard/): a ring held past the guns
  from 116 s, then at 131 s 426 walkers were within a range of 20
  soldiers in one second (1 left at 134 s in the plan's branch, 12 in
  the fallback's); the look-ahead chose at 100 s (seeing to 130) and at
  130 s, so it never saw the strike coming. That game's one wave is the
  hunt's (the league line's `waves=` counts `waves.rs`, not the front);
  Slime fights' lab #1340 wipes 5:3 Hard at 1:34 with the Swarmer's
  front (#1322) off too, so the front is not shown to be the cause.
  Next: **wave1** (`research/drills/wave1-arms.txt`: the plan against
  `ahead=30:15::600`, `ahead=60:30::600` and the plan alone, `ahead=0`,
  Hard steps 5-6, seeds 1-6, 3600 s; main now has #1327 and #1331's
  half-size Hard landing, a new baseline). **The plan dial `ahead`** (12-11,
  `Plan::ahead`): the same key as a plan stage's dial, so the run plan
  can carry it on steps 5-6 (a stage is a planet); the command line's
  `ahead=` wins, `ahead=0` takes it off, and only a league game plays it
  (`league=` and `runbot=`; a `strat:` hand in the window ignores it). The look-ahead's Hard picks
  (hard2, 9 games, 351 choices, `ahead_read.py`): a chooser on the
  commander's features, held out by game, is worse than the plan (91
  better, 117 worse), as on obs1; the look-ahead's own gain is in a few
  big picks (5:3 Hard: fallback at 220 s, +0.75, where the plan's squad
  died at 223 s; 6:3: expand at 2,470-2,770 s, the win). Where the
  plan's 6:3 differs: by 900 s it had 51 soldiers and 33 buildings (34
  turrets and 36 walls over the game) against the look-ahead's 112 and
  10, and it lost 27 soldiers in 5 s attacking at hp 0.45 (1,045 s).
- **Scott's moves as level-3 rows** (12-01, `research/imitate/near.py LOG_DIR`):
  reads the per-second `near` lines (#1045) into rows of the squad's 7x7
  grid now and 2 s before, health, order and destination, labelled with
  where the squad's middle went over the next 3 s in grid cells (the
  move drill's 49 cells; keys or clicks alike). Prints how often he stood
  and moved toward or away from the slime when it grew or shrank;
  `--csv` writes the rows. Waiting on his first games with the line.
- **Drills as training rows** (12-01, Scott: move away from hand rules):
  with `LARDER_OBS` a branch prints `branch-obs ... start=ROW` and
  `end=ROW` (the commander's last obs row at the save and at the
  horizon). `research/drills/learn.py DRILL_OUT OBS_DIR` scores each
  branch by the change in a logistic win chance fitted on OBS_DIR's rows
  (else slime share cut minus 0.5 x squad share lost), fits a ridge per
  alternative and judges it leave-one-moment-out against the plan as is
  and the best fixed alternative. Build a chooser in only if it beats
  both. Speed study (12-01, scratchpad report): steps 5-8 carry most
  information per hour; REPS=1 for speed (whole games repeat exactly on the 1070,
  branches from a save drift a little); 600 s caps
  with a win model save 57% of wall.
- **Every squad choice, and a hierarchy** (12-01, Scott: learn the choices,
  not hand rules): `research/bot-choices-2026-12-01/choices.md` lists about
  70 choices with code entry, clock, who makes them in the bot and his
  counts over 618 log minutes; proposes L1 plan (5 s) / L2 objective per
  squad / L3 tactics each second (move to one of 49 cells, fire mode,
  spread, heal, device) / L4 the soldier AI; and says what is learnable
  from his logs or drills. Scott's doc:
  https://claude.ai/artifact/Te7aXV1Xc2k9PUwJ1mwswb. L3 movement first.
- **League speed** (11-30, branch `claude/project-thread-ue5xye-speed`):
  the same games faster. `Sense` keeps its grid and row sums while the
  GPU grid is unchanged (`GpuWorld::held_grid_id`), `mass_near` sums row
  spans (a test holds it to the full scan), `walkers_in` scans only the
  disc's box in place (`World::mould_grid_ref`), the think grid is built
  once. League lines end `t_bot= t_step= gpu_wait=` (seconds). Training
  key `decided=SHARE:SECS` (off; `decided=0.01:30` per the throughput
  study) ends a beaten game as `how=decided won=1`; `curve_table.py`
  leaves those rows out, so curve rows come from runs without it.

## Next, in order

1. The curve: on the owner's PC when it is on and connected (Remote Control
   in C:\Users\Scott\Code: `scripts\pc-curve.ps1 -DryRun`, then `-Push`),
   else a named part on GitHub (`curve.yml`). Rows to Direction for the
   test 3 page (`curve_table.py`).
   Running 11-29 04:06Z: main vs nocounter (#952's counter shell) on
   47821972, all steps, pips, seeds 1-3 (216 games) to curve-47821972.txt;
   the bot thread reads it. Check out `-Commit` in the PC's clone
   (C:\Users\Scott\Code\slime-curve) before running: the script checks
   arms against its own copy.
2. Whether the heart siege should stay at all (hearts are not the win,
   #858): an arms pair with the siege's heart block off.
3. Rebuild the PC league on main, then delete `PAUSE`.
4. GTX 1070 retime: a Hard step 9 and the home world at 3840x2160, and a
   mid-planet save and resume of a star-map run (`scripts/pc-batch.ps1`;
   the `gpu-timing.lock` rule in project memory `gtx1070-batch`).
   Include Enemy's #975 (11-29: slime slots 3x landing, shape C 75,000,
   so 1.5x walker threads in every per-walker pass and the sort; wstat
   mould grid moved to word 16, WSTAT_BYTES 64): time 4K before/after it.
   The PC is busy with bot curves overnight; the retime waits for the
   `gpu-timing.lock` and runs alone, never beside a curve.
   Also time #1007 (11-30: GPU born/life/count counters in engine.wgsl,
   wstat grid moved to word 20, WSTAT_BYTES 80): atomics in the walker
   pass, so 4K step time before and after it.
5. D8 is decided (Scott 11-28 05:38Z, "Keep it, no new twins"): nothing.

## Tools, where to look

- Repeat probes for the GTX 1070 (lavapipe always repeats): `LARDER_HASH=1`
  prints a hash of each main buffer every frame (`HASH tick N ...`);
  `LARDER_HASH_PASSES=FROM:TO` (12-04) runs the frames with ticks in
  FROM..TO a pass at a time and prints `PASS tick N q I name ...` after
  each, so two runs name the pass they part in. Same game as without it
  (checked on lavapipe, 5:1:20:hard). 12-04: the drift is back (curve-out
  2ef9a7181, ticks 1500-1850 on 5:1:hard while a lump is live, walker
  buffers first); it was already there at fd9d0ffa0 (9f0cf449).
  Found 12-05 (curve-out 55cb36b4): `condense` (strikers, once a game
  second, between frames) picked its block leader and takers by atomicAdd
  order. Fix: `condpick`, one workgroup, slot order (Enemy's file; PR
  from this lane, told to Enemy). Next race of this kind: grep the shader
  for an atomicAdd whose returned count decides who does what.
- The bot's dials: `strat.rs` `Plan` (each dial's doc says its measurements);
  `STRAT_DBG=1` prints the hunt's choice every 10 s.
- League jobs: `league=DEPTH:SEED[:SECS[:PIP]]`, `league=run:...` above;
  `scripts/run_bot_summary.py` (`--check`, `--pace`).
- Arms batches: `.github/workflows/arms.yml` from a PR changing the queue,
  or dispatched by hand with `commit`, `shards` (up to 64) and `budget`
  (over 35 lifts the job limit to 355 min) for batches of long games.
- The star map's bot check: `Reports/star-map-2026-11-26/` (`check.sh`,
  `order.py`).
- Cloud play on software Vulkan: `mesa-vulkan-drivers`,
  `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`; a planet 3 game
  takes about 10 real minutes on 4 cores.
- The play log (`src/mould/playlog.rs`): the 10 s `crystals` line is
  `charge/taken/cover/flags` per crystal since 11-30 (cover is the
  ceiling's smoothed covered cells; flags `h` held, `g` guarded, `-`
  neither), so a crystal question no longer needs `LARDER_REPLAY`, whose
  replay drifts after about 2 to 8 minutes. Since the log review (11-30,
  `Reports/play-log-review-2026-11-30/`) it also writes `map` lines once,
  `fell` and `lost` lines, a `squad` line per squad and a coarse `slime`
  map every 10 s (from `World::mould_grid_held`, never a read-back of its
  own), `cap=` and kills by source on `t=`, and the camera's `at=` on
  `frames`. Then (third PR) GPU counters in the readout: `wstat` 16-18
  born/starved/withered running totals, 19 specks out, the grid moved to
  word 20 (`WSTAT_BYTES` 80), the `reached` buffer copied (`RO_REACHED`);
  the log's `born= starved= withered= ready= specks=` and crystal flag
  `r`. Still missing: wall health, burning cells, drops.
- Saves in play (Scott 11-30 20:16Z: "I would say F9 saves" and
  "Autosaving is also good if you can make it work without pausing my
  game"; `resume.rs`): F9 also saves the game to `play-saves/LOG-noteN.sav`
  (gitignored, newest 10 kept, not sent with the logs) and the log gets a
  `save t= note n= file= mb= hitch= ms=` line; a run's planet autosaves
  to `planet.sav` every 3 min of play (`AUTOSAVE_SECS`). The save is taken
  right after a step finishes on its own (`Saves::take`), every GPU buffer's
  copy queued in one submission (`Game::save_later`, `snap.rs` `Sink`), and
  a thread waits and writes; `hitch=` is the frame's share. Threads open
  one with `LARDER_REPLAY=LOG LARDER_FROM=SAVE` and the log's keys, on the
  log's build (reach the file through Remote Control on his PC).
