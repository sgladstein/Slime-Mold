//! **The score**: a low music bed and each planet's own air under the
//! fight (2026-11-22, the owner: "We need some like background, music or
//! more ambient sound or something but it sounds weird with just like
//! mostly gunshots").
//!
//! Until this the game's whole sound was its events: shots, hits, the
//! slime's breathing drone and the pulse, over a room tone at -40 dB. In a
//! quiet stretch that is near silence, and in a fight it is a wall of
//! gunfire with nothing under it. This is the floor under both, three
//! layers:
//!
//! - **The pad**: four slow, open-voiced chords a planet, each a mode and a
//!   key of its own (`MOODS`), a chord every 14-22 seconds crossfaded over
//!   several, through a soft low-pass. Never a beat or a melody line, so it
//!   cannot fight the guns' rhythm or the pulse's tempo.
//! - **Bells**: now and then a soft glassy note from the chord in play, a
//!   few seconds apart, mostly heard through the reverb.
//! - **The planet's air**: wind for open ground and highlands, a river's
//!   rush in a valley, insects in a jungle, drips and a low rumble in caves
//!   and fens (the drips are the dish's own `GrainKind::Drip`, spawned by
//!   the voice bank).
//!
//! **Bends a ruling, on purpose**: "everything heard is the simulation"
//! (`super` module docs; the owner's rule for the picture, held for sound).
//! A music bed is not a count read off the dish. It is kept as close to the
//! rule as it can be: its one input from the game is `tension`, how near
//! the slime is to the squad (the pulse's own danger, `world::WorldListener`),
//! and the slime's size against its start. Tension opens the pad's filter,
//! raises a low drone and a faint high beating pair, and thins the bells, so
//! the bed darkens as the fight closes in and settles when it eases.
//!
//! Like the rest of the bank it is a pure function of its seed and the
//! commands, with no allocation, so the offline render plays what the window
//! plays. Its cost is about 20 sine-and-cosine pairs a sample (eight pad
//! voices of two detuned oscillators, four bells), with the partials made
//! from them by the double-angle identities, not more calls.

use std::sync::Arc;

use super::music::{weights, Music};
use super::Mood;

/// Pad voice slots: two chords' worth, so one fades out while the next
/// fades in.
const PAD_VOICES: usize = 8;
const BELLS: usize = 4;

/// The score's level under the master, at the Options page's Music 100%.
/// Measured on planets 1 and 2, squads hand, 120 s (`hand=squads at=120
/// sound=F.wav`): the whole mix ran -20 and -18 dBFS, its quietest tenth of
/// 0.4 s windows -24 and -21. At the first cut, 0.055, the score was -37
/// dBFS (17.6 dB under the mix by the mix meter), 13 dB under even the
/// quiet windows: there on paper, gone under a fight. At 0.12 (+6.8 dB)
/// it sits about 6 dB under the quiet windows, 11 dB under the mix: under
/// every shot, heard between them. 0.36 (+9.5 dB) since 2026-11-28: the
/// owner picked mix E of five on the mix test page (Reports/
/// sound-mix-2026-11-28), music and slime up with the guns down
/// (`synth::BAL_GUN`); 0.12 sat too far in the background.
pub const SCORE_LEVEL: f32 = 0.36;

/// Seconds the loops hold a fight's level after it eases, and over which
/// they then fall (`Score::music_t`): a fight's lull, a few seconds of
/// building, keep their layer; a fight that is over lets it go in about
/// half a minute.
pub const MUSIC_HOLD: f32 = 12.0;
pub const MUSIC_FALL: f32 = 10.0;

/// The music's own time (2026-12-02 review, Reports/music-catchy-2026-12-02):
/// until then the layers crossfaded the moment the tension moved, so drums
/// could come in mid-bar, and a held tension near a crossfade's middle
/// played two layers half and half for a minute at a time. Now the loops
/// pick one layer, with `LAYER_HYST` either side of each boundary, and
/// change it only on a bar line (`MUSIC_BARS` bars a loop): a rising fight
/// on the next 2-bar line (every bar until 2026-12-03), a falling one on the
/// next 4-bar phrase. The fade then
/// takes about a beat going up and a bar going down (`LAYER_UP`,
/// `LAYER_DOWN`, time constants, s).
pub const MUSIC_BARS: usize = 24;
pub const LAYER_HYST: f32 = 0.04;
pub const LAYER_UP: f32 = 0.35;
pub const LAYER_DOWN: f32 = 2.0;
/// **Transitions** (2026-12-03, the owner after a playtest: "the
/// transitions between the calm and fight could be better"). Until then a
/// climb was a 0.35 s crossfade on a 2-bar line and a fall a 1 s one: the
/// drums simply appeared or vanished. Now a climb is announced: from the
/// moment the fight asks for a louder layer, a noise riser sweeps up to the
/// 2-bar line where it changes (`RISE_GAIN`, its RMS at the line), and the
/// line lands with a crash and a low boom (`HIT_GAIN`, `BOOM_GAIN`). A fall
/// sweeps a softer noise down over a bar (`FALL_GAIN`) while the layers
/// fade over `LAYER_DOWN` 2 s (1 s until 2026-12-03), so the drums thin
/// out instead of stopping. Levels against the loops' calm RMS 0.08
/// (`music::CALM_RMS`); the fight layers sit about 5 dB over it.
pub const RISE_GAIN: f32 = 0.05;
pub const HIT_GAIN: f32 = 0.07;
pub const BOOM_GAIN: f32 = 0.15;
pub const FALL_GAIN: f32 = 0.03;
/// A planet that is over lets its fight go at once, falling with this time
/// constant (s) instead of holding `MUSIC_HOLD` and falling `MUSIC_FALL`:
/// a won planet played fight music for about 37 s, into the shop.
pub const MUSIC_SETTLE: f32 = 2.5;
/// Bars a section: a folder with other takes (`MusicSet::alts`) may swap
/// take at each section line, crossfading over `TAKE_XF` s. The research
/// brief (Reports/music-catchy-2026-12-02/research.md) and the 12-02 review:
/// one 60 s loop is heard about 120 times in a two-hour run; 8-bar sections
/// re-dealt from a few takes break the exact repeat while keeping the grid.
pub const SECTION_BARS: usize = 8;
pub const TAKE_XF: f32 = 0.02;
/// The chance a section line moves to another take (else it stays).
pub const TAKE_CHANGE: f32 = 0.65;
/// **The lead, now and then** (2026-12-03, the owner after a playtest: "I
/// like the square lead coming in occasionally, but it is too much repeated
/// over and over for most of the game"). A folder's lead track
/// (`MusicSet::lead`) plays over the bed for one 8-bar section at a time:
/// after `LEAD_GAP` sections without it, each section line brings it with
/// chance `LEAD_CHANCE`, or `LEAD_ENTRY` when the music has climbed into
/// the fight layers since. About one section in six, one 20 s hook every
/// two minutes or so, against two sections in three before (takes a and b
/// carried the tune). It fades in over `LEAD_IN` s and out over `LEAD_OUT`.
pub const LEAD_CHANCE: f32 = 0.2;
pub const LEAD_ENTRY: f32 = 0.7;
pub const LEAD_GAP: u32 = 2;
pub const LEAD_IN: f32 = 0.01;
pub const LEAD_OUT: f32 = 0.4;
/// The loops' chords, one a bar, as semitones from E (all minor): Em Cm Dm
/// Am, `TODAY_PROG` in assets/music/make/catchy.py, which every shipped
/// version (today, hook, its takes) plays. Stingers and the coin ticks are
/// pitched on the bar's chord (`Score::chord_now`; the 12-02 review: the
/// coin and win notes were a semitone off the Cm and Dm bars).
pub const LOOP_CHORDS: [i32; 4] = [0, -4, -2, 5];

/// The tension at which layer `i` of `n` plays alone (`weights`).
fn layer_centre(n: usize, i: usize) -> f32 {
    if n <= 1 {
        0.0
    } else {
        0.15 + 0.7 * i as f32 / (n - 1) as f32
    }
}

/// The layer a held tension `t` asks for, from layer `cur`: past a
/// boundary by `LAYER_HYST` to move.
fn layer_for(n: usize, t: f32, cur: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let bound = |i: usize| 0.5 * (layer_centre(n, i) + layer_centre(n, i + 1));
    let mut l = cur.min(n - 1);
    while l + 1 < n && t > bound(l) + LAYER_HYST {
        l += 1;
    }
    while l > 0 && t < bound(l - 1) - LAYER_HYST {
        l -= 1;
    }
    l
}

/// One planet's music and air.
#[derive(Clone, Copy, Debug)]
pub struct MoodSpec {
    /// The pad's root, Hz (octave 2).
    pub root: f32,
    /// The scale, semitones above the root for degrees 0..7.
    pub mode: [u8; 7],
    /// Each chord's root degree; the voicing stacks `voicing` on it.
    pub chords: [u8; 4],
    /// Degrees over the chord's root: an open voicing.
    pub voicing: [u8; 4],
    /// Seconds a chord holds.
    pub chord_secs: f32,
    /// The pad's upper partials, 0 (pure) ..= 1 (reedy).
    pub bright: f32,
    /// The pad's low-pass, Hz, at no tension.
    pub cutoff: f32,
    /// Bells a second, on average, at no tension.
    pub bells: f32,
    /// The bells' octave over the root (4 = two octaves up).
    pub bell_oct: f32,
    /// The air: band centre Hz, Q, level, and how fast it gusts (Hz).
    pub wind: (f32, f32, f32, f32),
    /// Drips a second (fen, caves).
    pub drips: f32,
    /// Insect chirr level (jungle, meadow at a whisper).
    pub insects: f32,
    /// Low rumble level (caves, the core).
    pub rumble: f32,
}

const IONIAN: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
const DORIAN: [u8; 7] = [0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: [u8; 7] = [0, 1, 3, 5, 7, 8, 10];
const LYDIAN: [u8; 7] = [0, 2, 4, 6, 7, 9, 11];
const MIXOLYDIAN: [u8; 7] = [0, 2, 4, 5, 7, 9, 10];
const AEOLIAN: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];

/// Each mood's music and air, in `Mood` order. Look choices, the thread's
/// to make and his to overrule in play: brighter modes for the early,
/// open planets, darker ones as the biomes close in.
pub const MOODS: [MoodSpec; Mood::COUNT] = [
    // Menu: D dorian, i VII IV i, warm and slow, no air.
    MoodSpec { root: 73.42, mode: DORIAN, chords: [0, 6, 3, 0], voicing: [0, 4, 7, 9], chord_secs: 18.0, bright: 0.5, cutoff: 1400.0, bells: 0.22, bell_oct: 4.0, wind: (0.0, 1.0, 0.0, 0.1), drips: 0.0, insects: 0.0, rumble: 0.0 },
    // Meadow: E major, I vi IV I, light wind, a whisper of insects.
    MoodSpec { root: 82.41, mode: IONIAN, chords: [0, 5, 3, 0], voicing: [0, 4, 7, 8], chord_secs: 16.0, bright: 0.45, cutoff: 1600.0, bells: 0.25, bell_oct: 4.0, wind: (900.0, 0.7, 0.5, 0.08), drips: 0.0, insects: 0.15, rumble: 0.0 },
    // Barrens: A aeolian, i VI VII i, dry hollow wind, sparse.
    MoodSpec { root: 55.0, mode: AEOLIAN, chords: [0, 5, 6, 0], voicing: [0, 4, 7, 11], chord_secs: 22.0, bright: 0.3, cutoff: 1000.0, bells: 0.1, bell_oct: 8.0, wind: (520.0, 2.2, 0.8, 0.05), drips: 0.0, insects: 0.0, rumble: 0.0 },
    // Fen: F aeolian, i iv VI v, still damp air, drips.
    MoodSpec { root: 87.31, mode: AEOLIAN, chords: [0, 3, 5, 4], voicing: [0, 4, 7, 9], chord_secs: 18.0, bright: 0.35, cutoff: 1100.0, bells: 0.18, bell_oct: 4.0, wind: (380.0, 0.9, 0.35, 0.04), drips: 0.6, insects: 0.08, rumble: 0.0 },
    // River valley: G mixolydian, I VII IV I, the river's steady rush.
    MoodSpec { root: 98.0, mode: MIXOLYDIAN, chords: [0, 6, 3, 0], voicing: [0, 4, 7, 9], chord_secs: 17.0, bright: 0.45, cutoff: 1500.0, bells: 0.2, bell_oct: 4.0, wind: (420.0, 0.5, 0.7, 0.02), drips: 0.1, insects: 0.0, rumble: 0.0 },
    // Jungle: C dorian, i IV i VII, thick insects, little wind.
    MoodSpec { root: 65.41, mode: DORIAN, chords: [0, 3, 0, 6], voicing: [0, 4, 8, 9], chord_secs: 16.0, bright: 0.5, cutoff: 1300.0, bells: 0.2, bell_oct: 8.0, wind: (700.0, 0.8, 0.2, 0.06), drips: 0.15, insects: 0.55, rumble: 0.0 },
    // Highlands: B-flat lydian, I II I V, a high howling wind.
    MoodSpec { root: 58.27, mode: LYDIAN, chords: [0, 1, 0, 4], voicing: [0, 4, 7, 9], chord_secs: 20.0, bright: 0.4, cutoff: 1400.0, bells: 0.16, bell_oct: 8.0, wind: (1100.0, 3.0, 0.75, 0.07), drips: 0.0, insects: 0.0, rumble: 0.0 },
    // Caves: C-sharp phrygian, i II i vii, rumble and drips, no wind.
    MoodSpec { root: 69.3, mode: PHRYGIAN, chords: [0, 1, 0, 6], voicing: [0, 4, 7, 11], chord_secs: 22.0, bright: 0.25, cutoff: 800.0, bells: 0.12, bell_oct: 4.0, wind: (0.0, 1.0, 0.0, 0.1), drips: 0.9, insects: 0.0, rumble: 0.6 },
    // The core world: B phrygian, i II v i, rumble and a low dry wind.
    MoodSpec { root: 61.74, mode: PHRYGIAN, chords: [0, 1, 4, 0], voicing: [0, 4, 7, 8], chord_secs: 20.0, bright: 0.35, cutoff: 900.0, bells: 0.1, bell_oct: 4.0, wind: (300.0, 1.4, 0.45, 0.05), drips: 0.2, insects: 0.0, rumble: 0.45 },
];

impl MoodSpec {
    /// Hz of scale degree `d` (may pass 7: the next octave).
    pub fn degree(&self, d: u8) -> f32 {
        let semis = self.mode[(d % 7) as usize] as f32 + 12.0 * (d / 7) as f32;
        self.root * (semis / 12.0).exp2()
    }
}

/// The score's own noise, never the dish's or the grains'.
#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    #[inline]
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    #[inline]
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    #[inline]
    fn bipolar(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// A state-variable band-pass (Chamberlin), cheap and stable at these
/// centres.
#[derive(Clone, Copy, Default)]
struct Svf {
    low: f32,
    band: f32,
}

impl Svf {
    #[inline]
    fn band(&mut self, x: f32, f: f32, q: f32) -> f32 {
        let high = x - self.low - self.band / q;
        self.band += f * high;
        self.low += f * self.band;
        self.band
    }
}

#[derive(Clone, Copy, Default)]
struct PadVoice {
    freq: f32,
    phase: [f32; 2],
    env: f32,
    target: f32,
    /// Per-sample rates toward the target: up (the attack) and down.
    k_up: f32,
    k_down: f32,
    pan: (f32, f32),
    lfo: f32,
    lfo_rate: f32,
}

#[derive(Clone, Copy, Default)]
struct Bell {
    freq: f32,
    phase: [f32; 2],
    env: f32,
    decay: f32,
    t: u32,
    wait: u32,
    pan: (f32, f32),
}

/// What one sample of the score is: dry left and right, the reverb send,
/// and whether a drip should fall now (and where).
pub struct ScoreSample {
    pub l: f32,
    pub r: f32,
    pub send: f32,
    pub drip: Option<f32>,
}

pub struct Score {
    sr: f32,
    rng: Rng,
    mood: Mood,
    /// The level the window asks (the Options page's Music, 0 = off).
    level: f32,
    level_now: f32,
    tension: f32,
    tension_now: f32,
    hushed: bool,
    hush_now: f32,
    pad: [PadVoice; PAD_VOICES],
    chord: usize,
    chord_t: f32,
    bells: [Bell; BELLS],
    lp: [[f32; 2]; 2],
    wind: [Svf; 2],
    gust: f32,
    gust_to: f32,
    insect: Svf,
    insect_ph: f32,
    insect_gate: f32,
    insect_on: bool,
    rumble: [f32; 2],
    drone_ph: f32,
    drone_lfo: f32,
    shimmer_ph: [f32; 2],
    block: u32,
    started: bool,
    /// Recorded loops (`super::music`), when the game found any: they take
    /// the pad's place on every mood that has a folder.
    music: Option<Arc<Music>>,
    /// The set playing (`Music::sets`), its playhead, how far faded in.
    cur: Option<usize>,
    pos: usize,
    fade: f32,
    /// The loops' own tension: up with the fight in about 1.5 s, held
    /// `MUSIC_HOLD` s at its last peak, then down over `MUSIC_FALL` s.
    music_t: f32,
    hold: f32,
    /// The layer playing (`layer_for`), changed on bar lines; `shown_t`
    /// eases to its tension and sets the weights (one value eased, so a
    /// change keeps equal power); the bar the playhead was last in.
    layer: usize,
    shown_t: f32,
    last_bar: usize,
    /// The planet is over (`settle`).
    settled: bool,
    /// Start the loops again from bar 1 once they have faded out (`restart`).
    restart: bool,
    /// The lead (`LEAD_CHANCE`): playing this section; sections since it
    /// last played; the music climbed into the fight layers since; its gain.
    lead_on: bool,
    lead_rest: u32,
    rose: bool,
    lead_g: f32,
    /// Transitions (`RISE_GAIN`): samples left of the riser and its length,
    /// its level, the crash's and boom's envelopes, the boom's phase, the
    /// fall's samples left and length, and their filters.
    riser: u32,
    riser_len: u32,
    riser_amp: f32,
    hit: f32,
    boom: f32,
    boom_ph: f32,
    fall: u32,
    fall_len: u32,
    fx_svf: [Svf; 3],
    /// The take playing (`MusicSet::track`), the one it replaced and the
    /// samples left of their crossfade.
    take: usize,
    take_prev: usize,
    take_xf: u32,
    /// Each layer's weight now: `weights` at `shown_t`.
    w_now: [f32; 4],
    /// The code-made pad's share: 1 on a planet without loops, 0 with.
    pad_gain: f32,
}

impl Score {
    pub fn new(sample_rate: u32, seed: u64) -> Score {
        Score {
            sr: sample_rate as f32,
            rng: Rng((seed ^ 0x5C0E_A7B1_D3E2_9F41) | 1),
            mood: Mood::Menu,
            level: 0.0,
            level_now: 0.0,
            tension: 0.0,
            tension_now: 0.0,
            hushed: false,
            hush_now: 1.0,
            pad: [PadVoice::default(); PAD_VOICES],
            chord: 0,
            chord_t: 0.0,
            bells: [Bell::default(); BELLS],
            lp: [[0.0; 2]; 2],
            wind: [Svf::default(); 2],
            gust: 0.5,
            gust_to: 0.5,
            insect: Svf::default(),
            insect_ph: 0.0,
            insect_gate: 0.0,
            insect_on: false,
            rumble: [0.0; 2],
            drone_ph: 0.0,
            drone_lfo: 0.0,
            shimmer_ph: [0.0; 2],
            block: 0,
            started: false,
            music: None,
            cur: None,
            pos: 0,
            fade: 0.0,
            music_t: 0.0,
            hold: 0.0,
            layer: 0,
            shown_t: 0.15,
            last_bar: 0,
            settled: false,
            restart: false,
            lead_on: false,
            lead_rest: LEAD_GAP,
            rose: false,
            lead_g: 0.0,
            riser: 0,
            riser_len: 1,
            riser_amp: 0.0,
            hit: 0.0,
            boom: 0.0,
            boom_ph: 0.0,
            fall: 0,
            fall_len: 1,
            fx_svf: [Svf::default(); 3],
            take: 0,
            take_prev: 0,
            take_xf: 0,
            w_now: [1.0, 0.0, 0.0, 0.0],
            pad_gain: 1.0,
        }
    }

    /// Give the score recorded loops to play (`Music::load_game`).
    pub fn set_music(&mut self, music: Option<Arc<Music>>) {
        self.music = music;
        self.cur = None;
        self.fade = 0.0;
    }

    /// The loops' state for a trace (`LARDER_REPLAY_MUSIC`): the layer,
    /// the bar, the take and whether the lead plays.
    pub fn music_line(&self) -> String {
        let bar = self.music.as_ref().zip(self.cur).and_then(|(m, c)| m.sets[c].layers.first().map(|t| t.len())).map_or(0, |len| self.pos % len.max(1) * MUSIC_BARS / len.max(1));
        format!("held={:.2} layer={} bar={bar} take={} lead={}", self.music_t, self.layer, self.take, self.lead_on as u8)
    }

    /// The loops' held tension and each layer's weight now.
    pub fn music_state(&self) -> (f32, [f32; 4]) {
        (self.music_t, self.w_now)
    }

    /// The planet is over: the loops drop a fight's hold and fall to calm
    /// over a few bars (`MUSIC_SETTLE`).
    pub fn settle(&mut self, on: bool) {
        self.settled = on;
    }

    /// A new planet: the loops fade out quickly and start again from bar 1
    /// (2026-12-02 review, finding 8: a landing came in wherever the menu's
    /// loop had got to, mid-phrase).
    pub fn restart(&mut self) {
        self.restart = true;
    }

    /// The loops playing, heard: their length in samples. None with no
    /// loops, while a new set fades in or out, or with the music off.
    fn playing(&self) -> Option<usize> {
        let (m, c) = (self.music.as_ref()?, self.cur?);
        let len = m.sets[c].layers.first()?.len();
        (len > 0 && self.fade > 0.5 && !self.restart && self.level_now * self.hush_now > 0.0).then_some(len)
    }

    /// The sample (counted on the playhead, `pos`) where grid step `k`
    /// starts, `per_bar` steps a bar (16 = 16th notes); integer so the
    /// grid never drifts from the loop at any sample rate.
    fn grid_sample(len: usize, per_bar: usize, k: usize) -> usize {
        let per_loop = MUSIC_BARS * per_bar;
        (k / per_loop) * len + (k % per_loop) * len / per_loop
    }

    /// The loops' grid, if they play: the first step of `per_bar` a bar at
    /// or after the playhead, and the seconds to it.
    pub fn next_step(&self, per_bar: usize) -> Option<(usize, f32)> {
        let len = self.playing()?;
        let per_loop = MUSIC_BARS * per_bar;
        let mut k = (self.pos / len) * per_loop + (self.pos % len) * per_loop / len;
        while Self::grid_sample(len, per_bar, k) < self.pos {
            k += 1;
        }
        Some((k, self.secs_to_step(per_bar, k)?))
    }

    /// Seconds from the playhead to grid step `k` (negative if passed).
    pub fn secs_to_step(&self, per_bar: usize, k: usize) -> Option<f32> {
        let len = self.playing()?;
        Some((Self::grid_sample(len, per_bar, k) as f64 - self.pos as f64) as f32 / self.sr)
    }

    /// The seconds a grid step lasts, `per_bar` a bar.
    pub fn step_secs(&self, per_bar: usize) -> Option<f32> {
        Some(self.playing()? as f32 / (MUSIC_BARS * per_bar) as f32 / self.sr)
    }

    /// The chord of the bar playing, as semitones from E (`LOOP_CHORDS`),
    /// if loops play and are heard.
    pub fn chord_now(&self) -> Option<i32> {
        let len = self.playing()?;
        let bar = (self.pos % len) * MUSIC_BARS / len;
        Some(LOOP_CHORDS[bar % LOOP_CHORDS.len()])
    }

    /// The set this mood plays, if any.
    fn wanted(&self) -> Option<usize> {
        self.music.as_ref().and_then(|m| m.by_mood[self.mood as usize])
    }

    /// The window's targets: the planet's mood, how tense the fight is
    /// (0 ..= 1), the music level (0 ..= 2, 1 = `SCORE_LEVEL`), and whether
    /// the game is paused (the score plays on, quieter).
    pub fn set(&mut self, mood: Mood, tension: f32, level: f32, hushed: bool) {
        // In menus the world behind them is a backdrop: its fights are not
        // the player's (2026-12-02 review: menu music could climb with one).
        self.tension = if mood == Mood::Menu { 0.0 } else { tension.clamp(0.0, 1.0) };
        self.level = level.clamp(0.0, 2.0);
        self.hushed = hushed;
        if mood != self.mood || !self.started {
            let was = self.started;
            self.mood = mood;
            self.started = true;
            // A new planet: what plays fades out quickly, and the first
            // chord comes in a moment later from the top.
            for v in self.pad.iter_mut() {
                v.target = 0.0;
                v.k_down = 1.0 / (0.8 * self.sr);
            }
            self.chord = 0;
            let secs = MOODS[mood as usize].chord_secs;
            self.chord_t = if was { secs - 1.5 } else { secs };
        }
    }

    /// The level playing now, after its fade (0 ..= 2).
    pub fn level(&self) -> f32 {
        self.level_now * self.hush_now
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// Clear every voice and filter, keeping the targets (the bank's
    /// `recover`, on a sample that was not finite).
    pub fn reset(&mut self) {
        let mood = self.mood;
        let (level, tension, hushed) = (self.level, self.tension, self.hushed);
        let music = self.music.take();
        *self = Score::new(self.sr as u32, self.rng.0);
        self.music = music;
        self.set(mood, tension, level, hushed);
    }

    fn next_chord(&mut self) {
        let spec = MOODS[self.mood as usize];
        let root = spec.chords[self.chord % 4];
        self.chord = (self.chord + 1) % 4;
        // Release what plays.
        let release = 1.0 / (spec.chord_secs * 0.3 * self.sr);
        for v in self.pad.iter_mut() {
            if v.target > 0.0 {
                v.target = 0.0;
                v.k_down = release;
            }
        }
        // The four quietest slots take the new chord.
        let mut order: [usize; PAD_VOICES] = core::array::from_fn(|i| i);
        order.sort_by(|&a, &b| self.pad[a].env.total_cmp(&self.pad[b].env));
        const PANS: [f32; 4] = [-0.15, 0.45, -0.5, 0.2];
        const AMPS: [f32; 4] = [1.0, 0.75, 0.6, 0.45];
        for (j, &slot) in order.iter().take(4).enumerate() {
            let f = spec.degree(root + spec.voicing[j]);
            let th = (PANS[j] + 1.0) * std::f32::consts::FRAC_PI_4;
            let v = &mut self.pad[slot];
            // A slot still sounding keeps its phase; a silent one starts
            // fresh, at a random phase so the voices never line up.
            if v.env < 1e-4 {
                v.phase = [self.rng.unit() * std::f32::consts::TAU, self.rng.unit() * std::f32::consts::TAU];
            }
            v.freq = f;
            v.target = AMPS[j];
            v.k_up = 1.0 / (spec.chord_secs * 0.25 * self.sr);
            v.k_down = release;
            v.pan = (th.cos(), th.sin());
            v.lfo_rate = 0.05 + 0.1 * self.rng.unit();
        }
        self.chord_t = 0.0;
    }

    fn ring_bell(&mut self, spec: &MoodSpec) {
        let Some(slot) = self.bells.iter().position(|b| b.env < 1e-3) else { return };
        // A tone of the chord in play, in the bells' octave.
        let root = spec.chords[(self.chord + 3) % 4];
        let pick = (self.rng.unit() * 4.0) as usize % 4;
        let f = spec.degree(root + spec.voicing[pick] % 7) * spec.bell_oct;
        let pan = self.rng.bipolar() * 0.7;
        let th = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        let gain = 0.5 + 0.5 * self.rng.unit();
        self.bells[slot] = Bell { freq: f, phase: [0.0; 2], env: gain, decay: (-1.0 / (2.8 * self.sr)).exp(), t: 0, wait: 0, pan: (th.cos(), th.sin()) };
        // Sometimes a second, a fifth or an octave over, a beat later.
        if self.rng.unit() < 0.35 {
            if let Some(s2) = self.bells.iter().position(|b| b.env < 1e-3) {
                let up = if self.rng.unit() < 0.5 { 1.5 } else { 2.0 };
                self.bells[s2] = Bell { freq: f * up, phase: [0.0; 2], env: gain * 0.6, decay: (-1.0 / (2.2 * self.sr)).exp(), t: 0, wait: (0.35 * self.sr) as u32, pan: (th.sin(), th.cos()) };
            }
        }
    }

    /// One stereo sample.
    #[inline]
    pub fn sample(&mut self) -> ScoreSample {
        let sr = self.sr;
        let spec = MOODS[self.mood as usize];
        // Slow controls, every 64 samples.
        self.block += 1;
        if self.block >= 64 {
            self.block = 0;
            let dt = 64.0 / sr;
            let k_t = if self.tension > self.tension_now { dt / 2.0 } else { dt / 6.0 };
            self.tension_now += (self.tension - self.tension_now) * k_t.min(1.0);
            self.level_now += (self.level - self.level_now) * (dt / 1.5).min(1.0);
            // Off is off: the last of the fade snaps to silence.
            if self.level == 0.0 && self.level_now < 0.01 {
                self.level_now = 0.0;
            }
            let hush_to = if self.hushed { 0.6 } else { 1.0 };
            self.hush_now += (hush_to - self.hush_now) * (dt / 0.5).min(1.0);
            self.gust += (self.gust_to - self.gust) * (dt * spec.wind.3 * 4.0).min(1.0);
            if self.rng.unit() < dt * spec.wind.3 * 2.0 {
                self.gust_to = 0.15 + 0.85 * self.rng.unit();
            }
            if self.started {
                self.chord_t += dt;
                if self.chord_t >= spec.chord_secs {
                    self.next_chord();
                }
            }
            // Bells thin out as the fight closes in.
            let rate = spec.bells * (1.0 - 0.7 * self.tension_now);
            if self.pad_gain > 0.5 && self.rng.unit() < rate * dt {
                self.ring_bell(&spec);
            }
            // Insects chirr in spells.
            if self.rng.unit() < dt * 0.4 {
                self.insect_on = self.rng.unit() < 0.7;
            }
            // Loops: a new set fades the old one out (0.8 s) and starts
            // from the top; the layers follow the tension (already eased:
            // 2 s up, 6 s down), each weight over a further second.
            let want = self.wanted();
            let to = if want.is_some() && want == self.cur && !self.restart { 1.0 } else { 0.0 };
            self.fade += (to - self.fade) * (dt / if to > self.fade { 1.0 } else { 0.25 }).min(1.0);
            if self.fade < 0.01 && (want != self.cur || self.restart) {
                self.cur = want;
                self.pos = 0;
                self.take = 0;
                self.take_xf = 0;
                self.restart = false;
                (self.lead_on, self.lead_rest, self.rose) = (false, LEAD_GAP, false);
                // Nothing plays: the new start takes the layer the fight
                // asks at once, not after a bar's fade.
                if let (Some(m), Some(c)) = (self.music.as_ref(), self.cur) {
                    let n = m.sets[c].layers.len();
                    self.layer = layer_for(n, self.music_t, self.layer);
                    self.shown_t = layer_centre(n, self.layer);
                    self.w_now = weights(n, self.shown_t);
                    self.last_bar = 0;
                }
            }
            let pad_to = if want.is_some() { 0.0 } else { 1.0 };
            self.pad_gain += (pad_to - self.pad_gain) * (dt / 0.5).min(1.0);
            // The owner, 2026-11-28: "Make sure everything transitions
            // well because you don't want to start building one pump which
            // takes only a few seconds and then the music just cuts in and
            // out." The tension rises fast and is then held a while at its
            // peak before it eases, so a short spike brings the next layer
            // and keeps it, not a few seconds of it.
            if self.settled {
                self.hold = 0.0;
            }
            if self.tension >= self.music_t {
                self.music_t += (self.tension - self.music_t) * (dt / 1.5).min(1.0);
                self.hold = MUSIC_HOLD;
            } else if self.hold > 0.0 {
                self.hold -= dt;
            } else {
                let fall = if self.settled { MUSIC_SETTLE } else { MUSIC_FALL };
                self.music_t += (self.tension - self.music_t) * (dt / fall).min(1.0);
            }
            if let (Some(m), Some(c)) = (self.music.as_ref(), self.cur) {
                let set = &m.sets[c];
                let n = set.layers.len();
                let len = set.layers.first().map_or(1, |t| t.len()).max(1);
                let bar = (self.pos % len) / (len / MUSIC_BARS).max(1);
                let crossed = bar != self.last_bar;
                self.last_bar = bar;
                let want = layer_for(n, self.music_t, self.layer);
                // Up on the next 2-bar line (the 12-02 review: a change on
                // any bar cut the tune's 2-bar calls in half), down on the
                // next 4-bar phrase.
                // A climb due: a riser up to the 2-bar line it changes on.
                let bar_len = (len / MUSIC_BARS).max(1);
                if want > self.layer && self.riser == 0 && self.fade > 0.5 && !(crossed && bar.is_multiple_of(2)) {
                    let two = 2 * bar_len;
                    let left = two - self.pos % len % two;
                    (self.riser, self.riser_len) = (left as u32, left as u32);
                } else if want <= self.layer {
                    self.riser = 0;
                }
                if crossed && ((want > self.layer && bar.is_multiple_of(2)) || (want < self.layer && bar.is_multiple_of(4))) {
                    // Into the fight layers from below: the hook's cue.
                    self.rose |= self.layer < 2 && want >= 2;
                    if self.fade > 0.5 {
                        if want > self.layer {
                            (self.hit, self.boom, self.boom_ph, self.riser) = (1.0, 1.0, 0.0, 0);
                        } else {
                            (self.fall, self.fall_len) = (bar_len as u32, bar_len as u32);
                        }
                    }
                    self.layer = want;
                }
                if self.layer < 2 {
                    self.rose = false;
                }
                let to = layer_centre(n, self.layer);
                let tc = if to > self.shown_t { LAYER_UP } else { LAYER_DOWN };
                self.shown_t += (to - self.shown_t) * (dt / tc).min(1.0);
                self.w_now = weights(n, self.shown_t);
            }
        }
        let level = self.level_now * self.hush_now * SCORE_LEVEL;
        if level == 0.0 {
            return ScoreSample { l: 0.0, r: 0.0, send: 0.0, drip: None };
        }
        let tension = self.tension_now;
        let tau = std::f32::consts::TAU;

        // --- the pad ---
        let (mut pl, mut pr) = (0.0f32, 0.0f32);
        let b = spec.bright;
        let pad_on = self.pad_gain > 1e-3;
        for v in self.pad.iter_mut().filter(|_| pad_on) {
            let k = if v.target > v.env { v.k_up } else { v.k_down };
            v.env += (v.target - v.env) * k;
            if v.env < 1e-5 && v.target == 0.0 {
                continue;
            }
            v.lfo = (v.lfo + tau * v.lfo_rate / sr) % tau;
            let mut y = 0.0;
            // Two oscillators 0.3% apart: the slow beating is the pad's life.
            for (o, det) in [0.9985f32, 1.0015].into_iter().enumerate() {
                let p = v.phase[o];
                let (s, c) = p.sin_cos();
                let s2 = 2.0 * s * c;
                let c2 = 1.0 - 2.0 * s * s;
                let s3 = s * (3.0 - 4.0 * s * s);
                let s4 = 2.0 * s2 * c2;
                y += s + b * (0.45 * s2 + 0.25 * s3 + 0.12 * s4);
                v.phase[o] = (p + tau * v.freq * det / sr) % tau;
            }
            y *= v.env * (0.8 + 0.2 * v.lfo.sin()) * 0.5;
            pl += y * v.pan.0;
            pr += y * v.pan.1;
        }
        // Two one-pole low-passes in a row; tension opens them.
        let cutoff = spec.cutoff * (1.0 + 1.6 * tension);
        let k = 1.0 - (-tau * cutoff / sr).exp();
        self.lp[0][0] += (pl - self.lp[0][0]) * k;
        self.lp[0][1] += (self.lp[0][0] - self.lp[0][1]) * k;
        self.lp[1][0] += (pr - self.lp[1][0]) * k;
        self.lp[1][1] += (self.lp[1][0] - self.lp[1][1]) * k;
        let pg = self.pad_gain;
        let (mut l, mut r) = (self.lp[0][1] * 0.55 * pg, self.lp[1][1] * 0.55 * pg);

        // --- the loops, in the pad's place ---
        let (mut ml, mut mr) = (0.0f32, 0.0f32);
        if let (Some(m), Some(c)) = (self.music.as_ref(), self.cur) {
            let set = &m.sets[c];
            // A section line: maybe another take (never on the loop's first
            // sample of a new set, which starts on the main take).
            let len = set.layers.first().map_or(1, |t| t.len()).max(1);
            let section = (len / MUSIC_BARS * SECTION_BARS).max(1);
            let line = self.pos > 0 && self.pos.is_multiple_of(section);
            if line && !set.lead.is_empty() {
                if self.lead_on {
                    // This section is the first without it.
                    (self.lead_on, self.lead_rest) = (false, 1);
                } else {
                    self.lead_rest = self.lead_rest.saturating_add(1);
                    let chance = if self.rose { LEAD_ENTRY } else { LEAD_CHANCE };
                    if self.lead_rest > LEAD_GAP && self.rng.unit() < chance {
                        (self.lead_on, self.rose) = (true, false);
                    }
                }
            }
            let to = if self.lead_on { 1.0 } else { 0.0 };
            self.lead_g += (to - self.lead_g) / ((if to > self.lead_g { LEAD_IN } else { LEAD_OUT }) * self.sr);
            if set.takes() > 1 && self.pos > 0 && self.pos.is_multiple_of(section) && self.rng.unit() < TAKE_CHANGE {
                let other = 1 + (self.rng.unit() * (set.takes() - 1) as f32) as usize % (set.takes() - 1);
                self.take_prev = self.take;
                self.take = (self.take + other) % set.takes();
                self.take_xf = (TAKE_XF * self.sr) as u32;
            }
            let take = self.take.min(set.takes() - 1);
            let xf_n = (TAKE_XF * self.sr).max(1.0);
            let x = self.take_xf as f32 / xf_n;
            let g = set.gain * self.fade / 32768.0;
            for (k, &w) in self.w_now.iter().enumerate().take(set.layers.len()) {
                if w > 1e-4 {
                    let t = set.track(take, k);
                    let i = self.pos % t.len();
                    let (mut sl, mut sr) = (t.l[i] as f32, t.r[i] as f32);
                    if self.take_xf > 0 {
                        let p = set.track(self.take_prev.min(set.takes() - 1), k);
                        sl = sl * (1.0 - x) + p.l[i] as f32 * x;
                        sr = sr * (1.0 - x) + p.r[i] as f32 * x;
                    }
                    if self.lead_g > 1e-4 {
                        if let Some(t) = set.lead.get(k) {
                            sl += t.l[i] as f32 * self.lead_g;
                            sr += t.r[i] as f32 * self.lead_g;
                        }
                    }
                    ml += sl * w * g;
                    mr += sr * w * g;
                }
            }
            self.take_xf = self.take_xf.saturating_sub(1);
            self.pos = self.pos.wrapping_add(1);
        }
        // Transitions (`RISE_GAIN`), with the loops' fade.
        if self.riser > 0 || self.riser_amp > 1e-4 || self.hit > 1e-4 || self.boom > 1e-4 || self.fall > 0 {
            let pi = std::f32::consts::PI;
            let p = 1.0 - self.riser as f32 / self.riser_len.max(1) as f32;
            let target = if self.riser > 0 { p * p } else { 0.0 };
            self.riser_amp += (target - self.riser_amp) / (0.02 * sr);
            self.riser = self.riser.saturating_sub(1);
            let fc = 400.0 * 15f32.powf(p);
            // The filter's gain on white noise grows as the root of its
            // centre (0.13 at 400 Hz, q 2): divided out, so the level is
            // the riser's envelope alone.
            let rise = self.fx_svf[0].band(self.rng.bipolar(), 2.0 * (pi * fc / sr).sin(), 2.0) / (0.13 * (fc / 400.0).sqrt());
            let crash = self.fx_svf[1].band(self.rng.bipolar(), 2.0 * (pi * 8000.0 / sr).sin(), 0.7) / 1.8;
            let q = 1.0 - self.fall as f32 / self.fall_len.max(1) as f32;
            let ff = 5000.0 * (400.0f32 / 5000.0).powf(q);
            let fall_amp = if self.fall > 0 { (pi * q).sin() } else { 0.0 };
            self.fall = self.fall.saturating_sub(1);
            let fall = self.fx_svf[2].band(self.rng.bipolar(), 2.0 * (pi * ff / sr).sin(), 2.0) / (0.13 * (ff / 400.0).sqrt());
            let boom_f = 38.0 + 22.0 * self.boom;
            self.boom_ph = (self.boom_ph + std::f32::consts::TAU * boom_f / sr) % std::f32::consts::TAU;
            let fx = (rise * self.riser_amp * RISE_GAIN + crash * self.hit * HIT_GAIN + self.boom_ph.sin() * self.boom * BOOM_GAIN + fall * fall_amp * FALL_GAIN) * self.fade;
            self.hit *= 1.0 - 1.0 / (0.5 * sr);
            self.boom *= 1.0 - 1.0 / (0.25 * sr);
            if self.hit < 1e-4 {
                self.hit = 0.0;
            }
            if self.boom < 1e-4 {
                self.boom = 0.0;
            }
            ml += fx;
            mr += fx;
        }
        l += ml;
        r += mr;

        // --- tension: a low drone on the root and a faint beating pair ---
        if tension > 0.01 && pad_on {
            self.drone_lfo = (self.drone_lfo + tau * 0.22 / sr) % tau;
            self.drone_ph = (self.drone_ph + tau * spec.root / sr) % tau;
            let d = self.drone_ph.sin() + 0.3 * (2.0 * self.drone_ph).sin();
            let drone = d * tension * (0.7 + 0.3 * self.drone_lfo.sin()) * 0.35;
            let f = spec.root * 16.0;
            self.shimmer_ph[0] = (self.shimmer_ph[0] + tau * f / sr) % tau;
            self.shimmer_ph[1] = (self.shimmer_ph[1] + tau * f * 1.0595 / sr) % tau;
            let sh = tension * tension * 0.035;
            l += drone + self.shimmer_ph[0].sin() * sh;
            r += drone + self.shimmer_ph[1].sin() * sh;
        }

        // --- bells (with the pad only) ---
        let mut bell = 0.0f32;
        let (mut bl, mut br) = (0.0f32, 0.0f32);
        for bv in self.bells.iter_mut().filter(|_| pad_on) {
            if bv.env < 1e-3 {
                continue;
            }
            if bv.wait > 0 {
                bv.wait -= 1;
                continue;
            }
            let att = (bv.t as f32 / (0.006 * sr)).min(1.0);
            let y = (bv.phase[0].sin() + 0.25 * bv.phase[1].sin() * bv.env) * bv.env * att * 0.35;
            bv.phase[0] = (bv.phase[0] + tau * bv.freq / sr) % tau;
            bv.phase[1] = (bv.phase[1] + tau * bv.freq * 2.756 / sr) % tau;
            bv.env *= bv.decay;
            bv.t += 1;
            bl += y * bv.pan.0;
            br += y * bv.pan.1;
            bell += y;
        }
        l += bl * 0.6;
        r += br * 0.6;

        // --- the planet's air ---
        let (wf, wq, wl, _) = spec.wind;
        if wl > 0.0 {
            let f = 2.0 * (std::f32::consts::PI * wf * (0.7 + 0.6 * self.gust) / sr).sin();
            let g = wl * (0.25 + 0.75 * self.gust * self.gust) * 0.5;
            l += self.wind[0].band(self.rng.bipolar(), f, wq) * g;
            r += self.wind[1].band(self.rng.bipolar(), f, wq) * g;
        }
        if spec.insects > 0.0 {
            self.insect_ph = (self.insect_ph + tau * 23.0 / sr) % tau;
            let to = if self.insect_on { 1.0 } else { 0.0 };
            self.insect_gate += (to - self.insect_gate) * (1.0 / (0.6 * sr));
            let am = (self.insect_ph.sin() * 0.5 + 0.5).powi(3);
            let f = 2.0 * (std::f32::consts::PI * 4600.0 / sr).sin();
            let y = self.insect.band(self.rng.bipolar(), f, 9.0) * am * self.insect_gate * spec.insects * 0.5;
            l += y * 0.7;
            r += y;
        }
        if spec.rumble > 0.0 {
            let k = 1.0 - (-tau * 70.0 / sr).exp();
            self.rumble[0] += (self.rng.bipolar() - self.rumble[0]) * k;
            self.rumble[1] += (self.rumble[0] - self.rumble[1]) * k;
            let y = self.rumble[1] * spec.rumble * (0.6 + 0.4 * self.gust) * 6.0;
            l += y;
            r += y;
        }
        let drip = (spec.drips > 0.0 && self.rng.unit() < spec.drips / sr).then(|| self.rng.bipolar() * 0.8);

        // The loops carry their own room: a little send only.
        ScoreSample { l: l * level, r: r * level, send: ((l + r - 0.8 * (ml + mr)) * 0.25 + bell * 0.8) * level, drip }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(s: &mut Score, secs: f32) -> (f32, usize) {
        let n = (secs * s.sr) as usize;
        let (mut e, mut drips) = (0.0f64, 0);
        for _ in 0..n {
            let x = s.sample();
            assert!(x.l.is_finite() && x.r.is_finite() && x.send.is_finite());
            e += (x.l * x.l + x.r * x.r) as f64;
            drips += x.drip.is_some() as usize;
        }
        (((e / n as f64) as f32).sqrt(), drips)
    }

    #[test]
    fn every_mood_plays_and_music_zero_is_silent() {
        for m in Mood::ALL {
            let mut s = Score::new(48_000, 7);
            s.set(m, 0.3, 1.0, false);
            // The first chord comes in at once.
            let (rms, _) = play(&mut s, 8.0);
            assert!(rms > 1e-4 && rms < 0.2, "{m:?} rms {rms}");
            s.set(m, 0.3, 0.0, false);
            play(&mut s, 8.0);
            let (rms, _) = play(&mut s, 1.0);
            assert!(rms == 0.0, "{m:?} at music 0: {rms}");
        }
    }

    #[test]
    fn tension_brings_the_drone_and_caves_drip() {
        let mut calm = Score::new(48_000, 3);
        let mut tense = Score::new(48_000, 3);
        calm.set(Mood::Caves, 0.0, 1.0, false);
        tense.set(Mood::Caves, 1.0, 1.0, false);
        let (a, drips) = play(&mut calm, 10.0);
        let (b, _) = play(&mut tense, 10.0);
        assert!(b > a * 1.2, "tension adds weight: {a} vs {b}");
        assert!(drips > 2, "caves drip: {drips}");
    }

    /// Its cost on the audio thread, printed (`--nocapture`): a second of
    /// the busiest mood, with tension, against a second of real time.
    #[test]
    fn a_second_of_score_is_cheap() {
        let mut s = Score::new(48_000, 5);
        s.set(Mood::Jungle, 0.8, 1.0, false);
        play(&mut s, 2.0);
        let t0 = std::time::Instant::now();
        play(&mut s, 1.0);
        let ms = t0.elapsed().as_secs_f32() * 1e3;
        println!("score: {ms:.2} ms for a second of sound");
        assert!(ms < 200.0, "{ms} ms");
    }

    /// Loops take the pad's place and the fight layer comes in with the
    /// tension: a quiet calm loop and a loud fight loop, at 0 and at 1.
    #[test]
    fn loops_replace_the_pad_and_follow_the_fight() {
        use super::super::music::{Music, Track};
        let loop_of = |amp: f32| {
            let l: Vec<i16> = (0..48_000).map(|i| ((i as f32 * 0.03).sin() * amp) as i16).collect();
            Track { r: l.clone(), l }
        };
        let music = Arc::new(Music::of_tracks(vec![loop_of(2000.0), loop_of(2000.0), loop_of(8000.0)]));
        let run = |tension: f32| {
            let mut s = Score::new(48_000, 3);
            s.set_music(Some(music.clone()));
            s.set(Mood::Meadow, tension, 1.0, false);
            play(&mut s, 12.0);
            play(&mut s, 2.0).0
        };
        let (calm, fight) = (run(0.0), run(1.0));
        assert!(calm > 0.01, "the loop plays: {calm}");
        assert!(fight > calm * 2.5, "the fight layer is the loud one: {calm} vs {fight}");
        // Off is still off.
        let mut s = Score::new(48_000, 3);
        s.set_music(Some(music));
        s.set(Mood::Meadow, 0.5, 0.0, false);
        play(&mut s, 8.0);
        assert_eq!(play(&mut s, 1.0).0, 0.0);
    }

    /// The loops change layer only on a bar line (2026-12-02), going up on
    /// the next bar and down on the next 4-bar phrase, and an ended planet
    /// lets its fight go in seconds where a lull holds it.
    #[test]
    fn layers_change_on_bar_lines_and_settle_at_the_end() {
        use super::super::music::{Music, Track};
        // 2.4 s loops: bars of 0.1 s, 4,800 samples.
        let loop_of = |amp: f32| {
            let l: Vec<i16> = (0..115_200).map(|i| ((i as f32 * 0.03).sin() * amp) as i16).collect();
            Track { r: l.clone(), l }
        };
        let music = Arc::new(Music::of_tracks(vec![loop_of(1000.0), loop_of(2000.0), loop_of(4000.0), loop_of(8000.0)]));
        let bar = 115_200 / MUSIC_BARS;
        let mut s = Score::new(48_000, 3);
        s.set_music(Some(music.clone()));
        s.set(Mood::Meadow, 0.0, 1.0, false);
        play(&mut s, 3.0);
        assert_eq!(s.layer, 0);
        s.set(Mood::Meadow, 1.0, 1.0, false);
        let mut changes = 0;
        for _ in 0..(4 * 48_000) {
            let was = s.layer;
            s.sample();
            if s.layer != was {
                changes += 1;
                // Changed in the first slow-control block of a bar.
                assert!((s.pos - 1) % 115_200 % bar < 64, "a change off the bar line at {}", s.pos % 115_200);
            }
        }
        assert!(changes >= 1 && s.layer == 3, "the fight reached the top layer: {changes} changes, layer {}", s.layer);
        assert!(s.w_now[3] > 0.99, "the top layer plays alone: {:?}", s.w_now);
        // A lull holds the fight; the planet's end lets it go.
        let run = |settle: bool| {
            let mut s = Score::new(48_000, 3);
            s.set_music(Some(music.clone()));
            s.set(Mood::Meadow, 1.0, 1.0, false);
            play(&mut s, 6.0);
            s.set(Mood::Meadow, 0.0, 1.0, false);
            s.settle(settle);
            play(&mut s, 8.0);
            s.layer
        };
        assert_eq!(run(false), 3, "a lull keeps the fight");
        assert_eq!(run(true), 0, "an ended planet settles to calm");
        // Hysteresis: a held tension on a boundary picks a side and stays.
        let b = 0.5 * (layer_centre(4, 1) + layer_centre(4, 2));
        assert_eq!(layer_for(4, b, 1), 1);
        assert_eq!(layer_for(4, b, 2), 2);
        assert_eq!(layer_for(4, 1.0, 0), 3);
        assert_eq!(layer_for(4, 0.0, 3), 0);
    }

    /// A folder with other takes swaps take only on 8-bar section lines
    /// (2026-12-02), and every take gets played.
    #[test]
    fn takes_swap_on_section_lines() {
        use super::super::music::{Music, Track};
        // 2.4 s loops, take k a constant 1000·(k+1): the take playing reads
        // straight off the output's sign-free level.
        let flat = |v: i16| Track { l: vec![v; 115_200], r: vec![v; 115_200] };
        let music = Arc::new(Music::of_takes(vec![flat(1000)], vec![vec![flat(2000)], vec![flat(3000)]]));
        let section = 115_200 / MUSIC_BARS * SECTION_BARS;
        let mut s = Score::new(48_000, 5);
        s.set_music(Some(music));
        s.set(Mood::Meadow, 0.0, 1.0, false);
        let mut seen = [false; 3];
        let mut changes = 0;
        for _ in 0..(60 * 48_000) {
            let was = s.take;
            s.sample();
            if s.take != was {
                changes += 1;
                assert_eq!((s.pos - 1) % section, 0, "a take change off the section line at {}", s.pos);
            }
            seen[s.take] = true;
        }
        assert!(changes >= 10, "the takes are re-dealt: {changes} changes in 60 s (25 sections)");
        assert!(seen.iter().all(|&b| b), "every take plays: {seen:?}");
    }

    /// A landing starts the loops again from bar 1 (2026-12-03), and the
    /// music's grid and chord read off the playhead.
    #[test]
    fn a_landing_starts_at_bar_one_on_the_grid() {
        use super::super::music::{Music, Track};
        let loop_of = |amp: f32| {
            let l: Vec<i16> = (0..115_200).map(|i| ((i as f32 * 0.03).sin() * amp) as i16).collect();
            Track { r: l.clone(), l }
        };
        let music = Arc::new(Music::of_tracks(vec![loop_of(1000.0), loop_of(4000.0)]));
        let mut s = Score::new(48_000, 3);
        s.set_music(Some(music));
        s.set(Mood::Menu, 0.0, 1.0, false);
        play(&mut s, 3.7);
        assert!(s.pos > 3 * 48_000, "the menu's loops run on: {}", s.pos);
        assert!(s.chord_now().is_some() && s.next_step(16).is_some());
        // The same set plays on the planet: only the landing restarts it.
        s.set(Mood::Meadow, 0.0, 1.0, false);
        s.restart();
        assert!(s.chord_now().is_none(), "no grid while it fades out");
        play(&mut s, 1.5);
        assert!(s.pos < 48_000 / 2, "playing again from the top: {}", s.pos);
        play(&mut s, 1.0);
        let len = 115_200;
        let bar = s.pos % len * MUSIC_BARS / len;
        assert_eq!(s.chord_now(), Some(LOOP_CHORDS[bar % 4]));
        let (k, secs) = s.next_step(16).unwrap();
        let step = s.step_secs(16).unwrap();
        assert!((0.0..step).contains(&secs) || secs == 0.0, "the next 16th is ahead, within one: {secs} of {step}");
        assert!((s.secs_to_step(16, k + 3).unwrap() - secs - 3.0 * step).abs() < 1e-3);
        // Music off: no grid, so the heartbeat and stingers fall back.
        s.set(Mood::Meadow, 0.0, 0.0, false);
        play(&mut s, 8.0);
        assert!(s.next_step(16).is_none());
    }

    /// The lead comes in for whole sections now and then (2026-12-03):
    /// only on section lines, never two sections running, at least
    /// `LEAD_GAP` sections apart, about one section in six over a long calm
    /// stretch; and climbing into the fight makes it likely.
    #[test]
    fn the_lead_comes_in_now_and_then() {
        use super::super::music::{Music, Track};
        let flat = |v: i16| Track { l: vec![v; 115_200], r: vec![v; 115_200] };
        let music = Arc::new(Music::of_lead(vec![flat(1000), flat(1000), flat(1000), flat(1000)], (0..4).map(|_| flat(500)).collect()));
        let section = 115_200 / MUSIC_BARS * SECTION_BARS;
        let mut s = Score::new(48_000, 9);
        s.set_music(Some(music.clone()));
        s.set(Mood::Meadow, 0.0, 1.0, false);
        let (mut on, mut runs, mut gaps, mut since) = (0usize, 0usize, Vec::new(), 0usize);
        let mut sections = 0;
        let mut was = false;
        for _ in 0..(400 * 48_000) {
            s.sample();
            if s.lead_on != was {
                assert_eq!((s.pos - 1) % section, 0, "a lead change off the section line at {}", s.pos);
            }
            if s.pos > 1 && (s.pos - 1).is_multiple_of(section) {
                sections += 1;
                if s.lead_on {
                    on += 1;
                    if !was {
                        runs += 1;
                        gaps.push(since);
                    }
                    since = 0;
                } else {
                    since += 1;
                }
                assert!(!(was && s.lead_on), "two lead sections running");
            }
            was = s.lead_on;
        }
        assert_eq!(on, runs, "one section at a time");
        assert!(gaps.iter().skip(1).all(|&g| g >= LEAD_GAP as usize), "{gaps:?}");
        let share = on as f32 / sections as f32;
        assert!((0.08..0.28).contains(&share), "the lead plays {on} of {sections} sections");
        // Into the fight: an eligible section line after the climb mostly
        // brings it (`LEAD_ENTRY`), against `LEAD_CHANCE` otherwise.
        let (mut trials, mut hits) = (0, 0);
        for seed in 0..40 {
            let mut s = Score::new(48_000, seed);
            s.set_music(Some(music.clone()));
            s.set(Mood::Meadow, 0.0, 1.0, false);
            play(&mut s, 1.0);
            s.set(Mood::Meadow, 1.0, 1.0, false);
            let mut prev = (false, 0, false);
            for _ in 0..(4 * 48_000) {
                s.sample();
                if s.pos > 1 && (s.pos - 1).is_multiple_of(section) && prev.0 && prev.1 >= LEAD_GAP && !prev.2 {
                    trials += 1;
                    hits += s.lead_on as usize;
                }
                prev = (s.rose, s.lead_rest, s.lead_on);
            }
        }
        assert!(trials >= 10 && hits * 2 > trials, "the fight brings the lead {hits} of {trials}");
    }

    /// A climb is announced by a riser and lands with a hit on the line it
    /// changes on; a fall sweeps down (2026-12-03).
    #[test]
    fn climbs_rise_and_land_and_falls_sweep() {
        use super::super::music::{Music, Track};
        let loop_of = |amp: f32| {
            let l: Vec<i16> = (0..115_200).map(|i| ((i as f32 * 0.03).sin() * amp) as i16).collect();
            Track { r: l.clone(), l }
        };
        let music = Arc::new(Music::of_tracks(vec![loop_of(1000.0), loop_of(2000.0), loop_of(4000.0), loop_of(8000.0)]));
        let mut s = Score::new(48_000, 3);
        s.set_music(Some(music));
        s.set(Mood::Meadow, 0.0, 1.0, false);
        play(&mut s, 3.0);
        s.set(Mood::Meadow, 1.0, 1.0, false);
        let (mut rose, mut landed) = (false, false);
        for _ in 0..(3 * 48_000) {
            let was = s.layer;
            rose |= s.riser > 0;
            s.sample();
            if s.layer > was {
                landed |= s.hit > 0.99 && s.boom > 0.99;
            }
        }
        assert!(rose && landed, "riser {rose}, hit {landed}");
        s.set(Mood::Meadow, 0.0, 1.0, false);
        s.settle(true);
        let mut fell = false;
        for _ in 0..(10 * 48_000) {
            s.sample();
            fell |= s.fall > 0;
        }
        assert!(fell && s.layer == 0, "a fall swept down to calm");
    }

    #[test]
    fn the_same_seed_plays_the_same() {
        let run = || {
            let mut s = Score::new(48_000, 11);
            s.set(Mood::Jungle, 0.5, 1.0, false);
            (0..48_000).map(|_| s.sample().l).collect::<Vec<f32>>()
        };
        assert_eq!(run(), run());
    }
}
