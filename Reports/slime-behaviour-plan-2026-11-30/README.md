# The slime's behaviour: findings and a plan (2026-11-30)

Scott's ask (2026-11-30 18:55Z, after his planet 2 loss): "start a new
enemy/slime behavior thread to review you findings, suggested improvements,
and dig deep into the simulation, slime mold behavior and come up with a
detailed plan that is encompassing not just trying to fix this one issue."
His first question (17:48Z): the slime "seemed to ignore most of the crystals
even when it had free access in an area. why? Did this limits its growth?"

The plan itself is a Claude Doc for him to read and comment on:
[The slime's behaviour: a plan](https://claude.ai/artifact/AGnUESaQGq7BnBQXVidCj4).
A markdown copy as of 2026-11-30 19:40Z, with Scott's answers folded in, is
[`plan.md`](plan.md).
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

Corrected after the [independent review](review.md) (2026-11-30, about
20:00Z), which checked them against the code and the raw logs; its points
were checked again before these were changed.

1. **Left alone it held 2 of 14 crystals.** It landed at 24.2k on crystals 0,
   1, 9 and 10 (ceiling 63.5k), took 5 at 0:22 (ceiling 72.2k, its 3x roof),
   lost its home crystal 0 at 2:29 (ceiling 50.1k) and never retook it (34 to
   55 cells covered, 97 needed: the unguarded share, 0.5% of 29k walkers, is
   larger than that and does not help). It held 10 again from 3:15 to 3:41;
   from 3:42 to 10:00 only 1 and 5. 11 of 14 crystals were touched at 0:01.
   10:00: 46.2k walkers. **It was under its ceiling every second** (closest
   at 10:00: 46,219 against 50,118), so losing crystals did not cut a birth
   in these 10 minutes; it would have from about 11 minutes.
2. **Specks are stuck.** 1,100 to 2,000 at once in the 150-second run, up to
   3,564 in the 10-minute run; over 85% more than 100 steps into their trip,
   70 to 85% aiming at crystal 10 (a snapshot of specks in flight
   over-counts long trips). The counter's distance to the aim divided the
   crystal's place by the scale (crystals and walkers are both in fine
   cells), so the medians first quoted here (130 to 207) are wrong and
   dropped; the trip lengths read the grade bits too (`0xFFFF` for
   `RIPE_BITS` `0xFFF`), and read again with the right mask about 80% of
   specks are past 100 steps, as before. A speck picks the
   nearest crystal at least `roam_far` (30) away but is steered down the far
   smell, whose sources are every crystal (see 3), and gives up at
   `SPECK_TRIP` (600 steps, 20 s). And **the tether holds it to the body**:
   its aim makes it `scared` in `panic_to`, so `tether` 2 (11-18) lets it step
   only into a cell touching two other walkers (`engine.wgsl` ~2098).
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
5. **Growth was held by births, not by food or the ceiling.** Births (median
   37 to 85 a second in 30-second blocks, 15 to 134 in any one second, to
   2:30) against the 121 to 145 the pace (`ceiling_pace` 0.005) allowed.
   Parents with birth energy fell to 585 at 1:30 (food mattered then), then
   rose to 4,998 at 2:30, 15,229 at 3:54 and 34,149 at 10:00, while the slime
   grew about 39 walkers a second net from 2:30 to 10:00 (births and deaths
   were not counted after 2:30). A birth must pass two tests: a free cell
   beside the parent (the pads are packed: crystal 5, 655 of 655 cells from
   3:00) and a free place in the walker list: the child's place is the
   parent's XOR a random mask over 131,072 places (`child_of`; the mask is the
   next power of two) for 72,217, so about (72,217 - alive) / 131,072 are
   free: 37% at landing, 20% at 46k, 5% near the roof. Deaths about 36 a
   second to 1:30 (the squad lived to about 1:30), 4 to 10 to 2:30. This
   corrects the planet 2 thread's guess that food was the limit.
6. **The cover swings.** Crystal 1's cover: 145, 255, 334, 598, 176, 425, 397
   of 1,047 cells at 1:00 to 10:00, though it stayed held throughout; the
   held set changed 8 times, the last at 3:42. Crystal 0: 830 to 71 while the
   squad lived, 0 by 5:00; the squad, the hunt or the Sprawler's shuttle may
   explain its loss better than the hold rule.
7. **Three crystals fill the roof** (1.37M of charge x 0.0575 = 78.7k, clamped
   to 72,217), so the rules gave the slime no growth reason to want a fourth.
   Scott's card 19:54Z changes this: each crystal grows it.
8. **Walkers do not read the colony's state** (ceiling, hold, starving), and
   the colony's choices are about 20 separate CPU timers in `turn.rs`.
9. **Most of the Sprawler is turned away from crystals.** A Sprawler walker at
   0.9 of birth energy or more reads crystal smell x -3 (`thread_shuttle`,
   `thread_fed`): 42% of the body at 0:30, 79% at 10:00 (36,340 of 46,219),
   since births are throttled and energy piles up.

## The plan, in outline

The full plan is the doc and its copy [`plan.md`](plan.md); its section
*After the review* holds the order now:

1. Counters: births failing at each test, how each speck trip ends, the fed
   share, each crystal held, lost or never touched.
2. Three control runs (shuttle off; far smell to crystals it does not hold;
   births at the pace), slime alone on planet 2, 2 seeds each.
3. Build: each crystal grows it (the 3x roof needs about three quarters of the
   planet's charge); the far smell leads every calm walker to crystals it does
   not hold, then to the squad's pumps and soldiers when it holds them all
   (never idle); crystals it does not hold smell full; an unguarded crystal
   needs at most about 40 covered cells; the Sprawler's shuttle stops pushing
   away from crystals it does not hold, if the control shows it matters.
4. Births: numbers to Scott before any change (faster growth trades against
   "cuts stick").
5. Specks keep the tether; measured again after step 3.
6. The colony's state as a few sliding numbers (not four words) that walkers
   and timers read; then memory (C), each type's temperament (D, every type
   ending on every crystal), the log (E).

Scott's answers: 19:35Z (never idle; on a loss, by type and situation; every
slime in time takes every crystal at full size) and his 19:54Z card (each
crystal grows it). Still to ask him: births (growth speed), with numbers.

## Physarum sources

Patino-Ramirez et al. 2021 (networks by food), Reid et al. 2012 (externalized
memory), Tröger et al. 2024 (self-avoiding runs), Kramar & Alim 2021 (memory
in tube width), Marbach et al. 2023 (delayed vein adaptation), Alim et al. 2013
and 2017 (peristalsis, signal riding the flow), Latty & Beekman 2010, 2011a,
2011b (risk, speed-accuracy, comparative valuation), Nicolis et al. 2011,
Reid et al. 2016 (bandit), Boisseau et al. 2016, Vogel & Dussutour 2016,
Saigusa et al. 2008, Vogel et al. 2015 and 2018, Nakagaki et al. 2000,
Tero et al. 2010. DOIs in the doc's *Sources and records*.
