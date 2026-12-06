# Kills stick: why cleared ground filled again (2026-12-06)

Enemy lane, thread "Slime retakes cleared crystals". Scott, 12-06 06:12Z,
after giving up on planet 1 at 17:09 (build 4847:5bb39d4, dread in):

> I can kill the slime easily, but the slime just floats constantly across
> the whole map, even after I kill all the slime off one crystal they are
> immediately back. We have gone from just the end of the game feeling like
> a bit of clean up to most of the game having the same feeling clearing
> out area after area and then by the time i finish the next to original
> all have slime again

## What his log shows

His log (`play-logs/sent/2026-12-06T05-50-24Z-planet-1-...txt` on his PC):
landed 15,581, killed 111,692 by 17:09 (7.2 times its landing), 1,363 left.
The slime fell to 35% of its landing at 6:26 and stayed between 1,100 and
6,400 for the last 10:43. From 6:26 to the end it bore **52,300 while he
killed 55,300**. A planet ends only when the last walker dies
(`turn.rs` `check_end`, `End::MouldWiped`).

**The births follow the kills, second by second** (6:26 to the end):

| Kills that second | Seconds | Killed a second | Born a second |
|---|---|---|---|
| under 10 | 190 | 2.8 | 25.8 |
| 10-49 | 202 | 25.9 | 44.1 |
| 50-149 | 116 | 86.3 | 95.8 |
| 150 or more | 102 | 351.9 | 233.1 |

**It has grown across his games** (`raw/rebirth.sh`): the share of the
slime killed in a second of 50 or more kills that was born again in that
same second.

| Game (planet 1) | Build | Length | Killed | Reborn same second | Seconds of 50+ kills |
|---|---|---|---|---|---|
| 11-30 22:30 | 4110:9fb6c7c | 3:34 | 17,316 | 32% | 40 |
| 12-03 04:08 | 4522:ced0641 | 7:11 | 31,809 | 43% | 109 |
| 12-04 05:22 | 4592:fd9d0ff | 11:19 | 45,885 | 34% | 157 |
| 12-04 16:05 | 4655:59de914 | 10:58 | 61,741 | 59% | 260 |
| 12-06 05:50 | 4847:5bb39d4 | 17:09, gave up | 111,692 | 66% | 400 |

In the 12-03 and 12-04 morning games the slime sat packed on one or two big
crystals and most small ones stayed empty once cleared; tonight it held
every crystal thinly (at 16:50, 9 of 11 had 2-212 cells of slime; from
10:00 on, 1,200-4,300 walkers took 96-161 of the log map's 522 squares,
`raw/spread.py`). A walker budding
needs a free cell beside it, so a thin slime has more parents that can.

**Dread held where he fought** (`raw/crystals-12-06.txt`, cover every 10 s,
`*` = squad within gun range): crystal 0 (the biggest) cleared at 3:40 kept
0-3 cells until 7:00 bar one touch of 38; crystal 6 cleared at 2:10 stayed
empty to 3:50. Both came back after raids on his pumps there (`raid` lines
at 3:05, 6:54, 10:07, 12:48; pumps lost at 3:58, 7:10, 10:22, 13:08).
Crystal 2 came back 20-40 s after he left it (11:20 and 13:30).

## The cause

The pace (`Rules::ceiling_pace` 0.5%, his 11-29 card "Both: cuts stick,
max to 3x": "the slime grows at most half a percent of its walkers a
second") was built as a cap on the living count, set once a game second by
`time_ceiling`. The engine's `breed` lets a parent bud while the living are
under the cap, each ready parent with chance room / ready. A walker the
squad kills inside the second lowers the living and makes room again, and
that room goes to every ready parent on the map. With the food springs (on
since 12-01) a small slime is fed far over its upkeep, so most walkers are
ready. A single cut stuck (11-29's test); a squad that kills every second
did not.

## The fix: kills stick

`Rules::kills_stick` (1, on): `time_ceiling` gives the world the second's
room, cap minus living, as an allowance (`World::set_birth_allowance`).
The GPU world sets `Settings::born_cap` to its running total of births
(`wstat[16]`, as last read) plus the allowance; `breed` stops at it and
shares out what is left of it as it shares the cap's room. So the births
of a second are at most the room it began with, whatever dies in it. Left
alone the slime grows exactly as before. `set=kills_stick=0` gives the old
births.

Engine test `a_kill_frees_no_birth_elsewhere` (race world, 4,000 walkers,
a twentieth culled each second for 3 s): 61 born with it, 465 without;
4,039 to 3,521 against 4,039 to 3,903.

## Replays of his game

`raw/replay.sh` (his play log's commands on the software GPU,
`raw/replay-*.txt`). The replay of today's births matches his game to 3:30
(14,500 against 15,100) and then drifts: its squad fell to 3 at 4:00 (his
had 10).

| Game second | His game | Today's births | Kills stick | Kills stick, pace 1% |
|---|---|---|---|---|
| 1:00 | 18,583 | 18,488 | 17,333 | 20,095 |
| 2:00 | 14,598 | 14,647 | 10,786 | 14,521 |
| 3:00 | 15,428 | 14,996 | 7,641 | 15,544 |
| 3:30 | 15,104 | 14,500 | 5,995 | 14,688 |
| 5:00 | 16,417 | (drifted) | 4,846 | (drifted) |
| 7:00 | 5,113 | | 553 | |

Killed by 3:30: 26,355 today, 19,857 with kills stick, 26,224 at pace 1%.
With kills stick his own moves left 553 walkers at 7:00 and 128 at 7:30;
the drifted commands never found the last 13-140 after that (the replay
ends at 17:09 with 38).

At a pace of 1% with kills stick the slime is as big as today's through
the first 3:30: the room a second (1% of 15,000, 150) covers most of a
midgame fight's kills. Once it is small the room is small too (13 a second
at 1,300), which is where today's slime refilled 80-100 a second.

## Tail test: the end of a planet

`raw/tail.sh` on his map (rock bands, as he played it): the greedy bot's
squad plays, and at 2:30 nine walkers in ten are culled at random
(`LARDER_CULL=150:0.9`), which leaves a thin slime on every crystal as his
last ten minutes had; then the squad hunts it (27 soldiers at the cut, 51 by
7:30). One seed each arm (`raw/tail-*.txt`).

| | Today's births | Kills stick | Kills stick, pace 1% |
|---|---|---|---|
| Left after the cut (2:40) | 1,982 | 1,441 | 1,761 |
| 4:00 | 2,947 | 901 | 1,911 |
| 5:00 | 3,380 | 25 | 1,136 |
| 6:00 | 3,873 | 13 | 1,603 |
| 7:30 | 3,454 | won at 6:54 | 831 |
| Killed after the cut | 10,375 | 1,640 | 4,986 |

Today's slime grew back from a tenth while the squad killed ten thousand of
it; with kills stick it was down to a remnant of 25 in 2:20 and the planet
won 4:24 after the cut. At a pace of 1% it shrank, slowly: half in 5 min
against a squad of 30-51.

## Files

- `raw/rebirth.sh`: the rebirth share and the tail's births and kills from
  a play log.
- `raw/tl.py`: each crystal's cover and flags every 10 s with the squad's
  place (`crystals-12-06.txt` is his game).
- `raw/spread.py`: the share of the slime off its crystals and the squares
  it occupies, from the log's `slime` maps.
- `raw/replay.sh`, `raw/replay-*.txt`: the replays (game second, slime,
  soldiers, killed).
