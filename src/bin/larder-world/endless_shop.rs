//! **The endless mode's shop between waves** (2026-12-01; the owner,
//! 00:47Z: "In between waves you get to shop at the store, or maybe every
//! five waves or x number of waves?", agreed 01:11Z as a pick of one of
//! three every wave and the whole store every five; "go for it", 04:08Z).
//!
//! Once a wave is over (`Game::take_shop`) the game pauses under the
//! loadout panel (`App::open_panel`) with the sale on it
//! (`Run::endless_sale`): three gun cards, one taken free, or every five
//! waves the whole store at its prices with the points the waves paid. Its
//! close is the panel's (`App::close_loadouts`), which arms the squads and
//! turrets from the run; what the store sold that a planet reads only as
//! it lands comes in here (`land_upgrades`).

use super::*;
use slime_mould::mould::kit::KitRules;

impl App {
    /// Once a frame: the shop a wave's end is owed, over the paused game.
    /// Without a window (a film or a bot) the wave's points still come in,
    /// and nothing is picked.
    pub(super) fn endless_shop(&mut self) {
        if self.in_menu() {
            return;
        }
        if let Some(food) = self.game.as_mut().and_then(|g| g.take_call_paid()) {
            self.hud.alert(&format!("Wave called early: +{} food, the wait's harvest, and shop points", food.round() as i64), None, theme::GOOD);
        }
        let Some(sale) = self.game.as_mut().and_then(|g| g.take_shop()) else { return };
        if self.window.is_none() {
            if let Some(r) = self.args.run.as_mut() {
                r.points += sale.1;
            }
            return;
        }
        self.open_panel(Some(sale));
        if let Some(m) = self.menu.as_mut() {
            m.notice = Some(sale_line(sale.0, sale.2));
        }
    }
}

impl App {
    /// **Next wave** (N, or a click on the wave's pill): the wave sets off
    /// in a few seconds (`Game::call_wave`), with the food the wait would
    /// have brought in.
    pub(super) fn call_wave(&mut self) {
        let Some(g) = self.game.as_mut() else { return };
        if g.call_wave() {
            self.hud.alert("Wave called: it comes as soon as the nests refill", None, theme::GOOD);
        } else {
            self.hud.alert("N calls the next wave once this one is beaten", None, theme::WARN);
        }
    }
}

/// The shop's line for the sale after `held` waves.
pub(super) fn sale_line(store: bool, held: u32) -> String {
    if store {
        format!("Wave {held} held: the store is open, every {} waves", slime_mould::mould::larder_world::STORE_EVERY)
    } else {
        format!("Wave {held} held: take one of the three cards, free (click it, or drag it into the gun)")
    }
}

/// What the store sold (`before` to `after`) that a planet reads only as it
/// lands (`Run::rules`, `Run::kit`), into the game under way: the squad's
/// upgrades by the ratio of their rules, Bigger landing's soldiers at the
/// beacon, a supply drop into the bank, and cheaper tools.
pub(super) fn land_upgrades(g: &mut Game<GpuWorld>, before: &Run, after: &Run) {
    let (mut a, mut b) = (Rules::default(), Rules::default());
    before.rules(&mut a);
    after.rules(&mut b);
    let ratio = |x: f32, y: f32| if x.abs() > 1e-6 { y / x } else { 1.0 };
    let r = &mut g.rules;
    r.hp *= ratio(a.hp, b.hp);
    r.strike *= ratio(a.strike, b.strike);
    r.shot_every *= ratio(a.shot_every, b.shot_every);
    r.range += b.range - a.range;
    r.harvest *= ratio(a.harvest, b.harvest);
    r.fire_hurt *= ratio(a.fire_hurt, b.fire_hurt);
    r.build.pump_share *= ratio(a.build.pump_share, b.build.pump_share);
    r.build.pump_root *= ratio(a.build.pump_root, b.build.pump_root);
    r.build.pump_rate *= ratio(a.build.pump_rate, b.build.pump_rate);
    // Bigger landing: its soldiers at the beacon now; a supply drop: food
    // now.
    let more = b.squad.saturating_sub(a.squad);
    r.squad += more;
    g.land_at_beacon(more);
    g.bank += (b.start_bank - a.start_bank).max(0.0);
    // The soldiers alive now wear the new armour too (only those added
    // after were: the review, 12-01).
    let hp = ratio(a.hp, b.hp);
    if (hp - 1.0).abs() > 1e-6 {
        for s in g.soldiers.iter_mut().filter(|s| s.alive) {
            s.hp *= hp;
        }
    }
    // The kit's rules again (a device body bought, cheaper tools), the
    // mines laid and tools held kept: a new `Kit` cleared them (the bug
    // check, 12-01).
    let mut kb = KitRules::default();
    after.kit(&mut kb);
    g.kit.rules = kb;
}
