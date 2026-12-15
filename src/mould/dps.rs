//! **A gun's damage a second, estimated** (the owner, 2026-11-22 04:20Z:
//! "If there is a way to see a calculated/estimated dps of you gun, that
//! would be cool"), for the shop: what one soldier's gun and cards clear
//! of the slime a second if every bullet lands in it.
//!
//! **Damage** is the bullets' own unit (`bullets::DAMAGE`): the slime a hit
//! clears, by area, where the standard rifle's plain strike on the default
//! rules is 10. So the starting rifle, one shot a second, is 10 a second,
//! and a card or gun reads against it. What is counted, all of it read from
//! the rules the game fires with:
//! - each bullet's strike (`Rules::strike` x the bullet's `Ammo::reach`,
//!   cut at `squad::R_MAX` fine cells, x its set's share), its pellets
//!   (buckshot) and its gun's bullets a shot (the scattergun);
//! - a strike past the cap fires faster instead (`Game::strike_over`);
//! - its kill bursts (`rounds::bursts` with `kill`: Blast, Bomb), Wide and
//!   Scatter included, at each slime hit, and the plain bullet's pop with
//!   a modifier on it (`rounds::plain_bursts`: Wide, Scatter, Delay,
//!   Thick), less the part of it the strike already cleared;
//! - the hits it flies on through (`Card::Pierce`, the needle's), the
//!   pieces a split leaves (`Card::Split`, `Rules::split_n` at `split_r`),
//!   the casts fired beside it (`Card::Multicast`) and carried by it
//!   (`Card::Trigger`, `Expire`, let out where it hits);
//! - the gun's rate (`Gun::rate`) and the `Rate` cards.
//!
//! **Not counted**: misses (it is every shot landing), the cards that work
//! on the slime over time or by its rules (gas, germ, the Mind bullets,
//! readers, flare, torch, the trails, shoves), the controlled squad's
//! edge, and walkers killed by a hit's alarm or a fire. So it ranks guns
//! and the damage cards; the others say what they do in words, and the
//! shop shows their estimate unchanged rather than a guess.
use super::bullets::DAMAGE;
use super::guns::Gun;
use super::larder_world::Rules;
use super::rounds::{bursts, casts, cycle, plain_bursts, volley, Card, Cast, RoundRules};
use super::squad::R_MAX;
use super::turrets::{Turret, TurretKind};

/// The dish scale the game's planets run at (`larder-world`'s `scale=2`):
/// fine cells a dish cell, which sets where the strike cap bites.
pub const SCALE: f32 = 2.0;

/// Area of a circle of radius `r`, without the pi (it cancels).
fn area(r: f32) -> f32 {
    r * r
}

/// Shots a second as the game fires them: the gun's gap, cut by the `Rate`
/// cards and by a strike past the cap (`Game::strike_over`), at most one
/// shot a tick. Not snapped to whole ticks: from 12-01 the game dithers a
/// gap that is not whole ticks (`Game::dither_ticks`), so its mean is the
/// exact gap. From 11-22 to 12-01 both snapped, so two Rate cards on the
/// rifle were 15 / 8 = 1.875 a second, and a level of Faster trigger on a
/// short gap often bought nothing (the owner, 12-01).
fn fire_rate(gun: &Gun, rate_cards: f32, rules: &Rules) -> f32 {
    let over = (rules.strike * SCALE / R_MAX).max(1.0).powi(2);
    let every = gun.every() / (1.0 + rules.rate_card * rate_cards).max(0.01) / over;
    let tps = rules.tps.max(1) as f32;
    tps / (every * tps).max(1.0)
}

/// The estimate of one soldier firing `gun` (as armed: the run's upgrades
/// on it) with `cards` (the gun's, in firing order), under `rules` and
/// `rr` (the run's), in damage a second.
pub fn estimate(gun: &Gun, cards: &[Card], rules: &Rules, rr: &RoundRules) -> f32 {
    estimate_cal(gun, cards, rules, rr, Cal::NONE)
}

/// **Dials fitted in the game** (the owner's pick, 2026-12-01 22:15Z,
/// "Fitted formula plus a test fight"; `Reports/shop-dps-2026-12-01/`):
/// the formula above, with each of its parts scaled by what that part
/// was worth in the real game. Each dial is fitted on one card alone in
/// the gun lab's arena (6 soldiers, 30 s, 3 seeds), as kills a
/// soldier-second alive against the plain rifle's on the same seed, the
/// median of the three (a seed can run away: planet 3 walking in, Rate
/// was 2.3, 2.1 and 5.2 times the rifle).
///
/// Why: the bare formula assumes every shot lands in solid slime, so a
/// ring (Blast, Wide) counts as full and every pellet and extra shot as
/// fresh slime. In the game a Blast near the squad is held
/// (`Rounds::reaches_squad`), a wide ring is mostly bare ground, and the
/// next shot lands where the last one cleared: Blast read 5.8x the rifle
/// and killed 1x walking in, the scattergun read 2.4x and killed 1x.
/// Rejected: a table of what each card does alone, multiplied for a deck
/// (method B, 12-01): 25 times the runs and further off on combos
/// (median x1.73 against x1.37), as multiplying misses how cards overlap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cal {
    /// Shots a second count as (shots a second)^alpha.
    pub alpha: f32,
    /// A payload's kill ring past the strike (Blast, Bomb), times this.
    pub ring: f32,
    /// The plain bullet's pop (Wide, Scatter, Delay, Thick), times this.
    pub pop: f32,
    /// Each hit past the first (Pierce, a needle), times this.
    pub pierce: f32,
    /// Split pieces, times this.
    pub split: f32,
    /// Pellets and the gun's bullets a shot count as n^beta.
    pub beta: f32,
    /// A Bomb bullet's whole area, times this.
    pub bomb: f32,
}

impl Cal {
    /// The bare formula: every part counted whole.
    pub const NONE: Cal = Cal { alpha: 1.0, ring: 1.0, pop: 1.0, pierce: 1.0, split: 1.0, beta: 1.0, bomb: 1.0 };

    fn lerp(a: Cal, b: Cal, t: f32) -> Cal {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Cal { alpha: l(a.alpha, b.alpha), ring: l(a.ring, b.ring), pop: l(a.pop, b.pop), pierce: l(a.pierce, b.pierce), split: l(a.split, b.split), beta: l(a.beta, b.beta), bomb: l(a.bomb, b.bomb) }
    }
}

/// Which fight a number is for (the owner's pick, 12-01): the squad
/// standing and firing at slime in range (the gun lab's arena), or
/// walking straight into it (`arena=6:close`). The same gun differs
/// most on blasts: up close most of them are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fight {
    Stand,
    Close,
}

/// A gun's damage a second as the shop shows it: standing, and walking in
/// (None for a turret, which only stands).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dps {
    pub stand: f32,
    pub close: Option<f32>,
}

/// The dials as fitted, by planet: (planet, standing, walking in). The
/// planets between take a straight line between their neighbours; past
/// the last, its dials (planets 6 to 12 are not measured yet: a planet-7
/// fight takes a minute on the cloud's software GPU, so they wait for the
/// GTX 1070).
const FITS: [(u32, Cal, Cal); 3] = [
    (1, Cal { alpha: 0.819, ring: 0.895, pop: 0.630, pierce: 1.170, split: 0.748, beta: 0.338, bomb: 0.423 }, Cal { alpha: 1.190, ring: 0.159, pop: 1.085, pierce: 2.830, split: 1.455, beta: 0.404, bomb: 0.403 }),
    (3, Cal { alpha: 0.703, ring: 0.305, pop: 1.249, pierce: 0.714, split: 0.605, beta: 0.160, bomb: 0.237 }, Cal { alpha: 1.187, ring: 0.040, pop: 1.909, pierce: 0.998, split: 1.050, beta: 0.288, bomb: 0.101 }),
    (5, Cal { alpha: 0.866, ring: 0.908, pop: 1.625, pierce: 1.189, split: 0.708, beta: 0.402, bomb: 0.299 }, Cal { alpha: 1.164, ring: 0.218, pop: 2.091, pierce: 0.627, split: 1.089, beta: 0.550, bomb: 0.105 }),
];

/// The fitted dials for planet `depth` and `fight`.
pub fn dials(depth: u32, fight: Fight) -> Cal {
    let pick = |f: &(u32, Cal, Cal)| if fight == Fight::Stand { f.1 } else { f.2 };
    let d = depth as f32;
    for w in FITS.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if depth <= b.0 {
            let t = ((d - a.0 as f32) / (b.0 - a.0) as f32).clamp(0.0, 1.0);
            return Cal::lerp(pick(a), pick(b), t);
        }
    }
    pick(&FITS[FITS.len() - 1])
}

/// The shop's number: `estimate` with the dials fitted for planet `depth`
/// (the one the shop's picks are for) and `fight`.
pub fn fitted(gun: &Gun, cards: &[Card], rules: &Rules, rr: &RoundRules, depth: u32, fight: Fight) -> f32 {
    estimate_cal(gun, cards, rules, rr, dials(depth, fight))
}

/// Both of the shop's numbers for a soldier's gun.
pub fn fitted_pair(gun: &Gun, cards: &[Card], rules: &Rules, rr: &RoundRules, depth: u32) -> Dps {
    Dps { stand: fitted(gun, cards, rules, rr, depth, Fight::Stand), close: Some(fitted(gun, cards, rules, rr, depth, Fight::Close)) }
}

/// `estimate` with each part scaled by `cal`.
pub fn estimate_cal(gun: &Gun, cards: &[Card], rules: &Rules, rr: &RoundRules, cal: Cal) -> f32 {
    let sc = SCALE;
    // The unit: the default rules' plain strike, capped as the game caps it.
    let unit = area((Rules::default().strike * sc).min(R_MAX));
    let want = rules.strike * sc;
    let strike = want.min(R_MAX);
    let n = |k: Card| cards.iter().take(super::rounds::MAX_SLOTS).filter(|&&c| c == k).count() as f32;
    // Past the cap the area comes back as shots (`Game::strike_over`).
    let rate = fire_rate(gun, n(Card::Rate), rules).powf(cal.alpha);
    let per_shot = shot_area(strike, cards, rules, rr, cal);
    rate * (gun.shots.max(1) as f32).powf(cal.beta) * per_shot / unit * DAMAGE
}

/// The slime one shot of `cards` clears if every bullet lands, by area
/// (fine cells squared, without the pi), its strike `strike` fine cells
/// (a bullet's `Rules::strike`, a shell's blast, a spray spot's kill):
/// each bullet in turn's strikes, kill bursts, pieces and what it
/// carries, averaged over the cards' turn.
fn shot_area(strike: f32, cards: &[Card], rules: &Rules, rr: &RoundRules, cal: Cal) -> f32 {
    let sc = SCALE;
    let n = |k: Card| cards.iter().take(super::rounds::MAX_SLOTS).filter(|&&c| c == k).count() as f32;
    let pierce = n(Card::Pierce);
    let split = n(Card::Split) as i32;
    let all = casts(cards);
    // One bullet of cast `i`, landing: its strikes and kill bursts, and
    // what it carries out where it hits (`depth` stops a loop).
    #[allow(clippy::too_many_arguments)]
    fn bullet(i: usize, all: &[Cast], strike: f32, pierce: f32, split: i32, rules: &Rules, rr: &RoundRules, sc: f32, depth: usize, cal: Cal) -> f32 {
        let Some(c) = all.get(i) else { return 0.0 };
        let shape = c.ammo.set.shape();
        let r = (strike * c.ammo.reach()).min(R_MAX) * shape.r;
        let hits = 1.0 + cal.pierce * (pierce + shape.pierce as f32);
        let kill: f32 = if c.payload == Card::Plain {
            // The plain bullet's pop (`rounds::plain_bursts`, 2026-11-22):
            // on the hit, it is the strike's own disc again, so only what
            // a Wide pop reaches past the strike counts; scattered, its
            // bursts sit off the hit; delayed (Delay, Thick), the slime
            // has flowed back, so all of it counts.
            let pop: f32 = plain_bursts(c, (0.0, 0.0), r, rr, sc).iter().filter(|b| b.kill).map(|b| area(b.r * sc)).sum();
            cal.pop * if c.scatter || c.trigger.is_some() { pop } else { (pop - area(r)).max(0.0) }
        } else {
            // A payload's kill burst on the hit covers the strike's own
            // disc, so only the ring past it is new slime (the review
            // lane, 2026-11-22: Blast and Bomb read about a strike too
            // high a hit); a scattered burst sits off the hit and counts
            // whole.
            cal.ring
                * bursts(c, (0.0, 0.0), rr, sc, 30.0)
                    .iter()
                    .filter(|b| b.kill)
                    .map(|b| if b.at.0.hypot(b.at.1) < 1e-3 { (area(b.r * sc) - area(r)).max(0.0) } else { area(b.r * sc) })
                    .sum::<f32>()
        };
        // A needle lets a payload out at its first hit only and flies on
        // plain (`shots.rs`, `one_burst`); Pierce cards on another set
        // burst at every hit.
        let kill_hits = if c.ammo.set == super::bullets::Set::Needle && c.ammo.shell != super::bullets::Shell::Plain { 1.0 } else { hits };
        // The pieces a split bullet leaves at its last hit, a generation a
        // card, each `split_n` pieces at `split_r` of the radius.
        let mut pieces = 0.0;
        let (mut k, mut pr) = (1.0, r);
        for _ in 0..split {
            k *= rules.split_n.max(1) as f32;
            pr *= rules.split_r;
            pieces += k * area(pr);
        }
        let carried = if depth < 4 { c.child.map_or(0.0, |j| bullet(j as usize, all, strike, pierce, split, rules, rr, sc, depth + 1, cal)) } else { 0.0 };
        let bomb = if c.payload == Card::Bomb { cal.bomb } else { 1.0 };
        bomb * (shape.pellets.max(1) as f32).powf(cal.beta) * (hits * area(r) + kill_hits * kill + cal.split * pieces + carried)
    }
    let turn = cycle(&all);
    if turn.is_empty() {
        // No cast: the plain bullet.
        let plain = casts(&[Card::Plain]);
        bullet(0, &plain, strike, pierce, split, rules, rr, sc, 0, cal)
    } else {
        turn.iter().map(|&id| volley(&all, id as usize - 1).into_iter().map(|j| bullet(j, &all, strike, pierce, split, rules, rr, sc, 0, cal)).sum::<f32>()).sum::<f32>() / turn.len() as f32
    }
}

/// **A turret design's damage a second, estimated** (the review of
/// 2026-11-28: the shop's turret table had no DPS, so a turret could not be
/// weighed against a gun): one turret of design `t` firing `cards` (its
/// loadout's; none for a design not yet in one), in `estimate`'s unit and
/// on its terms, every shot landing. By its style, as `buildings.rs` fires
/// it:
/// - aimed (`TurretKind::Gun`): the rifle's bullet at `turret_every` over
///   its rate roll, its fan of `shots` bullets a pull;
/// - lobbed and the hunter: `shots` shells a volley, each a strike of the
///   style's blast times its blast roll (`fire_shells`), every
///   `mortar_every` (`hunter_every`) over its rate roll;
/// - sprayed: `shots` spots a sweep, each its cast struck at
///   `sprayer_plain` (`rounds::spray`), every `sprayer_every` over its rate.
///
/// Rate cards speed each style alike. Not counted, as for a gun: misses,
/// a shell's flight (slime that moved away), spots on bare ground, and
/// the cards that work over time. From 12-01 with the standing dials for
/// planet `depth` (`dials`): a turret stands and fires at what comes in
/// range, the fight the standing fit measured.
pub fn turret_estimate(t: &Turret, cards: &[Card], rules: &Rules, rr: &RoundRules, depth: u32) -> f32 {
    turret_estimate_cal(t, cards, rules, rr, dials(depth, Fight::Stand))
}

/// **A turret's two numbers, near and far** (the owner, 2026-12-12
/// 06:14Z: "the turret guns should be better to buy in the store. they
/// are almost always lower dps than the starter"). `turret_estimate`
/// counts a shot's struck area at a close target, so it read every
/// bought family but the Repeater and Flak under the Sentry the run
/// starts with, the Mortar at a quarter and the Sprayer at an eighth; in
/// the range box (each family's planet-1 average alone, still slime 10
/// and 30 cells off, two seeds, 20 s; `Reports/turret-dps-2026-12-12/`)
/// the lobbers, sprayers and hunters killed 5 to 14 times a Sentry at 30
/// cells and less than it at 10. So the shop shows both: each the
/// formula's number scaled by its family's measured kills against the
/// Sentry's near (`TURRET_FIT`) over the formula's own ratio, so cards
/// and rolls still move it as before and the Sentry's near is the old
/// number.
pub fn turret_pair(t: &Turret, cards: &[Card], rules: &Rules, rr: &RoundRules, depth: u32) -> Dps {
    let base = turret_estimate(t, cards, rules, rr, depth);
    let (near, far) = turret_fit(t.family);
    let (dr, drr) = (Rules::default(), RoundRules::default());
    let own = |f| turret_estimate(&Turret::average(f), &[], &dr, &drr, depth);
    let ratio = own(t.family) / own(super::turrets::Family::Sentry).max(1e-6);
    let k = 1.0 / ratio.max(1e-6);
    Dps { stand: base * near * k, close: Some(base * far * k) }
}

/// Each family's planet-1 average's kills a second in the range box,
/// over the Sentry's at 10 cells: (10 cells, 30 cells). Still slime
/// (`Spec::dummy`), the squad holding fire, two seeds, 20 s each, on the
/// software GPU, 2026-12-12 (`rangebox::probe_turret_families`, its
/// output in the report). The Sentry reaches 24 cells, so its 30 is the
/// body's near edge. The Picket and the Fan measured again after their
/// rates were lifted (12-12: Picket 0.45 to 1.0, Fan 1.5 to 2.0); the
/// Picket at 40 cells killed 3.0 a second to the Sentry's 0.25.
const TURRET_FIT: [(super::turrets::Family, f32, f32); 11] = {
    use super::turrets::Family::*;
    [
        (Sentry, 1.00, 0.29),
        (Repeater, 1.71, 0.70),
        (Picket, 1.00, 0.18),
        (Flak, 1.26, 0.49),
        (Mortar, 0.26, 1.98),
        (Bombard, 0.63, 4.03),
        (Howitzer, 0.34, 1.55),
        (Sprayer, 0.40, 1.40),
        (Fan, 1.15, 0.57),
        (Hunter, 0.46, 1.77),
        (Lancer, 0.23, 1.41),
    ]
};

fn turret_fit(f: super::turrets::Family) -> (f32, f32) {
    TURRET_FIT.iter().find(|x| x.0 == f).map_or((1.0, 0.29), |x| (x.1, x.2))
}

/// `turret_estimate` with each part scaled by `cal`.
fn turret_estimate_cal(t: &Turret, cards: &[Card], rules: &Rules, rr: &RoundRules, cal: Cal) -> f32 {
    let sc = SCALE;
    let b = &rules.build;
    let unit = area((Rules::default().strike * sc).min(R_MAX));
    let strike = match t.kind {
        TurretKind::Gun => rules.strike * sc,
        TurretKind::Lobber => b.mortar_blast * t.blast * sc,
        TurretKind::Hunter => b.hunter_blast * t.blast * sc,
        TurretKind::Sprayer => b.sprayer_plain * sc,
    };
    turret_rate(t, cards, rules).powf(cal.alpha) * (t.shots.max(1) as f32).powf(cal.beta) * shot_area(strike, cards, rules, rr, cal) / unit * DAMAGE
}

/// Shots (volleys, sweeps) a second of one turret of design `t` with
/// `cards`: its style's gap over its rate roll and the Rate cards,
/// dithered to whole ticks as the game fires it (`Game::dither_ticks`), so
/// the mean, at most one a tick.
pub fn turret_rate(t: &Turret, cards: &[Card], rules: &Rules) -> f32 {
    let b = &rules.build;
    let every = match t.kind {
        TurretKind::Gun => b.turret_every,
        TurretKind::Lobber => b.mortar_every,
        TurretKind::Hunter => b.hunter_every,
        TurretKind::Sprayer => b.sprayer_every,
    };
    let rate_cards = cards.iter().take(super::rounds::MAX_SLOTS).filter(|&&c| c == Card::Rate).count() as f32;
    let every = every / t.rate.max(0.01) / (1.0 + rules.rate_card * rate_cards).max(0.01);
    let tps = rules.tps.max(1) as f32;
    tps / (every * tps).max(1.0)
}

/// **The gun's stats as it fires with its cards** (the owner, 2026-11-22
/// 08:53Z: the shop was "supposed to make visual for speed range, etc",
/// not only DPS): what each card does to them is the shop's bars, a card
/// against the gun without it. The bullets' numbers are the mean over the
/// bullets the gun fires in turn (a card goes into every shot's average).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    /// Damage a shot (all its bullets, pellets, pierces, pieces and kill
    /// bursts), in `estimate`'s unit: the rifle's plain shot is 10.
    pub damage: f32,
    /// Shots a second, a soldier (`Rate` cards and past-the-cap strike in).
    pub rate: f32,
    /// How far a shot flies, dish cells (`Range` cards and the bullets').
    pub range: f32,
    /// How fast a bullet flies, dish cells a second.
    pub speed: f32,
    /// The spread at the target, dish cells (smaller is truer).
    pub spread: f32,
    /// The shop's numbers (`fitted_pair`): standing, and walking in.
    pub dps: Dps,
}

/// `Profile` of `gun` with `cards` for planet `depth`: the bars as
/// `estimate` reads them (a shot's damage is the slime it can reach), the
/// damage a second as fitted to the game (`fitted_pair`).
pub fn profile(gun: &Gun, cards: &[Card], rules: &Rules, rr: &RoundRules, depth: u32) -> Profile {
    let bare = estimate(gun, cards, rules, rr);
    let dps = fitted_pair(gun, cards, rules, rr, depth);
    let n = |k: Card| cards.iter().take(super::rounds::MAX_SLOTS).filter(|&&c| c == k).count() as f32;
    let rate = fire_rate(gun, n(Card::Rate), rules);
    // The bullets fired in turn, and those beside them (`volley`).
    let all = casts(cards);
    let fired: Vec<usize> = cycle(&all).iter().flat_map(|&id| volley(&all, id as usize - 1)).collect();
    let mean = |f: &dyn Fn(&Cast) -> f32| if fired.is_empty() { 1.0 } else { fired.iter().map(|&j| f(&all[j])).sum::<f32>() / fired.len() as f32 };
    Profile {
        damage: bare / rate,
        rate,
        range: gun.range * (1.0 + rules.range_card * n(Card::Range)) * mean(&|c| c.ammo.range()),
        speed: rules.bullet_speed * mean(&|c| c.ammo.speed()),
        spread: gun.spread * mean(&|c| c.ammo.spread()),
        dps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::bullets::{Ammo, Set, Shell};
    use crate::mould::guns::GunKind;

    #[test]
    #[ignore]
    fn print_numbers() {
        let rifle = GunKind::Rifle.average();
        for (name, cs) in [("rifle", vec![]), ("Rate", vec![Card::Rate]), ("Blast", vec![Card::Blast]), ("Bomb", vec![Card::Bomb]), ("Wide Blast", vec![Card::Wide, Card::Blast]), ("Pierce", vec![Card::Pierce]), ("Split", vec![Card::Split])] {
            println!("{name}: {:.1}", est(&rifle, &cs));
        }
        for k in [GunKind::Carbine, GunKind::Long, GunKind::Scatter] {
            let g = k.average();
            println!("{k:?}: {:.1} / Blast {:.1}", est(&g, &[]), est(&g, &[Card::Blast]));
        }
        let needle = |sh| Card::Ammo(Ammo { set: Set::Needle, ..Ammo::standard(sh) });
        println!("needle plain {:.1}, needle blast {:.1}", est(&rifle, &[needle(Shell::Plain)]), est(&rifle, &[needle(Shell::Blast)]));
    }

    #[test]
    fn a_needle_lets_its_payload_out_once() {
        // `shots.rs`, `one_burst`: three strikes but one blast; Pierce on
        // a standard blast bursts at both hits.
        let g = GunKind::Rifle.average();
        let blast = est(&g, &[Card::Blast]) - est(&g, &[]);
        let needle = |sh| Card::Ammo(Ammo { set: Set::Needle, ..Ammo::standard(sh) });
        let extra = est(&g, &[needle(Shell::Blast)]) - est(&g, &[needle(Shell::Plain)]);
        assert!((extra - blast).abs() < 0.05 * blast.max(1.0), "needle blast adds {extra}, a blast {blast}");
        let pierced = est(&g, &[Card::Pierce, Card::Blast]) - est(&g, &[Card::Pierce]);
        assert!((pierced - 2.0 * blast).abs() < 0.05 * blast.max(1.0), "pierced blast adds {pierced}");
    }

    /// **Near and far** (12-12): the Sentry's near is its old number; a
    /// Mortar reads under it near and far over it at range, as the range
    /// box measured; a Rate card still moves both.
    #[test]
    fn a_turret_reads_near_and_far_as_the_box_measured() {
        use super::super::turrets::Family;
        let (rules, rr) = (Rules::default(), RoundRules::default());
        let sentry = Turret::average(Family::Sentry);
        let s = turret_pair(&sentry, &[], &rules, &rr, 1);
        assert!((s.stand - turret_estimate(&sentry, &[], &rules, &rr, 1)).abs() < 1e-3);
        let m = turret_pair(&Turret::average(Family::Mortar), &[], &rules, &rr, 1);
        assert!(m.stand < s.stand && m.close.unwrap() > 4.0 * s.close.unwrap(), "mortar {m:?} sentry {s:?}");
        for f in Family::ALL {
            assert!(TURRET_FIT.iter().any(|x| x.0 == f), "{f:?} has a fit");
        }
        let fast = turret_pair(&sentry, &[Card::Rate], &rules, &rr, 1);
        assert!(fast.stand > s.stand && fast.close.unwrap() > s.close.unwrap());
    }

    /// A turret's estimate (the review of 11-28) on the gun's terms: the
    /// average Sentry, the rifle's plain bullet, is 10 a shot, one every
    /// `turret_every` in whole ticks; a Mortar's shell clears its
    /// wider strike's area; Rate cards speed every style.
    #[test]
    fn a_turret_reads_on_the_guns_scale() {
        let (rules, rr) = (Rules::default(), RoundRules::default());
        let sentry = Turret::average(super::super::turrets::Family::Sentry);
        let shot = turret_estimate_cal(&sentry, &[], &rules, &rr, Cal::NONE) / turret_rate(&sentry, &[], &rules);
        assert!((shot - DAMAGE).abs() < 0.01, "a Sentry's shot is the rifle's: {shot}");
        // One every `turret_every` on average, as the game dithers it.
        let want = 1.0 / rules.build.turret_every;
        assert!((turret_rate(&sentry, &[], &rules) - want).abs() < 1e-4, "{} a second, want {want}", turret_rate(&sentry, &[], &rules));
        let mortar = Turret::average(super::super::turrets::Family::Mortar);
        let shell = turret_estimate_cal(&mortar, &[], &rules, &rr, Cal::NONE) / turret_rate(&mortar, &[], &rules);
        // Its strike's area over the bullet's: 3 cells against 2.5 is 14.4.
        let want = DAMAGE * (rules.build.mortar_blast / rules.strike).powi(2);
        assert!(shell > DAMAGE && (shell - want).abs() < 0.01, "a shell is its strike's area: {shell}, want {want}");
        for t in [sentry, mortar] {
            assert!(turret_rate(&t, &[Card::Rate], &rules) > turret_rate(&t, &[], &rules), "{:?}", t.kind);
        }
    }

    /// Every level of Faster trigger (x0.85 a gap, `Run::armed_of`) reads
    /// faster, however short the gap (the owner, 12-01: on a carbine with
    /// a Rate card a level read "same", its 2.9 ticks rounded to 3).
    #[test]
    fn every_faster_trigger_level_reads_faster() {
        let (r, rr) = (Rules::default(), RoundRules::default());
        for g in [GunKind::Rifle.average(), GunKind::Carbine.average()] {
            for cards in [&[][..], &[Card::Rate][..], &[Card::Rate, Card::Rate][..]] {
                let mut last = 0.0;
                for l in 0..=4 {
                    let armed = Gun { rate: g.rate / 0.85f32.powi(l), ..g };
                    let p = profile(&armed, cards, &r, &rr, 1);
                    assert!(p.rate > last && p.dps.stand > 0.0, "{:?} {cards:?} level {l}: {} after {last}", g.kind, p.rate);
                    last = p.rate;
                }
            }
        }
    }

    fn est(gun: &Gun, cards: &[Card]) -> f32 {
        estimate(gun, cards, &Rules::default(), &RoundRules::default())
    }

    #[test]
    fn the_starting_rifle_is_ten() {
        let g = GunKind::Rifle.average();
        assert!((est(&g, &[]) - 10.0).abs() < 1e-3, "{}", est(&g, &[]));
        assert!((est(&g, &[Card::Plain]) - 10.0).abs() < 1e-3);
    }

    #[test]
    fn damage_cards_raise_it_and_others_leave_it() {
        let g = GunKind::Rifle.average();
        let base = est(&g, &[]);
        for c in [Card::Rate, Card::Pierce, Card::Split, Card::Blast] {
            assert!(est(&g, &[c]) > base * 1.2, "{c:?}: {}", est(&g, &[c]));
        }
        // A Bomb's kill (2.5 dish cells) sits inside the rifle's strike;
        // what it does is throw the slime round it, which is not counted
        // (the review lane, 2026-11-22). It never reads lower.
        assert!(est(&g, &[Card::Bomb]) >= base - 1e-3);
        for c in [Card::Quiet, Card::Range, Card::Seek, Card::Gas, Card::Flare] {
            assert!((est(&g, &[c]) - base).abs() < 1e-3, "{c:?}: {}", est(&g, &[c]));
        }
        // Wide works on a kill burst: a wide blast beats a blast.
        assert!(est(&g, &[Card::Wide, Card::Blast]) > est(&g, &[Card::Blast]));
        // And on the rifle's plain bullet (its pop, 2026-11-22), as do
        // Scatter, Delay and Thick.
        for c in [Card::Wide, Card::Scatter, Card::Delay, Card::Thick] {
            assert!(est(&g, &[c]) > base * 1.05, "{c:?} on the rifle: {}", est(&g, &[c]));
        }
    }

    #[test]
    fn faster_guns_and_more_bullets_read_higher() {
        assert!(est(&GunKind::Carbine.average(), &[]) > est(&GunKind::Rifle.average(), &[]));
        let mut one = GunKind::Scatter.average();
        let four = one;
        one.shots = 1;
        assert!((est(&four, &[]) - 4.0 * est(&one, &[])).abs() < 1e-3);
    }

    #[test]
    fn a_profile_moves_with_its_cards() {
        let g = GunKind::Rifle.average();
        let (r, rr) = (Rules::default(), RoundRules::default());
        let base = profile(&g, &[], &r, &rr, 1);
        assert!((base.damage - 10.0).abs() < 1e-3 && (base.rate - 1.0).abs() < 1e-3 && (base.range - 24.0).abs() < 1e-3);
        // A half-second gap is 7.5 ticks, fired as 7 or 8 (`Game::dither_ticks`):
        // 2 a second on average (1.875 while gaps were rounded, to 12-01).
        assert!((profile(&g, &[Card::Rate], &r, &rr, 1).rate - 2.0).abs() < 1e-3);
        assert!(profile(&g, &[Card::Range], &r, &rr, 1).range > base.range * 1.5);
        assert!(profile(&g, &[Card::Blast], &r, &rr, 1).damage > base.damage * 2.0);
        assert!((profile(&g, &[Card::Rate], &r, &rr, 1).damage - base.damage).abs() < 1e-3, "Rate fires faster, not harder");
    }

    /// The shop's numbers are fitted so the starting rifle stays 10 on
    /// every planet in both fights: every dial scales a part the plain
    /// rifle does not have, or a one (one shot a second, one bullet).
    #[test]
    fn the_fitted_rifle_is_ten_everywhere() {
        let g = GunKind::Rifle.average();
        let (r, rr) = (Rules::default(), RoundRules::default());
        for depth in 1..=crate::mould::run::PLANETS {
            let d = fitted_pair(&g, &[], &r, &rr, depth);
            assert!((d.stand - 10.0).abs() < 1e-3 && (d.close.unwrap() - 10.0).abs() < 1e-3, "planet {depth}: {d:?}");
        }
    }

    /// A Blast near the squad is held (`Rounds::reaches_squad`), so
    /// walking in it is worth less than standing off, on every planet:
    /// the reason the shop shows two numbers.
    #[test]
    fn a_blast_reads_lower_walking_in() {
        let g = GunKind::Rifle.average();
        let (r, rr) = (Rules::default(), RoundRules::default());
        for depth in 1..=crate::mould::run::PLANETS {
            let d = fitted_pair(&g, &[Card::Blast], &r, &rr, depth);
            assert!(d.close.unwrap() < 0.8 * d.stand, "planet {depth}: {d:?}");
        }
    }

    /// **What the game measured on planet 1** (2026-12-01, the gun lab's
    /// arena, 6 soldiers, 30 s, seeds 1 to 3; `Reports/shop-dps-2026-12-01/`):
    /// each card alone, and the scattergun bare, as kills a soldier-second
    /// alive against the plain rifle's on the same seed, standing and
    /// walking in, the median of the three. The shop's fitted number for
    /// each is within a quarter
    /// of it. If a change to the formula breaks this, refit the dials
    /// (`raw/fit.py` there) rather than widen it.
    #[test]
    #[allow(clippy::approx_constant)] // Split walking in measured 3.14, not pi
    fn the_fit_matches_the_game_on_planet_one() {
        let (r, rr) = (Rules::default(), RoundRules::default());
        let rifle = GunKind::Rifle.average();
        let scatter = GunKind::Scatter.average();
        let measured: [(&str, &Gun, &[Card], f32, f32); 8] = [
            ("Rate", &rifle, &[Card::Rate], 1.76, 2.28),
            ("Blast", &rifle, &[Card::Blast], 5.26, 1.76),
            ("Wide", &rifle, &[Card::Wide], 1.51, 1.57),
            ("Scatter", &rifle, &[Card::Scatter], 1.31, 1.78),
            ("Pierce", &rifle, &[Card::Pierce], 2.17, 3.83),
            ("Split", &rifle, &[Card::Split], 2.10, 3.14),
            ("Bomb", &rifle, &[Card::Bomb], 0.42, 0.40),
            ("scattergun", &scatter, &[], 1.05, 0.95),
        ];
        for (name, gun, cards, stand, close) in measured {
            for (fight, want) in [(Fight::Stand, stand), (Fight::Close, close)] {
                let got = fitted(gun, cards, &r, &rr, 1, fight) / fitted(&rifle, &[], &r, &rr, 1, fight);
                assert!(got < want * 1.25 && got > want / 1.25, "{name} {fight:?}: the shop says {got:.2} the rifle, the game {want:.2}");
            }
        }
    }

    #[test]
    fn heavier_shots_past_the_cap_still_count() {
        let g = GunKind::Rifle.average();
        let mut r = Rules::default();
        let base = estimate(&g, &[], &r, &RoundRules::default());
        r.strike *= 1.2f32.powi(4);
        assert!(estimate(&g, &[], &r, &RoundRules::default()) > base * 1.5);
    }
}
