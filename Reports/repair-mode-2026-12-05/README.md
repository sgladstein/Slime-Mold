# Repair mode and the repair look (2026-12-05)

The owner (12-05 06:29Z): "I thought we were making it a hud button? Isn't
that what the games it modeled did?", and 06:47Z: "There should be a visible
effect when a building/wall is actively repairing".

Built (Squad and arsenal): a wrench button on the top bar beside the menu
button, and I, turn repair mode on, as Command & Conquer's repair button. In
the mode the cursor is a wrench, every building shows its health bar, a left
click on a hurt building sets it repairing (a second click stops it), and a
right click or Esc ends it. The building card's Repair stays. Repair still
waits for the slime to leave (`Game::repair_held`) unless the Experiments
row "Repair with slime near" is on.

The look (`draw::repair_marks`): mending, the squad heal's mint, a ring
closing in on the building every 1.1 s (a wall: a band running end to end
along it) and a mint wrench over it; waiting for the slime or for food, the
same wrench and a still amber ring (a wall: amber dashes), nothing moving.
Marks only, no particles.

Stills, planet 1 of run seed 1, software Vulkan, `card=hurt/wrench/bitten`
(`bitten` marks the building bitten now, so its repair waits 3 s):

- `hud-wrench.jpg`: zoom 12, the lit wrench by the menu button, the two
  alerts, both turrets' bars.
- `turret-mending-waiting.jpg`: zoom 12, left mending at 11.5 s (150 / 300),
  right waiting after the bite at 12 s.
- `wall-mending-waiting.jpg`: zoom 12, a wall at 70,58 to 84,72 worn to half:
  left the band running along it, right the amber dashes while it waits.
