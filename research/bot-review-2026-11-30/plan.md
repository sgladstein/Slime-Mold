# The bot plan under review (as of 2026-11-30)

Game: Plasmodia, a roguelike run in squad mode. The player lands on a planet with soldiers and a bank of food,
fights a GPU-simulated slime mould, builds pumps on crystals for income (or drains crystals by hand with the
squad), builds walls, turrets (several bodies: plain turret, mortar, sprayer, hunter), lures, mines, grenades,
buys soldiers, picks gun cards and loadouts, uses devices, and between planets spends in a shop and picks a
route on a star map. A "twelve-step curve" of planets with pips (difficulty Safe/Fair/Hard) and slime kinds
(Swarmer, Sporer, Sleeper, Grudge, Dozer...).

## The bot today
- `src/bin/larder-world/strat.rs` (~2000 lines): a hand-written to-do list driven by 58 dials (Plan::DIALS):
  pumps, guard, turrets, walls, lure, hold, go, more, take, shop, cards, aim, kite, split, mop, starve, siege,
  drops, mortars/sprayers/hunters, wallin, counter, think... Placement of defences is a fixed template
  (`defences()`): turrets in an arc off each pump facing the slime's middle, a wall arc further out,
  mortars behind, sprayers in front, hunters at the sides. It does not read terrain or approach paths.
- `src/bin/larder-world/strat/think.rs`: the "commander" (think=1). Every 5 game-seconds it reads slime size,
  growth, kills, losses, army, kill rate, safe pump sites, pumps, pressure on pumps, slime near home, income,
  bank, and picks one of six postures (Expand, Fortify, Harvest, Attack, FallBack, MopUp), held at least 20 s.
  The posture rewrites dials. Rules are hand thresholds.
- Danger net (think=2): small numpy-trained MLP (14 scalars + 7x7 slime grid round the squad) that predicts
  "is this planet won from here"; used only to end an Attack when its win chance falls 0.1 in 30 s.
  `research/danger-net/train.py`. Trained on ~350 league games (bot vs itself), gated on held-out seed log loss.
  think2 vs think: 54 vs 50 wins in 88 pairs (p 0.34, not significant).
- League: `src/bin/larder-world/league.rs`, `league=STEP:SEED:SECS:PIP plan=...`. Starts the bot at a planet
  with kit simulated from earlier planets. Runs on the owner's PC (~35 games/hour) or GitHub CI.
- Owner play logs: 83 rounds on the `play-logs` branch (totals per second + his commands; no slime picture).

## Road map (in the doc)
1. Commander v1 (done, rules). 2. Decision log (done). 3. Saved moments: save mid-planet, replay alternatives
   offline. 4. Learn the judgments: danger net replaces hand thresholds. 5. Learn from Scott: fixed-clock
   logging in his play, then an aim-and-step net cloned from him, then bot vs Scott on the same planet.
   Also floated: handicap ladder, plan picker by slime kind, Claude as offline planner, live look-ahead.

## What I told the owner today (11-30)
- The final version's nets judge ~6 things: posture, which crystal to pump/drain, spending, where to
  stand/aim, when to step back, maybe shop picks. Added one at a time, each judged on its own paired run.
- Owner pointed out posture and spending are the same decision, and that "where to build walls/turrets, how
  to shape walls" was missing entirely. My answer: rules propose map-read candidate spots, a per-building
  "spot net" ranks them (trained on each building's life), rules build. He called that missing piece an
  obvious, huge flaw and asked for this review to find similar holes.
