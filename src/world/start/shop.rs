//! The run's shop and the gun range's armory: one screen at every UI size,
//! never scrolled (the owner's pick, 11-15 19:37Z, "Shop B" of the blind
//! pair in `Reports/menu-layout-research-2026-11-15/`).
//!
//! A top bar says where the run is going and holds the points. Under it
//! the carried gun's slots and the bag stay pinned, so a card can always
//! be dragged into the gun. Then tabs over one counter: Cards, Guns,
//! Squad, Buildings and Tools in a run; Guns, Bullets and the two shelves
//! of modifiers in the gun range, whose bullets sit in a grid of shape by
//! payload. A pane at the right tells the picked thing in full and holds
//! its button (Buy, Put it in the gun, Take it out). A click picks; Enter
//! or the button buys; a drag from the counter or the bag onto a slot
//! buys and places in one move. The bottom bar holds Land and Give up
//! (the range: The gun range, Leave, and the range's five tools).
//!
//! Until then the shop was one long page: the upgrades in a grid with
//! Buildings and Tools as folders, the armory beside it. At 200% it
//! scrolled, and the box describing a card had scrolled away by the time
//! the card was in view (the owner, 17:31Z: "When you click on any of the
//! bullets you can't read the descriptions ... Having to scroll is
//! horrible").

use super::*;

/// The shop's top and bottom bars, UI units.
const TOP: f32 = 46.0;
const BOTTOM: f32 = 62.0;
/// The bench's column of row names (Gun, Bag).
const LABEL: f32 = 46.0;
/// The fused shots' frames, shot by shot (cycled), and the every-shot
/// cards' (the owner's pick B, 2026-11-24).
const SHOT_INKS: [Rgba; 4] = [[96, 190, 255, 255], [255, 126, 182, 255], [182, 156, 255, 255], [150, 214, 120, 255]];
const EVERY_INK: Rgba = [63, 208, 191, 255];
/// The space between tiles.
const GAP: f32 = 8.0;
/// The row of loadout cards over the bench (2026-11-27): its height, the
/// widest a card gets, and the "New loadout" card's width.
const RAIL_H: f32 = 44.0;
const RAIL_LOW: f32 = 30.0;
const RAIL_MAX: f32 = 250.0;
const RAIL_NEW: f32 = 128.0;
/// An owned thing's card on the Owned tab: its height and least width.
const OWNED_H: f32 = 84.0;
const OWNED_W: f32 = 300.0;
/// An upgrade tile: a little wider than tall, so a two-word name fits at
/// 12.5 units (the old grid's tiles were 78 square with names at 11.5).
const TILE_W: f32 = 100.0;
const TILE_H: f32 = 78.0;
/// The narrowest a bag card gets before the bag turns pages.
const CARD_MIN: f32 = 84.0;
/// The widest a card on the counter is stretched to.
const CARD_MAX: f32 = 210.0;
/// The gun table's rows: as tall as this, down to the least, then pages.
const ROW: f32 = 30.0;
const ROW_LEAST: f32 = 22.0;
/// The pager's strip under a paged counter.
const PAGER: f32 = 36.0;
/// A shelf row on the counter (Look D, 2026-11-20): its height, and the
/// least width of a column of them.
const SHELF_H: f32 = 74.0;
/// The tallest a shelf row grows when the counter has room (`shelf`).
const SHELF_TALL: f32 = 112.0;
const SHELF_W: f32 = 420.0;
/// The hand of cards (`hand`): at most this many offers, each card at
/// least `HAND_LEAST` and at most `HAND_W` wide, `HAND_TALL` times as
/// tall as wide, and the least height that shows a card whole.
const HAND_MOST: usize = 6;
const HAND_LEAST: f32 = 170.0;
const HAND_W: f32 = 250.0;
const HAND_TALL: f32 = 1.15;
const HAND_H: f32 = 230.0;
/// How tall a card grows with room (`hand`): at most this many times its
/// width, and this share of the counter's height.
const HAND_STRETCH: f32 = 1.7;
const HAND_FILL: f32 = 0.74;

/// What a shop tab holds, so how its counter is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TabKind {
    /// Bullet cards, as tiles (in a grid of shape by payload when every
    /// card has its cell: the gun range's bullets).
    Cards,
    /// Guns, as a table against the carried one.
    Guns,
    /// Upgrades, as the command card's tiles.
    Tiles,
    /// Every gun, turret and device owned, each with the loadout it is in
    /// (`OWNED`).
    Owned,
    /// Your gun and up to three offers side by side (`COMPARE`).
    Compare,
}

/// The compare tab's name (the store review's mock-up 3, 12-16).
pub const COMPARE: &str = "Compare";

/// At most this many offers in the compare tab, beside yours: a fourth
/// put in takes the place of the first.
pub(super) const COMPARE_MOST: usize = 3;

/// A tab of the shop's counter.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShopTab {
    pub name: String,
    pub kind: TabKind,
    /// Its shop rows, in the order they show.
    pub rows: Vec<usize>,
    /// Its places on the counter in order: each a row of `rows`, or an
    /// offer bought this visit, kept where it stood (`Spot::Sold`).
    pub places: Vec<Spot>,
}

impl ShopTab {
    fn new(name: &str, kind: TabKind) -> Self {
        ShopTab { name: name.into(), kind, rows: Vec::new(), places: Vec::new() }
    }

    /// The place of the tab's `k`th row (the keyboard's), as `places`
    /// counts them.
    fn place_of(&self, k: usize) -> usize {
        let i = self.rows.get(k);
        self.places.iter().position(|p| matches!(p, Spot::Row(j) if Some(j) == i)).unwrap_or(k)
    }
}

/// An offer on a shelf this shop visit, as it looked: what keeps its place
/// once it is bought (the store review, 2026-12-16; the owner: "I don't
/// like when the tiles change after you buy and the number of tiles
/// decreases"). Until then a buy took the offer off the counter, the hand
/// of cards laid itself out again one card shorter, and every card left
/// moved and changed size under the pointer.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shelved {
    /// What matches it to a row on the next shop (`shelf_key`).
    pub key: String,
    pub name: String,
    pub area: ShopArea,
    pub icon: Icon,
    pub tint: Rgba,
    /// Its part of the Upgrades tab (`ShopRow::part`), so a bought one
    /// keeps its column.
    pub part: String,
}

/// A place on a tab's counter.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Spot {
    /// The shop's row.
    Row(usize),
    /// An offer bought this visit, drawn faded where it stood.
    Sold(Shelved),
}

/// The Upgrades tab's parts in their order (`ShopRow::part`, 12-16).
const PARTS: [&str; 3] = ["Fight", "Survive", "Earn"];

/// Where `part` comes among `PARTS` (none last).
fn part_order(part: &str) -> usize {
    PARTS.iter().position(|p| *p == part).unwrap_or(PARTS.len())
}

/// A row's name on its shelf, and with it its price where two offers can
/// share a name (two Rifles rolled apart; an upgrade's price climbs as it
/// is bought, so it goes by its name alone).
fn shelf_key(r: &ShopRow) -> String {
    if r.area == ShopArea::Upgrades {
        r.name.clone()
    } else {
        format!("{}|{}", r.name, r.price)
    }
}

impl Shelved {
    fn of(r: &ShopRow) -> Self {
        Shelved { key: shelf_key(r), name: r.name.clone(), area: r.area, icon: r.icon, tint: r.tint, part: r.part.clone() }
    }
}

/// A tab's places this visit: those it had (`was`), each kept by the row
/// that matches it (its key, else its name alone, so a price change
/// keeps it), or kept as sold when none does; then the rows left over (a
/// reroll's fresh offers) into the sold places of their kind in order,
/// else after the rest. The rows the gun carries (`on`: the carried gun,
/// the turret in the loadout shown) stay where the tab put them, before
/// the rest of their kind.
fn settle(was: &[Shelved], rows: &[usize], all: &[ShopRow]) -> Vec<Spot> {
    let mut kinds: Vec<ShopArea> = Vec::new();
    for &i in rows {
        if !kinds.contains(&all[i].area) {
            kinds.push(all[i].area);
        }
    }
    for m in was {
        if !kinds.contains(&m.area) {
            kinds.push(m.area);
        }
    }
    let mut out = Vec::new();
    for kind in kinds {
        out.extend(rows.iter().filter(|&&i| all[i].area == kind && all[i].on).map(|&i| Spot::Row(i)));
        let free: Vec<usize> = rows.iter().copied().filter(|&i| all[i].area == kind && !all[i].on).collect();
        let mut used = vec![false; free.len()];
        let mut mine: Vec<Option<usize>> = Vec::new();
        let olds: Vec<&Shelved> = was.iter().filter(|m| m.area == kind).collect();
        for m in &olds {
            let k = (0..free.len()).find(|&k| !used[k] && shelf_key(&all[free[k]]) == m.key);
            if let Some(k) = k {
                used[k] = true;
            }
            mine.push(k);
        }
        for (j, m) in olds.iter().enumerate() {
            if mine[j].is_none() {
                let k = (0..free.len()).find(|&k| !used[k] && all[free[k]].name == m.name);
                if let Some(k) = k {
                    used[k] = true;
                }
                mine[j] = k;
            }
        }
        let start = out.len();
        out.extend(olds.iter().zip(&mine).map(|(m, k)| match k {
            Some(k) => Spot::Row(free[*k]),
            None => Spot::Sold((*m).clone()),
        }));
        for i in free.iter().zip(&used).filter(|x| !*x.1).map(|x| *x.0) {
            match out[start..].iter().position(|p| matches!(p, Spot::Sold(_))) {
                Some(p) => out[start + p] = Spot::Row(i),
                None => out.push(Spot::Row(i)),
            }
        }
    }
    out
}

/// A row bought out or at its last level.
fn owned(r: &ShopRow) -> bool {
    r.level.1 > 0 && r.level.0 >= r.level.1
}

/// Wrapped text from a first baseline at `at`, stopping before a line
/// would pass `limit`; the height it took.
#[allow(clippy::too_many_arguments)]
fn para(c: &mut Canvas, weight: Weight, px: f32, at: (f32, f32), max: f32, lead: f32, text: &str, colour: Rgba, limit: f32) -> f32 {
    let mut y = at.1;
    for l in c.wrap(weight, px, max, text) {
        if y + px * 0.3 > limit {
            break;
        }
        c.text(weight, px, (at.0, y), Align::Left, &l, colour);
        y += lead;
    }
    y - at.1
}

/// Worse than yours, in the gun table's and the pane's red.
const WORSE: Rgba = [240, 128, 112, 255];

/// The grey of a shelf row's sentence, and of its DPS change (pick B).
const SOFT: Rgba = [196, 205, 214, 255];

/// A card role's ink (`ShopRow::role`, pick B, the mock-up's): Fire
/// orange, Control pink, Combo violet, Damage blue.
fn role_ink(role: &str) -> Rgba {
    match role {
        "Fire" => [255, 179, 92, 255],
        "Control" => [255, 143, 196, 255],
        "Combo" => [196, 168, 255, 255],
        _ => [159, 214, 255, 255],
    }
}

/// The width `role_pill` takes.
fn role_w(c: &Canvas, role: &str, px: f32, s: f32) -> f32 {
    c.atlas.measure(Weight::SemiBold, px, role) + 12.0 * s
}

/// A card's role as a small tag (`ShopRow::role`): its ink on a tint of
/// it, at `x` (its centre with `centre`), text on `base`. Returns its
/// width.
#[allow(clippy::too_many_arguments)]
fn role_pill(c: &mut Canvas, role: &str, x: f32, base: f32, px: f32, centre: bool, s: f32, dim: f32) -> f32 {
    let w = role_w(c, role, px, s);
    let h = px + 7.0 * s;
    let x0 = if centre { x - w / 2.0 } else { x };
    let ink = role_ink(role);
    c.rrect(Rect::new(x0, base - px * 0.78 - 3.5 * s, w, h), 5.0 * s, with_alpha(ink, 0.14 * dim));
    c.text(Weight::SemiBold, px, (x0 + 6.0 * s, base), Align::Left, role, with_alpha(ink, dim));
    w
}

/// An estimated damage a second as the shop writes it: whole numbers, one
/// decimal under 10 so the rifle's 10 and a 9.6 read apart.
fn dps_text(v: f32) -> String {
    if v < 9.95 { format!("{v:.1}") } else { format!("{v:.0}") }
}

/// A gun's two numbers as the shop writes them (the owner's pick,
/// 2026-12-01 22:15Z): standing, then walking in, "52 / 11"; a turret's
/// near and far (12-12, `dps::turret_pair`).
fn dps_pair(d: Dps) -> String {
    match d.close {
        Some(c) => format!("{} / {}", dps_text(d.stand), dps_text(c)),
        None => dps_text(d.stand),
    }
}

/// Words in their inks, drawn one after another (`draw_parts`).
type Parts = Vec<(String, Rgba)>;

/// The change a pick makes to the gun's estimate, as the shop words it:
/// "+4 / -2 DPS" (standing, walking in; 12-01), each change in its own
/// ink, green up and red down, "0" for a half that does not move; "+4
/// DPS" for a turret; "no DPS change" faint when nothing moves. Returns
/// the parts, the pill's ink (green both up, red both down, faint mixed)
/// and whether nothing changes; None with nothing to say.
/// `plain`: the shelf's words, every part grey (Scott's pick B on the
/// store review's card, 12-16 21:42Z: green and red told players what to
/// grab; they show in the pane, and on the gun once a card is tried).
fn dps_parts(now: Option<Dps>, after: Option<Dps>, no_room: bool, plain: bool) -> Option<(Parts, Rgba, bool)> {
    let (a, b) = (now?, after?);
    // Under a twentieth of a point, or a twentieth of a percent: the same.
    let one = |x: f32, y: f32| -> (String, Rgba, i8) {
        let d = y - x;
        if d.abs() < 0.05_f32.max(0.0005 * x) {
            ("0".to_string(), FAINT, 0)
        } else if d > 0.0 {
            (format!("+{}", dps_text(d)), GOOD, 1)
        } else {
            (format!("-{}", dps_text(-d)), WORSE, -1)
        }
    };
    let st = one(a.stand, b.stand);
    let cl = a.close.zip(b.close).map(|(x, y)| one(x, y));
    if st.2 == 0 && cl.as_ref().is_none_or(|c| c.2 == 0) {
        return Some((vec![("no DPS change".to_string(), FAINT)], FAINT, true));
    }
    // With no room in the gun it would go to the bag: what it would do
    // in the gun, in a quieter ink. (It said "no room" too until the
    // owner, 2026-11-28 08:37Z: "I don't need anything to say new bullet
    // vs swap or no room"; picking it tries it on, in the bag.)
    let q = |ink: Rgba| if no_room && ink != FAINT { with_alpha(ink, 0.7) } else { ink };
    let pill = match &cl {
        Some(c) if st.2 >= 0 && c.2 >= 0 => GOOD,
        Some(c) if st.2 <= 0 && c.2 <= 0 => WORSE,
        Some(_) => FAINT,
        None => st.1,
    };
    // Plain: the numbers in the shelf's sentence grey, the rest muted.
    let num = |ink: Rgba| if plain { SOFT } else { ink };
    let pill = if plain { FAINT } else { pill };
    let mut parts = vec![(st.0, q(num(st.1)))];
    if let Some(c) = cl {
        parts.push((" / ".to_string(), FAINT));
        parts.push((c.0, q(num(c.1))));
        parts.push((" DPS".to_string(), q(if pill == FAINT { MUTED } else { pill })));
    } else {
        parts.push((" DPS".to_string(), q(if plain { MUTED } else { st.1 })));
    }
    Some((parts, pill, false))
}

/// `dps_parts`' words drawn left to right from `at`, each in its ink
/// times `dim`, in at most `room`; where they do not fit, the standing
/// change alone. Returns the width drawn.
fn draw_parts(c: &mut Canvas, px: f32, at: (f32, f32), parts: &[(String, Rgba)], room: f32, dim: f32) -> f32 {
    let w: f32 = parts.iter().map(|p| c.atlas.measure(Weight::SemiBold, px, &p.0)).sum();
    if w > room && parts.len() > 2 {
        let t = format!("{}{}", parts[0].0, parts[parts.len() - 1].0);
        return c.text_fit(Weight::SemiBold, px, at, Align::Left, &t, room, with_alpha(parts[0].1, dim));
    }
    let mut x = at.0;
    for (t, ink) in parts {
        x += c.text(Weight::SemiBold, px, (x, at.1), Align::Left, t, with_alpha(*ink, dim));
    }
    x - at.0
}

/// A low-high pair as the pane words it: one number when the two agree
/// to a twentieth, else "a to b".
fn span(lo: f32, hi: f32, f: impl Fn(f32) -> String) -> String {
    if hi <= lo * 1.05 + 0.5 {
        f((lo + hi) / 2.0)
    } else {
        format!("{} to {}", f(lo), f(hi))
    }
}

/// How far a test fight box's tries got, as the pane words it (12-02):
/// "all killed in 9 to 11 s", "1,000 to 1,220 killed" in the try's
/// seconds, or both when some tries cleared it; "testing" while none has
/// finished. Not kills a second: the box holds about 1,200 to 1,600
/// walkers, so a strong gun runs out of slime and kills a second reads
/// strong guns alike (the 12-02 batch, `Reports/shop-dps-2026-12-01/`).
/// `short`, for a tried-on card's line, which holds two: "all in 9 s",
/// and "1,598 to all in 14 s" where some tries cleared it.
fn result_text(r: &TestRow, short: bool) -> String {
    let secs = |v: f32| format!("{v:.0}");
    let n = |v: f32| crate::mould::render::thousands(v.round() as u32);
    let all = format!("all {}in {} s", if short { "" } else { "killed " }, span(r.clear.0, r.clear.1, secs));
    if r.tries == 0 {
        "testing".into()
    } else if r.cleared >= r.tries {
        all
    } else if r.cleared == 0 {
        format!("{} killed", span(r.kills.0 as f32, r.kills.1 as f32, n))
    } else if short {
        format!("{} to {all}", n(r.kills.0 as f32))
    } else {
        let rest = if r.tries - r.cleared == 1 { "the other" } else { "the others" };
        format!("{all} in {} of {} tries, {} in {rest}", r.cleared, r.tries, n(r.kills.0 as f32))
    }
}

/// A box's result after its kills: blasts held where any were, and the
/// squad's health lost where it shows.
fn test_tail(r: &TestRow) -> String {
    let mut t = Vec::new();
    if r.held > 0 {
        t.push(format!("{} of {} shots held", r.held, r.fired));
    }
    if r.tries > 0 && r.hurt >= 0.05 {
        t.push(format!("{:.1} soldiers' health lost", r.hurt));
    }
    t.join("  \u{b7}  ")
}

/// Green when `then` beats `now` at both ends of their ranges, red when
/// it loses at both, else quiet.
fn test_ink(now: &TestRow, then: &TestRow) -> Rgba {
    if now.tries == 0 || then.tries == 0 {
        MUTED
    } else if then.rate.0 > now.rate.1 {
        GOOD
    } else if then.rate.1 < now.rate.0 {
        WORSE
    } else {
        MUTED
    }
}

/// **The hidden test fight** (the owner's pick, 2026-12-01 22:15Z,
/// "Fitted formula plus a test fight"; `Shop::test`) in the pane with
/// nothing picked, under the planet ahead's slime: what the gun the slots
/// show did in the gun range's box against that slime, a row a box: the
/// time to kill the whole box or the kills in the try's seconds, low to
/// high over the tries, shots held and the squad's health lost.
/// Returns the height used.
#[allow(clippy::too_many_arguments)]
fn test_block(c: &mut Canvas, t: &TestFight, x: f32, y: f32, iw: f32, limit: f32, s: f32) -> f32 {
    if t.failed || t.rows.is_empty() || y + 60.0 * s > limit {
        return 0.0;
    }
    let mut yy = y + 4.0 * s;
    c.text(Weight::SemiBold, 12.5 * s, (x, yy + 10.0 * s), Align::Left, "YOUR GUN AGAINST IT", ACCENT);
    let how = if t.done < t.of { format!("test fight {} of {}", t.done + 1, t.of) } else { format!("test fight, {} soldiers, {:.0} s", t.squad, t.secs) };
    c.text_fit(Weight::Medium, 12.0 * s, (x + iw, yy + 10.0 * s), Align::Right, &how, iw * 0.5, FAINT);
    yy += 24.0 * s;
    for r in &t.rows {
        if yy + 18.0 * s > limit {
            break;
        }
        let nw = c.text(Weight::SemiBold, 14.0 * s, (x, yy + 12.0 * s), Align::Left, &r.name, TEXT);
        let k = result_text(r, false);
        let kw = c.text(Weight::Medium, 14.0 * s, (x + nw + 8.0 * s, yy + 12.0 * s), Align::Left, &k, if r.tries == 0 { FAINT } else { TEXT });
        let tail = test_tail(r);
        if !tail.is_empty() {
            let room = iw - nw - kw - 24.0 * s;
            if c.atlas.measure(Weight::Medium, 12.5 * s, &tail) <= room {
                c.text(Weight::Medium, 12.5 * s, (x + iw, yy + 12.0 * s), Align::Right, &tail, MUTED);
            } else if yy + 38.0 * s <= limit {
                yy += 19.0 * s;
                c.text_fit(Weight::Medium, 12.5 * s, (x + 12.0 * s, yy + 12.0 * s), Align::Left, &tail, iw - 12.0 * s, MUTED);
            }
        }
        yy += 22.0 * s;
    }
    yy - y + 12.0 * s
}

/// The amber mark of an offer that beats the planet ahead's slime
/// (`ShopRow::counter`, the store review's mock-up 2, 12-16): a pill whose
/// text sits on `base`, starting at `x` (centred on it when `centre`).
/// Amber as the slime's block in the pane is, so the two read together.
/// Returns its width.
#[allow(clippy::too_many_arguments)]
fn counter_pill(c: &mut Canvas, text: &str, x: f32, base: f32, px: f32, centre: bool, s: f32, dim: f32) -> f32 {
    let w = counter_w(c, text, px, s);
    let h = px + 8.0 * s;
    let x0 = if centre { x - w / 2.0 } else { x };
    c.rrect(Rect::new(x0, base - px * 0.78 - 4.0 * s, w, h), h / 2.0, with_alpha(WARN, 0.92 * dim));
    c.text(Weight::SemiBold, px, (x0 + 7.0 * s, base), Align::Left, text, [33, 24, 6, 255]);
    w
}

/// A dashed edge round `r` (a tried card's ghost, 12-16): dashes `dash`
/// long, `gap` apart, `w` thick, along each side short of the corners.
fn dashed(c: &mut Canvas, r: Rect, dash: f32, gap: f32, w: f32, colour: Rgba) {
    let inset = 5.0 * w;
    let mut x = r.x + inset;
    while x < r.right() - inset {
        let l = dash.min(r.right() - inset - x);
        c.rrect(Rect::new(x, r.y, l, w), 0.0, colour);
        c.rrect(Rect::new(x, r.bottom() - w, l, w), 0.0, colour);
        x += dash + gap;
    }
    let mut y = r.y + inset;
    while y < r.bottom() - inset {
        let l = dash.min(r.bottom() - inset - y);
        c.rrect(Rect::new(r.x, y, w, l), 0.0, colour);
        c.rrect(Rect::new(r.right() - w, y, w, l), 0.0, colour);
        y += dash + gap;
    }
}

/// The room a hand card's counter mark takes under its name (`hand_card`,
/// `hand_need`), at the plain size; its role's too.
const COUNTER_LINE: f32 = 22.0;
/// A hand card's tags' sizes: the role's text, the counter mark's, the
/// gap between them on one line.
const ROLE_PX: f32 = 11.5;
const COUNTER_PX: f32 = 12.0;
const TAG_GAP: f32 = 6.0;

/// The width `counter_pill` takes.
fn counter_w(c: &Canvas, text: &str, px: f32, s: f32) -> f32 {
    c.atlas.measure(Weight::SemiBold, px, text) + 14.0 * s
}

/// The lines a hand card's tags take under its name in `room`: none, one
/// (a role, a mark, or both side by side), or two (both, a line each).
fn tag_lines(c: &Canvas, row: &ShopRow, room: f32, s: f32) -> usize {
    let rw = if row.role.is_empty() { None } else { Some(role_w(c, &row.role, ROLE_PX * s, s)) };
    let cw = row.counter.as_ref().map(|m| counter_w(c, m, COUNTER_PX * s, s));
    match (rw, cw) {
        (Some(a), Some(b)) if a + TAG_GAP * s + b > room => 2,
        (None, None) => 0,
        _ => 1,
    }
}

/// The width `dps_chip` takes (0: nothing to say).
fn dps_chip_w(c: &Canvas, now: Option<Dps>, after: Option<Dps>, no_room: bool, px: f32, s: f32) -> f32 {
    dps_parts(now, after, no_room, true).map_or(0.0, |(parts, _, _)| parts.iter().map(|p| c.atlas.measure(Weight::SemiBold, px, &p.0)).sum::<f32>() + 12.0 * s)
}

/// `dps_parts` as a pill whose right edge is at `right` and whose text
/// sits on `base`. Returns its width (0: nothing to say).
#[allow(clippy::too_many_arguments)]
fn dps_chip(c: &mut Canvas, now: Option<Dps>, after: Option<Dps>, no_room: bool, plain: bool, right: f32, base: f32, px: f32, s: f32, dim: f32) -> f32 {
    let Some((parts, ink, same)) = dps_parts(now, after, no_room, plain) else { return 0.0 };
    let w = parts.iter().map(|p| c.atlas.measure(Weight::SemiBold, px, &p.0)).sum::<f32>() + 12.0 * s;
    let h = px + 8.0 * s;
    let r = Rect::new(right - w, base - px * 0.78 - 4.0 * s, w, h);
    c.rrect(r, h / 2.0, with_alpha(ink, if same { 0.10 } else { 0.16 } * dim));
    draw_parts(c, px, (r.x + 6.0 * s, base), &parts, w, dim);
    w
}

/// A row's words as the shop shows them: a rolled bullet whose numbers are
/// drawn as bars (`ShopRow::bars`) loses the sentence that lists them
/// ("Bullet: damage 6.4, speed 1.8x, ..."), which the bars say.
fn words(row: &ShopRow) -> &str {
    let a = row.about.trim();
    if row.area == ShopArea::Cards && !row.bars.is_empty() && a.starts_with("Bullet: damage") {
        return a.split_once(". ").map_or(a, |x| x.1).trim();
    }
    a
}

/// A hand card's bars (`hand_card`): its own rolls (a bullet card, a
/// device body) as `true`, else only the gun's numbers it changes, each as
/// before and after ("Damage 72 → 144").
fn card_bars(row: &ShopRow, mine: &[(String, f32, String)]) -> (bool, Vec<(String, f32, String)>) {
    let own = (row.area == ShopArea::Cards || row.group == "Tools") && !row.bars.is_empty();
    let changed = if !own && row.bars.is_empty() && !mine.is_empty() {
        row.stats
            .iter()
            .filter_map(|(l, f, v)| {
                let m = mine.iter().find(|b| b.0 == *l)?;
                (m.2 != *v || (m.1 - f).abs() > 0.005).then(|| (l.clone(), *f, format!("{} \u{2192} {v}", m.2)))
            })
            .collect()
    } else {
        Vec::new()
    };
    (own, changed)
}

/// Stat bars (the owner, 2026-11-22: "more of visual representation of
/// damage speed, range, ect. instead of a paragraph of numbers"): a row a
/// stat, its name, a track filled to its 0-1 in `tint`, its value at the
/// right; with `mine`, the carried gun's place on the same stat as a white
/// tick, and the fill green where this one is better, red where worse.
/// Rows `lead` apart from the first's top at `y`; returns the height used,
/// stopping before `limit`.
#[allow(clippy::too_many_arguments)]
fn stat_bars(c: &mut Canvas, bars: &[(String, f32, String)], mine: Option<&[(String, f32, String)]>, x: f32, y: f32, w: f32, lead: f32, px: f32, tint: Rgba, dim: f32, limit: f32, s: f32) -> f32 {
    let label = bars.iter().map(|b| c.atlas.measure(Weight::Medium, px, &b.0)).fold(0.0f32, f32::max) + 8.0 * s;
    let value = bars.iter().map(|b| c.atlas.measure(Weight::SemiBold, px, &b.2)).fold(0.0f32, f32::max) + 8.0 * s;
    let track = (w - label - value).max(20.0 * s);
    let th = (px * 0.5).max(4.0 * s);
    let mut at = y;
    for (l, f, v) in bars {
        if at + lead > limit + 2.0 * s {
            break;
        }
        let base = at + lead / 2.0 + px * 0.36;
        c.text(Weight::Medium, px, (x, base), Align::Left, l, with_alpha(MUTED, dim));
        let t = Rect::new(x + label, at + (lead - th) / 2.0, track, th);
        c.rrect(t, th / 2.0, [255, 255, 255, 22]);
        let theirs = mine.and_then(|m| m.iter().find(|b| b.0 == *l)).map(|b| b.1);
        let ink = match theirs {
            Some(m) if *f > m + 0.005 => GOOD,
            Some(m) if *f < m - 0.005 => WORSE,
            _ => tint,
        };
        let fill = f.clamp(0.0, 1.0) * track;
        if fill > 0.5 {
            c.rrect(Rect::new(t.x, t.y, fill.max(th), th), th / 2.0, with_alpha(ink, 0.9 * dim));
        }
        if let Some(m) = theirs {
            let mx = t.x + m.clamp(0.0, 1.0) * track;
            c.rrect(Rect::new(mx - 1.0 * s, t.y - 3.0 * s, 2.0 * s, th + 6.0 * s), 1.0 * s, with_alpha(TEXT, 0.85 * dim));
        }
        c.text(Weight::SemiBold, px, (x + w, base), Align::Right, v, with_alpha(if theirs.is_some() { ink } else { TEXT }, dim));
        at += lead;
    }
    at - y
}

/// The counter as shelves (Look D, 2026-11-20): every offer a row with its
/// one-sentence text, in as many columns as fit, when all of them fit on
/// one page; None leaves the tiles, which page.
fn shelf(n: usize, area: Rect, g: f32, s: f32) -> Option<(usize, f32, f32)> {
    if n == 0 {
        return None;
    }
    let cols = (((area.w + g) / (SHELF_W * s + g)).floor() as usize).clamp(1, 3);
    let rows = ((area.h + g) / (SHELF_H * s + g)).floor() as usize;
    let cols = cols.min(n);
    if rows * cols < n {
        return None;
    }
    let w = (area.w - (cols - 1) as f32 * g) / cols as f32;
    // Taller rows while the counter has the room (Look D, 11-20): five
    // offers at 74 left three quarters of the counter empty. Up to
    // `SHELF_TALL`, which shows the whole of what an offer does.
    let used = n.div_ceil(cols) as f32;
    let h = ((area.h - (used - 1.0) * g) / used).clamp(SHELF_H * s, SHELF_TALL * s);
    Some((cols, w, h))
}

/// The narrowest a column of the Upgrades tab's parts gets (`parted`).
const PART_W: f32 = 300.0;

/// **The Upgrades tab by parts** (the store review's mock-up 5, 12-16: ten
/// rows read as three short lists): a column a part (Fight, Survive,
/// Earn), its name over it, its rows down it. Each column's part and
/// places, a column's width, a row's height and the names' room; None
/// when a place has no part, there is one part only, or the columns don't
/// fit (narrower than `PART_W`, or rows under `SHELF_H`), which leaves
/// the shelf or the tiles, in the parts' order.
#[allow(clippy::type_complexity)]
fn parted(places: &[Spot], rows: &[ShopRow], area: Rect, g: f32, s: f32) -> Option<(Vec<(&'static str, Vec<Spot>)>, f32, f32, f32)> {
    let part = |p: &Spot| match p {
        Spot::Row(i) => rows[*i].part.clone(),
        Spot::Sold(m) => m.part.clone(),
    };
    if places.is_empty() || places.iter().any(|p| part_order(&part(p)) >= PARTS.len()) {
        return None;
    }
    let cols: Vec<(&'static str, Vec<Spot>)> = PARTS.iter().map(|&n| (n, places.iter().filter(|p| part(p) == n).cloned().collect::<Vec<_>>())).filter(|c| !c.1.is_empty()).collect();
    if cols.len() < 2 {
        return None;
    }
    let w = (area.w - (cols.len() - 1) as f32 * g) / cols.len() as f32;
    let head = 28.0 * s;
    let most = cols.iter().map(|c| c.1.len()).max().unwrap_or(1) as f32;
    let h = ((area.h - head - (most - 1.0) * g) / most).min(SHELF_TALL * s);
    (w >= PART_W * s && h >= SHELF_H * s).then_some((cols, w, h, head))
}

/// A short counter laid out as a hand of cards (Look D, 11-21): up to six
/// offers, one row of tall cards, when the counter is tall enough for
/// them. Shelf rows at their tallest left half the counter empty with five
/// offers (filmed 11-21 at 1600 x 972: Cards, Buildings and Tools each
/// three rows of rows and the rest dark). Returns the row's left and top
/// edges, a card's width and height; None where the shelf or tiles take it.
///
/// `need` is the height the hand's fullest card needs at width `w` to show
/// all it says (`Menu::card_need`): the cards grow to it where the counter
/// has the room, with room for the face to grow a seventh as it does on a
/// tall card (Look D, 11-24: at 4K a bullet card's sentence was cut
/// after four words with a third of the counter empty under the row).
fn hand(n: usize, area: Rect, g: f32, s: f32, need: impl Fn(f32) -> f32) -> Option<(f32, f32, f32, f32)> {
    if n == 0 || n > HAND_MOST {
        return None;
    }
    let w = ((area.w - (n - 1) as f32 * g) / n as f32).min(HAND_W * s);
    // Taller where the counter has the room (polish review finding 8,
    // 11-24: five cards at 1.15 left about 45% of the counter blank above
    // and below them), up to `HAND_STRETCH` times as tall as wide and
    // `HAND_FILL` of the counter; `hand_card` spreads its face over it.
    let h = (w * HAND_TALL).max((area.h * HAND_FILL).min(w * HAND_STRETCH)).max((need(w) * 1.15).min(area.h * 0.94)).min(area.h);
    if w < HAND_LEAST * s || h < HAND_H * s {
        return None;
    }
    let used = n as f32 * w + (n - 1) as f32 * g;
    // Centred on the counter both ways, a little above its middle: laid
    // at the top, the row left the counter's lower half dark and read
    // unfinished; laid in the middle, as a hand on a table, it reads as
    // the choice.
    Some((area.x + (area.w - used) / 2.0, area.y + 0.4 * (area.h - h), w, h))
}

/// Draws the planet ahead (`Glance`) in `r`, with a line under it naming
/// the marks; returns the height used. The ground in its coarse cells, a
/// crystal as a cyan hexagon its size (at least a few pixels), each start
/// of the slime as an amber blot with a glow, the landing as a white ring.
fn glance(c: &mut Canvas, g: &Glance, r: Rect, s: f32) -> f32 {
    draw_glance(c, g, r, s)
}

/// `glance` for the other pages (the campaign's note, 11-24).
pub(super) fn draw_glance(c: &mut Canvas, g: &Glance, r: Rect, s: f32) -> f32 {
    c.shadow(r, 6.0 * s, 10.0 * s, 2.0 * s, [0, 0, 0, 120]);
    // Bilinear between the cells' centres (polish review finding 8,
    // 11-24: the 64-cell mosaic read as blocks): columns a quarter cell
    // wide (at least 1.5 UI pixels), each sampled at its middle, and down
    // each column one box a span between two rows of centres, whose
    // vertical gradient is the blend down it. Until 11-24 it was 2 x 2
    // flat quarters a cell, 23,000 shapes a frame on a 96-cell map and
    // tile lists ~170 deep under it (Look, the 4K count for Engine); now
    // half the shapes, and smooth down each column where quarters
    // stepped. (Columns a cell wide read as vertical stripes.) A hair
    // over each box, so no seam shows.
    let cols = ((r.w / (1.5 * s)).round() as usize).clamp(8, 2 * g.w.max(1));
    let cw = r.w / cols as f32;
    let cell = |i: isize, j: isize| g.cells[(j.clamp(0, g.h as isize - 1) as usize) * g.w + i.clamp(0, g.w as isize - 1) as usize];
    // The map's colour at (x, row of centres j): bilinear along x only.
    let at_row = |fx: f32, j: isize| {
        let x0 = fx.floor();
        let t = fx - x0;
        let (a, b) = (cell(x0 as isize, j), cell(x0 as isize + 1, j));
        let mut q = [0u8, 0, 0, 255];
        for k in 0..3 {
            q[k] = (a[k] as f32 * (1.0 - t) + b[k] as f32 * t).round() as u8;
        }
        q
    };
    let ch = r.h / g.h as f32;
    for i in 0..cols {
        let fx = (i as f32 + 0.5) * g.w as f32 / cols as f32 - 0.5;
        let x = r.x + i as f32 * cw;
        // Spans: the half-cell above the first centre, h - 1 between
        // centres, the half-cell below the last.
        for j in -1..g.h as isize {
            let y0 = r.y + ((j as f32 + 0.5) * ch).max(0.0);
            let y1 = r.y + ((j as f32 + 1.5) * ch).min(r.h);
            c.panel(Rect::new(x, y0, cw + 0.6, y1 - y0 + 0.6), 0.0, at_row(fx, j), at_row(fx, j + 1), 0.0, [0, 0, 0, 0]);
        }
    }
    c.outline(r, 4.0 * s, 1.0 * s, [255, 255, 255, 40]);
    let at = |x: f32, y: f32| (r.x + x * r.w, r.y + y * r.h);
    // The slime starts on its home crystal (the level generator puts a
    // nest on a rich crystal): that crystal drawn in the slime's amber in
    // a glow, the rest cyan.
    for &(x, y, cr) in &g.crystals {
        let (px, py) = at(x, y);
        let d = (2.0 * cr * r.w).max(7.0 * s);
        let home = g.moulds.iter().any(|&(mx, my)| ((mx - x) * r.w).hypot((my - y) * r.h) <= cr * r.w + 1.0);
        if home {
            let b = d * 0.9;
            c.rrect(Rect::new(px - b, py - b, 2.0 * b, 2.0 * b), b, [240, 150, 40, 70]);
        }
        c.icon(Icon::Crystal, (px - d / 2.0, py - d / 2.0), d, if home { [246, 176, 66, 255] } else { [92, 214, 240, 255] });
    }
    // A nest off every crystal (none on today's planets) as a blot.
    for &(x, y) in &g.moulds {
        if g.crystals.iter().any(|&(cx, cy, cr)| ((cx - x) * r.w).hypot((cy - y) * r.h) <= cr * r.w + 1.0) {
            continue;
        }
        let (px, py) = at(x, y);
        let b = 6.0 * s;
        c.rrect(Rect::new(px - 2.0 * b, py - 2.0 * b, 4.0 * b, 4.0 * b), 2.0 * b, [240, 150, 40, 60]);
        c.rrect(Rect::new(px - b, py - b, 2.0 * b, 2.0 * b), b, [244, 170, 60, 235]);
    }
    if let Some((x, y)) = g.landing {
        let (px, py) = at(x, y);
        let b = 8.0 * s;
        c.outline(Rect::new(px - b, py - b, 2.0 * b, 2.0 * b), b, 2.0 * s, [240, 244, 248, 240]);
    }
    let key = r.bottom() + 18.0 * s;
    c.text(Weight::Medium, 12.5 * s, (r.x, key), Align::Left, "Crystals cyan, the slime's home amber, you land in the ring", MUTED);
    r.h + 34.0 * s
}

/// How `n` boxes at least `w` wide and `h` tall sit in `area`: the boxes a
/// row, their width (stretched to the area, up to `max_w`), and a page's
/// worth and the pages, a strip left for the pager when it pages.
fn flow(n: usize, area: Rect, w: f32, max_w: f32, h: f32, g: f32, pager: f32) -> (usize, f32, usize, usize) {
    let per_row = ((area.w + g) / (w + g)).floor().max(1.0) as usize;
    let w = ((area.w - (per_row - 1) as f32 * g) / per_row as f32).min(max_w);
    let rows = |room: f32| ((room + g) / (h + g)).floor().max(1.0) as usize;
    let mut per = per_row * rows(area.h);
    if n > per {
        per = per_row * rows(area.h - pager);
    }
    (per_row, w, per, n.div_ceil(per).max(1))
}

impl StartMenu {
    /// The shop's tabs, in the order they show: a run's cards on offer
    /// first, then its guns and upgrades; the gun range's guns first, then
    /// its shelves.
    pub(super) fn shop_tabs(&self) -> Vec<ShopTab> {
        let Some(shop) = &self.shop else { return Vec::new() };
        fn put(v: &mut Vec<ShopTab>, kind: TabKind, name: &str, i: usize) {
            match v.iter_mut().find(|t| t.name == name) {
                Some(t) => t.rows.push(i),
                None => {
                    let mut t = ShopTab::new(name, kind);
                    t.rows.push(i);
                    v.push(t);
                }
            }
        }
        let (mut cards, mut guns, mut tiles, mut owned) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut carried, mut mounted) = (None, None);
        for (i, r) in shop.rows.iter().enumerate() {
            // The loadouts' row of cards draws its own; everything owned
            // has a tab of its own (2026-11-27), the carried gun heading
            // the Guns table too, so the guns on sale read against it.
            if r.group == LOADOUT_ROW {
                continue;
            }
            if r.group == OWNED {
                put(&mut owned, TabKind::Owned, OWNED, i);
                if r.area == ShopArea::Guns && r.on {
                    carried = Some(i);
                }
                if r.area == ShopArea::Turrets && r.on {
                    mounted = Some(i);
                }
                continue;
            }
            match r.area {
                ShopArea::Cards if r.on || r.group == BAG => {}
                ShopArea::Cards => put(&mut cards, TabKind::Cards, &r.group, i),
                ShopArea::Guns => put(&mut guns, TabKind::Guns, "Guns", i),
                // Under the guns (2026-11-28, the owner, 05:49Z: "it should
                // be in the gun section"); the gun range's armory too since
                // the store review (12-16: one layout on every page), where
                // they had a tab of their own beside eight guns.
                ShopArea::Turrets => put(&mut guns, TabKind::Guns, "Guns", i),
                ShopArea::Upgrades if r.group.is_empty() => {}
                ShopArea::Upgrades => put(&mut tiles, TabKind::Tiles, &r.group, i),
            }
        }
        // Guns first on the Owned tab, then turrets and devices.
        for t in &mut owned {
            t.rows.sort_by_key(|&i| (shop.rows[i].area != ShopArea::Guns, shop.rows[i].area != ShopArea::Turrets));
        }
        // The carried gun heads its table, and the turret in the loadout
        // shown heads the turrets' under it.
        for t in &mut guns {
            t.rows.extend(carried);
            t.rows.extend(mounted);
            t.rows.sort_by_key(|&i| (shop.rows[i].area == ShopArea::Turrets, !shop.rows[i].on));
        }
        // An upgrade tab's rows by their parts (Fight, Survive, Earn;
        // 12-16), each part in the run's order.
        for t in &mut tiles {
            t.rows.sort_by_key(|&i| part_order(&shop.rows[i].part));
        }
        // The Owned tab last (12-16): it opens from the loadouts' row as a
        // drawer, so the tab row holds what you buy, numbered 1 on.
        let mut v = if shop.range { [guns, cards].concat() } else { [cards, guns].concat() };
        v.extend(tiles);
        // Each offer keeps its place this visit, bought or not (the store
        // review, 12-16): a tab's places as they were, the rows matched
        // into them (`settle`). Not the gun range's armory, whose shelf is
        // free and never sold out, nor the Owned tab, which grows.
        let memory = self.shelves.iter().filter(|_| self.shelf_visit == shop.heading && !shop.range);
        for t in &mut v {
            t.places = match memory.clone().find(|m| m.0 == t.name).filter(|_| t.kind != TabKind::Owned) {
                Some((_, was)) => settle(was, &t.rows, &shop.rows),
                None => t.rows.iter().map(|&i| Spot::Row(i)).collect(),
            };
            t.rows = t.places.iter().filter_map(|p| if let Spot::Row(i) = p { Some(*i) } else { None }).collect();
        }
        // A tab bought empty stays, its places all sold, where it stood;
        // not the endless mode's pick of three, whose other offers go
        // when one is taken (`run::Sale::Pick`), so "Bought" would lie.
        if !shop.field {
            for (k, (name, was)) in memory.enumerate() {
                if !v.iter().any(|t| &t.name == name) && !was.is_empty() {
                    let kind = if was.iter().all(|m| m.area == ShopArea::Cards) { TabKind::Cards } else if was.iter().all(|m| m.area == ShopArea::Upgrades) { TabKind::Tiles } else { TabKind::Guns };
                    let mut t = ShopTab::new(name, kind);
                    t.places = was.iter().cloned().map(Spot::Sold).collect();
                    v.insert(k.min(v.len()), t);
                }
            }
        }
        // The compare tab, last, while something is in it (12-16): its
        // rows are each tab's own, so a pick there picks the same offer.
        let cmp = self.compared();
        if !cmp.is_empty() {
            let mut t = ShopTab::new(COMPARE, TabKind::Compare);
            t.places = cmp.iter().map(|&i| Spot::Row(i)).collect();
            t.rows = cmp;
            v.push(t);
        }
        for mut t in owned {
            t.places = t.rows.iter().map(|&i| Spot::Row(i)).collect();
            v.push(t);
        }
        v
    }

    /// A row that can go in the compare tab: a card on the shelf, a gun or
    /// a turret, not the one in use (yours heads the table anyway).
    pub(super) fn comparable(row: &ShopRow) -> bool {
        !row.on && row.group != LOADOUT_ROW && row.group != BAG && matches!(row.area, ShopArea::Cards | ShopArea::Guns | ShopArea::Turrets)
    }

    /// The shop's rows in the compare tab, in the order they were put in
    /// (`compare`, by `shelf_key`, so a reflow or a buy elsewhere keeps
    /// them; one bought leaves, as it is no longer on offer). Not the
    /// loadout panel on a planet.
    pub(super) fn compared(&self) -> Vec<usize> {
        let Some(shop) = self.shop.as_ref().filter(|s| !s.field) else { return Vec::new() };
        self.compare.iter().filter_map(|k| shop.rows.iter().position(|r| Self::comparable(r) && shelf_key(r) == *k)).collect()
    }

    /// Row `i` into the compare tab, or out of it if it is there (a right
    /// click on it, or C on the row the keyboard is on). False when it
    /// can't be compared.
    pub(super) fn toggle_compare(&mut self, i: usize) -> bool {
        let Some(row) = self.shop.as_ref().and_then(|s| s.rows.get(i)).filter(|r| Self::comparable(r)) else { return false };
        let key = shelf_key(row);
        // Keys no row matches now (bought, another shop's) go first.
        let live: Vec<String> = self.compared().into_iter().filter_map(|j| self.shop.as_ref().map(|s| shelf_key(&s.rows[j]))).collect();
        let on_tab = self.shop_tabs().get(self.shop_tab).is_some_and(|t| t.kind == TabKind::Compare);
        self.compare = live;
        if let Some(k) = self.compare.iter().position(|x| *x == key) {
            self.compare.remove(k);
            // The tab gone with its last: the first tab, not past the end.
            if on_tab && self.compare.is_empty() {
                self.open_shop_tab(0);
            }
        } else {
            if self.compare.len() >= COMPARE_MOST {
                self.compare.remove(0);
            }
            self.compare.push(key);
        }
        true
    }

    /// The cards on trial shown (the tab row's "N on trial", 12-16): the
    /// tab that holds the shelf's copy of the last one, that one picked,
    /// so its pane, with Buy all and Put back, is up.
    pub(super) fn show_trying(&mut self) {
        let Some(shop) = &self.shop else { return };
        let Some(i) = shop.rows.iter().rposition(|r| r.trying && r.area == ShopArea::Cards && !r.on && r.group != BAG) else { return };
        let tabs = self.shop_tabs();
        if let Some(k) = tabs.iter().position(|t| t.kind != TabKind::Compare && t.rows.contains(&i)) {
            if k != self.shop_tab {
                self.open_shop_tab(k);
            }
            self.pick_row(Hit::Buy(i));
        }
    }

    /// Puts the shop's offer named `name` in the compare tab, or takes it
    /// out (the films, `menu=shop@TAB@cmp:NAME`). False if there is none.
    pub fn compare_named(&mut self, name: &str) -> bool {
        // (The shop's visit noted first, or its first draw, a new heading
        // to it, would clear what is put in now.)
        self.settle_shelves();
        let at = self.shop.as_ref().and_then(|s| s.rows.iter().position(|r| r.name == name && Self::comparable(r)));
        at.is_some_and(|i| self.toggle_compare(i))
    }

    /// Notes each tab's places as they stand now, so a buy leaves its
    /// offer's place behind (`settle`); a new shop (another heading)
    /// starts afresh. The gun range's armory keeps none and leaves the
    /// shop's be, so a trip to the range and back keeps them. The shop
    /// page calls it each frame before it lays the counter out; the films
    /// call it before a buy.
    pub fn settle_shelves(&mut self) {
        let Some(shop) = &self.shop else { return };
        if shop.range {
            return;
        }
        if self.shelf_visit != shop.heading {
            self.shelf_visit = shop.heading.clone();
            self.shelves.clear();
            self.compare.clear();
        }
        let tabs = self.shop_tabs();
        let Some(shop) = &self.shop else { return };
        let rows = &shop.rows;
        self.shelves = tabs
            .into_iter()
            .filter(|t| !matches!(t.kind, TabKind::Owned | TabKind::Compare))
            .map(|t| {
                let places = t.places.into_iter().filter_map(|p| match p {
                    Spot::Row(i) if rows[i].on => None,
                    Spot::Row(i) => Some(Shelved::of(&rows[i])),
                    Spot::Sold(m) => Some(m),
                });
                (t.name, places.collect())
            })
            .collect();
    }

    /// The shop's rows that match `f`, in order.
    fn shop_where(&self, f: impl Fn(&ShopRow) -> bool) -> Vec<usize> {
        self.shop.iter().flat_map(|s| s.rows.iter().enumerate()).filter(|(_, r)| f(r)).map(|(i, _)| i).collect()
    }

    /// The cards in the carried gun, in firing order.
    fn gun_cards(&self) -> Vec<usize> {
        self.shop_where(|r| r.area == ShopArea::Cards && r.on)
    }

    fn bag_cards(&self) -> Vec<usize> {
        self.shop_where(|r| r.area == ShopArea::Cards && !r.on && r.group == BAG)
    }

    /// The gun range's own buttons (an upgrade with no tab).
    fn tools(&self) -> Vec<usize> {
        self.shop_where(|r| r.area == ShopArea::Upgrades && r.group.is_empty())
    }

    /// What the keyboard walks: the tab showing, the gun's cards, the bag,
    /// the range's tools, then Land and Give up. (The tab's first, so the
    /// focus a tab opens on is its first item.)
    pub(super) fn shop_rows(&self) -> Vec<Hit> {
        if self.shop.is_none() {
            return vec![Hit::Next, Hit::EndRun];
        }
        let tabs = self.shop_tabs();
        let mut v: Vec<Hit> = tabs.get(self.shop_tab.min(tabs.len().saturating_sub(1))).map_or(Vec::new(), |t| t.rows.iter().map(|&i| Hit::Buy(i)).collect());
        v.extend(self.gun_cards().into_iter().map(Hit::Buy));
        v.extend(self.bag_cards().into_iter().map(Hit::Buy));
        // The loadouts' row: each card, its quick-build switch, a new one.
        if let Some(shop) = &self.shop {
            for l in &shop.loadouts {
                v.push(Hit::Do(l.row));
                v.extend(l.quick.map(|q| Hit::Do(q.0)));
            }
            v.extend(shop.new_loadout.map(Hit::Do));
        }
        v.extend(self.tools().into_iter().map(Hit::Do));
        v.push(Hit::Next);
        if !self.shop.as_ref().is_some_and(|s| s.field) {
            v.push(Hit::EndRun);
        }
        if self.shop.as_ref().is_some_and(|s| s.to_range) {
            v.push(Hit::ShopRange);
        }
        v
    }

    /// Shows the shop's tab `k` (wrapping), nothing picked.
    pub(super) fn open_shop_tab(&mut self, k: usize) {
        let n = self.shop_tabs().len();
        if n > 0 {
            self.shop_tab = k % n;
            self.focus = 0;
            self.sheet = 0;
            self.picked = false;
        }
    }

    /// Shows the shop's tab named `name`, or the one holding a row so
    /// named (the pictures and the drag films, `menu=shop-build`); false
    /// if there is none.
    pub fn open_shop_tab_named(&mut self, name: &str) -> bool {
        let tabs = self.shop_tabs();
        let rows = self.shop.as_ref().map(|s| &s.rows);
        let k = tabs.iter().position(|t| t.name == name).or_else(|| tabs.iter().position(|t| t.rows.iter().any(|&i| rows.is_some_and(|r| r[i].name == name))));
        if let Some(k) = k {
            self.open_shop_tab(k);
        }
        k.is_some()
    }

    /// Picks the row named `name` the keyboard can reach (the tab showing
    /// first, then the gun and the bag), as a click on it does (the
    /// pictures); false if there is none.
    /// `gun:NAME` picks that card in the gun (a tried card's gun copy,
    /// 12-11), not the shelf's.
    pub fn pick_named(&mut self, name: &str) -> bool {
        let (gun, name) = name.strip_prefix("gun:").map_or((false, name), |n| (true, n));
        let rows = self.shop.as_ref().map(|s| &s.rows);
        let h = self.rows().into_iter().find(|h| matches!(h, Hit::Buy(i) | Hit::Do(i) if rows.is_some_and(|r| r[*i].name == name && (!gun || (r[*i].on && r[*i].area == ShopArea::Cards)))));
        if let Some(h) = h {
            self.pick_row(h);
        }
        h.is_some()
    }

    /// The shop's row picked now (a card on the shelf, the gun or the
    /// bag; an upgrade, a gun), as `Shop::rows` numbers it; None when
    /// nothing is (`App::sync_trial` tries a picked card on).
    pub fn picked_row(&self) -> Option<usize> {
        if self.page != Page::Shop || !self.picked || self.shop.is_none() {
            return None;
        }
        match self.rows().get(self.focus) {
            Some(&Hit::Buy(i)) => Some(i),
            _ => None,
        }
    }

    /// Nothing picked any more (the window, after a buy or a Put back of
    /// a card on trial: the shelf's numbers move under the pick).
    pub fn unpick(&mut self) {
        self.picked = false;
    }

    /// Shop row `i` picked, as a click on it does, if it is on the tab
    /// showing, the gun or the bag; false if not.
    pub fn pick_shop_row(&mut self, i: usize) -> bool {
        let found = self.rows().contains(&Hit::Buy(i));
        if found {
            self.pick_row(Hit::Buy(i));
        }
        found
    }

    /// The keyboard (or a click) picks `h`: the pane tells it.
    pub(super) fn pick_row(&mut self, h: Hit) {
        if let Some(k) = self.rows().iter().position(|&r| r == h) {
            self.focus = k;
            self.picked = true;
        }
    }

    /// The centre of the first card out of the gun named `name`, as last
    /// drawn (the counter's tab, the bag); else of the last gun so named
    /// (the one on sale, or the range's rack, after those owned).
    pub fn card_at(&self, name: &str) -> Option<(f32, f32)> {
        let shop = self.shop.as_ref()?;
        let drawn = |i: &usize| self.rect_of(Hit::Buy(*i)).is_some();
        let card = shop.rows.iter().enumerate().filter(|(i, r)| r.area == ShopArea::Cards && !r.on && r.name == name && drawn(i)).map(|(i, _)| i).next();
        let gun = shop.rows.iter().enumerate().filter(|(i, r)| r.area == ShopArea::Guns && r.name == name && drawn(i)).map(|(i, _)| i).next_back();
        self.rect_of(Hit::Buy(card.or(gun)?)).map(|r| (r.x + r.w / 2.0, r.y + r.h / 2.0))
    }

    /// The shop, drawn whole on one screen.
    pub(super) fn shop_page(&mut self, c: &mut Canvas, s: f32, focus: Option<Hit>) {
        self.hot_card = None;
        self.hot_shot.clear();
        let mut strip: Option<(Rect, Rgba, String)> = None;
        self.settle_shelves();
        let Some(shop) = self.shop.clone() else { return };
        let (sw, sh) = (c.screen.0 as f32, c.screen.1 as f32);
        let (x, g) = (24.0 * s, GAP * s);
        let tabs = self.shop_tabs();
        self.shop_tab = self.shop_tab.min(tabs.len().saturating_sub(1));
        let tab = tabs.get(self.shop_tab).cloned();
        // The keyboard's ring and the pane follow what is picked; until the
        // player picks something the pane tells the planet ahead.
        let picked = focus.filter(|_| self.picked);
        let ring = move |h: Hit| picked == Some(h);
        let hover = self.hover;
        let hot = |r: Rect| hover.is_some_and(|p| r.contains(p));
        let drag = self.drag.filter(|&i| i < shop.rows.len());

        // An opaque floor under the whole shop (polish review finding 8,
        // 11-24: the planet under the menu showed through, a crystal's
        // hexagon behind the bag row). Mid-planet the loadout panel keeps
        // the planet faintly behind it.
        if !shop.field {
            c.rrect(Rect::new(0.0, 0.0, sw, sh), 0.0, [11, 14, 18, 255]);
        }
        // The top bar: where the run is going, and the points.
        let top = TOP * s;
        c.rrect(Rect::new(0.0, 0.0, sw, top), 0.0, [8, 11, 14, 236]);
        c.rrect(Rect::new(0.0, top - s.max(1.0), sw, s.max(1.0)), 0.0, EDGE);
        let purse_w = c.text(Weight::SemiBold, 20.0 * s, (sw - x, 30.0 * s), Align::Right, &shop.purse, ACCENT);
        // The run's planets as a strip before the points (Look D, 11-24),
        // where the heading keeps its whole width beside it.
        let mut room = sw - 2.0 * x - purse_w - 24.0 * s;
        let mut tip = None;
        if let Some(run) = shop.run.as_ref().filter(|r| !r.stops.is_empty()) {
            let sw_ = (run.stops.len() as f32 * 26.0 * s).min(420.0 * s);
            let head = c.atlas.measure(Weight::SemiBold, 18.0 * s, &shop.heading);
            if head <= room - sw_ - 28.0 * s {
                let r = Rect::new(sw - x - purse_w - 28.0 * s - sw_, 6.0 * s, sw_, top - 10.0 * s);
                tip = super::run_strip(c, &run.stops, r, hover, s);
                room -= sw_ + 28.0 * s;
            }
        }
        c.text_fit(Weight::SemiBold, 18.0 * s, (x, 30.0 * s), Align::Left, &shop.heading, room, TEXT);

        // The bottom bar: on (Land; the range's round), out (Give up; leave
        // the range), the range's tools, and the hint or a notice.
        let by = sh - BOTTOM * s;
        c.rrect(Rect::new(0.0, by, sw, sh - by), 0.0, [8, 11, 14, 236]);
        c.rrect(Rect::new(0.0, by, sw, s.max(1.0)), 0.0, EDGE);
        // The way into the box is named for it (the owner, 12-03: he did
        // not like "Back to the range", which the main menu's Gun range
        // showed on the way in too; "Just name it The Gun Range").
        let into = "The gun range";
        let (next, end) = if shop.from_shop { (into, "Back to the shop") } else if shop.range { (into, "Leave the range") } else if shop.field { ("Back to the planet", "") } else { ("Land on the next planet", "Give up the run") };
        let bh = 40.0 * s;
        let bt = by + (BOTTOM * s - bh) / 2.0;
        let wn = c.atlas.measure(Weight::SemiBold, 18.0 * s, next) + 36.0 * s;
        self.item(Rect::new(x, bt, wn, bh), next, "", Hit::Next, true, ring(Hit::Next), c, s);
        // The loadout panel on a planet has no way out but back. Giving
        // up the run takes a second click (12-16).
        let we = if shop.field { -10.0 * s } else { self.give_up_button(x + wn + 10.0 * s, bt, bh, end, ring(Hit::EndRun), c, s) };
        let mut bx = x + wn + 10.0 * s + we + 20.0 * s;
        // A run's shop: its offers tried in the gun range, on the planet
        // ahead's slime (the gun range overhaul, 2026-12-01).
        if shop.to_range {
            let label = "Try in the gun range";
            let wr = c.atlas.measure(Weight::SemiBold, 18.0 * s, label) + 36.0 * s;
            self.item(Rect::new(bx - 10.0 * s, bt, wr, bh), label, "", Hit::ShopRange, false, ring(Hit::ShopRange), c, s);
            bx += wr + 10.0 * s;
        }
        let tools = self.tools();
        if !tools.is_empty() {
            // As big as fits, down to 12.5 units.
            let room = sw - x - bx;
            let width = |px: f32, pad: f32| tools.iter().map(|&i| c.atlas.measure(Weight::SemiBold, px, &shop.rows[i].name) + 2.0 * pad).sum::<f32>() + (tools.len() - 1) as f32 * 6.0 * s;
            let (px, pad) = if width(14.5 * s, 12.0 * s) <= room { (14.5 * s, 12.0 * s) } else { (12.5 * s, 9.0 * s) };
            let th = 34.0 * s;
            for &i in &tools {
                let name = &shop.rows[i].name;
                let r = Rect::new(bx, by + (BOTTOM * s - th) / 2.0, c.atlas.measure(Weight::SemiBold, px, name) + 2.0 * pad, th);
                let lit = hot(r) || ring(Hit::Do(i));
                c.panel(r, 7.0 * s, if lit { BUTTON_HOVER_TOP } else { BUTTON_TOP }, if lit { BUTTON_HOVER_BOTTOM } else { BUTTON_BOTTOM }, 1.0, [255, 255, 255, 30]);
                if ring(Hit::Do(i)) {
                    c.outline(r.inset(-2.0 * s), 9.0 * s, 1.5 * s, ACCENT);
                }
                // The one on (the loadout the gun slots show) reads as on.
                let on = shop.rows[i].on;
                if on {
                    c.outline(r, 7.0 * s, 1.5 * s, ACCENT);
                }
                c.text(Weight::SemiBold, px, (r.x + pad, r.y + r.h / 2.0 + px * 0.36), Align::Left, name, if on { ACCENT } else { TEXT });
                self.hits.push((r, Hit::Do(i)));
                bx = r.right() + 6.0 * s;
            }
            bx += 14.0 * s;
        }
        // The hint whole, or a shorter one, or none (never cut short).
        // (Right-click compares, 12-16, where the bar has the room.)
        let hints: [&str; 3] = if shop.range {
            ["Click picks  ·  Enter takes it  ·  drag a card into or out of the gun  ·  Right-click compares  ·  Tab next tab  ·  Esc to the gun range", "Click picks  ·  Enter takes it  ·  drag a card into or out of the gun  ·  Tab next tab  ·  Esc to the gun range", "Click picks  ·  Enter takes it  ·  Esc back"]
        } else {
            ["Click picks  ·  Enter buys  ·  drag a card into the gun, or out to put it back  ·  Right-click compares  ·  Tab next tab  ·  Esc back", "Click picks  ·  Enter buys  ·  drag a card into the gun, or out to put it back  ·  Tab next tab  ·  Esc back", "Click picks  ·  Enter buys  ·  Esc back"]
        };
        let room = sw - x - bx;
        let base = by + BOTTOM * s / 2.0 + 5.0 * s;
        // Give up armed: what the second click does, in the hint's place.
        let armed = (self.give_up_armed && self.give_up_asks()).then_some(["Give up this run? Click Yes to end it  ·  any other click keeps it going", "Click Yes to end the run"]);
        match &self.notice {
            _ if armed.is_some() => {
                if let Some(h) = armed.iter().flatten().find(|h| c.atlas.measure(Weight::SemiBold, 13.5 * s, h) <= room) {
                    c.text(Weight::SemiBold, 13.5 * s, (sw - x, base), Align::Right, h, BAD);
                }
            }
            // A buy the game refused says why, in the hint's place.
            Some(n) if room > 120.0 * s => {
                c.text_fit(Weight::SemiBold, 14.0 * s, (sw - x, base), Align::Right, n, room, WARN);
            }
            None => {
                if let Some(h) = hints.iter().find(|h| c.atlas.measure(Weight::Medium, 13.5 * s, h) <= room) {
                    c.text(Weight::Medium, 13.5 * s, (sw - x, base), Align::Right, h, MUTED);
                }
            }
            _ => {}
        }

        // The pane at the right, the rest at the left.
        let pw = ((sw / s) * 0.31).clamp(300.0, 420.0) * s;
        let pane = Rect::new(sw - x - pw, top + 10.0 * s, pw, by - 10.0 * s - (top + 10.0 * s));
        let lw = pane.x - 16.0 * s - x;

        // The loadouts as a row of cards over the bench (2026-11-27), the
        // one shown lit: what each holds, who uses it, a turret's
        // quick-build switch, and a new one at the end. The bench moves
        // down under it.
        let rail = !shop.loadouts.is_empty();
        let top_b = if rail {
            // On a short screen (under 640 units high: 200% on 1,280 x 540)
            // a one-line row, so the counter keeps its height.
            let (gap, h) = if sh / s < 640.0 { (4.0, RAIL_LOW) } else { (8.0, RAIL_H) };
            self.loadout_rail(&shop, Rect::new(x, top + gap * s, lw, h * s), ring, c, s);
            top + (gap + h) * s
        } else {
            top
        };
        // The bench: the carried gun's slots and the bag, pinned.
        let gun_name = if rail {
            ""
        } else if !shop.bench.is_empty() {
            shop.bench.as_str()
        } else if shop.turrets {
            "Every turret"
        } else {
            shop.rows.iter().find(|r| r.area == ShopArea::Guns && r.on).map_or("Your gun", |r| r.name.as_str())
        };
        // (Four units higher since the fused shots, 11-24, so the shots'
        // names fit under it.)
        let on = self.gun_cards();
        let line = format!("budget {} of {}  ·  {} of {} slots  ·  fired left to right", shop.budget.0, shop.budget.1, on.len(), shop.slots);
        // Its estimated damage a second at the line's right end (the
        // owner, 2026-11-22): the number large, what it is small before it.
        // Under the row of loadouts the line sits at the right end of the
        // shots' names' row, after them (`late_line`), so the row costs
        // the counter as little height as it can (at 200% on 1080 lines
        // the Squad tab went to two pages with a line of its own).
        let late_line = rail;
        let gy = top_b + 26.0 * s;
        if !late_line {
            let nw = c.text(Weight::SemiBold, 16.5 * s, (x, gy), Align::Left, gun_name, TEXT);
            let mut dps_w = 0.0;
            if let Some(d) = shop.dps {
                let v = dps_pair(d);
                let vw = c.text(Weight::SemiBold, 15.0 * s, (x + lw, gy), Align::Right, &v, TEXT);
                let lab = if shop.turrets && d.close.is_some() { "est. DPS a turret, near / far" } else if shop.turrets || d.close.is_none() { "est. DPS a turret" } else { "est. DPS standing / walking in" };
                let w2 = c.text(Weight::Medium, 12.5 * s, (x + lw - vw - 7.0 * s, gy), Align::Right, lab, MUTED);
                dps_w = vw + 7.0 * s + w2 + 16.0 * s;
            }
            c.text_fit(Weight::Medium, 13.5 * s, (x + nw + 12.0 * s, gy), Align::Left, &line, lw - nw - 12.0 * s - dps_w, MUTED);
        }
        let ch = CARD_H * s;
        let (sx, sroom) = (x + LABEL * s, lw - LABEL * s);
        // Room above the row for the shots' names when there are any: six
        // units (a twelve-unit drop put the armory's bullets on two pages
        // at 200% on 540 lines; an empty gun keeps the old place).
        let fused = !on.is_empty() && shop.shots.len() == on.len();
        let row_y = top_b + if late_line { 24.0 } else if fused { 48.0 } else { 42.0 } * s;
        // How far right the shots' names reach, for the late line.
        let mut names_right = x;
        // The slots' label: what the loadout shown holds (a turret's, a
        // device's), "Gun" before loadouts had cards.
        let label = match shop.loadouts.iter().find(|l| l.shown) {
            Some(l) if l.kind != "Empty" => l.kind.as_str(),
            Some(_) => "Slots",
            None if shop.turrets => "Turrets",
            None => "Gun",
        };
        c.text_fit(Weight::SemiBold, 13.5 * s, (x, row_y + ch / 2.0 + 5.0 * s), Align::Left, label, LABEL * s - 4.0 * s, MUTED);
        let n = (shop.slots as usize).max(on.len()).max(1);
        // Fused shots (the owner's pick, 2026-11-24 15:51Z: "B is best";
        // the six options are `Reports/card-links-2026-11-24/`): the cards
        // of one shot touch inside one frame and shots stand apart, so you
        // see which bullet a Wide or a Trigger works on. The gun's own
        // plain bullet that leftover cards go on, which no card stands
        // for, is a ghost card after them. The slots keep their order (the
        // mock-up moved the every-shot cards to the end; here they stay
        // put, framed where they sit, so a drag lands where it looks).
        let tag = |k: usize| if fused { shop.shots.get(k).copied() } else { None };
        let ghost_shot = shop.plain_shot.filter(|_| fused);
        let ghost_after = ghost_shot.and_then(|p| (0..on.len()).rev().find(|&k| tag(k) == Some(ShotTag::Fired(p))));
        // The row's places: Some(slot), or None for the ghost.
        let mut places: Vec<Option<usize>> = Vec::with_capacity(n + 1);
        for k in 0..n {
            places.push(Some(k));
            if ghost_after == Some(k) {
                places.push(None);
            }
        }
        let group = |p: Option<usize>| match p {
            Some(k) => tag(k).filter(|_| k < on.len()),
            None => ghost_shot.map(ShotTag::Fired),
        };
        let (tight, apart) = (2.0 * s, 14.0 * s);
        let gap_at = |i: usize| -> f32 {
            match (group(places[i - 1]), group(places[i])) {
                (Some(a), Some(b)) if a == b => tight,
                (Some(_), _) | (_, Some(_)) if fused => apart,
                _ => g,
            }
        };
        let gaps: f32 = (1..places.len()).map(gap_at).sum();
        let cw = ((sroom - gaps) / places.len() as f32).min(CARD_W * s);
        let mut px = sx;
        let mut place_rects = Vec::with_capacity(places.len());
        for i in 0..places.len() {
            if i > 0 {
                px += gap_at(i);
            }
            place_rects.push(Rect::new(px, row_y, cw, ch));
            px += cw;
        }
        let slots: Vec<(Rect, Option<usize>)> = places.iter().zip(&place_rects).filter_map(|(p, &r)| p.map(|k| (r, on.get(k).copied()))).collect();
        self.slot_rects = slots.iter().map(|x| x.0).collect();
        // Each run of places in one shot: a frame round them, its name
        // over it.
        if fused {
            let mut i = 0;
            while i < places.len() {
                let Some(t) = group(places[i]) else {
                    i += 1;
                    continue;
                };
                let mut j = i;
                while j + 1 < places.len() && group(places[j + 1]) == Some(t) {
                    j += 1;
                }
                let (a, b) = (place_rects[i], place_rects[j]);
                let f = Rect::new(a.x - 3.0 * s, a.y - 3.0 * s, b.right() - a.x + 6.0 * s, ch + 6.0 * s);
                let (ink, name) = match t {
                    ShotTag::Fired(k) => (SHOT_INKS[k as usize % SHOT_INKS.len()], format!("Shot {}", k + 1)),
                    ShotTag::Every => (EVERY_INK, "Every shot".to_string()),
                    ShotTag::Idle => (FAINT, "Does nothing".to_string()),
                };
                // Take D of living card art (2026-12-02): a fired shot
                // under the cursor plays in the dish, as the squad fires
                // it, on a strip under its frame (over the bag).
                if let ShotTag::Fired(_) = t {
                    let rows: Vec<usize> = places[i..=j].iter().filter_map(|p| p.and_then(|k| on.get(k).copied())).collect();
                    if !rows.is_empty() && drag.is_none() && hot(f) {
                        if self.live_shot == rows {
                            let h = 96.0 * s;
                            let w = (2.0 * h).max(f.w.min(2.0 * h));
                            let x = (f.x + (f.w - w) / 2.0).clamp(x, (sw - w - x).max(x));
                            strip = Some((Rect::new(x, f.bottom() + 8.0 * s, w, w / 2.0), ink, format!("{name}, fired on the next slime")));
                        }
                        self.hot_shot = rows;
                    }
                }
                c.rrect(f, 10.0 * s, with_alpha(ink, 0.08));
                c.outline(f, 10.0 * s, 1.5 * s, with_alpha(ink, 0.8));
                let w = c.text_fit(Weight::SemiBold, 11.5 * s, (f.x + 6.0 * s, f.y - 3.0 * s), Align::Left, &name, f.w - 6.0 * s, ink);
                names_right = names_right.max(f.x + 6.0 * s + w);
                i = j + 1;
            }
            // The ghost: the gun's plain bullet, which the leftovers ride.
            if let Some((r, p)) = places.iter().zip(&place_rects).find(|(p, _)| p.is_none()).map(|(_, &r)| r).zip(ghost_shot) {
                let ink = SHOT_INKS[p as usize % SHOT_INKS.len()];
                c.rrect(r, 8.0 * s, [255, 255, 255, 5]);
                c.outline(r, 8.0 * s, 1.0, with_alpha(ink, 0.45));
                c.text_fit(Weight::SemiBold, 12.5 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 - 1.0 * s), Align::Centre, "Plain bullet", r.w - 10.0 * s, MUTED);
                c.text_fit(Weight::Medium, 11.0 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 13.0 * s), Align::Centre, "the gun's own", r.w - 10.0 * s, FAINT);
            }
        }
        if late_line {
            // The budget and the estimate, right-aligned over the slots,
            // shorter where the shots' names leave less room.
            let base = row_y - 6.0 * s;
            let mut right = x + lw;
            if let Some(d) = shop.dps {
                let v = dps_pair(d);
                let vw = c.text(Weight::SemiBold, 14.0 * s, (right, base), Align::Right, &v, TEXT);
                right -= vw + 6.0 * s;
                let lab = if shop.turrets && d.close.is_some() { "est. DPS a turret, near / far" } else if shop.turrets || d.close.is_none() { "est. DPS a turret" } else { "est. DPS standing / walking in" };
                let short = "DPS";
                let room = right - names_right - 16.0 * s;
                let lw2 = c.atlas.measure(Weight::Medium, 12.5 * s, lab);
                let pick = if lw2 + 200.0 * s <= room { lab } else { short };
                right -= c.text(Weight::Medium, 12.5 * s, (right, base), Align::Right, pick, MUTED) + 14.0 * s;
            }
            let room = right - names_right - 16.0 * s;
            let short = format!("budget {}/{}  ·  {}/{} slots", shop.budget.0, shop.budget.1, on.len(), shop.slots);
            let text = [line.as_str(), short.as_str()].into_iter().find(|t| c.atlas.measure(Weight::Medium, 12.5 * s, t) <= room);
            if let Some(t) = text {
                c.text(Weight::Medium, 12.5 * s, (right, base), Align::Right, t, MUTED);
            }
        }
        let mut from = None;
        for (k, &(r, i)) in slots.iter().enumerate() {
            match i {
                Some(i) => {
                    self.card_tile(&shop.rows[i], r, hot(r) && drag.is_none(), ring(Hit::Buy(i)), Some(k), true, c, s);
                    self.hits.push((r, Hit::Buy(i)));
                    if drag == Some(i) {
                        from = Some(r);
                    }
                }
                None => {
                    c.rrect(r, 8.0 * s, [255, 255, 255, 6]);
                    c.outline(r, 8.0 * s, 1.0, [255, 255, 255, 30]);
                    c.text(Weight::SemiBold, 12.5 * s, (r.x + 7.0 * s, r.y + 18.0 * s), Align::Left, &format!("{}", k + 1), with_alpha(TEXT, 0.5));
                    c.text(Weight::Medium, 13.0 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 9.0 * s), Align::Centre, "empty", FAINT);
                    self.hits.push((r, Hit::Slot(k)));
                }
            }
        }
        // The bag under it: cards at their full width with empty places
        // after them; more cards narrower, then pages.
        let bag_y = row_y + ch + 8.0 * s;
        c.text(Weight::SemiBold, 13.5 * s, (x, bag_y + ch / 2.0 + 5.0 * s), Align::Left, "Bag", MUTED);
        let bag = self.bag_cards();
        let cells = ((sroom + g) / (CARD_W * s + g)).floor().max(1.0) as usize;
        let (bw, per, places) = if bag.len() <= cells {
            (CARD_W * s, cells, cells)
        } else {
            let w = (sroom - (bag.len() - 1) as f32 * g) / bag.len() as f32;
            if w >= CARD_MIN * s {
                (w, bag.len(), bag.len())
            } else {
                let per = ((sroom - 70.0 * s + g) / (CARD_MIN * s + g)).floor().max(1.0) as usize;
                (CARD_MIN * s, per, per)
            }
        };
        let pages = bag.len().div_ceil(per).max(1);
        // The keyboard on a card in the bag: its page.
        if std::mem::take(&mut self.follow) {
            if let Some(k) = focus.and_then(|h| bag.iter().position(|&b| Hit::Buy(b) == h)) {
                self.bag_sheet = k / per;
            }
        }
        self.bag_sheet = self.bag_sheet.min(pages - 1);
        let shown = &bag[(self.bag_sheet * per).min(bag.len())..((self.bag_sheet + 1) * per).min(bag.len())];
        // An empty bag is one quiet place that says what it is for, not a
        // row of empty outlines (Look D, 11-20).
        if bag.is_empty() {
            let r = Rect::new(sx, bag_y, sroom, ch);
            c.rrect(r, 8.0 * s, [255, 255, 255, 6]);
            c.outline(r, 8.0 * s, 1.0, [255, 255, 255, 24]);
            let say = if shop.range { "Cards off the gun wait here" } else { "Cards with no room on the gun wait here" };
            c.text_fit(Weight::Medium, 13.0 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0 * s), Align::Centre, say, r.w - 24.0 * s, FAINT);
        }
        for k in 0..if bag.is_empty() { 0 } else { places } {
            let r = Rect::new(sx + k as f32 * (bw + g), bag_y, bw, ch);
            match shown.get(k) {
                Some(&i) => {
                    self.card_tile(&shop.rows[i], r, hot(r) && drag.is_none(), ring(Hit::Buy(i)), None, true, c, s);
                    self.hits.push((r, Hit::Buy(i)));
                    if drag == Some(i) {
                        from = Some(r);
                    }
                }
                None => c.outline(r, 8.0 * s, 1.0, [255, 255, 255, 18]),
            }
        }
        if pages > 1 {
            // "<" and ">" at the row's end.
            for (k, (t, by_)) in [("<", -1isize), (">", 1)].into_iter().enumerate() {
                let r = Rect::new(x + lw - (2 - k) as f32 * 32.0 * s + 2.0 * s, bag_y, 30.0 * s, ch);
                c.panel(r, 7.0 * s, if hot(r) { BUTTON_HOVER_TOP } else { BUTTON_TOP }, if hot(r) { BUTTON_HOVER_BOTTOM } else { BUTTON_BOTTOM }, 1.0, [255, 255, 255, 30]);
                c.text(Weight::SemiBold, 15.0 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.5 * s), Align::Centre, t, TEXT);
                self.hits.push((r, Hit::BagFlip(by_)));
            }
        }
        let bag_rect = Rect::new(x, bag_y, lw, ch);
        self.bag = Some(bag_rect);

        // (Not the Owned tab, which opens from the loadouts' row, 12-16.)
        let row_tabs: Vec<(usize, &ShopTab)> = tabs.iter().enumerate().filter(|(_, t)| t.kind != TabKind::Owned || shop.loadouts.is_empty()).collect();
        // The tabs: the name and how many are on offer there, a dot where
        // something can be bought now; as big as fits, down to 12.5 units.
        let ty = bag_y + ch + 12.0 * s;
        let th = 34.0 * s;
        let count = |t: &ShopTab| t.rows.iter().filter(|&&i| !shop.rows[i].on && !owned(&shop.rows[i])).count();
        let dot = |t: &ShopTab| !shop.range && t.rows.iter().any(|&i| shop.rows[i].ready && !shop.rows[i].price.is_empty());
        let size = |c: &Canvas, px: f32, counts: bool| -> Vec<f32> {
            // (Room for two digits and the dot whether shown or not, so a
            // buy that changes them moves no tab: the owner, 11-15 02:58Z,
            // "everything shifts in the shop".)
            let digits = |t: &ShopTab| c.atlas.measure(Weight::Medium, px, &count(t).to_string()).max(c.atlas.measure(Weight::Medium, px, "88"));
            row_tabs.iter().map(|(_, t)| c.atlas.measure(Weight::SemiBold, px, &t.name) + if counts { 8.0 * s + digits(t) } else { 0.0 } + if shop.range { 0.0 } else { 12.0 * s } + 24.0 * s).collect()
        };
        let fits = |w: &[f32]| w.iter().sum::<f32>() + w.len().saturating_sub(1) as f32 * 6.0 * s <= lw;
        let (px, counts) = [(15.0, true), (14.0, true), (13.0, true), (12.5, true), (12.5, false)].into_iter().map(|(p, k)| (p * s, k)).find(|&(p, k)| fits(&size(c, p, k))).unwrap_or((12.5 * s, false));
        let mut tx = x;
        for (&(k, t), w) in row_tabs.iter().zip(size(c, px, counts)) {
            let r = Rect::new(tx, ty, w, th);
            let lit = k == self.shop_tab;
            let (t0, t1) = match (lit, hot(r)) {
                (true, _) => ([40, 70, 98, 255], [30, 54, 78, 255]),
                (false, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM),
                (false, false) => (BUTTON_TOP, BUTTON_BOTTOM),
            };
            c.panel(r, 8.0 * s, t0, t1, 1.0, if lit { ACCENT } else { [255, 255, 255, 30] });
            let base = r.y + r.h / 2.0 + px * 0.36;
            let mut at = r.x + 12.0 * s + c.text(Weight::SemiBold, px, (r.x + 12.0 * s, base), Align::Left, &t.name, if lit { TEXT } else { MUTED });
            if counts {
                c.text(Weight::Medium, px, (at + 8.0 * s, base), Align::Left, &count(t).to_string(), if lit { ACCENT } else { FAINT });
                at += 8.0 * s + c.atlas.measure(Weight::Medium, px, &count(t).to_string()).max(c.atlas.measure(Weight::Medium, px, "88"));
            }
            if dot(t) {
                c.rrect(Rect::new(at + 6.0 * s, r.y + r.h / 2.0 - 3.0 * s, 6.0 * s, 6.0 * s), 3.0 * s, ENERGY);
            }
            self.hits.push((r, Hit::ShopTab(k)));
            tx = r.right() + 6.0 * s;
        }
        // The cards on trial, whichever tab is open (12-16: a tab change
        // keeps them now): a pill after the tabs that shows them.
        if let Some(t) = shop.trial.as_ref().filter(|t| t.count > 0) {
            let say = format!("{} on trial", t.count);
            let pw = c.atlas.measure(Weight::SemiBold, 13.0 * s, &say) + 26.0 * s;
            if tx + 6.0 * s + pw <= x + lw {
                let r = Rect::new(tx + 6.0 * s, ty + 3.0 * s, pw, th - 6.0 * s);
                c.rrect(r, r.h / 2.0, with_alpha(ACCENT, if hot(r) { 0.22 } else { 0.12 }));
                c.outline(r, r.h / 2.0, 1.5 * s, with_alpha(ACCENT, 0.85));
                c.text(Weight::SemiBold, 13.0 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 4.5 * s), Align::Centre, &say, ACCENT);
                self.hits.push((r, Hit::Trying));
            }
        }

        // The counter: the tab's things.
        let cy = ty + th + 8.0 * s;
        let counter = Rect::new(x, cy, lw, by - 10.0 * s - cy);
        self.glass(counter, c, s);
        let area = counter.inset(12.0 * s);
        self.sheets = 1;
        if let Some(tab) = &tab {
            // Laid out by places, an offer bought keeping its own (12-16).
            let n = tab.places.len();
            let row_of = |p: &Spot| if let Spot::Row(i) = p { Some(*i) } else { None };
            // The page the keyboard's row is on, else the one turned to.
            let at = (self.focus < tab.rows.len()).then(|| tab.place_of(self.focus));
            let page = |per: usize, pages: usize, me: &mut Self| {
                me.per = per;
                me.sheets = pages;
                me.sheet = at.map_or(me.sheet, |f| f / per.max(1)).min(pages - 1);
                me.sheet * per..((me.sheet + 1) * per).min(n)
            };
            match tab.kind {
                TabKind::Guns => {
                    // A table: each gun's numbers against the carried one's,
                    // then (2026-11-28) each turret's against the one in
                    // the loadout shown, a second header over them.
                    let head = 24.0 * s;
                    let gap = 30.0 * s;
                    let area_of = |p: &Spot| match p {
                        Spot::Row(i) => shop.rows[*i].area,
                        Spot::Sold(m) => m.area,
                    };
                    let turrets = tab.places.iter().filter(|p| area_of(p) == ShopArea::Turrets).count();
                    let guns = n - turrets;
                    let both = turrets > 0 && guns > 0;
                    let heads = if both { 2.0 * head + gap } else { head };
                    let fit = |rh: f32, heads: f32| ((area.h - heads) / rh).floor().max(1.0) as usize;
                    let range = if !both || fit(ROW_LEAST * s, heads) >= n {
                        let rh = if fit(ROW * s, heads) >= n { ROW * s } else { (((area.h - heads) / n as f32).floor()).max(ROW_LEAST * s) };
                        let per = if fit(rh, heads) >= n { n } else { ((area.h - heads - PAGER * s) / rh).floor().max(1.0) as usize };
                        (page(per, n.div_ceil(per.max(1)).max(1), self), rh)
                    } else {
                        // Too short for both tables (200% on a small
                        // screen): the guns' pages, then the turrets'.
                        let rh = ROW_LEAST * s;
                        let per = ((area.h - head - PAGER * s) / rh).floor().max(1.0) as usize;
                        let (pg, pt) = (guns.div_ceil(per), turrets.div_ceil(per));
                        self.per = per;
                        self.sheets = pg + pt;
                        let of = |f: usize| if f < guns { f / per } else { pg + (f - guns) / per };
                        self.sheet = at.map_or(self.sheet, of).min(pg + pt - 1);
                        let k = self.sheet;
                        let r = if k < pg { k * per..((k + 1) * per).min(guns) } else { guns + (k - pg) * per..(guns + (k - pg + 1) * per).min(n) };
                        (r, rh)
                    };
                    let (range, rh) = range;
                    let on_page = &tab.places[range];
                    let (g_rows, t_rows): (Vec<Spot>, Vec<Spot>) = on_page.iter().cloned().partition(|p| area_of(p) != ShopArea::Turrets);
                    let mut top = area.y;
                    if !g_rows.is_empty() {
                        let h = head + g_rows.len() as f32 * rh + if t_rows.is_empty() { area.h } else { 0.0 };
                        let sub = Rect::new(area.x, top, area.w, h.min(area.bottom() - top));
                        self.gun_table(&shop, &g_rows, &t_rows, ShopArea::Guns, sub, head, rh, &ring, c, s);
                        top += head + g_rows.len() as f32 * rh + gap;
                        // A thin rule between the two tables (Look's review).
                        if !t_rows.is_empty() {
                            c.rrect(Rect::new(area.x + 8.0 * s, top - gap / 2.0 - 3.0 * s, area.w - 16.0 * s, 1.0 * s), 0.0, [255, 255, 255, 22]);
                        }
                    }
                    if !t_rows.is_empty() {
                        let sub = Rect::new(area.x, top, area.w, (area.bottom() - top).max(head + rh));
                        self.gun_table(&shop, &t_rows, &g_rows, ShopArea::Turrets, sub, head, rh, &ring, c, s);
                    }
                }
                TabKind::Compare => self.compare_table(&shop, &tab.rows, area, &ring, c, s),
                TabKind::Owned => {
                    let (per_row, w, per, pages) = flow(n, area, OWNED_W * s, area.w, OWNED_H * s, g, PAGER * s);
                    let range = page(per, pages, self);
                    for (j, k) in range.clone().enumerate() {
                        let Some(i) = row_of(&tab.places[k]) else { continue };
                        let r = Rect::new(area.x + (j % per_row) as f32 * (w + g), area.y + (j / per_row) as f32 * (OWNED_H * s + g), w, OWNED_H * s);
                        self.owned_card(&shop, &shop.rows[i], r, hot(r), ring(Hit::Buy(i)), c, s);
                        self.hits.push((r, Hit::Buy(i)));
                    }
                }
                TabKind::Tiles if parted(&tab.places, &shop.rows, area, g, s).is_some() => {
                    let (cols, w, h, head) = parted(&tab.places, &shop.rows, area, g, s).unwrap_or_default();
                    page(n, 1, self);
                    for (k, (name, spots)) in cols.iter().enumerate() {
                        let x0 = area.x + k as f32 * (w + g);
                        c.text(Weight::SemiBold, 13.5 * s, (x0 + 4.0 * s, area.y + 17.0 * s), Align::Left, name, MUTED);
                        for (j, p) in spots.iter().enumerate() {
                            let r = Rect::new(x0, area.y + head + j as f32 * (h + g), w, h);
                            let Some(i) = row_of(p) else {
                                self.sold_place(p, r, c, s);
                                continue;
                            };
                            self.shelf_row(&shop.rows[i], shop.base().0, r, hot(r), ring(Hit::Buy(i)), c, s);
                            self.hits.push((r, Hit::Buy(i)));
                        }
                    }
                }
                TabKind::Tiles if hand(n, area, g, s, |w| self.hand_need(&shop, &tab.rows, w, c, s)).is_some() => {
                    let (x0, y0, w, h) = hand(n, area, g, s, |w| self.hand_need(&shop, &tab.rows, w, c, s)).unwrap_or((area.x, area.y, area.w, area.h));
                    let fit = self.hand_need(&shop, &tab.rows, w, c, s);
                    page(n, 1, self);
                    for (j, p) in tab.places.iter().enumerate() {
                        let r = Rect::new(x0 + j as f32 * (w + g), y0, w, h);
                        let Some(i) = row_of(p) else {
                            self.sold_place(p, r, c, s);
                            continue;
                        };
                        self.hand_card(&shop.rows[i], shop.base().0, shop.base().1, r, fit, hot(r), ring(Hit::Buy(i)), c, s);
                        self.hits.push((r, Hit::Buy(i)));
                    }
                }
                TabKind::Tiles if shelf(n, area, g, s).is_some() => {
                    let (cols, w, h) = shelf(n, area, g, s).unwrap_or((1, area.w, SHELF_H * s));
                    page(n, 1, self);
                    for (j, p) in tab.places.iter().enumerate() {
                        let r = Rect::new(area.x + (j % cols) as f32 * (w + g), area.y + (j / cols) as f32 * (h + g), w, h);
                        let Some(i) = row_of(p) else {
                            self.sold_place(p, r, c, s);
                            continue;
                        };
                        self.shelf_row(&shop.rows[i], shop.base().0, r, hot(r), ring(Hit::Buy(i)), c, s);
                        self.hits.push((r, Hit::Buy(i)));
                    }
                }
                TabKind::Tiles => {
                    let (per_row, w, per, pages) = flow(n, area, TILE_W * s, TILE_W * s * 1.3, TILE_H * s, g, PAGER * s);
                    let range = page(per, pages, self);
                    for (j, k) in range.clone().enumerate() {
                        let r = Rect::new(area.x + (j % per_row) as f32 * (w + g), area.y + (j / per_row) as f32 * (TILE_H * s + g), w, TILE_H * s);
                        let Some(i) = row_of(&tab.places[k]) else {
                            self.sold_place(&tab.places[k], r, c, s);
                            continue;
                        };
                        self.tile(&shop.rows[i], r, hot(r), ring(Hit::Buy(i)), c, s);
                        self.hits.push((r, Hit::Buy(i)));
                    }
                }
                TabKind::Cards => {
                    if self.card_grid(&shop, tab, area, ring, &mut from, c, s) {
                    } else if let Some((x0, y0, w, h)) = hand(n, area, g, s, |w| self.hand_need(&shop, &tab.rows, w, c, s)) {
                        let fit = self.hand_need(&shop, &tab.rows, w, c, s);
                        page(n, 1, self);
                        for (j, p) in tab.places.iter().enumerate() {
                            let r = Rect::new(x0 + j as f32 * (w + g), y0, w, h);
                            let Some(i) = row_of(p) else {
                                self.sold_place(p, r, c, s);
                                continue;
                            };
                            self.hand_card(&shop.rows[i], shop.base().0, shop.base().1, r, fit, hot(r) && drag.is_none(), ring(Hit::Buy(i)), c, s);
                            self.hits.push((r, Hit::Buy(i)));
                            if drag == Some(i) {
                                from = Some(r);
                            }
                        }
                    } else if let Some((cols, w, h)) = shelf(n, area, g, s) {
                        page(n, 1, self);
                        for (j, p) in tab.places.iter().enumerate() {
                            let r = Rect::new(area.x + (j % cols) as f32 * (w + g), area.y + (j / cols) as f32 * (h + g), w, h);
                            let Some(i) = row_of(p) else {
                                self.sold_place(p, r, c, s);
                                continue;
                            };
                            self.shelf_row(&shop.rows[i], shop.base().0, r, hot(r) && drag.is_none(), ring(Hit::Buy(i)), c, s);
                            self.hits.push((r, Hit::Buy(i)));
                            if drag == Some(i) {
                                from = Some(r);
                            }
                        }
                    } else {
                        let (per_row, w, per, pages) = flow(n, area, CARD_W * s, CARD_MAX * s, ch, g, PAGER * s);
                        let range = page(per, pages, self);
                        for (j, k) in range.clone().enumerate() {
                            let r = Rect::new(area.x + (j % per_row) as f32 * (w + g), area.y + (j / per_row) as f32 * (ch + g), w, ch);
                            let Some(i) = row_of(&tab.places[k]) else {
                                self.sold_place(&tab.places[k], r, c, s);
                                continue;
                            };
                            self.card_tile(&shop.rows[i], r, hot(r) && drag.is_none(), ring(Hit::Buy(i)), None, true, c, s);
                            self.hits.push((r, Hit::Buy(i)));
                            if drag == Some(i) {
                                from = Some(r);
                            }
                        }
                    }
                }
            }
            if self.sheets > 1 {
                self.pager(c, counter.right() - 12.0 * s, counter.bottom() - 40.0 * s, s);
            }
        } else {
            c.text(Weight::Medium, 15.0 * s, (area.x, area.y + 20.0 * s), Align::Left, "Nothing on offer", MUTED);
        }

        // The pane: the thing under the pointer (the owner, 2026-11-22:
        // "hover over should show what is the info, I don't need to
        // select"), else the picked thing, else the planet ahead. The
        // hits this frame has laid so far are the gun, the bag, the tabs,
        // the counter and the bottom bar's tools.
        let peek = match (drag, hover) {
            (None, Some(p)) if !pane.contains(p) => self.hits.iter().rev().find(|(r, h)| r.contains(p) && matches!(h, Hit::Buy(_) | Hit::Do(_))).map(|x| x.1),
            _ => None,
        };
        self.pane(&shop, peek.filter(|&h| Some(h) != picked), picked, pane, c, s);

        // A card being dragged: a hole where it was, its landing place
        // ringed, the card under the pointer.
        if let (Some(i), Some(p)) = (drag, hover) {
            if let Some(r) = from {
                c.rrect(r, 8.0 * s, [4, 6, 8, 170]);
                c.outline(r, 8.0 * s, 1.0, [255, 255, 255, 40]);
            }
            match self.drop_at(i, p) {
                Some(StartEvent::Move(_, k)) => {
                    let r = self.slot_rects[k];
                    c.outline(r.inset(-3.0 * s), 11.0 * s, 2.5 * s, ACCENT);
                    c.rrect(Rect::new(r.x - 5.0 * s, r.y + 6.0 * s, 3.0 * s, r.h - 12.0 * s), 1.5 * s, ACCENT);
                }
                // Off the gun a tried card goes back to the shelf (12-11),
                // an owned one to the bag.
                Some(_) if !shop.rows[i].trying => c.outline(bag_rect.inset(-3.0 * s), 11.0 * s, 2.0 * s, with_alpha(ACCENT, 0.7)),
                _ => {}
            }
            let r = Rect::new(p.0 - CARD_W * s / 2.0, p.1 - ch * 0.4, CARD_W * s, ch);
            c.rrect(Rect::new(r.x + 4.0 * s, r.y + 6.0 * s, r.w, r.h), 9.0 * s, [0, 0, 0, 110]);
            self.card_tile(&shop.rows[i], r, true, false, None, true, c, s);
            if shop.rows[i].trying && matches!(self.drop_at(i, p), Some(StartEvent::Buy(_))) {
                c.text(Weight::SemiBold, 14.0 * s, (r.x + r.w / 2.0, r.bottom() + 18.0 * s), Align::Centre, "Let go to put it back", ACCENT);
            }
        }
        // The hovered shot's dish (take D), over the bag under the row.
        if let Some((r, ink, words)) = strip {
            let back = Rect::new(r.x - 6.0 * s, r.y - 6.0 * s, r.w + 12.0 * s, r.h + 30.0 * s);
            c.shadow(back, 10.0 * s, 14.0 * s, 4.0 * s, [0, 0, 0, 120]);
            c.rrect(back, 10.0 * s, [14, 17, 22, 245]);
            c.live(r, 6.0 * s, 0, 255);
            c.outline(r, 6.0 * s, 1.0 * s, with_alpha(ink, 0.8));
            c.text_fit(Weight::Medium, 11.5 * s, (r.x + 2.0 * s, r.bottom() + 17.0 * s), Align::Left, &words, r.w - 4.0 * s, MUTED);
        }
        // The strip's bead under the pointer, named, over everything.
        if let Some((at, t)) = tip.filter(|_| drag.is_none()) {
            super::strip_tip(c, at, &t, s);
        }
    }

    /// The row of loadout cards over the bench (2026-11-27). Each card:
    /// its number, what it holds, who uses it and its cards; a turret's
    /// quick-build switch at its right ("Build 2" while on); the one the
    /// gun slots show lit. Narrower cards drop words, never the switch.
    fn loadout_rail(&mut self, shop: &Shop, area: Rect, ring: impl Fn(Hit) -> bool, c: &mut Canvas, s: f32) {
        let hover = self.hover;
        let hot = |r: Rect| hover.is_some_and(|p| r.contains(p));
        let g = GAP * s;
        // The Owned tab as a drawer at the row's end (the store review,
        // 12-16: the tab row mixed what you buy with what you have; your
        // gear sits by your loadouts): "Owned" and how many, lit while
        // open; a click on it open shuts it.
        let tabs = self.shop_tabs();
        let area = match tabs.iter().position(|t| t.kind == TabKind::Owned) {
            Some(k) => {
                let n = tabs[k].rows.len().to_string();
                let px = 13.5 * s;
                let gw = (c.atlas.measure(Weight::SemiBold, px, OWNED) + c.atlas.measure(Weight::Medium, px, &n) + 38.0 * s).min(area.w * 0.3);
                let r = Rect::new(area.right() - gw, area.y, gw, area.h);
                let open = self.shop_tab == k;
                let (t0, t1, edge) = match (open, hot(r)) {
                    (true, _) => ([40, 70, 98, 255], [30, 54, 78, 255], ACCENT),
                    (false, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM, [255, 255, 255, 40]),
                    (false, false) => (BUTTON_TOP, BUTTON_BOTTOM, [255, 255, 255, 26]),
                };
                c.panel(r, 8.0 * s, t0, t1, if open { 1.5 } else { 1.0 }, edge);
                let base = r.y + r.h / 2.0 + px * 0.36;
                let w = c.text(Weight::SemiBold, px, (r.x + 14.0 * s, base), Align::Left, OWNED, if open { TEXT } else { MUTED });
                c.text(Weight::Medium, px, (r.x + 14.0 * s + w + 8.0 * s, base), Align::Left, &n, if open { ACCENT } else { FAINT });
                self.hits.push((r, Hit::ShopTab(k)));
                Rect::new(area.x, area.y, (area.w - gw - g).max(0.0), area.h)
            }
            None => area,
        };
        let nl = shop.loadouts.len();
        let new = shop.new_loadout;
        let n = nl + usize::from(new.is_some());
        let even = (area.w - n.saturating_sub(1) as f32 * g) / n.max(1) as f32;
        let (w, nw) = match new {
            None => (even.min(RAIL_MAX * s), 0.0),
            Some(_) if even <= RAIL_NEW * s => (even, even),
            Some(_) => (((area.w - RAIL_NEW * s - nl as f32 * g) / nl.max(1) as f32).min(RAIL_MAX * s), RAIL_NEW * s),
        };
        let mut cx = area.x;
        for l in &shop.loadouts {
            let r = Rect::new(cx, area.y, w, area.h);
            cx += w + g;
            let lit = hot(r);
            let (t0, t1, edge) = match (l.shown, lit) {
                (true, _) => ([40, 70, 98, 255], [30, 54, 78, 255], ACCENT),
                (false, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM, [255, 255, 255, 40]),
                (false, false) => (BUTTON_TOP, BUTTON_BOTTOM, [255, 255, 255, 26]),
            };
            c.panel(r, 8.0 * s, t0, t1, if l.shown { 1.5 } else { 1.0 }, edge);
            if ring(Hit::Do(l.row)) {
                c.outline(r.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
            }
            self.hits.push((r, Hit::Do(l.row)));
            // The number in its badge.
            let d = if r.h < 40.0 * s { 20.0 * s } else { 22.0 * s };
            let pad = if w < 96.0 * s { 6.0 * s } else { 10.0 * s };
            let badge = Rect::new(r.x + pad, r.y + (r.h - d) / 2.0, d, d);
            c.rrect(badge, 6.0 * s, if l.shown { ACCENT } else { [255, 255, 255, 22] });
            c.text(Weight::SemiBold, 13.5 * s, (badge.x + d / 2.0, badge.y + d / 2.0 + 5.0 * s), Align::Centre, &l.n.to_string(), if l.shown { [12, 20, 28, 255] } else { TEXT });
            // The quick-build switch at the right.
            let mut right = r.right() - 8.0 * s;
            if let Some((q, slot)) = l.quick {
                let ready = shop.rows.get(q).is_some_and(|x| x.ready);
                let words = match slot {
                    Some(k) if w >= 150.0 * s => format!("Build {k}"),
                    Some(k) => format!("B{k}"),
                    None if w >= 190.0 * s => "Quick build".to_string(),
                    None if w >= 150.0 * s => "Quick".to_string(),
                    None => "Q".to_string(),
                };
                let px = 12.5 * s;
                let pw = c.atlas.measure(Weight::SemiBold, px, &words) + 14.0 * s;
                let ph = if r.h < 40.0 * s { 22.0 * s } else { 24.0 * s };
                let pr = Rect::new(right - pw, r.y + (r.h - ph) / 2.0, pw, ph);
                let (fill, line, ink) = match slot {
                    Some(_) => (with_alpha(ACCENT, 0.22), ACCENT, ACCENT),
                    None if ready && hot(pr) => ([255, 255, 255, 24], [255, 255, 255, 90], TEXT),
                    None if ready => ([0, 0, 0, 0], [255, 255, 255, 50], MUTED),
                    None => ([0, 0, 0, 0], [255, 255, 255, 22], FAINT),
                };
                c.rrect(pr, 12.0 * s, fill);
                c.outline(pr, 12.0 * s, 1.0 * s, line);
                if ring(Hit::Do(q)) {
                    c.outline(pr.inset(-2.0 * s), 14.0 * s, 1.5 * s, ACCENT);
                }
                c.text(Weight::SemiBold, px, (pr.x + pw / 2.0, pr.y + pr.h / 2.0 + px * 0.36), Align::Centre, &words, ink);
                self.hits.push((pr, Hit::Do(q)));
                right = pr.x - 6.0 * s;
            }
            // What it holds, and under it who uses it and its cards; on a
            // narrow card its icon only.
            let tx = badge.right() + 8.0 * s;
            let room = right - tx;
            if room < 44.0 * s {
                let ic = 18.0 * s;
                if room >= ic {
                    c.icon(l.icon, (tx, r.y + (r.h - ic) / 2.0), ic, if l.kind == "Empty" { FAINT } else { TEXT });
                }
                continue;
            }
            let ink = if l.kind == "Empty" { MUTED } else { TEXT };
            if r.h < 40.0 * s {
                // One line: what it holds, its cards after it where they fit.
                let base = r.y + r.h / 2.0 + 5.0 * s;
                let nw = c.text_fit(Weight::SemiBold, 14.0 * s, (tx, base), Align::Left, &l.holds, room, ink);
                let tail = format!("\u{b7} {}", l.cards);
                if nw + 8.0 * s + c.atlas.measure(Weight::Medium, 12.5 * s, &tail) <= room {
                    c.text(Weight::Medium, 12.5 * s, (tx + nw + 8.0 * s, base), Align::Left, &tail, MUTED);
                }
                continue;
            }
            c.text_fit(Weight::SemiBold, 14.5 * s, (tx, r.y + 19.0 * s), Align::Left, &l.holds, room, ink);
            let cards = match l.cards {
                0 => "no cards".to_string(),
                1 => "1 card".to_string(),
                k => format!("{k} cards"),
            };
            let who = if l.roles.is_empty() { l.kind.clone() } else { l.roles.join(", ") };
            // Who uses it and its cards; short of room its cards alone,
            // whole (the store review, 12-16: "Turret · no c…").
            let both = format!("{who} \u{b7} {cards}");
            let under = if l.kind == "Empty" {
                "put a gun or turret in".to_string()
            } else if c.atlas.measure(Weight::Medium, 12.5 * s, &both) <= room {
                both
            } else {
                cards
            };
            let tint = if l.roles.is_empty() { MUTED } else { with_alpha(ACCENT, 0.9) };
            c.text_fit(Weight::Medium, 12.5 * s, (tx, r.y + 36.0 * s), Align::Left, &under, room, if l.kind == "Empty" { FAINT } else { tint });
        }
        if let Some(i) = new {
            let r = Rect::new(cx, area.y, nw, area.h);
            let lit = hot(r) || ring(Hit::Do(i));
            c.rrect(r, 8.0 * s, if lit { [255, 255, 255, 16] } else { [255, 255, 255, 5] });
            c.outline(r, 8.0 * s, 1.0 * s, if lit { [255, 255, 255, 90] } else { [255, 255, 255, 36] });
            if ring(Hit::Do(i)) {
                c.outline(r.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
            }
            let words = if nw >= 110.0 * s { "+ New loadout" } else if nw >= 50.0 * s { "+ New" } else { "+" };
            c.text_fit(Weight::SemiBold, 13.5 * s, (r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0 * s), Align::Centre, words, r.w - 10.0 * s, if lit { TEXT } else { MUTED });
            self.hits.push((r, Hit::Do(i)));
        }
    }

    /// A gun, turret design or device owned, on the Owned tab (2026-11-27):
    /// its icon, name and kind, its rolls on one line, and at the right
    /// the loadout it is in ("In 2", lit when it is the one shown) or
    /// "Spare". A pick puts it in the loadout shown.
    #[allow(clippy::too_many_arguments)]
    fn owned_card(&self, shop: &Shop, row: &ShopRow, r: Rect, hot: bool, focused: bool, c: &mut Canvas, s: f32) {
        self.face(r, row.ready || row.on, row.on, hot, focused, c, s);
        let dim: f32 = if row.ready || row.on { 1.0 } else { 0.55 };
        let ic = 30.0 * s;
        c.icon(row.icon, (r.x + 14.0 * s, r.y + (r.h - ic) / 2.0), ic, with_alpha(if row.on { ACCENT } else { row.tint }, dim));
        let tx = r.x + 14.0 * s + ic + 14.0 * s;
        // Where it is: "In this loadout", "In 3", or "Spare".
        let (tag, ink, fill) = if row.on {
            ("In this loadout".to_string(), [12, 20, 28, 255], ACCENT)
        } else if let Some(n) = row.state.strip_prefix("Loadout ") {
            (if r.w >= 340.0 * s { format!("In loadout {n}") } else { format!("In {n}") }, TEXT, [255, 255, 255, 26])
        } else {
            ("Spare".to_string(), GOOD, with_alpha(GOOD, 0.14))
        };
        let px = 12.5 * s;
        let tw = c.atlas.measure(Weight::SemiBold, px, &tag) + 16.0 * s;
        let tr = Rect::new(r.right() - 12.0 * s - tw, r.y + 12.0 * s, tw, 22.0 * s);
        c.rrect(tr, 11.0 * s, fill);
        c.text(Weight::SemiBold, px, (tr.x + tw / 2.0, tr.y + tr.h / 2.0 + px * 0.36), Align::Centre, &tag, ink);
        // Its name and kind.
        let kind = match row.area {
            ShopArea::Guns => "gun",
            ShopArea::Turrets => "turret",
            _ if row.icon == Icon::Turret || row.about.contains("wall") || row.bars.iter().any(|b| b.0 == "Reach" && b.2.starts_with('x')) => "turret",
            _ => "device",
        };
        let room = (tr.x - 10.0 * s - tx).max(40.0 * s);
        let nw = c.text_fit(Weight::SemiBold, 15.5 * s, (tx, r.y + 28.0 * s), Align::Left, &row.name, room, with_alpha(TEXT, dim.max(0.6)));
        if nw + 8.0 * s < room {
            c.text_fit(Weight::Medium, 12.5 * s, (tx + nw + 8.0 * s, r.y + 28.0 * s), Align::Left, kind, room - nw - 8.0 * s, FAINT);
        }
        // Its rolls, one line: "range 22 · rate 1.4/s · 3 slots"; those
        // that don't fit left off whole, never cut mid-word (the store
        // review, 12-16); the pane has them all.
        let mut rolls: Vec<String> = row
            .bars
            .iter()
            .map(|(l, _, v)| match l.as_str() {
                "Cooldown" => v.clone(),
                "Card slots" | "Slots" => format!("{v} slots"),
                "Over walls" => "over walls".to_string(),
                _ => format!("{} {v}", l.to_lowercase()),
            })
            .collect();
        let full = r.right() - 12.0 * s - tx;
        while rolls.len() > 1 && c.atlas.measure(Weight::Medium, 13.0 * s, &rolls.join(" \u{b7} ")) > full {
            rolls.pop();
        }
        c.text_fit(Weight::Medium, 13.0 * s, (tx, r.y + 50.0 * s), Align::Left, &rolls.join(" \u{b7} "), full, with_alpha(ACCENT, dim.max(0.6)));
        // What a pick does, or why it can't.
        let say = if row.on {
            "Fires the cards in the slots above".to_string()
        } else if !row.ready {
            "Not for the squads' loadout: show another".to_string()
        } else {
            let shown = shop.loadouts.iter().find(|l| l.shown).map_or(String::new(), |l| format!(" {}", l.n));
            format!("Pick to put it in loadout{shown}")
        };
        c.text_fit(Weight::Medium, 12.5 * s, (tx, r.y + 70.0 * s), Align::Left, &say, full, FAINT);
    }

    /// The gun range's bullets as a grid, shape by payload, when every card
    /// on the tab has its own cell and the grid fits; false otherwise.
    #[allow(clippy::too_many_arguments)]
    fn card_grid(&mut self, shop: &Shop, tab: &ShopTab, area: Rect, ring: impl Fn(Hit) -> bool, from: &mut Option<Rect>, c: &mut Canvas, s: f32) -> bool {
        let cells: Vec<_> = tab.rows.iter().map(|&i| shop.rows[i].cell.clone()).collect();
        if cells.iter().any(|x| x.is_none()) || cells.is_empty() {
            return false;
        }
        let cells: Vec<((u8, String), (u8, String))> = cells.into_iter().flatten().collect();
        let mut rows: Vec<(u8, String)> = cells.iter().map(|x| x.0.clone()).collect();
        let mut cols: Vec<(u8, String)> = cells.iter().map(|x| x.1.clone()).collect();
        rows.sort();
        rows.dedup();
        cols.sort();
        cols.dedup();
        let mut seen: Vec<(u8, u8)> = cells.iter().map(|x| (x.0 .0, x.1 .0)).collect();
        seen.sort();
        seen.dedup();
        if seen.len() < cells.len() {
            return false;
        }
        let g = 6.0 * s;
        let head = 22.0 * s;
        let label = rows.iter().map(|r| c.atlas.measure(Weight::SemiBold, 14.0 * s, &r.1)).fold(0.0f32, f32::max) + 14.0 * s;
        let w = (area.w - label - (cols.len() - 1) as f32 * g) / cols.len() as f32;
        let h = ((area.h - head - (rows.len() - 1) as f32 * g) / rows.len() as f32).min(CARD_H * s);
        if h < 36.0 * s || w < 64.0 * s {
            return false;
        }
        self.per = tab.rows.len();
        self.sheets = 1;
        self.sheet = 0;
        let hover = self.hover;
        let drag = self.drag;
        for (k, col) in cols.iter().enumerate() {
            // The column in its payload's colour.
            let tint = tab.rows.iter().zip(&cells).find(|(_, x)| x.1 .0 == col.0).map_or(MUTED, |(&i, _)| shop.rows[i].tint);
            c.text_fit(Weight::SemiBold, 13.5 * s, (area.x + label + k as f32 * (w + g) + w / 2.0, area.y + 14.0 * s), Align::Centre, &col.1, w, tint);
        }
        for (k, row) in rows.iter().enumerate() {
            c.text(Weight::SemiBold, 14.0 * s, (area.x, area.y + head + k as f32 * (h + g) + h / 2.0 + 5.0 * s), Align::Left, &row.1, MUTED);
        }
        for (&i, cell) in tab.rows.iter().zip(&cells) {
            let (rk, ck) = (rows.iter().position(|r| r.0 == cell.0 .0).unwrap_or(0), cols.iter().position(|x| x.0 == cell.1 .0).unwrap_or(0));
            let r = Rect::new(area.x + label + ck as f32 * (w + g), area.y + head + rk as f32 * (h + g), w, h);
            let lit = hover.is_some_and(|p| r.contains(p)) && drag.is_none();
            self.card_tile(&shop.rows[i], r, lit, ring(Hit::Buy(i)), None, false, c, s);
            self.hits.push((r, Hit::Buy(i)));
            if drag == Some(i) {
                *from = Some(r);
            }
        }
        true
    }

    /// **The compare tab** (the store review's mock-up 3, 12-16; the
    /// owner: "We want clear ways to compare across cards and guns"): your
    /// gun and up to three offers side by side, a column each, every row in
    /// the same units: the estimate standing and walking in, then the gun's
    /// numbers (with a card in it; a gun with your cards; a turret its own,
    /// its DPS near and far against your turret's), the budget, the price.
    /// Each gap to yours is a plain grey number after the value, never
    /// green or red, so the table compares without picking for you (his
    /// "balance between informative ... and players just automatically
    /// grabbing what the store says is better"). The mock-up drew it as a
    /// tray under the counter; at 1080 the hand of cards needs that height,
    /// so it is a tab of its own. A column's head picks its offer.
    #[allow(clippy::too_many_arguments)]
    fn compare_table(&mut self, shop: &Shop, cols: &[usize], area: Rect, ring: &impl Fn(Hit) -> bool, c: &mut Canvas, s: f32) {
        struct Col {
            name: String,
            kind: String,
            icon: Option<(Icon, Rgba)>,
            row: Option<usize>,
            dps: Option<Dps>,
            /// Against what (a turret's: your turret's near / far).
            vs: Option<(String, Dps)>,
            stats: Vec<(String, String)>,
            budget: String,
            price: String,
        }
        let bar = |label: &str, bars: &[(String, f32, String)]| bars.iter().find(|b| b.0 == label).map(|b| b.2.clone());
        let (base_dps, base_stats) = shop.base();
        let carried = shop.rows.iter().find(|r| r.area == ShopArea::Guns && r.on);
        let mut v = vec![Col {
            name: carried.map_or_else(|| "Your gun".to_string(), |r| r.name.clone()),
            kind: "yours".into(),
            icon: carried.map(|r| (r.icon, r.tint)),
            row: None,
            dps: base_dps,
            vs: None,
            stats: base_stats.iter().map(|b| (b.0.clone(), b.2.clone())).collect(),
            budget: format!("{} of {}", shop.budget.0, shop.budget.1),
            price: String::new(),
        }];
        for &i in cols {
            let r = &shop.rows[i];
            let price = if r.price.is_empty() { r.state.clone() } else { format!("{} points", r.price) };
            let mut col = Col { name: r.name.clone(), kind: String::new(), icon: Some((r.icon, r.tint)), row: Some(i), dps: r.dps, vs: None, stats: r.stats.iter().map(|b| (b.0.clone(), b.2.clone())).collect(), budget: String::new(), price };
            match r.area {
                // A turret's own numbers, by the gun's names where they
                // mean the same; its DPS against your turret's.
                ShopArea::Turrets => {
                    col.kind = "turret".into();
                    col.vs = shop.turret_base.clone();
                    col.stats = [("Fire rate", "Rate"), ("Range", "Range"), ("Aim", "Aim")].iter().filter_map(|(to, from)| bar(from, &r.bars).map(|x| (to.to_string(), x))).collect();
                    col.budget = bar("Budget", &r.bars).map_or_else(String::new, |b| format!("its own {b}"));
                }
                ShopArea::Guns => {
                    col.kind = "gun, with your cards".into();
                    col.budget = bar("Budget", &r.bars).map_or_else(String::new, |b| format!("{} of {b}", shop.budget.0));
                }
                _ => {
                    col.name = format!("+ {}", r.name);
                    col.kind = "card, in your gun".into();
                    col.budget = format!("{} of {}{}", shop.budget.0 + r.cost, shop.budget.1, if r.no_room { ": no room" } else { "" });
                }
            }
            v.push(col);
        }
        // The rows: the estimate, the gun's numbers in yours's order (then
        // any a column adds), the budget, the price.
        let mut labels: Vec<String> = Vec::new();
        for col in &v {
            for (l, _) in &col.stats {
                if !labels.contains(l) {
                    labels.push(l.clone());
                }
            }
        }
        let hover = self.hover;
        let label_w = (area.w * 0.2).clamp(150.0 * s, 240.0 * s);
        let col_w = ((area.w - label_w) / v.len() as f32).max(1.0);
        let head = 58.0 * s;
        let rh = (((area.h - head - 40.0 * s) / (labels.len() + 3) as f32).floor()).clamp(26.0 * s, 38.0 * s);
        // Yours shaded, as the mock-up's; each head a button that picks it.
        c.rrect(Rect::new(area.x + label_w, area.y, col_w, head + (labels.len() + 3) as f32 * rh), 8.0 * s, [255, 255, 255, 10]);
        for (k, col) in v.iter().enumerate() {
            let x = area.x + label_w + k as f32 * col_w;
            let r = Rect::new(x + 4.0 * s, area.y, col_w - 8.0 * s, head - 6.0 * s);
            if let Some(i) = col.row {
                if hover.is_some_and(|p| r.contains(p)) {
                    c.rrect(r, 7.0 * s, [255, 255, 255, 14]);
                }
                if ring(Hit::Buy(i)) {
                    c.outline(r, 7.0 * s, 1.5 * s, ACCENT);
                }
                self.hits.push((r, Hit::Buy(i)));
            }
            let ic = 20.0 * s;
            let mut tx = r.x + 8.0 * s;
            if let Some((icon, tint)) = col.icon {
                c.icon(icon, (tx, r.y + 9.0 * s), ic, tint);
                tx += ic + 8.0 * s;
            }
            c.text_fit(Weight::SemiBold, 15.0 * s, (tx, r.y + 24.0 * s), Align::Left, &col.name, r.right() - 6.0 * s - tx, TEXT);
            c.text_fit(Weight::Medium, 12.5 * s, (tx, r.y + 42.0 * s), Align::Left, &col.kind, r.right() - 6.0 * s - tx, MUTED);
        }
        // A number from a cell ("19", "1.0/s", "x1.8", "5 of 10"), and the
        // decimals it is written with.
        let num = |t: &str| -> Option<(f32, usize)> {
            let t = t.trim_start_matches(['x', '+']);
            let n: String = t.chars().take_while(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-').collect();
            n.parse::<f32>().ok().map(|x| (x, n.split_once('.').map_or(0, |d| d.1.len())))
        };
        let gap = |mine: &str, this: &str| -> String {
            match (num(mine), num(this)) {
                (Some((a, da)), Some((b, db))) if (b - a).abs() >= 0.5 * 10f32.powi(-(da.max(db) as i32)) => format!("{:+.*}", da.max(db), b - a),
                _ => String::new(),
            }
        };
        let mut y = area.y + head;
        let line = |c: &mut Canvas, y: f32| c.rrect(Rect::new(area.x, y, area.w, 1.0 * s), 0.0, [255, 255, 255, 16]);
        let cell = |c: &mut Canvas, k: usize, y: f32, value: &str, tail: &str| {
            let right = area.x + label_w + (k + 1) as f32 * col_w - 12.0 * s;
            let base = y + rh / 2.0 + 5.0 * s;
            let tw = if tail.is_empty() { 0.0 } else { c.text(Weight::Medium, 12.5 * s, (right, base), Align::Right, tail, FAINT) + 6.0 * s };
            c.text_fit(Weight::SemiBold, 14.5 * s, (right - tw, base), Align::Right, value, col_w - 20.0 * s - tw, if value == "\u{2013}" { FAINT } else { TEXT });
        };
        // The estimate: standing / walking in; a turret's near / far.
        line(c, y);
        c.text(Weight::SemiBold, 14.0 * s, (area.x + 8.0 * s, y + rh / 2.0 + 5.0 * s), Align::Left, "DPS standing / walking in", MUTED);
        for (k, col) in v.iter().enumerate() {
            let value = col.dps.map_or_else(|| "\u{2013}".to_string(), |d| if col.vs.is_some() || col.kind == "turret" { format!("{} near / far", dps_pair(d)) } else { dps_pair(d) });
            let tail = match (col.vs.as_ref(), col.dps, base_dps) {
                (Some((name, d)), _, _) => format!("{name} {}", dps_pair(*d)),
                (None, Some(d), Some(b)) if k > 0 && col.kind != "turret" => {
                    let one = |a: f32, b: f32| if (a - b).abs() < 0.05 { "0".to_string() } else { format!("{:+}", dps_text(a - b).parse::<f32>().unwrap_or(a - b)) };
                    match (d.close, b.close) {
                        (Some(x), Some(y)) => format!("{} / {}", one(d.stand, b.stand), one(x, y)),
                        _ => one(d.stand, b.stand),
                    }
                }
                _ => String::new(),
            };
            cell(c, k, y, &value, &tail);
        }
        y += rh;
        for l in &labels {
            line(c, y);
            c.text(Weight::SemiBold, 14.0 * s, (area.x + 8.0 * s, y + rh / 2.0 + 5.0 * s), Align::Left, l, MUTED);
            let mine = v[0].stats.iter().find(|x| x.0 == *l).map(|x| x.1.clone());
            for (k, col) in v.iter().enumerate() {
                let this = col.stats.iter().find(|x| x.0 == *l).map(|x| x.1.clone());
                let tail = match (&mine, &this) {
                    (Some(m), Some(t)) if k > 0 && col.kind != "turret" => gap(m, t),
                    _ => String::new(),
                };
                cell(c, k, y, this.as_deref().unwrap_or("\u{2013}"), &tail);
            }
            y += rh;
        }
        for (label, get) in [("Budget used", 0), ("Price", 1)] {
            line(c, y);
            c.text(Weight::SemiBold, 14.0 * s, (area.x + 8.0 * s, y + rh / 2.0 + 5.0 * s), Align::Left, label, MUTED);
            for (k, col) in v.iter().enumerate() {
                let t = if get == 0 { &col.budget } else { &col.price };
                let tail = if get == 0 && k > 0 && col.kind != "turret" { gap(&v[0].budget, t) } else { String::new() };
                cell(c, k, y, if t.is_empty() { "\u{2013}" } else { t }, &tail);
            }
            y += rh;
        }
        line(c, y);
        let say = "Each gap to yours is a plain number. Right-click a card, gun or turret (or press C on it) to put it here or take it out; three at most.";
        para(c, Weight::Medium, 13.0 * s, (area.x + 8.0 * s, y + 24.0 * s), area.w - 16.0 * s, 18.0 * s, say, MUTED, area.bottom());
    }

    /// The guns on a page of the Guns tab as a table: name, each number
    /// coloured against the carried gun's (green better, red worse), and
    /// its price or where it is. `others` is the other table's rows on
    /// the same page, whose columns it shares.
    #[allow(clippy::too_many_arguments)]
    fn gun_table(&mut self, shop: &Shop, places: &[Spot], others: &[Spot], which: ShopArea, area: Rect, head: f32, rh: f32, ring: &impl Fn(Hit) -> bool, c: &mut Canvas, s: f32) {
        let row_of = |p: &Spot| if let Spot::Row(i) = p { Some(*i) } else { None };
        let rows: Vec<usize> = places.iter().filter_map(row_of).collect();
        let others: Vec<usize> = others.iter().filter_map(row_of).collect();
        let yours = shop.rows.iter().find(|r| r.area == which && r.on);
        // The columns of both tables, guns' and turrets', so a column
        // shared stands at one x in both (Look's review of #900); a table
        // heads only the columns its rows fill. Only when both tables are
        // on the page: paged apart (200% and more on a small screen), each
        // takes its own, since the guns' page at 250% on 4K kept room for
        // the turrets' Arc, Strike and Over walls, empty, and cut its Rate
        // to "0...." (the review of 2026-11-28).
        let mine: Vec<&String> = rows.iter().flat_map(|&i| shop.rows[i].bars.iter().map(|b| &b.0)).collect();
        let mut labels: Vec<String> = Vec::new();
        // Every row of its own table, on any page, so its columns stand
        // still from page to page.
        let own: Vec<usize> = shop.rows.iter().enumerate().filter(|(_, r)| r.area == which).map(|(i, _)| i).collect();
        for &i in rows.iter().chain(own.iter()).chain(others.iter()) {
            for (l, _, _) in &shop.rows[i].bars {
                if !labels.contains(l) {
                    labels.push(l.clone());
                }
            }
        }
        // One column order whatever row comes first (a turret table mixes
        // families whose numbers differ, 2026-11-28).
        const ORDER: [&str; 11] = ["Range", "Rate", "Aim", "Arc", "Shots", "Strike", "Over walls", "Budget", "Slots", "Card slots", "Reach"];
        labels.sort_by_key(|l| ORDER.iter().position(|o| o == l).unwrap_or(ORDER.len()));
        // Each gun's estimated damage a second with your cards (`Shop::dps`,
        // `ShopRow::dps`; the owner, 2026-11-22) heads its numbers, and
        // each turret design's, one turret with its loadout's cards
        // (`dps::turret_estimate`; the review of 11-28: the turrets' table
        // had the column's slot, empty, so a turret could not be weighed
        // against a gun). The same column in both tables.
        let turret_dps = shop.rows.iter().any(|r| r.area == ShopArea::Turrets && r.dps.is_some());
        if shop.dps.is_some() || turret_dps {
            labels.insert(0, "DPS".into());
        }
        let dps = if which == ShopArea::Guns { shop.dps.is_some() } else { turret_dps };
        let name_w = (area.w * if labels.len() > 8 { 0.26 } else { 0.34 }).max(150.0 * s);
        let price_w = 78.0 * s;
        let col_w = ((area.w - name_w - price_w) / labels.len().max(1) as f32).max(1.0);
        let base = area.y + 15.0 * s;
        c.text(Weight::SemiBold, 13.0 * s, (area.x + 8.0 * s, base), Align::Left, if which == ShopArea::Turrets { "Turret" } else { "Gun" }, MUTED);
        for (k, l) in labels.iter().enumerate().filter(|(_, l)| (dps && l.as_str() == "DPS") || mine.contains(l)) {
            // A turret's DPS is near / far (12-12, `dps::turret_pair`).
            let l = if which == ShopArea::Turrets && l.as_str() == "DPS" { "Near / far" } else { l.as_str() };
            c.text_fit(Weight::SemiBold, 13.0 * s, (area.x + name_w + (k + 1) as f32 * col_w - 8.0 * s, base), Align::Right, l, col_w - 8.0 * s, MUTED);
        }
        c.text(Weight::SemiBold, 13.0 * s, (area.right() - 8.0 * s, base), Align::Right, "Price", MUTED);
        let hover = self.hover;
        for (k, p) in places.iter().enumerate() {
            let r = Rect::new(area.x, area.y + head + k as f32 * rh, area.w, rh - 3.0 * s);
            let Some(i) = row_of(p) else {
                self.sold_place(p, r, c, s);
                continue;
            };
            let row = &shop.rows[i];
            let lit = hover.is_some_and(|p| r.contains(p));
            let bg = if row.on { [255, 255, 255, 16] } else if lit { [255, 255, 255, 12] } else { [0, 0, 0, 0] };
            c.rrect(r, 7.0 * s, bg);
            if ring(Hit::Buy(i)) {
                c.outline(r, 7.0 * s, 1.5 * s, ACCENT);
            }
            let mid = r.y + r.h / 2.0 + 5.0 * s;
            let ic = 18.0 * s;
            c.icon(row.icon, (r.x + 8.0 * s, r.y + (r.h - ic) / 2.0), ic, row.tint);
            let name = if row.on { format!("{} (yours)", row.name) } else { row.name.clone() };
            let nw = c.text_fit(Weight::SemiBold, 14.5 * s, (r.x + 14.0 * s + ic, mid), Align::Left, &name, name_w - 22.0 * s - ic, TEXT);
            // A turret before the Drifter (12-16): its mark after the name.
            if let Some(m) = &row.counter {
                let px = 11.5 * s;
                if nw + 10.0 * s + c.atlas.measure(Weight::SemiBold, px, m) + 14.0 * s <= name_w - 22.0 * s - ic {
                    counter_pill(c, m, r.x + 14.0 * s + ic + nw + 10.0 * s, mid - 1.0 * s, px, false, s, 1.0);
                }
            }
            for (k, l) in labels.iter().enumerate() {
                if dps && k == 0 {
                    // A gun's estimate with your cards; a turret's of one
                    // turret. One ink (Scott's pick B, 12-16 21:42Z: it was
                    // green where it beat yours both ways, red where it
                    // lost both, which told players what to grab; the
                    // pane still says it in green and red).
                    let this = if which == ShopArea::Guns && row.on { shop.base().0 } else { row.dps };
                    let Some(v) = this else { continue };
                    c.text_fit(Weight::SemiBold, 14.0 * s, (area.x + name_w + col_w - 8.0 * s, mid), Align::Right, &dps_pair(v), col_w - 8.0 * s, ENERGY);
                    continue;
                }
                let Some((_, f, v)) = row.bars.iter().find(|b| b.0 == *l) else { continue };
                let mine = yours.and_then(|y| y.bars.iter().find(|b| b.0 == *l)).map(|b| b.1);
                let ink = match mine {
                    Some(m) if !row.on && *f > m + 0.005 => GOOD,
                    Some(m) if !row.on && *f < m - 0.005 => WORSE,
                    _ => TEXT,
                };
                // Its number over a thin bar of it, so the column reads at
                // a glance.
                let right = area.x + name_w + (k + 1) as f32 * col_w - 8.0 * s;
                c.text_fit(Weight::Medium, 14.0 * s, (right, mid - 2.0 * s), Align::Right, v, col_w - 8.0 * s, ink);
                // (No bar under a yes or no: it isn't a quantity.)
                if r.h >= 24.0 * s && l != "Over walls" {
                    let bw = (col_w - 16.0 * s).min(70.0 * s);
                    let t = Rect::new(right - bw, r.bottom() - 6.0 * s, bw, 3.0 * s);
                    c.rrect(t, 1.5 * s, [255, 255, 255, 20]);
                    c.rrect(Rect::new(t.x, t.y, (f.clamp(0.0, 1.0) * bw).max(3.0 * s), t.h), 1.5 * s, with_alpha(if ink == TEXT { ACCENT } else { ink }, 0.8));
                }
            }
            let (tag, ink) = if !row.price.is_empty() { (row.price.clone(), if row.ready { ACCENT } else { BAD }) } else { (row.state.clone(), if row.on { GOOD } else { MUTED }) };
            c.text_fit(Weight::SemiBold, 14.0 * s, (area.right() - 8.0 * s, mid), Align::Right, &tag, price_w - 8.0 * s, ink);
            self.hits.push((r, Hit::Buy(i)));
        }
        if rows.len() > 1 && yours.is_some() && head + places.len() as f32 * rh + 24.0 * s <= area.h - if self.sheets > 1 { PAGER * s } else { 0.0 } {
            c.text(Weight::Medium, 13.0 * s, (area.x + 8.0 * s, area.y + head + places.len() as f32 * rh + 18.0 * s), Align::Left, "Green: better than yours  ·  red: worse", FAINT);
        }
    }

    /// What the pane's button says for shop row `i`, and whether it does
    /// anything (a carried gun, an upgrade bought out: no).
    pub(super) fn button_of(row: &ShopRow) -> (String, bool) {
        let buy = |p: &str| format!("Buy  ·  {p} points");
        match row.area {
            ShopArea::Cards if row.on => ("Take it out of the gun".into(), true),
            ShopArea::Cards if row.group == BAG => ("Put it in the gun".into(), true),
            ShopArea::Cards if row.price.is_empty() => ("Take it".into(), true),
            _ if row.group == OWNED && row.on => ("In this loadout".into(), false),
            _ if row.group == OWNED => ("Put it in this loadout".into(), row.ready),
            ShopArea::Guns if row.on => ("Your gun".into(), false),
            ShopArea::Guns if row.price.is_empty() => ("Carry this gun".into(), true),
            _ if owned(row) => ("Owned".into(), false),
            ShopArea::Upgrades if row.price.is_empty() && row.level.1 == 0 => (row.name.clone(), row.ready),
            ShopArea::Upgrades if row.price.is_empty() => (row.state.clone(), false),
            _ => (buy(&row.price), true),
        }
    }

    /// The pane: the picked thing in full and its button, else the planet
    /// ahead (or the range's own words).
    fn pane(&mut self, shop: &Shop, peek: Option<Hit>, picked: Option<Hit>, r: Rect, c: &mut Canvas, s: f32) {
        self.glass(r, c, s);
        let p = 18.0 * s;
        let iw = r.w - 2.0 * p;
        let mut y = r.y + p;
        let row = match peek.or(picked) {
            Some(Hit::Buy(i) | Hit::Do(i)) => shop.rows.get(i).map(|x| (i, x)),
            _ => None,
        };
        let Some((i, row)) = row else {
            // Nothing picked: the planet ahead, then how to buy. The top
            // bar holds the heading, so the pane names its subject in small
            // capitals and goes straight to the briefing (Look D, 11-20; it
            // repeated the heading word for word).
            let limit = r.bottom() - p;
            y += 14.0 * s;
            let label = if shop.range { "THE RANGE" } else { shop.pane.as_deref().unwrap_or("THE PLANET AHEAD") };
            c.text(Weight::SemiBold, 12.5 * s, (r.x + p, y), Align::Left, label, ACCENT);
            y += 22.0 * s;
            // The planet's slime and its one line, as its landing card
            // will say them (Direction 11-24, the planet's introduction).
            if let Some((name, line)) = &shop.slime {
                let b = Rect::new(r.x + p, y - 6.0 * s, iw, 0.0);
                let lines = c.wrap(Weight::Medium, 14.5 * s, iw - 26.0 * s, line).len() as f32;
                // What beats it, under its line (Direction 11-24).
                let beat = shop.beat.as_ref().map(|b| format!("{} {b}.", crate::world::ui::BEAT_IT));
                let beat_n = beat.as_ref().map_or(0.0, |b| c.wrap(Weight::Medium, 14.5 * s, iw - 26.0 * s, b).len() as f32);
                let h = 40.0 * s + lines * 20.0 * s + if beat_n > 0.0 { 6.0 * s + beat_n * 20.0 * s } else { 0.0 };
                let b = Rect::new(b.x, b.y, b.w, h);
                c.rrect(b, 8.0 * s, [255, 196, 72, 18]);
                c.rrect(Rect::new(b.x, b.y + 6.0 * s, 3.0 * s, h - 12.0 * s), 1.5 * s, WARN);
                c.text_fit(Weight::SemiBold, 17.0 * s, (b.x + 14.0 * s, b.y + 24.0 * s), Align::Left, name, iw - 26.0 * s, WARN);
                para(c, Weight::Medium, 14.5 * s, (b.x + 14.0 * s, b.y + 46.0 * s), iw - 26.0 * s, 20.0 * s, line, TEXT, limit);
                if let Some(t) = &beat {
                    para(c, Weight::Medium, 14.5 * s, (b.x + 14.0 * s, b.y + 52.0 * s + lines * 20.0 * s), iw - 26.0 * s, 20.0 * s, t, ACCENT, limit);
                }
                y += h + 10.0 * s;
            }
            // Its twist (Enemy's #830), the same block in the twist's blue.
            if let Some((name, line)) = &shop.twist {
                let lines = c.wrap(Weight::Medium, 14.5 * s, iw - 26.0 * s, line).len() as f32;
                let h = 40.0 * s + lines * 20.0 * s;
                let b = Rect::new(r.x + p, y - 6.0 * s, iw, h);
                let t = crate::world::ui::TWIST;
                c.rrect(b, 8.0 * s, [t[0], t[1], t[2], 18]);
                c.rrect(Rect::new(b.x, b.y + 6.0 * s, 3.0 * s, h - 12.0 * s), 1.5 * s, t);
                c.text_fit(Weight::SemiBold, 17.0 * s, (b.x + 14.0 * s, b.y + 24.0 * s), Align::Left, name, iw - 26.0 * s, t);
                para(c, Weight::Medium, 14.5 * s, (b.x + 14.0 * s, b.y + 46.0 * s), iw - 26.0 * s, 20.0 * s, line, TEXT, limit);
                y += h + 10.0 * s;
            }
            // The gun's hidden test fight against that slime (12-01).
            if let Some(t) = &shop.test {
                y += test_block(c, t, r.x + p, y, iw, limit, s);
            }
            for l in &shop.lines {
                y += para(c, Weight::Medium, 14.5 * s, (r.x + p, y), iw, 21.0 * s, l, [201, 210, 219, 255], limit) + 6.0 * s;
            }
            // The planet as a small map, where the pane has the room for
            // it over the lines of how to buy (Look D, 11-21).
            // How to buy, whole: the map takes only the room left over it
            // (the store review, 12-16: the map left it two lines and a
            // half, cut at "...; drag").
            let how = if shop.range {
                "Pick a gun, a bullet or a card to see it here. Drag a card onto a slot of the gun; the squad fires them left to right. Right-click any to compare it."
            } else if shop.pick_one {
                "Pick a card to try it in the gun; drag it onto a slot to try it there. Take one of the three, free: the other two go. Right-click a card to compare it."
            } else {
                "Pick a card to try it in the gun, free, beside any others you try; drag it onto a slot to try it there. Then Buy it, or Buy all. Right-click a card, gun or turret to compare it."
            };
            let how_h = c.wrap(Weight::Medium, 13.5 * s, iw, how).len() as f32 * 19.0 * s + 8.0 * s;
            if let Some(gl) = shop.glance.as_ref().filter(|g| g.w > 0 && g.h > 0) {
                // (Less the map's own gap, key line and gap under it,
                // 46 units, which a third line of how-to went under.)
                let room = limit - y - how_h - 46.0 * s;
                let mw = iw.min(room * gl.w as f32 / gl.h as f32);
                let mh = mw * gl.h as f32 / gl.w as f32;
                if mw >= 120.0 * s {
                    y += glance(c, gl, Rect::new(r.x + p + (iw - mw) / 2.0, y + 6.0 * s, mw, mh), s) + 6.0 * s;
                }
            }
            para(c, Weight::Medium, 13.5 * s, (r.x + p, y + 8.0 * s), iw, 19.0 * s, how, MUTED, limit);
            return;
        };
        let (label, live) = Self::button_of(row);
        let btn = Rect::new(r.x + p, r.bottom() - p - 44.0 * s, iw, 44.0 * s);
        // Cards on trial (12-05, several at once): a shelf card's own Buy
        // shares its row with Put back, and with two or more on, Buy all
        // sits over it.
        // Its copy in the gun or the bag has Put back too (12-11: taking a
        // tried card out of the gun was hard; only the shelf's copy had it).
        let shelf_trial = row.trying && row.area == ShopArea::Cards && !row.on && row.group != BAG;
        let gun_trial = row.trying && row.area == ShopArea::Cards && row.on;
        let bag_trial = row.trying && row.area == ShopArea::Cards && !row.on && row.group == BAG;
        let all = shop.trial.as_ref().filter(|t| t.count >= 2 && row.trying && !shop.pick_one);
        let all_btn = all.map(|_| Rect::new(btn.x, btn.y - 52.0 * s, iw, 44.0 * s));
        let limit = all_btn.unwrap_or(btn).y - 12.0 * s;
        // The planet ahead's slime and what beats it, pinned over whatever
        // is picked (the store review, 12-16: the briefing went away once
        // a card was picked, just when the buy was weighed). Its name in
        // amber, as its block in the briefing, the line after it.
        if let Some((name, line)) = &shop.pin {
            let px = 13.5 * s;
            let inner = iw - 24.0 * s;
            let nw = c.atlas.measure(Weight::SemiBold, px, name) + 7.0 * s;
            let one = nw + c.atlas.measure(Weight::Medium, px, line) <= inner;
            let lines = if one { Vec::new() } else { c.wrap(Weight::Medium, px, inner, line) };
            let n = lines.len().min(2) as f32;
            let h = 32.0 * s + n * 18.0 * s;
            let b = Rect::new(r.x + p, y - 6.0 * s, iw, h);
            c.rrect(b, 8.0 * s, [255, 196, 72, 18]);
            c.rrect(Rect::new(b.x, b.y + 6.0 * s, 3.0 * s, h - 12.0 * s), 1.5 * s, WARN);
            let base = b.y + 21.0 * s;
            c.text(Weight::SemiBold, px, (b.x + 12.0 * s, base), Align::Left, name, WARN);
            if one {
                c.text(Weight::Medium, px, (b.x + 12.0 * s + nw, base), Align::Left, line, TEXT);
            }
            for (k, l) in lines.iter().take(2).enumerate() {
                c.text_fit(Weight::Medium, px, (b.x + 12.0 * s, base + (k + 1) as f32 * 18.0 * s), Align::Left, l, inner, TEXT);
            }
            y += h + 6.0 * s;
        }
        // Its icon and name.
        let ic = 28.0 * s;
        c.icon(row.icon, (r.x + p, y), ic, if owned(row) { GOOD } else { row.tint });
        c.text_fit(Weight::SemiBold, 20.0 * s, (r.x + p + ic + 10.0 * s, y + 21.0 * s), Align::Left, &row.name, iw - ic - 10.0 * s, TEXT);
        y += ic + 22.0 * s;
        // What it is and where: its slot, its levels, its price.
        let mut kind: Vec<String> = Vec::new();
        match row.area {
            ShopArea::Cards => {
                kind.push(match self.slot_of(i).0 {
                    Some(k) => format!("In the gun, slot {}", k + 1),
                    None if row.group == BAG => "In the bag".into(),
                    None => "On offer".into(),
                });
                kind.push(if row.cost == 0 { "takes no budget".into() } else { format!("budget {}", row.cost) });
            }
            ShopArea::Guns => kind.push(if row.on { "Your gun".into() } else { format!("Gun, {}", row.state) }),
            ShopArea::Turrets => kind.push(if row.on { "This loadout's turret".into() } else { format!("Turret, {}", row.state) }),
            ShopArea::Upgrades => {
                if row.level.1 > 1 {
                    kind.push(format!("Level {} of {}", row.level.0, row.level.1));
                } else if !row.state.is_empty() {
                    kind.push(row.state.clone());
                }
            }
        }
        if !row.price.is_empty() {
            kind.push(format!("{} points", row.price));
        }
        y += para(c, Weight::Medium, 14.0 * s, (r.x + p, y), iw, 20.0 * s, &kind.join("  ·  "), MUTED, limit) + 6.0 * s;
        y += para(c, Weight::Medium, 15.0 * s, (r.x + p, y), iw, 21.0 * s, words(row), [214, 222, 230, 255], limit) + 8.0 * s;
        // Its stats as bars first (the owner, 2026-11-22 08:53Z: "make
        // visual for speed range, etc"; the first cut led with DPS and he
        // read the whole shop as DPS). A rolled bullet's own numbers, a
        // standard bullet's at the middle of each.
        let head = |c: &mut Canvas, y: f32, t: &str| {
            c.text(Weight::SemiBold, 12.5 * s, (r.x + p, y + 10.0 * s), Align::Left, t, ACCENT);
            y + 20.0 * s
        };
        if row.area == ShopArea::Cards && !row.bars.is_empty() && y + 40.0 * s <= limit {
            y = head(c, y, "THIS BULLET");
            y += stat_bars(c, &row.bars, None, r.x + p, y, iw, 21.0 * s, 13.5 * s, row.tint, 1.0, limit, s) + 8.0 * s;
        }
        // The gun with it (or without it, or this gun against yours):
        // damage a shot, fire rate, range, speed and aim, with a tick
        // where the gun stands now, green where it is better, red worse.
        // A card of the gun's or the bag's is measured against the gun the
        // slots show; the rest against the gun as it is really, not with a
        // card being tried on (`Shop::base`).
        let own = row.area == ShopArea::Cards && (row.on || row.group == BAG);
        let (now_dps, now_stats) = if own { (shop.dps, shop.stats.as_slice()) } else { shop.base() };
        // A turret is weighed against a turret (12-12): the one in the
        // loadout shown, else the run's first (its Sentry), not the
        // squad's gun.
        let turret_mine = (row.area == ShopArea::Turrets && !row.on).then(|| {
            let shown = shop.rows.iter().find(|x| x.area == ShopArea::Turrets && x.on).and_then(|x| x.dps.map(|d| (x.name.clone(), d)));
            shown.or_else(|| shop.turret_base.clone())
        });
        let turret_mine = turret_mine.flatten();
        let now_dps = if row.area == ShopArea::Turrets { turret_mine.as_ref().map(|t| t.1) } else { now_dps };
        if !row.stats.is_empty() && !now_stats.is_empty() && y + 40.0 * s <= limit {
            let t = match row.area {
                ShopArea::Cards if row.on => "YOUR GUN WITHOUT IT",
                ShopArea::Cards if row.no_room => "YOUR GUN WITH IT, IF IT FIT",
                ShopArea::Guns if row.on => "YOUR GUN",
                ShopArea::Guns => "THIS GUN, WITH YOUR CARDS",
                _ => "YOUR GUN WITH IT",
            };
            y = head(c, y, t);
            let mine = (!(row.area == ShopArea::Guns && row.on)).then_some(now_stats);
            y += stat_bars(c, &row.stats, mine, r.x + p, y, iw, 21.0 * s, 13.5 * s, [150, 162, 176, 255], 1.0, limit, s);
            if mine.is_some() && y + 18.0 * s <= limit {
                let note = if row.no_room { "Tick: now  ·  no room now, it would wait in the bag" } else { "Tick: your gun now  ·  green better, red worse" };
                c.text_fit(Weight::Medium, 12.5 * s, (r.x + p, y + 10.0 * s), Align::Left, note, iw, FAINT);
                y += 20.0 * s;
            }
            y += 6.0 * s;
        }
        // An upgrade's effect now and at its next level (Fireproof's fire
        // harm, 2026-11-22), in the warm colour a worse number reads in.
        if row.area == ShopArea::Upgrades && !row.bars.is_empty() {
            y += stat_bars(c, &row.bars, None, r.x + p, y, iw, 22.0 * s, 13.5 * s, WORSE, 1.0, limit, s) + 8.0 * s;
        }
        // A turret's numbers, against the one in the loadout shown.
        if row.area == ShopArea::Turrets && !row.bars.is_empty() {
            let yours = shop.rows.iter().find(|x| x.area == ShopArea::Turrets && x.on).filter(|_| !row.on);
            y += stat_bars(c, &row.bars, yours.map(|x| x.bars.as_slice()), r.x + p, y, iw, 21.0 * s, 13.5 * s, ACCENT, 1.0, limit, s) + 6.0 * s;
        }
        // A gun's budget and slots, against the carried gun's.
        if row.area == ShopArea::Guns && !row.bars.is_empty() {
            let yours = shop.rows.iter().find(|x| x.area == ShopArea::Guns && x.on).filter(|_| !row.on);
            let keep: Vec<_> = row.bars.iter().filter(|b| matches!(b.0.as_str(), "Budget" | "Slots" | "Shots")).cloned().collect();
            y += stat_bars(c, &keep, yours.map(|x| x.bars.as_slice()), r.x + p, y, iw, 21.0 * s, 13.5 * s, ACCENT, 1.0, limit, s) + 6.0 * s;
        }
        // Then, second and small, the estimated damage a second: now, with
        // it, and the change.
        if let (Some(now), Some(then)) = (now_dps, row.dps) {
            if y + 22.0 * s <= limit {
                let cw = dps_chip(c, Some(now), Some(then), row.no_room, false, r.x + p + iw, y + 12.0 * s, 12.5 * s, s, 1.0);
                let with = match row.area {
                    ShopArea::Cards if row.on => "without it",
                    ShopArea::Guns if !row.on => "this gun",
                    _ => "with it",
                };
                let t = match (&turret_mine, row.area) {
                    (Some((name, _)), ShopArea::Turrets) => format!("DPS near / far  {} your {name}  \u{b7}  {} this", dps_pair(now), dps_pair(then)),
                    _ => format!("Est. DPS  {} now  \u{b7}  {} {with}", dps_pair(now), dps_pair(then)),
                };
                c.text_fit(Weight::Medium, 13.0 * s, (r.x + p, y + 12.0 * s), Align::Left, &t, iw - cw - 10.0 * s, MUTED);
                y += 22.0 * s;
            }
        }
        // Two or more on trial (the store review, 12-16): each tile and
        // the line above say what this card does alone; this line is the
        // gun with all of them, as the bench shows it and Buy all buys.
        let set = shop.trial.as_ref().filter(|t| t.count >= 2 && row.trying && row.area == ShopArea::Cards).map(|t| t.count);
        if let (Some(n), Some(now), Some(all)) = (set, shop.base().0, shop.dps) {
            if y + 22.0 * s <= limit {
                let cw = dps_chip(c, Some(now), Some(all), false, false, r.x + p + iw, y + 12.0 * s, 12.5 * s, s, 1.0);
                let t = format!("All {n} on trial  {} now  \u{b7}  {} with all", dps_pair(now), dps_pair(all));
                c.text_fit(Weight::Medium, 13.0 * s, (r.x + p, y + 12.0 * s), Align::Left, &t, iw - cw - 10.0 * s, MUTED);
                y += 22.0 * s;
            }
        }
        // A card tried on (12-01): the test fight now and with it, a line
        // a box, green where both ends of its kills a second are better.
        // (The fight is of the gun the slots show: with every card on
        // trial, so with two or more it says "with all".)
        // As two bars a box (the store review, 12-16: it was a sentence),
        // now in grey and with it in the test's colour, the longer the
        // better: kills a second (`TestRow::rate`, a box cleared counting
        // its time), what colours it. (Kills alone drew a box cleared in
        // 7 s level with one not cleared at all.)
        if let (Some(then), Some(now), true) = (&shop.test, &shop.test_was, row.area == ShopArea::Cards) {
            let with = set.map_or("with it".to_string(), |n| format!("with all {n}"));
            for (a, b) in now.rows.iter().zip(&then.rows) {
                if now.failed || then.failed || y + 58.0 * s > limit {
                    break;
                }
                c.text(Weight::SemiBold, 12.5 * s, (r.x + p, y + 12.0 * s), Align::Left, &format!("TEST, {}", b.name.to_uppercase()), MUTED);
                y += 18.0 * s;
                let score = |t: &TestRow| (t.rate.0 + t.rate.1) / 2.0;
                let most = score(a).max(score(b)).max(1e-6);
                let lw = c.atlas.measure(Weight::Medium, 12.5 * s, &with).max(c.atlas.measure(Weight::Medium, 12.5 * s, "now")) + 10.0 * s;
                for (t, who, ink) in [(a, "now", [150, 162, 176, 255]), (b, with.as_str(), test_ink(a, b))] {
                    let words = result_text(t, true);
                    let ww = c.atlas.measure(Weight::Medium, 12.5 * s, &words) + 10.0 * s;
                    c.text(Weight::Medium, 12.5 * s, (r.x + p, y + 11.0 * s), Align::Left, who, MUTED);
                    let track = Rect::new(r.x + p + lw, y + 4.0 * s, (iw - lw - ww).max(20.0 * s), 7.0 * s);
                    c.bar(track, if t.tries == 0 { 0.0 } else { score(t) / most }, ink, [255, 255, 255, 22]);
                    c.text(Weight::Medium, 12.5 * s, (r.x + p + iw, y + 11.0 * s), Align::Right, &words, if t.tries == 0 { FAINT } else { TEXT });
                    y += 17.0 * s;
                }
                y += 4.0 * s;
            }
        }
        // The card at work (living card art, 2026-12-01; here since the
        // store review, 12-16, when the cards' faces went back to their
        // icons): the planet ahead's slime with a squad firing this card,
        // played by the window for the card picked (`hot_card`), in the
        // room left over the buttons, twice as wide as tall. Until its
        // first picture the frame holds the card's icon, so nothing moves.
        if peek.is_none() && row.area == ShopArea::Cards {
            let w = iw.min(2.0 * (limit - y - 26.0 * s));
            if w >= 160.0 * s {
                self.hot_card = Some(i);
                y = head(c, y, "AT WORK ON THE PLANET AHEAD");
                let at = Rect::new(r.x + p + (iw - w) / 2.0, y + 2.0 * s, w, w / 2.0);
                if self.live_card == Some(i) {
                    c.live(at, 8.0 * s, 0, 255);
                } else {
                    c.rrect(at, 8.0 * s, [255, 255, 255, 8]);
                    let ic = 36.0 * s;
                    c.icon(row.icon, (at.x + (at.w - ic) / 2.0, at.y + (at.h - ic) / 2.0), ic, with_alpha(row.tint, 0.35));
                }
                c.outline(at, 8.0 * s, 1.0 * s, with_alpha(row.tint, 0.6));
            }
        }
        // A look under the pointer: the button belongs to the picked
        // thing, so it says how to get this one's.
        if peek.is_some() {
            c.panel(btn, 10.0 * s, [22, 26, 32, 200], [16, 19, 24, 200], 1.0, [255, 255, 255, 14]);
            let say = if live { "Click it to pick it, then buy or place" } else { "" };
            let say = if row.area == ShopArea::Cards && !row.price.is_empty() { "Click to try it on  ·  drag it into the gun to try it there" } else { say };
            c.text_fit(Weight::Medium, 14.0 * s, (btn.x + btn.w / 2.0, btn.y + btn.h / 2.0 + 5.0 * s), Align::Centre, if say.is_empty() { &label } else { say }, btn.w - 24.0 * s, MUTED);
            return;
        }
        if let (Some(t), Some(b)) = (all, all_btn) {
            let label = if t.price.is_empty() { format!("Take all {}", t.count) } else { format!("Buy all {}  ·  {} points", t.count, t.price) };
            self.item(b, &label, "", Hit::BuyAll, t.ready, false, c, s);
            if !t.ready {
                c.outline(b, 10.0 * s, 1.5 * s, with_alpha(BAD, 0.8));
            }
        }
        if gun_trial {
            // A tried card in the gun: its one button takes it out and
            // back to the shelf (the menu's trial reads it so).
            self.item(btn, "Put back  ·  take it out of the gun", "", Hit::PutBack(i), false, false, c, s);
            return;
        }
        let btn = if shelf_trial || bag_trial {
            let gap = 8.0 * s;
            let back = Rect::new(btn.x + btn.w * 0.62 + gap / 2.0, btn.y, btn.w * 0.38 - gap / 2.0, btn.h);
            self.item(back, "Put back", "", Hit::PutBack(i), false, false, c, s);
            Rect::new(btn.x, btn.y, btn.w * 0.62 - gap / 2.0, btn.h)
        } else {
            btn
        };
        // The button: the game says if it can't be done (the notice).
        if live {
            let primary = row.ready || row.price.is_empty();
            self.item(btn, &label, "", Hit::Do(i), primary, false, c, s);
            if !row.ready && !row.price.is_empty() {
                c.outline(btn, 10.0 * s, 1.5 * s, with_alpha(BAD, 0.8));
            }
        } else {
            c.panel(btn, 10.0 * s, [22, 26, 32, 235], [16, 19, 24, 235], 1.0, [255, 255, 255, 18]);
            c.text(Weight::SemiBold, 17.0 * s, (btn.x + 18.0 * s, btn.y + btn.h / 2.0 + 6.0 * s), Align::Left, &label, MUTED);
        }
    }

    /// An offer bought this visit, in the place it stood (`Spot::Sold`,
    /// 12-16): an empty outline with its icon and name faded and "Bought"
    /// under them, so the shelf keeps its shape and says where it went. Not
    /// a button: a click on it does nothing. A tall card (the hand) stacks
    /// them; a row or a small tile lays them side by side.
    fn sold_place(&self, p: &Spot, r: Rect, c: &mut Canvas, s: f32) {
        let Spot::Sold(m) = p else { return };
        c.rrect(r, 8.0 * s, [255, 255, 255, 4]);
        c.outline(r, 8.0 * s, 1.0, [255, 255, 255, 22]);
        let ink = with_alpha(TEXT, 0.34);
        let tag = with_alpha(GOOD, 0.62);
        if r.h >= 120.0 * s {
            let ic = (r.w * 0.26).clamp(28.0 * s, 56.0 * s);
            let top = r.y + 0.36 * r.h - ic / 2.0;
            c.icon(m.icon, (r.x + (r.w - ic) / 2.0, top), ic, with_alpha(m.tint, 0.3));
            let y = top + ic + 26.0 * s;
            c.text_fit(Weight::SemiBold, 15.0 * s, (r.x + r.w / 2.0, y), Align::Centre, &m.name, r.w - 20.0 * s, ink);
            c.text(Weight::SemiBold, 13.5 * s, (r.x + r.w / 2.0, y + 22.0 * s), Align::Centre, "Bought", tag);
            return;
        }
        let ic = (r.h * 0.5).clamp(14.0 * s, 26.0 * s);
        let x = r.x + 10.0 * s;
        c.icon(m.icon, (x, r.y + (r.h - ic) / 2.0), ic, with_alpha(m.tint, 0.3));
        let mid = r.y + r.h / 2.0 + 5.0 * s;
        let bw = c.text(Weight::SemiBold, 12.5 * s, (r.right() - 10.0 * s, mid), Align::Right, "Bought", tag);
        let room = r.right() - 10.0 * s - bw - 10.0 * s - (x + ic + 8.0 * s);
        if room > 24.0 * s {
            c.text_fit(Weight::SemiBold, 13.5 * s, (x + ic + 8.0 * s, mid), Align::Left, &m.name, room, ink);
        }
    }

    /// A tile's face: bright when a pick does something, dark when not.
    #[allow(clippy::too_many_arguments)]
    fn face(&self, r: Rect, ready: bool, on: bool, hot: bool, focused: bool, c: &mut Canvas, s: f32) {
        let (t, b) = match (ready || on, hot) {
            (true, false) => (BUTTON_TOP, BUTTON_BOTTOM),
            (true, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM),
            (false, false) => ([18, 22, 28, 235], [13, 16, 21, 235]),
            (false, true) => ([28, 33, 40, 240], [20, 24, 30, 240]),
        };
        let edge = if on { [96, 190, 255, 200] } else if ready { [255, 255, 255, 34] } else { [255, 255, 255, 12] };
        c.panel(r, 8.0 * s, t, b, if on { 1.5 * s } else { 1.0 }, edge);
        if focused {
            c.outline(r.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
        }
    }

    /// An upgrade tile, drawn as the command card draws a command: the
    /// icon, the name under it (two lines when long), levels as pips, the
    /// price.
    #[allow(clippy::too_many_arguments)]
    fn tile(&self, row: &ShopRow, r: Rect, hot: bool, focused: bool, c: &mut Canvas, s: f32) {
        let done = owned(row);
        self.face(r, row.ready || done, false, hot, focused, c, s);
        let dim: f32 = if row.ready || done { 1.0 } else { 0.42 };
        let ink = with_alpha(TEXT, dim.max(0.6));
        let room = r.w - 10.0 * s;
        let lines = if c.atlas.measure(Weight::SemiBold, 12.5 * s, &row.name) > room { c.wrap(Weight::SemiBold, 12.5 * s, room, &row.name) } else { vec![row.name.clone()] };
        let ic = if lines.len() > 1 { 20.0 * s } else { 26.0 * s };
        c.icon(row.icon, (r.x + (r.w - ic) / 2.0, r.y + 7.0 * s), ic, with_alpha(if done { GOOD } else { row.tint }, dim));
        if lines.len() > 1 {
            c.text_fit(Weight::SemiBold, 12.5 * s, (r.x + r.w / 2.0, r.y + 41.0 * s), Align::Centre, &lines[0], room, ink);
            c.text_fit(Weight::SemiBold, 12.5 * s, (r.x + r.w / 2.0, r.y + 55.0 * s), Align::Centre, &lines[1..].join(" "), room, ink);
        } else {
            let px = fit_px(c, &row.name, 13.5 * s, 12.5 * s, room);
            c.text_fit(Weight::SemiBold, px, (r.x + r.w / 2.0, r.y + 50.0 * s), Align::Centre, &row.name, room, ink);
        }
        if row.level.1 > 1 {
            let d = 5.0 * s;
            for k in 0..row.level.1 {
                let at = Rect::new(r.x + 7.0 * s + k as f32 * (d + 2.5 * s), r.bottom() - 11.0 * s, d, d);
                c.rrect(at, d / 2.0, if k < row.level.0 { ACCENT } else { [255, 255, 255, 40] });
            }
        }
        if done {
            c.icon(Icon::Check, (r.right() - 18.0 * s, r.y + 5.0 * s), 13.0 * s, GOOD);
        } else if !row.price.is_empty() {
            c.text(Weight::SemiBold, 12.5 * s, (r.right() - 6.0 * s, r.bottom() - 5.0 * s), Align::Right, &row.price, with_alpha(if row.ready { ENERGY } else { BAD }, 0.95));
        }
    }

    /// An offer on the counter's shelf (Look D, 2026-11-20): the counter
    /// held five half-size tiles in its top corner and two thirds of the
    /// screen stood empty, and what a card does showed only once picked.
    /// Now each offer is a row: its kind's band down the left, its icon
    /// large, its name, its one sentence (`about`, cut to two lines), and
    /// at the right its price over its budget pips or levels. Bends the
    /// 11-15 "half-size tiles" of shop B while every offer fits on one
    /// page: the row adds what the tile left out; more offers than fit
    /// go back to tiles that page.
    #[allow(clippy::too_many_arguments)]
    /// An offer as a tall card in the hand (`hand`): its kind's colour as a
    /// band along the top, its icon large, its name and its price, then
    /// everything it does, and its pips at the foot. The same face, colours
    /// and words as its shelf row; only the shape is a card's.
    /// The height the fullest of the hand's cards (`rows`) needs at width
    /// `w` to show its face whole at the plain size: what `hand_card` lays
    /// out from the top (icon, name, bars), its sentence wrapped, and the
    /// pips at the foot.
    fn hand_need(&self, shop: &Shop, rows: &[usize], w: f32, c: &Canvas, s: f32) -> f32 {
        let room = w - 28.0 * s;
        rows.iter()
            .filter_map(|&i| shop.rows.get(i))
            .map(|row| {
                let (own, changed) = card_bars(row, &shop.stats);
                let n = if own { row.bars.len() } else { changed.len() };
                let bars = if n > 0 { n as f32 * 16.0 * s + 4.0 * s } else { 0.0 };
                let about = words(row);
                let lines = if about.is_empty() { 0 } else { c.wrap(Weight::Medium, 13.5 * s, room, about).len() };
                let pips = row.area == ShopArea::Cards && row.cost > 0 || row.level.1 > 1;
                // Icon box and name (38 + 56 + 30), the gap to the bars
                // (26), the lines, the foot.
                let mark = tag_lines(c, row, room, s) as f32 * COUNTER_LINE * s;
                (38.0 + 56.0 + 30.0 + 26.0) * s + mark + bars + lines as f32 * 18.0 * s + if pips { 26.0 * s } else { 10.0 * s } + 4.0 * s
            })
            .fold(0.0, f32::max)
    }

    #[allow(clippy::too_many_arguments)]
    fn hand_card(&self, row: &ShopRow, now: Option<Dps>, mine: &[(String, f32, String)], r: Rect, fit: f32, hot: bool, focused: bool, c: &mut Canvas, s: f32) {
        // A card taller than `HAND_TALL` (`hand`, 11-24) draws its face up
        // to a seventh larger, and centres it in the height; never so much
        // larger that the hand's fullest card (`fit`, its height at the
        // plain size) no longer shows all it says.
        let grow = (r.h / (r.w * HAND_TALL)).clamp(1.0, 1.15).min((r.h / fit.max(1.0)).max(1.0));
        let s = s * grow;
        let done = owned(row);
        self.face(r, row.ready || row.on || done, row.on, hot, focused, c, s);
        let dim: f32 = if row.ready || row.on || done { 1.0 } else { 0.5 };
        let tint = with_alpha(if done { GOOD } else { row.tint }, dim);
        c.rrect(Rect::new(r.x + 10.0 * s, r.y + 6.0 * s, r.w - 20.0 * s, 3.0 * s), 1.5 * s, with_alpha(tint, 0.9 * dim));
        let pad = 14.0 * s;
        let room = r.w - 2.0 * pad;
        // The price (or a tick) top right, the badge top left.
        if done {
            c.icon(Icon::Check, (r.right() - pad - 16.0 * s, r.y + 16.0 * s), 16.0 * s, GOOD);
        } else if !row.price.is_empty() {
            c.text(Weight::SemiBold, 17.0 * s, (r.right() - pad, r.y + 30.0 * s), Align::Right, &row.price, with_alpha(if row.ready { ENERGY } else { BAD }, 0.95));
        }
        // A card held for the next shops (`Pick::Hold`, gun step F) says
        // so under its price (Look, Direction 12:18Z: Hold read only on
        // the bottom bar's button).
        if row.state == "held" {
            c.text(Weight::SemiBold, 11.5 * s, (r.right() - pad, r.y + 46.0 * s), Align::Right, "HELD", with_alpha(ACCENT, 0.95));
        }
        // On trial (12-05, several at once): edged and tagged at its foot,
        // as its copy in the gun or the bag is, so the shelf shows which
        // cards Buy all would take.
        if row.trying {
            c.outline(r, 10.0 * s, 1.5 * s, with_alpha(ACCENT, 0.9));
            c.text(Weight::SemiBold, 11.5 * s, (r.right() - pad, r.bottom() - 10.0 * s), Align::Right, "TRYING", with_alpha(ACCENT, 0.95));
        } else if row.counter.is_some() {
            // What beats the planet ahead's slime (12-16): edged in amber.
            c.outline(r, 10.0 * s, 1.5 * s, with_alpha(WARN, 0.7 * dim.max(0.6)));
        }
        // The badge top left, and after it, small and second to the
        // bars, what it does to the gun's estimated damage a second.
        let mut bx = r.x + pad;
        if let Some(b) = row.badge {
            c.icon(b, (bx, r.y + 16.0 * s), 15.0 * s, with_alpha(TEXT, 0.8 * dim.max(0.6)));
            bx += 21.0 * s;
        }
        if let Some((parts, _, _)) = dps_parts(now, row.dps, row.no_room, true) {
            let room = r.right() - pad - c.atlas.measure(Weight::SemiBold, 17.0 * s, &row.price) - 8.0 * s - bx;
            draw_parts(c, 12.5 * s, (bx, r.y + 28.0 * s), &parts, room, dim.max(0.6));
        }
        // Its stats as bars (the owner, 2026-11-22 08:53Z: "make visual
        // for speed range, etc"): a rolled bullet's own numbers; else only
        // the gun's numbers it changes, each as before and after ("Damage
        // 72 → 144", the tick where the gun is now). Every row of the gun
        // on every card read the same on most of them (polish review
        // finding 8, 11-24: Delay and Tinder showed five identical rows).
        // (A device body's rolls too, on the Tools tab, 11-24.)
        let (own, changed) = card_bars(row, mine);
        let bars: &[(String, f32, String)] = if own { &row.bars } else { &changed };
        let lead_b = 16.0 * s;
        // The icon smaller than the first cut's 56, so the bars fit under
        // the name.
        let ic = if bars.is_empty() { 56.0 * s } else { 40.0 * s };
        let pips = if row.area == ShopArea::Cards { row.cost.min(6) } else if row.level.1 > 1 { row.level.1.min(8) as u32 } else { 0 };
        let foot = if pips > 0 { 26.0 * s } else { 10.0 * s };
        let about = words(row);
        let (lead, apx) = (18.0 * s, 13.5 * s);
        let lines = if about.is_empty() { Vec::new() } else { c.wrap(Weight::Medium, apx, room, about) };
        // The face from the icon down, lowered by a share of what the card
        // grew past `HAND_TALL`: the same for every card in the hand, so
        // their icons and names stand in one line (centring each face on
        // its own height set them at different heights).
        // On a grown card a bars card's smaller icon sits at the foot of
        // the large one's box, so every name in the hand is on one line.
        let grown = (r.h - r.w * HAND_TALL).max(0.0);
        let ic_box = if grown >= 16.0 * s { 56.0 * s } else { ic };
        let name_dy = ic_box + 30.0 * s;
        // (Never lowered past the room the fullest card leaves: `fit` at
        // this face's size.)
        let top = r.y + 38.0 * s + (0.3 * (grown - 16.0 * s).max(0.0)).min((r.h - fit * grow).max(0.0));
        // Always its icon (12-16, the store review: the living card art's
        // dish took the icon's place once hovered, and a still of it stayed
        // after, so a hand mixed icons and pictures and a card changed
        // look under the cursor; Scott leaned to removing it, 22:19Z). The
        // dish plays in the pane of the card picked (`pane`), larger.
        c.icon(row.icon, (r.x + (r.w - ic) / 2.0, top + ic_box - ic), ic, tint);
        let ink = with_alpha(TEXT, dim.max(0.6));
        let px = fit_px(c, &row.name, 17.0 * s, 13.5 * s, room);
        let name_y = top + name_dy;
        c.text_fit(Weight::SemiBold, px, (r.x + r.w / 2.0, name_y), Align::Centre, &row.name, room, ink);
        let mut ty = name_y + 26.0 * s;
        // Its role (pick B, 12-16) and its mark against the planet ahead's
        // slime, under the name, side by side where they fit, else a line
        // each; the face moves down for them (`tag_lines`).
        let (mid, base, dim6) = (r.x + r.w / 2.0, name_y + 23.0 * s, dim.max(0.6));
        let n = tag_lines(c, row, room, s);
        let rw = if row.role.is_empty() { 0.0 } else { role_w(c, &row.role, ROLE_PX * s, s) };
        match (&row.counter, rw > 0.0) {
            (Some(m), true) if n == 1 => {
                let x0 = mid - (rw + TAG_GAP * s + counter_w(c, m, COUNTER_PX * s, s)) / 2.0;
                role_pill(c, &row.role, x0, base, ROLE_PX * s, false, s, dim6);
                counter_pill(c, m, x0 + rw + TAG_GAP * s, base, COUNTER_PX * s, false, s, dim6);
            }
            (m, role) => {
                if role {
                    role_pill(c, &row.role, mid, base, ROLE_PX * s, true, s, dim6);
                }
                if let Some(m) = m {
                    counter_pill(c, m, mid, base + if role { COUNTER_LINE * s } else { 0.0 }, COUNTER_PX * s, true, s, dim6);
                }
            }
        }
        ty += n as f32 * COUNTER_LINE * s;
        let floor = r.bottom() - foot - 4.0 * s;
        if own {
            ty += stat_bars(c, bars, None, r.x + pad, ty - 12.0 * s, room, lead_b, 12.5 * s, row.tint, dim.max(0.6), floor, s) + 4.0 * s;
        } else if !bars.is_empty() {
            let theirs: Vec<(String, f32, String)> = mine.iter().filter(|m| bars.iter().any(|b| b.0 == m.0)).cloned().collect();
            ty += stat_bars(c, bars, Some(&theirs), r.x + pad, ty - 12.0 * s, room, lead_b, 12.5 * s, [150, 162, 176, 255], dim.max(0.6), floor, s) + 4.0 * s;
        }
        if !lines.is_empty() {
            let fit = (((r.bottom() - foot - ty) / lead).floor() as usize + 1).max(1);
            for (k, l) in lines.iter().take(fit).enumerate() {
                if ty + k as f32 * lead > r.bottom() - foot + 2.0 * s {
                    break;
                }
                let cut = k + 1 == fit && lines.len() > fit;
                let text = if cut { format!("{}\u{2026}", l.trim_end_matches(['.', ',', ' '])) } else { l.clone() };
                c.text_fit(Weight::Medium, apx, (r.x + r.w / 2.0, ty + k as f32 * lead), Align::Centre, &text, room, with_alpha([196, 205, 214, 255], dim.max(0.6)));
            }
        }
        let d = 6.0 * s;
        let pw = pips as f32 * (d + 3.0 * s) - 3.0 * s;
        for k in 0..pips {
            let lit = if row.area == ShopArea::Cards { true } else { k < row.level.0 as u32 };
            let at = Rect::new(r.x + (r.w - pw) / 2.0 + k as f32 * (d + 3.0 * s), r.bottom() - 16.0 * s, d, d);
            c.rrect(at, d / 2.0, if lit { with_alpha(if row.area == ShopArea::Cards { ENERGY } else { ACCENT }, 0.85 * dim.max(0.6)) } else { [255, 255, 255, 40] });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn shelf_row(&self, row: &ShopRow, now: Option<Dps>, r: Rect, hot: bool, focused: bool, c: &mut Canvas, s0: f32) {
        // A taller row (`shelf`) draws its icon, name and price up to a
        // third larger, and its whole text where one sentence was cut.
        let tall = r.h > SHELF_H * s0 * 1.1;
        let s = s0 * (r.h / (SHELF_H * s0)).clamp(1.0, 1.25);
        let done = owned(row);
        self.face(r, row.ready || row.on || done, row.on, hot, focused, c, s);
        let dim: f32 = if row.ready || row.on || done { 1.0 } else { 0.5 };
        c.rrect(Rect::new(r.x + 3.0 * s, r.y + 6.0 * s, 3.0 * s, r.h - 12.0 * s), 1.5 * s, with_alpha(if done { GOOD } else { row.tint }, 0.9 * dim));
        let ic = 30.0 * s;
        c.icon(row.icon, (r.x + 16.0 * s, r.y + (r.h - ic) / 2.0), ic, with_alpha(if done { GOOD } else { row.tint }, dim));
        let tx = r.x + 16.0 * s + ic + 14.0 * s;
        // The right column: the price (or a tick), the pips under it.
        let price = if done { String::new() } else { row.price.clone() };
        let pw = if price.is_empty() { 0.0 } else { c.atlas.measure(Weight::SemiBold, 16.0 * s, &price) };
        let d = 6.0 * s;
        let pips = if row.area == ShopArea::Cards { row.cost.min(6) } else if row.level.1 > 1 { row.level.1.min(8) as u32 } else { 0 };
        let pips_w = if pips > 0 { pips as f32 * (d + 3.0 * s) - 3.0 * s } else { 0.0 };
        let right = pw.max(pips_w).max(if done { 18.0 * s } else { 0.0 });
        let rx = r.right() - 12.0 * s;
        if done {
            c.icon(Icon::Check, (rx - 16.0 * s, r.y + 14.0 * s), 16.0 * s, GOOD);
        } else if !price.is_empty() {
            c.text(Weight::SemiBold, 16.0 * s, (rx, r.y + 27.0 * s), Align::Right, &price, with_alpha(if row.ready { ENERGY } else { BAD }, 0.95));
        }
        for k in 0..pips {
            let lit = if row.area == ShopArea::Cards { true } else { k < row.level.0 as u32 };
            let at = Rect::new(rx - pips_w + k as f32 * (d + 3.0 * s), r.bottom() - 17.0 * s, d, d);
            c.rrect(at, d / 2.0, if lit { with_alpha(if row.area == ShopArea::Cards { ENERGY } else { ACCENT }, 0.85 * dim.max(0.6)) } else { [255, 255, 255, 40] });
        }
        // What it does to the gun's damage a second, left of the price;
        // at the foot, left of the pips, where the name would not fit
        // beside it (12-16: the Upgrades tab's columns showed "Heavier
        // s..." and "Faster tri...").
        let chip = if price.is_empty() && !done { rx } else { rx - right - 10.0 * s };
        let chip_w = dps_chip_w(c, now, row.dps, row.no_room, 12.5 * s0, s0);
        let name_w = c.atlas.measure(Weight::SemiBold, 15.5 * s, &row.name);
        let foot = chip_w > 0.0 && name_w > chip - chip_w - 14.0 * s - tx && tall;
        let right = if chip_w > 0.0 && !foot { rx - chip + chip_w } else { right };
        if foot {
            let at = rx - pips_w - if pips_w > 0.0 { 10.0 * s } else { 0.0 };
            dps_chip(c, now, row.dps, row.no_room, true, at, r.bottom() - 11.0 * s, 12.5 * s0, s0, dim.max(0.6));
        } else {
            dps_chip(c, now, row.dps, row.no_room, true, chip, r.y + 26.0 * s, 12.5 * s0, s0, dim.max(0.6));
        }
        // The name, a badge after it, and the sentence.
        let room = (rx - right - 14.0 * s - tx).max(40.0 * s);
        // The lines under the name run past the price column, short of the
        // pips at the foot (12-16: in the Upgrades tab's narrower columns
        // a priced row with a DPS chip left its sentence 107 units).
        let wide = (rx - pips_w - 14.0 * s - tx).max(room);
        let ink = with_alpha(TEXT, dim.max(0.6));
        let mut nw = c.text_fit(Weight::SemiBold, 15.5 * s, (tx, r.y + 24.0 * s), Align::Left, &row.name, room, ink);
        if let Some(b) = row.badge {
            let bs = 14.0 * s;
            if nw + 8.0 * s + bs <= room {
                c.icon(b, (tx + nw + 8.0 * s, r.y + 12.0 * s), bs, with_alpha(TEXT, 0.8 * dim.max(0.6)));
                nw += 8.0 * s + bs;
            }
        }
        // Its role after the name (pick B, 12-16), where it fits.
        if !row.role.is_empty() && nw + 10.0 * s + role_w(c, &row.role, ROLE_PX * s, s) <= room {
            nw += 10.0 * s + role_pill(c, &row.role, tx + nw + 10.0 * s, r.y + 23.0 * s, ROLE_PX * s, false, s, dim.max(0.6));
        }
        // Its mark against the planet ahead's slime after the name, where
        // it fits (12-16); its amber edge in any case.
        if let Some(m) = &row.counter {
            let px = 11.5 * s;
            if nw + 10.0 * s + c.atlas.measure(Weight::SemiBold, px, m) + 14.0 * s <= room {
                counter_pill(c, m, tx + nw + 10.0 * s, r.y + 23.0 * s, px, false, s, dim.max(0.6));
            }
            if !row.trying {
                c.outline(r, 8.0 * s, 1.5 * s, with_alpha(WARN, 0.7 * dim.max(0.6)));
            }
        }
        // The text: the first sentence of `about`, two lines at most; in a
        // tall row all of it, as many lines as fit over the pips.
        // A device body's rolls (`menu::body_bars`) on a line of their own
        // before the sentence: on a shelf its bars had no room, and with
        // seven Tools rows the owned bodies read as words only (Look,
        // Direction 12:18Z: reach, cooldown and slots on its card).
        let stats = (row.group == "Tools" && !row.bars.is_empty()).then(|| row.bars.iter().map(|(l, _, v)| match l.as_str() {
            "Cooldown" => v.clone(),
            "Card slots" => format!("{v} slots"),
            _ => format!("{} {v}", l.to_lowercase()),
        }).collect::<Vec<_>>().join(" \u{b7} "));
        let top = if let Some(st) = &stats {
            c.text_fit(Weight::Medium, 13.0 * s, (tx, r.y + 44.0 * s), Align::Left, st, wide, with_alpha(ACCENT, dim.max(0.6)));
            17.0 * s
        } else {
            0.0
        };
        // (Over the chip when it went to the foot.)
        let low = if foot { 26.0 * s } else { 10.0 * s0 };
        let fit = if tall { (((r.h - 44.0 * s - top - low) / (17.0 * s)).floor() as usize + 1).max(2) } else { 2 };
        let fit = if stats.is_some() && !tall { 1 } else { fit };
        // Whole sentences, as many as fit (the store review, 12-16: the
        // Energy shield's row stopped at "on, it drains;…" mid-sentence).
        // Only a first sentence too long for the row is cut.
        let mut about = String::new();
        for (k, st) in words(row).split_inclusive(". ").enumerate() {
            let more = format!("{about}{st}");
            if k > 0 && (!tall || c.wrap(Weight::Medium, 13.0 * s, wide, more.trim()).len() > fit) {
                break;
            }
            about = more;
        }
        let about = about.trim();
        if !about.is_empty() {
            let lines = c.wrap(Weight::Medium, 13.0 * s, wide, about);
            for (k, l) in lines.iter().take(fit).enumerate() {
                let cut = k + 1 == fit && lines.len() > fit;
                let text = if cut { format!("{}…", l.trim_end_matches(['.', ',', ' '])) } else { l.clone() };
                c.text_fit(Weight::Medium, 13.0 * s, (tx, r.y + 44.0 * s + top + k as f32 * 17.0 * s), Align::Left, &text, wide, with_alpha([196, 205, 214, 255], dim.max(0.6)));
            }
        }
    }

    /// A bullet card, half the old size (owner, 17:41Z: "The bullet tiles
    /// could easily be half the size without even losing any info"): a
    /// band of its kind's colour, its icon, its name (two lines when long,
    /// none in the range's grid, whose row and column name it), its budget
    /// cost as pips and its price; on the gun, its slot number.
    #[allow(clippy::too_many_arguments)]
    fn card_tile(&self, row: &ShopRow, r: Rect, hot: bool, focused: bool, slot: Option<usize>, named: bool, c: &mut Canvas, s: f32) {
        // (The gun's own row says which are in it: no edge of their own,
        // which read as all picked.)
        // A tried card's copy in the gun or the bag is a ghost (12-16, the
        // store review: it looked owned but for a small word): a dimmer
        // face and a dashed edge, borrowed until bought.
        let ghost = row.trying && named && (row.on || row.group == BAG);
        if ghost {
            c.panel(r, 8.0 * s, [24, 34, 46, 170], [18, 25, 34, 170], 0.0, [0, 0, 0, 0]);
            if focused {
                c.outline(r.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
            }
        } else {
            self.face(r, row.ready || row.on, false, hot, focused, c, s);
        }
        let dim = if row.ready || row.on { 1.0 } else { 0.45 };
        c.rrect(Rect::new(r.x + 5.0 * s, r.y + 3.0 * s, r.w - 10.0 * s, 3.0 * s), 1.5 * s, with_alpha(row.tint, 0.9 * dim));
        let d = 5.0 * s;
        let price = (!row.price.is_empty()).then(|| row.price.clone());
        let price_w = price.as_ref().map_or(0.0, |p| c.atlas.measure(Weight::SemiBold, 13.0 * s, p) + 6.0 * s);
        if let Some(p) = &price {
            c.text(Weight::SemiBold, 13.0 * s, (r.right() - 6.0 * s, r.bottom() - 6.0 * s), Align::Right, p, if row.ready { ACCENT } else { BAD });
        }
        if !named {
            // The range's grid: the icon and the pips, centred.
            let ic = 22.0 * s;
            let pips = row.cost.min(6) as f32;
            let w = ic + if pips > 0.0 { 6.0 * s + pips * (d + 2.5 * s) } else { 0.0 };
            let x0 = r.x + (r.w - price_w - w).max(0.0) / 2.0;
            c.icon(row.icon, (x0, r.y + (r.h - ic) / 2.0 + 2.0 * s), ic, with_alpha(row.tint, dim));
            for k in 0..row.cost.min(6) {
                c.rrect(Rect::new(x0 + ic + 6.0 * s + k as f32 * (d + 2.5 * s), r.y + r.h / 2.0, d, d), d / 2.0, with_alpha(ENERGY, 0.85 * dim.max(0.6)));
            }
            return;
        }
        // The icon in a column at the left when there is room for it.
        let wide = r.w >= 110.0 * s;
        let mut tx = r.x + 7.0 * s;
        if let Some(k) = slot {
            let w = c.text(Weight::SemiBold, 12.5 * s, (tx, r.y + 19.0 * s), Align::Left, &format!("{}", k + 1), with_alpha(TEXT, 0.55));
            if !wide {
                tx += w + 5.0 * s;
            }
        }
        if wide {
            let ic = 18.0 * s;
            c.icon(row.icon, (r.x + 7.0 * s, r.bottom() - ic - 7.0 * s), ic, with_alpha(row.tint, dim));
            tx = r.x + 31.0 * s;
        }
        let mut room = r.right() - 6.0 * s - tx;
        if let (Some(b), true) = (row.badge, wide) {
            let bs = 14.0 * s;
            c.icon(b, (r.right() - bs - 6.0 * s, r.y + 9.0 * s), bs, with_alpha(TEXT, 0.85 * dim.max(0.6)));
            room -= bs + 4.0 * s;
        }
        let ink = with_alpha(TEXT, dim.max(0.6));
        let two = c.atlas.measure(Weight::SemiBold, 12.5 * s, &row.name) > room;
        if two {
            let lines = c.wrap(Weight::SemiBold, 12.5 * s, room, &row.name);
            c.text_fit(Weight::SemiBold, 12.5 * s, (tx, r.y + 19.0 * s), Align::Left, &lines[0], room, ink);
            c.text_fit(Weight::SemiBold, 12.5 * s, (tx, r.y + 32.0 * s), Align::Left, &lines[1..].join(" "), (r.right() - 6.0 * s - price_w - tx).max(room * 0.5), ink);
        } else {
            let px = fit_px(c, &row.name, 13.5 * s, 12.5 * s, room);
            c.text_fit(Weight::SemiBold, px, (tx, r.y + 21.0 * s), Align::Left, &row.name, room, ink);
        }
        // The budget it takes, as pips (none: free).
        let foot = r.bottom() - 9.0 * s;
        for k in 0..row.cost.min(6) {
            c.rrect(Rect::new(tx + k as f32 * (d + 2.5 * s), foot - d / 2.0, d, d), d / 2.0, with_alpha(ENERGY, 0.85 * dim.max(0.6)));
        }
        // A card on the shelf tried on (`ShopRow::trying`): its copy here
        // edged and tagged, so it reads as not yet yours.
        if ghost {
            dashed(c, r, 6.0 * s, 4.0 * s, 1.5 * s, with_alpha(ACCENT, 0.9));
            c.text(Weight::SemiBold, 11.5 * s, (r.right() - 6.0 * s, r.bottom() - 6.0 * s), Align::Right, "on trial", ACCENT);
        } else if row.trying {
            c.outline(r, 6.0 * s, 1.5 * s, with_alpha(ACCENT, 0.9));
            c.text(Weight::SemiBold, 11.5 * s, (r.right() - 6.0 * s, r.bottom() - 6.0 * s), Align::Right, "trying", ACCENT);
        } else if row.counter.is_some() {
            // What beats the planet ahead's slime (12-16): too small a tile
            // for the words, so its amber edge alone.
            c.outline(r, 6.0 * s, 1.5 * s, with_alpha(WARN, 0.7 * dim.max(0.6)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test fight's words (12-02): all killed and how fast, how many
    /// killed, or both; never kills a second.
    #[test]
    fn a_test_fight_says_how_far_it_got() {
        let r = |tries, cleared, kills, clear| TestRow { name: "Standing".into(), tries, cleared, kills, clear, ..TestRow::default() };
        assert_eq!(result_text(&r(0, 0, (0, 0), (0.0, 0.0)), false), "testing");
        assert_eq!(result_text(&r(2, 2, (1200, 1200), (9.2, 11.4)), false), "all killed in 9 to 11 s");
        assert_eq!(result_text(&r(2, 2, (1200, 1200), (10.1, 10.3)), false), "all killed in 10 s");
        assert_eq!(result_text(&r(2, 0, (1000, 1220), (0.0, 0.0)), false), "1,000 to 1,220 killed");
        assert_eq!(result_text(&r(2, 0, (1180, 1220), (0.0, 0.0)), false), "1,200 killed");
        assert_eq!(result_text(&r(2, 1, (1100, 1200), (18.0, 18.0)), false), "all killed in 18 s in 1 of 2 tries, 1,100 in the other");
        // A tried-on card's line holds two, so it is shorter.
        assert_eq!(result_text(&r(2, 2, (1200, 1200), (10.1, 10.3)), true), "all in 10 s");
        assert_eq!(result_text(&r(2, 1, (1100, 1200), (18.0, 18.0)), true), "1,100 to all in 18 s");
    }

    /// Scott's pick B (12-16 21:42Z): the shelf says a card's change to
    /// the gun's estimate in grey, never green or red, which the pane
    /// still uses; nothing moving reads "no DPS change".
    #[test]
    fn the_shelf_says_the_dps_change_in_grey() {
        let d = |stand: f32, close: f32| Some(Dps { stand, close: Some(close) });
        for (now, then) in [(d(10.0, 12.0), d(14.0, 15.0)), (d(10.0, 12.0), d(7.0, 9.0)), (d(10.0, 12.0), d(14.0, 9.0))] {
            let (parts, pill, same) = dps_parts(now, then, false, true).unwrap();
            assert!(!same && pill == FAINT);
            assert!(parts.iter().all(|p| p.1 != GOOD && p.1 != WORSE), "{parts:?}");
        }
        let (parts, _, _) = dps_parts(d(10.0, 12.0), d(14.0, 15.0), false, false).unwrap();
        assert!(parts.iter().any(|p| p.1 == GOOD), "the pane's words keep their green");
        let (parts, _, same) = dps_parts(d(10.0, 12.0), d(10.0, 12.0), false, true).unwrap();
        assert!(same && parts[0].0 == "no DPS change");
    }
}
