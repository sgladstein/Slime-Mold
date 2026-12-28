---
title: Squad mode
kind: design
status: open
updated: 2026-12-16
sources:
  - Reports/arc-formation-2026-12-12/README.md
  - Reports/auto-fire-2026-11-18/README.md
  - Reports/bug-sweep-2026-11-14.md
  - Reports/build-flow-2026-11-14/README.md
  - Reports/building-select-2026-11-28/README.md
  - Reports/command-card-2026-11-15/README.md
  - Reports/formations-in-a-fight-2026-12-03/README.md
  - Reports/formations-on-the-move-2026-11-28/README.md
  - Reports/free-camera-2026-11-15/README.md
  - Reports/guards-2026-11-15/README.md
  - Reports/heal-directions-2026-12-04/README.md
  - Reports/heal-heartbeat-2026-12-05/README.md
  - Reports/heal-huddle-2026-12-03/README.md
  - Reports/heal-looks-2026-12-04/README.md
  - Reports/heal-looks-redo-2026-12-04/README.md
  - Reports/manual-aim-2026-12-03/README.md
  - Reports/manual-aim-look-2026-12-04/README.md
  - Reports/map-sharing-2026-11-16/README.md
  - Reports/narrow-squads-2026-11-15/README.md
  - Reports/pathfinding-2026-11-20/README.md
  - Reports/pathfinding-playtest-2026-12-11/README.md
  - Reports/soldier-cap-2026-11-16/README.md
  - Reports/squad-mode-2026-11-14/README.md
  - Reports/squad-movement-2026-11-16/README.md
  - Reports/wasd-tight-2026-12-03/README.md
code:
  - Burst::sight
  - Cmd::Bend
  - Cmd::FormFace
  - Cmd::Spread
  - Engine::fling_slide
  - FormRules
  - Formation::Arc
  - Formation::Column
  - Formation::Line
  - Formation::Ring
  - Game::clear_of_gap
  - Game::column_about
  - Game::demolish
  - Game::drawn_between
  - Game::fight_turn
  - Game::ghost_places
  - Game::guard_share
  - Game::guard_zone
  - Game::heal
  - Game::huddle_crystal
  - Game::lay
  - Game::line_of_fire
  - Game::mark_hot
  - Game::pinch_turn
  - Game::rank_squad
  - Game::rim_spots
  - Game::snap_front
  - Game::squeeze_turn
  - Game::steer_face_turn
  - Game::steer_point
  - Game::steer_slide
  - Game::volley_range
  - GunHeat
  - MAP_NEAR
  - Rules::column_pace
  - Rules::fireway
  - Rules::funnel
  - Rules::guard
  - Rules::max_squad
  - Rules::squads
  - Rules::squeeze
  - Rules::steer
  - Rules::steer_face
  - SPREADS
  - squad::UNITS_MAX
---

# Squad mode

## Now

You steer one squad of soldiers with WASD; it volleys at the cursor while the
left button is held, and fires twice as often with a 1.4x strike while it is
the one you command. Let go of the button and it fires by its fire mode (Firing on its own, below). The squads you do not command keep their last order and fire on
their own. Squads split, join, link, queue orders, take a formation and
drain or build with every member on the work; there is no larder. It is `mode=squads` (`Rules::squads`),
the start menu's *Control* option. It is the window's default (2026-11-15, #330; owner 07:57Z); missions and
headless `look=`/`bench` runs stay on the RTS round (`mode=rts` or Control: rts
brings it back), so the campaign keeps the old mode (owner 08:09Z). Detail: [report](../../Reports/squad-mode-2026-11-14/README.md).
Up to 400 soldiers since 2026-12-02 (`Rules::max_squad`; the owner's card
"Smooth 400 first, then raise": on the GTX 1070 at 4K a frame with 400
costs about 1 ms more than with 200, `handoff/performance.md`). Up to 200
from 2026-11-16 (40 before; owner 05:06Z picked "Flat 200, the realistic
max": "I want to test the max"); a
soldier costs the CPU about 0.01 ms a step on planet 1 and 0.03 ms on a 6x
planet, and the GPU next to nothing; on the 1070 at 200 soldiers a step's
frame p95 is 9.1 ms on planet 1 and 14.9 ms on planet 8
([report](../../Reports/soldier-cap-2026-11-16/README.md)); balance at 200
is still to come. A walking map serves any goal within `MAP_NEAR` 12 dish cells that has a straight walk from the map's goal, about a squad of 25's formation: at 4, 200 soldiers in 8 squads on a 6x planet overflowed the map cache and 47% of map lookups went unserved, at 12 19% ([report](../../Reports/map-sharing-2026-11-16/README.md)).

## How it plays

- **The energy shield** (2026-12-03, `larder_world/shields.rs`; the
  owner's rulings that evening). Bought in the shop's Squad tab (Upgrades since 2026-12-16)
  (Energy shield, 150 a level, four levels), Space raises a bubble round
  the commanded squad (and its link); Shift+Space tries its four looks
  (Film the default, his pick 12-04; Lattice, Arc fence, Motes: [page](https://claude.ai/artifact/LPrxx3FgrJXHTxnoXvZqxd),
  `Reports/shield-looks-2026-12-03/`). The bubble is a field, not a ring:
  a soft bump `(1 - d²/R²)²` round each soldier, the bubble where they sum
  over 0.3, holes filled, cut at rock, shaped again every step. `R` grows
  with the squad's spread up to `ShieldRules::wide` 5.4 (over twice Wide),
  so every pickable spread is one bubble; past it the bubble pinches into
  one a soldier. The GPU engine holds the rule (no CPU twin): a walker may
  not step or fly into a bubble from outside; each blocked step is a press
  on its charge (6,000 at level 1, x1.6 a level) and lights the skin there;
  a walker in its outer 2.5 cells is set down just past its skin whatever
  the crowd there (12-04, the owner: slime may not cross its border once it
  is up; before, the band only turned walkers out and a crowd kept them in,
  so a moving bubble ran over slime: [count and clips](../../Reports/shield-push-2026-12-04/README.md)),
  so a rising or moving bubble plows.
  **A battery** since 2026-12-11 (the owner: "not relate to damage at
  all ... a battery that recharges so I can turn it on and off";
  `ShieldRules::battery`): Space turns it on and off; on, it drains a
  second a second (`cap` 8 s at level 1, +3 a level), off it refills from
  where it stopped (`refill` 30 s from empty, -4 a level); it needs `least`
  10% to go on and drops by itself only when empty; run dry, it waits to
  be full before it goes on again (`dry_lock`, the owner 2026-12-15:
  "if you keep the shield on until it fully runs out then you need to wait
  until it fully recharges"; a merge is locked when most of its soldiers
  were). Each squad has its own
  (`Shield::charge`, a share of full): a split leaves both halves on with
  the same share, a merge or a soldier joining takes the mean weighted by
  soldiers (`shield_split`, `shield_merge`), so splitting and merging make
  and lose no cover. A link's Space turns every bubble the commanded one's
  way. The HUD bar is the charge, on or off ([clips](../../Reports/shield-battery-2026-12-11/README.md)). Before it (the Experiments row
  `old_shield` until 12-28, deleted on his 12-11 and 12-15 rulings): up 6 s (+2 a level) or till the slime's presses spent it
  (it burst, and cooled half again longer), then 30 s to recharge (-4 a
  level); in the filmed planet 2 fight the slime pressed up to 84 times a
  step and spent 4,000 in 6 s. Cost: the
  CPU shapes it in 0.15 ms a step for 3-5 soldiers in the cloud (0.03 ms on
  the 1070's PC, #1160's re-time); the GPU reads one word a walker a step
  only while one is up, and the view draws it only while one is up or
  fading. Bots and films: `set=shield_lv=N`,
  `set=shield_auto=N` (raise when N walkers touch the squad),
  `set=shield_at=T`, `set=shield_look=N`; `SHIELD_LOG=1` logs each step.
  **Its cards** (2026-12-04, the owner's "pulse on break, push on raise"),
  two Squad items that need the shield (listed once it is owned), three levels each, each a real
  throw (`Burst::fling`, as a mortar's or a burrower's): **Shield pulse**
  (150): when Space turns the bubble off with slime pressing on it, paying
  1.5 s of charge (`pulse_cost`; with the old shield, when it broke, spent
  or by Space), the slime inside and pressing on it dies, a dish cell past the skin a level,
  and the slime past that is thrown out 3 cells a level (planet 2's film:
  128 killed, 277 thrown at level 2). **Repulse** (120): raising it throws
  the slime inside and round it out 3 cells a level past the skin, killing
  none (476 thrown in the film, and the slime it threw pressed on the
  bubble no more), paying 1 s of charge (`push_cost`). Either fires only
  if the battery can pay. **Rock blocks both** (the owner's card,
  2026-12-12 08:41Z, "Rock blocks, throws go down tunnel"): they kill and
  throw only the slime with a clear line through open ground from the
  squad's middle or one of its soldiers (`Burst::sight`), so a Pulse in a
  cave no longer reaches through the rock into the next tunnel; what only
  a soldier round a bend sees is thrown straight away from that soldier.
  And thrown slime that meets rock turns along it by the least open turn
  (half a radian, one, a right angle) and flies on, so a throw in a tunnel
  goes on down the tunnel (`Engine::fling_slide`, every throw in the game,
  a bomb's and a shove's too; it used to stop there and take a random
  heading, often back toward the squad). GPU rules alone; test
  `rock_blocks_a_shields_throw_and_the_thrown_slide_along_it` (far side
  untouched, 327 of 327 walkers, against 0 left without; thrown at rock,
  landing 17.8 dish cells out with the slide, 9.0 without). Keys `set=shield_pulse=N`, `set=shield_push=N`. The run
  bot buys the shield after its other five upgrades and raises it when 3
  walkers touch its squad and the battery holds 30% (`auto_least`), and
  turns it off after 2 s with none touching (`calm`; the strategy bot's
  `shield` dial, on at 3).
  Clips: [the shield's cards](../../Reports/shield-cards-2026-12-04/README.md).

- **Firing on its own** (2026-11-18). Not volleying, the commanded squad
  fires by its fire mode like every squad: *defend*, the default, shoots the
  thickest slime within 7.5 cells of each soldier, so among loose walkers the
  soldiers spread their fire; *free* shoots the thickest in the gun's reach,
  but slime within 12 cells first (`Rules::near_first`, 2026-11-22), and so
  do a guarding squad and one clearing a crystal: reading the whole 24-cell
  reach, a free squad at zoom 12 fired off the screen at a thicker clump
  past the walkers beside it. A mini-boss is shot first only within those
  12 cells while slime is that near; further off it takes the fire when
  nothing is near (`Game::boss_aim_within`, 11-22).
  Before, it was held to defend whatever its mode, and defend read the whole
  reach, so a clump 20 cells off hid the walkers on the squad
  (`Game::stance_of`, `Game::sight`;
  [report](../../Reports/auto-fire-2026-11-18/README.md),
  [page](https://claude.ai/artifact/EdTkz7B7MwwHV7FbRtgGE3)). A held volley
  still puts every bullet on the cursor: spreading it over the slime round
  the cursor won at a body's edge but lost among loose walkers, so it was not
  kept ([dead ends](../../Reports/dead-ends.md)).
- **Aimed fire has the edge, and heats up** (owner's card, 2026-12-03
  22:09Z, "Edge on trigger + focus heat"). The controlled squad's 2x rate
  and 1.4x strike (`LeadRules`) are for held fire; on auto it keeps a
  quarter of that edge (`LeadRules::auto`). A held volley heats to full in
  5 s (`Game::focus_turn`; until 2026-12-04 only within 8 dish cells of
  one spot, `LeadRules::focus_r`, now 0: anywhere, since the owner found
  the bar did not "go up consistently while shooting"): its shots
  bore through up to 2 more slime (`Game::focus_pierce`) and strike up to
  half as wide again (30% since 2026-12-05); at full heat the guns jam for 3 s and fire nothing,
  auto-fire included (`Game::jammed`). Before, the edge applied on auto
  too, so aiming bought nothing; in his 12-03 logs he aimed 16 s of about
  1,100 ([report](../../Reports/manual-aim-2026-12-03/README.md)). The bots
  let go at 80% heat (`Game::cool`).
- **A bigger gain for aiming, shown on the gun** (owner, 2026-12-04 05:47Z:
  "there needs to be a bigger increase in power, range, it needs to
  look/feel better when I manually aim, the overheat indicator text is
  horrible"). Held fire is x3 the rate (`LeadRules::rate`; x2.5 in #1165,
  raised when auto-fire got most of its edge back: auto keeps 0.6 of it,
  `LeadRules::auto`, x2.2 the rate and x1.24 the strike, owner 06:43Z:
  "A but maybe a little weaker than before"; since 08:05Z every squad on
  auto has that edge, not only the commanded one: "Un-selected squads
  should have the same firepower as selected auto aim. That is just the
  baseline now", `Game::edge`), its volley
  flies x1.5 the gun's reach (`LeadRules::range`, `Game::volley_range`;
  stand-off and auto-fire keep the gun's), and it bores through one slime
  even cold (`LeadRules::pierce`), so the heat's steps run +1 to +3. The heat
  is a strip along the foot of the HUD's gun panel (`ui::GunHeat`), notched
  at each pierce step, its words in the gun's state line ("Aimed, pierce
  +2", "Jammed 1.6 s"); the squad's plate no longer reads "hot N%". Aimed
  bullets are thicker and longer and run gold to orange to a white-hot core
  in red with the heat, barrels glow with it, and the flash, kick and hit
  light are bigger ([page](../../Reports/manual-aim-look-2026-12-04/README.md)).
- **A tad less heat** (owner, 2026-12-05 06:14Z: "The aimed fire is too
  strong. It should be brought down a tad"). The heat's extra strike
  (`LeadRules::focus_strike`) went from half as wide again to 30% wider.
  Held fire already strikes at the engines' cap, so that strike came back
  as rate: x2.25 at full heat before, x1.69 now. Held fire is about 2.3
  times auto-fire over a 5 s climb (was 2.75), 2.9 at full (was 3.9);
  auto-fire, range, pierce and the jam are unchanged.
- **Formations matter in a fight** (the owner's card, 2026-12-10 21:55Z,
  "Yes, after the first two counters"; built 12-15, `FormRules`). *Line of
  fire*: a soldier does not shoot through a friend standing within 0.7
  cells of the shot's line, past 3 cells from it (the rank in front
  kneels); it re-aims at the nearest slime a squad mate sees that it can
  hit past every friend, no farther than the shot it gave up
  (`Game::line_of_fire`); with no way past it fires over them
  (`FormRules::lob` 1; the 12-15 rule waited). *Shoulder to shoulder*:
  each soldier within 3.5 cells past four cuts the slime's bite on a
  neighbour by 10%, to 40% at least, and each short of four adds 10%, to
  130% (`Game::guard_share`; the pivot is the bite retuned, after the
  run bot won steps 1-3 9 of 9 to main's 6 with cuts only). In the 12-03 gun range
  prototype a tight line facing slime from one side kept 7.2 of 12 to the
  tight blob's 2.8, and a tight ring kept the most when surrounded
  ([report](../../Reports/formations-in-a-fight-2026-12-03/README.md)).
  Squad mode only. Line of fire went off on 12-22 (its wait cost the run
  bot in 64 paired games) and came back on 12-25 without the wait: on
  the bot's sweep cells it won step 2 Fair seed 1 and 3 and 4 Fair seed
  1, which the game without it loses. The Experiments row Formation
  fight (`formation_fight`) brings back the wait (hold fire), or turns
  off line of fire, or both rules.
  A straight front rank dragged to within 1.5 gaps of rock or a wall
  snaps its end to it (`Game::snap_front`, 12-16), so a line closes a gap
  wall to wall (the review's recommendation 4).
- **Shots spread in time** (2026-11-28, the owner: "All soldier in a squad
  shouldn't fire exactly in sync"). Each soldier fires on its own clock, a
  held volley too: every wait is the gun's gap give or take a quarter
  (`Rules::shot_spread`, 0.25; 0 is the old lockstep), evenly round the gap
  so the shots a second stay the gun's, and a soldier idle a whole gap waits
  up to a quarter gap before its first shot, so an opening volley ripples
  down the line (`Game::shot_wait`, `Game::shot_done`).
- **Attack-move stands only for a fight** (owner, 2026-11-19 16:55Z: one
  walker stopped the whole squad). A squad on attack-move stands to fight
  when the walkers in its members' reach reach `Rules::fight_hold` (1) a
  living member, at least `FIGHT_LEAST` (3), or a mini-boss is in reach, and
  stands till under half that (`Game::fight_turn`, `Squad::holding`);
  fewer, and it walks on, shooting as it goes. `set=fight_hold=0` is the old
  way, where any soldier with a walker in reach stood still.
- **Commanding.** The bottom bar's middle panel has a tile per squad (hotkey,
  soldiers, health, state); with more than fit, every tile shrinks to its
  key, count and health rather than some hiding behind "+N" (11-19). Click a
  tile or press its number to take command; ` (Shift + ` back) and Ctrl +
  wheel go round them. **Esc** or *Let go* commands none: every squad shows
  AUTO, WASD pans, and a click on a squad or its number takes it back
  ([free camera](../../Reports/free-camera-2026-11-15/README.md); the number
  did nothing here until 2026-11-21). The cursor is the crosshair while a
  squad is commanded and the pick arrow while Ctrl is held, since a Ctrl
  click or drag then picks squads instead of firing (`cursor.rs`). On a card
  page (Build, Tools, Formation) Esc first goes back to the main card
  (2026-11-21). **Space** brings the camera back to the squad; while it
  already follows, Space looks at the newest alert that has a place (a raid,
  landing ore) and Space again comes back (2026-11-21; Space is the alerts'
  key outside the squad mode). Only a Shift + drag splits soldiers off: a
  Shift + click no longer pulls the one soldier under it into a squad.
- **Loadouts** (owner, 2026-11-19 19:22Z; `run::Loadout`, `Run::loadouts`).
  A loadout is a gun, or none, plus its cards; each squad (`Squad::loadout`)
  and each turret (`Building::loadout`, `Building::deck`, `Cmd::TurretLoad`)
  fires one, and a change to it changes all of them. A gun or a card is in
  one loadout at a time. Squads land on the first; new turrets fire
  `Run::turret_loadout`'s cards (the turrets' deck). A loadout with no gun
  fits the turrets' rack. On a planet H opens the panel, paused, with
  nothing for sale; changes apply at once, with no reload.
- **Split, join, link.** A click on the squad panel's Split splits off
  the front half. Held, a slim slider opens over it, the half under the
  cursor: moving the mouse moves the split a soldier a step ("14 in Squad
  1 · 2 in Squad 2"), the front ones that go are ringed, and letting go
  splits; Esc or a right click calls it off. With Shift held as it comes
  up the most wounded go instead ("2 most hurt in Squad 2"; a click with
  Shift, the wounded half; `Cmd::SplitHurt`, owner 20:49Z) (owner
  2026-11-30, 17:45Z to 20:12Z: "You hold and move your mouse and release at the split";
  [mock-ups and stills](../../Reports/split-row-2026-11-30/README.md)). A tap of Y splits off the half nearer the cursor.
  Held, the wheel picks 1, 2, a
  quarter, the half or three quarters, the ones that will go are ringed
  with "2 of 10" by the cursor, and letting go splits them off (owner
  2026-11-28 03:42Z: "sometimes I want to just split off 1 or 2 or a 1/4
  of the squad"; `Cmd::SplitOff`). Both halves go on
  with the squad's order and Shift queue (owner 2026-11-22 08:34Z); J or the tile's + joins
  only a squad that touches yours. Linked squads (Ctrl + number, only while
  touching) are commanded as one and keep their own guns and settings.
- **Picking squads with a drag** (owner 2026-11-21 06:53Z: "add click and
  drag to select multiple squads"). With no squad commanded a plain left drag,
  with one Ctrl + drag, boxes squads: every squad in the box is commanded as
  one, as a link is (moves, queues, volleys, facing, heal, formation, fire
  mode, Hold fire), led by the one you commanded if it was in the box
  (`Cmd::Band`, `Squad::band`). Sent together, picked or linked squads
  stand side by side round the click (2026-11-29, `Game::link_offsets`):
  each as wide as its own formation, four gaps (`LAY_GAP`) between, across
  the way they are sent or a drag's facing, in the order they stood across
  it, a drag's spread for all (`Cmd::GroupOrder`); they walk at the slowest
  one's wade, a squad with less way left slower (down to `GROUP_LEAST`), so
  they arrive together. Before, each kept where it stood from the middle,
  capped at 6 cells a squad, and two blobs of 24 landed on top of each other.
  It is a selection, not a link: a click on one squad (Ctrl + click with one
  commanded), its number, its tile or Esc ends it. A plain drag with a squad
  commanded still fires, and Shift + drag still splits. The fire button and
  Hold fire now reach linked squads too (they changed only yours before).
- **Orders.** Right click sends, Ctrl + right click drains or guards a crystal,
  Shift queues up to six. A tap of WASD is the stop (the card has no Stop)
  and drops the queue (2026-11-21; before, the squad walked off to its next
  queued order once let go). A bought soldier and a squad combined into
  yours take your squad's fire mode.
- **Formations** (the card's Formation button, T, opens its page; owner
  2026-11-21 05:04Z, cut down by his review of 2026-11-23 03:33Z, the
  shapes list back on 2026-11-28): four shapes, blob (default), ring (a
  circle with its middle empty), line (ranks of at most `LINE_MOST` 16
  across the way it faces) and column (two abreast along it), Z X C V on
  the page, each tile drawn as the squad will stand (`Formation`). A
  line keeps how many stand abreast (`Squad::frontage`, set when it is
  picked or sent) as soldiers die: rear ranks step up and the last rank
  runs short (review 2026-11-29; by count alone 17 stood 2 x 9 and 16 a
  single rank twice as wide). Line
  and column face the way the squad was last sent (`Squad::form_face`;
  a send more than 2 cells away turns them); a drag's facing waits till
  the squad arrives (`Squad::end_face`), so it walks facing its way. The spread is set apart from
  the shape: hold the right button on a move and a ghost of the squad's
  places shows at the target after 0.2 s; drag out to spread it, in to
  close it up, smoothly from 1.0 times the tight room with no cap
  (`Cmd::Spread`, `Squad::spread_x`, `Game::ghost_places`; capped at 3.0
  till his 21:59Z "I would say no max at all"), and round the point to
  turn it: it faces the way from the point to the cursor, with a dashed
  line to show it (`Cmd::FormFace`; owner 21:57Z: "As you move the mouse
  around the click spot the formation rotates"). The squad goes when the
  button comes up, with that spread and facing (21:57Z: "The soldiers
  don't move to the new spot until you let of of the mouse"; till then
  the order went on the way down and the squad walked off mid-drag).
  While held, each squad in the ghost already draws its route chevrons
  to its spot (owner 2026-11-29 06:11Z), down a walking map the window
  builds for the point (`RoutePreview`, `Game::route_on`; the game is
  asked for none). That map is kept once the move goes and built on
  each frame, paused too, so the route shows at once, and the whole walk
  is drawn from it (`SquadInput::sent`; owner 2026-12-11 23:13Z: the
  line was straight till the squad began to walk). It is dropped once no
  squad is walking to near that point, and draws only the walk under way,
  never a drain, build or queued leg (owner 2026-12-12 04:54Z: "crazy path
  when draining"); its points sit at fixed distances from the goal, so the
  line holds still as the squad walks (04:55Z: "shifts around"). The first 3 held moves on a PC say "Drag to
  spread, move around to turn" (settings `ghost_hints`, off with Hints). `[` and `]`
  still step the five named spreads, tight (default), close, open, loose
  and wide, 1.0 to 2.4 (`SPREADS`, `Squad::spread`). A squad standing
  still forms up where it stands on a pick. The blob stands in even
  hexagonal rows, shoulder to shoulder at the tightest, its outer row
  filled evenly round and a loss moving nobody else (`hex_place`; owner
  2026-11-29 05:02Z "more orderly", 05:04Z "as tight as possible"; the
  sunflower spiral before took about twice the width). A ring sent onto a
  crystal, a pump or another building (not a wall) stands round the whole
  of it, a gap clear of its rim, its places matched by the way round and
  pulled in where rock is (`Squad::round`, `Game::ring_round`,
  `ring_place`; owner 05:02Z: "if you set the circle formation around a
  pump, they cannot pathfind their way there", 06:12Z: rings round
  buildings too). A squad at rest stands each place it can't hold (rock,
  a crystal, past a wall, no straight walk from the middle) on the open
  spot of the blob's rows nearest it, and the ghost draws exactly those
  spots, on a crystal where the squad stops (`Game::rest_pick`,
  `Game::ghost_stands`; owner 20:17Z: "so you actual see where each
  solider will end up"; till then such a soldier crowded into the middle
  and the ghost drew its place faint). A
  Shift-queued move holds and drags like any move: its spread and facing
  start with its leg (`Cmd::QueueForm`, replay `qform`,
  `Squad::queue_form`; 06:12Z). The funnel files any shape
  through a door, and a wide blob or ring still funnels (24 soldiers
  through the long 6-cell door and the 8-cell bridge 2 to 6 s after the
  tight blob, `a_wide_squad_funnels_through_a_door_and_a_bridge`).
  A line is set by dragging its front rank (owner's card 2026-11-29 21:12Z,
  "Drag the front rank"): hold the right button where the front starts and
  drag to where it ends; the length sets how many stand abreast
  (`Game::front_per`, a soldier at each end), the ranks fill in behind
  facing away from the squad (`Game::front_anchor`), and the wheel spaces
  them while held (21:39Z: "Mouse wheel makes sense"; `App::move_wheel`,
  15% a notch, up to 6x). It goes as `Cmd::Frontage` (replay `frontage`)
  with the order and facing. The page
  has no column tile: a short drag is the column (`Formation::Column`
  stays for old replays). Film step `frontX1:Y1>X2:Y2[*SPREAD]`.
  After the review the owner asked for (2026-11-30 02:29Z; card 03:18Z,
  "Everything"): the front faces to the right of the drag's direction, so
  a drag left to right faces up and the way is never a guess, with ticks
  on the ghost's front rank; the wheel keeps the count abreast and
  stretches the rank (`MoveDrag::lock`) and never zooms while the button
  is held; a drag longer than the squad stands abreast spaces it out to
  fill the drag; lines commanded together share one front, each its share
  by size with an empty file between (`Front::parts`, `Cmd::PartOrder`,
  replay `porder`). The dragged frontage stays through later sends and
  recruits until a new formation pick, and a Shift-queued drag keeps it
  (`Cmd::QueueFront`, replay `qfront`). A selected group much longer than
  it is wide has a slim outline along it, not a circle
  (`controls::outline_groups`). Owner 2026-11-30 17:01Z-17:03Z: after a
  wheel, lengthening or shortening the drag by a file's gap sets the count
  abreast from the length again, at the rolled spacing (`MoveDrag::lock_len`);
  a blob turns with a drag's facing (`Formation::turns`,
  `Squad::blob_face`), kept through plain sends. Owner's card 17:46Z,
  "Form up over the last stretch": a squad sent with a drag's facing takes
  it once its point is half its formation's width away (12 to 30 cells,
  `FORM_NEAR`, `FORM_FAR`) and nine in ten of its places there are open
  ground; it leaves a column or a squeeze and walks the rest in its full
  shape (`Squad::deploy`), instead of turning once it stood.
  Formation review (owner 2026-12-03 22:05Z, "I would like to test out
  all three of your options to compare"): which way a line or a blob
  faces while WASD steers it is the Experiments row Steered formation
  faces (`Rules::steer_face`): *aim* (default) turns it to the cursor
  (the window sends `Cmd::Face` once the cursor has moved about 5 degrees
  round the squad, and a line wheels at most 240 degrees a second,
  `Game::steer_face_turn`), *walk* faces the way it is steered and takes
  its old facing back on letting go, *fixed* keeps the facing it had
  (the old way). Before, a steered line kept the facing of its last send
  however it was steered. Owner's card 22:06Z, "Add keys, keep the drag":
  a tap of C goes blob, line, ring (Shift + C back; arc after line from
  12-12), and C held with the
  wheel spreads the squad out or closes it in, 15% a notch from tight to
  5x (`squadmode::SHAPE`, `App::shape_wheel`; film steps `keyc`,
  `cwheelN`, `aim@DEG`). On the Formation page C is still Line.
  Steered slantwise into rock with nothing open on the line, a squad
  slides along the rock down the open way turned least from the key
  (`Game::steer_slide`, 15 to 75 degrees); square into a flat wall it
  stands. Before (to 2026-12-11) it aimed inside the rock and waited on
  walking maps, at about a third of its pace
  ([review](../../Reports/pathfinding-playtest-2026-12-11/README.md)).
  What a shape does in a fight (owner 23:23Z, "Start planning/exploring
  those changes"): today nothing but the touch bite cares about shape, so
  the tight blob wins every gun range fight. Line of fire plus shoulder
  to shoulder, tried by key on a prototype kept off main, make the tight
  line best from one side and the tight ring best surrounded; facing arc
  and splash only hurt as built
  ([report](../../Reports/formations-in-a-fight-2026-12-03/README.md)).
  **The arc** (owner 2026-12-12 05:43Z: "we need to develop an arc
  formation. Need to think deep about how to control"; his card "Draw
  it", 06:12Z): ranks bent round a point, its focus (`Formation::Arc`).
  Bent toward the slime it is a cup, every gun on its front rank as far
  from the focus as the next; bent away a guard, a slice of a ring. A
  line's or an arc's front-rank drag that bows by 8% of its length or a
  gap (`BOW_SHARE`, `BOW_LEAST`) bends it on the circle through the drag's
  ends and its bow (`bow_bend`, `MoveDrag::stroke`): bowed away from the
  way it faces a cup, toward it a guard, drawn straight a line again
  (`Cmd::Bend`, `Squad::arc_bend`, Shift-queued `Cmd::QueueBend`; replay
  `bend`, `qbend`); linked squads share the curve, each facing the focus
  from its stretch. Picked (C goes blob, line, arc, ring; V on the page)
  it is a cup round a point `ARC_REACH` 0.8 of its gun's reach ahead, in
  at most `ARC_RANKS` 3 ranks wrapping at most three quarters round, the
  bend growing past that (`Game::lay`, `arc_lay`: 40 on 7.6 gaps, 200 on
  about 14). Every second rank holds one fewer, in the gaps; a guard's
  inner ranks hold what fits its front's angle. Places in rock go to the
  arc's own curves run on past its horns. Split (Y) takes a horn, and
  idle halves face the old focus (`Game::arc_focus`). Film step
  `frontX1:Y1>XB:YB>X2:Y2` bows through the middle point
  ([report](../../Reports/arc-formation-2026-12-12/README.md)).
- **No lookouts** (owner 2026-11-21 05:04Z: "remove the feature that some
  soldiers guard while harvesting"). From 2026-11-14 to 11-21 a squad
  draining or building with slime near posted a share of itself as lookouts
  at the work's edge, and its workers fired at half rate; now every member
  works and fires at full rate (`cover.rs`; the old measure is in the
  [report](../../Reports/guards-2026-11-15/README.md)).
- **Guard** (owner 2026-11-15 19:51Z, in Burn a line's place, which is gone):
  F, then click a spot, a building or a crystal. The squad walks there as one
  and shoots slime in the zone on top of its own defence: `Rules::guard_r` (8
  cells) round a spot, `GUARD_RIM` (3) past a crystal's rim or a building's
  footprint (`Game::guard_zone`, `Squad::guard`, `Order::Guard`); a ring shows
  the zone. Steering or another order ends it. Defend stays the default fire
  mode ([report](../../Reports/command-card-2026-11-15/README.md)).
- **The command card** is Card 2 (owner 19:38Z) as changed 2026-11-21, 6 x 2
  with the gun strip narrower (06:21Z): Attack-move, Guard, Drain, the fire button (X: defend or free fire), Hold
  fire (Z, a toggle; a held soldier fires the button's mode once let go,
  `App::unheld` in the window), Heal; Buy, Pump, Wall, Build, Tools, Formation. (The RTS
  round keeps one fire button that cycles hold, defend and free.) The Build page (option 1, 19:53Z):
  turret, pump, wall, lure, siren, then the lures' switch and Back. **A wall
  drag** (owner 2026-11-30) goes no more than a wall width into the first
  rock, deep water or standing wall however far the cursor goes, and is
  never made longer than dragged (the reach on to nearby rock was cut at
  his play, 19:56Z) (`Game::wall_snap`, `larder_world/wall_snap.rs`); deep water stops it
  too (`STOP_AT_WATER`, his card 18:37Z), though the slime crawls through. With no
  squad commanded a click on a building selects it, and with one commanded
  Ctrl + click does (owner's card 2026-11-28 16:13Z; Esc or a plain click
  gives the card back to the squad, which stays commanded): its health,
  level and state, a bought design's name, rolls and cards, and its card
  (call off, demolish for half its price back, upgrade a pump, switch a
  lure, Repair, and on a design Refit and Edit loadout). **Repair**: the
  card's Repair (R) sets a hurt building mending itself, no soldier
  needed, in `BuildRules::repair` (20 s) from nothing to whole (a wall by
  its length, as it rises), paying the share of its price its lost health
  is as it goes (a wall: the food a health point cost to build, its placed
  health at any Harden level, the owner's card 2026-11-28 17:56Z); it starts with any food in the bank and pauses
  when it is empty, a wall's rubble built back at the health the bank pays
  for (2026-11-29 05:58Z); pressed
  again it stops (owner 2026-11-28 22:10Z: repair was "WAY too fast" with
  every nearby soldier adding a builder's pace, and a right click meant to
  walk a squad to a pump or wall set it repairing; a right click now only
  walks); slime on it, or within `REPAIR_NEAR` (2) dish cells of it
  (`Game::slime_near`, `REPAIR_SLIME` 3 walkers), stops the work, rubble
  included (owner 2026-11-30 17:24Z: a wall worn through was no longer
  "attacked", so it mended under the slime); nothing is mended within `REPAIR_CALM` (3 s)
  of the slime last hurting it (17:35Z: no repair while it is being
  attacked; a wall counts as hurt when its wear rose between two reads),
  and its card says so. **The button can be pressed with slime at it**
  (owner 2026-12-04 16:32Z: "I have to keep going back over and over to
  hope that slime isn't close enough and I can click the button"; 17:31Z
  "a repair button"): the order waits and starts by itself once the slime
  has gone, and ends when whole; the Experiments row `repair_near`
  (`BuildRules::repair_near`, `Game::repair_held`) lets it mend with slime
  on it. **Repair mode** (owner 2026-12-05): the top bar's wrench, or I,
  as Command & Conquer's repair button: the cursor turns to a wrench, every
  building shows its bar, a click on a hurt building repairs it and again
  stops it, a right click or Esc ends the mode. A repair shows: mint (the
  heal's colour) ring closing in, or a band along a wall, and a wrench over
  it; amber and still while it waits
  ([stills](../../Reports/repair-mode-2026-12-05/README.md)). **Harden** (U) buys the level at once, and the
  wall's cells gain its health over the wall's raise time
  (`Game::harden_secs`), waiting while slime is by it (owner 2026-11-30
  17:26Z); each level is its own material and stands taller, up to
  `WALL_LEVELS` 5 (his card 18:50Z, "Add level 5"; 18:24Z-19:09Z: plain
  rock, fieldstone, red brick, reinforced concrete, blue-lit hex lattice; `view.wgsl` `wall_face`, from `draw::wall_hard` in the ground's
  byte 2), crossfading as it hardens
  ([page](../../Reports/hardened-wall-look-2026-11-30/index.html); its first cut drew map rock as open ground until 20:45Z, [fix](../../Reports/stone-looks-like-ground-2026-11-30/README.md)). Doors (22:04Z) are drawn as their own square rectangles over the wall (`draw::doors`, `view.wgsl` `door_over`): a shutter in a frame of the wall's stone on levels 1-4, a paved gap with a lit beam between square piers on level 5, yellow and black hazard stripes on the ground either side. Walls and doors too (17:07Z): their cells'
  wear is read from the world on a click and once a second while selected,
  mended most-worn first, and their rubble built again once the rest is
  whole. **Refit** points one building at another
  quick-build design of its body; **Edit loadout** opens the loadout panel
  on its design's loadout. Building health bars span the building on
  screen, and **Alt** shows every building's bar and number
  ([stills](../../Reports/building-select-2026-11-28/README.md)).
- **The device slot** (owner 2026-11-21 06:55Z: "One device slot per squad,
  on a cooldown", his 11-16 gun-system ruling, step E's first part). The
  Tools page (E) throws from the squad you command: a soldier of it within
  `reach` (24 cells) sets the tool off, free, with nothing held, and the
  squad's one slot then waits that device's own cooldown before any device
  goes again (`Cmd::Device`, `Game::device`, `KitRules::cooldown`: blast
  20 s, mine 25, det cord 30, sleep gas 35, germ 40, provoke and still 30;
  first guesses; the shop's cheaper-tools upgrade shortens them). Squads
  commanded together each have their own slot, the commanded one first.
  The wait shows on every tool and on the Tools button; with no tool owned
  yet (a run's planet 1) the Tools button stays and opens the page of
  locks (#660 hid it; the owner read that as Tools lost, 2026-11-22). Before, the squad mode
  kept the RTS round's carry rule: a soldier took a tool only within 6 cells
  of the undrawn landing spot, so each threw one a planet and a bought one
  none. Devices are commands, so they replay. **Devices carry cards**
  (step E2, 2026-11-24): the shop's "Devices use this" gives the devices a
  default loadout (`Run::device_loadout`), and every device then casts its
  body's cards where it goes off (`Kit::carry`, `Rounds::cast_device_at`),
  det cord at both ends and every `KitRules::cord_cards` (8) cells. They
  harm the squad as a hit there would, and a fire they light brings its
  own brush (`RoundRules::device_brush`), so the trodden ground round a
  held squad does not spare it from its own Torch (Direction, 11-24).
  **Bodies** (step E3, Direction 11-24 07:01Z, option A; the owner's 11-19
  loadout ruling, one loadout per gun or body with a default): the Tools
  unlocks (Blasts, Mines, Det cord, Sleep gas) are gone, sold instead as
  four bodies (`bodies.rs`): Grenade (blast), Mine, Line (det cord) and
  Canister (sleep gas, then its cards every second for
  `KitRules::canister_secs`, 4). Each rolls its reach (16 to 32 cells), its
  cooldown as a share of its tool's (0.7 to 1.4), and a card rack of 1 to 3
  slots and a budget of 2 to 6, priced 120 to 260 by its rolls; planet 1's
  shop sells a plain Grenade (reach 24, the tool's cooldown, 2 slots and
  budget 4, the old unlock's 150), and from planet 2 two rolled bodies of
  two kinds sit beside the guns (`Run::body_offers`, `BODY_OFFER`). A run
  owns one body of each kind; a bought one replaces it. A loadout (not the
  first) can hold a body in place of a gun, and its cards go on that body
  alone, fitted to the body's rack (`Run::body_cards`, loaded as
  `DEVICE_DECKS` + the tool); a body no loadout holds carries the default
  loadout's. A saved run that owned an unlock loads with its plain body.
  Prices and rolls are first guesses, Direction's to retune. **Autocast**
  (step E4): each owned body has a free switch in the shop's Tools tab
  (`Body::auto`, off as bought, in the field panel too; `Cmd::Auto`). With
  it on, once a game second a squad whose slot is ready sets that body off
  at the thickest slime within its reach that is at least
  `KitRules::auto_gap` (12) cells from every soldier of the squad, when a
  mine's trigger crowd stands within a blast's radius there
  (`autocast.rs`; Grenade, Canister, Mine, then Line, laid across the way
  in). The device button says "auto" beside its cooldown.
- **Healing is an order** (#330): tell a squad to heal (Heal on the card, key L; the
  whole link). It stops, each member heals after 1 s still, paying food from the
  bank, and stops when all are whole or on any other order
  (`Game::heal`, `Cmd::Heal`). Nothing heals on its own.
  Fast (a full heal in 10 s at 100 health) by any crystal the squad holds
  (charge left, a soldier at its rim, 8 walkers or fewer on it; no pump
  needed), within 10 cells of its rim; a minute anywhere else. **Huddle
  and hold** (owner's card 2026-12-03 22:56Z): with such a crystal's rim
  within 30 cells of the squad's middle, Heal sends each member to its own
  place packed round the rim at the tightest gap, so a big squad all
  stands in reach (`Game::huddle_crystal`, `HealRules::huddle`); and while
  it heals, free fire only defends (`HealRules::hold`), so only soldiers
  the slime reaches fire and pause ([report](../../Reports/heal-huddle-2026-12-03/README.md)).
  Healing shows (12-05, his pick of five directions): a held crystal
  someone heals by beats once a game second (`HEAL_BEAT`), a ripple of
  light running out over the ground through the squad (`Light::ring`), each
  healing soldier in a pool of light as bright as its healing, swelling as
  the ripple passes; a soft swell sounds on each beat (`GrainKind::Mend`);
  every earlier look is gone ([heartbeat](../../Reports/heal-heartbeat-2026-12-05/README.md);
  before: [looks](../../Reports/heal-looks-2026-12-04/README.md),
  [directions](../../Reports/heal-directions-2026-12-04/README.md)).
- **How soldiers walk** (rework 2026-11-16, `Rules::steer`, on; owner
  05:17Z: "still clunky overall"). Each soldier has a velocity: in step
  with its squad's anchor, closing on its place, slowing into it; elbow
  room and queuing instead of shoving; places in rock kept as a distance
  from the anchor; one walking map per squad; any angle down a map; the
  window draws soldiers between game steps and turns figures smoothly.
  The anchor eases into its goal and waits softly. Numbers, films and what
  is still open (big squads in caves; places fitted to the ground):
  [report](../../Reports/squad-movement-2026-11-16/README.md),
  [page](https://claude.ai/artifact/MWtDtnMANViS1NytZLwaNB). Jerk lower on
  23 of 24 planet runs, turning on 24 of 24; 200 sent on open ground
  4.9 -> 0.9 ms a step.
  Pathfinding review (2026-11-20): a squad steered past a rock's tip or
  along a slanting wall now walks round it (it stood for good: the point
  40 cells ahead fell in rock, `Game::steer_point`), an anchor beside a
  crystal takes its map, and members behind a crystal walk to the anchor.
  Steered squads reached 4.8 crystals a map against 1.9 (19 of 24 maps
  more, none fewer), back-and-forth walking 9.7% -> 4.9%
  ([report](../../Reports/pathfinding-2026-11-20/README.md)). Routing round
  slime was tried and not kept: the slime comes to the squad anyway.
  **Round fire on a move** (2026-11-21, `Rules::fireway`, on; Direction's
  call): a squad sent with a plain move walks round ground marked burning
  (a burn or light burst, or a soldier that felt heat, for 15 s) where
  there is a way round; a squad standing to fight in fire stays, the price
  of a fire deck. Health lost to fire on the way 413 -> 274 (24 of 24 maps
  lower), trips no slower on the probe's maps.
  **Own spots round a crystal** (2026-11-21, `Game::rim_spots`; Look's exit
  test 2 pass): soldiers draining, guarding or standing at a crystal each
  take their own spot round its rim, `SPOT` 3.5 dish cells apart (a drawn
  figure's width), the ring filled all the way round before a second ring
  starts. Before, each soldier stood at the rim on its own side, so the
  squad pressed into one arc. Planet 1, seed 1, greedy hand: nearest
  neighbour 2.1 -> 3.5 cells median, under 2.4 cells 92% -> 0%, harvest
  at 60 s 4,081 -> 4,199. A first try that put a second ring out before the
  first was full halved the harvest (the outer ring is out of reach).
  Since the follow-up (same day) only move, guard and drain orders take
  spots: on attack-move or attack at a crystal (the run bot's rush at the
  slime's home crystal) the squad spread round the whole rim, half of it
  through the slime, and CI's run bot took 16% longer over seeds 1 to 3
  (6 of 9 planets longer; losses 59 -> 31, harvest no worse). Every ring
  inside harvest reach (the shrinking disc to the whole radius) fills
  before any past it.
  A squad draining a crystal the slime is on (`SLIMED` 40 walkers within
  6 cells of its rim) takes only its own half of the rim (Direction's
  call: losses on CI's run bot had gone 56 -> 97 with the whole rim).
- **Narrow gaps.** Squads funnel into columns through bridges and doors
  narrower than their formation (`Rules::funnel`, on); with the new walk a
  column ends once its tail is near the anchor; since 2026-11-21 no
  column place lies past a wall from its trail (60 soldiers leaving a
  walled base by a 4-cell door stood inside for good; now out in 26 s)
  ([report](../../Reports/narrow-squads-2026-11-15/README.md),
  [rework](../../Reports/squad-movement-2026-11-16/README.md)).
  Since 2026-11-28 a spread squad first squeezes its spread to the
  ground's width and opens up again once the gap is behind its last
  soldier (`Rules::squeeze`, on; `Game::squeeze_turn`,
  `Game::clear_of_gap`), so only ground too narrow for its tightest blob
  makes a column, and a column keeps each soldier's place in the queue,
  matched again once a second instead of every step (owner 06:12Z: "on
  some when i tell them to move they get all disorganized"; his card
  07:08Z, "Keep its spread, squeeze in gaps"). Before, a wide squad
  measured the ground against its full spread and walked most of a
  planet as a column whose soldiers traded places every step; the
  counts are in the [report](../../Reports/formations-on-the-move-2026-11-28/README.md).
  Since 2026-12-12 a walking line or arc first stands fewer abreast,
  its horns folded back into ranks behind (`Squad::pinch`,
  `Game::pinch_turn`, at most down to about the square root of its count,
  `pinch_least`), keeping its bend and its gap, then squeezes its spread,
  and opens up again at `PINCH_OPEN` 4 abreast a second once the gap is
  behind it. Before, at the tightest spread the squeeze had nothing to
  close: a cup of 24 (38 cells across) or a line of 24 at 16 abreast
  sent through a door 20 cells wide filed into a column and was all
  through at step 259-280 (arc) or 221-231 (line); cut, it walked the door
  in its shape with no column and was through at 158 or 152-154
  (`a_walking_line_or_arc_folds_its_horns_back_through_a_door`).
  Since 2026-12-03 a column steered back the way it came (WASD, more
  than about 105 degrees round) turns about where it stands, its tail its
  new head (`Game::column_about`; owner 19:59Z: "it feels like the
  movement is fighting against my controls", 20:16Z: between the slime's
  home crystal and a wall with a wider formation). Before, the anchor
  walked back through its own column while the soldiers ahead of it
  walked the other way to stay behind it: 24 soldiers at spread 2.4 in
  an 8-cell gap went backwards and never walked the new way within 2 s;
  now they do in 0.3 s, as on open ground ([report](../../Reports/wasd-tight-2026-12-03/README.md); `probe_steer_crystal`,
  `probe_steer_tight`, `a_column_steered_back_turns_about`).
  Since 2026-12-12 a column's head walks at a soldier's full speed
  (`Rules::column_pace` 1; `squads::PACE`, 0.75, on open ground; owner
  06:12Z on the caves: "improve pathfinding smoothness, wasd smoothness,
  soldiers getting in the way of eachother"). Most cave passages are one
  or two soldiers wide, so a big squad files through and the file moved
  at the head's 3/4 pace: on his cave planet (`probe_cave`, 48 and 72
  soldiers, 63 paired legs sent and steered) 55 legs were quicker and 8
  slower (p < 0.0001), median time 0.92x, with fewer stalled steps; 24
  through a 60-cell tunnel 19.5 -> 17.2 s
  (`a_column_walks_a_long_tunnel_at_a_soldiers_pace`). Keeping the
  anchor half its formation's width off rock was tried and dropped
  ([report](../../Reports/pathfinding-playtest-2026-12-11/README.md),
  *Caves*).
- **Building** is shared with the RTS round: ghosts soldiers raise from reach 6,
  Shift queues, an unfinished one can be called off for the whole price
  ([report](../../Reports/build-flow-2026-11-14/README.md)). Since
  2026-11-20 Shift + a build, harvest, guard or attack-move goes on the
  squad's own queue (`Cmd::SquadQueue`), so move then Shift + build raises
  it once the squad gets there; before, Shift skipped the squad and the
  build was never raised (owner's report, 2026-11-20). Since 2026-11-24 a
  site no soldier can walk to (a pocket rock or walls close all round) is
  refused, "no way to walk there" (`Game::walled_off`): planet 7's run bot
  put a pump in one and its squad stood 110 s against the rock.

Income and crystals: [economy](economy.md). Guns: [guns](guns.md).

## Owner's word

- 2026-11-14 04:08Z: "the unit control should be squad based from the ground up. All soliders in a squad stick together at least as well as they can."
- 2026-11-14 04:49Z: "This should be built as a seperate mode for right now. Not erase the other game."
- 2026-11-15 07:57Z: "squad mode is default mode".
- 2026-11-15 08:09Z: "No campaign can stay the old mode".
- 2026-11-15 07:41Z: "Healing should be a specific action".
- 2026-11-15 19:38Z: "Card 2"; 19:51Z: "Remove burn line. Use options c for guard/defend. (b) Click a building to select it when no squad is selected."; 19:53Z: "Build option 1"; 21:37Z: "Demolishing a building giving half back is good. Canceling a partial build should give all of it back".
- 2026-11-15 18:00Z, on guards while working: "It doesn't seem to work well. Either improve it or remove it." (Improved: posts at the work's edge.)
- 2026-11-21 05:04Z: "remove the feature that some solider guard while harvesting. add a formations button to the hud with good formation options. hold fire should be a seperate button from defend vs free fire." (Built: lookouts removed, the Formation page, Hold fire its own toggle.)
- 2026-11-23 03:33Z: "Really only blob and spread out blob and maybe circle are useful and work well. I would like more control over the spread/tightness. Lets just have blob and circle base shapes (or a 3rd if you think you can create a good one). Then seperate control of the spread/tightness. Make sure all the tiles look polished/professional." (Built: blob and ring, five spread steps.)
- 2026-11-16 05:17Z, of squad movement and pathfinding: "It is still clunky overall" (start over rather than patch).
- 2026-11-18 17:01Z: "When I am surrounded by a bunch of individual walkers ... it isn't ideal to have all the soliders shooting at the same point anymore. So I typically stop manually shooting and let them shoot automatically, but the soliders seem to shoot much slower or not all of them are shooting" (fixed the same day: the commanded squad keeps its fire mode and defend reads what is near).
- 2026-11-15 02:58Z: a way to deselect, move with WASD and see each squad run on its own (built as Esc and AUTO).
- 2026-12-03 22:35Z, shields: "Let's go with one energy bubble for now ... You have to hit a button to activate it but not a HUD button ... It cost money in the store and you don't necessarily start with it"; 22:43Z: "nothing new can get in. We can use space as the key for now ... It has to look cool as hell".

## Open

- A call-in delay for bought soldiers.
- Formation fight rules: build line of fire and shoulder to shoulder on by default with the bite retuned? Card to the owner 2026-12-04 ([report](../../Reports/formations-in-a-fight-2026-12-03/README.md)).

## Sources

- [squad mode](../../Reports/squad-mode-2026-11-14/README.md), [auto-fire](../../Reports/auto-fire-2026-11-18/README.md), [squad movement rework](../../Reports/squad-movement-2026-11-16/README.md), [bug sweep](../../Reports/bug-sweep-2026-11-14.md), [free camera](../../Reports/free-camera-2026-11-15/README.md), [narrow squads](../../Reports/narrow-squads-2026-11-15/README.md), [build flow](../../Reports/build-flow-2026-11-14/README.md).
