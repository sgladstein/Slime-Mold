"""Stems for the listening mixer page (2026-12-02).

For each version: the four layers split into parts (tune, plucks, bass,
drums, extra), scaled the way the game hears them (the generator's own gain
and trims, then the calm layer at `sound::music::CALM_RMS`), and versions
matched to each other by the mean loudness of their four layers so none
wins by being louder. Writes OUT/<version>/<layer>-<part>.ogg (Opus) and
OUT/manifest.json.

    python3 mixer_stems.py OUT [today hook lift ...]

`today` is round two (stems.py, the loops the game ships); any other name
is a catchy.py variant, with its lead from LEAD (default square).
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MAKE = os.path.join(HERE, '..', '..', 'assets', 'music', 'make')
sys.path.insert(0, MAKE)
import numpy as np  # noqa: E402
from lib import SR, lufs, writewav  # noqa: E402

LAYERS = ['calm', 'build', 'fight', 'peak']
PARTS = ['tune', 'plucks', 'bass', 'drums', 'extra']
TRIM = {'calm': 1.0, 'build': 1.0, 'fight': 0.89, 'peak': 0.8}
CALM_RMS = 0.08


def module_for(version):
    if version in ('today', 'today-remix'):
        import stems as m
        m.FIGHT_MIX['on'] = version == 'today-remix'
        return m, (lambda k: m.layer(k))
    import catchy as m
    sp = m.spec(version)
    return m, (lambda k: m.layer(k, sp))


def m_spec_half(version):
    """Bars where the fight kick plays half time (the page's pump follows the kicks)."""
    if version in ('today', 'today-remix'):
        return []
    import catchy
    return catchy.spec(version)['half']


def render(version, out):
    m, lay = module_for(version)
    m.PARTS_ONLY.clear()
    full = {k: lay(k) for k in LAYERS}
    g = 10 ** ((-20 - lufs(full['calm'].astype(np.float32))) / 20)
    pk = max(np.abs(b).max() for b in full.values()) * g
    if pk > 0.95:
        g *= 0.95 / pk
    calm_rms = np.sqrt(np.mean((full['calm'] * g) ** 2))
    game = CALM_RMS / calm_rms
    loud = np.mean([lufs((full[k] * g * TRIM[k] * game).astype(np.float32)) for k in LAYERS])
    parts = {}
    for k in LAYERS:
        for p in PARTS:
            m.PARTS_ONLY.clear()
            m.PARTS_ONLY.add(p)
            parts[(k, p)] = lay(k) * g * TRIM[k] * game
    m.PARTS_ONLY.clear()
    return parts, loud


def main():
    out = sys.argv[1]
    versions = sys.argv[2:] or ['today', 'hook', 'lift']
    target = -19.0  # mean layer loudness every version is matched to
    manifest = {'loop_seconds': 60.0, 'bpm': 96, 'bars': 24, 'versions': {}}
    for v in versions:
        parts, loud = render(v, out)
        gain = 10 ** ((target - loud) / 20)
        os.makedirs(os.path.join(out, v), exist_ok=True)
        files = {}
        for (k, p), x in parts.items():
            x = x * gain
            if np.sqrt(np.mean(x ** 2)) < 1e-5:
                continue
            wav = os.path.join(out, v, f'{k}-{p}.wav')
            writewav(wav, np.clip(x, -1, 1).astype(np.float32))
            ogg = wav[:-4] + '.ogg'
            subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-i', wav, '-c:a', 'libopus', '-b:a', '96k', ogg], check=True)
            os.remove(wav)
            files.setdefault(k, []).append(p)
        half = sorted(m_spec_half(v))
        manifest['versions'][v] = {'layers': files, 'loudness_before_match': round(float(loud), 1), 'half_bars': half}
        print(v, 'mean layer LUFS %.1f' % loud, 'gain %.2f dB' % (target - loud), flush=True)
    with open(os.path.join(out, 'manifest.json'), 'w') as f:
        json.dump(manifest, f, indent=1)


if __name__ == '__main__':
    main()
