//! **Living card art** (the owner, 2026-12-01 20:57Z: "Lets add ... living
//! card art"; the shop-explains design's idea 6, take A of the mock-ups,
//! `Reports/field-notes-2026-12-01/`): the shop card picked shows, in
//! the shop's pane, a live dish of the next planet's slime with a squad
//! firing that card into it. (Until the store review, 12-16, the hovered
//! card showed it in place of its icon and every hand card a still of it:
//! a hand of icons and pictures, a card that changed look under the
//! cursor, too small to read. Scott leaned to removing it, 22:19Z; it went
//! to the pane, larger, and the stills went.)
//!
//! The dish is a world of its own, `MAP` map cells (48 x 24 dish cells),
//! built once a shop visit for the planet ahead: its tier's keys over the
//! run's slime, its biome's plants, one crystal under the slime and a
//! squad with the run's gun at the left. It grows `SETTLE` game seconds
//! alone, and that moment is saved (`Game::save`); each card picked
//! starts from it, loaded with that card (and a plain bullet
//! after a card that changes the next bullet), and plays `LOOP` seconds
//! before it starts again. Its own `View` draws it at `LIVE_W` x `LIVE_H`
//! into rows below the stills sheet (`CanvasPass::live_target`), which
//! `Canvas::live` draws as any still is.
//!
//! The view draws the world only (no marks): the slime, the plants, fire,
//! gas, craters and wounds, so the picture is what the card does to the
//! slime, not the squad. Only the picked card (or the gun row's hovered
//! shot) plays; nothing runs when none is, and the dish is dropped when the
//! shop closes.

use pixels::wgpu;
use slime_mould::gpu::larder_world::{race_settings, GpuWorld};
use slime_mould::mould::larder_world::{Cmd, Game, Rules};
use slime_mould::mould::map::{Crystal, Map};
use slime_mould::mould::rounds::{self, Card, Deck, RoundRules};
use slime_mould::mould::run::{self, Run};
use slime_mould::world::canvas::{LIVE_H, LIVE_W};
use slime_mould::world::view::SlimeLook;
use slime_mould::world::{look, Camera, CanvasPass, View};

/// The dish's map, in map cells (4 a dish cell): 48 x 24 dish cells.
const MAP: (usize, usize) = (192, 96);
/// Fine cells a dish cell, as the window's default.
const SCALE: usize = 2;
/// Game seconds the slime grows before the dish is saved.
const SETTLE: f32 = 1.0;
/// Game seconds a card plays before the dish starts again.
pub(super) const LOOP: f32 = 9.0;
/// Walkers the dish's slime starts with: a blob about 7 dish cells
/// across at one walker a fine cell, a third of the dish's height, so the
/// squad meets a body it can carve, not a carpet.
const WALKERS: usize = 700;
/// The tag `Game::save` writes, checked when the dish starts again.
const TAG: &str = "card dish";

pub(super) struct CardDish {
    game: Option<Game<GpuWorld>>,
    view: View,
    /// The ground's codes the view reads (kept as long as the view).
    _ground: wgpu::Buffer,
    cam: Camera,
    saved: Vec<u8>,
    /// The cards loaded now, and how long they have played (game s).
    pub(super) cards: Option<Vec<Card>>,
    played: f32,
    /// Real seconds not yet stepped.
    owed: f32,
    /// The run and planet it was built for (`Run::seed`, `Run::depth`).
    pub(super) of: (u64, u32),
    /// A picture has been drawn since the cards changed.
    pub(super) drawn: bool,
}

/// The cards a dish fires for shop card `c`: `c` alone when it makes a
/// shot by itself, else `c` and a plain bullet (a card that changes the
/// next bullet, as Heave or Split, fires nothing alone).
pub(super) fn load_of(c: Card) -> Vec<Card> {
    if rounds::casts(&[c]).is_empty() {
        vec![c, Card::Plain]
    } else {
        vec![c]
    }
}

impl CardDish {
    /// The dish for the planet ahead of `r`.
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, r: &Run) -> Result<CardDish, String> {
        let l = r.level();
        let p = r.planet();
        let walkers = WALKERS;
        let base = super::args::shape_keys(super::args::DEFAULT_SHAPE).map_or(5000, |s| s.0);
        let mut s = race_settings(l.seed, SCALE, walkers);
        super::args::run_shape(&mut s, walkers as f32 / base as f32, l.curve)?;
        l.tier.settings(&mut s)?;
        for &(k, v) in run::does_to_you(l.tier).keys {
            slime_mould::gpu::set(&mut s, k, v)?;
        }
        for (k, v) in r.engine_keys() {
            slime_mould::gpu::set(&mut s, k, v)?;
        }
        // All of it on its crystal at the start (the race world's spread
        // start put walkers under the squad, which they ate in 3 s).
        s.start = slime_mould::gpu::Start::Home;
        // Plain ground with the biome's plants, the slime on a crystal at
        // the right, the squad's landing at the left.
        let mut m = Map::blank(MAP.0, MAP.1);
        let (w, h) = (MAP.0 as f32, MAP.1 as f32);
        m.items.crystals.push(Crystal { x: w * 0.82, y: h * 0.5, r: 16.0, charge: 512.0 });
        m.items.moulds.push((w * 0.78, h * 0.5));
        m.items.landing = Some((w * 0.08, h * 0.5));
        m.items.flora = Some(p.biome as u8);
        if s.plants {
            slime_mould::mould::plants::stand_in(&mut m, l.seed as u32, 1.0);
        }
        let world = GpuWorld::with_map(device, queue, s, SCALE, &m);
        let mut rules = Rules::default();
        r.rules(&mut rules);
        rules.squads = true;
        rules.larder = false;
        rules.seek = false;
        rules.overrun = 0.0;
        // No clock and no end: the dish never wins or loses.
        rules.cap = 1.0e6;
        rules.wipe_ends = 0.0;
        rules.mass = Rules::mass_for(walkers, SCALE);
        // The squad never dozes in its own gas here, so it does not hold
        // gas back from slime near it (`Rounds::reaches_squad`): in a dish
        // this small every gas shot was held, and the Gas card showed a
        // plain bullet's picture.
        rules.doze = 0.0;
        let mut game = Game::new(world, rules, l.seed).with_tier(Some(l.tier));
        game.apply(Cmd::Active(0));
        game.apply(Cmd::Arm(0, Some(r.armed())));
        game.kit_out(r, RoundRules::default());
        game.rounds.rules.budget = 99;
        // Unloaded while it grows: the squad's standard rifle would thin
        // the slime before any card plays.
        game.apply(Cmd::Load(0, Some(Deck::new(&[]))));
        for _ in 0..(SETTLE * game.rules.tps as f32 / game.rules.frame_ticks.max(1) as f32) as usize {
            game.step();
        }
        let saved = game.save(TAG)?;
        let e = &game.world.e;
        let size = (e.dish.w, e.dish.h);
        let mut depth = look::crystal_depth(e.dish.w, e.dish.w * e.dish.h, &e.dish.pile_of);
        look::add_flow(e.dish.w, &e.dish.wet, &e.dish.pile_of, &mut depth);
        let codes = super::draw::ground_codes(&game, &depth, None, None);
        let ground = look::ground_buffer(device, queue, &codes);
        let mut view = View::new(device, queue, &e.frame, size, (LIVE_W, LIVE_H));
        super::wire_view(&mut view, &game, &ground, SlimeLook::of(Some(l.tier)));
        view.minimap = false;
        view.minimap_off = true;
        // The whole dish inside its rock rim, the squad's landing at the
        // left edge.
        let mut cam = Camera::new(size, (LIVE_W, LIVE_H));
        let zoom = (LIVE_W as f32 / (size.0 as f32 - 2.0)).max(LIVE_H as f32 / (size.1 as f32 - 2.0));
        cam.zoom_to(zoom, cam.to_screen(cam.centre()));
        cam.centre_on((size.0 as f32 * 0.5, size.1 as f32 * 0.5));
        Ok(CardDish { game: Some(game), view, _ground: ground, cam, saved, cards: None, played: 0.0, owed: 0.0, of: (r.seed, r.depth), drawn: false })
    }

    /// Plays `cards` live (None: nothing) from the saved start; the same
    /// cards play on.
    pub(super) fn show(&mut self, cards: Option<Vec<Card>>) {
        if cards == self.cards {
            return;
        }
        self.cards = cards;
        self.drawn = false;
        if self.cards.is_some() {
            self.restart();
        }
    }

    fn restart(&mut self) {
        let Some(mut g) = self.game.take() else { return };
        // The step still out finishes first: the world loads a save only
        // between frames ("a frame is still running" otherwise, and the
        // dish went dark at its first loop, 2026-12-02).
        g.finish_step();
        match Game::from_save(&self.saved, TAG, g.world) {
            Ok(mut g) => {
                g.apply(Cmd::Load(0, Some(Deck::new(self.cards.as_deref().unwrap_or(&[])))));
                self.game = Some(g);
            }
            Err(e) => eprintln!("larder-world: the card dish did not start again ({e})"),
        }
        (self.played, self.owed) = (0.0, 0.0);
    }

    /// Steps the dish `dt` real seconds on (at most a few steps a frame,
    /// so a slow frame drops time instead of piling it up), starting it
    /// again after `LOOP`.
    pub(super) fn tick(&mut self, dt: f32) {
        if self.cards.is_none() {
            return;
        }
        if self.played >= LOOP {
            self.restart();
        }
        let Some(g) = self.game.as_mut() else { return };
        let step = g.rules.frame_ticks.max(1) as f32 / g.rules.tps as f32;
        self.owed = (self.owed + dt).min(3.0 * step);
        // `begin_step` alone: it finishes the last step first, a frame
        // after it was handed to the GPU, so the dish never waits on its
        // own step (`Game::step` would wait each time).
        while self.owed >= step {
            g.begin_step();
            self.owed -= step;
            self.played += step;
        }
        self.view.set_time(g.time());
        self.view.set_alarm_side((g.world.e.done % 2) as u32);
    }

    /// Draws the dish and copies the picture into its place in the
    /// canvas's live rows (place 0), every frame it plays.
    pub(super) fn record(&mut self, enc: &mut wgpu::CommandEncoder, cp: &CanvasPass) {
        if self.cards.is_none() || self.game.is_none() {
            return;
        }
        let Some(target) = cp.live_target(0) else { return };
        self.record_to(enc, target);
        self.drawn = true;
    }

    /// Draws the dish into `target` (the buffer, the first byte, its row
    /// in pixels).
    pub(super) fn record_to(&mut self, enc: &mut wgpu::CommandEncoder, target: (&wgpu::Buffer, u64, u32)) {
        self.view.record(enc, &self.cam, None);
        let (buf, at, row) = target;
        for y in 0..LIVE_H as u64 {
            enc.copy_buffer_to_buffer(&self.view.out, y * self.view.stride as u64 * 4, buf, at + y * row as u64 * 4, LIVE_W as u64 * 4);
        }
    }

    /// The dish's picture now (films and tests; waits for the GPU).
    pub(super) fn picture(&self) -> image::RgbaImage {
        self.view.picture()
    }

    pub(super) fn game_mut(&mut self) -> Option<&mut Game<GpuWorld>> {
        self.game.as_mut()
    }

    pub(super) fn game(&self) -> Option<&Game<GpuWorld>> {
        self.game.as_ref()
    }
}

/// What the dish is asked to play: the card picked, or a fused shot of
/// the gun row (its rows).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Want {
    Card(usize),
    Shot(Vec<usize>),
}

/// The cards a fused shot fires: its cards, and the gun's plain bullet
/// after them when they make no shot alone.
fn load_shot(cards: Vec<Card>) -> Vec<Card> {
    let mut v = cards;
    if rounds::casts(&v).is_empty() {
        v.push(Card::Plain);
    }
    v
}

impl super::App {
    /// Once a frame while the menu is up (after it is drawn). The dish
    /// plays the card picked (its pane shows it) or the gun row's fused
    /// shot under the cursor; nothing runs when neither is. Built when
    /// first wanted, dropped once the shop closes.
    pub(super) fn card_dish_frame(&mut self) {
        let Some(m) = self.menu.as_mut() else {
            self.card_dish = None;
            return;
        };
        if m.page != slime_mould::world::start::Page::Shop || m.shop.is_none() {
            (m.live_card, m.live_shot) = (None, Vec::new());
            self.card_dish = None;
            self.dish_want = None;
            return;
        }
        let want = if !m.hot_shot.is_empty() { Some(Want::Shot(m.hot_shot.clone())) } else { m.hot_card.map(Want::Card) };
        // The shop's rows by name, to tell when they changed (a buy or a
        // reroll) and their cards must be read again.
        let names: Vec<String> = m.shop.as_ref().map_or_else(Vec::new, |s| s.rows.iter().map(|r| r.name.clone()).collect());
        let ranging = self.ranging();
        // The shop's rows are the trial's when a card is tried on
        // (`shop_with` builds them from its copy), else the run's.
        let Some(real) = (if ranging { self.range.as_ref() } else { self.run.as_ref() }) else { return };
        let r = self.trial.as_ref().map_or(real, |t| &t.run);
        let of = (r.seed, r.depth);
        if self.card_dish.as_ref().is_some_and(|d| d.of != of) {
            self.card_dish = None;
        }
        // Each shop row's card, read again when the rows changed or the
        // pick came to something new.
        if names != self.dish_names || want != self.dish_want {
            self.dish_cards = r.shop().into_iter().map(|row| if let slime_mould::mould::run::Face::Card(c) = row.face { Some(c) } else { None }).collect();
            self.dish_names = names;
        }
        let card_of = |i: usize, cards: &[Option<Card>]| cards.get(i).copied().flatten();
        let wanted: Option<Vec<Card>> = match &want {
            Some(Want::Card(i)) => card_of(*i, &self.dish_cards).map(load_of),
            Some(Want::Shot(rows)) => {
                let v: Vec<Card> = rows.iter().filter_map(|&i| card_of(i, &self.dish_cards)).collect();
                (!v.is_empty()).then(|| load_shot(v))
            }
            None => None,
        };
        self.dish_want = want.clone();
        if self.card_dish.is_none() && !self.dish_failed && wanted.is_some() {
            if let Some((device, queue)) = self.gpu.as_ref() {
                match CardDish::new(device, queue, r) {
                    Ok(d) => self.card_dish = Some(d),
                    Err(e) => {
                        eprintln!("larder-world: the card dish was not built ({e}); the pane keeps the card's icon");
                        self.dish_failed = true;
                    }
                }
            }
        }
        let Some(d) = self.card_dish.as_mut() else { return };
        d.show(wanted);
        let live = d.cards.is_some() && d.drawn;
        if let Some(m) = self.menu.as_mut() {
            (m.live_card, m.live_shot) = match (&want, live) {
                (Some(Want::Card(i)), true) => (Some(*i), Vec::new()),
                (Some(Want::Shot(rows)), true) => (None, rows.clone()),
                _ => (None, Vec::new()),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every card the dish is given fires something: a payload alone, a
    /// card that changes the next bullet (Heave, Split) on the round's
    /// plain bullet.
    #[test]
    fn every_card_fires_a_shot() {
        for c in [Card::Blast, Card::Gas, Card::Germ, Card::Heave, Card::Split, Card::Tinder, Card::Torch, Card::Plain] {
            assert!(!rounds::casts(&load_of(c)).is_empty(), "{c:?}");
        }
        assert_eq!(load_of(Card::Blast), vec![Card::Blast]);
    }
}
