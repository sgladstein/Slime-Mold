//! **Living card art** (the owner, 2026-12-01 20:57Z: "Lets add ... living
//! card art"; the shop-explains design's idea 6, take A of the mock-ups,
//! `Reports/field-notes-2026-12-01/`): the shop card under the cursor
//! shows, in place of its icon, a small live dish of the next planet's
//! slime with a squad firing that card into it.
//!
//! The dish is a world of its own, `MAP` map cells (48 x 24 dish cells),
//! built once a shop visit for the planet ahead: its tier's keys over the
//! run's slime, its biome's plants, one crystal under the slime and a
//! squad with the run's gun at the left. It grows `SETTLE` game seconds
//! alone, and that moment is saved (`Game::save`); each card the cursor
//! comes to starts from it, loaded with that card (and a plain bullet
//! after a card that changes the next bullet), and plays `LOOP` seconds
//! before it starts again. Its own `View` draws it at `LIVE_W` x `LIVE_H`
//! into rows below the stills sheet (`CanvasPass::live_target`), which
//! `Canvas::live` draws as any still is.
//!
//! The view draws the world only (no marks): the slime, the plants, fire,
//! gas, craters and wounds, so the picture is what the card does to the
//! slime, not the squad. Only the hovered card plays; nothing runs when
//! no card is hovered, and the dish is dropped when the shop closes.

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
    /// The dish place it draws into (`canvas::live_at`): 0 the live
    /// picture, else a still being made for a card not hovered, taken
    /// once the cards have played `TELL` (then `still_done`).
    pub(super) slot: u32,
    pub(super) still_done: bool,
}

/// Game seconds into a card's loop that its still is taken: the films'
/// most telling moment (Blast's craters, Gas's cloud, Torch's fire).
const TELL: f32 = 3.0;
/// How many times faster than real time a still is made.
const FAST: f32 = 4.0;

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
        Ok(CardDish { game: Some(game), view, _ground: ground, cam, saved, cards: None, played: 0.0, owed: 0.0, of: (r.seed, r.depth), drawn: false, slot: 0, still_done: false })
    }

    /// Plays `cards` live (None: nothing) from the saved start; the same
    /// cards play on (a still being made of them turns live).
    pub(super) fn show(&mut self, cards: Option<Vec<Card>>) {
        if cards == self.cards && self.slot == 0 {
            return;
        }
        let same = cards == self.cards;
        self.slot = 0;
        self.cards = cards;
        self.drawn = false;
        if self.cards.is_some() && !same {
            self.restart();
        }
    }

    /// Makes a still of `cards` in dish place `slot` (at `FAST` times real
    /// time, taken at `TELL`).
    pub(super) fn capture(&mut self, cards: Vec<Card>, slot: u32) {
        if self.cards.as_ref() == Some(&cards) && self.slot == slot {
            return;
        }
        (self.cards, self.slot, self.still_done, self.drawn) = (Some(cards), slot, false, false);
        self.restart();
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
        let still = self.slot > 0;
        if still && self.played >= TELL {
            return;
        }
        if self.played >= LOOP {
            self.restart();
        }
        let Some(g) = self.game.as_mut() else { return };
        let step = g.rules.frame_ticks.max(1) as f32 / g.rules.tps as f32;
        let (pace, most) = if still { (FAST, 2.0 * FAST) } else { (1.0, 3.0) };
        self.owed = (self.owed + dt * pace).min(most * step);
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
    /// canvas's live rows: every frame when live, once at `TELL` for a
    /// still.
    pub(super) fn record(&mut self, enc: &mut wgpu::CommandEncoder, cp: &CanvasPass) {
        if self.cards.is_none() || self.game.is_none() || (self.slot > 0 && (self.still_done || self.played < TELL)) {
            return;
        }
        let Some(target) = cp.live_target(self.slot) else { return };
        self.record_to(enc, target);
        self.drawn = true;
        self.still_done = self.slot > 0;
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

/// What the dish is asked to play: a hand card, or a fused shot of the
/// gun row (its rows).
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
    /// plays the shop card or fused shot under the cursor live; with
    /// nothing under it, it makes a still of each hand card in turn
    /// (`TELL` in, `FAST` times real time), which the cards then show for
    /// their icons. Built when the shop first shows cards, dropped once
    /// it closes.
    pub(super) fn card_dish_frame(&mut self) {
        let Some(m) = self.menu.as_mut() else {
            self.card_dish = None;
            return;
        };
        if m.page != slime_mould::world::start::Page::Shop || m.shop.is_none() {
            (m.live_card, m.live_shot, m.card_stills) = (None, Vec::new(), Vec::new());
            self.card_dish = None;
            self.dish_want = None;
            self.dish_stills.clear();
            return;
        }
        let want = if !m.hot_shot.is_empty() { Some(Want::Shot(m.hot_shot.clone())) } else { m.hot_card.map(Want::Card) };
        let hand = m.hand_rows.clone();
        // The hand's cards by name, to tell when it changed (a buy or a
        // reroll) and its cards must be read again.
        let names: Vec<String> = m.shop.as_ref().map_or_else(Vec::new, |s| hand.iter().filter_map(|&i| s.rows.get(i).map(|r| r.name.clone())).collect());
        let ranging = self.ranging();
        // The shop's rows are the trial's when a card is tried on
        // (`shop_with` builds them from its copy), else the run's.
        let Some(real) = (if ranging { self.range.as_ref() } else { self.run.as_ref() }) else { return };
        let r = self.trial.as_ref().map_or(real, |t| &t.run);
        let of = (r.seed, r.depth);
        if self.card_dish.as_ref().is_some_and(|d| d.of != of) {
            self.card_dish = None;
            self.dish_stills.clear();
        }
        // Each shop row's card, read again when the hand changed or the
        // cursor came to something new.
        if names != self.dish_names || want != self.dish_want {
            self.dish_cards = r.shop().into_iter().map(|row| if let slime_mould::mould::run::Face::Card(c) = row.face { Some(c) } else { None }).collect();
            self.dish_names = names;
        }
        let card_of = |i: usize, cards: &[Option<Card>]| cards.get(i).copied().flatten();
        let hand_cards: Vec<(usize, Card)> = hand.iter().filter_map(|&i| card_of(i, &self.dish_cards).map(|c| (i, c))).collect();
        let wanted: Option<Vec<Card>> = match &want {
            Some(Want::Card(i)) => card_of(*i, &self.dish_cards).map(load_of),
            Some(Want::Shot(rows)) => {
                let v: Vec<Card> = rows.iter().filter_map(|&i| card_of(i, &self.dish_cards)).collect();
                (!v.is_empty()).then(|| load_shot(v))
            }
            None => None,
        };
        self.dish_want = want.clone();
        if self.card_dish.is_none() && !self.dish_failed && (wanted.is_some() || !hand_cards.is_empty()) {
            if let Some((device, queue)) = self.gpu.as_ref() {
                match CardDish::new(device, queue, r) {
                    Ok(d) => self.card_dish = Some(d),
                    Err(e) => {
                        eprintln!("larder-world: the card dish was not built ({e}); the cards keep their icons");
                        self.dish_failed = true;
                    }
                }
            }
        }
        let Some(d) = self.card_dish.as_mut() else { return };
        // A still just taken is kept.
        if d.slot > 0 && d.still_done {
            if let Some(c) = d.cards.as_ref().and_then(|v| v.first().copied()) {
                if !self.dish_stills.iter().any(|x| x.0 == c) {
                    self.dish_stills.push((c, d.slot));
                }
            }
        }
        match wanted {
            Some(cards) => d.show(Some(cards)),
            None => {
                // The next hand card with no still, in a free place.
                let next = hand_cards.iter().find(|(_, c)| !self.dish_stills.iter().any(|x| x.0 == *c));
                let free = (1..slime_mould::world::canvas::NOTE_SLOT).find(|s| !self.dish_stills.iter().any(|x| x.1 == *s));
                match (next, free) {
                    (Some(&(_, c)), Some(slot)) => {
                        if !(d.slot == slot && d.cards.as_ref().and_then(|v| v.first()) == Some(&c)) {
                            d.capture(load_of(c), slot);
                        }
                    }
                    _ => d.show(None),
                }
            }
        }
        let live = d.slot == 0 && d.cards.is_some() && d.drawn;
        if let Some(m) = self.menu.as_mut() {
            (m.live_card, m.live_shot) = match (&want, live) {
                (Some(Want::Card(i)), true) => (Some(*i), Vec::new()),
                (Some(Want::Shot(rows)), true) => (None, rows.clone()),
                _ => (None, Vec::new()),
            };
            m.card_stills = hand_cards.iter().filter_map(|&(i, c)| self.dish_stills.iter().find(|x| x.0 == c).map(|x| (i, x.1))).collect();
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
