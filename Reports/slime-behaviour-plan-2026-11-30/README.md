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

## Controls and the first build (2026-11-30, evening)

After the review: planet 2 again (`run=1796057728:2h`, the slime alone,
`set=wipe_ends=0`, software GPU, one seed), with the counter extended
([`raw/behave-counter.patch`](raw/behave-counter.patch), now on `d332cce`:
births' two tests, speck trips by age, each crystal held, lost or never,
the share of the planet's charge held). The walker sort moves walkers
between slots, so a slot is not one walker from second to second and a
speck's trip is read by its age, not followed. Counter lines every 10 s
(the ceiling every second) are in [`raw/controls/`](raw/controls/); the
distances to a speck's aim in all but `feat` and `featshare0` still carry
the scale error of finding 2.

| Run | What changed | Crystals held, 5:00 | Charge held, 5:00 | Walkers, 5:00 | 10:00 |
|---|---|---|---|---|---|
| base | today's game | 2 | 34% | 32.8k | 2, 46.2k (the first run) |
| shuttle0 | the Sprawler's shuttle off (`thread_shuttle=0`) | 5 | 63% | 43.5k | 6, 64%, 57.2k |
| unheld | the far smell's sources: crystals it does not hold | 3 | 36% | 30.7k | |
| farall | that, read by every calm walker at 0.3 or more | 6 | 47% | 37.4k | |
| feat | the build below | 6 | 72% | 39.0k | 11 (13 of 14 at 8:00), 70%, 67.3k |
| featshare0 | the build without *each crystal grows it* | 6 | 72% | 39.0k | |

![Planet 2 alone: today's game at 5:00, the build at 5:00 and at 10:00](before-after.jpg)

*Left: today's game at 5:00 (2 crystals). Middle: the build at 5:00 (6). Right: the build at 10:00 (11 of 14, 67.3k walkers).*

- **The Sprawler's shuttle was the largest single cause.** Its fed walkers
  (half the body by 5:00) read every crystal's scent backwards, so they
  walked off the free crystals too. The engine's note that the threads
  changed nothing held only to 150 s.
- **New sources alone do little**: only walkers half hungry read the far
  smell, and by 5:00 about half the body is fed past that.
- **Specks still time out**: at most 71 to 87% of trips end at the
  600-step limit in every run; in the build, a median 88 to 90 fine cells
  from their aim.
- **Births** ran at 35 to 49% of the pace to 5:00 in every run (a free walker
  place 22 to 37%, a free cell about 4 to 6% of tries). In the build at
  10:00, near its roof, 3.8% of places were free and births fell to 19% of
  the pace.
- **Each crystal grows it** set the landing ceiling at 42.2k (1.74 times
  its landing) against 63.5k; the slime grew under it until after 5:00,
  so `feat` and `featshare0` are the same game to 5:00.

The build (pull request after this report's second one), all on in the run:

- `Rules::ceiling_share` 0.75 on every planet (`run::CEILING_SHARE`,
  `ceiling.rs`): its 3x roof needs three quarters of the planet's charge,
  at least its landing size on the crystals it landed on (Scott's card
  19:54Z).
- `Game::far_sources` (`raids.rs`): the far smell's sources are the
  crystals the ceiling does not hold that keep a quarter of their charge;
  when it holds them all, the squad's pumps and soldiers.
- `engine.wgsl` `sense`, with the ceiling only (so the CPU engine's twin
  test holds): every calm walker reads the far smell at `FAR_CALM` 0.3 or
  its hunger, and the Sprawler's shuttle spares a fed walker within
  `SHUTTLE_FREE` (4) sensor reaches of a free crystal.

## Part two, parked (2026-11-30, night)

Built on #1015 ([`raw/part-two.patch`](raw/part-two.patch), not landed):
a held word a pile the CPU writes each second (`World::set_held`), so a
crystal the slime does not hold lays its full scent (`pile_dim`) and
specks aim only at crystals it does not hold (`roam_pick`); and an
unguarded crystal needs at most 40 covered cells to take, 20 to keep
(`CEILING_UNGUARDED_MOST`). Planet 2 alone, two run seeds, 10 minutes
(logs every 30 s in [`raw/part-two/`](raw/part-two/)):

| Run | Seed 1796057728: charge held 5:00 / 10:00, walkers 10:00 | Seed 1796057729 (22 crystals): 5:00 / 10:00, walkers 10:00 |
|---|---|---|
| main before #1015 | 34% / 2 crystals, 46.2k | 56% / 32%, 45.1k |
| #1015 | 72% / 70%, 67.3k | 57% / 48%, 56.2k |
| part two | 95% / 99%, 66.5k | 64% / 16%, 32.3k |
| part two, no cap | | 63% / 14%, 34.0k |
| part two, no full scent | | 61% / 13%, 26.3k |
| part two, specks as before | | 93% / 14%, 36.7k |

On the second seed every arm with any two of the three pieces fell apart
between 5:00 and 7:00: it lost six or more crystals within about ten
seconds, its ceiling fell under it, upkeep rose to x1.53 and it starved
from about 45,000 walkers to 26,000 to 36,000, never retaking the big
crystals. No one piece is the cause; together they make the held set
flip faster, which sets off the ceiling's fall. Parked rather than tuned,
since Scott's 21:58Z ask to explore a food economy (crystals as springs,
[`../food-flow-exploration-2026-11-30/`](../food-flow-exploration-2026-11-30/README.md))
would replace the ceiling whose fall drives the spiral.

## Part two again, on the keep fix (2026-12-01)

Scott's 05:06Z go to the follow-ups this thread suggested: part two again,
now on top of the keep fix (#1031: a crystal nobody guards stays held down
to 8 covered cells, `Rules::ceiling_keep`). The same three pieces as above,
the 40-cell cap only on taking (keeping is the keep fix's 8 cells), as
[`../food-flow-exploration-2026-11-30/census/part-two-keep.patch`](../food-flow-exploration-2026-11-30/census/part-two-keep.patch).
Planet 2 on the hard pip of batch 7's six maps (run seeds 1796057728 to
33), slime alone 10 minutes, one draw each on the software GPU; extracts
every 30 s in [`raw/part-two-keep/`](raw/part-two-keep/) (`pta` main with
the fix, `ptp` with part two).

| Map | Walkers 10:00, keep / part two | Crystals 5:00 | Crystals 10:00 | Ceiling 10:00 |
|---|---|---|---|---|
| 1 | 66,908 / 45,019 | 6 / 9 | 13 / 7 | 72,217 / 59,452 |
| 2 | 33,714 / 60,357 | 14 / 17 | 6 / 13 | 32,028 / 78,371 |
| 3 | 50,215 / 64,373 | 11 / 15 | 10 / 15 | 50,257 / 73,195 |
| 4 | 60,933 / 61,169 | 8 / 11 | 9 / 8 | 67,982 / 67,982 |
| 5 | 44,127 / 44,341 | 10 / 10 | 7 / 8 | 76,934 / 76,934 |
| 6 | 34,412 / 32,012 | 6 / 9 | 9 / 11 | 63,209 / 92,587 |

- **Part two no longer falls apart.** Map 2 (seed ...29) is where it
  spiralled on 11-30; on the keep fix it ended biggest of the six. Its
  upkeep never rose over x1.00 on any map, while main with the fix sat at
  x1.53 for 236 s on map 2 and 18 s on map 3. It flips its held set more
  (96 to 230 changes in 10 minutes against 52 to 164), but the keep rule
  now holds a crystal through a thin spell, so the flips no longer drop
  the ceiling.
- **Main with the fix still collapsed on map 2.** After 5:00 its slime
  walked off its two big crystals (805 and 1,047 cells) until a handful of
  cells were covered, so even the keep rule let them go (5:30 and 6:10); it packed the small crystals and
  shrank to 33,714 on upkeep x1.53. A lost crystal still smells as faint
  as a held one, so nothing drew it back: finding 1 above, which part two
  is for.
- **More crystals early, size mixed.** Part two held more crystals at
  5:00 on 5 of 5 maps that differed (sign test p 0.06); at 10:00 it was
  bigger on 4 of 6 (p 0.69; two by under 1%) and held more crystals on 4
  of 6. Map 1 went the other way (45,019 against 66,908, 7 crystals
  against 13); today's map 1 alone has given 67,200 and 43,400 in two
  draws (food-flow batch 7), so one draw a map cannot settle it.
- **What it looks like** ([`part-two-keep.jpg`](part-two-keep.jpg), the
  whole map at 5:00 and 10:00, rows: map 2 main, map 2 part two, map 1
  main, map 1 part two): on map 2 main's slime pulls back to its
  south-west corner and leaves its crystals bare, while part two's threads
  reach the big crystals in the north and east; on map 1 it goes the
  other way.
- **Growth, not the ceiling, held several of these slimes back.** On maps
  5 and 6 in both arms, and map 1 under part two, the ceiling at 10:00
  stood 14,000 to 60,000 walkers over the slime: births, not crystals,
  were the limit (the review's slot lottery).

**The census (12-01, Scott's GTX 1070, run by the Engine lane 07:31 to
08:00Z).** Part two against the keep census's `keep8` arm (main with the
keep fix), the same 30 games: each slime type's planet on run seeds
1796057740 to 42 (default pip) and the six maps above, slime alone 10
minutes, one line a game in
[`raw/part-two-keep/census-part2.tsv`](raw/part-two-keep/census-part2.tsv)
(its pair is `../food-flow-exploration-2026-11-30/raw/census-keep.tsv`;
kit [`census/part2.ps1`](../food-flow-exploration-2026-11-30/census/part2.ps1)).

| Slime type (games) | Crystals held at 10:00, summed, keep / part two | Walkers at 10:00, part two / keep |
|---|---|---|
| Drifter (3) | 27 / 30 | 0.98 |
| Sprawler (3) | 8 / 9 | 1.21 on seed 42 (seed 40 dead in both; 41 dead under keep, 1,223 walkers under part two) |
| Trunk (3) | 45 / 44 | 0.91 |
| Swarmer (3) | 46 / 48 | 1.00 |
| Sporer (3) | 76 / 74 | 1.00 |
| Sleeper (3) | 75 / 97 | 0.98 |
| Grudge (3) | 36 / 41 | 1.02 |
| Dozer (3) | 52 / 81 | 1.05 |
| Sprawler, planet 2 hard (6) | 44 / 62 | 1.13 |
| All (30) | 409 / 486 | 1.01 |

- **More crystals, same size.** Part two held more crystals at 10:00 on
  17 games and fewer on 5 (8 ties; sign test p 0.017), and the same at
  5:00 (17 to 5). Walkers at 10:00: bigger on 17, smaller on 12, one tie
  (both dead; p 0.46). Of the four measures only crystals at 5:00 and
  10:00 pass p 0.05, and neither survives a correction for four
  (0.0125).
- **The gain is where crystals were left.** The Sleeper took 22 more and
  the Dozer 29 more over three maps each, the hard planet 2 Sprawler 18
  more over six; the Trunk, Swarmer and Sporer already held about as many
  as their maps let them.
- **Two games 29% smaller:** the Trunk on seed 42 (33,729 at 1:00, 24,606
  at 2:00, then grew to 57,072 against 80,035) and the Grudge on seed 42
  (56,359 at 5:00, 32,845 at 7:30, 41,035 at 10:00 against 57,420). Both
  fell with their ceiling four to nine times over them, so hunger, not the
  ceiling; one draw each.
- **Map 2 (...29) collapsed in both arms this time** (31,291 and 25,721,
  upkeep x1.53), where the cloud draw of part two grew to 60,357: one
  draw cannot say part two fixes that map, only that it no longer causes
  the spiral.
- Sprawler seeds 40 and 41 starve in both arms (seed 41 to 1,223 walkers
  under part two, out under keep, which the tallies count as a win;
  without it crystals 16 to 5, p 0.027, walkers 16 to 12, p 0.57). The
  thread "Make every slime grow when left alone" has them.
- **What the count means.** "Held" is each arm's own ceiling, and part two
  lowers the bar to take a big crystal (40 cells), so the same cover can
  count as held under part two and not under keep; walkers, the measure
  that does not lean on it, show no change. No arm split the cap from the
  scent and specks (the independent review, 12-01).

Landed on by default 12-01 (the review's verdict: land with fixes): a
software-GPU test of the scent and specks
(`a_crystal_the_slime_does_not_hold_smells_full_and_draws_its_specks`:
scent over the dish 6.4 times higher with no crystal held than with all
held, no speck for a held crystal), the 40-cell take kept to 20 to keep
when `ceiling_keep` is 0, and a guarded case in the ceiling test (#1040).

**The two small games, re-drawn (12-01).** A still (`at=`) parts a run
from the step it is taken, so re-draws with their first still at 200, 240
or 360 s share their first 3:20 and are one draw. Split early instead:

| Game (seed 1796057742) | Where | First still | Without part two | Part two |
|---|---|---|---|---|
| Trunk (depth 3), 6:00 | cloud, main 7143878a7 | 6:00 / 0:45 / 1:40 | 40,128 / 43,290 / 50,286 | 50,854 / 43,024 / 49,475 |
| Grudge (depth 10), 6:00 | cloud, main 7143878a7 | 6:00 / 0:45 / 1:40 | 52,857 / 49,268 / 47,401 | 44,457 / 47,447 / 43,320 |
| Trunk, 10:00 | 1070, the census builds | 3:20, 4:00, 6:00 (one draw) | 81,047 / 80,450 / 78,863 | 56,682 / 58,463 / 58,255 |
| Grudge, 10:00 | 1070, the census builds | 3:20, 4:00, 6:00 (one draw) | 56,534 / 54,924 / 56,991 | 44,516 / 41,340 / 42,958 |
| Grudge, 10:00 | 1070, the census builds | 0:30 / 1:00 / 1:30 / 2:00 / 2:30 / 3:00 | 56,497 / 59,883 / 57,336 / 59,906 / 60,280 / 55,116 | 28,409 / 20,587 / 22,905 / 24,065 / 25,755 / 25,170 |

- **The Trunk's loss was the draw.** Split early on the software GPU,
  part two came out +27%, -1% and -2% at 6:00, holding as many crystals or
  more in all three.
- **The Grudge's map booms and starves.** In a boom its specks drop to
  almost none, its walkers leave their crystals (one to four held at 5:00)
  and it grows at the pace to 51,000-65,000 by 5:30, then starves (3,600 to
  5,600 walkers at zero energy at 6:00) and falls to 20,000-36,000. On the
  software GPU the arm without part two boomed in 3 of 3 draws and part two
  in 1 of 3; on the 1070's census builds part two boomed in 9 of 9 and the
  other in none, so at 10:00 part two's Grudge was 20,587-28,409 against
  55,116-60,280. Which arm booms follows the build and the GPU, so it is
  part two's to answer for on Scott's machine.
- **Which piece**: split by piece on the software GPU (env switches,
  [`raw/part-two-split/split.patch`](raw/part-two-split/split.patch), with
  a born, starved and withered count; runs and how they were made in
  [`raw/part-two-split/`](raw/part-two-split/README.md)): the 40-cell take never fired on
  either map (its arm matched the full arm to the walker); on the Trunk the
  specks piece moved it (with it 49,365 and 50,854, without 39,250 and
  40,128); on the Grudge the scent piece decided the boom (without it
  48,872 at 6:00 after a boom, with it 42,022 and 44,457 steady). By 6:00
  the steady arm had born 32,526 against the boom's 41,915, and both had
  lost about 95,000.
- Not chased further: the same day Scott put food-driven size in the game
  (`spring_auto`, carry of two birth energies), which replaces the
  unbounded bank a boom spends. The Grudge's map is re-checked on that
  build ([springs](../self-adjusting-springs-2026-12-01/README.md)).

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
