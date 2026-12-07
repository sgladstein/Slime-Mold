# Nurseries and flags: a slime economy designed from the player's side

A design plan for Scott, 2026-12-07. Nothing here is built. The toy-model numbers come from a small Python model with no map and no GPU (`toys/plan-1/toy.py`). They show which way a change pushes, not what the game will measure.

## 1. Thesis

The slime breeds only on its crystals; everywhere else it is an army spending what it carries. A crystal the slime covers is a **nursery**: each walker on it drinks a small sip, and new walkers are born only there, at a rate set by how many are drinking. A crystal you have pumped is a **flag**: while the pump stands, the crystal feeds only you, and the slime must kill the pump to take it back. Both sides drink from the same crystals, so every crystal is a swing. Taking an average crystal removes about 5 slime births a second and adds a pump's pay to your bank.

This fixes the fun problems at their cause. Today a held crystal pays the slime the same however many walkers you kill, and births land wherever there is room. So killing the body is a treadmill, and cleared ground fills again. Under this design, killing the army buys you time, and taking a nursery buys you economy, and the player can see which is which. Waves come from full nurseries after a visible build-up, which gives back the lulls and the approach time his play logs lack. The pattern is Creeper World's (fixed emitters feed the enemy, territory feeds you) plus Factorio's (your own economy draws the attacks), built only from local rules.

## 2. The model

### State

| Where | What it holds | New or today's |
|---|---|---|
| Crystal | charge (never eaten away), its cells, a **pump flag** word | flag is new |
| Cell | occupancy, trail, scent, dread, food news (today's); **muster**, one f32 field that blurs and fades like scent; **spill**, today's `pump_smell`, now laid by every pump | muster is new |
| Walker | energy, at most one birth's worth; a **marching** bit | marching is new; carry 2 becomes 1 |
| Pump | draw (`pump_draw`), hit points, level | pay scales with how much of its crystal is clear |

### Rules

1. **Sip.** A walker on a crystal cell drinks a fixed sip `d` a second. If the drinkers together ask for more than the crystal's flow, they share it, as springs do today. So a crystal's income is *drinkers × sip*: kill its drinkers and its income falls with them. This meets the 12-07 dead end's re-test condition ("a per-walker drink so a crystal needs walkers on it").
2. **Nursery.** A walker may bud only while it stands on a crystal cell or touches one. Elsewhere it cannot divide, however much it carries. On a packed crystal the child lands at the rim.
3. **Fuel and leash.** Every walker pays upkeep `u` out of what it carries. Hungry walkers follow crystal scent home (`hunger_scent`). A part that hears no news of food withers (`wither`). News travels through touching walkers at `wither_reach` cells a step. Turned down, that number becomes a **leash**: army farther from every nursery than news travels in 5 s thins away.
4. **Muster.** A fed walker with no room to bud lays muster. Where the muster passes a threshold `Q`, walkers turn marching. A marching walker ignores crystal scent and follows the strongest prey smell: soldiers, then spill, then the far smell of crystals the slime does not hold. It lays heavy trail and no muster. When the collar has gone, the field fades and the nursery builds the next one. This is quorum sensing from one local field.
5. **Tubes fast, fresh ground slow.** Full step on strong trail, a share of it on bare ground (today's `step_by` and `trail_scale`; the fun report's experiment 2). Waves race along their tubes, then slow and bunch where a tube ends.
6. **Flag and spill.** While a pump stands, slime on its crystal gets no sip. The pump pays its draw × the share of the crystal's cells *not* covered by slime. A working pump lays spill in proportion to its draw.

### The numbers

| Number | Meaning | First value | Today |
|---|---|---|---|
| `u` upkeep | food a second every walker burns | 0.006 | 0.006 |
| `w` walker price | food a new walker costs (`birth_at` 2, `birth_cost` 0.4) | 1.2 | 0.6 |
| `d` sip | food a second per drinker | 0.024 (4 × `u`) | a share of the spring |
| `r = (d − u)/w` | births a second per drinker | 0.015 | |
| `A` room | drinkers one crystal holds (cells × crowd) | from the map | |
| `Q` quorum | muster that starts a wave, in units of `A` | 1.5 | the CPU's `surge_food` |
| fresh-ground step | share of the step off trail | 0.25 | 1.0 |
| carry | most a walker holds | 1 birth | 2 births |

### On screen

All of it is data already in the simulation or added by the rules above.

- **Nurseries:** packed crystals, brightest in the fed swell (`view.wgsl` already draws body energy).
- **Muster:** a collar thickening round a crystal's rim. A full collar means a wave is coming.
- **Waves:** bright streaks along the tubes, then a bulge where the tube ends and the slime slows. The bulge is the telegraph.
- **Army:** the network between crystals, dimmer far from food; hungry walkers pale; withering parts thinning.
- **Spill:** a stain round your pumps. When it reaches a collar, a wave will follow it.
- **Pumps:** each pump's pay drops as slime covers its crystal (the Food panel lists every pump).

## 3. Slime behaviour that falls out of it

| Behaviour | Where it comes from |
|---|---|
| Growing | A nursery fills its crystal at rate `r`, then overflows into its collar and the army. |
| Exploring | With no soldier or spill in smell, marching walkers follow the far smell to free crystals. A dozen arrivals seed a new nursery. Specks still run. It is never idle. |
| Defending | Collars sit on crystals, so a squad nearing a nursery meets the collar, and its smell turns the collar on it. |
| Attacking | A wave follows soldier smell, else spill. Upgraded pumps smell strongest. No target is picked on the CPU. |
| Retaking | Waves and roamers seed crystals the slime does not hold. An unpumped crystal you cleared is full again about 3 minutes after a seed of 20. A flagged one falls only when a wave kills its pump. |
| Retreating | Hungry walkers follow crystal scent home. |
| Dying | Kills, fuel, and withering once cut off or past the leash. When the last nursery falls, the remnant withers. |

Losing a nursery cuts off its army, which panics as today. A type sets where the panic goes: toward units (a counterattack) or toward the nearest held crystal (a pull-in).

## 4. The player's economy and verbs

The economy keeps one bank and no upkeep. Pumps cost 500 food and pay as today (5 food a second plus 0.22 × the square root of the crystal's charge in units, about 8-12 on most crystals), but only for the share of the crystal that is clear. Soldiers cost 400. To you, a crystal is worth a soldier every 40-60 s; to the slime, 3-6 walkers a second.

The change is that **a cleared crystal is a decision**:

| Verb | You get | You give up | Pressure back |
|---|---|---|---|
| **Pump it** (flag) | about 8-12 food a second until a wave kills the pump | 500 food; a target that spills smell | waves follow the spill; walls and turrets make it a kill box |
| **Drain it** | a lump of food now; the crystal is gone for both sides | all future pay | soldiers stand still while draining |
| **Leave it** | nothing spent | the slime reseeds it | you must come back |

The choices across a planet:

- **Push or hold.** Pushing a nursery cuts births for good and gives you a pump site. Holding at your pumps kills waves under your turrets: safer, but you stand still. The treadmill exists only if you never push.
- **When to strike.** A nursery is weakest just after its collar has left, and the collar takes about 2 minutes to rebuild. The wave you just killed tells you where to go. That is the Into the Breach reading: the threat shows before it lands, and the answer is a move, not aim.
- **Where to fight.** The army far from crystals buys time; a nursery buys economy but has its collar in front.
- **Loud or quiet.** An upgraded pump pays more and spills more, so it draws more waves (Factorio's pollution loop).
- **Walls.** A wall across the army's route home lengthens its path and stretches the leash, so the part beyond can wither (walls cost the slime steps, as in Endless).

**Feedback loops** (Adams and Dormans). Each side owns a *dynamic engine*, crystals to food to crystals, and each crystal moves from one engine to the other: an *attrition* economy. Three brakes stop either side from running away. A bigger economy spills more and draws bigger waves. The soldier price climbs past 30 alive. The slime's last nurseries hold its densest collars. One loop is missing on purpose: the slime does not breed faster because you kill it. Today it does, and that loop is the treadmill.

## 5. The maths

**Steady size.** Without kills, every sip ends as upkeep, so a slime with nursery room `A` settles at **N\* = A × d/u = 4A**. Size follows the crystals held, and each crystal grows it (his 11-30 card). Planet 1 lands near 15,600 walkers, so its 11 crystals need about 3,900 drinking places, about 350 each.

**Births.** With every nursery full: **r × A = 0.015 × 3,900 ≈ 58 a second**, 0.375% of the size a second, under today's 0.5% pace. Killing the army does not change this rate. Taking a nursery does, by about 5 a second per average crystal.

**Regrowth share.** If kills do all the dying, a planet's share is births ÷ (landing + births). With births falling in a straight line from 58 a second as the crystals fall, a planet of T seconds has about 29 × T births. A 5-minute planet gives **36%**, and a 10-minute one gives **53%**. The band is 35-60%. His E5 builds gave 76%, and the replay with kills stick 53%. Inside one fight the share is births ÷ kill rate: 58/110 = 53% at his 12-06 kill rate.

**Regrowth after a cut.**

- **Army.** Comes back at the births rate, about `w/u` = 200 s to refill. One collar takes `Q/(r × 0.7)` = 143 s.
- **Nursery.** A seed regrows it exponentially: t = ln(A/n₀)/r. To 300 drinkers: **181 s** from 20, 107 s from 60, 273 s from 5. Dread's salt adds 20 s or more. Today a cleared crystal was covered again within 10-40 s.

**Cut-off parts.** Withering at today's 0.01 left 74% at 20 s, 41% at 45 s and 15% at 90 s: a half-life of about 35 s. Fuel alone would last up to 333 s (133 s for a newborn), so fuel is only the backstop.

**Spread speed.** 15 cells a second on tubes; at 0.25 off them, 3.75, slower than a soldier's walk of about 5. A seed reaches a free crystal 150 cells away in about 40 s, and later trips are faster along the new tube.

**Approach window.** The window runs from 1.75 gun ranges to 1. Taking a gun range of about 24 cells (from `panic_margin` 29 = range + 5), that is 18 cells: 1.2 s at 15 cells a second (logged median 2 s), 3.4 s at 5.25, **5.0 s at 3.6**. The fresh-ground share must sit near 0.25.

**Lulls.** At Q = 1.5 each nursery sends a collar of about 500 walkers every 143 s. A squad within reach of 2-3 nurseries meets one every **48-70 s**, and it dies in 3-5 s at 100-150 kills a second. Left 4 Dead's director has the same shape: a 3-5 s peak, then 30-45 s of relax. Q = 1.0 gives 32-48 s.

**The first minutes.** Collars land 0-60% full (state, not a clock), so the first wave from a nearby crystal comes 60-140 s in.

**The end.** After the last nursery falls, nothing hears news of food. The remnant withers from about 30% of its landing to the 3% break in about 110 s, and the break's ×50 upkeep finishes it. **Predicted tail: 100-160 s**, inside 120 s only if the last nurseries fall fast. They should: by then the slime has its fewest births and you have your most pumps.

**The toy.** Over 16 paired seeds, a scripted squad fought each wave and pushed the nearest nursery in each lull. Flags against no flags:

- **Planet length:** shorter on 16 of 16 seeds (median 480 s against 789 s; sign test p = 3 × 10⁻⁵).
- **Regrowth:** lower on 16 of 16 (0.14 against 0.42; p = 3 × 10⁻⁵).
- Both survive a correction for two measures.

Without flags the slime reseeds what you leave, and the planet doubles in length. That is his 12-06 complaint, reproduced in a model with no map. The toy squad sweeps 1% of the army a second, more than his. So its absolute regrowth sits under the band, and calibration belongs to stage 1.

**Predicted against the bands:**

| Measure | Band | E5 | Predicted | Set by |
|---|---|---|---|---|
| Regrowth share | 35-60% | 76% | 35-55% | `r` × room, planet length |
| Treadmill time | under 15% | 25% | under 10% while pushing | births do not rise with kills |
| Clean-up tail | under 120 s | 181 s | 100-160 s | withering; the last nurseries |
| Lost or quit under 2 min | under 1 in 10 | 11 of 25 | lower | first waves 60-140 s in |
| Approach window | 5 s or more | 2 s | about 5 s | fresh-ground step 0.25 |
| Longest lull | 40 s or more | 29 s | 48-70 s | `Q` |
| Orders a minute | 18 or more | 11 | up | lulls, three verbs a crystal |

## 6. Slime types and depth

Each type is a few dials on this one model. None needs a new mechanism.

| Type (planet) | Dials | Reads as | Counter |
|---|---|---|---|
| Drifter (1) | `Q` 1.0, short leash, panics home | small frequent waves from droplets | take crystals one by one |
| Sprawler (2) | fresh step 0.35, more specks, long leash | a mesh seeding free crystals fast | flag early; wall its threads |
| Trunk (3) | `Q` 2.5, crowd 2 on crystals, long tubes | rare huge waves down cords | strike right after a wave; cut cords |
| Swarmer (4) | `Q` 0.8, panics at units, marching spreads to neighbours | counterattacks a lost nursery | a kill zone at the nursery you take |
| Sporer (5) | spores seed far crystals, no leash on seeds | retakes far away | drain what you cannot flag |
| Sleeper (6) | collar dozes until shot (today's sleep keys) | a nursery that looks quiet | wake it on your terms |
| Grudge (7) | scar raises muster where it was shot | waves return where you fired | don't hold one spot |
| Dozer (8) | Sleeper and Swarmer, as today | | |

**Depth.** Deeper planets have more and bigger crystals (more `A`, which today's walkers-a-fifth-more and `open_scale` already give). They also get a longer leash, `Q` up to 2 and a sip up to 5 × `u`. The squad also grows through the shop. The target is **births ÷ expected kill rate near 0.5 at landing** on every planet, so pressure and wave weight rise while regrowth stays in band. Eight to twelve planets of 10-12 minutes, plus shops, gives his two hours.

## 7. Keep, replace, delete; GPU cost

**Keep:**

- Walkers, trail, scent; energy and upkeep
- Sharing (`energy_flow`), now mostly inside nurseries and collars
- Withering, panic, dread and salt, specks, the far smell
- Crystal hearts (a packed nursery is their host), mini-bosses
- Crystals that never run out; pumps, ledger, hand drain
- `step_by`, `trail_scale`, `pump_smell`

**Replace:**

| Today | Becomes | Why |
|---|---|---|
| Spring shared by covered cells (`food_spring`, `spring_auto`) | per-drinker sip, capped by the flow | income needs walkers on the crystal |
| Births anywhere | births on or touching a crystal | kills elsewhere stick |
| Carry 2 (`spring_bank`) | carry 1 | his 11-30 "no banking" |
| Surges from a whole-slime count (`surge_food`) | muster quorum | his 12-04 ruling |
| Raids aimed by the CPU at the richest pump | waves following spill | his 12-04 ruling |
| Pump pays whatever the slime does | pays by clear share; flag blocks sips | one shared economy |

**Delete** after stage 4 passes:

- The counted ceiling, its roof and its upkeep
- The pace cap (`ceiling_pace`) and kills stick (`born_cap`)
- The raid scheduler

Endless keeps its own ceiling for now.

**GPU cost** (estimates for the 1070 at 100,000 walkers, to be timed in one batch):

| Piece | Cost |
|---|---|
| Sip | one line in `eat`, nothing measurable |
| Nursery test | up to 9 ground reads per ready parent in `breed`, 0.01-0.03 ms |
| Flag | one word a pile, read where `piles[p]` already is |
| Muster field | a deposit plus a blur-and-fade pass like scent, 0.05-0.10 ms |
| Marching | one bit in the dense word |

The total is under 0.15 ms a frame, and dropping the ceiling and the raid search gives some of it back.

## 8. Building and testing in stages

GPU engine only, tested on software Vulkan, behind one Experiments row (`economy=nurseries`) until stage 4, then on by default.

| Stage | Build | Pass if | If it fails |
|---|---|---|---|
| 1. Sip, nursery, carry 1, no caps | `eat`, `breed` | Replay of his 12-06 planet 1: slime at 3:00 ≤ 0.6 of landing (kills stick: 0.49), regrowth ≤ 60%, treadmill ≤ 15%. Alone 10 min on planets 1-3: ≥ 1.5× landing, ≥ 80% of crystals. Idle squad does not win. | raise `w` or lower `d`; if it starves alone, check sharing in collars |
| 2. Flags | flag word, clear-share pay | Same replay: fewer cleared crystals covered again than his game's 30 of 39; a pumped crystal is never a nursery while its pump stands | |
| 3. Muster | field, bit | 8 paired bot seeds, planets 1-3: longest lull ≥ 40 s on 6 of 8, first wave after 60 s, no soft lock, no game over in under a minute | tune `Q`; if every crystal fires at once, shorten the field's reach |
| 4. Fresh ground, spill, raids off | existing keys | Approach window median ≥ 5 s; pumps attacked by 5:00 on 6 of 8; random and idle lose | raise spill |
| 5. Types and depth | `tiers.rs` | Run bot, steps 1-12: later steps cost more; no wall for every plan | per-type `Q` and leash |

Engine must first make headless runs write the play log, so the fun script can read bot games. Each stage lands on with its "what is new" line, for example "Slime is born only on its crystals; kills elsewhere stay dead".

## 9. Risks and what I am least sure of

- **Sniping nurseries.** The origin heart was dropped on 11-25 because squads sniped it and skipped the body. A nursery is not a win condition, and its collar stands in front of it. But thin collars would invite sniping. Watch how much of the slime dies withered rather than shot. If too much, raise `Q` or the crowd on crystals.
- **Looks.** Births only on crystals may thin the network between them. He asked for a bigger slime on 12-01, so `4A` needs film at zoom 6 and 12 against today's.
- **Muster may not make waves.** A threshold on a blurred field may give a trickle, or fire every crystal at once. This is my least certain rule. Without it you get today's trickle and no lulls.
- **The leash.** News travel also keeps today's joined body alive. A leash too short starves the Sprawler's mesh while it is still joined, which is the 11-12 cliff in a new form.
- **Flags may be too strong.** A walled, turreted pump may never fall. Spill pulls waves onto it as the answer; Endless's walls-cost-steps may need to come to the planets.
- **Rulings this bends.**
  - His 12-01 carry 2. Size still follows food; carry goes back to his 11-30 "no banking".
  - His 11-15 raids pick. The slime still comes for your pumps; the CPU no longer picks the target (his 12-04 ruling).
  - "Pumped crystals last forever" holds, but a pump pays less while slime covers it.
- **The toy has no map, a scripted squad and no soldier deaths.** Its flags result is a direction, not a forecast.

## 10. Sources

Outside, each opened for this plan:

- Factorio wiki, *Pollution*: spawners absorb pollution, then send attack groups. https://wiki.factorio.com/Pollution
- Michael Booth, *The AI Systems of Left 4 Dead*: build-up, a 3-5 s peak, 30-45 s of relax. https://cdn.fastly.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf
- *Creeper World*, Wikipedia: creeper cuts off collectors, players destroy emitters. https://en.wikipedia.org/wiki/Creeper_World
- Knuckle Cracker forum, *Creeper spread/annihilation formulae*: flow like heat, emitters set depth. https://knucklecracker.com/forums/index.php?msg=211782
- Knuckle Cracker wiki, *Structures*: collector yield by clear land. https://knucklecracker.fandom.com/wiki/Structures
- Liquipedia, *Generate Creep*: creep recedes over 45 s. https://liquipedia.net/starcraft2/Generate_Creep
- A summary of Adams and Dormans' internal economy patterns: dynamic engine, attrition, friction, stopping mechanisms. https://library-sigma-mauve.vercel.app/details/game-design/mechanics/Internal-Economy-Design-Patterns
- Game Developer, *Into the Breach dev on UI design: sacrifice cool ideas for the sake of clarity every time*. https://gamedeveloper.com/design/-i-into-the-breach-i-dev-on-ui-design-sacrifice-cool-ideas-for-the-sake-of-clarity-every-time-

In the repo:

- Rules and rulings: `CLAUDE.md`, `NOW.md`, `wiki/decisions.md`, `wiki/decisions-game.md`
- Wiki pages: `wiki/model/growth.md`, `wiki/world/economy.md`, `wiki/world/mould-tiers.md`, `wiki/world/run.md`, `wiki/method/fun-metrics.md`
- Reports: `Reports/fun-metrics-2026-12-06/README.md`, `Reports/kills-stick-2026-12-06/README.md`, `Reports/food-flow-exploration-2026-11-30/designs.md`, `Reports/smell-return-2026-12-04/README.md`, `Reports/dead-ends.md`
- Code: `src/gpu/engine.wgsl` (`eat`, `breed`, `born`, upkeep, `egain`), `src/mould/larder_world/{ceiling,raids,buildings,shapes}.rs`, `src/mould/run.rs`
