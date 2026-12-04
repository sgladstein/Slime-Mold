# Formations in a fight: four rules from real formations

Scott, 2026-12-03 23:11Z: "In actual military combat and strategy. What
makes different formations better that is relevant to our game/s
scenario"; 23:23Z: "Ok. Start planning/exploring those changes". His card
answer the same evening: "Each shape earns its keep".
Plan doc: <https://claude.ai/artifact/JRLLq6U13vtVkCcGrM5orq>.

**Result.** Two rules borrowed from real formations, *line of fire* and
*shoulder to shoulder*, give each tight shape its own job: the line wins
against slime from one side (7.2 soldiers left of 12 against the blob's
2.8, ahead in 6 of 6) and the ring wins when surrounded (8.7 against 7.2,
ahead in 5 of 6). Today the tight blob wins every fight measured, because
the slime bites by touch and nothing else in the fight cares about shape.
*Facing arc* only hurt as built (soldiers still pick targets all round),
and *splash* wiped tight shapes without saving wide ones. Nothing here is
in the game: the rules were tried by key on a prototype that stays off
main (`raw/formfight.patch`).

## Why shapes barely matter today

Shots pass through friends and every soldier fires all round, so the only
shape rule is the bite: a soldier is bitten while slime touches it, and a
blob has the least rim per soldier.

Gun range box, 12 standing soldiers, planet 8's slime charging from one
side, 14 paired seeds, 60 s, the build before manual aim (#1153)
(`raw/baseline-games.csv`, scenario `front`):

| Shape | Soldiers left | Slime left | Slime left vs tight blob |
|---|---|---|---|
| Blob, tight | 2.6 | 123 | |
| Ring, tight | 2.0 | 208 | worse 10 of 14 (p 0.18) |
| Line, wide | 1.6 | 445 | worse 14 of 14 |
| Blob, wide | 0 | 234 | worse 13 of 14 |
| Ring, wide | 0 | 334 | worse 13 of 14 |
| Line, tight | 0 | 911 | worse 14 of 14 |

The four 13 or 14 of 14 gaps survive a Bonferroni correction for 10
comparisons (sign test, p 0.002 or less). Landed inside the slime (6
seeds) every shape kept about 7 and cleared it in about 25 s. The line
loses because the slime hits its middle and runs along the whole front.

## The four rules, one at a time

Build of 2026-12-03 23:30Z (after manual aim, which halved the box squad's
auto fire, so lower planets): 12 standing soldiers; *one side* is planet
3's `charge`, *surrounded* is planet 2's `lump,0`; 6 paired seeds a cell,
60 s. Cells are mean soldiers left / mean slime left
(`raw/rules-summary.txt`, which also has shots and every paired count).

| Rule (key) | Scenario | Blob tight | Blob wide | Ring tight | Line tight | Line wide |
|---|---|---|---|---|---|---|
| none | one side | 6.2 / 16 | 0 / 144 | 4.7 / 10 | 3.0 / 20 | 0.7 / 218 |
| line of fire (`form_block=1`) | one side | 1.5 / 160 | 0 / 297 | 0 / 235 | **3.8 / 18** | 0.5 / 306 |
| facing arc (`form_arc=3`) | one side | 5.3 / 30 | 0 / 110 | 0 / 595 | 1.5 / 77 | 0 / 383 |
| shoulder to shoulder (`form_guard=0.15`) | one side | **10.8 / 10** | 0 / 142 | 10.5 / 2 | 6.7 / 4 | 0.7 / 210 |
| splash (`form_splash=0.3`) | one side | 0 / 228 | 0 / 149 | 0 / 299 | 0 / 328 | 0.7 / 230 |
| line of fire + shoulder | one side | 2.8 / 38 | 0 / 298 | 1.0 / 29 | **7.2 / 4** | 0.3 / 308 |
| both + splash 0.1 | one side | 2.3 / 145 | 0 / 298 | 0.2 / 203 | **4.8 / 6** | 0.3 / 306 |
| none | surrounded | 7.0 / 0 | 7.8 / 0 | 6.0 / 22 | 7.3 / 0 | |
| line of fire | surrounded | 5.8 / 0 | 6.7 / 0 | 2.8 / 251 | 7.3 / 0 | |
| facing arc | surrounded | 4.3 / 24 | 5.7 / 0 | 0 / 859 | 6.3 / 0 | |
| shoulder to shoulder | surrounded | 7.5 / 0 | 8.2 / 0 | **9.8 / 0** | 8.3 / 0 | |
| splash | surrounded | 1.5 / 341 | 0.5 / 562 | 0 / 780 | 0 / 590 | |
| line of fire + shoulder | surrounded | 7.2 / 0 | 7.5 / 0 | **8.7 / 0** | 8.3 / 0 | |
| both + splash 0.1 | surrounded | 6.0 / 0 | 6.7 / 0 | 6.3 / 0 | 8.0 / 0 | |

Paired, soldiers left against the tight blob: line of fire + shoulder,
one side, the tight line ahead 6-0 (p 0.03); surrounded, the tight ring
ahead 5-1 (p 0.22). Shoulder alone, surrounded, the ring ahead 6-0
(p 0.03). With 6 seeds a 6-0 split is p 0.03 and none survives a
correction across this many comparisons: the directions are clear, the
sizes are first readings.

- **Line of fire** costs crowds about a third of their shots (tight blob
  489 to 329 shots from one side) because a blocked soldier waits; the built
  version should re-aim at the nearest slime it can see past friends.
- **Shoulder to shoulder** is a buff to every tight shape, so the slime's
  bite rises to match when it lands.
- **Facing arc** hurt the ring most (0 left both ways): a ring's back half
  still aimed through the ring. Fair only with targets picked inside the
  arc first, a change to the GPU's per-soldier read (`engine.wgsl`).
- **Splash** on every bite is too blunt: spread only lost more slowly.
  Spread needs a rarer, visible slime act that hits an area.

## A line across a gap

`gap30` (a new box word in the prototype): a rock wall across the box with
a 30-cell gap on the squad's line. Planet 3 charge, no rules, 6 seeds
(`raw/gap-results.txt`):

| Shape in the gap | Soldiers left | Slime left |
|---|---|---|
| Line, tight | 5.8 | 5 |
| Ring, tight | 5.7 | 7 |
| Blob, tight | 4.0 | 14 |
| Blob, wide | 1.0 | 74 |

Line ahead of blob in 4 of the 5 games that differed, too few to call; in
the open the same line kept 3.0 to the blob's 6.2, so rock at its ends is
worth about 3 soldiers. No rule needed, only a hint and a front-rank drag
that snaps its ends to rock.

## Recommendation (to Scott, card open)

1. Line of fire (with re-aim) and shoulder to shoulder (10% a neighbour),
   built together, on by default, the slime's bite retuned to match.
2. Facing arc second, after arc-first target picking on the GPU (Enemy).
3. Spread gets a job only through a slime act that hits an area (Enemy).
4. Gaps: a hint and front-rank snap, no rule.

Risk: the run bot never picks a formation, so line of fire costs its blobs
fire until it learns lines.

## How to repeat

Apply `raw/formfight.patch` to main at 8a7cf4089 (it adds
`larder_world/formfight.rs`, `Rules::form` with keys `form_*`, hooks in
`turn.rs`, and the box word `gapN` in `range_box.rs`), build
`larder-world`, and run `scripts/rules-one.sh RULE SCEN BOX SHAPE SPREAD
SEED` for each line of `scripts/rules-jobs.txt` (and `gap-one.sh` with
`gap-jobs.txt`) on the software GPU; `parse.py` reads the `out/` folders
into the summary. The scripts name the binary at
`/tmp/claude-0/film/lw-form` (`lw-gap`, and `lw-face` for the baseline,
which is main before #1153 with no patch). Per-game rows:
`raw/rules-games.csv`, `raw/baseline-games.csv`.
