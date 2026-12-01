# Every choice a squad can make on a planet, and a hierarchy to learn them

2026-12-01. Research on `claude/project-thread-ue5xye-pwin` (b94a63a5b), for Scott's ask (12-01 18:25Z) to list every choice a squad can make and arrange them in a hierarchy, so the bot learns them rather than following hand rules. His doc: https://claude.ai/artifact/Te7aXV1Xc2k9PUwJ1mwswb

**Sources.**
- The command language: `Cmd` (`src/mould/larder_world/cmd.rs:24-160`, applied in `Game::apply`, `cmd.rs:387`). Every player and bot action that changes the game goes through it, and `Game::log` records it.
- The window's controls: `src/bin/larder-world/input.rs`, `squadmode.rs`, command ids `main.rs:271-350`, card layout `draw.rs:2600-2900`.
- The game's own soldier AI: `cmd.rs:842-988`, `larder_world/squads.rs`, `steer.rs`, `paths.rs`, `funnel.rs`, `cover.rs`, `raising.rs`, `autocast.rs`.
- The bot: `src/bin/larder-world/strat.rs`, `strat/{think,jobs,edge,map,branch}.rs`, `league.rs`, `league/saves.rs`, `runbot.rs`.
- The play log: `src/mould/playlog.rs`.
- The owner's usage: I counted the `cmd` lines in his **127 squad-mode planet logs** on `origin/play-logs` (2026-11-18 to 12-01, **618 game minutes**, about 44 game minutes a day). Counts in the tables are totals over those 618 minutes. Stance lines are written once per soldier, so I also give distinct switches. The 11-30 review (`research/bot-review-2026-11-30/coverage.md`) did a similar count on 106 logs. Its strat.rs line numbers are now stale.

**"Bot today"** means the run plan that CI and the curve play (`runbot.rs:36` = `scripts/run-bot-plan.txt`):
- planet 1 plays `bot`, later planets play `rush,aim=6,cards=0`;
- every planet adds `want=split/rate/range/torch.needle,gun=carbine,shop=hp/strike/rate/range/fireproof,fire=0.5,think=1,jobs=1,stance=1,learn=0.05,edge=0.7,front=1,bunker=1`.

Every dial not named there takes its default from `strat.rs:468-541`. The bot's turn runs once a game second (`league.rs:528 Driver::moves`). Between turns it re-aims at `aim` Hz (6 on planets 2+). The commander thinks every 5 s and holds a posture at least 20 s (`think.rs:40-45`).

## Summary of how the owner plays (his logs, 618 game minutes)

| Measure | Value |
|---|---|
| Game seconds with at least one command | 49% |
| Game seconds with a command other than aim or steer | 16% |
| Time steering with WASD | **29%** of game time; 6.6 starts a minute, mean 2.6 s each. This is his main way to move the commanded squad |
| Right-click sends | 5.3 a minute |
| Time holding the volley button | **14%** of game time; 2 presses a minute, mean 4.2 s. The other **86%** of the time the commanded squad fires by auto-aim |
| Number of squads | 1 squad in 78% of seconds, 2 or more in 21%, up to 9 |
| Switching the commanded squad | 1.2 times a minute |
| Other commands, per minute | buy 5.5; queued builds 1.6; spread changes 1.3; distinct fire-mode switches 0.5 (320 events, 5,448 per-soldier lines); heal 0.3; split 0.27; merge 0.15 |

---

## 1. Inventory

**Columns.**
- **Clock**: how often the choice is live. *frame* (15 steps/s), *1 s*, *5-30 s*, *minute*, or *planet* (once or twice a planet).
- **Owner**: how many times he did it in 618 minutes.
- **Logged**: whether today's play log records it. *yes* means a `cmd` line; *partly* means only its result shows; *no* means not recorded.
- **Bot**: who makes the choice today. *rule* names a hand-written function; *dial* means a fixed number from the plan; *AI* means it is left to the game's soldier AI; *never* means nobody makes it.

### 1.1 Attention and squad structure

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| A1 | **Which squad you command** | Only the commanded squad is steered and volleys at the cursor. It and any squad linked or picked with it get **the lead's edge: 2x fire rate and 1.4x strike radius** (`squads.rs:379-390`, used at 2043 and 2059). Hold fire is always honoured on it (`cmd.rs:842`). Recruits train into it (`cmd.rs:501 trainer`). Attention decides combat power and where soldiers go | 5-30 s | 1-9; `` ` `` or Shift+`` ` ``; Ctrl+wheel; click a tile or a squad; Space | `squadmode.rs:676 switch_to` → `Cmd::Active` | one of up to 16 squads (`SQUADS_MAX`, `squads.rs:53`), or none | rule: always the main squad (`strat.rs:1551 turn`, `Cmd::Active(q)`). The guard squad (jobs) is never commanded, so it never has the lead's edge | yes `active` (954, 765 of them switches) |
| A2 | Let go of every squad | Nobody is commanded. Each squad runs on its last order, and WASD pans the camera | minute | Esc, or the panel's Let go | `squadmode.rs:446 let_go` → `Active(255)` | yes/no | never | yes (189; 2% of game time) |
| A3 | Command several squads as one | A drag box picks squads, which then take orders together until you take one alone | minute | drag a box; Ctrl+drag while commanding | `squadmode.rs:884 squad_box` → `Cmd::Band(mask)` | any subset of squads | never | yes (1) |
| A4 | Link or unlink squads | Linked squads move side by side and take orders together. Each keeps its own gun. They must overlap to link | minute | Ctrl+digit; the corner of a tile | `squadmode.rs:488 squad_key`, `1638 squad_panel_event` → `Cmd::Link`/`Unlink` | a pair of squads | never | yes (0) |
| A5 | Split in half | The half nearer the cursor becomes a new squad, and you command it | 5-30 s | tap Y; the panel's Split | `squadmode.rs:948 split_release` → `Cmd::Split` | a point (which half) | never | yes (167) |
| A6 | Split off N | The N soldiers nearest a point leave as a new squad | 5-30 s | hold Y and roll the wheel; the panel slider | `squadmode.rs:389 split_sizes` → `Cmd::SplitOff` | N in {1, 2, n/4, n/2, 3n/4} × a point | rule: `jobs.rs:216` splits off a guard of 4-10 for a pressed pump or the door | yes (4) |
| A7 | Split off the most wounded | The N most wounded leave as a new squad | 5-30 s | Shift on the panel's split | `squads.rs:2687 split_hurt_pick` → `Cmd::SplitHurt` | N | never | yes (0; added 11-30) |
| A8 | Pull chosen soldiers out | The soldiers in a Shift+drag box become a squad of their own | minute | Shift+drag | `squadmode.rs:842 squad_picked` → `Cmd::Join` per soldier | any subset of soldiers | dial `split` (holding groups, `strat.rs:2219 hold`). It is 0 in the run plan, so never | yes (0) |
| A9 | Combine with an overlapping squad | The overlapping squad joins yours | 5-30 s | J; the panel's Combine | `squadmode.rs:488` → `Cmd::Merge` | one of the overlapping squads | rule: every turn, all squads but the guard are folded into the main one (`strat.rs:1572-1576`); `jobs.rs` merges the guard back | yes (95) |
| A10 | How many squads, of what size | This emerges from A5-A9 | minute | (as above) | (as above) | 1-16 squads | rule: one main squad plus at most one guard (`jobs.rs`, `MIN_ARMY` 12, `GUARD_MIN`/`GUARD_MAX` 4/10) | partly: `squads=` on each second's line; a `squad` line per squad every 10 s |

### 1.2 Movement orders and formation

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| B1 | **Steer** | Direct movement, the squad's anchor at 0.75 of soldier speed (`PACE`, `squads.rs:71`). A tap stops the squad and drops its queue, guard, heal and fight (`squads.rs:2302`) | frame / 1 s | WASD | `squadmode.rs:713 send_steer` → `Cmd::Steer` | 8 directions + stop | dial `kite` (`strat.rs:1088 between`). It is 0 in the run plan, so never | yes (21,206 lines; 29% of game time) |
| B2 | Send to a point (move) | The squad walks there in formation, then holds. A right click on a crystal stands round it as a ring (B5) | 5-30 s | right click (sent on release); right click on the minimap | `squadmode.rs:726 squad_button`, `1211 move_send` → `Cmd::SquadOrder(Move)` | a point on the map | rule, from many sites: the hunt's stands (`strat.rs:2308`), step back (1840), brace (1885, off), out of own fire (1915, off), drops (1942, off), home guard (2027), `edge.rs:37` (re-plans every walk once a second) | yes (`sorder move` 2,454) |
| B3 | Attack-move | Walk there, stopping to fight only when enough walkers are in reach (S3). On the core's ring it becomes `Order::Attack` | 5-30 s | R then click | `input.rs:411 hud_event ATTACK` → `SquadOrder(Fight)` | a point | rule: the hunt's `Fight` to a stand 0.7 of range from the heaviest slime (`strat.rs:2308`); `defend` back to a raided pump (2017); the origin siege | yes (13) |
| B4 | Guard a spot, crystal or building | Stand by it, and shoot slime coming onto it on top of defend | 5-30 s | F then click | `cmd.rs:807 guard_zone` → `SquadOrder(Guard)` | a point (a crystal or building snaps to its zone) | rule: home guard while not out (`strat.rs:2027`); the jobs guard (`jobs.rs`) | yes (5) |
| B5 | Hold a crystal for its guard income | A soldier standing by a crystal (not draining it) with ≤ 8 walkers on it earns 1/`guard` of the crystal's charge each second (`turn.rs:666 guard_pay`). This is his "split my squad ... each defend a single crystal ... I stole all the crystals" | 5-30 s | right click a crystal (a plain right click is a move, `squadmode.rs:407`) | `turn.rs:666` | which crystals, and how many soldiers each | never as a choice. It happens as a side effect of the home guard | partly: crystals flagged `g` on the 10 s `crystals` line |
| B6 | Drain a crystal | Clear its slime and take its charge fast, until it is gone for both sides | 5-30 s | Ctrl+right click; G then click | `input.rs:142 squad_order(Clear)` | one of the planet's crystals (up to about 30) | rule: the hunt's work pick (worth over walk, or `edge.rs:206 front_pick` with `front=1`); push (40 s stall); the origin siege; `more` (pump target) | yes (105) |
| B7 | Queue orders (waypoints, build lists) | The squad does them in turn, up to 6 (`SQUAD_QUEUE`, `squads.rs:549`). A queued move takes the drag's form. This is how he chooses a **path** | 5-30 s | Shift + any order | `Cmd::SquadQueue`, `QueueForm`, `QueueFront` | an ordered list of up to 6 | never. `edge.rs` re-plans 2-range stretches instead | yes (`squeue` 352, `queue build` 993, `qform` 4) |
| B8 | Formation shape | Blob (default), ring, line (ranks across the facing, up to 16 abreast) or column (two abreast) | minute | T page | `squadmode.rs:1584 squad_formation` → `Cmd::Formation` | 4 | never | yes (106) |
| B9 | **Spread** | How far apart soldiers stand, against the blob's tightest | 5-30 s | `[` `]` for 5 steps (`SPREADS` 1.0-2.4, `squads.rs:124`); a right-drag sets any value (no maximum); the wheel during the hold multiplies by 1.15 a notch | `squadmode.rs:1443`, `1106 move_drag` → `Cmd::Spread` | 5 steps, or continuous | dial `spread` (`fire_turn`, `strat.rs:1321`: tight, 1.9 or 2.4, at most every 3 s). It is 0 in the run plan, so never | yes (800) |
| B10 | Formation facing | Which way the rows turn. Applied on arrival (`end_face`) | 5-30 s | drag the right button round the click point | `move_send` → `Cmd::FormFace` | a direction | never | yes (193) |
| B11 | Line frontage | How many abreast a line stands. For linked lines, each squad's part of the shared front | minute | drag along the front rank; the wheel locks it | `squadmode.rs:1302 move_front` → `Cmd::Frontage`, `PartOrder`, `QueueFront` | 1-200 | never | yes (frontage 64, porder 64) |
| B12 | Linked group's layout | Linked squads go side by side at a spread and facing | minute | drag with linked squads | `squads.rs:2092 link_offsets` → `Cmd::GroupOrder` | spread × facing | never | yes (0) |
| B13 | Squad facing | The squad faces the volley point. `Cmd::Face` exists, but the window never sends it (only tests do). Facing feeds the split's "front" (`squadmode.rs:1710`) and the drawing. I found no effect on fire (**unsure**) | n/a | (implicit, via C1) | `squads.rs:2457` | a direction | never | yes (4) |
| B14 | Pace | **No player choice.** A squad walks at its slowest member's wade: slime on the legs slows a soldier by 1/(1+(touching/6)²), `paths.rs:1061`; `squads.rs:1946 pace`. Low health does not slow a soldier; only the rescue's dug-in wounded walk slowly (`rescue.rs:428`) | n/a | none | `paths.rs:1061` | none | n/a | n/a |

### 1.3 Movement under pressure (micro)

These are the owner's examples. This section lists every such move I could find. In the hierarchy they all belong to **one** movement choice at level 3, not separate rules.

| # | Move | Code today (soldier AI / bot / none) | Observation that detects the trigger | How it could be learned |
|---|---|---|---|---|
| M1 | **Back off when the slime surges forward (kite)** | **AI:** none; soldiers never move on their own. **Bot:** `edge=0.7` (`edge.rs:63 plan`) walks the commanded squad out to 0.7 of range when slime is nearer than that. It runs once a second, but only on `Move`/`Clear`/`Fight` orders more than 0.6 range from their goal, so not while guarding or draining on the spot. `kite` (steer away from more than 30 walkers inside kite×range, at 5 Hz) is off; `brace` (raids marching) is off | The slime front's speed toward the squad: the change over 1-2 s in mass in the 7x7 grid's inner ring (cells within 1 range). A surge is that mass rising while the outer ring falls. Also `raids.marching[*].to` near the squad (`raids.rs:245`) | Imitation: from the per-second `near` line, label his next 1-3 s of movement relative to the slime's centroid as back, forward, lateral or stay. Drills: from saves at surges (the rewind saves, `league/saves.rs`), force back / stand / forward for 5-20 s |
| M2 | **Push forward as the nearest slime dies** | **AI:** attack-move walks on when walkers in reach fall under `fight_hold` per member (`squads.rs:1585 fight_turn`). **Bot:** `edge.rs` re-plans to the next edge each second; the hunt stands 0.7 of range off the heaviest slime | Inner-ring mass near zero, members with no aim (`Soldier::aim` None), slime 1-2 ranges ahead in the direction of the objective | as M1 |
| M3 | **Retreat fully when about to be surrounded** | **AI:** none. **Bot:** "eaten" (mean health under 0.5 with someone bitten) walks one range away from the aim point (`strat.rs:1840`). Losing 20% in 20 s switches the posture to FallBack (`think.rs:320`), and with `bunker=1` the squad stands at the map's narrowest cut (`think.rs:499`). Nothing reads encirclement | How many of the 8 angular sectors of the 7x7 ring hold slime above X walkers a soldier; the widest empty sector and whether it faces home. The game's wave (`waves.rs:162`, Gather then Strike from 2-3 points round the squad) is exactly this, but it is hidden state | Drills from saves taken in a wave's gather phase: retreat through the gap / stand / break out toward one mass. Score by soldiers lost over 20 s and Δ win chance over 60 s |
| M4 | Break up a gathering wave | The game's own note (`waves.rs:22`): "the counter is the squad's own, to break up a mass while it gathers". **Bot:** none; `g.waves` is never read | Masses forming 1-2 ranges out in 2-3 sectors while the inner ring is empty | Drills: go at the biggest mass, or hold |
| M5 | Sidestep a lunging mini-boss or striker | **AI:** none. **Bot:** none. Hunter and Pinwheel bosses lunge at the nearest soldier (`bosses.rs:486`); condensed strikers charge the nearest soldier (`strikers.rs`) | Boss position and velocity (the log's `boss` line comes only every 5 s; this needs 1 Hz). Bright condensed walkers inside 1 range | Drills (rare: steps with bosses only); imitation once the `near` line carries the boss |
| M6 | Dodge falling ore or a mortar boss's lob | **AI** and **bot:** none. Ore lands as a blast that hurts soldiers under it, after its shadow shows for `warn` seconds (`starfall.rs` header) | A drop not yet `down` whose landing disc covers squad members; the lob's target | Rare. A rule (step out of a shadow) is defensible; see section 4 |
| M7 | Step out of its own fire | **Bot:** `fire=0.5` (on) steps back when a member below half health was hurt with no slime near; `cool` (move out of heat) is off (`strat.rs:1915`) | Members' `heat` above 0.2 (`HOT`); damage with no slime contact | Imitation and drills, as M1 |
| M8 | Hold ground at a choke | **Bot:** FallBack + `bunker=1` stands at the narrowest cut; the choke wall (`choke`) is off. **AI:** funnels through narrow places only while walking (`funnel.rs`) | The map read's cut (`strat/map.rs:520 plan`) within 1 range, with the slime's approach through it | Drills: stand at the cut vs elsewhere, scored over 60 s |
| M9 | Regroup (close up, rejoin squads) | **AI:** members past `STRAY` (14 cells) stop counting toward the middle (`squads.rs:62`); the formation pulls them back. **Bot:** `regroup` dial (the commander forces it to 0); merges every turn | Member dispersion; own squads near each other | Imitation (merge, tighter spread) |
| M10 | Pull back to heal | **Bot:** when "eaten" with no aim point, `Cmd::Heal` (`strat.rs:1850`) | Health trend; whether a held crystal is near (healing there is 6x faster) | Imitation (heal, 184 times), and drills |

### 1.4 Fire, including how auto-aim picks targets

**How auto-aim picks** (the owner is content to leave aim to it). Each step, for each soldier not volleying:

1. **What it reads** (`cmd.rs:874 sight`, `903 read_aim`):
   - The GPU engine gives each soldier the 4x4-cell block holding the most walkers in its sight, how many walkers are there (`dense`), and how many touch the soldier.
   - Sight is the gun's reach. A soldier on **Defend** with nothing to guard or clear reads only 7.5 cells (`Rules::defend`).
   - Free, guarding or clearing soldiers read 12 cells first (`near_first`). Only when that finds nothing do they read the whole reach, for 4 frames (`FAR_FRAMES`).
2. **What it fires at** (`cmd.rs:914 target`):
   - A mini-boss first: one within 12 cells while slime is near, else one anywhere in reach (`bosses.rs:1811 boss_aim`).
   - Otherwise its own block, if `dense ≥ aim_min` (1) and the line is clear of rock and walls.
3. **What the fire mode allows** (`cmd.rs:842 stance_of`):
   - **Hold** fires at nothing.
   - **Free** takes the block.
   - **Defend** fires only when a walker is on the soldier, the block is within 7.5 cells, or the block is on the zone it guards or the crystal it clears.
   - Attack-move and attack orders always fire Free. The exception is the commanded squad on Hold fire, which still holds.
4. **When it fires:** each soldier on its own clock, the gun's gap plus or minus a quarter (`squads.rs:1985-2037`).
5. A shot costs no food (`Rules::price` 0), so Hold saves only the alarm every hit lays.

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| C1 | Volley at a point (manual aim). **Low priority** by the owner's note | Every member fires at the point on its own clock, whatever its fire mode. The point follows the cursor (it is re-sent when the cursor moves 0.75 cells). The squad faces it | frame while held | hold the left button | `squadmode.rs:424 aim`, `726` → `Cmd::Fire(q, Some(p))`, `squads.rs:2444` | any point | rule: `aim_at` (`strat.rs:1395`), the heaviest square in range with a clear line, each turn and at `aim` Hz between turns. With `stance=1`, only on a clump of ≥ 15 walkers a soldier (`fire_turn`, `strat.rs:1321`) | yes (37,957 lines, 1,212 presses, 14% of time) |
| C2 | Let go of the volley | Members return to auto-aim | 1 s | release | `Cmd::Fire(q, None)` | yes/no | rule: `fire_turn` lets go when the slime is loose or a quarter of the squad is bitten | yes |
| C3 | Fire mode: Defend or Free | See the auto-aim description above | 5-30 s | X; the card's fire button | `squadmode.rs:1596 squad_fire_mode` → `Cmd::Stance` per soldier | 2 | rule (`stance=1`): Defend while home or at a post, Free elsewhere | yes (320 distinct switches) |
| C4 | Hold fire on/off | Fire nothing (a left click still volleys). The window remembers the mode to go back to (`App::unheld`) | 5-30 s | Z | `squadmode.rs:1618` → `Cmd::Stance(HoldFire)` | on/off | rule: hold while walking to build with nothing near (`fire_turn` mode 3) | yes |
| C5 | Focus a mini-boss, heart or fruit | By volleying on it or attack-moving to it. Bosses are also auto-aim's first pick | 5-30 s | C1/B3 | `bosses.rs:1811` | one of the live bosses | partly: the origin siege and storm (`strat.rs:2480-2525`); otherwise the AI | partly: `boss` events every 5 s |
| C6 | Fire mode of squads you do not command | They fire by their own mode. Hold fire holds them unless they are on attack-move | minute | command them (A1), then C3/C4 | `cmd.rs:842` | per squad | rule: `jobs.rs` guard keeps its mode; the main squad's is set by `fire_turn` | yes |

### 1.5 Healing and survival

There are no medics, no heal devices and no heal cards: grep for `medic` and `heal` in `rounds.rs`, `bodies.rs` and `run.rs` finds none. Healing happens only by the Heal order.

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| H1 | **Heal** | The squad stops. Each member that has been still, unbitten and not firing for 1 s heals: 10 health/s by a held crystal, 1.67/s elsewhere, 0.25 food a point. Any order ends it (`cover.rs:34 HealRules`, `94 heal`) | 5-30 s | L; the card | `squadmode.rs:1574` → `Cmd::Heal` | yes/no | rule: only when "eaten" with no aim point near and food in the bank (`strat.rs:1840-1856`) | yes (184) |
| H2 | Where to heal | By a held crystal is 6x faster | 5-30 s | B2 then H1 | (as H1) | a crystal or here | never chosen | partly |
| H3 | Split off the wounded to heal | A7 then H1 elsewhere | minute | Shift-split | `Cmd::SplitHurt` | N | never | yes |
| H4 | Step back when bitten or burning | See M3 and M7 | 1 s | B1/B2 | n/a | n/a | rule/dial `back=0.5`, `fire=0.5` | yes (as moves) |
| H5 | Armour, Fireproof | Shop items between planets (`run.rs:1287`, 1303) | planet | shop | `run.rs` | levels | dial `shop=hp/.../fireproof` | log head `bought=` |
| H6 | Keep a soldier's price in the bank so a wiped squad can come back | A run ends at the last death (`turn.rs:770`) unless a recruit is training | minute | (not buying) | `cmd.rs:483`, `turn.rs:770` | food held back | dial `spare` (0) | partly (`bank=`) |

### 1.6 Recruiting and spending

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| E1 | **Buy a soldier** | Paid now; the price rises with each soldier (`cmd.rs:659 reprice`). It trains for 6 s in a run (`RECRUIT_TIME`, `run.rs:292`), into the commanded squad (`cmd.rs:501`). Several squads training slow each other down (`cmd.rs:609`). Up to 200 soldiers | 1-30 s | B; the card | `cmd.rs:483 buy` | buy / don't, and which squad (via A1) | rule: the bank loop (`strat.rs:1750`): `hold` soldiers before buildings, `cap`, then buildings first with a 60 s savings wait. The posture rewrites `hold` | yes (`buy` 3,381; `spend` lines) |
| E2 | Spend split (soldiers / income / defence) | Emerges from E1 and F1-F7 | minute | (all of them) | n/a | n/a | rule: the posture's dials (`think.rs:402 dials`) | partly (`spend`, ledger `out_*=`) |
| E3 | Mid-planet shop | **None in a run.** The loadout panel sells nothing on a planet (`run.rs:3369 selling`); only the endless mode sells between waves | n/a | n/a | n/a | n/a | n/a | n/a |

### 1.7 Building

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| F1 | **Pump on a crystal** | The main income. Snaps onto a crystal | 5-30 s | U; the card, then click | `input.rs:411` → `Cmd::Build(Pump)` | a free crystal | rule: `want`'s next pump (charge over walk), `more` via `front_pick`; how many from the posture | yes (457) |
| F2 | Upgrade a pump | Up to 3 levels | minute | the pump card on a pumped crystal; the building card | `Cmd::Upgrade` | a pump | dial/posture `up` (Expand sets 1) | yes (`upgrade` 34, all kinds) |
| F3 | **Wall** | A segment snapped to rock (`wall_snap`), paid by the cell | 5-30 s | V then drag | `input.rs:411 WALL` → `Cmd::Wall`/`Build(Wall)` | two points (continuous) | rule/template: `defences()` arcs round a guarded pump (`strat.rs:1467`); `wallin` and `choke` (`strat.rs:2071`, `map.rs`) are off | yes (358) |
| F4 | Door | Cut into a wall with a click. Soldiers walk through it; to the slime it is wall | minute | G on the build page, click a wall | `Cmd::Door` | a point on a wall | never (only `choke`, which is off) | yes (169) |
| F5 | Turret / mortar / sprayer (hunter: design only) | Placed from a quick-build slot's design (`Cmd::Place`) or plain | minute | build page T / B / N | `Cmd::Place`, `Cmd::Build` | body × design slot × point | template: `defences()` puts turrets in a ≤160° arc at r+4, mortars behind, sprayers in front, hunters at the sides. The count comes from the posture (Fortify gives ≥2 turrets); `mortars`, `sprayers` and `hunters` are 0, so they are never built. `design_slot` picks the strongest design (`strat.rs:2208`) | yes (turret 73, mortar 3, place 7) |
| F6 | Lure | Calm slime streams to it | minute | L on the build page | `Cmd::Build(Lure)` | a point | dial `lure` (false), so never | yes (2) |
| F7 | Siren, outpost | Hidden in runs (`draw.rs:3941 run_hidden`) | n/a | n/a | n/a | n/a | n/a | n/a |
| F8 | Who raises a ghost | The commanded squad goes to raise it. With no squad commanded, the nearest free soldier is sent (`Cmd::Send`). Shift queues it | 5-30 s | placing it; right click on a ghost | `input.rs:177 builders`, `209 resume` | a squad | rule: the nearest ghost with little slime on it gets the main squad (`strat.rs:1965`) | yes (`sorder build` 701, `queue build` 993, `squeue build` 236, `send` 3) |
| F9 | Order of building | The queue | minute | Shift + places | (as F8) | an order | rule: `want()` order (pumps, then sites, then upgrades) | yes |

### 1.8 Building management

| # | Choice | What it is | Clock | Player control | Code entry | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|
| G1 | Call off a ghost | Its full price comes back | minute | the building card; Delete | `input.rs:283` → `Cmd::Unbuild` | rule: drop a stale ghost (20 s unapproached, or 40 s at the site, `strat.rs:1965-2010`) | yes |
| G2 | Demolish a standing building | Part of its price back | minute | the building card | `Cmd::Demolish` | never | yes (0) |
| G3 | **Repair** on/off | It mends itself in 20 s from nothing to whole (`REPAIR_SECS`, `raising.rs:46`), paid as it mends, paused with slime within 2 cells | minute | the building card's R | `raising.rs:257 set_repair` → `Cmd::Repair` | never | yes (32) |
| G4 | Harden a wall | 5 levels (`doors.rs:33`) | minute | the building card's U | `Cmd::Upgrade` | never | yes |
| G5 | Turret renders | Upgrade: food for each kill near it | minute | the turret card on a turret | `Cmd::Upgrade` | never | yes |
| G6 | Refit to another design | Free, at once | minute | the building card | `Cmd::Refit` | never | yes (0) |
| G7 | A turret's own loadout and gun | | minute | the building card | `Cmd::TurretLoad`/`TurretArm` | never | yes (0) |
| G8 | Lure switch, one or all | | minute | the building card; J | `Cmd::Toggle` | never | yes (0) |

### 1.9 Kit mid-planet (devices, autocast, loadouts)

| # | Choice | What it is | Clock | Player control | Code entry | Choice set | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|---|
| K1 | **Use a device**: blast, det cord, mine, sleep gas | Free. One slot per squad, on a cooldown. The target must be within the kit's reach of a squad member | 5-30 s | the E page, then click (cord: drag). Mine is R and gas F in squad mode | `input.rs:721 use_tool` → `Cmd::Device`, `gear.rs:88` | the tools the run owns (≤4) × a point (cord: a line) | dials `blast`, `mines` (`strat.rs:1142 tools`), both 0, and the league buys no device body (`body` None). So never. Cord and gas are never used by any plan | yes (15: mine 9, blast 5, cord 1) |
| K2 | Autocast per body | The body goes off by itself at slime ≥ 12 cells from the squad (`autocast.rs:36`) | planet | the shop's Tools tab (in the field too) | `Pick::BodyAuto` → `Cmd::Auto` | on/off per body | follows the run's bodies (none in the run plan) | yes (65, mostly at the start) |
| K3 | Which loadout a squad fires | | minute | H: the loadout panel (pauses the game) | `menu.rs:2037 open_panel`, `2070 close_loadouts` → `Cmd::Arm`/`Load` | one of the run's loadouts | never mid-planet (only holding groups, `strat.rs:2265`; `split=0`) | partly: `arm` 169 and `load` 104 lines, mostly at landing; the picks themselves are not logged |
| K4 | Rearrange cards and guns between loadouts and slots; turrets' and devices' loadouts; quick-build slots | Nothing is bought | minute | H panel (`Pick::Move`, `Card`, `Carry`, `TurretsUse`, `DevicesUse`, `Quick`, `QuickOf`, `CarryTurret`, `CarryBody`) | `run.rs:1597 Pick` | combinatorial | never mid-planet; the league shop does it between planets | partly (resulting `arm`, `load`, `design` lines; `gun` lines) |
| K5 | Test keys H, Shift+H, Ctrl+H (outside a run) | Roll guns and bullets | n/a | H | `input.rs:14-114` | n/a | n/a | yes |

### 1.10 World objectives and pickups

| # | Choice | What it is | Clock | Player control | Code entry | Bot today | Logged (owner) |
|---|---|---|---|---|---|---|---|
| W1 | **Pick up starfall ore** | Soldiers standing by a drop take its worth in shop points. It lasts about a minute, and slime eats it | 5-30 s | move there (B2) | `starfall.rs` | dial `drops` (`strat.rs:1942`, `1214 drop_to_take`), 0, so never | partly: event lines, ledger |
| W2 | Pick up a boss core | Lasts 15 s; walkers soak it back | 5-30 s | B2 | `cores.rs` | as W1: never | partly |
| W3 | Break a heart or mini-boss | A heart forms on a crystal the slime has held packed for 2 minutes | minute | C1/B3/B6 | `stand.rs`, `bosses.rs` | rule: the origin siege and storm (`strat.rs:2480`); otherwise the AI's boss-first aim | partly (`boss` lines) |
| W4 | Rescue the dug-in squads (contract) | Their commands are refused until they are reached (`rescue.rs:164`); then walk them home | minute | B2, A9 | `rescue.rs` | never (a test hand `rescue` exists, `hands.rs:1296`) | partly |
| W5 | Play to the planet's contract | Lose at most N, win quickly, break N bosses, pump N food, forage N ore (`route.rs:102`) | planet | (all of the above) | `route.rs` | never; the bot does not read contracts | **no**: not in the log head |
| W6 | Attack the core | `Order::Attack` when the attack-move lands on the core's ring | minute | R on the core | `input.rs:411`, `turn.rs:750` | never. **Unsure** whether run planets have a core (`CoreKind::Headless` skips it) | yes |
| W7 | Which crystal the slime is starved of | Drain the crystal it sits on | minute | B6 | n/a | dial/posture `starve` (Attack sets 6) | yes |
| W8 | Lure slime into turrets or off a crystal | | minute | F6, G8 | n/a | never (`lure` false) | yes |

### 1.11 Time, camera, information

These change what the player sees and how long he has to think, not the simulation. The exception is A1.

| # | Choice | Control | Logged |
|---|---|---|---|
| T1 | Camera pan, zoom, follow; Space to the newest alert; minimap | middle drag, arrows, wheel, Space, M | partly: the `frames` line, once a second, has `at=` and `zoom=` |
| T2 | Pause (free thinking time) | P | **no** (no game-time lines while paused) |
| T3 | 4x speed | Tab | partly (`fast=` on `frames`) |
| T4 | Scent view, building bars, slime voice, sound | F2, Alt, K, O | partly (`sound key`) |
| T5 | Note plus a save | F9 | yes (`note`); the save goes to `play-saves/` |
| T6 | Restart, skip, end the run, quit | menu | `end` line |

### 1.12 What the game decides by itself (soldier AI, every step; no player choice)

| # | What | Code |
|---|---|---|
| S1 | Each soldier's target and when it fires | `cmd.rs:874-988`, `squads.rs:1954-2037` |
| S2 | Places in the formation, anchor pace, ranks matched to places | `squads.rs:1631 squad_turn`, `1266 rank_squad`, `steer.rs` |
| S3 | Attack-move: stand to fight or walk on | `squads.rs:1585 fight_turn` (`fight_hold` 1 a member, at least 3) |
| S4 | Pathing on walking maps; funnelling into a column; squeezing in gaps | `paths.rs`, `funnel.rs:218`, `squads.rs:897` |
| S5 | A ring round the crystal it was sent onto | `squads.rs:676 ring_round` |
| S6 | Elbow room | `paths.rs:1084` |
| S7 | Raising (where builders stand; a wall waits for its footprint to clear) | `raising.rs:312 build_turn` |
| S8 | The next queued order when the work is done | `cover.rs:62 cover_turn`, `squads.rs:1010 squad_next` |
| S9 | Draining; the next crystal when one runs dry (`Rules::seek`) | `cmd.rs:767`, `791` |
| S10 | Heal ticks; repair and harden ticks | `cover.rs:94`; `raising.rs:276` |
| S11 | Autocast | `autocast.rs:36` |
| S12 | Turrets, mortars, sprayers and hunters pick their own targets | `buildings.rs` |

**There is no automatic retreat, kite, dodge or heal anywhere in the game's AI.** Every movement under pressure is the player's (or the bot's).

### 1.13 Between planets (the run level, for completeness)

| Choice | Code entry | Bot today |
|---|---|---|
| Shop: items, cards, guns, bodies, turret designs, relics, rerolls, holds | `run.rs:1597 Pick` | rule: `league.rs` shop with the `want`, `shop`, `cards`, `gun`, `counter` dials. **`shelf=true` puts wanted cards on the shelf as if offered**, so the bot's kit is one a player could not have |
| Loadouts and quick-build slots | `run.rs:1597 Pick` | rule: the league shop |
| Star-map route (pip, slime kind, contract) | `league.rs:966 pick_pip` | rule: the nearest pip to a fixed dial; ignores kind and contract |

---

## 2. Gaps

### 2.1 Choices the player makes that the bot never makes

(Owner counts over 618 minutes.)

**Attention**
- Switching the commanded squad (765). The bot always commands its main squad, so a guard squad never gets the lead's 2x edge.
- Letting go (189), picking squads with a box (1), linking (0).

**Movement**
- **Steering (29% of his time).**
- Queued waypoints (352 squad queues, 993 queued builds).
- Formation shape (106), facing (193), frontage and parts (128), group layout.
- In practice spread too (800): `spread=0`.
- Holding crystals for guard income as a strategy.

**Structure**
- Split in half (167), split off the wounded, pull chosen soldiers out.

**Fire**
- Nothing is missing outright: fire mode is on through `stance=1`.
- Hold fire is used only while building.

**Healing**
- Healing on purpose (184; the bot heals only after being "eaten"), choosing where to heal, splitting the wounded off.

**Building**
- Doors (169), hardening, turret rendering, repair (32), demolish, refit, per-turret loadouts, lures and their switch.
- Mortars, sprayers and hunters: their counts are dials that are 0.
- Walls in any shape but a template arc. `choke` is off.

**Kit**
- Every device (15). Cord and gas are never used by any plan.
- Autocast switches; any loadout change mid-planet (K3, K4).

**World**
- Ore and cores (`drops=0`), the rescue, contracts, the core.

**Micro**
- Sidestepping, dodging, breaking up a gathering wave, reading encirclement (M3-M6).

### 2.2 Choices the bot makes only by a fixed dial (run plan values)

| Dial | Value | What it fixes |
|---|---|---|
| `per` | 200 | walkers a soldier the squad takes on (every "takeable" test) |
| `back` | 0.5 | health to step back at |
| `fire` | 0.5 | step out of fire below this health |
| `edge` | 0.7 | kiting distance as a share of range |
| `clump` | 15 | walkers a soldier for a volley |
| `aim` | 1 or 6 | re-aims a second |
| `standoff` | 0 | |
| `cap` | 80 / 200 | most soldiers |
| `go` | 30 / 0 | soldiers before going out; the posture rewrites it |
| `siege` | 3 | origin siege threshold |
| `storm` | 0.5 | |
| `clock` | 480 | |
| `push` | 40 | |
| `broke` | 20 | |
| `counter` | 1 | |
| `cards` | 1 / 0 | |
| `shop`, `want`, `gun` | lists | the kit |
| `mortars`, `sprayers`, `hunters`, `lure`, `kite`, `brace`, `cool`, `choke`, `wallin`, `blast`, `mines`, `drops`, `split`, `spread`, `regroup`, `grow`, `spare` | 0 / off | each a whole choice switched off |

The commander rewrites these by posture: `pumps`, `up`, `hold`, `go`, `more`, `take`, `guard`, `turrets`, `walls`, `starve`, `defend`, `mop` (`think.rs:402`).

### 2.3 Choices the bot makes by hand rule (candidates to replace with learned choosers)

**Posture** (`think.rs:320 decide`). The thresholds:
- `EDGE` 1.5;
- bleeding 20% in 20 s;
- losing ground 1.25x in a minute with an army of at least 8;
- pressing 50 × army;
- affordable within 30 s of income;
- mop below 3% of the start or 1,500;
- dwell 20 s.

A learned override already exists: the ridge posture-value model, `learn=0.05` (`think.rs:622`). The danger net (`think=2`) is off.

**Crystal pick:** worth over walk, or `front_pick` with fixed weights `[1,1,1]` (`edge.rs:206`).

**Building**
- The bank loop's order and 60 s savings (`strat.rs:1750`).
- Defence template geometry (`strat.rs:1467`).
- Ghost timeouts.

**Squads**
- Guard squad size and when to split or merge: `jobs.rs` constants `MIN_ARMY` 12, `MAIN_KEEP` 8, `PER_GUARD` 50, `ON` 60, `OFF` 20, `QUIET` 20.

**Fire, movement and healing**
- Fire discipline (`fire_turn` modes).
- Volley mark (`aim_at`).
- Step back geometry: one range from the aim point.
- Edge re-planning: `STRETCH` 2 ranges, `NEAR` 0.6.
- Bunker spot.
- Heal trigger.

### 2.4 Things the bot does that a player cannot (fairness for imitation and comparison)

- It reads the whole map's slime grid every call (`Sense::of`); the owner sees one camera view.
- It re-aims at 6 Hz with no reaction delay.
- It never pauses and is never limited by attention.
- It sends Merge and SplitOff every turn as bookkeeping.
- Its league shop sells it cards the run did not offer (`shelf=true`).

---

## 3. Proposed hierarchy

```
L0 Run (between planets)        kit, route, contract              per planet
 └─ L1 Plan / tempo             posture + spend mix + army target   think every 5 s, hold ≥20 s; horizon 60-180 s
     └─ L2 Objectives            per squad: objective + place + risk limits; structure; attention; build projects
        │                                                         every 5 s or on events; horizon 20-60 s
        └─ L3 Squad tactics      per squad: move, order kind, fire mode, spread, heal, device
            │                                                     every 1 s; horizon 3-20 s
            └─ L4 Soldier micro   the game's AI (section 1.12): aim, shot clocks, formation places, paths
                                                                  every step; game-owned
```

Each level hands the next a **parameterised goal**: a small discrete action whose parameters are candidate ids or bins, not free coordinates. Each level can then be learned on its own with its own horizon. Every arrow is a function the bot already has, so each level can be swapped in place.

### L1: Plan and tempo (replaces `think.rs decide` and `dials`)

- **Output to L2:**
  - posture, one of 6 (`think.rs:54`);
  - spend mix, one of about 6 templates over {soldiers, income, defence, repair};
  - army target, one of {8, 16, 32, 64, cap};
  - risk appetite (`per`), one of {100, 200, 400} walkers a soldier;
  - food kept back (`spare`), one of {0, 1, 2} soldiers' prices.

  As factored heads that is 6+6+5+3+3 outputs.
- **Observation:**
  - today's obs row: 19 scalars plus the 7x7 grid (`think.rs:546`);
  - a whole-map coarse slime grid (the log's 32-wide `slime` map);
  - which crystals are held, pumped or guarded;
  - context: depth, pip, slime kind, contract, kit power.
- **Signal:**
  - drills from league saves with `force=POSTURE` (`league/saves.rs`, `research/drills/learn.py`), scored by the change in win chance over 60-120 s;
  - the `explore` arm's random postures in whole games (`posture-value/fit.py`).

  His logs serve only as evaluation (agreement in like states): his posture is latent and changes a few times a game.

### L2: Objectives and allocation (replaces the hunt's crystal pick, `front_pick`, `jobs.rs`, the bank loop's "what", the `defences()` template, drops, siege, bunker)

- **Output to L3,** for each squad, a goal:
  - objective kind: hold crystal, drain crystal, raise or fortify a site, wall plan k, push a slime mass, break a heart or boss, take a drop, rescue, bunker, mop sweep;
  - target: a candidate id, giving a point;
  - hold radius, one of {0.5, 1, 2} ranges;
  - risk limit: walkers a soldier inside 1 range before giving way, 3 bins;
  - health to stay, 3 bins;
  - default fire mode: Defend or Free.

  Also:
  - structure ops: split off N (N from `split_sizes`), merge, link;
  - **which squad is commanded** (A1);
  - a build project list: kind plus candidate spot, or wall plan id from `map.rs`.
- **Encoding:** a pointwise ranker over candidates (about 40 crystals, sites, chokes, masses, drops, bosses). Each candidate is scored per squad, and the best is taken with no repeats. The split size is one of 5. The commanded squad is one of up to 16.
- **Observation:** a feature row per candidate, as `front_pick` already computes:
  - log charge;
  - slime guarding it against what the squad can take;
  - the walk to it through slime;
  - distance from held ground;
  - our buildings near it;
  - raids heading its way.

  Plus a row per squad (size, health, range, gun, place) and L1's goal.
- **Signal:**
  - **Imitation now:** his `sorder`, `squeue`, `clear`, `build`, `wall` and `door` commands, snapped to candidates using the `map` and `crystals` lines.
  - **Drills:** `force=objective` alternatives. This needs a new branch knob.

### L3: Squad tactics (replaces `edge.rs`, `fire_turn`, step back, brace, cool, heal trigger, `tools`)

All of section 1.3 lives here as one movement head.

- **Output: Cmds**, as factored heads.

  | Head | Choices |
  |---|---|
  | move | one of the 49 cells of the 7x7 egocentric grid (0.5 range a cell), or "keep the objective walk". This covers both steer-like and short right-click moves |
  | order kind | move, attack-move, guard here |
  | fire mode | Defend, Free, Hold (+ optional "volley at cell c", 49, low priority) |
  | spread | 5 steps, or no change |
  | heal | yes/no |
  | device | none, or tool × cell (≤ 4 × 49) |
  | formation | rare; can sit at L2 |

- **Observation:**
  - the 7x7 slime grid at **t, t-1 and t-2 s**, so velocity shows: surge, gather, the slime dying;
  - 7x7 grids for passable ground, walls and doors, and our buildings;
  - heat cells;
  - mean and minimum health, how many are bitten, heat;
  - device cooldown, range, whether the squad is commanded;
  - the vector to the L2 target and the goal's risk limits;
  - the nearest boss's offset and velocity;
  - starfall shadows.
- **Signal:**
  - behaviour cloning from his per-second `near` lines (being added), with the next command or movement as the label;
  - then short drills from saves (`kite.sh` and `rewind.sh` style, 10-30 s) scored by kills, losses and the change in win chance at 60 s.

### L4: Soldier micro: leave it to the game's AI

Leave aim to auto-aim (the owner's preference), along with shot clocks, formation places, paths and funnels. What L3 controls is fire mode, spread and formation, which are L4's parameters. Tune L4 numbers (`near_first`, `defend`, `fight_hold`) only as game design, not as bot learning.

### Choices that cut across levels, and where I would put them

| Choice | Level | Why |
|---|---|---|
| The commanded squad (A1) | L2 | It is attention plus a 2x combat edge plus where recruits go |
| Buying | L1 sets the mix; a per-second executor spends to it | An executor is not a decision. Who receives the recruit follows from A1 |
| Split off wounded / peel a group | L3 may request it; L2 owns structure | L3 cannot know the other objectives |
| Devices | L3 | Free and on a cooldown; no budget needed |
| Repair / harden | L2 project list, from L1's defence share | |
| Drops | L2 | Time-critical (15-60 s life). Needs event wake-ups, not only the 5 s beat |
| Queued waypoints | L3 | Emits a chain of moves, or L2 gives a route |
| Loadout changes mid-planet | L0 (between planets) | Mid-planet is rare and combinatorial |

---

## 4. Learnability

**Data available**
- **His logs:** about 44 game minutes a day (618 minutes over 14 days; 11-22 had 125). Only **14 logs carry `map` lines and 8 carry `slime` lines (about 34 minutes)**, so state-conditioned examples are few today. The `near` line will add about 1 row per squad per second: about 2,650 game seconds a day × about 1.3 squads ≈ **3,400 rows a day**.
- **PC drills:** a 60 game-second branch costs about 15-60 real seconds on steps 5-8; I assume 30 s. On the 1070 a branch is a sample, not a replay, so take 3 repeats. On lavapipe a branch replays exactly, so 1 repeat suffices.
- **Whole games:** 15 s to 13 min each. Keep them for gates, not labels.

**Rough need**
- About 1-2k labelled decisions for a linear or ridge chooser on about 30 features.
- About 10-30k rows for a small MLP head on the 7x7 grids plus scalars.
- About 200 examples a class for any class that should be predicted.

| Group | His examples (618 min) | Per day | Drill cost per labelled decision | Verdict now | What would make it trainable |
|---|---|---|---|---|---|
| L1 posture, spend mix, army target | latent; about 3-6 phase changes a game | about 30 | 6 postures × 3 reps × 60-120 s branches ≈ 9-36 min, so about 50-150 a day | **Drills: yes,** in 1-4 PC weeks for 2k. Explore-arm whole games are cheaper per row. Imitation: no | Wider explore runs; branch knobs for spend mix and army target |
| L2 crystal / site pick | sends 2,454 + drains 105 + pumps 457; about 500 with map state today | about 175 sends + 33 pumps | 4 candidates × 3 reps × 60 s ≈ 6 min, about 240 a day | **Imitation: in about 1-2 weeks of his play** once every log has `map`/`slime` lines (they do since 11-30). **Drills: yes** (about a week) | A `force=objective` branch knob; candidate ids written at command time |
| L2 split / merge / link | 167 / 95 / 0 | 12 / 7 / 0 | 2-3 alternatives × 3 × 60-90 s ≈ 5-15 min | Imitation: no (months). **Drills: yes** (about 2 weeks) | Knobs `force=split:N` and `force=merge` |
| L2 commanded squad | 765 switches | 55 | cheap: 20-30 s branches | **Imitation: yes,** once the `near` line covers all squads | Log every squad, not only the commanded one |
| L2 walls, doors, wall plans | 358 walls, 169 doors | 26 / 12 | expensive: a wall's worth shows over 60-180 s and depends on later raids, so about 20-40 min a decision | Imitation: only by snapping his walls to `map.rs` cut candidates (about 300 so far). Drills: slow but feasible on few plan ids | Write the map's candidate cuts in his logs. Score at 120 s on saves taken before raids |
| L2 turret bodies, lures, harden, upgrade, repair, refit, turret loadouts | 73 turrets; under 35 each for the rest | ≤5 | slow (defence value shows only when attacked) | **Not trainable now** (too rare to imitate, too slow and confounded to drill) | More play with turrets. Or fold them into L1's defence share plus an L2 "defend site X" objective scored by drills |
| L3 move (all of 1.3), order kind | steer 21k lines (4,109 starts), sends 2,454 | about 290 steer starts; about 760 s steering | 4-5 alternatives × 3 × 10-20 s ≈ 2 min, about 700 a day | **Imitation: yes** once the `near` line lands (20k rows in about 6 days of his play). **Drills: yes** | The `near` line with grids at 1 Hz for every squad; a branch knob forcing a movement head for N s |
| L3 fire mode / hold | 320 distinct switches; volley 1,212 presses | 23; 87 | cheap: 10-20 s | Imitation: thin (Defend/Free/Hold about 100 each); about a month. **Drills: yes** | Log the mode per squad (today it is per soldier) |
| L3 spread | 800 (+ facing 193) | 57 | cheap | **Imitation: yes,** about 2-3 weeks | |
| L3 heal | 184 | 13 | 20-60 s | Imitation: marginal. **Drills: yes** | |
| L3 devices | 15 | 1 | cheap (10-30 s) | **Imitation: no. Drills: yes,** if the bot owns devices (the run plan buys none) | Plans that buy blast, mine, cord and gas bodies, so drills have them |
| L3 sidestep / dodge (M5, M6) | not identifiable | rare | needs saves with a lunging boss or falling ore | **Not trainable now** | Per-second boss and drop positions in the log and the obs |
| L3 manual volley point (C1) | 37,957 lines | | | Optional; the owner prefers auto-aim | |

**Where a hand rule is defensible.** Each case is argued, not defaulted.

- **Candidate generators**: crystal lists, `map.rs` choke plans, build spots, the 7x7 cells. They define the action space rather than choose. They must be broad and include "none/continue", or the rules cap what can be learned.
- **Repair on when hurt, calm and affordable.** It is rare (32 times), it pays off over minutes, and it is nearly monotone in value. Keep it a rule until L2 can score "defend site X".
- **Stepping out of a falling ore's shadow.** It is rare and has an obvious best answer. A drill would just confirm the rule.
- **Mid-planet loadout changes.** They are rare and combinatorial; they belong to the between-planet shop.
- **Housekeeping**: stale-ghost cancel, invalid placement checks, re-sending unchanged orders.
- **Wall hardening** until walls become an L2 objective. It is rare (34 upgrades of all kinds), and its value appears only under later raids.

---

## 5. Risks and open questions

1. **The hierarchy can become hand rules again.** The levels' interfaces are hand-made: the objective kinds, the candidate generators, the risk bins. If L2's candidates are only what `front_pick` would consider, the learner inherits its ceiling. The 11-30 strategy review says the same (`research/bot-review-2026-11-30/strategy.md` §8). Keep every candidate set wide and logged. Judge each level against "rule plus random" on held-out saves.
2. **Choices that cut across levels** (see the table in section 3): attention, splits, buying, wounded splits, drops, queued paths. A level that cannot express them falls back to rules. Allow L3 to *request* structure changes from L2.
3. **Credit and horizon.**
   - The change in win chance comes from a model fitted on the bot's own games, so it is a state value under the old policy.
   - At L3's 10-20 s horizons the change is tiny against noise. The 1070 also sums in a different order each run.
   - Short proxies (kills and losses) risk teaching running away, which is the owner's worry.
   - So use both: a 20 s proxy for ranking and a 60 s change in win chance as a veto.
4. **Distribution shift.** L3 cloned from him sees his L2 situations. Under the bot's L2 it will meet other states. DAgger-style relabelling needs drills, not more of his play.
5. **Unequal information.** The bot reads the whole map; he sees one camera view at 4K. Cloning him on whole-map features adds information he did not have. Either restrict L3's observation to egocentric grids, which is fair, or accept the mismatch.
6. **Branching his moments.**
   - `branch=` accepts only league saves (`league/saves.rs:298` checks `HEAD`).
   - His F9 window saves (`play-saves/`) cannot be branched today, and they carry no bot memory.
   - A converter would let drills start from the states he actually reaches. **Unverified** how hard that is.
7. **What the logs must add for this to work:**
   - The **`near` line, for every squad and not only the commanded one**:
     - middle, facing, order kind and target, destination, queue length;
     - formation and spread; per-squad fire mode (today it is per soldier);
     - volley point, or the cursor's world point even when not firing;
     - commanded or not;
     - mean and minimum health, how many are bitten, heat, device cooldown;
     - the 7x7 slime grid at `think.rs`'s `CELL` 0.5 range, plus a 7x7 grid of passable ground and walls.
   - The commander's `obs_row` scalars every 5 s in his games too, so both sides share features (method review, hole 9).
   - Candidate ids at command time (crystal, building, `map.rs` cut).
   - Boss and drop positions at 1 Hz.
   - The wave phase. It is hidden; log it for analysis, not as an input.
   - The contract and route node in the head line.
   - Pause intervals in wall time; the loadout panel's picks.
8. **Rare but decisive choices** (doors, choke walls, turret mixes, devices) may matter more than their counts suggest. His Ulmus opening was a wall at 2.3 s and a door at 22 s. Imitation alone will under-weight them, so they need drills or an L2 objective that forces them into play.
9. **Command volume and fairness.** He issues a command in 49% of seconds. The bot sends orders every second, and Merge and Active as bookkeeping. To compare the bot with him, cap the bot's distinct choices per second at his rate.
10. **Unsure items:**
    - B13: whether squad facing affects anything but drawing and the split's front.
    - W6: whether run planets have a core.
    - The exact keys on the building card beyond Repair R and Harden U, which come from the wiki (`wiki/world/squad-mode.md`).
    - Whether `Cmd::Face`, which the window never sends, matters.
