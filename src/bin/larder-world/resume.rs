//! **Save and resume A in the window** (Milestone 2, Direction 2026-11-24):
//! quitting mid-planet in a run writes the planet as it stands to
//! `planet.sav` beside the run's `run.txt` (`Game::save`: the game and
//! every GPU buffer, a few tens of MB), and the main menu's "Back to the
//! run" lands that planet and reads the save onto it instead of opening the
//! shop. The file only lives between a quit and the next resume: it is
//! deleted once read (loaded or not), when a planet lands fresh, and with
//! the run.
//!
//! A save from another build, or of another planet, or one that does not
//! read, is set aside and the planet relands fresh with the run intact
//! (step C, #748), with a word on the HUD. Written on the window's close,
//! the pause menu's Quit and Main menu, and (2026-11-30) every
//! `AUTOSAVE_SECS` of play, so a crash loses at most that much.
//!
//! **Saves taken in play** (owner, 2026-11-30, the play log review: "I
//! would say F9 saves" and "Autosaving is also good if you can make it work
//! without pausing my game"). F9 drops its note and also saves the game to
//! `play-saves/` beside the game (the log's name and the note's number,
//! the last `SAVES_KEPT` kept), so a thread looking into a note opens the
//! game at that moment (`LARDER_FROM`) instead of replaying the log, which
//! drifts (twice so far, 11-21 and 11-30). The autosave writes
//! `planet.sav`. Neither stops the game: the save is taken between steps,
//! right after one finished on its own, with every GPU buffer's copy
//! queued in one submission (`Game::save_later`), and a thread waits for
//! the copies and writes the file. The frame pays for writing the game's
//! CPU side and queueing the copies (`hitch=` on the log's `save` line).

use super::*;
use slime_mould::mould::larder_world::snap;

/// Seconds of play between autosaves of a run's planet.
pub(super) const AUTOSAVE_SECS: f32 = 180.0;
/// F9's saves kept in `play-saves/`, the newest.
const SAVES_KEPT: usize = 10;
/// F9's saves' folder, beside the game (not in `play-logs/`, which
/// `play.cmd` sends to GitHub: a save is several MB).
pub(super) const SAVES_DIR: &str = "play-saves";
/// Frames a save waits for a step to finish on its own before it finishes
/// one itself (`App::take_save`).
const SAVE_WAIT: u32 = 30;

/// What a save in play is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum SaveFor {
    /// F9's note, its number.
    Note(u32),
    /// The autosave of a run's planet (`planet.sav`).
    Auto,
}

/// A save taken this frame: what for, the game (its world's bytes perhaps
/// still on the GPU), the window's tail (mission, its clock), the game
/// second, the frame's milliseconds.
type Taken = (SaveFor, Result<snap::Later, String>, Vec<u8>, f32, f32);
/// A save being written: what for, the file, the game second, the frame's
/// ms, and the thread (bytes, its ms).
type Job = (SaveFor, PathBuf, f32, f32, std::thread::JoinHandle<Result<(usize, f32), String>>);

/// F9's and the autosave's saves under way.
#[derive(Default)]
pub(super) struct Saves {
    /// Asked for, taken at the next step's end.
    pub want: Option<SaveFor>,
    waited: u32,
    /// Taken this frame, to go to its thread.
    pub taken: Option<Taken>,
    /// Being written on its thread.
    pub job: Option<Job>,
    /// Seconds played since the last autosave.
    pub auto: f32,
}

/// The window's own layer over `Game::save`: the mission's tracker and its
/// clock, which live in the window.
const WINDOW_HEAD: &str = "plasmodia window planet 1";

impl App {
    /// `planet.sav`, beside the run's save.
    fn planet_file(&self) -> Option<PathBuf> {
        // An endless game is never saved, and leaves the run's save be.
        if self.endless_on() {
            return None;
        }
        self.run_file.as_ref().map(|p| p.with_file_name("planet.sav"))
    }

    /// The planet being played in a run, as the save names it: the map,
    /// the run's seed and planet.
    pub(super) fn planet_tag(&self) -> Option<String> {
        let r = self.args.run.as_ref().filter(|r| !r.over && !r.range && !r.field && !r.endless)?;
        Some(format!("{} run {} planet {}", self.name, r.seed, r.depth))
    }

    /// Whether quitting now would leave a planet to carry on: a run's
    /// planet under way, with no verdict yet.
    pub(super) fn planet_open(&self) -> bool {
        self.run.is_some()
            && self.planet_tag().is_some()
            && self.viewer.is_none()
            && self.game.as_ref().is_some_and(|g| g.end.is_none())
            && self.mission.as_ref().is_some_and(|t| t.verdict.is_none())
    }

    /// Writes the planet under way (`planet_open`) to `planet.sav`, or
    /// removes a stale one. A side file renamed over it, as the run's.
    pub(super) fn save_planet(&mut self) {
        self.settle_saves();
        // The game on screen was the endless mode's (its run still in
        // `args`): the held run's planet file is not this game's to keep or
        // drop. Dropped here, closing the window after an endless game lost
        // the run's mid-planet save (the review 12-01).
        if self.args.run.as_ref().is_some_and(|r| r.endless) {
            return;
        }
        let Some(p) = self.planet_file() else { return };
        if !self.planet_open() {
            self.drop_planet();
            return;
        }
        let Some(tag) = self.planet_tag() else { return };
        let t0 = Instant::now();
        let Some(g) = self.game.as_mut() else { return };
        let bytes = g.save(&tag).and_then(|game| bincode::serialize(&(WINDOW_HEAD, game, &self.mission, self.mission_sec)).map_err(|e| format!("save: {e}")));
        let wrote = bytes.and_then(|b| {
            let tmp = p.with_extension("sav.new");
            std::fs::write(&tmp, &b).map_err(|e| format!("{}: {e}", tmp.display()))?;
            std::fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok(b.len())
        });
        match wrote {
            Ok(n) => eprintln!("larder-world: the planet was saved ({:.1} MB in {:.0} ms)", n as f64 / 1e6, t0.elapsed().as_secs_f64() * 1e3),
            Err(e) => {
                eprintln!("larder-world: the planet was not saved ({e}); it relands with the run");
                self.drop_planet();
            }
        }
    }

    /// The run's play time (`Run::played`, Milestone 2 test 2): a frame's
    /// real seconds while a run's planet plays (`planet_open`, unpaused,
    /// no menu, shop or loadout panel over it), added to both copies of
    /// the run (the window's and the planet's, `args.run`), since the
    /// loadout panel and the end screen each carry one over the other. A
    /// frame is counted at most a quarter second, so a stall (a save, a
    /// window dragged) adds no more than that.
    pub(super) fn count_played(&mut self, dt: f32) {
        if self.paused || self.in_menu() || !self.planet_open() {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        for r in [self.run.as_mut(), self.args.run.as_mut()].into_iter().flatten() {
            r.played += dt;
        }
        self.saves.auto += dt;
    }

    /// Removes `planet.sav`, if there is one.
    pub(super) fn drop_planet(&mut self) {
        // An autosave being written would put it back.
        self.settle_saves();
        self.saves.auto = 0.0;
        if self.saves.want == Some(SaveFor::Auto) {
            self.saves.want = None;
        }
        if let Some(p) = self.planet_file() {
            let _ = std::fs::remove_file(p);
        }
    }

    /// The planet `planet.sav` holds, if it is this run's planet and this
    /// build's: (its tag, the bytes).
    pub(super) fn planet_saved(&self) -> Option<Vec<u8>> {
        let bytes = std::fs::read(self.planet_file()?).ok()?;
        let r = self.run.as_ref()?;
        let (_, game, _, _): (String, Vec<u8>, Option<Tracker>, u64) = bincode::deserialize(&bytes).ok()?;
        let (commit, tag) = snap::peek(&game).ok()?;
        let fits = commit == slime_mould::build::build().commit && tag.ends_with(&format!(" run {} planet {}", r.seed, r.depth));
        fits.then_some(bytes)
    }

    /// "Back to the run" with a planet saved mid-game: lands the run's
    /// planet and reads the save onto it. False when there is none to read
    /// (the shop opens, as before); a save that won't read leaves the
    /// planet landed fresh, with a word on the HUD.
    pub(super) fn resume_planet(&mut self) -> Result<bool, String> {
        let Some(bytes) = self.planet_saved() else {
            self.drop_planet();
            return Ok(false);
        };
        let Some((base, _)) = self.base.clone() else { return Ok(false) };
        let Some(mut r) = self.run.take() else { return Ok(false) };
        let Some(menu) = self.menu.take() else {
            self.run = Some(r);
            return Ok(false);
        };
        r.dev = menu.option("dev").is_some_and(|o| o.value() == "on");
        self.args = run_args(&base, &menu, &r);
        self.run = Some(r);
        self.round = self.args.round;
        self.parked = Some(menu);
        self.start()?;
        let read = self.planet_tag().ok_or_else(|| "load: no run planet landed".to_string()).and_then(|tag| self.read_planet(&bytes, &tag));
        self.drop_planet();
        match read {
            Ok(()) => {
                // Paused, so the player finds the planet before it moves.
                self.paused = true;
                self.hud.alert("Carried on where you left the planet: P to play", None, theme::ACCENT);
            }
            Err(e) => {
                eprintln!("larder-world: the saved planet did not load ({e}); it relands fresh");
                self.start()?;
                self.paused = false;
                self.hud.alert("Saved planet unreadable: it starts over, run kept", None, theme::WARN);
            }
        }
        self.save_run();
        Ok(true)
    }

    /// The save read onto the game `start` just built for its planet, which
    /// `tag` names (the save must name the same).
    pub(super) fn read_planet(&mut self, bytes: &[u8], tag: &str) -> Result<(), String> {
        let (head, game, mission, mission_sec): (String, Vec<u8>, Option<Tracker>, u64) = bincode::deserialize(bytes).map_err(|e| format!("load: {e}"))?;
        if head != WINDOW_HEAD {
            return Err(format!("load: not a window save ({head:?})"));
        }
        let fresh = self.game.take().ok_or("load: no planet landed")?;
        let Game { world, .. } = fresh;
        self.game = Some(Game::from_save(&game, tag, world)?);
        self.mission = mission;
        self.mission_sec = mission_sec;
        Ok(())
    }

    /// The tag a save in play gets, or None when there is nothing to
    /// save: the run's planet for the autosave (`planet_open`), and for F9
    /// any game under way (outside a run, the map and seed).
    fn save_tag(&self, why: SaveFor) -> Option<String> {
        match why {
            SaveFor::Auto => self.planet_tag().filter(|_| self.planet_open()),
            SaveFor::Note(_) => {
                self.game.as_ref().filter(|g| g.end.is_none())?;
                Some(self.planet_tag().unwrap_or_else(|| format!("{} seed {}", self.name, self.args.seed)))
            }
        }
    }

    /// Asks for a save at the end of the next step (one at a time: asked
    /// while another is under way, it is skipped).
    pub(super) fn ask_save(&mut self, why: SaveFor) -> bool {
        if self.saves.want.is_some() || self.saves.taken.is_some() || self.saves.job.is_some() || self.save_tag(why).is_none() {
            return false;
        }
        self.saves.want = Some(why);
        self.saves.waited = 0;
        true
    }

    /// What `step` needs to take the save asked for, read before it holds
    /// the game.
    pub(super) fn save_due(&mut self) -> Option<(SaveFor, String)> {
        let why = self.saves.want?;
        match self.save_tag(why) {
            Some(tag) => Some((why, tag)),
            None => {
                self.saves.want = None;
                None
            }
        }
    }

    /// The save an earlier frame took to its thread, and an F9 save's
    /// line in the play log once written; the autosave asked for once
    /// `AUTOSAVE_SECS` are played. Every frame.
    pub(super) fn tend_saves(&mut self) {
        if let Some((why, later, tail, t, ms)) = self.saves.taken.take() {
            let path = match why {
                SaveFor::Auto => self.planet_file(),
                SaveFor::Note(n) => {
                    // Beside the play log's folder (`play-logs/`), else here.
                    let log = self.log_path.as_deref().map(Path::new);
                    let stem = log.and_then(Path::file_stem).map_or_else(|| format!("{}-{}", self.name, self.args.seed), |s| s.to_string_lossy().into_owned());
                    let dir = log.and_then(Path::parent).and_then(Path::parent).map_or_else(|| PathBuf::from(SAVES_DIR), |d| d.join(SAVES_DIR));
                    Some(dir.join(format!("{stem}-note{n}.sav")))
                }
            };
            match (later, path) {
                (Ok(later), Some(path)) => {
                    let (to, prune) = (path.clone(), matches!(why, SaveFor::Note(_)));
                    let job = std::thread::spawn(move || write_save(later, &tail, &to, prune));
                    self.saves.job = Some((why, path, t, ms, job));
                }
                (Err(e), _) => self.saved(why, None, t, ms, Err(e)),
                (Ok(_), None) => {}
            }
        }
        if self.saves.job.as_ref().is_some_and(|j| j.4.is_finished()) {
            self.settle_saves();
        }
        if self.saves.auto >= AUTOSAVE_SECS && self.ask_save(SaveFor::Auto) {
            self.saves.auto = 0.0;
        }
    }

    /// Waits for a save being written, and says how it went.
    pub(super) fn settle_saves(&mut self) {
        let Some((why, path, t, ms, job)) = self.saves.job.take() else { return };
        let got = job.join().unwrap_or_else(|_| Err("the save's thread panicked".into()));
        // An autosave of a planet that ended while it was written.
        if why == SaveFor::Auto && !self.planet_open() {
            let _ = std::fs::remove_file(&path);
            return;
        }
        self.saved(why, Some(&path), t, ms, got);
    }

    fn saved(&mut self, why: SaveFor, path: Option<&Path>, t: f32, ms: f32, got: Result<(usize, f32), String>) {
        let file = path.map_or_else(String::new, |p| p.display().to_string().replace('\\', "/"));
        let what = match why {
            SaveFor::Note(n) => format!("note n={n}"),
            SaveFor::Auto => "auto".to_string(),
        };
        let line = match &got {
            Ok((bytes, wrote)) => {
                eprintln!("larder-world: saved {file} ({:.1} MB; the frame {ms:.1} ms, the thread {wrote:.0} ms)", *bytes as f64 / 1e6);
                format!("save t={t:.0} {what} file={file} mb={:.1} hitch={ms:.1} ms={wrote:.0}\n", *bytes as f64 / 1e6)
            }
            Err(e) => {
                eprintln!("larder-world: not saved ({e})");
                format!("save t={t:.0} {what} failed={}\n", e.replace(char::is_whitespace, "_"))
            }
        };
        Self::log_write(&self.log_path, &line);
        if got.is_err() && matches!(why, SaveFor::Note(_)) {
            self.hud.alert("The game was not saved with this note", None, theme::WARN);
        }
    }
}

impl Saves {
    /// Takes the save asked for (`App::save_due`) once the step in flight
    /// has finished on its own, or after `SAVE_WAIT` frames, finishing
    /// it (at four times speed the window finishes steps itself).
    pub(super) fn take<W: World + 'static>(&mut self, due: Option<(SaveFor, String)>, g: &mut Game<W>, mission: &Option<Tracker>, mission_sec: u64) {
        let Some((why, tag)) = due else { return };
        if g.in_flight() && self.waited < SAVE_WAIT {
            self.waited += 1;
            return;
        }
        let t0 = Instant::now();
        let later = g.save_later(&tag);
        let tail = bincode::serialize(&(mission, mission_sec)).unwrap_or_default();
        self.want = None;
        self.waited = 0;
        self.taken = Some((why, later, tail, g.time(), t0.elapsed().as_secs_f32() * 1e3));
    }
}

/// The tag inside a window save's bytes (`LARDER_FROM`).
pub(super) fn save_tag_of(bytes: &[u8]) -> Result<String, String> {
    let (_, game, _, _): (String, Vec<u8>, Option<Tracker>, u64) = bincode::deserialize(bytes).map_err(|e| format!("load: {e}"))?;
    let (commit, tag) = snap::peek(&game)?;
    let here = slime_mould::build::build().commit;
    if commit != here {
        return Err(format!("load: the save is from build {commit}, this is {here}: check that build out first"));
    }
    Ok(tag)
}

/// A save's file, on its thread: the world's bytes waited for, the
/// window's layer (`read_planet`'s), written beside and renamed over.
/// F9's folder keeps its newest `SAVES_KEPT`.
fn write_save(later: snap::Later, tail: &[u8], path: &Path, prune: bool) -> Result<(usize, f32), String> {
    let t0 = Instant::now();
    let game = later.bytes()?;
    let mut b = bincode::serialize(&(WINDOW_HEAD, &game)).map_err(|e| format!("save: {e}"))?;
    b.extend_from_slice(tail);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension("sav.new");
    std::fs::write(&tmp, &b).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
    if prune {
        if let Some(dir) = path.parent() {
            let mut all: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "sav"))
                .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
                .collect();
            all.sort_by_key(|e| std::cmp::Reverse(e.0));
            for (_, p) in all.into_iter().skip(SAVES_KEPT) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
    Ok((b.len(), t0.elapsed().as_secs_f32() * 1e3))
}
