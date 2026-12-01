# Handoff: the endless mode (hold the beacon), 2026-12-01

Thread "Explore a tower defense slime mode" (started 12-01 00:43Z by Scott's
ask). Brainstorm page and his answers: `Reports/tower-defense-2026-12-01/`;
what is true now: `wiki/world/endless.md`.

## State

- First playable build on branch `claude/project-thread-iu5lb9`: the menu's
  Endless row (`StartEvent::Endless`, `endless=SEED` on the command line),
  bare nests bud new slime between waves (`Game::endless_home`,
  `World::spawn_at`),
  `mould/endless_map.rs` (nests first, then home crystals),
  `larder_world/endless.rs` (`EndlessRules`, `Game::time_endless`, the
  beacon `Kind::Beacon`, `Game::sealed`), `Run::endless` and
  `Ground::Endless`. A run under way waits in `App::held_run` and its saves
  are left alone (`App::endless_on`).
- Small edits in other lanes' files: `raids.rs` (`send_raid` pub(super),
  the beacon in the lure field), `turn.rs` (`time_endless`, `check_end`
  returns early in the mode), `draw.rs` (the HUD pill, clock, beacon
  colour and panel), `start.rs` (the Endless button shares the Run row: a twelfth row broke the fit tests).

## Next

1. The shop between waves: a pick of one of three every wave, the full
   store every five (his 00:47Z ask, agreed 01:11Z).
2. Waves that change: mini-boss waves (Sapper at the walls), pods at the
   edges, later several slime kinds in one game (engine work).
3. Tune the beacon's health, the clock and the wave sizes from his play.

## 12-01 03:40Z: harder, and the review's fixes

Scott asked for harder after seeing wave 1 hurt nothing. Defaults now 60 s
first, 120 s waves, 60% size, armour from wave 1, `march_upkeep` 0.25 (half
of each wave starved on the walk in). An adversarial review found five bugs,
all fixed in #1027: demolishing the beacon (instant loss, infinite bank),
"inf" repair, guard pay on sealed nests, a goal bar, a held run's
`planet.sav` dropped after Endless. Next: nest budding with Enemy's
`World::spawn_at` (#1028): now wired in, `RaidAim::Home` removed.

## 12-01 04:40Z: the shop between waves

`Game::take_shop` (endless.rs) owes a shop once a wave is over; the window's
`endless_shop.rs` opens the loadout panel over the paused game with
`Run::endless_sale` (`Sale::Pick`: three cards, `buy` takes one free and
clears the rest; `Sale::Store` every `STORE_EVERY` = 5 waves: `Run::selling`
lets the panel sell). `close_loadouts` lands upgrades (`land_upgrades`).
Stills: `menu=shop-wave`, `menu=shop-store` with `endless=SEED`. Without a
window (films, bots) the points come in and nothing is picked.
