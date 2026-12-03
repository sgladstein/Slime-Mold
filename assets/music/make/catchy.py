"""Plasmodia's music, round three (2026-12-02): the same piece made catchier.

The owner: "I like it. We don't need a change in vibe/style, but it needs to
be better or catchy." Round two (`stems.py`) is kept as the base: E, 96 bpm,
wet plucked arpeggios, the square bass, the bubbles, the same drums and the
same four layers on one 60 s, 24-bar grid. A composer's read of what holds it
back:

1. The tune never lines up with the chords. Round two's theme runs in 5-bar
   phrases over a 4-bar chord cycle, so it lands on a different chord each
   time and no phrase ends where the harmony does.
2. The tune clashes with the plucks. The plucks play a minor pentatonic on
   every chord root (E, C, D, A minor), so a C chord is C Eb F G Bb; the tune
   is plain E minor and sings E and B over it, a semitone off Eb and C.
3. No hook. Every note falls on a beat and most are two to four beats long:
   nothing short and repeated for the ear to catch.
4. No repetition and no development. The 40-beat tune plays twice and that
   is all; the arpeggio is one 8-note figure for the whole minute.
5. The tune is buried: a soft, dark tone under brighter plucks.

Four answers, each a full set of four layers, so the owner can pick by ear:

- hook:   a new two-bar hook (G B A G on E minor, G C Bb G on C minor: one
          shape, the chord shifting under it) with an answer that ends open
          the first time and closed the second; plucks accented 3+3+2; the
          hook on a wet lead with a little glide; bars 17-20 rest.
- lift:   the hook, then a second half: the hook in long notes climbing
          C, D, E, B minor, a harmony line in the fight, drums half-time
          under the climb and back in full when the hook returns.
- theme:  round two's tune kept (its opening bar is the same), cut into
          4-bar phrases on the chords; the chords made to fit it (C and D
          major pentatonic, all inside E minor) and a syncopated bass.
- riff:   the hook is in the bass: a syncopated one-bar riff on each chord
          root, doubled by the plucks in a fight, with a short chant on top.

`python3 catchy.py OUT [VARIANT ...]` writes OUT/<variant>/{calm,build,
fight,peak}.wav. Each variant is scaled as `stems.py` scaled round two.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import music  # noqa: E402
from music import kick, midi, noise_hit, taiko, tone  # noqa: E402
from lib import SR, lufs, writewav  # noqa: E402

DUR = 60.0
N = int(DUR * SR)
BEAT = 60 / 96
S16 = BEAT / 4
ROOT = 40  # E2
MINOR = [0, 3, 5, 7, 10, 12, 15]
MAJOR = [0, 2, 4, 7, 9, 12, 14]
PATTERN = [0, 2, 4, 6, 4, 2, 5, 3]
COUNTER = [7, 10, 12, 10, 7, 5, 3, 5]
LAYERS = ['calm', 'build', 'fight', 'peak']

# note names, so the tunes read as music
NAMES = {}
for o in range(2, 7):
    for i, n in enumerate(['C', 'Db', 'D', 'Eb', 'E', 'F', 'Gb', 'G', 'Ab', 'A', 'Bb', 'B']):
        NAMES[f'{n}{o}'] = 12 * (o + 1) + i
NAMES.update({k.replace('Gb', 'F#'): v for k, v in NAMES.items() if 'Gb' in k})
NAMES.update({k.replace('Db', 'C#'): v for k, v in NAMES.items() if 'Db' in k})


def m_(name):
    return NAMES[name]


def add(buf, x, at, pan=0.0):
    """Add x at `at` s, its tail wrapping round to the loop's start."""
    if not want(CUR[0]):
        return
    if CUR[0] == 'drums' and GAIN[0] != 1.0:
        x = x * GAIN[0]
    i = int(round(at * SR)) % N
    if x.ndim == 1:
        th = (np.clip(pan, -1, 1) + 1) * np.pi / 4
        x = np.stack([x * np.cos(th) * 1.414, x * np.sin(th) * 1.414], 1)
    while len(x):
        n = min(len(x), N - i)
        buf[i:i + n] += x[:n]
        x = x[n:]
        i = 0


def circ_reverb(buf, secs=2.5, wet=0.3, hp=200, seed=5):
    n = int(secs * SR)
    t = np.arange(n) / SR
    rng = np.random.default_rng(seed)
    out = buf.copy()
    f = np.fft.rfftfreq(N, 1 / SR)
    for c in range(2):
        ir = np.zeros(N)
        ir[:n] = rng.standard_normal(n) * np.exp(-t / (secs / 6.9))
        IR = np.fft.rfft(ir)
        IR[f < hp] *= 0.2
        IR[f > 7000] *= 0.4
        y = np.fft.irfft(np.fft.rfft(buf[:, c]) * IR, N) / np.sqrt(np.sum(ir ** 2))
        out[:, c] = buf[:, c] + wet * y
    return out


def swell(dur, amp):
    n = int(dur * SR)
    x = noise_hit(dur, 400, 5000, 1.0, a=dur * 0.95, r=dur)
    return x * np.linspace(0, 1, n) ** 2 * amp


def circ_smooth(x, tau):
    """One-pole smoothing done as a circular convolution (the loop wraps)."""
    k = np.exp(-np.arange(N) / SR / tau)
    k /= k.sum()
    return np.fft.irfft(np.fft.rfft(x) * np.fft.rfft(k), N)


# The lead's sound: 'tone' is round two's own tune voice (the owner, 12-02:
# "The original is very electronica sounding which I like"); 'saw' and
# 'square' are classic synth leads. A first cut had a vowel-formant 'wet'
# lead and struck bells in the calm layer; he did not like the bells.
LEAD = os.environ.get('LEAD', 'square')  # the owner's pick, 12-02 14:20Z

# Render one part alone (PARTS=tune,plucks,...), for the listening mixer;
# the parts of a layer sum to the whole layer.
PARTS_ONLY = set(filter(None, os.environ.get('PARTS', '').split(',')))

# The fight mix (2026-12-02 adversarial review: in fight and big fight the
# tune was -8 and -11 dB of the layer and won its own 1-4 kHz band in only
# 53% / 33% of moments, so the versions "sounded alike"). Gains in dB on
# the fight layers (lv >= 2); `plucks` is how the plucks give the tune room
# while it plays: 'same' (as before), 'thin' (8ths), 'down' (an octave
# below the tune, 8ths); `counter_down` drops the big fight's saw line an
# octave out of the tune's register.
# Measured on hook (share of moments the tune beats the rest in 1-4 kHz,
# fight / big fight): as before 49% / 33%; drums -5, lead +4: 73 / 67;
# + plucks 'thin' and counter down: 87 / 86; 'down' instead: 89 / 88. With
# the lead at +3: thin 85 / 83, down 87 / 87. The plucks' arrangement moves
# it more than the lead's level; 'thin' keeps their register and sparkle.
# Takes (2026-12-02, against the one-loop repeat the review measured): the
# game swaps take at each 8-bar section (src/sound/score.rs SECTION_BARS).
# 'a' is the loop as it was; 'b' plays the same bars as a groove variation
# (another arpeggio order, a pickup kick and ghost snares, the bass on the
# off-beat octave, the kick out of each section's last bar under a fill);
# 'c' is a breather (the tune rests, half-time kick for the section's first
# four bars, the bass drops out of its last bar). Written as
# <layer>-b.ogg / <layer>-c.ogg beside the main loops.
TAKE = [os.environ.get('TAKE', 'a')]
# The lead as its own track (2026-12-03, the owner after a playtest: "I like
# the square lead coming in occasionally, but it is too much repeated over
# and over for most of the game"). With LEAD_STEM on (the default) every
# take is the bed alone, and render() writes the tune alone, take a's
# timing, as <layer>-lead: the game lays it over whatever take plays for an
# occasional 8-bar section (src/sound/score.rs LEAD_CHANCE). The stem has
# the tune in every bar, calm's soft voice included, so any section can be
# a lead section. The plucks no longer thin under the tune (they cannot
# know when it plays); the fight mix's tune boost stays. LEAD_STEM=0 bakes
# the tune into takes a and b as before.
LEAD_STEM = os.environ.get('LEAD_STEM', '1') != '0'
LEAD_PASS = [False]  # rendering the lead stem
PATTERN_B = [0, 4, 2, 5, 3, 6, 4, 1]

FIGHT_MIX = dict(drums_db=-5.0, lead_db=3.0, build_lead_db=3.0, plucks='thin', counter_down=True)
CUR = ['all']
GAIN = [1.0]  # the drums' gain in the layer being rendered (FIGHT_MIX)


def want(part):
    return not PARTS_ONLY or part in PARTS_ONLY


# Small speakers (2026-12-02 adversarial review, finding 4: laptop and
# phone speakers roll off under about 150-200 Hz, and the bass and kick
# lived almost wholly below that: on a small speaker the fight lost its
# floor). The bass gets a driven copy of itself kept to 180-1500 Hz, its
# harmonics, which the ear hears as the same low note (the missing
# fundamental); the kick gets a click and a short body near 170 Hz; and
# every layer loses what is under 35 Hz, which no speaker plays and which
# only used up headroom. SMALL=0 renders without, for comparing.
SMALL = os.environ.get('SMALL', '1') != '0'
BASS_UPPER = 0.55   # the driven copy's level against the bass
FREQS = np.fft.rfftfreq(N, 1 / SR)


def band(x, lo=None, hi=None, order=2):
    """A circular (the loop wraps) high- and/or low-pass, Butterworth of
    `order` in magnitude, on each channel of x."""
    shape = np.ones_like(FREQS)
    if lo:
        shape *= 1 / np.sqrt(1 + (lo / np.maximum(FREQS, 1e-3)) ** (2 * order))
    if hi:
        shape *= 1 / np.sqrt(1 + (FREQS / hi) ** (2 * order))
    return np.stack([np.fft.irfft(np.fft.rfft(x[:, c]) * shape, N) for c in range(x.shape[1])], 1)


def bass_upper(bass):
    """The bass's own harmonics, for small speakers: soft-clipped at about
    3x drive, kept to 180-1500 Hz, at the bass's RMS times BASS_UPPER."""
    pk = np.abs(bass).max()
    if pk == 0:
        return bass
    # Steep under 180 Hz (6th order): the clipped copy is mostly its
    # fundamental, which a gentle slope let back in (a first cut added low
    # end, not harmonics: the calm loop's share under 150 Hz went 45 -> 60%).
    up = band(np.tanh(3.0 * bass / pk), 180, 1500, order=6)
    return up * BASS_UPPER * np.sqrt(np.mean(bass ** 2) / (np.mean(up ** 2) + 1e-12))


def punch(amp, f0=120, f1=55, r=0.18, dur=0.6):
    """The kick, with what a small speaker can play of it: a short body at
    170 Hz and a 2.5-6 kHz click on the attack (SMALL)."""
    k = kick(amp, f0, f1, r, dur)
    if not SMALL:
        return k
    # Tried on the fight kick through a 200 Hz 4th-order high-pass (a
    # laptop speaker): plain 23.4 dB down; body 0.3 / 25 ms with a 0.3 click
    # 18.7; body 0.5 / 30 ms with a 0.4 click 15.7 (kept), the full-range
    # kick 0.3 LU louder; 0.6 / 40 ms 14.1 but boxy, a 150 Hz body 16.3.
    n = int(0.12 * SR)
    t = np.arange(n) / SR
    k[:n] += 0.5 * amp * np.sin(2 * np.pi * 170 * t) * np.exp(-t / 0.03)
    c = noise_hit(0.02, 2500, 6000, 0.4 * amp, r=0.005)
    k[:len(c)] += c
    return k


def lead_track(notes, amp, bright, glide=0.028, vib=0.006, octave=0, chorus=0.0045, style=None):
    style = style or LEAD
    if style == 'tone':
        return tone_track(notes, amp, bright, octave)
    return synth_lead(notes, amp, bright, glide=0.012, vib=vib, octave=octave, chorus=0.006, square=style == 'square')


def tone_track(notes, amp, bright, octave=0):
    """Round two's tune voice: soft additive notes with a light vibrato."""
    buf = np.zeros((N, 2))
    for t0, d, m, v in notes:
        add(buf, tone(midi(m + octave), d + 0.5, amp * v * 1.3, partials=6, bright=bright, a=0.04, r=d * 0.8, vib=0.004), t0, 0.1)
    return buf


def synth_lead(notes, amp, bright, glide=0.012, vib=0.006, octave=0, chorus=0.006, square=False):
    """A plain electronic lead: two detuned saws (or squares) through a
    low-pass, one oscillator a phrase with a short glide."""
    return wet_lead(notes, amp * (0.75 if square else 0.6), bright, glide, vib, octave, chorus, plain=True, square=square)


def wet_lead(notes, amp, bright, glide=0.028, vib=0.006, octave=0, chorus=0.0045, plain=False, square=False):
    """A wet lead that glides between notes: notes (t0 s, dur s, midi, vel).

    One continuous oscillator, so a phrase slides like a voice; a delayed
    vibrato on long notes; two vowel-like formants (the slime's 'oo-ah');
    a second, slightly detuned copy for width. Notes must leave the loop's
    seam silent (the oscillator's phase does not wrap)."""
    if not notes:
        return np.zeros((N, 2))
    notes = sorted(notes)
    lf = np.zeros(N)
    env = np.zeros(N)
    vibd = np.zeros(N)
    starts = [int(round(t0 * SR)) % N for t0, _, _, _ in notes]
    for j, (t0, d, m, v) in enumerate(notes):
        i0 = starts[j]
        i1 = starts[(j + 1) % len(notes)]
        val = np.log2(midi(m + octave))
        if i1 > i0:
            lf[i0:i1] = val
        else:
            lf[i0:] = val
            lf[:i1] = val
        n_on = int(d * SR)
        n_rel = int(0.35 * SR)
        t = np.arange(n_on + n_rel) / SR
        e = np.minimum(t / 0.012, 1) * (1 - 0.25 * np.minimum(t / max(d, 0.05), 1))
        e[n_on:] = e[n_on - 1] * np.exp(-(t[n_on:] - t[n_on]) / 0.07)
        e *= v
        vv = np.clip((t - 0.22) / 0.3, 0, 1) * (t < d)
        for arr, src, op in ((env, e, np.maximum), (vibd, vv, np.maximum)):
            k = i0
            s = src
            while len(s):
                n = min(len(s), N - k)
                arr[k:k + n] = op(arr[k:k + n], s[:n])
                s = s[n:]
                k = 0
    # the oscillator's phase jumps at the seam: keep it silent there
    fade = int(0.005 * SR)
    env[:fade] *= np.linspace(0, 1, fade)
    env[-fade:] *= np.linspace(1, 0, fade)
    if len(notes) == 1:
        lf[:] = np.log2(midi(notes[0][2] + octave))
    lf = circ_smooth(lf, glide)
    tt = np.arange(N) / SR
    lf = lf + vibd * np.log2(1 + vib) * np.sin(2 * np.pi * 5.3 * tt)
    f = 2 ** lf
    out = np.zeros((N, 2))
    tilt = 1.0 if plain else 1.0 + 2.5 * (1 - bright)
    for c, det in ((0, 1.0), (1, 1.0 + chorus)):
        ph = 2 * np.pi * np.cumsum(f * det) / SR
        x = np.zeros(N)
        for k in range(1, 25 if plain else 13):
            if square and k % 2 == 0:
                continue
            x += np.sin(k * ph) / k ** tilt * (f * k < 15000)
        out[:, c] = x
    mixed = np.stack([out[:, 0] + 0.5 * out[:, 1], out[:, 1] + 0.5 * out[:, 0]], 1)
    fr = np.fft.rfftfreq(N, 1 / SR)
    if plain:
        cut = 900 + 3200 * bright
        shape = 1 / np.sqrt(1 + (fr / cut) ** 4) * (1 + 0.4 * np.exp(-((fr - cut) / (cut * 0.25)) ** 2))
    else:
        shape = (0.55 + 0.9 * np.exp(-((fr - 750) / 260) ** 2) + 0.55 * np.exp(-((fr - 1900) / 500) ** 2))
        shape /= np.sqrt(1 + (fr / 4500) ** 4)
    shape *= 1 / np.sqrt(1 + (120 / np.maximum(fr, 1)) ** 4)
    for c in range(2):
        mixed[:, c] = np.fft.irfft(np.fft.rfft(mixed[:, c] * env) * shape, N)
    return mixed * amp


# ------------------------------------------------------------ the tunes
# A note is (bar, 16th step, length in 16ths, name or midi).

def ph(bar, notes):
    return [(bar, s, ln, m_(n) if isinstance(n, str) else n) for s, ln, n in notes]


CALL_E = [(0, 3, 'G4'), (3, 3, 'B4'), (6, 2, 'A4'), (8, 6, 'G4')]
CALL_C = [(0, 3, 'G4'), (3, 3, 'C5'), (6, 2, 'Bb4'), (8, 6, 'G4')]
ANS1_D = [(0, 2, 'A4'), (2, 2, 'C5'), (4, 2, 'D5'), (6, 2, 'C5'), (8, 4, 'A4'), (12, 2, 'G4'), (14, 2, 'F4')]
ANS1_A = [(0, 4, 'A4'), (4, 2, 'G4'), (6, 2, 'A4'), (8, 7, 'C5')]
ANS2_D = [(0, 2, 'A4'), (2, 2, 'G4'), (4, 2, 'F4'), (6, 2, 'D4'), (8, 4, 'F4'), (12, 4, 'G4')]
ANS2_A = [(0, 6, 'A4'), (6, 2, 'G4'), (8, 7, 'E4')]


def hook_phrase(bar, second):
    return (ph(bar, CALL_E) + ph(bar + 1, CALL_C)
            + ph(bar + 2, ANS2_D if second else ANS1_D) + ph(bar + 3, ANS2_A if second else ANS1_A))


def hook_8(bar):
    return hook_phrase(bar, False) + hook_phrase(bar + 4, True)


def lift_8(bar):
    """The hook's shape in long notes, a step higher on each chord."""
    out = []
    for i, (a, b, c, d) in enumerate([('G4', 'C5', 'Bb4', 'G4'), ('A4', 'D5', 'C5', 'A4'),
                                      ('B4', 'E5', 'D5', 'B4')]):
        b0 = bar + 2 * i
        out += ph(b0, [(0, 6, a), (6, 6, b), (12, 4, c)]) + ph(b0 + 1, [(0, 15, d)])
    out += ph(bar + 6, [(0, 6, 'D5'), (6, 6, 'F#5'), (12, 4, 'E5')]) + ph(bar + 7, [(0, 8, 'B4'), (8, 4, 'A4')])
    return out


# round two's theme, its first bar kept, cut to 4-bar phrases on Em C D Am
THEME_P1 = [[(0, 4, 'E4'), (4, 2, 'G4'), (6, 2, 'F#4'), (8, 4, 'E4'), (12, 4, 'D4')],
            [(0, 6, 'E4'), (6, 2, 'D4'), (8, 4, 'C4'), (12, 4, 'D4')],
            [(0, 6, 'F#4'), (6, 2, 'E4'), (8, 8, 'D4')],
            [(0, 4, 'C4'), (4, 4, 'D4'), (8, 7, 'B3')]]
THEME_P2 = [[(0, 4, 'E4'), (4, 2, 'G4'), (6, 2, 'A4'), (8, 8, 'B4')],
            [(0, 4, 'A4'), (4, 8, 'G4'), (12, 4, 'E4')],
            [(0, 2, 'G4'), (2, 6, 'F#4'), (8, 4, 'A4'), (12, 4, 'F#4')],
            [(0, 10, 'E4'), (10, 2, 'D4'), (12, 3, 'E4')]]


def theme_8(bar):
    out = []
    for i, bnotes in enumerate(THEME_P1 + THEME_P2):
        out += ph(bar + i, bnotes)
    return out


CHANT_E = [(0, 2, 'B4'), (2, 2, 'B4'), (4, 4, 'D5'), (10, 2, 'B4'), (12, 3, 'A4')]
CHANT_C = [(0, 3, 'C5'), (3, 3, 'Bb4'), (6, 9, 'G4')]


def chant_4(bar):
    return ph(bar, CHANT_E) + ph(bar + 1, CHANT_C)


# a chord is (root offset from E, scale)
EM, CM, DM, AM, BM = (0, MINOR), (-4, MINOR), (-2, MINOR), (5, MINOR), (7, MINOR)
C_MAJ, D_MAJ = (-4, MAJOR), (-2, MAJOR)
TODAY_PROG = [EM, CM, DM, AM] * 6


def harmonize(notes, prog, below=True):
    """A line a third under (or over) the tune, kept on each bar's chord scale."""
    out = []
    for bar, s, ln, m in notes:
        ch, sc = prog[bar % 24]
        pcs = {(ROOT + ch + x) % 12 for x in sc}
        cands = [m + d for d in (range(-3, -6, -1) if below else range(3, 6)) if (m + d) % 12 in pcs]
        if cands:
            out.append((bar, s, ln, cands[0]))
    return out


def spec(name):
    """Each variant: its chords, tunes per layer, and its part choices."""
    if name == 'hook':
        tune = hook_8(0) + hook_8(8) + hook_phrase(20, True)
        return dict(prog=TODAY_PROG, tune=tune, calm_tune=hook_8(0), harm=[], accent=True,
                    bass='today', half=set(), chant=[])
    if name == 'lift':
        prog = [EM, CM, DM, AM] * 4 + [CM, CM, DM, DM, EM, EM, BM, BM]
        tune = hook_8(0) + hook_8(8) + lift_8(16)
        harm = harmonize(hook_8(8), prog)
        return dict(prog=prog, tune=tune, calm_tune=hook_8(0) + lift_8(16), harm=harm, accent=True,
                    bass='today', half={16, 17, 18, 19}, chant=[])
    if name == 'theme':
        prog = [EM, C_MAJ, D_MAJ, AM] * 6
        tune = theme_8(0) + theme_8(8) + [n for n in theme_8(16) if n[0] >= 20]
        return dict(prog=prog, tune=tune, calm_tune=theme_8(0), harm=[], accent=True,
                    bass='groove', half=set(), chant=[], soft_lead=True)
    if name == 'riff':
        chant = []
        for b in range(0, 24, 4):
            chant += chant_4(b)
        return dict(prog=TODAY_PROG, tune=[], calm_tune=[], harm=[], accent=False,
                    bass='riff', half=set(), chant=chant)
    raise SystemExit(f'no variant {name}')


RIFF = [(0, 2, 0), (3, 1, 0), (4, 2, 12), (6, 1, 0), (7, 1, 10), (8, 2, 7), (11, 1, 0), (12, 2, 12), (14, 1, 10), (15, 1, 7)]
RIFF_CALM = [(0, 3, 0), (6, 2, 0), (8, 3, 7), (12, 2, 12)]
GROOVE = [(0, 3, 0), (3, 2, 0), (6, 2, 12), (8, 2, 0), (10, 2, 7), (12, 2, 0), (14, 2, 12)]


def to_time(notes, vel=1.0):
    return [((b * 16 + s) * S16, ln * S16, m, vel) for b, s, ln, m in notes]


def tune_steps(sp):
    """The 16th steps (bar*16+step) where the tune is sounding."""
    on = set()
    for b, st, ln, _ in sp['tune'] + sp.get('harm', []) + sp.get('chant', []):
        for k in range(ln):
            on.add(b * 16 + st + k)
    return on


def layer(kind, sp):
    music.rng = np.random.default_rng(11)
    lv = LAYERS.index(kind)
    buf = np.zeros((N, 2))
    bright = [0.15, 0.45, 0.8, 0.9][lv]
    prog = sp['prog']
    riff_mode = sp['bass'] == 'riff'
    tk = TAKE[0]
    fm = FIGHT_MIX
    GAIN[0] = 10 ** (fm['drums_db'] / 20) if lv >= 2 else 1.0
    sung = tune_steps(sp) if lv >= 2 and fm['plucks'] != 'same' and tk != 'c' and not LEAD_STEM else set()
    bbuf = np.zeros((N, 2))  # the bass, for its small-speaker copy (bass_upper)
    for bar in range(24):
        b0 = bar * 4 * BEAT
        ch, sc = prog[bar]
        half = bar in sp['half']
        sec_bar = bar % 8          # the bar within its 8-bar section
        breath = tk == 'c' and sec_bar < 4
        # plucks
        CUR[0] = 'plucks'
        for st in range(16):
            if lv == 0 and st % 2:
                continue
            under = (bar * 16 + st) in sung
            if under and st % 2:
                continue  # 8ths while the tune sings
            if tk == 'b' and lv >= 2 and st not in (0, 3, 6, 8, 11, 14):
                continue  # take b: the plucks in a 3+3+2 groove, not running 16ths
            up = 12 if (lv >= 2 and bar % 2 and not half and not under) else 0
            if under and fm['plucks'] == 'down':
                up = -12
            pat = PATTERN_B if tk == 'b' else PATTERN
            m = ROOT + 24 + ch + sc[pat[st % 8] % len(sc)] + up
            amp = [0.07, 0.08, 0.085, 0.085][lv]
            if sp['accent']:
                amp *= 1.35 if st in (0, 6, 12) else 0.85
            if riff_mode and lv >= 2:
                amp *= 0.7
            rel = 0.16 if (tk == 'b' and lv >= 2) else [0.16, 0.11, 0.08, 0.08][lv]
            add(buf, tone(midi(m), 0.5, amp * (1.25 if (tk == 'b' and lv >= 2) else 1.0), partials=9, bright=bright, a=0.002, r=rel),
                b0 + st * S16, 0.6 * np.sin((bar * 16 + st) * 0.37))
        # bass
        CUR[0] = 'bass'
        bass = sp['bass']
        if bass == 'riff':
            pat = RIFF_CALM if lv == 0 else RIFF
            for st, ln, iv in pat:
                a_ = [0.07, 0.075, 0.08, 0.085][lv]
                add(bbuf, tone(midi(ROOT + ch + iv), ln * S16 + 0.05, a_, partials=10, bright=[0.25, 0.45, 0.6, 0.75][lv],
                              a=0.003, r=ln * S16 * 0.6, sq=True), b0 + st * S16)
                if lv >= 2:  # the plucks double the riff two octaves up
                    add(bbuf, tone(midi(ROOT + 24 + ch + iv), 0.3, 0.06, partials=9, bright=bright, a=0.002, r=0.08),
                        b0 + st * S16, 0.25)
        elif bass == 'groove' and lv >= 1:
            for st, ln, iv in GROOVE:
                add(bbuf, tone(midi(ROOT + ch + iv), ln * S16 + 0.05, 0.075 if lv == 1 else 0.08, partials=10,
                              bright=[0, 0.4, 0.55, 0.75][lv], a=0.003, r=ln * S16 * 0.55, sq=True), b0 + st * S16)
        elif lv == 0:
            add(bbuf, tone(midi(ROOT + ch), 4 * BEAT, 0.07, partials=6, bright=0.25, a=0.08, r=1.6, sq=True), b0)
        elif lv == 1:
            for e in range(8):
                add(bbuf, tone(midi(ROOT + ch), 0.3, 0.075, partials=8, bright=0.4, a=0.004, r=0.12, sq=True), b0 + e * 2 * S16)
        else:
            for st in range(16):
                if half and st % 2:
                    continue
                if tk == 'c' and sec_bar == 7 and st >= 8:
                    continue  # the bass drops out for the last half bar before the next section
                octv = (st % 2 == 1) if tk == 'b' else (st % 4 == 2)
                m = ROOT + ch + (12 if octv else 0)
                add(bbuf, tone(midi(m), 0.2, 0.075 if lv == 2 else 0.085, partials=10, bright=0.55 if lv == 2 else 0.75,
                              a=0.002, r=0.07, sq=True), b0 + st * S16)
        # build: heartbeat on 1 and 3, a riser into every fourth bar
        CUR[0] = 'drums'
        if lv == 1:
            for b in (0, 2):
                add(buf, punch(0.2, 75, 48, 0.16), b0 + b * BEAT)
                add(buf, punch(0.11, 75, 48, 0.13), b0 + b * BEAT + 0.22)
            if bar % 4 == 3:
                add(buf, swell(4 * BEAT, 0.07), b0, 0.0)
        # drums
        CUR[0] = 'drums'
        if lv >= 2:
            last = sec_bar == 7
            for b in range(4):
                if half and b % 2:
                    continue
                if (breath and b % 2) or (tk == 'b' and last and b >= 2):
                    pass  # half-time kick in a breather; no kick under take b's fill
                else:
                    add(buf, punch(0.3 if lv == 2 else 0.33), b0 + b * BEAT)
                if (b % 2 and not half) or (half and b == 2):
                    add(buf, noise_hit(0.25, 400, 8000, 0.36, r=0.09), b0 + b * BEAT, 0.05)
                    add(buf, tone(midi(52), 0.2, 0.08, partials=3, bright=0.3, a=0.001, r=0.05), b0 + b * BEAT)
            if tk == 'b' and not half:
                add(buf, punch(0.2, r=0.14), b0 + 14 * S16)  # a pickup kick into the next beat 1
                for st in (7, 15):
                    add(buf, noise_hit(0.12, 500, 7000, 0.08, r=0.05), b0 + st * S16, 0.05)  # ghost snares
                if last:
                    for r_ in range(8):
                        add(buf, noise_hit(0.12, 300, 6000, 0.07 + 0.03 * r_, r=0.04), b0 + 2 * BEAT + r_ * S16, 0.1)
            for st in range(16):
                if half and st % 2:
                    continue
                if breath and st % 2:
                    continue  # 8th hats in a breather
                if tk == 'b':
                    if st % 4 == 2:  # take b: open hats on the off-beats only
                        add(buf, noise_hit(0.2, 6000, 15000, 0.1, r=0.08), b0 + st * S16, 0.4)
                    continue
                hat_r = 0.06 if (lv == 3 and st % 4 == 2) else 0.015
                add(buf, noise_hit(0.12, 7000, 15000, 0.09 if st % 2 else 0.065, r=hat_r), b0 + st * S16, 0.4)
            if bar % 4 == 0:
                add(buf, noise_hit(1.6, 3000, 15000, 0.12, r=0.6), b0, -0.3)
        if lv == 3:
            CUR[0] = 'drums'
            for b in range(4):
                if half and b % 2 == 0:
                    continue
                add(buf, taiko(0.22), b0 + b * BEAT + BEAT / 2, -0.4 if b % 2 else 0.4)
            for h in range(2):
                CUR[0] = 'extra'
                m = ROOT + 24 + ch + COUNTER[(bar * 2 + h) % len(COUNTER)]
                if sc is MAJOR:
                    m = ROOT + 24 + ch + [7, 9, 12, 9, 7, 4, 2, 4][(bar * 2 + h) % 8]
                if fm['counter_down']:
                    m -= 12
                add(buf, tone(midi(m), 2 * BEAT, 0.05, partials=14, bright=0.85, a=0.01, r=0.9, detune=0.006), b0 + h * 2 * BEAT, -0.5)
            if bar % 4 == 3:
                CUR[0] = 'drums'
                for r_ in range(8):
                    add(buf, noise_hit(0.12, 300, 6000, 0.08 + 0.03 * r_, r=0.04), b0 + 3 * BEAT + r_ * S16 / 2, 0.1)
                add(buf, kick(0.28, 60, 32, 1.0, dur=2.5), b0 + 4 * BEAT - 0.01)
    buf += bbuf
    if SMALL and want('bass'):
        CUR[0] = 'bass'
        buf += bass_upper(bbuf)
    # a snare roll out of the half-time climb, back into the hook
    CUR[0] = 'drums'
    if sp['half'] and lv >= 2:
        b0 = 23 * 4 * BEAT
        for r_ in range(16):
            add(buf, noise_hit(0.12, 400, 8000, 0.05 + 0.02 * r_, r=0.04), b0 + 2 * BEAT + r_ * S16 / 2, 0.05)
    # the tune
    CUR[0] = 'tune'
    if LEAD_STEM and not LEAD_PASS[0]:
        pass  # the bed: the tune is its own track
    elif lv == 0 and tk != 'c':
        for t0, d, m, v in to_time(sp['tune'] if LEAD_PASS[0] else sp['calm_tune']):
            add(buf, tone(midi(m), d + 0.5, 0.055, partials=6, bright=0.2, a=0.05, r=d * 0.8, vib=0.004), t0, 0.1)
        for t0, d, m, v in to_time(sp['chant']):
            if (t0 / (16 * S16)) % 8 < 2:
                add(buf, tone(midi(m), d + 0.5, 0.05, partials=6, bright=0.2, a=0.05, r=d * 0.8, vib=0.004), t0, 0.1)
    else:
        soft = sp.get('soft_lead')
        amp = [0, 0.065, 0.078, 0.085][lv] * 10 ** ((fm['lead_db'] if lv >= 2 else fm['build_lead_db'] if lv == 1 else 0) / 20)
        br = [0, 0.35, 0.55, 0.6][lv] - (0.1 if soft else 0)
        tune = sp['tune'] if lv >= 2 or LEAD_PASS[0] else [n for n in sp['tune'] if n[0] < 8 or n[0] >= 16]
        lead = lead_track(to_time(tune), amp, br)
        if lv >= 2 and tune:
            lead += lead_track(to_time(tune), amp * 0.28, br, octave=12, chorus=0.003)
        if sp['harm'] and lv >= 2:
            lead += lead_track(to_time(sp['harm']), amp * 0.55, br - 0.1, glide=0.03)
        if sp['chant'] and lv >= 1:
            ch_amp = [0, 0.06, 0.078, 0.085][lv]
            chant = sp['chant'] if lv >= 2 else [n for n in sp['chant'] if n[0] % 8 < 2]
            lead += lead_track(to_time(chant), ch_amp, br)
        if want('tune') and tk != 'c':
            buf += lead
    # bubbles in calm and build
    CUR[0] = 'extra'
    if lv <= 1:
        rng = np.random.default_rng(3)
        t = 1.0
        while t < DUR:
            add(buf, tone(midi(rng.integers(60, 80)), 0.2, 0.05, partials=2, bright=1.0, a=0.003, r=0.05), t, rng.uniform(-1, 1))
            t += rng.uniform(1.0, 4.0)
    out = circ_reverb(buf, wet=[0.35, 0.3, 0.22, 0.2][lv])
    return band(out, 35) if SMALL else out


def render(name, out):
    sp = spec(name)
    os.makedirs(out, exist_ok=True)
    layers = {k: layer(k, sp) for k in LAYERS}
    takes = [t for t in os.environ.get('TAKES', '').split(',') if t]
    alt = {}
    for t in takes:
        TAKE[0] = t
        alt[t] = {k: layer(k, sp) for k in LAYERS}
    TAKE[0] = 'a'
    lead = {}
    if LEAD_STEM:
        LEAD_PASS[0] = True
        keep = set(PARTS_ONLY)
        PARTS_ONLY.clear()
        PARTS_ONLY.add('tune')
        lead = {k: layer(k, sp) for k in LAYERS}
        PARTS_ONLY.clear()
        PARTS_ONLY.update(keep)
        LEAD_PASS[0] = False
    g = 10 ** ((-20 - lufs(layers['calm'].astype(np.float32))) / 20)
    # one gain for every take, from the main calm layer (the game scales a
    # folder by its main calm layer); the cap counts each take with the
    # lead over it, as the game may play it
    over = [{k: b + lead.get(k, 0) for k, b in lay.items()} for lay in [layers, *alt.values()]]
    pk = max(np.abs(b).max() for lay in over for b in lay.values()) * g
    if pk > 0.95:
        g *= 0.95 / pk
    trim = {'calm': 1.0, 'build': 1.0, 'fight': 0.89, 'peak': 0.8}
    if LEAD_STEM:
        # The game scales a folder by its calm layer, which lost its soft
        # tune to the stem (-1.1 LU): the louder layers up as much, so the
        # bed's drums and bass stand to calm as they did with the tune in.
        trim = {k: v * (1.0 if k == 'calm' else 10 ** (1.1 / 20)) for k, v in trim.items()}
    for t, lay in [('', layers), *[('-' + t, lay) for t, lay in alt.items()], *([('-lead', lead)] if lead else [])]:
        for k, b in lay.items():
            b = b * trim[k] * g
            writewav(f'{out}/{k}{t}.wav', b.astype(np.float32))
            print(name, k + t, 'LUFS %.1f' % lufs(b.astype(np.float32)), 'peak %.2f' % np.abs(b).max(), flush=True)


if __name__ == '__main__':
    out = sys.argv[1]
    names = sys.argv[2:] or ['hook', 'lift', 'theme', 'riff']
    for nm in names:
        render(nm, os.path.join(out, nm))
