//! **The gun range's box and stats panel** (the gun range overhaul,
//! 2026-12-01). The owner, 20:57Z: "I want to overhaul the actual gun range
//! where players can test out guns with different cards and it should show
//! live stats like histograms of dps, kills, bullet range, other metrics";
//! 20:59Z: "just a box with slime to kill". His 21:01Z "Agreed to all your
//! recommendations for now" took the design doc "Gun range overhaul:
//! design" (https://claude.ai/artifact/96jbSp2iX6Z4155JX7vn1b).
//!
//! A range round plays a box (`mould::range_box`) and this panel on the
//! right, about a third of the screen. It bends the HUD's 15% rule: the
//! range is not a fight, and the numbers are why you are there.
//!
//! - **Setup** (folds away): the target preset, the dummy, the slime, the
//!   ground and the toughness (as on planet 1 to 8, improvement D). A
//!   change starts the box again. The slime starts at the far end and the
//!   squad walks up to it (the owner, 12-03: "The slime should always
//!   start at the far end, we don't need an option"); the squad is the
//!   soldiers the player has, bought with the HUD's Buy soldier and kept
//!   by every new box (12-03: "the reset shouldn't get rid of all of
//!   them"). Until 12-03 a Distance row (10, 20, 35 cells) and a Squad
//!   row (1, 3, 6) set both.
//! - **DPS** (the owner, 12-03: "It doesn't show DPS, only kills. This all
//!   started with DPS"): the shop's unit, measured. A soldier's kills a
//!   second alive (from the first shot) against the plain starting rifle's
//!   in the same box, which is the shop's 10 (`Rifle`, a hidden fight run
//!   when the box changes); the shop's estimate for the gear beside it.
//!   This is how the shop's fitted dials were made (`dps::Cal`: kills a
//!   soldier-second against the plain rifle's on the same seed), so the
//!   two numbers mean the same thing. Rejected: the area a landed hit
//!   covers (the bare formula's unit, which counts a ring that grazed the
//!   slime whole, the error the fitted dials fix); kills times the blows a
//!   walker takes (no tie to the shop's 10).
//! - **Trial** (F5): the box again from the same start, 20 s, then it
//!   pauses on the result. **Pin** (F6) keeps the last result as A, drawn
//!   grey behind every chart. **Reset** (F7) starts the box again with no
//!   Trial. Tab is the game's fast forward (4x), H the armory, as before.
//!   (T, P and R were the doc's keys; the game already binds them: the
//!   turret, pause, rally.)
//! - **Trial x5** (F8, improvement A, the owner's pick 2026-12-02 01:30Z):
//!   the Trial on seeds 1 to 5 one after another at 4x, then the spread:
//!   low, middle and high kills a second and time to clear, for this gear
//!   and for a pinned A that was a x5 too. One box's luck is not the gun.
//! - **Stats**, all measured by `larder_world::tally::FightTally`, never
//!   worked out: kills a second, kills, shots, hit rate and health lost;
//!   kills a second over time, one band per fused shot; the seconds by
//!   their kills (the "histogram of DPS"); kills a hit; how far bullets
//!   flew and how they ended; kills by cause; slime at the squad; a row
//!   per fused shot; held casts, slept and flung walkers.

use super::*;
use slime_mould::mould::larder_world::tally::{self, Cause, FightTally, FlightEnd, CASTS, CAUSES, FLIGHT_BIN, FLIGHT_BINS, KILL_BINS};
use super::testfight::Fights;
use slime_mould::mould::range_box::{Ground as BoxGround, Preset, Spec};
use slime_mould::world::canvas::{Align, Rect, Weight};

/// A Trial's length, game seconds.
pub(super) const TRIAL: f32 = 20.0;
/// Seconds the over-time charts show while no Trial runs.
const WINDOW: usize = 30;
/// Trial x5's seeds: each box's scatter and the game's dice.
const SERIES: [u64; 5] = [1, 2, 3, 4, 5];

/// The shots' and causes' inks are the meter's (`world::ui::shots`), one
/// set for the panel and the Shots page (the review, 2026-12-02: strikes
/// were blue in the panel's cause bar and grey everywhere else): each fused
/// shot keeps its colour from the shop's gun row (the owner's pick B,
/// 2026-11-24), a cast's burst white-hot, fire ember, turrets steel.
use slime_mould::world::ui::{shot_ink as cast_ink, CAUSE_INKS};
const BURST_INK: Rgba = CAUSE_INKS[1];
const FIRE_INK: Rgba = CAUSE_INKS[2];
const TURRET_INK: Rgba = CAUSE_INKS[3];
const DEVICE_INK: Rgba = CAUSE_INKS[4];
/// The pinned A, everywhere.
const PIN_INK: Rgba = [150, 156, 164, 150];

type Rgba = [u8; 4];

fn cause_ink(c: Cause) -> Rgba {
    match c {
        Cause::Other => theme::FAINT,
        c => CAUSE_INKS[c as usize],
    }
}

fn end_ink(e: FlightEnd) -> Rgba {
    match e {
        FlightEnd::Hit => theme::GOOD,
        FlightEnd::Range => theme::MUTED,
        FlightEnd::Blocked => theme::WARN,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trial {
    Off,
    /// Asked for: the next box starts it.
    Asked,
    Running,
    /// Over, the game paused on its result.
    Done,
}

/// A click place on the panel.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Panel,
    Setup,
    Preset(Preset),
    Slime(Tier),
    Ground(BoxGround),
    /// The slime's toughness, as on planet 1 to 8 (`Spec::curve`).
    Curve(u8),
    Dummy,
    Fast,
    Trial,
    Series,
    Pin,
    Unpin,
    Reset,
    Armory,
    /// Back to the run's shop the range was opened from.
    Shop,
}

/// Why a Trial ended before its 20 seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Early {
    Cleared,
    SquadDown,
}

/// One seed of a Trial x5: what its Trial came to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OneSeed {
    /// Kills a second over the Trial.
    rate: f32,
    secs: f32,
    early: Option<Early>,
    /// Its box's seed and kills a soldier-second (its DPS against the
    /// plain rifle's on that seed).
    seed: u64,
    per_soldier: f32,
}

impl OneSeed {
    /// Time to clear as a sort key: a cleared box its seconds, one that
    /// stood the 20 s after every cleared one, a fallen squad last.
    fn clear_key(&self) -> f32 {
        match self.early {
            Some(Early::Cleared) => self.secs,
            None => TRIAL + 1.0,
            Some(Early::SquadDown) => TRIAL + 2.0,
        }
    }

    fn clear_words(&self) -> String {
        match self.early {
            Some(Early::Cleared) => format!("{:.1} s", self.secs),
            None => format!("{TRIAL:.0} s+"),
            Some(Early::SquadDown) => "down".into(),
        }
    }
}

/// A Trial x5's results, seed by seed (improvement A).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spread(Vec<OneSeed>);

impl Spread {
    /// Low, middle and high of `key` (the middle is the median seed).
    fn lmh(&self, key: impl Fn(&OneSeed) -> f32) -> Option<[OneSeed; 3]> {
        let mut v = self.0.clone();
        v.sort_by(|a, b| key(a).total_cmp(&key(b)));
        Some([*v.first()?, v[v.len() / 2], *v.last()?])
    }

    fn rates(&self) -> Option<[f32; 3]> {
        self.lmh(|s| s.rate).map(|v| v.map(|s| s.rate))
    }

    fn clears(&self) -> Option<[String; 3]> {
        self.lmh(OneSeed::clear_key).map(|v| v.map(|s| s.clear_words()))
    }

    fn cleared(&self) -> usize {
        self.0.iter().filter(|s| s.early == Some(Early::Cleared)).count()
    }

    /// Each seed's DPS against the plain rifle on that seed (`rifle`:
    /// seed to its kills a soldier-second); None until every seed's rifle
    /// is measured.
    fn dps(&self, rifle: &[(u64, Option<f32>)]) -> Option<Vec<f32>> {
        self.0.iter().map(|o| rifle.iter().find(|r| r.0 == o.seed).and_then(|r| r.1).map(|rr| dps_of(o.per_soldier, rr))).collect()
    }

    /// Low, middle and high DPS.
    fn dps_lmh(&self, rifle: &[(u64, Option<f32>)]) -> Option<[f32; 3]> {
        let mut v = self.dps(rifle)?;
        v.sort_by(f32::total_cmp);
        Some([*v.first()?, v[v.len() / 2], *v.last()?])
    }
}

/// A Trial x5 under way.
struct Series {
    done: Vec<OneSeed>,
    /// The box's and the game's seeds before it, and the speed.
    was: (u64, u64, bool),
}

/// A pinned result: its tally and what it was.
#[derive(Clone)]
pub(super) struct Pinned {
    tally: FightTally,
    /// Its box: the plain rifle A's DPS is against.
    spec: Spec,
    label: String,
    /// Its Trial x5's spread, when A was one.
    spread: Option<Spread>,
    /// How its Trial ended early, if it did: A's time to clear (or the
    /// squad's fall) sits beside the next Trial's (improvement B, the
    /// owner's pick 2026-12-02 01:30Z).
    early: Option<Early>,
}

/// The signed change from A's `a` to `b`, as the tiles print it: "+18%",
/// "-4%", "same", or "new" when A had none; and whether it is better,
/// worse or neither for a tile where `higher` is better (None: neutral).
fn versus(b: f64, a: f64, higher: Option<bool>) -> (String, Option<bool>) {
    if a.abs() < 1e-9 {
        return if b.abs() < 1e-9 { ("same".into(), None) } else { ("new".into(), higher) };
    }
    let d = 100.0 * (b - a) / a.abs();
    if d.abs() < 0.5 {
        return ("same".into(), None);
    }
    let words = if d.abs() >= 995.0 { format!("{:+.0}x", b / a) } else { format!("{d:+.0}%") };
    (words, higher.map(|h| h == (d > 0.0)))
}

pub(super) struct RangeBox {
    pub spec: Spec,
    pub tally: FightTally,
    pub pin: Option<Pinned>,
    pub trial: Trial,
    /// The Trial just ended: the window pauses on it (`range_frame`).
    pause_due: bool,
    /// The setup's switches are shown (else one line of it).
    setup_open: bool,
    /// The camera still has to frame the box beside the panel.
    fit_due: bool,
    hits: Vec<(Rect, Hit)>,
    pub panel: Rect,
    cursor: Option<(f32, f32)>,
    pressed: Vec<Button>,
    scroll: f32,
    status: String,
    status_secs: f32,
    /// How the Trial on screen ended early: the box cleared, or the squad
    /// down (the review, 2026-12-02: any end said "cleared", and a dead
    /// squad got no word while a Trial ran on with no shooter).
    early: Option<Early>,
    /// The squad's fall was told outside a Trial (once until it stands).
    down_told: bool,
    /// A Trial x5 under way, and the last one's spread (kept until the
    /// gear or the box changes).
    series: Option<Series>,
    pub spread: Option<Spread>,
    /// A seed of the x5 is over: the next box is due (`range_frame`).
    next_due: bool,
    /// The box on screen is a finished x5's last seed: its tiles and
    /// charts are that one box's, and the state line says so.
    last_seed: bool,
    /// The most soldiers this box has had, bought ones and fallen ones
    /// included: the next box lands this many (`army`).
    army: u32,
}

impl RangeBox {
    /// A new box `spec` on `g`, keeping `old`'s pin, setup fold and a Trial
    /// asked for (which this box starts).
    pub(super) fn restart<W: World>(old: Option<RangeBox>, spec: Spec, g: &Game<W>) -> RangeBox {
        let tally = FightTally::new(g);
        match old {
            Some(o) => RangeBox {
                spec,
                tally,
                pin: o.pin,
                trial: if o.trial == Trial::Asked { Trial::Running } else { Trial::Off },
                pause_due: false,
                setup_open: o.setup_open,
                // The x5's next seed is the same box to look at, and so is
                // one with more soldiers.
                fit_due: !o.spec.same_box(&spec) || o.fit_due,
                hits: Vec::new(),
                panel: o.panel,
                cursor: o.cursor,
                pressed: Vec::new(),
                scroll: o.scroll,
                status: o.status,
                status_secs: o.status_secs,
                early: None,
                down_told: false,
                series: o.series,
                spread: o.spread,
                next_due: false,
                last_seed: false,
                army: spec.squad,
            },
            None => RangeBox {
                spec,
                tally,
                pin: None,
                trial: Trial::Off,
                pause_due: false,
                setup_open: true,
                fit_due: true,
                hits: Vec::new(),
                panel: Rect::new(0.0, 0.0, 0.0, 0.0),
                cursor: None,
                pressed: Vec::new(),
                scroll: 0.0,
                status: String::new(),
                status_secs: 0.0,
                early: None,
                down_told: false,
                series: None,
                spread: None,
                next_due: false,
                last_seed: false,
                army: spec.squad,
            },
        }
    }

    /// The box the tally on screen counted: after a Trial x5, its last
    /// seed's (`spec` has gone back to the seed before it).
    fn shown_spec(&self) -> Spec {
        if self.last_seed {
            Spec { seed: SERIES[SERIES.len() - 1], ..self.spec }
        } else {
            self.spec
        }
    }

    /// The soldiers the next box lands: the most this one has had (at
    /// least one).
    pub(super) fn army(&self) -> u32 {
        self.army.max(1)
    }

    /// After every finished step: the tally takes it in, unless a Trial's
    /// result is up; a Trial ends at `TRIAL` seconds.
    pub(super) fn saw<W: World>(&mut self, g: &Game<W>) {
        self.army = self.army.max(g.army() as u32);
        if self.trial == Trial::Done {
            self.tally.rebase(g);
            return;
        }
        self.tally.observe(g);
        // A Trial ends at 20 s, or sooner when the squad kills the last of
        // the slime (the game ends on `MouldWiped`; its time is the result)
        // or the last soldier falls (the time it held).
        let down = !g.soldiers.iter().any(|s| s.alive);
        if self.trial == Trial::Running && (self.tally.secs >= TRIAL || g.end.is_some() || down) {
            self.trial = Trial::Done;
            self.pause_due = true;
            self.early = if self.tally.secs >= TRIAL {
                None
            } else if matches!(g.end, Some(slime_mould::mould::larder::End::MouldWiped(_))) {
                Some(Early::Cleared)
            } else if down {
                Some(Early::SquadDown)
            } else {
                None
            };
            // A seed of a Trial x5: the next one starts, no pause until
            // the fifth.
            if let Some(se) = self.series.as_mut() {
                se.done.push(OneSeed { rate: self.tally.mean_rate(), secs: self.tally.secs, early: self.early, seed: self.spec.seed, per_soldier: self.tally.per_soldier() });
                if se.done.len() < SERIES.len() {
                    self.pause_due = false;
                    self.next_due = true;
                } else {
                    self.spread = Some(Spread(se.done.clone()));
                    self.last_seed = true;
                }
            }
        }
        if !down {
            self.down_told = false;
        }
    }

    /// A Trial is running: the game refuses the player's orders
    /// (`Game::orders_held`; the review's pick C, 2026-12-02: a Trial
    /// compares like with like only when nobody steers either side).
    pub(super) fn holds_orders(&self) -> bool {
        self.trial == Trial::Running
    }

    /// The box is the one on screen again (not a new layout), so the
    /// camera stays where the player left it.
    pub(super) fn keeps_view(&self) -> bool {
        !self.fit_due
    }

    /// The Trial killed the whole box before its 20 s were up.
    fn cleared(&self) -> bool {
        self.early == Some(Early::Cleared)
    }

    fn say(&mut self, text: impl Into<String>) {
        self.status = text.into();
        self.status_secs = 6.0;
    }

    pub(super) fn over(&self, p: (f32, f32)) -> bool {
        self.panel.contains(p)
    }

    /// The box's words for a pin's label.
    fn label(&self) -> String {
        let s = &self.spec;
        format!("{}, {}, {}, {}, {}", setup_words(s), title(s.tier.name()), s.ground.name().to_lowercase(), tough_words(s.curve), soldiers(s.squad))
    }
}

/// The target, and a still dummy.
fn setup_words(s: &Spec) -> String {
    format!("{}{}", s.preset.name(), if s.dummy { " dummy" } else { "" })
}

/// A DPS as the shop prints one: whole from 10, a decimal below.
fn dps_words(d: f32) -> String {
    if d >= 9.95 {
        format!("{d:.0}")
    } else {
        format!("{d:.1}")
    }
}

fn soldiers(n: u32) -> String {
    format!("{n} soldier{}", if n == 1 { "" } else { "s" })
}

/// The toughness in words (as on that planet), with the blows a walker
/// takes there.
fn tough_words(curve: f32) -> String {
    let at = if (curve - curve.round()).abs() < 0.05 { format!("planet {:.0}", curve) } else { format!("planet {curve:.1}") };
    format!("{at} ({:.1} blows)", slime_mould::mould::run::blows(curve))
}

fn title(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// A count in few characters: 940, 9.4k, 94k.
fn short(v: f64) -> String {
    let a = v.abs();
    if a >= 99_500.0 {
        format!("{:.0}k", v / 1000.0)
    } else if a >= 9_950.0 {
        format!("{:.1}k", v / 1000.0)
    } else if a >= 99.5 || a == a.round() {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// What a cast slot is called on the panel and the meter: its payload, or
/// plain. Slot 0 is a bullet with no cast: "Plain shots" for a gun with no
/// cards (the loadout's words), else the cards it flies with ("Pierce"),
/// which carry no cast of their own (a film of Rifle + Pierce read "Plain
/// shots", 2026-12-02).
pub(super) fn cast_name(casts: &[rounds::Cast], cards: &[rounds::Card], c: usize) -> String {
    match c.checked_sub(1).and_then(|i| casts.get(i)) {
        Some(cast) if cast.payload != rounds::Card::Plain => format!("Shot {c}: {}", cast.payload.title()),
        Some(_) => format!("Shot {c}: plain"),
        None if cards.is_empty() => "Plain shots".into(),
        None => cards.iter().map(|k| k.title()).collect::<Vec<_>>().join(", "),
    }
}

/// Stacked bars across `r`: each column's parts bottom up, scaled to
/// `top`; `ghost` a grey line per column (the pinned A).
fn bars(c: &mut Canvas, r: Rect, cols: &[Vec<(f32, Rgba)>], ghost: &[Option<f32>], top: f32, u: f32) {
    c.rrect(r, 3.0 * u, [255, 255, 255, 10]);
    let n = cols.len().max(ghost.len()).max(1);
    let gap = if n > 24 { 1.0 * u } else { 2.0 * u };
    let w = ((r.w - gap * (n as f32 - 1.0)) / n as f32).max(1.0);
    let top = top.max(1e-6);
    for k in 0..n {
        let x = r.x + k as f32 * (w + gap);
        let mut y = r.bottom();
        if let Some(parts) = cols.get(k) {
            for &(v, ink) in parts {
                let h = (v / top).clamp(0.0, 1.0) * r.h;
                if h > 0.3 {
                    // A 1-unit gap between stacked parts (the dataviz spacer).
                    c.rrect(Rect::new(x, y - h, w, (h - 0.6 * u).max(0.6 * u)), 1.0 * u, ink);
                }
                y -= h;
            }
        }
        if let Some(Some(v)) = ghost.get(k) {
            let gy = r.bottom() - (v / top).clamp(0.0, 1.0) * r.h;
            c.rrect(Rect::new(x - 0.5 * u, gy - 1.0 * u, w + 1.0 * u, 2.0 * u), 1.0 * u, PIN_INK);
        }
    }
}

impl App {
    /// Once a frame: the status line ages, and a Trial just over pauses
    /// the round on its result.
    pub(super) fn range_frame(&mut self, dt: f32) {
        // The plain rifle's hidden fight for the DPS, a few ms a frame.
        if self.range_box.is_some() {
            self.rifle_work(RIFLE_BUDGET);
        }
        let Some(rb) = self.range_box.as_mut() else { return };
        rb.status_secs = (rb.status_secs - dt).max(0.0);
        if let Some(g) = self.game.as_mut() {
            g.orders_held = rb.holds_orders();
        }
        // A Trial x5's next seed.
        if rb.next_due {
            rb.next_due = false;
            let k = rb.series.as_ref().map_or(0, |se| se.done.len());
            let spec = Spec { seed: SERIES[k.min(SERIES.len() - 1)], ..rb.spec };
            self.args.seed = spec.seed;
            self.range_set(spec, true);
            if let Some(rb) = self.range_box.as_mut() {
                rb.say(format!("Trial x5: seed {} of {}", k + 1, SERIES.len()));
            }
            return;
        }
        // Its fifth: the seeds and the speed as they were, and the spread.
        if rb.pause_due && rb.series.as_ref().is_some_and(|se| se.done.len() >= SERIES.len()) {
            let words = rb.spread.as_ref().and_then(Spread::rates).map(|[l, m, h]| format!("Trial x5 done: kills a second {} / {} / {}, cleared {} of {}", short(f64::from(l)), short(f64::from(m)), short(f64::from(h)), rb.spread.as_ref().map_or(0, Spread::cleared), SERIES.len()));
            if let Some(seed) = self.series_stop() {
                if let Some(rb) = self.range_box.as_mut() {
                    rb.spec.seed = seed;
                }
            }
            let Some(rb) = self.range_box.as_mut() else { return };
            rb.pause_due = false;
            rb.say(words.unwrap_or_default() + ". F6 pins it as A");
            self.paused = true;
            return;
        }
        if rb.pause_due {
            rb.pause_due = false;
            match rb.early {
                Some(Early::Cleared) => rb.say(format!("Box cleared in {:.1} s. F6 pins it as A; F5 runs it again", rb.tally.secs)),
                Some(Early::SquadDown) => rb.say(format!("Squad down at {:.1} s. F6 pins it as A; F5 runs it again", rb.tally.secs)),
                None => rb.say("Trial done. F6 pins it as A; F5 runs it again"),
            }
            self.paused = true;
        }
        // The squad down outside a Trial: said once.
        let down = self.game.as_ref().is_some_and(|g| !g.soldiers.iter().any(|s| s.alive));
        if down && rb.trial == Trial::Off && !rb.down_told {
            rb.down_told = true;
            rb.say("Your squad is down: F7 lays a fresh box, B buys soldiers");
        }
        // Played on past a Trial's result: the numbers roll on.
        if rb.trial == Trial::Done && !self.paused {
            rb.trial = Trial::Off;
        }
        // The squad killed every walker: the game has ended (`MouldWiped`)
        // and would show its end card. The box fills again instead, as F7
        // does, once a Trial's result is off the screen.
        let ended = self.game.as_ref().and_then(|g| g.end.map(|e| (e, g.time())));
        if let Some((e, t)) = ended.filter(|_| rb.trial != Trial::Done) {
            if matches!(e, slime_mould::mould::larder::End::MouldWiped(_)) {
                rb.say(format!("Box cleared at {t:.0} s: a fresh one"));
            } else {
                rb.say(format!("The box ended at {t:.0} s: a fresh one"));
            }
            let spec = rb.spec;
            self.range_set(spec, false);
        }
    }

    /// A Trial x5 under way stops: the game's seed and the speed go back,
    /// and the box's seed to go back to is returned.
    fn series_stop(&mut self) -> Option<u64> {
        let se = self.range_box.as_mut()?.series.take()?;
        let (box_seed, game_seed, fast) = se.was;
        self.args.seed = game_seed;
        self.fast = fast;
        Some(box_seed)
    }

    /// The box again with `spec` (a switch changed, Reset or a Trial).
    /// Anything but a Trial stops a Trial x5.
    fn range_set(&mut self, mut spec: Spec, trial: bool) {
        if !trial {
            if let Some(seed) = self.series_stop() {
                spec.seed = seed;
            }
        }
        if let Some(rb) = self.range_box.as_mut() {
            rb.trial = if trial { Trial::Asked } else { Trial::Off };
        }
        self.args.range_box = Some(spec);
        self.paused = false;
        if let Err(e) = self.start() {
            eprintln!("larder-world: the range's box: {e}");
            if let Some(rb) = self.range_box.as_mut() {
                rb.say(format!("The box did not start: {e}"));
            }
        }
    }

    /// The gear changed (the armory closed): a fresh box on it, the pin
    /// kept, and a word of what the squad now carries. With A pinned the
    /// new gear's Trial runs by itself, a x5 when A was one (the review's
    /// pick C, 2026-12-02: one step from the armory to the comparison).
    pub(super) fn range_fresh(&mut self, mut spec: Spec) {
        if let Some(seed) = self.series_stop() {
            spec.seed = seed;
        }
        // The spread was the old gear's.
        let against = self.range_box.as_mut().and_then(|rb| {
            rb.spread = None;
            rb.spec = spec;
            rb.pin.as_ref().map(|p| p.spread.is_some())
        });
        match against {
            Some(true) => self.range_series(),
            Some(false) => self.range_set(spec, true),
            None => self.range_set(spec, false),
        }
        let what = self.range.as_ref().map(|r| {
            let cards: Vec<String> = r.squad_cards().iter().map(|c| c.title()).collect();
            let gun = draw::capital(&r.armed().title());
            if cards.is_empty() { format!("{gun}, no cards: plain shots") } else { format!("{gun}: {}", cards.join(", ")) }
        });
        if let (Some(rb), Some(w)) = (self.range_box.as_mut(), what) {
            rb.say(match against {
                Some(true) => format!("{w}, against A: a Trial x5 by itself, orders held"),
                Some(false) => format!("{w}, against A: a Trial by itself, orders held"),
                None => format!("New gear, a fresh box. {w}"),
            });
        }
    }

    /// The gear changed (the armory closed): the numbers start again.
    pub(super) fn range_rearmed(&mut self) {
        if let (Some(rb), Some(g)) = (self.range_box.as_mut(), self.game.as_ref()) {
            rb.tally = FightTally::new(g);
            rb.trial = Trial::Off;
        }
    }

    fn range_click(&mut self, hit: Hit) {
        let Some(rb) = self.range_box.as_mut() else { return };
        let mut spec = rb.spec;
        // A new box: the spread was the old one's.
        if matches!(hit, Hit::Preset(_) | Hit::Slime(_) | Hit::Ground(_) | Hit::Curve(_) | Hit::Dummy) {
            rb.spread = None;
        }
        match hit {
            Hit::Panel => return,
            Hit::Setup => {
                rb.setup_open = !rb.setup_open;
                return;
            }
            Hit::Preset(p) => spec.preset = p,
            Hit::Slime(t) => spec.tier = t,
            Hit::Ground(g) => spec.ground = g,
            Hit::Curve(k) => spec.curve = f32::from(k),
            Hit::Dummy => spec.dummy = !spec.dummy,
            Hit::Fast => {
                self.fast = !self.fast;
                return;
            }
            Hit::Trial => return self.range_trial(),
            Hit::Series => return self.range_series(),
            Hit::Pin => return self.range_pin(),
            Hit::Unpin => {
                rb.pin = None;
                rb.say("A taken off");
                return;
            }
            Hit::Reset => {}
            Hit::Armory => return self.open_armory(),
            Hit::Shop => {
                if let Err(e) = self.close_shop_range() {
                    eprintln!("larder-world: back to the shop: {e}");
                }
                return;
            }
        }
        self.range_set(spec, false);
    }

    pub(super) fn range_trial(&mut self) {
        let Some(mut spec) = self.range_box.as_ref().map(|rb| rb.spec) else { return };
        if let Some(seed) = self.series_stop() {
            spec.seed = seed;
        }
        self.range_set(spec, true);
        if let Some(rb) = self.range_box.as_mut() {
            rb.say(format!("Trial: {TRIAL:.0} s from the box's start"));
        }
    }

    /// Trial x5 (F8): the Trial on each of `SERIES` at 4x, then the
    /// spread. Again while one runs stops it.
    pub(super) fn range_series(&mut self) {
        let Some(spec) = self.range_box.as_ref().map(|rb| rb.spec) else { return };
        if let Some(seed) = self.series_stop() {
            return self.range_set(Spec { seed, ..spec }, false);
        }
        let was = (spec.seed, self.args.seed, self.fast);
        if let Some(rb) = self.range_box.as_mut() {
            rb.series = Some(Series { done: Vec::new(), was });
            rb.spread = None;
        }
        // 100 game seconds: at 4x, 25 s.
        self.fast = true;
        self.args.seed = SERIES[0];
        self.range_set(Spec { seed: SERIES[0], ..spec }, true);
        if let Some(rb) = self.range_box.as_mut() {
            rb.say(format!("Trial x5: the box on seeds 1 to {}, {TRIAL:.0} s each at 4x; F8 again stops it", SERIES.len()));
        }
    }

    pub(super) fn range_pin(&mut self) {
        let gun = self.game.as_ref().map(|g| g.gun(0).title()).unwrap_or_default();
        // A names its cards too (the review, 2026-12-02: "A" could not
        // say which card set it was).
        let cards: Vec<String> = self.range.as_ref().map(|r| r.squad_cards().iter().map(|c| c.title()).collect()).unwrap_or_default();
        let Some(rb) = self.range_box.as_mut() else { return };
        if rb.tally.secs < 1.0 {
            rb.say("Nothing to pin yet");
            return;
        }
        let gear = if cards.is_empty() { draw::capital(&gun) } else { format!("{} + {}", draw::capital(&gun), cards.join(", ")) };
        let label = format!("{gear}; {}", rb.label());
        let early = if rb.trial == Trial::Done { rb.early } else { None };
        // A Trial x5's spread goes with it (kept until the gear changes).
        let spread = rb.spread.clone().filter(|_| rb.series.is_none());
        rb.pin = Some(Pinned { tally: rb.tally.clone(), spec: rb.shown_spec(), label, early, spread });
        rb.say(if rb.trial == Trial::Done { "Pinned as A" } else { "Pinned as A (a running count; a Trial compares like with like)" });
    }

    /// F5 Trial, F6 Pin, F7 Reset. True if the range took the key.
    pub(super) fn range_key(&mut self, code: KeyCode) -> bool {
        // Not under the pause menu (the review, 2026-12-02: F5 restarted
        // the box and ran a Trial hidden behind it).
        if self.range_box.is_none() || self.armory || self.hud.menu_open() {
            return false;
        }
        match code {
            KeyCode::F5 => self.range_trial(),
            KeyCode::F8 => self.range_series(),
            KeyCode::F6 => self.range_pin(),
            KeyCode::F7 => self.range_click(Hit::Reset),
            _ => return false,
        }
        true
    }

    /// A click on the panel. True if the range took it.
    pub(super) fn range_button(&mut self, b: Button, down: bool) -> bool {
        let Some(rb) = self.range_box.as_mut() else { return false };
        if !down {
            return rb.pressed.iter().position(|&x| x == b).map(|i| rb.pressed.swap_remove(i)).is_some();
        }
        let Some(p) = rb.cursor.filter(|&p| rb.over(p)) else { return false };
        rb.pressed.push(b);
        let hit = rb.hits.iter().rev().find(|(r, _)| r.contains(p)).map(|(_, h)| *h);
        if let (Button::Left, Some(h)) = (b, hit) {
            self.range_click(h);
        }
        true
    }

    /// The cursor moved. True over the panel (the world sees no cursor).
    pub(super) fn range_moved(&mut self, at: Option<(f32, f32)>) -> bool {
        let Some(rb) = self.range_box.as_mut() else { return false };
        rb.cursor = at;
        at.is_some_and(|p| rb.over(p))
    }

    /// The wheel over the panel scrolls it.
    pub(super) fn range_wheel(&mut self, notches: i32) -> bool {
        let Some(rb) = self.range_box.as_mut() else { return false };
        if !rb.cursor.is_some_and(|p| rb.over(p)) {
            return false;
        }
        rb.scroll = (rb.scroll - notches as f32 * 60.0).max(0.0);
        true
    }

    /// The panel, over the HUD.
    pub(super) fn range_draw(&mut self, c: &mut Canvas) {
        let menu = self.hud.menu_open() || self.armory;
        let (top, bottom) = (self.hud.top, self.hud.bottom);
        let fast = self.fast;
        let paused = self.paused;
        let from_shop = self.armory_from_shop();
        // The DPS's measures (12-03): the plain rifle's kills a
        // soldier-second in this box, A's and each x5 seed's, and the
        // shop's estimate for the gear.
        let Some((spec_now, shown)) = self.range_box.as_ref().map(|rb| (rb.spec, rb.shown_spec())) else { return };
        let rifle = self.rifle_rate(&shown);
        let measuring = self.rifle_measuring(&shown);
        let shop_est = self.shop_dps();
        let pin_spec = self.range_box.as_ref().and_then(|rb| rb.pin.as_ref()).map(|p| p.spec);
        let a_rifle = pin_spec.and_then(|p| self.rifle_rate(&p));
        let mine_seeds: Vec<(u64, Option<f32>)> = SERIES.iter().map(|&seed| (seed, self.rifle_rate(&Spec { seed, ..spec_now }))).collect();
        let a_seeds: Vec<(u64, Option<f32>)> = pin_spec.map_or(Vec::new(), |p| SERIES.iter().map(|&seed| (seed, self.rifle_rate(&Spec { seed, ..p }))).collect());
        let Some(g) = self.game.as_ref() else { return };
        let casts = g.rounds.casts_of(g, 0);
        let cards = g.rounds.cards_of(g, 0);
        let gun = g.gun(0).title();
        let Some(rb) = self.range_box.as_mut() else { return };
        rb.hits.clear();
        let u = c.ui.px(c.screen);
        let (sw, sh) = (c.screen.0 as f32, c.screen.1 as f32);
        let w = (430.0 * u).min(sw * 0.38);
        let pad = 10.0 * u;
        if menu {
            rb.panel = Rect::new(0.0, 0.0, 0.0, 0.0);
            return;
        }
        // The box framed in the screen left of the panel.
        self.camera.set_right(w + 2.0 * pad);
        if rb.fit_due {
            rb.fit_due = false;
            let z = self.camera.fit();
            self.camera.zoom_to(z * 0.96, self.camera.to_screen(self.camera.centre()));
            let (ww, wh) = self.camera.world;
            self.camera.centre_on((ww / 2.0, wh / 2.0));
        }
        let x = sw - w - pad;
        let y = top + pad;
        let h = (bottom.min(sh) - pad - y).max(240.0 * u);
        let panel = Rect::new(x, y, w, h);
        rb.panel = panel;
        c.shadow(panel, 10.0 * u, 14.0 * u, 4.0 * u, theme::SHADOW);
        c.panel(panel, 10.0 * u, theme::PANEL_TOP, theme::PANEL_BOTTOM, 1.0, theme::EDGE);
        rb.hits.push((panel, Hit::Panel));
        let inner = x + 12.0 * u;
        let iw = w - 24.0 * u;
        let hover = |r: Rect| rb.cursor.is_some_and(|p| r.contains(p));
        // Everything below the title scrolls; a block wholly outside the
        // panel is not drawn.
        let clip = (y + 34.0 * u, y + h - 8.0 * u);
        let mut yy = y + 24.0 * u;
        c.text(Weight::SemiBold, 17.0 * u, (inner, yy), Align::Left, if from_shop { "Gun range: the shop's offers" } else { "Gun range" }, theme::TEXT);
        c.text_fit(Weight::Medium, 12.0 * u, (x + w - 12.0 * u, yy), Align::Right, &draw::capital(&gun), iw * 0.6, theme::MUTED);
        yy += 14.0 * u - rb.scroll;
        let shows = |top: f32, h: f32| top >= clip.0 - 0.5 && top + h <= clip.1 + 0.5;
        // A row of pills: (words, hit, on).
        let pills = |c: &mut Canvas, hits: &mut Vec<(Rect, Hit)>, yy: &mut f32, label: &str, row: &[(String, Hit, bool)], cursor: Option<(f32, f32)>| {
            let rh = 24.0 * u;
            let lw = 62.0 * u;
            if shows(*yy, rh) {
                c.text(Weight::Medium, 11.5 * u, (inner, *yy + 16.0 * u), Align::Left, label, theme::MUTED);
                let pw = (iw - lw) / row.len().max(1) as f32;
                for (k, (words, hit, on)) in row.iter().enumerate() {
                    let r = Rect::new(inner + lw + k as f32 * pw, *yy + 2.0 * u, pw - 3.0 * u, rh - 4.0 * u);
                    let hov = cursor.is_some_and(|p| r.contains(p));
                    let (a, b) = if *on { ([60, 96, 132, 255], [40, 66, 92, 255]) } else if hov { (theme::BUTTON_HOVER_TOP, theme::BUTTON_HOVER_BOTTOM) } else { (theme::BUTTON_TOP, theme::BUTTON_BOTTOM) };
                    c.panel(r, 5.0 * u, a, b, 1.0, theme::EDGE);
                    c.text_fit(Weight::SemiBold, 11.5 * u, (r.x + r.w / 2.0, r.y + 13.5 * u), Align::Centre, words, r.w - 4.0 * u, if *on { theme::TEXT } else { theme::MUTED });
                    hits.push((r, *hit));
                }
            }
            *yy += rh;
        };
        // The setup: one line folded, the switches open.
        let s = rb.spec;
        let head = Rect::new(inner, yy, iw, 22.0 * u);
        if shows(yy, head.h) {
            let line = format!("{} {} at the far end, {}, {}, {}, {}", if rb.setup_open { "-" } else { "+" }, setup_words(&s), title(s.tier.name()), s.ground.name().to_lowercase(), soldiers(s.squad), tough_words(s.curve));
            c.text_fit(Weight::SemiBold, 12.5 * u, (inner, yy + 15.0 * u), Align::Left, &line, iw, if hover(head) { theme::TEXT } else { theme::ACCENT });
            rb.hits.push((head, Hit::Setup));
        }
        yy += 24.0 * u;
        let cursor = rb.cursor;
        if rb.setup_open {
            // The slime at the far end, the squad walking up to it: no
            // distance to pick, and the soldiers are the HUD's to buy
            // (the owner, 12-03). The still dummy sits with the targets.
            let mut row: Vec<_> = Preset::ALL.iter().map(|&p| (p.name().to_string(), Hit::Preset(p), s.preset == p)).collect();
            row.push(("Dummy".into(), Hit::Dummy, s.dummy));
            pills(c, &mut rb.hits, &mut yy, "Target", &row, cursor);
            let tiers: Vec<_> = Tier::ALL.iter().map(|&t| (title(t.name()), Hit::Slime(t), s.tier == t)).collect();
            pills(c, &mut rb.hits, &mut yy, "Slime", &tiers[..4], cursor);
            pills(c, &mut rb.hits, &mut yy, "", &tiers[4..], cursor);
            let row: Vec<_> = BoxGround::ALL.iter().map(|&gr| (gr.name().to_string(), Hit::Ground(gr), s.ground == gr)).collect();
            pills(c, &mut rb.hits, &mut yy, "Ground", &row, cursor);
            // The slime as tough as on planet 1 to 8 (improvement D, the
            // owner's pick 2026-12-02): its blows, hunt and bite by the
            // run's curve. A shop's box opens on the planet ahead's.
            let row: Vec<_> = (1..=8u8).map(|k| (format!("{k}"), Hit::Curve(k), (s.curve - f32::from(k)).abs() < 0.5)).collect();
            pills(c, &mut rb.hits, &mut yy, "Toughness", &row, cursor);
            yy += 4.0 * u;
        }
        // The buttons.
        let series_at = rb.series.as_ref().map(|se| se.done.len() + 1);
        let trial_on = matches!(rb.trial, Trial::Running) && series_at.is_none();
        let row = [
            (if trial_on { format!("Trial {:.0} s", (TRIAL - rb.tally.secs).max(0.0)) } else { "Trial (F5)".into() }, Hit::Trial, trial_on),
            (series_at.map_or("x5 (F8)".into(), |k| format!("x5: {k} of {}", SERIES.len())), Hit::Series, series_at.is_some()),
            (if rb.pin.is_some() { "Pin again (F6)".into() } else { "Pin as A (F6)".into() }, Hit::Pin, false),
            ("Reset (F7)".to_string(), Hit::Reset, false),
            ((if fast { "4x (Tab)" } else { "1x (Tab)" }).to_string(), Hit::Fast, fast),
            ("Armory (H)".to_string(), Hit::Armory, false),
        ];
        // From a run's shop, the way back to it (the armory's Back to the
        // shop too).
        let shop = [("Shop".to_string(), Hit::Shop, false)];
        let row: Vec<_> = row.into_iter().chain(shop.into_iter().filter(|_| from_shop)).collect();
        let bh = 26.0 * u;
        if shows(yy, bh) {
            let bw = iw / row.len() as f32;
            for (k, (words, hit, on)) in row.iter().enumerate() {
                let r = Rect::new(inner + k as f32 * bw, yy, bw - 3.0 * u, bh - 2.0 * u);
                let (a, b) = if *on { ([60, 96, 132, 255], [40, 66, 92, 255]) } else if hover(r) { (theme::BUTTON_HOVER_TOP, theme::BUTTON_HOVER_BOTTOM) } else { (theme::BUTTON_TOP, theme::BUTTON_BOTTOM) };
                c.panel(r, 6.0 * u, a, b, 1.0, theme::EDGE);
                c.text_fit(Weight::SemiBold, 11.0 * u, (r.x + r.w / 2.0, r.y + 15.5 * u), Align::Centre, words, r.w - 4.0 * u, theme::TEXT);
                rb.hits.push((r, *hit));
            }
        }
        yy += bh + 4.0 * u;
        // What is on show: live, a Trial, its result; and A.
        let t = &rb.tally;
        let a = rb.pin.as_ref().map(|p| &p.tally);
        // A's time to clear beside this one's (improvement B, 12-02): how
        // much faster, or that only one of them cleared the box.
        let a_end = rb.pin.as_ref().map(|p| (p.early, p.tally.secs));
        let plays = if paused { " (P plays on)" } else { "" };
        let state = match rb.trial {
            Trial::Running if series_at.is_some() => format!("Trial x5: seed {} of {}, {:.0} of {TRIAL:.0} s, orders held", series_at.unwrap_or(1), SERIES.len(), t.secs.min(TRIAL)),
            Trial::Running => format!("Trial: {:.0} of {TRIAL:.0} s, orders held", t.secs.min(TRIAL)),
            Trial::Done if rb.cleared() => {
                let vs = match a_end {
                    Some((Some(Early::Cleared), s)) => {
                        let d = 100.0 * (s - t.secs) / s.max(0.1);
                        if d.abs() < 0.5 { ", as fast as A".into() } else if d > 0.0 { format!(", {d:.0}% faster than A") } else { format!(", {:.0}% slower than A", -d) }
                    }
                    Some((Some(Early::SquadDown), _)) => "; A's squad fell".into(),
                    Some((None, _)) => "; A did not".into(),
                    None => String::new(),
                };
                format!("{}: cleared in {:.1} s{vs}{plays}", if rb.last_seed { "Seed 5 of 5" } else { "Trial" }, t.secs)
            }
            Trial::Done => {
                let which = if rb.last_seed { "Seed 5 of 5" } else { "Trial" };
                let head = if rb.early == Some(Early::SquadDown) { format!("{which}: squad down at {:.1} s", t.secs) } else { format!("{which}, {TRIAL:.0} s") };
                let vs = match a_end {
                    Some((Some(Early::Cleared), s)) => format!("; A cleared in {s:.1} s"),
                    _ => String::new(),
                };
                format!("{head}{vs}{plays}")
            }
            _ => format!("Live, {:.0} s since the box started", t.secs),
        };
        if shows(yy, 18.0 * u) {
            c.text_fit(Weight::Medium, 11.5 * u, (inner, yy + 13.0 * u), Align::Left, &state, iw * 0.55, theme::MUTED);
            if let Some(p) = rb.pin.as_ref() {
                let r = Rect::new(inner + iw * 0.56, yy, iw * 0.44, 18.0 * u);
                c.rrect(Rect::new(r.x, r.y + 5.0 * u, 10.0 * u, 3.0 * u), 1.0 * u, PIN_INK);
                // How A ended first: the label (gear, box) runs long and is cut.
                let how = match (&p.spread, p.early) {
                    (Some(sp), _) => format!(" x5, cleared {} of {}", sp.cleared(), sp.0.len()),
                    (None, Some(Early::Cleared)) => format!(", cleared in {:.1} s", p.tally.secs),
                    (None, Some(Early::SquadDown)) => format!(", squad down at {:.1} s", p.tally.secs),
                    (None, None) => String::new(),
                };
                c.text_fit(Weight::Medium, 11.0 * u, (r.x + 14.0 * u, yy + 13.0 * u), Align::Left, &format!("A{how}: {}", p.label), r.w - 30.0 * u, theme::MUTED);
                c.text(Weight::SemiBold, 11.0 * u, (r.right(), yy + 13.0 * u), Align::Right, "x", if hover(r) { theme::TEXT } else { theme::FAINT });
                rb.hits.push((Rect::new(r.right() - 14.0 * u, r.y, 14.0 * u, r.h), Hit::Unpin));
            }
        }
        yy += 20.0 * u;
        // The DPS (the owner, 12-03: "It doesn't show DPS, only kills"):
        // a soldier's, in the shop's unit, measured against the plain
        // rifle in this box (the shop's 10); the shop's estimate beside.
        // Live, the last 5 seconds; in a Trial, from its first shot.
        let n_mid = if rb.trial == Trial::Running { t.seconds.len() } else { 0 };
        let mine_dps = rifle.filter(|_| t.first_shot.is_some()).map(|rr| dps_of(if rb.trial == Trial::Off { t.per_soldier_last(5) } else { t.per_soldier() }, rr));
        let a_dps = a.zip(a_rifle).filter(|(a, _)| a.first_shot.is_some()).map(|(a, rr)| dps_of(if n_mid > 0 { a.per_soldier_first(n_mid) } else { a.per_soldier() }, rr));
        let dh = 46.0 * u;
        if shows(yy, dh) {
            let r = Rect::new(inner, yy, iw, dh - 5.0 * u);
            c.rrect(r, 6.0 * u, [255, 255, 255, 18]);
            let lw = iw * 0.40;
            let name = if rb.trial == Trial::Off { "DPS a soldier, last 5 s" } else { "DPS a soldier" };
            c.text_fit(Weight::Medium, 10.0 * u, (r.x + 8.0 * u, r.y + 13.0 * u), Align::Left, name, lw - 10.0 * u, theme::MUTED);
            let v = match mine_dps {
                Some(d) => dps_words(d),
                None if t.first_shot.is_none() => "-".into(),
                None => "...".into(),
            };
            c.text(Weight::SemiBold, 21.0 * u, (r.x + 8.0 * u, r.y + 35.0 * u), Align::Left, &v, theme::TEXT);
            let vw = c.atlas.measure(Weight::SemiBold, 21.0 * u, &v);
            if let (Some(b), Some(a)) = (mine_dps, a_dps) {
                let (words, better) = versus(f64::from(b), f64::from(a), Some(true));
                let ink = match better {
                    Some(true) => theme::GOOD,
                    Some(false) => theme::BAD,
                    None => theme::MUTED,
                };
                c.text_fit(Weight::SemiBold, 11.0 * u, (r.x + 14.0 * u + vw, r.y + 34.0 * u), Align::Left, &words, lw - vw - 20.0 * u, ink);
            }
            let rx = r.x + lw;
            let rw = r.w - lw - 8.0 * u;
            let est = shop_est.map_or("Shop's estimate: none".to_string(), |d| match d.close {
                Some(cl) => format!("Shop's estimate {} standing, {} walking in", dps_words(d.stand), dps_words(cl)),
                None => format!("Shop's estimate {}", dps_words(d.stand)),
            });
            c.text_fit(Weight::Medium, 10.5 * u, (rx, r.y + 15.0 * u), Align::Left, &est, rw, theme::MUTED);
            let base = if rifle.is_none() && measuring {
                "Measuring the plain rifle in this box".to_string()
            } else if rifle.is_none() {
                "The plain rifle never fired in this box".to_string()
            } else {
                format!("{} is the plain rifle in this box", dps_words(Rifle::dps()))
            };
            let line = match a_dps {
                Some(d) => format!("A {}  \u{b7}  {base}", dps_words(d)),
                None => base,
            };
            c.text_fit(Weight::Medium, 10.0 * u, (rx, r.y + 31.0 * u), Align::Left, &line, rw, theme::FAINT);
        }
        yy += dh;
        // Headline tiles.
        let rate = |t: &FightTally| if rb.trial == Trial::Off { t.rate(5) } else { t.mean_rate() };
        let hit_rate = |t: &FightTally| tally::hits_each(t.hits(), t.fired());
        let hits_each = |t: &FightTally| f64::from(t.hits()) / f64::from(t.fired().max(1));
        // (name, the value, A's as printed, the change from A, which way
        // is better: improvement B, a signed difference on each tile).
        let tile = |name: &'static str, v: String, num: f64, av: Option<(String, f64)>, higher: Option<bool>| {
            let vs = av.as_ref().map(|(_, n)| versus(num, *n, higher));
            (name, v, av.map(|(w, _)| w), vs)
        };
        // Mid-Trial, the running counts meet A's at the same second (its
        // first n whole seconds): against A's whole Trial, kills 5 s in
        // read -14% in red for gear that went on to clear the box.
        let n = if rb.trial == Trial::Running { t.seconds.len() } else { 0 };
        let upto = |x: &FightTally, f: fn(&tally::Second) -> f64| x.seconds.iter().take(n).map(f).sum::<f64>();
        let kills_of = |s: &tally::Second| f64::from(s.total());
        let fired_of = |s: &tally::Second| f64::from(s.fired);
        let hurt_of = |s: &tally::Second| f64::from(s.hp_lost);
        // (B's number to compare, A's printed and its number.)
        let count = |b_all: f64, a_all: fn(&FightTally) -> f64, f: fn(&tally::Second) -> f64| -> (f64, Option<(String, f64)>) {
            match a {
                Some(a) if n > 0 => (upto(t, f), Some((format!("{} ({n} s)", short(upto(a, f))), upto(a, f)))),
                Some(a) => (b_all, Some((short(a_all(a)), a_all(a)))),
                None => (b_all, None),
            }
        };
        let a_rate = a.map(|a| {
            let r = if n > 0 { upto(a, kills_of) / n.min(a.seconds.len()).max(1) as f64 } else { f64::from(a.mean_rate()) };
            (short(r), r)
        });
        let (kb, ka) = count(t.total() as f64, |a| a.total() as f64, kills_of);
        let (fb, fa) = count(f64::from(t.fired()), |a| f64::from(a.fired()), fired_of);
        let (hb, ha) = count(f64::from(t.hp_lost), |a| f64::from(a.hp_lost), hurt_of);
        let tiles = [
            // Outside a Trial the last 5 seconds, so say so: A's is always
            // its Trial's whole mean (the review, 2026-12-02).
            tile(if rb.trial == Trial::Off { "Kills a second, last 5 s" } else { "Kills a second" }, short(f64::from(rate(t))), f64::from(rate(t)), a_rate, Some(true)),
            tile("Kills", short(t.total() as f64), kb, ka, Some(true)),
            tile("Shots", short(f64::from(t.fired())), fb, fa, None),
            // Neutral, as shots are: a blast hits less a shot and kills
            // more, a pierce the other way round (the 12-02 film, Rifle
            // against Standard blast: 0.45 hits a shot, -54%, and +123%
            // kills a second).
            tile("Hits a shot", hit_rate(t), hits_each(t), a.map(|a| (hit_rate(a), hits_each(a))), None),
            tile("Health lost", short(f64::from(t.hp_lost)), hb, ha, Some(false)),
        ];
        let th = 50.0 * u;
        if shows(yy, th) {
            let tw = iw / tiles.len() as f32;
            for (k, (name, v, av, vs)) in tiles.iter().enumerate() {
                let r = Rect::new(inner + k as f32 * tw, yy, tw - 4.0 * u, th - 4.0 * u);
                c.rrect(r, 6.0 * u, [255, 255, 255, 14]);
                c.text_fit(Weight::Medium, 10.0 * u, (r.x + 6.0 * u, r.y + 13.0 * u), Align::Left, name, r.w - 8.0 * u, theme::MUTED);
                let room = if vs.is_some() { r.w * 0.56 } else { r.w - 8.0 * u };
                c.text_fit(Weight::SemiBold, 17.0 * u, (r.x + 6.0 * u, r.y + 32.0 * u), Align::Left, v, room, theme::TEXT);
                // The change from A, green where it is better for the
                // squad, red where worse, grey for neither (shots).
                if let Some((words, better)) = vs {
                    let ink = match better {
                        Some(true) => theme::GOOD,
                        Some(false) => theme::BAD,
                        None => theme::MUTED,
                    };
                    c.text_fit(Weight::SemiBold, 11.0 * u, (r.right() - 5.0 * u, r.y + 31.0 * u), Align::Right, words, r.w * 0.42, ink);
                }
                if let Some(av) = av {
                    c.text_fit(Weight::Medium, 10.0 * u, (r.x + 6.0 * u, r.y + 43.0 * u), Align::Left, &format!("A {av}"), r.w - 8.0 * u, theme::FAINT);
                }
            }
        }
        yy += th + 4.0 * u;
        // The spread over seeds 1 to 5 (improvement A): the x5 under way
        // or done, and A's if A was one. Low, middle and high kills a
        // second and time to clear, and every seed's kills a second as a
        // dot on one line, this gear above A.
        let running = rb.series.as_ref().map(|se| Spread(se.done.clone()));
        let mine = running.as_ref().or(rb.spread.as_ref()).filter(|sp| !sp.0.is_empty());
        let theirs = rb.pin.as_ref().and_then(|p| p.spread.as_ref());
        if mine.is_some() || theirs.is_some() || running.is_some() {
            let rh = 15.0 * u;
            let all = 16.0 * u + 3.0 * rh + if theirs.is_some() { 3.0 * 11.0 * u } else { 0.0 } + 30.0 * u;
            if shows(yy, all) {
                let cols = [0.0, 0.40, 0.60, 0.80];
                let head = match (&running, mine) {
                    (Some(sp), _) => format!("Trial x5, {} of {} seeds", sp.0.len(), SERIES.len()),
                    (None, Some(sp)) => format!("Over seeds 1 to {}: cleared {} of {}", SERIES.len(), sp.cleared(), sp.0.len()),
                    (None, None) => "This gear: no Trial x5 yet (F8)".into(),
                };
                c.text_fit(Weight::SemiBold, 12.0 * u, (inner, yy + 12.0 * u), Align::Left, &head, iw * 0.4 - 4.0 * u, theme::TEXT);
                for (k, w) in ["Low", "Middle", "High"].iter().enumerate() {
                    c.text(Weight::Medium, 10.0 * u, (inner + cols[k + 1] * iw, yy + 12.0 * u), Align::Left, w, theme::MUTED);
                }
                let mut ry = yy + 16.0 * u;
                // DPS a soldier first (12-03), each seed against the plain
                // rifle on that seed: "..." until those are measured.
                let dps_row = |sp: Option<&Spread>, rifle: &[(u64, Option<f32>)]| sp.map(|sp| sp.dps_lmh(rifle).map_or_else(|| ["...".to_string(), "...".to_string(), "...".to_string()], |v| v.map(dps_words)));
                let rows = [
                    ("DPS a soldier", dps_row(mine, &mine_seeds), dps_row(theirs, &a_seeds)),
                    ("Kills a second", mine.and_then(Spread::rates).map(|v| v.map(|x| short(f64::from(x)))), theirs.and_then(Spread::rates).map(|v| v.map(|x| short(f64::from(x))))),
                    ("Time to clear", mine.and_then(Spread::clears), theirs.and_then(Spread::clears)),
                ];
                for (name, v, av) in &rows {
                    c.text(Weight::Medium, 10.5 * u, (inner, ry + 11.0 * u), Align::Left, name, theme::MUTED);
                    for k in 0..3 {
                        let x0 = inner + cols[k + 1] * iw;
                        let w = v.as_ref().map_or("-", |v| v[k].as_str());
                        c.text_fit(Weight::SemiBold, 12.0 * u, (x0, ry + 11.5 * u), Align::Left, w, 0.2 * iw - 4.0 * u, theme::TEXT);
                        if let Some(av) = av {
                            c.text_fit(Weight::Medium, 10.0 * u, (x0, ry + rh + 8.0 * u), Align::Left, &format!("A {}", av[k]), 0.2 * iw - 4.0 * u, theme::FAINT);
                        }
                    }
                    ry += rh + if av.is_some() { 11.0 * u } else { 0.0 };
                }
                // Every seed's DPS (its kills a second until each seed's
                // rifle is in): this gear's dots above A's.
                let strip = Rect::new(inner + cols[1] * iw, ry + 3.0 * u, iw * (1.0 - cols[1]) - 4.0 * u, 18.0 * u);
                let mine_d = mine.and_then(|sp| sp.dps(&mine_seeds));
                let theirs_d = theirs.and_then(|sp| sp.dps(&a_seeds));
                let by_dps = mine.is_none_or(|_| mine_d.is_some()) && theirs.is_none_or(|_| theirs_d.is_some());
                let vals = |sp: Option<&Spread>, d: &Option<Vec<f32>>| -> Vec<f32> {
                    match (sp, d) {
                        (Some(_), Some(d)) if by_dps => d.clone(),
                        (Some(sp), _) => sp.0.iter().map(|s| s.rate).collect(),
                        (None, _) => Vec::new(),
                    }
                };
                let (mv, tv) = (vals(mine, &mine_d), vals(theirs, &theirs_d));
                let top = mv.iter().chain(tv.iter()).copied().fold(1.0f32, f32::max) * 1.1;
                c.text_fit(Weight::Medium, 10.5 * u, (inner, strip.y + 12.0 * u), Align::Left, if by_dps { "Each seed, DPS" } else { "Each seed, kills a second" }, iw * cols[1] - 4.0 * u, theme::MUTED);
                c.rrect(Rect::new(strip.x, strip.y + strip.h / 2.0 - 0.5 * u, strip.w, 1.0 * u), 0.5 * u, [255, 255, 255, 24]);
                for (vs, dy, ink) in [(&tv, 0.75, PIN_INK), (&mv, 0.25, theme::ACCENT)] {
                    for &one in vs.iter() {
                        let cx = strip.x + strip.w * (one / top).clamp(0.0, 1.0);
                        let r = 3.5 * u;
                        c.rrect(Rect::new(cx - r, strip.y + strip.h * dy - r, 2.0 * r, 2.0 * r), r, ink);
                    }
                }
                c.text(Weight::Medium, 9.5 * u, (strip.x, strip.bottom() + 8.0 * u), Align::Left, "0", theme::FAINT);
                c.text(Weight::Medium, 9.5 * u, (strip.right(), strip.bottom() + 8.0 * u), Align::Right, &short(f64::from(top)), theme::FAINT);
            }
            yy += all + 4.0 * u;
        }
        // A chart's frame: its title and the plot's rect.
        let chart_h = 52.0 * u;
        let frame = |c: &mut Canvas, yy: &mut f32, name: &str, note: &str| -> Option<Rect> {
            let all = 18.0 * u + chart_h + 14.0 * u;
            let top = *yy;
            *yy += all + 4.0 * u;
            if !shows(top, all) {
                return None;
            }
            c.text(Weight::SemiBold, 12.0 * u, (inner, top + 13.0 * u), Align::Left, name, theme::TEXT);
            c.text_fit(Weight::Medium, 10.5 * u, (inner + iw, top + 13.0 * u), Align::Right, note, iw * 0.55, theme::FAINT);
            Some(Rect::new(inner, top + 18.0 * u, iw, chart_h))
        };
        // 1. Kills a second over time, one band per fused shot (its strikes
        // and its own pops' bursts, `Pop::by`), then bursts of no slot,
        // fire, turrets and devices.
        let n = if rb.trial == Trial::Off { WINDOW } else { TRIAL as usize };
        let from = if rb.trial == Trial::Off { t.seconds.len().saturating_sub(n) } else { 0 };
        let shown: Vec<&tally::Second> = t.seconds.iter().skip(from).take(n).collect();
        let col = |s: &tally::Second| -> Vec<(f32, Rgba)> {
            let mut v: Vec<(f32, Rgba)> = (0..CASTS).map(|k| ((s.cast_kills[k] + s.cast_bursts[k]) as f32, cast_ink(k))).filter(|p| p.0 > 0.0).collect();
            let slots: u32 = s.cast_bursts.iter().sum();
            let other_bursts = s.kills[Cause::Burst as usize].saturating_sub(slots);
            v.push((other_bursts as f32, BURST_INK));
            v.push((s.kills[Cause::Fire as usize] as f32, FIRE_INK));
            v.push((s.kills[Cause::Turret as usize] as f32, TURRET_INK));
            v.push((s.kills[Cause::Device as usize] as f32, DEVICE_INK));
            v.push((s.kills[Cause::Other as usize] as f32, theme::FAINT));
            v
        };
        // The rolling window's newest second sits under "now": fewer than
        // its 30 seconds are padded on the left (the review, 2026-12-02:
        // they filled from the left under a "30 s ago ... now" axis). A
        // Trial's 20 seconds fill from 0 s.
        let lead = if rb.trial == Trial::Off { n - shown.len() } else { 0 };
        // In DPS a soldier once the plain rifle is measured (12-03): each
        // second's kills over its soldier-seconds alive, against the
        // rifle's; until then, kills a second.
        let as_dps = rifle.is_some();
        let per_second = |s: &tally::Second, rr: Option<f32>| -> Option<f32> {
            match rr {
                Some(rr) if s.alive > 1e-3 => Some(dps_of(1.0 / s.alive, rr)),
                Some(_) => Some(0.0),
                None if as_dps => None,
                None => Some(1.0),
            }
        };
        let mut cols: Vec<Vec<(f32, Rgba)>> = vec![Vec::new(); lead];
        cols.extend(shown.iter().map(|s| {
            let k = per_second(s, rifle).unwrap_or(0.0);
            col(s).into_iter().map(|(v, ink)| (v * k, ink)).collect()
        }));
        cols.resize(n, Vec::new());
        let second_at = |k: usize| (from + k).checked_sub(lead);
        let ghost: Vec<Option<f32>> = (0..n).map(|k| a.and_then(|a| second_at(k).and_then(|i| a.seconds.get(i))).and_then(|s| per_second(s, a_rifle).map(|f| s.total() as f32 * f))).collect();
        let most = shown.iter().map(|s| s.total() as f32 * per_second(s, rifle).unwrap_or(0.0)).chain(ghost.iter().flatten().copied()).fold(if as_dps { 0.1 } else { 1.0 }, f32::max);
        let (title1, most_words) = if as_dps { ("DPS a soldier, each second", dps_words(most)) } else { ("Kills a second", short(f64::from(most))) };
        if let Some(r) = frame(c, &mut yy, title1, &format!("most {most_words}")) {
            bars(c, r, &cols, &ghost, most, u);
            let left = if rb.trial == Trial::Off { format!("{n} s ago") } else { "0 s".into() };
            c.text(Weight::Medium, 9.5 * u, (r.x, r.bottom() + 11.0 * u), Align::Left, &left, theme::FAINT);
            c.text(Weight::Medium, 9.5 * u, (r.right(), r.bottom() + 11.0 * u), Align::Right, if rb.trial == Trial::Off { "now" } else { "20 s" }, theme::FAINT);
        }
        // 2. The seconds by their kills: steady against feast or famine.
        let top_sec = t.seconds.iter().chain(a.map_or(&[][..], |a| &a.seconds[..])).map(|s| s.total()).max().unwrap_or(0);
        let bins = 8usize;
        let width = top_sec.div_ceil(bins as u32).max(1);
        let hist = t.rate_hist(width, bins);
        let ah = a.map(|a| a.rate_hist(width, bins));
        let most = hist.iter().chain(ah.iter().flatten()).copied().max().unwrap_or(1).max(1) as f32;
        if let Some(r) = frame(c, &mut yy, "Seconds by kills", "how steady the damage is") {
            let cols: Vec<Vec<(f32, Rgba)>> = hist.iter().map(|&v| vec![(v as f32, theme::ACCENT)]).collect();
            let ghost: Vec<Option<f32>> = (0..bins).map(|k| ah.as_ref().map(|h| h[k] as f32)).collect();
            bars(c, r, &cols, &ghost, most, u);
            c.text(Weight::Medium, 9.5 * u, (r.x, r.bottom() + 11.0 * u), Align::Left, "0 a second", theme::FAINT);
            c.text(Weight::Medium, 9.5 * u, (r.right(), r.bottom() + 11.0 * u), Align::Right, &format!("{}+", width * (bins as u32 - 1)), theme::FAINT);
        }
        // 3. Kills a hit: a strike's and a burst's, side by side.
        let most = t.per_hit.iter().flatten().chain(a.map_or(&[][..], |a| a.per_hit.as_flattened())).copied().max().unwrap_or(1).max(1) as f32;
        if let Some(r) = frame(c, &mut yy, "Kills a hit", "strikes, bursts") {
            let mut cols = Vec::new();
            let mut ghost = Vec::new();
            for b in 0..KILL_BINS {
                cols.push(vec![(t.per_hit[tally::STRIKES][b] as f32, CAUSE_INKS[0])]);
                cols.push(vec![(t.per_hit[tally::BURSTS][b] as f32, BURST_INK)]);
                ghost.push(a.map(|a| a.per_hit[tally::STRIKES][b] as f32));
                ghost.push(a.map(|a| a.per_hit[tally::BURSTS][b] as f32));
            }
            bars(c, r, &cols, &ghost, most, u);
            let bw = r.w / KILL_BINS as f32;
            for b in 0..KILL_BINS {
                c.text_fit(Weight::Medium, 9.0 * u, (r.x + (b as f32 + 0.5) * bw, r.bottom() + 11.0 * u), Align::Centre, &tally::kill_bin_name(b), bw - 2.0 * u, theme::FAINT);
            }
        }
        // 4. How far bullets flew, by how they ended.
        let most = (0..FLIGHT_BINS).map(|b| t.flight.iter().map(|e| e[b]).sum::<u32>()).chain(a.iter().flat_map(|a| (0..FLIGHT_BINS).map(|b| a.flight.iter().map(|e| e[b]).sum::<u32>()))).max().unwrap_or(1).max(1) as f32;
        if let Some(r) = frame(c, &mut yy, "How far bullets flew", "hit, out of range, blocked") {
            let cols: Vec<Vec<(f32, Rgba)>> = (0..FLIGHT_BINS).map(|b| FlightEnd::ALL.iter().map(|&e| (t.flight[e as usize][b] as f32, end_ink(e))).collect()).collect();
            let ghost: Vec<Option<f32>> = (0..FLIGHT_BINS).map(|b| a.map(|a| a.flight.iter().map(|e| e[b]).sum::<u32>() as f32)).collect();
            bars(c, r, &cols, &ghost, most, u);
            for k in [0usize, 4, 8, 12] {
                let x = r.x + r.w * k as f32 / FLIGHT_BINS as f32;
                c.text(Weight::Medium, 9.5 * u, (x, r.bottom() + 11.0 * u), Align::Left, &format!("{:.0}", k as f32 * FLIGHT_BIN), theme::FAINT);
            }
            c.text(Weight::Medium, 9.5 * u, (r.right(), r.bottom() + 11.0 * u), Align::Right, "cells", theme::FAINT);
        }
        // 5. Slime at the squad, a second at a time.
        let near: Vec<Vec<(f32, Rgba)>> = {
            let mut v: Vec<_> = vec![Vec::new(); lead];
            v.extend(shown.iter().map(|s| vec![(s.near as f32, theme::BAD)]));
            v.resize(n, Vec::new());
            v
        };
        let ghost: Vec<Option<f32>> = (0..n).map(|k| a.and_then(|a| second_at(k).and_then(|i| a.seconds.get(i))).map(|s| s.near as f32)).collect();
        let most = shown.iter().map(|s| s.near as f32).chain(ghost.iter().flatten().copied()).fold(1.0, f32::max);
        if let Some(r) = frame(c, &mut yy, "Slime at the squad", &format!("walkers within {:.0} cells; most {}", tally::NEAR, short(f64::from(most)))) {
            bars(c, r, &near, &ghost, most, u);
        }
        // 6. Kills by cause, one bar.
        let causes: Vec<(Cause, u64)> = Cause::ALL.iter().map(|&k| (k, t.kills_of(k))).filter(|p| p.1 > 0).collect();
        let all: u64 = causes.iter().map(|p| p.1).sum();
        let rh = 46.0 * u;
        if shows(yy, rh) {
            c.text(Weight::SemiBold, 12.0 * u, (inner, yy + 13.0 * u), Align::Left, "Kills by cause", theme::TEXT);
            let r = Rect::new(inner, yy + 18.0 * u, iw, 10.0 * u);
            c.rrect(r, 3.0 * u, [255, 255, 255, 14]);
            let mut xx = r.x;
            let mut words = Vec::new();
            for &(k, v) in &causes {
                let ww = r.w * v as f32 / all.max(1) as f32;
                if ww > 0.5 {
                    c.rrect(Rect::new(xx, r.y, (ww - 1.0 * u).max(1.0), r.h), 2.0 * u, cause_ink(k));
                }
                xx += ww;
                words.push(format!("{} {} ({:.0}%)", k.name(), short(v as f64), 100.0 * v as f32 / all.max(1) as f32));
            }
            let line = if words.is_empty() { "No kills yet".to_string() } else { words.join(", ") };
            c.text_fit(Weight::Medium, 10.5 * u, (inner, r.bottom() + 13.0 * u), Align::Left, &line, iw, theme::MUTED);
        }
        yy += rh + 4.0 * u;
        // 7. A row per fused shot this gear fired. (Not A's too: the rows
        // show this round's numbers, and A's slot-0 plain shots read as a
        // row of noughts named after the new cards.)
        let slots: Vec<usize> = (0..CASTS).filter(|&k| t.casts[k].fired > 0).collect();
        let row_h = 17.0 * u;
        let cols_x = [0.0, 0.40, 0.53, 0.64, 0.76, 0.88];
        let head = ["Fused shot", "Shots", "Hits each", "Kills", "Bursts", "Flight"];
        if shows(yy, row_h) && !slots.is_empty() {
            for (k, hd) in head.iter().enumerate() {
                c.text(Weight::SemiBold, 10.0 * u, (inner + cols_x[k] * iw, yy + 12.0 * u), Align::Left, hd, theme::MUTED);
            }
        }
        yy += row_h;
        for &k in &slots {
            if shows(yy, row_h) {
                let ct = &t.casts[k];
                c.rrect(Rect::new(inner, yy + 4.0 * u, 3.0 * u, 10.0 * u), 1.0 * u, cast_ink(k));
                let cells = [
                    cast_name(&casts, &cards, k),
                    short(f64::from(ct.fired)),
                    tally::hits_each(ct.hits, ct.fired),
                    short(ct.kills as f64),
                    short(ct.bursts as f64),
                    format!("{:.0}", ct.mean_flight()),
                ];
                for (j, cell) in cells.iter().enumerate() {
                    let x0 = inner + cols_x[j] * iw + if j == 0 { 7.0 * u } else { 0.0 };
                    let wmax = cols_x.get(j + 1).map_or(iw * 0.12, |&n| (n - cols_x[j]) * iw - 9.0 * u);
                    c.text_fit(Weight::Medium, 10.5 * u, (x0, yy + 12.5 * u), Align::Left, cell, wmax, theme::TEXT);
                }
            }
            yy += row_h;
        }
        // 8. What has no kill count of its own.
        if shows(yy, 18.0 * u) {
            let line = format!("Held casts (too near the squad) {}, slept {}, flung {}, slime {} (started {})", t.held, short(t.gassed as f64), short(t.flung as f64), short(t.mould as f64), short(t.start_mould as f64));
            c.text_fit(Weight::Medium, 10.5 * u, (inner, yy + 13.0 * u), Align::Left, &line, iw, theme::MUTED);
        }
        yy += 20.0 * u;
        // The status line, last, over the foot.
        if rb.status_secs > 0.0 {
            let r = Rect::new(x + 8.0 * u, y + h - 30.0 * u, w - 16.0 * u, 24.0 * u);
            c.rrect(r, 6.0 * u, [20, 26, 34, 245]);
            c.text_fit(Weight::Medium, 11.5 * u, (r.x + 8.0 * u, r.y + 16.0 * u), Align::Left, &rb.status, r.w - 16.0 * u, theme::WARN);
        }
        // The scroll stops at the end.
        let content = yy + rb.scroll - (y + 38.0 * u);
        rb.scroll = rb.scroll.min((content - (h - 46.0 * u)).max(0.0));
        let _ = CAUSES;
    }
}

/// **The plain rifle in the player's box** (the owner, 12-03: "It doesn't
/// show DPS, only kills. This all started with DPS"): the starting rifle
/// with no card or upgrade (`Run::range`), fought hidden in the same box
/// (its slime, ground, toughness, seed and soldiers) for a Trial's 20 s,
/// stepped a few milliseconds a frame as the shop's test fight is. Its
/// kills a soldier-second alive are the shop's 10 (`rifle_dps`); the
/// gear's DPS is that times its own kills a soldier-second over the
/// rifle's. Each box is fought once and kept (`RIFLE_KEEP`); a Trial x5
/// fights each of its seeds.
pub(super) struct Rifle;

/// Wall time a frame the range gives the rifle's fight (the shop's
/// `testfight::BUDGET`).
const RIFLE_BUDGET: std::time::Duration = std::time::Duration::from_millis(4);
/// Rifle fights kept: a box's, its x5 seeds, A's, a few before.
const RIFLE_KEEP: usize = 16;

impl Rifle {
    /// A box's rifle fight, by everything that sets it.
    fn key(spec: &Spec) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        spec.words().hash(&mut h);
        h.finish()
    }

    /// The rifle's run: the range's starting armory.
    fn run() -> Run {
        Run::range(1)
    }

    /// The shop's number for the plain rifle on the default rules: 10 (the
    /// rifle's plain strike, one shot a second, `dps` module).
    fn dps() -> f32 {
        static DPS: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
        *DPS.get_or_init(|| {
            let r = Rifle::run();
            let mut rules = Rules::default();
            r.rules(&mut rules);
            let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
            slime_mould::mould::dps::fitted(&r.armed(), &r.squad_cards(), &rules, &rr, 1, slime_mould::mould::dps::Fight::Stand)
        })
    }
}

/// A gear's DPS: `per_soldier` kills a soldier-second against the
/// rifle's `rifle` in the same box, in the shop's unit.
fn dps_of(per_soldier: f32, rifle: f32) -> f32 {
    Rifle::dps() * per_soldier / rifle.max(1e-6)
}

impl App {
    /// The boxes whose rifle the panel needs: the one on screen, its x5
    /// seeds while one runs or its spread shows, and A's.
    fn rifle_wanted(&self) -> Vec<Spec> {
        let Some(rb) = self.range_box.as_ref() else { return Vec::new() };
        let mut v = vec![rb.shown_spec()];
        let seeds = |s: Spec| SERIES.iter().map(move |&seed| Spec { seed, ..s });
        if rb.series.is_some() || rb.spread.is_some() {
            v.extend(seeds(rb.spec));
        }
        if let Some(p) = rb.pin.as_ref() {
            v.push(p.spec);
            if let Some(sp) = p.spread.as_ref() {
                v.extend(sp.0.iter().map(|o| Spec { seed: o.seed, ..p.spec }));
            }
        }
        v
    }

    /// The plain rifle's kills a soldier-second in box `spec`, once its
    /// hidden fight is done (None before, or if it never fired).
    pub(super) fn rifle_rate(&self, spec: &Spec) -> Option<f32> {
        let k = Rifle::key(spec);
        let f = self.range_rifle.iter().find(|f| f.key == k)?;
        f.done.first().map(|t| t.per_soldier).filter(|&r| r > 0.0)
    }

    /// Box `spec`'s rifle fight is under way: the seconds of it done.
    fn rifle_measuring(&self, spec: &Spec) -> bool {
        let k = Rifle::key(spec);
        self.range_rifle.iter().any(|f| f.key == k && !f.finished())
    }

    /// Once a frame in the range: a rifle fight for every box the panel
    /// needs, the first unfinished stepped for `budget`.
    pub(super) fn rifle_work(&mut self, budget: std::time::Duration) {
        let Some(gpu) = self.gpu.clone() else { return };
        let wanted = self.rifle_wanted();
        if wanted.is_empty() {
            return;
        }
        let keys: Vec<u64> = wanted.iter().map(Rifle::key).collect();
        for (spec, &k) in wanted.iter().zip(&keys) {
            if !self.range_rifle.iter().any(|f| f.key == k) {
                self.range_rifle.push(Fights::boxes(Rifle::run(), vec![*spec], k));
            }
        }
        // The unwanted unfinished go; the oldest finished past the keep.
        self.range_rifle.retain(|f| f.finished() || keys.contains(&f.key));
        while self.range_rifle.len() > RIFLE_KEEP {
            match self.range_rifle.iter().position(|f| !keys.contains(&f.key)) {
                Some(i) => _ = self.range_rifle.remove(i),
                None => break,
            }
        }
        // The box on screen first, then the others in order.
        for k in keys {
            if let Some(f) = self.range_rifle.iter_mut().find(|f| f.key == k && !f.finished()) {
                f.work(&gpu, budget);
                if let Some(e) = f.failed.as_ref() {
                    eprintln!("larder-world: the range's rifle fight: {e}");
                }
                return;
            }
        }
    }

    /// Every rifle fight the panel needs run to its end (films, tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn rifle_finish(&mut self) {
        for _ in 0..100 {
            self.rifle_work(std::time::Duration::from_secs(3600));
            let wanted = self.rifle_wanted();
            if wanted.iter().all(|s| !self.rifle_measuring(s) && self.range_rifle.iter().any(|f| f.key == Rifle::key(s))) {
                return;
            }
        }
    }

    /// The shop's estimate for the gear the box's squad carries (its
    /// loadout 0, as armed), at the box's toughness as that planet:
    /// standing and walking in.
    fn shop_dps(&self) -> Option<slime_mould::mould::dps::Dps> {
        let r = self.range.as_ref()?;
        let rb = self.range_box.as_ref()?;
        let mut rules = Rules::default();
        r.rules(&mut rules);
        let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
        Some(slime_mould::mould::dps::fitted_pair(&r.armed(), &r.squad_cards(), &rules, &rr, rb.spec.curve.round().max(1.0) as u32))
    }
}

/// **The box offscreen** (the shop DPS thread's hidden test fight, agreed
/// 12-01): a range box `spec` armed from `run` (its gun, cards and
/// upgrades, as a run's planet lands with them), on a window that draws
/// nothing. Step it with `App::step` (or `step_box`) and read
/// `App::range_box`'s tally between calls.
// Its first caller is the shop DPS thread's hidden fight, next.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn offscreen_box(spec: Spec, run: &Run, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<App, String> {
    // The command line's world (scale 2, 5,000 walkers): the trail a
    // walker lays is set from it (`race_settings`' `laid`), and with none
    // the slime laid no trail and no bullet found it.
    let args = Args { squads: true, seed: spec.seed, scale: 2, walkers: 5000, range: Some(run.clone()), range_box: Some(spec), ..Default::default() };
    super::bench::offscreen(args, (320, 200), device, queue)
}

impl App {
    /// `frames` whole steps of the box, each finished and taken into the
    /// tally, nothing drawn.
    #[allow(dead_code)]
    pub(super) fn step_box(&mut self, frames: u32) {
        let Some(step) = self.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32) else { return };
        for _ in 0..frames {
            self.step(step);
            self.settle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The review's fixes to the box (2026-12-02): a shop's range lands
    /// the squad with the run's upgrades and the planet's soldier health;
    /// F5 and F7 wait while the pause menu is up; F5 keeps the player's
    /// camera on the same box; the armory closed with nothing changed keeps
    /// the numbers, and with new gear lays a fresh box on it.
    #[test]
    fn the_box_lands_the_runs_squad_and_keeps_the_players_view() {
        use slime_mould::mould::run::{ITEMS, SOLDIER_HP};
        let Some((device, queue)) = super::super::bench::gpu() else { return };
        let mut r = Run::new(9);
        r.restock();
        for key in ["range", "rate", "hp"] {
            let i = ITEMS.iter().position(|it| it.key == key).unwrap();
            r.owned[i] = 2;
        }
        let trial = r.shop_trial();
        let spec = Spec { dist: 20.0, ..Spec::default() };
        let args = Args { squads: true, seed: spec.seed, scale: 2, walkers: 5000, range: Some(trial.clone()), range_box: Some(spec), ..Default::default() };
        let mut app = super::super::bench::offscreen(args, (1280, 720), &device, &queue).unwrap();
        app.range = Some(trial.clone());
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.rules.hp, SOLDIER_HP * 1.5, "a run's soldier, two health levels on");
        assert_eq!(g.gun(0), r.armed(), "the gun the squad lands with, upgrades on");
        assert!(g.gun(0).range > r.carried().range);
        // F5 under the pause menu: nothing.
        app.prepare();
        app.hud.show_shots();
        assert!(!app.range_key(KeyCode::F5) && app.range_box.as_ref().unwrap().trial == Trial::Off, "F5 under the menu");
        for _ in 0..2 {
            app.hud.key(KeyCode::Escape, true, false, &mut app.camera);
        }
        assert!(!app.hud.menu_open(), "Esc closed the menu");
        app.paused = false;
        // The player's zoom and pan survive F5 on the same box.
        app.prepare();
        app.camera.zoom_to(app.camera.zoom * 1.5, app.camera.to_screen(app.camera.centre()));
        app.camera.centre_on((40.0, 30.0));
        let view = (app.camera.zoom, app.camera.x, app.camera.y);
        assert!(app.range_key(KeyCode::F5));
        app.prepare();
        assert_eq!((app.camera.zoom, app.camera.x, app.camera.y), view, "F5 kept the view");
        assert_eq!(app.range_box.as_ref().unwrap().trial, Trial::Running);
        // A Trial holds the player's orders (pick C).
        {
            use slime_mould::mould::larder_world::{Cmd, Order};
            let g = app.game.as_mut().unwrap();
            assert!(g.orders_held && !g.apply(Cmd::SquadOrder(0, Order::Move(30.0, 30.0))), "a Trial holds orders");
        }
        // A few steps, then the armory opened and closed unchanged: the
        // Trial and its count stay.
        app.step_box(30);
        let shots = app.range_box.as_ref().unwrap().tally.fired();
        assert!(shots > 0, "the squad fired");
        app.close_armory();
        let rb = app.range_box.as_ref().unwrap();
        assert_eq!((rb.trial, rb.tally.fired()), (Trial::Running, shots), "nothing changed, nothing lost");
        // New gear (a card in): a fresh box with it.
        let mut more = trial.clone();
        let offer = more.shop().iter().find(|x| matches!(x.pick, slime_mould::mould::run::Pick::Offer(_))).map(|x| x.pick).unwrap();
        assert!(more.pick(offer));
        app.range = Some(more.clone());
        app.close_armory();
        let rb = app.range_box.as_ref().unwrap();
        assert_eq!((rb.trial, rb.tally.fired()), (Trial::Off, 0), "a fresh box");
        assert_eq!(app.args.range.as_ref(), Some(&more));
        assert!(!app.game.as_ref().unwrap().orders_held, "no Trial, orders go");
        // With A pinned, the next gear's Trial runs by itself (pick C).
        app.step_box(60);
        app.range_pin();
        assert!(app.range_box.as_ref().unwrap().pin.is_some());
        let offer = more.shop().iter().filter(|x| matches!(x.pick, slime_mould::mould::run::Pick::Offer(_))).nth(1).map(|x| x.pick).unwrap();
        assert!(more.pick(offer));
        app.range = Some(more);
        app.close_armory();
        let rb = app.range_box.as_ref().unwrap();
        assert_eq!((rb.trial, rb.tally.fired()), (Trial::Running, 0), "new gear against A: its Trial at once");
        assert!(app.game.as_ref().unwrap().orders_held);
    }

    /// The box starts with its squad on the line and its slime, the tally
    /// counts what the squad kills, a Trial stops at 20 s on its result and
    /// pauses, and its pin survives the next box. Skips with no GPU (CI);
    /// the cloud's software Vulkan runs it.
    #[test]
    fn the_range_box_counts_a_trial_and_keeps_its_pin() {
        let Some((device, queue)) = super::super::bench::gpu() else { return };
        let spec = Spec { dist: 10.0, ..Spec::default() };
        let mut app = offscreen_box(spec, &Run::range(3), &device, &queue).unwrap();
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.alive(), spec.squad as usize, "the squad on the line");
        assert!(g.mould > 500, "slime in the box: {}", g.mould);
        app.range_trial();
        assert_eq!(app.range_box.as_ref().unwrap().trial, Trial::Running);
        let step = app.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32).unwrap();
        // Bounded: a game that stops stepping (an end) must not spin here.
        for _ in 0..(40.0 / step) as usize {
            if app.paused {
                break;
            }
            app.step(step);
            app.settle();
            app.range_frame(step);
        }
        let rb = app.range_box.as_ref().unwrap();
        assert_eq!(rb.trial, Trial::Done, "the Trial ended");
        assert!(app.paused, "and paused on its result");
        let t = &rb.tally;
        let cleared = app.game.as_ref().unwrap().end.is_some();
        eprintln!("range box Trial: {:.1} s, fired {}, hits {}, killed {}, cleared {cleared}", t.secs, t.fired(), t.hits(), t.total());
        assert!(t.secs < TRIAL + 1.0 && (t.secs >= TRIAL || cleared), "a Trial is {TRIAL} s, or until the box is cleared: {}", t.secs);
        assert!(t.fired() > 0 && t.total() > 0, "the squad fired {} and killed {}", t.fired(), t.total());
        if !cleared {
            assert_eq!(t.seconds.len(), TRIAL as usize);
        }
        let kills = t.total();
        app.range_pin();
        app.range_click(Hit::Preset(Preset::Cord));
        let rb = app.range_box.as_ref().unwrap();
        assert_eq!(rb.spec.preset, Preset::Cord, "a switch starts the box again");
        assert_eq!(rb.pin.as_ref().map(|p| p.tally.total()), Some(kills), "with A kept");
        assert_eq!((rb.trial, rb.tally.total()), (Trial::Off, 0));
        // The toughness row (improvement D): the box as tough as planet 4,
        // its slime's blows and its bite.
        app.range_click(Hit::Curve(4));
        assert_eq!(app.range_box.as_ref().unwrap().spec.curve, 4.0);
        let g = app.game.as_ref().unwrap();
        assert_eq!(g.rules.drain, slime_mould::mould::run::bite_at(4.0).1, "planet 4's bite");
        assert!(slime_mould::mould::run::bite_at(4.0).1 != slime_mould::mould::run::bite_at(1.0).1, "and it differs from planet 1's");
    }


    /// **Each turret family's kills a second** (12-12, the fit behind
    /// `dps::turret_pair`): its planet-1 average placed beside the squad
    /// (holding fire) in the box, `PDIST` cells to the lump (10 and 30),
    /// `PDUMMY=1` for still slime, a Trial each on seeds 1 and 2. Run with
    /// `--ignored --nocapture`; about 20 minutes a distance on the
    /// software GPU.
    #[test]
    #[ignore]
    fn measure_turret_families() {
        use slime_mould::mould::larder_world::tally::Cause;
        use slime_mould::mould::turrets::{Family, Turret};
        let Some((device, queue)) = super::super::bench::gpu() else { return };
        let dist: f32 = std::env::var("PDIST").ok().and_then(|v| v.parse().ok()).unwrap_or(12.0);
        let depth: u32 = std::env::var("PDEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
        let secs: f32 = 30.0;
        let only = std::env::var("PFAM").unwrap_or_default();
        for f in Family::ALL.into_iter().filter(|f| only.is_empty() || only.split(',').any(|o| o == f.name())) {
            for seed in [1u64, 2] {
                let spec = Spec { dist, walk: false, dummy: std::env::var("PDUMMY").is_ok(), squad: 1, seed, ..Spec::default() };
                let mut app = offscreen_box(spec, &Run::range(3), &device, &queue).unwrap();
                app.range_trial();
                let mut t = Turret::average(f);
                t.depth = depth;
                let g = app.game.as_mut().unwrap();
                g.bank = 1e6;
                g.designs[0] = Some(t);
                let (sx, sy) = (g.soldiers[0].x, g.soldiers[0].y);
                let mut ok = false;
                'p: for r in [3.0f32, 5.0, 8.0] {
                    for (dx, dy) in [(0.0, r), (0.0, -r), (r, 0.0), (-r, 0.0)] {
                        if g.place_design(0, (sx + dx, sy + dy)) {
                            ok = true;
                            break 'p;
                        }
                    }
                }
                let k = g.buildings.len().saturating_sub(1);
                g.raise(k, 1.0);
                let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
                for sd in g.soldiers.iter_mut() {
                    sd.stance = slime_mould::mould::larder::Stance::HoldFire;
                }
                let mould0 = g.mould;
                for _ in 0..(secs / step) as usize {
                    if app.paused {
                        break;
                    }
                    app.step(step);
                    app.settle();
                    app.range_frame(step);
                }
                let tl = &app.range_box.as_ref().unwrap().tally;
                let g = app.game.as_ref().unwrap();
                eprintln!("TURRET d{dist} depth{depth} {f:?} seed{seed} placed={ok} turret_kills={} squad={} secs={:.1} mould {}->{} per_s={:.1}", tl.kills[Cause::Turret as usize], tl.kills[Cause::Strike as usize], tl.secs, mould0, g.mould, tl.kills[Cause::Turret as usize] as f32 / tl.secs.max(1.0));
            }
        }
    }

    /// The owner's 12-03 box: the slime at the far end, the squad walking
    /// up to it and firing inside a Trial; the DPS against the plain rifle
    /// measured hidden in the same box (the rifle against itself reads
    /// about the shop's 10); soldiers bought with the HUD's Buy soldier
    /// stay through Reset. Skips with no GPU (CI).
    #[test]
    fn the_far_box_walks_up_reads_dps_and_keeps_bought_soldiers() {
        let Some((device, queue)) = super::super::bench::gpu() else { return };
        let spec = Spec::default();
        assert!(spec.walk && spec.dist >= slime_mould::mould::range_box::FAR, "the far end");
        let mut app = offscreen_box(spec, &Run::range(3), &device, &queue).unwrap();
        app.range_trial();
        let step = app.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32).unwrap();
        for _ in 0..(40.0 / step) as usize {
            if app.paused {
                break;
            }
            app.step(step);
            app.settle();
            app.range_frame(step);
        }
        app.rifle_finish();
        let rb = app.range_box.as_ref().unwrap();
        let t = &rb.tally;
        let first = t.first_shot.expect("the squad fired");
        let rifle = app.rifle_rate(&rb.spec).expect("the rifle measured");
        let dps = dps_of(t.per_soldier(), rifle);
        eprintln!("far box: first shot {first:.1} s, fired {}, killed {}, {:.2} kills a soldier-second, rifle {rifle:.2}, DPS {dps:.1} (rifle {})", t.fired(), t.total(), t.per_soldier(), Rifle::dps());
        assert!(first >= 1.0, "it walked before it fired: {first}");
        assert!(t.total() > 0, "and killed");
        assert!((Rifle::dps() - 10.0).abs() < 0.01, "the shop's rifle is 10");
        assert!((5.0..20.0).contains(&dps), "the rifle against itself reads near 10: {dps}");
        // Two soldiers bought: Reset lands them all again.
        app.paused = false;
        app.range_click(Hit::Reset);
        let n = app.game.as_ref().unwrap().army();
        for _ in 0..2 {
            assert!(app.game.as_mut().unwrap().apply(slime_mould::mould::larder_world::Cmd::BuyNow));
        }
        app.step_box(1);
        assert_eq!(app.game.as_ref().unwrap().army(), n + 2);
        app.range_click(Hit::Reset);
        assert_eq!(app.game.as_ref().unwrap().alive(), n + 2, "Reset kept the bought soldiers");
        assert_eq!(app.range_box.as_ref().unwrap().spec.squad as usize, n + 2);
    }

    /// Trial x5 (improvement A, 2026-12-02): five boxes on seeds 1 to 5 at
    /// 4x, no pause between them, then the spread, paused, with the box's
    /// and the game's seeds and the speed as they were; F6 pins the spread
    /// with A; F8 while it runs stops it.
    #[test]
    fn a_trial_x5_plays_five_seeds_and_keeps_their_spread() {
        let Some((device, queue)) = super::super::bench::gpu() else { return };
        let spec = Spec { dist: 10.0, squad: 6, seed: 9, ..Spec::default() };
        let mut app = offscreen_box(spec, &Run::range(3), &device, &queue).unwrap();
        assert_eq!(app.args.seed, 9);
        app.range_series();
        assert!(app.fast && app.args.seed == 1 && app.range_box.as_ref().unwrap().spec.seed == 1, "seed 1 at 4x");
        let step = app.game.as_ref().map(|g| g.rules.frame_ticks as f32 / g.rules.tps as f32).unwrap();
        let mut seeds = Vec::new();
        for _ in 0..(5.0 * (TRIAL + 2.0) / step) as usize {
            if app.paused {
                break;
            }
            let s = app.range_box.as_ref().unwrap().spec.seed;
            if seeds.last() != Some(&s) {
                seeds.push(s);
            }
            app.step(step);
            app.settle();
            app.range_frame(step);
        }
        let rb = app.range_box.as_ref().unwrap();
        let spread = rb.spread.clone().expect("a spread");
        eprintln!("x5: {:?}", spread.0);
        assert_eq!(seeds, vec![1, 2, 3, 4, 5], "one box a seed");
        assert_eq!(spread.0.len(), 5);
        assert!(spread.0.iter().any(|s| s.rate != spread.0[0].rate), "the seeds differ: {:?}", spread.0);
        assert!(rb.series.is_none() && rb.trial == Trial::Done && app.paused, "paused on the fifth");
        assert_eq!((app.args.seed, rb.spec.seed, app.fast), (9, 9, false), "seeds and speed as they were");
        let [l, m, h] = spread.rates().unwrap();
        assert!(l <= m && m <= h);
        app.range_pin();
        assert_eq!(app.range_box.as_ref().unwrap().pin.as_ref().and_then(|p| p.spread.clone()), Some(spread), "A keeps the spread");
        // Stopped part way.
        app.range_series();
        for _ in 0..10 {
            app.step(step);
            app.settle();
            app.range_frame(step);
        }
        app.range_series();
        let rb = app.range_box.as_ref().unwrap();
        assert!(rb.series.is_none() && rb.trial == Trial::Off && rb.spread.is_none(), "F8 again stops it");
        assert_eq!((app.args.seed, rb.spec.seed, app.fast), (9, 9, false));
    }
}
