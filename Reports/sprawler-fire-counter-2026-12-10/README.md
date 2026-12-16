# Planet 2's fire advice, and the Hard economy trap (2026-12-10/11)

Squad and arsenal lane, thread "Grow the squad and arsenal", jobs 1 and 2
of its brief (`/mnt/project-files/lane-briefs/2026-12-10/squad-and-arsenal.md`).
Batches on GitHub's runners through draft PR #1274 (`scripts/arms-queue.txt`,
`.github/workflows/arms.yml` with the play log's attack lines in the job
log). The run bot (`scripts/run-bot-plan.txt`). Games: `batch*-games.txt`
here, read with `python3 research/fun/arms_phase3.py ARMS batchN-games.txt`.

## The card says "bring Tinder and a Torch"

Both are sold before planet 2 (`run::bring`, `run::bring_shell`), but the
run bot never carried them there: it buys Split and Rate with the points
planet 1 pays. So the Sprawler's strikes (#1267) were landed against a
squad with no fire.

**Batch 1** (run 48655897795; planet 2, 12 maps, 300 s, fire in place of
Split and Rate):

| Arm | Won / lost / open | Strikes | Front bites | Burned |
|---|---|---|---|---|
| plain (Split, Rate) | 9 / 2 / 1 | 19 | 64 | 0 |
| torch (Rate, Torch) | 2 / 9 / 1 | 12 | 74 | 38 |
| fire (Tinder, Torch) | 0 / 11 / 1 | 5 | 33 | 68 |

Fire cuts the strikes by about three quarters (strikes of 50 walkers or more, `arms_phase3.py`), but the squad kills half as much and
burns. The card's advice was a trap for the bot.

**Batch 3** (run 48676994820; the same 12 maps, 400 points added so fire
comes on top of Split and Rate; batch 2 overran GitHub's hour on Hard games
and its planet 2 games are only partial):

| Arm | Won / lost / open | Fell | Burned | Bitten |
|---|---|---|---|---|
| plus (usual buys: carbine, Split, Rate, Range, torch needle) | 11 / 0 / 1 | 30 | 1 | 29 |
| fireplus (Split, Rate, Tinder, Torch), `own_fire_margin` 3 | 8 / 2 / 2 | 77 | 65 | 12 |
| fireplus0, the same with the margin 0 (main) | 6 / 3 / 3 | 105 | 96 | 9 |

`own_fire_margin` (a soldier's own Torch on auto-fire lights no fire within
3 dish cells of a living soldier; the bullet still kills) cut the burned
from 96 to 65. Fire still costs the squad more than the strikes do: the
bites fall 29 to 12 but the burns rise 1 to 65. Batch 4 tries the margin at
6 and 10 and Tinder's brush 12 cells off (`trail_fuel_gap`, 6).

Slime fights tried fire that runs along a thread and spends its muster
(lab #1277, `fire_muster`, `thread_dry`): no gain, because the strikes
muster 110-120 cells from the squad, where its torch rarely lands (dead
end, their docs #1283).

## Scavenging (the Hard economy trap)

The bot thread's hard1 games: once a Hard planet's pumps fell, the bank sat
under a soldier's 400 with no income for minutes (5:5 at 163 from 150 s to
its loss at 372 s). `Rules::scavenge` (`run::SCAVENGE` 0.1): each walker
the soldiers kill pays 0.1 food while the bank is under a soldier's price
and the other income over the last 30 s could not buy a soldier a minute,
never past the price (`Game::scavenge_pay`).

The first form had no income gate. In batch 2's Hard games (run
48662069058, partial: Hard games took 20-40 min each on the runners) it paid
3,700-8,600 food in 600 s and the bot bought 47-50 soldiers against 25-26
with it off: a bounty, not a way back. Hence the gate. The Hard steps 5-6
pairs run on the owner's PC (Engine, `scav1`).

Steps 1-3 (batch 3, whole runs to planet 3, Fair, run seeds 1-8, the bot):
before (scavenging and the margin off) won 13 planets of 24, after 14;
runs better after 2 (seeds 3, 6), before 2 (seeds 2, 4), even 4. No
difficulty change these runs can see.

## Batches 4 and 5 (2026-12-11): how far fire must stay off, and Fireproof

On main with #1274, planet 2, the same 12 maps, 300 s.

**Batch 4** (run 48695824264; 400 points added, Split, Rate, Tinder, Torch):

| Arm | Won / lost / open | Fell | Burned | Bitten |
|---|---|---|---|---|
| `own_fire_margin` 6 | 7 / 3 / 2 | 104 | 93 | 11 |
| `own_fire_margin` 10 | 7 / 2 / 3 | 85 | 73 | 12 |
| `trail_fuel_gap` 12 (Tinder's brush 12 cells off) | 9 / 2 / 1 | 67 | 41 | 26 |
| both | 9 / 2 / 1 | 89 | 49 | 40 |

A wider margin does not cut the burns (batch 3's margin 3: 65): fire
spreads to the squad whatever lit it. Brush laid farther off burns fewer
soldiers but the bites come back. Neither landed.

**Batch 5** (run 48701499864; 700 points added; the bot bought a carbine and
health with the rest):

| Arm | Won / lost / open | Fell | Burned | Bitten |
|---|---|---|---|---|
| plus (Split, Rate) | 10 / 0 / 2 | 1 | 0 | 1 |
| fire (Split, Rate, Tinder, Torch, its leftover on Fireproof 1) | 8 / 0 / 4 | 19 | 13 | 6 |
| fireproof (the same, Fireproof bought first) | the same games exactly | | | |

Both fire arms ended with Fireproof 1, so this is fire with Fireproof
against no fire (a missing control: fire without Fireproof at 700 points).
Fireproof 1 halves fire's harm, and the burns fell from 65 at 400 points to
13. But with a carbine, Split and Rate the bot loses one soldier on the
whole planet: the Sprawler's strikes are no threat to a squad that hits
hard, so fire has nothing to answer, and it still costs 7 of 12 games
(more time, 18 more soldiers). Worse in 7 pairs, better in none.

**Where this leaves the counter.** Against the bot, the Sprawler is
dangerous only to a squad without damage cards, and fire is never a net
gain in any form tried (alone, on top, margins, brush gap, Fireproof).
Fire does cut the strikes (bites 29 to 12 at 400 points). Direction
rewords the landing card ("add a Torch to a gun that already hits hard").
Next for this lane: Fireproof sold beside fire before planet 2, or a fire
card that runs out along slime away from the squad (Slime fights would then
port `fire_muster`).

## The fuse (2026-12-14): fire that runs out along the slime

The owner's card of 12-11 ("How should the Sprawler's fire counter work,
now that fire costs more than it saves?") is unanswered; its recommended
option A is built. **Slime burns as a fuse** (`wick`, engine.wgsl's
`wicked`): a slime cell catches from a burning neighbour at `wick` each,
flares at full heat (stored 1 + h) so its walkers die, dies down by 0.8 a
fire step, eats no plants and lights none; it burns once until its char
cools (about 20 s).

GPU test (`slime_burns_as_a_fuse_and_lights_no_grass`, flats, 2,000
walkers, a light of 8 cells at home after 12 s): fuse off killed 3 and
burnt 1.3 plants; on (0.5) killed 1,127 of 2,019 and burnt 0.1.

Arms 49366112330 (PR #1372), planet 2, seeds 1-8, 300 s, 700 points; plain
buys Split and Rate, the rest add a Torch. Planet's time when won (o: open
at 300 s):

| Seed | plain | torch | fuse 0.05 | fuse 0.1 | fuse 0.5 |
|---|---|---|---|---|---|
| 1 | 120 | 156 | 96 | 107 | 61 |
| 2 | 190 | 191 | 156 | 163 | 108 |
| 3 | 112 | 108 | 83 | 99 | 72 |
| 4 | 217 | 142 | 175 | 85 | 66 |
| 5 | o | o | 238 | 118 | 57 |
| 6 | 136 | 163 | 146 | 136 | 57 |
| 7 | 122 | 172 | 171 | 147 | 120 |
| 8 | 160 | 157 | 171 | 163 | 129 |
| won / mean s | 7 / 151 | 7 / 156 | 8 / 154 | 8 / 127 | 8 / 84 |

No arm lost a soldier on the planet (a 700-point squad already wins it),
so the deciding measure fell to the planet's time. Fuse 0.1 against torch:
faster on 7 of 8 maps (sign test p 0.07). 0.5 burns the whole slime in
little over a minute, which makes a Torch alone a win; 0.1 is on for the
Sprawler. A cheaper squad's losses are the next measure.

## The Trunk's amber (2026-12-15)

Its card says "Burn the amber first". `wicked()` now respects `fire_fed`:
where fed slime is fireproof (the Trunk), a fuse runs only through cells
`slime_fire` leaves dry, amber (set walkers) and cut-off slime. Arms
49595321850 (PR #1378), planet 3, seeds 1-8, 420 s, 900 points:

| Arm | Won (of 8) | Soldiers lost | Walkers killed | Kills over torch |
|---|---|---|---|---|
| plain (no Torch) | 3 | 4 | 319,783 | 5 of 8 |
| torch (today) | 2 | 11 | 299,746 | |
| amber 0.1 | 4 | 6 | 350,114 | 6 of 8 |
| amber 0.5 | 3 | 1 | 348,621 | 7 of 8 |

Most maps were still open at 420 s in every arm, so the signal is thin
(7 of 8, sign test p 0.07). The fuse can't run past amber, so 0.5 is on
for the Trunk.
