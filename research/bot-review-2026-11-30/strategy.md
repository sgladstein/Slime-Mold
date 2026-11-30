# Strategy review: can the planned bot play like a strong human?

Angle: strategic depth and architecture. Evidence comes from `strat.rs`, `strat/think.rs`, `league.rs`, `wiki/decisions-game.md` and the owner's logs on `origin/play-logs` (106 files).

## What the owner actually plays (from his logs)

- **Planet 6, Ulmus, Sleeper** (`logs/2026-11-22T08-05-44Z-planet-6-...`):
  - At **t=2.3 s** he draws two wall segments, and at t=22 he cuts a door. Only then does he lay pumps, all behind the wall.
  - By t=142 s he has 17 pumps. Seven more are queued in one burst at t=204.8, deep on the far side.
  - He builds **0 turrets** and keeps the squad at 4 soldiers for 300 s while the bank runs to 6,000.
  - He then buys about 60 soldiers, switches all 41 to free fire at t=316, and makes one push: the slime falls from 106k to 700 in 180 s.
  - He splits only at t=520, into 4 to 7 squads, to hunt the remnants.
  - In short: wall the choke, boom the economy, spike the army, make one decisive push, then fan out to mop up.
- **Planet 3** (`logs/2026-11-19T20-46-32Z-planet-3-...`):
  - He splits at **t=6.9 s** so that two squads build pumps in parallel (`queue 0` / `queue 1`).
  - He changes stance 806 times, steers 723 times and fires 1,530 times: constant micro.
  - He builds walls at t=27, 39 and 43, and turrets only after t=240.
- **His own description** (decisions-game.md, 2026-11-20 19:06): "I just kind of wall it in and then I can easily take over all of the crystals but one and then just hold them". The 11-19 playtest note quoted at `strat.rs:131` says: "split my squad a lot and have each of them defend a single crystal ... I stole all the crystals".

Those are the strategies the bot has to express. Below are the holes, ranked by how much each limits human-level play.

## 1. No map reading at all, so walls and turrets come from a template (critical)

**Evidence**
- `defences()` (`strat.rs:1050-1110`) places everything relative to one crystal and one angle: the slime's weighted middle. It puts turrets on an arc at r+4, a wall arc at r+8 spanning ±60° or ±120°, mortars behind, sprayers in front.
- `spot()` (`strat.rs:1039`) spirals outward to the first unblocked cell.
- The bot's whole picture of the world is `Sense` (`strat.rs:740`): the slime density grid plus set cells. Terrain is only consulted pointwise, through `g.ground()` for line of fire and `build_blocked` for legality.
- Nothing computes rock, deep water, chokepoints, approach paths, distances along the walking map, or regions.

**Why it matters**
- The owner's opening move is a wall across the choke between his crystals and the slime, drawn before his first pump. One wall protects many pumps.
- The bot's wall arc protects one crystal against one bearing. Walls placed per crystal across a map cost many times as much and leave the terrain gaps open.
- A spot net that ranks the template's candidate spots cannot fix this, because the right spot (a gap between two rocks 40 cells away) is never among the candidates.

**Fix: a map-analysis layer, built once per planet (and again when walls change)**
- Flow fields (walking-map distance) from the slime's home, heart and crystals, and from each of our crystals.
- Regions and chokepoints: a min-cut on the walking map between the slime's sources and a chosen set of our crystals, giving the cheapest wall run that encloses them.
- Approach lanes: the high-traffic cells of the slime's flow field.
- Every placement candidate (walls, doors, turrets on lanes, sprayers across lanes, lures pulling the slime off a lane, mortars covering a choke) comes from these features.
- Then the spot net ranks real candidates.

This is the prerequisite for everything else here. Put it on the road map **before** step 4 (learning the judgments).

## 2. One global posture cannot do several things at once (critical)

**Evidence**
- The commander picks one `Posture` for the whole game (`think.rs:54-71`) and rewrites the shared dials (`dials()`, `think.rs:357`).
- `strat_hand` folds every squad back into the first one: "One squad: every other squad joins the first" (`strat.rs:1133`).
- The only other force is the static `split` groups. Each of those drains one crystal under fixed rules (`strat.rs:131-140`) and is not commanded by the posture.

**What it cannot express**
- Two squads building in parallel at t=7 (his planet-3 opening).
- A squad guarding the wall door while the main army pushes.
- Draining a far crystal while pumping near ones.
- Walling while expanding.
- Fanning out to mop up while a reserve stays home.

Expand and Fortify are exclusive by construction. "Posture and spending are the same decision" (owner, 11-30) is a symptom of this: a posture is really a budget split plus a set of tasks.

**Fix: replace the single posture with a task allocator (a small HTN/blackboard)**
- The commander keeps a list of objectives, each with a place and a value: wall choke K, pump crystal C, hold door D, drain crystal E, push heart H, mop region R, grab starfall S.
- It assigns squads and budget shares to objectives each tick of the plan (assignment by value per cost, distance on the flow field).
- Splitting and merging squads become commander actions.
- Postures survive only as priors on the objective weights.
- Nets then learn objective values, a far better-posed target than "which of 6 postures".

## 3. Tempo is a set of thresholds, not a plan (high)

**Evidence**
- Attack triggers on "kill rate beats growth" or "losing ground" (`think.rs:319-335`). Commits are held 20 s (`DWELL`).
- There is no notion of saving for a power spike, of timing a push for when the army purchase completes, or of a planned "boom to N pumps, then spend everything on soldiers".

**Why it matters**
- The owner's planet-6 game is a deliberate tempo plan: 4 soldiers for five minutes, then roughly 60 bought in under a minute, then one push.
- Hand thresholds react to the present. They do not plan towards a target state.
- The danger net only *ends* attacks (`think.rs:300-314`), and its win over plain think is not significant (54 vs 50 wins in 88 pairs, p 0.34).

**Fix: give the commander a build-order/timing plan per planet**
- A phase list such as "wall → K pumps → bank X → army Y → push", with the triggers learned.
- Use the planned "saved moments" (road-map step 3) to compare *push now* against *push in 60 s* from the same state. That is the one place offline rollouts pay off most.

## 4. The slime's behaviour is not used (high)

**Evidence**
- The only exploit is the lure, at a fixed spot "past the wall" on the face bearing (`strat.rs:1097`).
- Nothing models raids, the slime's smell and trail following, its race for starfall, eating the dead, or base-wall gates (decisions-game.md, 11-18 03:11: amber ring with four gates).
- Nothing predicts where a raid will go.

**Why it matters**
- Strong humans bait. A lure plus a mortar on a lane, or a door left as a funnel into a sprayer strip, is the sort of play the owner's walls-and-doors usage points at (9 door cuts on planet 6).

**Fix**
- Add a slime forecast feature: flow along the slime's own gradients, plus a raid target predictor learned from the league's logs.
- Feed it to placement (hole 1) and to objectives (hole 2).
- Add trap templates (lure + kill zone on a lane) as candidate objectives.

## 5. No adaptation per slime kind or per planet twist beyond one card dial (medium-high)

**Evidence**
- `strat.rs` and `think.rs` contain no reference to the tier.
- Kind-specific play is a single dial, `counter` (`strat.rs:109-116`), which buys a Germ for the Sporer. A human plays a Sleeper (planet 6: pure economy, no turrets) differently from a Swarmer, a Grudge (which remembers), or a heart or origin boss.
- The road map only "floats" a plan picker by slime kind.

**Fix**
- Make the kind and the planet twists inputs to the commander's objective weights and the tempo plan.
- Short term: a per-kind preset table chosen from league results.
- Longer term: tier features in every net's input.

## 6. The run level is a plan string (medium-high)

**Evidence**
- The shop buys `p.shop` in a fixed order, one level of each per pass (`strat.rs:96-98`, `league.rs:49`). Cards come from a `want` list. Gun designs and loadouts are set per plan.
- The star-map fork is a league argument (`safe|fair|hard`, `league.rs:15`, `:728-760`), not a choice the bot makes.
- No component weighs a roguelike draft: rolled shelf, synergies (Noita rule, 11-18 22:33), route risk against reward.

**Fix**
- A run-level agent: score shelf offers by expected planet-win gain for the upcoming slime kind (learned from league outcomes with the kit as a feature), and pick the route by the same value.
- This is where humans differ most from a fixed-plan bot across a 12-step curve.

## 7. Information and reaction are not human-like (medium; it affects fairness, not depth)

**Evidence**
- `Sense::of` reads `g.world.mould_grid` for the whole map every call (`strat.rs:740`).
- The game has no fog of war: `view.rs:1313` has a fog hook and notes that the owner has not decided on it. So whole-map knowledge is legal, but a human sees one zoomed screen.
- The bot re-aims every step at the heaviest visible square (`aim_at`, `strat.rs:997`), with no camera, no attention limit and no reaction delay. In the other direction it lacks the human's 800 stance toggles and 700 steers of micro: `kite` is the only stand-in.

**Fix**
- For "bot vs Scott" comparisons, add an attention budget: a camera rectangle, plus N orders per second (both measurable from his logs: about 4 commands a second on planet 3).
- Add a reaction delay, so results say something about humans.
- Keep the omniscient mode for balance testing.

## 8. Learning targets are too narrow to reach human level (medium)

**Evidence**
- The nets planned (danger, posture, crystal choice, spending, stand/aim, step back, spot) each rank options that the rules propose, one at a time, judged by paired runs at about 35 games an hour.
- With that throughput and a rule proposer, the ceiling is the proposer's imagination.
- Cloning from the owner is limited: 83 rounds, logged as totals per second, with no slime picture (plan.md).

**Fix**
- Log the map features from hole 1 and the objective assignments from hole 2 in the owner's games, so cloning targets are "which choke did he wall, which objectives did he staff", not raw clicks.
- Make saved moments plus rollouts the main improver for the commander (search over objective assignments), with nets as value estimates.

## Road-map change (in order)

1. **Map analysis**: flow fields, chokepoints, lanes, regions. It also serves the planned logging.
2. **Placement from map features**: wall-the-choke and lane turrets/sprayers first; then the spot net.
3. **Objective/task allocator with multiple squads**, replacing the single posture; split and merge become actions.
4. **Tempo plans and per-kind presets**, tuned with saved-moment rollouts.
5. **Slime forecast and traps.**
6. **Run-level agent**: shop, cards, route.
7. **Human-limits mode** for bot-vs-Scott.
8. Then learned judgments (danger, values) layered on items 1 to 7.

## Straight answer

**No.** As planned, the bot cannot play strategies like the owner's or as complex.
- It cannot see the map's shape, so it cannot wall a choke, which is his first move.
- It runs one posture and folds everything into one squad, so it cannot do two things at once, which he does at t=7 s.
- It reacts to thresholds instead of planning a boom and then a spike.
- It does not choose its own shop, cards or route.

The small nets planned on top rank options the rules generate, so they inherit these ceilings. The architecture should become three layers:
- **A map-aware, multi-objective commander**: map analysis → objectives with places → squads and budget assigned to them, under a tempo plan per slime kind.
- **Rules (or small nets) that carry out each objective**: placement scored on real terrain candidates, plus micro.
- **A run-level agent for the shop and route.**

Saved-moment rollouts should judge the commander's choices, and nets should come last, as value estimates inside that structure.
