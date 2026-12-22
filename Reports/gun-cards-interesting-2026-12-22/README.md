# Making guns and cards worth thinking about (2026-12-22)

The owner, 2026-12-22 16:55Z: "We need a thread to think about how to make
the guns/cards more interesting. I mostly just focus on cards that increase
my range, damage, speed, overall dps. I don't ever really use the sleep or
knockback or ever try to match slime to card damage. I never use triggers
(although that is partially because I am rarely given them in my playtests).
Maybe the issue is me and I should playtest these things more. I don't know
if we need to revise everything from the ground up or smaller revisions.
Explore both options."

A design exploration: nothing in the game changed. The two options and the
recommendation are in the doc,
https://claude.ai/artifact/Hnm2tvaoxACY7eaxY98xrq. This page keeps the
measurements it stands on. All on main at 87f2b54.

## What was found

It is mostly the game. The number cards are the only ones that pay.

**1. His guns** (`loadouts.py` on the `play-logs` branch,
`loadouts-output.txt`; 11-19 to 12-13, 26 runs that reached planet 2, 69
landings). Cards by run: Range 11, Split 7, Rate 5, Seek 4, Pierce 4,
Scatter 2; Wide, Mist, Trigger, Expire and Multicast 1 each; ten cards
never. Bullets by run: Torch 12, Provoke 3, then Blind, Sour, Blast, Plain
and Dart 2 each, Still 1; Gas, Bomb, Germ, Spin, Shatter, Detonate and Flare
never. 55 of 69 guns held one bullet card, 12 none, 2 two. Nine runs fired a
Mind bullet or a Dart, though he says he never uses control: seven of those
ten bullets are needles with a range roll over 1x, so they read as bought
for the roll (inferred, not asked). From planet 4 on, 3 of 30 landings
carried a trigger, trail or control card. Range, Rate or Split was in the
gun in 9 of the 11 runs that got there. With an aim on a run planet the squad fired by
itself in 9,200 of 12,199 logged seconds (75%; the line is logged since
12-03).

**2. The sleep bullet does nothing on auto-fire.** A soldier's own fire
holds a gas burst that would reach within `gas_margin` 8 of a soldier, and
the burst's radius is `gas_r` 12, so slime must be 20 dish cells
away; a carbine reaches 15 and a rifle 24. The bullet then lands as a plain
one and nothing says so. Test fights: rifle, planet 2, 192 of 194 shots held
at a standing Lump and 250 of 264 at a Charge; planet 5, 467 of 484 and 431
of 594; planet 7, 778 of 842 and 791 of 865. The carbine's planet 2 fights
with and without Gas gave the same kills, seconds and health to the last
digit. The shop's living card art shows the gas working, because its dish
sets `doze` to 0. The rule came from the own-goal work
([own-goal](../own-goal-2026-11-18/README.md)): with no hold the greedy
squad gassed itself to nothing, so the fix is a smaller puff, not no hold.

**3. Heave and Bomb cost kills with no turret near.** `strike` skips a
walker in flight (`L_SPORE`), and a shove puts every walker near the hit in
flight; that this is the cause is read from the code, not tested by changing
it. Heave does keep health up (planet 7 Lump, 0.11 soldiers lost against
0.49) and is meant for a turret; no turret was in these fights. It fits the
1070 arms of 12-16, where Bomb made the Swarmer harder in 8 of 8.

**4. A trigger build only ties a number build**, and the shop hides it.
`shopsim.rs` (3,000 run seeds, `shopsim-output.txt`, the ways that are not
Hard where there is one): with one bullet card owned, Trigger, Expire or
Multicast was in 0 of 26,117 shops before an ordinary planet and in 2,917 of
3,883 (75%) before a Hard one, where `Run::rare_offer` skips the two-bullet
gate and the card does nothing in that gun. With two bullets owned it is in
about half the shops from step 5. A control card or bullet was offered by
the first shop (before planet 2) in 89% of runs and by the next in 99.7%.

## The test fights

`testfights.sh` runs the shop's hidden test fight (`testfight=DEPTH:1
deck=...`): three soldiers with rifles, two tries a box, at most 20 game
seconds. Kills a second, low to high of the two tries; the raw lines are in
`testfights.txt`. Two tries, one seed, one squad size: read large gaps only.

| Deck | Planet 2 Lump | Planet 2 Charge | Planet 5 Lump | Planet 5 Charge | Planet 7 Lump | Planet 7 Charge |
|---|---|---|---|---|---|---|
| none | 60-70 | 100-107 | 78-80 | 80-89 | 60-61 | 80 |
| range + rate + plain.needle | 150 | 200-229 | 240 | 228-229 | 109-110 | 133-146 |
| rate + blast.needle | 63-70 | 267-320 | 171-300 | 227 | 120-134 | 123 |
| plain.needle + blast | 63-71 | 200-229 | 133-200 | 200 | 92-109 | 123-133 |
| trigger + plain.needle + blast | 63-70 | 267-320 | 200-300 | 198-200 | 120 | 123 |
| gas | 60-70 | 100-107 | 78-80 | 80-89 | 56-57 | 77-79 |
| still | 60-70 | 89-100 | 63-68 | 80-94 | 60-63 | 80 |
| heave | 6-9 | 9-15 | 0-1 | 0-1 | 0 | 0 |
| bomb | 60-70 | 114 | 5-9 | 6-10 | | |

## What was proposed

Small revisions first, in an order that leads to the rebuild: (1) repair the
cards that quietly fail, (2) shots cut a wider hole in slime under a status,
(3) triggers sold loaded with their payload, (4) control bullets that ride
in the killing shot, (5) one soft spot a slime, (6) what each card did on
the end card, (7) a price on Range and Rate. The rebuild takes the numbers
out of the card slots (shape, state and payoff). The owner's pick is on a
card in the thread "Make guns and cards more interesting".

The measure for later: the 3 of 30 landings above, read again from his next
ten runs that reach planet 4.
