---
title: Scent and trail fields
kind: mechanism
status: open
updated: 2026-12-04
sources:
  - Reports/lab-hunt-2026-11-26/README.md
  - Reports/lab-walker-sort-2026-11-24/README.md
  - Reports/prey-charge-2026-11-29/README.md
  - Reports/scent-review-2026-11-28/README.md
  - Reports/slime-behaviour-plan-2026-11-30/README.md
  - Reports/smell-experiment-2026-11-28/README.md
  - Reports/smell-return-2026-12-04/README.md
code:
  - BigParams::clay_keep
  - BigParams::fed_scent
  - BigParams::food_deposit
  - BigParams::scent_keep
  - BigParams::scent_offset
  - HUNT_PULL
  - LURE_PULL
  - Rules::far_quiet
  - Rules::far_ramp
  - Settings::prey_charge
  - Settings::prey_life
  - Settings::prey_news
  - far_gain
---

# Scent and trail fields

## Now

The slime steers by GPU fields that blur over 3x3 cells and fade by a keep
each engine step (trail 0.8 to 0.95 by tier, food smell `scent_keep`
0.97, alarm 0.98 on alarm tiers), plus CPU walking-distance maps (far
smell, lure, hunt, wave, raid, units) that walkers lean down. The food
smell's half-life is 0.76 s and it spreads 3.3 fine cells, but walkers
read it 36 cells ahead and still follow it at 1e-12, because they compare
readings rather than measure them. The squad is the loudest smell (a peak
of 4,136 on planet 2 at 1:00 against 85 to 96 at a touched crystal), and
only the trail and the lure rings are on screen. One bug: on clay
(`clay_keep` 1.05) a trail keep at or above 0.952 grows without limit
([review](../../Reports/scent-review-2026-11-28/README.md), *Findings*).

The far smell is already in the food smell's exponent: −ln(smell) ranks
blocks like the CPU far smell's walking distance (Spearman 0.87 to 0.93
on planet 1). The trail and scent passes are 37% of the GPU step on planet
8 on the 1070 ([walker sort](../../Reports/lab-walker-sort-2026-11-24/README.md),
*Results*). The hunt's map is a disc round the squad, and shortest paths
bring the body in on one front ([hunt](../../Reports/lab-hunt-2026-11-26/README.md)).
Since 11-30 calm walkers lean down the far smell to free crystals
([plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md)), ramped (12-04).

The Experiments switch `prey` (off by default) adds a trail the squad
lays and the view draws, news of it through connected slime, and since
11-29 a charge: slime that smells it bolts for the nearest soldier at 2x
its pace and half the slime that heard rallies at 1.5x. The lean alone
changed no game; with the charge the planet 2 bots fell sooner on 10 of
10 pairs ([smell experiment](../../Reports/smell-experiment-2026-11-28/README.md),
[prey charge](../../Reports/prey-charge-2026-11-29/README.md)). Its looks: [prey trail looks](../../Reports/prey-trail-looks-2026-11-29/README.md).

## The far smell's ramp

The far smell's lean is the same at any range and is a gate, not a speed
(a walker turns to its highest sensor, so once the lean beats the other
fields there it walks at full pace), while a crystal's own scent reaches
out only with the log of its strength
(3.3 fine cells a factor e), so the far smell is what calls a remnant back
to a crystal the squad cleared; a big body refills one at its edge
whatever the smell. Since 12-04 a crystal the slime loses is silent in the
far smell for 20 s from the second it is let go, soldiers there or not,
then comes back to full over 40 s (`Rules::far_quiet`, `far_ramp`, `far_gain`; the
GPU reads each block's crystal from the field's top byte), and specks skip
it while it is silent: with the clock held through a 30 s clearing, a 5%
remnant's first 30 cells came back 35 s after it, against 5 s before, and
40 s predicted
([smell return](../../Reports/smell-return-2026-12-04/README.md)).

## Owner's word

- 2026-11-28 07:19Z: "I want a thread to deeply examine the
  physics/behavior/simulation of our scents and trails. Are they ideally
  designed? How could they be better utilized or improved in the game. Feel
  free to think outside the box."
- 2026-11-28 08:31Z: "I think it could be fun if 'the slime know only
  what it can smell' but it will break a lot of the behaviors that we have
  and might end up less fun. Lets test it out though."
- 2026-11-28 15:57Z: "What if information can transfer so if one Walker
  can smell you that information goes to all connected slime".
- 2026-11-28 18:28Z, card: "As an Experiments switch" (the trail and the
  news, `try=prey`).
- 2026-11-29 07:14Z: "I didn't really feel like it made a huge difference
  when some slime smelled me. so if it doesn't signficantly impact the
  slime behavior then it is pointless." 07:45Z, card: "It charges you".
- 2026-12-04 16:32Z: "The slime move to quickly between crystals now ...
  when I clear a crystal move on they are immediately back." 17:22Z: "I
  just want the smell decreased or it needs to ramp back up instead of
  turning on right away." 18:06Z, card: "Quiet 20 s, then ramp over 40 s".
  18:57Z: "I don't want the slime to not attack my soliders if they are
  near a crystal". 19:06Z: "the 20 seconds starts right away, not after my
  soldiers leave".

## Tried and rejected

- A stronger soldier smell to help the slime catch kiting squads: did
  nothing ([`dead-ends.md`](../../Reports/dead-ends.md), *Existing keys as
  a chase*, 11-26; the smell fades in under a second).
- The slime knowing only what it smells (`know.rs`): neutral in 192
  games, since it smells the squad 70-90% of the time anyway; the prey
  trail or the body's news in place of the hunt's map: far too short a
  reach, played as no hunt ([`dead-ends.md`](../../Reports/dead-ends.md),
  11-28).

## Open

- Ten ranked ideas in the [review](../../Reports/scent-review-2026-11-28/README.md),
  *Ideas, ranked*: cap clay's keep; fold-then-blur for speed; flanking
  paths (recommended first prototype); drawing what the slime follows;
  smell channels and palates; a free far smell from log smell; smell on
  the wind; lost crystals that call the slime back; walking-distance maps
  on the GPU; ideas from the model. Which to prototype first is Scott's.
- The behaviour plan, after its review (11-30): built, the far smell's
  sources are the crystals the slime does not hold (a quarter of their
  charge left), then the squad's pumps and soldiers, every calm walker
  reads it at 0.3 or its hunger, and the Sprawler's fed walkers no longer
  back off a free crystal; a lost crystal still smells as faint as a held
  one. Its second part (crystals it does not hold smell full from a held
  word the CPU writes each second, specks aim only at those, an unguarded
  crystal taken with 40 covered cells) was built and parked 11-30: on a
  second seed it lost six crystals in ten seconds between 5:00 and 7:00 and
  starved to 26-36k (*Part two, parked*). Rebuilt on the keep fix it
  landed on 12-01 (*Part two again*): the pile's word 10 (`Pile::_d`,
  `World::set_held` each second, 2 held, 1 not, 0 never told and the
  latch rules) makes an unheld crystal lay its full scent (`pile_dim`)
  and specks skip held ones (`roam_pick`). On the 1070, 30 paired games
  against main, slime alone 10 minutes: more crystals held at 10:00 on 17
  of 22 that differed (p 0.017, by each arm's own count, with the 40-cell
  take in it), the same size (17 bigger, 12 smaller), two games 29%
  smaller (Trunk and Grudge on seed 1796057742). Split early (a still
  parts a run, so later stills share its start) the Trunk's was the draw
  (+27%, -1%, -2% at 6:00); the Grudge's map booms then starves in either
  arm by build and GPU, part two's on the census builds (9 of 9, 20-28k
  at 10:00 against 55-60k); the 40-cell take never fired, the specks
  moved the Trunk and the scent decides the boom. Its
  review
  found the Sprawler's fed walkers, 79% of the body by 10:00, read the
  crystals' scent backwards (`thread_shuttle`), and specks are held to the
  body by the tether
  ([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md),
  [review](../../Reports/slime-behaviour-plan-2026-11-30/review.md)).

## Sources

- [scent-review-2026-11-28](../../Reports/scent-review-2026-11-28/README.md), *The fields*, *Findings*, *Ideas, ranked*.
- [smell-experiment-2026-11-28](../../Reports/smell-experiment-2026-11-28/README.md), stage 0, stage 1, *In the game*.
- [prey-charge-2026-11-29](../../Reports/prey-charge-2026-11-29/README.md), *Why the trail did little*, *Games*.
- [slime-behaviour-plan-2026-11-30](../../Reports/slime-behaviour-plan-2026-11-30/README.md), *Findings*.
- [lab-hunt-2026-11-26](../../Reports/lab-hunt-2026-11-26/README.md).
- [lab-walker-sort-2026-11-24](../../Reports/lab-walker-sort-2026-11-24/README.md), *Results*.
- Page archive: [`Reports/scent-review-2026-11-28/`](../../Reports/scent-review-2026-11-28/index.html).
