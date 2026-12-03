//! **The strategy bot's memory in a league save** (2026-11-30, the bot
//! review's step 4: judge a bot change at the decision level, by playing
//! alternatives from one saved moment, `league/saves.rs`).
//!
//! The bot keeps its state in thread-locals (`MEM`, `KITING`), not in the
//! game, so a saved game alone does not carry it. It is saved whole rather
//! than rebuilt from the game, because a fresh memory breaks the branch:
//! with `MEM` reset, the commander (`think::Mind`) starts its rates and
//! its 20 s dwell from the load (its `landed` army becomes the army now,
//! so earlier losses vanish, and its kill-rate prior returns), and the bank
//! loop forgets the pumps it placed (`Memory::pumps`, each with its
//! defence sites) and plans them again on their own crystals, the raising
//! ghost's clock and the crystals refused or eaten. That is a different
//! bot from the one that played to the moment, so its branch would judge
//! the reset, not the alternative.
//!
//! The holding groups' gun (`GROUP_ARMS`) is not saved: it comes from the
//! run (`arm_groups`), which the save carries as its text.

use super::think::Posture;
use super::*;

/// The memory and the kiting flag, as bytes for a save.
pub(crate) fn save_memory() -> Result<Vec<u8>, String> {
    let kiting = KITING.with_borrow(|k| *k);
    MEM.with_borrow(|m| bincode::serialize(&(m, kiting))).map_err(|e| format!("save memory: {e}"))
}

/// Reads `save_memory`'s bytes back, for the hand `hand` (the `strat:`
/// spec the branch plays, which `strat_hand` compares with the memory's
/// own to tell a new game), with plan dials `dials` (`key=value` joined by
/// `,`) set on the plan and on the commander's base plan, and posture
/// `force` held until game second `until`.
///
/// With the dials turning the commander off (`think=0`), the plan is its
/// base with the dials: the dials the commander last wrote are its
/// posture's, not the plan's.
pub(crate) fn restore_memory(bytes: &[u8], hand: &str, dials: &[(String, String)], force: Option<(&str, f32)>) -> Result<(), String> {
    let (mut m, kiting): (Memory, bool) = bincode::deserialize(bytes).map_err(|e| format!("load memory: {e}"))?;
    m.spec = hand.strip_prefix("strat:").unwrap_or(hand).to_string();
    for (k, v) in dials {
        m.plan.set(k, v)?;
        if let Some(b) = m.mind.base.as_mut() {
            b.set(k, v)?;
        }
    }
    if m.plan.think == 0 {
        if let Some(b) = m.mind.base.clone() {
            m.plan = b;
        }
    }
    if let Some((key, until)) = force {
        let p = Posture::parse(key).ok_or_else(|| format!("force={key}: expand, fortify, harvest, attack, fallback or mop"))?;
        if m.plan.think == 0 {
            return Err(format!("force={key}: the plan has no commander (think=0)"));
        }
        m.mind.force(p, until);
    }
    MEM.with_borrow_mut(|mm| *mm = m);
    KITING.with_borrow_mut(|k| *k = kiting);
    Ok(())
}

/// Whether `k` is a commander posture's key (`force=`, `ahead=`).
pub(crate) fn is_posture(k: &str) -> bool {
    Posture::parse(k).is_some()
}

/// The commander's last observation row (`LARDER_OBS`), for a branch's
/// `branch-obs` lines: at a branch's start the save's, at its end the
/// alternative's (12-01, the drills as training rows, `research/drills/learn.py`).
pub(crate) fn last_obs() -> Option<String> {
    MEM.with_borrow(|m| m.mind.obs.last().cloned())
}

/// **A forced move** (12-01, the choice hierarchy's level 3: each second
/// the squad moves to one of the 7x7 grid's cells round it or carries on;
/// `research/bot-choices-2026-12-01/choices.md`). A drill alternative
/// `move=DX:DY[:SECS]` sends the main squad to the cell DX, DY squares
/// (`think::grid`'s, half a gun range each) from its middle when the branch
/// starts, and keeps that order on it for SECS over whatever the plan and
/// `edge` chose that second. Buying, building and fire go on as the plan
/// plays them, so a drill compares moves and nothing else. The learned
/// mover (`strat/mover.rs`) sends its picks the same way. Not saved: a
/// branch sets it at load (`force_move`), and `-` clears it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Forced {
    /// Set at load: the cell and the seconds, placed on the first turn,
    /// when the squad's middle and range are known.
    Pending { cell: (i32, i32), secs: f32 },
    /// Placed: the point and the game second it ends.
    On { to: (f32, f32), until: f32 },
}

thread_local! {
    static FORCED: RefCell<Option<Forced>> = const { RefCell::new(None) };
}

/// The cells a forced move may name: the obs grid's, centre 0.
pub(crate) const MOVE_REACH: i32 = (think::GRID as i32 - 1) / 2;

/// Sets (or with `None` clears) the forced move a branch plays.
pub(crate) fn force_move(cell: Option<(i32, i32, f32)>) {
    FORCED.with_borrow_mut(|f| *f = cell.map(|(x, y, secs)| Forced::Pending { cell: (x, y), secs }));
}

/// Whether a forced move is set or on (the mover waits for it to end).
pub(super) fn forced() -> bool {
    FORCED.with_borrow(|f| f.is_some())
}

/// Once a turn, after the plan's (`strat_hand`): the forced move's order
/// on the main squad while it lasts.
pub(super) fn move_turn(g: &mut Game<GpuWorld>) {
    let Some(f) = FORCED.with_borrow(|f| *f) else { return };
    let Some(q) = g.active else { return };
    let Some(m) = g.middle(q) else { return };
    let t = g.time();
    let (to, until) = match f {
        Forced::Pending { cell, secs } => {
            let side = think::CELL * g.gun_range(q) * g.world.scale();
            let to = (m.0 + cell.0 as f32 * side, m.1 + cell.1 as f32 * side);
            FORCED.with_borrow_mut(|f| *f = Some(Forced::On { to, until: t + secs }));
            if std::env::var_os("STRAT_DBG").is_some() {
                eprintln!("MOVE t {t:.1} cell {cell:?} from {m:?} to {to:?} ground {} for {secs} s", g.ground(to.0, to.1));
            }
            (to, t + secs)
        }
        Forced::On { to, until } => (to, until),
    };
    if t >= until {
        FORCED.with_borrow_mut(|f| *f = None);
        return;
    }
    let o = Order::Move(to.0, to.1);
    if !g.members(q).iter().all(|&k| g.soldiers[k].order == o) {
        g.apply(Cmd::SquadOrder(q as u8, o));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_memory_comes_back_with_the_alternatives_dials() {
        let plan = Plan::parse("think=1,go=3").unwrap();
        MEM.with_borrow_mut(|m| {
            *m = Memory { spec: "think=1,go=3,own=walls".into(), plan: plan.clone(), home: Some((4.0, 5.0)), bought: 7, ..Memory::default() };
            m.pumps.push((2, vec![Site { kind: Kind::Turret, at: (1.0, 2.0), b: Some(3), tries: 1 }]));
            m.mind.base = Some(plan.clone());
        });
        let bytes = save_memory().unwrap();
        MEM.with_borrow_mut(|m| *m = Memory::default());
        restore_memory(&bytes, "strat:think=1,go=3,go=4,own=walls", &[("go".into(), "4".into())], Some(("attack", 120.0))).unwrap();
        MEM.with_borrow(|m| {
            // The spec the hand will pass, so `strat_hand` keeps the memory.
            assert_eq!(m.spec, "think=1,go=3,go=4,own=walls");
            assert_eq!((m.home, m.bought, m.pumps.len(), m.pumps[0].1[0].b), (Some((4.0, 5.0)), 7, 1, Some(3)));
            assert_eq!((m.plan.go, m.mind.base.as_ref().unwrap().go), (4, 4));
        });
        // The commander off: the plan is its base, not its last posture's.
        MEM.with_borrow_mut(|m| m.plan.pumps = 6);
        let bytes = save_memory().unwrap();
        restore_memory(&bytes, "strat:x", &[("think".into(), "0".into())], None).unwrap();
        MEM.with_borrow(|m| assert_eq!((m.plan.think, m.plan.pumps), (0, plan.pumps)));
        let bytes = save_memory().unwrap();
        assert!(restore_memory(&bytes, "strat:x", &[], Some(("attack", 1.0))).is_err());
        assert!(restore_memory(&bytes, "strat:x", &[("think".into(), "1".into())], Some(("sideways", 1.0))).is_err());
    }
}
