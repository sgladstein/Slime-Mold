# Handoff: the endless mode (hold the beacon), 2026-12-01

Thread "Explore a tower defense slime mode" (started 12-01 00:43Z by Scott's
ask). Brainstorm page and his answers: `Reports/tower-defense-2026-12-01/`;
what is true now: `wiki/world/endless.md`.

## State

- First playable build on branch `claude/project-thread-iu5lb9`: the menu's
  Endless row (`StartEvent::Endless`, `endless=SEED` on the command line),
  slime sent home to bare nests between waves (`Game::endless_home`,
  `RaidAim::Home`),
  `mould/endless_map.rs` (nests first, then home crystals),
  `larder_world/endless.rs` (`EndlessRules`, `Game::time_endless`, the
  beacon `Kind::Beacon`, `Game::sealed`), `Run::endless` and
  `Ground::Endless`. A run under way waits in `App::held_run` and its saves
  are left alone (`App::endless_on`).
- Small edits in other lanes' files: `raids.rs` (`send_raid` pub(super),
  `RaidAim::Home`, `raid_pending`,
  the beacon in the lure field), `turn.rs` (`time_endless`, `check_end`
  returns early in the mode), `draw.rs` (the HUD pill, clock, beacon
  colour and panel), `start.rs` (the Endless button shares the Run row: a twelfth row broke the fit tests).

## Next

1. The shop between waves: a pick of one of three every wave, the full
   store every five (his 00:47Z ask, agreed 01:11Z).
2. Waves that change: mini-boss waves (Sapper at the walls), pods at the
   edges, later several slime kinds in one game (engine work).
3. Tune the beacon's health, the clock and the wave sizes from his play.
