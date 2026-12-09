# Waves that build: phase 1 lab batches (2026-12-09)

Thread "Find what makes slime fights fun", the slime-fight roadmap's phase 1
([roadmap doc](https://claude.ai/artifact/SHcFpGXvM7UDmRzGB7ETLQ)). Its spine:
"the slime attacks when fed with nowhere to grow; attacks what it smells;
hardest where you hurt it". Today's biting front (the Drifter, planet 1,
since #1251) fires once its fed body has filled a muster field, so its
waves come on a fill time of about 150 s and do not build over a game.
Phase 1 asks whether two field rules make them build.

Lab branch `claude/phase1-lab-1796838168` (draft PR #1258, never merged).
Predictions and scores, each written before its run:
`research/slime-model/predictions.md`, 12-09 17:51Z, 18:35Z and 19:32Z.

**In short:** letting the squad's kills feed the muster (A1, dose 6) makes
the slime come back sooner after a beaten wave: on 12 fresh maps about 1.5x
the waves a minute, the bot losing more soldiers on a few maps and no more
games. Pumps drawing the waves (A2) changed little. No rule tried makes the
waves rise over a game, the phase's pass line.

## The arms

- **A1, kills feed the muster** (`muster_dread`, `muster_dread_half`): a
  cell holding any walker lays `muster_lay x dose x d/(d+1)` more muster,
  d the dread the squad's kills left there (`dread_at`, about 20 s). The
  first form, raising only a fed walker's lay, did nothing: kills fall at
  the slime's edge, where no walker is fed. Doses 6 (a1lo) and 20 (a1hi).
- **A2, pumps draw the waves** (`muster_pump` 1.5, `muster_pump_r` 40): a
  fed walker's lay x (1 + 1.5 x its closeness to the nearest pump, within
  40 dish cells).
- **both**: A1 at 20 and A2.
- **A dodging bot** (strategy dial `fdodge=3`): while 500 or more walkers
  lunge anywhere and 300 or more are within 3 gun ranges of the squad, the
  squad walks to the open spot 3 ranges off (of 8) with the least slime.
  The front's centre is no guide: a wave fires across the whole fed body,
  each walker at its own nearest unit, so the centre stays in the body.

Every game is the run bot's plan on planet 1, seeds 1 to 4, to its end
(GitHub's Arms workflow, run 48376287235). The play logs' attack lines go
into the job logs (the artifacts cannot be fetched from the cloud
sessions) and `research/fun/arms_joblog.py` reads them;
[batch2-games.txt](batch2-games.txt) is its output, a row a game.

## Batch 2

Summed over seeds 1 to 4. Games end at 7 to 18 minutes (most are won before
10:00), so the slime at 5:00 stands in for the roadmap's 10:00 line.

| arm | waves (500+) | soldiers fell, seeds 1/2/3/4 | lost | slime at 5:00, mean | games whose second-half gaps are at most 0.6x the first half's |
|---|---|---|---|---|---|
| front (today) | 23 (23) | 46 (7/9/27/3) | 1 | 15,848 | 1 of 4 |
| a1lo (A1 at 6) | 30 (27) | 83 (31/22/28/2) | 2 | 15,993 | 1 of 4 |
| a1hi (A1 at 20) | 23 (18) | 22 (5/8/4/5) | 0 | 14,747 | 2 of 4 |
| a2 (pumps) | 16 (15) | 49 (6/15/28/0) | 0 | 13,698 | 0 of 4 |
| both | 24 (20) | 35 (5/17/7/6) | 0 | 14,390 | 1 of 4 |
| front + dodging bot | 9 (9) | 43 (3/18/21/1) | 1 | 14,377 | 0 of 4 |
| both + dodging bot | 21 (19) | 36 (5/20/11/0) | 1 | 16,692 | 0 of 4 |

Every first wave came at 2:22 to 2:53. Games are the same in every arm up
to the first wave (same slime at 2:30 by seed).

What it says:

1. **A1 at dose 6 makes a few more waves, not a build-up.** A wave the
   guns shoot down leaves its dead, and the dread adds to the next muster:
   about a quarter more waves a minute of game (0.68 against 0.54), the
   median gap after the first 56 s against 72 s. The first comeback was
   sooner on 2 of 4 maps (33 s against 72, 82 against 145) and the same on
   the other 2. Today's front's later gaps are short too: only its first
   fill takes ~150 s. The bot lost 83 soldiers against 46 (31 against 7
   and 22 against 9 on seeds 1 and 2) and two games against one; four
   seeds are too few to call it (higher on 3 of 4, sign test p 0.63).
2. **The dose sets its character.** At 20 the dread fires lunges before
   the body is full: more, smaller waves (a few under 500) that the guns
   take. Fewer soldiers fell (22) and every game was won sooner than
   today's.
3. **Pumps drawing waves changed little** on planet 1's bot games.
4. **The phase's pass line (waves speeding up late) is not met** in most
   games, by any arm. Short won games hold 3 to 7 waves, too few to split
   in halves. Today's front already speeds up late in a long game the slime
   is winning (seed 3: 150 s, then 10 to 113 s), because the fed body
   grows. Neither rule makes waves rise over a game.
5. **A wave can be answered by stepping off**, but not safely: the dodging
   bot lost fewer soldiers on 3 of 4 maps and was wiped at 3:05 on the
   fourth; walking away leaves the pumps to the slime.

## Confirmation on 12 fresh maps

Run 48387230092: today's front against A1 at dose 6 only, planet 1 seeds 5
to 16 (not used to pick the dose), paired by seed;
[confirm-games.txt](confirm-games.txt) a row a game. Prediction written
before it (12-09 19:32Z).

| | today's front | A1 at dose 6 |
|---|---|---|
| waves a minute of game | 0.30 | 0.46 (1.49x) |
| gaps after the first wave, median | 145 s | 85 s |
| first comeback, against today's | | sooner on 6 maps, same on 5, later on none |
| soldiers fell, summed | 43 | 70 (higher on 5 maps, lower on 2, tied on 5; sign test p 0.45) |
| games lost | 1 (seed 14) | 1 (the same game) |
| games with second-half gaps at most 0.6x the first's | 0 of 12 | 1 of 12 |
| game length, mean | 7:23 | 7:53 |

It holds: with kills feeding the muster, the gap between waves follows how
much the squad has just killed, not only the muster's ~150 s fill, so the
slime comes back sooner after a fight and throws about half again as many
waves. The bot loses more soldiers on a few maps (seeds 9, 15, 16) and no
more games. Neither arm makes waves rise over a game.

## Film: map 2, today's front beside A1 at dose 6

[seed2-front-vs-a1lo.mp4](seed2-front-vs-a1lo.mp4) (whole map, 2:48 to
5:05, a game second a frame at 6 frames a second) and
[seed2-comeback.jpg](seed2-comeback.jpg) (3:32, 3:40, 3:52, 4:00). Planet
1, seed 2, the run bot, filmed in the cloud. Both games are the same to the
first wave (2:53, 3,779 lunging). With A1 the slime on the northern crystal
comes down on the squad at 3:37 (1,325 lunging, one soldier killed); today's
front sends its second wave at 3:52 (2,838), toward the squad's northern
group. On this map today's front also came back early, so the film shows
how a comeback reads more than how the two differ. The cloud's software
GPU does not repeat GitHub's runners exactly (there, today's front waited
145 s on this seed).

## Batch 1

Run 48366737024, arms front, a1 (first form, dose 2), a2, both: mostly
unscorable. The play logs were in the artifacts, which cannot be fetched,
so no wave was read. Scored as such in the predictions file.

## Found on the way

The front's centre (`FrontNow::at`) was scaled twice, so on planet 1 a
wave's centre read off the map: a beaten wave's core fell there, and the
play log's `front` line and `by=front:` distances were wrong. Fixed in
#1259.
