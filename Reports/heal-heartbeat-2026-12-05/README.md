# Healing's heartbeat (2026-12-05)

Scott 12-05 01:18Z, on [the five directions](../heal-directions-2026-12-04/README.md):
"Work on heartbeat and healing sound. Your descriptions of ripples of light
and pools of light sound a lot better than it actually looks though. Like
it more looks like just a circle, then rippling light." Then: "Drop the
rest of the directions". Read as Heartbeat plus Healing ground (the pools),
and a healing sound with the beat.

**Why the first cut read as circles**: the ripple and each pool's edge
were drawn marks (`ring_thin`), a line on top of the picture. Now all of
it is light on the ground, lighting the ground's own relief, and nothing
is drawn.

**Built**:
- `Light::ring` (`view.rs`, `RING_LIFT` in `view.wgsl`): a band of light
  either side of a circle, lit as from a light `RING_HEIGHT` (1.2 cells)
  over the circle's nearest point, plus `RING_GLOW` (0.4) of its colour
  glowing of itself so it reads on dark ground. One light a ripple; a ring
  of point lights would have filled `MAX_LIGHTS` (64). Radius 0 makes a
  disc (the pools).
- `heal_light` (`draw.rs`): a held crystal someone heals by beats every
  `HEAL_BEAT` (1 s, game time; `cover.rs`). It flares (`BEAT_FLARE`
  0.18 s), and a crest of light runs out past its farthest healer over
  `BEAT_RUN` (0.75 s), two fainter echoes `ECHO_GAP` (0.13 s) behind.
  Each healing soldier stands in a pool of light (cyan by a crystal, mint
  away), as bright as its healing, that swells as the crest passes under
  it, and its figure is lit with it (`Marks::heal_since`). Away from a
  crystal the pools swell on the beat itself.
- Sound (`GrainKind::Mend`, `sound::world`): on each beat while squads
  heal, a warm swell near 200 Hz rising 8% as it rings (1.1 s, a breath of
  air low-passed at 3 kHz, reverb 0.55), louder with the healing (full at
  eight soldiers at a crystal's rate), from the healing soldiers' middle.
  Kept under 1 kHz after his 11-28 "thin and harsh ... ding ding ding".
  Checked in the film's recording: 185-225 Hz energy peaks within 0.1 s
  of each whole game second (10.0 to 14.0).

**Dropped** (all his rejections on 12-04): Glow, Threads, Motes and their
five styles each (#1183, #1186); streams Draw, Beam, Flow and sparkles
Twinkle, Pluses, Confetti (#1189); Pulse, Gather, Numbers (the directions
branch). `HealRules::{look, stream, spark, fx}`, Shift+L and Ctrl+L, the
motes and numbers are gone from the code.

**Frame cost**: per pixel, a ring light is one more turn of the lights'
loop (three a beating crystal, one a healing soldier, within `MAX_LIGHTS`);
pixels outside a ring's band leave on a squared-distance test before the
square root. Not timed on the 1070.

**Filmed**: `run=1:1 mode=squads hand=idle card=buy28/form/blob/wounded/heal`,
game seconds 10.5 to 14.43 at 15 a second, `centre=squad,12` and `,6`,
`sound=` for the audio (cut to the same 4 s).

- `index.html`: the page ([Artifact](https://claude.ai/artifact/LYCVWko41KkxwkfNHCZ8di)).
- `heartbeat-zoom12.mp4` (with sound), `heartbeat-zoom6.mp4`, `heartbeat-still.jpg`.
