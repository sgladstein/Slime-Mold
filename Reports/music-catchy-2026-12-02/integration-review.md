# How the music is wired into the game (review, 2026-12-02)

A code review plus headless heat traces (software Vulkan), done for the
music plan (https://claude.ai/artifact/XbmTKA1YGoWprNaXwTtti2). Line numbers
are main at e028dfd.

## Heat

- Computed each frame in `src/sound/world.rs:878-887`:
  `heat = 0.5·danger + 0.3·kills + 0.3·harm + grown`, capped at 1, 0 once
  the planet has ended.
  - danger (`:755-756`): the most over living soldiers of
    `max(1 − dist(aim target)/reach, touching/TOUCH_FULL)`, times the
    soldier's on-screen gain (`Ear::place`, `:147-152`; a soldier a screen
    off counts about a third).
  - kills: `ln(1+kill_rate)/ln(151)`, kill rate smoothed 0.3 s
    (`FIGHT_KILLS`, `:90`).
  - harm: `touching/24`; grown: `(mould/mould0 − 1)·0.25`, 0-0.3.
- Sent raw every frame as `SoundCmd::Score` (`main.rs:2456-2458`).
- Held in `src/sound/score.rs:472-485`: rising, `music_t` chases heat with a
  1.5 s time constant and resets the hold to `MUSIC_HOLD` 12 s; falling, it
  waits out the hold, then falls with a 10 s time constant (`MUSIC_FALL`).
  Each layer weight then eases on its own (1 s), so a fast move loses up to
  about 3 dB for a moment.
- `music.rs:169-188` `weights()`: calm alone ≤ 0.197, build alone
  0.337-0.43, fight alone 0.57-0.663, peak alone ≥ 0.803.
- Heat 0 → 1: fight on top at 1.5 s, peak at 2.5 s. Peak → heat 0: fight
  about 26 s, build 30 s, calm 36 s (`sim.py`).

## Sync and game states

- Crossfades are not on the beat or bar; the stems share one playhead, so
  they stay in time, but drums can enter mid-bar.
- One playhead for the session (`device.rs:159`); `pos` resets only when the
  folder changes (`score.rs:458-462`), and every mood, menus included, falls
  back to `any` (`music.rs:150-153`), so the loop never restarts. `music_t`
  carries over too.
- Win or loss: tension 0 at once, the fight layer held 12 s and about 25 s
  falling, so a won planet's fight music runs about 37 s into the shop. Alerts
  only (win bell G-B-D, died G-D-G, `world.rs:857-866`), off the beat.
- Pause: music at 0.6× (`score.rs:433`).
- Menus and shop: `Mood::Menu` (same `any` set), music only; heat comes from
  the run planet behind the menu (`menu.rs:1426-1437`), so menu music may
  climb with a backdrop fight (likely, not tested).

## Stingers and the mix

- No musical stingers: boss forming, raid, surge, last stand are effects
  (`world.rs:1209-1240`).
- Two heartbeats: the squad's danger pulse (60-150 bpm, free-running, from
  danger 0.7, `world.rs:779-788`) and the build stem's lub-dub at 48 a minute
  (`stems.py`), at unrelated tempos.
- Levels: `SCORE_LEVEL` 0.36, `CALM_RMS` 0.08, `BAL_GUN` 0.3, `BAL_IMPACT`
  0.55, `BAL_BODY` 2.0, `BAL_TEXTURE` 2.0, `BAL_GRAIN` 1.6; user Music row
  0-2. Planet 2 mix meter: score −6.5 dB, the loudest stem.

## Planet variety

- 8 biomes, `Mood::ALL` = those + Menu; 12 planets a run (`run.rs:117`),
  Fair picks roughly Meadow, Barrens ×2, Fen, Valley ×2, Jungle ×2,
  Highlands, Caves ×2, Core.
- Only `assets/music/any/` ships: every planet and menu plays the same four
  loops. Of the old per-mood `MOODS` tables only the air (wind, insects,
  rumble, drips) is still heard (`score.rs:586-608`).

## Heat traces (headless, every 5 s)

- Planet 2, squads bot (lost at 35 s): build at 5 s, fight by 10 s, peak
  from about 20 s. Mean heat 0.63.
- Planet 1, greedy bot, 240 s (mean 0.48): calm 0-15 s, build to 23 s, then
  fight and peak only; five changes of top layer; about 40% of the time in
  the fight/peak crossfade; calm never came back (dips to 0.03-0.15 at 130 s
  and 225 s were covered by the hold).
- Planet 2, greedy bot (lost at 168 s, mean 0.67): peak from 13 s to the end.

So the music saturates: after 10-20 s a planet is all fight and peak; calm
and build are about 10% of it.

## Ranked fixes

1. Heat saturates: count danger only from touch or close aim (under half of
   reach) and scale heat per planet. Small.
2. One 60 s loop for about 2 hours on 12 planets: planet versions (per-biome
   folders are supported), shuffled 8-bar sections, longer loops. Music work.
3. Crossfades not quantised: change the layer only at bar lines, fade about
   a beat. About 30 lines in `score.rs`.
4. Clashing heartbeats: lock the pulse to the music's beat or drop one. Small.
5. No stingers: one-shots in key on the beat grid for boss, raid, last
   stand, won, lost, core down. Medium.
6. End of planet and shop: settle to calm over a bar or two at `g.end`, calm
   or a menu set in menus, restart at bar 1 on landing. Small.
7. Camera-dependent danger: drop the on-screen factor for heat. One line.
8. Long fight/peak blends: hysteresis or snap at phrase ends (comes with 3).
9. Loudness dips on fast moves: ease `music_t`, then compute weights.
   Trivial.
