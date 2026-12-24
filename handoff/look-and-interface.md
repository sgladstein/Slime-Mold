# Look and interface: state and brief

## Lane: Look, sound and frames (from 2026-12-10)

Standing lane from Scott's 12-10 roadmap (brief:
`/mnt/project-files/lane-briefs/2026-12-10/look-sound-frames.md`). Owns
`view.wgsl`, `marks.rs`, `sprites/`, `ui.rs`, `start.rs`, `start/`, the
window's `menu.rs`, `draw.rs` and `autodetail.rs`, `levelgen`, the
wildlife, `src/sound/`, `wiki/looks/`. Thread "Improve look, sound and
frame rate", branch per PR (`claude/look-*`). The sections below
this one are the older Look and interface lane's record.

**Done 12-10/11:** Auto World detail judges its room by the frame's work
(GPU laps, `gpu::laps`; #1279; the `frames` line has `gpu=`); a run
planet's end card and title count by step (#1280); the front's tell
(#1282, `front_at`/`front_mat` in prep: the muster's 0.80-0.90 core round
home as heat and gloss, blocks 7-9 as glow; `Reports/front-tell-2026-12-10/`).
A snarl and rasp as the front's holders gather, about 1 s before the
lunge (#1291, `hold_cue` in `sound/world.rs`; holders appear only that
late: planet 2, 0 at 2:56, 3,418 at 2:57, lunge 2:58).
Level seams: Slime fights lands `level_mix` 0.01 (a vote of each walker
with a neighbour's level; both lanes agreed).

**The store review, batch 1 (12-16, thread "Review the store in depth";
doc https://claude.ai/artifact/HntrPZUTiSMWTuh4QB6S6E).** Scott's goals for
the shop: clear ways to compare cards and guns without the store telling
players what to grab, a friendly try-on, one look across pages, and tiles
that don't move after a buy. Built: `start/shop.rs` `Shelved`/`Spot`/
`settle` + `StartMenu::settle_shelves` (each tab's places this visit,
noted every draw while `Shop::heading` stays the same; a bought offer
draws as a faded "Bought" place, `sold_place`; a reroll's offers fill the
places; not the armory or the Owned tab; the endless pick drops a tab
bought empty); `ShopTab::places` is what the counters lay out, `rows` the
keyboard's. `menu::shop_with`: a card on trial shows its own share (it
showed the whole set's); the pane adds "All N on trial". Give up the run
arms on the first click (`give_up_armed`, `give_up_button`, shop and star
map). `menu::aim_text`: a gun's Aim is the rifle's spread over its own
("x1.7"), Damage reads "Shot damage" (gun) or "Hit damage" (bullet).
Whole sentences on shelf rows, whole parts on Owned and the loadout rail,
the idle pane's how-to before the map. `Icon::Fireproof`. Headless
`menu=shop-mid@Cards@buy:NAME` buys an offer after noting the shelf.
Mock-ups: page https://claude.ai/artifact/EnJnCnJ5gVPNeov5Shi7bb
(`Reports/store-mockups-2026-12-16/`); Scott's card on shelf DPS chips
(A green/red, B grey number + role tag recommended, C facts only): B.
Batch 2, item 1 built: counter marks. `menu::counters` (the bullet
`run::bring_shell` names, the Sleeper's Germ, a turret before the
Drifter; offers only, not Tinder alone) sets `ShopRow::counter` ("vs the
Sprawler", an amber pill under a hand card's name, after a shelf or gun
table row's, an amber edge); `menu::pin_of` sets `Shop::pin`, the slime and
its counter line pinned at the top of the pane while anything is picked.
Item 2 built: the compare tab (`TabKind::Compare`, `COMPARE`,
`StartMenu::compare` by shelf key, `toggle_compare`/`compared`/
`compare_table`): right click or C on a card, gun or turret (not the one
in use), three at most, cleared with a new heading; a right click on any
shop row no longer goes back. A tab, not the mock-up's tray: the hand
needs the counter's height at 1080. Film word `@cmp:NAME` (opens the tab).
Item 3 built: trials survive a tab change (`App::sync_trial` only adds;
the trial ends at Buy, Put back or another buy or move, `trial_event`),
the "N on trial" pill after the tabs (`Hit::Trying`, `show_trying`), a
tried card's gun or bag copy drawn as a ghost (`card_tile`, `dashed`), and
the pane's test fight as now / with-it bars scaled by `TestRow::rate`.
Film word `@tab:NAME` opens a tab after the picks.
Item 5 built: tabs by what you buy. Owned is last in `shop_tabs` and left
out of the tab row while loadouts show (`row_tabs`); `loadout_rail` draws
an "Owned N" button at its right end that opens it (a second click goes
back to tab 0). "Squad" is `menu::UPGRADES`; `ShopRow::part` from
`menu::item_part` (Fight, Survive, Earn), `parted()` lays an upgrade tab
in a column a part (`PART_W`). A shelf row's DPS chip goes to the foot,
left of the pips, when the name would not fit beside it. Turrets stay on
Guns (Scott 11-28 05:49Z); no "new" mark (everything rerolls each shop).
Scott 12-16 21:43Z dropped item 6 (bigger card art): the small dish stays.
Scott picked B on the DPS card (21:42Z), built: `dps_parts(.., plain)`
grey on shelf rows and hand cards ("no DPS change" for none), the gun
table's DPS column one ink (`ENERGY`); the pane keeps green and red.
`ShopRow::role` from `draw::card_role` (Damage, Fire, Control, Combo; a
rolled bullet its payload's alone, as "Fire · Damage" beside the counter
mark took two lines at 1080 and cut the sentence), `role_pill` under a hand
card's name beside the mark (`tag_lines`), after a shelf row's name.
Built: icon always on card faces, the picked card's dish in the pane
(Scott 22:19Z leaned to removing the small dish; my recommendation, his
thumbs up; details in `handoff/field-notes.md`). Batch 3 built: the
armory's turrets on its Guns tab (`shop_tabs` puts `ShopArea::Turrets` in
"Guns" everywhere; `menu::shop_with` gives the range's `CarryTurret` the
turrets' area), `range_shelf` tabs "Next bullet" and "Always"; the fit test
allows the armory's Guns tab three pages at 200% on 1080. Endless store:
counter marks and `Shop::pin` when `r.endless` (not the planet's H panel),
`Shop::pick_one` (`Sale::Pick`): no Take all, its own how-to. Film words
`shop-wave`/`shop-store` set `r.endless` (headless.rs, Engine's, one line).

**One light, contact shadow, soft rock as rock (12-12, same thread, part
two).** `terrain_top` takes the planet's grade (`TER_GRADE` 0.6), its slope
lift and value ease in over 4 cells from the edge; `sky_ray`'s penumbra
`SKY_PEN` (sharp at the foot); `TER_CONTACT` contact shade. The nest rings'
"pill slabs" were map walls: `draw::wall_dirs` marks unheld wall cells
`SOFT_ROCK` (0xF0) and the view draws them as rock with `boulders`. Open:
1070 timing; the slime pool's capsule hole round soft rock.

**Mountains grow out of the ground (12-12, thread "Make the mountains
look better"; page https://claude.ai/artifact/GfZRG6pXmKS78KuMUCcWFt,
`Reports/mountains-look-2026-12-12/`).** Scott 08:47Z: rock looked "placed
on top or even floating"; three review rounds, then built on his 15:43Z
ask. `levelgen`: stream-power valleys in `crags` (`ERODE_K` 0.04 x 14 on
`rock_drain`, rock cells only), the land apron in `relief_with`, the rock
eased up over its first 7 coarse cells, then `foot`: notches where the top
15% of the rock's water leaves it (`NOTCH_*`, only where the rock is 6+
coarse cells thick) and `Map::scree` (a load per edge cell spread down the
land, `SCREE_*`), trees off scree over half (`thin_on_scree`); not in the
caves (their walls are tuned passages). Build +0.1-0.5 s a planet (core
13.3 -> 13.8 s, cloud); notches take 3-5% of the rock. Plumbing:
`BigDish::scree` -> `look::Fields::scree` -> open ground's byte 1.
`view.wgsl`: `scree_at`/`scree_over` in `shaded` (gravel in the ground's
hue, stones on a jittered grid, the soil's detail fading under it), no
`TER_CAST` outline shadow under rock (walls keep it), rock albedo 40% to
the ground hue and capped at 1.7x its value, curvature light and chutes
(`rock_rise`, `ridged`). Switch: `old_rock`'s "no foot" (`bare_rock`).
Open: 1070 timing (PC jobs paused 12-12 06:28Z); light land and rock from
one height; a contact-hardening cast shadow (`sky_ray`); the pill slabs in
slime pools.

**Backlog (top first):**

0. Done 12-14: films of every slime, one fight each, zoom 6 and 12
   (page https://claude.ai/artifact/2Ao6HzYMCeux1ZWBJnPRuz,
   `Reports/slime-films-2026-12-14/`). Tool: `LARDER_CLIP=DIR` on branch
   `claude/look-slime-films` (league.rs streams the near view into ffmpeg
   each step) with `slime-films.yml` (16 GitHub jobs, about 25-120 min
   each) and `slime-cuts.yml` (cuts windows, pushes to `look-films-out`;
   artifacts can't be fetched from the cloud). Land the tool with Engine
   if a second filming round is wanted.
   Dec 16: refilmed the Swarmer (#1386), Sporer (#1395) and Grudge
   (#1393) fronts on the same page; each one's glow reads at zoom 6 before
   it reaches the squad, so they need no new tell (`README.md` there).
1. Auto in a real window (Engine's b3, 12-16, 2560x1490 virtual display):
   still 12 of 19 samples at 40% after #1279, with 12.4 ms of GPU at 60%;
   the display waited two vsyncs in almost every sample. Fixed 12-16:
   a second whose work p95 is under `WORK_SLOW_MS` (14) is judged by its
   work, not its late intervals. A real 4K window check needs Scott's 4K
   monitor as the PC's desktop.
1b. Base pass on the 1070 (P8, 4K, detail 40): 7.5 ms (12-01) -> 12.7 ms
   (12-16). Bisect: the trees (#1170, 12-04) +3.8 ms; moved to their own
   pass 12-05, base still ~2.4 ms over; +2.3 ms more since 12-11 (Engine's
   g4 bisects it). Shader variants splitting base's tree reads (g5):
   `/mnt/project-files/look-lane/base-cost-2026-12-16/`.
   g4/g5/g6 (1070, P8 4K detail 40 zoom 6; curve-out obs/frame-night-2026-12-11/g4-g6):
   #1362 mountains +1.6 ms (chutes 0.78, of which fine half 0.38; crest
   light 0.49; scree 0.31; ragged edge 0.09); wood floor + flowers 0.64;
   base's tree cache read 0.15 more; #1365 +0.67. 12-22: fine chutes from
   zoom 6.5 (`fz`; g7 measured -0.33 ms). g7: ferns 0.25, flowers 0.30;
   12-23 one flower head below zoom 7 (#1427), and the crest light reads
   `tcell`'s second plane (`ter_prep_put`, a height a cell; was 0.49 ms).
   Scree's stones: 2 x 2 grid cells, not 3 x 3 (same picture). Engine's g8
   times #1427 + #1428. Next: the floor's ferns (`crowns` in `wood_floor`).
   Scratch branches claude/base-cost-shaders-1216/1217 need deleting by
   hand (the proxy refuses ref deletes).
2. A minute-long murmur as the muster builds (optional): needs a muster
   readout from `engine.wgsl` (Slime fights; wstat's 24 words are full),
   e.g. fed walkers on cells over 0.8, then a level-following texture.
3. The slime at map scale (his look order B), done 12-11 (branch
   `claude/project-thread-at365h`, page
   https://claude.ai/artifact/N1oWCDDXWCmkR3YftdbjgX,
   `Reports/slime-map-scale-2026-12-11/`). Cause: below zoom 6 `prep` ran
   one fine cell a cell, so the walkers' crinkle blurred and the home body
   was flat. `View::fine` gives 2 from zoom 2 (`FINE2_ZOOM`, was 6); the
   crystal's seams show from zoom 2. Tried and dropped: the fed swell x4
   as relief (rim bevel only) and as tone (duller, still flat). 1070 (12-12):
   `prep` +2.0 ms at zoom 3-5 (0.43 -> 2.45); zoom 3 Auto 10.5 -> 12.5 ms,
   zoom 5 Auto 14.1 -> 13.3 (cheaper `base`). Trimmed 12-12: below zoom
   6 only at World detail 70%+ (`FINE2_PCT`), so Auto takes the 2 ms back. Checked 12-23 at zoom 3 (planet 2 at 0:30, planet 3 at
   0:08; `/mnt/project-files/look-lane/map-scale-2026-12-23/`): the
   Sprawler's threads and glow and the Trunk's gold and set red both read,
   so nothing changed. The crystal under the film reads as designed (11-21,
   `GEM_THROUGH`): pale cyan under a veil while charged, a grey husk once
   drained (the Trunk's home crystal at 0:08).
4. Front tells, done 12-11 (stills in
   `/mnt/project-files/look-lane/front-tell-checks-2026-12-11/`): the
   Drifter's at zoom 6 and the Sprawler's at zoom 12 read. The Trunk's
   amber has no lead to draw: the set amber is the dark brown
   (`SET_AMBER`), the bright gold is the unset body, and its charge comes
   from shots within a second; a test skin (`amber-skin.diff` there,
   after `set_mat`) showed only a thin haze even with Slime fights'
   slower charge (`amber=0.1 amber_q2=0.4`). Slime fights is building a
   charge that spreads through set cells; film it the same way when they
   send keys (the league film's near view follows the squad: hold it on
   the amber with a local `film_frame` centre hack).
   Level seams (`level_mix` 0.01, #1290): no dither on planet 2 at zoom 12
   (the pink dots there are the cold snap's beads); recheck where two
   levels meet in a longer game.
5. Cards waiting on Scott (asked 12-10 ~22:15Z): keep the few cliffs
   (recommended), drop them, or go back to many; which planet-variety idea
   first (recommended: roll each planet's biome). Record his picks in
   `wiki/decisions-game.md`. Planet variety waits for the frame budget
   (about Dec 21).
5c. Done 12-12: the water's crests fade by `P.zoom` (4.5-9), foam by
   `P.zoom` (4-7), glints off: at 40% detail they aliased and flashed
   (Scott 05:04Z), `Reports/water-calm-2026-12-12/`.
5b. Done 12-11: the water calmed (Scott 07:13Z, "water seems to be too
   shimmery or waving too fast"): `FLOW_SHOW` 0.5 (drawn current), wind
   halved, `FLOW_CYCLE` 6 s (was 2.4: its layer swap pulsed), glints and
   crests about half, wakes bob 1.5/s. Frame-to-frame change over a lake
   at zoom 10 3.4 -> 1.6 grey levels; clips in
   `/mnt/project-files/look-lane/water-calm-2026-12-11/`. Also 12-11: the
   level seams on step 10 (Grudge) marble with crimson patches (the mean
   level through `level_rgb`), judged fine; stills in
   `/mnt/project-files/look-lane/level-seams-2026-12-11/`. The Sprawler
   gains the map-scale crinkle with #1306 too.
6. Week 2: the Swarmer's tell once Slime fights lands its front. The
   Trunk's amber heat-up done 12-11 (`amber_mat` after `set_mat`, the
   muster on set cells from `AMBER_CHARGE` 0.3 to 0.75, deep orange then
   near-white with gloss and inner glow), on Slime fights' spreading
   charge (#1310). Filmed with a local `film_frame` centre hack (league
   3:1:80, seed 1, centre 195,195 zoom 7 / 205,190 zoom 12, 30-45 s):
   brown at 0:33, orange 0:36, pale by 0:39-0:42. The round white discs
   in those frames are there without the skin (not the amber). Clips in
   `/mnt/project-files/look-lane/amber-heat-2026-12-11/`; stills in
   `Reports/trunk-amber-heat-2026-12-11/`.

## Wildlife in the game (2026-12-08)

Scott's card 12-08 20:42Z, "All three at once": shell grazers, roosting and
ground-feeding birds and river fish built from the 12-05 exploration
(`Reports/fauna-2026-12-05/`, section *In the game*). Thread "Build wildlife
into the game", branch `claude/project-thread-n651e0`. `world::fauna` (the
mock-up's rules, 8 tests) is stepped by the window each drawn frame
(`larder-world/wildlife.rs`, called from `App::marks`) and drawn as
`Shape::Animal` marks (`view.wgsl` `animal_at`; a flying bird is a shadow
mark under the squad and a body mark over it). It reads the slime from its
own async copy of `Engine::occ`, never `World::mould_grid` (that would move
the square the rules read). On by default; `LARDER_WILDLIFE=0` only for
timing. Merged as #1243 (12-09 00:26Z). The 1070 (12-09) put the view at
+0.06-0.26 ms and showed CPU spikes (slime read 2-5 ms twice a game second,
making 47-73 ms): both now on worker threads (`Makings`, `Fauna::look`),
follow-up PR. Open: the slime eating grazers is Enemy's and Scott's call
(`fallen.rs` path, no new slime rule).

**Tier A, 12-11** (Scott 21:42Z "All tier A ideas"; 22:45Z the review's cuts
restored "so they look right"): thread "Make wildlife feel more
interactive", branch `claude/project-thread-bc12og`,
[report](../Reports/wildlife-tier-a-2026-12-11/README.md). The animals read
the front (`Engine::germ_block` 6-8 copies and `World::front_now`), live
plants and fire heat (`plant_block` 2 and 4), height, deep water, walls,
turrets and the squad's track; still window-only. Wading grazers go into
`View::set_waders` with the soldiers (`main.rs`); `Marks::animal` packs a
grazer's wet share in `extra` bits 24-31 and dampness in 10-15. Wing clatter
`GrainKind::Wing`. 12-12 films: no animal came within the 50-cell heads-up
or the 28-cell stir in play, so heads lift within 120 (`RIPE_R`) and a fresh
launch is heard by the two nearest roosts within 150 (`hear_launch`). 21
fauna tests. `LARDER_WILDLIFE_LOG=1` prints a tier A
line every 30 frames (stirs, crossings per herd, tallies). Next: Scott's
look notes; tier B/C wait on him.

**Round 2 looks, 12-12** (Scott 04:01Z "improve wildlife visuals,
animation, and variety"; thread "Improve wildlife looks, animation and
variety", branch `claude/project-thread-2m0hck`,
[report](../Reports/wildlife-looks-2026-12-12/README.md)): each planet's
grazers and birds are its biome's kind (`Drawn::kin`, `view.wgsl` `an_kin`,
`an_plume`), each animal its own markings (`Drawn::id`); grazers are lit
tortoise-like shells with planted-foot steps and cropping heads, birds have
long pointed wings whose beat shows in the light, ground birds sit folded,
fish ripple the whole body (`an_fish_wave`), one grazer in four is young.
`Drawn::tuck` (the behaviour thread's "into its shell") is drawn; that thread
sets it. `Marks::animal` packs kin, id and tuck in the second colour word.
Merged as #1343. New kinds (`src/world/fauna/{raptor,wader,lizard}.rs`,
`Drawn::kind` 4-6, `an_raptor`/`an_wader`/`an_lizard`): soaring raptors on
drifting thermals, waders in the shallows (their legs press the ripple
field), lizards on the rock's rim; each their own random numbers. Then (Scott
06:33Z, "actual different animals") a different grazer animal per planet on
the same herd rules: `an_grazer` hands kins 1-5 to `an_strider` (giraffe-like,
its shadow its side view; claim box 1.95), `an_newt`, `an_hopper`,
`an_rooter`, `an_woolly` (yak); the meadow keeps the shell. Barrens herds
need `Fauna::lush` 0.12. Then (#1351 merged) each kind walks at its own pace
(`step_grazers`, `pace`: it scales the push too when over 1, else a higher
cap was never reached; the hopper stops between hops, `HOP_STRIDES`, and is
drawn by `Grazer::bound`, its will to go). Adversarial review (Scott 15:44Z,
four reviewers; report section "Round 5"): fixed herons that never stalked,
lizards spinning, raptors snapping a quarter turn onto a thermal, first
timers in game time; striders' shadows go in first as their own marks
(`draw.rs`) so they no longer cut other bodies; claim boxes 1.15 for
grazers, the strider's stretched down the light; the heron's standing
shadow its side view; newt four legs, bold spots; hopper darker; yak horns
wider; jungle animals under the plant canopy are veiled by it
(`an_canopy`). Round 6 (reading at zoom 6, report section): zoomed out,
animals are drawn up to 1.4 times their size (`an_far` in `half`: grazer
box 24 px, heron 18, ground bird 15; meadow shell 1.2), ground birds in
bands (dark head, pale breast per planet `Plume::belly`, wing bar, squared
tail), the meadow raptor a dark red-tailed hawk, every raptor's hand four
wide-fanned fingers, strider shadows darker when small, newts an orange flank rim,
the jungle veil half the canopy's cover (`CANOPY_OVER`'s). 1070 (12-16,
Engine): round 1 (#1343) costs about 0.04 ms a frame at 4K (marks +0.02
ms, compose +0.02 at zoom 6); rounds 3-6 and the turning (12-17, h2) add
marks +0.07 ms at zoom 6 and +0.05 at zoom 12, compose flat.
Under trees (12-17, the last open item, "rooters in dense jungle only
glimpsed"): a tree's crown veils a ground animal at `CANOPY_OVER` (half)
as it does a soldier (`canopy_on`; `leaves_on`, the full cover, is gone),
`fauna.rs` no longer skips a grazer deep in a crown (`Crowns::depth` gone
with it), a grazer's own moving share thins its veil by up to half
(`an_parts`), and the rooter's coat is 66,58,56 with a sheen and a pale rim (48,42,40
read as nothing round a pale pill). Report section "Under the jungle's
trees (round 7)". Nothing open in the wildlife looks.
Turning (Scott 12-12 22:02Z, animals "rotating in place around an axis
central to there body"): a grazer's push (`vx`, `vy`) is only where it
would go; it moves along its heading (a little sideways slip, none
backwards), turns no faster than `1.3 (4 alarmed) + speed / half a body`
rad/s, and always about its hind legs (`step_grazers`, `body_scale`;
`Grazer::turn`, `mv`); herons step round to an `aim` at 1.4 rad/s and
wheel round lifting off; lizards turn to an `aim` at 5 rad/s; ground birds
turn in hops (`Bird::hop_t`). `Drawn::bend` (colour2 byte 3) bends the
drawn body into the turn (`an_bend`; the shell grazer's neck only).
Measure with `LARDER_WILDLIFE_DUMP` (P1 seed 1, 10 s: turning on the
middle 47% -> 0%, about the hind legs 85%, walking arcs 15%).
WGSL reserves `throw`, `patch` and `from` as names.

**Five more behaviours, 12-12** (Scott 04:03Z "Brinstorm additional animal
behaviors"; card 04:09Z "Top five together";
[doc](https://claude.ai/artifact/Es91sovKFjmaprWpdgcA6c)): same thread and
branch, [report](../Reports/wildlife-behaviours-2026-12-12/README.md). Life
comes back (`coming_back`, `back_spots`: ground the slime left 20-300 s
ago and drained crystals, from `Now::charge`), birds mob a lone slime
piece (`Slime::lone`, `Circle::mob`), into the shell (`Grazer::tucked`,
`Drawn::tuck`, the pose drawn by round 2 looks), sentinels
(`Herd::sentinel`, `SENT_REACH`) and the alarm between kinds (`head_calls`,
`bird_calls`, `hooves`). 26 fauna tests. The tier A log line adds mobbing,
in shells, on watch and five tallies. Split with the thread "Improve
wildlife looks, animation and variety": it owns looks, poses and new
species (`Drawn`, marks, `view.wgsl`); behaviour in `fauna.rs` stays here.
Tuned from real-game logs and dumps, not the tests (P1 seed 1 greedy): stray
walkers are everywhere, so a shell needs 3+ walkers (`TUCK_MASS`), a lone
piece is 15-120 walkers with nothing within 15, seen twice, and a walk back
moves the herd's core (`herd_core`, `CORE_R` 40; strays graze 100+ cells
off). 3 min: 13 walks back (4 arrive), 9 mobs, 26 tucks, 61 sentinel calls.
[Page](https://claude.ai/artifact/HRAokDTditnwHYe3KMcjnV). Next, if he asks:
the other 19 ideas in the doc; tier B/C wait on him.

## Food panel sources and rate (2026-12-05)

Scott 12-05 asked what the Food panel's "Other" was and why the top bar
said +13/s over the panel's +11/s. Other was guarding (+ kill box, leeches
paid back); the bar read `Game::income` over 10 s of window time and the
panel the ledger over 3 s counting the open second, which reads guarding's
once-a-second pay low. Fixed (branch `claude/project-thread-u18uz0`): both
read `Game::income_rate(3)` (closed seconds only), the panel names each
source (`FOOD_SOURCES`), and on his word guarding pays nothing
(`Rules::guard_pays`, Experiments row `guard_pay`). Next: his notes in play.

## Shop: several cards on trial, Buy all (2026-12-05)

Scott 12-05 06:25Z: trying several cards "auto buys the earlier one";
wants Buy all. Cause: a shelf card dragged onto the gun was bought
(`buy_into`), and picking a second card ended the first one's trial.
Thread "Fix shop trials and add Buy all", branch
`claude/project-thread-8844e3`: `Trial` holds several offers; a drop on the
gun tries the card there (run shop only, the range's free shelf still
fits it); the pane has Buy and Put back for a card on trial and Buy all
over them when two or more are on (`StartEvent::BuyAll`/`PutBack`,
`Shop::trial`, `Run::try_at`/`keep_trials`); shelf cards on trial are
edged and tagged TRYING. Headless `menu=shop-mid@Cards@A@B@C` tries
several. Test `several_cards_ride_on_trial_and_only_buy_spends`.

## Healing looks (2026-12-04)

Scott 12-04: "Healing needs an animation. Show me a few example mock ups".
Thread "Add a healing animation", branch `claude/project-thread-nj7tjw`:
three looks lit by each soldier's real health gain (`Look::mend`), Shift+L
in play, `set=heal_look=N` (`HealRules::look`): 0 Glow (`Marks::heal_since`,
`HEAL_*` in `view.wgsl`), 1 Threads, 2 Motes, 3 threads and motes (Scott's
pick 17:25Z, default, made more organic); page and clips
`Reports/heal-looks-2026-12-04/`.
Redone 18:53Z (thread "Redo the healing animation", branch
`claude/project-thread-4huugh`): he rejected the threads (tentacles) and
motes (bugs), and #1186's ten styles (closed). New art on the same hooks:
streams Draw (default), Beam, Flow (`HealRules::stream`, Shift+L) and
sparkles Twinkle (default), Pluses, Confetti (`HealRules::spark`, Ctrl+L);
page and clips `Reports/heal-looks-redo-2026-12-04/` (merged #1189).
22:56Z "All still bad ... start over": five new directions (Pulse, Gather,
Heartbeat, Healing ground, Numbers; `HealRules::fx`) on branch
`claude/project-thread-4huugh`, page `Reports/heal-directions-2026-12-04/`.
12-05 01:18Z he picked Heartbeat and Healing ground ("looks like just a
circle, then rippling light"; "Drop the rest"): rebuilt as light only
(`Light::ring` in `view.rs`/`view.wgsl`, `heal_light` in `draw.rs`,
`HEAL_BEAT` 1 s) with a swell on each beat (`GrainKind::Mend`); every other
look and its switches removed. Page `Reports/heal-heartbeat-2026-12-05/`.
Next: his notes in play (beat rate, brightness, sound level).
12-08 20:42Z "the white formation circle always shows up when healing.
Stop that.": the selection outline (`Controls::marks`) skips soldiers of a
squad with `heal` set (`draw.rs`), so the huddle round the crystal shows
only the heartbeat light; the squad stays selected.

## Far-zoom fixes (2026-12-03)

Scott 12-03: a grid in the ground one zoom step from the farthest, and the
slime "all yellow" at the farthest, on his 4K screen (World detail 50% by
default). Causes: the shaded view switched to the flat far view by the
small picture's zoom (`P.zoom`, screen zoom x detail), so screen zoom 1 at
50% was the far view (slime = level colour, unlit); and the clay cracks
and hardpan seams faded on `look_zoom` only, so at zoom 2 / 50% a 3-pixel
plate with a 1-pixel crack read as a mesh. Fix (branch
`claude/project-thread-noa7kv`): the shaded view runs from screen zoom 1
(`near` in `View::record_with`, `P.look_zoom >= 1` in `base`); `prep`'s
window is cut to the world (`world_cut`), and its grids hold a full
screen's cells at zoom 1 (as 100% always did); mud plates fade by their
size in drawn pixels (`MUD_PX` 4-7). Open: the 1070 cost of zoom 1-2 at
50% (now shaded, as 100% was; `prep` cut to the world).

## Mini-boss look thread (2026-12-02)

Scott 12-02: the mini-bosses differ only by colour. A side thread
("Improve the mini-boss look") works beside the behaviour thread ("Make
mini-bosses behave differently", which owns `bosses.rs`). Survey, mock-up
and plan: `Reports/miniboss-look-2026-12-02/` (PR #1064). Step 1, the
tell (`LumpBody::tell`, `lump_tell` uniform after `view_spare2`,
`TELL_DARK`/`TELL_DIM`/`TELL_RIM` in `view.wgsl`, `boss_tell` in the
window's `main.rs`): from the game's clocks today (end of gather, a
mortar's next throw), and from the behaviour thread's move bits once they
land (bit 8 clear, bits 9-10 move 1 = tell, 11-15 progress). Next: a
silhouette per kind as each new behaviour lands (pouncer first: move 2 in
the air, height ~ sin(pi x progress) for a ground shadow), skins last.
Tell merged (#1067). Pouncer pass (12-02 PR, this branch): `mat_at` now
carries `lump` (it never did, so nothing reading it knew where a boss was);
planet 2's dashes and cut-off/bolt colours are dimmed over a boss's body
(`off_boss`, `DASH_OFF_BOSS`); a flung member's droplet takes its lump's
colour (layer 2 bit 13, lump in 14-15, `DROP_LUMP_CORE`); `LumpBody::lift`
and `radius` (uniforms `lump_lift`, `lump_radius`) cast a shadow away from
the light (`lump_cast`, `LIFT_*`); `at` is the world's live lump readout.
The behaviour thread's Burrower PR makes move 2's progress span the flight
only (lift = sin(pi x progress)) and slows the leap to ~0.7 s; recheck the
shadow then. Pouncer pass merged (#1072). Burrower (12-02, branch
`claude/project-thread-cjjggp-burrow`, on the behaviour thread's
`claude/project-thread-36eo8c`; PR after theirs merges): `LumpBody::bury`
(uniform `lump_bury`), from `boss_bury` in `main.rs`: 1 while its seed is
down (move 3), then 1 - smoothstep(progress) over its rising second (move 1
with `Boss::rose`). Under the slime its skin is veiled by the gold
(`BURY_HIDE` 0.3), its core dims to `BURY_HEAT`, a little of its core
colour glows through (`BURY_GLOW`), and it heaves the sheet (`BURY_RISE`).
The rise has no tell (`boss_tell` skips a sapper's rising second): its
hot rim over the members being taken back lit pale pink squares. A
pouncer's shadow is a hunter's only (a roller's move 2 is on the ground). Behaviour issues sent to that thread: burrow 0 on the run's planet 2,
the seed scatters (spread 2 to 5), it re-dives straight after a timed-out
rise. Burrower merged (#1084, closed by hand: the queue took its head
before a later merge push). Roller and Mortar (12-02, on step 3 #1083):
`LumpBody::dir` (uniforms `lump_dir_x`, `lump_dir_y`, params 432 B) from
`BossPhase::Roll`'s point; `lump_here`'s `front` lights the front third's
membrane (`ROLL_RIM`, `ROLL_GLOSS`). The tell's rim starts at a cover of
0.4 and is brought to one brightness (`TELL_LUM`), so the roller's pale
blue no longer burns into white squares. Shell lumps (`Bosses::shells`:
mortar shells, and the siphon's tendril and herald's surge to come) get a
`LumpBody` with the boss's look, so they draw and fly in its colour (they
were orange). #1088 merged. Herald and Siphon (12-02, on #1091): their
surge and tendril are shell lumps, but strung out they never packed past
`LUMP_OWN` and drew orange; `LumpBody::thin` (uniform `lump_thin`, params
448 B, 1 for every shell lump) lowers the cover gates to `LUMP_THIN`. The
herald's tell before each surge is its move 1 (already wired). The Siphon
could not be filmed: three runs, no tendril thrown (sent to the behaviour
thread). Skins (12-02, the last of Scott's order): `boss_skin` in
`lump_here`, static patterns in the body's frame (radius from
`lump_radius`), faded in over `SKIN_ZOOM` (8 to 11 pixels a cell), not on
shell lumps; seams darken albedo and dim the core glow (`SKIN_SEAM_GLOW`:
by albedo alone ink and mortar showed nothing), spots glow in the core
colour, relief adds to `pack`. Features under 1.5 cells vanish (the lump
values are blended off coarse cells). Bends rule 1 (drawn, not walkers).
Skins and herald/siphon on #1092/#1093. Adversarial review (12-02, two
agents, look-and-rules and correctness), fixed on branch
`claude/project-thread-cjjggp-review`: the lump centre is eased frame to
frame (`ease_lump_at`, App::lump_at; the world's readout is whole cells,
so skins, shadow and front stepped and shook); the roller's `dir` is 0
within its body of its point (it pointed back after overshoot); the gather
tell only for a hunter or pinwheel, the mortar's redundant `Sit` ramp gone,
and the tell fades over `TELL_OUT` once move 2 starts; the tell's core dim
moved before the seam's (glow went negative); skin spots dim with the tell
and go out under bury; the bone herald darkens by `TELL_DARK_BONE` (it read
as the siphon); shell lumps fade over `SHELL_FADE` before `until`; the
roller's skin and the mortar's pocks dropped (spokes sliding over its real
arms; lost under specks). At rest at zoom 6 (12-02, branch
`claude/project-thread-cjjggp-rest`, after #1094): `SKIN_ZOOM` now 3.5 to
5.5 so the skins carry each kind at play zoom; the burrower's bands
widened (no lit centre), the mortar a lit crater vent (`pit` 0.08, lip
ring at 0.42), the roller a lit hub ring at 0.2 with a dark pin (nothing
over its engine arms). Stills `rest-z6.jpg`, `rest-z12.jpg`; #1095 merged. Sent slime keeps
its tone (`Lump::thin`, branch `claude/project-thread-cjjggp-sent`): on
#1096 the herald's surge reaches the squad as a held shell lump, and the
body's cover darkening drew it dark slate there (the siphon's look);
#1097 merged. Long bodies (branch `claude/project-thread-cjjggp-long`):
the herald's rings faded at half its disc radius; now to 1.8-2.8 with
dark bands between. Burrower bands and siphon veins already reached the
ends. Still: centre features (mortar vent, roller hub, herald heart) sit
at the members' centroid, outside a C-bent body. 1070 timing of the
skins queued with Engine (main 9f0a2a463 vs 4e2f8e8de's shader). Not done from
the review: radial skins sized from the body's real extent (long bodies clip
them); the droplet's `atomicMax` order by lump number; the burrower's rust
stain reading like a bite; the pouncer's shadow cast away from the light,
not toward the landing; a 1070 timing of `prep` with the larger `Lump`.
Leap shadow, round two (12-02, branch `claude/project-thread-cjjggp-leap`,
Scott 15:43Z: the disc "isn't even close"): `lump_cast` now casts the
body's own shape (the member share, `lump_share_at`, sampled at the point
up the light from each pixel) instead of a disc, soft by height
(`LIFT_SOFT`, `LIFT_EDGE`); in the air the body is drawn on the line from
its take-off to `BossPhase::Leap`'s point by progress, at its take-off
radius (`App::lump_ground`; mid-flight the world's lump readout lagged at
take-off and its members fell to ~10). Clips `leap-shadow-z6.mp4`,
`leap-shadow-z11.mp4`. Next: the landing splash, the roller's arms and the
whole-body burrow mound on the behaviour thread's new moves.
Earth and Wrecker (12-02, branch `claude/project-thread-cjjggp-earth`, on
the behaviour thread's #1114): a buried body (move 3, now the whole
body) draws as heaved earth: `BURY_SOIL` albedo by `BURY_EARTH`, matte
`BURY_DRY`, cracks from `skin_plates(rel / 3)` lit in its core colour
(`Lump::crack`, `BURY_CRACK`, close in only); the old gold veil is kept
under it. The Wrecker (`BossKind::Wrecker`, kind bits 7) is
`LumpLook::Wrecker` = 9: magenta skin, hot pink core, a ring of dark teeth
and lit pits (`boss_skin` case 9). The Roller's arms are not in the
walkers yet (zoom 9 film, 29.5-35.5 s: dapples, no spokes); asked the
behaviour thread to pack them, else draw turning spokes in its skin.
Underground, round two (12-02, branch `claude/project-thread-cjjggp-under`,
Scott 19:02Z: the heaved-earth slab "doesn't look like it goes
underground at all"): `bury_ground` (after `lump_mat`, both composite
paths) draws a buried body's cells as the ground's own colour
(`gcol x BURY_TURNED`), dry, with the ground's detail and plants shown
(`vis` 1, `body` 0); the prep pass drops its height from the film's
(`hcell` second half x (1 - buried)), so no slime film or goo is drawn
there, and keeps `BURY_MOUND` 0.3 of it in the land's. Faint cracks
(`BURY_CRACK` 0.35) close in. It sinks as a dark hole in the sheet and
crosses open ground as a faint churned patch.
Underground, round three (12-02, branch
`claude/project-thread-cjjggp-vanish`, Scott 21:39Z: "It doesn't look
like it burrows but just changes appearance ... it still clearly take up
its own space. It should disappear (and have some visible disturbance in
the ground ... You also cannot shoot it while it is underground"). In
`splat`, a member of a lump with `lump_bury` > 0.5 (`under`) is left out
of the sheet's count and draws no bead; its `FG_LUMP` count and flag stay.
`lump_here` sets `Lump::under` = bury x smoothstep(0.25, 0.7, cover) and
scales share, core, rise, pack and skin by 1 - bury, so no body is drawn.
`bury_ground(m, l, slime, wp)` churns the ground as drawn (albedo x
(`BURY_TURNED` 0.92 + `BURY_CHURN` 0.3 x clod noise), matte, faint
cracks) where no other slime covers it, and `prep` adds `BURY_HEAVE` 0.6 x
under to the land's height, so slime over it lifts. Mixing toward the
ground cell's stored colour (`gcol`, round two) drew a dark brown disc.
The hole it still leaves in the slime and the shots it still stops are
the game side: the behaviour thread was asked (buried members out of
occupancy, shots pass, no trail or bite until it rises).

Round four (12-03, branch `claude/project-thread-cjjggp-buryopts`, Scott
23:24Z: options for underground; the pouncer should ball quickly, less
small, and be full size again on landing; the Siege's shell "doesn't look
clearly like it's going over the wall"). `view.wgsl` `BURY_STYLE` picks the
underground look: 0 today's churn and ember cracks, 1 a dome (`bury_heave`
raises `BURY_RIDGE` x smoothstep over the lump's centre and radius, no
colour), 2 a split ring (Voronoi cracks and pale crumbs, `BURY_SPLIT`, with
a `BURY_RIM` lip at the lump's edge), 3 both. It stays 0 until Scott picks
on the card (3 recommended). He picked 3 (12-03 01:02Z), on by default
since the next PR. A tall heave from member cover pocked every
member as its own bump, so the options use the lump's centre and radius
(`Lump::edge`). Flying members of a lump swell by `DROP_LIFT_SWELL` x lift.
`main.rs` draws a mortar or siege shell on a lob (`shell_arc`: lift
sin(pi k), radius `SHELL_ARC` x distance, position lerped from the thrower
over the flight `bosses::MORTAR_FLING` gives). Its start is the nearest
live boss with the Mortar's look: the shell's own lump has no readout in
flight, so the first try started at the target and drew no arc.

Round five (12-03, branch `claude/project-thread-cjjggp-roll`, Scott
03:51Z: the roller "crashes into the squad like a normal slime"). A roller
in its roll turns over: `main.rs` `lump_roll` sums the ground it covers
while `dir` is set (`LumpBody::roll`, the distance over its radius,
wrapped to a turn in `set_lumps`; uniform `lump_roll`). In `lump_here`,
`Lump::tread` bands square to the roll laid on a ball (asin of the
offset along `dir`), lit in its core light (`TREAD_GLOW`) over darkened
skin (`TREAD_DARK`); the skin's hub is moved forward by sin(turn) x
radius and hidden for the half turn it is underneath. `ROLL_SPIN` 2 (a
whole number: the turn arrives wrapped): at 1 a radius-14 roller turned
once in 5 s and still read as sliding. Dark bands alone (0.6) did not
show on its navy skin. Enemy's #1144 balls it while rolling and whips its
arms after (move 2 held at 31; `dir` is only set in `BossPhase::Roll`).

## State (2026-11-28): one thread again

From 11-28 the lane is **one thread** for the world look and the HUD (the
plan of 11-27, `Reports/plan-2026-11-27/README.md`; the 11-24 split into a
world thread and a HUD thread is over). Direction steers it. What the
other project built from 11-25 to 11-27 is in the dated notes below: the
star map (#860) and its side-by-side cards (#869, `start/stars.rs`), the
slime gauge (#872), fewer alerts (#874), the 4K review fixes (#878), the
loadout cards and Owned tab (#880); and
from Enemy, the slime's levels coloured by crystal (#864, `level_rgb` in
`view.wgsl`).

**Jobs (Direction, 11-28 03:15Z), in order:** (1) the star map and the
slime's level colours checked against `wiki/looks/art-direction.md`, and
what fails fixed; (2) the rescue planet node's badge on its star card and
its screens, once Enemy builds the node; (3) the owner's A to D order with
his 4K screen in mind (3840 x 2160 at 250%; film `screen=1536x864`, or
`screen=3840x2160 ui=125%` for the HUD) and the frame cost quoted. The
HUD's own next steps (the gauge's tells in the bar, hold-to-hide, the
twist's countdown, the empty gun panel; *Next for the HUD* below) wait on
his play notes on the gauge; the Grudge's pill waits on Enemy's readout
(`handoff/enemy-grudge-readout-2026-11-25.patch`).

**11-30, the HUD review** (owner's thread "Review the HUD and in-game buttons", `Reports/hud-review-2026-11-30/`, page https://claude.ai/artifact/Dx4TuVNNuzq9kYji4maa1C): 15 new glyphs in `icons.rs` so no two buttons share one (Harden, Repair, Render, Loadout, EditLoadout, Refit, Demolish, CallOff, Back, Pump, Tools, Siren, Outpost, Rally, Road); the building card's fixed slots (Repair, step up, Loadout, Edit, Refit, Demolish last); his pick B: a square button keeps one word under the icon (`tile_word` in `ui.rs`), 54 wide (`SQ_W`) where the row has room (`Hud::square_w`), else 42, same height. Then (second PR) the fire button's one-phrase names (Defend, Free fire, Mixed fire), the empty gun strip as one line with no box (width unchanged, by the steady-HUD rule), and the coaching line 24 units higher, clear of the chips.

**11-30, the slime gauge that grows** (the owner's thread "Make the slime bar show growth", six rounds of looks, `Reports/slime-gauge-2026-11-30/`): the gauge's track is the planet's most (`SlimeGauge::most`, from `Ceiling::start` x `ceiling_roof`, at most the slots) and is never drawn; a GOO kind in `canvas.wgsl` (`Canvas::goo`) draws the tube, its specks (`flow`), the shed skin to its most and a cut's red (`heat`); the landing is a dot under it. The pale "recent" piece and `GAUGE_CUT` are gone (`recent` is still filled, unused).

**11-28, first review (this thread):** the star map passes the guide;
its cards now fit their facts (`card_need`) and show the planet's slime
levels as swatches (`LEVEL_INKS` in `start/stars.rs`, keep in step with
`level_rgb`). The crystals' two fracture lines (`GEM_VEINS`) are gone (the
owner, 11-28 03:37Z). The slime's level colours fail rules 3 and 5 on later
steps: three options rendered in game went to the owner on a card
(recommended A, a warm ramp with inner heat;
`Reports/slime-level-colours-2026-11-28/`, diffs there). He kept today's colours (05:37Z: "Todays colors are still best. I like the vibrancy. All your new suggestions are too monotone."); nothing was built. Enemy's rescue contract
is PR #891 (`Contract::Rescue`, `Game::rescue_now()` takes the twist
pill, `Run::planet_line()` feeds the cards' twist line; run seed 3, step
3, node 0 has one): badge and screens are this lane's next. Built
11-28 after #891 merged: `ui::RESCUE` cream, `stars::rescue_badge` on the
map node and beside the card's pip, the card's twist row reads "Rescue";
the dug-outs' plates (draw.rs) and tiles (`squadmode.rs`, Squad's file,
one line: state "dug in", no AUTO) and the pill's `Icon::Group`. Film:
`run=3 menu=stars@3`, `run=3:3 centre=124,170,4 at=60`.

**11-28, Look D review:** filmed main (`menu=main-run`), shop (`shop-mid`,
also 1920x1080 `ui=200%`), options, past runs, the loss card. One fault:
the menus' left shade (40 strips) and the main page's top and foot shades
(24) were drawn with half a pixel of overlap, so every seam was covered
twice: a dark vertical line every 18 px across the dimmed planet. Now on
whole pixels, edge to edge (`start.rs`). The star map's route merged as
#920.

**11-28, turret DPS (independent review via the coordinator):** the
turrets' table has a DPS column (`dps::turret_estimate`, `turret_rate`
in `src/mould/dps.rs`; `menu.rs` fills `ShopRow::dps` for `Pick::Turret`
bare and `Pick::CarryTurret` with its loadout's cards; `gun_table` colours
a turret against the carried design), and a turret loadout's slots line
uses it too (`profile_with`). Mortar 3.2 where the rifle model said 8.6.

**12-01, the shop's DPS fitted, two numbers** (the shop DPS thread, the
owner's pick 22:15Z, "Fitted formula plus a test fight"; `wiki/world/run.md`
"Fitted to the game"): `dps::fitted_pair` gives a gun two numbers,
standing / walking in (`dps::Dps`), the bare formula with seven dials
fitted per planet and fight (`dps::FITS`; refit with
`Reports/shop-dps-2026-12-01/raw/fit.py`). `ShopRow::dps` and `Shop::dps`
are `Option<Dps>`; `shop.rs` writes "52 / 11" (`dps_pair`) and a pick's
pill as two coloured changes (`dps_parts`, `draw_parts`, falling back to
the standing change where it does not fit). A turret keeps one number
(`close: None`, standing dials). 12-02, the test fight
(`testfight.rs` in the window): `App::test_fight_frame` runs the gun's
hidden fights in the range box about 4 ms a frame on the shop page (the
real gun and a tried-on one, by `testfight::key_of`; kept for the last 8
keys), `Shop::test` / `test_was` carry the result, `shop.rs`
`test_block` draws it under the planet ahead and the picked pane a line a
box. `testfight=DEPTH:SEED gun= deck=` prints it; `LARDER_TESTFIGHT=1`
finishes it before a `menu=shop...` still.

**11-28, star map round two (Scott 15:02Z: "Go with option B but work in
making the planets look more realistic ... The wobbliness of a looks very
artificial ... something that bothers me about the perfectly aligned sharp
angles"):** page `Reports/star-route-round-two-2026-11-28/` (lit planets;
layouts 1 transit lines, 2 star chart, 3 choice up front), card out,
1 built meanwhile: `jitter` gone, lanes are `transit` (level, one straight
slant, rounded bends; never an S) walked into dots by `along`; fog past
two steps after the one ahead (`fog_from`, faint dots, no lanes, a gold
dashed line to the home world, "Uncharted until you get closer"). He
picked 1 (15:15Z) and asked (15:16Z) "Develop multiple planets per look so
none repeat or have them generated during the game": the planets are
worked out per pixel in `canvas.wgsl` (`PLANET` prim, `planet_rgb`: fbm
on a turned, tilted sphere, the world type's palette, its own sea level,
cloud and offsets from the seed) from `Canvas::planet(rect, kind, seed)`;
`stars.rs` `planet_kind` maps biome to palette (8 the home world),
`planet_seed` hashes the name. A sheet of 4 turns per type was tried
first and dropped for this. Air crescent, pip ring, pips on a dark band.

**11-28, star map route (Scott 09:04Z: "It does not at all look like you
are selecting a path of planets"):** mock-ups A branching trail / B fog
ahead / C today sharpened on `Reports/star-route-options-2026-11-28/`;
he picked A (09:29Z). Built in `route_map` (`start/stars.rs`): `jitter`
by step and lane (`JIT_X` 0.16 of a column, `JIT_Y` 0.08 of the map,
none on a short map), cubic lanes level out and in, ranks 2-4 solid with
chevron heads on the ways on, faint lanes and future planets fading by
steps ahead, "YOU" over the planet just won, the column band dropped and
the heads quieter. Film `run=3 menu=stars@3 screen=1536x864`, and
`screen=1920x1080 ui=200%` for the short map. Also Look C: the caves'
reeds (flora 6, kind 2) kept the default reeds' stretch 2.4 and stood up
the screen like rain at zoom 12 (planet 10); now tussocks as the fen's.

**11-28, Look C (planets and terrain):** survey `run=1:STEP hand=idle
at=5 centre=squad,6 screen=1536x864` on steps 1, 3, 5, 8, 10, 12, ground
kinds masked with a debug copy of the shader (`LARDER_VIEW_WGSL`, each
kind a flat colour on every other pixel). Found: open shallow water, lit
by its gloss, sat at the ground's value or above it (planet 10's lake 40
in grey on ground at 40, planet 8's river 44 on 34), so a pond read as a
blue patch of ground. `WET_RGB` and `FEN_WET_RGB` a quarter darker:
shallow 27-31, deep 8 (was 16), the shallow-deep step still about 20.
Constants only, no frame cost. Not fixed, minor: planet 4's river scum
flecks blobby at zoom 12; planet 1's meadow tufts a pixel speckle at zoom
6. Next in C: the caves' reed stalks over water read as rain at zoom 12
(planet 10), and rock tops flat at zoom 6.

**11-28, Look B (the slime up close, Scott's pick 07:12Z):** inside a
packed body only the walkers' energy varies (a hill over each crystal);
the fed glow (`fed_on`, `fed_mat`, `FED_*` in `view.wgsl`; energy summed
in the fine grid's third block, off for the Sleeper's crust) raises,
lights and glosses the body by it and dulls the hungry rim, with a
crisper sheen. Page and clips `Reports/slime-fed-glow-2026-11-28/`. Merged
as #909. Scott picked "land it, then real veins" (08:26Z): veins are an
experiment, off by default (a `switches.rs` row); Enemy builds the
streaming on its branch after the stronger slime and tells this lane when
it shows at zoom 6, and this lane draws it behind the same switch.

**11-28, the veins (PR after Enemy's #938; page `Reports/slime-veins-2026-11-28/`):** after
#934, `draw_specks` sums each streaming walker's heading (`walkers.z`,
cos and sin in 16 steps) into a fourth fine-grid block, allocated only
while `View::set_veins` is on (main.rs sets it from `stream` and
`stream_lanes`); `prep` blurs it with the body's Gaussian (1.1 cells) and
`vein_mat` lights and glosses where the walkers head one way (a lane) and
darkens where they cancel (a seam). Tried first: the trail's ridges, but
the look's trail byte is saturated inside a packed body and the crystals'
scent is not in the view's data. Two engine problems sent to Enemy
(17:30Z): the walker sort (`sort=tile`, the default) reorders slots once a
second, so each walker's side (slot parity) is reshuffled and the lanes
read same side 0.49 in the game as played (0.855 with `sort=off`); and a
blocked walker stores a random heading, so the view reads speckle. With
a local one-line keep (`bh = intent[k].z` for packed streaming walkers)
and `sort=off`, the body shows a churning network of cords and seams.
Enemy fixed both in #938 (the side in the walker's own word, bits 24 and
15; a blocked streaming walker keeps its steered heading): same side
0.82-0.83 with the sort on, and the body shows a moving network of glossy
cords and darker seams. Film: run 2:3 at 1:00, `hand=hold@20 bank=6000
try=stream`, zoom 6 at 40,150 and zoom 12 at -40,140. Next, if the owner
keeps it: steadier veins (the lanes shift every second; a world-space
average over a second or two would hold them still).

**11-28, living goo (Scott 18:10Z "looks like filters", 19:22Z picked
living goo and asked for the step from the thick body to a lone walker;
pages `Reports/slime-feel-2026-11-28/` (#941, the three mock-ups and the
layer audit) and `Reports/slime-goo-2026-11-28/`):** all in `view.wgsl`,
lands on for every look but the old 8 and 9. `cell_mat_c`: one
Beer-Lambert material (absorption 0.4, scattering 1.5 a unit of 4 th),
the level colour faded in by `mk_near` (the sharp count, a private var
`prep` sets; `far_cell` sets it to 1). `prep`: the body Gaussian tapered
(`tp`), the height gate 0.05 to 0.45 (was 0.3 to 0.6), loose walkers'
`near` squared, the Sprawler's veil by `wide` squared. `lay_streak` lays
the level along the streak. `draw_specks`: loose walkers lay necks
(`BRIDGE_W`, `BRIDGE_LEN`) and keep a dot, not a dash. `shaded`: over the
goo (`goo`), gain 0.55, slope over 1.6 steps, sheen sampled at 9 px,
`thin_floor` to 0.45. `base`: specks in the slime's own colour. Rig:
`LARDER_VIEW_WGSL=` a shader, scenes in the page's README. Next if he
asks: the body's inside is still count-noise relief (softer); an EMA of
the count in a persistent buffer would make it flow, not boil.

**11-29, the trail (Scott 11-28 21:43Z: the Trunk's gold area has no
walkers; the grey starving discs; static textures; 11-29 04:03Z: a harsh
edge):** page `Reports/slime-trail-2026-11-28/`. He picked no trail (card
04:17Z). The veil and rise constants (`SHEET_VEIL`, `SHEET_RISE`,
`THREAD_VEIL`, `CORD_VEIL`, `CORD_RISE`) are 0, kept for the viewer's Look
tab; `SOFT_TH` gives the body a see-through margin from `wide`; the level
and `cut` colours fade in by `max(near, wide)` (full by 0.12); thin-edge
glow 0.06; the goo's cast shadow 0.15; starving gloss falls by 0.85 of
`cut`. If he wants a trail again: the page's D (a wake per walker) and E
(dried crust) shaders are in `gen.py`/`extra.py` there.

**11-28, Look A (the fight round the squad):** filmed `run=1:5
hand=greedy at=14.25,24.25 centre=squad,12` (planet 4; the greedy squad
is lost by 0:36, so film before 30 s). Found: the spray's droplets were
always the plain gold, so round a squad on crimson or violet slime they
read as a second material. Fixed in `drop_rgb` (`view.wgsl`): the walker's
level rides in the droplet's word (bits 10-12 of layer 2; the layer test
is now `(drop >> 8) & 3`), and a droplet takes its level's colour or its
species' hue. No new reads in `base`; llvmpipe 1536x864 base 26.5 ms
before, 25.9 after (noise). Strikers' beads stay hot gold (they are
cores). Merged as #902. Then the squads' number plates were pushed in
`marks()` before the soldiers, so a gun barrel lay over "1 *" at zoom 12:
they now go in `plates` and are drawn after the selection rings
(`Controls::marks`), #905 merged. Scott asked 06:15Z for the roadmap; a card asks which look bothers
him most (recommended B, the slime up close).

## State (2026-11-20)

**11-27, the loadout page (thread "Redesign the loadout page"; owner
21:43Z "Does the page for creating gun and turret loadouts need to be
improved?", 21:48Z "Nothing gets replaced ... select two to three
loadouts ... quick build"):** the shop's loadouts are a row of cards over
the gun slots (`loadout_rail` in `start/shop.rs`, `LoadoutCard`,
`menu::loadout_cards`): number, what it holds, who uses it, its cards, a
"Build N" quick-build switch on each turret's card (`Pick::QuickOf`,
run.rs), "+ New loadout" last; one line high under 640 units
(`RAIL_LOW`). The budget/DPS line moved to the right end of the shots'
names row (`late_line`), else the Squad tab paged at 200% on 1080 and
540 lines. New Owned tab (`OWNED`, `TabKind::Owned`, `owned_card`): every
gun, turret and device with "In loadout N" / "Spare"; owned turrets show
their rolls (`menu::turret_bars`). Film: `menu=shop-loadouts`,
`shop-loadouts-lobber`, `shop-loadouts@Owned`. Stills
`Reports/pr-stills/loadout-cards-2026-11-27-*.jpg`. Built on PR #876's
branch (turrets bought like guns). **Next ideas:** drag a gun or turret
from the Owned tab onto a loadout card; show a loadout's cards as mini
pips on its card; "Devices use this" / "Squad N uses this" still sit on
the bottom bar and could move onto the shown card; the bot still builds
turrets by kind, not by quick slot.

**11-27, the 4K review (Direction's 11-25 ask, re-filmed on 11-27's main):** command card squares (`command_card`, unlabelled cells) draw the icon at 19 units, 3.5 right and 2 down of centre (1.5 up with a cost), so the 15.5-unit keycap sits beside it; a smaller cap fails `the_bottom_row_keeps_its_text_at_every_size` (10.5 floor). Star card twist line: a third line joins the second, cut with an ellipsis. Heart pill and goal: "cut it under N". Slime `says` lines end in a full stop (`run::does_to_you`, Enemy's file, text only). Films and the ranked list went to Direction.

**11-27, alerts:** at most three (`ALERTS_MAX`), 4 s (`ALERT_LIFE`; red
6 s, `ALERT_LIFE_BAD`), repeats counted (`Alert::count`, "x3"), none wider
than `ALERT_W` 520 units or 42% of the screen (cut with an ellipsis). 19
long alert texts reworded short in `squadmode.rs`, `input.rs` (Squad),
`main.rs`, `resume.rs` (Engine), told through the coordinator.

**Next for the HUD (held 11-27 until the owner has played the gauge; ask
him or read his play notes first).** From the gauge page's list
(`Reports/slime-gauge-2026-11-27/`), in order: (1) the slime's other tells
in the bar: the Sleeper's and Dozer's asleep share as a darker part of the
fill (`World::asleep`), the Grudge's scarred share the same way
(`World::scarred`), and the heart as a small bar of its own (members against
its most, a mark at its break floor; `Game::origin_hud`), so most pills go;
(2) a hold-to-hide key that clears the top bar and pills while held; (3) the
twist's countdown in the clock pill; (4) the empty gun panel ("No gun cards
yet") shrunk to a slot until there is a card. Test any new top-bar part in
`the_slime_gauge_keeps_its_row_and_off_the_numbers`.

**11-27, the slime gauge (HUD; thread "Improve the top HUD and status
pop-ups"):** in a run the top bar's middle is `SlimeGauge` (peak-wide bar,
fill now, white landing mark, 3 s cut pale, Swarmer rush mark red), the goal
sentence gone from the bar (kept for the pause menu), heart and stalemate
as red pills (`run_alarms`), all pills in the row where they fit. Page in
`Reports/slime-gauge-2026-11-27/`. Next from its list: shorter, fewer alerts
(at most three, about 4 s, one short clause, repeats as x3); the Sleeper's
and Grudge's tells and the heart drawn into the bar.

**11-28, drop to swap** (#916's follow-up, the coordinator for the owner): `Run::move_to` of a bag card with no room onto a filled slot calls `Run::swap_in` (the slot's card to the bag, refused over budget); a tried card's swap is recorded in `Trial::out` and undone when the trial ends.

**11-28, a card tried on in the shop** (owner 08:37Z: "if you click a bullet, it shows up in my gun if there is room or bag and then you can add it to the gun as if you own it to see how it changes the DPS"; thread "Review shop DPS estimates"): `menu::Trial` holds a copy of the run with the picked shelf card in it (`Run::try_on`); `App::sync_trial` follows `StartMenu::picked_row` after every menu input, `trial_event` routes Buy/Move (the tried card's buy = `Run::keep_trial`; own-card clicks and drags go to the copy; anything else ends it with `Run::untry`, own moves kept). `shop_with` draws the copy with `Shop::was` (the real gun) for the shelf's chips and the pane (`Shop::base`), `ShopRow::trying` tags the tile. Never saved or landed: `save_run` reads `App::run` only. The chips' "no room" suffix is gone (owner: "I don't need anything to say ... no room"). Review behind it: `Reports/` none; the doc https://claude.ai/artifact/T9U2zs81uqkutqSxGcsAqR.

**11-27, the star map and planet text** (owner 05:29Z: "The planet path selection map needs to be improved and planet text needs to be improved"): `start/stars.rs` redrawn: the route across the top (a column a step, its slime once over it, `pip_ink`/`pip_scale`/`biome_ink` planets), the open planets as side-by-side cards (`star_card`, `CARD_W`/`CARD_H`, rows drop from the end when short), heat in the bottom bar. `menu::star_view` fills `hits`, `area`, `tally`, `last_size`/`last_area`; `contract_words` gives the quick contract as a clock time; `shop_of`'s planet-ahead lines are one fact each (`bigger_than`, `hits_words`). Page `Reports/star-map-cards-2026-11-27/`. Twist cards no longer repeat their name (`PlanetTwist::card`, Enemy's run.rs, text only).

**11-24, Look B, the Dozer's nap (planet 8):** `SlimeLook::Doze` (10):
the Sleeper's crust machinery (`crust_look()`, `dormant_share`) with a pale
straw rind (`NAP_RGB`, `NAP_DIM`, `NAP_MATTE`), and awake the Swarmer's
lemon (`species_hue`) and swell. It had the Sleeper's grey look, so P8 read
as P6. A tan crust (255,199,128 x 0.75, matte 0.6) read as dirt at rest.
Page in `Reports/dozer-nap-2026-11-24/`.

**11-24, Look C, planets 4 to 8's traits:** each biome shows the trail on
its bare land (`shaded`, after the dust and slick): valley river scum
(`SCUM*`), jungle wilt in the plants (`WILT*`), highland gravel gaps filled
(`GRAVEL_FILL*`, `gravel()` shared with `plain_look`), cave phosphor pins
(`CAVE_GLOW`), core flora lit (`CORE_FLORA_GLOW`). Masks use
`water_share`, not a per-cell test (that stepped at the shore). Page in
`Reports/planet-trail-traits-2026-11-24/`. Also 11-24: #787 moved the
specks-on-crystal dimming into `shaded` (`speck_gem`), 1.5 ms back at 4K;
keep crystal reads out of `base`. Finding 1's grey discs not seen on
today's planet 1; veins in the body wait on the simulation.

**11-24, Look B, the Trunk's cords, polish finding 1's tail:** a cord is
the trail over `CORD_EDGE` (0.15-0.3), so planet 3's blurred plumes and
20 px halo are gone. Page in `Reports/trunk-cord-edge-2026-11-24/`.
Finding 1's "round blurred grey discs" in planet 1's body not looked at
yet.

**11-24, Look B, planets 4 to 8 read apart at zoom 6:** filmed at rest
(seed 1, idle, heart at 1:00 and 2:00), planets 4, 5 and 7 were one gold.
`species_hue` in `view.wgsl` gives the Swarmer lemon, the Sporer coral and
the Grudge copper; the Sleeper's crust already read apart, planet 8 takes
turns. Page and clips in `Reports/slime-species-hues-2026-11-24/`. Next
for Look B: veins and flow in the thick body; check Enemy's Sprawler
threads and Grudge PRs at zoom 6 and 12 (the veil gate and `SCAR_FULL`
2,000 sent to them).

**11-24, camera at the map's top, polish finding 12:** `Camera::clamp`
stops the view at the world's top row (the top bar floats over it); only
the bottom panels let the world's last row come out from under them. The
top 70 px of off-map at zoom 6 became the map's own rock rim (about 35
px). Finding 2 (shore stairs) was not seen at two banks on planet 1 after
the sheet change; reopen if it shows. Still:
`Reports/pr-stills/camera-top-2026-11-24.png`.

**11-24, dashes over crystals, polish finding 14:** a walker's speck or
dash on a crystal's faces is lit only where the slime's film lies there
(`film_th`), in `base` after the specks' light. Still:
`Reports/pr-stills/dashes-off-crystals-2026-11-24.png`.

**11-24, squad marks, polish finding 5:** soldiers' bars only under
`BAR_HP` 0.7 or for `HURT_BAR` 2 s after any hurt (`Look::hit`, set in
`headless.rs`'s note step: Engine's files, told through the coordinator),
crossing group rings merged (`ring_groups`' last pass, `enclose`), the
squad number on `Marks::plate`. Still:
`Reports/pr-stills/squad-marks-2026-11-24.png`.

**11-24, the second Look thread (Milestone 2; HUD side).** Split with the
first Look thread (11-24 03:36Z): this thread takes the HUD, shop, menus,
end screens and wording (`ui.rs`, `start.rs`, `start/`, `menu.rs`, the
model and HUD parts of `draw.rs`) and the review of the 4K render-scale
slider PR; the first takes the world (`view.wgsl`'s world passes, the
marks). Polish review (https://claude.ai/artifact/7STCLzcjcjSz95TkKJYLfu):
this thread owns findings 6 to 11 and 15; 13 (Starfall's bloom) is
Squad's. Done (#746): the heart's alerts in `main.rs` (`origin_told`:
formed, gathering, broken, each pinging its place); the end card's lead
when the heart broke (`lead`); the bottom bar (finding 6: `keycap`, the
empty gun's well, the Loadout button `LOADOUT_SWAP`, "N idle", hyphenated
names cut without the dash, capitalised squad facts via `upper_first`);
the name (`world::GAME_NAME` "Plasmodia", the main page's `wordmark` in
`start.rs`; binaries, `play.cmd` and the settings folder keep the old
name); the end card's graph as an area and a step line (finding 15,
`end_curve`); the words on screen to `news/words.txt` (finding 10).
Then (finding 7): Back at (1, 5) on the Tools and Build pages as on
Formation; new icons `Mine`, `Sleep`, `Lure` (also the Lure building, its
switch and Lures on/off) and `Tag` (the shop's Cheaper tools; Turret
power keeps the chevron); a card's cost shrinks to 10.5 px before it is
cut, a "20/cell" that still won't fit keeps its number. Locked tools stay
on the page (the review asked to hide them behind one tile; Scott wanted
Tools reachable on 11-22). Key letters that mean different things by
page are Squad's (`squadmode.rs`). #747 (World detail slider) looked
over after it merged: nothing for this side. #758 has 7 and the shop
(finding 8: an opaque floor under the run shop, `HAND_STRETCH` and
`HAND_FILL` cards with the face up to 1.15x and names on one line, a
gun card's changed stats only as "72 → 144", the planet map 96 across
in bilinear quarters). Then finding 11: the squad game's Keys page is
its keys only, in groups (a row with no words is a heading, drawn by
`keys_page` and the in-play F1 card; the groups are in
`squadmode::squad_help`, Squad's file, and `menu::key_card`); the RTS
round keeps its own rows. The slime's tuning tab is "Slime tuning",
last before Keys (`menu::TUNING_TAB`). Engine's note: the shop's Dev
mode tab showed in every run only for "Skip planet", now behind Dev
mode (`run.rs`, Enemy's file; Start on planet still skips). #761 merged.
Then finding 10's tail: the landing toast is the planet's name only
(the goal is the top line's), the heart's toast says where it is, a
drained crystal reads "drained dry". The HUD side of the polish review
is done; next is whatever Direction sends (the Enemy lane offered a
surge uniform for the Swarmer's look: that is the world thread's).
Then Look D, the run's screens (Direction 06:54Z: build the strip, the
end summary, the resumed run's line; play time on both; name each
planet's slime on hover): `start::RunView`/`RunStop` and `run_strip`,
built by `menu::run_view` from the `Run`; the shop's top bar and the
main page's Run row draw it, an ended run's row lists each planet
(`run_rows`), and `App::run_mid` caches whether the planet is saved
mid-game ("under way"). Play time is Engine's `Run::played` (#768).
Films: `menu=main-run|main-won|main-lost`. Next: whatever Direction sends.
Second polish pass (coordinator 08:41Z): the pause menu in a run shows
the planet, its slime, the strip and the tally (`Model::pause_run`, set in
draw.rs only while the menu is open); `card=pause` films it. Planets 4,
6 and 8's HUD read clean on a bare start. Next: the shop's Tools tab once
Squad's device bodies (#772) land, then the rest of Look D.
#777 merged. Then the Tools tab: a device body's card is named for its
kind and shows its rolls as bars (`menu::body_bars`; `hand_card` draws a
Tools row's own bars). The Campaign page's note draws the mission's map
(`Entry::glance`, `shop::draw_glance`); mission 8 is "Two slimes".
The planet's introduction (Direction 09:57Z): the landing card
(`ui::Intro`, `INTRO_SECS` in draw.rs; read from `run::does_to_you(tier)`,
whose lines Enemy writes), the shop pane's slime block (`Shop::slime`),
and the first minute's coaching (`draw::Coach`, settings key `coached`).
#785 merged. The tells (`draw::slime_tell`, `Model::tell`, a pill under
the goal line): Sleeper and Dozer asleep share (`GpuWorld::asleep`),
Grudge share on full scar (`scarred`), Swarmer against its last stand
(`Game::peak`, `last_stand_at`); others show none. #792 merged.
Run length (Direction 12:18Z, job 1): every run screen reads
`run::PLANETS` (the strip takes `PLANETS.max(depth)`, the end screen,
the mission name, Options' Start on planet) and the clocks read
`STRETCH` through the mission's rules; filmed at 12 and 16 with a
scratch build (`PLANETS` and the two `SKIP_*` tables in `run.rs`, which
are sized `PLANETS - 1`): all fit (16 beads in the shop's bar, an ended
run's list in two columns of 8). The goal line says no counts until the
heart has members. #801 merged. Squad's tools (job 2): the squad strip's
last fact is the device slot in squad mode (`squad_facts`), the Tools
button says "ready" with a tick, an owned body's button takes its name
and cards (`body_of_button`, from `Run::body_of`/`body_cards`; bodies are
the run's, every squad's slot shares them, Squad 13:32Z), the Germ is
`run_hidden`, a shelf row draws a body's rolls as a line (`shelf_row`),
autocast rows are switches, held cards say HELD (`hand_card`), relic
lines lead with what they do. `run=SEED:DEPTH:grenade+mine` buys plain
bodies for films. Experiments and What is new match main (one off:
Crystals refill). 4K HUD counts (job 3) sent to Engine 11-24: the
canvas bins, uploads and dispatches over every 16-px tile each frame
(32,400 at 4K); the main page's shade is laid side by side
(`shade_steps`) and the shop's planet map is gradient columns
(`draw_glance`), 8x and 2.6x fewer tile entries.
#808 merged. Between planets (Direction 14:44Z): Enter on the end card
(`Hud::end_carry`), `END_BEAT_SEEN` 0.8 s after a die-back, and the
shop's landing card (`StartMenu::landing`, `App::landing_due`, drawn a
frame before `menu_event(NextLevel)` builds the planet; film
`menu=shop-landing`), PR #812. Past runs (Direction 14:44Z, job 2): each
ended run goes to `runs.txt` beside `run.txt` (`runs.rs`: `record`,
`why_lost`, `App::keep_run`, `load_runs`), each planet's time from
`Run::splits`; the main menu's Past runs row and `Page::Runs`
(`runs_page`: best times, the list, the run told in full); films
`menu=runs|main-runs`, #817 merged. Look D (the world thread holds no
menu screen; Squad owns the shop's gun row, fused shots #819): every menu,
the shop and the pause card filmed at 3840x2160 ui=125%. #822: hand cards
grow to show all they say (`hand_need`, `fit` caps the face's growth),
NO ROOM on its own line, the pause card hides the intro and coaching,
inner pages wider (`split` 600/760) and dimmer (185). Then the end card's
primary button shows "Enter" (`film_ends` with `FILM_SIZE`/`FILM_UI`
films the end cards). Key list keycaps rejected (reads clearly at 4K).
#825: the words pass (news/words.txt) and the Enter label. First-sight
hints (Direction 17:05Z, `hints.rs`): once a PC (`hints_seen` in the
settings file), a line hung under each later threat with a gold ring at
its simulation size (`Model::hint_ring`); Options' Hints row
(`hints=off`) turns them and the Starfall hint off. All triggers are read
from existing state (no Enemy hook): `strikers.live`, `waves.live`,
`late`, `stand.live` (gather or not the origin), `bosses.live` by kind,
`fruits.live`, a core drop, `GpuWorld::asleep` falling a fifth in a game
second, `scarred`. `HINTS_LOG=1` prints each as it starts.
#831 Look A (HUD side): what hurt a soldier, told in `step_notes`
(`Hurt`: own Blast in `Rounds::pops`, `heat`, `touching`, other), shows
1.2 s on its bar in `hurt_colour` as its own short bar (a mark replaces
what is under it: no see-through backs), own blast shoves (`KNOCK`), the
fallen alert names the killer. `LARDER_FORCE=stand@T;wave@T;lunge@T` in
films. Then planet twists (Enemy's #830): `Intro::twist`, `Shop::twist`,
`Model::twist` pill (`draw::twist_tell`), colour `ui::TWIST`. #835 has
the twists and `Hurt::Star` (a star that lands in fire reads as the star;
`LARDER_FORCE=star@T`). Slimes met (Direction 18:41Z): `Page::Met`, a
second tab of Past runs (Tab switches; the main row is Slimes met only
until a run has ended, so the main page keeps its row count), filled by
`met.rs` (slimes from `runs.txt` and the live run; threats from
`hints_seen` and `met_tally`, which `Hints::ended` writes in `carry_on`).
Stills: one sheet `assets/met-stills.png` (240x150 cells, `Canvas::still`,
the canvas's `PICTURE` kind, binding 6), cut by `assets/met-stills.py`
(its header has every film's command; `LARDER_FORCE` gained fruit, core,
boss-KIND; `LARDER_HINTS=off` films without hint words). #838 merged it;
the lunge, wake and scar stills were refilmed after (squad holding beside
the heart; the scar is subtle, about 1% "on old scar" at 90 s). Direction's
next list (20:47Z): 1 What is new caught up by day (`news_rows`,
`day_name`, things to try beside the list over the note, a heading again
on a page inside a day; done), 2 the pause card shows the planet's slime
line, twist and goal (done: `Model::pause_planet`, a panel beside the card, or in it where only tall), 3 own pick from the 4K menu films
(Past runs and Slimes met page by height, #843). The rescue
planet's screens come to this lane first. Direction's list of 22:28Z:
1 a colour check under simulated protan, deutan and tritan (#844: a dark
notch before a bar's hurt chip, a dark band under hint rings; shot
frames, twist and tell pills already carry words or icons); 2 key
rebinding (`world::keys`: a swap of two keys, the game reads its old
keys and `keys::means` turns the key pressed into the one it stands for,
in `events.rs` after the menu branch; `ui::key_name` names the key
pressed now, so every label follows; saved as `keys=` in settings;
Options > Keys > Change keys is `Page::Bind`, its rows `menu::bind_rows`;
`menu=change-keys` films it); 3 Squad's counter lines (sent 22:58Z, PR #845): `menu::beat_it(tier)`,
`Intro::counter` and `Shop::beat`, drawn after "Beat it:" in the accent
on the landing card, the shop's planet ahead and the pause card (the
Sprawler's and Trunk's lines name theirs; the Grudge has none yet); 4 the
rescue planet's screens when the Lab hands it over. Direction's list of
23:38Z: 1 replay a run (Past runs' header "Play this run again",
`Hit::Replay` plays `run_pick`'s seed, `StartEvent::Replay`; digits on
the main page's Run row type `StartMenu::run_seed`, which `menu.rs` takes
for a fresh run; the seed covers planets, maps, twists, the level seeds
and the first shop, and later shops follow what was bought and
rerolled), 2 the frame readout (Options > Screen, `frames=on`; `Hud::frame` keeps
ten seconds of the window's frame intervals, fed from `App::auto_frame`,
the same times Auto's World detail judges; `Model::readout` names the
detail; drawn under the clock left of the experiments' mark; headless
films feed no frame times, so it never shows in a film), 3 the rescue
planet.

**11-24, Look C, polish findings 3 and 4:** crystals are cut gems
(`GEM_GIRDLE`, `GEM_TABLE`, `GEM_STAR`, `GEM_VEINS` in `shaded`) and a
spent husk is low, rock-dark and crumbled (`gem_crumb`, also in the cast
shadow); page and clips in `Reports/crystal-cut-2026-11-24/`.

**11-24, Look B (the slime itself), polish finding 1:** the Drifter's
trail sheet (planet 1) has an edge and a low lit relief (`SHEET_EDGE`,
`SHEET_RISE` in `prep`); page and clips in
`Reports/drifter-sheet-2026-11-24/`. Next for Look B: planets 4 to 8 each
read differently at zoom 6 (asked Enemy which slimes they are), then
crystals (findings 3, 4), shore stairs (2), squad marks (5), dashes over
crystals (14), camera edge (12, with Engine). The second look thread has
the HUD, shop, menus and end screens; tell it before touching `draw.rs`'s
HUD, it tells us before `view.wgsl`.

**11-24, Milestone 2 (Direction 03:13Z), job 1, the origin:** its heart
look (`LumpLook::Heart`, also the last stand) is a near-black oxblood crust
(`LUMP_SKIN_HEART` 44, 12, 8) with a hot orange core lit from 0.45 members
a cell (`HEART_HOT`, `HEART_LIGHT` 0.7); before, at 700 members on its
crystal it showed no light and read as a brown smear. The goal line in
squad mode is `origin_line` in `draw.rs` (members of the most, the floor,
then the die-back's seconds); the mission's sentence says the heart. Still:
`Reports/pr-stills/origin-look-2026-11-24.png`. Job 2 (test 5, 4K) belongs
to the "Hit 60 fps on the 4K screen" thread: review its PR. Then Look B to
D from his play notes.

**11-22, Milestone 1 test 6 (Direction 03:15Z):** the game's pages
stilled on lavapipe (`menu=news|news-try|options-experiments`). The long
what-is-new list now turns its pages with the wheel and Left/Right
(`StartMenu::wheel`), and the Crystals refill row's text says what it
decides since only the squad empties crystals (Direction's wording). The
end cards (planet won, held on, run lost, run won) each lead with one
sentence of what happened and its numbers (`lead`, `star_line` in
`draw.rs`); `film_ends` films all four (`FILM_CASES=won,held,lost,runwon`).
Next: the 1070 batch's view costs (Engine), then Look B on Scott's notes.
**11-22, squad tiles past four (Scott 08:36Z: "when more than 4 squads the
shrunken tiles need to be improved"):** `Hud::squad_tiles` picks one of
three sizes in the same panel height: full tiles while each is 86 or wider,
compact tiles (key, soldier icon and count, a 4-unit bar, a green AUTO dot)
while 48 or wider, then mini tiles in two rows (key and count, a thin bar).
A state word is drawn only when its first word fits whole. Films: the new
headless card step `squadsN` splits the biggest squad until N stand (use it
mid-game, e.g. `run=1:1 hand=strat:bot at=90,...`). Still:
`Reports/pr-stills/squad-tiles-2026-11-22.png`.
**11-22, the 1070's third view batch** (`Reports/view-cost-2026-11-21/`,
third batch): the slope's shared 5 x 5 read was 1.27 ms slower than three
B-splines and is reverted (same pixels). The crown layer is the next ~2 ms
(3 x 3 neighbours per kind per pixel). Performance's render scale (#725,
Options, Screen, World detail) draws the world at half size on 4K, so these
savings are a quarter as big there in ms. At a render scale the marks
(`draw_marks`, `compose`) run after the upscale at the screen's own pixels
(`View::params_full`, `group_full`; the claims and overlay are
screen-sized), so the squad stays sharp at Half; the minimap's picture and
the walkers' specks stay at half (base draws them).
Later 11-22: the ranked look list went to Direction (the fight reads; the
zoom-12 "rounds into nothing" is the reach past the screen, not the look;
the Sprawler's body apart from the Drifter's is the weak test-4 item). The
Sprawler's body as strands failed (dead end, 11-22): it waits on an engine
rule that runs its body walkers along paths.

**Slime viewer (11-21: slimes of his own, `custom NAME = BASE` and `planet N = SLIME` in the tweaks file, keyed like a tier in `slime`/`rule`/`body` lines; old looks `SlimeLook::Paint` 8 and `Foil` 9 branch in `cell_mat_c`, prep's `th_h` and `shaded`'s spec; first built on branch `claude/project-thread-517zll`, the thread "Build a
slime viewer to tune looks"; owner 11-20 23:17Z):** `viewer=PLANET`, the
main menu's "Slime viewer" row and `viewer.cmd` open a run planet on the
gun range's clock with a panel at the right (`src/bin/larder-world/viewer.rs`;
F3 hides it). Four tabs: Slime (the planet's slime, its body look, and its
on-off rules), Spawn (every mini-boss kind, fruit, wave, the last-stand
heart, strikers, heartbeat, ore, core, raid at the click, by
`larder_world/force.rs`, which calls play's own starts), Look (every plain
number or colour `const` at the top of `view.wgsl`, grouped by its comment,
changed live by text-substituting the shader and rebuilding its pipelines,
`View::reshade`), Rules (the slime's rule keys, `Rules::get`/`set`, and 20
engine keys). Save writes `slime-tweaks.txt` at the repo root
(`world::tweaks`, gitignored; `LARDER_TWEAKS` overrides), which every game
then plays, with "your slime tweaks (N)" in the corner; a copy goes to
`play-logs/`. A new look `const` in `view.wgsl` shows up in the Look tab by
itself if it is a plain number or `vecN<f32>` at the top level; the lump
colours were lifted into `LUMP_SKIN_*`/`LUMP_CORE_*` for it. Headless
checks: `LARDER_VIEWER_TAB=look|spawn|rules|slime`, `LARDER_VIEWER_SLIME=NAME`,
`LARDER_VIEWER_SPAWN="T:NAME[@X,Y];.."`.

**On main:** the flinch's look (#454; `Reports/flinch-look-2026-11-17/`,
page https://claude.ai/artifact/XqBjSyq4eqiTdzdgE6Wqxg). An alarm shows as
a warm flush on the slime (`flush_at` in `view.wgsl`), bare ground shows
none, and a burning Flare is an ember and a red light (`draw.rs`).

**Also on main:** the Lure's rings (#458; `Reports/lure-rings-2026-11-18/`,
page https://claude.ai/artifact/4QyfFzQNXQuAPfvz83WqTe).
`View::set_steer(at)` draws the engine's steering field as pale cream
hairlines of equal walking distance (`steer_px` and the block in
`shaded`), and while they show the Lure's green scent light is unlit.
The window calls it each frame since Enemy's #457 (`prepare_now` in
`main.rs`: the field's word while a lure stands, else 0).

**Also on main:** the set slime's look settled as amber (#460; the glaze,
the unmarked side, the row `set_look` and the key `setlook=` deleted;
`Reports/sim-use-2026-11-17/e2b-look.md`, *Settled*). The switch list is
two rows (`feel`, `crystal_regrow`).

**Also on main:** the build pages (#471; `Reports/build-pages-2026-11-18/`,
page https://claude.ai/artifact/2SwV4MTJMh7MFLQAyuqHPn). A "What is new"
row on the main menu with a count; `Page::News`, named for the build, with
two tabs (what is new with NEW marks and a pane; things to try with ticks,
`StartEvent::Tried`); the build and any experiment on in the main page's
corner; `ui::Model::trying`, a yellow mark under the clock in play. The
window fills them in `menu.rs` (`build_page`) and `draw.rs`.

**Also on main:** raised walls and the Lure's rim (#477;
`Reports/raised-walls-2026-11-18/`, page
https://claude.ai/artifact/EBAKa6mpRV9M31H5CoDiF1): set slime stands
`SET_RISE` 4 above the sheet (`set_rise` in `prep`); no ring within half a
ring of the Lure's reach (`View::set_steer_reach`, one call in `main.rs`'s
`prepare_now`). Flung droplets in the slime's material (#482, Look A3;
`Reports/droplets-2026-11-18/`, page
https://claude.ai/artifact/9vsJuSofq14P5jShjiWyqe): gold beads lit by the
body's key light, each with a shadow (`draw_specks`, `DROP_*`);
`DROP_GLOW` is the number if hits read too quiet at zoom 6.

**Also on main:** the fallen soldier (#491; `Reports/fallen-soldier-2026-11-18/`,
page https://claude.ai/artifact/A6fJKZbrQDx9PCwuHWFBTj): the `dead` layer
of `sprites/soldier.svg` is a soldier on its back in dull olive (atlas tile
3; `render.js` reproduces the other tiles byte for byte), over
`blood_pool` in `view.wgsl`, which spreads over `POOL_GROW` 2.5 s
(`Look::fallen` in `main.rs`; `Marks::fallen`). `BLOOD`, `BLOOD_RIM` and
`POOL_R` are the numbers if the pools read too loud.

**Also on main:** heads on top (#494, Look A3;
`Reports/squad-heads-2026-11-18/`, page
https://claude.ai/artifact/F58mCnsvBbT2CMUk2Rhz31): each living soldier's
helmet drawn again above every body (`Marks::soldier_head`, `HEAD_ONLY` in
`view.wgsl`, the loop after the figures in `draw.rs`), with a ring of its
own figure 1.5 px wide; a lone soldier is unchanged. Squad and arsenal
(11-18) keep `steer.rs` as it is: a squad at rest holds elbow room (5.13
fine cells against 4.8); only a squad draining a crystal heaps, because
the crystal's rim has no room for 35 at 4.8, so the helmets carry the
count there.

**Also on main:** the biting slime (#502; the owner's 11-18 18:04Z and
18:08Z notes: a bite "just looks like more of the same slime";
`Reports/biting-slime-2026-11-18/`, page
https://claude.ai/artifact/Wk5DevY7VGNnCAN21hAPcb): while a soldier is
bitten (`touching` above 0) `draw.rs` sends its touch disc as a bite zone
(`Light::bite`, lift `BITE_LIFT`, lighting nothing); `view.wgsl`'s
`bite_share` turns the slime in it crimson (`BITE_SLIME`), `slime_on`
draws it over the figure (the walkers that bite are all under it), and a
flinch flushes the figure red (`BITE_HOT`) with its helmet white. The
orange bite light is gone. Every other light of the fight was already its
damage's size (the report's table), so Look A4 is done with it.

**Also on main:** a Mind status on the slime (#503, Look A5;
`Reports/mind-status-2026-11-18/`, page
https://claude.ai/artifact/2or1C2HtnaRqNMX7pbznFz): each walker under one
lays a soft rose disc a cell across (`draw_mind` in `draw_specks`, a value
under 256 in the specks' third screen), and `base` tints the slime there
toward `MIND_ROSE`, fading over the last 1.5 s. `View::set_minds(news, at,
fade)` takes the engine's Mind words (`gas_at` / 4 + `GAS_SLOTS` +
walkers), called once in `main.rs`. `MIND_TINT` and `MIND_HALO` are the
numbers if it reads too loud or too faint.

**Look A6 checked (11-18), nothing to fix:** fire at zoom 12 shows no cell
squares. Planet 3's amber walls lit by two Torch shots (run seed 1,
`hand=hold@344,169`, `boom=76,374,116,torch boom=76,317,121,torch`) and
the Fork's meadow under Torch rounds, at 30 frames a second: the mean
step between neighbouring pixels is flat across the 12 pixel phases of a
cell (4.6 to 5.5) in a frame and between frames (0.60 to 0.65). The
squares noted on 11-18 were in Enemy's #451 clip, scaled to 0.75 and
squeezed to 8 frames a second; fire has been drawn per pixel since 11-14.

**Also on main:** the Sprawler's dashes (#510, below) and the goal pill
kept off the top bar's numbers at every UI size (#512). From #504, the end screens (the brief's job 4;
`Reports/end-screens-2026-11-18/`, page
https://claude.ai/artifact/YSjVHU9Es2ztXjeE52VLt1): `ui::Ending`
(`Model::end`), filled in `draw.rs`, drawn and shrunk to fit by
`Hud::end_screen`; `film_ends` (ignored, `film.rs`) makes the pictures.
The Experiments tab as cards and an Experiments page on the Esc menu were
built by a helper thread under this lane (#509, reviewed and queued 11-19).

**Look B, a look a slime** (the owner, 11-19 00:08Z: "multiple looks could
eventually apply to different slimes"; 00:13Z: iterate, they need not all
be right at once). `view::SlimeLook`, by the tier (`SlimeLook::of`, one
call in `main.rs`'s `start`), sent to the view with a walker's pace
(`set_slime_look`; the `V` struct's last row, two words spare). Planned:
the Drifter a soft drifting sheet, the Sprawler fast thin threads, the
Trunk thick veined cords with its amber walls.
The Sprawler's threads lie in a faint film of their own trail (11-20,
`THREAD_VEIL` 0.3 in `view.wgsl`, under the Drifter's
`SHEET_VEIL` 0.4), so its loose front reads as one body.

**The soldiers' Armour looks** (owner, 11-19 14:41Z: "our base soldier
should be olive that upgraded to slate that upgrades to heavy"; 15:11Z:
"Replace heavy with dark camo"): three designs from the owner's image-model
sheet (`sprites/soldiers-2026-11-19.jpg`, cells 1, 2 and 6) are atlas tiles 17-22, body then helmet, cut by
`sprites/cut.py` (run it after `render.js`). The run's Armour level
(`run::ITEMS` "hp") picks one for every soldier (`armour_skin` in
`draw.rs`: 0 olive, 1-2 slate, 3-4 dark camo; `Marks::dress_since`,
`extra` bits 27-28; `skin_body` in `view.wgsl`). `MUZZLE` holds each
look's barrel mouth (cut.py prints them). The fallen wear the look too:
tile 3 (sprite A's fallen olive) and its slate and dark camo recolours,
tiles 23 and 24 (`fallen` in cut.py, `skin_dead`). Not done: a design for
each gun if the owner wants that. Generating designs:
small edits of a sheet he likes, one change a request (a long rule list
made the model draw the guns side-on). Test page:
https://claude.ai/artifact/Q4hcuw3SVcPJVNbVG4s5tD
(`Reports/soldier-skins-2026-11-19/`).

**A soldier asleep in its own Gas** (Squad's #513 puts soldiers to sleep
in their own cloud): its body takes the gas's lavender by the cloud's
level at its feet and dims while it is out, its helmet white
(`Marks::doze_since`, `doze_tint` in `draw.rs`, the `DOZE_*` constants in
`soldier_at`; doze is `extra` bit 26, beside the Armour look's bits
27-28). Filmed on planet 1 (Gas cast on the squad at 40 s): lavender at
42 s, olive and firing at 48 s.

**Look C started (11-20):** rock as stone (#534: mottling, grit from
zoom 5-10, cracks in patches; `ROCK_MOTTLE`, `ROCK_CRACK*` in
`terrain_top`) and planet 1's meadow in patches by the water (#535:
`flora_form` flora 0 meadow, clump 0.6, wet 0.4, spring-green tips).
A spent crystal is a cracked husk of frosted glass (11-20, #550): rays and chords from its middle, each shard tilted
and toned, the cracks coming in with `1 - charge`; the old terraces
(`riser`) are gone. `GEM_HUSK`, `GEM_SHARD`, `GEM_RAYS`, `GEM_SPENT`.
Crystals cast shadows (#553, 11-20): the hexagon swept away
from the light in `shaded` (`GEM_CAST`, `GEM_SHADOW`; applied under the
thin film's floor, never on the crystal's own faces); rock's cast
shadow `TER_CAST` 1.6, `TER_SHADE` 0.55 (`terrain_over`).
Planets 2 and 3's traits (11-20): the slime's trail on bare land
(`trail_lin`, bilinear `look` byte 0) as pale dust tracks on the barrens
(`DUST_TRAIL`, `DUST`, `DUST_LIFT`) and a wet slick in the fen
(`SLICK_DARK`, `SLICK_SHEEN`, `SLICK_GLINT`). On planet 3 the Trunk's
packed body leaves little bare trail, so the slick shows mostly where
the squad shot the slime back and as a halo round the body.

**Look D started (11-20):** the shop's counter as shelf rows
(`shelf`, `shelf_row`, `SHELF_H`, `SHELF_W` in `start/shop.rs`): every
offer a row with its icon, name, the first sentence of its `about`, price
and pips, in columns of at least 420 units, while all fit on one page; else
the old tiles that page. Bends shop B's half-size tiles (owner 11-15).
The landing (11-20): each soldier drops in over its shadow in the
first second (`landing`, `LAND_SECS`, `LAND_STAGGER`, `LAND_LIFT` in
`draw.rs`); only the drawing. A dust ring was tried and dropped.
The end (11-20): the world plays on for `END_BEAT` (2.4 s) before the
card, the clock held and the camera drawing back 18% (`ending.rs`, one
call in `main.rs`'s `step`, Engine told); in the window only, so headless
runs, tests and the run bot end at once. Its frames carry no soldiers, so
a charge on the squad breaks up as it would once they are gone. A win
that shows the slime dying back would be a slime rule (Enemy's).
The shop, 11-20: an empty bag is one strip with its use in a line, and
the pane's idle page opens on a "THE PLANET AHEAD" label, not the top
bar's heading again (`start/shop.rs`).
The main menu, 11-20: its dish covers the window (`menu_camera` in
`menu.rs`; the headless menu pictures frame it the same way), with a
shade under the title and the foot hint (`start.rs`). Options looked
sound as it is (filmed 11-20).
The menu's dish is a run's planet 1 to 4 on the clock's seed while the
sandbox map is its default (`open_menu`); a picked map still previews
there. It starts again at its mission's verdict too (`main.rs`'s frame).
The play-zoom pass (coordinator, 11-20), planets 1 to 3 at zoom 6 and
12 with the greedy hand: fixed the Sprawler's loose dashes (above) and a
squad's number floating between two groups (`LABEL_LINK` in `draw.rs`,
over the soldier nearest its middle, clear of its group's soldiers in that column). Seen and
left: the controlled squad's selection rings (one per straggler; thin, and
they say who is in the squad); planet 4's squad fell in 18 s from a bare
start, which no run reaches (Direction, 11-20: film late planets with a
run's upgrades, the run bot or a dev-mode shop spend). On a funded run (`hand=strat:econ,
go=4,aim=6 bank=20000`) the strikers read as gold beads in the Sprawler's
film (planet 2, 64-70 s); no mortar formed on run 1's planet 4 by 120 s.

The shop, later 11-20: dimmed to 215 behind it (`start.rs`), and shelf
rows grow to `SHELF_TALL` (112) with the counter's room, the icon, name
and price up to a quarter larger and the whole `about` text.
Planets 2 and 3's ground (#574, Reports/planet-ground-2026-11-20/): mud
plates, salt pan, scrub with shadows; fen reeds and moss; Form::fall plant
shadows (a helper thread under this lane; page
https://claude.ai/artifact/Vk2jnBLdLoVFrCGmYHEAZu).
#581, round 2 of Reports/planet-ground-2026-11-20/: fen bog water
(`wet_rgb`/`deep_rgb`), fen reeds spaced for zoom 6, a per-planet
`rock_tint` in `ter_cell`. Its next ideas need new fields: duckweed on
fen water, wind-blown dust on the barrens.

The HUD, 11-20 (planet 2 at play zoom): a squad tile grows to 168, not
136, so one squad's says "working" whole beside YOU, and a long state
("working, 3 on guard") falls back to its first word where it does not
fit (`ui.rs`). The top bar, goal pill and command grid read sound.
The end card's stars are star icons, 26 units, the middle one raised
(`Icon::Star`, `StarOpen`; three 11-unit discs read as loading dots).
The Trunk's cords (11-20, `Reports/trunk-cords-2026-11-20/`, page
https://claude.ai/artifact/Xi8hjRyFbnbnWgsxsx9f7c): `SlimeLook::Cords` for
planet 3, its trail off the body a translucent raised tube (`CORD_VEIL`,
`CORD_RISE`). The Swarmer's swell (11-20, `SlimeLook::Swell`, planet 4):
where its alarm flushes it, its height grows (`SWELL_GAIN`, `SWELL_RISE`),
so alarmed walkers are raised beads, not a flat glow. The Sleeper's crust
(11-20, `SlimeLook::Dormant`, planet 6): the view binds the engine's life
words (`spec`, binding 27, `View::set_life`; one line in Engine's
`main.rs`), `draw_specks` counts dormant and awake walkers per fine cell
in the fine grid's third part, and where most are dormant the body turns a
dull grey-brown matte (`DORMANT_DIM` 0.7, `DORMANT_MATTE` 0.6, no glow);
walkers awake keep the gold. A 3 x 3 window left square gold pixels, so the
share is a Gaussian 5 x 5. Sporer: Enemy is making a flying spore set the
walker's 4th word, which `draw_specks` already draws as a droplet; film
planet 5 when that lands. The Grudge's scars (11-20, `SlimeLook::Scarred`,
planet 7): the view binds the engine's `crater` (binding 28,
`View::set_scar`; a second line in `main.rs`), whose second block is the
scar; bare scarred ground darkens by up to `SCAR_BRUISE` 0.3 (in the
material, since `soil_detail` cancels a change to the ground estimate
`hg`), slime on it turns paler and glossier scar tissue (`SCAR_TISSUE`
0.5), `SCAR_FULL` 1.0. Filmed at 80 s on run 1:7: the fight's ground
reads darker; the tissue is rarely seen, since the Grudge shuns its scars.
If it should show more, raise `SCAR_TISSUE` or lower `SCAR_FULL`.
The Sporer's spores (11-21, `SlimeLook::Spores`, planet 5): Enemy's #608
makes every flying spore write its flight into the walker's 4th word, so
`draw_specks` drew them as droplets, a rain of tracers at 1:00. A spore in
flight (4th word above 0, life word bits 13 FLUNG and 15 SOWN clear;
`spore_flying`) is now a smaller round bead with a short tail
(`SPORE_HEAD` 0.8 of a droplet's head, `SPORE_TAIL` 0.35 cells). Every
ladder slime now has its own look.
Bullets in a crowd share their light (`dim_crowded` in `draw.rs`): each
bullet's light over the square root of the bullets within its reach, after
46 rifles down one lane on planet 4 lit a white column over the slime.
Selection rings join within `RING_LINK` (3.5 rings centre to centre,
`controls.rs`): a 51-soldier squad on planet 3 wore 51 rings at zoom 6.
The play alerts (top left) hide while the end card is up: the card says
the same, and a stale "the mould is at the larder" read as still in play.
The Campaign and Keys pages were filmed and left; What is new cuts long
rows to one line with the whole in its pane, as designed.

**Open branch:** `claude/project-thread-wypzro`, reused per PR.

**The Sprawler's look (#510):**

- The Sprawler's dashes (`SlimeLook::Threads`): each walker's speck is a
  dash along the way it came over `STREAK_SECS` (0.1 s, 2.25 cells at its
  22.5 cells a second; `speck_line`), and its film is laid along the same
  dash holding one walker in all (`lay_streak`). A first cut weighed every
  cell of the dash as a whole walker: the loose walkers turned into fat
  slugs and planet 2's hub filled in as a thick body. Stills only, by the
  owner's 11-19 ruling (pages for big looks only).
- Baseline stills and clips of planets 1 to 3 at 60 s, zoom 6 and 12,
  from main at 74aeb46, are on the film helper's branch
  `claude/project-thread-5qskxs` (`Reports/look-b-baseline-2026-11-19/`;
  not merged, for this lane's checking).

**The Lure** is in the game from planet 1 (Squad's #461 and #464; Enemy's
#457 calls `set_steer` each frame), its pull round on open ground since
Enemy's #478. Filmed in play on planets 1 to 3 at zoom 6 and 12
(`Reports/lure-in-play-2026-11-18/`, page
https://claude.ai/artifact/QHdZD8LkMJ9E5ZaTDv3Aw2): round rings that bend
round rock, the slime streaming in, nothing to fix. The green scent light
is never lit (the field is drawn whenever a Lure stands); its code stays
while Squad asked to keep it.

**Next, in order.**

0. The view's frame cost (11-21): the 1070 batch (#617) timed `base` at
   3.2 to 3.5 ms of a 5 ms frame. `Reports/view-cost-2026-11-21/variants.py`
   (#621) writes shaders each with one part out. Timed (11-21): plants 1.04
   ms, soil 0.49, all of `shaded`'s lighting 2.65. Cut: plant crowns only
   where bare ground shows or they burn; re-timed 11-21, no saving in the
   larder shot (little slime over plants). Next if needed: a cheaper plant
   layer on bare ground, or `shaded`'s slope and highlight samples.
   Second pass (11-21, PR after #680): the slope's three B-splines share
   one 5 x 5 read (`cells_height3`) and far crowns skip their clump noise,
   both pixel for pixel the same; no difference on llvmpipe past its
   noise. New variants in `variants.py` for the 1070 (the plants split,
   the two cuts undone, `spec3`); the batch is asked of Engine. Next by its
   numbers: if `crowns` is still about 1 ms, a cheaper crown layer.
0b. Crystals under the slime show their charge (11-21, Direction's ask
   from the regrowth review): the film over a crystal thins by
   `GEM_THROUGH` (0.55) of its charge share, so a full one reads as cyan
   glass under a gold veil and an eaten one sinks under the gold.
0c. Controls review (11-21, doc 12jZrjC3MHe7R54S7V7Ktq): the squad
   panel's strip right of the tiles (`ui::SquadFact`, built in
   `draw.rs::squad_facts`): formation, fire, queued orders, loadout (a
   run), tools, flowed on two lines and dropped from the end where short.
   Door has its own icon (`Icon::Door`) on the Build page and its panel.
0d. Look D, shop (11-21): up to six offers on a tall counter are a
   hand of cards centred on it (`start/shop.rs::hand`, `hand_card`);
   more offers, or a short window, keep the shelf rows and tiles. With
   nothing picked the pane shows the planet ahead as a small map
   (`start::Glance`, `menu::glance_of`, kept for the last planet asked).
0e. Exit test 2 pass (11-21, Direction's ask): planets 1 to 3 filmed
   with the run bot at zoom 6 and 12 (`centre=squad,12` follows the
   squad at zoom 12). Ranked list sent to Direction. Fixed: a shot crossing
   its own squad is dimmed (#671, `IN_SQUAD`, `IN_SQUAD_DIM` in `draw.rs`).
   A2's view side: with #670 (crater cells shut to walkers) a hit leaves a
   dark charred notch with the engine's embers that closes in about 1 s;
   no extra drawing. Hits over a full crystal: since #670 little slime
   stays on a crystal under fire; an ember on the faces from the crater
   field was tried and dropped (orange or brown discs that read as stamps).
   A thick raid body: measured, not clipped (under 1.2% of pixels over 235
   at zoom 6), left. The wanderer's flat slab (Enemy's #676 is its flinch,
   the engine side): `cell_height`'s saturating curve flattened every rise
   past about 1.5, so a packed mini-boss (0.6 to 2 members a cell) was one
   even slab; `Lump::pack` (`LUMP_PACK` 2.0 over `LUMP_PACK_N` 0.5 to 2.2
   members a cell, not the fruit) is now added after the curve, as set
   slime's rise is, and it shows folds. A mini-boss on a crystal is drawn
   over it (`LUMP_ON_GEM` 0.9, its share in the material's third word,
   `lump_on`). A lump's strays in a thin sheet drew a flat skin band
   stepped by the cell along its rim (run 1:3, `boss=85,310,85`, 95 s): the
   fruit's fade by its members' cover now holds for every lump. Also open: a tan patch with cell-stepped edges over planet
   3's strikers (run 1:3, 101 s on c05df943; not seen on main since #670);
   the fallen: inked and rim-lit as the living are (`soldier`'s dead
   branch; size kept, a body lying down is that long; its tile is still
   sprite A's, a gen-AI fallen tile would match the skins). Runs are
   repeatable only with identical `at=` lists (a different frame list
   changes the game).
0f. Look C on planets 1 to 3 (11-21, Direction's next): filmed at the
   landing and 3:00, zoom 6 and 12, run 1, `hand=strat:bot`. Planets 1
   (meadow) and 3 (fen) were the same dark slate at play zoom; their soil
   tints (`biome_tint`) are now an umber loam and an olive mud at the same
   value. Still to look at: planet 1 at 3:00 is mostly grey sand ripples
   and blue channels (its soil kinds, not its plain soil).
1. Look B: every ladder slime has its own look (11-21: Drifter sheet,
   Sprawler threads, Trunk cords #590, Swarmer swell #593, Sporer seeds
   #618, Sleeper crust #597, Grudge scars #605). The Drifter's is done (#526). The Trunk's look stays its amber
   walls and packed body until a slime rule gives it flow; then the thick body's veins
   and flow; iterate the Sprawler's dashes on what the owner says in play
   (11-21: recoloured to a deeper amber, `THREAD_RGB`, so they no longer
   read as the shots' gold tracers; shorter, fatter dashes tried first
   and looked the same, since they were already short at zoom 6).
   Tried and not kept (`Reports/dead-ends.md`, 11-19): the Trunk's film
   along each walker's way, and a smooth droplet for the Drifter (blurry at
   zoom 6). The Trunk's body has no flow or tubes to draw (headings every
   which way, the trail flat even at `knee=60`, the shared food a smooth
   pool round each crystal): Direction parked its veins for Milestone 2
   (11-19).
2. The rest of Look A: film the squad's spacing when Squad lands it; a
   hit's lasting hole would be a slime rule (Enemy's) if the owner wants
   one.
3. Look C, rest: buildings cast their own silhouette (11-21,
   `BUILD_CAST`, `BUILD_SHADOW`; the pump's rig stays flat, a platform);
   traits for
   planets 4 to 8 after Milestone 1 (parked: more planet polish).
4. A landing, a win and a loss that happen in the picture: done 11-20
   (the landing, and the end's beat).
5. Picks done 11-19: the fen moat deleted; the hunter stays violet
   (filmed on planet 8, bright and glossy over its dark purple plants,
   framed by the gold it forms in); the fort walls' tops smooth
   (`SET_SOFT`, #517); soldiers dressed by Armour (above).
6. Soldier looks: a design per gun if the owner asks.

**Helpers** (11-19, the owner offered them): a film runner thread (builds
and films on its own machine; send it exact commands, it pushes the output
to its branch and sends back the log lines asked for) and the Experiments
builder (#509). To save tokens (owner, 11-19 04:17Z): look at crops at
about a third of the size, one 2 x 2 sheet for motion, single log lines.

**Reviews sent** (11-18, through the coordinator): Squad and arsenal's
Provoke and Still (#448) and Enemy's amber set slime (#451), both fine to
land. Owed from them to the look list: a stilled or provoked body has no
look of its own (A5, done), and burning slabs draw as cell-sized squares
at zoom 12 (A6, checked: not so now). Enemy's Trunk fort (#473): fine to land; its flat walls led to
the raised walls above.

**Steady bottom bar (11-20, helper thread "Keep the HUD layout steady",
branch `claude/project-thread-v4utuv`).** Scott: the actions shrank as
squads or gun cards grew. `Hud::bar_fit` now reads only the room and the
widest gun (`Loadout::widest`, filled in `draw.rs`): the command card's
labels depend on the window and UI size alone (`SEL_FLOOR` 270,
`GUN_FLOOR` a rifle's bare strip); the gun strip sheds name, then Swap,
then scales its cards; squad tiles shrink inside the selection. Stubs for
empty slots are gone. Top bar numbers are measured at their widest digits
(`steady_w`). Test: `the_command_card_and_gun_strip_hold_still`. Stills:
`Reports/pr-stills/steady-hud-{before,after}.jpg`. Film hand used (not
committed): `split:N:SLOTS:CARDS` in `hands.rs`, buys 3N+2 soldiers and
splits the biggest squad until N (the game stops at 9 here).

**Worth knowing.**

- `LARDER_VIEW_WGSL=path` swaps the view shader at run time, in the game
  and in the tests, so a look can be tried without a rebuild, two films
  of one build are the same game, and a test can be run against a shader
  planted wrong.
- Films on llvmpipe: 1280 x 800 at 30 frames a game second, 180 frames,
  is about 3 minutes with four films side by side on four cores
  (`raw/film.sh` in either report). For "how much of the picture a sign
  changes", film the same game with the sign compiled out and compare
  frame for frame (`raw/make_page.py` in the lure report).
- The bench for frame cost takes 60 to 90 s a run, and two runs of one
  build differ by 10 to 20% in every pass: take three runs a side, in turn.
- A Mind status is read for the look from the engine's `news` (Enemy,
  11-18): one word a walker slot at `mind_at() + k`, kind in the top three
  bits, the step it ends in the low 29 (`View::set_minds`). A per-cell
  count (the pattern is `setcount`) would need a pass from Enemy.
- The view's `V` struct has two spare words, in its last row (since
  11-19; `mind_at` and `mind_fade` took the old haze strengths' two).
- The owner asked (11-18 03:05Z) whether any green should show in the
  flinch look, since he saw none, and said "Overall it is better". None
  is drawn; Direction recorded it as a question, not a ruling.

## The brief (the plan of 2026-11-17)

Model and effort: Fable, extra high. Read `00-all-lanes.md` in this folder
first.

## Your job

You are the art director Scott asked for on 11-14 ("I want another thread
to review all graphics in general and mange the current graphics work and
start new work where it sees issues. We need to polish this game up"), and
you own what the player sees that is not a rule: the look shader
`src/world/view.wgsl`, `marks.rs`, `sprites/`, `ui.rs`, `start.rs`,
`start/`, the window's `menu.rs` and `draw.rs`, and the style guide in
`wiki/looks/`. On 11-17 he called the visuals "an important factor". For
Milestone 1 your target is exit test 2: the fight looks good in motion at
zoom 6 to 12 on his PC.

The style guide `wiki/looks/art-direction.md` is good and stays: living
light on dark ground, the picture is the data, one hue a role, sharp at
every zoom. Every pixel still comes from a field or a game state.

## The order of look work (Scott, 11-17 17:39Z)

"we should explore all your suggestions, priority in the order that you
listed A->B->C->D". A is Milestone 1's look test. B starts once A passes
his eye, whichever milestone that falls in, and C and D follow the same
way.

- **A. The fight round the squad.** What the planning thread saw in
  frames at zoom 6 and 14 (software renderer, stills only, so check in
  motion): the flinch field's haze draws as a lime wash in cell-sized
  blobs over ground and slime alike, and is the largest thing on screen
  where the player aims. With `flinch=0` the same frame is clean orange
  on dark. Tracers are thin dotted lines. Flung droplets are outlined
  shapes in a different style from the slime. At 42 soldiers the squad is
  one overlapping pile.
  Do: draw the flinch as a change in the slime's own colour, only where
  there is slime (the haze is in `view.wgsl`, `shaded`; history in
  `Reports/alarm-look-2026-11-15/`). Make a shot a short bright streak the
  eye can follow, and a hit the slime's own reaction: the hole it opens
  and the walkers it flings. Draw droplets in the slime's material. Space
  the squad so 40 soldiers can be counted; sprite A stays (Scott's pick).
  Every effect no bigger than its damage (his 11-14 ruling).
- **B. The slime itself.** Veins and flow inside the thick body, loose
  specks that read as parts of one body and not as glowing pebbles, and a
  look for the origin when Enemy builds it.
- **C. Planets and terrain.** Stronger grounding (shadows exist but are
  faint at play zoom), materials for rock and spent crystals, which are
  flat grey today, and one visual trait per planet that only it has.
- **D. Menus, shop and screens.** A landing, a win and a loss that happen
  in the picture, then the shop and menus. Judge the shop closely first;
  the planning thread did not.

## First jobs, in order

1. **The pages that tell Scott what a build holds**, with Engine and
   tools, who supply the data: an Experiments tab on the Options page
   drawn from the switch list, a "what is new since you last played" page
   and a "things to try" list on the start menu, the build number on the
   menu, and a small HUD mark when any switch is off its default.
2. **Look A**, starting with the flinch haze.
3. **Keep one ranked list of look jobs** in `wiki/looks/art-direction.md`
   and review every other lane's visible change against the guide.
4. **Win and lose screens** that show the planet's numbers.
5. **Pending picks that are now yours to decide**: the set slime's look
   (glaze or amber), the haze strength, the mini-boss colours. Delete the
   fen moat A/B's unused side: Scott could not see the difference (done
   11-19).

## How a look is judged

In motion, at zoom 6 and 12, never from stills alone. Each look change
carries a before and after clip of 5 to 10 seconds on an Artifact page
and one line in the game's "what is new" list. Small choices are yours and
Scott vetoes in play. Keep a blind A/B for a choice that sets the whole
art direction. Quote the frame cost on the software GPU as before and
after; GTX 1070 timings go in one batch before the milestone check.

- 2026-11-30: selected wall outlined (draw.rs, near "The building selected"), hover outline for the building a click would pick. Next: Tab/re-click cycling for overlapping walls (not built).

**2026-11-30 20:45Z, stone fix.** `ter_pack` in `view.wgsl` lost rock when
#996 put a statement between its `if (kind == ROCK)` and the wall branch
(rock fell to `else { return 0u; }`). Fixed on branch
`claude/project-thread-d13vh0`; `Reports/stone-looks-like-ground-2026-11-30/`.
Keep that chain unbroken when adding per-kind packing.

**12-04, the gun panel's foot bars** (owner 20:39Z, thread "Add shield bar and heat label"): `Hud::foot_bars` draws each bar after a word (`FOOT_HEAT` "Gun heat", `FOOT_SHIELD` "Shield"); the heat strip is the free `heat_strip`. `Loadout::shield` (`ShieldGauge`: up and charge, or the cooldown's wait of its full) adds a row (`FOOT_ROW`) under the heat, filled by `draw.rs` from `Squad::shield` once a shield level is owned.
12-05: the foot bars are `FOOT_BAR` 14 thick (4, then 9 at 06:44Z "at least 2x", 14 at 08:43Z "Yes thicker"), rows `FOOT_ROW` 18 apart, words at 12.5; the strip grows to fit, 96 of the panel's 105 with both.
