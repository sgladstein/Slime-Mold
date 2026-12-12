//! The player's input: orders, the HUD's buttons, the toolkit, keys. Moved
//! out of `larder-world.rs` unchanged (C9, 2026-11-14).

use super::*;

impl App {
    pub(super) fn units(&self) -> Vec<Unit> {
        self.game.as_ref().map(|g| g.soldiers.iter().enumerate().map(|(id, s)| Unit { id, team: 0, x: s.x, y: s.y, alive: s.alive }).collect()).unwrap_or_default()
    }

    /// The next loadout this world can cast (every card on the GPU world
    /// too since 11-14), kept for the next game too: H, or the loadout
    /// strip's button.
    pub(super) fn next_round(&mut self) {
        // The gun range builds its gun in the armory, which H opens.
        if self.args.range.is_some() {
            return self.open_armory();
        }
        // A run's gun is what its shop built.
        // A run's loadouts: H (and Shift or Ctrl + H) opens their panel
        // (owner, 2026-11-19 19:22Z).
        if self.args.run.is_some() {
            return self.open_loadouts();
        }
        let ok = |l: &str| self.game.as_ref().is_none_or(|g| rounds::parse(l).unwrap_or_default().iter().all(|c| match c {
            rounds::Card::Gas => g.world.has_gas(),
            rounds::Card::Germ => g.world.has_germ(),
            _ => true,
        }));
        let mut i = self.round;
        for _ in 0..LOADOUTS.len() {
            i = (i + 1) % LOADOUTS.len();
            if ok(LOADOUTS[i].1) {
                break;
            }
        }
        self.round = i;
        let (name, cards) = LOADOUTS[i];
        let round = rounds::parse(cards).unwrap_or_default();
        // The squad owns the gun and its cards (owner 11-14 16:46Z): in the
        // squad mode H loads the controlled squad's own (`Cmd::Load`); in
        // the RTS round, the army's round as before.
        let squad = self.game.as_ref().filter(|g| g.rules.squads).and_then(|g| g.active);
        let whose = match (squad, self.game.as_mut()) {
            (Some(q), Some(g)) => {
                g.apply(Cmd::Load(q as u8, Some(rounds::Deck::new(&round))));
                format!("Squad {} round", q + 1)
            }
            (_, g) => {
                // Squad 0 may hold rolled bullets of its own (Ctrl+H):
                // back to the army's round.
                if let Some(g) = g {
                    g.rounds = Rounds::new(round.clone(), RoundRules::default());
                    g.apply(Cmd::Load(0, None));
                }
                "Round".to_string()
            }
        };
        let what = if cards == "none" { format!("{whose}: plain shots") } else { format!("{whose}: {name} ({}), a card a shot", cards.replace('+', ", ")) };
        self.hud.alert(&what, None, theme::ACCENT);
    }

    /// A test gun for the controlled squad (squad 0 in the RTS round):
    /// Shift+H rolls the next kind (rifle, carbine, long gun, scattergun
    /// in turn) for this planet's depth, a new roll each press, so a
    /// playtest sees the kinds and how far their rolls stray. Goes through
    /// `Cmd::Arm`, so the replay keeps it.
    pub(super) fn next_gun(&mut self) {
        if self.args.range.is_some() {
            return self.open_armory();
        }
        // A run's guns come from its shop (the roguelike thread).
        // A run's loadouts: H (and Shift or Ctrl + H) opens their panel
        // (owner, 2026-11-19 19:22Z).
        if self.args.run.is_some() {
            return self.open_loadouts();
        }
        let Some(g) = self.game.as_mut() else { return };
        let q = g.active.unwrap_or(0);
        let n = self.gun_rolls;
        self.gun_rolls += 1;
        let kind = GunKind::ALL[n as usize % GunKind::ALL.len()];
        let gun = Gun::roll_kind(kind, self.args.seed.wrapping_mul(1_000_003) ^ n as u64, self.planet_depth);
        g.apply(Cmd::Arm(q as u8, Some(gun)));
        let what = format!("Gun: {}, {}", draw::capital(&gun.title()), gun.line());
        self.hud.alert(&what, None, theme::ACCENT);
    }

    /// Test bullets for the controlled squad (squad 0 in the RTS round):
    /// Ctrl+H rolls bullets for this planet's depth (`Ammo::roll`) and
    /// loads as many as the squad's gun takes in budget and slots
    /// (`rounds::fit_gun`), a new load each press, so a playtest sees the
    /// sets and how far their rolls stray. Goes through `Cmd::Load`, so
    /// the replay keeps it.
    pub(super) fn next_bullets(&mut self) {
        if self.args.range.is_some() {
            return self.open_armory();
        }
        // A run's loadouts: H (and Shift or Ctrl + H) opens their panel
        // (owner, 2026-11-19 19:22Z).
        if self.args.run.is_some() {
            return self.open_loadouts();
        }
        let Some(g) = self.game.as_mut() else { return };
        let q = g.active.unwrap_or(0);
        let gun = g.gun(q);
        let n = self.ammo_rolls;
        self.ammo_rolls += 1;
        let cards = bullet_load(&gun, self.args.seed, n, self.planet_depth);
        g.apply(Cmd::Load(q as u8, Some(rounds::Deck::new(&cards))));
        let names: Vec<String> = cards.iter().map(|c| c.title()).collect();
        let what = format!("Bullets: {} (cost {} of {})", names.join(", "), rounds::cost(&cards), gun.budget);
        self.hud.alert(&what, None, theme::ACCENT);
    }

    pub(super) fn living(&self, ids: &[usize]) -> Vec<usize> {
        let Some(g) = &self.game else { return Vec::new() };
        ids.iter().copied().filter(|&k| g.soldiers.get(k).is_some_and(|s| s.alive)).collect()
    }

    /// An order to each soldier; with Shift held, queued after what each
    /// is doing (`Cmd::Queue`) instead.
    pub(super) fn order_all(&mut self, ids: &[usize], o: impl Fn(usize) -> Order) {
        let ids = self.living(ids);
        let queue = self.shift;
        if let Some(g) = self.game.as_mut() {
            for (n, k) in ids.into_iter().enumerate() {
                g.apply(if queue { Cmd::Queue(k, o(n)) } else { Cmd::Order(k, o(n)) });
            }
        }
    }

    /// In the squad mode, order `o` to the controlled squad as one; false
    /// in the RTS round (or with no squad controlled). Every order the
    /// card gives goes this way there (drain, attack-move, burn, build):
    /// given soldier by soldier, a squad on the move took them back at its
    /// next step (`Game::squad_turn`; bug sweep, 2026-11-14). With Shift
    /// held it is queued after the squad's orders (`Cmd::SquadQueue`), as
    /// a Shift + right click is: given soldier by soldier, a queued order
    /// was dropped the same way (owner 2026-11-20: "If I tell a squad to
    /// move here then shift (queue) build it doesn't work").
    pub(super) fn squad_order(&mut self, o: Order) -> bool {
        let q = self.game.as_ref().filter(|g| g.rules.squads && self.sq.is_some()).and_then(|g| g.active);
        let shift = self.shift;
        match (q, self.game.as_mut()) {
            (Some(q), Some(g)) => g.apply(if shift { Cmd::SquadQueue(q as u8, o) } else { Cmd::SquadOrder(q as u8, o) }),
            _ => false,
        }
    }

    /// Right click: harvest a crystal under it, else walk there.
    /// On an unfinished building, back to raising it (`resume`).
    pub(super) fn order_at(&mut self, ids: &[usize], at: (f32, f32)) {
        if let Some(b) = self.game.as_ref().and_then(|g| g.unfinished_at(at)) {
            if self.resume(ids, b) {
                return;
            }
        }
        let o = self.order_for(at);
        self.order_all(ids, |_| o);
    }

    /// The building just placed (the newest): the selected soldiers go to
    /// raise it (Shift: after their orders, so Shift + clicks lay a build
    /// queue they raise in turn). With none selected, the nearest free
    /// soldier walks there, however far (`Cmd::Send`; owner's playtest
    /// 2026-11-12: a build ordered anywhere sends a soldier), and with
    /// Shift the soldier sent for the last one queues it instead, so one
    /// builder works down the queue rather than each ghost taking another.
    /// In the squad mode the controlled squad goes as a squad
    /// (`Cmd::SquadOrder`, which also ends a move it was sent on; before,
    /// that move took the build order back the next step), and with Shift
    /// it queues the build after its orders (`Cmd::SquadQueue`). Before
    /// 2026-11-20 Shift skipped the squad: the build went to its soldiers
    /// one by one, which the squad's move overrode, or to the nearest free
    /// soldier, so move then Shift + build did nothing the owner could see.
    pub(super) fn builders(&mut self, sel: &[usize]) {
        let Some(g) = &self.game else { return };
        let Some(b) = g.buildings.len().checked_sub(1) else { return };
        if g.buildings[b].built >= 1.0 {
            return;
        }
        if self.squad_order(Order::Build(b)) {
            return;
        }
        let Some(g) = &self.game else { return };
        let last = self.last_sent.filter(|&k| self.shift && g.soldiers.get(k).is_some_and(|s| s.alive && matches!(s.order, Order::Build(_))));
        if !self.living(sel).is_empty() {
            return self.order_all(sel, |_| Order::Build(b));
        }
        let Some(g) = self.game.as_mut() else { return };
        if let Some(k) = last {
            g.apply(Cmd::Queue(k, Order::Build(b)));
        } else if g.apply(Cmd::Send(b)) {
            // The one soldier `send` put on it.
            self.last_sent = (0..g.soldiers.len()).find(|&k| g.soldiers[k].alive && g.soldiers[k].order == Order::Build(b));
        }
    }

    /// Back to work on unfinished building `b` (owner 2026-11-15: "If you
    /// start building something but have to stop you should just need to
    /// click again to get the squad to resume building"). A right click on
    /// it, or the build card's click on it again, comes here instead of
    /// moving there or placing a second one, so nothing is paid twice.
    /// In the squad mode the controlled squad goes (Shift: after its
    /// queue); in the RTS round the selected soldiers (Shift queues), or
    /// with none the nearest free one (`Cmd::Send`). False if `b` is not
    /// unfinished or nobody went.
    pub(super) fn resume(&mut self, sel: &[usize], b: usize) -> bool {
        let Some(g) = &self.game else { return false };
        // A hurt standing one repairs itself from its card (`Cmd::Repair`,
        // owner 2026-11-28 22:10Z), never by walking a squad to it.
        let Some(bd) = g.buildings.get(b).copied().filter(|bd| bd.alive && bd.built < 1.0) else { return false };
        let squad = g.active.filter(|_| g.rules.squads && self.sq.is_some());
        let picked = self.living(sel);
        let shift = self.shift;
        let went = if let Some(q) = squad {
            let g = self.game.as_mut().unwrap();
            g.apply(if shift { Cmd::SquadQueue(q as u8, Order::Build(b)) } else { Cmd::SquadOrder(q as u8, Order::Build(b)) })
        } else if !picked.is_empty() {
            self.order_all(&picked, |_| Order::Build(b));
            true
        } else {
            self.game.as_mut().unwrap().apply(Cmd::Send(b))
        };
        if went {
            let what = match bd.kind {
                Kind::Wall { .. } => "wall",
                k => k.name(),
            };
            let done = (bd.built * 100.0).floor();
            self.hud.alert(&format!("Back to the {what} ({done:.0}% built)"), Some(bd.at), theme::GOOD);
        }
        went
    }

    /// The kind build card `id` places: a run's quick-build slot's
    /// design's (`quick_slot`; none while the slot is empty), else its own.
    pub(super) fn places(&self, id: u32) -> Option<Kind> {
        match (quick_slot(id).filter(|_| self.args.run.is_some()), self.game.as_ref()) {
            (Some(s), Some(g)) => g.design_rings(s).map(|r| r.0),
            (Some(_), None) => None,
            (None, _) => build_kind(id),
        }
    }

    /// The unfinished building of build card `id`'s kind under `at`, if
    /// any (the pump card finds a rig by its crystal, `unfinished_at`).
    fn unfinished_for(&self, id: u32, at: (f32, f32)) -> Option<usize> {
        let g = self.game.as_ref()?;
        let b = g.unfinished_at(at)?;
        (Some(g.buildings[b].kind) == self.places(id)).then_some(b)
    }

    /// What a point means as an order: harvest a crystal under it, else
    /// walk there.
    pub(super) fn order_for(&self, at: (f32, f32)) -> Order {
        match &self.game {
            Some(g) if g.crystal_at(at).is_some() => Order::Clear(at.0, at.1),
            _ => Order::Move(at.0, at.1),
        }
    }

    /// The larder's rally point at `at` (`Cmd::Rally`).
    pub(super) fn rally(&mut self, at: (f32, f32)) {
        let o = self.order_for(at);
        if let Some(g) = self.game.as_mut() {
            g.apply(Cmd::Rally(o));
        }
    }

    /// A click on the world picked no soldier: the larder, if it is under
    /// the click.
    pub(super) fn on_larder(&self, at: Option<(f32, f32)>) -> bool {
        match (&self.game, at) {
            (Some(g), Some(p)) => (p.0 - g.larder.0).hypot(p.1 - g.larder.1) <= 3.0 * g.world.scale(),
            _ => false,
        }
    }

    /// The selected building's card (`App::building_card`): call it off,
    /// pull it down, upgrade it or switch it.
    fn building_action(&mut self, id: u32) {
        let Some(b) = self.building_sel else { return };
        let Some(g) = self.game.as_mut() else { return };
        let Some(bd) = g.buildings.get(b).copied().filter(|bd| bd.alive) else { return };
        let what = match bd.kind {
            Kind::Wall { .. } if bd.door => "door",
            Kind::Wall { .. } => "wall",
            k => k.name(),
        };
        match id {
            CANCEL_BUILD => {
                let back = g.build_price(bd.kind, bd.at);
                if g.apply(Cmd::Unbuild(b)) {
                    self.hud.alert(&format!("Called off the {what}: {back:.0} food back"), Some(bd.at), theme::GOOD);
                    self.building_sel = None;
                }
            }
            DEMOLISH => {
                let back = g.rules.build.demolish * g.build_price(bd.kind, bd.at);
                if g.apply(Cmd::Demolish(b)) {
                    self.hud.alert(&format!("Pulled down the {what}: {back:.0} food back"), Some(bd.at), theme::GOOD);
                    self.building_sel = None;
                }
            }
            UPGRADE => {
                // A door cut into a wall hardens with its wall.
                let b = if matches!(bd.kind, Kind::Wall { .. }) { g.wall_of(b) } else { b };
                if g.apply(Cmd::Upgrade(b)) {
                    if matches!(bd.kind, Kind::Wall { .. }) {
                        let hp = g.wall_full(g.buildings[b].level);
                        let word = if g.hardening_now(b) { "hardening" } else { "hardened" };
                        self.hud.alert(&format!("Wall {word} to {hp:.0} health a cell"), Some(bd.at), theme::GOOD);
                    } else if bd.kind == Kind::Turret {
                        let f = g.rules.build.render_food;
                        self.hud.alert(&format!("Turret renders: {f:.2} food per slime killed near it"), Some(bd.at), theme::GOOD);
                    } else {
                        let rate = g.pump_draw(b) * g.pump_yield(b);
                        self.hud.alert(&format!("Pump upgraded to level {}: {rate:.0} food a second", g.buildings[b].level), Some(bd.at), theme::GOOD);
                    }
                }
            }
            SWITCH => {
                g.apply(Cmd::Toggle(b));
            }
            // It repairs itself, no soldier needed (owner 2026-11-28
            // 22:10Z); pressed again, it stops. Until then a squad walked
            // over and mended it.
            REPAIR => {
                let on = !g.repairing(b);
                let price = g.repair_price(b);
                if g.apply(Cmd::Repair(b as u32, on)) {
                    let g = self.game.as_ref().unwrap();
                    // Ordered with slime at it (owner 2026-12-04): it
                    // waits and starts by itself.
                    if on && g.repair_held(b) {
                        self.hud.alert(&format!("The {what} will mend once the slime leaves it, about {price:.0} food"), Some(bd.at), theme::GOOD);
                    } else if on {
                        let health = health_line(g, b);
                        self.hud.alert(&format!("Repairing the {what}: {health}, about {price:.0} food as it mends"), Some(bd.at), theme::GOOD);
                    } else {
                        self.hud.alert(&format!("Stopped repairing the {what}"), Some(bd.at), theme::TEXT);
                    }
                }
            }
            REFIT => {
                let Some(slot) = bd.slot else { return };
                let others: Vec<usize> = g.refits(b).into_iter().filter(|&s| s != slot as usize).collect();
                let Some(n) = others.iter().copied().find(|&s| s > slot as usize).or_else(|| others.first().copied()) else { return };
                if g.apply(Cmd::Refit(b as u32, n as u8)) {
                    let d = g.design_at(b).map_or_else(String::new, |d| d.line());
                    self.hud.alert(&format!("Refitted this {what}: {d}"), Some(bd.at), theme::GOOD);
                }
            }
            // The loadout panel, on its design's loadout (as H, paused).
            EDIT_LOADOUT => {
                let Some(l) = bd.slot.and_then(|s| self.args.run.as_ref()?.quick.get(s as usize).copied()) else { return };
                self.open_loadouts();
                if let Some(r) = self.run.as_mut() {
                    if r.edit(l) {
                        self.show_shop();
                    }
                }
            }
            // The run's next loadout, round from the last to the first;
            // one that follows the default goes on after the default.
            TURRET_LOADOUT => {
                let Some(r) = self.args.run.as_ref() else { return };
                // The default, then each loadout, then the default again: a
                // turret back on the default follows "Turrets use this"
                // (review, 2026-11-20).
                let next = match bd.loadout {
                    None => Some(0),
                    Some(l) if (l as usize) + 1 < r.loadouts.len() => Some(l as usize + 1),
                    Some(_) => None,
                };
                let cmd = match next {
                    Some(l) => Cmd::TurretLoad(b as u32, Some(l as u8), Some(rounds::Deck::new(&r.turret_deck_of(l)))),
                    None => Cmd::TurretLoad(b as u32, None, None),
                };
                if g.apply(cmd) {
                    // Its loadout's gun too (2026-11-27).
                    if let Some(l) = next.filter(|_| bd.kind == Kind::Turret) {
                        g.apply(Cmd::TurretArm(b as u32, r.turret_gun_of(l)));
                    }
                    let l = next.unwrap_or(r.turret_loadout);
                    let names: Vec<String> = r.turret_deck_of(l).iter().map(|c| c.title()).collect();
                    let cards = if names.is_empty() { "no cards, plain shots".to_string() } else { names.join(", ") };
                    let tag = if next.is_none() { ", the turrets' default" } else { "" };
                    let gun = if bd.kind == Kind::Turret { format!(" with its {}", r.turret_gun_of(l).map_or("rifle", |g| g.kind.name())) } else { String::new() };
                    self.hud.alert(&format!("This {what} fires {}{tag}{gun}: {cards}", r.loadout_name(l)), Some(bd.at), theme::GOOD);
                }
            }
            _ => {}
        }
    }

    pub(super) fn hud_events(&mut self, events: Vec<HudEvent>, event_loop: &ActiveEventLoop) {
        for ev in events {
            match self.hud_event(ev) {
                Ok(true) => {
                    self.save_run();
                    event_loop.exit();
                }
                Ok(false) => {}
                Err(e) => return self.fail(event_loop, e),
            }
        }
    }

    /// What one HUD event does to the game and the window; true to quit.
    /// Apart from `hud_events` (2026-11-12) so the smoke test's hand can
    /// press every command on the card as a player does (`press_every`).
    pub(super) fn hud_event(&mut self, ev: HudEvent) -> Result<bool, String> {
        let sel = self.living(&self.controls.selected);
        // (The block keeps the arms where they stood inside the loop, so
        // the threads adding commands merge without re-indenting.)
        {
            match ev {
                HudEvent::SelectOnly(k) => {
                    self.controls.selected = vec![k];
                    self.larder_sel = false;
                }
                HudEvent::Deselect(k) => self.controls.selected.retain(|&q| q != k),
                HudEvent::TwistPill => self.call_wave(),
                // The top bar's wrench (owner 2026-12-05).
                HudEvent::RepairMode => self.set_repair_mode(!self.repair_mode),
                // The end card's difficulty rating (owner 2026-12-07
                // 19:05Z), a `rate` line in the play log at the round's end
                // second; a second pick is another line, the last one
                // counts (`research/difficulty`).
                HudEvent::Rate(n) => {
                    let t = self.game.as_ref().map_or(0.0, |g| g.time());
                    Self::log_write(&self.log_path, &format!("rate t={t:.0} n={n}\n"));
                }
                ev @ (HudEvent::Squad(_) | HudEvent::SquadInto(_) | HudEvent::SquadLink(_) | HudEvent::SquadSplit | HudEvent::SquadSplitOff(_) | HudEvent::SquadSplitHurt(_) | HudEvent::SquadCombine | HudEvent::SquadFree) => self.squad_panel_event(ev),
                HudEvent::Group(g) => self.controls.selected = self.living(&self.controls.groups[g].clone()),
                HudEvent::Idle => {
                    let after = self.controls.selected.first().copied();
                    if let Some(k) = self.next_idle(after).or_else(|| self.next_idle(None)) {
                        self.controls.selected = vec![k];
                        if let Some(s) = self.game.as_ref().map(|g| g.soldiers[k]) {
                            self.camera.centre_on((s.x, s.y));
                        }
                    }
                }
                HudEvent::Menu(MenuItem::Opened) => {
                    self.menu_paused = self.paused;
                    self.paused = true;
                }
                HudEvent::Menu(MenuItem::Resume) => self.paused = self.menu_paused,
                HudEvent::Menu(MenuItem::Restart) => {
                    self.drop_planet_here();
                    // An endless game starts again from nothing: what its
                    // shops sold lives in the run, and a restart kept it
                    // all at wave 0 (the adversarial review, 12-01: buy at
                    // wave 5, restart when the beacon is low, farm).
                    if let Some(seed) = self.run.as_ref().filter(|r| r.endless).map(|r| r.seed) {
                        // And its save goes: Endless on the menu would
                        // carry on the game given up.
                        self.drop_endless();
                        let r = Run::endless(seed);
                        self.run = Some(r.clone());
                        self.args.run = Some(r);
                    }
                    self.start()?;
                    self.paused = false;
                }
                HudEvent::Menu(MenuItem::MainMenu) => {
                    // Mid-planet in a run: the planet as it stands, for
                    // "Back to the run" (save and resume A, `resume.rs`).
                    self.save_planet();
                    self.back_to_menu()?
                }
                HudEvent::Menu(MenuItem::Continue) => self.carry_on()?,
                HudEvent::Menu(MenuItem::EndRun) => self.end_run_mid_planet()?,
                HudEvent::Menu(MenuItem::SkipPlanet) => self.skip_planet_mid()?,
                // The pause menu's Experiments page (Look and interface,
                // 2026-11-19; `experiments.rs`).
                HudEvent::Experiment { row, choice } => self.pick_experiment(row, choice)?,
                HudEvent::Menu(MenuItem::Quit) => {
                    self.save_replay();
                    self.save_planet();
                    return Ok(true);
                }
                HudEvent::Command { id } => match id {
                    NEXT_ROUND => self.next_round(),
                    CANCEL_BUILD | DEMOLISH | UPGRADE | SWITCH | TURRET_LOADOUT | REPAIR | REFIT | EDIT_LOADOUT => self.building_action(id),
                    HEAL_ORDER => self.squad_heal(),
                    FORM_PAGE => (self.form_page, self.build_page, self.tools_page) = (true, false, false),
                    F_BACK => self.form_page = false,
                    F_BLOB..=F_COLUMN | F_ARC => {
                        // A shape: the page stays open, so each can be tried
                        // in turn (T, Esc or Back close it).
                        if let Some(f) = form_of(id) {
                            self.squad_formation(Some(f), None);
                        }
                    }
                    // The squad mode's fire button: defend and free; Hold
                    // fire is its own toggle (owner 2026-11-21 05:04Z). A
                    // held soldier keeps holding and fires the new mode once
                    // let go.
                    FIRE if self.sq.is_some() => self.squad_fire_mode(&sel),
                    HOLD_FIRE if self.sq.is_some() => self.squad_hold_fire(&sel),
                    // The fire button (Card 2): hold, defend, free, round
                    // again; a mixed selection goes to the stance after the
                    // first soldier's.
                    FIRE => {
                        if let Some(g) = self.game.as_mut() {
                            let next = match sel.first().map(|&k| g.soldiers[k].stance) {
                                Some(Stance::HoldFire) => Stance::Defend,
                                Some(Stance::Defend) => Stance::Free,
                                _ => Stance::HoldFire,
                            };
                            for &k in &sel {
                                g.apply(Cmd::Stance(k, next));
                            }
                            self.hud.alert(&format!("Fire: {}", stance_name(next)), None, theme::TEXT);
                        }
                    }
                    STOP => self.order_all(&sel, |_| Order::Hold),
                    HOLD_FIRE | DEFEND | FREE => {
                        let st = match id {
                            HOLD_FIRE => Stance::HoldFire,
                            DEFEND => Stance::Defend,
                            _ => Stance::Free,
                        };
                        if let Some(g) = self.game.as_mut() {
                            for &k in &sel {
                                g.apply(Cmd::Stance(k, st));
                            }
                        }
                    }
                    SOW | ROAD => {
                        // A toggle on the selected soldiers: on for all unless
                        // all already do it, then off.
                        let t = if id == SOW { Task::Feed } else { Task::Road };
                        if let Some(gd) = self.game.as_mut().and_then(|g| g.world.garden.as_mut()) {
                            let on = !sel.iter().all(|&k| gd.tasks.get(k) == Some(&t));
                            for &k in &sel {
                                gd.set_task(k, if on { t } else { Task::None });
                            }
                        }
                    }
                    BUILD_PAGE => self.build_page = true,
                    BACK => self.build_page = false,
                    TOOLS_PAGE => self.tools_page = true,
                    T_BACK => self.tools_page = false,
                    LURES => {
                        if let Some(g) = self.game.as_mut() {
                            let lures: Vec<usize> = (0..g.buildings.len()).filter(|&k| g.buildings[k].alive && matches!(g.buildings[k].kind, Kind::Lure | Kind::Siren)).collect();
                            // All on if any is off, else all off.
                            let on = lures.iter().any(|&k| !g.buildings[k].on);
                            for k in lures {
                                if g.buildings[k].on != on {
                                    g.apply(Cmd::Toggle(k));
                                }
                            }
                        }
                    }
                    BUY => {
                        if let Some(g) = self.game.as_mut() {
                            // With training on (`Rules::recruit_time`) the
                            // soldier joins later, and its alert comes then
                            // (`App::trained_alerts`); the queue shows on the
                            // button and the top bar.
                            if g.apply(Cmd::Buy) && g.training.is_empty() {
                                let s = *g.soldiers.last().unwrap();
                                let what = if g.rules.squads { "A soldier has joined your squad" } else { "A soldier has joined at your base" };
                                self.hud.alert(what, Some((s.x, s.y)), theme::GOOD);
                            }
                        }
                    }
                    _ => {}
                },
                // Right click on Buy a soldier: the last one queued is
                // called off and paid back (owner 2026-12-04).
                HudEvent::CommandRight { id: BUY } => {
                    if let Some(g) = self.game.as_mut() {
                        let back = g.training.iter().rev().find(|r| r.squad == g.trainer()).map(|r| r.paid);
                        if g.apply(Cmd::Unbuy) {
                            let what = format!("Soldier called off: {:.0} food back", back.unwrap_or(0.0));
                            self.hud.alert(&what, None, theme::GOOD);
                        } else {
                            self.hud.alert("No soldier in training to call off", None, theme::WARN);
                        }
                    }
                }
                HudEvent::CommandRight { .. } => {}
                // In the squad mode the card's orders go to the controlled
                // squad as one (`Cmd::SquadOrder`), as its right click does;
                // given soldier by soldier, a squad on the move took them
                // back at its next step (bug sweep, 2026-11-14).
                HudEvent::Point { id: HARVEST, at } if self.squad_order(Order::Clear(at.0, at.1)) => {}
                HudEvent::Point { id: HARVEST, at } => self.order_all(&sel, |_| Order::Clear(at.0, at.1)),
                HudEvent::Point { id: RALLY, at } => self.rally(at),
                // Guard (owner 2026-11-15 19:51Z, in Burn a line's place):
                // the squad as one, as its other orders, else each soldier.
                HudEvent::Point { id: GUARD, at } => {
                    if !self.squad_order(Order::Guard(at.0, at.1)) {
                        self.order_all(&sel, |_| Order::Guard(at.0, at.1));
                    }
                }
                // A then click: on the core's ring, attack the core; else
                // attack-move there.
                HudEvent::Point { id: ATTACK, at } => {
                    let Some(g) = &self.game else { return Ok(false) };
                    let on_core = (at.0 - g.core.0).hypot(at.1 - g.core.1) <= g.rules.core_r * g.world.scale() * 1.5;
                    let o = if on_core { Order::Attack } else { Order::Fight(at.0, at.1) };
                    if !self.squad_order(o) {
                        self.order_all(&sel, |_| o);
                    }
                }
                HudEvent::Point { id: CANCEL_BUILD, at } => {
                    if let Some(g) = self.game.as_mut() {
                        match g.ghost_at(at) {
                            Some(b) => {
                                let what = match g.buildings[b].kind {
                                    Kind::Wall { .. } => "wall",
                                    k => k.name(),
                                };
                                if g.apply(Cmd::Unbuild(b)) {
                                    let back = g.build_price(g.buildings[b].kind, g.buildings[b].at);
                                    self.hud.alert(&format!("Called off the {what}: {back:.0} food back"), Some(g.buildings[b].at), theme::GOOD);
                                }
                            }
                            None => self.hud.alert("No unfinished building there", None, theme::WARN),
                        }
                    }
                }
                // The pump card again on a pump rig still going up, or any
                // build card again on its unfinished building: back to
                // raising it, not a second placement (owner 2026-11-15).
                HudEvent::Point { id, at } if self.unfinished_for(id, at).is_some() => {
                    let b = self.unfinished_for(id, at).unwrap();
                    self.resume(&sel, b);
                }
                // The pump on a crystal that has one upgrades it.
                HudEvent::Point { id: PUMP, at } if self.game.as_ref().is_some_and(|g| g.pump_crystal(at).and_then(|c| g.pump_on(c)).is_some()) => {
                    if let Some(g) = self.game.as_mut() {
                        let b = g.pump_crystal(at).and_then(|c| g.pump_on(c)).unwrap();
                        let price = g.upgrade_price(b);
                        if g.apply(Cmd::Upgrade(b)) {
                            let rate = g.pump_draw(b) * g.pump_yield(b);
                            self.hud.alert(&format!("Pump upgraded to level {}: {rate:.0} food a second", g.buildings[b].level), Some(g.buildings[b].at), theme::GOOD);
                        } else {
                            let why = match price {
                                Some(p) => format!("Upgrading the pump costs {p:.0} food"),
                                None if !g.buildings[b].up() => "The pump is still being built".to_string(),
                                None => "The pump is at its top level".to_string(),
                            };
                            self.hud.alert(&why, None, theme::WARN);
                        }
                    }
                }
                // The turret card on a standing turret renders it (the
                // kill box pays, owner 2026-11-15: "only with an upgrade").
                HudEvent::Point { id: TURRET, at } if self.game.as_ref().is_some_and(|g| g.turret_at(at).is_some()) => {
                    if let Some(g) = self.game.as_mut() {
                        let b = g.turret_at(at).unwrap();
                        let price = g.upgrade_price(b);
                        if g.apply(Cmd::Upgrade(b)) {
                            let f = g.rules.build.render_food;
                            self.hud.alert(&format!("Turret renders: {f:.2} food per slime killed near it"), Some(g.buildings[b].at), theme::GOOD);
                        } else {
                            let why = match price {
                                Some(p) => format!("Rendering costs {p:.0} food"),
                                None if !g.buildings[b].up() => "The turret is still being built".to_string(),
                                None => "The turret already renders".to_string(),
                            };
                            self.hud.alert(&why, None, theme::WARN);
                        }
                    }
                }
                HudEvent::Point { id, at } if self.places(id).is_some() => {
                    // A run's turret buttons place their quick-build slot's
                    // design (2026-11-27, `quick_slot`).
                    let slot = quick_slot(id).filter(|_| self.args.run.is_some());
                    let kind = self.places(id).unwrap();
                    if let Some(g) = self.game.as_mut() {
                        let cmd = match slot {
                            Some(s) => Cmd::Place(s as u8, at),
                            None => Cmd::Build(kind, at),
                        };
                        if let Some(why) = g.build_blocked(kind, at) {
                            self.hud.alert(&format!("Can't build a {} there: {why}", kind.name()), None, theme::WARN);
                        } else if g.apply(cmd) {
                            self.builders(&sel);
                        }
                    }
                }
                HudEvent::Point { id: id @ (T_BLAST | T_MINE | T_GERM | T_GAS | T_PROVOKE | T_STILL), at } => {
                    let tool = match id {
                        T_BLAST => Tool::Blast(at),
                        T_MINE => Tool::Mine(at),
                        T_GERM => Tool::Germ(at),
                        T_PROVOKE => Tool::Provoke(at),
                        T_STILL => Tool::Still(at),
                        _ => Tool::Gas(at),
                    };
                    self.use_tool(tool);
                }
                HudEvent::Line { id: T_CORD, from, to } => self.use_tool(Tool::Cord(from, to)),
                // A door is a click on a wall (owner, 2026-11-21: "doors
                // should be created with just a click, not dragging"):
                // `Game::door_from_click` lays it along the wall there.
                HudEvent::Point { id: DOOR, at } => {
                    let click = self.game.as_ref().map(|g| g.door_from_click(at));
                    if click == Some(None) {
                        self.hud.alert("Click on a wall to put a door in it", None, theme::WARN);
                    }
                    if let (Some(g), Some(Some((from, to)))) = (self.game.as_mut(), click) {
                        let (a, b, host) = g.door_line(from, to);
                        let price = g.wall_price(a, b);
                        if !g.apply(Cmd::Door(from, to)) {
                            let why = if g.bank < price { format!("A door that long costs {price:.0} food") } else if let Some(why) = g.build_blocked(Kind::Wall { to: b }, a) { format!("Can't build a door there: {why}") } else { "Can't build a door there".to_string() };
                            self.hud.alert(&why, None, theme::WARN);
                        } else if host.is_none() || !g.buildings.last().is_some_and(|d| d.up()) {
                            self.builders(&sel);
                        }
                    }
                }
                HudEvent::Line { id: WALL, from, to } => {
                    // The drag as laid: stopped at rock, lapped into it
                    // (`Game::wall_snap`, owner 2026-11-30).
                    let snapped = self.game.as_ref().map(|g| g.wall_snap(from, to));
                    if snapped == Some(None) {
                        self.hud.alert("Can't build a wall there: only rock or water under this line", None, theme::WARN);
                    }
                    if let (Some(g), Some(Some((from, to)))) = (self.game.as_mut(), snapped) {
                        let price = g.wall_price(from, to);
                        if !g.apply(Cmd::Wall(from, to)) {
                            let why = if g.bank < price { format!("A wall that long costs {price:.0} food") } else if let Some(why) = g.build_blocked(Kind::Wall { to }, from) { format!("Can't build a wall there: {why}") } else { "Can't build a wall there".to_string() };
                            self.hud.alert(&why, None, theme::WARN);
                        } else {
                            self.builders(&sel);
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(false)
    }

    /// Uses a toolkit tool now, between steps (a running step finishes
    /// first, as a command does), and says why not if it can't.
    pub(super) fn use_tool(&mut self, t: Tool) {
        if self.game.as_ref().is_some_and(|g| g.in_flight()) {
            if let Some(g) = self.game.as_mut() {
                g.finish_step();
            }
            self.catch_up();
        }
        let Some(g) = self.game.as_mut() else { return };
        // The squad mode: the commanded squad's device slot (`Cmd::Device`,
        // owner 2026-11-21 06:55Z), free, one at a time on its cooldown.
        if let Some(q) = g.active.filter(|_| g.rules.squads) {
            if matches!(t, Tool::Smell(..)) || g.apply(Cmd::Device(q as u8, t)) {
                return;
            }
            let (wait, _) = g.device_ready_in(q);
            let near = g.linked(q).into_iter().any(|r| g.kit.squad_thrower(g, r, slime_mould::mould::kit::Kit::aim(t)).is_some_and(|(_, n)| n));
            let r = g.kit.rules;
            let why = if wait > 0.0 {
                format!("The squad's device slot recharges: ready in {:.0} s", wait.ceil())
            } else if !near {
                format!("Too far: a soldier of the squad must be within {:.0} cells", r.reach)
            } else if matches!(t, Tool::Cord(..)) {
                format!("A cord is at most {:.0} cells long", r.cord_max)
            } else {
                "Not on open ground".to_string()
            };
            self.hud.alert(&why, None, theme::WARN);
            return;
        }
        let k = &g.kit;
        let at = match t {
            Tool::Blast(p) | Tool::Mine(p) | Tool::Germ(p) | Tool::Gas(p) | Tool::Provoke(p) | Tool::Still(p) => p,
            Tool::Cord(a, b) => ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
            Tool::Smell(..) => return,
        };
        let held = g.soldiers.iter().enumerate().any(|(i, s)| s.alive && k.held(i) > 0);
        let near = k.in_reach(g, at);
        let r = k.rules;
        if !g.use_tool(t) {
            let why = if !held {
                "No soldier holds a tool: soldiers take them at your base".to_string()
            } else if !near {
                format!("Too far: a soldier holding a tool must be within {:.0} cells", r.reach)
            } else if matches!(t, Tool::Cord(..)) {
                format!("A cord is at most {:.0} cells long, and needs the food", r.cord_max)
            } else {
                "Not enough food, or not on open ground".to_string()
            };
            self.hud.alert(&why, None, theme::WARN);
        }
    }

    pub(super) fn next_idle(&self, after: Option<usize>) -> Option<usize> {
        let g = self.game.as_ref()?;
        let idle: Vec<usize> = (0..g.soldiers.len()).filter(|&k| g.soldiers[k].alive && g.soldiers[k].order == Order::Hold).collect();
        let start = after.and_then(|a| idle.iter().position(|&k| k > a)).unwrap_or(0);
        idle.get(start).copied()
    }

    pub(super) fn key(&mut self, code: KeyCode, event_loop: &ActiveEventLoop) {
        match code {
            KeyCode::KeyP | KeyCode::Pause => {
                self.paused = !self.paused;
                // O, the key beside P, mutes everything until pressed again;
                // twice (2026-11-29) a mute on a pause read as the sound
                // cutting out, fixed only by a restart. Say so on each pause.
                if !self.sound_on && self.speaker.is_some() {
                    self.hud.alert("Sound is off: O turns it back on", None, theme::WARN);
                }
            }
            KeyCode::Tab => self.fast = !self.fast,
            KeyCode::KeyN if self.endless_on() => self.call_wave(),
            KeyCode::KeyN if self.args.run.is_some() => self.hud.alert("Beat this planet to reach the next", None, theme::WARN),
            KeyCode::KeyN => {
                // On a generated planet, N rolls a new one at the same depth;
                // one with its seed in the name (`planet:D:SEED`) goes on to
                // the next seed, as the name's seed wins over `seed=` (bug
                // check 11-15: N reloaded the same planet).
                if let Some(next) = self.args.map.as_deref().and_then(next_planet) {
                    self.name = next.clone();
                    self.args.map = Some(next);
                } else if self.args.map.as_deref().is_some_and(|m| slime_mould::mould::levelgen::spec_planet(m, 0).is_some()) {
                    self.args.seed = fresh_seed();
                } else {
                    let next = self.args.map.as_deref().and_then(|m| MAPS.iter().position(|&n| n == m)).map_or(0, |i| (i + 1) % MAPS.len());
                    self.args.map = Some(MAPS[next].to_string());
                    self.name = MAPS[next].to_string();
                }
                if let Err(e) = self.start() {
                    self.fail(event_loop, e);
                }
            }
            KeyCode::KeyH if self.shift => self.next_gun(),
            KeyCode::KeyH if self.ctrl => self.next_bullets(),
            KeyCode::KeyH => self.next_round(),
            KeyCode::KeyM => {
                if let Some(v) = self.view.as_mut() {
                    v.minimap = !v.minimap;
                }
            }
            // The scent view (owner 11-15 20:54Z: "Is there a way for me to
            // view the mold scent?"): the food scent and the trail, the two
            // fields the mould's walkers smell, over the dimmed world.
            KeyCode::F2 => {
                if let Some(v) = self.view.as_mut() {
                    v.scent = !v.scent;
                    let what = if v.scent { "Scent view: blue is food scent, pink is trail (F2 off)" } else { "Scent view off" };
                    self.hud.alert(what, None, theme::ACCENT);
                }
            }
            KeyCode::KeyK => {
                if let Some(l) = self.listener.as_mut() {
                    l.voice = !l.voice;
                    let what = if l.voice { "The slime's voice on" } else { "The slime's voice off" };
                    self.hud.alert(what, None, theme::ACCENT);
                }
            }
            KeyCode::KeyO => {
                self.sound_on = !self.sound_on;
                if let Some(sp) = self.speaker.as_mut() {
                    sp.send([master_now(self.sound_on)]);
                }
                let what = match (self.speaker.is_some(), self.sound_on) {
                    (false, _) => "No sound on this machine",
                    (true, true) => "Sound on",
                    (true, false) => "Sound off: O turns it back on",
                };
                // In the play log too, so a "cut-out" that was this key shows.
                let t = self.game.as_ref().map_or(0.0, |g| g.time());
                Self::log_write(&self.log_path, &format!("sound key t={t:.1} {}\n", if self.sound_on { "on" } else { "off" }));
                self.hud.alert(what, None, theme::ACCENT);
            }
            _ => {}
        }
    }
}

/// Load `n` of test bullets for `gun` (Ctrl+H, `ammo=N`): bullets rolled
/// for `depth` (`Ammo::roll`), each kept while the gun's budget and slots
/// take it (`rounds::fit_gun`); a plain bullet if none fits.
pub(super) fn bullet_load(gun: &Gun, seed: u64, n: u32, depth: u32) -> Vec<rounds::Card> {
    let base = seed.wrapping_mul(1_000_033) ^ ((n as u64) << 8);
    let mut cards: Vec<rounds::Card> = Vec::new();
    for j in 0..(4 * gun.slots as u64) {
        let mut more = cards.clone();
        more.push(rounds::Card::Ammo(rounds::Ammo::roll(base + j, depth)));
        if rounds::fit_gun(more.clone(), gun).is_ok() {
            cards = more;
        }
        if cards.len() >= gun.slots as usize {
            break;
        }
    }
    if cards.is_empty() {
        cards.push(rounds::Card::Plain);
    }
    cards
}

/// `planet:D:SEED` (and `planet:D:SEED:AREA`) with the seed one on, for N;
/// None for any other map, and for a planet without a seed in its name.
pub(super) fn next_planet(map: &str) -> Option<String> {
    let rest = map.strip_prefix("planet:")?;
    let mut words: Vec<String> = rest.split(':').map(String::from).collect();
    let seed: u64 = words.get(1)?.parse().ok()?;
    words[1] = seed.wrapping_add(1).to_string();
    Some(format!("planet:{}", words.join(":")))
}

/// A building's health for a repair's alert: "150 / 300 health", or a
/// wall's or door's cells as a share whole ("81% whole", `Game::worn`).
fn health_line(g: &Game<GpuWorld>, b: usize) -> String {
    let bd = g.buildings[b];
    match (bd.kind, g.worn.get(b).copied()) {
        (Kind::Wall { .. }, Some((lost, broken, n))) if n > 0 => {
            let whole = n as f32 * bd.max_hp;
            format!("{:.0}% whole", 100.0 * (whole - lost - broken as f32 * bd.max_hp).max(0.0) / whole)
        }
        _ => format!("{:.0} / {:.0} health", bd.hp, bd.max_hp),
    }
}
