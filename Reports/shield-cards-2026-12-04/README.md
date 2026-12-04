# The shield's cards: Shield pulse and Repulse (2026-12-04)

Scott's 12-03 22:35Z ruling gave the energy shield "its own cards" (a pulse
on break, a push on raise); the coordinator's 12-04 02:14Z note: build them
and the run bot's use on the Lattice default. Built in
`larder_world/shields.rs` (`shield_throw`, `break_shield`); the rules are in
[squad mode](../../wiki/world/squad-mode.md).

Both are Squad items that need the shield, three levels, and both are a real
throw of walkers (`squad::Burst::fling`, as a mortar's or a burrower's), so
what you see is the slime moving.

| Card | When | What | Planet 2 film (seed 1, greedy, level 2) |
|---|---|---|---|
| Shield pulse (150) | the bubble breaks: charge spent, or Space while it is up | slime inside and to 1 cell a level past the skin dies; past that, thrown 3 cells a level | break at 34.8 s: 140 killed, 295 thrown |
| Repulse (120) | the bubble rises | slime inside and round it thrown 3 cells a level past the skin, none killed | raise at 32.5 s: 476 thrown, then 0-1 presses a step |

Pulse first killed only inside the skin: the bubble had kept the slime out,
so a break killed 28 to 39 and the slime pressing on it lived. It now kills
a band past the skin.

Clips (`clips/`, 10 frames a second from the game's frames, software
renderer): `pulse-zoom12.mp4`, `pulse-zoom6.mp4` (game s 32.0-36.0, raised
by `set=shield_at=32.2 set=shield_every=100 set=shield_pool=1500
set=shield_pulse=2`), `push-zoom12.mp4`, `push-zoom6.mp4` (31.8-36.0,
`set=shield_auto=3 set=shield_cool=8 set=shield_push=2`), all with
`run=1:2 mode=squads hand=greedy set=shield_lv=1 centre=squad,Z`.

The run bot (`scripts/run-bot-plan.txt`) buys the shield after its other
five upgrades and raises it when 3 walkers touch its squad; not yet
measured on the curve.
