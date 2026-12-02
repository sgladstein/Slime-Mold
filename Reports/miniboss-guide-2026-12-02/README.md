# Mini-boss field guide (2026-12-02)

The owner, 12-02 13:55Z: a report with one section per mini-boss, two to
three clips each at a reasonable frame rate (the old page's clips were
stills every half second), a general description and abilities/stats.

Page: `index.html` (https://claude.ai/artifact/SDdLUQMKDF6Zy5JkXUkGRd),
built by `gen.py` from the boss text in it and the captions in `clips.json`.

Clips: every game step (15 a second), real time, 800 px, H.264 at CRF 31.
- `rig.sh NAME KIND ZOOM AT`: one film; env `RUN` (default 1795106014:4),
  `HAND`, `FIRST`, `EXTRA`, `FOLLOW` (empty for a fixed `CENTRE=X,Y,Z`).
- `dense.sh NAME KIND ZOOM T0 T1`: every step from T0 to T1 with the
  planet-4 boss keys in `keys.txt`; deletes the whole-map pictures as it
  goes (about 1.1 MB a frame pair otherwise).
- `clip.py DIR T0 T1 OUT [W]`: the frames in [T0, T1] to an mp4 at 15 fps.

Rig: `RUN=1795038793:1` (planet 1's map), greedy hand, `boss_first=15`,
planet 4's grade, armour, ward, bite, pace and move keys. On main at
86e50b6d7 a greedy squad on a bare run planet 2 (1795106014:2) is wiped by
29 s and planet 4 by 20 s, so the planet-2 rigs of the look page no longer
film. The Siphon: `RUN=1795106014:1 HAND=pumps FIRST=40 EXTRA=set=boss_every=25`.

A different frame list or camera can change the game (the Burrower's
seed broke at 29 s in `b12` but rose at 33 s in `b6`); the Pouncer's,
Roller's, Mortar's and Siphon's events matched across their runs.

Found while filming, sent to the behaviour thread: the Mortar's shells
landed a median 96 to 139 units from their target (log `shell t` lines),
flying over the slime's own body (fixed by #1107; the Mortar clips are
re-filmed on main at 09d029607, where the shell thrown at 37 s lands
round the squad, median 23 from its target at 43 s); the Burrower's seed sheds walkers as
it races (405 to 6 in five seconds) and can break on its own.
