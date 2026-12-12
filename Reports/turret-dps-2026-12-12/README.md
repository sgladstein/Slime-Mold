# Turret DPS in the shop: near and far (2026-12-12)

Scott, 06:14Z: "the turret guns should be better to buy in the store. they
are almost always lower dps than the starter". Squad and arsenal lane.

## What the shop said

`dps::turret_estimate` counts a turret's shots a second times the slime its
shot strikes at a close target. For each family's planet-1 average it read
(the Sentry the run starts with is 17.6):

| Family | Shop | x Sentry |
|---|---|---|
| Sentry | 17.6 | 1.00 |
| Repeater | 33.7 | 1.91 |
| Picket | 9.2 | 0.52 |
| Flak | 18.6 | 1.06 |
| Mortar | 4.6 | 0.26 |
| Bombard | 4.6 | 0.26 |
| Howitzer | 3.9 | 0.22 |
| Sprayer | 2.1 | 0.12 |
| Fan | 3.4 | 0.19 |
| Hunter | 3.9 | 0.22 |
| Lancer | 2.6 | 0.15 |

Rolled designs (200 a family, planets 1-9): 8 of 11 families were under the
plain Sentry in every roll. And the item pane weighed a turret for sale
against the squad's gun ("Est. DPS 13 / 14 now"), so a turret also read
under the starter gun.

## What a turret does in a fight

The range box (`rangebox::measure_turret_families`, ignored test): each
family's planet-1 average placed beside the squad, which holds fire; the
slime still (`Spec::dummy`), its lump 10 or 30 cells off; a 20 s Trial on
seeds 1 and 2; turret kills a second (`Cause::Turret`), software GPU.

| Family | 10 cells | x Sentry | 30 cells | x Sentry at 30 |
|---|---|---|---|---|
| Sentry | 11.6 | 1.00 | 3.4 | 1.0 |
| Repeater | 19.8 | 1.71 | 8.1 | 2.4 |
| Picket | 5.5 | 0.48 | 1.4 | 0.4 |
| Flak | 14.6 | 1.26 | 5.7 | 1.7 |
| Mortar | 3.0 | 0.26 | 22.9 | 6.8 |
| Bombard | 7.2 | 0.63 | 46.5 | 13.9 |
| Howitzer | 3.9 | 0.34 | 17.9 | 5.4 |
| Sprayer | 4.6 | 0.40 | 16.1 | 4.8 |
| Fan | 9.6 | 0.84 | 5.3 | 1.6 |
| Hunter | 5.3 | 0.46 | 20.5 | 6.1 |
| Lancer | 2.7 | 0.23 | 16.3 | 4.9 |

The Sentry reaches 24 cells, so at 30 it only hits the near edge of the lump.
A first pass on live slime (`raw/live-slime-12-and-30.txt`, one seed) agrees
at 30 cells. At 12 cells the slime reached the soldier and ended the Trial
after about 3 s, so that window is short.

So the long-reach turrets (lobbed, sprayed, hunters) are a big step up at
range, and the shop read them 2 to 10 times too low. The Picket is weaker
than a Sentry at both ranges (half its rate, one bullet, and its extra reach
does not pay at 30). The Fan is a little under a Sentry even up close, which
is its own job.

## Change

- The shop shows a turret's DPS as near / far (`dps::turret_pair`): the
  formula's number times its family's measured kills over the Sentry's near
  (`TURRET_FIT`), over the formula's own ratio. So cards and rolls still move
  it, and the Sentry's near is the old number.
- A turret for sale is weighed against a turret: the one in the loadout
  shown, else the run's first (its Sentry), not the squad's gun.
- Not changed here: any turret's strength. Lifting the Picket and the Fan is
  a follow-up with bot numbers.

`guns-tab-mortar.jpg`: `run=1 menu=shop-mid@Guns@Mortar at=1`.

## Follow-up: the Picket and the Fan lifted

Planet-1 average rate: Picket 0.45 to 1.0 (the Sentry's), Fan 1.5 to 2.0.
Range box as above, two seeds (`raw/lift-*.txt`):

| | 10 cells | 30 cells | 40 cells |
|---|---|---|---|
| Sentry | 11.6 | 3.4 | 0.25 |
| Picket (was 5.5 / 1.4) | 11.6 (1.00x) | 2.1 (0.63x) | 3.0 (12x) |
| Fan (was 9.6 / 5.3) | 13.3 (1.15x) | 6.6 (1.96x) | |

The Picket kills what the Sentry does up close, still trails it at 30 cells
(its rate didn't move that number: 0.9 and 1.0 both read 2.1; the Sentry's
spread on it didn't either), and is the aimed turret that reaches 40 cells,
with its budget of 9. `TURRET_FIT` refit for both.
