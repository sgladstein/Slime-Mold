# Adversarial review of the music (2026-12-02)

Asked by the owner (12-02 17:07Z: "Run a sub-agent adversarial review of
your music"). A fresh reviewer, given the code and the reports but not the
author's conclusions, rendered all five versions (today, hook, lift, theme,
riff) and per-part stems, and measured them in numpy/scipy. The shipped
`assets/music/any/*.ogg` match a fresh `stems.py` render (correlation
0.998-0.9997). The author checked findings 3, 6 (the brief's chords) and 7
in the code: they hold.

## Findings, worst first

1. **High: one 10 s bed for two hours** (measured). Everything but the tune
   is one 4-bar cycle played six times: non-tune 4-bar blocks match at
   0.89-0.90 spectrogram similarity in fight and peak (a one-beat-shifted
   control: 0.31-0.45). Plucks play one 8-note figure for all 24 bars; the
   drums the same bar 24 times. Over a 2-hour run: ~120 loops, ~720 passes
   of the bed, ~600 hearings of the hook's call. Fix: 8-bar sections with
   two takes each, shuffled; drop one element in the last bar of each 8;
   lead out one pass in three; per-biome folders.
2. **High: the versions differ only in a part you barely hear** (measured).
   Non-tune difference hook vs today: -23 dB (fight), -26 dB (peak). The
   tune is -8.1 dB (fight) and -10.7 dB (peak) of the hook layer's energy;
   drums alone sit at -2.5/-1.9 LU of the whole layer. In 1-4 kHz the square
   lead wins its band in 53% of 0.1 s windows in fight, 33% in peak. The
   README's "lead 1-2 dB over the accompaniment" is false for build (-2.7),
   peak (-1.1). Lead (G4-D5) sits inside the plucks (C4-C6, 16ths); peak's
   counter-line (G4-A5) is a second melody in the same octave. Catchy calm
   is less melodic than today's (tune -8.4 LU of the layer vs -4.6). This
   explains "relatively similar". Fix: drums -5 dB in fight/peak, lead +4 dB,
   plucks thinned or an octave up under the lead, counter-line moved; test:
   margin >= +3 dB in 90% of windows.
3. **High: clicks from cut-off notes in every layer, shipping now**
   (measured; confirmed in code: `music.tone()` and `kick()` render a fixed
   length with no end fade). Calm bass stops at 21% of peak, today's tune
   12-23%, taiko 17%, counter-line 25%, sub drop 30%. Calm: a burst above
   2 kHz at every bar line, 25 dB over calm's own high end. Fix: render to
   -60 dB (`a + 6.9 r`) or a 10-20 ms raised-cosine tail; sub drop 2.5 s.
4. **Medium: a headphone low end, and a calm layer of sines** (measured).
   Bass energy above 200 Hz: calm 0.1%, build 0.3%, fight 8%; drums 87-99%
   below 100 Hz (a bare sine kick); 27-34% of build/fight/peak under 60 Hz.
   `tone()` tilt `1+3(1-bright)` leaves calm near-pure sines (0.2% of energy
   above 1 kHz). Fix: saturated upper bass layer, kick click and 150-200 Hz
   body, high-pass under 35 Hz, brighter calm plucks or a filter sweep.
5. **Medium: the heartbeat on the 8th limps** (code, simulated). A
   free-running 60-150 bpm beat delayed to the next 8th gives gaps of
   1,2,1,1,2 8ths at 130 bpm; the dub (0.19 s) flams with the build stem's
   (0.22 s). Fix: heart tempo from musical values (64/96/128/192 bpm), dub
   at 0.22 s.
6. **Medium: harmony clashes that ship, and a brief on the wrong chords**
   (from the note lists). Today's tune is a semitone off the plucks' scale
   for 48% of its length, 18 times on strong beats (E over C minor bars 2,
   6, 10, 14; B over D minor bars 3, 7, 15). The snare's pitched body (E3)
   is out of scale in 12 of 24 bars. Theme: G over D major on bars 7, 15,
   23. research.md plans stingers on "Em-C-G-D"; the loops are Em-Cm-Dm-Am.
   The coin and win alerts land a semitone off over Cm/Dm bars. Fix: ship a
   fixed-harmony version, unpitched snare, a `chord_now()` for stingers.
7. **Medium: the mixer does not play what the game plays** (code). The game
   now holds one layer with hysteresis and changes on bar lines; the mixer
   blends by `weights()` at once (heat 0.5 = half build, half fight, never
   heard in game). "Lead echo and grit" changes two things at once; cards.py
   swaps channels of a near-centre lead (effectively mono) where the page
   pans ±0.8; the pump ducks on every beat, also in lift's half-time bars.
   Fix: port `layer_for` and bar timing to the page, split the switch, pan
   the card, drive the pump from each version's kick times.
8. **Low-medium: entries mid-phrase** (code). Planets start mid-loop (the
   review's fix 6, restart on landing, was not done); a layer can change up
   on any bar, jumping today's tune an octave build→fight and swapping the
   catchy lead's voice calm→build. Fix: bar 1 on landing, up-changes every
   2 bars, one octave and voice for the tune.
9. **Low: the hook is weaker than described** (code, judgement). Pluck
   accents (3+3+2 in 8ths) and hook (3+3+2 in 16ths) meet on two steps; the
   top note D5 is on a weak 16th; every call starts and ends on G4. Fix: a
   held D5 on a downbeat once every 8 bars; line the accents up.

## The reviewer's first three
1. Click-free note endings and a full-length sub drop.
2. Remix fight and peak so the hook is heard (drums -5, lead +4, plucks off
   its register, counter-line moved), on a fixed-harmony version.
3. Structure against fatigue: shuffled 8-bar sections, element drops, lead
   rests, bar 1 on landing, heartbeat on a musical tempo.
