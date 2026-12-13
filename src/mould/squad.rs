//! **The squad's hooks into the world** (Larder World W2a, 2026-11-11):
//! what soldiers do to the big dish and read from it each frame, as plain
//! functions on `BigDish`. They are the CPU twins of the GPU engine's
//! `shots`, `strike`, `cut`, `smell`, `units` and `harvest` passes
//! (`gpu::Engine::set_squad`), which the one-frame twin test in
//! `src/bin/mouldgpu.rs` holds to these. Plan: the roadmap report's
//! *W2 plan* (`Reports/larder-world-roadmap-2026-11-11.md`).
//!
//! **A frame**, on both sides, in this order:
//! 1. Shots. Each shot walks its line (`path`) cell by cell on the trail
//!    as the frame starts, and stops at the first cell that looks like
//!    slime (trail `slime` or more: `slime_trail`, the drawn thickness
//!    26/255), at a cell under a crater that holds a living walker
//!    (`Frame::crater`), or at the first cell off the agar (a wall or
//!    rock). The owner,
//!    2026-11-11 16:48Z: "Gun fire should hit the first slime in its
//!    path". With `Frame::sink` the blast then sinks in (`sink`): it is
//!    centred on the last cell along the line, within the sink's reach of
//!    that first one and before the agar ends, that still stops a shot.
//!    Every hit then strikes: the living walkers on cells within its
//!    radius die (`BigDish::kill`; a walker in two shots' discs counts for
//!    the first), and the trail there is cleared. Every shot reads the
//!    trail before any strike, so shots in one frame don't see each other.
//!    With the alarm field on (a mould tier, `mould::tiers`), a hit also
//!    lays `SHOT_ALARM` within twice its radius (on the GPU the `shout`
//!    pass, shots in order).
//! 2. Smell. Each soldier adds `smell` to the scent on the agar cells of
//!    its disc, so the mould grows toward the squad (M3's rule).
//! 3. The frame's ticks.
//! 4. Reads. Each unit counts the walkers on the cells within `touch` (the
//!    mould's bite) and finds the 4 x 4 block of cells with the most
//!    walkers whose centre is within `sight` (where it aims). Then, in unit
//!    order, each unit with `take` takes up to that much charge from the
//!    crystal cells within `take_r`, cell by cell (harvest).
//!
//! **Exact on both sides.** Every disc is a set of whole cells: the unit's
//! cell (its position, floored) and the cells whose offset (dx, dy) has
//! dx² + dy² at most the squared radius, floored to an integer. A shot's
//! cells are listed here and sent to the GPU. So the CPU and the GPU test
//! the same integers and agree to the bit, where float distances could
//! differ in the last place.

use super::big::{spray_picked, spray_share_q, spray_timer, BigDish, LIFE_DEAD, LIFE_SPORE};

/// Most units, shots and shot cells in one frame (the GPU's buffer sizes).
/// Units 256 since 2026-11-16 (the soldier-cap thread; 96 before, 64
/// before 11-12): soldiers, the home and up to `BuildRules::max` (110)
/// buildings share them, so at 96 a soldier past about 55 dropped out of
/// the frame silently (no bite, harvest or aim). 256 left room for 200
/// soldiers with every building; 512 since 2026-12-02, for the owner's
/// 400 (`Rules::max_squad`; 400 + the home + 110 buildings is 511; the
/// building cap was 40 until 2026-12-13).
/// `engine.wgsl`'s `Squad` arrays must match (`the_shader_holds_the_frame`).
pub const UNITS_MAX: usize = 512;
/// Shots (bullet legs) a frame, so bullets in flight (`Game::bullets`).
/// 1024 since 2026-11-16, with the 200-soldier cap: 200 riflemen fighting
/// peaked at 129 in flight (`examples/soldiercap.rs`, planet 1), and
/// buckshot's four pellets a shot would pass 256, the newest dropped.
/// 2048 since 2026-12-02, doubled with the 400-soldier cap.
pub const SHOTS_MAX: usize = 2048;
pub const PATH_MAX: usize = 16_384;
/// The side of the blocks a unit aims at, in cells.
pub const BIN: usize = 4;
/// The widest strike, in cells: the GPU clears a shot's trail over the
/// 15 x 15 box round its hit (one workgroup a shot), so the cost is the
/// shots', not the world's. Radii above it are cut to it on both sides.
pub const R_MAX: f32 = 7.0;
/// The drawn thickness that reads as slime (the graphics thread, 2026-11-11
/// 18:57Z: "on screen a cell reads as slime from about 26/255"; a test at
/// 60/255 let 98 of 120 shots fly through visible slime).
pub const SLIME_LOOK: f32 = 26.0 / 255.0;
const NONE: u32 = u32::MAX;
/// The alarm a hit lays on each agar cell within `SHOT_ALARM_R` times its
/// radius, when the alarm field is on: `examples/bigdish.rs`'s strike
/// default (`strike_alarm=50`, reaching twice the strike's radius), the
/// one the tiers were measured with (`Reports/mould-tiers-2026-11-11.md`).
pub const SHOT_ALARM: f32 = 50.0;
pub const SHOT_ALARM_R: f32 = 2.0;

/// The trail that the game curve draws at `SLIME_LOOK` (`1 - exp(-v /
/// knee)`, the GPU's `bright` with `curve` 0).
pub fn slime_trail(knee: f32) -> f32 {
    -knee * (1.0 - SLIME_LOOK).ln()
}

/// One unit for a frame, in fine cells. A radius of 0 is its own cell
/// only; `take` 0 harvests nothing and `smell` 0 lays nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct UnitIn {
    pub x: f32,
    pub y: f32,
    pub touch: f32,
    pub sight: f32,
    pub take_r: f32,
    pub take: f32,
    pub smell_r: f32,
    pub smell: f32,
    /// It sees over walls (`sees_over`): a turret (owner, 2026-11-16
    /// 19:50Z: "turrets can fire over walls, lobbed fire goes over walls,
    /// but regular guns shots do not"). The GPU reads it as `OVER` in the
    /// sight word.
    pub over: bool,
    /// It leaves the prey trail (`gpu::Settings::prey_life`; 2026-11-28,
    /// the scent thread's experiment, the switch `prey`): a soldier the
    /// mask does not hide. The GPU reads it as `PREY` in the sight
    /// word; nothing reads it while the prey field is off. No CPU twin.
    #[serde(default)]
    pub prey: bool,
}

/// One shot: its line and the radius it strikes at the first slime (at
/// most `R_MAX`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ShotIn {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub r: f32,
    /// It flies over walls (`over_wall`): a turret's shell. Rock and water
    /// still stop it. The GPU reads it as `OVER` in the cell count word.
    pub over: bool,
}

/// The flag bit `pack` sets in a unit's sight word and a shot's cell
/// count for `UnitIn::over` and `ShotIn::over` (engine.wgsl's `OVER`): a
/// squared sight radius or a path length never reaches it.
pub const OVER: u32 = 1 << 31;
/// The flag bit `pack` sets in a unit's sight word for `UnitIn::prey`
/// (engine.wgsl's `PREY`).
pub const PREY: u32 = 1 << 30;

/// Cell `i` is a built wall standing, which a turret sees and fires over
/// (`UnitIn::over`): `BigDish::wall` and not agar (a worn wall's rubble is
/// agar again, `bite_walls`). The GPU's twin is a cell with `WALL` in its
/// ground word (the `walls` pass clears it on the break). Map walls count
/// (they are walls, drawn as walls); rock and water do not.
pub fn over_wall(wall: &[bool], agar: &[bool], i: usize) -> bool {
    !agar[i] && wall.get(i).copied().unwrap_or(false)
}

/// How far up from the cell before it a scarp's face cell may stand and a
/// line still pass it (`falls`), `BigDish::elev`'s units: a fine cell, a
/// soldier's eye over the lip. A face climbs about four fine cells a fine
/// cell, so from its foot the first rise stops a line.
pub const FACE_EYE: u16 = 1024;

/// **Shots down a cliff** (the owner, 12-05 06:14Z: "Also you cannot shot
/// down a cliff that doesn't play right"). A scarp's face
/// (`BigDish::face`) is rock to walkers, soldiers and slime, and to a
/// shot or a look along a line everywhere but going down it: a face cell
/// passes when it stands no more than `FACE_EYE` over the line's height
/// so far (`top`, the land's at the last cell, `BigDish::elev`), and the
/// line's height is then the face's there. So from the top a line falls
/// down the face to the ground below; from its foot, or across rock, it
/// stops. Returns the new height, None where the line stops. The GPU's
/// twin is engine.wgsl's `falls`.
pub fn falls(face: &[bool], elev: &[u16], i: usize, top: u16) -> Option<u16> {
    (face.get(i).copied().unwrap_or(false) && elev.get(i).is_some_and(|&e| e <= top.saturating_add(FACE_EYE))).then(|| elev[i])
}

/// The face cells a shot along `cells` falls over (`falls`), from its
/// first cell (a bullet over a face mid-flight starts on one) to the
/// first cell that stops it; a built wall in `wall` it flies over
/// (`over_wall`) as if not there. Empty on a map with no faces.
pub fn face_ways(cells: &[u32], agar: &[bool], wall: &[bool], face: &[bool], elev: &[u16]) -> Vec<u32> {
    let mut ways = Vec::new();
    if face.is_empty() || elev.len() != agar.len() || cells.is_empty() {
        return ways;
    }
    let mut top = elev[cells[0] as usize];
    for &c in cells {
        let i = c as usize;
        if agar[i] {
            top = elev[i];
        } else if over_wall(wall, agar, i) {
            continue;
        } else if let Some(e) = falls(face, elev, i, top) {
            top = e;
            ways.push(c);
        } else {
            break;
        }
    }
    ways
}

#[derive(Clone, Debug, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Frame {
    pub units: Vec<UnitIn>,
    pub shots: Vec<ShotIn>,
    /// The trail that counts as slime (`slime_trail`).
    pub slime: f32,
    /// Fine steps of crater each hit lays on the agar cells of its strike
    /// disc (`BigDish::scorch_disc`'s field: the trail there is cut each
    /// fine step while it lasts, `BigParams::scorch_keep`). 0 lays none.
    /// Why (owner, 2026-11-12 04:39Z): "A group of soldiers shooting the
    /// slime should start carving out a bigger and bigger hole that doesn't
    /// refill while being shot at". A shot stops at the first cell that
    /// reads as slime, so while the craters keep the trail under that, the
    /// next shots fly on into the body and the hole deepens; once fire
    /// stops, the craters fade and the mould grows back. A walker standing
    /// in a crater still stops a shot (`shots`), so the hole never hides
    /// the mould from the squad. On the GPU the `cut` pass lays it into the
    /// damage memory (binding 47).
    pub crater: u16,
    /// How far past the first slime a shot's blast is centred, in strike
    /// radii (`sink`; 0 centres it on the first slime cell, as before).
    /// Why (owner, 2026-11-12 22:06Z): "if I keep my group of soliders in
    /// one spot and have them fire on a large group of mold it barely seems
    /// to do damage, but if I move them into the mold, they destroy it
    /// easily". A blast centred on the body's edge spends about half its
    /// disc on the open ground in front of it; a squad inside the body
    /// strikes slime all round. Asked whether to centre the blast inside the
    /// slime (23:14Z): "Yes". On the GPU the `shots` pass sinks it the same
    /// way, from `Params::shot_sink` (this squared).
    pub sink: f32,
    /// **The spray** (gun look, 2026-11-15; the owner 08:30Z: "The gun
    /// graphics need work. They should really be one of the draws of the
    /// game. They need to be really satisfying."; after Noita, where a hit
    /// throws the world's own pixels): every walker a shot kills is thrown
    /// out of the hit as a droplet instead of vanishing. It flies the longer
    /// half of `spray` fine steps, at up to `spray_speed` dish cells a fine
    /// step, slowing as it goes (`big::spray_timer`, `big::spray_pace`),
    /// straight out from the hit's middle, but turned back toward the shooter when it
    /// would fly on the way the shot went (mirrored across the shot's line),
    /// so it shows over the open ground and not inside the bright body. It
    /// lays nothing and dies where it lands (`BigDish::spray_one`): it is
    /// counted killed at the hit, so the kills are as without it. 0: none
    /// (a struck walker dies where it stands).
    pub spray: u16,
    pub spray_speed: f32,
    /// The share of a shot's kills that spray (`spray_share`, 2026-11-15:
    /// the whole-game review asked for a few walkers a hit, and a blind A/B
    /// of how many): each killed walker flies by its slot's own draw
    /// (`big::spray_picked`), the rest die where they stand. 1: all.
    pub spray_share: f32,
    /// **Seeking shots** (`rounds::Card::Seek`, step C of the gun-system
    /// review; the owner's pick 2026-11-16 19:38Z, homing in the shot
    /// trace): each shot's seek, by its index (missing or 0: a plain
    /// shot). With `SEEKS` set a seeking shot stops at a live walker on its
    /// line as well as at slime's look, sunk as any hit, so it strikes the
    /// walkers a plain shot flies through when their trail is too faint;
    /// the low bits (`CATCH`) are its catch in whole fine cells: a line that
    /// misses looks out that far either side and strikes the first cell
    /// that stops a shot or holds a walker (`caught`, `trace`). The game
    /// sets the catch on a bullet's last leg only (`Game::catches`).
    pub catch: Vec<u16>,
}

/// No units, no shots, no spray; a spray turned on throws every kill.
impl Default for Frame {
    fn default() -> Self {
        Frame { units: Vec::new(), shots: Vec::new(), slime: 0.0, crater: 0, sink: 0.0, spray: 0, spray_speed: 0.0, spray_share: 1.0, catch: Vec::new() }
    }
}

/// **A burst** (the squad toolkit, 2026-11-12): one area effect at a point,
/// what every toolkit tool and every round's payload comes down to (a
/// blast, each charge of a det cord, a mine going off, a germ, a cloud of
/// gas). Centre and radii in dish cells, times in fine steps, so a burst
/// means the same ground at any scale and any walker count: the radii are
/// space, not walkers. Agreed with the rounds thread (11-12 16:15Z), whose
/// `rounds::Burst` had these fields first.
///
/// Why one struct: each tool used to call `BigDish` directly, so none of
/// them could run on the GPU world. A burst is what a `World` applies
/// (`World::burst`), on the CPU (`burst` below) and on the GPU (the
/// engine's strike, which lays the crater too since this change).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Burst {
    pub at: (f32, f32),
    /// The kill and clear radius (0 with `kill`: a shock only).
    pub r: f32,
    pub kill: bool,
    /// **A burn** (the rounds' `Scorch` trail, owner 2026-11-14 08:41Z:
    /// "Scorch actually burn the slime caught on the line - yes"): kills
    /// within `r` as `kill` does, but its count waits for
    /// `World::burned`, once a frame, so a GPU world reads back once for a
    /// whole trail instead of once a disc. Ignored with `kill`.
    pub burn: bool,
    /// Alarm laid on the agar within `alarm_r` (0: none).
    pub alarm: f32,
    pub alarm_r: f32,
    /// Fine steps of crater within `crater_r` (0: none). A kit blast's
    /// crater (7) is wider than its kill (6).
    pub crater: u16,
    pub crater_r: f32,
    /// **A crater that lights no plants** (11-24, Direction after the
    /// balance review's planet 3 replay): a falling star's. Every other
    /// crater lights the plants out to a cell past it at
    /// `BigParams::fire_light_blast`; a star's did too, and on planet 3's
    /// jungle that fire was what burned squads with no fire card (54 of 56
    /// and 31 of 31 soldiers in two of its games): a reward shouldn't burn
    /// the squad that goes to pick it up. The crater's other effects stay.
    pub unlit: bool,
    /// Fine steps of sleep gas within `r` (0: none).
    pub gas: u16,
    /// Infects the walkers within `r`.
    pub germ: bool,
    /// **The fling** (an explosion, the gun rounds' `Bomb`, 2026-11-14):
    /// after the kill, every living walker on the ground between `r` and
    /// `fling` dish cells is thrown straight out from the centre for up to
    /// `fling_steps` fine steps (those nearest the kill furthest), and lives
    /// on where it lands (`BigDish::fling`). 0: none.
    pub fling: f32,
    pub fling_steps: u16,
    /// **A push** (the shove cards, owner 2026-11-16 05:11Z: "a gun that
    /// lets you corral and push the slime onto areas"): with a heading
    /// (radians), the fling throws every walker in its ring along that one
    /// heading, each for the whole `fling_steps`, instead of straight out
    /// from the centre: the slime there moves as a block (`BigDish::fling`).
    pub push: Option<f32>,
    /// **Gas cloud only** (the rounds' `Mist` trail, 2026-11-14): this much
    /// cloud laid on the agar within `r` (`BigDish::lay_gas`), with no gas
    /// on the walkers there now: the cloud alone puts to sleep whoever
    /// stands in it from the next step. Needs `BurstRules::gas_keep`. 0:
    /// none.
    pub cloud: f32,
    /// **Bait** (the rounds' `Bait` trail, owner 2026-11-14 09:02Z, in
    /// place of the alarm trail the default mould ignored): this much food
    /// scent added to the agar within `r` (`BigDish::lay_bait`), the same
    /// field crystals, soldiers and lures smell of, so every mould follows
    /// it while it lasts. 0: none.
    pub bait: f32,
    /// **Smother** (the rounds' `Smother` trail, owner's notes 11-14
    /// 15:06Z: "disrupt scent"): the food scent within `r` is wiped before
    /// any `bait` is added, so the mould there loses the way to its food
    /// until the scent spreads back.
    pub smother: bool,
    /// **A Mind status** (the gun cards' Mind family, 2026-11-16): the
    /// walkers within `r` take status `mind` (`big::MIND_BLIND` to
    /// `MIND_SPIN`) for `BurstRules::mind_steps` fine steps
    /// (`BigDish::mind`). 0: none.
    pub mind: u8,
    /// **A reader** (the gun cards' readers, 2026-11-16): the walkers
    /// within `r` in the state it reads (`big::READ_SLEEP`, gassed asleep;
    /// `READ_SICK`, sick) take a blow, counted with the kills
    /// (`BigDish::read_strike`), after the strike and crater. 0: none.
    pub read: u8,
    /// **A light** (the gun cards' element family, `rounds::Card::Torch`,
    /// 2026-11-17): this share of the cells with fuel within `r` catch
    /// fire at full heat (`BigDish::ignite`), with no kill of its own: the
    /// fire kills what stands in it and spreads through the plants, and
    /// living slime thick enough to be damp (`BigParams::fire_damp`) does
    /// not burn. 0: none.
    pub light: f32,
    /// **Laid fuel** (the gun cards' Tinder trail, `rounds::Card::Tinder`,
    /// 2026-11-17): open cells within `r` off the wet with fewer plants get
    /// this many, a bare one turning scrub (`BigDish::lay_fuel`), before
    /// any fire this burst lights, so a burn (Scorch) on the same disc
    /// lights the fuel it laid. It kills nothing; a later fire does. 0:
    /// none.
    pub fuel: f32,
    /// **Rock blocks it** (the shield's Pulse and Repulse in caves, owner's
    /// card 2026-12-12 08:41Z, "Rock blocks, throws go down tunnel"): the
    /// kill and the fling take only the walkers (and clear only the trail)
    /// with a clear line through open ground from the centre or from a
    /// soldier within this many dish cells of it; one the centre can't
    /// see is thrown straight away from the nearest soldier that can. 0:
    /// none, rock ignored as before. GPU only (the owner's 11-17 19:21Z
    /// card: new slime rules on the GPU engine); the CPU's `burst` ignores
    /// it.
    #[serde(default)]
    pub sight: f32,
}

impl Burst {
    /// The fling's ring in fine cells at `scale` (inner and outer radius)
    /// and the reciprocal both engines multiply by (`BigDish::fling`), or
    /// none without a fling.
    pub fn fling_ring(&self, scale: f32) -> Option<(f32, f32, f32)> {
        let (r, rr) = (self.r * scale, self.fling * scale);
        (self.fling_steps > 0 && rr > r).then(|| (r, rr, 1.0 / (rr * rr - r * r)))
    }
}

/// What a burst needs from the rules that is not its own: the alarm field's
/// keep (turned on by the first alarm), gas's death chance, and contagion's
/// settings (turned on by the first germ), times in fine steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct BurstRules {
    pub alarm_keep: f32,
    pub gas_death: f32,
    /// The gas cloud (`BigParams::gas_keep`; 0 none): a gas burst lays
    /// `gas_dose` over its disc too.
    pub gas_keep: f32,
    pub gas_dose: f32,
    pub gas_sleep: f32,
    pub gas_linger: u16,
    pub sick_steps: u16,
    pub immune_steps: u16,
    pub sick_upkeep: f32,
    pub sick_catch: f32,
    pub sick_deposit: f32,
    pub sick_keep: f32,
    /// A flung walker's speed x `step` (`BigParams::fling_speed`), set
    /// with the first fling.
    pub fling_speed: f32,
    /// A Mind status's fine steps and a spinning walker's curl
    /// (`BigParams::spin_curl`, radians), set with each Mind burst.
    pub mind_steps: u16,
    pub spin_curl: f32,
    /// Provoke's and Still's own fine steps (`big::MIND_DEAF`,
    /// `MIND_STILL`; the gun cards, 2026-11-17), 0 for `mind_steps`. A
    /// provoked walker panics only once its news is older than the wither
    /// lag (5 s for shape C) and has leant for 1.5 s, so it needs longer
    /// than the 6 s the other Mind statuses last (`mind_steps_for`).
    pub deaf_steps: u16,
    pub still_steps: u16,
    /// **Sleep wears off** (2026-11-18, the owner's playtest: Mist on the
    /// turrets "basically stopped everything"): fine steps a walker that
    /// woke from gas cannot be gassed again, and while it is gassed no gas
    /// or cloud lengthens its sleep. 0 is the old rule (a cloud or a fresh
    /// hit kept it asleep for as long as it was refilled). GPU engine
    /// only (`Engine::gas_immune`; the owner's 11-17 card, no CPU twin).
    pub gas_immune: u16,
    /// **Statuses wear off** (2026-11-18, with `gas_immune`): fine steps
    /// after a Mind status ends before the same status can take that
    /// walker again, so Still (no charge, no eating) or Spin on a turret
    /// cannot hold the slime for as long as the turret fires. GPU only.
    pub mind_rest: u16,
}

impl BurstRules {
    /// The fine steps a Mind status of `kind` lasts: Provoke's and Still's
    /// own where set, else `mind_steps`. Both engines' bursts take it from
    /// here, so they cannot differ.
    pub fn mind_steps_for(&self, kind: u32) -> u16 {
        match kind {
            super::big::MIND_DEAF if self.deaf_steps > 0 => self.deaf_steps,
            super::big::MIND_STILL if self.still_steps > 0 => self.still_steps,
            _ => self.mind_steps,
        }
    }
}

/// What a burst did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BurstOut {
    pub killed: u32,
    pub gassed: u32,
    pub flung: u32,
}

/// A burst on the CPU, in the order a kit blast always ran (`Kit::bang`
/// before 2026-11-12): the alarm field on, the strike (kill, clear,
/// alarm), the crater, a reader (11-16); then the fling (11-14), gas, then
/// germ.
pub fn burst(d: &mut BigDish, b: &Burst, k: &BurstRules) -> BurstOut {
    let s = d.p.scale as f32;
    let mut out = BurstOut::default();
    if b.alarm > 0.0 {
        d.enable_alarm(k.alarm_keep);
    }
    if b.kill || b.burn || b.alarm > 0.0 {
        out.killed = d.strike(b.at.0, b.at.1, if b.kill || b.burn { b.r } else { 0.0 }, b.alarm, b.alarm_r) as u32;
    }
    if b.crater > 0 {
        d.scorch_disc(b.at.0 * s, b.at.1 * s, b.crater_r * s, b.crater);
    }
    if b.read > 0 {
        out.killed += d.read_strike(b.at.0 * s, b.at.1 * s, b.r * s, b.read) as u32;
    }
    // Fire in the plants (`BigDish::ignite`, 2026-11-14): a burn (the
    // scorch round's line) lights a share of what it touches; a blast a
    // smaller share out to a dish cell past its crater. Since #288 a blast
    // round blasts every other shot, and lighting the whole ring two cells
    // past every crater kept a squad's front on fire (gun thread, 11-14
    // 20:14Z; the owner: "each bullet that hit has a huge wave that goes
    // out"); a few sparks catch or don't by the ground's moisture.
    // Laid fuel first (Tinder, 11-17), so a burn on the same disc lights it.
    if b.fuel > 0.0 {
        d.lay_fuel(b.at.0, b.at.1, b.r, b.fuel);
    }
    if b.burn {
        d.ignite(b.at.0, b.at.1, b.r, d.p.fire_light_burn);
    }
    if b.crater > 0 && !b.unlit {
        d.ignite(b.at.0, b.at.1, b.crater_r + 1.0, d.p.fire_light_blast);
    }
    if b.light > 0.0 {
        d.ignite(b.at.0, b.at.1, b.r, b.light);
    }
    if let Some((r, rr, inv)) = b.fling_ring(s) {
        d.p.fling_speed = k.fling_speed;
        out.flung = d.fling(b.at.0 * s, b.at.1 * s, r, rr, b.fling_steps, inv, b.push) as u32;
    }
    if b.gas > 0 {
        d.enable_alarm(k.alarm_keep);
        d.p.gas_death = k.gas_death;
        out.gassed = d.gas(b.at.0 * s, b.at.1 * s, b.r * s, b.gas) as u32;
        if k.gas_keep > 0.0 {
            (d.p.gas_keep, d.p.gas_sleep, d.p.gas_linger) = (k.gas_keep, k.gas_sleep, k.gas_linger);
            d.lay_gas(b.at.0 * s, b.at.1 * s, b.r * s, k.gas_dose);
        }
    }
    if b.cloud > 0.0 && k.gas_keep > 0.0 {
        (d.p.gas_keep, d.p.gas_sleep, d.p.gas_linger) = (k.gas_keep, k.gas_sleep, k.gas_linger);
        d.lay_gas(b.at.0 * s, b.at.1 * s, b.r * s, b.cloud);
    }
    if b.bait > 0.0 || b.smother {
        d.lay_bait(b.at.0 * s, b.at.1 * s, b.r * s, if b.smother { 0.0 } else { 1.0 }, b.bait);
    }
    if b.germ {
        if d.sick.is_empty() {
            d.p.sick_steps = k.sick_steps;
            d.p.immune_steps = k.immune_steps;
            d.p.sick_upkeep = k.sick_upkeep;
            d.p.sick_catch = k.sick_catch;
            d.p.sick_deposit = k.sick_deposit;
            d.p.sick_keep = k.sick_keep;
            d.enable_contagion();
        }
        d.infect(b.at.0, b.at.1, b.r);
    }
    // A Mind status last (2026-11-16), on the engine too.
    if b.mind > 0 {
        d.p.spin_curl = k.spin_curl;
        d.mind(b.at.0 * s, b.at.1 * s, b.r * s, b.mind as u32, k.mind_steps_for(b.mind as u32));
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct UnitOut {
    /// Walkers on the cells within `touch`.
    pub touching: u32,
    /// The centre of the block with the most walkers within `sight` that
    /// the unit can see: every cell on the line to it is agar (`sees`).
    pub target: Option<(f32, f32)>,
    /// Charge harvested.
    pub took: f32,
    /// Walkers in that block, so a game can hold fire at a thin one
    /// (`larder_world::Rules::aim_min`).
    pub dense: u32,
    /// Fire's heat on the unit's cell (`BigDish::fire`, 0-1; 0 without
    /// plants): burning ground hurts soldiers (owner 11-14 19:18Z, "It
    /// should hurt the player too"; `Rules::fire_hurt`).
    pub heat: f32,
}

/// Fire's heat at each unit's cell (`UnitOut::heat`).
pub fn heats(d: &BigDish, units: &[UnitIn]) -> Vec<f32> {
    units
        .iter()
        .map(|u| {
            if d.fire.is_empty() {
                return 0.0;
            }
            let (cx, cy) = cell_of(d.w, d.h, u.x, u.y);
            d.fire[cy as usize * d.w + cx as usize]
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct ShotOut {
    /// The centre of the slime cell it hit (none: it hit a wall or rock,
    /// left the world, or found no slime on its line).
    pub hit: Option<(f32, f32)>,
    pub killed: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FrameOut {
    pub units: Vec<UnitOut>,
    pub shots: Vec<ShotOut>,
}

/// The largest r with r² at most `r2`.
pub fn isqrt(r2: u32) -> i64 {
    let mut r = 0i64;
    while (r + 1) * (r + 1) <= r2 as i64 {
        r += 1;
    }
    r
}

/// A radius as the integer its square is tested against.
pub fn r2(r: f32) -> u32 {
    (r.max(0.0) * r.max(0.0)).floor() as u32
}

/// The cell a point is in, clamped to the world.
pub fn cell_of(w: usize, h: usize, x: f32, y: f32) -> (i64, i64) {
    ((x.floor() as i64).clamp(0, w as i64 - 1), (y.floor() as i64).clamp(0, h as i64 - 1))
}

/// The cells of a disc round cell (`cx`, `cy`), in rows from the top and
/// left to right in a row (the GPU's order), clipped to the world.
pub fn disc(w: usize, h: usize, cx: i64, cy: i64, r2: u32) -> impl Iterator<Item = usize> {
    let r = isqrt(r2);
    let (w, h) = (w as i64, h as i64);
    (-r..=r).flat_map(move |dy| {
        (-r..=r).filter_map(move |dx| {
            let (x, y) = (cx + dx, cy + dy);
            (x >= 0 && y >= 0 && x < w && y < h && dx * dx + dy * dy <= r2 as i64).then_some((y * w + x) as usize)
        })
    })
}

/// The cells a shot's line crosses, in order, each once: the line sampled
/// every half cell (as `world::look::first_hit` marches it), stopping at
/// the world's edge.
pub fn path(w: usize, h: usize, from: (f32, f32), to: (f32, f32)) -> Vec<u32> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let n = (dx.hypot(dy) * 2.0).ceil().max(1.0) as usize;
    let mut cells: Vec<u32> = Vec::new();
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let (x, y) = (from.0 + dx * t, from.1 + dy * t);
        if x < 0.0 || y < 0.0 || x >= w as f32 || y >= h as f32 {
            break;
        }
        let i = (y as usize * w + x as usize) as u32;
        if cells.last() != Some(&i) {
            cells.push(i);
        }
    }
    cells
}

/// The sink's squared reach in whole cells for a strike of squared radius
/// `r2`: floor(sink² x r2) in f32, as the GPU's `shots` pass computes it
/// from `Params::shot_sink` (sink², sent as f32), so both agree to the bit.
pub fn sink_r2(sink: f32, r2: u32) -> u32 {
    if sink <= 0.0 {
        return 0;
    }
    (sink * sink * r2 as f32).floor() as u32
}

/// A spray droplet's heading (`Frame::spray`) from (`x`, `y`): straight out
/// from (`hx`, `hy`), the hit cell's middle, mirrored across the shot's line
/// when it points the way (`fx`, `fy`) the shot went (from its first cell to
/// the hit), so it flies back toward the shooter. The GPU's `strike`
/// computes the same in f32 (to the last place or so: a droplet lays
/// nothing and dies where it lands, so only where it is drawn differs).
pub fn spray_heading(x: f32, y: f32, (hx, hy): (f32, f32), (fx, fy): (f32, f32)) -> f32 {
    let (mut vx, mut vy) = (x - hx, y - hy);
    let dot = vx * fx + vy * fy;
    let ff = fx * fx + fy * fy;
    if dot > 0.0 && ff > 0.0 {
        let m = 2.0 * dot / ff;
        vx -= m * fx;
        vy -= m * fy;
    }
    vy.atan2(vx)
}

/// A seeking shot's flag in `Frame::catch`: it stops at live walkers too.
pub const SEEKS: u16 = 1 << 15;
/// A seeking shot's catch width in `Frame::catch` (fine cells).
pub const CATCH: u16 = SEEKS - 1;

/// The axis a seeking shot looks out along (`Frame::catch`), from its
/// line's first and last cells: across the line's longer leg, (0, 1) for a
/// line more along x, else (1, 0). Whole cells, so the GPU's `shots` pass
/// picks the same.
pub fn catch_side(w: usize, cells: &[u32]) -> (i64, i64) {
    let (Some(&a), Some(&b)) = (cells.first(), cells.last()) else { return (0, 1) };
    let (a, b) = (a as usize, b as usize);
    let (dx, dy) = ((b % w) as i64 - (a % w) as i64, (b / w) as i64 - (a / w) as i64);
    if dx.abs() >= dy.abs() {
        (0, 1)
    } else {
        (1, 0)
    }
}

/// **A seeking shot's catch** at cell `i` of its line (`Frame::catch`):
/// out to `reach` cells along `side` both ways, nearest first and the
/// plus side before the minus at each distance, the first cell that
/// `stops` a shot; a side ends at the dish's edge or the first cell off the
/// agar (a wall or rock between hides the slime). The GPU's `caught` is the
/// same walk.
pub fn caught(w: usize, h: usize, i: u32, side: (i64, i64), reach: u32, agar: &[bool], stops: impl Fn(usize) -> bool) -> Option<u32> {
    let (x, y) = ((i as usize % w) as i64, (i as usize / w) as i64);
    let mut open = [true, true];
    for o in 1..=reach as i64 {
        for (k, sgn) in [1i64, -1].into_iter().enumerate() {
            if !open[k] {
                continue;
            }
            let (cx, cy) = (x + sgn * o * side.0, y + sgn * o * side.1);
            if cx < 0 || cy < 0 || cx >= w as i64 || cy >= h as i64 {
                open[k] = false;
                continue;
            }
            let c = cy as usize * w + cx as usize;
            if !agar[c] {
                open[k] = false;
            } else if stops(c) {
                return Some(c as u32);
            }
        }
        if !open[0] && !open[1] {
            break;
        }
    }
    None
}

/// Where a shot along `cells` strikes, or `NONE`: the first cell off the
/// agar that it does not fly `over` ends it with no hit; the first that
/// `stops` it (or, for a shot
/// that `walks`, holds a live `walker`) is the hit, sunk (`sink`,
/// `sink_r2`). With a catch (`Frame::catch`, `reach`) a shot whose line
/// misses strikes, up to where it ended, the first cell beside the line
/// that stops a shot or holds a walker (`caught`), not sunk. `squad::shots`
/// and the garden's (`OwnWorld`) both trace with it.
///
/// Tried first and reverted (2026-11-16): catching at each cell before the
/// line's next, so a seeker took slime beside its line ahead of slime on
/// it. Hits rose from 78% to 91-95% of shots but the hit was the thin
/// fringe, not sunk into the body: on the Fork's thick front kills fell
/// from 471 to 266 in 10 s (`Reports/gun-seek-2026-11-16`). Catching only
/// what the line misses leaves every plain hit as it was. The game's
/// catch on a bullet's last leg only, with or without walkers, rescued
/// almost no misses (thin slime, 15 windows: hits 80.3% of shots against
/// 80.5%): a soldier's bullet flies to its full range, so a miss is one
/// that passed through the walkers it was aimed at mid-flight, their trail
/// too faint to stop it, and its last leg is far past them. Hence `walks`.
#[allow(clippy::too_many_arguments)]
pub fn trace(w: usize, h: usize, cells: &[u32], reach: u32, walks: bool, sink_r2: u32, agar: &[bool], over: impl Fn(usize) -> bool, stops: impl Fn(usize) -> bool, walker: impl Fn(usize) -> bool) -> u32 {
    let mut end = cells.len();
    for (j, &i) in cells.iter().enumerate() {
        if !agar[i as usize] {
            // A cell it flies `over` (a turret's shell over a wall).
            if over(i as usize) {
                continue;
            }
            end = j;
            break;
        }
        if stops(i as usize) || (walks && walker(i as usize)) {
            return self::sink(w, cells, j, sink_r2, agar, &stops);
        }
    }
    if reach > 0 {
        let side = catch_side(w, cells);
        let seeks = |i: usize| stops(i) || walker(i);
        for &i in &cells[..end] {
            if let Some(c) = caught(w, h, i, side, reach, agar, seeks) {
                return c;
            }
        }
    }
    NONE
}

/// **The sink** (`Frame::sink`): where a shot that first met slime at
/// `cells[j]` centres its blast. From there it looks on along its line, cell
/// by cell, while the cells are on the agar and within `reach2` (squared,
/// whole cells) of `cells[j]`, and takes the last one that `stops` (the
/// shot's own test: slime, or a walker in a crater). So against a thick
/// body the blast lands its reach inside and strikes slime all round, while
/// against a thin strand it stays on the strand: a blast centred on the
/// empty ground past a strand would take less of it than one on its edge.
/// Shape D, CPU, a squad standing 9 cells off the core (the probe in
/// `Reports/larder-shot-sink-2026-11-12.md`): a reach of one strike radius
/// took 12-16 walkers a shot against 11-13 at the edge, and hits on fresh
/// slime about twice as many (16-20 against 8-12); on shape A's thinner
/// arms it made no difference.
pub fn sink(w: usize, cells: &[u32], j: usize, reach2: u32, agar: &[bool], stops: impl Fn(usize) -> bool) -> u32 {
    let hit = cells[j];
    if reach2 == 0 {
        return hit;
    }
    let (hx, hy) = ((hit as usize % w) as i64, (hit as usize / w) as i64);
    let mut at = hit;
    for &c in &cells[j + 1..] {
        let (dx, dy) = ((c as usize % w) as i64 - hx, (c as usize / w) as i64 - hy);
        if !agar[c as usize] || dx * dx + dy * dy > reach2 as i64 {
            break;
        }
        if stops(c as usize) {
            at = c;
        }
    }
    at
}

/// Step 1: the shots (see the module's comment). Returns each shot's hit
/// and kills.
pub fn shots(d: &mut BigDish, shots: &[ShotIn], slime: f32, crater: u16, sink: f32, spray: (u16, f32, f32)) -> Vec<ShotOut> {
    shots_seeking(d, shots, &[], slime, crater, sink, spray)
}

/// `shots` with each shot's catch (`Frame::catch`).
pub fn shots_seeking(d: &mut BigDish, shots: &[ShotIn], catch: &[u16], slime: f32, crater: u16, sink: f32, (spray, spray_speed, share): (u16, f32, f32)) -> Vec<ShotOut> {
    let (w, h) = (d.w, d.h);
    let shots = &shots[..shots.len().min(SHOTS_MAX)];
    let mut used = 0;
    // Each shot's first cell, for its spray's way (`Frame::spray`).
    let mut first = vec![NONE; shots.len()];
    let hits: Vec<u32> = shots
        .iter()
        .enumerate()
        .map(|(q, s)| {
            let cells = path(w, h, s.from, s.to);
            let cells = &cells[..cells.len().min(PATH_MAX - used)];
            used += cells.len();
            first[q] = cells.first().copied().unwrap_or(NONE);
            // A crater holds no trail, so a walker standing in one is what
            // the shot meets there. Without this, shots flew over walkers in
            // the hole to the slime past it, while those walkers drained the
            // squad: the rush hand's squad was wiped on 12 of 16 race seeds
            // (1 of 16 without craters), and the GPU shots pass reads the
            // same. Presence (any living walker, at any mass); elsewhere the trail, not a count.
            // A set walker (`set_scar`) lays no trail either, so it stops a
            // shot by its count (`count_set`): without it set slime whose
            // trail had faded let every bullet through (the owner's planet
            // 3 round, 2026-11-19: 41 set walkers, 3,200 shots, no kill).
            let stops = |i: usize| d.trail[i] >= slime || (!d.scorch.is_empty() && d.scorch[i] > 0 && d.occupancy()[i] > 0) || (d.p.set_scar > 0.0 && d.set_cells.get(i).is_some_and(|&n| n > 0));
            let c = catch.get(q).copied().unwrap_or(0);
            // A seeker stops at live walkers too (`trace`).
            let walker = |i: usize| d.occupancy()[i] > 0;
            // A turret's shell flies on over a wall (`ShotIn::over`), and
            // any shot down a scarp's face (`face_ways`).
            let wall: &[bool] = if s.over { &d.wall } else { &[] };
            let ways = face_ways(cells, &d.agar, wall, &d.face, &d.elev);
            let over = |i: usize| (s.over && over_wall(&d.wall, &d.agar, i)) || ways.contains(&(i as u32));
            trace(w, h, cells, (c & CATCH) as u32, c & SEEKS != 0, sink_r2(sink, r2(s.r.min(R_MAX))), &d.agar, over, stops, walker)
        })
        .collect();
    let r2s: Vec<u32> = shots.iter().map(|s| r2(s.r.min(R_MAX))).collect();
    let inside = |c: usize, q: usize| {
        let hit = hits[q];
        if hit == NONE {
            return false;
        }
        let (dx, dy) = ((c % w) as i64 - (hit as usize % w) as i64, (c / w) as i64 - (hit as usize / w) as i64);
        dx * dx + dy * dy <= r2s[q] as i64
    };
    // The spray needs the life states (a droplet is a flung spore): on with
    // the first frame that has shots, as the GPU turns its life states on
    // then, before it knows what they hit.
    let sprays = spray > 0 && !shots.is_empty();
    if sprays {
        d.enable_life();
        d.spray = (spray, spray_speed);
        if d.flung.is_empty() {
            d.flung = vec![false; d.walkers.len()];
        }
        if d.doomed.is_empty() {
            d.doomed = vec![false; d.walkers.len()];
        }
    }
    let share = spray_share_q(share);
    let mut killed = vec![0u32; shots.len()];
    for k in 0..d.walkers.len() {
        if !d.lives(k) || (!d.life.is_empty() && matches!(d.life[k], LIFE_SPORE | LIFE_DEAD)) {
            continue;
        }
        let (x, y, _) = d.walkers[k];
        let c = y as usize * w + x as usize;
        // Whole walkers: a blast kills every living one in its disc, and the kills are counted whole.
        if let Some(q) = (0..shots.len()).find(|&q| inside(c, q)) {
            // A lump's armoured member is hurt (`BigDish::armoured`, a
            // mini-boss, 2026-11-16), not counted: it lost no mass (counted,
            // a grade-1 boss's 15 blows a member paid 15 kills' render food).
            if d.armoured(k) {
                continue;
            }
            killed[q] += 1;
            // With the spray, a walker flies out of the hit as a droplet
            // (`BigDish::spray_one`) if its draw picks it
            // (`Frame::spray_share`).
            if !sprays || !spray_picked(k as u32, share) {
                d.hit(k);
                continue;
            }
            let (hit, f) = (hits[q] as usize, first[q] as usize);
            let (hx, hy) = ((hit % w) as i64, (hit / w) as i64);
            let way = ((hx - (f % w) as i64) as f32, (hy - (f / w) as i64) as f32);
            let (x, y, _) = d.walkers[k];
            d.spray_one(k, spray_heading(x, y, (hx as f32 + 0.5, hy as f32 + 0.5), way), spray_timer(k as u32, spray));
        }
    }
    for q in 0..shots.len() {
        if hits[q] != NONE {
            let (hx, hy) = ((hits[q] as usize % w) as i64, (hits[q] as usize / w) as i64);
            for c in disc(w, h, hx, hy, r2s[q]) {
                d.trail[c] = 0.0;
            }
            // The crater (`Frame::crater`) on the same whole cells as the
            // strike, so a GPU twin can match it to the bit.
            // With `BigParams::scorch_cone` each cell gets fewer steps by its
            // squared distance from the hit, as the GPU's `cut` does.
            if crater > 0 {
                if d.scorch.is_empty() {
                    d.scorch = vec![0; w * h];
                }
                let cone = d.p.scorch_cone;
                for c in disc(w, h, hx, hy, r2s[q]) {
                    if d.agar[c] {
                        let steps = if cone {
                            let (dx, dy) = ((c % w) as i64 - hx, (c / w) as i64 - hy);
                            let c2 = crater as u32;
                            (c2 - c2 * (dx * dx + dy * dy) as u32 / (r2s[q] + 1)) as u16
                        } else {
                            crater
                        };
                        d.scorch[c] = d.scorch[c].max(steps);
                    }
                }
            }
            // A hit is a strike, so with the alarm field on (the mould tiers,
            // `mould::tiers`) it lays the alarm the tiers answer: the Sporer
            // scatters, the Sleeper wakes, the Swarmer floods the place.
            // Off by default (no alarm field). The GPU's `shout` pass lays
            // it too (2026-11-12), shots in order; `pack` sends the radius
            // squared as `r2` of SHOT_ALARM_R x r, since for a radius that
            // is not whole that differs from four times the strike's.
            if !d.alarm.is_empty() {
                for c in disc(w, h, hx, hy, r2(SHOT_ALARM_R * shots[q].r.min(R_MAX))) {
                    if d.agar[c] {
                        d.alarm[c] += SHOT_ALARM;
                    }
                }
            }
        }
    }
    hits.iter()
        .zip(killed)
        .map(|(&hit, killed)| ShotOut { hit: (hit != NONE).then(|| ((hit as usize % w) as f32 + 0.5, (hit as usize / w) as f32 + 0.5)), killed })
        .collect()
}

/// Step 2: each unit's smell on the agar cells of its disc.
pub fn smell(d: &mut BigDish, units: &[UnitIn]) {
    assert!(!d.p.scent_coarse, "the squad smells on the fine scent grid");
    let (w, h) = (d.w, d.h);
    for u in &units[..units.len().min(UNITS_MAX)] {
        if u.smell <= 0.0 {
            continue;
        }
        let (cx, cy) = cell_of(w, h, u.x, u.y);
        for i in disc(w, h, cx, cy, r2(u.smell_r)) {
            if d.agar[i] {
                d.scent[i] += u.smell;
            }
        }
    }
}

/// Whether every cell after the first on the line from `from` to `to` is
/// agar: `max(|dx|, |dy|)` whole-cell steps, each offset truncated toward
/// zero, in integers so the GPU's `sees` walks the same cells.
pub fn sees(w: usize, agar: &[bool], from: (i64, i64), to: (i64, i64)) -> bool {
    sees_over(w, agar, &[], from, to)
}

/// `sees_over` that looks down a scarp's face too (`falls`): `face` and
/// `elev` empty, it is `sees_over`.
pub fn sees_from(w: usize, agar: &[bool], wall: &[bool], face: &[bool], elev: &[u16], from: (i64, i64), to: (i64, i64)) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let n = dx.abs().max(dy.abs()).max(1);
    let hilly = !face.is_empty() && elev.len() == agar.len();
    let mut top = if hilly { elev[from.1 as usize * w + from.0 as usize] } else { 0 };
    (1..=n).all(|k| {
        let i = ((from.1 + dy * k / n) as usize) * w + (from.0 + dx * k / n) as usize;
        if agar[i] {
            if hilly {
                top = elev[i];
            }
            true
        } else if over_wall(wall, agar, i) {
            true
        } else if let Some(e) = falls(face, elev, i, top) {
            top = e;
            true
        } else {
            false
        }
    })
}

/// `sees` that looks over the built walls in `wall` (`over_wall`): an
/// empty `wall` is `sees`.
pub fn sees_over(w: usize, agar: &[bool], wall: &[bool], from: (i64, i64), to: (i64, i64)) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let n = dx.abs().max(dy.abs()).max(1);
    (1..=n).all(|k| {
        let i = ((from.1 + dy * k / n) as usize) * w + (from.0 + dx * k / n) as usize;
        agar[i] || over_wall(wall, agar, i)
    })
}

/// The centre cell of block (`bx`, `by`), held inside the world, as `read`
/// looks at it (`sees`).
pub fn block_cell(w: usize, h: usize, bx: i64, by: i64) -> (i64, i64) {
    ((bx * BIN as i64 + BIN as i64 / 2).min(w as i64 - 1), (by * BIN as i64 + BIN as i64 / 2).min(h as i64 - 1))
}

/// Step 4's reads: each unit's walkers within `touch`, the block it aims
/// at (the block index, row-major, `BIN` cells a side) and that block's
/// walkers. The block is the one with the most walkers among those it can
/// see (`sees`, 2026-11-13): before, the densest within `sight` was taken
/// through walls and rock, and `larder_world::Game::target` then held the
/// shot for its blocked line, so a squad beside a wall with thicker slime
/// behind it fired at nothing in front (eight soldiers at a channel mouth
/// on the Fork fired about 50 shots in 26 s; `Reports/larder-wading-2026-11-13.md`).
/// The line is checked only for a block that would beat the best so far,
/// which picks the same block as checking every one.
pub fn read(d: &BigDish, units: &[UnitIn]) -> Vec<(u32, Option<usize>, u32)> {
    let (w, h) = (d.w, d.h);
    let occ = d.occupancy();
    let bite = bite_cells(d);
    let (nbw, nbh) = (w.div_ceil(BIN) as i64, h.div_ceil(BIN) as i64);
    units[..units.len().min(UNITS_MAX)]
        .iter()
        .map(|u| {
            let (cx, cy) = cell_of(w, h, u.x, u.y);
            // Whole walkers; the game weighs them per rule (`larder_world::Rules::mass`).
            // A lump's member touches as 1 + its bite (`Lump::bite`). A
            // condensed walker touched as two until 11-17 (`dense_cells`,
            // deleted with condensing).
            let touching = disc(w, h, cx, cy, r2(u.touch)).map(|i| occ[i] as u32 + bite.get(i).map_or(0, |&n| n)).sum();
            let s2 = r2(u.sight) as i64;
            let r = isqrt(r2(u.sight)) + 2;
            let (by0, by1) = ((cy - r).max(0) / BIN as i64, ((cy + r) / BIN as i64).min(nbh - 1));
            let (bx0, bx1) = ((cx - r).max(0) / BIN as i64, ((cx + r) / BIN as i64).min(nbw - 1));
            let mut best = (0u32, None);
            for by in by0..=by1 {
                for bx in bx0..=bx1 {
                    let (mx, my) = (bx * BIN as i64 + BIN as i64 / 2 - cx, by * BIN as i64 + BIN as i64 / 2 - cy);
                    if mx * mx + my * my > s2 {
                        continue;
                    }
                    // Whole walkers: the aim goes where the most are, at any mass.
                    let mut n = 0u32;
                    for y in (by as usize * BIN)..((by as usize + 1) * BIN).min(h) {
                        for x in (bx as usize * BIN)..((bx as usize + 1) * BIN).min(w) {
                            n += occ[y * w + x] as u32;
                        }
                    }
                    if n > best.0 && sees_from(w, &d.agar, if u.over { &d.wall } else { &[] }, &d.face, &d.elev, (cx, cy), block_cell(w, h, bx, by)) {
                        best = (n, Some((by * nbw + bx) as usize));
                    }
                }
            }
            (touching, best.1, best.0)
        })
        .collect()
}

/// Each cell's lump members' bite (`Lump::bite`, the mini-bosses'
/// strength, 2026-11-16; the GPU's `dcount` into the bite cells), empty
/// with no lump on: dormant ones count, as in `occ`; spores and the dead
/// hold no cell.
pub fn bite_cells(d: &BigDish) -> Vec<u32> {
    if d.dense.is_empty() || !d.p.lumps.iter().any(|l| l.on()) {
        return Vec::new();
    }
    let mut n = vec![0u32; d.w * d.h];
    for k in 0..d.walkers.len() {
        if !d.lives(k) || (!d.life.is_empty() && matches!(d.life[k], LIFE_SPORE | LIFE_DEAD)) {
            continue;
        }
        if let Some(b) = d.lump_of(k) {
            let (x, y, _) = d.walkers[k];
            n[y as usize * d.w + x as usize] += d.p.lumps[b].bite;
        }
    }
    n
}

/// Step 4's harvest, in unit order: what each unit took.
pub fn harvest(d: &mut BigDish, units: &[UnitIn]) -> Vec<f32> {
    let (w, h) = (d.w, d.h);
    units[..units.len().min(UNITS_MAX)]
        .iter()
        .map(|u| {
            if u.take <= 0.0 || d.charge.is_empty() {
                return 0.0;
            }
            let (cx, cy) = cell_of(w, h, u.x, u.y);
            let mut rem = u.take;
            for i in disc(w, h, cx, cy, r2(u.take_r)) {
                if d.charge[i] > 0.0 {
                    let t = d.charge[i].min(rem);
                    d.charge[i] -= t;
                    rem -= t;
                    if rem <= 0.0 {
                        break;
                    }
                }
            }
            u.take - rem
        })
        .collect()
}

/// The centre of block `b` (`read`'s target).
pub fn block_centre(w: usize, b: usize) -> (f32, f32) {
    let nbw = w.div_ceil(BIN);
    (((b % nbw) * BIN) as f32 + BIN as f32 / 2.0, ((b / nbw) * BIN) as f32 + BIN as f32 / 2.0)
}

/// A whole frame on the CPU: shots, smell, `ticks` ticks, reads, harvest.
pub fn frame(d: &mut BigDish, f: &Frame, ticks: u32) -> FrameOut {
    // The units a panicking walker may charge (`BigParams::panic`): the
    // cells the GPU's squad buffer holds (`pack`).
    d.threats = f.units.iter().take(UNITS_MAX).map(|u| cell_of(d.w, d.h, u.x, u.y)).collect();
    let shots = shots_seeking(d, &f.shots, &f.catch, f.slime, f.crater, f.sink, (f.spray, f.spray_speed, f.spray_share));
    smell(d, &f.units);
    for _ in 0..ticks {
        d.tick();
    }
    let reads = read(d, &f.units);
    let took = harvest(d, &f.units);
    let heat = heats(d, &f.units);
    let w = d.w;
    FrameOut {
        units: reads.into_iter().zip(took).zip(heat).map(|(((touching, b, dense), took), heat)| UnitOut { touching, target: b.map(|b| block_centre(w, b)), took, dense, heat }).collect(),
        shots,
    }
}

// ------------------------------------------------- the GPU's buffer layout

/// Word offsets in the GPU's squad buffer: units in (8 words each), units
/// out (`U_OUT_W`), shots in (4), shots out (4), then the shots' cells.
pub const U_IN: usize = 0;
pub const U_OUT: usize = U_IN + UNITS_MAX * 8;
/// Words a unit's out: touching, aim, took, dense, fire's heat (11-14,
/// was 4), three spare (engine.wgsl's `SqUnitOut`).
pub const U_OUT_W: usize = 8;
pub const S_IN: usize = U_OUT + UNITS_MAX * U_OUT_W;
pub const S_OUT: usize = S_IN + SHOTS_MAX * 4;
pub const PATH: usize = S_OUT + SHOTS_MAX * 4;
pub const WORDS: usize = PATH + PATH_MAX;
/// The gardeners' tend entries (`own_mould`; the GPU's `tend` pass), after
/// the shots' cells: eight words each (fine cell x, y, the task, the disc's
/// squared radius, Road's trail and Feed's charge a cell, two unused), at
/// most one a unit. The buffer is `ALL` words.
pub const TEND: usize = WORDS;
pub const TEND_MAX: usize = UNITS_MAX;
pub const ALL: usize = TEND + 8 * TEND_MAX;

/// A frame as the GPU's squad buffer holds it (outputs zeroed), with its
/// unit and shot counts.
pub fn pack(w: usize, h: usize, f: &Frame) -> (Vec<u32>, u32, u32) {
    let units = &f.units[..f.units.len().min(UNITS_MAX)];
    let shots = &f.shots[..f.shots.len().min(SHOTS_MAX)];
    let mut b = vec![0u32; PATH];
    for (k, u) in units.iter().enumerate() {
        let (cx, cy) = cell_of(w, h, u.x, u.y);
        let sight = r2(u.sight).min(PREY - 1) | if u.over { OVER } else { 0 } | if u.prey { PREY } else { 0 };
        b[U_IN + 8 * k..U_IN + 8 * k + 8].copy_from_slice(&[cx as u32, cy as u32, r2(u.touch), sight, r2(u.take_r), u.take.to_bits(), r2(u.smell_r), u.smell.to_bits()]);
    }
    for k in 0..UNITS_MAX {
        b[U_OUT + U_OUT_W * k + 1] = NONE;
    }
    let mut cells: Vec<u32> = Vec::new();
    for (q, s) in shots.iter().enumerate() {
        let p = path(w, h, s.from, s.to);
        let p = &p[..p.len().min(PATH_MAX - cells.len())];
        // The fourth word is the alarm's squared radius (`SHOT_ALARM_R`, at
        // most 196) in its low 16 bits and the shot's seek (`Frame::catch`:
        // `SEEKS`, `CATCH`) in its high 16, so the shader's `SqShot` keeps
        // its four words; the second, its cell count and `OVER`.
        let catch = f.catch.get(q).copied().unwrap_or(0) as u32;
        let count = p.len() as u32 | if s.over { OVER } else { 0 };
        b[S_IN + 4 * q..S_IN + 4 * q + 4].copy_from_slice(&[cells.len() as u32, count, r2(s.r.min(R_MAX)), r2(SHOT_ALARM_R * s.r.min(R_MAX)) | catch << 16]);
        cells.extend_from_slice(p);
    }
    for q in 0..SHOTS_MAX {
        b[S_OUT + 4 * q] = NONE;
    }
    b.extend(cells);
    (b, units.len() as u32, shots.len() as u32)
}

/// The GPU's results: the squad buffer's words up to `PATH` and the kills.
pub fn unpack(w: usize, words: &[u32], kills: &[u32], nunits: usize, nshots: usize) -> FrameOut {
    FrameOut {
        units: (0..nunits)
            .map(|k| {
                let o = &words[U_OUT + U_OUT_W * k..U_OUT + U_OUT_W * k + 5];
                UnitOut { touching: o[0], target: (o[1] != NONE).then(|| block_centre(w, o[1] as usize)), took: f32::from_bits(o[2]), dense: o[3], heat: f32::from_bits(o[4]) }
            })
            .collect(),
        shots: (0..nshots)
            .map(|q| {
                let hit = words[S_OUT + 4 * q];
                ShotOut { hit: (hit != NONE).then(|| ((hit as usize % w) as f32 + 0.5, (hit as usize / w) as f32 + 0.5)), killed: kills[q] }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mould::big::BigParams;

    /// The shader's `Squad` arrays hold `UNITS_MAX` units and `SHOTS_MAX`
    /// shots (soldier-cap thread, 11-16): the buffer's layout here
    /// (`U_OUT`, `S_IN`) and the shader's must agree, or the GPU reads the
    /// shots from the middle of the units.
    #[test]
    fn the_shader_holds_the_frame() {
        let want = format!("struct Squad {{ units: array<SqUnit, {UNITS_MAX}>, uout: array<SqUnitOut, {UNITS_MAX}>, shots: array<SqShot, {SHOTS_MAX}>, sout: array<SqShotOut, {SHOTS_MAX}>,");
        assert!(crate::gpu::SHADER.contains(&want), "engine.wgsl's Squad is not {want}");
        // The sleep gas's slots in `news` follow the units too.
        let head = crate::gpu::GAS_HEAD;
        for want in [format!("const GAS_CALM: u32 = {}u;", head + 4 * UNITS_MAX), format!("const GAS_SLOTS: u32 = {}u;", crate::gpu::GAS_SLOTS)] {
            assert!(crate::gpu::SHADER.contains(&want), "engine.wgsl lacks {want}");
        }
    }

    #[test]
    fn discs_are_whole_cells_in_the_gpus_order() {
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(8), 2);
        assert_eq!(isqrt(9), 3);
        let d: Vec<usize> = disc(10, 10, 5, 5, 1).collect();
        assert_eq!(d, vec![45, 54, 55, 56, 65]);
        // Clipped at a corner: (0,0), (1,0), (0,1), (1,1) of radius² 2.
        let c: Vec<usize> = disc(10, 10, 0, 0, 2).collect();
        assert_eq!(c, vec![0, 1, 10, 11]);
        assert_eq!(r2(2.5), 6);
        assert_eq!(cell_of(10, 10, -3.0, 12.5), (0, 9));
    }

    #[test]
    fn a_path_lists_each_cell_once_and_stops_at_the_edge() {
        let p = path(10, 10, (0.5, 0.5), (3.5, 0.5));
        assert_eq!(p, vec![0, 1, 2, 3]);
        let q = path(10, 10, (8.5, 5.5), (14.0, 5.5));
        assert_eq!(q, vec![58, 59]);
    }

    /// A seeking shot (`Frame::catch`, owner 2026-11-16 19:38Z) strikes
    /// slime beside its line that a plain shot flies past; it takes the
    /// first along the line, nearest and plus side first; a wall between
    /// hides the slime; a line that hits keeps its hit; nothing past the
    /// wall the line ends at counts; and a seeker stops at a walker whose
    /// trail is too faint to stop a plain shot.
    #[test]
    fn a_seeking_shot_strikes_slime_beside_its_line() {
        let (w, h) = (10, 10);
        let line: Vec<u32> = (40..48).collect(); // row 4, x 0..7
        let mut agar = vec![true; w * h];
        let mut slime = vec![false; w * h];
        slime[3 * w + 5] = true; // one row up from x 5
        slime[7 * w + 2] = true; // three rows down from x 2
        let at = |slime: &Vec<bool>, agar: &Vec<bool>, reach| trace(w, h, &line, reach, true, 0, agar, |_| false, |i| slime[i], |_| false);
        assert_eq!(catch_side(w, &line), (0, 1));
        assert_eq!(at(&slime, &agar, 0), NONE, "a plain shot flies past");
        assert_eq!(at(&slime, &agar, 1), 35, "one cell out it reaches only the near slime");
        assert_eq!(at(&slime, &agar, 3), 72, "three out it meets the far slime first along the line");
        agar[5 * w + 2] = false; // a wall cell between the line and (2, 7)
        assert_eq!(at(&slime, &agar, 3), 35, "the wall hides (2, 7)");
        slime[46] = true; // slime on the line, past x 5
        assert_eq!(at(&slime, &agar, 3), 46, "a line that hits keeps its own hit");
        slime[46] = false;
        agar[44] = false; // the line ends at a wall at x 4
        assert_eq!(at(&slime, &agar, 3), NONE, "nothing beside the line before the wall");
        agar[44] = true;
        // Both sides at one distance: the plus side (down) first.
        let mut two = vec![false; w * h];
        two[3 * w + 1] = true;
        two[5 * w + 1] = true;
        assert_eq!(trace(w, h, &line, 1, true, 0, &vec![true; w * h], |_| false, |i| two[i], |_| false), 51);
        // A lone walker whose trail is too faint to stop a shot: a plain
        // shot flies through it, a seeker strikes it on its line, and one
        // beside the line within its catch.
        let none = vec![false; w * h];
        let mut lone = vec![false; w * h];
        lone[66] = true; // two rows down from x 6
        let walk = |lone: &Vec<bool>, reach, walks| trace(w, h, &line, reach, walks, 0, &vec![true; w * h], |_| false, |i| none[i], |i| lone[i]);
        assert_eq!((walk(&lone, 0, true), walk(&lone, 1, true), walk(&lone, 2, true)), (NONE, NONE, 66));
        lone[47] = true; // on the line at x 7
        assert_eq!((walk(&lone, 0, false), walk(&lone, 0, true), walk(&lone, 2, true)), (NONE, 47, 47), "on its line first");
        // Behind slime on its line, a walker on the line before it.
        let mut far = vec![false; w * h];
        far[46] = true;
        assert_eq!(trace(w, h, &line, 0, true, 0, &vec![true; w * h], |_| false, |i| far[i], |i| i == 43), 43);
    }

    #[test]
    fn slime_is_the_trail_the_game_curve_draws_at_26() {
        let knee = 3.0;
        let v = slime_trail(knee);
        assert!(((1.0 - (-v / knee).exp()) - SLIME_LOOK).abs() < 1e-6);
    }

    fn world() -> BigDish {
        let mut p = BigParams::today();
        p.scale = 2;
        p.scent_coarse = false;
        p.walkers = 3000;
        p.crystal_charge = 64.0;
        p.crystal_eat = 0.005;
        p.seed = 3;
        let mut d = BigDish::new(p);
        for _ in 0..40 {
            d.tick();
        }
        d
    }

    /// A unit aims at the densest block it can see (`sees`): a wall across
    /// the line to its first aim turns it to another block, one it sees.
    #[test]
    fn a_unit_aims_only_at_slime_it_can_see() {
        let mut d = world();
        let (w, h) = (d.w, d.h);
        let unit = |i: usize| UnitIn { x: (i % w) as f32 + 0.5, y: (i / w) as f32 + 0.5, touch: 3.0, sight: 30.0, take_r: 0.0, take: 0.0, smell_r: 0.0, smell: 0.0, over: false, prey: false };
        let aim = |d: &BigDish, i: usize| read(d, &[unit(i)])[0];
        // A unit on open agar whose aim is at least 10 cells off.
        let (at, first) = (0..w * h)
            .step_by(7)
            .filter(|&i| d.agar[i])
            .find_map(|i| {
                let (_, b, n) = aim(&d, i);
                let b = b?;
                let c = block_centre(w, b);
                (n > 0 && ((i % w) as f32 - c.0).hypot((i / w) as f32 - c.1) >= 10.0).then_some((i, b))
            })
            .expect("a unit with slime in sight");
        let from = ((at % w) as i64, (at / w) as i64);
        let nbw = w.div_ceil(BIN) as i64;
        let to = block_cell(w, h, first as i64 % nbw, first as i64 / nbw);
        assert!(sees(w, &d.agar, from, to));
        // Wall off the middle of that line.
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let n = dx.abs().max(dy.abs());
        let mid = ((from.1 + dy * (n / 2) / n) as usize) * w + (from.0 + dx * (n / 2) / n) as usize;
        d.agar[mid] = false;
        assert!(!sees(w, &d.agar, from, to));
        let (_, b, _) = aim(&d, at);
        assert_ne!(b, Some(first), "aimed through the wall");
        if let Some(b) = b {
            assert!(sees(w, &d.agar, from, block_cell(w, h, b as i64 % nbw, b as i64 / nbw)), "the new aim is seen");
        }
        d.agar[mid] = true;
        assert_eq!(aim(&d, at).1, Some(first), "open again, the first aim");
    }

    #[test]
    fn a_shot_stops_at_the_first_slime_and_kills_there() {
        let mut d = world();
        let slime = slime_trail(3.0);
        let (w, h) = (d.w, d.h);
        // A line from a cell that is not slime into the thickest cell.
        let thick = (0..w * h).max_by(|&a, &b| d.trail[a].total_cmp(&d.trail[b])).unwrap();
        let (tx, ty) = ((thick % w) as f32 + 0.5, (thick / w) as f32 + 0.5);
        let from = (0..w * h)
            .find(|&i| {
                let r = ((i % w) as f32 - tx).hypot((i / w) as f32 - ty);
                d.agar[i] && d.trail[i] < slime / 4.0 && (12.0..30.0).contains(&r)
            })
            .expect("a clear cell near the mould");
        let from = ((from % w) as f32 + 0.5, (from / w) as f32 + 0.5);
        let alive = |d: &BigDish| (0..d.walkers.len()).filter(|&k| d.lives(k) && (d.life.is_empty() || d.life[k] != LIFE_DEAD)).count();
        let before = alive(&d);
        // The first slime cell on the line, not the thickest.
        let cells = path(w, h, from, (tx, ty));
        let first = cells.iter().map(|&i| i as usize).take_while(|&i| d.agar[i]).find(|&i| d.trail[i] >= slime).expect("the line reaches slime");
        assert_ne!(first, thick, "this line meets thinner slime first");
        let out = shots(&mut d, &[ShotIn { from, to: (tx, ty), r: 3.0, over: false }], slime, 0, 0.0, (0, 0.0, 1.0));
        let hit = out[0].hit.expect("the line reaches slime");
        assert_eq!(((first % w) as f32 + 0.5, (first / w) as f32 + 0.5), hit);
        assert!(out[0].killed > 0, "walkers die where it hits");
        assert_eq!(before - alive(&d), out[0].killed as usize);
        let (hx, hy) = (hit.0 as i64, hit.1 as i64);
        for i in disc(w, h, hx, hy, r2(3.0)) {
            assert_eq!(d.trail[i], 0.0, "the strike clears the trail");
        }
        assert!(d.alarm.is_empty(), "no alarm field unless a tier turns it on");
    }

    #[test]
    fn with_the_alarm_on_a_hit_lays_it_for_the_tiers() {
        let mut d = world();
        let (w, h) = (d.w, d.h);
        // The Swarmer's field, turned on mid-game as `BigDish::new` would.
        d.p.alarm_keep = 0.98;
        d.alarm = vec![0.0; w * h];
        let thick = (0..w * h).max_by(|&a, &b| d.trail[a].total_cmp(&d.trail[b])).unwrap();
        let at = ((thick % w) as f32 + 0.5, (thick / w) as f32 + 0.5);
        // A shot that starts on slime hits its first cell.
        let out = shots(&mut d, &[ShotIn { from: at, to: (at.0 + 5.0, at.1), r: 3.0, over: false }], slime_trail(3.0), 0, 0.0, (0, 0.0, 1.0));
        let hit = out[0].hit.expect("it starts on slime");
        let (hx, hy) = (hit.0 as i64, hit.1 as i64);
        let near: Vec<usize> = disc(w, h, hx, hy, r2(SHOT_ALARM_R * 3.0)).collect();
        for &i in &near {
            assert_eq!(d.alarm[i], if d.agar[i] { SHOT_ALARM } else { 0.0 });
        }
        let total: f32 = d.alarm.iter().sum();
        let laid: f32 = near.iter().map(|&i| d.alarm[i]).sum();
        assert_eq!(total, laid, "alarm only within twice the radius");
        assert!(laid > 0.0);
    }

    #[test]
    fn a_hit_lays_its_crater_on_the_strikes_cells_and_the_next_shot_flies_on() {
        let mut d = world();
        let (w, h) = (d.w, d.h);
        let slime = slime_trail(3.0);
        let thick = (0..w * h).max_by(|&a, &b| d.trail[a].total_cmp(&d.trail[b])).unwrap();
        let at = ((thick % w) as f32 + 0.5, (thick / w) as f32 + 0.5);
        let shot = ShotIn { from: at, to: (at.0 + 12.0, at.1), r: 2.0, over: false };
        // Without a crater no field appears.
        let mut plain = d.clone();
        shots(&mut plain, &[shot], slime, 0, 0.0, (0, 0.0, 1.0));
        assert!(plain.scorch.is_empty(), "crater 0 lays none");
        let out = shots(&mut d, &[shot], slime, 90, 0.0, (0, 0.0, 1.0));
        let hit = out[0].hit.expect("it starts on slime");
        let (hx, hy) = (hit.0 as i64, hit.1 as i64);
        let cells: Vec<usize> = disc(w, h, hx, hy, r2(2.0)).collect();
        for i in 0..w * h {
            let want = if cells.contains(&i) && d.agar[i] { 90 } else { 0 };
            assert_eq!(d.scorch[i], want, "cell {i}");
        }
        // A longer crater keeps the longer; a shorter one does not cut it.
        shots(&mut d, &[shot], slime, 30, 0.0, (0, 0.0, 1.0));
        assert!(cells.iter().all(|&i| !d.agar[i] || d.scorch[i] == 90));
        // With the struck cells' trail held under slime, a second shot down
        // the same line lands farther on: the hole deepens.
        let mut a = d.clone();
        for _ in 0..4 {
            a.tick();
        }
        let next = shots(&mut a, &[shot], slime, 90, 0.0, (0, 0.0, 1.0))[0].hit;
        let mut b = plain.clone();
        for _ in 0..4 {
            b.tick();
        }
        let again = shots(&mut b, &[shot], slime, 0, 0.0, (0, 0.0, 1.0))[0].hit;
        let far = |h: Option<(f32, f32)>| h.map_or(f32::INFINITY, |(x, _)| x - at.0);
        assert!(far(next) > far(again), "crater {next:?} against none {again:?}");
    }

    /// With the cone (`BigParams::scorch_cone`) a struck cell gets the
    /// shot's steps less a share by its squared distance from the hit: all
    /// of them at the hit, fewer toward the rim, and none off the disc.
    #[test]
    fn a_cone_crater_lays_fewer_steps_toward_the_rim() {
        let mut d = world();
        d.p.scorch_cone = true;
        let (w, h) = (d.w, d.h);
        let thick = (0..w * h).max_by(|&a, &b| d.trail[a].total_cmp(&d.trail[b])).unwrap();
        let at = ((thick % w) as f32 + 0.5, (thick / w) as f32 + 0.5);
        let shot = ShotIn { from: at, to: (at.0 + 12.0, at.1), r: 2.0, over: false };
        let out = shots(&mut d, &[shot], slime_trail(3.0), 90, 0.0, (0, 0.0, 1.0));
        let (hx, hy) = out[0].hit.map(|(x, y)| (x as i64, y as i64)).expect("it starts on slime");
        let r2 = r2(2.0);
        let cells: Vec<usize> = disc(w, h, hx, hy, r2).collect();
        for i in 0..w * h {
            let (dx, dy) = ((i % w) as i64 - hx, (i / w) as i64 - hy);
            let want = if cells.contains(&i) && d.agar[i] { 90 - 90 * (dx * dx + dy * dy) as u16 / (r2 as u16 + 1) } else { 0 };
            assert_eq!(d.scorch[i], want, "cell {i}");
        }
        assert_eq!(d.scorch[hy as usize * w + hx as usize], 90, "all of them at the hit");
    }

    /// The sink (`Frame::sink`): the blast is centred on the last slime
    /// along the line within its reach of the first slime it met, and never
    /// past the agar. Against a strand it stays on the strand.
    #[test]
    fn a_hit_sinks_its_blast_to_the_last_slime_within_reach() {
        let mut d = world();
        let (w, h) = (d.w, d.h);
        let slime = slime_trail(3.0);
        // A clear agar row, 30 cells long, with no walkers on it.
        let (x0, y) = (0..h)
            .flat_map(|y| (0..w.saturating_sub(30)).map(move |x| (x, y)))
            .find(|&(x, y)| (x..x + 30).all(|x| d.agar[y * w + x]))
            .expect("a row of agar");
        for x in x0..x0 + 30 {
            d.trail[y * w + x] = 0.0;
        }
        let at = |x: usize| y * w + x;
        let shot = ShotIn { from: (x0 as f32 + 0.5, y as f32 + 0.5), to: (x0 as f32 + 29.5, y as f32 + 0.5), r: 3.0, over: false };
        let hit_x = |d: &BigDish, sink: f32| shots(&mut d.clone(), &[shot], slime, 0, sink, (0, 0.0, 1.0))[0].hit.map(|(x, _)| x as usize);
        // A strand one cell wide at x0 + 10: the blast stays on it.
        d.trail[at(x0 + 10)] = 2.0 * slime;
        assert_eq!(hit_x(&d, 0.0), Some(x0 + 10));
        assert_eq!(hit_x(&d, 1.0), Some(x0 + 10), "the blast stays on a strand");
        // Slime two and four cells on: the sink of one strike radius (r2 9)
        // reaches the first, not the second; a sink of 1.5 (r2 20) both.
        d.trail[at(x0 + 12)] = 2.0 * slime;
        d.trail[at(x0 + 14)] = 2.0 * slime;
        assert_eq!(hit_x(&d, 0.0), Some(x0 + 10), "no sink: the edge");
        assert_eq!(hit_x(&d, 1.0), Some(x0 + 12));
        assert_eq!(hit_x(&d, 1.5), Some(x0 + 14));
        assert_eq!((sink_r2(1.0, 9), sink_r2(1.5, 9), sink_r2(0.0, 9), sink_r2(-1.0, 9)), (9, 20, 0, 0));
        // A wall between stops the sink: the cells past it are not reached.
        d.agar[at(x0 + 11)] = false;
        assert_eq!(hit_x(&d, 1.5), Some(x0 + 10), "the sink does not cross off the agar");
        d.agar[at(x0 + 11)] = true;
        // A thick body: the blast sinks one strike radius in.
        for x in x0 + 10..x0 + 30 {
            d.trail[at(x)] = 2.0 * slime;
        }
        assert_eq!(hit_x(&d, 1.0), Some(x0 + 13), "one strike radius in");
    }

    /// A walker that wanders into a crater stops the next shot there, though
    /// the cell holds no trail: the hole never hides the mould from the
    /// squad (the rush's squad was wiped on 12 of 16 race seeds while shots
    /// flew over walkers in the hole).
    #[test]
    fn a_walker_in_a_crater_stops_the_shot() {
        let mut d = world();
        let (w, h) = (d.w, d.h);
        let slime = slime_trail(3.0);
        let thick = (0..w * h).max_by(|&a, &b| d.trail[a].total_cmp(&d.trail[b])).unwrap();
        let at = ((thick % w) as f32 + 0.5, (thick / w) as f32 + 0.5);
        let line = path(w, h, at, (at.0 + 12.0, at.1));
        let shot = ShotIn { from: at, to: (at.0 + 12.0, at.1), r: 2.0, over: false };
        shots(&mut d, &[shot], slime, 900, 0.0, (0, 0.0, 1.0));
        // Tick until a living walker stands on a crater cell of the line
        // before any slime on it, then shoot again.
        let first = |d: &BigDish| -> Option<(usize, bool)> {
            line.iter().map(|&i| i as usize).take_while(|&i| d.agar[i]).find_map(|i| {
                if d.trail[i] >= slime {
                    Some((i, false))
                } else if d.scorch[i] > 0 && d.occupancy()[i] > 0 {
                    Some((i, true))
                } else {
                    None
                }
            })
        };
        let mut found = None;
        for _ in 0..200 {
            d.tick();
            if let Some((i, true)) = first(&d) {
                found = Some(i);
                break;
            }
        }
        let i = found.expect("a walker steps into the crater on the line");
        assert!(d.trail[i] < slime, "the cell holds no slime");
        let hit = shots(&mut d, &[shot], slime, 900, 0.0, (0, 0.0, 1.0))[0].hit.expect("the shot meets the walker");
        assert_eq!((hit.0 as usize, hit.1 as usize), (i % w, i / w), "it stops at the walker in the crater");
    }
}
