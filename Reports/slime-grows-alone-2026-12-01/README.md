# Why three slimes shrink when left alone (2026-12-01)

The thread "Make every slime grow when left alone" (Enemy work), from the
64-game every-type census of the same morning
([census-every-type.tsv](../food-flow-exploration-2026-11-30/raw/census-every-type.tsv),
main `c018d9cc0`, idle squad, slime alone 10 game minutes, run seeds
1796057740-43): the Sprawler died on 2 of 4 maps, the Dozer fell to 0.3-0.5
of its landing, the Grudge ended at 0.4-1.3 of it. The owner's ruling of
2026-11-30 19:35Z is that every slime takes every crystal in time.

Rig: software GPU (lavapipe), `LARDER_BEHAVE=1` with
[the behave counter](../slime-behaviour-plan-2026-11-30/raw/behave-counter.patch),
plus a local line of the engine's running birth, starvation and wither
totals and the dormant count (`wstat[12]`). Two squads: the census's
`hand=idle` (free fire; on planet 2 it is eaten by about 1:00), and
`hand=still set=drain=0` (holds fire, nothing bites it). The still squad is
an artefact on planet 2: soldiers that cannot be eaten keep a slime body
parked on them with nothing to eat, so it is a control, not the measure.
One seed is one map; runs are chaotic (a still with `at=` perturbs a run),
so a single game is a direction, not a number to cite.
[raw/alone.ps1](raw/alone.ps1) is the paired batch for the GTX 1070.

## The Dozer (planet 12): its sleepers die faster than it can bud

Seed 40, still squad, from the landing: 240,000 of its 270,000 walkers
sleep (away from their crystals' scent every walker dozes), each dies at
`sleep_death` 1e-4 a fine step, 30 fine steps a second, so about 720 a
second; the engine's birth total rose 1,511 from 0:10 to 0:40, about 50 a
second, with 31,000 awake walkers fed past their birth energy: packed on
the crystals with the sleeping crust round them, they find no free cell to
bud into. It is not the ceiling (553,000-970,000, twice its size) and not
starvation (0 walkers at zero energy).

| Arm (seed 40, still squad) | landed | 0:30 | 1:00 | 2:00 | births 1:30-2:00 |
|---|---|---|---|---|---|
| today | 276,585 | 259,389 | 240,559 | (census 10:00: 141,787) | |
| `dream` 0.0003 | 276,585 | 270,239 | 262,451 | 275,283 | 33,237 |
| `sleep_death` 0 | 345,694 | 347,098 | 347,132 | 366,180 | 12,830 |

**Built: the Dozer dreams at 0.0003** (`run::DOZER_KEYS`), a tenth of the
Sleeper's: a sleeping walker buds a sleeping child into a free cell beside
it (only off the crystals' scent, at no cost, under the ceiling). Its field
then grows from its edge. Rejected: `sleep_death` 0, which also grows it
but lands it 25% bigger, since planet 12 grows 60 s alone before the squad
lands. The Sleeper keeps its trait in kind (ten times the rate) and its
card. The paired 10-minute check on four seeds on the 1070
(`alone.ps1 -Tiers 12 -Arms "still,still+dream=0.0003"`, build 8c93f4f,
branch `curve-out` a882f06eb), still squad, 10:00 against landed: seed
40 141,488 → 286,951 (276,547); 41 109,350 → 214,156 (281,945); 42
119,377 → 273,737 (247,573); 43 193,694 → 269,593 (323,298). Dream is
ahead on 4 of 4 (sign test p 0.0625) and above its landing on 2; on 41
and 43 it is still under it at 10:00, so a bigger `dream` is the next
lever if the Dozer should take more ground sooner.

## The Grudge (planet 10): the landing outruns its food, then it grows

Seed 40, still squad: it lands at 125,242 with 61,500 walkers already
under a tenth of their energy at 0:10, 40,600 at zero by 0:24, and is at
69,066 by 1:00 with nobody shooting, while 15,000-28,000 fed walkers wait
under the birth pace. Planet 10 grows 60 s alone before the landing; the
walkers that never reached a crystal spend their start energy (0.5, at an
upkeep of 0.0002 a fine step) in that minute, so they starve about 20 s
after the squad lands. From 1:00 it grows on every map (the keep census,
[census-keep.tsv](../food-flow-exploration-2026-11-30/raw/census-keep.tsv):
68,660 to 139,163, 41,015 to 62,661, 31,827 to 57,420 by 10:00). Capping
births at the game's pace during the head start changed nothing (123,949
landed, the same die-off; reverted). Not changed here: a landing bigger
than its crystals feed is the depth question the springs work is on
(landings grow with depth, crystal food does not; the census review,
[gpu-prototype.md](../food-flow-exploration-2026-11-30/gpu-prototype.md)
Batch 8).

## The Sprawler (planet 2): the wind blows it off its food

The two maps it died on are the two that rolled the wind twist (seed 40
from the north-east, 41 from the north; 42 and 43 have none and grow:
32,962 and 27,087 at 10:00 on today's main, idle squad). The wind pushes
every walker's every step a quarter of its own step downwind
(`twist.rs`); stills of seed 40 show the whole body piled in the map's
downwind corner by 2:30, off every crystal, before it starves.

| Seed 41, idle squad | 1:00 | 2:00 | 3:00 | 5:00 | 10:00 |
|---|---|---|---|---|---|
| today (wind 0.25) | 12,097 | 10,257 | 4,367 | 1,319 | dead (8:20) |
| wind 0.1 | 13,059 | 12,443 | 11,628 | 9,385 | 7,569 |
| wind off | 13,570 | 16,467 | 18,469 | 22,270 | 19,555 |

Seed 40 dies more slowly with the wind off (6,882 at 2:00, 4,371 at 5:00,
1,931 at 7:30). Its second cause is the soil: it is the one of the four
that rolled `Soil::Oases` (41-43 rolled `Bands`), barren ground everywhere
but the oases, and barren ground costs a walker 3 times the upkeep
(`barren_upkeep`) and takes no births. With the wind off, seed 40 dies at
the default 3 (1,915 at 7:30), holds at 1.5 (10,184 at 10:00 from 10,351
landed) and grows at 1 (24,020). An oasis round the nest alone (80 cells
of plain soil, levelgen) does not save it.

Every wind tried kills it or shrinks it on these maps
([raw/sprawler-fixes.tsv](raw/sprawler-fixes.tsv), idle squad, nest oasis
on in all):

| Arm | seed | 2:00 | 5:00 | 10:00 |
|---|---|---|---|---|
| wind 0.25 (today) | 40 | 5,650 | dead | |
| wind 0.25 | 41 | 10,353 | 2,246 | |
| fed walkers hold (push x 1 - energy) | 40 | 8,853 | 880 | |
| fed walkers hold | 41 | 13,573 | 3,628 | 1,076 |
| barren 1 | 40 | 9,561 | 646 | |
| barren 1 | 41 | 11,328 | 1,318 | |
| wind 0.08, barren 1.5 | 40 | 11,445 | 5,059 | |
| wind 0.08, barren 1.5 | 41 | 14,387 | 12,131 | 8,406 |
| gusts (30 s of every 2 min) | 41 | 12,970 | 11,089 | (9,644 at 7:30) |
| gusts, barren 1 | 40 | 10,834 | 8,034 | (8,965 at 7:30) |
| gusts, barren 1 | 41 | 14,551 | 16,061 | (11,021 at 7:30) |
| wind off, barren 1 | 40 | 11,948 | 17,772 | 24,020 |

Seeds 42 and 43 (no wind, Bands) still grow with the nest oasis (31,409
and 28,153 at 10:00).

Tried on seeds 40 and 41 that did not save it (still squad unless
marked): raids off, the shuttle off (`thread_shuttle` 0), the shuttle's
fed line at 1.0, `hunger_scent` 16, `roam` 0, `far_smell` 0, `explore_steps`
0, the soldiers' smell off, `energy_flow` 0 or 0.02 (0.05 is the default),
`crystal_eat` doubled, `start_energy` 1.5, the builds before #975 and
#1015, the behaviour thread's part two, a Drifter on the same maps (it died
too: it is the maps, not the Sprawler's walk), and an engine change where a
walker standing on a crystal cell is not pushed by the wind (idle squad:
seed 40 340 and seed 41 430 at 10:00; reverted). Half upkeep with
`hunger_scent` 16 (idle) held seed 41 at its one-crystal ceiling (13,445 at
10:00) but not seed 40 (1,186 at 5:00), and left 42 and 43 where they were
(29,035 and 29,120 against 32,962 and 27,087).

No wind that pushes the walkers lets the Sprawler grow on these two maps
over ten minutes.

**Built: the wind carries the crystals' scent instead** (`engine.wgsl`
`sense_at`, `WIND_LEAD` 12): a sensor smells the crystals from 12 steps'
worth of wind upwind of where it stands, so the body settles on its
food's downwind side and leans, and no step is pushed. Its trail is read
where it lies: read upwind too (the first try), the body streamed off
downwind along its own trail. **And the Sprawler pays plain upkeep on
barren soil** (`barren_upkeep` 1 in `run::SPRAWLER_KEYS`, a new key on
both engines; still no births there). Char shares the number on the GPU,
but only the Trunk chars ground. Frame cost: two adds a sensor.

Idle squad, ten minutes, one game a map
([raw/sprawler-scent-wind.tsv](raw/sprawler-scent-wind.tsv); landing
10,351 to 13,000):

| Seed | wind | today | built |
|---|---|---|---|
| 40 | north-east, oasis soil | dead | 20,806 |
| 41 | north | dead (8:20) | 31,603 |
| 42 | none | 32,962 | 18,291 |
| 43 | none | 27,087 | 28,679 |

Seed 42 ended lower than today's run; one game is a direction (42 at
`barren_upkeep` 3 with a nest oasis ended at 31,409). With the wind forced
on (`set=twist=2`, east) on 42 and 43, today's push ended at 993 and 3,058;
the scent wind at 17,558 and 6,572 (lead 24) and 21,880 and 20,962 at 7:30
(lead 12). On seed 41 lead 24 ended at 20,310 and lead 12 (scent only,
barren 3) at 11,309. On seed 40 the scent wind alone at barren 3 dies
(17 at 7:30): the soil is its cause there.

[Seed 41 at 3:00](sprawler-wind-seed41-3m.jpg) (wind from the north: the
body below each crystal) and [seed 40](sprawler-wind-seed40-3m.jpg).

The wind is Direction's twist and the owner was asked on the thread's
card (2026-12-01): scent wind (built, recommended), drop the wind, or
keep the push. The planet card now says "From the north: the wind carries
the slime's smells south, so it sits on that side of its crystals all
planet. Stand upwind of it." (Direction owns the wording).

**The owner's pick (2026-12-01 17:39Z): drop the wind twist.** No run rolls it; the cold snap is the only twist rolled. The scent-carrying wind stays on main behind `set=twist=2`, and the Sprawler's `barren_upkeep` 1 stays.
