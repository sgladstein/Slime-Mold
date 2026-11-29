# Music loops, 2026-11-28

**Directions** (`directions.html`, page https://claude.ai/artifact/MkaYha4F4ymwzod3mbqWhe;
its clips are not kept, the generator is `assets/music/make/music.py`): four
code-made sketches, each 60 s alone (calm, a fight building, easing) and
30 s under a planet 2 fight in mix E, beside today's pad: A alien horror,
B military tension, C wet bio-synth (96 bpm plucked arpeggio, filter opening
with tension, squelch bass, a drum machine in the fight), D a sparse theme
(a slow A minor tune over a pad). The owner, 15:10Z: picked C, "C and D are
best so far. But still need improvement"; card 15:14Z: stay code-made for
now, gen-AI to be tried by him later.

**The loops** (`index.html`, clips in `a/`, page
https://claude.ai/artifact/V6nq6wBYRpgAyyzHDoUa5A): C with D's theme moved
into E minor at 96 bpm, rendered as three 60 s loops at fixed tension (calm
0.1, build 0.5, fight 0.95; `assets/music/make/stems.py`), reverb wrapped
round so each loops without a seam. The game plays them from
`assets/music/any/` (`sound::music`), fading by tension. Calm, build and
fight measure -22.7, -19.2 and -16.3 LUFS as made.

Planet 2, seed 1, squads bot, 90 s, mix meter: the score -5.0 dB with the
loops against -3.8 with the pad (the loops are scaled so their calm layer
sits at the pad's level, `CALM_RMS`); every other source unchanged. Clips
are loudness-matched to -14.8 LUFS.

**Round two** (`index.html`, same page, version 2; round one's page is
`round-one.html`). The owner, 21:45Z: "better, keep going"; "fight and
building sound too similar. Fight music should also scale to the intensity
of the fight. Make sure everything transitions well ...". Four layers now
(calm, build, fight, peak; `assets/music/make/stems.py`), each adding what
the one under lacks: build is a pulsing bass, a heartbeat and a riser with
no drums; fight brings the drums and the theme an octave up; peak adds
taiko, a saw counter-line and rolls. As made: -24.9, -22.3, -19.8, -17.8
LUFS. The heat now adds kills a second (log, full at 150) and slime on the
soldiers to the danger, and the music holds its peak 12 s before falling
over 10 s. Planet 2 seed 1, 90 s: heat mean 0.57, most 1.00; the lull at
45 s (heat 0.05) kept the fight layer; score -5.7 dB in the mix meter.
