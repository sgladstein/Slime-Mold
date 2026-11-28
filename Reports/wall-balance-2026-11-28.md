# Wall balance check, 2026-11-28

Asked by the owner 17:35Z ("Balance check the walls. You probably shouldn't
be able to repair while it is actively being attacked"). Main 44e64e8, after
#907 (weaker walls by planet, Harden in place) and #930 (the run bot walls
in), with #935's wall repair read. The page for the owner:
[Wall balance check](https://claude.ai/artifact/KTeyko22Z1aYY9S6vUq6XY).

## What a wall costs and holds

A wall is 2 dish cells thick at 20 food a dish cell of length, so 10 food a
cell. Cell health is `run::WALL_HP` (100 on planet 1 down to 33), so
health per food is `WALL_HP / 10`. Each Harden level costs the first price
and adds the first health: health per food is the same at every level and
the same as a second wall behind it. Before #907: 400 a cell, and Thicken to
8 cells deep, 40 health per food and 3,200 bites to cut one hole through a
full wall against 800 today on planet 1.

## How hard the slime bites the bot's walls

The run bot's plan (`scripts/run-bot-plan.txt`; three plain walls laid once
in the first 15 s, never hardened or repaired), run seed 1, 300 game s, on
software Vulkan, each wall's wear read every 5 s with `World::wall_wear_at`
through a local print in `league.rs` (`wall-balance-2026-11-28.measure.patch`,
not merged). One seed a planet: a first look, not a census.

| Planet | Walls (cells x health) | Lost by 5:00 | |
|---|---|---|---|
| 1 | 58, 56, 55 x 100 | 459, 330, 109 health (8%, 6%, 2%) | no hole |
| 2 | 57, 56, 55 x 86 | 24, 12, 18 | untouched; won 4:20 |
| 3 | 57, 56, 56 x 78 | 81%, 82%, 66% of cells rubble by 2:25 | breached ~0:50, ~100 health a second a wall in the raid |

Note: `league=D:S:SECS` with no `plan=` plays a plan without `wallin` and
lays no walls; give it the plan line.

## Repair

#935 priced a wall's repair as its first price times the share of its whole
(hardened) health lost, and a builder mended the whole health over the
wall's raise time. A level-4 wall mended at a quarter of the food a health
point and four times as fast: one builder on planet 3 (~200 health a second
on a plain 28-long wall) out-mended a raid twice over, 8x hardened.

**Owner's card 17:56Z, "Fix repair, leave wall health":** repair is priced
and paced by the placed wall's health (`Game::wall_need`): a health point
costs what it did to build, and a builder mends a level-1 wall's health over
its raise time at any level. With #937 (no repair within 3 s of the slime
hurting it) a hardened wall is patched between raids at its full cost.
`run::WALL_HP` stays until he has played it (his last play log, 07:23Z,
came before #907 merged at 07:30Z). Turned down for now: Harden at 1.25x
a level, more bot evidence first.
