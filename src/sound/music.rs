//! **Recorded music**: loops loaded from files and layered by the fight
//! (2026-11-28). The owner, on four code-made directions: "C and D are
//! best so far. But still need improvement. Have we tried actually gen-AI
//! for the music of a hybrid approach?" This is the game's half of that
//! hybrid. Music made anywhere (a gen-AI service, a composer, the code
//! prototypes) goes in as loops; the score plays them and fades between
//! them by the same `tension` that drove the code-made pad, so the music
//! joins a fight and falls away after it.
//!
//! **Files**: `assets/music/<mood>/<layer>.ogg` (or `.wav`), where `<mood>`
//! is a planet's biome in lower case (`meadow`, `fen`, `caves` ... and
//! `menu`; [`Mood::name`]) or `any` for every planet without its own
//! folder, and `<layer>` is `calm`, `build`, `fight` or `peak` (a big
//! fight: kills fast, slime on the soldiers). One to four layers a folder, any subset; with one the music never changes with the
//! fight. The layers of a folder play from one playhead, so they must
//! share a tempo and bar grid: made as one piece at three intensities, a
//! crossfade lands on the same beat. Each wraps at its own length, so make
//! them the same length. `LARDER_MUSIC=DIR` reads another folder
//! (`LARDER_MUSIC=off`: none, today's code-made pad).
//!
//! **Level**: a folder is scaled as one, by its calm layer's loudness (an
//! RMS, `CALM_RMS`), so layers keep their own levels against each other
//! (a louder fight stays louder) and a hot master from a generator lands
//! where the pad sat. Planets with no music file keep the code-made pad.
//!
//! Decoded once at start, resampled to the device rate (linear) and kept
//! as 16-bit, so the audio thread only reads memory: about 11.5 MB a
//! minute of stereo layer at 48 kHz.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::Mood;

/// The layers, quiet to loud, as files name them.
pub const LAYERS: [&str; 4] = ["calm", "build", "fight", "peak"];

/// The RMS a folder's calm layer is scaled to, before the score's level.
/// The code-made pad measured 0.05-0.08 RMS a channel at tension 0.3 on
/// the moods (`every_mood_plays_and_music_zero_is_silent`'s range, before
/// `SCORE_LEVEL`); the calm layer sits at its top, so the loops come in
/// at about the pad's loudness and the fight layer above it.
pub const CALM_RMS: f32 = 0.08;

/// One loop, stereo, at the bank's rate.
pub struct Track {
    pub l: Vec<i16>,
    pub r: Vec<i16>,
}

impl Track {
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn is_empty(&self) -> bool {
        self.l.is_empty()
    }
}

/// One folder's layers, quiet to loud, and the gain that puts its calm
/// layer at `CALM_RMS`.
pub struct MusicSet {
    pub name: String,
    pub layers: Vec<Track>,
    /// Other takes of the same loops (`calm-b.ogg`, `build-b.ogg`, ...;
    /// then `-c`, ...): the same bars and chords played differently, which
    /// the score swaps between at each 8-bar section (`SECTION_BARS`) so a
    /// two-hour run does not hear one loop 120 times (the 12-02 review).
    /// A take is kept only when every layer has it, at the same length.
    pub alts: Vec<Vec<Track>>,
    /// The tune alone, one a layer (`calm-lead.ogg`, ...; 2026-12-03), laid
    /// over any take for an occasional section (`score::LEAD_CHANCE`): the
    /// owner, after a playtest, liked the square lead "coming in
    /// occasionally" but not "repeated over and over for most of the game".
    /// Empty when the folder has none, or not one for every layer at the
    /// main take's length.
    pub lead: Vec<Track>,
    pub gain: f32,
}

impl MusicSet {
    /// How many takes: the main one and its `alts`.
    pub fn takes(&self) -> usize {
        1 + self.alts.len()
    }

    /// Layer `layer` of take `take` (0 is the main take).
    pub fn track(&self, take: usize, layer: usize) -> &Track {
        if take == 0 {
            &self.layers[layer]
        } else {
            &self.alts[take - 1][layer]
        }
    }
}

/// Every folder found, and which plays on each mood.
pub struct Music {
    pub sets: Vec<MusicSet>,
    pub by_mood: [Option<usize>; Mood::COUNT],
}

impl Music {
    /// The folder the game reads: `LARDER_MUSIC`, else `assets/music` at
    /// the repo's root. `None` for `LARDER_MUSIC=off`.
    pub fn dir() -> Option<PathBuf> {
        match std::env::var("LARDER_MUSIC") {
            Ok(v) if v == "off" => None,
            Ok(v) if !v.is_empty() => Some(PathBuf::from(v)),
            _ => Some(crate::build::root().join("assets/music")),
        }
    }

    /// Load the game's music for a device at `sample_rate`, with one line
    /// a folder on stderr. `None` when there is none.
    pub fn load_game(sample_rate: u32) -> Option<Arc<Music>> {
        let dir = Music::dir()?;
        let m = Music::load(&dir, sample_rate, &mut |s| eprintln!("music: {s}"));
        m.map(Arc::new)
    }

    /// `load_game`, kept: a device reopened at the same rate (a stream that
    /// died, `super::Output`) reuses what was decoded, not a stall on the
    /// game thread decoding it again.
    pub fn load_cached(sample_rate: u32) -> Option<Arc<Music>> {
        static CACHE: std::sync::Mutex<Option<(u32, Option<Arc<Music>>)>> = std::sync::Mutex::new(None);
        let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((sr, m)) = c.as_ref() {
            if *sr == sample_rate {
                return m.clone();
            }
        }
        let m = Music::load_game(sample_rate);
        *c = Some((sample_rate, m.clone()));
        m
    }

    /// Load every mood folder under `dir`. `say` hears one line a folder
    /// loaded and one a file refused.
    pub fn load(dir: &Path, sample_rate: u32, say: &mut dyn FnMut(String)) -> Option<Music> {
        let mut sets = Vec::new();
        let mut by_mood = [None; Mood::COUNT];
        let mut any = None;
        let mut folders: Vec<String> = Mood::ALL.iter().map(|m| m.name().to_string()).collect();
        folders.push("any".to_string());
        for name in folders {
            let sub = dir.join(&name);
            if !sub.is_dir() {
                continue;
            }
            let mut layers = Vec::new();
            for layer in LAYERS {
                let file = ["ogg", "wav"].iter().map(|e| sub.join(format!("{layer}.{e}"))).find(|p| p.is_file());
                let Some(file) = file else { continue };
                match decode(&file, sample_rate) {
                    Ok(t) if t.len() > sample_rate as usize => layers.push(t),
                    Ok(_) => say(format!("{} is under a second; skipped", file.display())),
                    Err(e) => say(format!("{} not read: {e}", file.display())),
                }
            }
            if layers.is_empty() {
                continue;
            }
            let mut alts = Vec::new();
            for take in ["b", "c", "d", "e"] {
                let mut alt = Vec::new();
                for (k, layer) in LAYERS.iter().take(layers.len()).enumerate() {
                    let file = ["ogg", "wav"].iter().map(|e| sub.join(format!("{layer}-{take}.{e}"))).find(|p| p.is_file());
                    let Some(file) = file else { break };
                    match decode(&file, sample_rate) {
                        Ok(t) if t.len() == layers[k].len() => alt.push(t),
                        Ok(_) => {
                            say(format!("{} is not the length of its main take; skipped", file.display()));
                            break;
                        }
                        Err(e) => {
                            say(format!("{} not read: {e}", file.display()));
                            break;
                        }
                    }
                }
                if alt.len() != layers.len() {
                    break;
                }
                alts.push(alt);
            }
            let mut lead = Vec::new();
            for (k, layer) in LAYERS.iter().take(layers.len()).enumerate() {
                let file = ["ogg", "wav"].iter().map(|e| sub.join(format!("{layer}-lead.{e}"))).find(|p| p.is_file());
                let Some(file) = file else { break };
                match decode(&file, sample_rate) {
                    Ok(t) if t.len() == layers[k].len() => lead.push(t),
                    Ok(_) => {
                        say(format!("{} is not the length of its main take; skipped", file.display()));
                        break;
                    }
                    Err(e) => {
                        say(format!("{} not read: {e}", file.display()));
                        break;
                    }
                }
            }
            if lead.len() != layers.len() {
                lead.clear();
            }
            let rms = rms(&layers[0]).max(1e-4);
            let gain = CALM_RMS / rms;
            let secs: Vec<String> = layers.iter().map(|t| format!("{:.0} s", t.len() as f32 / sample_rate as f32)).collect();
            say(format!("{name}: {} layer(s), {}, {} take(s){}", layers.len(), secs.join(", "), 1 + alts.len(), if lead.is_empty() { "" } else { ", a lead" }));
            let i = sets.len();
            sets.push(MusicSet { name: name.clone(), layers, alts, lead, gain });
            if name == "any" {
                any = Some(i);
            } else if let Some(m) = Mood::ALL.iter().position(|m| m.name() == name) {
                by_mood[m] = Some(i);
            }
        }
        if sets.is_empty() {
            return None;
        }
        for slot in by_mood.iter_mut() {
            if slot.is_none() {
                *slot = any;
            }
        }
        Some(Music { sets, by_mood })
    }

    /// A set from tracks already in memory (tests).
    pub fn of_tracks(layers: Vec<Track>) -> Music {
        let gain = CALM_RMS / rms(&layers[0]).max(1e-4);
        Music { sets: vec![MusicSet { name: "any".into(), layers, alts: Vec::new(), lead: Vec::new(), gain }], by_mood: [Some(0); Mood::COUNT] }
    }

    /// `of_tracks` with other takes (tests).
    pub fn of_takes(layers: Vec<Track>, alts: Vec<Vec<Track>>) -> Music {
        let mut m = Music::of_tracks(layers);
        m.sets[0].alts = alts;
        m
    }

    /// `of_tracks` with a lead track a layer (tests).
    pub fn of_lead(layers: Vec<Track>, lead: Vec<Track>) -> Music {
        let mut m = Music::of_tracks(layers);
        m.sets[0].lead = lead;
        m
    }
}

/// Each layer's weight at a tension (0 ..= 1), equal power (the squares
/// sum to 1), for `n` layers. Calm holds below 0.15, the top layer is
/// whole above 0.85, and between them each pair crossfades with flat
/// stretches where one layer plays alone.
pub fn weights(n: usize, tension: f32) -> [f32; 4] {
    let n = n.min(4);
    let mut w = [0.0; 4];
    if n <= 1 {
        w[0] = 1.0;
        return w;
    }
    let x = ((tension - 0.15) / 0.7).clamp(0.0, 1.0) * (n - 1) as f32;
    let i = (x.floor() as usize).min(n - 2);
    let f = x - i as f32;
    // Hold each layer a while at its own tension: only the middle 60% of
    // each step crossfades.
    let f = ((f - 0.2) / 0.6).clamp(0.0, 1.0);
    let f = f * f * (3.0 - 2.0 * f);
    let th = f * std::f32::consts::FRAC_PI_2;
    w[i] = th.cos();
    w[i + 1] = th.sin();
    w
}

fn rms(t: &Track) -> f32 {
    let n = t.len().max(1);
    let e: f64 = t.l.iter().zip(&t.r).map(|(&a, &b)| (a as f64).powi(2) + (b as f64).powi(2)).sum();
    ((e / (2 * n) as f64).sqrt() / 32768.0) as f32
}

/// Read a file to stereo 16-bit at `sr`.
pub fn decode(path: &Path, sr: u32) -> Result<Track, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let (rate, ch, data) = match ext.as_str() {
        "ogg" => {
            let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::BufReader::new(f)).map_err(|e| e.to_string())?;
            let (rate, ch) = (r.ident_hdr.audio_sample_rate, r.ident_hdr.audio_channels as usize);
            let mut data = Vec::new();
            while let Some(p) = r.read_dec_packet_itl().map_err(|e| e.to_string())? {
                data.extend(p);
            }
            (rate, ch, data)
        }
        "wav" => {
            let mut r = hound::WavReader::open(path).map_err(|e| e.to_string())?;
            let s = r.spec();
            let data: Vec<i16> = match (s.sample_format, s.bits_per_sample) {
                (hound::SampleFormat::Float, _) => r.samples::<f32>().map(|x| x.map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16)).collect::<Result<_, _>>(),
                (hound::SampleFormat::Int, 16) => r.samples::<i16>().collect::<Result<_, _>>(),
                (hound::SampleFormat::Int, b) => {
                    let sh = b as i32 - 16;
                    r.samples::<i32>().map(|x| x.map(|v| (if sh > 0 { v >> sh } else { v << -sh }) as i16)).collect::<Result<_, _>>()
                }
            }
            .map_err(|e| e.to_string())?;
            (s.sample_rate, s.channels as usize, data)
        }
        _ => return Err(format!("not .ogg or .wav: {ext}")),
    };
    if ch == 0 {
        return Err("no channels".into());
    }
    let frames = data.len() / ch;
    let (l, r): (Vec<i16>, Vec<i16>) = (0..frames).map(|i| (data[i * ch], data[i * ch + (ch > 1) as usize])).unzip();
    if rate == sr {
        return Ok(Track { l, r });
    }
    // Linear resampling, wrapping at the end so the loop stays seamless.
    let n = ((frames as u64 * sr as u64) / rate as u64) as usize;
    let step = rate as f64 / sr as f64;
    let at = |v: &[i16], i: usize| {
        let x = i as f64 * step;
        let (a, f) = (x.floor() as usize, x.fract());
        let (p, q) = (v[a % frames] as f64, v[(a + 1) % frames] as f64);
        (p + (q - p) * f) as i16
    };
    Ok(Track { l: (0..n).map(|i| at(&l, i)).collect(), r: (0..n).map(|i| at(&r, i)).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_are_equal_power_and_hold_at_the_ends() {
        for n in 1..=4 {
            for k in 0..=100 {
                let w = weights(n, k as f32 / 100.0);
                let p: f32 = w.iter().map(|x| x * x).sum();
                assert!((p - 1.0).abs() < 1e-4, "n {n} t {k}: {w:?}");
            }
        }
        for k in 0..=100 {
            let w = weights(4, k as f32 / 100.0);
            let p: f32 = w.iter().map(|x| x * x).sum();
            assert!((p - 1.0).abs() < 1e-4, "n 4 t {k}: {w:?}");
        }
        assert!(weights(4, 1.0)[3] > 0.999);
        assert_eq!(weights(3, 0.0), [1.0, 0.0, 0.0, 0.0]);
        assert!(weights(3, 1.0)[2] > 0.999);
        assert!(weights(3, 0.5)[1] > 0.999, "{:?}", weights(3, 0.5));
        assert!(weights(2, 1.0)[1] > 0.999);
    }

    #[test]
    fn a_wav_loads_resampled_and_stereo() {
        let dir = std::env::temp_dir().join(format!("larder-music-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("caves")).unwrap();
        let spec = hound::WavSpec { channels: 1, sample_rate: 24_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(dir.join("caves/calm.wav"), spec).unwrap();
        for i in 0..48_000 {
            w.write_sample(((i as f32 * 0.05).sin() * 8000.0) as i16).unwrap();
        }
        w.finalize().unwrap();
        let mut said = Vec::new();
        let m = Music::load(&dir, 48_000, &mut |s| said.push(s)).expect("loaded");
        assert_eq!(m.sets.len(), 1, "{said:?}");
        assert_eq!(m.sets[0].layers[0].len(), 96_000);
        assert_eq!(m.sets[0].layers[0].l, m.sets[0].layers[0].r);
        assert_eq!(m.by_mood[Mood::Caves as usize], Some(0));
        assert_eq!(m.by_mood[Mood::Fen as usize], None, "no `any` folder: the pad plays");
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The music that ships decodes (`assets/music`).
    #[test]
    fn the_shipped_music_loads() {
        let dir = crate::build::root().join("assets/music");
        if !dir.is_dir() {
            return;
        }
        let mut said = Vec::new();
        let m = Music::load(&dir, 48_000, &mut |s| said.push(s)).expect("assets/music has a folder");
        assert!(said.iter().all(|s| !s.contains("not read")), "{said:?}");
        assert!(m.by_mood.iter().all(|s| s.is_some()), "every planet has music: {said:?}");
    }
}
