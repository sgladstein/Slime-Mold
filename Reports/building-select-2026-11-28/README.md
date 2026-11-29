# Select, repair and re-arm buildings (2026-11-28)

The owner asked (15:53Z) to click a building to see its health, repair it and
change a turret's loadout; he had not found that a click selected one only
with no squad commanded (Esc first). The page `page/index.html` (published:
https://claude.ai/artifact/Usi2HQXfL8pb8W7ozhuGR4) showed today's game and
three mocked designs; his card (16:13Z) picked Ctrl-click, Alt bars and squad
repair, with Refit and Edit loadout on a design's card.

Stills of the built change, planet 1 seed 1, three film turrets, zoom 8
(`card=hurt/ctrlpick/repair/main/main/alt`):

- `ctrl-pick.jpg`: squad 1 still commanded, the turret at 92,48 hurt to
  150 / 300 and picked: its panel and card (Repair 175 food).
- `repairing.jpg`: one second later the squad walks to it ("repairing, 5s
  to whole"), the alert names the food.
- `alt-bars.jpg`: Alt held: every building's bar and health number.

Numbers: a lone builder mends a building's whole health in its raise time
(8 s), so the squad of four mended 150 health in under 2 s and paid 175 food
(half the 350-food turret's price).

**Walls and doors** (the owner, 17:07Z: "Should walls and doors be repairable
too-yes"). A wall's wear lives in its cells' health on the GPU, so it is read
back (`World::wall_wear_at`, one read of the wall's rows) when the wall is
clicked, right-clicked or mended, and once a second while it is selected;
`World::mend_wall` raises the most worn cells first, a tenth of the wall at a
time; rubble is built again at full health once the standing cells are
whole. Film (`wall=70,58,84,72,3`, its cells cut to half at 80 s with
`card=hurt`, then `ctrlpick`, `repair`):

- `wall-repairing.jpg`: 84 s, the squad at the wall, 81% whole, "repairing,
  1s to whole".
- `wall-mended.jpg`: 88 s, 100%; the bank paid 94 food of the 102 quoted
  (the last tenth landed whole).

**Repair without soldiers** (the owner, 22:10Z: repair was "WAY too fast"
with soldiers nearby, and a right click meant to walk set it repairing).
The card's Repair now mends the building on its own at `BuildRules::repair`
(20 s for a whole building), and a right click only walks. Film (same
turrets, the last one at 104,62 hurt at 40 s, `card=hurt/ctrlpick/repair`):

- `self-repair.jpg`: 44 s, the squad still where it stood, the turret at
  180 / 300 ("repairing, 8s to whole"), Stop repair on the card. At 46 s
  the slime drained it once and the card read "under attack: repair waits".
