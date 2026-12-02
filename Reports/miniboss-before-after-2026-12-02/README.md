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

Without the per-kind move keys (`boss_pounce_every`, `boss_roll_every`,
`boss_burrow`) planet 1's defaults leave those moves off, and the bosses
only walk in.
