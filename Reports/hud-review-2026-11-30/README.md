# HUD and button review (2026-11-30)

Asked by the owner, 2026-11-30 18:01Z: "wall update and repair have the
same symbols. They should be different. We should actually think over all
the hud, in game buttons. and give me a design review with suggested
improvements and explore if text can be added to main hud buttons if there
isn't enough room?"

Page: https://claude.ai/artifact/Dx4TuVNNuzq9kYji4maa1C (source in
`page/`: `gen.py` writes `index.html` from `style.css` and the game's own
icon paths, `icons2svg.py`). Stills filmed on main 3bfa3c8:
`larder-world look=DIR run=1:1 mode=squads hand=idle screen=3840x2004
ui=135%` (135% here is the owner's 250% Windows scale at UI size 100%),
with `card=build|tools|pick|hurt`, `wall=100,52,124,52`, `turret=104,40`,
and `ui=170%`/`ui=200%` for his larger UI sizes.

## Findings

1. One icon, six jobs: the double chevron (`Icon::Upgrade`) stood for
   Harden, Repair, Render, a pump's Upgrade, Loadout and Edit loadout.
2. Fifteen buttons shared a glyph with another: Pump with Drain crystal
   and the food price; Demolish, Call it off and Back the X; Build, Sentry,
   Quick build and Refit the turret; Siren and Provoke the warning; Outpost
   and Still the shield; Rally and Road the arrow; the Tools page and
   Blast the grenade.
3. The command card is labelled at UI size 100% on his screen and at
   1080p, but from about 125% (`Hud::bar_fit`) it turned to bare 42-unit
   squares with the name only in the tooltip, while the gun and squad
   panels beside it were mostly empty.
4. The building card's buttons sat where each was added (Demolish first,
   a hole, Repair fourth).
5. "Its actions are on the card. Click open gr..." ran off the building
   panel at 4K.
6. Two-line names with a colon or comma ("Fire: / defend"); 7. the empty
   gun panel takes a fifth of the bar on planet 1; 8. the coaching line and
   the idle pill overlap the bar's top edge (not built; for later).

Options for names when room is short: A labels win the room (the
allocator shrinks the gun and squad panels first), B a word under the
icon, C both, D icons only. **He picked B** (18:27Z).

## Built (this change)

- 15 new glyphs in `src/world/icons.rs`: Harden, Repair, Render, Loadout,
  EditLoadout, Refit, Demolish, CallOff, Back, Pump, Tools, Siren,
  Outpost, Rally, Road. `Upgrade` keeps the pump's level and shop rows.
- The building card's fixed slots (`draw.rs` `building_card`): Repair,
  the building's own step up (Upgrade, Render, Harden, Switch), Loadout,
  Edit loadout, Refit, then Demolish or Call it off last.
- Square buttons keep one word under the icon (`tile_word`), at the bar's
  10.5 text floor: key top left, price as its number top right, icon,
  word. They are 54 units wide (`SQ_W`, was 42) where the row holds that
  card beside the bare gun strip and the selection's floor (as the labels'
  rule, `Hud::square_w`), else 42 as before. The bar's height and the
  world's insets do not move. 50 was tried: "Hold fire" fell under the
  floor; 54 everywhere ran the selection's words out of their panel at
  175% on 1280 x 800. In a 42 square a price that won't fit beside its key
  is left to the tooltip (Buy soldier and Pump there).
- The building panel's note is "Click open ground to let it go."

Stills of the built HUD are in `built/` (UI 100% and about 150% at
3840 x 2004). Tests: `world::ui::tests` 41 pass (the bar's text test
included). Not done: renaming the labelled buttons ("Fire: defend"),
the gun panel's empty box, the coaching line's place.

## The rest (second change)

The three small findings left above, built after #1002 merged:

- The fire button's names are one phrase: "Defend", "Free fire",
  "Mixed fire", and Hold fire stays "Hold fire" when on (the button is
  lit). They were "Fire: defend" and the like, which wrapped as "Fire: /
  defend". The selection panel's status line keeps "Fire: defend".
- The empty gun strip on planet 1 is one quiet line, "Gun cards come from
  the shop" (shorter forms where it is narrow), with no bordered box. Its
  width stays: the strip follows the widest gun's slots, never what is in
  them (the owner's steady HUD, 11-20), so freeing that room for the card
  was not done.
- The coaching line stands 24 units higher, clear of the idle and group
  chips on the bar's top edge (at 150% UI on 4K it covered "4 idle").

Stills in `built2/`: 4K at UI 100% and about 150%, and 1920 x 1080.

