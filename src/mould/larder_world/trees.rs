//! **Trees and the squad** (the trees thread, 2026-12-04). The owner asked
//! "How do trees and soldiers interact. That is going to be crucial"
//! (08:01Z) and picked solid trunks with a canopy that hides the squad's
//! scent (his card, 08:09Z): "I will give you a shot with A but I am
//! concerned how soldiers will walk through a grove with solid trucks. If
//! you can implement it and make it look natural, go for it".
//!
//! So a trunk is small and round, and soldiers flow round it rather than
//! stopping at it:
//! - One walking at a trunk a few cells ahead turns aside before it
//!   (`dodge_trunks`), to the side the trunk is not on, more the nearer
//!   and straighter ahead it is, so a squad weaves through a grove as
//!   people do.
//! - A step that would still end inside a trunk ends on its rim instead
//!   (`trunk_step`), keeping the step's speed along the rim, as a soldier
//!   slides round a crystal. If the rim there is rock, or another trunk,
//!   the step goes ahead: a soldier is never held by a trunk.
//! - Trunks stand `levelgen::TRUNK_GAP` apart or more, past a soldier's
//!   width and both trunks' room, so one fits between any two.
//!
//! The walking map knows nothing of trunks: a path runs through a grove
//! and the soldiers find their way between the trees on it (a trunk as a
//! wall cell of the map would make a grove a maze of corners).
//!
//! A soldier under a leafy crown smells `Rules::canopy` of its own and lays
//! no prey trail (`under_canopy`, read by the turn); a burning or burnt
//! tree hides nothing (`World::trees_bare`).

use super::{Game, World};

/// The trees by block of the map, for the squad's look-ups: built from
/// `World::trees` the first step that asks (the trees never move; a
/// charred snag's trunk still stands).
#[derive(Clone, Debug, Default)]
pub(crate) struct Trunks {
    built: bool,
    /// Each tree's trunk and crown radius, fine cells (`World::trees`).
    pub(super) at: Vec<((f32, f32), f32)>,
    bw: usize,
    bh: usize,
    /// Each block's first index into `list`, and one past its last: the
    /// trees whose reach (crown, or trunk room and the look ahead) touches
    /// the block.
    start: Vec<u32>,
    list: Vec<u32>,
}

/// Fine cells a block of `Trunks` each way.
const BLOCK: f32 = 16.0;
/// How far ahead a soldier sees a trunk to turn aside from, in trunk
/// rooms (`Rules::trunk`).
const LOOK: f32 = 3.5;
/// How far to the side of its way a trunk makes a soldier turn, in trunk
/// rooms: past its room, so it passes with a little air.
const CLEAR: f32 = 1.75;
/// How hard it turns aside, as a share of its wish to walk: at 1 a trunk
/// dead ahead at the edge of the room turns it a quarter turn.
const DODGE: f32 = 1.4;
/// A soldier is under a crown within this share of its radius (the
/// crown's edge is thin, and dappled).
const UNDER: f32 = 0.8;

impl Trunks {
    fn build(trees: Vec<((f32, f32), f32)>, w: usize, h: usize, reach: f32) -> Trunks {
        let bw = ((w as f32 / BLOCK).ceil() as usize).max(1);
        let bh = ((h as f32 / BLOCK).ceil() as usize).max(1);
        let mut per: Vec<Vec<u32>> = vec![Vec::new(); bw * bh];
        let span = |lo: f32, hi: f32, n: usize| ((lo / BLOCK).floor().max(0.0) as usize, ((hi / BLOCK).floor().max(0.0) as usize).min(n - 1));
        for (i, &(c, r)) in trees.iter().enumerate() {
            if !(c.0.is_finite() && c.1.is_finite() && r.is_finite()) {
                continue;
            }
            let e = r.max(reach);
            let ((x0, x1), (y0, y1)) = (span(c.0 - e, c.0 + e, bw), span(c.1 - e, c.1 + e, bh));
            for by in y0..=y1 {
                for bx in x0..=x1 {
                    per[by * bw + bx].push(i as u32);
                }
            }
        }
        let mut start = Vec::with_capacity(per.len() + 1);
        let mut list = Vec::new();
        for b in &per {
            start.push(list.len() as u32);
            list.extend_from_slice(b);
        }
        start.push(list.len() as u32);
        Trunks { built: true, at: trees, bw, bh, start, list }
    }

    /// The trees whose reach touches `p`'s block (none off the map).
    fn near(&self, p: (f32, f32)) -> &[u32] {
        if self.at.is_empty() || !(p.0 >= 0.0 && p.1 >= 0.0) {
            return &[];
        }
        let (bx, by) = ((p.0 / BLOCK) as usize, (p.1 / BLOCK) as usize);
        if bx >= self.bw || by >= self.bh {
            return &[];
        }
        let b = by * self.bw + bx;
        &self.list[self.start[b] as usize..self.start[b + 1] as usize]
    }
}

impl<W: World> Game<W> {
    /// `trunks` built, once a game (`Trunks`).
    pub(super) fn trunks_ready(&mut self) {
        if self.trunks.built {
            return;
        }
        let (w, h) = self.world.size();
        let room = self.rules.trunk * self.s();
        self.trunks = Trunks::build(self.world.trees(), w, h, (LOOK + 1.0) * room);
    }

    /// Clear the trees under a building of `kind` at `at` (game units): a
    /// wall's band of its width, any other its footprint
    /// (`BuildRules::touch`), fine cells. The trunks are looked up again after.
    pub(super) fn clear_trees_under(&mut self, kind: super::buildings::Kind, at: (f32, f32)) {
        // Trees are in fine cells, the game's own units; a wall's width
        // and a footprint in dish cells (`s` fine cells each).
        let s = self.s();
        let (to, reach) = match kind {
            super::buildings::Kind::Wall { to } => (to, 0.5 * self.rules.wall_width * s),
            _ => (at, self.rules.build.touch * s),
        };
        if self.world.clear_trees(at, to, reach) > 0 {
            self.trunks = Trunks::default();
        }
    }

    /// Whether soldiers walk round trunks here: trunks on and a tree.
    pub(super) fn trunks_on(&self) -> bool {
        self.rules.trunk > 0.0 && !self.trunks_empty()
    }

    /// Whether the world has no trees.
    pub(super) fn trunks_empty(&self) -> bool {
        self.trunks.at.is_empty()
    }

    /// The turn aside from the trunks ahead of a soldier at `p` that wants
    /// to walk `wv` (fine cells a second), added to its wish
    /// (`steer_all`): for each trunk within `LOOK` rooms ahead and
    /// `CLEAR` rooms of its way, a push square to its way, away from the
    /// trunk, growing as the trunk is nearer and nearer its way. Dead
    /// ahead it turns to its right, or left for an odd-numbered soldier,
    /// so a file splits round a trunk rather than all one way.
    pub(super) fn dodge_trunks(&self, k: usize, p: (f32, f32), wv: (f32, f32)) -> (f32, f32) {
        let w = wv.0.hypot(wv.1);
        let room = self.rules.trunk * self.s();
        if w < 1e-3 || room <= 0.0 {
            return (0.0, 0.0);
        }
        let u = (wv.0 / w, wv.1 / w);
        // Its left, on the screen (y down): the way turned a quarter.
        let n = (u.1, -u.0);
        let (look, clear) = (LOOK * room, CLEAR * room);
        let mut d = (0.0, 0.0);
        for &i in self.trunks.near(p) {
            let (c, _) = self.trunks.at[i as usize];
            let rel = (c.0 - p.0, c.1 - p.1);
            let along = rel.0 * u.0 + rel.1 * u.1;
            if along <= 0.0 || along > look {
                continue;
            }
            let lat = rel.0 * n.0 + rel.1 * n.1;
            if lat.abs() >= clear {
                continue;
            }
            let side = if lat.abs() > 1e-3 * room {
                -lat.signum()
            } else if k.is_multiple_of(2) {
                -1.0
            } else {
                1.0
            };
            let f = DODGE * w * (1.0 - lat.abs() / clear) * (1.0 - along / look).sqrt();
            d.0 += side * n.0 * f;
            d.1 += side * n.1 * f;
        }
        d
    }

    /// Where a step from `from` to `to` ends among the trunks: `to`, or if
    /// that is within a trunk's room, the room's rim nearest it, with the
    /// velocity `v`'s part into the trunk taken off. If the rim there is
    /// not standable or is in another trunk's room, `to`: a trunk never
    /// holds a soldier (two trunks closer than two rooms, rock beside one).
    pub(super) fn trunk_step(&self, from: (f32, f32), to: (f32, f32), v: &mut (f32, f32)) -> (f32, f32) {
        let room = self.rules.trunk * self.s();
        let inside = |p: (f32, f32)| {
            self.trunks.near(p).iter().map(|&i| self.trunks.at[i as usize].0).find(|c| (p.0 - c.0).hypot(p.1 - c.1) < room)
        };
        let Some(c) = inside(to) else {
            return to;
        };
        let (dx, dy) = (to.0 - c.0, to.1 - c.1);
        let d = dx.hypot(dy);
        // Dead on the trunk's middle: out the way it came.
        let out = if d > 1e-4 {
            (dx / d, dy / d)
        } else {
            let (bx, by) = (from.0 - c.0, from.1 - c.1);
            let b = bx.hypot(by).max(1e-4);
            (bx / b, by / b)
        };
        let rim = (c.0 + out.0 * room * 1.001, c.1 + out.1 * room * 1.001);
        if !self.standable(rim.0, rim.1) || inside(rim).is_some() {
            return to;
        }
        let into = v.0 * out.0 + v.1 * out.1;
        if into < 0.0 {
            v.0 -= into * out.0;
            v.1 -= into * out.1;
        }
        rim
    }

    /// Whether a soldier at `p` stands under a leafy crown (`bare`:
    /// `World::trees_bare`, read once a turn).
    pub(super) fn under_canopy(&self, p: (f32, f32), bare: &[bool]) -> bool {
        self.trunks.near(p).iter().any(|&i| {
            let (c, r) = self.trunks.at[i as usize];
            !bare.get(i as usize).copied().unwrap_or(false) && (p.0 - c.0).hypot(p.1 - c.1) < UNDER * r
        })
    }
}
