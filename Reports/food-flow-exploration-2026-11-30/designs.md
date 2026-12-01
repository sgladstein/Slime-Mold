# Food economy: ten directions (2026-11-30)

A breadth helper's design paper for Scott, after the first exploration
([README.md](README.md)). Nothing here is built or run in the game.
**Checked** means I read it in the code or a report; **estimate** means
arithmetic or my own toy sketch (no space, three seeds; it matches the first
toy's spring numbers to within about 10 seconds).

Words: a **walker** is one particle of slime; **upkeep** is the food a walker
burns a second just to live (0.006, checked `shapes.rs:11`); a **spring** is a
crystal giving a fixed food flow a second, shared among the walkers drinking;
**K** is the most walkers the springs keep alive (flow / upkeep); a **bud** is
a child growing on its parent.

**First:** food can drive the slime only if food can run short. Today a walker
on a crystal cell eats 0.15 a second however many stand there (checked,
`engine.wgsl` `eat`), so every limit had to be counted. Direction 1 fixes
that; most others sit on top of it.

---

## 1. Springs: each crystal gives a fixed flow, shared

**Rule.** Each crystal gives flow = a x its charge a second. Each walker on
its cells takes min(eat, flow / drinkers). Numbers: *a* (one a planet, set so
three quarters of the charge feeds 3x the landing) and *eat* (about 4x today,
so planet 2's crystal 0 is fully drunk by about 190 walkers, not 760). Detail:
README sections 3-4.

**Seen and done.** Its size follows the crystals it holds, smoothly. Every
squad tool that touches a crystal touches its size: guarding cuts drinkers, a
drain lowers the flow as it goes, and a **pump drinks from the same spring**
(say a level-1 pump takes a quarter), so the slime round a pump thins and
pales through the fed swell, which already draws the body's energy (checked,
`view.wgsl:2480-2497`).

**Types.** Drifter: droplets sit on crystals and drink easily, so it is
always near K. Sprawler: thin over many crystals, each half-drunk, so it
gains a lot from each new one. Trunk: a big body packed round few crystals,
so its rim goes hungry and dull first.

**Rulings.** Crystals never run out: kept. Every slime reaches its most: yes.
Never idle: at K there is no surplus, so a new crystal is its only way to
grow. A cut sticks: **no** on its own; a deep cut comes back at a steady pace
while it drinks (README section 4). Direction 2 is for that.

**Risks.** The 11-12 cliff: "0.004 matches today's size but random's attacks
starve the whole mould on 9 of 16 seeds (shared energy runs dry everywhere at
once) ... A cliff, not a knob." Avoided only if drinking is easy (eat 4-8x),
so K depends on crystals held, not on how many walkers stand on them (#659).
Moving food to the far body is unmeasured.

**Cost.** Small to medium: `eat` and `pilesum` (Enemy), the ceiling off,
retuning the readers of energy. About two to three days for a lab test.

---

## 2. A bud clock: growing a child takes time

**Rule.** A walker that reaches birth energy (1.0) commits it to a **bud**:
the energy is locked (no sharing), the walker keeps walking, and the child
appears beside it after a random wait with mean *T*. Killing the parent kills
the bud. Numbers: *T* only (birth energy 1.0 and cost 0.2 stay, checked
`big.rs:1606-1607`). Landing walkers carry buds at random stages.

This is Scott's "general speed limit at how fast new walkers can be created",
as a rule each walker follows. The slime at most doubles every *T*; near K, food binds
instead. A small remnant grows slowly, a nearly full slime at food's pace:
today's shape, where a deep cut sticks longest.

**My sketch (estimate, three seeds, springs at eat 4x, one cut at K):**

| Bud clock | x landing at 1 / 2 / 5 / 10 min | 90% back after 25 / 50 / 75 / 90% cut | Mean energy at K |
|---|---|---|---|
| none (springs alone) | 1.22 / 1.53 / 2.67 / 2.85 | 1:10 / 2:05 / 2:40 / 2:56 | 0.48 |
| 150 s | 1.04 / 1.28 / 2.66 / 2.82 | 1:53 / 2:32 / 5:07-5:31 / 9:09-9:26 | 0.50 |
| 200 s | 1.03 / 1.24 / 1.91-1.98 / 2.79 | 2:16-2:19 / 4:20-4:33 / 11:28-12:56 / not in 15 min | 0.53 |
| Today, the game (planet 2 alone 11-30; cuts 11-29) | 1.09-1.13 / 1.13-1.26 / 1.35-1.61 / 1.91-2.78 | 1:41-2:43 / not back at 4:21 / - / - | 1.54 (toy) |

At 200 s the quarter and half cuts land where today's do, with no bank (the
energy waits in buds). The sketch's K jumps to 3x at 2:00, so its 5-minute
number runs high.

**Why the first toy found "time to mature does nothing":** its maturation was
an age a *newborn* must reach (checked, `foodflow/toy.py:112-113`, shared
scratch); old walkers still budded as fast as food allowed. A clock on every
bud differs. Its later, unpublished runs with a 139 s wait between buds also
found deep cuts stick.

**Seen and done.** A walker carrying a bud can be drawn (a fatter, brighter
dot), so a slime about to grow shows. Shooting a budding patch kills two
lives; the germ round could abort buds.

**Types.** Swarmer: short clock (100 s), a rabbit that floods back. Trunk:
long clock (250 s), slow to return but big. Sleeper: its dreamt buds (today
free, checked `engine.wgsl` `born`) get the same clock, so farming before it
wakes still costs.

**Rulings.** Cuts stick: yes, longer the deeper. Every slime reaches its
most: yes, later. No bank: yes. Simulation: buds are walkers' state.

**Risks.** No `dead-ends.md` line; the nearest is the 11-29 rejection of "a
flat bud chance at the pace, which starved every planet's slime from its
landing" (`wiki/model/growth.md`; the engine: "shared energy sits over
`birth_at` only for moments"). A bud locks its energy once committed, so
sharing cannot pull it under; only a game run proves that matters. The first
minute grows less (1.03x against 1.09-1.13x).

**Cost.** Small: one word a walker (an `age` buffer exists for explorers),
`breed` and `born` (Enemy); the bud's look (Look). Replaces the pace and the
birth lottery.

---

## 3. Veins: food flows along the tubes

**Rule.** Energy sharing between neighbours (`energy_flow` 0.05, even in every
direction, checked `egain`) is weighted by the trail in both cells, so food
moves fast along tubes and slowly across packed body. Optionally a walker that
passes food on lays more trail (Tero's *Physarum* networks: tubes that carry
more grow thicker), and the heartbeat (checked, `heart.rs`) pushes food out on
each beat. Numbers: base sharing, trail weight, trail from flow.

**Seen and done.** Supply lines thicken where food runs. Cutting a vein (a
wall, fire, a line of shots) thins the far end in proportion to the food it
lost, a spread, not a yes or no. Walls gain a siege use; the Cut card gets its
shapes.

**Types.** Trunk: its cords become real veins. Sprawler: many thin, redundant
threads, so one cut barely shows. Drifter: no veins, each droplet lives on its
own crystal, so cuts do nothing and you must take crystals.

**Rulings.** Simulation on screen: the veins are trail and energy, both data.
A cut sticks for the part beyond it. Never idle: unaffected.

**Risks.** Three dead ends point here. The one-body cliff's re-test: "when
sharing is capped per tick or falls off with distance, so a far arm can starve
while the core lives." The Trunk's veins: "*Re-test when:* food flows along the
trail's ridges (an Enemy rule)." The Cut card: "*Re-test when:* a slime spreads
in long veins between crystals." Against it: lossy sharing (11-13) "still died
all at once when its pool ran out ... and it cost shape C its size", and the
skirmish's supply lines, where "no paired measure moved". Veins are lossless
but directional; they could still collapse the network to one tube.

**Cost.** Medium: `egain` reads trail (cheap, it already visits eight
neighbours), trail deposit by flow, tuning; the streaming slime's `stream`
switch (11-28) is a relative worth testing beside it.

---

## 4. Larders: the slime banks food in a few organs

**Rule.** No walker banks: surplus flows into a **larder**, a lump on a
long-held crystal (the crystal heart is the natural host), which stores up to
a cap and pays hungry walkers back at a fixed rate. Numbers: cap, pay-in,
pay-out.

**Seen and done.** Larders swell as they fill. A cut slime regrows at the
pay-out pace while one lasts. Breaking it (the heart fight) takes the store:
a prize, and a choice of hitting it before or after a big cut.

**Types.** Trunk: one deep larder a body. Sporer: spends its larder on
fruiting. Sleeper: the sleeping crust is its store.

**Rulings.** It bends Scott's 21:56Z "If there is no banking it will help": the
bank comes back, but in a few places you can see and kill. Cuts stick only
while the larder is slow or broken.

**Risks.** The 11-29 finding that "at its ceiling every walker banked energy,
so a quarter cut came back in 2-35 s" (README section 2) is exactly what a
fast larder repeats. The bronze (condensing, thickening) was a stored strength
he took out on 11-16 ("Remove the bronze, keep the specks").

**Cost.** Medium to large: a store per heart, pay-in and pay-out passes,
`bosses.rs`, the view. **My view: weak as a foundation; a good heart upgrade
later.**

---

## 5. Hunger drives behaviour

**Rule.** Each walker's energy, and the colony's food balance (food in over
upkeep, the last 10 s, summed once a second), set a stance from fed to
starving. Each type maps it to its own acts: far smell weight, speck rate,
raid and hunt pull, spore rate, sleep chance. Per-walker hunger already
steers: scent weight rises as energy falls under `hunger_at` (checked,
`engine.wgsl:1783-1786`). Numbers: the window, two or three weights a type.

**Seen and done.** A fed slime builds (hearts, set-slime walls); a hungry one
reaches for free crystals and sends specks; holding them all, it turns on
pumps, which drink its food, then soldiers; a starving one does its type's
last act. Guarding crystals makes it hungry and dangerous; draining one sends
it at your pumps. Starving it has a price.

**Types.** Drifter: hungry droplets migrate to free crystals. Swarmer: hunger
is anger, it attacks. Sleeper: hunger hardens it into crust (low upkeep, waits
for food). Sporer: hunger fruits and throws spores at far crystals.

**Rulings.** Never idle: a slime with no surplus always has a goal. Every slime
takes every crystal: hunger is the pull. A cut sticks: neutral. Different
slimes answer a loss differently (19:35Z): built in.

**Risks.** Larder spores (11-11) failed because "no new food comes with a
spore"; *re-test when* "a spore brings or makes food". With springs, a spore
on an untaken crystal does. Larder crust turned wins into stalemates ("reader
mould wipes 13 to 2 of 16"). Fruiting under 60% of peak "answered a slime that
was not being beaten": read the food balance, not size. Overlaps phase B of
the behaviour plan; it should be the same number.

**Cost.** Small to medium: one sum a second, and weights on behaviours that
exist (`tiers.rs`, `run.rs`, the far smell, specks, raids, the hunt).

---

## 6. Metabolism as temperament

**Rule.** Each type has a tempo: upkeep and spring flow scaled together (same
K, different speed), its appetite (eat rate), its thrift (the barren-ground
factor, today 3x), its bud clock.

**Seen and done.** A fast burner regrows fast and starves fast when cut off,
so sieges and germ rounds pay; a slow burner barely regrows but outlasts a
siege. Germ and gas raise upkeep, so they hit fast burners harder.

**Types.** Swarmer 2x tempo, Trunk 0.5x, Sleeper 0.25x while asleep.

**Rulings.** Types differ in how they want crystals: yes. The rest unchanged.

**Risks.** Size upkeep in the skirmish: it "eased the snowball most but doing
nothing tied the best plans ... so the tools stop mattering". Upkeep raised at
landing cut the slime 29% by 1:00.

**Cost.** Small: rows in `tiers.rs`; the work is tuning. **My view: dials, not
a mechanism. Weak alone; the right way to give directions 1, 2 and 5 a
per-type flavour.**

---

## 7. Tired and rested crystals

**Rule.** Each crystal has a *freshness* between a floor (say 0.4) and 1;
flow is a x charge x freshness. Hard drinking lowers it, rest restores it over
a minute or two. Numbers: floor, tire rate, rest rate.

**Seen and done.** A hard-grazed crystal dims (its glow is its freshness). The
slime rotates between crystals: never idle, an opening each time it moves. A
pump on a rested crystal pays more; guarding rests one for a big drain.

**Types.** Drifter: grazing herds moving from crystal to crystal. Trunk: sits
on its crystals and keeps them tired, so it needs more of them. Sprawler: light
grazing everywhere, its crystals stay fresh.

**Rulings.** Crystals never run out: kept by the floor, but it **bends** the
11-21 ruling's spirit, since eating lowers the yield. A cut sticks: worse,
since a retaken crystal comes back rested and rich.

**Risks.** "Crystal should run out which forces you to expand" (11-11) was
replaced on 11-21; this brings a softer version back. Score v2 (11-12) shows
the trap if pumps tire crystals too: "the better the squad farmed, the less it
held". A second hidden number a crystal is hard to read.

**Cost.** Small in the engine (a pile word), Look for the glow, Squad for pump
income. **My view: interesting motion, second wave at best.**

---

## 8. Meat: bodies, Starfall and the slime's own dead

**Rule.** Today a fallen soldier and Starfall ore feed only the surge meter,
not the walkers (checked, `fallen.rs:12-15, 96-111`; `starfall.rs` header).
Make each a short-lived spring. Optionally **recycling**: a dead walker
leaves a share of its food (say 0.3) as a stain that fades over about 20 s and
neighbours eat; fire burns stains. Numbers: worths, the share, the fade.

**Seen and done.** Dead soldiers left in the slime grow it, so you recover or
burn your dead; Starfall is a race for both sides. With recycling, shooting
the middle feeds the rest and fire makes kills stick.

**Types.** Swarmer: floods to fresh kills. Grudge: feeds where it was hurt,
with its scar. Drifter: a scavenger.

**Rulings.** Every slime reaches its most: unchanged. A cut sticks: recycling
weakens it unless burned. Simulation: bodies, ore and stains are data.

**Risks.** Grass as food was a flood: "the mould filled all 50,000 slots by
15 s". Larder spores show new food is what a hungry answer needs, which meat
is. Recycling makes every shot partly refund the slime, which may feel bad.

**Cost.** Bodies and ore: small to medium (their eating already exists on the
CPU; the energy must reach walkers on the GPU). Recycling: medium (a field and
a pass). **Bodies and ore: good and cheap. Recycling: risky.**

---

## 9. Two foods: one to live, one to build

**Rule.** Walkers hold fuel (pays upkeep) and matter (needed to bud). Some
crystals give fuel, some matter (by crystal level, or a second kind), and
bodies and Starfall give matter. Numbers: matter a bud, the crystal mix, a
second sharing rate.

**Seen and done.** The slime can live on fuel crystals but grows only from
matter crystals. Deny matter and it stays alive and comes for them; deny fuel
and it starves. Two crystal looks.

**Types.** Sporer: spores cost matter. Trunk: matter-hungry. Swarmer: grows
from kills.

**Rulings.** Every slime reaches its most only if the map has matter: a level
rule. Others unchanged.

**Risks.** An open candidate tier ("two foods", mould-tiers review 2), not a
dead end, but it doubles the balance, against Scott's wish for a system that
needs no rebalancing with every change.

**Cost.** Large. **My view: rich, but wrong for now. Maybe one late tier.**

---

## 10. Waste: a crowded slime poisons its ground

**Rule.** Each walker lays waste into a slow field (fades over about 60 s);
upkeep rises with the waste under it. Numbers: lay rate, fade, upkeep factor.

**Seen and done.** A packed body thins itself; the slime must keep moving.
Old ground is stained (the field drawn).

**Types.** Trunk packs and suffers; Sprawler spreads thin and barely notices;
Sleeper's crust lays none.

**Rulings.** Never idle: helps. Every slime reaches its most: harder, since
waste lowers K where it packs.

**Risks.** It fights springs: walkers must stand on crystal cells to drink, and
waste punishes exactly that. The Jones growth-and-shrink trial: "Deaths in the
crowd uncover the crystal, so the ceiling and the food fall with them"; the
room rule (11-22) was not kept either.

**Cost.** Medium (a field and a pass). **My view: weak.** The useful half,
"explorers avoid ground that led to no food", is already the plan's phase C4.

---

## A readout, not a direction: the food gauge

The top bar's slime gauge shows now, landing, peak and most (checked,
`ui.rs:820`); the engine counts births, starved and withered (`wstat[16-18]`).
Two thin bars, food in against upkeep, and a bud count would say whether it
grows or starves and why; the fed swell shows where.

---

## Comparison

| # | Direction | Fun (new choices) | Readable | Balance risk | Cost | Fits the rulings |
|---|---|---|---|---|---|---|
| 1 | Springs | Medium: crystals and pumps set its size | Good (fed swell, gauge) | Medium (the cliff, far body) | Small-medium | Good; needs 2 for cuts |
| 2 | Bud clock | Medium: timing, budding targets | Good if buds are drawn | Low (one number, smooth) | Small | Very good |
| 3 | Veins | High: supply lines, sieges, cuts | Very good | High (food routing) | Medium | Good |
| 4 | Larders | Medium: a target with a prize | Good | High (the bank returns) | Medium-large | Bends "no banking" |
| 5 | Hunger stance | High: starving it costs you | Medium (seen in acts) | Medium | Small-medium | Very good (never idle) |
| 6 | Metabolism | Low alone | Low | Medium | Small | Good |
| 7 | Tired crystals | Medium: rotation, rest | Low-medium | Medium | Small | Bends "never run out" |
| 8 | Meat | Medium: bodies, Starfall race | Good | Low (bodies) / medium (recycling) | Small-medium | Good |
| 9 | Two foods | High | Low (two economies) | High | Large | Hard to balance |
| 10 | Waste | Low | Medium | Medium | Medium | Fights 1 |

---

## My picks: springs, a bud clock and hunger, with veins next

**How they fit.** Each answers one question, and together they replace every
counted rule but the slots. **Springs decide how big**: K comes from the
crystals held, so the ceiling, the 3x roof and the x3 upkeep go. **The bud
clock decides how fast**: no walker multiplies instantly, so cuts stick, deep
ones longest, and the pace and birth lottery go. **Hunger decides what it
does**: short of food, it reaches for crystals, then pumps, then soldiers,
each type its own way, so "never idle" is a consequence, not a timer. The
player reads all three on one gauge (food in, upkeep, buds) and the fed swell.
The squad's tools gain uses without new tools: guarding and pumping shrink it,
draining shrinks it slowly, kills set it back by the clock, and starving it
brings it to you. Metabolism (6) is how types differ inside these rules;
bodies and Starfall as food (8) slot in cheaply. **Veins (3) come next**, and
are the planned answer if the experiment's stop rule fires.

**The one experiment.** A lab branch, two to three days to the first pair:
springs in `eat` (eat 4x, calibrated for 3x at three quarters of the charge),
a bud clock with mean 200 s and staged landing buds, the ceiling, pace,
lottery and x3 off, slots kept, today's `hunger_scent` as the first hunger
rule. Runs as the README's: planets 1-4 x run seeds 1-4, the 11-29 cull runs
plus a drain of the biggest crystal at 2:00, paired against today, and planet
2 alone for 10 minutes. Measures, named first: (a) size at 1:00, 2:00, 5:00
within 15% of today's; (b) back to 90% after 25% and 50% cuts no faster than
today; (c) mean energy at its most under 0.7 (no bank); (d) alone, in every
60 s it takes a crystal or advances. A sign test needs 14 of 16 pairs a
measure (p 0.004, under 0.05 / 4). **Stop** if the far body starves while total
food covers upkeep; then try veins.

**Weak ideas, plainly.** Waste fights springs. Two foods doubles the balance.
Larders bring back the bank he wanted gone. Metabolism alone is dials. Tired
crystals add a hidden number and bend a ruling for motion hunger gives more
simply.

## What I could not check

- No game was run. Every growth number is from a toy with no space, no room
  test and perfect mixing; the 11-12 cliff and far-body starvation show only
  in the game. Frame costs are estimates (no GPU).
- Whether buds draw well and hearts can carry a store are Look's and Enemy's
  calls, unchecked. The first exploration's birth-cycle runs are unpublished
  scratch; I cite them only as agreeing with my sketch.
