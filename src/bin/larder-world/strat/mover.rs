//! **The learned mover** (12-01, the choice hierarchy's level 3,
//! `research/bot-choices-2026-12-01/choices.md`; Scott 12-01: learn the
//! choices, not hand rules). Every `EVERY` seconds, when no forced move is
//! on, the main squad's view (`view::values`: the slime round it now and two
//! seconds ago, walkable squares, health, bites, its order, the posture) is
//! scored for each move the move drill tried (`research/drills/moves.sh`:
//! the plan as is, stand, 8 ways one range out, each held 10 s). When the
//! best move beats the plan's own by the margin (`Plan::mover`, in the
//! drill's units: the change in the chance of winning the planet a minute
//! on), the squad is sent there for the move's seconds
//! (`branch::force_move`, as a drill alternative is); else the plan plays on.
//!
//! The scores are one ridge regression a move, fitted by
//! `research/drills/learn_moves.py --save` on the drill's moments in all 8
//! turns and mirrors of the square, into
//! `research/drills/mover-weights.txt`. The file carries one moment's view
//! and the scores Python gave it; the test below checks this file's
//! features and sums give the same, so the bot plays what was judged.
//!
//! Off by default (`mover=0`), and off in the run plan: the first fit, on
//! 40 moments of the PC's drill, lost to the plan held out (8 moments
//! better, 17 worse). It goes in the run plan once a fit beats the plan and
//! the best fixed move held out, and then the plan on the capped curve
//! (arm `mover`; the road map's level-3 gate).

use super::view;
use super::*;
use std::sync::OnceLock;

/// Seconds between the mover's choices: the drill's hold (`moves.sh` SECS),
/// so it is judged on what it was trained on.
const EVERY: f32 = 10.0;

/// One move the mover can pick: `None` is the plan as is.
struct Alt {
    name: String,
    mv: Option<(i32, i32, f32)>,
    w: Vec<f32>,
}

/// The fitted mover and its check moment.
struct Weights {
    alts: Vec<Alt>,
    mu: Vec<f32>,
    sd: Vec<f32>,
    cols: String,
    check: Vec<f32>,
    expect: Vec<f32>,
}

const TEXT: &str = include_str!("../../../../research/drills/mover-weights.txt");

fn weights() -> Option<&'static Weights> {
    static W: OnceLock<Option<Weights>> = OnceLock::new();
    W.get_or_init(|| match parse(TEXT) {
        Ok(w) => Some(w),
        Err(e) => {
            eprintln!("strat: mover weights: {e}");
            None
        }
    })
    .as_ref()
}

/// `move=DX:DY[:SECS]` (as the drill's alternatives), `-` the plan.
fn alt_move(a: &str) -> Result<Option<(i32, i32, f32)>, String> {
    if a == "-" {
        return Ok(None);
    }
    let bad = || format!("no move {a}");
    let p: Vec<&str> = a.strip_prefix("move=").ok_or_else(bad)?.split(':').collect();
    if p.len() < 2 || p.len() > 3 {
        return Err(bad());
    }
    let x = p[0].parse().map_err(|_| bad())?;
    let y = p[1].parse().map_err(|_| bad())?;
    let secs = p.get(2).map_or(Ok(EVERY), |s| s.parse()).map_err(|_| bad())?;
    Ok(Some((x, y, secs)))
}

fn parse(text: &str) -> Result<Weights, String> {
    let nums = |s: &str, sep: char| s.split(sep).filter(|x| !x.is_empty()).map(|x| x.parse::<f32>().map_err(|e| format!("{x}: {e}"))).collect::<Result<Vec<f32>, String>>();
    let mut w = Weights { alts: Vec::new(), mu: Vec::new(), sd: Vec::new(), cols: String::new(), check: Vec::new(), expect: Vec::new() };
    for l in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (k, rest) = l.split_once(' ').ok_or_else(|| format!("bad line {l}"))?;
        match k {
            "alts" => {}
            "mu" => w.mu = nums(rest, ' ')?,
            "sd" => w.sd = nums(rest, ' ')?,
            "w" => {
                let (name, ws) = rest.split_once(' ').ok_or("bad w line")?;
                w.alts.push(Alt { name: name.to_string(), mv: alt_move(name)?, w: nums(ws, ' ')? });
            }
            "cols" => w.cols = rest.to_string(),
            "check" => w.check = nums(rest, ',')?,
            "expect" => w.expect = nums(rest, ' ')?,
            _ => return Err(format!("bad line {k}")),
        }
    }
    let n = feats(&w.check).len() + 1;
    if w.mu.len() != n || w.sd.len() != n || w.alts.iter().any(|a| a.w.len() != n) {
        return Err(format!("weights are not {n} long"));
    }
    if !w.alts.iter().any(|a| a.mv.is_none()) {
        return Err("no `-` (the plan as is)".into());
    }
    Ok(w)
}

/// The view as `learn_moves.py`'s `feats` sees it, unturned: the slime now
/// (log), its change over two seconds (signed log), walkable squares,
/// health, health's low, bitten, aiming, log size, the order's point in
/// sixths, the order kind and the posture one-hot.
fn feats(v: &[f32]) -> Vec<f32> {
    let g = think::GRID * think::GRID;
    let b = view::HIST * g + g;
    if v.len() < b + 9 {
        return Vec::new();
    }
    let mut f = Vec::with_capacity(3 * g + 21);
    f.extend(v[..g].iter().map(|x| x.ln_1p()));
    f.extend((0..g).map(|i| {
        let d = v[i] - v[2 * g + i];
        if d == 0.0 { 0.0 } else { d.signum() * d.abs().ln_1p() }
    }));
    f.extend_from_slice(&v[view::HIST * g..b]);
    f.extend([v[b + 1], v[b + 2], v[b + 3], v[b + 4], v[b].ln_1p(), v[b + 6] / 6.0, v[b + 7] / 6.0]);
    f.extend((0..8).map(|k| if v[b + 5] as i32 == k { 1.0 } else { 0.0 }));
    f.extend((0..6).map(|k| if v[b + 8] as i32 == k { 1.0 } else { 0.0 }));
    f
}

impl Weights {
    /// Each alternative's predicted score for view `v`, in `alts`' order.
    fn scores(&self, v: &[f32]) -> Vec<f32> {
        let f = feats(v);
        let x: Vec<f64> = std::iter::once(1.0).chain(f).zip(self.mu.iter().zip(&self.sd)).map(|(x, (m, s))| ((x - m) / s) as f64).collect();
        self.alts.iter().map(|a| x.iter().zip(&a.w).map(|(x, &w)| x * w as f64).sum::<f64>() as f32).collect()
    }
}

/// Once a turn, after the view is remembered and before the forced move is
/// placed (`strat_hand`): with `margin` > 0, the mover's pick every
/// `EVERY` seconds.
pub(super) fn turn(g: &Game<GpuWorld>, margin: f32) {
    if margin <= 0.0 || branch::forced() {
        return;
    }
    let t = g.time();
    if MEM.with_borrow(|m| m.mover_t.is_some_and(|next| t < next)) {
        return;
    }
    let (Some(w), Some(v)) = (weights(), view::values(g)) else { return };
    MEM.with_borrow_mut(|m| m.mover_t = Some(t + EVERY));
    let s = w.scores(&v);
    let plan = w.alts.iter().zip(&s).filter(|(a, _)| a.mv.is_none()).map(|(_, &x)| x).fold(f32::MIN, f32::max);
    let Some((best, &top)) = w.alts.iter().zip(&s).filter(|(a, _)| a.mv.is_some()).max_by(|a, b| a.1.total_cmp(b.1)) else { return };
    let go = top - plan > margin;
    if std::env::var_os("STRAT_DBG").is_some() {
        eprintln!("MOVER t {t:.1} best {} {top:+.4} plan {plan:+.4}{}", best.name, if go { " go" } else { "" });
    }
    if go {
        branch::force_move(best.mv);
        MEM.with_borrow_mut(|m| m.mover_t = Some(t + best.mv.map_or(EVERY, |x| x.2)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weights_score_their_check_moment_as_python_did() {
        let w = parse(TEXT).unwrap();
        assert_eq!(w.cols, view::header(), "the weights were fitted on another view's columns");
        let s = w.scores(&w.check);
        assert_eq!(s.len(), w.expect.len());
        for ((a, got), want) in w.alts.iter().zip(&s).zip(&w.expect) {
            assert!((got - want).abs() < 1e-4, "{}: {got} against Python's {want}", a.name);
        }
    }

    #[test]
    fn a_move_reads_as_the_drills_do() {
        assert_eq!(alt_move("-"), Ok(None));
        assert_eq!(alt_move("move=-2:0:10"), Ok(Some((-2, 0, 10.0))));
        assert_eq!(alt_move("move=1:1"), Ok(Some((1, 1, EVERY))));
        assert!(alt_move("stay").is_err());
    }
}
