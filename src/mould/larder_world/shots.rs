//! Shots and bullets in flight. Moved out of `larder_world.rs` unchanged
//! (C9, 2026-11-14).

use super::*;

/// The world's cell under fine point `p`, if on it.
fn cell_under<W: World>(world: &W, p: (f32, f32)) -> Option<usize> {
    let (w, h) = world.size();
    (p.0 >= 0.0 && p.1 >= 0.0 && (p.0 as usize) < w && (p.1 as usize) < h).then(|| p.1 as usize * w + p.0 as usize)
}

/// A line of fire's height at `p` (the land's, `World::elev`), where it
/// starts; 0 on a level map.
pub(super) fn fire_top<W: World>(world: &W, p: (f32, f32)) -> u16 {
    cell_under(world, p).and_then(|i| world.elev().get(i).copied()).unwrap_or(0)
}

/// Whether a line of fire at height `top` goes on at `p`, and its height
/// after: over open ground and water (`World::clear`), and down a scarp's
/// face (`squad::falls`; the owner, 12-05 06:14Z: "Also you cannot shot
/// down a cliff that doesn't play right"). Not over rock, a wall or the
/// rim, nor up a face.
pub(super) fn fire_step<W: World>(world: &W, p: (f32, f32), top: u16) -> Option<u16> {
    if world.clear(p.0, p.1) {
        return Some(fire_top(world, p));
    }
    squad::falls(world.faces(), world.elev(), cell_under(world, p)?, top)
}

/// Whether `p` is on a scarp's face: a bullet there is over it mid-flight,
/// not against rock.
pub(super) fn on_face<W: World>(world: &W, p: (f32, f32)) -> bool {
    cell_under(world, p).is_some_and(|i| world.faces().get(i).copied().unwrap_or(false))
}

impl<W: World> Game<W> {
    /// Whether a step has begun and not finished.
    pub fn in_flight(&self) -> bool {
        self.flight.is_some()
    }

    /// The world's ticks as of the last finished step: while a step runs,
    /// the tick it began on. A reader keyed on game seconds (the
    /// campaign's tracker in the window) keys on this, so it reads whole
    /// steps, as the census does.
    pub fn settled_ticks(&self) -> u64 {
        self.flight.as_ref().map_or_else(|| self.world.ticks(), |f| f.t)
    }

    /// This frame's shots as the engines trace them. With
    /// `Rules::bullet_speed` 0 they are the fired rays as they were. Else
    /// the fired shots join `bullets` (past `squad::SHOTS_MAX` in flight the
    /// newest are dropped) and each bullet's leg is one frame's flight,
    /// ended early at the first wall or rock (`World::open`, checked a fine
    /// cell at a time, so a bullet never jumps a thin wall). Returns the
    /// legs and, for each, who fired it, whether it was fired now and the
    /// cast it carries (`by` gives who and the cast of each fired shot,
    /// `aims` how far each was aimed: `Bullet::aim`, infinite if missing).
    pub(super) fn fly(&mut self, fired: Vec<ShotIn>, by: &[Firer], aims: &[f32], dt: f32) -> (Vec<ShotIn>, Vec<LegBy>) {
        let r = self.rules;
        if r.bullet_speed <= 0.0 {
            return (fired, by.iter().map(|&(b, c, t)| (b, true, c, t)).collect());
        }
        for (q, (s, &(b, cast, turret))) in fired.iter().zip(by).enumerate() {
            if self.bullets.len() >= squad::SHOTS_MAX {
                self.bullets_dropped += 1;
                continue;
            }
            let (dx, dy) = (s.to.0 - s.from.0, s.to.1 - s.from.1);
            let d = dx.hypot(dy).max(1e-3);
            // A turret's (`by` None) carries the turrets' deck (`turret_mods`).
            let m = self.mods_by(b, turret);
            let ammo = if cast > 0 { m.ammo.get(cast as usize - 1).copied() } else { None };
            let speed = ammo.map_or(1.0, |a| a.speed());
            // A needle flies on through its set's hits on top of the
            // Pierce cards' (`bullets::Shape::pierce`).
            let pierce = m.pierce.saturating_add(ammo.map_or(0, |a| a.set.shape().pierce));
            // A hot volley bores on through more (`Game::focus_pierce`, 12-03).
            let pierce = pierce.saturating_add(b.map_or(0, |k| self.focus_pierce(self.soldiers[k].squad as usize)));
            // The cast it carries (`Card::Trigger`), if its cast is a carrier.
            let (carry, expire) = if cast > 0 { (m.child[cast as usize - 1], m.expire[cast as usize - 1]) } else { (0, false) };
            // A seeking round flies on past its aim (`Rules::seek_reach`).
            let left = d * (1.0 + r.seek_reach * m.seek as f32);
            self.bullets.push(Bullet { at: s.from, dir: (dx / d, dy / d), left, r: s.r, by: b, turret, fresh: true, pierce, split: m.split, cast, speed, carry, expire, seek: m.seek, flown: 0.0, aim: aims.get(q).copied().unwrap_or(f32::INFINITY), over: s.over });
        }
        let leg = r.bullet_speed * self.s() * dt;
        let mut legs = Vec::with_capacity(self.bullets.len());
        let mut who = Vec::with_capacity(self.bullets.len());
        for b in &mut self.bullets {
            let len = (leg * b.speed).min(b.left);
            let mut to = (b.at.0 + b.dir.0 * len, b.at.1 + b.dir.1 * len);
            let n = len.ceil() as u32;
            // Its height, for a scarp's face it goes down (`fire_step`):
            // where it is, which over a face mid-flight is the face's.
            let mut top = fire_top(&self.world, b.at);
            for j in 1..=n {
                let t = (j as f32).min(len);
                let p = (b.at.0 + b.dir.0 * t, b.at.1 + b.dir.1 * t);
                // A turret's bullet flies on over a wall (`Bullet::over`).
                let on = if b.over && !self.world.clear(p.0, p.1) && wall_at(&self.world, p) { Some(top) } else { fire_step(&self.world, p, top) };
                if let Some(e) = on {
                    top = e;
                } else {
                    to = p;
                    // Nothing left past the wall: the leg ends on it and
                    // the bullet with it (`landed`).
                    b.left = t;
                    break;
                }
            }
            legs.push(ShotIn { from: b.at, to, r: b.r, over: b.over });
            who.push((b.by, b.fresh, b.cast, b.turret));
        }
        (legs, who)
    }

    /// Each leg's seek (`squad::Frame::catch`): `squad::SEEKS` for a
    /// bullet with a seek card (`Bullet::seek`, or with `Rules::bullet_speed`
    /// 0 the shooter's squad's), so it stops at live walkers; and its catch,
    /// the cards times `Rules::seek_catch` dish cells, on the legs that pass
    /// within that of its aim point (`Bullet::aim`) and on its last (the one
    /// that ends its range or meets a wall; `fly` has cut `Bullet::left` at
    /// the wall). Empty with no seeker, so a frame without one packs as
    /// before.
    ///
    /// Every leg caught at first (2026-11-16): a bullet flies about 1.5
    /// dish cells a frame, so a leg short of the slime "missed" on every
    /// frame of its flight, and seekers struck the thin fringe beside
    /// their line on the way instead of the slime they were aimed at. On
    /// the Fork's thick front every shot hit either way and kills fell from
    /// 471 to 327 in 10 s (`Reports/gun-seek-2026-11-16`).
    pub(super) fn catches(&self, by: &[LegBy], dt: f32) -> Vec<u16> {
        let r = self.rules;
        let per = r.seek_catch * self.s();
        let n = |seek: u8, last: bool| match seek {
            0 => 0,
            _ if !last => squad::SEEKS,
            _ => squad::SEEKS | (seek as f32 * per).round().clamp(0.0, squad::CATCH as f32) as u16,
        };
        let catch: Vec<u16> = if r.bullet_speed > 0.0 {
            let leg = r.bullet_speed * self.s() * dt;
            self.bullets
                .iter()
                .map(|b| {
                    let (len, near) = ((leg * b.speed).min(b.left), b.seek as f32 * per);
                    let at_aim = b.flown + len >= b.aim - near && b.flown <= b.aim + near;
                    n(b.seek, at_aim || leg * b.speed >= b.left - 1e-3)
                })
                .collect()
        } else {
            by.iter().map(|&(k, _, _, t)| n(self.mods_by(k, t).seek, true)).collect()
        };
        if catch.iter().all(|&c| c == 0) {
            Vec::new()
        } else {
            catch
        }
    }

    /// After a frame with bullets: a bullet that hit is spent, and the rest
    /// fly on from the end of their leg until their range runs out. A
    /// piercing bullet flies on from `pierce_gap` strike radii past its
    /// hit; a splitting one, once spent on slime, leaves `split_n` pieces
    /// fanned round its heading. Pieces join the end of the list in the
    /// order their parents stood, and past `squad::SHOTS_MAX` the rest are
    /// dropped (counted), so the cap and the order are the same on every
    /// world and every run.
    ///
    /// A carrier (`Bullet::carry`) lets its cast out at its first slime hit,
    /// or with `expire` where it stops; the released bullets join after the
    /// pieces (`Game::release`).
    pub(super) fn landed(&mut self, legs: &[ShotIn], out: &[squad::ShotOut]) {
        let r = self.rules;
        if r.bullet_speed <= 0.0 {
            return;
        }
        let sc = self.s();
        let mut pieces = Vec::new();
        // Where, which way, by whom and what each carrier lets out, and
        // whether it stopped at a wall.
        let mut out_casts: Vec<Release> = Vec::new();
        // One burst per bullet (owner's card, 2026-11-20 01:23Z, "One burst
        // per bullet"): a needle carrying a payload (Blast, Gas, Germ, Bomb)
        // lets it out at its first slime hit and flies on as a plain
        // needle. It burst at each of its three hits until then, so one
        // common card got about three blasts a shot: the gun lab and the
        // strategy bots found Needle Blast the base of every top deck and
        // seek+wide+blast.needle won 9 of 9 planet 3 maps against 5 with no
        // cards (`Reports/gun-builds-2026-11-19/`,
        // `Reports/strategy-bots-2026-11-19/`). A payload that is not a
        // needle but pierces by Pierce cards still bursts at each hit: that
        // is two cards together, which the owner's Noita rule allows.
        let one_burst: Vec<bool> = self
            .bullets
            .iter()
            .enumerate()
            // Only a piercing hit asks, so the deck is read for few bullets.
            .map(|(q, b)| out.get(q).is_some_and(|o| o.hit.is_some()) && b.pierce > 0 && b.cast > 0 && self.mods_by(b.by, b.turret).ammo.get(b.cast as usize - 1).is_some_and(|a| a.set == crate::mould::bullets::Set::Needle && a.shell != crate::mould::bullets::Shell::Plain))
            .collect();
        let mut k = 0;
        self.bullets.retain_mut(|b| {
            let q = k;
            k += 1;
            let (Some(l), Some(o)) = (legs.get(q), out.get(q)) else { return false };
            b.fresh = false;
            if let Some(h) = o.hit {
                // A trigger lets its cast out at the first hit; the bullet
                // flies on empty if it pierces.
                if b.carry > 0 && (!b.expire || b.pierce == 0) {
                    out_casts.push(Release { at: h, dir: b.dir, by: b.by, turret: b.turret, cast: b.carry, wall: false });
                    b.carry = 0;
                }
                // On a wall a leg ends with no hit; only slime gets here.
                if b.pierce > 0 {
                    b.pierce -= 1;
                    if one_burst.get(q).copied().unwrap_or(false) {
                        b.cast = 0;
                    }
                    let gap = r.pierce_gap * b.r + 1.0;
                    let at = (h.0 + b.dir.0 * gap, h.1 + b.dir.1 * gap);
                    let went = (at.0 - l.from.0).hypot(at.1 - l.from.1);
                    b.left -= went;
                    b.flown += went;
                    b.at = at;
                    return b.left > 1e-3;
                }
                if b.split > 0 {
                    let n = r.split_n.max(1) as i32;
                    let a0 = b.dir.1.atan2(b.dir.0);
                    let rr = b.r * r.split_r;
                    for j in 0..n {
                        let a = a0 + if n > 1 { (j as f32 / (n - 1) as f32 * 2.0 - 1.0) * r.split_fan } else { 0.0 };
                        let dir = (a.cos(), a.sin());
                        let at = (h.0 + dir.0 * (rr + 1.0), h.1 + dir.1 * (rr + 1.0));
                        pieces.push(Bullet { at, dir, left: r.split_range * sc, r: rr, by: b.by, turret: b.turret, fresh: false, pierce: 0, split: b.split - 1, cast: if b.cast > 0 { b.cast | crate::mould::rounds::PIECE } else { 0 }, speed: b.speed, carry: 0, expire: false, seek: b.seek, flown: 0.0, aim: f32::INFINITY, over: b.over });
                    }
                }
                return false;
            }
            let len = (l.to.0 - l.from.0).hypot(l.to.1 - l.from.1);
            b.at = l.to;
            b.left -= len;
            b.flown += len;
            let on = b.left > 1e-3;
            if !on && b.by.is_some() {
                if self.world.clear(l.to.0, l.to.1) || on_face(&self.world, l.to) {
                    self.missed_range += 1;
                } else {
                    self.missed_wall += 1;
                }
            }
            if !on && b.carry > 0 && b.expire {
                out_casts.push(Release { at: l.to, dir: b.dir, by: b.by, turret: b.turret, cast: b.carry, wall: !self.world.clear(l.to.0, l.to.1) && !on_face(&self.world, l.to) });
            }
            on
        });
        for p in pieces {
            if self.bullets.len() >= squad::SHOTS_MAX {
                self.bullets_dropped += 1;
            } else {
                self.bullets.push(p);
            }
        }
        for o in out_casts {
            self.release(o);
        }
    }

    /// Lets a carried cast out (`Bullet::carry`) as its own bullets: as its
    /// soldier's gun would fire that cast (its set's pellets and fan, its
    /// strike, range and speed, the squad's flight cards), from `at` along
    /// the carrier's heading, with no aim spread. Off a wall it heads back
    /// out, turned as a ball off the wall's face (the side its last step
    /// back is open on). Past `squad::SHOTS_MAX` the rest are dropped.
    ///
    /// A carried cast with casts beside it (`Card::Multicast`) lets them
    /// all out, fanned as the gun fires them.
    pub(super) fn release(&mut self, o: Release) {
        // A turret's cast lets out as a turret fires it: the turrets'
        // deck, a turret's strike and reach, and over walls as its shells
        // fly (`BuildRules::turret_over`).
        let q = o.by.map(|k| self.soldiers[k].squad as usize);
        let m = self.mods_by(o.by, o.turret);
        let b = self.rules.build;
        let (strike, range, over) = match q {
            Some(q) => (self.strike_of(q), o.by.map_or(self.gun_range(q), |k| self.soldier_reach(k)), false),
            None => ((self.rules.strike * self.s()).min(squad::R_MAX), self.turret_reach(o.turret), b.turret_over),
        };
        let (mut dir, mut at) = (o.dir, o.at);
        if o.wall {
            // One cell back is where it flew from, open; which of the two
            // steps back into the wall is shut says which face it hit.
            let back = (at.0 - dir.0, at.1 - dir.1);
            let x = !self.world.clear(back.0 + dir.0, back.1);
            let y = !self.world.clear(back.0, back.1 + dir.1);
            dir = match (x, y) {
                (true, false) => (-dir.0, dir.1),
                (false, true) => (dir.0, -dir.1),
                _ => (-dir.0, -dir.1),
            };
            at = back;
        }
        self.releases += 1;
        let mut volley = vec![o.cast];
        while let Some(&w) = volley.last().map(|&c| &m.with[c as usize - 1]).filter(|&&w| w > 0 && !volley.contains(&w)) {
            volley.push(w);
        }
        self.multicast += volley.len() as u32 - 1;
        let nv = volley.len();
        for (v, &cast) in volley.iter().enumerate() {
            let i = cast as usize - 1;
            let ammo = m.ammo[i];
            let shape = ammo.set.shape();
            let r = (strike * ammo.reach()).min(squad::R_MAX) * shape.r;
            let reach = range * self.s() * ammo.range();
            let side = if nv > 1 { (v as f32 / (nv - 1) as f32 * 2.0 - 1.0) * crate::mould::rounds::VOLLEY_FAN } else { 0.0 };
            let pellets = shape.pellets.max(1);
            for p in 0..pellets {
                if self.bullets.len() >= squad::SHOTS_MAX {
                    self.bullets_dropped += 1;
                    continue;
                }
                let a = side + if pellets > 1 { (p as f32 / (pellets - 1) as f32 * 2.0 - 1.0) * shape.fan } else { 0.0 };
                let (sn, cs) = a.sin_cos();
                let d = (dir.0 * cs - dir.1 * sn, dir.0 * sn + dir.1 * cs);
                let pierce = m.pierce.saturating_add(shape.pierce);
                self.bullets.push(Bullet { at, dir: d, left: reach, r, by: o.by, turret: o.turret, fresh: false, pierce, split: m.split, cast, speed: ammo.speed(), carry: m.child[i], expire: m.expire[i], seek: m.seek, flown: 0.0, aim: f32::INFINITY, over });
            }
        }
    }
}

/// A carried cast to let out (`Game::release`).
pub(super) struct Release {
    at: (f32, f32),
    dir: (f32, f32),
    by: Option<usize>,
    turret: Option<usize>,
    cast: u8,
    /// It stopped at a wall, not at the end of its range.
    wall: bool,
}
