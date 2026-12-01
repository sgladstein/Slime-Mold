---
title: The endless mode (hold the beacon)
kind: design
status: open
updated: 2026-12-01
sources:
  - Reports/tower-defense-2026-12-01/README.md
code:
  - EndlessRules
  - Game::sealed
  - Game::time_endless
  - Kind::Beacon
  - Run::endless
  - endless_map::map
---

# The endless mode (hold the beacon)

## Now

A tower defense mode from the main menu's **Endless** button, beside Run (command line
`endless=SEED`): planet 1's kit and slime on its own map, where the only
crystals the squad can use ring the landing and the slime lives in three
sealed nests at the far ends (no pump, no drain). A beacon stands at the
landing; the slime comes for it in waves on a clock (60 s to build, then a
120 s wave, 40 s between), each a raid of 60% of the slime's mass growing
4% a wave to 90%, its marching members one blow tougher every two waves
from wave 1, the slime paying a quarter of its upkeep while a wave is on
(on all of it, half a wave starved on the two-minute walk in). Harder since
his 12-01 03:03Z "Yes make it harder": the four soldiers a game starts
with now fall in wave 2 (about 5:00, was 6:00) and the slime grows through
the waves (30,000 to 42,000 by 5:30, was down to 13,700).
During a wave the beacon pulls the calm slime from the whole map along the
lure's field; between waves a nest left bare gets slime sent back to it,
the nests always count as held, and the slime's ceiling grows 15% a wave
held, so it regrows and gets bigger (pulled all the time, it left its
nests, starved and shrank by half in the films).
Only the beacon's fall (3,000 health) ends it; a wiped squad gets one
soldier back at the beacon when the wave ends. The numbers are first
guesses. The brainstorm and his answers: [report](../../Reports/tower-defense-2026-12-01/README.md).

## Owner's word

- 2026-12-01 00:43Z: "some sort of special Crystal or some sort of structure the slime has to destroy. And there are increasingly difficult waves of slime that come at you, and the whole point is to build up defenses walls turrets to protect."
- 2026-12-01 00:47Z: "In between waves you get to shop at the store, or maybe every five waves or x number of waves?" (01:11Z: agreed to a pick of one of three every wave and the full store every five.)
- 2026-12-01 01:03Z: "Endless mode in the menu for now. Maybe it becomes a planet later on."
- 2026-12-01 01:11Z: the larder is old, so a new building to defend, soldiers spawn as normal; no striking out to win ("If it's just a source though, either a nest or pods or both work"); walls as in the normal game; start like planet 1 with crystals only in the home base; a new generator; squads stay; lose only when the beacon falls, a new soldier at the beacon after a wave if all died.
- 2026-12-01 03:03Z: "Yes make it harder" (on the four starting soldiers holding the beacon through three waves).
- 2026-12-01 01:12Z: "the slime will need some slight changes to motivate them to get to the building. Otherwise, in a normal game while there are raids the majority of the slime stay back."

## Open

- The shop between waves (a pick each wave, the store every five).
- Waves that change kind (one slime per game today), mini-boss waves, pods at the edges.
- Tuning the beacon's health, the clock and the wave sizes in play.
- The slime keeps to one nest. Slime sent home to a bare nest does not
  stay there, so a squad that holds shrinks it (film, run seed 7, nine
  soldiers: 26,500 walkers at 3:05 to 7,100 at 8:40, nest 2 never
  refilled); left alone it regrows (8,800 to 15,300). A nest that buds new
  slime itself needs a spawn in the GPU engine (Enemy).

## Sources

- [brainstorm and answers](../../Reports/tower-defense-2026-12-01/README.md).
