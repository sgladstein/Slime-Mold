# Plasmodia music: research brief (2026-12-02)

Timings assume 96 bpm. One beat is 0.625 s, one bar is 2.5 s, 4 bars are 10 s and 8 bars are 20 s. A 60 s loop is 24 bars, which is three 8-bar sections.

**The main finding.** Four rewrites of the notes "sounded relatively similar". That points to the notes not being the deciding variable. In the calm layer the tune is quiet, and in the other layers it is probably buried under plucks and drums. I have not heard the renders, so this is a guess. If it holds, sound, arrangement and loudness dominate what he hears. Sections 2, 3 and 5 each turn this into rules.

## 1. Adaptive structure

**Principles and rules**

1. **Vertical layering fits a continuous "heat" value. It is immediate, but it can break phrasing.** Several sources treat it as the right tool for intensity. They also warn that each layer must stand on its own as "a complete musical thought".
   - **Rule:** keep the four layers. Each layer, soloed, must still contain the hook in some form, plus bass and a rhythm. No layer may be pure texture.
2. **Transitions should land on musical boundaries.** Horizontal systems switch only at marked beats, bars or phrases, and smaller segments respond faster.
   - **Rule:** a rising heat change starts its fade on the next downbeat, which is at most 2.5 s away, and fades over 1 bar.
   - **Rule:** a falling heat change waits for the next 4-bar boundary and fades over 2 bars.
3. **Prevent flip-flopping.** One thesis case study uses a cooldown timer to stop rapid back-and-forth between states.
   - **Rule:** use hysteresis. Enter "fight" at heat ≥ 0.6 and leave it only below 0.4.
   - **Rule:** hold a layer for at least 8 bars (20 s) after heat falls before it may drop.
   - **Rule:** when a fight ends, settle the way Hades does, to bass only or bass plus one part for 4–8 bars, rather than snapping to calm.
4. **Stingers mark events, land on strong beats and must fit the harmony underneath.** Sekiro's stingers land on strong beats. Sackboy's "success" melody blends with every segment it plays over.
   - **Rule:** render 1–2 bar stingers for boss arrives, wave starts, planet won and planet lost. Quantise each to the next beat; the boss stinger waits for the next downbeat.
   - **Rule:** duck the bed by about 6 dB while a stinger plays.
   - **Rule:** build every stinger from the chord that is playing in that bar. Render one version per chord in the 24-bar progression, unless a note is common to every chord. In an Em–C–G–D progression, no note is.
5. **Silence and entry timing are tools.** Into the Breach's first build played music almost constantly, and the composer found it tiring. Mech placement now has ambience only, and battle music starts as the last mech lands.
   - **Rule:** music starts on a game event, such as the drop landing or first contact, not when the planet loads.
   - **Rule:** the shop and the map screen get ambience or a sparse layer, not the full loop.
6. **Repetition is the fatigue risk.** Game Developer's guideline: 2 repeats are fine, 3–5 are risky, and more than 5 is bad. Fixes are silence after about 3 repeats, versions with and without the melody, reordered sections and a shuffled playlist. Hades picks its stems at random at the start of each chamber "to keep things fresh". A 2-hour run on one 60 s loop is about 120 repeats.
   - **Rule:** split the 24 bars into 8-bar sections A, B and C, and render 2 versions of each.
   - **Rule:** on each pass, pick the next section at random, never repeating the previous version.
   - **Rule:** mute the lead on 1 pass in 3.
   - **Rule:** after 3 calm loops with no heat change, fade to bass and pad, or to silence, for 1–2 loops.
7. **Reference games**
   - **FTL:** every track has an explore version and a battle version of the same piece.
   - **Risk of Rain 2** (electronic and prog): each stage has its own track plus a stage boss track for the teleporter event.
   - **Spyder and Sackboy:** pure layers, and a hybrid of segments plus layers.

**Sources**
- https://www.gamedeveloper.com/game-platforms/pure-vertical-layering-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
- https://www.gamedeveloper.com/audio/horizontal-resequencing-and-dynamic-transitions-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
- https://www.gamedeveloper.com/game-platforms/hybrid-horizontal-vertical-structure-for-game-music-composers-from-spyder-to-sackboy-gdc-2021-
- https://etheses.whiterose.ac.uk/27365/1/Chapters/Chapter%203/Chapter%203.html
- https://gamedeveloper.com/audio/rethinking-the-audio-loop-in-games
- https://www.lacedrecords.com/blogs/blog/how-rock-band-influenced-hades-soundtrack
- https://www.pcgamer.com/how-i-made-into-the-breachs-soundtrack/
- https://kotaku.com/any-place-is-where-i-want-to-be-when-i-m-listening-to-f-1845787274
- https://riskofrain2.wiki.gg/wiki/Soundtrack

## 2. A catchy, memorable melody

**Principles and rules**

1. **Repetition with variation.** In Undertale's main theme, one phrase repeats exactly, and another keeps its rhythm while its pitches change. Winifred Phillips repeats a four-chord core 14 times in one theme to give it "mnemonic heft".
   - **Rule:** the hook is a 1–2 bar motif in the form A A′ A B. A′ keeps A's rhythm and changes 1–2 pitches.
   - **Rule:** the hook sounds in at least half of all bars, across all layers combined.
2. **Common shape plus one surprise.** In the earworm study, catchy tunes were faster, followed a common contour (the first phrase rises, the second falls), and had one unexpected leap or more repeated notes than usual.
   - **Rule:** the first 2 bars rise and the answering 2 bars fall.
   - **Rule:** include exactly one leap of a 6th or more per 4 bars, resolved by a step in the opposite direction.
   - **Rule:** use a 16th-note pickup or repeated notes for drive, since 96 bpm is moderate.
3. **Narrow range and few pitches.** Keep the range within about a 9th, use mostly steps, and use 4–7 distinct pitches. Undertale's theme uses 4.
   - **Rule:** the range is at most 14 semitones and the hook uses at most 5 distinct pitches. E minor pentatonic is a safe palette.
4. **One climax.** The climax is the highest note, on a downbeat and held longer than the notes around it.
   - **Rule:** the top note appears once per 8 bars, on beat 1, and lasts at least 2 beats.
5. **The bass works as a counter-line.** Mix parallel, oblique and contrary motion between bass and lead.
   - **Rule:** in the bass riff, at least a third of the hook's moves are in contrary motion to it.
   - **Rule:** call and response means the lead plays 2 bars and the plucks or the saw answer in the lead's rest. Never fill both at once.
6. **Leitmotif across the game.** In Phillips's game, the core chords return in stealth play and in the menus. Celeste combines its themes into a "megatheme" for the finale. Hollow Knight changes the pitch, pace, rhythm and instrumentation of the same melody for its bosses. Dead Cells' last level reprises and remixes earlier themes.
   - **Rule:** one theme, heard on the menu, on every planet in that planet's variant, slowed and distorted for bosses, and in full on the final planet.

**Sources**
- https://medium.com/the-sound-of-ai/what-makes-a-great-melody-7-lessons-learned-from-undertale-75c776054445
- https://www.apa.org/news/press/releases/2016/11/earworms (Jakubowski et al. 2016)
- https://gamedeveloper.com/audio/game-composers-and-the-importance-of-themes-repetition-in-game-music-pt-2-
- https://medium.com/@kuraine/one-year-later-on-continuing-and-concluding-the-score-to-celeste-96262b2f66a0
- https://blogs.tuni.fi/playlab/game-related-media/when-the-music-shapes-half-of-your-experience-leitmotif-in-hollow-knights-soundtrack/
- https://lacedrecords.com/blogs/news/interview-dead-cells-composer-yoann-laulan-on-scoring-a-rogue-souls-vania

## 3. From "demo" to "produced"

**Principles and rules**

1. **The lead needs movement and bite.** Narrow the pulse width for a nasal tone that cuts through. Add vibrato at about 7 Hz that fades in after about 200 ms, a short glide into notes, a slight attack to stop clicks, and "a little distortion, a lot of the time".
   - **Rule:** keep the square lead he chose.
     - Pulse width drifts between 50% and 30% over 4 bars.
     - Delayed vibrato: 6 Hz, ±12 cents, starting 200 ms into notes longer than 1 beat.
     - 40 ms glide on legato steps.
     - 4 ms attack.
     - Soft tanh saturation.
   - **Rule:** add an echo at a dotted 8th (469 ms) at −12 dB, high-passed at 300 Hz.
2. **Clarity comes from fewer parts and separated registers.** Masking and clutter are the top signs of an amateur mix, and the fix is to remove parts. The other fixes are to give parts their own register and to put sounds that would compete on different beats (downbeat versus offbeat).
   - **Rule:** at most one part per octave band at a time.
   - **Rule:** no two parts share both their register and their rhythm.
   - **Rule:** while the lead plays, its band (1–4 kHz) carries at least 3 dB more energy than all other parts combined. This is my own check, and numpy can measure it per render.
3. **Width and space.** Keep everything below about 200 Hz mono. Width works by contrast against a solid mono core. Reverb and delay sends rise in intense sections.
   - **Rule:** the kick, the bass and the lead stay mono and centred. The plucks, hats and pads go wide.
   - **Rule:** low-pass the reverb returns, and set a 30 ms pre-delay on the lead.
   - **Rule:** add a mono-sum test: the mono fold-down must lose less than 1.5 dB.
4. **Sidechain pump gives electronica its breath.** Duck the bass and pads on each kick by 3–6 dB with a release of about one 8th note (310 ms). In the calm layer, which has no kick, keep a silent trigger on the quarter notes.
5. **The energy curve is shaped on 8-bar boundaries.** A flat line gives the listener "nowhere to go". Builds stack rising pitch, denser rolls and an opening filter. Taking one element out in the last bar of a phrase resets the ear. A second drop must differ from the first.
   - **Rule:** in each 8-bar section, add or remove exactly one element.
   - **Rule:** the last bar of every 8 drops the hats or the bass.
   - **Rule:** in the build layer, the plucks' low-pass filter opens from about 800 Hz to 8 kHz across 4 bars and resets on the downbeat.
6. **Over-compression and sterility sound flat.** Leave dynamic range and some imperfection.
   - **Rule:** add ±4 ms timing and ±10% velocity randomness to the plucks and hats.
   - **Rule:** each heat layer is about 3 dB louder in short-term loudness than the one below. Measure it; don't limit to equalise.

**Sources**
- https://www.musicradar.com/how-to/fix-an-amatuer-sounding-mix-to-sound-pro
- https://splice.com/blog/?p=18341
- https://musicradar.com/how-to/10-tips-stereo-width
- https://beatkitchen.io/guides/electronic-music/06-arrangement-and-energy/
- https://musicradar.com/how-to/10-ways-for-electronic-music-producers-to-create-better-arrangements

## 4. Variety across planets, one identity

**Principles and rules**

1. **Ramp the tempo with depth.** Crypt of the NecroDancer orders its songs "in ascending tempo across zones and levels". Its alternate soundtracks match the original length and BPM.
   - **Rule:** use a tempo ladder per biome folder, such as 92, 96, 100, 104 and 108 bpm. Keep 24 bars per loop so the layer engine is unchanged; only the loop's length in seconds changes.
2. **Each place gets its own pair of tracks.** In Risk of Rain 2 every stage has its own track and its own boss track. In FTL every track exists in an explore version and a battle version.
   - **Rule:** each biome folder holds a calm-to-peak set plus its own boss variant of the theme.
3. **Change the surface and keep the core.** Celeste's chapter 9 uses new textures, then brings back "the traditional Celeste synth lead and drums". Hollow Knight varies pitch, pace and instrumentation.
   - **Rule:** each biome keeps the hook's rhythm and contour and changes at most two of the following:
     - **Mode:** E Aeolian, E Dorian, E Phrygian or E harmonic minor.
     - **Rhythm feel:** straight, swung 16ths, half-time, or a 3+3+2 grouping.
     - **Pad and pluck timbre:** FM bells, a noisy saw, or a glassy sine.
   - **Rule:** the square lead stays the "home voice". It appears on the menu, in every peak layer and on the final planet.
4. **The last level reprises earlier themes,** as in Dead Cells and Celeste.
   - **Rule:** the final planet's fight layer quotes each earlier biome's variant in turn.

**Sources**
- https://en.wikipedia.org/wiki/Crypt_of_the_NecroDancer
- https://riskofrain2.wiki.gg/wiki/Soundtrack
- https://kotaku.com/any-place-is-where-i-want-to-be-when-i-m-listening-to-f-1845787274
- https://medium.com/@kuraine/one-year-later-on-continuing-and-concluding-the-score-to-celeste-96262b2f66a0
- https://blogs.tuni.fi/playlab/game-related-media/when-the-music-shapes-half-of-your-experience-leitmotif-in-hollow-knights-soundtrack/

## 5. Testing music with one non-expert listener

**Principles and rules**

1. **Pairwise choice beats rating scales for noise and fatigue.** Direct ratings suffer from listeners calibrating the scale differently. The cost of pairs is n(n−1)/2 comparisons, but sorting procedures cut that.
   - **Rule:** use blind A/B forced choice between exactly two clips that differ in one variable.
   - **Rule:** with more than 4 variants, run an insertion-sort or Swiss tournament, never a full round-robin.
2. **Clips must be short, loudness-matched and blind.** This is standard listening-test practice, because a louder clip tends to win. No source fetched for it.
   - **Rule:** clips are 8 bars (20 s), matched to within 0.5 LU, with labels hidden and order randomised.
   - **Rule:** play each pair twice in swapped order. If his two picks disagree, the difference is below his threshold, so stop iterating on that variable and move to a bigger one: sound, arrangement or mix rather than notes.
3. **MUSHRA is for experts judging degradation**, using a hidden reference and anchors.
   - **Rule:** don't use it for taste. Borrow only the hidden duplicate: put one clip in twice to check that his choices are consistent.
4. **Time-stamped button presses work.** Salimpoor et al. had listeners hold buttons for pleasure levels. Over 80% of 310 chills fell at self-reported peak pleasure, and pleasure ratings rose about 3–6 s before a chill.
   - **Rule:** offer a single "I like this" key while he listens to the full 60 s loop or plays. Log the bar number (subtract about 1 bar for reaction time). Bars marked in two or more sessions are the material to reuse.
5. **A stem mixer answers mix questions, not composition questions.**
   - **Rule:** give him one page with per-layer and per-part faders over the live loop, and record his final settings. A part he pulls down is masking something, and a part he pushes up is under-mixed.
6. **Fastest path to clear decisions:**
   1. First, a loudness-matched A/B of big variables: the hook loud versus as today, the sidechain on versus off, and the produced lead from section 3 versus the current one.
   2. Then note-level A/Bs only on the winners.
   3. Then in-game "I like this" marks for the long term.

**Sources**
- https://arxiv.org/html/2508.17840v1
- https://en.wikipedia.org/wiki/MUSHRA
- https://pmc.ncbi.nlm.nih.gov/articles/PMC2759002 (Salimpoor et al. 2009)

**Not verified:** I could not confirm how DOOM 2016's music system works or how Hotline Miami handles its music, so neither is cited as a reference. The FTL crossfade mechanics are known only as explore and battle versions of each track. The numeric settings marked as rules are starting points for tuning, not values taken from the sources, except where a source gives the number.
