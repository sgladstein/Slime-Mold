# The slime's behaviour: findings and a plan (2026-11-30)

Scott's ask (2026-11-30 18:55Z, after his planet 2 loss): "start a new
enemy/slime behavior thread to review you findings, suggested improvements,
and dig deep into the simulation, slime mold behavior and come up with a
detailed plan that is encompassing not just trying to fix this one issue."
His first question (17:48Z): the slime "seemed to ignore most of the crystals
even when it had free access in an area. why? Did this limits its growth?"

The plan itself is a Claude Doc for him to read and comment on:
[The slime's behaviour: a plan](https://claude.ai/artifact/AGnUESaQGq7BnBQXVidCj4).
This report keeps the measurements and the plan's outline, so they outlive
claude.ai. No game change.

## How it was measured

Scott's planet 2 (`run=1796057728:2h`, Murothith, the Sprawler) on the
software GPU (lavapipe), the squad idle, the round kept going after the
squad fell (`set=wipe_ends=0`): the slime alone on the map.

```
LARDER_BEHAVE=1 larder-world look=DIR run=1796057728:2h mode=squads hand=idle set=wipe_ends=0 at=60,120,180,240,300,420,600
```

`LARDER_BEHAVE` is a local counter in `headless.rs`, not on main; its patch is
[`raw/behave-counter.patch`](raw/behave-counter.patch) (made on `86899a5`). Each game second it prints walkers alive, the birth cap and ceiling,
parents with birth energy (`wstat[15]`), specks (trip length, aim, distance to
aim), births in the last second (walkers younger than 30 steps; jumps also
reset age, so a slight over-count), and walkers at zero energy or with food
news older than `wither_lag`. The `behave crystals` line it also printed read a
cached list and was dropped from the raw files; per-crystal cover comes from
the game's own `ceiling crystals` line.

- [`raw/alone-10min.txt`](raw/alone-10min.txt): 0:01 to 10:00, without the
  specks and risk lines.
- [`raw/alone-150s-specks.txt`](raw/alone-150s-specks.txt): 0:01 to 2:30, with
  them (the second run; the GPU's order makes it a slightly different game).

One seed; a reading, not a census. Never use these runs for timing.

## Findings

1. **Left alone it held 2 of 14 crystals.** It landed at 24.2k on crystals 0,
   1 and 5 (ceiling 72.2k, its 3x roof of 72.6k), lost its home crystal 0 at
   2:29 (ceiling 50.1k) and never retook it. From then to 10:00 it held only
   1 and 5; the other 11 had 0 to 30 walkers on them, though 13 of 14 had been
   touched. 10:00: 46.2k walkers.
2. **Specks are stuck.** About 1,100 to 2,000 at any moment (5% of the
   slime); over 85% more than 100 steps into their trip, median 167 to 207
   fine cells from their aim, 70 to 85% aiming at crystal 10. A speck picks the
   nearest crystal at least `roam_far` (30) away but is steered down the far
   smell, whose sources are every crystal (see 3), so it heads for the nearest
   crystal of all and gives up at `SPECK_TRIP` (600 steps, 20 s).
3. **The far smell's sources are all crystals.** `fresh_crystals` keeps
   crystals at `FAR_FRESH` (99%) of their charge or more; under
   `crystal_keep` (11-21) that is all of them. It is read only by walkers
   under `FAR_HUNGER` (half energy), and at 10:00, 34,000 of 46,000 walkers
   had birth energy banked.
4. **A lost crystal smells like a held one.** The `reached` latch (set when a
   tube touches a crystal, `fed_scent` 0.15) is never cleared. The dead ends of
   11-07 (`deposit_food`) and 11-10 (`fed_scent` as a dial) say held crystals
   must stay faint; the fix is to brighten lost ones (the scent review's idea
   8).
5. **Growth was held by room to bud, not by food.** Births 37 to 80 a second
   against the 129 to 149 the pace (`ceiling_pace` 0.005) allowed. Parents
   with birth energy fell to 585 at 1:30 (food mattered then), then rose to
   4,998 at 2:30, 15,229 at 3:54 and 34,149 at 10:00 while births stayed near
   45 a second: a birth needs a free cell beside the parent, and the pads are
   packed (crystal 5: 655 of 655 cells from 3:00). Deaths about 36 a second to
   1:30 (the squad's kills among them), 4 to 10 after; almost none at zero
   energy. This corrects the planet 2 thread's guess that food was the limit.
6. **The hold flickers.** Crystal 1's cover: 145, 255, 334, 598, 176, 425,
   397 of 1,047 cells at 1:00 to 10:00; crystal 0: 71 to 0 by 5:00.
7. **Three crystals fill the roof**, so today's rules give the slime no growth
   reason to want a fourth.
8. **Walkers do not read the colony's state** (ceiling, hold, starving), and
   the colony's choices are about 20 separate CPU timers in `turn.rs`.

## The plan, in outline

Principles: read a crystal by who holds it, not its charge; one stance for
the colony; reach out when poor, pull in when rich; the memory is on the
ground; losing ground is an event you see; no cliffs; tiers are temperaments;
fun first; Scott's rulings hold (crystals run out only by his drain, size
follows held crystals to 3x, tough slime attacks, Noita-style balance, GPU
only).

- **A. Crystals that never run out:** A1 a steadier hold (fixed cell count,
  15 s smoothing, slower fall; `ceiling.rs`); A2 held / lost / never-touched
  state, lost crystals get their smell back after 20 s; A3 the far smell's
  sources are crystals it does not hold; A4 specks leave from the body's edge,
  aim at a free crystal and land only there; A5 a garrison on thin held
  crystals (re-test of the 11-24 try, only on top of A1).
- **B. One stance:** hungry, settled, starving, threatened, chosen once a
  second; walkers (B2) and timers (B3) read it; B4 room to bud (waits for
  Scott: it sets growth speed).
- **C. The body's memory:** roads between held crystals (with Look's veins),
  lost crystals fade back in, news of a find through the body, searched ground.
- **D. Temperaments:** each tier's dials (crystals wanted, scout reach, hold).
- **E. Readable and logged:** per-crystal state and per-second stance, births,
  deaths, scouts in the play log.

Decisions put to Scott: how many crystals a slime should want (recommended:
each type its own way, the Sprawler every crystal it can reach); the order
(phase A first); later, whether a slime with room and food should grow faster.

## Physarum sources

Patino-Ramirez et al. 2021 (networks by food), Reid et al. 2012 (externalized
memory), Tröger et al. 2024 (self-avoiding runs), Kramar & Alim 2021 (memory
in tube width), Marbach et al. 2023 (delayed vein adaptation), Alim et al. 2013
and 2017 (peristalsis, signal riding the flow), Latty & Beekman 2010, 2011a,
2011b (risk, speed-accuracy, comparative valuation), Nicolis et al. 2011,
Reid et al. 2016 (bandit), Boisseau et al. 2016, Vogel & Dussutour 2016,
Saigusa et al. 2008, Vogel et al. 2015 and 2018, Nakagaki et al. 2000,
Tero et al. 2010. DOIs in the doc's *Sources and records*.
