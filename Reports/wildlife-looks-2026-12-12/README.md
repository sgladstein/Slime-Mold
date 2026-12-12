# Wildlife looks, motion and kinds: round 2 (2026-12-12)

Scott, 2026-12-12 04:01Z: "Start a thread to improve wildlife visuals,
animation, and variety." Thread "Improve wildlife looks, animation and
variety", branch `claude/project-thread-2m0hck`. Behaviour stays with the
thread "Make wildlife feel more interactive" (coordinator, 04:03Z): this
round changes only how the animals look and move on screen, and which kind
each planet has.

Page (before and after in the game, each planet's kind, birds, zoom 6 and
12): [Wildlife: looks, motion and kinds](https://claude.ai/artifact/SmNBRMhoQKdCxGJYu3vm6b);
a copy in `page/`.

**Answer.** Today's animals were specks at zoom 6, flat ticks and moths up
close, and the same three on every planet. Now each planet's grazers and
birds are its biome's own kind, the grazers are lit tortoise-like shells
that step and crop, the birds have bird wings, and fish ripple. On by
default; nothing the game reads changes.

## What did not read (films of 12-12 main, planet 4 seed 1)

- At zoom 6 a grazer is 12 to 20 pixels and a flying bird about 8.
- The grazer: one flat fill, a paler oval and two straight bars, thin
  stick legs; standing still, nothing moved.
- The bird: short broad round wings about as long as its body (a moth);
  folded between bursts, a fly.
- Meadow, barrens, fen, valley, jungle and highlands had the same animals.

## What is built

| | Before | Now |
|---|---|---|
| Grazer shell | flat fills, two bars | a dome lit by the game's key light from its own shape, tortoise-like scutes with growth rings and a ring of edge plates, a darker skirt, a gloss spot that grows when wet; fine relief fades out on a small shell (zoom 6) so it reads by its lit dome |
| Grazer motion | legs swing in place, still when standing | shorter jointed legs, feet planted for six tenths of a stride and swung forward between, the body rolling with the step; standing, the head crops in bites and swings slowly, the feelers sweep; alarmed, head up and still |
| Grazer kinds (`an_kin`) | one | meadow tan; barrens pale, keeled, a spiny skirt; fen dark olive, glossy, pale spots; valley brown with a pale rim; jungle dark with cream scute middles; highlands slate, knobbed |
| Young | none | about one grazer in four is young (size 0.42-0.56 against 0.65-1.15), picked by its place in the list so the map's random numbers are as before |
| Into its shell | none | `Drawn::tuck` 0-1: legs and head drawn in under the skirt, the shell sat down, no sway (set by the behaviour thread) |
| Bird in flight | moth wings | long, narrow, pointed wings swept back on the upstroke and folded to a dart between bursts; each wing lit by its tilt, so the two flicker apart through a beat; inner wing the back's colour, dark primaries; 1.38 times longer (`BIRD_DRAWN` 2.0, was 1.45) |
| Bird kinds (`an_plume`) | one | meadow brown, barrens sandy, fen near-black with a pale bar, valley warm grey-brown, jungle umber with a cream bar, highlands slate |
| Ground bird | an oval and a dot | a plump teardrop body, folded wings with pale edges, dark tips crossed over a fanned tail, a round head pecking, a short beak |
| Fish | only the tail bent | a wave down the whole body, small at the head, most at the tail (`an_fish_wave`), and two side fins sculling twice a beat; as faint as before |

How it is carried: `Drawn` gains `kin` (the planet's biome, 0-5, from
`Ground::flora`), `id` (a seed for the animal's own markings, from its place
in its list; animals are never removed or reordered) and `tuck`;
`Marks::animal` packs them in the mark's second colour word (bytes 0-2). The
fish's beat phase rides in `p[3]`, its swing in `p[0]`. The cropping bites and
feeler sweeps run on the game's clock (`P.water_t`, as the water does) offset
by the animal's own seed.

Colours stay in earth tones by value and pattern (art direction rule 3: gold,
cyan, red and purple have roles). A shell's lit top is under the soldiers'
cream.

## Checks

- 21 fauna tests pass (`cargo test --release --lib fauna`).
- Filmed on planets 1-6 seed 1 at zoom 12 and planet 4 at zoom 6 and 9
  (`look=`, 0.5 s frames to the start then 15 a second).
- The first try at zoom 6 was darker than today's shell and read worse on the
  valley's gold grass; the shells were brightened about 25% and the fine
  relief fades below about 26 px a shell, after which zoom 6 reads at least as
  well as before.
- Frame cost: drawn only where an animal is on screen; the shading is more
  per animal pixel (nine scute middles, twelve leg segments). Asked Engine and
  measurement for a 1070 timing against main.

## Not done (Scott's card, 12-12 04:31Z)

New kinds: soaring raptors over open ground, waders in the shallows, rock
lizards on warm rock. Rejected again: insects or anything under a cell (reads
as a slime walker), deer-like grazers, bright colours.
