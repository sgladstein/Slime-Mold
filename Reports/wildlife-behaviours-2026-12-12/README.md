# Five more animal behaviours (2026-12-12)

Scott, 2026-12-12 04:03Z: "Brinstorm additional animal behaviors". The
brainstorm (24 ideas, ranked) is a Claude doc:
[More animal behaviours](https://claude.ai/artifact/Es91sovKFjmaprWpdgcA6c).
His card, 04:09Z, "Which animal behaviours should I build next?": **"Top
five together"**. Thread "Make wildlife feel more interactive", branch
`claude/project-thread-bc12og`.

**Answer.** All five are built in `src/world/fauna.rs`, on by default, and
each one was checked to fire in a real game, not only in its unit test.
Like tier A they are still a picture: no rule, bot or replay reads an
animal, so play and replays are unchanged.

| Idea | What you see | How it works |
|---|---|---|
| G1 Life comes back | A calm herd walks back onto ground the slime left a while ago, or to a crystal the squad drained; a ground flock coming down to feed lands there | `back_spots`: squares of 8 cells the slime held 20-300 s ago and has left (no more than 6 loose walkers within 30), drained crystals first (charge at most 3% of the most seen, from `Now::charge`); a calm herd within 110 by passable ground walks there at 3.5 cells a second (`coming_back`), its core only (`herd_core`: members within 40 of its mean) |
| B1 Birds mob a lone piece | A crown flock rises and circles a small piece of slime low, following it, and leaves when it goes, grows into the body, or a soldier comes | `Slime::lone`: knots of 15-120 walkers with no other slime within 15, seen at two looks a second apart; the nearest calm flock of 4+ within 90 circles it (`Circle::mob`), at most 2 at once, each flock once in 90 s |
| G5 Into the shell | A grazer the slime reaches, or one cornered by it (rock, water, the map's edge, slime or soldiers on every line out), pulls head and legs in and sits still until the slime has passed | `Grazer::tucked`, `Drawn::tuck` (the pose is drawn by round 2 looks, `view.wgsl`); in within about 0.4 s, out 1.5-4 s after the slime (3 walkers or more) is 6 cells off, 3 s in at the least |
| G2 Sentinels | In each herd of 3 or more one member stands on a rise at the edge, head up, facing the squad or the slime or sweeping outward; it sees them first and bolts, and the herd goes a beat later | `Herd::sentinel`: passes on every 15-30 s while the herd is calm; sees soldiers and gunfire 1.35 times as far (`SENT_REACH`); its bolt calls the herd off 0.15-0.35 s later |
| X1 The alarm between kinds | Birds put up near a herd make it lift its heads to them; a herd running along a bank scatters the fish; a sentinel's bolt puts up birds near it | `head_calls` (herds within 60 of a frightened flock, 0.4-0.9 s later, heads up 2.5-4.5 s, no bolt), `hooves` (grazers running within 5 of water frighten fish within 16), `bird_calls` (a ground flock within 30, a crown within 20) |

## Checked in a real game

Planet 1, seed 1, the greedy bot, 180 s of game time, `LARDER_WILDLIFE_LOG=1`
(the log's running tally, final code):

| Counted in 180 s | |
|---|---|
| Herds that set off back to ground the slime left | 13 (4 arrived; a walk ends when the ground fills again or the herd takes fright) |
| Ground flocks that landed on it | 1 |
| Flocks that mobbed a lone piece | 9 |
| Grazers that pulled into their shells | 26 |
| Sentinel calls (the sentinel bolts, the herd follows) | 61 |
| Herds that lifted their heads at birds put up near them | 49 |
| Flocks put up by a sentinel's bolt | 14 |
| Fish put off by a herd running on the bank | 0 (planet 1 has no fish; 1 in 21 s on planet 4) |

Planet 4 (fish, fords), same seed: the greedy squad is wiped at 17 s, so
its counts are small: 1 mob, 25 tucks, 10 sentinel calls, 13 heads up, 6
flocks off a sentinel, 0 fish off a herd (an earlier build's run there had
1 in 21 s).

## What the films found

The unit tests passed from the first build; four of the five then did little
or the wrong thing in a real game. Each fix below came from the log and
the per-frame dump (`LARDER_WILDLIFE_DUMP`), not from the tests. The
lesson of tier A holds: check a "sense X" feature against real distances.

- **Shells: specks.** The first game had 94 tucks in 180 s, nearly all from
  single loose walkers (about 9% of the slime's walkers wander alone, all
  over the map). A shell now needs 3 walkers or more at the grazer (26 a
  game).
- **Mobs: knots of loose walkers.** A mob lasted under a second: the "lone
  piece" was a passing knot of specks. Measured from the dumps: a piece
  with nothing within 30 cells was only 2% of looks; within 15, 40%. A piece
  is now 15-120 walkers with nothing else within 15, seen at two looks a
  second apart, and a mob stays 2 s after losing it (0 real pieces, then 9
  mobs a game).
- **Walks back: 1 of 25 arrived.** Three causes: specks wandering onto the
  cleared ground cancelled the walk (now up to 6 walkers on it are allowed,
  and a walk ends only past 20); the herd's mean counted strays grazing
  with other herds 100+ cells away, so herds "walked" from the wrong place
  (now only its core walks, members within 40 of the core's mean); and a
  herd could start trailing the squad mid-walk (not any more). Reach 150 to
  110 cells, pace up to 3.5 cells a second: 4 of 13 arrive.
- **Sentinels** worked as tested; the films show the lookout head-up while
  the herd grazes heads-down, and the herd going about 0.4 s after it.

## Cost

Cloud CPU, not a timing (the 1070 batch is Engine's). Planet 1, seed 1,
greedy, main (56cdb13) and this branch run side by side, `LARDER_WILDLIFE_LOG`'s
"ms a frame mean". A look-mode frame steps 0.5 s of game (15 animal
substeps):

| 0.5 s of game | main | branch |
|---|---|---|
| 0-50 s | 0.93 ms | 1.11 ms |
| 50-100 s | 1.29 ms | 1.29 ms |

At 60 frames a second a frame steps 1/60 s, a thirtieth of that: under
0.01 ms a frame more. The new work runs with each slime read (`lone`,
`mark_slimed`, twice a game second), once a second (`mobbing`), once in
10 s for a herd (`back_spots`), or only near an event.

## Films

Page: [Five new animal habits](https://claude.ai/artifact/HRAokDTditnwHYe3KMcjnV)
(source and clips in `page/`). Seed 1, planet 1, greedy bot, the same game in every film (runs are
deterministic for the same `at=` list). Clips on the page, in `page/`:

| Clip | Where, when | Shows |
|---|---|---|
| `wide-zoom6.mp4` | centre 215,62, zoom 6, 0:14-1:22 | the north grass: mobs, heads up, sentinels, shells, all at once |
| `walk-back-zoom12.mp4` | centre 33,205, zoom 12, 2:16-2:44 | herd 3 walks from 37,217 to 28,196 onto bare cracked ground the slime left |
| `mob-zoom16.mp4` | centre 240,66, zoom 16, 0:12-0:35 | a crown flock circling a lone piece 11-25 cells out |
| `shells-zoom12.mp4` | centre 205,70, zoom 12, 0:56-1:24 | grazers at 180,69 and 194,70 pull in as the slime crosses them, then come out |
| `sentinel-zoom14.mp4` | centre 152,137, zoom 14, 0:36-0:46 (half speed from 0:41) | the sentinel at 151,126 head-up; its alarm at 42.57 s, the herd's at 42.97 s, all running by 43.2 s, birds up |

Command: `larder-world look=DIR run=1:1 mode=squads hand=greedy
screen=800x500 centre=X,Y,ZOOM at=0.5,1,...` (frames every 0.5 s from 0.5,
or the animals start the clip where they were made).

## Not built

Tier B and C of the earlier doc still wait on Scott (the game's rules
reading animals). Of the 24 ideas, the 19 not picked stay in the doc.
