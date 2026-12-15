//! **Soaring raptors** (2026-12-12; Scott 04:01Z, "improve wildlife
//! visuals, animation, and variety"): a few big birds circling high on
//! the planet's thermals, their broad fingered wings tilting in the light
//! as they bank and a big soft shadow sweeping the ground under them. They
//! read at zoom 6, where the small birds and grazers are specks, and they
//! give the planets with little else (the barrens, the highlands) some
//! life overhead.
//!
//! Each circles a thermal that drifts with the planet's wind, riding it
//! for 20 to 60 seconds, then glides off on a straight line to another,
//! beating its wings a few times as it sets off. Gunfire under it puts it
//! off to a thermal away from the shots. High above everything, it fears
//! nothing else. Their own random numbers (nothing else's change), and
//! none in the caves or the core, as for every animal.

use super::{hyp, lerp, wrap, Drawn, Rng, RAPTOR, TAU};

/// Cells a second circling, and gliding between thermals.
const PACE: f32 = 7.5;
const GLIDE: f32 = 11.0;
/// How fast a thermal drifts with the wind, cells a second.
const DRIFT: f32 = 0.6;
/// Its body's length, animal cells (its span about 2.6 times that:
/// twice a soldier across, as an eagle over a man).
const LENGTH: f32 = 4.5;
/// Most bank, radians, and how fast it can turn gliding, radians a second.
const BANK: f32 = 0.55;
const TURN: f32 = 0.7;
/// A shot within this of the ground under it puts it off, cells.
const SHY: f32 = 45.0;
/// Wingbeats a second when it flaps, and how long a burst lasts, s.
const BEAT: f32 = 2.2;
const BURST: f32 = 1.6;

struct Raptor {
    x: f32,
    y: f32,
    /// Its heading, and its bank (negative left), radians.
    h: f32,
    bank: f32,
    /// The thermal it circles: its middle, radius, which way round (1
    /// counter-clockwise on screen, -1 clockwise), and where on it.
    cx: f32,
    cy: f32,
    r: f32,
    dir: f32,
    ang: f32,
    /// Gliding to a new thermal's middle.
    glide: Option<(f32, f32)>,
    /// When it leaves this thermal.
    until: f32,
    /// How high, 0-1 (its shadow falls further the higher it is).
    alt: f32,
    /// Seconds of flapping left, and where it is in the beat.
    flap: f32,
    phase: f32,
    /// How far its hands are swept back, 0-1: a glide flexes the wings
    /// and closes the tail; circling spreads both.
    sweep: f32,
    size: f32,
}

pub(super) struct Raptors {
    list: Vec<Raptor>,
    rng: Rng,
    wind: (f32, f32),
    w: f32,
    h: f32,
}

impl Raptors {
    /// The planet's raptors: one per 70,000 animal cells of map, two to
    /// five, a few more where the ground is open and dry (the barrens, the
    /// highlands); none in the caves or the core. `t0`: the game time
    /// they are made at (a game resumed or filmed from later on).
    pub(super) fn new(w: usize, h: usize, flora: Option<u8>, seed: u64, away: &[(f32, f32)], t0: f32) -> Self {
        let mut rng = Rng::new(seed ^ 0x5A0A_2B1D_C0DE_0001);
        let wa = rng.f() * TAU;
        let wind = (wa.cos() * DRIFT, wa.sin() * DRIFT);
        let (wf, hf) = (w as f32, h as f32);
        let mut list = Vec::new();
        if !matches!(flora, Some(6) | Some(7)) {
            let open = matches!(flora, Some(1) | Some(5));
            let n = ((w * h) as f32 / 70_000.0).round().clamp(2.0, 5.0) as usize + usize::from(open);
            for _ in 0..n {
                // a thermal away from where the squad lands
                let mut c = (wf * 0.5, hf * 0.5);
                for _ in 0..60 {
                    let p = (40.0 + rng.f() * (wf - 80.0).max(1.0), 40.0 + rng.f() * (hf - 80.0).max(1.0));
                    c = p;
                    if away.iter().all(|a| hyp(a.0 - p.0, a.1 - p.1) > 60.0) && list.iter().all(|o: &Raptor| hyp(o.cx - p.0, o.cy - p.1) > 50.0) {
                        break;
                    }
                }
                let r = 16.0 + 16.0 * rng.f();
                let ang = rng.f() * TAU;
                let dir = if rng.f() < 0.5 { 1.0 } else { -1.0 };
                list.push(Raptor {
                    x: c.0 + r * ang.cos(),
                    y: c.1 + r * ang.sin(),
                    h: ang + dir * TAU * 0.25,
                    bank: dir * BANK * 0.6,
                    cx: c.0,
                    cy: c.1,
                    r,
                    dir,
                    ang,
                    glide: None,
                    until: t0 + 20.0 + 40.0 * rng.f(),
                    alt: 0.7 + 0.3 * rng.f(),
                    flap: 0.0,
                    phase: rng.f() * TAU,
                    sweep: 0.0,
                    size: 0.85 + 0.3 * rng.f(),
                });
            }
        }
        Raptors { list, rng, wind, w: wf, h: hf }
    }

    /// Each to time `t`, `dt` on; `shots` where guns fired lately (animal
    /// cells, when).
    pub(super) fn step(&mut self, dt: f32, t: f32, shots: &[(f32, f32, f32)]) {
        let (w, h, wind) = (self.w, self.h, self.wind);
        for k in 0..self.list.len() {
            let shot = shots.iter().find(|s| s.2 > t - 1.0 && hyp(s.0 - self.list[k].x, s.1 - self.list[k].y) < SHY).map(|s| (s.0, s.1));
            let leave = {
                let b = &self.list[k];
                b.glide.is_none() && (t >= b.until || shot.is_some())
            };
            if leave {
                let (bx, by) = (self.list[k].x, self.list[k].y);
                let mut best = (bx, by);
                let mut score = f32::NEG_INFINITY;
                for _ in 0..12 {
                    let a = self.rng.f() * TAU;
                    let d = 70.0 + 110.0 * self.rng.f();
                    let p = ((bx + a.cos() * d).clamp(40.0, (w - 40.0).max(40.0)), (by + a.sin() * d).clamp(40.0, (h - 40.0).max(40.0)));
                    // away from the shot, and from the others' thermals
                    let mut s = shot.map_or(0.0, |q| hyp(p.0 - q.0, p.1 - q.1));
                    s += self.list.iter().enumerate().filter(|&(j, _)| j != k).map(|(_, o)| hyp(o.cx - p.0, o.cy - p.1).min(80.0)).sum::<f32>() * 0.2;
                    if s > score {
                        score = s;
                        best = p;
                    }
                }
                let (fl, rr, dr) = (self.rng.f(), self.rng.f(), self.rng.f());
                let b = &mut self.list[k];
                b.glide = Some(best);
                b.flap = BURST * (0.6 + 0.8 * fl);
                // the next thermal's size and way round, picked now: it
                // glides in along the circle's edge (`Some` below)
                b.r = 16.0 + 16.0 * rr;
                b.dir = if dr < 0.5 { 1.0 } else { -1.0 };
            }
            let r = self.rng.f();
            let b = &mut self.list[k];
            // the thermal drifts with the wind, kept on the map with the
            // whole circle
            let m = b.r + 6.0;
            b.cx = (b.cx + wind.0 * dt).clamp(m, (w - m).max(m));
            b.cy = (b.cy + wind.1 * dt).clamp(m, (h - m).max(m));
            match b.glide {
                None => {
                    b.ang = wrap(b.ang + b.dir * PACE / b.r * dt);
                    let (tx, ty) = (b.cx + b.r * b.ang.cos(), b.cy + b.r * b.ang.sin());
                    // ease onto the circle (it may arrive a little off it)
                    let k = 1.0 - (-dt * 4.0).exp();
                    b.x = lerp(b.x, tx, k);
                    b.y = lerp(b.y, ty, k);
                    // and its heading onto the circle's (set outright, it
                    // snapped a quarter turn on arriving; the 12-12 review)
                    let want = wrap(b.ang + b.dir * TAU * 0.25);
                    b.h = wrap(b.h + wrap(want - b.h) * (1.0 - (-dt * 3.0).exp()));
                    b.bank = lerp(b.bank, b.dir * BANK * (14.0 / b.r).min(1.0), 1.0 - (-dt * 2.0).exp());
                    b.alt = (b.alt + 0.01 * dt).min(1.0);
                    // now and then a few beats to hold the thermal
                    if b.flap <= 0.0 && r < dt / 25.0 {
                        b.flap = 0.8;
                    }
                }
                Some((gx, gy)) => {
                    // along the line that touches the new circle, so it
                    // comes in on the circle's own heading (straight at
                    // the middle it arrived a quarter turn off it)
                    let d = hyp(gx - b.x, gy - b.y);
                    let want = (gy - b.y).atan2(gx - b.x) - b.dir * (b.r / d.max(1e-3)).min(1.0).asin();
                    let dh = wrap(want - b.h).clamp(-TURN * dt, TURN * dt);
                    b.h = wrap(b.h + dh);
                    b.bank = lerp(b.bank, (dh / dt / TURN) * BANK, 1.0 - (-dt * 3.0).exp());
                    b.x += b.h.cos() * GLIDE * dt;
                    b.y += b.h.sin() * GLIDE * dt;
                    b.alt = (b.alt - 0.006 * dt).max(0.55);
                    if hyp(gx - b.x, gy - b.y) < b.r * 1.15 + 2.0 {
                        // onto the new thermal
                        b.glide = None;
                        b.cx = gx;
                        b.cy = gy;
                        b.ang = (b.y - gy).atan2(b.x - gx);
                        b.until = t + 20.0 + 40.0 * r;
                    }
                }
            }
            let flex = if b.glide.is_some() { 1.0 } else { 0.0 };
            b.sweep = lerp(b.sweep, flex, 1.0 - (-dt * 1.2).exp());
            if b.flap > 0.0 {
                b.flap -= dt;
                b.phase += TAU * BEAT * dt;
            } else {
                // wings settle level between bursts
                b.phase = lerp(b.phase, (b.phase / TAU).round() * TAU, 1.0 - (-dt * 4.0).exp());
            }
        }
    }

    /// Their marks: in the air, with the shadow far down the light.
    pub(super) fn drawn(&self, u: f32, kin: u8, air: &mut Vec<Drawn>) {
        for (k, b) in self.list.iter().enumerate() {
            // (the phase settles to a whole beat between bursts, so the
            // wings come level; cut to 0 at a burst's end they jumped)
            let beat = b.phase.sin();
            air.push(Drawn {
                kind: RAPTOR,
                at: (b.x * u, b.y * u),
                size: LENGTH * b.size * u,
                shadow: (8.0 + 10.0 * b.alt) * u,
                heading: b.h,
                // the beat (0.5 level), the bank (0.5 level), how high,
                // how swept
                p: [0.5 + 0.5 * beat, 0.5 + 0.5 * (b.bank / BANK).clamp(-1.0, 1.0), b.alt, b.sweep],
                fade: 1.0,
                wet: 0.0,
                damp: 0.0,
                kin,
                id: super::mark_id(k, 0x4a9f),
                tuck: 0.0,
                bend: 0.0,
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
    use super::*;

    fn run(r: &mut Raptors, from: f32, secs: f32, shots: &[(f32, f32, f32)]) -> f32 {
        let mut t = from;
        while t < from + secs {
            r.step(1.0 / 30.0, t, shots);
            t += 1.0 / 30.0;
        }
        t
    }

    #[test]
    fn raptors_circle_their_thermals_then_glide_to_others_and_stay_on_the_map() {
        let mut r = Raptors::new(400, 300, Some(0), 7, &[(200.0, 150.0)], 0.0);
        assert!((2..=6).contains(&r.list.len()), "{} raptors", r.list.len());
        assert!(r.list.iter().all(|b| hyp(b.cx - 200.0, b.cy - 150.0) > 60.0), "a thermal over the landing");
        let first: Vec<(f32, f32)> = r.list.iter().map(|b| (b.cx, b.cy)).collect();
        let mut t = 0.0;
        let mut glided = vec![false; r.list.len()];
        let mut most = 0.0f32;
        for _ in 0..150 {
            let was: Vec<(f32, f32)> = r.places().collect();
            t = run(&mut r, t, 1.0, &[]);
            for (k, b) in r.list.iter().enumerate() {
                glided[k] |= b.glide.is_some();
                assert!(b.x > -5.0 && b.x < 405.0 && b.y > -5.0 && b.y < 305.0, "raptor {k} off the map at {:.0},{:.0}", b.x, b.y);
                most = most.max(hyp(b.x - was[k].0, b.y - was[k].1));
            }
        }
        assert!(glided.iter().all(|&g| g), "one never left its thermal in 150 s: {glided:?}");
        // no snap in its heading or its wings, through more thermals
        let mut turn = 0.0f32;
        let mut flick = 0.0f32;
        for _ in 0..(150 * 30) {
            let was: Vec<(f32, f32)> = r.list.iter().map(|b| (b.h, b.phase.sin())).collect();
            r.step(1.0 / 30.0, t, &[]);
            t += 1.0 / 30.0;
            for (b, w) in r.list.iter().zip(&was) {
                turn = turn.max(wrap(b.h - w.0).abs());
                flick = flick.max((b.phase.sin() - w.1).abs());
            }
        }
        assert!(turn < 0.12, "a heading turned {turn:.2} rad in a 30th of a second");
        assert!(flick < 0.5, "a wing moved {flick:.2} of its beat in a 30th of a second");
        assert!(most < GLIDE * 1.2, "{most:.1} cells in a second");
        let moved = r.list.iter().zip(&first).filter(|(b, f)| hyp(b.cx - f.0, b.cy - f.1) > 40.0).count();
        assert!(moved * 2 >= r.list.len(), "only {moved} found new thermals");
    }

    #[test]
    fn a_shot_under_a_raptor_puts_it_off_away_from_the_gun() {
        let mut r = Raptors::new(400, 300, Some(1), 3, &[], 0.0);
        let t = run(&mut r, 0.0, 2.0, &[]);
        let (x, y) = (r.list[0].x, r.list[0].y);
        let shot = [(x + 5.0, y, t)];
        r.step(1.0 / 30.0, t, &shot);
        assert!(r.list[0].glide.is_some() && r.list[0].flap > 0.0, "it held its thermal over the shot");
        run(&mut r, t, 12.0, &[]);
        let b = &r.list[0];
        assert!(hyp(b.x - x, b.y - y) > 50.0, "still {:.0} cells from the shot", hyp(b.x - x, b.y - y));
    }

    #[test]
    fn none_in_the_caves_or_the_core() {
        for flora in [Some(6), Some(7)] {
            assert_eq!(Raptors::new(400, 300, flora, 1, &[], 0.0).list.len(), 0);
        }
        // the open, dry planets get one more
        let meadow = Raptors::new(400, 300, Some(0), 1, &[], 0.0).list.len();
        assert_eq!(Raptors::new(400, 300, Some(1), 1, &[], 0.0).list.len(), meadow + 1);
    }
}
