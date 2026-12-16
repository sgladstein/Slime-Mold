# Phase 3, the Swarmer's front (12-11)

The Slime fights lane, roadmap phase 3 (a front per slime), the fourth
slime; lane backlog item 3. The Swarmer plays the run's steps 5 and 6 (step
N plays the slime nearest the run's curve there). Its card: "Its surges
charge you from far off. Cut it to a quarter and all of it comes." The
roadmap's line for its front: "the call carries far, so holders fire from
far off".

**Landed:** `Rules::front` 60 in `SWARMER_RULES`, the Drifter's muster with
the Swarmer's own keys as they were: it attacks from its body in place of
the raid timer, and the last stand stays. The Dozer, which shared its rules,
keeps the raids (`DOZER_RULES`).

## Today

Main `a94400ba4`, step 5, the run bot without its opening look-ahead, 300 s:
raids on the timer take 2-4 pumps a game, a soldier or two falls (surges,
hunted pieces), the squad grows past 20, no map is won or lost by 5:00, and
the slime holds 54-61k walkers.

## The lab (#1321, never merged)

Branch `claude/swarmer-front-lab-1797008326`. Arms on GitHub, 8 maps a step
(seeds 1, 2, 3, 1796057728, 4, 5, 6, 1796057729) x 300 s, the plan without
its opening look-ahead on every arm (#1316's look-ahead costs minutes a game
second on the runners). Reader `research/slime-model/swarm_read.py`;
predictions and scores in `research/slime-model/predictions.md` (12-11).
Soldiers fell are summed over the 8 maps (paired against today by seed:
more / fewer / tie).

| step | arm | soldiers fell | maps lost | waves (maps) | first wave | median wave | pumps lost | slime 2:00 |
|---|---|---|---|---|---|---|---|---|
| 5 | today (raids) | 25 | 0 | 0 (23 raids) | - | - | 10 | 1 |
| 5 | **front 60** | **20** (3/2/3) | 0 | 17 (8) | 1:03, then 2:31-2:49 | 3,871 | 17 | 1.00x |
| 5 | front 30, x6 charge | 110 (7/1/0) | 5 | 22 (7) | 0:47-1:15 | 4,243 | 8 | 1.01x |
| 5 | that, cells ripe at 0.6 | 106 (6/0/2) | 6 | 21 (8) | 0:35-1:35 | 241 | 13 | 1.18x |
| 5 | front 60, hold 35 past sight, x6 | 61 (4/2/2) | 1 | 16 (8) | as front 60 | 3,105 | 17 | 1.00x |
| 6 | today (raids) | 15 | 0 | 0 (24 raids) | - | - | 12 | 1 |
| 6 | **front 60** | **21** (3/2/3) | 0 | 17 (8) | 1:46, then 2:37-2:45 | 3,807 | 12 | 0.99x |
| 6 | front 60, hold 35 past sight, x6 | 70 (6/1/1) | 1 | 11 (8) | 1:10, then 2:36-2:45 | 5,374 | 17 | 1.00x |

The land line (written before batch 1): waves on 6 or more maps, the first
at 0:45 or later; soldiers fell 0.75-1.5x today's, or within 8; maps lost
within one; the slime at 2:00 0.8x or more. Front 60 meets it on both
steps. The far charge, the card's words taken literally, does not: at x6
from 35 cells past sight a wave lands whole where the x4 one is shot thin.
A gentler far charge (x4 from far, or x6 from near) is open in the lane's
handoff.

## Film

Step 5 seed 1 (local, software GPU; the wave at 2:44 is 5-6.6k walkers):
`swarmer-front-all.mp4` (the whole map, 2:30-3:00, front 60 on the left and
the far hold on the right: the wave glows pink and streams across the map
from the far side) and `swarmer-front-near.mp4` (zoom 6, 2:36-3:02, the
wave reaching the squad and shot down). The tell is the Look lane's front
glow on lunging walkers; the counter is a kill zone (turrets and walls),
today's buys.

## The far hold (12-16, lab #1386)

Since 12-16 the Swarmer's holders mass 35 dish cells past the guns' reach
(`hold_margin` 35 in `SWARMER_KEYS`, 10 before) and run in at the usual x4.
Lab #1386, the run bot without its opening look-ahead, 300 s a map: step 5
x 16 maps fell 54 -> 87 (maps lost 0 -> 1), then 34 -> 33; step 6 x 8 maps
40 -> 42 (1 lost each). Today's own 16 step-5 maps fell 88, 54 and 34 in
three runs of one build, so the gap is inside the noise. A x6 charge from
the old margin lost 183 soldiers and 5 maps against 54 and 0.

Film, step 5 seed 12 (local, software GPU, 2:20-2:58, one frame a game
second played at 4 a second): `swarmer-far-all.mp4` and
`swarmer-far-near.mp4` (zoom 6 on the squad), today on the left and the
far hold on the right; the big wave (about 8,800-9,800 walkers) goes at
2:29 today and 2:39 with the far hold. `far-wave-155-160-164s.jpg`: the far
hold's wave at 2:35, 2:40 and 2:44, pink streams leaving the bodies on the
right for the squad off the left edge.
