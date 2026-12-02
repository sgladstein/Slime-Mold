"""Music direction prototypes for Plasmodia (2026-11-28). Numpy only.

Each style renders 60 s: calm (0-20 s), a fight building (20-40 s), easing
off (40-60 s), driven by one tension curve, the same input the game's score
already has. Rendered offline to judge a direction by ear before any of it
is written into the game's synth.
"""
import sys, numpy as np
sys.path.insert(0, __import__('os').path.dirname(__file__))
from lib import writewav, SR

DUR = 60.0
N = int(DUR * SR)
T = np.arange(N) / SR


def tension_at(t):
    t = np.asarray(t, dtype=float)
    up = np.clip((t - 18) / 16, 0, 1)
    down = np.clip((t - 42) / 14, 0, 1)
    return 0.08 + 0.92 * (up * (1 - down)) ** 1.2


TEN = tension_at(T)
rng = np.random.default_rng(11)


def midi(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def env_ar(n, a, r, sustain=None):
    """Attack a s, then exponential decay with time constant r s."""
    t = np.arange(n) / SR
    e = np.minimum(t / max(a, 1e-4), 1.0) * np.exp(-np.maximum(t - a, 0) / r)
    return e


def tail(x, secs=0.015):
    """A raised-cosine fade over a note's last `secs`: tone() and kick()
    render a fixed length, and a note cut while still sounding clicks (the
    12-02 review measured cuts at 12-30% of peak, a burst above 2 kHz at
    every calm bar line)."""
    n = min(len(x) // 4, int(secs * SR))
    if n > 1:
        x[-n:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, n))
    return x


def tone(f, dur, amp=1.0, partials=8, bright=0.5, a=0.01, r=0.4, detune=0.0, vib=0.0, sq=False):
    """Additive saw/square-ish tone. bright 0..1 sets the partial roll-off."""
    n = int(dur * SR)
    t = np.arange(n) / SR
    out = np.zeros(n)
    tilt = 1.0 + 3.0 * (1 - bright)
    for k in range(1, partials + 1):
        if sq and k % 2 == 0:
            continue
        fk = f * k
        if fk > 16000:
            break
        ph = 2 * np.pi * fk * t + (vib * np.sin(2 * np.pi * 5.0 * t) * k if vib else 0)
        w = (1.0 / k ** tilt)
        out += w * np.sin(ph + rng.uniform(0, 6.28))
        if detune:
            out += w * np.sin(2 * np.pi * fk * (1 + detune) * t + rng.uniform(0, 6.28))
    out *= env_ar(n, a, r) * amp
    return tail(out)


def noise_hit(dur, lo, hi, amp=1.0, a=0.001, r=0.08):
    n = int(dur * SR)
    x = rng.standard_normal(n)
    X = np.fft.rfft(x)
    f = np.fft.rfftfreq(n, 1 / SR)
    X[(f < lo) | (f > hi)] = 0
    x = np.fft.irfft(X, n)
    x /= np.abs(x).max() + 1e-9
    return tail(x * env_ar(n, a, r) * amp)


def kick(amp=1.0, f0=110, f1=42, r=0.25, dur=0.6):
    n = int(dur * SR)
    t = np.arange(n) / SR
    f = f1 + (f0 - f1) * np.exp(-t / 0.03)
    ph = 2 * np.pi * np.cumsum(f) / SR
    return tail(np.sin(ph) * np.exp(-t / r) * amp)


def taiko(amp=1.0):
    k = kick(amp, 140, 60, 0.35)
    k[: int(0.3 * SR)] += noise_hit(0.3, 80, 900, 0.35 * amp, r=0.06)
    return k


def add(buf, x, at, pan=0.0):
    i = int(at * SR)
    if i >= N:
        return
    x = x[: N - i]
    th = (np.clip(pan, -1, 1) + 1) * np.pi / 4
    buf[i:i + len(x), 0] += x * np.cos(th) * 1.414
    buf[i:i + len(x), 1] += x * np.sin(th) * 1.414


def reverb(buf, secs=2.5, wet=0.3, hp=200):
    n = int(secs * SR)
    t = np.arange(n) / SR
    out = buf.copy()
    for c in range(2):
        ir = rng.standard_normal(n) * np.exp(-t / (secs / 6.9))
        IR = np.fft.rfft(ir, N + n)
        f = np.fft.rfftfreq(N + n, 1 / SR)
        IR[f < hp] *= 0.2
        IR[f > 7000] *= 0.4
        y = np.fft.irfft(np.fft.rfft(buf[:, c], N + n) * IR, N + n)[:N]
        y /= np.sqrt(np.sum(ir ** 2))
        out[:, c] = buf[:, c] + wet * y
    return out


def lowpass_sweep(x, cut):
    """Crude time-varying one-pole low-pass in blocks via FFT masks."""
    out = np.zeros_like(x)
    B = 4096
    win = np.hanning(2 * B)
    for s in range(0, len(x) - B, B):
        seg = x[s:s + 2 * B]
        if len(seg) < 2 * B:
            seg = np.pad(seg, (0, 2 * B - len(seg)))
        Xs = np.fft.rfft(seg * win)
        f = np.fft.rfftfreq(2 * B, 1 / SR)
        c = cut[min(s + B, len(cut) - 1)]
        Xs *= 1 / np.sqrt(1 + (f / c) ** 4)
        y = np.fft.irfft(Xs, 2 * B)
        e = min(s + 2 * B, len(x))
        out[s:e] += y[: e - s]
    return out


def drone(f, amp, bright_curve, beat=0.3):
    """A long evolving drone: detuned saws, filter opened by tension."""
    x = np.zeros(N)
    for k in range(1, 14):
        for d in (-beat, beat):
            x += np.sin(2 * np.pi * (f * k + d * k) * T + rng.uniform(0, 6.28)) / k
    return lowpass_sweep(x * amp, bright_curve)


def finish(buf, name, level=-18.0):
    buf = reverb(buf)
    from lib import lufs
    L = lufs(buf.astype(np.float32))
    buf *= 10 ** ((level - L) / 20)
    pk = np.abs(buf).max()
    if pk > 0.97:
        buf *= 0.97 / pk
    writewav(name, buf.astype(np.float32))
    return buf


# ---------------------------------------------------------------- styles

def alien_horror():
    """Low detuned drones, a slow two-note sway, glassy dissonant shimmers;
    the fight brings a heartbeat thud and metal scrapes."""
    buf = np.zeros((N, 2))
    root = 33  # A1
    cut = 180 + 2200 * TEN ** 1.5
    d = drone(midi(root), 0.25, cut, beat=0.4)
    d2 = drone(midi(root + 1), 0.12, cut * 0.8, beat=0.7)  # a minor second rubs
    buf[:, 0] += d + 0.6 * d2
    buf[:, 1] += 0.8 * d + d2
    # shimmers: high clusters every few seconds
    t = 1.0
    while t < DUR - 3:
        ten = tension_at(t)
        for m in rng.choice([84, 85, 87, 90, 91], size=2, replace=False):
            add(buf, tone(midi(m), 4.0, 0.05, partials=3, bright=0.9, a=1.2, r=1.2), t, rng.uniform(-0.8, 0.8))
        t += rng.uniform(3.5, 7.0) * (1.2 - 0.6 * ten)
    # heartbeat in the fight
    t = 18.0
    while t < 50:
        ten = tension_at(t)
        if ten > 0.25:
            bpm = 50 + 60 * ten
            add(buf, kick(0.5 * ten, 70, 38, 0.18), t)
            add(buf, kick(0.35 * ten, 70, 38, 0.16), t + 0.28)
            t += 60 / bpm
        else:
            t += 0.5
    # metal scrapes
    t = 22.0
    while t < 46:
        if rng.uniform() < tension_at(t):
            add(buf, noise_hit(1.5, 1800, 5200, 0.12, a=0.4, r=0.5), t, rng.uniform(-0.9, 0.9))
        t += rng.uniform(1.5, 3.5)
    return buf


def military_tension():
    """A minor ostinato in eighths that is there from the start; the fight
    adds low strings, taiko drums on a 4/4 grid and brass stabs."""
    buf = np.zeros((N, 2))
    bpm = 112
    beat = 60 / bpm
    root = 38  # D2
    prog = [0, 0, -2, -4]  # i i bVII bVI (D C Bb)
    bar = 4 * beat
    nbars = int(DUR / bar) + 1
    for b in range(nbars):
        t0 = b * bar
        ten = tension_at(t0 + bar / 2)
        ch = prog[b % 4]
        # ostinato: eighth-note pulse on root and fifth
        for i in range(8):
            m = root + 12 + ch + (7 if i % 4 == 3 else 0)
            add(buf, tone(midi(m), 0.35, 0.10 + 0.06 * ten, partials=10, bright=0.35 + 0.4 * ten, a=0.003, r=0.12), t0 + i * beat / 2, -0.3)
        # pad
        for k, iv in enumerate([0, 3, 7]):
            add(buf, tone(midi(root + 24 + ch + iv), bar + 0.4, 0.035, partials=6, bright=0.25, a=0.6, r=bar, detune=0.003), t0, -0.5 + 0.5 * k)
        # low strings + drums in the fight
        if ten > 0.3:
            add(buf, tone(midi(root + ch), bar, 0.18 * ten, partials=12, bright=0.5, a=0.15, r=bar * 0.9, detune=0.002), t0)
            for i, s in enumerate([0, 1.5, 2, 3, 3.5]):
                if i in (1, 4) and ten < 0.6:
                    continue
                add(buf, taiko(0.55 * ten), t0 + s * beat, rng.uniform(-0.3, 0.3))
        if ten > 0.7 and b % 2 == 1:
            for iv in (0, 7, 12):
                add(buf, tone(midi(root + 24 + ch + iv), 0.5, 0.09, partials=14, bright=0.7, a=0.02, r=0.25, detune=0.004), t0 + 3 * beat)
    return buf


def bio_synth():
    """Wet plucked arpeggios through a filter that opens with tension, a
    squelchy bass; the fight adds a drum machine and the filter wide open."""
    buf = np.zeros((N, 2))
    bpm = 96
    st = 60 / bpm / 4
    root = 40  # E2
    scale = [0, 3, 5, 7, 10, 12, 15]
    pattern = [0, 2, 4, 6, 4, 2, 5, 3]
    steps = int(DUR / st)
    for i in range(steps):
        t = i * st
        ten = tension_at(t)
        if i % 2 == 0 or ten > 0.4:
            m = root + 24 + scale[pattern[i % 8] % len(scale)] + (12 if (i // 32) % 2 and ten > 0.5 else 0)
            add(buf, tone(midi(m), 0.5, 0.07, partials=9, bright=0.15 + 0.75 * ten, a=0.002, r=0.09 + 0.05 * (1 - ten)), t, 0.6 * np.sin(i * 0.37))
        if i % 8 == 0:
            m = root + (0 if (i // 32) % 4 != 3 else -2)
            add(buf, tone(midi(m), 0.6, 0.16, partials=8, bright=0.3 + 0.4 * ten, a=0.005, r=0.18, sq=True), t)
        if ten > 0.35:
            if i % 8 == 0:
                add(buf, kick(0.5 * ten), t)
            if i % 8 == 4:
                add(buf, noise_hit(0.25, 300, 6000, 0.28 * ten, r=0.07), t)
            if i % 2 == 1 and ten > 0.6:
                add(buf, noise_hit(0.06, 7000, 14000, 0.06, r=0.015), t, 0.4)
    # a wet bubble now and then
    t = 2.0
    while t < DUR - 1:
        add(buf, tone(midi(rng.integers(60, 80)), 0.2, 0.05, partials=2, bright=1.0, a=0.003, r=0.05), t, rng.uniform(-1, 1))
        t += rng.uniform(1.0, 4.0)
    return buf


def sparse_theme():
    """A slow, sad theme on a soft lead over a pad (one hummable line); the
    fight brings a low pulse and frame-drum rolls under it."""
    buf = np.zeros((N, 2))
    root = 45  # A2
    beat = 60 / 72
    # theme in A minor, (scale degree semitones, beats)
    theme = [(12, 2), (15, 1), (14, 1), (12, 2), (10, 2), (7, 3), (8, 1), (10, 2), (12, 2), (7, 4),
             (12, 2), (15, 1), (17, 1), (19, 2), (17, 2), (15, 3), (14, 1), (12, 4), (10, 2), (12, 2)]
    chords = [(0, 3, 7), (-4, 0, 3), (-2, 2, 5), (-5, -2, 2)]  # Am F G Em-ish
    t = 0.0
    k = 0
    while t < DUR:
        ch = chords[k % 4]
        for j, iv in enumerate(ch):
            add(buf, tone(midi(root + 12 + iv), 8 * beat + 1, 0.05, partials=5, bright=0.2, a=1.5, r=6, detune=0.002), t, -0.6 + 0.6 * j)
        add(buf, tone(midi(root + ch[0] - 12 + 12), 8 * beat, 0.08, partials=4, bright=0.2, a=0.5, r=6), t)
        t += 8 * beat
        k += 1
    t = 4.0
    for _ in range(3):
        for (m, b) in theme:
            if t > DUR - 2:
                break
            add(buf, tone(midi(root + 12 + m), b * beat + 0.6, 0.11, partials=6, bright=0.35, a=0.06, r=b * beat * 0.9, vib=0.004), t, 0.1)
            t += b * beat
        t += 4 * beat
    # fight: low pulse and drum rolls
    t = 18.0
    while t < 50:
        ten = tension_at(t)
        if ten > 0.3:
            add(buf, kick(0.4 * ten, 90, 45, 0.3), t)
            if ten > 0.55:
                for r in range(4):
                    add(buf, noise_hit(0.2, 150, 2500, 0.12 * ten, r=0.05), t + beat / 2 + r * beat / 8, -0.2)
        t += beat
    return buf


if __name__ == '__main__':
    out = sys.argv[1]
    import os
    os.makedirs(out, exist_ok=True)
    for name, fn in [('military', military_tension), ('bio', bio_synth), ('theme', sparse_theme)]:
        b = fn()
        finish(b, f'{out}/music-{name}.wav')
        print(name, 'ok')
