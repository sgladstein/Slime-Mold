//! **The slime's voice: a deep creature in a cave** (2026-11-29).
//!
//! The owner, on the slime voices page: "the slime sound needs an overhall
//! and probably quieter except maybe during attacks". Of four directions
//! (creature, wet, hive, whispers) he picked the deep creature, then of six
//! creatures: "Distant titan and breathing beast are my favorite. I liked
//! the vibe of gut, and many of the sounds, but I disliked the main bubbling
//! sound" and "I liked the suspense feel of the distant titan. Dont lose
//! that". Of four blends he picked B4, all three: the beast's breath and
//! growl, the gut's groans and a slow low rumble (its bubble blips left
//! out), all in the titan's long dark cave. The sketches are numpy
//! (`Reports/slime-voices-2026-11-29/creature.py`, `blend.py`); this is
//! that recipe a sample at a time.
//!
//! Source-filter: a glottal pulse train with jitter and shimmer (so it is
//! never a machine) through three moving vowel formants, plus breath noise.
//! `attack` 0 ..= 1 (`world::WorldListener`'s attack) drives it: a slow
//! breath and the odd far groan at rest; in an attack the breath quickens,
//! the growl opens under it, the groans turn to a roar and snarls land on
//! the worst moments. The cave (`Cave`) is shared by every body voice and
//! is where the suspense lives: the creature is heard as much in its echo
//! as in itself.
//!
//! Replaced: the 11-20 drone, a sub tone and two partials under a noise
//! band swelling with the breath ("a constant hum", 22% of a fight).

use std::f32::consts::TAU;

/// A small xorshift, so the voice owns its randomness.
#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Roughly unit variance.
    fn noise(&mut self) -> f32 {
        (self.unit() * 2.0 - 1.0) * 1.73
    }
}

/// Noise that wanders at about `rate` Hz: straight lines between random
/// points (numpy's `smooth_noise`), roughly unit variance.
#[derive(Clone, Copy, Default)]
struct Slow {
    from: f32,
    to: f32,
    at: f32,
}

impl Slow {
    fn step(&mut self, rate: f32, sr: f32, rng: &mut Rng) -> f32 {
        self.at += rate / sr;
        if self.at >= 1.0 {
            self.at -= 1.0;
            self.from = self.to;
            self.to = rng.noise();
        }
        self.from + (self.to - self.from) * self.at
    }
}

/// A band-pass with unity gain at its centre (the numpy band's).
#[derive(Clone, Copy, Default)]
struct Band {
    b0: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Band {
    /// `bw` in octaves as the numpy recipe gives it.
    fn set(&mut self, f0: f32, bw: f32, sr: f32) {
        let q = 0.85 / bw;
        let w0 = TAU * f0.clamp(30.0, sr * 0.45) / sr;
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.a1 = -2.0 * w0.cos() / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * (x - self.x2) - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// A glottal pulse train: sharp pulses at `f0` with jitter and shimmer;
/// `rough` adds a rattle an octave down.
#[derive(Clone, Copy, Default)]
struct Throat {
    ph: f32,
    jit: Slow,
    shim: Slow,
    rattle: Slow,
}

impl Throat {
    fn step(&mut self, f0: f32, rough: f32, sr: f32, rng: &mut Rng) -> f32 {
        let jit = 1.0 + 0.02 * self.jit.step(30.0, sr, rng);
        self.ph = (self.ph + TAU * f0 * jit / sr) % (2.0 * TAU);
        let p8 = |x: f32| {
            let s = x.sin().max(0.0);
            let s2 = s * s;
            let s4 = s2 * s2;
            s4 * s4
        };
        // 35/256: the pulse's mean over a cycle.
        let mut src = p8(self.ph) - 0.137;
        src += rough * (p8(self.ph * 0.5) - 0.137) * (0.5 + 0.5 * self.rattle.step(8.0, sr, rng));
        src * (1.0 + 0.15 * self.shim.step(12.0, sr, rng))
    }
}

/// Three vowel formants.
#[derive(Clone, Copy, Default)]
struct Vowel {
    f: [Band; 3],
}

impl Vowel {
    fn set(&mut self, fs: [f32; 3], bws: [f32; 3], sr: f32) {
        for k in 0..3 {
            self.f[k].set(fs[k], bws[k], sr);
        }
    }
    fn run(&mut self, x: f32, gains: [f32; 3]) -> f32 {
        gains[0] * self.f[0].run(x) + gains[1] * self.f[1].run(x) + gains[2] * self.f[2].run(x)
    }
}

/// One creature (`synth::BodyVoice` carries one per body slot).
#[derive(Clone, Copy)]
pub struct Creature {
    rng: Rng,
    /// The attack, eased a little more here so a step never clicks.
    att: f32,
    breath_ph: f32,
    breath_band: Band,
    growl: Throat,
    growl_v: Vowel,
    gut: Throat,
    gut_v: Vowel,
    gut_wobble: Slow,
    gut_gate: Slow,
    rumble: Band,
    rumble_gate: Slow,
    snarl: Snarl,
    t: u32,
}

/// A snarl: 0.7 s of a rough throat gliding down through open vowels.
#[derive(Clone, Copy, Default)]
struct Snarl {
    on: bool,
    t: f32,
    amp: f32,
    throat: Throat,
    v: Vowel,
}

/// The snarl's length, s.
const SNARL: f32 = 0.7;

impl Creature {
    pub fn new(seed: u64) -> Self {
        Creature {
            rng: Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            att: 0.0,
            breath_ph: 0.0,
            breath_band: Band::default(),
            growl: Throat::default(),
            growl_v: Vowel::default(),
            gut: Throat::default(),
            gut_v: Vowel::default(),
            gut_wobble: Slow::default(),
            gut_gate: Slow::default(),
            rumble: Band::default(),
            rumble_gate: Slow::default(),
            snarl: Snarl::default(),
            t: 0,
        }
    }

    /// One dry sample (the cave is `Cave`'s). `pitch` is the old drone's
    /// sub tone (48 Hz for the main body, higher for a cut-off piece),
    /// `breath` its breaths a second (0.25), `rough` its strain, `bright`
    /// its eating, `attack` 0 ..= 1.
    pub fn sample(&mut self, pitch: f32, breath: f32, rough: f32, bright: f32, attack: f32, sr: f32) -> f32 {
        self.att += (attack.clamp(0.0, 1.0) - self.att) * (1.0 / (0.05 * sr));
        let a = self.att;
        let s = pitch / 48.0;
        let rng = &mut self.rng;
        // The breath: slow at rest (0.18 a second), quick in an attack.
        let rate = breath / 0.25 * (0.18 + 0.42 * a);
        self.breath_ph = (self.breath_ph + rate / sr) % 1.0;
        let bph = TAU * self.breath_ph;
        let e = 0.5 - 0.5 * bph.cos();
        let e = e * e;
        if self.t.is_multiple_of(64) {
            let fc = (250.0 + 450.0 * a + 75.0 * bph.sin()) * (1.0 + 0.5 * bright);
            self.breath_band.set(fc, 0.6, sr);
            self.growl_v.set([300.0 + 350.0 * a, 800.0 + 400.0 * a, 2200.0], [0.45, 0.35, 0.3], sr);
            self.gut_v.set([260.0 + 200.0 * a, 700.0 + 200.0 * a, 1800.0], [0.45, 0.35, 0.3], sr);
            self.rumble.set(60.0 + 60.0 * a, 0.7, sr);
            if self.snarl.on {
                self.snarl.v.set([700.0, 1200.0, 2500.0], [0.45, 0.35, 0.3], sr);
            }
        }
        self.t = self.t.wrapping_add(1);
        let br = self.breath_band.run(rng.noise()) * e * (0.25 + 0.75 * a);
        // The beast's growl, opening under the breath in an attack.
        let a14 = a.powf(1.4);
        let f0 = s * (42.0 + 20.0 * a) + 3.0 * bph.sin();
        let g = self.growl_v.run(self.growl.step(f0, (0.6 * a).max(0.4 * rough), sr, rng), [1.0, 0.6, 0.3]);
        let beast = br + g * a14 * 1.4;
        // The gut: deep groans now and then at rest, a roar in an attack,
        // and a slow low rumble (not the gurgle he disliked).
        let f0 = s * (35.0 + 25.0 * a) + 8.0 * self.gut_wobble.step(0.8, sr, rng);
        let groan = self.gut_v.run(self.gut.step(f0, 0.8, sr, rng), [1.0, 0.5, 0.2]);
        let gate = self.gut_gate.step(0.4, sr, rng).clamp(0.0, 1.0);
        let rg = 0.6 + 0.4 * self.rumble_gate.step(0.7, sr, rng);
        let rumble = self.rumble.run(rng.noise()) * rg * rg * (0.4 + a);
        let gut = groan * (0.15 * gate + a14 * 1.1) + 0.6 * rumble;
        // Snarls, a few a minute in a full attack, almost never at rest.
        let mut sn = 0.0;
        if !self.snarl.on && rng.unit() < (0.01 + 0.29 * a) / sr {
            self.snarl.on = true;
            self.snarl.t = 0.0;
            self.snarl.amp = 0.9 * a;
            self.snarl.v.set([700.0, 1200.0, 2500.0], [0.45, 0.35, 0.3], sr);
        }
        if self.snarl.on {
            let tt = self.snarl.t;
            let f0 = s * (75.0 - 20.0 * tt / SNARL);
            let env = (tt / 0.08).min(1.0) * (-(tt - SNARL * 0.4).max(0.0) / (SNARL * 0.25)).exp();
            sn = self.snarl.v.run(self.snarl.throat.step(f0, 0.8, sr, rng), [1.0, 0.6, 0.3]) * env * self.snarl.amp;
            self.snarl.t += 1.0 / sr;
            if self.snarl.t >= SNARL * 2.0 {
                self.snarl.on = false;
            }
        }
        beast + 0.9 * gut + sn
    }
}

/// **The titan's cave**: a long, dark reverb (about 6 s to fall 60 dB,
/// highs damped), four combs into two all-passes a side.
pub struct Cave {
    combs: [[Comb; 4]; 2],
    alls: [[AllPass; 2]; 2],
}

struct Comb {
    buf: Vec<f32>,
    i: usize,
    fb: f32,
    lp: f32,
    damp: f32,
}

impl Comb {
    fn new(len: usize, rt60: f32, sr: f32, dark: f32) -> Self {
        let fb = 10f32.powf(-3.0 * len as f32 / sr / rt60);
        Comb { buf: vec![0.0; len], i: 0, fb, lp: 0.0, damp: 1.0 - (-TAU * dark / sr).exp() }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.lp += (y - self.lp) * self.damp;
        self.buf[self.i] = x + self.lp * self.fb;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

struct AllPass {
    buf: Vec<f32>,
    i: usize,
}

impl AllPass {
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let d = self.buf[self.i];
        let y = d - 0.6 * x;
        self.buf[self.i] = x + 0.6 * y;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

/// How long the cave rings, s to fall 60 dB (the sketch's tail fell as
/// exp(-t / 0.9), 6.2 s).
const RT60: f32 = 6.0;
/// The cave's dark: highs over about this damped each pass.
const DARK: f32 = 2500.0;
/// Scales the cave's output to about the dry's loudness (measured on noise,
/// `the_cave_rings_on_at_the_dry_level`).
const CAVE_GAIN: f32 = 0.33;

impl Cave {
    pub fn new(sr: f32) -> Self {
        let ms = |m: f32| ((m * 0.001 * sr) as usize).max(1);
        let side = |off: f32| {
            [Comb::new(ms(37.1 + off), RT60, sr, DARK), Comb::new(ms(41.3 + off), RT60, sr, DARK), Comb::new(ms(47.9 + off), RT60, sr, DARK), Comb::new(ms(53.7 + off), RT60, sr, DARK)]
        };
        let alls = |off: f32| [AllPass { buf: vec![0.0; ms(5.0 + off)], i: 0 }, AllPass { buf: vec![0.0; ms(1.7 + off * 0.3)], i: 0 }];
        Cave { combs: [side(0.0), side(1.9)], alls: [alls(0.0), alls(0.7)] }
    }

    /// The wet (left, right) for a dry input.
    pub fn run(&mut self, x: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        for (s, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            for c in self.combs[s].iter_mut() {
                y += c.run(x);
            }
            for a in self.alls[s].iter_mut() {
                y = a.run(y);
            }
            *o = y * CAVE_GAIN;
        }
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    fn voice(attack: f32, secs: f32) -> Vec<f32> {
        let mut c = Creature::new(3);
        (0..(secs * 48_000.0) as usize).map(|_| c.sample(48.0, 0.25, 0.15, 0.0, attack, 48_000.0)).collect()
    }

    /// Quiet at rest, loud in an attack (the sketch: 14 dB apart), and
    /// always finite and bounded.
    #[test]
    fn the_creature_rests_quiet_and_roars_in_an_attack() {
        let rest = voice(0.05, 10.0);
        let hot = voice(1.0, 10.0);
        assert!(rest.iter().chain(&hot).all(|v| v.is_finite() && v.abs() < 4.0));
        let (r, h) = (rms(&rest), rms(&hot));
        assert!(r > 1e-4, "it breathes at rest: {r}");
        assert!(h > r * 3.0, "an attack is far louder: {r} -> {h}");
    }

    /// The cave rings on after the dry stops, at about the dry's level.
    #[test]
    fn the_cave_rings_on_at_the_dry_level() {
        let mut cave = Cave::new(48_000.0);
        let mut rng = Rng(7);
        let n = 96_000;
        let mut wet = Vec::new();
        let mut dry = Vec::new();
        for k in 0..n * 2 {
            let x = if k < n { rng.noise() * 0.1 } else { 0.0 };
            if k < n {
                dry.push(x);
            }
            wet.push(cave.run(x).0);
        }
        let (d, w) = (rms(&dry), rms(&wet[n / 2..n]));
        assert!(w > d * 0.5 && w < d * 2.0, "the cave sits near the dry: {d} vs {w}");
        let tail = rms(&wet[n + 24_000..n + 48_000]);
        assert!(tail > w * 0.1, "it rings on after the dry stops: {tail}");
    }
}
