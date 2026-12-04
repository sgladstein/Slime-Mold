# Healing looks (2026-12-04)

Scott 12-04 16:32Z: "Healing needs an animation. Show me a few example mock
ups". Squad healing (Heal, key L; huddle and hold, #1157) showed nothing but
the health bars creeping up.

**What is built** (`draw.rs`, `Look::mend` in the window's `main.rs`,
`step_notes` in `headless.rs`, `HealRules::look`): each step's health gain
per soldier becomes a rate (`Look::mend`, fading with `MEND_FADE` 0.3 s once
gains stop), and every look is lit by that rate against the fast rate by a
held crystal (10 a second), so it is as strong as the healing and gone a
third of a second after it stops (art direction rule 1). Looks,
Shift+L in play, `set=heal_look=N` for films:

- **0 Glow**: the figure lit mint from within (`Marks::heal_since`, the
  doze tint's byte with bit 29; `HEAL_TINT`, `HEAL_MAX` 0.22, `HEAL_ADD` in
  `view.wgsl`), helmet kept white, and a soft mint light round it.
- **1 Threads**: a thin cyan streak from the held crystal's rim to
  each soldier healing at more than a quarter of the fast rate, with three
  beads running in along it, faster as it heals faster; healing slowly, a
  faint glow only.
- **2 Motes**: a mint spark rising off the soldier for every `MOTE_HP` (5)
  health gained, over `MOTE_LIFE` (0.9 s); up to four at once a soldier.

All three light the health bar while healing (shown whatever the health
under 95%) and glow its growing edge mint, three pixels wide.

**Filmed**: planet 1 of run seed 1, 32 soldiers at 40% health told to heal
(`run=1:1 mode=squads hand=idle card=buy28/form/blob/wounded/heal`), game
seconds 10.5 to 14.4 at 15 frames a second (real time), zoom 12 and 6;
health 30 to 50 mean of 70 over the clip. The first Glow (`HEAL_MAX` 0.45)
turned the figures flat mint, rifle included; halved. A point streak (head on
tail) draws almost nothing (`streak_at`'s halo runs along the streak), so the
Glow's first light over the body did not show.

- `index.html`: the page ([Artifact](https://claude.ai/artifact/J6wn4hYAccZQyrmtwc7rMx)).
- `threads-zoom12.mp4`, `glow-zoom12.mp4`, `motes-zoom12.mp4` and the zoom 6
  clips; a still of each at zoom 12.

## The owner's pick (12-04 17:25Z)

"motes for crystal and non-crystal healing. Threads when crystal healing.
Both need to look better a little more organic". Look 3, threads and motes,
is the default: motes for all healing, a strand only while healing fast by a
held crystal. More organic: the strand is a quadratic curve in nine pieces
whose bow sways on a slow wave (0.22 of its length) with a small quicker
one, shimmering inward and fading at both ends; each bead its own speed and
size and following the curve. A mote starts at its own place on the body,
eases up (fast off the body, slowing as it fades) on its own sine sway, with
its own size and tint and a tail along its path; `MOTE_LIFE` 1.1 s (was 0.9).
Rejected: the first cut's straight rods, evenly spaced beads and vertical
dashes. Clips: `picked-zoom12.mp4`, `picked-zoom6.mp4`, `picked-still.jpg`.

## Five threads and five motes (12-04 18:01Z)

"Keep working on it. Give me 5 options for the thread and 5 options for the
motes". `HealRules::{thread, mote}` (`set=heal_thread=N`, `set=heal_mote=N`;
Shift+L and Ctrl+L in play, replacing Shift+L's cycle of the looks, which
stays on `set=heal_look=N`). Threads: 0 Strand (the pick above), 1 Vines
(two strands twisting round each other, a glint on each), 2 Sap (no line,
droplets drawn out of the crystal, slow and crowded at the rim, speeding and
spacing out), 3 Arc (jagged, re-formed 12 times a second, a fainter fork),
4 Vein (thick at the crystal, thin at the soldier, swellings squeezing along;
32 pieces, as 16 read as a chain of beads). Motes: 0 Sparks, 1 Fireflies
(wandering, blinking), 2 Bubbles (wobble up, swell, pop), 3 Seeds (drift out
and up, tumbling), 4 Spiral (a helix round the soldier). `MOTE_HP` 3 (was 5)
and six at once a soldier (was four): at 5 a squad healing fast showed about
two sparks a soldier, too few to tell the styles apart. Clips `thread0-4.mp4`
(look 1, no motes) and `mote0-4.mp4` (look 2, no threads), zoom 12, game
seconds 10.5 to 14.4.
