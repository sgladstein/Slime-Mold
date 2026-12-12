# Wildlife that plays: tier A built, and the restored ideas (2026-12-11)

Scott, 2026-12-11 21:37Z: "explore the wildlife and how they can feel more
interactive in the game". His answer to the ranked ideas, 21:42Z: "All tier
A ideas. Write a detailed plan. run an adversarial review and then
implement". At 22:45Z, on the review's cuts: "You cut a bunch of ideas
because they would look wrong. Is there not a way to make them look right?
I don't understand why a fish couldn't swim in slack, water ... and why you
couldn't make a good looking shell that crossed the river". At 22:49Z, on
the fish: "That doesn't sound realistic for how a fish should swim in still
or moving water right".

The ideas, the plan and the review are a Claude doc:
[Wildlife that plays: ideas for interaction](https://claude.ai/artifact/Up9Z1bGX1de5DK3uHqkCFm)
(the review's table is kept here under *Review*). Films: see *Films*.

**Answer.** The animals now answer the game: the slime's wave, fire, the
live grass, hills, water and the squad's walls. All of it is still a
picture: no game rule, bot or replay reads an animal, so play and replays
are unchanged. On by default.

## What is built

| Idea | What the animals read | What you see |
|---|---|---|
| Animals sense the wave | the front's fields (muster, call, mass: `Engine::germ_block` 6-8) and its readout (`World::front_now`) | birds burst from crowns where the body fires or holders gather, with a wing clatter, and the two roosts nearest a launch hear it and go up; herds bolt away, uphill; herds within 120 cells lift heads and face a muster ripening fast; fish dart from a launch at the bank |
| Hills and rivers | the land's height (`BigDish::elev`), water, current, deep water | herds slow uphill; herds walk to the water to drink every 3-5 minutes; herds wade across shallow fords one at a time; fish swim in still water; roosts prefer higher crowns |
| What the squad makes | walls, turrets, shots, the squad's track, live plants (`plant_block` 2), fire heat (`plant_block` 4) | birds sit on quiet walls and leave at a shot; herds graze the live grass and leave burnt ground; fire puts herds and roosts to flight; herds trail a moving squad at 55 cells and watch it |
| Birds circle over hidden slime | the slime under a roost's own crown | a roost the hidden slime puts up circles its crown once or twice before leaving |

How each reads the game: the front's and plants' fields are async GPU copies
(`SlimeEye::ask_from`), mapped and summed on a worker thread (`Senses`):
muster and call at 1 Hz on a planet with a front, mass only while the front
holds, fire heat at 1 Hz only while fire burns, plants every 10 s. Never
`World::mould_grid` (the 12-08 rule).

## Restored so they look right (22:45Z and 22:49Z)

- **Fish in still water.** A fish in a current faces upstream and holds its
  lie, as before. With no current, it swims where it points, in beat and
  glide: a few quick tail beats up to 2.6-3.6 cells a second, a coast that
  slows, turns as gentle curves; now and then a hover with a slow turn on
  the spot. The tail beats hard on the stroke and sculls in the glide. Its
  shoal keeps loosely together in the shallows. Test: along the heading in
  over 9 of 10 moving frames, under a tenth of four-second spans still.
- **Fords.** Found from the map: water at most 7 cells across (a shell is
  2-3.5), current at most level 4 of 7, not deep, no stone, open bank 5
  cells deep on both sides, 16 cells apart. A calm herd with a ford within
  90 cells' walk walks there round rock and water (`walk_from`), pauses at
  the edge, and wades across one at a time at 1.2 cells a second, then
  grazes on the far side; 2-5 minutes later it may cross again. Drawn
  wading (`view.wgsl` `animal_whole`, `Marks::animal` bits 24-31 and
  10-15): legs hidden, its shadow mostly gone, the shell's rim under the lit
  water with a bright waterline, the shell darker with a glint, drying over
  about 8 s. Each wader presses the water's ripple field as a soldier does
  (`View::set_waders`), so its wake is the water's own ripples.
- **Herds trailing the squad.** A calm herd 50-110 cells from a squad on the
  move follows its track for 20-40 s, walking where the squad was 8-20 s
  ago, and stops 55 cells from any soldier to watch it. A shot near it,
  slime, the front or fire ends it.
- **Fish and the wave**: a launch or holders at the bank put a shoal to a
  dart along the water. **Ridge roosts**: a crown 8 cells up the slope is
  worth 25 cells more flight.

Counts, seed 1, planets 1-8 (fords; fish in still water): 0; 0, 0; 0, 7; 6,
25; 13-19, 2; 0, 1; 0, 2; 5, 5; 30. Planets 1 and 2 have no fish water in
reach.

## Review

An adversarial review read the plan against the code before the build and
found four blocking faults; the build follows its fixes:

| Plan as written | Finding | Built instead |
|---|---|---|
| "Marching" from the call and go fields | the call is only the firing ripple (0.5-3 s); go lives only on the hold ring | three stirs: launch (call), hold (holders 25+ in a square), lunge (the game's front readout) |
| Flush within 70 cells of a stir | the hold ring sits about 58 cells from the nearest soldier, so animals would be driven into the squad | within 28 cells, fading, only animals at least as far from the squad as the stir; flight lines keep 45 from soldiers |
| Strengths 0.8 and 1 | birds take off only over 1.0 | each kind has its own weight |
| Copy seven fields twice a second | 1.6 MB a copy on planet 1, 16 MB on planet 8, on the main thread | the rates above, mapped on workers |
| Ripening muster frightens all | true half the game on the Drifter | herds only lift heads, at a fast rise (0.8+, +0.03 in 10 s) |
| Clatter on every flush | gunfire flushes in every fight | only slime or front flushes, one every 3 s at most |
| Circle 2-3 tight laps | a bird at 40 cells/s cannot turn tighter than about 14 | 1-2 loose passes, radius 18-25 |
| Drink from 80 cells every 90-180 s | herds would commute half their lives | banks within 40 by passable ground, every 3-5 minutes |
| Perch on walls and turrets | specks burst over every assault; a bird on a turret is drawn under it | walls only, quiet ones |

## Found in the films (12-12)

On planet 1 (seed 1, greedy) no herd ever lifted its head and no bird left
a crown for the wave: the nearest grazer sat 75-127 cells from the
muster's top square all game (herds keep off the slime, and the muster
sits in its heart), and the nearest roost 100-280 cells from where the
body launched; planet 2 the same (75-127). The 50-cell heads-up and the
28-cell stir never reached an animal. Now a herd lifts its head for a
muster ripening within 120 cells, and a fresh launch is heard: the two
nearest roosts within 150 cells go up away from it, with the clatter
(skipping any nearer the squad than the launch, as the stirs do). On the
same seed: heads up in 6-12 grazers from 105 s to the wave at 157 s, and
two flocks up at the launch.

The review's three "would look wrong" cuts and two "unseen" cuts were
restored at Scott's ask (above). Found while building them: a herd could
not get past members already over (their spacing held the wader in the
water; each side of a crossing now keeps to its own), and a bird landing on
a wall could settle a cell off it (now it alights on the wall).

## Cost

Unit tests: 21 in `world::fauna` (13 new for tier A, the restored ideas and the heard launch).
Cloud CPU (not timing), planet 1, seed 1, greedy, 640x400 at zoom 6, the
build before tier A and after it run side by side: stepping and drawing the
animals 0.75 / 1.05 / 0.87 ms a frame mean before over each 50-second span to
150 s, 0.88 / 1.28 / 1.07 after (+0.13 to +0.23 ms). The worst frame in a span
was 6-8 ms before and 6-14 ms after with other jobs on the 4 cores, so those
are the machine. On the 1070 (Engine, planet 1, 4K, detail 50, two runs
each): frame p50 17.84/18.10 to 18.10/18.18 ms, p95 18.81/19.13 to
19.16/19.27, about +0.17 ms against a run spread of 0.3, within noise; CPU
prepare and step unchanged, no new hitches
(`obs/frame-night-2026-12-11/table.md` section e). Making the animals: 60-110 ms on
a worker thread (planets 1-8, seed 1).

## Films

Page: https://claude.ai/artifact/YSGFSvgkwzAQet9ysvaRKn (copy in `page/`).
Planet 1, seed 1, greedy, the same game before (main at 128a10d) and after:
a herd at the wood's edge stands facing the slime from 2:20 to the wave at
2:37 (11-12 heads up; before, a few grazers graze on), and at the launch two
flocks, 19 birds, leave their crowns (before none). Planet 4: a herd wades a
ford one at a time (zoom 12, 1:20-1:50) and a shoal cruises a still pool
(zoom 12, 0:20-0:35). Herds trailing the squad were filmed but did not read:
the greedy bot's squad rarely leaves a herd calm, and the squad is off screen
when the herd follows; not shown.

## Not built

Tier B (the game's rules reading animals: slime eating grazers, herds
drawing the front, trodden grass as firebreaks) and tier C (cards) wait on
Scott; tier B needs the animals in the game's fixed step and a deterministic
slime read, not the window's.
