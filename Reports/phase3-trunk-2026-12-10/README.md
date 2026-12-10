# The Trunk's amber springs together: roadmap phase 3, second slime (2026-12-10)

Thread "Find what makes slime fights fun". This is the slime-fight roadmap's
phase 3 (a front per slime, built from each slime's own fields), done for
the Trunk on planet 3 after the Sprawler
([phase3-sprawler](../phase3-sprawler-2026-12-10/README.md)). The lab is
draft #1269 (never merged), and the port is #1271, held for the owner's
pick. Roadmap doc:
[Slime fights: a new roadmap](https://claude.ai/artifact/SHcFpGXvM7UDmRzGB7ETLQ),
section "Phase 3, the Trunk (12-10)".

## Planet 3 today

Ground that gets shot sets in amber (`setting`: scar plus crust). Since
12-01 each set walker springs out as a striker 8 s after it set
(`set_spring`). That is a clock per walker, and the owner's 12-04 ruling
asks for behaviours from fields and local rules, with no clocks. The rings
round held crystals sortie at a soldier within 30 cells (`fort_sortie`).
Raids run on the timer. With the run bot on GitHub (8 maps, 5 min, arm
`now`), the bot lost 5 maps and 107 soldiers, most bitten by strikers. That
is a steady drizzle, not waves.

## Design (lab keys)

1. `amber`: each shot that a set walker's armour takes lays this much into
   its cell's muster. It's counted in `strike` as gdep4 bits 24-29, and
   fire's blows lay none.
2. `amber_self`: a cell holding set walkers (the last tick's set count)
   lays the front's lay times this, so amber that is left alone still fills
   over the front's tau.
3. A set walker springs (today's striker, `spring`) when its cell passes
   `muster_q`, or when the call reaches it and its cell holds `amber_q2`.
   The call runs only through cells holding set walkers, so a charged patch
   springs at once. Ring walkers keep their sortie.
4. The fed mark is off with the amber, and `muster_haste` 0, so nothing
   else musters or marches. Strikers count as the front's lunge, so a
   spring is a front line in the play log.
5. `amber_fire`: fire on a cell burns its charge to 0 (lab only).

## Pilots (planet 3, seed 1, cloud GPU, 150 s)

- Today: lost at 2:16, 8 fell (fruit, raids). With no raid timer it was
  lost at 1:52 (hunted).
- Charge from shots alone (`amber` 0.15 or 0.4, tau 30): 4,000-5,900 amber
  stood frozen, springs were only 150-260, 0-1 fell, and the squad grew to
  17-24. That is the frozen slime the owner rejected on 11-20 and 12-01.
- With amber's own fill (`amber_self` 1): springs of 1,400-2,900 in 2-3
  bursts. Tau 15 lost 5 soldiers, tau 25 lost 1, calls needing 0.6 lost 2,
  and tau 10 was wiped by about 2:00.

## Batch 1 (run 48473274843; prediction committed first)

Planet 3, seeds 1-6, 1796057728 and 1796057729, 300 s. A "spring" is a
second in which the strikers alive rose by 100 or more. Springs less than
30 s apart are merged into one episode.

| Arm | Soldiers fell | Maps lost | Maps with a front death | Maps with 2+ springs |
|---|---|---|---|---|
| now (8 s hold, raids) | 107 | 5 | none | none |
| noraid (front on, nothing musters) | 89 | 5 | none | none |
| amber15 (tau 15, amber 0.4, q2 0.3) | 69 | 3 | 6 | 8 |
| amber15q6 (q2 0.6) | 37 | 1 | 6 | 8 |
| amber25 (tau 25) | 56 | 3 | 5 | 7 |

Under amber15 there were 2-5 springs a map, and the biggest on each map was
2,045-3,707. The exception was seed 3, where 12,050 sprang at 0:15 and the
bot won with no soldier lost. The first spring came 0:15-0:29 in, soon
after the first shots on amber. At most 3,574-12,263 walkers stood in amber
at once. amber15 and amber25 meet the land line (lost at most now's, fell
0.5-1.25x now, front deaths on 3+ maps, 2+ springs on 5+ maps).
Removing the raid timer alone changes little (noraid). Planet 3 gets easier
for the bot.

![Planet 3, map 1, amber15, 0:59, 1:01, 1:02 and 1:04](p3-map1-amber15-0m59-1m04.jpg)

*Planet 3, map 1, amber15 on the cloud GPU (it does not replay GitHub's
games exactly). The dark amber patch beside the purple mini-boss springs at
1:01, turning to yellow specks, and streams down the corridor at the squad
on its crystal on the left.*

## A bug the port's test found, and batch 2 (run 48487903002)

The port's software-GPU test, `the_amber_springs_by_its_charge`, uses a
race world that sets a walker or two at a time. There, a cell a shot cut in
the same step kept its muster but lost the blow's charge, because the field
pass's `gone` branch copies the muster as it was. The fix,
`amber_charge`, adds the charge in both branches. On planet 3 the fix
played batch 1's games exactly (amber15f: 69 fell, 3 lost; amber25f: 56,
3). Fire burning the charge (amber15fire) lost 53 soldiers and 2 maps,
just under the land line's floor of 53.5.

## Verdict

The amber springs together, 2-5 times a game, instead of each walker after
8 s, and the raid timer goes. The port (#1271, amber15) is held for the
owner's pick on the card in the thread. Planet 3 is easier for the bot
under it (3 maps lost instead of 5, 0.64x the soldiers), and its bite is a
tuning question for after play.

Games: `batch1-games.txt`, `batch2-games.txt` (per map: fell_end, deaths by
the largest bite source, `_anyfront` = deaths with any spring bite, spring
episodes as (second, walkers), most amber held, result). Lab code:
`lab-phase3-trunk.diff`. Reader: `research/fun/arms_phase3_trunk.py ARMS
LOG...` on the Arms job logs (`PLOG`, `PBURST`, `PHOLD` lines). Predictions:
`research/slime-model/predictions.md`, 2026-12-10 04:36Z and 06:30Z.
