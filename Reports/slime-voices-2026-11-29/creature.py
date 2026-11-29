"""Deep creature variants for the slime's voice (2026-11-29). The owner
picked A, deep creature, of four directions: "Give me some more
directions/samples within deep creature to really come to agreement."
Source-filter voices: a glottal pulse train (with jitter and shimmer, so it
is never a machine) through moving vowel formants, plus breath noise.
Each is driven by the game's attack curve: quiet at rest, loud in an attack."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import writewav, SR, lufs
from slimevox import band_sweep, place, env_curve

rng = np.random.default_rng(5)

def smooth_noise(n, rate_hz, seed):
    r = np.random.default_rng(seed)
    k = max(int(n * rate_hz / SR), 2)
    return np.interp(np.arange(n), np.linspace(0, n, k), r.standard_normal(k))

def glottal(f0, rough=0.0, seed=1):
    """Pulse train at f0 (per sample) with jitter; rough adds a sub-harmonic rattle."""
    n = len(f0)
    jit = 1 + 0.02 * smooth_noise(n, 30, seed)
    ph = 2 * np.pi * np.cumsum(f0 * jit) / SR
    src = np.maximum(np.sin(ph), 0) ** 8
    src += rough * np.maximum(np.sin(ph / 2), 0) ** 8 * (0.5 + 0.5 * smooth_noise(n, 8, seed + 1))
    shim = 1 + 0.15 * smooth_noise(n, 12, seed + 2)
    return (src - src.mean()) * shim

def vowel(src, formants, bws=(0.45, 0.35, 0.3), gains=(1.0, 0.6, 0.3)):
    return sum(g * band_sweep(src, f, b) for f, b, g in zip(formants, bws, gains))

def breath(n, att, rate_rest, rate_att, fc_lo, fc_hi, seed):
    rate = rate_rest + (rate_att - rate_rest) * att
    ph = 2 * np.pi * np.cumsum(rate) / SR
    e = (0.5 - 0.5 * np.cos(ph)) ** 2
    fc = fc_lo + (fc_hi - fc_lo) * att + 0.3 * fc_lo * np.sin(ph)
    return band_sweep(np.random.default_rng(seed).standard_normal(n), fc, 0.6) * e, ph

def stereo(y, delay=300):
    return np.stack([y, np.roll(y, delay)], 1)

def spikes(att, rest, hot, seed):
    r = np.random.default_rng(seed); n = len(att); t = 0.0; out = []
    while t < n / SR:
        a = att[min(int(t * SR), n - 1)]
        t += r.exponential(1 / max(rest + (hot - rest) * a, 1e-3))
        if t < n / SR: out.append((t, att[min(int(t * SR), n - 1)]))
    return out

def one_shot(dur, f0a, f0b, forms, amp, rough, seed):
    m = int(dur * SR); tt = np.arange(m) / SR
    f0 = np.linspace(f0a, f0b, m)
    env = np.minimum(tt / 0.08, 1) * np.exp(-np.maximum(tt - dur * 0.4, 0) / (dur * 0.25))
    v = vowel(glottal(f0, rough, seed), [np.full(m, f) for f in forms]) * env * amp
    return v

# A1: the breathing beast (A refined): slow breath, a low growl opening under it
def beast(att):
    n = len(att)
    br, ph = breath(n, att, 0.18, 0.6, 250, 700, 1)
    f0 = 42 + 20 * att + 3 * np.sin(ph)
    g = vowel(glottal(f0, 0.6 * att, 2), [300 + 350 * att, 800 + 400 * att, 2200 + 0 * att])
    y = br * (0.25 + 0.75 * att) + g * att ** 1.4 * 1.4
    buf = stereo(y)
    for t, a in spikes(att, 0.01, 0.3, 3):
        place(buf, one_shot(0.7, 75, 55, [700, 1200, 2500], 0.9 * a, 0.8, int(t * 10)), t, rng.uniform(-0.4, 0.4))
    return buf

# A2: leviathan: whale-deep moans gliding slowly, sub-heavy, a roar in an attack
def leviathan(att):
    n = len(att); tt = np.arange(n) / SR
    glide = smooth_noise(n, 0.15, 4)
    f0 = 28 + 10 * glide + 14 * att
    moan_env = np.clip(0.5 + 0.5 * smooth_noise(n, 0.12, 5), 0, 1) ** 2
    v = vowel(glottal(f0, 0.3 + 0.5 * att, 6), [220 + 60 * glide + 200 * att, 600 + 300 * att, 1500 + 0 * att], gains=(1.0, 0.5, 0.15))
    sub = np.sin(2 * np.pi * np.cumsum(f0) / SR) * 0.6
    y = (v + sub) * (0.2 * moan_env + att ** 1.2 * (0.6 + 0.4 * moan_env)) * 1.3
    return stereo(y, 900)

# A3: predator: a mid-low throaty purr at rest, a snarling growl and barks in an attack
def predator(att):
    n = len(att)
    f0 = 75 + 45 * att + 5 * smooth_noise(n, 2, 7)
    g = vowel(glottal(f0, 0.9, 8), [500 + 300 * att, 1100 + 300 * att, 2600 + 0 * att], gains=(1.0, 0.7, 0.35))
    am = 0.6 + 0.4 * np.sin(2 * np.pi * np.cumsum(18 + 10 * att) / SR)
    y = g * am * (0.12 + 0.88 * att ** 1.3) * 1.1
    buf = stereo(y, 200)
    for t, a in spikes(att, 0.005, 0.5, 9):
        place(buf, one_shot(0.28, 140, 95, [800, 1500, 2800], 1.0 * a, 1.0, int(t * 13)), t, rng.uniform(-0.5, 0.5))
    return buf

# A4: the gut: deep digestive groans and churning, a wet roar in an attack
def gut(att):
    n = len(att); tt = np.arange(n) / SR
    churn = band_sweep(np.random.default_rng(10).standard_normal(n), 90 + 120 * att + 40 * smooth_noise(n, 1.5, 11), 0.9)
    churn *= (0.5 + 0.5 * smooth_noise(n, 3, 12)) ** 2
    f0 = 35 + 25 * att + 8 * smooth_noise(n, 0.8, 13)
    groan = vowel(glottal(f0, 0.8, 14), [260 + 200 * att, 700 + 200 * att, 1800 + 0 * att], gains=(1.0, 0.5, 0.2))
    gate = np.clip(smooth_noise(n, 0.4, 15), 0, 1)
    y = churn * (0.5 + 1.2 * att) + groan * (0.15 * gate + att ** 1.4 * 1.1)
    buf = stereo(y, 400)
    for t, a in spikes(att, 0.15, 6.0, 16):
        m = int(0.12 * SR); t2 = np.arange(m) / SR
        f = rng.uniform(70, 200) * (1 + 2.5 * t2 / 0.12)
        b = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t2 / 0.04) * (0.25 + 0.5 * a)
        place(buf, b, t, rng.uniform(-0.6, 0.6))
    return buf

# A5: many throats: a chorus of detuned groans across the field, a howl in an attack
def chorus(att):
    n = len(att); buf = np.zeros((n, 2))
    for v in range(4):
        f0 = (40 + 9 * v) * (1 + 0.6 * att) * (1 + 0.03 * smooth_noise(n, 0.5, 20 + v))
        g = vowel(glottal(f0, 0.4, 30 + v), [320 + 60 * v + 400 * att, 850 + 100 * v + 300 * att, 2300 + 0 * att])
        gate = np.clip(0.5 + 0.6 * smooth_noise(n, 0.25, 40 + v), 0, 1)
        y = g * (0.12 * gate + att ** 1.3 * (0.5 + 0.5 * gate)) * 0.8
        pan = [-0.8, -0.3, 0.3, 0.8][v]
        th = (pan + 1) * np.pi / 4
        buf[:, 0] += y * np.cos(th) * 1.414; buf[:, 1] += y * np.sin(th) * 1.414
    return buf

# A6: distant titan: A1 far away: darker, slower, drenched in a cave's reverb
def titan(att):
    n = len(att)
    br, ph = breath(n, att, 0.12, 0.35, 180, 450, 50)
    f0 = 33 + 14 * att + 2 * np.sin(ph)
    g = vowel(glottal(f0, 0.5 * att, 51), [250 + 250 * att, 650 + 250 * att, 1600 + 0 * att], gains=(1.0, 0.45, 0.1))
    y = br * (0.3 + 0.7 * att) + g * att ** 1.3 * 1.5
    # a long, dark reverb (FFT convolution with a 4.5 s decaying tail)
    m = int(4.5 * SR); t = np.arange(m) / SR
    ir = np.random.default_rng(52).standard_normal(m) * np.exp(-t / 0.9)
    N = len(y) + m
    Y = np.fft.irfft(np.fft.rfft(y, N) * np.fft.rfft(ir, N), N)[:len(y)] / np.sqrt((ir ** 2).sum())
    fy = np.fft.rfft(Y); f = np.fft.rfftfreq(len(Y), 1 / SR); fy[f > 2500] *= 0.3
    wet = np.fft.irfft(fy, len(Y))
    return stereo(0.35 * y + 0.9 * wet, 1200)

STYLES = {'beast': beast, 'leviathan': leviathan, 'predator': predator, 'gut': gut, 'chorus': chorus, 'titan': titan}

if __name__ == '__main__':
    out = sys.argv[1]; csv = sys.argv[2]
    os.makedirs(out, exist_ok=True)
    n = 30 * SR
    demo = env_curve([0, 9.5, 11, 18, 22, 30], [0.05, 0.05, 1.0, 1.0, 0.05, 0.05], n)
    d = np.loadtxt(csv, delimiter=','); fight = env_curve(d[:, 0], d[:, 1], int(d[-1, 0] * SR))
    only = sys.argv[3:] or list(STYLES)
    for name in only:
        for cn, c in [('demo', demo), ('fight', fight[:40 * SR])]:
            b = STYLES[name](c)
            writewav(f'{out}/{name}-{cn}.wav', b.astype(np.float32))
            print(name, cn, 'peak %.2f' % np.abs(b).max(), flush=True)
