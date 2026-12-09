---
title: Growth and starving on the big dish
kind: mechanism
status: open
updated: 2026-12-09
sources:
  - Reports/breakaway-run-2026-11-15/README.md
  - Reports/budding-allowance-2026-12-08/README.md
  - Reports/condense-2026-11-14/README.md
  - Reports/economy-rebuild-2026-12-07/README.md
  - Reports/economy-rebuild-2026-12-07/catchment.md
  - Reports/economy-rebuild-2026-12-07/cores-test.md
  - Reports/fed-mould-2026-11-13/README.md
  - Reports/food-births-2026-12-07/README.md
  - Reports/food-flow-exploration-2026-11-30/README.md
  - Reports/food-tubes-2026-11-11.md
  - Reports/growth-2026-11-11.md
  - Reports/kills-stick-2026-12-06/README.md
  - Reports/lab-body-2026-11-18/README.md
  - Reports/larder-world-roadmap-2026-11-11.md
  - Reports/mould-shape-2026-11-11.md
  - Reports/one-body-2026-11-12.md
  - Reports/playtest-2026-11-27/README.md
  - Reports/plumbing-2026-12-09/README.md
  - Reports/raid-march-2026-11-18/README.md
  - Reports/self-adjusting-springs-2026-12-01/README.md
  - Reports/slime-behaviour-plan-2026-11-30/README.md
  - Reports/slime-ceiling-2026-11-21/README.md
  - Reports/slime-enemy-review-2026-11-12.md
  - Reports/slime-model-2026-12-07/README.md
  - Reports/slime-regrowth-2026-11-21/README.md
  - Reports/specks-2026-11-16/README.md
  - Reports/sprawler-shuttle-2026-12-05/README.md
  - Reports/thicken-2026-11-15/README.md
code:
  - BigDish::alive
  - BigDish::dense
  - BigDish::energy
  - BigParams::birth_cost
  - BigParams::birth_energy
  - BigParams::capacity
  - BigParams::condense_crowd
  - BigParams::condense_r
  - BigParams::energy_flow
  - BigParams::flow_loss
  - BigParams::hunger_scent
  - BigParams::lone_step
  - BigParams::lone_upkeep
  - BigParams::roam
  - BigParams::roam_far
  - BigParams::roam_share
  - BigParams::start_energy
  - BigParams::starve
  - BigParams::upkeep
  - CLAIM_BIRTH
  - DRAW_BIRTH
  - DRAW_STARVE
  - SPECK_TRIP
---

# Growth and starving on the big dish

## Now

In the run its size follows the food its crystals give (12-01,
[food](#food-sets-the-size-2026-12-01)); the 11-21
[ceiling](#the-runs-ceiling-2026-11-21) is a switch and Endless's.

The big dish's walker count can follow its food (Larder World W0;
`BigParams::upkeep` above 0, default 0, off). Each walker holds energy,
eats its equal share of what its cell loses (grass, and on Larder's
crystals its take `took`), pays upkeep, starves at zero with chance
`starve` a step, and divides at `birth_energy` into a free agar cell
beside it. Walkers live in `capacity` fixed slots, a child taking its
parent's slot xor one keyed mask a step, so a GPU thread a slot can run
it. On grass a fed mould grows and a starved one dies (8 of 8 seeds), and
its size is nearly linear in the regrowth
([growth, *Fed against starved*](../../Reports/growth-2026-11-11.md)).
Growth off changes nothing. On the GPU it is three passes that match the
CPU in a one-tick twin test and add 0.16 ms to a 1.82 ms GTX 1070 frame at
100,000 walkers ([growth, *On the GPU*](../../Reports/growth-2026-11-11.md)).
On crystals the size stops near 20,000 whatever the charge: the crystals'
area sets the intake and the charge only how long it lasts; grass under
the crystals swamps them
([mould shape](../../Reports/mould-shape-2026-11-11.md), *On crystals*).
From a small blob on the home crystal (the race start) the network with
growth explores, then joins crystals with tubes: a median 19 of 22 on its
main body at 60 s against 2 for the food-reach droplets, 16 of 16 seeds
([food tubes](../../Reports/food-tubes-2026-11-11.md)).

**Breakaway, the specks** (`BigParams::roam`, both engines, twin dish
"specks"; ordinary slime since 11-16, the owner, 04:58Z, "Remove the
bronze, keep the specks ... Specks more often early game"): an ordinary
walker gets a chance every `roam` steps (each slot at its own phase, so the
body never leaves at once), and leaves at `roam_share` for the nearest
untouched crystal at least `roam_far` cells away if it then stands ripe: it
took crystal, or the 5 x 5 square round it holds at least `condense_crowd`
(20) walkers. It runs as a panicking walker runs, stays ordinary, and lands,
or gives up where it stands after `SPECK_TRIP` (600 steps, 20 s).
`roam_share`'s default is 0.05 since then (0.5 before), so the start menu's
Breakaway, which sets `roam` alone, sends a twentieth. The run sends specks
on every planet (`run::enemy_keys`: `roam` 300, `roam_share` 0.05 on
planets 1-2 down to 0.02 on the core world): on planet 2 of run 2 about
1,000 walkers are on their way at once over the first two minutes (6%), and at 5:00 the
slime is 7% heavier than with none (27,428 against 25,716; planet 1 of run
1, 10%, 26,239 against 23,900), one seed each. On planet 1's sheet the
specks cross open ground as a visible stream; in planet 2's mesh they blend
into the slime's own exploring streams
([specks](../../Reports/specks-2026-11-16/README.md)). Since `crystal_keep` (11-21) every crystal fed the far smell and the
Sprawler's fed walkers backed off every crystal, so alone on planet 2 it
held 2 of 14 for 10 minutes; since 11-30 the far smell leads every calm
walker to crystals it does not hold and each crystal grows it (13 of 14 by
8:00) ([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md)).

**Condensing and thickening, deleted 11-17.** Condensing (11-14,
`condense`): ripe walkers were half absorbed and half condensed, with two
lives, twice the bite and upkeep, and births stopped at the mass, so C held
its crystals in bronze lobes (26,904 walkers at 5:00 against 44,806 off;
[condense](../../Reports/condense-2026-11-14/README.md)); breakaway began as
condensed pieces leaving together, and ran in the run from planet 2 from
11-15 ([breakaway in the run](../../Reports/breakaway-run-2026-11-15/README.md)).
Thickening (11-15, `thicken`, shape C's 2 until 11-16): a walker that banked
twice a birth's energy without dividing turned condensed in place, so mass
grew past the slots (90,739 at 7:00 holding every crystal;
[thicken](../../Reports/thicken-2026-11-15/README.md)). The owner took the
bronze out of play on 11-16; both were deleted with their twin dishes on
11-17 ([dead ends](../../Reports/dead-ends.md)). The mini-boss lumps are
the strength that grows instead, and keep the dense word for their members.

## Specks: the first build and their cost

Only the walkers whose chance it is count their crowd, a `roam`th a step (a
first build kept every walker's ripeness, a 5 x 5 count each a step). The
first try's `roam_share` 0.5 with no give-up had 12,300 of 17,406 walkers on
their way on planet 2 ([specks](../../Reports/specks-2026-11-16/README.md)).
On the GTX 1070,
against no dense passes at all (`roam=0`), the step costs 0.05 ms more on
planet 1, 0.07 on planet 2 and 0.30-0.33 on the core world, `ripen` 0.21 of
it (measured with condensing's mass and cell passes already gated off,
#388).

## Left alone on planet 2 (2026-11-30)

With the squad gone and the round kept going (run 1796057728:2h, one seed),
the Sprawler held 2 of 14 crystals from 3:42 to 10:00 and grew from 24.2k to
46.2k, under its ceiling every second. Births (median 37-85 a second to 2:30)
ran well under the pace's 121-145, held by two tests: a free cell beside the
parent (pads packed) and a free place in the walker list (the child's place is
the parent's XOR a mask over the next power of two, so about 20% are free at
46k and 5% near the roof). Its specks (up to 3,564) aimed at the nearest
crystal down a far smell whose sources are every crystal, and the tether holds
them to the body; 79% of it was well fed by 10:00 and read crystal smell
backwards (`thread_shuttle`)
([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md),
*Findings*, corrected after its [review](../../Reports/slime-behaviour-plan-2026-11-30/review.md)).

## Food from crystals instead of counts (2026-11-30)

Asked whether the size could come from food alone, the Enemy lane put
*springs* (each crystal gives `spring` times its charge a step, shared by the
walkers drinking from it, no banked energy) into the GPU engine on a scratch
branch and ran planet 2 (run 1796057728, the Sprawler) for 10 minutes, about
25 variants, one seed. Springs alone grew 64% faster than today at 1:00 and
filled the 72,217 slots by 5:00 (its crystals feed about 81,000). Without a
bank only a quarter of the body reaches the shuttle's fed line
(`thread_fed` 0.9), so the Sprawler packs onto its crystals as today's does
with `thread_shuttle` off. A per-walker birth clock that ripens only at full
energy held births below deaths (15.4k at 10:00), and one shared pot moved
every walker's energy together; both were set aside. With the fed line at 0.3
and today's pace, six maps (planet 2 of six run seeds, today against springs,
slime alone, 10 minutes, 12-01) ended at like sizes (springs bigger on 2 of 6,
more charge held on 5 of 6, p 0.69 and 0.22); springs was bigger at 1:00 and
had more walkers under 0.1 energy on all six (p 0.03 each; none survives a
correction for five measures). An earlier reading that springs lets go of far
crystals came from runs hit by a drain or a cut and was withdrawn. One map
swings widely alone: today's slime on map 1 ended at 67.2k with 11 crystals or
43.4k with 3, after a still taken at 2:00, so one run is one draw. Today's
slime died out on map 6 (left its crystals for strands along the edges by
5:00, starved to 47 by 10:00 under its ceiling)
([food flow](../../Reports/food-flow-exploration-2026-11-30/README.md),
[GPU prototype](../../Reports/food-flow-exploration-2026-11-30/gpu-prototype.md),
corrected after its [review](../../Reports/food-flow-exploration-2026-11-30/review.md)).

## Food sets the size (2026-12-01)

On by default since the owner's card of 12-01 19:49Z ("Bring food-driven
slime size (2x carry) into the game?": "On by default, old limit a
switch"). At the ceiling's first second each crystal is given a spring of
K x the counted ceiling's walkers a unit of held charge x the shape's upkeep
(`Settings::spring_auto`, K = `gpu::SPRING_K`, 1.5 since the Lab's round
three, 1 before), so food alone keeps about the walkers the counted ceiling
allowed or a little more, on every slime type, with no number per type; `crystal_eat` rises so a fifth of the richest crystal's cells drink
its flow (`SPRING_DRINKERS`); a walker holds at most `spring_bank` (2) birth
energies; the body shares faster (`energy_flow` at least 0.12,
`SPRING_FLOW`) and the Sprawler's shuttle counts a walker fed at 0.3
(`SPRING_FED`). At 0.3 every walker drinking on a crystal was fed, and the Sprawler
walked off its crystals and starved; since 12-05 only a packed walker
shuttles ([Sprawler shuttle](../../Reports/sprawler-shuttle-2026-12-05/README.md)). The ceiling is still worked out each second, for the log,
the crystals held (part two's scent and specks) and the endless mode, but
caps no births and raises no upkeep.

The Lab's census on the 1070 (before #1037 and #1040): with no carry the
self-set rate gave 0.30 to 0.77 of the counted size (food sat on the
crystals, the body off them could not breed); with the carry and the faster
sharing, 0.75 to 1.71 on six types and four seeds (bigger 9, smaller 14, p
0.40, median 0.93), crystals held as many or more on 21 of 23. Round two:
the Sleeper 0.99-1.03 and the Dozer 0.93-1.20 of the counted size; a half
cut at 5:00 shows as 40% gone at 5:10 (29% counted, which refilled from its
bank) and stands at 1.09 of its size before the cut at 10:00 (1.24); a
drain at 5:00 leaves it at 1.07 of its 4:50 size (1.31), the one difference
that passed (p 0.035); against the greedy squad planet 1's slime is 0.66 to
0.76 of the counted one and the others about even. The carry bends the
owner's 11-30 "no banking", where the counted ceiling's bank had no cap
([springs](../../Reports/self-adjusting-springs-2026-12-01/README.md)).

Round three (the owner's 19:51Z ask whether the slime can grow larger), 22
seeds at 10:00 over the counted size: K 1 median 0.93 (bigger on 8), K 1.5
1.04 (14), K 2 1.08 (15), every type moving together. K went to 1.5. Twice
the food gives about a sixth more slime by 10:00, not twice, since most
slimes are still growing then, held by the pace (`ceiling_pace`, 0.5% a
second): K sets where a slime settles, the pace how soon it gets there.

**Food from planet 3** (2026-12-04, an Experiments choice). After his 12-04
playtest the owner asked for the slime size rules on the Experiments tab:
the row `counted_ceiling` ("Slime size rule") has food (the default),
counted (`spring_auto` 0 everywhere) and food from planet 3
(`Rules::spring_from` 3: run planets 1 and 2 keep the counted ceiling, read
against `Rules::planet`, which `Run::rules` sets). In the replay of his
12-04 planet 1 loss the counted ceiling held the slime to 18.8k at 2:00
against 21.9k with food.

## Kills stick (2026-12-06)

The pace (`Rules::ceiling_pace`, the owner's 11-29 "cuts stick") was built
as a cap on the living walkers, set once a game second. A walker the squad
killed inside the second made room under it again, and the engine's
`breed` gave that room to every ready parent on the map, so a fed walker on
another crystal budded into it in the same second. A single cut stuck; a
squad that killed every second fought a slime that bore again most of what
it lost, on the crystals the squad was not at. In the owner's 12-06 planet
1 game (given up at 17:09: "by the time i finish the next to original all
have slime again") the slime bore 52,300 from 6:26 to the end while he
killed 55,300, and in seconds with 50 or more kills it bore 66% of them
again that second (34-43% in his 12-03 and 12-04 morning games, 59% on 12-04
evening: a thinner slime has more parents with a free cell beside them).

Since 12-06 the births of a game second are at most the room the cap gave
as the second began (`Rules::kills_stick` 1, the engine's `born_cap` on its
running total of births; `set=kills_stick=0` for the old births). Left alone the
slime still grows at the pace; a kill frees no birth. On a replay of his
game (same commands, software GPU) the slime stood at 6,000 at 3:30
against 14,500, for 19,900 killed against 26,400; the replay of today's
births drifts from his game after 3:30, when its squad fell to 3. Cut to a
tenth at 2:30 on his map with the greedy squad hunting it, today's slime
grew from 1,982 to 3,454 by 7:30; with kills stick it was 25 at 5:00 and
the planet won at 6:54. A pace of 1% with kills stick was as big as
today's through 3:30 on the replay and halved slowly in the tail (1,761 to
831 by 7:30) ([kills stick](../../Reports/kills-stick-2026-12-06/README.md)).

## The budding allowance (2026-12-08)

Kills stick was one count for the whole slime: half a percent of it a second,
less what was killed. Since 12-08, wherever food sets the size, births are
paid by the walkers alive where they stand instead (`Rules::bud_allowance`
0.02, `bud_allowance_life` 5; the engine's `Settings::allowance`). Each walker
earns 2% of a birth a second into its cell's allowance, a field that spreads
as the trail does and fades in 5 s while over 0; a parent buds only where it
is over 0 and the birth spends 1 there (counted atomically). The pace cap and
kills stick are off while it is on; the counted ceiling and the endless mode
keep them, and `set=bud_allowance=0` (Experiments, "Slime size rule: kills
stick") brings them back.

A kill takes its walker's share with it, so slime being shot buds little,
and shares far from a free cell fade before they are spent. On his 12-06
planet 1 replay it regrew 56% (61% on the ported build; kills stick 53%):
less than kills stick under heavy fire, more under light fire. Left alone it
grew to 2.15x its landing at 10:00 against 1.64x, ahead on 13 of 15 maps
(p 0.007), and a half-culled slime with no squad near came back to 90% in
155 s against 210 s: it holds no memory of kills older than about 5 s.
Weaker on planet 2 seed 1796057740 (the Sprawler walks off its crystals and
dies out after the cull) and planet 3 seed 1796057740. Tried first and
failed: an alarm relayed through the body that stops budding (112-126%
regrowth: it leaks, and the release refills at once)
([budding allowance](../../Reports/budding-allowance-2026-12-08/README.md)).

## Owner's word

- 2026-11-11 14:06Z: "Crystal should run out which forces you to expand."
  (the Larder World ruling that needs growth; [decisions](../decisions.md)).
- 2026-11-11 14:54Z (Larder thread), on crystals that run out: "If you do nothing, the
  slime should get much stronger than you and kill you."
- 2026-11-14 08:07Z: "if the slime gets to a high enough density,
  concentration in an area or it stays near an energy crystal long enough,
  it reabsorbs itself and reduces its density/coverage by half but gets
  twice as strong and healthy. This makes it more difficult and stops the
  slime from just filling the map." 08:34Z, on its look: "especially during
  the transformation process. It has to look cool" (condensing, above).
- 2026-11-16 04:58Z (on the mini-boss questions): "Remove the bronze, keep
  the specks (specks and mini-boss are separate but both happen. Specks
  more often early game)" (breakaway from ordinary slime, above).

- 2026-11-30 19:35Z (thread "Plan the slime's behavior overhaul", after his planet 2
  slime ignored free crystals): far from the squad, spreading to new crystals,
  hunting soldiers or hunting pumps all work, "but sitting and doing nothing is
  not acceptable"; on a lost crystal, "different slimes and different situations
  should call for different reactions"; "given time (and no solider pressure)
  every slime should eventually take all the crystals and grow to max size"
  ([plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md)).

- 2026-11-30 19:54Z, card "Should every crystal the slime takes make it bigger?":
  "Each crystal grows it" (its 3x roof needs most of the planet's crystal
  charge; over halfway and today's rule, where three big crystals filled it).

- 2026-11-30 21:31Z: "It would be interesting if everything could be
  determined by the simulation: Crystals provide slime with x amount of food
  per second. Food is needed to keep walkers alive, grow new walkers, etc..."
  and "I don't want to build a system that is hard to balance ... and it
  constantly needs to be rebalanced with every change." 21:56Z: "If there is
  no banking it will help. There can also be a general speed limit at how fast
  new walkers can be created." 21:58Z: "The same after doesn't have to exactly
  match the current. How can we make it better"
  ([food flow](../../Reports/food-flow-exploration-2026-11-30/README.md)).

## Tried and rejected

- Pipes that grow with the food flow (2026-12-09, lab only): sharing slowed off cells the food keeps crossing (Tero's rule) laid an even ring round each crystal and no veins; passing between walkers is what carries the food today ([plumbing](../../Reports/plumbing-2026-12-09/README.md)).

- A fix after the merge: the GPU cleared its grass eater counts only when grazing steered, so with growth on and grazing's weight 0 it over-ate the grass; the twin test now runs the GPU a few ticks first, which catches it (grass L1 0.12 before, 0 after).
- Thickening and condensing (shape C's `thicken` 2, the run's `condense`
  300 from planet 2), 11-15 to 11-16: out of play by the owner's word
  above, deleted from the code 11-17
  ([`dead-ends.md`](../../Reports/dead-ends.md)).

- Pairing slots by cycling single bits: a small mould bred about one step
  in five ([`dead-ends.md`](../../Reports/dead-ends.md)).

## Open

- A rebuild from the ground up (12-07, Scott's ask): three independent plans
  and a blind review ([report](../../Reports/economy-rebuild-2026-12-07/README.md)).
  All three delete the counted size caps and tie births to walkers drinking on
  crystals; the review would build births only on crystals paid from a crystal
  stock shared with pumps, after a two-day test of three birth cores on his
  replay. Supply-line cuts meet the cutprobe and Cut card dead ends. The
  test (12-07, [cores-test](../../Reports/economy-rebuild-2026-12-07/cores-test.md)):
  births on crystals already happen at carry 1, and a crystal stock leaves
  regrowth at 99%. A cell cycle is the one rule that makes kills stick from
  the body (35 s matches kills stick on his replay), but every slime then
  grows more slowly alone and planet 2's Sprawler dies out after a cull. Kills
  stick stays; nothing built. Crystal income itself (12-07,
  [catchment](../../Reports/economy-rebuild-2026-12-07/catchment.md)): today's
  crystals pay 4-17x the upkeep of the slime on them, and births are limited
  by room to bud, not food. A crystal that pays by the walkers within 2
  radii of it, carry 1, a flow cut by dread and a tight food budget each
  brake a young slime as hard as a hurt one, so none beats kills stick. A
  kill-aware birth gate from the body (the alarm field) failed on 12-08; a
  local birth quota from the walkers alive (the budding allowance, above)
  replaced kills stick.
- An average model of births and food, measured on his replay and tested
  blind (12-07, [slime-model](../../Reports/slime-model-2026-12-07/README.md)):
  births need an empty cell beside a ready walker, so kills make room and a
  slime with food to spare regrows what is killed one for one; much of the
  crystal food is lost at the carry cap (the first read, a third to four
  fifths, is high by about a third: [food births](../../Reports/food-births-2026-12-07/README.md)). On six rules never
  run before it predicted regrowth a minute within 0.20 on average and pass
  or fail on the 60% line on 14 of 18 minutes: good for ranking ideas, not
  for a result near the line. Predictions are logged before their runs in
  `research/slime-model/predictions.md`.
- Births that need food, with kills stick kept (12-07,
  [food births](../../Reports/food-births-2026-12-07/README.md)): at a third
  of today's crystal food food sets most births and his replay regrew 45%
  (today 53%), but a slime left alone ended below its landing on 8 of 15
  maps (today 1) and a culled one still regrew nearly as fast. Not built.
- Food as the size limit: Scott picked the paired check of springs on
  every slime type (card, 12-01 02:54Z), run on his PC from the
  [census kit](../../Reports/food-flow-exploration-2026-11-30/census/README.md).
  Springs ended smaller than today on 29 of 31 maps (p 5e-7), a quarter to
  half today's size on the Drifter, Trunk, Swarmer, Sporer and Grudge.
  Every type has the same upkeep, but landings grow with run depth and
  crystal charge does not, so a fixed rate starves deeper planets; a rate
  set at landing from today's density (spring = upkeep x density) would
  match today's ceiling by construction, and a lab thread tests it (12-01)
  ([GPU prototype](../../Reports/food-flow-exploration-2026-11-30/gpu-prototype.md), *Batch 8*).
- Left alone (default pip, run seeds 1796057740-43, idle squad), today's
  Sprawler died on 2 of 4 maps, the Dozer shrank to 0.3-0.5 of its landing
  under ceilings 2-3 times its size, and the Grudge ended at 0.4-1.3; the
  Drifter, Trunk, Swarmer, Sporer and Sleeper grew 1.6-3 times. Against the
  11-30 19:35Z ruling (every slime takes every crystal in time).
- Today's slime left alone died out on planet 2 of run 1796057733 (map 6
  above): off its crystals by 5:00, no walker ready to breed by 6:00. The
  ceiling's part (its home crystal let go at 1:17, upkeep x1.53) is fixed
  by `Rules::ceiling_keep` (12-01, *The run's ceiling*); the body still
  thins to about two thirds of its landing along the map's edges before it
  regrows.
- Run-dry crystals: `crystal_flow` makes the whole disc reachable (one
  seed); for a mould left alone to keep growing, a crystal's yield has to
  rise with its charge (the Larder thread's rule).
- `BigParams::energy_flow` (off; on the GPU too since 11-12, `esum` and
  `egain`, twin-tested): with `BigParams::hunger_scent`
  8 it makes the race-world mould one body on more seeds (largest part
  higher 8/8) and 2.5x its size; a cut gap refills in 1-2 s, so a cut-off
  piece only starves while the gap is held
  ([one body](../../Reports/one-body-2026-11-12.md)). On by default awaits
  the owner's look. On the designed maps a cut-off hunk alone still finds
  a crystal in about 2 s but arrives as a stream; aligning headings did not
  hold it together (dead end). In the Larder census (race 16 seeds) H keeps the
  planned gate (farm, wall beat idle and random) but rush stops winning and
  every hand scores lower; kept off by default for the owner's call.
  **On in the window's shape C since 2026-11-13** (0.05 alone, no hunger;
  the race world's default stays off): the food a dense mould eats on its
  crystals reaches walkers along the network, which breed where there is
  room, so the body visibly swells round the crystals it holds (Fork seed
  1, 5:00: 17.1% of the screen against 7.0%;
  [fed mould](../../Reports/fed-mould-2026-11-13/README.md)). The owner
  picked it in the blind A/B (11-13 02:39Z: "Definitely film 1").
  Fed packing (`fed_crowd`, a fed walker packs more to a cell) added
  walkers but not picture and was deleted 11-17 (dead ends). At the peak its 50,000 slots fill
  at most 34.8% of a map's open cells at scale 2 (a test holds it to
  half); inside the body 66-83% of walkers are boxed in (59-66% before).
  **Cut off from every crystal** (11-13), a part of it stays whole for
  75 s or more and then dies at once, as its shared energy runs down
  together (held ring cuts: 10 of 12 whole at 2:00 on the CPU; +75 s in
  the window). `BigParams::flow_loss` 0.05 (food fades as it travels; on
  the GPU too since 11-13, `eloss`) kills it in 35-50 s, still at once,
  and leaves C about 30% smaller; 0.2 shrinks C to a fifth. **Parked** (designer and integration, 11-14 00:35Z, cloud plan D2), then **deleted from the game 11-17** (the Enemy lane; [dead end](../../Reports/dead-ends.md)): the GPU engine's `eloss` and the `flow_loss` key are gone, and the CPU engine keeps the field only because `big.rs` is frozen until Milestone 2. Withering is the owner's pick for a cut-off piece.
  **`BigParams::wither`** (11-13, both engines, off in `BigParams`; **on
  at 0.01 in the window's shape C since 11-13 15:53Z**) makes a cut-off
  part thin steadily instead: news of food travels through the
  body two cells a step and each walker carries the last it heard; one
  with none for 5 s dies with chance 0.02 twice a second. A held ring cut
  leaves 81% of the piece at 10 s, 54% at 20 s and 9% at 60 s (never more
  than 21% gone in 5 s), and uncut C is the same to the walker on 4 of 4
  seeds. Withering on food income (C fell to 15-29k) and news kept only in
  cells (C 2-16% smaller) were rejected. Of a blind A/B/C of the three
  the owner picked withering, "still too fast", and asked for half the
  speed: at 0.01 a cut piece keeps 74% at 20 s, 41% at 45 s and 15% at
  90 s, and one cut of 12 lost 34% in 5 s as its pooled energy ran out
  ([fed mould, *A cut-off part withers*](../../Reports/fed-mould-2026-11-13/README.md)).
  `larder-world -- wither=0` plays C without it.
  **`BigParams::panic`** (11-13, both engines, off in `BigParams`; **on at
  2 in the window's shape C**, the owner's "act more like a scared animal
  ... It should be more reckless", no stronger attack): a walker with no
  news of food for the lag heads straight for the nearest squad unit
  within `panic_r` (in the game 5 dish cells past the gun's range,
  `Rules::panic_margin`, so 29 at 24 and moved by a range card; 20 when
  the range was 15), else the nearest crystal with food,
  creeping at `panic_creep` (0.5) of its pace for `panic_lean` (1.5 s,
  the tell) and then at twice it; it calms once it hears news. The creep
  came from the game designer's review of the last stand: a walker
  heading straight already moves 15 cells a second to a soldier's 10, so
  a lean at its own pace was a charge; at half pace the piece bunches and
  slides for about 3 s before it lands, against about 1.5 s, and uncut C
  is back within 0.13% of today on 4 of 4 seeds. A charge at a unit gives
  up after `panic_dash` (15 steps, 0.5 s) and creeps on; a run for a
  crystal keeps its bolt. On the retreat probe a unit that pulls back half
  a second late from 24 cells gets clear on 5 of 6 seeds (0 of 6 when the
  charge never gives up), and one that stands is caught on 5 of 6 either
  way. In the window four soldiers 34 cells
  from a cut piece were charged 5 s after the cut and shot it down,
  losing one; with none near, the piece pours into a crystal's lobe.
  Smoke scores unchanged; the window's farm squad has 30 soldiers at 2:30
  against 33 (bits its shots knock off charge it, and are shot). Those
  bits are slivers: on the CPU world (Fork, farm, seeds 1-2, 5:00) at
  most 16-24 walkers are scared at once, mostly alone, they make 4-6% of
  the squad's bites, and it loses 26 and 24 soldiers against 25 and 25,
  so no size floor. A bigger cut piece (163 walkers) charging four
  soldiers kills all four in 2 s (the last-stand film). A lean starting before the lag was rejected (uncut C 6% smaller on
  one seed); at the lag uncut C is within 2.9% on 4 of 4 seeds but has
  eaten from one crystal fewer on 3 of them ([fed mould, *A cut-off part panics*](../../Reports/fed-mould-2026-11-13/README.md);
  [films](https://claude.ai/artifact/SRxAj8nri2iGAsvE4DFGbP)).
  `larder-world -- panic=0` plays C without it.
- **Size barely follows food** (11-14, parked by the owner's 01:08Z
  ruling that they beat the game easily): at its cap C eats three times
  its upkeep, a crystal feeds about 9,400 walkers, so with all but one
  crystal emptied it holds 50,000 for two minutes and falls to 10,000 by
  six; with four kept it is at 47,000 at six minutes (seed 1,
  `examples/foodprobe.rs`; [fed mould, *Does its size follow*](../../Reports/fed-mould-2026-11-13/README.md)).
  In the run (11-21, the owner's planet 1) the slime's ceiling is its slots,
  twice its start, and one fully covered crystal of radius 20 pays the upkeep
  of about 25,000 walkers, so it refilled from 11,367 to its 28,640 ceiling in
  under 3 min; a big crystal pays a pump 6-9x the median one and feeds the
  slime about 3x ([slime regrowth](../../Reports/slime-regrowth-2026-11-21/README.md)).
  The one-body page's 25,000-walker films ran with one walker a cell off
  (corrected 11-12 17:10Z); the 5,000-walker game and the CPU numbers here
  are unaffected ([slime enemy review](../../Reports/slime-enemy-review-2026-11-12.md)).
- Growth's numbers are per fine step, so the race start holds at the
  game's scale 2 but not on the 2048 x 1280 GPU world (scale 8): there it
  stays a knot at home, and with trail sensors 36 fine cells out it touches
  20 of 22 crystals in 12 game minutes but joins few with thick tubes (one
  seed; [food tubes](../../Reports/food-tubes-2026-11-11.md), *For the GPU
  world*). Without growth the small start still makes tubes (3 seeds).
- With [the life cycle](life-cycle.md) on, only ordinary walkers pay
  upkeep, starve, divide and share energy; a spore or a dormant walker
  keeps its energy until it lands or wakes, and a struck walker frees its
  slot for a birth. Should sleeping cost upkeep? Untested in play.
- Moving slime as a body (lab branch only, 2026-11-18): marchers on a raid
  or a walk to food read no trail, so they cross the map as single walkers.
  A tether on marchers alone (no step into a cell touching fewer than 2
  others) cut loose walkers on planet 1 from 365 to 114 as raid 1 left and
  kept the body one piece, but kept raid 1 at home (41 raid kills against
  379; tighter tethers the same), since a raid leaves as a one-wide trickle;
  breakaways walk as blobs. Waiting for the crowd left the raid spread
  ([one body, lab](../../Reports/lab-body-2026-11-18/README.md)). In the
  game since 11-18 a speck is tethered (`Settings::tether`, `run::TETHER`
  2; GPU only): a scared walker on its own way out (a speck, a cut-off
  walker making for food), not raiding, not charging a unit and not a
  lump's member, steps only into a cell whose 8 neighbours, its own aside,
  hold 2 walkers, else it is blocked there as at a wall. On planet 1 of
  run seed 1 the walkers seen alone fell from 381 to 284 a frame over the
  first 20 s (pumps hand) and from 257 to 166 from 0:20 to 0:40 (greedy
  hand; 179 at a tether of 3). Raids march as one lump instead
  ([raid march](../../Reports/raid-march-2026-11-18/README.md)).

## The run's ceiling (2026-11-21)

The slime eats without emptying a crystal, and its size follows the
crystal it covers (2026-11-21, the thread "Make the slime a
more interesting enemy"; the owner, 06:30Z: "crystals never run out from
eating or pumping, and only your squad can empty one by draining it ...
this 100%", and his pick of option 1 at 06:34Z). On the GPU only (no CPU
twin):

- `crystal_keep` (`run::enemy_keys`): a walker still takes its share but
  the cell keeps its charge; `pilesum` sums what was eaten into each pile's
  word 7, so the surge meter keeps its clock (planet 1, run seeds 1-3,
  greedy: first surge at 41-55 s against 43-58 s before; the slime eats
  2.4-3.0 food/s against 2.3-2.7).
- The ceiling (`Rules::ceiling`, `larder_world/ceiling.rs`; `run::CEILING`
  12 on every planet): once a game second, the charge left in the crystals
  it **holds** (walkers on at least a tenth of a crystal's cells,
  `pilesum`'s word 8 against word 2, smoothed over 5 s crystal by crystal)
  times its walkers a unit of held charge at landing, at least 12 walkers a
  held cell, times `Rules::ceiling_grow` (1.5, 11-22); never over 3
  times its landing walkers or its slots. So it starts under a ceiling
  half again its landing size, rises as it takes crystals and falls as
  the squad drains or clears one. Over it no walker is born (species 0's birth
  cap, the engine's `CEIL`) and its upkeep rises to 3 times at 20% over.
  A ceiling that falls under the slime is set at most 5% under its size
  each second, so it shrinks over tens of seconds: with the whole fall at
  once, upkeep x3 starved its off-crystal body together (planet 3, seed 1,
  36,683 walkers at 0:40 to 16,224 at 0:50).
- Since 2026-11-30 (`Rules::ceiling_share`, `run::CEILING_SHARE` 0.75; the
  owner's card "Each crystal grows it") the roof needs three quarters of
  the planet's charge as it landed, not the landing charge times
  `ceiling_grow`, so every crystal it takes or loses moves the ceiling; at
  least its landing size on the crystals it landed on. On planet 2 (run
  1796057728) its ceiling at landing is 1.74 times its size, against 2.6
  ([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md),
  *Controls and the first build*).
- Since 2026-11-27 a crystal the squad does not guard (no live soldier
  within gun range of its rim, no squad building on it) needs at most
  0.5% of the slime's walkers covering it to be taken, 0.25% to be kept,
  at least 8 cells (`CEILING_HELD_SLIME`). His step 2 Sprawler, shot from
  25,500 to 3,500, could not cover a tenth of its home crystal again with
  the map to itself, so its ceiling stayed at its small crystals and it
  starved when he drained one; on the software GPU the same planet keeps
  its home and grows back
  ([playtest](../../Reports/playtest-2026-11-27/README.md); its round 2,
  tougher slime and sooner mini-bosses, leaves this rule as it is).
- Since 2026-12-01 (`Rules::ceiling_keep` 8, Scott's yes at 04:11Z) an
  unguarded crystal the slime holds is kept while 8 of its cells are
  covered, however thin it spreads; once the squad has stood guard 5 s in
  a row (`CEILING_GUARD_HOLD`) the 5% applies again. The 0.25% share never
  kept a big slime's crystal (83 cells at 33,000 walkers, over the 47 its
  939-cell home needed): left alone on planet 2 of run 1796057733 (hard
  pip) it thinned its home crystal to 47 cells and let it go at 1:17, its
  ceiling fell under it (52,927 to 31,588 against 33,250), births stopped
  and upkeep rose x1.53 (every draw alike: runs part only after their
  first still). At 10:00 today's slime had 47 walkers, 25,200, 25,900,
  30,100 and 33,100 in five draws; with the fix, paired with the first
  and fourth, 34,400 and 52,400, holding 9 crystals, upkeep never raised.
  It still thins to about 21,000 at 5:00 to 7:00, living along the map's
  edges, which is the behaviour work's
  ([food flow](../../Reports/food-flow-exploration-2026-11-30/README.md),
  *The ceiling's collapse*). The keep rule cannot hold a crystal the slime
  walks off entirely: on run 1796057729 (hard pip) main with the fix left
  its two big crystals for a handful of covered cells after 5:00, let them
  go and shrank to 33,714 on upkeep x1.53, while the behaviour plan's part
  two (lost crystals smell full) on the same map grew to 60,357
  ([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md),
  *Part two again*). The keep census (60 paired games on the 1070, 12-01)
  found no change on seven slime types and on the Sprawler a mixed one:
  seed 42 and planet 2 maps 3 and 6 rescued, map 1 down within its own
  swing, map 2 and seeds 40/41 lost in both arms (12 bigger, 17 smaller,
  p 0.46; [food flow](../../Reports/food-flow-exploration-2026-11-30/README.md),
  *The ceiling's collapse*).
- Since 2026-12-01 an unguarded crystal the slime does not hold is taken
  at 40 covered cells at most (`CEILING_UNGUARDED_MOST`; 20 to keep with
  `ceiling_keep` 0), however big the slime: at 60,000 walkers the 0.5%
  share had asked 300 cells, so threads crossing a big crystal never took
  it. It landed with the behaviour plan's part two (lost crystals smell
  full, *scent and trail*); with it the slime held more crystals on 17 of
  22 paired games and was the same size
  ([behaviour plan](../../Reports/slime-behaviour-plan-2026-11-30/README.md),
  *Part two again*).
- Regrowth (2026-11-29, the owner's ask for curves after a quarter to
  nine tenths killed; run seed 1, planets 1-4, the squad on hold fire,
  `LARDER_CULL`): every planet's ceiling was its slots, twice its landing,
  reached at 3:20, 1:21, 3:42 and 5:54. At the ceiling its walkers bank
  energy they cannot bud with, so a 25% cut was back to 90% in 2-35 s
  (planet 1, 8 s); 50% took 0:37-2:35, 75% 1:30-4:30, 90% 3:12 (planet 1)
  and 5:46 (planet 4). Planet 2 never came back from 90% (2,075 walkers
  could not hold a crystal the standing squad guarded, and starved);
  planet 3 lost crystals and sat at about 70%. His play logs (75 games,
  11-18 to 11-29) had the slime within 10% of twice its landing for 48 of
  526 minutes, almost all on planets 1-2
  ([page](../../Reports/slime-regrowth-2026-11-29/index.html)).
- Cuts stick (2026-11-29, the owner's card "Both: cuts stick, max to 3x"):
  under its ceiling the slime's birth cap is at most `Rules::ceiling_pace`
  (0.5%) over its living walkers a second, and in a step with more parents
  ready to bud than room each buds with chance room / ready (the engine's
  `wstat[15]`); its slots are 3 times its landing and `run::CEILING_GROW`
  2. Same runs: a quarter cut back to 90% in 1:41 (planet 3) and 2:43
  (planet 1), was 0:34 and 0:08; half cut on planet 1 at 89% 4:21 later
  (was 0:58); the most 3 times the landing on all four, 90% of it at
  11:20, 11:32, 17:19 and 29:54; 1.8 times the landing 1-2.5 min later
  than before (planet 1 5:21, was 3:20). Rejected: a cap on each walker's
  energy (the card's wording), as the fed swell draws it; a flat bud
  chance at the pace, which starved every planet's slime from its
  landing ([page](../../Reports/slime-regrowth-2026-11-29/after.html)).
- Measured 11-22 (run seeds, greedy, software GPU): planet 3 seeds 2 and 3
  hold within 4% of their landing (41,022 and 34,718) to 1:20, where the
  first cut had them at 12,000-15,000 by 0:45; seed 1's squad takes a
  crystal that held 45% of the slime's charge at 0:30 and it falls 38,074
  to 35,370 by 1:00, then to 13,064 by 1:30 as its cut-off body starves,
  with strikers from 1:08 (the ceiling off: 37,031 at 1:00, 18,130 at 1:30,
  strikers from 1:27). Planet 1, idle squad, seed 1, its most covered
  crystal (60% of its held charge) emptied at 1:00: the ceiling fell from
  its 26,239 slots, the slime from 15,170 to 13,503 by 1:30 and held there.
- `ceiling_grow` 1.5 (2026-11-22, the thread "Set difficulty between
  last two playtests"): the owner found his 11-22 run (#659's ceiling,
  growth 1) "so much easier" than 11-21's (no ceiling, slots at twice the
  landing) and asked for in between. His logs: 11-21 the slime regrew to
  about twice its landing in 3-4 min (planet 1 14k to 28k, planet 2 13k
  to 26k) and planets took 11-21 min; 11-22 it never passed its landing
  and planets fell in 4:40-8:19 (planets 2-4 also starved 35-40% in the
  first 90 s, #659's start, fixed by #690). On his 11-22 maps (run
  1795319574, greedy, software GPU), planet 1's slime at 8:00: 14,699 at
  growth 1, 17,532 at 1.5, 17,487 on the 11-21 build (ff87786); planets 2
  and 3 matched to 2:00 in all three (planet 2's map starves to about
  5,000 by 1:00 on the 11-21 build too; planet 3 takes 7 crystals and
  meets its slots either way). At 1.5 it still stops at half again its
  landing where the 11-21 game went on to twice.
  In the run it is a row by planet (`run::CEILING_GROW`, every planet 1.5
  since 11-22). Open: Squad's #708 (free fire shoots what is near first)
  made planet 1 easier in the gun lab; if the owner's next planet 1 log
  with #708 and 1.5 still reads easy, Direction's plan is planet 1's row
  alone to about 2.
- The first cut (#659) used the crystal *cells* its walkers covered times
  its walkers a covered cell at landing (at most 25). Planet 3's Trunk
  landed at 32 a cell, or spread off its crystal (1,856 covered cells to
  1,242 by 0:24), so its ceiling sat under its size from the start and
  upkeep x3 took it from about 40,000 to 12,000-15,000 by 0:45, which set
  off its strikers with no cut (11-22, the exit test 4 recheck). Replaced
  by the held crystals above.
- Measured on planet 1, run seeds 1-3, greedy: the sizes at 1:00, 2:00
  and 3:00 are within 5% of before on 8 of 9 (seed 1 at 2:00 +19%, a
  fight's swing). Idle squad, seed 1, its most covered crystal (1,195 of
  2,217 cells) emptied at 2:00 (headless `LARDER_DRAIN=120`): the ceiling
  fell from its 26,239 slots to 14,365, the slime from 17,107 to 15,805 by
  2:50, then spread over more crystal and held 16,369 at 4:00 against
  19,902 before the change; with the ceiling's births stop alone (upkeep
  x1) 17,419.
- Rejected: the upkeep raised all the time (x2 cut the slime at 1:00 by
  29%, x3 by 52%: at landing most of it is off its crystal on its start
  energy), and the ceiling floored at the landing walkers (a slime holding
  any crystal at all regrew to its landing size).
- End cards before and after ([report](../../Reports/slime-ceiling-2026-11-21/README.md)): a 7-minute greedy game matches; with its only crystal emptied at 3:00 the slime is 2.7k at 4:00 against 5.2k before.

## Sources

- [growth](../../Reports/growth-2026-11-11.md), all sections.
- [mould shape](../../Reports/mould-shape-2026-11-11.md), grass and crystals, size on crystals.
- [Larder World roadmap](../../Reports/larder-world-roadmap-2026-11-11.md), W0.
- [food tubes](../../Reports/food-tubes-2026-11-11.md): the race start joins crystals with tubes.
- [food flow](../../Reports/food-flow-exploration-2026-11-30/README.md): springs in the GPU engine on planet 2, the review, ten designs.
- [one body, lab](../../Reports/lab-body-2026-11-18/README.md): a tether on marching walkers, results and recommendation.
