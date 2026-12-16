//! **The squad mode's input** (`mode=squads`; `larder_world::squads`,
//! owner 2026-11-14 04:08-04:49Z, built as a separate mode so the RTS
//! round plays as before). The controlled squad is the one you play:
//!
//! - **WASD** steers it; the camera follows it while you do. Pan away
//!   freely (middle drag, arrows; WASD while paused); **Space** brings the
//!   camera back, and while it follows looks at the newest alert's place
//!   (2026-11-21).
//! - **Hold the left button**: every soldier in it fires at the cursor on
//!   the same beat. It faces the cursor.
//! - **Right click** sends it there as a squad, as the button comes up;
//!   **held**, its formation shows there, and a drag spreads it out or
//!   closes it in and turns it round the point (`MoveDrag`, 2026-11-28);
//!   on a crystal it stands by
//!   and guards it (a slow income while no slime is on it, for as long as
//!   it holds), **Ctrl + right click** drains it (fast, until it is gone
//!   for both sides). No larder in this mode (`Rules::larder`).
//!   On a half-built building it goes back to raising it (`resume`; no
//!   new placement, nothing paid again).
//! - **1-9** or **Ctrl + wheel** switch squads; the wheel zooms, about
//!   the squad while the camera follows it.
//! - **Y** splits it; the half nearer the cursor becomes a new squad and
//!   you control that one. Held, the wheel picks how many go (1, 2, a
//!   quarter, the half, three quarters; owner 2026-11-28), the ones that
//!   would go are ringed, and letting go of Y splits. **Shift + drag** a box pulls the soldiers in it
//!   out into a squad of their own. **J** joins the nearest squad within
//!   reach into it.
//! - **Drag a box** (with none controlled; **Ctrl + drag** with one): every
//!   squad in it is commanded as one, as a link is (`Cmd::Band`, owner
//!   2026-11-21 06:53Z); **Ctrl + click** a squad takes it alone.
//! - **T** opens the card's Formation page: blob, spread, line, wedge,
//!   column, ring (a squad key that cycled them until 2026-11-21).
//! - **Esc** on a card page goes back to the main card; else it lets go
//!   of the squad (and the panel's Let go button): nothing is
//!   controlled, every squad keeps its last orders, fires at slime in reach
//!   and guards on its own ("auto" on its tile and over it), and WASD pans
//!   the camera. A number, a tile, a click on a squad or Space takes command
//!   again; a second Esc opens the menu (owner 2026-11-15 02:58Z: "a way to
//!   deselect so that you're not actually controlling any specific squad").
//! - The command card works as in the RTS round, for the squad, with its
//!   letters moved off WASD (`squad_card_key`).
//!
//! **Keys, after the owner's playtest (2026-11-14 08:01Z).** WASD and
//! Space come before the card; every other key goes to the card first, so
//! its letters do what the card says on every page. Before, every squad key
//! came first: G merged instead of harvesting, X split instead of
//! defending, T on the build page cycled the formation instead of placing
//! a turret, and the wheel switched squads, so there was no zoom without
//! Ctrl ("the shortcuts for harvesting ... doesn't work", "I cannot zoom
//! in anymore"). The owner had not yet learned the squad's letters (08:19Z:
//! "how do you split the squad?"), so split and merge moved to Y and J and
//! the card's G and X stayed.
//!
//! Every action is a `Cmd`, so a squad round replays like any other.

use super::*;
use slime_mould::mould::larder_world::{arc_fit, bow_bend, Formation, Lay, MapBuild, ARC_BEND_MOST, NO_LINK, SPREADS, SPREAD_NAMES, SQUADS_MAX, STEER_FACE_AIM};
use slime_mould::world::ui::{SquadPanel, SquadRow};
use slime_mould::world::ui::key_name;

/// Squads overlap (and so can combine, `MERGE`) when their middles are no
/// further apart than their two spreads and this many dish cells (owner
/// 2026-11-14 15:06Z: combine "should only appear when squads overlap";
/// before, any squad within 24 cells of yours could be combined).
const OVERLAP_GAP: f32 = 4.0;

/// The squads overlapping squad `q` (`OVERLAP_GAP`), nearest first.
pub(super) fn overlapping(g: &Game<GpuWorld>, q: usize) -> Vec<usize> {
    let spread = |r: usize| {
        let m = g.middle(r)?;
        Some((m, g.members(r).iter().map(|&k| (g.soldiers[k].x - m.0).hypot(g.soldiers[k].y - m.1)).fold(0.0, f32::max)))
    };
    let Some((m, a)) = spread(q) else { return Vec::new() };
    let mut near: Vec<(usize, f32)> = g
        .live_squads()
        .into_iter()
        .filter(|&r| r != q)
        .filter_map(|r| spread(r).map(|(c, b)| (r, (c.0 - m.0).hypot(c.1 - m.1), b)))
        .filter(|&(_, d, b)| d <= a + b + OVERLAP_GAP * g.world.scale())
        .map(|(r, d, _)| (r, d))
        .collect();
    near.sort_by(|x, y| x.1.total_cmp(&y.1));
    near.into_iter().map(|x| x.0).collect()
}

/// The squad's own keys after the card's (`App::squad_key`).
pub(super) const SPLIT: KeyCode = KeyCode::KeyY;
pub(super) const MERGE: KeyCode = KeyCode::KeyJ;
/// The card's Formation button and the Formation page's Back (2026-11-21;
/// until then T cycled blob, line, wedge, ring as a squad key).
pub(super) const FORMATION: KeyCode = KeyCode::KeyT;
/// Tighter and looser by one spread step, from any card page (owner
/// 2026-11-23 03:33Z: "more control over the spread/tightness"): the
/// brackets, as a brush's size in paint programs and in `larder-edit`.
pub(super) const TIGHTER: KeyCode = KeyCode::BracketLeft;
pub(super) const LOOSER: KeyCode = KeyCode::BracketRight;
/// Shape and spread by the steering hand (owner's card 2026-12-03 22:06Z,
/// "Add keys, keep the drag": "Should shape and spread be on keys you can
/// reach while steering?"). A tap of C is the next shape (blob, line, arc, ring;
/// Shift + C the one before); C held while the wheel rolls spreads the
/// squad out (up) or closes it in (down), `SHAPE_NOTCH` a notch, as Y held
/// with the wheel picks a split. C was the one letter by WASD the squad
/// mode's main card left free; on the Formation page it is still Line.
pub(super) const SHAPE: KeyCode = KeyCode::KeyC;
/// The spread's change a wheel notch with `SHAPE` held, as a factor.
pub(super) const SHAPE_NOTCH: f32 = 1.15;
/// The widest spread the wheel sets (a drag has no cap, 11-28 21:59Z).
pub(super) const SHAPE_WIDEST: f32 = 5.0;
/// How far the cursor turns round the steered squad before its new facing
/// is sent (`SquadInput::aim`): the cosine, about 5 degrees.
const FACE_SEND: f32 = 0.996;
/// The shapes a tap of `SHAPE` goes through, in turn (the arc after the
/// line from 2026-12-12: a line bowed is an arc, his card "Draw it").
pub(super) const SHAPES: [Formation; 4] = [Formation::Blob, Formation::Line, Formation::Arc, Formation::Ring];
/// One key to go through the squads in turn, Shift for back (owner,
/// 2026-11-19 16:55Z: "there should be a single button to cycle through
/// squads"). The key left of 1, by the squads' own number keys: Tab was
/// taken by four times faster, and every letter near WASD by the card.
pub(super) const CYCLE: KeyCode = KeyCode::Backquote;
/// The card's Heal (Card 2, 2026-11-15 19:38Z; it was the squad panel's).
/// Heal: owner 2026-11-15 07:41Z, "Healing should be a specific action".
/// Since 2026-11-21 it is on the main card's sixth column, and L heals
/// from the other pages too (`App::squad_key`), bar the build page, where
/// L is the lure's, as
/// every card key is that page's there. (The card's Lookouts, I, went
/// 2026-11-21 with the lookouts.)
pub(super) const HEAL_KEY: KeyCode = KeyCode::KeyL;
/// Repair mode, as the top bar's wrench (owner 2026-12-05 06:29Z): I, the
/// letter the lookouts left (11-21); on the build page it is still the
/// outpost's, as every card key is that page's there.
pub(super) const REPAIR_KEY: KeyCode = KeyCode::KeyI;

/// The card's letter in the squad mode, or None to leave the command off
/// the card: WASD steer, so what the RTS card has there moves (Attack-move
/// to R, which the larder's rally point leaves free, the toolkit's mine
/// and gas to R and F, the own mould's sowing to U), Stop goes (letting go
/// of WASD, or a tap of it, stops the squad), and so does the rally point
/// (no larder in this mode).
pub(super) fn squad_card_key(id: u32, key: KeyCode) -> Option<KeyCode> {
    match id {
        STOP | RALLY => None,
        ATTACK => Some(KeyCode::KeyR),
        T_MINE => Some(KeyCode::KeyR),
        T_GAS => Some(KeyCode::KeyF),
        SOW => Some(KeyCode::KeyU),
        _ => Some(key),
    }
}

/// The squad mode's rows on the key card (F1 in play, the start menu's
/// Keys page), first. A row with no words is a heading (polish review
/// finding 11, 11-24: some sixty rows in one run read as a console);
/// the groups are your squad, fighting, several squads, and the camera.
pub(super) fn squad_help() -> Vec<(String, String)> {
    let k = |c: KeyCode| key_name(c).unwrap_or_default();
    // The steering keys by the names they are pressed by now ("WASD"
    // unless moved in Options' Change keys, `world::keys`).
    let wasd = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD].map(k).concat();
    [
        ("Your squad".to_string(), String::new()),
        (wasd.clone(), "Steer your squad; the camera follows it (paused, or no squad controlled: pan the camera)".to_string()),
        ("Right click".into(), "Send it (hold to see it, drag to spread and turn it; a line or arc: drag its front, bow it to bend it, wheel to space); on a crystal, guard it".into()),
        ("Shift + right click".into(), "Queue it: the squad goes there after what it is doing".into()),
        ("Ctrl + right click".into(), "On a crystal: drain it (fast, then it is gone)".into()),
        ("Right click a half-built building".into(), "Back to building it (nothing paid again)".into()),
        // One row for the three ways to the formation (12-03: a row for C
        // on its own put the key list a page over at 200% on 720 lines).
        (format!("{}, {}, {} {}", k(FORMATION), k(SHAPE), k(TIGHTER), k(LOOSER)), format!("{0}: the Formation page. {1}: the next shape (Shift: back); hold {1} and roll the wheel, or {2} {3}: spread out or close in", k(FORMATION), k(SHAPE), k(TIGHTER), k(LOOSER))),
        // One row for heal and repair (12-05: a row of its own put the key
        // list a fourth page over at 200% on 720 lines).
        (format!("{}, {}", k(HEAL_KEY), k(REPAIR_KEY)), "Heal for food; repair mode (click hurt buildings)".into()),
        ("Esc".into(), format!("On a card page: back to the main card; else let go of the squad (every squad runs on its own and {wasd} pans); Esc again: the menu")),
        ("Fighting".to_string(), String::new()),
        ("Hold left button".into(), "Every soldier in it fires at the cursor at once".into()),
        (k(KeyCode::KeyZ), format!("Hold fire: on and off; the fire button ({}) picks defend or free fire", k(KeyCode::KeyX))),
        ("Several squads".to_string(), String::new()),
        ("Click a squad, Space".into(), "With none controlled: take command of it, or of the last one".into()),
        ("1-9, Ctrl + wheel".into(), "Take command of another squad".into()),
        (format!("{0}, Shift + {0}", k(CYCLE)), "The next squad, or the one before".into()),
        (k(SPLIT), "Split: tap for the half nearer the cursor; hold and roll the wheel for 1, 2, a quarter or three quarters, then let go".into()),
        ("Drag a box".into(), "Take command of every squad in it, as one (with a squad commanded: Ctrl + drag); click one, or its number, to take it alone".into()),
        ("Ctrl + click a squad".into(), "Take command of it, with another commanded".into()),
        ("Shift + drag".into(), "Pull the soldiers in the box out into a new squad".into()),
        (k(MERGE), "Combine: a squad overlapping yours joins it".into()),
        ("Ctrl + 1-9".into(), "Link that squad with yours while they touch (again: unlink); a link is commanded as one".into()),
        ("Camera".to_string(), String::new()),
        ("Wheel, middle drag".into(), "Zoom, pan; Space brings the camera back".into()),
        ("Space".into(), "Turn the energy shield on or off. With no shield: the camera back to your squad; while it follows, to the newest alert (a raid, landing ore), and again back".into()),
        ("Click a building".into(), "With no squad commanded: select it (its health and state; cancel, demolish, upgrade, switch)".into()),
    ]
    .into_iter()
    .collect()
}

#[derive(Default)]
pub(super) struct SquadInput {
    /// W, A, S, D held.
    pub(super) keys: [bool; 4],
    steer: (f32, f32),
    /// The left button held (firing), and the point last sent.
    firing: bool,
    fire_at: Option<(f32, f32)>,
    /// The camera follows the controlled squad.
    pub(super) follow: bool,
    /// Where the camera was put last frame, to tell a pan by the player.
    pub(super) put: Option<(f32, f32)>,
    /// The cursor's world point this frame: the aim, sent between steps
    /// (`aim`), and where the controlled squad's guns point.
    pub(super) want: Option<(f32, f32)>,
    /// No squad controlled (Esc, the panel's Let go): every squad runs on
    /// its own and WASD pans the camera. Kept apart from `Game::active`
    /// being None, which also happens when the controlled squad dies, when
    /// the next one is taken at once.
    pub(super) free: bool,
    /// The squad controlled before letting go, for Space.
    last: Option<u8>,
    /// A left drag or click picking squads is under way (`squad_box`):
    /// plain with none controlled, Ctrl with one. Shift's box splits.
    boxing: bool,
    /// Where on the screen that button went down.
    box_from: Option<(f32, f32)>,
    /// The box was dragged past a click when the button came up.
    box_far: bool,
    /// Y is held (owner 2026-11-28 03:42Z: "sometimes I want to just split
    /// off 1 or 2 or a 1/4 of the squad"): the step in `split_sizes` the
    /// wheel has picked, the half when Y went down. Letting go splits.
    split_hold: Option<usize>,
    /// C is held (`SHAPE`), and whether the wheel rolled while it was:
    /// then letting go does not change the shape.
    shape_held: bool,
    shape_wheeled: bool,
    /// The way to the cursor last sent as the commanded squad's facing
    /// (`SquadInput::aim`), while it is steered with `Rules::steer_face`
    /// on aim.
    faced: Option<(f32, f32)>,
    /// The move button held (`MoveDrag`).
    pub(super) drag: Option<MoveDrag>,
    /// The walking map to the held move's point, being built
    /// (`RoutePreview`).
    pub(super) route: Option<RoutePreview>,
    /// The last move sent's walking map, kept from the held move's
    /// (`route`) and built on each frame, paused or not, till the squad's
    /// own map serves its route (`draw.rs::order_path`). Owner 2026-12-11
    /// 23:13Z: "When you first click to move, it shows the path as the
    /// birds fly and then when the squad actually starts to move then it
    /// shows the pathfinding path. It should immediately find the
    /// pathfinding path and show that even while paused". The game builds
    /// a squad's map only as it walks, never while paused.
    pub(super) sent: Option<RoutePreview>,
    /// Held moves whose ghost has shown on this PC, read from the settings
    /// file (`HINT_KEYS`) the first time one shows: a spread drag's, then a
    /// front rank's, each its own count (review 2026-11-30: shared, three
    /// held blob moves used up the line's hint before it was ever seen).
    ghost_hints: [Option<u32>; 2],
}

/// **The way a held move will walk** (owner 2026-11-29 06:11Z: "Show the
/// route line while the button is held, not only after letting go."): a
/// walking map to the held point, built here in the window a slice a
/// frame (`ROUTE_POPS`), and drawn as a sent order's chevrons
/// (`draw.rs::order_path`, `Game::route_on`). The game builds a map only
/// for an order that has gone, and asking it for one early would change
/// the order its maps are built in, so replays. The point is fixed while
/// the button is held (a drag turns and spreads round it), so one map
/// serves the whole hold and the squads commanded with it.
pub(super) struct RoutePreview {
    /// The cell the map is to, and the point the drag holds.
    cell: usize,
    pub(super) goal: (f32, f32),
    /// The point the map being built is to: `goal` once it is done.
    want: (f32, f32),
    build: Option<MapBuild>,
    /// The distances, once built.
    pub(super) map: Vec<u32>,
}

/// `cell`, or the nearest cell to it `ok` marks open (rings outward to
/// 8 cells, `paths::GOAL_SEARCH`, the reach an order's goal looks for
/// ground), else `cell`.
fn nearest_ok(w: usize, h: usize, ok: &[bool], cell: usize) -> usize {
    if ok[cell] {
        return cell;
    }
    let (x, y) = ((cell % w) as i64, (cell / w) as i64);
    for r in 1..=8i64 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if dx.abs().max(dy.abs()) == r && nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64 && ok[ny as usize * w + nx as usize] {
                    return ny as usize * w + nx as usize;
                }
            }
        }
    }
    cell
}

/// Cells a frame the preview map takes (`MapBuild::advance`). A whole
/// 512 x 320 map is 5.3 to 6.2 ms on the cloud CPU (Engine's bench,
/// 11-21), about 35 ns a cell, so this is about 1 ms a frame there and a
/// planet's map is done in a few frames, before the ghost shows
/// (`GHOST_SECS`).
const ROUTE_POPS: usize = 32_768;

/// How many held moves show the hint under the ghost (owner 2026-11-29
/// 06:13Z, yes to a first-time hint, "drag to spread, move around to
/// turn"), and the settings key that counts them.
pub(super) const GHOST_HINTS: u32 = 3;
const HINT_KEYS: [&str; 2] = ["ghost_hints", "front_hints"];
pub(super) const GHOST_HINT: &str = "Drag to spread, move around to turn";
/// The hint for a line or an arc (`MoveDrag::end`).
pub(super) const FRONT_HINT: &str = "Drag along the front rank, bow it to bend it, wheel to space";
/// Points a front-rank drag keeps of its stroke (`MoveDrag::stroke`).
const STROKE: usize = 32;
/// The least screen pixels between two kept points of a stroke.
const STROKE_PX: f32 = 4.0;

/// **The move button held** (owner 2026-11-28 06:12Z: "if you just click
/// move that works as it does today but if you click and hold the ghost
/// the of soliders in the new location in formation show up, then you can
/// while holding the click drag the mouse to spread out or close in the
/// formation"). Held past `GHOST_SECS`, or dragged past `DRAG_PX`, the
/// formation shows where it will stand; the cursor's distance from the
/// point sets the spread and its way round the point the facing. Since
/// 21:57Z the same day the order goes when the button comes up (owner:
/// "The soldiers don't move to the new spot until you let of of the mouse.";
/// till then it went on the way down and the squad walked off mid-drag),
/// with the spread (`Cmd::Spread`) and the facing (`Cmd::FormFace`, "As
/// you move the mouse around the click spot the formation rotates") for
/// the squad and those commanded with it. A plain click sends it as it
/// comes up, as before with the squad's own spread and facing.
#[derive(Clone, Copy, Debug)]
pub(super) struct MoveDrag {
    /// The squad commanded when it went down, and the point it is sent.
    pub(super) q: u8,
    pub(super) at: (f32, f32),
    /// The order the button coming up sends (None: already sent, a film's).
    pub(super) order: Option<Order>,
    /// The facing the drag has set (the way from the point to the cursor),
    /// None till it is a drag.
    pub(super) face: Option<(f32, f32)>,
    /// Real seconds held.
    held: f32,
    /// The ghost shows.
    pub(super) shown: bool,
    /// The cursor has left the click's few pixels, so its distance sets the
    /// spread.
    dragged: bool,
    /// The spread the drag has set, 0 none.
    pub(super) sent: f32,
    /// Shift held as it went down: the button coming up queues the order
    /// (`Cmd::SquadQueue`) with the drag's spread and facing
    /// (`Cmd::QueueForm`; owner 2026-11-29 06:12Z, yes to "Shift-queued
    /// moves take a drag's spread and facing too"). Before, a queued move
    /// went on the press, with no ghost and no drag.
    pub(super) queue: bool,
    /// A line's drag along its front rank (owner 2026-11-29 21:12Z card,
    /// "Drag the front rank"): the rank's far end, the button's point its
    /// near end. Its length sets how many stand abreast, the ranks fill in
    /// behind it, facing away from the squad, and the wheel sets the
    /// spread (21:39Z: "Mouse wheel makes sense"). None till it drags, and
    /// for other shapes, which spread with the drag.
    pub(super) end: Option<(f32, f32)>,
    /// The count abreast the wheel holds while it spaces a front rank
    /// (0 none): the same rank further apart, running on past the drag's
    /// ends (review 2026-11-30: with the drag's length fixed, a wider
    /// spread stood fewer abreast and more ranks, 9 x 3 becoming 4 x 6).
    pub(super) lock: u16,
    /// The drag's length when the wheel set `lock` (fine cells): a drag
    /// lengthened or shortened by a file's gap or more after it lets go of
    /// the lock, so the length sets the count again at the wheel's spacing
    /// (owner 2026-11-30 17:01Z: "once i adjust the spacing using the
    /// scroll, the row vs column is frozen and cannot be changed").
    pub(super) lock_len: f32,
    /// The points a front-rank drag's stroke went through (fine cells,
    /// oldest first, `strokes` of them; full, every other one goes, so
    /// it keeps the whole stroke coarsely): its bow bends the rank
    /// (`MoveDrag::bow`; owner 2026-12-12 06:12Z card, "Draw it").
    pub(super) stroke: [(f32, f32); STROKE],
    pub(super) strokes: u8,
}

/// A front-rank drag resolved (`App::move_front`): each squad's part of
/// the rank, the way they face, the spread, and the whole rank's count.
#[derive(Clone, Debug)]
pub(super) struct Front {
    /// Where the commanded squad is sent.
    pub(super) at: (f32, f32),
    pub(super) face: (f32, f32),
    pub(super) x: f32,
    /// Soldiers abreast across every squad's part.
    pub(super) abreast: usize,
    /// Each squad sent, in order along the rank (owner's card 2026-11-30
    /// 03:18Z, "Everything": several lines share one dragged front).
    pub(super) parts: Vec<FrontPart>,
    /// A line, or an arc if the drag bowed (his card "Draw it",
    /// 2026-12-12): its bend, gaps at spread `x` (`Squad::arc_bend`: more
    /// than 0 a cup, less a guard, 0 a line), and the point it bends
    /// round, fine cells.
    pub(super) shape: Formation,
    pub(super) bend: f32,
    pub(super) focus: Option<(f32, f32)>,
}

/// One squad's stretch of a dragged front rank (`Front`).
#[derive(Clone, Copy, Debug)]
pub(super) struct FrontPart {
    pub(super) q: usize,
    /// Where it is sent (its anchor, half its depth behind the rank).
    pub(super) at: (f32, f32),
    /// Its stretch's middle, on the rank.
    pub(super) mid: (f32, f32),
    pub(super) per: usize,
    /// The way it faces: the front's, or, on an arc, toward its focus (a
    /// cup) or away (a guard) from its stretch's middle, so every part
    /// stands on the one curve.
    pub(super) face: (f32, f32),
}

/// How much one wheel notch widens (or, rolled back, closes) a front-rank
/// drag's spread.
const WHEEL_SPREAD: f32 = 1.15;
/// The widest spread the wheel sets (a drag of a blob has no cap; a wheel
/// with none rolled off the screen in a few notches).
const WHEEL_MOST: f32 = 6.0;

/// One ghost place: where a soldier will stand, and whether one can.
pub(super) type GhostStand = ((f32, f32), bool);

impl MoveDrag {
    /// A held move already showing its ghost, without a drag (a film's
    /// `card=ghost` step).
    pub(super) fn shown_at(q: u8, at: (f32, f32), order: Option<Order>, spread: f32, face: Option<(f32, f32)>) -> MoveDrag {
        MoveDrag { q, at, order, face, held: GHOST_SECS, shown: true, dragged: face.is_some(), sent: spread, queue: false, end: None, lock: 0, lock_len: 0.0, stroke: [(0.0, 0.0); STROKE], strokes: 0 }
    }

    /// The stroke goes through `p` (fine cells), kept if `least` or more
    /// from the last point kept.
    pub(super) fn stroke_to(&mut self, p: (f32, f32), least: f32) {
        let n = self.strokes as usize;
        if n > 0 && (p.0 - self.stroke[n - 1].0).hypot(p.1 - self.stroke[n - 1].1) < least {
            return;
        }
        let n = if n >= STROKE {
            for i in 0..STROKE / 2 {
                self.stroke[i] = self.stroke[2 * i + 1];
            }
            STROKE / 2
        } else {
            n
        };
        self.stroke[n] = p;
        self.strokes = (n + 1) as u8;
    }

    /// The point of the stroke furthest off the straight way from the
    /// button's point to `end`, either side: where it bowed most.
    pub(super) fn bow(&self, end: (f32, f32)) -> Option<(f32, f32)> {
        let (dx, dy) = (end.0 - self.at.0, end.1 - self.at.1);
        let len = dx.hypot(dy);
        if len < 1e-3 {
            return None;
        }
        let off = |p: &(f32, f32)| (((p.0 - self.at.0) * dy - (p.1 - self.at.1) * dx) / len).abs();
        self.stroke[..self.strokes as usize].iter().copied().max_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// The button went down sending squad `q` on order `o` at `at`.
    fn down(q: u8, at: (f32, f32), o: Order, queue: bool) -> MoveDrag {
        MoveDrag { q, at, order: Some(o), face: None, held: 0.0, shown: false, dragged: false, sent: 0.0, queue, end: None, lock: 0, lock_len: 0.0, stroke: [(0.0, 0.0); STROKE], strokes: 0 }
    }
}

/// Seconds the move button is held before the ghost shows.
pub(super) const GHOST_SECS: f32 = 0.2;
/// Screen pixels the cursor moves, button down, before it is a drag.
pub(super) const DRAG_PX: f32 = 6.0;

/// **The sizes a held Y steps through** with the wheel, for a squad of `n`
/// (2 or more): 1, 2, a quarter, the half, three quarters, each at least
/// one, short of the whole squad, and each once; a tap of Y takes the half
/// (`split_half`), as before 11-28.
pub(super) fn split_sizes(n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = [1, 2, n / 4, n / 2, 3 * n / 4].into_iter().filter(|&k| k >= 1 && k < n).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The step of `split_sizes(n)` that is the half.
pub(super) fn split_half(n: usize) -> usize {
    split_sizes(n).iter().position(|&k| k == (n / 2).max(1)).unwrap_or(0)
}

impl SquadInput {
    pub(super) fn new() -> Self {
        SquadInput { follow: true, ..SquadInput::default() }
    }

    /// The left button is held: the commanded squad is firing.
    pub(super) fn firing(&self) -> bool {
        self.firing
    }

    /// A WASD key held: the squad is being steered.
    pub(super) fn steering(&self) -> bool {
        self.keys.iter().any(|&k| k)
    }

    /// Between two steps (`App::step`, before `Game::begin_step`): the
    /// controlled squad's volley point follows the cursor while the button
    /// is held. (A line or wedge also turned to it, 11-14 to 11-23, while
    /// those formations lasted.) Before the bug sweep (2026-11-14) both
    /// were sent from the frame whenever the cursor moved 0.75 cells, and
    /// each command finished the step running on the GPU early: the
    /// window then lost that step's shots (`App::catch_up`), and every
    /// frame waited for the GPU.
    pub(super) fn aim(&mut self, g: &mut Game<GpuWorld>) {
        let (Some(q), Some(at)) = (g.active, self.want) else { return };
        let sc = g.world.scale();
        if self.firing && self.fire_at.is_none_or(|f| (f.0 - at.0).hypot(f.1 - at.1) > 0.75 * sc) {
            self.fire_at = Some(at);
            g.apply(Cmd::Fire(q as u8, Some(at)));
        }
        // Steered with its formation facing where it aims
        // (`Rules::steer_face`, 2026-12-03): the way to the cursor, sent
        // once it has turned `FACE_SEND` from the last sent, so a still
        // mouse sends nothing and a moving one a few a second at most.
        let steered = g.squads[q].steer != (0.0, 0.0);
        if g.rules.steer_face != STEER_FACE_AIM || !steered {
            self.faced = None;
            return;
        }
        let Some(m) = g.middle(q) else { return };
        let d = (at.0 - m.0, at.1 - m.1);
        let l = d.0.hypot(d.1);
        if l < 2.0 * sc {
            return;
        }
        let d = (d.0 / l, d.1 / l);
        if self.faced.is_none_or(|f| f.0 * d.0 + f.1 * d.1 < FACE_SEND) {
            self.faced = Some(d);
            g.apply(Cmd::Face(q as u8, at));
        }
    }
}

impl App {
    fn active(&self) -> Option<u8> {
        self.game.as_ref().and_then(|g| g.active).map(|q| q as u8)
    }

    /// The squad mode with no squad controlled (`SquadInput::free`).
    pub(super) fn squad_free(&self) -> bool {
        self.sq.as_ref().is_some_and(|sq| sq.free) && self.game.as_ref().is_some_and(|g| g.end.is_none())
    }

    /// Lets go of the controlled squad (Esc, the panel's Let go): it and
    /// its link stop steering and volleying and keep their other orders.
    pub(super) fn let_go(&mut self) {
        let Some(q) = self.active() else { return };
        self.squad_unfocus();
        if let Some(g) = self.game.as_mut() {
            g.apply(Cmd::Active(u8::MAX));
        }
        if let Some(sq) = self.sq.as_mut() {
            sq.free = true;
            sq.last = Some(q);
            sq.follow = false;
            sq.put = None;
            sq.steer = (0.0, 0.0);
        }
        self.controls.selected.clear();
        self.hud.alert("Squads on their own orders: click one or press Space to command", None, theme::TEXT);
    }

    /// With none controlled: the live squad nearest the world point, if a
    /// soldier of it is within a few cells (a click on a squad takes it).
    pub(super) fn squad_at(&self, at: (f32, f32)) -> Option<u8> {
        let g = self.game.as_ref()?;
        let near = (3.0 * g.world.scale()).max(14.0 / self.camera.zoom);
        g.soldiers.iter().filter(|s| s.alive).map(|s| (s.squad, (s.x - at.0).hypot(s.y - at.1))).filter(|&(_, d)| d <= near).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }

    /// The world point under the cursor, or None over the HUD or the
    /// minimap: the world behind them is hidden (review after the bug
    /// sweep, 2026-11-14: a volley held over the bottom bar swung to the
    /// ground behind it, and a click on the minimap fired at or sent the
    /// squad to the ground behind the minimap).
    pub(super) fn cursor_world(&self) -> Option<(f32, f32)> {
        self.controls.cursor.filter(|&c| !self.hud.over(c)).and_then(|c| self.camera.world_at(c))
    }

    /// The world point the minimap shows under the cursor, if it is on it.
    fn cursor_minimap(&self) -> Option<(f32, f32)> {
        self.controls.cursor.and_then(|c| self.hud.on_minimap(c))
    }

    /// A key in the squad mode; true if it was the squad's. `first`: the
    /// keys asked before the card's (WASD steering and Space); else the
    /// squad's own letters, asked after the card has passed on the key.
    pub(super) fn squad_key(&mut self, code: KeyCode, pressed: bool, repeat: bool, first: bool) -> bool {
        // Not once the round is over: the end screen takes every key (the
        // review after the bug sweep, 2026-11-14: WASD still steered and
        // logged commands after the end).
        if self.sq.is_none() || self.game.as_ref().is_none_or(|g| g.end.is_some()) {
            return false;
        }
        if first {
            let wasd = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
            if code == KeyCode::Escape {
                // Repair mode ends first (owner 2026-12-05), as placing does.
                if pressed && !repeat && self.repair_mode && self.hud.targeting().is_none() && !self.hud.menu_open() {
                    self.set_repair_mode(false);
                    return true;
                }
                // Split's row of sizes on the squad panel goes first.
                if pressed && !repeat && self.hud.split_open() {
                    self.hud.close_split();
                    return true;
                }
                // Esc closes a card page first (Build, Tools, Formation),
                // as its Back does; then lets go of the squad; then opens
                // the menu. A building being placed is called off first
                // (the HUD's). Until 2026-11-21 Esc on a page let go of the
                // squad and left the page open (controls review).
                let page = self.build_page || self.tools_page || self.form_page;
                if pressed && !repeat && page && self.hud.targeting().is_none() && !self.hud.menu_open() {
                    (self.build_page, self.tools_page, self.form_page) = (false, false, false);
                    return true;
                }
                // A selected building lets go first, like a squad: one picked
                // with Ctrl while a squad is commanded (2026-11-28) gives the
                // card back to the squad; one picked with no squad (plain
                // click) is dropped instead of Esc opening the menu
                // (2026-11-30).
                if pressed && !repeat && page_free(self) && self.building_sel.is_some() && self.hud.targeting().is_none() && !self.hud.menu_open() {
                    self.building_sel = None;
                    return true;
                }
                if pressed && !repeat && !self.squad_free() && self.active().is_some() && self.hud.targeting().is_none() && !self.hud.menu_open() {
                    self.let_go();
                    return true;
                }
                return false;
            }
            if let Some(i) = wasd.iter().position(|&k| k == code) {
                if self.squad_free() {
                    // The controls pan (`Controls::wasd_pan`).
                    return false;
                }
                let sq = self.sq.as_mut().unwrap();
                sq.keys[i] = pressed;
                if pressed {
                    sq.follow = true;
                }
                self.send_steer();
                return true;
            }
            if code == KeyCode::Space {
                if pressed && !repeat && self.squad_free() {
                    // Take command again: the last squad, else the first.
                    let g = self.game.as_ref().unwrap();
                    let last = self.sq.as_ref().and_then(|sq| sq.last).filter(|&q| !g.members(q as usize).is_empty());
                    if let Some(q) = last.or_else(|| g.live_squads().first().map(|&q| q as u8)) {
                        self.switch_to(q);
                    }
                    return true;
                }
                // With the energy shield bought (12-03, the owner: "We can
                // use space as the key for now"), Space raises the
                // commanded squad's bubble (and its link's) instead; the
                // camera comes back with WASD, the alerts by their click.
                if pressed && !repeat && self.squad_shield() {
                    return true;
                }
                if pressed && !repeat {
                    // Following the squad, Space looks at the newest alert
                    // that has a place (a raid, landing ore) while it shows;
                    // again, or once panned away, it comes back to the squad
                    // (controls review, 2026-11-21: outside the squad mode
                    // Space is the alerts' key, here it only came back).
                    let at = self.hud.newest_place();
                    let sq = self.sq.as_mut().unwrap();
                    sq.put = None;
                    match at.filter(|_| sq.follow) {
                        Some(at) => {
                            sq.follow = false;
                            self.camera.centre_on(at);
                        }
                        None => sq.follow = true,
                    }
                }
                return true;
            }
            return false;
        }
        let ours = matches!(code, SPLIT | MERGE | HEAL_KEY | REPAIR_KEY | CYCLE | TIGHTER | LOOSER | SHAPE) || digit(code).is_some();
        // C: held for the wheel's spread, a tap for the next shape on
        // letting go (`SHAPE`).
        if code == SHAPE {
            if repeat {
                return true;
            }
            let sq = self.sq.as_mut().unwrap();
            if pressed {
                (sq.shape_held, sq.shape_wheeled) = (true, false);
                return true;
            }
            let tap = sq.shape_held && !sq.shape_wheeled;
            (sq.shape_held, sq.shape_wheeled) = (false, false);
            if tap {
                self.shape_next(if self.shift { -1 } else { 1 });
            }
            return true;
        }
        // Letting go of a held Y splits off the size picked (`split_hold`).
        if code == SPLIT && !pressed {
            self.split_release();
            return true;
        }
        if !pressed || repeat || !ours {
            return ours;
        }
        if code == CYCLE {
            self.cycle_squad(if self.shift { -1 } else { 1 });
            return true;
        }
        if matches!(code, TIGHTER | LOOSER) {
            // The next step past the spread it stands at, which a drag may
            // have set between steps.
            let now = self.active().and_then(|q| self.game.as_ref().map(|g| g.spread_own(q as usize)));
            if let Some(now) = now {
                let to = if code == LOOSER {
                    SPREADS.iter().position(|&x| x > now + 0.01).unwrap_or(SPREADS.len() - 1)
                } else {
                    SPREADS.iter().rposition(|&x| x < now - 0.01).unwrap_or(0)
                };
                self.squad_spread_step(to as u8);
            }
            return true;
        }
        // Heal from wherever the card is (it sits on the Formation page).
        if code == HEAL_KEY {
            self.squad_heal();
            return true;
        }
        if code == REPAIR_KEY {
            self.set_repair_mode(!self.repair_mode);
            return true;
        }
        let Some(q) = self.active() else {
            // None commanded: its number takes command, as the let-go
            // alert says (until 2026-11-21 it did nothing here, so after
            // Esc only a click or Space took a squad again; found testing
            // the cursor).
            let n = digit(code).filter(|&n| self.game.as_ref().is_some_and(|g| !g.members(n).is_empty()));
            if let Some(n) = n {
                self.switch_to(n as u8);
            }
            return true;
        };
        let g = self.game.as_mut().unwrap();
        match code {
            // Y down starts the pick at the half; the wheel changes it and
            // the soldiers that would go are ringed (`split_preview`);
            // letting go splits (`split_release`). A squad of one can't.
            SPLIT => {
                let n = g.members(q as usize).len();
                if n < 2 {
                    self.hud.alert("A squad of one can't split", None, theme::WARN);
                } else {
                    self.sq.as_mut().unwrap().split_hold = Some(split_half(n));
                }
            }
            MERGE => {
                if let Some(&o) = overlapping(g, q as usize).first() {
                    g.apply(Cmd::Merge(q, o as u8));
                } else {
                    self.hud.alert("No squad touches yours to combine (Ctrl + its number links)", None, theme::WARN);
                }
            }
            _ => {
                // Stable keys: digit n is squad id n - 1 for as long as it
                // lives, as an RTS control group (they once followed the
                // live squads' order, so a squad's key changed whenever a
                // lower one died, merged or split; bug sweep's review, 11-14).
                let Some(n) = digit(code) else { return false };
                if g.members(n).is_empty() {
                    return true;
                }
                if self.ctrl {
                    // Ctrl + its number: link it with yours, or unlink it.
                    if n != q as usize {
                        let on = g.linked(q as usize).contains(&n);
                        if on {
                            g.apply(Cmd::Unlink(n as u8));
                            self.hud.alert(&format!("Squad {} unlinked", n + 1), None, theme::TEXT);
                        } else if overlapping(g, q as usize).contains(&n) {
                            g.apply(Cmd::Link(q, n as u8));
                            self.hud.alert(&format!("Squad {} linked: you command them as one", n + 1), None, theme::TEXT);
                        } else {
                            self.hud.alert(&format!("Squad {} must touch yours to link", n + 1), None, theme::WARN);
                        }
                    }
                } else {
                    self.switch_to(n as u8);
                }
            }
        }
        true
    }

    /// The controlled squad changed by a split: carry the steering, the
    /// held fire and the camera over to it.
    fn steer_new_squad(&mut self) {
        if let Some(sq) = self.sq.as_mut() {
            sq.steer = (0.0, 0.0);
            sq.fire_at = None;
        }
        self.send_steer();
    }

    fn switch_to(&mut self, q: u8) {
        self.building_sel = None;
        let Some(g) = self.game.as_mut() else { return };
        // Taking one squad ends a drag's pick (`Cmd::Band`), as a click
        // on one unit does a box in an RTS; a squad's own link stays.
        if g.banded() {
            g.apply(Cmd::Band(0));
        }
        if self.sq.as_ref().is_some_and(|sq| sq.free) {
            if g.members(q as usize).is_empty() || !g.apply(Cmd::Active(q)) {
                return;
            }
            let sq = self.sq.as_mut().unwrap();
            sq.free = false;
            sq.follow = true;
            sq.put = None;
            self.steer_new_squad();
            return;
        }
        if g.active.is_some_and(|a| g.linked(a).contains(&(q as usize))) {
            // Again: the camera comes to it.
            if let Some(sq) = self.sq.as_mut() {
                sq.follow = true;
                sq.put = None;
            }
            return;
        }
        if g.apply(Cmd::Active(q)) {
            if let Some(sq) = self.sq.as_mut() {
                sq.follow = true;
                sq.put = None;
            }
            self.steer_new_squad();
        }
    }

    /// The steering from the keys held, sent when it changes.
    pub(super) fn send_steer(&mut self) {
        let (Some(sq), Some(q)) = (self.sq.as_ref(), self.active()) else { return };
        let k = sq.keys;
        let d = ((k[3] as i32 - k[1] as i32) as f32, (k[2] as i32 - k[0] as i32) as f32);
        if d != sq.steer || (d != (0.0, 0.0) && self.game.as_ref().is_some_and(|g| g.squads[q as usize].steer == (0.0, 0.0))) {
            self.sq.as_mut().unwrap().steer = d;
            if let Some(g) = self.game.as_mut() {
                g.apply(Cmd::Steer(q, d));
            }
        }
    }

    /// A mouse button in the squad mode; true if it was the squad's.
    /// **Repair mode on or off** (owner 2026-12-05 06:29Z: "I thought we
    /// were making it a hud button? Isn't that what the games it modeled
    /// did?"): the top bar's wrench or `REPAIR_KEY`, as Command & Conquer's
    /// repair button. A building picked for its card lets go, so the card
    /// does not hide the bars.
    pub(super) fn set_repair_mode(&mut self, on: bool) {
        if self.repair_mode == on {
            return;
        }
        self.repair_mode = on;
        if on {
            self.hud.cancel_targeting();
            self.building_sel = None;
            // A squad firing when the mode began stops: the left button is
            // repair's now.
            if let (Some(q), Some(sq)) = (self.active(), self.sq.as_mut()) {
                if sq.firing {
                    sq.firing = false;
                    sq.fire_at = None;
                    if let Some(g) = self.game.as_mut() {
                        g.apply(Cmd::Fire(q, None));
                    }
                }
            }
            self.hud.alert("Repair mode: click hurt buildings to repair them; right click or Esc to stop", None, theme::GOOD);
        }
    }

    /// A left click in repair mode: the building under the cursor starts
    /// repairing, or stops if it was (C&C's wrench toggles too). It waits
    /// for the slime to leave as the card's Repair does (`repair_held`).
    /// A wall's wear is read first, as a click on it does.
    pub(super) fn repair_click(&mut self) {
        let Some(at) = self.cursor_world() else { return };
        let Some(g) = self.game.as_mut() else { return };
        let Some(b) = g.building_at(at) else { return };
        if !g.buildings[b].up() {
            self.hud.alert("Still being built: right click it to send a squad", Some(g.buildings[b].at), theme::WARN);
            return;
        }
        g.wall_check(b);
        let what = match g.buildings[b].kind {
            Kind::Wall { .. } if g.buildings[b].door => "door",
            Kind::Wall { .. } => "wall",
            k => k.name(),
        };
        let spot = g.buildings[b].at;
        if g.repairing(b) {
            if g.apply(Cmd::Repair(b as u32, false)) {
                self.hud.alert(&format!("Stopped repairing the {what}"), Some(spot), theme::TEXT);
            }
            return;
        }
        if !g.hurt(b) {
            let whole = if matches!(g.buildings[b].kind, Kind::Wall { .. }) { "not worn" } else { "not hurt" };
            self.hud.alert(&format!("The {what} is {whole}"), Some(spot), theme::MUTED);
            return;
        }
        let price = g.repair_price(b);
        if g.apply(Cmd::Repair(b as u32, true)) {
            let g = self.game.as_ref().unwrap();
            if g.repair_held(b) {
                self.hud.alert(&format!("The {what} will mend once the slime leaves it, about {price:.0} food"), Some(spot), theme::GOOD);
            } else {
                self.hud.alert(&format!("Repairing the {what}: about {price:.0} food as it mends"), Some(spot), theme::GOOD);
            }
        }
    }

    pub(super) fn squad_button(&mut self, b: Button, down: bool) -> bool {
        if self.sq.is_none() || self.game.is_none() {
            return false;
        }
        // Repair mode (owner 2026-12-05) takes the left and right buttons
        // on the world: a left click repairs, a right click ends it. The
        // minimap still moves the camera.
        if self.repair_mode && self.cursor_minimap().is_none() {
            match b {
                Button::Left => {
                    if down {
                        self.repair_click();
                    }
                    return true;
                }
                Button::Right => {
                    if down {
                        self.set_repair_mode(false);
                    }
                    return true;
                }
                _ => {}
            }
        }
        match b {
            // Shift + left drag is the box that splits (the controls take
            // it).
            Button::Left if self.shift && down => {
                let c = self.controls.cursor;
                let sq = self.sq.as_mut().unwrap();
                sq.boxing = false;
                sq.box_from = c;
                false
            }
            // On the minimap: the controls move the camera there.
            Button::Left if down && self.cursor_minimap().is_some() => false,
            // The box that picks squads (owner 2026-11-21 06:53Z: "add
            // click and drag to select multiple squads"): a plain drag with
            // none controlled, where the left button doesn't fire, and Ctrl
            // + drag with one. The controls draw the box and hand back who
            // is in it (`squad_picked`, then `squad_box`); a click is the
            // squad under it.
            Button::Left if down && (self.ctrl || self.squad_free()) => {
                let c = self.controls.cursor;
                let sq = self.sq.as_mut().unwrap();
                sq.boxing = true;
                sq.box_from = c;
                false
            }
            Button::Left if !down && self.sq.as_ref().is_some_and(|sq| sq.boxing) => {
                // Past the controls' own click distance, as their box is.
                let c = self.controls.cursor;
                let sq = self.sq.as_mut().unwrap();
                sq.box_far = matches!((sq.box_from, c), (Some(a), Some(b)) if (a.0 - b.0).hypot(a.1 - b.1) > slime_mould::world::controls::DRAG_PX);
                false
            }
            Button::Left if self.squad_free() => !(!down && self.controls_dragging()),
            Button::Right if self.squad_free() => {
                if down {
                    self.hud.alert("No squad in command: click one or press its number", None, theme::WARN);
                }
                true
            }
            Button::Left => {
                let at = self.cursor_world();
                let Some(q) = self.active() else { return true };
                // A plain click while commanding fires, and gives the card
                // back to the squad from a building picked with Ctrl.
                if down {
                    self.building_sel = None;
                }
                let sq = self.sq.as_mut().unwrap();
                let was = sq.firing;
                sq.firing = down && at.is_some();
                sq.fire_at = if sq.firing { at } else { None };
                let f = sq.fire_at;
                // (A release with nothing held sends nothing: a command
                // finishes the step running on the GPU.)
                if let Some(g) = self.game.as_mut().filter(|_| down || was) {
                    g.apply(Cmd::Fire(q, f));
                }
                // A release the controls began as a box still ends it.
                !(!down && self.controls_dragging())
            }
            Button::Right => {
                if down {
                    // On the minimap: where it shows, as in the RTS round.
                    if let (Some(at), Some(q)) = (self.cursor_minimap().or_else(|| self.cursor_world()), self.active()) {
                        // On an unfinished building: back to raising it, no
                        // new placement or price (owner 2026-11-15). Ctrl
                        // still drains the crystal under a pump rig.
                        // A hurt one is not repaired by a click: the squad
                        // only walks there (owner 2026-11-28 22:10Z: "sometimes
                        // I just click my soldiers to walk to a pump or wall");
                        // Repair is on the building's card.
                        let b = self.game.as_ref().filter(|_| !self.ctrl).and_then(|g| g.unfinished_at(at));
                        if b.is_some_and(|b| self.resume(&[], b)) {
                            return true;
                        }
                        // On a crystal: stand by it and guard it; Ctrl drains it.
                        let o = match self.order_for(at) {
                            Order::Clear(x, y) if !self.ctrl => Order::Move(x, y),
                            o => o,
                        };
                        // Shift queues it (`Cmd::SquadQueue`).
                        let shift = self.shift;
                        // A move or a guard, queued or not, not on the
                        // minimap, waits for the button to come up
                        // (`MoveDrag`): held, its ghost shows, and a drag
                        // spreads and turns it. A drain or a build goes now.
                        let point = match o {
                            Order::Move(x, y) | Order::Fight(x, y) | Order::Guard(x, y) => Some((x, y)),
                            _ => None,
                        };
                        if let Some(at) = point.filter(|_| self.cursor_minimap().is_none()) {
                            self.sq.as_mut().unwrap().drag = Some(MoveDrag::down(q, at, o, shift));
                        } else if let Some(g) = self.game.as_mut() {
                            g.apply(if shift { Cmd::SquadQueue(q, o) } else { Cmd::SquadOrder(q, o) });
                        }
                    }
                } else {
                    self.move_send();
                }
                true
            }
            Button::Middle => false,
        }
    }

    fn controls_dragging(&self) -> bool {
        self.controls.dragging()
    }

    /// The box picked soldiers (Shift + drag): they leave for a squad of
    /// their own, which you then control. A plain or Ctrl box picks their
    /// squads instead (`squad_box`).
    pub(super) fn squad_picked(&mut self, picked: &[usize]) {
        if let Some(sq) = self.sq.as_mut().filter(|sq| sq.boxing) {
            sq.boxing = false;
            let far = sq.box_far;
            return self.squad_box(picked, far);
        }
        // Only a drag splits: a Shift + click (no box) picked the one
        // soldier under it and split it off alone (controls review,
        // 2026-11-21), which read as a misclick.
        let from = self.sq.as_ref().and_then(|sq| sq.box_from);
        if !matches!((from, self.controls.cursor), (Some(a), Some(b)) if (a.0 - b.0).hypot(a.1 - b.1) > slime_mould::world::controls::DRAG_PX) {
            return;
        }
        let picked = self.living(picked);
        let Some(g) = self.game.as_mut() else { return };
        if picked.is_empty() {
            return;
        }
        // All of one squad picked: just control it.
        let first = g.soldiers[picked[0]].squad;
        if picked.iter().all(|&k| g.soldiers[k].squad == first) && g.members(first as usize).len() == picked.len() {
            self.switch_to(first);
            return;
        }
        let Some(n) = g.free_squad() else {
            self.hud.alert(&format!("At most {SQUADS_MAX} squads"), None, theme::BAD);
            return;
        };
        for &k in &picked {
            g.apply(Cmd::Join(k, n as u8));
        }
        if let Some(m) = g.middle(n) {
            g.apply(Cmd::SquadOrder(n as u8, Order::Move(m.0, m.1)));
        }
        self.switch_to(n as u8);
    }

    /// The squads a box picked (a drag, `far`) or the one under a click:
    /// one is commanded alone; several are commanded as one
    /// (`Cmd::Band`), led by the one you command if it is among them, else
    /// the lowest. A click on no squad selects the building under it, with
    /// none commanded (owner 2026-11-15 19:51Z, option b), as before.
    fn squad_box(&mut self, picked: &[usize], far: bool) {
        let at = self.cursor_world();
        let Some(g) = self.game.as_ref() else { return };
        let mut qs: Vec<u8> = if far {
            self.living(picked).iter().map(|&k| g.soldiers[k].squad).collect()
        } else {
            at.and_then(|at| self.squad_at(at)).into_iter().collect()
        };
        qs.sort_unstable();
        qs.dedup();
        match qs[..] {
            // With a squad commanded, Ctrl + click picks a building too
            // (owner's card, 2026-11-28 16:13Z): the squad stays commanded
            // and keeps its orders, and the card and panel show the
            // building until Esc or a click on open ground.
            [] => {
                if !far && (self.squad_free() || self.ctrl) {
                    self.building_sel = at.and_then(|at| self.game.as_ref()?.building_at(at));
                    if let (Some(b), Some(g)) = (self.building_sel, self.game.as_mut()) {
                        g.wall_check(b);
                    }
                }
            }
            [q] => self.switch_to(q),
            _ => {
                let lead = g.active.map(|a| a as u8).filter(|a| qs.contains(a)).unwrap_or(qs[0]);
                let mask = qs.iter().fold(0u16, |m, &q| m | 1 << q);
                self.switch_to(lead);
                let Some(g) = self.game.as_mut() else { return };
                if g.active == Some(lead as usize) && g.apply(Cmd::Band(mask)) {
                    let names: Vec<String> = qs.iter().map(|q| (q + 1).to_string()).collect();
                    self.hud.alert(&format!("Squads {} as one: click one to take it alone", names.join(", ")), None, theme::TEXT);
                }
            }
        }
    }

    /// How many of the controlled squad a held Y would take now, of how
    /// many (`split_hold`).
    pub(super) fn split_count(&self) -> Option<(usize, usize)> {
        let i = self.sq.as_ref()?.split_hold?;
        let q = self.active()? as usize;
        let n = self.game.as_ref()?.members(q).len();
        let sizes = split_sizes(n);
        Some((*sizes.get(i.min(sizes.len().checked_sub(1)?))?, n))
    }

    /// The soldiers a held Y would split off (nearest the cursor), ringed
    /// while it is held so you see who goes before letting go.
    /// Or, with the cursor on a size on the squad panel's Split row, the
    /// front ones that size would take.
    pub(super) fn split_preview(&self) -> Vec<usize> {
        if let (None, Some(k), Some(q), Some(g)) = (self.split_count(), self.hud.split_choice(), self.active(), self.game.as_ref()) {
            // Shift: the most wounded (`Cmd::SplitHurt`).
            return split_front(g, q as usize).map_or_else(Vec::new, |p| if self.hud.shift { g.split_hurt_pick(q as usize, p, k) } else { g.split_pick(q as usize, p, k) });
        }
        let (Some((k, _)), Some(q), Some(g)) = (self.split_count(), self.active(), self.game.as_ref()) else { return Vec::new() };
        let p = self.cursor_world().or_else(|| g.middle(q as usize)).unwrap_or_default();
        g.split_pick(q as usize, p, k)
    }

    /// Y let go: split off the size picked, nearest the cursor
    /// (`Cmd::SplitOff`; the half is `Cmd::Split`, so a tap replays as it
    /// always did).
    fn split_release(&mut self) {
        let Some(count) = self.split_count() else {
            if let Some(sq) = self.sq.as_mut() {
                sq.split_hold = None;
            }
            return;
        };
        self.sq.as_mut().unwrap().split_hold = None;
        let at = self.cursor_world();
        let Some(q) = self.active() else { return };
        let Some(g) = self.game.as_mut() else { return };
        let p = at.or_else(|| g.middle(q as usize)).unwrap_or_default();
        let (k, n) = count;
        let c = if k == (n / 2).max(1) { Cmd::Split(q, p) } else { Cmd::SplitOff(q, k.min(255) as u8, p) };
        if g.apply(c) {
            self.steer_new_squad();
        }
    }

    /// The wheel while Y is held: more (up) or fewer (down) to split off.
    /// True if it took the wheel (no zoom then).
    pub(super) fn split_wheel(&mut self, notches: i32) -> bool {
        let Some((_, n)) = self.split_count() else { return false };
        let last = split_sizes(n).len().saturating_sub(1) as i32;
        let sq = self.sq.as_mut().unwrap();
        let i = sq.split_hold.unwrap_or(0) as i32;
        sq.split_hold = Some((i + notches.signum()).clamp(0, last) as usize);
        true
    }

    /// The wheel while C is held (`SHAPE`): the commanded squad and those
    /// commanded with it stand further apart (up) or closer (down), from
    /// the tightest to `SHAPE_WIDEST`. True if it took the wheel.
    pub(super) fn shape_wheel(&mut self, notches: i32) -> bool {
        if notches == 0 || !self.sq.as_ref().is_some_and(|sq| sq.shape_held) {
            return false;
        }
        self.sq.as_mut().unwrap().shape_wheeled = true;
        let (Some(q), Some(g)) = (self.active(), self.game.as_mut()) else { return true };
        let now = g.spread_own(q as usize);
        let to = (now * SHAPE_NOTCH.powi(notches)).clamp(SPREADS[0], SHAPE_WIDEST);
        for r in g.linked(q as usize) {
            g.apply(Cmd::Spread(r as u8, to));
        }
        let f = g.squads[q as usize].formation;
        let wide = if to <= SPREADS[0] + 0.01 { "tight".to_string() } else { format!("spread {to:.1}") };
        self.hud.alert(&format!("Formation: {}, {wide}", f.name()), None, theme::TEXT);
        true
    }

    /// A tap of C (`SHAPE`): the next shape in `SHAPES` (`step` 1), or the
    /// one before (-1), for the commanded squad and those with it, at the
    /// spread it stands at.
    pub(super) fn shape_next(&mut self, step: i32) {
        let Some(f) = self.active().and_then(|q| self.game.as_ref().map(|g| g.squads[q as usize].formation)) else { return };
        let i = SHAPES.iter().position(|&s| s == f).map_or(0, |i| (i as i32 + step).rem_euclid(SHAPES.len() as i32) as usize);
        self.squad_formation(Some(SHAPES[i]), None);
    }

    /// Ctrl + wheel in the squad mode: the next or last squad. (It was the
    /// plain wheel, with Ctrl + wheel to zoom, until the owner's playtest,
    /// 2026-11-14 08:01Z: "I cannot zoom in anymore".)
    pub(super) fn squad_wheel(&mut self, notches: i32) -> bool {
        if self.sq.is_none() || !self.ctrl || notches == 0 {
            return false;
        }
        self.cycle_squad(-notches.signum());
        true
    }

    /// Command the squad `step` (1 or -1) on from the one commanded, by
    /// key, round to the first after the last (`CYCLE`, Ctrl + wheel).
    /// With none commanded, from the one last commanded.
    pub(super) fn cycle_squad(&mut self, step: i32) {
        let Some(g) = self.game.as_ref() else { return };
        let live = g.live_squads();
        if live.is_empty() {
            return;
        }
        let from = g.active.or_else(|| self.sq.as_ref().and_then(|sq| sq.last).map(usize::from));
        let n = live.len() as i32;
        // Past every squad linked with the one commanded: linked, it is
        // commanded already, and `switch_to` only brings the camera to it,
        // so the cycle stuck there (review, 2026-11-20).
        let linked = g.active.map(|a| g.linked(a)).unwrap_or_default();
        let j = match from.and_then(|a| live.iter().position(|&q| q == a)) {
            Some(i) => (1..=n).map(|k| (i as i32 + step * k).rem_euclid(n) as usize).find(|&j| !linked.contains(&live[j])),
            // None commanded (or it died): the one after where it was.
            None => Some(from.map_or(0, |a| live.iter().position(|&q| q > a).unwrap_or(0))),
        };
        let Some(j) = j else { return };
        self.switch_to(live[j] as u8);
    }

    /// The wheel in the squad mode while the camera follows the squad: zoom
    /// about the middle of the screen, where the squad is, and keep
    /// following (zoomed at the cursor, the camera moved, which read as a
    /// pan by the player and let go of the squad). True if it zoomed.
    pub(super) fn squad_zoom(&mut self, notches: i32) -> bool {
        let Some(sq) = self.sq.as_mut().filter(|sq| sq.follow) else { return false };
        if self.game.is_none() || notches == 0 {
            return false;
        }
        let c = self.camera.to_screen(self.camera.focus());
        self.camera.wheel(notches, c);
        if sq.put.is_some() {
            sq.put = Some(self.camera.focus());
        }
        true
    }

    /// Each frame in the squad mode: keep a squad controlled, aim and fire
    /// where the cursor is, show the squad as the selection, and follow it.
    pub(super) fn squad_frame(&mut self, dt: f32) {
        if self.sq.is_none() || self.in_menu() {
            return;
        }
        let at = self.cursor_world();
        let between = self.between();
        self.move_drag(dt);
        self.sent_frame();
        // A selected wall's wear read again once a game second (a read of
        // its rows on the GPU), so its panel and Repair stay current.
        if let (Some(b), Some(g)) = (self.building_sel, self.game.as_mut()) {
            let now = g.world.ticks();
            if now >= self.wall_read + g.rules.tps as u64 || now < self.wall_read {
                self.wall_read = now;
                g.wall_check(b);
            }
        }
        let Some(g) = self.game.as_mut() else { return };
        // The screen edge does not pan: the cursor is the aim.
        self.controls.edge = false;
        let sq = self.sq.as_mut().unwrap();
        if sq.free {
            // None controlled: the camera is the player's, nobody is
            // selected, and the cursor still says where a squad is.
            if at.is_some() {
                sq.want = at;
            }
            sq.follow = false;
            self.controls.selected.clear();
            return;
        }
        if g.active.is_none_or(|q| g.members(q).is_empty()) {
            if let Some(&q) = g.live_squads().first() {
                g.apply(Cmd::Active(q as u8));
            } else {
                return;
            }
        }
        let q = g.active.unwrap();
        let sq = self.sq.as_mut().unwrap();
        // Sent between steps (`SquadInput::aim`), not from here.
        if at.is_some() {
            sq.want = at;
        }
        // Every squad commanded with it (its link, a drag's pick): their
        // soldiers get the rings, and the fire button and Hold fire reach
        // them all (controls review, 2026-11-21: they changed only the one
        // you command, while a link took every other order together).
        self.controls.selected = g.linked(q).into_iter().flat_map(|r| g.members(r)).collect();
        self.controls.ring_link = ring_link(g, q);
        // Follow: eased toward the squad's middle; a pan by the player (the
        // camera not where it was put) lets go until Space or WASD.
        // (`Camera::focus`, the inverse of `centre_on`: eased from the
        // screen's middle, the camera settled about 100 cells below the
        // squad at zoom 4, off the screen once zoomed in; bug sweep,
        // 2026-11-14.)
        // The middle as drawn (`Game::drawn_middle`), between steps: the
        // middle at the steps moved 15 times a second, and the camera eased
        // after it in jerks.
        if let (true, Some(m)) = (sq.follow, g.drawn_middle(q, between)) {
            let c = self.camera.focus();
            if sq.put.is_some_and(|p| (p.0 - c.0).hypot(p.1 - c.1) > 0.5) {
                sq.follow = false;
                sq.put = None;
                return;
            }
            let k = if sq.put.is_none() { 1.0 } else { (dt * 6.0).min(1.0) };
            let to = (c.0 + (m.0 - c.0) * k, c.1 + (m.1 - c.1) * k);
            self.camera.centre_on(to);
            sq.put = Some(self.camera.focus());
        }
    }

    /// The held move button, each frame (`MoveDrag`): the ghost once held
    /// or dragged, and the spread from the cursor's distance once dragged.
    pub(super) fn move_drag(&mut self, dt: f32) {
        let Some(mut d) = self.sq.as_ref().and_then(|sq| sq.drag) else { return };
        let cursor = self.controls.cursor.and_then(|c| self.camera.world_at(c));
        let zoom = self.camera.zoom.max(1e-6);
        // `DRAG_PX` in the screen's own pixels at 100%: on the owner's 4K
        // screen at 250% six real pixels were under three of his, so a
        // click that shook a hair set the spread to the tightest (the
        // review of 2026-11-28).
        let dpi = self.canvas.as_ref().map_or(1.0, |c| c.ui.dpi).max(1.0);
        let Some(g) = self.game.as_ref() else { return };
        if g.members(d.q as usize).is_empty() {
            self.sq.as_mut().unwrap().drag = None;
            return;
        }
        d.held += dt;
        // The route's map to the held point (`RoutePreview`): a new one
        // when the point is new, then a slice a frame till it is done.
        // A line dragged along its front rank: the far end follows the
        // cursor, and the route goes to where the squad will be sent.
        let dist = cursor.map(|c| (c.0 - d.at.0).hypot(c.1 - d.at.1));
        if let (true, Some(c), Some(x)) = (self.front_drag(&d), cursor, dist) {
            if x * zoom > DRAG_PX * dpi {
                d.end = Some(c);
                d.stroke_to(c, STROKE_PX * dpi / zoom);
                if d.lock > 0 && (x - d.lock_len).abs() >= g.front_gap(if d.sent > 0.0 { d.sent } else { g.spread_own(d.q as usize) }) {
                    d.lock = 0;
                }
            }
        }
        let to = self.move_front(&d).map_or(d.at, |f| f.at);
        let (w, h) = g.world.size();
        let cell = (to.1.clamp(0.0, h as f32 - 1.0) as usize) * w + to.0.clamp(0.0, w as f32 - 1.0) as usize;
        // A new point: a new map, the last one still drawn till it is
        // built, and a map being built finished first. A front drag's point
        // moves with the cursor, and a map started again on every new cell
        // was never done while the mouse moved, so the route showed only
        // once it rested (review 2026-11-30).
        let mut route = self.sq.as_mut().unwrap().route.take();
        let stale = route.as_ref().is_none_or(|r| r.cell != cell);
        if stale && route.as_ref().is_none_or(|r| r.build.is_none()) {
            route = Some(Self::route_to(g, to, route.take()));
        }
        if let Some(r) = route.as_mut() {
            Self::route_advance(g, r);
        }
        // No cursor over the world (it is over the HUD, or a film has
        // none): the spread and the facing stay as they are.
        d.dragged |= dist.is_some_and(|x| x * zoom > DRAG_PX * dpi);
        d.shown |= d.dragged || d.held >= GHOST_SECS;
        if let Some(f) = self.move_front(&d) {
            d.face = Some(f.face);
        } else if let (true, Some(dist), Some(c)) = (d.dragged, dist, cursor) {
            d.sent = g.spread_for_reach(d.q as usize, dist);
            // Inside the click's few pixels the way round is a hair's
            // shake: the facing keeps the last one.
            if dist * zoom > DRAG_PX * dpi {
                d.face = Some(((c.0 - d.at.0) / dist, (c.1 - d.at.1) / dist));
            }
        }
        let sq = self.sq.as_mut().unwrap();
        sq.drag = Some(d);
        sq.route = route;
        // The first few held moves on this PC say what a drag does
        // (`GHOST_HINTS`): counted from the settings file once one shows.
        let h = self.hint_kind(&d);
        if d.shown && self.sq.as_ref().unwrap().ghost_hints[h].is_none() {
            let saved = if self.window.is_some() { settings::get(HINT_KEYS[h]).and_then(|v| v.parse().ok()).unwrap_or(0) } else { 0 };
            self.sq.as_mut().unwrap().ghost_hints[h] = Some(saved);
        }
    }

    /// A map to `to` begun (`RoutePreview`), from the nearest standable
    /// cell when `to` is on rock or a wall, as an order's goal is moved
    /// onto ground; `old`'s map still drawn till it is built.
    fn route_to(g: &Game<GpuWorld>, to: (f32, f32), old: Option<RoutePreview>) -> RoutePreview {
        let (w, h) = g.world.size();
        let cell = (to.1.clamp(0.0, h as f32 - 1.0) as usize) * w + to.0.clamp(0.0, w as f32 - 1.0) as usize;
        let ok = g.standable_cells();
        let goal = nearest_ok(w, h, &ok, cell);
        let (shown, map) = old.map_or((to, Vec::new()), |o| (o.goal, o.map));
        RoutePreview { cell, goal: shown, want: to, build: Some(MapBuild::new(w, h, goal, ok)), map }
    }

    /// `ROUTE_POPS` more cells of `r`'s map; done, it is the map drawn.
    fn route_advance(g: &Game<GpuWorld>, r: &mut RoutePreview) {
        let (w, h) = g.world.size();
        if let Some(b) = r.build.as_mut() {
            b.advance(w, h, ROUTE_POPS);
            if b.done() {
                r.map = r.build.take().unwrap().map();
                r.goal = r.want;
            }
        }
    }

    /// The kept route of the last move sent (`SquadInput::sent`), built on.
    fn sent_frame(&mut self) {
        let (Some(sq), Some(g)) = (self.sq.as_mut(), self.game.as_ref()) else { return };
        // Dropped once no squad commanded is still walking to near its
        // point: arrived, draining, building or sent elsewhere (owner
        // 2026-12-12 04:54Z: "crazy path when draining or other not moving
        // things", the old map read for a drain beside where it went).
        let near = super::draw::KEPT_NEAR * g.world.scale();
        let live = |goal: (f32, f32)| {
            g.active.is_some_and(|q| g.linked(q).into_iter().any(|r| g.squads[r].dest.is_some_and(|d| (d.0 - goal.0).hypot(d.1 - goal.1) <= near)))
        };
        if sq.sent.as_ref().is_some_and(|r| !live(r.want)) {
            sq.sent = None;
        }
        if let Some(r) = sq.sent.as_mut() {
            Self::route_advance(g, r);
        }
    }

    /// Whether the held move's route map is built (`RoutePreview`).
    pub(super) fn move_route_built(&self) -> bool {
        self.sq.as_ref().and_then(|sq| sq.route.as_ref()).is_some_and(|r| r.build.is_none())
    }

    /// The hint under the ghost (`GHOST_HINT`) shows: the first few held
    /// moves, with Options' Hints on.
    pub(super) fn ghost_hint(&self) -> bool {
        // A film runs no hints pass (`Hints::update`), so shows it unless
        // `LARDER_HINTS=off`.
        let on = if self.window.is_some() { self.hints.on } else { std::env::var("LARDER_HINTS").as_deref() != Ok("off") };
        let Some(d) = self.sq.as_ref().and_then(|sq| sq.drag).filter(|d| d.shown) else { return false };
        on && self.sq.as_ref().is_some_and(|sq| sq.ghost_hints[self.hint_kind(&d)].is_some_and(|n| n < GHOST_HINTS))
    }

    /// Which hint a held move shows (`HINT_KEYS`): 1 a front rank's, 0 a
    /// spread drag's.
    fn hint_kind(&self, d: &MoveDrag) -> usize {
        usize::from(self.front_drag(d))
    }

    /// The move button came up (or the window lost it): the held move
    /// goes, with the spread and the facing its drag set (`MoveDrag`).
    pub(super) fn move_send(&mut self) {
        let Some(d) = self.sq.as_mut().and_then(|sq| sq.drag.take()) else { return };
        let h = self.hint_kind(&d);
        // Its map is kept and built on (`SquadInput::sent`): begun here if the
        // click came and went between frames, so none was begun yet.
        let to = self.move_front(&d).map_or(d.at, |f| f.at);
        let mut route = self.sq.as_mut().unwrap().route.take();
        if d.order.is_some() && route.as_ref().is_none_or(|r| r.want != to) {
            if let Some(g) = self.game.as_ref() {
                route = Some(Self::route_to(g, to, route.take()));
            }
        }
        let sq = self.sq.as_mut().unwrap();
        sq.sent = if d.order.is_some() { route } else { sq.sent.take() };
        // One more held move seen with its hint (films keep nothing).
        if let (true, Some(n)) = (d.shown, sq.ghost_hints[h].filter(|&n| n < GHOST_HINTS)) {
            sq.ghost_hints[h] = Some(n + 1);
            if self.window.is_some() && self.hints.on {
                let _ = settings::set(HINT_KEYS[h], &(n + 1).to_string());
            }
        }
        let front = self.move_front(&d);
        let (Some(o), Some(g)) = (d.order, self.game.as_mut()) else { return };
        // Along the front rank: each squad sent to its stretch's middle
        // behind it, that many abreast, facing the drag's way (`Front`).
        if let Some(f) = front {
            for p in &f.parts {
                let o = match o {
                    Order::Fight(..) => Order::Fight(p.at.0, p.at.1),
                    _ => Order::Move(p.at.0, p.at.1),
                };
                let r = p.q as u8;
                let per = p.per.min(u16::MAX as usize - 1) as u16;
                // Its own part only: a squad order reaches every squad
                // linked with it, so the last part sent moved them all.
                g.apply(Cmd::PartOrder(r, o, d.queue));
                if d.queue {
                    g.apply(Cmd::QueueForm(r, f.x, p.face.0, p.face.1));
                    g.apply(Cmd::QueueFront(r, per));
                    g.apply(Cmd::QueueBend(r, f.bend));
                    continue;
                }
                g.apply(Cmd::Spread(r, f.x));
                g.apply(Cmd::FormFace(r, p.face.0, p.face.1));
                // Drawn straight a line, bowed an arc, whichever it was.
                g.apply(Cmd::Bend(r, f.bend));
                g.apply(Cmd::Frontage(r, per));
            }
            return;
        }
        if d.queue {
            g.apply(Cmd::SquadQueue(d.q, o));
            if d.sent > 0.0 || d.face.is_some() {
                let f = d.face.unwrap_or((0.0, 0.0));
                for r in g.linked(d.q as usize) {
                    g.apply(Cmd::QueueForm(r as u8, d.sent, f.0, f.1));
                }
            }
            return;
        }
        // Several squads go side by side (`Game::link_offsets`), laid out
        // at the drag's spread and across its facing, as the ghost showed.
        if g.linked(d.q as usize).len() > 1 && (d.sent > 0.0 || d.face.is_some()) {
            g.apply(Cmd::GroupOrder(d.q, o, d.sent, d.face.unwrap_or((0.0, 0.0))));
        } else {
            g.apply(Cmd::SquadOrder(d.q, o));
        }
        // After the order, which faces a line the way it is sent: the
        // drag's spread and facing for every squad that went.
        for r in g.linked(d.q as usize) {
            if d.sent > 0.0 {
                g.apply(Cmd::Spread(r as u8, d.sent));
            }
            if let Some(f) = d.face {
                g.apply(Cmd::FormFace(r as u8, f.0, f.1));
            }
        }
    }

    /// Whether the held move drags a front rank (`MoveDrag::end`): every
    /// squad commanded stands as a line or an arc, sent to move or fight.
    /// They share the rank (`Front::parts`); with another shape among them
    /// the drag spreads and turns (`Game::link_offsets`).
    pub(super) fn front_drag(&self, d: &MoveDrag) -> bool {
        let Some(g) = self.game.as_ref() else { return false };
        let q = d.q as usize;
        q < g.squads.len()
            && g.linked(q).iter().all(|&r| matches!(g.squads[r].formation, Formation::Line | Formation::Arc))
            && matches!(d.order, Some(Order::Move(..) | Order::Fight(..)))
    }

    /// The front-rank drag resolved (`Front`): None till it drags.
    ///
    /// It faces by the drag's way, to its right as the drag goes: left to
    /// right on the screen faces up, right to left faces down (review
    /// 2026-11-30, owner's card "Everything"). Till then it faced away from
    /// the squad, so a line drawn behind it to fall back faced away from
    /// the slime, and a drag through the squad flipped sides as the mouse
    /// moved a hair.
    ///
    /// A drag longer than the squads stand abreast at their spread spaces
    /// them out to fill it; the wheel (`MoveDrag::lock`) then holds the
    /// count and spaces the same rank.
    pub(super) fn move_front(&self, d: &MoveDrag) -> Option<Front> {
        let end = d.end.filter(|_| self.front_drag(d))?;
        let g = self.game.as_ref()?;
        let q = d.q as usize;
        // A straight rank's ends snap to rock or a wall near them
        // (`Game::snap_front`), so a line across a gap closes it; a bowed
        // one (an arc) and a wheel-held count are left as drawn.
        let gap0 = g.front_gap(if d.sent > 0.0 { d.sent } else { g.spread_own(q) });
        let chord0 = (end.0 - d.at.0).hypot(end.1 - d.at.1).max(1e-3);
        let face0 = ((end.1 - d.at.1) / chord0, -(end.0 - d.at.0) / chord0);
        let straight = d.bow(end).and_then(|b| bow_bend(d.at, end, b, face0, gap0)).is_none();
        let (start, end) = if straight && d.lock == 0 { g.snap_front(d.at, end, gap0) } else { (d.at, end) };
        // Its stroke kept only while bowed: a snapped straight rank stays straight.
        let d = &MoveDrag { at: start, strokes: if straight { 0 } else { d.strokes }, ..*d };
        let (dx, dy) = (end.0 - d.at.0, end.1 - d.at.1);
        let chord = dx.hypot(dy);
        if chord < 1e-3 {
            return None;
        }
        let u = (dx / chord, dy / chord);
        let face = (u.1, -u.0);
        // The squads in order along the drag, by their middles.
        let along = |r: usize| g.middle(r).map_or(0.0, |m| (m.0 - d.at.0) * u.0 + (m.1 - d.at.1) * u.1);
        let mut qs: Vec<usize> = g.linked(q).into_iter().filter(|&r| !g.members(r).is_empty()).collect();
        qs.sort_by(|&a, &b| along(a).total_cmp(&along(b)).then(a.cmp(&b)));
        let ns: Vec<usize> = qs.iter().map(|&r| g.members(r).len()).collect();
        let all: usize = ns.iter().sum();
        if all == 0 {
            return None;
        }
        // One empty file between squads.
        let between = 2 * (qs.len() - 1);
        let mut x = if d.sent > 0.0 { d.sent } else { g.spread_own(q) };
        // Bowed, an arc (owner 2026-12-12 06:12Z card, "Draw it"): the
        // circle through the drag's ends and the furthest its stroke bowed
        // (`bow_bend`), its radius (fine cells), which side its focus is
        // (1 ahead, a cup; -1 behind, a guard), its length along the curve
        // and the bow's height off the straight way. Drawn straight, a line.
        let mid = ((d.at.0 + end.0) / 2.0, (d.at.1 + end.1) / 2.0);
        let bow = d.bow(end).and_then(|b| {
            let (bend, len) = bow_bend(d.at, end, b, face, g.front_gap(x))?;
            let s = (b.0 - mid.0) * face.0 + (b.1 - mid.1) * face.1;
            Some((bend.abs() * g.front_gap(x), bend.signum(), len, s))
        });
        let len = bow.map_or(chord, |b| b.2);
        // The wheel's count abreast is the soldiers' own (`move_wheel` keeps
        // `Front::abreast`), so the empty files come off a drag's only.
        let mut abreast = if d.lock > 0 {
            d.lock as usize
        } else {
            ((len / g.front_gap(x)).round() as usize + 1).saturating_sub(between).max(1)
        };
        if d.lock == 0 && abreast > all {
            // Longer than they stand: spaced out to fill the drag.
            let files = (all + between).saturating_sub(1).max(1) as f32;
            x = x.max(len / files / g.front_gap(1.0));
            abreast = all;
        }
        let abreast = abreast.clamp(qs.len().min(all), all);
        // Each squad's share of the rank, by its size.
        let mut pers: Vec<usize> = ns.iter().map(|&n| ((abreast as f32 * n as f32 / all as f32).round() as usize).clamp(1, n)).collect();
        while pers.iter().sum::<usize>() > abreast && pers.iter().any(|&p| p > 1) {
            let i = (0..pers.len()).max_by_key(|&i| pers[i]).unwrap_or(0);
            pers[i] -= 1;
        }
        let gap = g.front_gap(x);
        let (shape, bend) = match bow {
            Some((rad, sign, ..)) => (Formation::Arc, (sign * rad / gap).clamp(-ARC_BEND_MOST, ARC_BEND_MOST)),
            None => (Formation::Line, 0.0),
        };
        // Its focus: the bow's top on the drag's middle, then the radius
        // on toward the focus's side.
        let focus = bow.map(|(rad, sign, _, s)| (mid.0 + face.0 * (s + rad * sign), mid.1 + face.1 * (s + rad * sign)));
        // Where a stretch `c` fine cells along the rank from its middle
        // stands, and the way it faces there: along the straight drag, or
        // round the arc's curve, facing its focus (a cup) or away (a guard).
        let on = |c: f32| -> ((f32, f32), (f32, f32)) {
            match (bow, focus) {
                (Some((rad, sign, ..)), Some(fc)) => {
                    let t = c / rad;
                    let v = (-face.0 * sign * t.cos() + u.0 * t.sin(), -face.1 * sign * t.cos() + u.1 * t.sin());
                    ((fc.0 + v.0 * rad, fc.1 + v.1 * rad), (-v.0 * sign, -v.1 * sign))
                }
                _ => ((mid.0 + u.0 * c, mid.1 + u.1 * c), face),
            }
        };
        let files = pers.iter().sum::<usize>() + between;
        let mut at = -((files.max(1) - 1) as f32) / 2.0 * gap;
        let mut parts = Vec::with_capacity(qs.len());
        for (i, &r) in qs.iter().enumerate() {
            let per = pers[i];
            let c = at + (per - 1) as f32 / 2.0 * gap;
            let (m, f) = on(c);
            let lay = Lay { per, bend: if shape == Formation::Arc { arc_fit(ns[i], per, bend) } else { 0.0 } };
            parts.push(FrontPart { q: r, at: g.front_anchor(r, m, shape, lay, x, f), mid: m, per, face: f });
            at += (per + 2) as f32 * gap;
        }
        let mine = parts.iter().find(|p| p.q == q).copied().unwrap_or(parts[0]);
        Some(Front { at: mine.at, face, x, abreast: pers.iter().sum(), parts, shape, bend, focus })
    }

    /// Where a label by the cursor at `at` (world) starts, screen pixels
    /// off it: to its right, or to its left near the screen's right edge,
    /// where it ran off (review 2026-11-30: the hint read "...WHEEL TO S").
    pub(super) fn label_side(&self, at: (f32, f32), text: &str) -> f32 {
        let w = (6.0 * text.chars().count().max(1) as f32 - 1.0) * 1.5;
        if self.camera.to_screen(at).0 + 12.0 + w > self.camera.screen.0 - 8.0 {
            -(12.0 + w)
        } else {
            12.0
        }
    }

    /// The wheel while the move button is held (21:39Z: "Mouse wheel
    /// makes sense"): a wider (up) or tighter (down) spread. A front rank
    /// keeps its count abreast as it spaces (`MoveDrag::lock`); a blob or
    /// ring not yet dragged spaces too, and once dragged its distance sets
    /// the spread, so the wheel does nothing: it never zooms mid-move,
    /// which moved the cursor's point and jumped the spread (review
    /// 2026-11-30). True if it took the wheel.
    pub(super) fn move_wheel(&mut self, notches: i32) -> bool {
        let Some(d) = self.sq.as_ref().and_then(|sq| sq.drag).filter(|d| d.shown) else { return false };
        if notches == 0 {
            return false;
        }
        let Some(g) = self.game.as_ref() else { return false };
        let step = WHEEL_SPREAD.powi(notches.signum());
        let len = d.end.map_or(0.0, |e| (e.0 - d.at.0).hypot(e.1 - d.at.1));
        let (x, lock) = match self.move_front(&d) {
            Some(f) => (f.x, if d.lock > 0 { d.lock } else { f.abreast.min(u16::MAX as usize) as u16 }),
            None if self.front_drag(&d) || !d.dragged => (if d.sent > 0.0 { d.sent } else { g.spread_own(d.q as usize) }, d.lock),
            None => return true,
        };
        let x = (x * step).clamp(SPREADS[0], WHEEL_MOST.max(x));
        if let Some(dd) = self.sq.as_mut().and_then(|sq| sq.drag.as_mut()) {
            dd.sent = x;
            if dd.lock == 0 && lock > 0 {
                dd.lock_len = len;
            }
            dd.lock = lock;
        }
        true
    }

    /// The ghost of the held move (`MoveDrag`): for each squad sent, where
    /// its soldiers will stand, fine cells, and whether one can stand there;
    /// and the spread, for the label.
    pub(super) fn move_ghost(&self) -> Option<(Vec<GhostStand>, f32)> {
        let d = self.sq.as_ref()?.drag.filter(|d| d.shown)?;
        let g = self.game.as_ref()?;
        let q = d.q as usize;
        if let Some(f) = self.move_front(&d) {
            let pts = f
                .parts
                .iter()
                .flat_map(|p| {
                    let bend = if f.shape == Formation::Arc { arc_fit(g.members(p.q).len(), p.per, f.bend) } else { 0.0 };
                    g.ghost_stands_per(p.q, p.at, f.x, p.face, f.shape, Lay { per: p.per, bend })
                })
                .collect();
            return Some((pts, f.x));
        }
        let mut pts = Vec::new();
        // Where each squad commanded with it will go (`Game::link_offsets`,
        // side by side as the order lays them out), at the drag's spread, facing the
        // drag's way or, till it is a drag, the way it will be sent (a line
        // faces the way it is sent, `Game::send_squad`).
        for (r, off) in g.link_offsets(q, d.at, (d.sent > 0.0).then_some(d.sent), d.face) {
            let Some(off) = off else { continue };
            let at = (d.at.0 + off.0, d.at.1 + off.1);
            let x = if d.sent > 0.0 { d.sent } else { g.spread_own(r) };
            let face = d.face.unwrap_or_else(|| {
                g.middle(r)
                    .filter(|m| (at.0 - m.0).hypot(at.1 - m.1) > 2.0 * g.world.scale())
                    .and_then(|m| {
                        let (dx, dy) = (at.0 - m.0, at.1 - m.1);
                        let l = dx.hypot(dy);
                        (l > 0.0).then(|| (dx / l, dy / l))
                    })
                    .unwrap_or(g.squads[r].form_face)
            });
            // A blob keeps its turn through a plain send: only a drag turns it.
            let face = if g.squads[r].formation == Formation::Blob { d.face.unwrap_or(g.squads[r].blob_face) } else { face };
            pts.extend(g.ghost_stands(r, at, x, face));
        }
        Some((pts, if d.sent > 0.0 { d.sent } else { g.spread_own(q) }))
    }

    /// The bracket keys' and the films' spread step `i` (`SPREADS`) for
    /// the commanded squad and those commanded with it.
    pub(super) fn squad_spread_step(&mut self, i: u8) {
        let (Some(q), Some(g)) = (self.active(), self.game.as_mut()) else { return };
        let i = (i as usize).min(SPREADS.len() - 1);
        for r in g.linked(q as usize) {
            g.apply(Cmd::Spread(r as u8, SPREADS[i]));
        }
        let f = g.squads[q as usize].formation;
        self.hud.alert(&format!("Formation: {}", form_name(f, i as u8)), None, theme::TEXT);
    }

    /// Focus lost: let go of the keys and the trigger.
    pub(super) fn squad_unfocus(&mut self) {
        // A held move goes now: its button-up may never come, and the ghost
        // would stay and the cursor go on setting the spread.
        self.move_send();
        if let Some(sq) = self.sq.as_mut() {
            sq.keys = [false; 4];
            (sq.shape_held, sq.shape_wheeled) = (false, false);

            let was = sq.firing;
            sq.firing = false;
            sq.fire_at = None;
            if let (true, Some(q), Some(g)) = (was, self.game.as_ref().and_then(|g| g.active), self.game.as_mut()) {
                g.apply(Cmd::Fire(q as u8, None));
            }
        }
        self.send_steer();
    }
}

/// Why the card's Heal would do nothing for squad `a` now (everyone whole,
/// or healing already), or None.
pub(super) fn heal_off(g: &Game<GpuWorld>, a: usize) -> Option<String> {
    let ms: Vec<usize> = g.linked(a).into_iter().flat_map(|r| g.members(r)).collect();
    if ms.iter().all(|&k| g.soldiers[k].hp >= g.rules.hp) {
        Some("Everyone in the squad is at full health".to_string())
    } else if g.squads[a].heal {
        Some("Healing: give it another order to stop".to_string())
    } else {
        None
    }
}

fn digit(code: KeyCode) -> Option<usize> {
    [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9].iter().position(|&k| k == code)
}

/// The squad tiles (`ui::SquadPanel`, owner 2026-11-14 08:22Z and 08:48Z,
/// in the bottom middle panel's place): a tile a
/// live squad in id order (row `r` is `live_squads()[r]`; its key is its
/// id + 1, kept while it lives, as the digit keys pick), and Split and Combine.
impl App {
    pub(super) fn squad_panel(&self) -> Option<SquadPanel> {
        self.sq.as_ref()?;
        let g = self.game.as_ref()?;
        let live = g.live_squads();
        let overlap = g.active.map(|a| overlapping(g, a)).unwrap_or_default();
        let rows = live
            .iter()
            .map(|&q| {
                let sq = &g.squads[q];
                let mut note = Vec::new();
                if (sq.formation, sq.spread) != (Formation::Blob, 0) {
                    note.push(form_name(sq.formation, sq.spread));
                }
                if g.active != Some(q) && !g.leads(q) {
                    note.push("on its own".into());
                }
                // A rescue's dug-out takes no orders (Enemy's #891): say so
                // on its tile, not "holding" (Look, 11-28).
                let dug = g.rescue.as_ref().is_some_and(|r| r.live() && g.members(q).iter().any(|&k| r.pinned(k)));
                let state = if dug {
                    "dug in".to_string()
                } else if g.jammed(q) {
                    // Full heat (`LeadRules`, 12-03): its guns fire nothing.
                    "jammed".to_string()
                } else if sq.fire.is_some() {
                    "firing".to_string()
                } else if sq.heal {
                    "healing".to_string()
                } else if sq.work.is_some() {
                    "working".to_string()
                } else if sq.steer != (0.0, 0.0) || sq.dest.is_some_and(|d| g.middle(q).is_some_and(|m| (m.0 - d.0).hypot(m.1 - d.1) > 4.0 * g.world.scale())) {
                    "moving".to_string()
                } else {
                    "holding".to_string()
                };
                note.push(state.clone());
                if sq.queued > 0 {
                    note.push(format!("{} queued", sq.queued));
                }
                // Soldiers it trains (`Game::training`), first one's progress.
                let (tn, tleft) = g.training_of(Some(q as u8));
                if tn > 0 {
                    note.push(format!("{tn} training, next in {:.0} s", g.train_eta(Some(q as u8)).ceil()));
                }
                let training = (tn > 0).then(|| (tn, (1.0 - tleft / g.rules.recruit_time.max(1e-3)).clamp(0.0, 1.0)));
                if sq.link != NO_LINK {
                    note.push("linked".into());
                } else if sq.band {
                    note.push("picked".into());
                }
                let linked = g.active.is_some_and(|a| a != q && g.linked(a).contains(&q));
                let near = g.active.is_some_and(|a| a != q && overlap.contains(&q));
                SquadRow { key: if q < 9 { format!("{}", q + 1) } else { "-".into() }, name: format!("Squad {}", q + 1), soldiers: g.members(q).len(), hp: { let ms = g.members(q); ms.iter().map(|&k| g.soldiers[k].hp / g.rules.hp).sum::<f32>() / ms.len().max(1) as f32 }, note: Some(note.join(", ")), active: g.active == Some(q), near, linked, auto: !g.leads(q) && !dug, state, training }
            })
            .collect();
        let mine = g.active.map_or(0, |q| g.members(q).len());
        Some(SquadPanel {
            rows,
            split_key: key_name(SPLIT),
            combine_key: key_name(MERGE),
            soldiers: mine,
            split_names: g.active.zip(g.free_squad()).map(|(q, f)| (format!("Squad {}", q + 1), format!("Squad {}", f + 1))),
            split_off: if mine < 2 {
                Some("A squad of one can't split".into())
            } else if g.free_squad().is_none() {
                Some(format!("At most {SQUADS_MAX} squads"))
            } else {
                None
            },
            combine_off: if live.len() < 2 {
                Some("No other squad to combine with".into())
            } else if overlap.is_empty() {
                Some("No squad overlaps yours: bring one over to combine, or link it (its tile's corner)".into())
            } else {
                None
            },
            free: g.active.is_none(),
            free_key: Some("Esc".into()),
        })
    }

    /// Space with the energy shield owned (`larder_world::shields`): the
    /// squad you command (and its link) raises its bubble, or the HUD says
    /// how long it must wait. False when no shield is owned.
    pub(super) fn squad_shield(&mut self) -> bool {
        let (Some(q), Some(g)) = (self.active(), self.game.as_mut()) else { return false };
        let Some(wait) = g.shield_wait(q as usize) else { return false };
        // Shift + Space tries the bubble's next look (the shields thread's
        // four, 12-03, for the owner to pick in play): lattice, film, arc
        // fence, motes. The view reads it from the shields' header.
        if self.shift {
            let l = (g.rules.shield.look + 1) % 4;
            g.rules.shield.look = l;
            let name = ["Lattice", "Film", "Arc fence", "Motes"][l as usize];
            self.hud.alert(&format!("Shield look: {name} (Shift+Space for the next)"), None, theme::TEXT);
            return true;
        }
        let was_up = g.squads[q as usize].shield.is_up();
        let killed = g.shield_killed;
        if g.apply(Cmd::Shield(q)) {
            let battery = g.rules.shield.battery();
            let said = match (was_up, battery) {
                (false, _) => "Shield up",
                (true, false) => "Shield pulse",
                (true, true) if g.shield_killed > killed => "Shield pulse",
                (true, true) => "Shield off",
            };
            self.hud.alert(said, None, theme::TEXT);
        } else if wait > 0.0 {
            let up = g.squads[q as usize].shield.is_up();
            self.hud.alert(&if up { format!("Shield up: {wait:.0} s left") } else { format!("Shield recharging: {:.0} s", wait.ceil()) }, None, theme::TEXT);
        }
        true
    }

    /// The card's Heal: the squad you command (and its link, commanded as
    /// one) stops and heals.
    pub(super) fn squad_heal(&mut self) {
        let (Some(q), Some(g)) = (self.active(), self.game.as_mut()) else { return };
        if g.apply(Cmd::Heal(q)) {
            // Huddle and hold (owner 2026-12-03 card): near a crystal the
            // squad packs round it; healing, free fire only defends.
            let words = if g.huddling(q as usize) { "Healing: packing round the crystal, firing only at slime that comes close" } else { "Healing where it stands (slow away from a crystal), firing only at slime that comes close" };
            self.hud.alert(words, None, theme::TEXT);
        }
    }

    /// The Formation page's pick, or a bracket key: the controlled squad
    /// and its link take shape `f` and spread step `spread`, each kept as
    /// it is where None.
    pub(super) fn squad_formation(&mut self, f: Option<Formation>, spread: Option<u8>) {
        let (Some(q), Some(g)) = (self.active(), self.game.as_mut()) else { return };
        let now = (f.unwrap_or(g.squads[q as usize].formation), spread.unwrap_or(g.squads[q as usize].spread));
        for r in g.linked(q as usize) {
            g.apply(Cmd::Formation(r as u8, now.0, now.1));
        }
        self.hud.alert(&format!("Formation: {}", form_name(now.0, now.1)), None, theme::TEXT);
    }

    /// The fire button in the squad mode: defend and free in turn, by
    /// the first soldier's mode. A soldier on hold fire keeps holding; the
    /// mode is the one it fires once let go (`App::unheld`).
    pub(super) fn squad_fire_mode(&mut self, sel: &[usize]) {
        let Some(g) = self.game.as_mut() else { return };
        let mode = |k: usize| match g.soldiers[k].stance {
            Stance::HoldFire => self.unheld.get(&k).copied().unwrap_or(Stance::Defend),
            st => st,
        };
        let next = if sel.first().map(|&k| mode(k)) == Some(Stance::Free) { Stance::Defend } else { Stance::Free };
        let mut holding = false;
        for &k in sel {
            if g.soldiers[k].stance == Stance::HoldFire {
                self.unheld.insert(k, next);
                holding = true;
            } else {
                g.apply(Cmd::Stance(k, next));
            }
        }
        let note = if holding { " (holding fire till you let go)" } else { "" };
        self.hud.alert(&format!("Fire: {}{note}", stance_name(next)), None, theme::TEXT);
    }

    /// Hold fire in the squad mode, a toggle: on unless every soldier
    /// already holds, then off, back to the mode each had.
    pub(super) fn squad_hold_fire(&mut self, sel: &[usize]) {
        let Some(g) = self.game.as_mut() else { return };
        if sel.is_empty() {
            return;
        }
        let hold = !sel.iter().all(|&k| g.soldiers[k].stance == Stance::HoldFire);
        for &k in sel {
            let st = g.soldiers[k].stance;
            if hold && st != Stance::HoldFire {
                self.unheld.insert(k, st);
                g.apply(Cmd::Stance(k, Stance::HoldFire));
            } else if !hold {
                let back = self.unheld.remove(&k).unwrap_or(Stance::Defend);
                g.apply(Cmd::Stance(k, back));
            }
        }
        self.hud.alert(if hold { "Hold fire on: a left click still fires" } else { "Hold fire: off" }, None, theme::TEXT);
    }

    /// A squad panel event: command a squad, bring one in, split, combine.
    pub(super) fn squad_panel_event(&mut self, ev: HudEvent) {
        let Some(g) = self.game.as_mut() else { return };
        let live = g.live_squads();
        match ev {
            HudEvent::Squad(r) => {
                if let Some(&o) = live.get(r) {
                    self.switch_to(o as u8);
                }
                return;
            }
            HudEvent::SquadFree => {
                self.let_go();
                return;
            }
            _ => {}
        }
        let Some(g) = self.game.as_mut() else { return };
        let Some(q) = g.active else { return };
        match ev {
            HudEvent::SquadInto(r) => {
                if let Some(&o) = live.get(r).filter(|&&o| o != q && overlapping(g, q).contains(&o)) {
                    g.apply(Cmd::Merge(q as u8, o as u8));
                }
            }
            HudEvent::SquadLink(r) => {
                if let Some(&o) = live.get(r).filter(|&&o| o != q) {
                    if g.linked(q).contains(&o) {
                        g.apply(Cmd::Unlink(o as u8));
                    } else if overlapping(g, q).contains(&o) {
                        g.apply(Cmd::Link(q as u8, o as u8));
                    }
                }
            }
            HudEvent::SquadSplit => {
                // The front half (the way it faces) becomes the new squad.
                let Some(p) = split_front(g, q) else { return };
                if g.apply(Cmd::Split(q as u8, p)) {
                    self.steer_new_squad();
                }
            }
            HudEvent::SquadSplitHurt(k) => {
                // Shift as Split comes up: the `k` most wounded (0: the
                // half) leave, and you command them (owner 2026-11-30).
                let Some(p) = split_front(g, q) else { return };
                let k = if k == 0 { (g.members(q).len() / 2).max(1) } else { k };
                if g.apply(Cmd::SplitHurt(q as u8, k.min(255) as u8, p)) {
                    self.steer_new_squad();
                }
            }
            HudEvent::SquadSplitOff(k) => {
                // A size on Split's row: that many off the front. The half
                // goes as `Cmd::Split`, as the button and a tap of Y do.
                let Some(p) = split_front(g, q) else { return };
                let n = g.members(q).len();
                let c = if k == (n / 2).max(1) { Cmd::Split(q as u8, p) } else { Cmd::SplitOff(q as u8, k.min(255) as u8, p) };
                if g.apply(c) {
                    self.steer_new_squad();
                }
            }
            HudEvent::SquadCombine => {
                // The nearest squad overlapping yours.
                if let Some(&o) = overlapping(g, q).first() {
                    g.apply(Cmd::Merge(q as u8, o as u8));
                }
            }
            _ => {}
        }
    }
}

/// The point the squad panel's Split takes the nearest soldiers to: ahead
/// of squad `q`'s middle, the way it faces, so the front ones go.
fn split_front(g: &Game<GpuWorld>, q: usize) -> Option<(f32, f32)> {
    let m = g.middle(q)?;
    // An arc splits by side, its left horn from its right (the design
    // doc, 2026-12-12): a point far off its left, so the nearest are
    // the left half, and both halves keep its focus (`Game::split_these`).
    if g.squads[q].formation == Formation::Arc {
        let f = g.squads[q].shape_face();
        let far = 1000.0 * g.world.scale();
        return Some((m.0 + f.1 * far, m.1 - f.0 * far));
    }
    let f = g.squads[q].face;
    let reach = 20.0 * g.world.scale();
    Some((m.0 + f.0 * reach, m.1 + f.1 * reach))
}

/// A shape and spread step as the card and the squad panel say them:
/// "blob, tight", "ring, wide".
pub(super) fn form_name(f: Formation, spread: u8) -> String {
    format!("{}, {}", f.name(), SPREAD_NAMES[(spread as usize).min(SPREAD_NAMES.len() - 1)])
}

/// How far apart the commanded squads' soldiers may stand and share one
/// selection ring (`Controls::ring_link`): the usual reach times the
/// widest spread among them, so a loose or wide squad keeps one ring.
pub(super) fn ring_link(g: &Game<GpuWorld>, q: usize) -> f32 {
    let widest = g.linked(q).into_iter().map(|r| g.spread_own(r)).fold(1.0, f32::max);
    slime_mould::world::controls::RING_LINK * widest
}

/// No card page or placement or menu takes Esc first.
fn page_free(app: &App) -> bool {
    app.hud.targeting().is_none() && !app.hud.menu_open()
}
