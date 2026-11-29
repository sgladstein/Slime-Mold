"""Slime voice directions (2026-11-29), numpy. Each is driven by an attack
curve 0..1 (the game's WorldListener::attack, logged a frame) and renders
quiet at rest, loud and busy in an attack. Owner: "the slime sound needs an
overhall and probably quieter except maybe during attacks"."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import writewav, SR, lufs

rng = np.random.default_rng(7)

def env_curve(times, vals, n):
    t = np.arange(n) / SR
    return np.interp(t, times, vals)

def band_sweep(x, fc, bw_oct=0.5, B=2048):
    """Band-pass x around a moving centre fc (per sample), overlap-add FFT."""
    out = np.zeros(len(x) + 2 * B)
    win = np.hanning(2 * B)
    f = np.fft.rfftfreq(2 * B, 1 / SR)
    xp = np.pad(x, (0, 2 * B))
    for s in range(0, len(x), B):
        seg = xp[s:s + 2 * B] * win
        c = fc[min(s + B, len(fc) - 1)]
        m = np.exp(-0.5 * (np.log2(np.maximum(f, 1) / c) / bw_oct) ** 2)
        out[s:s + 2 * B] += np.fft.irfft(np.fft.rfft(seg) * m, 2 * B)
    return out[:len(x)] / 1.5

def place(buf, x, at, pan=0.0):
    i = int(at * SR)
    if i >= len(buf): return
    x = x[:len(buf) - i]
    th = (np.clip(pan, -1, 1) + 1) * np.pi / 4
    buf[i:i + len(x), 0] += x * np.cos(th) * 1.414
    buf[i:i + len(x), 1] += x * np.sin(th) * 1.414

def events(att, rate_rest, rate_attack):
    """Event times: a Poisson rate that follows the attack."""
    n = len(att); t = 0.0; out = []
    dur = n / SR
    while t < dur:
        a = att[int(t * SR)]
        r = rate_rest + (rate_attack - rate_rest) * a
        t += rng.exponential(1 / max(r, 1e-3))
        if t < dur: out.append((t, att[min(int(t * SR), n - 1)]))
    return out

def bubble(f0, dur, amp):
    n = int(dur * SR); t = np.arange(n) / SR
    f = f0 * (1 + 3.0 * t / dur)
    ph = 2 * np.pi * np.cumsum(f) / SR
    return np.sin(ph) * np.exp(-t / (dur * 0.35)) * np.minimum(t / 0.002, 1) * amp

def noise(n): return rng.standard_normal(n)

# ---- A: deep creature: breath at rest, a growl that opens in an attack
def creature(att):
    n = len(att); buf = np.zeros((n, 2)); t = np.arange(n) / SR
    # breathing: slow noise through a low formant, one breath ~5 s at rest, faster in attack
    rate = 0.2 + 0.5 * att
    ph = 2 * np.pi * np.cumsum(rate) / SR
    breath_env = (0.5 - 0.5 * np.cos(ph)) ** 2
    fc = 220 + 500 * att + 120 * np.sin(ph)
    br = band_sweep(noise(n), fc, 0.6) * breath_env * (0.15 + 0.85 * att)
    # growl: a low pulse train (35-60 Hz) through a vowel formant, attack only
    f0 = 38 + 22 * att
    gp = 2 * np.pi * np.cumsum(f0) / SR
    pulses = np.maximum(np.sin(gp), 0) ** 6 * (1 + 0.3 * noise(n))
    growl = band_sweep(pulses, 300 + 600 * att, 0.7) * att ** 1.5 * 1.6
    sub = np.sin(gp) * 0.3 * att ** 2
    y = br + growl + sub
    buf[:, 0] = y; buf[:, 1] = np.roll(y, 300)
    # snarls on spikes
    for at, a in events(att, 0.01, 0.35):
        m = int(0.6 * SR); tt = np.arange(m) / SR
        s = band_sweep(noise(m) * (np.maximum(np.sin(2 * np.pi * 70 * tt), 0) + 0.3), np.full(m, 900.0), 0.8) * np.exp(-tt / 0.25) * 0.8 * a
        place(buf, s, at, rng.uniform(-0.5, 0.5))
    return buf

# ---- B: wet and gurgling: single bubbles at rest, a sucking stream in an attack
def wet(att):
    n = len(att); buf = np.zeros((n, 2))
    for at, a in events(att, 0.4, 22.0):
        f0 = rng.uniform(180, 700) * (1.0 - 0.3 * a)
        d = rng.uniform(0.02, 0.07)
        place(buf, bubble(f0, d, 0.25 + 0.35 * a), at, rng.uniform(-0.7, 0.7))
    # squelch: wet noise slaps, attack only
    for at, a in events(att, 0.02, 3.0):
        m = int(0.18 * SR); tt = np.arange(m) / SR
        s = band_sweep(noise(m), np.linspace(1400, 300, m), 0.7) * np.exp(-tt / 0.05) * 0.7 * a
        place(buf, s, at, rng.uniform(-0.6, 0.6))
    # sucking stream: low gurgle bed, filtered noise AM at ~9 Hz, attack only
    tt = np.arange(n) / SR
    am = (0.5 + 0.5 * np.sin(2 * np.pi * (7 + 5 * att) * tt + 2 * np.sin(2 * np.pi * 0.7 * tt))) ** 3
    stream = band_sweep(noise(n), 250 + 350 * att, 0.8) * am * att ** 1.3 * 0.9
    buf[:, 0] += stream; buf[:, 1] += np.roll(stream, 500)
    return buf

# ---- C: hive: faint chitter at rest, a rising swarm buzz in an attack
def hive(att):
    n = len(att); buf = np.zeros((n, 2)); tt = np.arange(n) / SR
    for at, a in events(att, 1.5, 60.0):
        m = int(0.004 * SR)
        click = noise(m) * np.exp(-np.arange(m) / (0.0008 * SR))
        click = band_sweep(np.pad(click, (0, 512)), np.full(m + 512, rng.uniform(2500, 5000)), 0.4)
        place(buf, click * (0.6 + 0.6 * a), at, rng.uniform(-0.9, 0.9))
    for v in range(6):
        f = 140 * (1 + 0.04 * v) * (1 + 0.5 * att)
        ph = 2 * np.pi * np.cumsum(f) / SR + rng.uniform(0, 6)
        saw = (ph / np.pi) % 2 - 1
        b = band_sweep(saw, 900 + 1500 * att, 0.9) * (0.5 + 0.5 * np.sin(2 * np.pi * (11 + v) * tt)) * (0.03 + att ** 1.6) * 0.22
        c = v % 2
        buf[:, c] += b
    return buf

# ---- D: whispers: a breath of whisper at rest, a hissing chorus in an attack
def whisper(att):
    n = len(att); buf = np.zeros((n, 2)); tt = np.arange(n) / SR
    for v in range(4):
        f1 = 500 + 400 * np.sin(2 * np.pi * (0.13 + 0.05 * v) * tt + v)
        f2 = 1800 + 700 * np.sin(2 * np.pi * (0.21 + 0.07 * v) * tt + 2 * v)
        x = noise(n)
        w = band_sweep(x, f1, 0.35) + 0.7 * band_sweep(x, f2, 0.3)
        gate = (0.5 + 0.5 * np.sin(2 * np.pi * (0.3 + 0.1 * v) * tt + v)) ** 4
        lvl = 0.08 * gate + 0.9 * att ** 1.4 * (0.6 + 0.4 * gate)
        buf[:, v % 2] += w * lvl * 0.5
    # a glassy shriek on spikes
    for at, a in events(att, 0.005, 0.25):
        m = int(1.2 * SR); t2 = np.arange(m) / SR
        f = 1200 * (1 + 0.6 * t2) 
        s = (np.sin(2 * np.pi * np.cumsum(f) / SR) + np.sin(2 * np.pi * np.cumsum(f * 1.06) / SR)) * np.exp(-t2 / 0.4) * np.minimum(t2 / 0.1, 1) * 0.12 * a
        place(buf, s, at, rng.uniform(-0.6, 0.6))
    return buf

STYLES = {'creature': creature, 'wet': wet, 'hive': hive, 'whisper': whisper}

if __name__ == '__main__':
    out = sys.argv[1]; csv = sys.argv[2] if len(sys.argv) > 2 else None
    os.makedirs(out, exist_ok=True)
    # demo curve: rest 0-10 s, an attack 10-20 s, rest 20-30 s
    n = 30 * SR
    demo = env_curve([0, 9.5, 11, 18, 22, 30], [0.05, 0.05, 1.0, 1.0, 0.05, 0.05], n)
    curves = {'demo': demo}
    if csv:
        d = np.loadtxt(csv, delimiter=',')
        curves['fight'] = env_curve(d[:, 0], d[:, 1], int(d[-1, 0] * SR))
    for name, fn in STYLES.items():
        for cn, c in curves.items():
            global_rng = np.random.default_rng(7)
            rng = global_rng
            globals()['rng'] = global_rng
            b = fn(c)
            writewav(f'{out}/{name}-{cn}.wav', b.astype(np.float32))
            print(name, cn, 'peak %.2f' % np.abs(b).max())
