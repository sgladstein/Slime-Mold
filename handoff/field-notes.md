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

- Field notes merged (#1061).
- **Living card art built** (mock A): `src/bin/larder-world/card_dish.rs`.
  A 48 x 24 dish-cell world of the planet ahead (700 walkers on one
  crystal, `Start::Home`; the level's tier keys; the run's gun and kit on a
  squad at the left; `rules.doze = 0`, else every gas shot is held as too
  near the squad), saved after 1 s and restarted per card and every
  `LOOP` = 9 s. Its own `View` draws 256 x 128 into rows below the stills
  sheet (`canvas::LIVE_Y`, `CanvasPass::live_target`, `Canvas::live`).
  The shop's `hand_card` draws it for the hovered row
  (`StartMenu::hot_card` set as it draws, `live_card` set by the window
  once the dish has a picture). Built on the first hover, dropped when the
  shop closes. `wire_view` (main.rs) binds a view to a world for both.
- Film: `LARDER_DISH=CARDS larder-world look=DIR run=1:2 mode=squads
  at=...` writes the dish alone; `LARDER_DISH_BOOM=CARDS` casts once at
  the slime first. Software GPU: 2.5 ms a frame for the dish (CPU-bound
  llvmpipe; nothing measured on the 1070 yet).
- Restarting the dish finishes its step in flight first (`finish_step`):
  `Game::from_save` refuses while a frame is out, and in #1070 the live
  dish went dark at its first nine-second loop (fixed 12-02).

## Next

1. D: the gun row's fused shot plays the whole shot on hover.
2. Unhovered cards keep their icons; mock A had them hold a still of
   their most telling frame.
3. Discovery 2 (a corner card with a crop of his own fight).
4. Time the dish on the 1070 in the next batch.
5. Scott's pick on the mock page may change any of this.
