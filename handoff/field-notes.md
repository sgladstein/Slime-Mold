# Field notes and living card art (thread of 2026-12-01)

Scott's 12-01 20:57Z ask: "Lets add Field notes, live meter, living card
art", ideas 5 and 6 of the shop-explains design
(https://claude.ai/artifact/PeqRHYk64RTSfXjPRnn5do). Mock-ups to pick from:
`Reports/field-notes-2026-12-01/` (https://claude.ai/artifact/APgANArHwN3zxwZbx5nFWZ).

## State

- **Field notes built** (branch `claude/project-thread-gt58e4`), as mock A
  (a third Record tab, blanks with a clue) and discovery 1 (an alert line
  where it happened). Scott's pick on the page is still open; B, C, D or
  discovery 2 would change only the page and the alert.
- `src/mould/larder_world/combos.rs`: `Game::combos` counts the nine combos
  in a fight, fed from `rounds.rs` (`after_step`, `flush`, `dart`, `shove`,
  `note_discs`). Each `need()` is 150 except Spore cloud (20 pieces).
  A film's log prints `combos t N s: key n @x,y`.
- `src/bin/larder-world/field_notes.rs`: the first find per PC
  (`field_notes_found`) pays `FIND_PAY` = 50 shop points; the best count
  per slime (`field_notes`) is kept at each planet's end. `menu=notes`
  films the page over made-up finds.
- Stills: nine `combo-*` cells in `assets/met-stills.png`, cut by
  `assets/met-stills.py --only=combo-` (the films' flags are in CUTS).
- Measured on planet 1, `hand=greedy`: every combo passes its need within
  90 s with its two cards; one-card controls show none, except that Sleep
  and shatter reached only 65 by 90 s (needs a bigger fight).
- Known: Fuse credits every fire kill while lit (Torch alone burns 938,
  with Tinder 1,277). Kill zone and Crossfire stills read weakly.

## Next

1. Living card art (mock A, with D for fused shots, unless Scott picks
   otherwise): a tiny GPU dish on the next planet's slime under the hovered
   card. Send the dish constructor's shape to the shop DPS thread first, and
   quote its frame cost at 4K.
2. Scott's pick on the mock page.
