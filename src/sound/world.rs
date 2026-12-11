//! **Larder World's listener**: reads the game, says what should be heard.
//!
//! Asked for after the owner's first playtest (2026-11-12 04:13Z: "shooting
//! the slime didn't feel satisfying. I know it was killing lots of
//! individual walkers but visually it didn't impact much"). The graphics
//! thread makes a hit read on screen (the wound, the hole the kills leave);
//! this makes it read to the ear, from the same counts:
//!
//! - **A shot** is a crack where the soldier stands, and where it struck,
//!   an impact whose body is the walkers it killed (`Shot::killed`): a shot
//!   into a thick vein is a heavy low slap, one that grazes the edge a light
//!   tap, one stopped by rock or wall no impact at all. Every kill is also a
//!   grain of the kill crackle, so a volley into the mould's heart is a
//!   roar of pops and a stray shot is one.
//! - **The mould closing in** is a pulse whose tempo and level follow how
//!   near the squad's nearest mould is (`Soldier::aim`, the densest block a
//!   soldier sees, against `Rules::range`), and a wet squelch for the
//!   walkers touching soldiers (`Soldier::touching`). A soldier losing
//!   health groans; one falling gets two low notes.
//! - **The economy** answers too: the mould at the larder slurps at the
//!   rate it steals, a carrier banking food chimes, a soldier bought or a
//!   wall laid thunks, a crystal running dry knocks, the core taken and the
//!   end of the round ring.
//!
//! Like [`super::listen`] for the dish, it takes `&Game` and draws no random
//! numbers, so listening cannot change a round (the guard is
//! `tests::listening_never_changes_the_round`). It is placed by an [`Ear`]:
//! the camera's view. What is on screen is panned across it at full level;
//! what is off it is quieter the farther it is, so a fight across the map
//! does not sound like the one in front of you.

use crate::mould::kit::{Bang, Puff};
use crate::mould::larder_world::{BossEnd, Game, Kind, Shot, World, HEAL_BEAT};
use crate::mould::rounds::{Card, Pop};

use super::pieces::{blobs, Pieces};
use crate::mould::larder::End;

use super::listen::density;
use super::{AlertKind, Cue, GrainKind, GunVoice, Mood, SoundCmd, TextureKind};
use crate::mould::guns::GunKind;

/// Walkers a shot must kill to sound at full weight: the 90th centile of a
/// rush on fork seed 1 (2026-11-12, 43 shots: 10th centile 1, quartiles 5,
/// 37 and 56, top 81; the farm hand's 95 defending shots: median 0, top 4).
/// At 30 (the first guess) 30 of the rush's 43 shots sounded at full
/// weight, so the heavy shots were not told apart. Re-measure if the
/// strike changes (`Rules::strike`, the graphics thread's per-walker wound).
///
/// It holds at that round's density, 5,000 walkers on the 256 x 160 dish
/// cells (`REF_DENSITY`). A denser world kills more a shot, so the full
/// weight grows with the round's starting walkers a dish cell
/// (`full_kill`), or every shot of a big world would sound full (tech lead
/// review of #96). Not in proportion: the same rush at 50,000 walkers
/// killed 66 a shot on average (18 shots) against 35 at 5,000 (43 shots),
/// 1.9 times for 10 times the walkers, so the full weight follows density
/// to the power `DENSITY_LAW` (0.3). In proportion, all 18 of the 50,000
/// rush's shots were light. The starting count, not the living one, so a
/// mould thinned by the squad does sound thinner. Kills count whole; the
/// weight scales by density by its own law, not by `Rules::mass` (linear).
pub const FULL_KILL: f32 = 80.0;
/// Walkers a dish cell where `FULL_KILL` was measured.
pub const REF_DENSITY: f32 = 5_000.0 / (256.0 * 160.0);
/// How a shot's kills grow with density (fork seed 1, 5,000 and 50,000
/// walkers: log 1.9 / log 10).
pub const DENSITY_LAW: f32 = 0.3;
/// Shots voiced a drawn frame; the rest still count in the kill crackle.
/// The voice bank keeps four verb grains of a kind at once
/// (`synth::PER_KIND_CAP`), so more would only steal from each other.
pub const SHOTS_VOICED: usize = 6;
/// Seconds the per-second rates (kills, stealing) are smoothed over.
const RATE_SMOOTH: f32 = 0.3;
/// Health lost before a soldier groans, and the least gap between groans.
const HURT_EVERY: f32 = 8.0;
const HURT_GAP: f32 = 0.35;
/// The pulse: beats a minute as danger climbs past `PULSE_FLOOR`, in
/// thirds. A free 60-150 until 2026-12-03; now the music's own values at
/// its 96 bpm (a beat every 6, 4 or 3 16ths), which the bank holds to the
/// loops' grid (`SoundCmd::Pulse`).
const PULSE_TEMPI: [f32; 3] = [64.0, 96.0, 128.0];
/// Danger under which there is no pulse. 0.05 until 2026-11-20, when a
/// squad that saw mould anywhere in its gun's range heard it: the pulse
/// played most of every fight (236 beats in 150 s on planet 1) and was
/// the loudest thing after the reverb. Now it starts with mould within
/// a third of the range or 9 walkers on a soldier (`TOUCH_FULL`; at 0.45,
/// half the range, with any touch full, planet 1 still beat 246 times
/// in 150 s), and tempo and level run from there. Since 2026-12-03 only
/// the slime on a soldier counts, past a quarter of `TOUCH_FULL` (3
/// walkers on one): the owner's 12-03 playtest, replayed, beat in 263 of
/// 323 s on planet 1 and 92 of 130 s on planet 2, a pulse under the whole
/// fight; touch alone past half (6 walkers) beat in 6 s of the 323, while
/// 13 soldiers fell.
const PULSE_FLOOR: f32 = 0.25;
/// Kills a second that are a full fight to the score (log scale): planet 2,
/// seed 1, squads bot peaked at 150 a second in its first big fight.
const FIGHT_KILLS: f32 = 150.0;

/// Walkers on one soldier that are full danger to the pulse.
const TOUCH_FULL: f32 = 12.0;
/// **A wall being eaten** (2026-11-28, the owner ticked it on the mix test
/// page: "Sounds for specific behaviors or moments in the fight ... are
/// good", nothing constant): while the slime bites a built wall
/// (`World::wall_wear`), a wet gnawing (`GrainKind::Slurp` bursts) every
/// `CHEW_GAP` seconds, its rate and level rising with the bites a second
/// up to `CHEW_FULL`; a cell worn through cracks (`GrainKind::Knock` over
/// a `Thunk`). Silent the moment the biting stops.
const CHEW_GAP: f32 = 0.4;
/// Wall bites a second heard as the fullest gnawing (`CHEW_GAP`): a pen
/// under attack on planet 1 (`hand=pen`) took 579 a second on average at
/// its gnaws, 2,482 at most.
const CHEW_FULL: f32 = 1500.0;
/// The least gap between two cracks of wall cells worn through: a pen
/// under attack on planet 1 lost 232 cells in 85 s, nearly three a second,
/// and a crack each was a drum roll (`thunk` the mix's second source).
const CRACK_GAP: f32 = 0.7;
/// The least gap between coin ticks while soldiers take shop points
/// (`WorldListener::coins`): ten soldiers drain planet 1's 40-point ore in
/// about 1.6 s, so about ten ticks run up the scale.
const COIN_GAP: f32 = 0.15;
/// The least level of a where-to-look sound off screen (the larder robbed,
/// a crystal run dry), against 1 on screen.
const ALERT_FLOOR: f32 = 0.7;

/// The front's held breath (`hold_cue`): it sounds once its holders reach
/// `HOLD_CUE` and arms again under `HOLD_REARM`, so the stragglers that
/// trickle to the ring after a lunge (16-29 on planet 2) stay quiet.
const HOLD_CUE: u32 = 40;
const HOLD_REARM: u32 = 12;

/// The gain of the front's held breath this frame, if it sounds: once as
/// its holders pass `HOLD_CUE`, 0.3 for a Sprawler's thread to 0.55 for a
/// Drifter's whole wave (~3,400), then not again till they fall under
/// `HOLD_REARM`.
fn hold_cue(armed: &mut bool, holding: u32) -> Option<f32> {
    if holding < HOLD_REARM {
        *armed = true;
        return None;
    }
    if !*armed || holding < HOLD_CUE {
        return None;
    }
    *armed = false;
    let size = ((holding as f32).ln() - (HOLD_CUE as f32).ln()) / (3400.0f32.ln() - (HOLD_CUE as f32).ln());
    Some(0.3 + 0.25 * size.clamp(0.0, 1.0))
}
/// **The base alarm** (2026-12-03, the owner after a playtest: "There
/// should also be different sound for my base getting attacked that would
/// actually be informative"). Until then a building under the slime made
/// no sound until it fell, a gnawed wall a quiet slurp placed at the wall
/// nearest the camera, and the bank eaten a feeding texture: all easy to
/// lose under a fight elsewhere. Now a short synth alarm (`AlertKind::Base`)
/// sounds from where it is happening (panned that way; at one level, on
/// screen or off), and says how bad in its notes: one call for a building or wall under
/// the slime, two for one under half health, lost or a wall breached,
/// three for the slime eating the bank. It repeats while the attack goes
/// on, `BASE_GAP` s after the first and twice as long each time after, up
/// to `BASE_GAP_MOST` (the owner's planet 1, replayed: walls gnawed in 105
/// of 323 s; every 6 s would have been an alarm clock), and at once when it
/// gets worse (after `BASE_SOONEST`). A quiet spell of twice `BASE_GAP`
/// starts it over.
const BASE_GAP: f32 = 6.0;
const BASE_GAP_MOST: f32 = 30.0;
const BASE_SOONEST: f32 = 1.5;

/// How heavy a shot that killed `killed` walkers sounds, 0 ..= 1, when
/// `full` kills is a full vein (`full_kill`). Square root, so at the
/// reference density one kill is already heard (0.11), the rush's median
/// (37) is 0.68 and a full vein is 1.
pub fn kill_weight(killed: u32, full: f32) -> f32 {
    (killed as f32 / full.max(1.0)).sqrt().min(1.0)
}

/// A full vein's kills in this round: `FULL_KILL` scaled by the starting
/// walkers a dish cell against `REF_DENSITY`, to the power `DENSITY_LAW`.
pub fn full_kill<W: World>(g: &Game<W>) -> f32 {
    let (w, h) = g.world.size();
    let sc = g.world.scale().max(1.0);
    let dish_cells = (w as f32 / sc) * (h as f32 / sc);
    FULL_KILL * (g.start_mould as f32 / dish_cells.max(1.0) / REF_DENSITY).max(1e-3).powf(DENSITY_LAW)
}

/// Where the listener stands: the camera's view, fine cells (the world's
/// own units, which `Shot` and `Soldier` use).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ear {
    pub centre: (f32, f32),
    /// Half the view's width and height.
    pub half: (f32, f32),
}

impl Ear {
    /// Pan (-1 left of the view ..= 1 right) and gain (1 on screen, falling
    /// as 1 / (1 + 2 x views away) off it) of a sound at `p`.
    pub fn place(&self, p: (f32, f32)) -> (f32, f32) {
        let (hx, hy) = (self.half.0.max(1.0), self.half.1.max(1.0));
        let (dx, dy) = ((p.0 - self.centre.0) / hx, (p.1 - self.centre.1) / hy);
        let out = (dx.abs() - 1.0).max(0.0).hypot((dy.abs() - 1.0).max(0.0));
        (dx.clamp(-1.0, 1.0), 1.0 / (1.0 + 2.0 * out))
    }

    /// How far off screen `p` is, 0 (on it) ..= 1, for the voice bank's
    /// dulling (`SoundCmd::Gun`'s `far`): a view away is 0.5.
    pub fn far(&self, p: (f32, f32)) -> f32 {
        1.0 - self.place(p).1.powf(0.6)
    }
}

/// The voice of the gun that fired `s` (`GunVoice`): a turret's, or its
/// soldier's squad's gun's kind.
pub fn gun_voice<W: World>(g: &Game<W>, s: &Shot) -> GunVoice {
    if let Some(k) = s.turret {
        return match g.buildings.get(k).map(|b| b.kind) {
            Some(Kind::Mortar) => GunVoice::Mortar,
            Some(Kind::Hunter) => GunVoice::Hunter,
            Some(Kind::Sprayer) => GunVoice::Sprayer,
            _ => GunVoice::Turret,
        };
    }
    match s.by.and_then(|i| g.soldiers.get(i)) {
        Some(soldier) => match g.gun(soldier.squad as usize).kind {
            GunKind::Rifle => GunVoice::Rifle,
            GunKind::Carbine => GunVoice::Carbine,
            GunKind::Long => GunVoice::Long,
            GunKind::Scatter => GunVoice::Scatter,
        },
        None => GunVoice::Turret,
    }
}

/// The building kind of a shell coming down (`Game::shells` landing as a
/// turret's shot, `Kind::Mortar` or `Kind::Hunter`), None for any other.
fn shell_kind<W: World>(g: &Game<W>, s: &Shot) -> Option<Kind> {
    s.turret.and_then(|k| g.buildings.get(k)).map(|b| b.kind).filter(|k| matches!(k, Kind::Mortar | Kind::Hunter))
}

/// **A blow's size** against the kit's thrown Grenade (`KitRules::blast_r`
/// 6 dish cells), the biggest blow of the kit: the square root of its
/// area's share, so a strike half as wide sounds half as loud, not a
/// quarter (2026-11-24, Direction: "a big blow should sound big and a
/// trickle shouldn't fill the air"). `r` is in dish cells.
pub fn blow(r: f32) -> f32 {
    (r / GRENADE_R).clamp(0.15, 1.2)
}

/// The Grenade's blast radius, dish cells (`KitRules::blast_r`'s default),
/// against which `blow` weighs the rest of the kit.
const GRENADE_R: f32 = 6.0;

/// A shell coming down (`shell_kind`), `r` its strike's radius in dish
/// cells: a mortar's is a crump (a low thud and its dirt), a hunter's a
/// sharp knock with a lighter thud under it. Both scale by `blow`; the hit
/// itself (the impact, weighted by kills) is the hits' own.
fn landing(kind: Kind, r: f32, pan: f32, gain: f32, delay: f32, out: &mut Vec<SoundCmd>) {
    let size = blow(r);
    if kind == Kind::Hunter {
        out.push(SoundCmd::Grain { kind: GrainKind::Knock, pan, gain: 0.45 * size * gain, delay });
        out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: 0.5 * size * gain, delay: delay + 0.01 });
    } else {
        out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: 0.8 * size * gain, delay });
        out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: 100.0, secs: 0.22, pan, spread: 0.3, gain: 0.3 * size * gain });
    }
}

/// Counters for "did it fire", printed beside every recording.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldStats {
    pub hears: u64,
    pub rebaselines: u64,
    pub shots: u64,
    pub voiced: u64,
    pub impacts: u64,
    pub kills: u64,
    /// Voiced impacts by weight: under a third, to two thirds, over.
    pub light: u64,
    pub mid: u64,
    pub heavy: u64,
    pub beats: u64,
    pub hurts: u64,
    pub fallen: u32,
    pub banked: u32,
    pub bought: u32,
    pub walls: u32,
    /// Walls being eaten (`WorldListener::chew`): gnaws sent and wall
    /// cells heard worn through.
    pub gnaws: u32,
    pub walls_broken: u32,
    /// Base alarms sounded (`AlertKind::Base`).
    pub base_alarms: u32,
    pub cracks: u32,
    /// Wall bites a second at the gnaws: the most, and the sum (a mean
    /// over `gnaws`).
    pub chew_peak: f32,
    pub chew_sum: f32,
    pub dry: u32,
    pub cores: u32,
    pub endings: u32,
    /// The last frame's inputs: the pulse's danger 0 ..= 1, walkers
    /// touching soldiers, kills and food stolen a second.
    pub danger: f32,
    pub touching: u32,
    pub kills_per_sec: f32,
    /// The score's heat (its `tension`), summed and counted a frame, and
    /// its most.
    pub heat_sum: f64,
    pub heat_n: u64,
    pub heat_peak: f32,
    pub heat: f32,
    pub stolen_per_sec: f32,
    /// The mould's voice: inhales (flinches at gunfire), and its inputs
    /// last frame: hunger 0 ..= 1, growth (share of the body a second,
    /// births less starving, shots taken out), eating (share of the
    /// crystals' charge a second).
    pub inhales: u32,
    /// The slime's attack (`WorldListener::attack`) at the last frame.
    pub attack: f32,
    pub hunger: f32,
    pub growth: f32,
    pub eating: f32,
    /// Cloud plan C7 (2026-11-14): bullets heard flying past, siren calls,
    /// kit blasts, pieces torn off, rejoined and withered out, panic tells
    /// (snarls), and the last frame's pieces and walkers withering a second.
    pub zips: u64,
    pub sirens: u32,
    pub blasts: u32,
    pub torn: u32,
    pub rejoined: u32,
    pub withered: u32,
    pub tells: u32,
    pub charges: u32,
    pub pieces: u32,
    pub withering: f32,
    /// Hits that struck slime by walkers killed: 0, 1, 2, 3-4, 5-8,
    /// 9-16, 17-32, 33 and over (`KILL_BINS`), and the round's full
    /// weight (`full_kill`), so the impact's weight can be checked
    /// against what shots really kill.
    pub kill_hist: [u32; 8],
    pub full: f32,
    /// Sound pass two (2026-11-20): the gun cards' payloads heard (blast,
    /// bomb, gas, germ, flare, torch, the mind and reader rounds), raids
    /// and surges starting, mini-bosses formed and broken, buildings set
    /// down and lost.
    pub payloads: u32,
    pub raids: u32,
    pub surges: u32,
    pub bosses: u32,
    pub broken: u32,
    pub built: u32,
    pub lost: u32,
    /// Starfall and cores (2026-11-21): coin ticks while soldiers take
    /// shop points, and drops the squad emptied.
    pub coins: u32,
    pub cashed: u32,
    /// The kit's own sounds (2026-11-24): mortar and hunter shells sent
    /// and landed, sprayer sweeps, Canister releases and puffs, and Line
    /// ripples (each of a Line's blasts is one ripple, not a thud apiece).
    pub launches: u32,
    pub landings: u32,
    pub sweeps: u32,
    pub puffs: u32,
    pub ripples: u32,
    pub darts: u32,
}

/// The upper ends of `WorldStats::kill_hist`'s bins.
pub const KILL_BINS: [u32; 7] = [0, 1, 2, 4, 8, 16, 32];

/// Shots kept for the next `hear` (`WorldListener::shots`); past it the
/// older ones go unheard.
const PENDING_MOST: usize = 1 << 16;

pub struct WorldListener {
    ticks: u64,
    /// The landing cue went out (`Cue::Landed`, on the first `hear`).
    landed: bool,
    full: f32,
    pending: Vec<Shot>,
    hp: Vec<f32>,
    alive: Vec<bool>,
    hurt: Vec<f32>,
    hurt_wait: Vec<f32>,
    kill_rate: f32,
    kill_at: (f32, f32),
    steal_rate: f32,
    harvested: f32,
    /// Healing's heartbeat (12-05): the game's health healed at the last
    /// hear, its smoothed rate (health a second) and the last beat sounded
    /// (`HEAL_BEAT`s of game time).
    healed: f32,
    heal_rate: f32,
    heal_beat: i64,
    stolen: f32,
    /// The base alarm (`BASE_GAP`): each building's health last frame, the
    /// walls bitten and breached since the last alarm, its wait, and how
    /// bad the last one was (1-3).
    bhp: Vec<f32>,
    wall_bit: bool,
    wall_breach: bool,
    base_wait: f32,
    base_level: u8,
    base_gap: f32,
    base_quiet: f32,
    walls: u32,
    /// The walls' wear at the last hear (`World::wall_wear`), the wait to
    /// the next gnaw and the bites gathered toward it (`CHEW_GAP`).
    wear: (u64, usize),
    chew_wait: f32,
    chewed: f32,
    crack_wait: f32,
    cracked: usize,
    dry: Vec<bool>,
    core_down: bool,
    ended: bool,
    beat: f32,
    /// The mould's voice on (default) or off: K in the window, `voice=0`
    /// headless, so the owner can hear the game with and without it.
    pub voice: bool,
    body_at: (u64, usize, u64),
    natural: f32,
    eat_rate: f32,
    charge: f32,
    carried: f32,
    flinch: f32,
    /// How hard the slime is attacking now, 0 ..= 1, eased (`attack`), and
    /// a kick that a raid, a surge, a mini-boss or a bite on a wall sets to
    /// 1 and that fades over `ATTACK_FADE`.
    attack: f32,
    attack_kick: f32,
    inhale_wait: f32,
    kills_since: u64,
    pieces: Pieces,
    /// The mould grid's square the pieces are read on (`piece_bin`: one
    /// dish cell); a mission sets it to the campaign's.
    pub piece_bin: usize,
    pieces_bin: usize,
    piece_tick: u64,
    ask_tick: u64,
    sirens: u32,
    bang_tick: u64,
    bangs: Vec<Bang>,
    /// Flocks the slime, its front or a fire put up (the window's
    /// wildlife, 12-11): where and how many birds, heard at the next `hear`.
    wings: Vec<((f32, f32), u32)>,
    /// The kit's guns and gas (2026-11-24): the last shell and sweep tick
    /// heard, and the Canister's puffs waiting for `hear`.
    shell_tick: u64,
    spray_tick: u64,
    puff_tick: u64,
    puffs: Vec<Puff>,
    /// Darts heard (`Rounds::darted`).
    darted: u32,
    last_grid: Vec<u32>,
    held: Vec<SoundCmd>,
    /// Sound pass two: the rounds' pops heard so far (`pops`) and the new
    /// ones waiting for `hear`; raids, surges, bosses formed and ended
    /// already heard; each building's last life.
    pops_seen: u64,
    pops_new: Vec<Pop>,
    raids_seen: usize,
    /// The biting front's waves already heard (`Game::front`, 12-09).
    fronts_seen: usize,
    /// The front's held breath (12-11, `hold_cue`): armed while too few of
    /// its walkers are holding at their ring to sound.
    hold_armed: bool,
    surges_seen: u32,
    boss_born: u64,
    boss_ended: usize,
    buildings: Vec<bool>,
    /// Starfall: shop points heard taken, the wait to the next coin tick,
    /// and drops emptied already heard.
    found: f32,
    coin_wait: f32,
    cashed_seen: u32,
    /// The score (`super::score`, 2026-11-22): the planet's mood (the
    /// window sets it from the planet's biome, `Mood::Menu` under the
    /// menus), the Options page's Music (1 = 100%, 0 = off), and the
    /// slime's size at the start, against which a grown slime is tenser.
    pub mood: Mood,
    pub music: f32,
    mould0: f32,
    pub stats: WorldStats,
}

impl WorldListener {
    pub fn new<W: World>(g: &Game<W>) -> Self {
        let mut l = WorldListener {
            ticks: 0,
            landed: false,
            full: FULL_KILL,
            pending: Vec::new(),
            hp: Vec::new(),
            alive: Vec::new(),
            hurt: Vec::new(),
            hurt_wait: Vec::new(),
            kill_rate: 0.0,
            kill_at: g.larder,
            steal_rate: 0.0,
            harvested: 0.0,
            healed: 0.0,
            heal_rate: 0.0,
            heal_beat: -1,
            stolen: 0.0,
            bhp: Vec::new(),
            wall_bit: false,
            wall_breach: false,
            base_wait: 0.0,
            base_level: 0,
            base_gap: BASE_GAP,
            base_quiet: 0.0,
            walls: 0,
            wear: (0, 0),
            chew_wait: 0.0,
            chewed: 0.0,
            crack_wait: 0.0,
            cracked: 0,
            dry: Vec::new(),
            core_down: false,
            ended: false,
            beat: 0.0,
            voice: true,
            body_at: (0, 0, 0),
            natural: 0.0,
            eat_rate: 0.0,
            charge: 0.0,
            carried: 0.0,
            flinch: 0.0,
            attack: 0.0,
            attack_kick: 0.0,
            inhale_wait: 0.0,
            kills_since: 0,
            mood: Mood::Meadow,
            music: 1.0,
            mould0: (g.mould as f32).max(1.0),
            pieces: Pieces::new(piece_bin(g), g.world.scale()),
            piece_bin: piece_bin(g),
            pieces_bin: piece_bin(g),
            piece_tick: 0,
            ask_tick: 0,
            sirens: 0,
            bang_tick: 0,
            bangs: Vec::new(),
            wings: Vec::new(),
            shell_tick: 0,
            spray_tick: 0,
            puff_tick: 0,
            puffs: Vec::new(),
            darted: 0,
            last_grid: Vec::new(),
            held: Vec::new(),
            pops_seen: 0,
            pops_new: Vec::new(),
            raids_seen: 0,
            fronts_seen: 0,
            hold_armed: true,
            surges_seen: 0,
            boss_born: 0,
            boss_ended: 0,
            buildings: Vec::new(),
            found: 0.0,
            coin_wait: 0.0,
            cashed_seen: 0,
            stats: WorldStats::default(),
        };
        l.rebaseline(g);
        l.stats.rebaselines = 0;
        l
    }

    /// Take the round as it is now, so a new round (N, a restart) is not
    /// heard as one burst of every tally.
    fn rebaseline<W: World>(&mut self, g: &Game<W>) {
        self.ticks = g.world.ticks();
        self.full = full_kill(g);
        self.pending.clear();
        self.hp = g.soldiers.iter().map(|s| s.hp).collect();
        self.alive = g.soldiers.iter().map(|s| s.alive).collect();
        self.hurt = vec![0.0; g.soldiers.len()];
        self.hurt_wait = vec![0.0; g.soldiers.len()];
        (self.kill_rate, self.steal_rate, self.kill_at) = (0.0, 0.0, g.larder);
        (self.harvested, self.stolen, self.walls) = (g.harvested, g.stolen, g.walls);
        (self.healed, self.heal_rate) = (g.healed, 0.0);
        self.bhp = g.buildings.iter().map(|b| b.hp).collect();
        (self.wall_bit, self.wall_breach, self.base_wait, self.base_level, self.base_gap, self.base_quiet) = (false, false, 0.0, 0, BASE_GAP, 0.0);
        (self.wear, self.chew_wait, self.chewed, self.crack_wait, self.cracked) = (g.world.wall_wear(), 0.0, 0.0, 0.0, 0);
        self.dry = g.world.crystals().iter().map(|c| c.1 <= 0.0).collect();
        (self.core_down, self.ended, self.beat) = (g.core_down.is_some(), g.end.is_some(), 0.0);
        self.body_at = (self.ticks, g.mould, self.stats.kills);
        (self.natural, self.eat_rate, self.flinch, self.inhale_wait) = (0.0, 0.0, 0.0, 0.0);
        self.charge = g.world.crystals().iter().map(|c| c.1).sum();
        self.carried = g.soldiers.iter().map(|s| s.carry).sum::<f32>() + g.harvested;
        self.kills_since = 0;
        self.pieces_bin = self.piece_bin;
        self.pieces = Pieces::new(self.piece_bin, g.world.scale());
        self.piece_tick = self.ticks;
        self.ask_tick = self.ticks;
        self.sirens = g.sirens;
        self.bang_tick = self.ticks;
        self.bangs.clear();
        self.shell_tick = g.shells.iter().map(|s| s.fired).max().unwrap_or(0).max(self.ticks);
        self.spray_tick = g.sprays.iter().map(|s| s.fired).max().unwrap_or(0).max(self.ticks);
        self.puff_tick = self.ticks;
        self.puffs.clear();
        self.darted = g.rounds.darted;
        self.last_grid.clear();
        self.held.clear();
        self.pops_new.clear();
        self.raids_seen = g.raids.sent.len();
        self.fronts_seen = g.front.waves.len();
        self.hold_armed = g.world.front_now().is_none_or(|f| f.holding < HOLD_REARM);
        self.surges_seen = g.surges;
        self.boss_born = g.bosses.live.iter().map(|b| b.born).max().unwrap_or(0).max(self.ticks);
        self.boss_ended = g.bosses.ended.len();
        self.buildings = g.buildings.iter().map(|b| b.alive).collect();
        (self.found, self.coin_wait, self.cashed_seen) = (g.starfall.points, 0.0, g.starfall.cashed_n);
        self.stats.rebaselines += 1;
    }

    /// **A wall being eaten** (`CHEW_GAP`): the bites since the last hear
    /// gathered into a gnaw every `CHEW_GAP`, heard at the standing wall
    /// nearest the view's middle; a cell worn through cracks at once.
    fn chew<W: World>(&mut self, g: &Game<W>, ear: Ear, dt: f32, out: &mut Vec<SoundCmd>) {
        let (bites, broken) = g.world.wall_wear();
        let (was_bites, was_broken) = std::mem::replace(&mut self.wear, (bites, broken));
        self.chewed += bites.saturating_sub(was_bites) as f32;
        self.wall_bit |= bites > was_bites;
        self.wall_breach |= broken > was_broken;
        self.chew_wait -= dt;
        self.crack_wait -= dt;
        self.cracked += broken.saturating_sub(was_broken);
        let fresh = self.cracked > 0 && self.crack_wait <= 0.0;
        if self.chewed <= 0.0 && !fresh {
            self.crack_wait = self.crack_wait.max(0.0);
            self.chew_wait = self.chew_wait.max(0.0);
            return;
        }
        let at = (0..g.buildings.len())
            .filter(|&b| matches!(g.buildings[b].kind, Kind::Wall { .. }))
            .map(|b| {
                let (a, z) = g.wall_band(b);
                ((a.0 + z.0) / 2.0, (a.1 + z.1) / 2.0)
            })
            .min_by(|p, q| {
                let d = |p: &(f32, f32)| (p.0 - ear.centre.0).hypot(p.1 - ear.centre.1);
                d(p).total_cmp(&d(q))
            })
            .unwrap_or(ear.centre);
        let (pan, gain) = ear.place(at);
        self.attack_kick = self.attack_kick.max(0.6);
        if fresh {
            // Several cells at once crack a little harder, not more often.
            let w = (self.cracked as f32 / 4.0).min(1.0).sqrt();
            out.push(SoundCmd::Grain { kind: GrainKind::Knock, pan, gain: (0.2 + 0.2 * w) * gain, delay: 0.0 });
            out.push(SoundCmd::Grain { kind: GrainKind::Thunk, pan, gain: (0.12 + 0.12 * w) * gain, delay: 0.01 });
            self.stats.walls_broken += self.cracked as u32;
            self.stats.cracks += 1;
            (self.cracked, self.crack_wait) = (0, CRACK_GAP);
        }
        if self.chew_wait <= 0.0 && self.chewed > 0.0 {
            let per_sec = self.chewed / CHEW_GAP;
            self.stats.chew_peak = self.stats.chew_peak.max(per_sec);
            self.stats.chew_sum += per_sec;
            let w = (per_sec / CHEW_FULL).clamp(0.0, 1.0).sqrt();
            out.push(SoundCmd::Burst { kind: GrainKind::Slurp, rate: 6.0 + 24.0 * w, secs: CHEW_GAP, pan, spread: 0.15, gain: (0.06 + 0.18 * w) * gain });
            self.stats.gnaws += 1;
            (self.chewed, self.chew_wait) = (0.0, CHEW_GAP);
        }
    }

    /// **The base alarm** (`BASE_GAP`): what of the player's base the slime
    /// is on this frame, and the alarm when it is due.
    fn base<W: World>(&mut self, g: &Game<W>, ear: Ear, dt: f32, stolen: f32, out: &mut Vec<SoundCmd>) {
        self.base_wait -= dt;
        // The worst building hit this frame: lost or under half health
        // first, then the most health lost.
        let mut worst: Option<(u8, f32, (f32, f32))> = None;
        for (i, b) in g.buildings.iter().enumerate() {
            let was = self.bhp.get(i).copied().unwrap_or(b.hp);
            let lost = was - b.hp;
            if lost > 1e-4 && !matches!(b.kind, Kind::Wall { .. }) {
                let level = if !b.alive || b.hp < 0.5 * b.max_hp { 2 } else { 1 };
                let share = lost / b.max_hp.max(1e-3);
                if worst.is_none_or(|w| (level, share) > (w.0, w.1)) {
                    worst = Some((level, share, b.at));
                }
            }
        }
        self.bhp = g.buildings.iter().map(|b| b.hp).collect();
        // Walls: the world counts bites, not where; the alarm sounds from
        // the base (the larder) and the gnaw's own slurp still marks the wall.
        let wall = if self.wall_breach { Some((2, 0.0, g.larder)) } else if self.wall_bit { Some((1, 0.0, g.larder)) } else { None };
        let eaten = (stolen > 0.0).then_some((3, 0.0, g.larder));
        let Some((level, _, at)) = [eaten, worst, wall].into_iter().flatten().max_by(|a, b| a.0.cmp(&b.0)) else {
            // Quiet: the next attack is told at once.
            self.base_quiet += dt;
            if self.base_quiet >= 2.0 * BASE_GAP {
                (self.base_level, self.base_gap) = (0, BASE_GAP);
            }
            return;
        };
        self.base_quiet = 0.0;
        let worse = level > self.base_level;
        let due = self.base_wait <= 0.0 || (worse && self.base_wait <= self.base_gap - BASE_SOONEST);
        if !due {
            return;
        }
        // The same attack going on: each repeat waits twice as long.
        self.base_gap = if worse || self.base_level == 0 { BASE_GAP } else { (2.0 * self.base_gap).min(BASE_GAP_MOST) };
        // At one level wherever it is (the pan says where): it is the base.
        let (pan, _) = ear.place(at);
        out.push(SoundCmd::Alert { kind: AlertKind::Base, weight: level as f32 / 3.0, pan });
        self.stats.base_alarms += 1;
        (self.base_wait, self.base_level, self.wall_bit, self.wall_breach) = (self.base_gap, level, false, false);
    }

    /// **Shop points coming in** (starfall's ore and the cores; Boss cores
    /// thread, 2026-11-21: "make core pickup feel good"). Until then
    /// taking points made no sound at all, so a squad on a core heard only
    /// the fight round it. While soldiers take, a coin tick every
    /// `COIN_GAP` whose note climbs with the share of the drop they have
    /// taken, so a drain is heard as a scale running up; a drop emptied by
    /// the squad rings a quick high arpeggio (`AlertKind::Cashed`). Both are
    /// alerts, at full level wherever the drop is: the squad is yours, as a
    /// soldier falling is. Nothing for points the slime eats back: the bar and the
    /// re-forming boss's groan say that.
    fn coins<W: World>(&mut self, g: &Game<W>, ear: Ear, dt: f32, out: &mut Vec<SoundCmd>) {
        let sf = &g.starfall;
        let gained = sf.points - self.found;
        self.found = sf.points;
        self.coin_wait -= dt;
        if gained > 0.0 && self.coin_wait <= 0.0 {
            // The drop the most soldiers stand on, and how far through it.
            if let Some(d) = sf.live.iter().filter(|d| d.down && d.takers > 0).max_by_key(|d| d.takers) {
                let (pan, _) = ear.place(d.at);
                let share = (d.taken / d.worth.max(1e-3)).clamp(0.0, 1.0);
                out.push(SoundCmd::Alert { kind: AlertKind::Coin, weight: share, pan });
                self.stats.coins += 1;
                self.coin_wait = COIN_GAP;
            }
        }
        if sf.cashed_n > self.cashed_seen {
            if let Some(c) = sf.cashed.last() {
                let (pan, _) = ear.place(c.at);
                // A core rings the whole run up to the octave; ore stops short.
                let weight = if c.kind == crate::mould::larder_world::DropKind::Core { 1.0 } else { 0.6 };
                out.push(SoundCmd::Alert { kind: AlertKind::Cashed, weight, pan });
                self.stats.cashed += sf.cashed_n - self.cashed_seen;
            }
            self.cashed_seen = sf.cashed_n;
        }
    }

    /// The shots of one game step (`Game::last_shots`), called after every
    /// step: the window runs several a drawn frame and each overwrites the
    /// last's shots.
    pub fn shots(&mut self, shots: &[Shot]) {
        // Nobody heard the last `PENDING_MOST`: a game that draws no frames
        // (a bot game, `league`) never calls `hear`, and until 12-02 kept
        // every shot of the game here, 72 bytes each (the performance
        // thread: about 30 a game second on planet 11 with 14 soldiers,
        // and a bot game there reaches an army of 140). A drawn frame
        // hears a few hundred.
        if self.pending.len() > PENDING_MOST {
            self.pending.clear();
        }
        // With bullets (`Rules::bullet_speed`) a shot is several legs: the
        // crack is the leg it was fired on, the impact the leg it landed
        // on, and the legs between are silent.
        self.pending.extend(shots.iter().filter(|s| s.fired || s.hit.is_some()));
    }

    /// What should sound after this drawn frame. `dt` is wall-clock seconds
    /// since the last call; `hushed` is paused or the menu up.
    pub fn hear<W: World>(&mut self, g: &Game<W>, ear: Ear, dt: f32, hushed: bool) -> Vec<SoundCmd> {
        let mut out = Vec::with_capacity(16);
        self.stats.hears += 1;
        let ticks = g.world.ticks();
        if ticks < self.ticks || g.soldiers.len() < self.hp.len() || g.harvested < self.harvested || g.walls < self.walls {
            self.rebaseline(g);
        }
        out.push(SoundCmd::Hush(hushed));
        // A flock going up from the slime (12-11): a short clatter of
        // wingbeats where it rose, more and louder for more birds, quiet
        // under the fight (an effect no bigger than what it tells).
        for (at, n) in std::mem::take(&mut self.wings) {
            if hushed {
                continue;
            }
            let (pan, gain) = ear.place(at);
            let n = n as f32;
            out.push(SoundCmd::Burst { kind: GrainKind::Wing, rate: (16.0 + 2.5 * n).min(42.0), secs: 0.35, pan, spread: 0.25, gain: (0.10 + 0.012 * n).min(0.22) * gain });
        }
        // A new listener is a new planet: the music starts from bar 1.
        if !self.landed {
            self.landed = true;
            out.push(SoundCmd::Cue { kind: Cue::Landed, weight: 1.0 });
        }
        // A rate that went NaN once (a 0/0 in the game's numbers) would
        // stay NaN in its smoothing for good; start it again from zero.
        // The voice bank refuses what is left (`VoiceBank::apply`).
        for x in [&mut self.kill_rate, &mut self.steal_rate, &mut self.natural, &mut self.eat_rate, &mut self.flinch, &mut self.beat] {
            if !x.is_finite() {
                *x = 0.0;
            }
        }
        if !(self.charge.is_finite() && self.carried.is_finite()) {
            (self.charge, self.carried) = (0.0, 0.0);
        }
        let dt = if dt.is_finite() { dt.max(1e-3) } else { 1e-3 };
        let k = 1.0 - (-dt / RATE_SMOOTH).exp();

        // --- healing's heartbeat -----------------------------------------
        // On each beat of the window's ripple of light (`HEAL_BEAT`, game
        // time, so the two keep time) while the squads are healing, a warm
        // swell (`GrainKind::Mend`), louder as more health comes back: full
        // at eight soldiers healing at a crystal's rate. From the middle of
        // the healing soldiers.
        let gained = (g.healed - self.healed).max(0.0);
        self.healed = g.healed;
        self.heal_rate += (gained / dt - self.heal_rate) * k;
        let beat = (g.time() / HEAL_BEAT).floor() as i64;
        if beat != self.heal_beat {
            self.heal_beat = beat;
            if self.heal_rate > 0.5 && !hushed {
                let w = (self.heal_rate / (8.0 * g.rules.heal.rate.max(1e-3))).clamp(0.0, 1.0);
                let healing: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive && s.hp < g.rules.hp && g.squads.get(s.squad as usize).is_some_and(|q| q.heal)).map(|s| (s.x, s.y)).collect();
                if !healing.is_empty() {
                    let n = healing.len() as f32;
                    let at = (healing.iter().map(|p| p.0).sum::<f32>() / n, healing.iter().map(|p| p.1).sum::<f32>() / n);
                    let (pan, gain) = ear.place(at);
                    out.push(SoundCmd::Grain { kind: GrainKind::Mend, pan, gain: (0.12 + 0.28 * w.sqrt()) * gain.max(ALERT_FLOOR), delay: 0.0 });
                }
            }
        }

        // --- shots -----------------------------------------------------
        let shots = std::mem::take(&mut self.pending);
        let (mut killed, mut kx, mut ky) = (0u32, 0.0f32, 0.0f32);
        for s in &shots {
            if let (Some(h), true) = (s.hit, s.killed > 0) {
                killed += s.killed;
                kx += h.0 * s.killed as f32;
                ky += h.1 * s.killed as f32;
            }
        }
        self.stats.shots += shots.iter().filter(|s| s.fired).count() as u64;
        self.stats.kills += killed as u64;
        // **The guns** (2026-11-20): one report a trigger pull, in the
        // voice of the gun that fired it (`gun_voice`). A scattergun's
        // pellets and a multicast's bullets leave one gun at once and are
        // one shot to the ear; until then each bullet was its own crack,
        // so a scattergun was four ticks. The nearest pulls are voiced
        // first, the squad's before the turrets'.
        let mut pulls: Vec<(usize, Option<usize>, Option<usize>)> = Vec::new();
        for (i, s) in shots.iter().enumerate().filter(|(_, s)| s.fired) {
            if !pulls.iter().any(|&(j, by, turret)| by == s.by && turret == s.turret && (shots[j].from.0 - s.from.0).abs() + (shots[j].from.1 - s.from.1).abs() < 1.0) {
                pulls.push((i, s.by, s.turret));
            }
        }
        pulls.sort_by(|a, b| {
            let key = |p: &(usize, Option<usize>, Option<usize>)| (p.1.is_none(), -ear.place(shots[p.0].from).1);
            let (x, y) = (key(a), key(b));
            x.0.cmp(&y.0).then(x.1.total_cmp(&y.1))
        });
        let voiced = pulls.len().min(SHOTS_VOICED);
        // Spread over the frame so a volley is a rattle, not one flam.
        let gap = if voiced > 1 { (dt / voiced as f32).min(0.03) } else { 0.0 };
        let mut zips = 0;
        for (j, &(i, _, _)) in pulls.iter().take(voiced).enumerate() {
            let s = shots[i];
            let delay = gap * j as f32;
            let (pan, gain) = ear.place(s.from);
            // A shell coming down (a mortar's or a hunter's): no gun goes
            // off there, the launch was heard when it was sent (`kit_guns`);
            // this is the crump, as big as the strike (`landing`).
            if let Some(kind) = shell_kind(g, &s) {
                landing(kind, s.r / g.world.scale().max(1.0), pan, gain, delay, &mut out);
                self.stats.landings += 1;
                continue;
            }
            // A turret's shot (no soldier) sits under the ones the player
            // orders, or a kill zone is a wall of cracks (design review of
            // #96).
            let own = if s.by.is_some() { 1.0 } else { TURRET };
            out.push(SoundCmd::Gun { voice: gun_voice(g, &s), pan, gain: GUN_LEVEL * gain * own, delay, far: ear.far(s.from) });
            self.stats.voiced += 1;
            // A bullet in flight (`Rules::bullet_speed`) whizzes past
            // halfway, where and when it is halfway.
            if g.rules.bullet_speed > 0.0 && zips < ZIPS_VOICED {
                let end = s.hit.unwrap_or(s.to);
                let mid = ((s.from.0 + end.0) * 0.5, (s.from.1 + end.1) * 0.5);
                let half = (end.0 - s.from.0).hypot(end.1 - s.from.1) * 0.5 / (g.rules.bullet_speed * g.world.scale()).max(1.0);
                let (pan, gain) = ear.place(mid);
                out.push(SoundCmd::Grain { kind: GrainKind::Zip, pan, gain: 0.16 * gain * own, delay: delay + half });
                zips += 1;
                self.stats.zips += 1;
            }
        }
        // The hits, heaviest first: a stable sort keeps the order the game
        // fired them among equals.
        let mut hits: Vec<usize> = (0..shots.len()).filter(|&i| shots[i].hit.is_some()).collect();
        hits.sort_by_key(|&i| std::cmp::Reverse(shots[i].killed));
        let voiced = hits.len().min(SHOTS_VOICED);
        let gap = if voiced > 1 { (dt / voiced as f32).min(0.03) } else { 0.0 };
        for (j, &i) in hits.iter().take(voiced).enumerate() {
            let s = shots[i];
            let Some(h) = s.hit else { continue };
            let w = kill_weight(s.killed, self.full);
            self.stats.kill_hist[KILL_BINS.iter().position(|&b| s.killed <= b).unwrap_or(7)] += 1;
            self.stats.full = self.full;
            let (pan, gain) = ear.place(h);
            // The flight: the farther it struck, the later it lands (a few
            // hundredths of a second at most; the ear hears the crack and
            // the slap as two sounds, from and to). With bullets the hit is
            // a later leg of its own and lands when it lands.
            let flight = if s.fired { ((h.0 - s.from.0).hypot(h.1 - s.from.1) / ear.half.0.max(1.0) * 0.04).min(0.05) } else { 0.0 };
            let level = if s.killed > 0 { 0.3 + 0.4 * w } else { 0.12 };
            out.push(SoundCmd::Impact { weight: w, pan, gain: level * gain, delay: gap * j as f32 + 0.012 + flight, far: ear.far(h) });
            self.stats.impacts += 1;
            match w {
                w if w < 1.0 / 3.0 => self.stats.light += 1,
                w if w < 2.0 / 3.0 => self.stats.mid += 1,
                _ => self.stats.heavy += 1,
            }
        }
        self.kit_guns(g, ear, &mut out);
        // The kill crackle: a pop a walker killed, where they died.
        self.kill_rate += (killed as f32 / dt - self.kill_rate) * k;
        if killed > 0 {
            self.kill_at = (kx / killed as f32, ky / killed as f32);
        }
        let (kill_pan, kill_gain) = ear.place(self.kill_at);
        let (rate, level) = density(self.kill_rate, 1.0, 60.0, 0.2);
        out.push(SoundCmd::Texture { kind: TextureKind::Kill, rate, level: level * kill_gain, pan: kill_pan, spread: 0.25 });
        self.stats.kills_per_sec = self.kill_rate;

        // --- the mould closing in --------------------------------------
        let reach = g.rules.range * g.world.scale();
        let (mut touching, mut tx, mut ty) = (0u32, 0.0f32, 0.0f32);
        let mut danger = 0.0f32;
        // The music's danger (2026-12-02 review): aim counts only inside
        // half the gun's reach, and wherever the camera points. With the
        // pulse's danger (any target in reach, scaled by being on screen),
        // a planet sat in the fight and big-fight layers from 10-20 s on:
        // calm and building were about a tenth of it.
        let mut music_danger = 0.0f32;
        for (i, s) in g.soldiers.iter().enumerate() {
            if !s.alive {
                continue;
            }
            touching += s.touching;
            tx += s.x * s.touching as f32;
            ty += s.y * s.touching as f32;
            // Walkers on the soldier count by how many (`TOUCH_FULL`), as
            // the bite does: until 2026-11-20 one walker touching was full
            // danger, and slime brushes a squad most of a fight.
            // Since 2026-12-03 the slime on the soldier alone: with a target
            // close in its reach too, the owner's planet 1 (replayed) beat in
            // 263 of 323 s, the pulse a bed under the whole fight.
            let near = (s.touching as f32 / TOUCH_FULL).min(1.0);
            danger = danger.max(near * ear.place((s.x, s.y)).1);
            let close = s.aim.map_or(0.0, |a| (1.0 - (a.0 - s.x).hypot(a.1 - s.y) / (0.5 * reach).max(1.0)).clamp(0.0, 1.0));
            music_danger = music_danger.max(close.max((s.touching as f32 / TOUCH_FULL).min(1.0)));
            // Hurt: health lost, in chunks.
            if let (Some(hp), Some(acc), Some(wait)) = (self.hp.get_mut(i), self.hurt.get_mut(i), self.hurt_wait.get_mut(i)) {
                *acc += (*hp - s.hp).max(0.0);
                *hp = s.hp;
                *wait -= dt;
                if *acc >= HURT_EVERY && *wait <= 0.0 {
                    let (pan, gain) = ear.place((s.x, s.y));
                    out.push(SoundCmd::Grain { kind: GrainKind::Hurt, pan, gain: 0.35 * gain, delay: 0.0 });
                    self.stats.hurts += 1;
                    (*acc, *wait) = (0.0, HURT_GAP);
                }
            }
        }
        let touch_at = if touching > 0 { (tx / touching as f32, ty / touching as f32) } else { ear.centre };
        let (touch_pan, touch_gain) = ear.place(touch_at);
        // Whole walkers, as the bite (`Rules::drain`): the creep is as loud as the harm, at any mass.
        let (rate, level) = density(touching as f32, 2.0, 20.0, 0.25);
        out.push(SoundCmd::Texture { kind: TextureKind::Creep, rate, level: level * touch_gain, pan: touch_pan, spread: 0.3 });
        self.stats.touching = touching;
        self.stats.danger = danger;
        // The pulse is the squad's, so it sits in the middle. The bank
        // plays it (`SoundCmd::Pulse`), on the music's grid while loops
        // play; `beats` here counts it at the same tempo.
        if danger > PULSE_FLOOR && !hushed && g.end.is_none() {
            let d = ((danger - PULSE_FLOOR) / (1.0 - PULSE_FLOOR)).clamp(0.0, 1.0);
            let rate = PULSE_TEMPI[((d * 3.0) as usize).min(2)];
            self.beat += dt * rate / 60.0;
            if self.beat >= 1.0 {
                self.beat -= self.beat.floor();
                self.stats.beats += 1;
            }
            out.push(SoundCmd::Pulse { rate, gain: 0.12 + 0.3 * d });
        } else {
            // Ready to beat at once when the mould next comes into sight.
            self.beat = 0.999;
            out.push(SoundCmd::Pulse { rate: 0.0, gain: 0.0 });
        }

        // --- soldiers fallen and bought --------------------------------
        for (i, s) in g.soldiers.iter().enumerate() {
            if i >= self.alive.len() {
                self.alive.push(s.alive);
                self.hp.push(s.hp);
                self.hurt.push(0.0);
                self.hurt_wait.push(0.0);
                let (pan, gain) = ear.place((s.x, s.y));
                out.push(SoundCmd::Grain { kind: GrainKind::Thunk, pan, gain: 0.5 * gain, delay: 0.0 });
                self.stats.bought += 1;
                continue;
            }
            if self.alive[i] && !s.alive {
                let (pan, _) = ear.place((s.x, s.y));
                out.push(SoundCmd::Alert { kind: AlertKind::Fallen, weight: 1.0, pan });
                self.stats.fallen += 1;
            }
            self.alive[i] = s.alive;
        }

        // --- the economy -----------------------------------------------
        let stolen = (g.stolen - self.stolen).max(0.0);
        self.stolen = g.stolen;
        self.steal_rate += (stolen / dt - self.steal_rate) * k;
        // Alerts that tell the player where to look keep most of their level
        // off screen (design review of #96): the larder robbed, a crystal
        // dry. A soldier falling and the core are at full level already.
        let (larder_pan, larder_gain) = ear.place(g.larder);
        let larder_gain = larder_gain.max(ALERT_FLOOR);
        let (rate, level) = density(self.steal_rate, 0.6, 30.0, 0.2);
        out.push(SoundCmd::Texture { kind: TextureKind::Feed, rate, level: level * larder_gain, pan: larder_pan, spread: 0.15 });
        self.stats.stolen_per_sec = self.steal_rate;
        // Food banked made a chime (gathered to one every 2.5 s) until
        // 2026-11-28, when the owner cut it: "fully drop the collecting food
        // sound". With a pump it rang all planet, and with the guns it was
        // most of what he heard. The bank's own pulse on the larder (draw.rs)
        // still shows food coming in. `banked` stays counted (0) so the
        // headless `heard:` line keeps its shape.
        self.harvested = g.harvested;
        if g.walls > self.walls {
            out.push(SoundCmd::Grain { kind: GrainKind::Thunk, pan: 0.0, gain: 0.45, delay: 0.0 });
            out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: 90.0, secs: 0.15, pan: 0.0, spread: 0.3, gain: 0.25 });
            self.stats.walls += g.walls - self.walls;
        }
        self.walls = g.walls;
        self.chew(g, ear, dt, &mut out);
        self.base(g, ear, dt, stolen, &mut out);
        for (i, (c, charge)) in g.world.crystals().into_iter().enumerate() {
            if i < self.dry.len() && !self.dry[i] && charge <= 0.0 {
                let (pan, gain) = ear.place(c);
                out.push(SoundCmd::Grain { kind: GrainKind::Knock, pan, gain: 0.4 * gain.max(ALERT_FLOOR), delay: 0.0 });
                self.stats.dry += 1;
                self.dry[i] = true;
            }
        }
        if g.core_down.is_some() && !self.core_down {
            let (pan, _) = ear.place(g.core);
            out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: 0.8, delay: 0.0 });
            out.push(SoundCmd::Cue { kind: Cue::Core, weight: 2.0 / 3.0 });
            self.stats.cores += 1;
        }
        self.core_down = g.core_down.is_some();
        self.coins(g, ear, dt, &mut out);
        if let (Some(end), false) = (g.end, self.ended) {
            self.stats.endings += 1;
            // A stinger on the music's chord and beat, or the old bells
            // with no loops heard (`Cue`).
            out.push(match end {
                End::MouldWiped(_) => SoundCmd::Cue { kind: Cue::Won, weight: 1.0 },
                End::Cap(share) => SoundCmd::Cue { kind: Cue::Won, weight: share.clamp(0.0, 1.0) },
                End::SquadWiped(_) | End::Overrun(_) => SoundCmd::Cue { kind: Cue::Lost, weight: 1.0 },
            });
            // A lost planet: under the falling bells the slime rises
            // (sound pass two).
            if matches!(end, End::SquadWiped(_) | End::Overrun(_)) {
                let (pan, _) = ear.place(g.core);
                out.push(SoundCmd::Grain { kind: GrainKind::Swell, pan: pan * 0.5, gain: 0.5, delay: 0.2 });
            }
        }
        self.ended = g.end.is_some();
        // The score: how hot the fight is. Until 2026-11-28 this was the
        // pulse's danger alone (the slime near or on the squad) and a little
        // for a slime grown past its start; the owner, on the music loops:
        // "Fight music should also scale to the intensity of the fight", so
        // the kills a second (log, `FIGHT_KILLS` full) and the slime on the
        // soldiers (`TOUCH_FULL` twice over, full) add to it. Danger alone
        // reaches the middle (building to fight), a real fight the top.
        let grown = ((g.mould as f32 / self.mould0 - 1.0) * 0.25).clamp(0.0, 0.3);
        let kills = ((1.0 + self.kill_rate).ln() / (1.0 + FIGHT_KILLS).ln()).min(1.0);
        let harm = (touching as f32 / (2.0 * TOUCH_FULL)).min(1.0);
        let heat = 0.5 * music_danger + 0.3 * kills + 0.3 * harm + grown;
        let tension = if g.end.is_some() { 0.0 } else { heat.min(1.0) };
        self.stats.heat_sum += tension as f64;
        self.stats.heat_peak = self.stats.heat_peak.max(tension);
        self.stats.heat_n += 1;
        self.stats.heat = tension;
        out.push(SoundCmd::Score { mood: self.mood, tension, level: self.music, hushed, settle: g.end.is_some() });
        self.body(g, ear, dt, killed, &mut out);
        self.news(g, ear, &mut out);
        self.events(g, ear, &mut out);
        self.ticks = ticks;
        out
    }
}

/// The mould's voice at its fullest (a big mould). 0.18 until 2026-11-20,
/// when with the pulse it was most of the mix's energy, a 48 Hz drone
/// under everything.
const VOICE_LEVEL: f32 = 0.12;
/// The voice's share of `VOICE_LEVEL` while the slime is not attacking
/// (2026-11-29, the owner: "the slime sound needs an overhall and probably
/// quieter except maybe during attacks"). Until then the drone sat at its
/// full level all planet, 22% of a planet 2 fight's energy (`mix: voice
/// -6.5 dB`, second only to the music): a constant, the thing he asked
/// not to have (11-28: "I don't want anything that just becomes constant").
/// 0.2 was 14 dB down; an attack brought it back to full. Since the deep
/// creature (`sound::creature`, his pick B4, 2026-11-29) its own rest is
/// already about 14 dB under its attack (a slow breath, the odd far
/// groan), so this keeps only 4.4 dB more: at 0.2 the cave's suspense at
/// rest, the thing he asked to keep, would fall under the music.
const VOICE_REST: f32 = 0.6;
/// Seconds a raid's, a surge's, a mini-boss's or a wall bite's kick takes
/// to fade from the slime's attack.
const ATTACK_FADE: f32 = 6.0;
/// The voice's breaths a second at rest (one every 4 s), and its sub
/// tone's pitch, Hz.
const BREATH: f32 = 0.25;
const PITCH: f32 = 48.0;
/// The share of the body a second, net of shots, at which growth or hunger
/// is full. On fork seed 1 (every hand) the mould dies back from 5,000 to
/// about 1,500 between 15 and 35 s (9-11% a second at worst: full hunger)
/// and regrows at 1.2-1.6% a second (growth 0.6-0.8).
const FULL_CHANGE: f32 = 0.02;
/// The share of all crystals' charge eaten a second at which eating is
/// full. Measured 0.00006 (the home crystal only) to 0.00014 (spread over
/// more at 90 s); at the first guess, 0.002, the band never opened.
const FULL_EAT: f32 = 0.0002;
/// Kills a second, as a share of the body, that make the mould flinch.
const FLINCH_AT: f32 = 0.004;

impl WorldListener {
    /// **The mould's voice**: one breathing drone for the whole body, from
    /// counts the game already has (no read-back). Its level follows the
    /// log of its walkers; its natural change (the walker count's change
    /// with the walkers shot added back: births less starving) raises the
    /// pitch as it grows and sags it, slows and roughens the breath as it
    /// starves; its eating (the crystals' charge falling faster than the
    /// squad takes it) opens its noise band; gunfire that kills a share of
    /// it is a sharp inhale and a quicker breath while it settles. It sits
    /// on the mould's home (`Game::core`), half-panned, and does not fade
    /// off screen: it is the opponent, always there. Design call from the
    /// designer thread's review of #96, built under the owner's overnight
    /// rule (2026-11-12 04:48Z) for the owner to compare with K.
    fn body<W: World>(&mut self, g: &Game<W>, ear: Ear, dt: f32, killed: u32, out: &mut Vec<SoundCmd>) {
        let ticks = g.world.ticks();
        let mould = g.mould as f32;
        // Natural change, once the game's count moves (once a game second).
        if g.mould != self.body_at.1 || ticks >= self.body_at.0 + 2 * g.rules.tps as u64 {
            let secs = (ticks.saturating_sub(self.body_at.0)) as f32 / g.rules.tps.max(1) as f32;
            if secs > 0.0 {
                let shot = (self.stats.kills - self.body_at.2) as f32;
                let rate = (mould - self.body_at.1 as f32 + shot) / secs / mould.max(100.0);
                self.natural += (rate - self.natural) * (1.0 - (-secs / 4.0).exp());
            }
            self.body_at = (ticks, g.mould, self.stats.kills);
        }
        // Eating: the crystals' charge fell by more than the squad took.
        let charge: f32 = g.world.crystals().iter().map(|c| c.1).sum();
        let carried = g.soldiers.iter().map(|s| s.carry).sum::<f32>() + g.harvested;
        let squad = (carried - self.carried).max(0.0) * g.rules.charge;
        let eaten = ((self.charge - charge) - squad).max(0.0);
        let total = self.charge.max(1.0);
        (self.charge, self.carried) = (charge, carried);
        let k = 1.0 - (-dt / 2.0).exp();
        self.eat_rate += (eaten / dt / total - self.eat_rate) * k;
        // Flinch: gunfire killing a share of the body.
        self.flinch = (self.flinch - dt / 3.0).max(0.0);
        self.inhale_wait -= dt;
        let share = self.kill_rate / mould.max(100.0);
        if killed > 0 && share > FLINCH_AT && self.inhale_wait <= 0.0 && self.voice && g.end.is_none() {
            let (pan, _) = ear.place(g.core);
            out.push(SoundCmd::Grain { kind: GrainKind::Whoosh, pan: pan * 0.5, gain: (0.25 + 0.25 * (share / FLINCH_AT / 4.0).min(1.0)), delay: 0.0 });
            self.stats.inhales += 1;
            self.inhale_wait = 2.5;
            self.flinch = 1.0;
        }
        let hunger = (-self.natural / FULL_CHANGE).clamp(0.0, 1.0);
        let growth = (self.natural / FULL_CHANGE).clamp(0.0, 1.0);
        let eating = (self.eat_rate / FULL_EAT).clamp(0.0, 1.0);
        (self.stats.hunger, self.stats.growth, self.stats.eating) = (hunger, self.natural, self.eat_rate);
        let alive = g.mould > 0 && g.end.is_none();
        // **Attack**: slime biting soldiers (`TOUCH_FULL` walkers on one
        // soldier, as the pulse), a raid marching, or the kick of a raid,
        // surge, mini-boss or wall bite. Up in half a second, down in four.
        self.attack_kick = (self.attack_kick - dt / ATTACK_FADE).max(0.0);
        let bite = (self.stats.touching as f32 / TOUCH_FULL).min(1.0);
        let march = if g.raids.marching.is_empty() { 0.0 } else { 0.8 };
        let attack = bite.max(march).max(self.attack_kick);
        let k = if attack > self.attack { dt / 0.5 } else { dt / 4.0 };
        self.attack += (attack - self.attack) * k.min(1.0);
        self.stats.attack = self.attack;
        let size = ((1.0 + mould / 100.0).log10() / 51f32.log10()).clamp(0.0, 1.4);
        let level = if self.voice && alive { VOICE_LEVEL * size * (VOICE_REST + (1.0 - VOICE_REST) * self.attack) } else { 0.0 };
        let pitch = PITCH * (1.0 + 0.12 * growth - 0.22 * hunger + 0.08 * self.flinch);
        let breath = BREATH * (1.0 - 0.4 * hunger + 1.4 * self.flinch);
        let rough = (0.15 + 0.7 * hunger + 0.3 * self.flinch).min(1.0);
        let (pan, _) = ear.place(g.core);
        out.push(SoundCmd::Body { slot: 0, level, pitch, breath, rough, bright: eating, attack: self.attack, pan: pan * 0.5 });
    }
}

/// A turret's shot against one the player ordered.
const TURRET: f32 = 0.5;
/// A Line's blasts voiced as its ripple, and the gap between them, s:
/// six over about a tenth of a second, a zip of blasts, not a drum roll.
const RIPPLE_VOICED: usize = 6;
const RIPPLE_GAP: f32 = 0.018;
/// A gunshot's level on screen (`SoundCmd::Gun`). The old crack was 0.4
/// of a thinner sound.
const GUN_LEVEL: f32 = 0.38;
/// Whether a payload makes a sound of its own: every payload but the
/// plain bullet's, which the gun and the hit already voice.
fn payload_heard(c: Card) -> bool {
    !matches!(c, Card::Plain | Card::Ammo(_))
}

/// The gun cards' payloads voiced a drawn frame (`events`).
const PAYLOADS_VOICED: usize = 4;
/// Bullets heard whizzing past a drawn frame.
const ZIPS_VOICED: usize = 4;
/// A piece's least walkers, as a share of the mould at the start: 100 of
/// shape C's 25,000. The first cut was the designer's 200 of 5,000 (4%),
/// which made the Fork's 220-walker cut-off part (the panic films' ring)
/// too small to be a piece at C's density: no tear, no voice. The panic
/// films' parts that matter run 160-250 walkers (a 163-walker one killed
/// four soldiers), so the floor sits under them.
const PIECE_MIN: f32 = 0.004;
/// A group of this share of all the walkers or more is part of the body,
/// not a piece: about 2,000 of the Fork's 20,000-25,000, whose mould
/// lies in two or three parts of 8,000 apart at this grid's square.
const PIECE_SHARE: f32 = 0.1;
/// Walkers on a square for it to join a group (`pieces::blobs`' floor).
const LINK: u32 = 2;
/// A piece's approach toward a soldier, dish cells a second, at which its
/// lean is heard (the snarl) and at which it is a full charge. The lean
/// creeps at half a walker's pace (`panic_creep` 0.5 of 15 cells a second)
/// and the bolt runs at twice it (`panic` 2): 3 is well under the creep,
/// so the snarl comes as the lean starts, 1-3 s before it lands.
const TELL_AT: f32 = 3.0;
const CHARGE_AT: f32 = 20.0;
/// Seconds between one piece's snarls.
const TELL_GAP: f32 = 4.0;

/// The mould grid's square for the pieces, fine cells: one dish cell (the
/// scale), the square `World::walkers_in` asks for (a mine's trigger).
/// The first cut used twice that, the campaign's `BIN` (4 at scale 2), so
/// a mission's two askers would share the GPU readout's one packed square;
/// but two squares side by side span 8 fine cells, so a cut 6 wide (the
/// staged ring of the panic films, a crater) left the piece joined to the
/// body on that grid: the Fork's held ring round 220 walkers was never a
/// piece. At one dish cell a cut over 2 fine cells wide parts them. In a
/// mission set `WorldListener::piece_bin` to the campaign's square, or
/// the GPU world reads its grid back on every ask that differs from the
/// last (`GpuWorld::mould_grid` packs one square).
fn piece_bin<W: World>(g: &Game<W>) -> usize {
    (g.world.scale().round() as usize).max(1)
}

impl WorldListener {
    /// Flocks put up by the slime, its front or a fire (the window's
    /// wildlife, `Fauna::take_flushes`): each a clatter of wings where it
    /// rose, at the next `hear`.
    pub fn wings(&mut self, w: &[((f32, f32), u32)]) {
        self.wings.extend_from_slice(w);
        if self.wings.len() > 8 {
            let cut = self.wings.len() - 8;
            self.wings.drain(..cut);
        }
    }

    /// The kit's blasts (`Kit::bangs`, a mine or a thrown charge), called
    /// with the whole list each frame: the ones newer than the last call
    /// are heard at the next `hear`.
    pub fn bangs(&mut self, bangs: &[Bang]) {
        for b in bangs.iter().filter(|b| b.tick > self.bang_tick) {
            self.bangs.push(*b);
        }
        if let Some(t) = bangs.iter().map(|b| b.tick).max() {
            self.bang_tick = self.bang_tick.max(t);
        }
    }

    /// The Canister's gas let out (`Kit::puffs`), called with the whole
    /// list each frame like `bangs`.
    pub fn puffs(&mut self, puffs: &[Puff]) {
        for p in puffs.iter().filter(|p| p.tick > self.puff_tick) {
            self.puffs.push(*p);
        }
        if let Some(t) = puffs.iter().map(|p| p.tick).max() {
            self.puff_tick = self.puff_tick.max(t);
        }
    }

    /// **The kit's guns going off** (2026-11-24): a mortar's or hunter's
    /// shell sent (`Game::shells`, one launch a building a tick, however
    /// many shells a multicast fans out) and a sprayer's sweep
    /// (`Game::sprays`). Until then a shell was heard only where it landed,
    /// as a plain turret's crack, and a sweep not at all. Set under the
    /// squad's guns as every turret is (`TURRET`); the sweep's level is
    /// its six small strikes' (`blow` of their radius) and no more.
    fn kit_guns<W: World>(&mut self, g: &Game<W>, ear: Ear, out: &mut Vec<SoundCmd>) {
        let mut sent: Vec<(usize, u64)> = Vec::new();
        for sh in g.shells.iter().filter(|sh| sh.fired > self.shell_tick) {
            if sent.contains(&(sh.mortar, sh.fired)) {
                continue;
            }
            sent.push((sh.mortar, sh.fired));
            let voice = match g.buildings.get(sh.mortar).map(|b| b.kind) {
                Some(Kind::Hunter) => GunVoice::Hunter,
                _ => GunVoice::Mortar,
            };
            let (pan, gain) = ear.place(sh.from);
            out.push(SoundCmd::Gun { voice, pan, gain: GUN_LEVEL * TURRET * gain, delay: 0.0, far: ear.far(sh.from) });
            // The mortar's shell whistles over on its way down, the last
            // third of its flight (the hunter's is too quick to hear).
            if voice == GunVoice::Mortar {
                let secs = sh.lands.saturating_sub(sh.fired) as f32 / g.rules.tps.max(1) as f32;
                let (pan, gain) = ear.place(sh.to);
                out.push(SoundCmd::Grain { kind: GrainKind::Zip, pan, gain: 0.12 * gain, delay: (secs - 0.12).max(0.0) });
            }
            self.stats.launches += 1;
        }
        self.shell_tick = g.shells.iter().map(|sh| sh.fired).max().unwrap_or(0).max(self.shell_tick);
        let plain = g.rules.build.sprayer_plain;
        for sp in g.sprays.iter().filter(|sp| sp.fired > self.spray_tick) {
            let (pan, gain) = ear.place(sp.from);
            let size = blow(plain * (sp.spots.len() as f32).sqrt());
            out.push(SoundCmd::Gun { voice: GunVoice::Sprayer, pan, gain: GUN_LEVEL * TURRET * (0.5 + 0.5 * size) * gain, delay: 0.0, far: ear.far(sp.from) });
            // The jet across its arc: a patter of drips from the first
            // spot to the last.
            if let (Some(a), Some(b)) = (sp.spots.first(), sp.spots.last()) {
                let mid = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
                let (pan, gain) = ear.place(mid);
                out.push(SoundCmd::Burst { kind: GrainKind::Drip, rate: 40.0, secs: 0.3, pan, spread: (ear.place(*b).0 - ear.place(*a).0).abs() * 0.5, gain: 0.18 * size * gain });
            }
            self.stats.sweeps += 1;
        }
        self.spray_tick = g.sprays.iter().map(|sp| sp.fired).max().unwrap_or(0).max(self.spray_tick);
    }

    /// The rounds' pops (`Rounds::pops`, the gun cards' payloads going
    /// off), called with the whole list each frame like `bangs`: the ones
    /// past the last call are heard at the next `hear`. A shorter list is a
    /// new round's.
    /// `gone`: pops dropped from the list's front (`Rounds::pops_gone`),
    /// so `pops[0]` is the round's pop number `gone`.
    pub fn pops(&mut self, pops: &[Pop], gone: u64) {
        let made = gone + pops.len() as u64;
        if made < self.pops_seen {
            self.pops_seen = 0;
        }
        let from = self.pops_seen.saturating_sub(gone).min(pops.len() as u64) as usize;
        self.pops_new.extend(pops[from..].iter().copied().filter(|p| payload_heard(p.payload)));
        self.pops_seen = made;
    }

    /// **Sound pass two** (2026-11-20): what made no sound before. A gun
    /// card's payload going off, in its own voice and no bigger than what
    /// it did (a blast's and a bomb's weight is the walkers they killed);
    /// a raid or a surge starting, the slime gathering itself; a mini-boss
    /// forming, and breaking; a building set down, and lost.
    fn events<W: World>(&mut self, g: &Game<W>, ear: Ear, out: &mut Vec<SoundCmd>) {
        let sc = g.world.scale().max(1.0);
        // Payloads: the heaviest few a frame; the rest are in the kill
        // pops already.
        let mut pops = std::mem::take(&mut self.pops_new);
        pops.sort_by_key(|p| std::cmp::Reverse(p.killed));
        for (j, p) in pops.iter().take(PAYLOADS_VOICED).enumerate() {
            let at = (p.burst.at.0 * sc, p.burst.at.1 * sc);
            let (pan, gain) = ear.place(at);
            let far = ear.far(at);
            let delay = 0.02 * j as f32;
            let w = kill_weight(p.killed as u32, self.full);
            // A bigger disc is a bigger sound, up to the kit blast's.
            let size = (p.burst.r / 6.0).clamp(0.4, 1.0);
            let g1 = gain * size;
            match p.payload {
                Card::Blast | Card::Bomb => {
                    let bomb = p.payload == Card::Bomb;
                    out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: (0.35 + 0.35 * w) * g1 * if bomb { 1.2 } else { 1.0 }, delay });
                    out.push(SoundCmd::Impact { weight: w.max(0.3), pan, gain: (0.25 + 0.3 * w) * g1, delay: delay + 0.015, far });
                    out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: if bomb { 140.0 } else { 90.0 }, secs: if bomb { 0.35 } else { 0.2 }, pan, spread: 0.3, gain: 0.22 * g1 });
                }
                Card::Gas => out.push(SoundCmd::Grain { kind: GrainKind::Hiss, pan, gain: 0.45 * g1, delay }),
                Card::Germ | Card::Detonate => {
                    out.push(SoundCmd::Burst { kind: GrainKind::Pop, rate: 45.0, secs: 0.35, pan, spread: 0.2, gain: 0.4 * g1 });
                    if p.killed > 0 {
                        out.push(SoundCmd::Impact { weight: w, pan, gain: (0.2 + 0.3 * w) * g1, delay, far });
                    }
                }
                Card::Flare | Card::Torch => {
                    out.push(SoundCmd::Grain { kind: GrainKind::Whoosh, pan, gain: 0.45 * g1, delay });
                    out.push(SoundCmd::Burst { kind: GrainKind::Sizzle, rate: 70.0, secs: 0.5, pan, spread: 0.2, gain: 0.35 * g1 });
                }
                Card::Shatter => {
                    out.push(SoundCmd::Grain { kind: GrainKind::Knock, pan, gain: 0.3 * g1, delay });
                    out.push(SoundCmd::Burst { kind: GrainKind::Crackle, rate: 25.0 + 2.0 * p.killed.min(60) as f32, secs: 0.25, pan, spread: 0.2, gain: 0.25 * g1 });
                }
                // The mind rounds kill nothing: a soft shimmer, rising drips.
                _ => out.push(SoundCmd::Burst { kind: GrainKind::Drip, rate: 30.0, secs: 0.25, pan, spread: 0.3, gain: 0.25 * g1 }),
            }
            self.stats.payloads += 1;
        }
        // The Dart: it kills none and leaves no pop, only a lure mark where
        // it struck (`Rounds::dart`), so until 2026-11-24 it made no sound
        // past the gun's. A thin thwip and a soft wet tock where it stuck,
        // then a few drips drawn in, as quiet as the mind rounds: the
        // newest marks, one a dart.
        let darted = g.rounds.darted;
        if darted < self.darted {
            self.darted = darted;
        }
        let new = (darted - self.darted) as usize;
        for (j, m) in g.lure_marks.iter().rev().take(new.min(PAYLOADS_VOICED)).enumerate() {
            let (pan, gain) = ear.place(m.at);
            let delay = 0.02 * j as f32;
            out.push(SoundCmd::Grain { kind: GrainKind::Zip, pan, gain: 0.15 * gain, delay });
            out.push(SoundCmd::Grain { kind: GrainKind::Squelch, pan, gain: 0.2 * gain, delay: delay + 0.05 });
            out.push(SoundCmd::Burst { kind: GrainKind::Drip, rate: 14.0, secs: 0.6, pan, spread: 0.15, gain: 0.12 * gain });
            self.stats.darts += 1;
        }
        self.darted = darted;
        let alive = g.end.is_none();
        // A raid starting: a groan where it is headed; the last stand
        // groans twice, louder, with a snarl.
        for r in g.raids.sent.iter().skip(self.raids_seen) {
            if !alive {
                break;
            }
            let (pan, gain) = ear.place(r.to);
            let gain = gain.max(ALERT_FLOOR);
            out.push(SoundCmd::Grain { kind: GrainKind::Swell, pan, gain: if r.last_stand { 0.55 } else { 0.4 } * gain, delay: 0.0 });
            if r.last_stand {
                out.push(SoundCmd::Grain { kind: GrainKind::Snarl, pan, gain: 0.45 * gain, delay: 0.9 });
            }
            self.stats.raids += 1;
            self.attack_kick = 1.0;
        }
        self.raids_seen = g.raids.sent.len();
        // The biting front lunging (12-09, in the raid timer's place): a
        // groan where it comes from, as a raid's.
        if g.front.waves.len() < self.fronts_seen {
            self.fronts_seen = 0;
        }
        for w in g.front.waves.iter().skip(self.fronts_seen) {
            if !alive {
                break;
            }
            let (pan, gain) = ear.place(w.at);
            out.push(SoundCmd::Grain { kind: GrainKind::Swell, pan, gain: 0.45 * gain.max(ALERT_FLOOR), delay: 0.0 });
            self.stats.raids += 1;
            self.attack_kick = 1.0;
        }
        self.fronts_seen = g.front.waves.len();
        // The front's held breath (12-11, the Look lane's voice cue before
        // a strike): its fired walkers gather at their hold ring about a
        // second before they lunge (a planet 2 greedy run: none holding at
        // 2:56, 3,418 at 2:57, the lunge at 2:58), so a snarl as they
        // gather, louder the more there are, and the groan above at the
        // lunge. The holders' sums carry no centre, and they hold just
        // past the nearest soldier's sight, so it sounds from the squad
        // (the middle). The muster's minute-long build has no readout on
        // the CPU yet; the view's front tell shows it.
        if let Some(gain) = g.world.front_now().and_then(|f| hold_cue(&mut self.hold_armed, f.holding)) {
            if alive {
                out.push(SoundCmd::Grain { kind: GrainKind::Snarl, pan: 0.0, gain, delay: 0.0 });
                out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: 10.0, secs: 0.8, pan: 0.0, spread: 0.6, gain: 0.5 * gain });
            }
        }
        // A surge: the whole body gathers, at its home.
        if g.surges > self.surges_seen && alive {
            let (pan, _) = ear.place(g.core);
            out.push(SoundCmd::Grain { kind: GrainKind::Swell, pan: pan * 0.5, gain: 0.45, delay: 0.0 });
            self.stats.surges += g.surges - self.surges_seen;
            self.attack_kick = 1.0;
        }
        self.surges_seen = g.surges;
        // Mini-bosses: a deep growl as one forms; a tear and a wither as
        // the squad breaks it; a fizzle as one comes to nothing.
        for b in g.bosses.live.iter().filter(|b| b.born > self.boss_born) {
            let (pan, gain) = ear.place(b.at);
            out.push(SoundCmd::Grain { kind: GrainKind::Swell, pan, gain: 0.45 * gain.max(ALERT_FLOOR), delay: 0.0 });
            out.push(SoundCmd::Grain { kind: GrainKind::Snarl, pan, gain: 0.4 * gain.max(ALERT_FLOOR), delay: 0.6 });
            self.attack_kick = 1.0;
            self.stats.bosses += 1;
        }
        self.boss_born = g.bosses.live.iter().map(|b| b.born).max().unwrap_or(0).max(self.boss_born);
        for (b, end, _) in g.bosses.ended.iter().skip(self.boss_ended) {
            let (pan, gain) = ear.place(b.centre);
            match end {
                BossEnd::Broken => {
                    out.push(SoundCmd::Grain { kind: GrainKind::Tear, pan, gain: 0.5 * gain.max(0.5), delay: 0.0 });
                    out.push(SoundCmd::Burst { kind: GrainKind::Wilt, rate: 70.0, secs: 0.5, pan, spread: 0.2, gain: 0.25 * gain.max(0.5) });
                    self.stats.broken += 1;
                }
                BossEnd::Fizzled | BossEnd::Spent => out.push(SoundCmd::Burst { kind: GrainKind::Wilt, rate: 40.0, secs: 0.4, pan, spread: 0.2, gain: 0.15 * gain }),
            }
        }
        self.boss_ended = g.bosses.ended.len();
        // Buildings: set down (a clank and a thunk), and lost (a crunch).
        for (i, b) in g.buildings.iter().enumerate() {
            let (pan, gain) = ear.place(b.at);
            match self.buildings.get(i).copied() {
                None => {
                    if b.alive {
                        out.push(SoundCmd::Grain { kind: GrainKind::Clank, pan, gain: 0.35 * gain, delay: 0.0 });
                        out.push(SoundCmd::Grain { kind: GrainKind::Thunk, pan, gain: 0.3 * gain, delay: 0.03 });
                        self.stats.built += 1;
                    }
                    self.buildings.push(b.alive);
                }
                Some(was) => {
                    if was && !b.alive {
                        let gain = gain.max(ALERT_FLOOR);
                        out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: 0.45 * gain, delay: 0.0 });
                        out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: 110.0, secs: 0.3, pan, spread: 0.3, gain: 0.25 * gain });
                        out.push(SoundCmd::Grain { kind: GrainKind::Clank, pan, gain: 0.2 * gain, delay: 0.05 });
                        self.stats.lost += 1;
                    }
                    self.buildings[i] = b.alive;
                }
            }
        }
        self.buildings.truncate(g.buildings.len());
    }

    /// **What the cloud plan's C7 added** (2026-11-14): sirens, the kit's
    /// blasts and the mould's cut-off pieces (`pieces`), each from a count
    /// the game already has.
    fn news<W: World>(&mut self, g: &Game<W>, ear: Ear, out: &mut Vec<SoundCmd>) {
        // A siren's call: the wail where the siren that called stands.
        if g.sirens > self.sirens {
            let at = g.buildings.iter().find(|b| b.alive && b.working && matches!(b.kind, Kind::Siren)).map_or(g.larder, |b| b.at);
            let (pan, _) = ear.place(at);
            out.push(SoundCmd::Alert { kind: AlertKind::Siren, weight: 1.0, pan });
            self.stats.sirens += g.sirens - self.sirens;
        }
        self.sirens = g.sirens;
        // The kit's blasts, each device in its own voice (2026-11-24):
        // the Grenade a low thud, an impact weighted by its kills and its
        // debris (the kit's biggest blow, against which the rest are
        // weighed, `blow`); a Mine the same blow after the click of its
        // trigger, with more dirt (it goes off under them); a Line's
        // blasts are one ripple running along it.
        let bangs = std::mem::take(&mut self.bangs);
        let sc = g.world.scale().max(1.0);
        let mut line: Vec<Bang> = Vec::new();
        for b in bangs {
            if b.tool == 2 {
                line.push(b);
                continue;
            }
            let (pan, gain) = ear.place(b.at);
            let gain = gain.max(0.5) * blow(b.r / sc);
            let w = kill_weight(b.killed as u32, self.full);
            let far = ear.far(b.at);
            let (wait, dirt) = if b.tool == 1 {
                out.push(SoundCmd::Grain { kind: GrainKind::Tick, pan, gain: 0.4 * gain, delay: 0.0 });
                out.push(SoundCmd::Grain { kind: GrainKind::Knock, pan, gain: 0.25 * gain, delay: 0.03 });
                (0.09, 0.45)
            } else {
                (0.0, 0.25)
            };
            out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan, gain: 0.8 * gain, delay: wait });
            out.push(SoundCmd::Impact { weight: w.max(0.5), pan, gain: (0.4 + 0.3 * w) * gain, delay: wait + 0.02, far });
            out.push(SoundCmd::Burst { kind: GrainKind::Grit, rate: 120.0, secs: dirt, pan, spread: 0.3, gain: 0.3 * gain });
            self.stats.blasts += 1;
        }
        // A Line: its blasts go off at once along it (`KitRules::cord_every`
        // apart); heard as a ripple from one end to the other, a small
        // thud a blast (`blow` of its own radius, 2.5 against the
        // Grenade's 6), at most `RIPPLE_VOICED` of them, a crackle under
        // the whole length, and one impact for the line's kills. Until
        // then each blast was a full Grenade's thud: a 24-cell line was
        // 13 of them at once.
        let mut ticks: Vec<u64> = line.iter().map(|b| b.tick).collect();
        ticks.dedup();
        for t in ticks {
            let one: Vec<&Bang> = line.iter().filter(|b| b.tick == t).collect();
            let n = one.len();
            let killed: usize = one.iter().map(|b| b.killed).sum();
            let (a, z) = (one[0].at, one[n - 1].at);
            let mid = ((a.0 + z.0) * 0.5, (a.1 + z.1) * 0.5);
            let (pan, gain) = ear.place(mid);
            let gain = gain.max(0.5);
            let size = blow(one[0].r / sc);
            let voiced = n.min(RIPPLE_VOICED);
            for j in 0..voiced {
                let b = one[if voiced > 1 { j * (n - 1) / (voiced - 1) } else { 0 }];
                let (p, _) = ear.place(b.at);
                out.push(SoundCmd::Grain { kind: GrainKind::Thud, pan: p, gain: 0.8 * size * gain, delay: RIPPLE_GAP * j as f32 });
            }
            let secs = RIPPLE_GAP * voiced as f32 + 0.15;
            let spread = (ear.place(z).0 - ear.place(a).0).abs() * 0.5;
            out.push(SoundCmd::Burst { kind: GrainKind::Crackle, rate: 60.0, secs, pan, spread, gain: 0.3 * gain });
            let w = kill_weight(killed as u32, self.full);
            out.push(SoundCmd::Impact { weight: w.max(0.3), pan, gain: (0.3 + 0.3 * w) * gain, delay: 0.02, far: ear.far(mid) });
            self.stats.blasts += n as u32;
            self.stats.ripples += 1;
        }
        // The Canister: a pin's clink and a long hiss as it lets its gas
        // out; each later puff of its cards a short soft one. It kills
        // nothing, so it is a hiss and no thud.
        for p in std::mem::take(&mut self.puffs) {
            let (pan, gain) = ear.place(p.at);
            if p.first {
                out.push(SoundCmd::Grain { kind: GrainKind::Clank, pan, gain: 0.2 * gain, delay: 0.0 });
                out.push(SoundCmd::Grain { kind: GrainKind::Hiss, pan, gain: 0.5 * gain, delay: 0.05 });
                out.push(SoundCmd::Burst { kind: GrainKind::Hiss, rate: 3.0, secs: 1.2, pan, spread: 0.3, gain: 0.25 * gain });
            } else {
                out.push(SoundCmd::Grain { kind: GrainKind::Hiss, pan, gain: 0.25 * gain, delay: 0.0 });
            }
            self.stats.puffs += 1;
        }
        // The pieces, from the mould grid, and only when it is new: the
        // GPU world's is summed once a game second (`GRID_EVERY`), and a
        // piece's rates over a frame of an old grid would read 0 then jump.
        // Between grids the last voices and texture are held.
        if g.end.is_some() {
            self.held.clear();
            for slot in 1..4 {
                out.push(SoundCmd::Body { slot, level: 0.0, pitch: PITCH * 1.5, breath: BREATH * 2.0, rough: 0.3, bright: 0.0, attack: 0.0, pan: 0.0 });
            }
            return;
        }
        let ticks = g.world.ticks();
        let bin = self.piece_bin.max(1);
        if bin != self.pieces_bin {
            self.pieces = Pieces::new(bin, g.world.scale());
            self.pieces_bin = bin;
            self.last_grid.clear();
        }
        // Asked at most four times a game second: the CPU world sums its
        // grid on each ask (a pass over every fine cell) and the GPU
        // world's copies a packed one, so asking every drawn frame cost
        // 15-18 us a frame on llvmpipe against the listener's 3 us before.
        let every = (g.rules.tps as u64 / 4).max(1);
        let grid = if ticks >= self.ask_tick + every {
            self.ask_tick = ticks;
            g.world.mould_grid(bin)
        } else {
            None
        };
        let Some(grid) = grid.filter(|grid| *grid != self.last_grid) else {
            out.extend_from_slice(&self.held);
            return;
        };
        let secs = (ticks - self.piece_tick) as f32 / g.rules.tps.max(1) as f32;
        self.piece_tick = ticks;
        let held_from = out.len();
        let cols = g.world.size().0.div_ceil(bin);
        let min = ((g.start_mould as f32 * PIECE_MIN) as u32).max(20);
        let soldiers: Vec<(f32, f32)> = g.soldiers.iter().filter(|s| s.alive).map(|s| (s.x, s.y)).collect();
        let ev = self.pieces.update(&blobs(&grid, cols, bin, LINK), min, PIECE_SHARE, secs, &soldiers);
        for at in &ev.torn {
            let (pan, gain) = ear.place(*at);
            out.push(SoundCmd::Grain { kind: GrainKind::Tear, pan, gain: 0.5 * gain.max(0.5), delay: 0.0 });
            self.stats.torn += 1;
        }
        // A scared piece's charge: it breaks up running at a soldier.
        for at in &ev.scattered {
            let (pan, gain) = ear.place(*at);
            out.push(SoundCmd::Grain { kind: GrainKind::Snarl, pan, gain: 0.5 * gain.max(0.6), delay: 0.0 });
            self.stats.tells += 1;
            self.stats.charges += 1;
        }
        for &(at, rejoined) in &ev.gone {
            let (pan, gain) = ear.place(at);
            if rejoined {
                out.push(SoundCmd::Grain { kind: GrainKind::Squelch, pan, gain: 0.5 * gain.max(0.5), delay: 0.0 });
                out.push(SoundCmd::Grain { kind: GrainKind::Squelch, pan, gain: 0.35 * gain.max(0.5), delay: 0.08 });
                self.stats.rejoined += 1;
            } else {
                out.push(SoundCmd::Burst { kind: GrainKind::Wilt, rate: 60.0, secs: 0.4, pan, spread: 0.1, gain: 0.25 * gain.max(0.5) });
                self.stats.withered += 1;
            }
        }
        // Withering: the walkers the pieces lose a second (shots into a
        // piece count here too; the kill crackle already marks those).
        let sc = g.world.scale().max(1.0);
        let (mut lost, mut lx, mut ly) = (0.0f32, 0.0f32, 0.0f32);
        let mut voiced = [false; 4];
        for p in self.pieces.pieces.iter_mut().filter(|p| p.heard()) {
            lost += p.losing;
            lx += p.at.0 * p.losing;
            ly += p.at.1 * p.losing;
            // The tell: a piece leaning at a soldier snarls as it starts.
            let approach = p.approach / sc;
            if approach > TELL_AT && p.since_tell > TELL_GAP {
                let (pan, gain) = ear.place(p.at);
                out.push(SoundCmd::Grain { kind: GrainKind::Snarl, pan, gain: 0.45 * gain.max(0.6), delay: 0.0 });
                p.since_tell = 0.0;
                self.stats.tells += 1;
            }
            if p.slot == 0 || !self.voice {
                continue;
            }
            voiced[p.slot as usize] = true;
            // Its own voice: fainter and higher than the body's, strained
            // as it withers, quick and rising as it charges.
            let charge = (approach / CHARGE_AT).clamp(0.0, 1.0);
            let wither = (-p.change / 0.05).clamp(0.0, 1.0);
            let level = 0.6 * VOICE_LEVEL * ((1.0 + p.walkers as f32 / 100.0).log10() / 51f32.log10()).clamp(0.0, 1.4) * (1.0 + 0.6 * charge);
            let pitch = PITCH * (1.5 + 0.12 * p.slot as f32) * (1.0 - 0.15 * wither + 0.5 * charge);
            let breath = BREATH * 2.0 * (1.0 - 0.3 * wither + 3.0 * charge);
            let rough = (0.25 + 0.65 * wither + 0.3 * charge).min(1.0);
            let (pan, _) = ear.place(p.at);
            out.push(SoundCmd::Body { slot: p.slot, level, pitch, breath, rough, bright: 0.0, attack: charge.max(self.attack), pan });
        }
        for (slot, v) in voiced.iter().enumerate().skip(1) {
            if !v {
                out.push(SoundCmd::Body { slot: slot as u8, level: 0.0, pitch: PITCH * 1.5, breath: BREATH * 2.0, rough: 0.3, bright: 0.0, attack: 0.0, pan: 0.0 });
            }
        }
        let at = if lost > 0.0 { (lx / lost, ly / lost) } else { ear.centre };
        let (pan, gain) = ear.place(at);
        let (rate, level) = density(lost, 1.0, 40.0, 0.18);
        out.push(SoundCmd::Texture { kind: TextureKind::Wither, rate, level: level * gain.max(0.5), pan, spread: 0.2 });
        self.stats.pieces = self.pieces.pieces.iter().filter(|p| p.heard()).count() as u32;
        self.stats.withering = lost;
        self.held = out[held_from..].iter().filter(|c| matches!(c, SoundCmd::Body { .. } | SoundCmd::Texture { .. })).copied().collect();
        self.last_grid = grid;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::larder_world::{race_world, Cmd, Order, Rules};

    fn kill_weight_ref(killed: u32) -> f32 {
        kill_weight(killed, FULL_KILL)
    }

    #[test]
    fn a_denser_world_needs_more_kills_for_a_full_shot() {
        let g = small(1);
        let base = full_kill(&g);
        let mut dense = small(1);
        dense.start_mould *= 10;
        let ratio = full_kill(&dense) / base;
        assert!((ratio - 10f32.powf(DENSITY_LAW)).abs() < 1e-3, "{base} vs {}", full_kill(&dense));
    }

    fn small(seed: u64) -> Game<crate::mould::big::BigDish> {
        Game::new(race_world(seed, 1, 1_000), Rules::default(), seed)
    }

    fn whole(g: &Game<crate::mould::big::BigDish>) -> Ear {
        let (w, h) = g.world.size();
        Ear { centre: (w as f32 / 2.0, h as f32 / 2.0), half: (w as f32 / 2.0, h as f32 / 2.0) }
    }

    #[test]
    fn a_heavier_kill_weighs_more_and_a_full_vein_is_full() {
        assert_eq!(kill_weight_ref(0), 0.0);
        assert!(kill_weight_ref(1) > 0.1 && kill_weight_ref(1) < kill_weight_ref(8));
        assert!(kill_weight_ref(37) > 0.6 && kill_weight_ref(37) < 0.75, "the rush's median shot sits in the upper middle");
        assert!(kill_weight_ref(8) < kill_weight_ref(20));
        assert_eq!(kill_weight_ref(FULL_KILL as u32), 1.0);
        assert_eq!(kill_weight_ref(500), 1.0);
    }

    #[test]
    fn the_ear_pans_on_screen_and_fades_off_it() {
        let ear = Ear { centre: (100.0, 100.0), half: (50.0, 30.0) };
        assert_eq!(ear.place((100.0, 100.0)), (0.0, 1.0));
        assert_eq!(ear.place((150.0, 129.0)), (1.0, 1.0));
        assert_eq!(ear.place((50.0, 100.0)).0, -1.0);
        let (_, one) = ear.place((200.0, 100.0));
        let (_, two) = ear.place((250.0, 100.0));
        assert!((one - 1.0 / 3.0).abs() < 1e-6, "a view off: {one}");
        assert!(two < one, "farther is quieter");
    }

    /// The point of the read-only listener: a round heard every frame ends
    /// exactly where an unheard one does, and the listener did hear it.
    #[test]
    fn listening_never_changes_the_round() {
        let play = |listen: bool| {
            let mut g = small(3);
            let mut l = WorldListener::new(&g);
            for k in 0..g.soldiers.len() {
                g.apply(Cmd::Order(k, Order::Attack));
            }
            for _ in 0..(60 * g.rules.tps) {
                g.step();
                if listen {
                    l.shots(&g.last_shots);
                    l.hear(&g, whole(&g), 1.0 / 15.0, false);
                }
                if g.end.is_some() {
                    break;
                }
            }
            (g.world.hash(), g.shots, g.killed, l.stats)
        };
        let (heard, shots, killed, stats) = play(true);
        let (unheard, _, _, _) = play(false);
        assert_eq!(heard, unheard);
        // The positive controls: shots were fired and heard, and the
        // listener counted every one the game counted.
        assert!(shots > 0 && killed > 0, "shots {shots} killed {killed}");
        assert_eq!(stats.shots, shots as u64, "{stats:?}");
        assert_eq!(stats.kills, killed as u64, "{stats:?}");
        assert!(stats.impacts > 0 && stats.beats > 0, "{stats:?}");
    }

    /// The voice is quiet at rest and comes up when the slime attacks (a
    /// surge here), then falls back as the kick fades.
    #[test]
    fn the_voice_rises_in_an_attack() {
        let body = |cmds: &[SoundCmd]| cmds.iter().find_map(|c| if let SoundCmd::Body { level, attack, .. } = c { Some((*level, *attack)) } else { None }).unwrap();
        let g0 = small(2);
        let mut l = WorldListener::new(&g0);
        let ear = whole(&g0);
        let mut rest = (0.0, 0.0);
        for _ in 0..60 {
            rest = body(&l.hear(&g0, ear, 1.0 / 60.0, false));
        }
        let mut g = small(2);
        g.surges += 1;
        let mut hot = (0.0, 0.0);
        for _ in 0..90 {
            hot = body(&l.hear(&g, ear, 1.0 / 60.0, false));
        }
        // The level rises by `1 / VOICE_REST`; the creature's own attack
        // (its growl, roar and snarls) does the rest.
        assert!(hot.0 > rest.0 * 1.4, "an attack brings the voice up: {rest:?} -> {hot:?}");
        assert!(rest.1 < 0.2 && hot.1 > 0.5, "and tells the creature it attacks: {rest:?} -> {hot:?}");
        for _ in 0..(60 * 20) {
            body(&l.hear(&g, ear, 1.0 / 60.0, false));
        }
        let after = body(&l.hear(&g, ear, 1.0 / 60.0, false));
        assert!(after.0 < hot.0 * 0.8 && after.1 < hot.1 * 0.5, "and it settles after: {hot:?} -> {after:?}");
    }

    /// The mould's voice is there while the mould lives (quietly, at
    /// `VOICE_REST`, while it is not attacking), follows its size, and K
    /// (`voice = false`) silences it and nothing else.
    #[test]
    fn the_mould_has_a_voice_and_k_turns_it_off() {
        let body = |cmds: &[SoundCmd]| cmds.iter().find_map(|c| if let SoundCmd::Body { level, .. } = c { Some(*level) } else { None }).unwrap();
        let mut g = small(2);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let on = body(&l.hear(&g, ear, 1.0 / 60.0, false));
        assert!(on > 0.05 * VOICE_REST, "a live mould is heard: {on}");
        l.voice = false;
        assert_eq!(body(&l.hear(&g, ear, 1.0 / 60.0, false)), 0.0);
        l.voice = true;
        g.mould = 50;
        let small_body = body(&l.hear(&g, ear, 1.0 / 60.0, false));
        assert!(small_body < on * 0.5, "a small mould is quieter: {small_body} vs {on}");
    }

    /// Cloud plan C7: a fired bullet in flight whizzes past halfway, later
    /// than its crack; a turret's sits under a soldier's.
    #[test]
    fn a_bullet_in_flight_zips_after_its_crack() {
        let g = small(1);
        assert!(g.rules.bullet_speed > 0.0);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let shot = Shot { from: (10.0, 10.0), to: (90.0, 10.0), hit: Some((80.0, 10.0)), killed: 0, by: Some(0), turret: None, fired: true, cast: 0, r: 2.0 };
        let zip = |cmds: Vec<SoundCmd>| cmds.into_iter().find_map(|c| match c {
            SoundCmd::Grain { kind: GrainKind::Zip, gain, delay, .. } => Some((gain, delay)),
            _ => None,
        });
        l.shots(&[shot]);
        let (own, delay) = zip(l.hear(&g, ear, 1.0 / 60.0, false)).expect("a zip");
        let flight = 35.0 / (g.rules.bullet_speed * g.world.scale());
        assert!((delay - flight).abs() < 1e-4, "halfway at {delay} s, flight half {flight}");
        l.shots(&[Shot { by: None, ..shot }]);
        let (turret, _) = zip(l.hear(&g, ear, 1.0 / 60.0, false)).unwrap();
        assert!(turret < own, "turret {turret} vs soldier {own}");
        assert_eq!(l.stats.zips, 2);
    }

    /// A siren's call wails once per call, and a kit blast is heard once.
    /// Soldiers draining ore tick coins up the scale, and the squad
    /// emptying it rings once (2026-11-21, "make core pickup feel good").
    #[test]
    fn taking_ore_ticks_coins_and_emptying_it_rings() {
        use crate::mould::larder_world::{DropKind, StarRules};
        let star = StarRules { first: 1.0, last: 3.0, gap: 1.0, warn: 2.0, near: 0.0, teach: 0.0, ..StarRules::for_depth(1) };
        let mut g = Game::new(race_world(3, 1, 1_000), Rules { star, ..Rules::default() }, 3);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let dt = 1.0 / g.rules.tps as f32;
        let (mut coins, mut cashed, mut notes) = (0, 0, Vec::new());
        while g.time() < 40.0 && g.end.is_none() && g.starfall.cashed_n == 0 {
            g.step();
            if let Some(d) = g.starfall.live.iter().find(|d| d.down && d.kind == DropKind::Ore && d.left > 0.01).copied() {
                for s in g.soldiers.iter_mut().filter(|s| s.alive) {
                    (s.x, s.y) = d.at;
                }
            }
            for c in l.hear(&g, ear, dt, false) {
                match c {
                    SoundCmd::Alert { kind: AlertKind::Coin, weight, .. } => {
                        coins += 1;
                        notes.push(weight);
                    }
                    SoundCmd::Alert { kind: AlertKind::Cashed, .. } => cashed += 1,
                    _ => {}
                }
            }
        }
        assert_eq!(g.starfall.cashed_n, 1, "the squad emptied an ore by {}", g.time());
        let c = g.starfall.cashed[0];
        assert!(c.taken > 0.9 * star.worth, "the squad took {} of {}", c.taken, star.worth);
        assert!(coins >= 3, "{coins} coin ticks while draining");
        assert!(notes.windows(2).all(|w| w[1] >= w[0]), "the ticks climb: {notes:?}");
        assert!(notes.last().is_some_and(|&w| w > 0.5), "and run up most of the scale: {notes:?}");
        assert_eq!((cashed, l.stats.cashed), (1, 1), "emptied once, rung once");
        assert_eq!(l.stats.coins, coins);
    }

    #[test]
    fn a_siren_wails_and_a_blast_booms_once() {
        let mut g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let sirens = |c: &[SoundCmd]| c.iter().filter(|c| matches!(c, SoundCmd::Alert { kind: AlertKind::Siren, .. })).count();
        let thuds = |c: &[SoundCmd]| c.iter().filter(|c| matches!(c, SoundCmd::Grain { kind: GrainKind::Thud, .. })).count();
        assert_eq!(sirens(&l.hear(&g, ear, 1.0 / 60.0, false)), 0);
        g.sirens += 1;
        assert_eq!(sirens(&l.hear(&g, ear, 1.0 / 60.0, false)), 1);
        assert_eq!(sirens(&l.hear(&g, ear, 1.0 / 60.0, false)), 0, "once per call");
        let bang = Bang { at: (40.0, 40.0), r: 6.0, tick: 5, killed: 30, tool: 0 };
        l.bangs(&[bang]);
        assert_eq!(thuds(&l.hear(&g, ear, 1.0 / 60.0, false)), 1);
        l.bangs(&[bang]);
        assert_eq!(thuds(&l.hear(&g, ear, 1.0 / 60.0, false)), 0, "the same blast again is not new");
        assert_eq!((l.stats.sirens, l.stats.blasts), (1, 1));
    }

    #[test]
    fn a_shot_that_kills_more_sounds_heavier() {
        let g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let shot = |killed| Shot { from: (10.0, 10.0), to: (20.0, 10.0), hit: Some((18.0, 10.0)), killed, by: None, turret: None, fired: true, cast: 0, r: 2.0 };
        let impact = |cmds: Vec<SoundCmd>| {
            cmds.into_iter().find_map(|c| match c {
                SoundCmd::Impact { weight, gain, .. } => Some((weight, gain)),
                _ => None,
            })
        };
        l.shots(&[shot(1)]);
        let (w1, g1) = impact(l.hear(&g, ear, 1.0 / 60.0, false)).unwrap();
        l.shots(&[shot(25)]);
        let (w2, g2) = impact(l.hear(&g, ear, 1.0 / 60.0, false)).unwrap();
        assert!(w2 > w1 * 2.0 && g2 > g1, "1 kill {w1} {g1}, 25 kills {w2} {g2}");
        // A shot a wall stopped cracks but strikes nothing.
        l.shots(&[Shot { hit: None, killed: 0, ..shot(0) }]);
        let cmds = l.hear(&g, ear, 1.0 / 60.0, false);
        assert!(impact(cmds.clone()).is_none());
        assert!(cmds.iter().any(|c| matches!(c, SoundCmd::Gun { .. })));
    }

    #[test]
    fn a_volley_is_capped_and_the_heaviest_shots_are_the_ones_heard() {
        let g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        // Twenty guns, each at its own spot.
        let shots: Vec<Shot> = (0..20).map(|k| Shot { from: (10.0 + 2.0 * k as f32, 10.0), to: (60.0, 10.0), hit: Some((58.0, 10.0)), killed: k, by: None, turret: None, fired: true, cast: 0, r: 2.0 }).collect();
        l.shots(&shots);
        let cmds = l.hear(&g, ear, 1.0 / 60.0, false);
        let guns = cmds.iter().filter(|c| matches!(c, SoundCmd::Gun { .. })).count();
        assert_eq!(guns, SHOTS_VOICED);
        let impacts = cmds.iter().filter(|c| matches!(c, SoundCmd::Impact { .. })).count();
        assert_eq!(impacts, SHOTS_VOICED);
        let least = cmds.iter().filter_map(|c| if let SoundCmd::Impact { weight, .. } = c { Some(*weight) } else { None }).fold(1.0f32, f32::min);
        assert!(least >= kill_weight_ref(20 - SHOTS_VOICED as u32), "a light shot was voiced over a heavy one: {least}");
        assert_eq!(l.stats.kills, (0..20).sum::<u64>(), "every kill counts in the crackle");
    }

    /// A scattergun's pellets leave one gun at once: one report, however
    /// many bullets (2026-11-20; each was its own crack before). Two
    /// soldiers firing at once are two.
    #[test]
    fn one_trigger_pull_is_one_report() {
        let g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let pellet = |by: usize, dy: f32| Shot { from: (10.0 + 5.0 * by as f32, 10.0), to: (40.0, 10.0 + dy), hit: None, killed: 0, by: Some(by), turret: None, fired: true, cast: 0, r: 2.0 };
        let guns = |c: &[SoundCmd]| c.iter().filter(|c| matches!(c, SoundCmd::Gun { .. })).count();
        l.shots(&[pellet(0, -2.0), pellet(0, -1.0), pellet(0, 1.0), pellet(0, 2.0)]);
        assert_eq!(guns(&l.hear(&g, ear, 1.0 / 60.0, false)), 1);
        l.shots(&[pellet(0, 0.0), pellet(1, 0.0)]);
        assert_eq!(guns(&l.hear(&g, ear, 1.0 / 60.0, false)), 2);
        assert_eq!(l.stats.voiced, 3);
    }

    /// Each gun is heard in its own voice: the squad's gun's kind, and a
    /// turret's ring.
    #[test]
    fn a_gun_is_heard_in_its_own_voice() {
        let mut g = small(1);
        let shot = |by: Option<usize>, turret: Option<usize>| Shot { from: (10.0, 10.0), to: (40.0, 10.0), hit: None, killed: 0, by, turret, fired: true, cast: 0, r: 2.0 };
        assert_eq!(gun_voice(&g, &shot(Some(0), None)), GunVoice::Rifle, "the standard gun is a rifle");
        let q = g.soldiers[0].squad as usize;
        assert!(g.arm(q, Some(GunKind::Long.average())));
        assert_eq!(gun_voice(&g, &shot(Some(0), None)), GunVoice::Long);
        assert_eq!(gun_voice(&g, &shot(None, Some(0))), GunVoice::Turret);
        assert_eq!(gun_voice(&g, &shot(None, None)), GunVoice::Turret);
    }

    /// **The kit's own sounds** (2026-11-24): a Mine is a Grenade's blow
    /// after its trigger's click; a Line's thirteen blasts are one ripple
    /// of at most `RIPPLE_VOICED` small thuds, each well under a Grenade's;
    /// a Canister hisses and does not thud, its later puffs softer; a Dart
    /// is not the mind rounds' shimmer.
    #[test]
    fn each_device_is_heard_in_its_own_voice_scaled_to_its_blow() {
        let mut g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let sc = g.world.scale();
        let at = (40.0, 40.0);
        let count = |c: &[SoundCmd], k: GrainKind| c.iter().filter(|c| matches!(c, SoundCmd::Grain { kind, .. } if *kind == k)).count();
        let loudest = |c: &[SoundCmd], k: GrainKind| c.iter().filter_map(|c| match c { SoundCmd::Grain { kind, gain, .. } if *kind == k => Some(*gain), _ => None }).fold(0.0f32, f32::max);
        l.bangs(&[Bang { at, r: 6.0 * sc, tick: 5, killed: 30, tool: 0 }]);
        let grenade = l.hear(&g, ear, 1.0 / 60.0, false);
        assert_eq!((count(&grenade, GrainKind::Thud), count(&grenade, GrainKind::Tick)), (1, 0));
        l.bangs(&[Bang { at, r: 6.0 * sc, tick: 6, killed: 30, tool: 1 }]);
        let mine = l.hear(&g, ear, 1.0 / 60.0, false);
        assert_eq!((count(&mine, GrainKind::Thud), count(&mine, GrainKind::Tick)), (1, 1), "a mine clicks, then booms");
        assert!((loudest(&mine, GrainKind::Thud) - loudest(&grenade, GrainKind::Thud)).abs() < 1e-4, "the same blow is as loud");
        let line: Vec<Bang> = (0..13).map(|j| Bang { at: (20.0 + 4.0 * j as f32, 40.0), r: 2.5 * sc, tick: 7, killed: 2, tool: 2 }).collect();
        l.bangs(&line);
        let ripple = l.hear(&g, ear, 1.0 / 60.0, false);
        assert_eq!(count(&ripple, GrainKind::Thud), RIPPLE_VOICED);
        let (small_thud, big_thud) = (loudest(&ripple, GrainKind::Thud), loudest(&grenade, GrainKind::Thud));
        assert!(small_thud < 0.5 * big_thud, "a line's blast {small_thud} against a grenade's {big_thud}");
        assert_eq!((l.stats.blasts, l.stats.ripples), (15, 1));
        l.puffs(&[Puff { at, tick: 8, first: true }, Puff { at, tick: 9, first: false }]);
        let gas = l.hear(&g, ear, 1.0 / 60.0, false);
        assert_eq!((count(&gas, GrainKind::Hiss), count(&gas, GrainKind::Thud)), (2, 0));
        l.puffs(&[Puff { at, tick: 9, first: false }]);
        assert_eq!(count(&l.hear(&g, ear, 1.0 / 60.0, false), GrainKind::Hiss), 0, "the same puff again is not new");
        assert_eq!(l.stats.puffs, 2);
        // A Dart leaves a lure mark and no pop (`Rounds::dart`).
        g.lure_marks.push(crate::mould::larder_world::LureMark { at, until: 1_000 });
        g.rounds.darted += 1;
        assert_eq!(count(&l.hear(&g, ear, 1.0 / 60.0, false), GrainKind::Squelch), 1);
        assert_eq!(count(&l.hear(&g, ear, 1.0 / 60.0, false), GrainKind::Squelch), 0, "heard once");
        assert_eq!(l.stats.darts, 1);
    }

    /// The kit's guns: a mortar's and a hunter's shells are sent in their
    /// own voices, once a building a tick however many a multicast fans
    /// out, and land as a crump, not as a turret's crack; a sprayer's
    /// sweep is the quietest of them.
    #[test]
    fn mortars_hunters_and_sprayers_have_their_own_voices() {
        use crate::mould::larder_world::{Cmd, Shell, Spray};
        let mut g = small(1);
        g.bank = 1e9;
        let s0 = (g.soldiers[0].x, g.soldiers[0].y);
        let mut built = Vec::new();
        for kind in [Kind::Mortar, Kind::Hunter, Kind::Sprayer] {
            let site = (0..400).map(|i| (s0.0 + (i % 20) as f32 * 3.0 - 30.0, s0.1 + (i / 20) as f32 * 3.0 - 30.0)).find(|&p| g.apply(Cmd::Build(kind, p)));
            assert!(site.is_some(), "no site for a {kind:?}");
            built.push(g.buildings.len() - 1);
        }
        let (mortar, hunter, sprayer) = (built[0], built[1], built[2]);
        let shot = |turret: usize| Shot { from: (10.0, 10.0), to: (11.0, 10.0), hit: None, killed: 0, by: None, turret: Some(turret), fired: true, cast: 0, r: 3.0 * g.world.scale() };
        assert_eq!(gun_voice(&g, &shot(mortar)), GunVoice::Mortar);
        assert_eq!(gun_voice(&g, &shot(hunter)), GunVoice::Hunter);
        assert_eq!(gun_voice(&g, &shot(sprayer)), GunVoice::Sprayer);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let t = g.world.ticks() + 1;
        let shell = |k: usize, to: (f32, f32)| Shell { from: (30.0, 30.0), to, fired: t, lands: t + 60, r: 6.0, cast: 0, mortar: k };
        g.shells = vec![shell(mortar, (50.0, 50.0)), shell(mortar, (54.0, 50.0)), shell(hunter, (60.0, 40.0))];
        g.sprays = vec![Spray { from: (30.0, 30.0), spots: vec![(40.0, 30.0), (40.0, 36.0)], fired: t, cast: 0, sprayer, laid: false }];
        let cmds = l.hear(&g, ear, 1.0 / 60.0, false);
        let guns: Vec<(GunVoice, f32)> = cmds.iter().filter_map(|c| match c { SoundCmd::Gun { voice, gain, .. } => Some((*voice, *gain)), _ => None }).collect();
        let level = |v: GunVoice| guns.iter().filter(|g| g.0 == v).map(|g| g.1).collect::<Vec<_>>();
        assert_eq!((level(GunVoice::Mortar).len(), level(GunVoice::Hunter).len(), level(GunVoice::Sprayer).len()), (1, 1, 1), "{guns:?}");
        assert!(level(GunVoice::Sprayer)[0] < level(GunVoice::Mortar)[0], "a sweep under a launch");
        assert_eq!(l.stats.launches, 2);
        assert!(l.hear(&g, ear, 1.0 / 60.0, false).iter().all(|c| !matches!(c, SoundCmd::Gun { .. })), "sent once");
        // Landing: the mortar's shell as a turret's shot is a crump.
        l.shots(&[shot(mortar)]);
        let land = l.hear(&g, ear, 1.0 / 60.0, false);
        assert!(land.iter().all(|c| !matches!(c, SoundCmd::Gun { .. })) && land.iter().any(|c| matches!(c, SoundCmd::Grain { kind: GrainKind::Thud, .. })));
        assert_eq!(l.stats.landings, 1);
    }

    /// Sound pass two: a gun card's payload is heard once, in its own
    /// voice; a plain bullet's is not (the gun and the hit voice it); a
    /// raid and a surge starting groan once each.
    #[test]
    fn payloads_raids_and_surges_are_heard_once() {
        use crate::mould::larder_world::{Raid, RaidAim};
        use crate::mould::rounds::Burst;
        let mut g = small(1);
        let mut l = WorldListener::new(&g);
        let ear = whole(&g);
        let pop = |payload: Card| Pop { burst: Burst { at: (20.0, 20.0), r: 4.0, kill: true, ..Burst::default() }, throw: None, payload, tick: 3, killed: 12, flung: 0, carried: false, by: crate::mould::rounds::PopBy::Squad(0), slot: 1 };
        let has = |c: &[SoundCmd], k: GrainKind| c.iter().any(|c| matches!(c, SoundCmd::Grain { kind, .. } | SoundCmd::Burst { kind, .. } if *kind == k));
        let mut pops = vec![pop(Card::Gas)];
        l.pops(&pops, 0);
        assert!(has(&l.hear(&g, ear, 1.0 / 60.0, false), GrainKind::Hiss));
        l.pops(&pops, 0);
        assert!(!has(&l.hear(&g, ear, 1.0 / 60.0, false), GrainKind::Hiss), "the same pop again is not new");
        pops.push(pop(Card::Blast));
        pops.push(pop(Card::Plain));
        l.pops(&pops, 0);
        let cmds = l.hear(&g, ear, 1.0 / 60.0, false);
        assert!(has(&cmds, GrainKind::Thud) && has(&cmds, GrainKind::Grit));
        assert_eq!(l.stats.payloads, 2, "the plain bullet's pop is the gun's and the hit's");
        // The rounds dropped their oldest pop (`Rounds::trim_pops`): the
        // ones left are not new again, one more is.
        let mut kept = pops[1..].to_vec();
        l.pops(&kept, 1);
        assert!(l.pops_new.is_empty(), "kept pops already heard");
        kept.push(pop(Card::Gas));
        l.pops(&kept, 1);
        assert_eq!(l.pops_new.len(), 1, "only the new pop");
        g.raids.sent.push(Raid { tick: 5, aim: RaidAim::Building(0), to: (30.0, 30.0), reach: 10.0, size: 0.1, held: 100, share: 0.5, last_stand: false });
        g.surges += 1;
        let swells = |c: &[SoundCmd]| c.iter().filter(|c| matches!(c, SoundCmd::Grain { kind: GrainKind::Swell, .. })).count();
        assert_eq!(swells(&l.hear(&g, ear, 1.0 / 60.0, false)), 2);
        assert_eq!(swells(&l.hear(&g, ear, 1.0 / 60.0, false)), 0);
        assert_eq!((l.stats.raids, l.stats.surges), (1, 1));
    }

    #[test]
    fn the_front_snarls_once_as_its_holders_gather() {
        let mut armed = true;
        // The planet 2 run's seconds: none, the gather, the lunge, the
        // stragglers, the ring empty, a Sprawler thread's few.
        let heard: Vec<Option<f32>> = [0, 3418, 1405, 222, 29, 16, 3, 0, 60].iter().map(|&h| hold_cue(&mut armed, h)).collect();
        assert_eq!(heard.iter().filter(|h| h.is_some()).count(), 2, "{heard:?}");
        let (big, small) = (heard[1].unwrap(), heard[8].unwrap());
        assert!(big > small && (0.3..=0.55).contains(&big) && (0.3..=0.55).contains(&small), "{big} {small}");
        let mut quiet = true;
        assert!([0, 20, 30, 39, 25].iter().all(|&h| hold_cue(&mut quiet, h).is_none()), "a trickle under the line is quiet");
    }

    #[test]
    fn a_new_round_is_a_rebaseline_not_a_burst() {
        let mut g = small(2);
        for k in 0..g.soldiers.len() {
            g.apply(Cmd::Order(k, Order::Attack));
        }
        for _ in 0..(40 * g.rules.tps) {
            g.step();
        }
        let mut l = WorldListener::new(&g);
        let fresh = small(4);
        let cmds = l.hear(&fresh, whole(&fresh), 1.0 / 60.0, false);
        assert_eq!(l.stats.rebaselines, 1);
        assert!(!cmds.iter().any(|c| matches!(c, SoundCmd::Alert { .. } | SoundCmd::Burst { .. } | SoundCmd::Impact { .. })), "{cmds:?}");
    }
}
