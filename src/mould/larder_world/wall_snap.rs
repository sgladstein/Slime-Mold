//! **A wall drag stops at ground the slime can't cross** (owner,
//! 2026-11-30 17:59Z: "They should only be buildable up to
//! non-traversable ground, like rock or deep water, but you should be
//! able to build it close enough or with a tiny overlap, so slime cannot
//! squeeze through at the end ... Instead of becoming unbuildable if your
//! mouse goes over water, it should just stop extending").
//!
//! Before this a wall went from wherever the press was to wherever the
//! release was, over rock and earlier walls alike (only its open cells
//! were written, `BigDish::build_wall_hp`, but the whole length was paid),
//! and a wall meant to close a gap had to be ended by eye: a cell short
//! left the slime a way round its end.
//!
//! `Game::wall_snap` turns the drag into the wall that is laid. It only
//! ever shortens the drag, never lengthens it:
//! - **End.** The wall goes as far as the release, but no more than
//!   `LAP_WIDTHS` wall widths into the first blocker (rock, a standing
//!   wall, deep water) along the drag, however far past it the cursor
//!   goes; and never out the far side of a thin blocker. A release on open
//!   ground short of the rock stays where it is.
//! - **Start.** A press deeper in a blocker than `LAP_WIDTHS` starts that
//!   far in from where open ground begins along the drag.
//! - Dragged through the rock, a wall's end sits a wall width in, and its
//!   round end adds half a width more: on a slanted rock face the wall's
//!   side still meets the rock, so nothing squeezes round.
//!
//! **Rejected (his play, 2026-11-30 19:56Z): reaching on to rock** a little
//! past the release or behind the press (`SNAP_WIDTHS` 2 wall widths, PR
//! #997). "I don't like the snap ... you can make it slightly shorter if
//! you want, right now you cannot because if you get close to the wall it
//! snap longer."
//!
//! **Deep water stops a wall too** (`STOP_AT_WATER`; his card,
//! 2026-11-30 18:37Z, "Stop at rock and water", over crossing it). The
//! slime still crawls through deep water (`BigParams::deep_step`, about a
//! fifth of its pace on dry ground), so a wall ended at a shore leaves it
//! a slow way round; walls laid over water before this did block it
//! (its cells are agar, so they are written). `false` is the other side.
//!
//! What counts as a blocker is `World::clear` (rock, a standing wall, the
//! rim; shots stop there too) or, with `STOP_AT_WATER`, `World::open`.
//! Only the player's drag is snapped (the window calls this before
//! `Cmd::Wall`); a `Cmd::Wall` is laid as given, so the bots' walls and
//! old play logs are unchanged.

use super::*;

/// How far, in wall widths, a wall's end may go into a blocker.
pub const LAP_WIDTHS: f32 = 1.0;

/// Whether deep water stops a wall as rock does (see the module notes).
pub const STOP_AT_WATER: bool = true;

impl<W: World> Game<W> {
    /// Whether a wall drag stops at fine point `p`: ground the slime can't
    /// cross (see the module notes).
    fn wall_stops(&self, p: (f32, f32)) -> bool {
        if STOP_AT_WATER {
            !self.world.open(p.0, p.1)
        } else {
            !self.world.clear(p.0, p.1)
        }
    }

    /// The wall a drag from `from` to `to` (fine cells) lays: the drag,
    /// with each end held to at most a lap into the first blocker it
    /// meets (module notes). None if the drag crosses no open ground.
    pub fn wall_snap(&self, from: (f32, f32), to: (f32, f32)) -> Option<((f32, f32), (f32, f32))> {
        let ww = self.rules.wall_width * self.s();
        let len = (to.0 - from.0).hypot(to.1 - from.1);
        if len < 1e-3 {
            return (!self.wall_stops(from)).then_some((from, to));
        }
        let u = ((to.0 - from.0) / len, (to.1 - from.1) / len);
        let at = |t: f32| (from.0 + u.0 * t, from.1 + u.1 * t);
        // Half a fine cell a sample: no blocker cell is stepped over.
        let step = 0.5;
        let stops = |t: f32| self.wall_stops(at(t));
        // How far from `t` the blocked run goes in direction `dir`, up to
        // `max`: the lap, which never goes out the far side of a thin wall
        // or a sliver of rock.
        let lap = |t: f32, dir: f32| {
            let max = LAP_WIDTHS * ww;
            let mut d = 0.0;
            while d + step <= max && stops(t + dir * (d + step)) {
                d += step;
            }
            d
        };
        // Start: the first open sample along the drag; a press in a
        // blocker keeps its spot up to a lap in from that edge.
        let mut t0 = 0.0;
        while stops(t0) {
            t0 += step;
            if t0 > len {
                return None;
            }
        }
        let a = if t0 > 0.0 { (t0 - step - lap(t0 - step, -1.0)).max(0.0) } else { 0.0 };

        // End: the release, held to a lap into the first blocker past the
        // start.
        let mut t = t0;
        while t + step <= len && !stops(t + step) {
            t += step;
        }
        let b = if t + step <= len { (t + step + lap(t + step, 1.0)).min(len) } else { len };
        Some((at(a), at(b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::map::{river, G_ROCK, MAP_W};

    /// The river map (deep water across x 480..544) at scale 4 (a fine cell a map cell), with a band
    /// of rock across x 200..220 and a rock pillar at x 300..304.
    fn rocky() -> Game<BigDish> {
        let mut m = river(false, false);
        for y in 0..m.h {
            for x in (200..220).chain(300..304) {
                m.ground[y * MAP_W + x] = G_ROCK;
            }
        }
        Game::new(BigDish::with_map(race_params(1, 4, 500), &m), Rules::default(), 1)
    }

    fn ww(g: &Game<BigDish>) -> f32 {
        g.rules.wall_width * g.s()
    }

    #[test]
    fn the_map_has_the_rock_and_water_the_tests_need() {
        let g = rocky();
        assert!(g.world.open(150.5, 300.5));
        assert!(!g.world.clear(210.5, 300.5), "rock");
        assert!(g.world.clear(500.5, 300.5) && !g.world.open(500.5, 300.5), "deep water");
    }

    #[test]
    fn a_drag_past_rock_stops_in_it_with_a_lap() {
        let g = rocky();
        let (a, b) = g.wall_snap((150.5, 300.5), (260.5, 300.5)).unwrap();
        assert_eq!(a, (150.5, 300.5));
        assert!(b.0 > 200.0 && b.0 <= 200.0 + LAP_WIDTHS * ww(&g) + 0.5, "{b:?}");
        assert!(g.wall_snap((150.5, 300.5), (60.5, 300.5)) == Some(((150.5, 300.5), (60.5, 300.5))), "open all the way: as dragged");
    }

    #[test]
    fn a_press_on_rock_starts_where_the_open_ground_does() {
        let g = rocky();
        let (a, b) = g.wall_snap((210.5, 300.5), (260.5, 300.5)).unwrap();
        assert!(a.0 < 220.0 && a.0 >= 220.0 - LAP_WIDTHS * ww(&g) - 0.5, "{a:?}");
        assert_eq!(b, (260.5, 300.5));
        // Across the gap from the band to the pillar: rock to rock, both lapped.
        let (a, b) = g.wall_snap((210.5, 300.5), (302.5, 300.5)).unwrap();
        assert!(a.0 < 220.0 && b.0 > 300.0, "{a:?} {b:?}");
        assert!(g.wall_snap((205.5, 300.5), (215.5, 300.5)).is_none(), "all rock");
        assert!(g.wall_snap((490.5, 300.5), (530.5, 300.5)).is_none() == STOP_AT_WATER, "all water");
    }

    #[test]
    fn a_drag_is_never_lengthened() {
        // Released short of the rock, or a little into it, the wall ends
        // where the mouse let go (his play, 19:56Z: no snap longer).
        let g = rocky();
        for x in [180.5, 196.5, 199.5, 202.5] {
            let (a, b) = g.wall_snap((150.5, 300.5), (x, 300.5)).unwrap();
            assert_eq!((a, b), ((150.5, 300.5), (x, 300.5)));
        }
        // A press on open ground just short of rock starts there.
        let (a, _) = g.wall_snap((221.5, 300.5), (260.5, 300.5)).unwrap();
        assert_eq!(a, (221.5, 300.5));
        // A press a little into the rock keeps its spot.
        let (a, _) = g.wall_snap((218.5, 300.5), (260.5, 300.5)).unwrap();
        assert_eq!(a, (218.5, 300.5));
    }

    #[test]
    fn a_lap_never_pokes_out_of_a_thin_pillar() {
        let g = rocky();
        let (_, b) = g.wall_snap((260.5, 300.5), (340.5, 300.5)).unwrap();
        assert!(b.0 > 300.0 && b.0 <= 304.0, "{b:?}");
    }

    #[test]
    fn deep_water_stops_a_wall_as_rock_does() {
        let g = rocky();
        let (_, b) = g.wall_snap((400.5, 300.5), (600.5, 300.5)).unwrap();
        if STOP_AT_WATER {
            assert!(b.0 > 480.0 && b.0 <= 480.0 + LAP_WIDTHS * ww(&g) + 0.5, "{b:?}");
        } else {
            assert_eq!(b, (600.5, 300.5), "on across the river");
        }
    }

    #[test]
    fn a_snapped_wall_seals_the_gap_it_was_dragged_across() {
        // The corridor between the band (x ..220) and the pillar (x 300..)
        // runs the map's height. A wall dragged across it on a slant from
        // deep in the band to past the pillar cuts it in two: no path of
        // open cells, corners included, from above it to below.
        for (from, to) in [((206.5, 286.5), (340.5, 330.5)), ((205.5, 340.5), (345.5, 270.5)), ((203.0, 300.0), (330.0, 302.0))] {
            let mut g = rocky();
            let (a, b) = g.wall_snap(from, to).unwrap();
            g.wall_cells(a, b);
            let (w, h) = g.world.size();
            let open = |x: usize, y: usize| g.world.clear(x as f32 + 0.5, y as f32 + 0.5);
            let mut seen = vec![false; w * h];
            let mut todo = vec![(260usize, 100usize)];
            seen[100 * w + 260] = true;
            while let Some((x, y)) = todo.pop() {
                for (dx, dy) in [(-1i64, -1i64), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if !(220..300).contains(&nx) || ny < 0 || ny >= h as i64 {
                        continue;
                    }
                    let (nx, ny) = (nx as usize, ny as usize);
                    if !seen[ny * w + nx] && open(nx, ny) {
                        seen[ny * w + nx] = true;
                        todo.push((nx, ny));
                    }
                }
            }
            assert!(!seen[500 * w + 260], "the slime gets round a wall dragged {from:?} to {to:?}, laid {a:?} to {b:?}");
        }
    }
}
