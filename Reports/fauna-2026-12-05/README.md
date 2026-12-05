# Wildlife on the planets: an exploration (2026-12-05)

Scott, 2026-12-05 01:58Z: "I don't know if it's worth it given the difficulty
in making it actually look good and a poor implementation will be worse than
no implementation, but let's consider adding fauna in addition to our Flora."
01:58Z: "Make the wildlife effort extra".

No game change. Three candidates were mocked up in motion on real game films
of the flora contest's joint stack (branch `claude/project-thread-hy26hm` at
a0ed565e: team B's placement, team A's understory, team C's crowns), and an
Endless wave. Page: [Wildlife on the Planets](https://claude.ai/artifact/F6YWUWcbLZ2FcGucdtjckd); source in `page/`.

## Answer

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
  not react to the animals; fish make no wakes; animals under a crown are
  hidden by a disc test, not the crown's real shape.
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

1. Birds: roosts from the ecology's tall crowns and clearings (levelgen, the
   flora stack), a `larder_world` fauna step (fear from dense slime,
   soldiers, shots; flocking; landing), marks with a lift shadow like the
   pouncer's, a species and colour by biome. No `engine.wgsl` change.
2. Fish: shoals on `look::river_flow`, darting into the wake field.
3. Grazers, only after a play of birds and a word from Enemy: the herd as
   bodies with a smell (`fallen.rs`'s path), never a new slime rule.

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

- `page/`: the page (`index.html`), its clips and stills.
- `raw/fauna.py`, `raw/world.py`: the mock-up sim; `raw/render.sh`,
  `raw/film.sh`: the commands; `raw/fauna-dump.patch`: the sidecar hook.
