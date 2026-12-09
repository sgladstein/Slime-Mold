# Wildlife on the planets: an exploration (2026-12-05)

Scott, 2026-12-05 01:58Z: "I don't know if it's worth it given the difficulty
in making it actually look good and a poor implementation will be worse than
no implementation, but let's consider adding fauna in addition to our Flora."
01:58Z: "Make the wildlife effort extra".

No game change. Three candidates were mocked up in motion on real game films
of the flora contest's joint stack (branch `claude/project-thread-hy26hm` at
a0ed565e: team B's placement, team A's understory, team C's crowns), and an
Endless wave. Page: [Wildlife on the Planets](https://claude.ai/artifact/F6YWUWcbLZ2FcGucdtjckd); source in `page/`.

## In the game (2026-12-08)

Scott's card, 12-08 20:42Z: "All three at once": grazers, birds and fish
built into the game together, on by default; the slime only frightens them
(eating them stays his and Enemy's call). Branch
`claude/project-thread-n651e0`.

- `src/world/fauna.rs`: the round 2 mock-up (`raw/fauna.py`) ported rule
  for rule, the reviewed numbers kept. Herds sized by each planet's open
  grass (one per 6,000 cells, at most 16), ground flocks by grass (one per
  9,000), roosts by its big crowns (one per five, at most 32). No animals
  in the caves or the core. Seeded from the map, so a map gets the same
  animals each time. Eight tests.
- `src/bin/larder-world/wildlife.rs`: fed each drawn frame from what the
  game shows (soldiers, shots, bullets, burnt trees, walls), stepped by game
  time. The slime comes from the animals' own copy of the engine's walkers
  a cell, taken twice a game second and read when the GPU gets to it (never
  waited for, never through `World::mould_grid`, so nothing the rules read
  changes). Nothing in the game reads the animals.
- Drawn as `Shape::Animal` marks (`marks.rs`, `view.wgsl` `animal_at`): ground
  animals under the squad, the leaves and the slime's film laid back over
  them; a flying bird is two marks, its shadow under the squad and its body
  over everything. Only animals on screen are drawn.
- Counts at landing, seed 1 (grazers / birds / fish): planet 1 28/141/37,
  2 (barrens) 5/66/0, 3 84/278/16, 4 52/286/19, 5 (jungle) 103/406/65,
  6 (highlands) 23/291/0, caves and core none; Endless seed 1 45/214/50.
- Cost (cloud CPU): 0.2-0.4 ms a frame mean, at most 3 ms on a frame
  that reads the slime; making a planet's animals 14-56 ms once.
- GTX 1070 (Engine and tools, 12-09, 4K detail 50, same exe with
  `LARDER_WILDLIFE=0` against on, 2 rounds; raw logs on curve-out
  `reports/2026-12-09/perf-1070-wildlife/`): view +0.06 ms (planet 4 zoom
  6), +0.25 (planet 4 zoom 12), +0.26 (planet 5 zoom 6); frame p50 +0.35
  to +0.54 ms, p95 +0.7 to +2.6 ms. CPU 0.25 ms a frame on planet 4 and
  0.45 on planet 5, at most 2.4 and 3.5 ms; the first frame 47 and 73 ms.
  The spikes were the slime read (summing and indexing it, 2-5 ms twice a
  game second on planet 5) and making the animals: both now run on worker
  threads (`wildlife.rs` `Makings`, `Fauna::look`/`see`). Cloud CPU after:
  planet 5 0.24-0.27 ms a frame (was 0.49), at most 1.0-1.4 ms (was 3-5). `LARDER_WILDLIFE=0` turns them off for the 1070's A/B;
  `LARDER_WILDLIFE_LOG=1` prints counts and cost, `LARDER_WILDLIFE_DUMP=FILE`
  each frame's animals.
- An adversarial review of the build (agent, with films and dumps) found,
  and the build fixed:
  - the animals blind to the slime in ordinary play (the world holds a
    slime grid only at the square some rule last asked for, often none), so
    herds grazed on it and roosts sat in its trees;
  - flying birds' shadows cutting bird-shaped holes in soldiers and
    buildings (one mark claims each pixel);
  - every animal on the map pushed as a mark each frame;
  - a flushed ground flock never feeding on the ground again (the mock-up
    ran 20 s);
  - calm flights crossing the squad;
  - foragers and landing birds popping at a crown's edge.
- Clips, on the page's first section: `page/clips/game-z6.mp4` (zoom 6,
  game seconds 4-15), `game-z6-off.mp4` (the same with `LARDER_WILDLIFE=0`),
  `game-z12.mp4` (zoom 12 on the lower herd and flock, 3-11 s),
  `game-fish.mp4` (zoom 12 by the reeds, 5-10 s); planet 4 seed 1,
  `hand=hold@410,125,20,350,115`.

## Answer

**After round 2** (below): Scott's favourite is the shell grazers; fish and
birds were fixed after his notes, and four adversarial reviews in turn, each
on the last one's fixes, plus a short fifth to confirm. If he asks for
a build, grazers and birds go first, with the slime only frightening grazers
at first (eating them is a balance change for Enemy and his call), fish
third. The round 1 answer follows.

**Worth doing, birds first, and only birds until he has seen them in play.**
Of the three, the roosting flocks read at zoom 6 with no explanation (a
grove goes up as the squad or a wave comes near, the flock wheels and
settles in a quieter crown), they cost the least, they change no slime rule,
and they carry information the screen does not show today (crowns have
covered slime whole since 12-04). River fish are a cheap second that only
reads from zoom 12 and in the shallows. Shell grazers read well but are the
one candidate that could make the game worse: they look like bugs at zoom 6,
and their real tie (the slime eats them) feeds the slime, which is a balance
change for the Enemy lane. Insects and deer-like grazers were tried and are
not good enough (below). All three at once is too busy: birds the gunfire
lifts cross the fight as pale specks round the squad, so a build keeps roosts
near a fight small and sends flocks away from the guns.

## Round 2: after his notes (12-05 04:00Z)

Scott, 04:00Z: "Shell grazers are my favorite so far. The fish need work;
they look like they are swimming upstairs but are facing downstream; they
are too visible; needs to be better. The birds also needs to behave more
respectfully. Review, make your fixes and once you are satisfied with them
all, run an adversarial review agent". "Respectfully" was read as
"realistically". Page: the same link, with a round 2 section first and the
round 1 films kept as a toggle.

**Fish.** The cause of the backwards fish was the mock-up's own guess at the
current (across the shore-distance gradient, signed by height), which ran
against the game's current on 92% of the valley film's moving water; the
fish drifted with it and pointed along it. `raw/flow.py` now ports
`look::river_flow` (second moments over a 56-cell box for the axis,
widest-first growth for the way, each water body turned to the map's
majority; it reproduces the function's unit test), and the ripples in the
films slide 108 degrees where the port says 112.5. A fish points the way it
swims through the water, its speed over the bed less the current, so one
holding still in the current faces upstream and one slipping back drifts tail
first, as real fish do. Counted once a second over both films, 273 of 280
fish not darting face upstream; the other 7 are dropping back down the bank,
which a fish does by turning and swimming down faster than the water. Too visible: a fish is now drawn in the
water's own colour under it, darker (x0.55) and a touch greener, with a
shadow on the bed a cell down the light; they keep to the near shallows (1.3
to 3 cells from the bank) and fade out by 6, and are masked to open water, so
nothing is drawn over a bank or a stone. The body is slim with a forked tail,
its colour taken from the water round it (blurred, so passing surface streaks
do not make it blink). At zoom 12 they read; at zoom 6 they are 12 to 17 px
long and a few shades darker than the water, seen mostly when they dart.

**Birds.** Round 1 tethered a flushed flock to where it rose and wheeled it
there, so flocks circled back over the fight, and any flock passing a roost
flushed it. Now a roost flushes on its own fear (dense slime near it,
soldiers, or a rifle volley within 45 cells), the alarm reaches only its own
flock, and the flock leaves on the nearest line away from the fright whose
first 40 cells keep 15 cells from every soldier, flies on fast and fairly
straight (34 to 40 cells a second; soldiers walk about 20; banking at most
3.2 radians a second), and drops into a quiet crown 50 to 200 cells away,
ahead of it, with no soldier within 45 and little slime, or leaves the
view. A landing is given up if soldiers come near the crown. Flight is
bounding, as small birds fly: 3 to 5 wingbeats at 5 to 7 a second, then the
wings folded for 0.3 to 0.6 s. What is on the ground frightens a bird less the
higher it flies. Colours are dark brown-grey (pale wings read as moths).
Ground flocks face where they hop, turn smoothly (a third of a second for an
about-face), peck in bouts, keep 1.6 cells apart and keep off crystals. Slime
a few cells off flushes a bird on the ground (more than 12 walkers within 5
cells), not only a mass of it within 14. When calm, two to four birds of a
roost now and then fly to another crown 15 to 70 cells off, so short flights
and landings show before anything frightens them. That crown is in the middle
of the view (`CALM_BOX`, staging), 45 cells from every soldier and off the
squad's next five seconds of path, and a flock picks the crown landed in
least, so landings spread. Ground flocks start 22 cells from the squad and 18
from each other; birds land and hop 1.6 cells apart (a body is about 1.3
cells long). A flying bird spans about one and a half body lengths (half a
soldier's width). The Endless film sets the first calm flight earlier
(`CALM_FIRST=4,8`; its one roost in view is frightened at 12.8 s).

**Grazers.** Unchanged in look and grazing. They now start on open grass
at least 4 cells from a crown, 10 from a crystal, out of the HUD's bands and
40 cells from the squad's start, each clear of slime; crystals are obstacles.
Under a crown the frame's own leaves are drawn back over them, from a mask
traced from the leaf colours (`raw/leafmask.py`), so the edge of the leaves
covers a grazer as it walks in; no fade. Fleeing, each grazer picks its own
line twice a second: away from the squad, not toward the slime, clear of
water, rock and crystals, of every line from a soldier to each piece of slime
in its reach and to the nearest drop of slime (auto-aim shoots the nearest
walker), of the bolts in the air (`raw/tracers.py` finds them in the frame)
and of the 25 cells ahead of each bolt's head. Each runs at its own pace (12
to 15 cells a second), a few degrees off the herd's heading, and starts 0.08
to 0.48 s after the alarm, so the herd scatters rather than moving as a block.
They fear slime within 12 cells, bolt from it within 6, and never step onto
a walker. A running shell still brushes a drawn droplet for 0.1 to 0.2 s a
few times: the walker dump is sparse and jitters while the drawn droplet is
wider, and three ways of keeping off the drawn droplet were tried and dropped
(refusing the step froze running grazers; turning round it, or a push away
from it, steered the herd nearer the bolts). The frame's bolts, soldiers and
leaves are drawn back over them. The A films' herd is set at 352,144 by hand
(`HERD_AT`) so it is in the squad's path.

**Shadows** now fall down and to the right, as the game's light
(`LIGHT` in `view.wgsl`) casts the trees' shadows in the same frames. Rounds 1
and 2a had them 69 degrees off.

### The adversarial review

A separate agent was given the films, the frames, the dumps and `fauna.py`,
told the bar (Scott's notes and "a poor implementation will be worse than no
implementation") and asked to find what is wrong, measuring rather than
eyeballing. On the first round 2 version it found, and each was checked
before fixing:

- Fish: invisible at zoom 6 and paler than this river; frozen (1 to 5 px of
  motion in 10 s); a dart ran into the mid-river boulder and the fish slid
  back tail first; slow pivots after a dart; 97% of visible fish-frames faced
  upstream (the fix worked).
- Birds: perched birds drawn on top of crowns after a hop (a bug); flocks
  flew through the fight (gunfire fear had no direction); flying birds were
  frightened by the slime below them; moth-like (pale, 1.4 wingbeats a
  second, little gliding); shadows the wrong way; ground flocks spun (the
  head followed a timer) and overlapped.
- Grazers: the look and gait hold up (4.5% of moving frames sideways, no foot
  sliding), but one herd started under crowns as faint ghosts and one walked
  over a crystal.
- Staging: the animals are placed from the film's future (where the squad
  walks and the slime arrives). This was disclosed and stays: in a game they
  would be spread by the ecology.
- Cost notes for a real build: a crown mask, not a scan of every tree per
  bird; the slime count from a summed table read back once a game second.

All of it is fixed above. A second review ran on the fixed films with the
same brief. It confirmed 10 of the 13 fixed by measurement and passed the
grazers, and failed fish and birds on: birds pecking on for 2.2 s with slime
landing among them; no landing ever on screen and nothing flying before a
fright; pigeon-sized, slowish birds; one-frame about-faces on the ground; a
ground flock at a crystal's edge; fish blinking as surface streaks passed (one
pixel's colour); a 1.2 to 1.5 s pivot after a downstream dart; a leaf-shaped
body; the flank flash never firing; the herd running down the fire lane and
drawn over tracers; grazers popping under crowns. All were fixed and
re-measured with its own scripts (the flock now lifts within half a second of
the blobs). Its one standing point is a judgement call: fish at zoom 6 are
hard to see in a still, which is what he asked for after round 1.

A third review (same brief, the second's scripts) passed the fish's heading
and the bird flushes and found: the herd within 2 px of a tracer; grazers
popping at a crown's edge (a fade over a 0.92 r circle); calm landings off the
page in R and all at one crown in A; a fish facing downstream for over a
second as it dropped back; a dark ring where the frame was pasted back over
an animal; ground flocks slow to flush and stacked. Fixes: lanes from each
soldier to each slime piece in reach plus the bolts seen in the frame
(`raw/tracers.py`); leaves traced from the frame's colours (`raw/leafmask.py`)
and drawn back over animals; a calm-landing box (`CALM_BOX`) and least-used
crowns; a turn before dropping back; the paste mask fixed; flush on slime
within 3.7 cells, 1.6-cell spacing.

A fourth review confirmed the fish and the paste fixed and found what the
fixes broke: the herd ran over a droplet being shot; it fled as a rigid
block (all at the 14 c/s cap, headings within 6 degrees); A's ground flock
was placed inside a soldier's reach and flew at frame 0; the sky before the
fight was busy (up to 16 birds) because calm flights aimed at crowns on the
squad's path; the crown circle erased a fish 1 cell outside the leaves.
Fixes: a lane to the nearest slime cell of any size (auto-aim) and 25 cells
ahead of each bolt's head; per-grazer pace, heading offset and start delay;
ground flocks 22 cells from soldiers and 18 from each other; calm targets 45
cells from soldiers and off the squad's next 5 s of path; the leaf mask for
fish too.

A fifth, short review checked the final films against the fourth's list
(`/tmp`-only scripts; its report is summarised here). Fish ready; birds ready
(0 stacked pairs, no hovering, at most 3 birds up before the fight against 16;
6 of 9 of A's calm landings at one crown near the bottom edge). Grazers: the
block is gone, but a rule added late to keep shells off droplets as drawn
froze running grazers for up to 0.5 s; it was dropped (see Grazers above),
and the films were rendered again without it.

## How the mock-ups were made

- **Films.** `larder-world` on software Vulkan with a sidecar hook
  (`raw/fauna-dump.patch`, not in `src/`): at each near picture it writes the
  camera, the soldiers, and the walkers a dish cell (the look buffer's byte
  1); once a film, the dish's water, rock, height, plants and tree words.
  - A: valley planet 4 seed 1, `hand=hold@410,125,20,350,115`, zoom 6
    centred 360,110, game seconds 10-30 at 15 a second (the squad walks
    to the river, crosses at 20 s and fights the slime's tendril).
  - B: the same at zoom 12 centred 392,124, 12-25 s.
  - R: Endless seed 1, `hand=idle`, zoom 6 centred 200,185, 56-78 s (wave 1
    comes in from the lower right at about 63 s). The Endless map is its own map, not
    the ecology stack.
- **Animals.** `raw/fauna.py` steps every animal at 30 a second, reading
  only those data (the game frames held two frames each), and draws them on a
  3x layer with shadows cast down the frames' own light. Every state is local:
  fear is the dense slime within 14 cells, soldiers within reach and nearby
  gunfire, and it spreads animal to animal. No clock, no script. Animals are
  placed where the film's squad walks or where dense slime arrives part way
  through, so each clip shows a reaction (in a game they would be spread by
  the ecology and most would never be disturbed).
- **What is fake.** The drawing is Python, not `view.wgsl`; the slime does
  not react to the animals; fish make no wakes. Round 1 hid animals under a
  crown by a disc test; round 2 draws the frame's own leaves, bolts and
  soldiers back over them (`raw/leafmask.py`, `raw/tracers.py`), which a real
  build gets for free by drawing animals before the crowns.
- **Round 2 renders.** `raw/render.sh CLIP NAME KINDS [SEED]` with seed 3;
  A films `HERD_AT=352,144`; R `CALM_BOX=0.40,0.25,0.96,0.80 CALM_FIRST=4,8`.
  `REC=file.pkl` records every animal each frame (the reviews' input);
  `DRY=1` steps without drawing.
- **Clips.** Each page clip is an 832 by 520 cut of the 1280 by 800 frame at
  full size (x264 crf 23, the Endless clip crf 27), so an animal shows as big
  as it would in play at that zoom.

## The candidates

| | Birds (roosting flocks) | River fish | Shell grazers |
|---|---|---|---|
| What it is | 7-13 to a crown in groves, a flock or two pecking in clearings; lift as one when dense slime, soldiers or gunfire come near, wheel, settle 15-60 cells off | 4-8 to a shoal in the shallows, holding against the river's current; dart from waders and slime in the water; the flank flashes on a hard turn | 5-8 to a herd on grass; drift up the plants, flee soldiers and slime, the shell's pale fringe flares when alarmed; held and eaten by thick slime |
| Size at zoom 6 | 16 px span (a soldier is about 30) | 13-19 px, under the water | 19 px shell, legs past it |
| Reads at zoom 6 | Yes, in flight; perched birds are hidden in the leaves | Barely; only in the shallows | Yes, too well (bugs) |
| Reads at zoom 12 | Yes | Yes | Yes |
| Ties to play | Shows dense slime under crowns and near the screen's edge; no slime rule | The slime can eat fish it covers; none needed | The slime eats them as it eats the fallen (`fallen.rs`: a body with a smell, no new engine rule): herds become food the slime is drawn to |
| Risk | Busy over a fight if flocks are big | Little; low payoff | Reads as an enemy; feeds the slime (balance) |

## Tried and dropped

- **Deer-like grazers** (body, neck, head, legs tucked under): at 13-19 px
  from straight above they read as seeds or leaves. Legs that splay out from
  under a shell read; mammals' tucked legs do not.
- **Pale birds with thin wings**: read as paper darts. Broad wings with dark
  tips, a curved trailing edge and a fanned tail read as birds.
- **Birds perched as pale dots on crowns**: read as flowers or noise. They
  are now hidden in the leaves until they lift.
- **Insects** (motes, fireflies): not mocked. A lone slime walker is drawn
  as a bright point of light (art direction, rule 5), so any speck-sized
  animal would read as slime.
- **Fish as pale slivers in deep water**: ghostly and regular. Dark backs,
  a bed shadow in the shallows and the flank flash read as fish.

## Cost on the GTX 1070 (estimate, not timed)

Nothing was built, so nothing was timed. From what the game already
measures: a soldier costs 0.005-0.01 ms a CPU step on planet 1, most of it
the walking maps, which animals do not need; at 200 soldiers the per-unit GPU
passes cost 0.07-0.16 ms a step each ([soldier cap](../soldier-cap-2026-11-16/README.md)).
A few hundred animals stepped on the CPU near the camera (a cheaper rate far
off), reading a coarse slime count read back once a game second, and drawn as
marks (4,096 allowed), should cost well under 0.5 ms a frame at 4K. Fish can
feed the existing wake field (`MAX_WADERS` 512). Time it on the 1070 before
it lands.

## How it would be built (if he says yes)

Round 2 order (his favourite first):

1. Grazers and birds: herds on the ecology's open grass and roosts in its
   tall crowns (levelgen, the flora stack), a `larder_world` fauna step
   (fear from slime, soldiers, shots; herding, flocking, landing), marks
   with a shadow, a species and colour by biome. The slime only frightens
   grazers. No `engine.wgsl` change. A crown grid and a summed table of the
   slime count, not the mock-up's per-animal scans.
2. The slime eats grazers, only after he has played them and Enemy agrees:
   the herd as bodies with a smell (`fallen.rs`'s path), never a new slime
   rule.
3. Fish: shoals on `look::river_flow`, darting into the wake field.

By biome (fits team B's placement): meadow finch flocks and grazers, fen
waders standing in the shallows, valley fish, jungle large canopy flocks,
highland raptors circling with long shadows, caves none, the core world its
own purple fliers.

## Other games

- AoE2 is the benchmark players cite: birds crossing the map, fish jumping at
  fishing spots; AoE4's forums call its world well made but lifeless, with
  static animals and bird sound with no bird
  ([forum](https://forums.ageofempires.com/t/wildlife-nature-and-set-dressing-in-aoe4/181439)).
- Factorio 2.0 added bird sound over forests, no birds
  ([forum](https://forums.factorio.com/viewtopic.php?p=684972)).
- Rain World: creatures pursue their own needs in a simulated food chain,
  shaped by the world rather than scripts
  ([Game Developer](https://gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-)).
- The Riftbreaker: idle, provoked and attack states; packs move away from the
  player ([ModDB](https://www.moddb.com/games/the-riftbreaker/news/behaviors-of-galatean-creatures-and-how-we-animate-things)).
- Birds' alarm as information is real ecology: other species eavesdrop on it
  ([ANU](https://openresearch-repository.anu.edu.au/items/e1644c6b-77fd-44da-a80b-67c566c10b7e)).

## Files

- `page/`: the page (`index.html`), its clips and stills. Round 2 clips are
  `page/clips/r2-*.mp4` (the A clips with `HERD_AT=345,140` for the herd);
  round 1's keep their names.
- `raw/fauna.py`, `raw/world.py`: the mock-up sim (round 2); `raw/flow.py`:
  the port of `look::river_flow`; `raw/trail.py`: draws animal paths over
  frames; `raw/render.sh`, `raw/film.sh`: the commands;
  `raw/fauna-dump.patch`: the sidecar hook.
