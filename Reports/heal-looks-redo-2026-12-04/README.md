# Healing looks, redone (2026-12-04)

Scott 12-04 18:53Z, on the threads and motes of
[heal-looks-2026-12-04](../heal-looks-2026-12-04/README.md) and all ten
styles of PR #1186: "They need to look like energy streaming in, not an
alien tentacle attaching to their brains. The motes are all also bad. They
should look like little colorful sparkles/pixel effects, not bugs flying
around them". PR #1186 was closed unmerged.

**Kept**: the hooks. Each soldier's light is its real health gain
(`Look::mend`); sparkles for any healing (one per `MOTE_HP`, now 2 health,
up to `MOTES` 8 alive, `MOTE_LIFE` 0.9 s); the stream only while healing
fast by a held crystal (`HealRules::look` 3, the default).

**New art** (`draw.rs`, the healing block), picked with
`HealRules::stream` (Shift+L, `set=heal_stream=N`) and `HealRules::spark`
(Ctrl+L, `set=heal_spark=N`):

- Streams: **0 Draw** (default), eight specks a soldier lift off the
  crystal's near face and home in on curves of their own, quickening, each
  a comet of at most five pixels; **1 Beam**, a soft straight beam, wide at
  the crystal and gone at the soldier, three pulses running in; **2 Flow**,
  eighteen twinkling grains in a band that narrows from the crystal's face
  into the soldier. None is one joined line, and every one ends at the
  soldier's middle, not its head.
- Sparkles, five colours (mint, gold, sky, pink, lilac): **0 Twinkle**
  (default), a four-point glint (four streaks out from a point) flaring
  and shrinking in place over 0.5 s; **1 Pluses**, a pixel plus with a
  dark rim, snapped to the pixel grid, rising a little over 0.85 s and
  blinking out; **2 Confetti**, four single pixels of four colours thrown
  out, slowing, falling and blinking out over 0.7 s. None wanders around
  the soldier.
- Each mote keeps its own number from its birth (`Look::mote_ids`); before,
  every mote's look came from the running count, so a new mote moved the
  others.

**Reference games** (looked at first): pickups and souls drawn into the
player (Draw); medic and shield-battery beams in shooters and RTS games
(Beam); Zelda-style and classic RPG heal sparkles (Twinkle, Pluses);
pixel-art hit and heal bursts (Confetti). Asset galleries browsed:
OpenGameArt "heal spell" and "heal effect", itch.io pixel magic packs.

**First pass, changed before filming**: Draw's tails were a share of the
path, so the quick last stretch drew white needles; capped at 5 pixels.
Beam's pulses were three fifths of the beam wide and read as shots fired
at the squad; cut to two fifths, the beam's body brightened. Pluses at 3
pixels read as dots at zoom 12; now about a seventh of the body radius in
pixels a side arm. Flow's grains were too faint on brown ground.

**Filmed**: `run=1:1 mode=squads hand=idle card=buy28/form/blob/wounded/heal`,
`at=1..5` then game seconds 10.5 to 14.43 at 15 a second,
`centre=squad,12` and `,6`, `set=heal_stream=N set=heal_spark=N` for the
three pairs (0/0, 1/1, 2/2). Clips cropped to the squad.

- `index.html`: the page ([Artifact](https://claude.ai/artifact/3DSu1BCXGzV3E4LGijkSeZ)).
- `optN-zoom12.mp4`, `optN-zoom6.mp4`, `optN-still.jpg` (game second 12.5).
