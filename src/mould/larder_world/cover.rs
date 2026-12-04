//! **A squad at work, and healing** (the squad mode).
//!
//! A squad works when some of its members drain a crystal or raise a
//! building (`Squad::work`, set by `Cmd::SquadOrder`). Once a game second
//! (`cover_turn`) it is checked: once nobody is on the work any more it
//! starts what it has queued.
//!
//! **Lookouts are gone** (owner, 2026-11-21 05:04Z: "remove the feature
//! that some soldiers guard while harvesting"). From 2026-11-14 15:06Z
//! (`Cover`, the card's Lookouts: none, some, more) a share of a working
//! squad with slime within 30 cells stood guard on the slime's side of the
//! work, the workers worked faster to make up most of it (`work_boost`)
//! and fired at half rate (`work_fire`). Now every member works and fires
//! at its full rate; the squad's guns, the fire button and the Guard order
//! defend the work. Guards out past the work's edge were tried before and
//! reverted 2026-11-15 (they stood alone in the slime's film and died;
//! Reports/guards-2026-11-15).
//!
//! "Units should be able to heal but it cost energy, and requires units to
//! be idle for bit, maybe only near a captured crystal" (`heal`). Healing is
//! an order (`Cmd::Heal`, owner 2026-11-15 07:41Z: "Healing should be a
//! specific action"; it was automatic in #276): the squad stops, and each
//! member that has stood still, unbitten and not firing for `HealRules::wait`
//! seconds heals, paying `HealRules::cost` food a point from the bank, the
//! energy that builds: a full heal in 10 s by a crystal the player holds
//! (`Game::guarded`, the no-larder game's), in a minute anywhere else
//! (owner 15:49Z: "anywhere at a slower rate ... 10 Seconds near a held
//! crystal (for a full heal); a full minute away").
//!
//! **Huddle and hold** (owner 2026-12-03 22:56Z card, "Huddle and hold").
//! His two pains (22:47Z): a big squad told to heal by a crystal only
//! partly stood in its 10-cell reach, so he shuffled soldiers about; and
//! a squad on free fire shot at any slime in its 24-cell reach, each shot
//! holding its heal back a second, so in a short lull nobody healed
//! (his 12-03 planet 2 log: 9 soldiers 53 -> 59 health in 3 s, then
//! flat while the slime stood in reach; on planet 1 he set hold fire by
//! hand). Now Heal near a crystal that could be held (`huddle_crystal`)
//! sends each member to its own place packed round the crystal's rim at
//! the tightest gap (`huddle_places`), the nearest places first, so a
//! squad of 30 or 40 all stand in reach; and a healing squad on free fire
//! only defends (`Game::stance_of`: Stance::Defend, slime within
//! `Rules::defend` or on it), so only the soldiers the slime reaches
//! fire and pause. Not cheap on purpose: a soldier fighting still does
//! not heal, and slime over the crystal (more than `Rules::guard_walkers`)
//! drops everyone to the slow rate. Turned down: a squad-wide fast rate
//! once half stand by the crystal (no movement to see; card option 2),
//! and healing on its own whenever it is calm (crystals become free
//! repair stations).

use super::*;
use super::squads::{hex_point, nearest_first};

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HealRules {
    /// Health a second while resting by a held crystal (a soldier has
    /// `Rules::hp`, 100: 10 a second is a full heal in 10 s); 0: off.
    pub rate: f32,
    /// Health a second while resting anywhere else (1.67: a full heal in a
    /// minute).
    pub away: f32,
    /// Game seconds still, unbitten and not firing before it starts (3 while
    /// it was automatic; 1 once it was an order).
    pub wait: f32,
    /// Food from the bank a point of health.
    pub cost: f32,
    /// Dish cells past a held crystal's rim that count as by it.
    pub near: f32,
    /// Dish cells from a crystal's rim to the squad's middle within which
    /// Heal packs the squad round it (`Game::huddle_crystal`); 0: it heals
    /// where it stands, as before 2026-12-03.
    pub huddle: f32,
    /// A healing squad on free fire only defends (`Game::stance_of`);
    /// false: it fires as its stance says, as before 2026-12-03.
    pub hold: bool,
    /// How the window shows a soldier healing (owner 12-04, "Healing needs
    /// an animation. Show me a few example mock ups"): 0 glow, 1 threads
    /// from the crystal, 2 motes, 3 threads by a held crystal and motes
    /// everywhere (the owner's pick, 12-04 17:25Z; the default); Shift+L
    /// picks the next in play. A look
    /// only: the game never reads it.
    pub look: u8,
    /// The styles for look 3 (owner 12-04 18:53Z, after rejecting the
    /// threads and motes: "They need to look like energy streaming in, not
    /// an alien tentacle attaching to their brains ... little colorful
    /// sparkles/pixel effects, not bugs flying around them"). `stream`, the
    /// energy from a held crystal: 0 Draw (specks lifting off the crystal
    /// and homing in), 1 Beam (a soft straight beam, pulses running in),
    /// 2 Flow (a river of light dust). `spark`, any healing: 0 Twinkle
    /// (four-point glints flaring in place), 1 Pluses (pixel crosses
    /// rising), 2 Confetti (pixel bursts in several colours). Shift+L and
    /// Ctrl+L pick the next in play. Looks only.
    pub stream: u8,
    pub spark: u8,
}

impl Default for HealRules {
    fn default() -> Self {
        HealRules { rate: 10.0, away: 100.0 / 60.0, wait: 1.0, cost: 0.25, near: 10.0, huddle: 30.0, hold: true, look: 3, stream: 0, spark: 0 }
    }
}

impl<W: World> Game<W> {
    /// Once a game second: each working squad that is done (nobody on its
    /// work any more: the crystal ran dry, the building stands, or the
    /// player sent them elsewhere) starts what it has queued. A squad most
    /// of whose members took up the same work on their own (auto-harvest, a
    /// builder taking a ghost) works it as if it had been ordered to.
    pub(super) fn cover_turn(&mut self) {
        if !self.rules.squads {
            return;
        }
        // A healing squad whose members are all whole is done.
        for q in self.live_squads() {
            if self.squads[q].heal && self.members(q).iter().all(|&k| self.soldiers[k].hp >= self.rules.hp) {
                self.squads[q].heal = false;
            }
        }
        // Huddle places of squads no longer healing go, so a soldier
        // taking a dead one's slot never walks to an old place.
        for k in 0..self.huddle.len().min(self.soldiers.len()) {
            if self.huddle[k].is_some() && !self.squads.get(self.soldiers[k].squad as usize).is_some_and(|q| q.heal) {
                self.huddle[k] = None;
            }
        }
        for q in self.live_squads() {
            let sq = self.squads[q];
            if sq.work.is_some() || sq.dest.is_some() || sq.steer != (0.0, 0.0) {
                continue;
            }
            let m = self.members(q);
            let o = self.soldiers[m[0]].order;
            if matches!(o, Order::Clear(..) | Order::Build(_)) && 2 * m.iter().filter(|&&k| self.soldiers[k].order == o).count() > m.len() {
                self.squads[q].work = Some(o);
            }
        }
        for q in self.live_squads() {
            let Some(work) = self.squads[q].work else { continue };
            if !self.members(q).iter().any(|&k| self.soldiers[k].order == work) {
                self.squads[q].work = None;
                self.squad_next(q);
            }
        }
    }

    /// Healing, every step (`HealRules`): still, unbitten and not firing
    /// for `wait` seconds by a crystal the player holds.
    pub(super) fn heal(&mut self, k: usize, moved: f32, fired: bool, dt: f32) {
        let h = self.rules.heal;
        let s = self.soldiers[k];
        // Only a squad told to heal (`Cmd::Heal`; owner 2026-11-15 07:41Z:
        // "Healing should be a specific action"). From #276 to then any
        // soldier still, unbitten and not firing for `wait` seconds healed
        // on its own, harvesters and builders at work too, spending food
        // the player never chose to spend.
        if !self.rules.squads || !self.squads[s.squad as usize].heal {
            self.soldiers[k].rest = 0.0;
            return;
        }
        if moved > 0.05 * self.s() || s.touching > 0 || fired {
            self.soldiers[k].rest = 0.0;
            return;
        }
        self.soldiers[k].rest = s.rest + dt;
        if s.rest + dt < h.wait || s.hp >= self.rules.hp || self.bank <= 0.0 {
            return;
        }
        let sc = self.s();
        let by = self.guarded.iter().any(|&i| {
            let (c, _) = self.world.crystals()[i];
            (s.x - c.0).hypot(s.y - c.1) <= self.world.crystal_r(i) + h.near * sc
        });
        let rate = if by { h.rate } else { h.away };
        if rate <= 0.0 {
            return;
        }
        let gain = (rate * dt).min(self.rules.hp - s.hp).min(self.bank / h.cost.max(1e-6));
        self.soldiers[k].hp += gain;
        self.pay(Paid::Heal, gain * h.cost);
        self.spent += gain * h.cost;
        self.healed += gain;
    }

    /// The crystal squad `q` packs round when told to heal (`Cmd::Heal`):
    /// the nearest with charge left (not a sealed nest) whose rim is
    /// within `HealRules::huddle` of the squad's middle and with no more
    /// slime on it than lets it be held (`Rules::guard_walkers`, as
    /// `guard_pay`), so the squad walks only where the fast rate can come.
    /// None where no crystal can heal fast (the larder game, guarding off).
    pub(super) fn huddle_crystal(&self, q: usize) -> Option<usize> {
        let (h, r) = (self.rules.heal, self.rules);
        if !r.squads || h.huddle <= 0.0 || h.rate <= 0.0 || r.larder || r.guard <= 0.0 {
            return None;
        }
        let m = self.middle(q)?;
        let sc = self.s();
        let cs = self.world.crystals();
        cs.iter()
            .enumerate()
            .filter(|&(i, &(_, charge))| charge > 0.0 && !self.sealed(i))
            .map(|(i, &(c, _))| (i, c, (m.0 - c.0).hypot(m.1 - c.1) - self.world.crystal_r(i)))
            .filter(|&(i, c, d)| d <= h.huddle * sc && self.world.walkers_in(c, self.world.crystal_r(i) + sc) <= r.guard_walkers)
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
            .map(|(i, ..)| i)
    }

    /// Up to `n` places packed round crystal `i`'s rim, fine cells, nearest
    /// first: the blob's rows (`hex_point`) round its middle at the
    /// tightest gap, each on open ground clear of the rim with a straight
    /// walk in to the rim, so none stands behind rock or a wall.
    pub(super) fn huddle_places(&self, i: usize, n: usize) -> Vec<(f32, f32)> {
        let sc = self.s();
        let (c, _) = self.world.crystals()[i];
        let gap = self.gap() * SPREADS[0] * sc;
        let least = self.world.crystal_r(i) + (RIM + 0.5 * self.gap()) * sc;
        let mut out = Vec::with_capacity(n);
        for j in 0..(16 * n + 256) {
            if out.len() == n {
                break;
            }
            let Some(o) = hex_point(j) else { break };
            let p = (c.0 + o.0 * gap, c.1 + o.1 * gap);
            let d = (p.0 - c.0).hypot(p.1 - c.1);
            if d < least || !self.standable(p.0, p.1) {
                continue;
            }
            let rim = (c.0 + (p.0 - c.0) / d * least, c.1 + (p.1 - c.1) / d * least);
            if self.walk_line(rim, p) {
                out.push(p);
            }
        }
        out
    }

    /// Hands squad `q`'s members their huddle places round crystal `i`
    /// (`huddle_places`), nearest pair first; with no crystal, none.
    pub(super) fn huddle_up(&mut self, q: usize, i: Option<usize>) {
        let m = self.members(q);
        if self.huddle.len() < self.soldiers.len() {
            self.huddle.resize(self.soldiers.len(), None);
        }
        for &k in &m {
            self.huddle[k] = None;
        }
        let Some(i) = i else { return };
        let places = self.huddle_places(i, m.len());
        let at: Vec<(f32, f32)> = m.iter().map(|&k| (self.soldiers[k].x, self.soldiers[k].y)).collect();
        for (j, r) in nearest_first(&at, &places).into_iter().enumerate() {
            self.huddle[m[j]] = r.map(|r| places[r]);
        }
    }

    /// Where soldier `k` walks while its squad heals: its huddle place
    /// (`huddle_up`), if it has one.
    pub(super) fn huddle_goal(&self, k: usize) -> Option<(f32, f32)> {
        let q = self.soldiers.get(k)?.squad as usize;
        if !self.rules.squads || !self.squads.get(q).is_some_and(|sq| sq.heal) {
            return None;
        }
        self.huddle.get(k).copied().flatten()
    }

    /// Whether squad `q` is healing packed round a crystal (the window's
    /// alert).
    pub fn huddling(&self, q: usize) -> bool {
        self.members(q).iter().any(|&k| self.huddle_goal(k).is_some())
    }
}
