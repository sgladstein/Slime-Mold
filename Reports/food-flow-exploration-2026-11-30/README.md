# Could the slime's size come from food? (2026-11-30)

Scott, 2026-11-30 21:31Z: "How much of this is based on simulation and how
much is hard coded ... It would be interesting if everything could be
determined by the simulation: Crystals provide slime with x amount of food per
second. Food is needed to keep walkers alive, grow new walkers, etc. ... I
would really be interested in exploring this."

The Enemy lane's design exploration: research and arithmetic, nothing built.
A *walker* is one particle of slime; *upkeep* is the food a walker burns each
second just to live.

> **2026-12-01, after the game test.** These rules were then put into the
> game's GPU engine ([gpu-prototype.md](gpu-prototype.md)) and the work was
> reviewed ([review.md](review.md)). The toy's sizes did not carry over:
> springs alone grew much faster than today in the game, the birth cycle as
> built held births below the death rate, and without a bank the Sprawler
> lost its threads (its shuttle needs fed walkers). The recommendation in
> section 7 is replaced by the one in gpu-prototype.md; the numbers below
> are left as they were.
> Batch 7 (12-01 evening, six paired maps) then withdrew the far-crystal
> finding: left alone, springs with today's pace held as much ground as today.
> Scott then picked the same check on every slime type (card, 02:54Z); its
> kit for his PC is in [census/](census/README.md). It answered no: on every
> type but the Sprawler and the Sleeper, springs left the slime a quarter to
> half today's size at 10:00 (smaller on 29 of 31 paired maps, p 5e-7): deeper
> planets land more walkers on the same crystal charge, so a fixed rate
> starves them. A rate set at landing from today's density is the lab's next
> test ([gpu-prototype.md](gpu-prototype.md#batch-8-every-slime-type)). The doc for Scott:
> [Could the slime's size come from food?](https://claude.ai/artifact/XkXch3q1DsQggJeMS5P4pq).
>
> Also here: the brief the research agents worked from ([brief.md](brief.md)),
> ten designs ([designs.md](designs.md)), the biology notes
> ([biology.md](biology.md)), the toy model ([toy/toy.py](toy/toy.py),
> [toy/run.py](toy/run.py), [toy/curves.py](toy/curves.py)), the prototype
> patch ([springs-prototype.patch](springs-prototype.patch)) and the stills
> ([5 minutes](stills/five-minutes.jpg), [10 minutes](stills/ten-minutes.jpg)).

## The short answer

- **Most of it is already simulation.** Walkers eat, pay upkeep, share food
  with neighbours, starve at zero and bud at full energy. Counted on top: the
  size limit (the *ceiling*), the 3x roof, the birth pace, and extra upkeep
  over the ceiling.
- **The missing piece is the crystal.** Today a crystal is an all-you-can-eat
  buffet: every walker on it eats 0.15 a second, however many there are, so
  food never runs short and the ceiling had to be counted. Make each crystal a
  *spring* that gives a fixed amount a second, shared among whoever drinks,
  and the size limit falls out of the arithmetic.
- **Today's sizes are easy to match** exactly (planet 2: 42,200 walkers at
  landing, 3x at three quarters of the charge).
- **Today's regrowth is the hard part.** With food alone, a cut slime grows
  back fastest when it is smallest, as long as it still drinks its crystals.
  Your speed limit fixes that in the toy: each walker may bud at most once
  every 139 seconds, and its energy stops at birth energy. That matches
  today's start, cuts and lost crystals with no colony count (section 4,
  *Scott's speed limit*).
- **Recommendation:** one cheap experiment on a lab branch, two or three days:
  springs plus that birth cycle and cap.

## 1. Simulated or counted, today

| Limit | Kind | Number | Where |
|---|---|---|---|
| Eating | Simulation, unlimited | each walker on a crystal cell takes 0.005 a fine step (30 a second): **0.15 a second**; with `crystal_keep` the crystal loses nothing | `engine.wgsl:3348-3383`, `world.rs:756-757`, `run.rs:578` |
| Upkeep | Simulation | **0.006 a second** (0.0002 a step); 3x on barren ground | `shapes.rs:11`, `engine.wgsl:2350-2356` |
| Sharing | Simulation | `energy_flow` 0.05 evens energy between neighbouring cells | `engine.wgsl:2389-2423` |
| Birth | Simulation | at **1.0** a walker buds; each gets (energy - 0.2) / 2 | `engine.wgsl:2530, 2589-2595`, `big.rs:1606-1607` |
| Starving, withering | Simulation | at zero, death chance 0.01 a step; no food news for 5 s, the same | `engine.wgsl:2326-2375` |
| Room | Simulation (space) | a free cell beside the parent and a free walker place | `engine.wgsl:2502-2575` |
| Slots | Counted (memory) | 75,000 x planet factor: **3x the landing** | `shapes.rs:109-117`, `args.rs:30-39` |
| Landing size | Counted (planet design) | 25,000 x depth x area x size roll x tier | `run.rs:2236-2241` |
| Held test | Counted | 10% of cells covered to take, 5% to keep; unguarded at most 40 cells | `ceiling.rs:84-138` |
| Ceiling | Counted | charge held x a density; the roof needs 75% of the planet's charge | `ceiling.rs:252-288`, `run.rs:403` |
| Roof | Counted | **3x** the landing | `rules.rs:1489` |
| No births over it | Counted | engine birth cap | `engine.wgsl:2542-2545` |
| Pace | Counted | births at most **0.5% of the slime a second**, by lottery | `ceiling.rs:296`, `engine.wgsl:2546-2558` |
| Upkeep over it | Counted | up to **x3** at 20% over; the ceiling falls 5% a second at most | `ceiling.rs:148-152, 285-309` |

**Where 3x comes from:** your card of 11-29, "Both: cuts stick, max to 3x",
set twice: the roof (`ceiling_roof` 3) and the slots (75,000 for a 25,000
landing). Before it the most was 2x, which was just the slots. **The landing
size** is a planet-design formula; it has nothing to do with crystals.

## 2. Why the counted rules were added

- **11-21:** you ruled crystals never run out from eating or pumping. Then one
  covered big crystal paid about 25,600 walkers' upkeep
  (`Reports/slime-regrowth-2026-11-21/`), food never ran short, and the slime
  filled its slots on any crystal. The ceiling was added that day.
- **#659** counted covered crystal cells and starved planet 3: how many
  walkers stand on a crystal is the slime's shape, not its food.
- **Upkeep raised everywhere** cut the slime 29% by 1:00: at landing most of
  it is off its crystal on start energy.
- **11-29:** at its ceiling every walker banked energy, so a quarter cut came
  back in 2-35 s. The pace was added; an energy cap was rejected (the fed
  swell draws energy), and a flat bud chance starved every slime at landing.
- **11-12 dead end:** holding size by cutting the eating rate was a cliff
  (0.004 starved the whole slime on 9 of 16 seeds; 0.0045 left it 1.9x larger).
- **Planet 2 (11-22, 11-30):** packing and the birth lottery, not food, held
  its growth (`Reports/slime-behaviour-plan-2026-11-30/review.md`).

## 3. Crystals as springs

**The rule.** Each crystal gives a fixed flow a second, proportional to the
charge it has now. Every walker on its cells takes min(its eating rate, flow /
walkers drinking). Eating never empties it (your 11-21 ruling stands); the
squad's drain lowers its charge and so, smoothly, its flow. In code: `eat`
shares by crystal instead of by cell (about ten lines), `pilesum` counts the
drinkers it already sums, and the Pile record has a spare word (`_e`,
`engine.wgsl:311`) for the flow, written once a second.

**The body is unchanged:** food spreads by sharing and by walkers walking (the
Sprawler's shuttle, the specks); upkeep, starving, withering and budding stay.

| Counted today | With springs |
|---|---|
| Ceiling | **Carrying capacity** K (the most walkers its food keeps alive) = flow drunk / upkeep a walker |
| Held test | The share of a crystal's flow it drinks: a spread |
| No births over it, upkeep x3, the 5% fall | No surplus, no births; a deficit starves the hungriest first |
| Pace | Metabolism (upkeep and flow scaled together keep K) and birth cost; or keep it |
| Roof 3x | The slots, already 3x: they stay |
| Floor at landing | A floor on the landing crystals' flow |

Still counted: slots, the landing size, and one number a planet, the flow per
unit of charge.

**The arithmetic.** K = flow drunk / 0.006. For 3x the landing at three
quarters of the planet's charge: flow per unit charge = 4 x landing x 0.006 /
planet charge.

Planet 2 of your run 1796057728 (logs in
`Reports/slime-behaviour-plan-2026-11-30/raw/controls/`): landing 24,210;
planet charge about 2.53 million (1,103,328 held = 44% at 0:01; ceiling 68,241
at 1,785,184 held at 10:00).

- Flow **0.00023 of a crystal's charge a second** (1/4,360 of it; it never
  runs down). Whole planet: 581 a second, upkeep for 96,800 walkers; the
  slots (72,217) bind first, at three quarters.
- Landing crystals (1.10 million): 253 a second, **K = 42,200**, today's
  landing ceiling to the walker.
- Crystal 0 (971 cells, 512 charge a cell): 114 a second, feeds 19,000;
  crystal 1: 123, 20,500; crystal 5: 77, 12,800; a small 313-cell one: 9,
  1,530. The fully covered home crystal in 11-21's game gave 146 a second, so
  springs sit where a well-covered crystal is today; more walkers just no
  longer get more.

**Drinkers needed** to take a crystal's whole flow: flow / eating rate. At
today's 0.15, crystal 0 needs 760; its covered cells swing from 28 to 830 in
the logs, so K would swing with the slime's shape (#659 again). At 4x the rate
it needs 190; at 8x, 95, about today's 10% held test (97 cells). A crystal
with half the drinkers it needs gives half its flow.

## 4. Growth speed and cuts

**The toy model** (scratch Python, one seed, a sketch): walkers with
energies, no space. Each is on a crystal about 10% of the time (planet 1 ate
about twice its upkeep, `wiki/model/growth.md`); births pass the game's room
test (`review.md`); "today" has the ceiling, pace, lottery and x3. Against
your planet 2 left alone, the toy's today is 1.13, 1.16, 1.43 and 2.04 times
its landing at 1, 2, 5 and 10 minutes; the game's two logs read 1.09-1.13,
1.13-1.26, 1.35-1.61 and 1.91-2.78.

**Why food regrows differently.** Once its crystals are fully drunk, the
spare food is (K - walkers) x upkeep, and a walker costs 0.6 to 1.2 energy,
so the slime closes 0.5 to 1% of the *gap* to K a second. Today's pace is
0.5% of the *slime* a second. Today a small remnant grows slowly; with food it
grows fastest.

Landing at 44% of the charge, more crystals at 2:00 (K 3x). Cuts at 50,118
walkers (two crystals' ceiling). Loss: 30% of its food taken.

| Model | x landing at 1 / 2 / 5 / 10 min | 90% back after 25 / 50 / 75 / 90% cut | Left 1:00 / 3:00 after the loss |
|---|---|---|---|
| Today, no pace (11-29 morning) | 1.76 / 1.75 / 2.98 / 2.98 | 0:00 / 0:04 / 0:48 / 2:06 | 1.00 / 0.76 |
| **Today** | 1.13 / 1.16 / 1.43 / 2.04 | 3:24 / 7:31 / no / no | 1.00 / 0.76 |
| **Springs**, eating x4 | 1.33 / 1.49 / 2.54 / 2.75 | 1:22 / 2:20 / 2:58 / 3:22 | 0.88 / 0.76 |
| Springs, half metabolism | 1.12 / 1.33 / 2.17 / 2.61 | 3:02 / 4:39 / 5:55 / 6:30 | 0.93 / 0.80 |
| Springs, a third | 1.05 / 1.19 / 1.93 / 2.44 | 7:43 / 9:55 / no / no | 0.93 / 0.81 |
| Springs, birth costs 0.8 | 1.24 / 1.21 / 1.83 / 2.11 | 1:37 / 3:51 / 5:13 / 5:35 | 0.90 / 0.81 |
| Springs and today's pace | 1.13 / 1.11 / 1.34 / 1.84 | 2:35 / 6:00 / no / no | 0.99 / 0.98 |
| Springs, 5% on crystals | 1.19 / 1.32 / 2.35 / 2.74 | 1:18 / 2:12 / 4:14 / 7:02 | 0.89 / 0.77 |
| Springs, 3.5% on crystals | 1.07 / 0.94 / 1.06 / 2.08 | 1:21 / 3:36 / 8:32 / no | 0.89 / 0.76 |

"no": not within 10 minutes. The game on 11-29 (planets 1-4, with the pace):
a quarter cut back in 1:41-2:43, half not back in 4:21 on planet 1
(`Reports/slime-regrowth-2026-11-29/after.html`).

Against your 11-29 words ("my main concern here is that slime grow too
quickly but also max out in size to low"):

- **The bank goes on its own.** At K the springs slime averages 0.48 energy,
  7% of walkers at 0.9 or more; the toy's today averages 1.54, 74% (the game:
  34,149 of 46,219 at birth energy at 10:00). What made a quarter cut refill in
  seconds on 11-29 is gone without a rule.
- **A lost crystal shows sooner**, and gradually: 0.94, 0.88, 0.82 of its
  size at 0:30, 1:00, 1:30; today shows nothing for a minute.
- **Slower metabolism slows everything** at the same K: at half, a quarter
  cut takes 3:02 (today 3:24), but a 90% cut is back in 6:30 (today: never).
- **Time to mature does nothing** (food, not age, limits births: 1:16 to 3:03
  for the four cuts). **Dearer births** slow deep regrowth 1.7x, the start too.
- **Deep cuts stick naturally only when the slime cannot drink its
  crystals**, and that is the 11-12 cliff: from 5% to 3.5% of the body on
  crystals, the slime at 2:00 goes from 1.32x to 0.94x its landing, and a 90%
  cut from 7:02 back to never.
- **Today's pace on top brings the bank back**: 98% left three minutes after
  losing 30% of its food. It would need x3 again: counting again.

So food alone matches today's sizes and shallow cuts and reads a lost crystal
better, but **a deep cut comes back at a steady pace while it drinks its
crystals.** Killing walkers is a setback; taking crystals lasts. The next
subsection tries your speed limit on that.

### Scott's speed limit

Your reply (21:56Z): "There can also be a general speed limit at how fast new
walkers can be created ... Not real living organism multiplys instantly given
surplus resources." In the toy, all with springs and eating x4:

- **Bud cycle:** a walker may bud at most once every T seconds, and parent
  and child both start a new cycle. At T = 139 s the slime can at most double
  every 139 s, which is today's 0.5% a second.
- **Energy cap:** energy stops at birth energy (1.0); a full walker drinks
  only what it burns, so nothing banks.
- **Maturing:** a newborn waits T before it may bud; its parent does not.

Cuts and the loss start once the slime has settled (25 minutes of toy time).
That is why the springs row differs slightly from the table above. "At rest"
is where it settles, as a share of K, then mean energy and the share of
walkers at 0.9 or more.

| Model | x landing at 1 / 2 / 5 / 10 min | 90% back after 25 / 50 / 75 / 90% cut | Left 1:00 / 3:00 after the loss | At rest: x K, mean energy, at 0.9+ |
|---|---|---|---|---|
| **Today** | 1.13 / 1.16 / 1.43 / 2.04 | 3:24 / 7:31 / no / no | 1.00 / 0.76 | 1.00, 1.54, 74% |
| Springs | 1.33 / 1.49 / 2.54 / 2.75 | 1:22 / 2:33 / 3:20 / 3:41 | 0.88 / 0.76 | 0.93, 0.50, 9% |
| Cycle 70 s + cap | 1.15 / 1.24 / 2.01 / 2.50 | 1:30 / 3:30 / 5:38 / 8:16 | 0.89 / 0.78 | 0.92, 0.53, 13% |
| **Cycle 139 s + cap** | 1.09 / 1.11 / 1.57 / 2.23 | 2:33 / 5:19 / no / no | 0.91 / 0.78 | 0.91, 0.54, 16% |
| Cycle 280 s + cap | 1.04 / 1.00 / 1.21 / 1.67 | 2:59 / 7:25 / no / no | 0.92 / 0.86 | 0.85, 0.62, 29% |
| Cycle 70 s, no cap | 1.19 / 1.30 / 2.36 / 2.87 | 1:31 / 3:03 / 3:47 / 4:46 | 0.88 / 0.76 | 0.94, 0.51, 9% |
| Cycle 139 s, no cap | 1.10 / 1.13 / 1.67 / 2.89 | 2:35 / 4:52 / 6:06 / 7:36 | 0.93 / 0.81 | 0.95, 0.63, 18% |
| Cycle 280 s, no cap | 1.06 / 0.99 / 1.19 / 1.88 | 4:55 / 7:54 / no / no | 0.99 / 0.91 | 0.98, 1.15, 41% |
| Maturing 70 s + cap | 1.25 / 1.37 / 2.25 / 2.57 | 1:24 / 2:55 / 4:08 / 5:14 | 0.88 / 0.77 | 0.92, 0.52, 12% |
| Maturing 139 s + cap | 1.25 / 1.33 / 2.11 / 2.54 | 1:30 / 3:23 / 4:37 / 6:26 | 0.88 / 0.78 | 0.92, 0.52, 13% |
| Maturing 280 s + cap | 1.25 / 1.33 / 1.87 / 2.41 | 1:26 / 3:58 / 6:39 / 9:05 | 0.89 / 0.78 | 0.92, 0.53, 13% |

- **The 139 s cycle with the cap is the closest match to today on all three
  tests**, with no colony count.
  - Start: 1.57 and 2.23 times its landing at 5 and 10 minutes, against 1.43
    and 2.04.
  - Cuts: a quarter back in 2:33 (today 3:24), and deep cuts not back within
    10 minutes, as today.
  - A lost crystal shows within a minute (0.91 left, where today shows
    nothing yet).
  - Nothing banks: mean energy 0.54 against 1.54.
- **Without the cap the bank creeps back as the cycle slows.** At 139 s a
  banked parent hands its store to its child, so a 90% cut is back in 7:36.
  At 280 s mean energy is 1.15 and a lost crystal barely shows at 3:00 (0.91
  left).
- **Maturing does more with the cap than without** (a 90% cut takes 5:14 to
  9:05, where it took 3:03 before). But a parent may bud again at once, so a
  quarter cut is back in about 1:30 whatever T is, and the start is faster
  than today's.
- **It settles 5 to 15% under K** in every food run: poorly placed walkers
  starve and are replaced. Set the flow about a tenth higher to make up for
  it.
- The toy has no sharing between walkers, so a poorly placed newborn refills
  slowly under the cap; in the game, `energy_flow` would help it.

The cycle is a rule on each walker, like a cell's division time, not a count
of the colony. It needs one word a walker (the step it last budded, 75,000
slots x 4 bytes), read by a ready parent in `breed`: about zero frame cost.
The cap is one `min` in `life`. The cap clashes with today's fed swell, which
draws energy from 0 to 2 (`view.wgsl:2498`): under a 1.0 cap its upper half
goes unused, so the ramp would need to be 0 to 1 (Look and interface's call).
The 11-29 objection was to a cap low enough (0.4) to stop the refill, which
would look starved; here the cap sits at birth energy and the cycle does the
stopping.

## 5. Risks and cost

1. **Balance.** With easy drinking (4-8x today's rate), K depends on which
   crystals it holds and on upkeep, not on how walkers move over a held one.
   Anything that raises upkeep (barren ground, germ, gas) shrinks K.
2. **Moving the food is the big unknown.** Sharing spreads energy about 20-30
   cells a minute (estimate from 0.05 a step over eight neighbours); farther
   out, walkers carry it. If too slow, the far body starves while total food
   is enough. The toy cannot say; the experiment must film it. Lossy sharing
   (11-13) is the warning.
3. **Behaviours that read energy would flip.** Today 79% of planet 2's
   Sprawler sits at 0.9 of birth energy at 10:00, so its shuttle pushes them
   off crystals; the far smell is read under half energy; the fed swell draws
   0 to 2 energy (`view.wgsl:2498`). At K most walkers sit at 0 to 1, so all
   three need retuning, and the slime would look thinner (Look's call).
4. **Room still binds**: packing and the walker-place lottery (20% free at
   46,000 walkers, 4% near the roof) limit births in any model.
5. **The landing needs a floor**: if its landing crystals feed fewer than it
   lands with, it starves at once (#659's start).
6. **Other readers**: the surge meter counts food eaten (at K intake equals
   upkeep, today about twice, so surges come later); the Sleeper's dream buds
   cost no energy; strikers, the broken-slime check, hearts, play-log counters.
7. **Dead ends that apply**: the 11-12 cliff, 11-13 lossy sharing, 11-13
   withering by energy, upkeep raised at landing, #659, the 11-29 energy cap
   and flat bud chance. Avoided only if drinking is easy, withering stays on
   news and the landing is fed.
8. **Frame cost about zero**: `eat` runs over crystal cells only (7,128 on
   planet 2) and reads one more word; `pilesum` sums one more count. All the
   growth passes cost 0.16 ms at 100,000 walkers on the GTX 1070; the
   milestone has 0.3 ms spare (`NOW.md`). Engine times it in its batch.
9. **Work**: eight to ten files in three lanes: `engine.wgsl`, `ceiling.rs`
   (Enemy); `gpu/mod.rs`, `gpu/larder_world.rs`, the headless counter
   (Engine); `rules.rs`, `run.rs`, a software-GPU test; `view.wgsl` (Look).
   First experiment 2-3 days; a yes or no on planets 1-4 about a week; landing
   it on all eight slime types one to two weeks more.
10. **Keeping today's play.** All three off switches are taken
    (`switches.rs:165-199`) and a command-line-only key is not allowed, so it
    goes on a **lab branch**. Measures, named first: planets 1-4 x run seeds
    1-4, the 11-29 cull runs plus a drain of its biggest crystal at 2:00,
    paired against today: (a) size at 1:00, 2:00, 5:00 within 15%; (b) back to
    90% after 25% and 50% cuts no faster; (c) share left 60 s and 180 s after
    the drain no higher; (d) alone, never under half its landing in 10
    minutes; and the smoke checks. 16 pairs, four measures: a sign test needs
    14 of 16 (p 0.004, under 0.05 / 4). Time the first pair before asking for
    runners.

## 6. What it could make more interesting

- **Pumps share the spring**: a pump takes half its crystal's flow, and the
  slime round it thins and pales while it runs.
- **Cut the supply line**: a lobe cut off from its crystal fades from its far
  end in proportion to the food it lost, a spread where withering is yes/no.
- **Crowding**: a big slime on one crystal goes hungry and must spread; each
  crystal it takes fattens the slime round it.
- **Metabolism as a slime type**: same size, different tempo. A fast burner
  regrows and starves quickly; a slow one barely regrows but outlasts a siege.
- **Visible hunger**: thick and bright at its crystals, thin and pale at its
  reach; a starving slime looks thin before it dies.
- **Starve it without shooting**: a guarded crystal gives the slime less, so
  turtling shrinks it steadily.
- **Germ and gas shrink it**: they raise upkeep, so a germ round pulls the
  slime back to its crystals.
- **A food gauge**: food in against upkeep, two bars that say whether it is
  growing or starving, and why.

## 7. Recommendation

Worth exploring, as one cheap experiment on a lab branch, not a rebuild.

**What to build.** Make each crystal a spring in the `eat` pass: shared by
crystal, flow set by its charge, eating 4x today's, calibrated so 3x needs
three quarters of the charge (about a tenth more for the churn). Add your
speed limit: each walker buds at most once every 139 s, and its energy stops
at birth energy.

**What it replaces.** Turn off the ceiling, held test, pace, lottery and x3;
keep the slots.

**How to test it.** Run planet 2 alone, and planets 1-4 with the 11-29 cuts
and a drain. Film it, and log food in and out each second and births stopped
by the cycle against births stopped by room.

**It decides on two measures**:
- size at 1:00, 2:00 and 5:00 within 15% of today's;
- a drained crystal shrinking it at least as fast as today.

If deep cuts come back faster than today, try the 280 s cycle.

**Stop** if the far body starves while total food covers upkeep. The question
from the first draft (should deep cuts come back while the slime drinks its
crystals?) only comes back if the cycle fails in the game. In the toy, the
cycle keeps deep cuts down as today's pace does.

## The ceiling's collapse (12-01)

Batch 7's map 6 (planet 2 of run 1796057733, hard pip, slime alone) showed
the ceiling's own failure under the food question. The slime spread thin over
its 939-cell home crystal as it probed (746 covered cells at 0:15, 62 at
1:00), and with no soldier near it a dip under the 47 cells its 5% keeps let
it go at 1:17. At 5 to 7% cover it never met the 10% that takes a crystal
back, so its ceiling fell under it (52,927 to 31,588 against 33,250
walkers): births stopped and upkeep rose x1.53. The rule of 11-27 that lets
an unguarded crystal go only under a share of the slime (0.25%) asked 83
cells at that size, more than the crystal's own 47, so it never helped a big
slime.

Scott said yes (12-01 04:11Z) to fixing it. `Rules::ceiling_keep` (8): with
no soldier guarding it, a crystal the slime holds is kept while 8 of its
cells are covered; once the squad has stood within gun range of it for 5
seconds in a row (`CEILING_GUARD_HOLD`, after an independent review found a
soldier walking past dropped it), the 5% applies again.
`set=ceiling_keep=0` brings the old rule back.

| Map 6 at 10:00 | Before | After |
| --- | --- | --- |
| Draw a (stills at 5:00, 10:00) | 47, starved out | 34,412, 9 crystals |
| Draw b (stills at 4:00, 10:00) | 25,861, 4 crystals | 52,360, 9 crystals |
| Three more draws before | 25,161, 30,064, 33,111 | |

Upkeep never rose over x1.00 after the fix. The slime still thins to about
21,000 between 5:00 and 7:00, living along the map's edges with few walkers
on its crystals, and then regrows: that part is the behaviour plan's, not
the ceiling's. Still: [`stills/keep-map6.jpg`](stills/keep-map6.jpg).

**The keep census (12-01, Scott's GTX 1070).** `ceiling_keep` 8 against 0,
slime alone 10 minutes, on each slime type's planet (run seeds 1796057740
to 42, default pip) and batch 7's six planet 2 maps on the hard pip: 60
games from [`census/keep.ps1`](census/keep.ps1), one line a game in
[`raw/census-keep.tsv`](raw/census-keep.tsv) (main at the fix, `266ef9b4`,
with the `LARDER_BEHAVE` counter).

- **It changes nothing on seven of the eight types.** The Drifter, Trunk,
  Swarmer, Sporer, Sleeper, Grudge and Dozer ended within 8% of the old
  rule on all 21 maps (16 within 3%), the drift a run takes after its first
  still.
- **On the Sprawler it helps where the collapse struck, and does not save
  the maps that starve.** Seed 42 went from 18,288 walkers on upkeep x1.53
  to 24,388 on x1.00; planet 2 maps 3 and 6 from 38,191 to 50,026 and from
  21,483 to 28,413. Map 1 went the other way (67,625 against 46,687), as
  wide as that map's own swing (67,200 and 43,400 in two draws of one
  build). Map 2 collapsed in both arms (25,030 and 25,721, upkeep x1.53):
  its slime walked off its big crystals entirely, which no keep threshold
  holds ([behaviour plan](../slime-behaviour-plan-2026-11-30/README.md),
  *Part two again*). Seeds 40 and 41 starved in both arms; in cloud draws
  of both they were dying by 4:00 with their ceiling 2 to 4 times over
  them: hunger, not the ceiling (the thread "Make every slime grow when
  left alone" has them).
- **Over all 30 pairs:** bigger at 10:00 on 12, smaller on 17, one tie
  (both dead; p 0.46), more crystals on 7 and fewer on 8 (p 1). Upkeep
  over x1.00 at 10:00: two games before, one after (map 2).

## Method and sources

Code at the working tree of 2026-11-30 (lines above). Logs:
`Reports/slime-behaviour-plan-2026-11-30/raw/controls/base.txt`, `feat.txt`,
`shuttle0.txt` (planet 2 alone, software GPU, one seed). The toy model is in
[`toy/`](toy/) (`toy.py`, `run.py`, `curves.py`). It runs at a tenth of planet
2's walkers (it is scale-free), 0.1 s steps, one seed.
- `python3 run.py all` gives the first table (name prefixes such as `T1,F2`
  pick rows).
- `python3 run.py all2 T1,F2,A139,B139,C139` gives the speed-limit table
  (A: cycle + cap, B: cycle, C: maturing + cap). Reports: `slime-regrowth-2026-11-21/`,
`slime-ceiling-2026-11-21/`, `slime-regrowth-2026-11-29/`,
`slime-behaviour-plan-2026-11-30/`, `dead-ends.md`; `wiki/model/growth.md`,
`wiki/decisions-game.md`.
