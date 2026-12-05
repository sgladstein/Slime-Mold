//! **The end card's Economy tab** (owner, 2026-11-29 22:53Z: "an in-game
//! and then end of planet economy info box table. It should show food
//! intake. How much was from pumping? How much was from harvesting. How much
//! was spent exactly when it was spent on graphs of metrics over time
//! through the match and more"; he picked "Build all three steps",
//! 2026-11-30 00:18Z; mock-ups and their independent review:
//! https://claude.ai/artifact/S6oBVLRhT86G5i65P2c46u).
//!
//! The window fills an `EndEconomy` from the game's food ledger
//! (`larder_world::Ledger`, `draw::end_economy`); this draws it as a
//! second tab of the end card, beside the Summary tab that is today's card:
//! a one-sentence lead, six numbers, food coming in a second by source
//! with the slime's raids along its floor, the bank with every spend as a
//! pin at its second (sized by its cost, coloured by what it bought), and
//! three tables: in, out (with what was lost: soldiers who died, buildings
//! that fell), and every pump's own account. Hovering a chart or a pin
//! reads its exact second.
//!
//! Colours (art direction rule 3, one hue a role): food is the crystals'
//! cyan, pumps the full cyan and draining a deeper blue-cyan beside it;
//! spends take the squad's own colours (cream soldiers, olive pump builds,
//! warm-grey walls) and food the slime ate is the slime's amber. Red stays
//! for warnings.

use super::*;

/// Pumps' food (the crystals' cyan).
pub const ECO_PUMP: Rgba = ENERGY;
/// Draining's food: a deeper blue-cyan beside the pumps'.
pub const ECO_DRAIN: Rgba = [58, 143, 208, 255];
/// Guarding, the kill box and the rest in: a pale cyan.
pub const ECO_REST: Rgba = [198, 241, 255, 255];
/// The kill box's food (level 2 turrets' kills): a soft green, so it
/// reads apart from guarding's pale cyan in the Food panel (2026-12-05).
pub const ECO_KILL: Rgba = [124, 214, 168, 255];
/// A broken leech paying back what it took: a lilac.
pub const ECO_LEECH: Rgba = [196, 168, 255, 255];

/// The Food panel's sources, in its bar's order (2026-12-05: they were
/// Pumps, Draining and "Other", and the owner asked what Other was; it
/// was guarding, the kill box and leeches paying back, now each named;
/// guarding pays only with the Experiments row `guard_pay`).
/// Pumps and Draining always show; the rest only while they pay.
pub const FOOD_SOURCES: [(&str, Rgba); 5] = [("Pumps", ECO_PUMP), ("Draining", ECO_DRAIN), ("Guarding", ECO_REST), ("Kill box", ECO_KILL), ("Leeches paid back", ECO_LEECH)];

/// A spend's or a source's colour by the ledger's key (`Got::key`,
/// `Paid::key`): the window names the kind, this picks its colour.
pub fn eco_colour(key: &str) -> Rgba {
    match key {
        "pump_in" => ECO_PUMP,
        "drain" => ECO_DRAIN,
        "guard" | "granted" => ECO_REST,
        "killbox" => ECO_KILL,
        "returned" => ECO_LEECH,
        "soldier" => [237, 227, 200, 255],
        "pump" => [169, 180, 106, 255],
        "turret" => [214, 190, 132, 255],
        "wall" => [168, 153, 138, 255],
        "building" => [150, 170, 120, 255],
        "upgrade" | "harden" => [142, 163, 200, 255],
        "eaten" | "taken" => [255, 178, 64, 255],
        _ => [128, 136, 146, 255],
    }
}

/// The end card's economy, as the window read it from the ledger.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EndEconomy {
    /// One sentence: what came in and from where, what it went on.
    pub lead: String,
    /// Six numbers, a value and what it counts.
    pub kpis: Vec<(String, String)>,
    /// A game second each from the landing: food in from pumps, from
    /// draining, and the rest; and the bank at its end.
    pub income: Vec<[f32; 3]>,
    pub bank: Vec<f32>,
    /// One-off spends, those of one kind within a few seconds as one.
    pub spends: Vec<EcoSpend>,
    /// Seconds the slime sent a raid.
    pub raids: Vec<f32>,
    /// The tables: food in by source, out by kind, and every pump.
    pub ins: Vec<EcoRow>,
    pub outs: Vec<EcoRow>,
    pub pumps: Vec<EcoPump>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcoSpend {
    /// Seconds since the landing.
    pub t: f32,
    pub colour: Rgba,
    /// Its food; a refund is negative.
    pub food: f32,
    /// "7 soldiers", "Pump".
    pub what: String,
    /// The bank just after it.
    pub bank: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcoRow {
    pub name: String,
    pub colour: Rgba,
    /// How many were bought (none for a steady cost or a source).
    pub count: Option<u32>,
    pub food: f32,
    /// Of what it was paid, what was lost: soldiers who died, buildings
    /// that fell.
    pub lost: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcoPump {
    /// Where, from the base ("north-east").
    pub name: String,
    /// Seconds since the landing.
    pub placed: f32,
    /// How long it stood, if it is gone (`fell`: the slime broke it).
    pub stood: Option<f32>,
    pub fell: bool,
    pub drew: f32,
    pub paid: f32,
    /// Seconds after it was placed that its draw passed what it cost.
    pub back: Option<f32>,
}

/// A count with its thousands set off, whole ("12,604"; "−400").
pub fn grouped(v: f32) -> String {
    let n = v.round() as i64;
    let d = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("−{out}")
    } else {
        out
    }
}

/// A game time, "m:ss".
pub fn clock(t: f32) -> String {
    let t = t.max(0.0).round() as u32;
    format!("{}:{:02}", t / 60, t % 60)
}

/// The tab row's height, UI units.
pub(super) const TABS_H: f32 = 34.0;
pub(super) const ECO_W: f32 = 1000.0;
const INCOME_H: f32 = 150.0;
const BANK_H: f32 = 196.0;
const ROW_H: f32 = 21.0;
/// Pins under the bank chart: the lane's height.
const LANE_H: f32 = 56.0;

impl Hud {
    /// The end card's two tabs, centred at `y` across `r`; the economy's
    /// is drawn only when there is one.
    pub(super) fn end_tabs(&mut self, r: Rect, y: f32, c: &mut Canvas, s: f32) {
        // The Shots tab (the gun range overhaul, 2026-12-01) when the card
        // has one; each keeps its number (`Hit::EndTab`).
        let (eco, shots) = self.end_has;
        let tabs: Vec<(u8, &str)> = [(0, "Summary", true), (1, "Economy", eco), (2, "Shots", shots)].into_iter().filter(|t| t.2).map(|t| (t.0, t.1)).collect();
        let names: Vec<&str> = tabs.iter().map(|t| t.1).collect();
        let px = 14.0 * s;
        let ws: Vec<f32> = names.iter().map(|n| c.atlas.measure(Weight::SemiBold, px, n) + 32.0 * s).collect();
        let gap = 4.0 * s;
        let total: f32 = ws.iter().sum::<f32>() + gap * (ws.len().max(1) - 1) as f32;
        let mut x = r.x + (r.w - total) / 2.0;
        for (k, n) in names.iter().enumerate() {
            let t = Rect::new(x, y, ws[k], TABS_H * s - 4.0 * s);
            let tab = tabs[k].0;
            let on = self.end_tab == tab;
            let hot = self.hover.is_some_and(|p| t.contains(p));
            if on {
                c.panel(t, 8.0 * s, [255, 255, 255, 20], [255, 255, 255, 14], 1.0, EDGE);
            } else if hot {
                c.rrect(t, 8.0 * s, [255, 255, 255, 10]);
            }
            c.text(Weight::SemiBold, px, (t.x + t.w / 2.0, t.y + t.h / 2.0 + 5.0 * s), Align::Centre, n, if on { TEXT } else { MUTED });
            self.hits.push((t, Hit::EndTab(tab)));
            x += ws[k] + gap;
        }
    }

    /// The Economy tab: the card, as `end_screen` draws the Summary.
    pub(super) fn end_economy(&mut self, e: &Ending, eco: &EndEconomy, main_menu: bool, carry_on: Option<&str>, c: &mut Canvas, s: f32) {
        let tone = match e.won {
            Some(true) => GOOD,
            Some(false) => BAD,
            None => ACCENT,
        };
        self.eco_card(&e.place, tone, eco, Some((main_menu, carry_on)), c, s);
    }

    /// The pause menu's Economy page: the planet so far, as the end card's
    /// tab draws it, with Back under it.
    pub(super) fn eco_page(&mut self, m: &Model, eco: &EndEconomy, c: &mut Canvas, s: f32) {
        let place = m.pause_planet.as_ref().map_or(String::new(), |p| p.kicker.clone());
        self.eco_card(&place, ACCENT, eco, None, c, s);
    }

    /// The economy card: `end` is the end card's (main menu, the carry-on
    /// button's words), with its tabs and buttons; none is the pause
    /// page's, with Back.
    fn eco_card(&mut self, place: &str, tone: Rgba, eco: &EndEconomy, end: Option<(bool, Option<&str>)>, c: &mut Canvas, s: f32) {
        let buttons = match end {
            Some((true, _)) => 3.0,
            Some((false, _)) => 2.0,
            None => 1.0,
        };
        let tabs = if end.is_some() { TABS_H + 8.0 } else { 0.0 };
        let rows = eco.ins.len().max(eco.outs.len() + 1).max(eco.pumps.len()).max(4) as f32;
        let lay = |c: &Canvas, s: f32| {
            let w = (ECO_W * s).min(c.screen.0 as f32 - 32.0);
            let lead = c.wrap(Weight::Medium, 15.0 * s, w - 56.0 * s, &eco.lead);
            let h = 24.0 * s
                + tabs * s
                + if place.is_empty() { 0.0 } else { 22.0 * s }
                + lead.len() as f32 * 21.0 * s
                + 14.0 * s
                + 62.0 * s
                + 12.0 * s
                + INCOME_H * s
                + 10.0 * s
                + BANK_H * s
                + 10.0 * s
                + (rows + 1.0) * ROW_H * s
                + 44.0 * s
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
            c.text_fit(Weight::SemiBold, 13.5 * s, (r.x + w / 2.0, y + 10.0 * s), Align::Centre, &format!("{} · ECONOMY", place.to_uppercase()), inner, tone);
            y += 22.0 * s;
        }
        for l in &lead {
            y += 21.0 * s;
            c.text(Weight::Medium, 15.0 * s, (r.x + w / 2.0, y - 4.0 * s), Align::Centre, l, [206, 213, 222, 255]);
        }
        y += 14.0 * s;
        // Six numbers.
        let n = eco.kpis.len().max(1);
        let gap = 8.0 * s;
        let kw = (inner - (n - 1) as f32 * gap) / n as f32;
        for (k, (v, what)) in eco.kpis.iter().enumerate() {
            let t = Rect::new(r.x + pad + k as f32 * (kw + gap), y, kw, 62.0 * s);
            c.panel(t, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
            c.text_fit(Weight::SemiBold, 20.0 * s, (t.x + 12.0 * s, t.y + 26.0 * s), Align::Left, v, kw - 20.0 * s, if k == 0 { ECO_PUMP } else { TEXT });
            let words = c.wrap(Weight::Medium, 12.5 * s, kw - 22.0 * s, what);
            for (i, l) in words.iter().take(2).enumerate() {
                c.text(Weight::Medium, 12.5 * s, (t.x + 12.0 * s, t.y + 43.0 * s + i as f32 * 14.0 * s), Align::Left, l, MUTED);
            }
        }
        y += 62.0 * s + 12.0 * s;
        let mut tip: Option<String> = None;
        self.eco_income(eco, Rect::new(r.x + pad, y, inner, INCOME_H * s), &mut tip, c, s);
        y += INCOME_H * s + 10.0 * s;
        self.eco_bank(eco, Rect::new(r.x + pad, y, inner, BANK_H * s), &mut tip, c, s);
        y += BANK_H * s + 10.0 * s;
        // The three tables.
        let th = (rows + 1.0) * ROW_H * s + 44.0 * s;
        let cols = [0.9, 1.4, 1.5];
        let sum: f32 = cols.iter().sum();
        let tw = inner - 2.0 * 10.0 * s;
        let mut x = r.x + pad;
        for (k, f) in cols.iter().enumerate() {
            let bw = tw * f / sum;
            let b = Rect::new(x, y, bw, th);
            c.panel(b, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
            match k {
                0 => eco_table_in(eco, b, c, s),
                1 => eco_table_out(eco, b, c, s),
                _ => eco_table_pumps(eco, b, c, s),
            }
            x += bw + 10.0 * s;
        }
        y += th + 4.0 * s;
        let bh = 42.0 * s;
        y += 10.0 * s;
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

    /// Food coming in a second, by source: stacked columns 2 units wide,
    /// each the mean of its seconds, with the raids along the floor.
    fn eco_income(&mut self, eco: &EndEconomy, r: Rect, tip: &mut Option<String>, c: &mut Canvas, s: f32) {
        c.panel(r, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
        let total = |i: &[f32; 3]| i[0] + i[1] + i[2];
        let (pumps, drain, rest) = eco.income.iter().fold((0.0, 0.0, 0.0), |a, i| (a.0 + i[0], a.1 + i[1], a.2 + i[2]));
        let mut key = vec![("Food coming in, a second".to_string(), None), (format!("Pumps {}", grouped(pumps)), Some(ECO_PUMP)), (format!("Draining {}", grouped(drain)), Some(ECO_DRAIN))];
        if rest >= 0.5 {
            key.push((format!("Guarding and the rest {}", grouped(rest)), Some(ECO_REST)));
        }
        if !eco.raids.is_empty() {
            key.push(("Slime raid".into(), Some(eco_colour("eaten"))));
        }
        legend(&key, r, c, s);
        let plot = Rect::new(r.x + 12.0 * s, r.y + 30.0 * s, r.w - 24.0 * s, r.h - 30.0 * s - 22.0 * s);
        let secs = eco.income.len().max(1);
        let n = secs.min((plot.w / (2.0 * s)).floor().max(1.0) as usize);
        let cw = plot.w / n as f32;
        let span = |k: usize| (k * secs / n, ((k + 1) * secs / n).max(k * secs / n + 1).min(secs));
        let cols: Vec<[f32; 3]> = (0..n)
            .map(|k| {
                let (a, b) = span(k);
                let part = &eco.income[a.min(eco.income.len())..b.min(eco.income.len())];
                let m = part.len().max(1) as f32;
                part.iter().fold([0.0; 3], |o, i| [o[0] + i[0] / m, o[1] + i[1] / m, o[2] + i[2] / m])
            })
            .collect();
        let top = cols.iter().map(total).fold(0.0f32, f32::max).max(1.0) * 1.1;
        grid(plot, top, |v| format!("{}/s", grouped(v)), c, s);
        for (k, col) in cols.iter().enumerate() {
            let x = (plot.x + k as f32 * cw).round();
            let w = (plot.x + (k + 1) as f32 * cw).round() - x;
            let mut base = plot.bottom();
            for (v, colour, a) in [(col[0], ECO_PUMP, 210u8), (col[1], ECO_DRAIN, 230), (col[2], ECO_REST, 200)] {
                let h = v / top * plot.h;
                if h > 0.0 {
                    c.rrect(Rect::new(x, base - h, w, h), 0.0, [colour[0], colour[1], colour[2], a]);
                    base -= h;
                }
            }
            if total(col) > 0.0 {
                c.rrect(Rect::new(x, base - 1.5 * s, w, 1.5 * s), 0.0, [220, 246, 255, 230]);
            }
        }
        c.rrect(Rect::new(plot.x, plot.bottom(), plot.w, 1.0 * s), 0.0, [255, 255, 255, 40]);
        let length = secs as f32;
        let xs = |t: f32| plot.x + t / length * plot.w;
        for &t in &eco.raids {
            let d = 7.0 * s;
            c.rrect(Rect::new(xs(t) - d / 2.0, plot.bottom() - d, d, d), 1.5 * s, eco_colour("eaten"));
        }
        time_axis(plot, length, r.bottom() - 6.0 * s, c, s);
        if let Some(p) = self.hover.filter(|p| plot.contains(*p)) {
            let k = (((p.0 - plot.x) / cw) as usize).min(n - 1);
            let (a, b) = span(k);
            let x = (plot.x + (k as f32 + 0.5) * cw).round();
            c.rrect(Rect::new(x, plot.y, 1.0 * s, plot.h), 0.0, [255, 255, 255, 120]);
            let raid = eco.raids.iter().any(|&t| t >= a as f32 && t < b as f32 + 1.0);
            *tip = Some(format!("{}{} · pumps {}/s · draining {}/s{}", clock(a as f32), if b > a + 1 { format!("–{}", clock(b as f32)) } else { String::new() }, grouped(cols[k][0]), grouped(cols[k][1]), if raid { " · slime raid" } else { "" }));
        }
    }

    /// The bank, and every spend as a pin in a lane under it.
    fn eco_bank(&mut self, eco: &EndEconomy, r: Rect, tip: &mut Option<String>, c: &mut Canvas, s: f32) {
        c.panel(r, 10.0 * s, [255, 255, 255, 12], [255, 255, 255, 6], 1.0, EDGE);
        let mut kinds: Vec<(String, Rgba)> = Vec::new();
        for sp in &eco.spends {
            let name = eco.outs.iter().find(|o| o.colour == sp.colour).map_or(sp.what.clone(), |o| o.name.clone());
            if !kinds.iter().any(|k| k.1 == sp.colour) {
                kinds.push((name, sp.colour));
            }
        }
        let mut key = vec![("Bank, and every spend".to_string(), None)];
        key.extend(kinds.into_iter().map(|(n, col)| (n, Some(col))));
        legend(&key, r, c, s);
        let plot = Rect::new(r.x + 12.0 * s, r.y + 30.0 * s, r.w - 24.0 * s, r.h - 30.0 * s - 22.0 * s - LANE_H * s - 8.0 * s);
        let lane = Rect::new(plot.x, plot.bottom() + 8.0 * s, plot.w, LANE_H * s);
        let secs = eco.bank.len().max(1);
        let length = secs as f32;
        let n = secs.min((plot.w / (2.0 * s)).floor().max(1.0) as usize);
        let cw = plot.w / n as f32;
        let top = eco.bank.iter().copied().fold(0.0f32, f32::max).max(1.0) * 1.08;
        grid(plot, top, grouped, c, s);
        for k in 0..n {
            let (a, b) = (k * secs / n, ((k + 1) * secs / n).max(k * secs / n + 1).min(secs));
            let v = eco.bank.get(a.min(b)..b.min(eco.bank.len())).unwrap_or(&[]).iter().copied().fold(0.0f32, f32::max);
            let x = (plot.x + k as f32 * cw).round();
            let w = (plot.x + (k + 1) as f32 * cw).round() - x;
            let h = (v / top * plot.h).max(1.5 * s);
            c.rrect(Rect::new(x, plot.bottom() - h, w, h), 0.0, [236, 240, 244, 16]);
            c.rrect(Rect::new(x, plot.bottom() - h, w, 1.5 * s), 0.0, [236, 240, 244, 225]);
        }
        c.rrect(Rect::new(plot.x, plot.bottom(), plot.w, 1.0 * s), 0.0, [255, 255, 255, 40]);
        // The lane: a pin a spend, its height and its head by its cost.
        c.rrect(Rect::new(lane.x, lane.bottom(), lane.w, 1.0 * s), 0.0, [255, 255, 255, 40]);
        let big = eco.spends.iter().map(|sp| sp.food.abs()).fold(1.0f32, f32::max);
        let xs = |t: f32| plot.x + t / length * plot.w;
        let mut near: Option<(f32, usize)> = None;
        for (i, sp) in eco.spends.iter().enumerate() {
            let k = (sp.food.abs() / big).sqrt();
            let h = (10.0 + k * (LANE_H - 18.0)) * s;
            let d = (5.0 + k * 9.0) * s;
            let x = xs(sp.t);
            let col = sp.colour;
            c.rrect(Rect::new(x - 0.6 * s, lane.bottom() - h, 1.2 * s, h), 0.0, [col[0], col[1], col[2], 150]);
            if sp.food < 0.0 {
                // A refund: a hollow head.
                c.ring(Rect::new(x - d / 2.0, lane.bottom() - h - d / 2.0, d, d), d / 2.0, 1.5 * s, 0.0, col);
            } else {
                c.rrect(Rect::new(x - d / 2.0 - 1.0 * s, lane.bottom() - h - d / 2.0 - 1.0 * s, d + 2.0 * s, d + 2.0 * s), d / 2.0 + 1.0 * s, [13, 16, 20, 255]);
                c.rrect(Rect::new(x - d / 2.0, lane.bottom() - h - d / 2.0, d, d), d / 2.0, col);
            }
            // Its tick on the bank chart's floor.
            c.rrect(Rect::new(x - 0.5 * s, plot.bottom() - 4.0 * s, 1.0 * s, 4.0 * s), 0.0, col);
            if let Some(p) = self.hover.filter(|p| lane.inset(-4.0 * s).contains(*p)) {
                let dx = (p.0 - x).abs();
                if dx < 10.0 * s && near.is_none_or(|(b, _)| dx < b) {
                    near = Some((dx, i));
                }
            }
        }
        time_axis(plot, length, r.bottom() - 6.0 * s, c, s);
        if let Some((_, i)) = near {
            let sp = &eco.spends[i];
            *tip = Some(format!("{} · {} · {} · bank after {}", clock(sp.t), sp.what, if sp.food < 0.0 { format!("+{} back", grouped(-sp.food)) } else { format!("−{}", grouped(sp.food)) }, grouped(sp.bank)));
        } else if let Some((p, last)) = self.hover.filter(|p| plot.contains(*p)).zip(eco.bank.len().checked_sub(1)) {
            // (No bank yet in the first second: nothing to read.)
            let t = ((p.0 - plot.x) / plot.w * length).clamp(0.0, length - 1.0);
            c.rrect(Rect::new(p.0, plot.y, 1.0 * s, plot.h), 0.0, [255, 255, 255, 120]);
            *tip = Some(format!("{} · bank {}", clock(t), grouped(eco.bank[(t as usize).min(last)])));
        }
    }
}

/// A box's header: its title, then each key's swatch and words.
pub(super) fn legend(key: &[(String, Option<Rgba>)], r: Rect, c: &mut Canvas, s: f32) {
    let y = r.y + 19.0 * s;
    let mut x = r.x + 14.0 * s;
    for (words, colour) in key {
        match colour {
            None => {
                x += c.text(Weight::SemiBold, 14.0 * s, (x, y), Align::Left, words, TEXT) + 16.0 * s;
            }
            Some(col) => {
                if x + 120.0 * s > r.right() {
                    break;
                }
                c.rrect(Rect::new(x, y - 9.0 * s, 9.0 * s, 9.0 * s), 2.0 * s, *col);
                x += 14.0 * s;
                x += c.text(Weight::Medium, 13.0 * s, (x, y), Align::Left, words, MUTED) + 14.0 * s;
            }
        }
    }
}

/// Faint lines at round values under `top`, labelled at the left.
pub(super) fn grid(plot: Rect, top: f32, label: impl Fn(f32) -> String, c: &mut Canvas, s: f32) {
    let raw = top / 4.0;
    let mag = 10f32.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * mag).find(|v| *v >= raw).unwrap_or(raw);
    let mut v = step;
    while v < top {
        let y = (plot.bottom() - v / top * plot.h).round();
        c.rrect(Rect::new(plot.x, y, plot.w, 1.0 * s), 0.0, [255, 255, 255, 12]);
        c.text(Weight::Medium, 12.0 * s, (plot.x + 2.0 * s, y - 3.0 * s), Align::Left, &label(v), MUTED);
        v += step;
    }
}

/// The clock under a chart: every 5 minutes (every minute under 6), the
/// end bold at the right.
pub(super) fn time_axis(plot: Rect, length: f32, y: f32, c: &mut Canvas, s: f32) {
    let every = if length < 360.0 { 60.0 } else { 300.0 };
    let mut t = 0.0;
    while t < length - every * 0.4 {
        let x = plot.x + t / length * plot.w;
        c.text(Weight::Medium, 12.0 * s, (x, y), if t == 0.0 { Align::Left } else { Align::Centre }, &clock(t), MUTED);
        t += every;
    }
    c.text(Weight::SemiBold, 12.0 * s, (plot.right(), y), Align::Right, &clock(length), TEXT);
}

/// A small dark plate of words by the pointer.
pub(super) fn eco_tip(text: &str, p: (f32, f32), c: &mut Canvas, s: f32) {
    let px = 13.0 * s;
    let w = c.atlas.measure(Weight::Medium, px, text) + 20.0 * s;
    let h = 28.0 * s;
    let x = (p.0 + 14.0 * s).min(c.screen.0 as f32 - w - 4.0);
    let y = (p.1 + 14.0 * s).min(c.screen.1 as f32 - h - 4.0);
    let r = Rect::new(x, y, w, h);
    c.panel(r, 7.0 * s, [12, 15, 19, 245], [9, 11, 14, 245], 1.0, EDGE);
    c.text(Weight::Medium, px, (x + 10.0 * s, y + 19.0 * s), Align::Left, text, TEXT);
}

/// A table's header row and its columns' right edges (the first column
/// is left-aligned at `x0`).
pub(super) fn head(r: Rect, names: &[&str], right: &[f32], c: &mut Canvas, s: f32) -> f32 {
    let y = r.y + 22.0 * s;
    for (k, n) in names.iter().enumerate() {
        let (x, a) = if k == 0 { (r.x + 14.0 * s, Align::Left) } else { (right[k - 1], Align::Right) };
        c.text(Weight::SemiBold, 12.0 * s, (x, y), a, &n.to_uppercase(), MUTED);
    }
    y + 8.0 * s
}

/// One row: a swatch and a name, then values right-aligned at `right`.
#[allow(clippy::too_many_arguments)]
pub(super) fn row(r: Rect, y: f32, swatch: Option<Rgba>, name: &str, values: &[(String, Rgba, bool)], right: &[f32], c: &mut Canvas, s: f32) {
    c.rrect(Rect::new(r.x + 14.0 * s, y, r.w - 28.0 * s, 1.0 * s), 0.0, [255, 255, 255, 12]);
    let base = y + 15.0 * s;
    let mut x = r.x + 14.0 * s;
    if let Some(col) = swatch {
        c.rrect(Rect::new(x, base - 9.0 * s, 9.0 * s, 9.0 * s), 2.0 * s, col);
        x += 15.0 * s;
    }
    // The name runs up to the first value, whatever its width.
    let first = match (right.first(), values.first()) {
        (Some(&rx), Some((v, ..))) => rx - c.atlas.measure(Weight::SemiBold, 13.0 * s, v).max(28.0 * s) - 10.0 * s,
        _ => r.right() - 14.0 * s,
    };
    c.text_fit(Weight::Medium, 13.0 * s, (x, base), Align::Left, name, (first - x).max(40.0 * s), TEXT);
    for (k, (v, col, bold)) in values.iter().enumerate() {
        c.text(if *bold { Weight::SemiBold } else { Weight::Medium }, 13.0 * s, (right[k], base), Align::Right, v, *col);
    }
}

const LOST: Rgba = [229, 154, 106, 255];

fn eco_table_in(eco: &EndEconomy, b: Rect, c: &mut Canvas, s: f32) {
    // Food a minute is the fourth number over the charts.
    let right = [b.right() - 56.0 * s, b.right() - 14.0 * s];
    let mut y = head(b, &["In", "Food", "Share"], &right, c, s);
    let all: f32 = eco.ins.iter().map(|i| i.food).sum::<f32>().max(1.0);
    for i in &eco.ins {
        row(b, y, Some(i.colour), &i.name, &[(grouped(i.food), TEXT, true), (format!("{:.0}%", i.food / all * 100.0), MUTED, false)], &right, c, s);
        y += ROW_H * s;
    }
    row(b, y, None, "All in", &[(grouped(all), TEXT, true), (String::new(), MUTED, false)], &right, c, s);
}

fn eco_table_out(eco: &EndEconomy, b: Rect, c: &mut Canvas, s: f32) {
    let right = [b.right() - 158.0 * s, b.right() - 106.0 * s, b.right() - 62.0 * s, b.right() - 14.0 * s];
    let mut y = head(b, &["Out", "Count", "Food", "Share", "Lost"], &right, c, s);
    let all: f32 = eco.outs.iter().map(|o| o.food).sum::<f32>().max(1.0);
    let lost: f32 = eco.outs.iter().map(|o| o.lost).sum();
    for o in &eco.outs {
        row(b, y, Some(o.colour), &o.name, &[(o.count.map_or(String::new(), |n| n.to_string()), MUTED, false), (grouped(o.food), TEXT, true), (format!("{:.0}%", o.food / all * 100.0), MUTED, false), (if o.lost >= 0.5 { grouped(o.lost) } else { String::new() }, LOST, false)], &right, c, s);
        y += ROW_H * s;
    }
    row(b, y, None, "All spent", &[(String::new(), MUTED, false), (grouped(all), TEXT, true), (String::new(), MUTED, false), (if lost >= 0.5 { grouped(lost) } else { String::new() }, LOST, true)], &right, c, s);
    c.text_fit(Weight::Medium, 12.0 * s, (b.x + 14.0 * s, b.bottom() - 10.0 * s), Align::Left, "Lost: soldiers who died and buildings that fell.", b.w - 28.0 * s, MUTED);
}

fn eco_table_pumps(eco: &EndEconomy, b: Rect, c: &mut Canvas, s: f32) {
    let right = [b.right() - 234.0 * s, b.right() - 174.0 * s, b.right() - 126.0 * s, b.right() - 80.0 * s, b.right() - 14.0 * s];
    let mut y = head(b, &["Pump", "Placed", "Stood", "Drew", "Net", "Paid back"], &right, c, s);
    if eco.pumps.is_empty() {
        c.text(Weight::Medium, 13.0 * s, (b.x + 14.0 * s, y + 15.0 * s), Align::Left, "No pumps this planet.", MUTED);
        return;
    }
    let shown = ((b.h - 44.0 * s) / (ROW_H * s)).floor().max(1.0) as usize;
    for p in eco.pumps.iter().take(shown) {
        let stood = match p.stood {
            Some(t) if p.fell => format!("{} fell", clock(t)),
            Some(t) => format!("{} off", clock(t)),
            None => "standing".into(),
        };
        let net = p.drew - p.paid;
        let back = match p.back {
            Some(t) => (format!("in {}", clock(t)), GOOD),
            None if p.stood.is_some() => ("never".into(), LOST),
            None => ("not yet".into(), MUTED),
        };
        row(b, y, None, &p.name, &[(clock(p.placed), MUTED, false), (stood, if p.fell { LOST } else { MUTED }, false), (grouped(p.drew), TEXT, true), (format!("{}{}", if net >= 0.0 { "+" } else { "" }, grouped(net)), if net >= 0.0 { GOOD } else { LOST }, false), back.clone().into_with(false)], &right, c, s);
        y += ROW_H * s;
    }
}

trait IntoWith {
    fn into_with(self, bold: bool) -> (String, Rgba, bool);
}

impl IntoWith for (String, Rgba) {
    fn into_with(self, bold: bool) -> (String, Rgba, bool) {
        (self.0, self.1, bold)
    }
}

/// **The Food panel** (step 3 of the owner's economy readout, 2026-11-30):
/// under the top bar's food pill while it is open (a click on the pill or
/// F4; Esc closes it): what is coming in now by source, the last two
/// minutes, the last spends, what the bank buys, and the sum that makes
/// the bank.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoodPanel {
    pub bank: f32,
    /// Food a second over the last three seconds by source, in
    /// `FOOD_SOURCES` order: pumps, draining, guarding, the kill box,
    /// leeches paid back. Their sum is the top bar's rate.
    pub now: [f32; 5],
    /// The last two minutes, a second each: food in by source, and the
    /// bank.
    pub strip: Vec<[f32; 5]>,
    pub strip_bank: Vec<f32>,
    /// Game seconds now (the spends' `t` are game seconds too).
    pub t: f32,
    /// The last spends, newest first (a kind's within a few seconds as
    /// one, as the end card groups them).
    pub spends: Vec<EcoSpend>,
    /// "Enough for 3 soldiers", "A soldier in 0:24 at this rate".
    pub afford: String,
    /// "2,000 at landing + 4,120 in − 3,600 out = 2,520".
    pub sum: String,
}

/// The Food panel's width and its strip's height, UI units.
const FOOD_W: f32 = 340.0;
const STRIP_H: f32 = 64.0;
const SPENDS_SHOWN: usize = 6;

impl Hud {
    pub(super) fn food_panel(&mut self, f: &FoodPanel, c: &mut Canvas, s: f32) {
        let pad = 14.0 * s;
        let w = FOOD_W * s;
        let inner = w - 2.0 * pad;
        let spends = f.spends.len().min(SPENDS_SHOWN);
        // The sources' words under the bar, laid out first so a fourth or
        // fifth source that pays (the kill box, a leech) wraps to a second
        // line instead of running off the panel.
        let legend_px = 12.5 * s;
        let mut words: Vec<(f32, f32, usize, String)> = Vec::new();
        let (mut lx, mut line) = (0.0f32, 0.0f32);
        for (k, &(name, _)) in FOOD_SOURCES.iter().enumerate() {
            if k >= 2 && f.now[k] < 0.05 {
                continue;
            }
            let text = format!("{name} {}/s", grouped(f.now[k]));
            let wide = 13.0 * s + c.atlas.measure(Weight::Medium, legend_px, &text);
            if lx > 0.0 && lx + wide > inner {
                lx = 0.0;
                line += 1.0;
            }
            words.push((lx, line, k, text));
            lx += wide + 14.0 * s;
        }
        let more = line * 18.0 * s;
        let h = pad + 26.0 * s + 34.0 * s + more + 18.0 * s + STRIP_H * s + 22.0 * s + 20.0 * s + (spends.max(1)) as f32 * 20.0 * s + 10.0 * s + 20.0 * s + 18.0 * s + pad;
        let r = Rect::new(8.0 * s, self.top + 8.0 * s, w, h);
        c.shadow(r, 12.0 * s, 16.0 * s, 4.0 * s, SHADOW);
        c.panel(r, 12.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
        self.hits.push((r, Hit::Panel));
        let x = r.x + pad;
        let mut y = r.y + pad;
        // Head: the bank, and what comes in a second now.
        c.text(Weight::SemiBold, 15.0 * s, (x, y + 16.0 * s), Align::Left, "Food", TEXT);
        let total: f32 = f.now.iter().sum();
        c.text(Weight::SemiBold, 15.0 * s, (x + inner, y + 16.0 * s), Align::Right, &format!("+{}/s", grouped(total)), if total > 0.0 { GOOD } else { MUTED });
        y += 26.0 * s;
        // Coming in now, a bar split by source, the words under it.
        let bar = Rect::new(x, y, inner, 8.0 * s);
        c.rrect(bar, 4.0 * s, TRACK);
        if total > 0.0 {
            let mut bx = bar.x;
            for (k, &(_, col)) in FOOD_SOURCES.iter().enumerate() {
                let bw = bar.w * f.now[k] / total;
                if bw >= 1.0 {
                    c.rrect(Rect::new(bx, bar.y, bw, bar.h), if bw > 8.0 * s { 4.0 * s } else { 0.0 }, col);
                }
                bx += bw;
            }
        }
        for (wx, wl, k, text) in &words {
            let (lx, ly) = (x + wx, y + wl * 18.0 * s);
            c.rrect(Rect::new(lx, ly + 17.0 * s, 8.0 * s, 8.0 * s), 2.0 * s, FOOD_SOURCES[*k].1);
            c.text(Weight::Medium, legend_px, (lx + 13.0 * s, ly + 25.0 * s), Align::Left, text, MUTED);
        }
        y += more;
        y += 34.0 * s;
        // The last two minutes: food in a second by source, the bank's
        // line over it on its own scale.
        c.text(Weight::SemiBold, 12.0 * s, (x, y + 10.0 * s), Align::Left, "LAST 2 MINUTES", MUTED);
        y += 18.0 * s;
        let plot = Rect::new(x, y, inner, STRIP_H * s);
        c.rrect(plot, 6.0 * s, [255, 255, 255, 8]);
        let n = f.strip.len().max(1);
        let cw = plot.w / 120.0;
        let top = f.strip.iter().map(|v| v.iter().sum::<f32>()).fold(1.0f32, f32::max) * 1.1;
        let x0 = plot.right() - n as f32 * cw;
        for (i, v) in f.strip.iter().enumerate() {
            let mut base = plot.bottom();
            for (k, &(_, col)) in FOOD_SOURCES.iter().enumerate() {
                let hh = v[k] / top * (plot.h - 4.0 * s);
                if hh > 0.2 {
                    c.rrect(Rect::new(x0 + i as f32 * cw, base - hh, cw.max(1.0), hh), 0.0, col);
                }
                base -= hh;
            }
        }
        let btop = f.strip_bank.iter().copied().fold(1.0f32, f32::max) * 1.1;
        let bw = plot.w / 120.0;
        let bx0 = plot.right() - f.strip_bank.len() as f32 * bw;
        for (i, b) in f.strip_bank.iter().enumerate() {
            let by = plot.bottom() - b / btop * (plot.h - 4.0 * s);
            c.rrect(Rect::new(bx0 + i as f32 * bw, by - 0.75 * s, bw.max(1.0), 1.5 * s), 0.0, [236, 240, 244, 200]);
        }
        // Spends in the last two minutes: ticks on the strip's floor.
        for sp in &f.spends {
            let ago = f.t - sp.t;
            if (0.0..120.0).contains(&ago) {
                let tx = plot.right() - ago * cw;
                c.rrect(Rect::new(tx - 1.0 * s, plot.bottom() - 7.0 * s, 2.0 * s, 7.0 * s), 0.0, sp.colour);
            }
        }
        y += STRIP_H * s + 4.0 * s;
        c.text(Weight::Medium, 11.5 * s, (x, y + 12.0 * s), Align::Left, "2:00 ago", FAINT);
        c.text(Weight::Medium, 11.5 * s, (x + inner / 2.0, y + 12.0 * s), Align::Centre, "white: the bank", FAINT);
        c.text(Weight::Medium, 11.5 * s, (x + inner, y + 12.0 * s), Align::Right, "now", FAINT);
        y += 18.0 * s;
        // The last spends.
        c.text(Weight::SemiBold, 12.0 * s, (x, y + 12.0 * s), Align::Left, "LAST SPENT", MUTED);
        y += 20.0 * s;
        if spends == 0 {
            c.text(Weight::Medium, 13.0 * s, (x, y + 14.0 * s), Align::Left, "Nothing yet", MUTED);
            y += 20.0 * s;
        }
        for sp in f.spends.iter().take(spends) {
            c.rrect(Rect::new(x, y + 6.0 * s, 9.0 * s, 9.0 * s), 2.0 * s, sp.colour);
            let ago = clock(f.t - sp.t);
            let amount = if sp.food < 0.0 { format!("+{} back", grouped(-sp.food)) } else { format!("−{}", grouped(sp.food)) };
            c.text(Weight::Medium, 12.5 * s, (x + inner, y + 14.0 * s), Align::Right, &format!("{ago} ago"), MUTED);
            let aw = c.atlas.measure(Weight::Medium, 12.5 * s, "00:00 ago") + 14.0 * s;
            c.text(Weight::SemiBold, 13.0 * s, (x + inner - aw, y + 14.0 * s), Align::Right, &amount, if sp.food < 0.0 { GOOD } else { TEXT });
            let mw = c.atlas.measure(Weight::SemiBold, 13.0 * s, "−0,000") + 10.0 * s;
            c.text_fit(Weight::Medium, 13.0 * s, (x + 15.0 * s, y + 14.0 * s), Align::Left, &sp.what, inner - aw - mw - 15.0 * s, TEXT);
            y += 20.0 * s;
        }
        y += 10.0 * s;
        c.rrect(Rect::new(x, y, inner, 1.0 * s), 0.0, [255, 255, 255, 14]);
        c.text_fit(Weight::Medium, 13.0 * s, (x, y + 16.0 * s), Align::Left, &f.afford, inner, TEXT);
        y += 20.0 * s;
        c.text_fit(Weight::Medium, 12.0 * s, (x, y + 14.0 * s), Align::Left, &f.sum, inner, MUTED);
    }
}
