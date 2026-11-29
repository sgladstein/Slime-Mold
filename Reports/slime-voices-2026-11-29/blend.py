"""Deep creature blends (2026-11-29 06:22Z). The owner: "Distant titan and
breathing beast are my favorite. I liked the vibe of gut, and many of the
sounds, but I disliked the main bubbling sound." So: A1 and A6 mixed, and
the gut's groans and churn without its bubble blips."""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import creature as C
from creature import *
from lib import writewav, SR
from slimevox import env_curve, place

def cave(y, tail=4.5, decay=0.9, dark=2500, seed=52):
    m = int(tail * SR); t = np.arange(m) / SR
    ir = np.random.default_rng(seed).standard_normal(m) * np.exp(-t / decay)
    N = len(y) + m
    Y = np.fft.irfft(np.fft.rfft(y, N) * np.fft.rfft(ir, N), N)[:len(y)] / np.sqrt((ir ** 2).sum())
    fy = np.fft.rfft(Y); f = np.fft.rfftfreq(len(Y), 1 / SR); fy[f > dark] *= 0.3
    return np.fft.irfft(fy, len(Y))

def mono(b): return b.mean(1) if b.ndim == 2 else b

def beast_parts(att, snarls=True):
    n = len(att)
    br, ph = breath(n, att, 0.18, 0.6, 250, 700, 1)
    f0 = 42 + 20 * att + 3 * np.sin(ph)
    g = vowel(glottal(f0, 0.6 * att, 2), [300 + 350 * att, 800 + 400 * att, 2200 + 0 * att])
    y = br * (0.25 + 0.75 * att) + g * att ** 1.4 * 1.4
    sn = np.zeros(n)
    if snarls:
        for t, a in spikes(att, 0.01, 0.3, 3):
            s = one_shot(0.7, 75, 55, [700, 1200, 2500], 0.9 * a, 0.8, int(t * 10))
            i = int(t * SR); k = min(len(s), n - i); sn[i:i + k] += s[:k]
    return y, sn

def titan_dry(att):
    n = len(att)
    br, ph = breath(n, att, 0.12, 0.35, 180, 450, 50)
    f0 = 33 + 14 * att + 2 * np.sin(ph)
    g = vowel(glottal(f0, 0.5 * att, 51), [250 + 250 * att, 650 + 250 * att, 1600 + 0 * att], gains=(1.0, 0.45, 0.1))
    return br * (0.3 + 0.7 * att) + g * att ** 1.3 * 1.5

def gut_groan(att, churn=0.0):
    n = len(att)
    f0 = 35 + 25 * att + 8 * smooth_noise(n, 0.8, 13)
    groan = vowel(glottal(f0, 0.8, 14), [260 + 200 * att, 700 + 200 * att, 1800 + 0 * att], gains=(1.0, 0.5, 0.2))
    gate = np.clip(smooth_noise(n, 0.4, 15), 0, 1)
    y = groan * (0.15 * gate + att ** 1.4 * 1.1)
    if churn:
        c = band_sweep(np.random.default_rng(10).standard_normal(n), 60 + 60 * att, 0.7)
        c *= (0.6 + 0.4 * smooth_noise(n, 0.7, 12)) ** 2  # a slow rumble, not the fast gurgle
        y = y + churn * c * (0.4 + att)
    return y

def rms(x): return np.sqrt((x ** 2).mean()) + 1e-9

# B1: the beast in the titan's cave: A1 up close, its echo from A6
def beast_cave(att):
    y, sn = beast_parts(att)
    d = y + sn
    return stereo(0.6 * d + 0.7 * cave(d), 1200)

# B2: titan with the beast's snarls: A6's far, dark body, A1's snarls close and dry on top
def titan_snarl(att):
    y = titan_dry(att)
    body = 0.35 * y + 0.9 * cave(y)
    _, sn = beast_parts(att)
    return stereo(body + 0.8 * sn + 0.3 * cave(sn), 1200)

# B3: titan and the gut: A6 with the gut's deep groans (no bubbles) in the same cave
def titan_gut(att):
    y = titan_dry(att); g = gut_groan(att)
    g *= rms(y) / rms(g) * 0.8
    d = y + g
    return stereo(0.35 * d + 0.9 * cave(d), 1200)

# B4: all three: A1's breath and growl, the gut's groans and a slow low rumble, the titan's cave
def all_three(att):
    y, sn = beast_parts(att)
    g = gut_groan(att, churn=0.6); g *= rms(y) / rms(g) * 0.7
    d = y + g + sn
    return stereo(0.5 * d + 0.8 * cave(d), 1200)

STYLES = {'beastcave': beast_cave, 'titansnarl': titan_snarl, 'titangut': titan_gut, 'allthree': all_three}

if __name__ == '__main__':
    out, csv = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True)
    n = 30 * SR
    demo = env_curve([0, 9.5, 11, 18, 22, 30], [0.05, 0.05, 1.0, 1.0, 0.05, 0.05], n)
    d = np.loadtxt(csv, delimiter=','); fight = env_curve(d[:, 0], d[:, 1], int(d[-1, 0] * SR))
    for name in sys.argv[3:] or list(STYLES):
        for cn, c in [('demo', demo), ('fight', fight[:40 * SR])]:
            b = STYLES[name](c)
            writewav(f'{out}/{name}-{cn}.wav', b.astype(np.float32)); print(name, cn, '%.2f' % np.abs(b).max(), flush=True)
