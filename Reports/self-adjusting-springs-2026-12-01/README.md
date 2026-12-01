# Self-adjusting springs (Lab, 2026-12-01)

Scott wants slime size to come from food without a system that constantly
needs rebalancing. The 12-01 springs census (`Reports/food-flow-exploration-2026-11-30/`)
used one hand-picked rate (8.4e-6, planet 2's Sprawler) on every slime type
and ended smaller than today on 29 of 31 maps. Its independent review found
why: every type has the same upkeep (0.0002) but landings grow with depth
while crystal charge does not, so walkers a unit of charge rise about 3x
from depth 1 to 12 and a fixed rate starves deep planets.

This prototype sets the rate per slime at landing from numbers the game
already has, with no per-type number:

- `spring_auto=K` (0 off, on this branch only): at the ceiling's first
  second `spring = K x density x upkeep`, where density is today's ceiling
  walkers a unit of held charge (3x landing over three quarters of the
  planet's charge, floored at landing over held charge). At equilibrium a
  crystal feeds flow / upkeep walkers, so food alone keeps about today's
  ceiling.
- `crystal_eat` is raised to `5 x spring x` the richest crystal's charge a
  cell (`SPRING_DRINKERS` 0.2), so a fifth of its cells drink its flow.
- The ceiling is still worked out for the log but caps no births and raises
  no upkeep; today's pace (0.5% a second) and the slots stay.
- Walkers' energy stops at birth energy (no bank), as in the census.

Code: `ceiling.rs` (`spring_auto`, `SPRING_DRINKERS`), `engine.wgsl` (`eat`,
`life`, Params `food_spring`), `gpu/mod.rs` (`spring`, `spring_auto` keys),
plus the `LARDER_BEHAVE` counter in `headless.rs`.

## The test (the review's)

[`census.ps1`](census.ps1): the six slime types that do not sleep (the
Sleeper's dream buds are free and its sleepers pay no upkeep; the Dozer
likewise) x run seeds 1796057740-43 x two arms (today, `spring_auto=1`; the
Sprawler also `thread_fed=0.3` as in the census), slime alone 10 minutes,
48 games, about 50 minutes on the 1070.

Pass: no type ends below 0.7 of today's walkers at 10:00 on 3 of its 4
seeds. Fail: keep the counted ceiling.

On Scott's PC:

```
git fetch origin claude/project-thread-rxdw12
git worktree add --detach ..\slime-springs FETCH_HEAD
cd ..\slime-springs
cargo build --release --locked --bin larder-world
powershell -ExecutionPolicy Bypass -File Reports\self-adjusting-springs-2026-12-01\census.ps1
```

## First look (cloud, software GPU)

Planet 1 (Drifter), run seed 1796057740, 2 minutes: the auto rate came out
1.04e-5 (density 0.052, upkeep 2e-4), least `crystal_eat` 0.027. Today
22,176 walkers at 2:00, springs 17,248 (0.78), with 115 walkers at zero
energy and only 2,246 ready to bud against today's 11,046: the Drifter
covers its crystals whole (805 of 805 cells), so the walkers on them sit
full and waste food while the body off them, with no bank, starves. Food in
is enough for about 70,000; it is not reaching the body.
