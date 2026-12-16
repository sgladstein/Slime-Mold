//! **The squads' energy shields** (the owner, 2026-12-03, the shields
//! thread: "one energy bubble" round the squad, raised by a key (Space for
//! now), that "holds the slime off" and "stops everything trying to
//! attack you"; his own shots pass; bought in the shop and upgraded, no
//! catch but its price; slime already inside "stays there ... but
//! obviously nothing new can get in"; 22:43Z: the size limit must not push
//! tight squads, only "when you try and make your squad really large").
//!
//! The bubble is a field, not a drawn ring: every soldier of the squad
//! adds a soft bump `(1 - d²/R²)²` round it and the bubble is where the
//! sum is over `THRESHOLD`, holes filled, cut off at rock. `R` grows with
//! the squad's spread up to `ShieldRules::wide` (far past the widest step,
//! so every formation keeps one whole bubble); spread wider still, `R`
//! stops growing and the bubble pinches into one bubble a soldier. It is
//! shaped again every step from where the soldiers stand, so it follows
//! the squad round rock and through a change of formation.
//!
//! The engine holds the rule (`engine.wgsl`'s `shield_shut`, GPU only: the
//! owner's card, 11-17 19:21Z): a walker may not step or fly into a bubble
//! from outside it; a blocked one presses on the bubble, and each press
//! takes one from its charge (`Shield::pool`). A walker on its outer band
//! is pushed out, so a raised or moving bubble plows slime before it.
//! The bubble is up for a set time or till its charge is spent (it breaks),
//! then cools down.
//!
//! **The battery** (the owner, 2026-12-11 22:53Z: "it should be not relate
//! to damage at all. It should be fully timed ... a battery that recharges
//! so I can turn it on and off"; the default since, `ShieldRules::battery`;
//! the old shield above is the Experiments row `old_shield`). Space turns
//! the bubble on and off. On, it drains a second a second whatever presses
//! on it; off, it refills from where it stopped; it drops by itself only
//! when empty. Each squad has its own, kept as a share of full
//! (`Shield::charge`): a split leaves both halves the share and the state
//! (on stays on), a merge takes the size-weighted mean, so a bubble's
//! cover in soldier-seconds is neither made nor lost by splitting or
//! merging in any order, and k squads refill no more soldiers a second
//! than one. (Dividing the charge on a split instead, his "half a
//! charge", would throw half of it away on every split and merge back.)
//! It takes `least` of full to raise; Repulse and Pulse each pay seconds
//! of charge, so tapping Space cannot throw slime for nothing.
//!
//! **Run dry, wait for full** (the owner, 2026-12-15 14:40Z: "if you keep
//! the shield on until it fully runs out then you need to wait until it
//! fully recharges to use again"; `ShieldRules::dry_lock`): a battery that
//! ran empty (`Shield::broke`) cannot go on again until it is full; one
//! turned off by hand goes on again from `least`. So holding it to the end
//! costs its whole refill, and turning it off in time is the skill. A
//! split leaves both halves locked; a merge is locked when most of its
//! soldiers come from a locked squad.
//!
//! What the CPU writes a cell (`engine.wgsl`'s note on `SH_HEAD`): the slot
//! (squad + 1) in bits 0-3, bit 4 inside, bit 5 a dying bubble's inside
//! (drawn, not held), bits 8-15 the distance to the edge in quarter cells
//! (inside, or out to `HALO` outside), bits 16-23 the way out.

use super::*;

/// Where the summed bumps make a bubble.
pub const THRESHOLD: f32 = 0.3;
/// The quarter cells outside the edge the view's halo reads.
pub const HALO: u32 = 32;
/// The slots the engine's block has (slot 0 is the frame's own header).
pub const SLOTS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ShieldRules {
    /// The shop's level (`run::ITEMS` "shield"); 0 none.
    pub level: u8,
    /// Seconds a raised bubble stays up at level 1, and more a level.
    pub up: f32,
    pub up_per: f32,
    /// Its charge at level 1, walkers pressing on it (one press a blocked
    /// step), and times that a level.
    pub pool: f32,
    pub pool_per: f32,
    /// Seconds before it can be raised again at level 1, and fewer a level.
    pub cool: f32,
    pub cool_per: f32,
    /// The cooldown's share more after it broke.
    pub broke: f32,
    /// How far its edge stands past a soldier's touch, dish cells.
    pub margin: f32,
    /// The spread (against the tightest, `SPREADS`) it grows with up to;
    /// wider, it pinches into a bubble a soldier.
    pub wide: f32,
    /// Seconds it takes to swell to full once raised, and to fade once down.
    pub rise: f32,
    pub fade: f32,
    /// Its look (the view's: 0 lattice, 1 film, 2 arc fence, 3 motes);
    /// Film by default (the owner's pick, 12-04 06:48Z: "change shield to
    /// film"; Lattice until then).
    pub look: u8,
    /// Raise it on its own when the squad's soldiers are touched by this
    /// many walkers (0 never; the bots' and films' use, `shield_auto=`).
    pub auto: f32,
    /// Raise every squad's at these game seconds (films, `shield_at=`;
    /// 0 none), whatever it costs.
    pub at: f32,
    pub at_every: f32,
    /// **Pulse** (the shop's `shield_pulse`, 12-04; the owner's 12-03
    /// "a pulse on break"): its level, 0 none. When the bubble breaks
    /// (its charge spent, or broken by hand with Space), the slime inside
    /// it and pressing on it dies, out to `pulse_kill` dish cells a level
    /// past its skin, and the slime past that is thrown out `pulse_far`
    /// dish cells a level more.
    pub pulse: u8,
    pub pulse_kill: f32,
    pub pulse_far: f32,
    /// **Repulse** (the shop's `shield_push`, 12-04; "a push on raise"):
    /// its level, 0 none. Raising the bubble throws the slime inside it
    /// and round it straight out, `push_far` dish cells a level past the
    /// skin, killing none.
    pub push: u8,
    pub push_far: f32,
    /// How fast a thrown walker flies, x its step (`BurstRules::
    /// fling_speed`; a mortar's is 1.5).
    pub fling: f32,
    /// **The battery** (12-11, the module's note): 1 the default, 0 the
    /// old shield (`up`, `pool`, `cool`: timed, broken by pressing slime,
    /// then a cooldown; the Experiments row `old_shield`).
    pub battery: u8,
    /// A full battery's seconds at level 1, and more a level.
    pub cap: f32,
    pub cap_per: f32,
    /// Seconds an empty battery takes to fill at level 1, and fewer a level.
    pub refill: f32,
    pub refill_per: f32,
    /// The share of full it needs to be turned on.
    pub least: f32,
    /// Seconds of charge Repulse pays on raising and Pulse on lowering;
    /// either fires only when the battery can pay.
    pub push_cost: f32,
    pub pulse_cost: f32,
    /// With `auto` (the bots' and films' raise): seconds with no walker
    /// touching the squad before it is turned off again, and the share of
    /// full it waits for before going on (a film at `least` alone, planet
    /// 2: the bot ran it dry, then flicked it on for 0.8 s every 4 s).
    pub calm: f32,
    pub auto_least: f32,
    /// A battery run dry waits to be full before it goes on again
    /// (12-15, the module's note); 0 lets it go on from `least`, as 12-11.
    pub dry_lock: u8,
}

impl Default for ShieldRules {
    fn default() -> Self {
        ShieldRules {
            level: 0,
            up: 6.0,
            up_per: 2.0,
            pool: 6000.0,
            pool_per: 1.6,
            cool: 30.0,
            cool_per: 4.0,
            broke: 0.5,
            margin: 1.5,
            wide: 5.4,
            rise: 0.35,
            fade: 0.6,
            look: 1,
            auto: 0.0,
            at: 0.0,
            at_every: 0.0,
            pulse: 0,
            pulse_kill: 1.0,
            pulse_far: 3.0,
            push: 0,
            push_far: 3.0,
            fling: 2.0,
            // 8 s refilled in 30 s at level 1, the old shield's level 1
            // share of time up when run all the time (6 s up of 36, 17%;
            // the battery's 8 of 38, 21%), and 17 s in 18 s at level 4
            // (old 12 of 30, 40%; battery 49%): about the same cover, but
            // when the player picks, and never cut short by slime.
            battery: 1,
            cap: 8.0,
            cap_per: 3.0,
            refill: 30.0,
            refill_per: 4.0,
            least: 0.1,
            push_cost: 1.0,
            pulse_cost: 1.5,
            calm: 2.0,
            auto_least: 0.3,
            dry_lock: 1,
        }
    }
}

impl ShieldRules {
    fn lv(&self) -> f32 {
        f32::from(self.level.max(1) - 1)
    }
    pub fn up_secs(&self) -> f32 {
        self.up + self.up_per * self.lv()
    }
    pub fn pool_full(&self) -> f32 {
        self.pool * self.pool_per.powf(self.lv())
    }
    pub fn cool_secs(&self) -> f32 {
        (self.cool - self.cool_per * self.lv()).max(1.0)
    }
    /// Dish cells past the skin Pulse kills to, and throws past that (0
    /// not owned).
    pub fn pulse_cells(&self) -> (f32, f32) {
        let l = f32::from(self.pulse);
        (self.pulse_kill * l, self.pulse_far * l)
    }
    /// Dish cells Repulse throws past the skin (0 not owned).
    pub fn push_cells(&self) -> f32 {
        self.push_far * f32::from(self.push)
    }
    /// The battery shield (the default, 12-11), not the old one.
    pub fn battery(&self) -> bool {
        self.battery > 0
    }
    /// The share of full battery `sh` needs before it can go on: `least`,
    /// or all of it once it ran dry (`dry_lock`).
    pub fn need(&self, sh: &Shield) -> f32 {
        if self.dry_lock > 0 && sh.locked() { 1.0 } else { self.least }
    }
    /// A full battery's seconds.
    pub fn cap_secs(&self) -> f32 {
        (self.cap + self.cap_per * self.lv()).max(0.5)
    }
    /// Seconds an empty battery takes to fill.
    pub fn refill_secs(&self) -> f32 {
        (self.refill - self.refill_per * self.lv()).max(1.0)
    }
}

/// A squad's bubble (`Squad::shield`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Shield {
    /// Seconds it stays up (0 down).
    pub up: f32,
    /// Seconds since it was raised.
    pub age: f32,
    /// Its charge left, and full.
    pub pool: f32,
    pub full: f32,
    /// Seconds before it can be raised again.
    pub cool: f32,
    /// Seconds of its fading left once down, and whether it broke.
    pub fade: f32,
    pub broke: bool,
    /// The walkers that pressed on it last frame.
    pub pressed: u32,
    /// The battery's charge, a share of full (`ShieldRules::battery`); a
    /// new squad's is full.
    pub charge: f32,
    /// Seconds since a walker last touched the squad, while up (the
    /// `auto` raise turns it off after `ShieldRules::calm`).
    pub calm: f32,
}

impl Default for Shield {
    fn default() -> Self {
        Shield { up: 0.0, age: 0.0, pool: 0.0, full: 0.0, cool: 0.0, fade: 0.0, broke: false, pressed: 0, charge: 1.0, calm: 0.0 }
    }
}

impl Shield {
    pub fn is_up(&self) -> bool {
        self.up > 0.0
    }
    /// The battery ran dry and is not full again yet (`ShieldRules::
    /// dry_lock`).
    pub fn locked(&self) -> bool {
        !self.is_up() && self.broke && self.charge < 1.0
    }
}

/// A box of cells: x0, y0, x1, y1 (the ends past it).
type CellBox = (usize, usize, usize, usize);
/// The engine's plow band in quarter cells (`SH_PLOW` in engine.wgsl): the
/// inside cells this near the skin push their slime out the way written.
const PLOW: u32 = 10;
/// A bubble's shape: what it was made from, its box and its words.
type Shape = (u64, CellBox, Vec<u32>);

/// The cells written to the engine (`Game::shield_map`): the whole world's
/// words and each slot's box last step, so the next clears only those.
#[derive(Clone, Debug, Default)]
pub struct ShieldMap {
    pub(super) cells: Vec<u32>,
    boxes: Vec<(usize, usize, usize, usize)>,
    pub(super) live: bool,
    /// Each slot's last shape: what it was made from (the soldiers' places
    /// in quarter cells, the radius, held), its box and its words, so a
    /// squad standing still is not shaped again every step (the 1070
    /// timing of #1160: 0.30 ms a step with a bubble up).
    shapes: Vec<Option<Shape>>,
}

impl<W: World> Game<W> {
    /// Raise squad `q`'s bubble (`Cmd::Shield`): owned, down and cool.
    pub fn raise_shield(&mut self, q: usize) -> bool {
        let r = self.rules.shield;
        if r.level == 0 || q >= self.squads.len() || q + 1 >= SLOTS || self.members(q).is_empty() {
            return false;
        }
        if r.battery() {
            let cap = r.cap_secs();
            let sh = &mut self.squads[q].shield;
            if sh.is_up() || sh.charge < r.need(sh) {
                return false;
            }
            let pay = r.push > 0 && sh.charge * cap > r.push_cost;
            if pay {
                sh.charge -= r.push_cost / cap;
            }
            *sh = Shield { up: sh.charge * cap, age: 0.0, fade: 0.0, broke: false, pressed: 0, calm: 0.0, ..*sh };
            self.shields_raised += 1;
            if pay {
                self.shield_throw(q, None, r.push_cells());
            }
            if std::env::var_os("SHIELD_LOG").is_some() {
                eprintln!("shield: squad {q} on at tick {} (level {}, charge {:.2})", self.world.ticks(), r.level, self.squads[q].shield.charge);
            }
            return true;
        }
        let sh = &mut self.squads[q].shield;
        if sh.is_up() || sh.cool > 0.0 {
            return false;
        }
        let full = r.pool_full();
        *sh = Shield { up: r.up_secs(), age: 0.0, pool: full, full, cool: 0.0, fade: 0.0, broke: false, pressed: 0, ..*sh };
        self.shields_raised += 1;
        if r.push > 0 {
            self.shield_throw(q, None, r.push_cells());
        }
        if std::env::var_os("SHIELD_LOG").is_some() {
            eprintln!("shield: squad {q} raised at tick {} (level {}, pool {full:.0})", self.world.ticks(), r.level);
        }
        true
    }

    /// Space on a raised bubble with Pulse owned: it breaks now, and
    /// pulses as it would spent (the next `shield_turn`), with the longer
    /// cooldown of a break. False with no Pulse or no bubble up.
    ///
    /// With the battery (12-11) Space on a raised bubble turns it off, Pulse
    /// or none: it keeps its charge and starts refilling. Pulse fires then
    /// if slime pressed on the bubble last frame and the battery can pay
    /// `pulse_cost` (so turning it off in the clear costs nothing).
    pub fn break_shield(&mut self, q: usize) -> bool {
        let r = self.rules.shield;
        if q >= self.squads.len() || !self.squads[q].shield.is_up() {
            return false;
        }
        if r.battery() {
            let cap = r.cap_secs();
            let sh = &mut self.squads[q].shield;
            let pulse = r.pulse > 0 && sh.pressed > 0 && sh.charge * cap > r.pulse_cost;
            if pulse {
                sh.charge -= r.pulse_cost / cap;
            }
            sh.up = 0.0;
            sh.fade = r.fade;
            sh.broke = false;
            sh.pressed = 0;
            if pulse {
                let (kill, far) = r.pulse_cells();
                self.shield_throw(q, Some(kill), far);
            }
            return true;
        }
        if r.pulse == 0 {
            return false;
        }
        self.squads[q].shield.pool = 0.0;
        true
    }

    /// **A split's battery** (12-11): the new squad `n` takes squad `q`'s
    /// share of charge and its state, on staying on (the owner: "The shield
    /// should stay on for both squads"). With the old shield the new squad
    /// starts fresh, as it did.
    pub(super) fn shield_split(&mut self, q: usize, n: usize) {
        if self.rules.shield.battery() {
            self.squads[n].shield = self.squads[q].shield;
        }
    }

    /// **A merge's battery** (12-11): squad `a`, of `na` soldiers, takes in
    /// `nb` soldiers carrying squad `b`'s charge: the mean weighted by
    /// soldiers (the owner: "a weighted average by how big each squad
    /// is"). It is on if either was and charge is left. One soldier
    /// joining is a merge of one.
    pub(super) fn shield_merge(&mut self, a: usize, b: usize, na: usize, nb: usize) {
        let r = self.rules.shield;
        if !r.battery() || a == b || nb == 0 {
            return;
        }
        let (sa, sb) = (self.squads[a].shield, self.squads[b].shield);
        let charge = (sa.charge * na as f32 + sb.charge * nb as f32) / (na + nb) as f32;
        // Locked (run dry, 12-15) when most soldiers come from a locked
        // squad: a few fresh soldiers cannot unlock a dry squad, nor a few
        // dry ones lock a ready one.
        let dry = usize::from(sa.locked()) * na + usize::from(sb.locked()) * nb;
        let sh = &mut self.squads[a].shield;
        if !sa.is_up() && sb.is_up() {
            *sh = Shield { charge, ..sb };
        } else {
            sh.charge = charge;
        }
        if !sh.is_up() {
            sh.broke = 2 * dry > na + nb;
        }
        if sh.is_up() {
            if charge > 0.0 {
                sh.up = charge * r.cap_secs();
            } else {
                sh.up = 0.0;
                sh.fade = r.fade;
            }
        }
    }

    /// The bubble's radius for squad `q` swollen full: each soldier's bump
    /// (`shield_box`), wide enough that one soldier's edge stands its
    /// touch and `margin` out, or wider with the squad's spread.
    fn shield_rad(&self, q: usize) -> f32 {
        let r = self.rules.shield;
        let sc = self.s();
        let edge = (self.rules.touch + r.margin) * sc + 2.5;
        let gap = self.gap() * self.spread_own(q).min(r.wide) * sc;
        (edge / (1.0 - THRESHOLD.sqrt()).sqrt()).max(gap / 1.45)
    }

    /// **Pulse and Repulse** (12-04): squad `q`'s bubble throws the slime
    /// within its skin and `far` dish cells past it straight out from the
    /// squad's middle (`squad::Burst::fling`); with `kill`, the slime
    /// within that many dish cells past the skin dies first and the throw
    /// starts there. The skin is taken as a circle round the middle out to
    /// the farthest soldier's edge, so a long formation's pulse reaches
    /// past its sides. Its kills count as the squad's.
    ///
    /// Rock blocks both (owner's card 2026-12-12 08:41Z, `Burst::sight`):
    /// only the slime the middle or a soldier can see down open ground is
    /// killed or thrown, and what meets rock in flight slides along it
    /// (`Engine::fling_slide`), so in a cave the throw goes on down the
    /// tunnel and leaves the next tunnel's slime alone.
    ///
    /// Pulse first killed only within the skin (12-04 film, planet 2):
    /// the bubble had kept the slime out, so a break killed 28 to 39
    /// walkers, the slime pressing on it lived and was only thrown.
    fn shield_throw(&mut self, q: usize, kill: Option<f32>, far: f32) {
        let members = self.members(q);
        if members.is_empty() || far <= 0.0 {
            return;
        }
        let n = members.len() as f32;
        let c = members.iter().fold((0.0, 0.0), |a, &k| (a.0 + self.soldiers[k].x / n, a.1 + self.soldiers[k].y / n));
        let most = members.iter().map(|&k| (self.soldiers[k].x - c.0).hypot(self.soldiers[k].y - c.1)).fold(0.0, f32::max);
        let skin = most + self.shield_rad(q) * (1.0 - THRESHOLD.sqrt()).sqrt();
        let sc = self.world.scale();
        let r = self.rules.shield;
        let per = (self.world.walker_step() * r.fling).max(1e-3);
        let steps = (far * sc / per).round().clamp(1.0, u16::MAX as f32) as u16;
        let inner = kill.map_or(0.0, |k| skin / sc + k);
        // Rock between blocks it (owner's card 12-12 08:41Z): only the
        // slime a soldier of the squad (or its middle) can see down open
        // ground is killed or thrown, so a Pulse in a cave doesn't reach
        // through the rock into the next tunnel.
        let sight = most / sc + 1.0;
        let b = squad::Burst { at: (c.0 / sc, c.1 / sc), r: inner, kill: kill.is_some(), fling: inner.max(skin / sc) + far, fling_steps: steps, sight, ..squad::Burst::default() };
        let out = self.world.burst(&b, &squad::BurstRules { fling_speed: r.fling, ..squad::BurstRules::default() });
        self.killed += out.killed;
        self.shield_killed += out.killed;
        self.shield_thrown += out.flung;
        if std::env::var_os("SHIELD_LOG").is_some() {
            eprintln!("shield: squad {q} {} killed {} threw {} (skin {skin:.1}, {far:.1} cells past)", if kill.is_some() { "pulse" } else { "repulse" }, out.killed, out.flung);
        }
    }

    /// Whether any bubble is up or fading, so the view draws them (its
    /// `set_shield_shown`: the pass costs the 1070 0.28 ms at 4K drawn).
    pub fn shield_drawn(&self) -> bool {
        self.shield_map.live || !self.shield_map.boxes.is_empty()
    }

    /// Whether squad `q` can raise its bubble now, and the seconds it
    /// must wait if not (0 owned and ready; None not owned).
    ///
    /// With the battery: up, its seconds left; down, the seconds till it
    /// holds `least` (0 if it does).
    pub fn shield_wait(&self, q: usize) -> Option<f32> {
        let r = self.rules.shield;
        (r.level > 0).then(|| {
            self.squads.get(q).map_or(0.0, |s| match (s.shield.is_up(), r.battery()) {
                (true, _) => s.shield.up,
                (false, true) => (r.need(&s.shield) - s.shield.charge).max(0.0) * r.refill_secs(),
                (false, false) => s.shield.cool.max(0.0),
            })
        })
    }

    /// Each step (`begin_step`, after the soldiers walk): the bubbles'
    /// clocks and charge (the last frame's presses), the bots' raise, and
    /// their cells shaped from where the soldiers stand, written to the
    /// world.
    pub(super) fn shield_turn(&mut self, dt: f32) {
        let r = self.rules.shield;
        let presses = self.world.shield_presses();
        let now = self.world.ticks().saturating_sub(self.landed) as f32 / self.rules.tps as f32;
        let film = r.at > 0.0 && now >= r.at && (r.at_every <= 0.0 || ((now - r.at) / r.at_every).fract() * r.at_every < dt);
        // Nothing owned, up or fading, and nobody raising one: nothing to do.
        let busy = self.squads.iter().take(SLOTS - 1).any(|s| s.shield.is_up() || s.shield.fade > 0.0 || s.shield.cool > 0.0 || s.shield.charge < 1.0);
        if r.level == 0 && r.at <= 0.0 && !busy && !self.shield_map.live && self.shield_map.boxes.is_empty() {
            return;
        }
        let mut who: Vec<Vec<usize>> = vec![Vec::new(); self.squads.len().min(SLOTS - 1)];
        for (k, s) in self.soldiers.iter().enumerate() {
            if s.alive && (s.squad as usize) < who.len() {
                who[s.squad as usize].push(k);
            }
        }
        for q in 0..self.squads.len().min(SLOTS - 1) {
            let empty = who[q].is_empty();
            // The battery counts touches while up for every squad, so the
            // bots can read `Shield::calm` without `auto`.
            let count = r.auto > 0.0 || (r.battery() && self.squads[q].shield.is_up());
            let touched: u32 = if count { who[q].iter().map(|&k| self.soldiers[k].touching).sum() } else { 0 };
            if r.battery() {
                self.battery_turn(q, dt, empty, touched, presses[q + 1], film, now);
                continue;
            }
            let mut pulse = false;
            let sh = &mut self.squads[q].shield;
            sh.cool = (sh.cool - dt).max(0.0);
            if sh.is_up() {
                sh.pressed = presses[q + 1];
                sh.pool -= presses[q + 1] as f32;
                sh.age += dt;
                sh.up -= dt;
                if std::env::var_os("SHIELD_LOG").is_some() {
                    eprintln!("shield: squad {q} t {now:.2} pressed {} pool {:.0} up {:.1}", presses[q + 1], sh.pool, sh.up);
                }
                if sh.pool <= 0.0 || empty {
                    // Broken: it bursts, and cools longer.
                    sh.up = 0.0;
                    sh.broke = true;
                    sh.fade = r.fade;
                    sh.cool = r.cool_secs() * (1.0 + r.broke);
                    self.shields_broken += 1;
                    pulse = r.pulse > 0 && !empty;
                } else if sh.up <= 0.0 {
                    sh.up = 0.0;
                    sh.fade = r.fade;
                    sh.cool = r.cool_secs();
                }
            } else {
                sh.fade = (sh.fade - dt).max(0.0);
                sh.pressed = 0;
            }
            if pulse {
                let (kill, far) = r.pulse_cells();
                self.shield_throw(q, Some(kill), far);
            }
            let wants = (r.auto > 0.0 && touched as f32 >= r.auto) || film;
            if wants && !empty && !self.squads[q].shield.is_up() {
                if film {
                    // A film's raise skips the cooldown and the shop.
                    self.squads[q].shield.cool = 0.0;
                    let lv = self.rules.shield.level;
                    self.rules.shield.level = lv.max(1);
                    self.raise_shield(q);
                    self.rules.shield.level = lv;
                } else {
                    self.raise_shield(q);
                }
            }
        }
        let t0 = std::time::Instant::now();
        self.shield_cells(now, &who);
        if std::env::var_os("SHIELD_LOG").is_some() && self.shield_map.live {
            eprintln!("shield: cells shaped in {:.3} ms", t0.elapsed().as_secs_f64() * 1e3);
        }
    }

    /// One squad's battery a step (`shield_turn`, 12-11): on, it drains a
    /// second a second and drops when empty; off, it refills. The bots' and
    /// films' `auto` raise turns it on at that many walkers touching and off
    /// after `calm` seconds with none.
    #[allow(clippy::too_many_arguments)]
    fn battery_turn(&mut self, q: usize, dt: f32, empty: bool, touched: u32, pressed: u32, film: bool, now: f32) {
        let r = self.rules.shield;
        let (cap, refill) = (r.cap_secs(), r.refill_secs());
        let sh = &mut self.squads[q].shield;
        sh.cool = 0.0;
        if sh.is_up() {
            sh.pressed = pressed;
            sh.age += dt;
            sh.calm = if touched > 0 { 0.0 } else { sh.calm + dt };
            sh.charge = (sh.charge - dt / cap).max(0.0);
            sh.up = sh.charge * cap;
            if std::env::var_os("SHIELD_LOG").is_some() {
                eprintln!("shield: squad {q} t {now:.2} pressed {pressed} charge {:.3} up {:.1}", sh.charge, sh.up);
            }
            if sh.charge <= 0.0 || empty {
                // Run dry: it drops by itself.
                sh.up = 0.0;
                sh.broke = true;
                sh.fade = r.fade;
                self.shields_broken += 1;
            } else if r.auto > 0.0 && !film && sh.calm >= r.calm {
                self.break_shield(q);
            }
        } else {
            sh.fade = (sh.fade - dt).max(0.0);
            sh.pressed = 0;
            sh.charge = (sh.charge + dt / refill).min(1.0);
        }
        if empty || self.squads[q].shield.is_up() {
            return;
        }
        if film {
            // A film's raise fills it and skips the shop.
            self.squads[q].shield.charge = 1.0;
            let lv = self.rules.shield.level;
            self.rules.shield.level = lv.max(1);
            self.raise_shield(q);
            self.rules.shield.level = lv;
        } else if r.auto > 0.0 && touched as f32 >= r.auto && self.squads[q].shield.charge >= r.auto_least {
            self.raise_shield(q);
        }
    }

    /// Shapes every bubble up or fading and writes the changed cells and
    /// the view's header to the world.
    fn shield_cells(&mut self, now: f32, who: &[Vec<usize>]) {
        let r = self.rules.shield;
        let any = self.squads.iter().take(SLOTS - 1).any(|s| s.shield.is_up() || s.shield.fade > 0.0);
        let mut map = std::mem::take(&mut self.shield_map);
        if !any && map.boxes.is_empty() {
            if map.live {
                map.live = false;
                self.world.set_shield(false, &[], &[]);
            }
            self.shield_map = map;
            return;
        }
        let (w, h) = self.world.size();
        if map.cells.len() != w * h {
            map.cells = vec![0; w * h];
            map.boxes.clear();
        }
        // Clear last step's boxes; what is written runs over them and the new.
        let mut dirty: Option<(usize, usize, usize, usize)> = None;
        let grow = |d: &mut Option<(usize, usize, usize, usize)>, b: (usize, usize, usize, usize)| {
            *d = Some(match *d {
                None => b,
                Some(a) => (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
            });
        };
        let last = map.boxes.clone();
        let mut changed = false;
        for &b in &map.boxes {
            for y in b.1..b.3 {
                map.cells[y * w + b.0..y * w + b.2].fill(0);
            }
            grow(&mut dirty, b);
        }
        map.boxes.clear();
        let mut head = vec![0u32; 4 * SLOTS];
        head[0] = now.to_bits();
        head[1] = u32::from(r.look);
        let mut live = false;
        for (q, members) in who.iter().enumerate() {
            let sh = self.squads[q].shield;
            if !sh.is_up() && sh.fade <= 0.0 {
                continue;
            }
            let pts: Vec<(f32, f32)> = members.iter().map(|&k| (self.soldiers[k].x, self.soldiers[k].y)).collect();
            if pts.is_empty() {
                continue;
            }
            let slot = q + 1;
            // Its swell once raised; a fading one keeps its size.
            let swell = if sh.is_up() { (0.3 + 0.7 * sh.age / r.rise.max(0.01)).min(1.0) } else { 1.0 };
            let rad = self.shield_rad(q) * swell;
            // Shaped again only when a soldier moved a quarter cell, the
            // swell grew or it went down; else last step's words.
            let mut key: u64 = 0xcbf2_9ce4_8422_2325 ^ rad.to_bits() as u64 ^ (sh.is_up() as u64) << 40;
            for p in &pts {
                for v in [(p.0 * 4.0).floor() as i64, (p.1 * 4.0).floor() as i64] {
                    key = (key ^ v as u64).wrapping_mul(0x100_0000_01b3);
                }
            }
            if map.shapes.len() < SLOTS {
                map.shapes.resize(SLOTS, None);
            }
            let fresh = match &map.shapes[slot] {
                Some((k, ..)) if *k == key => None,
                _ => Some(self.shield_box(&pts, rad, sh.is_up(), (w, h)).map(|(b, words)| (key, b, words))),
            };
            if let Some(f) = fresh {
                map.shapes[slot] = f;
                changed = true;
            }
            if let Some((_, b, words)) = &map.shapes[slot] {
                let b = *b;
                let bw = b.2 - b.0;
                for (i, &word) in words.iter().enumerate() {
                    if word == 0 {
                        continue;
                    }
                    let c = (b.1 + i / bw) * w + b.0 + i % bw;
                    // Another bubble's inside already there is kept.
                    if map.cells[c] & 15 != 0 && map.cells[c] & 48 != 0 {
                        continue;
                    }
                    map.cells[c] = slot as u32 | word;
                }
                map.boxes.push(b);
                grow(&mut dirty, b);
            }
            live |= sh.is_up();
            let charge = if r.battery() { sh.charge.clamp(0.0, 1.0) } else if sh.full > 0.0 { (sh.pool / sh.full).clamp(0.0, 1.0) } else { 0.0 };
            let state = if sh.is_up() { 1 } else if sh.broke { 2 } else { 3 };
            let fade = if sh.is_up() { 1.0 } else { sh.fade / r.fade.max(0.01) };
            let pressed = (sh.pressed as f32 / (r.pool_full() * 0.02).max(1.0)).min(1.0);
            head[4 * slot..4 * slot + 4].copy_from_slice(&[charge.to_bits(), sh.age.to_bits(), state | ((pressed * 255.0) as u32) << 8, fade.to_bits()]);
        }
        // The cells go up only when a shape changed. Each upload is a
        // queue write of its own (about 2.5 us each in the cloud: a row per
        // write cost 0.12 ms a step for a squad's 47 rows), so the dirty
        // box goes as one run of whole rows unless that run passes 256 KB
        // (two bubbles far apart on a wide planet).
        let rows: Vec<(usize, &[u32])> = match dirty {
            Some(d) if changed || map.boxes != last => {
                let (a, b) = (d.1 * w + d.0, (d.3 - 1) * w + d.2);
                if b - a <= 1 << 16 {
                    vec![(a, &map.cells[a..b])]
                } else {
                    (d.1..d.3).map(|y| (y * w + d.0, &map.cells[y * w + d.0..y * w + d.2])).collect()
                }
            }
            _ => Vec::new(),
        };
        self.world.set_shield(live, &head, &rows);
        // `SHIELD_COUNT=1` (checking, 12-04): the walkers standing inside a
        // held bubble each step, from the mould grid (a read back a step).
        if live && std::env::var_os("SHIELD_COUNT").is_some() {
            if let Some(g) = self.world.mould_grid(1) {
                let held = |c: usize| map.cells[c] & 16 != 0;
                let deep = |c: usize| held(c) && (map.cells[c] >> 8) & 255 > PLOW;
                let n: u32 = (0..g.len().min(map.cells.len())).filter(|&c| held(c)).map(|c| g[c]).sum();
                let d: u32 = (0..g.len().min(map.cells.len())).filter(|&c| deep(c)).map(|c| g[c]).sum();
                eprintln!("shield: t {now:.2} inside {n} (past the band {d})");
            }
        }
        map.live = live;
        self.shield_map = map;
    }

    /// One bubble's cells into `cells` (another's already there are kept):
    /// the summed bumps of radius `rad` round `pts`, holes filled, rock cut
    /// out; the distance to its edge inside and out to `HALO`, and the way
    /// out. Its box, or None off the world.
    fn shield_box(&self, pts: &[(f32, f32)], rad: f32, held: bool, (w, h): (usize, usize)) -> Option<(CellBox, Vec<u32>)> {
        let pad = rad + HALO as f32 / 4.0 + 2.0;
        let x0 = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min) - pad;
        let y0 = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min) - pad;
        let x1 = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max) + pad;
        let y1 = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max) + pad;
        let (bx0, by0) = (x0.max(0.0) as usize, y0.max(0.0) as usize);
        let (bx1, by1) = ((x1.ceil().max(0.0) as usize).min(w), (y1.ceil().max(0.0) as usize).min(h));
        if bx1 <= bx0 || by1 <= by0 {
            return None;
        }
        let (bw, bh) = (bx1 - bx0, by1 - by0);
        let mut f = vec![0f32; bw * bh];
        let r2 = rad * rad;
        let ri = rad.ceil() as i64;
        for &(px, py) in pts {
            let (cx, cy) = (px.floor() as i64, py.floor() as i64);
            for y in (cy - ri).max(by0 as i64)..(cy + ri + 1).min(by1 as i64) {
                let dy = y as f32 + 0.5 - py;
                for x in (cx - ri).max(bx0 as i64)..(cx + ri + 1).min(bx1 as i64) {
                    let dx = x as f32 + 0.5 - px;
                    let d2 = dx * dx + dy * dy;
                    if d2 < r2 {
                        let t = 1.0 - d2 / r2;
                        f[(y as usize - by0) * bw + (x as usize - bx0)] += t * t;
                    }
                }
            }
        }
        let mut inside: Vec<bool> = f.iter().map(|&v| v >= THRESHOLD).collect();
        // Holes filled: what the outside can't reach is inside.
        let mut seen = vec![false; bw * bh];
        let mut stack: Vec<usize> = Vec::new();
        for y in 0..bh {
            for x in 0..bw {
                if (x == 0 || y == 0 || x + 1 == bw || y + 1 == bh) && !inside[y * bw + x] {
                    seen[y * bw + x] = true;
                    stack.push(y * bw + x);
                }
            }
        }
        while let Some(i) = stack.pop() {
            let (x, y) = (i % bw, i / bw);
            let mut go = |j: usize| {
                if !seen[j] && !inside[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            if x > 0 { go(i - 1); }
            if x + 1 < bw { go(i + 1); }
            if y > 0 { go(i - bw); }
            if y + 1 < bh { go(i + bw); }
        }
        for i in 0..bw * bh {
            inside[i] = (inside[i] || !seen[i]) && self.world.open((bx0 + i % bw) as f32 + 0.5, (by0 + i / bw) as f32 + 0.5);
        }
        // Chamfer distances in quarter cells: inside to the nearest cell
        // out, outside to the nearest cell in.
        const BIG: u32 = 1 << 20;
        let mut din: Vec<u32> = inside.iter().map(|&i| if i { BIG } else { 0 }).collect();
        let mut dout: Vec<u32> = inside.iter().map(|&i| if i { 0 } else { BIG }).collect();
        for d in [&mut din, &mut dout] {
            for y in 0..bh {
                for x in 0..bw {
                    let i = y * bw + x;
                    let mut v = d[i];
                    if x > 0 { v = v.min(d[i - 1] + 4); }
                    if y > 0 {
                        v = v.min(d[i - bw] + 4);
                        if x > 0 { v = v.min(d[i - bw - 1] + 6); }
                        if x + 1 < bw { v = v.min(d[i - bw + 1] + 6); }
                    }
                    d[i] = v;
                }
            }
            for y in (0..bh).rev() {
                for x in (0..bw).rev() {
                    let i = y * bw + x;
                    let mut v = d[i];
                    if x + 1 < bw { v = v.min(d[i + 1] + 4); }
                    if y + 1 < bh {
                        v = v.min(d[i + bw] + 4);
                        if x + 1 < bw { v = v.min(d[i + bw + 1] + 6); }
                        if x > 0 { v = v.min(d[i + bw - 1] + 6); }
                    }
                    d[i] = v;
                }
            }
        }
        // Near the edge the distance comes from the field itself, (f - T)
        // over its slope, so the skin is the field's smooth curve (the
        // chamfer's alone drew it as an octagon); far in, or where a hole
        // was filled or rock cuts it, the chamfer's.
        let fine = |x: usize, y: usize| -> Option<u32> {
            let i = y * bw + x;
            // Deeper than the field's band (3 cells, with room for the
            // chamfer's overshoot): the chamfer's, without the slope's cost.
            if x == 0 || y == 0 || x + 1 >= bw || y + 1 >= bh || din[i].max(dout[i]) > 20 {
                return None;
            }
            let g = ((f[i + 1] - f[i - 1]) * 0.5, (f[i + bw] - f[i - bw]) * 0.5);
            let slope = g.0.hypot(g.1);
            if slope < 1e-3 {
                return None;
            }
            let d = (f[i] - THRESHOLD) / slope;
            let held = f[i] >= THRESHOLD;
            if held != inside[i] || d.abs() > 3.0 {
                return None;
            }
            let q = if held { (d + 0.5) * 4.0 } else { (0.5 - d) * 4.0 };
            Some(q.round().clamp(1.0, 255.0) as u32)
        };
        let sd = |x: usize, y: usize| -> f32 {
            let i = y * bw + x;
            if inside[i] { din[i] as f32 } else { -(dout[i].min(4 * HALO) as f32) }
        };
        let mut words = vec![0u32; bw * bh];
        for y in 0..bh {
            for x in 0..bw {
                let i = y * bw + x;
                let word = if inside[i] {
                    let d = fine(x, y).unwrap_or(din[i]).min(255);
                    // The way out, read only by the engine's plow band.
                    let ang = if d <= PLOW {
                        let (xl, xr) = (x.saturating_sub(1), (x + 1).min(bw - 1));
                        let (yu, yd) = (y.saturating_sub(1), (y + 1).min(bh - 1));
                        let g = (sd(xr, y) - sd(xl, y), sd(x, yd) - sd(x, yu));
                        let a = (-g.1).atan2(-g.0).rem_euclid(std::f32::consts::TAU);
                        ((a / std::f32::consts::TAU * 256.0).round() as u32) & 255
                    } else {
                        0
                    };
                    (if held { 16 } else { 32 }) | d << 8 | ang << 16
                } else if dout[i] <= HALO {
                    fine(x, y).unwrap_or(dout[i]).clamp(1, HALO) << 8
                } else {
                    continue;
                };
                words[i] = word;
            }
        }
        Some(((bx0, by0, bx1, by1), words))
    }
}
