//! **Formations in a fight**: two rules from why real formations differ,
//! so a squad's shape matters in a fight (Scott's card 2026-12-10 21:55Z,
//! "Yes, after the first two counters", on the 12-03 review
//! `Reports/formations-in-a-fight-2026-12-03/`). Before them shots passed
//! through friends and the slime bit by touch alone, so a tight blob (the
//! least rim a soldier) won every fight measured.
//!
//! 1. **Line of fire** (`block`): a soldier does not shoot through a
//!    friend. Another soldier on the shot's line, closer than `block_w`
//!    dish cells to it, between `block_near` from the shooter (the rank in
//!    front kneels, so the next fires over it) and where it aims, holds
//!    the shot. The held soldier **re-aims** (`Game::line_of_fire`): the
//!    nearest slime a squad mate sees that it can hit past every friend,
//!    no farther than the shot it gave up. With no way past it fires over
//!    its friends at `lob` of its rate (1, the game since 12-25: it never
//!    holds; 0, the 12-15 rule: it waits for a gap or a flank).
//! 2. **Shoulder to shoulder** (`guard`): each other soldier within
//!    `guard_r` dish cells past `guard_pivot` cuts the slime's bite on a
//!    soldier by `guard`, multiplied, to no less than `guard_least` of it;
//!    each one short of the pivot adds as much, to `guard_most`. Huddled
//!    soldiers hold; a lone one is eaten.
//!
//! Prototyped in the gun range box (12-03, 6 paired seeds a cell): both
//! together, a tight line kept 7.2 of 12 against slime from one side (the
//! tight blob 2.8, 6-0) and a tight ring 8.7 when surrounded (the blob
//! 7.2, 5-1). Tried there and not built: a *facing arc* (slower fire off
//! the formation's front) hurt the ring most, because its back half still
//! aimed through the ring; it is fair only once targets are picked inside
//! the arc on the GPU. *Splash* (a share of each bite on every soldier
//! near) wiped tight shapes without saving wide ones
//! (`Reports/dead-ends.md`).
//!
//! On in squad mode (`Rules::squads`) only: the frozen campaign keeps its
//! fights. Line of fire went off on 12-22: its hold cost the run bot
//! (#1419, 64 paired games; Engine's bisect: step 2 Safe seed 2 and step
//! 12 Fair). It came back on 12-25 as a soldier that never holds (`lob`
//! 1). Sweeps on the bot's cells, against main (line of fire off): step 2
//! Safe and Fair seeds 1-2 won 4 of 4 (main 3, losing 2 Fair 1); 3 and 4
//! Fair seed 1, which main loses and the 12-15 rule won, both won. With
//! a slower lob (0.5, 0.25) step 12 Fair seed 2 fell at 351 s and 295 s
//! against main's 687 s. The Experiments row `formation_fight` holds the
//! hold, shoulder to shoulder alone, or neither.

use super::{Game, World};

/// The formation fight rules (`Rules::form`, keys `form_*`). Each effect
/// off at 0.
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FormRules {
    /// Line of fire on (above 0).
    pub block: f32,
    /// Friends this near the shooter (dish cells) never block it.
    pub block_near: f32,
    /// How near the shot's line a friend blocks it (dish cells).
    pub block_w: f32,
    /// A held soldier with no way past fires over its friends anyway at
    /// this share of its rate (12-24, Direction: line of fire back on). At
    /// 0 it holds, as the 12-15 rule did, and the run bot's blobs lost
    /// games with it (#1419); at 1 (the game) friends never cost a shot,
    /// only turn it beside the mark.
    pub lob: f32,
    /// Each neighbour within `guard_r` cuts a bite by this share.
    pub guard: f32,
    pub guard_r: f32,
    /// The least share of a bite left however many stand near.
    pub guard_least: f32,
    /// The neighbours at which a soldier takes the whole bite: fewer and
    /// it takes more, to `guard_most`, more and it takes less. The
    /// slime's bite retuned to match (Scott's card): at 0, every
    /// neighbour only cut the bite, and the run bot's blobs won 9 of 9
    /// steps 1-3 to main's 6 (sweep 49670437386 against 49669719669).
    pub guard_pivot: f32,
    /// The most share of a bite a lone soldier takes.
    pub guard_most: f32,
}

impl Default for FormRules {
    /// The prototype's numbers (12-03): 10% a neighbour within 3.5 cells,
    /// to 40% at least; friends within 0.7 of the line block. Friends
    /// nearer than `block_near` 3 cells never block. **Line of fire is
    /// off by default** (12-22): the run bot's drop after #1382 (Engine's
    /// sweep) traced to it; in 64 paired games (steps 2, 6, 9, 12 Fair,
    /// seeds 1-4, 360 s; arms run 51097254583) against the fight before
    /// it, line of fire with shots beside the mark did worse 12 of 16 at
    /// 3 cells (p 0.08) and at 6 (p 0.013), shoulder to shoulder alone
    /// even (4 better, 5 worse, 7 tied). It stays the Experiments choice
    /// "line of fire too" (`formation_fight`).
    fn default() -> FormRules {
        FormRules { block: 1.0, block_near: 3.0, block_w: 0.7, lob: 1.0, guard: 0.1, guard_r: 3.5, guard_least: 0.4, guard_pivot: 4.0, guard_most: 1.3 }
    }
}

impl FormRules {
    /// Its keys (`Rules::set`), `form_` and the field's name.
    pub fn field(&mut self, name: &str) -> Option<&mut f32> {
        Some(match name.strip_prefix("form_")? {
            "block" => &mut self.block,
            "block_near" => &mut self.block_near,
            "block_w" => &mut self.block_w,
            "lob" => &mut self.lob,
            "guard" => &mut self.guard,
            "guard_r" => &mut self.guard_r,
            "guard_least" => &mut self.guard_least,
            "guard_pivot" => &mut self.guard_pivot,
            "guard_most" => &mut self.guard_most,
            _ => return None,
        })
    }
}

/// The most of a squad's own aims a held soldier tries past its friends
/// (`Game::line_of_fire`), nearest first: each try walks every soldier,
/// so a 400-soldier squad's held shot costs at most this many walks.
const REAIM_TRIES: usize = 6;

/// How many steps either side of a blocked aim (each twice `block_w`) a
/// soldier tries before it looks elsewhere (`Game::line_of_fire`): out
/// to about 4 cells, an engine block, the clump the aim stands for.
const REAIM_SIDE: usize = 3;

/// How much farther than the shot it gave up a re-aim may reach (dish
/// cells): about one engine block, the grain of the aims it picks from.
const REAIM_SLACK: f32 = 4.0;

impl<W: World> Game<W> {
    /// Whether another living soldier stands on soldier `k`'s shot to
    /// `at` (fine cells), so it holds the shot (`FormRules::block`).
    pub(super) fn shot_blocked(&self, k: usize, at: (f32, f32)) -> bool {
        let f = self.rules.form;
        if f.block <= 0.0 || !self.rules.squads {
            return false;
        }
        let sc = self.s();
        let s = &self.soldiers[k];
        let (dx, dy) = (at.0 - s.x, at.1 - s.y);
        let d = dx.hypot(dy);
        let near = f.block_near * sc;
        if d <= near {
            return false;
        }
        let (ux, uy) = (dx / d, dy / d);
        let w = f.block_w * sc;
        self.soldiers.iter().enumerate().any(|(j, o)| {
            if j == k || !o.alive {
                return false;
            }
            let (vx, vy) = (o.x - s.x, o.y - s.y);
            let along = vx * ux + vy * uy;
            along > near && along < d && (vx * uy - vy * ux).abs() < w
        })
    }

    /// Where soldier `k` fires, given its aim `at` (fine cells), with the
    /// line of fire (`FormRules::block`): `at` itself when no friend
    /// stands on the shot; else the nearest of its squad mates' aims it
    /// can see and hit past every friend, no farther than `at` (and
    /// `REAIM_SLACK`); else none, and it holds the shot. A volley's point
    /// (`volley`) is the squad's order, so a blocked member holds rather
    /// than turn elsewhere.
    pub(super) fn line_of_fire(&self, k: usize, at: (f32, f32), volley: bool) -> Option<(f32, f32)> {
        if !self.shot_blocked(k, at) {
            return Some(at);
        }
        let s = &self.soldiers[k];
        // First a point beside the aim, across the shot, that it can hit
        // past every friend: the same clump, a mini-boss's body or a
        // volley's mark, a little to one side. Until 12-22 a volley's
        // blocked member only held, and a held soldier took only its squad
        // mates' aims: the run bot's tight blobs, volleying at a Sapper on
        // step 12, fired with their front rank alone and were wiped (12
        // Fair seeds 1-2 at 65-88 s, 232-329 s before #1382; Engine's
        // replay).
        let sc = self.s();
        let (dx, dy) = (at.0 - s.x, at.1 - s.y);
        let d = dx.hypot(dy).max(0.1);
        let side = (-dy / d, dx / d);
        for i in 1..=REAIM_SIDE {
            let off = i as f32 * self.rules.form.block_w.max(0.25) * 2.0 * sc;
            for sg in [1.0, -1.0] {
                let p = (at.0 + side.0 * off * sg, at.1 + side.1 * off * sg);
                if !self.shot_blocked(k, p) && self.clear_line((s.x, s.y), p) {
                    return Some(p);
                }
            }
        }
        if volley {
            return None;
        }
        let far = (at.0 - s.x).hypot(at.1 - s.y) + REAIM_SLACK * self.s();
        let mut aims: Vec<(f32, (f32, f32))> = self
            .soldiers
            .iter()
            .enumerate()
            .filter(|&(j, o)| j != k && o.alive && o.squad == s.squad && o.dense >= self.rules.aim_min)
            .filter_map(|(_, o)| o.aim)
            .map(|a| ((a.0 - s.x).hypot(a.1 - s.y), a))
            .filter(|&(d, a)| d <= far && (a.0 - at.0).hypot(a.1 - at.1) > 0.5)
            .collect();
        aims.sort_by(|a, b| a.0.total_cmp(&b.0));
        aims.dedup_by(|a, b| (a.1 .0 - b.1 .0).hypot(a.1 .1 - b.1 .1) < 1.0);
        aims.into_iter().take(REAIM_TRIES).map(|(_, a)| a).find(|&a| !self.shot_blocked(k, a) && self.clear_line((s.x, s.y), a))
    }

    /// The share of a bite soldier `k` takes, its neighbours standing
    /// with it (`FormRules::guard`).
    pub(super) fn guard_share(&self, k: usize) -> f32 {
        let f = self.rules.form;
        if f.guard <= 0.0 || !self.rules.squads {
            return 1.0;
        }
        let r = f.guard_r * self.s();
        let s = &self.soldiers[k];
        let n = self.soldiers.iter().enumerate().filter(|&(j, o)| j != k && o.alive && (o.x - s.x).hypot(o.y - s.y) <= r).count();
        let keep = (1.0 - f.guard).max(0.01);
        (keep.powf(n.min(64) as f32 - f.guard_pivot)).clamp(f.guard_least, f.guard_most.max(f.guard_least))
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    /// A squad-mode game with only soldiers 0 to `n - 1` alive, soldier 0
    /// where it starts and the others `at` dish cells from it.
    fn stand(n: usize, at: &[(f32, f32)]) -> Game<BigDish> {
        let mut g = Game::new(race_world(1, 1, 1_000), Rules { squads: true, ..Rules::default() }, 1);
        while g.soldiers.len() < n {
            let s = g.soldiers[0];
            g.soldiers.push(s);
        }
        let sc = g.s();
        // Open ground with no rock within 30 cells' lines of it.
        let s0 = (g.soldiers[0].x, g.soldiers[0].y);
        let o = (0..400)
            .map(|i| (s0.0 + ((i % 20) as f32 - 10.0) * 6.0 * sc, s0.1 + ((i / 20) as f32 - 10.0) * 6.0 * sc))
            .find(|&p| g.world.open(p.0, p.1) && [(30.0, 0.0), (0.0, 30.0), (-30.0, 0.0), (0.0, -30.0)].iter().all(|d| g.clear_line(p, (p.0 + d.0 * sc, p.1 + d.1 * sc))))
            .expect("open ground");
        (g.soldiers[0].x, g.soldiers[0].y) = o;
        for (k, s) in g.soldiers.iter_mut().enumerate() {
            s.alive = k < n;
            s.squad = 0;
            s.aim = None;
            if (1..n).contains(&k) {
                (s.x, s.y) = (o.0 + at[k - 1].0 * sc, o.1 + at[k - 1].1 * sc);
            }
        }
        // Line of fire as in the game (on since 12-25); `lob` left at 1.
        g.rules.form.block = 1.0;
        g
    }

    #[test]
    fn a_friend_on_the_line_holds_the_shot_and_one_at_the_elbow_does_not() {
        assert_eq!((FormRules::default().block, FormRules::default().lob), (1.0, 1.0), "line of fire on, never holding (12-25)");
        let g = stand(2, &[(6.0, 0.0)]);
        let (sc, o) = (g.s(), (g.soldiers[0].x, g.soldiers[0].y));
        let east = (o.0 + 12.0 * sc, o.1);
        let north = (o.0, o.1 + 12.0 * sc);
        assert!(g.shot_blocked(0, east), "a friend 6 cells along the shot holds it");
        assert!(!g.shot_blocked(0, north), "one off the line does not");
        assert!(!g.shot_blocked(0, (o.0 + 5.0 * sc, o.1)), "nor one past the aim");
        let g = stand(2, &[(2.0, 0.0)]);
        assert!(!g.shot_blocked(0, east), "the rank in front kneels: a friend within 3 cells never blocks");
        let mut g = stand(2, &[(6.0, 0.0)]);
        g.rules.squads = false;
        assert!(!g.shot_blocked(0, east), "the campaign keeps its fight");
        let mut g = stand(2, &[(6.0, 0.0)]);
        assert!(g.rules.set("form_block", 0.0));
        assert!(!g.shot_blocked(0, east), "form_block=0 (the Experiments row's shoulder only) turns it off");
    }

    #[test]
    fn a_held_soldier_re_aims_past_its_friends_or_waits() {
        // One friend on the line: it shoots past it, beside the aim, a
        // volley's member too (12-22).
        let g = stand(2, &[(6.0, 0.0)]);
        let (sc, o) = (g.s(), (g.soldiers[0].x, g.soldiers[0].y));
        let east = (o.0 + 12.0 * sc, o.1);
        for volley in [false, true] {
            let p = g.line_of_fire(0, east, volley).expect("a point beside the aim");
            assert!(p != east && (p.0 - east.0).hypot(p.1 - east.1) <= 4.5 * sc && !g.shot_blocked(0, p), "volley {volley}: {p:?}");
        }
        // A whole rank in the way: a squad mate's slime off it, or nothing.
        let rank: Vec<(f32, f32)> = (-4..=4).map(|y| (6.0, y as f32)).chain([(-3.0, 4.0)]).collect();
        let mut g = stand(rank.len() + 1, &rank);
        let mate = rank.len();
        let north = (o.0 + 1.0 * sc, o.1 + 10.0 * sc);
        g.soldiers[mate].aim = Some(north);
        g.soldiers[mate].dense = g.rules.aim_min.max(1) * 4;
        assert!(g.clear_line(o, north) && g.clear_line(o, east), "open ground round the landing");
        assert_eq!(g.line_of_fire(0, east, false), Some(north), "re-aims at a squad mate's slime it can hit");
        assert_eq!(g.line_of_fire(0, east, true), None, "a volley's member holds when the whole mark is behind the rank");
        assert_eq!(g.line_of_fire(0, north, false), Some(north), "a clear shot is its own");
        // Slime farther than the shot it gave up is not taken.
        g.soldiers[mate].aim = Some((o.0, o.1 + 30.0 * sc));
        assert_eq!(g.line_of_fire(0, east, false), None, "nothing near enough: it waits");
    }

    #[test]
    fn neighbours_cut_the_bite_to_a_floor() {
        let g = stand(1, &[]);
        assert_eq!(g.guard_share(0), g.rules.form.guard_most, "a lone soldier takes the most");
        let four = [(2.5, 0.0), (0.0, 2.5), (-2.5, 0.0), (0.0, -2.5)];
        let g = stand(5, &four);
        assert!((g.guard_share(0) - 1.0).abs() < 1e-5, "four neighbours, the whole bite: {}", g.guard_share(0));
        let g = stand(6, &[four[0], four[1], four[2], four[3], (2.0, 2.0)]);
        assert!((g.guard_share(0) - 0.9).abs() < 1e-5, "five: {}", g.guard_share(0));
        let g = stand(5, &[four[0], four[1], four[2], (-5.0, 0.0)]);
        assert!((g.guard_share(0) - 1.0 / 0.9).abs() < 1e-4, "one past 3.5 cells does not count: {}", g.guard_share(0));
        let ring: Vec<(f32, f32)> = (0..16).map(|i| (i as f32 * 0.4).sin_cos()).map(|(s, c)| (3.0 * c, 3.0 * s)).collect();
        let g = stand(17, &ring);
        assert_eq!(g.guard_share(0), g.rules.form.guard_least, "never under the floor");
    }
}
