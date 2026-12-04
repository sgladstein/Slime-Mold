# Huddle and hold: healing by a crystal (2026-12-03)

Scott's pains (thread "Make squad healing easier to use", 22:47Z): a big
squad told to heal by a crystal only partly stood in the fast rate's reach,
and a squad on free fire shot at any slime in reach, each shot holding its
heal back a second, so a short lull healed nobody. His card (22:56Z):
"Huddle and hold".

**What it does** (`HealRules::{huddle, hold}`, `Game::huddle_crystal`,
`cover.rs`): Heal with a crystal that can be held (charge left, 8 walkers
or fewer on it; no pump needed) within 30 cells of the squad's middle sends
every member to its own place packed round the rim at the tightest gap;
while healing, free fire only defends (slime within 7.5 cells or on it).

**Checked.** Test `a_big_squad_told_to_heal_packs_round_the_crystal`
(32 soldiers, spread step 1.9): 16 of 32 in the fast rate's reach before
Heal, 32 of 32 after; mean health 0.98 of full after 12 s against 0.88 with
the huddle off. Film, planet 1 of run seed 1, 32 soldiers at 40% health
with slime coming in (`card=buy28/form/blob/wounded/heal`, hand idle):
the squad walks about 30 cells to the crystal, rings it by about 17 s and
heals 28 -> 66 health of 70 by 28 s while the members the slime reaches
fire (shots 34 -> 206).

- `heal-zoom6.mp4`, `heal-zoom12.mp4`: game seconds 6 to 25, half-second frames.
- `walking-in-12s.jpg`, `huddled-25s.jpg`: stills at zoom 12.
