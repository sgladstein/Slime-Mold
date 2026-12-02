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

## Next

1. Entry from a run's shop: the next slime and curve, owned gear plus the
   shop's offers on trial (his 21:02Z rule).
2. The run's live meter: a pause-menu Shots page, an end-card Shots tab and a
   last-planet line on owned cards, all from `FightTally`.
3. An optional turret spot in the box; the field notes thread's combo
   spotter beside `FightTally` once it is shared.
