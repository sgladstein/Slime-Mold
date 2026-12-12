//! **Waders** (2026-12-12; Scott 04:01Z, "improve wildlife visuals,
//! animation, and variety"): long-legged birds of the shallows. Each
//! stands in the water a cell or two out from the bank, its neck up,
//! watching; now and then it stalks a few slow steps along the shallows,
//! or jabs its bill down, or hunches with its neck folded to rest. Its
//! legs press the water's own ripple field (`Fauna::waders`), so a
//! stalking bird leaves rings, and its shadow falls long down the light
//! with the legs' thin lines in it. Soldiers near, a shot or the slime's
//! edge put it up: it flaps off with its neck drawn in and its legs
//! trailing, and comes down in other shallows away from them.
//!
//! None where there is no shallow water (the barrens, the highlands), and
//! none in the caves or the core. Their own random numbers, so nothing
//! else changes.

use super::{hyp, lerp, wrap, Drawn, Land, Pts, Rng, Slime, TAU, WADER};

/// Stalking pace and flying speed, cells a second.
const STALK: f32 = 0.8;
const FLY: f32 = 8.0;
/// How near soldiers, a shot or the slime put one up, cells.
const SHY: f32 = 30.0;
const SHOT_SHY: f32 = 60.0;
const SLIME_SHY: f32 = 8.0;
/// Its body and tail, animal cells (neck and bill reach out beyond).
const LENGTH: f32 = 2.4;
/// Wingbeats a second in flight (a heron's slow ones).
const BEAT: f32 = 1.8;
/// The water it stands in: this far out from the bank, cells, and no
/// faster than this, cells a second.
const SHALLOW: (f32, f32) = (0.5, 2.0);
const SLOW: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Still,
    Stalk,
    Strike,
    Rest,
    Fly,
}

struct Wader {
    x: f32,
    y: f32,
    h: f32,
    act: Act,
    until: f32,
    to: (f32, f32),
    /// Its neck, 0 folded to 1 stretched up and out; its bill's jab, 0-1.
    neck: f32,
    jab: f32,
    /// Where it is in its stride, and in its wingbeat (radians).
    gait: f32,
    beat: f32,
    /// Its wings open, 0-1, and how high, 0-1.
    flight: f32,
    alt: f32,
    /// Coming down, it may pick other shallows again after this (a
    /// threat met at each landing turned it every step: it circled).
    repick: f32,
    size: f32,
    /// The heading it steps round to, standing; how fast it turns
    /// (radians a second, eased; drawn as its neck and body leading into
    /// the turn).
    aim: Option<f32>,
    turn: f32,
}

pub(super) struct Waders {
    list: Vec<Wader>,
    rng: Rng,
    /// Shallow water to stand in (animal cells), every other cell.
    spots: Vec<(f32, f32)>,
}

fn shallow(land: &Land, x: f32, y: f32) -> bool {
    if !land.wet(x, y) || land.rock(x, y) {
        return false;
    }
    let d = land.at(&land.d_in, x, y);
    let c = land.cur(x, y);
    d >= SHALLOW.0 && d <= SHALLOW.1 && hyp(c.0, c.1) < SLOW
}

impl Waders {
    pub(super) fn empty() -> Self {
        Waders { list: Vec::new(), rng: Rng::new(0), spots: Vec::new() }
    }

    /// The planet's waders: one per 300 shallow spots, two to eight, a
    /// bird or two a stretch of shore, away from where the squad lands.
    pub(super) fn new(land: &Land, flora: Option<u8>, seed: u64, away: &[(f32, f32)], t0: f32) -> Self {
        let mut rng = Rng::new(seed ^ 0x3AD3_5EED_0000_0002);
        let mut spots = Vec::new();
        if !matches!(flora, Some(6) | Some(7)) {
            for y in (1..land.h).step_by(2) {
                for x in (1..land.w).step_by(2) {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    if shallow(land, fx, fy) {
                        spots.push((fx, fy));
                    }
                }
            }
        }
        let n = if spots.len() < 40 { 0 } else { (spots.len() / 300).clamp(2, 8) };
        let mut list: Vec<Wader> = Vec::new();
        for _ in 0..n {
            for _ in 0..200 {
                let p = spots[rng.int(0, spots.len())];
                if away.iter().any(|a| hyp(a.0 - p.0, a.1 - p.1) < 50.0) || list.iter().any(|o| hyp(o.x - p.0, o.y - p.1) < 30.0) {
                    continue;
                }
                list.push(Wader {
                    x: p.0,
                    y: p.1,
                    h: rng.f() * TAU,
                    act: Act::Still,
                    until: t0 + 1.0 + 4.0 * rng.f(),
                    to: p,
                    neck: 1.0,
                    jab: 0.0,
                    gait: 0.0,
                    beat: 0.0,
                    flight: 0.0,
                    alt: 0.0,
                    repick: 0.0,
                    size: 0.85 + 0.3 * rng.f(),
                    aim: None,
                    turn: 0.0,
                });
                break;
            }
        }
        Waders { list, rng, spots }
    }

    /// Shallows 50 to 220 cells off, as far as can be from `from` and
    /// clear of the soldiers and the slime; on water with none that far
    /// (a small lake), the best of the rest at least 12 off, or, with
    /// none of those either, the bank 40 cells straight away from it.
    /// (It returned its own spot: landing at once, it was put up again
    /// the next step and fluttered in place; the 12-12 review.)
    fn refuge(&mut self, at: (f32, f32), from: (f32, f32), land: &Land, soldiers: &Pts, slime: &Slime) -> (f32, f32) {
        let a = (at.1 - from.1).atan2(at.0 - from.0);
        let (w, h) = (land.w as f32 - 2.0, land.h as f32 - 2.0);
        let mut best = ((at.0 + a.cos() * 40.0).clamp(2.0, w.max(2.0)), (at.1 + a.sin() * 40.0).clamp(2.0, h.max(2.0)));
        let mut score = f32::NEG_INFINITY;
        for _ in 0..24 {
            let p = self.spots[self.rng.int(0, self.spots.len())];
            let d = hyp(p.0 - at.0, p.1 - at.1);
            if d < 12.0 {
                continue;
            }
            let mut s = hyp(p.0 - from.0, p.1 - from.1);
            if !(50.0..=220.0).contains(&d) {
                s -= 1000.0;
            }
            if soldiers.any_within(p.0, p.1, 45.0) {
                s -= 200.0;
            }
            if slime.raw_d(p.0, p.1, 15.0) <= 15.0 {
                s -= 150.0;
            }
            if s > score {
                score = s;
                best = p;
            }
        }
        best
    }

    /// Each to time `t`, `dt` on: `soldiers` and `shots` (fired or landed
    /// lately: animal cells, when) to fear, and the slime.
    pub(super) fn step(&mut self, dt: f32, t: f32, land: &Land, soldiers: &Pts, slime: &Slime, shots: &[(f32, f32, f32)]) {
        for k in 0..self.list.len() {
            let (x, y, act, alt, repick) = {
                let b = &self.list[k];
                (b.x, b.y, b.act, b.alt, b.repick)
            };
            // what puts it up (or, coming down, off to other shallows)
            let mut threat = None;
            if act != Act::Fly || (alt < 0.3 && t >= repick) {
                if let Some((p, _)) = soldiers.nearest(x, y, SHY) {
                    threat = Some(p);
                } else if let Some(s) = shots.iter().find(|s| s.2 > t - 1.0 && hyp(s.0 - x, s.1 - y) < SHOT_SHY) {
                    threat = Some((s.0, s.1));
                } else if slime.raw_d(x, y, SLIME_SHY) <= SLIME_SHY {
                    let c = slime.near(x, y, SLIME_SHY + 2.0).1;
                    threat = Some(if hyp(c.0 - x, c.1 - y) > 0.1 { c } else { (x + 1.0, y) });
                }
            }
            if let Some(q) = threat {
                let to = self.refuge((x, y), q, land, soldiers, slime);
                let b = &mut self.list[k];
                b.repick = t + 2.0;
                // (it was set facing away in one frame; now it wheels
                // round as it lifts, below)
                b.aim = None;
                b.act = Act::Fly;
                b.to = to;
            }
            let r = self.rng.f();
            let r2 = self.rng.f();
            let b = &mut self.list[k];
            let ease = |v: f32, to: f32, rate: f32| lerp(v, to, 1.0 - (-dt * rate).exp());
            let h0 = b.h;
            match b.act {
                Act::Fly => {
                    b.flight = (b.flight + dt / 0.5).min(1.0);
                    let d = hyp(b.to.0 - b.x, b.to.1 - b.y);
                    // up quickly, down as it comes in
                    let want = (d / 25.0).min(1.0);
                    b.alt = (b.alt + (want - b.alt).clamp(-0.6 * dt, 0.9 * dt)).clamp(0.0, 1.0);
                    let speed = FLY * (0.35 + 0.65 * b.alt.min(1.0)).min((d / 3.0).max(0.25));
                    // wheeling round quickly as it lifts, then broad turns
                    let most = 1.6 + 4.0 * (1.0 - b.flight);
                    let dh = wrap((b.to.1 - b.y).atan2(b.to.0 - b.x) - b.h).clamp(-most * dt, most * dt);
                    b.h = wrap(b.h + dh);
                    b.x += b.h.cos() * speed * dt;
                    b.y += b.h.sin() * speed * dt;
                    b.beat += TAU * BEAT * dt;
                    b.neck = ease(b.neck, 0.0, 4.0);
                    if d < 1.0 && b.alt < 0.06 {
                        b.act = Act::Still;
                        b.until = t + 3.0 + 5.0 * r;
                        b.alt = 0.0;
                    }
                }
                _ => {
                    b.flight = (b.flight - dt / 0.6).max(0.0);
                    if t >= b.until {
                        match b.act {
                            Act::Still => {
                                if r < 0.3 {
                                    b.act = Act::Strike;
                                    b.until = t + 0.5;
                                } else if r < 0.75 {
                                    // a few slow steps along the shallows:
                                    // ahead if it can, else any way (a
                                    // band of shallows is a cell or two
                                    // wide: ahead alone, most turned away)
                                    let s = 3.0 + 6.0 * r2;
                                    let mut p = (b.x, b.y);
                                    for j in 0..8 {
                                        let a = b.h + if j == 0 { (r2 - 0.5) * 2.4 } else { (self.rng.f() - 0.5) * TAU };
                                        let q = (b.x + a.cos() * s, b.y + a.sin() * s);
                                        if land.inside(q.0, q.1, 1.0) && shallow(land, q.0, q.1) {
                                            p = q;
                                            break;
                                        }
                                    }
                                    if p != (b.x, b.y) {
                                        b.act = Act::Stalk;
                                        b.to = p;
                                        // time for the steps and a
                                        // little over (without it the
                                        // old `until` ended the stalk
                                        // the next step: it never
                                        // walked; the 12-12 review)
                                        b.until = t + s / STALK * 1.5 + 1.0;
                                    } else {
                                        // stepping round to look another
                                        // way (it was turned in a frame)
                                        b.aim = Some(wrap(b.h + (r2 - 0.5) * 2.0));
                                        b.until = t + 2.0;
                                    }
                                } else if r < 0.88 {
                                    b.act = Act::Rest;
                                    b.until = t + 6.0 + 8.0 * r2;
                                } else {
                                    b.until = t + 2.0 + 3.0 * r2;
                                }
                            }
                            _ => {
                                b.act = Act::Still;
                                b.until = t + 2.0 + 4.0 * r2;
                            }
                        }
                    }
                    match b.act {
                        Act::Stalk => {
                            let d = hyp(b.to.0 - b.x, b.to.1 - b.y);
                            let dh = wrap((b.to.1 - b.y).atan2(b.to.0 - b.x) - b.h).clamp(-2.0 * dt, 2.0 * dt);
                            b.h = wrap(b.h + dh);
                            // slow steps: it moves in pulses, a step a
                            // half cell
                            b.gait += TAU * STALK / 0.5 * dt * 0.5;
                            let pulse = 0.5 - 0.5 * (2.0 * b.gait).cos();
                            let v = STALK * 2.0 * pulse * (d / 0.5).min(1.0);
                            b.x += b.h.cos() * v * dt;
                            b.y += b.h.sin() * v * dt;
                            b.neck = ease(b.neck, 0.8, 3.0);
                            if d < 0.3 {
                                b.act = Act::Still;
                                b.until = t + 2.0 + 4.0 * r2;
                            }
                        }
                        Act::Strike => {
                            let s = (1.0 - (b.until - t) / 0.5).clamp(0.0, 1.0);
                            b.jab = (s * std::f32::consts::PI).sin();
                            b.neck = ease(b.neck, 1.0, 8.0);
                        }
                        Act::Rest => b.neck = ease(b.neck, 0.0, 2.0),
                        _ => b.neck = ease(b.neck, 1.0, 3.0),
                    }
                    if b.act != Act::Strike {
                        b.jab = ease(b.jab, 0.0, 10.0);
                    }
                    // Turning round where it stands (Scott 12-12 22:02Z:
                    // animals spun on their middles): slowly, its feet
                    // stepping round under it, its neck leading.
                    if let Some(a) = b.aim {
                        let dh = wrap(a - b.h);
                        if b.act == Act::Stalk || dh.abs() < 0.02 {
                            b.aim = None;
                        } else {
                            b.h = wrap(b.h + dh.clamp(-1.4 * dt, 1.4 * dt));
                            b.gait += TAU * 1.2 * dt;
                        }
                    }
                }
            }
            b.turn = ease(b.turn, wrap(b.h - h0) / dt.max(1e-4), 8.0);
        }
    }

    /// How far down in the water each stands (0 flying or on dry ground).
    fn depth(land: &Land, b: &Wader) -> f32 {
        if b.alt > 0.02 || !land.wet(b.x, b.y) {
            return 0.0;
        }
        ((land.at(&land.d_in, b.x, b.y) - 0.2) / 2.0).clamp(0.15, 1.0) * (1.0 - b.flight)
    }

    /// Their marks: standing ones on the ground, flying ones in the air.
    pub(super) fn drawn(&self, u: f32, kin: u8, land: &Land, ground: &mut Vec<Drawn>, air: &mut Vec<Drawn>) {
        for (k, b) in self.list.iter().enumerate() {
            let flying = b.flight > 0.5 || b.alt > 0.02;
            let phase = if flying { b.beat } else { b.gait };
            let d = Drawn {
                kind: WADER,
                at: (b.x * u, b.y * u),
                size: LENGTH * b.size * u,
                // standing, it is tall: its shadow falls a body length
                // off, the legs' lines in it
                shadow: if flying { (1.5 + 8.0 * b.alt) * u } else { 3.0 * b.size * u },
                heading: b.h,
                // neck, jab, the stride or wingbeat, wings open
                p: [b.neck, b.jab, phase.rem_euclid(TAU) / TAU, b.flight],
                fade: 1.0,
                wet: Self::depth(land, b),
                damp: 0.0,
                kin,
                id: super::mark_id(k, 0x7e2d),
                tuck: 0.0,
                bend: if flying { 0.0 } else { (b.turn / 2.0).clamp(-1.0, 1.0) },
            };
            if flying {
                air.push(d);
            } else {
                ground.push(d);
            }
        }
    }

    /// Those standing in water, world cells, and their reach in the
    /// ripples (`View::set_waders`).
    pub(super) fn in_water(&self, u: f32, land: &Land, out: &mut Vec<(f32, f32, f32)>) {
        out.extend(self.list.iter().filter(|b| Self::depth(land, b) > 0.0).map(|b| (b.x * u, b.y * u, 0.35 * b.size * u)));
    }

    /// Where each is (animal cells), for the log.
    pub(super) fn places(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.list.iter().map(|b| (b.x, b.y))
    }

    /// The shallow spots found, for the log.
    pub(super) fn spots(&self) -> usize {
        self.spots.len()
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
    fn waders_stand_in_the_shallows_and_fly_off_from_soldiers_to_other_shallows() {
        // a slow river a cell or two deep along its banks
        let m = map(400, 300, Some((140, 156)));
        let g = ground(&m);
        let mut f = Fauna::new(&g, &now(0.0, &[]));
        let n = f.wading_birds.list.len();
        assert!(n >= 2, "{n} waders on {} spots", f.wading_birds.spots());
        for b in &f.wading_birds.list {
            assert!(shallow(&f.land, b.x, b.y), "a wader placed out of the shallows at {:.0},{:.0}", b.x, b.y);
        }
        // quiet for 30 s: they stay in the shallows, and stalk along them
        // (each stalk ended the step after it began until the 12-12
        // review: none walked)
        let mut t = 0.0;
        let mut walked = 0.0;
        while t < 30.0 {
            let was: Vec<(f32, f32)> = f.wading_birds.places().collect();
            t += 1.0 / 30.0;
            f.step(&now(t, &[]));
            for (b, p) in f.wading_birds.list.iter().zip(&was) {
                assert!(b.act == Act::Fly || f.land.wet(b.x, b.y), "a wader walked out of the water at {:.0},{:.0}", b.x, b.y);
                if b.act == Act::Stalk {
                    walked += hyp(b.x - p.0, b.y - p.1);
                }
            }
        }
        assert!(walked > 2.0 * n as f32, "{n} waders stalked {walked:.1} cells in 30 s");
        // a soldier walks up to the first: it flies, and lands in other
        // shallows well away
        let (x0, y0) = (f.wading_birds.list[0].x, f.wading_birds.list[0].y);
        let soldiers = [(x0 + 20.0, y0, true)];
        let mut flew = false;
        let mut path = Vec::new();
        for _ in 0..(40 * 30) {
            t += 1.0 / 30.0;
            f.step(&now(t, &soldiers));
            let b = &f.wading_birds.list[0];
            flew |= b.act == Act::Fly;
            path.push((b.x as i32, b.y as i32, b.act));
        }
        let b = &f.wading_birds.list[0];
        assert!(flew, "it never flew");
        assert!(b.act != Act::Fly, "still flying after 40 s: {:?}", &path[path.len() - 10..]);
        assert!(hyp(b.x - x0, b.y - y0) > 40.0 && shallow(&f.land, b.x, b.y), "came down at {:.0},{:.0} ({:.0} off)", b.x, b.y, hyp(b.x - x0, b.y - y0));
    }
}
