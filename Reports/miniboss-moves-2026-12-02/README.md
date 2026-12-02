# Mini-boss moves (2026-12-02)

The owner, 12-02 00:21Z: "In my play, I haven't noticed big differences
between them other then color, but they should behave different, they
should be better at getting to the soldiers or base." The behaviour doc
(https://claude.ai/artifact/KhWzJtJEAG4yJftix66a9e) proposed one
signature move per kind; he picked "All six, in the doc's order" (card,
00:28Z). This folder holds the measurement and the first step.

## Before: what his play logs show

His 26 play logs from 11-26 to 12-01 (planets 2 to 6), the `boss` lines
every 5 s, read with `tools/bosslog.py` and `tools/bossmove.py` (argument:
the folder of logs). World units; a soldier walks 20 a second.

| Kind | Formed | Broken / Spent / Fizzled | Formed this far (median) | Closest (median) | Within 30 | Pace | Closing | Stuck |
|---|---|---|---|---|---|---|---|---|
| Hunter | 17 | 6 / 7 / 4 | 293 | 77 | 2 of 14 | 3.2 /s | 1.0 /s | 16% |
| Pinwheel | 25 | 11 / 8 / 6 | 117 | 41 | 3 of 19 | 2.0 /s | 1.0 /s | 21% |
| Sapper | 8 | 5 / 3 / 0 | 214 | 48 | 2 of 8 | 1.8 /s | 0.2 /s | 33% |
| Leech | 14 | 5 / 9 / 0 | 140 | 81 | 3 of 14 | 0.6 /s | 0.4 /s | 49% |
| Wanderer | 17 | 4 / 11 / 2 | 185 | 44 | 3 of 15 | 1.2 /s | 0.6 /s | 30% |
| Mortar | 9 | 8 / 1 / 0 | 108 | 45 | 1 of 9 | 1.7 /s | 0.0 /s | 8% |

No soldier was bitten to death by a mini-boss in those logs (three fell
within 40 units of a hunter, all burned by his own fire).

## Step 1: form at the front, and the Pouncer

What was built is in `wiki/world/run.md`, *Mini-boss moves*. Staged on
planet 2 (`run=1795119328:2 mode=squads hand=greedy set=boss_kind=1
set=boss_every=25 set=boss_first=15 set=boss_first_sd=0
set=boss_pounce_every=8 set=boss_front=30 set=boss_front_crowd=0.5`,
lavapipe; step 2 of a run sits below curve place 2, where the run gives
no mini-bosses, so the keys stand in for planet 3's): the hunter formed
112 units from the squad (the logs' median 293), walked to 49 in 9 s,
crouched, leapt at 0:30 from 216,124 to 174,148 with 1,245 members and
landed on the squad; two soldiers fell to it by 0:32. Before the pounce
the line was blocked by rock from 97 to 65 units, so it walked.

| Clip | Zoom | What to look for |
|---|---|---|
| [pounce-z6.mp4](pounce-z6.mp4) | 6 | 0:26 to 0:33: the violet body comes down the slope, sits still and tight (the crouch), streaks across in one throw and lands on the squad by the crystal |
| [pounce-z12.mp4](pounce-z12.mp4) | 12 | the landing, close |
| [pounce-z6-strip.jpg](pounce-z6-strip.jpg) | 6 | 28.9 s crouching, 29.8 s, 30.4 s in the air, 31.1 s landed |

The CPU test `a_pouncer_crouches_then_leaps_at_its_prey`: leapt 26.5
cells, landed 6.6 from the spot.

Cost: all of it runs once a game second on the CPU (one push burst a
pounce, a line test a second while in reach); nothing a step.

The two pounce clips were re-encoded on 12-02 in time order (the first
encoding put the whole-second frames first, a half-second flicker at the
start). They were filmed at `pounce_fling` 3, before it dropped to 1.5
for a slower, more readable flight (the look thread's ask).

## Step 2: the Burrower

What was built is in `wiki/world/run.md`, *Mini-boss moves*. Staged on
planet 2 as step 1, with `set=boss_kind=3 set=boss_burrow=3
set=boss_burrow_hold=0.15` (greedy hand, which builds no walls, so the
sapper hunts): the sapper of 1,245 dived at 0:22 112 units from the
squad as a seed of 209, ran 76 units in 5 s (15 a second; the same
sapper walking made 48 in that time), hung on rock at 204,84, and rose
at 0:33 when its 10 s were up, 50 units off, at 682 (the slime round it
was thin). Never judged broken while down.

| Clip | Zoom | What to look for |
|---|---|---|
| [burrow-z6.mp4](burrow-z6.mp4) | 6 | 0:22: the red body by the rock gap shrinks to a dark seed and races left along the tube; 0:33 it rises as a red body on the rock edge |
| [burrow-z12.mp4](burrow-z12.mp4) | 12 | the dive and the seed, close |
| [burrow-z6-strip.jpg](burrow-z6-strip.jpg) | 6 | 22 s whole, 23 s diving, 25 s and 27 s the seed racing, 34 s risen |

Until the look thread's buried look lands, the seed reads as a scatter
of dark walkers (its 3x pace spreads it: 2.3 to 3.8 times a packed
disc's spread against 0.8 walking).

Tried first and dropped: sliding its membership through the slime by
re-forming the lump five times a second down its way. On planet 2 it
was no faster than walking, since the slime ahead of a mini-boss is a
quarter as thick as the mini-boss ([dead end](../dead-ends.md)).

The CPU test `a_burrower_dives_as_a_seed_and_rises_its_size`: dives as
a seed and rises bigger; no race on the CPU engine, whose seed here is
8 walkers.

Cost: once a game second on the CPU (one lump form on the dive, one
grow on the rise); nothing a step.

### Follow-up from the look thread's film

On run 1795106014's planet 2 the seed spread from 2 to 4.6 times a
packed disc's in four seconds, a scatter of beads, and dived again the
second after it rose. It now re-forms round its centre each second down
(spread 1.25 to 1.4 on run 1795119328, where it raced 70 units in 3 s
and rose 27 units from the squad at 384) and rests 10 s after rising.

## Step 3: the Roller, and the mortar's tell and lead

Staged on planet 2 as above, `set=boss_kind=6 set=boss_roll_every=8`:
the pinwheel of 1,245 wound up at 0:30 about 56 units from the squad,
rolled at 0:32 and covered 30 units in 3 s (about 11 a second; with its
arms turning as it rolled, the first cut, 3 to 4), and rolled again at
0:42 and 0:53. The CPU test `a_roller_winds_up_then_rolls_through_its_prey`:
rolled 34 cells in 3 s from its wind-up, past where its prey stood.

| Clip | Zoom | What to look for |
|---|---|---|
| [roll-z6.mp4](roll-z6.mp4) | 6 | 0:30 the blue body stops and its rim darkens (the wind-up), 0:32 it pours straight down at the squad by the crystal |
| [roll-z12.mp4](roll-z12.mp4) | 12 | the same, close |
| [roll-z6-strip.jpg](roll-z6-strip.jpg) | 6 | 29 s hunting, 31 s winding up, 32 s, 33 s rolling, 35 s on the squad |
| [mortar-z6.mp4](mortar-z6.mp4) | 6 | 0:21 to 0:25: the mortar's throws with the lead on |

The mortar (`mortar_lead` 1) throws at where a soldier it targets will
be when the shell lands, from its walk over the last second, cut back to
a clear line in reach. The CPU test `a_mortar_leads_a_walking_soldier`:
a soldier walking 6 cells a second, thrown at 7.5 cells ahead of it
(at it with the lead off). The view gets move 1 for the second before
each throw.

Cost: once a game second on the CPU (a line test while in reach, the
soldiers' positions copied once a second); nothing a step.

## Step 4: the Siphon

Not filmed: on run 1795119328's planet 2 no hand that builds a pump
lived to the mini-boss (greedy builds none by 0:70; pumps, bot and
squadwork lost their squads by 0:30 to 0:52). The CPU test
`a_siphon_drains_a_pump_from_range_and_throws_again_when_cut`: the
leech threw its tendril from 32.5 cells, its tendril held the pump by
5 s while it stood 33.5 cells off (not sat on the pump), took the
pump's pay, and, its tendril cut, threw again 3 s later (its rest).

## Step 5: the Herald

The CPU test `a_herald_sends_the_slime_round_it_at_the_squad`: two
surges in 12 s at a rest of 4; a surge of 383 walkers closed from 32
cells to 9 on the soldier. On planet 2 (run 1795119328, `set=boss_kind=2
set=boss_herald_every=6`) the wanderer walked for its crystal past the
squad and its surges took 3 soldiers between 0:34 and 0:37 at
`herald_take` 1; it is 0.5 now.

Films at `herald_take` 0.5, 0:24 to 0:36 on the same run:
[herald-z6.mp4](herald-z6.mp4), [herald-z12.mp4](herald-z12.mp4) and the
strip [herald-z6-strip.jpg](herald-z6-strip.jpg) (0:26 to 0:34). The pale
wanderer walks for its crystal on the right while the slime round the squad
surges in at it from the left; the squad drops from 7 to 5 by 0:35.

## The adversarial review (12-02)

Two independent review agents (one on state and lump bookkeeping, one on
play and fairness) read the code of all six moves. The fixes, each in the
Siphon/Herald PR: a pouncer in the air was judged broken (its thrown
walkers uncounted; on the CPU, prey 60 cells off, quorum 0.2: Broken at
10 of 73 mid-leap, now none); a regroup while siphoning re-counted the
leech's first members (54 to 36, under `least` 40) and could fizzle it, as
it could a buried seed; the tendril held a lump after its pump was gone,
for the leech's whole life; a buried seed re-forming each second healed
its blows and could take walkers from a march, fruit, the heart or
another boss; the herald and a mortar's first throw had no tell; a roll
could overshoot into rock; the lead could aim off the map; members on a
throw's inner edge were flung (seen in the mortar's test once its first
throw moved). Left: the herald's surge bites as slime does (no line
check), `#[serde(default)]` on new fields (moot under bincode).

## Why they crawled, and the Siphon on the GPU (12-02, follow-up)

A boss's `pull` (30) is added to each member's smell readings, and in
thick slime the trail and food smell drown it. On run 1795106014 planet 1
(`hand=pumps`, `set=boss_kind=4 boss_every=25 boss_first=40
boss_first_sd=0 boss_front=30 boss_front_crowd=0.5 boss_siphon=30`) a
leech of 230 stood 15 s at (362, 44), 85 units from its pump, about a
unit a second. Same run: leash 3 alone, 20 units in 14 s; pull 300, 12
units a second, on its pump in 8 s. `pull` is 300 now. On the same rig
the leech threw its tendril at 0:53 (130 walkers, median 16 units from
the pump) and stole about 40 a second:
[siphon-z6.mp4](siphon-z6.mp4) (0:50 to 1:10, a frame every 2 s) and
[siphon-z6-strip.jpg](siphon-z6-strip.jpg) (0:50, 0:54, 0:56, 1:02). A
planet 2 hunter (run 1795119328, greedy, `set=boss_kind=1`) closed 16
units a second and pounced at 0:27.

## Shells that flew off and a seed that drained (12-02, the look thread's films)

Both on the look thread's planet-1 rig: run 1795038793:1, `hand=greedy`,
`set=boss_first=15 boss_first_sd=0 boss_every=30 boss_grade_lo=0.6`,
camera `centre=212,165,4`.

**Mortar** (`boss_kind=5 boss_mortar_lead=1 boss_lob_every=5`). It sat at
the mouth of the Drifter's rock ring, about 84 units from its target, and
checked only the middle line of its throw. The ring flies as a block (a
push), each walker on its own parallel line; those on the ring wall's side
struck the rock, took a new heading at random and flew on, over 100 units
east into the ring, where the shell's straight pull held them against the
rock. Its first shell's members read a median 98 to 120 units from the
target for their whole 8 s. Now the mortar throws only when lines across
its whole band (twice its body plus `shell`, at quarter steps) are clear,
a line that starts on rock counting clear as it carries no walkers;
otherwise it walks. On the same rig it walked 12 units out of the mouth
first; its first shell (172 walkers) closed from 92 to a median 16 units
of the target in 6 s, with three soldiers there cut from 70 to 35 health,
and the later shells landed 9 to 14 units off:
[mortar-band-strip.jpg](mortar-band-strip.jpg) (0:40, 0:42, 0:44, 0:46).

**Burrower** (`boss_kind=3 boss_burrow=3`). A buried seed re-forms each
second as far as holds `burrow_hold` of the size it dived at, and that
reach was capped at twice its present body: racing, the seed strings out,
the cap dropped more each second and the body shrank with it. On main:
95, 82, 25, 0 members a second apart, then a regroup. The cap is now five
packed radii of the seed it dived with (a racing seed spreads to about
three): the same dive held 73 to 117. That seed still rose at its 10 s
limit 82 units short of the squad, on bare ground, and was judged broken
(74 of 577), as the rule says a seed that rises where the slime is thin is.

## Making the moves distinct (12-02 afternoon, the owner's notes)

His notes after the look thread's films: the pouncer, roller and burrower
all "walk near them and then slightly surge towards them"; the siphon
should grow on what it steals and avoid soldiers; a second base attacker;
the herald should support the slime near it, not walk into the guns
alone. His card picked a new seventh kind for the base-wrecker. Each on
the planet-1 rig above (`boss_front=30 boss_front_crowd=0.5` added), lavapipe:

- **Burrower** (`boss_kind=3 boss_burrow=3`): the whole body (577) went
  down on its hunt, grew to 735 taking in slime on the way, crossed about
  100 units in 12 s with no shot landing, rose by the squad at 0:37 in a
  splash, and two soldiers died in the next two seconds.
- **Pouncer** (`boss_kind=1`): crouched at 0:32 about 80 units off, flew
  as one slab, landed 5 units from its mark at 0:36; 9 soldiers became 4
  by 0:38. Before the band check its first leap over the Drifter's ring
  wall came down 60 units short, strewn along its line.
- **Roller** (`boss_kind=6`): its wind-up now has arms (with no pull its
  arms had no lean at all); it rolled about 20 units a second into the
  squad, 4 s instead of 2.5.
- **Siphon** (run 1795106014:1, `hand=pumps`, `boss_kind=4`): there the
  soldiers stand by both pumps, so it hovers out of range (its counter).
  With `boss_siphon_shy=-1` it took 40 food a second and grew 165 to 362
  in 12 s under fire, then wiped the four soldiers by the pump.
- **Wrecker** (same run, `boss_kind=7`): with both pumps guarded it went
  in anyway; the squad of four was lost at 0:59.

Stills: [pouncer-leap-strip.jpg](pouncer-leap-strip.jpg) (0:33 crouched
top left, 0:34, 0:35 in the air, 0:36 landed with its splash) and
[burrower-whole-strip.jpg](burrower-whole-strip.jpg) (0:32, 0:34, 0:36
down and closing, 0:38 risen on the squad).

### Arms and a ring (12-02 evening)

The look thread's film of the Roller still had no arms at any step: a
dark blob with a pale ring while it wound up, dappled patches as it
rolled. The arms' lean alone never packed the members into spokes, and
at 0.2 turns a second they turned faster than the members could follow.
The engine now gives a turning body a star-shaped leash, sends a member
off an arm across to it, turns the pull outward along an arm, and turns
the arms at 0.06 turns a second. On the GPU test world the members'
three-arm measure went 0.15 to 0.20 (a still body 0.08), and a plot of
them shows three curved arms off a hub. The roll itself keeps no turn:
with it, a body of 577 rolled the wrong way and tore.

[roller-arms-strip.jpg](roller-arms-strip.jpg): planet-1 rig,
`boss_kind=6 boss_roll_every=8 centre=236,108,9`, 29.5 to 33 s every
half second. 29.5 and 30: the old blob with a pale ring at its middle;
30.5 to 32: the wind-up, lobes reaching out of the body; 32.5 on: the
roll.

The Wrecker now sits with its edge still at its building and spreads into
a ring round it, just past the building's touch, so its bite eats the
building, not a body piled on it. [wrecker-ring-strip.jpg](wrecker-ring-strip.jpg):
the planet-1 rig, `boss_kind=7 turret=120,140 centre=124,136,8`, 38 to
45 s a second apart: the turret shooting it on the way in, the ring
closing at 40, the turret's bar falling 300 to 40 in 5 s, gone at 45.
