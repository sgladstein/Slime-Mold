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
  after each step. Kills by cause (strike, burst, fire, turret, other) and by
  cast slot, kills a hit, flight by how a bullet ended, a row a second. No
  counter of its own in the game; the test checks it adds up to the game's.
  Germ deaths (starving in the engine) are not counted.
- `mould/range_box.rs`: `Spec` (preset, distance, slime kind, ground,
  squad, dummy, curve, seed; `box=` words) and `map(&Spec)`, the walled box
  in map cells.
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

## Next

1. A last-planet line on owned cards in the shop (kills, hit share) from the
   planet's `run_tally`, carried on the run.
2. An optional turret spot in the box; the field notes thread's combo
   spotter beside `FightTally` once it is shared.
