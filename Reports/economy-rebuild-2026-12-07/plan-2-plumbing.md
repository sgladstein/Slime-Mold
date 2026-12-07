# A slime and food economy from the ground up

Plan 2 of three, written by the thread "Find what makes slime fights fun" (its own plan); the live doc with drawings is https://claude.ai/artifact/3m6N4cj4kZJjJqFmqTtRpe.


I would rebuild it around one idea: **the slime is a plumbing network, and food has to flow through it to reach any part of the body.** Crystals pour food into the walkers sitting on them. The food moves cell to cell along the tubes, fastest through thick ones. Every walker burns a little where it stands, a walker with spare food buds a new one beside it, and a walker with none dies. Nothing caps the size or the birth pace: the slime is as big as its tubes can feed.

Then everything the squad does has a cause you can see and an effect that lasts. Kill the walkers on a crystal and the slime's income drops. Cut a trunk and everything past the cut pales and dies in about half a minute. Clear the last crystal and the rest starves without a clean-up hunt. Regrowth comes only through tubes that still stand, so it is slow where you have fought and fast where you have not.

Behaviour comes from the same fields: hungry walkers seek food, fed ones hold the tubes, kills lay dread, and pumps make a noise the slime can smell. Slime types become different bodies (thin and fast, thick and slow, spore-throwing) instead of different scripts. About 8 numbers would replace the two dozen that set the slime's size today.

It is weeks of work, not days. It touches the Enemy lane's engine, every tuned planet and the bot. I would build it on a lab branch behind one Experiments row, test it on replays of your own games against the fun bands, and only then retire today's stack.

## What the design has to honour

The design keeps every standing ruling about the slime and the food, and turns two of them (behaviour from the simulation, and a speed limit on births) into its core.

| Ruling or goal | What this design does with it |
| --- | --- |
| Behaviour from the simulation only (12-04 19:02Z: "I am not asking for any hardcoded behaviors") | Every behaviour reads local fields: food in the body, trail, scent, dread, pump noise. The surge clock, the specks timer and the raids' CPU-picked targets go. |
| Everything on screen is the simulation (11-09, 11-10) | Tube thickness is drawn from how well a tube carries food, colour from how much food it holds. A cut branch pales because it is starving, not because a shader says so. |
| Crystals never run out from eating or pumping (11-21 06:30Z) | The slime drinks a crystal's flow, never its stock. Only the squad's draining empties one. |
| Size follows the crystals held; left alone, every slime takes every crystal (11-21, 11-30 19:35Z) | Size is what the slime drinks divided by what it burns. Spare food buds new walkers toward crystals nobody drinks yet. |
| "There can also be a general speed limit at how fast new walkers can be created" (11-30 21:56Z) | Births are limited by how fast food reaches a place through its tubes. No cap is needed. |
| Different slimes react differently to losing a crystal (11-30 19:35Z) | Types are different bodies (numbers) on the same rules, so one counterattacks and another pulls in. |
| "There should be no maintenance costs in this game" (11-14 04:53Z); pumps last forever (11-15 17:14Z) | Kept as they are. |
| Fun over fidelity (10-16) | The biology gives the rules their shape; the fun bands below set the numbers. |
| The five fun questions and their bands (12-06) | Targets for each are in *What it should do to the fun*. |

## Why today's economy fights itself

Each fix of the last three weeks created the next problem, so the slime's size is now set by a stack of caps, not by its food.

| Added | To fix | What it caused | Next fix |
| --- | --- | --- | --- |
| Shared food, `energy_flow` (11-13) | Holding crystals did not read | A cut piece lived 75 s or more on pooled food | Wither on a news-of-food signal (11-13) |
| Wither on news, not hunger (11-13) | Cut pieces did not read | A remnant touching any crystal never withers; a 180 s clean-up tail in his 12-04 log | None yet |
| Counted ceiling (11-21) | Size should follow crystals | The ceiling fell under the slime when a big crystal's cover dropped; map 6 died out | `ceiling_keep` (12-01) |
| Pace cap on the living, 0.5% a second (11-29, "cuts stick") | Births too fast | Kills inside a second reopened room: 66% of a heavy second's kills were reborn that same second (12-06) | Kills stick (12-06) |
| Food sets the size: springs, carry 2, faster sharing (12-01) | Size from food, not counts | Grew too fast, so the pace cap had to stay | The pace cap above |
| Full smell on lost crystals, part two (12-01) | Slime ignored free crystals | Cleared crystals retaken at once (12-04) | Quiet and ramp (12-04), then dread (12-05) |

**The root.** Income is set per crystal, and the body's food is one pot. Walkers carry it at about 30 dish units a second, share it with neighbours (`energy_flow` 0.12), and each holds up to 2 births' worth (`spring_bank`). So damage anywhere is refilled from everywhere, and only caps make progress stick.

A walker burns 0.0002 food a step, about 0.006 a second at 30 engine steps a second. Unfed, it lives about 170 s at 1 birth's worth and 330 s at the carry of 2. That is why remnants outlast the fight.

About two dozen numbers set the size today: springs K 1.5, drinkers a crystal, carry, sharing, upkeep, birth energy 1 and cost 0.2, starve, four wither numbers, seven ceiling numbers, kills stick, slots, barren upkeep, the Sprawler's fed line and crystal keep. On top sit behaviour clocks (surges at most 80 s apart on planet 1 and 30 s on planet 8, specks every 300 steps) and raid targets the CPU picks (`raids.rs`).

## The model: food flows through the body

Food lives in the grid, not in the walkers: it enters at crystals, travels through the slime's own tubes, and is burnt where walkers stand.

[Drawing, titled "Food reaches the front only through tubes the squad can cut": Crystal (yield Y a second, stock never eaten) -> Drinkers (at most d each, sap into their cells) -> Tubes (flow = G x difference, thicken with flow) -> Front (buds where sap > b, starves at sap 0); a Burn band above (every walker takes u a second from its cell); the squad's four actions push up into the chain: Pump on Crystal (takes a share of Y), Kill on Drinkers (food destroyed), Cut on Tubes (conductance gone), Dread on Front (stops budding there).]

Food enters only at crystals and leaves only as burn or new walkers, so each squad action breaks one link of the chain.

**State.** Each cell holds sap (the body's food there) and trail, which sets how well food passes through it. Each walker keeps only a small store, about 25 s of its own burn, so walkers no longer carry the body's food around. Each crystal has its stock (charge) and a yield Y a second.

**Six rules.**

1. **Drink.** Walkers on a crystal move food into their cells, each at most d a second, all together at most Y.
2. **Flow.** Sap moves between neighbouring slime cells by the difference times the conductance G. G grows with trail, and walkers lay more trail where food flows, so tubes that carry food thicken and unused ones shrink. Trunks form on supply routes, as in Tero's model of the real organism.
3. **Burn.** Each walker takes u a second from its cell.
4. **Bud.** A cell whose sap is above the bud cost b buds a walker into a free neighbour and pays b.
5. **Starve.** A walker in a cell with no sap lives on its store, then dies.
6. **Nothing else sets the size.** No ceiling, pace cap or kills allowance. Slots are only memory.

**On screen.** Tube thickness comes from conductance and colour from sap: fed amber, hungry pale. The simulation look already draws hunger, so the picture stays the data.

## Behaviour from the same fields

Every behaviour the slime has today can come from hunger, flow, scent and dread read where a walker stands, with no clock and no target picked by the CPU.

| Behaviour | How it arises | What the player sees |
| --- | --- | --- |
| Grow and explore | Spare sap buds walkers at the front; hungry walkers weigh crystal scent more (`hunger_scent` exists today) | Fronts push out where tubes are thick and fed |
| Choose crystals | A crystal smells of its undrunk yield (Y minus what is drunk): a held crystal smells faint, a free one strong | The slime spreads toward crystals nobody drinks |
| Retake a cleared crystal | It needs a fed tube to reach it: time = distance from the nearest fed tube / front speed, plus dread's life | Slow where you cut the supply, fast where you did not |
| Defend and counterattack | A crystal's drinkers die, sap there falls, and hungry walkers nearby seek it | A counterattack born of hunger; a type with a weak hunger pull draws back instead |
| Attack soldiers | Hunt and prey trail, as today | As today |
| Raid pumps | Each pump lays a noise field in proportion to what it draws; fed walkers read it as food smell (like Factorio's pollution, which spawners absorb before they send attacks) | Raids come from where the slime is fed and near loud pumps, in place of `raids.rs`'s CPU picks |
| Retreat and abandon | A cut branch's sap falls and it really starves; walkers in falling sap follow the sap gradient home | A branch pales, thins and pulls back within about 30 s |
| Stay away where it died | Dread as built on 12-05: kills stain the ground, no budding or drinking where it is high | Quiet after a won fight |
| Never idle | Spare sap always buds; with every crystal drunk the body sits at its intake and its front keeps probing | Pressure never stops while it has food to spare |

## The squad and the player's food

A crystal's yield becomes one contested resource: pumps and slime drinkers split it in proportion to what each draws. A pumped crystal under slime pays less, and clearing it pays in full while it starves the slime.

Pumps also make noise, so they draw raids: income with a risk attached. Hand draining and holding a crystal stay as they are.

The squad gets three verbs with different payoffs:

| Verb | What it does to the slime | How long it lasts |
| --- | --- | --- |
| Hold a crystal (kill its drinkers) | Its income drops at once | As long as you hold it |
| Cut a trunk | The branch past the cut pales and dies in about 30 s | For good, until the slime grows a new tube there |
| Kill mass | Immediate losses | Refills if the supply behind it still stands |

**Why progress sticks.** A kill destroys food. Regrowth needs supply, and supply runs through tubes you can cut. No cap is needed.

**What stops it snowballing.** A hungry slime seeks food harder, so a cut provokes a counterattack. Dread keeps the slime off ground where it keeps dying, and the slime re-routes around cuts with new tubes.

**An option for you to decide:** soldiers the slime kills feed it a little, so a lost soldier costs twice.

## The maths

Six short formulas set everything the fun bands measure, and each one has a single number you can turn.

**Steady size.** The slime is what it drinks divided by what a walker burns (n_c walkers drinking crystal c).

```latex
N^{*} = \frac{\sum_{c} \min\left(Y_c,\; d\,n_c\right)}{u}
```

**A crystal's reach.** A crystal's spare food keeps up a tube this many cells long (rho walkers a tube cell). Past it the tip starves, so the slime must take another crystal to go further.

```latex
R_c = \frac{I_c - u\,n_c}{u\,\rho}
```

**Starvation of a cut piece.** Its store over its burn. Aim for 20 to 30 s.

```latex
t_s = \frac{s_{\mathrm{store}}}{u}
```

**Regrowth after k kills.** Refilled only by what the standing tubes bring. Cut the feeding tube and the inflow drops to what other tubes carry.

```latex
t_r \approx \frac{k\,b}{F_{\mathrm{in}}}, \qquad F_{\mathrm{in}} = G\,\Delta s
```

**Retake of a cleared crystal.** The distance L from the nearest fed tube over the front's speed, plus dread's life.

```latex
t_{\mathrm{retake}} \approx \frac{L}{v_{\mathrm{front}}} + \tau_{\mathrm{dread}}
```

**End of a planet.** Once the last crystal's drinkers are gone, the rest starves on its own.

```latex
t_{\mathrm{tail}} \le t_s + t_{\mathrm{walk}}
```

| Quantity | Today | This design (prediction, to be measured) |
| --- | --- | --- |
| Life of an unfed walker | 170 s at 1 birth's worth, 330 s at the carry of 2 | About 25 s |
| Share of kills regrown (his 12-03 to 12-06 games) | 76% | 35-60% |
| Clean-up tail of a won round (same games) | 181 s | Under 120 s |
| Kills reborn the same second (12-06) | 66% | Near 0 behind a cut |
| Retake of a cleared fringe crystal (12-05 paired clearings) | 49 s on the old clock, 115 s with dread | Distance / front speed + dread, 40 s or more |
| Numbers that set the size | About 24 | About 8: Y, d, u, store, b, conductance, trail-from-flow, front step |

The predictions above are arithmetic, not runs. A first toy model of both slimes under one squad script was too sensitive to its made-up start state to show here; building one that matches today's replays is stage 1 of the plan below.

## Slime types as bodies

Each slime type becomes a different body on the same six rules, so its weakness is something the player can read and use, not a script to learn.

| Type | Body | What differs in the numbers | How it fights |
| --- | --- | --- | --- |
| Drifter | Round droplets on crystals, thin links | Weak tubes (low conductance gain), fast front | Spreads quickly; any cut kills what lies beyond |
| Sprawler | A fast thin mesh over the map | Cheap buds, low burn, long reach | Covers ground, slow to refill once cut |
| Trunk | A few big bodies joined by long cords | Strong tube growth, slow front; its hardened cords are its walls | Hard to cut, slow to spread; starve it at its crystals |
| Swarmer | Many small, short-lived walkers | Small store, fast budding | Refills fast and starves fast: hit it where it drinks |
| Sporer | A body that throws spores | Spare sap becomes spores that fly and land | Seeds new bodies without tubes, so cuts do not isolate it |
| Sleeper | A body that rests | Turns dormant when sap falls (no burn), wakes on food | Survives cuts; strike while it sleeps or keep it hungry |
| Grudge | A body that remembers | Reads dread as a pull, not a push | Comes back to where it was hurt |

**Depth.** Deeper planets get richer crystals, cheaper burn and stronger types. The landing is a stock of food, not a size, so a deep slime arrives with more to spend and spends it through the same rules.

## What it should do to the fun, and the risks

The model gives each of the five fun questions a mechanism you can point at, with a band to measure it against.

| Question | What the model gives | Measure and band |
| --- | --- | --- |
| Close: does a planet end well? | The last crystal falls, the rest starves on its own | Clean-up tail under 120 s |
| Effect: do my actions matter? | A cut pales the branch within seconds; kills stay dead behind a cut | Regrowth share 35-60%, treadmill under 15% |
| Read: can I see why? | Thickness is flow, colour is hunger; the cause shows before the effect | Approach window 5 s or more |
| Breathe: do I get lulls? | Re-routing round a cut takes time, and dread holds the ground | Longest lull 40 s or more |
| Choose: are there real options? | Hold, cut, kill and pump are different trades | Orders a minute 18 or more |

**Risks.**

- **Size of the work.** Weeks, not days. It touches the Enemy lane's engine and means retuning every planet and the bot.
- **Snowball.** If cuts compound too well it gets too easy, as his 11-22 to 11-28 games were. The counterattack from hunger and re-routing are the brakes.
- **Flow speed.** One conductance number decides whether sap is too slow (fronts starve) or too fast (one pot again).
- **GPU cost.** About one more trail-sized pass a step. It must be timed on the GTX 1070.
- **Chaos.** Runs part from tiny changes, so every claim needs paired seeds.
- **The look.** Sap must read clearly on screen, or cuts will feel like nothing happened.
- **Traits.** Sleep, spores, grudge and hardening are built on today's rules and need re-expressing.

## How I would build it

Six stages on a lab branch, each with a gate it must pass before the next starts; today's game is untouched until the last.

1. **Measure today (1 day).** A toy model plus replays that time how fast a cut piece starves and how fast food reaches a wound today.
   - Gate: the toy and the replays agree on today's numbers within 20%.
2. **The core on the GPU (about a week).** Sap field, drink, flow, burn, bud and starve, behind one Experiments row, with no caps.
   - Gate: left alone it takes every crystal within 10 min on 4 planets; idle does not win; a replay of his 12-06 planet 1 gives regrowth 35-60%, a tail under 120 s, and size at 3:00 within 20% of landing.
3. **Behaviour on the same fields.** Scent from undrunk yield, pump noise in place of `raids.rs` targets; the far smell's quiet and ramp, the specks timer and the surge clock deleted.
   - Gate: a cleared crystal stays free 40 s or more after a won fight, and raids still come.
4. **Types as bodies.** Each type re-expressed as its numbers and traits.
   - Gate: each type stands apart on the fun metrics.
5. **The look.** Thickness from conductance, colour from sap, with a page for you.
   - Gate: a cut reads in motion at zoom 6 and 12.
6. **On by default after your play.** The old stack deleted with dead-ends lines; the bot retuned.

**What gets deleted:** the ceiling's caps (pace, kills stick, keep, roof), springs K, drinkers, carry, fast sharing, wither's news signal, the shuttle's fed line, the far smell's quiet and ramp, the specks timer, the surge clock and the raids' CPU targets.

## Sources

- [Tero et al. 2010, Rules for biologically inspired adaptive network design, Science](https://pdodds.w3.uvm.edu/files/papers/others/2010/tero2010a.pdf) ([PubMed](https://pubmed.ncbi.nlm.nih.gov/20093467/)): flux Q = D (p_i - p_j) / L; tubes grow with flux and shrink without it, dD/dt = f(|Q|) - D.
- [Kramar and Alim 2021, Encoding memory in tube diameter hierarchy of living flow network, PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC7958412): food releases a softening agent carried by the flow; tubes near food dilate within about 15 minutes.
- [Factorio wiki, Pollution](https://wiki.factorio.com/Pollution): spawners absorb pollution and, once they have absorbed enough, send attack groups.
- [Creeper World 3: Arc Eternal](https://store.steampowered.com/app/280220) and [the creeper spread thread](https://knucklecracker.com/forums/index.php?msg=211782): a fluid enemy fed by emitters that flows by height difference.
- [Adams and Dormans 2012, Game Mechanics: Advanced Game Design](https://www.peachpit.com/store/game-mechanics-advanced-game-design-9780321820273): internal economies of sources, drains and converters, and their feedback structures.
- Repo: `Reports/fun-metrics-2026-12-06/README.md`, `Reports/kills-stick-2026-12-06/README.md`, `Reports/food-flow-exploration-2026-11-30/README.md`, `wiki/model/growth.md`, `wiki/decisions-game.md`.
