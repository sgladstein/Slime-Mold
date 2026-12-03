//! **The shop's hidden test fight** (the owner's pick, 2026-12-01 22:15Z,
//! "Fitted formula plus a test fight"; the doc "Shop DPS: how it is worked
//! out, and other ways", https://claude.ai/artifact/U3xcmpqWtAMrRVZYS3snk1):
//! while the shop is open, the gun its slots show fights short rounds in
//! the gun range's box (`rangebox::offscreen_box`), drawn nowhere, against
//! the next planet's slime at that planet's toughness. What the box's
//! tally counts (`FightTally`) fills in under the fitted DPS: kills as a
//! range over the tries, blasts held (`Rounds::held_own`) and the squad's
//! health lost. Measured, never worked out, so it catches what the
//! formula misses: how cards overlap, a blast held near the squad, a
//! slime that bites back.
//!
//! Two boxes, standing and walking in as the shop's two numbers are: a
//! Lump 20 cells out (one body on its food: raw damage) and a Charge (the
//! slime pours at the squad: control and health lost). Each is tried on
//! `TRIES` seeds, `SECS` game seconds, a squad of `SQUAD`. Why short and
//! few: the prototype (12-01, 96 games) found three 20 s seeds as close to
//! the game as the fitted formula on kills, and one seed off by up to
//! x1.9 from map luck; the box takes the map out.
//!
//! The work is stepped a few milliseconds a frame (`BUDGET`), the gun as
//! it is first, then a card being tried on, so the shop never stalls; a
//! finished gun is kept (`KEEP`), so trying a card again shows at once.
use super::rangebox::offscreen_box;
use super::{wgpu, App};
use slime_mould::mould::larder::End;
use slime_mould::mould::range_box::{Preset, Spec};
use slime_mould::mould::run::Run;
use slime_mould::world::start::{TestFight, TestRow};
use std::time::{Duration, Instant};

/// Game seconds a try.
pub(super) const SECS: f32 = 20.0;
/// Seeds a box.
pub(super) const TRIES: u64 = 2;
/// Soldiers on the line (the range's default squad).
pub(super) const SQUAD: u32 = 3;
/// The standing Lump's distance from the line, dish cells: in the rifle's
/// reach (24), where the squad stands and fires (`Spec::walk` off). The
/// range's own boxes start their slime at the far end from 12-03; this
/// fight keeps the box its numbers were measured in.
const STAND_AT: f32 = 20.0;
/// The boxes, standing then walking in.
const PRESETS: [Preset; 2] = [Preset::Lump, Preset::Charge];
/// Wall time a frame the shop gives the fights (at least one step).
const BUDGET: Duration = Duration::from_millis(4);
/// Finished guns kept.
const KEEP: usize = 8;
/// Seconds in the best window (`Try::peak`).
const PEAK: usize = 3;

/// One try's result.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Try {
    pub kills: u64,
    pub fired: u32,
    pub held: u32,
    /// Soldiers' health lost, in soldiers.
    pub hurt: f32,
    /// Game seconds it ran: `SECS`, or less when the squad killed the
    /// whole box (`cleared`) or was wiped (not cleared).
    pub secs: f32,
    pub cleared: bool,
    /// Kills a second over its best `PEAK` seconds.
    pub peak: f32,
    /// Kills a soldier-second alive from the first shot
    /// (`FightTally::per_soldier`): the gun range's DPS is a gun's against
    /// the plain rifle's in the same box.
    pub per_soldier: f32,
}

impl Try {
    /// Kills a second: the measure that does not stop at the box's
    /// slime (a Lump is about 1,200 walkers, a Charge 1,600; a good gun
    /// clears either well inside 20 s, so kills alone read alike).
    pub(super) fn rate(&self) -> f32 {
        self.kills as f32 / self.secs.max(0.5)
    }
}

/// The fights of one gun: its run, the boxes, what is done.
pub(super) struct Fights {
    pub key: u64,
    run: Run,
    pub specs: Vec<Spec>,
    pub done: Vec<Try>,
    cur: Option<App>,
    pub failed: Option<String>,
}

/// What the fights depend on: the planet ahead, the upgrades, the gun as
/// armed and its cards.
pub(super) fn key_of(r: &Run) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{}|{:?}|{:?}|{:?}|{:?}|{:?}", r.depth, r.owned, r.armed_of(r.editing), r.gun(), r.relics, r.route).hash(&mut h);
    h.finish()
}

/// The boxes for run `r`'s planet ahead.
pub(super) fn specs_for(r: &Run) -> Vec<Spec> {
    let tier = r.level().tier;
    let curve = r.curve();
    PRESETS
        .iter()
        .flat_map(|&preset| (1..=TRIES).map(move |seed| Spec { tier, preset, dist: STAND_AT, squad: SQUAD, walk: false, curve, seed, ..Spec::default() }))
        .collect()
}

impl Fights {
    pub(super) fn new(r: &Run) -> Fights {
        // The box plays no planet (`Run::range`: no twist, bosses or
        // origin); its slime is the planet's through the box's tier and
        // curve. The gun, cards and upgrades are the run's.
        let mut run = r.clone();
        run.range = true;
        run.field = false;
        Fights { key: key_of(r), specs: specs_for(r), run, done: Vec::new(), cur: None, failed: None }
    }

    /// Fights of `run` (as it is: a range run) in the boxes `specs`, under
    /// `key`: the gun range's plain rifle measured in the player's box
    /// (`rangebox::Rifle`).
    pub(super) fn boxes(run: Run, specs: Vec<Spec>, key: u64) -> Fights {
        Fights { key, specs, run, done: Vec::new(), cur: None, failed: None }
    }

    pub(super) fn finished(&self) -> bool {
        self.failed.is_some() || self.done.len() >= self.specs.len()
    }

    /// Steps the fights for at most `budget` of wall time (one step at
    /// least); true when a try finished.
    pub(super) fn work(&mut self, gpu: &(wgpu::Device, wgpu::Queue), budget: Duration) -> bool {
        if self.finished() {
            return false;
        }
        let t0 = Instant::now();
        if self.cur.is_none() {
            let spec = self.specs[self.done.len()];
            match offscreen_box(spec, &self.run, &gpu.0, &gpu.1) {
                Ok(app) => self.cur = Some(app),
                Err(e) => {
                    self.failed = Some(e);
                    return true;
                }
            }
            // Building the box is this frame's share.
            if t0.elapsed() >= budget {
                return false;
            }
        }
        let app = self.cur.as_mut().unwrap();
        loop {
            app.step_box(1);
            let (Some(g), Some(rb)) = (app.game.as_ref(), app.range_box.as_ref()) else {
                self.failed = Some("the test box has no game".into());
                self.cur = None;
                return true;
            };
            let t = &rb.tally;
            // Game seconds the box's tally has watched, its fraction too
            // (a box cleared mid-second): the clock the range's Trial
            // keeps. 12-02: was `g.time() - g.landed / tps`, which took
            // the landing off twice (`Game::time` counts from it already):
            // every try ran past its 20 s by the box's warm-up and a quick
            // clear read 0 s (the 12-01 batch's `secs`, so its `rate`;
            // `peak`, from the tally's seconds, was right).
            let since = t.secs;
            if since >= SECS || g.end.is_some() {
                let hp = g.rules.hp.max(1e-3);
                // The best `PEAK` seconds running (the tally's whole seconds).
                let k: Vec<f32> = t.seconds.iter().map(|x| x.total() as f32).collect();
                let w = PEAK.min(k.len()).max(1);
                let peak = k.windows(w).map(|x| x.iter().sum::<f32>() / w as f32).fold(0.0, f32::max);
                self.done.push(Try { kills: t.total(), fired: t.fired(), held: t.held, hurt: t.hp_lost / hp, secs: since.clamp(0.5, SECS), cleared: matches!(g.end, Some(End::MouldWiped(_))), peak, per_soldier: t.per_soldier() });
                self.cur = None;
                return true;
            }
            if t0.elapsed() >= budget {
                return false;
            }
        }
    }

    /// Runs every try to its end (the films and `testfight=`).
    pub(super) fn finish(&mut self, gpu: &(wgpu::Device, wgpu::Queue)) {
        while !self.finished() {
            self.work(gpu, Duration::from_secs(3600));
        }
    }

    /// The rows the shop shows: per box, kills low to high over its tries,
    /// blasts held of shots, health lost (mean); the tries done of all.
    pub(super) fn view(&self) -> TestFight {
        let rows = PRESETS
            .iter()
            .enumerate()
            .map(|(b, p)| {
                let tries: Vec<Try> = self.done.iter().enumerate().filter(|(i, _)| i / TRIES as usize == b).map(|(_, t)| *t).collect();
                let n = tries.len().max(1) as f32;
                TestRow {
                    name: if *p == Preset::Lump { "Standing".into() } else { "Charged".into() },
                    tries: tries.len() as u32,
                    kills: (tries.iter().map(|t| t.kills).min().unwrap_or(0), tries.iter().map(|t| t.kills).max().unwrap_or(0)),
                    rate: if tries.is_empty() { (0.0, 0.0) } else { (tries.iter().map(Try::rate).fold(f32::INFINITY, f32::min), tries.iter().map(Try::rate).fold(0.0, f32::max)) },
                    cleared: tries.iter().filter(|t| t.cleared).count() as u32,
                    clear: {
                        let c = tries.iter().filter(|t| t.cleared).map(|t| t.secs);
                        let lo = c.clone().fold(f32::INFINITY, f32::min);
                        if lo.is_finite() { (lo, c.fold(0.0, f32::max)) } else { (0.0, 0.0) }
                    },
                    held: tries.iter().map(|t| t.held).sum(),
                    fired: tries.iter().map(|t| t.fired).sum(),
                    hurt: tries.iter().map(|t| t.hurt).sum::<f32>() / n,
                }
            })
            .collect();
        TestFight { rows, done: self.done.len() as u32, of: self.specs.len() as u32, failed: self.failed.is_some(), secs: SECS, squad: SQUAD }
    }
}

impl App {
    /// The shop's test fights run to their ends at once, for a still
    /// (`LARDER_TESTFIGHT=1` on a `menu=shop...` film).
    pub(super) fn test_fight_finish(&mut self) {
        for _ in 0..10_000 {
            self.test_fight_frame();
            if self.test_fights.iter().all(Fights::finished) {
                self.test_fight_frame();
                return;
            }
        }
    }

    /// Once a frame on the shop: the gun the slots show, and the gun as it
    /// is while a card is tried on, get their test fights, the first
    /// unfinished stepped for `BUDGET`; their results go on the shop page.
    pub(super) fn test_fight_frame(&mut self) {
        let Some(gpu) = self.gpu.clone() else { return };
        let shop_open = self.menu.as_ref().is_some_and(|m| m.page == slime_mould::world::start::Page::Shop && m.shop.is_some());
        let Some(real) = self.run.as_ref().filter(|r| shop_open && !r.range && !r.endless && !r.over && !r.field) else { return };
        let shown = self.trial.as_ref().map_or(real, |t| t.run());
        let keys = [key_of(shown), key_of(real)];
        for (i, r) in [shown, real].into_iter().enumerate() {
            if !self.test_fights.iter().any(|f| f.key == keys[i]) {
                self.test_fights.insert(0, Fights::new(r));
            }
        }
        // Drop the oldest finished beyond `KEEP`, and any unfinished that
        // is no longer shown.
        self.test_fights.retain(|f| f.finished() || keys.contains(&f.key));
        while self.test_fights.len() > KEEP {
            match self.test_fights.iter().rposition(|f| !keys.contains(&f.key)) {
                Some(i) => _ = self.test_fights.remove(i),
                None => break,
            }
        }
        // The gun as it is first (the shelf measures against it), then the
        // gun with the card on.
        for k in [keys[1], keys[0]] {
            if let Some(f) = self.test_fights.iter_mut().find(|f| f.key == k && !f.finished()) {
                f.work(&gpu, BUDGET);
                break;
            }
        }
        let view = |k: u64| self.test_fights.iter().find(|f| f.key == k).map(Fights::view);
        let (test, was) = (view(keys[0]), if keys[0] != keys[1] { view(keys[1]) } else { None });
        if let Some(shop) = self.menu.as_mut().and_then(|m| m.shop.as_mut()) {
            shop.test = test;
            shop.test_was = was;
        }
    }
}

/// `testfight=DEPTH:SEED` with `gun=KIND` and `deck=CARDS` (12-01): the
/// shop's test fight of the gun lab's run (`runbot::lab_run`), a line a
/// try (`testfight ...`) and one for the gun (`testfight-gun ...`) with
/// the shop's fitted numbers beside it, so the two can be set side by
/// side (`Reports/shop-dps-2026-12-01/`).
pub(super) fn print(depth: u32, seed: u64, kind: &str, deck: &str, gpu: &(wgpu::Device, wgpu::Queue)) -> Result<(), String> {
    use slime_mould::mould::larder_world::Rules;
    use slime_mould::mould::rounds::RoundRules;
    let r = super::runbot::lab_run(depth, seed, kind, deck)?;
    let mut f = Fights::new(&r);
    let t0 = Instant::now();
    f.finish(gpu);
    if let Some(e) = &f.failed {
        return Err(e.clone());
    }
    let head = format!("depth={depth} seed={seed} gun={kind} deck={deck}");
    for (spec, t) in f.specs.iter().zip(&f.done) {
        println!("testfight {head} box={} kills={} rate={:.1} peak={:.1} fired={} held={} hurt={:.2} secs={:.1} cleared={}", spec.words(), t.kills, t.rate(), t.peak, t.fired, t.held, t.hurt, t.secs, u8::from(t.cleared));
    }
    let gun = r.armed_of(r.editing).unwrap_or_else(|| r.rack());
    let mut rules = Rules::default();
    r.rules(&mut rules);
    let rr = RoundRules { budget: r.budget(), ..RoundRules::default() };
    let d = slime_mould::mould::dps::fitted_pair(&gun, &r.gun(), &rules, &rr, r.depth);
    let v = f.view();
    let row = |i: usize| v.rows.get(i).map_or(String::new(), |x| format!("{:.1}-{:.1}/s kills={}-{} cleared={} held={}/{} hurt={:.2}", x.rate.0, x.rate.1, x.kills.0, x.kills.1, x.cleared, x.held, x.fired, x.hurt));
    println!("testfight-gun {head} standing={} charged={} est={:.1}/{:.1} wall={:.1}", row(0), row(1), d.stand, d.close.unwrap_or(0.0), t0.elapsed().as_secs_f32());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shop's test fight of the starting rifle on planet 1 runs its
    /// four tries to their ends, kills slime in each and loses next to no
    /// health on the standing box; a run with a Blast in the gun is a new
    /// fight (a new key). Skips with no GPU (CI); the cloud's software
    /// Vulkan runs it (about 25 s).
    #[test]
    fn the_test_fight_runs_its_tries_and_counts_kills() {
        let Some(gpu) = super::super::bench::gpu() else { return };
        let r = super::super::runbot::lab_run(1, 1, "rifle", "none").unwrap();
        let blast = super::super::runbot::lab_run(1, 1, "rifle", "blast").unwrap();
        assert_ne!(key_of(&r), key_of(&blast), "a card in the gun is another fight");
        let mut f = Fights::new(&r);
        f.finish(&gpu);
        assert!(f.failed.is_none(), "{:?}", f.failed);
        assert_eq!(f.done.len(), PRESETS.len() * TRIES as usize);
        for t in &f.done {
            assert!(t.kills > 0 && t.fired > 0 && t.rate() > 0.0 && t.peak >= t.rate() * 0.9, "{t:?}");
        }
        let v = f.view();
        assert_eq!((v.done, v.of, v.rows.len()), (4, 4, 2));
        assert!(v.rows[0].hurt < 0.5, "the standing box barely bites: {:?}", v.rows[0]);
        for r in &v.rows {
            assert!(r.cleared == 0 || (r.clear.0 > 0.0 && r.clear.0 <= r.clear.1 && r.clear.1 <= SECS), "{r:?}");
        }
    }
}
