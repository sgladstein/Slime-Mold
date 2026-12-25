---
title: Sound
kind: look
status: current
updated: 2026-12-22
sources:
  - Reports/kit-sounds-2026-11-24/README.md
  - Reports/larder-sound-2026-11-12.md
  - Reports/mould-sound-2026-11-10.md
  - Reports/music-bed-2026-11-22/README.md
  - Reports/music-catchy-2026-12-02/README.md
  - Reports/music-loops-2026-11-28/README.md
  - Reports/slime-voices-2026-11-29/README.md
  - Reports/sound-mix-2026-11-28/README.md
  - Reports/sound-pass-2026-11-20.md
  - Reports/sound-review-2026-12-22/README.md
code:
  - ATTACK_FADE
  - BAL_GUN
  - BASE_GAP
  - CALM_RMS
  - CHEW_GAP
  - CRACK_GAP
  - Cave
  - Creature
  - DEFAULT_MASTER
  - Ear::far
  - FAR_LP_HZ
  - FIGHT_KILLS
  - FULL_KILL
  - GunVoice
  - HEART_DUB
  - Health
  - LAYER_HYST
  - LEAD_CHANCE
  - LOOP_CHORDS
  - LOUDNESS_LAW
  - Listener::hear
  - MOODS
  - MUSIC_HOLD
  - MUSIC_SETTLE
  - Music
  - PIECE_MIN
  - PIECE_SHARE
  - PULSE_FLOOR
  - PULSE_TEMPI
  - Pieces
  - RIPPLE_VOICED
  - RISE_GAIN
  - SCORE_LEVEL
  - SECTION_BARS
  - SETTLE
  - SHOTS_VOICED
  - SILENT
  - Score
  - TEXTURE_RATE_CAP
  - TOUCH_FULL
  - VERB_HP_HZ
  - VOICE_LEVEL
  - VOICE_REST
  - VoiceBank
  - WorldListener
  - WorldListener::attack
  - WorldListener::bangs
  - WorldListener::chew
  - WorldListener::pops
  - WorldListener::puffs
  - blow
  - density
  - full_kill
  - gun_layers
  - gun_sound
  - gun_voice
  - kill_weight
  - master_at
  - raise_priority
---

# Sound

## Now

On by default where the build has a device (macOS, Windows; Linux with
`--features audio-alsa`). Every sound is a count read off the game, and the
listener only reads, so sound on and off play the same game bit for bit.
The dish's sounds are in the [dish report](../../Reports/mould-sound-2026-11-10.md).

**Larder World** (`WorldListener`; Options' Volume, saved, via `master_at`;
O mutes, K the mould's voice) places
each sound by the camera's view (`Ear`), quieter and duller off screen
(`Ear::far`). Each gun has its own shot (`GunVoice`, `gun_sound`: crack,
punch, report, a bolt or pump), one a trigger pull, turrets under the
squad. A hit weighs the walkers it killed (`kill_weight`, `full_kill`);
kills pop; a pulse starts when mould is close or on a soldier
(`PULSE_FLOOR`, `TOUCH_FULL`); the mould has one breathing drone
(`VOICE_LEVEL`), and its cut-off pieces tear, wither and snarl
(`Pieces`). The economy, sirens, kit blasts and bullets in flight answer
too. Reverb is per sound and high-passed (`VERB_HP_HZ`). Tables:
[2026-11-12](../../Reports/larder-sound-2026-11-12.md),
[sound pass one](../../Reports/sound-pass-2026-11-20.md) (2026-11-20: the
gun 36-61% of the mix, was 4-9%; under 100 Hz 10-13%, was 34-41%). The
voice bank prints a mix meter under every recording (`SynthStats::mix`).
Since pass two the gun cards' payloads, raids, surges, mini-bosses,
buildings, the menus and the end of a planet sound too (`WorldListener::pops`,
`App::click_sound`).
The kit's own voices: [below](#the-kits-voices).
The balance and a wall being eaten: [below](#the-balance).
The slime's voice at rest: [below](#the-balance).
The music bed and the planet's air: [The score](#the-score).

Keeping it playing: [below](#keeping-it-playing).

## The balance

**The balance** (2026-11-28, the owner's pick, mix E of five on the
[mix test page](https://claude.ai/artifact/QomitqRZwbfeuX6Lo5hcPG)): every
command's level is scaled once in the voice bank, guns down 6 dB, hits
down 3 dB, the slime's drone, textures and grains up (`BAL_GUN` and its
neighbours), and the music 9.5 dB up (`SCORE_LEVEL` 0.36). Before it a
planet 2 fight was 56% guns and hits, 8% music, 7% drone and 1-2% for
each other slime sound. **Guns down again** (2026-11-29, "They still
dominate"): `BAL_GUN` 0.5 -> 0.3 and `BAL_IMPACT` 0.7 -> 0.55, shots 10.5 dB
under where they were before E; a shot is a sharp transient, so it reads
louder than its share of the energy. **A wall being eaten** gnaws (`WorldListener::chew`,
`CHEW_GAP`), faster and louder as the slime bites harder, and a cell
worn through cracks (`CRACK_GAP`); silent when the biting stops.

**O mutes, P pauses** (2026-11-29): twice the sound "went out on a pause"
until a restart. O, beside P, sets the master to 0, which the silence
check (`device::SILENT`) counts as meant. A mute now says "Sound is off: O
turns it back on" on every pause, and the play log writes `sound key t=..
off`; the 10 s sound line shows `master=0.000`.

**The mixer and a quiet menu** (2026-11-30): Options has a Sound tab:
Volume, Music and air, then Guns, Hits, Slime voice and Other effects
(`settings::MIX_ROWS`, `SoundCmd::Mix`, `UserMix`), each 0-200% over the
balance above and saved like the volume. Under a menu only the music is
heard: the dish or round behind it is dropped to its score (`App::hear`).

**The slime's voice is a deep creature** (2026-11-29, his pick B4 of
four blends, after A of four directions and six creatures): the beast's
slow breath and a growl that opens in an attack, the gut's deep groans
and a slow low rumble (no bubbling), snarls on the worst moments, all in
the titan's long dark cave (`sound::creature`, `Creature`, `Cave`, RT60
6 s). `SoundCmd::Body` carries `attack` (`WorldListener::attack`; a
cut-off piece's charge). Its own rest is about 14 dB under its attack,
so `VOICE_REST` went 0.2 -> 0.6. Pages and sketches:
`Reports/slime-voices-2026-11-29/`.

**The slime's voice at rest** (2026-11-29): the breathing drone sits at
`VOICE_REST` (14 dB down) unless the slime attacks (`WorldListener::attack`:
bites on soldiers, a raid marching, a raid, surge, mini-boss or wall bite
fading over `ATTACK_FADE`); it was 22% of a fight's energy all planet.
Four voice directions await the owner's pick
([slime voices](../../Reports/slime-voices-2026-11-29/README.md)).

## The kit's voices

(2026-11-24, Direction) A mortar's launch is a
hollow thump and its shell whistles down into a crump; a hunter's is a
ringing crack with a bolt; a sprayer's sweep a hiss (`GunVoice::Mortar`,
`Hunter`, `Sprayer`; shells and sweeps heard as they are sent, `Game::shells`,
`Game::sprays`). A Mine clicks before its blast; a Line is one ripple of at
most `RIPPLE_VOICED` small thuds, not a Grenade's thud a blast; a Canister
clinks and hisses (`WorldListener::puffs`); a Dart thwips and squelches
where its lure mark lands. Every blow is weighed against the Grenade's by
its radius (`blow`: the square root of its area's share). Levels and
clips: [kit sounds](../../Reports/kit-sounds-2026-11-24/README.md).

## The score

(2026-11-22, `Score`, `MOODS`): a music bed and the
planet's air under all of it, on by default, its level the Options row
Music and air (saved as `music=`; 0% off). One mood a biome and one for
the menus: a slow pad in the mood's key and mode (four open chords, one
every 14-22 s, crossfaded), soft bells from the chord in play, and the air
(wind, a river, insects, drips, a rumble). It is the one sound that is not
a count off the game, a bend of the rule above made because the game was
gunfire and silence; its one input is tension (the pulse's danger, plus a
little for a slime grown past its start), which opens the pad's filter,
brings a low drone and a faint high beating pair, and thins the bells.
`SCORE_LEVEL` puts it 11-13 dB under the mix on planets 1-3
([page](https://claude.ai/artifact/WnCC7JYYUsqLKQVxk2gxgH)). Hear a mood
alone with `cargo run --release --example scoreplay -- DIR`.

**Loops** (2026-11-28, `Music`, `CALM_RMS`): music from files takes the
pad's and bells' place, the air staying. `assets/music/<mood>/` (a biome's
name, `menu`, or `any` for every planet without its own) holds up to four
loops, `calm`, `build`, `fight` and `peak` (`.ogg` or `.wav`), made as one
piece on one bar grid; one playhead runs them all, and the fight's heat
fades between them (`music::weights`, equal power). The heat (the score's
`tension`, `WorldListener`) is the music's danger (aim inside half the
gun's reach or slime on a soldier, wherever the camera is; since 2026-12-02,
when any target in reach on screen kept a planet in the fight layers from
10-20 s on), the kills a second (log, `FIGHT_KILLS`) and the slime on the
soldiers, so the music follows how big the fight is, not only how near. It
rises in about 1.5 s and is held `MUSIC_HOLD` 12 s at its peak before it
falls over `MUSIC_FALL` 10 s, so a short spike or a lull keeps its layer; a
planet that is over drops the hold and falls over `MUSIC_SETTLE` 2.5 s, and
menus hear no fight. Since 2026-12-02 one layer plays at a time, chosen with
`LAYER_HYST` either side of each boundary and changed only on a bar line
(`MUSIC_BARS` 24 a loop): up on the next 2-bar line (every bar until
2026-12-03), down on the next 4-bar phrase, fading over about a beat up
(`LAYER_UP`) and a bar down (`LAYER_DOWN`). Each planet starts the loops
from bar 1 (`Cue::Landed`, sent by a new `WorldListener`; `Score::restart`
fades what plays out first). The squad's heartbeat (`SoundCmd::Pulse`) is
played by the bank on the loops' 16th grid at 64, 96 or 128 a minute
(`PULSE_TEMPI`: a beat every 6, 4 or 3 16ths, counted from the last, so
the gaps are even), its second thump `HEART_DUB` 0.22 s after, with the
build loop's own; with no loops it runs free. A won or lost planet and a
fallen slime core play a short stinger (`Cue`) in a square voice like the
lead, on the bar's chord (`LOOP_CHORDS`, Em Cm Dm Am) from the next beat,
in place of the old bells; the coin ticks and the shop's buy click take
the bar's chord too. With no loops heard the old bells play. A folder may hold other
takes of its loops (`calm-b.ogg`, `fight-c.ogg`, ...; `MusicSet::alts`): at
each 8-bar section line (`SECTION_BARS`) the score moves to another take with
chance `TAKE_CHANGE`, crossfading over `TAKE_XF`, so a two-hour run does not
hear one 60 s loop 120 times. Every generated note and
drum ends on a 15 ms fade (`music.tail`; until 2026-12-02 notes were cut at
12-30% of their peak and clicked, a tick on every calm bar line). A folder is scaled by its calm
layer's loudness, so a generator's hot master lands where the pad sat.
`LARDER_MUSIC=DIR` reads another folder, `LARDER_MUSIC=off` plays the pad.
What ships is the owner's pick, direction C (a wet plucked bio-synth, E
minor, 96 bpm) with D's slow theme, made in code
(`assets/music/make/stems.py`): calm plucks and a held bass; building adds
a pulsing bass, a heartbeat and a riser, no drums; the fight brings drums
and the theme an octave up; a big fight adds taiko, a saw counter-line and
rolls. Since 2026-12-02 (his card: "Hook, square lead") the loops are
`assets/music/make/catchy.py hook` with `TAKES=b,c`: the same bed and
chords, a short two-bar hook on a square-wave lead, the fight mix
(`FIGHT_MIX`: drums down, the tune up and the plucks thinned under it), and
a groove take and a breather take dealt in by the 8-bar sections.
Since 2026-12-03 (after his playtest: "I like the square lead coming in
occasionally, but it is too much repeated over and over") the tune is its
own track (`<layer>-lead.ogg`, `MusicSet::lead`, `LEAD_STEM` in
`catchy.py`) laid over the bed for one 8-bar section now and then
(`LEAD_CHANCE` 0.2 a section line after `LEAD_GAP` 2 sections without,
`LEAD_ENTRY` 0.7 once the music has climbed into the fight): about one
section in six, against two in three before. A climb is announced by a
noise riser up to the 2-bar line it changes on and lands with a crash and a
boom; a fall sweeps down over a bar while the layers fade over
`LAYER_DOWN` 2 s (`RISE_GAIN`). The heartbeat counts only slime on a
soldier (`PULSE_FLOOR` 0.25 of `TOUCH_FULL`, 3 walkers): with a target close in reach
too it beat in 263 of 323 s of his planet 1. The base alarm
(`AlertKind::Base`, `BASE_GAP`): a falling fifth in a pulse voice from
where the slime is on a building (the larder for walls and the bank), one
to three calls by how bad, repeating at 6, 12, 24, 30 s while it goes on.
`LARDER_REPLAY_MUSIC=PATH` replays a play log with the sound and prints a
`music` line a second.
Since 2026-12-03 the bass carries on small speakers: a soft-clipped copy
of it kept to 180-1500 Hz (its harmonics, heard as the same low note), a
click and a 170 Hz body on the kick, and nothing under 35 Hz (`SMALL`,
`bass_upper`, `punch` in `catchy.py`).

## Owner's word

- 2026-11-10 19:22Z: "yes to sound" (this thread).
- 2026-11-12 04:13Z, Larder World playtest: "shooting the slime didn't feel
  satisfying. I know it was killing lots of individual walkers but visually
  it didn't impact much"; sound and hit feel approved 04:25Z.
- 2026-11-20 05:40Z: "I want a high effort opus that to improve the sound
  design of the game, which is really bad right now".
- 2026-11-22 03:43Z: "We need some like background, music or more ambient
  sound or something but it sounds weird with just like mostly gunshots"
  (the score).
- 2026-11-28 07:26Z: "95% of what is hear is gun shots and the crystal
  collecting sound which is a repetitive ding ding ding over and over
  again. It is both thin and harsh." 08:25Z: "fully drop of the collecting
  food sound ... the problem is more the lack of other sounds ... or maybe
  the background music is too much in the background or doesn't fit the
  mood well enough". The banking chime is cut; the rifle stays as it is.
- 2026-11-28 15:10Z, the music directions page: picked C (wet bio-synth),
  "C and D are best so far. But still need improvement. Have we tried
  actually gen-AI for the music of a hybrid approach?"; 15:14Z, card:
  "Stay code-made for now" (gen-AI he will try later). The loops.
- 2026-11-28 21:45Z, the loops page: "better, keep going"; "fight and
  building sound too similar. Fight music should also scale to the
  intensity of the fight. Make sure everything transitions well because you
  don't want to start building one pump which takes only a few seconds and
  then the music just cuts in and out." The heat, the hold and four layers.
- 2026-11-29 05:05Z: "music is so much better. the slime sound needs an
  overhall and probably quieter except maybe during attacks". The voice at
  rest, and four directions.
- 2026-11-28 21:52Z: "Still have a bug where the sound cuts out at some
  point during play"; 21:55Z: everything goes silent, only a restart brings
  it back, nothing changed in his audio. His logs had the stream calling
  throughout. The `sound` line now logs the output level, master, voices
  and recovers, and a bank playing only silence for 3 s with the master up
  is reopened (`device::SILENT`).

## Tried and rejected

- Counting joins by the length of `Dish::snaps`: the list is pruned, so it
  rebaselined 3-6 times a game. Events are found by their step stamp.
- A chime for food banked (2026-11-20 to 11-28, at most every 2.5 s): with
  a pump it rang all planet, and the owner heard little but it and the
  guns. Cut on his word; the larder's pulse shows banking.
- One fight burst a frame on The Wild One (1,251 bursts): gathered a quarter
  second.
- Pieces on the campaign's square (4 fine cells at scale 2): a 6-wide cut
  never parted them; a 0.5 s settle: 21 tears in 3 minutes, 16 back in the
  body within 3 s; a 4% floor: no 220-walker piece at shape C's density
  ([report](../../Reports/larder-sound-2026-11-12.md), C7 section).

## Open

- The 2026-12-22 [sound review](../../Reports/sound-review-2026-12-22/README.md): the mix peaks in the `limit` knee in 90% of his play, field orders and most systems built since Dec 3 are silent, one loop set plays on every planet. Fixes not built yet.
- The owner's ears on the [Larder Sound page](https://claude.ai/artifact/P4hk1fsSXQj3qXuwieffa7):
  does a big kill feel big; is the pulse help or noise; shot levels; does
  the mould's voice make it one creature.
- `FULL_KILL` follows the strike and the kill count; re-measure if either
  changes (the report says how).
- The owner's ears on the [Mould Sound page](https://claude.ai/artifact/6GXBj1swj93DzdytbUjqvA):
  is the bed too loud for the tools; does any sound feel wrong.
- The lamp's sizzle is silent while `Params::burn` is 0.
- The new sounds (C7) await the owner's ears on the Larder Sound page
  (version 3). A warning before a panic charge needs the GPU's stale-news
  count in the readout; the snarl is the charge itself.

## Sources

- [sound-review-2026-12-22](../../Reports/sound-review-2026-12-22/README.md); the adversarial review (doc and clips page linked there; page copy in that folder).
- [slime-voices-2026-11-29](../../Reports/slime-voices-2026-11-29/README.md); the voices page, clips and sketch code in that folder.
- [music-catchy-2026-12-02](../../Reports/music-catchy-2026-12-02/README.md); the catchier-music page, clips and `assets/music/make/catchy.py`; the listening mixer (all five versions as stems, live pump and lead-echo switches) and `cards.py`, one-change A/B clips; the 12-02 adversarial review and the fight mix it led to (`FIGHT_MIX` in catchy.py: the tune beats the rest in 85% of fight moments, was 49%).
- [music-loops-2026-11-28](../../Reports/music-loops-2026-11-28/README.md); the directions and loops pages and clips in that folder.
- [sound-mix-2026-11-28](../../Reports/sound-mix-2026-11-28/README.md); the mix test page and clips in that folder.
- [kit-sounds-2026-11-24](../../Reports/kit-sounds-2026-11-24/README.md); clips in that folder.
- [music-bed-2026-11-22](../../Reports/music-bed-2026-11-22/README.md); page source and clips in that folder.
- [sound-pass-2026-11-20.md](../../Reports/sound-pass-2026-11-20.md); page source in `Reports/sound-pass-2026-11-20/page/`.
- [mould-sound-2026-11-10.md](../../Reports/mould-sound-2026-11-10.md); page source in `Reports/mould-sound-2026-11-10/`.
- [larder-sound-2026-11-12.md](../../Reports/larder-sound-2026-11-12.md); page source in `Reports/larder-sound-2026-11-12/`.

## Keeping it playing

Sound that cut out for good (11-20) was a NaN that
stuck in the reverb and a dead stream: `VoiceBank` refuses non-finite
commands and clears itself on a bad sample, and `Output` reopens a stream
that errors or stops calling. Sound that kept dropping out (11-22, "still
an issue") was most likely the Windows callback thread at normal priority, starved
behind a 4K frame and the strategy league on every core: it now raises
itself to the "Pro Audio" class on its first call (`raise_priority`; cpal's
own `realtime` feature is MPL-2.0, which the licence gate rejects). The
callback keeps a `Health` count, and the play log prints a `sound` line
every 10 s (`prio`, `late` callbacks over 30 ms, the longest gap and
render, errors played through, dropped commands, reopens) and, since
2026-11-28, `out` (the loudest sample, dBFS), `master`, `voices` and
`recovers`. Sound that went silent for good with the stream calling
(11-28, "only after a restart") is caught by `SILENT`: 3 s of exact zeros
with the master up reopens the device with a fresh bank.
