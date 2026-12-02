"""One-change listening cards (round four, 2026-12-02).

The owner found five whole versions "relatively similar" and hard to pick
from. The research brief says sound, arrangement and mix decide more than
the notes, so each card changes one thing only, on the same 8 bars of the
fight layer (where the game spends most of a planet), with both sides
matched in loudness so neither wins by being louder.

Cards (side B is the change):
  tune    the tune 3 dB louder in the mix
  pump    bass and plucks duck under each kick ("sidechain")
  drums   the drums 4 dB quieter
  echo    the square lead with a dotted-8th echo, repeats panned
  grit    the square lead with a little drive (same loudness)

    python3 cards.py OUT [version]   # version: hook (default), lift, today

Writes OUT/<card>-a.mp3, OUT/<card>-b.mp3 and OUT/cards.json.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402
import mixer_stems  # noqa: E402
from lib import SR, lufs, writewav  # noqa: E402

BEAT = 60 / 96
BAR = 4 * BEAT
FROM_BAR, BARS = 0, 8
TARGET = -19.0  # low enough that no side is peak-capped (a cap broke the match by 1 dB)


def duck(n, depth, release=0.11, attack=0.004):
    """A gain that dips by `depth` on every beat (the fight kick) and
    recovers over `release` s: the classic sidechain pump."""
    t = (np.arange(n) / SR) % BEAT
    env = np.where(t < attack, t / attack, np.exp(-(t - attack) / release))
    return (1 - depth * env)[:, None]


def lowpass(x, cut):
    fr = np.fft.rfftfreq(len(x), 1 / SR)
    shape = 1 / np.sqrt(1 + (fr / cut) ** 4)
    return np.stack([np.fft.irfft(np.fft.rfft(x[:, c]) * shape, len(x)) for c in range(2)], 1)


def grit(tune):
    """Soft clip at about 2x drive, scaled back to the same RMS."""
    pk = np.abs(tune).max() + 1e-9
    drive = 2.0
    g = np.tanh(drive * tune / pk) * pk / np.tanh(drive)
    return g * np.sqrt(np.mean(tune ** 2) / np.mean(g ** 2))


def echo(x):
    """A ping-pong echo on the dotted 8th, darkened each repeat, repeats
    panned 0.8 left then right (the lead is near the centre, so swapping its
    channels, as a first cut did, left the echo mono; the 12-02 review).
    The loop is circular, so the echo wraps."""
    d = int(round(0.75 * BEAT * SR))
    th = (np.array([-0.8, 0.8]) + 1) * np.pi / 4
    pans = [np.array([np.cos(t), np.sin(t)]) * 1.414 for t in th]
    wet = np.zeros_like(x)
    src = lowpass(x, 3500).mean(1)
    for k in range(1, 5):
        wet += np.roll(src, k * d)[:, None] * 0.42 ** k * pans[(k + 1) % 2]
        src = lowpass(np.stack([src, src], 1), 2800).mean(1)
    return x + 0.55 * wet


def mixdown(parts, layer, fader=None, pump=0.0, lead=None):
    fader = fader or {}
    out = 0
    for (k, p), x in parts.items():
        if k != layer:
            continue
        x = x * fader.get(p, 1.0)
        if lead and p == 'tune':
            x = grit(x) if lead == 'grit' else echo(x)
        if pump and p in ('bass', 'plucks', 'extra'):
            x = x * duck(len(x), pump if p == 'bass' else pump * 0.6)
        out = out + x
    return out


def excerpt(x):
    i0 = int(FROM_BAR * BAR * SR)
    i1 = int((FROM_BAR + BARS) * BAR * SR)
    y = x[i0:i1].copy()
    f = int(0.04 * SR)
    y[:f] *= np.linspace(0, 1, f)[:, None]
    y[-int(0.6 * SR):] *= np.linspace(1, 0, int(0.6 * SR))[:, None]
    return y


def match(y):
    y = y * 10 ** ((TARGET - lufs(y.astype(np.float32))) / 20)
    assert np.abs(y).max() <= 0.99, 'peak-capped: lower TARGET'
    return y


CARDS = {
    'tune': dict(q='Which balance makes the tune easier to follow?',
                 b='the tune 3 dB louder', b_args=dict(fader={'tune': 1.41})),
    'pump': dict(q='Which one moves more?',
                 b='bass and plucks duck under each kick', b_args=dict(pump=0.5)),
    'drums': dict(q='Which one sits better behind a fight?',
                  b='the drums 4 dB quieter', b_args=dict(fader={'drums': 0.63})),
    'echo': dict(q='Which lead sound do you like more?',
                 b='the square lead with a dotted-8th echo', b_args=dict(lead='echo')),
    'grit': dict(q='Which lead sound do you like more?',
                 b='the square lead with a little drive', b_args=dict(lead='grit')),
}


def main():
    out = sys.argv[1]
    version = sys.argv[2] if len(sys.argv) > 2 else 'hook'
    os.makedirs(out, exist_ok=True)
    parts, _ = mixer_stems.render(version, out)
    rng = np.random.default_rng(1202)
    meta = {'version': version, 'layer': 'fight', 'bars': [FROM_BAR, FROM_BAR + BARS], 'cards': {}}
    for name, c in CARDS.items():
        a = match(excerpt(mixdown(parts, 'fight')))
        b = match(excerpt(mixdown(parts, 'fight', **c['b_args'])))
        flip = bool(rng.integers(2))  # which side plays as "1"
        for side, y in (('a', a), ('b', b)):
            wav = os.path.join(out, f'{name}-{side}.wav')
            writewav(wav, y.astype(np.float32))
            subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-i', wav, '-c:a', 'libmp3lame', '-b:a', '160k',
                            wav[:-4] + '.mp3'], check=True)
            os.remove(wav)
        meta['cards'][name] = {'q': c['q'], 'change': c['b'], 'one_is_b': flip}
        print(name, 'A %.1f / B %.1f LUFS' % (lufs(a.astype(np.float32)), lufs(b.astype(np.float32))), flush=True)
    with open(os.path.join(out, 'cards.json'), 'w') as f:
        json.dump(meta, f, indent=1)


if __name__ == '__main__':
    main()
