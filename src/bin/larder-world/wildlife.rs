//! The window's wildlife (Scott's card 2026-12-08 20:42Z: grazers, birds
//! and fish built together): `world::fauna`'s animals made for each map,
//! stepped by game time and fed what the game shows each frame, then
//! drawn as marks (`App::marks`). Nothing the game reads comes from here.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use pixels::wgpu;
use slime_mould::gpu::larder_world::GpuWorld;
use slime_mould::gpu::Engine;
use slime_mould::mould::larder_world::{Game, Kind, World};
use slime_mould::world::fauna::{Bullet, Drawn, Fauna, FrontLook, FrontSeen, Ground, HeatLook, HoldLook, Now, PlantLook, Shot, SlimeGrid, SlimeLook};

/// How often the animals look at the slime again, game seconds.
const SLIME_EVERY: f32 = 0.5;
/// Frames the animals wait for their first look at the slime before
/// they are made without it (it is in within a frame or two).
const WAIT_FRAMES: u32 = 30;
/// Animals made after the game's first moments fade in over this long.
const FADE_IN: f32 = 1.2;

/// Off only for timing it (`LARDER_WILDLIFE=0`, the 1070's A/B); on in play.
/// With it, `LARDER_WILDLIFE_LOG` (counts, cost) and `LARDER_WILDLIFE_DUMP=FILE`
/// (each frame's animals), read once.
struct Env {
    on: bool,
    log: bool,
    dump: Option<String>,
}

fn env() -> &'static Env {
    static ENV: std::sync::OnceLock<Env> = std::sync::OnceLock::new();
    ENV.get_or_init(|| Env {
        on: std::env::var("LARDER_WILDLIFE").map_or(true, |v| v != "0"),
        log: std::env::var("LARDER_WILDLIFE_LOG").is_ok(),
        dump: std::env::var("LARDER_WILDLIFE_DUMP").ok(),
    })
}

/// The animals' own look at the slime: the engine's walkers a fine cell
/// (`Engine::occ`) copied to a buffer of their own and mapped when the GPU
/// gets to it, never waited for. Not `World::mould_grid` (the review,
/// 12-08): the grid the world holds is the square the game's rules last
/// asked for, and in ordinary play none may be asked for at all, so the
/// animals grazed on the slime; and asking for one would change what the
/// rules' next ask reads (a held grid, not a fresh read-back), so a game
/// played with the animals would part from its replay without them.
struct SlimeEye {
    buf: Option<wgpu::Buffer>,
    ready: Arc<AtomicBool>,
    /// A copy is out, and frames since it was asked for.
    out: Option<u32>,
    asked: f32,
    /// When it was last asked for in real time (fast forward runs game
    /// time quickly: the copies are capped in real time too).
    asked_real: Option<std::time::Instant>,
    /// Mapped and handed to a worker, which unmaps it (tier A's eyes).
    lent: bool,
}

impl SlimeEye {
    fn new() -> Self {
        SlimeEye { buf: None, ready: Arc::new(AtomicBool::new(false)), out: None, asked: f32::NEG_INFINITY, asked_real: None, lent: false }
    }

    /// A fresh copy asked for, once each `SLIME_EVERY` game seconds.
    fn ask(&mut self, e: &Engine, cells: usize, t: f32) {
        self.ask_from(e, (&e.occ, 0), cells, t, SLIME_EVERY, 0.0);
    }

    /// The same for `cells` words of `src` from byte `src.1`, once each
    /// `every` game seconds and `real` real seconds (tier A's eyes on the
    /// front's fields and the plants).
    fn ask_from(&mut self, e: &Engine, src: (&wgpu::Buffer, u64), cells: usize, t: f32, every: f32, real: f32) {
        if self.out.is_some() || self.lent || (t - self.asked < every && t >= self.asked) || self.asked_real.is_some_and(|r| r.elapsed().as_secs_f32() < real) {
            return;
        }
        let (src, at) = src;
        let bytes = ((cells * 4) as u64).min(src.size().saturating_sub(at)) & !3;
        if bytes == 0 {
            return;
        }
        if self.buf.as_ref().is_none_or(|b| b.size() != bytes) {
            self.buf = Some(e.device.create_buffer(&wgpu::BufferDescriptor { label: Some("wildlife slime"), size: bytes, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }));
        }
        let Some(buf) = self.buf.as_ref() else { return };
        let mut enc = e.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("wildlife slime") });
        enc.copy_buffer_to_buffer(src, at, buf, 0, bytes);
        e.queue.submit([enc.finish()]);
        self.ready.store(false, Ordering::Release);
        let ready = Arc::clone(&self.ready);
        buf.map_async(wgpu::MapMode::Read, .., move |r| {
            if r.is_ok() {
                ready.store(true, Ordering::Release);
            }
        });
        self.out = Some(0);
        self.asked = t;
        self.asked_real = Some(std::time::Instant::now());
    }

    /// Whether the copy is in (after the frame's `poll`); one that never
    /// comes (a lost device) is dropped and asked for again.
    fn arrived(&mut self) -> bool {
        let Some(n) = self.out else { return false };
        if self.ready.load(Ordering::Acquire) {
            return true;
        }
        self.out = if n > 240 { None } else { Some(n + 1) };
        if self.out.is_none() {
            self.buf = None;
        }
        false
    }

    /// The copy, once in: each fine cell's walkers, as the engine keeps
    /// them (copied out, so a worker thread can sum them).
    fn take(&mut self) -> Option<Vec<u8>> {
        if !self.arrived() {
            return None;
        }
        let buf = self.buf.as_ref()?;
        let bytes = buf.get_mapped_range(..).to_vec();
        buf.unmap();
        self.out = None;
        Some(bytes)
    }

    /// The mapped buffer, once in, lent to a worker that reads and unmaps
    /// it (`read_lent`); `give_back` when the worker is done.
    fn lend(&mut self) -> Option<wgpu::Buffer> {
        if !self.arrived() {
            return None;
        }
        let buf = self.buf.clone()?;
        self.out = None;
        self.lent = true;
        Some(buf)
    }

    fn give_back(&mut self) {
        self.lent = false;
    }
}

/// A lent eye's floats, read on the worker, and the buffer unmapped.
fn read_lent(buf: Option<wgpu::Buffer>) -> Option<Vec<f32>> {
    let buf = buf?;
    let v: Vec<f32> = buf.get_mapped_range(..).chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    buf.unmap();
    Some(v)
}

/// Tier A's eyes (2026-12-11; the review's cadence, so a copy is never
/// big and frequent at once): the front's muster and call once a game
/// second on a planet with a front, its mass twice a second while it
/// holds, fire's heat once a second while fire burns, the plants every
/// ten seconds. Planet 8's map is about a million cells: 4 MB a block.
struct Senses {
    front: SlimeEye,
    mass: SlimeEye,
    heat: SlimeEye,
    plants: SlimeEye,
    /// The worker reading them, and the game time it started.
    job: Option<(std::thread::JoinHandle<Sensed>, f32)>,
}

const FRONT_EVERY: f32 = 1.0;
const MASS_EVERY: f32 = 0.5;
const HEAT_EVERY: f32 = 1.0;
const PLANTS_EVERY: f32 = 10.0;

#[derive(Default)]
struct Sensed {
    front: Option<FrontLook>,
    holds: Option<HoldLook>,
    heat: Option<HeatLook>,
    plants: Option<PlantLook>,
}

impl Senses {
    fn new() -> Self {
        Senses { front: SlimeEye::new(), mass: SlimeEye::new(), heat: SlimeEye::new(), plants: SlimeEye::new(), job: None }
    }

    /// Fresh copies asked for, as each is due.
    fn ask(&mut self, g: &Game<GpuWorld>, t: f32) {
        let e = &g.world.e;
        let cells = e.cells as usize;
        let front = g.world.front_now();
        if front.is_some() {
            self.front.ask_from(e, e.germ_block(6), 2 * cells, t, FRONT_EVERY, 0.25);
        }
        if front.is_some_and(|f| f.holding > 0) {
            self.mass.ask_from(e, e.germ_block(8), cells, t, MASS_EVERY, 0.15);
        }
        if e.fire_on {
            if let Some(src) = e.plant_block(4) {
                self.heat.ask_from(e, src, cells, t, HEAT_EVERY, 0.25);
            }
        }
        if let Some(src) = e.plant_block(2) {
            self.plants.ask_from(e, src, cells, t, PLANTS_EVERY, 2.0);
        }
    }

    /// Those in, read and summed on one worker; what it made, once done.
    fn work(&mut self, fauna: &mut Fauna, w: usize, h: usize, t: f32) {
        if let Some((job, at)) = self.job.take() {
            if !(job.is_finished() || t - at >= WORKER_LAG || t < at) {
                self.job = Some((job, at));
                return;
            }
            let got = job.join().unwrap_or_default();
            for eye in [&mut self.front, &mut self.mass, &mut self.heat, &mut self.plants] {
                eye.give_back();
            }
            if let Some(f) = got.front {
                fauna.see_front(f);
            }
            if let Some(hl) = got.holds {
                fauna.see_holds(hl);
            }
            if let Some(hl) = got.heat {
                fauna.see_heat(hl);
            }
            if let Some(p) = got.plants {
                fauna.see_plants(p);
            }
        }
        let (front, mass, heat, plants) = (self.front.lend(), self.mass.lend(), self.heat.lend(), self.plants.lend());
        if front.is_none() && mass.is_none() && heat.is_none() && plants.is_none() {
            return;
        }
        let cells = fauna.cells();
        self.job = Some((
            std::thread::spawn(move || {
                let n = w * h;
                Sensed {
                    front: read_lent(front).map(|v| {
                        let (m, c) = v.split_at(n.min(v.len()));
                        Fauna::front_look(m, c, w, h, cells)
                    }),
                    holds: read_lent(mass).map(|v| Fauna::hold_look(&v, w, h, cells)),
                    heat: read_lent(heat).map(|v| Fauna::heat_look(&v, w, h, cells)),
                    plants: read_lent(plants).map(|v| Fauna::plant_look(&v, w, h, cells)),
                }
            }),
            t,
        ));
    }
}

/// While the front holds no walkers, the animals hear of no holds.
fn no_holds(fauna: &mut Fauna) {
    fauna.see_holds(HoldLook::default());
}

/// The walkers a fine cell (`SlimeEye::take`) summed in squares of `bin`.
fn sum_grid(bytes: &[u8], w: usize, h: usize, bin: usize) -> Vec<u32> {
    let gw = w.div_ceil(bin);
    let mut grid = vec![0u32; gw * h.div_ceil(bin)];
    for (i, c) in bytes.chunks_exact(4).take(w * h).enumerate() {
        let n = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        if n > 0 {
            grid[(i / w / bin) * gw + (i % w) / bin] += n;
        }
    }
    grid
}

/// What making the animals reads, owned, so it is made on a worker
/// thread (the 1070's timing, 12-09: made in the frame, the first frame
/// took 47 ms on planet 4 and 73 ms on planet 5).
struct Makings {
    w: usize,
    h: usize,
    u: f32,
    wet: Vec<bool>,
    rock: Vec<bool>,
    wall: Vec<bool>,
    plant: Vec<f32>,
    flow: Vec<u8>,
    crystals: Vec<((f32, f32), f32)>,
    trees: Vec<((f32, f32), f32)>,
    landing: Option<(f32, f32)>,
    elev: Vec<u16>,
    deep: Vec<bool>,
    nests: Vec<(f32, f32)>,
    flora: Option<u8>,
    seed: u64,
    soldiers: Vec<(f32, f32, bool)>,
    bare: Vec<bool>,
}

impl Makings {
    fn of(g: &Game<GpuWorld>, depth: &[u8], key: u64) -> Self {
        let d = &g.world.e.dish;
        let scale = g.world.scale().max(1.0);
        Makings {
            w: d.w,
            h: d.h,
            u: (scale * g.rules.touch / 3.0).max(0.25),
            wet: d.wet.clone(),
            rock: d.rock.clone(),
            wall: d.wall.clone(),
            plant: d.plant.clone(),
            flow: (0..d.w * d.h).map(|i| if d.wet.get(i).copied().unwrap_or(false) { depth.get(i).copied().unwrap_or(0) } else { 0 }).collect(),
            // (`crystals()` holds each one's charge; its radius is `crystal_r`.)
            crystals: g.world.crystals().iter().enumerate().map(|(i, c)| (c.0, g.world.crystal_r(i))).collect(),
            trees: d.trunks(),
            landing: g.world.landing(),
            elev: d.elev.clone(),
            deep: if d.soil.is_empty() { Vec::new() } else { (0..d.w * d.h).map(|i| d.deep(i)).collect() },
            // the slime's starts are dish cells
            nests: d.homes.iter().map(|&(x, y)| (x * scale, y * scale)).collect(),
            flora: d.flora_of,
            seed: key,
            soldiers: g.soldiers.iter().map(|s| (s.x, s.y, s.alive)).collect(),
            bare: g.world.trees_bare(),
        }
    }

    /// The animals, with the slime as `bytes` show it (`SlimeEye::take`), if in.
    fn make(self, t: f32, bytes: Option<Vec<u8>>, bin: usize) -> Fauna {
        let grid = bytes.map(|b| sum_grid(&b, self.w, self.h, bin));
        let gw = self.w.div_ceil(bin);
        let slime = grid.as_ref().filter(|v| !v.is_empty() && gw > 0).map(|v| SlimeGrid { counts: v, gw, bin: bin as f32 });
        let seen = slime.is_some();
        let ground = Ground {
            w: self.w,
            h: self.h,
            u: self.u,
            wet: &self.wet,
            rock: &self.rock,
            wall: &self.wall,
            plant: &self.plant,
            flow: &self.flow,
            crystals: &self.crystals,
            trees: &self.trees,
            landing: self.landing,
            elev: &self.elev,
            deep: &self.deep,
            nests: &self.nests,
            flora: self.flora,
            seed: self.seed,
        };
        let now = Now { t, soldiers: &self.soldiers, stepped: true, shots: &[], bullets: &[], bare: (!self.bare.is_empty()).then_some(self.bare.as_slice()), slime, wall: None, front: None, turrets: &[], charge: &[] };
        let made = std::time::Instant::now();
        let f = Fauna::new(&ground, &now);
        if env().log {
            let made = made.elapsed().as_secs_f64() * 1e3;
            let (gz, bd, fi) = f.counts();
            println!("wildlife: {gz} grazers, {bd} birds, {fi} fish (u {:.2}, map {}x{}, made for t {t:.2} in {made:.1} ms on a worker, slime seen {seen})\n{}\n{}", self.u, self.w, self.h, f.survey(), f.where_());
        }
        f
    }
}

/// Game seconds a worker may run behind before the frame waits for it
/// (only in a film, whose frames are game seconds apart; in play a worker
/// is done within a few frames).
const WORKER_LAG: f32 = 0.25;

pub(super) struct Wildlife {
    /// The animals, once the first look at the slime is in.
    fauna: Option<Fauna>,
    /// The map it was made for (size, trees, landing).
    key: u64,
    eye: SlimeEye,
    /// Frames drawn while waiting for the first look.
    waited: u32,
    /// The animals being made, and the game time it started.
    making: Option<(std::thread::JoinHandle<Fauna>, f32)>,
    /// The slime being read for them, and the game time it started.
    looking: Option<(std::thread::JoinHandle<SlimeLook>, f32)>,
    /// A worker panicked: no animals on this map.
    failed: bool,
    last_t: f32,
    /// The game's own time at the last frame: a new step's shots are fed
    /// once (the game keeps a step's shots for every frame drawn after it).
    last_game: f32,
    bare_t: f32,
    walls: u32,
    pub(super) ground: Vec<Drawn>,
    pub(super) air: Vec<Drawn>,
    /// Tier A's eyes (the front, fire, plants) and their worker.
    senses: Senses,
    turrets: Vec<(f32, f32)>,
    charge: Vec<f32>,
    /// Flocks put up by the slime, its front or a fire, for the sound:
    /// where (world cells) and how many birds (`App::hear` takes them).
    pub(super) wings: Vec<((f32, f32), u32)>,
    /// Grazers wading a ford (world cells, reach), pressed into the
    /// water's ripples with the soldiers (`View::set_waders`).
    pub(super) waders: Vec<(f32, f32, f32)>,
    /// Shots and bullets as `Now` takes them (kept to save allocating).
    shots: Vec<Shot>,
    bullets: Vec<Bullet>,
    soldiers: Vec<(f32, f32, bool)>,
    /// Its cost (the log): ms summed, the most, frames; and the frame
    /// that started making it (copying what the worker reads).
    ms: (f64, f64, u64),
    made_ms: f64,
    /// When they were made, and how much of them shows now.
    made_t: f32,
    pub(super) fade: f32,
}

fn map_key(g: &Game<GpuWorld>) -> u64 {
    let d = &g.world.e.dish;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(d.w as u64);
    mix(d.h as u64);
    for &((x, y), r) in d.trunks().iter().take(64) {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
        mix(r.to_bits() as u64);
    }
    if let Some((x, y)) = d.landing {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
    }
    for &(x, y) in d.piles.iter().take(16) {
        mix(x.to_bits() as u64);
        mix(y.to_bits() as u64);
    }
    h
}

/// The animals to game time `t` (the game's time and the share of a step
/// drawn between steps), made anew for a new map.
pub(super) fn frame(w: &mut Option<Wildlife>, g: &Game<GpuWorld>, depth: &[u8], t: f32) {
    let d = &g.world.e.dish;
    // The caves and the core keep none (`world::fauna`): skip the reads too.
    if !env().on || matches!(d.flora_of, Some(6) | Some(7)) {
        *w = None;
        return;
    }
    let t0 = std::time::Instant::now();
    let key = map_key(g);
    if w.as_ref().is_some_and(|x| x.key != key || t + 0.5 < x.last_t) {
        *w = None;
    }
    let x = w.get_or_insert_with(|| Wildlife {
        fauna: None,
        key,
        eye: SlimeEye::new(),
        waited: 0,
        making: None,
        looking: None,
        failed: false,
        last_t: t,
        last_game: g.time(),
        bare_t: t,
        walls: g.walls,
        ground: Vec::new(),
        air: Vec::new(),
        senses: Senses::new(),
        turrets: Vec::new(),
        charge: Vec::new(),
        wings: Vec::new(),
        waders: Vec::new(),
        shots: Vec::new(),
        bullets: Vec::new(),
        soldiers: Vec::new(),
        ms: (0.0, 0.0, 0),
        made_ms: 0.0,
        made_t: t,
        fade: 1.0,
    });
    if x.failed {
        x.ground.clear();
        x.air.clear();
        return;
    }
    let bin = (g.world.scale().max(1.0) as usize).max(1);
    let e = &g.world.e;
    // One poll a frame for every eye's copy.
    let _ = e.device.poll(wgpu::PollType::Poll);
    if x.fauna.is_none() {
        match x.making.take() {
            // Made on a worker; taken when done (or waited for in a film).
            Some((job, at)) => {
                if !(job.is_finished() || t - at >= WORKER_LAG || t < at) {
                    x.making = Some((job, at));
                    return;
                }
                let Ok(f) = job.join() else {
                    x.failed = true;
                    return;
                };
                x.fauna = Some(f);
                x.made_t = t;
                x.last_t = t;
                x.last_game = g.time();
                x.bare_t = t;
                x.walls = g.walls;
            }
            // Started once the slime is seen, so none is put down on it.
            None => {
                let bytes = x.eye.take();
                x.eye.ask(e, d.w * d.h, t);
                if bytes.is_none() && x.waited < WAIT_FRAMES {
                    x.waited += 1;
                    return;
                }
                let makings = Makings::of(g, depth, key);
                x.making = Some((std::thread::spawn(move || makings.make(t, bytes, bin)), t));
                x.made_ms = t0.elapsed().as_secs_f64() * 1e3;
                return;
            }
        }
    }
    let Some(fauna) = x.fauna.as_mut() else { return };
    // The slime, read on a worker twice a game second.
    if let Some((job, at)) = x.looking.take() {
        if job.is_finished() || t - at >= WORKER_LAG || t < at {
            match job.join() {
                Ok(look) => fauna.see(look),
                Err(_) => {
                    x.failed = true;
                    return;
                }
            }
        } else {
            x.looking = Some((job, at));
        }
    }
    if x.looking.is_none() {
        if let Some(bytes) = x.eye.take() {
            let (w, h, cells) = (d.w, d.h, fauna.cells());
            x.looking = Some((std::thread::spawn(move || Fauna::look(&SlimeGrid { counts: &sum_grid(&bytes, w, h, bin), gw: w.div_ceil(bin), bin: bin as f32 }, cells)), t));
        }
        x.eye.ask(e, d.w * d.h, t);
    }
    let stepped = g.time() > x.last_game;
    x.shots.clear();
    x.bullets.clear();
    if stepped {
        for s in &g.last_shots {
            let by = match (s.by, s.turret) {
                (Some(k), _) => k as u32,
                (None, Some(k)) => 100_000 + k as u32,
                _ => 200_000,
            };
            x.shots.push((s.from, s.to, s.fired, by));
        }
        for b in &g.bullets {
            x.bullets.push((b.at, b.dir, b.left));
        }
    }
    x.soldiers.clear();
    x.soldiers.extend(g.soldiers.iter().map(|s| (s.x, s.y, s.alive)));
    let bare = (t - x.bare_t >= 1.0).then(|| g.world.trees_bare()).filter(|b| !b.is_empty());
    if bare.is_some() {
        x.bare_t = t;
    }
    let walls = (g.walls != x.walls).then_some(d.wall.as_slice());
    // Tier A (12-11): the front as the game reads it each frame, the
    // turrets standing, and the front's fields, fire and plants as the
    // senses' worker last read them.
    let front = g.world.front_now().map(|f| FrontSeen { lunging: f.lunging, at: f.at, holding: f.holding });
    if front.is_none_or(|f| f.holding == 0) {
        no_holds(fauna);
    }
    x.turrets.clear();
    x.turrets.extend(g.buildings.iter().filter(|b| b.alive && b.built >= 1.0 && matches!(b.kind, Kind::Turret | Kind::Mortar | Kind::Sprayer | Kind::Hunter)).map(|b| b.at));
    x.senses.work(fauna, d.w, d.h, t);
    x.senses.ask(g, t);
    // each crystal's charge, for the herds coming back to a drained one
    x.charge.clear();
    x.charge.extend(g.world.crystals().iter().map(|c| c.1));
    let now = Now { t, soldiers: &x.soldiers, stepped, shots: &x.shots, bullets: &x.bullets, bare: bare.as_deref(), slime: None, wall: walls, front, turrets: &x.turrets, charge: &x.charge };
    fauna.step(&now);
    x.wings.extend(fauna.take_flushes());
    if x.wings.len() > 16 {
        let cut = x.wings.len() - 16;
        x.wings.drain(..cut);
    }
    x.walls = g.walls;
    x.last_t = t;
    x.last_game = g.time();
    draw(x, t, t0);
}

/// This frame's animals to draw, and the log's lines.
fn draw(x: &mut Wildlife, t: f32, t0: std::time::Instant) {
    let Some(fauna) = x.fauna.as_ref() else { return };
    x.fade = if x.made_t < 0.3 { 1.0 } else { ((t - x.made_t) / FADE_IN).clamp(0.0, 1.0) };
    x.ground.clear();
    x.air.clear();
    fauna.drawn(&mut x.ground, &mut x.air);
    x.waders.clear();
    fauna.waders(&mut x.waders);
    // Each frame's animals as drawn, one line a frame (`LARDER_WILDLIFE_DUMP=FILE`:
    // for checking a film; kind x y heading size p0..p3 tuck, world cells).
    if let Some(path) = &env().dump {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let mut line = format!("t {t:.4}");
            for a in x.ground.iter().chain(x.air.iter()) {
                line += &format!(" | {} {:.2} {:.2} {:.3} {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", a.kind, a.at.0, a.at.1, a.heading, a.size, a.p[0], a.p[1], a.p[2], a.p[3], a.tuck);
            }
            let _ = writeln!(f, "{line}");
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    x.ms.0 += ms;
    x.ms.1 = x.ms.1.max(ms);
    x.ms.2 += 1;
    if x.ms.2.is_multiple_of(30) && env().log {
        println!("wildlife t {t:.1}: {}", fauna.tier_a());
    }
    if x.ms.2.is_multiple_of(300) && env().log {
        let (gz, bd, fi) = fauna.counts();
        println!("wildlife t {t:.1}: {:.3} ms a frame mean, {:.2} most (starting the worker that made them: {:.1} ms); {gz} grazers, {bd} birds, {fi} fish; drawn {} + {}", x.ms.0 / x.ms.2 as f64, x.ms.1, x.made_ms, x.ground.len(), x.air.len());
        x.ms = (0.0, 0.0, 0);
    }
}
