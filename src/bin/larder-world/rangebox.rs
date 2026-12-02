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
//! - **Setup** (folds away): the target preset, its distance, the slime,
//!   the ground, the squad's size and the dummy. A change starts the box
//!   again.
//! - **Trial** (F5): the box again from the same start, 20 s, then it
//!   pauses on the result. **Pin** (F6) keeps the last result as A, drawn
//!   grey behind every chart. **Reset** (F7) starts the box again with no
//!   Trial. Tab is the game's fast forward (4x), H the armory, as before.
//!   (T, P and R were the doc's keys; the game already binds them: the
//!   turret, pause, rally.)
//! - **Stats**, all measured by `larder_world::tally::FightTally`, never
//!   worked out: kills a second, kills, shots, hit rate and health lost;
//!   kills a second over time, one band per fused shot; the seconds by
//!   their kills (the "histogram of DPS"); kills a hit; how far bullets
//!   flew and how they ended; kills by cause; slime at the squad; a row
//!   per fused shot; held casts, slept and flung walkers.

use super::*;
use slime_mould::mould::larder_world::tally::{self, Cause, FightTally, FlightEnd, CASTS, CAUSES, FLIGHT_BIN, FLIGHT_BINS, KILL_BINS};
use slime_mould::mould::range_box::{Ground as BoxGround, Preset, Spec, DISTS, SQUADS};
use slime_mould::world::canvas::{Align, Rect, Weight};

/// A Trial's length, game seconds.
pub(super) const TRIAL: f32 = 20.0;
/// Seconds the over-time charts show while no Trial runs.
const WINDOW: usize = 30;

/// The fused shots' inks, as the shop's gun row frames them
/// (`world::start::shop::SHOT_INKS`, the owner's pick B, 2026-11-24): a
/// shot keeps its colour from the bench to the range.
const SHOT_INKS: [Rgba; 4] = [[96, 190, 255, 255], [255, 126, 182, 255], [182, 156, 255, 255], [150, 214, 120, 255]];
/// A bullet with no cast (a plain gun's).
const PLAIN_INK: Rgba = [200, 206, 214, 255];
/// The other causes: a cast's burst white-hot, fire ember, turrets steel.
const BURST_INK: Rgba = [255, 226, 160, 255];
const FIRE_INK: Rgba = [255, 128, 48, 255];
const TURRET_INK: Rgba = [120, 170, 200, 255];
/// The pinned A, everywhere.
const PIN_INK: Rgba = [150, 156, 164, 150];

type Rgba = [u8; 4];

/// A cast slot's ink (0 plain).
fn cast_ink(c: usize) -> Rgba {
    if c == 0 {
        PLAIN_INK
    } else {
        SHOT_INKS[(c - 1) % SHOT_INKS.len()]
    }
}

fn cause_ink(c: Cause) -> Rgba {
    match c {
        Cause::Strike => SHOT_INKS[0],
        Cause::Burst => BURST_INK,
        Cause::Fire => FIRE_INK,
        Cause::Turret => TURRET_INK,
        Cause::Other => theme::FAINT,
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
    Dist(f32),
    Slime(Tier),
    Ground(BoxGround),
    Squad(u32),
    Dummy,
    Fast,
    Trial,
    Pin,
    Unpin,
    Reset,
    Armory,
    /// Back to the run's shop the range was opened from.
    Shop,
}

/// A pinned result: its tally and what it was.
#[derive(Clone)]
pub(super) struct Pinned {
    tally: FightTally,
    label: String,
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
                fit_due: o.spec != spec || o.fit_due,
                hits: Vec::new(),
                panel: o.panel,
                cursor: o.cursor,
                pressed: Vec::new(),
                scroll: o.scroll,
                status: o.status,
                status_secs: o.status_secs,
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
            },
        }
    }

    /// After every finished step: the tally takes it in, unless a Trial's
    /// result is up; a Trial ends at `TRIAL` seconds.
    pub(super) fn saw<W: World>(&mut self, g: &Game<W>) {
        if self.trial == Trial::Done {
            return;
        }
        self.tally.observe(g);
        // A Trial ends at 20 s, or sooner when the squad kills the last of
        // the slime (the game ends on `MouldWiped`; its time is the result).
        if self.trial == Trial::Running && (self.tally.secs >= TRIAL || g.end.is_some()) {
            self.trial = Trial::Done;
            self.pause_due = true;
        }
    }

    /// The Trial killed the whole box before its 20 s were up.
    fn cleared(&self) -> bool {
        self.tally.secs < TRIAL - 0.5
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
        format!("{} at {:.0}, {}, {}", s.preset.name(), s.dist, title(s.tier.name()), s.ground.name().to_lowercase())
    }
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

/// What a cast slot is called on the panel: its payload, or plain.
pub(super) fn cast_name(casts: &[rounds::Cast], c: usize) -> String {
    match c.checked_sub(1).and_then(|i| casts.get(i)) {
        Some(cast) if cast.payload != rounds::Card::Plain => format!("Shot {c}: {}", cast.payload.title()),
        Some(_) => format!("Shot {c}: plain"),
        // The loadout's own words for a gun with no cards.
        None => "Plain shots".into(),
    }
}

/// The burst kills that are cast slot `c`'s: each payload's goes to the
/// first slot that casts it.
fn burst_of_slot(casts: &[rounds::Cast], bursts: &[(rounds::Card, u32)], c: usize) -> u32 {
    let Some(cast) = c.checked_sub(1).and_then(|i| casts.get(i)) else { return 0 };
    let first = casts.iter().position(|k| k.payload == cast.payload) == Some(c - 1);
    if !first {
        return 0;
    }
    bursts.iter().filter(|(p, _)| *p == cast.payload).map(|(_, k)| *k).sum()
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
        let Some(rb) = self.range_box.as_mut() else { return };
        rb.status_secs = (rb.status_secs - dt).max(0.0);
        if rb.pause_due {
            rb.pause_due = false;
            if rb.cleared() {
                rb.say(format!("Box cleared in {:.1} s. F6 pins it as A; F5 runs it again", rb.tally.secs));
            } else {
                rb.say("Trial done. F6 pins it as A; F5 runs it again");
            }
            self.paused = true;
        }
        // Played on past a Trial's result: the numbers roll on.
        if rb.trial == Trial::Done && !self.paused {
            rb.trial = Trial::Off;
        }
        // The squad killed every walker: the game has ended (`MouldWiped`)
        // and would show its end card. The box fills again instead, as F7
        // does, once a Trial's result is off the screen.
        let ended = self.game.as_ref().and_then(|g| g.end.map(|_| g.time()));
        if let Some(t) = ended.filter(|_| rb.trial != Trial::Done) {
            rb.say(format!("Box cleared at {t:.0} s: a fresh one"));
            let spec = rb.spec;
            self.range_set(spec, false);
        }
    }

    /// The box again with `spec` (a switch changed, Reset or a Trial).
    fn range_set(&mut self, spec: Spec, trial: bool) {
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
        match hit {
            Hit::Panel => return,
            Hit::Setup => {
                rb.setup_open = !rb.setup_open;
                return;
            }
            Hit::Preset(p) => spec.preset = p,
            Hit::Dist(d) => spec.dist = d,
            Hit::Slime(t) => spec.tier = t,
            Hit::Ground(g) => spec.ground = g,
            Hit::Squad(n) => spec.squad = n,
            Hit::Dummy => spec.dummy = !spec.dummy,
            Hit::Fast => {
                self.fast = !self.fast;
                return;
            }
            Hit::Trial => return self.range_trial(),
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

    fn range_trial(&mut self) {
        let Some(spec) = self.range_box.as_ref().map(|rb| rb.spec) else { return };
        self.range_set(spec, true);
        if let Some(rb) = self.range_box.as_mut() {
            rb.say(format!("Trial: {TRIAL:.0} s from the box's start"));
        }
    }

    fn range_pin(&mut self) {
        let gun = self.game.as_ref().map(|g| g.gun(0).title()).unwrap_or_default();
        let Some(rb) = self.range_box.as_mut() else { return };
        if rb.tally.secs < 1.0 {
            rb.say("Nothing to pin yet");
            return;
        }
        let label = format!("{}, {}", draw::capital(&gun), rb.label());
        rb.pin = Some(Pinned { tally: rb.tally.clone(), label });
        rb.say(if rb.trial == Trial::Done { "Pinned as A" } else { "Pinned as A (a running count; a Trial compares like with like)" });
    }

    /// F5 Trial, F6 Pin, F7 Reset. True if the range took the key.
    pub(super) fn range_key(&mut self, code: KeyCode) -> bool {
        if self.range_box.is_none() || self.armory {
            return false;
        }
        match code {
            KeyCode::F5 => self.range_trial(),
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
        let Some(g) = self.game.as_ref() else { return };
        let casts = g.rounds.casts_of(g, 0);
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
            let line = format!("{} {} at {:.0} cells, {}, {}, {} soldier{}{}", if rb.setup_open { "-" } else { "+" }, s.preset.name(), s.dist, title(s.tier.name()), s.ground.name().to_lowercase(), s.squad, if s.squad == 1 { "" } else { "s" }, if s.dummy { ", dummy" } else { "" });
            c.text_fit(Weight::SemiBold, 12.5 * u, (inner, yy + 15.0 * u), Align::Left, &line, iw, if hover(head) { theme::TEXT } else { theme::ACCENT });
            rb.hits.push((head, Hit::Setup));
        }
        yy += 24.0 * u;
        let cursor = rb.cursor;
        if rb.setup_open {
            let row: Vec<_> = Preset::ALL.iter().map(|&p| (p.name().to_string(), Hit::Preset(p), s.preset == p)).collect();
            pills(c, &mut rb.hits, &mut yy, "Target", &row, cursor);
            let row: Vec<_> = DISTS.iter().zip(["Near", "Middle", "Far"]).map(|(&d, n)| (format!("{n} {d:.0}"), Hit::Dist(d), (s.dist - d).abs() < 0.5)).collect();
            pills(c, &mut rb.hits, &mut yy, "Distance", &row, cursor);
            let tiers: Vec<_> = Tier::ALL.iter().map(|&t| (title(t.name()), Hit::Slime(t), s.tier == t)).collect();
            pills(c, &mut rb.hits, &mut yy, "Slime", &tiers[..4], cursor);
            pills(c, &mut rb.hits, &mut yy, "", &tiers[4..], cursor);
            let row: Vec<_> = BoxGround::ALL.iter().map(|&gr| (gr.name().to_string(), Hit::Ground(gr), s.ground == gr)).collect();
            pills(c, &mut rb.hits, &mut yy, "Ground", &row, cursor);
            let mut row: Vec<_> = SQUADS.iter().map(|&n| (format!("{n}"), Hit::Squad(n), s.squad == n)).collect();
            row.push(("Dummy".into(), Hit::Dummy, s.dummy));
            pills(c, &mut rb.hits, &mut yy, "Squad", &row, cursor);
            yy += 4.0 * u;
        }
        // The buttons.
        let trial_on = matches!(rb.trial, Trial::Running);
        let row = [
            (if trial_on { format!("Trial {:.0} s", (TRIAL - rb.tally.secs).max(0.0)) } else { "Trial (F5)".into() }, Hit::Trial, trial_on),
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
        let state = match rb.trial {
            Trial::Running => format!("Trial: {:.0} of {TRIAL:.0} s", t.secs.min(TRIAL)),
            Trial::Done if rb.cleared() => format!("Trial result: box cleared in {:.1} s{}", t.secs, if paused { " (P plays on)" } else { "" }),
            Trial::Done => format!("Trial result, {TRIAL:.0} s{}", if paused { " (paused: P plays on)" } else { "" }),
            _ => format!("Live, {:.0} s since the box started", t.secs),
        };
        if shows(yy, 18.0 * u) {
            c.text_fit(Weight::Medium, 11.5 * u, (inner, yy + 13.0 * u), Align::Left, &state, iw * 0.55, theme::MUTED);
            if let Some(p) = rb.pin.as_ref() {
                let r = Rect::new(inner + iw * 0.56, yy, iw * 0.44, 18.0 * u);
                c.rrect(Rect::new(r.x, r.y + 5.0 * u, 10.0 * u, 3.0 * u), 1.0 * u, PIN_INK);
                c.text_fit(Weight::Medium, 11.0 * u, (r.x + 14.0 * u, yy + 13.0 * u), Align::Left, &format!("A: {}", p.label), r.w - 30.0 * u, theme::MUTED);
                c.text(Weight::SemiBold, 11.0 * u, (r.right(), yy + 13.0 * u), Align::Right, "x", if hover(r) { theme::TEXT } else { theme::FAINT });
                rb.hits.push((Rect::new(r.right() - 14.0 * u, r.y, 14.0 * u, r.h), Hit::Unpin));
            }
        }
        yy += 20.0 * u;
        // Headline tiles.
        let rate = |t: &FightTally| if rb.trial == Trial::Off { t.rate(5) } else { t.mean_rate() };
        let hit_rate = |t: &FightTally| if t.fired() == 0 { 0.0 } else { 100.0 * t.hits() as f32 / t.fired() as f32 };
        let tiles: [(&str, String, Option<String>); 5] = [
            ("Kills a second", short(f64::from(rate(t))), a.map(|a| short(f64::from(a.mean_rate())))),
            ("Kills", short(t.total() as f64), a.map(|a| short(a.total() as f64))),
            ("Shots", short(f64::from(t.fired())), a.map(|a| short(f64::from(a.fired())))),
            ("Hit rate", format!("{:.0}%", hit_rate(t)), a.map(|a| format!("{:.0}%", hit_rate(a)))),
            ("Health lost", short(f64::from(t.hp_lost)), a.map(|a| short(f64::from(a.hp_lost)))),
        ];
        let th = 50.0 * u;
        if shows(yy, th) {
            let tw = iw / tiles.len() as f32;
            for (k, (name, v, av)) in tiles.iter().enumerate() {
                let r = Rect::new(inner + k as f32 * tw, yy, tw - 4.0 * u, th - 4.0 * u);
                c.rrect(r, 6.0 * u, [255, 255, 255, 14]);
                c.text_fit(Weight::Medium, 10.0 * u, (r.x + 6.0 * u, r.y + 13.0 * u), Align::Left, name, r.w - 8.0 * u, theme::MUTED);
                c.text_fit(Weight::SemiBold, 17.0 * u, (r.x + 6.0 * u, r.y + 32.0 * u), Align::Left, v, r.w - 8.0 * u, theme::TEXT);
                if let Some(av) = av {
                    c.text_fit(Weight::Medium, 10.0 * u, (r.right() - 5.0 * u, r.y + 42.0 * u), Align::Right, &format!("A {av}"), r.w - 8.0 * u, theme::FAINT);
                }
            }
        }
        yy += th + 4.0 * u;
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
        // 1. Kills a second over time, one band per fused shot, then the
        // casts' bursts, fire and turrets.
        let n = if rb.trial == Trial::Off { WINDOW } else { TRIAL as usize };
        let from = if rb.trial == Trial::Off { t.seconds.len().saturating_sub(n) } else { 0 };
        let shown: Vec<&tally::Second> = t.seconds.iter().skip(from).take(n).collect();
        let col = |s: &tally::Second| -> Vec<(f32, Rgba)> {
            let mut v: Vec<(f32, Rgba)> = (0..CASTS).map(|k| (s.cast_kills[k] as f32 + burst_of_slot(&casts, &s.burst_kills, k) as f32, cast_ink(k))).filter(|p| p.0 > 0.0).collect();
            let slots: u32 = (0..CASTS).map(|k| burst_of_slot(&casts, &s.burst_kills, k)).sum();
            let other_bursts = s.kills[Cause::Burst as usize].saturating_sub(slots);
            v.push((other_bursts as f32, BURST_INK));
            v.push((s.kills[Cause::Fire as usize] as f32, FIRE_INK));
            v.push((s.kills[Cause::Turret as usize] as f32, TURRET_INK));
            v.push((s.kills[Cause::Other as usize] as f32, theme::FAINT));
            v
        };
        let mut cols: Vec<Vec<(f32, Rgba)>> = shown.iter().map(|s| col(s)).collect();
        cols.resize(n, Vec::new());
        let ghost: Vec<Option<f32>> = (0..n).map(|k| a.and_then(|a| a.seconds.get(from + k)).map(|s| s.total() as f32)).collect();
        let most = shown.iter().map(|s| s.total() as f32).chain(ghost.iter().flatten().copied()).fold(1.0, f32::max);
        if let Some(r) = frame(c, &mut yy, "Kills a second", &format!("most {}", short(f64::from(most)))) {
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
                cols.push(vec![(t.per_hit[tally::STRIKES][b] as f32, SHOT_INKS[0])]);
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
            let mut v: Vec<_> = shown.iter().map(|s| vec![(s.near as f32, theme::BAD)]).collect();
            v.resize(n, Vec::new());
            v
        };
        let ghost: Vec<Option<f32>> = (0..n).map(|k| a.and_then(|a| a.seconds.get(from + k)).map(|s| s.near as f32)).collect();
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
        // 7. A row per fused shot.
        let slots: Vec<usize> = (0..CASTS).filter(|&k| t.casts[k].fired > 0 || a.is_some_and(|a| a.casts[k].fired > 0)).collect();
        let row_h = 17.0 * u;
        let cols_x = [0.0, 0.40, 0.53, 0.64, 0.76, 0.88];
        let head = ["Fused shot", "Shots", "Hit", "Kills", "Bursts", "Flight"];
        if shows(yy, row_h) && !slots.is_empty() {
            for (k, hd) in head.iter().enumerate() {
                c.text(Weight::SemiBold, 10.0 * u, (inner + cols_x[k] * iw, yy + 12.0 * u), Align::Left, hd, theme::MUTED);
            }
        }
        yy += row_h;
        let burst_total: Vec<(rounds::Card, u32)> = t.bursts.iter().map(|&(p, k)| (p, k as u32)).collect();
        for &k in &slots {
            if shows(yy, row_h) {
                let ct = &t.casts[k];
                c.rrect(Rect::new(inner, yy + 4.0 * u, 3.0 * u, 10.0 * u), 1.0 * u, cast_ink(k));
                let cells = [
                    cast_name(&casts, k),
                    short(f64::from(ct.fired)),
                    format!("{:.0}%", 100.0 * ct.hit_share()),
                    short(ct.kills as f64),
                    short(f64::from(burst_of_slot(&casts, &burst_total, k))),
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
    }
}
