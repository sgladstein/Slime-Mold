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
  measurement for a 1070 timing against main. **Timed 12-16** (Engine, GTX
  1070, 4K, detail 50, two runs each, 87cf0c4da before vs 587f19aa9 after):
  step 4 zoom 6 marks 0.18 -> 0.20 ms, compose 0.747 -> 0.768 ms, frame p50
  21.4 -> 21.6 ms; zoom 12 marks 0.362 -> 0.378 ms, compose the same, frame
  p50 19.29 -> 19.34 ms; step 5 frame p50 +0.05-0.1 ms (the games ended
  before the pass timing). About 0.04 ms a frame, within budget; animals in
  view not counted. **Rounds 3-6 and the turning timed 12-17** (Engine's h2:
  587f19aa9, #1343's merge, against main e8f27bf59, step 4, detail 50, two
  runs a zoom): marks 0.21 -> 0.28 ms at zoom 6, 0.36 -> 0.42 ms at zoom 12;
  compose 0.77 ms both at zoom 6. Wildlife on the 512x320 map 66 grazers,
  215 birds, 60 fish before and 53, 222, 68 after. About 0.07 ms at zoom 6
  and 0.05 at zoom 12; main's frames were ~2.7 ms slower at zoom 6, in the
  base pass (#1362's mountains), not the animals.

## New kinds (round 3, 12-12)

Built on the recommended option of the new-kinds card (12-12 04:31Z, "all
three"; unanswered when built). Each is its own module under
`src/world/fauna/`, with its own random numbers (nothing else on the map
moves differently), none in the caves or the core, each planet its own
colours, and drawn in `view.wgsl` (`an_raptor`, `an_wader`, `an_lizard`).
Clips on the page (`page/kind-*.mp4`).

| | Where and how many (seed 1) | What it does | How it looks |
|---|---|---|---|
| Soaring raptor (`raptor.rs`, kind 4) | 2-5 a map by area, one more on the barrens and the highlands, so 2-6 (P1 2, P2 3, P4 3) | circles a thermal that drifts with the planet's wind for 20-60 s, then glides 70-180 cells to another, a few wingbeats as it sets off; a shot within 45 cells under it sends it off away from the gun | broad wings bowed forward to the wrist, five fingered primaries, a fanned tail that closes in a glide; each wing lit by its own tilt (the bank drops the inside wing); dark earth tones, so it reads as a silhouette over grass at zoom 6; its soft shadow 15-18 cells down the light. Body 4.5 cells, span about 12 (1.7 soldiers across) |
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
| Fen (P3) | bog newt (`an_newt`) | long flat body, splayed legs with toes (six, four since round 5), rows of yellow spots (bold blotches since round 5), glossy | the body and tail wriggle in a wave as it walks; in water it folds its legs and swims on the wave |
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
(`Fauna::lush`; it also moves where every barrens herd is placed): 34 striders
on seed 1.

Clips on the [page](https://claude.ai/artifact/SmNBRMhoQKdCxGJYu3vm6b) (copy in `page/`, top section): each planet's herd at zoom 12 and 6
(seed 1, idle hand, 6-9 s), close-ups at zoom 12-14, the three new kinds. Frame cost (corrected by
the review, round 5): every grazer's claim box went from 1.15 body lengths
to 1.3 and the strider's to 1.95, and the cull margins grew; not timed on the
1070.

## Adversarial review (round 5, 12-12)

Scott (15:44Z): "Multi-agent adversarial review of your work." Four
reviewers, each given the code and none my conclusions: the Rust (fauna and
the three new kinds), the shader, how the animals look in the page's clips,
and the process and records. Every finding was checked by reading the code
or filming before it was fixed; the ones that did not hold are left out.

**Behaviour that was wrong** (`fauna/wader.rs`, `lizard.rs`, `raptor.rs`,
`fauna.rs`):

- Herons never stalked. A stalk kept the old `until`, so the next step ended
  it; they only stood, jabbed and rested. A stalk now gets time for its
  steps, and picks among 8 ways (the shallows are a band 1-2 cells wide:
  straight ahead, most were refused). Test: waders walk in 30 quiet seconds.
- A heron put up on water with no shallows 50-220 cells off "fled" to its
  own spot, landed at once and was put up again each step. Now the best
  spot at least 12 off, or the bank 40 cells straight away.
- A lizard with no run along its rim spun on the spot (it looked again every
  step, turning 1.5 rad). It now basks 1-3 s first. Test.
- A lizard always fled slime westward; now away from the walkers' middle.
- A raptor flew at a thermal's middle and was then set on the circle's
  heading: a quarter turn in one frame. It now glides in along the line that
  touches the circle and eases onto it, and its wings no longer jump level
  when a burst ends. Test: no heading or wingbeat jump in 150 s.
- First timers were game times, so a game made later (resumed, filmed from
  later on) sent every raptor off at once. Now from the time they are made.
- A pace over 1 never bit at a walk (#1359): the drag holds a walk at its
  push over 2.5, which was its cap, so a higher cap was never reached. A
  quicker kind now pushes harder too. The newt swims at the drawing's swim
  share (from 0.25 wet), not only mid-ford. The hopper is drawn bounding by
  its will to go (`Grazer::bound`): by its speed, near 0 between hops, each
  bound lifted late and low.

**Drawing** (`view.wgsl`, `draw.rs`):

- A strider's long shadow cut away the bodies it fell across: a mark claims
  its pixels whole, shadow and body, so a later strider's shadow won over an
  earlier animal's body. Striders' shadows are now their own marks, pushed
  before every ground body.
- Claim boxes: grazers back to 1.15 body lengths (none reaches past 0.8;
  #1351 had raised all to 1.3, about a quarter more pixels each), and the
  strider's stretched down the light instead of a square 3.9 lengths
  across, about 45% less area.
- The strider's neck patches were worked out over its whole box (a second
  patch net a pixel); now only near the neck, in the neck's own frame (they
  slid over it as it swung). Its patches, and the lizards' crossbands, fade
  to their mean tone when a few pixels across (they shimmered).
- A shadow's shift per height is |xy|/z of the light (it was z/|xy|, 4% short).
- The yak's hem jumped at each stride (the phase times 0.3 wrapped); it
  sways with the stride now.

**Looks the review ranked weakest**: the heron's standing shadow is its side
view (legs, body, neck, bill), as the strider's (from above it was a flat
sliver); faint over dark water, clear over pale shallows. The newt has four
legs, near-black skin, bold yellow blotches and less gloss (six legs and a
pale gloss read as a silverfish or a centipede). The hopper is dark
grey-brown with its pale rim, 1.15 times the shell (warm tan, it was the
valley straw's own value). The yak's horns are half again as wide. The
jungle's animals are veiled by its canopy (the plant layer's tall kind) at
0.7 of its cover, so a herd is glimpsed moving under the leaves (they walked
on top of the crowns, pale saddles on the leaves; at full cover no herd was
ever seen).

**Records corrected**: round 4's frame-cost line (all grazers' boxes had
grown, not only the strider's), the raptor count (2-6), `Fauna::lush` (and
that it moves where barrens herds are placed), the 12-05 dead end on
deer-like grazers (set aside by his 06:33Z note; it still holds at zoom 6),
a `Reports/dead-ends.md` entry for the looks that did not read, the page's
stale "same pace for all six", and his 06:33Z ruling in
`wiki/decisions-game.md` (Direction, #1361).

**Left open**: at zoom 6 the strider, hopper, rooter and yak are a few
pixels; ground flocks still read as flat ticks; a raptor over the meadow at
zoom 6 still reads more moth than eagle; a 1070 timing (his PC is paused).
Cost now against #1359: fewer pixels claimed for every grazer and strider,
one more mark a strider, and the jungle's animals read the plant layer
(16 words a pixel, only where one is drawn).

Checks: 32 fauna tests (3 new), the view's shader tests, clippy; filmed on
planets 1-6 seed 1 at zoom 12, and 2 and 4 at zoom 6.

## Reading at zoom 6 (round 6, 12-12)

The open items of round 5, carried on at the coordinator's ask (17:51Z):
mammals that were a few pixels at the default zoom 6, ground birds that
read as flat ticks, the meadow's raptor that read as a moth. Filmed on
planets 1-6, seed 1, 8 s in, at zoom 6 (and 1 at 12), before and after on
one build with only the shader swapped (`LARDER_VIEW_WGSL`), so each pair
holds the same animals in the same places. Stills, before and after at 2-3
times: `round6/` (one a planet, two for the meadow), with 2.5 s clips
after, planet 1 at zoom 6 and 12, planet 4 at zoom 6.

- **Bigger when zoomed out** (`view.wgsl` `an_far`, applied in `half`):
  zoomed out past where an animal reads, it is drawn up to 1.4 times its
  size, until its box reaches 24 pixels from its middle for a grazer, 18
  for a heron, 15 for a ground bird. At zoom 6 a grown grazer (2.4-3.1
  cells) gets 1.3-1.4, a ground bird (2) 1.25, a heron 1.1-1.4; by zoom 10
  each is its own size. The meadow's shell, which read already, only to
  1.2 (at 1.4 it stood as big as the trees). Its place and everything the
  game reads are unchanged; claim box, shadow and body all take the size
  from `half`. The strider's patches and long neck, the hopper's ears and
  scut, the yak's horns now show at zoom 6.
- **Ground birds** (`an_plume` gains `belly`): one brown lozenge narrowing
  to a point read as a tick or a seed. A bird that small reads by bands
  down its length: a dark head, a pale breast in each planet's colour
  (meadow buff, barrens pale sand, fen white like a lapwing, valley a
  robin's orange, jungle gold, highlands white), the folded wings with a
  pale bar across and a dark split, a dark squared tail (a pointed rear is
  a bug's abdomen), a pale beak.
- **The meadow's raptor**: its pale coverts and pale hand windows (seen
  from below on a real buzzard, not from above) and a peach tail washed it
  into one mid-brown plank. Now a red-tailed hawk: dark brown, near-black
  hands, a faint tawny covert bar, a tawny head, a brick-red tail (a golden
  head was tried; the highlands' eagle has it). Every raptor's hand
  has four fingers fanned wide enough that the ground shows between their
  ends at zoom 6 (five close ones merged into a blunt end), and the wing is
  a little longer and narrower (half span 1.3 lengths, was 1.2).
- **The tall ones' shadows**: the strider's side-view shadow is darker when
  small (0.72 at zoom 6, 0.55 at 12), so its legs and neck show.
- **The fen's newts**: near-black on dark ground, only their yellow blotches
  showed, a dotted line; an orange belly rim at the flanks now outlines
  the body.
- **Under the jungle's canopy**: the veil over its animals is half the
  canopy's cover, as for the squad under a tree (0.7 in round 5 showed
  little more than full cover at zoom 6).

Not done: the rooters in the jungle's densest canopy are still only
glimpsed (by design, as the squad is); a 1070 timing (his PC is paused).
The size floor adds one word read to `half` for animal marks and about
1.3-2 times the pixels each animal fills at zoom 6.


## Under the jungle's trees (round 7, 12-17)

The last open item, "rooters in dense jungle only glimpsed". Films of main
(1b110d1df), planet 5 seed 1, idle hand, 960x600, herds at 118,239,
341,105, 630,208 and 164,124 at zoom 6 and 12, one binary with the shader
swapped (`LARDER_VIEW_WGSL`) and then the new build: the herds stand in
the same places in every film (the same sentinels in the log), so each
pair differs only where an animal is.

What the films showed on main:

- **Under a tree's crown an animal was hidden outright.** `compose` laid
  the world pixel back over ground animals at the crown's full cover
  (`leaves_on`), while a soldier there shows at half (`canopy_on`,
  `CANOPY_OVER`). Deep in a crown (`fauna.rs`, 3.5 sizes in) a grazer was
  not even drawn. The jungle is mostly crowns, so most of its herds were
  never seen.
- **Under the plant canopy (round 5's veil, half the cover) only the
  rooter's pale saddle showed**: its coat, 48,42,40, is the jungle floor's
  own value, so the animal read as a pale grey pill.

Changes:

- A tree's crown veils a ground animal at half its cover, as a soldier
  (`canopy_on`); `leaves_on` and `Crowns::depth` are gone, and grazers deep
  in a crown are drawn.
- A grazer on the move parts the leaves: its veil (crown, plant canopy,
  slime) thins by up to half with its moving share (`an_parts`), so a
  herd on the move shows and a still one hides, as an animal in cover is
  seen by its moving.
- The rooter's coat is lifted to 66,58,56 with a sheen along its lit side
  and a pale rim of hair round the barrel, so its dark fore half and legs
  show round the saddle (the sheen alone still left a pale pill with a
  smudge at zoom 6).

Stills in `jungle/` (main left, new right): `p5-zoom12-under-trees.png`
(118,239, zoom 12: the herd under the crowns reads as tapirs, not pills),
`p5-zoom6-deep-crown.png` (630,208, zoom 6: a rooter deep in a crown that
main did not draw), and `p5-zoom12-clip.mp4` (4 s, main above, new below).
Cost: `compose` reads `canopy_on` where it read `leaves_on` (the same tree
lookup) and two more mark words for ground animals; grazers deep in crowns
are now drawn (a few marks on a jungle planet). Not timed on the 1070.
