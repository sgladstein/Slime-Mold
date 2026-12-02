//! **The run's live meter** (the gun range overhaul, 2026-12-01; the owner,
//! 20:57Z: "live stats like histograms of dps, kills, bullet range, other
//! metrics", agreed 21:01Z with the design doc's "The live meter in a
//! run"): the pause menu's Shots page and the end card's Shots tab, the
//! gun range's counters (`larder_world::tally::FightTally`) on a whole
//! planet. The window fills an `EndShots` (`draw::end_shots`); this draws
//! it as the Economy page is drawn: a lead, five numbers, kills a second
//! over the planet stacked by cause, the causes as one bar, and a table a
//! squad, a row for each shot its loadout fires.
//!
//! Colours: each shot keeps its colour on the shop's gun row
//! (`start::shop::SHOT_INKS`, the owner's pick B, 2026-11-24), the plain
//! bullet a light grey; causes take the game's hurt colours (bursts
//! white-hot, fire ember) and turrets a steel blue.

use super::economy::{clock, eco_tip, grid, head, legend, row, time_axis, ECO_W, TABS_H};
use super::*;

/// The shop's fused-shot colours, in its order (`start::shop::SHOT_INKS`).
pub const SHOT_INKS: [Rgba; 4] = [[96, 190, 255, 255], [255, 126, 182, 255], [182, 156, 255, 255], [150, 214, 120, 255]];
/// A bullet with no cast.
pub const PLAIN_INK: Rgba = [200, 206, 214, 255];
/// Kills by cause, in `tally::Cause` order: strike, burst, fire, turret,
/// device (a dull brass, the kit's metal; the review's E, 2026-12-02),
/// other.
pub const CAUSE_INKS: [Rgba; CAUSES] = [PLAIN_INK, [255, 226, 160, 255], [255, 128, 48, 255], [120, 170, 200, 255], [196, 164, 96, 255], [120, 126, 134, 255]];
pub const CAUSE_NAMES: [&str; CAUSES] = ["Bullet strikes", "Bursts", "Fire", "Turrets", "Devices", "Other"];
use crate::mould::larder_world::tally::CAUSES;

/// The colour of cast slot `c` (0 the plain bullet).
pub fn shot_ink(c: usize) -> Rgba {
    if c == 0 {
        PLAIN_INK
    } else {
        SHOT_INKS[(c - 1) % SHOT_INKS.len()]
    }
}

/// A planet's shots and what they did, as the meter shows them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EndShots {
    /// One sentence over the numbers.
    pub lead: String,
    /// Five numbers: the value, what it is.
    pub kpis: Vec<(String, String)>,
    /// Kills a second by cause (`CAUSE_INKS`), one entry a column, each
    /// the mean of `per` seconds.
    pub rate: Vec<[f32; CAUSES]>,
    pub per: f32,
    /// Seconds the planet ran.
    pub length: f32,
    /// The planet's clock when counting began: 0 from the landing, later
    /// for a planet carried on from its save (the chart's tip adds it).
    pub from: f32,
    /// Kills by cause, `CAUSE_NAMES` in order.
    pub causes: [u64; CAUSES],
    /// A table a squad that fired.
    pub squads: Vec<ShotsSquad>,
}

/// One squad's shots.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotsSquad {
    /// "Squad 1 · Long gun".
    pub name: String,
    pub rows: Vec<ShotsRow>,
}

/// One fused shot (cast slot) of a squad's loadout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotsRow {
    pub name: String,
    pub ink: Rgba,
    pub fired: u32,
    /// Slime hits (a piercing bullet's each, each split piece's).
    pub hits: u32,
    /// Its strikes' kills and its bursts'.
    pub kills: u64,
    /// Mean dish cells flown to a hit.
    pub flight: f32,
}

const RATE_H: f32 = 150.0;
const BAR_H: f32 = 54.0;
const ROW_H: f32 = 21.0;
/// Squads' tables side by side, at most.
const PER_ROW: usize = 3;

impl Hud {
    /// The Shots tab of the end card.
    pub(super) fn end_shots(&mut self, e: &Ending, shots: &EndShots, main_menu: bool, carry_on: Option<&str>, c: &mut Canvas, s: f32) {
        let tone = match e.won {
            Some(true) => GOOD,
            Some(false) => BAD,
            None => ACCENT,
        };
        self.shots_card(&e.place, tone, shots, Some((main_menu, carry_on)), c, s);
    }

    /// The pause menu's Shots page: the planet so far, with Back.
    pub(super) fn shots_page(&mut self, m: &Model, shots: &EndShots, c: &mut Canvas, s: f32) {
        let place = m.pause_planet.as_ref().map_or(String::new(), |p| p.kicker.clone());
        self.shots_card(&place, ACCENT, shots, None, c, s);
    }

    /// The card, as `eco_card` lays out the economy's: `end` is the end
    /// card's (main menu, the carry-on's words), with its tabs and buttons;
    /// none is the pause page's, with Back.
    fn shots_card(&mut self, place: &str, tone: Rgba, sh: &EndShots, end: Option<(bool, Option<&str>)>, c: &mut Canvas, s: f32) {
        let buttons = match end {
            Some((true, _)) => 3.0,
            Some((false, _)) => 2.0,
            None => 1.0,
        };
        let tabs = if end.is_some() { TABS_H + 8.0 } else { 0.0 };
        let lines = sh.squads.chunks(PER_ROW).map(|ch| ch.iter().map(|q| q.rows.len()).max().unwrap_or(0).max(1)).collect::<Vec<_>>();
        let tables: f32 = lines.iter().map(|&n| (n as f32 + 1.0) * ROW_H + 44.0 + 10.0).sum::<f32>().max(54.0);
        let lay = |c: &Canvas, s: f32| {
            let w = (ECO_W * s).min(c.screen.0 as f32 - 32.0);
            let lead = c.wrap(Weight::Medium, 15.0 * s, w - 56.0 * s, &sh.lead);
            let h = 24.0 * s
                + tabs * s
                + if place.is_empty() { 0.0 } else { 22.0 * s }
                + lead.len() as f32 * 21.0 * s
                + 14.0 * s
                + 62.0 * s
                + 12.0 * s
                + RATE_H * s
                + 10.0 * s
                + BAR_H * s
                + 10.0 * s
                + tables * s
                + 4.0 * s
                + buttons * 52.0 * s
                + 14.0 * s;
            (w, h, lead)
        };
        let room = c.screen.1 as f32 - 32.0;
        let (_, h0, _) = lay(c, s);
        let s = if h0 > room { s * room / h0 } else { s };
        let (w, h, lead) = lay(c, s);
        let pad = 28.0 * s;
        let inner = w - 2.0 * pad;
        let r = self.modal(w, h, c, s);
        c.rrect(Rect::new(r.x + 16.0 * s, r.y, w - 32.0 * s, 3.0 * s), 1.5 * s, tone);
        let mut y = r.y + 20.0 * s;
        if end.is_some() {
            self.end_tabs(r, y, c, s);
        }
        y += tabs * s;
        if !place.is_empty() {
            c.text_fit(Weight::SemiBold, 13.5 * s, (r.x + w / 2.0, y + 10.0 * s), Align::Centre, &format!("{} · SHOTS", place.to_uppercase()), inner, tone);
            y += 22.0 * s;
        }
        for l in &lead {
            y += 21.0 * s;
            c.text(Weight::Medium, 15.0 * s, (r.x + w / 2.0, y - 4.0 * s), Align::Centre, l, [206, 213, 222, 255]);
        }
        y += 14.0 * s;
        let n = sh.kpis.len().max(1);
        let gap = 8.0 * s;
        let kw = (inner - (n - 1) as f32 * gap) / n as f32;
        for (k, (v, what)) in sh.kpis.iter().enumerate() {
            let t = Rect::new(r.x + pad + k as f32 * (kw + gap), y, kw, 62.0 * s);
            c.panel(t, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
            c.text_fit(Weight::SemiBold, 20.0 * s, (t.x + 12.0 * s, t.y + 26.0 * s), Align::Left, v, kw - 20.0 * s, TEXT);
            let words = c.wrap(Weight::Medium, 12.5 * s, kw - 22.0 * s, what);
            for (i, l) in words.iter().take(2).enumerate() {
                c.text(Weight::Medium, 12.5 * s, (t.x + 12.0 * s, t.y + 43.0 * s + i as f32 * 14.0 * s), Align::Left, l, MUTED);
            }
        }
        y += 62.0 * s + 12.0 * s;
        let mut tip: Option<String> = None;
        self.shots_rate(sh, Rect::new(r.x + pad, y, inner, RATE_H * s), &mut tip, c, s);
        y += RATE_H * s + 10.0 * s;
        shots_causes(sh, Rect::new(r.x + pad, y, inner, BAR_H * s), c, s);
        y += BAR_H * s + 10.0 * s;
        if sh.squads.is_empty() {
            c.text(Weight::Medium, 13.0 * s, (r.x + w / 2.0, y + 26.0 * s), Align::Centre, "No soldier has fired yet", MUTED);
            y += 54.0 * s;
        }
        for (ch, &n) in sh.squads.chunks(PER_ROW).zip(&lines) {
            let th = (n as f32 + 1.0) * ROW_H * s + 44.0 * s;
            let k = ch.len() as f32;
            let tw = (inner - (k - 1.0) * 10.0 * s) / k;
            for (i, q) in ch.iter().enumerate() {
                let b = Rect::new(r.x + pad + i as f32 * (tw + 10.0 * s), y, tw, th);
                c.panel(b, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
                shots_table(q, b, c, s);
            }
            y += th + 10.0 * s;
        }
        y += 4.0 * s;
        let bh = 42.0 * s;
        match end {
            Some((main_menu, carry_on)) => {
                match carry_on {
                    Some(label) => self.wide_button(Rect::new(r.x + pad, y, inner, bh), label, Hit::Menu(MenuItem::Continue), true, c, s),
                    None => self.wide_button(Rect::new(r.x + pad, y, inner, bh), "Play again", Hit::Menu(MenuItem::Restart), true, c, s),
                }
                c.text(Weight::Medium, 13.0 * s, (r.x + pad + inner - 16.0 * s, y + bh / 2.0 + 5.0 * s), Align::Right, "Enter", [220, 236, 250, 200]);
                let mut y = y + bh + 10.0 * s;
                if main_menu {
                    self.wide_button(Rect::new(r.x + pad, y, inner, bh), "Main menu", Hit::Menu(MenuItem::MainMenu), false, c, s);
                    y += bh + 10.0 * s;
                }
                self.wide_button(Rect::new(r.x + pad, y, inner, bh), "Quit", Hit::Menu(MenuItem::Quit), false, c, s);
            }
            None => {
                self.wide_button(Rect::new(r.x + pad, y, inner, bh), "Back", Hit::Back, false, c, s);
                c.text(Weight::Medium, 13.0 * s, (r.x + pad + inner - 16.0 * s, y + bh / 2.0 + 5.0 * s), Align::Right, "Esc", MUTED);
            }
        }
        if let (Some(t), Some(p)) = (tip, self.hover) {
            eco_tip(&t, p, c, s);
        }
    }

    /// Kills a second over the planet: stacked columns by cause, each the
    /// mean of its seconds; hovering one reads its time and kills.
    fn shots_rate(&mut self, sh: &EndShots, r: Rect, tip: &mut Option<String>, c: &mut Canvas, s: f32) {
        c.panel(r, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
        let used: Vec<usize> = (0..CAUSES).filter(|&k| sh.causes[k] > 0).collect();
        let mut key: Vec<(String, Option<Rgba>)> = vec![("Kills a second".into(), None)];
        key.extend(used.iter().map(|&k| (CAUSE_NAMES[k].to_string(), Some(CAUSE_INKS[k]))));
        legend(&key, r, c, s);
        let plot = Rect::new(r.x + 14.0 * s, r.y + 32.0 * s, r.w - 28.0 * s, r.h - 54.0 * s);
        let top = sh.rate.iter().map(|v| v.iter().sum::<f32>()).fold(0.0f32, f32::max).max(1.0) * 1.1;
        grid(plot, top, |v| format!("{v:.0}"), c, s);
        let n = sh.rate.len().max(1);
        let cw = plot.w / n as f32;
        for (i, v) in sh.rate.iter().enumerate() {
            let x = plot.x + i as f32 * cw;
            let mut base = plot.bottom();
            for (k, &kills) in v.iter().enumerate() {
                if kills <= 0.0 {
                    continue;
                }
                let hgt = kills / top * plot.h;
                c.rrect(Rect::new(x, base - hgt, (cw - 1.0 * s).max(1.0), hgt), 0.0, CAUSE_INKS[k]);
                base -= hgt;
            }
            let col = Rect::new(x, plot.y, cw, plot.h);
            if self.hover.is_some_and(|p| col.contains(p)) {
                let t = sh.from + i as f32 * sh.per;
                *tip = Some(format!("{}: {:.1} kills a second", clock(t), v.iter().sum::<f32>()));
            }
        }
        time_axis(plot, sh.length.max(1.0), r.bottom() - 7.0 * s, c, s);
    }
}

/// Kills by cause as one bar, each part named with its share.
fn shots_causes(sh: &EndShots, r: Rect, c: &mut Canvas, s: f32) {
    c.panel(r, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
    let total: u64 = sh.causes.iter().sum();
    c.text(Weight::SemiBold, 14.0 * s, (r.x + 14.0 * s, r.y + 19.0 * s), Align::Left, "Kills by cause", TEXT);
    let bar = Rect::new(r.x + 14.0 * s, r.y + 30.0 * s, r.w - 28.0 * s, 12.0 * s);
    c.rrect(bar, 3.0 * s, [255, 255, 255, 10]);
    if total == 0 {
        c.text(Weight::Medium, 13.0 * s, (r.right() - 14.0 * s, r.y + 19.0 * s), Align::Right, "No kills yet", MUTED);
        return;
    }
    let mut x = bar.x;
    let mut words = String::new();
    for k in 0..5 {
        let n = sh.causes[k];
        if n == 0 {
            continue;
        }
        let w = bar.w * n as f32 / total as f32;
        c.rrect(Rect::new(x, bar.y, w, bar.h), 0.0, CAUSE_INKS[k]);
        x += w;
        if !words.is_empty() {
            words += "  ·  ";
        }
        words += &format!("{} {:.0}%", CAUSE_NAMES[k].to_lowercase(), 100.0 * n as f32 / total as f32);
    }
    c.text_fit(Weight::Medium, 13.0 * s, (r.right() - 14.0 * s, r.y + 19.0 * s), Align::Right, &words, r.w * 0.7, MUTED);
}

/// One squad's table: a row a fused shot.
fn shots_table(q: &ShotsSquad, b: Rect, c: &mut Canvas, s: f32) {
    c.text_fit(Weight::SemiBold, 14.0 * s, (b.x + 14.0 * s, b.y + 19.0 * s), Align::Left, &q.name, b.w - 28.0 * s, TEXT);
    let cols = [b.right() - 168.0 * s, b.right() - 116.0 * s, b.right() - 62.0 * s, b.right() - 14.0 * s];
    let hb = Rect::new(b.x, b.y + 22.0 * s, b.w, b.h);
    let mut y = head(hb, &["Shot", "Shots", "Hits each", "Kills", "Flown"], &cols, c, s);
    for x in &q.rows {
        let vals = [(grouped_u(u64::from(x.fired)), TEXT, false), (crate::mould::larder_world::tally::hits_each(x.hits, x.fired), TEXT, false), (grouped_u(x.kills), TEXT, true), (if x.hits > 0 { format!("{:.0}", x.flight) } else { "-".into() }, MUTED, false)];
        row(hb, y, Some(x.ink), &x.name, &vals, &cols, c, s);
        y += ROW_H * s;
    }
}

/// A count with thousands marked: 12,400.
fn grouped_u(n: u64) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_grouped_and_shots_keep_the_shops_colours() {
        assert_eq!((grouped_u(0), grouped_u(999), grouped_u(1000), grouped_u(1234567)), ("0".into(), "999".into(), "1,000".into(), "1,234,567".into()));
        assert_eq!((shot_ink(0), shot_ink(1), shot_ink(5)), (PLAIN_INK, SHOT_INKS[0], SHOT_INKS[0]));
    }
}
