//! **The learned mover** (12-01, the choice hierarchy's level 3,
//! `research/bot-choices-2026-12-01/choices.md`; Scott 12-01: learn the
//! choices, not hand rules). Every `EVERY` seconds, when no forced move is
//! on, each move the move drill tried (`research/drills/moves.sh`: stand,
//! or 8 ways one range out, held 10 s) is scored from the main squad's view
//! (`view::values`: the slime round it now and two seconds ago, walkable
//! squares, health, bites): the predicted change in the chance of winning
//! the planet a minute on, less the plan's own. The best move goes when its
//! gain passes the margin (`Plan::mover`); the squad is sent to its cell
//! for its seconds (`branch::force_move`, as a drill alternative is), else
//! the plan plays on.
//!
//! The score is one ridge regression for every move (the pooled mover of
//! `research/drills/learn_moves.py --save`) on 19 features of the view and
//! the move's cell (`dest_feats`), in `research/drills/mover-weights.txt`.
//! The file carries one moment's view and the gains Python gave it; the
//! test below checks this file's features and sums give the same, so the
//! bot plays what was judged.
//!
//! 12-01, held out by game on 354 drill moments: it beat the plan as is on
//! 180 moments and lost 116, and the best fixed move 180 to 139 (a first
//! fit, one ridge a move on the whole view, lost to the plan on 40). But in
//! whole games it lost the squad: the capped curve (8b88a6d6, steps 5-12,
//! seeds 1-3, 600 s) wiped it in 53 of 61 games with `mover=0.01` against
//! 27 of 61 without, killing more slime on the way (slime left 32% against
//! 43% on steps 5-8). The drill scores one move and then the plan's play;
//! in a game it moves again every 10 s, into states the drill never saw.
//! Off in the run plan; curve arm `mover`.
//!
//! 12-02, refit with those states (moves4: the drill run with
//! `DIALS=mover=0.01`, so every branch plays on with the mover, 120 s
//! horizon, 96 moments of 34 games on a35ce03c) and moves2's full 205: on
//! 496 moments held out by game it beat the plan 286 to 175 and the best
//! fixed move 234 to 164. On moves4's own moments alone no fixed move beat
//! the mover's play (all near 50/50); the refit picks a move over its
//! margin on 85% of them at `mover=0.01` and 49% at 0.03. Curve arms
//! `mover` and `mover3` measure both before it goes on again.

use super::view;
use super::*;
use std::sync::OnceLock;

/// Seconds between the mover's choices: the drill's hold (`moves.sh` SECS),
/// so it is judged on what it was trained on.
const EVERY: f32 = 10.0;

/// The fitted mover and its check moment.
struct Weights {
    /// The moves: name, cell and seconds.
    moves: Vec<(String, (i32, i32, f32))>,
    mu: Vec<f32>,
    sd: Vec<f32>,
    w: Vec<f32>,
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

/// `move=DX:DY[:SECS]`, as the drill's alternatives.
fn alt_move(a: &str) -> Result<(i32, i32, f32), String> {
    let bad = || format!("no move {a}");
    let p: Vec<&str> = a.strip_prefix("move=").ok_or_else(bad)?.split(':').collect();
    if p.len() < 2 || p.len() > 3 {
        return Err(bad());
    }
    let x = p[0].parse().map_err(|_| bad())?;
    let y = p[1].parse().map_err(|_| bad())?;
    let secs = p.get(2).map_or(Ok(EVERY), |s| s.parse()).map_err(|_| bad())?;
    Ok((x, y, secs))
}

fn parse(text: &str) -> Result<Weights, String> {
    let nums = |s: &str, sep: char| s.split(sep).filter(|x| !x.is_empty()).map(|x| x.parse::<f32>().map_err(|e| format!("{x}: {e}"))).collect::<Result<Vec<f32>, String>>();
    let mut w = Weights { moves: Vec::new(), mu: Vec::new(), sd: Vec::new(), w: Vec::new(), cols: String::new(), check: Vec::new(), expect: Vec::new() };
    for l in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (k, rest) = l.split_once(' ').ok_or_else(|| format!("bad line {l}"))?;
        match k {
            "moves" => w.moves = rest.split_whitespace().map(|m| alt_move(m).map(|c| (m.to_string(), c))).collect::<Result<_, _>>()?,
            "mu" => w.mu = nums(rest, ' ')?,
            "sd" => w.sd = nums(rest, ' ')?,
            "w" => w.w = nums(rest, ' ')?,
            "cols" => w.cols = rest.to_string(),
            "check" => w.check = nums(rest, ',')?,
            "expect" => w.expect = nums(rest, ' ')?,
            _ => return Err(format!("bad line {k}")),
        }
    }
    let n = FEATS + 1;
    if w.moves.is_empty() || w.mu.len() != n || w.sd.len() != n || w.w.len() != n {
        return Err(format!("weights are not {n} long, or no moves"));
    }
    Ok(w)
}

/// `dest_feats`' length.
const FEATS: usize = 19;

/// The features of view `v` (`view::values`) and a move to cell `(dx, dy)`,
/// as `learn_moves.py`'s `dest_feats`: the slime at the cell and in the 3x3
/// round it (log), that 3x3's change over two seconds (signed log), the
/// cell walkable, the slime and its change round the squad, all the grid's
/// slime and its change, the move's length, how far it goes toward the
/// slime's middle (and that times the slime, its change, bites and wounds),
/// health, its low, bitten, aiming, log size.
fn dest_feats(v: &[f32], (dx, dy): (i32, i32)) -> Vec<f32> {
    let g = think::GRID;
    let h = (g / 2) as i32;
    let n = g * g;
    let b = view::HIST * n + n;
    if v.len() < b + 9 {
        return Vec::new();
    }
    let s0 = |x: i32, y: i32| v[(y + h) as usize * g + (x + h) as usize] as f64;
    let ch = |x: i32, y: i32| s0(x, y) - v[2 * n + (y + h) as usize * g + (x + h) as usize] as f64;
    let boxed = |f: &dyn Fn(i32, i32) -> f64, x: i32, y: i32, r: i32| {
        let mut t = 0.0;
        for yy in (y - r).max(-h)..=(y + r).min(h) {
            for xx in (x - r).max(-h)..=(x + r).min(h) {
                t += f(xx, yy);
            }
        }
        t
    };
    let sl = |z: f64| if z == 0.0 { 0.0 } else { z.signum() * z.abs().ln_1p() };
    let (mut tot, mut cx, mut cy, mut dch) = (0.0, 0.0, 0.0, 0.0);
    for y in -h..=h {
        for x in -h..=h {
            tot += s0(x, y);
            cx += s0(x, y) * x as f64;
            cy += s0(x, y) * y as f64;
            dch += ch(x, y);
        }
    }
    if tot > 0.0 {
        cx /= tot;
        cy /= tot;
    }
    let d = ((dx * dx + dy * dy) as f64).sqrt();
    let toward = if d > 0.0 { (dx as f64 * cx + dy as f64 * cy) / (d * cx.hypot(cy).max(1e-6)) } else { 0.0 };
    let at = |i: usize| v[b + i] as f64;
    let open = v[3 * n + (dy + h) as usize * g + (dx + h) as usize] as f64;
    [
        boxed(&s0, dx, dy, 0).ln_1p(),
        boxed(&s0, dx, dy, 1).ln_1p(),
        sl(boxed(&ch, dx, dy, 1)),
        open,
        boxed(&s0, 0, 0, 1).ln_1p(),
        sl(boxed(&ch, 0, 0, 1)),
        tot.ln_1p(),
        sl(dch),
        d / 2.83,
        toward,
        toward * tot.ln_1p(),
        toward * sl(dch),
        at(1),
        at(2),
        at(3),
        at(4),
        at(0).ln_1p(),
        toward * at(3),
        toward * (1.0 - at(2)),
    ]
    .iter()
    .map(|&x| x as f32)
    .collect()
}

impl Weights {
    /// Each move's predicted gain over the plan for view `v`, in `moves`' order.
    fn gains(&self, v: &[f32]) -> Vec<f32> {
        self.moves
            .iter()
            .map(|(_, c)| {
                let f = dest_feats(v, (c.0, c.1));
                std::iter::once(1.0).chain(f).zip(self.mu.iter().zip(&self.sd)).zip(&self.w).map(|((x, (m, s)), &w)| ((x - m) / s) as f64 * w as f64).sum::<f64>() as f32
            })
            .collect()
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
    let s = w.gains(&v);
    let Some((i, &gain)) = s.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)) else { return };
    let (name, mv) = &w.moves[i];
    let go = gain > margin;
    if std::env::var_os("STRAT_DBG").is_some() {
        eprintln!("MOVER t {t:.1} best {name} {gain:+.4}{}", if go { " go" } else { "" });
    }
    if go {
        branch::force_move(Some(*mv));
        MEM.with_borrow_mut(|m| m.mover_t = Some(t + mv.2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weights_score_their_check_moment_as_python_did() {
        let w = parse(TEXT).unwrap();
        assert_eq!(w.cols, view::header(), "the weights were fitted on another view's columns");
        let s = w.gains(&w.check);
        assert_eq!(s.len(), w.expect.len());
        for ((m, got), want) in w.moves.iter().zip(&s).zip(&w.expect) {
            assert!((got - want).abs() < 1e-5, "{}: {got} against Python's {want}", m.0);
        }
    }

    #[test]
    fn a_move_reads_as_the_drills_do() {
        assert_eq!(alt_move("move=-2:0:10"), Ok((-2, 0, 10.0)));
        assert_eq!(alt_move("move=1:1"), Ok((1, 1, EVERY)));
        assert!(alt_move("-").is_err());
    }
}
