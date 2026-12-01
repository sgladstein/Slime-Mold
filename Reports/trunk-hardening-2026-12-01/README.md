# The Trunk's hardening: review and the spring (2026-12-01)

Thread "Revise or drop slime hardening". Scott, 01:54Z: "Slime hardening is
not a good strategy for the slime. It should either be revised or
dropped"; 01:56Z: "It makes the slime freeze which means i can just kill it
with no threat of attacking me". Review doc:
[Trunk hardening review](https://claude.ai/artifact/9X819yR5SQJLxJmrhe37Ak).
His pick on the card, 02:58Z: **"Sets then springs, rings raid"** (turned
down: the spring alone, and dropping hardening).

## What hardening was

The Trunk's trait on planet 3 since 11-17 (`run.rs` `TRUNK_KEYS`,
`TRUNK_RULES`): a walker on crust where it was hurt sets (stops, does not
move, eat, breed or charge, takes 3 blows) until the scar fades about a
minute after the fire stops; slime on a ring round each held crystal sets
with no shot and stays set (`fort`); five set walkers round a cell make it
a wall to soldiers (`set_block`).

## Before (setting on against off)

Scott's six planet 3 logs since 11-22 (the `play-logs` branch) lost 2, 0,
1, 0, 2 and 28 soldiers; on 11-28 he won at 6:22 with 4-8 soldiers, losing
none. His planet 2 games those days lost 15, 9, 84 and 63.

The gun lab's arena, `gunlab=3:SEED:240 deck= arena=40` (40 rifles walking
into planet 3's slime, the game's own aim), off arm `setting=0
set=set_block=0 set=fort=0`; set counts from a local print of
`World::set_cells` each 30 s (not committed). Raw lines: `raw/b_*.txt`.

| Seed | Set at peak (share of slime) | Kills on / off | Health lost on / off | Result on / off |
|---|---|---|---|---|
| 1 | 2,861 (22%) | 20,553 / 23,604 | 40 / 40 | lost / lost |
| 2 | 3,620 (32%) | 15,239 / 23,495 | 40 / 27 | lost / won |
| 3 | 4,524 (19%) | 19,809 / 18,176 | 11 / 46 | alive at 4:00 / lost |

Seed 3 was the owner's complaint: the set band stood between the squad and
the body, and from 3:30 nothing was killed and nothing bit. A 90 s arena
(12 and 30 rifles, `raw/a_*.txt`) showed a small, mixed effect.

## The spring (built)

Engine.wgsl's `springs` (`set_spring` 8 s, `fort_sortie` 30 dish cells,
in `TRUNK_KEYS`; GPU only). A shot walker holds in amber 8 s, then springs
out as a striker (`DENSE_BIT`, nothing taken in, so the mass readout is
unchanged) that charges the nearest soldier at the strikers' haste (3x, or
`StrikerRules::haste` while the striker pass runs). A ring's set walker
that has held 8 s springs when a soldier is within 30 dish cells; the ring
fills again behind it, and ring walkers bud. The set word carries the fine
step it set at only with the spring on, so the tests that pin today's
setting stand. Test: `set_slime_springs_out_as_strikers`.

After, the same arena (`raw/c_new_*.txt` against `raw/c_old_*.txt`,
`set_spring=0 fort_sortie=0`):

| Seed | Set at peak, spring / before | Health lost, spring / before | Result, spring / before |
|---|---|---|---|
| 1 | 1,619 / 2,861 | 40 / 40 | lost 2:58 / lost 2:59 |
| 2 | 1,381 / 3,620 | 40 / 40 | lost 2:28 / lost 3:36 |
| 3 | 2,707 / 4,524 | 20 / 11 | won 3:36 / alive at 4:00, standoff |

Less of the slime sits in amber, the squad pays for firing into it, and
seed 3's standoff became a fight to the end. Film: run seed 1, planet 3,
the bot with 4,000 food, at zoom 6 (`zoom6-030s.jpg`) and 12 (`zoom12-034s.jpg`: sprung strikers, the small gold teardrops, running at the squad from the amber).
