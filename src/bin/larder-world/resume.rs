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
/// What a save asked for needs from the window as the step ends: what
/// for, the tag, and the window's part after the mission (an endless
/// game's runs, `App::endless_extra`; empty otherwise).
pub(super) type Due = (SaveFor, String, Vec<u8>);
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

/// The endless game's save beside the run's (`App::save_endless`): a
/// planet save's layout (`read_planet` reads it) and then the window's
/// runs (`App::endless_extra`).
pub(super) const ENDLESS_FILE: &str = "endless.sav";

/// The endless game's layer another build reads, beside `endless.sav`
/// (`App::endless_text`): the run's save text, the loadout panel's after
/// `[panel]` when the shop between waves is open, and the board after
/// `[board]` (`Game::endless_board`). Plain words, so a game quit on one
/// build carries on in the next (`play.cmd` pulls main on most launches).
pub(super) const ENDLESS_TEXT: &str = "endless.txt";

/// An endless game saved (`App::endless_saved`).
pub(super) struct EndlessSaved {
    /// The run the game played with, and the loadout panel's copy when the
    /// shop between waves was open.
    pub run: Run,
    pub panel: Option<Run>,
    /// Waves held as of the last shop.
    pub held: u32,
    /// This build wrote `endless.sav`: the whole game comes back.
    pub fits: bool,
    /// The whole game's bytes, when it fits.
    bytes: Option<Vec<u8>>,
    /// The board another build reads (`Game::restore_board`).
    pub board: Option<String>,
}

/// `endless.txt`'s parts: the run, the panel's run, the board.
fn split_text(text: &str) -> (&str, Option<&str>, Option<&str>) {
    let (head, board) = text.split_once("\n[board]\n").map_or((text, None), |(h, b)| (h, Some(b)));
    let (run, panel) = head.split_once("\n[panel]\n").map_or((head, None), |(r, p)| (r, Some(p)));
    (run, panel, board)
}

impl App {
    /// `planet.sav`, beside the run's save.
    fn planet_file(&self) -> Option<PathBuf> {
        // An endless game has its own (`endless_file`), and leaves the
        // run's be.
        if self.endless_on() {
            return None;
        }
        self.run_file.as_ref().map(|p| p.with_file_name("planet.sav"))
    }

    /// `endless.sav`, the endless game's, beside the run's save.
    pub(super) fn endless_file(&self) -> Option<PathBuf> {
        self.run_file.as_ref().map(|p| p.with_file_name(ENDLESS_FILE))
    }

    /// `endless.txt`, the layer another build reads.
    fn endless_text_file(&self) -> Option<PathBuf> {
        self.run_file.as_ref().map(|p| p.with_file_name(ENDLESS_TEXT))
    }

    /// The endless game as `endless.txt` holds it (`ENDLESS_TEXT`), None
    /// before its beacon stands.
    fn endless_text(&self) -> Option<String> {
        let board = self.game.as_ref()?.endless_board()?;
        let mut s = self.args.run.as_ref()?.save_text();
        if let Some(p) = self.run.as_ref().filter(|r| r.field) {
            s.push_str("\n[panel]\n");
            s.push_str(&p.save_text());
        }
        s.push_str("\n[board]\n");
        s.push_str(&board);
        Some(s)
    }

    /// Writes `endless.txt` (beside and renamed over, as the run's).
    fn write_endless_text(&self) {
        let (Some(p), Some(text)) = (self.endless_text_file(), self.endless_text()) else { return };
        let tmp = p.with_extension("txt.new");
        if let Err(e) = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &p)) {
            eprintln!("larder-world: the endless game's text was not saved ({}: {e})", p.display());
        }
    }

    /// The endless game being played, as its save names it: its seed (the
    /// map is the seed's, `endless_map::map`).
    pub(super) fn endless_tag(&self) -> Option<String> {
        let r = self.args.run.as_ref().filter(|r| r.endless && !r.over)?;
        Some(format!("endless {}", r.seed))
    }

    /// Whether quitting now would leave an endless game to carry on: one
    /// under way, the beacon standing.
    pub(super) fn endless_open(&self) -> bool {
        self.endless_on()
            && self.endless_tag().is_some()
            && self.viewer.is_none()
            && self.game.as_ref().is_some_and(|g| g.end.is_none())
            && self.mission.as_ref().is_none_or(|t| t.verdict.is_none())
    }

    /// The window's part of an endless save, after the mission's: the run
    /// as the game has it (`args.run`) and, with the loadout panel up
    /// (the shop between waves), the panel's copy with its sale, each as
    /// the run save's text (`Run::save_text`).
    fn endless_extra(&self) -> Vec<u8> {
        let run = self.args.run.as_ref().map(Run::save_text).unwrap_or_default();
        let panel = self.run.as_ref().filter(|r| r.field).map(Run::save_text);
        bincode::serialize(&(run, panel)).unwrap_or_default()
    }

    /// **Saves the endless game** under way (`endless_open`) to
    /// `endless.sav`, the whole of it as `save_planet` does a run's planet
    /// (the map, the slime, walls and turrets, the wave, the shop and the
    /// bank), plus the run it plays with. The pause menu's Quit and Main
    /// menu and the window's close; the autosave writes it too. A game
    /// that ended takes its save with it (`drop_endless`).
    pub(super) fn save_endless(&mut self) {
        self.settle_saves();
        let Some(p) = self.endless_file() else { return };
        if !self.endless_open() {
            if self.game.as_ref().is_some_and(|g| g.end.is_some()) {
                self.drop_endless();
            }
            return;
        }
        let Some(tag) = self.endless_tag() else { return };
        self.write_endless_text();
        let extra = self.endless_extra();
        let t0 = Instant::now();
        let Some(g) = self.game.as_mut() else { return };
        let bytes = g.save(&tag).and_then(|game| bincode::serialize(&(WINDOW_HEAD, game, &self.mission, self.mission_sec)).map_err(|e| format!("save: {e}")));
        let wrote = bytes.and_then(|mut b| {
            b.extend_from_slice(&extra);
            let tmp = p.with_extension("sav.new");
            std::fs::write(&tmp, &b).map_err(|e| format!("{}: {e}", tmp.display()))?;
            std::fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok(b.len())
        });
        match wrote {
            Ok(n) => eprintln!("larder-world: the endless game was saved ({:.1} MB in {:.0} ms)", n as f64 / 1e6, t0.elapsed().as_secs_f64() * 1e3),
            Err(e) => eprintln!("larder-world: the endless game was not saved ({e})"),
        }
    }

    /// Removes `endless.sav` (the game ended, or started again).
    pub(super) fn drop_endless(&mut self) {
        self.settle_saves();
        if self.saves.want == Some(SaveFor::Auto) {
            self.saves.want = None;
        }
        self.saves.auto = 0.0;
        for p in [self.endless_file(), self.endless_text_file()].into_iter().flatten() {
            let _ = std::fs::remove_file(p);
        }
    }

    /// The endless game saved, read without building a world: the runs
    /// and the board from `endless.txt` (else the runs from `endless.sav`,
    /// as a save from before the text wrote them), and the whole game when
    /// this build wrote `endless.sav`. None without a save that reads.
    pub(super) fn endless_saved(&self) -> Option<EndlessSaved> {
        let text = self.endless_text_file().and_then(|p| std::fs::read_to_string(p).ok());
        let bytes = self.endless_file().and_then(|p| std::fs::read(p).ok());
        type Window = (String, Vec<u8>, Option<Tracker>, u64, String, Option<String>);
        let window = bytes.as_ref().and_then(|b| bincode::deserialize::<Window>(b).ok());
        let (run, panel, board) = match &text {
            Some(t) => {
                let (run, panel, board) = split_text(t);
                (run.to_string(), panel.map(str::to_string), board.map(str::to_string))
            }
            None => {
                let w = window.as_ref()?;
                (w.4.clone(), w.5.clone(), None)
            }
        };
        let run = Run::from_save(&run).ok().filter(|r| r.endless)?;
        let panel = panel.and_then(|p| Run::from_save(&p).ok()).filter(|r| r.endless);
        let fits = window.as_ref().and_then(|w| snap::peek(&w.1).ok()).is_some_and(|(commit, tag)| commit == slime_mould::build::build().commit && tag == format!("endless {}", run.seed));
        Some(EndlessSaved { held: panel.as_ref().unwrap_or(&run).waves_held, run, panel, fits, bytes: bytes.filter(|_| fits), board })
    }

    /// The menu's Endless row as the save on disk has it (read as the
    /// menu opens: the file is tens of MB).
    pub(super) fn note_endless(&mut self) {
        let saved = self.endless_saved();
        let waves = saved.as_ref().map(|e| format!("{} wave{} held", e.held, if e.held == 1 { "" } else { "s" }));
        let line = saved.as_ref().zip(waves.as_ref()).map(|(e, waves)| {
            if e.fits {
                format!("Carry on your saved game, {waves}. Restart on its Esc menu begins a new one")
            } else if e.board.is_some() {
                format!("Carry on your saved game, {waves}, from the wave's start: a new build since, so the slime regrows. Restart on its Esc menu begins a new one")
            } else {
                format!("Your saved game ({waves}) is from an older build and can't be read: a new game starts")
            }
        });
        if let Some(m) = self.menu.as_mut() {
            m.endless_saved = line;
            if m.notice.is_none() && saved.as_ref().is_some_and(|e| e.fits || e.board.is_some()) {
                m.notice = waves.map(|w| format!("Your endless game is saved, {w}: Endless carries on where you left"));
            }
        }
    }

    /// **The menu's Endless with a game saved** (the owner, 12-01 15:28Z:
    /// "Endless mode should save your run when you quit to resume
    /// later"): lands the saved game's map and reads the save onto it,
    /// paused, the shop between waves open again if it was. A save this
    /// build wrote comes back whole; another build's comes back from its
    /// board (`endless.txt`, `Game::restore_board`): the waves, bank,
    /// buildings and squad, the slime landed fresh on its nests, a build
    /// phase before the next wave. False when there is neither (a new game
    /// starts, as before).
    pub(super) fn resume_endless(&mut self) -> Result<bool, String> {
        let Some(saved) = self.endless_saved() else { return Ok(false) };
        if !saved.fits && saved.board.is_none() {
            return Ok(false);
        }
        let Some((base, _)) = self.base.clone() else { return Ok(false) };
        let Some(menu) = self.menu.take() else { return Ok(false) };
        let EndlessSaved { run, panel, bytes, held, board, .. } = saved;
        if !self.endless_on() {
            self.held_run = self.run.take();
        }
        self.args = run_args(&base, &menu, &run);
        self.run = Some(run.clone());
        self.round = self.args.round;
        self.parked = Some(menu);
        self.start()?;
        let whole = match bytes {
            Some(bytes) => self.endless_tag().ok_or_else(|| "load: no endless game landed".to_string()).and_then(|tag| self.read_planet(&bytes, &tag)),
            None => Err("load: saved by another build".to_string()),
        };
        let read = match (whole, board) {
            (Ok(()), _) => Ok(true),
            (Err(e), Some(board)) => {
                eprintln!("larder-world: the saved endless game reads from its board ({e})");
                // The whole save may have been read in part: land afresh.
                if e != "load: saved by another build" {
                    self.args.run = Some(run.clone());
                    self.run = Some(run);
                    self.start()?;
                }
                self.land_board(&board).map(|()| false)
            }
            (Err(e), None) => Err(e),
        };
        match read {
            Ok(whole) => {
                self.paused = true;
                // The shop between waves was open: open again, as it was
                // (its cards, the points, what was bought already), and
                // play goes on as it closes, as after any wave.
                if let Some(mut p) = panel {
                    self.paused = false;
                    self.open_panel(None);
                    if let Some(r) = self.run.as_mut() {
                        p.field = true;
                        p.field_squad = r.field_squad;
                        *r = p;
                    }
                    self.show_shop();
                    let sale = self.run.as_ref().and_then(|r| r.sale);
                    if let (Some(m), Some(s)) = (self.menu.as_mut(), sale) {
                        m.notice = Some(crate::endless_shop::sale_line(s == slime_mould::mould::run::Sale::Store, held));
                    }
                } else {
                    let waves = format!("{held} wave{} held", if held == 1 { "" } else { "s" });
                    let line = if whole { format!("Carried on your endless game, {waves}: P to play") } else { format!("Carried on, {waves}, on a new build: the slime regrew, the next wave comes after a build phase. P to play") };
                    self.hud.alert(&line, None, theme::ACCENT);
                }
                Ok(true)
            }
            Err(e) => {
                eprintln!("larder-world: the saved endless game did not load ({e}); a new one starts");
                self.drop_endless();
                let seed = self.args.run.as_ref().map_or(1, |r| r.seed);
                let r = Run::endless(seed);
                self.run = Some(r.clone());
                self.args.run = Some(r);
                self.start()?;
                self.paused = false;
                self.hud.alert("Saved endless game unreadable: a new one starts", None, theme::WARN);
                Ok(true)
            }
        }
    }

    /// The board read onto the endless game `start` just landed: its first
    /// second played so the beacon stands (`Game::time_endless`), then
    /// `Game::restore_board`.
    fn land_board(&mut self, board: &str) -> Result<(), String> {
        let g = self.game.as_mut().ok_or("load: no endless game landed")?;
        g.finish_step();
        while g.endless.is_none() && g.time() < 5.0 {
            g.step();
        }
        g.restore_board(board)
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
        // the run's mid-planet save (the review 12-01). The endless game
        // keeps its own (`save_endless`).
        if self.args.run.as_ref().is_some_and(|r| r.endless) {
            if self.endless_on() {
                self.save_endless();
            }
            return;
        }
        let Some(p) = self.planet_file() else { return };
        if !self.planet_open() {
            self.drop_planet_here();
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
        if self.paused || self.in_menu() || !(self.planet_open() || self.endless_open()) {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        for r in [self.run.as_mut(), self.args.run.as_mut()].into_iter().flatten() {
            r.played += dt;
        }
        self.saves.auto += dt;
    }

    /// Removes `planet.sav`, if there is one.
    /// `drop_planet` only when the game on screen is the run's planet
    /// (`planet_tag`): leaving the gun range, a sandbox or a mission said
    /// nothing about the run's planet, and dropped its save (the review,
    /// 2026-12-02: a run left mid-planet, then the gun range's Main menu,
    /// Quit or Restart, and Back to the run landed the planet fresh).
    pub(super) fn drop_planet_here(&mut self) {
        if self.planet_tag().is_some() {
            self.drop_planet();
        }
    }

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
        // The Shots meter counts from here: its counters were taken on the
        // fresh game `start` built (the review, 2026-12-02: everything
        // before the save showed as Other kills in the first second).
        if self.run_tally.is_some() {
            self.run_tally = self.game.as_ref().map(slime_mould::mould::larder_world::tally::FightTally::new);
        }
        self.mission = mission;
        self.mission_sec = mission_sec;
        Ok(())
    }

    /// The tag a save in play gets, or None when there is nothing to
    /// save: the run's planet for the autosave (`planet_open`), and for F9
    /// any game under way (outside a run, the map and seed).
    fn save_tag(&self, why: SaveFor) -> Option<String> {
        match why {
            SaveFor::Auto => self.planet_tag().filter(|_| self.planet_open()).or_else(|| self.endless_tag().filter(|_| self.endless_open())),
            SaveFor::Note(_) => {
                self.game.as_ref().filter(|g| g.end.is_none())?;
                Some(self.planet_tag().or_else(|| self.endless_tag().filter(|_| self.endless_on())).unwrap_or_else(|| format!("{} seed {}", self.name, self.args.seed)))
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
    pub(super) fn save_due(&mut self) -> Option<Due> {
        let why = self.saves.want?;
        match self.save_tag(why) {
            Some(tag) => {
                // The layer another build reads goes with the autosave
                // (a few KB, written here).
                if why == SaveFor::Auto && self.endless_on() {
                    self.write_endless_text();
                }
                Some((why, tag, if self.endless_on() { self.endless_extra() } else { Vec::new() }))
            }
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
                SaveFor::Auto if self.endless_on() => self.endless_file(),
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
        // An autosave of a planet (or an endless game) that ended while it
        // was written.
        if why == SaveFor::Auto && !self.planet_open() && !self.endless_open() {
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
    pub(super) fn take<W: World + 'static>(&mut self, due: Option<Due>, g: &mut Game<W>, mission: &Option<Tracker>, mission_sec: u64) {
        let Some((why, tag, extra)) = due else { return };
        if g.in_flight() && self.waited < SAVE_WAIT {
            self.waited += 1;
            return;
        }
        let t0 = Instant::now();
        let later = g.save_later(&tag);
        let mut tail = bincode::serialize(&(mission, mission_sec)).unwrap_or_default();
        tail.extend_from_slice(&extra);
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
