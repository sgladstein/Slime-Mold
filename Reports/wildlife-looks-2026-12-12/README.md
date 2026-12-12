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

## New kinds (round 3, 12-12)

Built on the recommended option of the new-kinds card (12-12 04:31Z, "all
three"; unanswered when built). Each is its own module under
`src/world/fauna/`, with its own random numbers (nothing else on the map
moves differently), none in the caves or the core, each planet its own
colours, and drawn in `view.wgsl` (`an_raptor`, `an_wader`, `an_lizard`).
Clips on the page (`page/kind-*.mp4`).

| | Where and how many (seed 1) | What it does | How it looks |
|---|---|---|---|
| Soaring raptor (`raptor.rs`, kind 4) | 2-5 a map by area, one more on the barrens and the highlands (P1 2, P2 3, P4 3) | circles a thermal that drifts with the planet's wind for 20-60 s, then glides 70-180 cells to another, a few wingbeats as it sets off; a shot within 45 cells under it sends it off away from the gun | broad wings bowed forward to the wrist, five fingered primaries, a fanned tail that closes in a glide; each wing lit by its own tilt (the bank drops the inside wing); dark earth tones, so it reads as a silhouette over grass at zoom 6; its soft shadow 15-18 cells down the light. Body 4.5 cells, span about 12 (1.7 soldiers across) |
| Wader (`wader.rs`, kind 5) | 2-8 a map by shallow water a cell or two from the bank, slower than 3 cells/s (P1 3, P3 2, P4 2, P5 6); none on the barrens or the highlands | stands watching, stalks a few slow steps along the shallows, jabs, rests hunched; soldiers within 30, a shot within 60 or the slime's edge within 8 put it up, and it lands in other shallows 50-220 off, away from them and the slime | standing: slim body, folded wings, the neck up or out, a dagger bill; its legs press the water's own ripple field (`Fauna::waders`), so it leaves rings as a wading soldier does. Flying: broad round wings beating slowly, neck in, legs trailing. Heron grey, egret pale, bittern brown, slate with a rufous neck |
| Rock lizard (`lizard.rs`, kind 6) | 3-14 a map on rock 0.8-6 cells in from its edge, half as many again on the barrens and the highlands (P1 5, P2 12, P6 5) | basks, its head turning, then darts 2-9 cells along the rim and freezes; soldiers within 18, a shot within 40 or the slime within 6 send it into a crack (it fades out) until all is quiet | flat head, slim body, four splayed legs paddling in diagonal pairs, a long tapering tail; running, a wave swings body and tail; basking, the tail curls aside. 3.4 cells long so it reads as a lizard and not a speck (a speck reads as a slime walker). Spotted, banded, striped or with a blue-grey tail by planet |

Found while building: a flushed wader re-picked its landing every step while
a threat stayed near it and circled on the spot (now once every 2 s); a
raptor's thermal kept 10 cells in from the edge let the circle hang off the
map (now the whole circle stays on); a white fan tail drawn as a narrow wedge
read as a mouse pointer (now a broad round fan, its base the body's colour).

Checks: 26 fauna tests (3 raptor, 1 wader, 1 lizard new), clippy, the view's
shader tests; filmed on planets 1-6 seed 1 at zoom 6, 10, 12 and 16-18.
Frame cost: a few more marks a frame (2-5 raptors, 0-8 waders, 3-14 lizards,
each drawn only on screen); not timed on the 1070.

## A different animal on each planet (round 4, 12-12)

Scott (06:33Z): "I meant to go way deeper than different skins on the same
creatures. I meant make new creatures. they could all have similar behavior
(grazer), but different body shape, walking animation, maybe movement
differences", and "actual different animals." So each planet's grazer is now
its own animal on the same herd rules (`fauna.rs` sends its planet's kind;
`an_grazer` hands kinds 1-5 to their own drawing in `view.wgsl`). The meadow
keeps the shell grazer, his favourite since 12-05.

| Planet | Animal | Body | How it moves |
|---|---|---|---|
| Meadow (P1) | shell grazer (`an_grazer`) | lit tortoise-like dome, scutes, six jointed legs | tripod gait, crops with its head, draws into its shell |
| Barrens (P2) | strider (`an_strider`) | tall long-necked browser in brown patches on a pale net, a dark mane, two horns, a tail switch | paces (both legs of a side together) in slow long strides, the neck nodding with each; browses with the neck out and down, stands it up when alert. From above its legs stand under it and barely show, so its shadow is its side view: four long legs swinging, the body up on them, the neck rising to the head |
| Fen (P3) | bog newt (`an_newt`) | long flat body, six splayed legs with toes, rows of yellow spots, glossy | the body and tail wriggle in a wave as it walks; in water it folds its legs and swims on the wave |
| Valley (P4) | hopper (`an_hopper`) | round body, big hind feet, long ears | bounds: on the ground four tenths of a hop and in the air six, stretched out with its shadow apart; ears go up when alert and lie back in a run; a pale scut flashes when frightened |
| Jungle (P5) | rooter (`an_rooter`) | tapir-like barrel, dark in front with a pale saddle over the back half, ears with pale rims; the young brown with cream stripes | trots; its snout sweeps the ground as it feeds |
| Highlands (P6) | woolly (`an_woolly`) | yak-like: a boxy shaggy body whose hair parts at the spine and hangs in a ragged skirt, a hump over the shoulders, dark face, pale muzzle, wide pale horns curving forward | plods; the skirt sways over its hooves |

Sizes and stride rates differ by kind (`fauna.rs`, the grazer's `Drawn`): the
strider, newt, rooter and yak 1.2-1.3 times the shell; strides a cell walked
half the shell's for the strider, three quarters for the hopper (long
bounds), 1.25-1.4 times for the yak and rooter (short quick steps). Since PR 2 (12-12, after #1351) each
also walks at its own pace (`step_grazers`, the cap on its speed by kind):
the strider 1.2 times the shell's at a walk and 1.3 in a run, the newt 0.7
and 0.6 (1.1 swimming), the rooter 1.0 and 1.15, the yak 0.8 and 0.85. The
hopper moves in hops: capped at 0.08 of its pace while its feet are down
(0.4 of the hop, as drawn) and 1.5 in the air, 0.8 and 1.25 running; its
hops come at `0.6 sp + 2.5` radians a second, so at a graze it sits about
0.6 s and hops about 0.8 s (measured from the dump on planet 4 seed 1; at the
strides' rate a hop hung in the air 1.5 s). `an_hopper` no longer carries
the drawing ahead and back of its place, which now moves the same way
(clip: `hop-pace-z12.mp4`, planet 4 seed 1, zoom 12, 6-9 s).

Cornered by the slime (`Drawn::tuck`, the behaviour thread's "into its
shell", #1350) the shell grazer draws in, the strider stands its neck up,
the newt and rooter fold their legs under, the hopper freezes flat with its
ears pressed down and the yak drops its head into its fringe.

Looks that did not read at zoom 14: a small high body on four spider-jointed
legs (a tick), a body of five humps on many short legs (a maggot), the yak's
hair as even stripes swept back from a dark spine (a feather, then a
woodlouse), a giraffe's coat with the net and patches swapped, and leg
shadows with no neck in them (a patterned slug with a matchstick).

The barrens had no herds on seed 1: its grass rarely reached the share a herd
asks for. A herd there now needs 0.12 of the plants' cover, not 0.35
(`Land::lush`): 34 striders on seed 1.

Clips on the [page](https://claude.ai/artifact/SmNBRMhoQKdCxGJYu3vm6b) (copy in `page/`, top section): each planet's herd at zoom 12 and 6
(seed 1, idle hand, 6-9 s), close-ups at zoom 12-14, the three new kinds. Frame cost: the strider's shadow box is larger (1.95 body lengths, from
1.3); the rest draw in about the shell's box. Not timed on the 1070.
