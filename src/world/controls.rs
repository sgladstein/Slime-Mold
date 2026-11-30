//! **The controls**: RTS-style mouse and keys over a scrolling world, as
//! Larder's window has them (`src/bin/larder.rs`, owner 03:14Z), turned
//! into plain `UiCommand`s in world cells. No game rules: the game says
//! where its units are (`Unit`) and decides what each command does.
//!
//! - Left click a unit selects it; a double click selects every local
//!   unit on screen; left drag a box selects the local team's units in it
//!   (Shift adds to the selection); a click on empty ground clears it.
//! - Right click gives the selection an order at that point (`Order`); the
//!   game decides whether it is a move, or clearing a pile or a crystal.
//! - Hold F and left drag: a burn line (`Burn`).
//! - Ctrl+1-9 makes the selection a group; 1-9 selects it again, and a
//!   second press within half a second centres the camera on it.
//! - The minimap: left click or drag moves the camera there; right click
//!   orders the selection there.
//! - The camera: the wheel zooms at the cursor, middle drag pans, the
//!   cursor at a screen edge scrolls, and (if `arrows_pan`) the arrow keys.
//! - Any other key comes out as `Key` with the selection and the cursor's
//!   world point, for the game to bind (Larder: A, B, T, G, Z, X, C, V).
//!
//! Only units of `team` (the local player's) can be selected, so a second
//! team or the player AI's units are seen but not commanded.

use std::time::{Duration, Instant};

use winit::keyboard::KeyCode;

use super::camera::Camera;
use super::marks::{team_colour, Marks, SELECTED, SELECTED_INK};
use super::view::minimap_world;

/// A unit as the controls see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub id: usize,
    pub team: u8,
    pub x: f32,
    pub y: f32,
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiCommand {
    /// The selection changed (the game may ignore it).
    Select(Vec<usize>),
    /// Right click: the selection's order at a world point.
    Order { units: Vec<usize>, at: (f32, f32) },
    /// F + left drag: hold the line from `from` to `to` burning.
    Burn { units: Vec<usize>, from: (f32, f32), to: (f32, f32) },
    /// Any key the controls do not use, pressed: the selection and the
    /// cursor's world point (if on the world).
    Key { code: KeyCode, units: Vec<usize>, at: Option<(f32, f32)> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// How far (screen pixels) a press must move to be a drag, and how near a
/// click must be to a unit to pick it.
pub const DRAG_PX: f32 = 4.0;
pub const PICK_PX: f32 = 10.0;
const DOUBLE: Duration = Duration::from_millis(500);

const DIGITS: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    /// Left pressed on the world at this screen point.
    Select((f32, f32)),
    /// Left pressed on the minimap.
    Minimap,
    /// Middle pressed: the last screen point.
    Pan((f32, f32)),
}

#[derive(Debug)]
pub struct Controls {
    pub team: u8,
    pub selected: Vec<usize>,
    /// How far apart, in selection rings, two selected units still share
    /// one ring (`ring_groups`): `RING_LINK`, or more for a squad stood
    /// wider (the squad mode's spread, 2026-11-23: a wide blob broke into a
    /// ring a soldier, a field of bubbles).
    pub ring_link: f32,
    pub groups: [Vec<usize>; 9],
    /// The cursor, in screen pixels (`None` off the window).
    pub cursor: Option<(f32, f32)>,
    pub ctrl: bool,
    pub shift: bool,
    /// F is held: a left drag is a burn line.
    pub burn: bool,
    /// Whether F + drag lays a burn line at all. Larder World turns it off:
    /// the owner removed Burn a line there (2026-11-15 19:51Z) and its F
    /// is Guard; the other windows keep it.
    pub burn_lines: bool,
    /// The arrow keys pan (off in the sandbox, whose arrows pick controls).
    pub arrows_pan: bool,
    /// Edge scrolling (off when the window is not focused).
    pub edge: bool,
    /// WASD pans as the arrows do (the window sets it while the game is
    /// paused: owner's playtest, 2026-11-14 20:12Z, "when paused wasd
    /// should let me move around the map"; unpaused, WASD stays the squad's
    /// steering and the card's letters).
    pub wasd_pan: bool,
    arrows: [bool; 4],
    /// W, A, S, D held while `wasd_pan`, in the arrows' order (left, right,
    /// up, down).
    wasd: [bool; 4],
    drag: Option<Drag>,
    last_group: Option<(usize, Instant)>,
    /// The last click that picked a unit, for the double click.
    last_pick: Option<(usize, Instant)>,
}

/// W, A, S or D as an arrow's index (left, right, up, down).
pub fn wasd_index(code: KeyCode) -> Option<usize> {
    [KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyS].iter().position(|&k| k == code)
}

impl Controls {
    pub fn new(team: u8) -> Self {
        Controls { team, selected: Vec::new(), ring_link: RING_LINK, groups: Default::default(), cursor: None, ctrl: false, shift: false, burn: false, burn_lines: true, arrows_pan: true, edge: true, wasd_pan: false, arrows: [false; 4], wasd: [false; 4], drag: None, last_group: None, last_pick: None }
    }

    fn mine<'a>(&self, units: &'a [Unit]) -> impl Iterator<Item = &'a Unit> + 'a {
        let team = self.team;
        units.iter().filter(move |u| u.alive && u.team == team)
    }

    /// The local unit nearest a screen point, within `PICK_PX`.
    pub fn pick(&self, units: &[Unit], cam: &Camera, at: (f32, f32)) -> Option<usize> {
        self.mine(units)
            .map(|u| {
                let s = cam.to_screen((u.x, u.y));
                (u.id, (s.0 - at.0).hypot(s.1 - at.1))
            })
            .filter(|&(_, d)| d <= PICK_PX)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }

    /// Whether a left drag (a box or a burn line) is under way.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The middle button is dragging the camera.
    pub fn panning(&self) -> bool {
        matches!(self.drag, Some(Drag::Pan(_)))
    }

    /// A left drag on the world has moved far enough to be a box.
    pub fn boxing(&self) -> bool {
        match (self.drag, self.cursor) {
            (Some(Drag::Select(a)), Some(p)) => (p.0 - a.0).hypot(p.1 - a.1) > DRAG_PX,
            _ => false,
        }
    }

    /// Drops dead or lost units from the selection and the groups.
    pub fn prune(&mut self, units: &[Unit]) {
        let alive = |k: &usize| units.iter().any(|u| u.id == *k && u.alive);
        self.selected.retain(alive);
        for g in &mut self.groups {
            g.retain(alive);
        }
    }

    /// The cursor moved to screen point `at`.
    pub fn moved(&mut self, at: Option<(f32, f32)>, cam: &mut Camera, mm: Option<(u32, u32, u32, u32)>) {
        self.cursor = at;
        match (self.drag, at) {
            (Some(Drag::Pan(last)), Some(p)) => {
                cam.drag((p.0 - last.0, p.1 - last.1));
                self.drag = Some(Drag::Pan(p));
            }
            (Some(Drag::Minimap), Some(p)) => {
                if let Some(w) = mm.and_then(|r| minimap_world(r, (cam.world.0 as usize, cam.world.1 as usize), p)) {
                    cam.centre_on(w);
                }
            }
            _ => {}
        }
    }

    /// A mouse button. `mm` is the minimap's rectangle this frame.
    pub fn button(&mut self, b: Button, pressed: bool, units: &[Unit], cam: &mut Camera, mm: Option<(u32, u32, u32, u32)>) -> Vec<UiCommand> {
        let Some(c) = self.cursor else {
            if !pressed {
                self.drag = None;
            }
            return Vec::new();
        };
        let world = (cam.world.0 as usize, cam.world.1 as usize);
        let on_map = mm.and_then(|r| minimap_world(r, world, c));
        let mut out = Vec::new();
        match (b, pressed) {
            (Button::Middle, true) => self.drag = Some(Drag::Pan(c)),
            (Button::Middle, false) => self.drag = None,
            (Button::Left, true) => {
                if let Some(w) = on_map {
                    cam.centre_on(w);
                    self.drag = Some(Drag::Minimap);
                } else {
                    self.drag = Some(Drag::Select(c));
                }
            }
            (Button::Left, false) => {
                if let Some(Drag::Select(from)) = self.drag {
                    let far = (c.0 - from.0).hypot(c.1 - from.1) > DRAG_PX;
                    let (a, z) = (cam.to_world(from), cam.to_world(c));
                    if self.burn && far {
                        if !self.selected.is_empty() {
                            out.push(UiCommand::Burn { units: self.selected.clone(), from: a, to: z });
                        }
                    } else {
                        let picked: Vec<usize> = if far {
                            let (x0, x1, y0, y1) = (a.0.min(z.0), a.0.max(z.0), a.1.min(z.1), a.1.max(z.1));
                            self.mine(units).filter(|u| u.x >= x0 && u.x <= x1 && u.y >= y0 && u.y <= y1).map(|u| u.id).collect()
                        } else {
                            let k = self.pick(units, cam, c);
                            let double = k.is_some() && self.last_pick.is_some_and(|(q, t)| Some(q) == k && t.elapsed() < DOUBLE);
                            self.last_pick = if double { None } else { k.map(|k| (k, Instant::now())) };
                            if double {
                                // Every local unit on screen.
                                self.mine(units)
                                    .filter(|u| {
                                        let s = cam.to_screen((u.x, u.y));
                                        s.0 >= 0.0 && s.1 >= 0.0 && s.0 < cam.screen.0 && s.1 < cam.screen.1
                                    })
                                    .map(|u| u.id)
                                    .collect()
                            } else {
                                k.into_iter().collect()
                            }
                        };
                        if self.shift {
                            for k in picked {
                                if !self.selected.contains(&k) {
                                    self.selected.push(k);
                                }
                            }
                        } else {
                            self.selected = picked;
                        }
                        out.push(UiCommand::Select(self.selected.clone()));
                    }
                }
                self.drag = None;
            }
            (Button::Right, true) => {
                let at = on_map.or_else(|| cam.world_at(c));
                if let (Some(at), false) = (at, self.selected.is_empty()) {
                    out.push(UiCommand::Order { units: self.selected.clone(), at });
                }
            }
            (Button::Right, false) => {}
        }
        out
    }

    /// The wheel: `notches` up (in) or down (out).
    pub fn wheel(&mut self, notches: i32, cam: &mut Camera) {
        if let Some(c) = self.cursor {
            cam.wheel(notches, c);
        }
    }

    /// A key. Returns what it gave the game; keys the controls use (F,
    /// Ctrl, Shift, digits, arrows when they pan) give nothing.
    pub fn key(&mut self, code: KeyCode, pressed: bool, repeat: bool, units: &[Unit], cam: &mut Camera) -> Vec<UiCommand> {
        match code {
            KeyCode::KeyF if self.burn_lines => {
                self.burn = pressed;
                return Vec::new();
            }
            KeyCode::ControlLeft | KeyCode::ControlRight => {
                self.ctrl = pressed;
                return Vec::new();
            }
            KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                self.shift = pressed;
                return Vec::new();
            }
            _ => {}
        }
        let arrow = [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown].iter().position(|&k| k == code);
        if let (Some(a), true) = (arrow, self.arrows_pan) {
            self.arrows[a] = pressed;
            return Vec::new();
        }
        if let (Some(a), true) = (wasd_index(code), self.wasd_pan) {
            self.wasd[a] = pressed;
            return Vec::new();
        }
        if !pressed || repeat {
            return Vec::new();
        }
        if let Some(g) = DIGITS.iter().position(|&d| d == code) {
            if self.ctrl {
                self.groups[g] = self.selected.clone();
                return Vec::new();
            }
            self.selected = self.groups[g].iter().copied().filter(|k| self.mine(units).any(|u| u.id == *k)).collect();
            let again = self.last_group.is_some_and(|(h, t)| h == g && t.elapsed() < DOUBLE);
            if again {
                let at: Vec<(f32, f32)> = self.selected.iter().filter_map(|k| units.iter().find(|u| u.id == *k)).map(|u| (u.x, u.y)).collect();
                if !at.is_empty() {
                    let n = at.len() as f32;
                    cam.centre_on((at.iter().map(|p| p.0).sum::<f32>() / n, at.iter().map(|p| p.1).sum::<f32>() / n));
                }
            }
            self.last_group = Some((g, Instant::now()));
            return vec![UiCommand::Select(self.selected.clone())];
        }
        let at = self.cursor.and_then(|c| cam.world_at(c));
        vec![UiCommand::Key { code, units: self.selected.clone(), at }]
    }

    /// The window lost focus: nothing stays held.
    pub fn unfocus(&mut self) {
        (self.ctrl, self.shift, self.burn, self.arrows, self.wasd, self.drag) = (false, false, false, [false; 4], [false; 4], None);
    }

    /// Once a frame: the edge scroll and the arrow keys over `dt` seconds.
    pub fn update(&mut self, cam: &mut Camera, dt: f32) {
        let dt = dt.min(0.1);
        if let (Some(c), true, None) = (self.cursor, self.edge, self.drag) {
            cam.edge_scroll(c, dt);
        }
        let step = super::camera::PAN_SPEED * dt;
        if !self.wasd_pan {
            // Unpaused with a key still down: WASD is the game's again.
            self.wasd = [false; 4];
        }
        let held: [bool; 4] = std::array::from_fn(|i| self.arrows[i] || self.wasd[i]);
        let d = ((held[1] as i32 - held[0] as i32) as f32 * step, (held[3] as i32 - held[2] as i32) as f32 * step);
        if d != (0.0, 0.0) {
            cam.pan(d);
        }
    }

    /// The marks the controls own: a ring round each selected unit (`r`
    /// world cells, the units' size, so the ring clears the disc at any
    /// zoom) and the drag box or burn line under way. The game draws the
    /// units; push these after them, so they draw on top.
    pub fn marks(&self, units: &[Unit], cam: &Camera, r: f32, out: &mut Marks) {
        // Just clear of the figure's body (0.8 of its radius in sprite A),
        // thin, so the soldier inside stays the thing you see.
        let ring = (r * cam.zoom * 0.95).max(2.0) + 2.0;
        let at: Vec<(f32, f32)> = units.iter().filter(|u| u.alive && self.selected.contains(&u.id)).map(|u| (u.x, u.y)).collect();
        for o in outline_groups(&at, ring / cam.zoom.max(1e-6), self.ring_link) {
            o.selected(cam.zoom, out);
        }
        if let (Some(Drag::Select(from)), Some(c)) = (self.drag, self.cursor) {
            if (c.0 - from.0).hypot(c.1 - from.1) > DRAG_PX {
                let (a, z) = (cam.to_world(from), cam.to_world(c));
                if self.burn {
                    out.line(a, z, 4.0, [255, 120, 40, 255]);
                } else {
                    out.frame(a, z, SELECTED);
                }
            }
        }
    }
}

/// The selection rings for units at `at` (world points), each ring
/// `ring` world units out: units whose rings overlap share one ring round
/// the whole group (art direction, 2026-11-14: in a tight knot at zoom 6
/// a ring per soldier tangled into a mesh that hid the figures). Returns
/// (centre, radius) in world units; a lone unit keeps its own ring.
/// Groups join through any overlapping pair (union-find, O(n²): 780 pairs
/// at 40 units), or any pair closer than `RING_LINK` rings centre to
/// centre: a big squad stands a little over two rings apart, so until the
/// play-zoom pass (11-20; 51 soldiers on planet 3 at zoom 6) every one
/// kept its own ring, a field of bubbles over the fight.
pub const RING_LINK: f32 = 3.5;

pub fn ring_groups(at: &[(f32, f32)], ring: f32, link: f32) -> Vec<((f32, f32), f32)> {
    let n = at.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for i in 0..n {
        for j in i + 1..n {
            if (at[i].0 - at[j].0).hypot(at[i].1 - at[j].1) < link * ring {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a.max(b)] = a.min(b);
            }
        }
    }
    let mut out = Vec::new();
    for g in 0..n {
        if root(&mut parent, g) != g {
            continue;
        }
        let members: Vec<(f32, f32)> = (0..n).filter(|&i| root(&mut parent, i) == g).map(|i| at[i]).collect();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &members {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let c = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let far = members.iter().map(|p| (p.0 - c.0).hypot(p.1 - c.1)).fold(0.0f32, f32::max);
        out.push((c, far + ring));
    }
    // Group rings that still overlap become one ring round both (polish
    // review 11-23, finding 5: a spread squad drew two or more rings
    // crossing each other), until none do.
    let mut merged = true;
    while merged {
        merged = false;
        'pairs: for i in 0..out.len() {
            for j in i + 1..out.len() {
                let ((a, ra), (b, rb)) = (out[i], out[j]);
                let d = (b.0 - a.0).hypot(b.1 - a.1);
                if d < ra + rb {
                    out[i] = enclose((a, ra), (b, rb), d);
                    out.swap_remove(j);
                    merged = true;
                    break 'pairs;
                }
            }
        }
    }
    out
}

/// A selection outline: a capsule `r` world units round the segment `a`
/// to `b`, or a ring when they are one point (`outline_groups`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub a: (f32, f32),
    pub b: (f32, f32),
    pub r: f32,
}

/// Segments a semicircle of an outline is drawn in.
const OUTLINE_ARC: usize = 12;

impl Outline {
    /// Its length end to end of the middle segment.
    pub fn length(&self) -> f32 {
        (self.b.0 - self.a.0).hypot(self.b.1 - self.a.1)
    }

    /// How far `p` is outside it (negative inside).
    pub fn outside(&self, p: (f32, f32)) -> f32 {
        seg_point(self.a, self.b, p) - self.r
    }

    /// Drawn as a selection (`Marks::selected`: a cream line on a dark one
    /// just inside), at `zoom` pixels a world unit.
    pub fn selected(&self, zoom: f32, out: &mut Marks) {
        if self.length() < 1e-4 {
            out.selected(self.a, self.r * zoom);
            return;
        }
        let z = zoom.max(1e-6);
        self.stroke(self.r - 1.0 / z, zoom, 1, SELECTED_INK, out);
        self.stroke(self.r, zoom, 1, SELECTED, out);
    }

    /// Its line at `r` world units out, `wide` pixels across at `zoom`:
    /// two straight sides and a half circle each end, as short lines.
    pub fn stroke(&self, r: f32, zoom: f32, wide: u32, colour: [u8; 4], out: &mut Marks) {
        let len = self.length();
        if len < 1e-4 {
            out.ring_thin(self.a, r * zoom, wide as f32, colour);
            return;
        }
        let u = ((self.b.0 - self.a.0) / len, (self.b.1 - self.a.1) / len);
        let n = (-u.1, u.0);
        let at = |c: (f32, f32), t: f32| {
            // Round the end from +n through the way out (+u at b, -u at a).
            (c.0 + r * (n.0 * t.cos() + u.0 * t.sin()), c.1 + r * (n.1 * t.cos() + u.1 * t.sin()))
        };
        let mut path = Vec::with_capacity(2 * OUTLINE_ARC + 3);
        for k in 0..=OUTLINE_ARC {
            path.push(at(self.b, std::f32::consts::PI * k as f32 / OUTLINE_ARC as f32));
        }
        for k in 0..=OUTLINE_ARC {
            path.push(at(self.a, std::f32::consts::PI * (1.0 + k as f32 / OUTLINE_ARC as f32)));
        }
        path.push(path[0]);
        for w in path.windows(2) {
            if wide <= 1 {
                out.line(w[0], w[1], 0.0, colour);
            } else {
                out.stroke(w[0], w[1], wide, colour);
            }
        }
    }
}

/// How far `p` is from the segment `a` to `b`.
fn seg_point(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// How far apart two segments are (0 if they cross).
fn seg_seg(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> f32 {
    let cross = |o: (f32, f32), p: (f32, f32), q: (f32, f32)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
    let (d1, d2, d3, d4) = (cross(a, b, c), cross(a, b, d), cross(c, d, a), cross(c, d, b));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    seg_point(a, b, c).min(seg_point(a, b, d)).min(seg_point(c, d, a)).min(seg_point(c, d, b))
}

/// The outline round points `at` with `ring` world units to spare: the
/// smaller of the ring round them all (`ring_groups`) and a capsule along
/// their long axis, so a line of soldiers gets a slim outline, not a
/// circle as wide as it is long round a lot of empty ground (review
/// 2026-11-30, the owner's card "Everything").
fn fit_outline(at: &[(f32, f32)], ring: f32) -> Outline {
    let n = at.len().max(1) as f32;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in at {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let c = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let far = at.iter().map(|p| (p.0 - c.0).hypot(p.1 - c.1)).fold(0.0f32, f32::max);
    let round = Outline { a: c, b: c, r: far + ring };
    if at.len() < 2 {
        return round;
    }
    // The long axis: the points' spread's main direction.
    let m = (at.iter().map(|p| p.0).sum::<f32>() / n, at.iter().map(|p| p.1).sum::<f32>() / n);
    let (mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0);
    for p in at {
        let (dx, dy) = (p.0 - m.0, p.1 - m.1);
        (xx, yy, xy) = (xx + dx * dx, yy + dy * dy, xy + dx * dy);
    }
    let th = 0.5 * (2.0 * xy).atan2(xx - yy);
    let u = (th.cos(), th.sin());
    let v = (-u.1, u.0);
    let ts: Vec<(f32, f32)> = at.iter().map(|p| ((p.0 - m.0) * u.0 + (p.1 - m.1) * u.1, (p.0 - m.0) * v.0 + (p.1 - m.1) * v.1)).collect();
    let (s0, s1) = ts.iter().fold((f32::MAX, f32::MIN), |(a, b), t| (a.min(t.1), b.max(t.1)));
    let (mid, w) = ((s0 + s1) / 2.0, (s1 - s0) / 2.0);
    // The segment's ends as far in as every point allows: each lies
    // within `w` of it.
    let reach = |s: f32| (w * w - (s - mid) * (s - mid)).max(0.0).sqrt();
    let t0 = ts.iter().map(|t| t.0 + reach(t.1)).fold(f32::MAX, f32::min);
    let t1 = ts.iter().map(|t| t.0 - reach(t.1)).fold(f32::MIN, f32::max);
    if t1 <= t0 {
        return round;
    }
    let r = w + ring;
    let base = (m.0 + v.0 * mid, m.1 + v.1 * mid);
    let pill = Outline { a: (base.0 + u.0 * t0, base.1 + u.1 * t0), b: (base.0 + u.0 * t1, base.1 + u.1 * t1), r };
    let area = |o: &Outline| std::f32::consts::PI * o.r * o.r + 2.0 * o.r * o.length();
    if area(&pill) < area(&round) {
        pill
    } else {
        round
    }
}

/// The selection outlines for units at `at`: grouped as `ring_groups`
/// groups them, each group's the slimmer of a ring and a capsule
/// (`fit_outline`), and groups whose outlines still cross joined into one
/// until none do (art direction rule 6: outlines never cross).
pub fn outline_groups(at: &[(f32, f32)], ring: f32, link: f32) -> Vec<Outline> {
    let n = at.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for i in 0..n {
        for j in i + 1..n {
            if (at[i].0 - at[j].0).hypot(at[i].1 - at[j].1) < link * ring {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a.max(b)] = a.min(b);
            }
        }
    }
    let mut groups: Vec<Vec<(f32, f32)>> = Vec::new();
    for g in 0..n {
        if root(&mut parent, g) == g {
            groups.push((0..n).filter(|&i| root(&mut parent, i) == g).map(|i| at[i]).collect());
        }
    }
    let mut out: Vec<Outline> = groups.iter().map(|g| fit_outline(g, ring)).collect();
    'again: loop {
        for i in 0..out.len() {
            for j in i + 1..out.len() {
                let (a, b) = (out[i], out[j]);
                if seg_seg(a.a, a.b, b.a, b.b) < a.r + b.r {
                    let moved = groups.swap_remove(j);
                    out.swap_remove(j);
                    groups[i].extend(moved);
                    out[i] = fit_outline(&groups[i], ring);
                    continue 'again;
                }
            }
        }
        break;
    }
    out
}

/// The smallest circle round two circles `d` apart.
fn enclose((a, ra): ((f32, f32), f32), (b, rb): ((f32, f32), f32), d: f32) -> ((f32, f32), f32) {
    if d + rb <= ra {
        return (a, ra);
    }
    if d + ra <= rb {
        return (b, rb);
    }
    let r = 0.5 * (d + ra + rb);
    let t = (r - ra) / d.max(1e-6);
    ((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), r)
}

/// A unit's usual marks: a disc in its team's colour (`r` world cells, on
/// the minimap too) and a health bar `hp` full just under it at `zoom`.
pub fn unit_marks(u: &Unit, r: f32, hp: f32, zoom: f32, out: &mut Marks) {
    if !u.alive {
        out.disc((u.x, u.y), r, [120, 30, 30, 255], false);
        return;
    }
    out.disc((u.x, u.y), r, team_colour(u.team), true);
    out.bar((u.x, u.y), (r * zoom).max(2.0) + 5.0, (7.0, 1.0), hp, [90, 220, 110, 255], [70, 30, 30, 255]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_selection_rings_share_one_ring() {
        // Two units far apart, three in a knot: a ring each for the two,
        // one round the knot.
        let at = [(0.0, 0.0), (20.0, 0.0), (40.0, 40.0), (41.0, 40.0), (40.0, 41.5)];
        let g = ring_groups(&at, 2.0, RING_LINK);
        assert_eq!(g.len(), 3, "{g:?}");
        let knot = g.iter().find(|(c, _)| c.0 > 30.0).unwrap();
        for p in &at[2..] {
            assert!((p.0 - knot.0 .0).hypot(p.1 - knot.0 .1) + 2.0 <= knot.1 + 1e-4, "the group ring holds every member's ring");
        }
        assert!(g.iter().any(|&(c, r)| c == (0.0, 0.0) && r == 2.0), "a lone unit keeps its own ring");
        assert!(ring_groups(&[], 2.0, RING_LINK).is_empty());
    }

    #[test]
    fn rings_that_overlap_become_one() {
        // Two knots just out of link reach whose group rings still cross:
        // one ring round both, holding every member's ring.
        let at = [(0.0, 0.0), (1.0, 0.0), (4.5, 0.0), (5.5, 0.0)];
        let g = ring_groups(&at, 2.0, 1.5);
        assert_eq!(g.len(), 1, "{g:?}");
        let (c, r) = g[0];
        for p in at {
            assert!((p.0 - c.0).hypot(p.1 - c.1) + 2.0 <= r + 1e-3);
        }
        // Far apart, two rings.
        assert_eq!(ring_groups(&[(0.0, 0.0), (20.0, 0.0)], 2.0, 1.5).len(), 2);
    }

    #[test]
    fn a_big_squad_in_open_order_has_one_ring() {
        // Fifty soldiers 2.3 rings apart (a big squad at zoom 6): one
        // ring round them all, not fifty.
        let at: Vec<(f32, f32)> = (0..50).map(|k| ((k % 10) as f32 * 4.6, (k / 10) as f32 * 4.6)).collect();
        assert_eq!(ring_groups(&at, 2.0, RING_LINK).len(), 1);
    }

    #[test]
    fn a_line_has_a_slim_outline_and_a_knot_a_ring() {
        // Twelve abreast, 4 apart, two rings to spare: a capsule along
        // them, about as thick as a soldier's ring, round every one.
        let line: Vec<(f32, f32)> = (0..12).map(|k| (k as f32 * 4.0 * 0.6, k as f32 * 4.0 * 0.8)).collect();
        let o = outline_groups(&line, 2.0, RING_LINK);
        assert_eq!(o.len(), 1, "{o:?}");
        let o = o[0];
        assert!(o.r < 2.5 && o.length() > 40.0, "slim: {o:?}");
        for &p in &line {
            assert!(o.outside(p) <= -2.0 + 1e-3, "{p:?} inside with its ring: {o:?}");
        }
        // Two ranks of 8: still a capsule, a rank's width thicker.
        let two: Vec<(f32, f32)> = (0..16).map(|k| ((k % 8) as f32 * 4.0, (k / 8) as f32 * 4.0)).collect();
        let o = outline_groups(&two, 2.0, RING_LINK)[0];
        assert!(o.length() > 20.0 && o.r < 5.0, "{o:?}");
        for &p in &two {
            assert!(o.outside(p) <= -2.0 + 1e-3);
        }
        // A round knot: a ring.
        let knot: Vec<(f32, f32)> = (0..12).map(|k| (k as f32 * std::f32::consts::FRAC_PI_6).sin_cos()).map(|(s, c)| (6.0 * c, 6.0 * s)).collect();
        let o = outline_groups(&knot, 2.0, RING_LINK)[0];
        assert!(o.length() < 1e-3, "{o:?}");
        // Two lines too far apart to link but whose outlines would cross:
        // one outline round both. Far apart: two.
        let lines = |dy: f32| -> Vec<(f32, f32)> { (0..20).map(|k| ((k % 10) as f32 * 0.8, (k / 10) as f32 * dy)).collect() };
        assert_eq!(outline_groups(&lines(3.0), 2.0, 0.5).len(), 1);
        assert_eq!(outline_groups(&lines(5.0), 2.0, 0.5).len(), 2);
    }

    fn squad() -> Vec<Unit> {
        let mut v: Vec<Unit> = (0..5).map(|k| Unit { id: k, team: 0, x: 100.0 + 20.0 * k as f32, y: 100.0, alive: true }).collect();
        v.push(Unit { id: 5, team: 1, x: 120.0, y: 110.0, alive: true });
        v.push(Unit { id: 6, team: 0, x: 140.0, y: 105.0, alive: false });
        v
    }

    fn cam() -> Camera {
        let mut c = Camera::new((2048, 1280), (1280, 800));
        c.zoom_to(2.0, (0.0, 0.0));
        c.x = 50.0;
        c.y = 50.0;
        c
    }

    fn click(k: &mut Controls, b: Button, at: (f32, f32), units: &[Unit], c: &mut Camera) -> Vec<UiCommand> {
        k.moved(Some(at), c, None);
        let mut out = k.button(b, true, units, c, None);
        out.extend(k.button(b, false, units, c, None));
        out
    }

    fn drag(k: &mut Controls, from: (f32, f32), to: (f32, f32), units: &[Unit], c: &mut Camera) -> Vec<UiCommand> {
        k.moved(Some(from), c, None);
        let mut out = k.button(Button::Left, true, units, c, None);
        k.moved(Some(to), c, None);
        out.extend(k.button(Button::Left, false, units, c, None));
        out
    }

    #[test]
    fn a_box_in_world_cells_selects_only_the_local_teams_living_units() {
        let (u, mut c, mut k) = (squad(), cam(), Controls::new(0));
        // World (90..150, 90..115) at zoom 2 from (50, 50): screen (80..200, 80..130).
        let out = drag(&mut k, (80.0, 80.0), (200.0, 130.0), &u, &mut c);
        assert_eq!(out, vec![UiCommand::Select(vec![0, 1, 2])]);
        // Shift adds, a click on empty ground clears.
        k.shift = true;
        let s = c.to_screen((180.0, 100.0));
        click(&mut k, Button::Left, s, &u, &mut c);
        assert_eq!(k.selected, vec![0, 1, 2, 4]);
        k.shift = false;
        click(&mut k, Button::Left, (900.0, 700.0), &u, &mut c);
        assert!(k.selected.is_empty());
    }

    #[test]
    fn a_click_picks_within_pixels_at_any_zoom() {
        let (u, mut c, mut k) = (squad(), cam(), Controls::new(0));
        for zoom in [0.75, 1.0, 4.0] {
            c.zoom_to(zoom, (0.0, 0.0));
            c.centre_on((140.0, 100.0));
            let s = c.to_screen((140.0, 100.0));
            k.last_pick = None;
            click(&mut k, Button::Left, (s.0 + 6.0, s.1 - 5.0), &u, &mut c);
            assert_eq!(k.selected, vec![2], "zoom {zoom}");
        }
        // A second click on the same unit soon after: all of ours on screen.
        let s = c.to_screen((140.0, 100.0));
        click(&mut k, Button::Left, s, &u, &mut c);
        let mut on: Vec<usize> = u.iter().filter(|q| q.alive && q.team == 0).filter(|q| {
            let p = c.to_screen((q.x, q.y));
            p.0 >= 0.0 && p.1 >= 0.0 && p.0 < c.screen.0 && p.1 < c.screen.1
        }).map(|q| q.id).collect();
        on.sort();
        let mut got = k.selected.clone();
        got.sort();
        assert!(got.len() > 1 && got == on, "{got:?} against {on:?}");
        k.last_pick = None;
        // The other team's unit cannot be picked.
        let s = c.to_screen((120.0, 110.0));
        click(&mut k, Button::Left, s, &u, &mut c);
        assert!(k.selected.is_empty());
    }

    #[test]
    fn right_click_orders_at_the_world_point_and_f_drag_burns() {
        let (u, mut c, mut k) = (squad(), cam(), Controls::new(0));
        k.selected = vec![1, 3];
        let out = click(&mut k, Button::Right, (300.0, 200.0), &u, &mut c);
        assert_eq!(out, vec![UiCommand::Order { units: vec![1, 3], at: (200.0, 150.0) }]);
        k.key(KeyCode::KeyF, true, false, &u, &mut c);
        let out = drag(&mut k, (100.0, 100.0), (300.0, 100.0), &u, &mut c);
        assert_eq!(out, vec![UiCommand::Burn { units: vec![1, 3], from: (100.0, 100.0), to: (200.0, 100.0) }]);
    }

    #[test]
    fn groups_keep_their_units_and_other_keys_go_to_the_game() {
        // Far from the world's corner, so centring the camera needs no clamp.
        let u: Vec<Unit> = squad().into_iter().map(|u| Unit { x: u.x + 500.0, y: u.y + 500.0, ..u }).collect();
        let (mut c, mut k) = (cam(), Controls::new(0));
        k.selected = vec![0, 4];
        k.key(KeyCode::ControlLeft, true, false, &u, &mut c);
        k.key(KeyCode::Digit3, true, false, &u, &mut c);
        k.key(KeyCode::ControlLeft, false, false, &u, &mut c);
        k.selected.clear();
        assert_eq!(k.key(KeyCode::Digit3, true, false, &u, &mut c), vec![UiCommand::Select(vec![0, 4])]);
        // The second press centres the camera on the group.
        k.key(KeyCode::Digit3, true, false, &u, &mut c);
        let m = c.centre();
        assert!((m.0 - 640.0).abs() < 1e-3 && (m.1 - 600.0).abs() < 1e-3, "{m:?}");
        k.moved(Some((0.0, 0.0)), &mut c, None);
        let out = k.key(KeyCode::KeyA, true, false, &u, &mut c);
        assert!(matches!(&out[..], [UiCommand::Key { code: KeyCode::KeyA, units, at: Some(_) }] if units == &vec![0, 4]));
        // A held key's repeats give nothing.
        assert!(k.key(KeyCode::KeyA, true, true, &u, &mut c).is_empty());
    }

    #[test]
    fn wasd_pans_only_while_set_and_lets_go_when_cleared() {
        let u: Vec<Unit> = squad().into_iter().map(|u| Unit { x: u.x + 500.0, y: u.y + 500.0, ..u }).collect();
        let (mut c, mut k) = (cam(), Controls::new(0));
        c.centre_on((800.0, 600.0));
        // Unset (unpaused): D is the game's key, and the camera stays.
        let m = c.centre();
        assert!(matches!(&k.key(KeyCode::KeyD, true, false, &u, &mut c)[..], [UiCommand::Key { code: KeyCode::KeyD, .. }]));
        k.update(&mut c, 0.1);
        assert_eq!(c.centre(), m);
        k.key(KeyCode::KeyD, false, false, &u, &mut c);
        // Set (paused): D pans right and W up, as the arrows do.
        k.wasd_pan = true;
        assert!(k.key(KeyCode::KeyD, true, false, &u, &mut c).is_empty());
        assert!(k.key(KeyCode::KeyW, true, false, &u, &mut c).is_empty());
        k.update(&mut c, 0.1);
        let p = c.centre();
        assert!(p.0 > m.0 + 1.0 && p.1 < m.1 - 1.0, "{m:?} -> {p:?}");
        // Unpaused with the keys still down: the pan stops.
        k.wasd_pan = false;
        k.update(&mut c, 0.1);
        assert_eq!(c.centre(), p);
    }

    #[test]
    fn the_minimap_moves_the_camera_and_takes_orders() {
        let (u, mut c, mut k) = (squad(), cam(), Controls::new(0));
        let mm = Some((1000, 600, 256, 160));
        k.moved(Some((1128.0, 680.0)), &mut c, mm);
        k.button(Button::Left, true, &u, &mut c, mm);
        let m = c.centre();
        assert!((m.0 - 1024.0).abs() < 1.0 && (m.1 - 640.0).abs() < 1.0, "{m:?}");
        k.button(Button::Left, false, &u, &mut c, mm);
        assert!(k.selected.is_empty(), "a minimap click selects nothing");
        k.selected = vec![2];
        let out = k.button(Button::Right, true, &u, &mut c, mm);
        assert_eq!(out, vec![UiCommand::Order { units: vec![2], at: (1024.0, 640.0) }]);
    }

    #[test]
    fn middle_drag_pans_and_dead_units_leave_the_groups() {
        let (mut u, mut c, mut k) = (squad(), cam(), Controls::new(0));
        let before = (c.x, c.y);
        k.moved(Some((500.0, 500.0)), &mut c, None);
        k.button(Button::Middle, true, &u, &mut c, None);
        k.moved(Some((480.0, 490.0)), &mut c, None);
        k.button(Button::Middle, false, &u, &mut c, None);
        assert!((c.x - before.0 - 10.0).abs() < 1e-3 && (c.y - before.1 - 5.0).abs() < 1e-3);
        k.selected = vec![0, 1];
        k.groups[0] = vec![0, 1];
        u[1].alive = false;
        k.prune(&u);
        assert_eq!((k.selected.clone(), k.groups[0].clone()), (vec![0], vec![0]));
    }
}
