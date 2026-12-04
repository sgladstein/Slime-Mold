# Manual aim: a bigger gain, a better look, a heat gauge (2026-12-04)

The owner after a playtest, 2026-12-04 05:47Z: "As for the changes in
shooting, their needs to be a bigger increase in power, range, it needs to
look/feel better when I manually aim, the overheat indicator text is
horrible. it should probably be a bar in the hud in the gun area. I need to
see a couple mock ups." It follows the 12-03 work
([manual-aim-2026-12-03](../manual-aim-2026-12-03/README.md)).

Page: https://claude.ai/artifact/QzbibvK9qeFG1Qd8X7LSwW (copy: `index.html`).

## The mock-ups

- **Heat gauges** (`index.html`, drawn on a canvas over `hud.png`, a real 2x
  HUD capture from planet 1): A, a strip along the gun panel's foot with a
  notch at each pierce step; B, three blocks under the gun's name; C, a
  thermometer down the panel's edge, a glowing rim and a "Jammed" countdown
  over the panel. A recommended; his card pick was open when A was built.
- **Shot looks**, built in the game behind a scratch switch and filmed
  (software Vulkan, planet 1 run seed 1, `hand=idle`, 8 soldiers, held 10
  dish cells west and 6 south from 50 s, zoom 12, 15 frames a second to the
  jam and through it): `v0.mp4` today, `v1.mp4` hot rounds, `v2.mp4` hot
  rounds, hot barrels and heavy hits, `v3.mp4` all of 2 and a focus ring on
  the ground. Look 2 is built; the switch and the ring are not on main.

## Built

- `LeadRules`: `rate` 2 to 2.5, new `range` 1.5 (the volley only,
  `Game::volley_range`) and `pierce` 1 (bored through even cold, under the
  heat's `focus_pierce` 2, so +1 to +3).
- `ui::GunHeat` on the gun panel's `Loadout`: the strip and the state line
  ("Aimed, pierce +2", "Jammed 1.6 s"); the plate's "hot N%" and "jammed"
  are gone. `built-gauge.jpg`: three moments of the built strip (52.5 s,
  54.5 s, 56.5 s, the last jammed).
- The window's aimed bullets (`hot_look`): a third thicker, half again as
  long, gold to orange to a white-hot core in red with the heat; each
  barrel glows with the heat and throbs red while jammed; the muzzle flash
  is half again as long, the kick starts 2.25 times as far, the hit light
  is 1.3 times as wide and as bright and reddens with heat.
  `built-aiming-zoom12.jpg`: the built look at 54.5 s.

Not measured: no census (build first, balance later); the gain is tuning
to change after he plays.
