# The slime's behaviour: a plan (2026-11-30)

A copy of the Claude Doc [The slime's behaviour: a plan](https://claude.ai/artifact/AGnUESaQGq7BnBQXVidCj4),
kept so the plan outlives claude.ai: the 19:40Z plan with Scott's answers,
corrected and reordered after the [independent review](review.md) (about
20:00Z) and his 19:54Z card. Where the two differ, *After the review* holds.
The two pictures it shows are the 1:00 and 5:00 stills of the 10-minute run
described in [README.md](README.md).

## The short answer

On planet 2 the slime skipped crystals it could reach because, since 11-21,
crystals never run out, and three of the drives that used to pull the slime
outward quietly stopped working when that rule landed. All three were written
for crystals that empty:

- **The food smell** marks a crystal "reached" the first time a tube touches
  it and dims it to 15% for good. A crystal the slime holds and a crystal it
  lost an hour ago smell the same, so the smell never says "that one is free,
  go".
- **The far smell** leads hungry walkers to "fresh" crystals, meaning ones at
  99% charge or more. Under the new rule every crystal is always full, so it
  leads them to the *nearest* crystal, which is usually one they already sit
  on.
- **Specks**, the scouts that fly off to land on far food, pick a crystal at
  80% charge or more, which is now every crystal, so they aim at the nearest
  one too; and the tether (11-18) holds them to the body, so few get
  anywhere.

What is left to push the slime outward is the explorers' wander (young walkers
that avoid smell) and plain edge growth, and neither knows where food is. On
top of that, the Sprawler's threads and explorers walk off the crystals it
holds, the hold test flips a crystal in and out of the count, and the ceiling
(how big the slime may grow) falls each time it does.

Did it limit its growth? Not in the first 10 minutes: the slime stayed under
its ceiling every second, and births were held by room to bud and by free
places in the walker list (the review's findings 1 and 2). It would have from
about 11 minutes, when it reached the 50k ceiling its two crystals gave. And
since three big crystals filled its 3x roof, the other eleven gave it no
reason to grow; Scott's card (19:54Z) changes that: each crystal grows it.

The plan fixes the crystal economy first (each crystal knows whether it is
held, lost or never touched, and the smells and scouts use that), then gives
the slime a small colony mind: a stance (hungry, settled, threatened) that
every drive reads, taken from how real *Physarum* trades exploring for
exploiting.

## After the review (2026-11-30, about 20:00Z)

The [independent review](review.md) found the plan would not make a slime take
every crystal: births, not crystals, held growth in the first 10 minutes; a
birth needs both a free cell and a free place in the walker list, the second
rarer as the slime nears 3x; specks are tethered to the body; most of the
Sprawler is well fed and turned away from crystal smell; and a stance that
settles near the ceiling would settle at three crystals. Its main claims were
checked again in the code and logs before this section was written. Scott's
card (19:54Z): **each crystal grows it**. The order now:

1. **Counters** (a slim E2): births failing at the free cell and at the walker
   list; how each speck trip ends (on its aim, elsewhere, gave up); the fed
   share; explorers; each crystal held, lost or never touched.
2. **Three control runs**, slime alone on planet 2 to 10:00, 2 seeds each:
   the Sprawler's shuttle off (`set=thread_shuttle=0`); far-smell sources
   only the crystals it does not hold; births scaled to reach the pace.
3. **Build** (each lands on, with a "what is new" line):
   - **Each crystal grows it** (Scott 19:54Z): the ceiling's density is set
     per planet so its 3x roof needs about three quarters of the planet's
     crystal charge, not three big crystals; the landing floor stays.
     `ceiling.rs`.
   - **The far smell leads to crystals it does not hold** that still have
     charge (not ones the squad drained), read by every calm walker, more
     strongly the larger the share of reachable charge it lacks. When it
     holds them all, the far smell's sources become the squad's pumps and
     soldiers: never idle, in one existing field, with no stance.
     `gpu/larder_world.rs`, `engine.wgsl` (`sense`), `raids.rs`.
   - **Crystals it does not hold smell full again**: a held bit the CPU writes
     each second, read by `scent`, in place of the `reached` latch for
     crystals (held ones stay faint: the 11-07 and 11-10 dead ends).
   - **An unguarded crystal is easier to retake**: its need is capped at a
     fixed count (about 40 cells); the guarded rule and the fall rate stay.
   - **The Sprawler's shuttle stops pushing away from crystals it does not
     hold**, if the control run shows it matters.
4. **Births**: the counters' numbers go to Scott before any change, since
   faster growth trades against "cuts stick" (11-29). The dead ends to
   respect: 11-22 room, 11-22 lanes, 11-24 growth and shrink.
5. **Specks** keep the tether (11-18). After step 3, measure whether they
   still matter; if so, a group leaves as one band from one edge spot.
6. **Phase B** becomes a few colony numbers the walkers and timers read
   (share of reachable charge it lacks, how far under its ceiling, how fast
   it is losing walkers or crystals), sliding, not four words; nearness to
   the ceiling never means "settled" while free crystals remain. The hunt's
   pull is not lowered (Enemy's hunting slime, 11-28).
7. **C, D, E** as below, D with every tier ending on every crystal.

Added risks: a slime holding many crystals queues hearts (one per crystal
packed 120 s) and rings each held crystal with a fort wall, which bears on
Milestone 2's tests 1 (the bot wins, no soft lock) and 3 (the difficulty
curve); the far smell read by every calm walker is timed on the 1070 (test 5
had 0.3 ms to spare); all three off-by-default switch places are taken, so
everything lands on.

Measures: the share of the planet's crystal charge held at 5 and 10 minutes,
and births achieved over the pace, on paired seeds (planets 1-3, idle and
greedy, sign test); speck trips by how they end; *never idle* as: in any 60 s
it takes a crystal, advances its front, or attacks; and long runs alone (30-40
game minutes, on Scott's PC or GitHub) per slime type: time to hold every
reachable crystal and to 90% of its roof.

## Scott's answers (11-30, 19:35Z)

1. **How many crystals should a slime want?** Each slime type its own way, but
   "given time (and no solider pressure) every slime should eventually take
   all the crystals and grow to max size." So the types differ in how fast
   they spread and how they hold, not in where they end: a slime left alone
   ends up holding every crystal at its 3x size.
2. **What should it do when he is far away?** Expanding to new crystals and
   digging in, coming to attack his soldiers, or searching out his pumps all
   work; "sitting and doing nothing is not acceptable." Principle 10; the
   stance (phase B) always has a goal.
3. **What should it do when it loses a crystal?** "Both are fine and
   different slimes and different situations should call for different
   reactions." Counterattack or pull in becomes part of each type's
   temperament (phase D) and of the stance (threatened or starving).

What this changes: reaching full size is a goal, so B4 (room to bud) moves up,
and its growth is measured against "every crystal, full size, eventually"; any
change to growth speed still goes to Scott first. Phase B gains *never idle*:
holding every crystal it can reach at full size, it goes after his soldiers or
pumps (the hunt and raids exist; B makes them fire on the stance, not only in
reach). Phase A starts now, landing on with a "what is new" line.

## How the slime decides where to go today

**The walker level** runs on the graphics card every step. Each walker reads a
few fields ahead of it and turns toward the best reading.

| Pull | Who follows it | What it points at | How far it reaches | Since crystals stopped running out |
|---|---|---|---|---|
| Trail | every calm walker | where slime has already been (its tubes) | local; fades 5-20% a step | works as meant |
| Food smell (`scent`) | every calm walker; a full Sprawler walker reads it backwards (x -3) | crystals; one a tube has touched smells at 15% for good (`fed_scent`) | spreads about 3 cells, read up to 36 | held and lost crystals smell the same, faint |
| Explorers | young walkers, under `explore` steps old | away from every smell | wherever they wander | the only outward push left, and blind to food |
| Far smell (S2) | walkers at least half hungry | walking distance to crystals at 99% charge or more | the whole map | every crystal is a source, so it points at the nearest |
| Specks | 1 in 20 walkers on a crystal or in a crowd, checked every 300 steps (planets 1-2) | the nearest crystal at least 30 cells away, but steered down the far smell | the whole map | steered to the nearest crystal, which is the one they left |
| Hunt, prey trail, news | calm walkers | the squad | a disc round the squad | works; the strongest pull on the map |
| Lure | calm walkers in its reach | the squad's lure | the lure's ring | works |
| Raids, surges, waves, panic | walkers sent by the CPU | the squad, its buildings, a crystal | the whole map | work |
| Lumps (bosses, hearts, strikers), heartbeat, streams | their members | their body | their body | work |

**The colony level** runs on the CPU about once a second, as some 20 separate
timers (`turn.rs`). The one that sets growth is the ceiling (`ceiling.rs`):

- A crystal counts as **held** when walkers cover 10% of its cells (let go
  under 5%), smoothed over 5 s; unguarded crystals need far less.
- Held crystals' charge sets the **ceiling**: how many walkers the slime may
  have, up to 3x its landing size.
- Under the ceiling, births are held to a **pace** of 0.5% of its walkers a
  second ("cuts stick", 11-29).
- Over it, upkeep rises up to 3x and the ceiling may fall 5% a second.
- A walker with no news of food for 150 steps may **wither**; one at zero
  energy may **starve**.

**Missing between the two:** no walker reads the colony's state, and the
colony's timers each decide alone.

## Findings

See [README.md](README.md), *Findings* (corrected after the review), for the
numbers. In short: it landed on 4 crystals, held 2 of 14 from 3:42 to 10:00
and lost its home at 2:29; its specks are stuck (up to 3,564 at once, over 85%
past 100 steps, held to the body by the tether); the far smell points at
crystals it has; a lost crystal smells like a held one; growth was held by
births (room to bud and free places in the walker list), not food or the
ceiling; the cover on a crystal swings; three crystals fill the 3x roof; 79%
of the Sprawler is well fed by 10:00 and turned away from crystal smell; the
colony and its walkers do not talk.

## What real Physarum does, and what the game takes from it

Fun before fidelity (11-10); a source of ideas, not a bar.

| What the real slime does | What the game could take |
|---|---|
| Shapes its network to its food: long, thin, sparse on poor ground; short, compact, thick-veined on rich (Patino-Ramirez et al. 2021). | Under its ceiling it should reach out thin; at it, pull in and thicken on its crystals. |
| Avoids ground it has explored, by its own mucus (Reid et al. 2012); on bad ground stays on old mucus (Patino-Ramirez et al. 2019). | Explorers could read "searched" (old trail, no food) apart from "home" (trail with food). |
| Searches in self-avoiding runs and tumbles; bigger cells go further (Tröger et al. 2024). | Scouts run straight and turn rarely; a big slime scouts further. |
| Remembers food in tube width (Kramar & Alim 2021); veins adapt with a 1-3 min delay, clusters collapse in avalanches (Marbach et al. 2023). | A lost crystal stays remembered a while; idle tubes thin after a delay. |
| News of food rides the flow and boosts its own transport (Alim et al. 2017); peristalsis tuned to size (Alim et al. 2013). | The news field could carry "a new crystal was found here". |
| Trades speed for accuracy under stress (Latty & Beekman 2011a); takes worse food to avoid light (Latty & Beekman 2010). | Starving or attacked: rush the nearest food. Fed and calm: pick the best. A stance read by every walker. |
| Values options against each other (Latty & Beekman 2011b); positive feedback's accuracy depends on its strength and the number of options (Nicolis et al. 2011); exploits a bandit in proportion to reward (Reid et al. 2016). | Crystals worth more when far from danger and paid off before; spread effort by return. |
| Habituates and recovers (Boisseau et al. 2016), passes it on by fusion (Vogel & Dussutour 2016), anticipates periodic shocks (Saigusa et al. 2008). | The Grudge does this; other tiers could learn the squad's habits. |
| Individuals differ: bold and shy types (Vogel et al. 2015, 2018). | Each tier a temperament. |
| Solves routing: mazes (Nakagaki et al. 2000), rail-like networks by thickening tubes that carry flow (Tero et al. 2010). | Tubes between held crystals become roads, worth cutting. |

Three ideas recur: explore when poor, exploit when rich; the body is its
memory; one body, one signal.

## Design principles

1. Read a crystal by who holds it, not by its charge.
2. One stance for the whole colony, read by every walker and timer.
3. Reach out when poor, pull in when rich.
4. The memory is on the ground (searched, lost, roads), visible and fading.
5. Losing ground is an event you can see (counterattack or visible withdrawal).
6. No cliffs: thresholds slide.
7. Tiers are temperaments: same rules, own dials.
8. Fun first.
9. Scott's rulings hold: crystals run out only by his drain; size follows held
   crystals up to 3x; tough slime still attacks; Noita-style balance; new rules
   on the GPU only.
10. Never idle ("sitting and doing nothing is not acceptable"): it always has
    a goal: take a free crystal, dig in, or come for his soldiers or pumps.

## The plan in phases

The 19:40Z phases, kept for their detail. *After the review* above changes
the order, A1, A4, B, D and the measures.

Each step lands on by default once it works, with a "what is new" line, and
goes back if it plays worse. GPU only for new rules.

### Phase A: crystals that never run out

Goal: a slime with room to grow goes and takes free crystals, and keeps the
ones it has.

| Step | What changes | What you will see | Files | Size |
|---|---|---|---|---|
| A1. A steadier hold | Held at a fixed number of covered cells (about 40, or 10% if fewer), let go under half that, smoothed over 15 s instead of 5; the ceiling falls at most 2% a second. | The gauge's ceiling stops jumping; one thin moment no longer starves the slime. | `ceiling.rs` | small |
| A2. Crystals know who holds them | Held, lost (with how long ago) or never touched. No slime on it for 20 s: full smell back (scent review idea 8). Held crystals stay faint (dead ends). | Slime near a crystal it lost turns back after about 20 s. | `ceiling.rs`, `engine.wgsl` (`trail`, `scent`), `gpu/larder_world.rs` | medium |
| A3. Far smell to free crystals | Sources: crystals the slime does not hold, not crystals at 99% charge. | Tongues from its pads toward the nearest free crystal. | `gpu/larder_world.rs` (`fresh_crystals`), `raids.rs` | small |
| A4. Scouts that arrive | A speck leaves from the body's edge (the 11-15 dead end's re-test condition), runs for the nearest free crystal, lands only on one it does not hold. | Beads running out in fairly straight lines; a new pad where they land. | `engine.wgsl` (`ripen`, `roam_pick`, `sense`) | medium |
| A5. A garrison | A full Sprawler walker on a held crystal with thin cover stays instead of shuttling out. Tried 11-24 with no effect under the old hold; re-tried only on top of A1, dropped if still nothing. | Thick pads with threads between them. | `engine.wgsl` (`sense`) | small |

Measured by: crystals held at 3, 5 and 10 minutes alone; seconds with the
ceiling below its size; specks that reach their aim; minutes to its roof.
Paired seeds, planets 1 to 3, squad idle (kept going) and greedy bot.

### Phase B: one stance for the colony

- B1. The stance, once a second: hungry (well under its ceiling with a free
  crystal in reach), settled (near its ceiling), starving (over it),
  threatened (losing walkers or a crystal fast). One word to the GPU.
  `ceiling.rs` or a new `colony.rs`.
- B2. Walkers read it. Hungry: every calm walker leans down the far smell a
  little, more scouts, a thin far-reaching network. Settled: fewer explorers,
  threads between its crystals, thicker pads. Starving: pull onto held
  crystals, far parts wither first. Threatened: speed over care, nearest
  food, panic and surge. `engine.wgsl` (`sense`, `life`).
- B3. Timers read it: raids, surges, waves, fruiting, bosses check the stance
  before firing, one timer at a time, each on paired seeds. `turn.rs`,
  `raids.rs`, `bosses.rs`.
- B4. Room to bud: push walkers out of a packed pad (the stream switch does a
  version) or bud one cell further out. Changes growth speed: Scott's OK first.
- Never idle (Scott 11-30): at full size holding every crystal it can reach,
  it goes after soldiers or pumps.

### Phase C: the body's memory

- C1. Roads: tubes carrying food between held crystals thicken (Tero et al.),
  with the Look lane's veins work.
- C2. Lost crystals fade back in over 20 to 60 s.
- C3. News of a find through the news field; the body leans that way a few
  seconds.
- C4. Searched ground: explorers avoid old trail that led to no food (Reid et
  al. 2012).

### Phase D: each slime its own temperament

Each tier's dials: how fast it spreads and how it holds (all end holding
every crystal at full size, Scott 11-30), how far it scouts, when its stance
turns, counterattack or pull in on a loss. The Sprawler grabs loosely; the
Trunk spreads slowest, walled in (Scott 11-18), but in time it too holds
them all. `tiers.rs`, `run.rs`. No new rules.

### Phase E: readable and logged

- E1. Scouts, pads and roads are walkers; no drawn-only marks. A held-crystal
  count on the gauge is the Look lane's call.
- E2. Log: per crystal each 10 s cover, held, guarded, state; per second the
  stance, ready parents, births, deaths, scouts (sent to the play log thread).

## How each step is judged, and the risks

Every step: film planets 1-3 at 1:00, 3:00, 5:00 (idle and greedy, zoom 6
and 12); name the deciding measure first (paired seeds, sign test); smoke
checks (idle doesn't win, no game over in under a minute, no soft-lock);
frame cost on the 1070; no tuning of difficulty numbers without Scott's OK.

| Risk | Why | What we do |
|---|---|---|
| Too strong | A slime that takes every crystal denies ground and resists starving. | 3x roof stays; tier dials; retune after he plays it. |
| Piles onto food, stops spreading | 11-07 and 11-10 dead ends. | Held crystals stay faint; only lost and untouched call. |
| Scouts still change nothing | 11-15 dead end: specks inside a packed body had no way out. | A4 picks edge walkers and a target the far smell leads to; measured by arrivals. |
| A cliff swapped for a cliff | Shared energy and the hold test flipped at thresholds. | Thresholds slide; measure seconds below the ceiling. |
| The hunt drowns it out | The hunt is the strongest pull. | Judge with the squad alive too; the stance can lower the hunt's pull while hungry and unthreatened. |
| Frame cost | More reads. | Stance is one word a second; far smell map exists; A4 and C3 timed on the 1070. |
| Other lanes' files | `turn.rs`, play log (Engine); veins (Look). | Small pull requests through the coordinator. |
