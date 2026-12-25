//! **Auto's World detail that follows the frame rate** (4K thread,
//! 2026-11-24; Direction's pick "E" of the planet 8 options). Auto starts at
//! the screen's step (`settings::auto_percent`: 50% on the owner's 4K
//! screen) and steps down toward `FLOOR` only while frames run long, then
//! comes back up once they have run short for a while.
//!
//! Why: on the GTX 1070 at 3840 x 2004 and 50%, planets 1 to 5 hold 60
//! frames a second (planet 3 p95 12.5 ms, planet 5 at its 132k peak 15.5),
//! but planet 8 at its 221k peak ran 17.7 ms p50 and 19.5 p95: 12.4 ms of
//! GPU a simulation step (3.1 a frame) and a 12.2 ms view. 40% saved 2.5 ms
//! there. His own planet 8 (11-22) peaked at landing (209k mould) and was
//! half that by 3:00, so only its first minutes need the lower step.
//!
//! How: each second's frames give a 95th-percentile frame time, `PCT`
//! (the interval between frames in the window, where vsync holds a quick
//! frame to 16.7 ms; the frame's own time in the bench, which has no
//! vsync). A second whose `PCT` frame is past `SLOW_MS` steps down one
//! step at once. After `hold` seconds with every one under `FAST_MS` it steps up
//! one; if
//! that step's first `PROBE_SECS` seconds hold a slow one, it steps back
//! down and `hold` doubles (to `HOLD_MAX`), so a step that does not fit is
//! tried less and less often. A new game starts again from the top. Not
//! the mean or the worst frame, so a few hitches a second (a boss's CPU
//! turn, a ground refresh: up to a twentieth of its frames) do not cost the
//! picture its detail.
//!
//! The median first (#759), then the 90th percentile (11-24, timed on the
//! 1070 with Engine's walker sort, #789): planet 8 at 50% ran a median
//! frame of 16.1 ms, under `SLOW_MS`, while its frames with a game step,
//! one in four, ran 18.9 at their p95, so Auto held 50% for 126 s with
//! every fourth frame late (a judder in a vsync'd window), p95 20.6. At
//! 40% the same frames are p95 16.4. A median cannot see a slow quarter.
//! The 90th percentile (#795) did, but timed again on the 1070 it held 50%
//! for planet 8's first 90 s at p95 16.7 over all frames and 18.8 over
//! those with a step: about one frame in twenty late, three dropped a
//! second at 60. So the 95th: it ignores three hitches a second, and a
//! second with more late frames than that is not 60 a second.
//!
//! A try at the step above waits, past `hold`, until this step has room
//! for it: its `PCT` frame plus the step above's cost, under `ROOM_MS`.
//! The cost is learnt at the step down, the median frame before (at the
//! step above) less the median after: on planet 8 at its peak, 50% to 40%
//! saved 2.4 ms of median frame, and 40%'s frames with a game step ran
//! 16.4 at their p95, so 50% would run them at about 18.8 and is not
//! tried until the slime thins (Direction, 11-24: test 5 is judged at
//! Auto, where retries put planet 8 at p95 16.8 against 14.1 held at 40%).
//!
//! **Room is judged by the frame's work, not its interval** (Look, sound
//! and frames lane, 2026-12-10). The window's interval is vsync's 16.7 ms
//! on every quick frame, so `late + cost < ROOM_MS` (16.0) never held
//! there: Auto climbed only after `HOLD_MAX` unbroken fast seconds, and
//! from 11-28 to 12-10 88% of the owner's planet seconds ran at the 40%
//! floor (2 step-ups against 57 step-downs in his play logs). The window
//! now hands each frame's work as well: the larger of its GPU time (the
//! laps of `slime_mould::gpu::laps`: the step's shares and the view,
//! between timestamps) and its CPU time (the interval less the swap
//! chain's wait and the present). Slow and fast are still judged by the
//! interval, which is what the player sees; the room for a step up and
//! the step's cost are judged by the work. The bench hands none: its
//! frame time is its work (no vsync), as before.
//!
//! Rejected: GPU timestamps of the whole frame, one at its start and one
//! at its end (11-24: rejected then as a read-back each frame; it would
//! also count the GPU's idle while the CPU waits for vsync); the laps
//! read back without a wait, a few frames late, and leave the idle out.

use slime_mould::world::settings;

/// A second whose `PCT` frame is past this is slow (ms): a frame over
/// 60 a second's 16.67 by more than vsync's jitter.
pub(super) const SLOW_MS: f32 = 17.5;
/// Every second's `PCT` frame under this for `hold` seconds: try a step up.
pub(super) const FAST_MS: f32 = 17.0;
/// The lowest step Auto goes to (one world pixel to each of the owner's
/// screen points at 250%).
pub(super) const FLOOR: u32 = 40;
/// The share of a second's frames at or under the frame time it is judged
/// by: its 95th percentile (the 90th, #795, let a frame in twenty run late).
pub(super) const PCT: f32 = 0.95;
/// Seconds of fast frames before the first try at a step up, and the
/// most it doubles to.
pub(super) const HOLD_MIN: f32 = 15.0;
pub(super) const HOLD_MAX: f32 = 240.0;
/// A step up that runs slow within this many seconds did not fit: back
/// down, and the next try waits twice as long. 3 s to 11-24; timed on the
/// 1070 (main with the walker sort, planet 8 at its peak, Auto) each step
/// up to 50% ran slow 6.5, 8.6, 15 and 12.7 s later, never within 3 s,
/// so the hold never doubled and Auto spent a third of the planet's
/// first 150 s retrying 50% (p95 17.0 over every frame).
pub(super) const PROBE_SECS: f32 = 20.0;
/// A try at the step above needs this step's `PCT` frame plus the step
/// above's cost under this (ms): `FAST_MS` less a millisecond, as the
/// cost is learnt from medians and a frame's slow tail grows more than its
/// median. On the 1070 planet 8 at 40% ran p95 14.4 and cost 2.4 a step:
/// 16.8 was under `FAST_MS`, and every retry of 50% ran slow (p95 16.9
/// over the run, with 7 changes in 150 s).
pub(super) const ROOM_MS: f32 = 16.0;
/// The most a step's cost is taken to be (ms of median frame): a whole
/// second run slow by a burst of play is not the picture's cost.
pub(super) const COST_MAX: f32 = 6.0;
/// A second whose frames' own work (`frame`'s `work`) holds its `PCT`
/// under this (ms) is not slow, however late its intervals ran: the
/// display, not the picture, held them. **Display spikes** (Look, sound
/// and frames lane, 2026-12-16; Engine's window check on the 1070, run
/// b3): on a 2560x1490 window the longest wait was two vsyncs (28-30 ms)
/// in almost every sample, a display that spikes in other programs too,
/// and Auto stepped 60% down to 50% and 40% with 12.4 ms of GPU work a
/// frame at 60% and stayed at the floor (12 of 19 samples there). A lower
/// step cannot help a frame the display held. 14 ms leaves 2.7 ms under
/// vsync's 16.7 for what the laps do not time (the compose and present).
pub(super) const WORK_SLOW_MS: f32 = 14.0;

#[derive(Clone, Debug)]
pub(super) struct AutoDetail {
    /// The step now, percent each way; 0 until the first `percent`.
    pct: u32,
    /// The top: the screen's own Auto step (`settings::auto_percent`).
    top: u32,
    /// This second's frame times (ms) and the time they add up to.
    frames: Vec<f32>,
    /// This second's frames' work (ms), where the caller timed it
    /// (`frame`'s `work`: the window's GPU or CPU time, whichever is
    /// longer). Room and cost are judged by it when every frame has one.
    works: Vec<f32>,
    sum: f32,
    /// Seconds in a row with a fast `PCT` frame since the last change.
    fast_for: f32,
    /// Seconds since the last step up (a probe while under `PROBE_SECS`).
    since_up: Option<f32>,
    hold: f32,
    /// The median frame of the last whole second at this step (none since
    /// the step changed), and of the slow second that stepped down.
    med_here: Option<f32>,
    med_slow: Option<f32>,
    /// What the step above costs, ms of median frame: the step down's
    /// medians, before (the step above) less after (this one). A try at
    /// it waits until this step's `PCT` frame has room for it.
    cost: Option<f32>,
}

impl Default for AutoDetail {
    fn default() -> Self {
        AutoDetail { pct: 0, top: 0, frames: Vec::with_capacity(128), works: Vec::with_capacity(128), sum: 0.0, fast_for: 0.0, since_up: None, hold: HOLD_MIN, med_here: None, med_slow: None, cost: None }
    }
}

impl AutoDetail {
    /// The step to draw at on a `screen`-sized window. A new screen size
    /// (or the first call) starts at its top.
    pub(super) fn percent(&mut self, screen: (u32, u32)) -> u32 {
        let top = settings::auto_percent(screen);
        if top != self.top {
            *self = AutoDetail { top, pct: top, ..AutoDetail::default() };
        }
        self.pct
    }

    /// Back to the top, with the hold reset: a new game.
    pub(super) fn restart(&mut self) {
        let top = self.top;
        *self = AutoDetail { top, pct: top, ..AutoDetail::default() };
    }

    /// One frame `ms` after the last, whose own work took `work` ms if
    /// the caller timed it (the window, held to vsync). Returns true when
    /// the step changed.
    pub(super) fn frame(&mut self, ms: f32, work: Option<f32>) -> bool {
        if self.top == 0 || !ms.is_finite() || ms <= 0.0 {
            return false;
        }
        // A frame over a quarter second is a load or a pause, not the
        // picture's cost: it neither counts nor ends a second.
        if ms > 250.0 {
            return false;
        }
        self.frames.push(ms);
        if let Some(w) = work.filter(|w| w.is_finite() && *w >= 0.0) {
            self.works.push(w);
        }
        self.sum += ms;
        if self.sum < 1000.0 {
            return false;
        }
        let (late, med) = Self::pct_med(&mut self.frames);
        // The work's, where every frame of the second had one.
        let worked = (self.works.len() == self.frames.len()).then(|| Self::pct_med(&mut self.works));
        let secs = self.sum / 1000.0;
        self.sum = 0.0;
        self.frames.clear();
        self.works.clear();
        let (room_late, med) = worked.unwrap_or((late, med));
        self.second(late, room_late, med, secs)
    }

    /// The `PCT` frame and the median of `v`, sorted in place.
    fn pct_med(v: &mut [f32]) -> (f32, f32) {
        v.sort_by(f32::total_cmp);
        (v[((v.len() as f32 * PCT) as usize).min(v.len() - 1)], v[v.len() / 2])
    }

    /// A whole second: its `PCT` frame interval `late` (slow or fast),
    /// and the `PCT` frame and median of its work (`room_late`, `med`:
    /// the intervals' own where no work was timed).
    fn second(&mut self, late: f32, room_late: f32, med: f32, secs: f32) -> bool {
        // Judged by the work where it had room (`WORK_SLOW_MS`): late
        // intervals with quick work are the display's. With no work timed
        // `room_late` is the interval's own, so nothing changes.
        let late = if room_late < WORK_SLOW_MS { late.min(room_late.max(FAST_MS - 0.01)) } else { late };
        if let Some(t) = self.since_up.as_mut() {
            *t += secs;
        }
        // The first whole second after a step down prices the step above.
        if let Some(before) = self.med_slow.take() {
            self.cost = Some((before - med).clamp(0.0, COST_MAX));
        }
        let before = self.med_here.replace(med);
        if late > SLOW_MS {
            // The step's own cost is seen at its usual load: the second
            // before the slow one if there was one at this step, so a
            // burst of play (a whole slow second) is not taken for it.
            self.med_slow = Some(before.map_or(med, |b| b.min(med)));
            self.med_here = None;
            self.fast_for = 0.0;
            // A step up that did not fit: the next try waits twice as long.
            if self.since_up.is_some_and(|t| t <= PROBE_SECS) {
                self.hold = (self.hold * 2.0).min(HOLD_MAX);
            }
            self.since_up = None;
            let changed = self.step(false);
            if !changed {
                self.med_slow = None;
            }
            return changed;
        }
        if late < FAST_MS {
            self.fast_for += secs;
            // Room for the step above: this second's `PCT` frame plus
            // what the step above was seen to cost.
            // A cost learnt wrong (the load fell just after the step
            // down) keeps the step above out for `HOLD_MAX` at most.
            let room = room_late + self.cost.unwrap_or(0.0) < ROOM_MS || self.fast_for >= HOLD_MAX;
            if self.fast_for >= self.hold && self.pct < self.top && room {
                self.fast_for = 0.0;
                self.since_up = Some(0.0);
                (self.cost, self.med_here) = (None, None);
                return self.step(true);
            }
        } else {
            self.fast_for = 0.0;
        }
        false
    }

    /// One step of `settings::DETAIL_STEPS` up or down, within `FLOOR`
    /// and the top.
    fn step(&mut self, up: bool) -> bool {
        let steps: Vec<u32> = settings::DETAIL_STEPS.iter().filter_map(|d| d.strip_suffix('%')?.parse().ok()).filter(|&p| p >= FLOOR.min(self.top) && p <= self.top).collect();
        // Largest first: 100, 85, ... 40.
        let at = steps.iter().position(|&p| p <= self.pct).unwrap_or(steps.len() - 1);
        let to = if up { at.checked_sub(1).map_or(steps[0], |i| steps[i]) } else { steps[(at + 1).min(steps.len() - 1)] };
        let changed = to != self.pct;
        self.pct = to;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UHD: (u32, u32) = (3840, 2004);

    /// `n` seconds of frames of `ms`.
    fn run(a: &mut AutoDetail, ms: f32, secs: f32) -> Vec<u32> {
        let mut seen = Vec::new();
        let n = (secs * 1000.0 / ms).round() as usize;
        for _ in 0..n {
            if a.frame(ms, None) {
                seen.push(a.pct);
            }
        }
        seen
    }

    #[test]
    fn quick_frames_keep_the_screens_own_step() {
        let mut a = AutoDetail::default();
        assert_eq!(a.percent(UHD), 50);
        assert!(run(&mut a, 16.67, 120.0).is_empty());
        assert_eq!(a.percent(UHD), 50);
    }

    #[test]
    fn slow_seconds_step_down_one_a_second_to_the_floor_and_no_further() {
        let mut a = AutoDetail::default();
        a.percent(UHD);
        assert_eq!(run(&mut a, 19.5, 1.05), vec![40], "one slow second: 50 to 40");
        assert!(run(&mut a, 19.5, 10.0).is_empty(), "the floor holds");
        assert_eq!(a.percent(UHD), FLOOR);
        // A screen whose top is 100: one step a slow second.
        let mut b = AutoDetail::default();
        assert_eq!(b.percent((1280, 800)), 100);
        assert_eq!(run(&mut b, 33.3, 3.1), vec![85, 75, 67]);
    }

    #[test]
    fn one_hitch_a_second_does_not_step_down() {
        let mut a = AutoDetail::default();
        a.percent(UHD);
        for _ in 0..30 {
            for _ in 0..58 {
                assert!(!a.frame(16.67, None));
            }
            assert!(!a.frame(70.0, None), "a 70 ms boss turn among quick frames");
        }
        assert_eq!(a.percent(UHD), 50);
    }

    #[test]
    fn it_comes_back_up_after_the_hold_and_backs_off_a_step_that_does_not_fit() {
        let mut a = AutoDetail::default();
        a.percent(UHD);
        run(&mut a, 19.0, 1.05);
        assert_eq!(a.pct, 40);
        // Quick at 40%, with room for the step's cost (19 less 9.5, taken
        // as `COST_MAX`): up after HOLD_MIN seconds.
        assert_eq!(run(&mut a, 9.5, HOLD_MIN + 0.5), vec![50]);
        // 50% is still slow: back down at its first whole slow second (the
        // first may hold the quick frames before it), and the hold doubles.
        assert_eq!(run(&mut a, 19.0, 2.1), vec![40]);
        assert_eq!(a.hold, 2.0 * HOLD_MIN);
        assert!(run(&mut a, 9.5, HOLD_MIN + 0.5).is_empty(), "not after the old hold");
        assert_eq!(run(&mut a, 9.5, HOLD_MIN + 0.5), vec![50], "after the doubled one");
        // This time it fits: it stays, and never goes past the top.
        assert!(run(&mut a, 16.67, HOLD_MAX + 10.0).is_empty());
        assert_eq!(a.pct, 50);
        // A new game starts from the top with the hold reset.
        run(&mut a, 19.0, 1.05);
        a.restart();
        assert_eq!((a.percent(UHD), a.hold), (50, HOLD_MIN));
    }

    #[test]
    fn a_step_up_that_runs_slow_a_few_seconds_later_did_not_fit() {
        // Planet 8 on the 1070 (11-24): 50% held 6 to 15 s, then ran slow.
        let mut a = AutoDetail::default();
        a.percent(UHD);
        run(&mut a, 19.0, 1.05);
        assert_eq!(run(&mut a, 9.5, HOLD_MIN + 0.5), vec![50]);
        assert!(run(&mut a, 16.0, 8.0).is_empty());
        assert_eq!(run(&mut a, 19.0, 2.1), vec![40]);
        assert_eq!(a.hold, 2.0 * HOLD_MIN);
        // A step that held past `PROBE_SECS` and then ran slow (a fight
        // began) keeps the hold.
        let mut b = AutoDetail::default();
        b.percent(UHD);
        run(&mut b, 19.0, 1.05);
        assert_eq!(run(&mut b, 9.5, HOLD_MIN + 0.5), vec![50]);
        assert!(run(&mut b, 16.0, PROBE_SECS + 2.0).is_empty());
        assert_eq!(run(&mut b, 19.0, 2.1), vec![40]);
        assert_eq!(b.hold, HOLD_MIN);
    }

    /// Planet 8 at its peak on the 1070 (11-24, main with the walker
    /// sort): one frame in four takes a game step. At 50% the frames run
    /// 16.0 and 18.9 ms, at 40% 13.6 and 16.4; `thin` takes `by` ms off
    /// both, as the slime thins.
    fn planet_8(a: &mut AutoDetail, secs: f32, thin: f32) -> Vec<u32> {
        let mut seen = Vec::new();
        let (mut t, mut i) = (0.0, 0u32);
        while t < secs * 1000.0 {
            let (quick, step) = if a.pct >= 50 { (16.0, 18.9) } else { (13.6, 16.4) };
            let ms = if i % 4 == 0 { step } else { quick } - thin;
            if a.frame(ms, None) {
                seen.push(a.pct);
            }
            (t, i) = (t + ms, i + 1);
        }
        seen
    }

    #[test]
    fn a_step_up_waits_for_room_for_what_it_was_seen_to_cost() {
        let mut a = AutoDetail::default();
        a.percent(UHD);
        // Down at once, and 50% is not retried while the slime is big
        // (for `HOLD_MAX` at most).
        assert_eq!(planet_8(&mut a, 200.0, 0.0), vec![40]);
        let cost = a.cost.unwrap();
        assert!((cost - 2.4).abs() < 0.01, "{cost}");
        // Once the frames have room for the cost, it tries 50% and keeps it.
        assert_eq!(planet_8(&mut a, 60.0, 3.0), vec![50]);
        assert!(planet_8(&mut a, 300.0, 3.0).is_empty());
    }

    #[test]
    fn a_whole_slow_second_is_not_taken_for_the_steps_cost() {
        // Planet 3 at 50% (11 ms frames, 9.5 at 40%): one second of play
        // runs every frame at 30 ms. The cost is the usual second's, not
        // the slow one's, so 50% comes back after the hold.
        let mut a = AutoDetail::default();
        a.percent(UHD);
        run(&mut a, 11.0, 5.0);
        assert_eq!(run(&mut a, 30.0, 1.1), vec![40]);
        run(&mut a, 9.5, 1.5);
        let cost = a.cost.unwrap();
        assert!((cost - 1.5).abs() < 0.01, "{cost}");
        assert_eq!(run(&mut a, 9.5, HOLD_MIN + 1.0), vec![50]);
    }

    #[test]
    fn a_slow_quarter_of_the_frames_steps_down() {
        // Planet 8 at 50% with the walker sort (1070, 11-24): one frame in
        // four takes a game step and runs late, the median stays quick.
        let mut a = AutoDetail::default();
        a.percent(UHD);
        let mut seen = Vec::new();
        for i in 0..200 {
            if a.frame(if i % 4 == 0 { 19.0 } else { 15.5 }, None) {
                seen.push(a.pct);
            }
        }
        assert_eq!(seen, vec![40]);
        // One frame in twelve late (planet 8's first 90 s on #795): down.
        let mut c = AutoDetail::default();
        c.percent(UHD);
        let mut seen = Vec::new();
        for i in 0..200 {
            if c.frame(if i % 12 == 0 { 19.0 } else { 15.0 }, None) {
                seen.push(c.pct);
            }
        }
        assert_eq!(seen, vec![40]);
        // Two hitches in sixty quick frames is under a twentieth.
        let mut b = AutoDetail::default();
        b.percent(UHD);
        for _ in 0..20 {
            for i in 0..60 {
                assert!(!b.frame(if i % 30 == 0 { 40.0 } else { 15.0 }, None));
            }
        }
        assert_eq!(b.pct, 50);
    }

    /// `secs` of frames `ms` apart whose work took `work` ms.
    fn run_work(a: &mut AutoDetail, ms: f32, work: f32, secs: f32) -> Vec<u32> {
        let mut seen = Vec::new();
        for _ in 0..(secs * 1000.0 / ms).round() as usize {
            if a.frame(ms, Some(work)) {
                seen.push(a.pct);
            }
        }
        seen
    }

    #[test]
    fn under_vsync_the_frames_work_finds_the_room_the_interval_hides() {
        // The owner's window (12-10): every quick frame 16.67 ms apart.
        // Planets 1 to 5 at 4K on the 1070 work about 12 ms at 50% and
        // 10 at 40%; one burst of play (a whole second at 30 a second)
        // steps down.
        let mut by_interval = AutoDetail::default();
        by_interval.percent(UHD);
        run(&mut by_interval, 16.67, 5.0);
        assert_eq!(run(&mut by_interval, 33.3, 1.1), vec![40]);
        // The interval alone (as the window to 12-10): 16.67 never has
        // room under `ROOM_MS`, so 40% holds for `HOLD_MAX`.
        assert!(run(&mut by_interval, 16.67, HOLD_MAX - 5.0).is_empty());
        let mut a = AutoDetail::default();
        a.percent(UHD);
        assert!(run_work(&mut a, 16.67, 12.0, 5.0).is_empty());
        assert_eq!(run_work(&mut a, 33.3, 26.0, 1.1), vec![40]);
        // The step's cost is the usual second's work, 12 less 10.
        run_work(&mut a, 16.67, 10.0, 1.5);
        let cost = a.cost.unwrap();
        assert!((cost - 2.0).abs() < 0.01, "{cost}");
        assert_eq!(run_work(&mut a, 16.67, 10.0, HOLD_MIN), vec![50]);
        assert!(run_work(&mut a, 16.67, 12.0, 60.0).is_empty(), "and it stays");
    }

    #[test]
    fn under_vsync_a_frame_with_no_room_keeps_its_step() {
        // Planet 8 at its peak at 40% (1070, 11-24): 14.4 ms of work at its
        // p95 and 2.4 the step above's cost. The interval is still 16.67,
        // but the work has no room for 50%.
        let mut a = AutoDetail::default();
        a.percent(UHD);
        run_work(&mut a, 16.67, 16.8, 3.0);
        assert_eq!(run_work(&mut a, 19.0, 19.0, 1.1), vec![40]);
        run_work(&mut a, 16.67, 14.4, 1.5);
        assert!(run_work(&mut a, 16.67, 14.4, 100.0).is_empty());
        // A frame whose work was not timed judges by the interval.
        let mut b = AutoDetail::default();
        b.percent(UHD);
        for i in 0..200 {
            b.frame(16.67, (i % 2 == 0).then_some(5.0));
        }
        assert!(b.works.len() < 60);
    }

    #[test]
    fn loads_and_pauses_do_not_count() {
        let mut a = AutoDetail::default();
        a.percent(UHD);
        for _ in 0..20 {
            assert!(!a.frame(900.0, None));
        }
        assert_eq!(a.pct, 50);
    }

    #[test]
    fn display_spikes_with_quick_work_keep_the_step() {
        // Engine's b3 (12-16): one frame in ten waits two vsyncs while
        // the frame's own work is 12.4 ms. Not slow: Auto keeps 50%.
        let mut a = AutoDetail::default();
        a.percent(UHD);
        for _ in 0..30 {
            for k in 0..60 {
                let ms = if k % 10 == 0 { 33.3 } else { 16.67 };
                assert!(!a.frame(ms, Some(12.4)), "stepped at {}%", a.pct);
            }
        }
        assert_eq!(a.percent(UHD), 50);
        // The same spikes with slow work still step down.
        let mut b = AutoDetail::default();
        b.percent(UHD);
        let mut changed = false;
        for k in 0..70 {
            let ms = if k % 10 == 0 { 33.3 } else { 16.67 };
            changed |= b.frame(ms, Some(15.5));
        }
        assert!(changed && b.percent(UHD) == 40);
    }
}
