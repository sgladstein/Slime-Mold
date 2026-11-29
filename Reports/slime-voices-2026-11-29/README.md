# Slime voices, 2026-11-29

The owner, 05:05Z: "music is so much better. the slime sound needs an
overhall and probably quieter except maybe during attacks".

**Built**: the slime's breathing drone (`WorldListener::body`) was at its
full level all planet: 22% of a planet 2 fight's energy (`mix: voice -6.5
dB`, second only to the music). It now sits at `VOICE_REST` 0.2 (14 dB
down) unless the slime attacks (`WorldListener::attack`): walkers biting a
soldier (`TOUCH_FULL`), a raid marching, or a kick from a raid, surge,
mini-boss or wall bite fading over `ATTACK_FADE` 6 s; up in 0.5 s, down in
4 s. Planet 2 seed 1, squads bot, 90 s: voice -6.5 -> -9.3 dB in the mix
meter. That bot is in contact most of the fight (attack mean high: 0.45 at
8 s, 1.0 at 12 s, 0.2-0.8 after), so the drop there is small; at rest it is
the full 14 dB.

**Directions** (page https://claude.ai/artifact/1s4KZKSfnPXSsuBgT1KY39,
`index.html`, clips in `a/`, generator `slimevox.py`, numpy): four sketches
driven by the game's logged attack curve, each alone (30 s: rest, an attack
10-20 s, rest) and under the same fight with every slime sound muted (a
local switch, not committed), at the bed's loudness less 5 dB: A deep
creature (breath, a growl opening in an attack, snarls), B wet and gurgling
(bubbles pouring, slaps, a sucking stream), C hive (clicks and a swarm
buzz), D whispers (a hissing chorus, glassy shrieks). Rest against attack
as made: A 31 dB, B 19 dB, C 40 dB, D 26 dB.
