//! **The strategy league** (2026-11-19, the thread "Build a smarter bot
//! that explores strategies"): plays the strategy bot (`strat.rs`) with
//! one plan, with no window, and prints one `league` line a planet of
//! `key=value` pairs a census reads (`scripts/league.py` runs many).
//!
//! - `league=DEPTH:SEED[:SECS] plan=PLAN`: run SEED's planet DEPTH. The
//!   planets before it are taken as won with two stars each and their
//!   points spent by the plan's shop (`shop`), so every plan meets the
//!   planet with what its own shop would have bought; the gun lab
//!   (`runbot::gun_lab`, the gun-building thread) lands the same way with
//!   the run bot's shop. SECS caps the game time (0: the planet's clock
//!   and a minute, as the run bot).
//! - `league=run:SEED[:TO[:SECS[:PIP]]] plan=PLAN`: a whole run from planet
//!   1 to TO (3) or a loss, shopping by the plan between planets. PIP
//!   (`safe`, `fair`, `hard`, 2026-11-28) is the star-map fork it takes at
//!   each step (`pick_pip`); without it, Fair, as before.
//!
//! - `save_at=T1/T2 saves=DIR` on either job saves the game at those
//!   seconds; `branch=FILE alts=A;B reps=K horizon=H` plays alternatives
//!   from a save (`league/saves.rs`, 2026-11-30).
//! - `decided=SHARE:SECS` (training runs only, off by default): a game
//!   whose slime has stayed at or below SHARE of its peak for SECS game
//!   seconds, with no live heart and a soldier standing, ends there and
//!   reads `how=decided ended=decided won=1` (`play`). A run job stops at
//!   such a planet, as at any planet not won.
//!
//! A plan that starts `util:` is the utility bot's weights (`utility.rs`)
//! with its own `shop` and `cards`; any other is the strategy bot's.
//!
//! **A plan by planet** (2026-11-20): plans joined by `|` are played one a
//! planet, the last for every planet after (`stage`), and the shop before
//! a planet spends by that planet's plan. On today's game the plans that
//! win planet 3 (build at home first) won 9 of 66 planet 2 games and the
//! rush that wins planet 2 lost planet 3 more often, so a run needs both:
//! `rush,aim=6|rush,aim=6|econ,go=4,aim=6`.
//!
//! The game's steps are the window's (`App::step`, then `App::settle`), as
//! the run bot's, so what the league plays is what the window plays.

use super::strat::{self, Plan};
use super::*;
use slime_mould::mould::bullets::Shell;
use slime_mould::mould::campaign::Cause;
use slime_mould::mould::guns::{Gun, GunKind};
use slime_mould::mould::rounds::Card;
use slime_mould::mould::route::{self, Pip};
use slime_mould::mould::run::{self, Pick, ITEMS};
use slime_mould::mould::turrets::TurretKind;
use slime_mould::mould::larder_world::QUICK;

pub(super) mod saves;

thread_local! {
    /// `decided=SHARE:SECS` (2026-11-30, training only, off by default):
    /// end a league game the squad has as good as won (`play`).
    static DECIDED: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

/// Reads `decided=SHARE:SECS` (`play`): SHARE of the slime's peak, held
/// SECS game seconds.
pub(super) fn set_decided(v: &str) -> Result<(), String> {
    let (a, b) = v.split_once(':').ok_or("decided=SHARE:SECS, such as decided=0.01:30")?;
    let share: f32 = a.parse().map_err(|_| format!("decided=: SHARE a number (got {a})"))?;
    let hold: f32 = b.parse().map_err(|_| format!("decided=: SECS a number (got {b})"))?;
    if !(0.0..1.0).contains(&share) || hold.is_nan() || hold < 0.0 {
        return Err(format!("decided=: SHARE in 0..1 and SECS 0 or more (got {v})"));
    }
    DECIDED.set(Some((share, hold)));
    Ok(())
}

/// The unlocks a plan may build with, as `Run::has` keys.
const UNLOCKS: [&str; 9] = ["walls", "turret", "mortar", "sprayer", "hunter", "blast", "mine", "cord", "gas"];

/// Spends the run's points by the plan: the cards it wants (`want`), the
/// card the planet ahead asks for (`cards` 1 or 2), then the plan's items,
/// one level of each a pass, then (`cards` 2) any card on offer that fits
/// the gun. Returns what it bought.
pub(super) fn shop(r: &mut Run, p: &Plan) -> Vec<String> {
    let mut bought = Vec::new();
    // Cards the plan wants (`Plan::want`), in its order, before anything
    // else: set on the shelf as if offered (`shelf`, the default), or
    // bought only from what the run offers.
    // The coming slime's counter shell first (`Plan::counter`): bare, so
    // any set of that shell the run offers, else the shelf's; then into
    // the gun's first slot, the card there to the bag if it must
    // (`Pick::Move`), since a counter bought for an earlier slime fills
    // the slots otherwise (step 7 seed 1: Torch, Bomb and Germ bought, the
    // gun fired Rate+Split+Range+Torch with the Germ in the bag).
    // The Grudge (11-30, the bot thread's films of steps 10 and 11): no
    // counter in `run::bring_shell`, so the bot kept step 7's Germ in its
    // first slot, which the Grudge resists, and 73-98% of its hits were
    // shrugged off by scar until the squad was wiped (1:54, 2:19). Fire
    // burns the scar off (`GRUDGE_KEYS`' scar_burn), so the bot brings a
    // Torch.
    use slime_mould::mould::tiers::Tier;
    let tier = r.level().tier;
    let shell = run::bring_shell(tier).or((tier == Tier::Grudge).then_some(Shell::Torch));
    if let Some(sh) = shell.filter(|_| p.counter > 1 || p.counter == 1 && matches!(tier, Tier::Sporer | Tier::Grudge)) {
        buy_wants(r, &[sh.key().to_string()], p.shelf, &mut bought);
        r.edit(0);
        // A cheap gun's budget may not take it beside the rest (step 7
        // seed 2, carbine@0.90): then the last other card goes to the bag
        // until it fits.
        let is = |c: Card| matches!(c, Card::Ammo(a) if a.shell == sh) || c == sh.card();
        while let Some(i) = r.cards.iter().position(|&(c, on)| !on && is(c)).filter(|_| !r.cards.iter().any(|&(c, on)| on && is(c))) {
            if r.pick(Pick::Move(i, 0)) {
                break;
            }
            let Some(j) = r.cards.iter().rposition(|&(c, on)| on && !is(c)) else { break };
            if !r.pick(Pick::Card(j)) {
                break;
            }
        }
    }
    buy_wants(r, &p.want, p.shelf, &mut bought);
    // A gun body (`Plan::gun`), then the holding groups' cards for it.
    if buy_gun(r, p, &mut bought) || (p.arm == 1 && r.edit(strat::GROUPS)) {
        buy_wants(r, &p.want2, p.shelf, &mut bought);
        r.edit(0);
    }
    // Rolled turret designs (2026-11-28, plan step 3): no bot had bought
    // one since turrets were sold like guns (#876), so the curve's turrets
    // were all plain. Before the turrets' cards, so they go on the design
    // the bot builds.
    buy_designs(r, p, &mut bought);
    // The turrets' cards (`Plan::tcards`), in their loadout: the turrets
    // first if the plan's items buy them, or the items would spend the
    // points before the cards had turrets to go on.
    if !p.tcards.is_empty() && !r.has("turret") && p.shop.iter().any(|k| k == "turret") {
        if let Some(i) = ITEMS.iter().position(|it| it.key == "turret") {
            if r.pick(Pick::Item(i)) {
                bought.push("turret".to_string());
            }
        }
    }
    // Into the first quick-build loadout's turret (2026-11-27).
    if !p.tcards.is_empty() && r.quick_design(0).is_some_and(|q| r.edit(q.1)) {
        buy_wants(r, &p.tcards, p.shelf, &mut bought);
        r.edit(0);
    }
    if p.cards >= 1 {
        if let Some(c) = run::bring(r.level().tier) {
            if let Some(i) = r.offers.iter().position(|&o| o == c) {
                if r.pick(Pick::Offer(i)) {
                    bought.push(card_key(c));
                }
            }
        }
    }
    // A deck with fire in it (Torch or Tinder) buys Fireproof among the
    // plan's items, after its first (11-24, Direction, from Squad: the
    // default list never bought it, so the fire plans in the curve burned
    // their own squads as no player would).
    let fire = r.cards.iter().any(|&(c, _)| matches!(c, Card::Torch | Card::Tinder) || matches!(c, Card::Ammo(a) if a.shell == Shell::Torch));
    let mut keys = p.shop.clone();
    if fire && !keys.iter().any(|k| k == "fireproof") {
        keys.insert(keys.len().min(1), "fireproof".to_string());
    }
    // The turret bodies the plan places (`Plan::mortars`, `sprayers`,
    // `hunters`), first, with each unlock before it (11-24): a hunter
    // needs a sprayer's unlock, a sprayer a mortar's, a mortar a turret's.
    let chain = [("turret", p.mortars + p.sprayers + p.hunters), ("mortar", p.mortars + p.sprayers + p.hunters), ("sprayer", p.sprayers + p.hunters), ("hunter", p.hunters)];
    let mut at = 0;
    for (key, n) in chain {
        if n > 0 {
            keys.retain(|k| k != key);
            keys.insert(at, key.to_string());
            at += 1;
        }
    }
    // The Dozer's planet (step 12) brings burrowing Sappers: a crater on
    // a buried one's path shakes it up small and spent (Slime fights'
    // #1454), and the squad's device throws blasts (`strat::tools`), so
    // the unlock is bought before the plan's items (12-26, Direction's
    // step 12 ask: on 12 Fair the Sapper rising among the squad is what
    // wipes it, 24 soldiers to 11 in one second on seed 2).
    // The Sleeper's front (step 9, Slime fights' #1457/#1458) gathers on a
    // ring past the guns before it charges; a blast on the gathering
    // thins the mass that lets it go, so its charge comes later and
    // smaller (`strat::tools`).
    if matches!(r.level().tier, Tier::Dozer | Tier::Sleeper) && !keys.iter().any(|k| k == "blast") {
        keys.insert(0, "blast".to_string());
    }
    buy_body(r, p, &mut bought);
    loop {
        let mut any = false;
        for key in &keys {
            let Some(i) = ITEMS.iter().position(|it| it.key == key) else { continue };
            if r.pick(Pick::Item(i)) {
                bought.push(ITEMS[i].key.to_string());
                any = true;
            }
        }
        if !any {
            break;
        }
    }
    if p.cards >= 2 {
        let mut i = 0;
        while i < r.offers.len() {
            let c = r.offers[i];
            if run::card_price(c) <= r.points && r.fits(c) && r.pick(Pick::Offer(i)) {
                bought.push(card_key(c));
                continue;
            }
            i += 1;
        }
    }
    reorder(r, &p.order);
    bought
}

/// The turret kinds plan `p` places, in the order their quick-build
/// slots are kept: the plain turret first (`Plan::turrets`), so the
/// turrets' cards (`tcards`) go on its design (`Run::quick_design(0)`).
fn placed_kinds(p: &Plan) -> Vec<TurretKind> {
    [(TurretKind::Gun, p.turrets), (TurretKind::Lobber, p.mortars), (TurretKind::Sprayer, p.sprayers), (TurretKind::Hunter, p.hunters)].into_iter().filter(|&(_, n)| n > 0).map(|(k, _)| k).collect()
}

/// A design worth its price over the best one owned of its kind: a tenth
/// stronger (`design_power`), so a run does not pay for a roll that is
/// about the same.
const DESIGN_BETTER: f32 = 1.1;

/// **A design's strength in its own numbers** (11-28, the independent
/// review: `Turret::value` is each roll over its own family's average, so
/// a Flak and a Sentry of the same grade scored alike and the bot swapped
/// families blindly): the geometric mean of its reach, its fire (shots a
/// second: rate times shots a pull, times a shell's strike for the lobbed
/// and picky styles) and its card rack against the plain Sentry's (3
/// slots, a budget of 6), times `OVER_VALUE` if it fires over walls. The
/// plain Sentry is 1; an average Flak 1.10, Repeater 1.13, Picket 0.92.
/// Compared only within a style (`buy_designs` buys by kind).
pub(super) fn design_power(t: &slime_mould::mould::turrets::Turret) -> f32 {
    use slime_mould::mould::turrets::OVER_VALUE;
    let strike = if matches!(t.kind, TurretKind::Lobber | TurretKind::Hunter) { t.blast } else { 1.0 };
    let fire = t.rate * t.shots as f32 * strike;
    let parts = [t.range, fire, t.slots as f32 / 3.0, t.budget as f32 / 6.0];
    let g = (parts.iter().map(|p| p.max(1e-3).ln()).sum::<f32>() / parts.len() as f32).exp();
    g * if t.over && t.kind.rolls_over() { OVER_VALUE } else { 1.0 }
}

/// **Rolled turret designs** (owner 2026-11-27 21:36Z: turrets are rolled
/// designs sold in the shop like guns; plan of 11-27, step 3): for each
/// kind plan `p` places (`placed_kinds`), the strongest design of it on
/// offer (`Run::turret_offers`, `Pick::Turret`), when the run can pay and
/// it beats the best owned of that kind by `DESIGN_BETTER` (or none is
/// owned). A better design goes into the loadout that already builds its
/// kind (`Pick::CarryTurret`), so the cards there stay on it; then the
/// quick-build slots (`Run::quick`, `Cmd::Place`) hold the best design of
/// each placed kind, in `placed_kinds` order, while there is room.
fn buy_designs(r: &mut Run, p: &Plan, bought: &mut Vec<String>) {
    let kinds = placed_kinds(p);
    if kinds.is_empty() {
        return;
    }
    // The loadout holding design `t`.
    let holder = |r: &Run, t: usize| (1..r.loadouts.len()).find(|&l| r.loadouts[l].turret == Some(t));
    // The best owned design of `kind` with a loadout, and that loadout.
    let best = |r: &Run, kind: TurretKind| -> Option<(f32, usize)> {
        (0..r.turrets.len()).filter(|&t| r.turrets[t].kind == kind).filter_map(|t| holder(r, t).map(|l| (design_power(&r.turrets[t]), l))).max_by(|a, b| a.0.total_cmp(&b.0))
    };
    for &kind in &kinds {
        let pick = r.turret_offers.iter().enumerate().filter(|(_, t)| t.kind == kind && t.price() <= r.points).max_by(|a, b| design_power(a.1).total_cmp(&design_power(b.1))).map(|(i, t)| (i, *t));
        let Some((i, t)) = pick else { continue };
        let had = best(r, kind);
        if had.is_some_and(|(v, _)| design_power(&t) < v * DESIGN_BETTER) {
            continue;
        }
        if !r.pick(Pick::Turret(i)) {
            continue;
        }
        bought.push(format!("design.{}", t.word()));
        let new = r.turrets.len() - 1;
        // Into the loadout that builds its kind, so its cards stay on.
        // (The quick slots are set below.)
        if let Some((_, l)) = had {
            if r.edit(l) {
                r.pick(Pick::CarryTurret(new));
            }
            r.edit(0);
        }
    }
    // The quick slots: the best of each placed kind, in `placed_kinds`
    // order, so slot 0 is the plain turret's when the plan places one
    // (the turrets' cards go there). Each holds a design, as
    // `Run::toggle_quick` asks.
    let want: Vec<usize> = kinds.iter().filter_map(|&k| best(r, k).map(|b| b.1)).take(QUICK).collect();
    if !want.is_empty() {
        r.quick = want;
    }
}

/// A device body (`Plan::body`): the best-rolled of its kind on offer,
/// once, when the points allow; then the devices carry the squads' cards
/// if they carried none (`Pick::DevicesUse` on loadout 1), so the body's
/// cards are the gun's.
fn buy_body(r: &mut Run, p: &Plan, bought: &mut Vec<String>) {
    let Some(want) = p.body.as_deref() else { return };
    let Some(kind) = slime_mould::mould::bodies::BodyKind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(want)) else { return };
    if r.body_of(kind).is_some() {
        return;
    }
    let Some(i) = (0..r.body_offers.len()).filter(|&i| r.body_offers[i].kind == kind && r.body_offers[i].price() <= r.points).max_by(|&a, &b| r.body_offers[a].grade().total_cmp(&r.body_offers[b].grade())) else { return };
    let b = r.body_offers[i];
    if r.pick(Pick::Body(i)) {
        bought.push(format!("body.{}@{:.2}", want, b.grade()));
        if r.device_loadout.is_none() {
            r.edit(0);
            r.pick(Pick::DevicesUse);
        }
    }
}

/// The squads' gun's cards in the order named (`Plan::order`): each named
/// card in the gun moves to the next slot from the first.
fn reorder(r: &mut Run, order: &[String]) {
    r.edit(0);
    let mut slot = 0;
    for name in order {
        let Some(c) = want_card(name, r.depth) else { continue };
        let shell = (!name.contains('.')).then(|| Shell::ALL.into_iter().find(|s| s.card() == c)).flatten();
        let same = |o: Card| card_key(o) == card_key(c) || matches!((o, shell), (Card::Ammo(a), Some(s)) if a.shell == s);
        // The first such card in the gun past the slots already set.
        let mut seen = 0;
        let at = r.cards.iter().position(|&(x, on)| {
            seen += usize::from(on);
            on && seen > slot && same(x)
        });
        if at.is_some_and(|i| r.pick(Pick::Move(i, slot))) {
            slot += 1;
        }
    }
}

/// Buys the cards named in `want` into the loadout shown (see `shop`).
fn buy_wants(r: &mut Run, want: &[String], shelf: bool, bought: &mut Vec<String>) {
    for name in want {
        let Some(c) = want_card(name, r.depth) else { continue };
        // A payload named bare (`torch`) is any bullet of that shell, in
        // whatever set it rolled: off the shelf it takes the shop's own (the
        // shop before the Sprawler and the Trunk puts a Torch first,
        // `run::bring_shell`, and the planet's card says to bring one).
        let shell = (!name.contains('.')).then(|| Shell::ALL.into_iter().find(|s| s.card() == c)).flatten();
        let same = |o: Card| card_key(o) == card_key(c) || matches!((o, shell), (Card::Ammo(a), Some(s)) if a.shell == s);
        if r.cards.iter().any(|&(x, _)| same(x)) {
            continue;
        }
        if !shelf {
            if let Some(i) = r.offers.iter().position(|&o| same(o)) {
                let o = r.offers[i];
                if r.pick(Pick::Offer(i)) {
                    bought.push(card_key(o));
                }
            }
            continue;
        }
        r.offers.push(c);
        let i = r.offers.len() - 1;
        if r.pick(Pick::Offer(i)) {
            bought.push(card_key(c));
        } else {
            r.offers.pop();
        }
    }
}

/// Buys the plan's gun (`Plan::gun`) once, into the main squad's loadout
/// (`arm=0`) or the holding groups' (`arm=1`, `strat::GROUPS`, made if
/// missing). With the shelf, a kind not on offer is rolled for this shop
/// as if offered (as `Run::restock` rolls one). Returns true if it bought
/// one for the groups, whose loadout is then shown (`shop` buys `want2`
/// into it and shows the first again).
fn buy_gun(r: &mut Run, p: &Plan, bought: &mut Vec<String>) -> bool {
    let Some(want) = p.gun.as_deref() else { return false };
    // Bought once: the run starts with one gun, and only this buys more.
    if r.guns.len() > 1 {
        return false;
    }
    let kind = GunKind::parse(want);
    if let Some(k) = kind.filter(|&k| p.shelf && !r.gun_offers.iter().any(|g| g.kind == k)) {
        r.gun_offers.push(Gun::roll_kind(k, r.seed ^ 0x5348_454C_4647, r.depth));
    }
    let Some(i) = (0..r.gun_offers.len()).filter(|&i| kind.is_none_or(|k| r.gun_offers[i].kind == k)).max_by(|&a, &b| r.gun_offers[a].grade.total_cmp(&r.gun_offers[b].grade)) else { return false };
    let g = r.gun_offers[i];
    if run::gun_price(&g) > r.points {
        return false;
    }
    let groups = p.arm == 1;
    if groups {
        while r.loadouts.len() <= strat::GROUPS && r.pick(Pick::NewLoadout) {}
        r.edit(strat::GROUPS);
    } else {
        r.edit(0);
    }
    if !r.pick(Pick::Gun(i)) {
        r.edit(0);
        return false;
    }
    bought.push(format!("gun.{}@{:.2}", g.kind.key(), g.grade));
    // Cards the new gun had no room for went to the bag; any that fit go
    // back in, in their order.
    let mut k = 0;
    while k < r.cards.len() {
        if !r.cards[k].1 && r.fits(r.cards[k].0) {
            r.pick(Pick::Card(k));
        }
        k += 1;
    }
    groups
}

/// A wanted card by name; a payload may name its set after a dot
/// (`blast.needle`): that shell's bullet as a shop at `depth` rolls it on
/// average. The gun lab's `runbot::lab_deck` (on the gun-building thread's
/// branch, 11-19) reads its decks the same way; the gun lab found Needle
/// Blast the best single card for damage, +9k to +14k slime against plain
/// bullets on planets 1, 3 and 4. One of the two goes once both land.
fn want_card(w: &str, depth: u32) -> Option<slime_mould::mould::rounds::Card> {
    use slime_mould::mould::bullets::{Ammo, Set, Shell, COST_POWER, DAMAGE, DEPTH_DAMAGE, DEPTH_DAMAGE_MAX};
    use slime_mould::mould::rounds::Card;
    let Some((shell, set)) = w.split_once('.') else { return Card::from_name(w) };
    let shell = Shell::ALL.into_iter().find(|p| p.key() == shell)?;
    let set = Set::parse(set)?;
    let l = set.lean();
    let h = |x: f32| (x * 100.0).round() as u16;
    let d = (1.0 + DEPTH_DAMAGE * (depth.max(1) - 1) as f32).min(DEPTH_DAMAGE_MAX);
    let mut a = Ammo { shell, set, depth: depth.clamp(1, 255) as u8, damage: (DAMAGE * l.damage * d * 10.0).round() as u16, speed: h(l.speed), range: h(l.range), spread: h(l.spread), cost: 0, lasts: 100 };
    a.cost = (shell.base() as f32 * a.grade().powf(COST_POWER)).round().clamp(1.0, 255.0) as u8;
    Some(Card::Ammo(a))
}

/// A card as one word for the league's line: its name, or a bullet's
/// shell and set (`blast.needle`), as `want` takes them.
fn card_key(c: slime_mould::mould::rounds::Card) -> String {
    match c {
        slime_mould::mould::rounds::Card::Ammo(a) => format!("{}.{}", a.shell.key(), a.set.key()),
        c => format!("{c:?}"),
    }
}

/// The hand that plays plan `spec` on this run, with the unlocks the run
/// owns (`own`): `util:...` as given, else `strat:...`.
fn hand_for(spec: &str, r: &Run) -> String {
    let own: Vec<&str> = UNLOCKS.into_iter().filter(|k| r.has(k)).collect();
    let hand = if spec.starts_with("util:") { spec.to_string() } else { format!("strat:{spec}") };
    format!("{hand},own={}", own.join("/"))
}

/// The shop policy of plan `spec` (`util:` weights carry one too).
fn shop_plan(spec: &str) -> Result<Plan, String> {
    match spec.strip_prefix("util:") {
        Some(w) => Ok(super::utility::Weights::parse(w)?.plan),
        None => Plan::parse(spec),
    }
}

/// The window's two pictures of a league game (`LARDER_FILM`): the whole
/// map, then a near view centred on the controlled squad at `zoom`, as
/// `headless`'s `look=` saves them.
fn film_frame(app: &mut App, device: &wgpu::Device, queue: &wgpu::Queue, dir: &str, name: &str, zoom: f32) -> Result<(), String> {
    let g = app.game.as_ref().unwrap();
    let centre = g.active.and_then(|q| g.middle(q)).or_else(|| g.live_squads().first().and_then(|&q| g.middle(q))).unwrap_or(g.larder);
    app.prepare();
    for tag in ["all", "near"] {
        let z = if tag == "all" { app.camera.fit() } else { zoom };
        app.camera.zoom_to(z, app.camera.to_screen(app.camera.centre()));
        app.camera.centre_on(if tag == "all" { (app.camera.world.0 / 2.0, app.camera.world.1 / 2.0) } else { centre });
        app.prepare();
        let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("league film") });
        view.record(&mut enc, &app.camera, None);
        cp.record(&mut enc, &view.out, view.stride);
        queue.submit([enc.finish()]);
        let path = format!("{dir}/{name}-{tag}.png");
        view.picture().save(&path).map_err(|e| format!("{path}: {e}"))?;
        eprintln!("film {path}");
    }
    Ok(())
}

/// **A league game filmed as clips** (`LARDER_CLIP=DIR`, 2026-12-14, the
/// Look lane's films of every slime for the holiday notes): every game
/// step from `LARDER_CLIP_FROM` to `LARDER_CLIP_TO` (game seconds since
/// the landing) draws the near view on the squad at each of
/// `LARDER_CLIP_ZOOMS` (default 6,12) and streams it into an `ffmpeg`
/// per zoom (rawvideo on stdin, 15 fps, so the clip plays in game time),
/// `DIR/league-STEP-SEED-zZ.mp4`. Stills (`LARDER_FILM`) cost a PNG a
/// picture and miss the motion a look is judged by.
struct Clip {
    zooms: Vec<f32>,
    from: f32,
    to: f32,
    pipes: Vec<std::process::Child>,
}

impl Clip {
    fn new(dir: &str, name: &str, size: (u32, u32)) -> Result<Option<Clip>, String> {
        if dir.is_empty() {
            return Ok(None);
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
        let env = |k: &str| std::env::var(k).ok();
        let zooms: Vec<f32> = env("LARDER_CLIP_ZOOMS").unwrap_or("6,12".into()).split(',').filter_map(|z| z.trim().parse().ok()).collect();
        let from = env("LARDER_CLIP_FROM").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let to = env("LARDER_CLIP_TO").and_then(|v| v.parse().ok()).unwrap_or(f32::MAX);
        let mut pipes = Vec::new();
        for z in &zooms {
            let out = format!("{dir}/{name}-z{z}.mp4");
            let child = std::process::Command::new("ffmpeg")
                .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", size.0, size.1), "-r", "15", "-i", "-"])
                .args(["-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p", &out])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| format!("ffmpeg: {e}"))?;
            pipes.push(child);
        }
        Ok(Some(Clip { zooms, from, to, pipes }))
    }

    fn frame(&mut self, app: &mut App, device: &wgpu::Device, queue: &wgpu::Queue, t: f32) -> Result<(), String> {
        use std::io::Write;
        if t < self.from || t > self.to {
            return Ok(());
        }
        let g = app.game.as_ref().unwrap();
        // `LARDER_CLIP_CENTRE=X,Y` holds the camera on a world point (the
        // play log's `at=` units) instead of following the squad.
        let fixed = std::env::var("LARDER_CLIP_CENTRE").ok().and_then(|v| {
            let w: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            (w.len() == 2).then(|| (w[0], w[1]))
        });
        let centre = fixed.unwrap_or_else(|| g.active.and_then(|q| g.middle(q)).or_else(|| g.live_squads().first().and_then(|&q| g.middle(q))).unwrap_or(g.larder));
        for (i, &z) in self.zooms.iter().enumerate() {
            app.camera.zoom_to(z, app.camera.to_screen(app.camera.centre()));
            app.camera.centre_on(centre);
            app.prepare();
            let (view, cp) = (app.view.as_ref().unwrap(), app.canvas_pass.as_mut().unwrap());
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("league clip") });
            view.record(&mut enc, &app.camera, None);
            cp.record(&mut enc, &view.out, view.stride);
            queue.submit([enc.finish()]);
            let img = view.picture();
            self.pipes[i].stdin.as_mut().unwrap().write_all(img.as_raw()).map_err(|e| format!("ffmpeg pipe: {e}"))?;
        }
        Ok(())
    }

    fn finish(self) {
        for mut c in self.pipes {
            drop(c.stdin.take());
            let _ = c.wait();
        }
    }
}

/// One planet played: the `league` line's numbers. The window's planet 1
/// test (`the_window_plays_planet_1_with_the_run_bot`) reads it too.
pub(super) struct Played {
    pub how: &'static str,
    pub stars: u8,
    pub secs: f32,
    pub line: String,
    /// Shop points from starfall and boss cores (`Game::starfall`).
    pub found: u32,
}

/// The window's arguments for the run's current planet, as a league game
/// lands it.
/// Appends `text` to the league game's play log (`LARDER_PLAYLOG`).
fn plog_append(path: &str, text: &str) -> Result<(), String> {
    use std::io::Write;
    std::fs::OpenOptions::new().append(true).open(path).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| format!("{path}: {e}"))
}

fn planet_args(base: &Args, r: &Run) -> Args {
    let l = r.level();
    let mut args = base.clone();
    args.seed = l.seed;
    args.walkers = run_walkers(l.walkers * base.size());
    args.run = Some(r.clone());
    args.squads = true;
    args.map = None;
    args.mission = None;
    args
}

/// The bot's moves in a league game, a frame at a time: the plan's turn
/// once a game second (the tools pass, then the hand), and between turns
/// the volley and the kiting (`strat::between`). Shared by `play` and the
/// branches from a save (`saves::branch`), so a branch plays as the game
/// it was saved from.
struct Driver {
    hand: String,
    tool_plan: Option<Plan>,
    aim_hz: f32,
    kite: f32,
    mop: u32,
    standoff: f32,
    tick_hz: f32,
    /// The last game second a turn was played, and the tick of the next
    /// move between turns.
    last_sec: u64,
    next_aim: u64,
}

impl Driver {
    fn new(spec: &str, r: &Run) -> Result<Driver, String> {
        let hand = hand_for(spec, r);
        let pl = shop_plan(spec)?;
        // The tools pass needs the run's unlocks (`own`), which the hand's
        // spec carries and the shop plan does not.
        let tool_plan = hand.strip_prefix("strat:").map(Plan::parse).transpose()?.filter(|p| p.mines > 0 || p.blast > 0 || p.owns("blast"));
        let (aim_hz, kite, mop, standoff) = (pl.aim, pl.kite, pl.mop, pl.standoff);
        // Between turns: at the aim rate, or five times a second to kite.
        // (`fallkite` kites while the plan falls back.)
        let tick_hz = if kite > 0.0 || pl.fallkite > 0.0 { aim_hz.max(5.0) } else { aim_hz };
        Ok(Driver { hand, tool_plan, aim_hz, kite, mop, standoff, tick_hz, last_sec: u64::MAX, next_aim: 0 })
    }

    /// This frame's moves; true when a turn was played (a new second).
    fn moves(&mut self, g: &mut Game<GpuWorld>) -> bool {
        let sec = g.world.ticks() / g.rules.tps as u64;
        if sec != self.last_sec {
            self.last_sec = sec;
            if let Some(tp) = &self.tool_plan {
                strat::tools(g, tp);
            }
            hands::plan(g, &self.hand);
            true
        } else {
            if self.tick_hz > 1.0 && g.world.ticks() >= self.next_aim {
                // Between turns the volley follows the slime (`Plan::aim`) and
                // the squad keeps its distance (`Plan::kite`).
                self.next_aim = g.world.ticks() + (g.rules.tps as f32 / self.tick_hz).round().max(1.0) as u64;
                strat::between(g, self.aim_hz > 1.0, self.kite, self.mop, self.standoff);
            }
            false
        }
    }
}

/// Plays the run's current planet with plan `spec` to its verdict or
/// `secs` game seconds (0: its clock and a minute).
pub(super) fn play(base: &Args, r: &Run, spec: &str, secs: f32, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Played, String> {
    let l = r.level();
    let args = planet_args(base, r);
    let mut drv = Driver::new(spec, r)?;
    // The holding groups' own gun, if the run has one (`Plan::arm`).
    strat::arm_groups(r);
    // The moments to save for branching (`save_at=`, `saves.rs`), latest
    // first.
    let mut save_at = saves::wanted();
    // The rolling saves for disaster rewinds (`rewind=`, `saves.rs`).
    let mut rewind = saves::Rewind::new();
    // The look-ahead bot (`ahead=`, `saves.rs`): the command line's, else
    // the planet's plan stage's (`Plan::ahead`).
    let mut ahead = saves::Ahead::new().or_else(|| shop_plan(spec).ok().filter(|p| !p.ahead.is_empty()).and_then(|p| saves::Ahead::of_plan(&p.ahead)));
    // **A league game filmed** (11-28, the bot thread: the bare look= start
    // lands with none of a run's upgrades, so it shows nothing of the game
    // a league job plays): `LARDER_FILM=DIR` with `LARDER_FILM_AT=5,30,60`
    // (game seconds since the landing) saves the window's two pictures at
    // each, as `look=` does: the whole map and a near view on the squad
    // (`LARDER_FILM_ZOOM`, default 6), named `league-STEP-SEED-SSSs-all.png`.
    let film = std::env::var("LARDER_FILM").ok();
    let mut film_at: Vec<f32> = std::env::var("LARDER_FILM_AT").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    film_at.sort_by(|a, b| b.total_cmp(a));
    let film_zoom: f32 = std::env::var("LARDER_FILM_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(6.0);
    let clip_dir = std::env::var("LARDER_CLIP").unwrap_or_default();
    let screen = if film.is_some() || !clip_dir.is_empty() { (1280, 800) } else { (320, 200) };
    if let Some(dir) = &film {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    }
    // Nothing shows a league game's picture unless it is filmed, so its
    // engine skips the drawing's passes (12-01, the performance thread:
    // the game plays the same, `gpu::set_no_draw`).
    slime_mould::gpu::set_no_draw(film.is_none() && clip_dir.is_empty());
    let mut app = offscreen(args, screen, device, queue)?;
    let mut clip = Clip::new(&clip_dir, &format!("league-{}-{}", r.depth, l.seed), screen)?;
    // **A league game's play log** (12-09, the slime-fight roadmap's phase
    // 0): `LARDER_PLAYLOG=DIR` writes the play log the window writes for a
    // round (`mould::playlog`: head, a second's lines, the end), as
    // `league-STEP-SEED.txt`, so `research/fun/fight_readout.py` reads a
    // bot game as it reads the owner's.
    let mut plog = match std::env::var("LARDER_PLAYLOG").ok() {
        Some(dir) => {
            use slime_mould::mould::playlog::Playlog;
            std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
            let path = format!("{dir}/league-{}-{}.txt", r.depth, l.seed);
            let extra = [("build", slime_mould::build::build().word()), ("mode", "squads".to_string()), ("planet", r.depth.to_string()), ("tier", l.tier.name().to_string()), ("bot", spec.replace(' ', "_"))];
            std::fs::write(&path, Playlog::head(&app.name, l.seed, &extra)).map_err(|e| format!("{path}: {e}"))?;
            Some((path, Playlog::default(), 0u64))
        }
        None => None,
    };
    let g = app.game.as_ref().ok_or("no game")?;
    let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
    let limit = if secs > 0.0 { secs } else { g.rules.cap + 60.0 };
    let start_mould = g.mould;
    let mut marks: Vec<String> = Vec::new();
    let mut fell: Vec<String> = Vec::new();
    let (mut peak_mould, mut min_alive) = (start_mould, usize::MAX);
    let mut at = [None::<(u32, usize, usize)>; 3];
    // The longest stall (Direction, 11-22): seconds after the first minute
    // with no harvest and no new low of the slime. Once crystal_keep made
    // the home crystal last for ever, a bot that drained every other
    // crystal could stand by the slime's home for minutes, firing into a
    // slime that regrew as fast; `run_bot_summary.py --check` fails a
    // planet that stalls over a minute. A new low of the origin's members
    // counts too (`origin.rs`): a siege wears the origin down while the
    // body round it regrows, so on 11-22 won sieges read 160 s of stall by
    // the slime's size alone. Any new low of the members (a few a 10 s on
    // run seed 2 planet 1's 804). The slime's 1% is counted from the last
    // 1% low, not from the last second's: a slime worn down 50 cells a
    // second, under 1% each second, read as a stall (seed 2 planet 1 on
    // 11-24: 109 s from 1:00 while the bot cut 16,452 to 13,468).
    let (mut low, mut harvested, mut moved, mut stall) = (start_mould, 0.0f32, 0.0f32, 0.0f32);
    let mut origin_low = u32::MAX;
    // **A decided game ended early** (`decided=SHARE:SECS`, 2026-11-30,
    // for training runs only; off by default): once the slime is at or
    // below SHARE of its peak, with no live heart and a soldier standing,
    // and has held there SECS game seconds without rising, the game stops
    // and reads `how=decided won=1` with `secs` the cut. In 1,813 curve
    // games (`origin/curve-out`) a 1% slime held 30 s met no game that
    // was then lost, and cut 186 of 762 wins, about 12% of the wall time;
    // a single moment under 1-2% met 4-6 losses (Hard steps 7-8, the squad
    // wiped after the slime was cut to under 1%), hence the hold. Rows with
    // it are not ordinary wins: `curve_table.py` leaves them out.
    let decided = DECIDED.get();
    let (mut held_from, mut held_mould, mut cut) = (None::<f32>, 0usize, None::<f32>);
    // Where the wall time went (2026-11-30): the bot's moves, the game's
    // steps (the rules and the GPU), and of those the waits on the GPU.
    // The waits before the loop (the slime's head start) are left out.
    let (mut t_bot, mut t_step) = (0.0f64, 0.0f64);
    let wait0 = app.game.as_ref().map_or(0.0, |g| g.world.wait_ms);
    // The blocking read-backs' waits too (`read_wait=`, 12-01, the
    // performance thread): `t_step` less `gpu_wait` is not all CPU, as
    // each read-back waits for the GPU's whole queue.
    let (read0, reads0) = (slime_mould::gpu::read_ms(), slime_mould::gpu::reads());
    // `LARDER_COSTS=1`: the step's CPU parts and the read-backs by caller,
    // printed after the league line (`bench::print_costs`).
    // `LARDER_COSTS=gpu` adds the GPU's own time for each step's ticks
    // (timestamps; the game plays the same), so `gpu_wait` less it is what
    // else a step waits for: the bursts' and tools' passes, the readout's
    // copy and the hand-over (12-01, the performance thread: on the 1070 a
    // planet 11 bot step waited 4.5 ms, and its ticks timed alone in the
    // bench took 3.2). Timed, each pass is recorded on its own, so the
    // engine's record reads as it did before the one-pass recording.
    if let Some(v) = std::env::var_os("LARDER_COSTS") {
        let g = app.game.as_mut().unwrap();
        g.costs = Some(Vec::new());
        if v == "gpu" && device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            let st = if g.world.e.draws { slime_mould::gpu::Stamps::new(device, queue) } else { slime_mould::gpu::Stamps::ticks_only(device, queue) };
            g.world.stamps = Some(st);
        }
    }
    let t0 = std::time::Instant::now();
    loop {
        app.follow_mission();
        let verdict = app.mission.as_ref().and_then(|m| m.verdict);
        let g = app.game.as_mut().unwrap();
        // Since the landing: `Game::time` counts from it already (since
        // 11-15). Until 11-24 the head start was taken off again here, so
        // on planets with one (about 11 s on planet 4, 25 to 87 s on 5 to
        // 8) every league time (`secs`, the cap, `stall`'s first minute,
        // `at150`...) ran short by it: `fell@`, counted right, read later
        // than the win (planet 8: won at 237, fell@314).
        let since = g.time();
        if verdict.is_some() || g.end.is_some() || since > limit {
            break;
        }
        // Saved before this frame's moves, so a branch's first frame
        // plays them as this game would have.
        if save_at.last().is_some_and(|&a| since >= a) {
            save_at.retain(|&a| since < a);
            saves::write(&mut app, r, spec, drv.last_sec)?;
        }
        // A failed rewind save costs the drill one moment, not the game.
        if let Err(e) = rewind.frame(&mut app, r, spec, drv.last_sec) {
            eprintln!("league-rewind error {e}");
        }
        // At a look-ahead's choice the game is read back from its save
        // with the chosen posture held, and a new driver plays on.
        if let Some(a) = ahead.as_mut() {
            if let Some(d) = a.frame(&mut app, r, spec, drv.last_sec)? {
                drv = d;
            }
        }
        let g = app.game.as_mut().unwrap();
        let sec = g.world.ticks() / g.rules.tps as u64;
        let tb = std::time::Instant::now();
        let turn = drv.moves(g);
        t_bot += tb.elapsed().as_secs_f64();
        if turn {
            peak_mould = peak_mould.max(g.mould);
            if let Some((share, hold)) = decided {
                let low_now = (g.mould as f32) <= share * peak_mould as f32 && g.stand.live.filter(|h| h.origin).is_none() && g.alive() >= 1;
                if !low_now || held_from.is_none() || g.mould > held_mould {
                    held_from = low_now.then_some(since);
                }
                held_mould = g.mould;
                if held_from.is_some_and(|f| since - f >= hold) {
                    cut = Some(since);
                    break;
                }
            }
            let members = g.stand.live.filter(|h| h.origin).map(|h| h.members);
            let worn = members.is_some_and(|n| n < origin_low);
            let lower = (g.mould as f32) < 0.99 * low as f32;
            if lower {
                low = g.mould;
            }
            if g.harvested > harvested + 0.5 || lower || worn || since < 60.0 {
                moved = since;
            }
            if let Some(n) = members {
                origin_low = origin_low.min(n);
            }
            harvested = harvested.max(g.harvested);
            stall = stall.max(since - moved);
            if since > 5.0 {
                min_alive = min_alive.min(g.alive());
            }
            // Kills, slime and soldiers at 2:30, 5:00 and 10:00 (the
            // owner's planet 3 at 2:30: 10,613 kills, 4 to 12 soldiers).
            for (k, s) in [150.0, 300.0, 600.0].into_iter().enumerate() {
                if at[k].is_none() && since >= s {
                    at[k] = Some((g.killed, g.mould, g.alive()));
                }
            }
            if sec.is_multiple_of(30) {
                marks.push(format!("{}:{}/{}/{}/{:.0}", sec, g.killed, g.mould, g.alive(), g.bank));
                // Soldiers fallen so far (dead soldiers stay in the list), then
                // those the slime bit to death and those fire killed:
                // the 11-20 measure of how much a big army bleeds late in a
                // planet ("Keeping a big squad under threat"). Its own key,
                // so `marks`' four numbers keep their meaning for league.py.
                fell.push(format!("{}:{}/{}/{}", sec, g.soldiers.len() - g.alive(), g.fell_bitten, g.fell_burned));
            }
        }
        let ts = std::time::Instant::now();
        app.step(step);
        app.settle();
        t_step += ts.elapsed().as_secs_f64();
        if let (Some((path, log, last)), Some(g)) = (plog.as_mut(), app.game.as_ref()) {
            let sec = g.settled_ticks().saturating_sub(g.landed) / g.rules.tps as u64;
            if sec > *last {
                *last = sec;
                plog_append(path, &log.second(g))?;
            }
        }
        if let Some(dir) = &film {
            let t = app.game.as_ref().unwrap().time();
            while film_at.last().is_some_and(|&a| t >= a) {
                let a = film_at.pop().unwrap();
                film_frame(&mut app, device, queue, dir, &format!("league-{}-{}-{:03}s", r.depth, l.seed, a.round() as u32), film_zoom)?;
            }
        }
        if let Some(c) = clip.as_mut() {
            let t = app.game.as_ref().unwrap().time();
            c.frame(&mut app, device, queue, t)?;
        }
    }
    if let Some(c) = clip.take() {
        c.finish();
    }
    let g = app.game.as_ref().unwrap();
    let verdict = app.mission.as_ref().and_then(|m| m.verdict);
    if let Some((path, log, _)) = plog.as_mut() {
        let why = app.mission.as_ref().filter(|m| m.verdict.is_some()).map(|m| m.cause_line()).or_else(|| g.end.map(|e| e.band().to_string())).unwrap_or_else(|| "time".into());
        plog_append(path, &format!("{}end t={:.0} {why}\n", log.commands(g), g.time()))?;
    }
    let stars = verdict.map_or(0, |v| v.stars);
    let end = cut.unwrap_or_else(|| verdict.map_or(g.time(), |v| v.at));
    let how = match (verdict, g.end) {
        _ if cut.is_some() => "decided",
        (Some(v), _) if v.stars > 0 => "won",
        (Some(_), _) | (None, Some(_)) => "lost",
        (None, None) => "open",
    };
    // How the planet ended (Direction, 11-21: the run bot's log tells a
    // planet held on to the stalemate limit apart from one won by its goal;
    // `how` still counts both as won, as the run does).
    let ended = match (verdict.map(|v| v.cause), g.end) {
        _ if cut.is_some() => "decided",
        (Some(Cause::Goal), _) => "goal",
        (Some(Cause::Cap), _) => "held",
        (Some(Cause::SquadWiped), _) => "squad",
        (Some(Cause::Overrun), _) => "overrun",
        (Some(Cause::Stuck), _) => "stuck",
        (Some(Cause::MouldWiped), _) => "cleared",
        (None, Some(_)) => "game",
        (None, None) => "open",
    };
    let count = |k: fn(&Kind) -> bool| g.buildings.iter().filter(|b| b.alive && b.up() && k(&b.kind)).count();
    let (bought, peak_alive, secs_in) = if spec.starts_with("util:") { super::utility::tally() } else { strat::tally() };
    let switched = if spec.starts_with("util:") { [0, 0] } else { strat::switched() };
    let mark = |m: Option<(u32, usize, usize)>| m.map_or("-".to_string(), |(k, s, a)| format!("{k}/{s}/{a}"));
    // Blasts thrown, mines laid, and the walkers each killed (`Plan::blast`, `mines`).
    let used = if spec.starts_with("util:") { [0, 0] } else { strat::tools_used() };
    let kills = app.game.as_ref().map_or([0; 8], |g| g.kit.killed);
    let tools = format!("{}/{}/{}/{}", used[0], used[1], kills[0], kills[1]);
    // Starfall and cores (`Plan::drops`): falls landed, cores dropped,
    // points the squad took from ore and from cores, points the slime ate
    // back, and drops the squad set out for.
    let sf = &g.starfall;
    let drops = format!("{}/{}/{:.0}/{:.0}/{:.0}/{}", sf.landed, sf.cores, sf.ore_taken, sf.core_taken, sf.eaten, if spec.starts_with("util:") { 0 } else { strat::drops_chased() });
    // The origin (`origin.rs`): when it broke, or its members against the
    // most it held while it stands; `-` where none formed. `fell@` is on
    // `secs`' clock, from the landing: the origin counts its tick from the
    // slime's head start, which ran 40 to 164 s ahead on planets 5 to 8
    // (the Enemy lane, 11-24).
    // Crystal hearts since 11-26 (several a planet, none the win): the
    // live one's members against its most, then `formed:broken`, then the
    // last break.
    let origin = match (g.origin.formed, g.origin.fell, g.stand.live.filter(|h| h.origin)) {
        (0, ..) => "-".to_string(),
        (n, _, Some(h)) => format!("{}/{}:{n}:{}", h.members, h.most, g.origin.broken),
        (n, Some(f), None) => format!("{n}:{}:fell@{:.0}", g.origin.broken, f.saturating_sub(g.landed) as f32 / g.rules.tps.max(1) as f32),
        (n, None, None) => format!("{n}:{}", g.origin.broken),
    };
    // The turret bodies standing (`Plan::mortars`, `sprayers`, `hunters`),
    // and the walkers the hunters' shells killed.
    let bodies = format!("{}/{}/{}/{}", count(|k| *k == Kind::Mortar), count(|k| *k == Kind::Sprayer), count(|k| *k == Kind::Hunter), g.hunter_killed);
    let line = format!(
        "depth={} seed={} planet_seed={} tier={} pip={} how={how} ended={ended} won={} stars={stars} secs={end:.1} stall={stall:.0} origin={origin} killed={} turret_killed={} mortar_killed={} mould={} start_mould={start_mould} peak_mould={peak_mould} alive={} peak_alive={peak_alive} min_alive={} bought={bought} bank={:.0} income={:.0} pumped={:.0} harvested={:.0} scavenged={:.0} lost_buildings={} pumps={} turrets={} walls={} lures={} bodies={} t_home={} t_out={} t_build={} t_back={} t_rush={} t_regroup={} t_burnt={} t_cool={} tools={tools} drops={drops} at150={} at300={} at600={} wall={:.0} marks={} fell={} fell_end={} bitten_end={} burned_end={} starfall_end={} blasted_end={} late={} stand={}:{}:{}:{}:{} rest={} waves={}/{} heap={} peak_heap={}",
        r.depth,
        r.seed,
        l.seed,
        l.tier.name(),
        r.pip().name().to_lowercase(),
        u8::from(how == "won" || how == "decided"),
        g.killed,
        g.turret_killed,
        g.mortar_killed,
        g.mould,
        g.alive(),
        if min_alive == usize::MAX { 0 } else { min_alive },
        g.bank,
        g.income(),
        g.pumped,
        g.harvested,
        g.scavenged,
        g.lost_buildings,
        count(|k| *k == Kind::Pump),
        count(|k| *k == Kind::Turret),
        count(|k| matches!(k, Kind::Wall { .. })),
        count(|k| *k == Kind::Lure),
        bodies,
        secs_in[0],
        secs_in[1],
        secs_in[2],
        secs_in[3],
        switched[0],
        switched[1],
        if spec.starts_with("util:") { 0 } else { strat::burnt() },
        if spec.starts_with("util:") { 0 } else { strat::cooled() },
        mark(at[0]),
        mark(at[1]),
        mark(at[2]),
        t0.elapsed().as_secs_f32(),
        marks.join(","),
        fell.join(","),
        g.soldiers.len() - g.alive(),
        g.fell_bitten,
        g.fell_burned,
        g.fell_starfall,
        g.rounds.blast_kills,
        u8::from(g.late),
        // The last-stand heart: the second it formed (0 none), its lunges,
        // soldiers bitten to death in its first 10 s and in the worst 10 s
        // from a lunge's start, and all it bit (`Stand`).
        g.stand.born_sec,
        g.stand.lunges,
        g.stand.first,
        g.stand.worst,
        g.stand.killed,
        // Where the last walkers were, when a game ends with a few left.
        if how != "won" && g.mould <= 50 { strat::remnant(g) } else { "-".to_string() },
        // The waves sent, and of them the hunt's (`waves.rs`).
        g.waves.sent,
        g.waves.hunted,
        // The process's live heap and its most, MB (`heap`): of a game's
        // memory, what is the game's own and not the GPU driver's.
        crate::heap::live() >> 20,
        crate::heap::peak() >> 20
    );
    // The commander's postures (`Plan::think`), when it played.
    let line = if spec.contains("think=1") || spec.contains("think=2") { format!("{line} think={}", strat::thought()) } else { line };
    // Turns in each fire mode and spread changes (`Plan::stance`,
    // `Plan::spread`): volley/free/defend/hold/spreads.
    let line = if spec.contains("stance=1") || spec.contains("spread=1") || spec.contains("arc=1") { format!("{line} fight={}", strat::fire_modes()) } else { line };
    let line = if spec.contains("dodge=") { format!("{line} dodged={}", strat::dodged()) } else { line };
    let line = if spec.contains("sidestep=") { format!("{line} sidestepped={}", strat::sidestepped()) } else { line };
    // The guard squads (`Plan::jobs`): sent/merged back/seconds out.
    let line = if spec.contains("jobs=") { format!("{line} guards={}", strat::guards()) } else { line };
    // The wall time's split, in seconds, last so readers that stop at
    // `wall=` or compare lines can cut it off; and the early end's key.
    let line = format!("{line} t_bot={t_bot:.1} t_step={t_step:.1} gpu_wait={:.1} read_wait={:.1} reads={}", (g.world.wait_ms - wait0) / 1e3, (slime_mould::gpu::read_ms() - read0) / 1e3, slime_mould::gpu::reads() - reads0);
    let line = match decided {
        Some((share, hold)) => format!("{line} decided={share}:{hold}"),
        None => line,
    };
    // The look-ahead's picks, each alternative's count (`ahead=`).
    let line = match &ahead {
        Some(a) => format!("{line} ahead={}", a.picks()),
        None => line,
    };
    // The files' key: the plan, and the look-ahead when on. hard2 (12-09)
    // ran the plan and `ahead=30` on the same plan text, so each look-ahead
    // game's files overwrote the plan's (one name for both); a game without
    // the look-ahead keeps the name it always had.
    let spec = &match &ahead {
        Some(a) => format!("{spec},{}", a.key()),
        None => spec.to_string(),
    };
    // The commander's observations with this game's outcome (`LARDER_OBS`,
    // `strat/think.rs`), one file a game, for the danger net.
    if let (Ok(dir), Some((head, rows))) = (std::env::var("LARDER_OBS"), strat::observations()) {
        if !rows.is_empty() {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            spec.hash(&mut h);
            let name = format!("{dir}/obs-{}-{}-{}-{:08x}.csv", r.depth, r.seed, r.pip().name().to_lowercase(), h.finish() as u32);
            let won = u8::from(how == "won" || how == "decided");
            // The planet's step, pip and landing bank on every row (11-30
            // review: the net was never told how hard a planet is).
            let kit = format!("{},{},{:.0}", r.depth, r.pip().name().to_lowercase(), g.ledger.start);
            let body: String = rows.iter().map(|x| format!("{x},{won},{end:.0},{},{kit}\n", l.tier.name())).collect();
            let text = format!("# depth={} seed={} pip={} plan={spec}\n{head},won,end,tier,depth,pip,start_bank\n{body}", r.depth, r.seed, r.pip().name().to_lowercase());
            if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&name, text)) {
                eprintln!("LARDER_OBS {name}: {e}");
            }
        }
    }
    // Each building's place and fate (`think::log_buildings`), for a net
    // that ranks where to build (owner 11-30): the ledger's account of it
    // (`ledger::Built`) and how it stood at the end.
    if let (Ok(dir), Some((head, rows))) = (std::env::var("LARDER_OBS"), strat::building_rows()) {
        if !rows.is_empty() {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            spec.hash(&mut h);
            let name = format!("{dir}/bld-{}-{}-{}-{:08x}.csv", r.depth, r.seed, r.pip().name().to_lowercase(), h.finish() as u32);
            let won = u8::from(how == "won" || how == "decided");
            let secs = |t: Option<u64>| t.map_or(String::new(), |t| format!("{:.0}", g.at_secs(t)));
            let body: String = rows
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let b = g.buildings.get(i);
                    let a = g.ledger.built.get(i).copied().unwrap_or_default();
                    format!(
                        "{x},{},{:.2},{},{},{},{:.0},{:.0},{},{won},{end:.0},{},{},{},{:.0}\n",
                        u8::from(b.is_some_and(|b| b.alive)),
                        b.map_or(0.0, |b| b.hp / b.max_hp.max(1.0)),
                        secs(a.placed),
                        secs(a.gone),
                        u8::from(a.fell),
                        a.drew,
                        a.paid,
                        secs(a.back),
                        l.tier.name(),
                        r.depth,
                        r.pip().name().to_lowercase(),
                        g.ledger.start
                    )
                })
                .collect();
            let text = format!("# depth={} seed={} pip={} plan={spec}\n{head},alive,hp,placed,gone,fell,drew,paid,back,won,end,tier,depth,pip,start_bank\n{body}", r.depth, r.seed, r.pip().name().to_lowercase());
            if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&name, text)) {
                eprintln!("LARDER_OBS {name}: {e}");
            }
        }
    }
    let found = g.starfall.earned();
    // `LARDER_COSTS=1`: the step's parts, before the league line.
    if let Some(g) = app.game.as_ref().filter(|g| g.costs.is_some()) {
        bench::print_costs(g);
        if let Some((ticks, _, _, n)) = g.world.stamps.as_ref().map(|s| s.median()).filter(|m| m.3 > 0) {
            println!("  GPU, a step's ticks (timestamps, median of {n} steps): {ticks:.3} ms");
        }
    }
    Ok(Played { how, stars, secs: end, line, found })
}

/// Each loadout with a gun, for the league line: `LOADOUT:KIND@GRADE:CARDS`
/// joined by `,` (`0:long@1.07:wide+blast.needle`), then the turrets'
/// cards if any (`t:wide+rate`).
fn arms(r: &Run) -> String {
    let keys = |v: Vec<Card>| v.into_iter().map(card_key).collect::<Vec<_>>().join("+");
    let mut v: Vec<String> = (0..r.loadouts.len()).filter_map(|l| r.gun_of(l).map(|g| format!("{l}:{}@{:.2}:{}", g.kind.key(), g.grade, keys(r.cards_of(l))))).collect();
    let t = r.turret_cards();
    if !t.is_empty() {
        v.push(format!("t:{}", keys(t)));
    }
    v.join(",")
}

/// The plan for planet `depth` of a plan by planet (`a|b|c`): the
/// `depth`th, or the last for any planet after it.
pub(super) fn stage(spec: &str, depth: u32) -> &str {
    let parts: Vec<&str> = spec.split('|').collect();
    parts[(depth.max(1) as usize - 1).min(parts.len() - 1)]
}

/// `league=DEPTH:SEED[:SECS[:PIP]]` (see the module's docs). PIP (`safe`,
/// `fair` or `hard`, the star map's, 2026-11-26) lands on that planet of
/// the step's fork, the route before it Fair: the bot check that a fork's
/// planets are clearly ordered in difficulty.
#[allow(clippy::too_many_arguments)]
pub(super) fn planet(base: Args, depth: u32, seed: u64, secs: f32, pip: Option<Pip>, spec: &str, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    let mut r = Run::new(seed);
    r.restock();
    // A step with no planet of that pip (the landing and the home world
    // have only a Fair one) is refused here: until 11-28 step 1 played its
    // Fair planet whatever the pip (the loop below never ran).
    if let Some(want) = pip {
        if !r.star_map().steps.get(depth as usize - 1).is_some_and(|s| s.iter().any(|n| n.pip == want)) {
            return Err(format!("league: step {depth} of run {seed} has no {} planet", want.name()));
        }
    }
    // `Plan::points`: added before the first shop, which on planet 1 is a
    // shop of its own before the landing.
    let extra = shop_plan(stage(spec, depth))?.points;
    r.points += extra;
    let mut bought = Vec::new();
    if depth == 1 && extra > 0 {
        bought.extend(shop(&mut r, &shop_plan(stage(spec, 1))?));
    }
    while r.depth < depth {
        r.won(2);
        if r.depth == depth {
            if let Some(want) = pip {
                let map = r.star_map();
                let k = map.steps[depth as usize - 1].iter().find(|n| n.pip == want).map(|n| n.k).ok_or_else(|| format!("league: step {depth} of run {seed} has no {} planet", want.name()))?;
                // The route Fair to here, then this planet, reachable or
                // not: the check compares planets, not routes.
                r.route.resize(depth as usize - 1, run::Leg::default());
                r.route.push(run::Leg { k, heat: false });
                r.restock();
            }
        }
        let p = shop_plan(stage(spec, r.depth))?;
        bought.extend(shop(&mut r, &p));
    }
    let out = play(&base, &r, stage(spec, depth), secs, device, queue)?;
    let size = base.size.map_or(String::new(), |f| format!("size={f} "));
    // The pip is the line's own `pip=` (since 11-28, every league line).
    let pip = pip.map_or(String::new(), |_| format!("curve={:.2} walkers={:.2} ", r.curve(), r.level().walkers));
    println!("league plan={spec} {size}{pip}{} shop={} gun={} arms={}", out.line, bought.join("/"), r.gun_text(), arms(&r));
    Ok(())
}

/// The star-map pick of a run bot that wants `want` (2026-11-28, plan
/// step 3: "the run bot picks Safe, Fair or Hard by a dial"): at a fork,
/// the way on with that pip, else the nearest in difficulty; `None`
/// leaves the route to `Run::leg`'s default, node 0 (Fair), as before.
/// Returns the pip taken, if a pick was due.
pub(super) fn pick_pip(r: &mut Run, want: Option<Pip>) -> Option<Pip> {
    let want = want?;
    if !r.choosing() {
        return None;
    }
    let c = r.choices();
    // Else the nearest in difficulty (`Pip::offset`), the easier on a tie:
    // until the second arms batch (11-28) a Safe run with no Safe or Fair
    // way on took Hard (run seed 3's step 3, lost).
    let gap = |n: &&route::Node| ((n.pip.offset() - want.offset()).abs(), n.pip.offset());
    let n = c.iter().min_by(|a, b| gap(a).partial_cmp(&gap(b)).unwrap_or(std::cmp::Ordering::Equal))?;
    let (k, pip) = (n.k, n.pip);
    r.choose(k, false).then_some(pip)
}

/// `league=run:SEED[:TO[:SECS[:PIP]]]` (see the module's docs).
#[allow(clippy::too_many_arguments)]
pub(super) fn whole_run(base: Args, seed: u64, to: u32, secs: f32, pip: Option<Pip>, spec: &str, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
    for part in spec.split('|') {
        shop_plan(part)?;
    }
    let mut r = Run::new(seed);
    r.restock();
    let mut won = 0;
    let mut total = 0.0;
    loop {
        let out = play(&base, &r, stage(spec, r.depth), secs, device, queue)?;
        total += out.secs;
        println!("league plan={spec} run=1 {} gun={} arms={}", out.line, r.gun_text(), arms(&r));
        if out.how != "won" {
            r.lost();
            break;
        }
        won += 1;
        r.found(out.found);
        r.won(out.stars.max(1));
        if r.over || r.depth > to {
            break;
        }
        if let Some(took) = pick_pip(&mut r, pip) {
            println!("league plan={spec} route depth={} pip={}", r.depth, took.name().to_lowercase());
        }
        let p = shop_plan(stage(spec, r.depth))?;
        let b = shop(&mut r, &p);
        println!("league plan={spec} shop depth={} bought={}", r.depth, b.join("/"));
    }
    println!("league plan={spec} run={seed} won={won} to={to} secs={total:.0}");
    Ok(())
}

/// Parses `league=`'s value: `DEPTH:SEED[:SECS]` or `run:SEED[:TO[:SECS]]`.
pub(super) enum Job {
    Planet { depth: u32, seed: u64, secs: f32, pip: Option<Pip> },
    Run { seed: u64, to: u32, secs: f32, pip: Option<Pip> },
}

/// `safe`, `fair` or `hard`: a fork's pip on the command line.
fn parse_pip(v: &str, s: Option<&str>) -> Result<Option<Pip>, String> {
    match s {
        None => Ok(None),
        Some("safe") => Ok(Some(Pip::Safe)),
        Some("fair") => Ok(Some(Pip::Fair)),
        Some("hard") => Ok(Some(Pip::Hard)),
        Some(o) => Err(format!("league={v}: PIP is safe, fair or hard, not {o}")),
    }
}

pub(super) fn parse(v: &str) -> Result<Job, String> {
    let w: Vec<&str> = v.split(':').collect();
    let num = |s: &str| s.parse::<f32>().map_err(|e| format!("league={v}: {e}"));
    let seed = |s: &str| s.parse::<u64>().map_err(|e| format!("league={v}: {e}"));
    match w.as_slice() {
        ["run", s, rest @ ..] => Ok(Job::Run {
            seed: seed(s)?,
            to: rest.first().map_or(Ok(3.0), |x| num(x))?.clamp(1.0, run::PLANETS as f32) as u32,
            secs: rest.get(1).map_or(Ok(0.0), |x| num(x))?,
            pip: parse_pip(v, rest.get(2).copied())?,
        }),
        [d, s, rest @ ..] => Ok(Job::Planet {
            depth: (num(d)? as u32).clamp(1, run::PLANETS),
            seed: seed(s)?,
            secs: rest.first().map_or(Ok(0.0), |x| num(x))?,
            pip: parse_pip(v, rest.get(1).copied())?,
        }),
        _ => Err(format!("league={v}: DEPTH:SEED[:SECS[:PIP]] or run:SEED[:TO[:SECS[:PIP]]]")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_payload_off_the_shelf_takes_the_shops_own_bullet() {
        // The shop before the Sprawler puts a Torch first; without the shelf
        // `want=torch` buys that one, in whatever set it rolled.
        for seed in 1..=4 {
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            let offered = r.offers.iter().find_map(|&o| match o {
                Card::Ammo(a) if a.shell == Shell::Torch => Some(card_key(o)),
                _ => None,
            });
            let p = Plan::parse("want=torch,shelf=0,cards=0,shop=").unwrap();
            let bought = shop(&mut r, &p);
            assert_eq!(bought.first(), offered.as_ref(), "seed {seed}: {bought:?}");
            assert!(bought.first().is_some_and(|b| b.starts_with("torch.")), "seed {seed}: {bought:?}");
        }
    }

    /// A plan that places turrets buys the best rolled design of each kind
    /// it places, a better gun turret into the turrets' own loadout (its
    /// cards stay on it), and the quick-build slots hold the best of each
    /// placed kind, the plain turret's first; a roll no better is not
    /// bought, and a plan that places none buys none.
    #[test]
    fn a_plan_buys_rolled_turret_designs_and_quick_builds_them() {
        use slime_mould::mould::turrets::Turret;
        let good = |kind| Turret { range: 1.3, rate: 1.4, ..Turret::plain(kind) };
        for seed in 1..=3 {
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 2000;
            r.turret_offers = vec![Turret::plain(TurretKind::Gun), good(TurretKind::Gun), good(TurretKind::Lobber), good(TurretKind::Hunter)];
            let p = Plan::parse("turtle,mortars=1,cards=0,shop=").unwrap();
            let bought = shop(&mut r, &p);
            let designs: Vec<&String> = bought.iter().filter(|b| b.starts_with("design.")).collect();
            assert_eq!(designs.len(), 2, "seed {seed}: the better gun turret and the mortar, no hunter: {bought:?}");
            assert_eq!(r.loadouts[r.turret_loadout].turret.map(|t| r.turrets[t]), Some(good(TurretKind::Gun)), "seed {seed}: into the turrets' loadout");
            let q: Vec<TurretKind> = (0..QUICK).filter_map(|s| r.quick_design(s)).map(|d| d.0.kind).collect();
            assert_eq!(q, vec![TurretKind::Gun, TurretKind::Lobber], "seed {seed}");
            assert_eq!(r.quick_design(0).map(|d| d.0), Some(good(TurretKind::Gun)), "seed {seed}");
            // The same roll again is no better: not bought.
            r.turret_offers = vec![good(TurretKind::Gun)];
            assert!(!shop(&mut r, &p).iter().any(|b| b.starts_with("design.")), "seed {seed}");
            // A plan that places no turret buys no design.
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 2000;
            r.turret_offers = vec![good(TurretKind::Gun)];
            assert!(!shop(&mut r, &Plan::parse("rush,cards=0").unwrap()).iter().any(|b| b.starts_with("design.")), "seed {seed}");
        }
    }

    /// `gun=KIND` buys that gun once, for the main squad (`arm=0`) or for
    /// the holding groups' loadout with `want2`'s cards (`arm=1`), whose
    /// gun and cards `strat::arm_groups` hands to the hand.
    #[test]
    fn a_plan_buys_a_second_gun_for_the_squad_or_the_groups() {
        use slime_mould::mould::guns::GunKind;
        for seed in 1..=3 {
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 500;
            let p = Plan::parse("gun=long,want=wide,cards=0,counter=0,shop=").unwrap();
            let bought = shop(&mut r, &p);
            assert!(bought.iter().any(|b| b.starts_with("gun.long@")), "seed {seed}: {bought:?}");
            assert_eq!(r.gun_of(0).map(|g| g.kind), Some(GunKind::Long), "seed {seed}");
            assert_eq!((r.editing, r.guns.len()), (0, 2), "seed {seed}");
            assert!(r.cards_of(0).contains(&Card::Wide), "seed {seed}: the wanted card moves to the new gun");
            // Once: the next shop buys no other gun.
            r.won(2);
            r.points += 500;
            assert!(!shop(&mut r, &p).iter().any(|b| b.starts_with("gun.")), "seed {seed}");

            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 500;
            let p = Plan::parse("gun=carbine,arm=1,split=2,want=wide,want2=rate,cards=0,counter=0,shop=").unwrap();
            let bought = shop(&mut r, &p);
            assert!(bought.iter().any(|b| b.starts_with("gun.carbine@")), "seed {seed}: {bought:?}");
            assert_eq!(r.gun_of(0).map(|g| g.kind), Some(GunKind::Rifle), "seed {seed}: the main squad keeps the rifle");
            assert_eq!(r.gun_of(strat::GROUPS).map(|g| g.kind), Some(GunKind::Carbine), "seed {seed}");
            assert_eq!((r.cards_of(0), r.cards_of(strat::GROUPS)), (vec![Card::Wide], vec![Card::Rate]), "seed {seed}");
            assert_eq!(r.editing, 0, "seed {seed}");
            strat::arm_groups(&r);
        }
    }

    /// `tcards` fills the turrets' loadout, and `order` sets the squads'
    /// firing order.
    #[test]
    fn a_plan_loads_its_turrets_and_orders_its_gun() {
        let mut r = Run::new(4);
        r.restock();
        r.won(2);
        r.points += 2_000;
        let p = Plan::parse("want=wide/rate,tcards=pierce/wide,order=wide/rate,cards=0,counter=0,shop=turret").unwrap();
        let bought = shop(&mut r, &p);
        assert!(r.has("turret"), "{bought:?}");
        assert_eq!(r.design_cards(r.quick_design(0).unwrap().1), vec![Card::Pierce, Card::Wide], "{bought:?}");
        assert_eq!(r.squad_cards(), vec![Card::Wide, Card::Rate], "the order named, not the shop's (rate first)");
        assert_eq!(r.editing, 0);
        let p = Plan::parse("order=rate/wide,cards=0,counter=0,shop=").unwrap();
        shop(&mut r, &p);
        assert_eq!(r.squad_cards(), vec![Card::Rate, Card::Wide]);
    }

    /// A deck with a fire card buys Fireproof after the plan's first item
    /// (Direction, 11-24); a deck without one does not.
    #[test]
    fn a_fire_deck_buys_fireproof() {
        let fp = ITEMS.iter().position(|it| it.key == "fireproof").unwrap();
        for seed in 1..=3 {
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 2_000;
            let p = Plan::parse("want=torch,cards=0").unwrap();
            let bought = shop(&mut r, &p);
            assert!(bought.first().is_some_and(|b| b.to_lowercase().starts_with("torch")), "seed {seed}: {bought:?}");
            assert!(r.owned[fp] > 0, "seed {seed}: {bought:?}");
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            r.points += 2_000;
            let bought = shop(&mut r, &Plan::parse("cards=0,counter=0").unwrap());
            assert_eq!(r.owned[fp], 0, "seed {seed}: {bought:?}");
        }
    }

    /// The bot ranks turret designs by their own numbers, not by each
    /// family's average: an average Flak (four bullets a pull) and an
    /// average Sentry score apart, where `Turret::value` scored both 1.
    #[test]
    fn designs_of_two_families_are_ranked_by_their_numbers() {
        use slime_mould::mould::turrets::{Family, Turret};
        let (sentry, flak) = (Turret::average(Family::Sentry), Turret::average(Family::Flak));
        assert!((sentry.value() - flak.value()).abs() < 1e-3 * sentry.value().max(1.0), "the old measure tied them");
        let (ps, pf) = (super::design_power(&sentry), super::design_power(&flak));
        assert!((ps - pf).abs() > 0.05 * ps, "sentry {ps} flak {pf}");
        let mut better = sentry;
        better.rate *= 1.5;
        assert!(super::design_power(&better) > ps * super::DESIGN_BETTER);
    }

    /// `league=run:...:PIP` takes that pip at each fork, else Fair.
    #[test]
    fn a_run_bot_takes_the_pip_it_wants_at_each_fork() {
        for seed in 1..=4 {
            for want in [Pip::Safe, Pip::Fair, Pip::Hard] {
                let mut r = Run::new(seed);
                r.restock();
                assert_eq!(pick_pip(&mut r, Some(want)), None, "seed {seed}: step 1 has no fork");
                r.won(2);
                // Step 2 is always a fork of three.
                assert_eq!(pick_pip(&mut r, Some(want)), Some(want), "seed {seed}");
                assert_eq!(r.pip(), want, "seed {seed}");
                for _ in 3..=6 {
                    r.won(2);
                    let took = pick_pip(&mut r, Some(want));
                    assert!(!r.choosing(), "seed {seed}: a pick was due and taken ({took:?})");
                    // A step with one way on takes it itself (`Run::won`).
                    let ok = took.is_none() || took == Some(want) || r.choices().iter().all(|n| n.pip != want);
                    assert!(ok, "seed {seed}: took {took:?} with {want:?} on offer");
                }
            }
            let mut r = Run::new(seed);
            r.restock();
            r.won(2);
            assert_eq!(pick_pip(&mut r, None), None, "seed {seed}: no dial leaves the route to node 0");
        }
    }

    #[test]
    fn a_plan_by_planet_plays_one_a_planet_and_the_last_after() {
        let spec = "rush|econ,go=4|lure";
        assert_eq!([1, 2, 3, 4, 8].map(|d| stage(spec, d)), ["rush", "econ,go=4", "lure", "lure", "lure"]);
        assert_eq!(stage("rush,aim=6", 5), "rush,aim=6");
    }
}
