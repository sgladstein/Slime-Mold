"""Plasmodia's music loops, round two (2026-11-28): direction C (wet
bio-synth, E minor, 96 bpm) with D's theme, as four layers on one 60 s bar
grid (24 bars): calm, build, fight, peak. The owner on round one: "fight
and building sound too similar. Fight music should also scale to the
intensity of the fight." So each layer adds something the one under it
lacks, not just a brighter filter:

- calm:  8th-note plucks, dark; a held bass note a bar; the theme, quiet.
- build: 16th plucks, half open; a pulsing 8th bass; a low heartbeat on 1
         and 3; a noise swell rising into every fourth bar. No drums.
- fight: drums: kick on every beat, snare on 2 and 4, 16th hats; plucks
         wide open and up an octave every other bar; driving 16th bass;
         the theme an octave up.
- peak:  fight, plus taiko on the off-beats, a gritty saw counter-line,
         open hats, snare rolls into each phrase and a sub drop.

Every note's tail wraps round the loop's end, and so does the reverb, so
each layer loops without a seam.
"""
import sys, numpy as np, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import music
from music import tone, noise_hit, kick, taiko, midi
from lib import writewav, SR, lufs

DUR = 60.0
N = int(DUR * SR)
BEAT = 60 / 96
S16 = BEAT / 4
ROOT = 40                      # E2
SCALE = [0, 3, 5, 7, 10, 12, 15]
PATTERN = [0, 2, 4, 6, 4, 2, 5, 3]
# a bar's chord root offset, a 4-bar cycle: i, VI, VII, iv (Em C D Am)
PROG = [0, -4, -2, 5]
THEME = [(12, 2), (15, 1), (14, 1), (12, 2), (10, 2), (7, 3), (8, 1), (10, 2), (12, 2), (7, 4),
         (12, 2), (15, 1), (17, 1), (19, 2), (17, 2), (15, 3), (14, 1), (12, 4), (10, 2), (12, 2)]
COUNTER = [7, 10, 12, 10, 7, 5, 3, 5]  # saw counter-line, a note a half bar


# Render one part alone (PARTS=tune,plucks,bass,drums,extra), for the
# listening mixer (2026-12-02); the parts of a layer sum to the layer.
PARTS_ONLY = set(filter(None, os.environ.get('PARTS', '').split(',')))
CUR = ['all']
GAIN = [1.0]  # the drums' gain in the layer being rendered (FIGHT_MIX)

# The fight mix from catchy.py (the 12-02 adversarial review: the tune is
# buried in fight and big fight), off here so the shipped loops stay as
# they are until a version is picked; `today-remix` in the listening mixer
# turns it on. Same knobs as catchy.FIGHT_MIX.
FIGHT_MIX = dict(on=False, drums_db=-5.0, lead_db=3.0, build_lead_db=3.0, counter_down=True)


def tune_steps():
    """The 16th steps where the theme is sounding (both statements)."""
    on = set()
    for start in (0.0, 30.0):
        t = start + 2 * BEAT
        for _, b in THEME:
            for k in range(int(round(t / S16)), int(round((t + b * BEAT) / S16))):
                on.add(k)
            t += b * BEAT
    return on


def want(part):
    return not PARTS_ONLY or part in PARTS_ONLY


def add(buf, x, at, pan=0.0):
    """Add x at `at` s, its tail wrapping round to the loop's start."""
    if not want(CUR[0]):
        return
    if CUR[0] == 'drums' and GAIN[0] != 1.0:
        x = x * GAIN[0]
    i = int(round(at * SR)) % N
    th = (np.clip(pan, -1, 1) + 1) * np.pi / 4
    g = (np.cos(th) * 1.414, np.sin(th) * 1.414)
    while len(x):
        n = min(len(x), N - i)
        buf[i:i + n, 0] += x[:n] * g[0]
        buf[i:i + n, 1] += x[:n] * g[1]
        x = x[n:]
        i = 0


def circ_reverb(buf, secs=2.5, wet=0.3, hp=200, seed=5):
    n = int(secs * SR); t = np.arange(n) / SR
    rng = np.random.default_rng(seed); out = buf.copy()
    for c in range(2):
        ir = np.zeros(N); ir[:n] = rng.standard_normal(n) * np.exp(-t / (secs / 6.9))
        IR = np.fft.rfft(ir); f = np.fft.rfftfreq(N, 1 / SR)
        IR[f < hp] *= 0.2; IR[f > 7000] *= 0.4
        y = np.fft.irfft(np.fft.rfft(buf[:, c]) * IR, N) / np.sqrt(np.sum(ir ** 2))
        out[:, c] = buf[:, c] + wet * y
    return out


def swell(dur, amp):
    """Filtered noise rising over `dur` s and cut off: the build's riser."""
    n = int(dur * SR)
    x = noise_hit(dur, 400, 5000, 1.0, a=dur * 0.95, r=dur)
    return x * np.linspace(0, 1, n) ** 2 * amp


def layer(kind):
    music.rng = np.random.default_rng(11)
    lv = ['calm', 'build', 'fight', 'peak'].index(kind)
    buf = np.zeros((N, 2))
    bright = [0.15, 0.45, 0.8, 0.9][lv]
    fm = FIGHT_MIX if FIGHT_MIX['on'] else None
    GAIN[0] = 10 ** (fm['drums_db'] / 20) if fm and lv >= 2 else 1.0
    sung = tune_steps() if fm and lv >= 2 else set()
    for bar in range(24):
        b0 = bar * 4 * BEAT
        ch = PROG[bar % 4]
        # plucks: 8ths in calm, 16ths above
        CUR[0] = 'plucks'
        for st in range(16):
            if lv == 0 and st % 2:
                continue
            under = (bar * 16 + st) in sung
            if under and st % 2:
                continue  # FIGHT_MIX: 8ths while the tune sings
            up = 12 if (lv >= 2 and bar % 2 and not under) else 0
            m = ROOT + 24 + ch + SCALE[PATTERN[st % 8] % len(SCALE)] + up
            amp = [0.07, 0.08, 0.085, 0.085][lv]
            add(buf, tone(midi(m), 0.5, amp, partials=9, bright=bright, a=0.002, r=[0.16, 0.11, 0.08, 0.08][lv]), b0 + st * S16, 0.6 * np.sin((bar * 16 + st) * 0.37))
        # bass
        CUR[0] = 'bass'
        if lv == 0:
            add(buf, tone(midi(ROOT + ch), 4 * BEAT, 0.07, partials=6, bright=0.25, a=0.08, r=1.6, sq=True), b0)
        elif lv == 1:
            for e in range(8):
                add(buf, tone(midi(ROOT + ch), 0.3, 0.075, partials=8, bright=0.4, a=0.004, r=0.12, sq=True), b0 + e * 2 * S16)
        else:
            for st in range(16):
                m = ROOT + ch + (12 if st % 4 == 2 else 0)
                add(buf, tone(midi(m), 0.2, 0.075 if lv == 2 else 0.085, partials=10, bright=0.55 if lv == 2 else 0.75, a=0.002, r=0.07, sq=True), b0 + st * S16)
        # build: heartbeat on 1 and 3, a riser into every fourth bar
        CUR[0] = 'drums'
        if lv == 1:
            for b in (0, 2):
                add(buf, kick(0.2, 75, 48, 0.16), b0 + b * BEAT)
                add(buf, kick(0.11, 75, 48, 0.13), b0 + b * BEAT + 0.22)
            if bar % 4 == 3:
                add(buf, swell(4 * BEAT, 0.07), b0, 0.0)
        # drums
        CUR[0] = 'drums'
        if lv >= 2:
            for b in range(4):
                add(buf, kick(0.3 if lv == 2 else 0.33, 120, 55, 0.18), b0 + b * BEAT)
                if b % 2:
                    add(buf, noise_hit(0.25, 400, 8000, 0.36, r=0.09), b0 + b * BEAT, 0.05)
                    add(buf, tone(midi(52), 0.2, 0.08, partials=3, bright=0.3, a=0.001, r=0.05), b0 + b * BEAT)
            for st in range(16):
                hat_r = 0.06 if (lv == 3 and st % 4 == 2) else 0.015
                add(buf, noise_hit(0.12, 7000, 15000, 0.09 if st % 2 else 0.065, r=hat_r), b0 + st * S16, 0.4)
            if bar % 4 == 0:
                add(buf, noise_hit(1.6, 3000, 15000, 0.12, r=0.6), b0, -0.3)
        if lv == 3:
            CUR[0] = 'drums'
            for b in range(4):
                add(buf, taiko(0.22), b0 + b * BEAT + BEAT / 2, -0.4 if b % 2 else 0.4)
            for h in range(2):
                CUR[0] = 'extra'
                m = ROOT + 24 + ch + COUNTER[(bar * 2 + h) % len(COUNTER)] - (12 if fm and fm['counter_down'] else 0)
                add(buf, tone(midi(m), 2 * BEAT, 0.05, partials=14, bright=0.85, a=0.01, r=0.9, detune=0.006), b0 + h * 2 * BEAT, -0.5)
            if bar % 4 == 3:
                CUR[0] = 'drums'
                for r_ in range(8):
                    add(buf, noise_hit(0.12, 300, 6000, 0.08 + 0.03 * r_, r=0.04), b0 + 3 * BEAT + r_ * S16 / 2, 0.1)
                add(buf, kick(0.28, 60, 32, 1.0, dur=2.5), b0 + 4 * BEAT - 0.01)
    # the theme, twice in the loop; louder and an octave up in a fight
    CUR[0] = 'tune'
    t_amp = [0.06, 0.075, 0.085, 0.095][lv]
    if fm:
        t_amp *= 10 ** ((fm['lead_db'] if lv >= 2 else fm['build_lead_db'] if lv == 1 else 0) / 20)
    oct_ = 12 if lv >= 2 else 0
    for start in (0.0, 30.0):
        t = start + 2 * BEAT
        for m, b in THEME:
            add(buf, tone(midi(52 + m + oct_), b * BEAT + 0.5, t_amp, partials=6, bright=0.25 + 0.15 * lv, a=0.05, r=b * BEAT * 0.8, vib=0.004), t, 0.1)
            t += b * BEAT
    # bubbles in calm and build: the slime's wet pops
    CUR[0] = 'extra'
    if lv <= 1:
        rng = np.random.default_rng(3)
        t = 1.0
        while t < DUR:
            add(buf, tone(midi(rng.integers(60, 80)), 0.2, 0.05, partials=2, bright=1.0, a=0.003, r=0.05), t, rng.uniform(-1, 1))
            t += rng.uniform(1.0, 4.0)
    return circ_reverb(buf, wet=[0.35, 0.3, 0.22, 0.2][lv])


if __name__ == '__main__':
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    layers = {k: layer(k) for k in ['calm', 'build', 'fight', 'peak']}
    g = 10 ** ((-20 - lufs(layers['calm'].astype(np.float32))) / 20)
    pk = max(np.abs(b).max() for b in layers.values()) * g  # before the trims
    if pk > 0.95:
        g *= 0.95 / pk
    TRIM = {'calm': 1.0, 'build': 1.0, 'fight': 0.89, 'peak': 0.8}
    for name, b in layers.items():
        b = b * TRIM[name]
        writewav(f'{out}/{name}.wav', (b * g).astype(np.float32))
        print(name, 'LUFS %.1f' % lufs((b * g).astype(np.float32)), 'peak %.2f' % (np.abs(b).max() * g))
