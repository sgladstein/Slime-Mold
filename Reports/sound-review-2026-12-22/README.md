# Sound review, adversarial, from the ground up (2026-12-22)

Scott, 2026-12-22 16:57Z, after asking for an adversarial review of the
visuals: "review the sound too". Doc (ranked findings, plan):
https://claude.ai/artifact/5C2AVjop35LMaHx4yLPuRL. Clips page:
https://claude.ai/artifact/KWx1a5bB3zAgPksjTaYBML (copy in `page/`).
Judged from numbers and code; nobody listened in the cloud.

## Sources

- The `sound` health line of all 227 play logs on the `play-logs` branch
  (2026-11-27 to 12-13).
- Headless recordings of main 87f2b54 at the default volume
  (`larder-world look=DIR run=1:P mode=squads hand=greedy at=T sound=F.wav`):
  planet 1 150 s; planets 2, 3, 7 until the squad was wiped (42, 11, 26 s);
  planet 1 again with `voice=0`. Measured with `scripts/an.py` (BS.1770
  LUFS, peaks, limiter knee share, bands, onsets, L/R correlation),
  `scripts/bandtime.py` (band level a second), `scripts/third.py` (third
  octaves), and the game's own `mix:` and `limiter:` lines.

## Numbers

| Recording | LUFS | Peak dBFS | Limiter deepest gain | 60 Hz-1 kHz | >4 kHz | L/R corr | Loudest sources (`mix:`, dB share) |
|---|---|---|---|---|---|---|---|
| Planet 1, 150 s | -16.8 | -0.1 | 0.71 | 71% | 4.4% | 0.54 | voice -4.5, score -7.3, wilt -10.0 |
| Planet 1, voice off | -18.3 | -0.1 | | 64% | 5.5% | 0.81 | score -5.4, wilt -8.0, splat -10.5 |
| Planet 2, 42 s | -15.1 | -0.7 | 0.88 | 74% | 3.1% | 0.71 | voice -6.5, score -9.3, tones -9.5 |
| Planet 2 (squads hand), 29 s | -14.3 | -0.0 | 0.52 | 79% | 2.5% | 0.82 | splat -7.3, pop -8.7, voice -10.5 |
| Planet 3, 11 s | -13.9 | -0.3 | 0.78 | 85% | 1.7% | 0.63 | voice -5.1, tones -7.3, hurt -8.9 |
| Planet 7, 26 s | -13.4 | -0.0 | 0.45 | 66% | 8.0% | 0.58 | voice -4.6, wilt -9.7, score -10.4 |

Gun layers (crack, punch, report) together about 4-5% of a fight's
energy; crack alone 0.2-0.5%.

Play logs: since Dec 1, 90% of 10 s `sound` lines peak above -4.4 dBFS
(the `limit` knee at 0.6) and 64% at -1 dBFS or higher (11-2x: 97% and
73%). `master=0.250` (the default) in 2,829 of 2,833 lines. 16 of 227
sessions reopened the stream (7 on 12-12). O (mute) in 12 sessions.

Low band (25-150 Hz) a second on planet 1: within 3 dB of its median in
82% of seconds; 71% with the voice off, 0.8 dB lower (the steady low bed
is mostly the music).

## Silent systems (listener reads no counter for them)

Shields (`shields_raised`, `shields_broken`, `shield_thrown`), doors,
wall repair and hardening (`repaired`, `mending`, `hardening`), strikers,
the Endless beacon and waves, wildlife other than bird flushes, water and
wading, trees, height and the planet twists. Field orders (`input.rs`,
`squadmode.rs`) send no sound; HUD buttons all play one `Tick`; the shop's
Buy plays `AlertKind::Joined`, the banking chime cut on 11-28.
