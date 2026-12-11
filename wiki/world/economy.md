---
title: The squad economy
kind: design
status: open
updated: 2026-12-11
sources:
  - Reports/economy-tab-2026-11-30/README.md
  - Reports/pump-economy-2026-11-15/README.md
  - Reports/sprawler-fire-counter-2026-12-10/README.md
  - Reports/squad-mode-2026-11-14/README.md
code:
  - BuildRules::pump_share
  - Game::income
  - Game::ledger_second
  - Game::pump_draw
  - Game::pump_flows
  - Game::scavenge_pay
  - Game::upgrade
  - Ledger
  - Rules::hand
---

# The squad economy

## Now

Food comes from crystals and goes into one bank; everything is paid out of the
bank at once, and nothing costs food to keep (upkeep removed 2026-11-14, PR
#298). **Pumps are the main income** (2026-11-15, PR #322): one pump a crystal,
it snaps to the crystal's middle, draws 1/150 of the crystal's starting food a
second (at least 5; `Game::pump_draw`, `BuildRules::pump_share`), so a big
crystal pays far more, and two upgrades (400 then 800 food) each draw 1.5x.
A pump never drains its crystal (owner, 2026-11-15 17:14Z: "Pumped crystals
last forever"): it pays for as long as the crystal holds more than 1% of its
charge (`Game::pump_flows`), so only the slime eating the crystal stops it.
Draining by hand is a fifth of the old rate (`Rules::hand`). Guarding a
crystal paid its charge left over 120 s until 2026-12-05, when the owner had
it taken out ("I didn't even know that about the guarding and there is no
indicator"): standing by a crystal still holds it (the fast heal) but pays
nothing; the Experiments row `guard_pay` (`Rules::guard_pays`) turns the pay
back on. The food readout shows income only, never negative. All numbers are first numbers, to be tuned in play.
Detail: [report](../../Reports/pump-economy-2026-11-15/README.md).

The food ledger and its readouts: [below](#the-ledger-and-its-readouts).

## The ledger and its readouts

**The food ledger** (2026-11-30, the owner's economy readout): every bank
change goes through `Game::earn`, `pay`, `spend` or `refund` with its kind
(pumps, draining, guarding, kill box; soldiers, each building family,
upgrades, repairs, healing, shots, tools, eaten by the slime), so the game
keeps the planet's totals by kind, a row a second beside the slime curve,
every one-off spend at its tick, and each building's own food drawn and paid
(`Ledger`). A bank write from outside the rules (scenes, bots, tests) is
booked once a second as "given" or "taken" (`Game::ledger_second`), so the
sums always match the bank. The play log writes each spend and the totals.
The end card's Economy tab and the in-play Food panel read it.

**The end card's Economy tab** (2026-11-30, `ui/economy.rs`, filled by
`draw::end_economy`): a lead sentence, six numbers (food in, spent, left,
food a minute, the share of the planet the bank sat under a soldier's
price and its longest stretch, the bank on average), food in a second by
source with the raids along the floor, the bank with a pin a spend (a
kind's spends within 2.5 s as one; refunds hollow), and three tables: in,
out with what was lost (dead soldiers at the average price, fallen
buildings at their price), and every pump's account (placed, how long it
stood, drew, net, when it paid itself back). The Summary's food tile
counts all food in and opens it. Stills: [report](../../Reports/economy-tab-2026-11-30/README.md).

**Scavenging** (2026-12-11, `Rules::scavenge`, `run::SCAVENGE` 0.1,
`Game::scavenge_pay`): while the bank is under a soldier's price and the
other income over the last 30 s could not buy a soldier a minute, each
walker your soldiers kill pays 0.1 food, never past the price. It is the way
back from the Hard economy trap (pumps lost, bank under 400, no income).
Booked with the kill box under "Kills" (the row read "Kill box" before).
Numbers: [report](../../Reports/sprawler-fire-counter-2026-12-10/README.md).
On the 1070 (Hard steps 5-6, seeds 1-6, 600 s) it showed no signal for the
bot (better 3, worse 5, tied 2): the bot's Hard losses are not about money
alone, and it stays on as a person's safety net.

**The Food panel and the pause page** (2026-11-30, `FoodPanel`,
`draw::food_panel`): a click on the food pill or F4 opens a panel under it
(Esc closes it): food a second over the last 3 closed game seconds by
source (Pumps, Draining, and Guarding, Kills or Leeches paid back while
they pay; until 12-05 the last three were one "Other"), the same number as
the top bar's rate (`Game::income_rate`; until 12-05 the bar read 10 s and
the panel counted the open second too, so they differed), the last two
minutes with the bank's line, the last six spends, what the bank buys, and
"start + in − out = bank". The pause menu's Economy page draws the end
card's tab for the planet so far.

## Owner's word

- 2026-12-05 06:36Z, on "Other" and the top bar's +13/s over the panel's +11/s: "what does other mean in the economy? Also why do the two green numbers not match"; 06:46Z: "I didn't even know that about the guarding and there is no indicator, I wasn't even trying. We should get rid of that for now. They should both be last 3 seconds".
- 2026-11-29 22:53Z: "I want to build both an in-game and then end of planet economy info box table. It should show food intake. How much was from pumping? How much was from harvesting. How much was spent exactly when it was spent on graphs of metrics over time through the match and more." (He picked "Build all three steps" of the plan, 2026-11-30 00:18Z.)

- 2026-11-15 03:07Z: "I'm thinking we might need to move primarily to the pumps instead of harvesting crystals. It's honestly just so easy the beginning of every map."
- 2026-11-15 17:14Z: "when building a pump on a crystal, it shouldn't drain it away. That should be one of the advantages of pumping over harvesting. Pumped crystals last forever"
- 2026-11-14 04:53Z: "There should be no maintenance costs in this game" (upkeep, rations and hunger removed).
- 2026-11-14 04:28Z: "guarding has to be more valuable in the long run".

## Open

- Guarding a big crystal still pays well; if it becomes the easy opening it needs a look (report, *Not done*).
- The run sold *Pump power* in place of the pump unlock until 2026-11-28, when the owner dropped it ("we don't need to upgrade pump power"; [the run](run.md)).

## Sources

- [pump economy](../../Reports/pump-economy-2026-11-15/README.md), [squad mode](../../Reports/squad-mode-2026-11-14/README.md).
