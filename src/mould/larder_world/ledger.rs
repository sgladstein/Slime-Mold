//! **The food ledger** (owner, 2026-11-29 22:53Z: "an in-game and then end
//! of planet economy info box table. It should show food intake. How much
//! was from pumping? How much was from harvesting. How much was spent
//! exactly when it was spent on graphs of metrics over time"; he picked
//! "Build all three steps" of the plan at 2026-11-30 00:18Z).
//!
//! Every change to the bank goes through `Game::earn`, `Game::pay`,
//! `Game::spend` or `Game::refund`, each with what it was for, so the
//! window can show where food came from and where it went, and when.
//! The ledger keeps:
//!
//! - totals by kind for the planet (`got`, `paid`);
//! - one `Row` a game second, at the same count as the slime curve
//!   (`Game::curve`, so row `i` and curve point `i` are the same second):
//!   what came in and went out that second by kind, and the bank at its end;
//! - every one-off spend (`Spend`): a soldier, a building, an upgrade, at
//!   its exact tick, with its place and building; a refund is a spend of
//!   negative food;
//! - every building's own food drawn and food paid (`Built`), so a pump's
//!   payback reads with any number of pumps up (independent review,
//!   2026-11-29: one pumped total a second only worked while one stood).
//!
//! **Nothing writes the bank behind its back unseen.** Scenes, films, bots
//! and tests still set `Game::bank` directly (about 90 sites in other
//! lanes' files; making it private was weighed and left for later). Once a
//! second the ledger compares the bank with what it booked; any difference
//! is booked as `Got::Granted` (food given) or `Paid::Taken` (food taken),
//! so its sums always add up to the bank, and a bank change a future
//! change forgets to book shows up there instead of vanishing
//! (`a_bot_game_books_every_bank_change` keeps it near zero in play).
//!
//! Steady costs and incomes (pumps, draining, repairs, healing, shots) are
//! counted by the second, not as events. About 80 bytes a second, 5 KB a
//! minute, saved with the game.

use super::{Game, Kind, World};

/// Where food came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Got {
    /// Pumps drawing their crystals (`Kind::Pump`).
    Pump,
    /// Squads draining a crystal ("Drain crystal"; the code's harvest).
    Drain,
    /// Soldiers guarding a crystal (`Rules::guard`).
    Guard,
    /// Kills that pay: the kill box (level 2 turrets' kills,
    /// `BuildRules::render_food`) and scavenging while broke
    /// (`Rules::scavenge`). Shown as "Kills" (was "Kill box" before 12-10).
    KillBox,
    /// A broken leech paying back what it took from a pump.
    Returned,
    /// Food put in the bank from outside the game's rules: a scene, a
    /// film, a bot or the gun range (see the module's note).
    Granted,
}

impl Got {
    pub const ALL: [Got; 6] = [Got::Pump, Got::Drain, Got::Guard, Got::KillBox, Got::Returned, Got::Granted];
    pub const N: usize = Self::ALL.len();
    /// The word the player reads (`news/words.txt`).
    pub fn name(self) -> &'static str {
        match self {
            Got::Pump => "Pumps",
            Got::Drain => "Draining",
            Got::Guard => "Guarding",
            Got::KillBox => "Kills",
            Got::Returned => "Leech paid back",
            Got::Granted => "Given",
        }
    }
    /// The play log's word.
    pub fn key(self) -> &'static str {
        match self {
            Got::Pump => "pump",
            Got::Drain => "drain",
            Got::Guard => "guard",
            Got::KillBox => "killbox",
            Got::Returned => "returned",
            Got::Granted => "granted",
        }
    }
}

/// What food went on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Paid {
    Soldier,
    /// Pumps placed (the spend; their income is `Got::Pump`).
    Pump,
    /// Gun turrets of every family: turret, mortar, sprayer, hunter.
    Turret,
    Wall,
    /// Lures, outposts and sirens.
    Building,
    /// Pump levels.
    Upgrade,
    /// Wall levels (Harden).
    Harden,
    /// Buildings and walls mending.
    Repair,
    /// Soldiers healing (`HealRules`).
    Heal,
    /// Shots that cost food (`Rules::price`, a turret loadout's price).
    Shots,
    /// Squad tools (`mould::kit`).
    Tools,
    /// Sowing your own slime.
    Sow,
    /// The slime eating the bank at your base or an outpost.
    Eaten,
    /// Food taken from the bank from outside the game's rules (see the
    /// module's note).
    Taken,
}

impl Paid {
    pub const ALL: [Paid; 14] = [Paid::Soldier, Paid::Pump, Paid::Turret, Paid::Wall, Paid::Building, Paid::Upgrade, Paid::Harden, Paid::Repair, Paid::Heal, Paid::Shots, Paid::Tools, Paid::Sow, Paid::Eaten, Paid::Taken];
    pub const N: usize = Self::ALL.len();
    /// The word the player reads.
    pub fn name(self) -> &'static str {
        match self {
            Paid::Soldier => "Soldiers",
            Paid::Pump => "Pump builds",
            Paid::Turret => "Turrets",
            Paid::Wall => "Walls",
            Paid::Building => "Lures and outposts",
            Paid::Upgrade => "Pump upgrades",
            Paid::Harden => "Wall upgrades",
            Paid::Repair => "Repairs",
            Paid::Heal => "Healing",
            Paid::Shots => "Shots",
            Paid::Tools => "Tools",
            Paid::Sow => "Sowing",
            Paid::Eaten => "Eaten by the slime",
            Paid::Taken => "Taken",
        }
    }
    /// One of it, for a spend's line ("Soldier", "Pump").
    pub fn one(self) -> &'static str {
        match self {
            Paid::Soldier => "Soldier",
            Paid::Pump => "Pump",
            Paid::Turret => "Turret",
            Paid::Wall => "Wall",
            Paid::Building => "Building",
            Paid::Upgrade => "Pump upgrade",
            Paid::Harden => "Wall upgrade",
            Paid::Repair => "Repair",
            Paid::Heal => "Healing",
            Paid::Shots => "Shots",
            Paid::Tools => "Tool",
            Paid::Sow => "Sowing",
            Paid::Eaten => "Eaten",
            Paid::Taken => "Taken",
        }
    }
    /// The play log's word.
    pub fn key(self) -> &'static str {
        match self {
            Paid::Soldier => "soldier",
            Paid::Pump => "pump",
            Paid::Turret => "turret",
            Paid::Wall => "wall",
            Paid::Building => "building",
            Paid::Upgrade => "upgrade",
            Paid::Harden => "harden",
            Paid::Repair => "repair",
            Paid::Heal => "heal",
            Paid::Shots => "shots",
            Paid::Tools => "tools",
            Paid::Sow => "sow",
            Paid::Eaten => "eaten",
            Paid::Taken => "taken",
        }
    }
    /// A building's spend kind.
    pub fn of(kind: Kind) -> Paid {
        match kind {
            Kind::Pump => Paid::Pump,
            Kind::Wall { .. } => Paid::Wall,
            Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter => Paid::Turret,
            Kind::Lure | Kind::Outpost | Kind::Siren | Kind::Beacon => Paid::Building,
        }
    }
    /// Lost to the slime rather than bought: not a choice of the player's.
    pub fn is_loss(self) -> bool {
        matches!(self, Paid::Eaten | Paid::Taken)
    }
}

/// One game second: what came in and went out by kind, and the bank at its
/// end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Row {
    pub got: [f32; Got::N],
    pub paid: [f32; Paid::N],
    pub bank: f32,
}

impl Row {
    pub fn got_all(&self) -> f32 {
        self.got.iter().sum()
    }
    pub fn paid_all(&self) -> f32 {
        self.paid.iter().sum()
    }
}

/// A one-off spend at its exact tick (`Game::spend`); a refund is negative.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Spend {
    /// The world's tick (`World::ticks`); seconds since the landing are
    /// `(tick - Game::landed) / tps`.
    pub tick: u64,
    pub what: Paid,
    pub food: f32,
    /// Fine cells: the building's place, or the base for a soldier.
    pub at: (f32, f32),
    /// The building it paid for (`Game::buildings`), if any.
    pub building: Option<u32>,
}

/// A building's own account.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Built {
    /// The tick it was paid for (none for one the ledger never saw placed;
    /// a bot's opening build is at tick 0).
    pub placed: Option<u64>,
    /// The tick it was first seen gone, and whether the slime broke it
    /// (false: called off or pulled down).
    pub gone: Option<u64>,
    pub fell: bool,
    /// Food it put in the bank (a pump's draw that reached the bank).
    pub drew: f32,
    /// Food paid for it: its price, upgrades and repairs, less refunds.
    pub paid: f32,
    /// The tick its draw first passed what it cost (a pump paid back).
    pub back: Option<u64>,
}

#[derive(Clone, Debug, Default)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    /// The bank at the landing (`Rules::start_bank` with the run's Supply
    /// drops), set by `Game::new`.
    pub start: f32,
    /// Totals this planet, by kind (f64: summed every frame for 20 minutes).
    pub got: [f64; Got::N],
    pub paid: [f64; Paid::N],
    /// One a game second, aligned with `Game::curve`.
    pub rows: Vec<Row>,
    /// One-off spends, oldest first.
    pub spends: Vec<Spend>,
    /// By building, as `Game::buildings`.
    pub built: Vec<Built>,
    /// This second so far.
    open: Row,
    /// The bank at the last row (or the start).
    last_bank: f32,
    /// While set, `pay` moves the bank without booking it: a rescue ring's
    /// walls, which the game builds for free by putting their price in the
    /// bank first (`rescue.rs`).
    #[serde(skip)]
    pub(super) free: bool,
}

impl Ledger {
    pub fn new(bank: f32) -> Ledger {
        Ledger { start: bank, last_bank: bank, ..Ledger::default() }
    }
    pub fn got_all(&self) -> f64 {
        self.got.iter().sum()
    }
    pub fn paid_all(&self) -> f64 {
        self.paid.iter().sum()
    }
    pub fn got_of(&self, k: Got) -> f64 {
        self.got[k as usize]
    }
    pub fn paid_of(&self, k: Paid) -> f64 {
        self.paid[k as usize]
    }
    /// One-off spends of a kind, net of refunds: how many, food.
    pub fn bought(&self, k: Paid) -> (u32, f32) {
        self.spends.iter().filter(|s| s.what == k).fold((0, 0.0), |(n, f), s| (if s.food > 0.0 { n + 1 } else { n.saturating_sub(1) }, f + s.food))
    }
    /// This second so far (for the window's "coming in now").
    pub fn open(&self) -> &Row {
        &self.open
    }
    fn built_mut(&mut self, b: usize) -> &mut Built {
        if self.built.len() <= b {
            self.built.resize(b + 1, Built::default());
        }
        &mut self.built[b]
    }
    pub(crate) fn book_got(&mut self, k: Got, food: f32) {
        self.got[k as usize] += f64::from(food);
        self.open.got[k as usize] += food;
    }
    fn book_paid(&mut self, k: Paid, food: f32) {
        self.paid[k as usize] += f64::from(food);
        self.open.paid[k as usize] += food;
    }
}

impl<W: World> Game<W> {
    /// Food into the bank, booked as `k`.
    pub(crate) fn earn(&mut self, k: Got, food: f32) {
        self.bank += food;
        self.ledger.book_got(k, food);
    }

    /// A pump's draw into the bank, booked to the pump too.
    pub(crate) fn earn_by(&mut self, k: Got, food: f32, building: usize) {
        self.earn(k, food);
        let tick = self.world.ticks();
        let bt = self.ledger.built_mut(building);
        bt.drew += food;
        if bt.back.is_none() && bt.paid > 0.0 && bt.drew >= bt.paid {
            bt.back = Some(tick);
        }
    }

    /// Food out of the bank, a steady cost booked as `k` (no event).
    pub(crate) fn pay(&mut self, k: Paid, food: f32) {
        self.bank -= food;
        if !self.ledger.free {
            self.ledger.book_paid(k, food);
        }
    }

    /// A steady cost for a building (its repairs), booked to it too.
    pub(crate) fn pay_for(&mut self, k: Paid, food: f32, building: usize) {
        self.pay(k, food);
        if !self.ledger.free {
            self.ledger.built_mut(building).paid += food;
        }
    }

    /// A one-off spend: out of the bank, booked as `k`, and kept as an
    /// event at this tick with its place and building.
    pub(crate) fn spend(&mut self, k: Paid, food: f32, at: (f32, f32), building: Option<usize>) {
        if self.ledger.free {
            self.bank -= food;
            return;
        }
        self.pay(k, food);
        let tick = self.world.ticks();
        if let Some(b) = building {
            let bt = self.ledger.built_mut(b);
            bt.paid += food;
            bt.placed.get_or_insert(tick);
        }
        self.ledger.spends.push(Spend { tick, what: k, food, at, building: building.map(|b| b as u32) });
    }

    /// A refund (a ghost called off, a building pulled down): back into the
    /// bank and taken off what `k` cost, as a negative spend.
    pub(crate) fn refund(&mut self, k: Paid, food: f32, at: (f32, f32), building: usize) {
        self.bank += food;
        self.ledger.book_paid(k, -food);
        let tick = self.world.ticks();
        let bt = self.ledger.built_mut(building);
        bt.paid -= food;
        bt.gone = Some(tick);
        bt.fell = false;
        self.ledger.spends.push(Spend { tick, what: k, food: -food, at, building: Some(building as u32) });
    }

    /// A soldier in training called off (`Game::unbuy`): its price back
    /// into the bank, taken off what soldiers cost, as a negative spend.
    pub(crate) fn refund_soldier(&mut self, food: f32) {
        self.bank += food;
        self.spent -= food;
        if self.ledger.free {
            return;
        }
        self.ledger.book_paid(Paid::Soldier, -food);
        let tick = self.world.ticks();
        let at = self.larder;
        self.ledger.spends.push(Spend { tick, what: Paid::Soldier, food: -food, at, building: None });
    }

    /// Once a game second, beside the curve's count (`check_broken`): close
    /// this second's row, book any bank change nothing booked, and note
    /// buildings that are gone.
    pub(super) fn ledger_second(&mut self) {
        let l = &mut self.ledger;
        let want = l.last_bank + l.open.got_all() - l.open.paid_all();
        let drift = self.bank - want;
        // f32 sums over a second of frames round by about a thousandth of
        // the bank; only a real write is booked.
        if drift.abs() > 1e-3 * self.bank.abs().max(1.0) + 0.05 {
            if drift > 0.0 {
                l.book_got(Got::Granted, drift);
            } else {
                l.book_paid(Paid::Taken, -drift);
            }
        }
        let mut row = std::mem::take(&mut l.open);
        row.bank = self.bank;
        l.rows.push(row);
        l.last_bank = self.bank;
        let now = self.world.ticks();
        for (b, bd) in self.buildings.iter().enumerate() {
            if !bd.alive {
                let bt = self.ledger.built_mut(b);
                if bt.gone.is_none() {
                    bt.gone = Some(now);
                    bt.fell = true;
                }
            }
        }
    }

    /// Seconds since the landing of a tick.
    pub fn at_secs(&self, tick: u64) -> f32 {
        tick.saturating_sub(self.landed) as f32 / self.rules.tps as f32
    }

    /// Food that came in over the last `secs` whole seconds, by kind, a
    /// second: the window's "coming in now" (the top bar's rate and the
    /// Food panel's, which read the same numbers so they agree).
    ///
    /// Closed seconds only. Until 2026-12-05 the open second counted as a
    /// share of one, but guarding pays once a second, so for most of each
    /// second the span grew while the food did not: three seconds of
    /// guarding at 13/s read as 11/s with half a second open (the owner's
    /// screenshot, 12-05: top bar +13/s, panel +11/s).
    pub fn income_now(&self, secs: usize) -> [f32; Got::N] {
        let l = &self.ledger;
        let mut out = [0.0; Got::N];
        let n = secs.min(l.rows.len());
        for r in &l.rows[l.rows.len() - n..] {
            for (o, g) in out.iter_mut().zip(r.got) {
                *o += g;
            }
        }
        out.map(|v| if n > 0 { v / n as f32 } else { 0.0 })
    }

    /// Food a second earned in play over the last `secs` seconds: every
    /// source but food given from outside the rules (`Got::Granted`). The
    /// top bar's "+13/s" and the Food panel's head.
    pub fn income_rate(&self, secs: usize) -> f32 {
        let now = self.income_now(secs);
        now.iter().sum::<f32>() - now[Got::Granted as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    fn game(seed: u64) -> Game<BigDish> {
        Game::new(race_world(seed, 1, 1_000), Rules { start_bank: 5_000.0, build: BuildRules { raise: 0.0, ..BuildRules::default() }, ..Rules::default() }, seed)
    }

    /// An open cell near `p` a turret can go on.
    fn spot(g: &Game<BigDish>, p: (f32, f32)) -> (f32, f32) {
        for r in 4..40 {
            for k in 0..16 {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                let q = (p.0 + r as f32 * a.cos(), p.1 + r as f32 * a.sin());
                if g.build_blocked(Kind::Turret, q).is_none() {
                    return q;
                }
            }
        }
        panic!("no place near {p:?}");
    }

    /// The ledger's start plus what came in less what went out is the bank,
    /// at every second's row.
    #[test]
    fn rows_add_up_to_the_bank() {
        let mut g = game(3);
        let at = spot(&g, g.larder);
        assert!(g.build(Kind::Turret, at));
        for _ in 0..200 {
            g.step();
        }
        let l = &g.ledger;
        assert!(l.rows.len() >= 2, "{} rows", l.rows.len());
        let mut bank = l.start;
        for r in &l.rows {
            bank += r.got_all() - r.paid_all();
            assert!((bank - r.bank).abs() < 1.0, "booked {bank} against the bank's {}", r.bank);
        }
        assert_eq!(l.bought(Paid::Turret).0, 1);
        assert_eq!(l.spends[0].what, Paid::Turret);
        assert_eq!(l.paid_of(Paid::Taken), 0.0, "nothing unbooked");
        assert_eq!(l.got_of(Got::Granted), 0.0, "nothing unbooked");
    }

    /// A ghost called off is a negative spend: the turret's net cost is 0.
    #[test]
    fn a_refund_takes_the_spend_back() {
        let mut g = game(4);
        g.rules.build.raise = 1.0;
        let at = spot(&g, g.larder);
        assert!(g.build(Kind::Turret, at));
        let b = g.buildings.len() - 1;
        g.unbuild(b).expect("a ghost");
        assert_eq!(g.ledger.bought(Paid::Turret), (0, 0.0));
        assert!(g.ledger.built[b].gone.is_some() && !g.ledger.built[b].fell);
    }

    /// A bank write the ledger did not book shows up as given or taken, so
    /// its sums still match.
    #[test]
    fn an_unbooked_write_is_given_or_taken() {
        let mut g = game(5);
        g.bank += 1_000.0;
        g.ledger_second();
        assert!((g.ledger.got_of(Got::Granted) - 1_000.0).abs() < 1.0);
        g.bank -= 300.0;
        g.ledger_second();
        assert!((g.ledger.paid_of(Paid::Taken) - 300.0).abs() < 1.0);
    }

    /// **Every bank change is booked in play** (the module's note): a bot
    /// that drains, pumps, buys soldiers and builds plays two minutes, and
    /// nothing reaches the bank that the ledger did not book by kind.
    #[test]
    fn a_bot_game_books_every_bank_change() {
        use crate::mould::larder_world_ai::{Brain, Side, Style};
        let mut g = Game::new(race_world(7, 1, 1_000), Rules { build: BuildRules { raise: 0.0, ..BuildRules::default() }, ..Rules::default() }, 7);
        let mut bot = Brain::new(Style::TAKE_BOOM, Side::whole(&g));
        for k in 0..(120 * g.rules.tps) {
            if k % g.rules.tps == 0 {
                bot.play(&mut g);
            }
            g.step();
            if g.end.is_some() {
                break;
            }
        }
        let l = &g.ledger;
        let came = l.got_of(Got::Pump) + l.got_of(Got::Drain) + l.got_of(Got::Guard);
        assert!(came > 0.0, "the bot earned nothing: {:?}", l.got);
        assert!(!l.spends.is_empty(), "the bot bought nothing");
        assert!(l.got_of(Got::Granted) < 1.0 && l.paid_of(Paid::Taken) < 1.0, "unbooked: given {} taken {}", l.got_of(Got::Granted), l.paid_of(Paid::Taken));
        let booked = f64::from(l.start) + l.got_all() - l.paid_all();
        assert!((booked - f64::from(g.bank)).abs() < 2.0 + 1e-3 * f64::from(g.bank), "booked {booked} against {}", g.bank);
    }
}
