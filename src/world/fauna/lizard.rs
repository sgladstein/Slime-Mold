//! **Rock lizards** (2026-12-12; Scott 04:01Z, "improve wildlife
//! visuals, animation, and variety"): small lizards basking on the rock's
//! rim, a few cells in from its edge. Each lies still in the sun, its
//! head turning now and then, then darts a few cells in a quick run (its
//! body and tail swinging side to side, its legs paddling in diagonal
//! pairs) and freezes again. Soldiers near, a shot or the slime send it
//! dashing into a crack in the rock, out of sight, until all is quiet.
//! They give the barrens and the highlands, with little else on the
//! ground, life underfoot. None in the caves or the core; their own
//! random numbers, so nothing else changes.

use super::{edt, hyp, lerp, wrap, Drawn, Land, Pts, Rng, Slime, LIZARD, TAU};

/// Its length nose to tail tip, animal cells (the tail a little over
/// half): bigger than life, so it reads as a lizard at zoom 6, not a
/// speck (a speck reads as a slime walker).
const LENGTH: f32 = 3.4;
/// A dart's speed, cells a second, and how far it runs.
const DART: f32 = 7.0;
const RUN: (f32, f32) = (2.0, 9.0);
/// How near soldiers, a shot or the slime send it into a crack, cells.
const SHY: f32 = 18.0;
const SHOT_SHY: f32 = 40.0;
const SLIME_SHY: f32 = 6.0;
/// Where on the rock it lives: this far in from the rock's edge, cells.
const RIM: (f32, f32) = (0.8, 6.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Bask,
    Dart,
    Hide,
}

struct Lizard {
    x: f32,
    y: f32,
    h: f32,
    act: Act,
    until: f32,
    to: (f32, f32),
    /// Its stride (radians), how fast it runs (0-1), its tail's curl
    /// (-1-1), how much of it shows (0 in a crack), and its head's turn.
    gait: f32,
    run: f32,
    curl: f32,
    show: f32,
    look: f32,
    size: f32,
    /// The heading it turns to standing, and how fast it turns (radians
    /// a second, eased; drawn as its body bending into the turn).
    aim: f32,
    turn: f32,
}

pub(super) struct Lizards {
    list: Vec<Lizard>,
    rng: Rng,
    /// How far in from the rock's edge each animal cell is (0 off rock).
    rim: Vec<f32>,
    w: usize,
    h: usize,
}

impl Lizards {
    pub(super) fn empty() -> Self {
        Lizards { list: Vec::new(), rng: Rng::new(0), rim: Vec::new(), w: 0, h: 0 }
    }

    fn rim_at(&self, x: f32, y: f32) -> f32 {
        if x < 0.0 || y < 0.0 || x >= self.w as f32 || y >= self.h as f32 {
            return 0.0;
        }
        self.rim[y as usize * self.w + x as usize]
    }

    fn on_rim(&self, x: f32, y: f32) -> bool {
        let r = self.rim_at(x, y);
        r >= RIM.0 && r <= RIM.1
    }

    /// The planet's lizards: one per 220 cells of rock rim, three to
    /// fourteen, half as many again on the barrens and the highlands.
    pub(super) fn new(land: &Land, flora: Option<u8>, seed: u64, away: &[(f32, f32)], t0: f32) -> Self {
        let (w, h) = (land.w, land.h);
        let mut rng = Rng::new(seed ^ 0x112A_4D50_0000_0003);
        let rim = edt(w, h, |i| !land.stone[i] || land.wet[i]);
        let mut me = Lizards { list: Vec::new(), rng: Rng::new(0), rim, w, h };
        if matches!(flora, Some(6) | Some(7)) {
            return me;
        }
        let mut spots = Vec::new();
        for y in (1..h).step_by(2) {
            for x in (1..w).step_by(2) {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                if me.on_rim(p.0, p.1) {
                    spots.push(p);
                }
            }
        }
        if spots.len() < 30 {
            return me;
        }
        let dry = matches!(flora, Some(1) | Some(5));
        let n = ((spots.len() as f32 / 220.0 * if dry { 1.5 } else { 1.0 }) as usize).clamp(3, 14);
        for _ in 0..n {
            for _ in 0..200 {
                let p = spots[rng.int(0, spots.len())];
                if away.iter().any(|a| hyp(a.0 - p.0, a.1 - p.1) < 40.0) || me.list.iter().any(|o| hyp(o.x - p.0, o.y - p.1) < 12.0) {
                    continue;
                }
                let h = rng.f() * TAU;
                me.list.push(Lizard {
                    x: p.0,
                    y: p.1,
                    h,
                    act: Act::Bask,
                    until: t0 + 1.0 + 6.0 * rng.f(),
                    to: p,
                    gait: rng.f() * TAU,
                    run: 0.0,
                    curl: rng.f() * 2.0 - 1.0,
                    show: 1.0,
                    look: 0.0,
                    size: 0.85 + 0.3 * rng.f(),
                    aim: h,
                    turn: 0.0,
                });
                break;
            }
        }
        me.rng = rng;
        me
    }

    /// A place on the rim `lo`-`hi` cells off, heading roughly `toward`
    /// (any way if none fits).
    fn run_to(&mut self, x: f32, y: f32, toward: f32, spread: f32, lo: f32, hi: f32) -> Option<(f32, f32)> {
        for _ in 0..12 {
            let a = toward + (self.rng.f() - 0.5) * spread;
            let d = lo + (hi - lo) * self.rng.f();
            let p = (x + a.cos() * d, y + a.sin() * d);
            // the whole run on rock
            if self.on_rim(p.0, p.1) && self.rim_at((x + p.0) * 0.5, (y + p.1) * 0.5) > 0.3 {
                return Some(p);
            }
        }
        None
    }

    /// Each to time `t`, `dt` on, fearing `soldiers`, `shots` (fired or
    /// landed lately: animal cells, when) and the slime.
    pub(super) fn step(&mut self, dt: f32, t: f32, soldiers: &Pts, slime: &Slime, shots: &[(f32, f32, f32)]) {
        for k in 0..self.list.len() {
            let (x, y) = (self.list[k].x, self.list[k].y);
            let near = |r: f32| soldiers.nearest(x, y, r).map(|(p, _)| p);
            let threat = near(SHY)
                .or_else(|| shots.iter().find(|s| s.2 > t - 1.0 && hyp(s.0 - x, s.1 - y) < SHOT_SHY).map(|s| (s.0, s.1)))
                .or_else(|| {
                    // away from the walkers' middle near it (it ran west
                    // from any slime: the 12-12 review)
                    (slime.raw_d(x, y, SLIME_SHY) <= SLIME_SHY).then(|| {
                        let c = slime.near(x, y, SLIME_SHY + 2.0).1;
                        if hyp(c.0 - x, c.1 - y) > 0.1 { c } else { (x + 1.0, y) }
                    })
                });
            let act = self.list[k].act;
            if let Some(q) = threat {
                if act != Act::Hide && !(act == Act::Dart && self.list[k].until.is_infinite()) {
                    // a dash away from it, into a crack
                    let away = (y - q.1).atan2(x - q.0);
                    let to = self.run_to(x, y, away, 1.6, 2.0, 5.0).unwrap_or((x, y));
                    let b = &mut self.list[k];
                    b.act = Act::Dart;
                    b.to = to;
                    // a dash ends hidden (`until` marks it)
                    b.until = f32::INFINITY;
                }
            }
            let r = self.rng.f();
            let r2 = self.rng.f();
            let quiet = near(SHY + 7.0).is_none() && slime.raw_d(x, y, SLIME_SHY + 4.0) > SLIME_SHY + 4.0;
            let b = &mut self.list[k];
            let ease = |v: f32, to: f32, rate: f32| lerp(v, to, 1.0 - (-dt * rate).exp());
            let h0 = b.h;
            match b.act {
                Act::Bask => {
                    b.run = ease(b.run, 0.0, 12.0);
                    b.show = ease(b.show, 1.0, 4.0);
                    // turning round where it lies: quick, a few steps,
                    // its body bending (Scott 12-12 22:02Z: animals spun
                    // on their middles; this one turned 1.5 rad in a
                    // frame)
                    let dh = wrap(b.aim - b.h);
                    if dh.abs() > 0.01 {
                        b.h = wrap(b.h + dh.clamp(-5.0 * dt, 5.0 * dt));
                        b.gait += TAU * 3.0 * dt;
                    }
                    // the head turns, now and then
                    if r < dt * 0.5 {
                        b.look = (r2 - 0.5) * 1.2;
                    }
                    if t >= b.until {
                        // its run is picked below (`to` where it stands
                        // marks it; `until` finite: not a dash to hide)
                        b.act = Act::Dart;
                        b.to = (b.x, b.y);
                        b.until = 0.0;
                    }
                }
                Act::Dart => {
                    let d = hyp(b.to.0 - b.x, b.to.1 - b.y);
                    if d > 0.15 {
                        let want = (b.to.1 - b.y).atan2(b.to.0 - b.x);
                        b.h = wrap(b.h + wrap(want - b.h).clamp(-9.0 * dt, 9.0 * dt));
                        let v = DART * (d / 0.8).min(1.0);
                        b.x += b.h.cos() * v * dt;
                        b.y += b.h.sin() * v * dt;
                        b.run = ease(b.run, 1.0, 14.0);
                        b.gait += TAU * 6.0 * dt * b.run.max(0.3);
                        b.look = ease(b.look, 0.0, 10.0);
                        b.aim = b.h;
                    } else if b.until.is_infinite() {
                        b.act = Act::Hide;
                        b.until = t + 8.0 + 12.0 * r;
                    } else {
                        b.act = Act::Bask;
                        b.curl = r2 * 2.0 - 1.0;
                        b.until = t + 2.0 + 8.0 * r;
                    }
                }
                Act::Hide => {
                    b.run = ease(b.run, 0.0, 12.0);
                    b.show = (b.show - dt / 0.25).max(0.0);
                    if t >= b.until && quiet {
                        b.act = Act::Bask;
                        b.until = t + 3.0 + 6.0 * r;
                    }
                }
            }
            b.turn = ease(b.turn, wrap(b.h - h0) / dt.max(1e-4), 10.0);
        }
        // a basking lizard whose time is up picks its run here (it needs
        // the rim, which `b` above holds no borrow of)
        for k in 0..self.list.len() {
            let b = &self.list[k];
            if b.act == Act::Dart && b.until.is_finite() && b.to == (b.x, b.y) {
                let (x, y, h) = (b.x, b.y, b.h);
                let to = self.run_to(x, y, h, 3.0, RUN.0, RUN.1);
                let r = self.rng.f();
                let b = &mut self.list[k];
                match to {
                    Some(p) => b.to = p,
                    None => {
                        // nowhere to run that way: it turns and basks a
                        // while before it looks again (with `until` left
                        // at 0 it looked again every step and spun on
                        // the spot; the 12-12 review)
                        b.act = Act::Bask;
                        b.aim = wrap(b.h + 1.5);
                        b.until = t + 1.0 + 2.0 * r;
                    }
                }
            }
        }
    }

    /// Their marks, on the ground.
    pub(super) fn drawn(&self, u: f32, kin: u8, ground: &mut Vec<Drawn>) {
        for (k, b) in self.list.iter().enumerate() {
            if b.show < 0.02 {
                continue;
            }
            ground.push(Drawn {
                kind: LIZARD,
                at: (b.x * u, b.y * u),
                size: LENGTH * b.size * u,
                shadow: 0.25 * u,
                heading: b.h,
                // stride, run, tail curl, head turn
                p: [b.gait.rem_euclid(TAU) / TAU, b.run, 0.5 + 0.5 * b.curl, 0.5 + 0.5 * (b.look / 0.6).clamp(-1.0, 1.0)],
                fade: b.show,
                wet: 0.0,
                damp: 0.0,
                kin,
                id: super::mark_id(k, 0x11ad),
                tuck: 0.0,
                bend: (b.turn / 6.0).clamp(-1.0, 1.0),
            });
        }
    }

    /// Where each is (animal cells), for the log.
    pub(super) fn places(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.list.iter().map(|b| (b.x, b.y))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ground, map};
    use super::super::{Fauna, Now};
    use super::*;

    fn now<'a>(t: f32, soldiers: &'a [(f32, f32, bool)]) -> Now<'a> {
        Now { t, soldiers, stepped: true, shots: &[], bullets: &[], bare: None, slime: None, wall: None, front: None, turrets: &[], charge: &[] }
    }

    #[test]
    fn a_lizard_with_nowhere_to_run_turns_now_and_then_and_never_spins() {
        // a scrap of rock rim too small for any run (2-9 cells)
        let (w, h) = (40, 40);
        let mut rim = vec![0.0; w * h];
        for y in 19..21 {
            for x in 19..21 {
                rim[y * w + x] = 1.0;
            }
        }
        let mut z = Lizards { list: Vec::new(), rng: Rng::new(5), rim, w, h };
        z.list.push(Lizard { x: 20.0, y: 20.0, h: 0.0, act: Act::Bask, until: 0.5, to: (20.0, 20.0), gait: 0.0, run: 0.0, curl: 0.0, show: 1.0, look: 0.0, size: 1.0, aim: 0.0, turn: 0.0 });
        let (soldiers, slime) = (Pts::new(w, h), Slime::empty(w, h));
        let (mut turns, mut most, mut total) = (0, 0.0f32, 0.0f32);
        let mut t = 0.0;
        while t < 20.0 {
            let (was, aim) = (z.list[0].h, z.list[0].aim);
            z.step(1.0 / 30.0, t, &soldiers, &slime, &[]);
            t += 1.0 / 30.0;
            turns += usize::from(wrap(z.list[0].aim - aim).abs() > 1.0);
            let d = wrap(z.list[0].h - was).abs();
            most = most.max(d);
            total += d;
        }
        // a look round every 1-3 s (it turned every step, spinning, until
        // the 12-12 review)
        assert!((4..=20).contains(&turns), "{turns} turns round in 20 s");
        // each over a few steps, never in one frame (Scott 12-12 22:02Z:
        // it turned 1.5 rad in a frame), and no more than it meant to
        assert!(most <= 5.0 / 30.0 + 1e-4, "{most:.2} rad in a step");
        assert!(total <= turns as f32 * 1.5 + 0.1, "{total:.1} rad turned for {turns} turns");
    }

    #[test]
    fn lizards_bask_and_dart_on_the_rock_and_hide_from_soldiers() {
        // a block of rock in the meadow
        let mut m = map(400, 300, None);
        for y in 180..260 {
            for x in 220..340 {
                m.rock[y * m.w + x] = true;
            }
        }
        let g = ground(&m);
        let mut f = Fauna::new(&g, &now(0.0, &[]));
        let n = f.lizards.list.len();
        assert!(n >= 3, "{n} lizards");
        let mut t = 0.0;
        let mut darts = 0;
        while t < 40.0 {
            t += 1.0 / 30.0;
            f.step(&now(t, &[]));
            for b in &f.lizards.list {
                assert!(f.lizards.rim_at(b.x, b.y) > 0.0, "a lizard off the rock at {:.1},{:.1}", b.x, b.y);
                darts += usize::from(b.act == Act::Dart);
            }
        }
        assert!(darts > 0, "none ever moved");
        // a soldier by the first: it hides, and comes out once it has gone
        let (x0, y0) = (f.lizards.list[0].x, f.lizards.list[0].y);
        let soldiers = [(x0 + 10.0, y0, true)];
        for _ in 0..90 {
            t += 1.0 / 30.0;
            f.step(&now(t, &soldiers));
        }
        assert_eq!(f.lizards.list[0].act, Act::Hide);
        assert!(f.lizards.list[0].show < 0.05, "still showing {:.2}", f.lizards.list[0].show);
        for _ in 0..(30 * 30) {
            t += 1.0 / 30.0;
            f.step(&now(t, &[]));
        }
        assert!(f.lizards.list[0].act != Act::Hide, "never came out");
    }
}
