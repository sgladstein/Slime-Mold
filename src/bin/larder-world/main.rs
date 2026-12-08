//! **Larder World, the window** (ROADMAP W2c): the Larder game
//! (`mould::larder_world::Game`, W2b) on the GPU world
//! (`gpu::larder_world::GpuWorld`), on a designed map (WM1), drawn with the
//! world look (#69) and played with the world's camera, controls and UI
//! (#63, #80).
//!
//! `cargo run --release --bin larder-world` opens on the **start menu**
//! (`menu.rs`, 2026-11-14): sandbox, the campaign, options, keys, over a
//! live sandbox round; `menu=1` opens it with the command line's values
//! preset. Any other command line starts its round at once, as before:
//! `cargo run --release --bin larder-world [-- map=fork seed=1]`
//! (`map=` rim, fork, flats, nest, passes, `planet:DEPTH[:SEED]` for a
//! generated planet (`mould::levelgen`, the roguelike run's levels), or
//! `noise` for the race world the censuses measured; `walkers=` and `scale=` as `larderworld`'s;
//! `mission=1-landfall` plays a campaign mission: its map, rules and goal,
//! `mould::campaign`, design `Reports/larder-campaign-2026-11-12.md`; any
//! other key is an engine setting over the race world's (and the
//! mission's tier), `gpu::set`'s, such as `tier=sleeper`.)
//!
//! **Why a window of its own.** The owner played `mouldgpu`'s stand-in
//! squad (Q) on 2026-11-11 and found soldiers that did not touch the
//! slime and rivals that lost health by being near each other: that squad
//! is the camera and UI thread's test of the controls, with no game rules
//! (`world::demo`). This window runs the real rules, the ones the W2b
//! census measured: shots are rays that stop at the first slime and kill
//! the walkers they strike, soldiers harvest crystals and carry the charge
//! to the larder, walls cost by length and the mould wears them, and the
//! round ends at the cap, when either side is wiped, or sooner with the
//! core taken. The sandbox keeps its stand-in for trying the controls.
//!
//! **One game, one world.** Every command goes through `Game::apply` (so
//! the round can be replayed: Esc's menu or the end saves
//! `larder-world-replay-MAP-SEED.txt`), and the game steps at its own
//! 15 frames a game second through an accumulator, whatever the window's
//! frame rate. What is drawn is the engine's own fields: the look shades
//! the mould from its trail and walkers, the ground from the world's rock,
//! wet, walls (dimming as the GPU wears them) and crystals (dimming as
//! their charge goes), read back once a game second. A shot is drawn as
//! its ray for a tenth of a second, from the soldier to the slime it hit,
//! and leaves the wound the engine cut.
//!
//! **Controls.** Left click or drag selects; right click moves, or on a
//! crystal harvests it. The command card (bottom right) has the rest, each
//! with its key: A attack the core, S stop, G harvest, F burn a line,
//! Z/X/C hold fire, defend, free fire, B buy a soldier, V lay a wall.
//! P pauses, Tab runs four times faster, N starts the next map, M the
//! minimap, Esc is the menu. Wheel zooms, the middle button, the arrows or
//! the screen edge pan.
//!
//! **Sound** (`slime_mould::sound::world`, 2026-11-12, after the owner's
//! playtest: "shooting the slime didn't feel satisfying"): every shot
//! cracks and strikes with a weight of the walkers it killed, kills
//! crackle, a pulse quickens as the mould closes on the squad, soldiers
//! groan when hurt; all read off the game, so sound on and off play the
//! same round. On by default where the build has a device; O turns it off
//! and on. The mould has a voice of its own, one breathing drone for the
//! whole body (its size, hunger, eating, flinching at gunfire); K turns
//! just that off and on, `voice=0` starts without it.
//!
//! `-- look=DIR [hand=rush|stand|volley|edge|hold|push|farm|far|idle] [at=5,30,60] [screen=1280x800]
//! [sound=FILE.wav]` plays without a window and saves the window's picture
//! at those game seconds (`headless`), and with `sound=` what the round
//! sounded like to an ear on the squad, to the last of those seconds;
//! `holes=1` also times how long each hit's hole stays open; `bank=N` starts
//! the round with N food banked (films of rounds); `centre=X,Y[,ZOOM]`
//! holds the near view on one place (world units, as the t lines' `squad
//! at`), so a run of frames plays as a clip from a still camera;
//! `centre=squad,ZOOM` follows the squad at that zoom instead.
//! `scroll=N` with `menu=PAGE` scrolls the page N wheel notches a frame.
//! `hover=X,Y[,X2,Y2]` puts the cursor there (screen pixels; with four, it
//! sweeps from the one to the other over the frames), so the picture shows
//! that tooltip (a loadout card's, 2026-11-14); `select=0` selects nobody.
//! `drag=FROM>TO[/FROM>TO..]` with `menu=shop..` films bullet cards dragged
//! in the shop, one drag to an equal share of the frames: FROM a gun slot
//! (counted from 1, as the shop numbers them) or the name of a card out of
//! the gun, TO a slot or `bag` (the gun's cards, 2026-11-14).
//! `cut=T,X,Y,R[,HOLD[,WIDTH]]` takes a ring WIDTH world units wide (6), R
//! out round (X, Y), out of the ground at game second T and holds it (for
//! HOLD seconds, then puts it back), and prints the walkers inside each
//! second (does a part cut off from its crystals wither, or panic?);
//! `cutsquad=X,Y[,T[,N]]` after it sets N of the squad (all; bought first
//! if the squad is short) down there at game second T (the cut's) and
//! keeps them there. `boom=T,X,Y` sets the squad's round off at (X, Y)
//! at game second T, free, as a staged scene (the explosion films); repeat
//! it for more. `boss=T,X,Y` forms a mini-boss round (X, Y) at game second
//! T (`bosses.rs`; its rules from `set=boss_..`), and the round prints each
//! mini-boss once a game second.
//! `hand=volley` fires the squad into the thick body from 22 to 34 s,
//! then holds fire and steps back (`volley`); `hand=edge` stands in the
//! same place on free fire instead. `hand=hold` buys four more soldiers
//! at once and stands all eight at the larder on free fire, so they fire
//! into the mould as it comes and never walk in (`hand=hold@X,Y` stands
//! them at X, Y instead, world units as `centre=`); `hand=push` buys the
//! same eight and from 3 s walks them into the body on the core
//! (`Order::Attack`, the rush's order).
//! `-- bench=SECS [hand=..] [fps=60] [screen=..] [stamps=0] [grid=BIN]
//! [sound=PATH] [fast=1] [passes=N] [viewpasses=N]` times the window's frame without a
//! window (`bench`), a mission's too, and with `passes=` each GPU pass of
//! N more game steps (`viewpasses=` each of the view's passes over N more
//! frames); `hand=every` presses every command on the
//! card each game second (`press_every`), and `sound=` (empty: no file)
//! puts the round's sound on tape. The CI smoke tests play every mission
//! and `hand=every` through it for 60 game seconds. `crater=S` sets how
//! long a hit's crater lasts (`Rules::crater`, 2 game seconds; 0 is off);
//! `boss_look=NAME` how every
//! mini-boss's body is drawn whatever its kind (`LumpLook`: plain, ember,
//! violet, ink, bone; for the look's A/B) and `follow=boss` keeps the near view
//! on the first live mini-boss; `scent=1` opens with the
//! scent view on (F2 in play: the food scent and the trail the mould smells);
//! `aim=STRIKE,EVERY,SPREAD` sets the shot's strike, fire rate and aim
//! spread (`Rules::spread`); `core_pull=P` how strongly soldiers near the
//! mould's core draw it (`Rules::core_pull`; 0 is off); `wade=W` how many
//! walkers touching a soldier halve its speed (`Rules::wade`; 0 is off).
//!
//! **Shapes to playtest** (owner, 2026-11-12 20:21Z: "I will playtest the
//! shapes"): `shape=a|b|c|d|e` plays one of the five films on the shapes
//! page (`Reports/slime-questions-2026-11-12/`): A today's 5,000 walkers;
//! B a mesh everywhere (25,000 scattered, no food scent); C a sheet with
//! trunks (25,000 grown from home); D as C with 22.5-degree sensors 5
//! cells out (sheet, then mesh, then trunks); E as C with a slow thin
//! front. Put it first: keys after it change it. **C is the default**
//! (owner, 2026-11-12 22:19Z: "C is better how it looks, the shape it
//! takes, how it networks the crystals"): a round with no `shape=`,
//! `walkers=`, `mission=` or `own=1` plays C, its keys under any given;
//! `shape=a` plays today's 5,000 walkers. A mission and the own mould's
//! garden keep their own mould. A walker's weight on buildings, the larder and
//! wading follows the walkers a cell (`Rules::mass`: 5,000 at scale 2
//! count 1 each); `mass=M` sets it. Its bite on a soldier
//! (`Rules::drain`, 2 a second) is whole at any count since 2026-11-12:
//! the owner walked 40 soldiers into C's thickest part and lost none.
//! **C shares its food** since 2026-11-13 (`energy_flow` 0.05, the one
//! body thread's rule): the owner could not tell it grew stronger by
//! holding crystals, and now its body swells round the crystals it holds
//! (on Fork about 2.4 times the mould on screen at 5:00); `energy_flow=0`
//! plays C as it was. **A cut-off part of C withers** since 2026-11-13
//! (`wither` 0.01): one that has heard no news of food for 5 s thins over
//! a minute or two (the owner's pick, "double it" from 0.02); `wither=0`
//! plays it without.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use pixels::{wgpu, Pixels, PixelsBuilder, ScalingMode, SurfaceTexture};
use slime_mould::gpu::larder_world::{garden_settings, race_settings, GpuWorld};
use slime_mould::mould::own_mould::Task;
use slime_mould::gpu::{block_on, read_back};
use slime_mould::mould::kit::Tool;
use slime_mould::mould::rounds::{self, RoundRules, Rounds};
use slime_mould::mould::guns::{Gun, GunKind};

/// The gun `gun=` names: a kind's average at `depth` (`rifle`, `carbine`,
/// `long`, `scatter`), `KIND:SEED` one of that kind rolled, `roll` or
/// `roll:SEED` any kind rolled (the seed defaults to the game's).
fn gun_of(spec: &str, seed: u64, depth: u32) -> Result<Gun, String> {
    let (what, s) = match spec.split_once(':') {
        Some((w, s)) => (w, Some(s.parse::<u64>().map_err(|_| format!("gun={spec}: the seed is a number"))?)),
        None => (spec, None),
    };
    let seed = s.unwrap_or(seed);
    if what == "roll" {
        return Ok(Gun::roll(seed, depth));
    }
    let kind = GunKind::parse(what).ok_or_else(|| format!("gun={spec}: rifle, carbine, long, scatter or roll"))?;
    Ok(if s.is_some() { Gun::roll_kind(kind, seed, depth) } else { kind.average_at(depth) })
}
use slime_mould::mould::larder_world::{GUARD_RIM, PUMP_LEVELS, TURRET_MUZZLE, WALL_LEVELS, Building, Cmd, CoreKind, End, Game, Kind, Order, Rules, Stance, World};
use slime_mould::mould::campaign::{Mission, Tracker, BIN};
use slime_mould::mould::run::{Ground as RunGround, Run};
use slime_mould::mould::map::Map;
use slime_mould::mould::tiers::Tier;
use slime_mould::sound::synth::VoiceBank;
use slime_mould::sound::SoundCmd;
use slime_mould::sound::world::{Ear, WorldListener};
use slime_mould::sound;
use slime_mould::world::icons::Icon;
use slime_mould::world::look::{self, Fields, Ground};
use slime_mould::world::marks::{team_colour, SLASH, STANDING, TURRET_DRY, TURRET_IDLE, TURRET_TRACKING, WALKING};
use slime_mould::world::ui::{theme, Card, CardKind, Command, Ghost, GunCard, GunHeat, Info, ShieldGauge, Loadout, MenuItem, Model, Resource, Site, Target, Throw};
use slime_mould::world::view::{LumpBody, LumpLook};
use slime_mould::world::{Button, Camera, Canvas, CanvasPass, Controls, Hud, HudEvent, Marks, UiCommand, Unit, Light, View};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// Each mini-boss kind's look (`View::set_lumps`, the `lump_looks` code's
/// bits 0-2; `boss_look=` overrides every kind for the look's A/B): told
/// apart by value as well as hue, so they read for colour-blind players and
/// on every planet. The hunter violet (the hue nothing else on screen
/// uses), the wanderer pale bone (a fat grub that grows as it grazes), the
/// sapper ember (an acid red at your walls), the leech ink (dark tar on the
/// pump rig, its core turning the charge's cyan as it drinks), the mortar
/// moss with an acid core and the pinwheel cobalt (2026-11-20).
fn kind_look(kind: u16) -> LumpLook {
    match kind {
        1 => LumpLook::Violet,
        2 => LumpLook::Bone,
        3 => LumpLook::Ember,
        4 => LumpLook::Ink,
        5 => LumpLook::Mortar,
        6 => LumpLook::Pinwheel,
        7 => LumpLook::Wrecker,
        _ => LumpLook::Plain,
    }
}

/// **A mini-boss's tell**, 0-1 (`LumpBody::tell`; the mini-boss look
/// thread, 2026-12-02): the owner, 12-02, saw no difference between the
/// kinds but their colour, and nothing on a body said what it would do
/// next. From the game's own clocks, until the behaviour thread's phase
/// bits replace them:
/// - every kind, the last `TELL_GATHER` seconds of its gather (it clenches
///   in place, then leaves to hunt or for its errand);
/// - a sitting mortar, the last `TELL_LOB` seconds before each throw.
///
/// Once the game reports a body's move (the behaviour thread's word,
/// 12-02: bit 8 clear, bits 9-10 the move, 1 the tell, bits 11-15 its
/// progress 0-31), that is the tell, full by a third of the way in.
fn boss_tell<W: slime_mould::mould::larder_world::World>(g: &Game<W>, b: &slime_mould::mould::larder_world::Boss, code: u16) -> f32 {
    use slime_mould::mould::larder_world::{BossKind, BossPhase};
    if code & 1 << 8 == 0 && (code >> 9) & 3 == 1 {
        // Not a burrower's rise (its move 1 too): its colour floods back
        // instead (`boss_bury`). With the tell's hot rim over it, the
        // members it was taking back in lit as pale pink squares a cell
        // wide all through the sheet (run 1795106014:2, 32.5 s, zoom 12).
        if b.kind == BossKind::Sapper && b.rose > 0 && g.world.ticks() < b.rose + g.rules.tps as u64 {
            return 0.0;
        }
        let p = ((code >> 11) & 31) as f32 / 31.0;
        return (p * 3.0).min(1.0);
    }
    let tps = g.rules.tps as f32;
    let now = g.world.ticks();
    let ramp = |left: f32, span: f32| if left < 0.0 || left > span { 0.0 } else { let x = 1.0 - left / span; x * x * (3.0 - 2.0 * x) };
    // Out over `TELL_OUT` once the move it warned of starts (the review,
    // 12-02: it dropped from full to nothing in one frame as a crouch
    // became a leap, a wind-up a roll, a herald's swell its pulse). A
    // leap, roll and pulse all start at `Boss::pounced`.
    let out = |since: u64| (1.0 - since as f32 / (TELL_OUT * tps).max(1.0)).max(0.0);
    if code & 1 << 8 == 0 && (code >> 9) & 3 == 2 {
        return out(now.saturating_sub(b.pounced));
    }
    match b.phase {
        // Only a body that sets off at the squad (a pouncer, a roller):
        // a herald, a siphon and a burrower leave their gather to wander,
        // drain and dig, and a warning before nothing that hurts was an
        // effect bigger than its damage (the review, 12-02). A mortar
        // warns before each throw instead.
        BossPhase::Gather if matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel) => ramp(g.rules.boss.gather - now.saturating_sub(b.born) as f32 / tps, TELL_GATHER),
        // Out over `TELL_OUT` as it sets off, as after a move's tell.
        _ if matches!(b.kind, BossKind::Hunter | BossKind::Pinwheel) => {
            let left = now.saturating_sub(b.born) as f32 / tps - g.rules.boss.gather;
            if (0.0..TELL_OUT).contains(&left) { 1.0 - left / TELL_OUT } else { 0.0 }
        }
        // A mortar's tell before each throw is its move 1 (above): a ramp
        // here over a longer 1.2 s climbed to 0.07, dropped to 0 as the
        // move began and climbed again (the review, 12-02). Not faded out
        // after its throw: a sit's `last` is also set on the step it sits
        // down (`round_errand`), where a fade would flash the full tell;
        // the shell it throws carries the eye on instead.
        _ => 0.0,
    }
}
/// How far under the slime a body is, 0-1 (`LumpBody::bury`, the mini-boss
/// look thread, 2026-12-02): a burrower's seed while it is down (the
/// behaviour thread's move 3, `Boss::seed`), then coming up out of the
/// sheet over its second of rising (`Boss::rose`, move 1 with its progress),
/// the skin flooding back from under the gold as the body regrows round
/// the seed.
fn boss_bury<W: slime_mould::mould::larder_world::World>(g: &Game<W>, b: &slime_mould::mould::larder_world::Boss, code: u16) -> f32 {
    if code & 1 << 8 != 0 { return 0.0; }
    match (code >> 9) & 3 {
        3 => 1.0,
        1 if b.kind == slime_mould::mould::larder_world::BossKind::Sapper && b.rose > 0 && g.world.ticks() < b.rose + g.rules.tps as u64 => {
            let x = ((code >> 11) & 31) as f32 / 31.0;
            1.0 - x * x * (3.0 - 2.0 * x)
        }
        _ => 0.0,
    }
}
/// A boss lump's centre as drawn: the world's readout is a whole cell plus
/// a half (its sums divided as integers), so a moving body stepped a cell
/// at a time and one sat on a cell's edge flipped between two each frame,
/// and its skin, shadow and front shook with it (the review, 12-02). Eased
/// toward the readout within `EASE_SNAP` cells; a jump past that (a leap,
/// a lump taken by another body) is taken at once.
fn ease_lump_at(was: Option<(f32, f32)>, now: (f32, f32)) -> (f32, f32) {
    match was {
        Some(w) if (now.0 - w.0).hypot(now.1 - w.1) <= EASE_SNAP => (w.0 + (now.0 - w.0) * EASE_RATE, w.1 + (now.1 - w.1) * EASE_RATE),
        _ => now,
    }
}
const EASE_SNAP: f32 = 2.5;
/// How long thrown slime takes to lose its boss's colour, game seconds.
const SHELL_FADE: f32 = 0.5;
/// A mortar shell's pace, walker steps a fine step (`bosses::MORTAR_FLING`,
/// private there), and the height of its lob as `LumpBody::radius` per
/// unit of its length: `lump_cast` lifts a body 0.9 radius at the top, so
/// 0.3 peaks at about a quarter of the throw.
const SHELL_FLING: f32 = 1.5;
const SHELL_ARC: f32 = 0.3;
/// A shell's lob as first seen: (tick it was thrown, where from, flight in
/// ticks, throw length).
type ShellArc = (u64, (f32, f32), f32, f32);
const EASE_RATE: f32 = 0.3;

/// The tell's length before a body leaves its gather, game seconds (the
/// behaviour thread's roster: a 2-3 s tell).
const TELL_GATHER: f32 = 2.5;
/// How long the tell takes to go out once the move it warned of starts,
/// game seconds.
const TELL_OUT: f32 = 0.3;

/// Members a cell of a held mini-boss's body (a hunter of 420 is about
/// 25 x 35 cells, 0.5 to 0.6 a cell: `LUMP_N` in `view.wgsl`), for the
/// radius its shadow takes.
const LUMP_DENSITY: f32 = 0.55;

/// A leech's take (bank food) at which its core is half the charge's cyan
/// (`LumpBody::fill`, `take / (take + LEECH_HALF)`): a leech took about
/// 280 in its first minute on planet 3 (mini-boss round 3), so a full one
/// reads as two-thirds cyan, never all of it (that is a crystal's).
const LEECH_HALF: f32 = 150.0;
/// Every allocation counted (`heap`): a bot game's line says its heap.
#[global_allocator]
static ALLOC: heap::Counted = heap::Counted;

mod args;
mod autodetail;
mod card_dish;
mod blit;
mod cursor;
mod experiments;
mod input;
mod draw;
mod ending;
mod endless_shop;
mod events;
mod headless;
mod heap;
mod hints;
mod field_notes;
mod met;
mod bench;
mod hands;
mod runbot;
mod strat;
mod utility;
mod league;
mod menu;
mod resume;
mod runs;
mod squadmode;
mod uisize;
mod volume;
mod viewer;
mod rangebox;
mod testfight;
use uisize::*;
use volume::*;
use slime_mould::world::settings::{self, UiSize};
use squadmode::{squad_card_key, squad_help, SquadInput};
// The moved modules' functions, reached as before from here and from each
// other.
use args::*;
use bench::*;
use draw::*;
use hands::*;
use menu::*;
use slime_mould::world::start::StartMenu;
use headless::*;

/// The designed maps (`Reports/larder-maps-2026-11-11.md`, v2), N's order;
/// then the River, the first map with deep water (new ground kinds,
/// 2026-11-14, `Reports/ground-kinds-2026-11-14/`): two fords and a bridge.
const MAPS: [&str; 6] = ["fork", "nest", "rim", "flats", "passes", "river"];

// Command ids (the HUD echoes them back). One table holds every id, so two
// threads adding a button can't both take the same number without the
// `command_ids_are_one_registry` test failing (technical lead, 11-13: the
// siren landed on 27 because SOW and ROAD had taken 25 and 26 by hand).
// Append new ids at the end; the test wants them to run 1, 2, 3, ...
macro_rules! commands {
    ($($name:ident = $id:expr),* $(,)?) => {
        $(const $name: u32 = $id;)*
        #[cfg(test)]
        const COMMANDS: &[(&str, u32)] = &[$((stringify!($name), $name)),*];
    };
}
commands! {
    ATTACK = 1,
    STOP = 2,
    HARVEST = 3,
    // Burn a line's id until the owner removed it (2026-11-15 19:51Z):
    // Guard took its place and its F (`Order::Guard`).
    GUARD = 4,
    HOLD_FIRE = 5,
    DEFEND = 6,
    FREE = 7,
    BUY = 8,
    WALL = 9,
    RALLY = 10,
    // The build page (Q): turret, lure, pump, outpost, the lures' switch, back.
    BUILD_PAGE = 11,
    TURRET = 12,
    LURE = 13,
    PUMP = 14,
    OUTPOST = 15,
    LURES = 16,
    BACK = 17,
    // The tools page (E, 2026-11-12): the squad toolkit (`mould::kit`), each
    // tool a burst the GPU world applies (`World::burst`).
    TOOLS_PAGE = 18,
    T_BLAST = 19,
    T_CORD = 20,
    T_MINE = 21,
    T_GERM = 22,
    T_GAS = 23,
    T_BACK = 24,
    // The player's own mould (`own=1`): the selected soldiers sow it (Feed as
    // they walk) or lay its road.
    SOW = 25,
    ROAD = 26,
    // The build page's siren (#160).
    SIREN = 27,
    // The loadout panel's swap button (2026-11-14): the next loadout, as H.
    NEXT_ROUND = 28,
    // The build page's cancel (2026-11-14, the build-flow thread): click a
    // ghost to call it off for its whole price back (`Cmd::Unbuild`).
    CANCEL_BUILD = 29,
    // Card 2 (owner 2026-11-15 19:38Z): the one fire button that cycles the
    // stances (Z, X and C still give HOLD_FIRE, DEFEND and FREE), and the
    // squad's Heal and Lookouts off the squad panel. Lookouts went
    // 2026-11-21 (owner 05:04Z); its id is the Formation page's now, and
    // in the squad mode FIRE switches defend and free while HOLD_FIRE is
    // its own toggle ("hold fire should be a separate button").
    FIRE = 30,
    HEAL_ORDER = 31,
    FORM_PAGE = 32,
    // A building clicked with nothing else selected (owner 19:51Z, option
    // b): its card's actions. CANCEL_BUILD calls off a ghost there.
    DEMOLISH = 33,
    UPGRADE = 34,
    SWITCH = 35,
    // The build page's door (walls thread, owner 2026-11-16 14:24Z): a
    // two-click line, as WALL.
    DOOR = 36,
    // The build page's mortar (the turrets thread, owner 2026-11-17
    // 00:47Z: the first turret body from the run shop's tree).
    MORTAR = 37,
    // The tools page's Provoke and Still (the simulation-use plan's B1 and
    // B2, 2026-11-17): Mind statuses as test devices; runs leave them out.
    T_PROVOKE = 38,
    T_STILL = 39,
    // A turret's or mortar's card in a run (owner 2026-11-19: each turret
    // can be changed one by one): the next loadout it fires.
    TURRET_LOADOUT = 40,
    // The Formation page (owner 2026-11-21 05:04Z: "a formations button
    // to the hud with good formation options"): one button a formation,
    // and back. Two shapes and five spread steps from the owner's review
    // (2026-11-23 03:33Z); since 2026-11-28 the shapes alone (blob, ring,
    // line, column), the spread set by a drag of the move button.
    F_BLOB = 41,
    F_RING = 42,
    F_LINE = 43,
    F_COLUMN = 44,
    F_BACK = 45,
    // The build page's sprayer (the second turret body, Direction 11-24
    // 11:42Z).
    SPRAYER = 46,
    // The build page's hunter (the third turret body, Direction 11-24
    // 12:33Z).
    HUNTER = 47,
    // A building's card (owner's card, 2026-11-28 16:13Z): send a squad to
    // mend it, swap a turret to another quick-build design of its body,
    // and open the loadout panel on its design's loadout.
    REPAIR = 48,
    REFIT = 49,
    EDIT_LOADOUT = 50,
}

/// The formation a Formation page button picks.
fn form_of(id: u32) -> Option<slime_mould::mould::larder_world::Formation> {
    use slime_mould::mould::larder_world::Formation;
    Some(match id {
        F_BLOB => Formation::Blob,
        F_RING => Formation::Ring,
        F_LINE => Formation::Line,
        F_COLUMN => Formation::Column,
        _ => return None,
    })
}

/// The building a build-page command places.
/// The quick-build slot a turret button places in a run (owner,
/// 2026-11-27 21:48Z: "select two to three loadouts in the menu that you
/// can just quick build"; `Game::designs`): the turret, mortar and sprayer
/// buttons are slots 1-3 there, whatever kind each slot's design is. The
/// hunter button is a run's fourth kind only through a slot.
fn quick_slot(id: u32) -> Option<usize> {
    match id {
        TURRET => Some(0),
        MORTAR => Some(1),
        SPRAYER => Some(2),
        _ => None,
    }
}

fn build_kind(id: u32) -> Option<Kind> {
    match id {
        TURRET => Some(Kind::Turret),
        MORTAR => Some(Kind::Mortar),
        SPRAYER => Some(Kind::Sprayer),
        HUNTER => Some(Kind::Hunter),
        LURE => Some(Kind::Lure),
        PUMP => Some(Kind::Pump),
        OUTPOST => Some(Kind::Outpost),
        SIREN => Some(Kind::Siren),
        _ => None,
    }
}

/// The sprite a building draws with (`Marks::building`: atlas tiles 4 + 2k
/// for the body, 5 + 2k for the lamp). Another hand-numbered registry, so
/// `command_ids_are_one_registry` checks these too: distinct, 0, 1, 2, ...
/// The larder's sprite kind (`Marks::building`), after the buildings'.
const LARDER_SPRITE: u32 = 5;

fn sprite_kind(k: Kind) -> Option<u32> {
    match k {
        Kind::Turret => Some(0),
        Kind::Lure => Some(1),
        Kind::Pump => Some(2),
        Kind::Outpost => Some(3),
        // Its own sprite (#161): the horns, and the lens and sound arcs lit
        // as it calls.
        Kind::Siren => Some(4),
        // The turret's base under a mortar's tube, drawn in the view's
        // shader (5 is the larder's, 6 a pump's rig).
        Kind::Mortar => Some(7),
        // The turret's base under a sprayer's fan nozzle, drawn in the
        // view's shader as the mortar's tube is.
        Kind::Sprayer => Some(8),
        // The turret's base under a hunter's long barrel and scope.
        Kind::Hunter => Some(9),
        // The endless mode's beacon wears the old larder's sprite.
        Kind::Beacon => Some(LARDER_SPRITE),
        // Drawn as a line, not a sprite.
        Kind::Wall { .. } => None,
    }
}

/// How long a shot's ray and its muzzle flash show, real seconds (the world
/// look's fight: `examples/worldlook.rs`).
const TRACER: f32 = 0.1;
const FLASH: f32 = 0.07;
/// How long a soldier's gun kicks back after a shot, seconds: it jumps
/// back at once and eases home over this (gun look, 2026-11-15).
const KICK: f32 = 0.14;
/// How far a soldier walks (dish cells) before its figure turns to the way
/// it is going (`App::step`).
const TURN: f32 = 0.3;
/// How fast a soldier's figure turns, radians a second: half a turn in a
/// third of a second. It snapped at once before (squad movement rework,
/// 2026-11-16), so a squad's figures flicked round 15 times a second as
/// they jostled or the cursor moved.
const TURN_RATE: f32 = 3.0 * std::f32::consts::PI;
/// How long a take's pulse lasts at a harvester's hands, seconds: a step
/// is 1/15 s, so a soldier taking every step glows steadily and one that
/// stops fades in about a third of a second.
const TAKE: f32 = 0.3;
/// How long the larder's cells flare when a load is banked, seconds.
const BANKED: f32 = 0.6;
/// Game seconds between read-backs of the crystals' and walls' cells for
/// the ground the look shades.
const GROUND_EVERY: f32 = 1.0;

/// The loadouts H cycles (Y was taken by the road and siren commands, 11-13) through (`mould::rounds`): a name and its cards,
/// left to right. The census's hand-written rounds
/// (`Reports/rounds-2026-11-12.md`) plus one card at a time.
const LOADOUTS: [(&str, &str); 70] = [
    ("plain", "none"),
    // The flight cards (11-13): plain bullets that fly on, or break up.
    ("pierce", "pierce+pierce"),
    ("split", "split"),
    ("lance", "pierce+split+blast"),
    ("shrapnel", "split+split+blast"),
    ("blast", "blast"),
    ("wide", "wide+blast"),
    ("scatter", "scatter+blast"),
    ("quiet", "quiet+blast"),
    ("delay", "delay+blast"),
    ("trap", "thick+wide+blast"),
    ("shock", "scatter+blast+wide+blast"),
    ("gas", "gas"),
    ("lull", "quiet+gas+quiet+blast"),
    ("germ", "germ"),
    ("plague", "germ+delay+blast"),
    ("ambush", "quiet+delay+wide+blast"),
    // Explosions (11-14, the owner's "Do we have explosions yet"): a bomb
    // kills a small core and throws the live mould round it outward, where
    // it lands and lives on (`rounds::Card::Bomb`).
    ("bomb", "bomb"),
    ("cluster", "scatter+bomb"),
    ("blowout", "wide+bomb"),
    // Trails (11-14, Noita's burning and gunpowder trails; step 5 of the
    // rounds' look): every bullet lays a real field along its flight.
    ("scorch", "scorch+scorch"),
    // Bait (11-14 09:02Z, the owner's card) replaced the alarm fence:
    // a scent line every mould follows, here into a burning line.
    ("bait", "bait"),
    ("killzone", "bait+scorch"),
    // The owner's notes (11-14 15:06Z): rate of fire, cost cut, scent.
    ("rapid", "rate+rate+blast"),
    ("thrift", "thrift+bomb+thrift+bomb"),
    ("smother", "smother+smother"),
    ("mist", "mist"),
    ("firewall", "scorch+blast"),
    // Range (owner, 11-14 08:39Z: "there should be a range modifer card
    // too"): every soldier sees and shoots half as far again a card.
    ("long", "range+blast"),
    ("sniper", "range+range+pierce"),
    // Bullet sets' shapes (2026-11-16, the gun-system review's step A):
    // standard numbers, so only the shape differs from `plain`. A slug
    // shoves, a needle lances through three hits, buckshot fans four
    // pellets; and a payload takes its set's shape.
    ("slug", "ammo/plain/slug/1/100/100/100/100/1"),
    ("needle", "ammo/plain/needle/1/100/100/100/100/1"),
    ("buckshot", "ammo/plain/buckshot/1/100/100/100/100/1"),
    ("needle-blast", "ammo/blast/needle/1/100/100/100/100/3"),
    ("buck-gas", "ammo/gas/buckshot/1/100/100/100/100/3"),
    // Carriers (2026-11-16, step B): a bullet that carries the next cast
    // and lets it out where it hits (trigger) or where it stops (expire).
    ("plain-blast", "plain+blast"),
    ("trigger-blast", "trigger+plain+blast"),
    ("buck-trigger", "trigger+ammo/plain/buckshot/1/100/100/100/100/1+blast"),
    ("needle-deep", "expire+ammo/plain/needle/1/100/100/100/100/1+blast"),
    ("relay", "expire+plain+expire+plain+gas"),
    ("chain", "trigger+ammo/plain/buckshot/1/100/100/100/100/1+trigger+plain+blast"),
    // The plan's step-B film: a bomb that carries a gas against the two
    // fired in turn.
    ("bomb-gas", "bomb+gas"),
    ("trigger-bomb-gas", "trigger+bomb+gas"),
    // The shove cards (owner 2026-11-16 05:11Z: "corral and push the slime
    // onto areas. Into a kill zone"): a heaved shove toward the nearest
    // turret, or straight on with none in reach (Heave and Corral were two
    // cards until 2026-11-17), and one drawn back to the gun.
    ("heave", "heave+plain"),
    ("pull", "pull+heave+plain"),
    ("heave-slug", "heave+ammo/plain/slug/1/100/100/100/100/1"),
    // Multicast (2026-11-16, step B): the next cast fired beside in the
    // same shot; two copies fire three. The films' five-card combos
    // (multicast+multicast+plain+blast+gas 13, multicast+trigger+plain+
    // blast+gas 12) are over a default gun's budget of 10, so they are not
    // presets: `load=` takes them as card lists.
    ("multi-blast", "multicast+plain+blast"),
    ("multi-bomb-gas", "multicast+bomb+gas"),
    // Seek (2026-11-16, step C): a bullet that would pass beside slime
    // near its aim point strikes it; with buckshot each pellet, with split
    // each piece.
    ("seek", "seek+plain"),
    ("seek-buck", "seek+ammo/plain/buckshot/1/100/100/100/100/1"),
    ("seek-split", "seek+split+blast"),
    // The Mind bullets (2026-11-16, step D): a status where it hits, no
    // kill; with a plain bullet beside it, one that kills too.
    ("blind", "blind"),
    ("sour", "sour"),
    ("spin", "spin"),
    ("multi-blind", "multicast+plain+blind"),
    // Provoke and Still (2026-11-17): the devices' statuses as cards; a
    // provoked part charges the squad into its own plain fire.
    ("provoke", "provoke"),
    ("still", "still"),
    ("provoke-plain", "provoke+plain"),
    // The readers (2026-11-16, step D): each kills only what another card
    // set up, so alone it kills nothing; in turn with its setter, the
    // setter's sleepers or sick die at the next hit.
    ("shatter", "shatter"),
    ("detonate", "detonate"),
    ("gas-shatter", "gas+shatter"),
    ("germ-detonate", "germ+detonate"),
    // The route family (2026-11-17, step D): the flare moves the slime and
    // kills none; with a blast, every other bullet kills where it went.
    ("flare", "flare"),
    ("flare-blast", "flare+blast"),
    // The dart (2026-11-24): the Lure's second form, a lure where it
    // hits; with a blast, every other bullet kills what it drew.
    ("dart", "dart"),
    ("dart-blast", "dart+blast"),
    // The element family (2026-11-17, step D): the torch lights the plants
    // and the fire kills; with a blast, every other bullet kills at once.
    ("torch", "torch"),
    ("torch-blast", "torch+blast"),
    // Tinder (2026-11-17): every bullet lays dry brush along its flight;
    // with torches the line burns where they hit, with scorch as it is
    // laid.
    ("tinder-torch", "tinder+torch"),
    ("tinder-scorch", "tinder+scorch"),
];

/// The prefix of a rule key among `Args::keys` (`set=NAME=V`).
use slime_mould::build::switches::{RULE_KEY, WINDOW_KEY};

/// `Default` so a test or a tool names only the fields it sets (`..Default::default()`);
/// before, each of 18 literals spelled out all 23 fields and every new
/// field touched every one of them (whole-game review, 2026-11-15).
#[derive(Clone, Default)]
struct Args {
    /// `mode=squads`: the squad mode (`squadmode`, `Rules::squads`).
    squads: bool,
    /// `size=F` (11-24, Enemy: planet 8's slime size): a run level's
    /// start walkers and slots times F (`run::Level::walkers`), for `run=`,
    /// `league=` and the run bot. None: 1.
    size: Option<f32>,
    /// `load=T,NAME` (look= only, 2026-11-16, the bullet-shape films):
    /// at game second T every squad loads the loadout NAME (`Cmd::Load`),
    /// so films of several loadouts play one game up to T and differ only
    /// after it. NAME may be a card list instead (`multicast+plain+blast`,
    /// 2026-11-16), for combos over a preset's budget.
    load_at: Option<(f32, String)>,
    /// `watch=X,Y,R` (look= only, 2026-11-16, the Mind films): each game
    /// second, the walkers within R world cells of (X, Y) and in the ring
    /// R to 2R round it (the look's walker count, as `cut=`'s), so a
    /// film's page can say how a hit's status scattered or held the
    /// slime there without the picture.
    watch: Option<(f32, f32, f32)>,
    /// `crustlook=T` (look= only, 2026-11-17, the simulation-use plan's
    /// E1a, before any engine rule): crust worked out offline from the
    /// look's read-back once a game second. A cell with a walker on it and
    /// trail thickness of T or more (the look's byte, 0-255) gains 1/60
    /// up to 1, else keeps 0.9942 (half in 2 minutes); no wipe by blasts
    /// or fire. Each picture gets a `-crust.png` beside it and a count
    /// line, to see whether crust shows roads or one plate under the body
    /// (the reviews' question).
    crust_look: Option<u8>,
    /// `light=T,X,Y,R` (2026-11-17, the crust fire films): a plain fire
    /// lit over R world units at (X, Y) at game second T (a burn burst,
    /// no kill); repeat for more.
    lights: Vec<(f32, f32, f32, f32)>,
    /// `lure_mark=T,X,Y,SECS` (look= only, 2026-11-18, the Enemy lane): a
    /// lure with no building (`LureMark`, the lure's field) at (X, Y),
    /// world units, from game second T for SECS; repeat for more.
    /// `lure=X,Y[,T]` stands a Lure building instead.
    lure_marks: Vec<(f32, f32, f32, f32)>,
    /// `trail=T,X1,Y1,X2,Y2,CARDS[,lit]` (2026-11-17, the element family's
    /// fence test): at game second T, the trails of CARDS (scorch, bait,
    /// mist, smother, tinder) laid along the line from (X1, Y1) to (X2, Y2),
    /// world units, as one bullet's leg (`rounds::trail_bursts`, Tinder's
    /// brush the whole line, as no soldier stands there: no `keep_clear`); `lit`
    /// also lights every disc (`squad::Burst::light` 1), so a tinder line
    /// burns along its length at once. Repeat for more.
    trails: Vec<(f32, [f32; 4], Vec<rounds::Card>, bool)>,
    /// `cross=X1,Y1,X2,Y2,D` (look= only, 2026-11-17, the game designer's
    /// crossing test): each game second, the living walkers beyond the
    /// line (left of X1,Y1 to X2,Y2 on the screen, within its span and D
    /// world units past it) and how many walkers have crossed to there
    /// from this side since the first second counted (by slot; a slot
    /// that died counts again only from where it next lives).
    cross: Option<[f32; 5]>,
    /// `fencepick=T` (look= only, 2026-11-17): at game second T, each
    /// crystal's centre (world units), its nearest walker and the walkers
    /// within 20 of it, to pick a crystal the slime is heading for.
    fence_pick: Option<f32>,
    /// `necks=T[,T...]` (look= only, 2026-11-17, the gun-card plan's cut
    /// count): at each game second T, the walkers in parts of the slime
    /// that only thin necks (2 or 4 dish cells wide) tie to a crystal with
    /// charge, so one cut there would leave them without food
    /// (`mould::necks`).
    necks: Vec<f32>,
    /// `tload=T,NAME` (look= only, the turrets thread, 2026-11-16): at game
    /// second T every turret loads NAME (`Cmd::Load(TURRET_DECK, ..)`,
    /// `Game::turret_deck`), a preset or a card list as `load=`.
    tload_at: Option<(f32, String)>,
    /// `tgun=KIND` (look= only, 2026-11-27): every turret fires the
    /// average gun of KIND (rifle, carbine, long, scatter) from the start
    /// (`Cmd::Arm(TURRET_DECK, ..)`, `Game::turret_gun`).
    tgun: Option<slime_mould::mould::guns::GunKind>,
    /// `tfam=FAMILY,..` (look= only, 2026-11-28): every standing turret,
    /// mortar, sprayer or hunter is the average design of the first
    /// family listed of its firing style (sentry, repeater, picket, flak,
    /// mortar, bombard, howitzer, sprayer, fan, hunter, lancer), to film
    /// the turret families (`turrets::Family`).
    tfam: Vec<slime_mould::mould::turrets::Family>,
    /// `card=A/B/..` (look= only, the command card's films, 2026-11-15):
    /// what the player does before frame N's picture, one step a frame
    /// (`headless::card_step`): main, build, tools, form, free, pick, fire,
    /// hold, a formation's name, and the building card's upgrade, demolish,
    /// switch.
    card: Vec<String>,
    /// None: the race world from noise.
    map: Option<String>,
    seed: u64,
    scale: usize,
    walkers: usize,
    /// Engine settings over the race world's (`gpu::set` keys, such as
    /// `tier=sleeper` or `alarm_keep=0.98`), in order.
    keys: Vec<(String, String)>,
    /// A campaign mission (`Reports/larder-campaign-2026-11-12/missions/NAME.txt`):
    /// its map, rules and tier, and its goal on the HUD (`mould::campaign`).
    mission: Option<String>,
    /// The mould's voice at the start (`voice=0` turns it off; K in the
    /// window).
    voice: bool,
    /// `crater=S`: game seconds of crater a hit lays (`Rules::crater`; 0
    /// turns the hole under fire off, to compare).
    crater: Option<f32>,
    /// `boss_look=NAME`: every mini-boss's look (`LumpLook`) whatever its
    /// kind, for the look's A/B (else `kind_look`).
    boss_look: Option<LumpLook>,
    /// `follow=boss`: the near view follows the first live mini-boss
    /// (its centre; the squad or `centre=` when there is none), for films
    /// of the look.
    follow_boss: bool,
    /// `scent=1`: open with the scent view on (F2 toggles it), for films.
    scent: bool,
    /// `aim=STRIKE,EVERY,SPREAD`: a shot's strike radius, game seconds
    /// between one soldier's shots, and aim spread, dish cells
    /// (`Rules::strike`, `shot_every`, `spread`): the look A/B of a
    /// scattered smaller strike against the round one.
    aim: Option<[f32; 3]>,
    /// `gun=KIND`, `gun=KIND:SEED`, `gun=roll` or `gun=roll:SEED`: the gun
    /// the first squad starts with (`mould::guns`): a kind's average
    /// (rifle, carbine, long, scatter), or one rolled for the planet's
    /// depth (`map=planet:DEPTH`, else 1). None: the standard rifle.
    gun: Option<String>,
    /// `ammo=N`: the first squad starts with the Nth load of test bullets
    /// (`input::bullet_load`, as Ctrl+H rolls them) for its gun. Or
    /// `ammo=ROUND`: those cards, in `rounds::parse`'s text (rolled bullets
    /// as `Ammo::word`), so a film can set each bullet's numbers.
    ammo: Option<String>,
    /// `core_pull=P`: how many times its own scent a soldier near the core
    /// lays (`Rules::core_pull`, the core defence; 0 turns it off, to
    /// compare). A tier's own core (`Tier::core`) wins.
    core_pull: Option<f32>,
    /// `own=1`: the player's own mould (`own_mould`, the gardeners, owner's
    /// card 2026-11-12 04:45Z) on the race world: a second mould, green, on
    /// the larder's crystal, which the soldiers sow and lay roads for
    /// (Sow E, Road Y) and which fights the enemy's by conversion. Shots fly
    /// over it. The GPU world's `garden`; its walkers share one birth pool
    /// with the enemy's until each side's cap is on the GPU.
    own: bool,
    /// `wade=W`: walkers touching a soldier that halve its speed
    /// (`Rules::wade`; 0 turns the slowdown in thick slime off).
    wade: Option<f32>,
    /// `sink=B`: how far into the slime a shot's blast is centred, in
    /// strike radii (`Rules::sink`; 0 centres it on the first slime cell).
    sink: Option<f32>,
    /// `spray=S[,SHARE]`: how long the slime a shot kills flies out of the
    /// hit, in seconds (`Rules::spray_secs`; 0 none), and the share of the
    /// kills that fly (`Rules::spray_share`, 1 all), for films and A/Bs.
    spray: Option<(f32, f32)>,
    /// `shake=K`: camera shake on blasts (the whole-game review's D6; the
    /// owner 11-15 21:41Z: "Let me see the video"), K times the normal
    /// strength; 1 in the game since 2026-11-20 (his card: "Turn them
    /// on"), 0 none (and `Args::default()`'s 0, for the tests).
    shake: f32,
    /// `hitstop=K`: the game holds still for a moment when a big blast
    /// lands (D6), K times the normal hold; 1 in the game since
    /// 2026-11-20, 0 none.
    hitstop: f32,
    /// Which of the 12-05 rock and cliff changes a generated planet is
    /// built with (`levelgen::Gen`, the game's by default): the
    /// Experiments rows `rock_shape`, `cliffs`, `rock_water` and `old_rock`, as the
    /// window keys `rock_bands`, `cliffs`, `wet_rock` and `slab_rock`
    /// (`experiments::set_window_key`).
    gen: slime_mould::mould::levelgen::Gen,
    /// A scarp's face stops shots and sight both ways, as before 12-05:
    /// the faces' marks come off the map before the world is built
    /// (`Map::solid_faces`). The Experiments row `shoot_down`, window key
    /// `solid_faces`.
    solid_faces: bool,
    /// `real=1`: a headless frame sequence steps the window's way, a
    /// frame's real seconds at a time from the first frame on, so a
    /// hit-stop shows as held frames (the frames' times are real time, not
    /// game time; `headless`).
    real: bool,
    /// `mass=M`: one walker's fight weight (`Rules::mass`); None follows the
    /// start walkers a cell (`Rules::mass_for`).
    mass: Option<f32>,
    /// `rounds=NAME` (or its cards, such as `thick+wide+blast`): the
    /// squad's loadout at the start, an index into `LOADOUTS`.
    round: usize,
    /// `bullet=SPEED`: dish cells a game second a shot flies
    /// (`Rules::bullet_speed`; 0 is the instant ray, to compare).
    bullet: Option<f32>,
    /// A roguelike run's level (`mould::run`): this round plays the run's
    /// current planet, with its upgrades. `run=SEED` starts a run on its
    /// first planet; the start menu's Run does too. `run=SEED:DEPTH`
    /// lands on planet DEPTH.
    run: Option<Run>,
    /// `dev=1`: the run's shop has the dev rows (jump planets, points,
    /// redraw cards); also the options page's Dev mode.
    dev: bool,
    /// `viewer=PLANET` (`viewer.cmd`): the slime viewer on that planet's
    /// slime (`viewer.rs`), with its panel; 0 is off.
    viewer: bool,
    /// `grow=SECS`: a run level's head start (`run::head_start`) set by
    /// hand, to compare (`grow=0` lands on a fresh slime).
    grow: Option<f32>,
    /// The gun range (`Run::range`; owner, 11-15 02:55Z: "a test
    /// environment ... where I can play with the guns and cards and
    /// bullets"): this round is the sandbox's, the squad armed from the
    /// range's armory (H opens it over the fight), with no time limit and a
    /// bank that does not run dry. `range=1` (or `range=SEED`) starts one.
    range: Option<Run>,
    /// `box=WORDS` (the gun range overhaul, 2026-12-01): the range's box
    /// (`range_box::Spec::parse`: preset, slime, ground, distance, squad,
    /// dummy, stand). A range round with none plays the default box, its
    /// slime at the far end.
    range_box: Option<slime_mould::mould::range_box::Spec>,
}

impl Args {
    /// `size=`'s factor on a run level's slime, 1 when not given.
    fn size(&self) -> f32 {
        self.size.unwrap_or(1.0)
    }
}

/// The gun range's clock (game seconds): ten hours, so it never ends on
/// time.
const RANGE_CAP: f32 = 36_000.0;
/// The gun range's starting bank: soldiers to buy without a thought.
const RANGE_BANK: f32 = 100_000.0;

/// A shot being drawn: its ray, whether it hit slime, and its age.
#[derive(Clone, Copy)]
struct Tracer {
    from: (f32, f32),
    to: (f32, f32),
    hit: bool,
    age: f32,
    /// The strike's radius, fine cells (`Shot::r`): a hit lights only
    /// what it kills (owner 20:22Z).
    r: f32,
    /// Seconds into the step's leg the drawn bullet reaches the hit, at
    /// its speed (`App::between`): its light waits for it.
    delay: f32,
    /// Aimed fire's heat when it was fired (`LeadRules`), or below 0 for
    /// a shot fired on auto: an aimed hit lands heavier (`aim_look`).
    hot: f32,
}

/// What the window keeps of each soldier beside the game: the way it
/// faces, its muzzle flash, and whether it was alive last frame.
#[derive(Clone, Copy)]
struct Look {
    facing: f32,
    /// The way its figure turns toward, a little each frame (`TURN_RATE`;
    /// a shot or a take still turns it at once).
    turn_to: f32,
    flash: f32,
    /// Seconds left of the pulse at its hands from its last take from a
    /// crystal (`Game::last_takes`, `TAKE` long).
    take: f32,
    at: (f32, f32),
    alive: bool,
    /// Its health and load at the last step seen (`step_notes`), the
    /// damage the slime has done since its last flinch, the seconds left
    /// of that flinch (`FLINCH` long) and the way the bite came from
    /// (building looks, 11-14: "a flinch and a brief light where slime
    /// bites, from the real damage").
    hp: f32,
    carry: f32,
    hurt: f32,
    flinch: f32,
    bite: f32,
    /// Seconds left of its health bar after its last hurt (`HURT_BAR`
    /// long; Look, 11-24): a soldier under `BAR_HP` always shows its bar.
    hit: f32,
    /// Seconds left of its gun's kick from its last shot (`KICK` long),
    /// the cast that shot carried (`Shot::cast`: its flash takes the
    /// payload's colour) and the shots it has fired, which vary each
    /// muzzle flash (gun look, 2026-11-15).
    kick: f32,
    cast: u8,
    shots: u32,
    /// Seconds since it fell (counting while it lies dead), which spreads
    /// its pool of blood over `POOL_GROW` (`Marks::fallen`).
    fallen: f32,
    /// What hurt it last (`Hurt`, Look A on the HUD side, 2026-11-24), the
    /// health that run of hurt took (hp; its bar shows it in the cause's
    /// colour, `hurt_colour`) and the seconds left of that (`CHIP`).
    cause: Hurt,
    chip: f32,
    chip_left: f32,
    /// Seconds left of the shove from its own squad's blast (`KNOCK`), and
    /// the way it was thrown (radians, away from the blast's middle).
    knock: f32,
    knock_dir: f32,
    /// Healing (owner 12-04, "Healing needs an animation"): the health a
    /// second it is gaining now (the steps' gains, fading over `MEND_FADE`
    /// once they stop).
    mend: f32,
}

/// How fast a soldier's healing light fades once its health stops rising
/// (seconds, the e-folding time).
const MEND_FADE: f32 = 0.3;

/// What took a soldier's health (Direction 11-24, Look A: "make each kind
/// of hurt readable on the soldier as it lands"), told apart from what the
/// game already keeps: the slime touching it (`Soldier::touching`), the
/// fire's heat where it stands (`Soldier::heat`), a Blast of the squad's
/// own whose kill disc holds it (`Rounds::pops`), a falling star that
/// landed on it (`StarRules::hurt`), else something else.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hurt {
    #[default]
    Bite,
    Fire,
    Blast,
    Star,
    Other,
}

/// How long the hurt's part of a health bar keeps its colour, seconds, and
/// how long a blast's shove lasts.
const CHIP: f32 = 1.2;
const KNOCK: f32 = 0.3;

impl Look {
    fn new(s: &slime_mould::mould::larder_world::Soldier) -> Look {
        Look { facing: -std::f32::consts::FRAC_PI_2, turn_to: -std::f32::consts::FRAC_PI_2, flash: 0.0, take: 0.0, at: (s.x, s.y), alive: s.alive, hp: s.hp, carry: s.carry, hurt: 0.0, flinch: 0.0, bite: 0.0, hit: 0.0, kick: 0.0, cast: 0, shots: 0, fallen: if s.alive { 0.0 } else { POOL_GROW }, cause: Hurt::Bite, chip: 0.0, chip_left: 0.0, knock: 0.0, knock_dir: 0.0, mend: 0.0 }
    }
}

/// What the window keeps of each building beside the game
/// (`Game::buildings` by index): where a turret's head or a pump's hose
/// points, the seconds left of a turret's last shot's kick and flash, of
/// a siren's call (`SIREN_CALL`) and of an outpost's flare as a load is
/// banked there (`BANKED`).
#[derive(Clone, Copy, Default)]
struct BuildingLook {
    facing: f32,
    shot: f32,
    call: f32,
    bank: f32,
}

/// How long a siren's call shows: its sound ring runs out to the alarm's
/// reach (`BuildRules::siren_r`) in this long and fades.
const SIREN_CALL: f32 = 0.7;
/// The slime's damage to a soldier, hp, that makes one flinch: a soldier
/// at the edge of a body flinches now and then, one wading in many times a
/// second (each walker touching bites `Rules::drain` a second).
const FLINCH_HP: f32 = 3.0;
/// How long a flinch lasts, seconds.
const FLINCH: f32 = 0.2;
/// How long a soldier's health bar shows after it is hurt, seconds, and
/// the share of its health under which the bar always shows (polish review
/// 11-23, finding 5: from under 95%, a big squad wore a bar on every
/// soldier most of the fight; the squad's health is on its tile).
const HURT_BAR: f32 = 2.0;
const BAR_HP: f32 = 0.7;
/// How long a fallen soldier's pool of blood takes to spread, seconds
/// (`Marks::fallen`; the owner's playtest 2026-11-18 16:12Z).
const POOL_GROW: f32 = 2.5;

/// The camera shake's wobble at full trauma, screen pixels, and how fast
/// the trauma falls, a second (`App::shake`; D6, 11-15).
const SHAKE_PX: f32 = 12.0;
const SHAKE_FALL: f32 = 2.2;

/// **Feel a blast** (the whole-game review's D6, 11-15: camera shake and
/// hit-stop, on in the game since 2026-11-20, `shake=0 hitstop=0` off):
/// each blast since
/// `felt` adds to the shake by its size (its kills over 150 and its throw
/// over 400, up to 1), 0.12 to 0.72 of a full shake at `shake=1` (a bomb
/// of 6 kills and 80 thrown, size 0.24, adds 0.26); the biggest, if at
/// least a fifth of full size and none in the last 0.6 s, holds the game
/// still for 0.05 to 0.12 s at `hitstop=1` (that bomb: 0.067 s, two frames
/// at 30). Plain hits do neither: in a fight every volley would.
fn feel(pops: &[slime_mould::mould::rounds::Pop], felt: &mut u64, trauma: &mut f32, stop: &mut f32, stop_cool: &mut f32, (shake, hold): (f32, f32)) {
    let mut big = 0.0f32;
    for p in pops.iter().rev().take_while(|p| p.tick > *felt) {
        // The plain bullet's pop (a modifier on the rifle, 2026-11-22) is
        // a shot's hit grown, not a blast: no shake, or a squad of nine
        // with a lone Wide shook the screen every volley.
        if p.payload == slime_mould::mould::rounds::Card::Plain {
            continue;
        }
        let size = (p.killed as f32 / 150.0 + p.flung as f32 / 400.0).min(1.0);
        *trauma = (*trauma + shake * (0.12 + 0.6 * size)).min(1.0);
        big = big.max(size);
    }
    if let Some(p) = pops.last() {
        *felt = (*felt).max(p.tick);
    }
    if hold > 0.0 && big >= 0.2 && *stop_cool <= 0.0 {
        *stop = hold * (0.05 + 0.07 * big);
        *stop_cool = 0.6;
    }
}

/// How long a turret's kick and muzzle flash last, seconds.
const TURRET_SHOT: f32 = 0.16;
/// How fast a turret's head turns toward its aim between shots, radians a
/// second (it snaps to the shot's line when it fires, so the shot always
/// leaves the barrels).
const TURRET_TURN: f32 = 5.0;

struct App {
    args: Args,
    window: Option<Arc<Window>>,
    /// The mouse cursor's looks, made when the window opens (`cursor.rs`).
    cursors: Option<cursor::Cursors>,
    pixels: Option<Pixels<'static>>,
    /// The window's GPU (pixels'), or the headless run's.
    gpu: Option<(wgpu::Device, wgpu::Queue)>,
    game: Option<Game<GpuWorld>>,
    /// The map's name on the title and the replay's file name.
    name: String,
    /// Each crystal's charge at the start (for the hover's share left).
    charge0: Vec<f32>,
    view: Option<View>,
    /// Each boss lump's centre as drawn, eased frame to frame
    /// (`ease_lump_at`).
    lump_at: [Option<(f32, f32)>; slime_mould::world::view::MAX_LUMPS],
    /// Each boss lump's centre and radius as last drawn on the ground, so
    /// a pouncer in the air (`lift` above 0) is drawn on the line from
    /// where it left the ground to where it lands, at its take-off size.
    /// Mid-flight the world's readout of its lump lagged at the start and
    /// its member count fell to about 10, so the cast shadow sat at the
    /// take-off point the size of a pea (the mini-boss look thread, 12-02,
    /// run 1795038793:1 at 33 s).
    lump_ground: [Option<((f32, f32), f32)>; slime_mould::world::view::MAX_LUMPS],
    /// Each lump's roll so far (`LumpBody::roll`): where it last stood and
    /// the distance it has rolled since it appeared, in cells.
    lump_roll: [Option<((f32, f32), f32)>; slime_mould::world::view::MAX_LUMPS],
    /// A mortar's shell in the air (`Bosses::shells`, kind bits 5: the
    /// Mortar and the Siege), by its lump: the tick it was first seen, where
    /// it left, its flight in ticks and its length. It is drawn on that
    /// line by its time with a lift of sin(pi x progress), so it casts its
    /// shadow off itself as the leap does (`lump_cast`): Scott 12-02
    /// 23:24Z, the Siege's shell "doesn't look clearly like it's going over
    /// the wall". The world's readout of a lump in flight lags at the start
    /// (`lump_ground`), so not from that.
    shell_arc: [Option<ShellArc>; slime_mould::world::view::MAX_LUMPS],
    camera: Camera,
    controls: Controls,
    /// The squad mode's input (`mode=squads`), None in the RTS round.
    sq: Option<SquadInput>,
    hud: Hud,
    canvas: Option<Canvas>,
    canvas_pass: Option<CanvasPass>,
    /// The view's buffer drawn straight to the window (`blit`, 11-22).
    blit: Option<blit::Blit>,
    marks: Marks,
    /// The look's ground field (`look::ground`), refreshed once a game
    /// second and when a wall goes up.
    ground: Option<wgpu::Buffer>,
    ground_at: f32,
    ground_walls: u32,
    /// The ground buffer's codes as last written, and the cells a timed
    /// refresh reads (`refresh_ground`).
    codes: Vec<u32>,
    live: Live,
    /// The dish's wall cells as the ground last drew them: a wall going
    /// up is the cells that differ.
    wall_mask: Vec<bool>,
    /// The ground refreshes this game (a read started, a read taken): how many, their summed
    /// and longest ms, and the longest read-back (the bench prints them).
    ground_cost: (u32, f64, f64, f64),
    /// Each crystal cell's depth in its crystal (`look::crystal_depth`),
    /// worked out once a world: the crystals keep their cells, and the
    /// depth was most of each ground rebuild (3.9-6.1 ms on the cloud CPU).
    /// On the water cells, the river's current instead (`look::add_flow`),
    /// the same byte of the ground's code.
    depth: Vec<u8>,
    looks: Vec<Look>,
    blooks: Vec<BuildingLook>,
    tracers: Vec<Tracer>,
    /// This frame's point lights (bullets, bursts, muzzles, lodged casts),
    /// filled with the marks (`draw.rs`).
    lights: Vec<Light>,
    /// This frame's doors for the look (`draw::doors`).
    doors: Vec<slime_mould::world::view::Door>,
    paused: bool,
    menu_paused: bool,
    /// The loadout panel (`open_loadouts`): paused before it, and the
    /// loadout its squad used, so closing changes only what was picked.
    field_paused: bool,
    field_was: usize,
    fast: bool,
    /// Each step's GPU ticks spread over the frames until the next step is
    /// due (`GpuWorld::spread`, 2026-11-12); `spread=0` records them all on
    /// the step's frame, as before.
    spread: bool,
    /// Game seconds owed to the game (the accumulator).
    owed: f32,
    /// The end's beat (`ending::Beat`), in the window; None in a headless
    /// run, whose end card is at once.
    beat: Option<ending::Beat>,
    /// The camera's shake, 0-1 (`shake=`; D6): each blast adds to it by
    /// its size, it falls by `SHAKE_FALL` a second, and the camera wobbles
    /// by its square (`shake`).
    trauma: f32,
    /// The window's real seconds, for the shake's wobble.
    clock: f32,
    /// Starfall's look (`App::marks`): the game tick last drawn and the
    /// clock when it began (to carry a fall on between ticks), and the
    /// falls landed that have shaken the camera.
    star_tick: (u64, f32),
    star_felt: u32,
    /// The laid mines' looks (`App::marks`): each mine's place, the clock
    /// when it was first drawn (its lay cue) and its lamp's blink phase,
    /// and the clock last drawn.
    mine_looks: Vec<((f32, f32), f32, f32)>,
    mine_clock: f32,
    /// A hit-stop (`hitstop=`; D6): real seconds the game holds still, and
    /// until another may start.
    stop: f32,
    stop_cool: f32,
    /// The newest blast's tick already felt (`feel`).
    felt: u64,
    /// How far into the next step a headless picture is taken, 0-1 (it
    /// draws whole steps; `between`), or None in the window.
    sub: Option<f32>,
    last_frame: Instant,
    /// Auto's World detail, stepping down while frames run long
    /// (`autodetail`, 2026-11-24).
    auto_detail: autodetail::AutoDetail,
    shift: bool,
    /// The soldier the last build with nobody selected sent (`builders`):
    /// Shift + another build queues on it.
    last_sent: Option<usize>,
    ctrl: bool,
    /// Alt held (2026-11-28): every building shows its health bar and
    /// number, whole or not (`draw.rs`), as an RTS shows them.
    alt: bool,
    /// The game tick the selected wall's wear was last read
    /// (`Game::wall_check`, `squad_frame`).
    wall_read: u64,
    /// The larder is selected (a click on it with no soldier picked): its
    /// card shows, and right click sets its rally point.
    larder_sel: bool,
    /// The building selected (a click on it with no soldier or squad;
    /// owner 2026-11-15 19:51Z, option b): the panel shows its state and
    /// the card its actions (`App::building_card`).
    building_sel: Option<usize>,
    /// **Repair mode** (owner 2026-12-05 06:29Z: "I thought we were
    /// making it a hud button? Isn't that what the games it modeled
    /// did?"): the top bar's wrench or I, as Command & Conquer's. While on,
    /// a left click on a hurt building sets it repairing (again stops it),
    /// every building shows its health bar, and a right click or Esc ends
    /// it (`App::repair_click`). The building card's Repair stays.
    repair_mode: bool,
    /// Alerts already given: crystals dry, the core taken, the larder
    /// robbed (game second), out of food.
    dry: Vec<bool>,
    core_told: bool,
    /// The crystal hearts' turns told (`origin.rs`): hearts formed,
    /// gathering the last stand, hearts broken.
    origin_told: (u32, bool, u32),
    /// Starfall's falls landed and cores dropped already told (`starfall.rs`).
    drops_told: (u32, u32),
    /// The run's one-time Starfall hint (`StarHint`).
    star_hint: StarHint,
    /// First-sight hints for the slime's later threats (`hints.rs`).
    hints: hints::Hints,
    /// Field notes' finds (`field_notes.rs`).
    notes: field_notes::Notes,
    /// Living card art (`card_dish`, 2026-12-01): the shop's dish, the
    /// row it follows, and whether building it failed (then the cards
    /// keep their icons for the session).
    card_dish: Option<card_dish::CardDish>,
    dish_want: Option<card_dish::Want>,
    dish_failed: bool,
    /// The shop's rows' cards (`card_dish_frame`), the hand's names they
    /// were read for, and each card's still in its dish place.
    dish_cards: Vec<Option<rounds::Card>>,
    dish_names: Vec<String>,
    dish_stills: Vec<(rounds::Card, u32)>,
    /// Discovery 2 (`field_notes.rs`): a find's card in the corner, the
    /// cut of the fight still to take (the combo and where), the buffer it
    /// is kept in and the combo whose cut is to be saved next frame.
    note_toast: Option<field_notes::Toast>,
    note_snap: Option<(slime_mould::mould::larder_world::combos::Combo, (f32, f32))>,
    note_keep: Option<wgpu::Buffer>,
    note_save: Option<slime_mould::mould::larder_world::combos::Combo>,
    /// The broken mould (`Rules::broken`) told.
    broken_told: bool,
    /// Raids the HUD has told of (`Game::raids`).
    raids_told: usize,
    robbed_at: Option<f32>,
    stolen: f32,
    broke: bool,
    /// Seconds left of the larder's flare (`BANKED`), set by a carrier
    /// banking there (`step_notes`).
    banked: f32,
    /// Frame times (ms) since the last report, and when it was.
    frame_ms: Vec<f32>,
    steps: u32,
    /// Steps finished on a frame once their results were in, and those
    /// finished only when the next step was due (the bench prints both).
    finished: (u32, u32),
    /// The game tick of the last step whose notes the window took (the
    /// kit, the rounds' casts, the shots' marks; `App::catch_up`).
    seen: u64,
    report_at: Instant,
    saved: bool,
    /// The play log (`mould::playlog`, whole-game review W13, 11-15): a
    /// file a round in `play-logs/` beside the game, a line a game second,
    /// in the window only (not the headless films) and not for the dish
    /// behind the start menu. The path, the writer, the last second
    /// written, whether the end is written, and the notes dropped (F9).
    log_notes: u32,
    /// F9's and the autosave's saves in play (`resume.rs`, 2026-11-30).
    saves: resume::Saves,
    log_path: Option<String>,
    playlog: slime_mould::mould::playlog::Playlog,
    log_sec: u64,
    log_ended: bool,
    /// The gun's cards as the log last named them (`App::log_loadout`): a
    /// change mid-round (H in free play, the range's armory) writes a
    /// `gun t=..` line.
    log_gun: String,
    /// `Game::trained` at the last frame: a rise is a recruit that finished
    /// its training (`Rules::recruit_time`), alerted then.
    trained_seen: u32,
    /// **The frame's parts for the play log** (performance thread,
    /// 2026-11-22): each window frame's ms in the game's steps, the
    /// sound, preparing the HUD and marks, waiting for the swap chain's
    /// next image (vsync, or the GPU still busy with earlier frames),
    /// recording the view, and submitting and presenting. Written as a
    /// `frames` line beside each second's line, with the window's size and
    /// zoom, because the owner's logs of 11-22 showed frames of 35 to 50
    /// ms in play while the bench at 1280 x 800 timed 5, and the log could
    /// not say which part had grown.
    log_parts: Vec<[f32; 6]>,
    /// The command card shows the build page (Q).
    build_page: bool,
    round: usize,
    /// The planet's depth this game (`map=planet:DEPTH`, else 1), and the
    /// test guns (Shift+H) and bullet loads (Ctrl+H) rolled so far.
    planet_depth: u32,
    /// The planet's music and air (`sound::score`): its biome's mood, or
    /// the meadow's on a map that is not a generated planet.
    planet_mood: slime_mould::sound::Mood,
    gun_rolls: u32,
    ammo_rolls: u32,
    tools_page: bool,
    /// The command card shows the Formation page (squad mode, T).
    form_page: bool,
    /// What each held soldier fires once Hold fire is let go (the squad
    /// mode's Hold fire toggle, 2026-11-21): the stance it had, or the one
    /// the fire button picked while it held. A soldier on hold fire with
    /// none here goes back to defend.
    unheld: std::collections::HashMap<usize, Stance>,
    /// The mission being played, and the last game second it followed.
    mission: Option<Tracker>,
    mission_sec: u64,
    /// The speaker (`slime_mould::sound`), or `None` where the build or the
    /// machine has none: the window then plays silent.
    speaker: Option<sound::Output>,
    listener: Option<WorldListener>,
    /// O turns sound off and on (on by default).
    sound_on: bool,
    /// The headless run's recording: its voice bank and samples.
    tape: Option<(VoiceBank, Vec<f32>)>,
    /// Listener time a frame, microseconds, since the last report.
    hear_us: Vec<f32>,
    /// The start menu, while it is up (`menu.rs`), over a live sandbox
    /// round; and, while a round it started plays, the menu kept for Main
    /// menu (on the options as they were left).
    menu: Option<StartMenu>,
    parked: Option<StartMenu>,
    /// The command line's round before the default shape, and whether it
    /// chose the mould (`shape=`, `walkers=`): what the menu's picks build
    /// on. None in the headless runs, which have no menu to go back to.
    base: Option<(Args, bool)>,
    /// Experiments picked on the pause menu that wait for the next round
    /// (`experiments::pick_experiment`): switch key, choice.
    exp_next: Vec<(&'static str, &'static str)>,
    /// What the round had for each engine setting or rule a live
    /// Experiments pick changed (`App::pick_live`), for a pick back.
    exp_base: Vec<(String, f32)>,
    /// The roguelike run under way, between its levels too (`args.run` is
    /// the level being played; this is the run itself, in the shop).
    run: Option<Run>,
    /// A run under way kept aside while an endless game plays in `run`
    /// (`StartEvent::Endless`), back when it ends; its saves are left
    /// alone meanwhile (`App::endless_on`).
    held_run: Option<Run>,
    /// The main menu's gun range armory, set aside while the range plays
    /// a run's shop (`App::open_shop_range`).
    dev_range: Option<Run>,
    /// The gun range's armory, between rounds too (`args.range` is the
    /// one the round was armed from).
    range: Option<Run>,
    /// A card on the shelf tried on while it is picked (`menu::Trial`):
    /// the shop shows its copy of the run, never saved or landed.
    trial: Option<menu::Trial>,
    /// The shop's hidden test fights, the shown gun's and those kept
    /// (`testfight.rs`), newest first.
    test_fights: Vec<testfight::Fights>,
    /// The gun range's plain rifle, fought hidden in the player's box:
    /// the 10 its DPS is measured against (`rangebox::Rifle`, 12-03).
    range_rifle: Vec<testfight::Fights>,
    /// The armory is up over a live range round (the start menu's shop
    /// page, the round paused under it), not the menu over its dish
    /// (`App::set_armory`).
    armory: bool,
    /// The minimap's switch (M) while the armory hides it.
    armory_minimap: bool,
    result: Result<(), String>,
    /// What this PC has seen of the game's "what is new" list, and the
    /// last build played here (`build::news`): read from the settings
    /// file when a window opens (`main`), never saved by the no-window
    /// films and tests, which must not mark the owner's news as read.
    memory: slime_mould::build::news::Memory,
    /// The slime viewer (`viewer=`), and the tweaks file it saves, which
    /// the window reads at every round (`tweaks::Tweaks`; empty in the
    /// films and tests, which play the game's own).
    viewer: Option<viewer::Viewer>,
    /// The gun range's box and stats panel (`rangebox.rs`), while a range
    /// round plays.
    range_box: Option<rangebox::RangeBox>,
    /// The round's fight counters for the pause menu's Shots page and the
    /// end card's Shots tab (the gun range overhaul, 2026-12-01): every
    /// round but the gun range's box, which keeps its own.
    run_tally: Option<slime_mould::mould::larder_world::tally::FightTally>,
    tweaks: slime_mould::world::tweaks::Tweaks,
    /// The slime this round plays, by the name the tweaks file gives it:
    /// a rung's (`drifter`) or one of the owner's own (`custom NAME`), on
    /// a run planet the tweaks file's `planet N` pick over the ladder's.
    slime: Option<String>,
    /// The run's save file (`run::SAVE_HEAD`; `run_save_path`), written
    /// whenever the run changes and on quitting (`App::save_run`): None in
    /// the no-window films, tests and bots, which must never touch the
    /// owner's run.
    run_file: Option<std::path::PathBuf>,
    /// The text last written there, so an unchanged run is not rewritten.
    run_saved: String,
    /// The planet's landing card (`ui::Intro`) and the game time it first
    /// showed (`INTRO_SECS`, `draw`).
    intro: Option<(slime_mould::world::ui::Intro, f32)>,
    /// When the player first pressed a key or a button over the landing
    /// card (`App::intro_seen`): from then it fades over `INTRO_GONE` of
    /// real time, so it is gone once play starts but stays readable until
    /// then (owner, 2026-11-26: "should go away when you start pressing
    /// buttons"). Real time, not game time, so a first press that pauses
    /// still clears it.
    intro_seen: Option<std::time::Instant>,
    /// Frames left before a run lands on its next planet (`menu::landing_frame`):
    /// the shop's landing card is drawn first, so the click shows at once.
    landing_due: Option<u8>,
    /// The first minute's coaching (`draw::Coach`).
    coach: draw::Coach,
    /// Whether the run's planet is saved mid-game, for the run as it
    /// was when last asked (its seed, depth and the save's text): the main
    /// menu's Run row says "under way" (Look D, 11-24). Kept so the menu
    /// does not read the planet's save every frame.
    run_mid: Option<((u64, u32, usize), bool)>,
    /// When the run was last checked against the file (`App::autosave`).
    run_checked: Option<Instant>,
}

/// The play log header's words for a round's keys: the switches off their
/// default, and every key given over the default game (the shape's own
/// are the default game; the rest are the command line's and the menu's).
fn log_keys(keys: &[(String, String)]) -> Vec<(&'static str, String)> {
    let (_, shape) = shape_keys(DEFAULT_SHAPE).expect("the default shape");
    let given: Vec<String> = keys.iter().filter(|(k, v)| !shape.iter().any(|(n, x)| n == k && x == v)).map(|(k, v)| format!("{k}={v}")).collect();
    vec![("switches", slime_mould::build::switches::log_word(keys)), ("keys", if given.is_empty() { "none".into() } else { given.join(",") })]
}

impl App {
    fn new(args: Args) -> Self {
        let mut app = App {
            memory: slime_mould::build::news::Memory::unsaved(),
            name: args.map.clone().unwrap_or_else(|| "noise".into()),
            round: args.round,
            planet_depth: 1,
            planet_mood: slime_mould::sound::Mood::Meadow,
            gun_rolls: 0,
            ammo_rolls: 0,
            run: args.run.clone(),
            held_run: None,
            dev_range: None,
            range: args.range.clone(),
            armory: false,
            trial: None,
            test_fights: Vec::new(),
            range_rifle: Vec::new(),
            armory_minimap: false,
            args,
            window: None,
            cursors: None,
            pixels: None,
            gpu: None,
            game: None,
            charge0: Vec::new(),
            view: None,
            lump_at: [None; slime_mould::world::view::MAX_LUMPS],
            lump_ground: [None; slime_mould::world::view::MAX_LUMPS],
            lump_roll: [None; slime_mould::world::view::MAX_LUMPS],
            shell_arc: [None; slime_mould::world::view::MAX_LUMPS],
            camera: Camera::new((512, 320), (1280, 800)),
            controls: Controls::new(0),
            sq: None,
            hud: Hud::new(),
            canvas: None,
            canvas_pass: None,
            blit: None,
            marks: Marks::default(),
            ground: None,
            ground_at: 0.0,
            ground_walls: 0,
            codes: Vec::new(),
            live: Live::default(),
            wall_mask: Vec::new(),
            ground_cost: (0, 0.0, 0.0, 0.0),
            depth: Vec::new(),
            looks: Vec::new(),
            blooks: Vec::new(),
            tracers: Vec::new(),
            lights: Vec::new(),
            doors: Vec::new(),
            paused: false,
            menu_paused: false,
            field_paused: false,
            field_was: 0,
            fast: false,
            spread: true,
            owed: 0.0,
            beat: None,
            trauma: 0.0,
            clock: 0.0,
            star_tick: (0, 0.0),
            star_felt: 0,
            mine_looks: Vec::new(),
            mine_clock: 0.0,
            stop: 0.0,
            stop_cool: 0.0,
            felt: 0,
            sub: None,
            last_frame: Instant::now(),
            auto_detail: Default::default(),
            shift: false,
            last_sent: None,
            ctrl: false,
            alt: false,
            wall_read: 0,
            larder_sel: false,
            building_sel: None,
            repair_mode: false,
            dry: Vec::new(),
            core_told: false,
            origin_told: (0, false, 0),
            drops_told: (0, 0),
            star_hint: StarHint::default(),
            hints: hints::Hints::default(),
            notes: field_notes::Notes::default(),
            card_dish: None,
            dish_want: None,
            dish_failed: false,
            dish_cards: Vec::new(),
            dish_names: Vec::new(),
            dish_stills: Vec::new(),
            note_toast: None,
            note_snap: None,
            note_keep: None,
            note_save: None,
            broken_told: false,
            raids_told: 0,
            robbed_at: None,
            stolen: 0.0,
            broke: false,
            banked: 0.0,
            frame_ms: Vec::new(),
            steps: 0,
            finished: (0, 0),
            seen: 0,
            report_at: Instant::now(),
            saved: false,
            log_path: None,
            playlog: Default::default(),
            log_sec: 0,
            log_ended: false,
            log_notes: 0,
            saves: Default::default(),
            log_gun: String::new(),
            trained_seen: 0,
            log_parts: Vec::new(),
            build_page: false,
            tools_page: false,
            form_page: false,
            unheld: std::collections::HashMap::new(),
            mission: None,
            mission_sec: 0,
            speaker: None,
            listener: None,
            sound_on: true,
            tape: None,
            hear_us: Vec::new(),
            menu: None,
            parked: None,
            base: None,
            exp_next: Vec::new(),
            exp_base: Vec::new(),
            result: Ok(()),
            tweaks: Default::default(),
            slime: None,
            run_file: None,
            run_saved: String::new(),
            intro: None,
            intro_seen: None,
            landing_due: None,
            coach: draw::Coach::default(),
            run_mid: None,
            run_checked: None,
            viewer: None,
            range_box: None,
            run_tally: None,
        };
        if app.args.viewer {
            app.tweaks = slime_mould::world::tweaks::Tweaks::load();
            app.viewer = Some(viewer::Viewer::new(&app.tweaks));
        }
        app
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, msg: String) {
        eprintln!("larder-world: {msg}");
        self.result = Err(msg);
        event_loop.exit();
    }

    /// A new round on the map named in `args` (or the noise world).
    fn start(&mut self) -> Result<(), String> {
        // A gun range box replaced (F5, F7, new gear) is no round to
        // replay: each wrote a replay file.
        if self.range_box.is_none() {
            self.save_replay();
        }
        // The pause menu's picks that wait for a new round (2026-11-19).
        self.take_experiments();
        // A switch's window keys (`win:NAME`, the Experiments tab's picks
        // and `try=`) over the command line's own, each round: the round's
        // args are built afresh from the command line (`round_args`), so a
        // pick turned back leaves nothing behind. A pick on the pause menu
        // that waits for this round (`take_experiments`) is not: the keys
        // only switches set go back to the window's own first.
        let plain = Args::default();
        for name in experiments::WINDOW_KEYS {
            experiments::reset_window_key(&mut self.args, &plain, name);
        }
        for (k, v) in self.args.keys.clone() {
            if let Some(name) = k.strip_prefix(WINDOW_KEY) {
                experiments::set_window_key(&mut self.args, name, &v)?;
            }
        }
        let Some((device, queue)) = &self.gpu else { return Ok(()) };
        let a = &self.args;
        // own=1 on the noise world is the gardeners' race world; on a map,
        // or a mission with `own` (mission 8), the garden goes on the map
        // (`GpuWorld::garden_on_map`), which sets its own species keys over
        // the race settings and the tier's.
        let on_map = a.mission.is_some() || a.map.is_some();
        let mut s = if a.own && !on_map { garden_settings(a.seed, a.scale, a.walkers) } else { race_settings(a.seed, a.scale, a.walkers) };
        // The tier whose core the game plays (`Tier::core`, read by
        // `Game::with_tier`): the mission's, or a `tier=` key's (the last).
        let mut core_tier = None;
        // A run's level is a mission the run writes (`run::Level`), its
        // ground a hand-made map by name or, from the level generator, a
        // made one.
        let level = a.run.as_ref().map(Run::level);
        // The gun range's box (`range_box`, 2026-12-01): every range round
        // plays one, the default if none was set.
        // Its soldiers are the ones the player has (the owner, 12-03:
        // "I can just add soldiers through the normal HUD button, although
        // the reset shouldn't get rid of all of them"): the most the box
        // on screen had, bought ones included, carried into the next.
        let kept = self.range_box.as_ref().map(rangebox::RangeBox::army);
        let boxed = a.range.as_ref().map(|_| a.range_box.unwrap_or_default()).map(|b| slime_mould::mould::range_box::Spec { squad: kept.unwrap_or(b.squad), ..b });
        let mission = match (&level, &a.mission) {
            (Some(l), _) => Some(l.mission.clone()),
            (None, Some(name)) => {
                let path = slime_mould::build::root().join(format!("Reports/larder-campaign-2026-11-12/missions/{name}.txt"));
                Some(Mission::parse(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)?)
            }
            (None, None) => None,
        };
        // A run's slime is shape C (the owner's default slime, 11-12: its
        // shared food, withering, panic and charge) with the tier's keys over
        // it, and C's slots grown with the level's walkers. Until 11-15 a run
        // played the bare race keys (shape A's), as a mission keeps its own
        // mould; that slime shed nine tenths of its walkers in its first
        // minute on every planet (the slime-enemy thread found why).
        if let Some(l) = &level {
            run_shape(&mut s, l.walkers * a.size(), l.curve)?;
        } else if let Some(b) = &boxed {
            // The box's slime is a run's (shape C at the box planet's
            // toughness), its walkers the preset's.
            run_shape(&mut s, 1.0, b.curve)?;
            s.walkers = b.preset.walkers();
            s.capacity = s.walkers * 5 / 2;
        }
        // The food the planet's slime eats to build a surge (`run::surge_food`).
        let surge_food = level.as_ref().map(|l| slime_mould::mould::run::surge_food(l.curve, l.walkers * a.size()));
        // The slime: the mission's tier, unless the tweaks file puts
        // another on this run planet (`planet N = SLIME`) or the viewer
        // shows one of the owner's own; a custom plays its base tier with
        // its own tweaks (`tweaks::Tweaks::custom`, 11-21).
        let ladder = mission.as_ref().and_then(|m| m.tier.clone());
        let picked = match (&self.viewer, &level) {
            (Some(vw), _) => vw.slime.clone(),
            (None, Some(l)) => self.tweaks.planet(l.depth).map(str::to_string),
            _ => None,
        };
        let slime = picked.filter(|n| self.tweaks.base_of(n).is_some()).or(ladder).or_else(|| boxed.map(|b| b.tier.name().to_string()));
        let base = slime.as_deref().map(|n| self.tweaks.base_of(n).map_or(n.to_string(), |t| t.name().to_string()));
        // A ladder name not built yet (drifter, sprawler, trunk) plays
        // the plain mould, and says so.
        if let Some(t) = base.as_deref() {
            match Tier::from_name(t) {
                Some(tier) => {
                    tier.settings(&mut s)?;
                    // In a run, what the tier does to you over its own keys
                    // (`run::does_to_you`).
                    if level.is_some() || boxed.is_some() {
                        for &(k, v) in slime_mould::mould::run::does_to_you(tier).keys {
                            slime_mould::gpu::set(&mut s, k, v)?;
                        }
                    }
                    core_tier = Some(tier);
                }
                None => eprintln!("larder-world: tier {t} is not built yet; the plain mould plays"),
            }
        }
        // The run's relics' engine keys (`Run::engine_keys`: Fever's
        // trail), over the planet's and the tier's.
        if let Some(r) = a.run.as_ref() {
            for (k, v) in r.engine_keys() {
                slime_mould::gpu::set(&mut s, k, v)?;
            }
        }
        let made = match level.map(|l| l.ground) {
            Some(RunGround::Made(m)) => Some(*m),
            Some(RunGround::Endless { seed }) => Some(slime_mould::mould::endless_map::map(seed)),
            _ => boxed.map(|b| slime_mould::mould::range_box::map(&b)),
        };
        let made = made.map(|mut m| {
            if a.solid_faces {
                m.solid_faces();
            }
            m
        });
        // Engine keys last, over the race world's and the mission's tier
        // (`set:` keys are the game's rules, set below).
        for (k, v) in a.keys.iter().filter(|(k, _)| !k.starts_with(RULE_KEY) && !k.starts_with(WINDOW_KEY)) {
            slime_mould::gpu::set(&mut s, k, v)?;
            if k == "tier" {
                core_tier = Tier::from_name(v);
            }
        }
        // The slime viewer's tweaks to this slime's walk (`slime TIER KEY`
        // in the tweaks file), over everything; the viewer keeps the
        // values under them for its Reset.
        if let Some(vw) = self.viewer.as_mut() {
            vw.engine0 = viewer::ENGINE_KEYS.iter().filter_map(|(k, _, _)| Some((*k, viewer::engine_get(&s, k)?))).collect();
        }
        // The name the tweaks file keys this slime by: the round's slime,
        // unless a `tier=` key put another tier in.
        let who: Option<String> = match core_tier {
            Some(t) if base.as_deref() == Some(t.name()) => slime.clone(),
            Some(t) => Some(t.name().to_string()),
            None => None,
        };
        if let Some(w) = who.as_deref() {
            for (tier, k, v) in self.tweaks.slime.iter().filter(|(tier, _, _)| tier == w) {
                if let Err(e) = slime_mould::gpu::set(&mut s, k, &format!("{v}")) {
                    eprintln!("larder-world: the tweaks file's slime {tier} {k}: {e}");
                }
            }
        }
        // The range's dummy sits still (its walkers take no step) and never
        // bites (`Rules::drain` 0, below).
        if boxed.is_some_and(|b| b.dummy) {
            slime_mould::gpu::set(&mut s, "step", "0")?;
        }
        let mut walkers = s.walkers;
        let own = a.own || mission.as_ref().is_some_and(|m| m.own);
        let map_name = mission.as_ref().map(|m| m.map.clone()).or_else(|| a.map.clone());
        // The planet's depth (`map=planet:DEPTH`), what a rolled gun
        // (`gun=roll`, Shift+H) is rolled for.
        let mut depth = 1;
        let mut mood = slime_mould::sound::Mood::Meadow;
        let world = match &map_name {
            _ if made.is_some() => GpuWorld::with_map(device, queue, s, a.scale, made.as_ref().expect("a made map")),
            None if own => GpuWorld::garden(device, queue, s, a.seed, a.scale, a.walkers)?,
            Some(name) => {
                let dir = slime_mould::build::root().join("Reports/larder-maps-2026-11-11/maps");
                let (dir, name) = match name.rsplit_once('/') {
                    Some((d, n)) => (PathBuf::from(d), n.to_string()),
                    None => (dir, name.clone()),
                };
                // `planet`, `planet:DEPTH` or `planet:DEPTH:SEED`: a
                // generated planet (`mould::levelgen`), from `seed=`.
                // Built with the Experiments tab's rock and cliff choices
                // (`Args::gen`).
                let mut m = match slime_mould::mould::levelgen::spec_with(&name, a.seed, a.gen) {
                    Some(made) => {
                        let (p, m) = made?;
                        depth = p.depth;
                        mood = slime_mould::sound::Mood::of(p.biome);
                        m
                    }
                    None => Map::load(&dir, &name)?,
                };
                if a.solid_faces {
                    m.solid_faces();
                }
                // A run's walkers go on the planet's open cells
                // (`run::open_scale`), not its whole area.
                let mut s = s;
                if a.run.is_some() {
                    let open = slime_mould::mould::run::open_scale(&m);
                    s.walkers = ((s.walkers as f32) * open).round().max(1.0) as _;
                    s.capacity = ((s.capacity as f32) * open).round().max(s.walkers as f32) as _;
                    walkers = s.walkers;
                }
                // Plants (11-14): the stand-in on a map without its own,
                // until levelgen writes each biome's (`plants=0` off).
                if s.plants {
                    slime_mould::mould::plants::stand_in(&mut m, a.seed as u32, 1.0);
                }
                if own {
                    // `walkers=` a side, as on the noise world.
                    walkers = 2 * slime_mould::mould::own_mould::garden_map_on(&m, a.walkers)?.1;
                    GpuWorld::garden_on_map(device, queue, s, a.scale, &m, a.walkers)?
                } else {
                    GpuWorld::with_map(device, queue, s, a.scale, &m)
                }
            }
            None => GpuWorld::new(device, queue, s, a.scale),
        };
        let mut rules = mission.as_ref().map_or_else(Rules::default, |m| m.rules(Rules::default()));
        // The run's upgrades over the level's rules.
        if let Some(r) = &a.run {
            r.rules(&mut rules);
        }
        if let Some(f) = surge_food {
            rules.surge_food = f;
        }
        // The gun range: no clock to beat and a bank that never runs dry,
        // so soldiers can always be bought (B) and the round never ends on
        // time or a wiped squad.
        if a.range.is_some() {
            rules.cap = RANGE_CAP;
            rules.start_bank = rules.start_bank.max(RANGE_BANK);
        }
        // The box: its squad on the line, what its slime does to you, a
        // wiped squad never ends it, and the dummy does not bite.
        // Since the review (2026-12-02) it hurts as a run's planet at its
        // curve place does (a run's soldier health and the curve's bite),
        // with the armory's upgrades on the squad, so a shop's range tests
        // the squad as it will land.
        if let Some(b) = &boxed {
            (rules.hp, rules.drain) = slime_mould::mould::run::bite_at(b.curve);
            if let Some(r) = &a.range {
                r.upgrades(&mut rules);
            }
            rules.squad = b.squad as usize;
            rules.wipe_ends = 0.0;
            // Its base sits on the firing line: slime there ate the bank
            // (about 234 food a second, the review 2026-12-02), so a long
            // session with the squad down could run it dry and end the box.
            rules.steal = 0.0;
            for &(k, v) in slime_mould::mould::run::does_to_you(b.tier).rules {
                rules.set(k, v);
            }
            if b.dummy {
                rules.drain = 0.0;
            }
        }
        if let Some(c) = a.crater {
            rules.crater = c;
        }
        if let Some(p) = a.core_pull {
            rules.core_pull = p;
        }
        if let Some(b) = a.bullet {
            rules.bullet_speed = b;
        }
        rules.mass = a.mass.unwrap_or(Rules::mass_for(walkers, a.scale));
        if let Some(w) = a.wade {
            rules.wade = w;
        }
        if let Some((s, share)) = a.spray {
            (rules.spray_secs, rules.spray_share) = (s, share);
        }
        if let Some(b) = a.sink {
            rules.sink = b;
        }
        if let Some([strike, every, spread]) = a.aim {
            (rules.strike, rules.shot_every, rules.spread) = (strike, every, spread);
        }
        rules.squads = a.squads;
        if a.squads {
            // No larder: drain or guard (`Rules::larder`); a harvesting
            // squad doesn't scatter to the next crystal by itself, and
            // there is no larder to overrun.
            rules.larder = false;
            rules.seek = false;
            rules.overrun = 0.0;
        }
        // A run's big planets: the slime grows alone first (`run::head_start`,
        // the planet review's finding 5, 11-15), and the clock starts on
        // landing (`Game::landed`).
        let mut world = world;
        if let Some(r) = &a.run {
            let grow = a.grow.unwrap_or(r.level().grow);
            if grow > 0.0 {
                let t0 = std::time::Instant::now();
                slime_mould::mould::larder_world::head_start(&mut world, grow, &rules);
                eprintln!("head start: the slime grew {grow:.0} s alone in {:.1} s", t0.elapsed().as_secs_f32());
            }
        } else if let Some(b) = &boxed {
            // A lump is a body and a mesh a net before the squad lands.
            let grow = a.grow.unwrap_or(b.preset.grow());
            if grow > 0.0 {
                slime_mould::mould::larder_world::head_start(&mut world, grow, &rules);
            }
        }
        // Rule keys (`set=NAME=V`, 11-15, W44) last, over everything above.
        for (k, v) in a.keys.iter().filter_map(|(k, v)| k.strip_prefix(RULE_KEY).map(|k| (k, v))) {
            let v: f32 = v.parse().map_err(|e| format!("set={k}={v}: {e}"))?;
            if !rules.set(k, v) && !RoundRules::default().set(k, v) {
                return Err(format!("set={k}: no such rule"));
            }
        }
        // The slime viewer: the gun range's clock and bank, and the squad
        // can't lose (`viewer.rs`).
        if self.viewer.is_some() {
            rules.cap = RANGE_CAP;
            rules.start_bank = rules.start_bank.max(RANGE_BANK);
            rules.wipe_ends = 0.0;
        }
        // The tweaks file's rules for this slime (`rule TIER NAME`), last;
        // a round with no slime tier (the sandbox, most missions) takes none.
        if let Some(vw) = self.viewer.as_mut() {
            vw.rules0 = Some(rules);
        }
        if let Some(w) = who.as_deref() {
            for (_, k, v) in self.tweaks.rules.iter().filter(|(tier, _, _)| tier == w) {
                if !rules.set(k, *v) {
                    eprintln!("larder-world: the tweaks file's rule {w} {k}: no such rule");
                }
            }
        }
        let mut game = Game::new(world, rules, a.seed).with_tier(core_tier);
        // The box's Charge: a raid of most of the slime at once, at the
        // squad, by play's own raid (`Game::force_raid`); no other raid
        // comes while the box plays.
        if let Some(b) = boxed.filter(|b| b.preset == slime_mould::mould::range_box::Preset::Charge) {
            let r = &mut game.rules.raid;
            (r.every, r.size, r.size_sd, r.size_min, r.size_max, r.share) = (1.0e6, b.preset.raid_share(), 0.0, 0.0, 1.0, 1.0);
            game.force_raid();
        }
        // The box's soldiers fire at the thickest slime in reach, not only
        // at slime near them (`Stance::Free`; the default `Defend` left a
        // still dummy unshot).
        if boxed.is_some() {
            for k in 0..game.soldiers.len() {
                game.apply(Cmd::Stance(k, Stance::Free));
            }
        }
        self.sq = a.squads.then(SquadInput::new);
        if a.squads {
            game.apply(Cmd::Active(0));
        }
        // The box's slime starts at the far end (the owner, 12-03), out of
        // every gun's reach: the squad attack-moves to it, standing where
        // its guns reach (`Spec::walk`; a 20 s Trial on a lump left at the
        // far end fired no shot). The same for A and B, so a Trial still
        // holds the player's orders.
        if let Some(b) = boxed.filter(|b| b.walk) {
            let s = game.world.scale();
            let (x, y) = b.target();
            let to = Order::Fight(x * s, y * s);
            if a.squads {
                game.apply(Cmd::SquadOrder(0, to));
            } else {
                for k in 0..game.soldiers.len() {
                    game.apply(Cmd::Order(k, to));
                }
            }
        }
        self.planet_depth = depth;
        self.planet_mood = mood;
        if let Some(spec) = &a.gun {
            // Every soldier starts in squad 0 (both halves of a split
            // copy its gun, `Squad::offshoot`).
            game.apply(Cmd::Arm(0, Some(gun_of(spec, a.seed, depth)?)));
        } else if let Some(r) = &a.run {
            // A run lands with the gun it carries, upgraded (`Run::armed`).
            game.apply(Cmd::Arm(0, Some(r.armed())));
        } else if let Some(r) = &a.range {
            // The range: the squads' loadout's gun with the upgrades, as a
            // run lands with it (the review, 2026-12-02: it armed the
            // edited loadout's bare gun, `carried`, so a shop's range left
            // Longer barrels and Faster trigger out).
            game.apply(Cmd::Arm(0, Some(r.armed())));
        }
        // A run's tools, gun cards and turret deck (`Game::kit_out`): the
        // cards it bought (`Run::gun`), the range's the ones put in at its
        // armory; H does not cycle either. Off a run, the H loadout's.
        let mut rr = RoundRules::default();
        // The round rules' `set=` keys (the Mind bullets', 2026-11-16).
        for (k, v) in a.keys.iter().filter_map(|(k, v)| k.strip_prefix(RULE_KEY).map(|k| (k, v))) {
            rr.set(k, v.parse().map_err(|e| format!("set={k}={v}: {e}"))?);
        }
        match a.run.as_ref().or(a.range.as_ref()) {
            Some(r) => game.kit_out(r, rr),
            None => game.rounds = Rounds::new(rounds::parse(LOADOUTS[self.round].1).unwrap_or_default(), rr),
        }
        if let Some(v) = &a.ammo {
            let cards = match v.parse::<u32>() {
                Ok(n) => {
                    self.ammo_rolls = n + 1;
                    input::bullet_load(&game.gun(0), a.seed, n, depth)
                }
                Err(_) => rounds::parse(v).unwrap_or_default(),
            };
            game.apply(Cmd::Load(0, Some(rounds::Deck::new(&cards))));
            // Films and reports quote the load, so name it in the log.
            for c in &cards {
                let line = c.ammo().map_or(String::new(), |b| b.line());
                eprintln!("ammo: {}: {line}", c.title());
            }
        }
        // The viewer plays no mission: the round is never won or lost
        // (its map still names the window).
        if let Some(m) = mission.as_ref().filter(|_| self.viewer.is_some()) {
            self.name = m.map.clone();
        }
        self.mission = if self.viewer.is_some() { None } else { mission.map(|m| Tracker::new(m, &game)) };
        // The range's panel keeps its pin and its Trial over a new box.
        self.range_box = boxed.map(|b| rangebox::RangeBox::restart(self.range_box.take(), b, &game));
        // A Trial holds the player's orders (`Game::orders_held`, the
        // range review's pick C, 2026-12-02); set after the box's own.
        game.orders_held = self.range_box.as_ref().is_some_and(rangebox::RangeBox::holds_orders);
        self.run_tally = boxed.is_none().then(|| slime_mould::mould::larder_world::tally::FightTally::new(&game));
        self.mission_sec = 0;
        let e = &game.world.e;
        let size = (e.dish.w, e.dish.h);
        self.charge0 = game.world.crystals().iter().map(|c| c.1).collect();
        self.dry = vec![false; self.charge0.len()];
        self.drops_told = (0, 0);
        self.depth = look::crystal_depth(e.dish.w, e.dish.w * e.dish.h, &e.dish.pile_of);
        look::add_flow(e.dish.w, &e.dish.wet, &e.dish.pile_of, &mut self.depth);
        let codes = ground_codes(&game, &self.depth, None, None);
        let ground = look::ground_buffer(device, queue, &codes);
        self.live = live_cells(&game, &self.live);
        self.wall_mask = (0..codes.len()).map(|i| game.world.e.dish.wall.get(i).copied().unwrap_or(false)).collect();
        self.codes = codes;
        // The tweaks file's body look for this slime (`body TIER`) over
        // its own.
        let body = who.as_deref().and_then(|w| self.tweaks.body_of(w)).and_then(slime_mould::world::view::SlimeLook::parse).unwrap_or(slime_mould::world::view::SlimeLook::of(core_tier));
        if let Some(v) = self.view.as_mut() {
            wire_view(v, &game, &ground, body);
            if self.args.scent {
                v.scent = true;
            }
            // On the larder, at zoom 4 or the whole map if that is closer
            // (the minimap shows the rest).
            let was = self.camera;
            self.camera = Camera::new(size, v.screen);
            // The HUD's insets before it has drawn, so the larder opens in
            // the middle of the band above the bottom panels, not under
            // them (the art director, 11-14).
            let (top, bottom) = Hud::insets(v.screen, self.canvas.as_ref().map_or_else(UiSize::default, |c| c.ui));
            self.camera.set_inset(top, bottom);
            let z = self.camera.fit().max(4.0);
            self.camera.zoom_to(z, self.camera.to_screen(self.camera.centre()));
            self.camera.centre_on(game.larder);
            // The same box again (F5, F7, a refill): the player's own zoom
            // and pan stay (the review, 2026-12-02: each Trial re-framed it).
            if self.range_box.as_ref().is_some_and(|rb| rb.keeps_view()) && was.world == self.camera.world && was.screen == self.camera.screen {
                self.camera = was;
            }
        }
        self.ground = Some(ground);
        (self.ground_at, self.ground_walls, self.ground_cost) = (0.0, 0, (0, 0.0, 0.0, 0.0));
        self.looks = game.soldiers.iter().map(Look::new).collect();
        self.blooks.clear();
        self.tracers.clear();
        self.controls.selected.clear();
        self.controls.burn_lines = false;
        self.building_sel = None;
        self.repair_mode = false;
        self.controls.groups = Default::default();
        self.hud.cancel_targeting();
        (self.owed, self.core_told, self.robbed_at, self.stolen, self.broke, self.saved) = (0.0, false, None, 0.0, false, false);
        self.origin_told = (0, false, 0);
        self.broken_told = false;
        self.raids_told = 0;
        self.banked = 0.0;
        let voice = self.listener.as_ref().is_none_or(|l| l.voice);
        self.listener = Some(WorldListener::new(&game));
        if let Some(l) = self.listener.as_mut() {
            l.voice = voice && self.args.voice;
            // A mission's tracker reads the mould grid at `BIN`: the
            // pieces read the same square, so the GPU world packs one grid
            // into its readout and never reads one back (cloud plan C7).
            if self.mission.is_some() {
                l.piece_bin = BIN;
            }
        }
        // The viewer's Reset values for this slime's walk: the world's own
        // as the round starts (the game sets some on its own, such as the
        // alarm's), but the value under a tweak for a tweaked key.
        if let (Some(vw), Some(w)) = (self.viewer.as_mut(), who.as_deref()) {
            for (k, v) in vw.engine0.iter_mut() {
                if self.tweaks.slime_of(w, k).is_none() {
                    *v = viewer::engine_get(&game.world.s, k).unwrap_or(*v);
                }
            }
        }
        self.game = Some(game);
        // A new game's slime starts small or large: Auto tries the top
        // step again (`autodetail`).
        self.auto_detail.restart();
        self.slime = who;
        self.seen = 0;
        self.unheld.clear();
        self.form_page = false;
        // The end's beat (`ending`), in the window only.
        self.beat = self.window.is_some().then(ending::Beat::default);
        if let Some(tr) = &self.mission {
            self.name = tr.mission.map.clone();
        }
        if let Some(w) = &self.window {
            // The build at the end (11-17: "the build tells Scott what
            // it holds"), so a screenshot or a note names the code played.
            w.set_title(&format!("{}: {} (seed {}) - {}", slime_mould::world::GAME_NAME, map_title(&self.name, self.args.seed), self.args.seed, slime_mould::build::build().short()));
        }
        self.open_log();
        match &self.mission {
            Some(tr) => {
                // The planet's name only: its goal is the top line's
                // (`objective`), and said in a toast too it was there three
                // times at landing (polish review finding 10, 11-24).
                // In a run, the planet's introduction (Direction 11-24): a
                // card naming its slime and what it does to you, read from
                // the tier (`run::does_to_you`), so a lap-two planet has
                // its own. It took the place of two toasts, the planet's
                // name and "Tier: what it does".
                let intro = self.args.run.as_ref().filter(|r| !r.range).map(|r| {
                    let tier = r.level().tier;
                    slime_mould::world::ui::Intro { kicker: tr.mission.name.clone(), title: title_case(tier.name()), line: slime_mould::mould::run::does_to_you(tier).says.to_string(), counter: menu::beat_it(tier).map(str::to_string), twist: r.planet_line(), alpha: 1.0 }
                });
                match intro {
                    Some(i) => {
                        self.intro = Some((i, self.game.as_ref().map_or(0.0, |g| g.time())));
                        self.intro_seen = None;
                    }
                    None => self.hud.alert(&tr.mission.name, None, theme::ACCENT),
                }
            }
            // The range's box: its slime and what it does to you.
            None if self.range_box.is_some() => {
                if let Some(b) = self.range_box.as_ref().map(|rb| rb.spec) {
                    self.hud.alert(&format!("Gun range: {}. {}", title_case(b.tier.name()), slime_mould::mould::run::does_to_you(b.tier).says), None, theme::ACCENT);
                }
            }
            None => self.hud.alert(&format!("{}: take the slime's core, or hold more crystals than it at 15:00", map_title(&self.name, self.args.seed)), None, theme::ACCENT),
        }
        Ok(())
    }

    /// A new round's play log (`log_path`), its header written: the map,
    /// seed, mode, and the mission's name and tier when there is one;
    /// since 11-17 the build (`build=NUMBER:COMMIT:DATE`), the switches
    /// off their default (`switches=crust:on,...` or `none`; the keys
    /// behind them and any other given are in `keys=`), and on a planet
    /// its number and, in a run, its slime.
    ///
    /// A round played out of the menu also marks this build as played on
    /// this PC (`build::news::Memory::played`): the menu's own dish behind
    /// it is not play.
    fn open_log(&mut self) {
        self.log_path = None;
        self.playlog = Default::default();
        self.log_sec = 0;
        self.log_ended = false;
        self.log_notes = 0;
        // The dish behind the start menu is not play: no log of it (until
        // 11-17 it wrote one, which the round picked from the menu then
        // wrote over; with a file a round it would fill the folder).
        // Nor is the slime viewer (review of #607, 11-21): its rounds run on
        // a big bank with forced events, and each restart would add a log
        // that reads as a real round in the owner's play record.
        if self.window.is_none() || self.menu.is_some() || self.viewer.is_some() {
            return;
        }
        use slime_mould::mould::playlog;
        let when = playlog::stamp(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
        let path = format!("{}/{}", playlog::DIR, playlog::file_name(&when, &self.name, self.args.seed));
        self.memory.played();
        let mut extra = vec![("when", when), ("build", slime_mould::build::build().word()), ("mode", if self.args.squads { "squads" } else { "rts" }.to_string())];
        if let Some(tr) = &self.mission {
            extra.push(("mission", tr.mission.name.clone()));
            extra.push(("tier", tr.mission.tier.clone().unwrap_or_default()));
        }
        if let Some(r) = self.args.run.as_ref().filter(|r| !r.range) {
            extra.push(("planet", r.depth.to_string()));
            extra.push(("run", r.seed.to_string()));
            if self.mission.is_none() {
                extra.push(("tier", r.level().tier.name().to_string()));
            }
        } else if self.name.starts_with("planet") {
            extra.push(("planet", self.planet_depth.to_string()));
        }
        extra.extend(self.log_loadout());
        self.log_gun = self.gun_name();
        extra.extend(log_keys(&self.args.keys));
        // The slime viewer's saved tweaks change rules, engine keys and
        // looks without a switch, so the log says so.
        if !self.tweaks.is_empty() {
            extra.push(("tweaks", self.tweaks.count().to_string()));
        }
        let head = playlog::Playlog::head(&self.name, self.args.seed, &extra);
        match std::fs::create_dir_all(playlog::DIR).and_then(|()| std::fs::write(&path, head)) {
            Ok(()) => self.log_path = Some(path),
            Err(e) => eprintln!("larder-world: {path}: {e}"),
        }
    }

    /// **The loadout the round lands with**, for the play log's head
    /// (coordinator, 2026-11-18, reviewing Scott's playtest: "play logs
    /// don't record the army round, so we can't see which cards his
    /// gun/turrets carried"): `gun=` the cards the gun fires in turn, and
    /// in a run or at the range `turrets=` the turrets' deck and `bought=`
    /// the shop's upgrades owned, as key and level. The gun itself (kind,
    /// range, rate) is already the log's `arm` line, and the turrets' deck
    /// its `load 255` line, but only once a turret is built.
    /// The army's round as the log names it (`rounds::name`): the game's
    /// (`Game::rounds`), empty with none.
    fn gun_name(&self) -> String {
        self.game.as_ref().map_or_else(String::new, |g| rounds::name(&g.rounds.round))
    }

    fn log_loadout(&self) -> Vec<(&'static str, String)> {
        let mut v = vec![("gun", self.gun_name())];
        if let Some(r) = self.args.run.as_ref() {
            v.push(("turrets", rounds::name(&r.turret_cards())));
            let owned: Vec<String> = slime_mould::mould::run::ITEMS.iter().zip(r.owned).filter(|(_, n)| *n > 0).map(|(i, n)| format!("{}{n}", i.key)).collect();
            v.push(("bought", if owned.is_empty() { "none".to_string() } else { owned.join("+") }));
            // After `bought`, so readers that take the first three keys
            // by place still do (gun step E, 2026-11-24).
            let bodies: Vec<String> = r.bodies.iter().map(|b| format!("{}:{}", b.kind.name().to_lowercase(), rounds::name(&r.body_cards(b.kind)))).collect();
            v.push(("devices", if bodies.is_empty() { "none".to_string() } else { bodies.join(" ") }));
        }
        v
    }

    /// **Drops a note in the play log** (F9; the plan's play record,
    /// 11-17): the game second and where the camera is looking, numbered
    /// from 1 each round, with a word on the HUD so the player knows which
    /// number to name afterwards.
    fn drop_note(&mut self) {
        let Some(g) = self.game.as_ref().filter(|_| self.log_path.is_some()) else { return };
        self.log_notes += 1;
        let t = g.time();
        let line = slime_mould::mould::playlog::Playlog::note(self.log_notes, t, self.camera.centre(), self.camera.zoom);
        Self::log_write(&self.log_path, &line);
        // And the game as it stands (owner, 2026-11-30: "I would say F9
        // saves"), written to `play-saves/` without stopping it.
        let saved = if self.ask_save(resume::SaveFor::Note(self.log_notes)) { " with a save" } else { "" };
        self.hud.alert(&format!("Note {}{saved} at {}:{:02}", self.log_notes, t as u32 / 60, t as u32 % 60), None, theme::ACCENT);
    }

    /// Appends `text` to the play log (nothing without one).
    /// The play log's `end` line, once, when the game has ended or its
    /// mission has a verdict (the verdict's own words, else the end's).
    fn log_end(&mut self) {
        if self.log_ended || self.log_path.is_none() {
            return;
        }
        let Some(g) = self.game.as_ref() else { return };
        let verdict = self.mission.as_ref().and_then(|m| m.verdict.map(|_| m.cause_line()));
        if g.end.is_none() && verdict.is_none() {
            return;
        }
        self.log_ended = true;
        let t = g.time();
        let why = verdict.unwrap_or_else(|| g.end.map(|e| e.band().to_string()).unwrap_or_default());
        let text = format!("{}end t={t:.0} {why}\n", self.playlog.commands(g));
        Self::log_write(&self.log_path, &text);
    }

    fn log_write(path: &Option<String>, text: &str) {
        use std::io::Write;
        let Some(path) = path else { return };
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(path) {
            let _ = f.write_all(text.as_bytes());
        }
    }

    /// The round's commands, to replay it (`Game::replay`).
    fn save_replay(&mut self) {
        let Some(g) = self.game.as_ref().filter(|g| !g.log.is_empty() && !self.saved) else { return };
        let path = format!("larder-world-replay-{}-{}.txt", file_part(&self.name), self.args.seed);
        match std::fs::write(&path, g.replay_text(self.args.seed)) {
            Ok(()) => println!("larder-world: saved {path}"),
            Err(e) => eprintln!("larder-world: {path}: {e}"),
        }
        self.saved = true;
    }

    /// How far the frame is from the last finished step to the next, 0-1:
    /// the game seconds owed over a step. Bullets glide along the last
    /// step's legs by it (gun look, 2026-11-15): at 15 steps a second and
    /// 60 frames, each bullet sat still for four frames and then jumped
    /// its 0.067 s of flight (6 fine cells), so a shot read as a dash that
    /// blinked across the ground rather than flew.
    fn between(&self) -> f32 {
        if let Some(a) = self.sub {
            return a;
        }
        let Some(g) = self.game.as_ref() else { return 0.0 };
        let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        if self.paused || g.end.is_some() { 1.0 } else { (self.owed / step).clamp(0.0, 1.0) }
    }

    /// The camera's shake now, world cells (`shake=`; D6): the square of
    /// the trauma times `SHAKE_PX` screen pixels, wobbling on two sums of
    /// sines at unrelated rates so it never settles into a pattern.
    fn shake(&self) -> (f32, f32) {
        let a = self.trauma * self.trauma * SHAKE_PX / self.camera.zoom.max(1e-3);
        let c = self.clock;
        (a * (0.6 * (c * 41.0).sin() + 0.4 * (c * 67.0 + 1.7).sin()), a * (0.6 * (c * 53.0 + 0.9).sin() + 0.4 * (c * 29.0 + 2.3).sin()))
    }

    /// Ages the window's notes of the game by `dt` seconds: tracers,
    /// muzzle flashes and kicks, takes and flinches.
    fn age_notes(&mut self, dt: f32) {
        for t in &mut self.tracers {
            t.age += dt;
        }
        self.tracers.retain(|t| t.age < TRACER + t.delay);
        for l in &mut self.looks {
            // Turning toward where it walks or aims, at `TURN_RATE`; held
            // while its muzzle flashes, which points along the shot, and
            // for good once it has fallen (its body lies as it fell).
            if !l.alive {
                l.fallen += dt;
            } else if l.flash <= 0.0 {
                let d = (l.turn_to - l.facing + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                l.facing += d.clamp(-TURN_RATE * dt, TURN_RATE * dt);
            }
            l.flash = (l.flash - dt).max(0.0);
            l.kick = (l.kick - dt).max(0.0);
            l.take = (l.take - dt).max(0.0);
            l.flinch = (l.flinch - dt).max(0.0);
            l.hit = (l.hit - dt).max(0.0);
            l.chip_left = (l.chip_left - dt).max(0.0);
            l.knock = (l.knock - dt).max(0.0);
            l.mend *= (-dt / MEND_FADE).exp();
        }
        for b in &mut self.blooks {
            b.call = (b.call - dt).max(0.0);
            b.bank = (b.bank - dt).max(0.0);
        }
    }

    /// Steps the game for `dt` real seconds and keeps the window's notes
    /// (facing, flashes, tracers, alerts).
    /// **The mission follows the game** once a game second, with the GPU
    /// world's mould grid (an occupancy read-back, PR #101), and at once
    /// when the game has ended, so the end screen is the mission's.
    fn follow_mission(&mut self) {
        let (Some(g), Some(tr)) = (self.game.as_ref(), self.mission.as_mut()) else { return };
        // Whole steps only (a step may still be running on the GPU).
        let sec = g.settled_ticks() / g.rules.tps as u64;
        // A game that ended inside a game second (a wipe) still gives
        // the mission its verdict, so the end screen is the mission's.
        while (self.mission_sec < sec || g.end.is_some()) && tr.verdict.is_none() {
            self.mission_sec += 1;
            let grid = g.world.mould_grid(BIN);
            if let Some(v) = tr.second(g, grid.as_deref(), 1.0) {
                let colour = if v.stars > 0 { theme::GOOD } else { theme::BAD };
                self.hud.alert(&tr.cause_line(), None, colour);
            }
        }
    }

    fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.count_played(dt);
        // A save taken last frame goes to its thread (`resume.rs`).
        self.tend_saves();
        self.trauma = (self.trauma - SHAKE_FALL * dt).max(0.0);
        self.stop_cool = (self.stop_cool - dt).max(0.0);
        // A hit-stop holds the game and its notes still (the flash, the
        // tracers, the burst's light stay where they are); the step in
        // flight on the GPU waits for the next frame.
        if self.stop > 0.0 {
            self.stop = (self.stop - dt).max(0.0);
            return;
        }
        self.age_notes(dt);
        // A step a command finished since the last frame (`catch_up`).
        self.catch_up();
        // The endless mode's shop, owed once a wave is over.
        self.endless_shop();
        let due = self.save_due();
        let Some(g) = self.game.as_mut() else { return };
        // The selected soldiers restock to the full carry (`Game::carry_full`).
        g.carry_full.clone_from(&self.controls.selected);
        turn_turrets(g, &mut self.blooks, dt);
        self.banked = (self.banked - dt).max(0.0);
        // A bought soldier (by the card or a replay) joins the notes.
        join_looks(g, &mut self.looks);
        let mission_over = self.mission.as_ref().is_some_and(|m| m.verdict.is_some());
        // A step runs on the GPU while the window draws (2026-11-12): it
        // begins below and finishes on a later frame, as soon as its results
        // are in (paused too), or at once when the next step is due. The
        // game's order is `step`'s, so a round replays the same (commands
        // finish a running step first, `Game::apply`). Past a mission's
        // verdict the census steps no more, so neither does this.
        if g.in_flight() && g.step_ready() && !mission_over {
            g.finish_step();
            feel(&g.rounds.pops, &mut self.felt, &mut self.trauma, &mut self.stop, &mut self.stop_cool, (self.args.shake * shake_user(), self.args.hitstop));
            self.finished.0 += 1;
            shot_marks(g, &mut self.tracers, &mut self.looks, self.listener.as_mut());
            if let Some(rb) = self.range_box.as_mut() {
                rb.saw(g);
            }
            if let Some(t) = self.run_tally.as_mut() {
                t.observe(g);
            }
            turret_fired(g, &mut self.blooks);
        step_notes(g, &mut self.blooks, &mut self.looks, &mut self.banked);
            self.seen = g.world.ticks();
        } else if g.in_flight() {
            // Its next share of ticks (`GpuWorld::spread`).
            g.world.frame_more();
        }
        // F9's or the autosave's save, between steps (`resume.rs`).
        self.saves.take(due, g, &self.mission, self.mission_sec);
        if self.paused || g.end.is_some() || mission_over {
            self.owed = 0.0;
            // A game that ended in the step finished above still gets the
            // mission's verdict, so its end screen is the mission's (a run's
            // "On to the shop"). Missing here, a planet won by its last
            // walker dying (WIN_SHARE 0, #487) ended the Game before the
            // mission saw it, and a run showed only "Play again" (the
            // owner's play, 2026-11-18 17:20Z).
            let (paused, ended) = (self.paused, g.end.is_some() || mission_over);
            self.follow_mission();
            // Its play log's end line too: a game that ended in the step
            // finished above returns here, so until 2026-11-22 a planet
            // won this way (most wins: the step finishes on a later frame)
            // logged no `end` line, and 21 of the owner's 30 play logs
            // stopped with the slime at 0 to 9 walkers and no verdict.
            self.log_end();
            // The end plays out in the picture before its card (`ending`).
            if ended && !paused {
                self.play_on(dt);
            }
            return;
        }
        let step = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        let pace = dt.min(0.25) * if self.fast { 4.0 } else { 1.0 };
        self.owed += pace;
        // The frames a step lasts at this pace, which its ticks spread over
        // (at 60 frames a second and 15 steps, 4: at scale 8, 2 engine
        // ticks a frame).
        g.world.spread = if self.spread { ((step / pace.max(1e-4)).floor() as u32).max(1) } else { 1 };
        let mut n = 0;
        while self.owed >= step && g.end.is_none() {
            if g.in_flight() {
                g.finish_step();
                feel(&g.rounds.pops, &mut self.felt, &mut self.trauma, &mut self.stop, &mut self.stop_cool, (self.args.shake * shake_user(), self.args.hitstop));
                self.finished.1 += 1;
                shot_marks(g, &mut self.tracers, &mut self.looks, self.listener.as_mut());
                if let Some(rb) = self.range_box.as_mut() {
                    rb.saw(g);
                }
                if let Some(t) = self.run_tally.as_mut() {
                    t.observe(g);
                }
                turret_fired(g, &mut self.blooks);
                step_notes(g, &mut self.blooks, &mut self.looks, &mut self.banked);
                self.seen = g.world.ticks();
                if g.end.is_some() {
                    break;
                }
            }
            // The squad mode's aim, between whole steps (`SquadInput::aim`).
            if let Some(sq) = self.sq.as_mut() {
                sq.aim(g);
            }
            g.begin_step();
            self.owed -= step;
            n += 1;
            // Behind on frames (a slow one): drop the debt, not the pace.
            if n >= 8 {
                self.owed = 0.0;
            }
        }
        self.steps += n;
        self.follow_mission();
        let Some(g) = self.game.as_mut() else { return };
        // The play log's line for each whole game second passed.
        if self.log_path.is_some() {
            let t = g.time();
            let sec = (g.settled_ticks().saturating_sub(g.landed)) / g.rules.tps as u64;
            if sec > self.log_sec {
                self.log_sec = sec;
                let mut line = self.playlog.second(g);
                line += &frames_line(&mut self.log_parts, self.view.as_ref().map_or((0, 0, 100), |v| (v.screen.0, v.screen.1, v.percent())), self.camera.zoom, self.camera.centre(), self.fast);
                // The speaker's health every 10 s (`sound::Output::health_line`;
                // 2026-11-22, sound still cutting out in his play).
                if sec.is_multiple_of(10) {
                    if let Some(sp) = self.speaker.as_mut() {
                        line += &sp.health_line();
                    }
                }
                let gun = rounds::name(&g.rounds.round);
                if gun != self.log_gun {
                    line += &format!("gun t={t:.1} {gun}\n");
                    self.log_gun = gun;
                }
                Self::log_write(&self.log_path, &line);
            }
        }
        self.log_end();
        let Some(g) = self.game.as_mut() else { return };
        let t = g.time();
        // A soldier the game made inside these steps (`Rules::reserve`'s
        // free recruit) joins the notes too.
        join_looks(g, &mut self.looks);
        // A recruit out of training (`Rules::recruit_time`): the alert the
        // card's Buy gave when soldiers joined at once. A new planet's game
        // starts its count again.
        if g.trained < self.trained_seen {
            self.trained_seen = 0;
        }
        if g.trained > self.trained_seen {
            let n = g.trained - self.trained_seen;
            self.trained_seen = g.trained;
            if let Some(s) = g.soldiers.iter().rev().find(|s| s.alive) {
                let what = match (n, g.rules.squads) {
                    (1, true) => "A soldier has joined your squad".to_string(),
                    (1, false) => "A soldier has joined at your base".to_string(),
                    (n, true) => format!("{n} soldiers have joined your squad"),
                    (n, false) => format!("{n} soldiers have joined at your base"),
                };
                self.hud.alert(&what, Some((s.x, s.y)), theme::GOOD);
            }
        }
        // Where each soldier's gun points between shots (bug sweep,
        // 2026-11-14, after "the gun animation gets messed up"): in the
        // squad mode the controlled squad's at the cursor, its aim, and a
        // volleying squad's at its volley point; else the way it walks,
        // once it has gone `TURN` since it last turned. Before, any move
        // over 0.05 fine cells turned it, so the shoves of elbow room and a
        // formation settling spun the guns between shots.
        let cursor = self.sq.as_ref().and_then(|sq| sq.want);
        let turn = TURN * g.world.scale();
        for (k, s) in g.soldiers.iter().enumerate() {
            let l = &mut self.looks[k];
            let sq = g.squads.get(s.squad as usize).filter(|_| g.rules.squads);
            let aim = sq.and_then(|sq| sq.fire).or_else(|| cursor.filter(|_| g.active == Some(s.squad as usize) && g.rules.squads));
            let (dx, dy) = (s.x - l.at.0, s.y - l.at.1);
            // With `Rules::steer` a soldier's velocity says where it walks:
            // it turns once it walks at a third of its speed in the slime it
            // wades (`Game::wade`; of full speed, one wading never turned).
            let walking = g.rules.squads && g.rules.steer && s.vx.hypot(s.vy) > g.rules.speed * g.world.scale() * g.wade(k) / 3.0;
            if let Some(p) = aim.filter(|_| s.alive) {
                if (p.0 - s.x).hypot(p.1 - s.y) > 1e-3 {
                    l.turn_to = (p.1 - s.y).atan2(p.0 - s.x);
                }
                l.at = (s.x, s.y);
            } else if walking {
                l.turn_to = s.vy.atan2(s.vx);
                l.at = (s.x, s.y);
            } else if dx.hypot(dy) > turn && !(g.rules.squads && g.rules.steer) {
                l.turn_to = dy.atan2(dx);
                l.at = (s.x, s.y);
            }
            if l.alive && !s.alive {
                // What killed it, as the Past runs page counts it
                // (`runs::why_lost`): the alert says so as it happens.
                let how = match l.cause {
                    Hurt::Bite => "A soldier was killed by the slime",
                    Hurt::Fire => "A soldier burned to death",
                    Hurt::Blast => "Your own blast killed a soldier",
                    Hurt::Star => "A falling star killed a soldier",
                    Hurt::Other => "A soldier has fallen",
                };
                self.hud.alert(how, Some((s.x, s.y)), theme::BAD);
                l.fallen = 0.0;
            }
            l.alive = s.alive;
        }
        for (i, (c, charge)) in g.world.crystals().into_iter().enumerate() {
            if !self.dry[i] && charge <= 0.0 && self.charge0[i] > 0.0 {
                self.dry[i] = true;
                // Only your squad empties a crystal (the owner's ruling,
                // 11-21), so it is drained, not run dry.
                self.hud.alert(&format!("{} is drained dry", crystal_name(i)), Some(c), theme::WARN);
            }
        }
        let run = self.args.run.as_ref().map(|r| r.seed);
        self.star_hint.update(g, run);
        // Ore landed and cores dropped (owner's play, 11-20 23:17Z: "it
        // isn't clear how to collect the miniboss hearts"): an alert that
        // says what to do, pointing at it. Not while the run's Starfall
        // hint hangs under a drop (11-28): until then the first drop of a
        // run said the same words twice, in the corner and under the gem.
        let hinted = self.hints.on && self.star_hint.show.is_some();
        if (g.starfall.landed, g.starfall.cores) != self.drops_told {
            use slime_mould::mould::larder_world::{CoreFrom, DropKind};
            let (landed, cores) = self.drops_told;
            self.drops_told = (g.starfall.landed, g.starfall.cores);
            let newest = |kind: DropKind| g.starfall.live.iter().rev().find(|d| d.down && d.kind == kind);
            if g.starfall.landed > landed && !hinted {
                if let Some(d) = newest(DropKind::Ore) {
                    self.hud.alert("Ore landed: stand a squad on it for shop points", Some(d.at), theme::WARN);
                }
            }
            if g.starfall.cores > cores && !hinted {
                if let Some(d) = newest(DropKind::Core) {
                    let what = match d.from {
                        CoreFrom::Boss { .. } => "A mini-boss core: stand a squad on it before the slime does",
                        CoreFrom::Raid => "A raid's core: stand a squad on it for shop points",
                        _ => "A core dropped: stand a squad on it for shop points",
                    };
                    self.hud.alert(what, Some(d.at), theme::WARN);
                }
            }
        }
        // First-sight hints (`hints.rs`); Options' Hints row turns them and
        // the Starfall one off.
        self.hints.update(g, self.window.is_some(), self.star_hint.show.is_some());
        // Field notes (`field_notes.rs`): a combo seen for the first time on
        // this PC pays its shop points into the run and says so where it
        // happened.
        if g.combos.counts().any(|(c, n)| n >= c.need()) {
            let at = self.args.run.as_ref().filter(|r| !r.range).map(|r| field_notes::Where { run: self.run_file.as_deref().map_or(0, |f| runs::load(&runs::path_beside(f)).len() as u32 + 1), planet: r.depth, slime: title_case(r.level().tier.name()) });
            for (c, spot, n) in self.notes.update(g, self.window.is_some(), at.as_ref()) {
                let paid = match self.args.run.as_mut().filter(|r| !r.range) {
                    Some(r) => {
                        r.points += field_notes::FIND_PAY;
                        format!(", +{} shop points", field_notes::FIND_PAY)
                    }
                    None => String::new(),
                };
                // Discovery 2 (his mock page's take 2, 2026-12-02): a card
                // slides in at the top right with a cut of the fight where
                // it happened (`field_notes::cut`), in place of take 1's
                // alert line on the spot. Films keep the line in the log.
                let (a, b) = c.cards();
                println!("larder-world: new field note: {} ({b} and {a}), {n} {}{paid} at {:.0},{:.0}", c.name(), c.unit(), spot.0, spot.1);
                self.note_toast = Some(field_notes::Toast { combo: c, n, paid: !paid.is_empty(), age: 0.0, born: g.time(), shot: false });
                self.note_snap = Some((c, spot));
            }
        }
        if !self.hints.on {
            self.star_hint.show = None;
        }
        // The first minute's coaching (`draw::Coach`): a run's first
        // planet, not yet freed; in the window once until finished.
        let want = self.args.run.as_ref().is_some_and(|r| !r.range && r.depth == 1 && r.stars.is_empty()) && (self.window.is_none() || settings::get("coached").as_deref() != Some("1"));
        let was = self.coach.done;
        self.coach.update(g, run, want);
        if self.coach.done && !was && self.window.is_some() {
            let _ = settings::set("coached", "1");
        }
        // Crystal hearts (`origin.rs`; the origin, Milestone 2's win,
        // until 11-26): each one as it forms, the last stand gathering
        // into it, and each one broken, a ping on the minimap at its
        // centre (Space jumps there). The goal line carries its count
        // (`draw::origin_line`).
        if g.rules.origin.on {
            let at = g.stand.live.filter(|h| h.origin).map_or(g.origin.home, |h| h.centre);
            let gather = g.stand.live.is_some_and(|h| h.origin && h.gather);
            if g.origin.formed > self.origin_told.0 {
                self.hud.alert("A heart is growing on a crystal (Space to look)", Some(at), theme::BAD);
            }
            if gather && !self.origin_told.1 {
                self.hud.alert("The slime gathers into its heart for a last stand", Some(at), theme::BAD);
            }
            if g.origin.broken > self.origin_told.2 {
                self.hud.alert("Heart broken: drain its crystal before another grows", Some(g.origin.home), theme::GOOD);
            }
            self.origin_told = (g.origin.formed, self.origin_told.1 || gather, g.origin.broken);
        }
        if g.core_down.is_some() && !self.core_told {
            self.core_told = true;
            self.hud.alert("The core is taken: the slime can no longer grow", Some(g.core), theme::GOOD);
        }
        if g.broken.is_some() != self.broken_told {
            self.broken_told = g.broken.is_some();
            if self.broken_told {
                self.hud.alert("The slime is broken: cut-off bits starve", None, theme::GOOD);
            } else {
                self.hud.alert("The slime is growing back from a crystal", None, theme::BAD);
            }
        }
        // A raid the slime sends (`Rules::raid`, 11-15): told once, where
        // it goes, so the player can look before it lands.
        if g.raids.sent.len() > self.raids_told {
            self.raids_told = g.raids.sent.len();
            if let Some(d) = g.raids.sent.last() {
                self.hud.alert(&raid_words(g, d), Some(d.to), theme::BAD);
            }
        }
        if g.stolen > self.stolen {
            // Not in the range's box, whose base sits on its firing line and
            // whose bank never runs dry.
            if self.range_box.is_none() && self.robbed_at.is_none_or(|r| t - r > 30.0) {
                self.hud.alert("The slime is at your base, eating the bank", Some(g.larder), theme::BAD);
                self.robbed_at = Some(t);
            }
            self.stolen = g.stolen;
        }
        // Only while shots cost food (`Rules::price`, 0 since 2026-11-12).
        let broke = g.rules.price > 0.0 && g.bank < g.rules.price;
        if broke && !self.broke {
            self.hud.alert("Out of food: soldiers cannot fire", None, theme::BAD);
        }
        self.broke = broke;
        if let Some(end) = g.end {
            println!("larder-world: {} on {} seed {}: {}; score {:+.3}", end.band(), self.name, self.args.seed, summary(g), g.score().unwrap_or(0.0));
            // A gun range box cleared is no round to replay.
            if self.range_box.is_none() {
                self.save_replay();
            }
        }
    }

    /// Finishes a step still running on the GPU and keeps its shots'
    /// marks (the headless pictures read whole steps).
    fn settle(&mut self) {
        self.catch_up();
        if let Some(g) = self.game.as_mut().filter(|g| g.in_flight()) {
            g.finish_step();
        }
        // The step's notes, as `step` takes them (the headless looks settle
        // every step). The kit and the rounds ran in `finish_step`
        // (`Game::gear_turn`); before the review after the bug sweep,
        // 2026-11-14, this was a copy without the kit, so no headless run
        // ever ran it, which the move into the game (11-20) rules out.
        self.catch_up();
    }

    /// The window's notes of a step a command finished: `Game::apply`
    /// finishes a running step first, and before the bug sweep
    /// (2026-11-14) the window never saw that step. Its bullets' legs,
    /// muzzle flashes and facings were lost, its hits cast no round and
    /// laid no trail, and the kit skipped it (both run in the game since
    /// 11-20, `Game::gear_turn`, so only the window's notes are left here). In the squad mode the cursor
    /// sent a command almost every frame (`Cmd::Face`, `Cmd::Fire`), so
    /// most steps went unseen: the owner's playtest, 08:01Z, "the gun
    /// animation gets messed up sometimes". Runs before the next step
    /// begins, so the game is the same as when every step was seen.
    fn catch_up(&mut self) {
        let Some(g) = self.game.as_mut() else { return };
        if g.in_flight() || g.world.ticks() <= self.seen {
            return;
        }
        self.seen = g.world.ticks();
        feel(&g.rounds.pops, &mut self.felt, &mut self.trauma, &mut self.stop, &mut self.stop_cool, (self.args.shake * shake_user(), self.args.hitstop));
        shot_marks(g, &mut self.tracers, &mut self.looks, self.listener.as_mut());
        if let Some(rb) = self.range_box.as_mut() {
            rb.saw(g);
        }
        if let Some(t) = self.run_tally.as_mut() {
            t.observe(g);
        }
        turret_fired(g, &mut self.blooks);
        step_notes(g, &mut self.blooks, &mut self.looks, &mut self.banked);
    }

    /// Once a drawn frame, after the steps: what the round should sound
    /// like now, to an ear on `ear` (the camera's view). The listener only
    /// reads the game (`sound::world`), so this cannot change it.
    fn hear(&mut self, dt: f32, ear: Ear) {
        let (Some(g), Some(l)) = (self.game.as_ref(), self.listener.as_mut()) else { return };
        if self.speaker.is_none() && self.tape.is_none() {
            return;
        }
        let t0 = Instant::now();
        // The kit's blasts (mines, thrown charges), heard where they went off.
        l.bangs(&g.kit.bangs);
        l.puffs(&g.kit.puffs);
        // The gun cards' payloads (sound pass two, 2026-11-20).
        l.pops(&g.rounds.pops, g.rounds.pops_gone);
        // The score: the planet's mood, the menus' own under a menu.
        l.mood = if self.menu.is_some() { slime_mould::sound::Mood::Menu } else { self.planet_mood };
        l.music = music_user();
        let mut cmds = l.hear(g, ear, dt.min(0.25), self.paused);
        // Under a menu, the music alone (2026-11-30, the owner: "The main
        // menu should just have the game music and no gun or other
        // sounds"): the round or dish behind it goes on, unheard. Its
        // one-shots are dropped, its textures fade (`Hush`), its voice
        // falls to nothing, and the menu's music plays at full. The menu's
        // own clicks (`ui_sound`) still answer a click.
        if self.menu.is_some() {
            cmds.retain_mut(|c| match c {
                SoundCmd::Score { hushed, .. } => {
                    *hushed = false;
                    true
                }
                SoundCmd::Hush(on) => {
                    *on = true;
                    true
                }
                SoundCmd::Body { level, .. } => {
                    *level = 0.0;
                    true
                }
                // The heartbeat is a target: it stops, not freezes.
                SoundCmd::Pulse { rate, .. } => {
                    *rate = 0.0;
                    true
                }
                // A landing behind a menu still starts the music at bar 1.
                SoundCmd::Cue { kind: slime_mould::sound::Cue::Landed, .. } => true,
                SoundCmd::Texture { .. } | SoundCmd::Master(_) | SoundCmd::Mix { .. } => true,
                _ => false,
            });
        }
        self.hear_us.push(t0.elapsed().as_secs_f32() * 1e6);
        if let Some(sp) = self.speaker.as_mut().filter(|_| self.sound_on) {
            sp.send(cmds.iter().copied());
        }
        if let Some((bank, tape)) = self.tape.as_mut() {
            for c in cmds {
                bank.apply(c);
            }
            let mut buf = vec![0.0f32; (dt * bank.sample_rate() as f32).round() as usize * 2];
            bank.render(&mut buf, 2);
            tape.extend_from_slice(&buf);
        }
    }

    /// The camera's view as the listener's ear.
    fn ear(&self) -> Ear {
        let (w, h) = self.camera.span();
        Ear { centre: self.camera.centre(), half: (w / 2.0, h / 2.0) }
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        self.landing_frame(event_loop);
        let t0 = Instant::now();
        let dt = self.last_frame.elapsed().as_secs_f32();
        self.last_frame = Instant::now();
        // The interval since the last frame, vsync's 16.7 ms when the GPU
        // keeps up: Auto's World detail steps by it (`autodetail`).
        self.auto_frame(dt * 1e3);
        if let Some(t) = self.note_toast.as_mut() {
            t.age += dt;
        }
        self.update_cursor(event_loop);
        if !self.in_menu() {
            // WASD pans only while paused (`Controls::wasd_pan`): set here
            // too, so a key held through P stops panning as play resumes.
            // (Also with no squad controlled, `SquadInput::free`.)
            self.controls.wasd_pan &= (self.paused || self.squad_free()) && self.game.as_ref().is_some_and(|g| g.end.is_none());
            self.controls.update(&mut self.camera, dt);
            self.squad_frame(dt);
        }
        let t_step = Instant::now();
        self.step(dt);
        if let Some(d) = self.card_dish.as_mut() {
            d.tick(dt);
        }
        let step_ms = t_step.elapsed().as_secs_f32() * 1e3;
        self.viewer_frame(dt);
        self.range_frame(dt);
        // The shop's hidden test fight (`testfight.rs`), a few ms a frame.
        self.test_fight_frame();
        // The dish under the menu plays on: a round it ends starts again.
        // (Not the gun range's paused under its armory.)
        // A run planet's dish ends at its mission's verdict (`open_menu`).
        let over = self.game.as_ref().is_some_and(|g| g.end.is_some()) || self.mission.as_ref().is_some_and(|m| m.verdict.is_some());
        if self.in_menu() && !self.armory && over {
            if let Err(e) = self.open_menu() {
                return self.fail(event_loop, e);
            }
        }
        let ear = self.ear();
        let t_hear = Instant::now();
        self.hear(dt, ear);
        let hear_ms = t_hear.elapsed().as_secs_f32() * 1e3;
        let t_prep = Instant::now();
        // The shake moves the camera for this frame's picture only: the
        // HUD is drawn on its own layer, and the cursor's aim reads the
        // still camera.
        let still = self.camera;
        let (sx, sy) = self.shake();
        (self.camera.x, self.camera.y) = (still.x + sx, still.y + sy);
        self.prepare();
        let prep_ms = t_prep.elapsed().as_secs_f32() * 1e3;
        let camera = self.camera;
        (self.camera.x, self.camera.y) = (still.x, still.y);
        let (Some(p), Some(view)) = (&self.pixels, self.view.as_ref()) else { return };
        let mut canvas_pass = self.canvas_pass.as_mut();
        let mut dish = self.card_dish.as_mut();
        let blit = self.blit.as_ref();
        // A field note's cut of the fight, drawn and sent on its own first
        // (once a find): the view writes its camera into one uniform
        // buffer, so a second draw in the frame's own encoder would take
        // the frame's camera for both.
        let mut cut = None;
        if let Some((c, spot)) = self.note_snap.take() {
            let keep = self.note_keep.get_or_insert_with(|| field_notes::keep_buffer(p.device()));
            if let Some(cp) = canvas_pass.as_ref() {
                let mut enc = p.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("field note cut") });
                field_notes::cut(&mut enc, view, &camera, spot, cp, c, keep);
                p.queue().submit([enc.finish()]);
                cut = Some(c);
            }
        }
        // `render_with` takes the swap chain's next image before it calls
        // this and submits and presents after: the times either side.
        let t_render = Instant::now();
        let mut rec = (0.0f32, 0.0f32);
        let res = p.render_with(|enc, target, ctx| {
            let t_rec = Instant::now();
            rec.0 = (t_rec - t_render).as_secs_f32() * 1e3;
            view.record(enc, &camera, None);
            // The shop card's live dish into the canvas's live rows, before
            // the canvas draws it (living card art, 2026-12-01).
            if let (Some(d), Some(cp)) = (dish.as_mut(), canvas_pass.as_ref()) {
                d.record(enc, cp);
            }
            if let Some(cp) = canvas_pass.as_mut() {
                cp.record(enc, &view.out, view.stride);
            }
            if let Some(b) = blit {
                b.draw((&ctx.device, &ctx.queue), enc, target, &view.out, view.stride, view.screen);
            } else {
                view.copy_to(enc, &ctx.texture);
                ctx.scaling_renderer.render(enc, target);
            }
            rec.1 = t_rec.elapsed().as_secs_f32() * 1e3;
            Ok(())
        });
        let present_ms = t_render.elapsed().as_secs_f32() * 1e3 - rec.0 - rec.1;
        if let Err(err) = res {
            return self.fail(event_loop, format!("render failed: {err}"));
        }
        // The cut is in its place: the card shows it, and the next frame
        // saves it as the page's picture (its GPU work done by then).
        if let Some(c) = self.note_save.take() {
            if let (Some(keep), Some(p)) = (self.note_keep.as_ref(), self.pixels.as_ref()) {
                field_notes::save_cut(p.device(), p.queue(), keep, c);
            }
        }
        if let Some(c) = cut {
            if let Some(t) = self.note_toast.as_mut().filter(|t| t.combo == c) {
                t.shot = true;
            }
            self.note_save = Some(c);
        }
        self.frame_ms.push(t0.elapsed().as_secs_f32() * 1e3);
        self.playlog.frame(t0.elapsed().as_secs_f32() * 1e3);
        if self.log_path.is_some() && self.log_parts.len() < 4096 {
            self.log_parts.push([step_ms, hear_ms, prep_ms, rec.0, rec.1, present_ms]);
        }
        let since = self.report_at.elapsed().as_secs_f32();
        if since >= 10.0 && !self.frame_ms.is_empty() {
            // The frame's CPU time (the game's steps, their read-backs, the
            // HUD and recording the view): the W2c gate is under 10 ms p95
            // on the GTX 1070.
            let mut ms = std::mem::take(&mut self.frame_ms);
            ms.sort_by(f32::total_cmp);
            let at = |q: f32| ms[((ms.len() - 1) as f32 * q).round() as usize];
            println!("larder-world: {:.0} frames a second, frame p50 {:.2} ms p95 {:.2} ms max {:.2} ms; {:.1} game steps a second", ms.len() as f32 / since, at(0.5), at(0.95), at(1.0), self.steps as f32 / since);
            if !self.hear_us.is_empty() {
                let us = std::mem::take(&mut self.hear_us);
                println!("larder-world: sound {}: listener mean {:.1} us max {:.1} us a frame", if self.sound_on { "on" } else { "off" }, us.iter().sum::<f32>() / us.len() as f32, us.iter().fold(0.0f32, |a, &b| a.max(b)));
            }
            self.steps = 0;
            self.report_at = Instant::now();
        }
    }

    /// The frame's ground, marks, HUD and canvas, ready to record.
    /// Everything drawn this frame, with each soldier drawn between where
    /// its last step's walk began and ended, by how far the frame is
    /// through to the next step (`between`, `Game::drawn_between`): the
    /// game steps 15 times a second, and drawn at its steps a squad jumped
    /// every fourth frame at 60 while the camera glided, so every soldier
    /// shook on the screen (squad movement rework, 2026-11-16).
    fn prepare(&mut self) {
        let a = self.between();
        let own = self.game.as_mut().map(|g| g.drawn_between(a));
        self.prepare_now();
        if let (Some(g), Some(own)) = (self.game.as_mut(), own) {
            g.put_back(&own);
        }
    }

    /// One frame's time (ms) for Auto's World detail (`autodetail`): the
    /// interval between frames in the window, the frame's own time in the
    /// bench. Nothing when the player chose a step.
    fn auto_frame(&mut self, ms: f32) {
        // (The frame readout, Options > Screen, keeps the same times.)
        self.hud.frame(ms);
        if detail_user() == "Auto" {
            self.auto_detail.frame(ms);
        }
    }

    fn prepare_now(&mut self) {
        // The world detail (`settings::detail_percent`, 11-22; steps
        // 11-24): the view draws the world at this percent of the
        // screen's pixels each way. Auto's follows the frame rate
        // (`autodetail`).
        if let Some(v) = self.view.as_mut() {
            let pct = if detail_user() == "Auto" { self.auto_detail.percent(v.screen) } else { settings::detail_percent(detail_user(), v.screen) };
            v.set_percent(pct);
        }
        self.refresh_ground();
        let between = self.between();
        if let (Some(g), Some(v)) = (self.game.as_ref(), self.view.as_mut()) {
            v.set_time(g.time());
            // The water's moving surface glides between the game's steps
            // as the bullets do (`between`): at 15 steps a second it moved
            // in visible jumps at 60 frames.
            v.set_water_time(g.time() + between * g.rules.frame_ticks as f32 / g.rules.tps as f32);
            // The soldiers in water press it down where they stand, so the
            // ones walking through it leave wakes (`View::set_waders`).
            let d = &g.world.e.dish;
            let waders: Vec<(f32, f32, f32)> = g
                .soldiers
                .iter()
                .filter(|s| s.alive && s.x >= 0.0 && s.y >= 0.0 && s.x < d.w as f32 && s.y < d.h as f32 && d.wet.get(s.y as usize * d.w + s.x as usize).copied().unwrap_or(false))
                .map(|s| (s.x, s.y, WADER_R))
                .collect();
            v.set_waders(&waders);
            v.set_alarm_side((g.world.e.done % 2) as u32);
            // The lure's field as rings on the ground (Look and
            // interface's `set_steer`, 2026-11-18), while the engine holds
            // one: the third quarter of the cells' region of `news`
            // (`Engine::write_lure_field`). Each frame, since a lure
            // stands and falls in play; 0 hides the rings. The world's
            // setup bound `news` (`set_dense`), which the view needs first.
            let e = &g.world.e;
            let b = slime_mould::mould::big::RAID_BLOCK;
            let nb = (e.dish.w.div_ceil(b) * e.dish.h.div_ceil(b)) as u32;
            let field = (e.dense_at / 4) as u32 + slime_mould::gpu::DENSE_HEAD as u32 + e.n + 2 * nb;
            // Only round a standing Lure (or siren): ore and cores are lures
            // too (`LureMark`), and their rings spread across the map round
            // a thing you cannot place or move (owner's play, 11-20 23:17Z:
            // "Why do they have circles that spread across the whole map?").
            let lure_up = g.buildings.iter().any(|b| b.alive && matches!(b.kind, slime_mould::mould::larder_world::Kind::Lure | slime_mould::mould::larder_world::Kind::Siren));
            v.set_steer(if e.lured && lure_up { field } else { 0 });
            // How far it reaches, as `time_lure_paths` builds it, so no
            // ring is drawn on its rim (Look and interface, 2026-11-18).
            v.set_steer_reach(((g.rules.lure_reach.max(0.0) * g.world.scale()) as u32) as f32);
            // The mini-bosses' bodies (2026-11-16): each live or fading
            // one's lump, centre, look by its kind, strength by its grade,
            // look left by its fade and a leech's fill by its take.
            let looks = g.lump_looks();
            // Each lump's centre as the world last read it out, fresher than
            // a boss's `centre` (kept once a game second): a pouncer's leap
            // lasts about a second, so its shadow stayed where it set off
            // (the mini-boss look thread, 2026-12-02).
            let raw_at = g.world.lumps();
            let mut now_at = [None; slime_mould::world::view::MAX_LUMPS];
            for (k, r) in raw_at.iter().enumerate().take(now_at.len()) {
                let eased = r.map(|(x, y, _)| ease_lump_at(self.lump_at[k], (x, y)));
                self.lump_at[k] = eased;
                now_at[k] = eased;
            }
            let mut lumps = [LumpBody::default(); slime_mould::world::view::MAX_LUMPS];
            for b in g.bosses.live.iter().chain(g.bosses.fading.iter().map(|f| &f.0)) {
                let code = looks.get(b.lump).copied().unwrap_or(0);
                let look = match (code & 7, self.args.boss_look) {
                    (0, _) => LumpLook::Plain,
                    (_, Some(l)) => l,
                    (k, None) => kind_look(k),
                };
                // Bit 8 fading, bits 9-15 how far through (0-127).
                let remain = if code & 1 << 8 != 0 { 1.0 - ((code >> 9) & 127) as f32 / 127.0 } else { 1.0 };
                let take = if b.kind == slime_mould::mould::larder_world::BossKind::Leech { b.stolen.max(0.0) } else { 0.0 };
                if let Some(l) = lumps.get_mut(b.lump) {
                    // The grade is bits 4-7 (the word is a u16 since the
                    // fade went in above it, bits 8-15).
                    // Bit 3: out on its errand (not gathering), so its
                    // members' own density carries its look.
                    let held = if code & 8 != 0 { 1.0 } else { 0.0 };
                    let tell = if remain < 1.0 { 0.0 } else { boss_tell(g, b, code) };
                    // In the air (the behaviour thread's move 2, a
                    // pouncer's leap: its progress over flight and settle),
                    // its height as sin(pi x progress), that thread's
                    // proxy (the flight is a push at a constant pace).
                    // A hunter's alone: a roller's move 2 is its roll, on
                    // the ground (the behaviour thread's step 3, 12-02).
                    let leaping = b.kind == slime_mould::mould::larder_world::BossKind::Hunter;
                    let lift = if leaping && code & 1 << 8 == 0 && (code >> 9) & 3 == 2 { (std::f32::consts::PI * ((code >> 11) & 31) as f32 / 31.0).sin() } else { 0.0 };
                    let mut radius = (b.members as f32 / (std::f32::consts::PI * LUMP_DENSITY)).sqrt();
                    let bury = boss_bury(g, b, code);
                    let mut at = now_at.get(b.lump).copied().flatten().unwrap_or(b.centre);
                    // In the air: on the line from take-off to its landing
                    // spot by its progress (the flight is a push at a
                    // constant pace), at its take-off size.
                    let flying = leaping && code & 1 << 8 == 0 && (code >> 9) & 3 == 2;
                    match (b.phase, self.lump_ground.get(b.lump).copied().flatten()) {
                        (slime_mould::mould::larder_world::BossPhase::Leap(to, _), Some((from, r0))) if flying => {
                            let k = ((code >> 11) & 31) as f32 / 31.0;
                            at = (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
                            radius = radius.max(r0);
                        }
                        _ if lift <= 0.0 => {
                            if let Some(gr) = self.lump_ground.get_mut(b.lump) {
                                *gr = Some((at, radius));
                            }
                        }
                        _ => {}
                    }
                    // A roller in its roll (the behaviour thread's step 3,
                    // `BossPhase::Roll`): the way to the point it rolls for.
                    let dir = match b.phase {
                        // None once within its body of that point: the
                        // phase changes once a game second, and past `to`
                        // the way pointed back, so the burn lit its back
                        // (the review, 12-02).
                        slime_mould::mould::larder_world::BossPhase::Roll(to, _) if remain >= 1.0 && (to.0 - at.0).hypot(to.1 - at.1) > radius.max(4.0) => (to.0 - at.0, to.1 - at.1),
                        _ => (0.0, 0.0),
                    };
                    // How far it has turned over: the ground it covers
                    // while it rolls, over its radius (a ball rolling
                    // without slipping), so its tread bands move with it
                    // and stop when it stops (no clock: a pattern moving on
                    // its own read as painted).
                    let rolled = match self.lump_roll.get_mut(b.lump) {
                        Some(slot) => {
                            let (last, mut d) = slot.unwrap_or((at, 0.0));
                            if dir != (0.0, 0.0) {
                                d += (at.0 - last.0).hypot(at.1 - last.1).min(radius.max(1.0));
                            }
                            *slot = Some((at, d));
                            d
                        }
                        None => 0.0,
                    };
                    let roll = rolled / radius.max(4.0);
                    *l = LumpBody { at, look, strength: ((code >> 4) & 15) as f32 / 15.0, remain, fill: take / (take + LEECH_HALF), held, tell, lift, radius, bury, dir, thin: 0.0, roll };
                }
            }
            // A mortar's shell, a siphon's tendril, a herald's surge (the
            // behaviour thread's own lumps, `Bosses::shells`): their look
            // word is the boss's, so they draw in its colour, flung or
            // landed. Without them the thrown members fell back to the
            // slime's orange (the mini-boss look thread, 12-02: a mortar's
            // shell flew as orange pellets off a moss body, run
            // 1795119328:2, 22.25 s).
            for sh in &g.bosses.shells {
                let code = looks.get(sh.lump).copied().unwrap_or(sh.look);
                let look = match (code & 7, self.args.boss_look) {
                    (0, _) => continue,
                    (_, Some(l)) => l,
                    (k, None) => kind_look(k),
                };
                let mut at = now_at.get(sh.lump).copied().flatten().unwrap_or(sh.target);
                // Out over its last `SHELL_FADE`: dropped from `shells`
                // at `until`, its colour popped back to the slime's in one
                // frame (the review, 12-02).
                let left = sh.until.saturating_sub(g.world.ticks()) as f32 / (SHELL_FADE * g.rules.tps as f32).max(1.0);
                // A mortar's lob (`shell_arc`): its flight as the throw's
                // (`bosses::MORTAR_FLING` x the walker's step a fine step).
                let (mut lift, mut radius) = (0.0, 0.0);
                if code & 7 == 5 {
                    let now_t = g.world.ticks();
                    // From the mortar that threw it (the live one of the
                    // Mortar's look nearest its target): the shell's own
                    // lump has no readout until it lands, so `at` is the
                    // target itself and the first try drew no arc at all.
                    let from = g.bosses.live.iter().filter(|b| b.kind.look() == slime_mould::mould::larder_world::BossKind::Mortar).map(|b| b.centre).min_by(|p, q| {
                        let dp = (p.0 - sh.target.0).hypot(p.1 - sh.target.1);
                        let dq = (q.0 - sh.target.0).hypot(q.1 - sh.target.1);
                        dp.total_cmp(&dq)
                    });
                    let arc = *self.shell_arc[sh.lump].get_or_insert_with(|| {
                        let from = from.unwrap_or(at);
                        let d = (sh.target.0 - from.0).hypot(sh.target.1 - from.1);
                        let steps = (d / (g.world.walker_step() * SHELL_FLING).max(1e-3)).round().max(1.0);
                        (now_t, from, steps / g.world.fine_steps().max(1) as f32, d)
                    });
                    let k = now_t.saturating_sub(arc.0) as f32 / arc.2.max(1.0);
                    if k < 1.0 {
                        lift = (std::f32::consts::PI * k).sin();
                        radius = arc.3 * SHELL_ARC;
                        at = (arc.1 .0 + (sh.target.0 - arc.1 .0) * k, arc.1 .1 + (sh.target.1 - arc.1 .1) * k);
                    }
                }
                if let Some(l) = lumps.get_mut(sh.lump) {
                    *l = LumpBody { at, look, strength: ((code >> 4) & 15) as f32 / 15.0, remain: left.clamp(0.0, 1.0), fill: 0.0, held: 1.0, tell: 0.0, lift, radius, bury: 0.0, dir: (0.0, 0.0), thin: 1.0, roll: 0.0 };
                }
            }
            for (k, arc) in self.shell_arc.iter_mut().enumerate() {
                if !g.bosses.shells.iter().any(|sh| sh.lump == k) {
                    *arc = None;
                }
            }
            for (k, r) in self.lump_roll.iter_mut().enumerate() {
                if !g.bosses.live.iter().any(|b| b.lump == k) {
                    *r = None;
                }
            }
            // The fruit (`fruit.rs`, 2026-11-20): its own look, its
            // strength its ripeness, its members' density carrying it.
            if let Some((l, at, ripe)) = g.fruit_looks() {
                if let Some(b) = lumps.get_mut(l) {
                    *b = LumpBody { at, look: LumpLook::Fruit, strength: ripe, remain: 1.0, fill: 0.0, held: 1.0, tell: 0.0, lift: 0.0, radius: 0.0, bury: 0.0, dir: (0.0, 0.0), thin: 0.0, roll: 0.0 };
                }
            }
            // The last-stand heart (`stand.rs`, 2026-11-20): its own look,
            // its strength what is left of it.
            if let Some((l, at, left)) = g.heart_looks() {
                if let Some(b) = lumps.get_mut(l) {
                    *b = LumpBody { at, look: LumpLook::Heart, strength: left, remain: 1.0, fill: 0.0, held: 1.0, tell: 0.0, lift: 0.0, radius: 0.0, bury: 0.0, dir: (0.0, 0.0), thin: 0.0, roll: 0.0 };
                }
            }
            v.set_lumps(&lumps);
        }
        self.marks();
        // Always, zoomed out too, so the bottom bar never rearranges with the
        // zoom (owner, 11-14 20:19Z); M still hides it.
        let minimap = self.view.as_ref().is_some_and(|v| v.minimap);
        let hover = self.controls.cursor.filter(|&p| !self.hud.over(p)).and_then(|p| self.camera.world_at(p));
        let aim = self.controls.cursor.and_then(|p| self.hud.aim(p, &self.camera));
        let ghost = self.hud.targeting().and_then(|(id, _, from)| aim.map(|h| (id, h, from)));
        // A pump snaps to the crystal under the cursor (owner, 2026-11-15).
        let ghost = ghost.map(|(id, at, from)| match (id, self.game.as_ref()) {
            (PUMP, Some(g)) => (id, g.pump_crystal(at).map_or(at, |c| g.world.crystals()[c].0), from),
            _ => (id, at, from),
        });
        // Placing a building: a faint ring where its builders will stand and
        // raise it from (`BuildRules::reach`; 2026-11-14, the build-flow
        // thread), so a turret by the slime can be placed with that ring
        // on the near side of the ground the squad holds.
        if let (Some((id, at, _)), Some(g)) = (ghost, self.game.as_ref()) {
            if build_kind(id).is_some() {
                self.marks.ring(at, g.rules.build.reach * g.world.scale(), [235, 220, 180, 110]);
            }
        }
        // (The Run row's "under way": asked again only when the run moved
        // on or was saved again, `run_mid`.)
        if self.menu.is_some() {
            let key = self.run.as_ref().map(|r| (r.seed, r.depth, self.run_saved.len()));
            if key.is_some() && self.run_mid.map(|m| m.0) != key {
                self.run_mid = key.map(|k| (k, self.planet_saved().is_some()));
            }
        }
        let model = self.model(hover, ghost);
        if let (Some(c), Some(menu)) = (self.canvas.as_mut(), self.menu.as_mut()) {
            // The start menu instead of the HUD, over the whole map. The
            // run as its Run row tells it (Look D, 11-24).
            menu.run_now = self.run.as_ref().filter(|r| !r.range).map(menu::run_view);
            if let (Some(v), Some((_, mid))) = (menu.run_now.as_mut(), self.run_mid) {
                v.mid = mid;
            }
            c.clear();
            menu.draw(c);
            if let Some(cp) = self.canvas_pass.as_mut() {
                cp.upload(c);
            }
            if let Some(v) = self.view.as_mut() {
                v.minimap_box = None;
                v.minimap_off = true;
                v.set_marks(&self.marks);
            }
            self.card_dish_frame();
            return;
        }
        if let Some(mut c) = self.canvas.take() {
            c.clear();
            self.hud.draw(&model, &self.controls, &self.camera, minimap, &mut c, &mut self.marks);
            self.camera.set_inset(self.hud.top, c.screen.1 as f32 - self.hud.bottom);
            // The slime viewer's panel over the HUD.
            self.viewer_draw(&mut c);
            // The gun range's stats panel (`rangebox.rs`).
            self.range_draw(&mut c);
            // A field note's find, in the corner (`field_notes::Toast`).
            if let Some(t) = self.note_toast.as_ref() {
                if !t.draw(&mut c, self.hud.top) {
                    self.note_toast = None;
                }
            }
            if let Some(cp) = self.canvas_pass.as_mut() {
                cp.upload(&mut c);
            }
            self.canvas = Some(c);
        }
        if let Some(v) = self.view.as_mut() {
            v.minimap_box = self.hud.minimap_box;
            v.minimap_off = false;
            v.set_marks(&self.marks);
            v.set_shield_shown(self.game.as_ref().is_some_and(|g| g.shield_drawn()));
            let cam = &self.camera;
            v.set_lights(&self.lights, (cam.x, cam.y, cam.x + cam.screen.0 / cam.zoom, cam.y + cam.screen.1 / cam.zoom));
            v.set_doors(&self.doors, (cam.x, cam.y, cam.x + cam.screen.0 / cam.zoom, cam.y + cam.screen.1 / cam.zoom));
        }
    }

}

/// Binds `v` to `game`'s world: its buffers, look, crystals and slime
/// look (`body`). The window's view at each round's start, and the shop's
/// card dish (`card_dish`, 2026-12-01) on its own small world.
fn wire_view(v: &mut View, game: &Game<GpuWorld>, ground: &wgpu::Buffer, body: slime_mould::world::view::SlimeLook) {
    let e = &game.world.e;
    let size = (e.dish.w, e.dish.h);
    v.set_world(&e.frame, size);
    v.set_look(&e.look, ground, &e.walkers, e.n);
    v.set_alive(e.grows.then_some(&e.energy));
    // The Sleeper's crust (Look B, 11-20): each walker's life word.
    v.set_life(Some(&e.spec));
    // The Grudge's scars (Look B, 11-20): the engine's damage memory.
    v.set_scar(Some(&e.crater));
    // Each walker's news of food (plan C8, 2026-11-14): a cut-off
    // walker's speck amber while it leans, red once it bolts; the
    // mould ashen by the share cut off. Only when the world withers
    // (news is kept then).
    let ws = &game.world.s;
    v.set_news(e.withers.then_some((&e.news, &e.state)), ws.wither_lag, ws.panic_lean);
    // The dense words, always where the world grows: a lump's
    // members are marked in them (bits 25-27, the mini-bosses,
    // 2026-11-16). The ripening's warmth (`ripe_at`) is 0 since
    // condensing was deleted (11-17); the view's bronze reads bit
    // 16, which nothing sets now.
    let dense = e.grows;
    v.set_dense(dense.then_some((&e.news, &e.state)), (e.dense_at / 4) as u32 + slime_mould::gpu::DENSE_HEAD as u32, 0);
    // Plants, their fire and the char (11-14), from the same buffer.
    v.set_plants(e.plants.then_some((&e.news, &e.state)), (e.plant_at / 4) as u32 + slime_mould::gpu::PLANT_HEAD as u32, e.dish.flora_of.unwrap_or(0) as u32);
    // The crust (2026-11-17, the simulation-use plan's E1a), from
    // the same buffer, when the world has one (`crust=1`).
    v.set_crust((e.crust_at > 0).then_some((&e.news, &e.state)), (e.crust_at / 4) as u32);
    // Set slime (E2b), from the block after the crust's set words.
    v.set_setting((e.crust_at / 4) as u32 + e.cells + e.n);
    // The Mind statuses on the slime they hold (Look A5,
    // 2026-11-18): each slot's Mind word, after the gas's
    // (`Engine::mind_words`), fading over a status's last 1.5 s.
    let mind_at = (e.gas_at / 4) as u32 + slime_mould::gpu::GAS_SLOTS as u32 + e.n;
    let fine_tps = game.rules.tps as f32 * game.world.fine_steps() as f32;
    v.set_minds(Some((&e.news, &e.state)), mind_at, (1.5 * fine_tps).round() as u32);
    // The squads' energy shields (12-03, `larder_world::shields`): their
    // block of the same buffer, drawn while one is up or fading.
    v.set_shield(Some((&e.news, &e.state)), (e.shield_at / 4) as u32);
    // The slime's own look (Look B, 2026-11-19), by its tier, and a
    // walker's pace in dish cells over the look's streak.
    let pace = game.world.s.step / game.world.scale() * fine_tps;
    v.set_slime_look(body, pace * slime_mould::world::view::STREAK_SECS);
    // The veins (Look B, 11-28) while the streaming body sorts the
    // slime into lanes (`stream`, Experiments), and only then.
    v.set_veins(if game.world.s.stream > 0.0 && game.world.s.stream_lanes > 0.0 { 1.0 } else { 0.0 });
    // The crystals as hexagons at screen resolution (the owner's
    // playtest, 2026-11-14: "The crystals are pixelated").
    let gems: Vec<((f32, f32), f32)> = game.world.crystals().iter().enumerate().map(|(i, c)| (c.0, game.world.crystal_r(i))).collect();
    v.set_crystals(&gems, &e.dish.pile_of);
    // Their charge live from the engine, so a crystal sinks, dims
    // and greys where it is taken, and glows where it is being
    // taken (the owner's playtest, 04:53Z: "harvesting crystals
    // could look way better").
    if !e.dish.pile_fill.is_empty() {
        v.set_charge(Some((&e.charge, &e.dish.pile_fill)));
    }
    // The engine's alarm field, so a siren's call (and a shot's
    // alarm) is the field itself spreading and fading (the art
    // director, 11-14: not rings timed from the call); full at a
    // siren's call. Drawn on the slime it reaches, as the slime's
    // own colour (the look lane, 11-17; the `alarm_look=` key that
    // scaled the old haze went with the haze).
    v.set_alarm(Some([&e.germ[0], &e.germ[1]]), game.rules.build.siren_alarm);
    // The prey trail (the scent thread's experiment), drawn when on.
    v.set_prey(game.world.s.prey_life > 0.0, Some((&e.state, e.prey_fresh_steps(&game.world.s))));
    // The body's walkers a cell, from the start's living walkers
    // (the look's `body`; a growing world has ten slots a walker).
    v.set_body_density(e.alive() as f32 / (size.0 * size.1) as f32);
}

/// `cut=T,X,Y,R[,HOLD[,WIDTH]]` and `cutsquad=X,Y[,T[,N]]` (the slime-enemy
/// thread, 2026-11-13): a ring WIDTH world units wide (6) from R out round
/// (X, Y) taken off the ground at game second T for HOLD seconds (for
/// good), and where N of the squad (all) are set down at game second T (the
/// cut's) and stay, whatever the hand orders (does a cut-off part charge
/// it?).
#[derive(Clone, Copy, Debug)]
struct Cut {
    t: f32,
    x: f32,
    y: f32,
    r: f32,
    hold: f32,
    width: f32,
    squad: Option<(f32, f32, f32, usize)>,
}

/// The bench's settings (`-- bench=SECS` and the keys after it).
struct Bench {
    secs: f32,
    hand: String,
    fps: f32,
    screen: (u32, u32),
    stamps: bool,
    grid: usize,
    /// `sound=PATH`: the round's sound on tape (`App::tape`), heard each
    /// frame as the window hears it, and written to PATH unless it is
    /// empty.
    sound: Option<String>,
    /// `fast=1`: the window's fast forward, four game steps a step's time.
    fast: bool,
    /// `passes=N`: after the timed run, N more game steps with every GPU
    /// pass timed on its own (`GpuWorld::profile`), as a table a pass.
    passes: u32,
    /// `settle=1`: each step finished on the frame it began, as the census
    /// plays (`Game::step`), so the hand's plans never wait on the GPU.
    settle: bool,
    /// `squad1=1`: the squad's unit passes on one thread, as before
    /// 2026-11-12 (`Engine::squad_one`).
    squad1: bool,
    /// `spread=0`: each step's ticks all on the step's frame (`App::spread`).
    spread: bool,
    /// `centre=X,Y[,ZOOM]`: the camera's place and zoom for the timed run
    /// (11-14, the technical lead): the view's cost is a screen pixel's
    /// shading plus `prep`'s fine cells, which grow with the zoom (two a
    /// cell each way from zoom 6), so the draw is timed at the opening zoom
    /// and at `MAX_ZOOM` (24) over the body, not only where the window opens.
    view: Option<(f32, f32, f32)>,
    /// `viewpasses=N`: after the timed run, N more frames with each of the
    /// view's passes timed alone (`View::record_each`), as a table a pass.
    viewpasses: u32,
}

/// A soldier's reach in the water's ripples, world cells (`View::set_waders`).
const WADER_R: f32 = 1.2;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Shake and hit-stop are on in the game (the owner's card, 2026-11-20
    // 22:05Z: "Turn them on"); `Args::default()` keeps them at 0 for the
    // tests' rounds, and `shake=0 hitstop=0` turns them off for a film.
    let mut args = Args { map: Some("fork".into()), seed: 1, scale: 2, walkers: 5000, voice: true, shake: 1.0, hitstop: 1.0, ..Default::default() };
    let (mut look, mut hand, mut at, mut screen, mut wav) = (None, "rush".to_string(), vec![5.0, 30.0, 60.0], (1280u32, 800u32), None);
    // `runbot=SEED[:TO]`: the run bot plays run SEED from planet 1 to
    // planet TO (3) or a loss, with no window: the strategy bot's whole run
    // (`league::whole_run`) with `runbot::PLAN` or `plan=`.
    let mut runbot: Option<(u64, u32)> = None;
    // `league=...` and `plan=PLAN`: the strategy league (`league.rs`).
    let (mut league_job, mut league_plan) = (None::<league::Job>, String::new());
    // `branch=FILE alts=A;B reps=K horizon=H`: alternatives played from a
    // league save (`league/saves.rs`; `save_at=` and `saves=` write them).
    let (mut branch, mut alts, mut reps, mut horizon) = (None::<String>, String::new(), 3u32, 60.0f32);
    // `gunlab=DEPTH:SEED[:SECS]` with `deck=CARDS` (and `gun=KIND`): one
    // deck on one planet with the bot hand (`runbot::gun_lab`).
    let mut gunlab: Option<(u32, u64, f32)> = None;
    // `testfight=DEPTH:SEED` (with `gun=` and `deck=`, as `gunlab=`): the
    // shop's hidden test fight of that gun, printed (`testfight::print`).
    let mut testfight: Option<(u32, u64)> = None;
    let mut deck = String::new();
    // `arena=N[:focus|guard|close]`: the gun lab's arena, N soldiers and no
    // economy (`runbot::arena_hand`); `close` walks the squad into the
    // thickest slime (the shop's "walking in" number); `tail=T`: seconds
    // more with fire held.
    let mut arena = 0usize;
    let mut focus = false;
    let mut guard = false;
    let mut close = false;
    let mut tail = 0.0f32;
    let (mut bench_secs, mut fps, mut stamps, mut grid, mut fast, mut passes) = (None::<f32>, 60.0f32, true, 0usize, false, 0u32);
    let (mut settle, mut squad1, mut spread) = (false, false, true);
    let mut viewpasses = 0u32;
    let mut holes = false;
    let mut bank = None;
    let mut centre = None;
    let mut hover = None;
    let mut hover_to = None;
    let mut scroll = 0i32;
    let mut drags: Vec<(String, String)> = Vec::new();
    let mut select = true;
    let mut cut = None;
    let mut booms: Vec<(f32, f32, f32, Option<Vec<rounds::Card>>)> = Vec::new();
    let mut bosses: Vec<(f32, f32, f32)> = Vec::new();
    let mut turrets: Vec<(Kind, (f32, f32), f32)> = Vec::new();
    let mut renders: Vec<usize> = Vec::new();
    // Whether the command line picks the mould (`shape=`, `walkers=`); if
    // not, and no mission does, it is shape C (`DEFAULT_SHAPE`).
    let mut chosen = false;
    // `menu=1` opens the start menu with the command line's values preset,
    // `menu=0` never; with no arguments at all the window opens on it.
    // With `look=`, `menu=PAGE` films that page over the round.
    let mut menu_flag: Option<String> = None;
    // Whether the command line says `mode=`: if not, a window plays the
    // squad mode (owner 2026-11-15 07:57Z: "squad mode is default mode");
    // the no-window films and censuses (`look=`) and the bench keep the RTS round they
    // were written for unless they say `mode=squads`.
    let mut mode_given = false;
    // (`ui=` alone still opens on the menu: it only sizes the UI.)
    let bare = std::env::args().skip(1).all(|a| a.starts_with("ui="));
    let mut ui = None;
    let mut viewer_at = 0u32;
    let mut tweaks_window = false;
    for a in std::env::args().skip(1) {
        let (k, v) = a.split_once('=').ok_or_else(|| format!("expected key=value, got {a}"))?;
        match k {
            "map" => args.map = (v != "noise").then(|| v.to_string()),
            "seed" => args.seed = v.parse()?,
            "scale" => args.scale = v.parse()?,
            "walkers" => {
                args.walkers = v.parse()?;
                chosen = true;
            }
            "mission" => args.mission = Some(v.to_string()),
            "run" => {
                // `run=SEED` or `run=SEED:DEPTH` (a run landing on planet
                // DEPTH, to film a deep planet's level).
                // `run=SEED:DEPTH:BODIES` also owns plain device bodies
                // ("grenade+mine", `BodyKind` words), to film the device
                // slot's HUD (Look, 11-24).
                let (seed, depth) = v.split_once(':').unwrap_or((v, "1"));
                let (depth, bodies) = depth.split_once(':').unwrap_or((depth, ""));
                // `run=SEED:6h` (the star map, 2026-11-26): lands on step
                // 6's Safe, Fair or Hard planet (s, f, h), the route Fair
                // before it, to film one pip beside another.
                let (depth, pip) = match depth.strip_suffix(['s', 'f', 'h']) {
                    Some(d) => (d, depth.chars().last()),
                    None => (depth, None),
                };
                let mut r = Run::new(seed.parse()?);
                r.depth = depth.parse::<u32>()?.clamp(1, slime_mould::mould::run::PLANETS);
                if let Some(c) = pip {
                    use slime_mould::mould::route::Pip;
                    let want = match c {
                        's' => Pip::Safe,
                        'f' => Pip::Fair,
                        _ => Pip::Hard,
                    };
                    let k = r.star_map().steps[r.depth as usize - 1].iter().find(|n| n.pip == want).map(|n| n.k).ok_or("run=SEED:STEPs|f|h: that step has no planet of that pip")?;
                    r.route.resize(r.depth as usize - 1, slime_mould::mould::run::Leg::default());
                    r.route.push(slime_mould::mould::run::Leg { k, heat: false });
                }
                for w in bodies.split('+').filter(|w| !w.is_empty()) {
                    let kind = slime_mould::mould::bodies::BodyKind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(w)).ok_or("run=SEED:DEPTH:BODIES: grenade, mine, line or canister, joined by +")?;
                    // Bought as the shop buys it (`Pick::Body`), which
                    // also unlocks its tool.
                    let b = slime_mould::mould::bodies::Body::plain(kind);
                    r.points += b.price();
                    r.body_offers.push(b);
                    r.pick(slime_mould::mould::run::Pick::Body(r.body_offers.len() - 1));
                }
                args.run = Some(r);
            }
            "range" => args.range = Some(Run::range(v.parse()?)),
            "box" => args.range_box = Some(slime_mould::mould::range_box::Spec::parse(v)?),
            // `endless=SEED`: the endless mode on that seed (`Run::endless`).
            "endless" => args.run = Some(Run::endless(v.parse()?)),
            "dev" => args.dev = v != "0",
            // `viewer=PLANET`: the slime viewer on that planet's slime
            // (`viewer.cmd` gives 1).
            "viewer" => viewer_at = v.parse::<u32>().map_err(|_| "viewer=PLANET (1 to 8; 0 is off)")?,
            "grow" => args.grow = Some(v.parse()?),
            "mode" => {
                mode_given = true;
                args.squads = match v {
                    "squads" => true,
                    "rts" => false,
                    _ => return Err("mode=squads|rts".into()),
                }
            }
            "crater" => args.crater = Some(v.parse()?),
            "scent" => args.scent = v != "0",
            "follow" => args.follow_boss = v == "boss",
            "boss_look" => args.boss_look = Some(LumpLook::parse(v).ok_or_else(|| format!("boss_look={v}: plain, ember, violet, ink or bone"))?),
            "core_pull" => args.core_pull = Some(v.parse()?),
            "bullet" => args.bullet = Some(v.parse()?),
            "own" => {
                args.own = v != "0";
                if args.own && args.map.as_deref() == Some("fork") {
                    args.map = None; // the default map gives way to the garden's race world
                }
            }
            "mass" => args.mass = Some(v.parse()?),
            "shape" => {
                chosen = true;
                let (walkers, keys) = shape_keys(v).ok_or("shape=a|b|c|d|e (the shapes page's films)")?;
                args.walkers = walkers;
                args.keys.extend(keys.iter().map(|(k, v)| (k.to_string(), v.to_string())));
            }
            "wade" => args.wade = Some(v.parse()?),
            "shake" => args.shake = v.parse()?,
            // `detail=auto|100|85|75|67|60|50|40` (or full, half): the
            // world detail (`settings::DETAIL_STEPS`).
            "detail" => set_detail_user(v),
            "hitstop" => args.hitstop = v.parse()?,
            "real" => args.real = v != "0",
            "sink" => args.sink = Some(v.parse()?),
            // `spray=SECS[,SHARE]`: the spray's seconds (0 off) and the
            // share of each shot's kills that spray (`Rules::spray_share`).
            "spray" => {
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                args.spray = match w.as_slice() {
                    [s] => Some((*s, 1.0)),
                    [s, share] => Some((*s, *share)),
                    _ => return Err("spray=SECS or spray=SECS,SHARE".into()),
                };
            }
            "aim" => {
                let v: Vec<f32> = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<_, _>>()?;
                args.aim = Some(v.try_into().map_err(|_| "aim=STRIKE,EVERY,SPREAD")?);
            }
            "gun" => {
                gun_of(v, 1, 1)?;
                args.gun = Some(v.to_string());
            }
            "ammo" => {
                if v.parse::<u32>().is_err() && rounds::parse(v).is_none() {
                    return Err(format!("ammo=: a number, or a round such as ammo/plain/slug/0/160/60/90/60/6+blast (got {v})").into());
                }
                args.ammo = Some(v.to_string());
            }
            // `version=1`: says which build this is and stops (CI checks
            // its Windows build starts with it; no window, no GPU).
            "version" => {
                println!("larder-world {}", slime_mould::build::build().long());
                return Ok(());
            }
            "look" => look = Some(v.to_string()),
            "league" => league_job = Some(league::parse(v)?),
            "plan" => league_plan = v.to_string(),
            "save_at" => league::saves::set_at(v)?,
            "saves" => league::saves::set_dir(v),
            "rewind" => league::saves::set_rewind(v)?,
            "ahead" => league::saves::set_ahead(v)?,
            "branch" => branch = Some(v.to_string()),
            "alts" => alts = v.to_string(),
            "reps" => reps = v.parse()?,
            "horizon" => horizon = v.parse()?,
            "decided" => league::set_decided(v)?,
            "gunlab" => {
                let w: Vec<&str> = v.split(':').collect();
                let depth = w.first().ok_or("gunlab=DEPTH:SEED[:SECS]")?.parse::<u32>()?.clamp(1, slime_mould::mould::run::PLANETS);
                let seed = w.get(1).map_or(Ok(1), |s| s.parse::<u64>())?;
                let secs = w.get(2).map_or(Ok(0.0), |s| s.parse::<f32>())?;
                gunlab = Some((depth, seed, secs));
            }
            "testfight" => {
                let (d, sd) = v.split_once(':').unwrap_or((v, "1"));
                testfight = Some((d.parse::<u32>()?.clamp(1, slime_mould::mould::run::PLANETS), sd.parse()?));
            }
            "deck" => deck = v.to_string(),
            "arena" => {
                let (n, how) = v.split_once(':').unwrap_or((v, ""));
                arena = n.parse()?;
                focus = how == "focus";
                guard = how == "guard";
                close = how == "close";
            }
            "tail" => tail = v.parse()?,
            "runbot" => {
                let (seed, to) = v.split_once(':').unwrap_or((v, "3"));
                runbot = Some((seed.parse()?, to.parse::<u32>()?.clamp(1, slime_mould::mould::run::PLANETS)));
            }
            // `ui=150%` or `ui=1.5`: the UI's size this run (`uisize`).
            "ui" => ui = Some(settings::parse_size(v).ok_or("ui=PERCENT% (25% to 400%) or a factor such as 1.5")?),
            "menu" => {
                if v != "0" && page_named(v).is_none() {
                    return Err("menu=0|1|main|campaign|options|keys|news|shop (news-try: the things to try; options-planet, options-mould, options-experiments: that tab; shop-mid, shop-build, shop-tools: a run three planets in, a tab open; shop-turrets: its gun slots on the turrets' deck; shop-loadouts: two turrets bought and an empty loadout; shop@TAB@NAME: that tab, that row picked)".into());
                }
                menu_flag = Some(v.to_string());
            }
            "hand" => hand = v.to_string(),
            "rounds" => args.round = LOADOUTS.iter().position(|l| l.0 == v || l.1 == v).ok_or_else(|| format!("rounds=: one of {}", LOADOUTS.map(|l| l.0).join(", ")))?,
            "sound" => wav = Some(v.to_string()),
            "voice" => args.voice = v != "0",
            "at" => at = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<_, _>>()?,
            "bench" => bench_secs = Some(v.parse()?),
            "fps" => fps = v.parse()?,
            "stamps" => stamps = v != "0",
            "grid" => grid = v.parse()?,
            "fast" => fast = v != "0",
            "passes" => passes = v.parse()?,
            "viewpasses" => viewpasses = v.parse()?,
            "settle" => settle = v != "0",
            "squad1" => squad1 = v != "0",
            "spread" => spread = v != "0",
            "holes" => holes = v != "0",
            // `select=0`: the no-window pictures with nothing selected (the
            // HUD's collapsed selection panel).
            "select" => select = v != "0",
            "drag" => {
                for d in v.split('/') {
                    // `go`: the gun range's armory closes, and the film
                    // goes on in the round from the first frame whose
                    // `at=` time moves on.
                    if d == "go" {
                        drags.push(("go".into(), "go".into()));
                        continue;
                    }
                    let (a, b) = d.split_once('>').ok_or("drag=FROM>TO[/FROM>TO..][/go]: a slot (from 1) or a card's name, to a slot or bag; go leaves the range's armory")?;
                    drags.push((a.to_string(), b.to_string()));
                }
            }
            // `scroll=N`: with `menu=PAGE`, the page scrolls N wheel notches
            // down each frame after the first (films of a page taller than
            // the window, 11-15).
            "scroll" => scroll = v.parse::<i32>()?,
            "card" => args.card = v.split('/').map(String::from).collect(),
            "hover" => {
                // `hover=X,Y`: the no-window pictures' cursor, screen
                // pixels (a tooltip in the picture: the loadout's cards).
                // `hover=X,Y,X2,Y2` sweeps it over the frames (a throw's
                // aim leaving its reach, `hand=throw`).
                let n: Vec<f32> = v.split(',').map(|x| x.parse::<f32>()).collect::<Result<_, _>>()?;
                match n[..] {
                    [x, y] => hover = Some((x, y)),
                    [x, y, x2, y2] => (hover, hover_to) = (Some((x, y)), Some((x2, y2))),
                    _ => return Err("hover=X,Y[,X2,Y2]".into()),
                }
            }
            // `bank=N`: the no-window round starts with N food in the bank
            // (films of rounds, whose casts are paid from it).
            "bank" => bank = Some(v.parse::<f32>()?),
            // `size=F`: a run level's slime starts F times its size (`Args::size`).
            "size" => args.size = Some(v.parse::<f32>().ok().filter(|f| *f > 0.0).ok_or("size=F, a factor over 0")?),
            // `set=NAME=V`: one of the game's rules by name
            // (`Rules::set`, such as `set=pump_smell=2`), kept
            // with the engine keys under `set:` so a menu round keeps it.
            "set" => {
                let (name, val) = v.split_once('=').ok_or("set=NAME=VALUE (a rule, such as set=pump_smell=2)")?;
                let x: f32 = val.parse().map_err(|e| format!("set={name}={val}: {e}"))?;
                if !Rules::default().set(name, x) && !RoundRules::default().set(name, x) {
                    return Err(format!("set={name}: no such rule").into());
                }
                args.keys.push((format!("{RULE_KEY}{name}"), val.to_string()));
            }
            "centre" => {
                // `centre=X,Y[,ZOOM]`: the near view's place and zoom (6).
                // The bench also takes `centre=larder[,ZOOM]`: the squad's
                // base, wherever the map put it (NaN here; only `bench`
                // reads it, the GTX 1070 batch's zoomed runs, 11-20).
                // `centre=squad[,ZOOM]`: a film's near view follows the
                // controlled squad at that zoom, as without `centre=` at
                // zoom 6 (infinite here; `headless` reads it; the exit
                // test 2 pass, 11-21, filmed zoom 12 that way).
                let v = v.replacen("larder", "NaN,NaN", 1).replacen("squad", "inf,inf", 1);
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [x, y, zoom @ ..] = w.as_slice() else { return Err("centre=X,Y[,ZOOM]".into()) };
                centre = Some((*x, *y, zoom.first().copied().unwrap_or(6.0)));
            }
            "cut" => {
                // `cut=T,X,Y,R[,HOLD]`: a held ring cut in the no-window
                // round, held HOLD game seconds (for good without it).
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [t, x, y, r, more @ ..] = w.as_slice() else { return Err("cut=T,X,Y,R[,HOLD[,WIDTH]]".into()) };
                let squad = cut.and_then(|c: Cut| c.squad);
                cut = Some(Cut { t: *t, x: *x, y: *y, r: *r, hold: more.first().copied().unwrap_or(f32::INFINITY), width: more.get(1).copied().unwrap_or(6.0), squad });
            }
            // `turret2=X,Y` (11-15, the kill box films): a turret that
            // renders (level 2) from the start.
            // `mortar=X,Y[,T]` (2026-11-17, the mortar films): a mortar so.
            "turret" | "turret2" | "mortar" | "sprayer" | "hunter" | "lure" | "pump" | "outpost" | "siren" => {
                // `turret=X,Y` (11-14, the turret films; the other kinds for
                // the building looks): one standing whole at (X, Y) from the
                // start, world units as `centre=` (paid for, not raised);
                // repeat for more. `turret=X,Y,T` (2026-11-16, the shove
                // card films): standing from game second T instead, so the
                // game before it is the same as without.
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let (x, y, t) = match w.as_slice() {
                    [x, y] => (*x, *y, 0.0),
                    [x, y, t] => (*x, *y, *t),
                    _ => return Err(format!("{k}=X,Y[,T]").into()),
                };
                let kind = match k { "turret" | "turret2" => Kind::Turret, "mortar" => Kind::Mortar, "sprayer" => Kind::Sprayer, "hunter" => Kind::Hunter, "lure" => Kind::Lure, "pump" => Kind::Pump, "outpost" => Kind::Outpost, _ => Kind::Siren };
                turrets.push((kind, (x, y), t));
                if k == "turret2" {
                    renders.push(turrets.len() - 1);
                }
            }
            "wall" => {
                // `wall=X,Y,X2,Y2[,T]` (2026-11-16, the sapper films): a
                // wall standing whole from (X, Y) to (X2, Y2), world units
                // as `centre=`, from the start or from game second T.
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let (x, y, to, t) = match w.as_slice() {
                    [x, y, x2, y2] => (*x, *y, (*x2, *y2), 0.0),
                    [x, y, x2, y2, t] => (*x, *y, (*x2, *y2), *t),
                    _ => return Err("wall=X,Y,X2,Y2[,T]".into()),
                };
                turrets.push((Kind::Wall { to }, (x, y), t));
            }
            "boss" => {
                // `boss=T,X,Y` (2026-11-16, the mini-boss films): at game
                // second T a mini-boss forms round (X, Y), world units as
                // `centre=` (`Game::form_boss`), whatever its rules' chances.
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [t, x, y] = w.as_slice() else { return Err("boss=T,X,Y".into()) };
                bosses.push((*t, *x, *y));
            }
            "load" => {
                let (t, name) = v.split_once(',').ok_or("load=T,NAME")?;
                let cards = match LOADOUTS.iter().find(|l| l.0 == name) {
                    Some(l) => l.1,
                    None if rounds::parse(name).is_some() => name,
                    None => return Err(format!("load=: a card list or one of {}", LOADOUTS.map(|l| l.0).join(", ")).into()),
                };
                args.load_at = Some((t.parse::<f32>()?, cards.to_string()));
            }
            // `try=NAME` or `try=NAME:CHOICE`: a declared switch by its
            // name (`build::switches`, the Experiments tab's rows), its
            // keys set as if typed.
            "try" => {
                let (_, choice) = slime_mould::build::switches::parse_try(v)?;
                args.keys.extend(slime_mould::build::switches::keys_of(choice));
            }
            "crustlook" => args.crust_look = Some(v.parse()?),
            "watch" => {
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [x, y, r] = w.as_slice() else { return Err("watch=X,Y,R".into()) };
                args.watch = Some((*x, *y, *r));
            }
            "tfam" => {
                args.tfam = v.split(',').map(|w| slime_mould::mould::turrets::Family::parse(w).ok_or(format!("tfam: no family {w}"))).collect::<Result<_, _>>()?;
            }
            "tgun" => {
                args.tgun = Some(slime_mould::mould::guns::GunKind::parse(v).ok_or("tgun=rifle|carbine|long|scatter")?);
            }
            "tload" => {
                let (t, name) = v.split_once(',').ok_or("tload=T,NAME")?;
                let cards = match LOADOUTS.iter().find(|l| l.0 == name) {
                    Some(l) => l.1,
                    None if rounds::parse(name).is_some() => name,
                    None => return Err(format!("tload=: a card list or one of {}", LOADOUTS.map(|l| l.0).join(", ")).into()),
                };
                args.tload_at = Some((t.parse::<f32>()?, cards.to_string()));
            }
            "boom" => {
                // `boom=T,X,Y` (11-14, the explosion films): at game second
                // T the squad's round goes off at (X, Y), world units as
                // `centre=`, free (`Rounds::cast_at`); repeat for more.
                // `boom=T,X,Y,CARDS` (2026-11-16, the readers' films) casts
                // those cards instead (`Rounds::cast_cards_at`), so one
                // film can gas at 20 s and shatter at 23.
                let (w, cards) = match v.splitn(4, ',').collect::<Vec<_>>().as_slice() {
                    [t, x, y] => ([*t, *x, *y], None),
                    [t, x, y, c] => ([*t, *x, *y], Some(rounds::parse(c).ok_or("boom=T,X,Y,CARDS: a card list")?)),
                    _ => return Err("boom=T,X,Y[,CARDS]".into()),
                };
                let [t, x, y] = w.map(|s| s.parse::<f32>());
                booms.push((t?, x?, y?, cards));
            }
            "light" => {
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [t, x, y, r] = w.as_slice() else { return Err("light=T,X,Y,R".into()) };
                args.lights.push((*t, *x, *y, *r));
            }
            "lure_mark" => {
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [t, x, y, secs] = w.as_slice() else { return Err("lure_mark=T,X,Y,SECS".into()) };
                args.lure_marks.push((*t, *x, *y, *secs));
            }
            "trail" => {
                let p: Vec<&str> = v.split(',').collect();
                let (nums, rest) = p.split_at(5.min(p.len()));
                let n = nums.iter().map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let ([t, x1, y1, x2, y2], [cards, more @ ..]) = (n.as_slice(), rest) else { return Err("trail=T,X1,Y1,X2,Y2,CARDS[,lit]".into()) };
                let cards = rounds::parse(cards).ok_or("trail=: a card list")?;
                args.trails.push((*t, [*x1, *y1, *x2, *y2], cards, more.first() == Some(&"lit")));
            }
            "cross" => {
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [x1, y1, x2, y2, d] = w.as_slice() else { return Err("cross=X1,Y1,X2,Y2,D".into()) };
                args.cross = Some([*x1, *y1, *x2, *y2, *d]);
            }
            "fencepick" => args.fence_pick = Some(v.parse()?),
            "necks" => args.necks = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<_, _>>()?,
            "cutsquad" => {
                // `cutsquad=X,Y[,T[,N]]` (after `cut=`): N soldiers (all)
                // are set down there at T (the cut's time) and stay.
                let w = v.split(',').map(|s| s.parse::<f32>()).collect::<Result<Vec<_>, _>>()?;
                let [x, y, more @ ..] = w.as_slice() else { return Err("cutsquad=X,Y[,T[,N]]".into()) };
                let c = cut.as_mut().ok_or("cutsquad= needs cut= first")?;
                c.squad = Some((*x, *y, more.first().copied().unwrap_or(c.t), more.get(1).map_or(usize::MAX, |&n| n as usize)));
            }
            "screen" => {
                let (w, h) = v.split_once('x').ok_or("screen=WxH")?;
                screen = (w.parse()?, h.parse()?);
            }
            // Any other key is an engine setting (`gpu::set`), checked here.
            _ => match slime_mould::gpu::set(&mut race_settings(1, 2, 5000), k, v) {
                Ok(()) => args.keys.push((k.to_string(), v.to_string())),
                Err(e) => return Err(format!("{e} (or one of map, seed, scale, walkers, shape, voice, mission, crater, aim, core_pull, mass, wade, sink; look, hand, at, screen, sound, holes, ui, centre, cut, hover, select, turret, lure, pump, outpost, siren; bench, fps, stamps, grid, fast, passes, viewpasses, settle, squad1, spread)").into()),
            },
        }
    }
    // The own mould's garden (`own=1`, #165) keeps its own walkers, as a
    // mission keeps its mould: its two species start at twice `walkers`.
    // The pictures and the bench draw at `ui=` or 100%, never at a size
    // saved on this machine; the window opens at the saved size.
    set_ui_user(ui.unwrap_or_else(|| if look.is_some() || bench_secs.is_some() { 1.0 } else { settings::saved_ui() }));
    // The saved volume (`volume`); the pictures' recordings stay at 100%.
    if look.is_none() && bench_secs.is_none() {
        set_volume_user(settings::saved_volume());
        set_music_user(settings::saved_music());
        for (i, (key, ..)) in settings::MIX_ROWS.iter().enumerate() {
            set_mix_user(i, settings::saved_mix(key));
        }
        set_shake_user(settings::saved_shake());
        set_detail_user(&settings::saved_detail());
    }
    if !mode_given && look.is_none() && bench_secs.is_none() {
        args.squads = true;
    }
    // The slime viewer: a run landing on the planet asked for, in squad
    // mode, with the dev rows (`viewer.rs`).
    let before_viewer = (args.dev, args.run.clone());
    if viewer_at > 0 {
        args.viewer = true;
        args.squads = true;
        args.dev = true;
        let mut r = args.run.take().unwrap_or_else(|| Run::new(fresh_seed()));
        r.depth = viewer_at.clamp(1, slime_mould::mould::run::PLANETS);
        args.run = Some(r);
    }
    // What the menu starts from leaves the viewer out: from `viewer.cmd`
    // its Main menu had Dev mode on, so a Run started there got the dev
    // shop (the review of #607).
    let mut base = args.clone();
    if viewer_at > 0 {
        base.viewer = false;
        (base.dev, base.run) = before_viewer;
    }
    // A run keeps its tier's mould, as a mission does.
    if let Some(r) = args.run.as_mut() {
        r.dev = args.dev;
        r.restock();
        // The level's seed and walkers, as the menu's Run gives them
        // (`run_args`), so `run=SEED:DEPTH` films the level a run plays.
        let l = r.level();
        args.seed = l.seed;
        args.walkers = run_walkers(l.walkers * args.size());
    }
    if !chosen && args.mission.is_none() && !args.own && args.run.is_none() {
        default_shape(&mut args);
    }
    if let Some(secs) = bench_secs {
        println!("larder-world machine at the start: {}", machine());
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        bench(args, &Bench { secs, hand, fps, screen, stamps, grid, sound: wav, fast, passes, settle, squad1, spread, view: centre, viewpasses }, &device, &queue)?;
        println!("  machine at the end: {}", machine());
        return Ok(());
    }
    if let Some(file) = branch {
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        league::saves::branch(base, &file, &alts, reps, horizon, &device, &queue)?;
        return Ok(());
    }
    if let Some(job) = league_job {
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        match job {
            league::Job::Planet { depth, seed, secs, pip } => league::planet(base, depth, seed, secs, pip, &league_plan, &device, &queue)?,
            league::Job::Run { seed, to, secs, pip } => league::whole_run(base, seed, to, secs, pip, &league_plan, &device, &queue)?,
        }
        return Ok(());
    }
    if let Some((depth, seed)) = testfight {
        let gpu = gpu().ok_or("no GPU adapter")?;
        let kind = base.gun.clone().unwrap_or_else(|| "rifle".into());
        testfight::print(depth, seed, &kind, &deck, &gpu)?;
        return Ok(());
    }
    if let Some((depth, seed, secs)) = gunlab {
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        let kind = base.gun.clone().unwrap_or_else(|| "rifle".into());
        runbot::gun_lab(base, (depth, seed, secs, arena), (&kind, &deck, focus, tail, guard, close), &device, &queue)?;
        return Ok(());
    }
    if let Some((seed, to)) = runbot {
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        let plan = if league_plan.is_empty() { runbot::PLAN } else { league_plan.as_str() };
        league::whole_run(base, seed, to, 0.0, None, plan, &device, &queue)?;
        return Ok(());
    }
    // **A saved round replayed headless with a per-crystal trace**
    // (2026-11-21, reviewing the owner's planet 1): `LARDER_REPLAY=FILE`
    // with the round's own keys (for a run's planet `run=RUN:DEPTH
    // seed=SEED mode=squads`, from the play log's head) plays the window's
    // `larder-world-replay-*.txt` and prints each crystal at the start,
    // then a `sec` line a game second: the slime, soldiers, kills, what
    // the slime and starfall ate, and each crystal's charge left and what
    // the squad took. The GPU's atomics make it drift from the real game
    // after some minutes; it is a trace, not a proof.
    if let Ok(path) = std::env::var("LARDER_REPLAY") {
        let (device, queue) = gpu().ok_or("no GPU adapter")?;
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
        let mut app = bench::offscreen(args, screen, &device, &queue)?;
        let planet_mood = app.planet_mood;
        // `LARDER_FROM=SAVE` (2026-11-30, the play log review): an F9 save
        // (`play-saves/LOG-noteN.sav`) or a `planet.sav` read onto the
        // planet first, so the trace starts at that moment and the log's
        // commands before it are skipped: no drift up to the note. Only
        // the build that wrote the save reads it (the log's `build=`).
        let from = std::env::var("LARDER_FROM").ok();
        if let Some(from) = &from {
            let bytes = std::fs::read(from).map_err(|e| format!("{from}: {e}"))?;
            let tag = resume::save_tag_of(&bytes)?;
            app.read_planet(&bytes, &tag)?;
            let g = app.game.as_ref().ok_or("no game")?;
            println!("from {from} t={:.0} tag={tag:?}", g.time());
        }
        let g = app.game.as_mut().ok_or("no game")?;
        let cs = g.world.crystals();
        for (i, c) in cs.iter().enumerate() {
            println!("crystal {i} at={:.0},{:.0} r={:.1} charge={:.0}", c.0 .0, c.0 .1, g.world.crystal_r(i), c.1);
        }
        let mut lines = text.lines();
        let first = lines.next().unwrap_or("");
        let head: Vec<&str> = first.split_whitespace().collect();
        let tps = g.rules.tps as u64;
        let mut cmds = Vec::new();
        // A play log (`mould::playlog`, its `cmd t=SECS ...` lines) in place
        // of a replay (2026-11-23): its commands at their game second from
        // landing, to a tenth, so it drifts sooner; for a round whose
        // replay was written over or is on another machine.
        let end: u64 = if head.first() == Some(&"log") {
            let mut last = 0.0f32;
            for l in lines {
                let Some(rest) = l.strip_prefix("cmd t=") else {
                    if let Some(t) = l.strip_prefix("t=").and_then(|r| r.split_whitespace().next()).and_then(|v| v.parse::<f32>().ok()) {
                        last = last.max(t);
                    }
                    continue;
                };
                let (t, c) = rest.split_once(' ').ok_or("bad line")?;
                let t: f32 = t.parse()?;
                cmds.push((g.landed + (t * tps as f32).round() as u64, Cmd::parse(c).ok_or_else(|| format!("bad cmd {c}"))?));
            }
            g.landed + (last * tps as f32) as u64
        } else {
            for l in lines {
                let (t, rest) = l.split_once(' ').ok_or("bad line")?;
                cmds.push((t.parse::<u64>()?, Cmd::parse(rest).ok_or_else(|| format!("bad cmd {rest}"))?));
            }
            head.get(5).and_then(|v| v.parse().ok()).ok_or("bad replay head")?
        };
        // A save's moment: the commands before it are in it.
        let mut next = if from.is_some() { cmds.iter().take_while(|c| c.0 < g.world.ticks()).count() } else { 0 };
        // `LARDER_REPLAY_MUSIC=PATH` (2026-12-03, reviewing the music of the
        // owner's playtest): the round heard as the window hears it, on the
        // squad (the log keeps no camera a step), with the game's music; a
        // `music` line a game second (heat, layer, take, lead, heartbeats,
        // stingers, walls gnawed, buildings lost) and the sound written to
        // PATH unless it is empty.
        let music_path = std::env::var("LARDER_REPLAY_MUSIC").ok();
        let mut ears = music_path.as_ref().map(|_| {
            let mut l = WorldListener::new(g);
            l.mood = planet_mood;
            l.music = 1.0;
            let mut bank = VoiceBank::new(48_000, 1);
            bank.set_music(slime_mould::sound::music::Music::load_game(48_000));
            (l, bank, Vec::<f32>::new())
        });
        let step_secs = g.rules.frame_ticks as f32 / g.rules.tps as f32;
        while g.world.ticks() < end && g.end.is_none() {
            while next < cmds.len() && cmds[next].0 <= g.world.ticks() {
                g.apply(cmds[next].1);
                next += 1;
            }
            g.step();
            if let Some((l, bank, tape)) = ears.as_mut() {
                let alive: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
                let n = alive.len().max(1) as f32;
                let centre = if alive.is_empty() { g.larder } else { (alive.iter().map(|p| p.0).sum::<f32>() / n, alive.iter().map(|p| p.1).sum::<f32>() / n) };
                for c in l.hear(g, Ear { centre, half: (80.0, 50.0) }, step_secs, false) {
                    bank.apply(c);
                }
                let at = tape.len();
                tape.resize(at + (step_secs * 48_000.0).round() as usize * 2, 0.0);
                bank.render(&mut tape[at..], 2);
                if g.world.ticks() % tps == 0 {
                    let s = &l.stats;
                    println!("music t={} heat={:.2} {} beats={} stings={} gnaws={} lost={} fallen={} base={}", g.world.ticks() / tps, s.heat, bank.music_line(), bank.stats.heartbeats, bank.stats.stings, s.gnaws, s.lost, s.fallen, s.base_alarms);
                }
            }
            if g.world.ticks() % tps == 0 {
                let (taken, _) = g.crystal_takes();
                let cs = g.world.crystals();
                let mut s = format!("sec t={} mould={} soldiers={} killed={} ate={:.0} star_eaten={:.0}", g.world.ticks() / tps, g.mould, g.alive(), g.killed, g.slime_ate, g.starfall.eaten);
                for (i, c) in cs.iter().enumerate() {
                    s += &format!(" {i}:{:.0}:{:.0}", c.1, taken.get(i).copied().unwrap_or(0.0));
                }
                println!("{s}");
                // Lab (12-07 catchment check, not for merge): per crystal,
                // covered cells, its cells, walkers within r and within 2r
                // of its centre, and its dread.
                if std::env::var("LARDER_CATCH").is_ok() {
                    let d = &g.world.e.dish;
                    let w = d.w;
                    let h = d.h;
                    let occ = slime_mould::gpu::read_back(&g.world.e.device, &g.world.e.queue, &g.world.e.occ);
                    let occ: Vec<u32> = occ.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
                    let cov = g.world.crystal_covered_each();
                    let cells = g.world.crystal_cells_each();
                    let dread = g.world.crystal_dread_each();
                    if g.world.ticks() / tps == 1 {
                        let st = &g.world.s;
                        println!("catch-params spring={:e} eat={} upkeep={:e} birth_energy={} bank={} tps={} fine={}", st.spring, st.crystal_eat, st.upkeep, st.birth_energy, st.spring_bank, tps, g.world.e.dish.p.scale);
                    }
                    if let Some(l) = g.world.slime_life() {
                        println!("life t={} mould={} born={} starved={} withered={} ready={} slots={}", g.world.ticks() / tps, g.mould, l.born, l.starved, l.withered, l.ready, g.world.e.n);
                    }
                    let mut line = format!("catch t={}", g.world.ticks() / tps);
                    for (i, c) in cs.iter().enumerate() {
                        let (cx, cy) = c.0;
                        let r = g.world.crystal_r(i);
                        let rr = 2.0 * r;
                        let (mut on, mut ring) = (0u32, 0u32);
                        let x0 = ((cx - rr).floor().max(0.0)) as usize;
                        let x1 = ((cx + rr).ceil() as usize).min(w - 1);
                        let y0 = ((cy - rr).floor().max(0.0)) as usize;
                        let y1 = ((cy + rr).ceil() as usize).min(h - 1);
                        for y in y0..=y1 {
                            for x in x0..=x1 {
                                let dx = x as f32 + 0.5 - cx;
                                let dy = y as f32 + 0.5 - cy;
                                let q = dx * dx + dy * dy;
                                let n = occ[y * w + x];
                                if q <= r * r { on += n; }
                                if q <= rr * rr { ring += n; }
                            }
                        }
                        line += &format!(" {i}:{}:{}:{on}:{ring}:{:.0}", cov.get(i).copied().unwrap_or(0), cells.get(i).copied().unwrap_or(0), dread.get(i).copied().unwrap_or(0.0));
                    }
                    println!("{line}");
                    if (g.world.ticks() / tps).is_multiple_of(20) {
                        let e = &g.world.e;
                        let wk = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.walkers));
                        let en = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.energy));
                        let rs: Vec<((f32, f32), f32)> = cs.iter().enumerate().map(|(i, c)| (c.0, 2.0 * g.world.crystal_r(i))).collect();
                        // in reach / off: count, energy sum, >= 1, < 0.05
                        let mut a = [[0f64; 4]; 2];
                        for q in 0..e.n as usize {
                            let x = en[q];
                            if x < 0.0 { continue; }
                            let (px, py) = (wk[4 * q], wk[4 * q + 1]);
                            let inr = rs.iter().any(|&((cx, cy), rr)| (px - cx).powi(2) + (py - cy).powi(2) <= rr * rr);
                            let s = &mut a[if inr { 0 } else { 1 }];
                            s[0] += 1.0;
                            s[1] += x as f64;
                            if x >= 1.0 {
                                s[2] += 1.0;
                            }
                            if x < 0.05 {
                                s[3] += 1.0;
                            }
                        }
                        let f = |s: &[f64; 4]| format!("n={} mean={:.2} ready={:.2} empty={:.2}", s[0], s[1] / s[0].max(1.0), s[2] / s[0].max(1.0), s[3] / s[0].max(1.0));
                        println!("energy t={} reach {} | off {}", g.world.ticks() / tps, f(&a[0]), f(&a[1]));
                    }
                    // Lab (12-07 model check, not for merge): every second the
                    // slime split into the body within reach of a held crystal
                    // (2 x sqrt(cells / pi) of a covered one) and the rest: walkers,
                    // energy, ready, ready walkers' free neighbour cells / 8, and
                    // since the last second births, deaths and moves by part.
                    {
                        thread_local! { static PREV: std::cell::RefCell<Vec<i8>> = const { std::cell::RefCell::new(Vec::new()) }; }
                        let e = &g.world.e;
                        let wk = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.walkers));
                        let en = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.energy));
                        let ag = slime_mould::gpu::read_back(&e.device, &e.queue, &e.agar);
                        let ag: Vec<u32> = ag.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
                        let bat = g.world.s.birth_energy;
                        let held: Vec<((f32, f32), f32)> = cs
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| cov.get(*i).copied().unwrap_or(0) > 0)
                            .map(|(i, c)| (c.0, 2.0 * (cells.get(i).copied().unwrap_or(1).max(1) as f32 / std::f32::consts::PI).sqrt()))
                            .collect();
                        let n = e.n as usize;
                        let mut cur = vec![-1i8; n];
                        let mut a = [[0f64; 4]; 2];
                        for q in 0..n {
                            let x = en[q];
                            if x < 0.0 {
                                continue;
                            }
                            let (px, py) = (wk[4 * q], wk[4 * q + 1]);
                            let c = if held.iter().any(|&((cx, cy), rr)| (px - cx).powi(2) + (py - cy).powi(2) <= rr * rr) { 0 } else { 1 };
                            cur[q] = c as i8;
                            let s = &mut a[c];
                            s[0] += 1.0;
                            s[1] += x as f64;
                            if x >= bat {
                                s[2] += 1.0;
                                let (ix, iy) = (px.floor() as i64, py.floor() as i64);
                                let mut free = 0;
                                for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
                                    let (x2, y2) = (ix + dx, iy + dy);
                                    if x2 < 0 || y2 < 0 || x2 >= w as i64 || y2 >= h as i64 {
                                        continue;
                                    }
                                    let j = y2 as usize * w + x2 as usize;
                                    if occ[j] == 0 && ag[j] != 0 {
                                        free += 1;
                                    }
                                }
                                s[3] += free as f64 / 8.0;
                            }
                        }
                        let mut m = [0u32; 6];
                        PREV.with(|p| {
                            let mut p = p.borrow_mut();
                            if p.len() == n {
                                for q in 0..n {
                                    match (p[q], cur[q]) {
                                        (-1, 0) => m[0] += 1,
                                        (-1, 1) => m[1] += 1,
                                        (0, -1) => m[2] += 1,
                                        (1, -1) => m[3] += 1,
                                        (0, 1) => m[4] += 1,
                                        (1, 0) => m[5] += 1,
                                        _ => {}
                                    }
                                }
                            }
                            *p = cur;
                        });
                        println!(
                            "comp t={} nr={} no={} er={:.1} eo={:.1} rr={} ro={} fr={:.1} fo={:.1} br={} bo={} dr={} do={} mro={} mor={}",
                            g.world.ticks() / tps,
                            a[0][0], a[1][0], a[0][1], a[1][1], a[0][2], a[1][2], a[0][3], a[1][3], m[0], m[1], m[2], m[3], m[4], m[5]
                        );
                    }
                    // Lab (12-08 alarm-gated budding, not for merge): the
                    // walkers' alarm: the share over `bud_alarm`, the mean and
                    // the most.
                    if g.world.s.alarm_keep > 0.0 {
                        let e = &g.world.e;
                        let al = e.alarm_of();
                        let wk = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.walkers));
                        let en = slime_mould::gpu::floats(&slime_mould::gpu::read_back(&e.device, &e.queue, &e.energy));
                        let gate = g.world.s.bud_alarm;
                        let (mut n, mut over, mut sum, mut most) = (0u32, 0u32, 0f64, 0f32);
                        for q in 0..e.n as usize {
                            if en[q] < 0.0 {
                                continue;
                            }
                            let (px, py) = (wk[4 * q], wk[4 * q + 1]);
                            let (ix, iy) = (px.floor() as i64, py.floor() as i64);
                            if ix < 0 || iy < 0 || ix >= w as i64 || iy >= h as i64 {
                                continue;
                            }
                            let v = al[iy as usize * w + ix as usize];
                            n += 1;
                            sum += v as f64;
                            most = most.max(v);
                            if gate > 0.0 && v > gate {
                                over += 1;
                            }
                        }
                        println!("alarm t={} n={n} over={over} mean={:.2} most={most:.1}", g.world.ticks() / tps, sum / n.max(1) as f64);
                    }
                    if g.world.s.permit > 0.0 {
                        let pf = g.world.e.permit_of();
                        let (pos, neg): (f64, f64) = pf.iter().fold((0.0, 0.0), |(p, q), &v| if v > 0.0 { (p + v as f64, q) } else { (p, q + v as f64) });
                        let cells_pos = pf.iter().filter(|&&v| v > 0.0).count();
                        println!("permit t={} pos={pos:.1} neg={neg:.1} cells_pos={cells_pos}", g.world.ticks() / tps);
                    }
                }
                // `LARDER_STUCK=N` (2026-11-23): every living walker, each
                // 10 s once the slime is down to N or fewer, then the walls.
                let sec = g.world.ticks() / tps;
                if let Some(n) = std::env::var("LARDER_STUCK").ok().and_then(|v| v.parse::<usize>().ok()) {
                    if g.mould <= n && sec.is_multiple_of(10) {
                        for l in g.world.walker_dump() {
                            println!("t={sec} {l}");
                        }
                    }
                }
            }
        }
        if let (Some(path), Some((_, bank, tape))) = (music_path.as_ref().filter(|p| !p.is_empty()), ears.as_ref()) {
            slime_mould::wav::write(std::path::Path::new(path), tape, 2, bank.sample_rate()).map_err(|e| format!("{path}: {e}"))?;
            println!("music: {:.0} s written to {path}", tape.len() as f32 / 96_000.0);
        }
        if std::env::var("LARDER_STUCK").is_ok() {
            for (k, b) in g.buildings.iter().enumerate() {
                if let slime_mould::mould::larder_world::Kind::Wall { to } = b.kind {
                    println!("wall {k} at={:.1},{:.1} to={:.1},{:.1} alive={} built={:.2} level={} door={} home={:.2},{:.2}", b.at.0, b.at.1, to.0, to.1, b.alive, b.built, b.level, b.door, b.home.0, b.home.1);
                }
            }
            for l in g.world.walker_dump() {
                println!("final {l}");
            }
            // Sealed pockets: each 4-connected run of agar cells under
            // 2,000 cells that touches a built wall, with its walkers.
            let d = &g.world.e.dish;
            let (w, h) = (d.w, d.h);
            let occ = slime_mould::gpu::read_back(&g.world.e.device, &g.world.e.queue, &g.world.e.occ);
            let occ: Vec<u32> = occ.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
            let mut seen = vec![false; w * h];
            for i0 in 0..w * h {
                if seen[i0] || !d.agar[i0] {
                    continue;
                }
                let (mut stack, mut cells, mut walled, mut walkers) = (vec![i0], 0usize, false, 0u32);
                seen[i0] = true;
                while let Some(i) = stack.pop() {
                    cells += 1;
                    walkers += occ[i];
                    let (x, y) = (i % w, i / w);
                    for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                        if nx >= w || ny >= h {
                            continue;
                        }
                        let j = ny * w + nx;
                        if d.wall[j] {
                            walled = true;
                        }
                        if d.agar[j] && !seen[j] {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
                if walled && cells < 2_000 {
                    println!("pocket at={},{} cells={cells} walkers={walkers}", i0 % w, i0 / w);
                }
            }
        }
        println!("end {:?} t={}", g.end, g.world.ticks() / tps);
        return Ok(());
    }
    if let Some(dir) = look {
        let page = menu_flag.as_deref().and_then(|v| Some((page_named(v)?, v)));
        return Ok(headless(args, &dir, &hand, &at, screen, wav.as_deref(), holes, centre, cut, bank, &booms, &bosses, &turrets, &renders, page, hover, hover_to, select, &drags, scroll)?);
    }
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    // The window plays the tweaks the slime viewer saved (`tweaks.rs`).
    if !args.viewer {
        tweaks_window = true;
    }
    let mut app = App::new(args);
    if tweaks_window {
        app.tweaks = slime_mould::world::tweaks::Tweaks::load();
    }
    app.memory = slime_mould::build::news::Memory::load();
    app.spread = spread;
    if menu_flag.as_deref() != Some("0") {
        if bare || menu_flag.is_some() {
            app.menu = Some(start_menu(&base));
        }
        // The run saved when the game last closed (owner, 2026-11-22),
        // unless the command line gave a run of its own: the menu's "Back
        // to the run" carries on with it.
        if app.args.run.is_none() && app.args.range.is_none() && !app.args.viewer {
            app.run_file = run_save_path();
            app.load_saves();
        }
        app.base = Some((base, chosen));
    }
    event_loop.run_app(&mut app)?;
    app.result.map_err(|e| e.into())
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod film;

/// The alert for raid `d`: what the slime goes for.
fn raid_words<W: slime_mould::mould::larder_world::World>(g: &Game<W>, d: &slime_mould::mould::larder_world::Raid) -> String {
    use slime_mould::mould::larder_world::RaidAim;
    let name = |k: usize| g.buildings.get(k).map_or("building", |b| b.kind.name());
    match d.aim {
        _ if d.last_stand => "Last stand: all the slime rushes you".into(),
        RaidAim::Building(k) => format!("The slime is raiding your {}", name(k)),
        RaidAim::Lure { from: Some(k), .. } => format!("A raid on your {} turns for the lure", name(k)),
        RaidAim::Lure { from: None, .. } => "A raid on your soldiers turns for the lure".into(),
        RaidAim::Soldiers(_) => "The slime is raiding your soldiers".into(),
    }
}

/// The play log's `frames` line for the second just passed (performance
/// thread, 2026-11-22): the window's size in pixels, the world's detail in
/// percent each way (`View::percent`, 11-24), the zoom, fast
/// forward, the frames counted, and for each part of a frame (`log_parts`)
/// its mean and its most in ms:
///
/// ```text
/// frames px=2560x1377 detail=75 zoom=7.5 fast=0 n=58 step=1.2/9.8 hear=0.1/0.2 prep=0.9/1.4 wait=12.0/30.1 record=0.3/0.5 present=0.2/0.9
/// ```
///
/// `wait` is the swap chain's next image: vsync on a quick frame, the GPU
/// still drawing earlier frames on a slow one. `step` holds the GPU's
/// read-backs, so a slow GPU shows there too.
/// `at=` is where the camera looked (2026-11-30, the log review: what the
/// owner was watching when something happened, without an F9 note).
fn frames_line(parts: &mut Vec<[f32; 6]>, (w, h, detail): (u32, u32, u32), zoom: f32, at: (f32, f32), fast: bool) -> String {
    if parts.is_empty() {
        return String::new();
    }
    let names = ["step", "hear", "prep", "wait", "record", "present"];
    let n = parts.len();
    let mut s = format!("frames px={w}x{h} detail={detail} zoom={zoom:.1} at={:.0},{:.0} fast={} n={n}", at.0, at.1, u8::from(fast));
    for (i, name) in names.iter().enumerate() {
        let mean = parts.iter().map(|p| p[i]).sum::<f32>() / n as f32;
        let most = parts.iter().map(|p| p[i]).fold(0.0f32, f32::max);
        s += &format!(" {name}={mean:.1}/{most:.1}");
    }
    parts.clear();
    s + "\n"
}

/// The first Starfall or core of a run says how to collect it (owner,
/// 2026-11-22: "The first time it happens in any run, there should be some
/// not too intrusive text saying to collect the starfall for" shop points).
/// A small panel hung under the drop (`Model::hint`), shown from the first
/// drop that is down until the squad has taken a point from one, or for
/// `HINT_SECS` of game time if it never does; once a run (a game outside a
/// run: once a session). The corner alert that a drop landed stays too; on
/// a 4K screen it sat far from the gem and was missed.
#[derive(Default)]
struct StarHint {
    /// The run it belongs to (its seed; `None` outside a run), and
    /// whether that run has seen it.
    run: Option<Option<u64>>,
    done: bool,
    /// Game time it first showed.
    since: Option<f32>,
    /// What the window shows this frame.
    show: Option<(String, (f32, f32), f32, f32)>,
}

/// Game seconds the hint stays if the squad never collects.
const HINT_SECS: f32 = 30.0;

impl StarHint {
    fn update(&mut self, g: &Game<GpuWorld>, run: Option<u64>) {
        use slime_mould::mould::larder_world::{CoreFrom, DropKind};
        if self.run != Some(run) {
            *self = StarHint { run: Some(run), ..StarHint::default() };
        }
        self.show = None;
        if self.done {
            return;
        }
        if g.starfall.points >= 1.0 {
            self.done = true;
            return;
        }
        let Some(d) = g.starfall.live.iter().find(|d| d.down && d.left > 0.01) else { return };
        let t = g.time();
        let since = *self.since.get_or_insert(t);
        let age = t - since;
        if age >= HINT_SECS {
            self.done = true;
            return;
        }
        let a = (age / 0.6).min(1.0) * ((HINT_SECS - age) / 2.0).clamp(0.0, 1.0);
        let text = match (d.kind, d.from) {
            (DropKind::Ore, _) => "Starfall: stand a squad on it to collect shop points",
            (_, CoreFrom::Boss { .. }) => "Mini-boss core: stand a squad on it to collect shop points",
            _ => "Core: stand a squad on it to collect shop points",
        };
        let gap = d.r + g.rules.star.reach * g.world.scale();
        self.show = Some((text.into(), d.at, gap, a));
    }
}
