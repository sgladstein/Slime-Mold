//! **The run's star map** (2026-11-26, `mould::route`; the owner's pick of
//! a route with forks and contracts, 11-25 23:45Z): one screen between a
//! won planet and its shop. The run's twelve steps run left to right
//! across the top, the landing world first and the home world last; each
//! step's planets sit in lanes down the map, joined to the next step's by
//! lanes (a transit map's since 11-28's round two: level, one rounded
//! slant to change lane; the planets lit worlds, each its own; fog past
//! the next three steps up to the home world). Under it, the planets the route can go to next stand side
//! by side as cards, so the choice is read at once (2026-11-27, the
//! owner: "The planet path selection map needs to be improved and planet
//! text needs to be improved"). Until then one pane at the right told one
//! planet at a time, half empty, and the choice was made by clicking
//! between rings that looked alike.
//!
//! What the map says at a glance: a planet's difficulty is its ring's
//! colour (Safe green, Fair blue, Hard red-orange; Hard was the amber of
//! the stars won and read as a prize), its size (a Hard planet's disc is
//! half again a Safe one's) and one to three pips, on every node, so a
//! route can be read ahead (his "clearly different difficulties"); its
//! fill is its biome's colour. A step's planets share their slime
//! (`route`), so the slime is named once, over its column, where it was
//! under every node. Picking a planet lights the lanes it leads on to.
//!
//! A card says what differs between the planets in the same words and
//! the same order: the slime's size against the planet just won, the hits
//! it takes, the twist, a Hard planet's rare card, the bonus goals
//! (contracts), the world and its map's size, where it leads, and its pay
//! at the foot. Where the card is short (a large UI size) the rows drop
//! from the end, the pay kept. The heat switch moved to the bottom bar,
//! beside "Fly", as it changes the planet picked.

use super::*;

/// A planet on the map as the page draws it (the window fills it from
/// `Run::star_map`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StarNode {
    pub k: u8,
    /// Its lane across the map, -1 to 1.
    pub lane: f32,
    /// 1 Safe, 2 Fair, 3 Hard.
    pub pips: u8,
    /// The next step's nodes it leads to.
    pub to: Vec<u8>,
    pub name: String,
    pub slime: String,
    pub biome: String,
    /// The twist's name and line.
    pub twist: Option<(String, String)>,
    /// It carries the rescue contract (`route::Contract::Rescue`): two of
    /// your squads dug in under its slime.
    pub rescue: bool,
    /// The slime's size as a factor on the first planet's (the cards
    /// compare it with `StarView::last_size`).
    pub size: f32,
    /// The blows a bit of its slime takes (`run::blows`).
    pub hits: f32,
    /// The highest level its crystals reach (`run::level_max`), and the
    /// blows a bit of that level takes.
    pub level_top: u32,
    pub top_hits: f32,
    /// Its map's area, in cells.
    pub area: f32,
    /// What winning it pays at two stars, without and with heat.
    pub pay: u32,
    pub heat_pay: u32,
    /// The pip's line (`route::Pip::about`).
    pub about: String,
    /// Each contract's words and pay.
    pub contracts: Vec<(String, u32)>,
    /// On the route taken (a step behind, or the planet being played).
    pub taken: bool,
    /// The route can go here next.
    pub open: bool,
    /// Stars won on it, once freed.
    pub stars: Option<u8>,
}

/// The run's star map, a step a column.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StarView {
    pub steps: Vec<Vec<StarNode>>,
    /// The step ahead, from 1.
    pub at: u32,
    pub heading: String,
    /// The run so far ("5 planets freed, 10 stars").
    pub tally: String,
    pub purse: String,
    /// The planet just won's slime size and map area, which the cards
    /// measure the next planets against (None before the first fork).
    pub last_size: Option<f32>,
    pub last_area: Option<f32>,
    /// What heat does, for the switch's line.
    pub heat_says: String,
}

/// The map's bars, UI units (as the shop's).
const TOP: f32 = 46.0;
const BOTTOM: f32 = 62.0;
/// A Fair planet's disc on the map at most, and a card's size at most.
const NODE: f32 = 15.0;
const CARD_W: f32 = 420.0;
const CARD_H: f32 = 404.0;

/// The pip colours: Safe, Fair, Hard. Hard is a red-orange (it was the
/// amber of the stars won and the slime, and read as a reward).
pub(crate) const PIP_INKS: [Rgba; 3] = [GOOD, ACCENT, [255, 120, 76, 255]];

/// The slime's levels' colours, 0 (the gold) to 7, as `view.wgsl`'s
/// `level_rgb` paints them (keep the two in step): the star card's swatches.
pub(crate) const LEVEL_INKS: [Rgba; 8] = [
    [240, 166, 63, 255],
    [238, 112, 36, 255],
    [220, 58, 32, 255],
    [178, 26, 38, 255],
    [140, 20, 58, 255],
    [112, 26, 96, 255],
    [80, 30, 120, 255],
    [52, 22, 92, 255],
];

/// The height a card of width `cw` needs for all its facts, with the
/// pip's line: `star_card`'s steps, added up.
fn card_need(c: &Canvas, s: f32, v: &StarView, nd: &StarNode, cw: f32) -> f32 {
    let p = 20.0 * s;
    let tw = cw - 2.0 * p;
    let vw = tw - 62.0 * s;
    let row = 23.0 * s;
    // The planet's pip, name, line and rule.
    let mut y = (34.0 + 30.0 + 22.0 + 14.0 + 24.0) * s;
    y += row + 12.0 * s; // the slime
    y += row; // tough
    y += match &nd.twist {
        Some((_, line)) => 19.0 * s + 17.0 * s * c.wrap(Weight::Medium, 13.0 * s, vw, line).len().min(2) as f32 + 6.0 * s,
        None => row,
    };
    if nd.pips >= 3 {
        y += row;
    }
    if !nd.contracts.is_empty() {
        y += 8.0 * s + 20.0 * s * nd.contracts.len() as f32;
    }
    let leads = v.steps.iter().position(|st| st.iter().any(|o| o.k == nd.k && o.open)).and_then(|i| v.steps.get(i + 1)).is_some();
    // The world's row, then where it leads; the last row must sit 54
    // over the card's foot (the pay's 34 and 20 of margin).
    if leads {
        y += row;
    }
    // (2 units spare: at exactly the need the last row's `y <= limit`
    // missed by a rounding and "Then" was dropped.)
    y + 56.0 * s
}

fn pip_ink(pips: u8) -> Rgba {
    PIP_INKS[(pips.clamp(1, 3) - 1) as usize]
}

/// A lane as drawn: its rank (higher over lower), its ends, its ink, its
/// dots' radius, and the two planets' radii it stops short of.
type Lane = (u8, (f32, f32), (f32, f32), Rgba, f32, f32, f32);

/// A lane as a transit map draws one (11-28, round two): level out of `p`
/// (from `off_a` past it), one straight slant to `q`'s lane, level into
/// `q` (to `off_b` short of it), each bend rounded by up to `bend`. The
/// slant is 45 degrees where the gap allows it and steeper where it does
/// not, so a lane never doubles back into an S. Returned as a polyline
/// fine enough to walk (`along`).
fn transit(p: (f32, f32), q: (f32, f32), off_a: f32, off_b: f32, bend: f32) -> Vec<(f32, f32)> {
    let (a, b) = (p.0 + off_a, q.0 - off_b);
    if b <= a {
        return vec![];
    }
    let dy = q.1 - p.1;
    if dy.abs() < 0.5 {
        return vec![(a, p.1), (b, q.1)];
    }
    let run = dy.abs().min((b - a) * 0.6);
    let mid = (a + b) / 2.0;
    let (c1, c2) = ((mid - run / 2.0, p.1), (mid + run / 2.0, q.1));
    let slant = (run * run + dy * dy).sqrt();
    let d = bend.min((c1.0 - a) * 0.9).min(slant * 0.45).max(0.0);
    let (ux, uy) = (run / slant, dy / slant);
    let mut pts = vec![(a, p.1)];
    // A rounded corner: a quadratic from `d` before the corner to `d`
    // after it, the corner its control point.
    let mut corner = |k: (f32, f32), i: (f32, f32), o: (f32, f32)| {
        let (s0, s1) = ((k.0 - i.0 * d, k.1 - i.1 * d), (k.0 + o.0 * d, k.1 + o.1 * d));
        for j in 0..=8 {
            let t = j as f32 / 8.0;
            let u = 1.0 - t;
            pts.push((u * u * s0.0 + 2.0 * u * t * k.0 + t * t * s1.0, u * u * s0.1 + 2.0 * u * t * k.1 + t * t * s1.1));
        }
    };
    corner(c1, (1.0, 0.0), (ux, uy));
    corner(c2, (ux, uy), (1.0, 0.0));
    pts.push((b, q.1));
    pts
}

/// Points every `step` px along a polyline, from one `step` in to its end
/// (the dots a lane is drawn with).
fn along(path: &[(f32, f32)], step: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let mut left = 0.0f32;
    for w in path.windows(2) {
        let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let len = (dx * dx + dy * dy).sqrt();
        let mut t = left;
        while t <= len {
            out.push((w[0].0 + dx * t / len.max(1e-6), w[0].1 + dy * t / len.max(1e-6)));
            t += step;
        }
        left = t - len;
    }
    out
}

fn pip_name(pips: u8) -> &'static str {
    ["Safe", "Fair", "Hard"][(pips.clamp(1, 3) - 1) as usize]
}

/// A planet's disc against a Fair one's: a Hard planet is drawn half
/// again a Safe one's.
fn pip_scale(pips: u8) -> f32 {
    [0.8, 1.0, 1.2][(pips.clamp(1, 3) - 1) as usize]
}

/// A world type's palette in `canvas.wgsl` (`planet_palette`, in its
/// order) and the colour of its air, the glow at the lit
/// rim. The home world has its own (blue seas, a warm air).
fn planet_kind(biome: &str, home: bool) -> (u32, Rgba) {
    if home {
        return (8, [255, 190, 110, 255]);
    }
    match biome {
        "barrens" => (1, [255, 200, 150, 255]),
        "fen" => (2, [170, 210, 160, 255]),
        "river valley" => (3, [140, 190, 255, 255]),
        "jungle" => (4, [150, 230, 190, 255]),
        "highlands" => (5, [190, 210, 240, 255]),
        "cave" => (6, [120, 130, 200, 255]),
        "core" => (7, [230, 130, 255, 255]),
        _ => (0, [120, 170, 255, 255]),
    }
}

/// A planet's seed for its picture: from its name, so a planet looks the
/// same every time it is drawn and two planets do not.
fn planet_seed(name: &str) -> u32 {
    name.bytes().fold(2_166_136_261u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619)) >> 4
}

/// A planet drawn at `(cx, cy)`, radius `r`: a lit world of its type,
/// its own from its name's seed
/// (11-28, round two; the owner: "work in making the planets look more
/// realistic"; it was a flat disc of the biome's colour with a pale spot),
/// a thin glow of air on its lit edge, its ring in its pip's colour and
/// the pips on a dark band at its foot.
#[allow(clippy::too_many_arguments)]
fn planet(c: &mut Canvas, cx: f32, cy: f32, r: f32, look: (&str, &str, bool), pips: u8, fade: f32, s: f32) {
    let (biome, name, home) = look;
    let (kind, air) = planet_kind(biome, home);
    let ink = pip_ink(pips);
    let disc = Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r);
    if pips >= 3 {
        // A Hard planet's halo, so it reads as the dangerous one from
        // across the map.
        c.rrect(disc.inset(-3.5 * s), r + 3.5 * s, with_alpha(ink, 0.16 * fade));
    }
    // The air: a disc a little larger, toward the light (top left), so
    // the world's own picture leaves a crescent of it on the lit side.
    let g = (r * 0.08).max(1.2 * s);
    c.rrect(Rect::new(disc.x - g * 1.4, disc.y - g * 1.4, disc.w + g * 2.0, disc.h + g * 2.0), r + g, with_alpha(air, 0.4 * fade));
    c.planet(disc, kind, planet_seed(name), 0.0, (255.0 * fade.clamp(0.0, 1.0)) as u8);
    c.outline(disc.inset(-1.5 * s), r + 1.5 * s, (if pips >= 3 { 2.0 } else { 1.4 }) * s, with_alpha(ink, 0.85 * fade));
    let pr = (r * 0.11).max(1.2 * s);
    let gap = pr * 2.8;
    let w0 = cx - gap * (pips as f32 - 1.0) / 2.0;
    let py = cy + r * 0.62;
    c.rrect(Rect::new(w0 - pr * 2.0, py - pr * 1.9, gap * (pips as f32 - 1.0) + pr * 4.0, pr * 3.8), pr * 1.9, [6, 8, 12, (150.0 * fade) as u8]);
    for p in 0..pips {
        let px = w0 + gap * p as f32;
        c.rrect(Rect::new(px - pr, py - pr, 2.0 * pr, 2.0 * pr), pr, with_alpha([240, 244, 248, 255], 0.9 * fade));
    }
}

/// The rescue contract's badge (11-28): your squad's sign in its cream on
/// a dark disc, at `(cx, cy)`, radius `r`, so a Rescue planet reads on the
/// map before its card is opened.
fn rescue_badge(c: &mut Canvas, cx: f32, cy: f32, r: f32, fade: f32, s: f32) {
    let ink = crate::world::ui::RESCUE;
    let disc = Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r);
    c.rrect(disc.inset(-s), r + s, [8, 11, 14, (230.0 * fade) as u8]);
    c.outline(disc, r, 1.3 * s, with_alpha(ink, fade));
    let d = r * 1.3;
    c.icon(Icon::Group, (cx - d / 2.0, cy - d / 2.0), d, with_alpha(ink, fade));
}

/// "+30%", "-20%" or "same": `now` against `last`, and its colour (more
/// is the warning's, less the good's).
fn change(now: f32, last: f32) -> (String, Rgba) {
    let f = now / last.max(1e-3);
    if (f - 1.0).abs() < 0.05 {
        ("same as last".into(), MUTED)
    } else if f >= 1.95 {
        (format!("{f:.1}x the last"), PIP_INKS[2])
    } else if f > 1.0 {
        (format!("+{:.0}% vs last", (f - 1.0) * 100.0), WARN)
    } else {
        (format!("-{:.0}% vs last", (1.0 - f) * 100.0), GOOD)
    }
}

/// "2" or "2-3" hits.
fn hits(b: f32) -> String {
    if b.fract() < 0.05 || b.fract() > 0.95 {
        format!("{:.0}", b.round())
    } else {
        format!("{:.0}-{:.0}", b.floor(), b.ceil())
    }
}

impl StartMenu {
    /// The page's rows for the keyboard: the planets the route can go to,
    /// then heat, fly and give up.
    pub(super) fn star_rows(&self) -> Vec<Hit> {
        let Some(v) = self.stars.as_ref() else { return vec![Hit::EndRun] };
        let open = v.steps.get(v.at as usize - 1).map_or(Vec::new(), |st| st.iter().filter(|n| n.open).map(|n| Hit::Star(n.k)).collect());
        open.into_iter().chain([Hit::Heat, Hit::Next, Hit::EndRun]).collect()
    }

    /// Picks planet `k` of the step ahead (heat off again).
    pub(super) fn pick_star(&mut self, k: u8) {
        if self.star_pick != Some(k) {
            self.heat = false;
        }
        self.star_pick = Some(k);
        if let Some(i) = self.rows().iter().position(|&h| h == Hit::Star(k)) {
            self.focus = i;
        }
    }

    /// The star map, drawn whole on one screen: the route across the top,
    /// the planets to pick from as cards under it.
    pub(super) fn stars_page(&mut self, c: &mut Canvas, s: f32, focus: Option<Hit>) {
        let Some(v) = self.stars.clone() else { return };
        let (sw, sh) = (c.screen.0 as f32, c.screen.1 as f32);
        let x = 24.0 * s;
        let hover = self.hover;
        let hot = |r: Rect| hover.is_some_and(|p| r.contains(p));
        let here = v.steps.get(v.at as usize - 1).cloned().unwrap_or_default();
        // The pick: kept while it is open, else the Fair planet if it is,
        // else the first open.
        if !self.star_pick.is_some_and(|k| here.iter().any(|n| n.k == k && n.open)) {
            self.star_pick = here.iter().find(|n| n.open && n.k == 0).or_else(|| here.iter().find(|n| n.open)).map(|n| n.k);
            self.heat = false;
        }
        // A keyboard row on a planet picks it.
        if let Some(Hit::Star(k)) = focus {
            if self.star_pick != Some(k) {
                self.star_pick = Some(k);
                self.heat = false;
            }
        }
        let pick = self.star_pick;
        // The choices, in their lanes' order down the map, so the cards
        // read left to right as the map does top to bottom.
        let mut open: Vec<StarNode> = here.iter().filter(|n| n.open).cloned().collect();
        open.sort_by(|a, b| a.lane.total_cmp(&b.lane));

        c.rrect(Rect::new(0.0, 0.0, sw, sh), 0.0, [7, 9, 14, 255]);
        // A few faint stars behind the map, fixed by the screen.
        let mut z: u32 = 0x9E37_79B9;
        for _ in 0..140 {
            z ^= z << 13;
            z ^= z >> 17;
            z ^= z << 5;
            let px = (z % 10_000) as f32 / 10_000.0 * sw;
            z ^= z << 13;
            z ^= z >> 17;
            z ^= z << 5;
            let py = (z % 10_000) as f32 / 10_000.0 * sh;
            let r = (1.0 + (z >> 28) as f32 * 0.12) * s;
            c.rrect(Rect::new(px, py, r, r), r / 2.0, [200, 210, 230, 20 + (z >> 26) as u8 % 40]);
        }

        // The top bar: the heading, the run so far, the points.
        let top = TOP * s;
        c.rrect(Rect::new(0.0, 0.0, sw, top), 0.0, [8, 11, 14, 236]);
        c.rrect(Rect::new(0.0, top - s.max(1.0), sw, s.max(1.0)), 0.0, EDGE);
        let purse_w = c.text(Weight::SemiBold, 20.0 * s, (sw - x, 30.0 * s), Align::Right, &v.purse, ACCENT);
        let head_w = c.text_fit(Weight::SemiBold, 19.0 * s, (x, 30.0 * s), Align::Left, &v.heading, sw - 2.0 * x - purse_w - 24.0 * s, TEXT);
        let tx = x + head_w + 18.0 * s;
        if sw - x - purse_w - 24.0 * s - tx > 80.0 * s {
            c.text_fit(Weight::Medium, 15.0 * s, (tx, 30.0 * s), Align::Left, &v.tally, sw - x - purse_w - 24.0 * s - tx, MUTED);
        }

        // The map over the cards: the cards take what they need, up to
        // three fifths of the screen, the map the rest.
        let by = sh - BOTTOM * s;
        let gap = 16.0 * s;
        let body = Rect::new(x, top + gap, sw - 2.0 * x, by - top - 2.0 * gap);
        // As tall as the fullest card's facts need (11-28: a card was
        // CARD_H whatever it held, and two Fair cards without a twist were
        // empty below their facts for a third of their height), and never
        // more than CARD_H or three fifths of the page.
        let n = open.len().max(1) as f32;
        let cw = (CARD_W * s).min((body.w - gap * (n - 1.0)) / n);
        let need = open.iter().map(|nd| card_need(c, s, &v, nd, cw)).fold(0.0f32, f32::max);
        let card_h = if open.is_empty() { 0.0 } else { need.min(CARD_H * s).min(body.h * 0.62) };
        let about = card_h >= need - 1.0;
        let map = Rect::new(body.x, body.y, body.w, body.h - card_h - if open.is_empty() { 0.0 } else { gap });
        let hover_node = self.route_map(c, s, &v, map, pick, focus);
        // Hovering a planet names it, and what it is.
        if let Some((cx, cy, r, nd)) = hover_node {
            let tip = format!("{} · {} · the {} · {}", pip_name(nd.pips), nd.name, nd.slime.trim_start_matches("The "), nd.biome);
            let tw = c.atlas.measure(Weight::Medium, 13.5 * s, &tip) + 20.0 * s;
            let tx = (cx - tw / 2.0).clamp(x, sw - x - tw);
            let tr = Rect::new(tx, cy - r - 36.0 * s, tw, 26.0 * s);
            c.panel(tr, 7.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
            c.text(Weight::Medium, 13.5 * s, (tr.x + 10.0 * s, tr.y + 17.5 * s), Align::Left, &tip, TEXT);
        }

        // The cards: one a planet the route can go to.
        if open.is_empty() {
            c.text(Weight::Medium, 15.0 * s, (sw / 2.0, map.bottom() - 30.0 * s), Align::Centre, "No planet to pick from here.", MUTED);
        }
        let x0 = body.x + (body.w - cw * n - gap * (n - 1.0)) / 2.0;
        // What the cards' bars are measured on: the biggest slime among
        // them and the last planet's.
        let most = open.iter().map(|o| o.size).chain(v.last_size).fold(0.0f32, f32::max).max(1e-3);
        for (j, nd) in open.iter().enumerate() {
            let r = Rect::new(x0 + j as f32 * (cw + gap), map.bottom() + gap, cw, card_h);
            let picked = Some(nd.k) == pick;
            self.star_card(c, s, &v, nd, r, (picked, hot(r), focus == Some(Hit::Star(nd.k)), about), most);
            self.hits.push((r, Hit::Star(nd.k)));
        }

        // The bottom bar: fly there, heat, give up.
        c.rrect(Rect::new(0.0, by, sw, sh - by), 0.0, [8, 11, 14, 236]);
        c.rrect(Rect::new(0.0, by, sw, s.max(1.0)), 0.0, EDGE);
        let picked = here.iter().find(|n| Some(n.k) == pick);
        let next = match picked {
            Some(nd) => format!("Fly to {}", nd.name),
            None => "Pick a planet".to_string(),
        };
        let end = "Give up the run";
        let bh = 40.0 * s;
        let bt = by + (BOTTOM * s - bh) / 2.0;
        let wn = c.atlas.measure(Weight::SemiBold, 18.0 * s, &next) + 36.0 * s;
        self.item(Rect::new(x, bt, wn, bh), &next, "", Hit::Next, true, focus == Some(Hit::Next), c, s);
        // Heat: a switch for the planet picked.
        let on = self.heat;
        let label = match (on, picked) {
            (true, Some(nd)) => format!("Heat on: pays {}", nd.heat_pay),
            (true, None) => "Heat on".to_string(),
            (false, _) => "Heat off".to_string(),
        };
        let lw = c.atlas.measure(Weight::SemiBold, 15.0 * s, &label).max(c.atlas.measure(Weight::Medium, 12.0 * s, &v.heat_says));
        let hr = Rect::new(x + wn + 10.0 * s, bt, (60.0 * s + lw + 14.0 * s).min(sw * 0.4), bh);
        let lit = hot(hr) || focus == Some(Hit::Heat);
        c.panel(hr, 8.0 * s, if lit { BUTTON_HOVER_TOP } else { BUTTON_TOP }, if lit { BUTTON_HOVER_BOTTOM } else { BUTTON_BOTTOM }, 1.0, if on { with_alpha(BAD, 0.8) } else { [255, 255, 255, 30] });
        if focus == Some(Hit::Heat) {
            c.outline(hr.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
        }
        let knob = Rect::new(hr.x + 12.0 * s, hr.y + (bh - 20.0 * s) / 2.0, 34.0 * s, 20.0 * s);
        c.rrect(knob, 10.0 * s, if on { with_alpha(BAD, 0.85) } else { [70, 78, 90, 255] });
        let kx = if on { knob.right() - 18.0 * s } else { knob.x + 2.0 * s };
        c.rrect(Rect::new(kx, knob.y + 2.0 * s, 16.0 * s, 16.0 * s), 8.0 * s, TEXT);
        let tx = knob.right() + 12.0 * s;
        c.text_fit(Weight::SemiBold, 15.0 * s, (tx, hr.y + 17.0 * s), Align::Left, &label, hr.right() - tx - 8.0 * s, if on { BAD } else { TEXT });
        c.text_fit(Weight::Medium, 12.0 * s, (tx, hr.y + 32.0 * s), Align::Left, &v.heat_says, hr.right() - tx - 8.0 * s, MUTED);
        self.hits.push((hr, Hit::Heat));
        // Giving up takes a second click (the store review, 12-16).
        let we = self.give_up_button(hr.right() + 10.0 * s, bt, bh, end, focus == Some(Hit::EndRun), c, s);
        // A word from the game (a contract kept) in the hint's place; once
        // Give up is armed, what its second click does.
        let (hint, ink) = match &self.notice {
            _ if self.give_up_armed => ("Give up this run? Click Yes to end it  ·  any other click keeps it going", BAD),
            Some(n) => (n.as_str(), GOOD),
            None => ("Click a card or a lit planet  ·  H heat  ·  Enter flies, then its shop", MUTED),
        };
        let hx = hr.right() + we + 34.0 * s;
        if sw - hx - x > 60.0 * s {
            c.text_fit(Weight::Medium, 13.5 * s, (hx, by + BOTTOM * s / 2.0 + 5.0 * s), Align::Left, hint, sw - hx - x, ink);
        }
    }

    /// The route across the top: a column a step, the slime named over
    /// it, the planets in their lanes and the lanes between. Returns the
    /// planet under the pointer (its centre, radius and node).
    fn route_map(&mut self, c: &mut Canvas, s: f32, v: &StarView, map: Rect, pick: Option<u8>, focus: Option<Hit>) -> Option<(f32, f32, f32, StarNode)> {
        let hover = self.hover;
        let n = v.steps.len().max(1);
        let at_step = v.at as usize;
        let col = map.w / n as f32;
        // Each column's head: its step and its slime (a step's planets
        // share it; each named under its planet where they don't).
        let head = 34.0 * s;
        let foot = 26.0 * s;
        let ny0 = map.y + head + 8.0 * s;
        let ny1 = map.bottom() - foot;
        let node = (NODE * s).min(col * 0.2).min((ny1 - ny0) / 7.0).max(4.0 * s);
        // Each planet on its lane's line, in its step's column (11-28,
        // round two). #920 set each a little off both, by a fixed jitter,
        // so the map read as a route and not a table; the owner, 15:02Z:
        // "The wobbliness of a looks very artificial and I don't like it
        // at all", and of the even lattice before it, "the perfectly
        // aligned sharp angles". So the planets stand in rows again and
        // the lanes between them are a transit map's: level, one straight
        // slant to change lane, rounded at each bend (`transit`).
        // Names under the planets only where the lanes leave room for
        // them (at a large UI size the map is short, and the cards name
        // the planets to pick from anyway).
        let roomy = (ny1 - ny0) * 0.42 > node * 2.4 + 30.0 * s;
        let at = |step: usize, lane: f32| (map.x + col * (step as f32 + 0.5), ny0 + (ny1 - ny0) * (0.5 + 0.42 * lane));
        // Fog ahead (the owner's pick, 15:02Z, "Go with option B"): the
        // step ahead and the two after it are charted; past them, up to
        // the home world, each planet is a faint dot with no lanes, and
        // the map says so. `fogged(i)`: step `i` (from 0) is in the fog.
        let fog_from = at_step + 2;
        let fogged = |i: usize| i >= fog_from && i + 1 < n;
        let shared = |step: &[StarNode]| step.first().filter(|f| step.iter().all(|o| o.slime == f.slime)).map(|f| f.slime.trim_start_matches("The ").to_string());
        // The step ahead's column was lit by a band (11-26); with the
        // planets off their grid, the band and bold heads read as a
        // table's column, so the heads are quiet and the band is gone:
        // the route's arrows say where you can go.
        for (i, step) in v.steps.iter().enumerate() {
            let cx = map.x + col * (i as f32 + 0.5);
            let now = i + 1 == at_step;
            let past = i + 1 < at_step;
            let ink = if now { TEXT } else if past { with_alpha(MUTED, 0.45) } else { with_alpha(MUTED, 0.75) };
            c.text(Weight::SemiBold, 12.0 * s, (cx, map.y + 14.0 * s), Align::Centre, &(i + 1).to_string(), if now { ACCENT } else { ink });
            let name = if i + 1 == n { "Home world".to_string() } else if fogged(i) { String::new() } else { shared(step).unwrap_or_default() };
            c.text_fit(Weight::Medium, 13.0 * s, (cx, map.y + 30.0 * s), Align::Centre, &name, col - 6.0 * s, ink);
        }
        // The lanes: curves from each planet to those it leads to (out
        // and in level, so a lane leaves a planet forward). The route
        // taken a solid bright trail; the ways on from here solid, in
        // their planet's colour, each with an arrowhead; the picked one's
        // ways on after it dotted; the rest faint dots that fade with the
        // steps ahead.
        let mut lanes: Vec<Lane> = Vec::new();
        for (i, step) in v.steps.iter().enumerate() {
            let Some(next) = v.steps.get(i + 1) else { break };
            if fogged(i) || fogged(i + 1) {
                continue;
            }
            for a in step {
                for b in next.iter().filter(|b| a.to.contains(&b.k)) {
                    let (p, q) = (at(i, a.lane), at(i + 1, b.lane));
                    let (ra, rb) = (node * pip_scale(a.pips), node * pip_scale(b.pips));
                    let (rank, ink, r) = if a.taken && b.taken {
                        (3, [220, 228, 240, 210], 2.4 * s)
                    } else if a.taken && b.open && i + 2 == at_step {
                        if Some(b.k) == pick { (4, with_alpha(pip_ink(b.pips), 0.95), 2.6 * s) } else { (2, with_alpha(pip_ink(b.pips), 0.45), 2.0 * s) }
                    } else if a.open && Some(a.k) == pick && i + 1 == at_step {
                        (1, [200, 212, 228, 120], 1.9 * s)
                    } else {
                        let ahead = (i + 1).saturating_sub(at_step) as f32;
                        (0, with_alpha([150, 160, 180, 255], (0.16 * 0.82f32.powf(ahead)).max(0.06)), 1.5 * s)
                    };
                    lanes.push((rank, p, q, ink, r, ra, rb));
                }
            }
        }
        lanes.sort_by_key(|l| l.0);
        for (rank, p, q, ink, r, ra, rb) in lanes {
            // The lane: level out of `p` and into `q`, from just off one
            // planet's edge to just off the other's (an arrow's tip
            // further off, past the picked planet's ring).
            let tip = if rank == 2 || rank == 4 { rb + 9.0 * s } else { rb + 4.0 * s };
            let path = transit(p, q, ra + 4.0 * s, tip, 10.0 * s);
            // Solid (dots overlapping) for the route and the ways on, a
            // dot every 7 px for the rest.
            let step_px = if rank >= 2 { r * 0.7 } else { 7.0 * s };
            let mut end = q;
            for pt in along(&path, step_px) {
                end = pt;
                c.rrect(Rect::new(pt.0 - r, pt.1 - r, 2.0 * r, 2.0 * r), r, ink);
            }
            // The arrowhead: a chevron at the line's end, toward `q`.
            if (rank == 2 || rank == 4) && end != q {
                let (dx, dy) = (q.0 - end.0, q.1 - end.1);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                let (ux, uy) = (dx / l, dy / l);
                let tipx = (end.0 + ux * 3.0 * s, end.1 + uy * 3.0 * s);
                let head = 9.0 * s;
                for side in [-1.0f32, 1.0] {
                    // Back from the tip at 35 degrees each side.
                    let (c35, s35) = (0.819f32, 0.574 * side);
                    let (bx, by) = (-(ux * c35 - uy * s35), -(ux * s35 + uy * c35));
                    let m = (head / (r * 0.7)).max(2.0) as usize;
                    for j in 0..=m {
                        let f = j as f32 / m as f32 * head;
                        c.rrect(Rect::new(tipx.0 + bx * f - r, tipx.1 + by * f - r, 2.0 * r, 2.0 * r), r, ink);
                    }
                }
            }
        }
        // The fog: from its first column to the home world, one faint
        // dashed line in the home world's gold (the way is known to end
        // there), and its words over it.
        if fog_from + 1 < n {
            let (fx, hx, my) = (map.x + col * fog_from as f32, at(n - 1, 0.0).0, at(0, 0.0).1);
            let home_r = node * 1.2 * 1.5;
            let gold = with_alpha(WARN, 0.3);
            let d = (1.4 * s).max(1.0);
            let mut x = fx;
            while x < hx - home_r - 8.0 * s {
                c.rrect(Rect::new(x - d, my - d, 2.0 * d, 2.0 * d), d, gold);
                x += 11.0 * s;
            }
            let words = if hx - fx > 260.0 * s { "Uncharted until you get closer" } else { "Uncharted" };
            c.text_fit(Weight::Medium, 12.5 * s, ((fx + hx - home_r) / 2.0, my - (ny1 - ny0) * 0.21), Align::Centre, words, hx - fx - home_r, with_alpha(MUTED, 0.7));
        }
        // The planets.
        let mut hover_node = None;
        for (i, step) in v.steps.iter().enumerate() {
            let named = shared(step).is_none();
            for nd in step {
                let (cx, cy) = at(i, nd.lane);
                let home = i + 1 == n;
                if fogged(i) {
                    let d = 2.5 * s;
                    c.rrect(Rect::new(cx - d, cy - d, 2.0 * d, 2.0 * d), d, [150, 160, 180, 40]);
                    continue;
                }
                let rad = node * pip_scale(nd.pips) * if home { 1.5 } else { 1.0 };
                let r = Rect::new(cx - rad, cy - rad, 2.0 * rad, 2.0 * rad);
                let ink = pip_ink(nd.pips);
                let past = (i + 1) < at_step;
                let now = i + 1 == at_step;
                let picked = now && Some(nd.k) == pick;
                // The far future fades a step at a time toward the home
                // world (it was 0.55 for every step ahead).
                let ahead = (i + 1).saturating_sub(at_step) as f32;
                let fade: f32 = if nd.open || nd.taken || home { 1.0 } else if past { 0.22 } else { (0.7 * 0.86f32.powf(ahead - 1.0)).max(0.3) };
                if picked {
                    c.rrect(r.inset(-8.0 * s), rad + 8.0 * s, with_alpha(ink, 0.2));
                    c.outline(r.inset(-6.0 * s), rad + 6.0 * s, 2.0 * s, ink);
                } else if (nd.open && hover.is_some_and(|p| r.inset(-8.0 * s).contains(p))) || (now && focus == Some(Hit::Star(nd.k))) {
                    c.outline(r.inset(-5.0 * s), rad + 5.0 * s, 1.5 * s, with_alpha(ink, 0.8));
                }
                // The planet just won: where the route stands, "You" over
                // it (where the lanes leave room).
                if nd.taken && i + 2 == at_step {
                    c.outline(r.inset(-5.0 * s), rad + 5.0 * s, 1.5 * s, [236, 240, 244, 200]);
                    if roomy && cy - rad - 14.0 * s > map.y + head {
                        c.text(Weight::SemiBold, 11.5 * s, (cx, cy - rad - 10.0 * s), Align::Centre, "YOU", WARN);
                    }
                }
                planet(c, cx, cy, rad, (&nd.biome, &nd.name, home), nd.pips, fade, s);
                if nd.rescue {
                    rescue_badge(c, cx + rad * 0.78, cy - rad * 0.78, (rad * 0.62).max(6.0 * s), fade, s);
                }
                // Under it: its stars once freed; the planets to pick
                // from, their names; a column of mixed slimes, each one's.
                let below = cy + rad + if nd.open && now { 22.0 } else { 14.0 } * s;
                match nd.stars {
                    Some(st) if nd.taken => {
                        let d = (11.0 * s).min(col / 3.4);
                        let x0 = cx - 1.5 * d;
                        for k in 0..3u8 {
                            let (icon, ink) = if k < st { (Icon::Star, WARN) } else { (Icon::StarOpen, [255, 255, 255, 70]) };
                            c.icon(icon, (x0 + k as f32 * d, cy + rad + 4.0 * s), d, ink);
                        }
                    }
                    _ if nd.open && now && roomy => {
                        c.text_fit(Weight::SemiBold, 12.5 * s, (cx, below), Align::Centre, &nd.name, col - 4.0 * s, if picked { TEXT } else { with_alpha(TEXT, 0.8) });
                    }
                    _ if named && !past && roomy => {
                        c.text_fit(Weight::Medium, 11.5 * s, (cx, below), Align::Centre, nd.slime.trim_start_matches("The "), col - 4.0 * s, with_alpha(MUTED, fade.max(0.7)));
                    }
                    _ => {}
                }
                if nd.open && now {
                    self.hits.push((r.inset(-8.0 * s), Hit::Star(nd.k)));
                }
                if hover.is_some_and(|p| r.inset(-6.0 * s).contains(p)) {
                    hover_node = Some((cx, cy, rad, nd.clone()));
                }
            }
        }
        hover_node
    }

    /// One planet to pick from, as a card: what it is, how it differs,
    /// what it pays.
    #[allow(clippy::too_many_arguments)]
    /// `look`: picked, hovered, focused, and room for the pip's line.
    fn star_card(&mut self, c: &mut Canvas, s: f32, v: &StarView, nd: &StarNode, r: Rect, look: (bool, bool, bool, bool), most: f32) {
        let (picked, lit, focused, about) = look;
        let ink = pip_ink(nd.pips);
        c.shadow(r, 14.0 * s, 20.0 * s, 6.0 * s, SHADOW);
        let (t, b) = if lit && !picked { (BUTTON_HOVER_TOP, PANEL_BOTTOM) } else { (PANEL_TOP, PANEL_BOTTOM) };
        c.panel(r, 14.0 * s, t, b, 1.0, if picked { with_alpha(ink, 0.9) } else { EDGE });
        if picked {
            c.outline(r.inset(-3.0 * s), 17.0 * s, 2.0 * s, ink);
        } else if focused {
            c.outline(r.inset(-3.0 * s), 17.0 * s, 1.5 * s, ACCENT);
        }
        // Its colour along the top.
        c.rrect(Rect::new(r.x + 18.0 * s, r.y, r.w - 36.0 * s, 4.0 * s), 2.0 * s, ink);
        let p = 20.0 * s;
        let px = r.x + p;
        let tw = r.w - 2.0 * p;
        // Its planet at the top right.
        let pr = 21.0 * s;
        planet(c, r.right() - p - pr, r.y + 24.0 * s + pr, pr, (&nd.biome, &nd.name, false), nd.pips, 1.0, s);
        let nw = tw - 2.0 * pr - 12.0 * s;
        let mut y = r.y + 34.0 * s;
        let pw = c.text(Weight::SemiBold, 14.0 * s, (px, y), Align::Left, &pip_name(nd.pips).to_uppercase(), ink);
        if nd.rescue {
            // A rescue planet says so at the card's top, as its pip does
            // (11-28: it showed only as the twist's line and a bonus row).
            let tx = px + pw + 10.0 * s;
            rescue_badge(c, tx + 7.0 * s, y - 5.0 * s, 8.0 * s, 1.0, s);
            c.text(Weight::SemiBold, 14.0 * s, (tx + 19.0 * s, y), Align::Left, "RESCUE", crate::world::ui::RESCUE);
        }
        y += 30.0 * s;
        c.text_fit(Weight::SemiBold, 24.0 * s, (px, y), Align::Left, &nd.name, nw, TEXT);
        // Its pip's line in words, where the card has its full height (the
        // facts under it say the same in numbers, and come first).
        if about {
            y += 22.0 * s;
            c.text_fit(Weight::Medium, 13.5 * s, (px, y), Align::Left, &nd.about, tw, MUTED);
        }
        y += 14.0 * s;
        c.rrect(Rect::new(px, y, tw, s.max(1.0)), 0.0, [255, 255, 255, 22]);
        y += 24.0 * s;

        // The pay at the foot; the facts fill what is left above it.
        let foot = r.bottom() - 20.0 * s;
        let limit = foot - 34.0 * s;
        let lw = 62.0 * s;
        let vx = px + lw;
        let vw = tw - lw;
        let row = 23.0 * s;
        // A fact: its label, its words, and a note at the right.
        let fact = |c: &mut Canvas, y: f32, label: &str, words: &str, note: Option<(&str, Rgba)>, ink: Rgba| {
            c.text(Weight::Medium, 13.0 * s, (px, y), Align::Left, label, MUTED);
            let nw = note.map_or(0.0, |(n, k)| c.text(Weight::SemiBold, 13.5 * s, (px + tw, y), Align::Right, n, k) + 10.0 * s);
            c.text_fit(Weight::Medium, 14.5 * s, (vx, y), Align::Left, words, vw - nw, ink);
        };
        // The slime: its name, its size on the last planet's and a bar.
        if y + 14.0 * s <= limit {
            let note = v.last_size.map(|l| change(nd.size, l));
            fact(c, y, "Slime", &nd.slime, note.as_ref().map(|(t, k)| (t.as_str(), *k)), TEXT);
            let bar = Rect::new(vx, y + 8.0 * s, vw, 5.0 * s);
            c.bar(bar, nd.size / most, with_alpha(ink, 0.85), [255, 255, 255, 18]);
            if let Some(l) = v.last_size {
                // The last planet's size, a tick on the bar.
                let tx = bar.x + bar.w * (l / most).clamp(0.0, 1.0);
                c.rrect(Rect::new(tx - 1.0 * s, bar.y - 3.0 * s, 2.0 * s, bar.h + 6.0 * s), s, [236, 240, 244, 200]);
            }
            y += row + 12.0 * s;
        }
        if y <= limit {
            if nd.level_top == 0 {
                fact(c, y, "Tough", &format!("each bit takes {} hit{}", hits(nd.hits), if nd.hits < 1.05 { "" } else { "s" }), None, TEXT);
            } else {
                // The slime's levels as the world colours them, lowest to
                // its home crystal's, then the hits from the orange to the
                // darkest (11-28: the card gave the orange's alone, and the
                // colours that say how tough a crystal is were not on it).
                c.text(Weight::Medium, 13.0 * s, (px, y), Align::Left, "Tough", MUTED);
                let d = 10.0 * s;
                let mut sx = vx;
                for l in 0..=nd.level_top.min(7) {
                    c.rrect(Rect::new(sx, y - 9.5 * s, d, d), 2.5 * s, LEVEL_INKS[l as usize]);
                    sx += d + 3.0 * s;
                }
                let words = format!("{} to {} hits", hits(nd.hits).split('-').next().unwrap_or("1"), hits(nd.top_hits).rsplit('-').next().unwrap_or("1"));
                c.text_fit(Weight::Medium, 14.5 * s, (sx + 5.0 * s, y), Align::Left, &words, vx + vw - sx - 5.0 * s, TEXT);
            }
            y += row;
        }
        // The twist: its name, then its line in up to two lines.
        if y <= limit {
            match &nd.twist {
                Some((name, line)) => {
                    if nd.rescue {
                        fact(c, y, "Rescue", "two squads dug in under the slime", None, crate::world::ui::RESCUE);
                    } else {
                        fact(c, y, "Twist", name, None, crate::world::ui::TWIST);
                    }
                    y += 19.0 * s;
                    // A third line's words join the second and end in an
                    // ellipsis: at 4K, 250% the wind's line stopped on
                    // "Stand" with nothing to say it went on (11-27 review).
                    let mut lines = c.wrap(Weight::Medium, 13.0 * s, vw, line);
                    if lines.len() > 2 {
                        let rest = lines.split_off(1).join(" ");
                        lines.push(rest);
                    }
                    for l in lines {
                        if y > limit + 4.0 * s {
                            break;
                        }
                        c.text_fit(Weight::Medium, 13.0 * s, (vx, y), Align::Left, &l, vw, MUTED);
                        y += 17.0 * s;
                    }
                    y += 6.0 * s;
                }
                None => {
                    fact(c, y, "Twist", "none", None, MUTED);
                    y += row;
                }
            }
        }
        if nd.pips >= 3 && y <= limit {
            c.icon(Icon::Star, (px, y - 12.0 * s), 14.0 * s, WARN);
            c.text_fit(Weight::Medium, 14.0 * s, (vx, y), Align::Left, "A rare card waits in its shop", vw, WARN);
            y += row;
        }
        // The bonus goals (contracts): each with its pay.
        if !nd.contracts.is_empty() && y + 4.0 * s <= limit {
            y += 4.0 * s;
            c.text(Weight::Medium, 13.0 * s, (px, y), Align::Left, "Bonus", MUTED);
            for (name, pay) in &nd.contracts {
                if y > limit {
                    break;
                }
                let pw = c.text(Weight::SemiBold, 14.0 * s, (px + tw, y), Align::Right, &format!("+{pay}"), ACCENT);
                c.text_fit(Weight::Medium, 14.0 * s, (vx, y), Align::Left, name, vw - pw - 10.0 * s, TEXT);
                y += 20.0 * s;
            }
            y += 4.0 * s;
        }
        // The world and its map's size.
        if y <= limit {
            let note = v.last_area.map(|l| change(nd.area, l));
            let world = format!("{}{}", nd.biome[..1].to_uppercase(), &nd.biome[1..]);
            fact(c, y, "World", &world, note.as_ref().map(|(t, k)| (format!("map {t}"), *k)).as_ref().map(|(t, k)| (t.as_str(), *k)), TEXT);
            y += row;
        }
        // Where it leads: the next step's planets, by difficulty.
        let next = v.steps.iter().position(|st| st.iter().any(|o| o.k == nd.k && o.open)).and_then(|i| v.steps.get(i + 1));
        if let Some(next) = next.filter(|_| y <= limit) {
            c.text(Weight::Medium, 13.0 * s, (px, y), Align::Left, "Then", MUTED);
            let mut tx = vx;
            let mut to: Vec<&StarNode> = next.iter().filter(|o| nd.to.contains(&o.k)).collect();
            to.sort_by_key(|o| o.pips);
            for (k, o) in to.iter().enumerate() {
                if k > 0 {
                    tx += c.text(Weight::Medium, 14.0 * s, (tx, y), Align::Left, if k + 1 == to.len() { " or " } else { ", " }, MUTED);
                }
                tx += c.text(Weight::SemiBold, 14.0 * s, (tx, y), Align::Left, pip_name(o.pips), pip_ink(o.pips));
            }
        }
        // The pay.
        let pay = if picked && self.heat { nd.heat_pay } else { nd.pay };
        let w = c.text(Weight::SemiBold, 24.0 * s, (px, foot), Align::Left, &format!("+{pay}"), if picked && self.heat { BAD } else { ACCENT });
        let says = if picked && self.heat { "points for a two-star win, with heat" } else { "points for a two-star win" };
        c.text_fit(Weight::Medium, 13.5 * s, (px + w + 10.0 * s, foot - 1.0 * s), Align::Left, says, tw - w - 10.0 * s, MUTED);
    }
}
