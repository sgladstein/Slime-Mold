# Slime Mould

Herd a slime mould across a dish with a lamp, oats, salt, a knife and water.
The mould is a real simulation (Jeff Jones's walker model of *Physarum*): a
few thousand walkers lay and follow a trail, and the tubes, loops and dead
ends you see are that trail. Everything on screen is the simulation, nothing
is drawn on top of it.

**Licence: proprietary, all rights reserved** ([LICENSE](LICENSE)). The
source is public to read, but it is not open source: copying, modifying,
distributing or using it needs the copyright holder's written permission.
Third-party crates and the bundled font keep their own licences
([THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt), [licenses/](licenses/)).

**To play Larder World on Windows, double-click `play.cmd`** in the repo
folder. It switches to main and pulls (skipped, with a note, if you have
local changes or no network), fetches the game CI built for that code
or, when there is none yet, builds the game and the map editor with
cargo's progress bar, and opens the start menu. Extra arguments go to the
game: `play.cmd map=nest mode=squads`. The window's title names the build;
Options has an Experiments tab with every feature that is built but not on
yet.

**To look at the slimes and tune them, double-click `viewer.cmd`** (the
same as `play.cmd viewer=1`, or Slime viewer on the main menu): each slime
on its own planet with a panel to spawn its events, switch its body look,
and move every number and colour of its look and rules live. Save writes
`slime-tweaks.txt` here (gitignored), which the game reads at every start;
delete it, or Reset all and Save, for the game's own (`src/bin/larder-world/viewer.rs`,
`src/world/tweaks.rs`).

When the game quits, `play.cmd` sends the session's play logs (`play-logs/`)
to the repository's `play-logs` branch, or says that it could not and keeps
them for next time. `play.cmd send-logs` sends them and lets git ask for a
GitHub sign-in, for a PC that has never pushed.

```
cargo run --release --bin mould            # the game: lesson, challenge dishes, free dishes, the endless dish
cargo run --release --bin mould -- 3       # free dish seed 3   (-- 0 the lesson, -- d2 challenge dish 2, -- wander the Wanderer)
cargo run --release --bin larder-world     # Larder World: the squad against the mould on the GPU, on a designed map (-- map=nest)
cargo run --release --bin larder-edit      # the Larder World map editor: paint ground, place crystals and starts, Enter plays (-- map=fork)
cargo run --release --bin organ            # side prototype: the network plays a rhythm
```

**Picking this up? Start at [NOW.md](NOW.md):** the milestone being built
and its exit tests, each lane's jobs, and what waits on the owner; the
[wiki](wiki/index.md) has one page per subject. The front pages from before
2026-11-17 are kept as history in
[`Reports/handoff-2026-11-17.md`](Reports/handoff-2026-11-17.md) and
[`Reports/roadmap-2026-11-17.md`](Reports/roadmap-2026-11-17.md).

Keys are on screen. F2-F6 cycle the looks, T opens the tuning panel (saved
to `mould-tune.txt`), M the dish picker, H the briefing card.

## Where it came from

The game was built inside [Pixel_Physics](https://github.com/sgladstein/Pixel_Physics)
as one of eight prototypes from the 2026-11-07 new-game brainstorm, picked by
the owner on 2026-11-08 as the most promising, and moved to this repository
on 2026-11-10. **The git history of every file that came across is kept**,
back to the first probe commit of 2026-11-07, so `git log --follow` works
here as it did there. It never used the falling-sand engine: the only two
engine pieces it drew with, the bitmap font (`src/hud.rs`, `src/hud_crisp.rs`)
and the WAV writer (`src/wav.rs`), were copied in, so the two repos share no
code at build time.

## Layout

| Path | Holds |
|---|---|
| `src/mould/mod.rs` | the model: walkers, trail, food, lamp, salt, snips, water and sleep, the wild rival (`Dish`, `Params`) |
| `src/sound/` | the game's sound: `listen.rs` reads the dish, `synth.rs` the voice bank, `device.rs` the only cpal file (S toggles in the window) |
| `src/mould/level.rs` | the challenge dishes, stars, the endless dish (Keep It Alive) and The Wild One |
| `src/mould/lesson.rs` | the opening lesson, one tool at a time |
| `src/mould/look.rs`, `render.rs` | drawing: the game's look, the looks pass (walkers, food ramp, smoothing, stain, lamp light) |
| `src/mould/wander.rs` | The Wanderer prototype |
| `src/mould/organ.rs` | the Mould Organ prototype |
| `src/mould/tune.rs` | the T tuning panel |
| `src/gpu/` | the big dish on the GPU: `engine.wgsl` and `Engine`, shared by the sandbox and the Larder world (wgpu through pixels) |
| `src/build/`, `build.rs`, `news/` | what a build says about itself: its number (`build.rs` stamps it), the declared switches (`switches.rs`, the Experiments tab's rows), and the "what is new" and "things to try" lists the game shows (`news/*.txt`, read by `news.rs`) |
| `src/world/` | the world view: camera, minimap, marks, controls; the game UI (`ui.rs` HUD, `canvas.rs`/`canvas.wgsl` its GPU pass, `icons.rs`) and the stand-in squad that drives it (`demo.rs`) |
| `assets/fonts/` | Inter Medium and SemiBold (SIL OFL, `OFL.txt`; from the Debian fonts-inter package), embedded by `canvas.rs` |
| `src/bin/mould.rs`, `src/bin/organ.rs` | the windows (winit + pixels only) |
| `src/bin/mouldgpu.rs`, `src/bin/larder.rs`, `src/bin/larder-world/` | the GPU sandbox's window, panel and presets; the Larder window (M3's small dish); the Larder World game on the GPU world and a map (`main.rs` the app, plus `args`, `input`, `draw`, `events`, `headless`, `bench`, `hands`) |
| `src/mould/larder_world.rs`, `src/mould/larder_world/` | the Larder World rules: the root holds `Game`, `Soldier`, `Shot`; `world`, `rules`, `paths`, `cmd`, `raising`, `shots`, `turn`, `score` one subsystem each |
| `scripts/pc-batch.ps1` | every queued GTX 1070 job in one run for the PC runner: twins always, timing only with `-Timing` after the owner's go |
| `src/bin/larder-edit.rs`, `src/mould/map_edit.rs` | the Larder World map editor (WM5): its window, and the editing it does, tested without one |
| `src/hud.rs`, `src/hud_crisp.rs`, `src/wav.rs` | copied from Pixel_Physics: font and WAV writer |
| `examples/` | the tools, below |
| `wiki/` | what is true now, one page per dish, tool and mechanism, each citing its reports: [wiki/index.md](wiki/index.md) |
| `Reports/` | every report, review, brainstorm, page source and raw census output: [Reports/README.md](Reports/README.md) |
| `research/engine-sketches/` | code that only runs inside Pixel_Physics, kept for reading |
| `research/sources/` | one card per outside source (papers, Jenson, other implementations): how fully read, local copy, licence, key facts: [research/sources/README.md](research/sources/README.md) |

## Tools

| Tool | Answers |
|---|---|
| `cargo run --release --example mouldprobe` | scripted hands (idle, random, plan and named hands) over paired seeds on any dish: counts, stars, GIFs and stills of the window's own frame, frame cost. The census instrument behind every report. |
| `cargo run --release --example mouldlooks` | the same dish at the same instant in each look, for before/after pictures and draw cost |
| `cargo run --release --example mouldhand` | plays a dish from a written hand (`T lamp X Y DUR`, `T oats X Y`, ...) and writes frames; hands in `Reports/mould-review-2026-11-10/` |
| `cargo run --release --example mouldsound` | hear a dish offline: plays a dish with a hand (idle, random, plan, tour) and writes what the window would play to a WAV, with the sound counters and the listener's cost |
| `cargo run --release --example organprobe` | the organ: timing wobble, lamp bends, offline WAV and frames |
| `scripts/crispfont.py` | regenerates `src/hud_crisp.rs` from JetBrains Mono; add a glyph here, never by hand |
| `scripts/shader-stats/` | a shader's registers, spills and instruction counts with no GPU: WGSL to SPIR-V as wgpu writes it, compiled by RADV's null device (`RADV_FORCE_FAMILY=navi21 RADV_DEBUG=shaderstats`; usage in its `main.rs`). Static AMD counts, every branch once: compare a change against its base, time real costs on the 1070 |
| `Reports/mould-scratch-2026-11-10/tune/run.sh`, `run5.sh`, `w5.py` | census runners (4-wide) and the paired sign-test summariser used for Keep It Alive and The Wild One |

## Checks

```
cargo test --release
cargo clippy --all-targets --release --locked -- -D warnings
```

CI runs both on every pull request and every push to main, the tests split
into four parallel jobs (library, window, window smoke rounds, the rest),
plus a build of the organ's sound device for macOS and Windows
(`.github/workflows/ci.yml`).
A pull request that changes only `Reports/`, `handoff/`, `research/`, `wiki/`
or `*.md` skips both build jobs. Sound on Linux needs
`--features audio-alsa` and `libasound2-dev`.

**Licensing** (`.github/workflows/notices.yml`, runs only when `Cargo.toml`,
`Cargo.lock`, `about.*`, `licenses/` or the scripts change):
`bash scripts/licensecheck.sh` fails on a dependency with no permissive
licence, and `bash scripts/notices.sh --check` fails when
`THIRD-PARTY-NOTICES.txt` no longer matches `Cargo.lock`. After a dependency
change, run `bash scripts/notices.sh` (needs `cargo install cargo-about
--version 0.9.2 --locked --features cli`) and commit the file. The crisp
font's table is generated: `python3 scripts/crispfont.py` (Pillow, and
JetBrains Mono at the path in the script).
