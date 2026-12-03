# Handoff: the gun range box and the fight counters, 2026-12-01

Thread "Overhaul the gun range with live stats" (Scott's ask 12-01 20:57Z;
design agreed 21:01Z, the shop's limits 21:02Z; his words in
`wiki/decisions-game.md`). Design doc: "The gun range and the run's live
meter" (https://claude.ai/artifact/96jbSp2iX6Z4155JX7vn1b). What is true
now: `wiki/world/run.md`, *The gun range*.

## State

- `larder_world/tally.rs`: `FightTally`, one set of fight counters read
  by differencing the game's own (`killed`, `fire_killed`, `turret_killed`,
  the rounds' `killed`/`burned`/`pops`, `last_shots`, `flown`, soldiers' hp)
  after each step. Kills by cause (strike, burst, fire, turret, device, other) and by
  cast slot, kills a hit, flight by how a bullet ended, a row a second. No
  counter of its own in the game; the test checks it adds up to the game's.
  Germ deaths (starving in the engine) are not counted.
- `mould/range_box.rs`: `Spec` (preset, distance, slime kind, ground,
  squad, walk, dummy, curve, seed; `box=` words) and `map(&Spec)`, the
  walled box in map cells, 100 by 60 dish cells since 12-03.
- The window: `rangebox.rs` (the panel, F5 Trial, F6 pin, F7 reset, the
  setup), hooks in `main.rs` (`start` builds the box when `a.range` is set;
  `rb.saw(g)` after each `shot_marks`), `events.rs`, `menu.rs`
  (`close_armory` resets the tally), `draw.rs` (the objective line) and
  `world/camera.rs` (`Camera::right`, so the box fits beside the panel).
- For the DPS thread's hidden test fight: `rangebox::offscreen_box(spec,
  &Run, device, queue)` builds the box armed from a run, and
  `App::step_box(frames)` steps it; read `app.range_box.tally` between calls.
- Entry from a run's shop (his 21:02Z rule): the shop's "Try in the gun
  range" (`StartEvent::ShopRange`, `Shop::to_range`) opens the box on the
  planet ahead (`range_box::Spec::ahead`: its slime, curve, ground by
  biome) armed from `Run::shop_trial` (a copy, `range` and `from_shop`
  set: offers free, no rolls or empties). H opens that copy as the armory;
  its "Back to the shop" or the panel's Shop button (`App::close_shop_range`)
  goes back with nothing kept. The main menu's armory waits in
  `App::dev_range`. Window test
  `a_runs_shop_opens_the_range_on_its_offers_and_keeps_nothing`.

- The run's live meter: the window keeps `App::run_tally` (a `FightTally`
  made in `start` for every planet that is not the box, observed after each
  step beside `rb.saw`). `draw::end_shots` turns it into `ui::EndShots`,
  shown on the pause menu's Shots page (`MenuPage::Shots`, `Hit::ShotsPage`,
  only while the menu is up: `wants_economy`) and the end card's Shots tab
  (`Hit::EndTab(2)`; `end_tabs` lists only the tabs the card has). The
  tables split by squad (`FightTally::squads`), rows named by
  `rangebox::cast_name`. HUD test
  `the_shots_meter_opens_from_the_end_card_and_the_pause_menu`; stills from
  `film_food` (`pause-shots.png`, with the `tally observe` cost line) and
  `film_ends` (`end-<case>-shots.png`).

- The review (2026-12-02, doc "Gun range review",
  https://claude.ai/artifact/2FY4QqfZrWQ4FDQjDKDKuT) and its fixes, in
  PR #1065: `shop_trial` opens loadout 0; range guns free; the box takes
  `Run::upgrades`, `run::bite_at(curve)` and `steal = 0`, armed with
  `Run::armed`; `close_armory` in the box keeps everything when
  `args.range` equals the armory's run, else `range_fresh` (a new box);
  `RangeBox::early` (cleared or squad down); `keeps_view` keeps the camera
  across `start` on the same box; `range_key` waits under the menu;
  `FightTally::rebase` and the counters-ran-back guard; `run_tally` rebuilt
  in `read_planet`; `drop_planet_here` (only the run's planet on screen
  drops `planet.sav`); `tally::hits_each`.
- B, A vs B at a glance (his first pick of the improvements): `Pinned`
  keeps A's `early`; `versus(b, a, higher)` prints a tile's signed change
  and whether it is better (None for shots and hits a shot); the tiles
  draw it right of the value with A's number under it; the result line
  compares the times to clear and the pin line leads with how A ended.
  `cast_name` names slot 0 after the loadout's cards; the shot table shows
  only this gear's slots. `start` writes no replay for a box. Film
  `film_range_ab` (`FILM_BOX`, `FILM_CARD`, `FILM_SIZE`): a Trial, pin,
  a card added, a Trial, stills `range-a.png` and `range-ab.png`.
- A, Trial x5 (F8): `RangeBox::series` (`Series`: the seeds done, and the
  box seed, game seed and speed to restore), `SERIES` seeds 1-5, each one's
  `OneSeed` (kills a second, secs, early) pushed in `saw`, `next_due` makes
  `range_frame` lay the next seed's box (`args.seed` and `spec.seed` both);
  the fifth makes `RangeBox::spread` (`Spread`: low/middle/high by
  `Spread::rates`, `Spread::clears`) and pauses. `range_set` with no Trial,
  `range_trial` and F8 again stop it (`series_stop`). The spread is dropped
  on a gear or box change, pinned with A (`Pinned::spread`), and drawn
  under the tiles with a dot strip. `last_seed` names the box on screen
  "Seed 5 of 5". `close_armory` with nothing changed keeps a Trial's
  result paused. Test `a_trial_x5_plays_five_seeds_and_keeps_their_spread`;
  film `FILM_X5=1 film_range_ab`.
- C, one step to compare: `range_fresh` (the armory closed on new gear)
  runs `range_set(spec, true)`, or `range_series` when A has a spread,
  if A is pinned. `Game::orders_held` (larder_world.rs, serde default) is
  checked first in `Game::apply` (cmd.rs) and refuses every command;
  the window sets it from `RangeBox::holds_orders` (a Trial running) in
  `start` and each `range_frame`. The objective line says orders wait.
  Mid-Trial the count tiles compare against A's first n whole seconds
  (`FightTally::seconds`). Film `film_range_ab` adds `range-b-mid.png`.
- D, toughness: `Hit::Curve(k)` pills 1-8 set `Spec::curve` (already the
  box's `run_shape` keys and `bite_at`); `tough_words` puts "planet 4 (2.8
  blows)" (`run::blows`) in the setup line and A's label. The box test
  checks planet 4's bite reaches the rules.
- E, credit: `rounds::PopBy` (Unknown, Squad(q), Turret, Device) and
  `Pop::by`/`Pop::slot` (serde default), set from `Rounds::pop_by`/
  `pop_slot` in the hit path, `Pending`, the sprayer and
  `cast_device_at`; `Rounds::device_killed` counts device pops' kills in
  `flush`. `FightTally`: `CastTally::bursts` and `Second::cast_bursts` by
  squad and slot from squad pops only; `Cause::Device` (CAUSES 6) = device
  casts + `Kit::killed` (in `Game::killed` since #1087, 12-02).
  `burst_of_slot` is gone. `ui::shots::CAUSE_INKS`/`CAUSE_NAMES` have
  Devices (brass). Tests `a_devices_casts_are_its_own_not_a_squads` and
  the slot check in `the_tally_adds_up_to_the_games_kills_and_shots`.

- Scott's 12-03 asks (04:07Z, 04:34Z; in `wiki/decisions-game.md`):
  `W`/`H` 100 by 60; `Spec::dist` defaults to `FAR` (the far end) and
  `Spec::walk` (default on) makes `App::start` give squad 0 an
  `Order::Fight` to `Spec::target()`; `box=...,stand` turns it off, and
  the shop's hidden fight (`testfight::specs_for`) stands at `STAND_AT`
  20. The Distance and Squad pills and `Hit::Dist`/`Hit::Squad` are gone,
  Dummy is on the Target row. `RangeBox::army` (the most `Game::army()`
  the box had) is read in `start` as the next box's `Spec::squad`.
  `FightTally::first_shot`, `soldier_secs`, `Second::alive`,
  `per_soldier`, `per_soldier_last`, `per_soldier_first`. DPS: the plain
  rifle (`Rifle::run` = `Run::range(1)`) fought hidden in the shown box
  (`RangeBox::shown_spec`) by `Fights::boxes`, kept in
  `App::range_rifle` (16), stepped 4 ms a frame from `range_frame`
  (`rifle_work`; `rifle_finish` for films and tests); `dps_of` = 10
  (`Rifle::dps`, the shop's rifle) times kills a soldier-second over the
  rifle's. The strip over the tiles, the over-time chart and the x5 rows
  read it; `OneSeed` keeps `seed` and `per_soldier`, `Pinned` its `spec`.
  The shop's estimate beside it is `dps::fitted_pair` for the armory run's
  loadout 0 at the box's curve. The armory's way in reads "The gun range"
  (`shop.rs`). Test
  `the_far_box_walks_up_reads_dps_and_keeps_bought_soldiers`; film
  `film_range_ab` defaults to a far Charge and prints the rifle's rate.

## Next

Scott's pick 12-02 01:30Z, in this order, after #1065 merges:

1. B: done (above), its PR after #1065.
2. A: done (above).
3. C: done (above).
4. D: done (above).
5. E: done (above). All five of his picks are built.

Later: a last-planet line on owned cards in the shop; a turret spot in the
box; the panel's text at 720p; the field notes' combo spotter.
