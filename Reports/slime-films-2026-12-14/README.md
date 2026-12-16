# Every slime, one fight each (2026-12-14)

Direction's ask for the Dec 22 holiday notes (NOW.md week 2): films of
every slime, Drifter to Dozer, at zoom 6 and 12, one fight each. Page:
https://claude.ai/artifact/2Ao6HzYMCeux1ZWBJnPRuz (`index.html` here; its
clips are on the branch `look-films-out`, `out/`, and the full games in the
films run's artifacts, too big for this repo).

**How.** One league game per slime on its first step of twelve (1
Drifter, 2 Sprawler, 3 Trunk, 5 Swarmer, 7 Sporer, 9 Sleeper, 10 Grudge,
12 Dozer), run seeds 1 and 2, Fair, the run bot's plan, 240 game seconds,
on GitHub's software GPU (main at 18406a3). `LARDER_CLIP=DIR` (branch
`claude/look-slime-films`, `league.rs`) draws the near view on the squad
at each of `LARDER_CLIP_ZOOMS` every game step and streams it into
ffmpeg, so a clip plays at game speed. `slime-films.yml` (16 jobs, 25 to
121 minutes each; the Dozer's seed 2 the longest) prints each game's play
log attack lines; the windows were picked from those and cut by
`slime-cuts.yml`, which pushes them to `look-films-out` (artifacts can't be
fetched from a cloud session; git can).

| Slime | Step, seed | Window | What happens |
|---|---|---|---|
| Drifter | 1, 1 | 2:18-2:55 | first wave lunges 2:37; four pumps fall 2:12-2:45 |
| Sprawler | 2, 1 | 2:32-2:57 | the front bites the last soldiers; squad gone 2:57 |
| Trunk | 3, 1 | 0:16-0:45 | first front 0:26; squad burns the edge back |
| Swarmer | 5, 1 | 1:28-1:58 | a 330 mini-boss breaks on the guns at 1:57; little slime in the near view |
| Sporer | 7, 1 | 0:56-1:20 | a Sapper surfaces in the squad 1:05, bites 12 by 1:12 |
| Sleeper | 9, 1 | 2:46-3:12 | a Hunter of 177 pounces 2:54 and is cut down |
| Grudge | 10, 2 | 0:48-1:08 | a Sapper surfaces under the squad 0:57, one soldier lost |
| Dozer | 12, 2 | 1:45-2:08 | a Hunter of 450 worn to about 100 at the squad's crystal |

**What the films show for the look lane.** The near view follows the
squad, so a fight whose slime stands back (the Swarmer's) shows mostly
gunfire. Mini-bosses (Sapper, Hunter, wanderer) make most of the later
slimes' fights in the first four minutes; the slimes' own fronts show on
the Drifter, Sprawler and Trunk.

**Refilmed Dec 16** (main at d275fa9, run 49862787519 and 49865434906): the
three fronts that changed after Dec 14, first on the page. The Swarmer's far
front (#1386, step 5 seed 1, 2:30-3:20), the Sporer's new front (#1395,
step 7 seed 1, 1:32-2:02) and the Grudge's slow pink stream (#1393, step 10
seed 2, 2:40-3:10). Each front's glow is visible at zoom 6 before it
reaches the squad: the Swarmer's and the Grudge's pale pink, the Sporer's a
pale beaded edge on its coral body. At zoom 12 the near view, which follows
the squad, holds the front only in its last seconds. Judged: no new tell
needed for these three.
