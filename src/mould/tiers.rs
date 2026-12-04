//! Named mould tiers for the Larder World ladder (Drifter, Sprawler, Trunk,
//! Sporer, Sleeper, Swarmer): each is a set of the big dish's keys, so the
//! game asks for `Tier::Sporer` instead of copying a dozen numbers from a
//! report.
//!
//! The Drifter, Sprawler and Trunk (2026-11-12, for the campaign's missions
//! 1-4; `Reports/mould-tiers-campaign-2026-11-12.md`) are shapes, not life
//! cycles: each sets the walk (sensor angle and reach, step, trail kept,
//! explorers, what a packed walker lays) on rules both engines already run,
//! so no new GPU row. Angles are in degrees, as `examples/bigdish.rs` and
//! `gpu::set` take them; `Tier::apply` turns them into the CPU's radians.
//!
//! The tiers and their counters come from `Reports/mould-tiers-2026-11-11.md`
//! (each beat its control on 8 of 8 paired seeds on the 20,000-walker dish)
//! and its world re-test (same report, "In the Larder world"). The rules
//! themselves, and their doc comments, are `BigParams`' `spore_*`,
//! `sleep_*`, `wake_*` and `alarm_*` fields; `wiki/model/life-cycle.md` is
//! the page.
//!
//! The values are the report's. A tier is data, not a rule: changing a
//! number here changes the creature, not the model, so a playtest can tune
//! it without touching `big.rs`.
//!
//! The GPU engine runs every life-cycle rule under the CPU's names (the
//! port, `Reports/life-gpu-2026-11-11.md`, 2026-11-12, with `sleep_death`
//! and the shot alarm). [`Tier::settings`] passes each key through
//! `gpu::set`; before the port it refused with the missing key's name, and
//! it still would for a key a later tier adds before the GPU takes it.

use super::big::BigParams;

/// A rung of the mould ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Droplets: round bodies that sit on crystals and crawl between them
    /// on faint threads (sensors 90 degrees apart, trail kept 0.93, a packed
    /// walker lays its trail where it stands). Slow to spread. Counter: any
    /// squad; shoot a body off its crystal. Mission 1-2's mould.
    Drifter,
    /// Explorers: each walker first walks away from trail for up to 800
    /// fine steps, then joins the network, so the mould throws a fast, thin
    /// mesh over the whole map with few walkers in it (step 1.5, reach 18,
    /// trail kept 0.8). Counter: walls; chasing it loses. Mission 3's.
    Sprawler,
    /// Long straight cords (sensors 22.5 degrees apart reading 18 fine
    /// cells out, trail kept 0.95) that hold a few big bodies together and
    /// re-form round a hole, since the trail outlasts it. Counter: starve
    /// it (cut a cord; the one body thread's shared food, `energy_flow`, is
    /// what makes a cut piece starve, and joins this tier once the GPU runs
    /// it). Mission 4's.
    Trunk,
    /// Fed walkers fruit into spores that fly to new food; struck, it
    /// scatters spores (`spore_burst`). Counter: starve it, and don't
    /// strike it near untaken food.
    Sporer,
    // Wary (the scar read away, alarm -1, scar -0.5) was removed 11-12: it
    // kept away from a spot shot again and again (8 of 8 seeds), but
    // scattered fire herded it off every crystal, and random wiped it on 12
    // of 16 held-out seeds, beating every plan; at scar -0.03 with craters,
    // and with the core's pull 8, random still won 3 of 4 dev seeds.
    // (`Reports/dead-ends.md`.)
    /// Habituation, the swarming answer: the same scar, read the other way,
    /// with the Swarmer's alarm: each shot at one place brings more of it
    /// back there (kills a strike rose 16 to 306 over 16 strikes, seed 1).
    /// Counter: move; don't fire twice from one spot, or make it a kill
    /// zone.
    Grudge,
    /// A dormant crust that wakes in a wave and rushes a wound, then is deaf
    /// for 5 s (`sleep_rest`). Counter: bait it, then strike.
    Sleeper,
    /// Walks toward the alarm a strike lays (`alarm_weight` +3), so it
    /// floods the place it was hit. Counter: a kill zone.
    Swarmer,
    /// The Dozer (2026-11-24, Direction's planet 8 and its name): the
    /// Swarmer's charge with the Sleeper's sleep. Away from its crystals'
    /// scent its walkers doze off, so every charge ends in a sleeping
    /// field where it stopped; a shot's alarm wakes the walkers round it,
    /// and awake they charge again. Counter: pick the fights you wake.
    Dozer,
}

/// The shared keys of the spore flight: spores follow the food scent,
/// home only on their second half, land on food, and lay a little trail.
const SPORE: [(&str, &str); 4] = [("spore_scent", "1"), ("spore_reach", "36"), ("spore_land", "1"), ("spore_deposit", "0.2")];

impl Tier {
    pub const ALL: [Tier; 8] = [Tier::Drifter, Tier::Sprawler, Tier::Trunk, Tier::Sporer, Tier::Sleeper, Tier::Swarmer, Tier::Grudge, Tier::Dozer];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Drifter => "drifter",
            Tier::Sprawler => "sprawler",
            Tier::Trunk => "trunk",
            Tier::Grudge => "grudge",
            Tier::Sporer => "sporer",
            Tier::Sleeper => "sleeper",
            Tier::Swarmer => "swarmer",
            Tier::Dozer => "dozer",
        }
    }

    pub fn from_name(name: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.name() == name)
    }

    /// The tier as `key=value` pairs, with the CPU's key names (the ones
    /// `examples/bigdish.rs` takes; angles in degrees).
    pub fn keys(self) -> Vec<(&'static str, &'static str)> {
        match self {
            // Chosen by eye on the race world, seed 1, from 15 candidates
            // (`Reports/mould-tiers-campaign-2026-11-12/`, look.sh). Grazing
            // (graze_weight 10) was the first Drifter: grass fed it to the
            // 50,000-slot cap in 15 s, a flood, not a crawl. Step 0.6 held
            // 3 crystals in 60 s, too still to reach a squad.
            // Then (11-12, the campaign: on mission 2 it never left home) hunger
            // 8 and reach 18: on dev seeds 1-4 an idle squad is touched at
            // 210-544 s on 3 of 4 (never on any before; hunger 4, reach 14
            // or 16 touched 1-2 of 4; keep 0.9 or hunger 16 grew it to the
            // plain mould's size), with 3,700-12,900 walkers at 900 s
            // against plain's 11,400-13,600.
            // Then hunger 16 (11-12 23:00Z, campaign note on First contact,
            // headless, after #143's wading: random wiped hunger 8 on 2 of 4,
            // and it left home only when provoked). On First contact seeds
            // 1-4 at a1f9865, hunger 16 reaches 1-4 more crystals for every
            // hand (idle 2 of 4 reach a second, claim reaches 4 on 2 of 4),
            // random's best bar falls 0.28 -> 0.19 and random loses its
            // squad on 2 of 4 (0 before); strike 0.45 -> 0.33, idle 0.05
            // both. It grows bigger, as the rejected arm said; that is now
            // the point.
            // No germ resistance and frailty 6 (the game designer,
            // 2026-11-17 05:40Z: the germ is strong against the Sporer and
            // the Drifter, 45-55% of the slime from one round in 20 s): the
            // sick pay 60 times the upkeep, the toolkit's. On the race
            // world, seed 0, one round took 37% at frailty 1 and 43.5% at 6
            // or 12, at resistance 0.25 to 1 alike: its droplet bodies are
            // as much as the germ reaches, so it sits just under the band.
            Tier::Drifter => vec![("sensor_angle", "90"), ("keep", "0.93"), ("blocked_deposit", "1"), ("hunger_scent", "16"), ("hunger_at", "1"), ("sensor_offset", "18"), ("germ_resist", "1"), ("germ_upkeep", "6")],
            // Explorers alone (keep 0.9, step 1) starved to 250 walkers by
            // 60 s and let go of every crystal; the faster step and longer
            // reach keep a mesh on 14 of 23. Explore 400 steps held about
            // 1,100 walkers, and in the census (seeds 201-216) every plan
            // and random wiped it, idle survived: newborns start as
            // explorers (age 0) and leave food before they eat. At 200 it
            // holds 17 crystals on seeds 1 and 2, and on dev seeds 1-4
            // random lost the squad 2 of 4 while wall and strike won 4 of 4.
            Tier::Sprawler => vec![("explore_steps", "200"), ("explore_spread", "1"), ("keep", "0.8"), ("step", "1.5"), ("sensor_offset", "18")],
            // Reach 27 with keep 0.97 drew the widest cords but stopped
            // growing at about 1,900 walkers; crowd 0 starved (1,000); two
            // trail passes thicken them further but the GPU has no such key.
            Tier::Trunk => vec![("sensor_angle", "22.5"), ("sensor_offset", "18"), ("keep", "0.95")],
            // 1e-5: at 1e-4 it took all 7 piles by 10 s on 6 of 8 seeds,
            // too fast for the owner's rule (14:59Z, no mould takes the map
            // in about 10 s). Struck, 5% of the fed walkers in the alarm
            // fruit at once (spore_burst with spore_alarm).
            Tier::Sporer => {
                let mut k = SPORE.to_vec();
                // No germ resistance and frailty 6 (the Drifter's note):
                // one round took 33% of it at frailty 1, 39% at 2, 47% at 6
                // and 53% at 12 on the race world, seed 0.
                k.extend([("spore_rate", "0.00001"), ("spore_burst", "0.05"), ("spore_alarm", "1"), ("alarm_keep", "0.98"), ("germ_resist", "1"), ("germ_upkeep", "6")]);
                k
            }
            Tier::Sleeper => vec![
                ("sleep_rate", "0.01"),
                ("sleep_deposit", "0.3"),
                ("wake_scent", "1"),
                ("wake_alarm", "1"),
                ("alarm_keep", "0.98"),
                ("alarm_relay", "20"),
                ("alarm_weight", "3"),
                ("sleep_rest", "600"),
                // A dormant walker dies with chance 1e-4 a fine step (a mean
                // of 10,000 steps, 333 s at 15 ticks of 2 substeps a second;
                // an older comment said 42 s, the 12-04 maths review). A free
                // crust never dies, so a world whose crystals ran dry froze
                // (review 1, 2026-11-11); paying upkeep while asleep lost
                // the bait counter in the world (`Reports/mould-tiers-2026-11-11.md`,
                // *In the Larder world*).
                ("sleep_death", "0.0001"),
                // The germ (the game designer, 2026-11-17 06:36Z and 06:41Z:
                // "useless on a sleeping Sleeper; after a Flare, strong"). A
                // dormant walker neither catches the germ nor lays it, and
                // pays no upkeep, so a germ on the sleeping crust took none
                // at any resistance (deep in it or on the Fork lobe: 21,704
                // and 21,705 against 21,705). A flare wakes the crust and
                // draws it out; a germ on that wave 6 s later, frailty 6 (the
                // sick pay 60 times the upkeep, the toolkit's), took 28% of
                // the body in 20 s at resistance 1 (25% at 2, 20% at 4, 14%
                // at 6, 11% at 10; 0.3% at frailty 1), against 20-40% asked.
                ("germ_resist", "1"),
                ("germ_upkeep", "6"),
            ],
            // Germ resistance 15 (the designer's 10-20% for the Swarmer
            // and Grudge): one round took 12% of the Swarmer on the race
            // world, seed 0 (38% at 6), and 12% of the Grudge.
            Tier::Swarmer => vec![("alarm_keep", "0.98"), ("alarm_weight", "3"), ("germ_resist", "15")],
            // The scar: keep 0.9999 a fine step, gain 0.01 of the alarm, so
            // 16 strikes 2 s apart leave a peak of about 250 that halves in
            // about 231 s (ln 2 / 1e-4 = 6,931 fine steps at 30 a second;
            // an older comment said 40 s, the 12-04 maths review); read at
            // +0.5 beside trail and scent
            // (`Reports/mould-tiers-campaign-2026-11-12.md`, *Habituation*).
            // Germ resistance 15, as the Swarmer's.
            Tier::Grudge => vec![("alarm_keep", "0.98"), ("alarm_weight", "3"), ("scar_keep", "0.9999"), ("scar_gain", "0.01"), ("scar_weight", "0.5"), ("germ_resist", "15")],
            // The Sleeper's sleep (its rate, rest, deposit, wake bars,
            // relay and death in sleep) on the Swarmer's alarm, with the
            // Swarmer's germ resistance: the germ is weak on a charger, and
            // a dormant walker neither catches nor lays it anyway.
            Tier::Dozer => vec![
                ("sleep_rate", "0.01"),
                ("sleep_deposit", "0.3"),
                ("wake_scent", "1"),
                ("wake_alarm", "1"),
                ("alarm_keep", "0.98"),
                ("alarm_relay", "20"),
                ("alarm_weight", "3"),
                ("sleep_rest", "600"),
                ("sleep_death", "0.0001"),
                ("germ_resist", "15"),
            ],
        }
    }

    /// The tier's core (`larder_world::Core`), or None for the plain
    /// mould's (`Core::of(&rules)`: headless, `Rules::core_pull`). Every
    /// mould is headless since the owner's 2026-11-12 20:21Z ruling ("remove
    /// the king rule ... Headless"), so the Sprawler differs only in pulling
    /// nothing and the Grudge only in pulling harder. Read once, by
    /// `Game::with_tier`.
    pub fn core(self) -> Option<super::larder_world::Core> {
        use super::larder_world::{Core, CoreKind, Rules};
        let plain = Core::of(&Rules::default());
        match self {
            // No core and no pull: births go on wherever a walker is fed,
            // so only a wipe ends it, and its start draws nothing onto a
            // squad there (the campaign's mission 3 contains it with
            // walls). Measured when the plain mould still had a fixed core:
            // dev seeds 1-4, craters on: strike +0.96 mean against farm
            // +0.94 and wall +0.91, level; random lost its squad on 2.
            Tier::Sprawler => Some(Core { kind: CoreKind::Headless, pull: 0.0, ..plain }),
            // The whole body converges on soldiers at its core: random's
            // squad wiped on 4 of 4 dev seeds (at 8 too).
            Tier::Grudge => Some(Core { pull: GRUDGE_PULL, ..plain }),
            _ => None,
        }
    }

    /// Sets the tier's keys on CPU big-dish parameters (other fields are
    /// left as they are).
    pub fn apply(self, p: &mut BigParams) {
        for (k, v) in self.keys() {
            set_key(p, k, v).unwrap_or_else(|e| panic!("tier {}: {e}", self.name()));
        }
    }

    /// Sets the tier's keys on the GPU engine's settings, or names the first
    /// key the GPU does not take. Since the GPU life-cycle port it takes
    /// every key of the three tiers; a GPU game must still refuse a tier
    /// that names a key it lacks rather than run without it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn settings(self, s: &mut crate::gpu::Settings) -> Result<(), String> {
        // Set on a copy, so a refusal leaves `s` as it was.
        let mut t = s.clone();
        for (k, v) in self.keys() {
            crate::gpu::set(&mut t, k, v).map_err(|e| format!("tier {} needs {k}, which the GPU engine does not take yet ({e})", self.name()))?;
        }
        *s = t;
        Ok(())
    }
}

/// The Grudge's core pull: twice the plain mould's (`Rules::core_pull` 8).
pub const GRUDGE_PULL: f32 = 16.0;

/// The keys a tier may set, by their CPU names (angles in degrees). Public
/// so a census can try a candidate's keys over a tier (`larderworld
/// keys=`) before it becomes one.
pub fn set_key(p: &mut BigParams, key: &str, v: &str) -> Result<(), String> {
    let f = || v.parse::<f32>().map_err(|e| format!("{key}={v}: {e}"));
    let n = || v.parse::<u16>().map_err(|e| format!("{key}={v}: {e}"));
    match key {
        // The walk.
        "sensor_angle" => p.sensor_angle = f()?.to_radians(),
        "rotate_angle" => p.rotate_angle = f()?.to_radians(),
        "sensor_offset" => p.sensor_offset = f()?,
        "step" => p.step = f()?,
        "keep" => p.keep = f()?,
        "blocked_deposit" => p.blocked_deposit = f()?,
        "explore_steps" => p.explore_steps = n()?,
        // Food and the body (the one-body thread's switches, both engines).
        "scent_offset" => p.scent_offset = f()?,
        "energy_flow" => p.energy_flow = f()?,
        // What barren soil costs a walker (the Sprawler's 1, 2026-12-01;
        // the GPU's `Settings::barren_upkeep`).
        "barren_upkeep" => p.barren_upkeep = f()?.max(0.0),
        // Lossy sharing: food fades as it travels (both engines since 11-13).
        "flow_loss" => p.flow_loss = f()?,
        // A part cut off from its food withers (`BigParams::wither` and its
        // clock; both engines since 11-13).
        "wither" => p.wither = f()?,
        "wither_lag" => p.wither_lag = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?,
        "wither_every" => p.wither_every = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.max(1),
        "wither_reach" => p.wither_reach = v.parse::<u8>().map_err(|e| format!("{key}={v}: {e}"))?.max(1),
        "panic" => p.panic = f()?,
        "panic_r" => p.panic_r = f()?,
        "panic_lean" => p.panic_lean = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(127),
        "panic_creep" => p.panic_creep = f()?,
        "panic_dash" => p.panic_dash = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?,
        // A speck's ripeness (condensing's names; `condense` and `thicken`
        // were deleted 11-17).
        "condense_crowd" => p.condense_crowd = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?,
        "condense_r" => p.condense_r = v.parse::<u8>().map_err(|e| format!("{key}={v}: {e}"))?.clamp(1, 8),
        // Slime breaks away (`BigParams::roam`, both engines since 11-14).
        "roam" => p.roam = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(super::big::RIPE),
        "roam_far" => p.roam_far = f()?,
        "roam_share" => p.roam_share = f()?,
        // The body surges (`BigParams::surge_every`, both engines since 11-15).
        "surge" => p.surge_every = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?,
        "surge_lean" => p.surge_lean = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(super::big::SURGE_MAX),
        "surge_dash" => p.surge_dash = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(super::big::SURGE_MAX),
        "surge_haste" => p.surge_haste = f()?,
        // A raid's pace (`BigParams::raid_lean`, both engines since 11-15;
        // the game sets each raid's target, reach and share).
        "raid_lean" => p.raid_lean = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(super::big::SURGE_MAX),
        "raid_len" => p.raid_len = v.parse::<u32>().map_err(|e| format!("{key}={v}: {e}"))?.min(super::big::SURGE_MAX),
        "raid_haste" => p.raid_haste = f()?,
        // The food scent (W44 of the whole-game review, 11-15).
        "scent_keep" => p.scent_keep = f()?.clamp(0.0, 1.0),
        "fed_scent" => p.fed_scent = f()?.max(0.0),
        "hunger_scent" => p.hunger_scent = f()?,
        // Walker slots (a census plays the window's dense shapes on the CPU:
        // `keys=capacity:50000`, slime-enemy thread 2026-11-13).
        "capacity" => p.capacity = v.parse::<usize>().map_err(|e| format!("{key}={v}: {e}"))?,
        "hunger_at" => p.hunger_at = f()?,
        "far_smell" => p.far_smell = f()?,
        // Fire scares it (the plan's C4; a tier's own trait since 11-17,
        // the fire-shy Sprawler: `run::does_to_you`).
        "fire_alarm" => p.fire_alarm = f()?,
        "explore_spread" => p.explore_spread = f()?,
        "explore_deposit" => p.explore_deposit = f()?,
        // The life cycle.
        "spore_rate" => p.spore_rate = f()?,
        "spore_scent" => p.spore_scent = f()?,
        "spore_alarm" => p.spore_alarm = f()?,
        "spore_burst" => p.spore_burst = f()?,
        "spore_steps" => p.spore_steps = n()?,
        "spore_speed" => p.spore_speed = f()?,
        "spore_reach" => p.spore_reach = f()?,
        "spore_deposit" => p.spore_deposit = f()?,
        "spore_land" => p.spore_land = f()?,
        "spore_rest" => p.spore_rest = n()?,
        "sleep_rate" => p.sleep_rate = f()?,
        "sleep_deposit" => p.sleep_deposit = f()?,
        "wake_scent" => p.wake_scent = f()?,
        "wake_alarm" => p.wake_alarm = f()?,
        "wake_steps" => p.wake_steps = n()?,
        "sleep_rest" => p.sleep_rest = n()?,
        "sleep_death" => p.sleep_death = f()?,
        "alarm_keep" => p.alarm_keep = f()?,
        "alarm_weight" => p.alarm_weight = f()?,
        "flinch" => p.flinch = f()?.max(0.0),
        "germ_resist" => p.germ_resist = f()?.max(0.0),
        "germ_upkeep" => p.germ_upkeep = f()?.max(0.0),
        "alarm_relay" => p.alarm_relay = f()?,
        "scar_keep" => p.scar_keep = f()?,
        "scar_gain" => p.scar_gain = f()?,
        "scar_weight" => p.scar_weight = f()?,
        _ => return Err(format!("{key} is not a tier key")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_every_key_sets() {
        for t in Tier::ALL {
            assert_eq!(Tier::from_name(t.name()), Some(t));
            let mut p = BigParams::today();
            t.apply(&mut p);
            assert_ne!(format!("{p:?}"), format!("{:?}", BigParams::today()), "{} changed nothing", t.name());
        }
        assert_eq!(Tier::from_name("hunter"), None);
    }

    #[test]
    fn each_tier_turns_on_its_rule() {
        let on = |t: Tier| {
            let mut p = BigParams::today();
            t.apply(&mut p);
            p
        };
        assert!(on(Tier::Sporer).spore_rate > 0.0 && on(Tier::Sporer).spore_burst > 0.0);
        assert!(on(Tier::Sleeper).sleep_rate > 0.0 && on(Tier::Sleeper).sleep_rest > 0);
        assert!(on(Tier::Swarmer).alarm_weight > 0.0 && on(Tier::Swarmer).sleep_rate == 0.0);
        assert!(on(Tier::Dozer).alarm_weight > 0.0 && on(Tier::Dozer).sleep_rate > 0.0 && on(Tier::Dozer).sleep_rest > 0);
        assert!((on(Tier::Drifter).sensor_angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6, "degrees become radians");
        assert!(on(Tier::Sprawler).explore_steps > 0 && on(Tier::Sprawler).explore_spread > 0.0);
        {
            use crate::mould::larder_world::{Core, CoreKind, Rules};
            let plain = Core::of(&Rules::default());
            assert_eq!(Tier::Sprawler.core().map(|c| c.kind), Some(CoreKind::Headless));
            assert!(Tier::Grudge.core().is_some_and(|c| c.kind == CoreKind::Headless && c.pull > plain.pull));
            assert!(Tier::Trunk.core().is_none() && Tier::Drifter.core().is_none());
        }
        assert!(on(Tier::Grudge).scar_weight > 0.0 && on(Tier::Grudge).alarm_weight > 0.0);
        assert!(on(Tier::Trunk).sensor_angle < BigParams::today().sensor_angle && on(Tier::Trunk).keep > BigParams::today().keep);
        // Every tier with an alarm rule keeps its alarm (a field that decays
        // in one step does nothing).
        for t in [Tier::Sporer, Tier::Sleeper, Tier::Swarmer, Tier::Grudge, Tier::Dozer] {
            let p = on(t);
            assert!(p.alarm_keep > 0.5, "{}", t.name());
        }
    }

    #[test]
    fn a_tier_runs_and_leaves_the_default_off() {
        let mut p = BigParams { walkers: 600, piles: 3, seed: 3, ..BigParams::today() };
        Tier::Sleeper.apply(&mut p);
        let mut d = crate::mould::big::BigDish::new(p);
        for _ in 0..240 {
            d.tick();
        }
        assert!(d.life_counts()[2] > 0, "no walker fell asleep: {:?}", d.life_counts());
        assert_eq!(BigParams::today().sleep_rate, 0.0);
    }

    #[test]
    fn a_crust_that_can_die_cannot_freeze_the_world() {
        // Growth on, every walker off food falls asleep at once; no food
        // wakes them (`wake_scent` out of reach).
        let dormant_after = |sleep_death: f32| {
            let p = BigParams { walkers: 400, capacity: 800, upkeep: 0.01, piles: 1, seed: 5, sleep_rate: 1.0, wake_scent: 1e9, sleep_death, ..BigParams::today() };
            let mut d = crate::mould::big::BigDish::new(p);
            for _ in 0..600 {
                d.tick();
            }
            d.life_counts()[2]
        };
        let (free, dying) = (dormant_after(0.0), dormant_after(0.01));
        assert!(free >= 20, "free sleepers live on: {free}");
        assert!(dying * 4 < free, "sleepers that can die fade: {dying} against {free}");
    }

    /// Every tier runs on the GPU engine, and its settings make the same
    /// dish parameters as `Tier::apply` on the CPU's (each key reaches its
    /// `BigParams` field through `gpu::big_params`). Before the GPU port this
    /// test checked that the GPU refused each tier, naming it, and left its
    /// settings alone; the Grudge's scar keys were refused until
    /// 2026-11-17.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_gpu_takes_every_tier_as_the_cpu_does() {
        for t in Tier::ALL {
            let mut s = crate::gpu::Settings::big_dish();
            let before = format!("{s:?}");
            t.settings(&mut s).unwrap_or_else(|e| panic!("{e}"));
            assert_ne!(format!("{s:?}"), before, "{} changed nothing", t.name());
            let mut want = crate::gpu::big_params(&crate::gpu::Settings::big_dish(), 1, false);
            t.apply(&mut want);
            assert_eq!(format!("{:?}", crate::gpu::big_params(&s, 1, false)), format!("{want:?}"), "{}", t.name());
            // The sandbox's `tier=` key sets the same.
            let mut by_key = crate::gpu::Settings::big_dish();
            crate::gpu::set(&mut by_key, "tier", t.name()).unwrap();
            assert_eq!(format!("{by_key:?}"), format!("{s:?}"), "tier={}", t.name());
        }
        assert!(crate::gpu::set(&mut crate::gpu::Settings::big_dish(), "tier", "hunter").is_err());
    }

    /// The race world's GPU settings with a tier make its CPU params with
    /// the same tier (bar the fine steps a tick), so a campaign mission's
    /// mould is the same creature in the window and in the census.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn each_tier_on_the_gpu_race_world_is_the_cpus() {
        use crate::gpu::larder_world::{engine_params, race_settings};
        for t in Tier::ALL {
            for (seed, scale, walkers) in [(1, 2, 5_000), (3, 4, 20_000)] {
                let mut cpu = crate::mould::larder_world::race_params(seed, scale, walkers);
                t.apply(&mut cpu);
                let mut s = race_settings(seed, scale, walkers);
                t.settings(&mut s).unwrap_or_else(|e| panic!("{e}"));
                let gpu = BigParams { substeps: cpu.substeps, ..engine_params(&s, scale) };
                assert_eq!(format!("{gpu:?}"), format!("{cpu:?}"), "{} seed {seed} scale {scale}", t.name());
            }
        }
    }
}
