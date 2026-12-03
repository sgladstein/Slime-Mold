# Mini-boss moves, before and after (2026-12-02)

Page: https://claude.ai/artifact/DvsBJxmk2uqESncCB5wrBG (`index.html`).

Scott's notes of 12-02 15:43Z said the Pouncer, Roller and Burrower all
walked up and surged, the leap's shadow was wrong, the Roller had no arms
and the Burrower vanished and reappeared. The behaviour thread's #1114
changed the moves (leap and splash, whole-body burrow, arms packed into
the members, the Wrecker); the look thread's #1109 and #1116 drew them
(body-shaped leap shadow, buried body as heaved earth, Wrecker magenta).

Before clips are the field guide's (`../miniboss-guide-2026-12-02/`:
`pouncer-3`, `burrower-1`, `roller-2`). After clips are filmed on #1114's
branch with #1116 merged in, every game step (15 fps), run 1795038793:1,
greedy, `boss_first=15 boss_first_sd=0 boss_every=30 boss_grade_lo=0.6
boss_front=30 boss_front_crowd=0.5`:

- `after-pouncer.mp4`: `boss_kind=1 boss_pounce_every=6`, fixed 212,165
  zoom 4, 31 to 38.5 s (crouch 32-33, in the air 34-35, lands 36).
- `after-burrower.mp4`: `boss_kind=3 boss_burrow=3`, same camera, 22 to
  33 s.
- `after-roller.mp4`: `boss_kind=6 boss_roll_every=8`, fixed 236,108
  zoom 9, 29.5 to 33 s (wind-up 30-32).
- `after-wrecker.mp4`: `boss_kind=7 turret=120,140`, fixed 124,136 zoom
  8, 37.5 to 45.5 s (sits at 39, ring at 40, turret falls at 45).

Second round, after Scott's 19:02Z notes (pouncer rounder in the air,
burrower doesn't look underground, roller clip too short, wrecker should
cover the building, no siphon or herald):

- `after-burrower.mp4` (zoom 4, 22 to 34 s) and `after-burrower-z9.mp4`
  (zoom 9, 23 to 31 s): the buried look of #1121 (ground colour, film
  height dropped, `BURY_MOUND` 0.3), filmed with that shader.
- `after-roller.mp4`: fixed 212,160 zoom 5, 29 to 38 s (wind-up 30-31,
  rolls 32-35, reaches the squad at 36).
- `after-pouncer-ball.mp4`: behaviour branch e2ddcf88 (#1122), crouch
  pulls in (spread 1.71 to 1.23), 31 to 37.5 s, cropped 800x600.
- `after-wrecker.mp4` (replaced): #1122's wrecker rings at 40 s and closes
  over the turret by 42; turret dead at 43.
- `after-siphon.mp4`: run 1795106014:1, `hand=pumps boss_first=40
  boss_every=25 boss_siphon=30 boss_siphon_shy=-1`, fixed 362,100 zoom 7,
  50 to 62 s (latches at 54, 267 to 429 members, 40 food a second).
- `after-herald.mp4`: `boss_kind=2 boss_herald_every=6`, fixed 238,162
  zoom 4, 22 to 31 s (surge of 62 members at 25 s).

- `after-herald-feeler.mp4`: behaviour branch 5a20ebf1 (#1122), fixed
  240,125 zoom 5, 34 to 40.5 s (rope 35.5-38, pulls back 39).

Without the per-kind move keys (`boss_pounce_every`, `boss_roll_every`,
`boss_burrow`) planet 1's defaults leave those moves off, and the bosses
only walk in.

Third round, after Scott's 21:28Z and 21:39Z notes (the pouncer should
ball up in the air, not in the crouch; the burrower should truly go under:
take no room, vanish, not be shot), on the behaviour thread's #1132
(branch head 0ad91c5d merged with main, #1129 included):

- `after-burrower.mp4` (fixed 212,165 zoom 4, 21 to 33 s) and
  `after-burrower-z9.mp4` (following, zoom 9, 21 to 32 s): members leave
  their cells while down (`big::LUMP_UNDER`), so no hole; rises at 30 s.
- `after-pouncer-ball.mp4`: `LUMP_HOME` pulls the thrown body in round its
  middle in flight; 31 to 37.5 s, cropped 800x600.
- `after-siege.mp4`: `boss_kind=8 turret=120,140 turret=105,160
  wall=150,112,150,168`, fixed 185,130 zoom 4, 33 to 39.5 s (sits at
  220,102 from 34 s; the 120,140 turret 300 to 246 hp).

Fourth round, after Scott's 23:24Z note (burrower options; pouncer should
ball quickly, less small, full size on landing, stay in frame; the Siege's
shell should clearly go over the wall), on #1132's head ee2fe43 merged with
this branch:

- `bury-option-0.mp4` to `bury-option-3.mp4`: the burrower followed at zoom
  6, 21.5 to 31 s, with view.wgsl `BURY_STYLE` 0 (today's churn and ember
  cracks), 1 (dome: `BURY_RIDGE` height over the lump's centre, no colour),
  2 (split ring: Voronoi cracks and a `BURY_RIM` lip at the lump's edge),
  3 (both). Swapped with `LARDER_VIEW_WGSL`, same run and seconds.
- `after-pouncer-ball.mp4`: fixed 205,170 zoom 5, 33 to 38.5 s; balled by
  34.5, lands about 35.8, full spread by 37; flying beads swell with lift
  (`DROP_LIFT_SWELL`).
- `after-siege.mp4`: fixed 185,130 zoom 5, 34 to 40 s; the shell is drawn
  on a lob from the thrower's centre (main.rs `shell_arc`), thrown about
  35.5, lands 37.5.

Fifth round, after Scott's 03:51Z note (12-03; "wasn't there also a mortar
mini-boss?"), on main ced06411e:

- `after-mortar.mp4`: `boss_kind=5` on the planet-1 rig, camera on the
  squad (centre=squad,5), 39 to 47.5 s, cropped 640x560 at 400,100; sits
  at 224,118 from 39 s, throws at about 40.5 (members 577 to 509) and 44.
- `after-roller-ball.mp4` (fixed 220,165 zoom 4, 29 to 38.5 s, cropped
  640x560 at 340,20) and `after-roller-ball-z9.mp4` (following, zoom 9,
  31.5 to 38 s): `boss_kind=6 boss_roll_every=6`, on main 16b4cab merged
  with the behaviour thread's fdbf05b34 (#1144: ball while rolling, Whip
  phase); this thread's view.wgsl tread bands and rolling hub
  (`TREAD_*`, `ROLL_SPIN` 2) and main.rs `lump_roll`.
