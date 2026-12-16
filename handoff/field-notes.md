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

1. Time the dish on the 1070 in the next batch (stills run at 4x speed
   in the background, at most 8 small steps a frame).
2. Scott's pick on the mock page may change any of this.

Done 12-02 (PR after #1071): stills of every counter card (`capture`
into places 1-9 of the live rows, `canvas::live_at`, made one at a time
while nothing is hovered, kept in `App::dish_stills` by card until the
run's planet changes), and take D: a fused shot under the cursor plays
in the dish on a strip under its frame (`StartMenu::hot_shot` /
`live_shot`). The shop's rows are the trial's when a card is tried on
(`shop_with`), so the dish reads cards off the trial's run then. The
headless shop film now always puts its shop run in the app, so
`menu=shop-mid hover=X,Y` films D.

Discovery 2 built 12-02 (PR after #1075), replacing discovery 1's alert:
`field_notes::Toast` (top right, 7 s, slides), `cut` draws the world once
more at `CUT_ZOOM` 2.5 centred on the find and copies a 204x128 cut into
the combo's live place (`canvas::NOTE_SLOT` + combo) and a keep buffer;
the next frame saves it as `field-notes/KEY.png` beside the settings
(window only), loaded back at start (`load_pictures`) and drawn on the
Record tile over the film still (`Met::live`). The cut is sent in its
own submit: the view's camera is one uniform buffer, so two draws in one
encoder both took the frame's camera. Film: `run=1:1 hand=greedy
load=0,pull at=...,29,30` finds Crossfire at about 29 s.

**12-16 (store review thread): the dish moved to the pane.** The hand's
cards always show their icons; the stills are gone (`capture`, `TELL`,
`FAST`, `App::dish_stills`, `StartMenu::hand_rows`/`card_stills`). The
card picked plays its dish in the shop's pane under "At work on the planet
ahead", in the room left over the buttons, 2:1 (`pane`, `hot_card` set
there; until its first picture the frame holds the card's faded icon). Why:
a card changed look under the cursor, a hand mixed icons and stills, the
dish was icon-sized; Scott leaned to removing it (22:19Z) and thumbed up
the pane version. The gun row's fused-shot strip (take D) is unchanged.
