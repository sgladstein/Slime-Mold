//! Builders raising buildings and walls over time. Moved out of
//! `larder_world.rs` unchanged (C9, 2026-11-14).

use super::*;

/// A wall's raise time counts once per this many dish cells of length.
pub const WALL_RAISE_LEN: f32 = 10.0;
/// Walkers more on one side of a wall than the other that make the other
/// its home side (`Game::wall_home`).
pub const WALL_SLIME: u32 = 5;
/// How far each side of a wall `wall_home` looks for slime and soldiers, dish
/// cells at least (half the wall's length if longer).
pub const WALL_LOOK: f32 = 8.0;
/// How far a wall rises while a soldier stands in its footprint
/// (`build_turn`): its last sliver waits for them to step out.
pub const WALL_WAIT: f32 = 0.995;
/// Game seconds a wall's last sliver waits for its footprint to clear
/// (`build_turn`; the wall's `Building::ready` holds when it began).
pub const WALL_WAIT_SECS: f32 = 4.0;
/// A building at or over this share of its health counts as whole: no
/// repair site (`Game::hurt`), and a mend that reaches it ends whole.
pub const REPAIR_FULL: f32 = 0.995;
/// A wall with no rubble counts as worn once its cells have lost this much
/// health together, as a share of one cell's full health (`Game::hurt`).
pub const WALL_WORN: f32 = 1.0;
/// Seconds a building or wall must go unhurt before it can be mended (the
/// owner, 2026-11-28 17:35Z: "You probably shouldn't be able to repair
/// while it is actively being attacked").
pub const REPAIR_CALM: f32 = 3.0;
/// Dish cells past a building's footprint (a wall's half width) where
/// slime stops it mending or hardening (`Game::slime_near`). The owner,
/// 2026-11-30 17:24Z: a wall worn right through was no longer "attacked",
/// so it could be repaired with the slime sitting on its rubble (and the
/// rebuilt rubble pushed the slime out): "proximity to slime should be
/// what causes building to not repair, not specifically being attacked".
pub const REPAIR_NEAR: f32 = 2.0;
/// Walkers within `REPAIR_NEAR` that count as slime there: a stray one or
/// two passing by doesn't stop the work.
pub const REPAIR_SLIME: u32 = 3;

/// Game seconds between reads of a whole wall's wear while it is kept
/// mended (`Game::repair_turn`): one read of its rows on the GPU, so a
/// kept wall notices a raid's bites within this long, never every step.
pub const KEEP_LOOK: f32 = 2.0;

/// Seconds a building takes to repair itself from nothing to whole (a wall
/// per `WALL_RAISE_LEN` of its length; `Game::repair_secs`). Owner
/// 2026-11-28 22:10Z: repair was "WAY too fast" with soldiers stacking on
/// it (each nearby builder mended a whole building in 8 s, eight of them
/// in 1 s). Now a pump that lost a quarter is whole in 5 s, crowd or none.
pub const REPAIR_SECS: f32 = 20.0;

/// A wall's wear read this many seconds after the last read, or sooner,
/// and higher, counts as an attack (`Game::wall_check`); after a longer gap
/// the rise is old news.
const WEAR_FRESH: f32 = 5.0;

impl<W: World> Game<W> {
    /// Where soldier `k` stands to raise building `b` (fine cells): beside
    /// it, or for a wall the nearest point of its line; None once it stands
    /// or is gone.
    /// A hurt standing building is no site: it repairs itself
    /// (`Cmd::Repair`, owner 2026-11-28 22:10Z). From 16:13Z to then its
    /// builders mended it, each at the pace it rose, so eight soldiers
    /// mended a pump in a second, and a right click meant only to walk a
    /// squad to a pump or wall set it repairing.
    pub(super) fn site(&self, k: usize, b: usize) -> Option<(f32, f32)> {
        self.buildings.get(b).filter(|bd| bd.alive && bd.built < 1.0)?;
        let s = self.soldiers[k];
        self.build_spot(b, (s.x, s.y))
    }

    /// Where someone at `from` goes to build `b`: beside it, or for a wall
    /// the nearest point of its line (`site`). The path marks use it too
    /// (owner 2026-11-29 05:58Z: they showed a wall's first end while the
    /// squad walked to its near end).
    pub fn build_spot(&self, b: usize, from: (f32, f32)) -> Option<(f32, f32)> {
        let bd = self.buildings.get(b)?;
        Some(match bd.kind {
            Kind::Wall { to } => nearest_on(bd.at, to, from),
            _ => bd.at,
        })
    }

    /// **Standing building `b` is hurt and can be repaired** (owner's card,
    /// 2026-11-28 16:13Z: "squad repair"): below `REPAIR_FULL` of its
    /// health, not a wall or door (their wear is in the ground's cells,
    /// `World::build_wall_hp`; a wall is hardened, not mended, for now).
    pub fn hurt(&self, b: usize) -> bool {
        self.buildings.get(b).is_some_and(|bd| {
            bd.up()
                && match bd.kind {
                    // A wall or door by its cells' wear as last read
                    // (`wall_check`; walls and doors since 2026-11-28 17:07Z).
                    Kind::Wall { .. } => self.worn.get(b).is_some_and(|w| w.1 > 0 || w.0 >= WALL_WORN * bd.max_hp),
                    // The endless mode's beacon does not mend: its price
                    // is infinite, so a repair showed "inf" and never paid
                    // (the review 12-01). Its health is the game's clock.
                    Kind::Beacon => false,
                    _ => bd.hp < REPAIR_FULL * bd.max_hp,
                }
        })
    }

    /// **Reads wall `b`'s wear from the world** into `Game::worn` (the
    /// owner, 2026-11-28 17:07Z: walls and doors repairable too). A read of
    /// its rows on the GPU: when it is clicked, right-clicked or mended,
    /// never every frame.
    pub fn wall_check(&mut self, b: usize) {
        let Some(bd) = self.buildings.get(b).copied().filter(|bd| bd.up() && matches!(bd.kind, Kind::Wall { .. })) else { return };
        let s = self.s();
        let (a, z) = self.wall_band(b);
        let wear = self.world.wall_wear_at((a.0 / s, a.1 / s), (z.0 / s, z.1 / s), self.rules.wall_width, bd.max_hp);
        if self.worn.len() <= b {
            self.worn.resize(b + 1, (0.0, 0, 0));
        }
        if self.worn_at.len() <= b {
            self.worn_at.resize(b + 1, 0);
        }
        // Worse than at a read a few seconds ago: the slime is on it.
        let now = self.world.ticks();
        let fresh = (WEAR_FRESH * self.rules.tps as f32) as u64;
        let need = |w: (f32, u32, u32)| w.0 + w.1 as f32 * bd.max_hp;
        let old = self.worn[b];
        if old.2 > 0 && now.saturating_sub(self.worn_at[b]) <= fresh && need(wear) > need(old) + 0.5 {
            if self.hit_at.len() <= b {
                self.hit_at.resize(b + 1, 0);
            }
            self.hit_at[b] = now.max(1);
        }
        self.worn[b] = wear;
        self.worn_at[b] = now;
    }

    /// **Building `b` took slime damage within `REPAIR_CALM` seconds**: no
    /// repair until it has been left alone that long (owner 17:35Z). A
    /// building by its own health's last fall; a wall by its wear rising
    /// between two reads (`wall_check`).
    pub fn attacked(&self, b: usize) -> bool {
        let now = self.world.ticks();
        self.hit_at.get(b).is_some_and(|&t| t > 0 && now.saturating_sub(t) < (REPAIR_CALM * self.rules.tps as f32) as u64)
    }

    /// **Slime is on or by building `b`** (owner 2026-11-30 17:24Z):
    /// `REPAIR_SLIME` walkers or more within `REPAIR_NEAR` dish cells of
    /// its footprint, a wall's along its whole line, rubble included. Read
    /// off the mould grid the rules already share (`World::mould_grid` at
    /// a dish cell a square, as of the last game second), so it costs no
    /// read-back of its own; only the cells round the building are summed.
    pub fn slime_near(&self, b: usize) -> bool {
        let Some(bd) = self.buildings.get(b) else { return false };
        let sc = self.s();
        let bin = (sc as usize).max(1);
        let Some(grid) = self.world.mould_grid(bin) else { return false };
        let (w, h) = self.world.size();
        let (gw, gh) = (w.div_ceil(bin), h.div_ceil(bin));
        let (a, z, r) = match bd.kind {
            Kind::Wall { to } => (bd.at, to, (self.rules.wall_width / 2.0 + REPAIR_NEAR) * sc),
            _ => (bd.at, bd.at, (self.rules.build.touch + REPAIR_NEAR) * sc),
        };
        let bf = bin as f32;
        let lo = |v: f32| ((v - r) / bf).floor().max(0.0) as usize;
        let hi = |v: f32, n: usize| (((v + r) / bf).ceil().max(0.0) as usize).min(n);
        let (x0, x1) = (lo(a.0.min(z.0)), hi(a.0.max(z.0), gw));
        let (y0, y1) = (lo(a.1.min(z.1)), hi(a.1.max(z.1), gh));
        let mut n = 0u32;
        for y in y0..y1 {
            for x in x0..x1 {
                let c = grid.get(y * gw + x).copied().unwrap_or(0);
                if c == 0 {
                    continue;
                }
                let p = ((x as f32 + 0.5) * bf, (y as f32 + 0.5) * bf);
                let q = nearest_on(a, z, p);
                if (p.0 - q.0).hypot(p.1 - q.1) <= r {
                    n += c;
                    if n >= REPAIR_SLIME {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Building `b`'s mending or hardening waits: slime on or by it
    /// (`slime_near`), or it was hurt within `REPAIR_CALM` s (`attacked`).
    pub fn held(&self, b: usize) -> bool {
        self.attacked(b) || self.slime_near(b)
    }

    /// Seconds until attacked building `b` can be mended, if it is.
    pub fn calm_left(&self, b: usize) -> Option<f32> {
        let t = *self.hit_at.get(b)?;
        let gone = self.world.ticks().saturating_sub(t) as f32 / self.rules.tps as f32;
        (self.attacked(b)).then(|| (REPAIR_CALM - gone).max(0.0))
    }

    /// A wall's health to mend, its whole health, and the health it held
    /// as placed (every cell at level 1's `wall_full`), as last read: lost
    /// health and rubble at full health a cell.
    ///
    /// **Repair is priced and paced by the placed wall's health** (the
    /// owner's card, 2026-11-28 17:56Z, "Fix repair, leave wall health",
    /// on the wall balance check): a health point mended costs what one
    /// cost to build (the wall's price buys its placed health, and each
    /// Harden level buys that again), and a builder mends the placed
    /// wall's health over its raise time at any level. #935's first cut
    /// priced and paced it by the whole (hardened) health, so a level-4
    /// wall mended at a quarter of the food a health point and four times
    /// as fast: on planet 3 one builder out-mended a raid's ~100 a second
    /// on a plain wall twice over, 8x on a hardened one.
    fn wall_need(&self, b: usize) -> (f32, f32, f32) {
        let full = self.buildings[b].max_hp;
        let (lost, broken, n) = self.worn.get(b).copied().unwrap_or((0.0, 0, 0));
        (lost + broken as f32 * full, n as f32 * full, n as f32 * self.wall_full(1))
    }

    /// Food to mend standing building `b` back to whole: the share of its
    /// price its lost health is (26 of 300 health on a 350-food turret,
    /// 30 food). Paid as the builders work (`build_turn`), not up front.
    pub fn repair_price(&self, b: usize) -> f32 {
        let bd = self.buildings[b];
        if matches!(bd.kind, Kind::Wall { .. }) {
            let (need, whole, placed) = self.wall_need(b);
            return self.build_price(bd.kind, bd.at) * need.min(whole) / placed.max(1.0);
        }
        if bd.kind == Kind::Beacon {
            return 0.0;
        }
        self.build_price(bd.kind, bd.at) * ((bd.max_hp - bd.hp) / bd.max_hp.max(1.0)).max(0.0)
    }

    /// Seconds until hurt building `b` is whole at the pace it repairs;
    /// None while it is not repairing, slime is on it, or it is whole.
    pub fn repair_left(&self, b: usize) -> Option<f32> {
        let bd = self.buildings.get(b).filter(|_| self.hurt(b) && self.repairing(b))?;
        let share = if matches!(bd.kind, Kind::Wall { .. }) {
            let (need, whole, placed) = self.wall_need(b);
            (need.min(whole) - self.mending.get(b).copied().unwrap_or(0.0)).max(0.0) / placed.max(1.0)
        } else {
            1.0 - bd.hp / bd.max_hp.max(1.0)
        };
        (bd.touching == 0 && !self.held(b)).then(|| share * self.repair_secs(b))
    }

    /// Building `b` is kept mended (`Cmd::Repair`): it mends whenever it
    /// is hurt and the slime has left it, until pressed off.
    pub fn repairing(&self, b: usize) -> bool {
        self.fixing.get(b).copied().unwrap_or(false)
    }

    /// Seconds building `b` takes to repair from nothing to whole:
    /// `BuildRules::repair`, a wall by its length as it rises (`raise_secs`;
    /// none when buildings rise at once, as in tests).
    pub fn repair_secs(&self, b: usize) -> f32 {
        let r = self.rules.build.raise;
        if r > 0.0 { self.rules.build.repair * self.raise_secs(b) / r } else { 0.0 }
    }

    /// **Tell building `b` to keep itself mended, or stop** (`Cmd::Repair`).
    /// Any standing building but the beacon starts, hurt or whole, slime
    /// at it or not (owner 2026-12-04 16:32Z: "I have to keep going back
    /// over and over to hope that slime isn't close enough and I can
    /// click the button"). Until then only a hurt one with no slime near
    /// could be told, and the order ended once it was whole, so it had to
    /// be given again after every raid. The work itself still waits while
    /// slime is at it (`held`, `mend`) and is still paid as it goes.
    pub(super) fn set_repair(&mut self, b: usize, on: bool) -> bool {
        if !self.buildings.get(b).is_some_and(|bd| bd.up() && bd.kind != Kind::Beacon) {
            return false;
        }
        if on {
            self.wall_check(b);
        }
        if self.fixing.len() <= b {
            self.fixing.resize(b + 1, false);
        }
        self.fixing[b] = on;
        true
    }

    /// Every building kept mended mends `dt` of its pace (`mend`) while
    /// hurt, and stays told once whole, so it mends again after the next
    /// raid (owner 2026-12-04); the order ends only when it is gone or
    /// pressed off. A whole kept wall has its wear read again every
    /// `KEEP_LOOK` s (its wear is in the world's cells, `wall_check`), not
    /// every step.
    pub(super) fn repair_turn(&mut self, dt: f32) {
        let now = self.world.ticks();
        let look = (KEEP_LOOK * self.rules.tps as f32) as u64;
        for b in 0..self.fixing.len() {
            if !self.fixing[b] {
                continue;
            }
            if !self.buildings[b].up() {
                self.fixing[b] = false;
                if let Some(m) = self.mending.get_mut(b) {
                    *m = 0.0;
                }
                continue;
            }
            if self.hurt(b) {
                self.mend(b, dt);
            } else {
                if let Some(m) = self.mending.get_mut(b) {
                    *m = 0.0;
                }
                if matches!(self.buildings[b].kind, Kind::Wall { .. }) && now.saturating_sub(self.worn_at.get(b).copied().unwrap_or(0)) >= look {
                    self.wall_check(b);
                }
            }
        }
    }

    /// Seconds a lone builder takes to raise building `b`
    /// (`BuildRules::raise`; a wall a raise per `WALL_RAISE_LEN` dish cells
    /// of its length, at least one).
    pub fn raise_secs(&self, b: usize) -> f32 {
        let bd = self.buildings[b];
        let r = self.rules.build.raise;
        match bd.kind {
            Kind::Wall { to } => r * ((bd.at.0 - to.0).hypot(bd.at.1 - to.1) / self.s() / WALL_RAISE_LEN).max(1.0),
            _ => r,
        }
    }

    /// A builder's turn (`Order::Build`): within reach of its site it
    /// raises the building `dt / raise_secs` (builders add up); once the
    /// building stands or is gone it takes its next order, else holds. And
    /// an idle soldier (holding with nothing queued) takes the nearest
    /// ghost within its range, so a ghost placed by an idle squad rises
    /// without another order (the census hands lay buildings with
    /// `Cmd::Build` alone).
    pub(super) fn build_turn(&mut self, k: usize, dt: f32) {
        let s = self.soldiers[k];
        let sc = self.s();
        if s.order == Order::Hold && s.queued == 0 {
            let reach = self.rules.range * sc;
            let near = (0..self.buildings.len())
                // Ghosts only: a repair spends food, so it is ordered
                // (as healing is, owner 2026-11-15 07:41Z).
                .filter(|&b| self.buildings[b].built < 1.0)
                .filter_map(|b| self.site(k, b).map(|p| (b, (p.0 - s.x).hypot(p.1 - s.y))))
                .filter(|&(_, d)| d <= reach)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((b, _)) = near {
                self.soldiers[k].order = Order::Build(b);
            }
            return;
        }
        let Order::Build(b) = s.order else { return };
        match self.site(k, b) {
            None => {
                if !self.next(k) {
                    self.soldiers[k].order = Order::Hold;
                }
            }
            Some(_) => {
                if self.at_site(k, b) {
                    let secs = self.raise_secs(b);
                    let mut amount = if secs > 0.0 { dt / secs } else { 1.0 };
                    // A wall doesn't close on a soldier still in its
                    // footprint: it waits at its last sliver while they
                    // step out to its home side (`goal_raw`), so nobody is
                    // shut in it and popped out on the slime's side.
                    // At most `WALL_WAIT_SECS`, though: a soldier that
                    // can't step out (held by another order) is not worth a
                    // wall that never stands; it walks out of the risen
                    // wall as before (`walk`). Its first cut waited for
                    // good, and on the Fork a guard whose post was past the
                    // line held the wall at its last sliver.
                    let bd = self.buildings[b];
                    if bd.built + amount >= 1.0 && self.wall_occupied(b) {
                        let now = self.world.ticks();
                        if bd.ready == 0 {
                            self.buildings[b].ready = now.max(1);
                        }
                        let waited = now.saturating_sub(self.buildings[b].ready) as f32 / self.rules.tps as f32;
                        if waited < WALL_WAIT_SECS {
                            amount = (WALL_WAIT - bd.built).max(0.0);
                        }
                    }
                    self.raise(b, amount);
                }
            }
        }
    }

    /// A step of hurt building `b` repairing itself: `dt / repair_secs` of
    /// its whole health, paid at its price's share as it goes. Slime on it
    /// stops the work, and so does a bank too low for the step; it waits.
    fn mend(&mut self, b: usize, dt: f32) {
        let bd = self.buildings[b];
        if matches!(bd.kind, Kind::Wall { .. }) {
            return self.mend_wall_turn(b, dt);
        }
        if bd.touching > 0 || self.held(b) {
            return;
        }
        let secs = self.repair_secs(b);
        let gain = if secs > 0.0 { bd.max_hp * dt / secs } else { bd.max_hp };
        let gain = gain.min(bd.max_hp - bd.hp).max(0.0);
        let cost = self.build_price(bd.kind, bd.at) * gain / bd.max_hp.max(1.0);
        if cost > self.bank {
            return;
        }
        self.pay_for(Paid::Repair, cost, b);
        self.spent += cost;
        self.repaired += cost;
        let hp = bd.hp + gain;
        // The last sliver rounds up, so a mended building ends whole.
        self.buildings[b].hp = if hp >= REPAIR_FULL * bd.max_hp { bd.max_hp } else { hp };
    }

    /// A step of wall or door `b` repairing itself (2026-11-28 17:07Z):
    /// its placed health (`wall_need`) over `repair_secs`, whatever its
    /// level. The work gathers in `Game::mending` and goes into the
    /// world a tenth of the wall at a time (one read and write of its
    /// rows), the most worn cells first; once its standing cells are whole
    /// its rubble is built again at full health (`wall_bands`, which
    /// evicts walkers there). Paid at its price's share as it lands.
    fn mend_wall_turn(&mut self, b: usize, dt: f32) {
        let (need, whole, placed) = self.wall_need(b);
        if whole <= 0.0 || placed <= 0.0 || need <= 0.0 || self.held(b) {
            return;
        }
        if self.mending.len() <= b {
            self.mending.resize(b + 1, 0.0);
        }
        let secs = self.repair_secs(b);
        self.mending[b] += if secs > 0.0 { placed * dt / secs } else { whole };
        if self.mending[b] < (0.1 * placed).min(need) {
            return;
        }
        // A fresh read first: worn since the last, the slime is at it, and
        // the work waits (owner 17:35Z).
        self.wall_check(b);
        if self.held(b) {
            self.mending[b] = 0.0;
            return;
        }
        let bd = self.buildings[b];
        let per_hp = self.build_price(bd.kind, bd.at) / placed;
        let budget = self.mending[b].min(self.bank.max(0.0) / per_hp.max(1e-6));
        self.mending[b] = 0.0;
        let s = self.s();
        let (a, z) = self.wall_band(b);
        let gave = self.world.mend_wall((a.0 / s, a.1 / s), (z.0 / s, z.1 / s), self.rules.wall_width, bd.max_hp, budget);
        let mut paid = gave * per_hp;
        // Standing cells whole: the rubble, at the health the bank still
        // pays for (a tenth of whole at least); the next steps mend it on
        // like any worn cell. Owner 2026-11-29 05:58Z: "I shouldn't have to
        // wait until I have the full amount of food. I should be able to
        // start repairing until i run out of food." Before, the rubble
        // waited for its whole price at once (a hardened wall's broken
        // cells cost four times a plain one's).
        let (lost, broken, _) = self.worn.get(b).copied().unwrap_or((0.0, 0, 0));
        if broken > 0 && gave + 1.0 >= lost {
            let per_cell = bd.max_hp * per_hp;
            let hp = (((self.bank - paid) / (broken as f32 * per_cell)).min(1.0) * bd.max_hp).max(0.0);
            if hp >= 0.1 * bd.max_hp {
                self.wall_bands_hp(b, hp);
                paid += broken as f32 * hp * per_hp;
            }
        }
        self.pay_for(Paid::Repair, paid, b);
        self.spent += paid;
        self.repaired += paid;
        self.wall_check(b);
    }

    /// How near site `p` of building `b` a builder stands, fine cells:
    /// (no nearer than this, raising from up to this). The far end is
    /// `BuildRules::reach` (past a crystal's rim for a ghost on one); the
    /// near end is a cell clear of the footprint (a wall: of half its
    /// width), so the ghost stays in sight and a wall can't shut its
    /// builder in.
    pub(super) fn build_band(&self, b: usize, p: (f32, f32)) -> (f32, f32) {
        let sc = self.s();
        let far = self.reach(p, self.rules.build.reach);
        let near = match self.buildings[b].kind {
            Kind::Wall { .. } => (self.rules.wall_width / 2.0 + 1.0) * sc,
            _ => (self.rules.build.touch + 1.0) * sc,
        };
        (near.min(0.5 * far), far)
    }

    /// Soldier `k` is close enough to ghost `b` to raise it: in reach
    /// (`build_band`), plus elbow room (`Rules::elbow`), so a builder a
    /// neighbour pushed a little back still raises (without it the one
    /// pushed back stood idle: two builders raised a turret in 56 ticks
    /// against one's 61).
    pub(super) fn at_site(&self, k: usize, b: usize) -> bool {
        let Some(p) = self.site(k, b) else { return false };
        let s = self.soldiers[k];
        let (_, far) = self.build_band(b, p);
        let elbow = self.rules.elbow.max(0.0) * self.rules.touch * self.s();
        (p.0 - s.x).hypot(p.1 - s.y) <= far + elbow
    }

    /// A side for wall `at`-`to` placed now (`Building::home`): a unit
    /// vector square to its line. The side with less slime by it, when the
    /// two differ by `WALL_SLIME` walkers or more (a wall goes up against
    /// the slime: the owner's "trapped with the slime"); else the larder's
    /// side; else the side most soldiers near it stand on.
    pub(super) fn wall_home(&self, at: (f32, f32), to: (f32, f32)) -> (f32, f32) {
        let sc = self.s();
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let l = dx.hypot(dy);
        if l < 1e-3 {
            return (0.0, 0.0);
        }
        let n = (-dy / l, dx / l);
        let mid = ((at.0 + to.0) / 2.0, (at.1 + to.1) / 2.0);
        let r = (l / 2.0).max(WALL_LOOK * sc);
        let probe = |sg: f32| self.world.walkers_in((mid.0 + sg * n.0 * r, mid.1 + sg * n.1 * r), r);
        let (plus, minus) = (probe(1.0), probe(-1.0));
        if plus.abs_diff(minus) >= WALL_SLIME {
            return if plus < minus { n } else { (-n.0, -n.1) };
        }
        // No slime to tell: the larder's side (where the squad came from),
        // or with the larder on the line itself, the side most soldiers
        // near it stand on. A majority vote first split ties badly: a squad
        // straddling the line by the mould went with its larger half.
        let side = |p: (f32, f32)| (p.0 - mid.0) * n.0 + (p.1 - mid.1) * n.1;
        let mut sg = side(self.larder);
        if sg.abs() < r {
            let near = r + self.rules.range * sc;
            let votes: i32 = self
                .soldiers
                .iter()
                .filter(|s| s.alive && (s.x - mid.0).hypot(s.y - mid.1) <= near)
                .map(|s| side((s.x, s.y)))
                .filter(|d| d.abs() > 1e-3)
                .map(|d| if d > 0.0 { 1 } else { -1 })
                .sum();
            if votes != 0 {
                sg = votes as f32;
            }
        }
        if sg < 0.0 {
            (-n.0, -n.1)
        } else {
            n
        }
    }

    /// How far `p` stands on wall `b`'s home side of its line, fine cells
    /// (negative past it); None for anything but a wall with a home side.
    pub(super) fn wall_side(&self, b: usize, p: (f32, f32)) -> Option<f32> {
        let bd = self.buildings.get(b)?;
        let Kind::Wall { .. } = bd.kind else { return None };
        if bd.home == (0.0, 0.0) {
            return None;
        }
        Some((p.0 - bd.at.0) * bd.home.0 + (p.1 - bd.at.1) * bd.home.1)
    }

    /// Whether a live soldier stands in wall ghost `b`'s footprint (its
    /// width and half a dish cell), so its cells would shut them in.
    pub(super) fn wall_occupied(&self, b: usize) -> bool {
        let bd = self.buildings[b];
        let Kind::Wall { to } = bd.kind else { return false };
        // A door's cells are ground to soldiers: one in it is not shut in.
        if bd.door {
            return false;
        }
        let r = (self.rules.wall_width / 2.0 + 0.5) * self.s();
        self.soldiers.iter().any(|s| {
            let q = nearest_on(bd.at, to, (s.x, s.y));
            s.alive && (q.0 - s.x).hypot(q.1 - s.y) < r
        })
    }

    /// Ghost `b`'s builders: (raising it now, ordered to it in all). The
    /// window's progress label reads it.
    pub fn raising(&self, b: usize) -> (usize, usize) {
        let mut n = (0, 0);
        for (k, s) in self.soldiers.iter().enumerate() {
            if s.alive && s.order == Order::Build(b) {
                n.1 += 1;
                n.0 += self.at_site(k, b) as usize;
            }
        }
        n
    }

    /// Seconds until ghost `b` stands at the rate it rises now (builders
    /// add up); None while nobody is raising it, or once it stands.
    pub fn raise_left(&self, b: usize) -> Option<f32> {
        let bd = self.buildings.get(b).filter(|bd| bd.alive && bd.built < 1.0)?;
        let (now, _) = self.raising(b);
        (now > 0).then(|| (1.0 - bd.built) * self.raise_secs(b) / now as f32)
    }
}
