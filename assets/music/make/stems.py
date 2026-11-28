"""Direction C (wet bio-synth) as three loop layers at fixed tension, for
the game's layered music player: calm, build, fight, 60 s each (24 bars at
96 bpm), the reverb wrapped round so each loops without a seam."""
import sys, subprocess, numpy as np
sys.path.insert(0, __import__('os').path.dirname(__file__))
import music
from lib import writewav, SR, lufs

def circ_reverb(buf, secs=2.5, wet=0.3, hp=200):
    N = len(buf); n = int(secs * SR); t = np.arange(n) / SR
    rng = np.random.default_rng(5); out = buf.copy()
    for c in range(2):
        ir = np.zeros(N); ir[:n] = rng.standard_normal(n) * np.exp(-t / (secs / 6.9))
        IR = np.fft.rfft(ir); f = np.fft.rfftfreq(N, 1 / SR)
        IR[f < hp] *= 0.2; IR[f > 7000] *= 0.4
        y = np.fft.irfft(np.fft.rfft(buf[:, c]) * IR, N) / np.sqrt(np.sum(ir ** 2))
        out[:, c] = buf[:, c] + wet * y
    return out

# Direction D's theme, moved into C's key (E minor) and tempo (96 bpm, a
# theme beat = a beat): 40 beats of tune and 8 of rest, twice in the loop.
THEME = [(12, 2), (15, 1), (14, 1), (12, 2), (10, 2), (7, 3), (8, 1), (10, 2), (12, 2), (7, 4),
         (12, 2), (15, 1), (17, 1), (19, 2), (17, 2), (15, 3), (14, 1), (12, 4), (10, 2), (12, 2)]
def theme(buf, amp, bright):
    beat = 60 / 96
    for start in (0.0, 30.0):
        t = start + 2 * beat
        for m, b in THEME:
            music.add(buf, music.tone(music.midi(52 + m), b * beat + 0.5, amp, partials=6, bright=bright,
                                      a=0.05, r=b * beat * 0.8, vib=0.004), t, 0.1)
            t += b * beat

out = sys.argv[1]
layers = {}
for name, ten in [('calm', 0.1), ('build', 0.5), ('fight', 0.95)]:
    music.tension_at = lambda t, ten=ten: np.full(np.shape(t), ten) if np.ndim(t) else ten
    music.rng = np.random.default_rng(11)
    b = music.bio_synth()
    theme(b, {'calm': 0.06, 'build': 0.08, 'fight': 0.09}[name], 0.25 + 0.3 * ten)
    layers[name] = circ_reverb(b)
g = 10 ** ((-18 - lufs(layers['calm'].astype(np.float32))) / 20)
pk = max(np.abs(b).max() for b in layers.values()) * g
if pk > 0.95: g *= 0.95 / pk
for name, b in layers.items():
    w = f'{out}/{name}.wav'; writewav(w, (b * g).astype(np.float32))
    print(name, 'LUFS %.1f' % lufs((b * g).astype(np.float32)))
