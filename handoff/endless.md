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

## 12-01 05:00Z: Scott's first game, and the fixes

His 04:18Z game got easy from wave 6: he cleared the nests, the slime's
ceiling fell with it (the birth cap follows the walkers alive) and waves
came at 330 to 490 walkers; clock-ended waves sent marchers home to
starve; he quit with 50k food. Fixes (folded into PR #1030 with the shop):
the ceiling never falls under its landing times `endless_growth` (grow
0.25), `endless_home` spawns the whole shortfall on the nests over the
build phase (unguarded nests first), a wave ends at `wave_done` 0.85 of it
dead (`wave_secs` 300 the most), `Game::call_wave` (N, or a click on the
pill: `Model::twist_click`, `HudEvent::TwistPill`) pays the skipped
seconds' food at the last 10 s rate (his 04:43Z ask) and a point per 2 s.
Shop gaps closed: `Shop::pane`, `Run::waves_held` deepening the pick
(`ENDLESS_WAVES_DEEPER` 3), Bigger landing lands at the beacon
(`Game::land_at_beacon`). Headless prints an `endless t` line a second.
Next: edge pods (a squad on every nest kills the refill), mini-boss waves.

## 12-01 05:40Z: pods and mini-boss waves

`larder_world/endless_waves.rs`: `Game::endless_pods` (two spots at the
map's edge by walking distance from the beacon, apart from the nests,
chosen at the first second), `refill_spots` (unguarded nests; on every
`POD_EVERY` = 3rd wave the pods take `POD_SHARE` 0.4 in the last 15 s, and
all of it when every nest is under the squad's guns), `endless_boss`
(every `BOSS_EVERY` = 5th wave, kinds in turn Sapper, Hunter, Pinwheel,
formed in the biggest part out of reach, `rules.boss.kind` forced for the
call). `wave_extra` names them on the HUD.

## 12-01 06:20Z: review fixes

#1030 merged (shop + refill + Next wave). Scott asked for an adversarial
review and a bug check after the list; both ran (subagents) and their
findings are fixed on the restarted branch with the pods/bosses commit:
Restart rebuilds `Run::endless(seed)` (shop loot was farmable), `keep_trial`
sells during a sale (click + Buy did nothing), Reroll/Hold test
`selling()`, bosses only on multiples of 5 (came every wave from 5), at
most 2 (four lumps), the beacon's pull is the lure field alone in a wave
(a lure stole it), `under_guns` counts turrets, the call pays pumps and
guards over 30 s (not drains), `land_upgrades` keeps the kit (sets
`kit.rules`) and scales live soldiers' hp, the pick keeps the held/rare
card, one refill spot a second (same-tick spawns drew the same slots),
`over` adds armour once the slime is at its slots, end screen counts waves.
Not done: HUD "from the edges" when pods are guarded; `endless_lines`
reads default rules; no-`base` window loses a sale (menu=0 only).

Later on the same branch: the refill picks the barest uncovered nest
(cover from `crystal_covered_each`), within 6 nest radii, and overflows to
the pods late in the break when every nest is packed; the slime's upkeep
is divided by `endless_growth` (the nests' food held about 40,000 walkers
and refill past that starved). Fast-clock films (25 s waves) end waves on
the clock, so their marchers starve going home: judge refill only on
real-clock films or play.

## 12-01 15:30Z: saved on quitting

Scott 15:28Z: "Endless mode should save your run when you quit to resume
later." Thread "Save Endless runs on quit", branch
`claude/project-thread-2wide2`. `resume.rs`: `App::save_endless` writes
`endless.sav` beside `run.txt` (planet.sav's layout, `read_planet` reads
it, then the window's runs as save text: `args.run` and the loadout
panel's copy when the shop between waves is open, `endless_extra`) on
Quit, Main menu and the window's close (`save_planet` hands it on), and
the 180 s autosave and F9 take it in play (`Due` carries the runs into the
save's tail). `resume_endless` on the menu's Endless lands it paused, the
shop reopened with the panel's run (`open_panel(None)` then the saved
copy). The file stays after a resume; `drop_endless` on Restart, on the
beacon's fall (`carry_on`) and when a save finds the game ended.
`Run::save_text` now keeps `endless`, `waves_held` and `sale`. The
Endless row's caption and the menu notice (`note_endless`, read as the
menu opens). Across builds: every save also writes `endless.txt` (run
text, `[panel]`, `[board]` from `Game::endless_board`,
`larder_world/endless_board.rs`); `resume_endless` falls back to
`land_board` (one game second for the beacon, then
`Game::restore_board`) when `endless.sav` is another build's or won't
read. Not kept across builds: the slime (relands), walls' holes, mines,
squad splits. A new Endless field worth keeping across builds goes in
the board's text.

## 12-01 18:30Z: walls cost steps

Scott 18:05Z: walled in, the slime's drive to his base "was way down".
Why: the beacon's field (`time_lure_paths`) and the march's way
(`send_raid`) were built on `slime_ground`, where his walls are closed
like rock; walled in, every block outside read `u32::MAX`, so the calm
slime felt no pull and the march went straight at the beacon
(`down_way`'s fallback). His card 18:10Z: "Walls cost steps (cheapest
way)". Built: `raids::round_walk_walls` (the lure's search with each
block of wall crossable at an extra cost; `round_walk_from` is it with no
walls, so planets are unchanged), `Game::wall_walk` (per fine cell: 80
fine cells of walking at a plain wall's health, x `wall_full(level)`
over a plain wall's) and `Game::walled_way` (endless only, none with no
wall standing), used for the beacon's pull and every endless raid. Key
`set=wall_walk=N` (0: walls are rock again; since 19:30Z a `Rules` field, the Experiments row `walls_cost` on planets). Test
`walls_cost_steps_and_a_short_gap_wins`. Films (seed 7, idle, ring of 8
walls round the beacon, wave 1 at 20 s): first kills before 1:40 against
between 1:40 and 2:20 with walls as rock, east wall eaten through by
3:00. Next: the timed waves (his 18:14Z note).

## 12-01 19:10Z: waves on a clock

Scott 18:14Z: waves on a timer long enough that most slime has attacked
by then; no set break; a break only once all the slime is dead (the old
85%-dead end let a squad keep a few walkers alive and farm). Built:
`EndlessRules::every` 210 s from one set-off to the next whatever is
left (`gap`, `wave_secs` and `wave_done` gone; keys `endless_every`,
`endless_clear`, `endless_pull`); `clear` 0.95 of the wave's slime at its
most (`Endless::set_off`, now the peak) dead = beaten, `Phase::Build` is
the earned break; the nests wake a wave's shortfall in its first
`SPAWN_SECS` 15 (`endless_home(e, t, n, by)`, `refill_spots(.., n)`),
then `Game::endless_fighting` holds the birth cap at the walkers alive
(`ceiling.rs`) so a wave can be beaten; a wave still on when the clock
sends the next is held then (`endless_held`, shop due, a wiped squad's
soldier back once a wave is held, any phase). Beacon pull x3
(`Game::beacon_way` steepens the field; at 3 or 6 wave 1 was 80% to kill
at 2:00 against 84% at 1, seed 7 idle). Films (seed 7, idle, first 20):
wave 1's body reaches the beacon about 2:00 after it sets off; at the
clock the idle squad had 58% still to kill and wave 2's refill woke
14,250 to 20,700 in 6 s. Test `waves_come_on_the_clock_and_a_break_is_earned`.
Fixed 12-25: `EndlessRules::march_time` 180 s (key `endless_march_time`) is set on each wave's raid rules: the far nests' march is about two minutes, so at the planet's 90 s it let go mid-map and streamed.

## 12-14: beacon 1000, wave 1 at 0:30

Scott 12-13: "I tried to lose and couldn't". His card 12-14 15:17Z picked
`beacon_hp` 1000 and `first` 30 s (were 3000 and 60). Replays and the
variants tried are in the `EndlessRules::default` comment and the ledger
row. Measure with `larder-world look=DIR endless=1796270839 mode=squads
hand=idle at=900` (mode=squads matters: without it the larder steal and
overrun end the game instead of the beacon). Play logs don't record the
beacon's health yet.
