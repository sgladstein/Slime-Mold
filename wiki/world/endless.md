---
title: The endless mode (hold the beacon)
kind: design
status: open
updated: 2026-12-14
sources:
  - Reports/hold-finale-design-2026-12-11/README.md
  - Reports/tower-defense-2026-12-01/README.md
code:
  - App::resume_endless
  - App::save_endless
  - EndlessRules
  - Game::call_wave
  - Game::endless_board
  - Game::endless_boss
  - Game::endless_fighting
  - Game::endless_pods
  - Game::restore_board
  - Game::sealed
  - Game::take_shop
  - Game::time_endless
  - Game::walled_way
  - Kind::Beacon
  - Run::endless
  - Run::endless_sale
  - endless_map::map
---

# The endless mode (hold the beacon)

## Now

A tower defense mode from the main menu's **Endless** button, beside Run (command line
`endless=SEED`): planet 1's kit and slime on its own map, where the only
crystals the squad can use ring the landing and the slime lives in three
sealed nests at the far ends (no pump, no drain). A beacon stands at the
landing; the slime comes for it in waves on a clock (30 s to build, then
one every 3:30 whatever is left of the last; his ruling 12-01
18:14Z), each a raid of 60% of the slime's mass growing 4% a wave to 90%,
its marching members one blow tougher every two waves, the slime paying
a quarter of its upkeep while a wave is on. The nests wake a wave's
shortfall in its first 15 s; then it breeds no more. With 95% of it dead
the wave is beaten and the rest of its time is a break: the nests refill
the slime up to its ceiling (25% of its landing more a wave held, never
less; unguarded nests first) and **Next
wave** (N, or a click on the wave's pill) calls the next early, paying
the food the pumps and guards would have made meanwhile and a shop point
for every 2 s. During a wave the beacon pulls the slime from the whole
map along the lure's field (3 times a lure's lean), on which the player's walls are a long way
round, not rock (`Rules::wall_walk`: a cell of wall is worth 80
of walking, more as hardened; his card 18:10Z): it takes a gap when the
detour is shorter, else bites through the wall's cheapest stretch.
Only the beacon's fall (1,000 health) ends it; a wiped squad gets one
soldier back at the beacon once a wave is held. [Brainstorm and answers](../../Reports/tower-defense-2026-12-01/README.md).

Each wave held (beaten, or still on as the next sets off) pauses the
game under the loadout panel with a sale (`Run::endless_sale`): three
gun cards, one taken free, drawn a planet deeper every 3 waves held;
every fifth the whole store at its prices, with 40 points a wave and the
starfall's points. What it sells lands at once (`land_upgrades`).

## Saving

**Saved on quitting** (the owner, 12-01 15:28Z: "Endless mode should save
your run when you quit to resume later"): Quit, Main menu or closing the
window writes the whole game as it stands to `endless.sav` beside the
run's `run.txt` (`App::save_endless`): `Game::save` (the map, the slime
mid-wave, walls, turrets, the wave and its clock, the bank) as a run's
planet is saved, plus the run as its save text with the shop between
waves if it was open; and every 180 s of play without a pause
(`AUTOSAVE_SECS`). The main menu's Endless row then says "Carry on your
saved game" and lands it, paused (`App::resume_endless`), the shop open
again with its cards if he quit in it. The save stays until the beacon
falls or Restart, so a crash after a resume loses at most the last
autosave. A campaign run held aside keeps its own saves.

Only the build that wrote `endless.sav` reads it, and `play.cmd` pulls a
new build on most launches, so each save also writes `endless.txt`: the
run's save text and the board (`Game::endless_board`: waves sent and
held, bank, the beacon's health, each standing building's place, level,
health and own loadout, the soldiers alive). Another build lands the map
fresh and reads the board onto it (`Game::restore_board`): the slime
lands anew on its nests and the build phase's refill grows it to the
wave's ceiling, the next wave after a build phase, walls whole, ghosts
refunded. Tests: `an_endless_game_left_mid_wave_carries_on`,
`an_endless_game_carries_on_in_another_build`.

## History

- 12-01 03:40Z, after his "Yes make it harder": the four soldiers a game
  starts with fall in wave 2 (about 5:00, was 6:00) and the slime grows
  through the waves (30,000 to 42,000 by 5:30, was down to 13,700).
- 12-01 05:00Z, after his first game: waves end on kills, not a clock; the
  nests refill a slime the squad wiped; Next wave.
- 12-01 19:10Z, his 18:14Z ruling: waves on a 3:30 clock, a break
  only once the wave is 95% dead (it was: a wave ended at 85% dead, 5
  minutes at most, then 40 s to build, so a few walkers kept alive held
  the wave open while the squad farmed).
- 12-01 05:40Z: two slime pods at the map's edges (`Game::endless_pods`,
  open ground far from the beacon and the nests) wake 40% of the refill in
  the last 15 s before every 3rd wave, and all of it while the squad's
  guns cover every nest; every 5th wave brings a mini-boss (sapper, then
  hunter, then pinwheel; two from wave 10) formed in the
  slime's biggest part out of reach (`Game::endless_boss`). The HUD's
  wave line names them ("Wave 5 with a sapper", "from the edges too").

## Owner's word

- 2026-12-01 00:43Z: "some sort of special Crystal or some sort of structure the slime has to destroy. And there are increasingly difficult waves of slime that come at you, and the whole point is to build up defenses walls turrets to protect."
- 2026-12-01 00:47Z: "In between waves you get to shop at the store, or maybe every five waves or x number of waves?" (01:11Z: agreed to a pick of one of three every wave and the full store every five.)
- 2026-12-01 01:03Z: "Endless mode in the menu for now. Maybe it becomes a planet later on."
- 2026-12-01 01:11Z: the larder is old, so a new building to defend, soldiers spawn as normal; no striking out to win ("If it's just a source though, either a nest or pods or both work"); walls as in the normal game; start like planet 1 with crystals only in the home base; a new generator; squads stay; lose only when the beacon falls, a new soldier at the beacon after a wave if all died.
- 2026-12-01 03:03Z: "Yes make it harder" (on the four starting soldiers holding the beacon through three waves).
- 2026-12-01 04:37Z, after a game (log `logs/2026-12-01T04-18-37Z-endless-*` on `play-logs`): "It started a little challenging but not crazy. Then got super easy. Once I got strong enough to leave my base and attack the slime at the crystals and kill the mass that had built up, each subsequent wave would just stream a small amount of slime at me at a time, they would easily die, then half of them would retreat and starve themseleves ... I am quitting with 50k food ... there should be a way to start the next wave". The log: waves of 13,083, then about 6,000, then 330 to 490 walkers from wave 6. 04:43Z, agreeing to the fixes: "There should also a food bonus equal to how much food I would harvest just waiting because otherwise it will always be beneficial to wait."
- 2026-12-01 15:28Z: "Endless mode should save your run when you quit to resume later."
- 2026-12-01 18:05Z, after a short game: "with an open path to my base, the slime follows it, but when I built walls around everything, the slimes drive to attack my base was way down." 18:10Z card: "Walls cost steps (cheapest way)" (not: a siege at one breach point, straight at the beacon).
- 2026-12-01 18:14Z: "I think waves should work on a timer, but the timer needs to be long enough and the slime needs to be aggressive enough that most slime has attacked and either been killed or killed you by the time the timer is up ... There is no "pre-specified" break between waves. You only get a break if you kill all the slime and it isn't time for the next wave yet. Otherwise, the current system could be gamed by killing most of the slime but keeping just enough alive to not end the wave and then you sit and collect food with just a small amount of slime (that is no threat) left in the map."
- 2026-12-01 19:19Z, of walls costing steps: "this is fine for now, but we will likely want to move this to the main game but let me test it in endless first"; 19:20Z: "Can you just add it to the experiment tab in the main game?" (the row `walls_cost`).
- 2026-12-13 08:34Z, after a game where his squad walked into the slime at once: "I just ran a playtest on endless mode and I tried to lose and couldnt". Replays of that game: the beacon would have fallen at 3:57 (he quit at 3:39), four idle soldiers at 6:05. 2026-12-14 15:17Z card: "Beacon 1000, wave 1 at 0:30" (now 2:55 and 4:33; not: beacon 1000 alone, or no change with the beacon's health logged).
- 2026-12-01 01:12Z: "the slime will need some slight changes to motivate them to get to the building. Otherwise, in a normal game while there are raids the majority of the slime stay back."

## Open

- A **Hold planet** in the run built from this mode (a star-map fork, the beacon charged by the pumps, waves from the beacon's scent through the step's front instead of the 3:30 clock), designed 2026-12-11 for January: [design](../../Reports/hold-finale-design-2026-12-11/README.md). Endless itself stays as it is.
- Across builds the slime comes back fresh, not as it was (`endless.txt`
  keeps no slime); the walls' holes and mines are not kept either.

- Whether the slime's growth (25% of its landing a wave) keeps up with a
  squad that spends a 50,000 food bank; tune from his next game.
- Waves that change kind (one slime per game today).
- Tuning the beacon's health, the clock and the wave sizes in play.
- Pods and mini-boss waves are first numbers (every 3rd and 5th wave);
  tune from play.

## Sources

- [brainstorm and answers](../../Reports/tower-defense-2026-12-01/README.md).
