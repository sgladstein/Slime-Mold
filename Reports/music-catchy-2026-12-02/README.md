# Catchier music, 2026-12-02

The owner, 12-02 00:23Z: "review the game music to improve upon it. I Like
it. We don't need a change in vibe/style, but it needs to be better or
catchy."

**A composer's read of round two** (`assets/music/make/stems.py`, the loops
in `assets/music/any/`):

1. The tune runs in 5-bar phrases (40 beats, twice a loop) over a 4-bar chord
   cycle, so it lands on a different chord each time and never ends where the
   harmony does.
2. It clashes with the plucks. The plucks play a minor pentatonic on each
   chord root (E, C, D, A minor, so C minor is C Eb F G Bb); the tune is plain
   E minor and sings E and B over it, a semitone off.
3. No hook: every note on the beat and two to four beats long.
4. No repetition or development: one 8-note arpeggio figure for the whole
   minute, the tune twice and nothing else.
5. The tune is a soft, dark tone under brighter plucks.

**Four versions** (`assets/music/make/catchy.py`), each a full set of four
layers on today's 60 s, 24-bar grid, same key, tempo and parts:

- B hook: a two-bar hook (G B A G on E minor, G C Bb G on C minor), an
  answer that ends open then closed, plucks accented 3-3-2, a gliding
  lead with vowel formants; bars 17-20 rest.
- C hook with a lift: B, then the hook in long notes climbing C, D, E, B
  minor over bars 17-24, drums half-time under the climb and a roll back
  in, a harmony line on the hook's second pass in a fight.
- D today's tune tightened: its opening bar kept, cut to 4-bar phrases; the
  C and D chords made major pentatonic (inside E minor) so it stops
  clashing; a syncopated bass.
- E riff: a one-bar syncopated bass riff on each chord, doubled by the
  plucks in a fight, a short chant on top.

The lead sits 1-2 dB over the accompaniment in the 300-5000 Hz band (round
two's tune sat under it). Game-level loudness of an 86 s tour through the
layers (the game's crossfade, calm scaled to `CALM_RMS`): today -16.0 LUFS,
B -15.6, C -15.8, D -15.5, E -14.3. The page's clips are matched to -18.

**Version 2** (owner 12-02 02:19Z: "The original is very electronica
sounding which I like. I don't like the new bell sound in all the new
music."): the calm layer's struck bells and the vowel-formant 'wet' lead are
gone; the tune plays on round two's own voice (`LEAD=tone`, the default),
and three 36 s clips of B's hook compare that voice with a saw lead and a
square lead (`LEAD=saw`, `LEAD=square`). Game-level tours now: today -16.0
LUFS, B -15.4, C -15.8, D -15.3, E -14.4.

Page: https://claude.ai/artifact/5KpXgNe6chpoPQyx8VyrxV (`index.html`, clips
in `a/`; db `answers`: `best`, `general`, `v-<id>` verdict and note, `v-lead-<sound>` for the leads).

**Round four, the plan** (owner 12-02 14:20Z: he picked the square lead; A
to E "all sounded good ... slightly different but relatively similar", hard
to pick parts; asked for research, an integration review and a better way
to review). Plan doc: https://claude.ai/artifact/XbmTKA1YGoWprNaXwTtti2.
`LEAD=square` is now catchy.py's default.

- [adversarial-review.md](adversarial-review.md): an independent reviewer's measured findings (12-02 17:07Z ask): one 4-bar bed for two hours, the tune buried in fight and peak, clicks from cut-off notes, harmony clashes, a mixer that blends layers the game no longer blends.
- [integration-review.md](integration-review.md): how the game drives the music today (heat, hold, crossfades, menus, planets), headless heat traces (the music sits in fight and big fight after 10-20 s) and nine ranked fixes.
- [research.md](research.md): the research brief (adaptive music, catchy melody, electronic
  production, planet variety, listening tests), with sources. Main point:
  the notes are not the deciding variable; sound, arrangement and mix are.
- **Mixer page** (`mixer/index.html`, https://claude.ai/artifact/RF49LhcYVBgHZ1xJaSVFx5):
  today, hook and lift (square lead) as stems (tune, plucks, bass, drums,
  extra per layer; `PARTS=` in stems.py and catchy.py, parts sum to the
  layer exactly), played in sync with the game's `weights()` on a fight
  slider, mute/solo/fader per part, "I like this"/"This bugs me" marks (db
  `marks`: version, second, bar, heat, layers, parts, note) and the mix per
  version (db `mix`). Stems (44 MB Opus) are not kept in the repo:
  `python3 mixer_stems.py OUT today hook lift` remakes them; `mixer/manifest.json`
  is the one the page was published with.

**Mixer, version 2** (owner 12-02 15:29Z: "Let me know when all the updated
music is up in the mixer"): all five versions (today, hook, lift, theme,
riff; the last four with the square lead), plus two live switches in the
page: **Pump** (bass, plucks and extras dip under each fight kick, depth 0.5
on the bass and 0.3 on the others, 0.11 s release, scaled by the fight and
big-fight weights) and **Lead echo and grit** (tanh drive 2 scaled back to
the same RMS, then a ping-pong echo on the dotted 8th, 0.42 a repeat,
darkened to 3.5 then 2.8 kHz). Switches save with the mix (`fx`) and with
each mark. [cards.py](cards.py) renders the same changes offline as 8-bar
A/B clips of the fight layer, loudness-matched at -19 LUFS (a first try at
-16 was peak-capped and missed the match by up to 1 dB).

**After the adversarial review** (12-02 17:07Z ask, [adversarial-review.md](adversarial-review.md)):
note ends fade (`music.tail`, the shipped loops re-rendered, PR #1117); a
fight mix in catchy.py (`FIGHT_MIX`: drums -5 dB and the tune +3 dB in fight
and big fight, the plucks to 8ths while the tune sings, the big fight's
counter-line an octave down). Share of 0.1 s moments the tune beats the rest
in 1-4 kHz on hook, fight / big fight: 49 / 33% before; drums and lead
alone 73 / 67%; with the plucks thinned and the counter down 85 / 83%
(plucks an octave down instead: 87 / 87%, kept as an option for its mud
risk). Mixer version 3: all five versions re-rendered, one layer at a time
changed on bar lines as `score.rs` does (the slider no longer plays blends
the game never plays), echo and grit as separate switches (cards.py too,
its echo now panned), and the pump on each version's real kicks
(`half_bars` in the manifest).

**Shipped** (owner's card 12-02 22:24Z: "Hook, square lead"): `TAKES=b,c
python3 catchy.py OUT hook`, encoded vorbis 128k 48 kHz into
`assets/music/any/` (main take plus `-b` and `-c`, 8.9 MB); the game loads
"4 layer(s), 60 s ×4, 3 take(s)".

**The game's music fixes** (from the integration review): the music's
danger counts aim inside half the reach or slime on a soldier, off screen
too; one layer at a time with hysteresis, changed only on bar lines (up next
bar, down next 4-bar phrase); an ended planet settles in a few seconds
(`MUSIC_SETTLE`), menus hear no fight; the squad's heartbeat waits for the
loops' next 8th note. Headless, greedy bot, 5 s samples, before → after:
planet 1 (240 s) calm/build/fight/peak 8/2/76/14% → 10/8/73/8%, samples in
a two-layer blend 45% → 0%, mean heat 0.48 → 0.35; planet 2 (165 s)
6/0/3/91% → 6/3/6/85%, blends 21% → 0%. The greedy bot fights all planet,
so the fight layers still lead; a per-planet scale for the heat is left for
later.

**Round five** (12-03, "More now": the review's four open items). Game
side (`score.rs`, `synth.rs`, `world.rs`): a new planet starts the loops at
bar 1 (`Cue::Landed`; the menu's loop used to run on into the landing); up
changes on 2-bar lines; the heartbeat moved into the bank (`SoundCmd::Pulse`)
at 64/96/128 a minute, a beat every 6/4/3 16ths counted from the last (gaps
all 4 at 96 in the test, never the old 1-2-1 limp), dub 0.22 s; stingers
(`Cue::Won/Lost/Core`) in a square voice on the bar's chord (`LOOP_CHORDS`)
from the next beat, the bells only with no loops heard; coin, cash and buy
notes on the bar's chord. Loops (`catchy.py`, `SMALL`): a driven copy of the
bass at 180-1500 Hz, a 170 Hz body and a click on the kick, nothing under
35 Hz. Through a laptop-like 200 Hz 4th-order high-pass, the bass alone
keeps -24.3 → -6.0 dB (calm), -21.5 → -6.2 (build), -9.9 → -5.0 (fight),
-9.1 → -4.6 (big fight); the fight kick alone -23.4 → -15.7 dB. A first cut
of the bass copy (2nd-order slope) added low end, not harmonics (calm share
under 150 Hz 45 → 60%); 6th order fixed it (41%). Main-take LUFS before the
game's calm scaling: calm -24.1 → -23.1, build -20.5 → -20.1, fight -19.2 →
-18.6, peak -18.0 → -17.6, so against calm the fight layers sit 0.4-0.6 LU
lower than before.

**Round six: his 12-03 playtest** (04:37Z: "I like the square lead coming
in occasionally, but it is too much repeated over and over for most of the
game"; review the music of the playtest; "the transitions between the calm
and fight could be better"; "different sound for my base getting attacked
that would actually be informative"). His play logs (build ced0641, the
round-five music) replayed headless with the new `LARDER_REPLAY_MUSIC`
(the listener and bank as the window runs them, on the squad; the GPU
replay drifts: planet 1 ended in a wipe at 5:23 where he won at 7:12, so
the later minutes are approximate). Planet 1, 323 s: calm only the first
25 s, build 110 s, fight 188 s, the big fight never; five build/fight
changes; the tune in about two sections in three of build and fight; the
heartbeat in 263 s (81%); walls gnawed in 105 s and six buildings lost
with nothing but their crunch. Planet 2 (04:22Z try, 130 s): calm 15 s,
build 45 s, fight 70 s, heartbeat in 92 s.

Changes, the same replay after: the tune as its own track over the bed for
an occasional section (`LEAD_CHANCE`; catchy.py `LEAD_STEM`): 80 of 323 s,
four entries (81 s, the first climb into the fight, then 141, 201, 301);
the heartbeat on slime touching a soldier only (`PULSE_FLOOR` 0.25): 23 s
(0.5 gave 6 s while 13 soldiers fell); transitions: a riser into each climb,
a crash and boom on the line, a down sweep and a 2 s fade going down; the
base alarm (`AlertKind::Base`): 13 alarms in 323 s, backing off 6 → 30 s
through a long siege. The bed's louder layers are raised 1.1 dB so they
stand to calm (which lost its soft tune) as before. Files: 16 in
assets/music/any (main, -b, -c, -lead per layer), 11.7 MB.
