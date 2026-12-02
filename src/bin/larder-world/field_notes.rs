//! **Field notes** (the owner, 2026-12-01 20:57Z: "Lets add Field notes";
//! the shop-explains design's idea 5): a book kept across runs on this PC,
//! a page for each combo the game has seen happen in a fight.
//!
//! The fight counts each combo (`larder_world::combos`); here, a count past
//! its `Combo::need` on one planet is a find. The first find of each, on
//! this PC, pays `FIND_PAY` shop points into the run where it happens and
//! says so on the spot. At each planet's end its counts are kept as the
//! best per slime. Both live in the settings file, as the Slimes met page's
//! counts do (`hints::tally`):
//!
//! - `field_notes_found`: `KEY|RUN|PLANET|SLIME`, `;` separated, the first
//!   find of each combo;
//! - `field_notes`: `KEY|SLIME|BEST|RUN`, `;` separated, the best count on
//!   one planet against each slime.
//!
//! Films and tests find and say as the window does but write nothing.
//!
//! **Discovery 2** (his mock page, 2026-12-01; built 12-02 on the
//! recommended take): a find slides a card in at the top right, the
//! combo's name over a cut of the player's own fight where it happened
//! (the world drawn once more, centred there, `cut`), and tucks away after
//! `TOAST_S`. The cut is kept as the combo's page picture: in the canvas's
//! live rows (`NOTE_SLOT` on, one a combo) and as a PNG beside the
//! settings (`picture_path`), loaded back at the next start. It replaced
//! discovery 1's alert line on the spot.

use pixels::wgpu;
use slime_mould::gpu::larder_world::GpuWorld;
use slime_mould::mould::larder_world::combos::Combo;
use slime_mould::mould::larder_world::Game;
use slime_mould::world::camera::Camera;
use slime_mould::world::canvas::{Align, Canvas, CanvasPass, Rect, Weight, LIVE_H, NOTE_SLOT, NOTE_W};
use slime_mould::world::settings;
use slime_mould::world::start::Met;
use slime_mould::world::ui::theme;
use slime_mould::world::view::View;

/// How long the find's card stays (seconds), and its slides in and out.
pub(super) const TOAST_S: f32 = 7.0;
const SLIDE_IN: f32 = 0.35;
const SLIDE_OUT: f32 = 0.45;
/// The cut's zoom (screen pixels a cell): about 80 by 51 cells round the
/// find. The squad's ring and soldiers are drawn at a screen size, so a
/// closer cut is all squad (a Crossfire's at zoom 4: the ring filled it,
/// its slime already dead).
pub(super) const CUT_ZOOM: f32 = 2.5;

/// Shop points the first find of a combo pays (the design: "a few shop
/// points ... enough to make an off-path card worth a try, not so much
/// that players grind it"; a planet pays about 200 to 400).
pub(super) const FIND_PAY: u32 = 50;

const FOUND: &str = "field_notes_found";
const BEST: &str = "field_notes";

/// A combo's first find: the run's number on this PC, the planet, the
/// slime there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Found {
    pub(super) combo: Combo,
    pub(super) run: u32,
    pub(super) planet: u32,
    pub(super) slime: String,
}

/// A combo's best count on one planet against a slime, and the run.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Best {
    pub(super) combo: Combo,
    pub(super) slime: String,
    pub(super) n: u64,
    pub(super) run: u32,
}

fn fields(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.split(';').filter(|e| !e.is_empty()).map(|e| e.split('|').collect())
}

pub(super) fn parse_found(text: &str) -> Vec<Found> {
    fields(text)
        .filter_map(|f| match f.as_slice() {
            [k, r, p, s] => Some(Found { combo: Combo::from_key(k)?, run: r.parse().ok()?, planet: p.parse().ok()?, slime: s.to_string() }),
            _ => None,
        })
        .collect()
}

pub(super) fn parse_best(text: &str) -> Vec<Best> {
    fields(text)
        .filter_map(|f| match f.as_slice() {
            [k, s, n, r] => Some(Best { combo: Combo::from_key(k)?, slime: s.to_string(), n: n.parse().ok()?, run: r.parse().ok()? }),
            _ => None,
        })
        .collect()
}

fn found_text(v: &[Found]) -> String {
    v.iter().map(|f| format!("{}|{}|{}|{}", f.combo.key(), f.run, f.planet, f.slime.replace(['|', ';'], " "))).collect::<Vec<_>>().join(";")
}

fn best_text(v: &[Best]) -> String {
    v.iter().map(|b| format!("{}|{}|{}|{}", b.combo.key(), b.slime.replace(['|', ';'], " "), b.n, b.run)).collect::<Vec<_>>().join(";")
}

/// This PC's finds and bests, as saved.
pub(super) fn saved() -> (Vec<Found>, Vec<Best>) {
    (parse_found(&settings::get(FOUND).unwrap_or_default()), parse_best(&settings::get(BEST).unwrap_or_default()))
}

/// Keeps `n` as `combo`'s best against `slime` if it beats the old one.
pub(super) fn keep_best(all: &mut Vec<Best>, combo: Combo, slime: &str, n: u64, run: u32) -> bool {
    match all.iter_mut().find(|b| b.combo == combo && b.slime == slime) {
        Some(b) if b.n >= n => false,
        Some(b) => {
            (b.n, b.run) = (n, run);
            true
        }
        None => {
            all.push(Best { combo, slime: slime.to_string(), n, run });
            true
        }
    }
}

/// Where the run is: its number on this PC, the planet, the slime there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Where {
    pub(super) run: u32,
    pub(super) planet: u32,
    pub(super) slime: String,
}

#[derive(Default)]
pub(super) struct Notes {
    loaded: bool,
    found: Vec<Found>,
    /// Found on this planet (a planet's count can pass `need` only once).
    planet: Vec<Combo>,
    last_t: f32,
}

impl Notes {
    /// Once a frame: the combos whose count passed their `need` this frame
    /// and were never found on this PC (in the window; a film or test
    /// starts with none found), each with where it last happened and its
    /// count. They are saved as found at once.
    pub(super) fn update(&mut self, g: &Game<GpuWorld>, window: bool, at: Option<&Where>) -> Vec<(Combo, (f32, f32), u64)> {
        if !self.loaded {
            self.loaded = true;
            if window {
                self.found = saved().0;
            }
        }
        let t = g.time();
        if t + 0.5 < self.last_t {
            self.planet.clear();
        }
        self.last_t = t;
        let mut new = Vec::new();
        for (c, n) in g.combos.counts() {
            if n < c.need() || self.planet.contains(&c) {
                continue;
            }
            self.planet.push(c);
            if self.found.iter().any(|f| f.combo == c) {
                continue;
            }
            let w = at.cloned().unwrap_or(Where { run: 0, planet: 0, slime: String::new() });
            self.found.push(Found { combo: c, run: w.run, planet: w.planet, slime: w.slime });
            if window {
                let _ = settings::set(FOUND, &found_text(&self.found));
            }
            new.push((c, g.combos.at[c as usize], n));
        }
        new
    }

    /// The planet ended: each combo's count past its `need` is kept as its
    /// best against this slime if it beats the old one (window only).
    pub(super) fn ended(&mut self, g: &Game<GpuWorld>, at: &Where, window: bool) {
        self.planet.clear();
        if !window {
            return;
        }
        let mut all = saved().1;
        let mut changed = false;
        for (c, n) in g.combos.counts().filter(|(c, n)| *n >= c.need()) {
            changed |= keep_best(&mut all, c, &at.slime, n, at.run);
        }
        if changed {
            let _ = settings::set(BEST, &best_text(&all));
        }
    }
}

/// A find's card in the corner (discovery 2): what was found, its count,
/// whether it paid, and when (real seconds since the find).
pub(super) struct Toast {
    pub(super) combo: Combo,
    pub(super) n: u64,
    pub(super) paid: bool,
    pub(super) age: f32,
    /// The game's time at the find (films age the card by it).
    pub(super) born: f32,
    /// The cut is in its place (drawn the frame after the find).
    pub(super) shot: bool,
}

impl Toast {
    /// Draws the card under the HUD's top bar (`top`), at the right; false
    /// once it has tucked away.
    pub(super) fn draw(&self, c: &mut Canvas, top: f32) -> bool {
        if self.age >= TOAST_S {
            return false;
        }
        let u = c.ui.px(c.screen);
        let sw = c.screen.0 as f32;
        let (w, pad) = ((300.0 * u).min(sw * 0.4), 10.0 * u);
        let pw = w - 2.0 * pad;
        let ph = pw * LIVE_H as f32 / NOTE_W as f32;
        let h = pad + 16.0 * u + ph + 44.0 * u;
        // In from the right, out to the right; eased.
        let ease = |f: f32| 1.0 - (1.0 - f.clamp(0.0, 1.0)).powi(3);
        let shown = ease(self.age / SLIDE_IN) * ease((TOAST_S - self.age) / SLIDE_OUT);
        let x = sw - (w + 14.0 * u) * shown;
        let r = Rect::new(x, top + 12.0 * u, w, h);
        c.shadow(r, 10.0 * u, 14.0 * u, 4.0 * u, theme::SHADOW);
        c.panel(r, 10.0 * u, theme::PANEL_TOP, theme::PANEL_BOTTOM, 1.0, theme::EDGE);
        let head = if self.paid { format!("New field note · +{FIND_PAY} points") } else { "New field note".to_string() };
        c.text_fit(Weight::SemiBold, 11.5 * u, (r.x + pad, r.y + pad + 10.0 * u), Align::Left, &head, pw, theme::GOOD);
        let pic = Rect::new(r.x + pad, r.y + pad + 16.0 * u, pw, ph);
        c.rrect(pic, 6.0 * u, [0, 0, 0, 255]);
        if self.shot {
            c.live_cut(pic, 6.0 * u, NOTE_SLOT + self.combo as u32, (NOTE_W, LIVE_H), 255);
        }
        let (a, b) = self.combo.cards();
        c.text_fit(Weight::SemiBold, 15.0 * u, (r.x + pad, pic.bottom() + 19.0 * u), Align::Left, self.combo.name(), pw, theme::TEXT);
        let line = format!("{b}, then {a}. {} {} so far.", super::draw::grouped(self.n as usize), self.combo.unit());
        c.text_fit(Weight::Medium, 12.0 * u, (r.x + pad, pic.bottom() + 37.0 * u), Align::Left, &line, pw, theme::MUTED);
        true
    }
}

/// The file a combo's page picture is kept in, beside the settings.
fn picture_path(c: Combo) -> Option<std::path::PathBuf> {
    Some(settings::path()?.parent()?.join("field-notes").join(format!("{}.png", c.key())))
}

/// Draws the world once more centred on `spot` at `CUT_ZOOM`, and copies
/// a `NOTE_W` x `LIVE_H` cut round it into the combo's live place and into
/// `keep` (packed rows, read back to be saved). The frame's own picture is
/// drawn after, over it.
pub(super) fn cut(enc: &mut wgpu::CommandEncoder, view: &View, camera: &Camera, spot: (f32, f32), cp: &CanvasPass, combo: Combo, keep: &wgpu::Buffer) {
    let mut cam = *camera;
    cam.zoom_to(CUT_ZOOM, cam.to_screen(cam.centre()));
    cam.centre_on(spot);
    let (sw, sh) = (cam.screen.0 as i64, cam.screen.1 as i64);
    let (cw, ch) = (NOTE_W as i64, LIVE_H as i64);
    if sw < cw || sh < ch {
        return;
    }
    let Some((buf, at, row)) = cp.live_target(NOTE_SLOT + combo as u32) else { return };
    view.record(enc, &cam, None);
    let p = cam.to_screen(spot);
    let x0 = (p.0 as i64 - cw / 2).clamp(0, sw - cw) as u64;
    let y0 = (p.1 as i64 - ch / 2).clamp(0, sh - ch) as u64;
    let stride = view.stride as u64;
    for y in 0..ch as u64 {
        let src = ((y0 + y) * stride + x0) * 4;
        enc.copy_buffer_to_buffer(&view.out, src, buf, at + y * row as u64 * 4, cw as u64 * 4);
        enc.copy_buffer_to_buffer(&view.out, src, keep, y * cw as u64 * 4, cw as u64 * 4);
    }
}

/// The buffer `cut` keeps its picture in, to be read back and saved.
pub(super) fn keep_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some("field note cut"), size: (NOTE_W * LIVE_H * 4) as u64, usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

/// Saves the cut in `keep` as `combo`'s page picture (waits for the GPU;
/// once a find).
pub(super) fn save_cut(device: &wgpu::Device, queue: &wgpu::Queue, keep: &wgpu::Buffer, combo: Combo) {
    let bytes = slime_mould::gpu::read_back(device, queue, keep);
    let Some(path) = picture_path(combo) else { return };
    let Some(img) = image::RgbaImage::from_raw(NOTE_W, LIVE_H, bytes) else { return };
    let saved = path.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(|e| e.to_string()).and_then(|_| img.save(&path).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        eprintln!("larder-world: the field note's picture was not saved ({e})");
    }
}

/// Loads every saved page picture into its live place (once, at start).
pub(super) fn load_pictures(cp: &CanvasPass) {
    for c in Combo::ALL {
        if let Some(img) = picture_path(c).filter(|p| p.exists()).and_then(|p| image::open(p).ok()) {
            cp.write_live(NOTE_SLOT + c as u32, &img.to_rgba8());
        }
    }
}

/// The Field notes page (`Page::Notes`, a tab of the Record beside Past
/// runs and Slimes met): a tile per combo, found or a blank. A found one
/// shows its still, its two sides, what it does, its first find and its
/// best count against each slime; a blank one side and a "?", and its clue.
pub(super) fn entries() -> Vec<Met> {
    let (found, best) = saved();
    with_pictures(entries_from(&found, &best))
}

/// His own cut where each found combo was found, over the film's still
/// (`load_pictures` put them in their places).
fn with_pictures(mut v: Vec<Met>) -> Vec<Met> {
    for (m, c) in v.iter_mut().zip(Combo::ALL) {
        if m.met && picture_path(c).is_some_and(|p| p.exists()) {
            m.live = Some((NOTE_SLOT + c as u32, NOTE_W, LIVE_H));
        }
    }
    v
}

/// The page over made-up finds, for `menu=notes` films: three combos
/// found on the film's runs, with bests on two slimes.
pub(super) fn film_entries() -> Vec<Met> {
    let f = |combo, run, planet, slime: &str| Found { combo, run, planet, slime: slime.to_string() };
    let b = |combo, slime: &str, n, run| Best { combo, slime: slime.to_string(), n, run };
    let found = [f(Combo::Shatter, 2, 1, "The Drifter"), f(Combo::Spread, 2, 3, "The Trunk"), f(Combo::Fuse, 3, 2, "The Sprawler")];
    let best = [b(Combo::Shatter, "The Drifter", 1821, 2), b(Combo::Shatter, "The Swarmer", 904, 3), b(Combo::Spread, "The Trunk", 3562, 2), b(Combo::Fuse, "The Sprawler", 1275, 3)];
    with_pictures(entries_from(&found, &best))
}

fn entries_from(found: &[Found], best: &[Best]) -> Vec<Met> {
    let cell = |c: Combo| super::met::STILLS.iter().position(|k| *k == format!("combo-{}", c.key())).map(|i| i as u32);
    let num = |n: u64| super::draw::grouped(n as usize);
    Combo::ALL
        .into_iter()
        .map(|c| {
            let (a, b) = c.cards();
            let first = found.iter().find(|f| f.combo == c);
            let mut mine: Vec<&Best> = best.iter().filter(|x| x.combo == c).collect();
            mine.sort_by_key(|x| std::cmp::Reverse(x.n));
            let top = mine.first();
            match first {
                Some(f) => Met {
                    name: c.name().to_string(),
                    kind: format!("{a}, with {b}"),
                    group: 3,
                    words: c.words().to_string(),
                    said: if f.run > 0 { format!("First seen in run {}, on planet {} ({})", f.run, f.planet, f.slime) } else { "Seen in a fight".to_string() },
                    still: cell(c),
                    met: true,
                    line: Some(match top {
                        Some(t) => format!("best {} · {}", num(t.n), t.slime),
                        None => "found".to_string(),
                    }),
                    tail: if mine.is_empty() { vec![format!("No planet ended with it yet: your best {} goes here.", c.unit())] } else { mine.iter().map(|x| format!("{}: {} {}, run {}", x.slime, num(x.n), c.unit(), x.run)).collect() },
                    ..Met::default()
                },
                None => Met {
                    name: c.name().to_string(),
                    kind: format!("? and {b}"),
                    group: 3,
                    words: c.riddle().to_string(),
                    said: "The clue".to_string(),
                    still: None,
                    met: false,
                    line: Some("not found yet".to_string()),
                    tail: vec![format!("Make it happen in a fight ({} {} on one planet) for its page and {FIND_PAY} shop points.", num(c.need()), c.unit())],
                    ..Met::default()
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_and_bests_read_back() {
        let f = vec![Found { combo: Combo::Fuse, run: 3, planet: 2, slime: "The Sprawler".into() }, Found { combo: Combo::Shatter, run: 4, planet: 1, slime: "The Drifter".into() }];
        assert_eq!(parse_found(&found_text(&f)), f);
        let mut b = Vec::new();
        assert!(keep_best(&mut b, Combo::Fuse, "The Sprawler", 400, 3));
        assert!(!keep_best(&mut b, Combo::Fuse, "The Sprawler", 300, 4), "a lower count keeps the best");
        assert!(keep_best(&mut b, Combo::Fuse, "The Sprawler", 900, 5));
        assert!(keep_best(&mut b, Combo::Fuse, "The Trunk", 10, 5));
        assert_eq!(parse_best(&best_text(&b)), b);
        assert_eq!(b[0].n, 900);
        assert!(parse_found("junk;fuse|x|1|A").is_empty());
    }
}
