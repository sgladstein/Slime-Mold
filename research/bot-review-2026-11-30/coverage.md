# Action coverage review: what a player can do vs what the bot does

Sources: the `Cmd` enum (`src/mould/larder_world/cmd.rs:24-150`), `Order`/`Stance` (`src/mould/larder.rs:188-225`), `Kind` (`larder_world/buildings.rs:55-80`), `Tool` (`src/mould/kit.rs:289-297`); bot code `src/bin/larder-world/strat.rs`, `strat/think.rs`, `league.rs`. Human use: all 106 log files on `play-logs` (about 545 minutes, 77 rounds over 60 s), counted with a script. Counts are log lines. `stance` is logged once per soldier, so it overstates clicks.

## 1. Table

| Action | Human use (106 logs) | Bot use | Decided by | Gap |
|---|---|---|---|---|
| Fire (volley at a point) | 36,596 lines, in 84 logs; 20k under Free, 15k under Defend | `strat.rs:832` (`between`, which re-aims at the heaviest slime in range), 1385 | hand rule | always one point; he changes it (see stance) |
| Stance hold/defend/free | 5,024 (free 2,241, hold 1,599, defend 1,184), ~2.2 per min | **never** (no `Cmd::Stance`) | none | **gap** |
| Steer (WASD) | 18,218 in 80 logs | `strat.rs:849,852`, kiting only | dial `kite` | partial |
| Move/Fight/Guard/Clear orders | sorder: move 2,229, build 612, clear 91, fight 13, guard 4 | many `SquadOrder` sites (1409-1958) | hand rules + posture | ok |
| Buy soldier | 3,075 in 73 logs; median 17.5 per round; buy time quartiles 159/291/442 s | `strat.rs:1301-1338` | dial `more`, set by posture | timing and amount by hand |
| Pump | 391 builds in 73 logs; first pump median 9.7 s | `strat.rs:1288,1596`; crystal pick by hand rule | dial `pumps` + posture | plan covers it (crystal net) |
| Wall | 293 in 59 logs; first wall median 23 s (q25 3.8 s); 50 walls laid before any pump; wall to nearest pump 47/68/108 cells (quartiles) | `defences()` arc `strat.rs:1051`; `wallin` `strat.rs:1166` (default 0, off) | template | **gap (the owner's)** |
| Door | 155 in 48 logs | **never** | none | **gap** |
| Turret / mortar / sprayer / hunter / lure | turret 73, mortar 3, lure 2, sprayer/hunter 0 | `strat.rs:1063-1089` template | dials `turrets`, `mortars`...; posture only raises `turrets` | the mix is never chosen in play |
| Upgrade | 8 | `strat.rs:1281,1626`, pumps only | dial `up` | walls and turrets never upgraded |
| Repair (`Repair`) | 6 | **never** | none | gap (small in the logs, but walls now get weaker; 11-28 ruling) |
| Demolish / Unbuild | 0 / 0 | Unbuild `strat.rs:1531` (stale ghosts) | hand rule | none |
| Toggle lure | 0 | never | - | none |
| Split / SplitOff | split 150 in 39 logs; splitn 0 | holding groups via `Join` `strat.rs:1690`, dial `split` | dial | partial: groups only go to crystals |
| Merge | 79 in 29 logs | `strat.rs:1140,1669` | hand rule | ok |
| Link / Band / GroupOrder | 0 / 1 / 0 | never | - | none |
| Formation / spread / formface | 74 / 668 / 66 | **never** | none | **gap** |
| Heal | 140 in 43 logs, spread over the whole round | `strat.rs:1411`, only when "eaten" and no crystal near | hand rule | partial |
| Device (blast, mine, cord...) | 15 (mine 9, blast 5, cord 1) | `strat.rs:865-922` blast and mine | dials `blast`, `mines` | ok; he hardly uses them |
| Auto (devices fire on their own) | 41 (at the start) | never | - | small |
| Arm / Load mid-planet | arm 44 and load 57 after 1 s (25 and 31 after 30 s) | `strat.rs:1695-1696`, only when a holding group is made | dial `arm` | partial |
| Design / Place / Refit / TurretLoad | design 20 (at the start), place 2, refit 0, tload 0 | league `buy_designs` `league.rs:201`; Place `strat.rs:1612,1631` | dial | ok for now |
| Queue (shift orders, soldier build queue) | queue 993, squeue 257 | never | - | style only |
| Shop between planets | the real shop | `league.rs:49` `shop()`; `shelf: true` by default (`strat.rs:426`) puts the wanted cards on the shelf as if offered | dial lists `want`, `shop`, `cards` | **gap: a test shop the player never gets** |
| Star map route | picks from 2-3 nodes (pip, slime kind, contract) | `league.rs:780` `pick_pip` picks the nearest pip to a fixed dial | dial | gap: never reads the kind, the contract or the bank |

## 2. Top holes, ranked

**1. Walls: shape, place and doors (the owner's hole, and bigger than a spot net).** He builds about 3 walls a round. 50 of 293 are laid before any pump, with q25 at 3.8 s (his 11-28 step 3 one 1,672-food wall at 0:04 held four soldiers through six raids, `decisions-game.md:89`). His walls lie 47 to 108 cells from the nearest pump, so they are not rings round pumps. He cuts doors in 48 of 106 logs. The bot's walls are one arc per pump, or a 3-piece arc toward the slime's middle (`wallin`, off by default). It has no doors, so its walls either leave gaps or shut in its own soldiers. It never repairs or upgrades a wall. A per-building spot net that ranks rule-made spots cannot make a wall *shape*: a line across a valley mouth, a ring round the squad with a door, a wall that funnels slime into the turrets. **Fix:** a new piece. A map reader finds chokepoints from slime approach paths (flow or distance field from the slime's mass to each asset over passable ground, `paths.rs`/`funnel.rs` already exist) and proposes whole wall plans: cut sets with a door on the side the squad uses. A net or a saved-moment roll-out then picks between plans. Add repair-when-calm and upgrade-under-pressure rules (cheap, as rules).

**2. Fire discipline: stance and target choice.** His most frequent non-aim command is the stance switch, about 2.2 a minute. He has said that against scattered walkers he stops volleying and lets soldiers fire on their own (`wiki/world/squad-mode.md:409`). His volleys come mostly under Free (20k) and Defend (15k), and about 1k under Hold. The bot never sets a stance, and every tick it puts the whole squad's volley on the heaviest clump (`strat.rs:833`). Against swarm raids, Pinwheels or many small walkers, that wastes most shots. The road map's "where to stand/aim" net learns one aim point; it has no "do not volley at all" output. **Fix:** cheap. Add a rule now: if the slime in range is spread out (many blocks of low density), release the volley (`Fire None`) and go Free; volley only on a dense core or a heart. Add Hold fire while draining far from slime, if shots cost anything. Then give the aim net a "no volley" class. Measure with paired seeds on swarm-heavy tiers.

**3. The league shop is not the real shop.** With `shelf: true` the bot's wanted cards appear "as if offered". The comment at `strat.rs:173-176` says outright that "a run that has to be offered three cards is another game". So every curve result and every danger-net training game used kit the player could not have had, and the plan's "maybe shop picks" net would be learned on a fake shelf. **Fix:** make `shelf=false` the default for any result quoted as the bot's skill. Then add a real shop picker (rules first: counter shell, then gun budget, then upgrades that the next node's slime punishes). This needs no new learning piece, only honest data.

**4. The star map route.** `pick_pip` takes the pip nearest a fixed dial (`league.rs:789`). It never weighs the node's slime kind (the bot already knows, from the Sporer counter, that kind matters), the contract (rescue, ore) or how strong its army is. A human picks a route on exactly these things. Nothing in the road map covers it. **Fix:** a rule scorer, (pip offset by army strength) + (counter owned for that kind) + (contract value), then the plan picker by slime kind once it exists.

**5. What to build is never decided in play.** The commander only raises counts (`pumps`, `turrets`, `walls`, `hold`, `go`, `more`, `take`, `guard`; `think.rs:372-425`). The body mix (mortars, sprayers, hunters), lures and devices stay as the plan's dials set them. The human builds pumps 391, turrets 73, mortar 3, sprayer and hunter 0. That is a very different spend: soldiers and pumps, few turrets. The owner's "posture and spending are the same decision" points here. **Fix:** fold the body kind into the spending choice: a ranked list of buys (soldier, pump, wall plan, turret of body X, upgrade, repair). Each entry is proposed by a rule with its price, and the commander's posture weighs it. That fits the road map if the spending net ranks *kinds*, not only amounts.

**6. Army shape: splits, formation, spread.** He splits 150 times and merges 79, sets spread 668 times and formations 74, and steers by hand 18k times. The bot makes one squad plus holding groups at crystals. It never sets spread, which matters against area bullets and for squeezing through gaps (`decisions-game.md:90`). It never splits off a flank or a bait group. Spread is cheap to cover by rule (tight against walkers in the open, wide against spore or blast slime). Tactical splits (a bait group that pulls a raid off a pump) need saved-moment roll-outs to judge. A net that ranks one squad's step cannot express them.

**7. Smaller:** heal only fires when "eaten", while he heals all through the round (140 times). Mid-planet re-arm (he re-arms 56 times after 30 s) is never done by the bot. Neither seems decisive. Rules are enough for both.

**Evidence caveat:** the logs hold totals and commands, not the slime picture, so "where" and "why" can only be inferred (wall distance from pumps, wall timing). Logging the squad's middle and the slime's centroid at each command would make holes 1, 2 and 6 measurable.
