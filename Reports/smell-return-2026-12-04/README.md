# Why the slime came back to a cleared crystal, and the far smell's ramp (2026-12-04)

The thread "Slime retakes cleared crystals", Scott's item 8 of 12-04 16:32Z:
"The slime move to quickly between crystals now ... when I clear a crystal
move on they are immediately back. Adds a lot of clean work up work to the
end. Also before when i got close enough to winning the slime 'broke' and
started drying if they weren't on a crystal that never happening". The
write-up he read, with the maths: the Claude Doc
[How the slime finds its way back to a crystal](https://claude.ai/artifact/V8aRcedGoEupC8uY6NXmft).
His answers: "Both of these are too strong. I just want the smell decreased
or it needs to ramp back up instead of turning on right away" (17:22Z), and
the card "Quiet 20 s, then ramp over 40 s" (18:06Z).

## His game

Play log `2026-12-04T16-05-01Z` planet 1 (build 4655:59de914, run
1796400273, food rule default). From the slime under 20% of its peak to the
win took 180 s; his planet 1 wins of 11-27 to 11-30 took 14 to 62 s. The
slime took back 13 crystals it had lost (3 covered cells or fewer, then 30 or
more), three within 10 s; the home crystal went from 20 to 357 cells in 10 s
at 8:40 with about 1,500 walkers. In that tail 14,030 walkers were born and
17,030 killed, and 338 starved: births replace kills, since the birth cap
sits just over the living count (`Rules::ceiling_pace`, #975).

The break he remembered is still on: under 3% of its peak (`Rules::broken`
0.03, since 11-12) the slime's upkeep is x50 (`broken_starve`). It fired in
this game, under 3% at 10:25 and gone by 10:55. The slow part came before it,
7:58 to 10:25 at 4 to 10% of the peak, while the remnant kept retaking the
crystals he cleared. Lowering the line to 2% would make the end slower.

## Why it comes back: four pulls and their laws

1. **The crystal's scent** (engine.wgsl `scent`): a 3x3 average x 0.97 each
   step. Round a crystal it settles to s(r) ~ A exp(-(r - R)/λ) with
   λ = sqrt(D/κ) = sqrt((1/3) / -ln 0.97) ~ 3.3 fine cells, so a walker
   finds it out to its sensor's 36 cells plus λ ln(A / background).
   Multiplying the strength by f moves that edge only λ ln f: a held crystal
   (x `fed_scent` 0.15, `pile_dim`) to one let go moves it 6.3 fine cells.
   A weak lever.
2. **The far smell** (S2, `Game::far_sources`, the walking-distance field
   rebuilt every 2 s to the crystals the slime does not hold): every calm
   walker adds w x (d(here) - d(sensor)), w = `FAR_CALM` 0.3 fed, up to 1
   hungry. The lean does not fade with distance, and the drift it gives is
   linear in w.
3. **Specks** (`roam_pick`): ripe walkers leave at `roam_share` for the
   nearest crystal the slime does not hold, down the far smell.
4. **The body's own refill**: births into free cells beside ready parents.
   Not a smell.

Since part two (#1040, 12-01) a crystal the slime loses becomes the far
smell's source, at full strength, within 2 s of the ceiling letting it go
(`ceiling.rs`), and draws the specks.

**The ramp law.** If the far smell at full brings the first walkers back in
t0 seconds, one silent for Q seconds and then rising in a straight line to
full over T brings them back in about τ = Q + sqrt(2 T t0) (while
sqrt(2 T t0) < T): the distance covered is the area under the weight. With
t0 = 5 s (below), Q 20 s and T 40 s give 40 s.

*Review, 12-04 evening (a second Claude, checked against the code):* the
drift is not linear in the weight. A walker turns to its strongest sensor
(an argmax), so once the far lean's gap between sensors (up to 2 x `so` x w;
`so` the trail sensor, 18 fine cells on the Drifter and Trunk, 9 most, 6
the Sprawler) beats the trail's contrast there it walks at full pace: a
threshold, not a slope. Then τ ≈ Q + T x w*/w_max + D/v (w* the weight
that beats the contrast), 25 to 35 s for these numbers; the ramp sets how
many walkers come, more than when the first does. Two pulls the law leaves
out: walkers within about 25 dish cells come back on the crystal's own
scent, and a cut-off piece panics for the nearest charged crystal
(`panic_to`), quiet or not.

## The ablations (scratch commit 69dda886)

`LARDER_CLEAR` (headless.rs) clears one crystal by a killing burst each
frame for 30 s, as a camped squad would, then prints its covered cells each
second. Planet 1 of run 1796400273, `hand=idle`, `set=wipe_ends=0`. s1: the
full slime (about 16,000 walkers), crystal 1 from 0:40. s2: the slime culled
to 5% at 1:40 (`LARDER_CULL=100:0.95`), then crystal 0 (home) from 1:52.
Arms, each from the clearing's start: `nofar` (the crystal left out of the
far smell's sources), `fakeheld` (told to the GPU as held: dim scent and no
specks), both, or neither. One run each, so the numbers are rough. Raw:
`raw/s1-*.txt`, `raw/s2-*.txt`; script `raw/arms.sh` (needs that commit).

Seconds after release until the crystal has 30 (100) covered cells, and the
mean covered cells over the first 20 s:

| Arm | s2 remnant: 30 cells | s2: 100 cells | s2 mean 0-20 s | s1 full: 100 cells | s1 mean 0-20 s |
|---|---|---|---|---|---|
| Today | 5 | 50 | 16 | 10 | 88 |
| No far smell | 18 | 61 | 6 | (void) | (void) |
| No full scent or specks | 5 | 55 | 13 | 16 | 45 |
| None of the three | 53 | 55 | 2 | (void) | (void) |

**Correction (the review, 12-04 evening):** the scratch `nofar` numbered
the crystals after leaving out the held ones, so it switched off the far
smell of the n-th free crystal, not crystal n. In s2 crystal 0, once let
go, is the first free crystal, so its arms hold from then; in s1 the home
crystal 0 was held, so the `nofar` arms left another crystal out and say
nothing. The built ramp's runs below (crystal 1, 100 cells at 10 s in both
arms) give the same answer the void arms seemed to: a big body beside a
crystal refills it from its edge whatever the smell (walkers within 20
cells of the edge went from about 100 to 1,300 during every clearing).
The far smell decides a remnant's first minute, though "30 cells at 5 s"
is a first touch: with it the crystal stayed covered (30 cells for 10 s
running) from 55 s; it gave about 3 times the cover early on.

## The ramp as built

Built as he picked (branch `claude/project-thread-tdy3p2`): the far smell
of a crystal the slime lost is x `ceiling::far_gain`, 0 for
`Rules::far_quiet` 20 s from the second it is let go, soldiers there or
not, then up to 1 over `far_ramp` 40 s. (The first build held the clock at
0 while a soldier was in gun range of the crystal, so a quiet could not run
out while he stood there; he ruled that out, 19:06Z: "the 20 seconds starts
right away, not after my soldiers leave". The slime's hunt for soldiers
never reads the far smell, so soldiers on a quiet crystal are charged as
before, his 18:57Z worry.) The field keeps
each block's source crystal in its top byte (`raids::far_field_for`) and
the GPU multiplies the lean by that crystal's gain (pile word 11,
`Pile::quiet`); specks don't pick, descend toward or land on a crystal at
gain 0. A quiet crystal stays a source, so the walkers on its ground read
no far smell rather than one to the next crystal; when every free crystal
is quiet the squad's pumps and soldiers are the sources, as when the slime
holds every crystal, so it is never idle (both from the review: the first
build let a pump hold the clock and left a slime whose only free crystal
was quiet with no far smell at all).

The same test on today's main (12-04, with #1181), ramp on against
`set=far_quiet=0 set=far_ramp=0`. One run each; the arms part before the
clearing (any crystal the slime lost earlier ramps too), so crystal 1 and
8 of s1 were each run in both arms (`raw/ramp.sh SCEN ARM CRYSTAL`). Two
ramp arms: the first build, whose clearing held the lost crystal's clock
at 0 as a camped squad then did (raw `raw/built-*.txt`), and the rule as
built after his 19:06Z ruling, the clock running from the let-go while the
burst still clears it (raw `raw/letgo-*-ramp.txt`; same commands on
478a0a0b0). The slime let the crystal go 13-14 s into the 30 s clearing,
so at its end the quiet had 6-7 s left. Seconds after the clearing ends:

| Case | Today: 30 cells back | Ramp, clock held: 30 cells | Ramp, from let-go: 30 cells | Retaken: today / held / from let-go | Mean cells 0-20 s: today / held / from let-go |
|---|---|---|---|---|---|
| s2: 5% remnant (1,400-1,600 walkers), home crystal 0 | 5 s | 35 s | 16 s | 5 / 35 / 16 s | 16 / 3 / 10 |
| s1: full slime, crystal 1 (the body beside it) | 5 s | 4 s | 4 s | 8 / 6 / 8 s | 88 / 132 / 126 |
| s1: full slime, crystal 8 (the body's fringe) | 5 s | 85 s | 24 s | 7 / 145 / 145 s | 24 / 8 / 7 |

With the clock from the let-go the remnant's first 30 cells came 30 s
after the let-go (16 s after the clearing), against 5 s today: the 20 s
quiet plus the ramp's first seconds, as the law gives once the clock
starts at the let-go. The longer he fights on a lost crystal, the sooner
after he leaves the slime comes back.

- **(First build, clock held.) The remnant came back at 35 s against the 40 s predicted**
  (Q + sqrt(2 T t0) with t0 = 5 s). Its first 10 cells came at 11 s: the
  scent and its own regrowth nearby, which the ramp leaves alone.
- **A big body beside a crystal still refills it in 10 s** (100 cells at
  10 s in both arms): births at its edge, not smell, as the ablations
  found. The ramp is for the endgame and the body's fringe.
- **A crystal at the body's fringe stayed clear for over two minutes**:
  past the ramp's 60 s the far smell pulled at full, but by then the body
  had settled round the other crystals. Every crystal is still taken in
  time (11-30); watch for one left too long.
- Frame cost: on the GPU, the far lean reads one more word (the block's
  source, the same word as its distance) and one pile word a calm walker
  a step, and specks the same; not timed (no GPU here). On the CPU the
  source labels are a sort of the reached blocks and one pass over them,
  every 2 s on the far smell's worker thread, off the frame.

## Rejected

- A cleared crystal faint for 60 s with no specks, and a broken slime at 15%
  of its peak: "too strong" (17:22Z).
- Dimming the crystal's scent: by the log law the whole held-to-free change
  is 6 fine cells of reach.
- The far smell down everywhere (w 0.3 to 0.15): halves how fast a quiet
  slime spreads to free crystals, which his 11-30 ruling ("every slime takes
  all crystals in time") needs.
- Dropping a quiet crystal from the far smell's sources: the last free
  crystal gone, the sources fall back to the squad (`far_sources`), so the
  whole slime would turn on the soldiers standing on it. A source with a
  gain of 0 keeps its ground and leans nobody.

## Behaviours from the maths (12-04 evening)

Scott asked a sub-agent to review the maths and brainstorm slime behaviours
"based on the math" (18:08Z), then ruled "I am not asking for any hardcoded
behaviors" (19:02Z): a first list leaned on CPU clocks, whole-slime
switches and chosen targets. The second review,
[ideas-from-the-maths.md](ideas-from-the-maths.md) (read-only; numbers are
predictions from the code's constants), derives each field's lifetime and
reach, the argmax gate, and the tail as births against kills, then builds
every idea from one kill-laid field, dread (+1 a kill, 20 s lifetime): a
crystal's far-smell gain from the log of the dread on it (the same
silent-then-ramp shape, set by the squad's fire), no births where dread is
high, no eating there (the local break), and five more. The doc he reads:
[Slime behaviours from the smell maths, take two](https://claude.ai/artifact/1D2KkuiBUDqcxK9YfhH2iC).

## Dread built (12-05)

Scott, 12-05 06:10Z, on the clock: "The slime still just seem to go right
back to crystal that I just killed them off." His 06:04Z planet 1 game
(build 4783): the home crystal let go at 1:25, silent to 1:45, retaken at
1:55 with the far smell at a quarter, by about 2,000 slime idling 70 to 140
cells east, after about 7,000 kills there from 1:00 to 1:30. The clock did
what it was built to do; the 20 s was his walk to the next crystal, and by
the gate law any gain over 0 sends a walker in at full pace. His card,
06:34Z: "Dread now (silence + salted ground)", ideas 1 and 2 of
[ideas-from-the-maths.md](ideas-from-the-maths.md).

**Built.** Each walker the squad kills (shot, burst, fire, shatter or
detonate) lays a ninth on each cell of its 3 x 3, and the field keeps
e^-1/(20 s x engine ticks a second) a tick (engine.wgsl `dread_kill`,
`dread_step`). `pilesum` sums it within twice each crystal's radius
(`Pile::dread`); a lost crystal's far-smell gain is
ln(57 / dead) / ln(57 / 7.7), clamped to 0..1 (`ceiling::dread_gain`):
silent while 57 or more, full at 7.7 or fewer, so silent 20 ln(dead/57) s
after the killing stops, then up over 40 s. No child is born on a cell
over 0.6 (`salted`). `Rules::dread_life` 0 brings back the 12-04 clock.

**Two corrections on the way, both measured.**

- Summed over the crystal's own cells, the dead fell from 306 after the
  first wipe to 62 at the let-go while the bursts killed hundreds round the
  rim (s1 crystal 1): a camped squad kills the slime coming in, not on the
  crystal. The sum now takes in a ring as wide as the crystal.
- The keep was first counted in the dish's substeps; a run planet runs two
  engine ticks a game tick, so the field faded with a 1/e time of 10.0 s
  (four 5 s windows in each of three runs). Counted in engine ticks
  (`Engine::plant_sub`) it is 19.6 to 20.5 s.

The salt line went from 1.5 to the maths doc's 0.6: the s1 wipe laid
about 0.9 a cell, and 1.5 was never reached.

**Clearing test** (`LARDER_CLEAR`, one seed each, paired, today's main
with dread against the same build with `dread_life=0`; seconds after the
clearing ends; [raw](raw/dread-12-05/)):

| Case | Dead at the end (ring) | Far smell back (gain > 0) | 30 cells back | 100 cells back | Mean cover 20-60 s |
|---|---|---|---|---|---|
| s2, a 5% remnant, home crystal | 236 | 42 s (clock 7 s) | 9 s (clock 18 s) | 55 s (clock 32 s) | 25 (clock 61) |
| s1 crystal 1, beside the body | 1,067 | held again first | 5 s (clock 5 s) | 28 s (clock 16 s) | 193 (clock 304) |
| s1 crystal 8, at the fringe | 373 | 38 s (clock 8 s) | 115 s (clock 49 s) | never in 150 s (clock 151 s) | 5 (clock 11) |

- The deciding measure named on 12-04 (30 cells back) is split: later on
  the fringe crystal (115 against 49 s), the same beside the body, sooner
  in the remnant (9 against 18 s). The remnant's 30 cells are the 40 to 60
  walkers left round the rim, which walk in on the crystal's own scent
  whatever the far smell (cover there flickers 0 to 40); its body comes
  back with the far smell, at 55 s against 32 s.
- Beside the body, refilling by births at its edge is slowed by the salt:
  the ring's dead (about 0.7 a cell on average at the end, more near the
  rim) is over 0.6 for a few seconds, and the mean cover over the next 40 s is about two thirds.
- His 06:04Z game, predicted (not replayed): 7,000 dead in 30 s, a few
  thousand in the ring at 1:30, silent about 20 ln(3,000/57) = 80 s, to
  about 2:50, full about 3:30. On the clock it was silent to 1:45.
- Three paired cases, one seed: no sign test. A census of planets with the
  run bot is the next measure if the owner asks for one.

**Frame cost** (not timed, no GPU here): the trail pass reads and writes
two more words a cell an engine tick (an exchange of the kills, a store of
the field); each kill adds 9 atomic adds; each parent ready to divide
reads one word; `pilesum` reads (4r + 1)^2 words a crystal, r its radius in
fine cells, twice a tick. Two more W x H blocks of u32 (8 bytes a cell).

**Not drawn yet.** The stain is a field the screen could show (his rule
that the picture is the data); the Look lane's call.
